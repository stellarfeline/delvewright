//! The forced walk: the critical path, its steps and how it is built.

use super::*;

mod ancestors;
mod drive;
mod establish;
pub mod fights;
pub(crate) mod given;
mod mock;
pub mod perform;
mod pursuers;
mod region;
mod triggers;
mod wipe;

pub(in crate::compiler::plan) use ancestors::*;
pub use establish::{
    Drive, Granted, RUN_OUT_MARGIN_TICKS, Stage, completed_objectives, drives_of_path, establish,
    run_out, stages, trigger_drive,
};
pub use mock::mock_function;
pub(crate) use mock::path_mocks;
pub use pursuers::{DW_DESPAWN_BEFORE_ARRIVAL, DespawnBinding, FreeBodyKey, Pursuer, made_key};
pub(crate) use pursuers::{
    check_courses_started, check_despawns_follow_arrivals, check_outrun_loose,
    check_ridden_vehicles_stand, free_bodies_by_step, pursuers_by_step, walk_modes,
};
pub use region::*;
pub(crate) use triggers::*;

/// How far from a `step` trigger's cell a standing body can fire it: a body's
/// hitbox reaches 0.3 past its own cell, so a body standing in any of the eight
/// horizontal neighbours can lean into the plate's cell, and the farthest of
/// them (a corner) is sqrt(2) away.
pub const STEP_REACH: f64 = 1.5;

/// A critical-path step (mirrors the amended `critical-path.json` shape).
///
/// Every step that stands for a DSL objective carries that objective's id
/// (`objective_id`, exported as the step's `objective` field). It is the step's
/// **proof obligation**: the harness passes the step only when the anchored
/// completion marker for exactly this objective arrives ([`marker_line`]). Without
/// it a step could only be checked positionally — arriving somewhere is not
/// completing anything — which is how a run once passed 22/22 on a path whose
/// campaign had in fact completed at step 12.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub enum Step {
    /// Select a class by chatting `command`.
    SelectClass {
        /// Class id.
        class_id: String,
        /// The chat command the bot sends.
        command: String,
    },
    /// Talk to an NPC; `command` fires the option the step takes — the one
    /// completing `objective_id`, or, for a story world's **choice**
    /// (`flow::StoryCtx::choices`), an option that completes no objective and
    /// is proven by the flags it sets.
    TalkTo {
        /// The `obj/<id>` this step proves complete; `None` for a choice.
        objective_id: Option<String>,
        /// NPC id.
        npc_id: String,
        /// Absolute NPC position.
        pos: [i32; 3],
        /// The chat command the bot sends.
        command: String,
        /// The buttons pressed before `command`, in order, from the node the
        /// right-click opens to the node that offers it ([`NpcPlan::hops`]);
        /// empty when the click opens that node itself.
        via: Vec<String>,
        /// A choice's proof: the scoreboard terms of the flags its option sets,
        /// each held once it is taken. Empty for an objective's talk.
        sets: Vec<GateTerm>,
    },
    /// Walk into the objective's completion volume at `pos`.
    Reach {
        /// The `obj/<id>` this step proves complete.
        objective_id: String,
        /// Anchor id.
        anchor_id: String,
        /// Absolute anchor position.
        pos: [i32; 3],
        /// Completion radius, as authored.
        radius: u32,
        /// The volume the datapack adjudicates in ([`reach_completion`]) — the
        /// same value the tick line is formatted from, carried here so the harness
        /// navigates into the server's region instead of re-deriving one.
        completion: ReachCompletion,
    },
    /// Slay a wave: goto `pos` (the wave anchor), attack entities tagged `tag`
    /// until the marker channel reports completion (v0.3).
    Kill {
        /// The `obj/<id>` this step proves complete.
        objective_id: String,
        /// Wave id (`wave/…`).
        wave_id: String,
        /// Absolute wave-anchor position.
        pos: [i32; 3],
        /// Entity tag on the wave's mobs (`dw_wave_<wave>`).
        tag: String,
        /// Total mob count.
        count: i32,
    },
    /// Collect `count` of `item` from a chest at `pos` (v0.3) — or, when
    /// `dropped` is set, off the ground where that wave died (DSL v0.9).
    Collect {
        /// The `obj/<id>` this step proves complete.
        objective_id: String,
        /// Vanilla item id.
        item: String,
        /// Required count.
        count: i32,
        /// Absolute chest-anchor position — or, for a dropped collect, the wave
        /// anchor whose floor the item lands on.
        pos: [i32; 3],
        /// The wave whose declared drop provides the item (DSL v0.9), when the
        /// objective is drop-gated. There is no container at `pos`: the harness
        /// walks the fight's ground and waits for the pickup instead of opening
        /// a block that is not there.
        dropped: Option<String>,
        /// The world supplies the item (DSL v0.81): there is nothing at
        /// `pos` to open, and the harness hands the party the item by command
        /// there, standing in for the vanilla act a player performs.
        gathered: bool,
    },
    /// Interact at `pos`: goto, then chat `command` (the same `/trigger` the
    /// interaction advancement fires). `requires_item` gates completion (v0.3).
    Interact {
        /// The `obj/<id>` this step proves complete.
        objective_id: String,
        /// Interact anchor id.
        anchor_id: String,
        /// Absolute interact-anchor position.
        pos: [i32; 3],
        /// The chat command the bot sends.
        command: String,
        /// Item required in inventory, if any.
        requires_item: Option<String>,
        /// **The vanilla block the act uses** (spec-0093 §6.5): the objective's
        /// `prop` when it is a lever or a button, which the bot right-clicks
        /// instead of chatting `command`. `None` = the hitbox and the chat.
        block: Option<String>,
        /// **The area the use is taken over** (an `interact`'s `region`), as
        /// its inclusive corners: the act is done from anywhere within the
        /// entity reach of it, and its click is the one `nav::area_click`
        /// proves. `None` for a press of one block.
        area: Option<([i32; 3], [i32; 3])>,
    },
    /// Perform an environment trigger the path depends on: do to its target
    /// what a player does — strike it, use it, walk within `range` of it, or
    /// strike the NPC it watches — and wait for its fired marker — [`marker_line`] with the
    /// trigger's own `trigger/<kebab>` id as the token.
    ///
    /// The one step that proves no objective and still stands somewhere. It
    /// exists because a trigger's effects can open the way on (`open-gate`,
    /// `clear-region`, `open-way`) or set a flag a later step reads, and nothing
    /// on the quest DAG makes anybody fire it: a path without this step is a walk
    /// whose proof credited a door nobody opened.
    Trigger {
        /// The `trigger/<id>` performed.
        trigger_id: String,
        /// The event, as its kebab tag (`strike` / `use` / `approach` /
        /// `strike-npc` / `strike-assembly`) — what the harness does.
        #[serde(deserialize_with = "crate::compiler::check::statics::str")]
        on: crate::compiler::check::statics::Name,
        /// The watched anchor (absent for `strike-npc` and `strike-assembly`).
        anchor_id: Option<String>,
        /// The watched NPC (`strike-npc` only).
        npc_id: Option<String>,
        /// The struck assembly (`strike-assembly` only, spec-0082).
        assembly_id: Option<String>,
        /// The cell the target stands on: the anchor, the NPC's body at this
        /// beat, or an assembly's mark.
        pos: [i32; 3],
        /// An `approach` trigger's radius; `None` for a click.
        range: Option<u32>,
        /// **Where the party stands to perform a link** (spec-0083 §3.2): a cell
        /// inside the link's `from` volume the act reaches the body from. `Some`
        /// exactly when performing this trigger carries the party — the step's
        /// `transport` marker is then the link's `to`. `None` for every trigger
        /// the path performs for its openings or its flags alone.
        stand: Option<[i32; 3]>,
        /// The press is made from where the path left the party, `stand`, and
        /// nobody walks to it ([`crate::compiler::plan::LinkTakes::held`]).
        held: bool,
        /// **The vanilla block the act uses** (spec-0093 §6.5): the trigger's
        /// `prop` when it is a lever or a button, which the bot right-clicks
        /// instead of a hitbox. `None` = the hitbox.
        block: Option<String>,
        /// **The item a `use-item` trigger holds in use** (spec-0134 §3);
        /// `None` for every other kind.
        item: Option<String>,
    },
    /// **Exercise a loop** (spec-0086 §5.2): walk to `pos` on the approach, cross
    /// the slab at `cross`, be moved by exactly `offset`, and repeat `times`
    /// times. Spliced in front of the first step whose leg crosses a holding
    /// slab; the party goes on from `transport`, the landing, where every
    /// crossing puts it down.
    Loop {
        /// The `loop/<id>` exercised.
        loop_id: String,
        /// A standable cell on the approach, inside the span, on the route.
        pos: [i32; 3],
        /// The slab cell the route passes through.
        cross: [i32; 3],
        /// The loop's offset `d`.
        offset: [i32; 3],
        /// How many crossings the step makes.
        times: u32,
        /// `cross + offset`: where every crossing lands the body.
        transport: [i32; 3],
    },
    /// Perform an elective act no step kind drives by running the engine's own
    /// function for its bundle (spec-0108 §6.5), asserting the scoreboard terms
    /// it changes before and after. Proves no objective and stands nowhere.
    Mock {
        /// The act performed — a shop offer, a trap, a shortcut, a fight's
        /// `on_kill`, a disarm (`flow::story` act ids).
        act: String,
        /// Its kind, as the story model names it (`shop-offer`, `trap`, …).
        kind: String,
        /// The function its bundle is lowered into, bare (no namespace).
        function: String,
        /// The terms that hold in front of the act and are what it changes.
        before: Vec<GateTerm>,
        /// The same terms as the act leaves them.
        after: Vec<GateTerm>,
    },
    /// **Let a limited objective lapse** (spec-0133 §8): walk to `pos`, perform
    /// nothing, and pass on the objective's `[dw:expired …]` marker. Stands
    /// where the objective's own step stands in the order, in a story world
    /// that expires it.
    Expire {
        /// The `obj/<id>` this step lets expire.
        objective_id: String,
        /// The most ticks the harness waits for the marker: the window, a
        /// ceiling on what is left of it when the step begins.
        wait_ticks: u32,
        /// Where the party waits: the cell the party already stands on, as the
        /// path left it ([`Self::stand`] once the route proof has refined it).
        pos: [i32; 3],
        /// Volumes a body waiting here must stay out of: the objective's own
        /// completion volume, when it has one.
        avoid: Vec<crate::compiler::reach::KeepOut>,
        /// For a `kill`: the wave's anchor and the range its bodies notice a
        /// player from, which the wait stands outside.
        aggro: Option<([i32; 3], f64)>,
        /// The `vehicle/<id>` the party sits in while it waits — a lapse
        /// after an act from the seat (spec-0135 §5), as the route proof
        /// found it ([`LinkTakes::aboard`]); `None` for a wait on foot.
        aboard: Option<String>,
    },
    /// **Ride a vehicle on a leg its objective declares ridden** (spec-0135 §4, §6):
    /// walk to `pos` (the boarding cell), mount the vehicle, be carried along
    /// `medium`, leave and stand at `transport` (the leaving cell). Spliced in
    /// front of the step whose leg it carries. A ride that `stays` ends aboard
    /// at its last medium cell (`transport`), and the step after it is done
    /// from the seat; a ride that does not `board` starts aboard at `pos`, the
    /// cell the last ride stayed at (spec-0135 §5).
    Ride {
        /// The `vehicle/<id>` ridden.
        vehicle_id: String,
        /// Its kind token (`boat`, `minecart`, `mount`).
        #[serde(deserialize_with = "crate::compiler::check::statics::str")]
        kind: crate::compiler::check::statics::Name,
        /// The boarding cell.
        pos: [i32; 3],
        /// The medium cells ridden, the seat first.
        medium: Vec<[i32; 3]>,
        /// The rate the harness drives at, blocks a second.
        rate: f64,
        /// The leaving cell, where the party goes on from.
        transport: [i32; 3],
        /// The item a rider holds to steer, where the kind needs one.
        steering_item: Option<String>,
        /// The cells the vehicle's body stands in at its mark: the walk to
        /// the boarding cell goes round them.
        body: Vec<[i32; 3]>,
        /// The party walks to `pos` and mounts; `false` when it is aboard
        /// already.
        boards: bool,
        /// The party stays aboard at the ride's end and does the next step's
        /// act from the seat.
        stays: bool,
    },
    /// **Wait for a condition** (spec-0145 §5.2, §5.3): walk to a cell of
    /// the box its `place` atoms share, where it has one, hold its items, and
    /// wait for the marker of what it brings about — a `when` objective's
    /// completion, or the firing of a `when` trigger the path performs as an
    /// act. The harness performs no game logic: the condition tick completes
    /// the objective or fires the trigger.
    When {
        /// What the step waits for.
        of: WhenOf,
        /// The box its `place` atoms share, inclusive corners; `None` for a
        /// condition with no `place` atom, which has no leg.
        place: Option<([i32; 3], [i32; 3])>,
        /// The critical position: the box's centre column at its floor, which
        /// the build replaces by the standable cell it proves the party
        /// reaches ([`crate::compiler::nav::fix_stances`]).
        pos: Option<[i32; 3]>,
        /// The items its `holding` atoms name, namespaced: what the party holds.
        items: Vec<String>,
        /// The one of them a clause reads in the main hand, where one does:
        /// what the party holds in the hand.
        hand: Option<String>,
        /// **Each block the party sets for it** (spec-0148 §7.2), in clause
        /// order: an entry atom whose value an act attains — a use, a shot,
        /// or a touch the stand's box takes in. An atom that holds as the cell
        /// is assembled owes no row.
        sets: Vec<EntrySet>,
    },
    /// **The party falls and comes back** (spec-0153 §2): the `wipe` trigger a
    /// story world performs. The harness kills every body of the run, lets each
    /// respawn and passes on the trigger's marker.
    Wipe {
        /// The `trigger/<id>` it performs.
        trigger_id: String,
        /// The cell the party comes back on ([`wipe::wipe_seats`]).
        seat: [i32; 3],
    },
    /// Assert a scoreboard objective value.
    AssertComplete {
        /// The objective (`dw.campaign`).
        objective: String,
        /// Expected value.
        value: i32,
    },
}

/// **One block a `when` step sets** (spec-0148 §7.2): the cell, the block,
/// the input the party makes there, the property and the value it sets, and
/// how the value holds. A `use` or a `shot` is made from a stance the build
/// fixes ([`EntrySet::stance_key`]); a `touch` is made by standing in the
/// step's place, which the cell's box is part of.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EntrySet {
    /// The anchor the clause names.
    pub anchor: String,
    /// The block's cell.
    pub cell: [i32; 3],
    /// The block id, namespaced.
    pub block: String,
    /// The input the party makes.
    pub input: delvewright_dsl::blockshape::PlayerInput,
    /// The property set.
    pub property: String,
    /// The value it is set to.
    pub value: String,
    /// How the value holds.
    pub hold: delvewright_dsl::blockshape::Hold,
}

impl EntrySet {
    /// The key a row's stance is fixed under in [`Plan::act_stances`]: the
    /// step's own id and the row's index.
    pub fn stance_key(of: &WhenOf, k: usize) -> String {
        format!("{}#set-{k}", of.id())
    }

    /// Whether the value holds only for a stated number of ticks.
    pub fn lapses(&self) -> bool {
        matches!(self.hold, delvewright_dsl::blockshape::Hold::Lapses(_))
    }
}

/// **What a `when` step waits for** (spec-0145 §5.2, §5.3): one objective
/// it proves complete, or one trigger it performs.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum WhenOf {
    /// A `when` objective, `obj/<id>`.
    Objective(String),
    /// A `when` trigger the path performs as an ambient act, `trigger/<id>`.
    Trigger(String),
}

impl WhenOf {
    /// The id it names.
    pub fn id(&self) -> &str {
        match self {
            WhenOf::Objective(id) | WhenOf::Trigger(id) => id.as_str(),
        }
    }
}

impl Step {
    /// The `obj/<id>` this step proves, when it stands for a DSL objective.
    ///
    /// `None` for the two path-frame steps (`select-class`, `assert-complete`),
    /// which prove no objective of their own.
    pub fn objective(&self) -> Option<&str> {
        match self {
            Step::TalkTo { objective_id, .. } => objective_id.as_deref(),
            Step::Reach { objective_id, .. }
            | Step::Kill { objective_id, .. }
            | Step::Collect { objective_id, .. }
            | Step::Interact { objective_id, .. }
            | Step::Expire { objective_id, .. } => Some(objective_id.as_str()),
            Step::When {
                of: WhenOf::Objective(id),
                ..
            } => Some(id.as_str()),
            Step::When { .. } => None,
            Step::SelectClass { .. }
            | Step::AssertComplete { .. }
            | Step::Trigger { .. }
            | Step::Wipe { .. }
            | Step::Mock { .. }
            | Step::Ride { .. }
            | Step::Loop { .. } => None,
        }
    }

    /// The absolute cell this step names, when it names one.
    ///
    /// `None` for the two path-frame steps, which stand nowhere: a class is
    /// chosen from wherever the party is, and the completion assertion is a
    /// scoreboard read — nor for a `wipe`, which befalls the party wherever it
    /// stands and leaves it on the step's transport. Every other step is a place the party is required to be,
    /// which is what makes this the cell a world proof can hold against the
    /// ground it put there.
    pub fn pos(&self) -> Option<[i32; 3]> {
        match self {
            Step::TalkTo { pos, .. }
            | Step::Reach { pos, .. }
            | Step::Kill { pos, .. }
            | Step::Collect { pos, .. }
            | Step::Interact { pos, .. }
            | Step::Trigger { pos, .. }
            | Step::Expire { pos, .. }
            | Step::Ride { pos, .. }
            | Step::Loop { pos, .. } => Some(*pos),
            Step::When { pos, .. } => *pos,
            Step::SelectClass { .. }
            | Step::AssertComplete { .. }
            | Step::Wipe { .. }
            | Step::Mock { .. } => None,
        }
    }

    /// The `trigger/<id>` this step performs, when it is a trigger step — a
    /// press, a step, an approach, a `wipe` — or a `when` step that performs a
    /// `when` trigger (spec-0145 §5.3).
    pub fn trigger(&self) -> Option<&str> {
        match self {
            Step::Trigger { trigger_id, .. } | Step::Wipe { trigger_id, .. } => {
                Some(trigger_id.as_str())
            }
            Step::When {
                of: WhenOf::Trigger(id),
                ..
            } => Some(id.as_str()),
            _ => None,
        }
    }

    /// **Whether a body standing in `cell` can complete this step** without
    /// walking further, for a step that is no press: inside a `reach`'s
    /// completion volume; within interaction reach of the NPC for a talk
    /// ([`crate::compiler::crosshair::INTERACTION_REACH`]), or of a chest a
    /// `collect` opens ([`crate::compiler::crosshair::BLOCK_INTERACTION_REACH`]);
    /// within a gathered item's interaction reach of its anchor; within an
    /// `approach` trigger's range; within [`STEP_REACH`] of a plate. Measured
    /// from the feet cell to the step's cell. A press — an `interact`, a
    /// click trigger, a `collect` got by a use on a body — is answered by the
    /// click question alone ([`crate::compiler::click::PressReach`], which
    /// every reader asks): here an `interact` and a click trigger complete
    /// from nowhere. `false` for a step whose party ends wherever the act
    /// takes it — a fight, a drop pickup, a loop — and for the two path-frame
    /// steps: no cell is known to complete them.
    pub fn completes_from(&self, cell: [i32; 3]) -> bool {
        use crate::compiler::crosshair::{BLOCK_INTERACTION_REACH, INTERACTION_REACH};
        let within = |pos: [i32; 3], r: f64| {
            let d2: i64 = (0..3).map(|i| i64::from(cell[i] - pos[i]).pow(2)).sum();
            (d2 as f64) <= r * r
        };
        match self {
            Step::Reach { completion, .. } => completion.contains_cell(cell),
            Step::TalkTo { pos, .. } => within(*pos, INTERACTION_REACH),
            Step::Interact { .. } => false,
            Step::Collect {
                pos,
                dropped: None,
                gathered: true,
                ..
            } => within(*pos, INTERACTION_REACH),
            Step::Collect {
                pos, dropped: None, ..
            } => within(*pos, BLOCK_INTERACTION_REACH),
            Step::Trigger {
                pos,
                on,
                range,
                block,
                ..
            } => match (*on, range) {
                ("approach" | "use-item", Some(r)) => within(*pos, f64::from(*r)),
                ("step", _) => within(*pos, STEP_REACH),
                // A click: the click question's alone.
                (
                    "strike" | "use" | "strike-npc" | "strike-assembly" | "strike-actor"
                    | "use-actor",
                    _,
                ) => false,
                _ if block.is_some() => within(*pos, BLOCK_INTERACTION_REACH),
                _ => within(*pos, INTERACTION_REACH),
            },
            // A `when` completes from a cell inside the box its places share;
            // an objective with no place, from wherever the party stands. A
            // trigger with no place is performed by its census, put in by
            // command: no cell is known to complete it, as for an act the
            // party ends wherever.
            Step::When {
                place: Some((lo, hi)),
                ..
            } => (0..3).all(|i| lo[i] <= cell[i] && cell[i] <= hi[i]),
            Step::When { of, .. } => matches!(of, WhenOf::Objective(_)),
            Step::Collect {
                dropped: Some(_), ..
            }
            | Step::Kill { .. }
            | Step::Loop { .. }
            | Step::Ride { .. }
            // A lapse completes nothing, wherever the party stands.
            | Step::Expire { .. }
            | Step::SelectClass { .. }
            | Step::Wipe { .. }
            | Step::Mock { .. }
            | Step::AssertComplete { .. } => false,
        }
    }

    /// The cell the party stands on to perform a **link** (spec-0083 §3.2) —
    /// `Some` exactly when performing this step carries the party.
    pub fn stand(&self) -> Option<[i32; 3]> {
        match self {
            Step::Trigger { stand, .. } => *stand,
            _ => None,
        }
    }
}

/// The indices of the `ride` steps of `steps` (spec-0135 §4): path acts whose
/// arrival takes what precedes the objective each carries the party toward
/// ([`compute_strict_ancestor_steps`]).
pub(in crate::compiler::plan) fn ride_steps(steps: &[Step]) -> Vec<usize> {
    steps
        .iter()
        .enumerate()
        .filter(|(_, s)| matches!(s, Step::Ride { .. }))
        .map(|(i, _)| i)
        .collect()
}

/// The `ride` step a ride the route proof took splices into the path
/// (spec-0135 §4, §6).
fn ride_step(
    v: &crate::compiler::nav::vehicle::VehiclePlan,
    r: &crate::compiler::nav::vehicle::RideTake,
) -> Step {
    Step::Ride {
        vehicle_id: v.id.clone(),
        kind: v.kind.token(),
        pos: r.board,
        medium: r.medium.clone(),
        rate: v.rate(),
        transport: r.leave,
        steering_item: v.steering_item.clone(),
        body: v.body_cells().into_iter().collect(),
        boards: r.boards,
        stays: r.stays,
    }
}

/// **Does the carry that ends step `i - 1` complete step `i`?** — the reach a
/// landing puts the party inside.
///
/// A carried step's `transport` is where the party is put down before step `i`
/// begins: a crossing's entry point, a link's `to`, a loop's landing. When step
/// `i` is a `reach` whose completion volume holds that landing, the server
/// completes the objective on arrival, during step `i - 1`, and nothing is left
/// for step `i` to walk. A sealed room reached only by a ferry is the shape: its
/// beat stands where the ferry lands. The path keeps the step (every proof and
/// every step index reads it), and the export says it completes on the landing,
/// so the bot asserts the objective there instead of finding the delve finished
/// one step early. `walked` and `transports` are one path's aligned vectors —
/// the exported path's or a branch's.
pub fn completed_on_landing(walked: &[Step], transports: &[Option<[i32; 3]>], i: usize) -> bool {
    let Some(Step::Reach { completion, .. }) = walked.get(i) else {
        return false;
    };
    let Some(prev) = i.checked_sub(1) else {
        return false;
    };
    let (Some(carrier), Some(Some(landing))) = (walked.get(prev), transports.get(prev)) else {
        return false;
    };
    // A loop moves the body by an offset from wherever it crossed; every other
    // carry puts it on a fixed point.
    let exact = !matches!(carrier, Step::Loop { .. });
    completion.completes_on_landing(*landing, exact)
}

/// **The buttons a talk presses before its own** (`Step::TalkTo::via`): the
/// walk ([`NpcPlan::hops`]) from the node a right-click opens at path step
/// `si` ([`crate::compiler::cast::scene_node`], over the quests begun before
/// that step and the quest it plays) to the node offering option `n`. Empty
/// when the click opens that node, and when no walk reaches it: the bot then
/// finds the option missing from the dialog it is shown, and says so.
#[allow(clippy::too_many_arguments)]
fn talk_via(
    campaign: &Campaign,
    npc: &NpcPlan,
    n: i32,
    qid: &str,
    begun: &BTreeSet<String>,
    journal: &[crate::compiler::flow::JournalStep],
    si: usize,
    flags: &BTreeSet<String>,
) -> Vec<String> {
    let Some(target) = npc
        .options
        .iter()
        .find(|o| o.n == n)
        .map(|o| o.node_id.as_str())
    else {
        return Vec::new();
    };
    let later: BTreeSet<&str> = journal
        .iter()
        .skip(si)
        .flat_map(|j| j.opened.iter().map(String::as_str))
        .collect();
    let begun_now = |q: &str| q == qid || (begun.contains(q) && !later.contains(q));
    let casts = crate::compiler::cast::npc_casts(campaign);
    let Some(opened) =
        crate::compiler::cast::scene_node(casts.get(&npc.npc_id), &npc.root, begun_now, flags)
    else {
        return Vec::new();
    };
    npc.hops(&opened, target, flags)
        .unwrap_or_default()
        .into_iter()
        .map(|h| format!("/trigger {} set {h}", npc.trigger_objective))
        .collect()
}

/// **The choices a story world's path takes in front of path step `si`**
/// (`flow::StoryCtx::choices`): one `talk-to` per option, with no objective,
/// standing where the cast ledger stations the NPC for this beat, read with the
/// flags held before the choice is made — a choice may move its speaker.
#[allow(clippy::too_many_arguments)]
fn choices_before(
    campaign: &Campaign,
    anchors: &AnchorTable,
    npcs: &[NpcPlan],
    path: &crate::compiler::flow::Playthrough,
    si: usize,
    area: &str,
    begun: &BTreeSet<String>,
    journal: &[crate::compiler::flow::JournalStep],
    short: &mut ShortSink,
) -> Result<Vec<Step>, PlanError> {
    let Some(ctx) = &path.story else {
        return Ok(Vec::new());
    };
    let due: Vec<&crate::compiler::flow::PathChoice> = ctx
        .choices
        .iter()
        .filter(|(i, _)| *i == si)
        .map(|(_, c)| c)
        .collect();
    if due.is_empty() {
        return Ok(Vec::new());
    }
    let held: BTreeSet<String> = match si.checked_sub(1).and_then(|p| journal.get(p)) {
        Some(prev) => prev.flags_after.clone(),
        None => {
            let mut f = journal
                .get(si)
                .map(|j| j.flags_before.clone())
                .unwrap_or_default();
            for c in &due {
                for x in &c.sets {
                    f.remove(x);
                }
            }
            f
        }
    };
    let qid = path.steps[si].quest.as_str();
    let mut out = Vec::new();
    for c in due {
        let npc_plan = npcs.iter().find(|n| n.npc_id == c.npc).ok_or_else(|| {
            PlanError::new(
                DW_BUILD,
                format!(
                    "internal invariant violation: a story world's choice speaks to npc \
                         `{}` with no build-time plan. This is a compiler bug; stop and escalate",
                    c.npc
                ),
            )
        })?;
        let Some((_, pos)) =
            triggers::npc_beat_cell(campaign, anchors, &c.npc, qid, area, begun, &held)
        else {
            // Derived past: the path takes no step for a choice with no
            // body to take it from.
            short.push(PlanShort::new(
                crate::compiler::flow::DW_PATH_INCOHERENT,
                format!(
                    "a story world's path takes option #{} of `{}` in front of its step for \
                     `{}`, and the cast ledger stations no body for `{}` there to take it from",
                    c.n, c.npc, path.steps[si].objective, c.npc
                ),
            ));
            continue;
        };
        let trigger = &npc_plan.trigger_objective;
        let n = i32::try_from(c.n).unwrap_or(0);
        out.push(Step::TalkTo {
            objective_id: None,
            npc_id: c.npc.clone(),
            pos,
            command: format!("/trigger {trigger} set {}", c.n),
            via: talk_via(campaign, npc_plan, n, qid, begun, journal, si, &held),
            sets: c
                .sets
                .iter()
                .map(|f| GateTerm {
                    objective: flag_score(f),
                    party: true,
                    min: Some(1),
                    max: Some(1),
                    negate: false,
                })
                .collect(),
        });
    }
    Ok(out)
}

/// Version of the `critical-path.json` **contract** (its `format_version` field),
/// independent of the campaign's DSL version: the DSL describes the delve, this
/// describes what the harness is told about proving it.
///
/// * `1` — the pre-oracle shape (never written; a file with no `format_version`).
///   Steps carried no objective id, so the harness could only check position and a
///   single unanchored campaign-completion substring — a step could pass without
///   its objective completing.
/// * `2` — every objective-bearing step carries `objective`, and completion is
///   proved by the anchored per-objective marker channel ([`marker_line`]).
/// * `3` — a `reach` step carries `completion`, the volume the datapack
///   adjudicates in ([`ReachCompletion`]). The harness derives its walk goal from
///   that and no longer from the authored `radius`, which the datapack had
///   stopped reading at DSL v0.3 without telling anyone. The field is required in
///   both directions, which is what makes this a format change rather than an
///   addition: a format-2 artifact cannot tell a current bot where the objective
///   completes, and a format-2 bot would refuse the new key outright.
/// * `4` — the path carries `non_combatants`, the delve's own statement of which
///   entity kinds are never a combat target ([`crate::compiler::combat::non_combatants`]).
///   A format change rather than an addition for the same reason as `3`: a bot
///   handed a path without it would have to fall back to a literal set of entity
///   names, which is the compiler's knowledge written down where it cannot be
///   right.
/// * `5` — two additions, one format: a `collect` that takes from an item
///   frame or an armour stand (spec-0111) carries `holder: {kind, slot,
///   click_height, stance}`: which act takes the item (a hit on a frame, a
///   click at `click_height` on a stand), which slot it is in, and a cell the
///   stance pass proved in reach and in sight; and a step may carry
///   `keep_out`, the completion volumes of the objectives armed while it is
///   performed and not yet due, a non-carrying `trigger` may name the `stand`
///   outside them it is performed from, and a `mock` step performs an act no
///   step kind drives by the engine's own bundle function (spec-0108 §6.5). A
///   format change for `4`'s reason: a format-4 bot would have to guess a
///   holder's act, would walk into an armed volume, and would refuse a `mock`
///   step it cannot perform.
/// * `6` — every step carries `pursuers` (spec-0132 §5.3): the `outrun` bodies
///   loose while it is walked, each with its kind, its census function and its
///   entrance window ([`Pursuer`]), empty for a step walked beside none. The
///   key is required in both directions: a path that cannot say whether a step
///   is pursued cannot be walked under the pursuit rule, and a bot that guessed
///   would be the compiler's knowledge written where it cannot be right.
///
/// * `7` — a step may be `expire` (spec-0133 §8): `{objective, wait_ticks,
///   stand, pos}` — walk to `stand`, perform nothing, and pass on the
///   objective's anchored `[dw:expired …]` marker within `wait_ticks` and the
///   ordinary grace. `pos` is the critical position the path left the party
///   on, where the proven leg into the step ends: the walk to `stand` is not
///   that leg, so the leg is consumed unwalked. A format change for `6`'s reason: a format-6 bot handed one would
///   refuse a step kind it does not know, and one that guessed would perform
///   the act the step is there to let lapse.
///
/// * `8` — a step gated on a counted datum carries `census` (spec-0134 §1):
///   `[{state, objective, select, region, count}]`, the bodies the harness
///   teleports into the box before the step and the count it reads back; a
///   `shot` trigger step carries `stand`, the cell the compiler proved sees the
///   target. A format change for `7`'s reason: a format-7 bot handed a census
///   step would wait on a count no body of its making raises.
///
/// * `9` — a step may be `ride` (spec-0135 §6): `{vehicle, kind, board,
///   medium, rate, leave, body, boards, stays, steering_item?}` — walk to
///   `board`, mount, be carried along `medium`, leave and stand at `leave`;
///   a ride that does not `board` starts aboard at `board`, and one that
///   `stays` ends aboard at `leave`, the last medium cell, where the next
///   step's act is done from the seat (spec-0135 §5). A format change for
///   `7`'s reason: an older bot handed one would refuse the kind.
///
/// * `10` — a step may be `choose`: `{npc, pos, command, sets}` — a story
///   world's dialogue option that completes no objective (`flow::StoryCtx::choices`),
///   walked to as a `talk-to` and passed on the flags it sets. A format change
///   for `7`'s reason: an older bot handed one would refuse the kind.
///
/// * `11` — two additions, one format: a `keep_out` row may name the
///   `trigger` whose volume it is, a trigger a story world leaves open and
///   never fires; and an `expire` step waited out aboard, after an act from
///   the seat, carries `aboard`, the vehicle the party sits in, and its
///   `stand` is that seat (spec-0135 §5). A format change for `4`'s reason: a
///   format-10 bot would refuse the key, and one that ignored `aboard` would
///   walk from a seat no walk starts from.
///
/// * `12` — a `census` row the harness places by teleport carries `cells`,
///   one standable cell of the box per body it places, no two rows of a step
///   sharing one (spec-0134 §1). A format change for `4`'s reason: a format-11
///   bot would refuse the key, and one that ignored it would put every body on
///   the box's centre course — inside a block, or onto one another.
///
/// * `13` — a `kill` step may carry `unattended`: the world-writing triggers
///   this path never performs that a body other than the party may fire while
///   the fight is taken ([`PathFiring::unattended`]). The die-retry trial at
///   such a fight holds still every body a census may count among the fight's
///   (the `story_bodies` rows naming its wave): the party away, the fight's own
///   bodies may fire one, and the run would leave the world it is judged
///   against. A format change for `4`'s reason: a format-12 bot would refuse
///   the key, and one that ignored it would die there and judge a world the
///   run left.
///
/// * `14` — the path carries `story_bodies`
///   ([`crate::compiler::combat::story_bodies_json`]): the bodies whose death
///   the story reads — a wave's or an actor's `on_kill`, a census that counts
///   it, every actor — each as the selector the harness asks the server about
///   a body with. No act of the harness kills or harms one outside the path's
///   own `kill` of its wave. A format change for `4`'s reason: a format-13 bot
///   would refuse the key, and one that ignored it would stage a story body
///   away and decide the outcome the path is proving.
///
/// * `15` — a `collect` step carries `gathered: true` when the world supplies
///   its item (DSL v0.81): nothing stands at `pos` to open, and the harness
///   hands the party the item by command there. A format change for `4`'s
///   reason: a format-14 bot would refuse the key, and one that ignored it
///   would open a chest that is not there.
///
/// * `16` — an `interact` step over an area (its `region`) carries `stand`,
///   the stance the build proved clicks the area, and `area`: the cell of its
///   top face and the point aimed at, and the tiles a click may land on, each
///   the one press. The harness walks to `stand` and right-clicks the tile.
///   A format change for `4`'s reason: a format-15 bot would refuse the keys,
///   and one that ignored them would look for one box at the anchor.
///
/// * `17` — a gathered `collect` step whose item a use on a body yields
///   carries `use: {item, on}` ([`crate::compiler::bodies::use_yielding`]):
///   the harness holds `item` and right-clicks a body of kind `on` it acquires
///   by the crosshair ray, instead of being handed the item. A format change
///   for `4`'s reason: a format-16 bot would refuse the key, and one that
///   ignored it would hand itself an item a player must earn by the act.
///
/// * `18` — a step whose objective runs a race's course carries
///   `race_wait_ticks` (spec-0139 §3–§4, `emit::manifest::race_wait_ticks`):
///   how long after its act the objective may wait for the race to be over —
///   the race's grace, or the longest walk of a listed racer. The harness
///   waits that long beyond its ordinary completion wait. A format change for
///   `4`'s reason: a format-17 bot would refuse the key, and one that ignored
///   it would give a race that ends by its grace a fixed wait no longer than
///   the grace.
///
/// * `19` — a step may be `when` (spec-0145 §5.2): `{objective, items, hand,
///   pos?, stand?, place?}` — walk to `stand`, the cell the build proved the
///   party reaches inside `place` (the box the condition's places share),
///   where it names one; hold `items`, `hand` in the main hand; wait for the
///   objective's marker. Its `census` rows are its `story` terms'. A format
///   change for `7`'s reason: an older bot handed one would refuse the kind.
///
/// * `20` — a `when` step names exactly one of `objective` and `trigger`
///   (spec-0145 §5.3): a `when` trigger the path performs as an act is waited
///   on by its own fired marker, and a body entering a counted box is such a
///   trigger over its datum — `body-enters` is no trigger kind. A format-19
///   bot would refuse the key.
///
/// * `21` — a step may be `play` (spec-0147 §9), in front of the `when` step
///   it is for: `{play, premise, for, given, within, transport, steps, then,
///   grant}` — the play the party performs there, every stance and target of
///   its steps resolved, and the grant the harness applies whole until it can
///   perform one. A format-20 bot would refuse the kind.
///
/// * `22` — a `when` step carries `sets` (spec-0148 §7.2): each block the
///   party sets for its condition, in order — `{cell, block, input,
///   property, value, hold, stand?}` — then the cell to stand in. The
///   harness makes each `use` and `shot` from its `stand` before it goes to
///   the step's own, and a value that `lapses` from the step's own stand; a
///   `touch` is the stand. A format-21 bot would refuse the key.
///
/// * `23` — the `perform` step (spec-0150 §3, [`perform`]): `{of, given,
///   steps, passes, tries}`, each of `steps` an input of the alphabet with
///   its stance, target, point, face and stack resolved. The `play` step
///   becomes one, with no `grant` and no `transport`; and every step of a
///   kind whose acts are inputs — `reach`, `interact`, `trigger`, `expire`,
///   `when` with its rows, `ride`, and a `collect` gathered by a use on a
///   body — is written as one at its own index, so no exported index moves.
///   A format-22 bot would refuse the kind.
///
/// * `24` — a step may be `wipe` (spec-0153 §2): `{trigger, seat}` — a party
///   that falls and comes back. The harness kills every bot of the run, lets
///   each respawn, holds each to `seat` and passes on the trigger's own fired
///   marker. A `fired` oracle of a `when` step may carry `once`
///   ([`perform::fired_when`]), and the path names its `harness_tag`
///   ([`HARNESS_TAG`]), the players the datapack speaks the harness's lines to.
///   A format-23 bot would refuse the kind and hear no marker.
///
/// * `25` — a `when` step carries `fights` ([`fights`]): each wave its
///   condition asks to fall — `{wave, tag, census, strike, settles, after}` —
///   whose bodies the harness strikes while the step waits, by the `kill`
///   step's own blow, while no term of `settles` holds and every term of
///   `after` does. A counted wave named there has no `census` row: its bodies
///   are not placed. A step waiting never meets carries `unmet`, why, which
///   the harness fails it with. And a repeatable trigger is a `trigger` step
///   once for each step that needs it pressed in that step's state. A
///   format-24 bot would refuse the keys.
///
/// * `26` — the path of a campaign that declares a confirmation (spec-0156)
///   carries `confirms`: `[{id, act, yes, no, says, steps}]`, one row for each
///   act that asks first — its two answers as the commands a click on them
///   runs, what this path's story says to it, and the steps that make it.
///   Every bot of a run answers what it is asked by its row, and a step that
///   makes such an act passes only if the question was asked. A format-25 bot
///   would refuse the key, and one that ignored it would wait on an act nobody
///   agreed to.
///
/// The harness **requires** the current version: an older `critical-path.json`
/// (which it cannot verify) is rejected rather than run hollow.
pub const CRITICAL_PATH_FORMAT_VERSION: u32 = 26;

impl<'a> Plan<'a> {
    /// The EXECUTABLE critical path of one enumerated branch (spec-0025 §3).
    ///
    /// The same [`build_critical_path`] the exported `critical-path.json` is made
    /// of, driven by the playthrough of the world that realizes a branch instead
    /// of the default one. That identity is the point: a branch run must walk
    /// steps of exactly the shape the ladder already proves, or "branch coverage"
    /// would mean coverage of a second, less-tested contract. The branch's
    /// **scripted dialogue choices are inside the result** — each `talk-to` step
    /// carries the `/trigger` line of the option that belongs to THIS branch,
    /// which is the only player-legal way to actuate a server-driven dialog
    /// button (mineflayer cannot click one).
    ///
    /// Not called for an unreachable branch: there is no world to walk, and
    /// `DW0482` has already failed the build.
    ///
    /// `flow` is the model `path` came out of: the builder reads the flag state
    /// this branch holds at each step from its journal, which is how a `talk-to`
    /// step lands on the cast row THIS branch declares (`crate::compiler::cast::station`).
    pub fn branch_critical_path(
        &self,
        flow: &crate::compiler::flow::Flow<'_>,
        path: &crate::compiler::flow::Playthrough,
    ) -> Result<CriticalPath, PlanError> {
        self.branch_critical_path_linked(flow, path, &LinkTakes::default())
    }

    /// [`Plan::branch_critical_path`] with the route proof's link decisions for
    /// THIS branch's path spliced in (spec-0083 §6) — the branch counterpart of
    /// [`Plan::relinked`], keyed by the branch's own unlinked step indices.
    pub fn branch_critical_path_linked(
        &self,
        flow: &crate::compiler::flow::Flow<'_>,
        path: &crate::compiler::flow::Playthrough,
        takes: &LinkTakes,
    ) -> Result<CriticalPath, PlanError> {
        // A branch's path is judged where it is built: the first claim it
        // cannot derive is its refusal, as the refusal met first.
        let mut short: ShortSink = Vec::new();
        let cp = build_critical_path(
            self.campaign,
            &self.areas,
            &self.anchors,
            &self.npcs,
            flow,
            path,
            self.campaign_start().as_ref(),
            PathLinks {
                links: &self.links,
                takes,
                wipes: Some(&|steps, fired| wipe::wipe_seats(self, flow, path, steps, fired)),
            },
            &mut short,
        );
        match (cp, short.first()) {
            (_, Some(s)) => Err(s.refusal()),
            (cp, None) => cp,
        }
    }

    /// The gate/seal model of ONE branch's exported path (spec-0025):
    /// the campaign's `open-gate`/`close-gate` firings with `fire_step` indices in
    /// the **branch path's own step space**, plus the strict DAG-ancestor relation
    /// over that space — exactly the model [`Plan::build`] computes for the
    /// exported path (`region_events` / `strict_ancestor_steps`), driven by the
    /// branch's own objective→step map instead of the default playthrough's.
    ///
    /// A branch path is a *different sequence* of steps, so the default path's
    /// step indices cannot be carried across (the same trap [`Plan::rest_after`]
    /// documents for bonfires): a seal attributed through the default indices
    /// would inherit another branch's ordering. Shortcut gates are sealed from
    /// world-load (`fire_step: 0`) here for the same reason they are in
    /// [`Plan::build`] — the branch must be walkable the long way too.
    ///
    /// Deterministic: both halves are pure functions of the campaign and the
    /// branch's own `CriticalPath` (ADR-0006).
    pub fn branch_gate_model(
        &self,
        cp: &CriticalPath,
    ) -> (RegionEvents, BTreeMap<usize, BTreeSet<usize>>) {
        let mut firings = Vec::new();
        let mut runs = Vec::new();
        let mut region_events = collect_region_events(
            self.campaign,
            &self.anchors,
            &cp.firing,
            &self.ways,
            (&mut firings, &mut runs),
        );
        // Every kind of write joins in the order the plan of the main path
        // takes it in ([`Plan::build`], [`Plan::with_authored`],
        // [`Plan::with_edit_writes`]): two writes no turn orders are read
        // alike on every path.
        region_events.extend(self.shortcuts.iter().map(|sc| {
            RegionEvent::forced(sc.gate_region, RegionWrite::of_block(&sc.gate_block), 0)
        }));
        // The branch's own seals and exercise writes (spec-0086 §5.3), in the
        // branch path's own step space.
        region_events.extend(cp.loops.events.iter().cloned());
        region_events.extend(self.load_prop_events());
        // spec-0148 §4.2: what the content writes, dated at this branch's own
        // `run` firings.
        let (authored, unleaned) = if self.authored.is_empty() {
            (Vec::new(), Vec::new())
        } else {
            authored_events(
                &runs,
                &self.authored,
                &crate::compiler::authored::space::known_regions(self),
            )
        };
        region_events.extend(authored);
        // spec-0134 §6: a by-effect batch's cells, dated at this branch's own
        // `apply-edits` firings.
        region_events.extend(edit_events(&firings, &self.edit_writes));
        let ancestors = compute_strict_ancestor_steps(
            self.campaign,
            &cp.firing.obj_step,
            &cp.firing.act_steps(),
            &ride_steps(&cp.steps),
            cp.steps.len(),
        );
        let mut events = with_loop_exercises(
            region_events_of(self.campaign, region_events, &cp.firing, &self.npcs),
            &cp.loops,
        );
        events.unleaned = unleaned;
        events.frames = self.authored.frames();
        // spec-0148 §6.2: what the world's blocks do by themselves, derived
        // once at the build, framed on this branch as on every path.
        events.frames.extend(derived_frames(&self.frames));
        // spec-0148 §8.4: where a solid body the content makes may stand.
        events.frames.extend(self.body_frames.iter().cloned());
        (events, ancestors)
    }

    /// Whether a gate firing at critical-path step `g` is guaranteed to have fired
    /// before a walked leg arriving at step `s` — i.e. `g`'s objective is a strict
    /// DAG ancestor of `s`'s objective (see [`Self::strict_ancestor_steps`]), or a
    /// `trigger` step the path performs before `s`. Step `0` (class-select, and
    /// the fire step of every fill a trigger or an optional root registers) is
    /// treated as always-preceding, and an arrival past the last objective has
    /// every objective and every trigger step on the path preceding it. Drives the
    /// `close-gate` seal model in
    /// `crate::compiler::nav`.
    pub fn gate_fired_before(&self, g: usize, s: usize) -> bool {
        g == 0
            || self
                .strict_ancestor_steps
                .get(&s)
                .is_some_and(|anc| anc.contains(&g))
    }

    /// **After which step of `walked` the party rests at bonfire `b`** — the one
    /// answer to where a bonfire's `rest` step stands on an exported path
    /// (spec-0016 §1). `None` when the path never arms it or never stands in its
    /// area again.
    ///
    /// The rest is performed where the party can walk to the fire: after the
    /// step that arms it, unless a crossing carries the party out of the fire's
    /// area right after that step (a crossing is the only move between areas,
    /// so the next positioned step then stands in another area) — then after
    /// the first later step after which the party stands in the fire's area
    /// again. On a route that stays in one area this is the arming step.
    ///
    /// `walked` is the main critical path or one branch's path (spec-0025): a
    /// branch is a different sequence of the same steps, so the arming step is
    /// found through the **objective** it names, never by its index; on the
    /// main path that translation is the identity.
    pub fn rest_after(&self, walked: &[Step], b: &CheckpointPlan) -> Option<usize> {
        let armed = match self
            .critical_path
            .get(b.fire_step)
            .and_then(Step::objective)
        {
            // `fire_step: 0` is the class-select / conservative "before
            // everything" index; it precedes every path the same way.
            None => (b.fire_step < walked.len()).then_some(b.fire_step)?,
            Some(obj) => walked.iter().position(|s| s.objective() == Some(obj))?,
        };
        let area_of = |c: [i32; 3]| {
            self.areas.iter().position(|a| {
                let (lo, hi) = a.bounds();
                lo[0] <= c[0] && c[0] <= hi[0] && lo[2] <= c[2] && c[2] <= hi[2]
            })
        };
        let Some(home) = area_of(b.at) else {
            return Some(armed);
        };
        // Where the party stands after step `i`: the last step at or before it
        // that names a position; a step that names none (a class pick, the
        // completion assert) leaves it where it was.
        let stands_home = |i: usize| {
            let here = walked[..=i]
                .iter()
                .rev()
                .find_map(|s| s.pos().and_then(area_of));
            let next = walked[i + 1..]
                .iter()
                .find_map(|s| s.pos().and_then(area_of));
            here == Some(home) && next.is_none_or(|a| a == home)
        };
        (armed..walked.len()).find(|&i| stands_home(i))
    }

    /// **The exported path's layout**: every entry of the `critical-path.json`
    /// written for `walked`, in order — each step of `walked`, each bonfire's
    /// `rest` after the step [`Self::rest_after`] names (bonfires armed after the
    /// same step in bonfire order), and each witnessed assembly's `n` witness
    /// steps right before the first step that strikes it (spec-0082 §5.4).
    ///
    /// The one place the exported coordinates are decided: the emitter writes
    /// the path by walking this layout, and every harness document that names
    /// an exported step (the death plan's seats and crush gates, the combat
    /// plan's encounters) reads its index from the same layout, so no document
    /// can name a step the path does not carry there. `witnesses` is
    /// `(assembly id, witness step count)`, empty for a branch path.
    pub fn exported_layout(
        &self,
        walked: &[Step],
        witnesses: &[(String, usize)],
    ) -> ExportedLayout {
        let rests: Vec<(usize, usize)> = self
            .bonfires()
            .filter_map(|b| Some((self.rest_after(walked, b)?, b.index)))
            .collect();
        let strike_at = |id: &str| {
            walked
                .iter()
                .position(|s| matches!(s, Step::Trigger { assembly_id: Some(a), .. } if a == id))
        };
        let mut entries: Vec<Exported> = Vec::new();
        for (i, step) in walked.iter().enumerate() {
            for (id, n) in witnesses {
                if strike_at(id) == Some(i) {
                    entries.extend((0..*n).map(|k| Exported::Witness {
                        assembly: id.clone(),
                        k,
                    }));
                }
            }
            if self.owes_play(step) {
                entries.push(Exported::Play(i));
            }
            entries.push(Exported::Step(i));
            entries.extend(
                rests
                    .iter()
                    .filter(|(at, _)| *at == i)
                    .map(|(_, cp)| Exported::Rest(*cp)),
            );
        }
        ExportedLayout { entries }
    }

    /// **Whether a play is performed in front of `step`** (spec-0147 §9): a
    /// `when` step — of an objective, or of a trigger the path performs as an
    /// act — over a condition only a play states. The path that walks it
    /// owes a play there, which `DW0204` refuses when none pays it.
    pub fn owes_play(&self, step: &Step) -> bool {
        let Step::When { of, .. } = step else {
            return false;
        };
        let content = &self.campaign.quests.content;
        let condition = match of {
            WhenOf::Objective(id) => content
                .quests
                .iter()
                .flat_map(|q| &q.objectives)
                .find(|o| o.id().as_str() == id)
                .and_then(|o| o.when_condition()),
            WhenOf::Trigger(id) => content
                .triggers
                .iter()
                .find(|t| t.id.as_str() == id)
                .and_then(|t| t.on.when_condition()),
        };
        condition.is_some_and(|c| delvewright_dsl::Conditions::of(self.campaign).is_stated(c))
    }
}

impl Plan<'_> {
    /// **The exported step during which main-path step `i` completes**: `i`'s
    /// own index in `layout`, or — for a `reach` the carry before it completes
    /// on landing ([`completed_on_landing`]) — the carrying step's, since the
    /// server completes the objective on arrival, during that step. What a beat
    /// the step's completion fires (a `set-checkpoint`) is in force after.
    pub fn completes_at(&self, layout: &ExportedLayout, i: usize) -> usize {
        if completed_on_landing(&self.critical_path, &self.critical_path_transport, i) {
            layout.step(i - 1)
        } else {
            layout.step(i)
        }
    }
}

/// One entry of an exported path ([`Plan::exported_layout`]).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Exported {
    /// Step `i` of the walked path.
    Step(usize),
    /// The `rest` at bonfire `CheckpointPlan::index`.
    Rest(usize),
    /// Witness step `k` of an assembly's blow (spec-0082 §5.4).
    Witness { assembly: String, k: usize },
    /// The `play` performed in front of walked step `i`, the `when` step it
    /// is for (spec-0147 §9).
    Play(usize),
}

/// An exported path's entries, in the order `critical-path.json` carries them.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ExportedLayout {
    pub entries: Vec<Exported>,
}

impl ExportedLayout {
    /// The exported index of walked step `i`.
    ///
    /// # Panics
    /// When `i` is not a step of the walked path the layout was built for.
    pub fn step(&self, i: usize) -> usize {
        self.entries
            .iter()
            .position(|e| *e == Exported::Step(i))
            .expect("a step of the walked path is in its layout")
    }

    /// The exported index of the `rest` at bonfire `cp`, when the path performs it.
    pub fn rest(&self, cp: usize) -> Option<usize> {
        self.entries.iter().position(|e| *e == Exported::Rest(cp))
    }

    /// The assemblies whose witness steps the path carries, in first-appearance order.
    pub fn witnessed(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for e in &self.entries {
            if let Exported::Witness { assembly, .. } = e
                && !out.contains(assembly)
            {
                out.push(assembly.clone());
            }
        }
        out
    }
}

/// What the path builder needs to know about links (spec-0083): every link
/// the campaign declares, and which of them the route proof took on this path.
#[derive(Clone, Copy)]
pub(crate) struct PathLinks<'l> {
    pub(super) links: &'l [crate::compiler::link::LinkPlan],
    pub(super) takes: &'l LinkTakes,
    /// Where each `wipe` step of the finished step list leaves the party
    /// ([`wipe::wipe_seats`]), given the lines the path fires. `None` for the
    /// exported path, which never performs a wipe.
    pub(super) wipes: Option<WipeSeats<'l>>,
}

/// [`PathLinks::wipes`]' question: the finished steps and the lines the path
/// fires, answered by step index and seat.
pub(super) type WipeSeats<'l> = &'l dyn Fn(&[Step], &BTreeSet<String>) -> Vec<(usize, [i32; 3])>;

/// The computed critical path and its per-step metadata.
pub struct CriticalPath {
    pub steps: Vec<Step>,
    /// Per step, the links live there (spec-0083 §3.3), indices into
    /// [`Plan::links`]. Aligned 1:1 with `steps`.
    pub live_links_by_step: Vec<Vec<usize>>,
    pub(crate) transport: TransportMap,
    pub transport_by_step: Vec<Option<[i32; 3]>>,
    pub sneak_by_step: Vec<bool>,
    pub cutscene_by_step: Vec<Option<u32>>,
    /// What this path fires, and where ([`firing_of`]'s input).
    pub(crate) firing: PathFiring,
    /// The loop half of this path (spec-0086): the slab seals and exercise
    /// writes in this path's step space, and the exercise records.
    pub(crate) loops: crate::compiler::r#loop::Spliced,
}

/// **What one path fires, and at which of its steps** — everything
/// [`firing_of`] reads, for one path (the exported one, or one branch's).
#[derive(Clone, Debug, Default, serde::Serialize)]
pub(crate) struct PathFiring {
    /// Objective id → its `critical_path` step index (v0.6): roots the checkpoint
    /// no-stranding proof (DW0315) and the stealth-zone reachability proof
    /// (DW0327) at the beat that fires the effect.
    pub obj_step: BTreeMap<String, usize>,
    /// Trigger id → the `trigger` step that performs it on this path. The
    /// region-write model fires a trigger's openings at this step and at no
    /// other; a trigger absent here opens nothing any proof may lean on.
    ///
    /// **Every path act, keyed by its own id**: a loop's exercise step
    /// (spec-0086 §5.2) is keyed here by its `loop/<id>` beside the triggers,
    /// because it is the same kind of step to the ancestry — a party act no DAG
    /// orders, which precedes every step after it on this path.
    ///
    /// A repeatable trigger the path presses in front of more than one of its
    /// steps is keyed at its last press; what an earlier press fires is dated
    /// by [`Self::line_step`].
    pub trigger_step: BTreeMap<String, usize>,
    /// For a trigger the path presses in front of more than one of its steps:
    /// each line a press is sure to fire → the `trigger` step of every press
    /// that does, in path order, each judged at the state it is made in.
    pub line_step: BTreeMap<String, Vec<usize>>,
    /// Consequence id (spec-0145 §5.3) → the objective whose completion on this
    /// path makes its condition hold, for each one that fires there and could
    /// not have fired before: nobody performs it, and the story dates it. The
    /// region model dates its whole bundle there ([`firing_of`]); one absent
    /// here is read as a trigger the path never performs.
    pub consequences: BTreeMap<String, String>,
    /// The lines that fire by themselves as the world loads
    /// ([`crate::compiler::condition::lines_at_load`]): forced on every path,
    /// before its first step.
    pub at_load: BTreeSet<String>,
    /// Act id → the objective whose `requires_flags` (or taken option's
    /// `requires`) first reads a flag only that act pays on this path
    /// ([`crate::compiler::flow::Flow::act_debts`]) — the step that needs
    /// the act performed: a trigger, or an act a `mock` step performs. A
    /// trigger absent here is performed for the way it opens, or not at all.
    /// Read by the threshold proof (`DW1044`).
    /// Each entry is `(objective, flag)`.
    pub trigger_debts: BTreeMap<String, (String, String)>,
    /// The quests this path completes. A quest's `on_complete` fires on this
    /// path exactly when its quest is here; one absent here is never forced on
    /// the path — `obj_step` cannot answer that for a quest with no objectives.
    pub quests: BTreeSet<String>,
    /// The JSON pointer of every effect line this path fires: the flow
    /// journal's `fired` over every step, plus every line of every trigger the
    /// path performs, fired by the same replay at the state it holds there
    /// ([`crate::compiler::flow::Walk::probe`]). A line whose own gate, or an
    /// enclosing one, does not hold where the path reaches it is absent.
    pub fired: BTreeSet<String>,
    /// The members of `fired` whose gate held only on an undatable numeric term.
    /// Played by the replay; never forced.
    pub undecided: BTreeSet<String>,
    /// Each `talk-to` objective this path performs → `(npc, flat option index)`
    /// of the option it takes (spec-0088: a dialogue `set-flag` is forced only
    /// on the option the path takes).
    pub talk_taken: BTreeMap<String, (String, usize)>,
    /// Objective id → every declared datum's value as the guaranteed replay
    /// walks up to it ([`crate::compiler::flow::Walk::data`]).
    pub data_before: BTreeMap<String, BTreeMap<String, Option<i64>>>,
    /// Every declared datum's value once the path has played.
    pub data_end: BTreeMap<String, Option<i64>>,
    /// The branch flags (`branch_points[].forks_on`) this path's world never
    /// holds — the alternatives it does not take. No firing on this path sets
    /// one, so the staged-volume readings credit none of their setters.
    pub branch_excluded: BTreeSet<String>,
    /// Per step, the completion volumes the party must keep out of while it
    /// performs that step ([`crate::compiler::reach::KeepOut`]): every `reach`
    /// objective armed then and not the step's own. Aligned 1:1 with the path's
    /// steps; read by the route proof (`DW0311`) through
    /// [`RegionEvents::keep_out`] and exported on the step for the bot.
    pub keep_out: Vec<Vec<crate::compiler::reach::KeepOut>>,
    /// Per step, every objective that may be armed while the party walks to
    /// it — the replay's guaranteed armed set in front of the step, a term on
    /// a datum no ordered walk dates read as open
    /// ([`crate::compiler::flow::Walk::armed_objectives_unless_shut`]), after
    /// the triggers due there for the step's own objective. Aligned 1:1 with the
    /// path's steps; empty for a step that stands nowhere but a `when` step,
    /// in front of which a play is performed and whose set is the window a
    /// play's `use-body` passes (spec-0147 §5.3). Read by `DW0863` through
    /// [`RegionEvents::armed`], and by a play's proof (`nav::play`).
    pub armed: Vec<BTreeSet<String>>,
    /// Per step, every trigger this path does not perform by then whose bundle writes
    /// the world (a flag, a datum, a recorded outcome) and whose event a body
    /// other than the party raises — a `body-enters` on a census of a wave,
    /// an actor, an NPC or a mob kind — with its gate possibly holding while
    /// the step is taken ([`crate::compiler::flow::Walk::unattended_triggers`]).
    /// A party away from the step, as a death takes it, leaves those bodies
    /// free to fire one, and the run then leaves this path's world. Aligned
    /// 1:1 with the path's steps; exported on a `kill` step as `unattended`.
    pub unattended: Vec<BTreeSet<String>>,
}

impl PathFiring {
    /// Whether this path is guaranteed to fire the line at `pointer`: the replay
    /// reached it with its whole gate decided open.
    pub fn fires(&self, pointer: &str) -> bool {
        self.fired.contains(pointer) && !self.undecided.contains(pointer)
    }

    /// The `trigger` step whose press fires the line at `pointer` of trigger
    /// `id`: the first press sure to, else the trigger's own
    /// ([`Self::trigger_step`]). `None` for a trigger this path never performs.
    pub fn press_step(&self, id: &str, pointer: &str) -> Option<usize> {
        let last = self.trigger_step.get(id)?;
        Some(
            self.line_step
                .get(pointer)
                .and_then(|s| s.first().copied())
                .unwrap_or(*last),
        )
    }

    /// The steps at which later presses fire the line at `pointer` again.
    pub fn pressed_again(&self, pointer: &str) -> &[usize] {
        self.line_step
            .get(pointer)
            .and_then(|s| s.get(1..))
            .unwrap_or_default()
    }

    /// Every step at which this path performs a trigger or another act of its
    /// own ([`Self::trigger_step`], [`Self::line_step`]).
    pub fn act_steps(&self) -> BTreeSet<usize> {
        self.trigger_step
            .values()
            .chain(self.line_step.values().flatten())
            .copied()
            .collect()
    }
}

/// Build the critical path: select first class, then each objective of the
/// **flow-proven single-branch playthrough** ([`crate::compiler::flow::Flow::playthrough`])
/// in topological order (quests by `depends_on`, objectives by `after`), then
/// assert campaign completion. Quests that belong to a mutually exclusive branch
/// the chosen playthrough does not take are excluded, and each `talk-to` takes
/// the completing dialogue option that belongs to that branch — so the exported
/// path is a sequence one player can actually walk (proven by
/// `crate::compiler::flow::Flow::replay`, `DW0204`, before the build reaches here).
///
/// Also returns the inter-area transport map and, per step, the DSL v0.4 harness
/// hints: `sneak` (a `stealth` objective) and `cutscene_seconds` (a step whose
/// completion triggers a `Verb::Cutscene`).
///
/// `start` is where the party begins ([`resolve_campaign_start`]) — the origin
/// of the FIRST leg, and therefore part of the population every crossing is
/// decided over. `None` only for a world that resolves no entry anchor at all,
/// whose refusal is [`DW_NO_ENTRY_ANCHOR`].
/// **The box a `when` objective's `place` atoms share** (spec-0145 §5.2): the
/// intersection of every place's box, `None` for a condition with no place,
/// and `DW0850` when the boxes share no cell — no body stands in all of them
/// at once.
fn when_box(
    campaign: &Campaign,
    areas: &[AreaPlacement],
    anchors: &AnchorTable,
    of: &WhenOf,
    places: &[String],
    plates: &[(String, [i32; 3])],
    short: &mut ShortSink,
) -> Result<Option<crate::compiler::region_fill::Region>, PlanError> {
    let what = when_words(of);
    let mut acc: Option<crate::compiler::region_fill::Region> = None;
    // spec-0148 §7.2: a value that holds only while a body stays in the
    // block's cell is one more box the one body stands in.
    for (_, c) in plates {
        acc = Some(match acc {
            None => (*c, *c),
            Some((a, b)) => (
                std::array::from_fn(|i| a[i].max(c[i])),
                std::array::from_fn(|i| b[i].min(c[i])),
            ),
        });
    }
    for p in places {
        let (lo, hi) = crate::compiler::authored::names::place_box(campaign, areas, anchors, p)
            .map_err(|why| {
                PlanError::new(
                    crate::compiler::authored::DW_NAME_UNRESOLVED,
                    format!(
                        "{what} waits on a member in `{p}`, which has no box in the built \
                         world: {why}"
                    ),
                )
            })?;
        acc = Some(match acc {
            None => (lo, hi),
            Some((a, b)) => (
                std::array::from_fn(|i| a[i].max(lo[i])),
                std::array::from_fn(|i| b[i].min(hi[i])),
            ),
        });
    }
    if let Some((lo, hi)) = acc
        && (0..3).any(|i| lo[i] > hi[i])
    {
        // Derived past: the condition has no box one body stands in, so the
        // step waits at no place.
        short.push(PlanShort::new(
            crate::compiler::reach::DW_REACH_UNCOMPLETABLE,
            format!(
                "{what} happens only while a member stands in every one of {}, and those boxes \
                 share no cell in the built world — no body is in all of them at once, so the \
                 condition never holds for one member. Name places that overlap, or split the \
                 condition in two",
                places
                    .iter()
                    .map(|p| format!("`{p}`"))
                    .chain(plates.iter().map(|(a, c)| {
                        format!("the cell {c:?} of the block at `{a}`, which holds only while a body stays on it")
                    }))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        ));
        return Ok(None);
    }
    Ok(acc)
}

/// How a message names the thing a `when` step waits for.
pub(crate) fn when_words(of: &WhenOf) -> String {
    match of {
        WhenOf::Objective(id) => format!("`when` objective `{id}`"),
        WhenOf::Trigger(id) => format!("`when` trigger `{id}`"),
    }
}

/// **The `when` step that waits for `condition`** (spec-0145 §5.2, §5.3):
/// the box its places share ([`when_box`]) with the box's centre column at
/// its floor as the critical position, the items its `holding` atoms name and
/// the first one read in the main hand. The one constructor a `when`
/// objective's step and a performed `when` trigger's step share.
pub(super) fn when_step(
    campaign: &Campaign,
    areas: &[AreaPlacement],
    anchors: &AnchorTable,
    of: WhenOf,
    condition: &delvewright_dsl::ConditionId,
    short: &mut ShortSink,
) -> Result<Step, PlanError> {
    let places = crate::compiler::condition::places_of(campaign, Some(condition));
    let sets = entry_sets(campaign, anchors, &of, condition, short)?;
    let plates: Vec<(String, [i32; 3])> = sets
        .iter()
        .filter(|s| s.input == delvewright_dsl::blockshape::PlayerInput::Touch)
        .map(|s| (s.anchor.clone(), s.cell))
        .collect();
    let place = when_box(campaign, areas, anchors, &of, &places, &plates, short)?;
    Ok(Step::When {
        of,
        place,
        pos: place.map(|(lo, hi)| {
            [
                (lo[0] + hi[0]).div_euclid(2),
                lo[1],
                (lo[2] + hi[2]).div_euclid(2),
            ]
        }),
        items: crate::compiler::condition::items_of(campaign, Some(condition)),
        hand: crate::compiler::condition::hand_items_of(campaign, Some(condition))
            .into_iter()
            .next(),
        sets,
    })
}

/// **The blocks a `when` step sets** (spec-0148 §7.2): each entry atom of
/// `condition` whose value an act attains, with its cell, in clause order.
/// The momentary rule: a condition's `while` entries and its places share
/// one body's cell ([`when_box`]), and at most one of its entries `lapses` —
/// pressed from that cell — so a second is `DW0850`: one body cannot hold
/// two such values at once.
fn entry_sets(
    campaign: &Campaign,
    anchors: &AnchorTable,
    of: &WhenOf,
    condition: &delvewright_dsl::ConditionId,
    short: &mut ShortSink,
) -> Result<Vec<EntrySet>, PlanError> {
    let Some(read) = delvewright_dsl::Conditions::of(campaign).get(condition) else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for e in read.entries() {
        let Some((input, hold)) = e.act() else {
            continue;
        };
        let cell = anchors
            .iter()
            .find_map(|((_, n), r)| match r {
                ResolvedAnchor::Point { pos, .. } if *n == e.anchor => Some(*pos),
                _ => None,
            })
            .ok_or_else(|| {
                PlanError::new(
                    crate::compiler::authored::DW_NAME_UNRESOLVED,
                    format!(
                        "{} waits on the block at `{}`, which no placed piece provides as a point",
                        when_words(of),
                        e.anchor
                    ),
                )
            })?;
        out.push(EntrySet {
            anchor: e.anchor.clone(),
            cell,
            block: e.block.clone(),
            input,
            property: e.property.clone(),
            value: e.value.clone(),
            hold,
        });
    }
    let lapsing: Vec<&EntrySet> = out.iter().filter(|s| s.lapses()).collect();
    if lapsing.len() > 1 {
        // Derived past: the step sets every block the condition names.
        short.push(PlanShort::new(
            crate::compiler::reach::DW_REACH_UNCOMPLETABLE,
            format!(
                "{} needs {} at once, and each holds its value only for a few ticks after it is \
                 pressed: one body presses one and stands where it is, so the condition never \
                 holds for one member. Keep one such block in the condition, or use blocks \
                 that stay set",
                when_words(of),
                lapsing
                    .iter()
                    .map(|s| format!("`{}` at `{}`", s.block, s.anchor))
                    .collect::<Vec<_>>()
                    .join(" and ")
            ),
        ));
    }
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_critical_path(
    campaign: &Campaign,
    areas: &[AreaPlacement],
    anchors: &AnchorTable,
    npcs: &[NpcPlan],
    flow: &crate::compiler::flow::Flow<'_>,
    path: &crate::compiler::flow::Playthrough,
    start: Option<&(String, [i32; 3])>,
    carry: PathLinks<'_>,
    short: &mut ShortSink,
) -> Result<CriticalPath, PlanError> {
    let PathLinks {
        links,
        takes,
        wipes,
    } = carry;
    let vehicles = crate::compiler::nav::vehicle::vehicle_plans(campaign, anchors);
    let mut steps = Vec::new();
    // `(path step index, first critical step it produced)`, in path order — how
    // a critical step is mapped back to the flags and data the party holds
    // walking up to it.
    let mut si_start: Vec<(usize, usize)> = Vec::new();
    // Per entry of `si_start`, every objective armed under the guaranteed
    // stance ([`crate::compiler::flow::Flow::walk_for_performing`]) as the party
    // acts in front of that path step, and as it takes the step itself — what
    // each step's keep-out volumes are read from.
    let mut armed_at: Vec<(BTreeSet<String>, BTreeSet<String>)> = Vec::new();
    // The same, with a term on an undatable datum read as open (`DW0863`).
    let mut armed_open_at: Vec<(BTreeSet<String>, BTreeSet<String>)> = Vec::new();
    // The same for the environment triggers whose gate holds there
    // ([`crate::compiler::flow::Walk::gate_open_triggers`]): what a trigger
    // keep-out is read from, once the path's own triggers are known.
    let mut triggers_open_at: Vec<(BTreeSet<String>, BTreeSet<String>)> = Vec::new();
    // The same for the triggers a body other than the party may fire
    // ([`crate::compiler::flow::Walk::unattended_triggers`]): what a step's
    // `unattended` is read from, once the path's own triggers are known.
    let mut unattended_at: Vec<(BTreeSet<String>, BTreeSet<String>)> = Vec::new();
    let mut guaranteed = flow.walk_for_performing(path);
    // (objective id, physical area, step index) in critical-path order, for the
    // transport map and the per-step transport marker.
    let mut obj_areas: Vec<(String, String, usize)> = Vec::new();
    // Where the effect history leaves each body as each quest opens — the same
    // replay `cast::check_cast` reads, so the ledger's document arm and the
    // place arm below cannot disagree about where somebody is standing. Its
    // `At` now carries the AREA the anchor was set in, which is what makes the
    // place comparison possible at all.
    let history = crate::compiler::continuity::replay(campaign);

    // spec-0086 §5.2: the loop half of this path — the flow walk's state step
    // by step, the exercise steps it splices and the slab seals it reads off
    // the gate. Inert (and never consulted) for a campaign with no loop.
    let mut walk = flow.walk_for(path);
    let data_of = |w: &crate::compiler::flow::Walk<'_, '_>| -> BTreeMap<String, Option<i64>> {
        w.data()
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect()
    };
    let mut loops = crate::compiler::r#loop::LoopSplice::new(
        campaign,
        anchors,
        start.cloned(),
        walk.flags().clone(),
        data_of(&walk),
    );

    // select-class: first declared class.
    if let Some(first) = campaign.classes.content.classes.first() {
        steps.push(Step::SelectClass {
            class_id: first.id.as_str().to_string(),
            command: "/trigger dw.class set 1".to_string(),
        });
        loops.record();
    }

    // The branch-coherent playthrough: one world's completing quests in
    // `depends_on` order, their objectives in `after` order, and the dialogue
    // option each `talk-to` takes on that branch. Supplied by the caller so the
    // same builder serves the exported path (the default playthrough) and the
    // spec-0025 per-branch paths (the playthrough of the world realizing a
    // branch) — one code path, so a branch run walks steps built exactly like
    // the ones the ladder has always walked.
    if path.cyclic {
        return Err(PlanError::new(
            DW_BUILD,
            "internal invariant violation: a quest dependency cycle survived into critical-path \
             ordering — `DW0130` should have rejected it in validation. This is a compiler bug; \
             stop and escalate",
        ));
    }
    let stage5: BTreeMap<&str, &_> = campaign
        .quests
        .content
        .quests
        .iter()
        .map(|q| (q.id.as_str(), q))
        .collect();

    // The flag state the party holds as it walks up to each step, and the quests
    // this playthrough ever activates. Together they are what selects a `talk-to`
    // NPC's cast row — the same journal `crate::compiler::branch`'s `DW0483` reads, so the
    // placement the ladder walks to and the placement the proofs check are chosen
    // by ONE model (see [`crate::compiler::cast::station`]).
    let journal = flow.journal(path);
    let flags_at: Vec<BTreeSet<String>> = journal.iter().map(|s| s.flags_before.clone()).collect();
    let begun: BTreeSet<String> = path.quests.iter().cloned().collect();

    // Which objective needs each flag-paying trigger: the first reader of the
    // flag it pays, by the same withheld replay `path_triggers` performs it for.
    let debts = flow.act_debts(path);
    let mut trigger_debts: BTreeMap<String, (String, String)> = BTreeMap::new();
    for d in &debts {
        if let Some(st) = path.steps.get(d.step) {
            trigger_debts
                .entry(d.act.clone())
                .or_insert_with(|| (st.objective.clone(), d.flag.clone()));
        }
    }
    // The environment triggers this path performs, keyed by the path step each
    // is performed in front of. See [`path_triggers`].
    let due = path_triggers(
        campaign, areas, anchors, flow, path, &flags_at, &begun, short,
    )?;
    // Every flag each trigger is performed to pay, and the objective that
    // reads it: a flag whose `set-flag` waits on a numeric term is credited
    // only once the presses that make the term hold are on the path (`DW1080`).
    let mut owed: BTreeMap<String, Vec<drive::Owed>> = BTreeMap::new();
    for d in debts {
        if let Some(st) = path.steps.get(d.step) {
            owed.entry(d.act).or_default().push(drive::Owed {
                flag: d.flag,
                reader: st.objective.clone(),
            });
        }
    }
    // The presses a numeric gate owes (`DW0985`, `DW1080`), scheduled with
    // what is already due at the same step; the replay is then taken over the
    // whole schedule.
    let due = {
        let before = path_fired_lines(campaign, flow, path, &due);
        let schedule = drive::drive_presses(
            campaign,
            anchors,
            path,
            &flags_at,
            &due,
            &owed,
            &before.data_before,
            short,
        );
        // A flag another declared trigger came to pay is recorded against the
        // trigger the path performs for it.
        for (flag, payer) in schedule.repaid {
            let moved: Vec<String> = trigger_debts
                .iter()
                .filter(|(_, (_, f))| *f == flag)
                .map(|(t, _)| t.clone())
                .collect();
            for t in moved {
                if let Some(debt) = trigger_debts.remove(&t) {
                    trigger_debts.entry(payer.clone()).or_insert(debt);
                }
            }
        }
        schedule.due
    };
    let replay = path_fired_lines(campaign, flow, path, &due);
    let held_at_end: BTreeSet<String> = flow
        .journal(path)
        .last()
        .map(|s| s.flags_after.clone())
        .unwrap_or_default();
    let branch_excluded: BTreeSet<String> = campaign
        .quest_plan
        .content
        .branch_points
        .iter()
        .flat_map(|b| b.forks_on.iter().map(|f| f.as_str().to_string()))
        .filter(|f| !held_at_end.contains(f))
        .collect();
    let talk_taken: BTreeMap<String, (String, usize)> = path
        .steps
        .iter()
        .filter_map(|st| {
            let n = st.talk_option?;
            let npc = objective_quest(campaign, &st.objective).and_then(|(_, o)| match o {
                delvewright_dsl::Objective::TalkTo { npc, .. } => Some(npc.as_str().to_string()),
                _ => None,
            })?;
            Some((st.objective.clone(), (npc, n)))
        })
        .collect();
    let mut trigger_step: BTreeMap<String, usize> = BTreeMap::new();
    // (path step, trigger) → its press there, the last of a hit count's.
    let mut press_at: BTreeMap<(usize, String), usize> = BTreeMap::new();

    for (si, st) in path.steps.iter().enumerate() {
        si_start.push((si, steps.len()));
        {
            // In front of the step: what the path holds before it acts there.
            // Taking it: once every trigger due there is performed and every
            // entry deed due there has fired.
            let before: BTreeSet<String> = guaranteed.armed_objectives().into_iter().collect();
            let before_open: BTreeSet<String> = guaranteed
                .armed_objectives_unless_shut()
                .into_iter()
                .collect();
            let before_triggers: BTreeSet<String> =
                guaranteed.gate_open_triggers().into_iter().collect();
            let before_unattended: BTreeSet<String> =
                guaranteed.unattended_triggers().into_iter().collect();
            // A trigger due here, and an act a debt performs by mock
            // ([`triggers::acts_owed`]), in the order the path performs them.
            for t in due.get(&si).into_iter().flatten().filter_map(|s| match s {
                Step::Mock { act, .. } => Some(act.as_str()),
                s => s.trigger(),
            }) {
                guaranteed = guaranteed.performing(t);
            }
            let ahead = guaranteed.with_due_deeds(st);
            let taking: BTreeSet<String> = ahead.armed_objectives().into_iter().collect();
            let taking_open: BTreeSet<String> =
                ahead.armed_objectives_unless_shut().into_iter().collect();
            armed_at.push((before, taking));
            armed_open_at.push((before_open, taking_open));
            triggers_open_at.push((
                before_triggers,
                ahead.gate_open_triggers().into_iter().collect(),
            ));
            unattended_at.push((
                before_unattended,
                ahead.unattended_triggers().into_iter().collect(),
            ));
            guaranteed.take(st);
        }
        let qid = st.quest.as_str();
        let Some(quest) = stage5.get(qid) else {
            walk.take(st);
            loops.advance(walk.flags().clone(), data_of(&walk));
            continue;
        };
        let area = campaign
            .quest_plan
            .content
            .quests
            .iter()
            .find(|q| q.id.as_str() == qid)
            .map(|q| q.area.as_str())
            .unwrap_or("");
        let entry = match anchors.entry_anchor(area) {
            Some(ResolvedAnchor::Point { pos, .. }) => Some(*pos),
            _ => None,
        };
        // A story world's choices due here (`flow::StoryCtx::choices`): each
        // option taken as a `talk-to` with no objective, before the triggers
        // due here, whose gates a choice may be what opens.
        for step in choices_before(
            campaign, anchors, npcs, path, si, area, &begun, &journal, short,
        )? {
            if let Some(pos) = step.pos()
                && !loops.is_empty()
            {
                loops.before(&mut steps, &mut trigger_step, pos, area, entry, anchors);
            }
            steps.push(step.clone());
            loops.record();
            if let Some(pos) = step.pos() {
                loops.stand(area, pos);
            }
        }
        for step in due.get(&si).into_iter().flatten() {
            if let Some(pos) = step.pos()
                && !loops.is_empty()
            {
                loops.before(&mut steps, &mut trigger_step, pos, area, entry, anchors);
            }
            if let Some(trigger_id) = step.trigger() {
                trigger_step.insert(trigger_id.to_string(), steps.len());
                press_at.insert((si, trigger_id.to_string()), steps.len());
            }
            steps.push(step.clone());
            loops.record();
            if let Some(pos) = step.pos() {
                loops.stand(area, pos);
            }
        }
        // spec-0108 §6.5: an entry deed no step kind drives is performed by
        // mock, after the triggers due here, from the state they leave.
        for m in mock::mocks_before(campaign, flow, path, si) {
            steps.push(m);
            loops.record();
        }
        let Some(obj) = quest
            .objectives
            .iter()
            .find(|o| o.id().as_str() == st.objective)
        else {
            walk.take(st);
            loops.advance(walk.flags().clone(), data_of(&walk));
            continue;
        };
        let before = steps.len();
        // A story world that fails this objective performs the loss in front
        // of it (its entry deed); the objective itself is no act of the
        // party's, so it has no step.
        let fails = walk.failed(&st.objective)
            || (path.story.is_some() && walk.with_due_deeds(st).failed(&st.objective));
        if fails {
        } else if path.expires(&st.objective) {
            // spec-0133 §8: in a story world that expires this objective, the step
            // is a wait where the party already stands, passed on the expiry marker.
            // A shot's `pos` is the target it hits, never where the party
            // stands (it stands at the stance, `nav::shot::fix_stances`): the
            // wait is where the party last stood by any other step.
            let pos = steps
                .iter()
                .rev()
                .filter(|s| !matches!(s, Step::Trigger { on: "shot", .. }))
                .find_map(Step::pos)
                .or_else(|| start.map(|(_, p)| *p))
                .unwrap_or([0, 0, 0]);
            let avoid = match obj {
                Objective::ReachAnchor { anchor, radius, .. } => {
                    let at = point_of(anchors, area, anchor.as_str())?;
                    vec![crate::compiler::reach::KeepOut::objective(
                        st.objective.clone(),
                        reach_completion(at, *radius),
                    )]
                }
                _ => Vec::new(),
            };
            let aggro = match obj {
                Objective::Kill { wave, .. } => wave_of(campaign, wave.as_str()).and_then(|w| {
                    point_of(anchors, area, w.anchor.as_str())
                        .ok()
                        .map(|at| (at, crate::compiler::nav::follow::wave_perception(w).0))
                }),
                _ => None,
            };
            steps.push(Step::Expire {
                objective_id: st.objective.clone(),
                wait_ticks: obj.limit().map_or(0, |l| l.ticks),
                pos,
                avoid,
                aggro,
                aboard: None,
            });
            obj_areas.push((st.objective.clone(), area.to_string(), steps.len() - 1));
        } else {
            match obj {
                Objective::TalkTo { id, npc, .. } => {
                    let npc_plan =
                        npcs.iter()
                            .find(|n| n.npc_id == npc.as_str())
                            .ok_or_else(|| {
                                PlanError::new(
                                    DW_BUILD,
                                    format!(
                                        "internal invariant violation: `talk-to` references npc \
                                         `{npc}` with no build-time plan — `DW0112`/`DW0152` \
                                         should have caught this in validation. This is a compiler \
                                         bug; stop and escalate"
                                    ),
                                )
                            })?;
                    // The branch-consistent completing option (the flow model
                    // picked it); fall back to the first completing option only
                    // for a campaign with no branch at all.
                    let opt = st
                        .talk_option
                        .and_then(|n| npc_plan.options.iter().find(|o| o.n as usize == n))
                        .or_else(|| {
                            npc_plan
                                .options
                                .iter()
                                .find(|o| o.completes.iter().any(|c| c == id.as_str()))
                        })
                        .ok_or_else(|| {
                            PlanError::new(DW_BUILD, format!(
                                "internal invariant violation: objective `{id}` has no dialogue \
                                 option completing it at build time — `DW0123`/`DW0203` should \
                                 have caught this in validation/analysis. This is a compiler bug; \
                                 stop and escalate"
                            ))
                        })?;
                    // NPC position: where the CAST LEDGER stations the body for
                    // THIS beat, on THIS path — not the stage-2 anchor.
                    //
                    // The stage-2 anchor is only where the NPC is first summoned;
                    // a `move-npc` walks him away from it and the ledger records
                    // where he then stands (`DW0461` proves the record equals the
                    // effect history). Reading the anchor here made the bot
                    // contract a second, staler source of truth: on the island,
                    // `npc/perimedes` is declared at `anchor/mouth` and cast at
                    // `anchor/alcove-2` for his stone beat, and the eye-ray bot
                    // walked to the mouth — where the sealed boulder region's
                    // wall of interaction entities stands — and could not acquire
                    // him. The emitted cast was right the whole time.
                    let decl = campaign
                        .npcs
                        .content
                        .npcs
                        .iter()
                        .find(|nn| nn.id.as_str() == npc.as_str());
                    let home_area = decl.map(|nn| nn.area.as_str()).unwrap_or(area);
                    let (npc_area, pos) = match crate::compiler::cast::station(
                        campaign,
                        npc.as_str(),
                        qid,
                        &begun,
                        flags_at.get(si).unwrap_or(&BTreeSet::new()),
                    ) {
                        Some(crate::compiler::cast::Station::At(anchor, ledger_offset)) => {
                            match body_station(
                                anchors,
                                BodyScope::Beat {
                                    beat: area,
                                    home: home_area,
                                },
                                anchor,
                            ) {
                                station @ BodyStation::At { .. } => {
                                    let (a, pos) = station
                                        .place()
                                        .map(|(a, p)| {
                                            (
                                                a.to_string(),
                                                delvewright_dsl::offset_cell(p, ledger_offset),
                                            )
                                        })
                                        .expect("an `At` station has a place");
                                    // `DW0461`, the place arm. This is the ONE
                                    // site in the compiler that reads a ledger
                                    // row's position, so it is where the row is
                                    // checked against the world: the effect
                                    // history's own anchor, resolved in the area
                                    // the effect set it in, must be this same
                                    // cell of this same building. Comparing the
                                    // two NAMES cannot see it — where two areas
                                    // declare one name the strings are equal and
                                    // the places are 256 blocks apart, which is
                                    // how a body was summoned in one building
                                    // while the party was sent to another.
                                    if let Some(NpcWhere::At(staged)) = history
                                        .at_quest_start
                                        .get(qid)
                                        .and_then(|m| m.get(npc.as_str()))
                                        && let Some((ha, hp)) = body_station(
                                            anchors,
                                            BodyScope::Beat {
                                                beat: staged.area.as_str(),
                                                home: home_area,
                                            },
                                            staged.anchor.as_str(),
                                        )
                                        .place()
                                        && (ha, delvewright_dsl::offset_cell(hp, staged.offset))
                                            != (a.as_str(), pos)
                                    {
                                        let hp = delvewright_dsl::offset_cell(hp, staged.offset);
                                        let ledger_mark = delvewright_dsl::Mark {
                                            anchor: delvewright_dsl::AnchorId(anchor.to_string()),
                                            offset: ledger_offset,
                                        };
                                        // Two different marks are the document
                                        // arm's finding, in its words; two equal
                                        // marks at two places are the split.
                                        let message = if ledger_mark != staged.mark() {
                                            crate::compiler::cast::placement_contradiction(
                                                qid,
                                                npc.as_str(),
                                                &ledger_mark.display(),
                                                &staged.mark().display(),
                                            )
                                        } else {
                                            crate::compiler::cast::station_split(
                                                qid,
                                                npc.as_str(),
                                                &ledger_mark.display(),
                                                &staged.mark().display(),
                                                (a.as_str(), pos),
                                                (ha, hp),
                                            )
                                        };
                                        // Derived past: the step stands where
                                        // the ledger stations the body.
                                        short.push(PlanShort::new(
                                            crate::compiler::cast::DW_CAST_PLACEMENT,
                                            message,
                                        ));
                                    }
                                    (a, pos)
                                }
                                // Not a compiler bug: the campaign named a place
                                // whose name more than one building answers to,
                                // and neither the beat's area nor the NPC's home
                                // is one of them. Picking would settle it by
                                // whichever area id sorts first.
                                BodyStation::Ambiguous(areas) => {
                                    return Err(PlanError::new(
                                        crate::compiler::gates::DW_ANCHOR_AMBIGUOUS,
                                        format!(
                                            "quest `{qid}` casts npc `{npc}` at `{anchor}`, and \
                                             {n} of this campaign's areas provide that name \
                                             ({list}) — neither the area this beat plays in \
                                             (`{area}`) nor the npc's own area (`{home_area}`) is \
                                             among them, so nothing an author can see says which \
                                             building the body is standing in. The move that \
                                             costs least here is the one this campaign owns \
                                             outright: cast the npc at a name the beat's own area \
                                             (`{area}`) provides, and no binding has to change at \
                                             all. {remedy}",
                                            n = areas.len(),
                                            list = areas
                                                .iter()
                                                .map(|a| format!("`{a}`"))
                                                .collect::<Vec<_>>()
                                                .join(", "),
                                            // The same sentence `DW0857` prints, from the one
                                            // writer: what an author may do about a name two of
                                            // their buildings answer to is a fact about anchor
                                            // names, not about the verb that said one. This site
                                            // knows the areas but not which piece of each
                                            // provides the name — `AnchorTable` records
                                            // `(area, name) -> position` and no carrier — so it
                                            // passes the areas with no pieces and the writer
                                            // leaves that clause out.
                                            remedy =
                                                crate::compiler::gates::anchor_ambiguity_remedy(
                                                    &areas
                                                        .iter()
                                                        .map(|a| {
                                                            ((*a).to_string(), BTreeSet::new())
                                                        })
                                                        .collect(),
                                                ),
                                        ),
                                    ));
                                }
                                BodyStation::Missing => {
                                    return Err(PlanError::new(
                                        DW_BUILD,
                                        format!(
                                            "internal invariant violation: quest `{qid}` casts \
                                     npc `{npc}` at `{anchor}`, which resolves to no world \
                                     position at build time — `DW0464` (dangling cast anchor) / \
                                     `DW0142` should have named it in validation. This is a \
                                     compiler bug; stop and escalate"
                                        ),
                                    ));
                                }
                            }
                        }
                        Some(crate::compiler::cast::Station::Absent(kind)) => {
                            return Err(PlanError::new(
                                DW_BUILD,
                                format!(
                                    "internal invariant violation: `talk-to` objective `{id}` needs a \
                                 body to click, but quest `{qid}`'s cast ledger declares npc \
                                 `{npc}` `\"{}\"` for this beat — `DW0195` (talk-to on an NPC a \
                                 prerequisite despawned) / `DW0461` (a declared absence that \
                                 contradicts the effect history) should have refused this in \
                                 validation. This is a compiler bug; stop and escalate",
                                    kind.token()
                                ),
                            ));
                        }
                        // No ledger row anywhere up to this beat: a pre-0.7
                        // campaign. Keep the stage-2 anchor, byte for byte.
                        None => {
                            let anchor = decl.map(|nn| nn.anchor.as_str()).unwrap_or("");
                            let offset = decl.map(|nn| nn.offset).unwrap_or([0, 0, 0]);
                            (
                                home_area.to_string(),
                                delvewright_dsl::offset_cell(
                                    point_of(anchors, home_area, anchor)?,
                                    offset,
                                ),
                            )
                        }
                    };
                    steps.push(Step::TalkTo {
                        objective_id: Some(id.as_str().to_string()),
                        npc_id: npc.as_str().to_string(),
                        pos,
                        command: format!("/trigger {} set {}", npc_plan.trigger_objective, opt.n),
                        via: talk_via(
                            campaign,
                            npc_plan,
                            opt.n,
                            qid,
                            &begun,
                            &journal,
                            si,
                            flags_at.get(si).unwrap_or(&BTreeSet::new()),
                        ),
                        sets: Vec::new(),
                    });
                    obj_areas.push((id.as_str().to_string(), npc_area, steps.len() - 1));
                }
                Objective::ReachAnchor {
                    id, anchor, radius, ..
                } => {
                    let pos = point_of(anchors, area, anchor.as_str())?;
                    steps.push(Step::Reach {
                        objective_id: id.as_str().to_string(),
                        anchor_id: anchor.as_str().to_string(),
                        pos,
                        radius: *radius,
                        completion: reach_completion(pos, *radius),
                    });
                    obj_areas.push((id.as_str().to_string(), area.to_string(), steps.len() - 1));
                }
                Objective::Kill { id, wave, .. } => {
                    let w = wave_of(campaign, wave.as_str()).ok_or_else(|| {
                        PlanError::new(
                            DW_BUILD,
                            format!(
                                "internal invariant violation: `kill` objective references wave \
                                 `{wave}` with no declaration at build time — `DW0170` should have \
                                 caught this in validation. This is a compiler bug; stop and \
                                 escalate"
                            ),
                        )
                    })?;
                    let pos = point_of(anchors, area, w.anchor.as_str())?;
                    steps.push(Step::Kill {
                        objective_id: id.as_str().to_string(),
                        wave_id: wave.as_str().to_string(),
                        pos,
                        tag: wave_tag(wave.as_str()),
                        count: crate::compiler::plan::wave_base_total(w),
                    });
                    obj_areas.push((id.as_str().to_string(), area.to_string(), steps.len() - 1));
                }
                Objective::Collect {
                    id,
                    item,
                    count,
                    anchor,
                    holder: container,
                    dropped_by,
                    gathered,
                    ..
                } => {
                    // The step position is the CONTAINER the bot opens: the
                    // adopted prefab chest/barrel when the objective declares one
                    // (DSL v0.8), else the chest the compiler places at `anchor`.
                    // The harness walks to this cell and opens the block standing
                    // there, so pointing it at the objective anchor while the items
                    // sit in a barrel three blocks away is a guaranteed bot stall.
                    // An unresolvable container anchor falls back to the objective
                    // anchor; the DSL tier reports it (`DW0142`).
                    // v0.9: a drop-gated collect has no container at
                    // all — the item is on the floor the wave died on, so the
                    // step points at that wave's own anchor.
                    let dropped_at = dropped_by.as_ref().and_then(|w| {
                        campaign
                            .quests
                            .content
                            .waves
                            .iter()
                            .find(|wv| wv.id.as_str() == w.as_str())
                            .and_then(|wv| point_any(anchors, wv.anchor.as_str()))
                    });
                    let pos = match dropped_at.or_else(|| {
                        container
                            .as_ref()
                            .and_then(|cont| point_any(anchors, cont.as_str()))
                    }) {
                        Some(cell) => cell,
                        None => point_of(anchors, area, anchor.as_str())?,
                    };
                    steps.push(Step::Collect {
                        objective_id: id.as_str().to_string(),
                        item: item.clone(),
                        count: *count as i32,
                        pos,
                        dropped: dropped_by.as_ref().map(|w| w.as_str().to_string()),
                        gathered: *gathered,
                    });
                    obj_areas.push((id.as_str().to_string(), area.to_string(), steps.len() - 1));
                }
                Objective::Interact {
                    id,
                    anchor,
                    requires_item,
                    region,
                    ..
                } => {
                    let pos = point_of(anchors, area, anchor.as_str())?;
                    let region = region
                        .as_ref()
                        .and_then(|z| crate::compiler::plan::zone_box_in(anchors, z));
                    steps.push(Step::Interact {
                        objective_id: id.as_str().to_string(),
                        anchor_id: anchor.as_str().to_string(),
                        pos,
                        command: format!("/trigger {} set 1", interact_trigger(id.as_str())),
                        requires_item: requires_item.clone(),
                        // spec-0117: the block itself is pressed inside the
                        // window where no click box stands over it then.
                        block: delvewright_dsl::press_site(campaign, id.as_str())
                            .filter(|s| s.open_unboxed())
                            .and_then(|s| s.prop.map(|p| p.block.clone())),
                        area: region,
                    });
                    obj_areas.push((id.as_str().to_string(), area.to_string(), steps.len() - 1));
                }
                Objective::When { id, condition, .. } => {
                    steps.push(when_step(
                        campaign,
                        areas,
                        anchors,
                        WhenOf::Objective(id.as_str().to_string()),
                        condition,
                        short,
                    )?);
                    obj_areas.push((id.as_str().to_string(), area.to_string(), steps.len() - 1));
                }
            }
        }
        // The objective step is pushed; a leg into it that crosses a holding
        // slab is exercised in front of it (spec-0086 §5.2), so it is lifted
        // off, the exercise spliced, and put back.
        walk.take(st);
        if steps.len() == before + 1 {
            let step = steps.pop().expect("the objective step was just pushed");
            let step_area = obj_areas
                .last()
                .filter(|(_, _, idx)| *idx == before)
                .map(|(_, a, _)| a.clone())
                .unwrap_or_else(|| area.to_string());
            if let Some(pos) = step.pos()
                && !loops.is_empty()
            {
                let entry = match anchors.entry_anchor(&step_area) {
                    Some(ResolvedAnchor::Point { pos, .. }) => Some(*pos),
                    _ => None,
                };
                loops.before(
                    &mut steps,
                    &mut trigger_step,
                    pos,
                    &step_area,
                    entry,
                    anchors,
                );
            }
            let pos = step.pos();
            steps.push(step);
            if let Some(last) = obj_areas.last_mut()
                && last.2 == before
            {
                last.2 = steps.len() - 1;
            }
            loops.advance(walk.flags().clone(), data_of(&walk));
            loops.record();
            if let Some(pos) = pos {
                loops.stand(&step_area, pos);
            }
        } else {
            loops.advance(walk.flags().clone(), data_of(&walk));
        }
    }

    steps.push(Step::AssertComplete {
        objective: "dw.campaign".to_string(),
        value: 1,
    });
    loops.record();
    let mut spliced = loops.finish();

    // ---- the volumes each step keeps out of ----
    //
    // Per step, every `reach` objective this path walks later that the replay
    // proves armed while the party performs it: a body inside one of those
    // volumes completes that objective there and then, out of the order the
    // path walks it in. A step's own objective is due at that step and is
    // removed once the step list is final; a step performed in front of an
    // objective step (a trigger, an exercise, a link) keeps out of that
    // objective too. An objective the path never walks is due at no step.
    let walked: BTreeSet<&str> = path.steps.iter().map(|s| s.objective.as_str()).collect();
    let reach_volume = |obj: &str| -> Option<crate::compiler::reach::KeepOut> {
        if !walked.contains(obj) {
            return None;
        }
        let (qid, o) = objective_quest(campaign, obj)?;
        let Objective::ReachAnchor { anchor, radius, .. } = o else {
            return None;
        };
        let area = campaign
            .quest_plan
            .content
            .quests
            .iter()
            .find(|q| q.id.as_str() == qid)
            .map(|q| q.area.as_str())?;
        let pos = point_of(anchors, area, anchor.as_str()).ok()?;
        Some(crate::compiler::reach::KeepOut::objective(
            obj,
            reach_completion(pos, *radius),
        ))
    };
    // Per step, the armed set in front of it: `taking` at the step of the
    // objective the replay takes there, `before` at every other.
    let per_step_keeping = |sets: &[(BTreeSet<String>, BTreeSet<String>)],
                            keep: &dyn Fn(&Step) -> bool|
     -> Vec<BTreeSet<String>> {
        (0..steps.len())
            .map(|k| {
                // A step that stands nowhere walks nowhere: a class pick, a
                // mock, the completion assertion — unless `keep` holds it.
                if steps[k].pos().is_none() && !keep(&steps[k]) {
                    return BTreeSet::new();
                }
                si_start
                    .iter()
                    .rposition(|(_, first)| *first <= k)
                    .and_then(|i| Some((path.steps.get(si_start[i].0)?, sets.get(i)?)))
                    .map(|(st, (before, taking))| {
                        if steps[k].objective() == Some(st.objective.as_str()) {
                            taking.clone()
                        } else {
                            before.clone()
                        }
                    })
                    .unwrap_or_default()
            })
            .collect()
    };
    let per_step = |sets: &[(BTreeSet<String>, BTreeSet<String>)]| -> Vec<BTreeSet<String>> {
        per_step_keeping(sets, &|_| false)
    };
    // A walk-fired trigger's firing volume ([`crate::compiler::reach::trigger_keep_out`]),
    // for every trigger whose gate holds in front of the step and whose firing
    // would change what the world is: its bundle, at any depth, writes a flag
    // or a datum or records an outcome — what a story world is told apart by
    // and judged on. A trigger that only presents (a cutscene, a line, a
    // sound) fires on any walk past it and leaves the world the one planned.
    // The ones the path performs are dropped once its step list is final.
    let writes_the_world = |t: &delvewright_dsl::EnvTrigger| {
        let mut writes = false;
        for e in &t.effects {
            e.visit_deep(&mut |x| {
                writes |= matches!(
                    x.verb,
                    delvewright_dsl::Verb::SetFlag { .. }
                        | delvewright_dsl::Verb::SetState { .. }
                        | delvewright_dsl::Verb::AddState { .. }
                        | delvewright_dsl::Verb::ClearState { .. }
                        | delvewright_dsl::Verb::RecordOutcome { .. }
                );
            });
        }
        writes
    };
    let trigger_volume = |id: &str| -> Vec<crate::compiler::reach::KeepOut> {
        campaign
            .quests
            .content
            .triggers
            .iter()
            .find(|t| t.id.as_str() == id)
            .filter(|t| writes_the_world(t))
            .and_then(|t| {
                Some((
                    t,
                    crate::compiler::plan::anchors::point_any_in(anchors, t.at_anchor()?)?,
                ))
            })
            .map(|(t, at)| crate::compiler::reach::trigger_keep_out(id, &t.on, at))
            .unwrap_or_default()
    };
    let mut armed_by_step: Vec<Vec<crate::compiler::reach::KeepOut>> = per_step(&armed_at)
        .iter()
        .zip(per_step(&triggers_open_at))
        .map(|(armed, open)| {
            armed
                .iter()
                .filter_map(|o| reach_volume(o))
                .chain(open.iter().flat_map(|t| trigger_volume(t)))
                .collect()
        })
        .collect();
    // A `when` step stands nowhere when its condition names no place, and a
    // play is still performed in front of it (spec-0147 §5.3): the objectives
    // armed there are the window a play's `use-body` passes, so its set is
    // kept.
    let mut armed_ids_by_step: Vec<BTreeSet<String>> =
        per_step_keeping(&armed_open_at, &|s| matches!(s, Step::When { .. }));
    // Per step, the world-writing triggers a body other than the party may
    // fire while the step is taken — every one of them, until the path's own
    // are dropped below.
    let mut unattended_by_step: Vec<BTreeSet<String>> = per_step(&unattended_at)
        .into_iter()
        .map(|ts| {
            ts.into_iter()
                .filter(|id| {
                    campaign
                        .quests
                        .content
                        .triggers
                        .iter()
                        .any(|t| t.id.as_str() == id && writes_the_world(t))
                })
                .collect()
        })
        .collect();

    // ---- the legs the party must cross ----
    //
    // A **leg** is a move from where the party stands to where the next critical
    // objective stands, and the FIRST one begins at the campaign spawn. This is
    // the population; everything about a leg is decided here, once.
    //
    // It used to be `obj_areas.windows(2)` — every adjacent pair of objectives —
    // which is a strictly smaller set: the spawn is a leg's ORIGIN and is not an
    // objective, so the party's very first move was in no pair. It got no
    // transport, and the walkability proof (which walks the same population)
    // never examined it either. A campaign whose first objective stood in
    // another area therefore compiled clean, passed every game test, and
    // stranded the party at the spawn.
    //
    // A leg that changes area is a CROSSING, never a walk — areas sit
    // `AREA_SPACING` blocks apart across void. A crossing needs two things, and
    // a leg missing either is refused here rather than handed on to the walk
    // proof, which would report a true sentence about a route nobody was going
    // to walk:
    //   * somewhere to arrive — the destination area's entry point (`DW0872`);
    //   * something to ride — the completion of the objective the party leaves
    //     from, which the spawn cannot supply (`DW0873`).
    // Every other leg is a walk, and `DW0311` proves it over the geometry.
    let mut transport: BTreeMap<String, [i32; 3]> = BTreeMap::new();
    // Per-step transport marker, aligned with `steps`. Filled from `transport` via
    // each objective's recorded step index (gap 8).
    let mut transport_by_step: Vec<Option<[i32; 3]>> = vec![None; steps.len()];
    // A **party carry** a step's completion fires with no `when` on the way
    // (DSL v0.88, `link::party_landing`): every member is put on its mark, so
    // the party goes on from there, in the mark's area. Its seat is the step's
    // transport, and the area the next leg starts in is the mark's.
    let party_at: Vec<Option<(String, [i32; 3])>> = steps
        .iter()
        .map(|s| {
            crate::compiler::hold::completion_bundles(campaign, s)
                .into_iter()
                .rev()
                .find_map(|b| crate::compiler::link::party_landing(anchors, b))
        })
        .collect();
    // Where the party stands as it sets off for the next objective: the area,
    // and the objective whose completion can carry it out of there — `None` at
    // the campaign spawn, which is the whole of `DW0873`. `None` overall when
    // the world resolves no entry anchor at all: that campaign has no start to
    // measure a first leg from and `DW0345` is its refusal, not this one.
    let mut from: Option<(&str, Option<(&str, usize)>)> =
        start.as_ref().map(|(area, _)| (area.as_str(), None));
    for (id, area, idx) in &obj_areas {
        if let Some((prev_area, carrier)) = from
            && prev_area != area.as_str()
        {
            let Some((prev_id, prev_idx)) = carrier else {
                let (start_area, start_pos) = start.as_ref().expect("a leg has an origin");
                return Err(PlanError::new(
                    DW_SPAWN_LEG_CROSSES,
                    format!(
                        "the party begins this delve in area `{start_area}`, at \
                         [{sx}, {sy}, {sz}], and the first thing the critical path asks of \
                         them — objective `{id}` — stands in area `{area}`. Areas sit \
                         {sp} blocks apart across the void with no walkable link, so that \
                         is a crossing rather than a walk, and a crossing is carried by \
                         the completion of the objective the party leaves from. At the \
                         spawn they have completed nothing, so this one can be neither \
                         ridden nor walked and the delve cannot be started. Put the \
                         campaign's first beat where the party starts — set that quest's \
                         `area` to `{start_area}` in the quest plan — or start the delve \
                         where the beat already is, by listing `{area}` before \
                         `{start_area}` in `world.areas`; the delve starts in the first \
                         area that declares an entry point of its own, so `{area}` needs \
                         an anchor carrying `\"role\": \"{role}\"` to be that area",
                        sx = start_pos[0],
                        sy = start_pos[1],
                        sz = start_pos[2],
                        sp = AREA_SPACING,
                        role = AnchorRole::Entry,
                    ),
                ));
            };
            let Some(ResolvedAnchor::Point { pos, .. }) = anchors.entry_anchor(area) else {
                return Err(PlanError::new(
                    DW_CROSSING_NO_ENTRY,
                    format!(
                        "completing objective `{prev_id}` in area `{prev_area}` carries the \
                         party across to objective `{id}` in area `{area}` — areas sit \
                         {sp} blocks apart across the void with no walkable link, so the \
                         party has to be put down inside `{area}`, and {said}. Fix it \
                         where the anchors are declared: give the piece the party arrives \
                         in an anchor at that cell and put `\"role\": \"{role}\"` on it (in \
                         a pool, that is the prefab the layout is seeded from), or bind \
                         `{area}` to a prefab that already has one",
                        sp = AREA_SPACING,
                        role = AnchorRole::Entry,
                        said = match anchors.entry_anchor_name(area) {
                            // A named entry that is not a cell: a gate anchor
                            // declares a plane, and a body cannot be put down on
                            // a plane. Saying "declares no entry point" here
                            // would be false, and the author would go looking
                            // for the declaration they can see.
                            Some(name) => format!(
                                "`{area}` declares its entry as `{name}`, which resolves to a \
                                 region rather than to a cell — a body cannot be put down on a \
                                 plane"
                            ),
                            None => format!(
                                "nothing says where: no anchor in `{area}`'s prefab carries \
                                 `\"role\": \"{role}\"`, and an anchor's name is never \
                                 consulted for this",
                                role = AnchorRole::Entry,
                            ),
                        },
                    ),
                ));
            };
            if let Some((landed, cell)) = &party_at[prev_idx] {
                return Err(PlanError::new(
                    DW_PARTY_CARRY_CROSSED,
                    format!(
                        "completing objective `{prev_id}` carries the whole party to \
                         [{}, {}, {}] in area `{landed}` (a `teleport` with `from: \"party\"` \
                         in its bundle), and the next objective on the critical path, `{id}`, \
                         stands in area `{area}` — areas sit {sp} blocks apart across the void, \
                         so the compiler would also carry the party across to `{area}`'s entry \
                         point from the same completion, and one step cannot put the party in \
                         two places. Fault: a party carry and a crossing on one step. Remedy: \
                         put the teleport's mark in `{area}`, where the party is going, or \
                         remove the teleport and let the crossing carry the party",
                        cell[0],
                        cell[1],
                        cell[2],
                        sp = AREA_SPACING,
                    ),
                ));
            }
            transport.insert(prev_id.to_string(), *pos);
            transport_by_step[prev_idx] = Some(*pos);
        }
        let here = party_at[*idx]
            .as_ref()
            .map_or(area.as_str(), |(a, _)| a.as_str());
        from = Some((here, Some((id.as_str(), *idx))));
    }
    // Every other party carry a step performs: its landing is the step's
    // transport. A step a crossing already carries was refused above.
    for (k, landing) in party_at.iter().enumerate() {
        if let Some((_, cell)) = landing
            && transport_by_step[k].is_none()
        {
            transport_by_step[k] = Some(*cell);
        }
    }

    // DSL v0.4 per-step harness hint `sneak` (a stealth objective). The
    // cutscene hold is read off the finished step list ([`hold::after_holds`]).
    let mut sneak_by_step = vec![false; steps.len()];
    for (obj_id, _, step_idx) in &obj_areas {
        if let Some((_, obj)) = objective_quest(campaign, obj_id) {
            sneak_by_step[*step_idx] = obj.stealth();
        }
    }

    let mut obj_step: BTreeMap<String, usize> = obj_areas
        .iter()
        .map(|(id, _, idx)| (id.clone(), *idx))
        .collect();

    // An exercise step's transport is its landing (spec-0086 §5.2), marked on
    // the same per-step channel a crossing is, so every reader of visited
    // positions reads the leg after it as starting there.
    for (i, s) in steps.iter().enumerate() {
        if let Step::Loop { transport, .. } = s {
            transport_by_step[i] = Some(*transport);
        }
    }

    // ---- the links live at each step (spec-0083 §3.3) ----
    //
    // A link is live where the trigger's flag gate and every `when` on the way
    // to its teleport hold under the flags the party holds walking up to the
    // step, and every numeric term compares true against the writes the path
    // has performed by then — the same replay `DW0879` reads (`Flow::walk`).
    // Computed only when the campaign declares a link, so nothing else moves.
    let mut live_links_by_step: Vec<Vec<usize>> = vec![Vec::new(); steps.len()];
    if !links.is_empty() {
        let mut data_at: Vec<BTreeMap<String, Option<i64>>> = Vec::new();
        let mut walk = flow.walk_for(path);
        for st in &path.steps {
            data_at.push(
                walk.data()
                    .into_iter()
                    .map(|(k, v)| (k.to_string(), v))
                    .collect(),
            );
            walk.take(st);
        }
        for (k, live) in live_links_by_step.iter_mut().enumerate() {
            let Some(si) = si_start
                .iter()
                .rev()
                .find(|(_, first)| *first <= k)
                .map(|(si, _)| *si)
            else {
                continue;
            };
            let (Some(held), Some(data)) = (flags_at.get(si), data_at.get(si)) else {
                continue;
            };
            *live = links
                .iter()
                .enumerate()
                .filter(|(_, l)| l.flags_open(held) && l.state_open(data))
                .map(|(i, _)| i)
                .collect();
        }
    }

    // ---- the links the route proof took (spec-0083 §3.4) ----
    //
    // A performed trigger that carries is marked where it stands; a taken link
    // is a `trigger` step spliced directly in front of the leg it carries, in
    // the order taken. Every per-step vector and every step-index map is
    // re-indexed in the same pass, so the path is one path again.
    // A trigger the route proof performs from a cell of its own choosing,
    // outside every volume the step keeps out of (`DW0311`).
    for (&k, &cell) in &takes.stood {
        match steps.get_mut(k) {
            Some(Step::Trigger {
                stand: at, held, ..
            }) if at.is_none() => {
                *at = Some(cell);
                *held = takes.held.contains(&k);
            }
            // A lapse waited out aboard (spec-0135 §5): the wait is where the
            // party sits, as the route proof found it.
            Some(Step::Expire { pos, .. }) => *pos = cell,
            _ => {}
        }
    }
    // A lapse waited out aboard names the vehicle the route proof seated the
    // party in (spec-0135 §5).
    for (&k, &vi) in &takes.aboard {
        if let (Some(Step::Expire { aboard, .. }), Some(v)) = (steps.get_mut(k), vehicles.get(vi)) {
            *aboard = Some(v.id.clone());
        }
    }
    for (&k, &(li, stand)) in &takes.performed {
        if let (Some(Step::Trigger { stand: at, .. }), Some(l)) = (steps.get_mut(k), links.get(li))
        {
            *at = Some(stand);
            transport_by_step[k] = Some(l.to);
        }
    }
    if !takes.spliced.is_empty() || !takes.rides.is_empty() || !takes.leaves.is_empty() {
        let n = steps.len();
        let mut new_steps = Vec::with_capacity(n);
        let mut new_transport = Vec::with_capacity(n);
        let mut new_sneak = Vec::with_capacity(n);
        let mut new_live = Vec::with_capacity(n);
        let mut new_armed = Vec::with_capacity(n);
        let mut new_armed_ids = Vec::with_capacity(n);
        let mut new_unattended = Vec::with_capacity(n);
        let mut moved: Vec<usize> = Vec::with_capacity(n);
        let mut spliced_at: Vec<(String, usize)> = Vec::new();
        for (k, step) in steps.into_iter().enumerate() {
            // A ride on off the vehicle the party sat in for the act before
            // (spec-0135 §5) leads the leg: every link and ride it takes
            // starts where that ride leaves the party.
            if let Some(r) = takes.leaves.get(&k)
                && let Some(v) = vehicles.get(r.vehicle)
            {
                new_steps.push(ride_step(v, r));
                new_transport.push(None);
                new_sneak.push(false);
                new_live.push(live_links_by_step[k].clone());
                new_armed.push(armed_by_step[k].clone());
                new_armed_ids.push(armed_ids_by_step[k].clone());
                new_unattended.push(unattended_by_step[k].clone());
            }
            for &(li, stand) in takes.spliced.get(&k).into_iter().flatten() {
                let Some(l) = links.get(li) else { continue };
                spliced_at.push((l.trigger_id.clone(), new_steps.len()));
                new_steps.push(Step::Trigger {
                    trigger_id: l.trigger_id.clone(),
                    on: l.on,
                    anchor_id: l.anchor_id.clone(),
                    npc_id: l.npc_id.clone(),
                    assembly_id: l.assembly_id.clone(),
                    pos: l.body.first().copied().unwrap_or(stand),
                    range: l.range,
                    stand: Some(stand),
                    held: false,
                    block: pressed_block(campaign, &l.trigger_id),
                    item: None,
                });
                new_transport.push(Some(l.to));
                new_sneak.push(false);
                new_live.push(live_links_by_step[k].clone());
                new_armed.push(armed_by_step[k].clone());
                new_armed_ids.push(armed_ids_by_step[k].clone());
                new_unattended.push(unattended_by_step[k].clone());
            }
            if let Some(r) = takes.rides.get(&k)
                && let Some(v) = vehicles.get(r.vehicle)
            {
                new_steps.push(ride_step(v, r));
                new_transport.push(None);
                new_sneak.push(false);
                new_live.push(live_links_by_step[k].clone());
                new_armed.push(armed_by_step[k].clone());
                new_armed_ids.push(armed_ids_by_step[k].clone());
                new_unattended.push(unattended_by_step[k].clone());
            }
            moved.push(new_steps.len());
            new_steps.push(step);
            new_transport.push(transport_by_step[k]);
            new_sneak.push(sneak_by_step[k]);
            new_live.push(std::mem::take(&mut live_links_by_step[k]));
            new_armed.push(std::mem::take(&mut armed_by_step[k]));
            new_armed_ids.push(std::mem::take(&mut armed_ids_by_step[k]));
            new_unattended.push(std::mem::take(&mut unattended_by_step[k]));
        }
        for idx in obj_step.values_mut() {
            *idx = moved[*idx];
        }
        // Every trigger step moves with its step; a spliced link records the
        // first step that performs its trigger, which is what the region model
        // roots that trigger's openings at.
        for idx in trigger_step.values_mut().chain(press_at.values_mut()) {
            *idx = moved[*idx];
        }
        for (id, at) in spliced_at {
            let e = trigger_step.entry(id).or_insert(at);
            *e = (*e).min(at);
        }
        // spec-0086 × spec-0083: the loop half of this path was built in the
        // step space before any link was spliced; its seals and exercise
        // records move with their steps.
        spliced.reindex(&moved, new_steps.len());
        steps = new_steps;
        transport_by_step = new_transport;
        sneak_by_step = new_sneak;
        live_links_by_step = new_live;
        armed_by_step = new_armed;
        armed_ids_by_step = new_armed_ids;
        unattended_by_step = new_unattended;
    }

    // ---- where a party that fell comes back (spec-0153 §2) ----
    //
    // A wipe leaves the party on the seat of the checkpoint that reigns, or
    // where its own bundle then carries it: the step's transport, so every
    // reader of visited positions reads the leg after it as starting there. A
    // lapse waited right after it is waited there too.
    if let Some(seats) = wipes
        && steps.iter().any(|s| matches!(s, Step::Wipe { .. }))
    {
        for (k, cell) in seats(&steps, &replay.fired) {
            if let Some(Step::Wipe { seat, .. }) = steps.get_mut(k) {
                *seat = cell;
            }
            let lands = *transport_by_step[k].get_or_insert(cell);
            for s in steps[k + 1..].iter_mut() {
                match s {
                    Step::Expire {
                        pos, aboard: None, ..
                    } => *pos = lands,
                    s if s.pos().is_some() || matches!(s, Step::Wipe { .. }) => break,
                    _ => {}
                }
            }
        }
    }

    // A trigger performed in front of an objective is walked as part of the
    // walk to it, so it is walked as that objective declares: it takes the
    // `sneak` of the first step after it that is not a trigger (links spliced,
    // so a taken link's press is one of them).
    let mut walked_as = false;
    for k in (0..steps.len()).rev() {
        if matches!(steps[k], Step::Wipe { .. }) {
            // Nobody walks to a fall.
        } else if steps[k].trigger().is_some() {
            sneak_by_step[k] = walked_as;
        } else {
            walked_as = sneak_by_step[k];
        }
    }

    // Every cutscene a step's completion schedules, at any depth of its
    // bundles, read off the step list as it is exported (links spliced).
    let cutscene_by_step = crate::compiler::hold::after_holds(campaign, &steps);
    // A volume the party already stands in as a step begins — the cell the step
    // before it left the party on, a carry's landing, the spawn — is no volume
    // the step's walk can keep out of: whether it completes there was the
    // earlier step's, and the walk only leaves it.
    //
    // A trigger's volume is not dropped so: a body standing in it as its gate
    // opens fires it on the next tick, so a world that never performs it
    // cannot be walked from there, and the leg's proof says so.
    let mut at: Option<[i32; 3]> = start.map(|(_, p)| *p);
    for (k, s) in steps.iter().enumerate() {
        if let Some(cell) = at {
            armed_by_step[k].retain(|v| {
                v.is_trigger()
                    || !v
                        .completion
                        .possibly_completes_from(cell, f64::from(cell[1]))
            });
        }
        if let Some(p) = transport_by_step[k].or(s.stand()).or(s.pos()) {
            at = Some(p);
        }
    }
    // A step's own objective is due at it: the volume it walks INTO is its own.
    // An armed volume that meets a reach's own completes WITH it on arrival,
    // in the same tick, and not before it: the party arriving is the beat both
    // were authored for, so it is not one the walk keeps out of.
    //
    // A trigger the path performs — a `trigger` step, a mock of it — is the
    // path's to fire, and walked into where the path performs it: only the
    // triggers the path never performs are kept out of, at every step their
    // gate holds.
    let performed: BTreeSet<&str> = steps
        .iter()
        .filter_map(|s| match s {
            Step::Mock { act, .. } => Some(act.as_str()),
            s => s.trigger(),
        })
        .collect();
    // A trigger the path performs is the path's to fire from the step that
    // performs it on; before that step a body other than the party could
    // still fire it first, out of the order the path walks.
    let mut first_performed: BTreeMap<&str, usize> = BTreeMap::new();
    for (k, s) in steps.iter().enumerate() {
        let t = match s {
            Step::Mock { act, .. } => Some(act.as_str()),
            s => s.trigger(),
        };
        if let Some(t) = t {
            first_performed.entry(t).or_insert(k);
        }
    }
    for (k, u) in unattended_by_step.iter_mut().enumerate() {
        u.retain(|t| first_performed.get(t.as_str()).is_none_or(|&at| k < at));
    }
    let keep_out: Vec<Vec<crate::compiler::reach::KeepOut>> = steps
        .iter()
        .zip(armed_by_step)
        .map(|(s, armed)| {
            armed
                .into_iter()
                .filter(|v| {
                    if v.is_trigger() {
                        return !performed.contains(v.act.as_str());
                    }
                    Some(v.act.as_str()) != s.objective()
                        && match s {
                            Step::Reach { completion, .. } => !v.completion.meets(completion),
                            _ => true,
                        }
                })
                .collect()
        })
        .collect();
    let mut firing = PathFiring {
        obj_step,
        trigger_step,
        line_step: replay
            .line_at
            .iter()
            .map(|(line, (id, at))| {
                let steps = at
                    .iter()
                    .filter_map(|si| press_at.get(&(*si, id.clone())).copied());
                (line.clone(), steps.collect())
            })
            .collect(),
        consequences: replay.consequences,
        at_load: crate::compiler::condition::lines_at_load(campaign),
        trigger_debts,
        quests: path.quests.iter().cloned().collect(),
        fired: replay.fired,
        undecided: replay.undecided,
        talk_taken,
        data_before: replay.data_before,
        data_end: replay.data_end,
        branch_excluded,
        keep_out,
        armed: armed_ids_by_step,
        unattended: unattended_by_step,
    };
    region::keep_dated_consequences(campaign, &mut firing, npcs);
    Ok(CriticalPath {
        steps,
        live_links_by_step,
        transport,
        transport_by_step,
        sneak_by_step,
        cutscene_by_step,
        firing,
        loops: spliced,
    })
}

/// **Every effect line a path fires** — the input [`PathFiring::fires`] reads.
///
/// One walk of the replay under its **guaranteed** stance
/// ([`crate::compiler::flow::Flow::walk_performing`]): a flag an ambient producer
/// sets is held only once the path performs the trigger that owns it, and a
/// producer no trigger owns (a trap or timed-gate disarm, a purchase) is never
/// held. Each step's `fired`/`undecided` is the replay's own gate test where it
/// reaches each line — flags, and numeric terms against the value the walk holds
/// there. A trigger the path performs in front of a step (`due`) has its
/// `effects` fired by the same replay ([`crate::compiler::flow::Walk::probe`]) at
/// the state the walk holds there, and from then on its producers are credited.
/// A consequence whose gate a step's completion opens fires there by itself,
/// its bundle by the same probe.
fn path_fired_lines(
    campaign: &Campaign,
    flow: &crate::compiler::flow::Flow<'_>,
    path: &crate::compiler::flow::Playthrough,
    due: &BTreeMap<usize, Vec<Step>>,
) -> PathReplay {
    let mut data_before: BTreeMap<String, BTreeMap<String, Option<i64>>> = BTreeMap::new();
    let mut fired: BTreeSet<String> = BTreeSet::new();
    let mut undecided: BTreeSet<String> = BTreeSet::new();
    // A trigger's effect list and its root pointer, from the one root walk.
    let mut roots: BTreeMap<&str, (String, &[QuestEffect])> = BTreeMap::new();
    for_each_effect_root(campaign, &mut |site, list| {
        if let EffectRoot::Trigger(t) = site.root {
            roots.insert(t.id.as_str(), (site.path.clone(), list));
        }
    });
    // The triggers pressed in front of more than one step, whose lines are
    // dated press by press.
    let mut pressed_at: BTreeMap<&str, BTreeSet<usize>> = BTreeMap::new();
    for (si, steps) in due {
        for id in steps.iter().filter_map(Step::trigger) {
            pressed_at.entry(id).or_default().insert(*si);
        }
    }
    let mut line_at: BTreeMap<String, (String, BTreeSet<usize>)> = BTreeMap::new();
    let mut walk = flow.walk_performing();
    let mut consequences: BTreeMap<String, String> = BTreeMap::new();
    let waiting: Vec<(&str, Vec<delvewright_dsl::FlagId>)> = campaign
        .quests
        .content
        .triggers
        .iter()
        .filter(|t| flow.is_consequence(t.id.as_str()))
        .filter_map(|t| Some((t.id.as_str(), region::awaited_flags(campaign, t)?)))
        .collect();
    let holds = |walk: &crate::compiler::flow::Walk<'_, '_>, flags: &[delvewright_dsl::FlagId]| {
        flags.iter().all(|f| walk.flags().contains(f.as_str()))
    };
    for (si, step) in path.steps.iter().enumerate() {
        for performed in due.get(&si).into_iter().flatten() {
            // An act a debt performs by mock ([`triggers::acts_owed`]): its
            // bundle fired by the one gate test, its writes held from here.
            if let Step::Mock { act, .. } = performed {
                walk = walk.performing(act);
                continue;
            }
            let Some(trigger_id) = performed.trigger() else {
                continue;
            };
            if let Some((base, effs)) = roots.get(trigger_id) {
                let (f, u) = walk.probe(trigger_id, effs, base);
                if pressed_at.get(trigger_id).is_some_and(|p| p.len() > 1) {
                    for line in f.difference(&u) {
                        line_at
                            .entry(line.clone())
                            .or_insert_with(|| (trigger_id.to_string(), BTreeSet::new()))
                            .1
                            .insert(si);
                    }
                }
                fired.extend(f);
                undecided.extend(u);
            }
            walk.perform(trigger_id);
        }
        data_before.insert(step.objective.clone(), data_now(&walk));
        let shut: Vec<bool> = waiting.iter().map(|(_, f)| !holds(&walk, f)).collect();
        let taken = walk.take(step);
        fired.extend(taken.fired);
        undecided.extend(taken.undecided);
        for ((id, flags), was_shut) in waiting.iter().zip(shut) {
            if was_shut
                && holds(&walk, flags)
                && let Some((base, effs)) = roots.get(id)
            {
                let (f, u) = walk.probe(id, effs, base);
                fired.extend(f);
                undecided.extend(u);
                consequences.insert(id.to_string(), step.objective.clone());
            }
        }
    }
    PathReplay {
        fired,
        undecided,
        line_at,
        consequences,
        data_before,
        data_end: data_now(&walk),
    }
}

/// What [`path_fired_lines`] reads off one walk of the guaranteed replay.
struct PathReplay {
    fired: BTreeSet<String>,
    undecided: BTreeSet<String>,
    /// Each line a press of a trigger pressed in front of more than one step
    /// is sure to fire → the trigger, and the path steps it is fired in front
    /// of.
    line_at: BTreeMap<String, (String, BTreeSet<usize>)>,
    /// Consequence id → the objective whose completion opens its gate.
    consequences: BTreeMap<String, String>,
    data_before: BTreeMap<String, BTreeMap<String, Option<i64>>>,
    data_end: BTreeMap<String, Option<i64>>,
}

/// Every declared datum's value the walk holds now, by id.
fn data_now(walk: &crate::compiler::flow::Walk<'_, '_>) -> BTreeMap<String, Option<i64>> {
    walk.data()
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect()
}
