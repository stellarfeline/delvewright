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

use std::collections::{BTreeMap, BTreeSet};

use delvewright_dsl::{Campaign, DealtBy};
use serde_json::Value;

use super::certainty::{Certainty, Program, When, Who, certainty};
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
    /// The frame of each function a frame bounds (spec-0148 §5.2).
    pub frames: BTreeMap<String, delvewright_dsl::frame::Frame>,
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
            frames: c
                .quests
                .content
                .frames
                .iter()
                .map(|f| (f.function.clone(), f.clone()))
                .collect(),
        }
    }

    /// The frame of the function line `at` stands in, where one bounds it.
    pub fn frame_of(&self, at: Option<(&str, usize)>) -> Option<&delvewright_dsl::frame::Frame> {
        self.frames.get(at?.0)
    }

    /// The boxes the frame of the function line `at` stands in resolves to
    /// at the build; `None` at validate, where no place resolves, or where no
    /// frame bounds the function.
    pub fn frame_boxes(&self, at: Option<(&str, usize)>) -> Option<Vec<([i32; 3], [i32; 3])>> {
        let plan = self.plan?;
        let f = self.frame_of(at)?;
        Some(
            f.within
                .iter()
                .filter_map(|p| super::frames::place_ref_box(plan, p))
                .collect(),
        )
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
