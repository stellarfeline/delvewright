//! **Holdings written by authored content** (spec-0148 §9): the judgement of
//! a write clause whose class is `holdings`, given its reading
//! ([`super::reading::WriteReading`]).
//!
//! | Form | The clause | Standing |
//! |---|---|---|
//! | `hand` | `give <players> <stack> [<count>]`, the stack and count literal | read as a `give-item` of that stack where the line is dated and addresses `@a` (or `@s` run as a member); otherwise possibly held, which is admitted only for an item the story never names |
//! | `take` | `clear <players> <item> [<count>]`, the item one bare id the story never names | read by footprint: content takes back only what content gave |
//! | `change-own` | `item … entity` on a selector that reaches only bodies the content made | the content's bodies are its own |
//!
//! The stack of a `hand` is held to the rules of a stack's components by the
//! one judgement of a key ([`super::components::verdict`]): a key no registry
//! holds is `DW1148`; a key a typed field of a stack owns is `DW1149`, with
//! `give-item` named as the surface that carries it; a key of any class but
//! `none` is `DW1149`; a `custom_data` key under the engine's prefix is
//! `DW1150`. Every other clause of the fact — `enchant`, `experience`,
//! `loot`, `recipe`, `item` on a block or a player — is `DW1149`.

use super::WriteClass;
use super::bodies::{DATE_IT, dated, is_who, not_read};
use super::components::{Verdict, key, verdict};
use super::forms::Form;
use super::function::{Cx, Finding, Said, location, reaches_proofs};
use super::reading::WriteReading;
use super::selector::{Engine, reach, snbt_entries};
use crate::compiler::authored::certainty::Who;

/// What a clause of this fact writes, in words.
pub const WRITES: &str = "changes what a player holds (Holdings)";

/// An item stack token read: its id and its components, each `(key, value)`,
/// split at the top level of the `[k=v,…]` list.
pub fn stack_of(token: &str) -> (String, Vec<(String, String)>) {
    let Some(open) = token.find('[') else {
        return (location(token), Vec::new());
    };
    let id = location(&token[..open]);
    let inner = token[open..]
        .trim()
        .strip_prefix('[')
        .and_then(|b| b.strip_suffix(']'))
        .unwrap_or("");
    let mut out = Vec::new();
    let (mut depth, mut quote, mut start) = (0i32, None::<char>, 0usize);
    let mut eq: Option<usize> = None;
    let mut push = |part: &str, eq: Option<usize>| {
        if let Some(e) = eq {
            out.push((
                part[..e].trim().to_string(),
                part[e + 1..].trim().to_string(),
            ));
        } else if !part.trim().is_empty() {
            out.push((part.trim().to_string(), String::new()));
        }
    };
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
            '=' if depth == 0 && eq.is_none() => eq = Some(i - start),
            ',' if depth == 0 => {
                push(&inner[start..i], eq.take());
                start = i + 1;
            }
            _ => {}
        }
    }
    push(&inner[start..], eq);
    (id, out)
}

/// **Judge one write clause of the fact**: the refusal it meets, or `None`
/// where it is read or bounded.
pub(super) fn judge(r: &WriteReading<'_>, said: &Said<'_>, cx: &Cx<'_>) -> Option<Finding> {
    let Some(row) = r.row else {
        return Some(reaches_proofs(WriteClass::Holdings, WRITES, said));
    };
    let who = r.targets.iter().find(|t| is_who(t))?;
    let executor = cx.scope.executor(cx.at);
    let reached = reach(who, &executor, &cx.scope.born);
    if row.forms.contains(&Form::ChangeOwn) {
        if reached.party {
            return Some(not_read(
                said,
                "a player's slots written by `item` are not read. Hand a stack with `give`, or \
                 the story's own `give-item`",
            ));
        }
        if reached.engine != Engine::None {
            return Some(super::harm::engine_body(said, &reached.engine));
        }
        return None;
    }
    if !reached.players_only {
        return Some(not_read(
            said,
            "it is read only where it addresses players alone",
        ));
    }
    if !r.value_literal() {
        return Some(not_read(said, "its item or count is not literal"));
    }
    if row.forms.contains(&Form::Take) {
        return take(r, said, cx);
    }
    hand(r, said, cx, who.tokens.as_slice(), &executor)
}

/// **A `hand`** (spec-0148 §9).
fn hand(
    r: &WriteReading<'_>,
    said: &Said<'_>,
    cx: &Cx<'_>,
    who: &[String],
    executor: &std::collections::BTreeSet<Who>,
) -> Option<Finding> {
    let token = r
        .values
        .iter()
        .find(|v| v.arg == "item")
        .and_then(|v| v.tokens.first())?;
    let (id, comps) = stack_of(token);
    for (raw, value) in &comps {
        let k = key(raw);
        let cd: Vec<String> = snbt_entries(value)
            .unwrap_or_default()
            .into_iter()
            .map(|(k, _)| k)
            .collect();
        match verdict(&k, &cd) {
            Verdict::Admitted => {}
            Verdict::Unknown => {
                return Some(Finding {
                    code: super::DW_AUTHORED_ID_UNKNOWN,
                    message: format!(
                        "`{}`: the stack carries `{raw}`, and the pinned 1.21.11 \
                         `data_component_type` registry holds no `{}`",
                        said.line, k.id
                    ),
                });
            }
            Verdict::Owned(field) => {
                return Some(not_read(
                    said,
                    &format!(
                        "the stack writes `{}`, a fact a stack's own `{field}` field holds, and a \
                         command has no field to put it in. Hand the stack with the story's \
                         `give-item` effect, its `{field}` written there",
                        k.id
                    ),
                ));
            }
            Verdict::Class(class) => {
                return Some(not_read(
                    said,
                    &format!(
                        "the stack carries `{}`, which `{}` classes `{}`: it can change what the \
                         proofs know a player holds, survives or reaches. Remove the component",
                        k.id,
                        super::components::TABLE,
                        class.word()
                    ),
                ));
            }
            Verdict::EngineKeys(keys) => {
                return Some(Finding {
                    code: super::DW_AUTHORED_ENGINE_STATE,
                    message: format!(
                        "`{}`: the stack's `custom_data` carries {}, under the prefix `{}` the \
                         engine writes its own mark with, so the line writes the engine's \
                         state. Name the key outside the prefix",
                        said.line,
                        keys.iter()
                            .map(|k| format!("`{k}`"))
                            .collect::<Vec<_>>()
                            .join(", "),
                        crate::compiler::reserved::CUSTOM_DATA_PREFIX
                    ),
                });
            }
        }
    }
    if !cx.scope.story_names(&id) {
        // No proof reads an item the story never names: possibly held.
        return None;
    }
    let party = who == ["@a"]
        || (who == ["@s"] && super::certainty::read_executor(executor) == Some(&Who::Member));
    if party && dated(cx) {
        if comps.is_empty() {
            return None;
        }
        return Some(not_read(
            said,
            &format!(
                "`{id}` is an item the story hands, asks for or reads, and the stack carries \
                 components: the supply reads a story item's stack as the `give-item` effect \
                 writes it. Hand it with the story's own `give-item`, its components written \
                 there, or hand it bare"
            ),
        ));
    }
    Some(not_read(
        said,
        &format!(
            "`{id}` is an item the story hands, asks for or reads, and this line hands it to \
             {}: the supply credits a stack only where it is certainly held. {DATE_IT}, \
             addressed to `@a`; or state the act that leaves it in the party's hands as a play \
             step's `yields`",
            if party {
                "the party at a time no proof can date"
            } else {
                "someone other than the whole party"
            }
        ),
    ))
}

/// **A `take`** (spec-0148 §9): read by footprint.
fn take(r: &WriteReading<'_>, said: &Said<'_>, cx: &Cx<'_>) -> Option<Finding> {
    let token = r
        .values
        .iter()
        .find(|v| v.arg == "item")
        .and_then(|v| v.tokens.first())?;
    let bare = !token.starts_with('#') && !token.contains(['[', '{']) && token != "*";
    if !bare {
        return Some(not_read(
            said,
            "a `clear` is read only of one bare item id: by tag, by component or of every \
             item, it may take a stack the story hands",
        ));
    }
    if cx.scope.story_names(token) {
        return Some(not_read(
            said,
            &format!(
                "`{}` is an item the story hands, asks for or reads, and content takes back \
                 only what content gave. Take it with the story's own surface (an `interact` \
                 that `takes_item`)",
                location(token)
            ),
        ));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_commands_stack_is_read_into_its_components() {
        let (id, c) = stack_of("stick[custom_name='a=b',minecraft:custom_data={dw_x:1b,own:2}]");
        assert_eq!(id, "minecraft:stick");
        let keys: Vec<&str> = c.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, ["custom_name", "minecraft:custom_data"]);
        assert_eq!(
            stack_of("minecraft:apple"),
            ("minecraft:apple".to_string(), vec![])
        );
    }
}
