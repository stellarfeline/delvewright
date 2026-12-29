//! The engine's own state, by name (spec-0144 §5.3).
//!
//! A store a content line writes is the content's own when its name is not the
//! engine's. The engine's names are answered here and nowhere else, from two
//! things, and no list of the engine's internals is kept by hand:
//!
//! - **the prefixes the emitter writes under**: [`OBJECTIVE_PREFIX`] for an
//!   objective, [`TAG_PREFIX`] for a tag, a team and a top-level key of a
//!   stack's `custom_data` ([`CUSTOM_DATA_PREFIX`]), the namespace
//!   [`ENGINE_NAMESPACE`] for a storage or a bossbar [read: the constants and
//!   literals a search of `compiler::emit` finds; the test that every
//!   objective, tag and team an emitted line of the gallery names carries its
//!   prefix is what holds every one];
//! - **every name some emitted line of this build names**, taken from the
//!   parse of the emitted tree ([`CommandTree::parse_line`]): the store each
//!   `store` clause names ([`WriteTable::stores_of`]), every objective and team
//!   argument, every bossbar, storage and stopwatch an argument names, and
//!   every tag, team and objective a selector names.
//!
//! So the engine's state is whatever the engine writes, computed from what it
//! wrote.

use std::collections::{BTreeMap, BTreeSet};

use crate::compiler::commands::{CommandTree, Parse};
use crate::compiler::emit::BuildOutput;
use crate::compiler::integrity::Tier;
use crate::compiler::writes::{StoreKind, WriteTable};

/// The prefix every objective the engine creates carries.
pub const OBJECTIVE_PREFIX: &str = "dw.";

/// The prefix every tag and team the engine writes carries.
pub const TAG_PREFIX: &str = "dw_";

/// The namespace the engine's own storages and bossbars are in.
pub const ENGINE_NAMESPACE: &str = "dw";

/// The namespace a play's trial pack holds its functions and its test in
/// (spec-0149 §3): the engine's, never a campaign's, so nothing of a trial
/// pack can shadow the delve's own datapack.
pub const TRIAL_NAMESPACE: &str = "dw_trial";

/// The prefix every top-level key the engine writes into a stack's
/// `minecraft:custom_data` carries (its mark, `dw_collect` and the like).
pub const CUSTOM_DATA_PREFIX: &str = TAG_PREFIX;

/// Whether a top-level key of a stack's `custom_data` is the engine's.
pub fn custom_data_key_is_engines(key: &str) -> bool {
    key.starts_with(CUSTOM_DATA_PREFIX)
}

/// A kind of name the engine holds: a store, or a team (which content never
/// writes, and the engine keeps one of).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub enum Held {
    /// A store of a `store` row's kind.
    Store(StoreKind),
    /// A team.
    Team,
}

impl Held {
    /// The kind's name.
    pub fn name(self) -> &'static str {
        match self {
            Held::Store(k) => k.name(),
            Held::Team => "team",
        }
    }

    /// Whether names of this kind are resource locations, read with the
    /// game's default namespace when none is written.
    fn namespaced(self) -> bool {
        matches!(
            self,
            Held::Store(
                StoreKind::Bossbar
                    | StoreKind::Storage
                    | StoreKind::Advancement
                    | StoreKind::Stopwatch
            )
        )
    }

    /// The prefix the emitter writes this kind under, when it has one.
    fn prefix(self) -> Option<&'static str> {
        match self {
            Held::Store(StoreKind::Objective) => Some(OBJECTIVE_PREFIX),
            Held::Store(StoreKind::Tag) | Held::Team => Some(TAG_PREFIX),
            _ => None,
        }
    }
}

/// Why a name is the engine's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineName {
    /// It carries the prefix (or is in the namespace) the emitter writes under.
    Prefix(&'static str),
    /// An emitted line of this build names it.
    Emitted,
}

/// A resource location as the game reads it: `minecraft:` when no namespace
/// is written.
fn location(name: &str) -> String {
    if name.contains(':') {
        name.to_string()
    } else {
        format!("minecraft:{name}")
    }
}

/// The engine's names for one build.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reserved {
    emitted: BTreeMap<Held, BTreeSet<String>>,
}

impl Reserved {
    /// Why `name`, of kind `held`, is the engine's — `None` when it is not.
    pub fn engines(&self, held: Held, name: &str) -> Option<EngineName> {
        let key = if held.namespaced() {
            location(name)
        } else {
            name.to_string()
        };
        if let Some(p) = held.prefix()
            && key.starts_with(p)
        {
            return Some(EngineName::Prefix(p));
        }
        if held.namespaced()
            && matches!(held, Held::Store(StoreKind::Storage | StoreKind::Bossbar))
            && key.split_once(':').map(|(ns, _)| ns) == Some(ENGINE_NAMESPACE)
        {
            return Some(EngineName::Prefix(ENGINE_NAMESPACE));
        }
        self.emitted
            .get(&held)
            .is_some_and(|s| s.contains(&key))
            .then_some(EngineName::Emitted)
    }

    /// Every name the emitted tree names, by kind.
    pub fn emitted(&self) -> &BTreeMap<Held, BTreeSet<String>> {
        &self.emitted
    }

    /// The objectives, tags and teams an emitted line names that do not carry
    /// the prefix the emitter writes them under: what would let a content
    /// store collide with the engine's without the prefix half saying so.
    pub fn unprefixed(&self) -> Vec<(Held, &str)> {
        self.emitted
            .iter()
            .filter_map(|(h, names)| h.prefix().map(|p| (h, p, names)))
            .flat_map(|(h, p, names)| {
                names
                    .iter()
                    .filter(move |n| !n.starts_with(p))
                    .map(move |n| (*h, n.as_str()))
            })
            .collect()
    }

    fn note(&mut self, held: Held, name: &str) {
        // A macro argument names its store at run time.
        if name.is_empty() || name.contains("$(") {
            return;
        }
        let key = if held.namespaced() {
            location(name)
        } else {
            name.to_string()
        };
        self.emitted.entry(held).or_default().insert(key);
    }

    /// Every name one parse of a line names.
    fn read(&mut self, parse: &Parse, table: &WriteTable) {
        for clause in &parse.clauses {
            for (kind, name) in table.stores_of(clause) {
                self.note(Held::Store(kind), name);
            }
            let path = clause.path();
            let mut prev_literal: Option<&str> = None;
            for step in &clause.steps {
                match step.parser() {
                    Some("minecraft:objective") => {
                        self.note(Held::Store(StoreKind::Objective), step.token())
                    }
                    Some("minecraft:team") => self.note(Held::Team, step.token()),
                    Some("minecraft:resource_location") => {
                        let held = match (path.first(), prev_literal) {
                            (Some(&"bossbar"), _) | (_, Some("bossbar")) => {
                                Some(Held::Store(StoreKind::Bossbar))
                            }
                            (_, Some("storage")) => Some(Held::Store(StoreKind::Storage)),
                            (Some(&"stopwatch"), _) | (_, Some("stopwatch")) => {
                                Some(Held::Store(StoreKind::Stopwatch))
                            }
                            _ => None,
                        };
                        if let Some(h) = held {
                            self.note(h, step.token());
                        }
                    }
                    Some("minecraft:resource_key") if path.first() == Some(&"advancement") => {
                        self.note(Held::Store(StoreKind::Advancement), step.token())
                    }
                    _ => {}
                }
                if let Some("brigadier:string") = step.parser()
                    && clause.starts_with(&["team", "add"])
                    && step.name == "team"
                {
                    self.note(Held::Team, step.token());
                }
                prev_literal = step.parser().is_none().then_some(step.name.as_str());
            }
        }
        for sel in parse.selectors() {
            for tag in sel.tags() {
                self.note(Held::Store(StoreKind::Tag), tag);
            }
            for team in sel.teams() {
                self.note(Held::Team, team);
            }
            for block in sel.score_blocks() {
                for (objective, _) in block {
                    self.note(Held::Store(StoreKind::Objective), &objective);
                }
            }
        }
    }
}

/// The engine's names for the build `out`: the prefixes, and every name an
/// emitted function of any datapack the build writes names. A line the
/// pinned tree does not parse (a PackTest-only command) names nothing; a
/// line with several parses names what each names. A function a campaign's
/// `content/` shipped is not emitted and names nothing here
/// ([`crate::compiler::finished::Authored`]), so a finished tree answers as the
/// tree [`crate::compiler::authored::content::ship`] judged against.
pub fn reserved(out: &BuildOutput) -> Reserved {
    let tree = CommandTree::pinned();
    let table = WriteTable::pinned();
    let authored = crate::compiler::finished::Authored::of(out);
    let mut r = Reserved::default();
    // The suite's hand-back takes back what play wrote, the content's stores
    // included: it names them and owns none, and the engine's own are named by
    // the lines that write them.
    let quiet = format!(
        "/function/{}.mcfunction",
        crate::compiler::handback::QUIET_FN
    );
    for (path, bytes) in out {
        // The condition tick writes the engine's `dw.c_` scores and tests what
        // the author's clauses name (spec-0145 §3): a name it reads is the
        // author's, and the engine's own are under its prefix.
        let tick = format!(
            "/function/{}.mcfunction",
            crate::compiler::emit::CONDITION_TICK_FN
        );
        if !path.ends_with(".mcfunction")
            || Tier::of(path).is_none()
            || authored.file(path).is_some()
            || path.ends_with(&tick)
            || path.ends_with(&quiet)
        {
            continue;
        }
        let Ok(body) = std::str::from_utf8(bytes) else {
            continue;
        };
        for line in body.lines() {
            let Ok(parses) = tree.parse_line(line) else {
                continue;
            };
            for parse in &parses {
                r.read(parse, table);
            }
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree_of(lines: &[&str]) -> BuildOutput {
        let mut out = BuildOutput::new();
        out.insert(
            "datapack/data/isle/function/tick.mcfunction".to_string(),
            lines.join("\n").into_bytes(),
        );
        out
    }

    /// The hand-back forgets a mark of the content's: naming it does not make
    /// it the engine's.
    #[test]
    fn a_name_only_the_hand_back_takes_back_is_the_contents() {
        let mut out = tree_of(&["scoreboard players set #run dw.sys 1"]);
        out.insert(
            "packtest-datapack/data/isle/function/pt_quiet.mcfunction".to_string(),
            b"scoreboard players reset falls own.score\nkill @e[tag=own_body]\n".to_vec(),
        );
        let r = reserved(&out);
        assert_eq!(
            r.engines(Held::Store(StoreKind::Objective), "own.score"),
            None
        );
        assert_eq!(r.engines(Held::Store(StoreKind::Tag), "own_body"), None);
    }

    #[test]
    fn a_name_the_engine_writes_or_prefixes_is_the_engines() {
        let r = reserved(&tree_of(&[
            "scoreboard objectives add dw.sys dummy",
            "execute as @a[tag=dw_party,scores={dw.class=1}] run tag @s add dw_armed",
            "data modify storage isle:guide page set value 1",
            "bossbar add isle:boss \"Boss\"",
            "team add dw_hl",
            "execute if score #x isle.odd matches 1 run say odd",
        ]));
        use StoreKind as K;
        assert_eq!(
            r.engines(Held::Store(K::Objective), "dw.anything"),
            Some(EngineName::Prefix(OBJECTIVE_PREFIX))
        );
        assert_eq!(
            r.engines(Held::Store(K::Objective), "isle.odd"),
            Some(EngineName::Emitted),
            "an objective an emitted line reads is the engine's"
        );
        assert_eq!(r.engines(Held::Store(K::Objective), "own.score"), None);
        assert_eq!(
            r.engines(Held::Store(K::Storage), "isle:guide"),
            Some(EngineName::Emitted)
        );
        assert_eq!(r.engines(Held::Store(K::Storage), "isle:mine"), None);
        assert_eq!(
            r.engines(Held::Store(K::Storage), "dw:x"),
            Some(EngineName::Prefix(ENGINE_NAMESPACE))
        );
        assert_eq!(
            r.engines(Held::Store(K::Bossbar), "isle:boss"),
            Some(EngineName::Emitted)
        );
        assert_eq!(
            r.engines(Held::Store(K::Tag), "dw_party"),
            Some(EngineName::Prefix(TAG_PREFIX))
        );
        assert_eq!(
            r.engines(Held::Team, "dw_hl"),
            Some(EngineName::Prefix(TAG_PREFIX))
        );
        assert_eq!(
            r.unprefixed(),
            vec![(Held::Store(K::Objective), "isle.odd")],
            "the one objective named without the prefix"
        );
    }

    /// A word in a chat payload or a quoted string is not a name.
    #[test]
    fn a_name_in_text_is_not_named() {
        let r = reserved(&tree_of(&[
            "tellraw @a {\"text\":\"scoreboard players set #x own.a 1\"}",
            "say tag @s add own_t",
        ]));
        assert!(r.emitted().is_empty(), "{:?}", r.emitted());
    }
}
