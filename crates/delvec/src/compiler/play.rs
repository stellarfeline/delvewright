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
//! Determinism (ADR-0006): every walk is over declaration order or a
//! `BTreeMap`.

use std::collections::{BTreeMap, BTreeSet};

use delvewright_dsl::{
    Aim, BodyRef, Campaign, Diagnostic, PlayStep, Standing, StepKind, diagnostic::codes,
};

use crate::compiler::authored::names::{NameKind, Offers};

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
                d.push(Diagnostic::error(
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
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
#[derive(Clone, Debug, Default, PartialEq, Eq)]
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
            if table
                .get(&p.then.condition)
                .is_some_and(|r| r.standing() == Standing::Opaque)
            {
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
