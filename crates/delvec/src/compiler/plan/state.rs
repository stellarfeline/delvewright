//! State: the terms a gate or a state comparison compiles to.

use super::*;

/// **One term of a gate, as the scoreboard question the server actually asks.**
///
/// A gate ([`delvewright_dsl::gate::Gate`]) is three authored lists — required
/// flags, forbidden flags, numeric comparisons — and all three reduce to one
/// runtime question: *does this holder's score in this objective fall in this
/// range, or not?* A flag is `dw.f_<id>` on [`PARTY`] matched against `1`; a datum
/// is `dw.s_<id>` on its declared scope matched against the range its
/// `CompareOp` names.
///
/// The reduction lives here, once, because it has two consumers that must not be
/// allowed to disagree: the emitter, which renders each term as an `execute`
/// sub-clause, and `validation/death-plan.json`, which hands the same terms to the
/// bot tier so a conditional promise can be read as the conditional it is. A bot
/// handed an `on_death` bundle with its gates stripped asserts a forfeit the
/// campaign never promised under the state in force.
///
/// The range is a closed interval with open ends: `min` and `max` both set and
/// equal is `matches <v>`, an open `max` is `matches <v>..`, an open `min` is
/// `matches ..<v>`. [`GateTerm::negate`] is the `unless` half — a term the gate
/// requires to be FALSE.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GateTerm {
    /// The scoreboard objective the term reads.
    pub objective: String,
    /// Whether [`PARTY`] holds the value (`false` = the acting player does).
    pub party: bool,
    /// Lower bound, inclusive; `None` for an open end.
    pub min: Option<i32>,
    /// Upper bound, inclusive; `None` for an open end.
    pub max: Option<i32>,
    /// Whether the gate requires the range NOT to hold.
    pub negate: bool,
}

impl GateTerm {
    /// The holder as an emitted selector: the party fake player, or `@s`.
    #[must_use]
    pub fn holder(&self) -> &'static str {
        if self.party { PARTY } else { "@s" }
    }

    /// The `matches` range, as vanilla spells it.
    #[must_use]
    pub fn range(&self) -> String {
        match (self.min, self.max) {
            (Some(a), Some(b)) if a == b => format!("{a}"),
            (Some(a), Some(b)) => format!("{a}..{b}"),
            (Some(a), None) => format!("{a}.."),
            (None, Some(b)) => format!("..{b}"),
            (None, None) => String::new(),
        }
    }

    /// This term as one `execute` sub-clause, **without** a leading space.
    ///
    /// `negate` asks for the clause that asserts the term is NOT satisfied — the
    /// "any single term failing shuts it" form a trap's arming tick needs. It
    /// composes with [`GateTerm::negate`]: flipping the keyword is the whole of
    /// negation, so the two readings can never disagree about what the range
    /// means.
    #[must_use]
    pub fn clause(&self, negate: bool) -> String {
        let kw = if self.negate == negate {
            "if"
        } else {
            "unless"
        };
        format!(
            "{kw} score {} {} matches {}",
            self.holder(),
            self.objective,
            self.range()
        )
    }
}

impl<'a> Plan<'a> {
    /// **A gate, reduced to the scoreboard terms that decide it** — flags, then
    /// forbidden flags, then the numeric comparisons, in gate field order.
    ///
    /// The one reduction ([`GateTerm`]), so the `execute` condition the emitter
    /// writes and the terms `validation/death-plan.json` hands the bot tier are
    /// the same reading of the same declaration. Empty for an ungated site, so a
    /// caller that splices it in unconditionally emits exactly what it emitted
    /// before DSL v0.10.
    pub fn gate_terms(&self, gate: delvewright_dsl::gate::Gate<'_>) -> Vec<GateTerm> {
        gate_terms_of(self.campaign, gate)
    }

    /// The numeric half of a gate, as [`GateTerm`]s ([`state_terms_of`]).
    pub fn state_terms(&self, cmps: &[delvewright_dsl::StateCompare]) -> Vec<GateTerm> {
        state_terms_of(self.campaign, cmps)
    }
}

/// **A gate, reduced to scoreboard terms** — the one reduction ([`GateTerm`])
/// every consumer takes: [`Plan::gate_terms`] for a site the plan holds, and a
/// lethal volume's [`StagedGate`] before the plan exists. Empty for an ungated
/// site.
pub fn gate_terms_of(campaign: &Campaign, gate: delvewright_dsl::gate::Gate<'_>) -> Vec<GateTerm> {
    let mut out: Vec<GateTerm> = Vec::new();
    let written = gate.written();
    for f in written.requires_flags {
        out.push(flag_term(f.as_str(), false));
    }
    for f in written.forbids_flags {
        out.push(flag_term(f.as_str(), true));
    }
    out.extend(state_terms_of(campaign, written.requires_state));
    for id in written.requires_conditions {
        out.extend(condition_gate_terms(campaign, id.as_str()));
    }
    out
}

/// **A gate's terms as the proofs and the PackTest templates read them**
/// (spec-0145 §5.1, §7), for a copy of a gate a plan object keeps as strings:
/// the gate's own flags and comparisons with the lowered terms of every
/// condition it leans on (story-only) folded in, in [`Gate::to_act`]'s order,
/// and apart from them every condition it requires and does not lean on.
///
/// The one lowering is [`Gate::to_act`]; this is that view held by value. A
/// proof that needs the gated thing to act reads an `unleaned` condition shut,
/// one that needs it not to act reads it absent, and a template cannot bring
/// one about — only the condition tick writes its score from the world — so a
/// template over such a gate is skipped by name.
///
/// [`Gate::to_act`]: delvewright_dsl::gate::Gate::to_act
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActTerms {
    /// Flags that must all be set: the gate's own, then each leaned
    /// condition's.
    pub requires_flags: Vec<String>,
    /// Flags whose being set suppresses the gated thing.
    pub forbids_flags: Vec<String>,
    /// Numeric comparisons that must all hold.
    pub requires_state: Vec<delvewright_dsl::StateCompare>,
    /// Conditions the gate requires and does not lean on, in the gate's order.
    pub unleaned: Vec<String>,
}

impl ActTerms {
    /// `gate`'s own terms read to act ([`Gate::to_act`]), each shut term
    /// apart. The condition a `when` objective waits on is not a term of its
    /// gate ([`Gate::awaits`]) and is not read here: a template that opens the
    /// gate leaves the objective pending.
    ///
    /// [`Gate::to_act`]: delvewright_dsl::gate::Gate::to_act
    /// [`Gate::awaits`]: delvewright_dsl::gate::Gate::awaits
    pub fn of(campaign: &Campaign, gate: delvewright_dsl::gate::Gate<'_>) -> Self {
        let w = gate.written();
        let own = delvewright_dsl::gate::Gate::of(
            w.requires_flags,
            w.forbids_flags,
            w.requires_state,
            w.requires_conditions,
        );
        let l = own.to_act(delvewright_dsl::Conditions::of(campaign));
        let shut: BTreeSet<&str> = l.shut_by().iter().map(|c| c.as_str()).collect();
        ActTerms {
            requires_flags: l
                .requires_flags()
                .iter()
                .map(|f| f.as_str())
                .filter(|f| !shut.contains(f))
                .map(str::to_string)
                .collect(),
            forbids_flags: l
                .forbids_flags()
                .iter()
                .map(|f| f.as_str().to_string())
                .collect(),
            requires_state: l.requires_state().to_vec(),
            unleaned: l.shut_by().iter().map(|c| c.as_str().to_string()).collect(),
        }
    }

    /// The terms of the gate these copies are (`requires_conditions` by id),
    /// read to act.
    pub fn of_copy(
        campaign: &Campaign,
        requires_flags: &[String],
        forbids_flags: &[String],
        requires_state: &[delvewright_dsl::StateCompare],
        requires_conditions: &[String],
    ) -> Self {
        let rf: Vec<delvewright_dsl::FlagId> = requires_flags
            .iter()
            .map(|f| delvewright_dsl::FlagId(f.clone()))
            .collect();
        let ff: Vec<delvewright_dsl::FlagId> = forbids_flags
            .iter()
            .map(|f| delvewright_dsl::FlagId(f.clone()))
            .collect();
        let rc: Vec<delvewright_dsl::ConditionId> = requires_conditions
            .iter()
            .map(|c| delvewright_dsl::ConditionId(c.clone()))
            .collect();
        Self::of(
            campaign,
            delvewright_dsl::gate::Gate::of(&rf, &ff, requires_state, &rc),
        )
    }

    /// Whether a template can drive every term: no condition is unleaned.
    pub fn drivable(&self) -> bool {
        self.unleaned.is_empty()
    }
}

/// **A condition term of a gate, as the guard writes it** (spec-0145 §5.1): a
/// condition the gate leans on (story-only) is its lowered terms, the very
/// flags and comparisons the proofs read, so the guard and the proof read one
/// state in the same tick; any other is its score read as holding
/// ([`condition_term`]), the value the condition tick keeps.
pub fn condition_gate_terms(campaign: &Campaign, condition_id: &str) -> Vec<GateTerm> {
    let id = delvewright_dsl::ConditionId(condition_id.to_string());
    match delvewright_dsl::Conditions::of(campaign).leaned_at_gate(&id) {
        Some(t) => {
            let mut out: Vec<GateTerm> = Vec::new();
            out.extend(
                t.requires_flags
                    .iter()
                    .map(|f| flag_term(f.as_str(), false)),
            );
            out.extend(t.forbids_flags.iter().map(|f| flag_term(f.as_str(), true)));
            out.extend(state_terms_of(campaign, &t.requires_state));
            out
        }
        None => vec![condition_term(campaign, condition_id)],
    }
}

/// Whether the condition `condition_id` is the party's: its declared subject,
/// and the party for an undeclared condition (already `DW0112`).
pub fn condition_is_party(campaign: &Campaign, condition_id: &str) -> bool {
    !campaign
        .quests
        .content
        .conditions
        .iter()
        .any(|c| c.id.as_str() == condition_id && c.subject == delvewright_dsl::StateScope::Player)
}

/// **A condition's term** (spec-0145 §5.1): its score read as holding — one
/// more `if score … matches 1` in the guard the gate already writes, on the
/// party's holder for a `party` condition and on `@s` for a `player` one.
pub fn condition_term(campaign: &Campaign, condition_id: &str) -> GateTerm {
    GateTerm {
        objective: condition_score(condition_id),
        party: condition_is_party(campaign, condition_id),
        min: Some(1),
        max: Some(1),
        negate: false,
    }
}

/// **A flag's term**: the party's score in the flag's objective, read as set
/// (`negate` false) or as unset. The one place a flag's holder and objective are
/// chosen: a gate's term and the `score` name of authored content
/// ([`score_read`]) both take it from here.
pub fn flag_term(flag_id: &str, negate: bool) -> GateTerm {
    GateTerm {
        objective: flag_score(flag_id),
        party: true,
        min: Some(1),
        max: Some(1),
        negate,
    }
}

/// Whether the datum `state_id` is held by the party: the declared scope, and
/// the party for an undeclared datum. The one place a datum's holder is chosen
/// for a plan-free reader.
pub fn state_is_party(campaign: &Campaign, state_id: &str) -> bool {
    !matches!(
        campaign
            .quests
            .content
            .state_decl(state_id)
            .map(|s| s.scope),
        Some(delvewright_dsl::StateScope::Player)
    )
}

/// **The holder and objective the emitter reads a flag, a datum or a condition
/// by**, written as the two tokens `if score`, `scoreboard players get` take
/// (spec-0145 §6); `None` for an id that is none of `flag/…`, `state/…`,
/// `condition/…`. A condition's term is [`condition_term`]. A flag's term is
/// [`flag_term`] and a datum's is [`state_terms_of`]'s: this is the same answer,
/// never a second one.
pub fn score_read(campaign: &Campaign, id: &str) -> Option<String> {
    let term = if id.starts_with("flag/") {
        flag_term(id, false)
    } else if id.starts_with("state/") {
        GateTerm {
            objective: state_score(id),
            party: state_is_party(campaign, id),
            min: None,
            max: None,
            negate: false,
        }
    } else if id.starts_with("condition/") {
        condition_term(campaign, id)
    } else {
        return None;
    };
    Some(format!("{} {}", term.holder(), term.objective))
}

/// The numeric half of a gate, as [`GateTerm`]s.
///
/// `equals` and `not-equals` are the same one-value range under opposite
/// keywords; `at-least` and `at-most` are the half-open ranges. Who holds the
/// value is the datum's declared scope and nothing else — a `party` datum
/// lives on [`PARTY`], a `player` one on the acting player. An undeclared
/// datum (already `DW0500`) answers `party`, so a campaign that failed
/// validation still yields something well-formed rather than panicking
/// mid-build.
pub fn state_terms_of(
    campaign: &Campaign,
    cmps: &[delvewright_dsl::StateCompare],
) -> Vec<GateTerm> {
    use delvewright_dsl::CompareOp;
    cmps.iter()
        .map(|c| {
            let party = state_is_party(campaign, c.state.as_str());
            let (min, max, negate) = match c.op {
                CompareOp::Equals => (Some(c.value), Some(c.value), false),
                CompareOp::NotEquals => (Some(c.value), Some(c.value), true),
                CompareOp::AtLeast => (Some(c.value), None, false),
                CompareOp::AtMost => (None, Some(c.value), false),
            };
            GateTerm {
                objective: state_score(c.state.as_str()),
                party,
                min,
                max,
                negate,
            }
        })
        .collect()
}
