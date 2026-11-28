//! What a command clause writes: the write class of every clause of the pinned
//! command tree (spec-0144 §5.2).
//!
//! `data/command-writes-1.21.11.tsv` gives every clause of the pinned tree a
//! class. A row is a path of node names, a class, and, for a store, the
//! argument (or arguments) that name it and the kind of store they name. A
//! clause takes the class of the longest row that is a prefix of its path
//! ([`Clause::path`]); a clause no row reaches is [`WriteClass::Any`], so the
//! table is total by construction and an unmeasured path is never read as
//! harmless. [`WriteTable::coverage`] holds the table to the tree: every row
//! names a path the tree holds, and every clause end the tree holds
//! ([`CommandTree::clause_ends`]) is reached by a row.
//!
//! The table is read off the clauses of a parse ([`CommandTree::parse_line`]),
//! never off a line's text. Each row is read against the pinned game in
//! `docs/reference/authored-content.md`, which states its read site.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::LazyLock;

use crate::compiler::commands::{Clause, CommandTree};

/// What a clause writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WriteClass {
    /// Nothing the proofs or the engine hold: what is shown, said, heard or
    /// drawn; a query; control flow.
    None,
    /// One named store the engine and the content share by name: a score, a
    /// tag, a bossbar, a command storage, an advancement, a stopwatch.
    Store,
    /// Nothing itself: it runs a function now or later.
    Call,
    /// The world's blocks.
    Space,
    /// A body: where it is, what it is, what it carries on it.
    Bodies,
    /// What a player holds.
    Holdings,
    /// What a body survives.
    Harm,
    /// A rule of the world the engine sets and its proofs read.
    Engine,
    /// The server and not the world.
    Server,
    /// Unknown: it may write every fact.
    Any,
}

impl WriteClass {
    /// Every class, in the table's order.
    pub const ALL: [WriteClass; 10] = [
        WriteClass::None,
        WriteClass::Store,
        WriteClass::Call,
        WriteClass::Space,
        WriteClass::Bodies,
        WriteClass::Holdings,
        WriteClass::Harm,
        WriteClass::Engine,
        WriteClass::Server,
        WriteClass::Any,
    ];

    /// The class's name as the table spells it.
    pub fn name(self) -> &'static str {
        match self {
            WriteClass::None => "none",
            WriteClass::Store => "store",
            WriteClass::Call => "call",
            WriteClass::Space => "space",
            WriteClass::Bodies => "bodies",
            WriteClass::Holdings => "holdings",
            WriteClass::Harm => "harm",
            WriteClass::Engine => "engine",
            WriteClass::Server => "server",
            WriteClass::Any => "any",
        }
    }

    fn parse(s: &str) -> Option<WriteClass> {
        WriteClass::ALL.into_iter().find(|c| c.name() == s)
    }
}

impl fmt::Display for WriteClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The kind of named store a `store` row writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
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
#[derive(Debug, Clone, PartialEq, Eq)]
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
            let class = WriteClass::parse(cols[1])
                .ok_or_else(|| format!("line {line}: no class `{}`", cols[1]))?;
            if class == WriteClass::Any {
                return Err(format!(
                    "line {line}: `any` is what no row means; a row states a class"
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

    /// The class of a path of node names: the longest row that is a prefix.
    pub fn class_of_path<S: AsRef<str>>(&self, path: &[S]) -> Classed<'_> {
        let path: Vec<String> = path.iter().map(|s| s.as_ref().to_string()).collect();
        (1..=path.len())
            .rev()
            .find_map(|n| self.rows.get(&path[..n]))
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
            let path: Vec<&str> = row.path.iter().map(String::as_str).collect();
            if !tree.holds_path(&path) {
                c.rows_naming_nothing
                    .push(format!("line {}: {}", row.line, row.spelling()));
                continue;
            }
            for arg in &row.store_args {
                let named = ends.iter().any(|end| {
                    end.len() >= path.len()
                        && end[..path.len()] == row.path[..]
                        && end[path.len()..].contains(arg)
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
                .map(|(k, n)| format!("{k} {n}"))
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

    /// Deleting a row with no row above it leaves the clause ends under it to
    /// `any`; each row's deletion is measured, and the rows whose deletion
    /// falls back to a shorter row instead are counted and printed.
    #[test]
    fn deleting_a_row_leaves_its_clause_ends_to_a_shorter_row_or_to_any() {
        let full = WriteTable::pinned();
        let ends = tree().clause_ends();
        let (mut to_any, mut to_shorter, mut to_less_adverse) = (0usize, 0usize, Vec::new());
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
            if under
                .iter()
                .all(|e| cut.class_of_path(e).class == WriteClass::Any)
            {
                to_any += 1;
            } else {
                to_shorter += 1;
                if under.iter().any(|e| cut.class_of_path(e).class < row.class) {
                    to_less_adverse.push(row.spelling());
                }
            }
        }
        println!(
            "deleting one row of {}: {to_any} leave their clause ends to `any`, {to_shorter} \
             fall back to a shorter row, {} of them to a class before their own ({})",
            full.rows().count(),
            to_less_adverse.len(),
            to_less_adverse.join("; ")
        );
        assert_eq!(to_any + to_shorter, full.rows().count());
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
