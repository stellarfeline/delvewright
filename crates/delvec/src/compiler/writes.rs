//! What a command clause writes: the write class of every clause of the pinned
//! command tree (spec-0144 §5.2).
//!
//! `data/command-writes-1.21.11.tsv` gives every clause of the pinned tree a
//! class. A row is a path of node names, a class, and, for a store, the
//! argument (or arguments) that name it and the kind of store they name. A
//! clause takes the class of the longest row that is a prefix of its path
//! ([`Clause::path`]); a clause no row reaches is [`WriteClass::Any`], so the
//! table is total by construction and an unmeasured path is never read as
//! harmless. A path ending in [`END`] is an **end row**: it matches only a
//! clause that ends at the node before it, and is longer than that node's row.
//!
//! **A longer row only loosens.** No row is more adverse than a shorter row
//! that is a prefix of it ([`WriteTable::adverse_prefixes`]): a root holds the
//! most adverse class of everything beneath it, and a longer row or an end row
//! states the exception that is less, so a write nobody entered takes the
//! adverse class and never the harmless one. [`WriteTable::coverage`] holds the
//! table to the tree: every row names a path the tree holds, and every clause
//! end the tree holds ([`CommandTree::clause_ends`]) is reached by a row.
//!
//! The table is read off the clauses of a parse ([`CommandTree::parse_line`]),
//! never off a line's text. Each row is read against the pinned game in
//! `docs/reference/authored-content.md`, which states its read site.

use std::collections::BTreeMap;
use std::sync::LazyLock;

/// The last segment of an end row's path: the row matches only a clause that
/// ends at the node before it.
pub const END: &str = "$";

pub use crate::compiler::authored::WriteClass;
use crate::compiler::commands::{Clause, CommandTree};

/// The kind of named store a `store` row writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum StoreKind {
    /// A scoreboard objective.
    Objective,
    /// An entity tag.
    Tag,
    /// A bossbar, by its resource location.
    Bossbar,
    /// A command storage, by its resource location.
    Storage,
    /// An advancement, by its resource location.
    Advancement,
    /// A stopwatch, by its resource location.
    Stopwatch,
}

impl StoreKind {
    /// Every kind, in the table's order.
    pub const ALL: [StoreKind; 6] = [
        StoreKind::Objective,
        StoreKind::Tag,
        StoreKind::Bossbar,
        StoreKind::Storage,
        StoreKind::Advancement,
        StoreKind::Stopwatch,
    ];

    /// The kind's name as the table spells it.
    pub fn name(self) -> &'static str {
        match self {
            StoreKind::Objective => "objective",
            StoreKind::Tag => "tag",
            StoreKind::Bossbar => "bossbar",
            StoreKind::Storage => "storage",
            StoreKind::Advancement => "advancement",
            StoreKind::Stopwatch => "stopwatch",
        }
    }

    fn parse(s: &str) -> Option<StoreKind> {
        StoreKind::ALL.into_iter().find(|k| k.name() == s)
    }
}

/// One row of the table.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Row {
    /// The path of node names the row classes, and everything under it no
    /// longer row reaches.
    pub path: Vec<String>,
    /// The class.
    pub class: WriteClass,
    /// For a `store`: the arguments that name the store, by node name.
    pub store_args: Vec<String>,
    /// For a `store`: the kind of store they name.
    pub store_kind: Option<StoreKind>,
    /// The row's 1-based line in the table's text, so a refusal names it.
    pub line: usize,
}

impl Row {
    /// The row as the table writes its path.
    pub fn spelling(&self) -> String {
        self.path.join(" ")
    }
}

/// A clause's class, and the row that gave it (`None` for `any`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Classed<'t> {
    /// The class.
    pub class: WriteClass,
    /// The row, `None` when no row reaches the clause.
    pub row: Option<&'t Row>,
}

/// The loaded write-class table.
#[derive(Debug, Clone)]
pub struct WriteTable {
    rows: BTreeMap<Vec<String>, Row>,
}

/// How the table covers the tree.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Coverage {
    /// Clause ends the tree holds.
    pub clause_ends: usize,
    /// Of those, reached by a row.
    pub classed: usize,
    /// Of those, left to `any`, by path.
    pub left_to_any: Vec<String>,
    /// Rows whose path the tree does not hold, as `line: path`.
    pub rows_naming_nothing: Vec<String>,
    /// Rows of a `store` whose named argument is no node on the row's path or
    /// under it, as `line: path`.
    pub stores_naming_nothing: Vec<String>,
    /// Clause ends per class.
    pub by_class: BTreeMap<WriteClass, usize>,
}

impl Coverage {
    /// Whether the table is complete over the tree and every row names a path
    /// it holds.
    pub fn is_whole(&self) -> bool {
        self.left_to_any.is_empty()
            && self.rows_naming_nothing.is_empty()
            && self.stores_naming_nothing.is_empty()
            && self.classed == self.clause_ends
    }
}

static PINNED: LazyLock<WriteTable> = LazyLock::new(|| {
    WriteTable::parse(include_str!("../../data/command-writes-1.21.11.tsv"))
        .expect("the vendored write table parses")
});

impl WriteTable {
    /// The vendored 1.21.11 table, loaded once.
    pub fn pinned() -> &'static WriteTable {
        &PINNED
    }

    /// Read a table from its text. A malformed row is an error naming its line.
    pub fn parse(text: &str) -> Result<WriteTable, String> {
        let mut rows = BTreeMap::new();
        for (i, raw) in text.lines().enumerate() {
            let line = i + 1;
            if raw.is_empty() || raw.starts_with('#') {
                continue;
            }
            let cols: Vec<&str> = raw.split('\t').collect();
            if !(2..=4).contains(&cols.len()) {
                return Err(format!("line {line}: {} column(s), not 2 to 4", cols.len()));
            }
            let path: Vec<String> = cols[0].split(' ').map(str::to_string).collect();
            if path.iter().any(String::is_empty) {
                return Err(format!("line {line}: an empty node name in `{}`", cols[0]));
            }
            if path[..path.len() - 1].iter().any(|s| s == END) || path == [END] {
                return Err(format!(
                    "line {line}: `{END}` ends an end row and follows a node; `{}` is not that \
                     shape",
                    cols[0]
                ));
            }
            let class = WriteClass::parse(cols[1])
                .ok_or_else(|| format!("line {line}: no class `{}`", cols[1]))?;
            if class == WriteClass::Any {
                return Err(format!(
                    "line {line}: `any` is what no row reaches; a row states a class"
                ));
            }
            let store_args: Vec<String> = cols
                .get(2)
                .filter(|a| !a.is_empty())
                .map(|a| a.split(',').map(str::to_string).collect())
                .unwrap_or_default();
            let store_kind = match cols.get(3).filter(|k| !k.is_empty()) {
                Some(k) => Some(
                    StoreKind::parse(k)
                        .ok_or_else(|| format!("line {line}: no store kind `{k}`"))?,
                ),
                None => None,
            };
            if (class == WriteClass::Store) != (!store_args.is_empty() && store_kind.is_some()) {
                return Err(format!(
                    "line {line}: a `store` row names its argument and its kind, and no other \
                     row does"
                ));
            }
            let row = Row {
                path: path.clone(),
                class,
                store_args,
                store_kind,
                line,
            };
            if rows.insert(path, row).is_some() {
                return Err(format!("line {line}: `{}` is a second row", cols[0]));
            }
        }
        Ok(WriteTable { rows })
    }

    /// Every row, in path order.
    pub fn rows(&self) -> impl Iterator<Item = &Row> {
        self.rows.values()
    }

    /// The class of the path of node names a clause ends at: the end row of
    /// that node, else the longest row that is a prefix.
    pub fn class_of_path<S: AsRef<str>>(&self, path: &[S]) -> Classed<'_> {
        let mut path: Vec<String> = path.iter().map(|s| s.as_ref().to_string()).collect();
        path.push(END.to_string());
        let ended = self.rows.get(&path);
        path.pop();
        ended
            .or_else(|| {
                (1..=path.len())
                    .rev()
                    .find_map(|n| self.rows.get(&path[..n]))
            })
            .map_or(
                Classed {
                    class: WriteClass::Any,
                    row: None,
                },
                |row| Classed {
                    class: row.class,
                    row: Some(row),
                },
            )
    }

    /// The class of a clause.
    pub fn class_of(&self, clause: &Clause) -> Classed<'_> {
        self.class_of_path(&clause.path())
    }

    /// The named stores a clause writes, as `(kind, name)`: the tokens of the
    /// arguments its `store` row names. Empty for any other class.
    pub fn stores_of<'c>(&self, clause: &'c Clause) -> Vec<(StoreKind, &'c str)> {
        let Classed {
            class: WriteClass::Store,
            row: Some(row),
        } = self.class_of(clause)
        else {
            return Vec::new();
        };
        let Some(kind) = row.store_kind else {
            return Vec::new();
        };
        row.store_args
            .iter()
            .filter_map(|a| clause.arg(a))
            .map(|name| (kind, name))
            .collect()
    }

    /// How the table covers `tree`: every clause end classed or left to
    /// `any`, every row that names no path, every store argument that is no
    /// node of its row.
    pub fn coverage(&self, tree: &CommandTree) -> Coverage {
        let mut c = Coverage::default();
        let ends = tree.clause_ends();
        c.clause_ends = ends.len();
        for end in &ends {
            let classed = self.class_of_path(end);
            *c.by_class.entry(classed.class).or_default() += 1;
            if classed.row.is_some() {
                c.classed += 1;
            } else {
                c.left_to_any.push(end.join(" "));
            }
        }
        for row in self.rows.values() {
            let path: Vec<&str> = row.node().iter().map(String::as_str).collect();
            // An end row names the node before its `$`, which must be one a
            // clause can end at.
            let names = tree.holds_path(&path)
                && (!row.is_end() || ends.iter().any(|e| e.as_slice() == row.node()));
            if !names {
                c.rows_naming_nothing
                    .push(format!("line {}: {}", row.line, row.spelling()));
                continue;
            }
            for arg in &row.store_args {
                let named = ends.iter().any(|end| {
                    end.len() >= path.len()
                        && end[..path.len()] == row.node()[..]
                        && end.contains(arg)
                });
                if !named {
                    c.stores_naming_nothing.push(format!(
                        "line {}: {} names `{arg}`",
                        row.line,
                        row.spelling()
                    ));
                }
            }
        }
        c
    }

    /// **Every row more adverse than a shorter row that is a prefix of it**, as
    /// `(longer, shorter)` pairs, with the number of pairs compared: what the
    /// shape rule refuses. An end row's prefixes are the row of the node it
    /// ends at and every row above it.
    pub fn adverse_prefixes(&self) -> (usize, Vec<(&Row, &Row)>) {
        let mut compared = 0;
        let mut bad = Vec::new();
        for row in self.rows.values() {
            let node = row.node();
            let top = if row.is_end() {
                node.len()
            } else {
                node.len() - 1
            };
            for n in 1..=top {
                if let Some(shorter) = self.rows.get(&node[..n]) {
                    compared += 1;
                    if row.class > shorter.class {
                        bad.push((row, shorter));
                    }
                }
            }
        }
        (compared, bad)
    }
}

impl Row {
    /// Whether the row is an end row.
    pub fn is_end(&self) -> bool {
        self.path.last().map(String::as_str) == Some(END)
    }

    /// The path of the node the row classes at: its path, less an end row's
    /// [`END`].
    pub fn node(&self) -> &[String] {
        if self.is_end() {
            &self.path[..self.path.len() - 1]
        } else {
            &self.path
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> &'static CommandTree {
        CommandTree::pinned()
    }

    /// The table is total over the pinned tree: every clause end is reached by
    /// a row, every row names a path the tree holds, and every store argument
    /// is a node under its row. The counts are printed with their denominator.
    #[test]
    fn the_table_classes_every_clause_end_of_the_pinned_tree() {
        let table = WriteTable::pinned();
        let c = table.coverage(tree());
        println!(
            "command write table: {} row(s); {}/{} clause end(s) classed by a row, {} left to \
             `any`; by class: {}",
            table.rows().count(),
            c.classed,
            c.clause_ends,
            c.left_to_any.len(),
            c.by_class
                .iter()
                .map(|(k, n)| format!("{} {n}", k.word()))
                .collect::<Vec<_>>()
                .join(", ")
        );
        assert!(c.clause_ends > 0, "the tree holds clause ends");
        assert!(c.left_to_any.is_empty(), "left to any: {:?}", c.left_to_any);
        assert!(
            c.rows_naming_nothing.is_empty(),
            "{:?}",
            c.rows_naming_nothing
        );
        assert!(
            c.stores_naming_nothing.is_empty(),
            "{:?}",
            c.stores_naming_nothing
        );
        assert_eq!(c.classed, c.clause_ends);
        assert!(c.is_whole());
    }

    /// The tree's own count of clause ends, measured by a second method: the
    /// raw JSON walked here with no use of [`CommandTree`].
    #[test]
    fn the_clause_ends_are_the_trees() {
        fn walk(v: &serde_json::Value, n: &mut usize) {
            if let Some(kids) = v.get("children").and_then(|c| c.as_object()) {
                for child in kids.values() {
                    let exec = child.get("executable").and_then(|e| e.as_bool()) == Some(true);
                    let redirect = child.get("redirect").is_some();
                    let leaf = child
                        .get("children")
                        .and_then(|c| c.as_object())
                        .is_none_or(|c| c.is_empty());
                    if exec || redirect || (leaf && !exec && !redirect) {
                        *n += 1;
                    }
                    walk(child, n);
                }
            }
        }
        let raw: serde_json::Value =
            serde_json::from_str(include_str!("../../data/commands-1.21.11.json")).unwrap();
        let mut n = 0;
        walk(&raw, &mut n);
        assert_eq!(tree().clause_ends().len(), n);
    }

    /// A planted row that names no path the tree holds is red, naming it.
    #[test]
    fn a_row_naming_no_path_is_red() {
        let text = format!(
            "{}fill nowhere\tnone\n",
            include_str!("../../data/command-writes-1.21.11.tsv")
        );
        let c = WriteTable::parse(&text).unwrap().coverage(tree());
        assert!(!c.is_whole());
        assert_eq!(
            c.rows_naming_nothing.len(),
            1,
            "{:?}",
            c.rows_naming_nothing
        );
        assert!(c.rows_naming_nothing[0].ends_with("fill nowhere"));
    }

    /// A store row naming an argument its path does not have is red.
    #[test]
    fn a_store_naming_no_argument_is_red() {
        let text = include_str!("../../data/command-writes-1.21.11.tsv").replace(
            "tag targets add\tstore\tname\ttag",
            "tag targets add\tstore\tnamed\ttag",
        );
        let c = WriteTable::parse(&text).unwrap().coverage(tree());
        assert_eq!(c.stores_naming_nothing.len(), 1, "{c:?}");
    }

    /// **No row is more adverse than a shorter row that is its prefix**
    /// (spec-0144 §5.2): the pairs compared are printed, and none is red.
    #[test]
    fn no_row_is_more_adverse_than_its_prefix() {
        let (compared, bad) = WriteTable::pinned().adverse_prefixes();
        println!(
            "command write table: {compared} (row, shorter prefix row) pair(s) compared, {} more \
             adverse than its prefix",
            bad.len()
        );
        assert!(compared > 0, "the table holds rows beneath rows");
        let named: Vec<String> = bad
            .iter()
            .map(|(r, s)| {
                format!(
                    "`{}` {} under `{}` {}",
                    r.spelling(),
                    r.class.word(),
                    s.spelling(),
                    s.class.word()
                )
            })
            .collect();
        assert!(named.is_empty(), "{named:#?}");
    }

    /// A planted row more adverse than its prefix is red, naming the pair.
    #[test]
    fn a_row_more_adverse_than_its_prefix_is_red() {
        let text = include_str!("../../data/command-writes-1.21.11.tsv").replace(
            "gamerule keep_inventory $\tnone",
            "gamerule keep_inventory $\tserver",
        );
        let planted = WriteTable::parse(&text).unwrap();
        let (_, bad) = planted.adverse_prefixes();
        assert_eq!(bad.len(), 1, "{bad:?}");
        assert_eq!(bad[0].0.spelling(), "gamerule keep_inventory $");
        assert_eq!(bad[0].1.spelling(), "gamerule");
    }

    /// An end row matches only a clause that ends at its node: `gamerule
    /// <rule>` is the query, and `gamerule <rule> value` is the engine's
    /// root class.
    #[test]
    fn an_end_row_matches_only_the_clause_that_ends_at_its_node() {
        let t = WriteTable::pinned();
        let ended = t.class_of_path(&["gamerule", "keep_inventory"]);
        assert_eq!(ended.class, WriteClass::None);
        assert!(ended.row.is_some_and(Row::is_end));
        let valued = t.class_of_path(&["gamerule", "keep_inventory", "value"]);
        assert_eq!(valued.class, WriteClass::Engine);
        assert_eq!(valued.row.map(Row::spelling).as_deref(), Some("gamerule"));
        // An end row whose node is no clause end names nothing.
        let c = WriteTable::parse("random roll $\tnone\n")
            .unwrap()
            .coverage(tree());
        assert_eq!(
            c.rows_naming_nothing,
            vec!["line 1: random roll $".to_string()]
        );
        assert!(WriteTable::parse("gamerule $ x\tnone\n").is_err());
    }

    /// **No deletion admits more** (spec-0144 acceptance 5): deleting any one
    /// row moves every clause end it classed to `any` or to a shorter row of a
    /// class no less adverse. Asserted for every row; the deletions that go to
    /// `any` and to a shorter row are counted and printed.
    #[test]
    fn deleting_a_row_admits_nothing_the_whole_table_refuses() {
        let full = WriteTable::pinned();
        let ends = tree().clause_ends();
        let (mut to_any, mut to_shorter, mut looser) = (0usize, 0usize, Vec::new());
        for row in full.rows() {
            let mut cut = full.clone();
            cut.rows.remove(&row.path);
            let under: Vec<&Vec<String>> = ends
                .iter()
                .filter(|e| full.class_of_path(e).row.map(|r| &r.path) == Some(&row.path))
                .collect();
            assert!(
                !under.is_empty(),
                "row `{}` classes no clause end",
                row.spelling()
            );
            let after: Vec<Classed<'_>> = under.iter().map(|e| cut.class_of_path(e)).collect();
            if after.iter().all(|c| c.row.is_none()) {
                to_any += 1;
            } else {
                to_shorter += 1;
            }
            for (e, c) in under.iter().zip(&after) {
                if c.class < row.class {
                    looser.push(format!(
                        "deleting `{}` ({}) leaves `{}` {}",
                        row.spelling(),
                        row.class.word(),
                        e.join(" "),
                        c.class.word()
                    ));
                }
            }
        }
        println!(
            "deleting one row of {}: {to_any} leave their clause ends to `any`, {to_shorter} \
             to a shorter row; {} clause end(s) loosened",
            full.rows().count(),
            looser.len()
        );
        assert_eq!(to_any + to_shorter, full.rows().count());
        assert!(looser.is_empty(), "{looser:#?}");
        // A planted perturbation: deleting the one `fill` row leaves `fill`
        // to `any`.
        let mut cut = full.clone();
        cut.rows.remove(&vec!["fill".to_string()]);
        assert_eq!(
            cut.class_of_path(&["fill", "from", "to", "block"]).class,
            WriteClass::Any
        );
    }

    /// The class of a clause of a parse, and the store it names.
    #[test]
    fn a_clause_takes_its_rows_class_and_names_its_store() {
        let table = WriteTable::pinned();
        let classes = |line: &str| -> Vec<(WriteClass, Vec<(StoreKind, String)>)> {
            let parses = tree().parse_line(line).unwrap();
            parses[0]
                .clauses
                .iter()
                .map(|c| {
                    (
                        table.class_of(c).class,
                        table
                            .stores_of(c)
                            .into_iter()
                            .map(|(k, n)| (k, n.to_string()))
                            .collect(),
                    )
                })
                .collect()
        };
        use StoreKind as K;
        use WriteClass as W;
        assert_eq!(
            classes("scoreboard players set #x own.score 1"),
            vec![(W::Store, vec![(K::Objective, "own.score".to_string())])]
        );
        assert_eq!(
            classes("execute as @a at @s run fill ~ ~ ~ ~1 ~1 ~1 minecraft:stone"),
            vec![
                (W::None, vec![]),
                (W::None, vec![]),
                (W::Call, vec![]),
                (W::Space, vec![]),
            ]
        );
        assert_eq!(
            classes("execute store result score @s own.n run tag @s add own_t"),
            vec![
                (W::Store, vec![(K::Objective, "own.n".to_string())]),
                (W::Call, vec![]),
                (W::Store, vec![(K::Tag, "own_t".to_string())]),
            ]
        );
        assert_eq!(
            classes("scoreboard players operation #a own.a >< #b own.b"),
            vec![(
                W::Store,
                vec![
                    (K::Objective, "own.a".to_string()),
                    (K::Objective, "own.b".to_string())
                ]
            )]
        );
        assert_eq!(classes("gamerule keep_inventory")[0].0, W::None);
        assert_eq!(classes("gamerule keep_inventory true")[0].0, W::Engine);
        assert_eq!(classes("difficulty")[0].0, W::None);
        assert_eq!(classes("difficulty hard")[0].0, W::Engine);
        assert_eq!(classes("random value 1..6")[0].0, W::None);
        assert_eq!(classes("random value 1..6 own:dice")[0].0, W::Engine);
        assert_eq!(classes("return 1")[0].0, W::None);
        assert_eq!(classes("return fail")[0].0, W::None);
        assert_eq!(classes("return run say hi")[0].0, W::Call);
        assert_eq!(classes("reload")[0].0, W::Server);
        assert_eq!(classes("kill @e[type=minecraft:zombie]")[0].0, W::Harm);
        assert_eq!(classes("give @s minecraft:stick 1")[0].0, W::Holdings);
        assert_eq!(classes("summon minecraft:pig ~ ~ ~")[0].0, W::Bodies);
        assert_eq!(
            classes("execute if function own:f run say hi")[0].0,
            W::Call,
            "`execute if function` runs the function"
        );
        let tp = classes("tp @s 0 64 0");
        assert!(tp.iter().all(|(c, _)| *c == W::Bodies), "{tp:?}");
        let xp = classes("xp query @s points");
        assert_eq!(xp.iter().map(|c| c.0).max(), Some(W::None));
        let xp = classes("xp add @s 5 points");
        assert_eq!(xp.iter().map(|c| c.0).max(), Some(W::Holdings));
    }
}
