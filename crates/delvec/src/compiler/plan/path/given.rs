//! **What a timeline still has to give when a step begins** (spec-0150 §3).
//!
//! The path is a sequence of steps, and what a step's own act starts may give
//! a flag or move a datum seconds later: a cask that slips six seconds after
//! the heave, a word spoken at the end of a scene. The flow model credits both
//! at the step that starts them, so a step that reads one may begin before it
//! is there, and an act made then is an act at a shut gate.
//!
//! [`Late::of`] finds the writes a path's steps make later than their own
//! tick; [`Late::given`] answers, for one step, the terms of its gate one of
//! them gives. The export writes those as the step's `given`, which the bot
//! waits for before its first input — for the main path and for every story
//! world's alike, both written by the one `emit::manifest::critical_path_json`.

use super::*;
use crate::compiler::plan::ActTerms;
use delvewright_dsl::gate::Gate;

/// **The flags and data a path's steps write later than their own tick**: per
/// flag or datum, the steps that start such a write.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Late {
    flags: BTreeMap<String, BTreeSet<usize>>,
    data: BTreeMap<String, BTreeSet<usize>>,
}

impl Late {
    /// Every write of a flag or a datum on the path `firing` dates whose line
    /// runs after the tick its step fires in ([`Turn::waits`]), or in the
    /// bundle of a consequence, which the server's own poll starts.
    pub(crate) fn of(campaign: &Campaign, firing: &PathFiring) -> Late {
        let mut out = Late::default();
        for_each_gate_effect(campaign, &mut |site, e| {
            let consequence = matches!(&site.root, EffectRoot::Trigger(t)
                if firing.consequences.contains_key(t.id.as_str()));
            if !site.turn.waits() && !consequence {
                return;
            }
            let into = match (e.set_flag(), e.writes_state()) {
                (Some(f), _) => out.flags.entry(f.as_str().to_string()).or_default(),
                (None, Some((d, _))) => out.data.entry(d.as_str().to_string()).or_default(),
                (None, None) => return,
            };
            into.extend(
                firings_of(site, firing)
                    .into_iter()
                    .filter(|(_, fires)| *fires)
                    .map(|(step, _)| step),
            );
        });
        out
    }

    /// The terms of the gates step `i` of the path needs open that a write an
    /// earlier step starts gives after that step's own tick, each once, in the
    /// gates' order: the step's objective's and the option it takes', or its
    /// trigger's and those of the lines its press fires. A condition the
    /// gate leans on is read through to its flags and data ([`ActTerms::of`]).
    pub(crate) fn given(
        &self,
        campaign: &Campaign,
        firing: &PathFiring,
        i: usize,
        step: &Step,
    ) -> Vec<GateTerm> {
        if self.flags.is_empty() && self.data.is_empty() {
            return Vec::new();
        }
        let mut out: Vec<GateTerm> = Vec::new();
        let earlier = |m: &BTreeMap<String, BTreeSet<usize>>, id: &str| {
            m.get(id).is_some_and(|at| at.iter().any(|&s| s < i))
        };
        let mut read = |gate: Gate<'_>| {
            let terms = ActTerms::of(campaign, gate);
            let flags = terms
                .requires_flags
                .iter()
                .filter(|f| earlier(&self.flags, f))
                .map(|f| flag_term(f, false));
            let late: Vec<delvewright_dsl::StateCompare> = terms
                .requires_state
                .iter()
                .filter(|c| earlier(&self.data, c.state.as_str()))
                .cloned()
                .collect();
            for t in flags.chain(state_terms_of(campaign, &late)) {
                if !out.contains(&t) {
                    out.push(t);
                }
            }
        };
        if let Some(id) = step.objective() {
            let quests = campaign.quests.content.quests.iter();
            if let Some(o) = quests
                .flat_map(|q| &q.objectives)
                .find(|o| o.id().as_str() == id)
            {
                read(o.gate());
            }
            if let Some((npc, n)) = firing.talk_taken.get(id)
                && let Some((_, o)) = crate::compiler::branch::option_at(campaign, npc, *n)
            {
                read(o.gate());
            }
        } else if let Some(t) = step.trigger().and_then(|id| {
            let triggers = campaign.quests.content.triggers.iter();
            triggers.into_iter().find(|t| t.id.as_str() == id)
        }) {
            read(t.gate());
            for_each_gate_effect(campaign, &mut |site, e| {
                let its = matches!(&site.root, EffectRoot::Trigger(x) if x.id == t.id);
                if its && firings_of(site, firing).contains(&(i, true)) {
                    read(e.gate());
                }
            });
        }
        out
    }
}

/// **What the exported steps say of the writes a timeline gives them**: the
/// `perform` steps that wait, the terms they wait for, and the steps of a kind
/// with no `given` that need one, by name.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Binding {
    /// Verb `perform` steps with a term to wait for.
    pub steps: usize,
    /// The terms they carry.
    pub terms: usize,
    /// Steps that are no `perform` step and read a late write, each with its
    /// path and the scores it reads.
    pub unstated: Vec<String>,
}

impl Binding {
    /// Fold another path's counts in.
    pub fn add(&mut self, o: &Binding) {
        self.steps += o.steps;
        self.terms += o.terms;
        self.unstated.extend(o.unstated.iter().cloned());
    }

    /// **The `given binding:` line** `delvec build` prints, zeroes included.
    pub fn line(&self) -> String {
        format!(
            "given binding (spec-0150 §3): {} verb step(s) wait for {} term(s) a timeline an \
             earlier step starts still has to give; {} talk, fight or other step(s) with no \
             `given` need one{}",
            self.steps,
            self.terms,
            self.unstated.len(),
            if self.unstated.is_empty() {
                String::new()
            } else {
                format!(": {}", self.unstated.join("; "))
            },
        )
    }
}
