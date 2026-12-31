//! Deterministic emission of the `<out>/` build tree (spec-0002).
//!
//! All gameplay wiring is compiler-generated (ADR-0001): the LLM never writes
//! mcfunction. Output is a `BTreeMap<path, bytes>` so ordering is defined
//! (ADR-0006); `manifest.json` hashes make the double-build gate a one-line
//! comparison.
//!
//! JSON is serialized with `serde_json` (default `BTreeMap` maps → sorted keys)
//! plus a trailing newline; mcfunction bodies are built line-by-line. No
//! wall-clock, hostname, locale or absolute path enters any byte — and no
//! ambient state either: every value a build writes is a function of the
//! documents, prefabs and flags it was handed, never of where it was launched
//! from or what happens to sit above that directory.

use crate::compiler::failure::Failure;

use delvewright_dsl::Verb;

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use sha2::{Digest, Sha256};

use crate::compiler::commands::{CommandError, CommandTree};

use crate::compiler::plan::{
    self, Plan, ResolvedAnchor, Step, campaign_start_quests, obj_score, objective_effects,
    objective_quest, quest_active_score, quest_score,
};

use crate::compiler::{DELVEC_VERSION, MC_VERSION, PACK_FORMAT};

use delvewright_dsl::{
    CompareOp, EquipItem, EquipSlot, Gate, MobEquipment, Objective, QuestEffect, StateCompare,
    StateId, StateScope, Trigger,
};

use delvewright_dsl::{DwCode, ExitTier};

mod actor;
mod advancement;
mod atmosphere;
pub mod bench;
mod board;
mod boundary;
mod branch;
mod cast;
pub(crate) mod census;
mod checkpoint;
mod checks;
pub(crate) use checks::{judges_world, names_a_batch};
mod class;
mod condition;
mod confirm;
mod document;
mod facts;
mod player;
pub(crate) use condition::CONDITION_TICK_FN;
pub(crate) use confirm::{CF_OPEN, confirm_answers};
mod coords;
mod cutscene;
mod dialogue;
mod economy;
mod effect;
mod ending;
mod equipment;
mod firework;
mod functions;
pub(crate) mod grant;
pub(super) mod guidance;
mod holders;
mod lane;
mod lethal;
mod lightning;
mod limit;
mod r#loop;
mod loot;
mod manifest;
mod mode;
mod mount;
mod moves;
mod npc;
mod objective;
mod onkill;
mod packtest;
mod race;
pub use packtest::{AbsentBinding, PartyBinding, absent_binding, party_binding};
mod piece;
mod placement;
mod press;
pub use press::gate_blocks;
mod proofs;
mod pulse;
mod quest;
mod quorum;
mod removal;
mod respawn;
mod routes;
mod seal;
mod sequence;
mod server;
mod shortcut;
mod sign;
mod stack;
mod stake;
mod state;
mod stealth;
mod teleport;
#[cfg(test)]
mod tests;
mod text;
mod timed_gate;
mod trap;
mod trigger;
mod vehicle;
mod wave;
mod world;

use actor::*;
use advancement::*;
pub use atmosphere::*;
use board::*;
pub use boundary::*;
pub use branch::*;
use cast::*;
use checkpoint::*;
use class::*;
pub(crate) use coords::*;
pub(crate) use cutscene::*;
pub use dialogue::*;
use economy::*;
pub use effect::*;
use ending::*;
pub(crate) use equipment::*;
use firework::*;
use functions::*;
use grant::*;
use holders::*;
use lane::*;
pub(crate) use lethal::caught_selector;
use lethal::*;
use lightning::*;
use limit::*;
use r#loop::*;
use loot::*;
use manifest::*;
pub(crate) use mode::*;
use mount::*;
use moves::*;
pub(crate) use npc::*;
use objective::*;
use onkill::*;
pub use piece::*;
use press::*;
use proofs::*;
use pulse::*;
use quest::*;
pub(crate) use race::*;
use removal::*;
use respawn::*;
use seal::*;
use sequence::*;
pub use server::*;
use shortcut::*;
use sign::*;
use stake::*;
use state::*;
pub use stealth::*;
use teleport::*;
pub use text::*;
use timed_gate::*;
use trap::*;
use trigger::*;
use vehicle::*;
use wave::*;
pub(crate) use wave::{party_size, party_threshold};
use world::*;

pub use crate::compiler::check::Mode;
use crate::compiler::check::{Checks, Derived, PlayerTree, Reads, Underivable};
pub use player::TRACE;

/// The emitted build tree: relative path → file bytes.
pub type BuildOutput = BTreeMap<String, Vec<u8>>;

/// **The most decompressed template decoded at once** when the shipped
/// templates are re-encoded as placed and read for their sentinels
/// (ADR-0037 §5 item 3): the templates are taken in waves whose decompressed
/// sizes sum to at most this (a template larger than it is a wave of its
/// own), so the transient — a decoded tree many times its bytes — stands at
/// most this many bytes' worth at a time instead of once per thread. A
/// constant of the engine, never of the map or the host; it changes how long
/// the stage takes and never what it emits.
pub const TEMPLATE_DECODE_BYTES: usize = 16 << 20;

/// Why a build failed. Either emitted vanilla commands failed the command-tree
/// validator, or a geometry/navigation check raised a `DW03xx` diagnostic
/// (`DW0307` unroutable `move-npc`, `DW0308` cutscene camera clipping a solid).
#[derive(Debug, serde::Serialize)]
pub enum BuildFailure {
    /// One or more emitted `.mcfunction` commands failed validation.
    Validation(Vec<CommandError>),
    /// A coded build diagnostic (exit 3), printed like a solver `DW03xx` error.
    Diagnostic {
        /// The stable diagnostic code.
        code: DwCode,
        /// Human-readable explanation.
        message: String,
    },
}

delvewright_dsl::dw_code! {
    /// `DW0312`: a `spawn-wave` needs more standable spawn cells near its anchor than
    /// the anchor's own assembled room provides. Wave-mob placement seats
    /// each mob on a compiler-validated standable cell confined to that room; when the
    /// wave's mob count exceeds the room's footing, the build fails here rather than
    /// letting mobs pile into blocks or spill across a socket seam. Analysis-tier
    /// (exit 2, like reachability `DW02xx`): the fix is a content-design capacity
    /// choice — shrink the wave or use a larger room — not a compiler/geometry defect.
    /// The wave's declared count is the claim: a derivation that seats fewer bodies
    /// than it declares records a shortfall, which only a claim's code may be.
    pub const DW_WAVE_NO_ROOM: DwCode = DwCode::new("DW0312", ExitTier::Analysis, Kind::Claim(Claim::Declared));
}

delvewright_dsl::dw_code! {
    /// `DW0310`: a `spawn-wave` references a wave whose spawn anchor resolves in no
    /// assembled area, so the emitted `function <ns>:spawn_<wave>` call would dangle
    /// and the wave never spawn (see [`check_wave_spawns`]).
    ///
    /// It was the workspace's last bare `"DWxxxx"` string literal in a code position
    /// — every other code already went through a named constant — and typing the
    /// codes is what turned that from a style difference into a compile error.
    pub const DW_WAVE_SPAWN_UNRESOLVED: DwCode = DwCode::new("DW0310", ExitTier::Build, Kind::Validity);
}

delvewright_dsl::dw_code! {
    /// `DW0387`: a `summon: aggro-edge` wave (spec-0016 §6) whose perception ring
    /// offers too few valid cells. The ring is the standable, walk-reachable,
    /// line-of-sight cells at a mob's own `follow_range` from the defended anchor;
    /// with fewer of them than the wave has mobs there is nowhere legal to
    /// materialize. This is an error and not a silent short spawn on purpose — the
    /// round-1 lesson was a "kill" objective whose wave never fully appeared, so the
    /// countdown could never reach zero and the delve soft-locked with every other
    /// proof green.
    pub const DW_AGGRO_EDGE_NO_RING: DwCode = DwCode::new("DW0387", ExitTier::Build, Kind::Claim(Claim::Declared));
}

delvewright_dsl::dw_code! {
    /// `DW0494`: completing ONE objective would cross into two different areas —
    /// one destination on the exported path, another on a branch.
    ///
    /// The crossing is emitted into the objective's own completion bundle, so the
    /// two destinations would be two teleports in one function body, and which one
    /// the party lands on would depend on command order rather than on the branch
    /// they are actually playing. There is no runtime distinction to gate on either:
    /// the exported path's crossing is unconditional by construction. The content
    /// fix is to split the objective — one crossing objective per branch, each
    /// gated by that branch's own flags.
    pub const DW_BRANCH_TRANSPORT_DIVERGES: DwCode = DwCode::new("DW0494", ExitTier::Build, Kind::Claim(Claim::Declared));
}

impl From<Failure> for BuildFailure {
    fn from(e: Failure) -> Self {
        BuildFailure::Diagnostic {
            code: e.code,
            message: e.message,
        }
    }
}

delvewright_dsl::dw_code! {
    /// `DW0803`: a placed structure template is not the size the prefab metadata
    /// says it is.
    ///
    /// Two documents claim the same fact — the `.nbt`'s own `size` tag, and the
    /// metadata's `structure.size` (or a tile's `structure_set.parts[].size`) — and
    /// **every pass but the placement itself reads the metadata's**. The forceload
    /// span, the piece AABB the mating check compares, massing's footprint and the
    /// tiling arithmetic that puts a tile at its offset are all computed from the
    /// declared size; the blocks come from the bytes. When they disagree the world
    /// is built wrong in a way no other check can see, because each half is
    /// internally consistent.
    ///
    /// Tiling is what makes this reachable: a zone's manifest and its tiles are
    /// several files that a `cp`, a partial re-export or a hand edit can leave at
    /// different ages, and a stale tile then lands at the offset the manifest gives
    /// it — sliding part of a building through the rest of it. A single-template
    /// prefab has the same exposure and had the same silence.
    ///
    /// Build tier: the world would be wrong, so it is not built.
    pub const DW_TEMPLATE_EXTENT: DwCode = DwCode::new("DW0803", ExitTier::Build, Kind::Validity);
}
delvewright_dsl::dw_code! {
    /// The template-extent invariant examined none of the placed structure templates:
    /// their bytes were not loaded or decodable, so the check passed without comparing
    /// anything (a warning stating the count). A template whose declared size differs
    /// from its bytes refuses under `DW0803`.
    pub const DW_TEMPLATE_EXTENT_UNBOUND: DwCode = DwCode::new("DW1194", ExitTier::Build, Kind::Report(Intent::None));
}

/// Build the full `<out>/` tree from a plan and the prefab structure bytes
/// (`structure_file` → raw `.nbt`). Runs the command-tree validator over every
/// emitted `.mcfunction`; a validation failure is a build error.
///
/// `language` is the target build language (i18n): `None` or `Some("en")` is the
/// canonical English build (the manifest records no `language`, so an English
/// build stays byte-identical to a pre-i18n one); `Some("<code>")` records the
/// language in the manifest. The `plan`'s campaign must already be localized to
/// that language by the caller ([`delvewright_dsl::localize`]).
pub fn build(
    plan: &Plan,
    input_bytes: &BTreeMap<String, Vec<u8>>,
    structures: &BTreeMap<String, Vec<u8>>,
    tree: &CommandTree,
    prefabs: &crate::compiler::registry::PrefabRegistry,
    language: Option<&str>,
    skins: &BTreeMap<String, Vec<u8>>,
) -> Result<BuildOutput, BuildFailure> {
    build_with_warnings(
        plan,
        input_bytes,
        structures,
        tree,
        prefabs,
        language,
        skins,
    )
    .map(|(out, _)| out)
}

/// [`build`], additionally returning the advisory diagnostics the build raised.
///
/// Warning-tier findings that only the *built* model can see (currently the
/// stage-7 edit replay's `DW0353`/`DW0354`) have no other channel: they are
/// discovered after `dsl::validate` has run and long after `analyze`. `build`
/// stays the discard-warnings convenience wrapper so every existing caller —
/// and every test asserting byte-identical output — is untouched.
pub fn build_with_warnings(
    plan: &Plan,
    input_bytes: &BTreeMap<String, Vec<u8>>,
    structures: &BTreeMap<String, Vec<u8>>,
    tree: &CommandTree,
    prefabs: &crate::compiler::registry::PrefabRegistry,
    language: Option<&str>,
    skins: &BTreeMap<String, Vec<u8>>,
) -> Result<(BuildOutput, Vec<delvewright_dsl::Diagnostic>), BuildFailure> {
    build_as(
        plan,
        input_bytes,
        structures,
        tree,
        prefabs,
        language,
        skins,
        Mode::Proven,
        crate::compiler::craft::Craft::new(),
    )
}

/// [`build_with_warnings`] in either mode (spec-0151 §4): a proven build
/// runs every check; a look build runs the derivations and emission alone,
/// its manifest marked `look_only`, and prints how many checks it did not run
/// and how many shortfalls its derivations left unrefused.
#[allow(clippy::too_many_arguments)]
pub fn build_as(
    plan: &Plan,
    input_bytes: &BTreeMap<String, Vec<u8>>,
    structures: &BTreeMap<String, Vec<u8>>,
    tree: &CommandTree,
    prefabs: &crate::compiler::registry::PrefabRegistry,
    language: Option<&str>,
    skins: &BTreeMap<String, Vec<u8>>,
    mode: Mode,
    prior: crate::compiler::craft::Craft,
) -> Result<(BuildOutput, Vec<delvewright_dsl::Diagnostic>), BuildFailure> {
    build_stored(
        plan,
        input_bytes,
        structures,
        tree,
        prefabs,
        language,
        skins,
        mode,
        prior,
        None,
    )
}

/// [`build_as`] keeping its proofs in `store` (spec-0151 §10): a check whose
/// trace verifies is kept, its yield replayed; a check that runs and passes
/// leaves its trace. A look build reads and writes no store.
#[allow(clippy::too_many_arguments)]
pub fn build_stored(
    plan: &Plan,
    input_bytes: &BTreeMap<String, Vec<u8>>,
    structures: &BTreeMap<String, Vec<u8>>,
    tree: &CommandTree,
    prefabs: &crate::compiler::registry::PrefabRegistry,
    language: Option<&str>,
    skins: &BTreeMap<String, Vec<u8>>,
    mode: Mode,
    prior: crate::compiler::craft::Craft,
    store: Option<&crate::compiler::check::Store>,
) -> Result<(BuildOutput, Vec<delvewright_dsl::Diagnostic>), BuildFailure> {
    emit_all(
        plan,
        input_bytes,
        structures,
        tree,
        prefabs,
        language,
        skins,
        Review::Written,
        mode,
        prior,
        store,
    )
    .map(|(out, warnings, _)| (out, warnings))
}

/// A look build (spec-0151 §4), and the line it prints about itself: `look:
/// unproven — C check(s) not run; S shortfall(s) left unrefused`.
#[allow(clippy::too_many_arguments)]
pub fn build_look(
    plan: &Plan,
    input_bytes: &BTreeMap<String, Vec<u8>>,
    structures: &BTreeMap<String, Vec<u8>>,
    tree: &CommandTree,
    prefabs: &crate::compiler::registry::PrefabRegistry,
    language: Option<&str>,
    skins: &BTreeMap<String, Vec<u8>>,
) -> Result<(BuildOutput, String), BuildFailure> {
    emit_all(
        plan,
        input_bytes,
        structures,
        tree,
        prefabs,
        language,
        skins,
        Review::Written,
        Mode::Look,
        crate::compiler::craft::Craft::new(),
        None,
    )
    .map(|(out, _, line)| (out, line.expect("a look build states its line")))
}

/// **The verdict [`build_with_warnings`] gives, for a caller that discards the
/// tree**: every proof, refusal and advisory the build raises, in the same
/// order and words, from the same function. What it leaves out is the review
/// worlds (`validation/worlds/`, spec-0112 §5): bytes a reviewer looks at that
/// no proof and no check of the finished tree reads, written after every
/// refusal the camera proofs can raise. `delvec detail`'s battery is its
/// caller: it builds the whole to judge it and keeps nothing.
pub fn verdict_with_warnings(
    plan: &Plan,
    input_bytes: &BTreeMap<String, Vec<u8>>,
    structures: &BTreeMap<String, Vec<u8>>,
    tree: &CommandTree,
    prefabs: &crate::compiler::registry::PrefabRegistry,
    language: Option<&str>,
    skins: &BTreeMap<String, Vec<u8>>,
) -> Result<Vec<delvewright_dsl::Diagnostic>, BuildFailure> {
    emit_all(
        plan,
        input_bytes,
        structures,
        tree,
        prefabs,
        language,
        skins,
        Review::Skipped,
        Mode::Proven,
        crate::compiler::craft::Craft::new(),
        None,
    )
    .map(|(_, warnings, _)| warnings)
}

/// Whether [`emit_all`] encodes the review worlds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub(super) enum Review {
    Written,
    Skipped,
}

/// What [`emit_all`] yields: the tree, its advisories, and a look build's
/// line.
type Emitted = (
    BuildOutput,
    Vec<delvewright_dsl::Diagnostic>,
    Option<String>,
);

/// [`emit_judged`], with a refusal of the built world named for the batch
/// that made it (spec-0152 §6): when a proven build is refused under a world
/// code of `build/edit-batch` that a check of the final world judges in its
/// stead, and the script has a batch applied at build, the refusal is the
/// final check's own, and the replay is walked again to name beside it the
/// batch that made it, or that none was found
/// ([`crate::compiler::edit::name_the_maker`]).
#[allow(clippy::too_many_arguments)]
fn emit_all(
    plan: &Plan,
    input_bytes: &BTreeMap<String, Vec<u8>>,
    structures: &BTreeMap<String, Vec<u8>>,
    tree: &CommandTree,
    prefabs: &crate::compiler::registry::PrefabRegistry,
    language: Option<&str>,
    skins: &BTreeMap<String, Vec<u8>>,
    review: Review,
    mode: Mode,
    prior: crate::compiler::craft::Craft,
    store: Option<&crate::compiler::check::Store>,
) -> Result<Emitted, BuildFailure> {
    emit_judged(
        plan,
        input_bytes,
        structures,
        tree,
        prefabs,
        language,
        skins,
        review,
        mode,
        prior,
        store,
    )
    .map_err(|refusal| match &refusal {
        BuildFailure::Diagnostic { code, message }
            if mode == Mode::Proven
                && names_a_batch(*code)
                && crate::compiler::edit::may_name_a_maker(plan.campaign, message) =>
        {
            crate::compiler::notes::mark("edit replay walked for the batch: start");
            let refused = crate::compiler::failure::Failure::new(*code, message.clone());
            let named = name_the_batch(refused, plan, input_bytes, structures, prefabs);
            crate::compiler::notes::mark("edit replay walked for the batch: done");
            BuildFailure::from(named)
        }
        _ => refusal,
    })
}

/// The walk [`emit_all`] takes for a refused build: the plan the replay was
/// laid by (the authored account joined, as [`emit_judged`] joins it) and
/// the same plan with its words erased, which `build/edit-batch` judges by.
fn name_the_batch(
    refused: crate::compiler::failure::Failure,
    plan: &Plan,
    input_bytes: &BTreeMap<String, Vec<u8>>,
    structures: &BTreeMap<String, Vec<u8>>,
    prefabs: &crate::compiler::registry::PrefabRegistry,
) -> crate::compiler::failure::Failure {
    let pristine = crate::compiler::assembled::assemble(plan, structures);
    let (account, _) = authored_account(plan, input_bytes, &pristine);
    let authored = plan.with_authored(std::sync::Arc::new(account));
    let plan = authored.as_ref().unwrap_or(plan);
    let erased_campaign = crate::compiler::check::erase_words(plan.campaign);
    let judged = erased(plan, Some(&erased_campaign));
    crate::compiler::edit::name_the_maker(
        refused,
        plan,
        judged.as_ref().unwrap_or(plan),
        prefabs,
        structures,
        Some(pristine),
    )
}

/// spec-0148 §4.2: what the campaign's own functions write to Space, read
/// over the pristine world, and what the account could not derive.
fn authored_account(
    plan: &Plan,
    input_bytes: &BTreeMap<String, Vec<u8>>,
    pristine: &crate::compiler::assembled::Assembled,
) -> (
    crate::compiler::authored::space::Account,
    crate::compiler::check::Shortfalls,
) {
    routes::derived(
        crate::compiler::authored::space::Account::read(
            plan,
            &crate::compiler::authored::content::from_inputs(input_bytes),
            &pristine.blocks,
        ),
        crate::compiler::authored::space::Account::default,
    )
    .split()
}

/// **`plan` with what its story writes to the world**: the campaign's own
/// functions' writes over the `pristine` assembly (spec-0148 §4.2) and every
/// by-effect batch's cells (spec-0134 §6), dated as the build dates them.
/// What a picture taken after a step stands in: a view that assembles the
/// campaign itself asks this before it asks for a configuration. A write the
/// account cannot derive is the build's to refuse and is left out here.
pub fn with_story_writes<'a>(
    plan: &Plan<'a>,
    input_bytes: &BTreeMap<String, Vec<u8>>,
    pristine: &crate::compiler::assembled::Assembled,
    edits: Option<&crate::compiler::edit::EditReplay>,
) -> Plan<'a> {
    let (account, _) = authored_account(plan, input_bytes, pristine);
    let plan = plan
        .with_authored(std::sync::Arc::new(account))
        .unwrap_or_else(|| plan.clone());
    edits
        .and_then(|er| plan.with_edit_writes(&er.by_effect_writes))
        .unwrap_or(plan)
}

#[allow(clippy::too_many_arguments)]
fn emit_judged(
    plan: &Plan,
    input_bytes: &BTreeMap<String, Vec<u8>>,
    structures: &BTreeMap<String, Vec<u8>>,
    tree: &CommandTree,
    prefabs: &crate::compiler::registry::PrefabRegistry,
    language: Option<&str>,
    skins: &BTreeMap<String, Vec<u8>>,
    review: Review,
    mode: Mode,
    prior: crate::compiler::craft::Craft,
    store: Option<&crate::compiler::check::Store>,
) -> Result<Emitted, BuildFailure> {
    use checks::*;
    use facts::*;
    let mut bench = Checks::new(mode, bench::REGISTRY)
        .with_store(store)
        .under(plan.campaign.world.content.declared_intents());
    bench.world_facts(WORLD_SECTIONS);
    bench.plan_basis(crate::compiler::check::campaign_basis(
        plan.campaign,
        language,
    ));
    // The campaign with its words erased (spec-0151 §10.8), and its basis: what
    // a check that judges no word reads, in every build that runs a check.
    let erased_campaign =
        (mode == Mode::Proven).then(|| crate::compiler::check::erase_words(plan.campaign));
    if let Some(e) = &erased_campaign {
        bench.erased_basis(crate::compiler::check::campaign_basis(e, language));
    }
    let ec = erased_campaign.as_ref();
    // The campaign with its dialogue erased, and its basis: what a check that
    // words its writing from the campaign's other strings reads.
    let unspoken_campaign =
        (mode == Mode::Proven).then(|| crate::compiler::check::erase_dialogue(plan.campaign));
    if let Some(u) = &unspoken_campaign {
        bench.unspoken_basis(crate::compiler::check::campaign_basis(u, language));
    }
    let ep = erased(plan, ec);
    // What the plan could not derive (spec-0151 §3): refused first, as the
    // plan's own refusals are; a look build counts them.
    let plan_short = plan_shortfalls(&plan.shortfalls);
    bench.refuse_short(&P_PLAN_SHORT, Reads::new(), &plan_short)?;
    // Advisory findings the PLACEMENT stage raised (`DW0498`) lead, since they
    // describe the world every later pass reasons over.
    bench.run(&E_PLAN_FINDINGS, rd(plan, &ep))?;

    // Every campaign must resolve an ENTRY POINT (DW0345): FIRST, before any
    // model, any walk and any other check. A world with no start has nothing
    // to derive a walk, a seat or a crossing from.
    if campaign_spawn(plan).is_none() {
        return Err(Underivable::new(
            plan::DW_NO_ENTRY_ANCHOR,
            format!(
                "the assembled world resolves no entry anchor — no area places a \
                 piece whose prefab metadata declares an anchor with \
                 `\"role\": \"{role}\"`. The compiler then has no cell to call the \
                 campaign's start: no `setworldspawn`, no class-apply teleport, no \
                 first-join placement. An anchor's NAME is never consulted for this, \
                 so no spelling supplies it. Fix it where the anchors are declared: \
                 give the piece the party arrives in an anchor at that cell and put \
                 `\"role\": \"{role}\"` on it (in a pool, that is the prefab the \
                 layout is seeded from), or bind the area to a prefab that already \
                 has one. Every producer can write it: `delvec prefab anchor <nbt> \
                 --name <anchor> --pos <x,y,z> --role {role}` for a hand-built or \
                 ingested piece, `\"role\": \"{role}\"` on the `mark` for a grammar \
                 program.",
                role = plan::AnchorRole::Entry,
            ),
        )
        .into());
    }

    // **Which biome stands where** (spec-0080 §4): the map every reader asks.
    crate::compiler::notes::mark("emit: start (biome map)");
    let biome_map = crate::compiler::horizon::biome_map(plan);
    bench.run(&E_BIOME_PAINTS, rd(plan, &ep).with(BIOME_MAP, &biome_map))?;
    // The templates are the size their metadata says they are (DW0803).
    bench.run(
        &E_TEMPLATE_EXTENTS,
        rd(plan, &ep).with(STRUCTURES, structures),
    )?;

    // The world is assembled here, once, and every model below is derived from
    // this one assembly (or from the edit replay's edited copy of it).
    crate::compiler::notes::mark("assemble: start");
    let mut pristine = Some(crate::compiler::assembled::assemble(plan, structures));
    crate::compiler::notes::mark("assemble: done");
    bench.run(
        &E_GRAVITY,
        rd(plan, &ep).with(PRISTINE, pristine.as_ref().expect("assembled above")),
    )?;

    // spec-0148 §4.2: what the campaign's own functions write to Space joins
    // the region model as dated runtime writes. A write the account refuses
    // is a shortfall: the account derives none of it.
    let authored_plan;
    let plan = {
        let (account, short) = authored_account(
            plan,
            input_bytes,
            pristine.as_ref().expect("assembled above"),
        );
        bench.refuse_short(&E_AUTHORED_ACCOUNT, rd(plan, &ep), &short)?;
        match plan.with_authored(std::sync::Arc::new(account)) {
            Some(p) => {
                authored_plan = p;
                &authored_plan
            }
            None => plan,
        }
    };

    bench.plan_stage("plan@authored");
    let ep = erased(plan, ec);
    // Stage-7 edit-script replay (spec-0017): the replay lays every batch,
    // and the bench judges each over the world it left as it was laid —
    // what it wrote, and that world where a body can stand in it (spec-0152
    // §6) — the judgements side by side, one group (§7); each failure names
    // its batch, and a judgement's refusal comes before a later batch's
    // failure to lay, as laying and judging in turn gives. `None` for a
    // campaign without an edit script.
    crate::compiler::notes::mark("edit replay: start");
    let edit_replay: Option<crate::compiler::edit::EditReplay> =
        match crate::compiler::edit::Replay::start(plan, prefabs, structures, &mut pristine) {
            None => None,
            Some(mut r) => {
                // Each batch's world as laid; the store's sections are
                // shared between them (ADR-0037).
                let mut laid: Vec<(
                    crate::compiler::assembled::Assembled,
                    crate::compiler::edit::Laid,
                )> = Vec::new();
                let unlaid = loop {
                    match r.lay_next() {
                        Ok(true) => {
                            // The `proofs:` line counts the batches laid and
                            // the worlds judged (spec-0152 §6).
                            if let Some(store) = store {
                                store.batch_laid(judges_world(r.laid()));
                            }
                            laid.push((r.world().clone(), r.laid().clone()));
                            r.close_batch();
                        }
                        Ok(false) => break None,
                        Err(f) => break Some(f),
                    }
                };
                let batches = vec![&E_EDIT_BATCH; laid.len()];
                // Each is judged beside every batch that waits for its beat.
                let waiting: crate::compiler::edit::WaitingWrites = laid
                    .iter()
                    .filter(|(_, l)| l.applied == delvewright_dsl::EditApplied::ByEffect)
                    .map(|(_, l)| (l.id.clone(), l.writes.clone()))
                    .collect();
                bench.run_members(&batches, |i| {
                    rd(plan, &ep)
                        .with(EDIT_WORLD, &laid[i].0)
                        .with(EDIT_LAID, &laid[i].1)
                        .with(EDIT_WAITING, &waiting)
                })?;
                drop(laid);
                if let Some(f) = unlaid {
                    return Err(underivable(f));
                }
                Some(r.finish())
            }
        };
    // spec-0134 §6: every by-effect batch's cells join the region model as
    // dated runtime writes, from the step its `apply-edits` fires at.
    let edited_plan;
    let plan = match edit_replay
        .as_ref()
        .and_then(|er| plan.with_edit_writes(&er.by_effect_writes))
    {
        Some(p) => {
            edited_plan = p;
            &edited_plan
        }
        None => plan,
    };
    bench.plan_stage("plan@edited");
    let ep = erased(plan, ec);
    // The one assembled world every pass below reads.
    let assembled: &crate::compiler::assembled::Assembled = match &edit_replay {
        Some(er) => &er.assembled,
        None => pristine
            .as_ref()
            .expect("an assembly the replay did not take"),
    };
    let whole = assembled;
    crate::compiler::notes::mark("edit replay: done; judged columns + cost: start");
    let judged = boundary::judged_columns(plan).and_then(|(lo, hi)| whole.judged_within(lo, hi));
    if let Some((_, j)) = &judged {
        crate::note!("{}", j.line());
    }
    crate::note!("{}", whole.store_line(judged.as_ref().map(|(a, _)| a)));
    // The build's cost, computed before the whole-map stages start; its line
    // prints in every build, and its ledger is written by a check.
    let cost = crate::compiler::cost::ResourceCost::of(plan, whole, judged.as_ref());
    crate::note!("{}", cost.line());
    bench.run(&E_RESOURCE_COST, rd(plan, &ep).with(COST, &cost))?;
    // The banks keep no more than the cost states (ADR-0037 §3).
    crate::compiler::nav::set_bank_cap(cost.bank_cap());
    let assembled: &crate::compiler::assembled::Assembled =
        judged.as_ref().map_or(whole, |(a, _)| a);
    // spec-0148 §6.2: what the world's blocks do by themselves, joined to the
    // region model as frames every pass below reads.
    crate::compiler::notes::mark("closure: start");
    let framed_plan;
    let plan = {
        // A stored derivation (spec-0152 §5): decoded from the store where
        // the judged world and the four projections it reads are what they
        // were, in every mode.
        let inputs = crate::compiler::mayhold::ClosureInputs::of(plan);
        let closure = bench.derive(
            &crate::compiler::mayhold::CLOSURE,
            inputs.reads(&assembled.blocks),
        );
        crate::note!("{}", closure.line());
        match plan.with_frames(std::sync::Arc::new(closure)) {
            Some(p) => {
                framed_plan = p;
                &framed_plan
            }
            None => plan,
        }
    };
    crate::compiler::notes::mark("closure: done");
    bench.plan_stage("plan@framed");
    let ep = erased(plan, ec);

    // spec-0111 §3.1: the holder entities the placed pieces carry, in world
    // space — read once off the template bytes and handed to every reader.
    let entity_holders = crate::compiler::holders::placed_holders(plan, structures);
    bench.run(
        &E_CONTAINERS,
        rd(plan, &ep)
            .with(ASSEMBLED, assembled)
            .with(ENTITY_HOLDERS, &entity_holders),
    )?;
    // The signs read their own cells of the world and the sidecars, and
    // nothing else of either (spec-0151 §10.8).
    let sign_blocks = {
        let mut m = crate::compiler::blockstate::BlockMap::new();
        for sign in &plan.signs {
            if let Some(b) = assembled.blocks.get(&sign.cell) {
                m.insert(sign.cell, *b);
            }
        }
        m
    };
    let sidecars: BTreeMap<String, delvewright_dsl::L10nDoc> = plan
        .campaign
        .world
        .content
        .languages
        .iter()
        .filter_map(|lang| {
            let raw = input_bytes.get(&format!("l10n/{lang}.json"))?;
            Some((lang.clone(), serde_json::from_slice(raw).ok()?))
        })
        .collect();
    bench.run(
        &E_SIGNS,
        rd(plan, &ep)
            .with(SIGN_BLOCKS, &sign_blocks)
            .with(SIDECARS, &sidecars),
    )?;

    // The world every route below is walked in: the fixture pass (spec-0010),
    // and the stance pass over the holders (spec-0111 §5.2).
    crate::compiler::notes::mark("holders: start");
    let owned_holders = crate::compiler::holders::own_holders(plan, &entity_holders);
    let geometry = crate::compiler::light::geometry_world(assembled);
    let (walked, lit) =
        crate::compiler::holders::final_walk_lit(plan, assembled, geometry, &owned_holders);
    // The darkness check, refusing the fixture pass's shortfalls among its own
    // findings (`DW0211`, `DW1042`).
    let lit_short = Derived::with_short((), lit.short.clone()).split().1;
    bench.refuse_short(
        &E_RELIGHT,
        rd(plan, &ep).with(ASSEMBLED, assembled).with(LIT, &lit),
        &lit_short,
    )?;

    // spec-0146 §7 (DW1167, DW1166): every trap's dispenser, its facing and its
    // mouth, resolved over the assembled world, every runtime write and the
    // relight fixtures — what the emitter fires by command. A trap it cannot
    // resolve is a shortfall.
    let (dispense_acts, dispense_binding, dispense_short) = {
        let mut writes = crate::compiler::mayhold::account(plan);
        writes.extend(
            lit.placements
                .iter()
                .map(|f| crate::compiler::mayhold::Write {
                    region: (f.pos, f.pos),
                    block: f.block.clone(),
                    label: "a relight fixture set at setup".to_string(),
                }),
        );
        let (binding, acts) = crate::compiler::dispense::resolve(
            &assembled.blocks,
            &writes,
            &plan.traps,
            &plan.anchors,
        );
        let (acts, short) = Derived::or(acts, Default::default).split();
        (acts, binding, short)
    };
    bench.refuse_short(
        &E_DISPENSE,
        rd(plan, &ep).with(DISPENSE_BINDING, &dispense_binding),
        &dispense_short,
    )?;

    // ---- the holder census (spec-0105, spec-0111) ----
    let crate::compiler::holders::Walked {
        world,
        stances: holder_stances,
        counts: stance_counts,
        verdict: stance_verdict,
    } = walked;
    let stance_short = Derived::or(stance_verdict, || ()).split().1;
    bench.refuse_short(
        &E_HOLDER_CENSUS,
        rd(plan, &ep)
            .with(ASSEMBLED, assembled)
            .with(ENTITY_HOLDERS, &entity_holders)
            .with(HOLDERS, &owned_holders)
            .with(STANCE_COUNTS, &stance_counts),
        &stance_short,
    )?;
    // Each act's stance and each area's click, derived over the world every
    // route is walked in (spec-0134 §2) and carried by the plan.
    let stanced_plan = {
        let (stances, clicks) = crate::compiler::nav::stances(plan, &world);
        plan.clone().with_stances(stances, clicks)
    };
    let plan = &stanced_plan;
    bench.plan_stage("plan@stanced");
    let ep = erased(plan, ec);
    // spec-0119: a harmless body says what it is (`DW1055`).
    bench.run(&E_BODY_ANSWERS, rd(plan, &ep).with(WORLD_UNSEATED, &world))?;
    // What the camera reads in each carried place (spec-0080 §2.2).
    bench.run(
        &E_ATMOSPHERE_REACH,
        rd(plan, &ep)
            .with(WORLD_UNSEATED, &world)
            .with(BIOME_MAP, &biome_map),
    )?;

    // spec-0148 §8.4: where each solid body the content makes may stand joins
    // the region model as frames before any route or shut proof reads it.
    let bodied_plan;
    let plan = {
        // A solid body whose reach nothing bounds has no frame to derive:
        // the content line is an input that gives nothing to derive from, a
        // validity code stopping the build in every mode (spec-0151 §3).
        let frames = crate::compiler::sculk::solid_body_frames(plan, &world, &assembled.blocks)
            .map_err(underivable)?;
        bench.run(
            &E_SOLID_BODIES,
            rd(plan, &ep).with(FRAME_COUNT, &frames.len()),
        )?;
        match plan.with_body_frames(std::sync::Arc::new(frames)) {
            Some(p) => {
                bodied_plan = p;
                &bodied_plan
            }
            None => plan,
        }
    };

    bench.plan_stage("plan@bodied");
    let ep = erased(plan, ec);
    // ---- the links the route proof takes (spec-0083 §3.4) ----
    crate::compiler::notes::mark("links taken: start");
    // A relinked plan the plan cannot derive (a validity code) is an input
    // with nothing to derive from; a route proof's claim over the links is a
    // shortfall (spec-0151 §3).
    let linked = match crate::compiler::nav::with_links_taken(plan, prefabs, &world) {
        Err(f) if matches!(f.code.kind(), delvewright_dsl::Kind::Validity) => {
            return Err(underivable(f));
        }
        other => other,
    };
    let (relinked, links_short) = Derived::or(linked, || None).split();
    bench.refuse_short(&E_LINKS, rd(plan, &ep), &links_short)?;
    let plan: &Plan = relinked.as_ref().unwrap_or(plan);
    bench.plan_stage("plan@relinked");
    let ep = erased(plan, ec);
    // The respawn seats, derived over the final world for the plan every
    // proof below reads; a checkpoint with no safe cell beside it is a
    // shortfall (`DW0316`).
    let world = world.with_rest_seats(plan);
    let (seats, seats_short) = crate::compiler::nav::seats(plan, &world).split();
    bench.refuse_short(&E_SEATS, rd(plan, &ep), &seats_short)?;
    // The inter-area crossings that exist only on a branch (`DW0494`).
    let (branch_transport, transport_short) =
        routes::derived(branch_transport_overlay(plan), BTreeMap::new).split();
    bench.refuse_short(&E_BRANCH_TRANSPORT, rd(plan, &ep), &transport_short)?;
    let crossing_marks: Vec<([i32; 3], String)> = teleport::crossings(plan, &branch_transport)
        .into_iter()
        .map(|x| {
            (
                x.to,
                format!("the crossing into area `{}` (`{}`)", x.area, x.fn_name()),
            )
        })
        .collect();
    // A party carry's seats, one per member, over the same world (`DW1141`).
    let (party_seats, party_short) =
        crate::compiler::nav::party_seats(plan, &world, &crossing_marks).split();
    bench.refuse_short(&E_PARTY_SEATS, rd(plan, &ep), &party_short)?;
    let party_seat_count: usize = party_seats
        .as_ref()
        .map_or(0, |m| m.values().map(Vec::len).sum());
    // spec-0148 §7.1: each entry atom judged against the world as assembled,
    // and the state each atom's cell is assembled with, carried by the plan.
    let (entry_judged, entry_assembled) = crate::compiler::entry::judge(plan, &assembled.blocks);
    let seated_plan = {
        let p = plan
            .clone()
            .with_seats(seats)
            .with_entry_assembled(entry_assembled);
        match party_seats {
            Some(s) => p.with_party_seats(s),
            None => p,
        }
    };
    let plan = &seated_plan;
    bench.plan_stage("plan@seated");
    let ep = erased(plan, ec);

    // ---- spec-0082: the assemblies (`DW0936`–`DW0938`) ----
    crate::compiler::notes::mark("seats fixed; walked population: start");
    let population = walked_population(plan, &world);
    // spec-0110 §5.8: how far a standing player's eye is from each assembly.
    let assembly_place_reach = crate::compiler::framing::place_reach(plan, &population);
    // spec-0094: each locked strike's plan, what the emitter writes.
    let locks = crate::compiler::assembly::locks(plan, &population);
    crate::compiler::notes::mark("assemblies: start");
    let pr = || {
        rd(plan, &ep)
            .with(WORLD, &world)
            .with(POPULATION, &population)
            .with(ASSEMBLED, assembled)
    };
    // The proofs over the assembled world, side by side (spec-0152 §7).
    bench.run_group(
        &[
            &E_ASSEMBLIES,
            &E_BLOCKOUT,
            &E_DECLARATIONS,
            &E_WATCHERS,
            &E_FRAME_WORLDS,
        ],
        pr,
    )?;
    crate::compiler::notes::mark("declaration proofs: start");
    // It reads the assemblies' binding `build/assemblies` keeps.
    bench.run(&E_LAYOUT, pr())?;

    // ---- the world block: the derivations over the assembled world, and
    // every proof over it ----
    crate::compiler::notes::mark("world proofs: start");
    let wd = routes::prove_world(
        &mut bench,
        plan,
        ep.as_ref(),
        &routes::WorldInputs {
            world: &world,
            assembled,
            prefabs,
            structures,
            placements: &lit.placements,
            entry_judged: &entry_judged,
        },
    )?;
    let after = || {
        rd(plan, &ep)
            .with(WORLD, &world)
            .with(ASSEMBLED, assembled)
            .with(WHOLE, whole)
            .with(STRUCTURES, structures)
            .with(PREFABS, prefabs)
            .with(PLACEMENTS, &lit.placements)
            .with(POPULATION, &population)
            .with(MOVES, &wd.moves)
            .with(ACTOR_MOVES, &wd.actor_moves)
            .with(WAVES, &wd.wave_placements)
            .with(PAYLOADS, &wd.payload_plans)
    };
    crate::compiler::notes::mark("world proofs: done; held facing: start");
    // spec-0110 §5.8: every assembly's `view_range`, derived from the shots
    // that frame it and the place it stands in, raised by its `seen_from`.
    let assembly_ranges =
        crate::compiler::framing::view_ranges(plan, &wd.assembly_reach, &assembly_place_reach);
    // The world proofs over the routes, side by side (spec-0152 §7).
    bench.run_group(
        &[
            &E_SIGNAL,
            &E_HELD_FACING,
            &E_WAVE_SPAWNS,
            &E_SHOT_SUBJECTS,
            &E_ACTS_FOUND,
            &E_PRESS,
            &E_ATTACHED_LOAD,
        ],
        || after().with(ASSEMBLY_RANGES, &assembly_ranges),
    )?;
    crate::compiler::notes::mark("attached/resting over the load: done");

    // Trap flag gating (DSL v0.6): the authored trigger hardware for every
    // gated trap; a trigger the compiler cannot restore (DW0363) is a
    // shortfall, its trap written ungated.
    let (trap_gates, trap_gates_short) =
        routes::derived(trap_gate_hardware(plan, prefabs), BTreeMap::new).split();
    bench.refuse_short(&E_TRAP_GATES, rd(plan, &ep), &trap_gates_short)?;
    // spec-0102: a pulse is measured over the assembled world; a campaign that
    // assembles none has no cell to stand in hearing of a beat.
    let pulse_gate = match wd.pulse_gate {
        Some(ref g) => g.clone(),
        None => crate::compiler::pulse::PulseGate {
            declared: plan.campaign.quests.content.pulses.len(),
            rows: Vec::new(),
        },
    };
    if wd.pulse_gate.is_none() {
        bench.run(&E_PULSES_UNHEARD, rd(plan, &ep).with(PULSES, &pulse_gate))?;
    }
    // spec-0104 §6–§8: the compass, the journal and the highlights, derived once
    // over the assembled world every emitter here reads.
    crate::compiler::notes::mark("datapack emission + guidance: start");
    crate::compiler::chain::reset_derivations();
    let guide = guidance::guide(plan, &assembled.blocks, &owned_holders, &world);
    bench.run(&E_MUSIC, after())?;
    // ---- the conditions (spec-0145 §3) ----
    // Each clause's names expanded in the built world; a name that does not
    // expand gives the tick nothing to be written from (`DW1146`).
    condition::expanded(plan)?;

    // ---- emission: the player tree, from the derivations alone ----
    let (shipped, sentinels) = player::shipped_templates(plan, structures);
    let resource = player::resource(plan, input_bytes, language)?;
    let authored_files = crate::compiler::authored::content::expansions(plan, input_bytes);
    let populations = actor::tag_populations_of(plan);
    let mut player_tree = PlayerTree::new();
    let (emitted, player_chains) = player::emit_player(
        &mut player_tree,
        &player::ForEmission {
            plan,
            language,
            skins,
            shipped: &shipped,
            sentinels: &sentinels,
            moves: &wd.moves,
            actor_moves: &wd.actor_moves,
            placements: &lit.placements,
            wave_placements: &wd.wave_placements,
            lane_routes: &wd.lane_routes,
            edit_replay: edit_replay.as_ref(),
            trap_gates: &trap_gates,
            dispense: &dispense_acts,
            payloads: &wd.payload_plans,
            branch_transport: &branch_transport,
            stake_table: wd.stake_table.as_ref(),
            locks: &locks,
            pulses: &pulse_gate.rows,
            holders: &owned_holders,
            guide: &guide,
            assembly_ranges: &assembly_ranges,
            authored_files: &authored_files,
            populations: &populations,
            resource: &resource,
        },
    )?;
    drop(shipped);
    let player_files = player_tree.into_files();

    // ---- the checks over the emitted bytes ----
    let language_owned = language.map(str::to_string);
    // The judged world's containers, the one part of it a template's own
    // cells read (spec-0151 §10.8).
    let container_blocks = {
        let mut m = crate::compiler::blockstate::BlockMap::new();
        if mode == Mode::Proven {
            for (c, b) in assembled.blocks.iter() {
                if crate::compiler::loot::is_container(b.as_str()) {
                    m.insert(c, *b);
                }
            }
        }
        m
    };
    // The player tree's projections a check reads in place of its bytes
    // (spec-0151 §10.8): its paths, and the lines the signal rule reads.
    let player_paths: BTreeSet<String> = player_files.keys().cloned().collect();
    let named_outside = if mode == Mode::Proven {
        crate::compiler::attached::named_outside(
            &plan.namespace,
            emitted.functions.iter().map(|(n, _)| n.as_str()),
            &player_files,
        )
    } else {
        BTreeSet::new()
    };
    let placed = emitted.ledger.clone();
    let up = unspoken(plan, unspoken_campaign.as_ref());
    let space_lines = if mode == Mode::Proven {
        crate::compiler::signal::space_lines(&player_files, tree)
    } else {
        crate::compiler::signal::SpaceLines::default()
    };
    let fin = || {
        after()
            .with_player(&player_files)
            .with_unspoken(up.as_ref())
            .with(PLAYER_PATHS, &player_paths)
            .with(NAMED_OUTSIDE, &named_outside)
            .with(SPACE_LINES, &space_lines)
            .with(PLACED, &placed)
            .with(EMITTED, &emitted)
            .with(PLAYER_CHAINS, &player_chains)
            .with(INPUTS, input_bytes)
            .with(TREE, tree)
            .with(HOLDERS, &owned_holders)
            .with(GUIDE, &guide)
            .with(LOCKS, &locks)
            .with(LANES, &wd.lane_routes)
            .with(RINGS, &wd.wave_rings)
            .with(DISPENSE, &dispense_acts)
            .with(STAKE, &wd.stake_table)
            .with(PULSES, &pulse_gate)
            .with(ENTRY_JUDGED, &entry_judged)
            .with(PARTY_SEAT_COUNT, &party_seat_count)
            .with(HOLDER_STANCES, &holder_stances)
            .with(EDIT_REPLAY, &edit_replay)
            .with(REVIEW, &review)
            .with(SKINS, skins)
            .with(RESOURCE, &resource)
            .with(LANGUAGE_FACT, &language_owned)
            .with(CONTAINER_BLOCKS, &container_blocks)
    };
    // The checks over the emitted tree, side by side (spec-0152 §7): each
    // group ends before a check that reads the proving tree a check of it
    // writes, or a value one of it keeps.
    bench.run_group(
        &[&E_PLACEMENTS_LEDGER, &E_ATTACHED_WRITES, &E_STEALTH_JUDGE],
        fin,
    )?;
    bench.run_group(
        &[
            &E_COMPASS_TARGETS,
            &E_PACKTEST,
            &E_CLICK_AGREEMENT,
            &E_CRITICAL_PATH,
            &E_RENDER_PLAN,
        ],
        fin,
    )?;
    bench.run(&E_SOLO, fin())?;
    bench.run(&E_HANDBACK, fin())?;
    bench.run(&E_OWN_CELLS, fin())?;
    bench.run(&E_FRESH_BODIES, fin())?;
    bench.run(&E_OWN_GATES, fin())?;
    bench.run_group(&[&E_CONTENT, &E_CONDITIONS, &E_POPULATIONS], fin)?;
    bench.run(&E_PACKTEST_QUOTA, fin())?;
    bench.run_group(
        &[
            &E_FINISHED_TREE,
            &E_SHEETS,
            &E_BRANCH_ARTIFACTS,
            &E_BRANCH_PATHS,
        ],
        fin,
    )?;
    bench.run_group(&[&E_LEDGERS, &E_SIGNAL_COVERAGE], fin)?;
    bench.run(&E_WORLD_WRITES, fin())?;
    bench.run(&E_PLAY_RECORD, fin())?;
    bench.run(&E_PLAYS, fin())?;
    bench.run(&E_UNTRANSLATED, fin())?;
    if mode == Mode::Proven {
        crate::note!("{}", bench.groups_line());
        if let Some(given) = crate::par::given_back() {
            crate::compiler::notes::mark(&given);
        }
    }

    // ---- the index of both trees, written last ----
    let look = mode == Mode::Look;
    let look_line = look.then(|| bench.look_line());
    if let Some(line) = &look_line {
        crate::note!("{line}");
    }
    // spec-0151 §9: the craft report — every finding of the build that
    // reports, the earlier phases' first, and what each intent judged.
    let intents = bench.intents().clone();
    let registered = bench.registry().len();
    let mut craft = prior;
    craft.extend(bench.craft().clone());
    let (mut proving, warnings) = bench.close();
    if !look {
        craft.report(warnings.iter().cloned());
        for line in craft.declared_lines(&intents) {
            crate::note!("{line}");
        }
        crate::note!("{}", craft.checks_line(registered));
        let mut bytes =
            serde_json::to_vec_pretty(&craft.to_json(&intents)).expect("the report serializes");
        bytes.push(b'\n');
        proving.insert(crate::compiler::craft::PATH.to_string(), bytes);
    }
    let mut out: BuildOutput = player_files;
    out.extend(proving);
    let manifest = emit_manifest(
        plan,
        input_bytes,
        &out,
        language,
        emitted.resource_pack.as_ref(),
        look,
    );
    put_json(&mut out, "manifest.json", &manifest);
    crate::compiler::notes::mark("emit: done");
    Ok((out, warnings, look_line))
}

/// **The plan of a stage with its words erased** (spec-0151 §10.8): the same
/// plan over the campaign [`crate::compiler::check::erase_words`] made, or
/// none where no check runs.
fn erased<'e>(
    plan: &Plan<'e>,
    campaign: Option<&'e delvewright_dsl::Campaign>,
) -> Option<Plan<'e>> {
    campaign.map(|c| {
        let mut p = Plan {
            campaign: c,
            ..plan.clone()
        };
        crate::compiler::check::erase_plan_words(&mut p);
        p
    })
}

/// **The plan of a stage with its dialogue unspoken** (spec-0151 §10.8): the
/// same plan over the campaign [`crate::compiler::check::erase_dialogue`]
/// made, or none where no check runs.
fn unspoken<'e>(
    plan: &Plan<'e>,
    campaign: Option<&'e delvewright_dsl::Campaign>,
) -> Option<Plan<'e>> {
    campaign.map(|c| {
        let mut p = Plan {
            campaign: c,
            ..plan.clone()
        };
        crate::compiler::check::erase_plan_dialogue(&mut p);
        p
    })
}

/// The facts of a check that reads the plan: the plan of the stage, and the
/// same plan with its words erased.
fn rd<'f, 'c>(plan: &'f Plan<'c>, erased: &'f Option<Plan<'c>>) -> Reads<'f, 'c> {
    Reads::of(plan).with_erased(erased.as_ref())
}

/// A derivation's input gives it nothing to derive from: the build stops in
/// every mode, a look build included.
fn underivable(f: crate::compiler::failure::Failure) -> BuildFailure {
    Underivable::new(f.code, f.message).into()
}

/// The pinned registries the document checks read, as one fact.
#[derive(serde::Serialize)]
pub struct DocRegistries {
    /// Every item of the pinned game.
    pub items: crate::compiler::registry::FullItemRegistry,
    /// Every entity of the pinned game.
    pub entities: crate::compiler::registry::FullEntityRegistry,
}

/// What the document checks of the registry's first group yielded.
pub struct DocumentFindings {
    /// Every finding, in the registry's order.
    pub findings: Vec<delvewright_dsl::Diagnostic>,
    /// The lines the checks stated they examined, in the order stated.
    pub examined: Vec<String>,
    /// The l10n sidecars `document/l10n` parsed.
    pub sidecars: BTreeMap<String, delvewright_dsl::L10nDoc>,
}

/// **`delvec validate`'s checks** (spec-0151 §5): the document checks of the
/// bench's registry, `document/validate` and the group after it, run over the
/// parsed campaign and the files of its directory, the bench stopped there.
pub fn validate_on_bench(
    campaign: &delvewright_dsl::Campaign,
    prefabs: &crate::compiler::registry::PrefabRegistry,
    enchantments: &crate::compiler::authored::content::Enchantments,
    loaded: &crate::compiler::load::LoadedCampaign,
    prefabs_dir: &std::path::Path,
) -> DocumentFindings {
    validate_on_bench_stored(campaign, prefabs, enchantments, loaded, prefabs_dir, None)
}

/// [`validate_on_bench`], its checks kept in `store` where their traces
/// verify (spec-0152 §10: the document checks on the store). `delvec build`
/// hands its store; every other verb hands none.
pub fn validate_on_bench_stored(
    campaign: &delvewright_dsl::Campaign,
    prefabs: &crate::compiler::registry::PrefabRegistry,
    enchantments: &crate::compiler::authored::content::Enchantments,
    loaded: &crate::compiler::load::LoadedCampaign,
    prefabs_dir: &std::path::Path,
    store: Option<&crate::compiler::check::Store>,
) -> DocumentFindings {
    let registries = DocRegistries {
        items: crate::compiler::registry::FullItemRegistry::v1_21_11(),
        entities: crate::compiler::registry::FullEntityRegistry::v1_21_11(),
    };
    let prefabs_dir = prefabs_dir.to_path_buf();
    // The findings carry their outcome (spec-0151 §7): a refusal among them
    // is the caller's to act on, read from the findings themselves.
    let mut bench = Checks::new(Mode::Proven, bench::REGISTRY)
        .with_store(store)
        .under(campaign.world.content.declared_intents())
        .returning();
    if store.is_some() {
        document_bases(&mut bench, campaign);
        bench.fact_basis(
            facts::DOC_PREFABS_DIR.id(),
            crate::compiler::check::files_basis(&prefabs_dir),
        );
    }
    let reads = || {
        Reads::new()
            .with(facts::DOC_CAMPAIGN, campaign)
            .with(facts::PREFABS, prefabs)
            .with(facts::DOC_ENCHANTMENTS, enchantments)
            .with(facts::DOC_REGISTRIES, &registries)
            .with(facts::DOC_L10N, &loaded.l10n)
            .with(facts::DOC_TEXTURES, &loaded.textures)
            .with(facts::DOC_SKINS, &loaded.skins)
            .with(facts::DOC_CONTENT, &loaded.content)
            .with(facts::DOC_DESIGN_FILES, &loaded.design_files)
            .with(facts::DOC_PREFABS_DIR, &prefabs_dir)
    };
    let mut unwalked: Vec<&str> = Vec::new();
    for check in bench::REGISTRY
        .iter()
        .copied()
        .take_while(|c| c.id != "document/analyze")
    {
        // An objective that waits on a condition nothing derives and no play
        // states is met in no story world, so a search for the world that
        // meets it tries every participation there is and finds none. The
        // missing play is the finding; the story is walked once it is stated.
        if document::WALKS_THE_STORY.contains(&check.id)
            && bench.raised(crate::compiler::condition::DW_OBJECTIVE_ON_UNLEANED_CONDITION)
        {
            unwalked.push(check.id);
            continue;
        }
        let _ = bench.run(check, reads());
    }
    let mut examined = bench.take_examined();
    if !unwalked.is_empty() {
        examined.push(format!(
            "story checks: {} of {} not run, for an objective waits on a condition the engine \
             cannot lean on (DW1157) and no story world meets it: {}. They run once DW1157 is \
             repaired",
            unwalked.len(),
            document::WALKS_THE_STORY.len(),
            unwalked.join(", ")
        ));
    }
    let sidecars = document::sidecars(&reads());
    DocumentFindings {
        findings: bench.close().1,
        examined,
        sidecars,
    }
}

/// **`delvec analyze`'s checks** (spec-0151 §5): the registry's checks up to
/// and including `document/analyze`, run over a campaign `document/validate`
/// passed, the bench stopped there. Returns the analysis's findings, in order.
pub fn analyze_on_bench(
    campaign: &delvewright_dsl::Campaign,
    prefabs: &crate::compiler::registry::PrefabRegistry,
) -> Vec<delvewright_dsl::Diagnostic> {
    analyze_on_bench_stored(campaign, prefabs, None)
}

/// [`analyze_on_bench`], kept in `store` where its trace verifies.
pub fn analyze_on_bench_stored(
    campaign: &delvewright_dsl::Campaign,
    prefabs: &crate::compiler::registry::PrefabRegistry,
    store: Option<&crate::compiler::check::Store>,
) -> Vec<delvewright_dsl::Diagnostic> {
    let mut bench = Checks::new(Mode::Proven, bench::REGISTRY)
        .with_store(store)
        .under(campaign.world.content.declared_intents())
        .returning();
    if store.is_some() {
        document_bases(&mut bench, campaign);
    }
    let _ = bench.run(
        &checks::D_ANALYZE,
        Reads::new()
            .with(facts::DOC_CAMPAIGN, campaign)
            .with(facts::PREFABS, prefabs),
    );
    bench.close().1
}

/// **What the parsed campaign is read with, beside itself**: the fields its
/// own `Serialize` leaves out ([`crate::compiler::check::campaign_basis`]),
/// so a document check kept on the store is kept across no change to one.
fn document_bases(bench: &mut Checks<'_>, campaign: &delvewright_dsl::Campaign) {
    bench.fact_basis(
        facts::DOC_CAMPAIGN.id(),
        crate::compiler::check::campaign_basis(campaign, None),
    );
}

/// The plan's shortfalls as the bench counts and refuses them.
fn plan_shortfalls(short: &[plan::PlanShort]) -> crate::compiler::check::Shortfalls {
    let mut s = crate::compiler::check::Shortfalls::none();
    for p in short {
        s.push(p.failure.clone());
    }
    s
}

/// **The check `plan/shortfalls`, run where the plan is built**
/// ([`plan::Plan::build`]): the first claim the plan could not derive,
/// refused with its code, its words and the advisories raised before it —
/// the refusal the plan meets first, in every verb that plans proven.
///
/// # Errors
/// The first shortfall, as the plan's refusal.
pub fn refuse_plan_shortfalls(short: &[plan::PlanShort]) -> Result<(), plan::PlanError> {
    let mut bench = Checks::new(Mode::Proven, bench::REGISTRY);
    match bench.refuse_short(&checks::P_PLAN_SHORT, Reads::new(), &plan_shortfalls(short)) {
        Ok(()) => Ok(()),
        Err(BuildFailure::Diagnostic { code, message }) => Err(plan::PlanError {
            failure: crate::compiler::failure::Failure::new(code, message),
            warnings: short
                .first()
                .map(|s| s.warnings.clone())
                .unwrap_or_default(),
            short: Vec::new(),
        }),
        Err(BuildFailure::Validation(_)) => {
            unreachable!("`plan/shortfalls` raises a coded refusal alone")
        }
    }
}

/// **The writes `DW1047` reads that only the build knows** (spec-0146 §4):
/// every block a `collapse` leaves its debris cells holding and the floor it
/// paves over them (`nav::CollapseGeometry::laid`), and every block the world
/// holds while it is built and not once it is
/// ([`crate::compiler::assembled::Overwritten`]: an area's ground under a
/// template, a template's block under a seal, a gate's block before the
/// world-load clear, a falling block before it settles, the block an edit
/// batch applied at load replaces). Only a block the rule reads is carried.
fn signal_writes(
    payloads: &trap::PayloadPlans,
    plan: &Plan,
    assembled: &crate::compiler::assembled::Assembled,
) -> Vec<crate::compiler::mayhold::Write> {
    use crate::compiler::mayhold::Write;
    let mut out = Vec::new();
    for eff in effect::all_campaign_effects(plan.campaign) {
        let Some((_, falling, floor)) = eff.collapse() else {
            continue;
        };
        let key = trap::payload_verb_key(eff);
        let Some(c) = payloads.collapses.iter().find(|c| c.key == key) else {
            continue;
        };
        for d in &c.geom.debris {
            out.push(Write {
                region: (*d, *d),
                block: falling.to_string(),
                label: format!("the debris of collapse `{key}`"),
            });
        }
        for (d, block) in c.geom.laid(falling, floor) {
            if block != falling {
                out.push(Write {
                    region: (d, d),
                    block: block.to_string(),
                    label: format!("the floor collapse `{key}` paves"),
                });
            }
        }
    }
    for o in assembled.overwritten.iter() {
        out.push(Write {
            region: (o.cell, o.cell),
            block: o.block.as_str().to_string(),
            label: o.by.to_string(),
        });
    }
    out
}

/// **A stack's item argument tail as `give` reads it** (`[name=…,…]`, `""`
/// for none): the one stack writer, for a writer outside the emitter — a
/// trial pack's hand-over (spec-0149 §3).
pub(crate) fn stack_command_suffix(s: &delvewright_dsl::Stack) -> String {
    stack::command_suffix(s, vec![])
}

/// Re-validate every emitted vanilla `.mcfunction` in a built tree (used by
/// tests). PackTest functions are excluded — see [`is_vanilla_function`].
pub fn validate_emitted(out: &BuildOutput, tree: &CommandTree) -> Vec<CommandError> {
    let mut errors = Vec::new();
    for (path, bytes) in out {
        if is_vanilla_function(path)
            && let Ok(body) = std::str::from_utf8(bytes)
        {
            errors.extend(tree.validate_function(body));
        }
    }
    errors
}

/// A `.mcfunction` that must pass the vanilla 1.21.11 command-tree validator.
/// The `packtest-datapack/` suite and the trial packs under `trials/` use
/// PackTest-only commands (`assert`, `dummy`, …) and run on the modded
/// validation server, so they are exempt (spec-0003/ADR-0003: mods are
/// tooling-only, never the player-facing datapack); a trial pack's every line
/// is walked by its own stand-in walk instead (`compiler::trial::pack::walk`).
fn is_vanilla_function(path: &str) -> bool {
    path.ends_with(".mcfunction")
        && !path.starts_with("packtest-datapack/")
        && !path.starts_with(&format!("{}/", crate::compiler::trial::pack::TRIALS))
}

delvewright_dsl::dw_code! {
    /// `DW0185`: an authored player-visible string reached the built tree **outside**
    /// a text component — its translation tag ([`delvewright_dsl::TR_SIGIL`]) is still
    /// in the emitted bytes. Either the emitter must lower it through [`tr`] /
    /// [`snbt_component`] (so a client renders the player's own language), or, if the
    /// site is genuinely not player-facing and not a component (a manifest field, a
    /// reviewer chronicle, the bot's `critical-path.json`, a generated PackTest
    /// source), it must read the string through `dsl::l10n::plain` and be listed in
    /// `docs/reference/compiler.md`'s named-exclusion table.
    ///
    /// Build-tier and feature-blind: it reads the finished tree, so it guards every
    /// emitter, including ones not yet written. This is the invariant that replaces
    /// "we enumerated every emission site once" with "the compiler re-proves it on
    /// every build" (spec-0029 Risks).
    pub const DW_UNTRANSLATED_LITERAL: DwCode = DwCode::new("DW0185", ExitTier::Build, Kind::Engine);
}

delvewright_dsl::dw_code! {
    /// `DW0362`: a dialogue node declares more conditionally-visible options, or a
    /// shop more gated offers, than the variant-dialog encoding can carry. Validation-tier content-shape limit.
    pub const DW_DIALOGUE_VARIANT_CAP: DwCode = DwCode::new("DW0362", ExitTier::Build, Kind::Validity);
}

delvewright_dsl::dw_code! {
    /// `DW0361`: two distinct generated artifacts sanitize to the same name, so one
    /// would silently overwrite the other in the emitted pack.
    pub const DW_NAME_COLLISION: DwCode = DwCode::new("DW0361", ExitTier::Build, Kind::Engine);
}

/// Insert an emitted artifact, refusing to let one silently overwrite another
/// (`DW0361`).
///
/// Generated names are built by underscore-joining [`plan::safe_local`] outputs,
/// and `safe_local` is doubly lossy: it drops the `<kind>/` prefix and maps `-`,
/// `/` and `.` all to `_`. So a wave `wave/npc-x` and an NPC `npc/x` both name
/// `spawn_npc_x`, and `move-npc npc/guard-a → anchor/post` collides with
/// `npc/guard → anchor/a-post` (which also aliases their tick counters and
/// re-entry sentinels — two live movement drivers sharing one score). The output
/// map is a `BTreeMap`, so the loser used to vanish without a word: the wave simply
/// never spawned.
///
/// Re-emitting the **same bytes** under the same name is fine and expected (the
/// emitters dedup by content key, and several are called per-consumer), so only a
/// genuine divergence fails the build.
fn insert_unique(
    out: &mut crate::compiler::check::PlayerTree,
    path: String,
    bytes: Vec<u8>,
    kind: &str,
    name: &str,
) -> Result<(), BuildFailure> {
    if let Some(existing) = out.get(&path)
        && existing != &bytes
    {
        return Err(BuildFailure::Diagnostic {
            code: DW_NAME_COLLISION,
            message: format!(
                "two different generated {kind}s both sanitize to `{name}` — one would \
                 silently overwrite the other at `{path}`. Generated names drop an id's \
                 `<kind>/` prefix and fold `-`, `/` and `.` into `_`, so ids that look \
                 distinct can collide (e.g. wave `wave/npc-x` with npc `npc/x`, or \
                 `move-npc npc/guard-a → anchor/post` with `npc/guard → anchor/a-post`). \
                 Rename one of the colliding ids so their sanitized local parts differ."
            ),
        });
    }
    out.put(path, bytes);
    Ok(())
}

delvewright_dsl::dw_code! {
    /// `DW0360`: an anchor-bearing quest/trigger effect names an anchor that resolves
    /// to no world position in the assembled build. Validation-tier content mistake
    /// (a typo'd or unassembled anchor), reported as a build diagnostic because only
    /// the assembled world knows which anchors actually exist.
    pub const DW_EFFECT_ANCHOR_UNRESOLVED: DwCode = DwCode::new("DW0360", ExitTier::Build, Kind::Validity);
}

/// Whether [`build`] assembles the voxel world — and therefore whether every
/// proof that needs it actually runs, including [`plan_payload_verbs`] and its
/// `DW0447`.
///
/// Extracted so the world block and [`check_effect_anchors`] read **one**
/// predicate. A check that defers to another check must know whether that other
/// check runs at all, and a second hand-copied answer to "does this campaign
/// assemble a world" would be exactly the drift this task exists to end, one
/// question further out.
fn assembles_world(plan: &Plan) -> bool {
    crate::compiler::nav::needs_world(plan)
        || !plan.campaign.quests.content.waves.is_empty()
        || crate::compiler::clearance::has_bodies(plan)
        // spec-0068: a firework's roof proof is a question about blocks, so a
        // campaign whose only reason to assemble the world is a rocket still
        // assembles it — otherwise `DW0899` would be declared, compiled and
        // never asked of exactly the campaign that needs it most.
        || crate::compiler::firework::declares_one(plan)
        // spec-0092: the struck block and the reach are questions about the
        // assembled world, for the firework's reason.
        || crate::compiler::lightning::declares_one(plan)
}

delvewright_dsl::dw_code! {
    /// `DW0852`: **a stealth judge asks a player for something other than where they
    /// are.**
    ///
    /// A stealth beat is hiding, and hiding is a place. `emit_stealth_functions` has
    /// promised that since v0.6 — *"zone presence alone = hidden"*, in its own doc
    /// comment — because the alternative collides with the spectator cutscene camera
    /// and, more to the point, because a beat that demands a posture is a beat that
    /// demands something the fiction never asked for. A playtester met that as a
    /// stealth scene that quietly required crouching, which nothing in the story had
    /// said.
    ///
    /// A promise in a doc comment is a doc line, and this project's own doctrine says
    /// a doc line is not an invocation. This is the invocation: it reads the FINAL
    /// emitted function list — not one emitter's return value, so a later pass that
    /// rewrote a judge would not slip past — and holds every per-player test to
    /// **position arguments and nothing else**.
    ///
    /// ## Why an allowlist, and why it is scoped to the eval function
    ///
    /// The rule is stated as *which selector arguments may appear* (`x`/`dx`/`y`/`dy`
    /// /`z`/`dz`), never as a list of forbidden ones. A denylist of `nbt`, `predicate`
    /// and friends is the wrong question asked correctly: the next demand on a player
    /// will be spelled some way nobody has thought of, and a denylist answers "not one
    /// of the six I knew about" with an honest no.
    ///
    /// It examines `stealth_eval_*`, the per-player judge, and deliberately not
    /// `stealth_tick_*`, whose `@a[tag=!dw_cutscene]` is non-positional and correct:
    /// skipping a player watching a cinematic is the grace clock being frozen, not a
    /// demand made of that player. The distinction is between *who is judged* and
    /// *what the judgement asks for*, and only the second is this rule's business.
    ///
    /// ## What stops it going quiet
    ///
    /// The count of judges it found must equal the count of beats the plan holds. A
    /// rename that made the judge functions invisible to this scan would otherwise
    /// examine zero, find nothing, and pass — the truncated-input vacuity mode, where
    /// the number is neither zero nor wrong but is about a smaller world than the one
    /// the check claims to cover.
    pub const DW_STEALTH_JUDGE_NOT_POSITIONAL: DwCode = DwCode::new("DW0852", ExitTier::Build, Kind::Engine);
}

delvewright_dsl::dw_code! {
    /// `DW0363`: a trap declares a flag gate (`requires_flags` / `forbids_flags`) but
    /// its trigger hardware cannot be removed and put back exactly as authored, so the
    /// compiler refuses to pretend the gate works.
    pub const DW_TRAP_GATE_UNSUPPORTED: DwCode = DwCode::new("DW0363", ExitTier::Build, Kind::Claim(Claim::Declared));
}

delvewright_dsl::dw_code! {
    /// `DW0447`: a trap-payload verb centres its volume on an anchor no placed
    /// prefab piece provides, so the kill zone / collapse region cannot be resolved.
    pub const DW_PAYLOAD_ANCHOR_UNRESOLVED: DwCode = DwCode::new("DW0447", ExitTier::Build, Kind::Claim(Claim::Declared));
}
/// The codes the check `plan/shortfalls` lists: the only codes a
/// [`plan::PlanShort`] is raised under.
pub fn plan_short_codes() -> &'static [&'static str] {
    checks::P_PLAN_SHORT.codes
}
