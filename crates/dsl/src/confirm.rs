//! Confirmations: a question everybody present answers before an act takes
//! hold (spec-0156).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::ConfirmId;

/// How long an open question waits for its answers when it states no
/// `seconds`.
pub const CONFIRM_SECONDS: u16 = 60;

/// **A confirmation** (spec-0156): a question asked before an act takes hold.
///
/// An act names it with `confirm`: a dialogue option, a shop offer, a trigger,
/// or an `interact`, `reach-anchor` or `when` objective. Several acts may name
/// one. The act then asks instead of happening, and everybody present who has
/// taken a class is asked, whoever began it included: alone, that is one more
/// yes. The act happens once, as the act of the player who began it, when
/// nobody present is left who has not said yes. One no closes the question and
/// the party is told who said it; so does the end of `seconds`, or the player
/// who began it leaving, or the act's own condition no longer holding. Nothing
/// has happened then, and the act may be tried again.
///
/// The question never opens over the screen of somebody who did not start the
/// act from a screen: it is a line of chat with the two answers to click, a
/// sound, and a line above the hotbar that stays until the player has
/// answered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Confirm {
    /// Unique confirmation id (`confirm/<kebab>`).
    pub id: ConfirmId,
    /// The question, in the campaign's words: what is about to happen, and
    /// what is over once it has. Inventoried under
    /// `confirm.<id>.question`.
    pub question: String,
    /// The answer that lets the act happen. Inventoried under
    /// `confirm.<id>.yes`, and width-checked like any dialog button
    /// (`DW0331`).
    pub yes: String,
    /// The answer that stops it. Inventoried under `confirm.<id>.no`, and
    /// width-checked as `yes` is.
    pub no: String,
    /// How long the question stays open, `10..=300` seconds (`DW1198`). Absent
    /// = 60. When it runs out nothing has happened and the party is told so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds: Option<u16>,
}

impl Confirm {
    /// How long the question stays open, in seconds.
    pub fn seconds(&self) -> u16 {
        self.seconds.unwrap_or(CONFIRM_SECONDS)
    }
}

/// The object that carries a `confirm`, by the ids it is found under.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ActRef {
    /// A stage-6 dialogue option.
    Option {
        /// The NPC whose tree it is in.
        npc: String,
        /// The node it is offered on.
        node: String,
        /// Its place in the node's `options`.
        option: usize,
    },
    /// A stage-5 shop offer.
    Offer {
        /// The shop.
        shop: String,
        /// Its place in the shop's `offers`.
        offer: usize,
    },
    /// A stage-5 trigger.
    Trigger {
        /// The trigger.
        id: String,
    },
    /// A stage-5 objective.
    Objective {
        /// The quest it belongs to.
        quest: String,
        /// The objective.
        id: String,
    },
}

/// One act that names a confirmation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfirmedAct {
    /// The confirmation it names, declared or not.
    pub confirm: ConfirmId,
    /// The act.
    pub act: ActRef,
    /// The document it stands in.
    pub stage: &'static str,
    /// Its pointer in that document.
    pub path: String,
}

/// **Every act that names a confirmation**, in one fixed order: dialogue
/// options, shop offers, triggers, objectives, each in document order. The one
/// enumeration: the checks, the emitted functions, the exported path and the
/// generated tests all number the acts by their place in it.
pub fn confirmed_acts(c: &crate::Campaign) -> Vec<ConfirmedAct> {
    let mut out = Vec::new();
    for (di, t) in c.dialogue.content.dialogues.iter().enumerate() {
        for (ni, n) in t.nodes.iter().enumerate() {
            for (oi, o) in n.options.iter().enumerate() {
                if let Some(id) = &o.confirm {
                    out.push(ConfirmedAct {
                        confirm: id.clone(),
                        act: ActRef::Option {
                            npc: t.npc.as_str().to_string(),
                            node: n.id.as_str().to_string(),
                            option: oi,
                        },
                        stage: "dialogue",
                        path: format!("/content/dialogues/{di}/nodes/{ni}/options/{oi}"),
                    });
                }
            }
        }
    }
    let q = &c.quests.content;
    for (si, s) in q.shops.iter().enumerate() {
        for (oi, o) in s.offers.iter().enumerate() {
            if let Some(id) = &o.confirm {
                out.push(ConfirmedAct {
                    confirm: id.clone(),
                    act: ActRef::Offer {
                        shop: s.id.as_str().to_string(),
                        offer: oi,
                    },
                    stage: "quests",
                    path: format!("/content/shops/{si}/offers/{oi}"),
                });
            }
        }
    }
    for (ti, t) in q.triggers.iter().enumerate() {
        if let Some(id) = &t.confirm {
            out.push(ConfirmedAct {
                confirm: id.clone(),
                act: ActRef::Trigger {
                    id: t.id.as_str().to_string(),
                },
                stage: "quests",
                path: format!("/content/triggers/{ti}"),
            });
        }
    }
    for (qi, quest) in q.quests.iter().enumerate() {
        for (oi, o) in quest.objectives.iter().enumerate() {
            if let Some(id) = o.confirm() {
                out.push(ConfirmedAct {
                    confirm: id.clone(),
                    act: ActRef::Objective {
                        quest: quest.id.as_str().to_string(),
                        id: o.id().as_str().to_string(),
                    },
                    stage: "quests",
                    path: format!("/content/quests/{qi}/objectives/{oi}"),
                });
            }
        }
    }
    out
}

impl crate::quest::QuestsContent {
    /// The confirmation `id`, when declared.
    pub fn confirm(&self, id: &str) -> Option<&Confirm> {
        self.confirms.iter().find(|x| x.id.as_str() == id)
    }
}

// ---------------------------------------------------------------------------
// Validation
// ---------------------------------------------------------------------------

use crate::diagnostic::{Diagnostic, DwCode, ExitTier, codes};
use crate::envelope::Campaign;

crate::dw_code! {
    /// (spec-0156 §7) **A question that cannot be asked as declared**: a blank
    /// `question`, `yes` or `no`; a `yes` and a `no` that read the same; a
    /// `seconds` outside `10..=300`; or a confirmation no act names, which is
    /// never asked. Validation-tier (exit 1). Prescription: write the words, a
    /// value in range, or name the confirmation from the act it guards.
    pub const CONFIRM_DECL: DwCode = DwCode::new("DW1198", ExitTier::Build, Kind::Validity);
}

crate::dw_code! {
    /// (spec-0156 §7) **A `confirm` on something that cannot wait for its
    /// answer**: a dialogue option that also opens a `next` page, whose screen
    /// would come up over the chooser after the vote; a `wipe` trigger, which
    /// is nobody's choice; or an act that does nothing — an option, an offer or
    /// a trigger with no effects — so that the answer decides nothing.
    /// Validation-tier (exit 1). Prescription: move the question onto the
    /// choice itself.
    pub const CONFIRM_ACT: DwCode = DwCode::new("DW1199", ExitTier::Build, Kind::Validity);
}

/// Stage-5 confirmation checks (spec-0156 §7): id syntax and uniqueness, every
/// `confirm` resolving (`DW0112`), `DW1198` and `DW1199`.
pub(crate) fn confirm_checks(c: &Campaign, d: &mut Vec<Diagnostic>) {
    let q = &c.quests.content;
    let acts = confirmed_acts(c);
    for (i, x) in q.confirms.iter().enumerate() {
        crate::ids::id_syntax!(d, x.id, "quests", format!("/content/confirms/{i}/id"));
        let mut refuse = |tail: &str, message: String| {
            d.push(Diagnostic::new(
                CONFIRM_DECL,
                "quests",
                format!("/content/confirms/{i}{tail}"),
                message,
            ));
        };
        for (tail, text, what) in [
            (
                "/question",
                &x.question,
                "the question everybody present reads",
            ),
            ("/yes", &x.yes, "the answer that lets the act happen"),
            ("/no", &x.no, "the answer that stops it"),
        ] {
            if crate::textstyle::visible(text).trim().is_empty() {
                refuse(
                    tail,
                    format!(
                        "confirmation `{}` leaves `{}` blank: it is {what}, and the engine has no \
                         words of its own for it. Write it in the campaign's voice",
                        x.id,
                        &tail[1..]
                    ),
                );
            }
        }
        let shown = |s: &str| crate::textstyle::visible(s).trim().to_string();
        if !shown(&x.yes).is_empty() && shown(&x.yes) == shown(&x.no) {
            refuse(
                "/no",
                format!(
                    "confirmation `{}` answers yes and no with the same words, `{}`: a player \
                     cannot tell which one stops the act. Say what each does",
                    x.id,
                    shown(&x.yes)
                ),
            );
        }
        if !(10..=300).contains(&x.seconds()) {
            refuse(
                "/seconds",
                format!(
                    "confirmation `{}` stays open {} seconds: a question waits 10 to 300 \
                     seconds, long enough to read and answer in chat and short enough that a \
                     party is not held by somebody who walked away. Set a value in 10..=300, or \
                     leave `seconds` out for {CONFIRM_SECONDS}",
                    x.id,
                    x.seconds()
                ),
            );
        }
        if !acts.iter().any(|a| a.confirm == x.id) {
            refuse(
                "",
                format!(
                    "confirmation `{}` is named by no act, so it is never asked. Name it with \
                     `\"confirm\": \"{}\"` on the act it guards (a dialogue option, a shop offer, \
                     a trigger, or an `interact`, `reach-anchor` or `when` objective), or remove \
                     it",
                    x.id, x.id
                ),
            );
        }
    }
    crate::ids::dup_check(
        q.confirms
            .iter()
            .enumerate()
            .map(|(i, x)| (x.id.as_str(), format!("/content/confirms/{i}/id"))),
        "quests",
        "confirmation",
        d,
    );
    for a in &acts {
        let path = format!("{}/confirm", a.path);
        if q.confirm(a.confirm.as_str()).is_none() {
            d.push(Diagnostic::new(
                codes::DANGLING_REF,
                a.stage,
                path.clone(),
                format!(
                    "this act names unknown confirmation `{}` — declare it in the stage-5 \
                     `confirms` list, or fix the reference",
                    a.confirm
                ),
            ));
        }
        if let Some(why) = cannot_wait(c, &a.act) {
            d.push(Diagnostic::new(CONFIRM_ACT, a.stage, path, why));
        }
    }
}

/// Why the act cannot wait for an answer, when it cannot (`DW1199`).
fn cannot_wait(c: &Campaign, act: &ActRef) -> Option<String> {
    let q = &c.quests.content;
    match act {
        ActRef::Option { npc, node, option } => {
            let o = c
                .dialogue
                .content
                .dialogues
                .iter()
                .filter(|t| t.npc.as_str() == npc)
                .flat_map(|t| &t.nodes)
                .find(|n| n.id.as_str() == node)?
                .options
                .get(*option)?;
            if let Some(next) = &o.next {
                return Some(format!(
                    "this option asks a question and opens `{next}`: the page would come up over \
                     the chooser's screen only once the party has answered, wherever they are by \
                     then. Put `confirm` on the last option of the talk, the one that decides, \
                     and drop its `next`"
                ));
            }
            o.effects.is_empty().then(|| {
                "this option asks a question and has no effects, so the answer decides nothing. \
                 Name the confirmation on the option that acts"
                    .to_string()
            })
        }
        ActRef::Offer { shop, offer } => q
            .shops
            .iter()
            .find(|s| s.id.as_str() == shop)?
            .offers
            .get(*offer)?
            .effects
            .is_empty()
            .then(|| {
                "this offer asks a question and has no effects, so the answer decides nothing. \
                 Name the confirmation on the offer that acts"
                    .to_string()
            }),
        ActRef::Trigger { id } => {
            let t = q.triggers.iter().find(|t| t.id.as_str() == id)?;
            if matches!(t.on, crate::TriggerOn::Wipe) {
                return Some(format!(
                    "trigger `{id}` fires on a `wipe`, which nobody chose, so there is nothing to \
                     agree to. Name the confirmation on the act that leads to it, or drop \
                     `confirm`"
                ));
            }
            t.effects.is_empty().then(|| {
                format!(
                    "trigger `{id}` asks a question and has no effects, so the answer decides \
                     nothing. Give it effects, or drop `confirm`"
                )
            })
        }
        ActRef::Objective { .. } => None,
    }
}
