//! **Bodies written by authored content** (spec-0148 §8): the judgement of
//! a write clause whose class is `bodies`, given its reading
//! ([`super::reading::WriteReading`]) and whom its selector reaches
//! ([`super::selector`]).
//!
//! | Form | The clause | Standing |
//! |---|---|---|
//! | `make` | `summon <type> <pos> [<data>]`, the position named or offset, the data literal | read: a body of that type, of the class its row gives (spec-0148 §8.4) |
//! | `strike-here` | `summon minecraft:lightning_bolt <pos>`, no data, a dated line | read as the `lightning` effect at that place |
//! | `strike` | a `make` of a type whose row `strikes` | [`super::harm::strike`] |
//! | `put-body` | `teleport` of one NPC's or actor's `{{body:…}}` to a named or offset place | the form is recognised and refused (`DW1149`) until the account of where an engine body stands takes a post with no walked leg |
//! | `affect-party` | `effect give` to players only, the effect and its seconds literal, a dated line | read as the `give-effect` effect |
//! | `turn-party` | `rotate` of players only | nothing a proof reads |
//! | `change-own` | any row's clause on a selector that reaches only bodies the content made | the content's bodies are its own |
//!
//! Refused: a write whose selector may reach a body the engine owns other
//! than by its name, any write of an engine body but `put-body`, and a
//! `teleport` of a wave (`DW1150`); a member moved alone, the whole party
//! moved (`put-party`, not entered: the `teleport` effect's lines keep a member
//! under a cutscene camera and seat each member on a cell of their own, which
//! an authored line does not), any other write of a player, a write at a
//! computed or literal place, a value that is not literal, and a
//! `strike-here` or `affect-party` that is not dated (`DW1149`); a body that
//! runs commands, and a falling block that lays a block the admission audit
//! forbids or carries a block entity's data (`DW0731`). A body whose row
//! changes blocks is `DW1149` in this step: the frame its row states enters
//! the account of what a cell may hold, which this step does not write. A
//! solid body is admitted: where it may stand is a frame, derived once the
//! world is walked (`sculk::solid_body_frames`), and one whose reach nothing
//! bounds is `DW1149` there.

use delvewright_dsl::{DwCode, ExitTier};

use super::WriteClass;
use super::forms::{Form, TargetArg};
use super::function::{Cx, Finding, Said, reaches_proofs};
use super::reading::{Target, TargetKind, WriteReading};
use super::selector::{Engine, reach, snbt_entries};
use crate::compiler::bodyclass::{ChangesBlocks, Harms, body_class};

/// `DW0731` (spec-0148 §12, its authored arm): an authored write that makes
/// a body that runs commands (a command block or spawner minecart), or a
/// falling block that lays a command block or a structure block, or carries
/// a block entity's data — the code-injection vectors the admission audit
/// refuses in a piece. The one code the audit declares
/// ([`crate::admit::diag::DW_FORBIDDEN`]), tiered for the build.
pub const DW_AUTHORED_FORBIDDEN: DwCode = DwCode::new(
    crate::admit::diag::DW_FORBIDDEN,
    ExitTier::Build,
    delvewright_dsl::Kind::Danger,
);

/// What a clause of this fact writes, in words.
pub const WRITES: &str = "moves, makes or changes a body (Bodies)";

/// The entity a lightning strike is.
pub const BOLT: &str = "minecraft:lightning_bolt";

/// A refusal of the fact's own, as `DW1149`, with the reason.
pub(super) fn not_read(said: &Said<'_>, why: &str) -> Finding {
    Finding {
        code: super::DW_AUTHORED_WRITE_REACHES_PROOFS,
        message: format!(
            "`{}`: the clause `{}` is not read: {why}",
            said.line, said.path
        ),
    }
}

/// The remedy for a write the story would need dated.
pub(super) const DATE_IT: &str = "Write it as a plain line — no `execute` but `execute \
     positioned {{pos:…}} run`, no `return` before it — in a function a `run` effect with no \
     `audience` and no `in`, or addressed to the party, names, or one such a function calls \
     with a bare `function`, and which nothing else runs";

/// Whether a target is a selector argument (not a position).
pub(super) fn is_who(t: &Target) -> bool {
    t.arg == TargetArg::Executor || (t.tokens.len() == 1 && t.arg != TargetArg::Source)
}

/// Whether a target is a place a body can be put at: named or offset.
pub(super) fn placed(t: Option<&Target>) -> bool {
    t.is_some_and(|t| matches!(t.kind, TargetKind::Named | TargetKind::Offset))
}

/// Whether the line is dated: a certain line in a function reached certainly
/// from a `run`, and run no other way.
pub(super) fn dated(cx: &Cx<'_>) -> bool {
    cx.at.is_some_and(|(f, n)| cx.scope.certainty.dated(f, n))
}

/// **Judge one write clause of the fact**: the refusal it meets, or `None`
/// where it is read or bounded.
pub(super) fn judge(r: &WriteReading<'_>, said: &Said<'_>, cx: &Cx<'_>) -> Option<Finding> {
    let Some(row) = r.row else {
        return Some(reaches_proofs(WriteClass::Bodies, WRITES, said));
    };
    if row.forms.contains(&Form::Make) {
        return make(r, said, cx);
    }
    let Some(who) = r.targets.iter().find(|t| is_who(t)) else {
        return Some(reaches_proofs(WriteClass::Bodies, WRITES, said));
    };
    let executor = cx.scope.executor(cx.at);
    let reached = reach(who, &executor, &cx.scope.born);
    let place = r.targets.iter().find(|t| !is_who(t));
    if place.is_some_and(|t| t.kind == TargetKind::Literal) {
        return Some(not_read(
            said,
            "its place is written as numbers, and a coordinate is the compiler's: name the \
             place `{{pos:…}}`, or offset from one under `execute positioned {{pos:…}} run`",
        ));
    }
    match &reached.engine {
        Engine::Named(id) => {
            let put = row.forms.contains(&Form::PutBody) && cx.scope.one_body.contains(id);
            if put && placed(place) {
                // `put-body` is the form's reading (spec-0148 §8.3), and the one
                // account of where an engine body stands (`compiler::presence`,
                // the posts `DW0896` reads) does not take a post with no walked
                // leg yet: until it does, a proof resting on the body's place
                // would read the place it no longer stands at.
                return Some(not_read(
                    said,
                    "an NPC or an actor put somewhere by a line is not yet entered in the \
                     account of where an engine body stands, and the proofs that read the \
                     body's place would read the one it left. Move it with the story's own \
                     `move-npc` or `move-actor`",
                ));
            }
            if put {
                return Some(not_read(
                    said,
                    "a body is put at a place named `{{pos:…}}`, or offset from one under \
                     `execute positioned {{pos:…}} run`, and this place is computed when the \
                     line runs or written as numbers",
                ));
            }
            return Some(super::harm::engine_body(said, &reached.engine));
        }
        Engine::May => return Some(super::harm::engine_body(said, &reached.engine)),
        Engine::None => {}
    }
    if reached.party {
        if row.forms.contains(&Form::AffectParty) && reached.players_only {
            return affect_party(r, said);
        }
        if row.forms.contains(&Form::TurnParty) && reached.players_only {
            return None;
        }
        if row.forms.contains(&Form::PutParty) && who.tokens == ["@a"] {
            return Some(not_read(
                said,
                "the whole party moved by a line is not entered: the `teleport` effect keeps a \
                 member watching a cutscene under the camera and seats each member on a cell of \
                 their own, which a `teleport @a` does not, and the proofs rest on both. Move \
                 the party with the story's own `teleport` effect, `from: party`",
            ));
        }
        let what = if said.path.starts_with("teleport") {
            "a member moved alone, or the party by a selector, is a state the model does not \
             hold: where the party can be is what every reach proof is made of. Move the party \
             with the story's own `teleport` effect"
        } else {
            "a player written so (an effect cleared, an attribute, a mount, the data or the slots \
             of a player) is not read. Use the story's own effect for it"
        };
        return Some(not_read(said, what));
    }
    // Only bodies the content made, or nobody.
    None
}

/// **`affect-party`** (spec-0148 §8.3): the effect and its seconds literal, on
/// a line that is dated.
fn affect_party(r: &WriteReading<'_>, said: &Said<'_>) -> Option<Finding> {
    if !r.value_literal() {
        return Some(not_read(said, "its effect or numbers are not literal"));
    }
    if !r.values.iter().any(|v| v.arg == "seconds") {
        return Some(not_read(
            said,
            "an effect given to the party is read with its seconds written \
             (`effect give @a <effect> <seconds> [<amplifier>] [<hideParticles>]`), as the \
             `give-effect` effect writes it",
        ));
    }
    // Undated, it is bounded: taken as given anywhere the party can stand and
    // at any time by the proofs it can only hurt (`compiler::blind`), and
    // leaned on by no claim (spec-0148 §8.3, [`read_effect`]).
    None
}

/// **A `make`** (spec-0148 §8.3, §8.4, §10).
fn make(r: &WriteReading<'_>, said: &Said<'_>, cx: &Cx<'_>) -> Option<Finding> {
    let entity = r.values.iter().find(|v| v.arg == "entity");
    let nbt = r.values.iter().find(|v| v.arg == "nbt");
    let Some(ty) = entity.filter(|v| v.literal).and_then(|v| v.tokens.first()) else {
        return Some(not_read(said, "the type it makes is not literal"));
    };
    let ty = super::function::location(ty);
    if nbt.is_some_and(|v| !v.literal) {
        return Some(not_read(said, "its data is not literal"));
    }
    let data = nbt.map(|v| v.tokens.join(" "));
    if let Some(f) = forbidden(&ty, data.as_deref(), said) {
        return Some(f);
    }
    if ty == BOLT && data.is_none() {
        // `strike-here`: read as the `lightning` effect at that place.
        if !placed(r.targets.first()) {
            return Some(not_read(
                said,
                "a lightning strike is read at a place named `{{pos:…}}`, or offset from one \
                 under `execute positioned {{pos:…}} run`",
            ));
        }
        // Undated, it is bounded: taken as striking at its place at any time
        // by the proofs it can only hurt (`compiler::lightning`), and leaned
        // on by no claim (spec-0148 §8.3, [`read_effect`]).
        return None;
    }
    if body_class(&ty).harms == Harms::Strikes {
        return super::harm::strike(r, said, cx).err();
    }
    // spec-0148 §5.2: a body made at a computed place inside its function's
    // frame may be made in any cell of the frame.
    let framed = super::frames::covers(r) && cx.scope.frame_of(cx.at).is_some();
    if !placed(r.targets.first()) && !framed {
        return Some(not_read(
            said,
            "a body is made at a place named `{{pos:…}}`, or offset from one under `execute \
             positioned {{pos:…}} run`; at a place computed when the line runs, or written as \
             numbers, it could be anywhere. A place computed when the line runs is bounded by \
             a frame of the function (`frames[]`) naming every place it may be made in",
        ));
    }
    for (ty, _) in bodies_made(&ty, data.as_deref()) {
        let class = body_class(&ty);
        if class.harms == Harms::Strikes {
            return Some(not_read(
                said,
                &format!("it carries `{ty}`, a body that strikes, as a passenger"),
            ));
        }
        if matches!(class.changes_blocks, ChangesBlocks::Yes { .. }) {
            return Some(not_read(
                said,
                &format!(
                    "the body table (`crates/delvec/data/body-classes-1.21.11.tsv`) says a \
                     `{ty}` changes blocks, and the frame of what it may lay is not entered in \
                     the account of what a cell may hold. Make a body whose row changes none"
                ),
            ));
        }
    }
    None
}

/// **The story effect a clause judged clean is read as** (spec-0148 §11),
/// where it is one and its line is dated: a `strike-here` as `lightning` at
/// its place, an `affect-party` as `give-effect`, a `hand` of the whole party
/// as `give-item` of its stack. `None` for every other clause — a read form a
/// proof reads nothing of (`make`, `put-body`, `turn-party`, `change-own`,
/// `take`, a `hand` of an item no story names), and every bounded one.
pub(super) fn read_as(r: &WriteReading<'_>, cx: &Cx<'_>) -> Option<delvewright_dsl::QuestEffect> {
    if !dated(cx) {
        return None;
    }
    read_effect(r, cx)
}

/// **The stack a `hand` judged clean may put in a member's hands**, as a
/// `give-item` of it, whatever its date and whomever it addresses
/// (spec-0148 §9): the bounded reading of a `hand` [`read_as`] does not read,
/// which no claim leans on and which the account of what a member may hold
/// takes as possibly held. `None` for any other clause.
pub(super) fn possibly_handed(r: &WriteReading<'_>) -> Option<delvewright_dsl::QuestEffect> {
    if !r.row?.forms.contains(&Form::Hand) {
        return None;
    }
    let v = r.values.iter().find(|v| v.arg == "item")?;
    if !v.literal {
        return None;
    }
    let (item, _) = super::holdings::stack_of(v.tokens.first()?);
    serde_json::from_value(serde_json::json!({"type": "give-item", "item": item, "count": 1})).ok()
}

/// **The story effect a clause judged clean stands for, dated or not**: what
/// [`read_as`] reads a dated line as. For an undated `strike-here` or
/// `affect-party` it is the bounded reading (spec-0148 §8.3), never installed
/// under the `run`: the proofs it can only hurt take it as fired anywhere the
/// party can stand and at any time (`Campaign::bounded_effects`).
pub(super) fn read_effect(
    r: &WriteReading<'_>,
    cx: &Cx<'_>,
) -> Option<delvewright_dsl::QuestEffect> {
    use serde_json::json;
    let row = r.row?;
    let value = |arg: &str| {
        r.values
            .iter()
            .find(|v| v.arg == arg)
            .and_then(|v| v.tokens.first())
            .cloned()
    };
    let doc = if row.forms.contains(&Form::Make) {
        let ty = super::function::location(&value("entity")?);
        if ty != BOLT || value("nbt").is_some() {
            return None;
        }
        let t = r.targets.first()?;
        let (anchor, offset) = match (&t.name, t.kind) {
            (Some((super::names::NameKind::Pos, id)), TargetKind::Named) => (id.clone(), [0; 3]),
            (_, TargetKind::Offset) => (r.positioned.clone()?, t.offset?),
            _ => return None,
        };
        json!({"type": "lightning", "at": {"anchor": anchor, "offset": offset}})
    } else if row.forms.contains(&Form::AffectParty) || row.forms.contains(&Form::Hand) {
        let who = r.targets.iter().find(|t| is_who(t))?;
        let executor = cx.scope.executor(cx.at);
        let reached = reach(who, &executor, &cx.scope.born);
        if !(reached.party && reached.players_only) {
            return None;
        }
        if row.forms.contains(&Form::Hand) {
            let whole = who.tokens == ["@a"]
                || (who.tokens == ["@s"]
                    && super::certainty::read_executor(&executor)
                        == Some(&super::certainty::Who::Member));
            let (item, comps) = super::holdings::stack_of(&value("item")?);
            if !whole || !comps.is_empty() || !cx.scope.story_names(&item) {
                return None;
            }
            let count: u32 = value("count").map_or(Some(1), |c| c.parse().ok())?;
            json!({"type": "give-item", "item": item, "count": count})
        } else {
            let seconds: u32 = value("seconds")?.parse().ok()?;
            let mut d = json!({
                "type": "give-effect",
                "effect": super::function::location(&value("effect")?),
                "seconds": seconds,
            });
            if let Some(a) = value("amplifier") {
                d["amplifier"] = json!(a.parse::<u32>().ok()?);
            }
            if let Some(h) = value("hideParticles") {
                d["hide_particles"] = json!(h.parse::<bool>().ok()?);
            }
            d
        }
    } else {
        return None;
    };
    serde_json::from_value(doc).ok()
}

/// **The type a `make` at a computed place makes** (spec-0148 §5.2), where
/// a frame covers the clause and its type is literal and no lightning
/// strike: the body may be made in any cell of the frame.
pub(super) fn made_in_frame(r: &WriteReading<'_>) -> Option<String> {
    if !super::frames::covers(r) || r.class != WriteClass::Bodies {
        return None;
    }
    let v = r.values.iter().find(|v| v.arg == "entity")?;
    if !v.literal {
        return None;
    }
    let ty = super::function::location(v.tokens.first()?);
    (ty != BOLT).then_some(ty)
}

/// **Where a `make` puts its body** (spec-0148 §8.3): its type and its
/// place as a mark, where the clause is a `make` at a named or offset place
/// of a literal type that is no lightning strike; `None` otherwise.
pub(super) fn made(r: &WriteReading<'_>) -> Option<(String, delvewright_dsl::Mark)> {
    if !r.row?.forms.contains(&Form::Make) {
        return None;
    }
    let v = r.values.iter().find(|v| v.arg == "entity")?;
    if !v.literal {
        return None;
    }
    let ty = super::function::location(v.tokens.first()?);
    if ty == BOLT {
        return None;
    }
    let t = r.targets.first()?;
    let (anchor, offset) = match (&t.name, t.kind) {
        (Some((super::names::NameKind::Pos, id)), TargetKind::Named) => (id.clone(), [0; 3]),
        (_, TargetKind::Offset) => (r.positioned.clone()?, t.offset?),
        _ => return None,
    };
    let mark =
        serde_json::from_value(serde_json::json!({"anchor": anchor, "offset": offset})).ok()?;
    Some((ty, mark))
}

/// **The form a clause judged clean is read in** (spec-0148 §8.3, §9, §10),
/// where its row names more than one: what the ledger's row says.
pub(super) fn form_of(r: &WriteReading<'_>, cx: &Cx<'_>) -> &'static str {
    let Some(row) = r.row else {
        return "-";
    };
    if row.forms.contains(&Form::Make) {
        let ty = r
            .values
            .iter()
            .find(|v| v.arg == "entity")
            .and_then(|v| v.tokens.first())
            .map(|t| super::function::location(t))
            .unwrap_or_default();
        let data = r.values.iter().any(|v| v.arg == "nbt");
        return if ty == BOLT && !data {
            Form::StrikeHere.word()
        } else if body_class(&ty).harms == Harms::Strikes {
            Form::Strike.word()
        } else {
            Form::Make.word()
        };
    }
    if row.forms.contains(&Form::Hurt)
        && r.targets.first().is_some_and(|t| t.tokens == ["@s"])
        && super::harm::caught_as(cx.parse, r.clause, cx.line).is_some()
    {
        return Form::Hurt.word();
    }
    let who = r.targets.iter().find(|t| is_who(t));
    let players = who.is_some_and(|w| {
        let reached = reach(w, &cx.scope.executor(cx.at), &cx.scope.born);
        reached.party && reached.players_only
    });
    for f in [Form::AffectParty, Form::TurnParty, Form::Hand, Form::Take] {
        if row.forms.contains(&f) && players {
            return f.word();
        }
    }
    if row.forms.contains(&Form::PutBody) && who.is_some_and(|w| w.kind == TargetKind::Named) {
        return Form::PutBody.word();
    }
    Form::ChangeOwn.word()
}

/// Every body a `make` brings into the world: the type, and each passenger
/// its data names, at any depth, with their data.
pub fn bodies_made(ty: &str, data: Option<&str>) -> Vec<(String, Option<String>)> {
    let mut out = vec![(ty.to_string(), data.map(str::to_string))];
    let Some(entries) = data.and_then(snbt_entries) else {
        return out;
    };
    for (k, v) in entries {
        if k != "Passengers" {
            continue;
        }
        for p in list_items(&v) {
            let pe = snbt_entries(&p).unwrap_or_default();
            let id = pe
                .iter()
                .find(|(k, _)| k == "id")
                .map(|(_, v)| unquote(v))
                .unwrap_or_default();
            out.extend(bodies_made(&super::function::location(&id), Some(&p)));
        }
    }
    out
}

fn unquote(s: &str) -> String {
    s.trim().trim_matches(['"', '\'']).to_string()
}

/// The top-level items of an SNBT list.
fn list_items(list: &str) -> Vec<String> {
    let Some(inner) = list
        .trim()
        .strip_prefix('[')
        .and_then(|r| r.strip_suffix(']'))
    else {
        return Vec::new();
    };
    let (mut depth, mut quote, mut start) = (0i32, None::<char>, 0usize);
    let mut out = Vec::new();
    for (i, ch) in inner.char_indices() {
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '{' | '[' => depth += 1,
            '}' | ']' => depth -= 1,
            ',' if depth == 0 => {
                out.push(inner[start..i].trim().to_string());
                start = i + 1;
            }
            _ => {}
        }
    }
    let last = inner[start..].trim();
    if !last.is_empty() {
        out.push(last.to_string());
    }
    out
}

/// **`DW0731`'s authored arm**: a body that runs commands, or a falling block
/// that lays a block the admission audit forbids or a block entity's data.
fn forbidden(ty: &str, data: Option<&str>, said: &Said<'_>) -> Option<Finding> {
    for (ty, data) in bodies_made(ty, data) {
        if body_class(&ty).runs_commands {
            return Some(Finding {
                code: DW_AUTHORED_FORBIDDEN,
                message: format!(
                    "`{}`: it makes a `{ty}`, which the body table says runs commands or makes \
                     bodies of its own — a code-injection vector the admission audit refuses \
                     in a piece. Make a body that runs none",
                    said.line
                ),
            });
        }
        if ty != "minecraft:falling_block" {
            continue;
        }
        let Some(entries) = data.as_deref().and_then(snbt_entries) else {
            continue;
        };
        for (k, v) in &entries {
            if k == "TileEntityData" || k == "block_entity_data" {
                return Some(Finding {
                    code: DW_AUTHORED_FORBIDDEN,
                    message: format!(
                        "`{}`: the falling block carries a block entity's data (`{k}`), which \
                         lays whatever the data says where it lands. Make it with its \
                         `BlockState` alone",
                        said.line
                    ),
                });
            }
            if k == "BlockState" {
                let name = snbt_entries(v)
                    .unwrap_or_default()
                    .into_iter()
                    .find(|(k, _)| k == "Name")
                    .map(|(_, v)| unquote(&v))
                    .unwrap_or_default();
                if crate::admit::audit::hard_forbidden_block(&name) {
                    return Some(Finding {
                        code: DW_AUTHORED_FORBIDDEN,
                        message: format!(
                            "`{}`: the falling block lays `{name}`, a block the admission audit \
                             refuses in a piece. Lay a block that runs nothing",
                            said.line
                        ),
                    });
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_makes_passengers_are_made_too() {
        let made = bodies_made(
            "minecraft:pig",
            Some(
                r#"{Tags:["isle_crab"],Passengers:[{id:"minecraft:zombie"},{id:"minecraft:command_block_minecart",Passengers:[{id:arrow}]}]}"#,
            ),
        );
        let ids: Vec<&str> = made.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(
            ids,
            [
                "minecraft:pig",
                "minecraft:zombie",
                "minecraft:command_block_minecart",
                "minecraft:arrow"
            ]
        );
    }
}
