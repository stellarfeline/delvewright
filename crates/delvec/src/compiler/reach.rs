//! What actually completes a `reach` — the single authority for the volume a
//! body has to be in, read by the emitter that writes the selector, by the
//! artifact that hands the volume to the bot, and by the proof that the party
//! can get into it.
//!
//! ## The defect this module exists to make impossible
//!
//! A `reach` objective is the campaign saying *arrive here*. Four separate
//! numbers decide whether arriving works, and until this module nothing ever
//! compared them:
//!
//! * the **completion volume** the datapack tests — an axis-aligned block
//!   region about the anchor cell ([`ReachCompletion::Cube`]);
//! * the **walk goal** `critical-path.json` hands the harness, which used to be
//!   derived from the authored `radius` on the bot's side;
//! * the **footing** the world actually offers near that anchor, which is what
//!   [`crate::compiler::nav::World::rest_kind`] decides;
//! * the **arrival** the route proof delivers, which is the snapped endpoint of
//!   the leg walking to the anchor — snapped by
//!   [`crate::compiler::nav::SNAP_RADIUS`], **three** blocks.
//!
//! Two distinct pairs had drifted, and each drift is invisible in every artifact
//! a board can read.
//!
//! **The volume against the walk goal.** `radius` is authored once. The M2
//! repair for a completion sphere too tight to stand in replaced the sphere with
//! a fixed ±1 cube at v0.3 — and *replaced* is the defect: the authored number
//! stopped reaching the datapack entirely, while the harness went on deriving
//! its walk goal from it and aiming `radius - 1` blocks out, outside the box for
//! every `radius` of 3 or more. The bot stopped short and hung on a completion
//! that could not fire; it stayed green because a `GoalNear` usually overshoots
//! inward, which makes the failure intermittent, and an intermittent failure is
//! an under-specified test. So the v0.3+ half-extent is a **floor** on the
//! authored radius (`max(1, radius)`), never a constant instead of it: the "too
//! tight to stand in" instance stays closed at every radius, and the author's
//! number means what it says again.
//!
//! **The volume against the footing.** The instance behind `DW0850` was repaired
//! by widening the volume once, in the emitter, at v0.3. Nothing re-asserted it
//! on a build, which meant the repair covered the volume that had been reported
//! and no other — and the identical defect reached by a *different* number (snap
//! distance rather than sphere radius) was left live. A reach whose only
//! standable cell is further from the anchor than the volume reaches satisfies
//! every existing proof — `DW0311` finds footing, `DW0314` finds the route
//! standable, the waypoint exports — and the player who walks to the cell the
//! campaign itself routed them to is **outside the volume that completes the
//! objective**. The delve stops there and every board is green.
//!
//! ## Why the volume lives here
//!
//! Three readers must agree about a rule that is invisible in the DSL: the
//! string [`crate::compiler::emit`] writes into `tick.mcfunction`, the `completion` field
//! [`crate::compiler::plan::Step::Reach`] exports to the harness, and the proof below.
//! Where sites decide one thing independently they eventually disagree, and this
//! particular disagreement is undetectable from any artifact — the selector
//! looks right, the route looks right, and only a human standing on the spot
//! finds out. So there is one function, exactly as
//! [`crate::compiler::pressable::body_at`] is the one answer to *what does a click at this
//! anchor land on*. Every reader takes the whole value: the emitter **formats**
//! its selector from it rather than restating an extent beside it, so a change
//! to the rule cannot leave a stale number behind in a `format!`.
use std::collections::{BTreeMap, BTreeSet};

use crate::compiler::failure::Failure;
use crate::compiler::nav::{LegRoute, SNAP_RADIUS, World};
use crate::compiler::plan::{Plan, ResolvedAnchor, Step};
use delvewright_dsl::Objective;
use delvewright_dsl::{DwCode, ExitTier};

delvewright_dsl::dw_code! {
    /// `DW0850`: **a `reach` the party can arrive at without completing.**
    ///
    /// Either nothing in the completion volume is a cell a body can stand in, or the
    /// footing the route proof delivers the party to lies outside it. Both are the
    /// same sentence about the object class — *the place that completes this and the
    /// place a body can be are the same place* — and they are one code because the
    /// remedy is the same: move the anchor onto the footing, or give the footing to
    /// the anchor. Nudging the waypoint is never the fix; the waypoint is where the
    /// world put it.
    pub const DW_REACH_UNCOMPLETABLE: DwCode = DwCode::new("DW0850", ExitTier::Build, Kind::Claim(Claim::Completable));
}

delvewright_dsl::dw_code! {
    /// `DW0881`: **a raised `reach` anchor completes from the floor below it.**
    ///
    /// The completion volume is centred on the anchor cell in all three axes, and
    /// vanilla adjudicates the selector against the body's whole AABB rather than
    /// against the cell its feet are in. A standing player is
    /// [`delvewright_dsl::metrics::PLAYER_HEIGHT`] tall, so a body on a floor one
    /// course below the volume's bottom layer already reaches into it. Put those two
    /// facts together and ANY raised anchor whose radius reaches a lower floor
    /// completes from that floor: the party never climbs, and the beat fires during
    /// whatever they were doing down there.
    ///
    /// The rule this refuses under is stated over the FOOTPRINT rather than over the
    /// radius, because a number is the wrong thing to bound — a radius that is
    /// generous over a flat plaza and one that reaches through a mezzanine floor are
    /// the same number. The footprint is every standable cell a body could complete
    /// from ([`ReachCompletion::possibly_completes_from`]), and the demand is that
    /// every cell of it can walk to the anchor's own footing **without leaving the
    /// footprint**. A ramp or a stair inside the volume satisfies that and is meant
    /// to: a body on it is arriving. A hall floor three courses down does not,
    /// because nothing inside the volume joins the two floors.
    ///
    /// **Directional, and deliberately so.** The question is whether a body standing
    /// on the offending cell can get to the anchor, not whether the anchor can get to
    /// it — a body can fall off a loft into the hall below, and that a body could
    /// arrive and then leave says nothing about the party who walked in at the bottom
    /// and never climbed. So the walk is run backwards from the footing over
    /// [`World::neighbors`], the engine's one step rule.
    ///
    /// A code of its own rather than a [`DW_REACH_UNCOMPLETABLE`] variant, for the
    /// reason `DW0510` is one: `DW0850` says the objective cannot be completed and
    /// sends the author to look for missing footing. This says the opposite — the
    /// objective completes too easily, from a place that is not the place — and the
    /// remedy is the radius or the anchor, never more floor.
    pub const DW_REACH_OFF_FLOOR: DwCode = DwCode::new("DW0881", ExitTier::Build, Kind::Claim(Claim::Declared));
}

/// The volume a body has to be in for a `reach` objective to complete.
///
/// Constructed only by [`reach_completion`], which is the one place the rule is
/// written down. Carried verbatim by [`crate::compiler::plan::Step::Reach`] into
/// `critical-path.json`, formatted into the `tick` selector by
/// [`ReachCompletion::selector_args`], and judged by [`judge_reach_completion`]
/// below — three readers of one value, none of them re-deriving it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ReachCompletion {
    /// An axis-aligned block region about the anchor cell, inclusive
    /// corners. Emitted as `x=<lo.x>,dx=<hi.x-lo.x>,…`, and vanilla's `dx=n`
    /// spans `n + 1` block columns, so the two agree by construction.
    Cube {
        /// Inclusive low corner.
        lo: [i32; 3],
        /// Inclusive high corner.
        hi: [i32; 3],
    },
}

/// The completion volume for one `reach-anchor`, given the resolved anchor cell
/// and the authored radius.
///
/// **The one place this rule is written.**
pub fn reach_completion(pos: [i32; 3], radius: u32) -> ReachCompletion {
    // The FLOOR, not a replacement: never tighter than the ±1 that closed the
    // "too tight for a standing body" instance, never narrower than what the
    // author asked for.
    let h = radius.max(1) as i32;
    ReachCompletion::Cube {
        lo: [pos[0] - h, pos[1] - h, pos[2] - h],
        hi: [pos[0] + h, pos[1] + h, pos[2] + h],
    }
}

/// **A volume a step must keep out of**: a box a body entering sets off
/// something out of the order the path plays it in, so every leg into that step
/// is routed outside it, and every stance the step is performed from stands
/// outside it (`DW0311`). Two acts own one:
///
/// * a `reach` objective armed while the party performs some other step, and
///   not yet due — a body inside completes it there and then;
/// * a walk-fired trigger (`approach`, `step`) whose gate holds while the party
///   performs the step and which the path never performs — a body inside fires
///   it, and the world played is no longer the one planned. Its firing volume
///   is carried as the boxes [`trigger_keep_out`] covers it with.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct KeepOut {
    /// The act whose volume this is: an objective id or a trigger id.
    pub act: String,
    /// Which kind of act [`Self::act`] names.
    pub by: KeepOutBy,
    /// The box: the volume the datapack completes the objective in
    /// ([`reach_completion`]), or one box of a trigger's firing volume.
    pub completion: ReachCompletion,
}

/// Which kind of act a [`KeepOut`] belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum KeepOutBy {
    /// An armed `reach` objective, due later.
    Objective,
    /// A walk-fired trigger the path never performs, its gate open.
    Trigger,
}

impl KeepOut {
    /// An armed objective's completion volume.
    pub fn objective(id: impl Into<String>, completion: ReachCompletion) -> Self {
        KeepOut {
            act: id.into(),
            by: KeepOutBy::Objective,
            completion,
        }
    }

    /// The volume's inclusive corners.
    pub fn bounds(&self) -> ([i32; 3], [i32; 3]) {
        match self.completion {
            ReachCompletion::Cube { lo, hi } => (lo, hi),
        }
    }

    /// Whether this is a trigger's firing volume.
    pub fn is_trigger(&self) -> bool {
        self.by == KeepOutBy::Trigger
    }

    /// The step-level `keep_out` entry `critical-path.json` hands the harness:
    /// the act — under `objective` or `trigger` — and the box, which the bot
    /// excludes from every walk the step makes by the selector's own hitbox
    /// rule.
    pub fn to_json(&self) -> serde_json::Value {
        let (lo, hi) = self.bounds();
        let key = match self.by {
            KeepOutBy::Objective => "objective",
            KeepOutBy::Trigger => "trigger",
        };
        serde_json::json!({ key: self.act, "lo": lo, "hi": hi })
    }
}

/// **The boxes a walk-fired trigger's firing volume is kept out of by** — the
/// one place a trigger's volume becomes a keep-out.
///
/// * `step` fires on a player whose hitbox is in the anchor's cell
///   (`emit::trigger::step_trigger_poll`): the one cell, which the route model
///   and the bot already meet by the hitbox rule.
/// * `approach` fires on `positioned X Y Z if entity @a[distance=..range]`
///   (`emit::trigger::env_trigger_tick`). `positioned` centres an integer x and
///   z on the block (`x + 0.5`, `z + 0.5`, the y as written — the reading
///   `nav::threshold` proves the same trigger by), and `distance` is measured
///   from the body's feet. A cell is in the volume when some feet position a
///   body standing in it can hold is within `range`: anywhere across the
///   cell's column, from one block below its floor (a partial support drops
///   the feet) to a jump's rise above it. Cells are gathered per column and a
///   run of columns along z with the same height span is one box, so the
///   sphere is carried cell-exact rather than as its bounding cube. Every
///   other event is a hand's act or a count, never a place walked through:
///   empty.
pub fn trigger_keep_out(id: &str, on: &delvewright_dsl::TriggerOn, at: [i32; 3]) -> Vec<KeepOut> {
    use delvewright_dsl::TriggerOn;
    let boxed = |lo: [i32; 3], hi: [i32; 3]| KeepOut {
        act: id.to_string(),
        by: KeepOutBy::Trigger,
        completion: ReachCompletion::Cube { lo, hi },
    };
    let range = match on {
        TriggerOn::Step => return vec![boxed(at, at)],
        TriggerOn::Approach { range } => f64::from(*range),
        _ => return Vec::new(),
    };
    let rise = delvewright_dsl::metrics::MAX_JUMP_RISE_16 as f64
        / delvewright_dsl::metrics::FULL_16 as f64;
    let (px, py, pz) = (
        f64::from(at[0]) + 0.5,
        f64::from(at[1]),
        f64::from(at[2]) + 0.5,
    );
    // The gap from `p` to the closed interval `[a, b]`.
    let gap = |a: f64, b: f64, p: f64| (a - p).max(0.0).max(p - b);
    let r = range.ceil() as i32 + 2;
    let mut out = Vec::new();
    for x in at[0] - r..=at[0] + r {
        let dx = gap(f64::from(x), f64::from(x + 1), px);
        // Per column along z: the span of cells whose feet can come within
        // range, then runs of equal spans folded into one box.
        let mut run: Option<(i32, i32, i32, i32)> = None; // (z0, z1, ylo, yhi)
        for z in at[2] - r..=at[2] + r + 1 {
            let dz = gap(f64::from(z), f64::from(z + 1), pz);
            let span = (dx * dx + dz * dz <= range * range).then(|| {
                let ys: Vec<i32> = (at[1] - r..=at[1] + r)
                    .filter(|&y| {
                        let dy = gap(f64::from(y) - 1.0, f64::from(y) + rise, py);
                        dx * dx + dy * dy + dz * dz <= range * range
                    })
                    .collect();
                (ys[0], ys[ys.len() - 1])
            });
            match (run, span) {
                (Some((z0, _, lo, hi)), Some((l, h))) if (l, h) == (lo, hi) => {
                    run = Some((z0, z, lo, hi));
                }
                (prev, next) => {
                    if let Some((z0, z1, lo, hi)) = prev {
                        out.push(boxed([x, lo, z0], [x, hi, z1]));
                    }
                    run = next.map(|(l, h)| (z, z, l, h));
                }
            }
        }
    }
    out
}

impl ReachCompletion {
    /// Whether the two volumes share a cell.
    pub fn meets(&self, other: &ReachCompletion) -> bool {
        let (ReachCompletion::Cube { lo: a0, hi: a1 }, ReachCompletion::Cube { lo: b0, hi: b1 }) =
            (self, other);
        (0..3).all(|i| a0[i] <= b1[i] && b0[i] <= a1[i])
    }

    /// Whether a body whose feet are in `cell` is inside the volume.
    pub fn contains_cell(&self, cell: [i32; 3]) -> bool {
        match self {
            ReachCompletion::Cube { lo, hi } => {
                (0..3).all(|i| lo[i] <= cell[i] && cell[i] <= hi[i])
            }
        }
    }

    /// The `@s[...]` selector arguments the tick line adjudicates with.
    pub fn selector_args(&self) -> String {
        match self {
            ReachCompletion::Cube { lo, hi } => format!(
                "x={},dx={},y={},dy={},z={},dz={}",
                lo[0],
                hi[0] - lo[0],
                lo[1],
                hi[1] - lo[1],
                lo[2],
                hi[2] - lo[2]
            ),
        }
    }

    /// The same volume as `critical-path.json` carries it, so the harness walks
    /// into the region the server is testing rather than into its own idea of one.
    pub fn to_json(&self) -> serde_json::Value {
        match self {
            ReachCompletion::Cube { lo, hi } => {
                serde_json::json!({ "kind": "cube", "lo": lo, "hi": hi })
            }
        }
    }

    /// Does a body whose feet are in cell `c` **certainly** complete here?
    ///
    /// Deliberately the conservative reading of the vanilla test, in the
    /// direction that makes this check demand the guaranteed case. Vanilla tests
    /// hitbox *intersection*, so a body one cell outside the cube may complete on
    /// a face-touching tie that depends on sub-block position; a body inside it
    /// always does. Asking for the certain case is what makes a green here mean
    /// "the party completes this", rather than "the party might".
    pub fn certainly_completes_from(&self, c: [i32; 3]) -> bool {
        match *self {
            ReachCompletion::Cube { lo, hi } => (0..3).all(|i| c[i] >= lo[i] && c[i] <= hi[i]),
        }
    }

    /// Could a body standing in cell `c`, with its feet at `feet_y` blocks, complete
    /// here **at all**?
    ///
    /// The generous counterpart of [`ReachCompletion::certainly_completes_from`],
    /// and the two are named apart because the direction of their looseness decides
    /// what each may be used for. `certainly` answers *does the party complete this*
    /// and so must not credit a face-touching tie; this answers *could anybody
    /// complete this from here*, which is the question a rule that REFUSES a
    /// completion has to ask — a generous reading is safe for the refusal and a
    /// conservative one would let exactly the unwanted cells through.
    ///
    /// The cube arm is the vanilla test written out. `x=X,dx=N` builds the AABB
    /// `[X, X+N+1]` (`EntitySelectorParser::createAabb` adds the block's own extent
    /// on the positive side, which is why `dx=0` selects one block column), and
    /// `getEntities` keeps every entity whose own box **intersects** it. So the body
    /// box — [`delvewright_dsl::metrics::PLAYER_WIDTH`] square about the cell centre,
    /// [`delvewright_dsl::metrics::PLAYER_HEIGHT`] tall from the feet — is
    /// intersected against it directly. The feet are handed in rather than assumed
    /// to be the cell floor, because a partial support puts them lower
    /// ([`World::feet_y`]).
    ///
    pub fn possibly_completes_from(&self, c: [i32; 3], feet_y: f64) -> bool {
        match *self {
            ReachCompletion::Cube { lo, hi } => {
                let half = delvewright_dsl::metrics::PLAYER_WIDTH / 2.0;
                let body_lo = [c[0] as f64 + 0.5 - half, feet_y, c[2] as f64 + 0.5 - half];
                let body_hi = [
                    c[0] as f64 + 0.5 + half,
                    feet_y + delvewright_dsl::metrics::PLAYER_HEIGHT,
                    c[2] as f64 + 0.5 + half,
                ];
                (0..3).all(|i| body_lo[i] < f64::from(hi[i] + 1) && body_hi[i] > f64::from(lo[i]))
            }
        }
    }

    /// Does a **carry** that puts a body down on cell `landing` complete this
    /// objective on arrival?
    ///
    /// `exact` says whether the carry fixes where in the cell the body ends up. A
    /// crossing (`teleport @s X Y Z`) and a link (`tp … X.5 Y Z.5`) both do: an
    /// integer x and z are centred by the command, and the feet sit at `Y`, so
    /// [`ReachCompletion::possibly_completes_from`] with those feet is the vanilla
    /// test itself, not a bound on it. A loop moves the body by an offset from
    /// wherever it crossed, so only the cell is known and the certain reading is
    /// the one that holds.
    pub fn completes_on_landing(&self, landing: [i32; 3], exact: bool) -> bool {
        if exact {
            self.possibly_completes_from(landing, f64::from(landing[1]))
        } else {
            self.certainly_completes_from(landing)
        }
    }

    /// Every cell [`ReachCompletion::possibly_completes_from`] could answer yes
    /// about, before the world is asked anything.
    ///
    /// One cell of slack around the volume in every direction, and the slack is
    /// derived rather than chosen: a body's feet sit between `c.y - 1` and `c.y`
    /// (a partial support drops them, nothing raises them), and its box rises
    /// [`delvewright_dsl::metrics::PLAYER_HEIGHT`] from there, so a standing cell as
    /// low as one below the volume's bottom layer still reaches into it and one as
    /// high as one above the top layer can still have its feet inside. Horizontally
    /// the body is narrower than its column today, so the slack there buys nothing
    /// and is kept because the width is a metric and not a constant of this file.
    fn footprint_candidates(&self) -> Vec<[i32; 3]> {
        let (min, max) = match *self {
            ReachCompletion::Cube { lo, hi } => (lo, hi),
        };
        let mut out = Vec::new();
        for x in min[0] - 1..=max[0] + 1 {
            for y in min[1] - 1..=max[1] + 1 {
                for z in min[2] - 1..=max[2] + 1 {
                    out.push([x, y, z]);
                }
            }
        }
        out
    }

    /// Every cell a body could stand in and certainly complete.
    pub fn cells(&self) -> Vec<[i32; 3]> {
        let (min, max) = match *self {
            ReachCompletion::Cube { lo, hi } => (lo, hi),
        };
        let mut out = Vec::new();
        for x in min[0]..=max[0] {
            for y in min[1]..=max[1] {
                for z in min[2]..=max[2] {
                    if self.certainly_completes_from([x, y, z]) {
                        out.push([x, y, z]);
                    }
                }
            }
        }
        out
    }

    /// How the volume reads in a diagnostic.
    ///
    /// The extent is **measured off the value**, never spelled out: the cube used
    /// to be a fixed 3×3×3 and describing it as one would now be a diagnostic
    /// that lies about the volume it is refusing.
    fn describe(&self) -> String {
        match *self {
            ReachCompletion::Cube { lo, hi } => {
                let span = hi[0] - lo[0] + 1;
                format!("the {span}×{span}×{span} cube {lo:?}..={hi:?}")
            }
        }
    }
}

/// One `reach` objective, with the anchor cell it resolved to.
#[derive(Debug, Clone)]
pub struct ReachSite {
    /// `obj/<id>`.
    pub objective_id: String,
    /// `anchor/<id>`.
    pub anchor_id: String,
    /// The resolved anchor cell the completion volume is centred on.
    pub pos: [i32; 3],
    /// The declared completion radius (read only by the v0.2 sphere arm and by
    /// the harness's pathfinder goal).
    pub radius: u32,
}

/// The anchor cell a `reach` on `anchor` in `area` resolves to, or `None` when
/// the plan does not resolve it.
///
/// A gate anchor arrives at its `from` side — the side the party walks up to —
/// which is the same choice [`crate::compiler::emit`] makes when it writes the selector.
/// One function, so the two cannot pick different sides.
pub fn anchor_arrival(plan: &Plan, area: &str, anchor: &str) -> Option<[i32; 3]> {
    match plan.anchors.get(&(area.to_string(), anchor.to_string())) {
        Some(ResolvedAnchor::Point { pos, .. }) => Some(*pos),
        Some(ResolvedAnchor::Gate { from, .. }) => Some(*from),
        None => None,
    }
}

/// Every `reach` objective in the campaign whose anchor the plan resolves.
///
/// Quantified over the QUESTS, not over the critical path: a reach on an
/// optional quest is a reach a player can be standing at, and a proof that only
/// examined the exported path would report a binding of "the ones we happened to
/// walk". The critical path is then used, below, only to say what the party is
/// *delivered to* — a strictly extra fact about the subset that has one.
pub fn sites(plan: &Plan) -> Vec<ReachSite> {
    let mut out = Vec::new();
    for q in &plan.campaign.quests.content.quests {
        let area = plan.quest_area(q.id.as_str()).unwrap_or("").to_string();
        for o in &q.objectives {
            let Objective::ReachAnchor {
                id, anchor, radius, ..
            } = o
            else {
                continue;
            };
            let Some(pos) = anchor_arrival(plan, &area, anchor.as_str()) else {
                continue;
            };
            out.push(ReachSite {
                objective_id: id.as_str().to_string(),
                anchor_id: anchor.as_str().to_string(),
                pos,
                radius: *radius,
            });
        }
    }
    out
}

// ---------------------------------------------------------------------------
// One judgement, two callers (spec-0062 §7)
// ---------------------------------------------------------------------------

/// **The population a reach rule judges against**: every cell the party can walk
/// to from where the campaign starts it.
///
/// One derivation, so `DW0850` and `DW0881` cannot draw their footing from two
/// different worlds. A campaign with no resolvable start has no party to reason
/// about; the empty set is what says so, and every binding line prints its size.
pub fn standing_population(world: &World, entry: Option<[i32; 3]>) -> BTreeSet<[i32; 3]> {
    match entry {
        Some(e) => world.body_region(&[e]),
        None => BTreeSet::new(),
    }
}

/// **The whole geometry of one `reach` at one radius, taken once** (spec-0062 §7).
///
/// `DW0850` and `DW0881` are two readings of one arrangement — a completion
/// volume, the footing inside it, and whether that footing is one place a body
/// walks or several it cannot walk between — and before this type each derived
/// its own standable set, its own reference cell and (for `DW0881`) its own walk.
/// Two derivations of one geometry is two answers a campaign can be caught
/// between, which is exactly what happened: the ring of a killing volume
/// swallowed the rim, `DW0850` demanded a wider radius and `DW0881` a narrower
/// one, and the fixture could satisfy neither.
///
/// So the geometry is derived here, once, and the two checks read it. Neither
/// derives a standable set, a footing or a walk of its own — which is a property
/// `the_two_reach_rules_share_one_judgement` asserts against the source rather
/// than a habit.
pub struct ReachJudgement {
    /// The completion volume at the radius this judgement was taken at.
    pub vol: ReachCompletion,
    /// The radius it was taken at.
    pub radius: u32,
    /// Cells of the volume a body can stand in — `DW0850`'s *occupiable* half.
    pub standable: Vec<[i32; 3]>,
    /// The denominator the footprint is drawn from: cells the volume covers
    /// before the world is asked anything. Carried on the judgement rather than
    /// re-derived by its caller, so `DW0881`'s binding line counts the same
    /// candidates the footprint was filtered out of.
    pub candidates: usize,
    /// The footprint: every standable cell whose body box could meet the volume,
    /// confined to the population (plus the anchor's own footing, which is in by
    /// construction — the party is proven to reach it by `DW0311`).
    pub footprint: BTreeSet<[i32; 3]>,
    /// **The anchor's footing SET**, and the plural is the rule (spec-0062 §7.1):
    /// the anchor's own cell when it is standable, otherwise every footprint cell
    /// at the minimum distance² from the anchor.
    ///
    /// A single reference cell was a resolve-by-name over a scope where names are
    /// not unique: three lips of a pit at distance² 4, one chosen by
    /// `(distance², cell)`, and the verdict then depended on which side the tie
    /// fell — which is not a rule about the world. The set stops refusing
    /// whichever lips the tie-break did not pick, and refuses floor farther from
    /// the anchor than its footing exactly as before.
    pub footing: BTreeSet<[i32; 3]>,
    /// Footprint cells that can walk, inside the footprint, to **some** cell of
    /// [`Self::footing`].
    pub arriving: BTreeSet<[i32; 3]>,
}

/// The world an objective is due in, and the cells a body stands in there.
type DueWorld = (World, BTreeSet<[i32; 3]>);

impl ReachJudgement {
    /// Take the judgement for a `reach` at `pos` with completion radius `radius`,
    /// over `world`, against the walked population `standing`.
    pub fn take(
        world: &World,
        standing: &BTreeSet<[i32; 3]>,
        pos: [i32; 3],
        radius: u32,
    ) -> ReachJudgement {
        let vol = reach_completion(pos, radius);
        // A wall that may not be there is no footing.
        let stands = |c: [i32; 3]| {
            world.rest_kind(c) == Some(crate::compiler::nav::RestKind::Standing)
                && !world.perches_on_doubt(c)
        };
        let standable: Vec<[i32; 3]> = vol.cells().into_iter().filter(|&c| stands(c)).collect();
        let candidates = vol.footprint_candidates();
        let n_candidates = candidates.len();
        let touching: BTreeSet<[i32; 3]> = candidates
            .into_iter()
            .filter(|&c| stands(c) && vol.possibly_completes_from(c, world.feet_y(c)))
            .collect();
        let seed = anchor_footing(pos, &touching);
        let footprint: BTreeSet<[i32; 3]> = match seed {
            Some(f) => touching
                .into_iter()
                .filter(|c| f.contains(c) || standing.contains(c))
                .collect(),
            None => touching,
        };
        let footing = anchor_footing(pos, &footprint).unwrap_or_default();
        let arriving = cells_that_reach(world, &footprint, &footing);
        ReachJudgement {
            vol,
            radius,
            standable,
            candidates: n_candidates,
            footprint,
            footing,
            arriving,
        }
    }

    /// **The judgement in the world the objective is due in.** The world as
    /// built, unless its volume holds no footing there and the critical path
    /// arrives here: then the world as it stands when that step is next
    /// ([`crate::compiler::nav::world_while_next`]), whose writes — a tide let
    /// out, a floor laid — are what make the place one. Answers that world and
    /// its own population beside the judgement when it is the one judged, so a
    /// remedy is searched over the same one.
    pub fn take_when_due(
        plan: &Plan,
        world: &World,
        standing: &BTreeSet<[i32; 3]>,
        roots: &[[i32; 3]],
        site: &ReachSite,
    ) -> (ReachJudgement, Option<DueWorld>) {
        let built = Self::take(world, standing, site.pos, site.radius);
        if !built.standable.is_empty() {
            return (built, None);
        }
        let Some(due) = path_step(plan, &site.objective_id)
            .and_then(|k| crate::compiler::nav::world_while_next(plan, world, k))
        else {
            return (built, None);
        };
        let standing = due.body_region(roots);
        let judged = Self::take(&due, &standing, site.pos, site.radius);
        (judged, Some((due, standing)))
    }

    /// Footprint cells no body can walk to the anchor's footing from without
    /// leaving the volume — `DW0881`'s finding, sorted (ADR-0006).
    pub fn off_floor(&self) -> Vec<[i32; 3]> {
        self.footprint.difference(&self.arriving).copied().collect()
    }

    /// Whether this radius answers both rules: the volume holds footing and
    /// everything it reaches is footing a body arrives on.
    pub fn green(&self) -> bool {
        !self.standable.is_empty() && self.off_floor().is_empty()
    }
}

/// The critical-path step that arrives at `objective`, if the path has one.
fn path_step(plan: &Plan, objective: &str) -> Option<usize> {
    plan.critical_path
        .iter()
        .position(|s| matches!(s, Step::Reach { objective_id, .. } if objective_id == objective))
}

/// **The smallest radius that answers both reach rules**, searched `1..=ceiling`,
/// or `None` when none of them does (spec-0062 §7.2).
///
/// It is a **verified** move, not an arithmetic one: the judgement is taken again
/// at each candidate and the number is printed only when that judgement is green.
/// A radius derived from the volume's own geometry and never re-judged is a
/// remedy nobody has taken, and the pair `DW0850`/`DW0881` is precisely where
/// that costs — one rule's move is the other's refusal.
pub fn smallest_answering_radius(
    world: &World,
    standing: &BTreeSet<[i32; 3]>,
    pos: [i32; 3],
    ceiling: u32,
) -> Option<u32> {
    (1..=ceiling).find(|&r| ReachJudgement::take(world, standing, pos, r).green())
}

/// How far above an authored radius `DW0850` may look for one that answers.
///
/// [`SNAP_RADIUS`], because that is how far every other proof in this compiler
/// looks for footing: a body the route model would not snap to is a body this
/// volume has no business completing for. The ceiling is `max(authored, this)`,
/// so a campaign that already authored a wider volume is searched over its own.
const RADIUS_SEARCH_CEILING: u32 = SNAP_RADIUS as u32;

/// `DW0850`: **the volume that completes a `reach`, and the footing a body can
/// reach it from, are the same place.**
///
/// Two assertions per site, in the order a reader needs them:
///
/// 1. **Occupiable.** Some cell of the completion volume is standable in the
///    final assembled world. A volume no body can be in is an objective nothing
///    completes — the finding, exactly, as a property rather than as one altar.
/// 2. **Delivered into.** Where the critical path walks to this anchor, the cell
///    the leg actually ends on is inside the volume. This is the half no
///    existing proof could see: the endpoint snap searches
///    [`crate::compiler::nav::SNAP_RADIUS`] blocks and the cube reaches one, so the route
///    can be proven, exported and walked to a cell that does not complete.
///
/// Both are error tier. A delve whose objective cannot be completed by arriving
/// at it is not a build with a style note; it is a delve that stops.
///
/// Bound to the build, at the site that already verifies exported routes — the
/// same event, over the same final world, so there is no path to a shipped
/// datapack that skips it and no checklist line to forget.
pub fn check_reach_completion(
    plan: &Plan,
    world: &World,
    routes: &[LegRoute],
    entry: Option<[i32; 3]>,
) -> Result<(), Failure> {
    // The one place a leg's ARRIVAL is read off a route: the last cell of the
    // A* polyline, which is the snapped endpoint the walk actually delivers the
    // body to. Split out so the judgement below can be driven from plain data
    // and red-demoed — a `LegRoute` carries a private `region_state` precisely
    // so that only `route_walked_legs` can mint one, and that guarantee is worth
    // more than the convenience of constructing one in a test.
    let arrivals: BTreeMap<usize, [i32; 3]> = routes
        .iter()
        .filter_map(|l| l.cells.last().map(|&c| (l.to_step, c)))
        .collect();
    judge_reach_completion(plan, world, &arrivals, entry)
}

/// The judgement [`check_reach_completion`] makes, over plain data: `arrivals`
/// maps a critical-path step index to the cell the walk delivers the party to.
pub fn judge_reach_completion(
    plan: &Plan,
    world: &World,
    arrivals: &BTreeMap<usize, [i32; 3]>,
    entry: Option<[i32; 3]>,
) -> Result<(), Failure> {
    let standing = standing_population(world, entry);
    let roots: Vec<[i32; 3]> = entry.into_iter().collect();
    for site in sites(plan) {
        let (judged, due) = ReachJudgement::take_when_due(plan, world, &standing, &roots, &site);
        let (world, standing) = due.as_ref().map_or((world, &standing), |(w, s)| (w, s));
        let vol = &judged.vol;
        let standable = &judged.standable;
        if standable.is_empty() {
            // The move, and it is VERIFIED before it is printed (spec-0062
            // §7.2): the judgement is taken again at each candidate radius and
            // the number appears only where that judgement is green. A radius
            // derived from the geometry and never re-judged is how this pair
            // came to name each other's refusal as a remedy.
            let ceiling = site.radius.max(RADIUS_SEARCH_CEILING);
            let move_to = smallest_answering_radius(world, standing, site.pos, ceiling)
                .map_or_else(
                    || {
                        format!(
                            "No radius from 1 to {ceiling} answers here — every one either holds \
                             no footing at all or holds floor a body cannot walk to the anchor \
                             from — so the remedy is the anchor's placement: move it onto floor \
                             the party can stand on, or give its cell standable floor of its own."
                        )
                    },
                    |r| {
                        format!(
                            "The smallest radius whose volume holds footing a body arrives on is \
                             {r}, verified by taking this judgement again there: set \
                             `radius: {r}`, or move the anchor onto the floor."
                        )
                    },
                );
            return Err(Failure {
                code: DW_REACH_UNCOMPLETABLE,
                message: format!(
                    "reach objective `{}` completes only for a body inside {} at anchor `{}`, and \
                     no cell of that volume is standable in the final assembled world{when} — so \
                     arriving cannot complete it, however the party gets there. The completion \
                     volume and the footing are the same question and this campaign answers it \
                     two ways. {move_to}",
                    site.objective_id,
                    vol.describe(),
                    site.anchor_id,
                    when = if due.is_some() {
                        ", nor with every write the story makes before it"
                    } else {
                        ""
                    },
                ),
            });
        }

        // The critical path's arrival, where there is one. The step index is how
        // a leg names the objective it walks toward, so the arrival is found by
        // the step rather than by re-deriving which leg serves which objective.
        let Some(step_ix) = path_step(plan, &site.objective_id) else {
            continue;
        };
        let Some(&arrival) = arrivals.get(&step_ix) else {
            continue;
        };
        if vol.certainly_completes_from(arrival) {
            continue;
        }
        let nearest = standable
            .iter()
            .map(|c| {
                (0..3)
                    .map(|i| (c[i] - arrival[i]).abs())
                    .max()
                    .unwrap_or(i32::MAX)
            })
            .min()
            .unwrap_or(i32::MAX);
        return Err(Failure {
            code: DW_REACH_UNCOMPLETABLE,
            message: format!(
                "reach objective `{}` completes only for a body inside {} at anchor `{}`, and the \
                 route this build proves and exports delivers the party to {arrival:?}, which is \
                 outside it — {nearest} block(s) from the nearest footing that would complete it. \
                 The endpoint snap searches further than the completion volume reaches, so the \
                 walk is provable, exportable and green while the objective never fires. Move the \
                 anchor onto the footing the party actually arrives on, or give the anchor cell \
                 standable floor of its own. Do NOT move the waypoint — the waypoint is where the \
                 world put it.",
                site.objective_id,
                vol.describe(),
                site.anchor_id,
            ),
        });
    }
    // spec-0145 §5.2: a `when` with a place is delivered into the box its
    // places share — the same half of the sentence, for the same reason.
    for (step_ix, s) in plan.critical_path.iter().enumerate() {
        let Step::When {
            of,
            place: Some((lo, hi)),
            ..
        } = s
        else {
            continue;
        };
        let what = crate::compiler::plan::when_words(of);
        let Some(&arrival) = arrivals.get(&step_ix) else {
            continue;
        };
        if (0..3).all(|i| lo[i] <= arrival[i] && arrival[i] <= hi[i]) {
            // The cell the export hands the party to wait on is the cell the
            // walk delivers it to: a stance the leg stops short of sends a
            // body to stand where the story has not opened.
            match plan.act_stances.as_ref().and_then(|m| m.get(of.id())) {
                Some(&at) if at != arrival => {
                    return Err(Failure {
                        code: DW_REACH_UNCOMPLETABLE,
                        message: format!(
                            "{what} is waited on from {at:?}, the cell the build exports as its \
                             `stand`, and the route this build proves delivers the party to \
                             {arrival:?} — the walk cannot enter the stance at that point of the \
                             story, so a body sent there waits against what stands in it. Give \
                             the box standable floor the party reaches on that leg, or name a \
                             place it does"
                        ),
                    });
                }
                _ => continue,
            }
        }
        return Err(Failure {
            code: DW_REACH_UNCOMPLETABLE,
            message: format!(
                "{what} happens only while a member stands in {lo:?}..={hi:?}, and the route \
                 this build proves and exports delivers the party to {arrival:?}, outside it — so arriving does not bring its condition about. Give \
                 the box standable floor the party reaches, or name a place it does"
            ),
        });
    }
    Ok(())
}

/// What the `when` place proof examined (spec-0145 §5.2), zeroes included.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WhenPlaceBinding {
    /// `when` steps on the critical path.
    pub whens: usize,
    /// Of them, with a place: `(objective, box, standable cells, stance)`.
    pub placed: Vec<(
        String,
        crate::compiler::region_fill::Region,
        usize,
        [i32; 3],
    )>,
}

impl WhenPlaceBinding {
    /// The binding line.
    pub fn line(&self) -> String {
        let rows: Vec<String> = self
            .placed
            .iter()
            .map(|(id, (lo, hi), n, at)| {
                format!("`{id}` over {lo:?}..{hi:?}: {n} standable cell(s), waited on from {at:?}")
            })
            .collect();
        format!(
            "when place binding (DW0850): {} when step(s) on the critical path, {} with a place{}{}",
            self.whens,
            self.placed.len(),
            if rows.is_empty() { "" } else { ": " },
            rows.join("; ")
        )
    }
}

/// **`DW0850` for a `when`** (spec-0145 §5.2): the box a `when` objective's
/// places share holds a cell a member's body stands in, in the final world.
/// Judged before the route's verdict, so a box nobody can stand in is named as
/// that and not as the leg to it.
pub fn check_when_places(plan: &Plan, world: &World) -> Result<WhenPlaceBinding, Failure> {
    let stances = crate::compiler::nav::fix_stances(plan, world);
    let mut b = WhenPlaceBinding::default();
    for s in &plan.critical_path {
        let Step::When { of, place, .. } = s else {
            continue;
        };
        let what = crate::compiler::plan::when_words(of);
        b.whens += 1;
        let Some((lo, hi)) = place else { continue };
        let mut n = 0;
        for x in lo[0]..=hi[0] {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    n += usize::from(
                        world.rest_kind([x, y, z])
                            == Some(crate::compiler::nav::RestKind::Standing),
                    );
                }
            }
        }
        let Some(&at) = stances.get(of.id()).filter(|_| n > 0) else {
            return Err(Failure {
                code: DW_REACH_UNCOMPLETABLE,
                message: format!(
                    "{what} happens only while a member stands in {lo:?}..={hi:?}, and no cell \
                     of that box is standable in the final assembled \
                     world — so no body is ever in it and its condition never holds. Give the box \
                     standable floor, or name a place a body can stand in"
                ),
            });
        };
        b.placed.push((of.id().to_string(), (*lo, *hi), n, at));
    }
    Ok(b)
}

/// What `DW0881` examined, stated on every build whether it found anything or not.
///
/// Three numbers, because a zero in each means a different thing and only the
/// first is ever a design: **no reach objective at all** is a campaign that never
/// asks anybody to arrive anywhere; **footprint cells zero over objectives that
/// exist** means every completion volume in this campaign is empty air, which
/// `DW0850` is the one to say so; and **off-floor zero** is the pass this check is
/// for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReachFootprintBinding {
    /// `reach` objectives whose anchor the plan resolved.
    pub sites: usize,
    /// The denominator: cells the completion volumes cover, before the world is
    /// asked anything. A footprint count means nothing without the population it
    /// was drawn from — and a zero here with a non-zero `sites` is a volume
    /// enumeration that stopped enumerating.
    pub candidates: usize,
    /// The other denominator: cells the party can walk to from the campaign's own
    /// starting cell. A zero here over a campaign that declares a start is a world
    /// nobody can move in, and every verdict below is then vacuous rather than
    /// clean.
    pub standing: usize,
    /// Standable cells across all of them from which a body could complete.
    pub cells: usize,
    /// Of those, the ones no body can walk to the anchor's own footing from
    /// without leaving the completion volume.
    pub off_floor: usize,
}

impl ReachFootprintBinding {
    /// The one line this proof owes its reader.
    pub fn line(&self) -> String {
        format!(
            "reach-footprint binding: {} reach objective(s) examined over {} cell(s) their \
             completion volumes cover, against {} cell(s) the party can stand on; {} of those \
             are footing a body could complete from, and {} of THOSE stand on floor no body \
             can walk to the anchor's own footing from without leaving the completion volume.",
            self.sites, self.candidates, self.standing, self.cells, self.off_floor
        )
    }
}

/// **Where the anchor's OWN footing is** — the cells a body stands in when it
/// has arrived at `pos`, as a SET (spec-0062 §7.1).
///
/// The anchor's own cell when it is standable, and then the answer is one cell
/// and nothing about the rule changes. Otherwise **every** footprint cell at the
/// minimum distance² from the anchor.
///
/// [`World::snap`] is deliberately NOT consulted, and its absence is the repair:
/// the snap resolves a cell by `(distance², cell)` among candidates that are
/// often equidistant, which is exactly the tie-break this rule may not rest on.
/// Its own defect — preferring a lip the party cannot reach over a doorway it can
/// — is recorded against the snap (spec-0062 §9) and is not repaired here.
///
/// The plural is the repair, and it is declared as a **loosening** in those
/// words: the rule used to name one cell, chosen among equidistant candidates by
/// a `(distance², cell)` tie-break, and then demanded that every other footprint
/// cell walk to that one. For an anchor no body can stand on — a one-cell killing
/// volume, a lever in a wall, a solid altar — the lips around it are equidistant
/// and mutually unreachable inside the volume, so the verdict depended on which
/// lip the tie fell to, which is not a rule about the world. A resolve-by-name
/// over a scope where names are not unique yields a candidate, not a match.
///
/// What the loosening does NOT relax: floor farther from the anchor than its
/// footing is refused exactly as before, because the set is taken at the MINIMUM
/// distance² and nothing beyond it joins.
///
/// Deterministic: a `BTreeSet` and integer distances (ADR-0006).
fn anchor_footing(pos: [i32; 3], cells: &BTreeSet<[i32; 3]>) -> Option<BTreeSet<[i32; 3]>> {
    if cells.contains(&pos) {
        return Some(BTreeSet::from([pos]));
    }
    let d2 = |c: &[i32; 3]| -> i64 {
        (0..3)
            .map(|i| {
                let d = i64::from(c[i] - pos[i]);
                d * d
            })
            .sum()
    };
    let nearest = cells.iter().map(d2).min()?;
    Some(cells.iter().copied().filter(|c| d2(c) == nearest).collect())
}

/// The cells of `cells` from which a body can get to **some** cell of `footing`
/// without ever coming to rest outside `cells`.
///
/// Asked of the reach graph ([`World::cells_reaching`]: the graph's one
/// confined walk from each cell, kept to `cells`), because arriving at the
/// anchor is where a body can get to — the walk, the climb, a fall and a jump
/// of the launch set. Asked from each cell toward the footing: from the
/// footing outward would answer a different question (what the anchor can get
/// to), and a one-way drop off the loft into the hall would then excuse the
/// hall floor.
///
/// `footing` is a set rather than a cell for the reason [`anchor_footing`] gives:
/// where the anchor is not itself standable there is no ONE cell that is its
/// footing, and the demand is arriving at the anchor, not at whichever of its
/// lips a tie-break named.
pub(crate) fn cells_that_reach(
    world: &World,
    cells: &BTreeSet<[i32; 3]>,
    footing: &BTreeSet<[i32; 3]>,
) -> BTreeSet<[i32; 3]> {
    world.cells_reaching(cells, footing)
}

/// `DW0881`: **everywhere a `reach` completes from is somewhere a body arrived
/// at.**
///
/// The footprint of one reach objective is every standable cell whose body box
/// meets the completion volume. The rule is that every cell of it can walk to the
/// anchor's own footing without leaving the footprint — see [`DW_REACH_OFF_FLOOR`]
/// for why that is the rule and not a bound on `radius`.
///
/// **The population is rooted at the party's own starting cell, and which root is
/// used is the whole difference between a rule and a false alarm.** An offender
/// has to be somewhere the party can already stand: `standing` is the walk from
/// `entry` over this same assembled world, so a roof, a canopy or the top of a
/// stamped block that a generous radius happens to cover is not reported, and
/// neither is floor on the far side of a doorway whose planks a beat lays at
/// runtime — before that beat nobody is over there, and the beat that puts them
/// there is the same one that joins the two inside the volume.
///
/// Rooting it at the ANCHOR's footing instead is the version that looks equally
/// reasonable and is wrong, measured rather than argued: the gallery's mezzanine
/// ships with its flight broken and laid by an `open-way`, so in the assembled
/// world the loft is severed from the hall it overlooks — and a population walked
/// from the loft therefore drops the hall floor, the very floor the party
/// completes from. Zero offenders where there are nine. A root whose failure mode
/// is silence on the motivating case fails in the direction nothing downstream
/// re-checks.
///
/// The residual, named rather than implied: a cell the party reaches only after a
/// runtime write is outside `standing` and so outside this rule. That is the
/// conservative direction and it is bounded by the same write — whatever joins the
/// party to such a cell is a change to the geometry the volume is measured
/// against, which no static world can hold two versions of at once.
///
/// Returns the binding beside the verdict rather than short-circuiting on the
/// first refusal, so the line a run prints is a count over every objective and not
/// over the ones that happened to precede the failure.
///
/// Bound to the build at the site that already runs `DW0850`, over the same final
/// assembled world, so there is no path to a datapack that skips it.
pub fn check_reach_footprint(
    plan: &Plan,
    world: &World,
    entry: Option<[i32; 3]>,
) -> (ReachFootprintBinding, Result<(), Failure>) {
    // A campaign with no resolvable start has no party to reason about, and an
    // empty population would make every green here vacuous. `standing_population`
    // says so with a zero binding rather than by passing quietly, and it is the
    // same population `DW0850` judges against.
    // Rooted where the party CERTAINLY stands (spec-0083 §3.8): the walk from
    // the entry, from every checkpoint seat, from every crossing's entry point
    // and from every link's `to` — so an anchor in an area only a carry reaches
    // is judged too.
    let roots = match entry {
        Some(_) => crate::compiler::lethal::stands_at_roots(plan, world, entry),
        None => Vec::new(),
    };
    let standing = world.body_region(&roots);
    let mut binding = ReachFootprintBinding {
        standing: standing.len(),
        ..ReachFootprintBinding::default()
    };
    let mut first: Option<Failure> = None;
    let mut others: Vec<String> = Vec::new();
    for site in sites(plan) {
        binding.sites += 1;
        // One judgement, taken once, read by both rules — this check derives no
        // standable set, footing or walk of its own (spec-0062 §7).
        let (judged, due) = ReachJudgement::take_when_due(plan, world, &standing, &roots, &site);
        let (world, standing) = due.as_ref().map_or((world, &standing), |(w, s)| (w, s));
        binding.candidates += judged.candidates;
        binding.cells += judged.footprint.len();
        if judged.footing.is_empty() {
            // An empty volume is `DW0850`'s finding, stated in its own words at
            // the same site; saying it twice in two vocabularies helps nobody.
            continue;
        }
        let off = judged.off_floor();
        binding.off_floor += off.len();
        if off.is_empty() {
            continue;
        }
        if first.is_some() {
            // Named, never silently dropped. The failure channel carries one code
            // and one message, which is the compiler's contract; what a reader
            // must not lose is that the campaign has more than one of these, or
            // they fix the first and meet the second on the next build.
            others.push(site.objective_id.clone());
            continue;
        }
        let floors = crate::compiler::failure::cells_by_floor(&off);
        // The move, verified before it is printed and never a radius ABOVE the
        // authored one (spec-0062 §7.2): this rule's whole finding is that the
        // volume reaches too far, so a wider one cannot be its remedy. Where no
        // radius from 1 to the authored one answers, the remedy is the anchor's
        // placement — which is the move `DW0850` names and `remedy_reachability`
        // takes under that code.
        let footing = judged
            .footing
            .iter()
            .map(|c| format!("{c:?}"))
            .collect::<Vec<_>>()
            .join(", ");
        let move_to = smallest_answering_radius(world, standing, site.pos, site.radius)
            .map_or_else(
                || {
                    format!(
                        "No radius from 1 to {} answers here, so lowering it is not the move: \
                         move the anchor so the floor it stands on is the only one inside the \
                         volume, or join the floors INSIDE the volume with a way up. An anchor \
                         no radius can seat is `DW0850`'s finding and carries the same move.",
                        site.radius
                    )
                },
                |r| {
                    format!(
                        "Set `radius: {r}` — the smallest radius whose volume covers only floor \
                         a body arrives on, verified by taking this judgement again there — or \
                         move the anchor so that floor is the only one inside it."
                    )
                },
            );
        first = Some(Failure {
            code: DW_REACH_OFF_FLOOR,
            message: format!(
                "reach objective `{}` completes for any body whose hitbox meets {} at anchor \
                 `{}`, and {} standable cell(s) inside it stand on floor a body cannot walk to \
                 the anchor's own footing ({footing}) from without leaving that volume: {floors}. \
                 Vanilla adjudicates the selector against the whole body box, which rises {} \
                 blocks from the feet, so the volume reaches every floor within a course of it \
                 and a party standing on any of them completes this objective without arriving \
                 at the anchor, while every proof this build runs stays green. The commonest \
                 shape is a raised anchor over a room the party is already in: the beat fires \
                 during whatever they were doing down there and nobody ever climbs. A floor at \
                 the anchor's own height, walled off from it inside the volume, is the same \
                 defect laid flat. `reach` means arriving where the anchor is and the volume is \
                 a tolerance around that, so a tolerance that admits a place you cannot walk to \
                 the anchor from is not a tolerance. {move_to} Joining the two INSIDE the volume \
                 is the third answer and this rule passes it: a body on a stair, or on a walk, \
                 that the volume covers end to end is arriving.",
                site.objective_id,
                judged.vol.describe(),
                site.anchor_id,
                off.len(),
                delvewright_dsl::metrics::PLAYER_HEIGHT,
            ),
        });
    }
    if let Some(f) = first.as_mut()
        && !others.is_empty()
    {
        f.message.push_str(&format!(
            " This campaign has {} more reach objective(s) with the same defect, which this \
             channel can only name rather than describe: {}. Fixing the one above will not \
             clear them.",
            others.len(),
            others.join(", ")
        ));
    }
    (binding, first.map_or(Ok(()), Err))
}

#[cfg(test)]
mod landing_tests {
    use super::*;

    /// A carry onto a fixed point is judged by the vanilla test itself: a body
    /// set down one course under the volume reaches up into it and completes; a
    /// loop's landing, whose place in the cell is not fixed, completes only from
    /// inside.
    #[test]
    fn a_fixed_landing_reads_the_vanilla_test_and_a_loop_landing_the_certain_one() {
        let c = reach_completion([10, 67, 10], 1);
        // Inside.
        assert!(c.completes_on_landing([10, 67, 10], true));
        assert!(c.completes_on_landing([10, 67, 10], false));
        // Feet one course under the cube: the body's box rises into it.
        assert!(c.completes_on_landing([10, 65, 10], true));
        assert!(!c.completes_on_landing([10, 65, 10], false));
        // One column outside on x: a centred body does not touch it.
        assert!(!c.completes_on_landing([12, 67, 10], true));
        assert!(!c.completes_on_landing([12, 67, 10], false));
        // Two courses under: out of reach either way.
        assert!(!c.completes_on_landing([10, 64, 10], true));
    }

    /// An `approach` trigger's keep-out is the cells a body's feet can bring
    /// within `range` of the centred anchor, cell-exact: brute force over every
    /// cell near the anchor agrees with the boxes on each, and the bounding
    /// cube's corners — far outside the sphere — are not kept out of.
    #[test]
    fn an_approach_trigger_is_kept_out_of_by_its_sphere_not_its_cube() {
        let at = [85, 84, 242];
        let on = delvewright_dsl::TriggerOn::Approach { range: 8 };
        let boxes = trigger_keep_out("trigger/runs", &on, at);
        assert!(
            boxes
                .iter()
                .all(|k| k.is_trigger() && k.act == "trigger/runs")
        );
        let kept = |c: [i32; 3]| boxes.iter().any(|k| k.completion.contains_cell(c));
        let gap = |a: f64, b: f64, p: f64| (a - p).max(0.0).max(p - b);
        let mut inside = 0;
        for x in at[0] - 12..=at[0] + 12 {
            for y in at[1] - 12..=at[1] + 12 {
                for z in at[2] - 12..=at[2] + 12 {
                    let dx = gap(f64::from(x), f64::from(x + 1), 85.5);
                    let dy = gap(f64::from(y) - 1.0, f64::from(y) + 1.25, 84.0);
                    let dz = gap(f64::from(z), f64::from(z + 1), 242.5);
                    let near = dx * dx + dy * dy + dz * dz <= 64.0;
                    assert_eq!(kept([x, y, z]), near, "cell {:?}", [x, y, z]);
                    inside += usize::from(near);
                }
            }
        }
        assert!(inside > 0);
        // Eight columns east is in (its west face is 7.5 away), nine is not.
        assert!(kept([93, 84, 242]));
        assert!(!kept([94, 84, 242]));
        // The cube's corner is not the sphere's.
        assert!(!kept([92, 90, 249]));
        // Folded: fewer boxes than columns.
        assert!(
            boxes.len() < inside / 4,
            "{} boxes for {inside} cells",
            boxes.len()
        );
    }

    /// A `step` trigger is kept out of by its one cell; an act of the hand is
    /// no volume walked through.
    #[test]
    fn a_step_trigger_is_its_cell_and_a_hand_trigger_none() {
        let at = [3, 64, 5];
        let step = trigger_keep_out("trigger/plate", &delvewright_dsl::TriggerOn::Step, at);
        assert_eq!(step.len(), 1);
        assert_eq!(step[0].bounds(), (at, at));
        assert!(trigger_keep_out("trigger/lever", &delvewright_dsl::TriggerOn::Use, at).is_empty());
        assert_eq!(
            step[0].to_json(),
            serde_json::json!({"trigger": "trigger/plate", "lo": at, "hi": at})
        );
    }
}
