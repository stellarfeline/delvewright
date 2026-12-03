//! **A function, judged line by line** (spec-0144 §5): every authored line is
//! read through the one walk of the pinned command tree
//! ([`CommandTree::parse_line`]), and four things read its parse and nothing
//! reads its text for them: validity (`DW1147`), the ids it names (`DW1148`),
//! the write class of each clause ([`WriteTable`]: `DW1149`, `DW1150`,
//! `DW1151`), and the store names a write reaches ([`Reserved`], `DW1150`).
//!
//! A clause of one of the four facts is read (spec-0148 §2.1,
//! [`super::reading`]) and judged by its fact's own file — [`super::space`],
//! [`super::bodies`], [`super::holdings`], [`super::harm`] — with its reading.
//!
//! Where a line has more than one parse each is judged and the findings of
//! every parse stand together, so the most adverse judgement stands.

use std::collections::BTreeSet;

use delvewright_dsl::DwCode;

use super::forms::FormTable;
use super::reading::{Line, WriteReading, read_parse};
use super::scope::Scope;
use super::{
    DW_AUTHORED_ENGINE_STATE, DW_AUTHORED_ID_UNKNOWN, DW_AUTHORED_LINE_INVALID, DW_AUTHORED_SERVER,
    DW_AUTHORED_WRITE_REACHES_PROOFS, WriteClass,
};
use crate::compiler::commands::{Clause, CommandTree, Parse};
use crate::compiler::reserved::{EngineName, Held, Reserved};
use crate::compiler::writes::{Classed, StoreKind, WriteTable};

/// The table's path, as a diagnostic names it.
pub const TABLE: &str = "crates/delvec/data/command-writes-1.21.11.tsv";

/// The campaign's own resources, by content kind directory (`function`,
/// `tags/function`, …), each the set of paths it holds.
pub trait OwnResources {
    /// Whether the content holds `<kind>/<path>`.
    fn holds(&self, kind: &str, path: &str) -> bool;
}

/// What one line is judged against.
pub struct Judge<'a> {
    /// The campaign's namespace.
    pub ns: &'a str,
    /// The campaign's own resources.
    pub own: &'a dyn OwnResources,
    /// The engine's names: its prefixes at validate, and every name its emitted
    /// lines name at the build.
    pub reserved: &'a Reserved,
    /// What a write of bodies, holdings or harm is judged against beyond its
    /// line (spec-0148 §8–§10); `None` judges it with nothing known — no
    /// executor, no born tag, no date.
    pub scope: Option<&'a Scope<'a>>,
}

/// **One write clause of bodies, holdings or harm, in its context**: the
/// scope, where the line stands, its parse and the line.
pub(super) struct Cx<'a> {
    /// The scope.
    pub scope: &'a Scope<'a>,
    /// The function and the 1-based line, where the line is a function's.
    pub at: Option<(&'a str, usize)>,
    /// The parse the clause is of.
    pub parse: &'a Parse,
    /// The line, its names placed.
    pub line: &'a Line<'a>,
}

/// One refusal of a line.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct Finding {
    /// The code.
    pub code: DwCode,
    /// What is refused and the repair.
    pub message: String,
}

/// What a line's judgement counted, for the ledger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Counts {
    /// Store writes admitted to the content's own stores.
    pub stores: usize,
    /// Calls of the campaign's own functions.
    pub calls: usize,
}

/// A resource location as the game reads it: `minecraft:` taken when no
/// namespace is written.
pub fn location(name: &str) -> String {
    if name.contains(':') {
        name.to_string()
    } else {
        format!("minecraft:{name}")
    }
}

/// The content kind directory whose files are values of the pinned registry
/// `registry` (`minecraft:` dropped): the same name, a tag registry's under
/// `tags/`.
fn kind_of_registry(registry: &str) -> String {
    match registry.strip_prefix("tag/") {
        Some(r) => format!("tags/{r}"),
        None => registry.to_string(),
    }
}

/// The id head of an argument token: up to its first `[` or `{`.
fn head(token: &str) -> &str {
    token.split(['[', '{']).next().unwrap_or(token)
}

impl Judge<'_> {
    /// **Judge one line** that held no name. Blank lines and comments have
    /// no finding.
    pub fn line(&self, tree: &CommandTree, line: &str) -> (BTreeSet<Finding>, Counts) {
        self.written(tree, &Line::bare(line))
    }

    /// **Judge one line**, its names' replacements placed in it so a write's
    /// target is read through them (spec-0148 §2.1). Blank lines and comments
    /// have no finding.
    pub fn written(&self, tree: &CommandTree, written: &Line<'_>) -> (BTreeSet<Finding>, Counts) {
        self.written_at(tree, written, None)
    }

    /// **Judge line `at` of a function** (its path, its 1-based number), so a
    /// write's executor and date are read from where it stands (spec-0148
    /// §2.2).
    pub fn written_at(
        &self,
        tree: &CommandTree,
        written: &Line<'_>,
        at: Option<(&str, usize)>,
    ) -> (BTreeSet<Finding>, Counts) {
        let empty = Scope::default();
        let scope = self.scope.unwrap_or(&empty);
        let line = written.text;
        let mut out = BTreeSet::new();
        let mut counts = Counts::default();
        let parses = match tree.parse_line(line) {
            Ok(p) => p,
            Err(e) => {
                out.insert(Finding {
                    code: DW_AUTHORED_LINE_INVALID,
                    message: format!(
                        "the pinned 1.21.11 command tree, read at the level a delve's \
                         functions run at, refuses `{}`: {}. A line the tree does not parse makes \
                         a delve's server drop the whole function that holds it, so nothing in it \
                         runs. Write the line as the reason says, a command the game parses at \
                         `function-permission-level=2`",
                        line.trim(),
                        e.reason
                    ),
                });
                return (out, counts);
            }
        };
        let table = WriteTable::pinned();
        // One refusal per class a line reaches: `tp` and the `teleport` it
        // redirects to are one write.
        let mut classes: BTreeSet<WriteClass> = BTreeSet::new();
        for (i, parse) in parses.iter().enumerate() {
            let mut c = Counts::default();
            let readings = read_parse(parse, written, FormTable::pinned());
            let cx = Cx {
                scope,
                at,
                parse,
                line: written,
            };
            for (k, clause) in parse.clauses.iter().enumerate() {
                let reading = readings.iter().find(|r| r.clause == k);
                self.clause(
                    table,
                    (clause, reading, &cx),
                    line,
                    &mut out,
                    &mut c,
                    &mut classes,
                );
            }
            self.ids(parse, line, &mut out);
            if i == 0 {
                counts = c;
            }
        }
        (out, counts)
    }

    fn clause(
        &self,
        table: &WriteTable,
        (clause, reading, cx): (&Clause, Option<&WriteReading<'_>>, &Cx<'_>),
        line: &str,
        out: &mut BTreeSet<Finding>,
        counts: &mut Counts,
        classes: &mut BTreeSet<WriteClass>,
    ) {
        let classed = table.class_of(clause);
        let refused_class = matches!(
            classed.class,
            WriteClass::Engine | WriteClass::Server | WriteClass::Any
        );
        if refused_class && !classes.insert(classed.class) {
            return;
        }
        let path = clause.path().join(" ");
        let row = row_words(&classed);
        let line = line.trim();
        match classed.class {
            WriteClass::None => {}
            WriteClass::Store => {
                for (kind, name) in table.stores_of(clause) {
                    match self.store(kind, name) {
                        Ok(()) => counts.stores += 1,
                        Err(why) => {
                            out.insert(Finding {
                                code: DW_AUTHORED_ENGINE_STATE,
                                message: format!(
                                    "`{line}`: the clause `{path}` is a `store` ({row}) and \
                                     writes the {} `{name}`, which {why}. A content line writes \
                                     only its own stores: a literal name outside the engine's \
                                     prefixes and names, in the campaign's namespace",
                                    kind.name()
                                ),
                            });
                        }
                    }
                }
            }
            WriteClass::Call => {
                for step in clause
                    .steps
                    .iter()
                    .filter(|s| s.parser() == Some("minecraft:function"))
                {
                    let f = step.token();
                    if self.own_function(f) {
                        counts.calls += 1;
                    } else {
                        out.insert(Finding {
                            code: DW_AUTHORED_ID_UNKNOWN,
                            message: format!(
                                "`{line}`: the clause `{path}` calls `{f}`, and a function calls \
                                 only the campaign's own: a function under `content/function/` \
                                 or a tag under `content/tags/function/`, named \
                                 `{{{{own:<path>}}}}` or `{}:<path>` (`#` before a tag)",
                                self.ns
                            ),
                        });
                    }
                }
            }
            WriteClass::Space | WriteClass::Bodies | WriteClass::Holdings | WriteClass::Harm => {
                let said = Said {
                    line,
                    path: &path,
                    row: &row,
                };
                let reading = reading.expect("a clause of the four facts is read");
                // A redirect (`tp`) writes nothing itself: the clause it
                // redirects to is judged in its place.
                if reading
                    .row
                    .is_some_and(|r| r.forms == [super::forms::Form::Redirect])
                {
                    return;
                }
                let found = match classed.class {
                    WriteClass::Space => super::space::judge(reading, &said, cx),
                    WriteClass::Bodies => super::bodies::judge(reading, &said, cx),
                    WriteClass::Holdings => super::holdings::judge(reading, &said, cx),
                    _ => super::harm::judge(reading, &said, cx),
                };
                // One refusal per class a line reaches.
                if let Some(f) = found
                    && classes.insert(classed.class)
                {
                    out.insert(f);
                }
            }
            WriteClass::Any => {
                out.insert(reaches_proofs(
                    WriteClass::Any,
                    "may write any fact, since nothing measured says it does not",
                    &Said {
                        line,
                        path: &path,
                        row: &row,
                    },
                ));
            }
            WriteClass::Engine => {
                out.insert(Finding {
                    code: DW_AUTHORED_ENGINE_STATE,
                    message: format!(
                        "`{line}`: the clause `{path}` is classed `engine` ({row}): it writes a \
                         rule of the world the engine sets and its proofs read. Remove the line"
                    ),
                });
            }
            WriteClass::Server => {
                out.insert(Finding {
                    code: DW_AUTHORED_SERVER,
                    message: format!(
                        "`{line}`: the clause `{path}` is classed `server` ({row}): it acts on \
                         the server and not the world. Remove the line"
                    ),
                });
            }
        }
    }

    /// Whether a store write's name is the content's own, and why not.
    fn store(&self, kind: StoreKind, name: &str) -> Result<(), String> {
        if name.contains("$(") {
            return Err(
                "is a macro argument, not a literal: the store a line writes is \
                        known before it runs"
                    .to_string(),
            );
        }
        match self.reserved.engines(Held::Store(kind), name) {
            Some(EngineName::Prefix(p)) => {
                return Err(format!("carries the engine's prefix `{p}`"));
            }
            Some(EngineName::Emitted) => {
                return Err("an emitted line of this build names: it is the engine's".to_string());
            }
            None => {}
        }
        let namespaced = matches!(
            kind,
            StoreKind::Bossbar | StoreKind::Storage | StoreKind::Advancement | StoreKind::Stopwatch
        );
        if namespaced {
            let loc = location(name);
            let ns = loc.split_once(':').map_or("", |(ns, _)| ns);
            if ns != self.ns {
                return Err(format!(
                    "is in the namespace `{ns}`, and a content store is in the campaign's, `{}`",
                    self.ns
                ));
            }
        }
        Ok(())
    }

    /// Whether `f` (`ns:path` or `#ns:path`) names an authored function or
    /// function tag.
    fn own_function(&self, f: &str) -> bool {
        if f.contains("$(") {
            return false;
        }
        let (kind, id) = match f.strip_prefix('#') {
            Some(t) => ("tags/function", t),
            None => ("function", f),
        };
        match id.split_once(':') {
            Some((ns, path)) if ns == self.ns => self.own.holds(kind, path),
            _ => false,
        }
    }

    /// **The ids a parse names**, each held to its pinned registry or to the
    /// campaign's own resources of that kind (`DW1148`).
    fn ids(&self, parse: &Parse, line: &str, out: &mut BTreeSet<Finding>) {
        for (_, step) in parse.steps() {
            let token = step.token();
            match step.parser() {
                Some(
                    p @ ("minecraft:resource"
                    | "minecraft:resource_key"
                    | "minecraft:resource_or_tag"
                    | "minecraft:resource_or_tag_key"),
                ) => {
                    if let Some(reg) = step.registry() {
                        let reg = reg.strip_prefix("minecraft:").unwrap_or(reg);
                        self.id(token, reg, p.contains("or_tag"), line, out);
                    }
                }
                Some("minecraft:block_state") => self.id(head(token), "block", false, line, out),
                Some("minecraft:block_predicate") => self.id(head(token), "block", true, line, out),
                Some("minecraft:item_stack") => self.id(head(token), "item", false, line, out),
                Some("minecraft:item_predicate") if head(token) != "*" => {
                    self.id(head(token), "item", true, line, out)
                }
                Some("minecraft:particle") => {
                    self.id(head(token), "particle_type", false, line, out)
                }
                Some("minecraft:loot_predicate")
                    if !token.starts_with('{') && !token.starts_with('[') =>
                {
                    self.id(token, "predicate", false, line, out)
                }
                _ => {}
            }
        }
        for sel in parse.selectors() {
            for term in sel.terms() {
                if let Some(v) = term.strip_prefix("type=") {
                    self.id(v.trim_start_matches('!'), "entity_type", true, line, out);
                } else if let Some(v) = term.strip_prefix("predicate=") {
                    self.id(v.trim_start_matches('!'), "predicate", false, line, out);
                }
            }
        }
    }

    /// Hold one id of a line (`#` for a tag) to `registry` or to the
    /// campaign's own ([`Judge::held`]).
    fn id(&self, raw: &str, registry: &str, tag_ok: bool, line: &str, out: &mut BTreeSet<Finding>) {
        if raw.contains("$(") {
            return;
        }
        if let Err(why) = self.held(raw, registry, tag_ok) {
            out.insert(Finding {
                code: DW_AUTHORED_ID_UNKNOWN,
                message: format!("`{}` {why}", line.trim()),
            });
        }
    }

    /// **Whether one id is held** (`#` for a tag): by the pinned `registry`
    /// (`minecraft:` dropped; a tag by `tag/<registry>`), or, in the
    /// campaign's namespace, by a file of the content kind of that registry.
    /// `Err` says why not, as the rest of a sentence that begins with what
    /// held the id. The one answer the function lines and the JSON resources
    /// share. An empty id is held: there is nothing to judge.
    pub fn held(&self, raw: &str, registry: &str, tag_ok: bool) -> Result<(), String> {
        if raw.is_empty() {
            return Ok(());
        }
        let (registry, bare) = match raw.strip_prefix('#') {
            Some(t) if tag_ok => (format!("tag/{registry}"), t),
            Some(_) => {
                return Err(format!(
                    "names `{raw}`, a tag, where a single `{registry}` is taken"
                ));
            }
            None => (registry.to_string(), raw),
        };
        let id = location(bare);
        let (ns, path) = id.split_once(':').unwrap_or(("minecraft", &id));
        if ns == self.ns {
            let kind = kind_of_registry(&registry);
            if !self.own.holds(&kind, path) {
                return Err(format!(
                    "names `{raw}`, and the campaign ships no `content/{kind}/{path}`: an id in \
                     the campaign's namespace is a file it holds"
                ));
            }
            return Ok(());
        }
        let Some(pinned) = crate::compiler::registry::pinned(&registry) else {
            // A registry the game ships nothing in (`predicate`): only the
            // campaign's own can be named.
            return Err(format!(
                "names `{raw}`, and the pinned game ships no `{registry}`: only one the campaign \
                 holds under `content/{}/` can be named",
                kind_of_registry(&registry)
            ));
        };
        if !pinned.contains(&id) {
            return Err(format!(
                "names `{raw}`, and the pinned 1.21.11 `{registry}` registry holds no `{id}`. \
                 Name one the game registers, or one the campaign ships"
            ));
        }
        Ok(())
    }
}

/// "the row `<path>` of the table (line N)", or that no row reaches it.
fn row_words(c: &Classed<'_>) -> String {
    match c.row {
        Some(r) => format!("the row `{}` of `{TABLE}`, line {}", r.spelling(), r.line),
        None => format!("no row of `{TABLE}` reaches it, so it is `any`"),
    }
}

/// A clause as a refusal names it: the line, the clause's path, and the row
/// of the write table that classes it, in words.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Said<'a> {
    /// The line, trimmed.
    pub line: &'a str,
    /// The clause's path of node names.
    pub path: &'a str,
    /// The row that classes it, in words.
    pub row: &'a str,
}

/// **The refusal of a write that reaches the proof model** (`DW1149`): what a
/// clause of class `class`, which `writes` in words, meets where it is neither
/// read nor bounded.
pub(super) fn reaches_proofs(class: WriteClass, writes: &str, said: &Said<'_>) -> Finding {
    let Said { line, path, row } = said;
    Finding {
        code: DW_AUTHORED_WRITE_REACHES_PROOFS,
        message: format!(
            "`{line}`: the clause `{path}` is classed `{}` ({row}): it {writes}, which the proof \
             model holds, and the step that reads or bounds such a write has not landed. Remove \
             the line, or let the campaign's documents say it",
            class.word(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[derive(serde::Serialize, serde::Deserialize)]
    struct Own(BTreeMap<&'static str, Vec<&'static str>>);
    impl OwnResources for Own {
        fn holds(&self, kind: &str, path: &str) -> bool {
            self.0.get(kind).is_some_and(|p| p.contains(&path))
        }
    }

    fn judge(line: &str) -> Vec<(&'static str, String)> {
        let own = Own(BTreeMap::from([
            ("function", vec!["tick", "count"]),
            ("tags/function", vec!["all"]),
        ]));
        let reserved = Reserved::default();
        let j = Judge {
            ns: "isle",
            own: &own,
            reserved: &reserved,
            scope: None,
        };
        j.line(CommandTree::pinned(), line)
            .0
            .into_iter()
            .map(|f| (f.code.id(), f.message))
            .collect()
    }

    fn codes(line: &str) -> Vec<&'static str> {
        judge(line).into_iter().map(|(c, _)| c).collect()
    }

    /// **One line for each of the nine classes a row can state** (spec-0144
    /// acceptance 6), each admitted or refused with the code its class gives.
    #[test]
    fn each_class_takes_its_code() {
        assert!(codes("say hello").is_empty(), "none");
        assert!(
            codes("scoreboard players set #x own.score 1").is_empty(),
            "store"
        );
        assert!(codes("function isle:tick").is_empty(), "call");
        assert_eq!(
            codes("fill ~ ~ ~ ~1 ~1 ~1 minecraft:stone"),
            ["DW1149"],
            "space at a computed place"
        );
        assert_eq!(
            codes("fill 0 0 0 1 1 1 minecraft:stone"),
            ["DW1171"],
            "space at a number"
        );
        assert_eq!(codes("tp @s 0 64 0"), ["DW1149"], "bodies");
        assert_eq!(codes("give @s minecraft:stick"), ["DW1149"], "holdings");
        assert_eq!(codes("kill @a"), ["DW1149"], "harm");
        assert_eq!(
            codes("kill @e[type=minecraft:zombie]"),
            ["DW1150"],
            "harm of a body the engine may own"
        );
        assert_eq!(codes("weather rain"), ["DW1150"], "engine");
        assert_eq!(codes("reload"), ["DW1151"], "server");
        assert_eq!(codes("stop"), ["DW1147"], "above the level");
        assert_eq!(
            codes("$op $(name)"),
            ["DW1147"],
            "a macro line above the level"
        );
        assert_eq!(codes("not_a_command"), ["DW1147"]);
    }

    #[test]
    fn a_store_is_the_contents_own_or_refused() {
        assert_eq!(codes("scoreboard players set #x dw.score 1"), ["DW1150"]);
        assert_eq!(codes("$scoreboard players set #x $(o) 1"), ["DW1150"]);
        assert_eq!(codes("tag @s add dw_mine"), ["DW1150"]);
        assert!(codes("data modify storage isle:mine x set value 1").is_empty());
        assert_eq!(
            codes("data modify storage other:mine x set value 1"),
            ["DW1150"]
        );
        let m = judge("scoreboard players set #x dw.score 1");
        assert!(
            m[0].1.contains("scoreboard players set"),
            "names the row: {}",
            m[0].1
        );
    }

    #[test]
    fn a_call_names_the_campaigns_own_function() {
        assert!(codes("function #isle:all").is_empty());
        assert!(codes("schedule function isle:count 20t").is_empty());
        assert_eq!(codes("function isle:nowhere"), ["DW1148"]);
        assert_eq!(codes("function minecraft:tick"), ["DW1148"]);
        assert!(codes("execute if function isle:count run say yes").is_empty());
    }

    #[test]
    fn an_id_is_the_registrys_or_the_campaigns() {
        assert!(codes("execute if block ~ ~ ~ minecraft:stone run say s").is_empty());
        assert!(codes("execute if block ~ ~ ~ #minecraft:logs run say s").is_empty());
        assert_eq!(
            codes("execute if block ~ ~ ~ minecraft:nope run say s"),
            ["DW1148"]
        );
        assert_eq!(
            codes("execute if block ~ ~ ~ #minecraft:nope run say s"),
            ["DW1148"]
        );
        assert!(codes("particle minecraft:flame ~ ~ ~").is_empty());
        assert_eq!(codes("particle minecraft:no_spark ~ ~ ~"), ["DW1148"]);
        assert!(codes("execute if entity @e[type=minecraft:zombie] run say z").is_empty());
        assert_eq!(
            codes("execute if entity @e[type=minecraft:dragonling] run say z"),
            ["DW1148"]
        );
        assert_eq!(
            codes("execute if predicate isle:dark run say d"),
            ["DW1148"],
            "a predicate the campaign does not ship"
        );
        assert!(codes("execute if biome ~ ~ ~ #minecraft:is_ocean run say o").is_empty());
        assert!(
            codes("execute if items entity @s weapon.mainhand minecraft:stick run say s")
                .is_empty()
        );
    }
}
