//! The map editor's edit-script replay (DSL v0.6, spec-0017).
//!
//! Replays the optional stage-7 `world-edits.json` deterministically over the
//! assembled world, **after** assembly and before every downstream consumer —
//! so relight, nav, wave seating, waypoint export, frames and the emitted
//! datapack all see the *edited* world. The edit script is the artifact of
//! record (ADR-0006): same DSL + same edits + same seed → byte-identical world;
//! the replay never mutates world files as truth.
//!
//! ## Invariants (spec-0017, machine-enforced after EVERY batch)
//!
//! After each batch the replay re-settles gravity and re-proves, with the batch
//! named in any failure:
//!
//! 1. **Gravity**: an edit that places a falling block that would despawn into
//!    the void is rejected (`DW0313`, reused).
//! 2. **Sealing + relight**: the spec-0010 relight pass re-runs over the edited
//!    world (`DW0210`/`DW0211`, reused).
//! 3. **Walkability**: the critical-path and checkpoint proofs re-run
//!    (`DW0311`/`DW0315`/`DW0316`, reused) with the relight fixtures included,
//!    exactly as the final build's nav phase does.
//! 4. **Boundary safety** (`DW0322`, [`crate::compiler::nav::verify_boundary_safety`]):
//!    no reachable walkable cell may border a void drop.
//! 5. **Trap-hardware integrity** (`DW0352`): no batch write may land on a
//!    trap's trigger / dispenser / disarm cell. `setup_finish` runs
//!    `world_edits` *before* `trap_setup`, so such an edit silently kills the
//!    trap at runtime (`item replace block … container.0` into a non-container
//!    fails with no output) while every other proof stays green.
//!
//! And two advisory (warning-tier) checks, reported but never fatal:
//!
//! * **Gate-region collision** (`DW0353`): a write inside a `close-gate`
//!   region survives the proofs but is visually destroyed by one close/open
//!   cycle (the gate fill overwrites it, the open clears it to air).
//! * **Support validity** (`DW0354`): a support-dependent block (torch,
//!   flora, …) whose support a later batch removed, or flora scattered onto a
//!   block flowers cannot stand on. Error tier when the broken block is a
//!   fixture the script's own `relight` verb placed — that one is a *declared*
//!   lighting guarantee, not decoration.
//!
//! ## Runtime materialization
//!
//! The replay also lowers every batch to vanilla `fill`/`setblock` lines
//! (x-run coalesced, deterministic order) emitted as the `world_edits`
//! function, called from `setup_finish` after the socket seals and before the
//! relight fixtures — the same order the compile-time model applies them in.
//!
//! ## Determinism (ADR-0006)
//!
//! Every seeded verb derives its stream from the campaign seed + its script
//! position (`solver::stream_seed(seed, "edits/<batch-id>/<edit-index>")`) and
//! samples position-addressed value noise (the island/cave generators' proven
//! primitive family, ported here) — no wall clock, no unseeded RNG, no
//! iteration-order dependence.

use crate::compiler::failure::Failure;
use std::collections::{BTreeMap, BTreeSet};

use delvewright_dsl::{Diagnostic, EditFrame, MorphOp, PaletteRecipe, RegionShape, WorldEdit};

use crate::compiler::assembled::{self, Assembled};
use crate::compiler::nav::World;
use crate::compiler::plan::{Plan, ResolvedAnchor};
use crate::compiler::solver::stream_seed;
use crate::shared::Shared;
use delvewright_dsl::{DwCode, ExitTier};

delvewright_dsl::dw_code! {
    /// A stage-7 edit's frame or region fails to resolve against the solved layout:
    /// a piece index out of range, a piece whose prefab differs from the frame's
    /// declared one (layout drift), an anchor the area does not resolve, or a verb
    /// whose target region resolves to zero cells (a silent no-op is always a
    /// defect). Build-tier (exit 3).
    pub const DW_EDIT_UNRESOLVED: DwCode = DwCode::new("DW0323", ExitTier::Build, Kind::Validity);
}

delvewright_dsl::dw_code! {
    /// A stage-7 batch writes a block into a cell a trap's hardware occupies (its
    /// trigger/hazard cell, its dispenser socket, or its disarm affordance cell).
    /// `setup_finish` applies `world_edits` **before** `trap_setup`, so the edit
    /// wins and the trap is loaded into a block that is no longer there — vanilla's
    /// `item replace block … container.0` on a non-container fails with no output,
    /// shipping a dead trap past every green proof. Build-tier (exit 3).
    pub const DW_EDIT_TRAP_HARDWARE: DwCode = DwCode::new("DW0352", ExitTier::Build, Kind::Validity);
}

delvewright_dsl::dw_code! {
    /// **Advisory.** A stage-7 batch writes inside a region a runtime write lays
    /// its own block in (`plan.region_events`: a `close-gate`, a `fill-region`, a
    /// `set-block`, a laid way, a prop the datapack sets), so the write destroys
    /// the edit visually. Every proof stays sound (the region model reads the
    /// write), so this warns rather than rejects.
    pub const DW_EDIT_GATE_REGION: DwCode = DwCode::new("DW0353", ExitTier::Build, Kind::Report(Intent::DressingHolds));
}

delvewright_dsl::dw_code! {
    /// A support-dependent block (torch, lantern, flora, …) the edit script placed
    /// has no valid support in the post-batch world — its support block was carved
    /// or replaced by a later batch, or flora was scattered onto a block flowers
    /// cannot stand on. Vanilla pops such a block off as an item the moment the
    /// chunk ticks, silently undoing the edit. Advisory: the finished world is
    /// judged by `DW1002`. A fixture the script's own `relight` verb placed is
    /// [`DW_EDIT_RELIGHT_SUPPORT`].
    pub const DW_EDIT_SUPPORT: DwCode = DwCode::new("DW0354", ExitTier::Build, Kind::Report(Intent::DressingHolds));
}

delvewright_dsl::dw_code! {
    /// A fixture the edit script's own `relight` verb placed has no valid support
    /// in the post-batch world: a later batch carved or replaced its support, so
    /// vanilla pops the light source off as an item and the region silently loses
    /// the `min_light` the `DW0211` proof accepted. A declared minimum-light
    /// guarantee, not decoration, so it refuses (exit 3).
    pub const DW_EDIT_RELIGHT_SUPPORT: DwCode = DwCode::new("DW1180", ExitTier::Build, Kind::Claim(Claim::Declared));
}

delvewright_dsl::dw_code! {
    /// A placement verb delivered fewer items than its own
    /// declaration asks for, measured over the **whole domain it declared** rather
    /// than over the part of it that happened to be usable.
    ///
    /// The owner's cherry-grove finding: a valley staged as a grove held a handful
    /// of trees and bare rock in every other direction, and the acceptance proxy
    /// was a rendered shot — which is a look at one bearing, not a count over a
    /// region. Nothing anywhere produced the number. `plant` declares a `count` and
    /// silently plants fewer when the region's standable, non-keep-clear,
    /// far-enough-apart candidates run out; `scatter` can dress nothing at all and
    /// return `Ok`.
    ///
    /// The diagnostic states four numbers, and the denominator is the point: the
    /// declared quantity, what was delivered, how many cells the declared region
    /// holds, and how many of those the verb could act on.
    ///
    /// Refuses a `plant` that misses its declared `count` and a verb that could
    /// act on no cell at all; a `scatter` whose sample came up empty is
    /// [`DW_PLACEMENT_SPARSE`].
    pub const DW_PLACEMENT_SHORTFALL: DwCode = DwCode::new("DW0864", ExitTier::Build, Kind::Claim(Claim::Declared));
}

delvewright_dsl::dw_code! {
    /// A `scatter` whose declared domain held cells it could have dressed and
    /// whose noise sample came up empty: a low enough density legitimately does
    /// that, so it states the four numbers of [`DW_PLACEMENT_SHORTFALL`] and
    /// refuses nothing (advisory, exit 0).
    pub const DW_PLACEMENT_SPARSE: DwCode = DwCode::new("DW1191", ExitTier::Build, Kind::Report(Intent::DressingHolds));
}

/// What one placement verb declared and what it delivered, over the domain the
/// author selected — the numbers `DW0864` is a statement about.
///
/// `domain` is the **declared** region, not the eligible subset: a count whose
/// denominator is the part that worked is the render shot in numeric clothes.
#[derive(Debug, Clone, Copy, serde::Serialize)]
struct Delivery {
    /// The quantity the declaration asks for, where the verb states one.
    /// `plant` does (`count`); `scatter` states a per-candidate density and
    /// therefore no target, so its only floor is that it place something.
    declared: Option<u32>,
    /// What the verb actually placed.
    delivered: usize,
    /// Cells in the region the author declared.
    domain: usize,
    /// Cells of that region the verb could act on at all: standable dressing
    /// candidates off the keep-clear footprint.
    usable: usize,
}

/// What a delivery earns. The error tier (`DW0864`) is reserved for the cases
/// where the verdict cannot be argued with; everything else states its numbers
/// (`DW1191`) and lets the author judge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shortfall {
    /// The declaration was met.
    None,
    /// **Error.** Either the verb states a quantity and missed it — that is the
    /// author's own guarantee, and `plant` is the verb the cherry-grove finding
    /// was reported against — or it could act on **no cell at all** of the domain
    /// it declared, which is a silent no-op and is always a defect (`DW0323` says
    /// so in those words, about a region that resolves to zero cells; this is the
    /// same rule one step later, about a region that resolves to plenty of cells
    /// and none the verb can touch).
    Refuse,
    /// **Advisory.** The verb could have placed something and placed nothing. A
    /// low enough density legitimately samples empty, so this states the numbers
    /// rather than refusing.
    Advise,
}

impl Delivery {
    /// This delivery as the artifact row that records it.
    fn record(&self, batch: &str, edit: usize, verb: &'static str) -> Placement {
        Placement {
            batch: batch.to_string(),
            edit,
            verb,
            declared: self.declared,
            delivered: self.delivered,
            domain: self.domain,
            usable: self.usable,
            short: self.is_short(),
        }
    }

    /// Is this delivery short of what its declaration asks for, and how badly?
    fn shortfall(&self) -> Shortfall {
        if self.domain == 0 {
            return Shortfall::None; // `DW0323` owns an empty region
        }
        if let Some(want) = self.declared {
            return if self.delivered < want as usize {
                Shortfall::Refuse
            } else {
                Shortfall::None
            };
        }
        match (self.usable, self.delivered) {
            (0, _) => Shortfall::Refuse,
            (_, 0) => Shortfall::Advise,
            _ => Shortfall::None,
        }
    }

    /// Whether this row goes in the artifact as short.
    fn is_short(&self) -> bool {
        self.shortfall() != Shortfall::None
    }
}

/// The finding one delivery earns: `Err` (`DW0864`) at the error tier, `Ok(Some)`
/// (`DW1191`) at the advisory tier, `Ok(None)` when the declaration was met.
///
/// One authority rather than a `match` at each verb's call site: two call sites
/// deciding a tier is two rules that agree right up until they do not, and the
/// tier is the part of this diagnostic a reader has to trust.
fn placement_finding(
    bid: &str,
    ei: usize,
    verb: &str,
    d: Delivery,
) -> Result<Option<Diagnostic>, Failure> {
    match d.shortfall() {
        Shortfall::None => Ok(None),
        Shortfall::Refuse => Err(Failure {
            code: DW_PLACEMENT_SHORTFALL,
            message: shortfall_message(bid, verb, d),
        }),
        Shortfall::Advise => Ok(Some(Diagnostic::new(
            DW_PLACEMENT_SPARSE,
            "world-edits",
            format!("/content/batches/{bid}/edits/{ei}"),
            shortfall_message(bid, verb, d),
        ))),
    }
}

/// The `DW0864` message for a short delivery, with every number in it. Shared by
/// both tiers, so the error and the advisory cannot come to describe the numbers
/// differently.
fn shortfall_message(bid: &str, verb: &str, d: Delivery) -> String {
    let want = match d.declared {
        Some(w) => format!("asks for {w}"),
        None => "states a per-candidate density and so no target at all".to_string(),
    };
    format!(
        "world-edits batch `{bid}`: the `{verb}` verb {want} and delivered {} over a \
         declared domain of {} cell(s), {} of which it could act on at all (an air cell \
         with something under it, off the keep-clear footprint). The gap is in the domain \
         rather than in the verb: widen the selection, lower `spacing`, drop an `avoid` \
         envelope, point the region at the course ABOVE the surface rather than at the \
         surface itself, or ask for what the ground can carry. Stated as a number because \
         the acceptance proxy for this class used to be a rendered shot, and one bearing \
         cannot see a region",
        d.delivered, d.domain, d.usable
    )
}

/// One replayed batch's outcome, for its frame and its report.
#[derive(serde::Serialize)]
pub struct BatchOutcome {
    /// The batch id (`batch/<kebab>`).
    pub id: String,
    /// The union AABB of every cell the batch wrote, or `None` for a batch that
    /// wrote nothing (structurally impossible today — every verb writes or
    /// errors — but kept honest).
    pub bounds: Option<([i32; 3], [i32; 3])>,
}

/// A completed edit replay over the assembled world.
#[derive(serde::Serialize)]
pub struct EditReplay {
    /// The edited, re-settled assembled world every downstream consumer uses.
    pub assembled: Assembled,
    /// The runtime materialization: coalesced `fill`/`setblock` lines for the
    /// `world_edits` function, in application order.
    pub commands: Vec<String>,
    /// **The batches that wait for their beat** (spec-0134 §6): each
    /// `applied: by-effect` batch's coalesced lines, the body of its own
    /// `edit_<batch>` function, which `apply-edits` calls. Script order.
    pub by_effect: Vec<(String, Vec<String>)>,
    /// Each by-effect batch's resolved cells, cell → block (spec-0134 §6): the
    /// writes the region model dates at its `apply-edits`
    /// ([`crate::compiler::plan::Plan::with_edit_writes`]).
    pub by_effect_writes: BTreeMap<String, BTreeMap<[i32; 3], String>>,
    /// Per-batch outcomes, in script order.
    pub batches: Vec<BatchOutcome>,
    /// Advisory findings (`DW0353`/`DW0354`) raised during the replay, in batch
    /// order. Never fatal — `delvec` exits non-zero only on `Severity::Error`.
    /// Empty for a view replay (`replay_view` proves nothing).
    pub warnings: Vec<Diagnostic>,
    /// What every placement verb declared and delivered, in script order — the
    /// `DW0864` ledger, emitted as `validation/placement-gate.json`.
    ///
    /// Recorded for every verb, not only for the short ones: a rule that speaks
    /// only when it fires reads exactly like a rule that never looked, which is
    /// the vacuity this finding's general form exists to end.
    pub placements: Vec<Placement>,
}

/// One placement verb's declared-versus-delivered row (`DW0864`).
#[derive(Debug, Clone, serde::Serialize)]
pub struct Placement {
    /// The batch that holds the verb.
    pub batch: String,
    /// The verb's index within that batch's `edits`.
    pub edit: usize,
    /// `scatter` or `plant`.
    pub verb: &'static str,
    /// What the declaration asks for, where the verb states a quantity.
    pub declared: Option<u32>,
    /// What it placed.
    pub delivered: usize,
    /// Cells in the region the author declared — the denominator.
    pub domain: usize,
    /// Cells of that region the verb could act on at all.
    pub usable: usize,
    /// Whether the delivery fell short of the declaration.
    pub short: bool,
}

impl Placement {
    /// The artifact row.
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "batch": self.batch,
            "edit": self.edit,
            "verb": self.verb,
            "declared": self.declared,
            "delivered": self.delivered,
            "domain": self.domain,
            "usable": self.usable,
            "short": self.short,
        })
    }
}

/// The `DW0864` binding ledger: every placement verb this build judged, with the
/// counts that judged it, plus how many of each kind there were.
///
/// The binding counts are DERIVED from the rows rather than written beside them
/// — a stated count that is a literal is the vacuity it was supposed to expose.
pub fn placement_gate_json(rows: &[Placement]) -> serde_json::Value {
    let kind = |v: &str| rows.iter().filter(|r| r.verb == v).count();
    serde_json::json!({
        "binding": {
            "verbs": rows.len(),
            "scatter": kind("scatter"),
            "plant": kind("plant"),
            "short": rows.iter().filter(|r| r.short).count(),
            "domain_cells": rows.iter().map(|r| r.domain).sum::<usize>(),
            "delivered": rows.iter().map(|r| r.delivered).sum::<usize>(),
        },
        "verbs": rows.iter().map(Placement::to_json).collect::<Vec<_>>(),
    })
}

/// The function a `by-effect` batch's writes are emitted as, `edit_<batch>`,
/// which `apply-edits` calls (spec-0134 §6).
pub fn edit_fn(batch: &str) -> String {
    format!("edit_{}", crate::compiler::plan::safe_local(batch))
}

/// Whether the campaign carries a non-empty edit script. `false` keeps the
/// build on the exact pre-stage-7 code path (byte-identical output).
pub fn has_edits(campaign: &delvewright_dsl::Campaign) -> bool {
    campaign
        .world_edits
        .as_ref()
        .is_some_and(|e| !e.content.batches.is_empty())
}

/// Whether a refused build walks the replay again ([`name_the_maker`]): the
/// refusal is a waiting batch's, to be held against the finished world, or the
/// script has a batch applied at build that may have made it.
pub(crate) fn may_name_a_maker(campaign: &delvewright_dsl::Campaign, message: &str) -> bool {
    message.starts_with(AFTER_BATCH) || has_built_batch(campaign)
}

/// Whether the campaign's edit script has a batch applied at build
/// (spec-0134 §6): one whose world is the built world's making.
fn has_built_batch(campaign: &delvewright_dsl::Campaign) -> bool {
    campaign.world_edits.as_ref().is_some_and(|e| {
        e.content
            .batches
            .iter()
            .any(|b| b.applied == delvewright_dsl::EditApplied::AtBuild)
    })
}

/// Replay the campaign's edit script over the assembled world, judging every
/// batch as it is laid, by the rule `build/edit-batch` judges by (spec-0152
/// §6): what each batch wrote ([`judge_written`]), and the world a batch
/// applied by an effect leaves ([`judge_batch`]). The built world, which the
/// build's checks of the final world judge, is judged here in the world the
/// last batch applied at build leaves, and a refusal of it is its own, with
/// the batch that made it named beside it ([`name_the_maker`]). Returns `None` when the campaign has no
/// (non-empty) edit script — callers then take the unmodified legacy path.
/// The derivation and the check composed, for a caller with no bench
/// (`delvec edit --check`, tests); `delvec build` drives the [`Replay`]
/// itself and judges each batch on its bench.
pub fn replay(
    plan: &Plan,
    prefabs: &crate::compiler::registry::PrefabRegistry,
    structures: &BTreeMap<String, Vec<u8>>,
) -> Result<Option<EditReplay>, Failure> {
    let Some(mut r) = Replay::start(plan, prefabs, structures, &mut None) else {
        return Ok(None);
    };
    let built = r
        .batches
        .iter()
        .rposition(|b| b.applied == delvewright_dsl::EditApplied::AtBuild);
    // What every batch that waits for its beat writes, dated in each world
    // judged below: laid once ahead, since an earlier batch is judged beside
    // a later one. A batch that cannot be laid is refused by the lay below.
    let waiting = if r
        .batches
        .iter()
        .any(|b| b.applied == delvewright_dsl::EditApplied::ByEffect)
    {
        let mut ahead = Replay::start(plan, prefabs, structures, &mut None)
            .expect("the script that started above");
        while ahead.lay_next().unwrap_or(false) {
            ahead.close_batch();
        }
        ahead.by_effect_writes.into_iter().collect()
    } else {
        WaitingWrites::default()
    };
    let dated = waiting.date(plan);
    let mut warnings = Vec::new();
    while r.lay_next()? {
        let last_built = built == Some(r.next - 1);
        if crate::compiler::emit::judges_world(r.laid()) {
            judge_batch(plan, &waiting, r.world(), r.laid(), &mut warnings)
                .map_err(|f| name_the_maker(f, plan, plan, prefabs, structures, None))?;
        } else if last_built {
            judge_written(plan, r.world(), r.laid(), &mut warnings)?;
            // The world this batch leaves is the finished one: its own
            // refusal is what is said, with the batch that made it beside it.
            let plan = dated.as_ref().unwrap_or(plan);
            let mut judging = Judging::every(plan, &mut warnings);
            check_world_invariants(plan, r.world(), Some(&r.laid().before), "", &mut judging)
                .map_err(|f| name_the_maker(f, plan, plan, prefabs, structures, None))?;
        } else {
            judge_written(plan, r.world(), r.laid(), &mut warnings)?;
        }
        r.close_batch();
    }
    let mut done = r.finish();
    done.warnings = warnings;
    Ok(Some(done))
}

/// [`replay`] for **view** commands (`delvec frames --campaign` / `blocking-chart`): the
/// edits are applied and gravity re-settles, and nothing is judged — a view
/// command must be able to SHOW a world state whose invariants fail (that is
/// exactly what the author needs to look at). Region-resolution failures still
/// error: an unresolvable edit has no world state to show.
pub fn replay_view(
    plan: &Plan,
    prefabs: &crate::compiler::registry::PrefabRegistry,
    structures: &BTreeMap<String, Vec<u8>>,
) -> Result<Option<EditReplay>, Failure> {
    let Some(mut r) = Replay::start(plan, prefabs, structures, &mut None) else {
        return Ok(None);
    };
    while r.lay_next()? {
        r.close_batch();
    }
    Ok(Some(r.finish()))
}

/// What each batch applied by an effect writes, cell → block, by batch id
/// ([`EditReplay::by_effect_writes`]).
#[derive(Default, serde::Serialize)]
pub struct WaitingWrites {
    writes: BTreeMap<String, BTreeMap<[i32; 3], String>>,
    /// The plan last dated and what dating it made: every judgement of one
    /// group is handed one plan, so the region model is dated once and shared
    /// ([`WaitingWrites::date`]). No part of what the writes are.
    #[serde(skip)]
    dated: crate::par::Once<Dated>,
}

/// What each batch applied by an effect writes, by batch id
/// ([`Plan::edit_writes`]).
type EditWrites = BTreeMap<String, BTreeMap<[i32; 3], String>>;

/// One plan's region model before and after [`WaitingWrites::date`]: the two
/// fields dating reads, and the two it writes (`None`: nothing to date).
struct Dated {
    events: Shared<crate::compiler::plan::RegionEvents>,
    firings: Shared<Vec<crate::compiler::plan::EditFiring>>,
    made: Option<(
        Shared<crate::compiler::plan::RegionEvents>,
        Shared<EditWrites>,
    )>,
}

impl FromIterator<(String, BTreeMap<[i32; 3], String>)> for WaitingWrites {
    fn from_iter<I: IntoIterator<Item = (String, BTreeMap<[i32; 3], String>)>>(iter: I) -> Self {
        WaitingWrites {
            writes: iter.into_iter().collect(),
            dated: Default::default(),
        }
    }
}

impl WaitingWrites {
    /// `plan` with these writes dated ([`Plan::with_edit_writes`]), taken from
    /// the last dating where that one's plan holds the same region model and
    /// the same firings — the two things it reads.
    fn date<'a>(&self, plan: &Plan<'a>) -> Option<Plan<'a>> {
        let d = self.dated.get_or_init(|| Dated {
            events: plan.region_events.clone(),
            firings: plan.edit_firings.clone(),
            made: plan
                .with_edit_writes(&self.writes)
                .map(|p| (p.region_events, p.edit_writes)),
        });
        if !Shared::same(&d.events, &plan.region_events)
            || !Shared::same(&d.firings, &plan.edit_firings)
        {
            return plan.with_edit_writes(&self.writes);
        }
        let (events, writes) = d.made.as_ref()?;
        let mut p = plan.clone();
        p.region_events = events.clone();
        p.edit_writes = writes.clone();
        Some(p)
    }
}

/// **One batch as it was laid**, before a batch that waits for its beat is
/// taken back out (spec-0151 §2: the replay lays, a check judges): what a
/// check of the batch reads beside the world it left ([`Replay::world`]).
#[derive(Clone, serde::Serialize)]
pub struct Laid {
    /// The batch id.
    pub id: String,
    /// When the batch is applied: into the built world, or by an effect
    /// (spec-0134 §6). Which of the two decides whether the world it leaves
    /// is judged (spec-0152 §6).
    pub applied: delvewright_dsl::EditApplied,
    /// The world before the batch.
    pub before: Assembled,
    /// Every cell the batch wrote, cell → block.
    pub writes: BTreeMap<[i32; 3], String>,
    /// The first gravity block the batch's re-settle dropped out of the
    /// world, and the cell it fell from.
    pub lost: Option<(String, [i32; 3])>,
    /// Every support-dependent block the script has placed so far, cell →
    /// block (cumulative across batches).
    pub support_watch: BTreeMap<[i32; 3], String>,
    /// The cells a `relight` verb of the script placed a fixture in.
    pub fixture_cells: BTreeSet<[i32; 3]>,
    /// Each placement verb's delivery: its index in the batch, the verb, and
    /// what it delivered.
    deliveries: Vec<(usize, &'static str, Delivery)>,
}

/// **The edit replay as a derivation** (spec-0017; spec-0151 §2): it lays the
/// script's batches over the assembled world one at a time, and judges none.
/// A caller lays a batch ([`Replay::lay_next`]), may hand [`Replay::world`]
/// and [`Replay::laid`] to a check, and closes the batch
/// ([`Replay::close_batch`]) before laying the next.
pub struct Replay<'p, 'c> {
    plan: &'p Plan<'c>,
    prefabs: &'p crate::compiler::registry::PrefabRegistry,
    structures: &'p BTreeMap<String, Vec<u8>>,
    batches: &'p [delvewright_dsl::EditBatch],
    next: usize,
    assembled: Assembled,
    commands: Vec<String>,
    by_effect: Vec<(String, Vec<String>)>,
    by_effect_writes: BTreeMap<String, BTreeMap<[i32; 3], String>>,
    outcomes: Vec<BatchOutcome>,
    placements: Vec<Placement>,
    support_watch: BTreeMap<[i32; 3], String>,
    fixture_cells: BTreeSet<[i32; 3]>,
    laid: Option<Laid>,
}

impl<'p, 'c> Replay<'p, 'c> {
    /// Start the replay over the pristine assembly the caller holds in
    /// `pristine` (taken out of it), or over a fresh one; `None` for a
    /// campaign with no edit script, which leaves `pristine` as it was.
    pub fn start(
        plan: &'p Plan<'c>,
        prefabs: &'p crate::compiler::registry::PrefabRegistry,
        structures: &'p BTreeMap<String, Vec<u8>>,
        pristine: &mut Option<Assembled>,
    ) -> Option<Self> {
        if !has_edits(plan.campaign) {
            return None;
        }
        let env = plan
            .campaign
            .world_edits
            .as_ref()
            .expect("has_edits checked");
        let assembled = pristine
            .take()
            .unwrap_or_else(|| assembled::assemble(plan, structures));
        Some(Replay {
            plan,
            prefabs,
            structures,
            batches: &env.content.batches,
            next: 0,
            assembled,
            commands: Vec::new(),
            by_effect: Vec::new(),
            by_effect_writes: BTreeMap::new(),
            outcomes: Vec::new(),
            placements: Vec::new(),
            support_watch: BTreeMap::new(),
            fixture_cells: BTreeSet::new(),
            laid: None,
        })
    }

    /// The world as the replay stands: after the batch just laid, while it is
    /// open.
    pub fn world(&self) -> &Assembled {
        &self.assembled
    }

    /// The batch just laid.
    ///
    /// # Panics
    /// When no batch is open.
    pub fn laid(&self) -> &Laid {
        self.laid.as_ref().expect("a batch is open")
    }

    /// Lay the next batch; `false` when the script is done.
    ///
    /// # Errors
    /// `DW0323` when a verb of the batch resolves nothing it can write.
    pub fn lay_next(&mut self) -> Result<bool, Failure> {
        assert!(self.laid.is_none(), "a batch is laid while another is open");
        let batches = self.batches;
        let Some(batch) = batches.get(self.next) else {
            return Ok(false);
        };
        self.next += 1;
        let plan = self.plan;
        let prefabs = self.prefabs;
        let structures = self.structures;
        let bid = batch.id.as_str();
        let area = plan
            .areas
            .iter()
            .find(|a| a.area_id == batch.area.as_str())
            .ok_or_else(|| Failure {
                code: DW_EDIT_UNRESOLVED,
                message: format!(
                    "world-edits batch `{bid}` targets area `{}` which the plan did not place — \
                     use a stage-1 area id",
                    batch.area
                ),
            })?;
        // The world before the batch: restored after a batch that waits for
        // its beat is judged (spec-0134 §6), and the world every batch's
        // darkness re-check is charged against (`DW1042`).
        let before = self.assembled.clone();
        let assembled = &mut self.assembled;
        let placements = &mut self.placements;
        let fixture_cells = &mut self.fixture_cells;
        let mut deliveries: Vec<(usize, &'static str, Delivery)> = Vec::new();

        // Named regions of this batch (strictly backward references, validated).
        let mut regions: BTreeMap<String, BTreeSet<[i32; 3]>> = BTreeMap::new();
        // Every cell this batch wrote, with the full (blockstate-carrying) form
        // for runtime materialization. Application order within the batch is the
        // verbs' order; within a verb, deterministic cell order.
        let mut batch_writes: BTreeMap<[i32; 3], String> = BTreeMap::new();

        for (ei, edit) in batch.edits.iter().enumerate() {
            let seed = stream_seed(plan.seed, &format!("edits/{bid}/{ei}"));
            match edit {
                WorldEdit::Select { name, shape } => {
                    let cells = resolve_shape(plan, area, bid, &regions, assembled, shape)
                        .map_err(|message| Failure {
                            code: DW_EDIT_UNRESOLVED,
                            message,
                        })?;
                    regions.insert(name.as_str().to_string(), cells);
                }
                WorldEdit::Fill { region, recipe } => {
                    let cells = used_region(bid, &regions, region.as_str())?;
                    check_recipe(bid, "fill", recipe)?;
                    for &cell in cells {
                        let block = pick(recipe, noise_at(seed, cell, recipe))
                            .ok_or_else(|| empty_recipe(bid, "fill"))?;
                        write_cell(assembled, &mut batch_writes, cell, block);
                    }
                }
                WorldEdit::Replace {
                    region,
                    matching,
                    recipe,
                } => {
                    let cells = used_region(bid, &regions, region.as_str())?;
                    check_recipe(bid, "replace", recipe)?;
                    let matches: BTreeSet<&str> =
                        matching.iter().map(|m| strip_ns(base_id(m))).collect();
                    for &cell in cells {
                        let Some(current) = assembled.blocks.get(&cell) else {
                            continue; // air never matches a base id
                        };
                        if !matches.contains(strip_ns(base_id(current))) {
                            continue;
                        }
                        let block = pick(recipe, noise_at(seed, cell, recipe))
                            .ok_or_else(|| empty_recipe(bid, "replace"))?;
                        write_cell(assembled, &mut batch_writes, cell, block);
                    }
                }
                WorldEdit::Carve { region } => {
                    let cells = used_region(bid, &regions, region.as_str())?;
                    for &cell in cells {
                        write_cell(assembled, &mut batch_writes, cell, "minecraft:air");
                    }
                }
                WorldEdit::Morph { region, op } => {
                    let cells = used_region(bid, &regions, region.as_str())?;
                    morph(assembled, &mut batch_writes, cells, op, seed, bid)?;
                }
                WorldEdit::Scatter {
                    region,
                    items,
                    density,
                    avoid,
                    spacing,
                    limit,
                } => {
                    let cells = used_region(bid, &regions, region.as_str())?.clone();
                    let avoid_fp = avoid_footprint(bid, &regions, avoid)?;
                    let d = scatter(
                        assembled,
                        &mut batch_writes,
                        &cells,
                        &avoid_fp,
                        items,
                        *density,
                        *spacing,
                        *limit,
                        seed,
                        bid,
                    )?;
                    placements.push(d.record(bid, ei, "scatter"));
                    deliveries.push((ei, "scatter", d));
                }
                WorldEdit::Plant {
                    region,
                    tree,
                    count,
                    avoid,
                    spacing,
                } => {
                    let cells = used_region(bid, &regions, region.as_str())?.clone();
                    let avoid_fp = avoid_footprint(bid, &regions, avoid)?;
                    let d = plant(
                        assembled,
                        &mut batch_writes,
                        &cells,
                        &avoid_fp,
                        *tree,
                        *count,
                        spacing.unwrap_or(4),
                        seed,
                    );
                    placements.push(d.record(bid, ei, "plant"));
                    deliveries.push((ei, "plant", d));
                }
                WorldEdit::Fragment {
                    prefab,
                    frame,
                    at,
                    rotation,
                } => {
                    fragment(
                        assembled,
                        &mut batch_writes,
                        plan,
                        area,
                        bid,
                        prefabs,
                        structures,
                        prefab,
                        frame,
                        *at,
                        rotation.unwrap_or(delvewright_dsl::FragmentRotation::None),
                    )?;
                }
                WorldEdit::Relight {
                    region,
                    fixture,
                    min_light,
                } => {
                    let cells = used_region(bid, &regions, region.as_str())?.clone();
                    relight_region(
                        assembled,
                        &mut batch_writes,
                        fixture_cells,
                        plan,
                        batch,
                        bid,
                        &cells,
                        *fixture,
                        *min_light,
                    )?;
                }
                // L2 massing verbs (spec-0017) were applied at PLAN time
                // (`crate::compiler::massing`, inside `Plan::build`) — the assembly this
                // replay started from already reflects them. Their batch
                // bounds come from `plan.massing_bounds` below.
                WorldEdit::SwapPiece { .. }
                | WorldEdit::InsertPiece { .. }
                | WorldEdit::RemovePiece { .. }
                | WorldEdit::RewireSocket { .. }
                | WorldEdit::ReseedPiece { .. } => {}
            }
        }

        // Re-settle gravity over the edited map (the runtime edits are
        // `setblock`/`fill` on a live world — a falling block placed unsupported
        // falls, exactly like placement). A despawn is a defect (DW0313's rule),
        // attributed to this batch by its check.
        // Only the columns the batch wrote: the rest stand settled.
        let written = batch_writes.keys().map(|c| (c[0], c[2])).collect();
        let settled =
            assembled::resettle(std::sync::Arc::make_mut(&mut assembled.blocks), &written);
        assembled.settled_away(&settled);
        let lost = settled
            .iter()
            .find(|s| s.to.is_none())
            .map(|s| (s.block.to_string(), s.from));

        // Every support-dependent block this batch placed joins the cumulative
        // watch list; a later batch that carves its support is what DW0354
        // catches.
        for (cell, block) in &batch_writes {
            if needs_support(block) {
                self.support_watch.insert(*cell, block.clone());
            }
        }
        self.laid = Some(Laid {
            id: bid.to_string(),
            applied: batch.applied,
            before,
            writes: batch_writes,
            lost,
            support_watch: self.support_watch.clone(),
            fixture_cells: self.fixture_cells.clone(),
            deliveries,
        });
        Ok(true)
    }

    /// Close the batch just laid: its runtime materialization and frame
    /// bounds. A batch that waits for its beat (spec-0134 §6) was laid with
    /// its writes applied — a check of it sees the world it makes — and is now
    /// taken back out, so every later batch, the final build and its proofs
    /// see the world without it. Its lines are its own function, run by
    /// `apply-edits`.
    ///
    /// # Panics
    /// When no batch is open.
    pub fn close_batch(&mut self) {
        let laid = self.laid.take().expect("a batch is open");
        let batch = &self.batches[self.next - 1];
        let bid = laid.id.as_str();
        if batch.applied == delvewright_dsl::EditApplied::ByEffect {
            self.assembled = laid.before;
            self.by_effect
                .push((bid.to_string(), coalesce_commands(&laid.writes)));
            self.outcomes.push(BatchOutcome {
                id: bid.to_string(),
                bounds: bounds_of(laid.writes.keys()),
            });
            self.by_effect_writes.insert(bid.to_string(), laid.writes);
            return;
        }
        self.commands.extend(coalesce_commands(&laid.writes));
        self.outcomes.push(BatchOutcome {
            id: bid.to_string(),
            bounds: bounds_of(laid.writes.keys())
                .or_else(|| self.plan.massing_bounds.get(bid).copied()),
        });
    }

    /// The replay, done.
    ///
    /// # Panics
    /// When a batch is still open.
    pub fn finish(self) -> EditReplay {
        assert!(self.laid.is_none(), "the replay finished with a batch open");
        EditReplay {
            assembled: self.assembled,
            commands: self.commands,
            by_effect: self.by_effect,
            by_effect_writes: self.by_effect_writes,
            batches: self.outcomes,
            warnings: Vec::new(),
            placements: self.placements,
        }
    }
}

/// **The check of one laid batch, whole** (spec-0017): what the batch wrote
/// ([`judge_written`]) and the world it leaves — relight re-entry,
/// walkability, boundary safety, each failure naming the batch — in the
/// order the ground judged them. `build/edit-batch` judges a batch applied by
/// an effect by it. Advisories go to `warnings`: a finding the campaign's
/// declared intents only report is one of them, and the proofs after it are
/// judged all the same ([`Judging`]).
///
/// The world is judged with what every batch that waits for its beat writes
/// (`waiting`) dated at that beat, as the final world is: a leg after the beat
/// of another batch is walked over that batch's cells, never over the ground it
/// replaced.
///
/// # Errors
/// The first refusal, naming the batch.
pub fn judge_batch(
    plan: &Plan,
    waiting: &WaitingWrites,
    world: &Assembled,
    laid: &Laid,
    warnings: &mut Vec<Diagnostic>,
) -> Result<(), Failure> {
    judge_laid(plan, world, laid, warnings, Some(waiting))
}

/// **What one laid batch wrote, judged** (spec-0017; spec-0152 §6): gravity
/// (`DW0313`), each placement verb's delivery (`DW0864`/`DW1191`), a write
/// onto a trap's hardware (`DW0352`), support validity (`DW0354`/`DW1180`)
/// and the gate regions a batch writes into (`DW0353`) — each read off the
/// batch's writes and the cells round them, never off the whole world. What
/// `build/edit-batch` judges of a batch applied at build. Advisories go to
/// `warnings`.
///
/// # Errors
/// The first refusal, naming the batch.
pub fn judge_written(
    plan: &Plan,
    world: &Assembled,
    laid: &Laid,
    warnings: &mut Vec<Diagnostic>,
) -> Result<(), Failure> {
    judge_laid(plan, world, laid, warnings, None)
}

/// [`judge_batch`] (`whole`, the waiting batches' writes) or [`judge_written`]: one sequence, so the
/// written half is judged in the same order by both.
fn judge_laid(
    plan: &Plan,
    world: &Assembled,
    laid: &Laid,
    warnings: &mut Vec<Diagnostic>,
    whole: Option<&WaitingWrites>,
) -> Result<(), Failure> {
    let bid = laid.id.as_str();
    let mut judging = Judging::every(plan, warnings);
    for (ei, verb, d) in &laid.deliveries {
        let found = placement_finding(bid, *ei, verb, *d).map(|w| judging.warnings.extend(w));
        judging.take(found)?;
    }
    if let Some((block, from)) = &laid.lost {
        return Err(Failure {
            code: assembled::DW_GRAVITY_DESPAWN,
            message: format!(
                "world-edits batch `{bid}` places gravity-affected `{block}` at {from:?} with no \
                 support anywhere below — it would fall out of the void world and despawn, \
                 silently deforming the map. Give it a substrate (fill solid blocks below \
                 it first) or use a non-falling block; do NOT keep the edit and hope the \
                 hole is harmless"
            ),
        });
    }
    // Trap-hardware integrity first: it is a *structural* clash the geometry
    // proofs below can never see (they model walkability and light, not
    // whether a dispenser is still a dispenser).
    judging.take(check_trap_hardware(plan, bid, &laid.writes))?;
    if let Some(waiting) = whole {
        let said = format!("{AFTER_BATCH}{bid}`: ");
        let dated = waiting.date(plan);
        let plan = dated.as_ref().unwrap_or(plan);
        check_world_invariants(plan, world, Some(&laid.before), &said, &mut judging)?;
    }
    let supported = check_support(
        world,
        bid,
        &laid.support_watch,
        &laid.fixture_cells,
        judging.warnings,
    );
    judging.take(supported)?;
    warnings.extend(gate_region_warnings(plan, bid, &laid.writes));
    Ok(())
}

/// **How the proofs of one world are judged in a row**: what each of them
/// refuses, taken by the kind of its code under the campaign's declared
/// intents (spec-0151 §7, the bench's own rule). A finding those intents only
/// report is an advisory, and the proofs after it are judged all the same; one
/// that refuses ends the judgement. Asked for one code (`only`), every other
/// refusal is passed over, so a fault is found behind any other.
struct Judging<'w> {
    intents: delvewright_dsl::Intents,
    only: Option<DwCode>,
    warnings: &'w mut Vec<Diagnostic>,
    /// Every cell the darkness check found dark in the world judged.
    dark: BTreeSet<[i32; 3]>,
}

impl<'w> Judging<'w> {
    fn every(plan: &Plan, warnings: &'w mut Vec<Diagnostic>) -> Self {
        Judging {
            intents: plan.campaign.world.content.declared_intents(),
            only: None,
            warnings,
            dark: BTreeSet::new(),
        }
    }

    fn only(plan: &Plan, code: DwCode, warnings: &'w mut Vec<Diagnostic>) -> Self {
        Judging {
            only: Some(code),
            ..Judging::every(plan, warnings)
        }
    }

    /// Take one proof's verdict: `Err` when it ends the judgement.
    fn take(&mut self, verdict: Result<(), Failure>) -> Result<(), Failure> {
        let Err(f) = verdict else { return Ok(()) };
        if self.only.is_some_and(|c| c != f.code) {
            return Ok(());
        }
        if self.intents.severity(f.code.kind()) == delvewright_dsl::Severity::Warning {
            self.warnings.push(Diagnostic::new(
                f.code,
                "build",
                "build/edit-batch",
                f.message,
            ));
            return Ok(());
        }
        Err(f)
    }
}

/// One world of the replay refused under one code, as [`BuiltWorlds::batch_that_made`]
/// compares it with another's.
struct Fault {
    message: String,
    /// Every dark cell of the world, for the darkness check's refusal: its
    /// words name a few of them and count the rest.
    dark: BTreeSet<[i32; 3]>,
}

impl Fault {
    /// Whether `self` is `finished`'s own fault: some cell dark in both, or
    /// the same words about the same objects.
    fn is(&self, code: DwCode, finished: &Fault) -> bool {
        if code == crate::compiler::light::DW_DARK_UNMITIGATED {
            !self.dark.is_disjoint(&finished.dark)
        } else {
            self.message == finished.message
        }
    }
}

/// How a refusal of the world one batch leaves opens: the batch it was judged
/// after, which is no word of the finished world's.
const AFTER_BATCH: &str = "after world-edits batch `";

/// **The worlds the batches applied at build leave, in order, laid again** for
/// a refused build: the world under every batch first, the finished one last.
/// `judged` is the plan they are judged by, what every batch that waits for
/// its beat writes dated in it, as the final world's is.
struct BuiltWorlds<'c> {
    judged: Plan<'c>,
    worlds: Vec<Assembled>,
    /// The batch that made each world after the first.
    made_by: Vec<String>,
}

impl<'c> BuiltWorlds<'c> {
    /// `lay` is the plan the replay is laid by, over `pristine` or a fresh
    /// assembly. `None` when the script lays nothing.
    fn lay(
        lay: &Plan,
        judged: &Plan<'c>,
        prefabs: &crate::compiler::registry::PrefabRegistry,
        structures: &BTreeMap<String, Vec<u8>>,
        mut pristine: Option<Assembled>,
    ) -> Option<Self> {
        let mut r = Replay::start(lay, prefabs, structures, &mut pristine)?;
        let mut worlds: Vec<Assembled> = vec![r.world().clone()];
        let mut made_by: Vec<String> = Vec::new();
        while r.lay_next().ok()? {
            let built = r.laid().applied == delvewright_dsl::EditApplied::AtBuild;
            let id = r.laid().id.clone();
            r.close_batch();
            if built {
                worlds.push(r.world().clone());
                made_by.push(id);
            }
        }
        let judged = judged
            .with_edit_writes(&r.finish().by_effect_writes)
            .unwrap_or_else(|| judged.clone());
        Some(BuiltWorlds {
            judged,
            worlds,
            made_by,
        })
    }

    /// What world `i` is refused for under `judging`, in its own words.
    fn refusal(&self, i: usize, judging: &mut Judging<'_>) -> Option<Failure> {
        let before = i.checked_sub(1).map(|b| &self.worlds[b]);
        check_world_invariants(&self.judged, &self.worlds[i], before, "", judging).err()
    }

    /// What the finished world is refused for first, or `None` where these
    /// proofs pass it.
    fn finished_refusal(&self) -> Option<Failure> {
        let mut unread = Vec::new();
        let mut judging = Judging::every(&self.judged, &mut unread);
        self.refusal(self.made_by.len(), &mut judging)
    }

    /// World `i` judged for `code` alone.
    fn fault(&self, i: usize, code: DwCode) -> Option<Fault> {
        let mut unread = Vec::new();
        let mut judging = Judging::only(&self.judged, code, &mut unread);
        let refused = self.refusal(i, &mut judging)?;
        Some(Fault {
            message: refused.message,
            dark: std::mem::take(&mut judging.dark),
        })
    }

    /// **The batch that made what the finished world is refused for under
    /// `code`** (spec-0152 §6): the finished world is judged for that code
    /// alone, and each earlier one after it, until one does not hold the
    /// finished world's own fault. The batch after that one made it. A fault
    /// of a half-laid world that a later batch repairs is no batch's here.
    /// `None` when the world under every batch holds the fault too, or the
    /// worlds laid again do not show it.
    fn batch_that_made(&self, code: DwCode) -> Option<&str> {
        let finished = self.fault(self.made_by.len(), code)?;
        (0..self.made_by.len())
            .rev()
            .find(|&i| !self.fault(i, code).is_some_and(|f| f.is(code, &finished)))
            .map(|i| self.made_by[i].as_str())
    }
}

/// **What a refused build says of its world, and which batch it names**: the
/// finished world's own refusal, its code and its words first and unchanged,
/// then beside it the batch applied at build that made it
/// ([`BuiltWorlds::batch_that_made`]), or that no single batch was found.
///
/// A refusal of the world a batch applied by an effect leaves is judged before
/// the finished world is. Where the finished world is refused by the same
/// proofs, its refusal is the one said; where they pass it, the refusal is
/// that batch's, whose name it opens with. A refusal under a code no batch is
/// named for is returned as it is.
pub(crate) fn name_the_maker(
    refused: Failure,
    lay: &Plan,
    judged: &Plan,
    prefabs: &crate::compiler::registry::PrefabRegistry,
    structures: &BTreeMap<String, Vec<u8>>,
    pristine: Option<Assembled>,
) -> Failure {
    if !crate::compiler::emit::names_a_batch(refused.code) {
        return refused;
    }
    let built = BuiltWorlds::lay(lay, judged, prefabs, structures, pristine);
    let refused = if refused.message.starts_with(AFTER_BATCH) {
        match built.as_ref().and_then(BuiltWorlds::finished_refusal) {
            Some(own) => own,
            None => return refused,
        }
    } else {
        refused
    };
    let made = built.as_ref().and_then(|b| b.batch_that_made(refused.code));
    let beside = match made {
        Some(b) => format!(
            "World-edits batch `{b}` made this: the world it leaves is refused for it, and the \
             world before it is not"
        ),
        None => "No single world-edits batch was found to have made this".to_string(),
    };
    Failure {
        code: refused.code,
        message: format!("{}. {beside}", refused.message.trim_end_matches('.')),
    }
}

/// The worlds of one judgement whose reach graphs are let go when it ends,
/// however it ends ([`crate::compiler::nav::let_graphs_go`]); never `kept`,
/// the world other judgements read too.
struct LetGo {
    kept: Option<[u8; 32]>,
    worlds: Vec<[u8; 32]>,
}

impl Drop for LetGo {
    fn drop(&mut self) {
        self.worlds.retain(|w| Some(*w) != self.kept);
        crate::compiler::nav::let_graphs_go(&self.worlds);
    }
}

/// Re-prove the post-edit invariants over the assembled world, `said` before
/// the words of any failure. Every proof is judged, whatever one before it
/// only reports ([`Judging`]). Mirrors the final build's pass order: relight first
/// (its fixtures join the nav world, classified by the collision table), then
/// the walkability proofs, then boundary safety.
fn check_world_invariants(
    plan: &Plan,
    assembled: &Assembled,
    before: Option<&Assembled>,
    said: &str,
    judging: &mut Judging<'_>,
) -> Result<(), Failure> {
    // The world the final build's proofs judge (`Assembled::judged_within`,
    // the boundary's playable region grown by its margin), here as there:
    // ground past it is placed and judged by nothing, and a re-check over the
    // whole placed world walked a window more than twice the build's own.
    let columns = crate::compiler::emit::judged_columns(plan);
    let judged = columns.and_then(|(lo, hi)| assembled.judged_within(lo, hi));
    let assembled = judged.as_ref().map_or(assembled, |(a, _)| a);
    let judged_before = before.and_then(|b| columns.and_then(|(lo, hi)| b.judged_within(lo, hi)));
    let before = judged_before.as_ref().map(|(a, _)| a).or(before);
    let geometry = crate::compiler::light::geometry_world(assembled);
    // The darkness re-check is charged what the batch changes, against the
    // world it was written over (`DW1042`): never the whole island again.
    let since = before.map(crate::compiler::light::geometry_world);
    let relight = crate::compiler::light::relight_with(plan, assembled, &geometry, since.as_ref());
    crate::note!("{said}{}", relight.binding.cost.line());
    let ctx = |e: Failure| Failure {
        code: e.code,
        message: format!("{said}{}", e.message),
    };
    judging.dark.clone_from(&relight.dark);
    for d in &relight.diagnostics {
        judging.take(Err(ctx(d.clone())))?;
    }
    // This world's graphs are let go when its judgement ends: no other batch
    // and no later stage asks about it. The world before the batch is every
    // other batch's too, and stays.
    let kept = since.as_ref().map(World::reach_key);
    let mut going = LetGo {
        kept,
        worlds: vec![geometry.reach_key()],
    };
    // Every premise the campaign states about this world (`nav::Premises`), not
    // the subset this call site happened to think of. The batch checks below are
    // the SAME proofs the final build runs — `check_critical_path`,
    // `check_checkpoints`, `verify_boundary_safety` — so a world built here from
    // a smaller premise set would let a batch pass a proof the build then fails,
    // or, worse and what actually happened, pass one the build also passed
    // vacuously. The world-generator ambient (spec-0013 `horizon`) is one of
    // them: under `ocean` the pinned superflat puts bedrock under every column,
    // so there is no void to step into and the hazard is stranding instead. The
    // declared lethal volumes are another, and were missing here exactly as they
    // were missing from `emit::build`'s edit arm.
    let premises = crate::compiler::nav::Premises::of_plan(plan, assembled.gate_seals.clone());
    // The seats each respawn puts a body on, derived over this batch's world,
    // as the final build derives them over its own.
    let with_fixtures = crate::compiler::light::lit_world(assembled, &relight, geometry, premises)
        .with_rest_seats(plan);
    going.worlds.push(with_fixtures.reach_key());
    // Each act's stance over this batch's world, derived once for every proof
    // of the batch (spec-0151 §2), as the build derives the final world's.
    let stanced = plan.act_stances.is_none().then(|| {
        let (stances, clicks) = crate::compiler::nav::stances(plan, &with_fixtures);
        plan.clone().with_stances(stances, clicks)
    });
    let plan = stanced.as_ref().unwrap_or(plan);
    if crate::compiler::nav::needs_world(plan) {
        // `DW0891` before `DW0510`, here as in `emit::build` — spec-0062 §4's
        // order, and this is the OTHER entry point it has to hold at. A batch
        // replay that asked the route proof first would report a closed route
        // over a hazard nobody could see, which is the symptom rather than the
        // cause; and a rule bound at one of two doors is bound at neither.
        let danger = crate::compiler::lethal::check_danger_is_visible(
            plan,
            &with_fixtures,
            &assembled.blocks,
            plan.campaign_start().map(|(_, pos)| pos),
        )
        .1;
        judging.take(danger.map(|_| ()).map_err(ctx))?;
        // `DW0943` after `DW0891`, at this door as at `emit::build`'s.
        let blind = crate::compiler::blind::check(
            plan,
            &with_fixtures,
            plan.campaign_start().map(|(_, pos)| pos),
        )
        .1;
        judging.take(blind.map(|_| ()).map_err(ctx))?;
        // spec-0086 §4 before the route proofs, here as in `emit::build`: a
        // loop that cannot be polled, seen through or tiled is the cause, and a
        // route its slab closes is the consequence. The seating pass has not
        // run at this door, so the body arm reads every declared post and no
        // wave seat; the final build reads both.
        //
        // A refusal here prints the binding of the pass that refused, before
        // the refusal, so the numbers that repair it (the fog end the kernel
        // read, the near range, the largest shift) reach the author whichever
        // pass decides. A batch this pass admits prints nothing: the final
        // build judges the world again and prints its own, so a build prints
        // one binding line, the deciding pass's.
        if !plan.loops.is_empty() {
            let seats = BTreeMap::new();
            let (binding, refusal) =
                crate::compiler::r#loop::check(&crate::compiler::r#loop::Inputs {
                    plan,
                    world: &with_fixtures,
                    blocks: &assembled.blocks,
                    placements: &relight.placements,
                    seals: &assembled.gate_seals,
                    wave_seats: &seats,
                });
            if let Some(f) = refusal {
                crate::compiler::notes::err(binding.line().to_string());
                judging.take(Err(ctx(f)))?;
            }
        }
        // `DW1041` before the route proof, here as in `emit::build`: a declared
        // jump no body makes is the cause, and the leg it was declared to carry
        // closing is the consequence. Printed only when this pass refuses, as
        // the loop binding is.
        if !plan.jumps.is_empty() {
            let (binding, _, verdict) =
                crate::compiler::nav::check_declared_jumps(plan, &with_fixtures);
            if let Err(f) = verdict {
                crate::compiler::notes::err(binding.line().to_string());
                judging.take(Err(ctx(f)))?;
            }
        }
        // `DW0311`, with the proofs over the vehicle class judged before the
        // route's verdict, here as in `emit::build`: a vehicle out of its
        // medium is the cause, and the leg it could not carry — judged as the
        // walk it is not — the consequence. Printed only when this pass
        // refuses, as the loop binding is.
        let (route_binding, route_verdict) =
            crate::compiler::nav::check_critical_path_bound(plan, &with_fixtures);
        let (vb, vehicle_verdict) = crate::compiler::nav::vehicle::judge_plan_vehicles(
            plan,
            &with_fixtures,
            route_binding.ridden,
        );
        if vehicle_verdict.is_err() {
            crate::compiler::notes::err(vb.line().to_string());
        }
        judging.take(vehicle_verdict.map(|_| ()).map_err(ctx))?;
        judging.take(route_verdict.map(|_| ()).map_err(ctx))?;
        let seats = crate::compiler::nav::check_checkpoints(plan, &with_fixtures);
        judging.take(seats.map(|_| ()).map_err(ctx))?;
    }
    // `DW0318` BEFORE the boundary proof, and the order is load-bearing rather
    // than tidy: `nav::boundary_void` counts a flooded cell as fall-arrest, so a
    // bottomless column with water pouring down it reads as *supported* and the
    // boundary proof goes quiet on exactly the columns the water escaped
    // through. Escaping fluid is therefore a false premise of the proof that
    // runs next, the same way an unsettled gravity block is a false premise of
    // everything downstream of `DW0313`. Clear it first, then ask about the
    // player.
    //
    // A batch can create the condition either way round — `fill` with a fluid
    // block, or a `carve` that opens the wall which was holding one — and the
    // flood model re-runs over the edited world every batch regardless. Naming
    // the batch is what this call site adds over the stage-10 floor.
    //
    // `verify_boundary_safety` runs this same proof first and would raise the
    // same finding, so what this call adds is the ATTRIBUTION and nothing else:
    // `ctx` names the batch that made the world leak, which a reader chasing a
    // stage-7 edit needs and the stage-10 floor cannot know. The sequence
    // itself is no longer this call site's to get right.
    if let Some(e) = crate::compiler::nav::measure_fluid_escape(&with_fixtures).finding() {
        judging.take(Err(ctx(e)))?;
    }
    let starts = body_starts(plan, &with_fixtures).roots;
    let bounds = crate::compiler::nav::verify_boundary_safety_of(plan, &with_fixtures, &starts);
    judging.take(bounds.map(|_| ()).map_err(ctx))
}

/// Every cell whose **block** a trap's hardware depends on (its trigger or
/// hazard cell, its dispenser socket, its disarm affordance), mapped to what
/// it holds, in words. Content order decides ties, so a message is
/// deterministic. What the edit replay keeps a batch off (`DW0352`): a batch
/// lands before `trap_setup` wires the trap.
fn trap_hardware(plan: &Plan) -> BTreeMap<[i32; 3], String> {
    let mut out: BTreeMap<[i32; 3], String> = BTreeMap::new();
    for t in &plan.traps {
        out.entry(t.trigger_cell)
            .or_insert_with(|| format!("trap `{}`'s trigger/hazard", t.id));
        if let Some(d) = t.dispenser {
            out.entry(d)
                .or_insert_with(|| format!("trap `{}`'s dispenser socket", t.id));
        }
        if let Some(dis) = &t.disarm {
            out.entry(dis.via_cell)
                .or_insert_with(|| format!("trap `{}`'s disarm affordance", t.id));
        }
    }
    out
}

/// **Every cell whose block the engine placed and keeps** (spec-0148 §4.3),
/// mapped to what it holds, in words: a trap's hardware ([`trap_hardware`],
/// the cells the edit replay keeps a batch off), a timed gate's region, a
/// bonfire's rest object and every press block the compiler places. An
/// authored write over one is a write to the engine's own state (`DW1150`,
/// `compiler::authored::space`): it lands after setup, and the engine's
/// block is what every proof of it reads. A stage-7 batch lands before the
/// engine sets its timed gates, rests and press blocks, which then replace
/// what the batch laid, so the replay keeps a batch off the trap's hardware
/// alone.
pub fn engine_kept(plan: &Plan) -> BTreeMap<[i32; 3], String> {
    let mut out = trap_hardware(plan);
    for g in &plan.timed_gates {
        let (a, b) = g.gate_region;
        let lo = [0, 1, 2].map(|i| a[i].min(b[i]));
        let hi = [0, 1, 2].map(|i| a[i].max(b[i]));
        for c in crate::compiler::assembled::region_cells(lo, hi) {
            out.entry(c)
                .or_insert_with(|| format!("timed gate `{}`'s region", g.id));
        }
    }
    for cp in plan.checkpoints.iter().filter(|c| c.rest) {
        out.entry(cp.at)
            .or_insert_with(|| format!("the rest object of the bonfire at `{}`", cp.anchor));
    }
    for p in plan.presses().iter().filter(|p| p.places_block) {
        out.entry(p.cell)
            .or_insert_with(|| format!("the press block `{}` at `{}`", p.block, p.anchor));
    }
    out
}

/// **Trap-hardware integrity** (`DW0352`, map-editor audit). The runtime order
/// inside `setup_finish` is `world_edits` → … → `trap_setup`: an edit that
/// filled or carved a trap's trigger, dispenser socket or disarm cell lands
/// FIRST, and `trap_setup`'s `item replace block … container.0` then addresses
/// a block that is no longer a container — which vanilla fails **silently**.
/// The trap ships dead, its `DW0342` completability proof still green (that
/// proof reasons about the *planned* hazard, not the surviving hardware). No
/// geometry proof can see this, so it gets its own structural check.
fn check_trap_hardware(
    plan: &Plan,
    bid: &str,
    batch_writes: &BTreeMap<[i32; 3], String>,
) -> Result<(), Failure> {
    if plan.traps.is_empty() {
        return Ok(());
    }
    let hardware = trap_hardware(plan);
    for (cell, block) in batch_writes {
        let Some(what) = hardware.get(cell) else {
            continue;
        };
        return Err(Failure {
            code: DW_EDIT_TRAP_HARDWARE,
            message: format!(
                "world-edits batch `{bid}` writes `{block}` at [{}, {}, {}] — that cell is \
                 {what}. `setup_finish` runs `world_edits` BEFORE `trap_setup`, so this edit \
                 lands first and the trap is then wired into a block that is no longer there: \
                 `item replace block … container.0` on a non-container fails SILENTLY, and the \
                 delve ships a dead trap with every proof green (`DW0342` proves the planned \
                 hazard, not the surviving hardware). Move the region off the trap's \
                 trigger/dispenser/disarm cells, or re-anchor the trap; do NOT assume the edit \
                 leaves the redstone intact",
                cell[0], cell[1], cell[2]
            ),
        });
    }
    Ok(())
}

/// **Gate-region collision** (`DW0353`, advisory). A `close-gate` fills its
/// region with the gate anchor's declared block and `open-gate` clears it back
/// to air, so anything a batch wrote inside that region is destroyed by the
/// first close/open cycle. The proofs stay sound — the occupancy model already
/// treats gate regions as gate-controlled — so this warns: an author may
/// legitimately be dressing the *closed* state.
fn gate_region_warnings(
    plan: &Plan,
    bid: &str,
    batch_writes: &BTreeMap<[i32; 3], String>,
) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for ev in &*plan.region_events {
        if !ev.fills() {
            continue;
        }
        let (lo, hi) = ev.region;
        let hits: Vec<[i32; 3]> = batch_writes
            .keys()
            .copied()
            .filter(|c| (0..3).all(|a| c[a] >= lo[a] && c[a] <= hi[a]))
            .collect();
        let Some(first) = hits.first() else { continue };
        out.push(Diagnostic::new(
            DW_EDIT_GATE_REGION,
            "world-edits",
            format!("/content/batches/{bid}"),
            format!(
                "world-edits batch `{bid}` writes {} cell(s) (first [{}, {}, {}]) inside the \
                 region [{}, {}, {}]..[{}, {}, {}] a runtime write lays its own block in — a \
                 `close-gate`, a `fill-region`, a `set-block`, a laid way, or a prop the \
                 datapack sets — and a gate's dual clears it to AIR, so the write erases the \
                 edit: the dressing you see in `delvec frames --campaign` is not what players see once \
                 it lands. Move the edit outside that region, or keep it only if you are \
                 deliberately dressing the state before the write",
                hits.len(),
                first[0],
                first[1],
                first[2],
                lo[0],
                lo[1],
                lo[2],
                hi[0],
                hi[1],
                hi[2],
            ),
        ));
        // One finding per gate region is enough: the remedy is the same for
        // every cell, and a listing would be noise.
    }
    out
}

/// Whether a block needs a neighbour to stay, by the pinned jar's measured
/// `canSurvive` rule ([`delvewright_dsl::support`]) — the one rule `DW1002`
/// judges the shipped world by.
fn needs_support(block: &str) -> bool {
    matches!(
        delvewright_dsl::support::needs(block),
        Some(delvewright_dsl::support::Needs::Support(_))
    )
}

/// **Support validity** (`DW0354`) at batch close. Every support-dependent
/// block the script has placed so far is re-checked against the *current*
/// world by the pinned jar's measured `canSurvive` rule
/// ([`delvewright_dsl::support`]): a later batch that carved the floor out from
/// under a torch, or a `scatter` that dropped flowers onto bare stone, leaves a
/// block the server pops off as an item the first time a shape update reaches
/// it — the edit silently undone, with the compile-time model (which has no
/// item-drop physics) still showing it in every frame.
///
/// Advisory for decoration — the finished world is judged by `DW1002`, which
/// refuses a block the build ships unheld. **Error** when the popped block is a
/// fixture the script's own `relight` verb placed: that is a declared
/// `min_light` guarantee, and losing it re-darkens a region the `DW0211` proof
/// passed. Findings are aggregated per block — a carved floor can strand
/// hundreds of flowers, and hundreds of identical lines are noise, not
/// information.
fn check_support(
    assembled: &Assembled,
    bid: &str,
    watch: &BTreeMap<[i32; 3], String>,
    fixture_cells: &BTreeSet<[i32; 3]>,
    warnings: &mut Vec<Diagnostic>,
) -> Result<(), Failure> {
    // block id → (count, first offending cell, what its rule asks)
    let mut agg: BTreeMap<String, (usize, [i32; 3], String)> = BTreeMap::new();
    for (cell, block) in watch {
        // A later batch overwrote this cell: it is no longer our placement.
        let base = strip_ns(base_id(block));
        match assembled.blocks.get(cell) {
            Some(current) if strip_ns(base_id(current)) == base => {}
            _ => continue,
        }
        let Some(delvewright_dsl::support::Needs::Support(rules)) =
            delvewright_dsl::support::needs(block)
        else {
            continue;
        };
        let at = |f: delvewright_dsl::blockshape::Face| -> &str {
            let o = f.offset();
            assembled
                .blocks
                .get(&[cell[0] + o[0], cell[1] + o[1], cell[2] + o[2]])
                .map_or("minecraft:air", |s| &**s)
        };
        if rules.iter().any(|r| r.holds(at(r.cell))) {
            continue;
        }
        let asks = rules
            .iter()
            .map(|r| {
                format!(
                    "the block {} to {} (there is `{}`)",
                    crate::compiler::attached::beside(r.cell),
                    r.describe(),
                    at(r.cell)
                )
            })
            .collect::<Vec<_>>()
            .join("; or ");
        // A broken relight fixture is a broken lighting guarantee: error now,
        // naming the cell precisely (there are never many).
        if fixture_cells.contains(cell) {
            return Err(Failure {
                code: DW_EDIT_RELIGHT_SUPPORT,
                message: format!(
                    "after world-edits batch `{bid}`: the `relight` fixture `{block}` at \
                     [{}, {}, {}] is held by none of its neighbours — it needs {asks} — so \
                     the server pops it off as an item the first time a shape update reaches \
                     it, and the region silently loses the `min_light` the `DW0211` proof \
                     accepted. Keep the fixture's support intact (order the carving batch \
                     BEFORE the `relight`), or move the fixture; do NOT ship a light source \
                     the world drops on the floor",
                    cell[0], cell[1], cell[2]
                ),
            });
        }
        let entry = agg.entry(base.to_string()).or_insert((0, *cell, asks));
        entry.0 += 1;
    }
    for (block, (count, first, asks)) in agg {
        warnings.push(Diagnostic::new(
            DW_EDIT_SUPPORT,
            "world-edits",
            format!("/content/batches/{bid}"),
            format!(
                "after world-edits batch `{bid}`: {count} placed `{block}` block(s) are held by \
                 none of their neighbours (first at [{}, {}, {}], which needs {asks}). The \
                 server pops a block its `canSurvive` rule does not hold off as an item the \
                 first time a shape update reaches it, so these writes vanish in the delivered \
                 world while every frame still shows them, and a build that ships one is \
                 refused (`DW1002`). Fix the support (put soil under flora, keep the floor \
                 under a torch) or reorder the batches so the carve happens first",
                first[0], first[1], first[2],
            ),
        ));
    }
    Ok(())
}

/// Every resolved anchor of the plan as a reachability root — the same roots the
/// relight pass floods from (a `Point`'s cell; a `Gate`'s `from` corner), each
/// carrying the AABB of the piece that DECLARES it.
///
/// The bounds are not decoration: seating an anchor is a nearest-standable-cell
/// snap, and an unconfined one walks through solid geometry (see
/// [`crate::compiler::nav::AnchorRoot`]). `plan.anchors` is a `BTreeMap`, so the order here
/// is deterministic (ADR-0006).
pub fn anchor_starts(plan: &Plan) -> Vec<crate::compiler::nav::AnchorRoot> {
    plan.anchors
        .iter()
        .map(|((area_id, _), resolved)| anchor_root(plan, area_id, resolved))
        .collect()
}

/// One resolved anchor as a reachability root (see [`anchor_starts`]).
fn anchor_root(
    plan: &Plan,
    area_id: &str,
    resolved: &ResolvedAnchor,
) -> crate::compiler::nav::AnchorRoot {
    let at = match resolved {
        ResolvedAnchor::Point { pos, .. } => *pos,
        ResolvedAnchor::Gate { from, .. } => *from,
    };
    crate::compiler::nav::AnchorRoot {
        at,
        within: plan.piece_bounds(area_id, at),
    }
}

/// The roots the boundary-safety proof (`DW0322`) floods the walk region
/// from, and the anchors it leaves out.
#[derive(Debug, Clone)]
pub struct BodyStarts {
    /// The roots: every anchor of [`anchor_starts`] but the excluded ones.
    pub roots: Vec<crate::compiler::nav::AnchorRoot>,
    /// Anchors the plan resolves.
    pub anchors: usize,
    /// Excluded anchors, by name, in plan order: each a station of a scenery
    /// place (`reached: false`) that no body is put in.
    pub excluded: Vec<String>,
}

/// **Where a body can start a walk** — the roots of the boundary-safety proof.
///
/// Every resolved anchor ([`anchor_starts`]) except a station of a scenery
/// place (`reached: false`, spec-0098 §14). Scenery is built to be seen and
/// never entered: `DW0816` refuses a connection into it and `DW0837` proves
/// no walk from the entry reaches it in the built world, which is why such a
/// place has no place anchor (`siteplan::synthesized_anchor_kinds`). A
/// station it declares is a mark — where an assembly stands, what a shot
/// frames — not a floor a body stands on, so flooding from it judges ground
/// no player is ever on. The exclusion lapses for a scenery place the
/// campaign puts a body in by declaration — a critical-path step, a link's or
/// teleport's landing, a checkpoint seat inside its box — because then a
/// body does stand there and the proof owes it.
pub fn body_starts(plan: &Plan, world: &crate::compiler::nav::World) -> BodyStarts {
    let anchors = plan.anchors.len();
    type Space = ([i64; 3], [i64; 3]);
    let scenery: Vec<(&delvewright_dsl::layout::Node, Space)> =
        match (plan.campaign.layout_graph.as_ref(), plan.blockout.as_ref()) {
            (Some(g), Some(b)) => g
                .content
                .nodes
                .iter()
                .filter(|n| !n.reached)
                .filter_map(|n| {
                    b.boxes
                        .iter()
                        .find(|x| x.node == n.id)
                        .map(|x| (n, x.space()))
                })
                .collect(),
            _ => Vec::new(),
        };
    if scenery.is_empty() {
        return BodyStarts {
            roots: anchor_starts(plan),
            anchors,
            excluded: Vec::new(),
        };
    }
    // Every cell the campaign puts a player on by declaration.
    let mut put: Vec<[i32; 3]> = crate::compiler::bound::places(plan)
        .into_iter()
        .map(|(_, c)| c)
        .collect();
    put.extend(
        plan.checkpoints
            .iter()
            .filter_map(|cp| world.rest_seat_of(cp)),
    );
    // The box's play space, a course deeper and higher: a body put on its
    // floor or its crown is in it.
    let inside = |c: [i32; 3], (lo, hi): Space| {
        let c = [i64::from(c[0]), i64::from(c[1]), i64::from(c[2])];
        c[0] >= lo[0]
            && c[0] <= hi[0]
            && c[2] >= lo[2]
            && c[2] <= hi[2]
            && c[1] >= lo[1] - 1
            && c[1] <= hi[1] + 1
    };
    let unvisited: BTreeSet<&str> = scenery
        .iter()
        .filter(|(_, space)| !put.iter().any(|c| inside(*c, *space)))
        .flat_map(|(n, _)| n.stations.iter().map(|st| st.anchor.as_str()))
        .collect();
    let mut roots = Vec::with_capacity(anchors);
    let mut excluded = Vec::new();
    for ((area_id, name), resolved) in plan.anchors.iter() {
        if unvisited.contains(name.as_str()) {
            excluded.push(name.clone());
        } else {
            roots.push(anchor_root(plan, area_id, resolved));
        }
    }
    BodyStarts {
        roots,
        anchors,
        excluded,
    }
}

/// Write one cell: the assembled model and the batch write-log both keep the
/// **full blockstate-carrying** form — the model because waterlogging, slab
/// halves and snow layers change the fluid and step models, the
/// write-log because it is the runtime `setblock`/`fill` line. An air write
/// removes the cell (absent = air); any write replaces the whole block, state
/// included, so the cell's open-gate marking is re-derived from what was just
/// written rather than carried over.
///
/// **`open=true` is honoured** (island round 21). `Assembled::open_gates` is the
/// side set [`crate::compiler::assembled::occupancy_of`] reads to tell a *closed* fence
/// gate (a barrier the player opens with a right-click, and nobody else passes)
/// from an *open* one (a bare threshold). It was populated only by the prefab
/// read, and every edit write unconditionally CLEARED it — so a stage-7 edit
/// could write `minecraft:oak_fence_gate[open=true]`, ship that exact block in
/// the world, and still have every proof downstream model it as shut. That is
/// the model contradicting the bytes it emitted, and it made the one available
/// fix for `DW0452` impossible to author.
fn write_cell(
    assembled: &mut Assembled,
    batch_writes: &mut BTreeMap<[i32; 3], String>,
    cell: [i32; 3],
    block: &str,
) {
    let now =
        (!assembled::is_air(block)).then(|| crate::compiler::blockstate::BlockState::new(block));
    let prior = match now {
        None => std::sync::Arc::make_mut(&mut assembled.blocks).remove(&cell),
        Some(b) => std::sync::Arc::make_mut(&mut assembled.blocks).insert(cell, b),
    };
    // A block the batch itself laid earlier is not a world the server holds:
    // the batch ships the last block of each cell (`coalesce_commands`).
    if !batch_writes.contains_key(&cell) {
        assembled.replaced(cell, prior, now, assembled::LAID_BEFORE_AN_EDIT);
    }
    if delvewright_dsl::blockshape::opens_by_hand(block)
        && assembled::state_value(block, "open") == Some("true")
    {
        assembled.open_gates.insert(cell);
    } else {
        assembled.open_gates.remove(&cell);
    }
    // A cell marked already is not marked again: the mark is shared by every
    // copy of the world until one writes it.
    if !assembled.reached.holds_mark(cell) {
        assembled.reached.mark(cell);
    }
    batch_writes.insert(cell, block.to_string());
}

/// Look up a verb's target region, rejecting an empty one: an edit that touches
/// zero cells is a silent no-op — always a defect (the region drifted off the
/// content it targeted), never something to ship quietly.
fn used_region<'r>(
    bid: &str,
    regions: &'r BTreeMap<String, BTreeSet<[i32; 3]>>,
    name: &str,
) -> Result<&'r BTreeSet<[i32; 3]>, Failure> {
    let cells = regions.get(name).ok_or_else(|| Failure {
        code: DW_EDIT_UNRESOLVED,
        message: format!(
            "world-edits batch `{bid}` uses region `{name}` before any `select` defines it \
             (validation should have caught this)"
        ),
    })?;
    if cells.is_empty() {
        return Err(Failure {
            code: DW_EDIT_UNRESOLVED,
            message: format!(
                "world-edits batch `{bid}`: region `{name}` resolves to zero cells, so this \
                 edit would be a silent no-op — its palette-match/composition no longer \
                 matches the world it targeted. Re-check the region against a fresh \
                 `delvec frames --campaign` and fix the select; do NOT leave a dead edit in the script"
            ),
        });
    }
    Ok(cells)
}

/// Resolve a `select` shape to world cells against the solved layout and the
/// current (mid-replay) world state. Errors are `DW0323` messages.
fn resolve_shape(
    plan: &Plan,
    area: &crate::compiler::plan::AreaPlacement,
    bid: &str,
    regions: &BTreeMap<String, BTreeSet<[i32; 3]>>,
    assembled: &Assembled,
    shape: &RegionShape,
) -> Result<BTreeSet<[i32; 3]>, String> {
    let named = |name: &str| -> Result<&BTreeSet<[i32; 3]>, String> {
        regions.get(name).ok_or_else(|| {
            format!(
                "world-edits batch `{bid}` composes region `{name}` before any `select` \
                 defines it (validation should have caught this)"
            )
        })
    };
    match shape {
        RegionShape::Box { frame, min, max } => {
            let (a, b) = match frame {
                EditFrame::PieceLocal { piece, prefab } => {
                    let idx = *piece as usize;
                    let placed = area.pieces.get(idx).ok_or_else(|| {
                        format!(
                            "world-edits batch `{bid}`: piece index {idx} is out of range — \
                             area `{}` placed {} piece(s) (0..={}). The layout this frame was \
                             authored against has drifted; re-inspect it with `delvec \
                             frames --campaign` and update the frame, do NOT guess an index",
                            area.area_id,
                            area.pieces.len(),
                            area.pieces.len().saturating_sub(1),
                        )
                    })?;
                    if placed.prefab_id != prefab.as_str() {
                        return Err(format!(
                            "world-edits batch `{bid}`: piece {idx} of area `{}` is \
                             `{}`, not the frame's declared `{prefab}` — the solved layout \
                             has drifted since this edit was authored. Re-inspect the layout \
                             (`delvec frames --campaign`) and re-target the frame; do NOT just delete \
                             the prefab guard",
                            area.area_id, placed.prefab_id,
                        ));
                    }
                    let t1 = placed.rotation.transform(*min);
                    let t2 = placed.rotation.transform(*max);
                    (
                        [
                            placed.pos[0] + t1[0],
                            placed.pos[1] + t1[1],
                            placed.pos[2] + t1[2],
                        ],
                        [
                            placed.pos[0] + t2[0],
                            placed.pos[1] + t2[1],
                            placed.pos[2] + t2[2],
                        ],
                    )
                }
                EditFrame::AnchorRelative { anchor } => {
                    let key = (area.area_id.clone(), anchor.as_str().to_string());
                    let pos = match plan.anchors.get(&key) {
                        Some(ResolvedAnchor::Point { pos, .. }) => *pos,
                        Some(ResolvedAnchor::Gate { from, .. }) => *from,
                        None => {
                            return Err(format!(
                                "world-edits batch `{bid}`: area `{}` resolves no anchor \
                                 `{anchor}` — {}",
                                area.area_id,
                                delvewright_dsl::Placement::of(plan.campaign).anchor_remedy(
                                    "use an anchor the area's placed prefab metadata declares \
                                     (see the `delvec frames --campaign` manifest's target list)"
                                ),
                            ));
                        }
                    };
                    (
                        [pos[0] + min[0], pos[1] + min[1], pos[2] + min[2]],
                        [pos[0] + max[0], pos[1] + max[1], pos[2] + max[2]],
                    )
                }
            };
            Ok(assembled::region_cells(a, b).collect())
        }
        RegionShape::SurfaceBand { over, from, to } => {
            let base = named(over.as_str())?;
            let mut out = BTreeSet::new();
            for ((x, z), ys) in columns(base) {
                let Some(surf) = ys
                    .iter()
                    .copied()
                    .filter(|&y| assembled.blocks.contains_key(&[x, y, z]))
                    .max()
                else {
                    continue; // an all-air column has no surface
                };
                for y in (surf + from)..=(surf + to) {
                    out.insert([x, y, z]);
                }
            }
            Ok(out)
        }
        RegionShape::PaletteMatch { within, blocks } => {
            let base = named(within.as_str())?;
            let matches: BTreeSet<&str> = blocks.iter().map(|m| strip_ns(base_id(m))).collect();
            Ok(base
                .iter()
                .filter(|cell| {
                    assembled
                        .blocks
                        .get(cell)
                        .is_some_and(|name| matches.contains(strip_ns(base_id(name))))
                })
                .copied()
                .collect())
        }
        RegionShape::Union { of } => {
            let mut out = BTreeSet::new();
            for r in of {
                out.extend(named(r.as_str())?.iter().copied());
            }
            Ok(out)
        }
        RegionShape::Intersect { of } => {
            let mut iter = of.iter();
            let first = iter.next().ok_or_else(|| {
                format!("world-edits batch `{bid}`: empty intersection (validated earlier)")
            })?;
            let mut out = named(first.as_str())?.clone();
            for r in iter {
                let next = named(r.as_str())?;
                out.retain(|c| next.contains(c));
            }
            Ok(out)
        }
        RegionShape::Subtract { base, remove } => {
            let mut out = named(base.as_str())?.clone();
            for r in remove {
                let gone = named(r.as_str())?;
                out.retain(|c| !gone.contains(c));
            }
            Ok(out)
        }
    }
}

/// Apply a `morph` op to the region's columns. The region defines the
/// **footprint** (its columns) and where the current surface is read (the
/// highest occupied cell within the region's y-range per column); `raise` and
/// `smooth` may write **above** the region's top — reshaping upward is the
/// verb's purpose (berm → natural slope) — while removal only ever touches
/// occupied cells at or below the read surface. Every write is computed from
/// the pre-op surface in one deterministic scan (`BTreeMap` order), so column
/// order can never affect the result.
fn morph(
    assembled: &mut Assembled,
    batch_writes: &mut BTreeMap<[i32; 3], String>,
    cells: &BTreeSet<[i32; 3]>,
    op: &MorphOp,
    seed: u64,
    bid: &str,
) -> Result<(), Failure> {
    if let MorphOp::Raise { recipe, .. } | MorphOp::Smooth { recipe, .. } = op {
        check_recipe(bid, "morph", recipe)?;
    }
    let cols = columns(cells);
    // Each column's surface: the highest occupied cell within the region column,
    // or None for an all-air column (which never participates).
    let surface = |assembled: &Assembled, x: i32, z: i32, ys: &[i32]| -> Option<i32> {
        ys.iter()
            .copied()
            .filter(|&y| assembled.blocks.contains_key(&[x, y, z]))
            .max()
    };
    // Set one column's surface to `target`, adding recipe cells above the old
    // surface or carving occupied cells down to it.
    fn set_surface(
        assembled: &mut Assembled,
        batch_writes: &mut BTreeMap<[i32; 3], String>,
        x: i32,
        z: i32,
        surf: i32,
        target: i32,
        recipe: Option<(&PaletteRecipe, u64)>,
    ) {
        if target > surf {
            // Only a RAISING morph reaches this arm, and every raising morph
            // (`raise`/`smooth`) carries a recipe the caller already proved
            // non-empty — but never panic on content: a missing recipe skips
            // the raise rather than aborting the process.
            let Some((recipe, seed)) = recipe else { return };
            for y in (surf + 1)..=target {
                let cell = [x, y, z];
                let Some(block) = pick(recipe, noise_at(seed, cell, recipe)) else {
                    return;
                };
                write_cell(assembled, batch_writes, cell, block);
            }
        } else {
            for y in (target + 1)..=surf {
                if assembled.blocks.contains_key(&[x, y, z]) {
                    write_cell(assembled, batch_writes, [x, y, z], "minecraft:air");
                }
            }
        }
    }
    match op {
        MorphOp::Raise { by, recipe } => {
            for ((x, z), ys) in &cols {
                let Some(surf) = surface(assembled, *x, *z, ys) else {
                    continue;
                };
                let target = surf + *by as i32;
                set_surface(
                    assembled,
                    batch_writes,
                    *x,
                    *z,
                    surf,
                    target,
                    Some((recipe, seed)),
                );
            }
        }
        MorphOp::Lower { by } => {
            for ((x, z), ys) in &cols {
                // Remove the top `by` OCCUPIED cells of the region column (a gap
                // under the surface does not shield the cells below it).
                let mut occupied: Vec<i32> = ys
                    .iter()
                    .copied()
                    .filter(|&y| assembled.blocks.contains_key(&[*x, y, *z]))
                    .collect();
                occupied.sort_unstable();
                for &y in occupied.iter().rev().take(*by as usize) {
                    write_cell(assembled, batch_writes, [*x, y, *z], "minecraft:air");
                }
            }
        }
        MorphOp::Smooth { passes, recipe } => {
            // Height field over the region's columns, double buffered; columns
            // outside the region do not participate. Each pass relaxes a column
            // toward the round-half-up mean of itself + its cardinal neighbours,
            // clamped to ±1 per pass (a smooth is a relaxation, never a jump).
            let mut heights: BTreeMap<(i32, i32), i32> = cols
                .iter()
                .filter_map(|((x, z), ys)| surface(assembled, *x, *z, ys).map(|s| ((*x, *z), s)))
                .collect();
            let start = heights.clone();
            for _ in 0..*passes {
                let prev = heights.clone();
                for ((x, z), h) in heights.iter_mut() {
                    let mut sum = *h as i64;
                    let mut n = 1i64;
                    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        if let Some(nh) = prev.get(&(x + dx, z + dz)) {
                            sum += *nh as i64;
                            n += 1;
                        }
                    }
                    let mean = ((2 * sum + n) / (2 * n)) as i32;
                    *h += (mean - *h).clamp(-1, 1);
                }
            }
            for ((x, z), target) in heights {
                let surf = start[&(x, z)];
                if target != surf {
                    set_surface(
                        assembled,
                        batch_writes,
                        x,
                        z,
                        surf,
                        target,
                        Some((recipe, seed)),
                    );
                }
            }
        }
    }
    Ok(())
}

/// The union `(x, z)` footprint of the keep-clear (`avoid`) regions.
fn avoid_footprint(
    bid: &str,
    regions: &BTreeMap<String, BTreeSet<[i32; 3]>>,
    avoid: &[delvewright_dsl::RegionId],
) -> Result<BTreeSet<(i32, i32)>, Failure> {
    let mut fp = BTreeSet::new();
    for r in avoid {
        let cells = regions.get(r.as_str()).ok_or_else(|| Failure {
            code: DW_EDIT_UNRESOLVED,
            message: format!(
                "world-edits batch `{bid}` avoids region `{r}` before any `select` defines it \
                 (validation should have caught this)"
            ),
        })?;
        fp.extend(cells.iter().map(|c| (c[0], c[2])));
    }
    Ok(fp)
}

/// Whether a region cell is a **standable dressing candidate**: air with an
/// occupied cell directly below (the generators' `is_solid(below) && is_air`
/// planting rule).
fn is_dressing_candidate(assembled: &Assembled, c: [i32; 3]) -> bool {
    !assembled.blocks.contains_key(&c) && assembled.blocks.contains_key(&[c[0], c[1] - 1, c[2]])
}

/// The `scatter` verb (spec-0017): seeded dressing over a region's
/// standable cells, honoring keep-clear envelopes. Ported from the greenfield
/// meadow's flower/dressing pass (the island terrain generator): raw
/// white-noise gates (dressing wants speckle, not the fill verbs' clustered
/// patches), weighted item pick per cell, optional both-axes spacing rule and
/// count cap taken in descending noise order — the generators' spread idiom.
#[allow(clippy::too_many_arguments)]
fn scatter(
    assembled: &mut Assembled,
    batch_writes: &mut BTreeMap<[i32; 3], String>,
    cells: &BTreeSet<[i32; 3]>,
    avoid_fp: &BTreeSet<(i32, i32)>,
    items: &[delvewright_dsl::PaletteBlock],
    density: f64,
    spacing: Option<u32>,
    limit: Option<u32>,
    seed: u64,
    bid: &str,
) -> Result<Delivery, Failure> {
    // Defense in depth (map-editor audit): `dsl::validate` rejects an empty
    // `items` list, but `emit::build` is callable without it — a library caller
    // gets a structured error, never an index panic.
    let Some(last) = items.last() else {
        return Err(Failure {
            code: DW_EDIT_UNRESOLVED,
            message: format!(
                "world-edits batch `{bid}`: a `scatter` verb declares an empty `items` list, so \
                 it can place nothing (validation should have caught this — this build path \
                 skipped `dsl::validate`). Give the scatter at least one weighted item, or \
                 drop the edit"
            ),
        });
    };
    // Candidates: standable region cells off the keep-clear footprint, gated
    // by the density noise, carrying their placement-order noise.
    let mut cand: Vec<(f64, [i32; 3])> = Vec::new();
    let mut usable = 0usize;
    for &c in cells {
        if avoid_fp.contains(&(c[0], c[2])) || !is_dressing_candidate(assembled, c) {
            continue;
        }
        usable += 1;
        if hash01(seed, c[0], c[1], c[2], 151) < density {
            cand.push((hash01(seed, c[0], c[1], c[2], 157), c));
        }
    }
    // Descending noise with fully deterministic tie-breaking (the generators'
    // sort), so `spacing`/`limit` keep the strongest candidates.
    cand.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let total: f64 = items.iter().map(|b| b.weight).sum();
    let cap = limit.map_or(usize::MAX, |l| l as usize);
    let sp = spacing.unwrap_or(0) as i32;
    let mut placed: Vec<(i32, i32)> = Vec::new();
    for (_, c) in cand {
        if placed.len() >= cap {
            break;
        }
        if sp > 0
            && placed
                .iter()
                .any(|&(px, pz)| (px - c[0]).abs() < sp && (pz - c[2]).abs() < sp)
        {
            continue; // reject only when close on BOTH axes (spread rule)
        }
        // Weighted item pick from an independent white-noise sample.
        let mut t = hash01(seed, c[0], c[1], c[2], 155).min(0.999_999) * total;
        let mut chosen = &last.block;
        for b in items {
            if t < b.weight {
                chosen = &b.block;
                break;
            }
            t -= b.weight;
        }
        write_cell(assembled, batch_writes, c, chosen);
        placed.push((c[0], c[2]));
    }
    Ok(Delivery {
        declared: None,
        delivered: placed.len(),
        domain: cells.len(),
        usable,
    })
}

// ---------------------------------------------------------------------------
// The lean-or-grow canopy rules, ported from
// the island terrain generator — spec-0017's `plant` verb. The corridor
// rule is STRUCTURAL, never a cut: a canopy that would reach a keep-clear
// column first leans one block away; failing that the tree grows tall enough
// to arch its whole canopy over the corridor. No leaf is ever sliced.
// ---------------------------------------------------------------------------

/// Horizontal radius of the widest canopy layer and the squared radius that
/// rounds the leaf ball off (`dx² + dz² <= CANOPY_R2`). Generator constants.
const CANOPY_RAD: i32 = 2;
const CANOPY_R2: i32 = 5;
/// Full-headroom clearance a grown canopy leaves over a keep-clear column
/// (the generator's `G_CANOPY_CLEARANCE`).
const CANOPY_CLEARANCE: i32 = 3;

/// Whether a canopy blob centred at `(cx, cz)` would cover any keep-clear cell.
fn canopy_over_corridor(cx: i32, cz: i32, on_walk: &impl Fn(i32, i32) -> bool) -> bool {
    (-CANOPY_RAD..=CANOPY_RAD).any(|dx| {
        (-CANOPY_RAD..=CANOPY_RAD)
            .any(|dz| dx * dx + dz * dz <= CANOPY_R2 && on_walk(cx + dx, cz + dz))
    })
}

/// The one-block step that leans a canopy directly away from the nearest
/// keep-clear cell within `reach` of a trunk at `(x, z)`; `(0, 0)` when none
/// is in reach. Deterministic: nearest by squared distance, ties broken by
/// the fixed scan order.
fn corridor_lean(x: i32, z: i32, reach: i32, on_walk: &impl Fn(i32, i32) -> bool) -> (i32, i32) {
    let mut best: Option<(i32, i32, i32)> = None;
    for dx in -reach..=reach {
        for dz in -reach..=reach {
            if (dx, dz) == (0, 0) || !on_walk(x + dx, z + dz) {
                continue;
            }
            let d2 = dx * dx + dz * dz;
            if best.is_none_or(|(b, _, _)| d2 < b) {
                best = Some((d2, dx, dz));
            }
        }
    }
    best.map_or((0, 0), |(_, dx, dz)| (-dx.signum(), -dz.signum()))
}

/// Place one hand-shaped oak with its trunk feet at `(x, ty, z)` (`ty` = the
/// standable cell the trunk grows from). Verbatim port of the generator's
/// `place_oak` with the meadow's fixed walk plane generalized to the trunk's
/// own floor level; leaves only ever write into air, exactly as the generator
/// only wrote into in-bounds air.
fn place_oak(
    assembled: &mut Assembled,
    batch_writes: &mut BTreeMap<[i32; 3], String>,
    x: i32,
    ty: i32,
    z: i32,
    seed: u64,
    on_walk: &impl Fn(i32, i32) -> bool,
) {
    // 1. Lean away from the corridor; keep the small-oak height when that clears it.
    let (lean_x, lean_z) = corridor_lean(x, z, CANOPY_RAD + 1, on_walk);
    // 2. Otherwise centre the blob back on the trunk and lift it clear of the corridor.
    let (cx, cz, base) = if canopy_over_corridor(x + lean_x, z + lean_z, on_walk) {
        (x, z, ty + CANOPY_CLEARANCE)
    } else {
        let natural = ty + 1 + (value_noise(seed, x, 0, z, 0.6, 43) > 0.5) as i32;
        (x + lean_x, z + lean_z, natural)
    };
    let h = base + 1; // trunk top sits inside the blob's mid layer
    for y in ty..=h {
        write_cell(
            assembled,
            batch_writes,
            [x, y, z],
            "minecraft:oak_log[axis=y]",
        );
    }
    // Compact leaf ball: a rounded 5-wide band at the trunk top, narrowing upward.
    let leaf =
        |assembled: &mut Assembled, batch_writes: &mut BTreeMap<[i32; 3], String>, c: [i32; 3]| {
            if !assembled.blocks.contains_key(&c) {
                write_cell(
                    assembled,
                    batch_writes,
                    c,
                    "minecraft:oak_leaves[persistent=true]",
                );
            }
        };
    for dy in base..=(base + 2) {
        let rad = if dy == base + 2 { 1 } else { CANOPY_RAD };
        for dx in -rad..=rad {
            for dz in -rad..=rad {
                let r2 = dx * dx + dz * dz + (dy - h) * (dy - h);
                if r2 <= CANOPY_R2 {
                    leaf(assembled, batch_writes, [cx + dx, dy, cz + dz]);
                }
            }
        }
    }
    // A single crown leaf caps the ball.
    leaf(assembled, batch_writes, [cx, base + 3, cz]);
}

/// The `plant` verb (spec-0017): choose up to `count` trunk cells from
/// the region's highest-noise standable candidates (the generators' oak
/// selection: noise-descending with a both-axes spacing rule, salt 41), then
/// place each tree via the lean-or-grow canopy rules.
#[allow(clippy::too_many_arguments)]
fn plant(
    assembled: &mut Assembled,
    batch_writes: &mut BTreeMap<[i32; 3], String>,
    cells: &BTreeSet<[i32; 3]>,
    avoid_fp: &BTreeSet<(i32, i32)>,
    tree: delvewright_dsl::TreeKind,
    count: u32,
    spacing: u32,
    seed: u64,
) -> Delivery {
    let delvewright_dsl::TreeKind::Oak = tree;
    let on_walk = |x: i32, z: i32| avoid_fp.contains(&(x, z));
    let mut cand: Vec<(f64, [i32; 3])> = Vec::new();
    for &c in cells {
        if on_walk(c[0], c[2]) || !is_dressing_candidate(assembled, c) {
            continue;
        }
        cand.push((value_noise(seed, c[0], 5, c[2], 0.5, 41), c));
    }
    let usable = cand.len();
    cand.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let sp = spacing as i32;
    let mut planted: Vec<(i32, i32)> = Vec::new();
    for (_, c) in cand {
        if planted.len() >= count as usize {
            break;
        }
        if planted
            .iter()
            .any(|&(px, pz)| (px - c[0]).abs() < sp && (pz - c[2]).abs() < sp)
        {
            continue;
        }
        place_oak(assembled, batch_writes, c[0], c[1], c[2], seed, &on_walk);
        planted.push((c[0], c[2]));
    }
    Delivery {
        declared: Some(count),
        delivered: planted.len(),
        domain: cells.len(),
        usable,
    }
}

/// The `fragment` verb (spec-0017): stamp a library prefab's non-air
/// cells at a frame-resolved position, optionally quarter-turned. The fragment
/// is a first-class library prefab — provenance/license live in its metadata
/// exactly like every placed prefab (ADR-0013), so nothing outside the
/// admitted library can be stamped. Semantically a `/place template` whose
/// bytes the compiler already models: non-air cells overwrite, authored air
/// does not erase (`structure_cells` yields non-air only).
#[allow(clippy::too_many_arguments)]
fn fragment(
    assembled: &mut Assembled,
    batch_writes: &mut BTreeMap<[i32; 3], String>,
    plan: &Plan,
    area: &crate::compiler::plan::AreaPlacement,
    bid: &str,
    prefabs: &crate::compiler::registry::PrefabRegistry,
    structures: &BTreeMap<String, Vec<u8>>,
    prefab: &delvewright_dsl::PrefabId,
    frame: &delvewright_dsl::EditFrame,
    at: [i32; 3],
    rotation: delvewright_dsl::FragmentRotation,
) -> Result<(), Failure> {
    let meta = prefabs.get(prefab.as_str()).ok_or_else(|| Failure {
        code: DW_EDIT_UNRESOLVED,
        message: format!(
            "world-edits batch `{bid}`: fragment prefab `{prefab}` is not in the prefab \
             library — only admitted library prefabs (with provenance/license metadata, \
             ADR-0013) can be stamped. Admit the fragment via `delvec prefab` first, or fix \
             the id"
        ),
    })?;
    let origin = resolve_frame_point(plan, area, bid, frame, at).map_err(|message| Failure {
        code: DW_EDIT_UNRESOLVED,
        message,
    })?;
    let rot = match rotation {
        delvewright_dsl::FragmentRotation::None => crate::compiler::solver::Rotation::None,
        delvewright_dsl::FragmentRotation::Clockwise90 => crate::compiler::solver::Rotation::Cw90,
        delvewright_dsl::FragmentRotation::Clockwise180 => crate::compiler::solver::Rotation::Cw180,
        delvewright_dsl::FragmentRotation::Counterclockwise90 => {
            crate::compiler::solver::Rotation::Ccw90
        }
    };
    // Blockstate-preserving read (map-editor audit, surfaced by DW0354): the
    // occupancy model stores bare ids, but a `fragment` stamp's writes ARE the
    // runtime `setblock` lines. Reading bare ids turned the hello-room prefab's
    // `lantern[hanging=true]` into a floor lantern stamped into mid-air, which
    // vanilla drops on the next chunk tick.
    //
    // Every template of the piece, at its piece-local offset: a stamped
    // fragment is the whole piece, and a piece past the vanilla cap ships as
    // several templates. Reading only the first would stamp part of a building
    // and report success — the failure a tile set has no other detector for.
    let mut cells: Vec<([i32; 3], String, Option<bool>)> = Vec::new();
    for template in meta.templates() {
        let bytes = structures.get(template.file).ok_or_else(|| Failure {
            code: DW_EDIT_UNRESOLVED,
            message: format!(
                "world-edits batch `{bid}`: fragment prefab `{prefab}`'s structure file \
                     `{}` was not loaded — the prefab library entry points at a missing `.nbt`",
                template.file
            ),
        })?;
        for (local, name, open) in assembled::structure_cells_stateful(bytes) {
            cells.push((
                [
                    local[0] + template.offset[0],
                    local[1] + template.offset[1],
                    local[2] + template.offset[2],
                ],
                name,
                open,
            ));
        }
    }
    if cells.is_empty() {
        return Err(Failure {
            code: DW_EDIT_UNRESOLVED,
            message: format!(
                "world-edits batch `{bid}`: fragment prefab `{prefab}` decodes to zero \
                 non-air cells — an empty stamp is a silent no-op; fix the `.nbt` or drop \
                 the edit"
            ),
        });
    }
    // `rotation` turns POSITIONS only — the compiler has no rotate-aware
    // blockstate rewriter, so a stamped `facing`/`axis`/`shape` would keep its
    // unrotated value and ship visibly deformed geometry (stairs facing into
    // walls, logs lying across the grain). That is the silently-deformed-map
    // class, so the compiler REFUSES rather than warns: a rotated stamp of a
    // prefab carrying any yaw-dependent property is a build error. Prefabs whose
    // states are provably yaw-INVARIANT (`hanging`, `half`, `waterlogged`,
    // `axis=y`, `facing=up|down`, …) rotate correctly and stay allowed — this is
    // a collision test, not a blanket ban on `rotation`.
    if rotation != delvewright_dsl::FragmentRotation::None
        && let Some((local, name, prop)) = first_yaw_dependent(&cells)
    {
        return Err(Failure {
            code: DW_EDIT_UNRESOLVED,
            message: format!(
                "world-edits batch `{bid}`: fragment prefab `{prefab}` is stamped with \
                 `rotation: {rotation:?}`, but it contains direction-bearing blockstates \
                 (`{name}` at prefab-local [{}, {}, {}] carries `{prop}`) and rotate-aware \
                 stamping is NOT implemented — the stamp turns cell POSITIONS only, so every \
                 `facing`/`axis`/`shape`/connection property would keep its unrotated value \
                 and the stamped geometry would ship visibly deformed. Stamp it unrotated, or \
                 admit a pre-rotated prefab variant to the library; do NOT stamp it rotated \
                 and hand-fix the facings downstream with extra edits",
                local[0], local[1], local[2],
            ),
        });
    }
    for (local, name, _open) in cells {
        let t = rot.transform(local);
        let cell = [origin[0] + t[0], origin[1] + t[1], origin[2] + t[2]];
        write_cell(assembled, batch_writes, cell, &name);
    }
    Ok(())
}

/// Blockstate properties whose value encodes a **horizontal** direction, and is
/// therefore wrong after a quarter-turn unless it is rewritten with the stamp:
///
/// * `facing` — stairs, doors, furnaces, wall torches, chests, … (values `up`
///   and `down` are yaw-invariant and excluded below)
/// * `axis` — logs/pillars/chains, where `x` and `z` swap (`y` is invariant)
/// * `shape` — stair corners (`inner_left`/`outer_right`/…) and rail bends
/// * `rotation` — the 16-step yaw of signs, banners and skulls
/// * `orientation` — jigsaw markers and crafters (`north_up`, …)
/// * `hinge` — a door's `left`/`right`, meaningful only against its `facing`
/// * `north`/`south`/`east`/`west` — the connection flags of fences, walls,
///   panes, redstone and mushroom blocks
///
/// Everything else a prefab can carry (`hanging`, `half`, `waterlogged`, `open`,
/// `lit`, `type`, `level`, `persistent`, `thickness`, `vertical_direction`, …)
/// is yaw-invariant, so a prefab built only from those rotates correctly.
const YAW_DEPENDENT_PROPS: &[&str] = &[
    "facing",
    "axis",
    "shape",
    "rotation",
    "orientation",
    "hinge",
    "north",
    "south",
    "east",
    "west",
];

/// The first `(local pos, block, "key=value")` in a decoded stamp whose state
/// depends on yaw, scanning in the decoder's deterministic cell order. `None`
/// when every state in the stamp is rotation-invariant.
fn first_yaw_dependent(
    cells: &[([i32; 3], String, Option<bool>)],
) -> Option<([i32; 3], &str, String)> {
    for (local, name, _) in cells {
        let Some(open) = name.find('[') else { continue };
        for pair in name[open + 1..name.len().saturating_sub(1)].split(',') {
            let Some((k, v)) = pair.split_once('=') else {
                continue;
            };
            // `axis=y` and `facing=up|down` name the vertical axis, which a
            // quarter-turn about y leaves untouched — never reject those.
            let invariant =
                (k == "axis" && v == "y") || (k == "facing" && (v == "up" || v == "down"));
            if YAW_DEPENDENT_PROPS.contains(&k) && !invariant {
                return Some((*local, base_id(name), pair.to_string()));
            }
        }
    }
    None
}

/// The `relight` verb (spec-0017): run the spec-0010 fixture-placement
/// pass over ONE region and bake the resulting fixtures into the edit script's
/// writes — authorial control of where fixtures land. Uses the exact
/// whole-area machinery (`light::relight_area`) constrained to the region's
/// AABB, with the area's declared `lighting` as the default spec and the
/// verb's `fixture`/`min_light` as overrides. A region the pass cannot light
/// is the same `DW0211` the area pass raises, batch-attributed.
#[allow(clippy::too_many_arguments)]
fn relight_region(
    assembled: &mut Assembled,
    batch_writes: &mut BTreeMap<[i32; 3], String>,
    fixture_cells: &mut BTreeSet<[i32; 3]>,
    plan: &Plan,
    batch: &delvewright_dsl::EditBatch,
    bid: &str,
    cells: &BTreeSet<[i32; 3]>,
    fixture: Option<delvewright_dsl::Fixture>,
    min_light: Option<u8>,
) -> Result<(), Failure> {
    let c = plan.campaign;
    let declared = c
        .world
        .content
        .areas
        .iter()
        .find(|a| a.id.as_str() == batch.area.as_str())
        .and_then(|a| a.lighting);
    // Defense in depth (map-editor audit): `dsl::validate` requires a
    // `fixture`/`min_light` override when the area declares no `lighting`
    // (DW0162), but `emit::build` is callable without validation — a library
    // caller gets a structured error, never a panic.
    let missing = |field: &str| Failure {
        code: DW_EDIT_UNRESOLVED,
        message: format!(
            "world-edits batch `{bid}`: a `relight` verb resolves no `{field}` — area `{}` \
             declares no `lighting` and the verb overrides none (validation should have caught \
             this — this build path skipped `dsl::validate`). Declare the area's `lighting`, or \
             give the verb an explicit `fixture` + `min_light`",
            batch.area
        ),
    };
    let spec = delvewright_dsl::AreaLighting {
        fixture: fixture
            .or(declared.map(|l| l.fixture))
            .ok_or_else(|| missing("fixture"))?,
        min_light: min_light
            .or(declared.map(|l| l.min_light))
            .ok_or_else(|| missing("min_light"))?,
    };
    let sky = crate::compiler::light::darkest_effective_sky(c);
    // Geometry alone, for the same reason `light::relight_over` declines the
    // campaign's premises (`nav::Premises::geometry_only`): this world backs a
    // `relight` verb's own darkness survey, and applying the premises would
    // shrink the set of cells that survey covers instead of sharpening it. The
    // two passes are the same question asked over one area, so they are answered
    // over the same kind of world.
    let nav = crate::compiler::nav::World::from_occupancy(
        assembled::occupancy_over(&assembled.blocks, &assembled.open_gates),
        crate::compiler::nav::Premises::geometry_only(),
    );
    let required = crate::compiler::light::fixture_keep_out(plan, &nav);
    let (amin, amax) = match bounds_of(cells.iter()) {
        Some(b) => b,
        None => return Ok(()), // unreachable: used_region rejects empty regions
    };
    let starts = anchor_starts(plan);
    let reachable: BTreeSet<[i32; 3]> = nav
        .body_region_rooted(&starts)
        .into_iter()
        .filter(|cell| crate::compiler::light::in_bounds(*cell, amin, amax))
        .collect();
    if reachable.is_empty() {
        return Err(Failure {
            code: DW_EDIT_UNRESOLVED,
            message: format!(
                "world-edits batch `{bid}`: relight region contains no reachable walkable \
                 cell — there is nothing to light. Select a region covering floor the \
                 player can reach (check with `delvec blocking-chart`), or drop the edit"
            ),
        });
    }
    let mut model =
        crate::compiler::light::LightModel::from_shared(std::sync::Arc::clone(&assembled.blocks));
    let mut out = crate::compiler::light::Relight::default();
    crate::compiler::light::relight_area(
        &mut model,
        &nav,
        &reachable,
        &required,
        &area_label(bid, batch),
        delvewright_dsl::Placement::of(plan.campaign),
        spec,
        sky,
        amin,
        amax,
        &mut out,
    );
    if let Some(diag) = out.diagnostics.first() {
        return Err(Failure {
            code: diag.code,
            message: format!("world-edits batch `{bid}`: {}", diag.message),
        });
    }
    for p in &out.placements {
        write_cell(assembled, batch_writes, p.pos, &p.block);
        // A `relight` placement is a DECLARED lighting guarantee: DW0354 treats
        // losing its support as an error, not an advisory.
        fixture_cells.insert(p.pos);
    }
    Ok(())
}

/// The area label a `relight` verb's diagnostics carry (`<area> (batch ...)`).
fn area_label(bid: &str, batch: &delvewright_dsl::EditBatch) -> String {
    format!("{} (batch `{bid}`)", batch.area)
}

/// Resolve a frame + offset to a world position (shared by box selects and
/// fragment stamps).
fn resolve_frame_point(
    plan: &Plan,
    area: &crate::compiler::plan::AreaPlacement,
    bid: &str,
    frame: &EditFrame,
    p: [i32; 3],
) -> Result<[i32; 3], String> {
    match frame {
        EditFrame::PieceLocal { piece, prefab } => {
            let idx = *piece as usize;
            let placed = area.pieces.get(idx).ok_or_else(|| {
                format!(
                    "world-edits batch `{bid}`: piece index {idx} is out of range — area `{}` \
                     placed {} piece(s) (0..={}). The layout this frame was authored against \
                     has drifted; re-inspect it with `delvec frames --campaign` and update the frame, \
                     do NOT guess an index",
                    area.area_id,
                    area.pieces.len(),
                    area.pieces.len().saturating_sub(1),
                )
            })?;
            if placed.prefab_id != prefab.as_str() {
                return Err(format!(
                    "world-edits batch `{bid}`: piece {idx} of area `{}` is `{}`, not the \
                     frame's declared `{prefab}` — the solved layout has drifted since this \
                     edit was authored. Re-inspect the layout (`delvec frames --campaign`) and \
                     re-target the frame; do NOT just delete the prefab guard",
                    area.area_id, placed.prefab_id,
                ));
            }
            let t = placed.rotation.transform(p);
            Ok([
                placed.pos[0] + t[0],
                placed.pos[1] + t[1],
                placed.pos[2] + t[2],
            ])
        }
        EditFrame::AnchorRelative { anchor } => {
            let key = (area.area_id.clone(), anchor.as_str().to_string());
            let pos = match plan.anchors.get(&key) {
                Some(ResolvedAnchor::Point { pos, .. }) => *pos,
                Some(ResolvedAnchor::Gate { from, .. }) => *from,
                None => {
                    return Err(format!(
                        "world-edits batch `{bid}`: area `{}` resolves no anchor `{anchor}` — {}",
                        area.area_id,
                        delvewright_dsl::Placement::of(plan.campaign).anchor_remedy(
                            "use an anchor the area's placed prefab metadata declares (see the \
                             `delvec frames --campaign` manifest's target list)"
                        ),
                    ));
                }
            };
            Ok([pos[0] + p[0], pos[1] + p[1], pos[2] + p[2]])
        }
    }
}

/// Structure files referenced by `fragment` verbs but placed by no piece — the
/// extra `.nbt`s the CLI must load into the `structures` map before replay.
/// Unresolvable prefab ids are skipped here (the replay reports them as
/// `DW0323` with a remediation message).
pub fn fragment_structure_files(
    campaign: &delvewright_dsl::Campaign,
    prefabs: &crate::compiler::registry::PrefabRegistry,
) -> BTreeSet<String> {
    let mut files = BTreeSet::new();
    if let Some(env) = &campaign.world_edits {
        for batch in &env.content.batches {
            for edit in &batch.edits {
                if let WorldEdit::Fragment { prefab, .. } = edit
                    && let Some(meta) = prefabs.get(prefab.as_str())
                {
                    files.extend(meta.templates().iter().map(|t| t.file.to_string()));
                }
            }
        }
    }
    files
}

/// Group region cells into columns: `(x, z)` → ascending `y`s.
fn columns(cells: &BTreeSet<[i32; 3]>) -> BTreeMap<(i32, i32), Vec<i32>> {
    let mut cols: BTreeMap<(i32, i32), Vec<i32>> = BTreeMap::new();
    for c in cells {
        cols.entry((c[0], c[2])).or_default().push(c[1]);
    }
    for ys in cols.values_mut() {
        ys.sort_unstable();
    }
    cols
}

/// The union AABB of an iterator of cells.
fn bounds_of<'c>(cells: impl Iterator<Item = &'c [i32; 3]>) -> Option<([i32; 3], [i32; 3])> {
    let mut min = [i32::MAX; 3];
    let mut max = [i32::MIN; 3];
    let mut any = false;
    for c in cells {
        any = true;
        for a in 0..3 {
            min[a] = min[a].min(c[a]);
            max[a] = max[a].max(c[a]);
        }
    }
    any.then_some((min, max))
}

/// Lower a batch's writes to vanilla commands: consecutive same-block runs
/// along x at fixed `(y, z)` coalesce into one `fill`, everything else is a
/// `setblock`. `BTreeMap` iteration order keys on `[x, y, z]`, so re-sort into
/// `(y, z, x)` scan order first for maximal runs. Deterministic.
fn coalesce_commands(writes: &BTreeMap<[i32; 3], String>) -> Vec<String> {
    let mut ordered: Vec<(&[i32; 3], &String)> = writes.iter().collect();
    ordered.sort_by_key(|(c, _)| (c[1], c[2], c[0]));
    let mut out = Vec::new();
    let mut i = 0;
    while i < ordered.len() {
        let (start, block) = ordered[i];
        let mut end = start[0];
        let mut j = i + 1;
        while j < ordered.len() {
            let (next, nblock) = ordered[j];
            if next[1] == start[1] && next[2] == start[2] && next[0] == end + 1 && nblock == block {
                end = next[0];
                j += 1;
            } else {
                break;
            }
        }
        if end > start[0] {
            out.push(format!(
                "fill {} {} {} {} {} {} {block}",
                start[0], start[1], start[2], end, start[1], start[2]
            ));
        } else {
            out.push(format!(
                "setblock {} {} {} {block}",
                start[0], start[1], start[2]
            ));
        }
        i = j;
    }
    out
}

// ---------------------------------------------------------------------------
// The seeded palette primitive family (ported from the island/cave prefab
// generators — the cave and island terrain generators, kept in the content
// repository as `prefabs/generators/` provenance records —
// the repo's proven "palette recipe + value noise" idiom: a smooth noise field
// keys a cumulative-weight palette, so picks cluster into strata/patches
// instead of per-cell speckle).
// ---------------------------------------------------------------------------

/// The default noise frequency (blocks⁻¹) when a recipe declares no `scale`.
const DEFAULT_NOISE_SCALE: f64 = 0.35;

/// splitmix64 finalizer (the generators' `mix64`).
pub(crate) fn mix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// White noise in `[0, 1)` at an integer lattice point (the generators'
/// `hash01`, verbatim).
pub(crate) fn hash01(seed: u64, x: i32, y: i32, z: i32, salt: u64) -> f64 {
    let mut h = seed ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h = mix64(h ^ (x as i64 as u64).wrapping_mul(0x0000_0100_0000_01B3));
    h = mix64(h ^ (y as i64 as u64).wrapping_mul(0xFF51_AFD7_ED55_8CCD));
    h = mix64(h ^ (z as i64 as u64).wrapping_mul(0xC4CE_B9FE_1A85_EC53));
    (h >> 11) as f64 / (1u64 << 53) as f64
}

/// Smoothstep fade.
pub(crate) fn fade(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

/// Linear interpolation.
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Trilinearly-interpolated value noise in `[0, 1]` — smooth, so palette picks
/// cluster into patches (the generators' `value_noise`, verbatim).
pub(crate) fn value_noise(seed: u64, x: i32, y: i32, z: i32, freq: f64, salt: u64) -> f64 {
    let (fx, fy, fz) = (x as f64 * freq, y as f64 * freq, z as f64 * freq);
    let (x0, y0, z0) = (fx.floor(), fy.floor(), fz.floor());
    let (tx, ty, tz) = (fade(fx - x0), fade(fy - y0), fade(fz - z0));
    let (ix, iy, iz) = (x0 as i32, y0 as i32, z0 as i32);
    let c = |dx: i32, dy: i32, dz: i32| hash01(seed, ix + dx, iy + dy, iz + dz, salt);
    let x00 = lerp(c(0, 0, 0), c(1, 0, 0), tx);
    let x10 = lerp(c(0, 1, 0), c(1, 1, 0), tx);
    let x01 = lerp(c(0, 0, 1), c(1, 0, 1), tx);
    let x11 = lerp(c(0, 1, 1), c(1, 1, 1), tx);
    let y0i = lerp(x00, x10, ty);
    let y1i = lerp(x01, x11, ty);
    lerp(y0i, y1i, tz)
}

/// The recipe's noise sample at a cell.
fn noise_at(seed: u64, cell: [i32; 3], recipe: &PaletteRecipe) -> f64 {
    let freq = recipe.scale.unwrap_or(DEFAULT_NOISE_SCALE);
    value_noise(seed, cell[0], cell[1], cell[2], freq, 0)
}

/// Pick a palette entry by cumulative weight at noise sample `n` (the
/// generators' `pick`). `n` is clamped just below 1 so the last entry's band is
/// inclusive.
/// `None` for an empty palette (structurally rejected upstream by
/// [`check_recipe`]; returning an `Option` rather than indexing keeps a library
/// caller that skipped `dsl::validate` from panicking).
fn pick(recipe: &PaletteRecipe, n: f64) -> Option<&str> {
    let total: f64 = recipe.blocks.iter().map(|b| b.weight).sum();
    let mut t = n.min(0.999_999) * total;
    for b in &recipe.blocks {
        if t < b.weight {
            return Some(&b.block);
        }
        t -= b.weight;
    }
    recipe.blocks.last().map(|b| b.block.as_str())
}

/// The structured error an empty palette recipe raises. `dsl::validate` rejects
/// one (`DW0100`), but `emit::build` is callable without validation — defense in
/// depth against the map-editor audit's content-reachable panics.
fn empty_recipe(bid: &str, verb: &str) -> Failure {
    Failure {
        code: DW_EDIT_UNRESOLVED,
        message: format!(
            "world-edits batch `{bid}`: a `{verb}` verb declares an empty palette `recipe`, so \
             it can place nothing (validation should have caught this — this build path skipped \
             `dsl::validate`). Give the recipe at least one weighted block, or drop the edit"
        ),
    }
}

/// Reject an empty palette recipe before any cell is written.
fn check_recipe(bid: &str, verb: &str, recipe: &PaletteRecipe) -> Result<(), Failure> {
    if recipe.blocks.is_empty() {
        return Err(empty_recipe(bid, verb));
    }
    Ok(())
}

/// A block field's base id: everything before a `[state]` suffix.
fn base_id(block: &str) -> &str {
    match block.find('[') {
        Some(open) => &block[..open],
        None => block,
    }
}

/// Strip the `minecraft:` namespace for base-id comparison.
fn strip_ns(id: &str) -> &str {
    id.strip_prefix("minecraft:").unwrap_or(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use delvewright_dsl::PaletteBlock;

    fn recipe(entries: &[(&str, f64)]) -> PaletteRecipe {
        PaletteRecipe {
            blocks: entries
                .iter()
                .map(|(b, w)| PaletteBlock {
                    block: (*b).to_string(),
                    weight: *w,
                })
                .collect(),
            scale: None,
        }
    }

    #[test]
    fn value_noise_is_deterministic_and_bounded() {
        for cell in [[0, 0, 0], [17, -3, 250], [-40, 64, 9]] {
            let a = value_noise(42, cell[0], cell[1], cell[2], 0.35, 0);
            let b = value_noise(42, cell[0], cell[1], cell[2], 0.35, 0);
            assert_eq!(a.to_bits(), b.to_bits(), "same inputs → same bits");
            assert!((0.0..=1.0).contains(&a));
        }
        // A different seed decorrelates.
        assert_ne!(
            value_noise(42, 5, 5, 5, 0.35, 0).to_bits(),
            value_noise(43, 5, 5, 5, 0.35, 0).to_bits()
        );
    }

    #[test]
    fn pick_partitions_by_cumulative_weight() {
        let r = recipe(&[
            ("minecraft:stone", 3.0),
            ("minecraft:mossy_cobblestone", 1.0),
        ]);
        assert_eq!(pick(&r, 0.0), Some("minecraft:stone"));
        assert_eq!(pick(&r, 0.74), Some("minecraft:stone"));
        assert_eq!(pick(&r, 0.76), Some("minecraft:mossy_cobblestone"));
        assert_eq!(pick(&r, 1.0), Some("minecraft:mossy_cobblestone"));
    }

    #[test]
    fn base_id_and_ns_stripping() {
        assert_eq!(
            base_id("minecraft:oak_leaves[persistent=true]"),
            "minecraft:oak_leaves"
        );
        assert_eq!(base_id("minecraft:stone"), "minecraft:stone");
        assert_eq!(strip_ns("minecraft:stone"), "stone");
        assert_eq!(strip_ns("stone"), "stone");
    }

    #[test]
    fn coalesce_merges_x_runs_only() {
        let mut writes: BTreeMap<[i32; 3], String> = BTreeMap::new();
        for x in 0..4 {
            writes.insert([x, 64, 0], "minecraft:stone".to_string());
        }
        writes.insert([6, 64, 0], "minecraft:stone".to_string());
        writes.insert([0, 65, 0], "minecraft:air".to_string());
        let cmds = coalesce_commands(&writes);
        assert_eq!(
            cmds,
            vec![
                "fill 0 64 0 3 64 0 minecraft:stone".to_string(),
                "setblock 6 64 0 minecraft:stone".to_string(),
                "setblock 0 65 0 minecraft:air".to_string(),
            ]
        );
    }

    /// A synthetic assembled world: a flat `stone` slab over `[0,w) × [0,d)`
    /// at `y = 0` (feet plane `y = 1`), nothing else.
    fn slab(w: i32, d: i32) -> Assembled {
        let mut blocks = BTreeMap::new();
        for x in 0..w {
            for z in 0..d {
                blocks.insert([x, 0, z], "minecraft:stone".to_string());
            }
        }
        Assembled {
            blocks: std::sync::Arc::new(crate::compiler::blockstate::interned(blocks)),
            settled: Default::default(),
            open_gates: BTreeSet::new(),
            gate_seals: Vec::new(),
            reached: Default::default(),
            overwritten: Default::default(),
        }
    }

    /// **One rule, two kinds.** A torch the batches left hanging over nothing is
    /// the advisory `DW0354`; the same torch placed by the script's own `relight`
    /// verb is the refusal `DW1180`, which names the fixture's cell.
    #[test]
    fn an_unheld_torch_is_dw0354_and_an_unheld_relight_fixture_is_dw1180() {
        let torch = "minecraft:torch".to_string();
        let blocks: BTreeMap<[i32; 3], String> = [
            ([0, 0, 0], "minecraft:stone".to_string()),
            ([1, 1, 1], torch.clone()),
        ]
        .into();
        let world = Assembled {
            blocks: std::sync::Arc::new(crate::compiler::blockstate::interned(blocks)),
            settled: Default::default(),
            open_gates: BTreeSet::new(),
            gate_seals: Vec::new(),
            reached: Default::default(),
            overwritten: Default::default(),
        };
        let watch: BTreeMap<[i32; 3], String> = [([1, 1, 1], torch)].into();

        let mut warnings = Vec::new();
        check_support(&world, "batch/b", &watch, &BTreeSet::new(), &mut warnings)
            .expect("decoration is advised, never refused");
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].code, "DW0354");
        assert_eq!(warnings[0].severity(), delvewright_dsl::Severity::Warning);

        let fixture: BTreeSet<[i32; 3]> = [[1, 1, 1]].into();
        let mut none = Vec::new();
        let refused = check_support(&world, "batch/b", &watch, &fixture, &mut none)
            .expect_err("a relight fixture the world drops is refused");
        assert_eq!(refused.code, DW_EDIT_RELIGHT_SUPPORT);
        assert_eq!(DW_EDIT_RELIGHT_SUPPORT.id(), "DW1180");
        assert!(none.is_empty());
    }

    /// The air band over a slab (the standable dressing candidates).
    fn air_band(w: i32, d: i32) -> BTreeSet<[i32; 3]> {
        let mut cells = BTreeSet::new();
        for x in 0..w {
            for z in 0..d {
                cells.insert([x, 1, z]);
            }
        }
        cells
    }

    #[test]
    fn scatter_honors_avoid_and_is_deterministic() {
        let mut a = slab(8, 8);
        let mut writes = BTreeMap::new();
        let cells = air_band(8, 8);
        // Keep-clear: every column with x < 4.
        let avoid: BTreeSet<(i32, i32)> =
            (0..4).flat_map(|x| (0..8).map(move |z| (x, z))).collect();
        let items = vec![delvewright_dsl::PaletteBlock {
            block: "minecraft:poppy".to_string(),
            weight: 1.0,
        }];
        scatter(
            &mut a,
            &mut writes,
            &cells,
            &avoid,
            &items,
            1.0,
            None,
            None,
            42,
            "batch/test",
        )
        .unwrap();
        assert!(!writes.is_empty(), "density 1.0 dresses every free cell");
        assert!(
            writes.keys().all(|c| c[0] >= 4),
            "no dressing on keep-clear columns: {writes:?}"
        );
        // Deterministic: replaying over a fresh slab is identical.
        let mut b = slab(8, 8);
        let mut writes2 = BTreeMap::new();
        scatter(
            &mut b,
            &mut writes2,
            &cells,
            &avoid,
            &items,
            1.0,
            None,
            None,
            42,
            "batch/test",
        )
        .unwrap();
        assert_eq!(writes, writes2);
        // A different seed decorrelates the density gate at density < 1.
        let mut c1 = slab(8, 8);
        let mut w1 = BTreeMap::new();
        scatter(
            &mut c1,
            &mut w1,
            &cells,
            &avoid,
            &items,
            0.3,
            None,
            None,
            1,
            "batch/test",
        )
        .unwrap();
        let mut c2 = slab(8, 8);
        let mut w2 = BTreeMap::new();
        scatter(
            &mut c2,
            &mut w2,
            &cells,
            &avoid,
            &items,
            0.3,
            None,
            None,
            2,
            "batch/test",
        )
        .unwrap();
        assert_ne!(w1, w2, "seed decorrelates placement");
    }

    #[test]
    fn scatter_spacing_and_limit_bound_the_placements() {
        let mut a = slab(10, 10);
        let mut writes = BTreeMap::new();
        let cells = air_band(10, 10);
        let items = vec![delvewright_dsl::PaletteBlock {
            block: "minecraft:cobblestone".to_string(),
            weight: 1.0,
        }];
        scatter(
            &mut a,
            &mut writes,
            &cells,
            &BTreeSet::new(),
            &items,
            1.0,
            Some(4),
            Some(3),
            7,
            "batch/test",
        )
        .unwrap();
        assert!(writes.len() <= 3, "limit caps placements: {}", writes.len());
        let placed: Vec<[i32; 3]> = writes.keys().copied().collect();
        for (i, a1) in placed.iter().enumerate() {
            for b1 in &placed[i + 1..] {
                assert!(
                    (a1[0] - b1[0]).abs() >= 4 || (a1[2] - b1[2]).abs() >= 4,
                    "spacing rule: {a1:?} vs {b1:?}"
                );
            }
        }
    }

    #[test]
    fn corridor_lean_points_away_from_the_nearest_walk_cell() {
        let walk = |x: i32, z: i32| x == 2 && z == 0; // corridor east of the trunk
        assert_eq!(corridor_lean(0, 0, 3, &walk), (-1, 0), "leans west, away");
        let none = |_: i32, _: i32| false;
        assert_eq!(
            corridor_lean(0, 0, 3, &none),
            (0, 0),
            "no corridor, no lean"
        );
    }

    /// The structural rule: a canopy that cannot lean clear of a
    /// keep-clear column grows tall instead — nothing the tree writes sits in
    /// a keep-clear column below full clearance (trunk floor + 3), and no
    /// leaf is ever sliced to fake it.
    #[test]
    fn plant_grows_over_a_keep_clear_column_it_cannot_lean_off() {
        let mut a = slab(9, 9);
        let mut writes = BTreeMap::new();
        let cells = air_band(9, 9);
        // A keep-clear cross through the middle: leaning cannot clear it.
        let avoid: BTreeSet<(i32, i32)> = (0..9).flat_map(|i| [(i, 4), (4, i)]).collect();
        plant(
            &mut a,
            &mut writes,
            &cells,
            &avoid,
            delvewright_dsl::TreeKind::Oak,
            1,
            4,
            11,
        );
        assert!(
            writes.values().any(|b| b.starts_with("minecraft:oak_log")),
            "a tree was planted"
        );
        for c in writes.keys() {
            if avoid.contains(&(c[0], c[2])) {
                assert!(
                    c[1] > CANOPY_CLEARANCE,
                    "keep-clear column cell {c:?} below full clearance"
                );
            }
        }
    }

    #[test]
    fn plant_trunks_never_stand_on_keep_clear_columns() {
        let mut a = slab(9, 9);
        let mut writes = BTreeMap::new();
        let cells = air_band(9, 9);
        let avoid: BTreeSet<(i32, i32)> = (0..9).map(|z| (4, z)).collect();
        plant(
            &mut a,
            &mut writes,
            &cells,
            &avoid,
            delvewright_dsl::TreeKind::Oak,
            3,
            4,
            5,
        );
        for (c, b) in &writes {
            if b.starts_with("minecraft:oak_log") {
                assert!(!avoid.contains(&(c[0], c[2])), "trunk on keep-clear: {c:?}");
            }
        }
    }

    /// **`DW0864`, the error tier: a `plant` delivers the count it declares.**
    ///
    /// The owner's cherry-grove finding, in its smallest form — the declaration
    /// asks for more trees than the region can seat, the verb quietly seats what
    /// fits, and the acceptance proxy was a rendered shot of one bearing.
    ///
    /// Driven in BOTH directions in one test, because a verdict that only ever
    /// comes out one way is not a verdict: the same region and the same spacing,
    /// asked for a count the ground can carry and a count it cannot.
    #[test]
    fn dw0864_refuses_a_plant_that_cannot_seat_the_count_it_declares() {
        let cells = air_band(9, 9);
        let far_apart = 4;
        let mut delivered = Vec::new();
        for want in [1u32, 40] {
            let mut a = slab(9, 9);
            let mut writes = BTreeMap::new();
            let d = plant(
                &mut a,
                &mut writes,
                &cells,
                &BTreeSet::new(),
                delvewright_dsl::TreeKind::Oak,
                want,
                far_apart,
                5,
            );
            delivered.push((want, d));
        }
        let (_, met) = delivered[0];
        let (_, missed) = delivered[1];
        assert_eq!(met.shortfall(), Shortfall::None, "{met:?}");
        assert_eq!(missed.shortfall(), Shortfall::Refuse, "{missed:?}");
        // The denominator is the DECLARED domain, never the part that worked —
        // that distinction is the whole finding.
        assert_eq!(missed.domain, cells.len());
        assert!(missed.delivered < 40);
        // The tier a delivery earns, and the CODE it earns it under, through the
        // one authority both call sites use.
        assert!(
            placement_finding("batch/x", 0, "plant", met)
                .unwrap()
                .is_none()
        );
        let err = placement_finding("batch/x", 0, "plant", missed)
            .expect_err("a plant short of its declared count is refused");
        assert_eq!(err.code, DW_PLACEMENT_SHORTFALL);
        assert_eq!(DW_PLACEMENT_SHORTFALL.id(), "DW0864");
        assert!(
            err.message.contains(&missed.domain.to_string()),
            "{}",
            err.message
        );
        assert!(
            err.message.contains(&missed.delivered.to_string()),
            "{}",
            err.message
        );
    }

    /// **`DW0864` and `DW1191` on `scatter`.**
    ///
    /// A density states no target, so the two zeros are different facts and the
    /// code splits on which one it is. Acting on **no cell of the declared
    /// domain at all** is a silent no-op and is refused — this is the gallery's
    /// own live instance, a `surface-band` aimed at the solid course instead of
    /// the air above it, which resolved to 406 cells and dressed none of them
    /// for as long as it existed. A domain the verb *could* have dressed, whose
    /// noise sample simply came up empty, is stated rather than refused.
    #[test]
    fn dw0864_separates_a_scatter_that_cannot_act_from_one_that_sampled_empty() {
        let solid: BTreeSet<[i32; 3]> = (0..9)
            .flat_map(|x| (0..9).map(move |z| [x, 0, z]))
            .collect();
        let air = air_band(9, 9);
        let items = [PaletteBlock {
            block: "minecraft:cobblestone".to_string(),
            weight: 1.0,
        }];
        let run = |cells: &BTreeSet<[i32; 3]>, density: f64| -> Delivery {
            let mut a = slab(9, 9);
            let mut writes = BTreeMap::new();
            scatter(
                &mut a,
                &mut writes,
                cells,
                &BTreeSet::new(),
                &items,
                density,
                None,
                None,
                5,
                "batch/x",
            )
            .expect("a non-empty item list scatters")
        };
        let on_the_solid_course = run(&solid, 1.0);
        assert_eq!(on_the_solid_course.usable, 0);
        assert_eq!(on_the_solid_course.shortfall(), Shortfall::Refuse);
        let sampled_empty = run(&air, 0.0);
        assert!(sampled_empty.usable > 0);
        assert_eq!(sampled_empty.delivered, 0);
        assert_eq!(sampled_empty.shortfall(), Shortfall::Advise);
        let dressed = run(&air, 1.0);
        assert_eq!(dressed.shortfall(), Shortfall::None);
        assert_eq!(dressed.delivered, dressed.usable);

        // One kind a code: the refusing shape keeps `DW0864`, the advisory one
        // is `DW1191`, and the two share their message.
        assert_eq!(
            placement_finding("batch/x", 0, "scatter", on_the_solid_course)
                .expect_err("a verb that can act on nothing is refused")
                .code,
            DW_PLACEMENT_SHORTFALL
        );
        let advisory = placement_finding("batch/x", 0, "scatter", sampled_empty)
            .expect("an empty sample is not refused")
            .expect("an empty sample is stated");
        assert_eq!(advisory.code, DW_PLACEMENT_SPARSE);
        assert_eq!(DW_PLACEMENT_SPARSE.id(), "DW1191");
        assert_eq!(advisory.severity(), delvewright_dsl::Severity::Warning);
        assert!(
            placement_finding("batch/x", 0, "scatter", dressed)
                .unwrap()
                .is_none()
        );
    }

    /// The ledger states a binding count, and it is COMPUTED from the rows —
    /// a literal in that position is the vacuity a stated count exists to expose.
    #[test]
    fn the_placement_gate_states_a_binding_count_it_derived() {
        let rows: Vec<Placement> = ["scatter", "plant", "scatter"]
            .iter()
            .enumerate()
            .map(|(i, v)| Placement {
                batch: "batch/x".to_string(),
                edit: i,
                verb: if *v == "plant" { "plant" } else { "scatter" },
                declared: (*v == "plant").then_some(2),
                delivered: i,
                domain: 10 * (i + 1),
                usable: i,
                short: i == 0,
            })
            .collect();
        let j = placement_gate_json(&rows);
        let b = &j["binding"];
        assert_eq!(b["verbs"], rows.len());
        assert_eq!(b["scatter"], 2);
        assert_eq!(b["plant"], 1);
        assert_eq!(b["short"], 1);
        assert_eq!(
            b["domain_cells"],
            rows.iter().map(|r| r.domain).sum::<usize>()
        );
        assert_eq!(j["verbs"].as_array().map(Vec::len), Some(rows.len()));
    }

    /// An open stone strip at `y = 64`, `x = 0..=6`, one cell wide — the floor a
    /// world edit writes over.
    fn strip() -> Assembled {
        let blocks: BTreeMap<[i32; 3], String> = (0..=6)
            .map(|x| ([x, 64, 0], "minecraft:stone".to_string()))
            .collect();
        Assembled {
            blocks: std::sync::Arc::new(crate::compiler::blockstate::interned(blocks)),
            settled: Default::default(),
            open_gates: BTreeSet::new(),
            gate_seals: Vec::new(),
            reached: Default::default(),
            overwritten: Default::default(),
        }
    }

    /// The walk over `a` from the strip's west end, and the feet height of a body
    /// standing over its middle column.
    fn walk(a: &Assembled, at: [i32; 3]) -> (BTreeSet<[i32; 3]>, f64) {
        let w = crate::compiler::light::geometry_world(a);
        (w.body_region(&[[0, 65, 0]]), w.feet_y(at))
    }

    /// **What a world edit writes is classified by the collision table** — the
    /// block a `set-block`/`fill` lays reaches the walk through
    /// [`assembled::occupancy_over`], never a rule of its own. A block with no
    /// collision box, or one under the auto-step line, written over a floor
    /// leaves the walk exactly as it was: the body still stands in that cell, on
    /// the floor beneath, at the floor's height. A carpet's 1/16 is under the
    /// 8/16 line below which the model keeps no floor level of its own (it is
    /// within the 0.6-block auto-step), so its body stands at the stone's top.
    /// A climbable with nothing to hang on is removed by the game's first shape
    /// update, so it reads as air too.
    #[test]
    fn a_block_with_no_footing_written_over_a_floor_leaves_the_walk_as_it_was() {
        let at = [3, 65, 0];
        let (open, feet) = walk(&strip(), at);
        assert_eq!(open.len(), 7, "the bare strip walks end to end: {open:?}");
        assert_eq!(feet, 65.0);
        for block in [
            "minecraft:white_carpet",
            "minecraft:torch",
            "minecraft:wall_torch[facing=north]",
            "minecraft:poppy",
            "minecraft:short_grass",
            "minecraft:snow[layers=3]",
            "minecraft:stone_pressure_plate",
            "minecraft:ladder[facing=north]",
            "minecraft:vine[north=true]",
        ] {
            let mut a = strip();
            write_cell(&mut a, &mut BTreeMap::new(), at, block);
            assert_eq!(
                walk(&a, at),
                (open.clone(), feet),
                "`{block}` written over the floor must leave the walk and the feet \
                 height as they were"
            );
        }
    }

    /// **The block an edit replaces is a block the world held while it was
    /// built** (spec-0146 §4): writing a lever over the strip's stone keeps the
    /// stone, a conductor, in `overwritten`; the batch's own earlier write in
    /// a cell it writes again is not kept, since the batch ships only each
    /// cell's last block; and a replaced block no signal reads is not kept.
    #[test]
    fn an_edit_keeps_the_block_it_replaces_and_never_its_own_earlier_write() {
        let mut a = strip();
        let mut batch = BTreeMap::new();
        write_cell(&mut a, &mut batch, [3, 64, 0], "minecraft:glass");
        write_cell(
            &mut a,
            &mut batch,
            [3, 64, 0],
            "minecraft:lever[face=floor,facing=north,powered=false]",
        );
        write_cell(&mut a, &mut batch, [4, 65, 0], "minecraft:oak_planks");
        let kept: Vec<(String, [i32; 3])> = a
            .overwritten
            .iter()
            .map(|o| (o.block.as_str().to_string(), o.cell))
            .collect();
        assert_eq!(kept, vec![("minecraft:stone".to_string(), [3, 64, 0])]);
        // A second batch over the lever keeps the lever: it stood there.
        write_cell(&mut a, &mut BTreeMap::new(), [3, 64, 0], "minecraft:air");
        assert_eq!(a.overwritten.len(), 2);
        assert_eq!(
            a.overwritten.iter().nth(1).expect("two").block.as_str(),
            "minecraft:lever[face=floor,facing=north,powered=false]"
        );
        // A replaced block no signal reads: glass over glass, then air.
        let mut b = strip();
        write_cell(&mut b, &mut BTreeMap::new(), [0, 70, 0], "minecraft:glass");
        write_cell(&mut b, &mut BTreeMap::new(), [0, 70, 0], "minecraft:air");
        assert!(b.overwritten.is_empty(), "{:?}", b.overwritten);
    }

    /// A partial floor is modelled at its measured height: a five-layer snow
    /// drift written over the floor is a floor at 8/16, so the body stands one
    /// cell up with its feet half a block above the stone; a `dirt_path` written
    /// in place of the stone puts the feet one sixteenth down.
    #[test]
    fn a_partial_floor_written_by_an_edit_is_stood_on_at_its_measured_height() {
        let mut snow = strip();
        write_cell(
            &mut snow,
            &mut BTreeMap::new(),
            [3, 65, 0],
            "minecraft:snow[layers=5]",
        );
        let (walked, feet) = walk(&snow, [3, 66, 0]);
        assert!(walked.contains(&[3, 66, 0]) && !walked.contains(&[3, 65, 0]));
        assert!(
            walked.contains(&[6, 65, 0]),
            "a half-block rise is stepped over"
        );
        assert_eq!(feet, 65.5);
        let mut path = strip();
        write_cell(
            &mut path,
            &mut BTreeMap::new(),
            [3, 64, 0],
            "minecraft:dirt_path",
        );
        let (walked, feet) = walk(&path, [3, 65, 0]);
        assert_eq!(walked.len(), 7);
        assert_eq!(feet, 65.0 - 1.0 / 16.0);
    }

    /// A full cube written by an edit still blocks: two courses of stone across
    /// the strip cut its east end off.
    #[test]
    fn a_stone_written_by_an_edit_blocks_the_walk() {
        let mut a = strip();
        for y in [65, 66] {
            write_cell(&mut a, &mut BTreeMap::new(), [3, y, 0], "minecraft:stone");
        }
        let (walked, _) = walk(&a, [3, 65, 0]);
        assert!(
            !walked.contains(&[3, 65, 0]) && !walked.contains(&[4, 65, 0]),
            "a stone wall across a one-wide strip is not walked through: {walked:?}"
        );
        assert!(walked.contains(&[2, 65, 0]));
    }
}
