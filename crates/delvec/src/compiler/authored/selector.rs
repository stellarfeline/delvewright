//! **Whom a selector reaches** (spec-0148 §8.2, under ADR-0041 §4.10 item 6),
//! and the tags content gives the bodies it makes.
//!
//! Judged from a selector's parsed arguments ([`Selector::terms`]), never its
//! text, and from the name a target stood for ([`Target::name`]).
//!
//! - **The party**: every selector reaches a member unless it excludes players
//!   by type — `type=!minecraft:player`, or a positive `type=` of another type —
//!   or is a `{{body:…}}` name.
//! - **A body the engine owns**: `{{body:<id>}}` reaches exactly that body.
//!   `@a`, `@p` and `@r` reach none. Any other selector reaches one unless it
//!   carries a positive `tag=` of a born tag, or selects players by type.
//! - **A born tag** is one the content puts only on bodies it made and on
//!   players: it appears in the `Tags` of a read `summon`, and every `tag …
//!   add` of it selects players only or carries a born tag itself. The set is
//!   the greatest such set, computed over every function once ([`born_tags`]).

use std::collections::BTreeSet;

use super::certainty::{Certainty, Program, Who, read_executor};
use super::forms::{Form, FormTable};
use super::names::NameKind;
use super::reading::{Target, TargetKind, read_parse};
use crate::compiler::commands::{CommandTree, Selector};

/// Whether a selector may reach a body the engine owns.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum Engine {
    /// It reaches none.
    None,
    /// It reaches exactly this body, by its `body` id.
    Named(String),
    /// It may reach one.
    May,
}

/// **Whom a target reaches.**
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct Reach {
    /// Whether it may reach a member of the party.
    pub party: bool,
    /// Whether, and which, body the engine owns it may reach.
    pub engine: Engine,
    /// Whether it reaches players and nothing else.
    pub players_only: bool,
    /// Whether it carries a positive `tag=` of a born tag.
    pub born: bool,
}

impl Reach {
    /// What reaches anything: a member, an engine body, any body.
    pub fn anything() -> Reach {
        Reach {
            party: true,
            engine: Engine::May,
            players_only: false,
            born: false,
        }
    }

    fn players() -> Reach {
        Reach {
            party: true,
            engine: Engine::None,
            players_only: true,
            born: false,
        }
    }

    fn nobody() -> Reach {
        Reach {
            party: false,
            engine: Engine::None,
            players_only: false,
            born: false,
        }
    }

    fn body(id: &str) -> Reach {
        Reach {
            party: false,
            engine: Engine::Named(id.to_string()),
            players_only: false,
            born: false,
        }
    }

    /// Whether it reaches only bodies the content made (spec-0148 §8.2): it
    /// carries a born tag and reaches no member.
    pub fn only_content_bodies(&self) -> bool {
        self.born && !self.party && self.engine == Engine::None
    }
}

/// Whether a type names the player.
fn is_player_type(t: &str) -> bool {
    matches!(t, "player" | "minecraft:player")
}

/// **Whom a written selector token reaches**, `@s` read through the executor
/// join `executor`.
pub fn reach_token(token: &str, executor: &BTreeSet<Who>, born: &BTreeSet<String>) -> Reach {
    let Some(sel) = Selector::read(token) else {
        // A player's name or a UUID: whoever bears it.
        return Reach::anything();
    };
    let mut excludes_players = false;
    let mut players_by_type = false;
    for t in sel.terms() {
        if let Some(v) = t.strip_prefix("type=") {
            match v.strip_prefix('!') {
                Some(neg) if is_player_type(neg) => excludes_players = true,
                Some(_) => {}
                None if is_player_type(v) => players_by_type = true,
                None if v.starts_with('#') => {}
                None => excludes_players = true,
            }
        }
    }
    let carries_born = sel.required_tags().any(|t| born.contains(t));
    let mut r = match sel.kind {
        "@a" | "@p" | "@r" => Reach::players(),
        "@s" => match read_executor(executor) {
            Some(Who::Nobody) => Reach::nobody(),
            Some(Who::Member) => Reach::players(),
            Some(Who::Body(id)) => Reach::body(id),
            Some(Who::Selected(t)) if !t.starts_with("@s") => {
                reach_token(t, &BTreeSet::new(), born)
            }
            _ => Reach::anything(),
        },
        _ => Reach {
            party: true,
            engine: Engine::May,
            players_only: false,
            born: false,
        },
    };
    if excludes_players {
        r.party = false;
        r.players_only = false;
    }
    if players_by_type {
        r.engine = Engine::None;
        r.players_only = r.party;
    }
    if carries_born {
        r.born = true;
        if r.engine == Engine::May {
            r.engine = Engine::None;
        }
    }
    r
}

/// **Whom a target reaches** (spec-0148 §8.2): a `body` name exactly that
/// body; a `caught` name as the selector it expands to; a selector by [`reach_token`]; anything else (a computed one) may
/// reach anything.
pub fn reach(target: &Target, executor: &BTreeSet<Who>, born: &BTreeSet<String>) -> Reach {
    if let Some((NameKind::Body, id)) = &target.name {
        return Reach::body(id);
    }
    // A `caught` name is the members a volume holds: read as the selector it
    // expands to, which reaches players only (spec-0148 §10).
    if let (Some((NameKind::Caught, _)), [token]) = (&target.name, target.tokens.as_slice()) {
        return reach_token(token, executor, born);
    }
    match (target.kind, target.tokens.as_slice()) {
        (TargetKind::Selected, [token]) => reach_token(token, executor, born),
        _ => Reach::anything(),
    }
}

/// The top-level `key:value` pairs of an SNBT compound, nested values whole;
/// `None` when the token is no compound.
pub fn snbt_entries(token: &str) -> Option<Vec<(String, String)>> {
    let inner = token.trim().strip_prefix('{')?.strip_suffix('}')?;
    let mut out = Vec::new();
    let (mut depth, mut quote, mut escaped, mut start) = (0i32, None::<char>, false, 0usize);
    let mut parts = Vec::new();
    for (i, ch) in inner.char_indices() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '{' | '[' => depth += 1,
            '}' | ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&inner[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&inner[start..]);
    for part in parts.into_iter().map(str::trim).filter(|p| !p.is_empty()) {
        let (k, v) = split_key(part)?;
        out.push((unquote(k.trim()), v.trim().to_string()));
    }
    Some(out)
}

/// `key:value` at the first top-level colon outside quotes.
fn split_key(part: &str) -> Option<(&str, &str)> {
    let mut quote = None::<char>;
    for (i, ch) in part.char_indices() {
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => {}
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch == ':' => return Some((&part[..i], &part[i + 1..])),
            None => {}
        }
    }
    None
}

fn unquote(s: &str) -> String {
    let t = s.trim();
    for q in ['"', '\''] {
        if let Some(i) = t.strip_prefix(q).and_then(|r| r.strip_suffix(q)) {
            return i.to_string();
        }
    }
    t.to_string()
}

/// The strings of an SNBT list `[a, "b", 'c']`.
fn snbt_strings(list: &str) -> Vec<String> {
    let Some(inner) = list
        .trim()
        .strip_prefix('[')
        .and_then(|r| r.strip_suffix(']'))
    else {
        return Vec::new();
    };
    inner
        .split(',')
        .map(unquote)
        .filter(|s| !s.is_empty())
        .collect()
}

/// The `Tags` a `summon`'s data gives the body.
pub fn summon_tags(nbt: &str) -> Vec<String> {
    snbt_entries(nbt)
        .unwrap_or_default()
        .into_iter()
        .filter(|(k, _)| k == "Tags")
        .flat_map(|(_, v)| snbt_strings(&v))
        .collect()
}

/// Whether `word` stands in `text` bounded by characters a tag cannot hold.
fn mentions(text: &str, word: &str) -> bool {
    let tagchar = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '+' | '-');
    text.match_indices(word).any(|(i, _)| {
        let before = text[..i].chars().next_back();
        let after = text[i + word.len()..].chars().next();
        !before.is_some_and(tagchar) && !after.is_some_and(tagchar)
    })
}

/// **The born tags of a program** (spec-0148 §8.2): the greatest set of tags
/// that appear in the `Tags` of a read `summon` — a `make` whose target is
/// named or offset and whose value is literal — and that every `tag … add`, and
/// every `data` write of an entity's `Tags`, puts only on players or on bodies
/// carrying a tag of the set.
pub fn born_tags(p: &Program<'_>, tree: &CommandTree, c: &Certainty) -> BTreeSet<String> {
    struct Adder {
        target: String,
        executor: BTreeSet<Who>,
        tags: Vec<String>,
        mentions_in: Option<String>,
    }
    let mut born: BTreeSet<String> = BTreeSet::new();
    let mut adders: Vec<Adder> = Vec::new();
    for f in &p.functions {
        for (n, line) in &f.lines {
            let Ok(parses) = tree.parse_line(line.text) else {
                continue;
            };
            let executor = c.executor(&f.path, *n);
            for q in &parses {
                for w in read_parse(q, line, FormTable::pinned()) {
                    let make = w.row.is_some_and(|r| r.forms.contains(&Form::Make));
                    let placed = matches!(
                        w.target_kind(),
                        Some(TargetKind::Named | TargetKind::Offset)
                    );
                    if make && placed && w.value_literal() {
                        for v in w.values.iter().filter(|v| v.arg == "nbt") {
                            born.extend(summon_tags(&v.tokens.join(" ")));
                        }
                    }
                    if w.path.starts_with(&["data".to_string()])
                        && w.path.get(2).is_some_and(|s| s == "entity")
                        && let Some(t) = w.targets.first()
                    {
                        let value = w
                            .values
                            .iter()
                            .flat_map(|v| v.tokens.iter().cloned())
                            .collect::<Vec<_>>()
                            .join(" ");
                        if value.contains("Tags") {
                            adders.push(Adder {
                                target: t.tokens.join(" "),
                                executor: executor.clone(),
                                tags: Vec::new(),
                                mentions_in: Some(value),
                            });
                        }
                    }
                }
                for cl in &q.clauses {
                    if cl.starts_with(&["tag", "targets", "add"])
                        && let (Some(t), Some(name)) = (cl.arg("targets"), cl.arg("name"))
                    {
                        adders.push(Adder {
                            target: t.to_string(),
                            executor: executor.clone(),
                            tags: vec![name.to_string()],
                            mentions_in: None,
                        });
                    }
                }
            }
        }
    }
    loop {
        let before = born.len();
        for a in &adders {
            let r = reach_token(&a.target, &a.executor, &born);
            if r.players_only || r.born {
                continue;
            }
            match &a.mentions_in {
                None => {
                    for t in &a.tags {
                        born.remove(t);
                    }
                }
                Some(text) => born.retain(|t| !mentions(text, t)),
            }
        }
        if born.len() == before {
            break;
        }
    }
    born
}

#[cfg(test)]
mod tests {
    use super::*;

    fn born() -> BTreeSet<String> {
        BTreeSet::from(["isle_crab".to_string()])
    }

    fn of(token: &str) -> Reach {
        reach_token(token, &BTreeSet::new(), &born())
    }

    /// **§8.2 on generated selectors** (spec-0148 acceptance 13): each of
    /// `@a`, `@e`, `@e[type=…]`, `@e[tag=<born>]`, `@e[tag=<shared>]`,
    /// `{{body:…}}` and `@s` under each executor reaches whom the rule says.
    #[test]
    fn each_selector_reaches_whom_the_rule_says() {
        let a = of("@a");
        assert!(a.party && a.players_only && a.engine == Engine::None);
        for p in ["@p", "@r", "@a[limit=1]"] {
            assert_eq!(of(p).engine, Engine::None, "{p}");
        }
        let e = of("@e");
        assert!(e.party && e.engine == Engine::May && !e.players_only);
        let zombie = of("@e[type=minecraft:zombie]");
        assert!(
            !zombie.party,
            "a positive type of another type excludes players"
        );
        assert_eq!(zombie.engine, Engine::May);
        let not_player = of("@e[type=!minecraft:player]");
        assert!(!not_player.party && not_player.engine == Engine::May);
        let players = of("@e[type=minecraft:player]");
        assert!(players.party && players.players_only && players.engine == Engine::None);
        let tagged = of("@e[tag=isle_crab]");
        assert!(tagged.born && tagged.engine == Engine::None && tagged.party);
        let own = of("@e[type=minecraft:zombie,tag=isle_crab]");
        assert!(own.only_content_bodies());
        let shared = of("@e[tag=isle_shared]");
        assert_eq!(shared.engine, Engine::May);
        assert!(
            !of("@e[tag=!isle_crab]").born,
            "a forbidden tag carries nothing"
        );
        let named = reach(
            &Target {
                arg: super::super::forms::TargetArg::Arg("targets".to_string()),
                kind: TargetKind::Named,
                name: Some((NameKind::Body, "actor/guard".to_string())),
                offset: None,
                tokens: vec!["@e[tag=dw_actor_guard]".to_string()],
            },
            &BTreeSet::new(),
            &born(),
        );
        assert_eq!(named.engine, Engine::Named("actor/guard".to_string()));
        assert!(!named.party);
        let s = |w: &[Who]| reach_token("@s", &w.iter().cloned().collect(), &born());
        assert_eq!(s(&[Who::Member]), Reach::players());
        assert_eq!(s(&[Who::Nobody]), Reach::nobody());
        assert_eq!(
            s(&[Who::Body("wave/w".to_string())]).engine,
            Engine::Named("wave/w".to_string())
        );
        assert!(s(&[Who::Selected("@e[tag=isle_crab]".to_string())]).born);
        for unread in [
            vec![Who::Bundle],
            vec![Who::Anything],
            vec![Who::Member, Who::Nobody],
            vec![],
        ] {
            assert_eq!(s(&unread), Reach::anything(), "{unread:?}");
        }
        assert_eq!(of("Steve"), Reach::anything());
    }

    #[test]
    fn a_summons_tags_are_read_from_its_data() {
        assert_eq!(
            summon_tags(r#"{Tags:["isle_crab",'b'],NoAI:1b,CustomName:"a,b"}"#),
            ["isle_crab", "b"]
        );
        assert!(summon_tags("{NoAI:1b}").is_empty());
        assert!(summon_tags("not nbt").is_empty());
        assert!(mentions(r#"{Tags:["isle_crab"]}"#, "isle_crab"));
        assert!(!mentions(r#"{Tags:["isle_crab2"]}"#, "isle_crab"));
    }

    /// **The born tags are the greatest set** (spec-0148 §8.2): a tag a read
    /// `summon` gives stays born while every `tag … add` of it selects players
    /// only or carries a born tag; one added through a selector that may reach
    /// an engine body is not born, and a tag added only through it falls with
    /// it.
    #[test]
    fn the_born_tags_are_the_greatest_set() {
        use super::super::certainty::tests::{program, store};
        use super::super::certainty::{RunAudience, certainty};
        let s = store(&[(
            "f",
            "summon minecraft:pig {{pos:anchor/a}} {Tags:[\"isle_crab\",\"isle_pet\",\"isle_shy\"]}\n\
             summon minecraft:pig ~ ~ ~ {Tags:[\"isle_far\"]}\n\
             tag @a add isle_crab\n\
             execute as @e[tag=isle_crab] run tag @s add isle_pet\n\
             tag @e[type=minecraft:pig] add isle_shy",
        )]);
        let p = program(&s, &[("/r", "f", RunAudience::Bundle)]);
        let tree = CommandTree::pinned();
        let c = certainty(&p, tree);
        let born = born_tags(&p, tree, &c);
        assert_eq!(
            born,
            BTreeSet::from(["isle_crab".to_string(), "isle_pet".to_string()]),
            "isle_shy is added through a selector that may reach an engine body; isle_far's \
             summon is not read"
        );
        // The perturbation: the one carrier tag falls, and the tag it carried
        // falls with it.
        let s = store(&[(
            "f",
            "summon minecraft:pig {{pos:anchor/a}} {Tags:[\"isle_crab\",\"isle_pet\"]}\n\
             tag @e add isle_crab\n\
             execute as @e[tag=isle_crab] run tag @s add isle_pet",
        )]);
        let p = program(&s, &[("/r", "f", RunAudience::Bundle)]);
        let c = certainty(&p, tree);
        assert!(born_tags(&p, tree, &c).is_empty());
    }
}
