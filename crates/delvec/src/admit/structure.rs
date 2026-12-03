//! An editable vanilla structure template (`.nbt`), read from and written back to
//! the same gzip-framed Java NBT the compiler/generator/`delvec schem` emit.
//!
//! `delvec render`/`delvec schem` each read structures for their own purpose;
//! admission needs one editable model it can both **inspect** (palette audit,
//! light probe) and **mutate** (socket carving) and re-emit deterministically.
//! Determinism (ADR-0006): compounds are `BTreeMap`-ordered via the schem crate's
//! [`Nbt`] type, gzip mtime is pinned to 0, and the block/palette order is
//! preserved on read → mutate → write, so the same input + the same edits produce
//! byte-identical output.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read as _, Write as _};

use crate::schem::convert::{self, DATA_VERSION};
use crate::schem::nbt::Nbt;
use flate2::{Compression, GzBuilder};
use serde::Serialize;

/// One palette entry: a block name plus its (sorted) block-state properties.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PaletteEntry {
    pub name: String,
    pub properties: BTreeMap<String, String>,
}

impl PaletteEntry {
    pub fn simple(name: impl Into<String>) -> Self {
        PaletteEntry {
            name: name.into(),
            properties: BTreeMap::new(),
        }
    }

    pub fn with_props(name: impl Into<String>, props: &[(&str, &str)]) -> Self {
        PaletteEntry {
            name: name.into(),
            properties: props
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        }
    }
}

/// One placed block: its local position, palette index, and optional block-entity
/// NBT (carried verbatim).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Block {
    pub pos: [i32; 3],
    pub state: i32,
    pub nbt: Option<Nbt>,
}

/// An editable structure template.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Structure {
    pub data_version: i32,
    pub size: [i32; 3],
    pub palette: Vec<PaletteEntry>,
    pub blocks: Vec<Block>,
    /// The template's `entities` list, each compound carried verbatim
    /// (`pos`, `blockPos`, `nbt`) — what the entity judge reads
    /// (`crate::admit::entities`, spec-0111 §3.1) and what a rewrite keeps.
    pub entities: Vec<Nbt>,
    /// `pos -> index into blocks`, for O(1) cell lookup/mutation.
    index: BTreeMap<[i32; 3], usize>,
}

impl Structure {
    /// Parse a gzip-framed structure `.nbt`.
    pub fn read(bytes: &[u8]) -> Result<Structure, String> {
        let mut raw = Vec::new();
        flate2::read::GzDecoder::new(bytes)
            .read_to_end(&mut raw)
            .map_err(|e| format!("gzip decode: {e}"))?;
        // The typed decoding first; it accepts only a file the walk below reads
        // without error, and gives the same `Structure` for it. Anything else —
        // every refusal included — is walked, so the walk's message is the one
        // returned.
        match Self::read_typed(&raw) {
            Some(s) => Ok(s),
            None => Self::read_walk(&raw),
        }
    }

    /// [`Structure::read`] over the dynamic [`fastnbt::Value`] tree.
    fn read_walk(raw: &[u8]) -> Result<Structure, String> {
        let value: fastnbt::Value = fastnbt::from_bytes(raw).map_err(|e| format!("nbt: {e}"))?;
        let root = Nbt::from(value);
        let root = root.as_compound().ok_or("root not compound")?;

        let data_version = root
            .get("DataVersion")
            .and_then(Nbt::as_i32)
            .ok_or("no DataVersion")?;
        let size = read_ivec3(root.get("size").ok_or("no size")?).ok_or("bad size")?;

        let palette = root
            .get("palette")
            .and_then(Nbt::as_list)
            .ok_or("no palette")?
            .iter()
            .map(read_palette_entry)
            .collect::<Result<Vec<_>, String>>()?;

        let mut blocks = Vec::new();
        let mut index = BTreeMap::new();
        for (i, b) in root
            .get("blocks")
            .and_then(Nbt::as_list)
            .ok_or("no blocks")?
            .iter()
            .enumerate()
        {
            let c = b.as_compound().ok_or("block not compound")?;
            let pos = read_ivec3(c.get("pos").ok_or("no pos")?).ok_or("bad pos")?;
            let state = c.get("state").and_then(Nbt::as_i32).ok_or("no state")?;
            if state < 0 || state as usize >= palette.len() {
                return Err(format!("block state {state} out of palette range"));
            }
            let nbt = c.get("nbt").cloned();
            index.insert(pos, i);
            blocks.push(Block { pos, state, nbt });
        }
        let entities = root
            .get("entities")
            .and_then(Nbt::as_list)
            .map(<[Nbt]>::to_vec)
            .unwrap_or_default();

        Ok(Structure {
            data_version,
            size,
            palette,
            blocks,
            entities,
            index,
        })
    }

    /// [`Structure::read`] over [`crate::compiler::nbtread`]'s strict typed
    /// decoding, or `None` when the file is not exactly the shape that
    /// decoding and this reader's checks accept.
    fn read_typed(raw: &[u8]) -> Option<Structure> {
        let root = crate::compiler::nbtread::root(raw)?;
        let fastnbt::Value::Int(data_version) = root.data_version? else {
            return None;
        };
        let size = crate::compiler::nbtread::size_of(root.size.as_ref())?;
        let palette = root
            .palette?
            .into_iter()
            .map(|e| {
                let name = e.name?;
                let mut properties = BTreeMap::new();
                if let Some(p) = e.properties.map(Nbt::from)
                    && let Some(p) = p.as_compound()
                {
                    for (k, val) in p {
                        properties.insert(k.clone(), val.as_str().unwrap_or("").to_string());
                    }
                }
                Some(PaletteEntry { name, properties })
            })
            .collect::<Option<Vec<_>>>()?;
        let mut blocks = Vec::new();
        let mut index = BTreeMap::new();
        for (i, b) in root.blocks?.into_iter().enumerate() {
            let pos = b.pos3()?;
            let state = b.state.as_ref()?.0;
            if state < 0 || state as usize >= palette.len() {
                return None;
            }
            let nbt = b.nbt().cloned().map(Nbt::from);
            index.insert(pos, i);
            blocks.push(Block { pos, state, nbt });
        }
        let entities = match root.entities.map(Nbt::from) {
            None => Vec::new(),
            Some(Nbt::List(l)) => l,
            Some(_) => return None,
        };
        Some(Structure {
            data_version,
            size,
            palette,
            blocks,
            entities,
            index,
        })
    }

    /// The distinct block **names** in the palette (namespaced), sorted.
    pub fn block_names(&self) -> BTreeSet<String> {
        self.palette.iter().map(|p| p.name.clone()).collect()
    }

    /// The block at `pos`, if present.
    pub fn block_at(&self, pos: [i32; 3]) -> Option<&Block> {
        self.index.get(&pos).map(|&i| &self.blocks[i])
    }

    /// The palette entry backing `pos`, if the cell exists.
    pub fn entry_at(&self, pos: [i32; 3]) -> Option<&PaletteEntry> {
        self.block_at(pos).map(|b| &self.palette[b.state as usize])
    }

    /// True when `pos` is inside the structure bounds.
    pub fn in_bounds(&self, pos: [i32; 3]) -> bool {
        (0..3).all(|a| pos[a] >= 0 && pos[a] < self.size[a])
    }

    /// Find the palette index for `entry`, appending it if new.
    pub fn palette_idx(&mut self, entry: PaletteEntry) -> i32 {
        if let Some(i) = self.palette.iter().position(|e| *e == entry) {
            return i as i32;
        }
        self.palette.push(entry);
        (self.palette.len() - 1) as i32
    }

    /// Overwrite the cell at `pos` with `entry` + optional block-entity `nbt`.
    /// Adds the cell if it did not exist (preserving deterministic block order).
    pub fn set_cell(&mut self, pos: [i32; 3], entry: PaletteEntry, nbt: Option<Nbt>) {
        let state = self.palette_idx(entry);
        if let Some(&i) = self.index.get(&pos) {
            self.blocks[i].state = state;
            self.blocks[i].nbt = nbt;
        } else {
            let i = self.blocks.len();
            self.blocks.push(Block { pos, state, nbt });
            self.index.insert(pos, i);
        }
    }

    /// Drop palette entries no block references, remapping every block's `state`.
    /// Entries are kept in **first-use order** (deterministic; the block list is
    /// itself deterministic). Used after an edit that can orphan an entry (e.g.
    /// resolving away every `minecraft:jigsaw` cell) so the audit palette reflects
    /// only blocks that are actually placed.
    pub fn prune_palette(&mut self) {
        let mut remap: Vec<Option<i32>> = vec![None; self.palette.len()];
        let mut kept: Vec<PaletteEntry> = Vec::new();
        for b in &self.blocks {
            let old = b.state as usize;
            if remap[old].is_none() {
                remap[old] = Some(kept.len() as i32);
                kept.push(self.palette[old].clone());
            }
        }
        for b in &mut self.blocks {
            b.state = remap[b.state as usize].expect("every referenced state is kept");
        }
        self.palette = kept;
    }

    /// Serialize back to a gzip-framed structure `.nbt`, deterministically
    /// (mtime 0, fixed compression) — matching the generator/schem emitters.
    pub fn write(&self) -> Vec<u8> {
        let palette: Vec<OutPaletteEntry> = self
            .palette
            .iter()
            .map(|p| OutPaletteEntry {
                name: &p.name,
                properties: if p.properties.is_empty() {
                    None
                } else {
                    Some(&p.properties)
                },
            })
            .collect();
        let blocks: Vec<OutBlock> = self
            .blocks
            .iter()
            .map(|b| OutBlock {
                pos: b.pos,
                state: b.state,
                nbt: b.nbt.as_ref(),
            })
            .collect();
        let out = OutStructure {
            data_version: self.data_version,
            size: self.size,
            palette,
            blocks,
            entities: self.entities.clone(),
        };
        let nbt = fastnbt::to_bytes(&out).expect("structure serializes to NBT");
        let mut gz = GzBuilder::new()
            .mtime(0)
            .write(Vec::new(), Compression::new(6));
        gz.write_all(&nbt).expect("gzip write");
        gz.finish().expect("gzip finish")
    }
}

/// The pinned target data version (re-exported for callers building fresh cells).
pub const TARGET_DATA_VERSION: i32 = DATA_VERSION;

fn read_ivec3(v: &Nbt) -> Option<[i32; 3]> {
    let l = v.as_list()?;
    if l.len() != 3 {
        return None;
    }
    Some([l[0].as_i32()?, l[1].as_i32()?, l[2].as_i32()?])
}

fn read_palette_entry(v: &Nbt) -> Result<PaletteEntry, String> {
    let c = v.as_compound().ok_or("palette entry not compound")?;
    let name = c
        .get("Name")
        .and_then(Nbt::as_str)
        .ok_or("palette entry has no Name")?
        .to_string();
    let mut properties = BTreeMap::new();
    if let Some(p) = c.get("Properties").and_then(Nbt::as_compound) {
        for (k, val) in p {
            properties.insert(k.clone(), val.as_str().unwrap_or("").to_string());
        }
    }
    Ok(PaletteEntry { name, properties })
}

// Serialization mirrors the generator/convert output shape exactly.
#[derive(Serialize)]
struct OutStructure<'a> {
    #[serde(rename = "DataVersion")]
    data_version: i32,
    size: [i32; 3],
    palette: Vec<OutPaletteEntry<'a>>,
    blocks: Vec<OutBlock<'a>>,
    entities: Vec<Nbt>,
}

#[derive(Serialize)]
struct OutPaletteEntry<'a> {
    #[serde(rename = "Name")]
    name: &'a str,
    #[serde(rename = "Properties", skip_serializing_if = "Option::is_none")]
    properties: Option<&'a BTreeMap<String, String>>,
}

#[derive(Serialize)]
struct OutBlock<'a> {
    pos: [i32; 3],
    state: i32,
    #[serde(rename = "nbt", skip_serializing_if = "Option::is_none")]
    nbt: Option<&'a Nbt>,
}

/// Build a minimal single-cell test structure programmatically (used by tests and
/// as a helper for callers that want to synthesize fixtures without a server).
pub fn synth(size: [i32; 3], cells: &[([i32; 3], PaletteEntry, Option<Nbt>)]) -> Structure {
    let mut s = Structure {
        data_version: DATA_VERSION,
        size,
        palette: Vec::new(),
        blocks: Vec::new(),
        entities: Vec::new(),
        index: BTreeMap::new(),
    };
    // Fill every cell with air first (dense structure, matching real templates).
    let air = s.palette_idx(PaletteEntry::simple("minecraft:air"));
    for x in 0..size[0] {
        for y in 0..size[1] {
            for z in 0..size[2] {
                let pos = [x, y, z];
                let i = s.blocks.len();
                s.blocks.push(Block {
                    pos,
                    state: air,
                    nbt: None,
                });
                s.index.insert(pos, i);
            }
        }
    }
    for (pos, entry, nbt) in cells {
        s.set_cell(*pos, entry.clone(), nbt.clone());
    }
    s
}

/// The block name a template uses for "this cell is not the piece's".
pub const STRUCTURE_VOID: &str = "minecraft:structure_void";

/// **The template as `/place template` must receive it**: every
/// `minecraft:structure_void` cell omitted from the block list and its palette
/// entry dropped, and its `entities` list emptied — the engine summons every
/// holder a piece carries itself, with the NBT it owns (spec-0111 §4.1) — or
/// `None` when the template holds neither (the bytes are then already right
/// and are shipped unchanged).
///
/// **What a gzipped template decompresses to**, in bytes: the gzip trailer's
/// `ISIZE` (RFC 1952 §2.3.1, the input size modulo 2^32), read off the last
/// four bytes without decompressing. `0` for bytes that are not gzip. What the
/// waves of [`crate::par::map_within`] weigh a template by (ADR-0037 §5
/// item 3).
pub fn decompressed_len(bytes: &[u8]) -> usize {
    if bytes.len() < 18 || bytes[0] != 0x1f || bytes[1] != 0x8b {
        return 0;
    }
    let t = &bytes[bytes.len() - 4..];
    u32::from_le_bytes([t[0], t[1], t[2], t[3]]) as usize
}

/// A template's `structure_void` means "the piece places nothing here", and
/// every model the engine builds reads it so (`assembled.rs`, the light and
/// view passes). The pinned game does not: `/place template` places every
/// block the template lists, `structure_void` included, and no processor in its
/// settings removes one, so a void written over a neighbour's floor deletes the
/// floor. Vanilla's own save never writes one — the structure block passes
/// `structure_void` as an ignored block to the template's fill, which skips it
/// — so the shape vanilla ships is the shape this returns. Cited against the
/// pinned server (1.21.11 `server.jar` sha1 `64bb6d76…`, Mojang mappings
/// `server.txt` sha1 `5621e925…`): `PlaceCommand.placeTemplate` builds a bare
/// `StructurePlaceSettings`; `StructureTemplate.placeInWorld` names no block;
/// `StructureBlockEntity.saveStructure` appends `Blocks.STRUCTURE_VOID` to the
/// ignored list `fillFromWorld` skips.
///
/// Everything else in the file — block entities, `DataVersion`, keys this
/// reader does not know — is carried through unchanged; compounds are
/// re-serialised in `BTreeMap` order with gzip mtime 0, so the result is a
/// function of the input bytes alone (ADR-0006). Bytes that do not parse as a
/// structure template are returned as `None`: what reads them later refuses
/// them in its own words.
pub fn as_placed(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut raw = Vec::new();
    flate2::read::GzDecoder::new(bytes)
        .read_to_end(&mut raw)
        .ok()?;
    let value: fastnbt::Value = fastnbt::from_bytes(&raw).ok()?;
    // The decompressed bytes are not read again: they go before the tree is
    // built, so the two never stand together (ADR-0037 §5 item 3).
    drop(raw);
    let Nbt::Compound(mut root) = Nbt::from(value) else {
        return None;
    };
    let is_void = |entry: &Nbt| {
        entry
            .as_compound()
            .and_then(|c| c.get("Name"))
            .and_then(Nbt::as_str)
            == Some(STRUCTURE_VOID)
    };
    // The single-palette form: the void indices are read off it, and it is
    // re-indexed without them. The multi-palette form (`palettes`, one list
    // per variant, all indexed by the one block list) drops a block only where
    // EVERY variant names a void there, and keeps its palettes as they are.
    let single = matches!(root.get("palette"), Some(Nbt::List(_)));
    let void_states: BTreeSet<i32> = match (root.get("palette"), root.get("palettes")) {
        (Some(Nbt::List(palette)), _) => palette
            .iter()
            .enumerate()
            .filter(|(_, e)| is_void(e))
            .map(|(i, _)| i as i32)
            .collect(),
        (_, Some(Nbt::List(palettes))) => {
            let lists: Vec<&[Nbt]> = palettes.iter().filter_map(Nbt::as_list).collect();
            let len = lists.iter().map(|l| l.len()).min().unwrap_or(0);
            (0..len)
                .filter(|&i| !lists.is_empty() && lists.iter().all(|l| is_void(&l[i])))
                .map(|i| i as i32)
                .collect()
        }
        _ => BTreeSet::new(),
    };
    let has_entities = matches!(root.get("entities"), Some(Nbt::List(l)) if !l.is_empty());
    if void_states.is_empty() && !has_entities {
        return None;
    }
    if has_entities {
        root.insert("entities".to_string(), Nbt::List(Vec::new()));
    }
    // Each surviving index moves down by the voids below it.
    let shift = |s: i32| s - void_states.range(..s).count() as i32;
    let Some(Nbt::List(blocks)) = root.get_mut("blocks") else {
        return None;
    };
    blocks.retain(|b| {
        let state = b
            .as_compound()
            .and_then(|c| c.get("state"))
            .and_then(Nbt::as_i32);
        !state.is_some_and(|s| void_states.contains(&s))
    });
    if single {
        for b in blocks.iter_mut() {
            if let Nbt::Compound(c) = b
                && let Some(Nbt::Int(s)) = c.get_mut("state")
            {
                *s = shift(*s);
            }
        }
        if let Some(Nbt::List(palette)) = root.get_mut("palette") {
            let mut i = 0i32;
            palette.retain(|_| {
                let keep = !void_states.contains(&i);
                i += 1;
                keep
            });
        }
    }
    let nbt = fastnbt::to_bytes(&Nbt::Compound(root)).ok()?;
    let mut gz = GzBuilder::new()
        .mtime(0)
        .write(Vec::new(), Compression::new(6));
    gz.write_all(&nbt).ok()?;
    gz.finish().ok()
}

/// Round-trip a structure to bytes and back — helper for tests.
pub fn roundtrip(s: &Structure) -> Result<Structure, String> {
    Structure::read(&s.write())
}

// Re-export the convert-side readback so callers verifying against the schem
// reader can, without a second dependency edge.
pub use convert::read_structure as read_structure_view;

#[cfg(test)]
mod typed_read_tests {
    use super::Structure;
    use fastnbt::Value;
    use std::collections::HashMap;

    fn compound(entries: Vec<(&str, Value)>) -> Value {
        Value::Compound(
            entries
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect::<HashMap<_, _>>(),
        )
    }

    fn ints(v: &[i32]) -> Value {
        Value::List(v.iter().map(|&n| Value::Int(n)).collect())
    }

    fn root(data_version: Value, blocks: Vec<Value>, extra: Vec<(&str, Value)>) -> Value {
        let palette = Value::List(vec![
            compound(vec![("Name", Value::String("minecraft:air".into()))]),
            compound(vec![
                ("Name", Value::String("minecraft:oak_stairs".into())),
                (
                    "Properties",
                    compound(vec![
                        ("facing", Value::String("east".into())),
                        ("half", Value::String("top".into())),
                        ("odd", Value::Int(1)),
                    ]),
                ),
            ]),
            compound(vec![
                ("Name", Value::String("minecraft:chest".into())),
                ("Properties", Value::Int(3)),
            ]),
        ]);
        let mut r = vec![
            ("DataVersion", data_version),
            ("size", ints(&[2, 2, 2])),
            ("palette", palette),
            ("blocks", Value::List(blocks)),
            ("entities", Value::List(vec![])),
        ];
        r.extend(extra);
        compound(r)
    }

    fn block(pos: Value, state: Value) -> Value {
        compound(vec![("pos", pos), ("state", state)])
    }

    fn ordinary() -> Vec<Value> {
        vec![
            block(ints(&[0, 0, 0]), Value::Int(0)),
            block(ints(&[1, 0, 0]), Value::Int(1)),
            compound(vec![
                ("pos", ints(&[1, 1, 1])),
                ("state", Value::Int(2)),
                (
                    "nbt",
                    compound(vec![
                        ("id", Value::String("minecraft:chest".into())),
                        ("Items", Value::List(vec![])),
                    ]),
                ),
            ]),
        ]
    }

    /// Whatever the typed decoding accepts, it reads exactly as the walk does;
    /// everything else, every refusal included, is the walk's answer. The
    /// ordinary file must take the typed path, or the comparison binds to
    /// nothing.
    #[test]
    fn the_typed_read_agrees_with_the_walk_or_refuses() {
        let cases: Vec<(&str, Value, bool)> = vec![
            ("ordinary", root(Value::Int(4671), ordinary(), vec![]), true),
            (
                "short data version",
                root(Value::Short(7), ordinary(), vec![]),
                false,
            ),
            (
                "byte state",
                root(
                    Value::Int(1),
                    vec![block(ints(&[0, 0, 0]), Value::Byte(1))],
                    vec![],
                ),
                false,
            ),
            (
                "state out of range",
                root(
                    Value::Int(1),
                    vec![block(ints(&[0, 0, 0]), Value::Int(9))],
                    vec![],
                ),
                false,
            ),
            (
                "two-element position",
                root(
                    Value::Int(1),
                    vec![block(ints(&[0, 0]), Value::Int(1))],
                    vec![],
                ),
                false,
            ),
            (
                "unknown root key",
                root(
                    Value::Int(1),
                    ordinary(),
                    vec![("author", Value::String("a".into()))],
                ),
                false,
            ),
            (
                "no blocks",
                compound(vec![("DataVersion", Value::Int(1))]),
                false,
            ),
        ];
        for (what, value, typed) in cases {
            let raw = fastnbt::to_bytes(&value).expect("serialize NBT");
            let fast = Structure::read_typed(&raw);
            assert_eq!(fast.is_some(), typed, "{what}: typed path taken");
            let walked = Structure::read_walk(&raw);
            if let Some(fast) = fast {
                assert_eq!(
                    format!("{fast:?}"),
                    format!(
                        "{:?}",
                        walked.expect("the walk reads what the typed path reads")
                    ),
                    "{what}"
                );
            }
        }
    }
}
