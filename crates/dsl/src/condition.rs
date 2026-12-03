//! Stage 5 — conditions (spec-0145): a declared test in the game's own
//! `execute` clauses, kept by the engine as one value that every gate, one
//! objective and one trigger read by id.
//!
//! This module holds the declaration ([`ConditionDecl`]) and the reading the
//! proofs take of it ([`Conditions`]). A clause is read by the compiler's one
//! walk of the pinned command tree, which this crate does not hold: the loader
//! reads each clause into a [`ClauseAtom`] and installs the table on the
//! campaign ([`crate::Campaign::condition_reading`]), and everything here is
//! the arithmetic over those atoms — the lowering of a `story` atom to the
//! gate's own terms (spec-0145 §4.2) and a condition's standing (§4.3).
//!
//! Determinism (ADR-0006): every collection is a `Vec` in declaration order or
//! a `BTreeMap`.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    Campaign, CompareOp, ConditionId, DwCode, ExitTier, FlagId, StateCompare, StateId, StateScope,
};

crate::dw_code! {
    /// `DW1153` (spec-0145 §9): a condition declared wrongly — an id malformed
    /// or repeated, an empty `test`.
    pub const CONDITION_DECL: DwCode = DwCode::new("DW1153", ExitTier::Build, Kind::Validity);
}

/// One declared condition (spec-0145 §1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ConditionDecl {
    /// Unique condition id (`condition/<kebab>`).
    pub id: ConditionId,
    /// Who the condition is a fact about, as a datum states its scope, with no
    /// default: a `party` condition is one value for the party, tested with no
    /// executor and at no position; a `player` condition is one value per
    /// member, tested as that member at that member's place.
    pub subject: StateScope,
    /// A conjunction of clauses, each one conditional clause of the game's own
    /// `execute` beginning `if` or `unless`, as the game writes it, with names
    /// (`{{within:area/pen}}`, `{{score:flag/gate-open}}`) where a coordinate,
    /// a box, a body or an id of the campaign's would stand. The condition
    /// holds when every clause holds.
    pub test: Vec<String>,
    /// Free prose for the author's own record. No check reads it and no player
    /// sees it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// One clause of a condition, as the compiler's command walk read it
/// (spec-0145 §4.1).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ClauseAtom {
    /// A flag or a datum of the story, read by its score: `var` is the
    /// `flag/…` or `state/…` id, `unless` the clause's polarity and the range
    /// as `matches` takes it.
    Story {
        /// The flag or datum.
        var: String,
        /// Whether the clause is `unless`.
        unless: bool,
        /// The least value the range admits.
        min: Option<i32>,
        /// The greatest value the range admits.
        max: Option<i32>,
    },
    /// A member standing in a named box.
    Place {
        /// The place.
        place: String,
    },
    /// An item a member holds.
    Holding {
        /// The item id.
        item: String,
        /// Whether the clause reads the held stack (`weapon.mainhand`) rather
        /// than every inventory slot (`container.*`).
        mainhand: bool,
    },
    /// The state of a block a member acts on (spec-0148 §7): a lever thrown,
    /// a plate stood on, a target hit.
    Entry(EntryAtom),
    /// A clause the engine does not read, and why.
    Opaque {
        /// Why, in words.
        why: String,
    },
    /// A clause refused as validity: never leaned on.
    Refused,
}

impl ClauseAtom {
    /// The reading's word, as the ledger prints it.
    pub fn word(&self) -> &'static str {
        match self {
            ClauseAtom::Story { .. } => "story",
            ClauseAtom::Place { .. } => "place",
            ClauseAtom::Holding { .. } => "holding",
            ClauseAtom::Entry(_) => "entry",
            ClauseAtom::Opaque { .. } | ClauseAtom::Refused => "opaque",
        }
    }
}

/// **An entry atom** (spec-0148 §7.1): the clause asks that one property of
/// the block at a named cell have one value, and the behaviour table says an
/// input of a member sets it there. Whether the cell holds that block as
/// assembled, and whether nothing else may write it, is the build's to judge
/// (the compiler's `entry` module); the reading here is the clause's and the
/// table's.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct EntryAtom {
    /// The point the clause names (`{{pos:<anchor>}}`), by its anchor.
    pub anchor: String,
    /// The block id the clause asks for, namespaced.
    pub block: String,
    /// The property the clause asks of it.
    pub property: String,
    /// The value the condition needs the property to have: the clause's own
    /// under `if`, the other of two under `unless`.
    pub value: String,
    /// The inputs a member makes that set the property to `value`, each with
    /// how the value holds (§7.2), in the table's order. Empty when no input
    /// sets the value and the condition holds only as the cell is assembled,
    /// with some input setting it back.
    pub attained_by: Vec<(crate::blockshape::PlayerInput, crate::blockshape::Hold)>,
}

impl EntryAtom {
    /// **The act the path performs for it** (spec-0148 §7.2): among the
    /// inputs that attain the value, a use first, then a shot, then a touch,
    /// with how the value holds; `None` when the value holds as the cell is
    /// assembled and no act is owed.
    pub fn act(&self) -> Option<(crate::blockshape::PlayerInput, crate::blockshape::Hold)> {
        use crate::blockshape::PlayerInput as I;
        [I::Use, I::Shot, I::Touch]
            .into_iter()
            .find_map(|want| self.attained_by.iter().find(|(i, _)| *i == want).copied())
    }
}

/// A condition's standing (spec-0145 §4.3, spec-0147 §4.1).
///
/// The first three are the condition's own: what its clauses let the engine
/// read ([`ConditionRead::standing`]). The fourth is the campaign's: an opaque
/// condition a play's `then` names is **stated** ([`Conditions::standing`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Standing {
    /// Every atom is a `story` atom that lowers to the gate's terms.
    StoryOnly,
    /// No atom is opaque.
    Derived,
    /// Some atom is opaque, and no play states it.
    Opaque,
    /// Some atom is opaque, and at least one play names it in `then`: a
    /// premise the proofs lean on where a step waits on it (spec-0147 §4.1).
    Stated,
}

impl Standing {
    /// The four standings, in the order the binding line counts them.
    pub const ALL: [Standing; 4] = [
        Standing::StoryOnly,
        Standing::Derived,
        Standing::Opaque,
        Standing::Stated,
    ];

    /// The standing's word.
    pub fn word(self) -> &'static str {
        match self {
            Standing::StoryOnly => "story-only",
            Standing::Derived => "derived",
            Standing::Opaque => "opaque",
            Standing::Stated => "stated",
        }
    }
}

/// **The term a step that waits on a stated condition reads** (spec-0147
/// §4.2): to a proof that needs the step to act, a stated condition is one
/// more required term, which no effect sets and which a play performable
/// where the step stands pays. Spelled so that no flag, datum or condition id
/// equals it, and so that the gate's shut term (the condition's own id) is a
/// different term: a gate never leans on a stated condition (§4.1).
pub fn stated_term(id: &ConditionId) -> FlagId {
    FlagId(format!("{STATED_PREFIX}{id}"))
}

/// The condition a [`stated_term`] names, when `term` is one.
pub fn stated_condition(term: &str) -> Option<&str> {
    term.strip_prefix(STATED_PREFIX)
}

const STATED_PREFIX: &str = "stated:";

/// The gate terms a story-only condition lowers to.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Terms {
    /// Flags that must be set.
    pub requires_flags: Vec<FlagId>,
    /// Flags that must not be set.
    pub forbids_flags: Vec<FlagId>,
    /// Comparisons that must hold.
    pub requires_state: Vec<StateCompare>,
}

/// **A `story` atom lowered to one term of the gate** (spec-0145 §4.2), or why
/// it does not lower.
///
/// A flag is read as set or not: `if … matches 1` requires it, `unless …
/// matches 1` forbids it, and any other range is not a flag's (`DW1158`). A
/// datum is read where the test is a conjunction of the gate's four
/// comparisons; an `unless` is negated by [`crate::gate::DatumSet::forbid`]'s
/// rule, the one negation; an `unless` of a two-sided range is either of two
/// things and does not lower.
pub fn lower_story(
    var: &str,
    unless: bool,
    min: Option<i32>,
    max: Option<i32>,
) -> Result<Terms, String> {
    let mut t = Terms::default();
    if var.starts_with("flag/") {
        if (min, max) != (Some(1), Some(1)) {
            return Err(format!(
                "a flag has two values and is read only by `matches 1`; `{var}` is read by \
                 another range"
            ));
        }
        let f = FlagId(var.to_string());
        if unless {
            t.forbids_flags.push(f);
        } else {
            t.requires_flags.push(f);
        }
        return Ok(t);
    }
    if !var.starts_with("state/") {
        return Err(format!("`{var}` is neither a flag nor a datum"));
    }
    let cmp = |op, value| StateCompare {
        state: StateId(var.to_string()),
        op,
        value,
    };
    match (unless, min, max) {
        (false, Some(a), Some(b)) if a == b => t.requires_state.push(cmp(CompareOp::Equals, a)),
        (false, Some(a), None) => t.requires_state.push(cmp(CompareOp::AtLeast, a)),
        (false, None, Some(b)) => t.requires_state.push(cmp(CompareOp::AtMost, b)),
        (false, Some(a), Some(b)) => {
            t.requires_state.push(cmp(CompareOp::AtLeast, a));
            t.requires_state.push(cmp(CompareOp::AtMost, b));
        }
        (true, Some(a), Some(b)) if a == b => t.requires_state.push(cmp(CompareOp::NotEquals, a)),
        // ¬(x ≥ a) ⇔ x ≤ a−1, as `DatumSet::forbid` reads it.
        (true, Some(a), None) => match a.checked_sub(1) {
            Some(v) => t.requires_state.push(cmp(CompareOp::AtMost, v)),
            None => return Err(format!("no value of `{var}` is below {a}")),
        },
        (true, None, Some(b)) => match b.checked_add(1) {
            Some(v) => t.requires_state.push(cmp(CompareOp::AtLeast, v)),
            None => return Err(format!("no value of `{var}` is above {b}")),
        },
        (true, Some(_), Some(_)) => {
            return Err("an `unless` of a two-sided range is either of two things".to_string());
        }
        (_, None, None) => return Err("a range bounds at least one side".to_string()),
    }
    Ok(t)
}

/// One condition, as the proofs read it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ConditionRead {
    /// Its id.
    pub id: ConditionId,
    /// Its subject.
    pub subject: StateScope,
    /// Each clause, as written, with its atom.
    pub clauses: Vec<(String, ClauseAtom)>,
    /// The lowered terms, when every atom is a `story` atom that lowers.
    lowered: Option<Terms>,
}

impl ConditionRead {
    /// Read a condition from its atoms: the lowering of every `story` atom and
    /// the standing that follows (spec-0145 §4.3).
    pub fn of(id: ConditionId, subject: StateScope, clauses: Vec<(String, ClauseAtom)>) -> Self {
        let mut lowered = Some(Terms::default());
        for (_, a) in &clauses {
            let t = match a {
                ClauseAtom::Story {
                    var,
                    unless,
                    min,
                    max,
                } => lower_story(var, *unless, *min, *max).ok(),
                _ => None,
            };
            lowered = match (lowered, t) {
                (Some(mut acc), Some(t)) => {
                    acc.requires_flags.extend(t.requires_flags);
                    acc.forbids_flags.extend(t.forbids_flags);
                    acc.requires_state.extend(t.requires_state);
                    Some(acc)
                }
                _ => None,
            };
        }
        if clauses.is_empty() {
            lowered = None;
        }
        ConditionRead {
            id,
            subject,
            clauses,
            lowered,
        }
    }

    /// Its standing (spec-0145 §4.3).
    pub fn standing(&self) -> Standing {
        if self.lowered.is_some() {
            Standing::StoryOnly
        } else if self.clauses.is_empty()
            || self.clauses.iter().any(|(_, a)| {
                matches!(a, ClauseAtom::Opaque { .. } | ClauseAtom::Refused)
                    || matches!(a, ClauseAtom::Story { var, unless, min, max }
                        if lower_story(var, *unless, *min, *max).is_err())
            })
        {
            Standing::Opaque
        } else {
            Standing::Derived
        }
    }

    /// The terms a gate leans on, when the condition is story-only.
    pub fn lowered(&self) -> Option<&Terms> {
        self.lowered.as_ref()
    }

    /// **The terms a `when` objective's step leans on** (spec-0145 §5.2): when
    /// the condition is derived (no atom opaque), the lowered terms of its
    /// `story` atoms — empty when it has none; `None` when it is opaque. Its
    /// `place` and `holding` atoms are no term: the leg ([`Self::places`]) and
    /// the supply ([`Self::items`]) the path proves attain them.
    pub fn story_terms(&self) -> Option<Terms> {
        if self.standing() == Standing::Opaque {
            return None;
        }
        let mut acc = Terms::default();
        for (_, a) in &self.clauses {
            if let ClauseAtom::Story {
                var,
                unless,
                min,
                max,
            } = a
            {
                let t = lower_story(var, *unless, *min, *max).ok()?;
                acc.requires_flags.extend(t.requires_flags);
                acc.forbids_flags.extend(t.forbids_flags);
                acc.requires_state.extend(t.requires_state);
            }
        }
        Some(acc)
    }

    /// The places its `place` atoms name, in clause order: the boxes a member
    /// stands in for it to hold.
    pub fn places(&self) -> Vec<&str> {
        self.clauses
            .iter()
            .filter_map(|(_, a)| match a {
                ClauseAtom::Place { place } => Some(place.as_str()),
                _ => None,
            })
            .collect()
    }

    /// Its entry atoms, in clause order (spec-0148 §7): each block a member
    /// sets for it to hold.
    pub fn entries(&self) -> Vec<&EntryAtom> {
        self.clauses
            .iter()
            .filter_map(|(_, a)| match a {
                ClauseAtom::Entry(e) => Some(e),
                _ => None,
            })
            .collect()
    }

    /// The items its `holding` atoms name, namespaced, in clause order: what a
    /// member holds for it to hold.
    pub fn items(&self) -> Vec<&str> {
        self.clauses
            .iter()
            .filter_map(|(_, a)| match a {
                ClauseAtom::Holding { item, .. } => Some(item.as_str()),
                _ => None,
            })
            .collect()
    }

    /// The item its `holding` atoms read in the hand (`weapon.mainhand`),
    /// namespaced, in clause order: what a member holds in the main hand for
    /// it to hold.
    pub fn hand_items(&self) -> Vec<&str> {
        self.clauses
            .iter()
            .filter_map(|(_, a)| match a {
                ClauseAtom::Holding {
                    item,
                    mainhand: true,
                } => Some(item.as_str()),
                _ => None,
            })
            .collect()
    }

    /// The clauses that keep it from being leaned on at a gate: every clause
    /// that is not a `story` atom that lowers, as written.
    pub fn unleaned_clauses(&self) -> Vec<&str> {
        self.clauses
            .iter()
            .filter(|(_, a)| match a {
                ClauseAtom::Story {
                    var,
                    unless,
                    min,
                    max,
                } => lower_story(var, *unless, *min, *max).is_err(),
                _ => true,
            })
            .map(|(t, _)| t.as_str())
            .collect()
    }

    /// The cause a completability message names when a consumer under this
    /// condition is shut (spec-0145 §7): its id, its standing and the clauses
    /// that keep it from being leaned on.
    pub fn cause(&self) -> String {
        let clauses = self.unleaned_clauses();
        format!(
            "`{}` ({}; {})",
            self.id,
            self.standing().word(),
            if clauses.is_empty() {
                "no clause".to_string()
            } else {
                clauses
                    .iter()
                    .map(|c| format!("`{c}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        )
    }
}

/// **The conditions a campaign declares, as the proofs read them**
/// (spec-0145 §4, §7): the table the two proof views of a [`crate::Gate`] take.
///
/// Built by the compiler's loader from the command walk and installed on the
/// campaign ([`Campaign::condition_reading`]); read back by [`Conditions::of`],
/// which refuses a table read from other declarations than the campaign now
/// holds, so a stale reading cannot stand in for the current one.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Conditions {
    source: Vec<ConditionDecl>,
    read: BTreeMap<ConditionId, ConditionRead>,
    /// The condition each play's `then` names, in `plays[]` order: what the
    /// table was told the plays state ([`Self::stating`]).
    named: Vec<ConditionId>,
    /// The declared opaque conditions of `named`: the stated ones
    /// (spec-0147 §4.1).
    stated: std::collections::BTreeSet<ConditionId>,
}

static EMPTY: Conditions = Conditions::NONE;

impl Conditions {
    /// The empty table: no condition is declared.
    pub const NONE: Conditions = Conditions {
        source: Vec::new(),
        read: BTreeMap::new(),
        named: Vec::new(),
        stated: std::collections::BTreeSet::new(),
    };

    /// The table read from `source`, each condition's clauses read by `atom`
    /// (the declaration, the clause's index, its text). A repeated id keeps
    /// its first declaration (`DW1153` refuses the second).
    pub fn read(
        source: &[ConditionDecl],
        mut atom: impl FnMut(&ConditionDecl, usize, &str) -> ClauseAtom,
    ) -> Conditions {
        let mut read = BTreeMap::new();
        for d in source {
            if read.contains_key(&d.id) {
                continue;
            }
            let clauses = d
                .test
                .iter()
                .enumerate()
                .map(|(j, t)| (t.clone(), atom(d, j, t)))
                .collect();
            read.insert(
                d.id.clone(),
                ConditionRead::of(d.id.clone(), d.subject, clauses),
            );
        }
        Conditions {
            source: source.to_vec(),
            read,
            named: Vec::new(),
            stated: std::collections::BTreeSet::new(),
        }
    }

    /// **This table, told which conditions the plays name** (spec-0147
    /// §4.1): `named` is the condition of each play's `then`, in `plays[]`
    /// order. A named condition that is declared and opaque is stated.
    pub fn stating(mut self, named: Vec<ConditionId>) -> Conditions {
        self.stated = named
            .iter()
            .filter(|id| {
                self.read
                    .get(*id)
                    .is_some_and(|r| r.standing() == Standing::Opaque)
            })
            .cloned()
            .collect();
        self.named = named;
        self
    }

    /// The condition each play of `c` names in `then`, in `plays[]` order.
    pub fn named_by_plays(c: &Campaign) -> Vec<ConditionId> {
        c.quests
            .content
            .plays
            .iter()
            .map(|p| p.then.condition.clone())
            .collect()
    }

    /// **The campaign's table.** The empty table for a campaign that declares
    /// no condition.
    ///
    /// # Panics
    ///
    /// When the campaign declares a condition and no table read from exactly
    /// those declarations is installed: a proof that read a gate past a
    /// condition nobody read would be reading nothing, so the mistake is
    /// refused where it is made.
    pub fn of(c: &Campaign) -> &Conditions {
        let declared = &c.quests.content.conditions;
        if declared.is_empty() {
            return &EMPTY;
        }
        match &c.condition_reading {
            Some(t)
                if t.source == *declared
                    && t.named.len() == c.quests.content.plays.len()
                    && t.named
                        .iter()
                        .zip(&c.quests.content.plays)
                        .all(|(n, p)| *n == p.then.condition) =>
            {
                t
            }
            Some(_) => panic!(
                "the campaign's condition table was read from other declarations than it now \
                 holds: read it again after changing `conditions` or a play's `then` (the \
                 compiler's `condition::install`)"
            ),
            None => panic!(
                "the campaign declares {} condition(s) and no condition table is installed: \
                 parse it through the compiler's one door, `compiler::load::parse_raw` (or \
                 `parse_loaded`), which reads them",
                declared.len()
            ),
        }
    }

    /// One condition by id.
    pub fn get(&self, id: &ConditionId) -> Option<&ConditionRead> {
        self.read.get(id)
    }

    /// Every condition, in id order.
    pub fn iter(&self) -> impl Iterator<Item = &ConditionRead> {
        self.read.values()
    }

    /// **The standing of the condition `id`** in this campaign (spec-0147
    /// §4.1): its own ([`ConditionRead::standing`]), except that an opaque
    /// condition a play names is stated. `None` for an undeclared id.
    pub fn standing(&self, id: &ConditionId) -> Option<Standing> {
        let r = self.read.get(id)?;
        Some(if self.stated.contains(id) {
            Standing::Stated
        } else {
            r.standing()
        })
    }

    /// Whether the condition `id` is stated (spec-0147 §4.1): declared,
    /// opaque, and named by a play's `then`.
    pub fn is_stated(&self, id: &ConditionId) -> bool {
        self.stated.contains(id)
    }

    /// Whether a gate may lean on the condition `id` (spec-0145 §5.1): it is
    /// declared and story-only.
    pub fn leaned_at_gate(&self, id: &ConditionId) -> Option<&Terms> {
        self.read.get(id).and_then(ConditionRead::lowered)
    }

    /// Whether a `when` objective's step may lean on the condition `id`
    /// (spec-0145 §5.2): it is declared and derived, with the terms of its
    /// `story` atoms ([`ConditionRead::story_terms`]).
    pub fn awaited_terms(&self, id: &ConditionId) -> Option<Terms> {
        self.read.get(id).and_then(ConditionRead::story_terms)
    }
}

/// **The declarations, the references and the subjects** (spec-0145 §1,
/// §5.1): an id malformed or repeated and an empty `test` are `DW1153`; a
/// `requires_conditions` naming no declared condition is `DW0112`; a `player`
/// condition required where the gate is read against the party is `DW0503`
/// (an effect's gate is the root's fact and is judged with its bundle,
/// [`crate::state`]); a condition whose own `story` terms cannot hold together
/// is `DW0847`.
pub(crate) fn condition_checks(c: &Campaign, d: &mut Vec<crate::Diagnostic>) {
    use crate::Diagnostic;
    let decls = &c.quests.content.conditions;
    let mut declared: BTreeMap<&str, &ConditionDecl> = BTreeMap::new();
    for (i, cd) in decls.iter().enumerate() {
        let at = format!("/content/conditions/{i}");
        if !cd.id.is_valid_syntax() {
            d.push(Diagnostic::error(
                CONDITION_DECL,
                "quests",
                format!("{at}/id"),
                format!(
                    "condition id `{}` is malformed — this field takes {}: `condition/`, then one \
                     lowercase kebab-case segment",
                    cd.id,
                    cd.id.syntax_form()
                ),
            ));
        } else if declared.insert(cd.id.as_str(), cd).is_some() {
            d.push(Diagnostic::error(
                CONDITION_DECL,
                "quests",
                format!("{at}/id"),
                format!(
                    "condition `{}` is declared more than once — one condition, one declaration: \
                     rename one, or join their clauses in one `test`",
                    cd.id
                ),
            ));
        }
        if cd.test.is_empty() {
            d.push(Diagnostic::error(
                CONDITION_DECL,
                "quests",
                format!("{at}/test"),
                format!(
                    "condition `{}` has an empty `test`, which holds always and tests nothing. \
                     Write at least one clause (`if score {{{{score:state/<id>}}}} matches 3..`), \
                     or take the condition and every reference to it out",
                    cd.id
                ),
            ));
        }
    }
    crate::gate::for_each_gate(c, &mut |site, gate| {
        let w = gate.written();
        for (k, id) in w.requires_conditions.iter().enumerate() {
            let path = format!("{}/requires_conditions/{k}", site.path);
            let stage = site.consumer.stage();
            let Some(decl) = declared.get(id.as_str()) else {
                d.push(Diagnostic::error(
                    crate::diagnostic::codes::DANGLING_REF,
                    stage,
                    path,
                    format!(
                        "`requires_conditions` on this {} names `{id}`, which the stage-5 \
                         `conditions` list never declares. Declare it, or fix the id",
                        site.consumer.label()
                    ),
                ));
                continue;
            };
            if decl.subject == StateScope::Player
                && site.consumer.evaluates_per_player() == Some(false)
            {
                let reader = if site.consumer == crate::GateConsumer::Play {
                    "a play's `given` is read against the party, the one state of the story a \
                     play is performed from"
                        .to_string()
                } else {
                    format!(
                        "emission reads a {}'s gate against the party",
                        site.consumer.label()
                    )
                };
                d.push(Diagnostic::error(
                    crate::state::STATE_SCOPE_UNREACHABLE,
                    stage,
                    path,
                    format!(
                        "`{id}` is a `player` condition, one value per member, but {reader} — \
                         there is no member to read it of. Declare the condition `party`, or move \
                         the term onto a site a player drives (a dialogue option, a cast \
                         placement, a shop offer, or an effect on a beat a player completes)"
                    ),
                ));
            }
        }
    });
    let table = Conditions::of(c);
    for (i, cd) in decls.iter().enumerate() {
        let Some(read) = table.get(&cd.id) else {
            continue;
        };
        if !declared
            .get(cd.id.as_str())
            .is_some_and(|kept| std::ptr::eq(*kept, cd))
        {
            continue;
        }
        let mut terms = Terms::default();
        for (_, a) in &read.clauses {
            if let ClauseAtom::Story {
                var,
                unless,
                min,
                max,
            } = a
                && let Ok(t) = lower_story(var, *unless, *min, *max)
            {
                terms.requires_flags.extend(t.requires_flags);
                terms.forbids_flags.extend(t.forbids_flags);
                terms.requires_state.extend(t.requires_state);
            }
        }
        let g = crate::Gate::of(
            &terms.requires_flags,
            &terms.forbids_flags,
            &terms.requires_state,
            &[],
        );
        // One main hand holds one stack (spec-0145 §4.1, the `holding` row): a
        // condition whose clauses read two different items in it never holds,
        // as a contradiction of its story terms never does.
        let mut hands: Vec<&str> = read.hand_items();
        hands.sort_unstable();
        hands.dedup();
        if hands.len() > 1 {
            d.push(Diagnostic::error(
                crate::state::GATE_NEVER_OPENS,
                "quests",
                format!("/content/conditions/{i}/test"),
                format!(
                    "condition `{}` contradicts itself: its clauses read {} in the main hand \
                     (`weapon.mainhand`), and a hand holds one stack at a time. It never holds, \
                     so whatever it gates never happens — read the others in `container.*`, \
                     which every slot answers, or split the condition",
                    cd.id,
                    hands
                        .iter()
                        .map(|h| format!("`{h}`"))
                        .collect::<Vec<_>>()
                        .join(" and ")
                ),
            ));
        }
        if let Some(contra) = g.written().contradiction() {
            d.push(Diagnostic::error(
                crate::state::GATE_NEVER_OPENS,
                "quests",
                format!("/content/conditions/{i}/test"),
                format!(
                    "condition `{}` contradicts itself: {}. It never holds, so whatever it gates \
                     never happens — fix its clauses, or delete it and what it gates",
                    cd.id,
                    crate::state::contradiction_words(&contra)
                ),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(var: &str, unless: bool, min: Option<i32>, max: Option<i32>) -> Result<Terms, String> {
        lower_story(var, unless, min, max)
    }

    #[test]
    fn a_flag_lowers_only_from_matches_1() {
        let t = st("flag/a", false, Some(1), Some(1)).unwrap();
        assert_eq!(t.requires_flags, vec![FlagId("flag/a".into())]);
        let t = st("flag/a", true, Some(1), Some(1)).unwrap();
        assert_eq!(t.forbids_flags, vec![FlagId("flag/a".into())]);
        assert!(st("flag/a", false, Some(0), Some(0)).is_err());
        assert!(st("flag/a", false, Some(1), None).is_err());
    }

    #[test]
    fn unless_of_a_two_sided_range_does_not_lower() {
        assert!(st("state/n", true, Some(1), Some(3)).is_err());
        assert_eq!(
            st("state/n", true, Some(4), None).unwrap().requires_state[0].op,
            CompareOp::AtMost
        );
    }

    /// spec-0148 §7: a condition whose clauses are entry atoms is derived —
    /// never opaque, so a play naming it states nothing (`DW1163`) — and its
    /// act is a use before a shot before a touch.
    #[test]
    fn an_entry_atom_makes_its_condition_derived() {
        use crate::blockshape::{Hold, PlayerInput as I};
        let e = EntryAtom {
            anchor: "lever-a".into(),
            block: "minecraft:lever".into(),
            property: "powered".into(),
            value: "true".into(),
            attained_by: vec![(I::Touch, Hold::While), (I::Use, Hold::Stays)],
        };
        assert_eq!(e.act(), Some((I::Use, Hold::Stays)));
        let r = ConditionRead::of(
            ConditionId("condition/c".into()),
            StateScope::Party,
            vec![("if block …".into(), ClauseAtom::Entry(e.clone()))],
        );
        assert_eq!(r.standing(), Standing::Derived);
        assert_eq!(r.entries(), vec![&e]);
        assert_eq!(ClauseAtom::Entry(e).word(), "entry");
        let held = EntryAtom {
            attained_by: Vec::new(),
            ..r.entries()[0].clone()
        };
        assert_eq!(held.act(), None);
    }
}
