//! **The facts a build's checks read** (spec-0151 §2): one [`FactId`] per
//! derivation a check is handed, and one per value a check keeps for a later
//! one. A check asks [`crate::compiler::check::Reads`] for a fact by its id
//! and gets the value of its type.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::{PayloadPlans, WavePlacements, WaveRings};
use crate::compiler::check::FactId;
use crate::compiler::plan;

// ------------------------------------------------- derivations a check reads

/// The prefab structure bytes, `structure_file` → raw `.nbt`.
pub(super) const STRUCTURES: FactId<BTreeMap<String, Vec<u8>>> = FactId::new("structures");
/// The campaign's input bytes, campaign-relative path → bytes.
pub(super) const INPUTS: FactId<BTreeMap<String, Vec<u8>>> = FactId::new("inputs");
/// The prefab registry.
pub(super) const PREFABS: FactId<crate::compiler::registry::PrefabRegistry> =
    FactId::new("prefabs");
/// The pinned command tree.
pub(super) const TREE: FactId<crate::compiler::commands::CommandTree> = FactId::new("command-tree");
/// Which biome stands where.
pub(super) const BIOME_MAP: FactId<crate::compiler::horizon::BiomeMap> = FactId::new("biome-map");
/// The world as assembled before any edit.
pub(super) const PRISTINE: FactId<crate::compiler::assembled::Assembled> = FactId::new("pristine");
/// The edit replay's world after the batch just laid.
pub(super) const EDIT_WORLD: FactId<crate::compiler::assembled::Assembled> =
    FactId::varying("edit-world");
/// The edit batch just laid.
pub(super) const EDIT_LAID: FactId<crate::compiler::edit::Laid> = FactId::varying("edit-laid");
/// What each batch applied by an effect writes, the script laid whole.
pub(super) const EDIT_WAITING: FactId<crate::compiler::edit::WaitingWrites> =
    FactId::new("edit-waiting");
/// The edit replay, done.
pub(super) const EDIT_REPLAY: FactId<Option<crate::compiler::edit::EditReplay>> =
    FactId::new("edit-replay");
/// The judged world every proof reads.
pub(super) const ASSEMBLED: FactId<crate::compiler::assembled::Assembled> =
    FactId::new("assembled");
/// The whole world, the ground past the judged columns included.
pub(super) const WHOLE: FactId<crate::compiler::assembled::Assembled> = FactId::new("whole");
/// The build's resource cost.
pub(super) const COST: FactId<crate::compiler::cost::ResourceCost> = FactId::new("cost");
/// The holder entities the placed pieces carry.
pub(super) const ENTITY_HOLDERS: FactId<Vec<crate::compiler::holders::PlacedHolder>> =
    FactId::new("entity-holders");
/// Every holder, owned.
pub(super) const HOLDERS: FactId<Vec<crate::compiler::holders::OwnedHolder>> =
    FactId::new("holders");
/// The fixture pass.
pub(super) const LIT: FactId<crate::compiler::light::Lit> = FactId::new("lit");
/// The fixtures the pass placed.
pub(super) const PLACEMENTS: FactId<Vec<crate::compiler::light::Placement>> =
    FactId::new("placements");
/// The world the holders' stance pass walked, before the respawn seats join
/// it: a fact of its own, since the seated world is another value.
pub(super) const WORLD_UNSEATED: FactId<crate::compiler::nav::World> =
    FactId::new("world-unseated");
/// The world every route is walked in, its respawn seats joined.
pub(super) const WORLD: FactId<crate::compiler::nav::World> = FactId::new("world");
/// Each entry atom, judged against the world as assembled.
pub(super) const ENTRY_JUDGED: FactId<Vec<crate::compiler::entry::Judged>> =
    FactId::new("entry-judged");
/// The walked population `P`.
pub(super) const POPULATION: FactId<BTreeSet<[i32; 3]>> = FactId::new("population");
/// How many party seats the build derived.
pub(super) const PARTY_SEAT_COUNT: FactId<usize> = FactId::new("party-seat-count");
/// Each wave's seated cells.
pub(super) const WAVES: FactId<WavePlacements> = FactId::new("waves");
/// Each `aggro-edge` wave's ring.
pub(super) const RINGS: FactId<WaveRings> = FactId::new("rings");
/// Every `move-npc` walk.
pub(super) const MOVES: FactId<Vec<crate::compiler::nav::MovePlan>> = FactId::new("moves");
/// Every `move-actor` walk.
pub(super) const ACTOR_MOVES: FactId<Vec<crate::compiler::nav::ActorMovePlan>> =
    FactId::new("actor-moves");
/// Each lane's route.
pub(super) const LANES: FactId<crate::compiler::nav::LaneRoutes> = FactId::new("lanes");
/// Every payload's plan.
pub(super) const PAYLOADS: FactId<PayloadPlans> = FactId::new("payloads");
/// The recovery stake's placement table.
pub(super) const STAKE: FactId<Option<crate::compiler::stake::StakeTable>> = FactId::new("stake");
/// Every pulse's derived range and stations.
pub(super) const PULSES: FactId<crate::compiler::pulse::PulseGate> = FactId::new("pulses");
/// The critical path's routes, where a derivation needed them.
pub(super) const ROUTES_DERIVED: FactId<Vec<crate::compiler::nav::LegRoute>> =
    FactId::new("routes-derived");
/// Each assembly's `view_range`.
pub(super) const ASSEMBLY_RANGES: FactId<Vec<crate::compiler::framing::AssemblyRange>> =
    FactId::new("assembly-ranges");
/// Each locked strike step's plan.
pub(super) const LOCKS: FactId<crate::compiler::assembly::Locks> = FactId::new("locks");
/// The compass, the journal and the highlights.
pub(super) const GUIDE: FactId<super::guidance::Guide> = FactId::new("guide");
/// What emission tells the checks about what it wrote.
pub(super) const EMITTED: FactId<super::player::Emitted> = FactId::new("emitted");
/// The resource pack's derived contents.
pub(super) const RESOURCE: FactId<super::player::Resource> = FactId::new("resource");
/// Whether the build writes the review worlds.
pub(super) const REVIEW: FactId<super::Review> = FactId::new("review");
/// The build language.
pub(super) const LANGUAGE_FACT: FactId<Option<String>> = FactId::new("language");
/// The skins the pack bakes.
pub(super) const SKINS: FactId<BTreeMap<String, Vec<u8>>> = FactId::new("skins");
/// The dispensers each trap fires by command.
pub(super) const DISPENSE: FactId<crate::compiler::dispense::Acts> = FactId::new("dispense");
/// What the dispense resolution examined.
pub(super) const DISPENSE_BINDING: FactId<crate::compiler::dispense::DispenseBinding> =
    FactId::new("dispense-binding");
/// The stance pass's `(unsupported, unreachable)` counts.
pub(super) const STANCE_COUNTS: FactId<(usize, usize)> = FactId::new("stance-counts");
/// Each holder's stance cells.
pub(super) const HOLDER_STANCES: FactId<Vec<crate::compiler::holders::Stance>> =
    FactId::new("holder-stances");
/// **The blocks at the cells the sign texts write** (spec-0151 §10.8): the
/// judged world at each sign's cell, and nothing else of it.
pub(super) const SIGN_BLOCKS: FactId<crate::compiler::blockstate::BlockMap> =
    FactId::new("sign-blocks");
/// **The judged world's containers** (spec-0151 §10.8): every cell of the
/// judged world whose block is a container, and nothing else of it.
pub(super) const CONTAINER_BLOCKS: FactId<crate::compiler::blockstate::BlockMap> =
    FactId::new("container-blocks");
/// Each declared language's l10n sidecar, as the campaign's inputs hold it.
pub(super) const SIDECARS: FactId<BTreeMap<String, delvewright_dsl::L10nDoc>> =
    FactId::new("sidecars");
/// **The paths of the player tree** (spec-0151 §10.8): which files emission
/// wrote, and none of their bytes. A check that asks only whether the tree
/// ships a file reads this.
pub(super) const PLAYER_PATHS: FactId<BTreeSet<String>> = FactId::new("player-paths");
/// **The functions a file of the datapack that is no emitted function names**
/// ([`crate::compiler::attached::named_outside`]): an advancement's reward, a
/// tag's value, a line of the campaign's own content.
pub(super) const NAMED_OUTSIDE: FactId<BTreeSet<String>> = FactId::new("named-outside");
/// **What the functions' placing lines lay** (spec-0151 §10.8): the
/// placements ledger emission wrote back ([`super::player::Emitted`]'s), and
/// none of the functions' other bytes.
pub(super) const PLACED: FactId<crate::compiler::placed::Ledger> = FactId::new("placed");
/// **The player tree's lines the signal rule reads** (spec-0151 §10.8,
/// [`crate::compiler::signal::space_lines`]): how many function lines there
/// are, and each line that lays a block, by file.
pub(super) const SPACE_LINES: FactId<crate::compiler::signal::SpaceLines> =
    FactId::new("space-lines");
/// How many frame cells a solid body the content makes may stand in.
pub(super) const FRAME_COUNT: FactId<usize> = FactId::new("frame-count");
/// **The player tree's packs as the chain measure reads them** (spec-0152
/// §9): the delve's datapack and the creator overlay, each read once, as
/// emission's declaration of the delve's quota left them
/// ([`crate::compiler::chain::PackRead`]). A check that measures a chain
/// composes its measure from these and reads none of the packs' bytes.
pub(super) const PLAYER_CHAINS: FactId<Vec<crate::compiler::chain::PackRead>> =
    FactId::new("player-chains");
// ------------------------------------------------------- demanded facts

/// **Where a body can be from every anchor the party starts at**: the reach
/// closure of the world handed as [`WORLD`], rooted at the plan's anchor
/// starts. A demanded fact (spec-0151 §10.7): derived when a check that runs
/// asks for it, once per world in a build, and shown to stand by its own
/// trace.
pub(super) static PARTY_REACH: crate::compiler::check::Demand<BTreeSet<[i32; 3]>> =
    crate::compiler::check::Demand {
        id: "party-reach",
        derive: party_reach,
    };

fn party_reach(r: &crate::compiler::check::Reads<'_, '_>) -> BTreeSet<[i32; 3]> {
    r.get(WORLD)
        .body_region_rooted(&crate::compiler::edit::anchor_starts(r.plan_erased()))
}

/// **Every write the build's world may receive** ([`signal::model_writes`]):
/// what the signal rule proves over and what its coverage of the emitted lines
/// is measured against. A demanded fact: derived once for the two.
///
/// [`signal::model_writes`]: crate::compiler::signal::model_writes
pub(super) static SIGNAL_MODEL: crate::compiler::check::Demand<
    Vec<crate::compiler::mayhold::Write>,
> = crate::compiler::check::Demand {
    id: "signal-model",
    derive: signal_model,
};

fn signal_model(r: &crate::compiler::check::Reads<'_, '_>) -> Vec<crate::compiler::mayhold::Write> {
    let (plan, assembled) = (r.plan_erased(), r.get(ASSEMBLED));
    let extra = super::signal_writes(r.get(PAYLOADS), plan, assembled);
    crate::compiler::signal::model_writes(plan, &assembled.blocks, r.get(PLACEMENTS), &extra)
}

/// **The sections of the world** a check can read (spec-0151 §13): every
/// world fact, the walked population, the party's reach closure and the signal
/// model.
pub(super) static WORLD_SECTIONS: &[&str] = &[
    PRISTINE.id(),
    EDIT_WORLD.id(),
    ASSEMBLED.id(),
    WHOLE.id(),
    WORLD_UNSEATED.id(),
    WORLD.id(),
    POPULATION.id(),
    "demand:party-reach",
    "demand:signal-model",
];

/// The derivations' shortfalls a check refuses.
pub(super) use crate::compiler::check::SHORTFALLS;

// ---------------------------------------------- what a check keeps for another

/// The walk region from every anchor, for the sea and the ocean walk plane.
pub(super) const PARTY_WALK: FactId<BTreeSet<[i32; 3]>> = FactId::new("kept:party-walk");
/// The assemblies' binding.
pub(super) const ASSEMBLY_BINDING: FactId<crate::compiler::assembly::AssemblyBinding> =
    FactId::new("kept:assembly-binding");
/// The exported path's layout.
pub(super) const LAYOUT: FactId<plan::ExportedLayout> = FactId::new("kept:layout");
/// Each assembly's witness steps.
pub(super) const WITNESSES: FactId<Vec<(String, Vec<Value>)>> = FactId::new("kept:witnesses");
/// The teleport gate's ledger.
pub(super) const TELEPORT_GATE: FactId<crate::compiler::teleport::TeleportGate> =
    FactId::new("kept:teleport-gate");
/// The watchers' binding.
pub(super) const WATCH_BINDING: FactId<crate::compiler::watching::WatchBinding> =
    FactId::new("kept:watch-binding");
/// The holder census.
pub(super) const CENSUS: FactId<crate::compiler::holders::Census> = FactId::new("kept:census");
/// The body answers' binding.
pub(super) const BODY_ANSWERS: FactId<crate::compiler::bodies::AnswerBinding> =
    FactId::new("kept:body-answers");
/// The configurations the critical path arrives under.
pub(super) const FRAME_WORLDS: FactId<crate::compiler::view::review::FrameWorlds> =
    FactId::new("kept:frame-worlds");
/// What the cutscene proof judged.
pub(super) const CUTSCENE_PROOF: FactId<crate::compiler::nav::CutsceneProof> =
    FactId::new("kept:cutscene-proof");
/// What every cutscene shot frames.
pub(super) const SHOT_LEDGER: FactId<crate::compiler::framing::ShotLedger> =
    FactId::new("kept:shot-ledger");
/// How many posted places the lethal-seat proof judged.
pub(super) const LETHAL_SEATS: FactId<usize> = FactId::new("kept:lethal-seats");
/// The danger-visibility binding.
pub(super) const DANGER: FactId<crate::compiler::lethal::DangerVisibility> =
    FactId::new("kept:danger");
/// The blinding binding.
pub(super) const BLIND: FactId<crate::compiler::blind::BlindReach> = FactId::new("kept:blind");
/// The declared jumps proven makeable.
pub(super) const PROVEN_JUMPS: FactId<Vec<crate::compiler::nav::ProvenJump>> =
    FactId::new("kept:proven-jumps");
/// Legs the default path crosses by a link.
pub(super) const LEGS_CARRIED: FactId<usize> = FactId::new("kept:legs-carried");
/// The lethal volumes' ledger.
pub(super) const LETHAL_GATE: FactId<crate::compiler::lethal::LethalGate> =
    FactId::new("kept:lethal-gate");
/// The hazards nobody can watch first.
pub(super) const UNOBSERVED: FactId<Vec<delvewright_dsl::Diagnostic>> =
    FactId::new("kept:unobserved");
/// The bot's death contract, built over the plan with its words erased.
pub(super) const DEATH_PLAN: FactId<Option<Value>> = FactId::new("kept:death-plan");
/// The critical path's proven routes.
pub(super) const ROUTES: FactId<Vec<crate::compiler::nav::LegRoute>> = FactId::new("kept:routes");
/// Every exported path's steps and proven routes.
pub(super) const PATH_LEGS: FactId<crate::compiler::nav::ProvenPaths> =
    FactId::new("kept:path-legs");
/// Every play the exported paths perform.
pub(super) const PLAYS: FactId<Vec<crate::compiler::play::Performance>> = FactId::new("kept:plays");
/// The supply of each item a play's steps name.
pub(super) const PLAY_SUPPLIES: FactId<Vec<(String, crate::compiler::flow::PlaySupply)>> =
    FactId::new("kept:play-supplies");
/// Per branch, the links its path takes.
pub(super) const BRANCH_TAKES: FactId<BTreeMap<String, plan::LinkTakes>> =
    FactId::new("kept:branch-takes");
/// Each reachable branch's waypoints.
pub(super) const BRANCH_WAYPOINTS: FactId<Vec<(String, Value)>> =
    FactId::new("kept:branch-waypoints");
/// The visual tier's player-POV shots.
pub(super) const POV_SHOTS: FactId<Vec<crate::compiler::render_plan::PovShot>> =
    FactId::new("kept:pov-shots");
/// Per counted datum, the cells its census places bodies on.
pub(super) const CENSUS_CELLS: FactId<BTreeMap<String, Vec<[i32; 3]>>> =
    FactId::new("kept:census-cells");
/// What the critical path's export wrote as inputs.
pub(super) const PERFORM_BINDING: FactId<crate::compiler::plan::perform::Binding> =
    FactId::new("kept:perform-binding");
/// **The PackTest pack as the chain measure reads it**, its quota declared
/// (spec-0152 §9): read once, where `tree/packtest-quota` states the quota;
/// `None` where the tree ships no PackTest pack.
pub(super) const PACKTEST_CHAINS: FactId<Option<crate::compiler::chain::PackRead>> =
    FactId::new("kept:packtest-chains");
/// Each play's premise hash, by id (spec-0147 §7), as `tree/play-record`
/// wrote the record: what the trial packs carry.
pub(super) const PREMISES: FactId<BTreeMap<String, String>> = FactId::new("kept:premises");
/// The PackTest templates the conditions' ledger skipped.
pub(super) const SKIPPED: FactId<Vec<(String, Vec<String>)>> = FactId::new("kept:skipped");
/// The load world's arm of the attachment rule, its refusal.
pub(super) const ATTACHED_REFUSAL: FactId<Option<String>> = FactId::new("kept:attached-refusal");
/// Per function of play that writes blocks, the lines that lay the load back
/// over what it writes ([`crate::compiler::handback::lay_back`]).
pub(super) const LAY_BACK: FactId<BTreeMap<String, String>> = FactId::new("kept:lay-back");
/// The signal rule's ledger over the world, before the shipped lines join it
/// (`validation/signal.json` as `build/signal` wrote it), or `None` where the
/// build assembles no world.
pub(super) const SIGNAL_LEDGER: FactId<Option<Value>> = FactId::new("kept:signal-ledger");
/// The signal rule's coverage of the shipped lines.
pub(super) const SIGNAL_COVERAGE: FactId<Option<crate::compiler::signal::EmittedCoverage>> =
    FactId::new("kept:signal-coverage");
/// Each holder `collect`'s hint on the exported paths.
pub(super) const HOLDER_STEP_HINTS: FactId<BTreeMap<String, Value>> =
    FactId::new("kept:holder-step-hints");
/// The authored files of the finished tree.
pub(super) const AUTHORED: FactId<crate::compiler::finished::Authored> =
    FactId::new("kept:authored");
/// The watchers' binding with the walks that leave each body attached.
pub(super) const ATTACHED_WATCH: FactId<crate::compiler::watching::WatchBinding> =
    FactId::new("kept:attached-watch");
/// What the export wrote as inputs, every story world's added.
pub(super) const PERFORM_BINDING_ALL: FactId<crate::compiler::plan::perform::Binding> =
    FactId::new("kept:perform-binding-all");

// ------------------------------------------------- the document checks' facts

/// The parsed campaign the document checks judge.
pub(super) const DOC_CAMPAIGN: FactId<delvewright_dsl::Campaign> = FactId::new("campaign");
/// The campaign's own enchantments, beside the pinned ones.
pub(super) const DOC_ENCHANTMENTS: FactId<crate::compiler::authored::content::Enchantments> =
    FactId::new("enchantments");
/// The pinned item and entity registries.
pub(super) const DOC_REGISTRIES: FactId<super::DocRegistries> = FactId::new("registries");
/// The raw l10n sidecars, language code to bytes.
pub(super) const DOC_L10N: FactId<BTreeMap<String, Vec<u8>>> = FactId::new("l10n");
/// The images `world.textures[]` rows name, campaign-relative path to bytes.
pub(super) const DOC_TEXTURES: FactId<BTreeMap<String, Vec<u8>>> = FactId::new("textures");
/// The mannequin skins, texture id to bytes.
pub(super) const DOC_SKINS: FactId<BTreeMap<String, Vec<u8>>> = FactId::new("skins");
/// The campaign's `content/`.
pub(super) const DOC_CONTENT: FactId<crate::compiler::authored::content::Content> =
    FactId::new("content");
/// The approved reference images under `design/`.
pub(super) const DOC_DESIGN_FILES: FactId<crate::compiler::design::DesignFiles> =
    FactId::new("design-files");
/// The directory the prefab library was read from.
pub(super) const DOC_PREFABS_DIR: FactId<std::path::PathBuf> = FactId::new("prefabs-dir");
