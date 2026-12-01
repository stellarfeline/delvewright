//! **What a write of bodies, holdings or harm is judged against beyond its own
//! line** (spec-0148 §2.2, §8–§10): the certainty and executor of every
//! authored line ([`super::certainty`]), the born tags ([`super::selector`]),
//! the bodies a name stands for one of, the items the story names, the
//! volumes the content deals, and — at the build — the plan a named place
//! resolves in.
//!
//! [`Scope::of`] reads a campaign's documents and its functions once; every
//! line of every function is then judged against the one scope, so the
//! executor of a line's `@s` and whether its write is dated are the same
//! answer wherever they are asked.

use std::collections::BTreeSet;

use delvewright_dsl::{Campaign, DealtBy, EffectAudience, QuestEffect, Verb};
use serde_json::Value;

use super::certainty::{Certainty, Program, RunAudience, RunDoor, When, Who, certainty};
use super::names::NameKind;
use super::selector::born_tags;
use crate::compiler::commands::CommandTree;
use crate::compiler::plan::Plan;

/// **The scope a write of the three facts is judged in.**
#[derive(Default)]
pub struct Scope<'p> {
    /// When each authored line runs, and as whom.
    pub certainty: Certainty,
    /// The born tags (spec-0148 §8.2).
    pub born: BTreeSet<String>,
    /// The `body` ids that stand for one body: every NPC's and actor's.
    pub one_body: BTreeSet<String>,
    /// Every item the story hands, asks for or reads, namespaced (spec-0148
    /// §9): the items of every stack [`delvewright_dsl::for_each_stack`]
    /// enumerates, of every objective, and of every `holding` atom.
    pub story_items: BTreeSet<String>,
    /// The lethal volumes the content deals, by id.
    pub content_volumes: BTreeSet<String>,
    /// The plan, at the build: where a named place resolves.
    pub plan: Option<&'p Plan<'p>>,
}

impl<'p> Scope<'p> {
    /// **The scope of a campaign's functions** (`program`), read once.
    pub fn of(c: &Campaign, program: &Program<'_>, plan: Option<&'p Plan<'p>>) -> Scope<'p> {
        let tree = CommandTree::pinned();
        let certainty = certainty(program, tree);
        let born = born_tags(program, tree, &certainty);
        Scope {
            born,
            certainty,
            one_body: c
                .npcs
                .content
                .npcs
                .iter()
                .map(|n| n.id.as_str().to_string())
                .chain(
                    c.quests
                        .content
                        .actors
                        .iter()
                        .map(|a| a.id.as_str().to_string()),
                )
                .collect(),
            story_items: story_items(c),
            content_volumes: c
                .quests
                .content
                .lethal_volumes
                .iter()
                .filter(|v| v.dealt_by == DealtBy::Content)
                .map(|v| v.id.as_str().to_string())
                .collect(),
            plan,
        }
    }

    /// Who `@s` is on line `line` of `function`; nothing where the line is
    /// judged outside a function.
    pub fn executor(&self, at: Option<(&str, usize)>) -> BTreeSet<Who> {
        match at {
            Some((f, n)) => self.certainty.executor(f, n),
            None => BTreeSet::new(),
        }
    }

    /// When a write on line `line` of `function` happens; uncertain outside a
    /// function.
    pub fn when(&self, at: Option<(&str, usize)>) -> When {
        match at {
            Some((f, n)) => self.certainty.when(f, n),
            None => When::Uncertain(None),
        }
    }

    /// Whether the story names `item` (namespaced or not).
    pub fn story_names(&self, item: &str) -> bool {
        self.story_items.contains(&super::function::location(item))
    }

    /// The cell a `pos` name resolves to in the built world, at the build.
    pub fn point(&self, id: &str) -> Option<[i32; 3]> {
        let text = super::names::expand(self.plan?, NameKind::Pos, id).ok()?;
        let v: Vec<i32> = text
            .split_whitespace()
            .filter_map(|t| t.parse().ok())
            .collect();
        (v.len() == 3).then(|| [v[0], v[1], v[2]])
    }
}

/// **Every item the story names** (spec-0148 §9), namespaced.
pub fn story_items(c: &Campaign) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = BTreeSet::new();
    delvewright_dsl::for_each_stack(c, &mut |at| {
        out.insert(super::function::location(&at.stack.item));
    });
    for q in &c.quests.content.quests {
        for o in &q.objectives {
            if let Ok(v) = serde_json::to_value(o) {
                items_in(&v, &mut out);
            }
        }
    }
    let table = crate::compiler::condition::table_of(c);
    for r in table.iter() {
        out.extend(r.items().into_iter().map(super::function::location));
    }
    out
}

/// The values of every `item` and `requires_item` key in a document.
fn items_in(v: &Value, out: &mut BTreeSet<String>) {
    match v {
        Value::Object(o) => {
            for (k, x) in o {
                match (k.as_str(), x) {
                    ("item" | "requires_item", Value::String(s)) => {
                        out.insert(super::function::location(s));
                    }
                    _ => items_in(x, out),
                }
            }
        }
        Value::Array(a) => a.iter().for_each(|x| items_in(x, out)),
        _ => {}
    }
}

/// **Every `run` effect of a campaign, with whom it addresses** (spec-0148
/// §2.2): at every effect root and any nesting depth, by the effect's pointer.
pub fn run_doors(c: &Campaign) -> Vec<RunDoor> {
    fn descend(path: String, eff: &QuestEffect, out: &mut Vec<RunDoor>) {
        if let Verb::Run { function, .. } = &eff.verb {
            out.push(RunDoor {
                at: path.clone(),
                function: function.clone(),
                audience: audience_of(eff),
            });
        }
        for (pseg, _key, list) in eff.nested_effect_lists_labeled() {
            for (j, inner) in list.iter().enumerate() {
                descend(format!("{path}/{pseg}/{j}"), inner, out);
            }
        }
    }
    let mut out = Vec::new();
    delvewright_dsl::for_each_effect_root(c, &mut |site, effs| {
        for (i, eff) in effs.iter().enumerate() {
            descend(format!("{}:{}/{i}", site.stage, site.path), eff, &mut out);
        }
    });
    out
}

/// Whom a `run` effect addresses (spec-0144 §9).
pub fn audience_of(eff: &QuestEffect) -> RunAudience {
    match (&eff.audience, &eff.within) {
        (None, None) => RunAudience::Bundle,
        (Some(EffectAudience::Party), None) => RunAudience::Party,
        (Some(EffectAudience::Wave(w)), _) => RunAudience::Bodies(vec![w.as_str().to_string()]),
        (Some(EffectAudience::Body(a)), _) => RunAudience::Bodies(vec![a.as_str().to_string()]),
        (Some(EffectAudience::Npc(n)), _) => RunAudience::Bodies(vec![n.as_str().to_string()]),
        (Some(EffectAudience::Bodies(keys)), _) => RunAudience::Bodies(
            keys.iter()
                .map(|k| match k {
                    delvewright_dsl::BodyKey::Npc(n) => n.npc.as_str().to_string(),
                    delvewright_dsl::BodyKey::Actor(a) => a.actor.as_str().to_string(),
                })
                .collect(),
        ),
        _ => RunAudience::Players,
    }
}

/// The function an advancement's reward runs, as written.
pub fn reward_of(v: &Value) -> Option<String> {
    v.get("rewards")?
        .get("function")?
        .as_str()
        .map(str::to_string)
}

/// Every function an enchantment's `run_function` effects name, as written.
pub fn enchantment_runs(v: &Value) -> Vec<String> {
    fn walk(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::Object(o) => {
                let ty = o.get("type").and_then(Value::as_str);
                if matches!(ty, Some("minecraft:run_function" | "run_function"))
                    && let Some(f) = o.get("function").and_then(Value::as_str)
                {
                    out.push(f.to_string());
                }
                o.values().for_each(|x| walk(x, out));
            }
            Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(v, &mut out);
    out
}

/// The values of a function tag, as written.
pub fn tag_values(v: &Value) -> Vec<String> {
    v.get("values")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|x| match x {
            Value::String(s) => Some(s.clone()),
            Value::Object(o) => o.get("id").and_then(Value::as_str).map(str::to_string),
            _ => None,
        })
        .collect()
}
