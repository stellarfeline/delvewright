//! **Harm written by authored content** (spec-0148 §10): the judgement of
//! a write clause whose class is `harm`, given its reading
//! ([`super::reading::WriteReading`]).
//!
//! Each fact's judgement lives in a file of its own, so the round that enters
//! its forms changes only this file. In this step every clause of the fact is
//! refused as spec-0144 left it (`DW1149`): round 6 of spec-0148 ("Bodies, holdings and harm are read")
//! reads the forms of §10 (`hurt`, `strike`).

use delvewright_dsl::{Campaign, DealtBy, Diagnostic, DwCode, ExitTier};

use super::WriteClass;
use super::function::{Finding, Said, reaches_proofs};
use super::reading::WriteReading;

delvewright_dsl::dw_code! {
    /// `DW1175` (spec-0148 §10, §12): a lethal volume the content deals in
    /// which nothing harms — no `damage` clause of the campaign's functions
    /// aims at its `{{caught:…}}` name, and no clause makes a body whose row
    /// `strikes`. A declared thing that does nothing (ADR-0041 §4.8).
    pub const DW_HAZARD_NOTHING_HARMS: DwCode = DwCode::new("DW1175", ExitTier::Build);
}

/// What a clause of this fact writes, in words.
pub const WRITES: &str = "harms a body (Harm)";

/// **Judge one write clause of the fact**: the refusal it meets, or `None`
/// where it is read or bounded.
pub(super) fn judge(_reading: &WriteReading<'_>, said: &Said<'_>) -> Option<Finding> {
    Some(reaches_proofs(WriteClass::Harm, WRITES, said))
}

/// **What a line deals of the hazards the content deals** (spec-0148 §10),
/// as `DW1175` counts it: the `caught` ids a `hurt`-shaped clause aims at,
/// and whether a clause makes a body whose row `strikes`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Dealt {
    /// The volumes, by id, some `damage` clause aims at through their
    /// `caught` name: as its target, or as the line's own `execute as` when
    /// the target is `@s`.
    pub hurts: std::collections::BTreeSet<String>,
    /// Whether some clause makes a body the body table classes `strikes`.
    /// Which volume holds it is a fact of the built world (`DW1174`'s build
    /// arm), so it is counted for the campaign, not per volume.
    pub strikes: bool,
}

impl Dealt {
    /// Add what one parse of a line deals, from its readings.
    pub fn add(
        &mut self,
        parse: &crate::compiler::commands::Parse,
        readings: &[WriteReading<'_>],
        line: &super::reading::Line<'_>,
    ) {
        use super::forms::Form;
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
                self.strikes |= harms == crate::compiler::bodyclass::Harms::Strikes;
            }
        }
    }
}

/// The `caught` id the last `execute as` before clause `upto` names, when
/// its selector is one `caught` name.
fn caught_as(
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
/// pointer, in declaration order.
pub fn nothing_harms(c: &Campaign, dealt: &Dealt) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (i, v) in c.quests.content.lethal_volumes.iter().enumerate() {
        if v.dealt_by != DealtBy::Content || dealt.hurts.contains(v.id.as_str()) || dealt.strikes {
            continue;
        }
        out.push(Diagnostic::error(
            DW_HAZARD_NOTHING_HARMS,
            "quests",
            format!("/content/lethal_volumes/{i}/dealt_by"),
            format!(
                "lethal volume `{id}` is dealt by the content, and nothing in the campaign's \
                 functions harms in it: no `damage` clause aims at `{{{{caught:{id}}}}}` and no \
                 line makes a body that strikes. The engine emits no kill for a volume the \
                 content deals, so as declared it hurts nobody. Write the line that deals its \
                 harm (`execute as {{{{caught:{id}}}}} run damage @s 4 minecraft:on_fire`), or \
                 leave `dealt_by` out and let the engine deal it",
                id = v.id.as_str()
            ),
        ));
    }
    out
}
