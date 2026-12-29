//! **A play, as the compiler reads it** (spec-0147): the places and bodies a
//! play's steps name, resolved by the one name resolver of authored content
//! ([`Offers::resolves`], spec-0144 §4), and the half of the `play binding:`
//! line that needs no world.
//!
//! A play emits nothing. What the build proves of a play where it is
//! performed — its legs, its clicks, its items, the premise's hash — is read
//! over the world and the exported paths, and is not computed here: the
//! validate line says which counts it leaves to the build.
//!
//! **A premise in the story** (spec-0147 §4): where the exported paths
//! perform each play is the flow model's ([`Flow::play_debts`]); this module
//! judges what follows from it — a play no exported path performs
//! (`DW1161`), and a `when` trigger a path performs that no play performable
//! there pays (`DW0204`).
//!
//! Determinism (ADR-0006): every walk is over declaration order or a
//! `BTreeMap`.

use std::collections::{BTreeMap, BTreeSet};

use delvewright_dsl::{
    Aim, BodyRef, Campaign, Diagnostic, DwCode, ExitTier, PlayStep, Standing, StepKind,
    diagnostic::codes,
};

use crate::compiler::authored::names::{NameKind, Offers};

pub mod record;
use crate::compiler::flow::Flow;

delvewright_dsl::dw_code! {
    /// `DW1161` (spec-0147 §11): a play no exported path performs — nothing
    /// awaits its condition, or its `given` holds at no step where it is owed.
    pub const DW_PLAY_UNPERFORMED: DwCode = DwCode::new("DW1161", ExitTier::Analysis, Kind::Claim(Claim::Declared));
}

/// The stage a play lives in.
const STAGE: &str = "quests";

/// **Whether the place or body `aim` resolves**, by the function a name in
/// authored content is resolved by: a body as `body`, an area and a node as
/// `box`, an anchor as `pos` or as `box` — a step stands at a point or in a
/// box, and either shape is a place.
pub fn resolves(offers: &Offers, aim: Aim<'_>) -> Result<(), String> {
    match aim {
        Aim::Body(id) => offers.resolves(NameKind::Body, id),
        Aim::Place(id) if id.starts_with("anchor/") => offers
            .resolves(NameKind::Pos, id)
            .or_else(|_| offers.resolves(NameKind::Box, id)),
        Aim::Place(id) => offers.resolves(NameKind::Box, id),
    }
}

/// **Every place and body a play's steps name resolves** (`DW0112`, spec-0147
/// §2.1): at validate, against the names the campaign offers. An id of the
/// wrong kind for its field is refused by the document checks
/// (`dsl::play`); this asks only whether a well-kinded id names a thing.
pub fn check(c: &Campaign, offers: &Offers) -> Vec<Diagnostic> {
    let mut d = Vec::new();
    for (i, p) in c.quests.content.plays.iter().enumerate() {
        for (j, s) in p.steps.iter().enumerate() {
            let Some((field, id)) = s.aim() else {
                continue;
            };
            let Some(aim) = Aim::of(id) else {
                continue;
            };
            if let Err(why) = resolves(offers, aim) {
                d.push(Diagnostic::new(
                    codes::DANGLING_REF,
                    STAGE,
                    format!("/content/plays/{i}/steps/{j}/{field}"),
                    format!(
                        "step {j} of play `{}` names `{id}` in `{field}`, which names nothing the \
                         campaign declares: {why}",
                        p.id
                    ),
                ));
            }
        }
    }
    d
}

/// **How a step's `yields` stands** (spec-0147 §3.2): read from the table,
/// stated by the author, or applied by a grant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
pub enum YieldStanding {
    /// A performed `use-body` whose `with`, whose body's kind and whose
    /// `yields` item are a row of [`crate::compiler::bodies::BODY_USES`]: no
    /// part of a premise.
    Read,
    /// Any other `yields` on a performed step: part of the play's premise.
    Stated,
    /// A `yields` on a granted step: applied by whoever runs the play.
    Applied,
}

impl YieldStanding {
    /// The standing's word.
    pub fn word(self) -> &'static str {
        match self {
            YieldStanding::Read => "read",
            YieldStanding::Stated => "stated",
            YieldStanding::Applied => "applied",
        }
    }
}

/// The kinds of body an id names: an NPC's and an actor's worn entity, and
/// every mob kind of a wave, each once.
fn body_kinds<'c>(c: &'c Campaign, id: &str) -> BTreeSet<&'c str> {
    let q = &c.quests.content;
    if let Some(n) = c.npcs.content.npcs.iter().find(|n| n.id.as_str() == id) {
        return BTreeSet::from([BodyRef::Npc(n).worn_entity()]);
    }
    if let Some(a) = q.actors.iter().find(|a| a.id.as_str() == id) {
        return BTreeSet::from([BodyRef::Actor(a).worn_entity()]);
    }
    q.waves
        .iter()
        .find(|w| w.id.as_str() == id)
        .map(|w| w.mobs.iter().map(|m| m.entity.as_str()).collect())
        .unwrap_or_default()
}

/// **The standing of a step's `yields`**, or `None` for a step that states
/// none. Read only where the table answers for every body the step can meet:
/// a wave of mixed kinds is read when each of its kinds is the row's.
pub fn yield_standing(c: &Campaign, s: &PlayStep) -> Option<YieldStanding> {
    let y = s.yields.as_ref()?;
    if s.granted {
        return Some(YieldStanding::Applied);
    }
    let read = s.kind == StepKind::UseBody
        && crate::compiler::bodies::use_yielding(&y.item).is_some_and(|(tool, kind)| {
            s.with.as_deref() == Some(tool)
                && s.body.as_deref().is_some_and(|b| {
                    let kinds = body_kinds(c, b);
                    !kinds.is_empty() && kinds.iter().all(|k| *k == kind)
                })
        });
    Some(if read {
        YieldStanding::Read
    } else {
        YieldStanding::Stated
    })
}

/// **What the plays of a campaign bound with no world** (spec-0147 §8),
/// zeroes included.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct Binding {
    /// Plays declared.
    pub plays: usize,
    /// Steps, by kind, every kind present (zeroes included).
    pub steps: BTreeMap<StepKind, usize>,
    /// Granted steps.
    pub granted: usize,
    /// `yields`, by standing.
    pub yields: BTreeMap<YieldStanding, usize>,
    /// Distinct conditions a play's `then` names that the engine cannot
    /// derive: the conditions the plays state.
    pub stated: usize,
}

impl Binding {
    /// The counts of `c`'s plays that need no world.
    pub fn of(c: &Campaign) -> Binding {
        let mut b = Binding {
            steps: StepKind::ALL.iter().map(|k| (*k, 0)).collect(),
            ..Binding::default()
        };
        let table = delvewright_dsl::Conditions::of(c);
        let mut stated: BTreeSet<&str> = BTreeSet::new();
        for p in &c.quests.content.plays {
            b.plays += 1;
            for s in &p.steps {
                *b.steps.entry(s.kind).or_default() += 1;
                if s.granted {
                    b.granted += 1;
                }
                if let Some(st) = yield_standing(c, s) {
                    *b.yields.entry(st).or_default() += 1;
                }
            }
            if table.standing(&p.then.condition) == Some(Standing::Stated) {
                stated.insert(p.then.condition.as_str());
            }
        }
        b.stated = stated.len();
        b
    }

    /// **The `play binding:` line `delvec validate` prints**: the counts that
    /// need no world, and the ones it leaves to the build.
    pub fn line(&self) -> String {
        let n = |k: YieldStanding| self.yields.get(&k).copied().unwrap_or(0);
        let kinds: Vec<String> = self
            .steps
            .iter()
            .map(|(k, v)| format!("{} {v}", k.tag()))
            .collect();
        format!(
            "play binding: {} play(s) — {} step(s) ({}), {} granted; yields: {} read, {} stated, \
             {} applied; {} condition(s) stated; left to the build: the performances on the \
             exported paths, the legs, the clicks, the items in supply and the windows opened",
            self.plays,
            self.steps.values().sum::<usize>(),
            kinds.join(", "),
            self.granted,
            n(YieldStanding::Read),
            n(YieldStanding::Stated),
            n(YieldStanding::Applied),
            self.stated,
        )
    }
}

/// **A play's `given`, in words**: the terms it is performed from, or that it
/// may be performed from the first state of the story.
pub fn given_words(c: &Campaign, p: &delvewright_dsl::Play) -> String {
    let Some(g) = &p.given else {
        return "has no `given`: it may be performed from the first state of the story".to_string();
    };
    let w = g.gate().written();
    let mut terms: Vec<String> = Vec::new();
    terms.extend(w.requires_flags.iter().map(|f| format!("requires `{f}`")));
    terms.extend(w.forbids_flags.iter().map(|f| format!("forbids `{f}`")));
    terms.extend(
        w.requires_state
            .iter()
            .map(|s| format!("requires `{}` {} {}", s.state, s.op.token(), s.value)),
    );
    let table = delvewright_dsl::Conditions::of(c);
    terms.extend(w.requires_conditions.iter().map(|id| {
        match table.get(id).filter(|_| table.leaned_at_gate(id).is_none()) {
            Some(r) => format!(
                "requires {}, which a gate does not lean on, so the play is never performed",
                r.cause()
            ),
            None => format!("requires `{id}`"),
        }
    }));
    if terms.is_empty() {
        return "has an empty `given`: it may be performed from the first state of the story"
            .to_string();
    }
    format!("is performed where its `given` holds: {}", terms.join(", "))
}

/// **The plays that state `condition`, each with its `given`**, in words: what
/// a completability message names when what it misses waits on a stated
/// condition (spec-0147 §11).
pub fn stated_words(c: &Campaign, condition: &str) -> String {
    let named: Vec<String> = c
        .quests
        .content
        .plays
        .iter()
        .filter(|p| p.then.condition.as_str() == condition)
        .map(|p| format!("play `{}` {}", p.id, given_words(c, p)))
        .collect();
    format!("only a play states — {}", named.join("; "))
}

/// **Where the exported paths perform each play, judged** (spec-0147 §4.2):
/// `DW0204` for a `when` trigger a path performs that no play performable in
/// front of it pays, and `DW1161` for a play no path performs. The paths are
/// the exported critical path and every coherent story world's;
/// `critical_ok` says whether the critical path replays (a play is called
/// unperformed only where the path it would be performed on is walkable).
/// Returns the diagnostics and the count of performances.
pub fn judge_performances(
    c: &Campaign,
    flow: &Flow<'_>,
    critical_ok: bool,
) -> (Vec<Diagnostic>, usize) {
    use crate::compiler::analyze::objective_path;
    let mut d = Vec::new();
    let plays = &c.quests.content.plays;
    if plays.is_empty() {
        return (d, 0);
    }
    let table = delvewright_dsl::Conditions::of(c);
    // (path words, debts) per walkable path.
    let mut paths: Vec<(String, crate::compiler::flow::PlayDebts, Vec<String>)> = Vec::new();
    if critical_ok {
        let p = flow.playthrough();
        let debts = flow.play_debts(&p);
        let steps = p.steps.iter().map(|s| s.objective.clone()).collect();
        paths.push(("the exported critical path".to_string(), debts, steps));
    }
    for (k, run) in flow.story().runs.iter().enumerate() {
        if run.incoherent.is_some() {
            continue;
        }
        let debts = flow.play_debts(&run.playthrough);
        let steps = run
            .playthrough
            .steps
            .iter()
            .map(|s| s.objective.clone())
            .collect();
        paths.push((
            format!("world/{k}'s exported path (`validation/world-path-{k}.json`)"),
            debts,
            steps,
        ));
    }
    let mut performed: BTreeMap<&str, usize> = BTreeMap::new();
    let mut count = 0;
    // A story world whose path is the critical path's owes the same debt at
    // the same step: one cause, named once, on the first path that owes it.
    let mut named: BTreeSet<(&str, &str)> = BTreeSet::new();
    for (words, debts, steps) in &paths {
        for (i, why) in &debts.unpaid {
            if !named.insert((steps[*i].as_str(), why.as_str())) {
                continue;
            }
            d.push(Diagnostic::new(
                crate::compiler::flow::DW_PATH_INCOHERENT,
                STAGE,
                objective_path(c, &steps[*i]),
                format!(
                    "{words} is not a playthrough any player can walk: {why}. A path performs a \
                     play in front of the step that waits on its condition, where the play's \
                     `given` holds — make it hold there, or move the trigger's reader behind what \
                     sets it"
                ),
            ));
        }
        for p in &debts.paid {
            count += 1;
            *performed.entry(p.play.as_str()).or_default() += 1;
        }
    }
    if !critical_ok {
        return (d, count);
    }
    for (i, p) in plays.iter().enumerate() {
        if performed.contains_key(p.id.as_str()) || !table.is_stated(&p.then.condition) {
            continue;
        }
        let cond = &p.then.condition;
        let objectives: Vec<&str> = c
            .quests
            .content
            .quests
            .iter()
            .flat_map(|q| &q.objectives)
            .filter(|o| o.when_condition() == Some(cond))
            .map(|o| o.id().as_str())
            .collect();
        let triggers: Vec<&str> = c
            .quests
            .content
            .triggers
            .iter()
            .filter(|t| t.on.when_condition() == Some(cond))
            .map(|t| t.id.as_str())
            .collect();
        let why = if objectives.is_empty() && triggers.is_empty() {
            format!(
                "nothing waits on `{cond}`: no `when` objective waits on it and no `when` \
                 trigger watches it, so no path ever owes the play. Wait on the condition where \
                 the story needs it, or take the play out"
            )
        } else {
            let waiting: Vec<String> = objectives
                .iter()
                .map(|o| format!("`when` objective `{o}`"))
                .chain(triggers.iter().map(|t| format!("`when` trigger `{t}`")))
                .collect();
            let others: BTreeSet<&str> = paths
                .iter()
                .flat_map(|(_, debts, _)| &debts.paid)
                .filter(|x| x.condition == cond.as_str())
                .map(|x| x.play.as_str())
                .collect();
            let instead = if others.is_empty() {
                format!(
                    "no exported path performs a step that waits on it where its `given` holds \
                     — it {}",
                    given_words(c, p)
                )
            } else {
                format!(
                    "wherever a path owes it, {} — declared before it, or performable where it \
                     is not — pays the debt instead",
                    others
                        .iter()
                        .map(|o| format!("`{o}`"))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            };
            format!(
                "{} wait(s) on `{cond}`, and {instead}. Give the play a `given` that holds where \
                 the step waits, or take it out",
                waiting.join(", ")
            )
        };
        d.push(Diagnostic::new(
            DW_PLAY_UNPERFORMED,
            STAGE,
            format!("/content/plays/{i}"),
            format!(
                "play `{}` is performed by no exported path — the critical path or any story \
                 world's: {why}. A declared thing that does nothing has not worked",
                p.id
            ),
        ));
    }
    (d, count)
}

delvewright_dsl::dw_code! {
    /// `DW1162` (spec-0147 §11): an act of a play with no stance its click
    /// holds from, or whose click meets something other than its target
    /// first.
    pub const DW_PLAY_CLICK: DwCode = DwCode::new("DW1162", ExitTier::Build, Kind::Claim(Claim::Performable));
}

/// **What a step of a play acts on, resolved in the built world** (spec-0147
/// §9): a block's cell, a cell of an area's box that takes the click, or a
/// body by the selector the engine writes it with.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Aimed {
    /// A block.
    Cell([i32; 3]),
    /// A box, by its inclusive corners, and the cell of it the act is made
    /// on.
    Area {
        /// The box's low corner.
        lo: [i32; 3],
        /// The box's high corner.
        hi: [i32; 3],
        /// The cell of it the act lands on.
        tile: [i32; 3],
    },
    /// A body, by its selector.
    Body(String),
}

impl Aimed {
    /// The cell the act is made on, for a block or a box.
    pub fn cell(&self) -> Option<[i32; 3]> {
        match self {
            Aimed::Cell(c) => Some(*c),
            Aimed::Area { tile, .. } => Some(*tile),
            Aimed::Body(_) => None,
        }
    }

    /// The export's `target` object (spec-0147 §9).
    pub fn to_json(&self) -> serde_json::Value {
        match self {
            Aimed::Cell(c) => serde_json::json!({ "cell": c }),
            Aimed::Area { lo, hi, tile } => {
                serde_json::json!({ "area": { "lo": lo, "hi": hi }, "tile": tile })
            }
            Aimed::Body(s) => serde_json::json!({ "body": s }),
        }
    }
}

/// **One step of a play, as one performance resolved it** (spec-0147 §5):
/// where the body stands, what it acts on, the vehicle it is made on, and
/// the block state of every cell the stance and the target occupy in the
/// world as it stands at that step.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Resolved {
    /// The stance, for a kind that stands somewhere.
    pub stand: Option<[i32; 3]>,
    /// What the input acts on.
    pub target: Option<Aimed>,
    /// The vehicle the step is made on (a `mount` boards it).
    pub aboard: Option<String>,
    /// The gathered `collect` whose open window the act passes an answer
    /// box through (spec-0147 §5.3).
    pub window: Option<String>,
    /// The cells the stance and the target occupy, each with its block
    /// state in the step's world (`air` for none), in cell order.
    #[serde(with = "crate::compiler::check::statics::pairs")]
    pub cells: BTreeMap<[i32; 3], String>,
    /// The point the proven click is aimed at, in thousandths of a block
    /// (spec-0149 §4: where a trial's `use block` is made). Read by no
    /// premise.
    pub aim: Option<[i64; 3]>,
    /// The cells the target's box meets — a block's, an area's, a body's at
    /// its mark (spec-0149 §5: the watched box). Read by no premise.
    pub target_cells: Vec<[i32; 3]>,
    /// Where the proven click lands on its target's box, in thousandths of
    /// a block, and the face it lands on (spec-0150 §3: the exported `aim`
    /// and `face`). Read by no premise and by no trial.
    #[serde(deserialize_with = "crate::compiler::check::statics::opt_cell_str")]
    pub lands: Option<([i64; 3], crate::compiler::check::statics::Name)>,
    /// A block target's outline, each box in thousandths of a block
    /// (spec-0150 §2.1: `target.outline`, what the click meets). Read by no
    /// premise and by no trial.
    pub outline: Vec<([i64; 3], [i64; 3])>,
    /// Whether the leaf a `use-block` presses stands open when the press is
    /// made, for a block a hand opens
    /// ([`delvewright_dsl::blockshape::hand_leaf_open`]): the exported
    /// `target.open`. Read by no premise.
    pub leaf: Option<bool>,
    /// The leaves the play presses that the walk to this step opens on its
    /// way, one cell each, because no way round them reaches it: the exported
    /// `opens`. Empty for every step reached without it. Read by the trial,
    /// which begins the step with them open.
    pub opens: Vec<[i32; 3]>,
    /// A body target's entity type and its box where it stands, the box in
    /// thousandths of a block (spec-0150 §3: `target.kind`, `at`, `box`).
    /// Read by no premise and by no trial.
    pub body: Option<(String, [i64; 3], [i64; 3])>,
    /// A `go` made aboard: the medium cells ridden, the start first
    /// (spec-0150 §3: `medium`). Read by no premise and by no trial.
    pub medium: Vec<[i32; 3]>,
}

impl Resolved {
    /// **The input a step written as `kind` is made as.** A `use-block` on
    /// the block a press boxes lands on the press's click box, which is a body
    /// ([`crate::compiler::click::own_box`]), so the export and the trial both
    /// make it as a use on that body. Every other step is made as written.
    pub fn made_as(&self, kind: delvewright_dsl::StepKind) -> delvewright_dsl::StepKind {
        use delvewright_dsl::StepKind;
        match (kind, &self.target) {
            (StepKind::UseBlock, Some(Aimed::Body(_))) => StepKind::UseBody,
            _ => kind,
        }
    }
}

/// **One performance of a play, proven** (spec-0147 §5): on which path, in
/// front of which step, each of its steps resolved, where the party goes on
/// from, and what the proofs counted.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Performance {
    /// The path's slug: `critical-path` or `world-<k>`.
    pub path: String,
    /// The index of the walked step the play is performed in front of — the
    /// `when` step it is for.
    pub at: usize,
    /// The play.
    pub play: String,
    /// What waits on it there: `obj/…` or `trigger/…`.
    pub owed: crate::compiler::flow::Owed,
    /// Each step, resolved.
    pub steps: Vec<Resolved>,
    /// Where the party stands once the play's last step is made.
    pub transport: [i32; 3],
    /// Legs proven: the leg into each stance, ridden ones included, and the
    /// leg out to the step it is for.
    pub legs: usize,
    /// Clicks proven: each use and blow on a target, and each boarding.
    pub clicks: usize,
    /// Windows opened: acts passed through an answer box aside.
    pub windows: usize,
}

/// **The walked step each paid play debt of a path is performed in front
/// of** (spec-0147 §9): a `when` objective's own `when` step, and the `when`
/// step of a `when` trigger the path performs — the k-th debt of a trigger at
/// its k-th `when` step. `Err` names a debt with no such step, which is the
/// path builder's fault.
pub fn slots(
    steps: &[crate::compiler::plan::Step],
    debts: &crate::compiler::flow::PlayDebts,
) -> Result<Vec<(usize, crate::compiler::flow::PlayDebt)>, String> {
    use crate::compiler::flow::Owed;
    use crate::compiler::plan::{Step, WhenOf};
    let mut taken: BTreeSet<usize> = BTreeSet::new();
    let mut out = Vec::new();
    for d in &debts.paid {
        let at = steps.iter().enumerate().position(|(i, s)| {
            !taken.contains(&i)
                && match (s, &d.owed) {
                    (
                        Step::When {
                            of: WhenOf::Objective(o),
                            ..
                        },
                        Owed::Objective(w),
                    ) => o == w,
                    (
                        Step::When {
                            of: WhenOf::Trigger(t),
                            ..
                        },
                        Owed::Trigger(w),
                    ) => t == w,
                    _ => false,
                }
        });
        let Some(at) = at else {
            return Err(format!(
                "play `{}` is performed for {}, and the exported path holds no `when` step for it",
                d.play,
                d.owed.words()
            ));
        };
        taken.insert(at);
        out.push((at, d.clone()));
    }
    out.sort_by_key(|(at, _)| *at);
    Ok(out)
}
