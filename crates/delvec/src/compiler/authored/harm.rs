//! **Harm written by authored content** (spec-0148 §10): the judgement of
//! a write clause whose class is `harm`, given its reading
//! ([`super::reading::WriteReading`]).
//!
//! A player is harmed by content only inside a place the campaign declared
//! dangerous: a lethal volume the content deals (`dealt_by: content`).
//!
//! - **`hurt`**: `execute as {{caught:<id>}} run damage @s <amount> [<type>]`,
//!   with or without `at` or `by` — the target `@s`, the line's own `execute
//!   as` one `caught` name and nothing else, the amount literal, the type,
//!   where written, one the `damage` effect offers
//!   ([`delvewright_dsl::DamageKind::ALL`]).
//! - **`change-own`**: a `damage` or a `kill` of a selector that reaches only
//!   bodies the content made (spec-0148 §8.2).
//! - Any other `damage` that may reach a member is `DW1174`; a `kill` that may
//!   reach a member is `DW1149` (it passes a held totem); one that may reach a
//!   body the engine owns is `DW1150`.
//! - **`strike`**: a `summon` of a type the body table classes `strikes`, at a
//!   named or offset place, which at the build lies inside a volume the
//!   content deals ([`strike`]); elsewhere `DW1174`.

use delvewright_dsl::{Campaign, DamageKind, DealtBy, Diagnostic, DwCode, ExitTier};

use super::WriteClass;
use super::forms::Form;
use super::function::{Cx, Finding, Said, reaches_proofs};
use super::reading::{TargetKind, WriteReading};
use super::selector::{Engine, reach};

delvewright_dsl::dw_code! {
    /// `DW1175` (spec-0148 §10, §12): a lethal volume the content deals in
    /// which nothing harms — no `damage` clause of the campaign's functions
    /// aims at its `{{caught:…}}` name, and no clause makes a body whose row
    /// `strikes`. A declared thing that does nothing (ADR-0041 §4.8).
    pub const DW_HAZARD_NOTHING_HARMS: DwCode = DwCode::new("DW1175", ExitTier::Build, Kind::Claim(Claim::Declared));
}

delvewright_dsl::dw_code! {
    /// `DW1174` (spec-0148 §10, §12): harm written by content that can reach a
    /// member outside a hazard the campaign declared — a `damage` whose target
    /// may reach a member and is not `@s` under the line's own `execute as
    /// {{caught:…}}`, a damage type outside the offered set, an amount that is
    /// not literal, a striking body made at a computed position or, at the
    /// build, outside every volume the content deals.
    pub const DW_HARM_OUTSIDE_HAZARD: DwCode = DwCode::new("DW1174", ExitTier::Build, Kind::Protection);
}

/// What a clause of this fact writes, in words.
pub const WRITES: &str = "harms a body (Harm)";

/// The refusal of harm outside a declared hazard.
fn outside(said: &Said<'_>, why: &str) -> Finding {
    Finding {
        code: DW_HARM_OUTSIDE_HAZARD,
        message: format!(
            "`{}`: {why}. Content harms a player only inside a lethal volume the campaign \
             declares with `dealt_by: content`, and only as `execute as {{{{caught:<id>}}}} \
             run damage @s <amount> [<type>]`, a literal amount and a type the `damage` effect \
             offers ({}). Declare the volume and aim the line at its caught members, or send a \
             blow at a beat through the story's own `damage` effect",
            said.line,
            DamageKind::ALL
                .iter()
                .map(|k| format!("`{}`", k.id()))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// **Judge one write clause of the fact**: the refusal it meets, or `None`
/// where it is read or bounded.
pub(super) fn judge(r: &WriteReading<'_>, said: &Said<'_>, cx: &Cx<'_>) -> Option<Finding> {
    let Some(row) = r.row else {
        return Some(reaches_proofs(WriteClass::Harm, WRITES, said));
    };
    let who = r.targets.first()?;
    let executor = cx.scope.executor(cx.at);
    let reached = reach(who, &executor, &cx.scope.born);
    if row.forms.contains(&Form::Hurt) {
        if who.tokens == ["@s"]
            && let Some(id) = caught_as(cx.parse, r.clause, cx.line)
        {
            let amount = r.values.iter().find(|v| v.arg == "amount");
            if !amount.is_some_and(|v| v.literal) {
                return Some(outside(said, "the amount is not literal"));
            }
            if let Some(t) = r.values.iter().find(|v| v.arg == "damageType") {
                let ty = super::function::location(t.tokens.first().map_or("", String::as_str));
                if !t.literal || !DamageKind::ALL.iter().any(|k| k.id() == ty) {
                    return Some(outside(
                        said,
                        &format!(
                            "the damage type `{ty}` is none the `damage` effect offers, and a \
                             type outside that set may pass a held totem or the armour the \
                             proofs assume"
                        ),
                    ));
                }
            }
            if !cx.scope.content_volumes.is_empty() && !cx.scope.content_volumes.contains(&id) {
                return Some(outside(
                    said,
                    &format!("`{id}` is no lethal volume the content deals"),
                ));
            }
            return None;
        }
        if reached.only_content_bodies() {
            return None;
        }
        if reached.party {
            return Some(outside(
                said,
                "its target may reach a member of the party, and it is not `@s` under the \
                 line's own `execute as {{caught:…}}`",
            ));
        }
        return Some(engine_body(said, &reached.engine));
    }
    // `kill`.
    if reached.party {
        return Some(Finding {
            code: super::DW_AUTHORED_WRITE_REACHES_PROOFS,
            message: format!(
                "`{}`: a `kill` whose target may reach a member of the party kills through a \
                 held totem, which no declared hazard in a delve does. Harm a member only \
                 inside a lethal volume the content deals, as `execute as \
                 {{{{caught:<id>}}}} run damage @s <amount> [<type>]`",
                said.line
            ),
        });
    }
    if reached.only_content_bodies() {
        return None;
    }
    Some(engine_body(said, &reached.engine))
}

/// The refusal of a write whose selector may reach a body the engine owns
/// (`DW1150`, spec-0148 §8.2).
pub(super) fn engine_body(said: &Said<'_>, engine: &Engine) -> Finding {
    let which = match engine {
        Engine::Named(id) => format!("the engine's body `{id}`"),
        _ => "a body the engine owns".to_string(),
    };
    Finding {
        code: super::DW_AUTHORED_ENGINE_STATE,
        message: format!(
            "`{}`: the clause `{}` may write {which}, and the engine's bodies are its own state: \
             content writes only the bodies it made, selected by a tag every one of them is \
             born with (`tag=<tag>` of a tag a read `summon` gives in its `Tags` and no line \
             adds through a selector that may reach an engine body), or moves one NPC or actor \
             by its `{{{{body:…}}}}` name with `teleport` to a named place",
            said.line, said.path
        ),
    }
}

/// **Whether a striking body made at `r` is a `strike`** (spec-0148 §10):
/// its position named or offset (`DW1174` otherwise), and, at the build,
/// inside a volume the content deals. `Ok(Some(id))` names that volume;
/// `Ok(None)` where the volume is not known before the build.
pub(super) fn strike(
    r: &WriteReading<'_>,
    said: &Said<'_>,
    cx: &Cx<'_>,
) -> Result<Option<String>, Finding> {
    let framed = super::frames::covers(r) && cx.scope.frame_of(cx.at).is_some();
    if !framed
        && !matches!(
            r.target_kind(),
            Some(TargetKind::Named | TargetKind::Offset)
        )
    {
        return Err(outside(
            said,
            "it makes a body that strikes at a position computed when the line runs, so \
             where it lands is nowhere the engine can say. Name the place, or declare a frame \
             of the function (`frames[]`) whose every place lies inside a volume the content \
             deals",
        ));
    }
    let Some(plan) = cx.scope.plan else {
        return Ok(None);
    };
    if framed {
        // spec-0148 §5.2: made in any cell of its function's frame, so every
        // cell of the frame lies in one volume the content deals.
        let boxes = cx.scope.frame_boxes(cx.at).unwrap_or_default();
        let inside = plan.lethal_volumes.iter().find(|v| {
            v.dealt_by_content()
                && !boxes.is_empty()
                && boxes.iter().all(|(a, b)| {
                    let lo = [0, 1, 2].map(|i| a[i].min(b[i]));
                    let hi = [0, 1, 2].map(|i| a[i].max(b[i]));
                    crate::compiler::assembled::region_cells(lo, hi).all(|c| v.contains(c))
                })
        });
        return match inside {
            Some(v) => Ok(Some(v.id.clone())),
            None => Err(outside(
                said,
                &format!(
                    "it makes a body that strikes at a place computed when the line runs, \
                     anywhere in its function's frame {boxes:?}, and no one volume the content \
                     deals holds the whole frame"
                ),
            )),
        };
    }
    let Some(cell) = made_at(r, cx) else {
        return Ok(None);
    };
    match plan
        .lethal_volumes
        .iter()
        .find(|v| v.dealt_by_content() && v.contains(cell))
    {
        Some(v) => Ok(Some(v.id.clone())),
        None => Err(outside(
            said,
            &format!(
                "it makes a body that strikes at {cell:?}, which lies in no lethal volume the \
                 content deals"
            ),
        )),
    }
}

/// The cell a named or offset position of a write resolves to at the build.
pub(super) fn made_at(r: &WriteReading<'_>, cx: &Cx<'_>) -> Option<[i32; 3]> {
    let t = r
        .targets
        .iter()
        .find(|t| t.tokens.len() == 3 || t.arg == super::forms::TargetArg::Source)?;
    match (&t.name, t.kind) {
        (Some((super::names::NameKind::Pos, id)), TargetKind::Named) => cx.scope.point(id),
        (_, TargetKind::Offset) => {
            let base = cx.scope.point(r.positioned.as_deref()?)?;
            let o = t.offset?;
            Some([base[0] + o[0], base[1] + o[1], base[2] + o[2]])
        }
        _ => None,
    }
}

/// **What a line deals of the hazards the content deals** (spec-0148 §10),
/// as `DW1175` counts it: the `caught` ids a `hurt`-shaped clause aims at,
/// and whether a clause makes a body whose row `strikes` — at the build, in
/// which volume.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Dealt {
    /// The volumes, by id, some `damage` clause aims at through their
    /// `caught` name: as its target, or as the line's own `execute as` when
    /// the target is `@s`.
    pub hurts: std::collections::BTreeSet<String>,
    /// Whether some clause makes a body the body table classes `strikes`.
    /// Before the build which volume holds it is not known, so it counts for
    /// the campaign.
    pub strikes: bool,
    /// At the build: the volumes, by id, a striking body is made inside.
    pub strikes_in: std::collections::BTreeSet<String>,
}

impl Dealt {
    /// Add what one parse of a line deals, from its readings; `cx` places a
    /// striking body at the build.
    pub(super) fn add(
        &mut self,
        parse: &crate::compiler::commands::Parse,
        readings: &[WriteReading<'_>],
        line: &super::reading::Line<'_>,
        cx: Option<&Cx<'_>>,
    ) {
        use super::names::NameKind;
        for r in readings {
            let Some(row) = r.row else { continue };
            if row.forms.contains(&Form::Hurt) {
                let Some(t) = r.targets.first() else { continue };
                if let Some((NameKind::Caught, id)) = &t.name {
                    self.hurts.insert(id.clone());
                } else if t.tokens == ["@s"] {
                    self.hurts.extend(caught_as(parse, r.clause, line));
                }
            }
            if row.forms.contains(&Form::Make)
                && let Some(v) = r.values.iter().find(|v| v.arg == "entity")
                && let [ty] = v.tokens.as_slice()
            {
                let harms = crate::compiler::bodyclass::body_class(ty).harms;
                if harms == crate::compiler::bodyclass::Harms::Strikes {
                    self.strikes = true;
                    if let Some(cx) = cx
                        && let Some(plan) = cx.scope.plan
                        && let Some(cell) = made_at(r, cx)
                    {
                        self.strikes_in.extend(
                            plan.lethal_volumes
                                .iter()
                                .filter(|v| v.dealt_by_content() && v.contains(cell))
                                .map(|v| v.id.clone()),
                        );
                    }
                }
            }
        }
    }
}

/// The `caught` id the last `execute as` before clause `upto` names, when
/// its selector is one `caught` name.
pub(super) fn caught_as(
    parse: &crate::compiler::commands::Parse,
    upto: usize,
    line: &super::reading::Line<'_>,
) -> Option<String> {
    let c = parse.clauses[..upto]
        .iter()
        .rev()
        .find(|c| c.starts_with(&["execute", "as"]) || c.starts_with(&["execute", "on"]))?;
    if !c.starts_with(&["execute", "as"]) {
        return None;
    }
    let tok = c.arg("targets")?;
    line.names
        .iter()
        .find(|p| {
            p.name.kind == super::names::NameKind::Caught
                && line.text.get(p.at.clone()) == Some(tok)
        })
        .map(|p| p.name.id.clone())
}

/// **`DW1175`**: one refusal per lethal volume the content deals in which
/// nothing the content's functions hold harms (`dealt`), at the volume's
/// pointer, in declaration order. `built` asks, as the build can, that a
/// striking body be made inside the volume itself; before it, a striking body
/// anywhere counts for every volume.
pub fn nothing_harms(c: &Campaign, dealt: &Dealt, built: bool) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (i, v) in c.quests.content.lethal_volumes.iter().enumerate() {
        let id = v.id.as_str();
        let struck = if built {
            dealt.strikes_in.contains(id)
        } else {
            dealt.strikes
        };
        if v.dealt_by != DealtBy::Content || dealt.hurts.contains(id) || struck {
            continue;
        }
        out.push(Diagnostic::error(
            DW_HAZARD_NOTHING_HARMS,
            "quests",
            format!("/content/lethal_volumes/{i}/dealt_by"),
            format!(
                "lethal volume `{id}` is dealt by the content, and nothing in the campaign's \
                 functions harms in it: no `damage` clause aims at `{{{{caught:{id}}}}}` and no \
                 line makes a body that strikes{inside}. The engine emits no kill for a volume \
                 the content deals, so as declared it hurts nobody. Write the line that deals \
                 its harm (`execute as {{{{caught:{id}}}}} run damage @s 4 minecraft:on_fire`), \
                 or leave `dealt_by` out and let the engine deal it",
                inside = if built { " inside it" } else { "" },
            ),
        ));
    }
    out
}
