//! The full pinned-MC item registry and prefab/anchor metadata, injected into
//! DSL validation via `validate_campaign_with` (spec-0002 / ADR-0004).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use delvewright_dsl::{AnchorRegistry, Diagnostic, EntityRegistry, ItemRegistry, PoolId, PrefabId};
use delvewright_dsl::{DwCode, ExitTier};
use serde::Deserialize;

delvewright_dsl::dw_code! {
    /// `DW0346`: a prefab metadata `*.json` (or `pools.json`) in the prefabs dir
    /// failed to read or parse. Silently skipping it made a bad file surface only as
    /// a baffling downstream `DW0300` "prefab not found"; the parse failure itself is
    /// the information. Reported at **validation tier (exit 1)**; loading continues
    /// for the other files (report-all, not fail-fast).
    ///
    /// A key this delvec does not model is deliberately **not** one of these: it is
    /// kept and reported as [`DW_PREFAB_META_UNKNOWN_KEY`].
    pub const DW_PREFAB_META_INVALID: DwCode = DwCode::new("DW0346", ExitTier::Build, Kind::Validity);
}

delvewright_dsl::dw_code! {
    /// `DW1062` (spec-0122 §7.5): **the prefab library a piece-reading verb was
    /// pointed at is not there.** `--prefabs` (or the default `campaigns/prefabs`,
    /// which exists only in an engine checkout) names a path that does not exist.
    /// Refused at **validation tier (exit 1)** by every compiler verb that reads
    /// pieces, with the sentence [`missing_library`] words, which names
    /// `--prefabs` and `DELVEWRIGHT_PREFABS`. A directory that exists and cannot be
    /// read is not this: it stays an internal fault.
    pub const DW_NO_LIBRARY: DwCode = DwCode::new("DW1062", ExitTier::Build, Kind::Validity);
}

delvewright_dsl::dw_code! {
    /// `DW0543`: a prefab metadata file carries a key this delvec does not model.
    ///
    /// A **warning**, and the severity is the decision. Refusing the document was
    /// the previous behaviour and it was wrong in exactly one direction: a consumer
    /// that is not a document's owner meets new keys as a matter of course — the
    /// content library and the engine version independently — and every forward
    /// addition became a hard failure at the layer with the least context. Ignoring
    /// the key is wrong in the other direction, because the same observation is also
    /// what a misspelled key looks like. So the piece loads, the key survives a
    /// rewrite ([`delvewright_dsl::prefab`]), and the reader says what it saw.
    pub const DW_PREFAB_META_UNKNOWN_KEY: DwCode = DwCode::new("DW0543", ExitTier::Build, Kind::Validity);
}

/// The complete 1.21.11 item registry (1505 ids) plus each item's
/// `minecraft:max_stack_size`, vendored under `data/`.
#[derive(Debug, Clone, serde::Serialize)]
pub struct FullItemRegistry {
    ids: BTreeSet<String>,
    /// Item id → default `minecraft:max_stack_size` (1, 16 or 64 in 1.21.11).
    /// Mojang's own data, regenerated per MC pin by
    /// `tools/maintenance/extract-item-stack-sizes.py` — never a hand-maintained table.
    stack_sizes: BTreeMap<String, u32>,
    /// Item id → its `minecraft:equippable` facts (spec-0067), for the 84 items
    /// that carry the component. Regenerated per MC pin by
    /// `tools/maintenance/extract-item-equippable.py`.
    equippable: BTreeMap<String, delvewright_dsl::Equippable>,
}

/// The vendored `item-equippable-1.21.11.json` document.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemEquippableTable {
    /// Equipment asset id → the layer types its asset declares.
    pub asset_layers: BTreeMap<String, Vec<String>>,
    /// Item id → its `equippable` facts.
    pub items: BTreeMap<String, delvewright_dsl::Equippable>,
}

impl ItemEquippableTable {
    /// Load the vendored 1.21.11 table (embedded at compile time).
    pub fn v1_21_11() -> Self {
        serde_json::from_str(include_str!("../../data/item-equippable-1.21.11.json"))
            .expect("vendored item equippable table is valid JSON of its own shape")
    }
}

impl FullItemRegistry {
    /// Load the vendored 1.21.11 item registry (embedded at compile time).
    pub fn v1_21_11() -> Self {
        let raw = include_str!("../../data/items-1.21.11.json");
        let ids: Vec<String> =
            serde_json::from_str(raw).expect("vendored item registry is valid JSON");
        let raw_sizes = include_str!("../../data/item-stack-sizes-1.21.11.json");
        let stack_sizes: BTreeMap<String, u32> =
            serde_json::from_str(raw_sizes).expect("vendored item stack sizes are valid JSON");
        Self {
            ids: ids.into_iter().collect(),
            stack_sizes,
            equippable: ItemEquippableTable::v1_21_11().items,
        }
    }

    /// Resolve an id to its canonical namespaced form, if known.
    fn canonical(&self, item_id: &str) -> Option<String> {
        if self.ids.contains(item_id) {
            return Some(item_id.to_string());
        }
        // Accept an un-namespaced id by assuming the default `minecraft:` namespace.
        if !item_id.contains(':') {
            let ns = format!("minecraft:{item_id}");
            if self.ids.contains(&ns) {
                return Some(ns);
            }
        }
        None
    }
}

impl ItemRegistry for FullItemRegistry {
    fn contains(&self, item_id: &str) -> bool {
        self.canonical(item_id).is_some()
    }

    fn max_stack_size(&self, item_id: &str) -> Option<u32> {
        self.canonical(item_id)
            .and_then(|id| self.stack_sizes.get(&id).copied())
    }

    fn equippable(&self, item_id: &str) -> delvewright_dsl::EquippableFact<'_> {
        match self.canonical(item_id) {
            None => delvewright_dsl::EquippableFact::Unknown,
            Some(id) => match self.equippable.get(&id) {
                Some(e) => delvewright_dsl::EquippableFact::Equippable(e),
                None => delvewright_dsl::EquippableFact::Plain,
            },
        }
    }
}

/// The block entity type the pinned server makes for a block it places, or
/// `None` for a block that carries none: `data/block-entities-1.21.11.tsv`,
/// measured from the pinned server jar by
/// `tools/maintenance/dump-block-entities.py` (see `data/PROVENANCE.md`).
///
/// The server makes this block entity whenever it places the block — a
/// structure template's barrel, a `setblock` chest, a sign — whether or not the
/// write carries a compound, and saves it with the chunk; a world written
/// without it is not the world the server builds (`DW1040`). `block` is a bare
/// block id (`minecraft:oak_wall_sign`), never a state.
pub fn block_entity_type(block: &str) -> Option<&'static str> {
    static TABLE: std::sync::OnceLock<BTreeMap<&'static str, &'static str>> =
        std::sync::OnceLock::new();
    TABLE
        .get_or_init(|| {
            include_str!("../../data/block-entities-1.21.11.tsv")
                .lines()
                .filter(|l| !l.starts_with('#') && !l.is_empty())
                .map(|l| {
                    l.split_once('\t')
                        .expect("vendored block-entity table rows are `block<TAB>type`")
                })
                .collect()
        })
        .get(block)
        .copied()
}

/// The complete 1.21.11 entity-type registry (157 ids), vendored under `data/`
/// from the same `misode/mcmeta` summary as the item registry (see
/// `data/PROVENANCE.md`). Validates v0.3 wave mobs (`DW0173`).
#[derive(Debug, Clone, serde::Serialize)]
pub struct FullEntityRegistry {
    ids: BTreeSet<String>,
}

impl FullEntityRegistry {
    /// Load the vendored 1.21.11 entity registry (embedded at compile time).
    pub fn v1_21_11() -> Self {
        let raw = include_str!("../../data/entities-1.21.11.json");
        let ids: Vec<String> =
            serde_json::from_str(raw).expect("vendored entity registry is valid JSON");
        Self {
            ids: ids.into_iter().collect(),
        }
    }
}

/// The vendored `entity_type` tag table and its two readers, defined in
/// `delvewright_dsl::registry` and re-exported here so the compiler's callers
/// are unchanged.
///
/// The table moved down to the DSL crate when `DW0382` — a *validation-tier*
/// rule, decidable from the declaration alone — needed it: it asks which bodies
/// vanilla lets patrol, and had been answering from a hand-written five-species
/// array that the pinned game disagreed with. One vendored copy, read by both
/// tiers, is what keeps that from recurring.
pub use delvewright_dsl::registry::{entity_in_tag, entity_tags, namespaced_entity};

impl EntityRegistry for FullEntityRegistry {
    fn contains(&self, entity_id: &str) -> bool {
        if self.ids.contains(entity_id) {
            return true;
        }
        if !entity_id.contains(':') {
            return self.ids.contains(&format!("minecraft:{entity_id}"));
        }
        false
    }
}

/// The complete 1.21.11 `sound_event` registry (1838 ids), vendored under `data/`
/// from the same `misode/mcmeta` summary as the item/entity registries (see
/// `data/PROVENANCE.md`; regenerate with `tools/maintenance/extract-sound-registry.py`).
/// Validates v0.6 `play-sound` / v0.4 `narrate.sound` ids (`DW0326`, spec-0014).
#[derive(Debug, Clone)]
pub struct FullSoundRegistry {
    ids: BTreeSet<String>,
}

impl FullSoundRegistry {
    /// Load the vendored 1.21.11 sound-event registry (embedded at compile time).
    pub fn v1_21_11() -> Self {
        let raw = include_str!("../../data/sounds-1.21.11.json");
        let ids: Vec<String> =
            serde_json::from_str(raw).expect("vendored sound registry is valid JSON");
        Self {
            ids: ids.into_iter().collect(),
        }
    }

    /// True if `sound_id` is a known sound event in the pinned MC version. An
    /// un-namespaced id is resolved under the default `minecraft:` namespace, as
    /// the `playsound` command accepts.
    pub fn contains(&self, sound_id: &str) -> bool {
        if self.ids.contains(sound_id) {
            return true;
        }
        if !sound_id.contains(':') {
            return self.ids.contains(&format!("minecraft:{sound_id}"));
        }
        false
    }
}

/// Per-item combat & sustain numbers for the pinned MC version — Mojang's own
/// `minecraft:attribute_modifiers` / `minecraft:food` default components,
/// vendored under `data/` (see `data/PROVENANCE.md`; regenerate with
/// `tools/maintenance/extract-item-combat-stats.py`). Read by the spec-0023 winnability
/// arithmetic (`compiler::combat`).
///
/// **Absence is a fact, not a gap.** An item with no entry has no combat
/// *attribute* in Mojang's data, which is emphatically not "deals no damage": a
/// bow's damage is projectile code and appears in no vanilla data at all. Callers
/// must treat `None` as *unknown*, never as zero — that distinction is the whole
/// reason `DW0472` (a bound that failed) and `DW0475` (a bound that could not be
/// computed) are two different diagnostics.
#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
pub struct ItemCombat {
    /// The item's `minecraft:attack_damage` modifier — what it ADDS to the
    /// wielder's base attack damage, not the total.
    pub attack_damage: f64,
    /// The item's `minecraft:attack_speed` modifier (negative on every weapon:
    /// it subtracts from the player's base 4.0 attacks/second).
    pub attack_speed: f64,
    /// Armour points contributed when worn.
    pub armor: f64,
    /// Armour toughness contributed when worn.
    pub armor_toughness: f64,
    /// `minecraft:food`'s `nutrition`; 0 for anything that is not food.
    pub nutrition: f64,
}

/// The vendored `item id -> ItemCombat` table.
#[derive(Debug, Clone)]
pub struct ItemCombatRegistry {
    stats: BTreeMap<String, ItemCombat>,
}

impl ItemCombatRegistry {
    /// Load the vendored 1.21.11 combat/sustain table (embedded at compile time).
    pub fn v1_21_11() -> Self {
        let raw = include_str!("../../data/item-combat-1.21.11.json");
        let stats: BTreeMap<String, ItemCombat> =
            serde_json::from_str(raw).expect("vendored item combat table is valid JSON");
        Self { stats }
    }

    /// Mojang's numbers for `item_id`, or `None` when the item contributes none.
    /// An un-namespaced id resolves under the default `minecraft:` namespace.
    pub fn get(&self, item_id: &str) -> Option<ItemCombat> {
        if let Some(s) = self.stats.get(item_id) {
            return Some(*s);
        }
        if !item_id.contains(':') {
            return self.stats.get(&format!("minecraft:{item_id}")).copied();
        }
        None
    }
}

/// How a damage type behaves, straight from Mojang's data: whether armour
/// applies at all (`#minecraft:bypasses_armor` membership) and its `scaling`
/// field, which decides whether the difficulty multipliers touch it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DamageTypeFacts {
    /// True when armour points do not reduce this type at all.
    pub bypasses_armor: bool,
    /// `never` | `when_caused_by_living_non_player` | `always`, verbatim.
    pub scaling: String,
}

impl DamageTypeFacts {
    /// Does a bare `/damage <target> <amount> <type>` — which has **no
    /// attacker** — get scaled by the world difficulty?
    ///
    /// Only `always` does. This is the trap the table exists to close: eight of
    /// the nine types the DSL exposes are `when_caused_by_living_non_player`, so
    /// a scripted `damage` is NOT halved on Easy, whatever the
    /// `WorldDifficulty` doc-comment formula reads like in isolation.
    pub fn scales_without_attacker(&self) -> bool {
        self.scaling == "always"
    }
}

/// The vendored `damage type -> DamageTypeFacts` table.
#[derive(Debug, Clone)]
pub struct DamageTypeRegistry {
    facts: BTreeMap<String, DamageTypeFacts>,
}

impl DamageTypeRegistry {
    /// Load the vendored 1.21.11 damage-type table (embedded at compile time).
    pub fn v1_21_11() -> Self {
        let raw = include_str!("../../data/damage-types-1.21.11.json");
        let facts: BTreeMap<String, DamageTypeFacts> =
            serde_json::from_str(raw).expect("vendored damage type table is valid JSON");
        Self { facts }
    }

    /// Mojang's facts for `type_id`, or `None` if the pinned registry has no
    /// such type.
    pub fn get(&self, type_id: &str) -> Option<&DamageTypeFacts> {
        self.facts.get(type_id)
    }
}

// ---------------------------------------------------------------------------
// Prefab metadata (`prefabs/<name>.json`)
// ---------------------------------------------------------------------------

/// The prefab metadata document, defined once in [`delvewright_dsl::prefab`] and
/// re-exported here under the names this crate has always called it by.
///
/// **This crate does not define the shape and must not.** It used to: a private
/// `PrefabMeta` with `deny_unknown_fields`, which meant that the first
/// grammar-exported prefab carrying a key this engine predated would have failed
/// every campaign build — not one piece, and not a degraded render. The
/// duplication was the defect; adding the missing field names to the copy each
/// time is what made it look like a fixed one.
///
/// The compiler consumes a narrow part of the document (anchors, sockets, the
/// lighting profile, the declared waterline, the face contract). A narrow VIEW
/// is not a reason to re-declare the fields — it is a reason for the accessors
/// below to read only what they read.
pub use delvewright_dsl::prefab::{
    Anchor as AnchorMeta, AnchorRole, Connector, GateAnchor, PrefabMeta, Region,
    SpatialContract as SpatialContractMeta, StructureMeta,
};
/// A face of the piece's face contract, and its opening. The opening is an
/// ordinary [`Region`]; assembly reads it as one.
pub use delvewright_dsl::prefab::{ContractFace as ContractFaceMeta, Region as FaceOpening};

/// One member of a prefab pool: a prefab id, a weight, and a layout role. Roles
/// (`entry`, `connector`, `room`, `terminal`) steer the solver — `entry` seeds
/// the layout, `connector` fills the spine, `room`/`terminal` carry anchors and
/// are placed only when a campaign-referenced anchor requires them.
#[derive(Debug, Clone, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct PoolMember {
    /// The member prefab id (`prefab/<name>`).
    pub prefab: String,
    /// Selection weight (higher = more likely). Defaults to 1.
    #[serde(default = "one")]
    pub weight: u32,
    /// Layout role: `entry` | `connector` | `room` | `terminal`.
    pub role: String,
}

fn one() -> u32 {
    1
}

/// The on-disk `prefabs/pools.json` shape: pool id → members.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct PoolsFile {
    pools: BTreeMap<String, PoolDef>,
}

/// One pool definition (its member list).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct PoolDef {
    members: Vec<PoolMember>,
}

/// The suffix that marks a gate report beside a piece: `<id>.report.json`.
/// Written by `delvec grammar expand` and `delvec detail`; never prefab metadata.
pub const REPORT_SUFFIX: &str = ".report.json";

/// Which files in a prefab library are prefab DOCUMENTS — the one rule every
/// walker of a library directory reads (the registry, `delvec viewer`'s page
/// builder, `delvec render batch`).
///
/// A document is a `*.json` that is neither the pool declaration
/// ([`delvewright_dsl::prefab::POOLS_FILE`]) nor a gate report (`<id>`
/// [`REPORT_SUFFIX`]). Both are told apart by NAME. The grammar's expander and
/// `delvec detail` write `<id>.report.json` beside the piece they froze (the
/// gates it passed, the measurements it was taken at); a walker that reads one
/// as metadata refuses a library the compiler builds. The suffix is the full
/// `.report.json`, so a metadata file whose stem merely contains `report` is
/// still a document.
pub fn is_prefab_document(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()) == Some("json")
        && path.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
            n != delvewright_dsl::prefab::POOLS_FILE && !n.ends_with(REPORT_SUFFIX)
        })
}

/// Loads and caches prefab metadata from a `prefabs/` directory, and answers
/// anchor / pool / lighting queries for DSL validation and analysis.
#[derive(Debug, Clone, serde::Serialize)]
pub struct PrefabRegistry {
    by_id: BTreeMap<String, PrefabMeta>,
    anchor_names: BTreeMap<String, BTreeSet<String>>,
    /// Declared prefab-pool ids (the keys of `pools.json`). A `prefab_pool` ref
    /// to a pool absent here is reported unknown (`DW0161`).
    pools: BTreeSet<String>,
    /// Pool id → its member pieces (weights + roles), consumed by the solver.
    pool_members: BTreeMap<String, Vec<PoolMember>>,
    /// Per-file load failures (`DW0346`) collected by [`Self::load_dir`] —
    /// surfaced by the CLI at validation tier, never silently dropped.
    load_diagnostics: Vec<Diagnostic>,
    /// The library's rigs (spec-0082 §3.1), `rig/<name>` → the parsed
    /// `rigs/<name>/rig.json`, or the parse error. A rig is refused where an
    /// assembly names it (`DW0935`), never at load: a library may hold a rig
    /// no campaign uses.
    rigs: BTreeMap<String, Result<delvewright_dsl::rig::Rig, String>>,
}

/// **The library a verb was pointed at is not there** (spec-0122 §7.5): the
/// sentence every verb that reads pieces prints when `--prefabs` names a path
/// that does not exist — the ordinary state of a creator's working directory,
/// where the default `campaigns/prefabs` is a development checkout's symlink
/// and nothing else. `None` when the path exists, so an unreadable directory
/// that IS there stays the internal fault it is.
///
/// One implementation: the compiler's verbs print it as [`DW_NO_LIBRARY`] at exit 1,
/// the admission surface inside its own input diagnostic at its own exit, and
/// neither words the remedy itself.
#[must_use]
pub fn missing_library(dir: &Path) -> Option<String> {
    if dir.exists() {
        return None;
    }
    Some(format!(
        "no prefab library at `{}`: this verb reads pieces, and the path it was given does not \
         exist. Pass the library with `--prefabs <dir>` — a creator's session names it in \
         `DELVEWRIGHT_PREFABS`, so `--prefabs \"$DELVEWRIGHT_PREFABS\"`. The default \
         `campaigns/prefabs` exists only in an engine checkout with the content repository \
         linked at `campaigns/`.",
        dir.display()
    ))
}

impl PrefabRegistry {
    /// Load every `*.json` prefab metadata file in `dir`. An optional
    /// `pools.json` (`{ "pools": { "pool/<name>": { "members": [...] } } }`)
    /// declares prefab pools and their member pieces. Returns the loaded
    /// registry; errors only on an unreadable directory.
    ///
    /// A file that fails to read or parse is **not** silently skipped: it
    /// yields a `DW0346` in [`Self::load_diagnostics`] naming the file and the
    /// serde error, and loading continues for the other files (report-all, not
    /// fail-fast). Before this, an older `delvec` meeting newer metadata (an
    /// unknown field under `deny_unknown_fields`) dropped the prefab on the
    /// floor and only failed much later as a baffling `DW0300` "prefab not
    /// found".
    pub fn load_dir(dir: &Path) -> std::io::Result<Self> {
        let mut by_id: BTreeMap<String, PrefabMeta> = BTreeMap::new();
        let mut anchor_names: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut pools: BTreeSet<String> = BTreeSet::new();
        let mut pool_members: BTreeMap<String, Vec<PoolMember>> = BTreeMap::new();
        let mut load_diagnostics: Vec<Diagnostic> = Vec::new();
        // Sort entries for deterministic load order (and diagnostic order).
        let mut paths: Vec<PathBuf> = Vec::new();
        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            // Every prefab document, and the pool declaration read below by
            // name; a gate report is neither (`is_prefab_document`).
            let pools_file = path.file_name().and_then(|n| n.to_str())
                == Some(delvewright_dsl::prefab::POOLS_FILE);
            if !(is_prefab_document(&path) || pools_file) {
                continue;
            }
            paths.push(path);
        }
        paths.sort();
        for path in paths {
            // The file name only (never an absolute path) — stable across
            // machines, and the prefabs dir is a single flat directory.
            let file = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("<non-utf8 filename>")
                .to_string();
            let mut fail = |what: String| {
                load_diagnostics.push(Diagnostic::error(
                    DW_PREFAB_META_INVALID,
                    "prefabs",
                    file.clone(),
                    format!(
                        "prefab metadata `{file}` {what} — the document is malformed for this \
                         delvec: a required block is absent, or a value is of the wrong type. \
                         (A key this delvec has never heard of is NOT this: unknown keys are \
                         kept and reported as `DW0543`.) The file is skipped; every other \
                         prefab still loads."
                    ),
                ));
            };
            let raw = match std::fs::read_to_string(&path) {
                Ok(raw) => raw,
                Err(e) => {
                    fail(format!("cannot be read: {e}"));
                    continue;
                }
            };
            if file == delvewright_dsl::prefab::POOLS_FILE {
                match serde_json::from_str::<PoolsFile>(&raw) {
                    Ok(pf) => {
                        for (id, def) in pf.pools {
                            pools.insert(id.clone());
                            pool_members.insert(id, def.members);
                        }
                    }
                    Err(e) => fail(format!("does not parse as a pools file: {e}")),
                }
                continue;
            }
            // Both packagings — one template, or a tile set past the vanilla
            // 48-per-axis cap — are the same document and are read by the one
            // reader that defines it (`PrefabMeta::from_json`, which also
            // refuses a manifest that does not tile its own zone). A private
            // shape test here was what made a tiled zone unbuildable: the
            // registry knew what the document was and answered `DW0346`, so a
            // campaign could produce a zone and not build a world out of it.
            match PrefabMeta::from_json(&raw) {
                Ok(meta) => {
                    // A key this delvec does not model is kept, not refused —
                    // and not silent either. It is one of exactly two things: a
                    // library newer than this engine, or a typo, and the reader
                    // cannot tell them apart. Saying so is the whole of what a
                    // consumer is entitled to do about it; refusing was the
                    // defect this diagnostic replaces.
                    let unknown = meta.unknown_keys();
                    if !unknown.is_empty() {
                        let named = unknown
                            .iter()
                            .map(|(owner, key)| {
                                if owner.is_empty() {
                                    format!("`{key}`")
                                } else {
                                    format!("`{key}` (on anchor `{owner}`)")
                                }
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                        load_diagnostics.push(Diagnostic::warning(
                            DW_PREFAB_META_UNKNOWN_KEY,
                            "prefabs",
                            file.clone(),
                            format!(
                                "prefab metadata `{file}` carries {} key(s) this delvec does not \
                                 model: {named}. The piece loads and the key is preserved on any \
                                 rewrite, so this is not a failure — but it is one of two things \
                                 and this delvec cannot tell which: the library is NEWER than \
                                 this engine (upgrade delvec to consume the key), or the key is \
                                 a misspelling of one this document does define, in which case \
                                 whatever it was meant to say is not being said.",
                                unknown.len()
                            ),
                        ));
                    }
                    let names: BTreeSet<String> = meta.anchors.keys().cloned().collect();
                    anchor_names.insert(meta.prefab_id.clone(), names);
                    by_id.insert(meta.prefab_id.clone(), meta);
                }
                Err(e) => fail(format!("does not parse as prefab metadata: {e}")),
            }
        }
        let rigs = load_rigs(dir)?;
        Ok(Self {
            by_id,
            anchor_names,
            pools,
            pool_members,
            load_diagnostics,
            rigs,
        })
    }

    /// Add one rig to the registry under `rig/<name>`, replacing any of the
    /// same id — the rig half of [`Self::insert`], for a judgement over a rig
    /// that is not on disk.
    pub fn insert_rig(&mut self, id: &str, rig: Result<delvewright_dsl::rig::Rig, String>) {
        self.rigs.insert(id.to_string(), rig);
    }

    /// **Every rig this library holds**, id and parse result, in id order.
    pub fn rigs(
        &self,
    ) -> impl Iterator<Item = (&String, &Result<delvewright_dsl::rig::Rig, String>)> {
        self.rigs.iter()
    }

    /// Add one piece to the registry, replacing any piece of the same id.
    ///
    /// The registry is otherwise read off a directory, and this is the one way a
    /// piece that is not on disk yet enters it: `delvec detail` judges the piece
    /// it is about to write — `DW0843`–`DW0845` — against the library
    /// plus that piece, **before** any file exists, with the same `detail::check`
    /// validation runs afterwards. The anchor index is kept in step so the
    /// binding checks read the piece exactly as they would read it from disk.
    pub fn insert(&mut self, meta: PrefabMeta) {
        let names: BTreeSet<String> = meta.anchors.keys().cloned().collect();
        self.anchor_names.insert(meta.prefab_id.clone(), names);
        self.by_id.insert(meta.prefab_id.clone(), meta);
    }

    /// Per-file load failures (`DW0346`) from [`Self::load_dir`]. The CLI folds
    /// these into the validation diagnostics (exit 1) on every
    /// `validate`/`analyze`/`build`.
    pub fn load_diagnostics(&self) -> &[Diagnostic] {
        &self.load_diagnostics
    }

    /// The metadata for a prefab id (`prefab/<name>`), if loaded.
    pub fn get(&self, prefab_id: &str) -> Option<&PrefabMeta> {
        self.by_id.get(prefab_id)
    }

    /// **Every prefab this registry loaded**, id and document, in id order.
    ///
    /// A library sweep needs the population and not one lookup at a time: a
    /// checker that can only ask about a piece it already knows the name of
    /// cannot state a denominator, and a denominator is what makes a green
    /// sweep evidence rather than a shape.
    pub fn all(&self) -> impl Iterator<Item = (&String, &PrefabMeta)> {
        self.by_id.iter()
    }

    /// **Every pool this library declares**, in id order — the population a
    /// library-wide verdict states its denominator over.
    pub fn pool_ids(&self) -> Vec<String> {
        self.pool_members.keys().cloned().collect()
    }

    /// The member pieces of a prefab pool (`pool/<name>`), if declared.
    pub fn pool(&self, pool_id: &str) -> Option<&[PoolMember]> {
        self.pool_members.get(pool_id).map(|v| v.as_slice())
    }

    /// **What one piece says about a gate anchor**, asked of the ONE authority
    /// ([`PrefabMeta::gate_anchor`]) so that this crate never reads
    /// `region`/`block` off an anchor itself.
    ///
    /// `Ok(None)` covers both "this piece does not declare the name" and "it
    /// declares it, and it is not a gate" — neither is something content can
    /// fill, and no caller has ever needed to tell them apart.
    pub fn gate_anchor_in(
        &self,
        prefab_id: &str,
        anchor_name: &str,
    ) -> Result<Option<GateAnchor>, String> {
        match self.by_id.get(prefab_id) {
            Some(meta) => meta.gate_anchor(anchor_name),
            None => Ok(None),
        }
    }

    /// The prefab ids `area` can place: its bare `prefab`, or every member of
    /// its `prefab_pool`.
    ///
    /// **The denominator every campaign-scoped question about pieces owes.** The
    /// gate-anchor check used to scan `by_id` — the whole library, every `*.json`
    /// in the prefabs dir — and so answered about pieces this campaign cannot
    /// place. Two pieces belonging to no area of the campaign declared an anchor
    /// of the name a shortcut addressed, and `DW0343` passed on their word: a
    /// gate check that answered `yes` about a different building. The rule the
    /// old doc comment stated — *whichever member the solver places can be
    /// sealed* — was right, and the code asked it of a larger world than the
    /// solver draws from.
    pub fn area_pieces(&self, area: &delvewright_dsl::Area) -> Vec<String> {
        if let Some(prefab) = &area.prefab {
            return vec![prefab.as_str().to_string()];
        }
        match area
            .prefab_pool
            .as_ref()
            .and_then(|p| self.pool(p.as_str()))
        {
            Some(members) => members.iter().map(|m| m.prefab.clone()).collect(),
            None => Vec::new(),
        }
    }

    /// The trigger block declared by the `anchor/trap` marker `anchor_name`, if any
    /// prefab declares one. `None` when no prefab providing the anchor declares a
    /// `trigger_block` — which is what makes a flag gate on that trap `DW0363`.
    /// First match in prefab-id order (deterministic; a `BTreeMap` walk).
    pub fn trap_trigger_block(&self, anchor_name: &str) -> Option<&str> {
        self.by_id.values().find_map(|meta| {
            meta.anchors
                .get(anchor_name)
                .and_then(|am| am.trigger_block.as_deref())
        })
    }

    /// **Whether one piece declares `anchor_name` at all**, asked of the ONE
    /// authority so no caller reads `PrefabMeta::anchors` for itself. Unlike
    /// [`PrefabRegistry::gate_anchor_in`] this asks nothing about what the
    /// anchor is FOR — a point, a gate region, a marker all answer yes — because
    /// the question "does this building answer to this name" is about the name.
    /// A piece the registry does not hold declares nothing.
    pub fn declares_anchor(&self, prefab_id: &str, anchor_name: &str) -> bool {
        self.by_id
            .get(prefab_id)
            .is_some_and(|meta| meta.anchors.contains_key(anchor_name))
    }

    /// The prefab ids in `pool_id` that declare `anchor_name` in their metadata.
    pub fn pool_prefabs_with_anchor(&self, pool_id: &str, anchor_name: &str) -> Vec<String> {
        let Some(members) = self.pool_members.get(pool_id) else {
            return Vec::new();
        };
        members
            .iter()
            .filter(|m| {
                self.by_id
                    .get(&m.prefab)
                    .is_some_and(|meta| meta.anchors.contains_key(anchor_name))
            })
            .map(|m| m.prefab.clone())
            .collect()
    }
}

impl AnchorRegistry for PrefabRegistry {
    fn anchors_for(&self, prefab: &PrefabId) -> Option<&BTreeSet<String>> {
        self.anchor_names.get(prefab.as_str())
    }

    fn has_pool(&self, pool: &PoolId) -> bool {
        self.pools.contains(pool.as_str())
    }

    /// This registry IS the library — every `*.json` in the prefabs dir the run
    /// was pointed at — so it answers, and `Some(false)` means the piece is not
    /// there (`DW0856`). A file that failed to parse is `DW0346` and is absent
    /// from `by_id`, so it answers `Some(false)` too; that is the intended
    /// order, since the campaign's binding really cannot be honoured and both
    /// diagnostics are reported together.
    fn has_prefab(&self, prefab: &PrefabId) -> Option<bool> {
        Some(self.by_id.contains_key(prefab.as_str()))
    }

    /// This registry IS the library, so a rig it does not hold is missing.
    fn rig(&self, rig: &delvewright_dsl::RigId) -> delvewright_dsl::rig::RigLookup<'_> {
        use delvewright_dsl::rig::RigLookup;
        match self.rigs.get(rig.as_str()) {
            None => RigLookup::Missing,
            Some(Err(e)) => RigLookup::Malformed(e),
            Some(Ok(r)) => RigLookup::Found(r),
        }
    }
}

/// Read `<dir>/rigs/<name>/rig.json` for every subdirectory of `<dir>/rigs`
/// (spec-0082 §3.1), in name order. An absent `rigs/` is a library with no
/// rig; a subdirectory without a readable `rig.json` is recorded as that
/// rig's error, so an assembly naming it is refused with the reason.
fn load_rigs(
    dir: &Path,
) -> std::io::Result<BTreeMap<String, Result<delvewright_dsl::rig::Rig, String>>> {
    let mut out = BTreeMap::new();
    let root = dir.join(delvewright_dsl::rig::RIGS_DIR);
    if !root.is_dir() {
        return Ok(out);
    }
    let mut names: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(&root)? {
        let entry = entry?;
        if entry.path().is_dir()
            && let Some(n) = entry.file_name().to_str()
        {
            names.push(n.to_string());
        }
    }
    names.sort();
    for name in names {
        let file = root.join(&name).join(delvewright_dsl::rig::RIG_FILE);
        let parsed = match std::fs::read_to_string(&file) {
            Ok(raw) => delvewright_dsl::rig::parse(&raw),
            Err(e) => Err(format!(
                "`{}/{name}/{}` cannot be read: {e}",
                delvewright_dsl::rig::RIGS_DIR,
                delvewright_dsl::rig::RIG_FILE
            )),
        };
        out.insert(format!("rig/{name}"), parsed);
    }
    Ok(out)
}

/// **A pinned registry, by its name in the game** (spec-0144 §3): the ids the
/// pinned 1.21.11 game registers under `name` (namespaced, sorted; a tag
/// registry `tag/<registry>` holds tag ids without the `#`), or `None` for a
/// registry this tree does not vendor. The one entry point every check that
/// asks "is this id in the pinned registry `name`" goes through.
///
/// A registry the tree already vendors for another reader is answered from
/// that file ([`ROUTED`]); every other one is read from
/// `data/registries-1.21.11.json`, written by
/// `tools/maintenance/extract-pinned-registries.py`. No registry is vendored
/// twice.
pub fn pinned(name: &str) -> Option<&'static BTreeSet<String>> {
    static VENDORED: std::sync::LazyLock<BTreeMap<String, BTreeSet<String>>> =
        std::sync::LazyLock::new(|| {
            let mut all: BTreeMap<String, BTreeSet<String>> =
                serde_json::from_str(include_str!("../../data/registries-1.21.11.json"))
                    .expect("the vendored registries are a map of id lists");
            for (registry, ids) in routed() {
                let prior = all.insert(registry.to_string(), ids);
                assert!(prior.is_none(), "`{registry}` is vendored twice");
            }
            all
        });
    VENDORED.get(name)
}

/// The registries [`pinned`] answers from a file another reader already
/// vendors, with that file.
pub const ROUTED: &[(&str, &str)] = &[
    ("block", "crates/dsl/data/blocks-1.21.11.json"),
    (
        "damage_type",
        "crates/delvec/data/damage-types-1.21.11.json",
    ),
    (
        "enchantment",
        "crates/dsl/src/registry.rs (ENCHANTMENT_IDS_1_21_11)",
    ),
    ("entity_type", "crates/delvec/data/entities-1.21.11.json"),
    ("item", "crates/delvec/data/items-1.21.11.json"),
    (
        "mob_effect",
        "crates/dsl/src/registry.rs (EFFECT_IDS_1_21_11)",
    ),
    ("particle_type", "crates/dsl/data/particles-1.21.11.json"),
    ("sound_event", "crates/delvec/data/sounds-1.21.11.json"),
    (
        "tag/entity_type",
        "crates/dsl/data/entity-tags-1.21.11.json",
    ),
];

/// The routed registries' ids, read from the files [`ROUTED`] names.
fn routed() -> Vec<(&'static str, BTreeSet<String>)> {
    let list = |raw: &str| -> BTreeSet<String> {
        serde_json::from_str::<Vec<String>>(raw)
            .expect("a vendored id list")
            .into_iter()
            .collect()
    };
    let keys = |raw: &str| -> BTreeSet<String> {
        serde_json::from_str::<BTreeMap<String, serde_json::Value>>(raw)
            .expect("a vendored id map")
            .into_keys()
            .collect()
    };
    let consts = |ids: &[&str]| -> BTreeSet<String> { ids.iter().map(|s| s.to_string()).collect() };
    let out = vec![
        (
            "block",
            delvewright_dsl::blocks::BlockRegistry::v1_21_11()
                .ids()
                .map(delvewright_dsl::perception::namespaced)
                .collect(),
        ),
        (
            "damage_type",
            keys(include_str!("../../data/damage-types-1.21.11.json")),
        ),
        (
            "enchantment",
            consts(delvewright_dsl::ENCHANTMENT_IDS_1_21_11),
        ),
        (
            "entity_type",
            list(include_str!("../../data/entities-1.21.11.json")),
        ),
        ("item", list(include_str!("../../data/items-1.21.11.json"))),
        ("mob_effect", consts(delvewright_dsl::EFFECT_IDS_1_21_11)),
        (
            "particle_type",
            delvewright_dsl::perception::particle_registry()
                .keys()
                .cloned()
                .collect(),
        ),
        (
            "sound_event",
            list(include_str!("../../data/sounds-1.21.11.json")),
        ),
        (
            "tag/entity_type",
            delvewright_dsl::entity_tags().keys().cloned().collect(),
        ),
    ];
    debug_assert_eq!(
        out.iter().map(|(n, _)| *n).collect::<Vec<_>>(),
        ROUTED.iter().map(|(n, _)| *n).collect::<Vec<_>>()
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Every pinned registry has the count the pinned summary holds**
    /// (`registries/data.min.json` of misode/mcmeta `1.21.11-summary`, sha256
    /// `7efb1849…`): the vendored file's and every routed one's, so a routed
    /// file that is a subset of its registry is red.
    #[test]
    fn every_pinned_registry_holds_the_summarys_count() {
        let expected: &[(&str, usize)] = &[
            ("advancement", 1584),
            ("attribute", 35),
            ("block", 1166),
            ("damage_type", 50),
            ("data_component_type", 104),
            ("enchantment", 43),
            ("enchantment_effect_component_type", 31),
            ("enchantment_entity_effect_type", 15),
            ("enchantment_location_based_effect_type", 16),
            ("entity_type", 157),
            ("item", 1505),
            ("loot_condition_type", 19),
            ("mob_effect", 40),
            ("particle_type", 115),
            ("point_of_interest_type", 21),
            ("recipe", 1470),
            ("sound_event", 1838),
            ("tag/block", 204),
            ("tag/enchantment", 22),
            ("tag/entity_type", 46),
            ("tag/item", 198),
            ("tag/point_of_interest_type", 3),
            ("tag/worldgen/biome", 68),
            ("tag/worldgen/structure", 20),
            ("test_instance", 1),
            ("trigger_type", 58),
            ("worldgen/biome", 65),
            ("worldgen/configured_feature", 224),
            ("worldgen/structure", 34),
            ("worldgen/template_pool", 188),
        ];
        for (name, n) in expected {
            let got = pinned(name).unwrap_or_else(|| panic!("`{name}` is not vendored"));
            assert_eq!(got.len(), *n, "`{name}`");
            assert!(
                got.iter().all(|id| id.starts_with("minecraft:")),
                "`{name}`"
            );
        }
        println!("pinned registries: {} answered by `pinned`", expected.len());
        assert!(pinned("no_such_registry").is_none());
    }

    /// The library's one naming rule, on every shape it decides: a piece's
    /// metadata is a document; the pool declaration and a gate report are not;
    /// a stem that merely contains `report` is; a template is not.
    #[test]
    fn which_files_are_prefab_documents() {
        for (name, is_doc) in [
            ("keep-gate-room.json", true),
            ("doune-castle.json", true),
            ("report.json", true),
            ("reportage.json", true),
            ("pools.json", false),
            ("vesperhold.report.json", false),
            ("keep-gate-room.nbt", false),
            ("seating-limits.toml", false),
        ] {
            assert_eq!(
                is_prefab_document(Path::new("prefabs").join(name).as_path()),
                is_doc,
                "{name}"
            );
        }
    }

    /// The block-entity table is the pinned jar's, read two ways. Its type set
    /// is the `minecraft:block_entity_type` registry the pinned server's own
    /// data generator reports (`java -DbundlerMainClass=net.minecraft.data.Main
    /// -jar server.jar --reports`, `reports/registries.json`: 49 entries), less
    /// `minecraft:piston`, which only `moving_piston` carries and which no
    /// `newBlockEntity` makes. Every block it names is a block of the pinned
    /// registry, and the count its header states is its row count.
    #[test]
    fn the_block_entity_table_is_the_pinned_registry() {
        let raw = include_str!("../../data/block-entities-1.21.11.tsv");
        let rows: Vec<(&str, &str)> = raw
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
            .map(|l| l.split_once('\t').unwrap())
            .collect();
        let types: BTreeSet<String> = rows.iter().map(|(_, t)| t.to_string()).collect();
        let reported: BTreeSet<String> = [
            "banner",
            "barrel",
            "beacon",
            "bed",
            "beehive",
            "bell",
            "blast_furnace",
            "brewing_stand",
            "brushable_block",
            "calibrated_sculk_sensor",
            "campfire",
            "chest",
            "chiseled_bookshelf",
            "command_block",
            "comparator",
            "conduit",
            "copper_golem_statue",
            "crafter",
            "creaking_heart",
            "daylight_detector",
            "decorated_pot",
            "dispenser",
            "dropper",
            "enchanting_table",
            "end_gateway",
            "end_portal",
            "ender_chest",
            "furnace",
            "hanging_sign",
            "hopper",
            "jigsaw",
            "jukebox",
            "lectern",
            "mob_spawner",
            "piston",
            "sculk_catalyst",
            "sculk_sensor",
            "sculk_shrieker",
            "shelf",
            "shulker_box",
            "sign",
            "skull",
            "smoker",
            "structure_block",
            "test_block",
            "test_instance_block",
            "trapped_chest",
            "trial_spawner",
            "vault",
        ]
        .into_iter()
        .filter(|t| *t != "piston")
        .map(|t| format!("minecraft:{t}"))
        .collect();
        assert_eq!(
            types, reported,
            "the table's types are not the reported registry's"
        );
        let classified: serde_json::Value =
            serde_json::from_str(include_str!("../../data/block-classification-1.21.11.json"))
                .unwrap();
        for (b, _) in &rows {
            assert!(
                classified["blocks"].get(*b).is_some(),
                "{b} is no pinned block"
            );
        }
        let stated = format!("# {} of 1166 blocks", rows.len());
        assert!(
            raw.contains(&stated),
            "the header states another row count than {}",
            rows.len()
        );
        assert_eq!(
            block_entity_type("minecraft:oak_wall_sign"),
            Some("minecraft:sign")
        );
        assert_eq!(
            block_entity_type("minecraft:red_shulker_box"),
            Some("minecraft:shulker_box")
        );
        assert_eq!(block_entity_type("minecraft:stone"), None);
        assert_eq!(block_entity_type("minecraft:moving_piston"), None);
    }

    /// The vendored stack-size table must cover EXACTLY the vendored item
    /// registry. Both come from the same 1.21.11 summary, so a regeneration that
    /// updates one and not the other would silently turn `DW0436` off for the
    /// items it forgot — a check that stops checking without failing.
    #[test]
    fn the_stack_size_table_covers_exactly_the_item_registry() {
        let r = FullItemRegistry::v1_21_11();
        let sized: BTreeSet<&String> = r.stack_sizes.keys().collect();
        let known: BTreeSet<&String> = r.ids.iter().collect();
        assert_eq!(sized, known, "item registry and stack-size table disagree");
        assert_eq!(r.ids.len(), 1505);
    }

    /// Stack sizes are Mojang's, per item — not a 1-vs-64 folk rule. 1.21.11 uses
    /// exactly three caps.
    #[test]
    fn stack_sizes_are_the_pinned_vanilla_caps() {
        let r = FullItemRegistry::v1_21_11();
        assert_eq!(r.max_stack_size("minecraft:rabbit_stew"), Some(1));
        assert_eq!(r.max_stack_size("minecraft:ender_pearl"), Some(16));
        assert_eq!(r.max_stack_size("minecraft:cooked_cod"), Some(64));
        // Un-namespaced ids resolve under `minecraft:`, like `contains`.
        assert_eq!(r.max_stack_size("rabbit_stew"), Some(1));
        // An unknown item has no cap to report (its own diagnostic is `DW0143`).
        assert_eq!(r.max_stack_size("minecraft:not_an_item"), None);
        let caps: BTreeSet<u32> = r.stack_sizes.values().copied().collect();
        assert_eq!(caps, BTreeSet::from([1, 16, 64]));
    }
}
