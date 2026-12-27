//! **What a `when` step's condition asks to fall** (spec-0145 §5.2): the
//! waves whose bodies the bot strikes while the step waits, derived from the
//! condition's own terms and from nothing the author states twice.
//!
//! * A term that bounds a counted datum from above, where the datum counts a
//!   wave (or a kind a wave seats), is met by that wave's bodies falling.
//! * A term on any other datum or flag is followed to what writes it: a `when`
//!   trigger whose own condition asks for a fall, or the wave's `on_kill`.
//!
//! **The harness changes nothing the condition reads.** It strikes the bodies;
//! the campaign's triggers write what they write. So a row states two things
//! beside its wave: `settles`, the terms this fall is for — the blow is struck
//! only while none of them holds — and `after`, the terms that must hold
//! before it: a term whose own producer needs the body standing
//! ([`Reader::needs_standing`]) is lost for good to an early blow, and an
//! `on_kill` line pays only under its own gate.

use super::super::*;
use delvewright_dsl::{
    Campaign, CensusOf, ClauseAtom, CompareOp, ConditionId, Conditions, EffectRootOwner, FlagId,
    QuestEffect, StateCompare, StateWrite, TriggerOn, Verb,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// One wave a `when` step's condition asks to fall.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepFight {
    /// `wave/<id>`.
    pub wave: String,
    /// The terms the fall is for, the step's own first. The blow is struck
    /// only while none holds.
    pub settles: Vec<GateTerm>,
    /// The terms that hold before a body may be struck.
    pub after: Vec<GateTerm>,
}

/// One term of a condition or a gate.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Term {
    Flag(String, bool),
    State(StateCompare),
}

impl Term {
    fn key(&self) -> String {
        match self {
            Term::Flag(f, set) => format!("{f} {set}"),
            Term::State(c) => format!("{} {:?} {}", c.state, c.op, c.value),
        }
    }

    /// The term as a reader of the report knows it.
    fn words(&self) -> String {
        match self {
            Term::Flag(f, true) => format!("`{f}` set"),
            Term::Flag(f, false) => format!("`{f}` not set"),
            Term::State(c) => {
                let op = match c.op {
                    CompareOp::Equals => "at",
                    CompareOp::NotEquals => "at other than",
                    CompareOp::AtLeast => "at least",
                    CompareOp::AtMost => "at most",
                };
                format!("`{}` {op} {}", c.state, c.value)
            }
        }
    }
}

/// What makes a bundle play.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Fires {
    /// A `when` trigger: by itself, once its terms hold.
    When,
    /// A trigger somebody acts on, or the party's fall.
    Act(String),
    /// A credited kill of a body of the wave.
    Fall(String),
    /// An objective's completion.
    Objective(String),
    /// Anything else.
    Other,
}

/// One line that writes a flag or a datum, with every term over it.
struct Producer {
    write: Write,
    terms: Vec<Term>,
    fires: Fires,
}

enum Write {
    Flag(String),
    State(String, StateWrite),
}

/// The campaign's producers, read once for every `when` step of a build.
pub struct Reader<'a> {
    campaign: &'a Campaign,
    producers: Vec<Producer>,
}

/// The terms of a gate as a thing that acts reads them.
fn gate_terms(c: &Campaign, gate: delvewright_dsl::Gate<'_>) -> Vec<Term> {
    let w = gate.written();
    let mut out: Vec<Term> = Vec::new();
    let flags = |fs: &[FlagId], set: bool, out: &mut Vec<Term>| {
        out.extend(fs.iter().map(|f| Term::Flag(f.as_str().to_string(), set)));
    };
    flags(w.requires_flags, true, &mut out);
    flags(w.forbids_flags, false, &mut out);
    out.extend(w.requires_state.iter().cloned().map(Term::State));
    for id in w.requires_conditions {
        out.extend(condition_terms(c, id).0);
    }
    out
}

/// The `story` terms of a condition, and whether it holds a clause the engine
/// reads as no term.
fn condition_terms(c: &Campaign, id: &ConditionId) -> (Vec<Term>, bool) {
    let mut out = Vec::new();
    let mut unread = false;
    let Some(read) = Conditions::of(c).get(id) else {
        return (out, true);
    };
    for (_, atom) in &read.clauses {
        let lowered = match atom {
            ClauseAtom::Story {
                var,
                unless,
                min,
                max,
            } => delvewright_dsl::lower_story(var, *unless, *min, *max).ok(),
            _ => None,
        };
        match lowered {
            Some(t) => {
                out.extend(
                    t.requires_flags
                        .iter()
                        .map(|f| Term::Flag(f.as_str().to_string(), true)),
                );
                out.extend(
                    t.forbids_flags
                        .iter()
                        .map(|f| Term::Flag(f.as_str().to_string(), false)),
                );
                out.extend(t.requires_state.into_iter().map(Term::State));
            }
            None => unread = true,
        }
    }
    (out, unread)
}

impl<'a> Reader<'a> {
    /// Read every line of the campaign that writes a flag or a datum.
    pub fn of(campaign: &'a Campaign) -> Self {
        fn walk(
            c: &Campaign,
            list: &[QuestEffect],
            above: &mut Vec<Term>,
            fires: &Fires,
            out: &mut Vec<Producer>,
        ) {
            for e in list {
                let depth = above.len();
                above.extend(gate_terms(c, e.gate()));
                let write = match &e.verb {
                    Verb::SetFlag { flag, .. } => Some(Write::Flag(flag.as_str().to_string())),
                    _ => e
                        .writes_state()
                        .map(|(s, w)| Write::State(s.as_str().to_string(), w)),
                };
                if let Some(write) = write {
                    out.push(Producer {
                        write,
                        terms: above.clone(),
                        fires: fires.clone(),
                    });
                }
                // A bundle that waits for a death or a rest is no part of what
                // this one writes.
                if !matches!(
                    e.verb,
                    Verb::SetCheckpoint { .. } | Verb::Bonfire { .. } | Verb::BeginStealth { .. }
                ) {
                    for nested in e.nested_effect_lists() {
                        walk(c, nested, above, fires, out);
                    }
                }
                above.truncate(depth);
            }
        }
        let mut producers = Vec::new();
        delvewright_dsl::for_each_effect_root(campaign, &mut |site, list| {
            let (mut above, fires) = match &site.owner {
                EffectRootOwner::Trigger(t) => {
                    let mut terms = gate_terms(campaign, t.gate());
                    if let Some(id) = t.on.when_condition() {
                        terms.extend(condition_terms(campaign, id).0);
                        (terms, Fires::When)
                    } else if matches!(t.on, TriggerOn::Approach { .. } | TriggerOn::Step) {
                        // The party's own walk may fire it.
                        (terms, Fires::Other)
                    } else {
                        (terms, Fires::Act(t.id.as_str().to_string()))
                    }
                }
                EffectRootOwner::OnKill(delvewright_dsl::Fight::Wave(w)) => {
                    (Vec::new(), Fires::Fall(w.id.as_str().to_string()))
                }
                EffectRootOwner::ObjectiveComplete { objective, .. } => {
                    (Vec::new(), Fires::Objective((*objective).to_string()))
                }
                _ => (Vec::new(), Fires::Other),
            };
            walk(campaign, list, &mut above, &fires, &mut producers);
        });
        // The producers that are no effect list: an option of a dialogue the
        // party may choose, what a disarm raises, and the moves a loop counts.
        let mut raised: Vec<&str> = Vec::new();
        for d in &campaign.dialogue.content.dialogues {
            for o in d.nodes.iter().flat_map(|n| &n.options) {
                for e in &o.effects {
                    if let delvewright_dsl::DialogueEffect::SetFlag { flag } = e {
                        raised.push(flag.as_str());
                    }
                }
            }
        }
        let q = &campaign.quests.content;
        raised.extend(
            q.traps
                .iter()
                .filter_map(|t| t.disarm.as_ref())
                .map(|d| d.sets_flag.as_str()),
        );
        raised.extend(
            q.timed_gates
                .iter()
                .filter_map(|g| g.disarm.as_ref())
                .map(|d| d.sets_flag.as_str()),
        );
        producers.extend(raised.into_iter().map(|f| Producer {
            write: Write::Flag(f.to_string()),
            terms: Vec::new(),
            fires: Fires::Other,
        }));
        producers.extend(
            q.loops
                .iter()
                .filter_map(|l| l.counts.as_ref())
                .map(|s| Producer {
                    write: Write::State(s.as_str().to_string(), StateWrite::Add(1)),
                    terms: Vec::new(),
                    fires: Fires::Other,
                }),
        );
        Reader {
            campaign,
            producers,
        }
    }

    /// The producers that can bring `t` about.
    fn producers_of<'s>(&'s self, t: &'s Term) -> impl Iterator<Item = &'s Producer> + 's {
        self.producers.iter().filter(move |p| match (&p.write, t) {
            (Write::Flag(f), Term::Flag(g, true)) => f == g,
            (Write::State(s, w), Term::State(c)) if s == c.state.as_str() => match w {
                StateWrite::Set(v) => c.holds(*v),
                StateWrite::Clear => c.holds(self.initial(s)),
                StateWrite::Add(n) => match c.op {
                    CompareOp::AtLeast => *n > 0,
                    CompareOp::AtMost => *n < 0,
                    CompareOp::Equals | CompareOp::NotEquals => *n != 0,
                },
            },
            _ => false,
        })
    }

    fn initial(&self, state: &str) -> i32 {
        self.campaign
            .quests
            .content
            .state_decl(state)
            .map_or(0, |d| d.initial)
    }

    /// The census a term's datum is written by, when it is a counted one.
    fn census_of<'t>(&self, t: &'t Term) -> Option<(&'a CensusOf, &'t StateCompare)> {
        let Term::State(c) = t else { return None };
        self.campaign
            .quests
            .content
            .state_decl(c.state.as_str())
            .and_then(|d| d.counts.as_ref())
            .map(|k| (&k.of, c))
    }

    /// The waves whose bodies a census counts.
    fn waves_of(&self, of: &CensusOf) -> Vec<String> {
        match of {
            CensusOf::Wave(w) => vec![w.as_str().to_string()],
            CensusOf::Kind(k) => self
                .campaign
                .quests
                .content
                .waves
                .iter()
                .filter(|w| w.mobs.iter().any(|m| m.entity == *k))
                .map(|w| w.id.as_str().to_string())
                .collect(),
            _ => Vec::new(),
        }
    }

    /// **Whether `t` is brought about only while a body of `wave` stands**:
    /// a producer of it reads a census of the wave from below, itself or
    /// through what it waits for.
    fn needs_standing(&self, t: &Term, wave: &str) -> bool {
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let mut todo = vec![t];
        while let Some(t) = todo.pop() {
            if !seen.insert(t.key()) {
                continue;
            }
            if let Some((of, c)) = self.census_of(t) {
                if !c.holds(0) && self.waves_of(of).iter().any(|w| w == wave) {
                    return true;
                }
                continue;
            }
            for p in self.producers_of(t).filter(|p| p.fires == Fires::When) {
                todo.extend(p.terms.iter());
            }
        }
        false
    }

    /// Whether bodies falling bring a counted term about: it holds with none
    /// standing. One that needs some standing is met by the bodies the step
    /// places (`emit::manifest::step_census`).
    fn falls_to(c: &StateCompare) -> bool {
        c.holds(0) && c.op != CompareOp::AtLeast
    }

    /// **The waves the step waiting on `terms` asks to fall**, nearest cause
    /// first, each once per reason.
    fn fights(&self, own: &[Term]) -> Vec<StepFight> {
        struct Item<'t> {
            term: &'t Term,
            settles: Vec<&'t Term>,
            beside: Vec<&'t Term>,
        }
        let mut out: Vec<StepFight> = Vec::new();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let mut todo: VecDeque<Item<'_>> = VecDeque::new();
        for (k, t) in own.iter().enumerate() {
            todo.push_back(Item {
                term: t,
                settles: Vec::new(),
                beside: own
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != k)
                    .map(|(_, t)| t)
                    .collect(),
            });
        }
        while let Some(it) = todo.pop_front() {
            if !seen.insert(it.term.key()) {
                continue;
            }
            let mut settles = it.settles.clone();
            settles.push(it.term);
            let mut row = |wave: &str, after: Vec<&Term>| {
                let f = StepFight {
                    wave: wave.to_string(),
                    settles: self.lower(&settles),
                    after: self.lower(&after),
                };
                if !out.contains(&f) {
                    out.push(f);
                }
            };
            if let Some((of, c)) = self.census_of(it.term) {
                if Self::falls_to(c) {
                    for w in self.waves_of(of) {
                        let after = it
                            .beside
                            .iter()
                            .copied()
                            .filter(|t| self.needs_standing(t, &w))
                            .collect();
                        row(&w, after);
                    }
                }
                continue;
            }
            for p in self.producers_of(it.term) {
                match &p.fires {
                    // The line pays only under its own gate, so every term of
                    // it holds before the blow that is to pay it.
                    Fires::Fall(w) => {
                        let mut after: Vec<&Term> = p.terms.iter().collect();
                        after.extend(
                            it.beside
                                .iter()
                                .copied()
                                .filter(|t| self.needs_standing(t, w)),
                        );
                        row(w, after);
                    }
                    Fires::When => {
                        for (k, t) in p.terms.iter().enumerate() {
                            let mut beside = it.beside.clone();
                            beside.extend(
                                p.terms
                                    .iter()
                                    .enumerate()
                                    .filter(|(j, _)| *j != k)
                                    .map(|(_, t)| t),
                            );
                            todo.push_back(Item {
                                term: t,
                                settles: settles.clone(),
                                beside,
                            });
                        }
                    }
                    Fires::Act(_) | Fires::Objective(_) | Fires::Other => {}
                }
            }
        }
        out
    }

    fn lower(&self, terms: &[&Term]) -> Vec<GateTerm> {
        let mut out: Vec<GateTerm> = Vec::new();
        for t in terms {
            let g = match t {
                Term::Flag(f, set) => vec![super::super::state::flag_term(f, !*set)],
                Term::State(c) => {
                    super::super::state::state_terms_of(self.campaign, std::slice::from_ref(c))
                }
            };
            for x in g {
                if !out.contains(&x) {
                    out.push(x);
                }
            }
        }
        out
    }

    /// The condition a `when` step waits on and, `gated`, every term beside it
    /// on the step's gate.
    fn own_terms(&self, of: &WhenOf, gated: bool) -> (Vec<Term>, bool) {
        let q = &self.campaign.quests.content;
        let (id, gate) = match of {
            WhenOf::Objective(o) => {
                let Some(obj) = q
                    .quests
                    .iter()
                    .flat_map(|x| &x.objectives)
                    .find(|x| x.id().as_str() == o)
                else {
                    return (Vec::new(), true);
                };
                let delvewright_dsl::Objective::When { condition, .. } = obj else {
                    return (Vec::new(), true);
                };
                (condition, obj.gate())
            }
            WhenOf::Trigger(t) => {
                let Some(t) = q.triggers.iter().find(|x| x.id.as_str() == t) else {
                    return (Vec::new(), true);
                };
                let Some(id) = t.on.when_condition() else {
                    return (Vec::new(), true);
                };
                (id, t.gate())
            }
        };
        let (mut terms, unread) = condition_terms(self.campaign, id);
        for t in gate_terms(self.campaign, gate) {
            if gated && !terms.contains(&t) {
                terms.push(t);
            }
        }
        (terms, unread)
    }

    /// The waves the step `of` asks to fall.
    pub fn of_step(&self, of: &WhenOf) -> Vec<StepFight> {
        self.fights(&self.own_terms(of, true).0)
    }

    /// **Why waiting never meets the step's condition**, for a step the bot
    /// makes no input at, places no body for and fights nothing in: the first
    /// term nothing brings about without an act this path does not make.
    /// `None` where the engine cannot show that, a clause it does not read
    /// among them — the game judges that one. The step's gate is not asked: a
    /// path that waits here holds it, which the path's own proofs answer for.
    ///
    /// `made` holds the triggers and objectives the path performs before the
    /// step ends.
    pub fn never_met(&self, of: &WhenOf, made: &BTreeSet<&str>) -> Option<String> {
        let (terms, unread) = self.own_terms(of, false);
        if unread {
            return None;
        }
        let mut known: BTreeMap<String, bool> = BTreeMap::new();
        terms
            .iter()
            .find(|t| !self.comes(t, made, &mut known))
            .map(|t| {
                let acts: BTreeSet<&str> = self
                    .producers_of(t)
                    .filter_map(|p| match &p.fires {
                        Fires::Act(id) | Fires::Objective(id) => Some(id.as_str()),
                        _ => None,
                    })
                    .collect();
                let how = if acts.is_empty() {
                    "what writes it waits on an act the path does not perform by then".to_string()
                } else {
                    format!(
                        "only {} writes it, which the path does not perform by then",
                        acts.iter()
                            .map(|a| format!("`{a}`"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                };
                format!("the condition needs {}: {how}", t.words())
            })
    }

    /// Whether `t` may come about while the party waits. A term under judgement
    /// further up its own chain is no way to it.
    fn comes(&self, t: &Term, made: &BTreeSet<&str>, known: &mut BTreeMap<String, bool>) -> bool {
        let key = t.key();
        if let Some(k) = known.get(&key) {
            return *k;
        }
        known.insert(key.clone(), false);
        let yes = match t {
            Term::Flag(_, false) => true,
            Term::State(c)
                if self.census_of(t).is_none() && c.holds(self.initial(c.state.as_str())) =>
            {
                true
            }
            // A counted datum is the bodies' own: they are placed, walk in, or
            // leave.
            _ if self.census_of(t).is_some() => true,
            _ => {
                let producers: Vec<&Producer> = self.producers_of(t).collect();
                // Written by nothing is `DW0204`'s and `DW0501`'s to refuse.
                producers.is_empty()
                    || producers.iter().any(|p| match &p.fires {
                        Fires::When => p.terms.iter().all(|t| self.comes(t, made, known)),
                        Fires::Act(id) | Fires::Objective(id) => made.contains(id.as_str()),
                        Fires::Fall(_) | Fires::Other => true,
                    })
            }
        };
        known.insert(key, yes);
        yes
    }
}
