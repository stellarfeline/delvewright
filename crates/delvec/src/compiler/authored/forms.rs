//! **The form of a write clause** (spec-0148 §2.1): which of the forms of
//! §4.1, §8.3, §9 and §10 a clause of the four facts may take, and which of its
//! arguments decide its target.
//!
//! `data/write-forms-1.21.11.tsv` names, for a clause end of the four facts,
//! the forms a clause ending there may take and its target arguments. A row is
//! one clause end, exactly; a clause end of the four facts that no row names
//! has no form, and is `DW1149`. Where a row names more than one form, the
//! target decides among them (§8.2, read by the rounds that enter those
//! forms). Every argument the clause passes that is not a target argument is
//! its value. [`FormTable::census`] holds the table to the pinned tree: every
//! row a clause end of one of the four facts, every target argument a node of
//! its path, every clause end of the four facts read or unread.
//!
//! The table is read off the clauses of a parse ([`CommandTree::parse_line`]),
//! never off a line's text.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use super::WriteClass;
use crate::compiler::commands::CommandTree;
use crate::compiler::writes::WriteTable;

/// The table's path, as a diagnostic and a test name it.
pub const TABLE: &str = "crates/delvec/data/write-forms-1.21.11.tsv";

/// A form of a write (spec-0148 §4.1, §8.3, §9, §10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum Form {
    /// `setblock`, bare or with `replace` or `strict`.
    Set,
    /// `setblock … keep`.
    SetKept,
    /// `fill`, bare, `replace` with no filter, or `strict`.
    Fill,
    /// `fill … hollow` or `outline`.
    FillShell,
    /// `fill … keep`, or `replace <filter>`.
    FillFiltered,
    /// `clone` in one dimension.
    Clone,
    /// `summon`.
    Make,
    /// `teleport` of one engine body by its name.
    PutBody,
    /// `teleport` of the whole party.
    PutParty,
    /// `summon minecraft:lightning_bolt` with no data: a `make` the value
    /// decides; no row names it.
    StrikeHere,
    /// A write of the content's own bodies.
    ChangeOwn,
    /// `effect give` to players only.
    AffectParty,
    /// `rotate` of players only.
    TurnParty,
    /// `give`.
    Hand,
    /// `clear` of one item.
    Take,
    /// `damage` of a volume's caught members.
    Hurt,
    /// A `make` of a striking type: a `make` the value decides; no row names
    /// it.
    Strike,
    /// A clause that redirects to another and writes nothing itself (`tp`).
    Redirect,
}

impl Form {
    /// Every form, in the table's order of the spec's sections.
    pub const ALL: [Form; 18] = [
        Form::Set,
        Form::SetKept,
        Form::Fill,
        Form::FillShell,
        Form::FillFiltered,
        Form::Clone,
        Form::Make,
        Form::PutBody,
        Form::PutParty,
        Form::StrikeHere,
        Form::ChangeOwn,
        Form::AffectParty,
        Form::TurnParty,
        Form::Hand,
        Form::Take,
        Form::Hurt,
        Form::Strike,
        Form::Redirect,
    ];

    /// The form's name as the table and the spec spell it.
    pub fn word(self) -> &'static str {
        match self {
            Form::Set => "set",
            Form::SetKept => "set-kept",
            Form::Fill => "fill",
            Form::FillShell => "fill-shell",
            Form::FillFiltered => "fill-filtered",
            Form::Clone => "clone",
            Form::Make => "make",
            Form::PutBody => "put-body",
            Form::PutParty => "put-party",
            Form::StrikeHere => "strike-here",
            Form::ChangeOwn => "change-own",
            Form::AffectParty => "affect-party",
            Form::TurnParty => "turn-party",
            Form::Hand => "hand",
            Form::Take => "take",
            Form::Hurt => "hurt",
            Form::Strike => "strike",
            Form::Redirect => "redirect",
        }
    }

    /// The form a word names.
    pub fn parse(word: &str) -> Option<Form> {
        Form::ALL.into_iter().find(|f| f.word() == word)
    }

    /// Whether a row may name the form: `strike-here` and `strike` are a
    /// `make` its value decides.
    pub fn by_row(self) -> bool {
        !matches!(self, Form::StrikeHere | Form::Strike)
    }

    /// The fact the form writes; `None` for a redirect.
    pub fn fact(self) -> Option<WriteClass> {
        Some(match self {
            Form::Set
            | Form::SetKept
            | Form::Fill
            | Form::FillShell
            | Form::FillFiltered
            | Form::Clone => WriteClass::Space,
            Form::Make
            | Form::PutBody
            | Form::PutParty
            | Form::StrikeHere
            | Form::ChangeOwn
            | Form::AffectParty
            | Form::TurnParty => WriteClass::Bodies,
            Form::Hand | Form::Take => WriteClass::Holdings,
            Form::Hurt | Form::Strike => WriteClass::Harm,
            Form::Redirect => return None,
        })
    }
}

/// What decides a write's target, as a row names it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum TargetArg {
    /// An argument node of the row's path.
    Arg(String),
    /// The source's position: the clause names none (`~`).
    Source,
    /// The executor: the clause names nobody (`@s`).
    Executor,
}

impl TargetArg {
    /// The entry as the table spells it.
    pub fn word(&self) -> &str {
        match self {
            TargetArg::Arg(a) => a,
            TargetArg::Source => "~",
            TargetArg::Executor => "@s",
        }
    }
}

/// One row of the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormRow {
    /// The path of node names to the clause end it reads.
    pub path: Vec<String>,
    /// The forms a clause ending there may take, in the row's order.
    pub forms: Vec<Form>,
    /// What decides its target, in the row's order.
    pub targets: Vec<TargetArg>,
    /// The row's 1-based line in the table's text.
    pub line: usize,
}

impl FormRow {
    /// The row as the table writes its path.
    pub fn spelling(&self) -> String {
        self.path.join(" ")
    }

    /// The forms, as the table spells them.
    pub fn forms_words(&self) -> String {
        self.forms
            .iter()
            .map(|f| f.word())
            .collect::<Vec<_>>()
            .join(",")
    }
}

/// The loaded form table.
#[derive(Debug, Clone)]
pub struct FormTable {
    rows: BTreeMap<Vec<String>, FormRow>,
}

/// How the table covers the clause ends of the four facts.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Census {
    /// Every clause end of the tree whose write class is one of the four
    /// facts, in the tree's order.
    pub clause_ends: Vec<String>,
    /// Of those, read by a row, by the fact of its class.
    pub read: BTreeMap<WriteClass, Vec<String>>,
    /// Of those, named by no row.
    pub unread: Vec<String>,
    /// Rows whose path the tree does not hold, as `line N: path`.
    pub rows_naming_nothing: Vec<String>,
    /// Rows whose path the tree holds but is no clause end, or a clause end of
    /// no fact, as `line N: path`.
    pub rows_reading_nothing: Vec<String>,
    /// Rows a target argument of which is no argument node of the path, as
    /// `line N: path names arg`.
    pub targets_naming_nothing: Vec<String>,
}

impl Census {
    /// How many clause ends a row reads.
    pub fn read_count(&self) -> usize {
        self.read.values().map(Vec::len).sum()
    }

    /// Whether every row reads a clause end of the four facts, every target
    /// argument is on its path, and the clause ends are exactly the read and
    /// the unread.
    pub fn is_whole(&self) -> bool {
        self.rows_naming_nothing.is_empty()
            && self.rows_reading_nothing.is_empty()
            && self.targets_naming_nothing.is_empty()
            && self.read_count() + self.unread.len() == self.clause_ends.len()
    }
}

/// Whether a class is one of the four facts a write of the proof model writes.
pub fn is_fact(class: WriteClass) -> bool {
    matches!(
        class,
        WriteClass::Space | WriteClass::Bodies | WriteClass::Holdings | WriteClass::Harm
    )
}

static PINNED: LazyLock<FormTable> = LazyLock::new(|| {
    FormTable::parse(include_str!("../../../data/write-forms-1.21.11.tsv"))
        .expect("the vendored form table parses")
});

impl FormTable {
    /// The vendored 1.21.11 table, loaded once.
    pub fn pinned() -> &'static FormTable {
        &PINNED
    }

    /// Read a table from its text. A malformed or repeated row is an error
    /// naming its line.
    pub fn parse(text: &str) -> Result<FormTable, String> {
        let mut rows = BTreeMap::new();
        for (i, raw) in text.lines().enumerate() {
            let line = i + 1;
            if raw.is_empty() || raw.starts_with('#') {
                continue;
            }
            let cols: Vec<&str> = raw.split('\t').collect();
            if cols.len() != 3 {
                return Err(format!("line {line}: {} column(s), not 3", cols.len()));
            }
            let path: Vec<String> = cols[0].split(' ').map(str::to_string).collect();
            if path.iter().any(String::is_empty) {
                return Err(format!("line {line}: an empty node name in `{}`", cols[0]));
            }
            let mut forms = Vec::new();
            for w in cols[1].split(',') {
                let form = Form::parse(w)
                    .filter(|f| f.by_row())
                    .ok_or_else(|| format!("line {line}: no form a row may name, `{w}`"))?;
                if forms.contains(&form) {
                    return Err(format!("line {line}: `{w}` named twice"));
                }
                forms.push(form);
            }
            if forms.contains(&Form::Redirect) && forms.len() > 1 {
                return Err(format!(
                    "line {line}: `redirect` writes nothing and stands alone"
                ));
            }
            let targets: Vec<TargetArg> = if cols[2] == "-" {
                Vec::new()
            } else {
                cols[2]
                    .split(',')
                    .map(|w| match w {
                        "" => Err(format!("line {line}: an empty target argument")),
                        "~" => Ok(TargetArg::Source),
                        "@s" => Ok(TargetArg::Executor),
                        a => Ok(TargetArg::Arg(a.to_string())),
                    })
                    .collect::<Result<_, _>>()?
            };
            if targets.is_empty() != (forms == [Form::Redirect]) {
                return Err(format!(
                    "line {line}: a row names its target arguments, and only a `redirect` \
                     names none (`-`)"
                ));
            }
            let row = FormRow {
                path: path.clone(),
                forms,
                targets,
                line,
            };
            if rows.insert(path, row).is_some() {
                return Err(format!("line {line}: `{}` is a second row", cols[0]));
            }
        }
        Ok(FormTable { rows })
    }

    /// Every row, in path order.
    pub fn rows(&self) -> impl Iterator<Item = &FormRow> {
        self.rows.values()
    }

    /// The row of a clause end, by its whole path of node names.
    pub fn row_of<S: AsRef<str>>(&self, path: &[S]) -> Option<&FormRow> {
        let key: Vec<String> = path.iter().map(|s| s.as_ref().to_string()).collect();
        self.rows.get(&key)
    }

    /// **How the table covers `tree`**: every clause end whose class in the
    /// write table is one of the four facts read by a row or unread; every row
    /// that names no path, reads no such clause end, or names a target
    /// argument off its path.
    pub fn census(&self, tree: &CommandTree, writes: &WriteTable) -> Census {
        let ends: Vec<Vec<String>> = tree
            .clause_ends()
            .into_iter()
            .filter(|e| is_fact(writes.class_of_path(e).class))
            .collect();
        let mut c = Census {
            clause_ends: ends.iter().map(|e| e.join(" ")).collect(),
            ..Census::default()
        };
        for end in &ends {
            match self.row_of(end) {
                Some(_) => c
                    .read
                    .entry(writes.class_of_path(end).class)
                    .or_default()
                    .push(end.join(" ")),
                None => c.unread.push(end.join(" ")),
            }
        }
        for row in self.rows.values() {
            let at = format!("line {}: {}", row.line, row.spelling());
            let path: Vec<&str> = row.path.iter().map(String::as_str).collect();
            if !tree.holds_path(&path) {
                c.rows_naming_nothing.push(at);
                continue;
            }
            if !ends.contains(&row.path) {
                c.rows_reading_nothing.push(at);
                continue;
            }
            for t in &row.targets {
                if let TargetArg::Arg(a) = t {
                    let k = row.path.iter().position(|n| n == a);
                    let is_arg = k.is_some_and(|k| tree.parser_at(&path[..=k]).is_some());
                    if !is_arg {
                        c.targets_naming_nothing.push(format!("{at} names `{a}`"));
                    }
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

    /// **The table is held to the pinned tree** (spec-0148 §2.1, acceptance
    /// 2): every row reads a clause end whose class is one of the four facts,
    /// every target argument is an argument node of its path, and the clause
    /// ends of the four facts are exactly the read and the unread. The counts
    /// are printed with their denominator.
    #[test]
    fn the_form_table_is_held_to_the_pinned_tree() {
        let t = FormTable::pinned();
        let c = t.census(tree(), WriteTable::pinned());
        let per_fact: Vec<String> = c
            .read
            .iter()
            .map(|(k, v)| format!("{} {}", k.word(), v.len()))
            .collect();
        println!(
            "write forms: {} row(s); {} clause end(s) of the four facts, {} read by a row ({}), \
             {} unread",
            t.rows().count(),
            c.clause_ends.len(),
            c.read_count(),
            per_fact.join(", "),
            c.unread.len()
        );
        assert!(
            !c.clause_ends.is_empty(),
            "the tree holds clause ends of the facts"
        );
        assert!(c.read_count() > 0, "a row reads a clause end");
        assert_eq!(c.read_count(), t.rows().count(), "one clause end per row");
        assert!(
            c.rows_naming_nothing.is_empty(),
            "{:?}",
            c.rows_naming_nothing
        );
        assert!(
            c.rows_reading_nothing.is_empty(),
            "{:?}",
            c.rows_reading_nothing
        );
        assert!(
            c.targets_naming_nothing.is_empty(),
            "{:?}",
            c.targets_naming_nothing
        );
        assert_eq!(c.read_count() + c.unread.len(), c.clause_ends.len());
        assert!(c.is_whole());
    }

    /// The clause ends of the four facts, counted a second way: the raw
    /// vendored tree walked with no [`CommandTree`], each end classed by the
    /// write table's text read with no [`WriteTable`].
    #[test]
    fn the_clause_ends_of_the_facts_are_the_trees() {
        let mut rows: BTreeMap<Vec<String>, String> = BTreeMap::new();
        for l in include_str!("../../../data/command-writes-1.21.11.tsv").lines() {
            if l.is_empty() || l.starts_with('#') {
                continue;
            }
            let cols: Vec<&str> = l.split('\t').collect();
            rows.insert(
                cols[0].split(' ').map(str::to_string).collect(),
                cols[1].to_string(),
            );
        }
        let class = |p: &[String]| -> String {
            let mut ended = p.to_vec();
            ended.push("$".to_string());
            if let Some(c) = rows.get(&ended) {
                return c.clone();
            }
            (1..=p.len())
                .rev()
                .find_map(|n| rows.get(&p[..n]).cloned())
                .unwrap_or_else(|| "any".to_string())
        };
        fn walk(v: &serde_json::Value, path: &mut Vec<String>, out: &mut Vec<Vec<String>>) {
            if let Some(kids) = v.get("children").and_then(|c| c.as_object()) {
                for (name, child) in kids {
                    path.push(name.clone());
                    let exec = child.get("executable").and_then(|e| e.as_bool()) == Some(true);
                    let redirect = child.get("redirect").is_some();
                    let leaf = child
                        .get("children")
                        .and_then(|c| c.as_object())
                        .is_none_or(|c| c.is_empty());
                    if exec || redirect || leaf {
                        out.push(path.clone());
                    }
                    walk(child, path, out);
                    path.pop();
                }
            }
        }
        let raw: serde_json::Value =
            serde_json::from_str(include_str!("../../../data/commands-1.21.11.json")).unwrap();
        let mut ends = Vec::new();
        walk(&raw, &mut Vec::new(), &mut ends);
        let facts = ends
            .iter()
            .filter(|e| ["space", "bodies", "holdings", "harm"].contains(&class(e).as_str()))
            .count();
        let c = FormTable::pinned().census(tree(), WriteTable::pinned());
        println!("clause ends of the four facts, counted off the raw tree: {facts}");
        assert_eq!(c.clause_ends.len(), facts);
    }

    /// A planted row naming no path is red, naming it.
    #[test]
    fn a_row_naming_no_path_is_red() {
        let text = format!(
            "{}setblock nowhere\tset\tpos\n",
            include_str!("../../../data/write-forms-1.21.11.tsv")
        );
        let c = FormTable::parse(&text)
            .unwrap()
            .census(tree(), WriteTable::pinned());
        assert!(!c.is_whole());
        assert_eq!(c.rows_naming_nothing.len(), 1, "{c:?}");
        assert!(c.rows_naming_nothing[0].ends_with("setblock nowhere"));
    }

    /// A planted row on a node that is no clause end, or a clause end of no
    /// fact, reads nothing and is red.
    #[test]
    fn a_row_reading_no_clause_end_of_a_fact_is_red() {
        for planted in ["setblock pos\tset\tpos\n", "say message\tset\tmessage\n"] {
            let text = format!(
                "{}{planted}",
                include_str!("../../../data/write-forms-1.21.11.tsv")
            );
            let c = FormTable::parse(&text)
                .unwrap()
                .census(tree(), WriteTable::pinned());
            assert_eq!(c.rows_reading_nothing.len(), 1, "{planted}: {c:?}");
            assert!(!c.is_whole());
        }
    }

    /// A target argument off the row's path, or a literal named as one, is
    /// red.
    #[test]
    fn a_target_argument_off_the_path_is_red() {
        let text = include_str!("../../../data/write-forms-1.21.11.tsv").replace(
            "setblock pos block\tset\tpos\n",
            "setblock pos block\tset\tposition\n",
        );
        let c = FormTable::parse(&text)
            .unwrap()
            .census(tree(), WriteTable::pinned());
        assert_eq!(c.targets_naming_nothing.len(), 1, "{c:?}");
        let text = include_str!("../../../data/write-forms-1.21.11.tsv").replace(
            "setblock pos block\tset\tpos\n",
            "setblock pos block\tset\tsetblock\n",
        );
        let c = FormTable::parse(&text)
            .unwrap()
            .census(tree(), WriteTable::pinned());
        assert_eq!(c.targets_naming_nothing.len(), 1, "{c:?}");
    }

    /// Deleting a row leaves its clause end unread: the count moves by one.
    #[test]
    fn deleting_a_row_leaves_its_clause_end_unread() {
        let full = FormTable::pinned().census(tree(), WriteTable::pinned());
        let text = include_str!("../../../data/write-forms-1.21.11.tsv")
            .replace("setblock pos block keep\tset-kept\tpos\n", "");
        let cut = FormTable::parse(&text)
            .unwrap()
            .census(tree(), WriteTable::pinned());
        assert_eq!(cut.unread.len(), full.unread.len() + 1);
        assert!(cut.unread.contains(&"setblock pos block keep".to_string()));
        assert!(cut.is_whole());
    }

    #[test]
    fn a_malformed_row_is_refused_naming_its_line() {
        for bad in [
            "setblock pos block\tset\n",
            "setblock pos block\tsetting\tpos\n",
            "setblock pos block\tstrike\tpos\n",
            "setblock pos block\tset,set\tpos\n",
            "setblock pos block\tset\t-\n",
            "tp\tredirect,set\t-\n",
            "tp\tredirect\tpos\n",
        ] {
            let e = FormTable::parse(bad).unwrap_err();
            assert!(e.starts_with("line 1:"), "{bad}: {e}");
        }
        let e = FormTable::parse("tp\tredirect\t-\ntp\tredirect\t-\n").unwrap_err();
        assert!(e.contains("second row"), "{e}");
    }

    /// Every form a row may name is named by some row, and the two a value
    /// decides by none.
    #[test]
    fn every_form_a_row_may_name_is_named() {
        let named: std::collections::BTreeSet<Form> = FormTable::pinned()
            .rows()
            .flat_map(|r| r.forms.iter().copied())
            .collect();
        for f in Form::ALL {
            assert_eq!(named.contains(&f), f.by_row(), "{}", f.word());
            assert_eq!(Form::parse(f.word()), Some(f));
        }
    }
}
