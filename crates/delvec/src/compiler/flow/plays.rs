//! **A play, to the flow model** (spec-0147 §4.2): an act the party performs,
//! with no bundle of its own. It sets no flag and writes no datum; what it
//! changes is what its `then` says — the condition a step waits on — and what
//! its steps' `yields` put in the party's hands.
//!
//! - **Its term.** A step that waits on a stated condition (a `when`
//!   objective at its own step, a `when` trigger the path performs as an act)
//!   reads one more required term ([`delvewright_dsl::stated_term`]); each
//!   play whose `then` is stated is a producer row of that term ([`rows`]),
//!   gated by its `given`'s flags read to act, so the fixpoint, the producer
//!   table's rows and every stance credit it where a play can be performed.
//! - **Where it is owed.** At the step itself the term is judged exactly
//!   ([`Flow::play_paying`]): the first play, in `plays[]` order, that names
//!   the condition and whose whole `given` holds in the state the walk holds
//!   there pays it. The replay's per-step test asks it of a `when` objective
//!   ([`super::Blocked::Unplayed`]); [`Flow::play_debts`] asks it of every
//!   step of a path that owes one, and records which play pays.
//!
//! Determinism (ADR-0006): every walk is over declaration order.

use std::collections::BTreeSet;

use delvewright_dsl::{Campaign, ConditionId, Objective, Play};

use super::{Datum, Flow, GatedFlag, Playthrough, ReplayState};

/// **The producer rows of a campaign's plays**: per play whose `then` names a
/// stated condition, the condition's term, required the flags its `given`
/// requires read to act — a condition the gate does not lean on among them,
/// read shut.
pub(super) fn rows(c: &Campaign) -> Vec<GatedFlag> {
    let conds = delvewright_dsl::Conditions::of(c);
    c.quests
        .content
        .plays
        .iter()
        .filter(|p| conds.is_stated(&p.then.condition))
        .map(|p| {
            let mut requires: Vec<String> = p
                .given
                .as_ref()
                .map(|g| {
                    g.gate()
                        .to_act(conds)
                        .requires_flags()
                        .iter()
                        .map(|f| f.as_str().to_string())
                        .collect()
                })
                .unwrap_or_default();
            requires.sort();
            requires.dedup();
            GatedFlag {
                flag: delvewright_dsl::stated_term(&p.then.condition)
                    .as_str()
                    .to_string(),
                requires,
                trigger: None,
                act: None,
                story_only: false,
                play: Some(p.id.as_str().to_string()),
            }
        })
        .collect()
}

/// What a step of a path waits on a stated condition for.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Owed {
    /// A `when` objective, by id: its own step.
    Objective(String),
    /// A `when` trigger the path performs in front of the step, by id.
    Trigger(String),
}

impl Owed {
    /// How a message names it.
    pub fn words(&self) -> String {
        match self {
            Owed::Objective(o) => format!("`when` objective `{o}`"),
            Owed::Trigger(t) => format!("`when` trigger `{t}`"),
        }
    }
}

/// One play a path performs (spec-0147 §4.2): in front of which step, for
/// what, over which condition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayDebt {
    /// Index into [`Playthrough::steps`] of the step it is performed in front
    /// of.
    pub step: usize,
    /// The play.
    pub play: String,
    /// The stated condition it leaves true.
    pub condition: String,
    /// What waits on it there.
    pub owed: Owed,
}

/// What [`Flow::play_debts`] answers for one path.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayDebts {
    /// Every play the path performs, in path order.
    pub paid: Vec<PlayDebt>,
    /// Every step owed a play that no play performable there pays, as
    /// `(step index, sentence)`, for a `when` trigger the path performs:
    /// `DW0204` on the path. (A `when` objective's is the replay's own,
    /// [`super::Blocked::Unplayed`].)
    pub unpaid: Vec<(usize, String)>,
}

/// One item a play's step names, and the supply that answered it
/// (spec-0147 §5.4).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ItemSupply {
    /// The play's step, from 0.
    pub step: usize,
    /// The field the item is written in: `with` or `item`.
    #[serde(deserialize_with = "crate::compiler::check::statics::str")]
    pub field: crate::compiler::check::statics::Name,
    /// The item, namespaced.
    pub item: String,
    /// The kind of supply, as the binding line counts it: `kit`,
    /// `collect`, `drop`, `give-item` or `yields`.
    #[serde(deserialize_with = "crate::compiler::check::statics::str")]
    pub source: crate::compiler::check::statics::Name,
    /// The supply, in words: a kit, a `collect`, a wave's drop, a
    /// `give-item` at its pointer, a `yields` at its step.
    pub from: String,
}

/// The items one play a path performs reads, each with its supply.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PlaySupply {
    /// Index into [`Playthrough::steps`] of the step it is performed in front
    /// of.
    pub step: usize,
    /// The play.
    pub play: String,
    /// Every item its steps name that a supply answered, in step order.
    pub items: Vec<ItemSupply>,
}

/// What [`Flow::supply`] answers for one path.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Supply {
    /// Every item presented, or named by a play's step, that nothing on the
    /// path supplies, as `(step index, sentence)`: `DW0204` on the path.
    pub debts: Vec<(usize, String)>,
    /// Per play the path performs, in path order, the items it reads.
    pub plays: Vec<PlaySupply>,
}

impl Flow<'_> {
    /// The plays of the campaign whose `then` names `condition`, in `plays[]`
    /// order.
    fn plays_naming<'p>(&'p self, condition: &'p str) -> impl Iterator<Item = &'p Play> + 'p {
        self.c
            .quests
            .content
            .plays
            .iter()
            .filter(move |p| p.then.condition.as_str() == condition)
    }

    /// **Which play pays the stated condition `condition` at `st8`**: the
    /// first, in `plays[]` order, that names it and whose whole `given` —
    /// read to act, a condition it does not lean on shut — holds there.
    /// `Err` with the words that name each play that names it and the first
    /// term of its `given` that does not hold.
    pub(super) fn play_paying(&self, condition: &str, st8: &ReplayState) -> Result<String, String> {
        let mut why: Vec<String> = Vec::new();
        for p in self.plays_naming(condition) {
            match self.given_fails(p, st8) {
                None => return Ok(p.id.as_str().to_string()),
                Some(term) => why.push(format!("play `{}`'s `given` {term}", p.id)),
            }
        }
        Err(if why.is_empty() {
            "no play names it".to_string()
        } else {
            why.join("; ")
        })
    }

    /// The first term of play `p`'s `given` that does not hold at `st8`, in
    /// words, or `None` when the whole gate holds. A comparison on a datum
    /// no ordered walk can date is not refused, as the replay refuses no
    /// comparison against one.
    fn given_fails(&self, p: &Play, st8: &ReplayState) -> Option<String> {
        let g = p.given.as_ref()?;
        let conds = delvewright_dsl::Conditions::of(self.c);
        let l = g.gate().to_act(conds);
        for f in l.requires_flags() {
            if st8.flags.contains(f.as_str()) {
                continue;
            }
            if let Some(r) = l
                .shut_by()
                .iter()
                .find(|id| id.as_str() == f.as_str())
                .and_then(|id| conds.get(id))
            {
                return Some(format!(
                    "requires {}, which a gate does not lean on: it is read shut",
                    r.cause()
                ));
            }
            return Some(format!(
                "requires `{f}`, which is not set at this point of the path"
            ));
        }
        if let Some(f) = l
            .forbids_flags()
            .iter()
            .find(|f| st8.flags.contains(f.as_str()))
        {
            return Some(format!(
                "forbids `{f}`, which is already set at this point of the path"
            ));
        }
        for cmp in l.requires_state() {
            if let Some(Datum::Known(v)) = st8.state.get(cmp.state.as_str())
                && !i32::try_from(*v).is_ok_and(|v| cmp.holds(v))
            {
                return Some(format!(
                    "requires `{}` {} {}, and the path holds {v} there",
                    cmp.state,
                    cmp.op.token(),
                    cmp.value
                ));
            }
        }
        None
    }

    /// **What the `given` of every play naming `condition` reads** — the
    /// flags required and forbidden and the data compared: what can move
    /// whether the step waiting on it is legal
    /// ([`Self::step_legality_reads`]).
    pub(super) fn play_reads(
        &self,
        condition: &str,
    ) -> (BTreeSet<String>, BTreeSet<String>, BTreeSet<String>) {
        let conds = delvewright_dsl::Conditions::of(self.c);
        let mut requires = BTreeSet::new();
        let mut forbids = BTreeSet::new();
        let mut data = BTreeSet::new();
        for p in self.plays_naming(condition) {
            if let Some(g) = &p.given {
                let l = g.gate().to_act(conds);
                requires.extend(l.requires_flags().iter().map(|f| f.as_str().to_string()));
                forbids.extend(l.forbids_flags().iter().map(|f| f.as_str().to_string()));
                data.extend(
                    l.requires_state()
                        .iter()
                        .map(|c| c.state.as_str().to_string()),
                );
            }
        }
        (requires, forbids, data)
    }

    /// The stated condition trigger `id` watches, when it is a `when` over
    /// one.
    fn trigger_stated(&self, id: &str) -> Option<&ConditionId> {
        let conds = delvewright_dsl::Conditions::of(self.c);
        self.c
            .quests
            .content
            .triggers
            .iter()
            .find(|t| t.id.as_str() == id)
            .and_then(|t| t.on.when_condition())
            .filter(|cid| conds.is_stated(cid))
    }

    /// **The plays path `p` performs, and the debts no play pays**
    /// (spec-0147 §4.2): in front of each step that waits on a stated
    /// condition — a `when` objective at its own step, a `when` trigger the
    /// path performs there to pay a flag ([`Self::act_debts`]) or as a
    /// story world's entry deed — the first play, in `plays[]` order, that
    /// names the condition and is performable in the state the walk holds
    /// there. A step the story settles (failed, expired) waits on nothing.
    pub fn play_debts(&self, p: &Playthrough) -> PlayDebts {
        let conds = delvewright_dsl::Conditions::of(self.c);
        let mut out = PlayDebts::default();
        if self.c.quests.content.plays.is_empty() {
            return out;
        }
        let debts = self.act_debts(p);
        let mut w = self.walk_for(p);
        for (i, step) in p.steps.iter().enumerate() {
            let ahead = w.with_due_deeds(step);
            let mut triggers: Vec<String> = debts
                .iter()
                .filter(|d| d.step == i)
                .map(|d| d.act.clone())
                .collect();
            if let Some(ctx) = &p.story {
                for a in ctx.deeds_before(&step.objective) {
                    if !triggers.iter().any(|t| t == a) {
                        triggers.push(a.to_string());
                    }
                }
            }
            for t in triggers {
                let Some(cid) = self.trigger_stated(&t) else {
                    continue;
                };
                let owed = Owed::Trigger(t);
                match self.play_paying(cid.as_str(), &w.st) {
                    Ok(play) => out.paid.push(PlayDebt {
                        step: i,
                        play,
                        condition: cid.as_str().to_string(),
                        owed,
                    }),
                    Err(why) => out.unpaid.push((
                        i,
                        format!(
                            "in front of step {} (`{}`), the path performs {}, which waits on \
                             `{cid}`, a condition only a play states, and no play that names it \
                             can be performed there: {why}",
                            i + 1,
                            step.objective,
                            owed.words()
                        ),
                    )),
                }
            }
            let settled =
                w.st.failed.contains(&step.objective) || w.st.expired.contains(&step.objective);
            if !settled
                && let Some(condition) = self
                    .objective(&step.objective)
                    .and_then(Objective::when_condition)
                && conds.is_stated(condition)
                && let Ok(play) = self.play_paying(condition.as_str(), &ahead.st)
            {
                out.paid.push(PlayDebt {
                    step: i,
                    play,
                    condition: condition.as_str().to_string(),
                    owed: Owed::Objective(step.objective.clone()),
                });
            }
            w.take(step);
        }
        out
    }
}
