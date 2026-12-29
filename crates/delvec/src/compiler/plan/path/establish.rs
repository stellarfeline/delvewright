//! **The story state in front of a step, put on a fresh server by the
//! engine's own functions** (spec-0149 §3, phase 2).
//!
//! A path is a sequence of what the party does; each thing it does has a
//! function of the engine's own that applies its result: a class's apply, an
//! objective's completion, a trigger's bundle, a mock's act, a play's grant.
//! [`establish`] is the one writer of those lines. The campaign mechanism
//! test drives a whole branch's path through it, and a play's trial drives
//! the prefix of the path in front of the play through it
//! ([`drives_of_path`]), so the two cannot drift apart.

use super::*;

/// **One thing a path does, as the establishment applies it.**
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Drive {
    /// The class the path selects: its apply function (bare), run as the
    /// body.
    Class(String),
    /// An objective's completion, run as the body, with the flags a
    /// branch-scripted dialogue option sets set in front of it.
    Objective {
        /// The `obj/<id>`.
        id: String,
        /// The `flag/<id>`s the option the path takes sets.
        flags: Vec<String>,
    },
    /// The scoreboard terms a story world's choice sets, each written to the
    /// value it holds once taken.
    Terms(Vec<GateTerm>),
    /// A function of the engine's own (bare), run as the body: a mock's act,
    /// an expiry, a play's grant of its objective.
    Function(String),
    /// A trigger's bundle, run as the body unless the game has already fired
    /// it: while a stage waits, the delve's own tick runs, and a trigger whose
    /// condition the story brought about fires there of itself.
    Trigger {
        /// The function (bare): `trig_<id>`, or `when_<id>`, which raises the
        /// latch its poll reads.
        function: String,
        /// The `execute` clause that holds until the game has fired it; none
        /// where nothing the game keeps tells a second firing from a first.
        unless_fired: Option<String>,
    },
    /// A stack handed to the body: `give`'s item argument and count.
    Give(String),
    /// A block a `when` step's row leaves set and standing (`stays`): the
    /// state the party's input leaves it in, laid by the line the condition
    /// drive lays it with ([`crate::compiler::entry::state_line`]), in front
    /// of the step's completion (spec-0148 §7.2).
    Set(EntrySet),
}

/// **The lines that apply `drives`, in order, as `sel`** (the body the
/// test drives with). The one writer of the establishment.
pub fn establish(ns: &str, sel: &str, drives: &[Drive]) -> Vec<String> {
    let mut out = Vec::new();
    for d in drives {
        match d {
            Drive::Class(f) | Drive::Function(f) => {
                out.push(format!("execute as {sel} run function {ns}:{f}"));
            }
            Drive::Trigger {
                function,
                unless_fired,
            } => {
                let clause = unless_fired
                    .as_ref()
                    .map_or(String::new(), |u| format!("{u} "));
                out.push(format!(
                    "execute as {sel} {clause}run function {ns}:{function}"
                ));
            }
            Drive::Objective { id, flags } => {
                for f in flags {
                    out.push(format!(
                        "scoreboard players set {PARTY} {} 1",
                        flag_score(f)
                    ));
                }
                out.push(format!(
                    "execute as {sel} run function {ns}:complete_o_{}",
                    safe_local(id)
                ));
            }
            Drive::Terms(terms) => {
                for t in terms {
                    out.push(format!(
                        "scoreboard players set {} {} {}",
                        t.holder(),
                        t.objective,
                        t.min.or(t.max).unwrap_or(1)
                    ));
                }
            }
            Drive::Give(arg) => out.push(format!("give {sel} {arg}")),
            Drive::Set(e) => out.push(crate::compiler::entry::state_line(
                e.cell,
                &e.block,
                &e.property,
                &e.value,
            )),
        }
    }
    out
}

/// **The flags the dialogue option a talk step takes sets**: the option of
/// `npc` that `command`, the step's own chat line, picks. An objective more
/// than one option completes has a path per option, and only the step says
/// which of them it is. Empty when the option sets none.
fn option_flags_taken<'p>(plan: &'p Plan, npc: &str, command: &str) -> &'p [String] {
    plan.npcs
        .iter()
        .filter(|p| p.npc_id == npc)
        .find_map(|p| {
            p.options
                .iter()
                .find(|o| command == format!("/trigger {} set {}", p.trigger_objective, o.n))
        })
        .map_or(&[], |o| o.sets_flags.as_slice())
}

/// **A play performed earlier on the same path, as the establishment
/// applies it**: its grant's function (bare) and the `give` argument of each
/// `yields` its steps state, in step order — what the harness applies when
/// it grants a play whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Granted {
    /// The grant's function, as the establishment drives it.
    pub drive: Drive,
    /// Each `yields`, as `give` takes it.
    pub gives: Vec<String>,
}

/// **The drive of a trigger's bundle**: `trig_<id>`, or a `when` trigger's
/// `when_<id>`, with the clause that tells whether the game has fired it
/// already. A `once` trigger keeps a sentinel; a repeatable `when` trigger a
/// latch that stands while its condition holds; any other repeatable trigger
/// keeps nothing, and a second firing is one the game itself allows.
pub fn trigger_drive(campaign: &Campaign, id: &str, when: bool) -> Drive {
    let quests = &campaign.quests.content;
    let safe = safe_local(id);
    let declared = quests
        .triggers
        .iter()
        .find(|t| t.id.as_str() == id)
        .cloned()
        .or_else(|| {
            quests
                .ambushes
                .iter()
                .map(|a| a.to_trigger(&quests.actors))
                .find(|t| t.id.as_str() == id)
        });
    let once = declared.as_ref().is_some_and(|t| t.once);
    let unless_fired = if once {
        Some(format!("unless score #trig_{safe} dw.sys matches 1"))
    } else if when {
        let party = declared
            .as_ref()
            .and_then(|t| t.on.when_condition())
            .is_none_or(|k| condition_is_party(campaign, k.as_str()));
        Some(if party {
            format!("unless score #wh_{safe} dw.sys matches 1")
        } else {
            format!("unless entity @s[tag={WHEN_TAG}{safe}]")
        })
    } else {
        None
    };
    Drive::Trigger {
        function: format!("{}_{safe}", if when { "when" } else { "trig" }),
        unless_fired,
    }
}

/// **The drives of `steps[..at]`** — everything the path does in front of
/// walked step `at`, the step a play is performed in front of. `granted`
/// holds the plays the path performs earlier, by the walked step each is
/// performed in front of: there the grant stands for the play and the step
/// it is for, which the grant completes.
pub fn drives_of_path(
    plan: &Plan,
    steps: &[Step],
    at: usize,
    granted: &BTreeMap<usize, Granted>,
) -> Vec<Drive> {
    steps
        .iter()
        .take(at)
        .enumerate()
        .flat_map(|(i, s)| drives_of_step(plan, s, granted.get(&i)))
        .collect()
}

/// The drives of one walked step, or of the grant that stands for it.
fn drives_of_step(plan: &Plan, s: &Step, granted: Option<&Granted>) -> Vec<Drive> {
    if let Some(g) = granted {
        return std::iter::once(g.drive.clone())
            .chain(g.gives.iter().cloned().map(Drive::Give))
            .collect();
    }
    let mut out = Vec::new();
    match s {
        Step::SelectClass { class_id, .. } => {
            if let Some(cl) = plan.classes.iter().find(|c| &c.class_id == class_id) {
                out.push(Drive::Class(format!("class_apply_{}", cl.safe)));
            }
        }
        Step::TalkTo {
            objective_id: Some(o),
            npc_id,
            command,
            ..
        } => out.push(Drive::Objective {
            id: o.clone(),
            flags: option_flags_taken(plan, npc_id, command).to_vec(),
        }),
        Step::TalkTo {
            objective_id: None,
            sets,
            ..
        } => out.push(Drive::Terms(sets.clone())),
        Step::Reach { objective_id, .. }
        | Step::Kill { objective_id, .. }
        | Step::Collect { objective_id, .. }
        | Step::Interact { objective_id, .. } => out.push(Drive::Objective {
            id: objective_id.clone(),
            flags: Vec::new(),
        }),
        Step::When { of, sets, .. } => {
            // What the party's inputs leave standing once the step is
            // done: a `stays` row's block, set by the act and never
            // reset. A `while` or `lapses` row's state has passed.
            out.extend(
                sets.iter()
                    .filter(|e| e.hold == delvewright_dsl::blockshape::Hold::Stays)
                    .cloned()
                    .map(Drive::Set),
            );
            out.push(match of {
                WhenOf::Objective(o) => Drive::Objective {
                    id: o.clone(),
                    flags: Vec::new(),
                },
                WhenOf::Trigger(t) => trigger_drive(plan.campaign, t, true),
            });
        }
        Step::Trigger { trigger_id, .. } | Step::Wipe { trigger_id, .. } => {
            out.push(trigger_drive(plan.campaign, trigger_id, false));
        }
        Step::Mock { function, .. } => out.push(Drive::Function(function.clone())),
        Step::Expire { objective_id, .. } => {
            out.push(Drive::Function(format!(
                "expire_o_{}",
                safe_local(objective_id)
            )));
        }
        Step::Loop { .. } | Step::Ride { .. } | Step::AssertComplete { .. } => {}
    }
    out
}

/// **One stretch of the establishment**: the drives made in one tick, and the
/// ticks waited after them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stage {
    /// The drives, in path order.
    pub drives: Vec<Drive>,
    /// The ticks waited before the next stretch, or before the play.
    pub wait: u32,
}

/// **The establishment of `steps[..at]`, step after step** (spec-0149 §3,
/// phases 2 and 3): what a step starts has run out before the next step is
/// made, as `stage_waits` says; the steps that start nothing share a tick.
/// The last stretch waits at least [`RUN_OUT_MARGIN_TICKS`].
pub fn stages(
    plan: &Plan,
    steps: &[Step],
    at: usize,
    granted: &BTreeMap<usize, Granted>,
    settled: &dyn Fn(&[QuestEffect]) -> u32,
) -> Vec<Stage> {
    let waits = stage_waits(plan.campaign, steps, at, settled);
    let mut out: Vec<Stage> = Vec::new();
    let mut open: Vec<Drive> = Vec::new();
    for (i, (s, wait)) in steps.iter().zip(waits).enumerate() {
        for mut d in drives_of_step(plan, s, granted.get(&i)) {
            // Between two firings in one tick no poll has lowered the latch
            // the first raised, so it says nothing of the second.
            if let Drive::Trigger {
                function: f,
                unless_fired,
            } = &mut d
                && open
                    .iter()
                    .any(|x| matches!(x, Drive::Trigger { function, .. } if function == f))
            {
                *unless_fired = None;
            }
            open.push(d);
        }
        if wait > 0 {
            out.push(Stage {
                drives: std::mem::take(&mut open),
                wait,
            });
        }
    }
    if !open.is_empty() || out.is_empty() {
        out.push(Stage {
            drives: open,
            wait: RUN_OUT_MARGIN_TICKS,
        });
    }
    out
}

/// **The ticks waited after each of `steps[..at]`**: until what the step
/// starts has run out, with the margin; 0 for a step that starts nothing.
///
/// A party acts on a limited objective inside its window, so what an earlier
/// step started may still run when it does. Where the waits from the step that
/// starts the clock to the step that completes the objective would outlast the
/// window, those steps are made in one tick, and what they started is waited
/// for after the objective is done. The wait in front of the play is never
/// among them.
fn stage_waits(
    campaign: &Campaign,
    steps: &[Step],
    at: usize,
    settled: &dyn Fn(&[QuestEffect]) -> u32,
) -> Vec<u32> {
    let steps = &steps[..at.min(steps.len())];
    let own = tails(campaign, steps, settled);
    let windows = clock_windows(campaign, steps);
    let mut together = vec![false; steps.len()];
    loop {
        let mut left = 0;
        let waits: Vec<u32> = own
            .iter()
            .zip(&together)
            .map(|(&t, &held)| {
                left = left.max(t);
                if held { 0 } else { std::mem::take(&mut left) }
            })
            .collect();
        let over = windows.iter().find(|(from, to, ticks)| {
            waits[*from..*to].iter().sum::<u32>() + RUN_OUT_MARGIN_TICKS > *ticks
                && together[*from..*to].contains(&false)
        });
        match over {
            Some((from, to, _)) => together[*from..*to].fill(true),
            None => return waits,
        }
    }
}

/// **The window of each limited objective `steps` complete**: `(from, to,
/// ticks)`, the waits after `steps[from..to]` falling while its clock runs.
/// The clock starts no earlier than the last step that settles what the
/// starting objective comes `after`; a quest's own start, and a quorum, are
/// read as the first step, which only makes a window longer.
fn clock_windows(campaign: &Campaign, steps: &[Step]) -> Vec<(usize, usize, u32)> {
    use delvewright_dsl::LimitFrom;
    let objective = |id: &str| {
        campaign
            .quests
            .content
            .quests
            .iter()
            .flat_map(|q| &q.objectives)
            .find(|o| o.id().as_str() == id)
    };
    let settles = |s: &Step, id: &str| {
        s.objective() == Some(id)
            || matches!(s, Step::Expire { objective_id, .. } if objective_id == id)
    };
    steps
        .iter()
        .enumerate()
        .filter_map(|(to, s)| {
            let o = objective(s.objective()?)?;
            let limit = o.limit()?;
            let start = match &limit.from {
                LimitFrom::Activation => Some(o),
                LimitFrom::Objective(id) => objective(id.as_str()),
                LimitFrom::QuestStart => None,
            };
            let from = start
                .into_iter()
                .flat_map(|o| o.after_required())
                .filter_map(|p| steps[..to].iter().rposition(|s| settles(s, p.as_str())))
                .max()
                .unwrap_or(0);
            Some((from, to, limit.ticks))
        })
        .collect()
}

/// **How long what each of `steps` starts runs on**, with the margin, in path
/// order; 0 for a step that starts nothing.
fn tails(campaign: &Campaign, steps: &[Step], settled: &dyn Fn(&[QuestEffect]) -> u32) -> Vec<u32> {
    steps
        .iter()
        .map(|s| {
            let tail = bundles_of_step(campaign, s)
                .into_iter()
                .map(settled)
                .max()
                .unwrap_or(0);
            if tail == 0 {
                0
            } else {
                tail + RUN_OUT_MARGIN_TICKS
            }
        })
        .collect()
}

/// **Every authored bundle one step of the path fires**, over the same steps
/// [`drives_of_path`] drives: an objective's completion bundle and, when it is
/// its quest's last objective, the quest's `on_complete`; a trigger's bundle,
/// performed or granted (`crate::compiler::hold`'s `completion_bundles`, the
/// one answer to what a step's completion fires); an expired objective's
/// `on_expire`; a mock's act's bundle ([`super::mock::mock_bundle`]). A
/// granted earlier play applies the step it stands on, so it fires that step's
/// bundles. What the bundles schedule is what the establishment waits out
/// (spec-0149 §3). A class's apply and a choice's terms fire no authored
/// bundle.
fn bundles_of_step<'c>(campaign: &'c Campaign, s: &Step) -> Vec<&'c [QuestEffect]> {
    let mut out = crate::compiler::hold::completion_bundles(campaign, s);
    match s {
        Step::Expire { objective_id, .. } => out.extend(
            campaign
                .quests
                .content
                .quests
                .iter()
                .flat_map(|q| &q.objectives)
                .filter(|o| o.id().as_str() == objective_id)
                .filter_map(|o| o.limit())
                .map(|l| l.on_expire()),
        ),
        Step::Mock { act, kind, .. } => out.push(super::mock::mock_bundle(campaign, kind, act)),
        _ => {}
    }
    out
}

/// The margin a wait carries over the end of a scheduled chain — the one the
/// campaign mechanism test's ending rule uses.
pub const RUN_OUT_MARGIN_TICKS: u32 = 20;

/// **What the steps in front of `at` start that may still run there**: for
/// each, the ticks after it by which every bundle it fires has run out
/// (`settled`), with the margin; `(step, ticks)` in path order. A step that
/// starts nothing has no row, and neither has one a later step outlasts: the
/// later one ends after it however long the walk between them takes. The bot,
/// which walked the steps, waits for what is left of each; the trial of a play
/// makes them itself, and waits after each ([`stages`]).
pub fn run_out(
    campaign: &Campaign,
    steps: &[Step],
    at: usize,
    settled: &dyn Fn(&[QuestEffect]) -> u32,
) -> Vec<(usize, u32)> {
    let mut out: Vec<(usize, u32)> = Vec::new();
    for (k, ticks) in tails(campaign, &steps[..at.min(steps.len())], settled)
        .into_iter()
        .enumerate()
        .filter(|(_, t)| *t > 0)
    {
        out.retain(|(_, t)| *t > ticks);
        out.push((k, ticks));
    }
    out
}

/// The `obj/<id>`s `drives` complete, in order.
pub fn completed_objectives(drives: &[Drive]) -> Vec<&str> {
    drives
        .iter()
        .filter_map(|d| match d {
            Drive::Objective { id, .. } => Some(id.as_str()),
            _ => None,
        })
        .collect()
}
