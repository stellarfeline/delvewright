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
    /// A function of the engine's own (bare), run as the body: a trigger's
    /// bundle, a mock's act, an expiry, a play's grant.
    Function(String),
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

/// **The flags the dialogue option that completes `objective` sets**, on
/// the NPC whose option it is: what a path that takes the option sets in
/// front of its talk. Empty when no option completes it, or none sets one.
pub fn option_flags_completing<'p>(plan: &'p Plan, objective: &str) -> &'p [String] {
    plan.npcs
        .iter()
        .flat_map(|n| &n.options)
        .find(|o| o.completes.iter().any(|c| c == objective))
        .map_or(&[], |o| o.sets_flags.as_slice())
}

/// **A play performed earlier on the same path, as the establishment
/// applies it**: its grant's function (bare) and the `give` argument of each
/// `yields` its steps state, in step order — what the harness applies when
/// it grants a play whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Granted {
    /// The grant's function, bare.
    pub function: String,
    /// Each `yields`, as `give` takes it.
    pub gives: Vec<String>,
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
    let mut out = Vec::new();
    for (i, s) in steps.iter().take(at).enumerate() {
        if let Some(g) = granted.get(&i) {
            out.push(Drive::Function(g.function.clone()));
            out.extend(g.gives.iter().cloned().map(Drive::Give));
            continue;
        }
        match s {
            Step::SelectClass { class_id, .. } => {
                if let Some(cl) = plan.classes.iter().find(|c| &c.class_id == class_id) {
                    out.push(Drive::Class(format!("class_apply_{}", cl.safe)));
                }
            }
            Step::TalkTo {
                objective_id: Some(o),
                ..
            } => out.push(Drive::Objective {
                id: o.clone(),
                flags: option_flags_completing(plan, o).to_vec(),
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
                    WhenOf::Trigger(t) => Drive::Function(format!("when_{}", safe_local(t))),
                });
            }
            Step::Trigger { trigger_id, .. } | Step::Wipe { trigger_id, .. } => {
                out.push(Drive::Function(format!("trig_{}", safe_local(trigger_id))));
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
    }
    out
}

/// **Every authored bundle the establishment of `steps[..at]` fires**, over
/// the same steps [`drives_of_path`] drives: an objective's completion bundle
/// and, when it is its quest's last objective, the quest's `on_complete`; a
/// trigger's bundle, performed or granted (`crate::compiler::hold`'s
/// `completion_bundles`, the one answer to what a step's completion fires);
/// an expired objective's `on_expire`; a mock's act's bundle
/// ([`super::mock::mock_bundle`]). A granted earlier play applies the step it
/// stands on, so it fires that step's bundles. What the bundles schedule is
/// what the settle waits out (spec-0149 §3). A class's apply and a choice's
/// terms fire no authored bundle.
fn bundles_of_path<'c>(
    campaign: &'c Campaign,
    steps: &[Step],
    at: usize,
) -> Vec<&'c [QuestEffect]> {
    let mut out = Vec::new();
    for s in steps.iter().take(at) {
        out.extend(crate::compiler::hold::completion_bundles(campaign, s));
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
    }
    out
}

/// The margin a wait carries over the end of a scheduled chain — the one the
/// campaign mechanism test's ending rule uses.
const RUN_OUT_MARGIN_TICKS: u32 = 20;

/// **What the steps in front of `at` start that may still run there**: for
/// each, the ticks after it by which every bundle it fires has run out
/// (`settled`), with the margin; `(step, ticks)` in path order. A step that
/// starts nothing has no row, and neither has one a later step outlasts: the
/// later one ends after it however long the walk between them takes. The
/// trial of a play, whose establishment makes every step in one tick, waits
/// for the longest row; the bot, which walked them, for what is left of each.
pub fn run_out(
    campaign: &Campaign,
    steps: &[Step],
    at: usize,
    settled: &dyn Fn(&[QuestEffect]) -> u32,
) -> Vec<(usize, u32)> {
    let mut out: Vec<(usize, u32)> = Vec::new();
    for k in 0..at.min(steps.len()) {
        let tail = bundles_of_path(campaign, &steps[k..], 1)
            .into_iter()
            .map(settled)
            .max()
            .unwrap_or(0);
        if tail == 0 {
            continue;
        }
        let ticks = tail + RUN_OUT_MARGIN_TICKS;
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
