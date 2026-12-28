//! **Story worlds** (spec-0108 §4): a dialogue selection **and a
//! participation** — the set of elective acts performed.
//!
//! Today's worlds ([`Flow::world_count`]) are one per dialogue selection, every
//! elective act performed, and they stay exactly as they are for the codes that
//! read them (`DW0201`–`DW0203`, `DW0879`, the critical-path `DW0204`). The
//! story worlds are a second enumeration, read only by the branch proofs and the
//! ending proofs.
//!
//! ## Acts
//!
//! An **elective act** is an optional quest (spec-0051, performed whole) or an
//! ambient root fired by a player — a trigger, a trap's payload, a trap's or
//! timed gate's disarm, a shortcut's unlock, a shop offer, an `on_kill` —
//! performed once or not at all. A root the mainline itself performs is
//! **forced** ([`Acts::forced`]): performed in every world, its flags credited
//! where its gate holds as today, its datum writes left undatable.
//!
//! ## Worlds
//!
//! Per dialogue selection, in today's order: the *all* world (every elective
//! performed — today's world), the *none* world (none performed), then one
//! **witness** per target a candidate participation realizes, by participation
//! size and act id, deduplicated on (selection, participation) and capped at
//! the bound. A **target** is one value class per input of one final scene
//! (§4.2); a candidate is a subset of the elective acts that write some input,
//! searched in canonical order and bounded. Each candidate is RUN — solved,
//! ordered, and replayed with its entry deeds performed — and what the party
//! holds the moment each final scene begins to fire decides which target it
//! realizes. A datum is computed by the replay, never by an abstract sum, so a
//! `set-state` among the writers is judged as the datapack runs it.
//!
//! Then, per declared branch no world kept so far realizes, the **branch
//! search** runs every participation of the elective acts its flags turn on
//! ([`Flow::acts_turning`]) over the all and the none world, unbounded, its
//! cost recorded in [`BranchSearch`]: each expiry and failure witness carries
//! one, and a branch is often several at once.

use super::*;

use crate::compiler::ending::{Class, InputKey, Scenes};

/// The most candidate participations one dialogue selection's witness search
/// runs before it stops and says so.
pub const MAX_CANDIDATES: usize = 256;

/// The most targets one scene enumerates per selection before the rest are
/// counted at the bound.
pub const MAX_TARGETS: usize = 4096;

/// One elective act (spec-0108 §4.1).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Elective {
    /// The act's id (`quest/…`, `trigger/…`, `trap/…`, `trap/…/disarm`,
    /// `timed-gate/…/disarm`, `shortcut/…`, `shop/…/offer-<i>`, `wave/…`,
    /// `actor/…`).
    pub id: String,
    /// What kind of act it is, as a reader names it.
    pub kind: &'static str,
    /// `None` when the harness can perform it; otherwise why not (§6.4).
    pub undrivable: Option<&'static str>,
}

/// How to perform one ambient act at a point of a replay.
#[derive(serde::Serialize)]
pub(super) struct ActBundle<'a> {
    requires: Vec<String>,
    forbids: Vec<String>,
    state: Vec<StateCompare>,
    effects: Option<(String, &'a [QuestEffect])>,
    sets_flag: Option<String>,
}

/// What one ambient root is as an act: its kind, why the harness cannot
/// perform it (if it cannot), its gate's three axes, and whether it is forced.
type ActShape = (
    &'static str,
    Option<&'static str>,
    Vec<String>,
    Vec<String>,
    Vec<StateCompare>,
    bool,
);

/// The acts of a campaign: the elective ones, the forced ones, and how to
/// perform each ambient one.
#[derive(serde::Serialize)]
pub(super) struct Acts<'a> {
    electives: Vec<Elective>,
    elective_ids: BTreeSet<String>,
    forced: BTreeSet<String>,
    bundles: BTreeMap<String, ActBundle<'a>>,
    /// The data a story world dates: every datum this set excludes stays
    /// undatable in a story world.
    story_undatable: BTreeSet<String>,
    /// Per elective ambient act, the objectives a `fail-objective` in its
    /// bundle names — the tasks performing it loses.
    fails: BTreeMap<String, BTreeSet<String>>,
    /// The `wipe` triggers (spec-0153 §2), by id: each the party's own fall,
    /// elective always, performed by no world but one that names it.
    wipes: BTreeSet<String>,
}

/// Where a story world came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum WorldOrigin {
    /// Every elective act performed — today's world of its selection.
    All,
    /// No elective act performed.
    None,
    /// The first candidate that realized some target.
    Witness,
    /// The all world with one limited objective expired (spec-0133 §5) —
    /// enumerated for every limit, whether or not an ending reads it.
    Expiry,
    /// The all world with one quorum settled by a subset of its members other
    /// than the default's (spec-0134 §7) — enumerated for every such subset.
    Quorum,
    /// The all world with one elective act performed that fails an objective
    /// (`fail-objective`) — enumerated for every such act, whether or not an
    /// ending reads it.
    Failure,
    /// The all world with one `wipe` trigger performed (spec-0153 §2) —
    /// enumerated for every such trigger, whether or not an ending reads it.
    Wipe,
    /// The first participation the branch search found that realizes a
    /// declared branch no other world realizes (spec-0025).
    Branch,
}

impl WorldOrigin {
    /// The token every artifact spells.
    pub fn token(self) -> &'static str {
        match self {
            WorldOrigin::All => "all",
            WorldOrigin::None => "none",
            WorldOrigin::Witness => "witness",
            WorldOrigin::Expiry => "expiry",
            WorldOrigin::Quorum => "quorum",
            WorldOrigin::Failure => "failure",
            WorldOrigin::Wipe => "wipe",
            WorldOrigin::Branch => "branch",
        }
    }
}

/// One story world.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct StoryWorld {
    /// Index of today's world (the dialogue selection) it extends.
    pub selection: usize,
    /// The elective acts it performs, by id.
    pub performs: BTreeSet<String>,
    /// Where it came from.
    pub origin: WorldOrigin,
}

/// One story world, run.
#[derive(Clone, Debug, serde::Serialize)]
pub struct StoryRun {
    /// Its playthrough, carrying the participation and the entry deeds.
    pub playthrough: Playthrough,
    /// Every effect pointer the run fired, deeds included.
    pub fired: BTreeSet<String>,
    /// `fired` in the order the run fired it, with the index of the step in
    /// front of which (a deed) or at which it fired — what the journal's
    /// records read (spec-0137).
    pub fired_in_order: Vec<(usize, String)>,
    /// The members of `fired` whose gate held only on an undatable term.
    pub undecided: BTreeSet<String>,
    /// What the party held as each final scene began to fire.
    pub scene_at: BTreeMap<String, SceneState>,
    /// `None` when every step was legal where the run took it; otherwise the
    /// first that was not, with why.
    pub incoherent: Option<String>,
    /// The flags the world's fixpoint produces.
    pub flags: BTreeSet<String>,
    /// The quests that complete in it.
    pub completed: BTreeSet<String>,
    /// The objectives a `fail-objective` its walk fired has failed.
    pub failed: BTreeSet<String>,
    /// Elective ambient acts the world performs whose gate never held before
    /// the path ended — named, never silently dropped.
    pub unperformed: Vec<String>,
    /// What the path owes and no act this world can perform pays
    /// ([`Flow::story_debts`]): each a sentence naming the step, or the
    /// selection, and the flag. Non-empty is `DW0204` on the world's path.
    pub unpaid: Vec<String>,
}

/// The most acts one owed flag is paid through, the payer's own gate's flags
/// paid in turn: a trigger whose gate a dialogue choice opens is two.
pub const MAX_DEBT_DEPTH: usize = 4;

/// One act that pays a flag a story world's path owes.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Payer {
    /// An environment trigger, performed as a `trigger` step.
    Trigger(String),
    /// A dialogue option that completes no objective, taken as a `talk-to`.
    Choice(PathChoice),
    /// An elective ambient act with a bundle, performed as an entry deed.
    Act(String),
}

/// What a story world's path owes, and the acts that pay it
/// ([`Flow::story_debts`]).
#[derive(Debug, Default)]
struct Debts {
    choices: Vec<(usize, PathChoice)>,
    triggers: Vec<ActDebt>,
    deeds: Vec<(usize, String)>,
    unpaid: Vec<String>,
}

/// The state a debt walk holds: the replay state and the acts it has paid.
#[derive(Clone)]
struct Owing {
    st: ReplayState,
    paid: BTreeSet<String>,
}

/// Which way one elective act leans on a set of flags ([`Flow::acts_turning`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Lean {
    /// The flags performing it sets.
    writes: BTreeSet<String>,
    /// The flags performing it keeps from being set.
    prevents: BTreeSet<String>,
}

/// What the branch search did (spec-0025): per declared branch the worlds
/// kept so far did not realize, the participations it ran. Every count is
/// computed from the campaign; nothing caps the search.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct BranchSearch {
    /// Per branch the search ran for, by id: the acts its flags turn on, the
    /// participations it ran (each a story run, the cached ones included),
    /// and whether one realized it.
    pub branches: BTreeMap<String, SearchedBranch>,
}

/// One branch the search ran for.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct SearchedBranch {
    /// The elective acts its pinned flags turn on, by id.
    pub acts: Vec<String>,
    /// The dialogue selections searched.
    pub selections: usize,
    /// The participations run.
    pub runs: usize,
    /// Whether a run realized the branch.
    pub found: bool,
}

impl BranchSearch {
    /// The binding line, printed on every run, zeroes included.
    pub fn line(&self) -> String {
        let n = self.branches.len();
        let found = self.branches.values().filter(|b| b.found).count();
        let runs: usize = self.branches.values().map(|b| b.runs).sum();
        let widest = self
            .branches
            .values()
            .map(|b| b.acts.len())
            .max()
            .unwrap_or(0);
        format!(
            "branch search binding: {n} declared branch(es) no chosen world realized, each searched \
             over every participation of the elective acts its flags turn on (at most {widest} \
             act(s), so at most {cost} participation(s) per selection) on the all and the none \
             world; {runs} participation(s) run; {found} realized, {left} realized by none \
             (DW0482)",
            cost = 2usize.saturating_mul(1usize.checked_shl(widest as u32).unwrap_or(usize::MAX)),
            left = n - found,
        )
    }
}

/// One dialogue selection's runs and chosen worlds, held until the branch
/// search has run over every selection.
struct Pending {
    sel: usize,
    local: Vec<(BTreeSet<String>, WorldOrigin, StoryRun)>,
    chosen: BTreeSet<usize>,
    i_all: usize,
    i_none: usize,
    expiry_runs: Vec<usize>,
    scene_targets: Vec<Target>,
}

/// One target of one scene under one selection (§4.2).
#[derive(Clone, Debug, serde::Serialize)]
pub struct Target {
    /// The scene's list pointer.
    pub scene: String,
    /// The dialogue selection.
    pub selection: usize,
    /// One class per input, in the scene's input order.
    pub classes: Vec<(InputKey, Class)>,
    /// The world that realizes it, by index into [`StoryModel::worlds`].
    pub witness: Option<usize>,
    /// Why no world realizes it, when none does.
    pub reason: Option<String>,
}

/// The story worlds of a campaign, with their runs and every target judged.
#[derive(serde::Serialize)]
pub struct StoryModel {
    /// The static reading of the endings these worlds were built for.
    pub scenes: Scenes,
    /// Every elective act, by id.
    pub electives: Vec<Elective>,
    /// Every forced act, by id.
    pub forced: BTreeSet<String>,
    /// The worlds, in canonical order — `world/<k>` is index `k`.
    pub worlds: Vec<StoryWorld>,
    /// Each world's run, aligned with `worlds`.
    pub runs: Vec<StoryRun>,
    /// Every target, per scene, per selection.
    pub targets: Vec<Target>,
    /// The bound the world list is capped at.
    pub bound: usize,
    /// Targets or candidates the search did not examine because a bound was
    /// reached — refused as unproven where an ending needed them.
    pub at_bound: usize,
    /// The data a story world leaves undatable.
    pub undatable: BTreeSet<String>,
    /// The elective acts that write some final scene's input, by id — the acts
    /// whose participation an ending's reading turns on.
    pub relevant: Vec<String>,
    /// What the branch search ran.
    pub branch_search: BranchSearch,
}

impl StoryModel {
    /// The worlds whose run fires the effect at `path` — proven, and only on
    /// an undatable term — each by index; only coherent runs count.
    pub fn reaching(&self, path: &str) -> (Vec<usize>, Vec<usize>) {
        let mut proven = Vec::new();
        let mut undecided = Vec::new();
        for (k, r) in self.runs.iter().enumerate() {
            if r.incoherent.is_some() || !r.fired.contains(path) {
                continue;
            }
            if r.undecided.contains(path) {
                undecided.push(k);
            } else {
                proven.push(k);
            }
        }
        (proven, undecided)
    }

    /// Whether act `id` is elective.
    pub fn is_elective(&self, id: &str) -> bool {
        self.electives.iter().any(|e| e.id == id)
    }

    /// The final scene the `campaign-complete` at `path` stands in.
    fn scene_of(&self, path: &str) -> Option<&crate::compiler::ending::Scene> {
        let e = self.scenes.endings.iter().find(|e| e.path == path)?;
        self.scenes.scenes.get(e.scene)
    }

    /// The unrealizable targets of the scene `ending_path` stands in, grouped by
    /// reason, each with its count.
    pub fn reasons_for(&self, ending_path: &str) -> Vec<String> {
        let Some(scene) = self.scene_of(ending_path) else {
            return Vec::new();
        };
        let mut grouped: BTreeMap<String, usize> = BTreeMap::new();
        for t in &self.targets {
            if t.scene != scene.path {
                continue;
            }
            if let Some(r) = &t.reason {
                *grouped.entry(r.clone()).or_insert(0) += 1;
            }
        }
        grouped
            .into_iter()
            .map(|(r, n)| format!("{r} ({n} target(s))"))
            .collect()
    }

    /// The data the scene of `ending_path` reads that no story world dates.
    pub fn undatable_words(&self, ending_path: &str) -> String {
        let Some(scene) = self.scene_of(ending_path) else {
            return "none".to_string();
        };
        let ids: Vec<&str> = scene
            .inputs
            .iter()
            .filter_map(|k| match k {
                InputKey::Datum(d) if self.undatable.contains(d) => Some(d.as_str()),
                _ => None,
            })
            .collect();
        if ids.is_empty() {
            "none".to_string()
        } else {
            ids.join(", ")
        }
    }

    /// Unrealizable targets, counted.
    pub fn unrealizable(&self) -> usize {
        self.targets.iter().filter(|t| t.witness.is_none()).count()
    }
}

impl<'a> Flow<'a> {
    /// The acts, built once.
    pub(super) fn acts(&self) -> &Acts<'a> {
        self.acts.get_or_init(|| self.build_acts())
    }

    /// The story worlds (spec-0108 §4), built once at [`MAX_WORLDS`].
    pub fn story(&self) -> &StoryModel {
        self.story.get_or_init(|| self.build_story(MAX_WORLDS))
    }

    /// The story world the exported critical path walks: the first world that
    /// performs no elective act and whose coherent run takes exactly the
    /// mainline's steps ([`Self::playthrough`]), when there is one (§4.4: the
    /// mainline is the *none* world). Its run dates what the mainline cannot —
    /// an elective act's datum — so what the path can show is read off it.
    pub fn mainline_story_world(&self) -> Option<usize> {
        let main = self.playthrough();
        let story = self.story();
        (0..story.worlds.len()).find(|&k| {
            let run = &story.runs[k];
            story.worlds[k].performs.is_empty()
                && run.incoherent.is_none()
                && run.playthrough.steps == main.steps
        })
    }

    /// [`Self::story`] capped at `bound` worlds instead of [`MAX_WORLDS`] — the
    /// override a test drives the cap with; every refusal it causes names the
    /// bound it was given. Not cached.
    pub fn story_within(&self, bound: usize) -> StoryModel {
        self.build_story(bound)
    }

    /// The elective acts of this campaign.
    pub fn electives(&self) -> &[Elective] {
        &self.acts().electives
    }

    /// Whether a story world performing `performs` credits producer `g`.
    pub(super) fn story_credit(&self, g: &GatedFlag, performs: &BTreeSet<String>) -> bool {
        match &g.act {
            None => default_credit(g),
            Some(a) if self.acts().elective_ids.contains(a) => performs.contains(a),
            // A forced act fires in every world, wherever its gate holds.
            Some(_) => true,
        }
    }

    /// **Whether a story world credits producer `g` now, its entry deeds
    /// placed** (spec-0108 §4.1): [`Self::story_credit`], except that an act
    /// the world places as a deed (`held`) writes nothing until it is
    /// performed (`done`) — never from the start, and never at all when its
    /// gate is shut where it stands. The one answer to "has this deed
    /// written yet", read by the story run that places the deeds, by the
    /// replay of its path and by every order the branch search walks
    /// ([`Walk`]), from the world's first state ([`Self::story_initial`]) on.
    pub(super) fn deed_credit(
        &self,
        g: &GatedFlag,
        performs: &BTreeSet<String>,
        held: &BTreeSet<String>,
        done: &BTreeSet<String>,
    ) -> bool {
        self.story_credit(g, performs)
            && !g
                .act
                .as_ref()
                .is_some_and(|a| held.contains(a) && !done.contains(a))
    }

    /// Perform ambient act `id` against `st`: its bundle fired through the one
    /// gate test the replay applies everywhere, or its disarm flag set.
    pub(super) fn perform_act(&self, st: &mut ReplayState, id: &str, pos: usize) {
        let mut complete_at: Option<(usize, String)> = None;
        self.perform_act_ending(st, id, pos, &mut complete_at);
    }

    pub(super) fn perform_act_ending(
        &self,
        st: &mut ReplayState,
        id: &str,
        pos: usize,
        complete_at: &mut Option<(usize, String)>,
    ) {
        let Some(b) = self.acts().bundles.get(id) else {
            return;
        };
        if let Some(f) = &b.sets_flag {
            st.flags.insert(f.clone());
        }
        if let Some((base, effs)) = &b.effects {
            self.fire(
                effs,
                base,
                st,
                complete_at,
                pos,
                "",
                &Beat::Trigger(id.to_string()),
            );
        }
    }

    /// The effects ambient act `id`'s bundle declares, gated or not: what an
    /// entry deed can put in the chronicle. Empty for an act with no bundle.
    pub fn act_effects(&self, id: &str) -> &'a [QuestEffect] {
        self.acts()
            .bundles
            .get(id)
            .and_then(|b| b.effects.as_ref())
            .map_or(&[], |(_, e)| e)
    }

    /// What ambient act `id`'s own gate reads that a step can shut — its
    /// `forbids` flags — and the data its gate compares, with the flag the act
    /// itself sets (a disarm), if it sets one.
    pub fn act_gate_reads(&self, id: &str) -> (Vec<String>, Vec<String>, Option<String>) {
        self.acts()
            .bundles
            .get(id)
            .map_or_else(Default::default, |b| {
                (
                    b.forbids.clone(),
                    b.state
                        .iter()
                        .map(|t| t.state.as_str().to_string())
                        .collect(),
                    b.sets_flag.clone(),
                )
            })
    }

    /// Ambient act `id`'s whole gate, as [`Self::act_enabled`] reads it: the
    /// flags it requires, the flags it forbids and the data it compares.
    pub fn act_gate(&self, id: &str) -> (Vec<String>, Vec<String>, Vec<String>) {
        self.acts()
            .bundles
            .get(id)
            .map_or_else(Default::default, |b| {
                (
                    b.requires.clone(),
                    b.forbids.clone(),
                    b.state
                        .iter()
                        .map(|t| t.state.as_str().to_string())
                        .collect(),
                )
            })
    }

    /// **Whether a story world performs entry deed `act` at `st`** (spec-0108
    /// §4.1): its own gate holds there, or a debt of the path performs it
    /// (`owed`), which the debt walk proved performable there — the story
    /// stance credits the act's own flags from the start, which would read as
    /// its own gate shut. The one rule the story run places a deed by and every
    /// walk of the world ([`Walk`]) performs it by, in any order.
    pub(super) fn deed_performable(&self, act: &str, st: &ReplayState, owed: bool) -> bool {
        owed || self.act_enabled(act, st)
    }

    /// Whether ambient act `id`'s own gate holds at `st`. A term on a counted
    /// datum is answered by the census the act's own step performs
    /// (`StateCompare::census_bodies`, spec-0134 §1) — the state-gate walk's
    /// reading — since the step puts the bodies in the box before it acts;
    /// but only once a body it counts can stand in the world: a census no
    /// wave has fed yet reads its zero ([`census_feeds`]), and no step puts a
    /// body there that does not exist.
    ///
    /// [`census_feeds`]: super::census_feeds
    fn act_enabled(&self, id: &str, st: &ReplayState) -> bool {
        let Some(b) = self.acts().bundles.get(id) else {
            return false;
        };
        let counted = |t: &StateCompare| {
            self.c
                .quests
                .content
                .state_decl(t.state.as_str())
                .is_some_and(|d| d.counts.is_some())
        };
        b.requires.iter().all(|f| st.flags.contains(f))
            && !b.forbids.iter().any(|f| st.flags.contains(f))
            && b.state.iter().all(|t| {
                if counted(t) {
                    let unfed = self.census_feed.contains_key(t.state.as_str())
                        && matches!(st.state.get(t.state.as_str()), Some(Datum::Known(_)));
                    if !unfed {
                        return t.holds(t.census_bodies());
                    }
                }
                match st
                    .state
                    .get(t.state.as_str())
                    .copied()
                    .unwrap_or(Datum::Undatable)
                {
                    Datum::Known(v) => i32::try_from(v).is_ok_and(|v| t.holds(v)),
                    Datum::Undatable => true,
                }
            })
    }

    /// A story world's starting state: its barred quests never active, the
    /// data it dates known, its credited producers saturated — no producer of
    /// a deed it places (`held`) among them ([`Self::deed_credit`]).
    fn story_initial(
        &self,
        performs: &BTreeSet<String>,
        barred: &BTreeSet<String>,
        held: &BTreeSet<String>,
    ) -> ReplayState {
        let mut st = ReplayState {
            barred: barred.clone(),
            expired: self.expired_in(performs),
            ..ReplayState::default()
        };
        for q in &self.c.quests.content.quests {
            if matches!(q.trigger, Trigger::CampaignStart) && !barred.contains(q.id.as_str()) {
                st.active.insert(q.id.as_str().to_string());
            }
        }
        let undatable = &self.acts().story_undatable;
        for (id, v) in &self.initial {
            st.state
                .insert(id.clone(), self.datum_at_start(id, *v, undatable));
        }
        let none = BTreeSet::new();
        self.saturate_ambient_with(&mut st.flags, &|g| {
            self.deed_credit(g, performs, held, &none)
        });
        st
    }

    /// **A lapse waits out every clock running beside it** (spec-0133 §8):
    /// the party passes an `expire` step only once the objective's window
    /// has run out, and the clock of every other limited objective started
    /// by then runs on through the wait. A limited objective this world
    /// completes after the lapse, whose clock is already running when the
    /// lapse is reached, may run out during it — the town's crates, six
    /// windows of one length started by one talk: crate 1 let lapse first
    /// leaves crates 2 to 6 closed to the barrels the path opens next. So
    /// each lapse is moved past the last such objective, and again for any
    /// clock the steps it passed start, as long as the move leaves the
    /// replay's verdict — the first step it blocks, the step that ends the
    /// delve, what each final scene reads — what it was. A move that would
    /// change it is not made, and the order stands as it was.
    fn place_lapses(
        &self,
        steps: &mut Vec<PathStep>,
        performs: &BTreeSet<String>,
        barred: &BTreeSet<String>,
        expired: &BTreeSet<String>,
    ) {
        if expired.is_empty() {
            return;
        }
        let verdict = self.order_verdict(steps, performs, barred);
        // Last lapse first, so a lapse never lands behind one it was in
        // front of.
        let lapses: Vec<String> = steps
            .iter()
            .rev()
            .filter(|s| expired.contains(&s.objective))
            .map(|s| s.objective.clone())
            .collect();
        for x in lapses {
            while let Some(px) = steps.iter().position(|s| s.objective == x) {
                let at: BTreeMap<&str, usize> = steps
                    .iter()
                    .enumerate()
                    .map(|(i, s)| (s.objective.as_str(), i))
                    .collect();
                let running = |j: usize| -> bool {
                    let y = &steps[j].objective;
                    if expired.contains(y) {
                        return false;
                    }
                    let Some(q) = self.quest(&steps[j].quest) else {
                        return false;
                    };
                    let Some(o) = q.objectives.iter().find(|o| o.id().as_str() == y) else {
                        return false;
                    };
                    let Some(l) = o.limit() else { return false };
                    crate::compiler::nav::clock_start_step(self.c, &at, q, o, &l.from) < px
                };
                let Some(last) = (px + 1..steps.len()).rev().find(|&j| running(j)) else {
                    break;
                };
                let mut moved = steps.clone();
                let step = moved.remove(px);
                moved.insert(last, step);
                if self.order_verdict(&moved, performs, barred) != verdict {
                    break;
                }
                *steps = moved;
            }
        }
    }

    /// What the story stance's replay of `steps` says (spec-0133 §8's
    /// [`Self::place_lapses`]): the first step it blocks, the objective whose
    /// step ends the delve, and what each final scene read when it fired.
    fn order_verdict(
        &self,
        steps: &[PathStep],
        performs: &BTreeSet<String>,
        barred: &BTreeSet<String>,
    ) -> (Option<String>, Option<String>, BTreeMap<String, SceneState>) {
        let credit = |g: &GatedFlag| self.story_credit(g, performs);
        let mut st = self.story_initial(performs, barred, &BTreeSet::new());
        let mut complete_at: Option<(usize, String)> = None;
        let mut blocked = None;
        for (i, step) in steps.iter().enumerate() {
            self.saturate_ambient_with(&mut st.flags, &credit);
            if blocked.is_none() && self.step_blocked(&st, step).is_some() {
                blocked = Some(step.objective.clone());
            }
            self.advance_with(&mut st, step, i + 1, &mut complete_at, &credit);
        }
        (blocked, complete_at.map(|(_, o)| o), st.scene_at)
    }

    /// The limited objectives a participation expires (spec-0133 §5).
    fn expired_in(&self, performs: &BTreeSet<String>) -> BTreeSet<String> {
        performs
            .iter()
            .filter_map(|a| delvewright_dsl::producers::expiry_objective(a))
            .map(str::to_string)
            .collect()
    }

    /// The objectives a participation fails: every objective a `fail-objective`
    /// in a performed elective act's bundle names.
    fn failed_in(&self, performs: &BTreeSet<String>) -> BTreeSet<String> {
        let acts = self.acts();
        performs
            .iter()
            .filter_map(|a| acts.fails.get(a))
            .flatten()
            .cloned()
            .collect()
    }

    /// The elective acts that fail an objective, by id.
    pub(crate) fn failing_acts(&self) -> Vec<String> {
        self.acts().fails.keys().cloned().collect()
    }

    /// The `wipe` triggers, by id (spec-0153 §2).
    pub(crate) fn wipe_acts(&self) -> &BTreeSet<String> {
        &self.acts().wipes
    }

    /// The optional quests a participation does not perform.
    fn barred(&self, performs: &BTreeSet<String>) -> BTreeSet<String> {
        self.c
            .quest_plan
            .content
            .optional()
            .into_iter()
            .filter(|q| !performs.contains(*q))
            .map(str::to_string)
            .collect()
    }

    /// Whether the debt walk credits producer `g` (the guaranteed stance of a
    /// story world): a trigger's once the path has performed it, a forced
    /// ambient act's wherever its gate holds, and an elective act's never — a
    /// performed elective act writes what its bundle fires when it is
    /// performed ([`Self::perform_act`], every `when` read against the walk's
    /// data), once.
    fn debt_credit(&self, g: &GatedFlag, paid: &BTreeSet<String>) -> bool {
        if let Some(t) = &g.trigger {
            return paid.contains(t) || self.is_consequence(t);
        }
        match &g.act {
            Some(a) if self.acts().elective_ids.contains(a) => false,
            Some(_) => true,
            None => default_credit(g),
        }
    }

    fn debt_saturate(&self, o: &mut Owing) {
        let paid = &o.paid;
        self.saturate_ambient_with(&mut o.st.flags, &|g| self.debt_credit(g, paid));
    }

    /// The acts that can pay `flag` in world `sel` performing `performs`, in
    /// the order they are tried: triggers, then dialogue options, then the
    /// other elective acts — each kind in declaration order.
    fn payers(
        &self,
        flag: &str,
        sel: &World,
        performs: &BTreeSet<String>,
        paid: &BTreeSet<String>,
    ) -> Vec<Payer> {
        let acts = self.acts();
        let open =
            |a: &str| !paid.contains(a) && (!acts.elective_ids.contains(a) || performs.contains(a));
        let mut out: Vec<Payer> = Vec::new();
        for g in self.ambient.iter().filter(|g| g.flag == flag) {
            if let Some(t) = &g.trigger
                && open(t)
                && !self.is_consequence(t)
                && !out.contains(&Payer::Trigger(t.clone()))
            {
                out.push(Payer::Trigger(t.clone()));
            }
        }
        for t in &self.trees {
            for o in &t.options {
                if o.sets.iter().any(|f| f == flag)
                    && o.completes.is_empty()
                    && self.selectable(&t.npc, o.n, sel)
                {
                    out.push(Payer::Choice(PathChoice {
                        npc: t.npc.clone(),
                        n: o.n,
                        sets: o.sets.clone(),
                    }));
                }
            }
        }
        for g in self
            .ambient
            .iter()
            .filter(|g| g.flag == flag && g.trigger.is_none())
        {
            if let Some(a) = &g.act
                && acts.elective_ids.contains(a)
                && acts.bundles.contains_key(a)
                && open(a)
                && !out.contains(&Payer::Act(a.clone()))
            {
                out.push(Payer::Act(a.clone()));
            }
        }
        out
    }

    /// The flags `p`'s own gate reads that `o` does not hold — what paying
    /// through `p` owes first.
    fn payer_missing(&self, p: &Payer, flag: &str, o: &Owing) -> Vec<String> {
        let mut need: BTreeSet<String> = BTreeSet::new();
        match p {
            Payer::Trigger(id) | Payer::Act(id) => {
                if let Some(b) = self.acts().bundles.get(id) {
                    need.extend(b.requires.iter().cloned());
                }
                for g in self.ambient.iter().filter(|g| {
                    g.flag == flag
                        && (g.trigger.as_deref() == Some(id.as_str())
                            || g.act.as_deref() == Some(id.as_str()))
                }) {
                    need.extend(g.requires.iter().cloned());
                }
            }
            Payer::Choice(c) => {
                if let Some(opt) = self
                    .trees
                    .iter()
                    .find(|t| t.npc == c.npc)
                    .and_then(|t| t.options.iter().find(|x| x.n == c.n))
                {
                    need.extend(opt.requires.iter().cloned());
                }
            }
        }
        need.into_iter()
            .filter(|f| !o.st.flags.contains(f))
            .collect()
    }

    /// Whether `p` can be performed at `o`: its gate's three axes for an act,
    /// the option takeable from a root a body offers for a choice.
    fn payer_enabled(&self, p: &Payer, sel: &World, o: &Owing) -> bool {
        match p {
            Payer::Trigger(id) | Payer::Act(id) => self.act_enabled(id, &o.st),
            Payer::Choice(c) => {
                self.selectable(&c.npc, c.n, sel) && self.option_takeable_now(&c.npc, c.n, &o.st)
            }
        }
    }

    fn apply_payer(&self, p: &Payer, o: &mut Owing, pos: usize) {
        match p {
            Payer::Trigger(id) => {
                o.paid.insert(id.clone());
            }
            Payer::Act(id) => {
                self.perform_act(&mut o.st, id, pos);
                o.paid.insert(id.clone());
            }
            Payer::Choice(c) => o.st.flags.extend(c.sets.iter().cloned()),
        }
        self.debt_saturate(o);
        // A repeatable trigger's press is judged where it is made
        // ([`Self::pressed_again`]).
        if let Payer::Trigger(id) = p
            && self.pressed_again(id)
        {
            o.paid.remove(id);
        }
    }

    /// Pay `flag` at `o`, in front of path step `at`: the first payer whose
    /// gate holds, else the first whose gate's missing flags can themselves be
    /// paid (to [`MAX_DEBT_DEPTH`]). The payments, innermost first, each with
    /// the flag it pays.
    fn pay(
        &self,
        o: &Owing,
        flag: &str,
        sel: &World,
        performs: &BTreeSet<String>,
        at: usize,
        depth: usize,
    ) -> Option<(Owing, Vec<(Payer, String)>)> {
        if depth >= MAX_DEBT_DEPTH {
            return None;
        }
        let payers = self.payers(flag, sel, performs, &o.paid);
        for direct in [true, false] {
            for p in &payers {
                let missing = self.payer_missing(p, flag, o);
                if direct != missing.is_empty() {
                    continue;
                }
                let mut next = o.clone();
                let mut pays: Vec<(Payer, String)> = Vec::new();
                let mut ok = true;
                for m in &missing {
                    if next.st.flags.contains(m) {
                        continue;
                    }
                    match self.pay(&next, m, sel, performs, at, depth + 1) {
                        Some((n, more)) => {
                            next = n;
                            pays.extend(more);
                        }
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
                if !ok || !self.payer_enabled(p, sel, &next) {
                    continue;
                }
                self.apply_payer(p, &mut next, at + 1);
                if !next.st.flags.contains(flag) {
                    continue;
                }
                pays.push((p.clone(), flag.to_string()));
                return Some((next, pays));
            }
        }
        None
    }

    /// **What story world `w`'s path owes, and the acts that pay it** — the
    /// story world's half of the path-performs-what-it-reads rule
    /// ([`Self::act_debts`] is today's worlds').
    ///
    /// The path is walked under the guaranteed stance: an on-path bundle and
    /// the option a `talk-to` step takes are credited at their step, a forced
    /// ambient act wherever its gate holds, and a trigger, an elective act or a
    /// dialogue option that completes no objective only once the path performs
    /// it. Two things are owed:
    ///
    /// * **the world's selection** — each chosen option that sets a flag the
    ///   world's solve holds and that no `talk-to` step takes is taken, as a
    ///   choice, in front of the first step at which it is offered;
    /// * **every flag a step reads** ([`Self::step_reads`]) that the walk does
    ///   not hold there, paid in front of that step by [`Self::pay`].
    ///
    /// `deeds` are the entry deeds already placed; they are performed where
    /// they stand. A debt nothing pays is named in `unpaid`.
    fn story_debts(
        &self,
        pt: &Playthrough,
        w: &StoryWorld,
        barred: &BTreeSet<String>,
        solved: &BTreeSet<String>,
        deeds: &[(usize, String)],
    ) -> Debts {
        let performs = &w.performs;
        let sel = &self.worlds[w.selection];
        let mut o = Owing {
            st: self.story_initial(performs, barred, &BTreeSet::new()),
            paid: BTreeSet::new(),
        };
        o.st.flags.clear();
        self.debt_saturate(&mut o);
        // The selection's choices no step takes.
        let mut owed: Vec<PathChoice> = Vec::new();
        for (g, a) in sel.iter().enumerate() {
            let Some(a) = *a else { continue };
            let alt = &self.groups[g].alts[a];
            if alt.flags.is_empty() || !alt.flags.iter().all(|f| solved.contains(f)) {
                continue;
            }
            let Some(npc) = self
                .opt_group
                .iter()
                .find(|((_, n), gi)| **gi == g && *n == alt.n)
                .map(|((npc, _), _)| npc.clone())
            else {
                continue;
            };
            let Some(opt) = self
                .trees
                .iter()
                .find(|t| t.npc == npc)
                .and_then(|t| t.options.iter().find(|x| x.n == alt.n))
            else {
                continue;
            };
            if !opt.completes.is_empty() {
                continue;
            }
            owed.push(PathChoice {
                npc,
                n: alt.n,
                sets: opt.sets.clone(),
            });
        }
        let mut out = Debts::default();
        let mut complete_at: Option<(usize, String)> = None;
        for (i, step) in pt.steps.iter().enumerate() {
            // A placed deed fires where it stands only where its gate lets
            // it ([`Self::deed_performable`]), as in every walk of the path.
            for (_, act) in deeds.iter().filter(|(j, _)| *j == i) {
                if self.deed_performable(act, &o.st, false) {
                    self.perform_act(&mut o.st, act, i + 1);
                    o.paid.insert(act.clone());
                }
            }
            self.debt_saturate(&mut o);
            // A repeatable trigger's press is judged where it is made
            // ([`Self::pressed_again`]).
            for (_, act) in deeds.iter().filter(|(j, _)| *j == i) {
                if self.pressed_again(act) {
                    o.paid.remove(act);
                }
            }
            let mut still: Vec<PathChoice> = Vec::new();
            for c in owed {
                let p = Payer::Choice(c.clone());
                if self.payer_enabled(&p, sel, &o) {
                    self.apply_payer(&p, &mut o, i + 1);
                    out.choices.push((i, c));
                } else {
                    still.push(c);
                }
            }
            owed = still;
            for flag in self.step_reads(step) {
                if o.st.flags.contains(&flag) {
                    continue;
                }
                let Some((next, pays)) = self.pay(&o, &flag, sel, performs, i, 0) else {
                    out.unpaid.push(format!(
                        "step {} (`{}`) reads `{flag}`, and no act this world performs sets it \
                         there — no trigger, no dialogue option and no elective act whose gate \
                         holds or can be opened",
                        i + 1,
                        step.objective
                    ));
                    continue;
                };
                o = next;
                for (p, f) in pays {
                    match p {
                        Payer::Trigger(t) => {
                            // An elective trigger the world performs is one
                            // of its entry deeds as well: its bundle fires
                            // where the path performs it.
                            if self.acts().elective_ids.contains(&t)
                                && !out.deeds.iter().any(|(_, a)| *a == t)
                            {
                                out.deeds.push((i, t.clone()));
                            }
                            out.triggers.push(ActDebt {
                                step: i,
                                act: t,
                                flag: f,
                            });
                        }
                        Payer::Choice(c) => out.choices.push((i, c)),
                        Payer::Act(a) => out.deeds.push((i, a)),
                    }
                }
            }
            let paid = &o.paid;
            self.advance_with(&mut o.st, step, i + 1, &mut complete_at, &|g| {
                self.debt_credit(g, paid)
            });
        }
        for c in owed {
            out.unpaid.push(format!(
                "its selection takes option #{} of `{}` (setting {}), and no point of its path \
                 offers that option",
                c.n,
                c.npc,
                c.sets
                    .iter()
                    .map(|f| format!("`{f}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        out
    }

    /// Solve, order and replay one story world.
    pub fn run_story(&self, w: &StoryWorld) -> StoryRun {
        let performs = &w.performs;
        let barred = self.barred(performs);
        let credit = |g: &GatedFlag| self.story_credit(g, performs);
        let expired = self.expired_in(performs);
        let lapsed = lapsed_in(self.c, performs);
        let failed = self.failed_in(performs);
        let sol = self.solve_with(
            &self.worlds[w.selection],
            &credit,
            &barred,
            &expired,
            &lapsed,
            &failed,
            &super::Held::default(),
        );
        let flags = sol.flags.clone();
        let completed = sol.completed.clone();
        let mut pt = self.playthrough_from(Some(sol), true);
        self.place_lapses(&mut pt.steps, performs, &barred, &expired);
        // The ambient electives this world performs that write what an ending
        // reads — its entry deeds — in act-id order.
        let relevant = self.relevant_acts();
        // An act that fails an objective is a deed wherever it is performed:
        // what it loses is the story's, whether or not an ending reads it.
        let fails = &self.acts().fails;
        // So is a wipe: the party falls there, whether or not an ending reads
        // what its bundle writes.
        let wipes = &self.acts().wipes;
        let pending: Vec<String> = relevant
            .iter()
            .chain(fails.keys())
            .chain(wipes)
            .collect::<BTreeSet<&String>>()
            .into_iter()
            .filter(|a| performs.contains(*a) && self.acts().bundles.contains_key(*a))
            .cloned()
            .collect();
        // Where each deed is performed: in front of the LAST step, before the
        // first final scene fires, at which the act's own gate holds — as late as
        // the reading allows, so a deed beyond a door the mainline opens is
        // performed after the door is open. A wipe needs no way to it: it is
        // performed in front of the FIRST step at which its gate holds
        // (spec-0153 §2). Found by a dry pass over the same path with no deed
        // performed.
        let mut at: BTreeMap<String, usize> = BTreeMap::new();
        {
            // An act to be placed writes nothing before it is performed: its
            // own flags, credited from the start, would read as its own gate
            // shut (a purchase that `forbids` what it buys).
            let held: BTreeSet<String> = pending.iter().cloned().collect();
            let none = BTreeSet::new();
            let dry_credit = |g: &GatedFlag| self.deed_credit(g, performs, &held, &none);
            let mut dry = self.story_initial(performs, &barred, &held);
            let mut dry_complete: Option<(usize, String)> = None;
            for (i, step) in pt.steps.iter().enumerate() {
                for act in &pending {
                    if self.deed_performable(act, &dry, false) {
                        if wipes.contains(act) {
                            at.entry(act.clone()).or_insert(i);
                        } else {
                            at.insert(act.clone(), i);
                        }
                    }
                }
                self.saturate_ambient_with(&mut dry.flags, &dry_credit);
                self.advance_with(&mut dry, step, i + 1, &mut dry_complete, &dry_credit);
                if !dry.scene_at.is_empty() {
                    break;
                }
            }
        }
        // An act that fails an objective is performed in front of the first
        // step of an objective it fails — the last moment the task is still
        // open, so the loss takes it from the party rather than finding it
        // already done.
        for act in pending.iter().filter(|a| !wipes.contains(*a)) {
            let Some(objs) = fails.get(act) else { continue };
            if let Some(i) = pt.steps.iter().position(|s| objs.contains(&s.objective)) {
                at.insert(act.clone(), i);
            }
        }
        // What the path owes beyond those deeds, and the acts that pay it.
        let placed: Vec<(usize, String)> = pending
            .iter()
            .filter_map(|a| at.get(a).map(|i| (*i, a.clone())))
            .collect();
        let debts = self.story_debts(&pt, w, &barred, &flags, &placed);
        // A deed a debt performs earlier is performed there, once.
        for (i, a) in &debts.deeds {
            if at.get(a).is_none_or(|j| j > i) {
                at.insert(a.clone(), *i);
            }
        }
        let owed: BTreeSet<&str> = debts.deeds.iter().map(|(_, a)| a.as_str()).collect();
        let pending: Vec<String> = pending
            .iter()
            .cloned()
            .chain(
                debts
                    .deeds
                    .iter()
                    .map(|(_, a)| a.clone())
                    .filter(|a| !pending.contains(a)),
            )
            .collect();
        let mut unperformed: Vec<String> = pending
            .iter()
            .filter(|a| !at.contains_key(*a))
            .cloned()
            .collect();
        let mut deeds: Vec<(usize, String)> = Vec::new();
        let mut fired: BTreeSet<String> = BTreeSet::new();
        let mut fired_in_order: Vec<(usize, String)> = Vec::new();
        let mut undecided: BTreeSet<String> = BTreeSet::new();
        let mut incoherent: Option<String> = None;
        // The world's path is walked by the one walk every reader of it takes
        // ([`Walk`]: the replay of the exported path, every order the branch
        // search walks): each placed deed performed in front of its step where
        // [`Self::deed_performable`] holds, its producers credited once it is
        // performed and never before ([`Self::deed_credit`]).
        let held: BTreeSet<String> = at.keys().cloned().collect();
        let mut placed: Vec<(usize, String)> = Vec::new();
        for i in 0..pt.steps.len() {
            placed.extend(
                pending
                    .iter()
                    .filter(|a| at.get(*a) == Some(&i))
                    .map(|a| (i, a.clone())),
            );
        }
        let ctx = std::sync::Arc::new(StoryCtx {
            performs: performs.clone(),
            deeds: placed,
            choices: debts.choices,
            triggers: debts.triggers,
            slots: pt
                .steps
                .iter()
                .enumerate()
                .map(|(i, s)| (s.objective.clone(), i))
                .collect(),
            owed: owed.into_iter().map(str::to_string).collect(),
            held,
        });
        let mut w = Walk {
            flow: self,
            st: self.story_initial(performs, &barred, &ctx.held),
            complete_at: None,
            taken: 0,
            performed: None,
            story: Some(ctx.clone()),
            deeds_done: BTreeSet::new(),
        };
        for (i, step) in pt.steps.iter().enumerate() {
            let (done, _) = w.perform_due(step);
            // A deed whose gate is shut where it stands is not performed.
            for act in ctx.deeds_before(&step.objective) {
                if !w.deeds_done.contains(act) {
                    unperformed.push(act.to_string());
                }
            }
            for (act, f) in &done {
                fired.extend(f.iter().cloned());
                fired_in_order.extend(f.iter().map(|p| (i, p.clone())));
                deeds.push((i, act.clone()));
            }
            undecided.extend(w.st.undecided.iter().cloned());
            if incoherent.is_none()
                && let Some(why) = self.step_blocked(&w.st, step)
            {
                incoherent = Some(format!("step {} (`{}`): {why}", i + 1, step.objective));
            }
            w.take_after_due(step, done);
            fired.extend(w.st.fired.iter().cloned());
            fired_in_order.extend(w.st.fired.iter().map(|p| (i, p.clone())));
            undecided.extend(w.st.undecided.iter().cloned());
        }
        let st = w.st;
        let mut ctx = (*ctx).clone();
        ctx.deeds = deeds;
        pt.story = Some(std::sync::Arc::new(ctx));
        StoryRun {
            playthrough: pt,
            fired,
            fired_in_order,
            undecided,
            failed: st.failed.clone(),
            scene_at: st.scene_at,
            incoherent,
            flags,
            completed,
            unperformed,
            unpaid: debts.unpaid,
        }
    }

    /// The elective acts a declared fork turns on (spec-0025): the acts
    /// [`Self::acts_turning`] names for every point's `forks_on` flag.
    fn branch_acts(&self) -> BTreeSet<String> {
        let forks: BTreeSet<String> = self
            .c
            .quest_plan
            .content
            .branch_points
            .iter()
            .flat_map(|bp| bp.forks_on.iter().map(|f| f.as_str().to_string()))
            .collect();
        self.acts_turning(&forks).into_keys().collect()
    }

    /// **The elective acts that turn `flags` on or off**, each with which way
    /// it leans: an ambient act or an optional quest that sets one (`writes`),
    /// the expiry of a limited objective whose expiry sets one (`writes`) or
    /// whose completion sets one (`prevents`), and an act that fails an
    /// objective whose completion sets one (`prevents`). These are the
    /// participations a branch is taken or left by.
    fn acts_turning(&self, flags: &BTreeSet<String>) -> BTreeMap<String, Lean> {
        use delvewright_dsl::producers::{ProducerSite, expiry_act};
        let acts = self.acts();
        let mut out: BTreeMap<String, Lean> = BTreeMap::new();
        let mut put = |act: String, flag: &str, writes: bool| {
            if acts.elective_ids.contains(&act) {
                let l = out.entry(act).or_default();
                if writes {
                    l.writes.insert(flag.to_string());
                } else {
                    l.prevents.insert(flag.to_string());
                }
            }
        };
        for p in delvewright_dsl::producers::flag_producers(self.c) {
            if !flags.contains(p.flag) {
                continue;
            }
            match p.site {
                ProducerSite::ObjectiveComplete { quest, objective } => {
                    put(quest.to_string(), p.flag, true);
                    put(expiry_act(objective), p.flag, false);
                    for (act, failed) in &acts.fails {
                        if failed.contains(objective) {
                            put(act.clone(), p.flag, false);
                        }
                    }
                }
                ProducerSite::ObjectiveExpire { quest, objective } => {
                    put(quest.to_string(), p.flag, true);
                    put(expiry_act(objective), p.flag, true);
                }
                ProducerSite::QuestComplete { quest } => put(quest.to_string(), p.flag, true),
                ProducerSite::Ambient { .. } => {
                    if let Some(a) = &p.act {
                        put(a.clone(), p.flag, true);
                    }
                }
            }
        }
        out
    }

    /// **The elective acts a journal line turns on** (spec-0137 §8): the
    /// participations that decide whether its `record-outcome` fires and its
    /// objective settles — the act its root is, the quest that holds its
    /// root, its objective's quest, the expiry of each objective either names,
    /// and every act that writes a flag or a datum a gate on its way reads (its
    /// objective's gate, its root's, and every `when` from the root down to
    /// it). A line whose way is decided by how many of a set of acts a world
    /// performs ("three crates or fewer") is found by the witness search over
    /// these acts, which takes every subset by size.
    fn line_acts(&self, site: &delvewright_dsl::record::OutcomeSite<'_>) -> BTreeSet<String> {
        use delvewright_dsl::EffectRootOwner as O;
        use delvewright_dsl::producers::expiry_act;
        let c = self.c;
        let acts = self.acts();
        let mut out: BTreeSet<String> = BTreeSet::new();
        let mut flags: BTreeSet<String> = BTreeSet::new();
        let mut data: BTreeSet<String> = BTreeSet::new();
        let mut read = |g: delvewright_dsl::Gate<'_>| {
            flags.extend(
                g.to_act(delvewright_dsl::Conditions::of(self.c))
                    .requires_flags()
                    .iter()
                    .chain(
                        g.to_act(delvewright_dsl::Conditions::of(self.c))
                            .forbids_flags(),
                    )
                    .map(|f| f.as_str().to_string()),
            );
            data.extend(
                g.to_act(delvewright_dsl::Conditions::of(self.c))
                    .requires_state()
                    .iter()
                    .map(|t| t.state.as_str().to_string()),
            );
        };
        let objective = site.objective.as_str();
        out.insert(expiry_act(objective));
        for q in &c.quests.content.quests {
            if let Some(o) = q.objectives.iter().find(|o| o.id().as_str() == objective) {
                out.insert(q.id.as_str().to_string());
                read(o.gate());
            }
        }
        match &site.at {
            delvewright_dsl::record::OutcomeAt::Effect { owner, root, .. } => {
                out.extend(owner_acts(owner, root));
                match owner {
                    O::Trigger(t) => read(t.gate()),
                    O::TrapPayload(t) => read(t.gate()),
                    _ => {}
                }
                delvewright_dsl::for_each_effect_root(c, &mut |r, list| {
                    if r.path == *root {
                        let mut on_way = Vec::new();
                        chain(list, root, &site.path, &mut on_way);
                        for e in on_way {
                            read(e.gate());
                        }
                    }
                });
            }
            delvewright_dsl::record::OutcomeAt::Option {
                tree, node, option, ..
            } => {
                read(c.dialogue.content.dialogues[*tree].nodes[*node].options[*option].gate());
            }
        }
        for p in delvewright_dsl::producers::flag_producers(c) {
            if flags.contains(p.flag) {
                out.extend(producer_acts(&p));
            }
        }
        if !data.is_empty() {
            delvewright_dsl::for_each_effect_root(c, &mut |r, list| {
                let mut writes = false;
                for e in list {
                    e.visit_deep(&mut |x| {
                        writes |= x
                            .writes_state()
                            .is_some_and(|(d, _)| data.contains(d.as_str()));
                    });
                }
                if writes {
                    out.extend(owner_acts(&r.owner, &r.path));
                }
            });
        }
        out.retain(|a| acts.elective_ids.contains(a));
        out
    }

    /// The elective acts whose writers write some final scene's input, by id.
    fn relevant_acts(&self) -> BTreeSet<String> {
        let scenes = Scenes::of(self.c);
        let acts = self.acts();
        scenes
            .writers
            .values()
            .flatten()
            .filter_map(|w| w.act.clone())
            .filter(|a| acts.elective_ids.contains(a))
            .collect()
    }

    fn build_acts(&self) -> Acts<'a> {
        let c = self.c;
        let content = &c.quests.content;
        let optional = c.quest_plan.content.optional();
        let mut electives: Vec<Elective> = Vec::new();
        let mut bundles: BTreeMap<String, ActBundle<'a>> = BTreeMap::new();
        let mut forced: BTreeSet<String> = BTreeSet::new();
        let names = |fs: &[delvewright_dsl::FlagId]| -> Vec<String> {
            fs.iter().map(|f| f.as_str().to_string()).collect()
        };
        for q in &optional {
            electives.push(Elective {
                id: (*q).to_string(),
                kind: "quest",
                undrivable: None,
            });
        }
        // What the mainline performs: the debts its own path reads, every
        // trigger whose bundle opens a way, every repeatable press a mandatory
        // numeric gate reads, every fight a mandatory `kill` slays.
        let debts: BTreeSet<String> = self
            .act_debts(&self.playthrough())
            .into_iter()
            .map(|d| d.act)
            .collect();
        let mandatory: BTreeSet<&str> = c
            .quest_plan
            .content
            .quests
            .iter()
            .filter(|q| q.mandatory)
            .map(|q| q.id.as_str())
            .collect();
        let mut gated_data: BTreeSet<String> = BTreeSet::new();
        let mut slain: BTreeSet<&str> = BTreeSet::new();
        for q in &content.quests {
            if !mandatory.contains(q.id.as_str()) {
                continue;
            }
            for o in &q.objectives {
                for t in o
                    .gate()
                    .to_act(delvewright_dsl::Conditions::of(self.c))
                    .requires_state()
                {
                    gated_data.insert(t.state.as_str().to_string());
                }
                if let Objective::Kill { wave, .. } = o {
                    slain.insert(wave.as_str());
                }
            }
        }
        delvewright_dsl::for_each_effect_root(c, &mut |site, list| {
            let Some(id) = crate::compiler::ending::act_of_owner(&site.owner, &site.path) else {
                return;
            };
            let (kind, undrivable, requires, forbids, state, is_forced): ActShape =
                match &site.owner {
                    delvewright_dsl::EffectRootOwner::Trigger(t) => {
                        let opens = list.iter().any(|e| {
                            let mut any = false;
                            e.visit_deep(&mut |x| {
                                any |= matches!(x.gate_region_write(), Some((_, false)))
                                    || x.way_write().is_some();
                            });
                            any
                        });
                        let presses = list.iter().any(|e| {
                            e.writes_state()
                                .is_some_and(|(d, _)| gated_data.contains(d.as_str()))
                        });
                        // A repeatable trigger that carries a body is a link the
                        // route proof may take (spec-0083, `link::collect`): the
                        // mainline presses it to cross, so it is never skipped.
                        let link = !t.once
                            && list.iter().any(|e| {
                                let mut any = false;
                                e.visit_deep(&mut |x| any |= x.teleport().is_some());
                                any
                            });
                        // The party's fall is never the mainline's to
                        // perform, whatever its bundle writes.
                        let wipe = t.on == delvewright_dsl::TriggerOn::Wipe;
                        (
                            if wipe { "wipe" } else { "trigger" },
                            None,
                            names(
                                t.gate()
                                    .to_act(delvewright_dsl::Conditions::of(self.c))
                                    .requires_flags(),
                            ),
                            names(
                                t.gate()
                                    .to_act(delvewright_dsl::Conditions::of(self.c))
                                    .forbids_flags(),
                            ),
                            t.gate()
                                .to_act(delvewright_dsl::Conditions::of(self.c))
                                .requires_state()
                                .to_vec(),
                            // spec-0145 §5.3: a consequence fires by itself
                            // in every world.
                            !wipe
                                && (debts.contains(t.id.as_str())
                                    || opens
                                    || presses
                                    || link
                                    || self.is_consequence(t.id.as_str())),
                        )
                    }
                    delvewright_dsl::EffectRootOwner::TrapPayload(t) => (
                        "trap",
                        Some("springing a trap has no harness step kind"),
                        names(
                            t.gate()
                                .to_act(delvewright_dsl::Conditions::of(self.c))
                                .requires_flags(),
                        ),
                        names(
                            t.gate()
                                .to_act(delvewright_dsl::Conditions::of(self.c))
                                .forbids_flags(),
                        ),
                        Vec::new(),
                        false,
                    ),
                    delvewright_dsl::EffectRootOwner::ShortcutUnlock(_) => (
                        "shortcut",
                        Some("unlocking a shortcut has no harness step kind"),
                        Vec::new(),
                        Vec::new(),
                        Vec::new(),
                        false,
                    ),
                    delvewright_dsl::EffectRootOwner::ShopOffer(h) => {
                        let offer = site
                            .path
                            .split('/')
                            .nth(5)
                            .and_then(|n| n.parse::<usize>().ok())
                            .and_then(|n| h.offers.get(n));
                        (
                            "shop-offer",
                            Some("a shop purchase has no harness step kind"),
                            offer
                                .map(|o| {
                                    names(
                                        o.gate()
                                            .to_act(delvewright_dsl::Conditions::of(self.c))
                                            .requires_flags(),
                                    )
                                })
                                .unwrap_or_default(),
                            offer
                                .map(|o| {
                                    names(
                                        o.gate()
                                            .to_act(delvewright_dsl::Conditions::of(self.c))
                                            .forbids_flags(),
                                    )
                                })
                                .unwrap_or_default(),
                            offer
                                .map(|o| {
                                    o.gate()
                                        .to_act(delvewright_dsl::Conditions::of(self.c))
                                        .requires_state()
                                        .to_vec()
                                })
                                .unwrap_or_default(),
                            false,
                        )
                    }
                    delvewright_dsl::EffectRootOwner::OnKill(f) => (
                        "on-kill",
                        Some("a credited kill has no harness step kind"),
                        Vec::new(),
                        Vec::new(),
                        Vec::new(),
                        slain.contains(f.id()),
                    ),
                    _ => return,
                };
            bundles.insert(
                id.clone(),
                ActBundle {
                    requires,
                    forbids,
                    state,
                    effects: Some((site.path.clone(), list)),
                    sets_flag: None,
                },
            );
            if is_forced {
                forced.insert(id);
            } else if !electives.iter().any(|e| e.id == id) {
                electives.push(Elective {
                    id,
                    kind,
                    undrivable,
                });
            }
        });
        for t in &content.traps {
            if let Some(d) = &t.disarm {
                let id = crate::compiler::ending::disarm_act(t.id.as_str());
                bundles.insert(
                    id.clone(),
                    ActBundle {
                        requires: names(
                            t.gate()
                                .to_act(delvewright_dsl::Conditions::of(self.c))
                                .requires_flags(),
                        ),
                        forbids: Vec::new(),
                        state: Vec::new(),
                        effects: None,
                        sets_flag: Some(d.sets_flag.as_str().to_string()),
                    },
                );
                electives.push(Elective {
                    id,
                    kind: "trap-disarm",
                    undrivable: Some("a trap disarm has no harness step kind"),
                });
            }
        }
        // spec-0133 §5: every limited objective's expiry is an outcome a world
        // performs or skips. Never forced — the all world completes it.
        for q in &content.quests {
            for o in &q.objectives {
                if o.limit().is_some() {
                    electives.push(Elective {
                        id: delvewright_dsl::producers::expiry_act(o.id().as_str()),
                        kind: "expiry",
                        undrivable: None,
                    });
                }
            }
        }
        for g in &content.timed_gates {
            if let Some(d) = &g.disarm {
                let id = crate::compiler::ending::disarm_act(g.id.as_str());
                bundles.insert(
                    id.clone(),
                    ActBundle {
                        requires: Vec::new(),
                        forbids: Vec::new(),
                        state: Vec::new(),
                        effects: None,
                        sets_flag: Some(d.sets_flag.as_str().to_string()),
                    },
                );
                electives.push(Elective {
                    id,
                    kind: "timed-gate-disarm",
                    undrivable: Some("a timed gate's disarm has no harness step kind"),
                });
            }
        }
        electives.sort_by(|a, b| a.id.cmp(&b.id));
        let elective_ids: BTreeSet<String> = electives.iter().map(|e| e.id.clone()).collect();
        let story_undatable = self.story_undatable(&elective_ids);
        let mut fails: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (id, b) in &bundles {
            let Some((_, list)) = &b.effects else {
                continue;
            };
            if !elective_ids.contains(id) {
                continue;
            }
            for e in *list {
                e.visit_deep(&mut |x| {
                    if let Some(o) = x.fail_objective() {
                        fails
                            .entry(id.clone())
                            .or_default()
                            .insert(o.as_str().to_string());
                    }
                });
            }
        }
        let wipes: BTreeSet<String> = content
            .triggers
            .iter()
            .filter(|t| t.on == delvewright_dsl::TriggerOn::Wipe)
            .map(|t| t.id.as_str().to_string())
            .collect();
        Acts {
            electives,
            elective_ids,
            forced,
            bundles,
            story_undatable,
            fails,
            wipes,
        }
    }

    /// The data a story world leaves undatable (spec-0108 §4.1): every datum
    /// today's model cannot date, except a datum a final scene reads whose
    /// every undated writer is an elective ambient act — performed once or not
    /// at all, at its entry deed.
    fn story_undatable(&self, electives: &BTreeSet<String>) -> BTreeSet<String> {
        let c = self.c;
        let read: BTreeSet<String> = Scenes::of(c)
            .scenes
            .iter()
            .flat_map(|s| s.inputs.iter())
            .filter_map(|k| match k {
                InputKey::Datum(d) => Some(d.clone()),
                InputKey::Flag(_) => None,
            })
            .collect();
        let mut still: BTreeSet<String> = BTreeSet::new();
        delvewright_dsl::for_each_effect_root(c, &mut |site, list| {
            let dated = match &site.owner {
                delvewright_dsl::EffectRootOwner::ObjectiveComplete { .. }
                | delvewright_dsl::EffectRootOwner::QuestComplete { .. }
                // spec-0133: dated at its objective's step, in the worlds that
                // expire it.
                | delvewright_dsl::EffectRootOwner::ObjectiveExpire { .. } => true,
                other => crate::compiler::ending::act_of_owner(other, &site.path)
                    .is_some_and(|a| electives.contains(&a)),
            };
            collect_undated_writes(list, !dated, &mut still, delvewright_dsl::Conditions::of(c));
        });
        for s in &c.quests.content.stakes {
            still.insert(s.state.as_str().to_string());
        }
        for l in &c.quests.content.loops {
            if let Some(counts) = &l.counts {
                still.insert(counts.as_str().to_string());
            }
        }
        if crate::compiler::plan::min_players(c) >= 2 {
            for s in &c.quests.content.state {
                if s.scope == StateScope::Player {
                    still.insert(s.id.as_str().to_string());
                }
            }
        }
        self.undatable
            .iter()
            .filter(|d| !read.contains(*d) || still.contains(*d))
            .cloned()
            .collect()
    }

    fn build_story(&self, bound: usize) -> StoryModel {
        let scenes = Scenes::of(self.c);
        let acts = self.acts();
        // The all world completes every objective: it performs every elective
        // but an expiry (spec-0133 §5).
        // Nor an act that fails an objective: the all world completes
        // everything. Nor a wipe: its party never falls.
        let all: BTreeSet<String> = acts
            .elective_ids
            .iter()
            .filter(|a| {
                delvewright_dsl::producers::expiry_objective(a).is_none()
                    && !acts.fails.contains_key(*a)
                    && !acts.wipes.contains(*a)
            })
            .cloned()
            .collect();
        // One expiry witness per limited objective, in document order: the all
        // world with that one objective expired.
        let expiries: Vec<String> = self
            .c
            .quests
            .content
            .quests
            .iter()
            .flat_map(|q| &q.objectives)
            .filter(|o| o.limit().is_some())
            .map(|o| delvewright_dsl::producers::expiry_act(o.id().as_str()))
            .collect();
        let quorum_acts: Vec<String> = quorum_choice_acts(self.c);
        let relevant: Vec<String> = self.relevant_acts().into_iter().collect();
        // The candidates are searched over the acts an ending's reading turns
        // on and the acts a declared fork turns on: each is a choice a player
        // may make or not, so every branch a participation takes has a witness.
        let searched: Vec<String> = relevant
            .iter()
            .cloned()
            .chain(self.branch_acts())
            .collect::<BTreeSet<String>>()
            .into_iter()
            .collect();
        let branches = crate::compiler::branch::enumerate(self.c);
        // Per declared branch, the acts its pinned flags turn on and the way
        // each leans toward its assignment: performed when it sets a flag the
        // branch pins set or keeps one it pins unset from being set, and not
        // when it leans the other way. The search below starts there.
        let turning: Vec<(Vec<String>, Vec<bool>)> = branches
            .iter()
            .map(|b| {
                let flags: BTreeSet<String> = b.set.union(&b.unset).cloned().collect();
                let t = self.acts_turning(&flags);
                let lean = t
                    .values()
                    .map(|l| {
                        let agree = l.writes.intersection(&b.set).count()
                            + l.prevents.intersection(&b.unset).count();
                        let disagree = l.writes.intersection(&b.unset).count()
                            + l.prevents.intersection(&b.set).count();
                        agree > disagree
                    })
                    .collect();
                (t.into_keys().collect(), lean)
            })
            .collect();
        // Every journal line, with the acts its way turns on (spec-0137 §8).
        let records = crate::compiler::recording::Records::plain(self.c);
        let lines: Vec<Vec<String>> = records
            .sites
            .iter()
            .map(|s| self.line_acts(s).into_iter().collect())
            .collect();
        let mut lines_shown: Vec<bool> = vec![false; lines.len()];
        let mut worlds: Vec<StoryWorld> = Vec::new();
        let mut runs: Vec<StoryRun> = Vec::new();
        let mut targets: Vec<Target> = Vec::new();
        let mut at_bound = 0usize;
        let mut pending: Vec<Pending> = Vec::new();
        for sel in 0..self.worlds.len() {
            // Candidate participations: subsets of the relevant electives, by
            // size then act id, bounded.
            let mut candidates: Vec<BTreeSet<String>> = Vec::new();
            let mut truncated = false;
            'sizes: for size in 0..=searched.len() {
                for combo in combinations(searched.len(), size) {
                    if candidates.len() >= MAX_CANDIDATES {
                        truncated = true;
                        break 'sizes;
                    }
                    candidates.push(combo.iter().map(|&i| searched[i].clone()).collect());
                }
            }
            if truncated {
                at_bound += 1;
            }
            let mut local: Vec<(BTreeSet<String>, WorldOrigin, StoryRun)> = Vec::new();
            let run_of = |performs: BTreeSet<String>,
                          origin: WorldOrigin,
                          local: &mut Vec<(BTreeSet<String>, WorldOrigin, StoryRun)>|
             -> usize {
                if let Some(i) = local.iter().position(|(p, _, _)| *p == performs) {
                    return i;
                }
                let run = self.run_story(&StoryWorld {
                    selection: sel,
                    performs: performs.clone(),
                    origin,
                });
                local.push((performs, origin, run));
                local.len() - 1
            };
            let i_all = run_of(all.clone(), WorldOrigin::All, &mut local);
            let i_none = run_of(BTreeSet::new(), WorldOrigin::None, &mut local);
            let mut expiry_runs: Vec<usize> = Vec::new();
            // spec-0134 §7: one witness per subset of a quorum's members of its
            // size, by id order — the all world is the first subset's.
            for x in &quorum_acts {
                let mut p = all.clone();
                p.insert(x.clone());
                let i = run_of(p, WorldOrigin::Quorum, &mut local);
                if !expiry_runs.contains(&i) {
                    expiry_runs.push(i);
                }
            }
            for x in &expiries {
                let mut p = all.clone();
                p.insert(x.clone());
                let i = run_of(p, WorldOrigin::Expiry, &mut local);
                if !expiry_runs.contains(&i) {
                    expiry_runs.push(i);
                }
            }
            // One failure witness per act that fails an objective, by act id:
            // the all world with that act performed.
            for x in acts.fails.keys().filter(|x| !acts.wipes.contains(*x)) {
                let mut p = all.clone();
                p.insert(x.clone());
                let i = run_of(p, WorldOrigin::Failure, &mut local);
                if !expiry_runs.contains(&i) {
                    expiry_runs.push(i);
                }
            }
            // spec-0153 §2: one witness per `wipe` trigger, by id: the all
            // world with that fall performed.
            for x in &acts.wipes {
                let mut p = all.clone();
                p.insert(x.clone());
                let i = run_of(p, WorldOrigin::Wipe, &mut local);
                if !expiry_runs.contains(&i) {
                    expiry_runs.push(i);
                }
            }
            let mut cand_runs: Vec<usize> = Vec::new();
            for p in candidates {
                cand_runs.push(run_of(p, WorldOrigin::Witness, &mut local));
            }
            // Per scene: what each run realized.
            let mut chosen: BTreeSet<usize> = BTreeSet::new();
            chosen.insert(i_all);
            chosen.insert(i_none);
            chosen.extend(expiry_runs.iter().copied());
            let mut scene_targets: Vec<Target> = Vec::new();
            for scene in &scenes.scenes {
                let classes: Vec<Vec<Class>> =
                    scene.inputs.iter().map(|k| scenes.classes(k)).collect();
                // The run each realized target was first seen in, and every
                // (input, class) any run reached.
                let mut realized: BTreeMap<Vec<Class>, usize> = BTreeMap::new();
                let mut seen: BTreeSet<(usize, Class)> = BTreeSet::new();
                let mut values: BTreeMap<usize, BTreeSet<i64>> = BTreeMap::new();
                let mut reached = false;
                let order: Vec<usize> = std::iter::once(i_none)
                    .chain(cand_runs.iter().copied())
                    .chain(expiry_runs.iter().copied())
                    .chain(std::iter::once(i_all))
                    .collect();
                for &ri in &order {
                    let run = &local[ri].2;
                    if run.incoherent.is_some() {
                        continue;
                    }
                    let Some(snap) = run.scene_at.get(&scene.path) else {
                        continue;
                    };
                    reached = true;
                    let mut target: Vec<Class> = Vec::new();
                    let mut whole = true;
                    for (ii, k) in scene.inputs.iter().enumerate() {
                        let class = match k {
                            InputKey::Flag(f) => Some(if snap.flags.contains(f) {
                                Class::Set
                            } else {
                                Class::Unset
                            }),
                            InputKey::Datum(d) => match snap.data.get(d).copied().flatten() {
                                Some(v) => {
                                    values.entry(ii).or_default().insert(v);
                                    classes[ii]
                                        .iter()
                                        .find(|c| matches!(c, Class::Within(i) if i.contains(v)))
                                        .copied()
                                }
                                None => None,
                            },
                        };
                        match class {
                            Some(cl) => {
                                seen.insert((ii, cl));
                                target.push(cl);
                            }
                            None => whole = false,
                        }
                    }
                    if whole {
                        realized.entry(target).or_insert(ri);
                    }
                }
                let product: usize = classes
                    .iter()
                    .map(Vec::len)
                    .try_fold(1usize, |a, n| a.checked_mul(n))
                    .unwrap_or(usize::MAX);
                if product > MAX_TARGETS {
                    at_bound += 1;
                }
                for combo in product_of(&classes, MAX_TARGETS) {
                    let witness = realized.get(&combo).copied();
                    if let Some(ri) = witness {
                        chosen.insert(ri);
                    }
                    let reason = match witness {
                        Some(_) => None,
                        None if !reached => Some(
                            "no story world's walkable run reaches this scene — its host never \
                             completes, or every run that would is incoherent"
                                .to_string(),
                        ),
                        None => Some(self.unrealizable_reason(
                            &scenes,
                            scene,
                            &combo,
                            &seen,
                            &values,
                            truncated,
                            &acts.story_undatable,
                        )),
                    };
                    scene_targets.push(Target {
                        scene: scene.path.clone(),
                        selection: sel,
                        classes: scene.inputs.iter().cloned().zip(combo).collect(),
                        // Local run index for now; mapped below.
                        witness,
                        reason,
                    });
                }
            }
            // Per declared branch: the first coherent run of this selection
            // whose flags realize its assignment, kept as a witness — a branch
            // a participation takes is a world the branch proofs read.
            for b in &branches {
                let realized = |ri: usize| {
                    let run = &local[ri].2;
                    run.incoherent.is_none()
                        && b.set.iter().all(|f| run.flags.contains(f))
                        && !b.unset.iter().any(|f| run.flags.contains(f))
                };
                if chosen.iter().any(|&ri| realized(ri)) {
                    continue;
                }
                let first = std::iter::once(i_none)
                    .chain(cand_runs.iter().copied())
                    .chain(expiry_runs.iter().copied())
                    .chain(std::iter::once(i_all))
                    .find(|&ri| realized(ri));
                if let Some(ri) = first {
                    chosen.insert(ri);
                }
            }
            // Per journal line no world yet shows: the first coherent run of
            // this selection, over the subsets of the acts its way turns on by
            // size then act id, that fires it and settles its objective — a
            // way a declared line names is a world the records proof reads
            // (spec-0137 §8).
            let shows =
                |si: usize, ri: usize, local: &[(BTreeSet<String>, WorldOrigin, StoryRun)]| {
                    let (performs, origin, run) = &local[ri];
                    let world = StoryWorld {
                        selection: sel,
                        performs: performs.clone(),
                        origin: *origin,
                    };
                    records.shows(self.c, &acts.forced, &world, run, si)
                };
            for si in 0..lines.len() {
                if lines_shown[si] || chosen.iter().any(|&ri| shows(si, ri, &local)) {
                    lines_shown[si] = true;
                    continue;
                }
                let acts_of = &lines[si];
                let mut tried = 0usize;
                'line: for size in 0..=acts_of.len() {
                    for combo in combinations(acts_of.len(), size) {
                        if tried >= MAX_CANDIDATES {
                            at_bound += 1;
                            break 'line;
                        }
                        tried += 1;
                        let p: BTreeSet<String> =
                            combo.iter().map(|&i| acts_of[i].clone()).collect();
                        let ri = run_of(p, WorldOrigin::Witness, &mut local);
                        if shows(si, ri, &local) {
                            chosen.insert(ri);
                            lines_shown[si] = true;
                            break 'line;
                        }
                    }
                }
            }
            pending.push(Pending {
                sel,
                local,
                chosen,
                i_all,
                i_none,
                expiry_runs,
                scene_targets,
            });
        }
        // The branch search (spec-0025), once every selection's worlds are
        // chosen: per declared branch no chosen world of any selection
        // realizes, every participation of the acts its flags turn on, the
        // rest as the all world and then as the none world leave them, by how
        // far each departs from the acts' lean, selection by selection, until
        // one realizes it. A branch no participation realizes is unreachable,
        // and `DW0482` says so with what was run.
        let realizes = |b: &crate::compiler::branch::EnumeratedBranch, run: &StoryRun| {
            run.incoherent.is_none()
                && b.set.iter().all(|f| run.flags.contains(f))
                && !b.unset.iter().any(|f| run.flags.contains(f))
        };
        let mut branch_search = BranchSearch::default();
        for (bi, b) in branches.iter().enumerate() {
            if pending
                .iter()
                .any(|pd| pd.chosen.iter().any(|&ri| realizes(b, &pd.local[ri].2)))
            {
                continue;
            }
            let (ids, lean) = &turning[bi];
            let rec = branch_search
                .branches
                .entry(b.id.clone())
                .or_insert_with(|| SearchedBranch {
                    acts: ids.clone(),
                    ..SearchedBranch::default()
                });
            let none = BTreeSet::new();
            'selections: for pd in pending.iter_mut() {
                if pd.chosen.iter().any(|&ri| realizes(b, &pd.local[ri].2)) {
                    rec.found = true;
                    break;
                }
                rec.selections += 1;
                for base in [&all, &none] {
                    let rest: Vec<&String> = base.iter().filter(|a| !ids.contains(a)).collect();
                    let sel = pd.sel;
                    let local = &mut pd.local;
                    let hit = first_subset(ids.len(), &mut |flips: &[usize]| {
                        let mut p: BTreeSet<String> = rest.iter().map(|a| (*a).clone()).collect();
                        for (i, a) in ids.iter().enumerate() {
                            if lean[i] != flips.contains(&i) {
                                p.insert(a.clone());
                            }
                        }
                        rec.runs += 1;
                        let ri = match local.iter().position(|(q, _, _)| *q == p) {
                            Some(i) => i,
                            None => {
                                let run = self.run_story(&StoryWorld {
                                    selection: sel,
                                    performs: p.clone(),
                                    origin: WorldOrigin::Branch,
                                });
                                local.push((p, WorldOrigin::Branch, run));
                                local.len() - 1
                            }
                        };
                        realizes(b, &local[ri].2).then_some(ri)
                    });
                    if let Some(ri) = hit {
                        pd.chosen.insert(ri);
                        rec.found = true;
                        break 'selections;
                    }
                }
            }
        }
        for Pending {
            sel,
            local,
            chosen,
            i_all,
            i_none,
            expiry_runs,
            scene_targets,
        } in pending
        {
            // This selection's worlds in canonical order: all, none, then the
            // witnesses by participation size and act id.
            let mut order: Vec<usize> = vec![i_all];
            if i_none != i_all {
                order.push(i_none);
            }
            for &i in &expiry_runs {
                if !order.contains(&i) {
                    order.push(i);
                }
            }
            let mut wit: Vec<usize> = chosen
                .iter()
                .copied()
                .filter(|i| !order.contains(i))
                .collect();
            wit.sort_by(|a, b| {
                let (pa, pb) = (&local[*a].0, &local[*b].0);
                (pa.len(), pa.iter().collect::<Vec<_>>()).cmp(&(pb.len(), pb.iter().collect()))
            });
            order.extend(wit);
            let mut index_of: BTreeMap<usize, usize> = BTreeMap::new();
            let mut locals: Vec<Option<(BTreeSet<String>, WorldOrigin, StoryRun)>> =
                local.into_iter().map(Some).collect();
            for li in order {
                if worlds.len() >= bound {
                    at_bound += 1;
                    continue;
                }
                let (performs, origin, run) = locals[li].take().expect("one world per run");
                index_of.insert(li, worlds.len());
                worlds.push(StoryWorld {
                    selection: sel,
                    performs,
                    origin,
                });
                runs.push(run);
            }
            for mut t in scene_targets {
                t.witness = t.witness.and_then(|li| index_of.get(&li).copied());
                if t.witness.is_none() && t.reason.is_none() {
                    t.reason = Some(format!(
                        "the world that realizes it is past the bound of {bound} world(s)"
                    ));
                }
                targets.push(t);
            }
        }
        StoryModel {
            scenes,
            electives: acts.electives.clone(),
            forced: acts.forced.clone(),
            worlds,
            runs,
            targets,
            bound,
            at_bound,
            undatable: acts.story_undatable.clone(),
            relevant,
            branch_search,
        }
    }

    /// Why no run realizes `combo` for `scene` (§4.2).
    #[allow(clippy::too_many_arguments)]
    fn unrealizable_reason(
        &self,
        scenes: &Scenes,
        scene: &crate::compiler::ending::Scene,
        combo: &[Class],
        seen: &BTreeSet<(usize, Class)>,
        values: &BTreeMap<usize, BTreeSet<i64>>,
        truncated: bool,
        undatable: &BTreeSet<String>,
    ) -> String {
        let acts = self.acts();
        let mut why: Vec<String> = Vec::new();
        for (ii, (k, cl)) in scene.inputs.iter().zip(combo).enumerate() {
            if seen.contains(&(ii, *cl)) {
                continue;
            }
            let writers = scenes.writers.get(k).map(Vec::as_slice).unwrap_or(&[]);
            let reason = match (k, cl) {
                (InputKey::Flag(f), Class::Unset) => {
                    match writers.iter().find(|w| {
                        w.act
                            .as_ref()
                            .is_none_or(|a| !acts.elective_ids.contains(a))
                    }) {
                        Some(w) => format!(
                            "`{f}` unset: a mandatory or forced writer sets it (`{}`)",
                            w.path
                        ),
                        None => format!("`{f}` unset: every run that reaches the scene sets it"),
                    }
                }
                (InputKey::Flag(f), Class::Set) => {
                    if writers.is_empty() {
                        format!("`{f}` set: nothing writes it")
                    } else {
                        format!(
                            "`{f}` set: no writer of it fires before the scene in this selection"
                        )
                    }
                }
                (InputKey::Datum(d), Class::Within(iv)) => {
                    if undatable.contains(d) {
                        format!("`{d}` in {}: an undatable writer moves it", iv.words())
                    } else {
                        let got: Vec<String> = values
                            .get(&ii)
                            .map(|s| s.iter().map(i64::to_string).collect())
                            .unwrap_or_default();
                        let part = self.needs_part_of_a_quest(writers, d, iv);
                        match part {
                            Some(q) => format!(
                                "`{d}` in {}: the interval needs part of a quest (`{q}`)",
                                iv.words()
                            ),
                            None => format!(
                                "`{d}` in {}: no subset of elective amounts reaches it \
                                 (reachable: {})",
                                iv.words(),
                                if got.is_empty() {
                                    "none".to_string()
                                } else {
                                    got.join(", ")
                                }
                            ),
                        }
                    }
                }
                _ => format!("`{}` cannot take {}", k.id(), cl.words()),
            };
            why.push(reason);
        }
        let mut out = if why.is_empty() {
            "each input's class is reachable, but no participation leaves them all there at once"
                .to_string()
        } else {
            why.join("; ")
        };
        if truncated {
            out.push_str(&format!(
                "; the search stopped at the bound of {MAX_CANDIDATES} candidate participation(s)"
            ));
        }
        out
    }

    /// The optional quest whose writers, taken one by one rather than whole,
    /// would put an additive datum inside `iv` — `None` when splitting no quest
    /// helps, or the writers are not plain additions.
    fn needs_part_of_a_quest(
        &self,
        writers: &[crate::compiler::ending::Writer],
        datum: &str,
        iv: &crate::compiler::ending::Interval,
    ) -> Option<String> {
        let acts = self.acts();
        let initial = self.initial.get(datum).copied().unwrap_or(0);
        let mut base = initial;
        // (act, amount) per elective writer; any non-additive writer stops it.
        let mut units: Vec<(String, i64)> = Vec::new();
        for w in writers {
            let amount = self.add_amount(&w.path)?;
            match &w.act {
                Some(a) if acts.elective_ids.contains(a) => units.push((a.clone(), amount)),
                _ => base += amount,
            }
        }
        if units.len() > 16 {
            return None;
        }
        let sums = |items: &[i64]| -> BTreeSet<i64> {
            let mut s: BTreeSet<i64> = BTreeSet::from([base]);
            for x in items {
                let next: Vec<i64> = s.iter().map(|v| v + x).collect();
                s.extend(next);
            }
            s
        };
        let mut by_act: BTreeMap<String, i64> = BTreeMap::new();
        for (a, n) in &units {
            *by_act.entry(a.clone()).or_insert(0) += n;
        }
        let whole: Vec<i64> = by_act.values().copied().collect();
        let split: Vec<i64> = units.iter().map(|(_, n)| *n).collect();
        if sums(&whole).iter().any(|v| iv.contains(*v))
            || !sums(&split).iter().any(|v| iv.contains(*v))
        {
            return None;
        }
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for (a, _) in &units {
            *counts.entry(a.as_str()).or_insert(0) += 1;
        }
        counts
            .into_iter()
            .find(|(a, n)| *n > 1 && a.starts_with("quest/"))
            .map(|(a, _)| a.to_string())
    }

    /// The amount of the ungated `add-state` at `path`, if that is what it is.
    fn add_amount(&self, path: &str) -> Option<i64> {
        let mut out = None;
        delvewright_dsl::for_each_campaign_effect(self.c, &mut |p, _, e| {
            if p == path
                && e.when.is_none()
                && let Verb::AddState { amount, .. } = &e.verb
            {
                out = Some(i64::from(*amount));
            }
        });
        out
    }

    /// The flags story world `k` produces.
    pub fn story_flags(&self, k: usize) -> BTreeSet<String> {
        self.story().runs[k].flags.clone()
    }

    /// The quests that complete in story world `k`.
    pub fn story_completed(&self, k: usize) -> BTreeSet<String> {
        self.story().runs[k].completed.clone()
    }

    /// Story world `k`'s playthrough, carrying its participation and deeds.
    pub fn story_playthrough(&self, k: usize) -> Playthrough {
        self.story().runs[k].playthrough.clone()
    }

    /// How many story worlds there are.
    pub fn story_count(&self) -> usize {
        self.story().worlds.len()
    }

    /// The flags each alternative a selection takes sets — the dialogue half of
    /// a story world, in group order.
    pub fn selection_flags(&self, selection: usize) -> Vec<Vec<String>> {
        self.worlds[selection]
            .iter()
            .enumerate()
            .filter_map(|(g, a)| a.map(|a| self.groups[g].alts[a].flags.clone()))
            .collect()
    }

    /// A walk that plays `p` the way its world plays it: a story world's
    /// participation and deeds when `p` carries one, today's stance otherwise.
    /// [`Self::walk_for`] under the **guaranteed** stance
    /// ([`Self::walk_performing`]): an ambient producer is credited only once the
    /// path performs its trigger ([`Walk::perform`]), and a story world's entry
    /// deeds are performed in front of the step its run performs them at. What
    /// the party really holds walking the path — the reading an armed objective
    /// is judged by (`plan::PathFiring::keep_out`).
    pub fn walk_for_performing(&self, p: &Playthrough) -> Walk<'_, 'a> {
        match &p.story {
            None => self.walk_performing(),
            Some(ctx) => {
                let barred = self.barred(&ctx.performs);
                let mut st = self.story_initial(&ctx.performs, &barred, &ctx.held);
                st.flags = self.initial_state_with(&|_| false).flags;
                Walk {
                    flow: self,
                    st,
                    complete_at: None,
                    taken: 0,
                    performed: Some(BTreeSet::new()),
                    story: Some(ctx.clone()),
                    deeds_done: BTreeSet::new(),
                }
            }
        }
    }

    pub fn walk_for(&self, p: &Playthrough) -> Walk<'_, 'a> {
        match &p.story {
            None => self.walk(),
            Some(ctx) => {
                let barred = self.barred(&ctx.performs);
                Walk {
                    flow: self,
                    st: self.story_initial(&ctx.performs, &barred, &ctx.held),
                    complete_at: None,
                    taken: 0,
                    performed: None,
                    story: Some(ctx.clone()),
                    deeds_done: BTreeSet::new(),
                }
            }
        }
    }
}

/// Every `size`-subset of `0..n`, in lexicographic order.
/// The acts a flag producer's firing turns on: its ambient act, or the
/// quest that holds it and the expiry of the objective that fires it.
fn producer_acts(p: &delvewright_dsl::producers::FlagProducer<'_>) -> Vec<String> {
    use delvewright_dsl::producers::{ProducerSite, expiry_act};
    match p.site {
        ProducerSite::ObjectiveComplete { quest, objective }
        | ProducerSite::ObjectiveExpire { quest, objective } => {
            vec![expiry_act(objective), quest.to_string()]
        }
        ProducerSite::QuestComplete { quest } => vec![quest.to_string()],
        ProducerSite::Ambient { .. } => p.act.clone().into_iter().collect(),
    }
}

/// The acts an effect root's firing turns on, by the same rule as
/// [`producer_acts`]: the act it is, or the quest that holds it and the expiry
/// of the objective that fires it.
fn owner_acts(owner: &delvewright_dsl::EffectRootOwner<'_>, root: &str) -> Vec<String> {
    use delvewright_dsl::EffectRootOwner as O;
    use delvewright_dsl::producers::expiry_act;
    match owner {
        O::ObjectiveComplete { quest, objective } | O::ObjectiveExpire { quest, objective } => {
            vec![expiry_act(objective), quest.id.as_str().to_string()]
        }
        O::QuestComplete { quest } => vec![quest.id.as_str().to_string()],
        other => crate::compiler::ending::act_of_owner(other, root)
            .into_iter()
            .collect(),
    }
}

/// The effects on the way from a root list at `base` down to the effect at
/// `target`, outermost first, the target included; `false` when `target` is
/// not under `base`.
fn chain<'e>(
    list: &'e [QuestEffect],
    base: &str,
    target: &str,
    out: &mut Vec<&'e QuestEffect>,
) -> bool {
    for (i, e) in list.iter().enumerate() {
        let p = format!("{base}/{i}");
        if p == target {
            out.push(e);
            return true;
        }
        if target.starts_with(&format!("{p}/")) {
            out.push(e);
            for (seg, _, inner) in e.nested_effect_lists_labeled() {
                if chain(inner, &format!("{p}/{seg}"), target, out) {
                    return true;
                }
            }
            out.pop();
        }
    }
    false
}

/// The first answer `f` gives over every subset of `0..n`, by size and then in
/// lexicographic order — every one of the `2^n` subsets when none answers.
fn first_subset<T>(n: usize, f: &mut dyn FnMut(&[usize]) -> Option<T>) -> Option<T> {
    fn go<T>(
        start: usize,
        n: usize,
        size: usize,
        cur: &mut Vec<usize>,
        f: &mut dyn FnMut(&[usize]) -> Option<T>,
    ) -> Option<T> {
        if cur.len() == size {
            return f(cur);
        }
        for i in start..n {
            cur.push(i);
            let hit = go(i + 1, n, size, cur, f);
            cur.pop();
            if hit.is_some() {
                return hit;
            }
        }
        None
    }
    (0..=n).find_map(|size| go(0, n, size, &mut Vec::new(), f))
}

fn combinations(n: usize, size: usize) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    let mut cur: Vec<usize> = Vec::new();
    fn go(start: usize, n: usize, size: usize, cur: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        if cur.len() == size {
            out.push(cur.clone());
            return;
        }
        for i in start..n {
            cur.push(i);
            go(i + 1, n, size, cur, out);
            cur.pop();
            if out.len() > MAX_CANDIDATES {
                return;
            }
        }
    }
    go(0, n, size, &mut cur, &mut out);
    out
}

/// The cartesian product of `classes`, in order, at most `cap` entries.
fn product_of(classes: &[Vec<Class>], cap: usize) -> Vec<Vec<Class>> {
    let mut out: Vec<Vec<Class>> = vec![Vec::new()];
    for cs in classes {
        let mut next = Vec::new();
        'outer: for base in &out {
            for c in cs {
                if next.len() >= cap {
                    break 'outer;
                }
                let mut v = base.clone();
                v.push(*c);
                next.push(v);
            }
        }
        out = next;
    }
    out
}

/// The act a story world performs to settle quorum `k` (document order of
/// [`super::quorums`]) by `chosen` (spec-0134 §7).
fn quorum_act(k: usize, chosen: &[&str]) -> String {
    format!("quorum:{k}:{}", chosen.join("+"))
}

/// Every quorum settlement but each quorum's default, as acts, in document
/// order and then by member subset in id order (spec-0134 §7).
pub(super) fn quorum_choice_acts(c: &delvewright_dsl::Campaign) -> Vec<String> {
    let mut out = Vec::new();
    for (k, (_, q)) in super::quorums(c).into_iter().enumerate() {
        let mut ids: Vec<&str> = q.any.iter().map(|m| m.as_str()).collect();
        ids.sort_unstable();
        let default = q.default_completers();
        for combo in combinations(ids.len(), q.at_least as usize) {
            let chosen: Vec<&str> = combo.iter().map(|&i| ids[i]).collect();
            if chosen != default {
                out.push(quorum_act(k, &chosen));
            }
        }
    }
    out
}

/// The members a participation lapses: each quorum's default, unless the
/// participation performs another settlement of it.
pub(super) fn lapsed_in(
    c: &delvewright_dsl::Campaign,
    performs: &BTreeSet<String>,
) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (k, (_, q)) in super::quorums(c).into_iter().enumerate() {
        let prefix = format!("quorum:{k}:");
        let chosen: Vec<&str> = match performs.iter().find_map(|a| a.strip_prefix(&prefix)) {
            Some(list) => list.split('+').collect(),
            None => q.default_completers(),
        };
        out.extend(q.lapsing(&chosen).map(str::to_string));
    }
    out
}
