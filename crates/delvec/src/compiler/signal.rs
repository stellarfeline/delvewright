//! **No signal changes a block** (`DW1047`, spec-0146): no cell that may hold
//! a block that originates a redstone signal may power a cell that may hold a
//! block that reads one. Three things change a block in a delve — a command, a
//! player's own input on that cell, and what a block does by itself — and a
//! signal is not a fourth.
//!
//! The rule is asked of two blocks and the space between them, never of a
//! circuit: every block that can carry a signal is itself a reader, so the
//! first link of any circuit is an origin beside a reader. Nothing is refused
//! by name: a lever with no reader in its reach is an entry, a redstone torch
//! with none is a light, a dispenser with no origin in reach is a block a
//! command acts on, and a line of dust at rest is a marking on a floor.
//!
//! **The facts** are the pinned jar's (`crates/dsl/data/redstone-1.21.11.tsv`,
//! read through `blockshape`): an origin is `redstone_origin` (every source in
//! every state but a relay at rest, so a lever is read as thrown and every
//! source as on and strong toward every face — the model can only refuse
//! more), a reader `redstone_reader`, a reader that also asks at the cell
//! above `redstone_reads_above`, a conductor `redstone_conductor`. An id the
//! table does not hold is the most adverse block.
//!
//! **The reach** (spec-0146 §3; the read sites are in
//! `docs/reference/compiler.md`, *No signal changes a block*): an origin at
//! `s` reaches its six face neighbours and the six face neighbours of each
//! that may hold a conductor, `s` itself excluded. A reader at `r` is in reach
//! of it when `r` is in that reach; or the reader reads above and the cell
//! above `r` is; or both are `minecraft:redstone_wire`, the one at `s` is not
//! at rest, and `r` is one step sideways and one step up or down from `s`.
//!
//! **What a cell may hold** is `mayhold::possible` over the writes the build
//! gathers ([`model_writes`]): the block as placed, and every block a runtime
//! write, a prop, a relight fixture, a shut gate's seal, a collapse or an edit
//! batch the world is built through may lay there, all at once — every state
//! the story can put the world in, so one pass judges every world the build
//! writes.
//!
//! **Where it is asked**: [`prove`] is the one implementation. The build asks
//! it over the assembled world ([`check`]); every door a piece enters by
//! ([`DOORS`]) asks it over the piece's own blocks with no writes
//! ([`at_door`], [`at_door_pieces`]); nothing else holds a reach rule.

use std::collections::{BTreeMap, BTreeSet};

use delvewright_dsl::blockshape::{
    bare_id, block_set_by, is_air, redstone_conductor, redstone_origin, redstone_reader,
    redstone_reads_above, redstone_row, redstone_source,
};
use delvewright_dsl::siteplan::{SitePlan, seam_anchor};
use delvewright_dsl::{DwCode, ExitTier};
use serde_json::{Value, json};

use crate::compiler::blockstate::BlockMap;
use crate::compiler::failure::Failure;
use crate::compiler::mayhold::{MayHold, Write, runtime_writes};
use crate::compiler::plan::Plan;
use crate::compiler::plan::ResolvedAnchor;
use crate::compiler::sculk::neighbours;

delvewright_dsl::dw_code! {
    /// `DW1047`: **a redstone signal can change a block** (spec-0146). A cell
    /// that may hold a block originating a signal — as placed, or laid by a
    /// runtime write, a prop, a fixture or a seal — can power a cell that may
    /// hold a block reading one: the reader stands in one of the origin's six
    /// face neighbours, beside a conductor in one of them, reads the cell above
    /// it and that cell is in the origin's reach, or both are dust and the lit
    /// one stands one step sideways and one up or down from the other. Raised
    /// over the assembled world at the build and over a piece's own blocks at
    /// every door a piece enters by. Build tier.
    pub const DW_SIGNAL: DwCode = DwCode::new("DW1047", ExitTier::Build, Kind::Validity);
}

/// One shut gate: its anchor, and the cells its block stands in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShutGate {
    /// The gate's anchor, `anchor/seam-<edge>`.
    pub anchor: String,
    /// The block the seam is shut with.
    pub block: String,
    /// The gate's cells, in world coordinates.
    pub cells: Vec<[i32; 3]>,
}

fn narrow(c: [i64; 3]) -> [i32; 3] {
    c.map(|v| i32::try_from(v).expect("a site cell fits a world coordinate"))
}

fn cells_between(a: [i32; 3], b: [i32; 3]) -> Vec<[i32; 3]> {
    let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
    let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
    crate::compiler::assembled::region_cells(lo, hi).collect()
}

/// **Every shut gate of the built world**: each gate region the plan resolves
/// (a prefab's declared gate, a derived seam's `anchor/seam-<edge>`, the
/// region a `close-gate` or a timed gate fills), with its fill block, and
/// every shut seam of the site plan the anchors do not already name. Sorted by
/// anchor (ADR-0006).
pub fn shut_gates(plan: &Plan) -> Vec<ShutGate> {
    let site = SitePlan::of(plan.campaign);
    let mut out: BTreeMap<String, ShutGate> = BTreeMap::new();
    for ((_, name), resolved) in plan.anchors.iter() {
        if let ResolvedAnchor::Gate { from, to, block } = resolved {
            out.entry(name.clone()).or_insert_with(|| ShutGate {
                anchor: name.clone(),
                block: block.clone(),
                cells: cells_between(*from, *to),
            });
        }
    }
    for s in &site.seams {
        let Some((lo, hi)) = s.bar() else { continue };
        let name = seam_anchor(&s.edge);
        out.entry(name.clone()).or_insert_with(|| ShutGate {
            anchor: name,
            block: s.bar_block().to_string(),
            cells: cells_between(narrow(lo), narrow(hi)),
        });
    }
    out.into_values().collect()
}

/// A conductor a signal passes through: its cell, and its block in words.
pub type Through = ([i32; 3], String);

/// How an origin's power gets to a reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Via {
    /// The reader stands in one of the origin's six face neighbours.
    Face,
    /// The reader stands beside a face neighbour of the origin that may hold
    /// a conductor.
    Conductor(Through),
    /// The reader reads the cell above it, and that cell is in the origin's
    /// reach: the cell above, and the conductor it is reached through if any.
    Above([i32; 3], Option<Through>),
    /// Both are dust, and the origin's, not at rest, stands one step sideways
    /// and one step up or down from the reader's.
    Diagonal,
}

fn at(c: &[i32; 3]) -> String {
    format!("[{}, {}, {}]", c[0], c[1], c[2])
}

impl Via {
    /// The arm of §3 that carries it, as the ledger names it.
    pub fn kind(&self) -> &'static str {
        match self {
            Via::Face => "face",
            Via::Conductor(..) => "conductor",
            Via::Above(..) => "above",
            Via::Diagonal => "diagonal",
        }
    }

    fn words(&self) -> String {
        match self {
            Via::Face => "the reader stands in one of the origin's six face neighbours".to_string(),
            Via::Conductor((n, cond)) => format!(
                "the reader stands beside {}, a face neighbour of the origin that may hold the \
                 conductor {cond}, which hands the origin's strong signal on",
                at(n)
            ),
            Via::Above(up, None) => format!(
                "the reader also reads the cell above it, {}, which stands in one of the \
                 origin's six face neighbours",
                at(up)
            ),
            Via::Above(up, Some((n, cond))) => format!(
                "the reader also reads the cell above it, {}, which stands beside {}, a face \
                 neighbour of the origin that may hold the conductor {cond}",
                at(up),
                at(n)
            ),
            Via::Diagonal => "both are redstone wire, and wire reads the power of wire one step \
                              sideways and one step up or down from it"
                .to_string(),
        }
    }
}

/// A block a cell may hold: its cell, its block, and how it comes to be there.
pub type Held = ([i32; 3], String, String);

/// A block a cell may hold, and how it comes to be there.
type Block = (String, String);

/// One reader in reach of one origin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pair {
    /// The origin.
    pub origin: Held,
    /// The reader.
    pub reader: Held,
    /// How the power gets from one to the other.
    pub via: Via,
}

/// What a cell that may hold a signal source is, for the binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SourceClass {
    /// It may hold an origin whose state a player's input sets
    /// (`blockshape::block_set_by`): a lever, a button, a plate.
    Entry,
    /// Every source it may hold is a relay at rest, and none an origin.
    RelayAtRest,
    /// It may hold an origin and no input of a player sets any it may hold.
    Origin,
}

impl SourceClass {
    /// The class, as the ledger names it.
    pub fn word(self) -> &'static str {
        match self {
            SourceClass::Entry => "entry",
            SourceClass::RelayAtRest => "relay at rest",
            SourceClass::Origin => "origin",
        }
    }
}

/// One cell that may hold a signal source, as the ledger rows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRow {
    /// The block that decides its class, its cell and how it comes there.
    pub held: Held,
    /// Its class.
    pub class: SourceClass,
    /// The inputs of a player that set it, for an entry.
    pub set_by: Vec<&'static str>,
}

/// What [`prove`] examined, and every pair it found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SignalBinding {
    /// Cells that may hold a block that reads a signal.
    pub readers: usize,
    /// Of which judged against every origin.
    pub judged: usize,
    /// Of which may hold a reader that reads the cell above it.
    pub reading_above: usize,
    /// Of which stand in a shut gate (counted at the build).
    pub in_gate: usize,
    /// Every cell of every shut gate the build examined, a reader or not
    /// (counted at the build).
    pub gate_cells: usize,
    /// Of which a write may lay the reader.
    pub readers_written: usize,
    /// Cells that may hold a signal source, examined.
    pub sources: usize,
    /// Of which an entry.
    pub entries: usize,
    /// Of which relays at rest and no origin.
    pub relays_at_rest: usize,
    /// Of which another origin.
    pub origins: usize,
    /// Of the entry and origin cells, those a write may lay an origin in.
    pub origins_written: usize,
    /// The least Manhattan distance from an origin to a reader in another
    /// cell; `None` when the world holds no origin or no reader.
    pub nearest: Option<i64>,
    /// Every pair in reach, in (origin cell, reader cell) order.
    pub pairs: Vec<Pair>,
    /// One row per source cell, in cell order.
    pub source_rows: Vec<SourceRow>,
    /// The reader cells, for the build's shut-gate count.
    reader_cells: BTreeSet<[i32; 3]>,
}

impl SignalBinding {
    /// The binding line (spec-0146 §4), zeroes included.
    pub fn line(&self) -> String {
        let tail = match self.nearest {
            Some(d) => format!(
                "{} pair(s) in reach, the nearest origin {d} block(s) from a reader",
                self.pairs.len()
            ),
            None => format!(
                "{} pair(s) in reach, no origin to measure against",
                self.pairs.len()
            ),
        };
        format!(
            "DW1047 binding: {} cell(s) that may hold a reader judged of {} ({} reading above, \
             {} in a shut gate, {} laid by a write); {} cell(s) that may hold a source examined \
             — {} a player's input sets, {} relay(s) at rest and not origins, {} other \
             origin(s) ({} laid by a write); {tail}",
            self.judged,
            self.readers,
            self.reading_above,
            self.in_gate,
            self.readers_written,
            self.sources,
            self.entries,
            self.relays_at_rest,
            self.origins,
            self.origins_written,
        )
    }

    /// The ledger `validation/signal.json`: the counts, every pair, and one
    /// row per source cell with its class.
    pub fn to_json(&self) -> Value {
        json!({
            "code": DW_SIGNAL.id(),
            "line": self.line(),
            "readers": self.readers,
            "readers_judged": self.judged,
            "reading_above": self.reading_above,
            "in_gate": self.in_gate,
            "gate_cells": self.gate_cells,
            "readers_written": self.readers_written,
            "sources": self.sources,
            "entries": self.entries,
            "relays_at_rest": self.relays_at_rest,
            "origins": self.origins,
            "origins_written": self.origins_written,
            "pair_count": self.pairs.len(),
            "nearest": self.nearest,
            "pairs": self.pairs.iter().map(|p| json!({
                "origin": p.origin.0,
                "origin_block": p.origin.1,
                "origin_how": p.origin.2,
                "reader": p.reader.0,
                "reader_block": p.reader.1,
                "reader_how": p.reader.2,
                "via": p.via.kind(),
            })).collect::<Vec<_>>(),
            "source_cells": self.source_rows.iter().map(|r| json!({
                "cell": r.held.0,
                "block": r.held.1,
                "how": r.held.2,
                "class": r.class.word(),
                "set_by": r.set_by,
            })).collect::<Vec<_>>(),
        })
    }
}

/// The readings the rule rests on. [`PINNED`] is the table's; a test perturbs
/// one toward the vacuous shape and checks the rule reds (spec-0146
/// acceptance criterion 4).
#[derive(Clone, Copy)]
struct Facts {
    origin: fn(&str) -> bool,
    reads_above: fn(&str) -> bool,
    diagonal: bool,
}

const PINNED: Facts = Facts {
    origin: redstone_origin,
    reads_above: redstone_reads_above,
    diagonal: true,
};

fn is_wire(name: &str) -> bool {
    bare_id(name) == "redstone_wire"
}

/// The cells one step sideways and one step up or down from `c`, in a fixed
/// order (ADR-0006).
fn diagonals(c: [i32; 3]) -> [[i32; 3]; 8] {
    let mut out = [[0; 3]; 8];
    let mut i = 0;
    for dy in [-1, 1] {
        for (dx, dz) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
            out[i] = [c[0] + dx, c[1] + dy, c[2] + dz];
            i += 1;
        }
    }
    out
}

fn manhattan(a: [i32; 3], b: [i32; 3]) -> i64 {
    (0..3)
        .map(|i| (i64::from(a[i]) - i64::from(b[i])).abs())
        .sum()
}

/// What `mayhold::possible` calls a block in the world as placed.
const IN_PLACE: &str = "in the world as placed";

/// **`DW1047`: no origin can power a reader** (spec-0146 §4), over `blocks`
/// and every block `writes` may lay. The binding is returned beside the
/// refusal of the first pair in (origin cell, reader cell) order.
pub fn prove(blocks: &BlockMap, writes: &[Write]) -> (SignalBinding, Option<Failure>) {
    prove_with(PINNED, blocks, writes)
}

fn prove_with(
    facts: Facts,
    blocks: &BlockMap,
    writes: &[Write],
) -> (SignalBinding, Option<Failure>) {
    let mut b = SignalBinding::default();
    let may = MayHold::new(blocks, writes);

    // Every cell that may hold a source, and every cell that may hold a
    // reader: as placed (each reading made once per distinct state), then
    // every cell a write laying one covers.
    let mut by_state: std::collections::HashMap<(usize, usize), (bool, bool)> =
        std::collections::HashMap::new();
    let mut source_cells: BTreeSet<[i32; 3]> = BTreeSet::new();
    let mut reader_cells: BTreeSet<[i32; 3]> = BTreeSet::new();
    for (c, s) in blocks.iter() {
        let (src, reads) = *by_state.entry(s.key()).or_insert_with(|| {
            let n = s.as_str();
            (redstone_source(n), redstone_reader(n))
        });
        if src {
            source_cells.insert(c);
        }
        if reads {
            reader_cells.insert(c);
        }
    }
    let mut readers_written: BTreeSet<[i32; 3]> = BTreeSet::new();
    let mut by_name: std::collections::HashMap<&str, (bool, bool)> =
        std::collections::HashMap::new();
    for w in writes {
        let (src, reads) = *by_name
            .entry(w.block.as_str())
            .or_insert_with(|| (redstone_source(&w.block), redstone_reader(&w.block)));
        if src {
            source_cells.extend(w.cells());
        }
        if reads {
            for c in w.cells() {
                reader_cells.insert(c);
                readers_written.insert(c);
            }
        }
    }
    b.readers = reader_cells.len();
    b.readers_written = readers_written.len();
    b.reading_above = reader_cells
        .iter()
        .filter(|c| {
            may.at(**c)
                .iter()
                .any(|(n, _)| redstone_reader(n) && (facts.reads_above)(n))
        })
        .count();

    // Class every source cell, and keep the origins each may hold.
    let mut origins: Vec<([i32; 3], Vec<Block>)> = Vec::new();
    for s in &source_cells {
        let here = may.at(*s);
        let found: Vec<Block> = here
            .iter()
            .filter(|(n, _)| redstone_source(n) && (facts.origin)(n))
            .map(|(n, how)| (n.to_string(), how.clone()))
            .collect();
        let row = if found.is_empty() {
            let (n, how) = here
                .iter()
                .find(|(n, _)| redstone_source(n))
                .expect("a source cell may hold a source");
            b.relays_at_rest += 1;
            SourceRow {
                held: (*s, n.to_string(), how.clone()),
                class: SourceClass::RelayAtRest,
                set_by: Vec::new(),
            }
        } else {
            if found.iter().any(|(_, how)| how != IN_PLACE) {
                b.origins_written += 1;
            }
            let entry = found.iter().find(|(n, _)| !block_set_by(n).is_empty());
            let (n, how) = entry.unwrap_or(&found[0]).clone();
            let set_by: Vec<&'static str> = block_set_by(&n).inputs().map(|i| i.name()).collect();
            let class = if entry.is_some() {
                b.entries += 1;
                SourceClass::Entry
            } else {
                b.origins += 1;
                SourceClass::Origin
            };
            origins.push((*s, found));
            SourceRow {
                held: (*s, n, how),
                class,
                set_by,
            }
        };
        b.source_rows.push(row);
    }
    b.sources = source_cells.len();

    // Every reader is judged against every origin by distance; the pairs are
    // found from the origins' side, over the three arms of §3.
    for r in &reader_cells {
        b.judged += 1;
        for (s, _) in &origins {
            if s != r {
                let d = manhattan(*s, *r);
                if b.nearest.is_none_or(|best| d < best) {
                    b.nearest = Some(d);
                }
            }
        }
    }
    let mut pairs: BTreeMap<([i32; 3], [i32; 3]), Pair> = BTreeMap::new();
    for (s, found) in &origins {
        // The origin's reach: its face neighbours, and the neighbours of any
        // of them that may hold a conductor.
        let mut reach: Vec<([i32; 3], Option<Through>)> =
            neighbours(*s).into_iter().map(|n| (n, None)).collect();
        for n in neighbours(*s) {
            if let Some((cond, how)) = may.at(n).into_iter().find(|(m, _)| redstone_conductor(m)) {
                for m in neighbours(n) {
                    if m != *s {
                        reach.push((m, Some((n, format!("`{cond}` ({how})")))));
                    }
                }
            }
        }
        let (oblock, ohow) = &found[0];
        let mut meet = |r: [i32; 3], via: Via, ok: &dyn Fn(&str) -> bool| {
            if r == *s || !reader_cells.contains(&r) || pairs.contains_key(&(*s, r)) {
                return;
            }
            if let Some((n, how)) = may
                .at(r)
                .into_iter()
                .find(|(n, _)| redstone_reader(n) && ok(n))
            {
                pairs.insert(
                    (*s, r),
                    Pair {
                        origin: (*s, oblock.clone(), ohow.clone()),
                        reader: (r, n.to_string(), how),
                        via,
                    },
                );
            }
        };
        for (c, cond) in &reach {
            let via = match cond {
                None => Via::Face,
                Some(t) => Via::Conductor(t.clone()),
            };
            meet(*c, via, &|_| true);
        }
        for (c, cond) in &reach {
            let below = [c[0], c[1] - 1, c[2]];
            meet(below, Via::Above(*c, cond.clone()), &|n| {
                (facts.reads_above)(n)
            });
        }
        if facts.diagonal && found.iter().any(|(n, _)| is_wire(n)) {
            for r in diagonals(*s) {
                meet(r, Via::Diagonal, &is_wire);
            }
        }
    }
    b.pairs = pairs.into_values().collect();
    b.reader_cells = reader_cells;
    let first = b.pairs.first().map(|p| refusal(p, b.pairs.len()));
    (b, first)
}

fn refusal(p: &Pair, count: usize) -> Failure {
    let (s, oblock, ohow) = &p.origin;
    let (r, rblock, rhow) = &p.reader;
    let set_by: Vec<&str> = block_set_by(oblock).inputs().map(|i| i.name()).collect();
    let entry = if set_by.is_empty() {
        String::new()
    } else {
        format!(", a block a player's input sets ({})", set_by.join(", "))
    };
    Failure {
        code: DW_SIGNAL,
        message: format!(
            "`{oblock}` at {} ({ohow}){entry} can originate a redstone signal, and `{rblock}` at \
             {} ({rhow}) reads one: {}. The world holds {count} such pair(s); this is the first \
             in cell order. A signal changes no block in a delve — a command does, or a \
             player's own input on that cell — so no origin may stand where it can power a \
             reader. Move one of them out of reach (no origin in the reader's six face \
             neighbours, nor beside a conductor in one of them, nor — for a dispenser, a dropper \
             or a piston — in or beside the cell above it), or keep both and have a command do \
             what the signal was for: a trigger on the entry whose effect writes the exit",
            at(s),
            at(r),
            p.via.words()
        ),
    }
}

/// **Every write the build's world may receive**, as the rule reads it: every
/// runtime write and prop the region model carries (`mayhold::runtime_writes`),
/// every block a pressable lays at setup (`pressable::props`), the relight
/// fixtures, every shut gate's block over its cells ([`shut_gates`]), and the
/// writes only the build knows (`extra`: a collapse's debris and floor, an edit
/// batch's block in a cell a later batch overwrites), and every block what
/// the world's blocks do by themselves derives from all of them over
/// `blocks` (`mayhold::close`, spec-0148 §6.2). Sorted and deduplicated
/// (ADR-0006).
pub fn model_writes(
    plan: &Plan,
    blocks: &BlockMap,
    fixtures: &[crate::compiler::light::Placement],
    extra: &[Write],
) -> Vec<Write> {
    let mut writes = runtime_writes(plan);
    writes.extend(extra.iter().cloned());
    writes.extend(fixtures.iter().map(|f| Write {
        region: (f.pos, f.pos),
        block: f.block.clone(),
        label: "a relight fixture set at setup".to_string(),
    }));
    for (owner, p) in crate::compiler::pressable::props(plan) {
        writes.push(Write {
            region: (p.pos, p.pos),
            block: p.block,
            label: format!("the prop of `{owner}`, laid at setup"),
        });
    }
    for g in shut_gates(plan) {
        let (Some(lo), Some(hi)) = (g.cells.first(), g.cells.last()) else {
            continue;
        };
        writes.push(Write {
            region: (*lo, *hi),
            block: g.block.clone(),
            label: format!("the shut gate `{}`, sealed", g.anchor),
        });
    }
    let mut with_clears = writes.clone();
    with_clears.extend(crate::compiler::mayhold::runtime_clears(plan));
    let closure = crate::compiler::mayhold::close(
        blocks,
        &with_clears,
        &crate::compiler::mayhold::member_placed_blocks(plan.campaign),
    );
    writes.extend(closure.writes().cloned());
    writes.sort();
    writes.dedup();
    writes
}

/// [`prove`] over the assembled world and every write it may receive
/// (`writes`, [`model_writes`]'s), with the reader cells that stand in a shut gate
/// counted.
pub fn check(plan: &Plan, blocks: &BlockMap, writes: &[Write]) -> (SignalBinding, Option<Failure>) {
    let (mut b, refused) = prove(blocks, writes);
    let gate_cells: BTreeSet<[i32; 3]> =
        shut_gates(plan).into_iter().flat_map(|g| g.cells).collect();
    b.in_gate = b.reader_cells.intersection(&gate_cells).count();
    b.gate_cells = gate_cells.len();
    (b, refused)
}

// ---------------------------------------------------------------------------
// The doors a piece enters by (spec-0146 §4)
// ---------------------------------------------------------------------------

/// **The commands of the `delvec` command line that write or admit a prefab's
/// `.nbt`**, each of which asks [`at_door`] or [`at_door_pieces`] over the
/// piece before it writes anything, so a red writes no `.nbt`. `main.rs` holds
/// this list equal to the command-line type's commands, every other command
/// with the reason it writes no prefab.
pub const DOORS: [&str; 7] = [
    "detail",
    "grammar expand",
    "prefab audit",
    "prefab resolve-jigsaw",
    "prefab socket",
    "schem convert",
    "sculpt",
];

fn at_door_cells(cells: BTreeMap<[i32; 3], String>) -> (SignalBinding, Option<Failure>) {
    prove(&crate::compiler::blockstate::interned(cells), &[])
}

fn model_cells(
    model: &crate::grammar::model::VoxelModel,
    offset: [i32; 3],
    out: &mut BTreeMap<[i32; 3], String>,
) {
    let region = model.region();
    let max = region.maximum();
    if region.is_empty() {
        return;
    }
    for c in crate::compiler::assembled::region_cells(
        region.origin,
        [max[0] - 1, max[1] - 1, max[2] - 1],
    ) {
        if let Some(s) = model.get(c) {
            let text = s.to_string();
            if !is_air(&text) {
                out.insert([c[0] + offset[0], c[1] + offset[1], c[2] + offset[2]], text);
            }
        }
    }
}

/// [`prove`] over a piece's own blocks, with no writes: what a door asks of a
/// piece it holds as a block grid (spec-0146 §4). A pair inside a piece is a
/// pair in every world that seats it.
pub fn at_door(model: &crate::grammar::model::VoxelModel) -> (SignalBinding, Option<Failure>) {
    let mut cells = BTreeMap::new();
    model_cells(model, [0, 0, 0], &mut cells);
    at_door_cells(cells)
}

/// [`at_door`] over a piece that ships as several structure templates, each
/// at its offset in the piece: the whole piece is judged, never a tile.
pub fn at_door_pieces(
    tiles: &[([i32; 3], &crate::admit::structure::Structure)],
) -> (SignalBinding, Option<Failure>) {
    let mut cells = BTreeMap::new();
    for (offset, s) in tiles {
        model_cells(&crate::admit::spatial::grid(s), *offset, &mut cells);
    }
    at_door_cells(cells)
}

// ---------------------------------------------------------------------------
// The model covers what the emitter lays (spec-0146 §4)
// ---------------------------------------------------------------------------

/// An authored line a frame bounds: its authored file, the line, and the
/// frame in words where one is declared.
pub type BoundedLine = (String, String, Option<String>);

/// What [`emitted_coverage`] enumerated over an emitted tree.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EmittedCoverage {
    /// Vanilla function lines read.
    pub lines: usize,
    /// Of which carry a clause whose write class is `space`.
    pub space_lines: usize,
    /// Of which every block laid that the rule reads is one the model holds
    /// possible in every cell it is laid in.
    pub covered: usize,
    /// Of which excluded, by reason: the reason and the count, in reason
    /// order.
    #[serde(deserialize_with = "crate::compiler::check::statics::map")]
    pub excluded: BTreeMap<crate::compiler::check::statics::Name, usize>,
    /// Lines that lay a block the model does not hold possible: the file,
    /// the line and the first such cell.
    pub uncovered: Vec<(String, String, [i32; 3])>,
    /// Of the lines with a `space` clause, those a campaign's `content/`
    /// shipped (spec-0148 §4.2), counted apart.
    pub authored_space_lines: usize,
    /// Of those, covered.
    pub authored_covered: usize,
    /// Of those, excluded for a reason the measure states.
    pub authored_excluded: usize,
    /// The authored lines excluded as laying at a cell that is not literal —
    /// the lines a frame bounds (spec-0148 §4.2) — each as its authored file,
    /// the line, and the frame that bounds it in words, `None` where no frame
    /// is declared for its function ([`EmittedCoverage::with_frames`]).
    pub bounded: Vec<BoundedLine>,
}

impl EmittedCoverage {
    /// This coverage with each bounded line's frame named: the declared
    /// frame of the function its authored file is (spec-0148 §4.2).
    pub fn with_frames(
        mut self,
        frames: &[crate::compiler::authored::space::DeclaredFrame],
    ) -> Self {
        for (file, _, frame) in &mut self.bounded {
            *frame = frames.iter().find(|f| &f.file == file).map(|f| f.words());
        }
        self
    }

    /// The counts, as the test prints them.
    pub fn line(&self) -> String {
        let ex: Vec<String> = self
            .excluded
            .iter()
            .map(|(why, n)| format!("{n} {why}"))
            .collect();
        // A tree no campaign line wrote a block in reads as it always has.
        let (space, covered) = if self.authored_space_lines == 0 {
            (String::new(), String::new())
        } else {
            (
                format!(
                    " ({} emitted, {} authored)",
                    self.space_lines - self.authored_space_lines,
                    self.authored_space_lines
                ),
                format!(
                    " ({} emitted, {} authored)",
                    self.covered - self.authored_covered,
                    self.authored_covered
                ),
            )
        };
        let bounded = if self.bounded.is_empty() {
            String::new()
        } else {
            let framed = self.bounded.iter().filter(|(_, _, f)| f.is_some()).count();
            format!(
                "; {} authored line(s) bounded, {framed} of them by a declared frame",
                self.bounded.len()
            )
        };
        format!(
            "emitted lines: {} vanilla function line(s), {} with a `space` clause{space}; {} \
             covered by the signal model{covered}, {} uncovered; excluded: {}{bounded}",
            self.lines,
            self.space_lines,
            self.covered,
            self.uncovered.len(),
            if ex.is_empty() {
                "none".to_string()
            } else {
                ex.join("; ")
            }
        )
    }

    /// The ledger section `validation/signal.json` carries as `emitted`.
    pub fn to_json(&self) -> Value {
        let mut v = json!({
            "line": self.line(),
            "lines": self.lines,
            "space_lines": self.space_lines,
            "covered": self.covered,
            "excluded": self.excluded,
            "uncovered": self.uncovered.iter().map(|(f, l, c)| json!({
                "file": f, "line": l, "cell": c,
            })).collect::<Vec<_>>(),
        });
        // Written only where a campaign line wrote a block, so a tree with
        // none reads as it always has.
        if self.authored_space_lines > 0 {
            v["authored_space_lines"] = json!(self.authored_space_lines);
            v["authored_covered"] = json!(self.authored_covered);
            v["authored_excluded"] = json!(self.authored_excluded);
        }
        if !self.bounded.is_empty() {
            v["bounded"] = json!(
                self.bounded
                    .iter()
                    .map(|(f, l, frame)| json!({"file": f, "line": l, "frame": frame}))
                    .collect::<Vec<_>>()
            );
        }
        v
    }
}

/// Whether two block names agree on every fact the rule reads: the id, and
/// whether each originates, reads, reads above and conducts.
fn same_to_the_rule(a: &str, b: &str) -> bool {
    bare_id(a) == bare_id(b)
        && redstone_origin(a) == redstone_origin(b)
        && redstone_reader(a) == redstone_reader(b)
        && redstone_reads_above(a) == redstone_reads_above(b)
        && redstone_conductor(a) == redstone_conductor(b)
}

/// Whether a block can matter to the rule: it originates, reads or conducts
/// a signal, or is an id the table does not hold.
pub(crate) fn matters(name: &str) -> bool {
    redstone_row(name).is_none()
        || redstone_source(name)
        || redstone_reader(name)
        || redstone_conductor(name)
}

fn literal_cell(tokens: &[String]) -> Option<[i32; 3]> {
    let [x, y, z] = tokens else { return None };
    Some([x.parse().ok()?, y.parse().ok()?, z.parse().ok()?])
}

/// Why a `space` clause lays nothing [`emitted_coverage`] can compare, each
/// counted under its reason. A clause that writes a block entity's data or a
/// biome changes no block a signal reads.
const NO_BLOCK: &str = "write a block entity's data or a biome and lay no block";
/// A block that neither originates, reads nor conducts a signal cannot be
/// either end of a pair, nor carry power between them.
const INERT: &str = "lay a block that neither originates, reads nor conducts a signal";
/// A cell relative to an executor or a macro's is not known to the build; a
/// line that lays a source, a reader or a conductor there is counted here,
/// and the gallery's points hold none.
const NOT_LITERAL: &str = "lay at a cell that is not literal (relative to an executor, or a macro)";
/// A `place` lays a template's bytes, and the engine emits one only in the
/// world's placement (`place_all`), whose templates the assembly decodes and
/// the model holds where it lays them (as placed, or as a block a later write
/// replaces). A `clone` copies cells to cells the model does not follow; the
/// engine emits none, so one is an authored line, counted here.
const COPIES: &str = "lay blocks copied from a template or a region (`place`, `clone`)";

/// **Every block the emitter lays is one the model holds possible** (spec-0146
/// §4): each line of each vanilla function of `out` is parsed by the pinned
/// tree, and each clause whose write class is `space`
/// (`data/command-writes-1.21.11.tsv`) is read for the block it lays and the
/// cells it lays it in. A block that originates, reads or conducts a signal
/// must agree, in every cell it is laid in, with a block `possible` returns
/// there. A clause that lays no block, lays a block the rule does not read, or
/// whose block or cells are not literal is counted under its reason.
pub fn emitted_coverage(
    out: &crate::compiler::emit::BuildOutput,
    tree: &crate::compiler::commands::CommandTree,
    blocks: &BlockMap,
    writes: &[Write],
) -> EmittedCoverage {
    coverage_of(
        &space_lines(out, tree),
        tree,
        blocks,
        writes,
        &crate::compiler::finished::Authored::of(out),
    )
}

/// **The lines of a tree the signal rule reads** (spec-0151 §10.8): how many
/// lines the vanilla functions of `out` hold, and, file by file in path
/// order, each line that carries a clause whose write class is `space`, in
/// order. A projection of the tree: a line that lays no block — a word, a
/// particle — moves the count of lines read and nothing else, so a check that
/// reads this is kept across an edit to one that keeps the count.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct SpaceLines {
    /// Vanilla function lines read.
    pub lines: usize,
    /// Each function holding a line with a `space` clause, with those lines.
    pub files: Vec<(String, Vec<String>)>,
}

/// [`SpaceLines`] of `out`: every `.mcfunction` outside the PackTest pack,
/// each line parsed by the pinned tree.
pub fn space_lines(
    out: &crate::compiler::emit::BuildOutput,
    tree: &crate::compiler::commands::CommandTree,
) -> SpaceLines {
    use crate::compiler::writes::{WriteClass, WriteTable};
    let table = WriteTable::pinned();
    let mut s = SpaceLines::default();
    for (file, bytes) in out {
        if !file.ends_with(".mcfunction") || file.starts_with("packtest-datapack/") {
            continue;
        }
        let Ok(text) = std::str::from_utf8(bytes) else {
            continue;
        };
        let mut kept = Vec::new();
        for line in text.lines() {
            s.lines += 1;
            let space = tree
                .parse_line(line)
                .ok()
                .and_then(|p| p.into_iter().next())
                .is_some_and(|parse| {
                    parse
                        .clauses
                        .iter()
                        .any(|c| table.class_of(c).class == WriteClass::Space)
                });
            if space {
                kept.push(line.to_string());
            }
        }
        if !kept.is_empty() {
            s.files.push((file.clone(), kept));
        }
    }
    s
}

/// [`emitted_coverage`] over the lines [`space_lines`] read, each function
/// a campaign's `content/` shipped named by `authored`.
pub fn coverage_of(
    lines: &SpaceLines,
    tree: &crate::compiler::commands::CommandTree,
    blocks: &BlockMap,
    writes: &[Write],
    authored: &crate::compiler::finished::Authored,
) -> EmittedCoverage {
    use crate::compiler::writes::{WriteClass, WriteTable};
    let table = WriteTable::pinned();
    let may = MayHold::new(blocks, writes);
    let mut cov = EmittedCoverage {
        lines: lines.lines,
        ..EmittedCoverage::default()
    };
    for (file, file_lines) in &lines.files {
        let by_content = authored.file(file).is_some();
        for line in file_lines {
            let Some(parse) = tree
                .parse_line(line)
                .ok()
                .and_then(|p| p.into_iter().next())
            else {
                continue;
            };
            let space: Vec<_> = parse
                .clauses
                .iter()
                .filter(|c| table.class_of(c).class == WriteClass::Space)
                .collect();
            if space.is_empty() {
                continue;
            }
            cov.space_lines += 1;
            cov.authored_space_lines += usize::from(by_content);
            // The line's verdict: covered, uncovered at a cell, or excluded
            // for the first reason one of its clauses gave.
            let mut why: Option<&'static str> = None;
            let mut miss: Option<[i32; 3]> = None;
            // spec-0148 §4.2: an authored line that lays at a cell the build
            // does not know is a bounded line, listed with its frame.
            let mut nonliteral = false;
            for clause in space {
                let step = |name: &str| clause.steps.iter().find(|s| s.name == name);
                let path = clause.path();
                let laid = match path.first().copied() {
                    Some("setblock") => step("pos")
                        .zip(step("block"))
                        .map(|(p, b)| (literal_cell(&p.tokens).map(|c| (c, c)), b.tokens.concat())),
                    Some("fill") => {
                        step("from")
                            .zip(step("to"))
                            .zip(step("block"))
                            .map(|((f, t), b)| {
                                (
                                    literal_cell(&f.tokens).zip(literal_cell(&t.tokens)),
                                    b.tokens.concat(),
                                )
                            })
                    }
                    Some("place") | Some("clone") => {
                        why.get_or_insert(COPIES);
                        continue;
                    }
                    _ => {
                        why.get_or_insert(NO_BLOCK);
                        continue;
                    }
                };
                let Some((cells, block)) = laid else {
                    why.get_or_insert(NO_BLOCK);
                    continue;
                };
                nonliteral |= cells.is_none();
                if !matters(&block) {
                    why.get_or_insert(INERT);
                    continue;
                }
                let Some((a, z)) = cells else {
                    why.get_or_insert(NOT_LITERAL);
                    continue;
                };
                let lo = [a[0].min(z[0]), a[1].min(z[1]), a[2].min(z[2])];
                let hi = [a[0].max(z[0]), a[1].max(z[1]), a[2].max(z[2])];
                miss = crate::compiler::assembled::region_cells(lo, hi)
                    .find(|c| !may.at(*c).iter().any(|(n, _)| same_to_the_rule(n, &block)));
                if miss.is_some() {
                    break;
                }
                // A literal clause the model covers decides the line.
                why = None;
                break;
            }
            if nonliteral && let Some(src) = authored.file(file) {
                cov.bounded.push((src.to_string(), line.to_string(), None));
            }
            match (miss, why) {
                (Some(c), _) => cov.uncovered.push((file.clone(), line.to_string(), c)),
                (None, Some(w)) => {
                    *cov.excluded.entry(w).or_insert(0) += 1;
                    cov.authored_excluded += usize::from(by_content);
                }
                (None, None) => {
                    cov.covered += 1;
                    cov.authored_covered += usize::from(by_content);
                }
            }
        }
    }
    cov
}

#[cfg(test)]
mod tests;
