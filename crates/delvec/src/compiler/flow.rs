//! Branch-coherent campaign flow model — the sound half of the ADR-0005 static
//! layer, shared by [`crate::compiler::analyze`] (reachability diagnostics) and
//! [`crate::compiler::plan`] (critical-path export).
//!
//! ## Why this exists
//!
//! The completability proof used to run one monotone fixpoint over a single
//! **union** flag set: every `set-flag` anywhere in the campaign counted as an
//! unconditional producer. Three consequences, all unsound:
//!
//! 1. **Gated producers counted as unconditional.** A `set-flag` carrying
//!    `requires_flags`/`forbids_flags`, or one nested in an `on_caught` /
//!    `on_respawn` reaction bundle, was treated as always-produced — so a
//!    flag-gated objective downstream of it looked reachable when nothing on the
//!    quest DAG can actually produce that flag (false green).
//! 2. **Missing producer classes.** Flags set from an environment trigger, a
//!    dialogue option, or a trap `disarm` were invisible to the model, so
//!    legitimate content died as spurious `DW0203` (false red).
//! 3. **No branch model.** Two dialogue options on one node that set conflicting
//!    flags (`flag/wait` vs `flag/flee`) are mutually exclusive for a real
//!    player, yet the union model let a "playthrough" hold both — and the
//!    exported critical path walked *both* branches in one sequence, firing
//!    `campaign-complete` for one ending in the middle of the other.
//!
//! ## The model
//!
//! A **choice group** is a dialogue node's flag-setting options: taking one
//! option means not taking its siblings, so the options are XOR alternatives;
//! where no option of the node completes an objective, declining them all is an
//! alternative too (a player may walk away). A **world** picks one alternative per group; a
//! campaign has one world per point of the product (capped, see
//! [`MAX_WORLDS`]).
//!
//! Reachability is solved **per world**, by the same monotone fixpoint as
//! before, with a producer model that is conditional on its gating context:
//!
//! | Producer | Available when |
//! |----------|----------------|
//! | `set-flag` in `on_objective_complete[o]` | `o` is completable **and** every gate on the enclosing effect chain is satisfied |
//! | `set-flag` in a quest's `on_complete` | that quest completes, same gate rule |
//! | `set-flag` on a dialogue option | the option is reachable from its tree root through takeable options, and is the world's selected alternative of its group |
//! | `set-flag` in an environment trigger's effects | the trigger's own `requires_flags` are satisfied (a `strike`/`use`/`approach` trigger is player-initiated: ambient, no DAG position) |
//! | `set-flag` in a `traps[].payload` | the trap's `requires_flags` are satisfied (ambient, same reasoning: the party can always walk over and spring it) |
//! | a trap's `disarm.sets_flag` | the trap's `requires_flags` are satisfied (ambient, same reasoning) |
//! | a timed gate's `disarm.sets_flag` | always (ambient — the jam lever is an optional player action) |
//! | `set-flag` in an `on_respawn` / `on_caught` reaction bundle | **never** — reaction bundles fire at statically unknowable times, so they are not producers (the conservative stance [`crate::compiler::continuity`] already takes), whether the bundle is rooted in the quests stage or hung off a dialogue option's `set-checkpoint` |
//!
//! The effect-root and field rows of that table are not this module's: they
//! are [`delvewright_dsl::producers::flag_producers`], the one producer table,
//! which the layout graph's closure reads too, so a producer this model counts
//! is a producer the graph counts. The dialogue row is this module's branch
//! model.
//!
//! Which effect **lists** those rows range over is not this module's to decide:
//! both the producer table and the reader inventory
//! ([`gate_flags`]) walk [`crate::compiler::plan::for_each_effect_root`], the single
//! enumeration of the five roots emission can lower an effect from. A
//! hand-listed subset is what lets a `set-flag` in a `traps[].payload` be no
//! producer *anywhere* in the proof while the emitted
//! `trap_fire_<trap>.mcfunction` sets it, and keeps a `requires_flags` inside
//! such a payload out of the branch model. The table above is a **policy** per
//! root; the roots themselves are inherited.
//!
//! A quest/objective is reported unreachable only when it is unreachable in
//! **every** world, so the branch model can only ever make `DW0202`/`DW0203`
//! *more* precise, never looser.
//!
//! `forbids_flags` stays deliberately ignored for *producibility* (the
//! documented v0.6 stance: whether a forbidden flag happens to be set depends on
//! play order, which the existence fixpoint does not model). The compensating
//! stronger check is the **path replay** below, which does have a concrete
//! order and enforces every negative gate at its real position.
//!
//! ## Path replay (`DW0204`)
//!
//! [`Flow::playthrough`] extracts a single consistent playthrough — one world,
//! the quests that complete in it, their objectives in `after` order, and for
//! each `talk-to` the completing dialogue option that belongs to that world.
//! [`Flow::replay`] then walks that sequence step by step through the flag /
//! objective / quest state machine and proves each step is activatable and
//! completable *at its position*, and that `campaign-complete` fires exactly at
//! the final step. A failure is `DW0204` naming the first incoherent step.
//!
//! ## Optional participation
//!
//! The owner's contract is that **the mainline must be completable with zero
//! optional participation**: side content may never gate it. The **mainline** is
//! the critical path [`Flow::playthrough`] exports — exactly the participation the
//! campaign requires to reach `campaign-complete`; anything else the player may do
//! is optional. [`Flow::replay`] credits only the mainline's own producers (the
//! taken dialogue option's flags, on-path bundles, and ambient trigger/trap flags a
//! player can always fire), so a mainline objective gated on a flag only an
//! off-path quest or an unselected option sets is `DW0204`. The
//! participation-minimal walk is the replay.
//!
//! There is no order half to prove any more (spec-0093 §6.3). Every objective
//! driver the compiler emits — the dialogue button that fires
//! `complete-objective` included — goes through the emitter's `pending_guard`
//! (quest active ∧ `after` complete ∧ `requires_flags` ∧ `forbids_flags` ∧
//! `requires_state` ∧ not yet complete), so a button that would walk the party
//! past a load-bearing beat is not drawn until that beat is done. The island's
//! owner-hit softlock — "Lead on." (completing `obj/climb-out`) beside "We
//! climb." (completing `obj/muster`) from campaign start — is dissolved by that
//! guard rather than reported by a rule.

use delvewright_dsl::Verb;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

mod plays;
mod story;
pub use plays::{ItemSupply, Owed, PlayDebt, PlayDebts, PlaySupply, Supply};
pub use story::{
    BranchSearch, DeedGates, Elective, SearchedBranch, StoryModel, StoryRun, StoryWorld, Target,
    WorldOrigin,
};

use delvewright_dsl::{
    Campaign, CompareOp, DialogueEffect, Objective, QuestEffect, StateCompare, StateScope,
    StateWrite, Trigger,
};
use delvewright_dsl::{DwCode, ExitTier};

delvewright_dsl::dw_code! {
    /// Objective-path incoherence (the replay check).
    pub const DW_PATH_INCOHERENT: DwCode = DwCode::new("DW0204", ExitTier::Analysis, Kind::Claim(Claim::Completable));
}

delvewright_dsl::dw_code! {
    /// A forced-path numeric gate the path itself has already made unsatisfiable.
    pub const DW_STATE_GATE_CLEARED: DwCode = DwCode::new("DW0879", ExitTier::Analysis, Kind::Claim(Claim::Attainable));
}

/// Upper bound on enumerated branch worlds. The product of the *flag-reading*
/// choice groups' arities; groups past the bound stay **unconstrained** (all
/// their alternatives selectable at once — exactly the pre-branch-model
/// behavior), so a pathological campaign degrades to the old precision rather
/// than to a wrong verdict.
pub const MAX_WORLDS: usize = 512;

// ---------------------------------------------------------------------------
// model
// ---------------------------------------------------------------------------

/// A flag produced by some effect, plus the conjunction of flag gates on the
/// effect chain that produces it.
#[derive(Clone, Debug, serde::Serialize)]
struct GatedFlag {
    flag: String,
    requires: Vec<String>,
    /// The environment trigger whose effects produce it, when it is one. A
    /// trigger is ambient only in the sense that nothing on the quest DAG orders
    /// it: somebody still has to strike, use, approach or hit it, and
    /// [`Flow::act_debts`] is where the path is made to say who and when.
    trigger: Option<String>,
    /// The ambient act that fires it, by id (spec-0108 §4.3) — a trigger, a
    /// trap's payload or disarm, a timed gate's disarm, a shortcut's unlock, a
    /// shop offer, an `on_kill`. `None` for a quest bundle's producer, which
    /// a story world performs or skips with its quest.
    act: Option<String>,
    /// The play whose `then` this row is, when it is one (spec-0147 §4.2):
    /// the term a step that waits on a stated condition reads
    /// ([`delvewright_dsl::stated_term`]), credited wherever the play's
    /// `given` lets it be performed — by every stance, the guaranteed one
    /// included, since a path performs the play where it is owed.
    play: Option<String>,
    /// Credited only in a story world that performs its act (spec-0108 §4.1):
    /// an `on_kill` producer, which today's model never credits (no kill is
    /// forced) and a story world credits exactly when it performs the kill.
    story_only: bool,
}

/// Whether today's model credits `g` at all: every producer but the ones only
/// a story world can perform.
fn default_credit(g: &GatedFlag) -> bool {
    !g.story_only
}

/// One dialogue option, flattened.
#[derive(Clone, Debug, serde::Serialize)]
struct OptModel {
    /// Flat 1-based index over `(node, option)` in declaration order — the same
    /// enumeration `plan::OptionPlan::n` uses, so the two agree by construction.
    n: usize,
    node: usize,
    next: Option<String>,
    requires: Vec<String>,
    forbids: Vec<String>,
    sets: Vec<String>,
    completes: Vec<String>,
}

/// One NPC's dialogue tree, flattened.
#[derive(Clone, Debug, serde::Serialize)]
struct TreeModel {
    npc: String,
    root: String,
    node_ids: Vec<String>,
    index: BTreeMap<String, usize>,
    options: Vec<OptModel>,
}

/// A dialogue node some quest's `cast` ledger opens for an NPC — the second
/// kind of entry point a body offers, beside the tree's own stage-6 `root`.
///
/// A ledger root is not a shortcut into the tree: right-click opens it
/// *directly* for that quest's duration, so a node whose only entry is one of
/// these is reachable, and the flags its options set are producible. That is
/// the whole point of the ledger (spec-0020) — an NPC's right-click being a
/// different scene per quest.
#[derive(Clone, Debug, serde::Serialize)]
struct CastRoot {
    /// The quest whose ledger declares it: the root is live only once this
    /// quest has begun.
    quest: String,
    /// The node id the right-click opens.
    root: String,
    /// The placement's own `requires_flags`. A per-branch cast clause is gated
    /// on the branch's flag, which is what makes a ledger root open a node in
    /// **some worlds and not others**.
    requires: Vec<String>,
}

/// One XOR alternative of a [`ChoiceGroup`]: a flag-setting option.
#[derive(Clone, Debug, serde::Serialize)]
struct Alt {
    n: usize,
    flags: Vec<String>,
}

/// A dialogue node whose options set conflicting flags — a branch point.
#[derive(Clone, Debug, serde::Serialize)]
struct ChoiceGroup {
    alts: Vec<Alt>,
}

/// A state an objective can be pending in: the quests begun and the flags set
/// ([`Flow::settled_while_pending`]).
pub type PendingState = (BTreeSet<String>, BTreeSet<String>);

/// What a fixpoint holds back ([`Flow::settled_while_pending`]).
#[derive(Clone, Debug, Default)]
struct Held {
    /// The objective that never completes.
    objective: Option<String>,
    /// Flags that are never set: every bundle that would set one does not
    /// fire, so nothing it opens or completes happens either.
    flags: BTreeSet<String>,
    /// The flags the same world sets with nothing held back: what decides
    /// whether a gated row of a bundle can set a flag of [`Self::flags`].
    settable: BTreeSet<String>,
}

impl Held {
    /// Whether a bundle's rows can set a held flag in this world.
    fn stops(&self, rows: Option<&Vec<GatedFlag>>) -> bool {
        rows.into_iter().flatten().any(|g| {
            self.flags.contains(&g.flag) && g.requires.iter().all(|f| self.settable.contains(f))
        })
    }
}

/// A branch world: per choice group, the selected alternative, or `None` for an
/// unconstrained group (every alternative selectable — see [`MAX_WORLDS`]).
type World = Vec<Option<usize>>;

/// What one world's fixpoint proved.
#[derive(Clone, Debug, Default)]
struct Solution {
    active: BTreeSet<String>,
    completable: BTreeSet<String>,
    completed: BTreeSet<String>,
    flags: BTreeSet<String>,
    /// `talk-to` objective id → the flat dialogue option index that completes it
    /// in this world.
    talk_option: BTreeMap<String, usize>,
    /// The quorum members this world lapses (spec-0134 §7): settled when their
    /// quorum holds, with no act and no completion bundle — no path step.
    lapsed: BTreeSet<String>,
}

/// **Why a step cannot be completed now**: the first conjunct of the
/// replay's per-step test ([`Walk::blocked`]) that fails.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub enum Blocked {
    /// Its quest does not exist.
    NoQuest,
    /// It is not an objective of its quest.
    NoObjective,
    /// Its quest is not running.
    Inactive,
    /// This plain `after` prerequisite is not settled.
    After(String),
    /// A quorum of its `after` does not hold; the members of its quorums.
    Quorum(Vec<String>),
    /// This flag of its gate is not held.
    Requires(String),
    /// This flag its gate forbids is held.
    Forbids(String),
    /// No option of this NPC completes it in the world.
    NoOption(String),
    /// The completing option of this NPC is not reachable.
    Option(String),
    /// This entry deed due in front of it cannot be performed.
    Deed(String),
    /// It waits on this stated condition (spec-0147 §4.2), and no play that
    /// names it can be performed here: `why` names each play and the first
    /// term of its `given` that does not hold.
    Unplayed {
        /// The stated condition.
        condition: String,
        /// Each play that names it, with the term of its `given` that fails.
        why: String,
    },
}

impl Blocked {
    /// The words the replay's refusal says this in.
    fn why(&self, st: &PathStep) -> String {
        match self {
            Blocked::NoQuest => format!("its quest `{}` does not exist", st.quest),
            Blocked::NoObjective => "it is not an objective of its quest".to_string(),
            Blocked::Inactive => format!(
                "its quest `{}` is not active yet — nothing earlier on the path completes the \
                 quest its trigger names",
                st.quest
            ),
            Blocked::After(a) => {
                format!("its `after` prerequisite `{a}` has not been completed at this point")
            }
            Blocked::Quorum(_) => "its `after` quorum does not hold at this point — too few of \
                                   its members are done"
                .to_string(),
            Blocked::Requires(f) => format!(
                "it requires `{f}`, which nothing earlier on the path sets (a mutually exclusive \
                 branch produces it)"
            ),
            Blocked::Forbids(f) => {
                format!("it forbids `{f}`, which an earlier step on the path has already set")
            }
            Blocked::NoOption(npc) => {
                format!("no dialogue option of `{npc}` completes it in the chosen branch")
            }
            Blocked::Option(npc) => format!(
                "the completing dialogue option of `{npc}` is not reachable at this point — a \
                 node or option on the way to it is still flag-gated"
            ),
            Blocked::Deed(act) => format!(
                "the entry deed `{act}` its world performs in front of it cannot be performed \
                 here: the act's own gate is shut"
            ),
            Blocked::Unplayed { condition, why } => format!(
                "it waits on `{condition}`, a condition only a play states, and no play that \
                 names it can be performed here: {why}. A path performs a play in front of the \
                 step that waits on its condition, where the play's `given` holds — make it hold \
                 there, or move the step behind what sets it"
            ),
        }
    }
}

/// What [`Flow::step_legality_reads`] answers: every input a step's legality reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StepReads {
    /// Quests whose activity it reads.
    pub quests: BTreeSet<String>,
    /// Objectives whose status it reads (its own among them).
    pub objectives: BTreeSet<String>,
    /// Flags that must be held.
    pub requires: BTreeSet<String>,
    /// Flags that must not be held.
    pub forbids: BTreeSet<String>,
    /// Data a gate compares.
    pub data: BTreeSet<String>,
}

/// One objective on the exported critical path.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct PathStep {
    /// The stage-5 quest the objective belongs to.
    pub quest: String,
    /// The objective id.
    pub objective: String,
    /// For a `talk-to`, the flat dialogue option index (`plan::OptionPlan::n`)
    /// the path takes — the completing option consistent with the chosen world.
    pub talk_option: Option<usize>,
}

/// A single branch-consistent playthrough: the quests that complete in the
/// chosen world, and their objectives in a legal order.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Playthrough {
    /// Completing quests in `depends_on` topological order.
    pub quests: Vec<String>,
    /// Every objective of those quests, in path order.
    pub steps: Vec<PathStep>,
    /// `true` if the stage-4 `depends_on` graph did not fully linearize (a cycle
    /// `DW0130` should have rejected) — the caller raises its own internal
    /// invariant error.
    pub cyclic: bool,
    /// `true` when no branch completes the finale (already `DW0201`) and this is
    /// the degenerate whole-closure fallback rather than a proven playthrough.
    pub degenerate: bool,
    /// The story world this playthrough walks (spec-0108 §4), when it is one:
    /// its participation and the elective ambient acts it performs in front of
    /// which steps. `None` for today's playthroughs.
    pub story: Option<std::sync::Arc<StoryCtx>>,
}

impl Playthrough {
    /// Whether this playthrough's story world expires `objective` (spec-0133
    /// §5): the step for it is waited out, never performed.
    pub fn expires(&self, objective: &str) -> bool {
        self.story.as_ref().is_some_and(|s| {
            s.performs
                .contains(&delvewright_dsl::producers::expiry_act(objective))
        })
    }
}

/// A story world's run, as a playthrough carries it (spec-0108 §4.1, §4.3).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct StoryCtx {
    /// The elective acts the world performs, by id.
    pub performs: BTreeSet<String>,
    /// Each elective ambient act the run performs, with the index of the step
    /// it is performed in front of — the world's **entry deeds**.
    pub deeds: Vec<(usize, String)>,
    /// Each dialogue option the path takes that completes no objective, with
    /// the index of the step it is taken in front of: the option the world's
    /// selection chose, and an option a step's flag is owed to
    /// ([`Flow::story_debts`]).
    pub choices: Vec<(usize, PathChoice)>,
    /// Each environment trigger the path performs to pay a flag a step reads,
    /// in path order — what [`Flow::act_debts`] answers for this world.
    pub triggers: Vec<ActDebt>,
    /// The path position of each objective on the path: what the index of a
    /// deed or a choice names. A deed or a choice belongs to the STEP at that
    /// index, so a walk in another order ([`Walk`]) performs it in front of
    /// that objective's step, wherever the order puts it.
    pub slots: BTreeMap<String, usize>,
    /// The deeds a debt of the path performs ([`Flow::story_debts`]): proven
    /// performable where they stand by the debt walk, so their own gate is not
    /// read again ([`Flow::deed_performable`]).
    pub owed: BTreeSet<String>,
    /// Every act the run placed as a deed, performed or not: each writes
    /// nothing until a walk performs it ([`Flow::deed_credit`]) — so one whose
    /// gate was shut where it stands writes nothing at all.
    pub held: BTreeSet<String>,
}

impl StoryCtx {
    /// The entry deeds due in front of `step` (spec-0108 §4.1), in the order the
    /// world performs them: those whose index is `step`'s place on the path.
    pub fn deeds_before<'s>(&'s self, step: &str) -> impl Iterator<Item = &'s str> + 's {
        let at = self.slots.get(step).copied();
        self.deeds
            .iter()
            .filter(move |(i, _)| Some(*i) == at)
            .map(|(_, a)| a.as_str())
    }

    /// The triggers the path performs for a flag in front of `step`
    /// ([`Self::triggers`]), each once.
    pub fn presses_before(&self, step: &str) -> BTreeSet<&str> {
        let at = self.slots.get(step).copied();
        self.triggers
            .iter()
            .filter(|d| Some(d.step) == at)
            .map(|d| d.act.as_str())
            .collect()
    }

    /// Whether a deed or a choice is due in front of `step`.
    pub fn fronts(&self, step: &str) -> bool {
        self.deeds_before(step).next().is_some() || self.choices_before(step).next().is_some()
    }

    /// The dialogue choices due in front of `step`, as [`Self::deeds_before`].
    pub fn choices_before<'s>(&'s self, step: &str) -> impl Iterator<Item = &'s PathChoice> + 's {
        let at = self.slots.get(step).copied();
        self.choices
            .iter()
            .filter(move |(i, _)| Some(*i) == at)
            .map(|(_, c)| c)
    }
}

/// A dialogue option a story world's path takes that completes no objective
/// (a `talk-to` step with no objective of its own).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
pub struct PathChoice {
    /// The NPC whose tree holds the option.
    pub npc: String,
    /// The option's flat 1-based index across that NPC's tree.
    pub n: usize,
    /// The flags the option sets.
    pub sets: Vec<String>,
}

/// The evolving state of one playthrough replay: which flags are set, which
/// objectives/quests are done, which quests are active, and what each declared
/// datum holds.
#[derive(Clone, Debug, Default, serde::Serialize)]
struct ReplayState {
    flags: BTreeSet<String>,
    done_obj: BTreeSet<String>,
    done_quest: BTreeSet<String>,
    active: BTreeSet<String>,
    /// Quests a story world does not perform (spec-0108 §4.1): never
    /// activated, so nothing of them fires. Empty outside a story world.
    barred: BTreeSet<String>,
    /// The limited objectives a story world expires (spec-0133 §5): settled at
    /// their step by the clock, firing `on_expire` instead of their completion
    /// bundle. Empty outside a story world.
    expired: BTreeSet<String>,
    /// The quorum members this walk has lapsed (spec-0134 §7): settled the
    /// moment their quorum held, their completion bundle never fired.
    lapsed: BTreeSet<String>,
    /// The objectives a `fail-objective` this walk fired has failed: settled
    /// by the story, their completion bundle and their `on_expire` never
    /// fired. Their step is a step the party does not perform.
    failed: BTreeSet<String>,
    /// What the party held the moment each final scene began to fire
    /// (spec-0108 §4.2), keyed by the scene list's pointer — the flags and
    /// every datum's value, read before the scene's own lines run.
    scene_at: BTreeMap<String, SceneState>,
    /// Every declared datum's value at this point of the walk. A datum no
    /// ordered walk can date is [`Datum::Undatable`] from the start and stays
    /// that way — see [`Flow::undatable`].
    state: BTreeMap<String, Datum>,
    /// Per datum, the writes this walk has applied to it, in the order it
    /// applied them. The blame a refusal names.
    wrote: BTreeMap<String, Vec<StateWriteRecord>>,
    /// Writes to a datum this walk deliberately did not apply, in path order —
    /// a write whose own gate was open to question at the moment it was reached.
    /// Their presence is what withholds a refusal, so they are recorded rather
    /// than dropped.
    unapplied: BTreeSet<String>,
    /// The JSON pointer of every effect the last step fired — its gate held
    /// where the replay reached it — in firing order. Cleared at each step.
    fired: Vec<String>,
    /// The subset of `fired` whose gate held only because a numeric term read
    /// an undatable datum: the replay walks on through it (withholding a
    /// producer is the unsound direction there), and a proof that asks whether
    /// the line is FORCED must not read it as such. Cleared at each step.
    undecided: Vec<String>,
}

/// What a final scene read when it began to fire (spec-0108 §4.2).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct SceneState {
    /// The flags held.
    pub flags: BTreeSet<String>,
    /// Every declared datum's value; `None` where no ordered walk names it.
    pub data: BTreeMap<String, Option<i64>>,
}

/// One datum's value during a replay.
///
/// **`Undatable` is not "we did not look".** It is the model saying that no
/// ordered walk of the campaign can name this datum's value at a given beat,
/// because something writes it at a moment nothing in the document orders — an
/// ambient producer the party may fire any number of times, a reaction bundle
/// that runs when somebody dies, or a stake a death forfeits. The conservative
/// direction is the only sound one here: a comparison against an undatable
/// value is never refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
enum Datum {
    /// The walk knows this value exactly.
    Known(i64),
    /// No ordered walk can name it — see [`Flow::undatable`].
    Undatable,
}

impl Datum {
    /// Does this value satisfy `cmp`? `None` when the value is undatable, which
    /// is the only answer that is neither yes nor no.
    fn satisfies(self, cmp: &StateCompare) -> Option<bool> {
        let Datum::Known(v) = self else {
            return None;
        };
        Some(i32::try_from(v).is_ok_and(|v| cmp.holds(v)))
    }

    /// The value after `w` is applied. `initial` is the datum's declared
    /// starting value, which is also what `clear-state` returns it to.
    ///
    /// **Undatable absorbs, including under `set-state` and `clear-state`.** A
    /// write that pins a value pins it only until the next undated write, and an
    /// undated write is by definition one that can land at any moment — the one
    /// after this beat included. A `set-state 2` on a datum a death forfeits
    /// says nothing about what the datum holds four beats later, so treating it
    /// as freshly known would manufacture exactly the certainty
    /// [`Flow::undatable`] exists to refuse.
    fn write(self, w: StateWrite, initial: i64) -> Datum {
        let Datum::Known(v) = self else {
            return Datum::Undatable;
        };
        match w {
            StateWrite::Set(n) => Datum::Known(i64::from(n)),
            StateWrite::Clear => Datum::Known(initial),
            StateWrite::Add(n) => Datum::Known(v + i64::from(n)),
        }
    }
}

/// One write a replay applied to a datum: which beat performed it, what it did,
/// and what the datum held afterwards.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
struct StateWriteRecord {
    /// The beat whose bundle carried the write.
    beat: Beat,
    /// 1-based path position of that beat.
    position: usize,
    /// The verb, for the message (`set-state` / `add-state` / `clear-state`).
    verb: &'static str,
    /// What the datum held once the write had been applied.
    after: Datum,
}

/// A beat that can write a datum during a replay — the two dated effect roots.
///
/// This is the vocabulary the ORDER is expressed in: a refusal is only sound
/// where every write the walk applied is forced, by the campaign's own `after`
/// and `quest-complete` chains, to happen before the gate that reads it. See
/// [`Flow::forced_before`].
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
enum Beat {
    /// A quest's `on_objective_complete[<objective>]` bundle.
    Objective(String),
    /// A quest's `on_complete` bundle — after every objective of that quest, and
    /// before every beat of every quest it triggers.
    QuestComplete(String),
    /// An environment trigger's `effects`, fired where the path performs it
    /// ([`Walk::probe`]).
    Trigger(String),
}

impl Beat {
    /// How a message names this beat.
    fn phrase(&self) -> String {
        match self {
            Beat::Objective(o) => format!("`{o}`'s completion bundle"),
            Beat::QuestComplete(q) => format!("`{q}`'s `on_complete` bundle"),
            Beat::Trigger(t) => format!("trigger `{t}`'s effects"),
        }
    }
}

/// A proven n-agent division of labour (spec-0018).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Division {
    /// The AND-join objective whose arms the party splits.
    pub join: String,
    /// The arms assigned to each agent (`agents.len() == min_players`), by the
    /// deterministic round-robin over the join's free arms.
    pub agents: Vec<Vec<String>>,
}

/// Why a declared party size has no division of labour to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DivisionFailure {
    /// The declared `min_players`.
    pub party: usize,
    /// The most independently-reachable arms any single AND-join offers.
    pub widest: usize,
    /// The join that offered them (`None` when the campaign has no AND-join).
    pub join: Option<String>,
}

impl DivisionFailure {
    /// The `DW0358` diagnostic message.
    pub fn message(&self) -> String {
        let n = self.party;
        match &self.join {
            Some(j) => format!(
                "`min_players: {n}` declares a delve that REQUIRES {n} players, but no AND-join \
                 in the campaign gives {n} of them independent work: the widest join (`{j}`) \
                 offers only {} arm(s) that are reachable at the same moment — the rest wait on a \
                 sibling arm, a flag an earlier arm sets, or a quest that is not active yet. \
                 Split one beat into {n} `after`-arms that are each completable from the join's \
                 frontier, or lower `min_players`",
                self.widest
            ),
            None => format!(
                "`min_players: {n}` declares a delve that REQUIRES {n} players, but the campaign \
                 has no AND-join at all — every objective has at most one `after` prerequisite, \
                 so the whole delve is one serial chain that a single player walks. Give the \
                 party parallel work (an objective with {n} `after` arms in {n} places), or lower \
                 `min_players`"
            ),
        }
    }
}

/// One flag the exported path reads that only an ambient act produces, and
/// the act the path performs to produce it ([`Flow::act_debts`]).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct ActDebt {
    /// Index into [`Playthrough::steps`] of the first step that reads the flag
    /// (for a chain, the flag the chain's last payment pays).
    pub step: usize,
    /// The act the path performs, before that step, to pay it: a trigger's id,
    /// or another ambient act's (`flow::story` act ids — a shop offer, a trap's
    /// payload, a disarm, a shortcut's unlock).
    pub act: String,
    /// The flag it pays.
    pub flag: String,
}

/// One step of a branch's compiled play order (spec-0025), with the state
/// transition it caused.
#[derive(Clone, Debug)]
pub struct JournalStep {
    /// The quest the objective belongs to.
    pub quest: String,
    /// The objective completed at this step.
    pub objective: String,
    /// For a `talk-to`, the flat dialogue option index taken.
    pub talk_option: Option<usize>,
    /// Quests that became active at this step.
    pub opened: Vec<String>,
    /// Quests that completed at this step.
    pub completed: Vec<String>,
    /// Flags held when the step began.
    pub flags_before: BTreeSet<String>,
    /// Flags held once the step's bundles have fired.
    pub flags_after: BTreeSet<String>,
    /// The JSON pointer of every effect this step fired — the objective's
    /// bundle and the `on_complete` of every quest it completed, nested lists
    /// included — read by the replay's own gate test where it reached each one.
    /// The one answer to "did this beat play", which the chronicle reads.
    pub fired: BTreeSet<String>,
    /// `fired` in the order the replay fired it: each list's lines in declared
    /// order, a nested list (a `sequence` step, an `on_arrive`) right after the
    /// line that holds it. Read where the order of lifecycle lines matters
    /// ([`crate::compiler::presence`]).
    pub fired_in_order: Vec<String>,
    /// The members of `fired` whose gate held only on an undatable numeric
    /// term — played by the replay, never forced (`plan::firing_of`).
    pub undecided: BTreeSet<String>,
    /// A story world's entry deeds performed in front of this step (spec-0108
    /// §4.1), in order: each elective ambient act by id, with the pointer of
    /// every effect its bundle fired. Empty outside a story world.
    pub deeds: Vec<(String, Vec<String>)>,
    /// A story world's dialogue choices taken in front of this step
    /// ([`StoryCtx::choices`]) — the options its path takes that complete no
    /// objective — in the order the walk takes them, ahead of the deeds: each
    /// by its NPC and the option's flat index. Empty outside a story world.
    pub choices: Vec<(String, usize)>,
}

/// One play order under construction ([`Flow::walk`]): the replay state
/// machine, advanced one chosen step at a time. Cloning it is how a caller
/// looks one step ahead.
#[derive(Clone)]
pub struct Walk<'f, 'a> {
    flow: &'f Flow<'a>,
    st: ReplayState,
    complete_at: Option<(usize, String)>,
    /// Steps taken so far.
    taken: usize,
    /// Which ambient producers this walk credits. `None` is the replay's own
    /// stance — every producer whose gate holds, because a player CAN fire it.
    /// `Some(performed)` is the guaranteed stance ([`Flow::walk_performing`]):
    /// only the producers of the triggers the path has performed so far, and no
    /// other ambient producer at all (a trap disarm, a timed gate's disarm, a
    /// purchase are acts nothing forces).
    performed: Option<BTreeSet<String>>,
    /// The story world this walk plays (spec-0108 §4.1): what it credits, and
    /// the entry deeds it performs in front of which steps. `None` outside one.
    story: Option<std::sync::Arc<StoryCtx>>,
    /// The entry deeds this walk has performed so far: a deed's producers are
    /// credited from the step it is performed at, never before.
    deeds_done: BTreeSet<String>,
}

impl Walk<'_, '_> {
    /// Whether this walk credits ambient producer `g` now.
    fn credits(&self, g: &GatedFlag) -> bool {
        let stance = match &self.performed {
            None => default_credit(g),
            // A consequence (spec-0145 §5.3) is performed by nobody: it fires
            // by itself wherever its gate holds. A play's term (spec-0147
            // §4.2) is paid where a step waits on it, by the play the path
            // performs there.
            Some(done) => {
                g.play.is_some()
                    || g.trigger
                        .as_ref()
                        .is_some_and(|t| done.contains(t) || self.flow.consequences.contains(t))
            }
        };
        match &self.story {
            None => stance,
            // A story world credits what it performs (spec-0108 §4.1): an
            // elective act's producer only when the act is in its participation,
            // a forced one wherever its gate holds, as today.
            // A deed's producers are credited from the step it is performed
            // at, never before (`Flow::run_story`).
            Some(ctx) => match &self.performed {
                None => self
                    .flow
                    .deed_credit(g, &ctx.performs, &ctx.held, &self.deeds_done),
                Some(_) => stance,
            },
        }
    }

    /// The path performs trigger `id` here: its producers are credited (to
    /// fixpoint, under their own gates), a `once` trigger's from now on and a
    /// repeatable one's here ([`Self::spend`]). A no-op on a walk that
    /// already credits every producer.
    pub fn perform(&mut self, id: &str) {
        let Some(done) = self.performed.as_mut() else {
            return;
        };
        done.insert(id.to_string());
        self.saturate();
        self.spend(id);
    }

    /// **What a press did is judged where it was made**: a repeatable
    /// trigger's producers are credited at the press and at no later state —
    /// what a press gives only later is given by another press
    /// ([`Flow::act_debts`]).
    fn spend(&mut self, id: &str) {
        if self.flow.pressed_again(id)
            && let Some(done) = self.performed.as_mut()
        {
            done.remove(id);
        }
    }

    /// The dialogue options the path takes in front of `step`
    /// ([`StoryCtx::choices`]): their flags set, then every producer this walk
    /// credits saturated.
    fn take_choices(&mut self, ctx: &StoryCtx, step: &PathStep) {
        let mut any = false;
        for c in ctx.choices_before(&step.objective) {
            self.st.flags.extend(c.sets.iter().cloned());
            any = true;
        }
        if any {
            let mut flags = std::mem::take(&mut self.st.flags);
            self.flow
                .saturate_ambient_with(&mut flags, &|g: &GatedFlag| self.credits(g));
            self.st.flags = flags;
        }
    }

    /// The triggers the path performs for a flag in front of `step`
    /// ([`StoryCtx::presses_before`]) write their data: their flags are
    /// credited by their producers, their data by nothing else. A deed is
    /// performed as one, and a trigger this walk performed itself has written.
    fn press_due(&mut self, ctx: &StoryCtx, step: &PathStep) {
        for t in ctx.presses_before(&step.objective) {
            if !ctx.held.contains(t) && !self.deeds_done.contains(t) {
                self.flow.write_data(&mut self.st, t, self.taken + 1);
            }
        }
    }

    /// This walk with the triggers its story world performs for a flag in
    /// front of `step` pressed ([`Self::press_due`]). The walk itself when none
    /// is due there.
    pub fn with_due_presses(&self, step: &PathStep) -> Self {
        let mut ahead = self.clone();
        if let Some(ctx) = self.story.clone() {
            ahead.press_due(&ctx, step);
        }
        ahead
    }

    /// The choices and entry deeds due in front of `step` — the place on the
    /// path the world gave them, whatever order this walk is in — performed
    /// here, each deed once and only where its own gate holds
    /// ([`Flow::deed_performable`], the rule the story run placed it by).
    /// Returns each deed performed with the pointer of every effect its bundle
    /// fired, and the first deed whose gate is shut here, if one is.
    fn perform_due(&mut self, step: &PathStep) -> (Vec<(String, Vec<String>)>, Option<String>) {
        let mut deeds: Vec<(String, Vec<String>)> = Vec::new();
        let mut shut = None;
        let Some(ctx) = self.story.clone() else {
            return (deeds, shut);
        };
        self.take_choices(&ctx, step);
        self.press_due(&ctx, step);
        for act in ctx.deeds_before(&step.objective) {
            if self.deeds_done.contains(act) {
                continue;
            }
            match self.perform_deed(act) {
                Some(fired) => deeds.push((act.to_string(), fired)),
                None => {
                    shut.get_or_insert_with(|| act.to_string());
                }
            }
        }
        self.saturate();
        (deeds, shut)
    }

    /// **Perform ambient act `act` here, if its gate lets it fire**
    /// ([`Flow::deed_performable`], a debt of the world's path counted): its
    /// bundle fired through the replay's one gate test, the act marked done
    /// and, under the guaranteed stance, performed. `None`, and nothing
    /// changed, where its gate is shut. The one place a walk fires an act:
    /// [`Self::take`], [`Self::with_due_deeds`] and [`Self::performing`] all
    /// come through it.
    fn perform_deed(&mut self, act: &str) -> Option<Vec<String>> {
        let owed = self.story.as_ref().is_some_and(|c| c.owed.contains(act));
        if !self.flow.deed_performable(act, &self.st, owed) {
            return None;
        }
        let from = self.st.fired.len();
        self.flow
            .perform_act_ending(&mut self.st, act, self.taken + 1, &mut self.complete_at);
        self.deeds_done.insert(act.to_string());
        if let Some(done) = self.performed.as_mut() {
            done.insert(act.to_string());
        }
        Some(self.st.fired[from..].to_vec())
    }

    /// Every producer this walk credits, saturated into the flags held.
    fn saturate(&mut self) {
        let mut flags = std::mem::take(&mut self.st.flags);
        self.flow
            .saturate_ambient_with(&mut flags, &|g: &GatedFlag| self.credits(g));
        self.st.flags = flags;
    }

    /// Whether this walk has performed ambient act `act`.
    pub fn performed_deed(&self, act: &str) -> bool {
        self.deeds_done.contains(act)
    }

    /// Why `step` cannot be completed now, the choices and entry deeds due in
    /// front of it performed first (on a clone) — the replay's own per-step
    /// test. A deed due in front of it whose own gate is shut blocks it: the
    /// world performs that deed there, so an order that reaches the step with
    /// the deed unperformable is not an order this world plays.
    fn blocked_after_deeds(&self, step: &PathStep) -> Option<String> {
        self.blocked(step).map(|b| b.why(step))
    }

    /// [`Self::legal`]'s test for a step not yet done, answered as the first
    /// conjunct that fails: the choices and entry deeds due in front of it
    /// performed first (on a clone), a deed whose own gate is shut, then the
    /// replay's per-step test.
    pub fn blocked(&self, step: &PathStep) -> Option<Blocked> {
        match &self.story {
            Some(ctx) if ctx.fronts(&step.objective) => {
                let mut ahead = self.clone();
                if let (_, Some(act)) = ahead.perform_due(step) {
                    return Some(Blocked::Deed(act));
                }
                self.flow.step_block(&ahead.st, step)
            }
            _ => self.flow.step_block(&self.st, step),
        }
    }

    /// Can `step` be completed now — the replay's own per-step test, the
    /// choices and entry deeds due in front of it performed first, and not
    /// already done.
    pub fn legal(&self, step: &PathStep) -> bool {
        !self.st.done_obj.contains(&step.objective) && self.blocked_after_deeds(step).is_none()
    }

    /// Complete `step` (its guards are the caller's to have checked) and
    /// return the journal entry for the transition.
    pub fn take(&mut self, step: &PathStep) -> JournalStep {
        // A story world's choices and entry deeds due in front of this step
        // (spec-0108 §4.1): each option it takes there, then each elective
        // ambient act it performs, fired once, here.
        let choices: Vec<(String, usize)> = self
            .story
            .as_ref()
            .map(|ctx| {
                ctx.choices_before(&step.objective)
                    .map(|c| (c.npc.clone(), c.n))
                    .collect()
            })
            .unwrap_or_default();
        let (deeds, _) = self.perform_due(step);
        let mut taken = self.take_after_due(step, deeds);
        taken.choices = choices;
        taken
    }

    /// Complete `step` once [`Self::perform_due`] has performed what is due in
    /// front of it (`deeds`, what that returned).
    fn take_after_due(
        &mut self,
        step: &PathStep,
        deeds: Vec<(String, Vec<String>)>,
    ) -> JournalStep {
        let before = self.st.clone();
        self.taken += 1;
        let mut st = std::mem::take(&mut self.st);
        let mut complete_at = self.complete_at.take();
        self.flow.advance_with(
            &mut st,
            step,
            self.taken,
            &mut complete_at,
            &|g: &GatedFlag| self.credits(g),
        );
        self.st = st;
        self.complete_at = complete_at;
        JournalStep {
            quest: step.quest.clone(),
            objective: step.objective.clone(),
            talk_option: step.talk_option,
            opened: self.st.active.difference(&before.active).cloned().collect(),
            completed: self
                .st
                .done_quest
                .difference(&before.done_quest)
                .cloned()
                .collect(),
            flags_before: before.flags,
            flags_after: self.st.flags.clone(),
            fired: self.st.fired.iter().cloned().collect(),
            fired_in_order: self.st.fired.clone(),
            undecided: self.st.undecided.iter().cloned().collect(),
            deeds,
            choices: Vec::new(),
        }
    }

    /// Fire `effs` — an environment trigger's `effects`, whose root pointer is
    /// `base` — against the state this walk holds NOW, without advancing it, and
    /// return what fired and which of those held only on an undatable term.
    ///
    /// The same [`Flow::fire`] every quest bundle goes through, so a trigger's
    /// line is judged by the one gate test the replay applies everywhere.
    pub fn probe(
        &self,
        trigger: &str,
        effs: &[QuestEffect],
        base: &str,
    ) -> (BTreeSet<String>, BTreeSet<String>) {
        let mut st = self.st.clone();
        st.fired.clear();
        st.undecided.clear();
        let mut complete_at = self.complete_at.clone();
        self.flow.fire(
            effs,
            base,
            &mut st,
            &mut complete_at,
            self.taken,
            "",
            &Beat::Trigger(trigger.to_string()),
        );
        (
            st.fired.into_iter().collect(),
            st.undecided.into_iter().collect(),
        )
    }

    /// Has `campaign-complete` fired? Nothing is walked after it.
    pub fn ended(&self) -> bool {
        self.complete_at.is_some()
    }

    /// Has a `fail-objective` this walk fired failed `objective`?
    pub fn failed(&self, objective: &str) -> bool {
        self.st.failed.contains(objective)
    }

    /// Has `objective` been completed on this walk?
    pub fn done(&self, objective: &str) -> bool {
        self.st.done_obj.contains(objective)
    }

    /// The flags held now.
    pub fn flags(&self) -> &BTreeSet<String> {
        &self.st.flags
    }

    /// Every declared datum's value now, by id — `None` where no ordered walk
    /// can name it ([`Flow::undatable`]).
    pub fn data(&self) -> Vec<(&str, Option<i64>)> {
        self.st
            .state
            .iter()
            .map(|(id, d)| {
                let v = match d {
                    Datum::Known(v) => Some(*v),
                    Datum::Undatable => None,
                };
                (id.as_str(), v)
            })
            .collect()
    }

    /// The quests running now.
    pub fn active_quests(&self) -> &BTreeSet<String> {
        &self.st.active
    }

    /// **Every objective armed now** — the ones whose completion the datapack
    /// would award this instant to a body that did what it asks: its quest
    /// running, every `after` complete, its flag gate holding, every numeric
    /// term holding against the value this walk knows, and not yet done
    /// (`emit::quest::pending_guard`, read by [`Flow::objective_armed`]). A term
    /// on a datum the walk cannot date is read as SHUT: the set is what the
    /// replay proves armed, so a keep-out built on it refuses nothing the replay
    /// cannot show. In declaration order.
    pub fn armed_objectives(&self) -> Vec<String> {
        self.armed_where(false)
    }

    /// [`Self::armed_objectives`] with a term on a datum the walk cannot date
    /// read as OPEN: every objective that may be armed now, its flags,
    /// `after` and quest decided and its numeric terms not shown shut. Read by
    /// `DW0863`, which withholds a line's credit only where the replay shows
    /// the objective is not yet armed.
    pub fn armed_objectives_unless_shut(&self) -> Vec<String> {
        self.armed_where(true)
    }

    fn armed_where(&self, undated_open: bool) -> Vec<String> {
        self.flow
            .c
            .quests
            .content
            .quests
            .iter()
            .flat_map(|q| q.objectives.iter())
            .filter(|o| self.flow.objective_armed(o.id().as_str(), &self.st))
            .filter(|o| {
                self.state_terms_hold(
                    self.view(o.gate(), undated_open).requires_state(),
                    undated_open,
                )
            })
            .map(|o| o.id().as_str().to_string())
            .collect()
    }

    /// The view of a gate this walk reads: a term the walk cannot decide reads
    /// open (`undated_open`) to the proof that needs the gated thing not to act,
    /// and shut to the one that needs it to act — the same choice
    /// [`Self::state_terms_hold`] makes of an undatable datum.
    fn view<'g>(
        &self,
        gate: delvewright_dsl::Gate<'g>,
        undated_open: bool,
    ) -> delvewright_dsl::Lowered<'g> {
        let none = delvewright_dsl::Conditions::of(self.flow.c);
        if undated_open {
            gate.to_abstain(none)
        } else {
            gate.to_act(none)
        }
    }

    /// Whether every numeric term holds against the value this walk knows; a
    /// term on a datum the walk cannot date reads as `undated_open`.
    fn state_terms_hold(&self, terms: &[StateCompare], undated_open: bool) -> bool {
        terms
            .iter()
            .all(|c| match self.st.state.get(c.state.as_str()) {
                Some(Datum::Known(v)) => i32::try_from(*v).is_ok_and(|v| c.holds(v)),
                _ => undated_open,
            })
    }

    /// **Every environment trigger whose gate holds now** — the ones the
    /// datapack's poll would fire this instant for a body that did what the
    /// event asks, had it not fired yet: its flag gate holding
    /// (`requires_flags` held, no `forbids_flags` held), every numeric term
    /// holding against the value this walk knows (a term on a datum the walk
    /// cannot date reads as SHUT, as in [`Self::armed_objectives`]), and the
    /// objective it `serves` still open — its quest running and the objective
    /// not done (`emit::trigger::trigger_poll_guards`). A trigger that serves a
    /// gate reads as open. Whether it has already fired is not read: the caller
    /// asks about the triggers its path never performs. In declaration order.
    pub fn gate_open_triggers(&self) -> Vec<String> {
        self.gate_open_where(false)
            .map(|t| t.id.as_str().to_string())
            .collect()
    }

    /// **Every trigger a body other than the party may fire now** — a
    /// `when` whose condition reads a census of a set that is not the
    /// party's ([`delvewright_dsl::CensusOf::counts_the_party`],
    /// [`crate::compiler::condition::trigger_censuses`]), whose gate may hold
    /// here: [`Self::gate_open_triggers`]'s gate, with a term on a datum the
    /// walk cannot date read as OPEN, because a census is written by the
    /// bodies in its box and no walk dates it. Whether it has already fired is
    /// not read: the caller asks about the triggers its path never performs.
    /// In declaration order.
    pub fn unattended_triggers(&self) -> Vec<String> {
        self.gate_open_where(true)
            .filter(|t| {
                crate::compiler::condition::trigger_censuses(self.flow.c, t)
                    .iter()
                    .any(|(_, k)| !k.of.counts_the_party())
            })
            .map(|t| t.id.as_str().to_string())
            .collect()
    }

    /// The triggers whose gate holds now, a term on an undatable datum read
    /// as `undated_open` ([`Self::gate_open_triggers`]).
    fn gate_open_where(
        &self,
        undated_open: bool,
    ) -> impl Iterator<Item = &delvewright_dsl::EnvTrigger> + '_ {
        self.flow.c.quests.content.triggers.iter().filter(move |t| {
            let g = self.view(t.gate(), undated_open);
            g.requires_flags()
                .iter()
                .all(|f| self.st.flags.contains(f.as_str()))
                && !g
                    .forbids_flags()
                    .iter()
                    .any(|f| self.st.flags.contains(f.as_str()))
                && self.state_terms_hold(g.requires_state(), undated_open)
                && match &t.serves {
                    Some(delvewright_dsl::Serves::Objective(o)) => {
                        !self.st.done_obj.contains(o.as_str())
                            && self
                                .flow
                                .objective_quest(o.as_str())
                                .is_some_and(|q| self.st.active.contains(q))
                    }
                    _ => true,
                }
        })
    }

    /// This walk with the entry deeds its story world performs in front of
    /// `step` performed — the state the party holds as it takes that step.
    /// The walk itself when none is due there.
    pub fn with_due_deeds(&self, step: &PathStep) -> Self {
        let mut ahead = self.clone();
        ahead.perform_due(step);
        ahead
    }

    /// This walk with ambient act `act`'s own bundle fired here, once, and no
    /// ambient producer credited after it — exactly what the act itself writes,
    /// which is what a mocked act is asserted by (spec-0108 §6.5).
    pub fn performed_alone(&self, act: &str) -> Self {
        let mut ahead = self.clone();
        self.flow.perform_act(&mut ahead.st, act, self.taken + 1);
        ahead
    }

    /// This walk with ambient act `act` performed here, once, and nothing
    /// else — the state a mocked act leaves (spec-0108 §6.4): its bundle fired by
    /// the replay's one gate test, its producers then credited.
    pub fn performing(&self, act: &str) -> Self {
        let mut ahead = self.clone();
        if ahead.perform_deed(act).is_some() {
            ahead.saturate();
            ahead.spend(act);
        }
        ahead
    }

    /// What a right-click on each NPC can put in front of the player now: every
    /// node the live scene opens or the drawn options lead to, and every option
    /// drawn on those nodes. `casts` is [`crate::compiler::cast::npc_casts`] of the
    /// same campaign, resolved once by the caller.
    pub fn dialogue_on_screen(
        &self,
        casts: &BTreeMap<String, crate::compiler::cast::NpcCast>,
    ) -> DialogueOnScreen {
        self.flow.dialogue_on_screen(casts, &self.st, None)
    }

    /// [`Self::dialogue_on_screen`] just after `step` was taken by its dialogue
    /// option: the option's `next` node is shown at the state its own effects
    /// produced, so what that node draws counts too — a button the click itself
    /// made pending is on screen at once, even where no right-click reaches the
    /// node any more.
    pub fn dialogue_on_screen_after(
        &self,
        casts: &BTreeMap<String, crate::compiler::cast::NpcCast>,
        step: &PathStep,
    ) -> DialogueOnScreen {
        let opened = self.flow.talk_next(step);
        self.flow.dialogue_on_screen(
            casts,
            &self.st,
            opened.as_ref().map(|(n, d)| (n.as_str(), d.as_str())),
        )
    }
}

/// The dialogue a player can read at one walk state ([`Walk::dialogue_on_screen`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DialogueOnScreen {
    /// `(npc, node id)` of every node whose text a right-click can bring up.
    pub nodes: BTreeSet<(String, String)>,
    /// `(npc, node id, option index within the node)` of every option drawn.
    pub options: BTreeSet<(String, String, usize)>,
}

/// Why a playthrough's step sequence is not a legal playthrough.
#[derive(Clone, Debug)]
pub struct ReplayFailure {
    /// 1-based position of the first incoherent objective on the path.
    pub position: usize,
    /// The objective at that position (or the finale objective, for a
    /// `campaign-complete` placement failure).
    pub objective: String,
    /// Human-readable reason, already phrased as a remedy.
    pub reason: String,
}

impl ReplayFailure {
    /// The `DW0204` diagnostic message, about the exported critical path.
    pub fn message(&self) -> String {
        self.message_on("the exported critical path")
    }

    /// The `DW0204` diagnostic message about `path`: the critical path, or one
    /// branch's exported path. Every path the build exports is walked, so every
    /// one of them answers to the same rule.
    pub fn message_on(&self, path: &str) -> String {
        format!(
            "{path} is not a playthrough any player can walk: at path step \
             #{} (objective `{}`), {}. Every step of the critical path must be activatable and \
             completable at its position, and `campaign-complete` must fire exactly at the final \
             step — split mutually exclusive endings behind flags so exactly one of them lies on \
             the path, and make each gating flag producible before the step that reads it",
            self.position, self.objective, self.reason
        )
    }
}

/// A forced-path numeric gate the path itself has already made unsatisfiable
/// (`DW0879`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateGateCleared {
    /// 1-based position of the objective on the path that was walked.
    pub position: usize,
    /// The quest the objective belongs to.
    pub quest: String,
    /// The objective whose gate cannot hold.
    pub objective: String,
    /// The datum the gate reads.
    pub state: String,
    /// The comparison, as written.
    pub op: CompareOp,
    /// What the comparison compares against.
    pub value: i32,
    /// What the replay holds at the moment the gate is read.
    pub held: i64,
    /// The write that left it holding that, and where on the path it happened.
    /// `None` when nothing on the path wrote the datum at all and the value is
    /// still the declared `initial`.
    pub by: Option<StateBlame>,
    /// The branch this was proven on, when it is branch-specific; `None` for the
    /// campaign's own critical path.
    pub branch: Option<String>,
}

/// The write a [`StateGateCleared`] blames, phrased for a reader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateBlame {
    /// The beat whose bundle carried the write.
    beat: Beat,
    /// 1-based path position of that beat.
    pub position: usize,
    /// The verb (`set-state` / `add-state` / `clear-state`).
    pub verb: &'static str,
}

impl StateBlame {
    /// The beat, as the message names it.
    pub fn beat(&self) -> String {
        self.beat.phrase()
    }
}

impl StateGateCleared {
    /// The `DW0879` diagnostic message.
    pub fn message(&self) -> String {
        let on = match &self.branch {
            Some(b) => format!(" on branch `{b}`"),
            None => String::new(),
        };
        let blame = match &self.by {
            Some(b) => format!(
                "{beat} performed a `{verb}` on it at step #{at}, and nothing between there and \
                 here writes it again",
                beat = b.beat(),
                verb = b.verb,
                at = b.position,
            ),
            None => "nothing on the path writes it at all, so it still holds its declared \
                     `initial`"
                .to_string(),
        };
        format!(
            "objective `{obj}` is gated on `{state} {op} {value}`, and at its own position on the \
             path{on} (step #{pos}) `{state}` holds {held} — so the gate cannot open, the beat \
             never activates, and every beat after it is unreachable. {blame}. The campaign's own \
             `after` and `quest-complete` chains force that write to happen before this gate, so \
             no play order avoids it: this is not a beat the party can come back to. Move the \
             write past the beat that reads the datum, or move the gate — a `clear-state` standing \
             between a datum's producer and its reader empties it for every gate downstream, and \
             the static checks around this one cannot see it (`DW0501` asks whether a datum is \
             written ANYWHERE, and `DW0527` asks about one bundle's own effect list)",
            obj = self.objective,
            state = self.state,
            op = self.op.token(),
            value = self.value,
            pos = self.position,
            held = self.held,
        )
    }
}

/// What one [`Flow::state_gates`] walk examined — the binding count a run states
/// whether or not anything was found.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StateWalk {
    /// Declared data the walk carried a value for.
    pub data: usize,
    /// Of those, the ones no ordered walk can date (see [`Datum::Undatable`]).
    pub undatable: usize,
    /// Path steps walked.
    pub steps: usize,
    /// Comparison terms on those steps' objective gates that this walk read.
    pub gates: usize,
    /// State writes the walk applied.
    pub writes: usize,
    /// Gate terms that failed and were nonetheless NOT refused, because the
    /// writes before them are not forced into one order — see
    /// [`Flow::forced_before`].
    pub withheld: usize,
    /// Gate terms read against an **undatable** datum, which this walk can
    /// neither hold nor refuse.
    ///
    /// Counted apart from [`Self::gates`] on purpose: a run that read twenty
    /// terms and decided all twenty, and one that read twenty and could decide
    /// none, print the same `gates` figure, and the second is the one where a
    /// green means nothing. The pair is what separates them.
    pub undated: usize,
    /// Gate terms on a counted datum, answered by the census the step itself
    /// performs ([`delvewright_dsl::StateCompare::census_bodies`]).
    pub census: usize,
}

impl StateWalk {
    /// Fold another walk's counts in — the per-path counts add, and `data` /
    /// `undatable` are campaign-wide facts, so the largest stands.
    pub fn merge(&mut self, other: StateWalk) {
        self.data = self.data.max(other.data);
        self.undatable = self.undatable.max(other.undatable);
        self.steps += other.steps;
        self.gates += other.gates;
        self.writes += other.writes;
        self.withheld += other.withheld;
        self.undated += other.undated;
        self.census += other.census;
    }
}

// ---------------------------------------------------------------------------
// construction
// ---------------------------------------------------------------------------

/// The branch/flag flow model of a campaign.
pub struct Flow<'a> {
    c: &'a Campaign,
    groups: Vec<ChoiceGroup>,
    /// `(npc, flat option index)` → choice group index.
    opt_group: BTreeMap<(String, usize), usize>,
    trees: Vec<TreeModel>,
    /// Every `cast` ledger dialogue root, by NPC — the entry points the tree's
    /// own `root` does not name.
    cast_roots: BTreeMap<String, Vec<CastRoot>>,
    /// Producers with no DAG position: environment triggers and trap disarms.
    ambient: Vec<GatedFlag>,
    obj_flags: BTreeMap<String, Vec<GatedFlag>>,
    /// The producers of each limited objective's `on_expire` (spec-0133 §5):
    /// credited in place of its completion producers, and only in a world
    /// that expires it.
    expire_flags: BTreeMap<String, Vec<GatedFlag>>,
    quest_flags: BTreeMap<String, Vec<GatedFlag>>,
    worlds: Vec<World>,
    /// Every declared datum's starting value — what it holds before anything
    /// happens, and what `clear-state` returns it to.
    initial: BTreeMap<String, i64>,
    /// The data no ordered walk can date, and therefore the data no comparison
    /// is ever refused against. See [`Datum::Undatable`] for the reasoning; the
    /// three sources are named where the set is built.
    undatable: BTreeSet<String>,
    /// The censuses that read zero until a wave is seated
    /// ([`census_feeds`]): each counted datum whose every body can only be
    /// put in the world by a `spawn-wave` the replay dates, with the waves
    /// that can feed it.
    census_feed: BTreeMap<String, BTreeSet<String>>,
    /// Every final scene's list pointer (spec-0108 §3.2): the replay notes what
    /// the party held the moment each began to fire.
    scene_roots: BTreeSet<String>,
    /// The acts a story world may perform or skip, and the forced ones —
    /// built on first use ([`Self::acts`]).
    acts: std::sync::OnceLock<story::Acts<'a>>,
    /// The story worlds (spec-0108 §4) — built on first use ([`Self::story`]).
    story: std::sync::OnceLock<std::sync::Arc<story::StoryModel>>,
    /// The `when` triggers that are consequences (spec-0145 §5.3,
    /// [`crate::compiler::condition::consequences`]): performed by nobody,
    /// credited by every walk wherever their gate holds.
    consequences: BTreeSet<String>,
}

impl<'a> Flow<'a> {
    /// Build the model. Pure and deterministic (BTree ordering throughout).
    pub fn new(c: &'a Campaign) -> Self {
        let trees = flatten_trees(c);
        let (groups, opt_group) = choice_groups(&trees);
        let mut ambient = Vec::new();
        let mut obj_flags: BTreeMap<String, Vec<GatedFlag>> = BTreeMap::new();
        let mut quest_flags: BTreeMap<String, Vec<GatedFlag>> = BTreeMap::new();
        let mut expire_flags: BTreeMap<String, Vec<GatedFlag>> = BTreeMap::new();
        // The producer model is the ONE table `delvewright_dsl::producers`
        // holds — the layout graph's closure reads the same rows — so this
        // model and the graph cannot disagree about which effects set a flag.
        // What it adds is time: an objective's or a quest's rows are dated by
        // the DAG, and every ambient row is credited whenever its gate holds.
        for p in delvewright_dsl::producers::flag_producers(c) {
            let g = GatedFlag {
                flag: p.flag.to_string(),
                requires: p.requires,
                trigger: None,
                act: p.act,
                story_only: p.story_only,
                play: None,
            };
            match p.site {
                delvewright_dsl::producers::ProducerSite::ObjectiveComplete {
                    objective, ..
                } => obj_flags.entry(objective.to_string()).or_default().push(g),
                delvewright_dsl::producers::ProducerSite::ObjectiveExpire { objective, .. } => {
                    expire_flags
                        .entry(objective.to_string())
                        .or_default()
                        .push(g)
                }
                delvewright_dsl::producers::ProducerSite::QuestComplete { quest } => {
                    quest_flags.entry(quest.to_string()).or_default().push(g);
                }
                delvewright_dsl::producers::ProducerSite::Ambient { trigger, .. } => {
                    ambient.push(GatedFlag {
                        trigger: trigger.map(str::to_string),
                        ..g
                    });
                }
            }
        }
        // spec-0147 §4.2: a play is one more payer of what a step reads — the
        // term a step that waits on a stated condition reads, credited where
        // the play's `given`, read to act, lets it be performed. It sets no
        // flag of the story; its term is no effect's.
        ambient.extend(plays::rows(c));

        // A declared fork's flags are read by the branch proofs, whatever else
        // reads them: a group that sets one is a choice every proof must see.
        let mut read = gate_flags(c);
        for bp in &c.quest_plan.content.branch_points {
            read.extend(bp.forks_on.iter().map(|f| f.as_str().to_string()));
        }
        let worlds = enumerate_worlds(&groups, &read);
        let initial: BTreeMap<String, i64> = c
            .quests
            .content
            .state
            .iter()
            .map(|s| (s.id.as_str().to_string(), i64::from(s.initial)))
            .collect();
        Flow {
            c,
            groups,
            opt_group,
            trees,
            cast_roots: cast_roots(c),
            ambient,
            obj_flags,
            expire_flags,
            quest_flags,
            worlds,
            initial,
            undatable: undatable_state(c),
            census_feed: census_feeds(c),
            scene_roots: crate::compiler::ending::Scenes::of(c).scene_paths(),
            acts: std::sync::OnceLock::new(),
            story: std::sync::OnceLock::new(),
            consequences: crate::compiler::condition::consequences(c),
        }
    }

    /// Whether trigger `id` is a consequence (spec-0145 §5.3): a `when` over a
    /// story-only condition, which fires by itself and is performed by no
    /// step.
    pub fn is_consequence(&self, id: &str) -> bool {
        self.consequences.contains(id)
    }

    /// Quest ids active in at least one world.
    pub fn any_active(&self) -> BTreeSet<String> {
        self.union(|s| &s.active)
    }

    /// Objective ids completable in at least one world.
    pub fn any_completable(&self) -> BTreeSet<String> {
        self.union(|s| &s.completable)
    }

    /// Quest ids completing in at least one world.
    pub fn any_completed(&self) -> BTreeSet<String> {
        self.union(|s| &s.completed)
    }

    fn union(&self, pick: impl Fn(&Solution) -> &BTreeSet<String>) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for w in &self.worlds {
            out.extend(pick(&self.solve(w)).iter().cloned());
        }
        out
    }

    /// The exported playthrough: the **first** world (in the deterministic
    /// enumeration order) whose finale quest completes, restricted to the quests
    /// that complete in it.
    ///
    /// When no world completes the finale the campaign is already `DW0201` and
    /// there is no coherent playthrough to pick; the model then **degenerates to
    /// the pre-branch behavior** — the finale's whole stage-4 `depends_on`
    /// closure, each `talk-to` left to the first completing option — so the
    /// geometry-only commands (`chart`, `frames --campaign`) that deliberately run on an
    /// unanalyzable campaign keep working. [`Playthrough::degenerate`] marks it.
    pub fn playthrough(&self) -> Playthrough {
        let finale = self.c.quest_plan.content.finale.as_str();
        let sol = self
            .worlds
            .iter()
            .map(|w| self.solve(w))
            .find(|s| s.completed.contains(finale));
        self.playthrough_from(sol, false)
    }

    /// How many branch worlds the model enumerated.
    pub fn world_count(&self) -> usize {
        self.worlds.len()
    }

    /// The flags producible in world `i` (spec-0025: the branch-assignment
    /// consistency test reads this).
    pub fn world_flags(&self, i: usize) -> BTreeSet<String> {
        self.solve(&self.worlds[i]).flags
    }

    /// The quests that complete in world `i`.
    pub fn world_completed(&self, i: usize) -> BTreeSet<String> {
        self.solve(&self.worlds[i]).completed
    }

    /// [`Self::playthrough`] restricted to one enumerated world — the branch's
    /// own critical path (spec-0025). Unlike `playthrough` it does not search for
    /// a finale-completing world: the caller has already chosen the world that
    /// realizes the branch's declared flag assignment.
    pub fn playthrough_in(&self, i: usize) -> Playthrough {
        self.playthrough_from(Some(self.solve(&self.worlds[i])), true)
    }

    fn playthrough_from(&self, sol: Option<Solution>, whole_world: bool) -> Playthrough {
        let degenerate = sol.is_none();
        let keep: BTreeSet<String> = match &sol {
            Some(s) => s.completed.clone(),
            None => self
                .c
                .quest_plan
                .content
                .quests
                .iter()
                .map(|q| q.id.as_str().to_string())
                .collect(),
        };
        // The exported critical path is rooted at the finale (everything the
        // ending depends on). A **branch** playthrough is rooted at the branch
        // instead: a branch that runs to its own ending never completes the
        // stage-4 `finale`, so rooting there would say the branch plays nothing
        // at all (spec-0025).
        let (order, cyclic) = if whole_world {
            dag_order(self.c, &keep)
        } else {
            finale_order(self.c, &keep)
        };
        // spec-0134 §7: a member this world lapses is settled by its quorum,
        // with no act — it is no step of the path.
        let lapsed = match &sol {
            Some(s) => s.lapsed.clone(),
            None => default_lapsed(self.c),
        };
        let mut steps = Vec::new();
        for qid in &order {
            let Some(q) = self.quest(qid) else { continue };
            for obj in objectives_in_order(&q.objectives) {
                let oid = obj.id().as_str().to_string();
                if lapsed.contains(&oid) {
                    continue;
                }
                let talk_option = match (&sol, obj) {
                    (Some(s), Objective::TalkTo { .. }) => s.talk_option.get(&oid).copied(),
                    _ => None,
                };
                steps.push(PathStep {
                    quest: qid.clone(),
                    objective: oid,
                    talk_option,
                });
            }
        }
        Playthrough {
            quests: order,
            steps,
            cyclic,
            degenerate,
            story: None,
        }
    }

    /// Replay `p` and record, per step, the quests that opened, the quests that
    /// completed, and the flag state on either side of it — the **compiled play
    /// order** the per-branch chronicle and the contradiction proof are assembled
    /// from (spec-0025).
    ///
    /// It is deliberately the SAME state machine [`Self::replay`] proves against
    /// (one [`Self::advance`], one [`Self::fire`]), so the chronicle can never
    /// describe an order the replay does not admit.
    pub fn journal(&self, p: &Playthrough) -> Vec<JournalStep> {
        let mut w = self.walk_for(p);
        p.steps.iter().map(|step| w.take(step)).collect()
    }

    /// **The flags `p` owes to an ambient act, and which act pays each one** —
    /// the flag half of the path-performs-what-it-reads rule.
    ///
    /// The replay credits an ambient producer's `set-flag` the moment its gate
    /// holds, because a player *can* perform its act then: strike a trigger,
    /// make a purchase, disarm a trap or a timed gate, spring a trap, pull a
    /// shortcut's unlock. The exported path is what a bot walks, and a bot only
    /// does what a step tells it: a flag the path reads that only an ambient
    /// act produces is a party action the path must contain, or the walk the
    /// replay proved is a walk nobody makes. The rule is the producer's, not
    /// the trigger's: every ambient producer with an act is withheld alike
    /// ([`Self::withheld_act`]).
    ///
    /// This is the same state machine ([`Self::advance`]) with every such
    /// producer withheld until the path performs its act. At each step, every
    /// flag the step reads — its objective's `requires_flags`, and for a
    /// `talk-to` the taken option's own `requires` — that the withheld walk does
    /// not hold is a debt, paid in front of that step by [`Self::pay_act`]: the
    /// first act whose producer of the flag has its gate held, a trigger before
    /// any other act (a trigger is performed as a player's input makes it; the
    /// others by their own function), each in declaration order; else the first
    /// whose gate's missing flags are themselves paid first. From then on that
    /// act's producers are credited — a repeatable trigger's only at the press
    /// ([`Self::pressed_again`]), so a flag it gives in a later state is a debt
    /// of its own, paid by pressing it again there, and a flag the first press
    /// gave is none. A debt no act can pay is not reported here:
    /// the unwithheld replay (`DW0204`) owns every flag nothing produces.
    ///
    /// Returned in path order, a chain's innermost payment first; `step`
    /// indexes `p.steps` and is the step that reads the flag the chain pays.
    ///
    /// A story world's playthrough carries its own answer: the triggers its
    /// debt walk performs ([`Self::story_debts`]), which also takes the
    /// world's dialogue choices and entry deeds (every other act it performs
    /// is a deed), so the trigger a flag is owed to may be one whose gate only
    /// a choice opens.
    pub fn act_debts(&self, p: &Playthrough) -> Vec<ActDebt> {
        if let Some(ctx) = &p.story {
            return ctx.triggers.clone();
        }
        let mut performed: BTreeSet<String> = BTreeSet::new();
        let mut complete_at: Option<(usize, String)> = None;
        let mut st =
            self.initial_state_with(&|g: &GatedFlag| self.debt_walk_credits(g, &performed));
        let mut out: Vec<ActDebt> = Vec::new();
        for (i, step) in p.steps.iter().enumerate() {
            for flag in self.step_reads(step) {
                if st.flags.contains(&flag) {
                    continue;
                }
                let Some(pays) = self.pay_act(&mut st.flags, &mut performed, &flag, 0) else {
                    continue;
                };
                out.extend(
                    pays.into_iter()
                        .map(|(act, flag)| ActDebt { step: i, act, flag }),
                );
            }
            let paid = &performed;
            self.advance_with(&mut st, step, i + 1, &mut complete_at, &|g: &GatedFlag| {
                self.debt_walk_credits(g, paid)
            });
        }
        out
    }

    /// **The act that must be performed before ambient producer `g` writes** —
    /// a trigger's id, or the act of a trap's payload or disarm, a timed gate's
    /// disarm, a shortcut's unlock or a shop offer — or `None` for a producer
    /// nobody performs: a consequence (spec-0145 §5.3), which fires by itself,
    /// and a play's term (spec-0147 §4.2), which [`Self::play_debts`] pays.
    fn withheld_act<'g>(&self, g: &'g GatedFlag) -> Option<&'g str> {
        if g.play.is_some() {
            return None;
        }
        match &g.trigger {
            Some(t) => (!self.consequences.contains(t)).then_some(t.as_str()),
            None => g.act.as_deref(),
        }
    }

    /// Whether act `id` is a trigger a player may perform again: what it does
    /// is judged at each press, never once for all.
    pub(crate) fn pressed_again(&self, id: &str) -> bool {
        self.c
            .quests
            .content
            .triggers
            .iter()
            .any(|t| t.id.as_str() == id && !t.once && !self.consequences.contains(id))
    }

    /// Whether a press of trigger `id` with `flags` held gives `flag`: some
    /// line of its bundle sets it, behind gates `flags` holds.
    pub(crate) fn press_gives(&self, id: &str, flag: &str, flags: &BTreeSet<String>) -> bool {
        self.ambient.iter().any(|g| {
            g.flag == flag
                && g.trigger.as_deref() == Some(id)
                && g.requires.iter().all(|f| flags.contains(f))
        })
    }

    /// Whether [`Self::act_debts`]' walk credits producer `g` once the acts in
    /// `performed` are performed: today's model's producers, a withheld one only
    /// once its act is.
    fn debt_walk_credits(&self, g: &GatedFlag, performed: &BTreeSet<String>) -> bool {
        default_credit(g) && self.withheld_act(g).is_none_or(|a| performed.contains(a))
    }

    /// Pay `flag` against `flags` ([`Self::act_debts`]): the first act whose
    /// producer of `flag` has its gate held — triggers first, then every other
    /// act, each in declaration order — else the first whose gate's missing
    /// flags can themselves be paid (to `story::MAX_DEBT_DEPTH`). On success
    /// `flags` and `performed` carry the payments, which are returned innermost
    /// first, each with the flag it pays; on failure both are unchanged.
    fn pay_act(
        &self,
        flags: &mut BTreeSet<String>,
        performed: &mut BTreeSet<String>,
        flag: &str,
        depth: usize,
    ) -> Option<Vec<(String, String)>> {
        if depth >= story::MAX_DEBT_DEPTH {
            return None;
        }
        let mut payers: Vec<&GatedFlag> = self
            .ambient
            .iter()
            .filter(|g| {
                g.flag == flag
                    && default_credit(g)
                    && self.withheld_act(g).is_some_and(|a| !performed.contains(a))
            })
            .collect();
        // A trigger is performed as a player's input makes it; another act by
        // its own function: the trigger is tried first.
        payers.sort_by_key(|g| g.trigger.is_none());
        for direct in [true, false] {
            for g in &payers {
                let missing: Vec<&String> =
                    g.requires.iter().filter(|f| !flags.contains(*f)).collect();
                if direct != missing.is_empty() {
                    continue;
                }
                let (mut f, mut p) = (flags.clone(), performed.clone());
                let mut pays: Vec<(String, String)> = Vec::new();
                let mut ok = true;
                for m in missing {
                    if f.contains(m) {
                        continue;
                    }
                    match self.pay_act(&mut f, &mut p, m, depth + 1) {
                        Some(more) => pays.extend(more),
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
                if !ok || !g.requires.iter().all(|r| f.contains(r)) {
                    continue;
                }
                let Some(act) = self.withheld_act(g) else {
                    continue;
                };
                p.insert(act.to_string());
                let paid = &p;
                self.saturate_ambient_with(&mut f, &|x: &GatedFlag| {
                    self.debt_walk_credits(x, paid)
                });
                if !f.contains(flag) {
                    continue;
                }
                pays.push((act.to_string(), flag.to_string()));
                if self.pressed_again(act) {
                    p.remove(act);
                }
                *flags = f;
                *performed = p;
                return Some(pays);
            }
        }
        None
    }

    /// **The items `p` presents that nothing on it has handed the party** —
    /// the item half of the path-performs-what-it-reads rule, beside the
    /// flags [`Self::story_debts`] and [`Self::act_debts`] pay.
    ///
    /// An `interact` with `requires_item` completes only for a player holding
    /// the item, so the item must reach the party's hands on the path, in
    /// front of the step: in every class's kit (the party starts with what
    /// every class carries), a `collect` of it the path takes, a `kill` the
    /// path takes whose wave drops it ([`delvewright_dsl::wave_drop_items`]),
    /// a `give-item` the walk of `p` fires (an objective's or a quest's bundle,
    /// an entry deed — a purchase, an elective trigger), or a `give-item` of a
    /// trigger the path performs to pay a flag ([`Self::act_debts`]), or
    /// a `yields` of a play the path performs ([`Self::play_debts`],
    /// spec-0147 §4.2). A `loot` container is no supply: no step of any path opens one. The
    /// direction is generous: a gated `give-item` of a performed trigger
    /// counts, and an item presented once stays held.
    ///
    /// Each entry is `(step index, sentence)`; empty when every presented
    /// item has a supply on the path. `DW0204` on the path that carries one.
    pub fn item_debts(&self, p: &Playthrough) -> Vec<(usize, String)> {
        self.supply(p).debts
    }

    /// **The supply walk of `p`** (spec-0147 §5.4): [`Self::item_debts`]'s
    /// walk, with what answered each item. Beside the debts of the steps the
    /// path presents an item at, every play the path performs
    /// ([`Self::play_debts`]) reads the supply in front of the step it is
    /// performed for: each item a step of the play names (`with`, and the
    /// `item` of a `hold`, a `use-item` and a `drop`) is in the party's hands
    /// there, or is a `yields` of an earlier step of the same play — else a
    /// debt naming the play, the step and the item. Each answered item is
    /// recorded with the supply that answered it: a kit, a `collect`, a
    /// wave's drop, a `give-item` at its pointer, a `yields` at its step.
    pub fn supply(&self, p: &Playthrough) -> Supply {
        use delvewright_dsl::{EffectSite, ns_item};
        let c = self.c;
        let mut gives: BTreeMap<String, String> = BTreeMap::new();
        let mut trigger_gives: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
        delvewright_dsl::for_each_campaign_effect(c, &mut |path, site, eff| {
            let Some(item) = eff.give_item() else { return };
            gives.insert(path.to_string(), ns_item(item));
            if let EffectSite::Trigger { trigger } = site {
                trigger_gives
                    .entry(trigger.clone())
                    .or_default()
                    .entry(ns_item(item))
                    .or_insert_with(|| path.to_string());
            }
        });
        let classes = &c.classes.content.classes;
        // Each item the party holds, with the first supply that put it there.
        let mut held: BTreeMap<String, (&'static str, String)> = classes
            .first()
            .map(|first| {
                first
                    .kit
                    .iter()
                    .map(|k| ns_item(&k.item))
                    .filter(|it| {
                        classes
                            .iter()
                            .all(|cl| cl.kit.iter().any(|k| ns_item(&k.item) == *it))
                    })
                    .map(|it| (it, ("kit", "every class's kit".to_string())))
                    .collect()
            })
            .unwrap_or_default();
        let hold = |held: &mut BTreeMap<String, (&'static str, String)>,
                    item: String,
                    from: (&'static str, String)| {
            held.entry(item).or_insert(from);
        };
        let debts = self.act_debts(p);
        // spec-0147 §4.2: a play the path performs is a supply of every stack
        // its steps yield, in front of the step it is performed for.
        let plays = self.play_debts(p).paid;
        let mut w = self.walk_for(p);
        let mut out = Supply::default();
        for (i, step) in p.steps.iter().enumerate() {
            for d in debts.iter().filter(|d| d.step == i) {
                for (item, at) in trigger_gives.get(&d.act).into_iter().flatten() {
                    hold(
                        &mut held,
                        item.clone(),
                        ("give-item", format!("`give-item` at `{at}`")),
                    );
                }
            }
            for d in plays.iter().filter(|d| d.step == i) {
                let Some(play) = c
                    .quests
                    .content
                    .plays
                    .iter()
                    .find(|x| x.id.as_str() == d.play)
                else {
                    continue;
                };
                let mut row = PlaySupply {
                    step: i,
                    play: d.play.clone(),
                    items: Vec::new(),
                };
                // What the play's own earlier steps have yielded.
                let mut yielded: BTreeMap<String, usize> = BTreeMap::new();
                for (j, s) in play.steps.iter().enumerate() {
                    for (field, raw) in s.items() {
                        let item = ns_item(raw);
                        let from = held.get(&item).cloned().or_else(|| {
                            yielded.get(&item).map(|k| {
                                (
                                    "yields",
                                    format!("`yields` of step {k} of play `{}`", play.id),
                                )
                            })
                        });
                        match from {
                            Some((source, from)) => row.items.push(ItemSupply {
                                step: j,
                                field,
                                item,
                                source,
                                from,
                            }),
                            None => out.debts.push((
                                i,
                                format!(
                                    "in front of step {} (`{}`), the path performs play `{}`, \
                                     whose step {j} (`{}`) names `{raw}` in `{field}`, and \
                                     nothing earlier on the path puts one in the party's hands — \
                                     no `collect` of it, no `kill` whose wave drops it, no \
                                     `give-item` the path fires, no `yields` of an earlier step \
                                     of the play, and not every class's kit",
                                    i + 1,
                                    step.objective,
                                    play.id,
                                    s.kind.tag()
                                ),
                            )),
                        }
                    }
                    if let Some(y) = &s.yields {
                        yielded.entry(ns_item(&y.item)).or_insert(j);
                    }
                }
                out.plays.push(row);
                for (j, s) in play.steps.iter().enumerate() {
                    if let Some(y) = &s.yields {
                        hold(
                            &mut held,
                            ns_item(&y.item),
                            (
                                "yields",
                                format!("`yields` of step {j} of play `{}`", play.id),
                            ),
                        );
                    }
                }
            }
            // An objective the story settles (failed, or lapsed by its clock)
            // is never presented: the party performs nothing at it.
            let settled =
                w.st.failed.contains(&step.objective) || w.st.expired.contains(&step.objective);
            let j = w.take(step);
            for (_, fired) in &j.deeds {
                for f in fired {
                    if let Some(item) = gives.get(f) {
                        hold(
                            &mut held,
                            item.clone(),
                            ("give-item", format!("`give-item` at `{f}`")),
                        );
                    }
                }
            }
            let obj = self.objective(&step.objective);
            if let Some(Objective::Interact {
                requires_item: Some(raw),
                ..
            }) = obj
                && !settled
                && !held.contains_key(&ns_item(raw))
            {
                out.debts.push((
                    i,
                    format!(
                        "step {} (`{}`) presents `{raw}` (its `requires_item`), and nothing \
                         earlier on the path puts one in the party's hands — no `collect` of it, \
                         no `kill` whose wave drops it, no `give-item` the path fires, no `yields` \
                         of a play it performs, and not every class's kit; a `loot` fill is no supply, since no step of the path \
                         takes from it",
                        i + 1,
                        step.objective
                    ),
                ));
            }
            // spec-0145 §5.2: a `when` whose condition has a member hold an
            // item completes only for a party holding it, as a presented
            // item does.
            if let Some(o) = obj
                && !settled
            {
                let cond = o.when_condition().map(|c| c.as_str()).unwrap_or("");
                for item in crate::compiler::condition::when_items(c, o) {
                    if held.contains_key(&ns_item(&item)) {
                        continue;
                    }
                    out.debts.push((
                        i,
                        format!(
                            "step {} (`{}`) waits on `{cond}`, which holds only while a member \
                             holds `{item}` (its `holding` clause), and nothing earlier on the \
                             path puts one in the party's hands — no `collect` of it, no `kill` \
                             whose wave drops it, no `give-item` the path fires, and not every \
                             class's kit; a `loot` fill is no supply, since no step of the path \
                             takes from it",
                            i + 1,
                            step.objective
                        ),
                    ));
                }
            }
            for f in &j.fired {
                if let Some(item) = gives.get(f) {
                    hold(
                        &mut held,
                        item.clone(),
                        ("give-item", format!("`give-item` at `{f}`")),
                    );
                }
            }
            match obj {
                Some(Objective::Collect { item, .. }) => {
                    hold(
                        &mut held,
                        ns_item(item),
                        (
                            "collect",
                            format!("`collect` objective `{}`", step.objective),
                        ),
                    );
                }
                Some(Objective::Kill { wave, .. }) => {
                    if let Some(wv) = c.quests.content.waves.iter().find(|x| x.id == *wave) {
                        for item in delvewright_dsl::wave_drop_items(wv) {
                            hold(
                                &mut held,
                                item,
                                (
                                    "drop",
                                    format!(
                                        "the drop of wave `{wave}` (`kill` `{}`)",
                                        step.objective
                                    ),
                                ),
                            );
                        }
                    }
                }
                _ => {}
            }
        }
        out
    }

    /// **The flags taking `step` reads**: its objective's `requires_flags`,
    /// and for a `talk-to` the taken option's own `requires` — the reads a path
    /// owes an act for when nothing on it sets them ([`Self::act_debts`],
    /// [`Self::story_debts`]).
    fn step_reads(&self, step: &PathStep) -> Vec<String> {
        let mut reads: Vec<String> = self
            .objective(&step.objective)
            .map(|o| {
                o.gate()
                    .to_act(delvewright_dsl::Conditions::of(self.c))
                    .requires_flags()
                    .iter()
                    .map(|f| f.as_str().to_string())
                    .collect()
            })
            .unwrap_or_default();
        if let (Some(n), Some(Objective::TalkTo { npc, .. })) =
            (step.talk_option, self.objective(&step.objective))
            && let Some(t) = self.trees.iter().find(|t| t.npc == npc.as_str())
            && let Some(o) = t.options.iter().find(|o| o.n == n)
        {
            reads.extend(o.requires.iter().cloned());
        }
        reads
    }

    /// Replay `p`'s step sequence through the flag/objective/quest state machine.
    /// `Ok(())` means every step is activatable and completable at its position
    /// and `campaign-complete` fires exactly at the final step.
    pub fn replay(&self, p: &Playthrough) -> Result<(), ReplayFailure> {
        // A story world's playthrough replays under its own participation and
        // entry deeds (spec-0108 §4.4); every other one under today's stance.
        let mut w = self.walk_for(p);
        for (i, st) in p.steps.iter().enumerate() {
            let pos = i + 1;
            if let Some(reason) = w.blocked_after_deeds(st) {
                return Err(ReplayFailure {
                    position: pos,
                    objective: st.objective.clone(),
                    reason,
                });
            }
            w.take(st);
        }
        let complete_at = w.complete_at.clone();

        let last = p.steps.len();
        match complete_at {
            Some((at, ref obj)) if at == last => Ok(()),
            Some((at, obj)) => Err(ReplayFailure {
                position: at,
                objective: obj,
                reason: format!(
                    "`campaign-complete` fires here, {} step(s) before the end of the path — the \
                     delve would end mid-playthrough. This is the signature of two mutually \
                     exclusive endings sharing one path",
                    last - at
                ),
            }),
            None => Err(ReplayFailure {
                position: last,
                objective: p
                    .steps
                    .last()
                    .map(|s| s.objective.clone())
                    .unwrap_or_default(),
                reason: "`campaign-complete` never fires on the path — no completion bundle on it \
                         ends the delve"
                    .to_string(),
            }),
        }
    }

    /// **The replay's per-step test**: why `step` cannot be completed at `st8`,
    /// or `None` when it can — its quest active, its `after` prerequisites done,
    /// its `requires_flags` held and its `forbids_flags` clear, and for a
    /// `talk-to` the completing option this world takes reachable now. The one
    /// definition of "legal at this position", read by [`Self::replay`] and by
    /// every [`Walk`]; [`Self::step_block`] is the same test, answered as the
    /// first conjunct that fails.
    fn step_blocked(&self, st8: &ReplayState, st: &PathStep) -> Option<String> {
        self.step_block(st8, st).map(|b| b.why(st))
    }

    /// [`Self::step_blocked`], as the first conjunct that fails.
    fn step_block(&self, st8: &ReplayState, st: &PathStep) -> Option<Blocked> {
        let Some(quest) = self.quest(&st.quest) else {
            return Some(Blocked::NoQuest);
        };
        let Some(obj) = quest
            .objectives
            .iter()
            .find(|o| o.id().as_str() == st.objective)
        else {
            return Some(Blocked::NoObjective);
        };
        // A failed objective's step is no act of the party's: the story has
        // already settled it, so nothing about the step can be blocked.
        if st8.failed.contains(&st.objective) {
            return None;
        }
        if !st8.active.contains(&st.quest) {
            return Some(Blocked::Inactive);
        }
        if !self.after_open(obj, st8) {
            return Some(
                match obj
                    .after_required()
                    .into_iter()
                    .find(|a| !st8.done_obj.contains(a.as_str()))
                {
                    Some(a) => Blocked::After(a.as_str().to_string()),
                    None => Blocked::Quorum(
                        obj.after_quorums()
                            .into_iter()
                            .flat_map(|q| q.any.iter().map(|m| m.as_str().to_string()))
                            .collect(),
                    ),
                },
            );
        }
        // spec-0133 §3 as amended: a clock settles its objective whatever the
        // objective's gate says, so an expiry is never held by the gate.
        let gated = !st8.expired.contains(&st.objective);
        for f in obj
            .gate()
            .to_act(delvewright_dsl::Conditions::of(self.c))
            .requires_flags()
            .iter()
            .filter(|_| gated)
        {
            // spec-0147 §4.2: the term of a stated condition is paid by the
            // first play performable here, judged on its whole `given`.
            if let Some(condition) = delvewright_dsl::stated_condition(f.as_str()) {
                if let Err(why) = self.play_paying(condition, st8) {
                    return Some(Blocked::Unplayed {
                        condition: condition.to_string(),
                        why,
                    });
                }
                continue;
            }
            if !st8.flags.contains(f.as_str()) {
                return Some(Blocked::Requires(f.as_str().to_string()));
            }
        }
        for f in obj
            .gate()
            .to_act(delvewright_dsl::Conditions::of(self.c))
            .forbids_flags()
            .iter()
            .filter(|_| gated)
        {
            if st8.flags.contains(f.as_str()) {
                return Some(Blocked::Forbids(f.as_str().to_string()));
            }
        }
        if let Objective::TalkTo { npc, .. } = obj
            && !st8.expired.contains(&st.objective)
        {
            let Some(n) = st.talk_option else {
                return Some(Blocked::NoOption(npc.as_str().to_string()));
            };
            if !self.option_takeable_now(npc.as_str(), n, st8) {
                return Some(Blocked::Option(npc.as_str().to_string()));
            }
        }
        None
    }

    /// **Every input [`Self::step_blocked`] and [`Walk::legal`] read for
    /// `step`**, whatever the state: its quest's activity, every objective its
    /// `after` names, its own status (a failed objective's step is legal
    /// anywhere), its flag gate, for a `talk-to` every flag gate of its NPC's
    /// tree and of the ledger roots that open it and the activity of the quests
    /// those ledgers belong to, and for a story world the gate of every entry
    /// deed due in front of it. A superset: a reader asks only "can a change
    /// elsewhere move this step's legality", and naming more can only answer
    /// yes more often.
    pub fn step_legality_reads(&self, step: &PathStep, story: Option<&StoryCtx>) -> StepReads {
        let mut r = StepReads::default();
        r.quests.insert(step.quest.clone());
        r.objectives.insert(step.objective.clone());
        if let Some(o) = self.objective(&step.objective) {
            r.objectives
                .extend(o.after_edges().into_iter().map(|a| a.as_str().to_string()));
            r.requires.extend(
                o.gate()
                    .to_act(delvewright_dsl::Conditions::of(self.c))
                    .requires_flags()
                    .iter()
                    .map(|f| f.as_str().to_string()),
            );
            r.forbids.extend(
                o.gate()
                    .to_act(delvewright_dsl::Conditions::of(self.c))
                    .forbids_flags()
                    .iter()
                    .map(|f| f.as_str().to_string()),
            );
            // spec-0147 §4.2: a step that waits on a stated condition is
            // legal where a play that names it can be performed, so every
            // flag those plays' `given` reads can move it.
            if let Some(cid) = o.when_condition() {
                let (requires, forbids, data) = self.play_reads(cid.as_str());
                r.requires.extend(requires);
                r.forbids.extend(forbids);
                r.data.extend(data);
            }
            if let Objective::TalkTo { npc, .. } = o {
                if let Some(t) = self.trees.iter().find(|t| t.npc == npc.as_str()) {
                    for opt in &t.options {
                        r.requires.extend(opt.requires.iter().cloned());
                        r.forbids.extend(opt.forbids.iter().cloned());
                    }
                }
                for cr in self.cast_roots.get(npc.as_str()).into_iter().flatten() {
                    r.quests.insert(cr.quest.clone());
                    r.requires.extend(cr.requires.iter().cloned());
                }
            }
        }
        for act in story
            .into_iter()
            .flat_map(|ctx| ctx.deeds_before(&step.objective))
        {
            let (requires, forbids, data) = self.act_gate(act);
            r.requires.extend(requires);
            r.forbids.extend(forbids);
            r.data.extend(data);
            // The deed fires before the step is judged, so what its own lines'
            // gates read can move what the step finds.
            fn gates(
                effs: &[QuestEffect],
                r: &mut StepReads,
                conditions: &delvewright_dsl::Conditions,
            ) {
                for e in effs {
                    r.requires.extend(
                        e.gate()
                            .to_act(conditions)
                            .requires_flags()
                            .iter()
                            .map(|f| f.as_str().to_string()),
                    );
                    r.forbids.extend(
                        e.gate()
                            .to_act(conditions)
                            .forbids_flags()
                            .iter()
                            .map(|f| f.as_str().to_string()),
                    );
                    r.data.extend(
                        e.gate()
                            .to_act(conditions)
                            .requires_state()
                            .iter()
                            .map(|c| c.state.as_str().to_string()),
                    );
                    for list in e.nested_effect_lists() {
                        gates(list, r, conditions);
                    }
                }
            }
            gates(
                self.act_effects(act),
                &mut r,
                delvewright_dsl::Conditions::of(self.c),
            );
        }
        r
    }

    /// Every ambient producer, credited or not: the flag it sets, the flags
    /// the chain that sets it requires, and the act that fires it.
    pub fn ambient_chains(&self) -> impl Iterator<Item = (&str, &[String], Option<&str>)> {
        self.ambient
            .iter()
            .map(|g| (g.flag.as_str(), g.requires.as_slice(), g.act.as_deref()))
    }

    /// Every ambient producer (environment trigger, trap payload, trap disarm):
    /// the flag it sets and the flags the chain that sets it requires. The
    /// replay credits each one the moment its requirements hold.
    pub fn ambient_producers(&self) -> impl Iterator<Item = (&str, &[String])> {
        self.ambient
            .iter()
            .filter(|g| default_credit(g))
            .map(|g| (g.flag.as_str(), g.requires.as_slice()))
    }

    /// A walk from the start of the delve, one step at a time, through the
    /// replay state machine — for a caller that chooses the order itself rather
    /// than replaying a [`Playthrough`] (spec-0025: `DW0485` asks its question
    /// over every order a branch admits, not only the exported one).
    pub fn walk(&self) -> Walk<'_, 'a> {
        Walk {
            flow: self,
            st: self.initial_state(),
            complete_at: None,
            taken: 0,
            performed: None,
            story: None,
            deeds_done: BTreeSet::new(),
        }
    }

    /// [`Self::walk`] under the **guaranteed** stance: an ambient producer is
    /// credited only once the path performs its trigger ([`Walk::perform`]), and
    /// a producer no trigger owns is never credited. The same state machine
    /// ([`Self::advance_with`], [`Self::saturate_ambient_with`]) the replay and
    /// [`Self::act_debts`] run, with the one predicate that says which
    /// producers have fired — so "this flag is set at this step" has one model,
    /// asked at the strength the question needs. Read by the forcing rule
    /// (`plan::PathFiring`).
    pub fn walk_performing(&self) -> Walk<'_, 'a> {
        Walk {
            flow: self,
            st: self.initial_state_with(&|_| false),
            complete_at: None,
            taken: 0,
            performed: Some(BTreeSet::new()),
            story: None,
            deeds_done: BTreeSet::new(),
        }
    }

    /// **Every numeric gate on `p`, read at the position it is read at**
    /// (`DW0879`).
    ///
    /// The replay is the only thing in this model with a notion of *when*: the
    /// fixpoint in [`Self::solve`] is monotone and has no position to evaluate a
    /// comparison at, which is exactly why this rule cannot live there. Walking
    /// `p` with [`Self::advance`] — the one transition function — carries each
    /// declared datum's value forward through every write the path performs, and
    /// at each objective asks whether the gate that objective declares can hold
    /// *there*.
    ///
    /// **A refusal is withheld unless the order is forced.** A player may
    /// complete two objectives with no `after` between them in either order, so
    /// a gate that fails under the exported order and holds under another is not
    /// a defect — it is a path this walk happened to pick. So a term is refused
    /// only when every write the walk applied to that datum is chained into one
    /// order by the campaign's own `after` and `quest-complete` relations, and
    /// that chain ends before the gate ([`Self::forced_before`]). Where a write
    /// to the datum was reached and NOT applied, the value depends on more than
    /// the order and the term is withheld too. Both are counted in
    /// [`StateWalk::withheld`] rather than dropped.
    ///
    /// `branch` names the playthrough for a reader; `None` is the campaign's own
    /// critical path.
    pub fn state_gates(
        &self,
        p: &Playthrough,
        branch: Option<&str>,
    ) -> (Vec<StateGateCleared>, StateWalk) {
        let mut walk = StateWalk {
            data: self.initial.len(),
            undatable: self.undatable.len(),
            steps: p.steps.len(),
            ..StateWalk::default()
        };
        let mut out: Vec<StateGateCleared> = Vec::new();
        if self.initial.is_empty() {
            return (out, walk);
        }
        let ancestors = self.quest_ancestors();
        let mut st = self.initial_state();
        let mut complete_at: Option<(usize, String)> = None;
        for (i, step) in p.steps.iter().enumerate() {
            let pos = i + 1;
            if let Some(obj) = self.objective(&step.objective) {
                for cmp in obj
                    .gate()
                    .to_act(delvewright_dsl::Conditions::of(self.c))
                    .requires_state()
                {
                    walk.gates += 1;
                    let id = cmp.state.as_str();
                    // A census gate is answered by the census its step
                    // performs: the bodies the term needs, put in the box.
                    if self
                        .c
                        .quests
                        .content
                        .state_decl(id)
                        .is_some_and(|d| d.counts.is_some())
                    {
                        if cmp.holds(cmp.census_bodies()) {
                            walk.census += 1;
                        } else {
                            walk.undated += 1;
                        }
                        continue;
                    }
                    let held = st.state.get(id).copied().unwrap_or(Datum::Undatable);
                    match held.satisfies(cmp) {
                        Some(true) => continue,
                        None => {
                            walk.undated += 1;
                            continue;
                        }
                        Some(false) => {}
                    }
                    let applied: &[StateWriteRecord] =
                        st.wrote.get(id).map(|v| v.as_slice()).unwrap_or(&[]);
                    if st.unapplied.contains(id)
                        || !self.forced_before(applied, &step.objective, &ancestors)
                    {
                        walk.withheld += 1;
                        continue;
                    }
                    // `satisfies` answered `Some(false)`, which only a `Known`
                    // value can, so the value is there to name in the message.
                    let Datum::Known(v) = held else {
                        unreachable!("an undatable value answers None, not Some(false)")
                    };
                    out.push(StateGateCleared {
                        position: pos,
                        quest: step.quest.clone(),
                        objective: step.objective.clone(),
                        state: id.to_string(),
                        op: cmp.op,
                        value: cmp.value,
                        held: v,
                        by: applied.last().map(|w| StateBlame {
                            beat: w.beat.clone(),
                            position: w.position,
                            verb: w.verb,
                        }),
                        branch: branch.map(str::to_string),
                    });
                }
            }
            self.advance(&mut st, step, pos, &mut complete_at);
        }
        walk.writes = st.wrote.values().map(Vec::len).sum();
        (out, walk)
    }

    /// Are `applied` — the writes this walk performed on one datum, in the order
    /// it performed them — forced into exactly that order, and forced to finish
    /// before `objective` activates?
    ///
    /// The relation is the campaign's own, and nothing weaker: an objective's
    /// transitive `after` closure inside its quest, and the `quest-complete`
    /// trigger chain between quests. Two writes in one bundle are already
    /// ordered by the bundle's own effect list, so a beat precedes itself here.
    ///
    /// An empty `applied` is forced vacuously — the datum still holds its
    /// declared `initial`, and no play order changes that.
    fn forced_before(
        &self,
        applied: &[StateWriteRecord],
        objective: &str,
        ancestors: &BTreeMap<String, BTreeSet<String>>,
    ) -> bool {
        let gate = Beat::Objective(objective.to_string());
        let mut prev: Option<&Beat> = None;
        for w in applied {
            if let Some(p) = prev
                && !self.beat_precedes(p, &w.beat, ancestors)
            {
                return false;
            }
            prev = Some(&w.beat);
        }
        match prev {
            None => true,
            Some(last) => self.beat_precedes(last, &gate, ancestors),
        }
    }

    /// Does beat `a` necessarily happen at or before beat `b`, in every legal
    /// play order? A beat precedes itself: one bundle's effect list is ordered.
    fn beat_precedes(
        &self,
        a: &Beat,
        b: &Beat,
        ancestors: &BTreeMap<String, BTreeSet<String>>,
    ) -> bool {
        if a == b {
            return true;
        }
        let ancestor = |p: &str, q: &str| {
            ancestors
                .get(q)
                .is_some_and(|set| set.contains(p) && p != q)
        };
        match (a, b) {
            (Beat::Objective(x), Beat::Objective(y)) => {
                let (Some(qx), Some(qy)) = (self.objective_quest(x), self.objective_quest(y))
                else {
                    return false;
                };
                if qx == qy {
                    self.completes_before_armed(x, y)
                } else {
                    ancestor(qx, qy)
                }
            }
            // A quest's `on_complete` runs once every objective of that quest is
            // done, so every objective of it precedes it.
            (Beat::Objective(x), Beat::QuestComplete(q)) => self
                .objective_quest(x)
                .is_some_and(|qx| qx == q || ancestor(qx, q)),
            // …and it runs before any beat of a quest it triggers. Never before a
            // beat of its OWN quest.
            (Beat::QuestComplete(q), Beat::Objective(y)) => {
                self.objective_quest(y).is_some_and(|qy| ancestor(q, qy))
            }
            (Beat::QuestComplete(p), Beat::QuestComplete(q)) => ancestor(p, q),
            // A trigger is a party act the quest DAG does not order: nothing
            // provably precedes or follows it.
            (Beat::Trigger(_), _) | (_, Beat::Trigger(_)) => false,
        }
    }

    /// Per quest, every quest that must complete before it activates — the
    /// transitive closure of the `quest-complete` trigger chain.
    fn quest_ancestors(&self) -> BTreeMap<String, BTreeSet<String>> {
        let mut parent: BTreeMap<&str, &str> = BTreeMap::new();
        for q in &self.c.quests.content.quests {
            if let Trigger::QuestComplete { quest } = &q.trigger {
                parent.insert(q.id.as_str(), quest.as_str());
            }
        }
        let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for q in &self.c.quests.content.quests {
            let mut set = BTreeSet::new();
            let mut cur = q.id.as_str();
            // A cycle here is `DW0130`'s to refuse; bound the walk so this cannot
            // hang on a campaign that carries one.
            for _ in 0..self.c.quests.content.quests.len() {
                let Some(p) = parent.get(cur) else { break };
                if !set.insert((*p).to_string()) {
                    break;
                }
                cur = p;
            }
            out.insert(q.id.as_str().to_string(), set);
        }
        out
    }

    /// The index of the world [`Self::playthrough`] exported, when one completes
    /// the finale.
    pub fn playthrough_world(&self) -> Option<usize> {
        let finale = self.c.quest_plan.content.finale.as_str();
        self.worlds
            .iter()
            .position(|w| self.solve(w).completed.contains(finale))
    }

    /// A concrete n-agent **division of labour** for the declared party size
    /// (spec-0018), or why none exists.
    ///
    /// Party progression makes an `after: [obj/a, obj/b]` AND-join the primitive
    /// two players split: A clears one arm, B the other, and the successor's guard
    /// — every term a `#party` read — opens for both. A campaign that *declares*
    /// `min_players: n` is claiming its beats need n players, and this is the
    /// machine-checkable content of that claim: somewhere on the proven
    /// playthrough there must be a join with **n arms that are independently
    /// reachable at the join's frontier** — the replay state just before the
    /// earliest arm — with no arm waiting on a sibling. Assignment is then the
    /// deterministic round-robin over that arm list.
    ///
    /// `min_players: 1` never calls this: a party of one is the single-agent
    /// proof [`Self::replay`] already gives, and every pre-spec-0018 campaign
    /// keeps exactly that verdict.
    pub fn divide(&self, p: &Playthrough, n: usize) -> Result<Division, DivisionFailure> {
        let mut st8 = self.initial_state();
        let mut complete_at: Option<(usize, String)> = None;
        // The step position at which each objective completes on the path, and
        // the frontier state captured before it.
        let mut best: Option<Division> = None;
        let mut widest = 0usize;
        let mut widest_join: Option<String> = None;

        // Where each objective sits on the path (1-based), so a join's frontier
        // is the state before its EARLIEST arm.
        let pos_of: BTreeMap<&str, usize> = p
            .steps
            .iter()
            .enumerate()
            .map(|(i, s)| (s.objective.as_str(), i + 1))
            .collect();

        for (i, st) in p.steps.iter().enumerate() {
            let pos = i + 1;
            // Every join whose earliest arm completes at THIS position: the
            // current state is that join's frontier (nothing of the join is done).
            for (join, arms) in self.and_joins() {
                let earliest = arms.iter().filter_map(|a| pos_of.get(a.as_str())).min();
                if earliest != Some(&pos) {
                    continue;
                }
                let free: Vec<String> = arms
                    .iter()
                    .filter(|a| self.arm_is_free(a, &st8, &arms))
                    .cloned()
                    .collect();
                if free.len() > widest {
                    widest = free.len();
                    widest_join = Some(join.clone());
                }
                if free.len() >= n && best.is_none() {
                    let mut agents: Vec<Vec<String>> = vec![Vec::new(); n];
                    for (k, arm) in free.iter().enumerate() {
                        agents[k % n].push(arm.clone());
                    }
                    best = Some(Division {
                        join: join.clone(),
                        agents,
                    });
                }
            }
            self.advance(&mut st8, st, pos, &mut complete_at);
        }

        best.ok_or(DivisionFailure {
            party: n,
            widest,
            join: widest_join,
        })
    }

    /// Every AND-join on the campaign: `(objective id, its `after` arms)` for each
    /// objective with two or more prerequisites, in deterministic content order.
    fn and_joins(&self) -> Vec<(String, Vec<String>)> {
        let mut out = Vec::new();
        for q in &self.c.quests.content.quests {
            for o in &q.objectives {
                // An AND-join is two or more prerequisites ALL of which must
                // be done; a quorum's members are not one (spec-0134 §7).
                let required = o.after_required();
                if required.len() >= 2 {
                    out.push((
                        o.id().as_str().to_string(),
                        required.iter().map(|a| a.as_str().to_string()).collect(),
                    ));
                }
            }
        }
        out
    }

    /// Can one agent take `arm` starting from the join's frontier state, without
    /// waiting for any SIBLING arm? (Quest active, own `after` already done,
    /// flag gates satisfied, and for a `talk-to` a takeable completing option.)
    fn arm_is_free(&self, arm: &str, st: &ReplayState, siblings: &[String]) -> bool {
        let Some((quest, obj)) = self.c.quests.content.quests.iter().find_map(|q| {
            q.objectives
                .iter()
                .find(|o| o.id().as_str() == arm)
                .map(|o| (q, o))
        }) else {
            return false;
        };
        if !st.active.contains(quest.id.as_str()) {
            return false;
        }
        if obj
            .after_edges()
            .iter()
            .any(|a| siblings.iter().any(|s| s == a.as_str()))
            || !self.after_open(obj, st)
        {
            return false;
        }
        if obj
            .gate()
            .to_act(delvewright_dsl::Conditions::of(self.c))
            .requires_flags()
            .iter()
            .any(|f| !st.flags.contains(f.as_str()))
        {
            return false;
        }
        if obj
            .gate()
            .to_act(delvewright_dsl::Conditions::of(self.c))
            .forbids_flags()
            .iter()
            .any(|f| st.flags.contains(f.as_str()))
        {
            return false;
        }
        if let Objective::TalkTo { npc, .. } = obj {
            let takeable = self
                .worlds
                .iter()
                .map(|w| self.solve(w))
                .filter_map(|s| s.talk_option.get(arm).copied())
                .any(|k| self.option_takeable_now(npc.as_str(), k, st));
            if !takeable {
                return false;
            }
        }
        true
    }

    // -- internals ---------------------------------------------------------

    /// The replay's starting state: campaign-start quests active, ambient
    /// (trigger / trap payload / trap-disarm) flags saturated.
    fn initial_state(&self) -> ReplayState {
        self.initial_state_with(&default_credit)
    }

    /// [`Self::initial_state`], crediting only the ambient producers `allow`
    /// admits.
    fn initial_state_with(&self, allow: &dyn Fn(&GatedFlag) -> bool) -> ReplayState {
        let mut st = ReplayState::default();
        for q in &self.c.quests.content.quests {
            if matches!(q.trigger, Trigger::CampaignStart) {
                st.active.insert(q.id.as_str().to_string());
            }
        }
        for (id, v) in &self.initial {
            st.state
                .insert(id.clone(), self.datum_at_start(id, *v, &self.undatable));
        }
        self.saturate_ambient_with(&mut st.flags, allow);
        st
    }

    /// **What datum `id` holds in a walk's first state**, `undatable` the
    /// data that walk cannot date: its declared `initial` where the walk dates
    /// it; for a census no body can stand in yet ([`census_feeds`]), zero,
    /// until a wave that feeds it is seated ([`Self::feed_censuses`]); else
    /// undatable. The one answer every walk's first state takes.
    fn datum_at_start(&self, id: &str, initial: i64, undatable: &BTreeSet<String>) -> Datum {
        if !undatable.contains(id) {
            Datum::Known(initial)
        } else if self.census_feed.contains_key(id) {
            Datum::Known(0)
        } else {
            Datum::Undatable
        }
    }

    /// Wave `wave` is seated here: every census it can feed may count a body
    /// from now on, at a moment no walk dates.
    fn feed_censuses(&self, st: &mut ReplayState, wave: &str) {
        for (id, feeders) in &self.census_feed {
            if feeders.contains(wave) {
                st.state.insert(id.clone(), Datum::Undatable);
            }
        }
    }

    /// Apply one path step: complete its objective, fire its effect bundles,
    /// cascade quest completions and re-saturate ambient producers. The single
    /// transition function of the replay state machine — shared by [`Self::replay`]
    /// (which checks each step's guards first) and [`Self::divide`] (which snapshots
    /// the state before each step).
    fn advance(
        &self,
        st: &mut ReplayState,
        step: &PathStep,
        pos: usize,
        complete_at: &mut Option<(usize, String)>,
    ) {
        self.advance_with(st, step, pos, complete_at, &default_credit);
    }

    /// [`Self::advance`], crediting only the ambient producers `allow` admits.
    fn advance_with(
        &self,
        st: &mut ReplayState,
        step: &PathStep,
        pos: usize,
        complete_at: &mut Option<(usize, String)>,
        allow: &dyn Fn(&GatedFlag) -> bool,
    ) {
        // A failed objective's step settles nothing new and fires nothing:
        // the bundle that failed it was the story's account (`fail-objective`).
        let fails = st.failed.contains(&step.objective);
        st.done_obj.insert(step.objective.clone());
        st.fired.clear();
        st.undecided.clear();
        let expires = st.expired.contains(&step.objective) && !fails;
        if let Some(n) = step.talk_option
            && !expires
            && !fails
        {
            for f in self.option_sets(&step.objective, n) {
                st.flags.insert(f);
            }
        }
        // spec-0133 §5: an objective this world expires settles here by the
        // clock — its `on_expire` fires, its completion bundle does not.
        if fails {
        } else if expires {
            if let Some((qi, oi, o)) = self.objective_site(&step.objective)
                && let Some(l) = o.limit()
            {
                let beat = Beat::Objective(step.objective.clone());
                let base = format!("/content/quests/{qi}/objectives/{oi}/limit/on_expire");
                self.fire(
                    l.on_expire(),
                    &base,
                    st,
                    complete_at,
                    pos,
                    &step.objective,
                    &beat,
                );
            }
        } else if let Some(quest) = self.quest(&step.quest)
            && let Some(effs) = quest
                .on_objective_complete
                .get(&delvewright_dsl::ObjectiveId(step.objective.clone()))
        {
            let beat = Beat::Objective(step.objective.clone());
            let base = format!(
                "/content/quests/{}/on_objective_complete/{}",
                self.quest_index(&step.quest),
                step.objective
            );
            self.fire(effs, &base, st, complete_at, pos, &step.objective, &beat);
        }
        // spec-0134 §7: a quorum that holds now lapses every member not done —
        // settled, its completion bundle never fired — before its quest is
        // asked whether it is complete.
        self.lapse(st);
        // Quest completion cascade.
        loop {
            let mut progressed = false;
            for q in &self.c.quests.content.quests {
                let qid = q.id.as_str();
                if st.done_quest.contains(qid) || !st.active.contains(qid) {
                    continue;
                }
                if !q
                    .objectives
                    .iter()
                    .all(|o| st.done_obj.contains(o.id().as_str()))
                {
                    continue;
                }
                st.done_quest.insert(qid.to_string());
                let beat = Beat::QuestComplete(qid.to_string());
                let base = format!("/content/quests/{}/on_complete", self.quest_index(qid));
                self.fire(
                    &q.on_complete,
                    &base,
                    st,
                    complete_at,
                    pos,
                    &step.objective,
                    &beat,
                );
                for other in &self.c.quests.content.quests {
                    if let Trigger::QuestComplete { quest } = &other.trigger
                        && quest.as_str() == qid
                        && !st.barred.contains(other.id.as_str())
                    {
                        st.active.insert(other.id.as_str().to_string());
                    }
                }
                progressed = true;
            }
            if !progressed {
                break;
            }
        }
        self.saturate_ambient_with(&mut st.flags, allow);
    }

    /// **Whether `o`'s `after` holds in this walk** (spec-0134 §7): through
    /// [`Objective::after_holds`], the one definition — a plain prerequisite
    /// settled (done, expired or lapsed), a quorum's members counted done only
    /// when completed by their act.
    fn after_open(&self, o: &Objective, st: &ReplayState) -> bool {
        o.after_holds(&|a| st.done_obj.contains(a), &|a| completed(st, a))
    }

    /// Whether some quorum naming `member` holds by `done`.
    fn quorum_holds_for(&self, member: &str, done: &dyn Fn(&str) -> bool) -> bool {
        quorums(self.c)
            .into_iter()
            .any(|(_, q)| q.any.iter().any(|m| m.as_str() == member) && q.holds(done))
    }

    /// Lapse every member of every quorum that holds and is not yet done
    /// (spec-0134 §7).
    fn lapse(&self, st: &mut ReplayState) {
        for (_, q) in quorums(self.c) {
            if !q.holds(&|a| completed(st, a)) {
                continue;
            }
            for m in &q.any {
                if st.done_obj.insert(m.as_str().to_string()) {
                    st.lapsed.insert(m.as_str().to_string());
                }
            }
        }
    }

    /// The objective with this id, anywhere in the campaign.
    fn objective(&self, id: &str) -> Option<&'a Objective> {
        self.c
            .quests
            .content
            .quests
            .iter()
            .flat_map(|q| &q.objectives)
            .find(|o| o.id().as_str() == id)
    }

    /// The objective with this id, with its quest's index and its own index
    /// in that quest — the coordinates its `limit.on_expire` pointer is built
    /// from.
    fn objective_site(&self, id: &str) -> Option<(usize, usize, &'a Objective)> {
        self.c
            .quests
            .content
            .quests
            .iter()
            .enumerate()
            .find_map(|(qi, q)| {
                q.objectives
                    .iter()
                    .enumerate()
                    .find(|(_, o)| o.id().as_str() == id)
                    .map(|(oi, o)| (qi, oi, o))
            })
    }

    /// The quest that owns `id`.
    fn objective_quest(&self, id: &str) -> Option<&'a str> {
        self.c
            .quests
            .content
            .quests
            .iter()
            .find(|q| q.objectives.iter().any(|o| o.id().as_str() == id))
            .map(|q| q.id.as_str())
    }

    /// Whether objective `earlier` has completed, in every legal play order, before
    /// objective `later` can activate: both are declared by one quest and
    /// `earlier` is in `later`'s transitive `after` closure. `emit::quest::pending_guard`
    /// holds `later` until every `after` objective's score is set, and a completed
    /// objective's score is never cleared, so the relation is the emitter's own.
    ///
    /// Across quests it answers `false` — the quest-chain order is
    /// [`Self::beat_precedes`]'s to add, from the ancestor map it is handed.
    pub(crate) fn completes_before_armed(&self, earlier: &str, later: &str) -> bool {
        match (self.objective_quest(earlier), self.objective_quest(later)) {
            (Some(qe), Some(ql)) if qe == ql => self.after_closure(later).contains(earlier),
            _ => false,
        }
    }

    /// **Whether objectives `a` and `b` can both be pending at one moment**, as
    /// far as the emitter shows it: both declared by one quest (one quest is
    /// active as a whole), neither in the other's transitive `after` closure
    /// ([`Self::completes_before_armed`]), and no flag one requires the other
    /// forbids. Across quests it answers `false`: co-presence there needs a
    /// quest-co-activation model this compiler does not have, and the
    /// direction that withholds is the one that cannot invent a defect. The one
    /// answer every proof that asks "open together" reads (`DW0878`, `DW1110`).
    pub(crate) fn can_be_open_together(&self, a: &str, b: &str) -> bool {
        let (Some(oa), Some(ob)) = (self.objective(a), self.objective(b)) else {
            return false;
        };
        let (ga, gb) = (oa.gate(), ob.gate());
        let exclusive = |r: &[delvewright_dsl::FlagId], f: &[delvewright_dsl::FlagId]| {
            r.iter().any(|x| f.contains(x))
        };
        matches!((self.objective_quest(a), self.objective_quest(b)), (Some(qa), Some(qb)) if qa == qb)
            && !exclusive(
                ga.to_act(delvewright_dsl::Conditions::of(self.c))
                    .requires_flags(),
                gb.to_act(delvewright_dsl::Conditions::of(self.c))
                    .forbids_flags(),
            )
            && !exclusive(
                gb.to_act(delvewright_dsl::Conditions::of(self.c))
                    .requires_flags(),
                ga.to_act(delvewright_dsl::Conditions::of(self.c))
                    .forbids_flags(),
            )
            && !self.completes_before_armed(a, b)
            && !self.completes_before_armed(b, a)
    }

    /// The transitive `after` closure of `id` — every beat the DSL declares must
    /// precede it.
    fn after_closure(&self, id: &str) -> BTreeSet<String> {
        let mut seen = BTreeSet::new();
        let mut stack = vec![id.to_string()];
        while let Some(cur) = stack.pop() {
            let Some(o) = self.objective(&cur) else {
                continue;
            };
            // What the DSL declares MUST precede: a quorum's member may lapse.
            for a in o.after_required() {
                if seen.insert(a.as_str().to_string()) {
                    stack.push(a.as_str().to_string());
                }
            }
        }
        seen
    }

    /// The `(npc, node)` the dialogue option that takes `step` opens next, when
    /// the step is a `talk-to` taken by an option with a `next`.
    fn talk_next(&self, step: &PathStep) -> Option<(String, String)> {
        let n = step.talk_option?;
        let npc = match self.objective(&step.objective) {
            Some(Objective::TalkTo { npc, .. }) => npc.as_str(),
            _ => return None,
        };
        let t = self.trees.iter().find(|t| t.npc == npc)?;
        let next = t.options.iter().find(|o| o.n == n)?.next.clone()?;
        Some((npc.to_string(), next))
    }

    /// Whether the emitted dialog draws option `o` in state `st` — the model of
    /// `emit::dialogue::option_display_conditions`: every flag it requires set,
    /// none it forbids set, and every objective it completes pending under the
    /// objective's whole guard (`emit::quest::pending_guard`, spec-0093 §6.3):
    /// its quest running, every `after` complete, its gate's flags holding, and
    /// not yet done. A numeric term is read as open, so the model never hides an
    /// option the datapack might draw.
    fn option_drawn(&self, o: &OptModel, st: &ReplayState) -> bool {
        o.requires.iter().all(|f| st.flags.contains(f))
            && !o.forbids.iter().any(|f| st.flags.contains(f))
            && o.completes.iter().all(|obj| self.objective_armed(obj, st))
    }

    /// Whether objective `obj` is armed in state `st` — the model of
    /// `emit::quest::pending_guard`: not yet done, its quest running, every
    /// `after` complete, and its gate's flags holding. A numeric term is read as
    /// open, so the model never disarms an objective the datapack might arm.
    fn objective_armed(&self, obj: &str, st: &ReplayState) -> bool {
        !st.done_obj.contains(obj)
            && self
                .objective_quest(obj)
                .is_some_and(|q| st.active.contains(q))
            && self.objective(obj).is_none_or(|ob| {
                self.after_open(ob, st)
                    && ob
                        .gate()
                        .to_abstain(delvewright_dsl::Conditions::of(self.c))
                        .requires_flags()
                        .iter()
                        .all(|f| st.flags.contains(f.as_str()))
                    && !ob
                        .gate()
                        .to_abstain(delvewright_dsl::Conditions::of(self.c))
                        .forbids_flags()
                        .iter()
                        .any(|f| st.flags.contains(f.as_str()))
            })
    }

    /// [`Walk::dialogue_on_screen`] at state `st`: per NPC, the live scene root
    /// ([`Self::scene_root`]), every node reachable from it through drawn
    /// options, and the options drawn on those nodes.
    fn dialogue_on_screen(
        &self,
        casts: &BTreeMap<String, crate::compiler::cast::NpcCast>,
        st: &ReplayState,
        opened: Option<(&str, &str)>,
    ) -> DialogueOnScreen {
        let mut out = DialogueOnScreen::default();
        for t in &self.trees {
            let drawn = |o: &OptModel| self.option_drawn(o, st);
            let mut reach = match self.scene_root(casts, &t.npc, t, st) {
                Some(root) => reachable_from(t, &root, &drawn),
                None => BTreeSet::new(),
            };
            if let Some((npc, node)) = opened
                && npc == t.npc
            {
                reach.extend(reachable_from(t, node, &drawn));
            }
            let mut within: BTreeMap<usize, usize> = BTreeMap::new();
            for o in &t.options {
                let i = within.entry(o.node).or_insert(0);
                let at = *i;
                *i += 1;
                if reach.contains(&o.node) && drawn(o) {
                    out.options
                        .insert((t.npc.clone(), t.node_ids[o.node].clone(), at));
                }
            }
            for ni in reach {
                out.nodes.insert((t.npc.clone(), t.node_ids[ni].clone()));
            }
        }
        out
    }

    /// The dialogue node an NPC's right-click opens in state `st`: the scene
    /// [`crate::compiler::cast::governing_scene`] selects (the emitter's `dw.cast`
    /// dispatch), falling back to the stage-6 root when no clause governs. `None` when the governing scene is a bark pool or silence — a body
    /// with no options to press.
    fn scene_root(
        &self,
        casts: &BTreeMap<String, crate::compiler::cast::NpcCast>,
        npc: &str,
        t: &TreeModel,
        st: &ReplayState,
    ) -> Option<String> {
        crate::compiler::cast::scene_node(
            casts.get(npc),
            &t.root,
            |q| st.active.contains(q),
            &st.flags,
        )
    }

    /// The position of quest `id` in the quests document — the index its JSON
    /// pointers carry.
    fn quest_index(&self, id: &str) -> usize {
        self.c
            .quests
            .content
            .quests
            .iter()
            .position(|q| q.id.as_str() == id)
            .unwrap_or(usize::MAX)
    }

    fn quest(&self, id: &str) -> Option<&'a delvewright_dsl::Quest> {
        self.c
            .quests
            .content
            .quests
            .iter()
            .find(|q| q.id.as_str() == id)
    }

    /// **Every root a body of this tree's NPC can be put in front of**, given
    /// the quests that have begun and the flags that hold: the tree's declared
    /// stage-6 `root`, plus every `cast` ledger root whose quest is active and
    /// whose branch gate holds.
    ///
    /// The single authority for seeding a reachability walk over a tree, and the
    /// reason the model can see a scene only the ledger opens. `scene_root` asks
    /// a narrower question — which ONE root a right-click opens *at this instant*
    /// — because it models the emitted `dw.cast` dispatch, where later
    /// declaration wins. Reachability is the union over the whole playthrough:
    /// a node the ledger opens at any point is a node the party can stand in
    /// front of, whether or not some later clause replaces it.
    ///
    /// The quantifier is per world. A cast clause carrying `requires_flags` is a
    /// per-branch clause, so its root opens the node **in the worlds that hold
    /// those flags and no others** — which is exactly the granularity `DW0482`
    /// asks its question at. `forbids_flags` is ignored for the same reason the
    /// option walk ignores it: this model is monotone, and a negative gate that
    /// closes later cannot un-reach a node the party already stood in.
    ///
    /// `"unchanged"` needs no resolution here: it carries forward a root some
    /// earlier quest already declared, which is already in this union.
    fn entry_roots(
        &self,
        t: &TreeModel,
        active: &BTreeSet<String>,
        flags: &BTreeSet<String>,
    ) -> Vec<String> {
        let mut roots = vec![t.root.clone()];
        for cr in self.cast_roots.get(&t.npc).into_iter().flatten() {
            if !active.contains(&cr.quest) {
                continue;
            }
            if !cr.requires.iter().all(|f| flags.contains(f)) {
                continue;
            }
            if !roots.contains(&cr.root) {
                roots.push(cr.root.clone());
            }
        }
        roots
    }

    /// [`reachable_from`] over every entry point [`Self::entry_roots`] names.
    fn reachable_entered(
        &self,
        t: &TreeModel,
        active: &BTreeSet<String>,
        flags: &BTreeSet<String>,
        takeable: &dyn Fn(&OptModel) -> bool,
    ) -> BTreeSet<usize> {
        let mut seen = BTreeSet::new();
        for root in self.entry_roots(t, active, flags) {
            seen.extend(reachable_from(t, &root, takeable));
        }
        seen
    }

    /// Flags a dialogue option sets, looked up by the objective it completes.
    fn option_sets(&self, objective: &str, n: usize) -> Vec<String> {
        for t in &self.trees {
            if let Some(o) = t.options.iter().find(|o| o.n == n)
                && o.completes.iter().any(|c| c == objective)
            {
                return o.sets.clone();
            }
        }
        Vec::new()
    }

    /// Is option `n` of `npc` reachable from one of the roots the campaign can
    /// open at this point, through options whose own gates `flags` satisfies?
    /// (Branch selection is not applied here: the replay already committed to
    /// one option per `talk-to`.)
    fn option_takeable_now(&self, npc: &str, n: usize, st: &ReplayState) -> bool {
        let Some(t) = self.trees.iter().find(|t| t.npc == npc) else {
            return false;
        };
        let flags = &st.flags;
        let reach = self.reachable_entered(t, &st.active, flags, &|o: &OptModel| {
            o.requires.iter().all(|f| flags.contains(f))
                && !o.forbids.iter().any(|f| flags.contains(f))
        });
        t.options.iter().any(|o| {
            o.n == n
                && reach.contains(&o.node)
                && o.requires.iter().all(|f| flags.contains(f))
                && !o.forbids.iter().any(|f| flags.contains(f))
        })
    }

    /// Add every ambient (trigger / trap payload / trap-disarm) flag whose gate
    /// is satisfied, to fixpoint.
    /// [`Self::saturate_ambient`] over the producers `allow` admits.
    fn saturate_ambient_with(
        &self,
        flags: &mut BTreeSet<String>,
        allow: &dyn Fn(&GatedFlag) -> bool,
    ) {
        loop {
            let mut changed = false;
            for g in &self.ambient {
                if allow(g)
                    && g.requires.iter().all(|f| flags.contains(f))
                    && flags.insert(g.flag.clone())
                {
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
    }

    /// Fire an effect bundle at a concrete point in the replay: honor every gate
    /// against the current state, descend into `sequence` steps and `on_arrive`
    /// bundles, and skip `on_respawn`/`on_caught` reaction bundles.
    ///
    /// **The gate honored here is the whole gate**, not two of its three fields.
    /// Sibling effects are consecutive commands in one generated function and
    /// vanilla evaluates each `execute` condition where it stands, so a write's
    /// own `requires_state` is read against the value the bundle holds *at that
    /// effect* — which is what makes the value this walk carries the value the
    /// datapack produces. A numeric term the walk cannot decide (the datum is
    /// [`Datum::Undatable`]) is treated as OPEN: withholding a producer would be
    /// the unsound direction, and it is the same conservative stance the flag
    /// half already takes for `forbids_flags`.
    #[allow(clippy::too_many_arguments)]
    fn fire(
        &self,
        effs: &[QuestEffect],
        base: &str,
        st: &mut ReplayState,
        complete_at: &mut Option<(usize, String)>,
        pos: usize,
        objective: &str,
        beat: &Beat,
    ) {
        // **A value this list pinned, for the lines after it in the same list.**
        // The lines of one list are consecutive commands of one function, which
        // vanilla runs in one tick: no tick boundary falls between them, so no
        // undated write — a death, a purchase, a strike — can land between a
        // `set-state` and the gate that reads it a line later. A datum the walk
        // cannot date is therefore known, inside this list only, from the line
        // that pins it. Never inherited by a nested list (a `sequence` step or an
        // `on_arrive` runs at a later tick) and never carried past the list.
        if self.scene_roots.contains(base) && !st.scene_at.contains_key(base) {
            let data = st
                .state
                .iter()
                .map(|(k, d)| {
                    let v = match d {
                        Datum::Known(v) => Some(*v),
                        Datum::Undatable => None,
                    };
                    (k.clone(), v)
                })
                .collect();
            st.scene_at.insert(
                base.to_string(),
                SceneState {
                    flags: st.flags.clone(),
                    data,
                },
            );
        }
        let mut pinned: BTreeMap<String, i64> = BTreeMap::new();
        let value = |st: &ReplayState, pinned: &BTreeMap<String, i64>, id: &str| match st
            .state
            .get(id)
            .copied()
        {
            Some(Datum::Undatable) => pinned
                .get(id)
                .map_or(Datum::Undatable, |v| Datum::Known(*v)),
            other => other.unwrap_or(Datum::Undatable),
        };
        for (i, e) in effs.iter().enumerate() {
            let gated = !e
                .gate()
                .to_act(delvewright_dsl::Conditions::of(self.c))
                .requires_flags()
                .iter()
                .all(|f| st.flags.contains(f.as_str()))
                || e.gate()
                    .to_act(delvewright_dsl::Conditions::of(self.c))
                    .forbids_flags()
                    .iter()
                    .any(|f| st.flags.contains(f.as_str()));
            // A numeric term this walk can decide and that does not hold closes
            // the effect exactly as an unset flag does. `Some(false)` is the only
            // closing answer: `None` is undatable, and an undatable gate has not
            // been shown to close.
            let numerically_closed = e
                .gate()
                .to_act(delvewright_dsl::Conditions::of(self.c))
                .requires_state()
                .iter()
                .any(|cmp| value(st, &pinned, cmp.state.as_str()).satisfies(cmp) == Some(false));
            if gated || numerically_closed {
                // A write this walk did NOT perform is what makes a later gate's
                // value depend on more than the order — record it so a refusal
                // downstream can withhold rather than guess.
                if let Some((id, _)) = e.writes_state() {
                    st.unapplied.insert(id.as_str().to_string());
                }
                continue;
            }
            let path = format!("{base}/{i}");
            // Open, but only because a term could not be dated: the walk goes
            // on through it, and the line is recorded as not decided.
            let undatable = e
                .gate()
                .to_act(delvewright_dsl::Conditions::of(self.c))
                .requires_state()
                .iter()
                .any(|cmp| {
                    value(st, &pinned, cmp.state.as_str())
                        .satisfies(cmp)
                        .is_none()
                });
            if undatable {
                st.undecided.push(path.clone());
            }
            st.fired.push(path.clone());
            match &e.verb {
                Verb::SetFlag { flag, .. } => {
                    st.flags.insert(flag.as_str().to_string());
                }
                Verb::CampaignComplete { .. } => {
                    if complete_at.is_none() {
                        *complete_at = Some((pos, objective.to_string()));
                    }
                }
                // The objective is lost here, unless it has already settled.
                Verb::FailObjective { objective: o } => {
                    if !st.done_obj.contains(o.as_str()) {
                        st.failed.insert(o.as_str().to_string());
                    }
                }
                Verb::SetCheckpoint { .. } | Verb::Bonfire { .. } | Verb::BeginStealth { .. } => {
                    continue;
                }
                Verb::SpawnWave { wave } => self.feed_censuses(st, wave.as_str()),
                _ => {}
            }
            if let Some((id, w)) = e.writes_state() {
                let id = id.as_str().to_string();
                let initial = self.initial.get(&id).copied().unwrap_or(0);
                let before = st.state.get(&id).copied().unwrap_or(Datum::Undatable);
                let after = before.write(w, initial);
                if after == Datum::Undatable {
                    let pin = match w {
                        StateWrite::Set(v) => Some(i64::from(v)),
                        StateWrite::Clear => Some(initial),
                        StateWrite::Add(v) => pinned.get(&id).map(|p| p + i64::from(v)),
                    };
                    match pin {
                        Some(v) => {
                            pinned.insert(id.clone(), v);
                        }
                        None => {
                            pinned.remove(&id);
                        }
                    }
                }
                st.state.insert(id.clone(), after);
                st.wrote.entry(id).or_default().push(StateWriteRecord {
                    beat: beat.clone(),
                    position: pos,
                    verb: e.verb.tag(),
                    after,
                });
            }
            for (pseg, _, list) in e.nested_effect_lists_labeled() {
                let nested = format!("{path}/{pseg}");
                self.fire(list, &nested, st, complete_at, pos, objective, beat);
            }
        }
    }

    /// The monotone fixpoint, restricted to one branch world.
    fn solve(&self, world: &World) -> Solution {
        self.solve_with(
            world,
            &default_credit,
            &BTreeSet::new(),
            &BTreeSet::new(),
            &default_lapsed(self.c),
            &BTreeSet::new(),
            &Held::default(),
        )
    }

    /// **The quests that can have begun, and the flags that can be set, while
    /// `objective` is still pending**: one `(begun, flags)` state per branch
    /// world whose fixpoint begins the objective's quest, deduplicated — each
    /// world's fixpoint with that objective held never completed, so neither
    /// its quest's completion nor anything waiting on either can fire. Both
    /// sets only grow, so each state is one the party can reach before the
    /// objective completes and every pending state of its world can still
    /// reach — what `DW0858` judges the objective's NPC at.
    ///
    /// **The objective's own flag gate bounds the states** (`requires`,
    /// `forbids`, its conditions' flags included). No effect clears a flag, so
    /// one it forbids closes it for good: the state is the one the party
    /// settles in with no such flag set, and a bundle that would set one —
    /// with whatever it completes and opens — has not fired. A state that
    /// lacks a flag it requires never asks it, and is left out and counted.
    ///
    /// Where some world's own fixpoint completes the objective, a world that
    /// begins the quest and never completes it — no entry point of the NPC
    /// reaches a completing option there, as on a branch that never sets the
    /// flag the option or its root requires — is a fork the story declared
    /// away from the objective, not a world that asks it of the party: its
    /// state is left out and counted (the second value). Where no world
    /// completes it, every world that begins the quest is kept.
    pub fn settled_while_pending(
        &self,
        quest: &str,
        objective: &Objective,
    ) -> (Vec<PendingState>, usize) {
        let gate = objective
            .gate()
            .to_act(delvewright_dsl::Conditions::of(self.c));
        let id = objective.id().as_str();
        let (mut asked, mut unasked): (Vec<PendingState>, Vec<PendingState>) =
            (Vec::new(), Vec::new());
        let mut closed: Vec<PendingState> = Vec::new();
        for w in &self.worlds {
            let whole = self.solve(w);
            let s = self.solve_with(
                w,
                &default_credit,
                &BTreeSet::new(),
                &BTreeSet::new(),
                &default_lapsed(self.c),
                &BTreeSet::new(),
                &Held {
                    objective: Some(id.to_string()),
                    flags: gate
                        .forbids_flags()
                        .iter()
                        .map(|f| f.as_str().to_string())
                        .collect(),
                    settable: whole.flags,
                },
            );
            if !s.active.contains(quest) {
                continue;
            }
            let into = if !gate
                .requires_flags()
                .iter()
                .all(|f| s.flags.contains(f.as_str()))
            {
                &mut closed
            } else if whole.completable.contains(id) {
                &mut asked
            } else {
                &mut unasked
            };
            let state = (s.active, s.flags);
            if !into.contains(&state) {
                into.push(state);
            }
        }
        let closed = closed.len();
        if asked.is_empty() {
            (unasked, closed)
        } else {
            let left_out = unasked.iter().filter(|s| !asked.contains(s)).count();
            (asked, left_out + closed)
        }
    }

    /// [`Self::solve`] crediting only the ambient producers `credit` admits and
    /// never activating a quest in `barred` — a story world's fixpoint
    /// (spec-0108 §4.1): an elective act not performed produces nothing. What
    /// `held` names never completes and is never set ([`Held`]).
    #[allow(clippy::too_many_arguments)]
    fn solve_with(
        &self,
        world: &World,
        credit: &dyn Fn(&GatedFlag) -> bool,
        barred: &BTreeSet<String>,
        expired: &BTreeSet<String>,
        lapsed: &BTreeSet<String>,
        failed: &BTreeSet<String>,
        held: &Held,
    ) -> Solution {
        let mut s = Solution {
            lapsed: lapsed.clone(),
            ..Solution::default()
        };
        loop {
            let mut changed = false;
            self.saturate_ambient_tracked(&mut s.flags, &mut changed, &|g| {
                !held.flags.contains(&g.flag) && credit(g)
            });

            // Dialogue: options reachable from any root this world can put a body
            // in front of — the tree's own and every live `cast` ledger scene —
            // through takeable options, restricted to this world's selected
            // alternatives.
            let mut dlg_completes: BTreeMap<String, usize> = BTreeMap::new();
            let snapshot = s.flags.clone();
            let active = s.active.clone();
            for t in &self.trees {
                let takeable = |o: &OptModel| {
                    o.requires.iter().all(|f| snapshot.contains(f))
                        && !o.sets.iter().any(|f| held.flags.contains(f))
                        && self.selectable(&t.npc, o.n, world)
                };
                let reach = self.reachable_entered(t, &active, &snapshot, &takeable);
                for o in &t.options {
                    if !reach.contains(&o.node) || !takeable(o) {
                        continue;
                    }
                    for f in &o.sets {
                        if s.flags.insert(f.clone()) {
                            changed = true;
                        }
                    }
                    for c in &o.completes {
                        dlg_completes.entry(c.clone()).or_insert(o.n);
                    }
                }
            }

            for q in &self.c.quests.content.quests {
                let qid = q.id.as_str();
                if s.active.contains(qid) {
                    continue;
                }
                let now = match &q.trigger {
                    Trigger::CampaignStart => true,
                    Trigger::QuestComplete { quest } => s.completed.contains(quest.as_str()),
                };
                if now && !barred.contains(qid) {
                    s.active.insert(qid.to_string());
                    changed = true;
                }
            }

            for q in &self.c.quests.content.quests {
                if !s.active.contains(q.id.as_str()) {
                    continue;
                }
                for obj in &q.objectives {
                    let oid = obj.id().as_str();
                    if s.completable.contains(oid) || held.objective.as_deref() == Some(oid) {
                        continue;
                    }
                    let by_act = |a: &str| {
                        s.completable.contains(a)
                            && !expired.contains(a)
                            && !lapsed.contains(a)
                            && !failed.contains(a)
                    };
                    if !obj.after_holds(&|a| s.completable.contains(a), &by_act) {
                        continue;
                    }
                    // spec-0134 §7: a member this world lapses settles when its
                    // quorum holds, with no act — and produces nothing.
                    if lapsed.contains(oid) {
                        if self.quorum_holds_for(oid, &by_act) {
                            s.completable.insert(oid.to_string());
                            changed = true;
                        }
                        continue;
                    }
                    // A failed objective is settled by the story's
                    // `fail-objective`, with no act and nothing produced.
                    if failed.contains(oid) {
                        s.completable.insert(oid.to_string());
                        changed = true;
                        continue;
                    }
                    // spec-0133 §5: an objective this world expires settles by
                    // the clock, with no act — no option needed, its gate not
                    // read (§3 as amended), and its `on_expire` producers
                    // credited instead of its completion's.
                    let expires = expired.contains(oid);
                    if !expires
                        && !obj
                            .gate()
                            .to_act(delvewright_dsl::Conditions::of(self.c))
                            .requires_flags()
                            .iter()
                            .all(|f| s.flags.contains(f.as_str()))
                    {
                        continue;
                    }
                    if let Objective::TalkTo { .. } = obj
                        && !expires
                    {
                        let Some(&n) = dlg_completes.get(oid) else {
                            continue;
                        };
                        s.talk_option.insert(oid.to_string(), n);
                    }
                    let producers = if expires {
                        self.expire_flags.get(oid)
                    } else {
                        self.obj_flags.get(oid)
                    };
                    if held.stops(producers) {
                        continue;
                    }
                    s.completable.insert(oid.to_string());
                    produce(producers, &mut s.flags, &mut changed);
                    changed = true;
                }
            }

            for q in &self.c.quests.content.quests {
                let qid = q.id.as_str();
                if s.completed.contains(qid) || !s.active.contains(qid) {
                    continue;
                }
                if !q
                    .objectives
                    .iter()
                    .all(|o| s.completable.contains(o.id().as_str()))
                {
                    continue;
                }
                if held.stops(self.quest_flags.get(qid)) {
                    continue;
                }
                s.completed.insert(qid.to_string());
                produce(self.quest_flags.get(qid), &mut s.flags, &mut changed);
                changed = true;
            }

            if !changed {
                break;
            }
        }
        s
    }

    fn saturate_ambient_tracked(
        &self,
        flags: &mut BTreeSet<String>,
        changed: &mut bool,
        credit: &dyn Fn(&GatedFlag) -> bool,
    ) {
        for g in &self.ambient {
            if credit(g)
                && g.requires.iter().all(|f| flags.contains(f))
                && flags.insert(g.flag.clone())
            {
                *changed = true;
            }
        }
    }

    /// Is dialogue option `n` of `npc` the alternative this world selected? An
    /// option that sets no flag belongs to no group and is always selectable.
    fn selectable(&self, npc: &str, n: usize, world: &World) -> bool {
        match self.opt_group.get(&(npc.to_string(), n)) {
            None => true,
            Some(&g) => match world[g] {
                None => true,
                Some(a) => self.groups[g].alts[a].n == n,
            },
        }
    }
}

fn produce(src: Option<&Vec<GatedFlag>>, flags: &mut BTreeSet<String>, changed: &mut bool) {
    let Some(list) = src else { return };
    for g in list {
        if g.requires.iter().all(|f| flags.contains(f)) && flags.insert(g.flag.clone()) {
            *changed = true;
        }
    }
}

/// Flatten every stage-6 dialogue tree, assigning each option the same flat
/// 1-based index `plan::plan_npc` assigns.
fn flatten_trees(c: &Campaign) -> Vec<TreeModel> {
    let mut out = Vec::new();
    for tree in &c.dialogue.content.dialogues {
        let mut options = Vec::new();
        let mut node_ids = Vec::new();
        let mut index = BTreeMap::new();
        let mut n = 0usize;
        for (ni, node) in tree.nodes.iter().enumerate() {
            node_ids.push(node.id.as_str().to_string());
            index.insert(node.id.as_str().to_string(), ni);
            for opt in &node.options {
                n += 1;
                let mut sets = Vec::new();
                let mut completes = Vec::new();
                for e in &opt.effects {
                    match e {
                        DialogueEffect::SetFlag { flag } => sets.push(flag.as_str().to_string()),
                        DialogueEffect::CompleteObjective { objective } => {
                            completes.push(objective.as_str().to_string());
                        }
                        _ => {}
                    }
                }
                options.push(OptModel {
                    n,
                    node: ni,
                    next: opt.next.as_ref().map(|d| d.as_str().to_string()),
                    requires: opt
                        .gate()
                        .to_act(delvewright_dsl::Conditions::of(c))
                        .requires_flags()
                        .iter()
                        .map(|f| f.as_str().into())
                        .collect(),
                    forbids: opt
                        .gate()
                        .to_act(delvewright_dsl::Conditions::of(c))
                        .forbids_flags()
                        .iter()
                        .map(|f| f.as_str().into())
                        .collect(),
                    sets,
                    completes,
                });
            }
        }
        out.push(TreeModel {
            npc: tree.npc.as_str().to_string(),
            root: tree.root.as_str().to_string(),
            node_ids,
            index,
            options,
        });
    }
    out
}

/// Every `cast` ledger dialogue root the campaign declares, by NPC.
///
/// The ledger is the second entry point into a dialogue tree, and the DSL has
/// held that since spec-0020: `validate` seeds `DW0120`'s orphan walk from the
/// same set (`NpcDialogue::reachable_from`, "always relative to a root SET").
/// This is that set, in the flow model's own shape, so the two halves of the
/// engine agree about what a body can be shown.
fn cast_roots(c: &Campaign) -> BTreeMap<String, Vec<CastRoot>> {
    let mut out: BTreeMap<String, Vec<CastRoot>> = BTreeMap::new();
    for q in &c.quests.content.quests {
        for (npc, entry) in &q.cast {
            for p in entry.placements() {
                let Some(delvewright_dsl::CastDialogue::Root(r)) = &p.dialogue else {
                    continue;
                };
                out.entry(npc.as_str().to_string())
                    .or_default()
                    .push(CastRoot {
                        quest: q.id.as_str().to_string(),
                        root: r.as_str().to_string(),
                        requires: p
                            .gate()
                            .to_act(delvewright_dsl::Conditions::of(c))
                            .requires_flags()
                            .iter()
                            .map(|f| f.as_str().into())
                            .collect(),
                    });
            }
        }
    }
    out
}

/// Node indices reachable from `root` (a node id of `t`), traversing only
/// options `takeable` admits. The live [`crate::compiler::cast`] scene decides which root
/// a right-click actually opens, which is why this is parameterized.
fn reachable_from(
    t: &TreeModel,
    root: &str,
    takeable: &dyn Fn(&OptModel) -> bool,
) -> BTreeSet<usize> {
    let mut seen = BTreeSet::new();
    let Some(&root) = t.index.get(root) else {
        return seen;
    };
    let mut queue: VecDeque<usize> = VecDeque::new();
    queue.push_back(root);
    seen.insert(root);
    while let Some(ni) = queue.pop_front() {
        for o in t.options.iter().filter(|o| o.node == ni) {
            if !takeable(o) {
                continue;
            }
            if let Some(next) = &o.next
                && let Some(&nx) = t.index.get(next)
                && seen.insert(nx)
            {
                queue.push_back(nx);
            }
        }
    }
    seen
}

/// The flat option index of a group's **decline** alternative: no option of the
/// node is taken. Flat indices are 1-based, so no option is ever this one.
const DECLINE: usize = 0;

/// The XOR choice groups: a dialogue node's flag-setting options, one
/// alternative each, and — where no option of the node completes an objective —
/// a **decline** alternative that takes none of them: a player may leave a
/// conversation, or never open it, and a choice that completes nothing is one
/// nobody is made to take. A node with fewer than two alternatives is no group.
fn choice_groups(trees: &[TreeModel]) -> (Vec<ChoiceGroup>, BTreeMap<(String, usize), usize>) {
    let mut groups = Vec::new();
    let mut map = BTreeMap::new();
    for t in trees {
        for ni in 0..t.node_ids.len() {
            let mut alts: Vec<Alt> = t
                .options
                .iter()
                .filter(|o| o.node == ni && !o.sets.is_empty())
                .map(|o| Alt {
                    n: o.n,
                    flags: o.sets.clone(),
                })
                .collect();
            if alts.is_empty() {
                continue;
            }
            let free = !t
                .options
                .iter()
                .any(|o| o.node == ni && !o.completes.is_empty());
            if free {
                alts.push(Alt {
                    n: DECLINE,
                    flags: Vec::new(),
                });
            }
            if alts.len() < 2 {
                continue;
            }
            let g = groups.len();
            for a in alts.iter().filter(|a| a.n != DECLINE) {
                map.insert((t.npc.clone(), a.n), g);
            }
            groups.push(ChoiceGroup { alts });
        }
    }
    (groups, map)
}

/// **The data no ordered walk of this campaign can date**, and therefore the
/// data no comparison is ever refused against.
///
/// A flag is monotone and party-wide, so an ambient producer the party may fire
/// at any moment is credited unconditionally — the flag is either set or it is
/// not, and firing again changes nothing. A datum is neither: firing an ambient
/// `add-state` twice is a different number, and `at-least`/`at-most` read that
/// number. So the three ways a value stops being a function of the path are
/// named here, and each yields the whole datum rather than a moment of it:
///
/// 1. **An ambient root writes it** — an environment trigger, a trap payload, a
///    shortcut's `on_unlock`, a shop offer's effects. The party can walk over
///    and fire any of those, any number of times, at any point. (The shop case
///    is the one already stated in [`Flow::new`]'s producer table: a price is a
///    runtime balance no static model can date.)
/// 2. **A reaction bundle writes it** — the campaign's `on_death`, a dialogue
///    or quest `set-checkpoint`'s `on_respawn`, a `bonfire`'s `on_rest`, a
///    `begin-stealth`'s `on_caught`. Those fire when somebody dies, rests or is
///    seen, which is exactly the moment this model refuses to name — the stance
///    [`Flow::fire`] already takes by not descending into them.
/// 3. **A stake forfeits it** — `stakes[].state`. The forfeit is a field rather
///    than an effect, so no effect walk reaches it, and a death moves the number
///    by a proportion of whatever the purse held.
///
/// A fourth case is about the walk rather than the campaign: a `player`-scoped
/// datum under `min_players >= 2`. The replay is one agent's walk, and which
/// agent performs which arm of a division of labour is nothing the document
/// says, so "the acting player's value at this beat" is not a function of the
/// path either. A `party`-scoped datum has one holder and is unaffected.
fn undatable_state(c: &Campaign) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = BTreeSet::new();
    crate::compiler::plan::for_each_effect_root(c, &mut |site, effs| {
        let dated = matches!(
            site.root,
            crate::compiler::plan::EffectRoot::ObjectiveComplete { .. }
                | crate::compiler::plan::EffectRoot::QuestComplete(_)
        );
        collect_undated_writes(effs, !dated, &mut out, delvewright_dsl::Conditions::of(c));
    });
    for s in &c.quests.content.stakes {
        out.insert(s.state.as_str().to_string());
    }
    // A loop's `counts` (spec-0086 §3.4) moves on every crossing any body
    // makes, which no ordered walk dates; the loop replay in `plan` reads it
    // on its own terms.
    for l in &c.quests.content.loops {
        if let Some(counts) = &l.counts {
            out.insert(counts.as_str().to_string());
        }
    }
    // A census (spec-0134 §1) is written by the engine from the bodies in its
    // box, never by the path; at a step whose own gate reads it, the census the
    // step performs answers the term (`StateCompare::census_bodies`).
    for s in &c.quests.content.state {
        if s.counts.is_some() {
            out.insert(s.id.as_str().to_string());
        }
    }
    if crate::compiler::plan::min_players(c) >= 2 {
        for s in &c.quests.content.state {
            if s.scope == StateScope::Player {
                out.insert(s.id.as_str().to_string());
            }
        }
    }
    // A datum nothing declares has no `initial` to start from and no scope to
    // read it at; `DW0500` owns that, and this walk carries no opinion.
    out.retain(|id| c.quests.content.state_decl(id).is_some());
    out
}

/// The writes in `effs` that no replay dates: all of them when `all`, otherwise
/// only those inside a reaction bundle the replay does not fire.
///
/// The descent mirrors [`Flow::fire`] exactly — `sequence` steps and `on_arrive`
/// bundles are replayed, `on_respawn` / `on_rest` / `on_caught` are not — so the
/// two cannot disagree about which writes an ordered walk performs.
///
/// A write under a condition the replay cannot lean on (spec-0145 §7) is
/// undated too, with everything nested under it: the replay reads that
/// gate shut, and a proof that needs the write not to happen reads it open,
/// so no ordered walk dates it.
fn collect_undated_writes(
    effs: &[QuestEffect],
    all: bool,
    out: &mut BTreeSet<String>,
    conditions: &delvewright_dsl::Conditions,
) {
    for e in effs {
        let reaction = matches!(
            &e.verb,
            Verb::SetCheckpoint { .. } | Verb::Bonfire { .. } | Verb::BeginStealth { .. }
        );
        let unleaned = !e.gate().to_act(conditions).shut_by().is_empty();
        if (all || unleaned)
            && let Some((id, _)) = e.writes_state()
        {
            out.insert(id.as_str().to_string());
        }
        for list in e.nested_effect_lists() {
            collect_undated_writes(list, all || reaction || unleaned, out, conditions);
        }
    }
}

/// **The censuses that read zero until a wave is seated** (spec-0134 §1),
/// each with the waves that can feed it. The census is written by the engine
/// from the bodies in its box (`emit::census`), and the world is sealed
/// against every natural spawn (`gamerule spawn_mobs false`), so a body it counts stands in the world only
/// once something the campaign declares has seated one. A counted datum is
/// here when every such seat is a wave the replay dates:
///
/// * a census of a wave counts that wave's tagged bodies, fed by its spawn;
/// * a census of a kind other than the party's counts every body of the kind,
///   fed by each wave that seats one ([`delvewright_dsl::CensusOf::may_count_wave`]),
///   and only when no actor, NPC or vehicle wears that kind — a declared body
///   of the kind may stand in the box from the world's first state on.
///
/// A feeder's every `spawn-wave` must sit where the replay fires it — an
/// objective's or a quest's completion, not inside a reaction bundle
/// ([`collect_undated_writes`]'s descent) — or no walk could date the feed,
/// and the census is left undatable from the start, as is every census not
/// here: the party's own, a vehicle's riders, an actor's or an NPC's body.
fn census_feeds(c: &Campaign) -> BTreeMap<String, BTreeSet<String>> {
    use delvewright_dsl::CensusOf;
    let content = &c.quests.content;
    let mut undated: BTreeSet<String> = BTreeSet::new();
    crate::compiler::plan::for_each_effect_root(c, &mut |site, effs| {
        let dated = matches!(
            site.root,
            crate::compiler::plan::EffectRoot::ObjectiveComplete { .. }
                | crate::compiler::plan::EffectRoot::QuestComplete(_)
        );
        collect_undated_spawns(effs, !dated, &mut undated);
    });
    let worn: BTreeSet<String> = content
        .actors
        .iter()
        .map(crate::compiler::nav::actor_body_entity)
        .chain(
            c.npcs
                .content
                .npcs
                .iter()
                .map(crate::compiler::nav::npc_body_entity),
        )
        .chain(content.vehicles.iter().map(|v| v.entity.clone()))
        .collect();
    let mut out = BTreeMap::new();
    for s in &content.state {
        let Some(k) = &s.counts else { continue };
        let feeders: BTreeSet<String> = match &k.of {
            CensusOf::Wave(w) => std::iter::once(w.as_str().to_string()).collect(),
            CensusOf::Kind(kind) if !k.of.counts_the_party() && !worn.contains(kind) => content
                .waves
                .iter()
                .filter(|w| k.of.may_count_wave(w))
                .map(|w| w.id.as_str().to_string())
                .collect(),
            _ => continue,
        };
        if feeders.is_empty() || feeders.iter().any(|w| undated.contains(w)) {
            continue;
        }
        out.insert(s.id.as_str().to_string(), feeders);
    }
    out
}

/// The waves `effs` seats that no replay dates: every `spawn-wave` when
/// `all`, otherwise only those inside a reaction bundle the replay does not
/// fire — [`collect_undated_writes`]'s descent.
fn collect_undated_spawns(effs: &[QuestEffect], all: bool, out: &mut BTreeSet<String>) {
    for e in effs {
        let reaction = matches!(
            &e.verb,
            Verb::SetCheckpoint { .. } | Verb::Bonfire { .. } | Verb::BeginStealth { .. }
        );
        if all && let Verb::SpawnWave { wave } = &e.verb {
            out.insert(wave.as_str().to_string());
        }
        for list in e.nested_effect_lists() {
            collect_undated_spawns(list, all || reaction, out);
        }
    }
}

/// Every flag read by a gate anywhere in the campaign: the `requires_flags` /
/// `forbids_flags` of every objective, dialogue option, environment trigger and
/// trap, plus those of **every effect the compiler can lower**, at every nesting
/// depth.
///
/// A choice group none of whose flags is read cannot change any reachability
/// verdict, so it never participates in world enumeration
/// ([`enumerate_worlds`]) — which makes this an inventory that must be
/// **complete or the model is imprecise**: a group whose flags are read only at a
/// root this misses stays unconstrained, and one world then holds two mutually
/// exclusive branch flags at once (a false green, in the union direction).
///
/// The effect half therefore walks [`crate::compiler::plan::for_each_effect_root`], the one
/// enumeration of the five roots emission lowers from, rather than a second
/// hand-maintained list of three. Unlike the producer model above
/// this needs no per-root policy: whether a firing is guaranteed does not change
/// whether its gate reads a flag, and the compiler emits that gate at all five
/// roots alike.
pub fn gate_flags(c: &Campaign) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    // A step that waits on a stated condition reads the play's term
    // ([`delvewright_dsl::stated_term`]) beside its flags: a term no effect
    // sets and no emitted line reads, so it is no flag of the story.
    let eat = |fs: &[delvewright_dsl::FlagId], out: &mut BTreeSet<String>| {
        for f in fs {
            if delvewright_dsl::stated_condition(f.as_str()).is_none() {
                out.insert(f.as_str().to_string());
            }
        }
    };
    for q in &c.quests.content.quests {
        for o in &q.objectives {
            eat(
                o.gate()
                    .to_act(delvewright_dsl::Conditions::of(c))
                    .requires_flags(),
                &mut out,
            );
            eat(
                o.gate()
                    .to_act(delvewright_dsl::Conditions::of(c))
                    .forbids_flags(),
                &mut out,
            );
        }
    }
    for t in &c.quests.content.triggers {
        eat(
            t.gate()
                .to_act(delvewright_dsl::Conditions::of(c))
                .requires_flags(),
            &mut out,
        );
        eat(
            t.gate()
                .to_act(delvewright_dsl::Conditions::of(c))
                .forbids_flags(),
            &mut out,
        );
    }
    for t in &c.quests.content.traps {
        eat(
            t.gate()
                .to_act(delvewright_dsl::Conditions::of(c))
                .requires_flags(),
            &mut out,
        );
        eat(
            t.gate()
                .to_act(delvewright_dsl::Conditions::of(c))
                .forbids_flags(),
            &mut out,
        );
    }
    // A loop's gate is its release (spec-0086): a branch flag only a loop reads
    // still decides which world the party walks.
    for l in &c.quests.content.loops {
        eat(
            l.gate()
                .to_act(delvewright_dsl::Conditions::of(c))
                .requires_flags(),
            &mut out,
        );
        eat(
            l.gate()
                .to_act(delvewright_dsl::Conditions::of(c))
                .forbids_flags(),
            &mut out,
        );
    }
    for tree in &c.dialogue.content.dialogues {
        for node in &tree.nodes {
            for o in &node.options {
                eat(
                    o.gate()
                        .to_act(delvewright_dsl::Conditions::of(c))
                        .requires_flags(),
                    &mut out,
                );
                eat(
                    o.gate()
                        .to_act(delvewright_dsl::Conditions::of(c))
                        .forbids_flags(),
                    &mut out,
                );
            }
        }
    }
    crate::compiler::plan::for_each_effect_root(c, &mut |_site, effs| {
        for e in effs {
            e.visit_deep(&mut |x| {
                for f in x
                    .gate()
                    .to_act(delvewright_dsl::Conditions::of(c))
                    .requires_flags()
                    .iter()
                    .chain(
                        x.gate()
                            .to_act(delvewright_dsl::Conditions::of(c))
                            .forbids_flags(),
                    )
                {
                    out.insert(f.as_str().to_string());
                }
            });
        }
    });
    // spec-0088: a lethal volume live from a story stage reads its flags too.
    for v in &c.quests.content.lethal_volumes {
        let g = v.gate();
        eat(
            g.to_act(delvewright_dsl::Conditions::of(c))
                .requires_flags(),
            &mut out,
        );
        eat(
            g.to_act(delvewright_dsl::Conditions::of(c)).forbids_flags(),
            &mut out,
        );
    }
    out
}

/// The branch worlds to solve, in deterministic order (all-first-alternative
/// first). Only groups whose flags are actually read participate; the product is
/// capped at [`MAX_WORLDS`], and groups past the cap stay unconstrained.
fn enumerate_worlds(groups: &[ChoiceGroup], read: &BTreeSet<String>) -> Vec<World> {
    let base: World = vec![None; groups.len()];
    let mut varying: Vec<usize> = Vec::new();
    let mut product = 1usize;
    for (i, g) in groups.iter().enumerate() {
        if !g
            .alts
            .iter()
            .any(|a| a.flags.iter().any(|f| read.contains(f)))
        {
            continue;
        }
        let next = product.saturating_mul(g.alts.len());
        if next > MAX_WORLDS {
            continue;
        }
        product = next;
        varying.push(i);
    }
    if varying.is_empty() {
        return vec![base];
    }
    let mut worlds = vec![base];
    for &g in &varying {
        let arity = groups[g].alts.len();
        let mut next = Vec::with_capacity(worlds.len() * arity);
        for w in &worlds {
            for a in 0..arity {
                let mut w2 = w.clone();
                w2[g] = Some(a);
                next.push(w2);
            }
        }
        worlds = next;
    }
    worlds
}

/// The finale quest and its transitive stage-4 `depends_on`, restricted to
/// `keep` (the quests that complete in the chosen world), in the order
/// [`quest_order`] walks them. Returns `(order, cyclic)`.
fn finale_order(c: &Campaign, keep: &BTreeSet<String>) -> (Vec<String>, bool) {
    let plan = &c.quest_plan.content;
    let mut needed: BTreeSet<&str> = BTreeSet::new();
    let mut stack = vec![plan.finale.as_str()];
    while let Some(q) = stack.pop() {
        if !keep.contains(q) || !needed.insert(q) {
            continue;
        }
        if let Some(x) = plan.quests.iter().find(|x| x.id.as_str() == q) {
            stack.extend(x.depends_on.iter().map(|d| d.as_str()));
        }
    }
    quest_order(c, &needed, false)
}

/// **Every** quest in `keep`, in the order [`quest_order`] walks them, rather
/// than only the finale's dependency closure — the branch playthrough's
/// ordering (spec-0025). A quest that can end the delve is walked as late as
/// its dependants allow: `campaign-complete` belongs to the path's last step,
/// so every other quest this world completes (an optional strand included) is
/// walked before it.
fn dag_order(c: &Campaign, keep: &BTreeSet<String>) -> (Vec<String>, bool) {
    let needed: BTreeSet<&str> = c
        .quest_plan
        .content
        .quests
        .iter()
        .map(|q| q.id.as_str())
        .filter(|q| keep.contains(*q))
        .collect();
    quest_order(c, &needed, true)
}

/// **The order a path walks the quests of `needed` in**: Kahn over stage-4
/// `depends_on`, a quest becoming ready once every dependency in `needed` is
/// walked, ties in the order quests became ready. Returns `(order, cyclic)`.
///
/// Three preferences break the ties, each only ever choosing among quests the
/// dependency order already allows:
///
/// * With `endings_last`, a quest that can end the delve
///   ([`quest_can_end_the_delve`]) waits until nothing else is ready.
/// * **A mode is entered after what it would hold** (spec-0140 §5): a quest
///   whose own bundles enter a mode that keeps some other quest — a mode that
///   can outlast the quest — waits while a ready quest that mode does not
///   keep could be walked first. Walked after the entry, that quest's
///   objectives would be held, and the path would stop there (`DW1124`).
/// * **While a mode is on, what it keeps is walked first**: the map's mode is
///   replayed over the walk as [`crate::compiler::plan::walk_modes`] replays
///   it over the path — entered and left by the `enter-mode`/`leave-mode`
///   lines of a walked quest's `on_objective_complete` and `on_complete`
///   (reaction bundles excepted), left by the settlement once no quest it
///   keeps is started and not complete — and a ready quest it keeps goes
///   before one it holds, so the held one is walked once the mode is left.
///
/// Where no order puts a held quest outside its mode, none is invented: the
/// path walks it inside, and `DW1124` refuses the build.
fn quest_order<'c>(
    c: &'c Campaign,
    needed: &BTreeSet<&'c str>,
    endings_last: bool,
) -> (Vec<String>, bool) {
    let plan = &c.quest_plan.content;
    let q = &c.quests.content;
    let deps: BTreeMap<&str, Vec<&str>> = plan
        .quests
        .iter()
        .map(|x| {
            (
                x.id.as_str(),
                x.depends_on.iter().map(|d| d.as_str()).collect(),
            )
        })
        .collect();
    let mut indeg: BTreeMap<&str, usize> = needed.iter().map(|x| (*x, 0)).collect();
    for x in needed {
        if let Some(ds) = deps.get(x) {
            for d in ds {
                if needed.contains(d) {
                    *indeg.get_mut(x).unwrap() += 1;
                }
            }
        }
    }
    let ending: BTreeSet<&str> = if endings_last {
        q.quests
            .iter()
            .filter(|x| quest_can_end_the_delve(x))
            .map(|x| x.id.as_str())
            .collect()
    } else {
        BTreeSet::new()
    };
    // Per quest, the mode lines its own bundles fire, in walk order:
    // `(enters, mode)`.
    let lines: BTreeMap<&str, Vec<(bool, &str)>> = q
        .quests
        .iter()
        .map(|x| (x.id.as_str(), mode_lines(x)))
        .collect();
    // The modes a quest enters that keep some other quest.
    let outlasting = |x: &str| -> Vec<&delvewright_dsl::Mode> {
        lines
            .get(x)
            .into_iter()
            .flatten()
            .filter(|(enters, _)| *enters)
            .filter_map(|(_, m)| q.mode(m))
            .filter(|m| m.keeps.iter().any(|k| k.as_str() != x))
            .collect()
    };
    let mut walked: BTreeSet<&str> = BTreeSet::new();
    let in_progress = |k: &str, walked: &BTreeSet<&str>, current: Option<&str>| -> bool {
        let Some(x) = q.quests.iter().find(|x| x.id.as_str() == k) else {
            return false;
        };
        let started = Some(k) == current
            || match &x.trigger {
                Trigger::CampaignStart => true,
                Trigger::QuestComplete { quest } => walked.contains(quest.as_str()),
            };
        started && !walked.contains(k)
    };
    let mut on: Option<&delvewright_dsl::Mode> = None;
    let mut ready: Vec<&'c str> = Vec::new();
    let mut held: VecDeque<&'c str> = VecDeque::new();
    let queue = |x: &'c str, ready: &mut Vec<&'c str>, held: &mut VecDeque<&'c str>| {
        if ending.contains(x) {
            held.push_back(x);
        } else {
            ready.push(x);
        }
    };
    for (x, _) in indeg.iter().filter(|&(_, &d)| d == 0) {
        queue(x, &mut ready, &mut held);
    }
    let mut order = Vec::new();
    loop {
        let pick = if ready.is_empty() {
            held.pop_front()
        } else {
            let kept = on.and_then(|m| ready.iter().position(|x| m.keeps(x)));
            let waits = |x: &str| {
                outlasting(x)
                    .iter()
                    .any(|m| ready.iter().any(|r| *r != x && !m.keeps(r)))
            };
            let i = kept
                .or_else(|| ready.iter().position(|x| !waits(x)))
                .unwrap_or(0);
            Some(ready.remove(i))
        };
        let Some(x) = pick else { break };
        // The mode over the quest's own walk, then its completion.
        for &(enters, m) in lines.get(x).into_iter().flatten() {
            let Some(m) = q.mode(m) else { continue };
            match (enters, on) {
                (true, Some(cur)) if cur.id == m.id => {}
                (true, _) => on = Some(m),
                (false, Some(cur)) if cur.id == m.id => on = None,
                (false, _) => {}
            }
            if let Some(cur) = on
                && !cur
                    .keeps
                    .iter()
                    .any(|k| in_progress(k.as_str(), &walked, Some(x)))
            {
                on = None;
            }
        }
        walked.insert(x);
        if let Some(cur) = on
            && !cur
                .keeps
                .iter()
                .any(|k| in_progress(k.as_str(), &walked, None))
        {
            on = None;
        }
        order.push(x.to_string());
        for r in needed {
            if deps.get(r).is_some_and(|ds| ds.contains(&x)) {
                let e = indeg.get_mut(*r).unwrap();
                *e -= 1;
                if *e == 0 {
                    queue(r, &mut ready, &mut held);
                }
            }
        }
    }
    let cyclic = order.len() != needed.len();
    (order, cyclic)
}

/// The `enter-mode` (`true`) and `leave-mode` (`false`) lines quest `x`'s
/// own bundles fire, in the order its walk fires them: each objective's
/// `on_objective_complete` in [`objectives_in_order`], then `on_complete`,
/// every nested list but a reaction bundle's (`on_respawn`, `on_rest`,
/// `on_caught`), which no walk dates.
fn mode_lines(x: &delvewright_dsl::Quest) -> Vec<(bool, &str)> {
    fn walk<'e>(list: &'e [QuestEffect], out: &mut Vec<(bool, &'e str)>) {
        for e in list {
            match &e.verb {
                Verb::EnterMode { mode } => out.push((true, mode.as_str())),
                Verb::LeaveMode { mode } => out.push((false, mode.as_str())),
                _ => {}
            }
            for (seg, _, nested) in e.nested_effect_lists_labeled() {
                if !matches!(seg.as_str(), "on_respawn" | "on_rest" | "on_caught") {
                    walk(nested, out);
                }
            }
        }
    }
    let mut out = Vec::new();
    for o in objectives_in_order(&x.objectives) {
        if let Some(list) = x.on_objective_complete.get(o.id()) {
            walk(list, &mut out);
        }
    }
    walk(&x.on_complete, &mut out);
    out
}

/// Whether any effect list `q` declares (its own `on_complete`, any objective's
/// `on_objective_complete`, and every list nested inside them) carries a
/// `campaign-complete`. Syntactic: a gated ending still counts, which only
/// moves a quest later in a branch walk.
fn quest_can_end_the_delve(q: &delvewright_dsl::Quest) -> bool {
    fn ends(effs: &[QuestEffect]) -> bool {
        effs.iter().any(|e| {
            matches!(e.verb, Verb::CampaignComplete { .. })
                || e.nested_effect_lists().into_iter().any(ends)
        })
    }
    ends(&q.on_complete) || q.on_objective_complete.values().any(|l| ends(l))
}

/// Order a quest's objectives by their intra-quest `after` DAG (Kahn); a cycle
/// (rejected elsewhere by `DW0140`) falls back to declaration order.
pub fn objectives_in_order(objectives: &[Objective]) -> Vec<&Objective> {
    let ids: Vec<&str> = objectives.iter().map(|o| o.id().as_str()).collect();
    let mut indeg: BTreeMap<&str, usize> = ids.iter().map(|i| (*i, 0)).collect();
    for o in objectives {
        for a in o.after_edges() {
            if indeg.contains_key(a.as_str()) {
                *indeg.get_mut(o.id().as_str()).unwrap() += 1;
            }
        }
    }
    let mut queue: VecDeque<&str> = ids.iter().filter(|i| indeg[**i] == 0).copied().collect();
    let by_id: BTreeMap<&str, &Objective> =
        objectives.iter().map(|o| (o.id().as_str(), o)).collect();
    let mut order = Vec::new();
    while let Some(id) = queue.pop_front() {
        order.push(by_id[id]);
        for o in objectives {
            if o.after_edges().iter().any(|a| a.as_str() == id) {
                let e = indeg.get_mut(o.id().as_str()).unwrap();
                *e -= 1;
                if *e == 0 {
                    queue.push_back(o.id().as_str());
                }
            }
        }
    }
    if order.len() != objectives.len() {
        return objectives.iter().collect();
    }
    order
}

/// Whether `id` is done by its own act in `st`: settled, and neither expired,
/// lapsed (spec-0134 §7) nor failed — what a quorum counts.
fn completed(st: &ReplayState, id: &str) -> bool {
    st.done_obj.contains(id)
        && !st.expired.contains(id)
        && !st.lapsed.contains(id)
        && !st.failed.contains(id)
}

/// Every quorum of the campaign with the objective that waits on it, in
/// document order (spec-0134 §7).
pub fn quorums(c: &delvewright_dsl::Campaign) -> Vec<(&Objective, &delvewright_dsl::Quorum)> {
    c.quests
        .content
        .quests
        .iter()
        .flat_map(|q| &q.objectives)
        .flat_map(|o| o.after_quorums().into_iter().map(move |q| (o, q)))
        .collect()
}

/// The members the default world lapses (spec-0134 §7): of every quorum,
/// every member past its first `at_least` by id order.
pub fn default_lapsed(c: &delvewright_dsl::Campaign) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (_, q) in quorums(c) {
        let chosen = q.default_completers();
        out.extend(q.lapsing(&chosen).map(str::to_string));
    }
    out
}
