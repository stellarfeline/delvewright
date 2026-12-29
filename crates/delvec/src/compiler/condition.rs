//! **The reading of a condition's clause** (spec-0145 §2, §4.1): what one
//! conditional clause of the game's own `execute` is to the engine — the
//! atom it is, the form it is written in, and its polarity — and the forms a
//! `party` condition may not hold because their answer depends on where and as
//! whom the clause runs.
//!
//! A clause is read off the parse of the line `execute <clause>` by the one
//! command walk ([`CommandTree::parse_line`]), never off its text.
//! `data/condition-atoms-1.21.11.tsv` gives a clause end under `execute if` a
//! [`Reading`]; a clause end no row names is opaque, so the table is total by
//! construction ([`AtomTable::census`] holds it to the tree). A row serves both
//! polarities: the polarity is the clause's root literal, and each reading
//! states which polarities its form reads ([`Form`]). A clause takes a row's
//! reading only in the form the reading states and is opaque in any other.
//!
//! Which flag, datum or place a clause names is the campaign's, so the reading
//! asks the caller ([`Names`]): the holder and objective a `{{score:…}}` name
//! expands to, and the selector arguments a `{{within:…}}` name expands to.
//!
//! Everything here is pure: no diagnostic is raised, no document is read.
//! Each row and each form is read against the pinned game in
//! `docs/reference/authored-content.md`, which states its read site.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use delvewright_dsl::{DwCode, ExitTier};

use crate::compiler::commands::{Clause, ClauseEnd, CommandError, CommandTree, Parse, Selector};

/// The path every clause end of the table is under, and the two roots a
/// clause may begin at.
pub const IF: [&str; 2] = ["execute", "if"];
/// The root of a clause of the other polarity.
pub const UNLESS: [&str; 2] = ["execute", "unless"];

/// What a row says a clause ending at its node may be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub enum Reading {
    /// A flag or a datum of the story, read by its score.
    Story,
    /// A member standing in a named box.
    Place,
    /// An item a member holds.
    Holding,
    /// The state of a block a member acts on (spec-0148 §7.1).
    Entry,
}

impl Reading {
    /// Every reading, in the table's order.
    pub const ALL: [Reading; 4] = [
        Reading::Story,
        Reading::Place,
        Reading::Holding,
        Reading::Entry,
    ];

    /// The reading's name as the table spells it.
    pub const fn word(self) -> &'static str {
        match self {
            Reading::Story => "story",
            Reading::Place => "place",
            Reading::Holding => "holding",
            Reading::Entry => "entry",
        }
    }

    fn parse(s: &str) -> Option<Reading> {
        Reading::ALL.into_iter().find(|r| r.word() == s)
    }
}

/// One row of the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtomRow {
    /// The path of node names under `execute if` to the clause end it reads.
    pub path: Vec<String>,
    /// The reading.
    pub reading: Reading,
    /// The row's 1-based line in the table's text, so a refusal names it.
    pub line: usize,
}

impl AtomRow {
    /// The row as the table writes its path.
    pub fn spelling(&self) -> String {
        self.path.join(" ")
    }
}

/// The loaded atom table.
#[derive(Debug, Clone)]
pub struct AtomTable {
    rows: BTreeMap<Vec<String>, AtomRow>,
}

/// How the table covers the clause ends under `execute if`.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Census {
    /// Every clause end under `execute if`, as its path under it, in the
    /// tree's order.
    pub clause_ends: Vec<String>,
    /// Of those, read by a row, by reading.
    pub read: BTreeMap<Reading, Vec<String>>,
    /// Of those, opaque.
    pub opaque: Vec<String>,
    /// Rows whose path the tree does not hold under `execute if`, as
    /// `line: path`.
    pub rows_naming_nothing: Vec<String>,
    /// Rows whose path the tree holds but is no clause end, as `line: path`.
    pub rows_reading_nothing: Vec<String>,
}

impl Census {
    /// How many clause ends a row reads.
    pub fn read_count(&self) -> usize {
        self.read.values().map(Vec::len).sum()
    }

    /// Whether every row names a clause end and the clause ends are exactly
    /// the read and the opaque.
    pub fn is_whole(&self) -> bool {
        self.rows_naming_nothing.is_empty()
            && self.rows_reading_nothing.is_empty()
            && self.read_count() + self.opaque.len() == self.clause_ends.len()
    }
}

static PINNED: LazyLock<AtomTable> = LazyLock::new(|| {
    AtomTable::parse(include_str!("../../data/condition-atoms-1.21.11.tsv"))
        .expect("the vendored atom table parses")
});

impl AtomTable {
    /// The vendored 1.21.11 table, loaded once.
    pub fn pinned() -> &'static AtomTable {
        &PINNED
    }

    /// Read a table from its text. A malformed or repeated row is an error
    /// naming its line.
    pub fn parse(text: &str) -> Result<AtomTable, String> {
        let mut rows = BTreeMap::new();
        for (i, raw) in text.lines().enumerate() {
            let line = i + 1;
            if raw.is_empty() || raw.starts_with('#') {
                continue;
            }
            let cols: Vec<&str> = raw.split('\t').collect();
            if cols.len() != 2 {
                return Err(format!("line {line}: {} column(s), not 2", cols.len()));
            }
            let path: Vec<String> = cols[0].split(' ').map(str::to_string).collect();
            if path.iter().any(String::is_empty) {
                return Err(format!("line {line}: an empty node name in `{}`", cols[0]));
            }
            let reading = Reading::parse(cols[1]).ok_or_else(|| {
                format!(
                    "line {line}: no reading `{}`; a row states `story`, `place`, `holding` or \
                     `entry`, \
                     and a clause end no row names is opaque",
                    cols[1]
                )
            })?;
            let row = AtomRow {
                path: path.clone(),
                reading,
                line,
            };
            if rows.insert(path, row).is_some() {
                return Err(format!("line {line}: `{}` is a second row", cols[0]));
            }
        }
        Ok(AtomTable { rows })
    }

    /// Every row, in path order.
    pub fn rows(&self) -> impl Iterator<Item = &AtomRow> {
        self.rows.values()
    }

    /// The row that names a clause end, by its path under `execute if`.
    pub fn row_of<S: AsRef<str>>(&self, end: &[S]) -> Option<&AtomRow> {
        let key: Vec<String> = end.iter().map(|s| s.as_ref().to_string()).collect();
        self.rows.get(&key)
    }

    /// How the table covers `tree`: every clause end under `execute if` read
    /// by a row or opaque, every row that names no path, every row whose path
    /// is no clause end.
    pub fn census(&self, tree: &CommandTree) -> Census {
        let ends = clause_ends_under(tree, &IF);
        let mut c = Census {
            clause_ends: ends.iter().map(|e| e.join(" ")).collect(),
            ..Census::default()
        };
        for end in &ends {
            match self.row_of(end) {
                Some(row) => c.read.entry(row.reading).or_default().push(end.join(" ")),
                None => c.opaque.push(end.join(" ")),
            }
        }
        for row in self.rows.values() {
            let full: Vec<&str> = IF
                .iter()
                .copied()
                .chain(row.path.iter().map(String::as_str))
                .collect();
            if !tree.holds_path(&full) {
                c.rows_naming_nothing
                    .push(format!("line {}: {}", row.line, row.spelling()));
            } else if !ends.contains(&row.path) {
                c.rows_reading_nothing
                    .push(format!("line {}: {}", row.line, row.spelling()));
            }
        }
        c
    }
}

/// Every clause end of `tree` under `root`, as its path under it, in the
/// tree's order ([`CommandTree::clause_ends`]).
pub fn clause_ends_under(tree: &CommandTree, root: &[&str]) -> Vec<Vec<String>> {
    tree.clause_ends()
        .into_iter()
        .filter(|e| e.len() > root.len() && e[..root.len()] == *root)
        .map(|e| e[root.len()..].to_vec())
        .collect()
}

/// Who a condition is a fact about (spec-0145 §1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub enum Subject {
    /// One value for the party, tested with no executor and at no position the
    /// format promises.
    Party,
    /// One value per member, tested as that member at that member's place.
    Player,
}

/// A clause's polarity: its root literal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub enum Polarity {
    /// `if`.
    If,
    /// `unless`: the exact negation of `if` for every clause end it reads.
    Unless,
}

impl Polarity {
    /// The literal.
    pub fn word(self) -> &'static str {
        match self {
            Polarity::If => "if",
            Polarity::Unless => "unless",
        }
    }
}

/// What the campaign's names expand to, which the reading asks of its caller.
pub trait Names {
    /// The flag or datum (`flag/<id>`, `state/<id>`) whose `{{score:…}}` name
    /// expands to this holder and objective, if one does.
    fn story(&self, holder: &str, objective: &str) -> Option<String>;
    /// The place whose `{{within:…}}` name expands to exactly these selector
    /// arguments, if one does.
    fn place(&self, selector_args: &str) -> Option<String>;
    /// The point whose `{{pos:…}}` name expands to exactly these coordinate
    /// tokens (space-joined), if one does.
    fn pos(&self, tokens: &str) -> Option<String>;
}

/// An integer range as `matches` takes it: both bounds inclusive, either
/// absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub struct IntRange {
    /// The least value admitted.
    pub min: Option<i32>,
    /// The greatest value admitted.
    pub max: Option<i32>,
}

impl IntRange {
    /// Read a range as the game writes it: `N`, `N..`, `..N`, `N..M`. `None`
    /// for anything else, `..` and a range whose low bound is above its high
    /// one included (the game refuses both).
    pub fn parse(s: &str) -> Option<IntRange> {
        let bound = |b: &str| -> Option<Option<i32>> {
            if b.is_empty() {
                Some(None)
            } else {
                b.parse::<i32>().ok().map(Some)
            }
        };
        let r = match s.split_once("..") {
            Some((lo, hi)) => IntRange {
                min: bound(lo)?,
                max: bound(hi)?,
            },
            None => {
                let n = s.parse::<i32>().ok()?;
                IntRange {
                    min: Some(n),
                    max: Some(n),
                }
            }
        };
        match (r.min, r.max) {
            (None, None) => None,
            (Some(a), Some(b)) if a > b => None,
            _ => Some(r),
        }
    }

    /// Whether both bounds are stated and differ: an `unless` of it is either
    /// of two things.
    pub fn is_two_sided(&self) -> bool {
        matches!((self.min, self.max), (Some(a), Some(b)) if a != b)
    }
}

/// Whose body a `place` or `holding` atom reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub enum Who {
    /// `@a`: any member.
    Anyone,
    /// `@s` in a `player` condition: the member the condition is of.
    Member,
}

/// The slots a `holding` atom reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub enum Slots {
    /// `weapon.mainhand`: the held stack.
    Mainhand,
    /// `container.*`: every inventory slot.
    Inventory,
}

/// Why an atom is opaque.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub enum Opacity {
    /// No row of the table names its clause end.
    NoRow,
    /// Its row's form reads `if` only, and the clause is `unless`.
    Polarity,
    /// Its row names the clause end, and the clause is not in the form the
    /// reading states; the words say which part.
    Form(&'static str),
    /// The clause has more than one parse and they read differently.
    Parses,
}

/// The form an atom is read in.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub enum Form {
    /// `if|unless score <holder> <objective> matches <range>`, the holder and
    /// objective a `{{score:flag/…}}` or `{{score:state/…}}` name. An `unless`
    /// of a two-sided range is opaque.
    Story {
        /// The flag or datum, as [`Names::story`] answered.
        var: String,
        /// The range.
        range: IntRange,
    },
    /// `if entity @a[{{within:<place>}}]`, or `@s[…]` in a `player`
    /// condition, with no other argument.
    Place {
        /// The place, as [`Names::place`] answered.
        place: String,
        /// Whose body.
        who: Who,
    },
    /// `if items entity @a <slots> <item>`, or `@s` in a `player` condition,
    /// with no argument; the slots `weapon.mainhand` or `container.*`; the
    /// item predicate one bare item id.
    Holding {
        /// Whose hands.
        who: Who,
        /// Which slots.
        slots: Slots,
        /// The item id, namespaced.
        item: String,
    },
    /// `if|unless block {{pos:<anchor>}} <id>[<property>=<value>]`: one bare
    /// block id with exactly one property, no tag and no data, whose
    /// behaviour row has an input of a member set the property to the value
    /// the condition needs (spec-0148 §7.1). An `unless` of a property with
    /// more than two values is opaque.
    Entry(delvewright_dsl::EntryAtom),
    /// Nothing the engine reads.
    Opaque(Opacity),
}

/// One clause, read.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Atom {
    /// The clause's root literal.
    pub polarity: Polarity,
    /// The path of node names under `execute if` (or `unless`) to the clause
    /// end.
    pub end: Vec<String>,
    /// The reading of the row that names the clause end, `None` when no row
    /// does.
    pub row: Option<Reading>,
    /// The form, or why it is opaque.
    pub form: Form,
}

impl Atom {
    /// The reading the atom takes: its row's, when it is in that row's form;
    /// `None` when it is opaque.
    pub fn reading(&self) -> Option<Reading> {
        match self.form {
            Form::Opaque(_) => None,
            _ => self.row,
        }
    }
}

/// Why a string is not one test (spec-0145 §2, "one test").
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NotOne {
    /// `if function` or `unless function`: a call, not a read.
    Function,
    /// A modifier (`as`, `at`, `in`, `positioned`, `rotated`, `facing`,
    /// `align`, `anchored`, `on`, `summon`, `store`), by its literal.
    Modifier(String),
    /// A `run`.
    Run,
    /// More than one conditional clause, with their count.
    Several(usize),
}

/// Where a `party` condition reads an executor or a position (spec-0145 §2),
/// each with the token that does.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PartyRead {
    /// `@s`: the executor.
    Executor(String),
    /// `@p` or `@n` whose origin is the position: nearest to where it runs.
    Nearest(String),
    /// `sort=nearest` or `sort=furthest` with a `limit=`, origin the position.
    Sorted(String),
    /// `distance=`, measured from the position.
    Distance(String),
    /// `dx=`, `dy=` or `dz=`, a box whose corner is the position.
    Volume(String),
    /// A coordinate written with `~` or `^`.
    Relative(String),
}

impl PartyRead {
    /// The token that reads it.
    pub fn token(&self) -> &str {
        match self {
            PartyRead::Executor(t)
            | PartyRead::Nearest(t)
            | PartyRead::Sorted(t)
            | PartyRead::Distance(t)
            | PartyRead::Volume(t)
            | PartyRead::Relative(t) => t,
        }
    }

    /// What it reads, in words.
    pub fn what(&self) -> &'static str {
        match self {
            PartyRead::Executor(_) => "the executor (`@s`)",
            PartyRead::Nearest(_) => "the body nearest the position (`@p`, `@n`)",
            PartyRead::Sorted(_) => "the bodies nearest or furthest from the position",
            PartyRead::Distance(_) => "a distance from the position",
            PartyRead::Volume(_) => "a box whose corner is the position",
            PartyRead::Relative(_) => "a coordinate relative to the position (`~`, `^`)",
        }
    }
}

/// A clause, read: every parse of its line, whether it is one test and the
/// atom it is, and where a `party` condition would read what it lacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClauseReading {
    /// The line the clause was read on.
    pub line: String,
    /// Every parse of the line.
    pub parses: Vec<Parse>,
    /// The atom, or why the clause is not one test; across several parses,
    /// the most adverse.
    pub atom: Result<Atom, NotOne>,
    /// Every form whose answer depends on the executor or the position, over
    /// every parse.
    pub party_reads: Vec<PartyRead>,
}

/// The line a clause is judged on: `execute <clause>`.
pub fn line_of(clause: &str) -> String {
    format!("execute {clause}")
}

/// The tail a clause ending at a node that is no line's end (`if function`)
/// is read with: that clause is judged as the line it would ship in.
const RUN_TAIL: &str = " run return 0";

/// Read one clause of a condition: its line parsed by the one walk, each parse
/// read ([`read_parse`]) and the most adverse kept, and the forms a `party`
/// condition may not hold collected ([`party_reads`]). A clause the tree does
/// not parse is the walk's error. `if function` is no line's end, so a clause
/// that parses only with a `run` after it is read with one, and is
/// [`NotOne::Function`] when it is a function conditional.
pub fn read_clause(
    tree: &CommandTree,
    table: &AtomTable,
    clause: &str,
    subject: Subject,
    names: &dyn Names,
) -> Result<ClauseReading, CommandError> {
    let line = line_of(clause);
    let parses = match tree.parse_line(&line) {
        Ok(p) if !p.is_empty() => p,
        Ok(_) => {
            return Err(CommandError {
                line,
                reason: "an empty clause".to_string(),
            });
        }
        Err(e) => {
            let tailed = format!("{line}{RUN_TAIL}");
            match tree.parse_line(&tailed) {
                Ok(p)
                    if !p.is_empty()
                        && p.iter().all(|p| {
                            p.clauses.len() == 3
                                && is_function_conditional(&p.clauses[0])
                                && p.clauses[1].is(&["execute", "run"])
                        }) =>
                {
                    let party = collect_party_reads(p.iter().map(|p| &p.clauses[..1]));
                    return Ok(ClauseReading {
                        line,
                        parses: p,
                        atom: Err(NotOne::Function),
                        party_reads: party,
                    });
                }
                _ => return Err(e),
            }
        }
    };
    let mut atom: Option<Result<Atom, NotOne>> = None;
    for p in &parses {
        let next = read_parse(table, p, subject, names);
        atom = Some(match (atom, next) {
            (None, n) => n,
            (Some(Err(e)), _) => Err(e),
            (Some(Ok(_)), Err(e)) => Err(e),
            (Some(Ok(a)), Ok(b)) if a == b => Ok(a),
            (Some(Ok(a)), Ok(_)) => Ok(Atom {
                form: Form::Opaque(Opacity::Parses),
                ..a
            }),
        });
    }
    let party = collect_party_reads(parses.iter().map(|p| &p.clauses[..]));
    Ok(ClauseReading {
        line,
        parses,
        atom: atom.expect("at least one parse"),
        party_reads: party,
    })
}

/// The forms of every parse: the first parse's, then each form a later parse
/// holds that no earlier one does.
fn collect_party_reads<'a>(sets: impl Iterator<Item = &'a [Clause]>) -> Vec<PartyRead> {
    let mut out: Vec<PartyRead> = Vec::new();
    for (i, clauses) in sets.enumerate() {
        for r in party_reads(clauses) {
            if i == 0 || !out.contains(&r) {
                out.push(r);
            }
        }
    }
    out
}

fn is_function_conditional(c: &Clause) -> bool {
    c.starts_with(&["execute", "if", "function"])
        || c.starts_with(&["execute", "unless", "function"])
}

/// Read one parse of `execute <clause>`: one test, or why it is not; and the
/// atom it is, by the table.
pub fn read_parse(
    table: &AtomTable,
    parse: &Parse,
    subject: Subject,
    names: &dyn Names,
) -> Result<Atom, NotOne> {
    let clauses = &parse.clauses;
    if clauses.iter().any(is_function_conditional) {
        return Err(NotOne::Function);
    }
    if let Some(m) = clauses.iter().find_map(|c| {
        let path = c.path();
        (path.first() == Some(&"execute")
            && !matches!(path.get(1), Some(&"if" | &"unless" | &"run")))
        .then(|| path.get(1).copied().unwrap_or("execute").to_string())
    }) {
        return Err(NotOne::Modifier(m));
    }
    if clauses
        .iter()
        .any(|c| c.end == ClauseEnd::Run || c.starts_with(&["execute", "run"]))
    {
        return Err(NotOne::Run);
    }
    if clauses.len() != 1 {
        return Err(NotOne::Several(clauses.len()));
    }
    let clause = &clauses[0];
    let path = clause.path();
    let polarity = if clause.starts_with(&IF) {
        Polarity::If
    } else if clause.starts_with(&UNLESS) {
        Polarity::Unless
    } else {
        // A line that begins `execute` and is no conditional is a modifier or
        // a run, both refused above; nothing else parses as `execute …`.
        return Err(NotOne::Modifier(path.get(1).unwrap_or(&"").to_string()));
    };
    let end: Vec<String> = path[2..].iter().map(|s| s.to_string()).collect();
    let row = table.row_of(&end).map(|r| r.reading);
    let form = match row {
        None => Form::Opaque(Opacity::NoRow),
        Some(reading) => form_of(reading, clause, polarity, subject, names),
    };
    Ok(Atom {
        polarity,
        end,
        row,
        form,
    })
}

/// The form a clause whose end a row names is in, by the row's reading.
fn form_of(
    reading: Reading,
    clause: &Clause,
    polarity: Polarity,
    subject: Subject,
    names: &dyn Names,
) -> Form {
    let opaque = |why| Form::Opaque(Opacity::Form(why));
    match reading {
        Reading::Story => {
            let (Some(holder), Some(objective), Some(range)) = (
                clause.arg("target"),
                clause.arg("targetObjective"),
                clause.arg("range"),
            ) else {
                return opaque("the clause end has no holder, objective and range");
            };
            let Some(var) = names.story(holder, objective) else {
                return opaque(
                    "the holder and objective are no `{{score:flag/…}}` or `{{score:state/…}}` name",
                );
            };
            let Some(range) = IntRange::parse(range) else {
                return opaque("the range is not `N`, `N..`, `..N` or `N..M`");
            };
            if polarity == Polarity::Unless && range.is_two_sided() {
                return opaque("an `unless` of a two-sided range is either of two things");
            }
            Form::Story { var, range }
        }
        Reading::Place => {
            if polarity == Polarity::Unless {
                return Form::Opaque(Opacity::Polarity);
            }
            let Some(sel) = clause.arg("entities").and_then(Selector::read) else {
                return opaque("the clause end has no selector");
            };
            let Some(who) = who_of(sel.kind, subject) else {
                return opaque("the selector is not `@a`, or `@s` in a `player` condition");
            };
            match names.place(sel.args) {
                Some(place) => Form::Place { place, who },
                None => opaque(
                    "the selector's arguments are not one `{{within:…}}` name and nothing else",
                ),
            }
        }
        Reading::Holding => {
            if polarity == Polarity::Unless {
                return Form::Opaque(Opacity::Polarity);
            }
            let Some(sel) = clause.arg("entities").and_then(Selector::read) else {
                return opaque("the clause end has no selector");
            };
            let Some(who) = who_of(sel.kind, subject).filter(|_| sel.token == sel.kind) else {
                return opaque(
                    "the selector is not `@a`, or `@s` in a `player` condition, with no argument",
                );
            };
            let slots = match clause.arg("slots") {
                Some("weapon.mainhand") => Slots::Mainhand,
                Some("container.*") => Slots::Inventory,
                _ => return opaque("the slots are not `weapon.mainhand` or `container.*`"),
            };
            match clause.arg("item_predicate").and_then(bare_item) {
                Some(item) => Form::Holding { who, slots, item },
                None => opaque("the item predicate is not one bare item id"),
            }
        }
        Reading::Entry => entry_form(clause, polarity, names),
    }
}

/// **The form of a `block` clause** (spec-0148 §7.1, §7.2, §7.3): the point
/// one `{{pos:…}}` name, the block one bare id with exactly one property; and
/// the table's half of the reading — an input of a member sets the property
/// to the value the condition needs, every input of the block's `set_by` is
/// read, and the value is not one only a blow or a burst makes. The cell's
/// half (the block as assembled, nothing else writing it) is the build's
/// (`compiler::entry`).
fn entry_form(clause: &Clause, polarity: Polarity, names: &dyn Names) -> Form {
    use delvewright_dsl::blockshape::{InputSets, PlayerInput, TouchBy, block_set_by, block_sets};
    let opaque = |why: &'static str| Form::Opaque(Opacity::Form(why));
    let Some(pos) = clause.step("pos").map(|s| s.tokens.join(" ")) else {
        return opaque("the clause end has no position");
    };
    let Some(anchor) = names.pos(&pos) else {
        return opaque("the position is not one `{{pos:…}}` name and nothing else");
    };
    // The literal `block` and the predicate share a name: the predicate is
    // the last step of that name.
    let Some(pred) = clause
        .steps
        .iter()
        .rev()
        .find(|s| s.name == "block" && s.parser().is_some())
        .map(|s| s.token())
    else {
        return opaque("the clause end has no block");
    };
    let Some((block, property, asked)) = one_property(pred) else {
        return opaque(
            "the block is not one bare id with exactly one property, no tag and no data \
             (`minecraft:lever[powered=true]`)",
        );
    };
    let values = delvewright_dsl::blocks::BlockRegistry::v1_21_11().values(&block, &property);
    if !values.contains(&asked) {
        return opaque("the block has no such property, or the property no such value");
    }
    let value = match polarity {
        Polarity::If => asked,
        Polarity::Unless => match values {
            [a, b] => {
                if *a == asked {
                    b.clone()
                } else {
                    a.clone()
                }
            }
            _ => {
                return opaque(
                    "an `unless` of a property with more than two values is any of several",
                );
            }
        },
    };
    // §7.3: a block an input sets in a way the table does not read may be in
    // any state, so nothing over it is an entry.
    let set_by = block_set_by(&block);
    if set_by
        .inputs()
        .any(|i| i != PlayerInput::Strike && block_sets(&block, i) == InputSets::Unread)
    {
        return opaque(
            "the behaviour table does not read what an input sets on the block, so its state \
             may be anything",
        );
    }
    let mut attained_by = Vec::new();
    let mut sets_property = false;
    let mut by_no_act = false;
    for input in set_by.inputs() {
        let InputSets::Sets(settings) = block_sets(&block, input) else {
            continue;
        };
        for st in settings.iter().filter(|st| st.property == property) {
            sets_property = true;
            // §7.2: a blow never reaches a block in adventure mode, a burst
            // is never an act the path performs, and a touch an arrow alone
            // counts is no member's body.
            let performed = match input {
                PlayerInput::Use | PlayerInput::Shot => true,
                PlayerInput::Touch => st.by != Some(TouchBy::Arrow),
                PlayerInput::Strike | PlayerInput::Burst => false,
            };
            if st.values.contains(&value.as_str()) {
                if performed {
                    attained_by.push((input, st.hold));
                } else {
                    by_no_act = true;
                }
            }
        }
    }
    if !sets_property {
        return opaque("no input of a member sets that property of the block");
    }
    if attained_by.is_empty() && by_no_act {
        return opaque(
            "only a blow, an arrow lying in it or a wind charge's burst sets that value, and \
             none is an act a member performs in a delve",
        );
    }
    Form::Entry(delvewright_dsl::EntryAtom {
        anchor,
        block,
        property,
        value,
        attained_by,
    })
}

/// **Every entry clause over the block `state` at the point `anchor`**
/// (spec-0148 §13, `delvec names`): each property and value of the block's
/// id, written as `if block {{pos:<anchor>}} <id>[<property>=<value>]` and
/// read by the one reading ([`read_clause`]), kept where it is an entry atom
/// an act attains — in property and value order.
pub fn entry_clauses(anchor: &str, state: &str) -> Vec<(String, delvewright_dsl::EntryAtom)> {
    #[derive(serde::Serialize)]
    struct One<'a>(&'a str);
    impl Names for One<'_> {
        fn story(&self, _: &str, _: &str) -> Option<String> {
            None
        }
        fn place(&self, _: &str) -> Option<String> {
            None
        }
        fn pos(&self, tokens: &str) -> Option<String> {
            (tokens == "0 0 0").then(|| self.0.to_string())
        }
    }
    let id = state.split_once('[').map_or(state, |(id, _)| id);
    let Some(props) = delvewright_dsl::blocks::BlockRegistry::v1_21_11().properties(id) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (p, values) in props {
        for v in values {
            let Ok(r) = read_clause(
                CommandTree::pinned(),
                AtomTable::pinned(),
                &format!("if block 0 0 0 {id}[{p}={v}]"),
                Subject::Party,
                &One(anchor),
            ) else {
                continue;
            };
            if let Ok(Atom {
                form: Form::Entry(e),
                ..
            }) = r.atom
                && !e.attained_by.is_empty()
            {
                out.push((format!("if block {{{{pos:{anchor}}}}} {id}[{p}={v}]"), e));
            }
        }
    }
    out
}

/// A block predicate of one bare id and exactly one property
/// (`lever[powered=true]`), namespaced: `(id, property, value)`.
fn one_property(token: &str) -> Option<(String, String, String)> {
    let (id, rest) = token.split_once('[')?;
    let inner = rest.strip_suffix(']')?;
    if id.starts_with('#') || inner.contains(['[', ']', '{', '}', ',']) {
        return None;
    }
    let (k, v) = inner.split_once('=')?;
    let (k, v) = (k.trim(), v.trim());
    let ok = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    };
    let block = bare_item(id)?;
    (ok(k) && ok(v)).then(|| (block, k.to_string(), v.to_string()))
}

fn who_of(kind: &str, subject: Subject) -> Option<Who> {
    match (kind, subject) {
        ("@a", _) => Some(Who::Anyone),
        ("@s", Subject::Player) => Some(Who::Member),
        _ => None,
    }
}

/// A bare item id (`stick`, `minecraft:stick`), namespaced; `None` for a tag,
/// a wildcard, or an id with components or a test.
fn bare_item(token: &str) -> Option<String> {
    let ok = |s: &str| {
        !s.is_empty()
            && s.chars().all(|c| {
                c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '-' | '.' | '/')
            })
    };
    let (ns, path) = token.split_once(':').unwrap_or(("minecraft", token));
    (ok(ns) && !ns.contains('/') && ok(path)).then(|| format!("{ns}:{path}"))
}

/// The coordinate parsers: a token of one written with `~` or `^` is relative
/// to where the clause runs.
const COORDINATE_PARSERS: [&str; 5] = [
    "minecraft:block_pos",
    "minecraft:vec3",
    "minecraft:vec2",
    "minecraft:column_pos",
    "minecraft:rotation",
];

/// **Every form in `clauses` whose answer depends on the executor or the
/// position** (spec-0145 §2, U2), read off the parse: each selector of an
/// entity or score-holder argument ([`Parse::selectors`]) and each token of a
/// coordinate argument. A `party` condition may hold none of them.
///
/// A selector's origin is the position where it states none of `x=`, `y=`,
/// `z=`, and is that point where it states all three. So `@s` reads the
/// executor always; `@p` and `@n`, a `sort=nearest|furthest` with a
/// `limit=`, a `distance=`, and any of `dx=`, `dy=`, `dz=` read the position
/// unless the selector carries all of `x=`, `y=` and `z=`; and a coordinate
/// with `~` or `^` reads it always. A `{{within:…}}` name expands to all six
/// arguments and reads neither.
pub fn party_reads(clauses: &[Clause]) -> Vec<PartyRead> {
    let mut out = Vec::new();
    let parse = Parse {
        clauses: clauses.to_vec(),
    };
    for sel in parse.selectors() {
        let tok = sel.token.to_string();
        let keys: Vec<&str> = sel
            .terms()
            .filter_map(|t| t.split_once('=').map(|(k, _)| k.trim()))
            .collect();
        let has = |k: &str| keys.contains(&k);
        let anchored = has("x") && has("y") && has("z");
        if sel.kind == "@s" {
            out.push(PartyRead::Executor(tok.clone()));
        }
        if anchored {
            continue;
        }
        if matches!(sel.kind, "@p" | "@n") {
            out.push(PartyRead::Nearest(tok.clone()));
        }
        let sorted = sel.terms().any(|t| {
            t.split_once('=').is_some_and(|(k, v)| {
                k.trim() == "sort" && matches!(v.trim(), "nearest" | "furthest")
            })
        });
        if sorted && has("limit") {
            out.push(PartyRead::Sorted(tok.clone()));
        }
        if has("distance") {
            out.push(PartyRead::Distance(tok.clone()));
        }
        if has("dx") || has("dy") || has("dz") {
            out.push(PartyRead::Volume(tok.clone()));
        }
    }
    for (_, step) in parse.steps() {
        if step
            .parser()
            .is_some_and(|p| COORDINATE_PARSERS.contains(&p))
        {
            for t in &step.tokens {
                if t.starts_with('~') || t.starts_with('^') {
                    out.push(PartyRead::Relative(t.clone()));
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// A campaign's conditions, read
// ---------------------------------------------------------------------------

/// The names one clause holds, by what they stand as on its line: what
/// [`Names`] answers for that clause and nothing else, so a `score` or a
/// `within` resolves to the name its author wrote there.
struct ClauseNames {
    /// Each `{{score:…}}` name's id, with its expansion.
    scores: Vec<(String, String)>,
    /// Each `{{within:…}}` name's id, with its stand-in.
    withins: Vec<(String, String)>,
    /// Each `{{pos:…}}` name's id, with its stand-in.
    poss: Vec<(String, String)>,
}

impl Names for ClauseNames {
    fn story(&self, holder: &str, objective: &str) -> Option<String> {
        let want = format!("{holder} {objective}");
        let hits: Vec<&String> = self
            .scores
            .iter()
            .filter(|(id, e)| *e == want && !id.starts_with("condition/"))
            .map(|(id, _)| id)
            .collect();
        match hits.as_slice() {
            [one] => Some((*one).clone()),
            _ => None,
        }
    }
    fn place(&self, selector_args: &str) -> Option<String> {
        match self.withins.as_slice() {
            [(id, stand)] if stand == selector_args => Some(id.clone()),
            _ => None,
        }
    }
    fn pos(&self, tokens: &str) -> Option<String> {
        match self.poss.as_slice() {
            [(id, stand)] if stand == tokens => Some(id.clone()),
            _ => None,
        }
    }
}

/// One clause of a condition, its names replaced by what they stand as when
/// the clause is read for the proofs (`delvec validate`'s stand-ins), with the
/// names that answer [`Names`] for it — or `None` when a name cannot stand
/// (malformed, a kind or id with no stand-in, a `condition/` under `score`):
/// the validity check refuses that clause by name.
fn clause_line(c: &delvewright_dsl::Campaign, clause: &str) -> Option<(String, ClauseNames)> {
    use crate::compiler::authored::names::{self, NameKind};
    if names::scan(clause).iter().any(Result::is_err) {
        return None;
    }
    let mut ok = true;
    let mut cn = ClauseNames {
        scores: Vec::new(),
        withins: Vec::new(),
        poss: Vec::new(),
    };
    let (text, _) = names::replace(clause, |n| {
        if n.kind == NameKind::Score && n.id.starts_with("condition/") {
            ok = false;
            return n.text();
        }
        match names::stand_in_of(c, n.kind, &n.id) {
            Some(s) => {
                match n.kind {
                    NameKind::Score => cn.scores.push((n.id.clone(), s.clone())),
                    NameKind::Within => cn.withins.push((n.id.clone(), s.clone())),
                    NameKind::Pos => cn.poss.push((n.id.clone(), s.clone())),
                    _ => {}
                }
                s
            }
            None => {
                ok = false;
                n.text()
            }
        }
    });
    ok.then_some((text, cn))
}

/// **The atom one clause of a condition is to the proofs** (spec-0145 §4.1),
/// read by [`read_clause`] off the parse of its line. A clause that is not one
/// test, that a `party` condition may not hold, that the tree does not parse,
/// or whose names cannot stand, is [`ClauseAtom::Refused`]: its refusal is a
/// validity code, and nothing leans on it.
pub fn clause_atom(
    c: &delvewright_dsl::Campaign,
    subject: delvewright_dsl::StateScope,
    clause: &str,
) -> delvewright_dsl::ClauseAtom {
    use delvewright_dsl::ClauseAtom;
    if clause.contains("$(") {
        return ClauseAtom::Refused;
    }
    let Some((line, names)) = clause_line(c, clause) else {
        return ClauseAtom::Refused;
    };
    let subject = subject_of(subject);
    let Ok(r) = read_clause(
        CommandTree::pinned(),
        AtomTable::pinned(),
        &line,
        subject,
        &names,
    ) else {
        return ClauseAtom::Refused;
    };
    if subject == Subject::Party && !r.party_reads.is_empty() && !reads_members_datum(c, &r) {
        return ClauseAtom::Refused;
    }
    match r.atom {
        Err(_) => ClauseAtom::Refused,
        Ok(a) => match a.form {
            Form::Story { var, range } => ClauseAtom::Story {
                var,
                unless: a.polarity == Polarity::Unless,
                min: range.min,
                max: range.max,
            },
            Form::Place { place, .. } => ClauseAtom::Place { place },
            Form::Holding { item, slots, .. } => ClauseAtom::Holding {
                item,
                mainhand: slots == Slots::Mainhand,
            },
            Form::Entry(e) => ClauseAtom::Entry(e),
            Form::Opaque(o) => ClauseAtom::Opaque {
                why: opacity_words(&o),
            },
        },
    }
}

/// Whether a clause is a `story` atom on a `player` datum: its holder is the
/// executing member's `@s`, which a `party` condition has no member for —
/// the datum's scope is the fault, and `DW0503` names it (spec-0145 §4.2),
/// not `DW1155`.
fn reads_members_datum(c: &delvewright_dsl::Campaign, r: &ClauseReading) -> bool {
    matches!(&r.atom, Ok(Atom { form: Form::Story { var, .. }, .. })
        if var.starts_with("state/") && !crate::compiler::plan::state_is_party(c, var))
}

/// Why an atom is opaque, in words.
pub fn opacity_words(o: &Opacity) -> String {
    match o {
        Opacity::NoRow => "no row of the atom table reads its clause end".to_string(),
        Opacity::Polarity => "its reading takes `if` only".to_string(),
        Opacity::Form(w) => (*w).to_string(),
        Opacity::Parses => "its parses read differently".to_string(),
    }
}

/// The reading's subject for a declared one.
pub fn subject_of(s: delvewright_dsl::StateScope) -> Subject {
    match s {
        delvewright_dsl::StateScope::Party => Subject::Party,
        delvewright_dsl::StateScope::Player => Subject::Player,
    }
}

/// **A campaign's conditions, read** ([`clause_atom`] for every clause): the
/// table the proof views of a gate take.
pub fn table_of(c: &delvewright_dsl::Campaign) -> delvewright_dsl::Conditions {
    delvewright_dsl::Conditions::read(&c.quests.content.conditions, |d, _, text| {
        clause_atom(c, d.subject, text)
    })
    .stating(delvewright_dsl::Conditions::named_by_plays(c))
}

/// **Install the reading on the campaign** ([`table_of`]), which
/// [`delvewright_dsl::Conditions::of`] reads back. The loader calls it; a
/// caller that changes `conditions` calls it again.
pub fn install(c: &mut delvewright_dsl::Campaign) {
    let t = table_of(c);
    c.condition_reading = Some(t);
}

// ---------------------------------------------------------------------------
// The codes, the validity of a condition, and its ledger
// ---------------------------------------------------------------------------

delvewright_dsl::dw_code! {
    /// `DW1154` (spec-0145 §9): a clause that is not one test — two clauses, a
    /// modifier, a `run`, `if function` or `unless function`.
    pub const DW_CLAUSE_NOT_ONE_TEST: DwCode = DwCode::new("DW1154", ExitTier::Build, Kind::Validity);
}

delvewright_dsl::dw_code! {
    /// `DW1155` (spec-0145 §9): a `party` condition that reads an executor or a
    /// position (§2).
    pub const DW_PARTY_CONDITION_READS_PLACE: DwCode = DwCode::new("DW1155", ExitTier::Build, Kind::Validity);
}

delvewright_dsl::dw_code! {
    /// `DW1156` (spec-0145 §9): a declared condition nothing reads — no gate
    /// requires it, no `when` names it, no function reads it by name.
    pub const DW_CONDITION_INERT: DwCode = DwCode::new("DW1156", ExitTier::Build, Kind::Claim(Claim::Declared));
}

delvewright_dsl::dw_code! {
    /// `DW1157` (spec-0145 §9): an objective that rests on a condition the
    /// engine cannot lean on — the gate arm: an objective whose gate requires a
    /// condition that is not story-only.
    pub const DW_OBJECTIVE_ON_UNLEANED_CONDITION: DwCode = DwCode::new("DW1157", ExitTier::Build, Kind::Claim(Claim::Attainable));
}

delvewright_dsl::dw_code! {
    /// `DW1158` (spec-0145 §9): a flag read by a range other than `matches 1`,
    /// in a condition's `story` atom.
    pub const DW_FLAG_READ_AS_NUMBER: DwCode = DwCode::new("DW1158", ExitTier::Build, Kind::Validity);
}

/// The stage a condition lives in.
const STAGE: &str = "quests";

/// The number of gate sites the schema declares (`gate_consumers.rs`): the
/// six objective kinds, the one `Guard` — the `when` of an effect, a lethal
/// volume and a pulse, and a play's `given` (spec-0147 §1) — and the trigger,
/// the trap, the dialogue option, the cast placement, the shop offer and the
/// loop.
pub const GATE_SITES: usize = 13;

/// The gate site a gate's pointer and consumer name, as the schema declares
/// it (one of [`GATE_SITES`]).
fn site_of(c: &delvewright_dsl::Campaign, site: &delvewright_dsl::GateSite) -> String {
    use delvewright_dsl::GateConsumer as G;
    match site.consumer {
        G::Objective => {
            let kind = site
                .path
                .strip_prefix("/content/quests/")
                .and_then(|r| {
                    let mut it = r.split('/');
                    let qi: usize = it.next()?.parse().ok()?;
                    it.next()?;
                    let oi: usize = it.next()?.parse().ok()?;
                    c.quests.content.quests.get(qi)?.objectives.get(oi)
                })
                .map_or("objective", |o| o.kind());
            format!("objective {kind}")
        }
        // The one `Guard` schema, whichever field holds it.
        G::Effect | G::LethalVolume | G::Pulse | G::Play => "when".to_string(),
        k => k.label().to_string(),
    }
}

/// What the conditions of a campaign bound, zeroes included (spec-0145 §10).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct Binding {
    /// Conditions declared.
    pub conditions: usize,
    /// Of them, `party`.
    pub party: usize,
    /// Of them, `player`.
    pub player: usize,
    /// Atoms, by reading word (`story`, `place`, `holding`, `opaque`).
    pub atoms: BTreeMap<&'static str, usize>,
    /// Conditions, by standing word.
    pub standing: BTreeMap<&'static str, usize>,
    /// Gate terms naming a condition.
    pub gate_terms: usize,
    /// The schema's gate sites at which a term stands.
    pub sites: std::collections::BTreeSet<String>,
    /// Reads by name from the campaign's own functions.
    pub reads_by_name: usize,
    /// Gate terms a proof leans on.
    pub leaned: usize,
    /// Gate terms read at their worst.
    pub at_worst: usize,
    /// `when` objectives, each naming a condition.
    pub when_objectives: usize,
    /// `when` triggers, by standing word (`consequence`, `act`, `free`).
    pub when_triggers: BTreeMap<&'static str, usize>,
    /// Lines the condition tick writes.
    pub tick_lines: usize,
    /// Clause ends a row of the atom table reads, and every clause end.
    pub table: (usize, usize),
    /// **The PackTest templates the build did not write** (spec-0145 §5.1),
    /// each by name with the conditions that stopped it: a gate that requires a
    /// condition it does not lean on, which no template brings about, and a
    /// free `when` trigger. `None` at `delvec validate`, which writes no suite.
    pub skipped: Option<Vec<(String, Vec<String>)>>,
}

impl Binding {
    /// **The binding line** (spec-0145 §10), zeroes included.
    pub fn line(&self) -> String {
        let n = |m: &BTreeMap<&'static str, usize>, k: &str| m.get(k).copied().unwrap_or(0);
        format!(
            "condition binding: {} condition(s) — {} party, {} player; {} atom(s): {} story, {} \
             place, {} holding, {} entry, {} opaque; standing: {} story-only, {} derived, {} \
             opaque, {} \
             stated; {} gate \
             term(s) at {} of {GATE_SITES} gate sites, {} when objective(s), {} when trigger(s) \
             ({} consequence, {} act, {} free), {} read(s) by name from content; leaned on at {} \
             site(s), read at worst at {}; tick: {} line(s); atom table: {}/{} clause ends read{}",
            self.conditions,
            self.party,
            self.player,
            self.atoms.values().sum::<usize>(),
            n(&self.atoms, "story"),
            n(&self.atoms, "place"),
            n(&self.atoms, "holding"),
            n(&self.atoms, Reading::Entry.word()),
            n(&self.atoms, "opaque"),
            n(&self.standing, "story-only"),
            n(&self.standing, "derived"),
            n(&self.standing, "opaque"),
            n(&self.standing, "stated"),
            self.gate_terms,
            self.sites.len(),
            self.when_objectives,
            self.when_triggers.values().sum::<usize>(),
            n(&self.when_triggers, "consequence"),
            n(&self.when_triggers, "act"),
            n(&self.when_triggers, "free"),
            self.reads_by_name,
            self.leaned,
            self.at_worst,
            self.tick_lines,
            self.table.0,
            self.table.1,
            match &self.skipped {
                Some(s) => format!(
                    "; PackTest: {} template(s) skipped by name for a condition no template \
                     brings about",
                    s.len()
                ),
                None => String::new(),
            },
        )
    }
}

impl Binding {
    /// **This binding, with the build's judgement of each entry atom**
    /// (spec-0148 §7.1): an atom the build finds opaque counts as opaque.
    pub fn with_entries(mut self, judged: &[crate::compiler::entry::Judged]) -> Binding {
        let failed = judged.iter().filter(|j| j.why.is_some()).count();
        if failed > 0 {
            if let Some(n) = self.atoms.get_mut(Reading::Entry.word()) {
                *n -= failed;
            }
            *self.atoms.entry("opaque").or_default() += failed;
        }
        self
    }
}

/// **What a campaign's conditions bind** ([`Binding`]), with `reads_by_name`
/// the ids the campaign's own functions read by a `score` name.
pub fn binding(
    c: &delvewright_dsl::Campaign,
    reads_by_name: &std::collections::BTreeSet<String>,
) -> Binding {
    let t = delvewright_dsl::Conditions::of(c);
    let census = AtomTable::pinned().census(CommandTree::pinned());
    let mut b = Binding {
        conditions: c.quests.content.conditions.len(),
        tick_lines: 2 * c.quests.content.conditions.len(),
        table: (census.read_count(), census.clause_ends.len()),
        ..Binding::default()
    };
    for d in &c.quests.content.conditions {
        match d.subject {
            delvewright_dsl::StateScope::Party => b.party += 1,
            delvewright_dsl::StateScope::Player => b.player += 1,
        }
        if reads_by_name.contains(d.id.as_str()) {
            b.reads_by_name += 1;
        }
    }
    b.when_objectives = c
        .quests
        .content
        .quests
        .iter()
        .flat_map(|q| &q.objectives)
        .filter(|o| o.when_condition().is_some())
        .count();
    for tr in &c.quests.content.triggers {
        if let Some(st) = trigger_standing(c, tr) {
            *b.when_triggers.entry(st.word()).or_default() += 1;
        }
    }
    for r in t.iter() {
        for (_, a) in &r.clauses {
            *b.atoms.entry(a.word()).or_default() += 1;
        }
        let st = t.standing(&r.id).unwrap_or(r.standing());
        *b.standing.entry(st.word()).or_default() += 1;
    }
    delvewright_dsl::for_each_gate(c, &mut |site, gate| {
        let w = gate.written();
        if w.requires_conditions.is_empty() {
            return;
        }
        b.sites.insert(site_of(c, site));
        for id in w.requires_conditions {
            b.gate_terms += 1;
            if t.leaned_at_gate(id).is_some() {
                b.leaned += 1;
            } else {
                b.at_worst += 1;
            }
        }
    });
    b
}

/// **Judge a campaign's conditions at validate** (spec-0145 §2, §8): every
/// clause's names resolve (`DW1146`, a `condition/` under `score` among them),
/// its line parses at the pinned level (`DW1147`), its ids are the game's or
/// the campaign's (`DW1148`), it is one test (`DW1154`), a `party` condition
/// reads no executor and no position (`DW1155`), a flag is read only by
/// `matches 1` (`DW1158`); a declared condition is read (`DW1156`); an
/// objective's gate requires only conditions the engine leans on (`DW1157`).
pub fn check(
    c: &delvewright_dsl::Campaign,
    offers: &crate::compiler::authored::names::Offers,
    content: &crate::compiler::authored::content::Content,
) -> (Vec<delvewright_dsl::Diagnostic>, Binding) {
    use crate::compiler::authored::names::{self, NameKind};
    use crate::compiler::authored::{DW_AUTHORED_LINE_INVALID, DW_NAME_UNRESOLVED};
    use delvewright_dsl::Diagnostic;
    let mut d = Vec::new();
    let reads = crate::compiler::authored::content::score_reads(content);
    let table = delvewright_dsl::Conditions::of(c);
    for (i, cd) in c.quests.content.conditions.iter().enumerate() {
        let subject = subject_of(cd.subject);
        for (j, clause) in cd.test.iter().enumerate() {
            let at = format!("/content/conditions/{i}/test/{j}");
            let mut named = true;
            for n in names::scan(clause) {
                let why = match n {
                    Err(m) => Some(m.why),
                    Ok(n) if n.kind == NameKind::Score && n.id.starts_with("condition/") => {
                        Some(format!(
                            "`{}` reads a condition inside a condition's clause, and a condition \
                             over a condition would make the order of the engine's tick part of \
                             what the campaign means. Read the flags and data the other \
                             condition reads, in this condition's own clauses",
                            n.text()
                        ))
                    }
                    Ok(n) => offers
                        .resolves(n.kind, &n.id)
                        .err()
                        .map(|why| format!("`{}` does not resolve: {why}", n.text())),
                };
                if let Some(why) = why {
                    named = false;
                    d.push(Diagnostic::new(
                        DW_NAME_UNRESOLVED,
                        STAGE,
                        at.clone(),
                        format!("condition `{}`, clause `{clause}`: {why}", cd.id),
                    ));
                }
            }
            if !named {
                continue;
            }
            if clause.contains("$(") {
                d.push(Diagnostic::new(
                    DW_AUTHORED_LINE_INVALID,
                    STAGE,
                    at,
                    format!(
                        "condition `{}`, clause `{clause}`: `$(` is a macro argument, which has \
                         no meaning in a clause — a condition is tested by the engine's tick, \
                         which passes no arguments. Write the value itself",
                        cd.id
                    ),
                ));
                continue;
            }
            let Some((line, cn)) = clause_line(c, clause) else {
                continue;
            };
            let r = match read_clause(
                CommandTree::pinned(),
                AtomTable::pinned(),
                &line,
                subject,
                &cn,
            ) {
                Ok(r) => r,
                Err(e) => {
                    d.push(Diagnostic::new(
                        DW_AUTHORED_LINE_INVALID,
                        STAGE,
                        at,
                        format!(
                            "condition `{}`: the pinned 1.21.11 command tree, read at the level \
                             a delve's functions run at, refuses `{}`: {}. A clause is one \
                             conditional clause of `execute`, beginning `if` or `unless`, as the \
                             game writes it",
                            cd.id, line, e.reason
                        ),
                    ));
                    continue;
                }
            };
            if let Err(e) = &r.atom {
                let what = match e {
                    NotOne::Function => "is a function conditional, which runs a function: a \
                                         condition reads and does nothing else. Let the script \
                                         keep a score of its own and test that score here"
                        .to_string(),
                    NotOne::Modifier(m) => format!(
                        "holds the modifier `{m}`, which changes where or as whom the test runs; \
                         a clause is the test alone"
                    ),
                    NotOne::Run => "holds a `run`, which runs a command; a clause is the test \
                                    alone"
                        .to_string(),
                    NotOne::Several(n) => format!(
                        "holds {n} clauses; a clause is one test. Write each as its own entry \
                         of `test`, which is their conjunction"
                    ),
                };
                d.push(Diagnostic::new(
                    DW_CLAUSE_NOT_ONE_TEST,
                    STAGE,
                    at,
                    format!("condition `{}`, clause `{clause}` {what}", cd.id),
                ));
                continue;
            }
            if subject == Subject::Party && !reads_members_datum(c, &r) {
                for p in &r.party_reads {
                    d.push(Diagnostic::new(
                        DW_PARTY_CONDITION_READS_PLACE,
                        STAGE,
                        at.clone(),
                        format!(
                            "`party` condition `{}`, clause `{clause}`: `{}` reads {}, and a \
                             `party` condition is tested with no executor and at no position \
                             the engine promises. Name the place (`@a[{{{{within:<place>}}}}]`) \
                             or anchor the selector with `x=`, `y=` and `z=`, or declare the \
                             condition `player`, tested as each member where they stand",
                            cd.id,
                            p.token(),
                            p.what()
                        ),
                    ));
                }
            }
            for fd in crate::compiler::authored::content::judge_line(c, content, &line_of(&line)) {
                if fd.code.id() == crate::compiler::authored::DW_AUTHORED_ID_UNKNOWN.id() {
                    d.push(Diagnostic::new(
                        fd.code,
                        STAGE,
                        at.clone(),
                        format!("condition `{}`: {}", cd.id, fd.message),
                    ));
                }
            }
            if let Ok(Atom {
                form: Form::Story { var, range },
                ..
            }) = &r.atom
                && var.starts_with("flag/")
                && (range.min, range.max) != (Some(1), Some(1))
            {
                d.push(Diagnostic::new(
                    DW_FLAG_READ_AS_NUMBER,
                    STAGE,
                    at,
                    format!(
                        "condition `{}`, clause `{clause}`: `{var}` is a flag, which has two \
                         values, and the clause reads it by a range other than `matches 1`. A \
                         flag nothing has set has no score at all, so a test of the other value \
                         by number is false to it. Write `if score {{{{score:{var}}}}} matches 1` \
                         for set, and `unless … matches 1` for not set",
                        cd.id
                    ),
                ));
            }
        }
    }
    // Who reads each condition.
    let mut required: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    delvewright_dsl::for_each_gate(c, &mut |site, gate| {
        let w = gate.written();
        for (k, id) in w.requires_conditions.iter().enumerate() {
            required.insert(id.as_str().to_string());
            if site.consumer != delvewright_dsl::GateConsumer::Objective {
                continue;
            }
            let Some(r) = table.get(id) else {
                continue;
            };
            if r.lowered().is_some() {
                continue;
            }
            // spec-0147 §4.1: a play shows a condition comes true, never that
            // it stays true while something else is done.
            let stated = if table.is_stated(id) {
                ". A play states it, and a play shows only that it comes true, never that it \
                 stays true while the party does something else: wait on it with a `when` \
                 objective in front of this one, and gate on a flag that objective sets"
            } else {
                ""
            };
            d.push(Diagnostic::new(
                DW_OBJECTIVE_ON_UNLEANED_CONDITION,
                STAGE,
                format!("{}/requires_conditions/{k}", site.path),
                format!(
                    "this objective's gate requires {}, which the engine cannot lean on at a \
                     gate: only a condition whose every clause reads a flag or a datum \
                     (`if score {{{{score:flag/…}}}} matches 1`, `{{{{score:state/…}}}}`) has \
                     terms the completability proof can derive, and a task the story must be \
                     able to finish rests only on what the proof derives. Gate the objective on \
                     the flags and data themselves, or let a beat before it set a flag when the \
                     condition comes true and gate on that flag{stated}",
                    r.cause()
                ),
            ));
        }
    });
    // spec-0145 §5.2: a `when` objective waits on a condition the engine can
    // derive — the when arm of `DW1157`.
    for (qi, q) in c.quests.content.quests.iter().enumerate() {
        for (oi, o) in q.objectives.iter().enumerate() {
            let Some(id) = o.when_condition() else {
                continue;
            };
            required.insert(id.as_str().to_string());
            let Some(r) = table.get(id) else {
                continue;
            };
            // spec-0147 §4.1: a stated condition is leaned on here, on the
            // word of the play that states it — the loosening §15 names.
            if table.standing(id) != Some(delvewright_dsl::Standing::Opaque) {
                continue;
            }
            d.push(Diagnostic::new(
                DW_OBJECTIVE_ON_UNLEANED_CONDITION,
                STAGE,
                format!("/content/quests/{qi}/objectives/{oi}/condition"),
                format!(
                    "`when` objective `{}` waits on {}, which the engine cannot derive and no \
                     play states: a task the story must be able to finish completes only on a \
                     condition whose every clause reads a flag or a datum by its score, a member \
                     in a named place (`if entity @a[{{{{within:<place>}}}}]`) or an item a \
                     member holds (`if items entity @a container.* <item>`), or on one a play \
                     states. Rewrite the clause in one of those forms, or state the play that \
                     brings it about — the player's inputs, from a `given` the story attains, \
                     with `then: {{\"condition\": \"{}\"}}` — which the build takes on the \
                     author's word and counts as an untried premise",
                    o.id(),
                    r.cause(),
                    r.id
                ),
            ));
        }
    }
    // spec-0145 §5.3: a `when` trigger reads its condition.
    for tr in &c.quests.content.triggers {
        if let Some(id) = tr.on.when_condition() {
            required.insert(id.as_str().to_string());
        }
    }
    for (i, cd) in c.quests.content.conditions.iter().enumerate() {
        if required.contains(cd.id.as_str()) || reads.contains(cd.id.as_str()) {
            continue;
        }
        d.push(Diagnostic::new(
            DW_CONDITION_INERT,
            STAGE,
            format!("/content/conditions/{i}"),
            format!(
                "condition `{}` is declared and nothing reads it: no gate's \
                 `requires_conditions` names it, no `when` objective waits on it, no `when` \
                 trigger watches it and no function reads `{{{{score:{}}}}}`{}. A \
                 declared thing that does nothing has not worked. Gate something on it, or take \
                 it out",
                cd.id,
                cd.id,
                if c.quests
                    .content
                    .plays
                    .iter()
                    .any(|p| p.then.condition == cd.id)
                {
                    "; a play's `then` names it, and a play states what comes true, which is \
                     no reading of it"
                } else {
                    ""
                }
            ),
        ));
    }
    (d, binding(c, &reads))
}

/// **`validation/conditions.json`** (spec-0145 §10): the binding's counts and
/// a row per condition — its id, its subject, each clause with its atom's
/// reading and the table row that gave it, its standing, every gate site that
/// reads it with whether that site leans on it, and the SHA-256 of the
/// canonical form of the row.
pub fn ledger(
    c: &delvewright_dsl::Campaign,
    b: &Binding,
    judged: &[crate::compiler::entry::Judged],
) -> serde_json::Value {
    use serde_json::json;
    let t = delvewright_dsl::Conditions::of(c);
    let mut readers: BTreeMap<String, Vec<serde_json::Value>> = BTreeMap::new();
    delvewright_dsl::for_each_gate(c, &mut |site, gate| {
        for (k, id) in gate.written().requires_conditions.iter().enumerate() {
            readers
                .entry(id.as_str().to_string())
                .or_default()
                .push(json!({
                    "site": format!("{}/requires_conditions/{k}", site.path),
                    "consumer": site.consumer.label(),
                    "leans": t.leaned_at_gate(id).is_some(),
                }));
        }
    });
    for (qi, q) in c.quests.content.quests.iter().enumerate() {
        for (oi, o) in q.objectives.iter().enumerate() {
            if let Some(id) = o.when_condition() {
                readers
                    .entry(id.as_str().to_string())
                    .or_default()
                    .push(json!({
                        "site": format!("/content/quests/{qi}/objectives/{oi}/condition"),
                        "consumer": "when objective",
                        "leans": t.awaited_terms(id).is_some() || t.is_stated(id),
                    }));
            }
        }
    }
    for (ti, tr) in c.quests.content.triggers.iter().enumerate() {
        if let (Some(id), Some(st)) = (tr.on.when_condition(), trigger_standing(c, tr)) {
            readers
                .entry(id.as_str().to_string())
                .or_default()
                .push(json!({
                    "site": format!("/content/triggers/{ti}/on/condition"),
                    "consumer": format!("when trigger ({})", st.word()),
                    "leans": st != TriggerStanding::Free,
                }));
        }
    }
    let rows: Vec<serde_json::Value> = c
        .quests
        .content
        .conditions
        .iter()
        .map(|d| {
            let clauses: Vec<serde_json::Value> = d
                .test
                .iter()
                .enumerate()
                .map(|(k, clause)| {
                    let row = clause_line(c, clause).and_then(|(line, cn)| {
                        let r = read_clause(
                            CommandTree::pinned(),
                            AtomTable::pinned(),
                            &line,
                            subject_of(d.subject),
                            &cn,
                        )
                        .ok()?;
                        let a = r.atom.ok()?;
                        a.row?;
                        Some(a.end.join(" "))
                    });
                    let atom = clause_atom(c, d.subject, clause);
                    // spec-0148 §7.1: an entry atom the build finds opaque
                    // says so, with which of the two conditions failed.
                    let build = judged
                        .iter()
                        .find(|j| j.condition == d.id.as_str() && j.clause == k);
                    match (&atom, build.and_then(|j| j.why.as_deref())) {
                        (delvewright_dsl::ClauseAtom::Entry(_), Some(why)) => {
                            json!({ "clause": clause, "reading": "opaque", "row": row, "why": why })
                        }
                        (delvewright_dsl::ClauseAtom::Opaque { why }, _) => {
                            json!({ "clause": clause, "reading": atom.word(), "row": row, "why": why })
                        }
                        _ => json!({ "clause": clause, "reading": atom.word(), "row": row }),
                    }
                })
                .collect();
            let mut row = json!({
                "id": d.id.as_str(),
                "subject": d.subject.token(),
                "clauses": clauses,
                "standing": t.standing(&d.id).map_or("opaque", delvewright_dsl::Standing::word),
                "read_by": readers.get(d.id.as_str()).cloned().unwrap_or_default(),
            });
            let canonical = serde_json::to_vec(&row).expect("a row serializes");
            let sha: String = <sha2::Sha256 as sha2::Digest>::digest(&canonical)
                .iter()
                .map(|x| format!("{x:02x}"))
                .collect();
            row["sha256"] = json!(sha);
            row
        })
        .collect();
    let n = |m: &BTreeMap<&'static str, usize>, k: &str| m.get(k).copied().unwrap_or(0);
    json!({
        "conditions": b.conditions,
        "party": b.party,
        "player": b.player,
        "atoms": {
            "story": n(&b.atoms, "story"),
            "place": n(&b.atoms, "place"),
            "holding": n(&b.atoms, "holding"),
            (Reading::Entry.word()): n(&b.atoms, Reading::Entry.word()),
            "opaque": n(&b.atoms, "opaque"),
        },
        "standing": {
            "story-only": n(&b.standing, "story-only"),
            "derived": n(&b.standing, "derived"),
            "opaque": n(&b.standing, "opaque"),
            "stated": n(&b.standing, "stated"),
        },
        "gate_terms": b.gate_terms,
        "gate_sites": { "with_a_term": b.sites.iter().collect::<Vec<_>>(), "of": GATE_SITES },
        "when_objectives": b.when_objectives,
        "when_triggers": {
            "consequence": n(&b.when_triggers, "consequence"),
            "act": n(&b.when_triggers, "act"),
            "free": n(&b.when_triggers, "free"),
        },
        "reads_by_name": b.reads_by_name,
        "leaned": b.leaned,
        "at_worst": b.at_worst,
        "tick_lines": b.tick_lines,
        "atom_table": { "read": b.table.0, "clause_ends": b.table.1 },
        "templates_skipped": b.skipped.as_ref().map(|s| {
            s.iter()
                .map(|(template, unleaned)| json!({ "template": template, "conditions": unleaned }))
                .collect::<Vec<_>>()
        }),
        "rows": rows,
    })
}

/// **Every consumer that would set one of `flags` and is shut by a condition**
/// (spec-0145 §7), in words: what it is, where, the flag and the cause — what a
/// completability message lists when a claim on those flags fails. An effect is
/// read under its own gate, a dialogue option under its option's.
pub fn shut_producers(
    c: &delvewright_dsl::Campaign,
    flags: &std::collections::BTreeSet<String>,
) -> Vec<String> {
    let t = delvewright_dsl::Conditions::of(c);
    let mut out = Vec::new();
    let cause = |g: &delvewright_dsl::Lowered<'_>| -> Option<String> {
        let words: Vec<String> = g
            .shut_by()
            .iter()
            .filter_map(|id| t.get(id).map(delvewright_dsl::ConditionRead::cause))
            .collect();
        (!words.is_empty()).then(|| words.join(", "))
    };
    // A trigger's own gate shuts every effect of its bundle: its
    // `requires_conditions`, and a `when` trigger's condition (spec-0145
    // §5.3), which a free trigger's is.
    let trigger_cause = |id: &str| -> Option<String> {
        c.quests
            .content
            .triggers
            .iter()
            .find(|tr| tr.id.as_str() == id)
            .and_then(|tr| cause(&tr.gate().to_act(t)))
    };
    delvewright_dsl::for_each_campaign_effect(c, &mut |path, site, e| {
        let delvewright_dsl::Verb::SetFlag { flag, .. } = &e.verb else {
            return;
        };
        if !flags.contains(flag.as_str()) {
            return;
        }
        let root = match site {
            delvewright_dsl::EffectSite::Trigger { trigger } => trigger_cause(trigger),
            _ => None,
        };
        if let Some(why) = cause(&e.gate().to_act(t)) {
            out.push(format!(
                "the effect at {path} sets `{flag}` and is shut by {why}"
            ));
        } else if let Some(why) = root {
            out.push(format!(
                "the effect at {path} sets `{flag}` and its trigger is shut by {why}"
            ));
        }
    });
    for (di, tree) in c.dialogue.content.dialogues.iter().enumerate() {
        for (ni, node) in tree.nodes.iter().enumerate() {
            for (oi, opt) in node.options.iter().enumerate() {
                let sets = opt.effects.iter().any(|e| {
                    matches!(e, delvewright_dsl::DialogueEffect::SetFlag { flag } if flags.contains(flag.as_str()))
                });
                if !sets {
                    continue;
                }
                if let Some(why) = cause(&opt.gate().to_act(t)) {
                    out.push(format!(
                        "the dialogue option at dialogue /content/dialogues/{di}/nodes/{ni}/options/{oi} \
                         sets a flag it needs and is shut by {why}"
                    ));
                }
            }
        }
    }
    out
}

/// **Every gated consumer under `under` that a condition shuts** (spec-0145
/// §7), in words: what it is, where, and the cause — an objective, a cast
/// placement, a dialogue option, a trigger whose gate the proof reads shut
/// because it requires a condition the proof cannot lean on. What a
/// completability message lists when the thing it names is blocked there.
pub fn shut_sites(
    c: &delvewright_dsl::Campaign,
    under: &dyn Fn(&delvewright_dsl::GateSite) -> bool,
) -> Vec<String> {
    let t = delvewright_dsl::Conditions::of(c);
    let mut out = Vec::new();
    delvewright_dsl::for_each_gate(c, &mut |site, gate| {
        if !under(site) {
            return;
        }
        let words: Vec<String> = gate
            .to_act(t)
            .shut_by()
            .iter()
            .filter_map(|id| t.get(id).map(delvewright_dsl::ConditionRead::cause))
            .collect();
        if !words.is_empty() {
            out.push(format!(
                "the {} at {} is shut by {}",
                site.consumer.label(),
                site.path,
                words.join(", ")
            ));
        }
    });
    out
}

/// **The cause a completability message names for the objectives of the
/// quests `quests`** (spec-0145 §7): every consumer that would set a flag one
/// of their objectives needs and is shut by a condition ([`shut_producers`]),
/// and every gated consumer of those quests that a condition shuts
/// ([`shut_sites`]) — the sentence [`shut_sentence`] writes, or nothing.
pub fn shut_cause_of_quests(
    c: &delvewright_dsl::Campaign,
    quests: &std::collections::BTreeSet<String>,
) -> String {
    let t = delvewright_dsl::Conditions::of(c);
    let mut needs: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut prefixes: Vec<String> = Vec::new();
    for (qi, q) in c.quests.content.quests.iter().enumerate() {
        if !quests.contains(q.id.as_str()) {
            continue;
        }
        prefixes.push(format!("/content/quests/{qi}/"));
        for o in &q.objectives {
            needs.extend(
                o.gate()
                    .to_act(t)
                    .requires_flags()
                    .iter()
                    .map(|f| f.as_str().to_string()),
            );
        }
    }
    let mut all = shut_producers(c, &needs);
    all.extend(shut_sites(c, &|site| {
        prefixes.iter().any(|p| site.path.starts_with(p.as_str()))
    }));
    let mut waits = needs;
    for (qi, q) in c.quests.content.quests.iter().enumerate() {
        if prefixes.contains(&format!("/content/quests/{qi}/")) {
            waits.extend(q.objectives.iter().filter_map(|o| {
                o.when_condition()
                    .filter(|id| t.is_stated(id))
                    .map(|id| delvewright_dsl::stated_term(id).as_str().to_string())
            }));
        }
    }
    format!("{}{}", shut_sentence(&all), stated_sentence(c, &waits))
}

/// **The sentence a completability message ends with when what it misses
/// waits on a stated condition** (spec-0147 §11, the widened `DW0201`,
/// `DW0202` and `DW0203`), or nothing: for each stated term among `needs`,
/// the condition and the plays that state it with what each `given`
/// requires; for each `when` trigger over a stated condition that would set
/// a flag of `needs`, the trigger, its condition and the plays.
pub fn stated_sentence(
    c: &delvewright_dsl::Campaign,
    needs: &std::collections::BTreeSet<String>,
) -> String {
    let t = delvewright_dsl::Conditions::of(c);
    let mut out: Vec<String> = Vec::new();
    for n in needs {
        if let Some(cid) = delvewright_dsl::stated_condition(n) {
            out.push(format!(
                "a step waits on `{cid}`, which {}",
                crate::compiler::play::stated_words(c, cid)
            ));
        }
    }
    for tr in &c.quests.content.triggers {
        let Some(cid) = tr.on.when_condition().filter(|id| t.is_stated(id)) else {
            continue;
        };
        let mut sets: Vec<String> = Vec::new();
        delvewright_dsl::for_each_campaign_effect(c, &mut |_, site, e| {
            if let (
                delvewright_dsl::EffectSite::Trigger { trigger },
                delvewright_dsl::Verb::SetFlag { flag, .. },
            ) = (site, &e.verb)
                && trigger == tr.id.as_str()
                && needs.contains(flag.as_str())
                && !sets.iter().any(|f| f == flag.as_str())
            {
                sets.push(flag.as_str().to_string());
            }
        });
        for f in sets {
            out.push(format!(
                "the `when` trigger `{}` sets `{f}` once `{cid}` holds, which {}",
                tr.id,
                crate::compiler::play::stated_words(c, cid.as_str())
            ));
        }
    }
    if out.is_empty() {
        return String::new();
    }
    format!(
        ". Waiting on a condition only a play states, so it is attained only where a play's \
         `given` holds: {}",
        out.join("; ")
    )
}

/// The sentence a completability message ends with when consumers that would
/// produce what it misses are shut by a condition (spec-0145 §7), or nothing.
pub fn shut_sentence(producers: &[String]) -> String {
    if producers.is_empty() {
        return String::new();
    }
    format!(
        ". Shut by a condition the proof cannot lean on, so it credits nothing: {}. A \
         condition with a clause that is not a flag or a datum read by its score is read at \
         its worst — nothing under it is proven to happen — so what the story must be able \
         to finish rests on flags and data",
        producers.join("; ")
    )
}

/// The reading of the condition `id`, when it is declared.
fn read_of<'c>(
    c: &'c delvewright_dsl::Campaign,
    id: Option<&delvewright_dsl::ConditionId>,
) -> Option<&'c delvewright_dsl::ConditionRead> {
    id.and_then(|id| delvewright_dsl::Conditions::of(c).get(id))
}

/// **The places the condition `id` names** (spec-0145 §5.2, §5.3): the
/// boxes a member stands in for it to hold, in clause order; empty for no
/// condition and for an undeclared one.
pub fn places_of(
    c: &delvewright_dsl::Campaign,
    id: Option<&delvewright_dsl::ConditionId>,
) -> Vec<String> {
    read_of(c, id)
        .map(|r| r.places().into_iter().map(str::to_string).collect())
        .unwrap_or_default()
}

/// The items the condition `id` has a member hold, namespaced, in clause
/// order.
pub fn items_of(
    c: &delvewright_dsl::Campaign,
    id: Option<&delvewright_dsl::ConditionId>,
) -> Vec<String> {
    read_of(c, id)
        .map(|r| r.items().into_iter().map(str::to_string).collect())
        .unwrap_or_default()
}

/// The items the condition `id` reads in the main hand, namespaced, in
/// clause order.
pub fn hand_items_of(
    c: &delvewright_dsl::Campaign,
    id: Option<&delvewright_dsl::ConditionId>,
) -> Vec<String> {
    read_of(c, id)
        .map(|r| r.hand_items().into_iter().map(str::to_string).collect())
        .unwrap_or_default()
}

/// **The places a `when` objective's condition names** (spec-0145 §5.2): the
/// boxes a member stands in for it to hold, in clause order; empty for every
/// other objective, and for a `when` whose condition is undeclared.
pub fn when_places(c: &delvewright_dsl::Campaign, o: &delvewright_dsl::Objective) -> Vec<String> {
    places_of(c, o.when_condition())
}

/// The items a `when` objective's condition has a member hold (spec-0145
/// §5.2), namespaced, in clause order; empty for every other objective.
pub fn when_items(c: &delvewright_dsl::Campaign, o: &delvewright_dsl::Objective) -> Vec<String> {
    items_of(c, o.when_condition())
}

/// The items a `when` objective's condition reads in the main hand (spec-0145
/// §5.2), namespaced, in clause order: what the party holds in the hand.
pub fn when_hand_items(
    c: &delvewright_dsl::Campaign,
    o: &delvewright_dsl::Objective,
) -> Vec<String> {
    hand_items_of(c, o.when_condition())
}

/// The first named place of a `when` objective that is an anchor's region:
/// the anchor a reader that names an objective's place by an anchor takes.
pub fn when_anchor(
    c: &delvewright_dsl::Campaign,
    o: &delvewright_dsl::Objective,
) -> Option<String> {
    when_places(c, o)
        .into_iter()
        .find(|p| p.starts_with("anchor/"))
}

/// **What a `when` trigger is to the proofs** (spec-0145 §5.3), decided by its
/// condition's standing and by nothing the author states.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TriggerStanding {
    /// Its condition is story-only over data the walk dates: it fires by
    /// itself as soon as its terms hold, in every world — forced.
    Consequence,
    /// Its condition is derived and needs the party to do something — stand
    /// in a place, hold a thing, or bring bodies into a counted box: an
    /// ambient act the path performs with a `when` step. Or its condition is
    /// stated (spec-0147 §4.1): the party performs it by performing a play
    /// and waiting.
    Act,
    /// Its condition is opaque and no play states it: not leaned on, read at
    /// its worst.
    Free,
}

impl TriggerStanding {
    /// The standing's word, as the binding line prints it.
    pub fn word(self) -> &'static str {
        match self {
            TriggerStanding::Consequence => "consequence",
            TriggerStanding::Act => "act",
            TriggerStanding::Free => "free",
        }
    }
}

/// **The counted data a `when` trigger's condition reads** (spec-0134 §1,
/// spec-0145 §5.3): each datum of its `story` terms that carries `counts`,
/// in term order, with its census. A census is written by the bodies in its
/// box, never by the path, so a condition over one comes true only where a
/// step puts the bodies there.
pub fn trigger_censuses<'c>(
    c: &'c delvewright_dsl::Campaign,
    t: &delvewright_dsl::EnvTrigger,
) -> Vec<(&'c str, &'c delvewright_dsl::StateCounts)> {
    let Some(terms) =
        t.on.when_condition()
            .and_then(|id| delvewright_dsl::Conditions::of(c).awaited_terms(id))
    else {
        return Vec::new();
    };
    let mut out: Vec<(&str, &delvewright_dsl::StateCounts)> = Vec::new();
    for cmp in &terms.requires_state {
        if let Some(d) = c.quests.content.state_decl(cmp.state.as_str())
            && let Some(k) = d.counts.as_ref()
            && !out.iter().any(|(s, _)| *s == d.id.as_str())
        {
            out.push((d.id.as_str(), k));
        }
    }
    out
}

/// **The standing of trigger `t`**, when it is a `when` (spec-0145 §5.3):
/// a consequence where its condition is story-only and reads no census; an
/// act where it is derived otherwise — a place, a held thing or a census the
/// party must bring about, or stated by a play (spec-0147 §4.1); free where
/// it is opaque and no play states it, or undeclared.
pub fn trigger_standing(
    c: &delvewright_dsl::Campaign,
    t: &delvewright_dsl::EnvTrigger,
) -> Option<TriggerStanding> {
    let id = t.on.when_condition()?;
    let Some(st) = delvewright_dsl::Conditions::of(c).standing(id) else {
        return Some(TriggerStanding::Free);
    };
    Some(match st {
        delvewright_dsl::Standing::Opaque => TriggerStanding::Free,
        delvewright_dsl::Standing::StoryOnly if trigger_censuses(c, t).is_empty() => {
            TriggerStanding::Consequence
        }
        _ => TriggerStanding::Act,
    })
}

/// The ids of every `when` trigger that is a consequence (spec-0145 §5.3):
/// the triggers every walk credits wherever their gate holds, performed by
/// nobody.
pub fn consequences(c: &delvewright_dsl::Campaign) -> std::collections::BTreeSet<String> {
    c.quests
        .content
        .triggers
        .iter()
        .filter(|t| trigger_standing(c, t) == Some(TriggerStanding::Consequence))
        .map(|t| t.id.as_str().to_string())
        .collect()
}

/// **Whether a `when` trigger fires by itself as the world loads**, with nobody
/// playing: its own gate asks for nothing the story sets, and every test of its
/// condition is `if entity {{body:<npc>}}` over an NPC the world's setup stands
/// up, which stands before the first tick reads the condition. No other test
/// is answered here: what a party, a block or a score holds at load is the
/// game's to say, and such a trigger is one the load world does not credit.
pub fn fires_at_load(c: &delvewright_dsl::Campaign, t: &delvewright_dsl::EnvTrigger) -> bool {
    use crate::compiler::authored::names::{self, NameKind};
    let Some(condition) =
        t.on.when_condition()
            .and_then(|id| c.quests.content.conditions.iter().find(|x| x.id == *id))
    else {
        return false;
    };
    let stands = |test: &str| {
        let [Ok(n)] = &names::scan(test)[..] else {
            return false;
        };
        n.kind == NameKind::Body
            && test.trim() == format!("if entity {}", n.text())
            && c.npcs
                .content
                .npcs
                .iter()
                .any(|x| x.id.as_str() == n.id && !x.deferred)
    };
    condition.subject == delvewright_dsl::StateScope::Party
        && asks_nothing(&t.gate().written())
        && !condition.test.is_empty()
        && condition.test.iter().all(|x| stands(x))
}

/// Whether a gate is open where the story has set nothing: it requires no
/// flag, no datum and no condition.
fn asks_nothing(gate: &delvewright_dsl::gate::Written<'_>) -> bool {
    gate.requires_flags.is_empty()
        && gate.requires_state.is_empty()
        && gate.requires_conditions.is_empty()
}

/// **The effect lines that fire by themselves as the world loads**: every line
/// of a trigger that does ([`fires_at_load`]), whose own gate and every
/// enclosing line's asks for nothing, in the tick the trigger fires. By JSON
/// pointer.
pub fn lines_at_load(c: &delvewright_dsl::Campaign) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    let mut held: Vec<String> = Vec::new();
    crate::compiler::plan::for_each_gate_effect(c, &mut |site, e| {
        let crate::compiler::plan::EffectRoot::Trigger(t) = &site.root else {
            return;
        };
        if !fires_at_load(c, t) || held.iter().any(|h| site.path.starts_with(h)) {
            return;
        }
        if site.turn.waits() || !asks_nothing(&e.gate().written()) {
            held.push(format!("{}/", site.path));
            return;
        }
        out.insert(site.path.clone());
    });
    out
}

/// Where the build writes [`ledger`].
pub const LEDGER: &str = "validation/conditions.json";

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> &'static CommandTree {
        CommandTree::pinned()
    }

    /// The names a test campaign has: one flag and one datum by score, and
    /// one place by its box.
    struct Fake;

    const WITHIN: &str = "x=10,dx=4,y=64,dy=2,z=-3,dz=5";

    impl Names for Fake {
        fn story(&self, holder: &str, objective: &str) -> Option<String> {
            match (holder, objective) {
                ("#dw_party", "dw.f_gate") => Some("flag/gate".to_string()),
                ("#dw_party", "dw.s_laps") => Some("state/laps".to_string()),
                ("@s", "dw.s_mine") => Some("state/mine".to_string()),
                _ => None,
            }
        }
        fn place(&self, args: &str) -> Option<String> {
            (args == WITHIN).then(|| "area/pen".to_string())
        }
        fn pos(&self, tokens: &str) -> Option<String> {
            (tokens == "0 0 0").then(|| "lever-a".to_string())
        }
    }

    fn read(clause: &str, subject: Subject) -> ClauseReading {
        read_clause(tree(), AtomTable::pinned(), clause, subject, &Fake)
            .unwrap_or_else(|e| panic!("`{clause}` does not parse: {}", e.reason))
    }

    fn atom(clause: &str, subject: Subject) -> Atom {
        read(clause, subject)
            .atom
            .unwrap_or_else(|e| panic!("`{clause}` is not one test: {e:?}"))
    }

    /// **The story atom is the gate's term** (acceptance 7, spec-0145 §4.2): a
    /// generated set of clauses, each form over one flag and one datum, is
    /// read off its parse and lowered, and compared with the gate terms
    /// written by hand for the same meaning; `unless` of a two-sided range and
    /// a flag read by another range do not lower.
    #[test]
    fn every_story_form_lowers_to_the_gate_terms_written_by_hand() {
        use delvewright_dsl::{CompareOp::*, FlagId, StateCompare, StateId, Terms, lower_story};
        let cmp = |op, value| StateCompare {
            state: StateId("state/laps".into()),
            op,
            value,
        };
        let flag = |f: &str| vec![FlagId(f.into())];
        let mut cases: Vec<(String, Option<Terms>)> = vec![
            (
                "if score #dw_party dw.f_gate matches 1".into(),
                Some(Terms {
                    requires_flags: flag("flag/gate"),
                    ..Terms::default()
                }),
            ),
            (
                "unless score #dw_party dw.f_gate matches 1".into(),
                Some(Terms {
                    forbids_flags: flag("flag/gate"),
                    ..Terms::default()
                }),
            ),
            ("if score #dw_party dw.f_gate matches 0".into(), None),
            ("if score #dw_party dw.f_gate matches 1..".into(), None),
        ];
        for n in [-3, 0, 1, 5] {
            let one = |t: Vec<StateCompare>| {
                Some(Terms {
                    requires_state: t,
                    ..Terms::default()
                })
            };
            let s = "#dw_party dw.s_laps";
            cases.push((
                format!("if score {s} matches {n}"),
                one(vec![cmp(Equals, n)]),
            ));
            cases.push((
                format!("if score {s} matches {n}.."),
                one(vec![cmp(AtLeast, n)]),
            ));
            cases.push((
                format!("if score {s} matches ..{n}"),
                one(vec![cmp(AtMost, n)]),
            ));
            cases.push((
                format!("if score {s} matches {n}..{}", n + 2),
                one(vec![cmp(AtLeast, n), cmp(AtMost, n + 2)]),
            ));
            cases.push((
                format!("unless score {s} matches {n}"),
                one(vec![cmp(NotEquals, n)]),
            ));
            cases.push((
                format!("unless score {s} matches {n}.."),
                one(vec![cmp(AtMost, n - 1)]),
            ));
            cases.push((
                format!("unless score {s} matches ..{n}"),
                one(vec![cmp(AtLeast, n + 1)]),
            ));
            cases.push((format!("unless score {s} matches {n}..{}", n + 2), None));
        }
        let mut agreed = 0;
        for (clause, want) in &cases {
            let a = atom(clause, Subject::Party);
            let got = match &a.form {
                Form::Story { var, range } => {
                    lower_story(var, a.polarity == Polarity::Unless, range.min, range.max).ok()
                }
                Form::Opaque(_) => None,
                f => panic!("`{clause}` read as {f:?}"),
            };
            assert_eq!(&got, want, "`{clause}`");
            // The lowered terms hold exactly where the hand-written gate does.
            if let Some(t) = &got {
                for v in -6..10 {
                    let holds = |terms: &[StateCompare]| terms.iter().all(|c| c.holds(v));
                    assert_eq!(
                        holds(&t.requires_state),
                        holds(&want.as_ref().unwrap().requires_state)
                    );
                }
            }
            agreed += 1;
        }
        println!(
            "story atoms lowered: {agreed} of {} generated clause(s) agree with the gate terms \
             written by hand",
            cases.len()
        );
    }

    /// A condition requiring `at-least 5` under a gate requiring `at-most 3` of
    /// the same datum can never open (acceptance 7): the lowered gate is the
    /// arithmetic `DW0847` reads.
    #[test]
    fn a_lowered_gate_that_contradicts_its_own_terms_never_opens() {
        use delvewright_dsl::{
            ClauseAtom, CompareOp, ConditionDecl, ConditionId, Conditions, Gate, StateCompare,
            StateId, StateScope,
        };
        let decl = ConditionDecl {
            id: ConditionId("condition/five".into()),
            subject: StateScope::Party,
            test: vec!["if score {{score:state/n}} matches 5..".into()],
            note: None,
        };
        let t = Conditions::read(std::slice::from_ref(&decl), |_, _, _| ClauseAtom::Story {
            var: "state/n".into(),
            unless: false,
            min: Some(5),
            max: None,
        });
        let at_most = [StateCompare {
            state: StateId("state/n".into()),
            op: CompareOp::AtMost,
            value: 3,
        }];
        let ids = [decl.id.clone()];
        let g = Gate::of(&[], &[], &at_most, &ids);
        assert!(
            g.written().contradiction().is_none(),
            "the written gate alone opens"
        );
        assert!(
            g.to_abstain(&t).contradiction().is_some(),
            "the lowered gate never does"
        );
        assert!(g.to_act(&t).contradiction().is_some());
        // An opaque condition is shut to act and absent to abstain.
        let o = Conditions::read(std::slice::from_ref(&decl), |_, _, _| ClauseAtom::Opaque {
            why: "test".into(),
        });
        assert_eq!(g.to_act(&o).shut_by(), &ids[..]);
        assert!(g.to_abstain(&o).shut_by().is_empty());
        assert_eq!(g.to_abstain(&o).requires_state(), &at_most[..]);
        assert!(
            !g.to_act(&o).requires_flags().is_empty(),
            "shut reads as a flag nothing sets"
        );
    }

    /// **The table is held to the tree** (acceptance criterion 3): every clause
    /// end under `execute if` is read by a row or opaque, the first count the
    /// sum of the other two; every row names a clause end. The same clause
    /// ends stand under `execute unless`, which every row also serves.
    #[test]
    fn the_atom_table_is_held_to_the_pinned_tree() {
        let table = AtomTable::pinned();
        let c = table.census(tree());
        println!(
            "condition atom table: {} row(s); {} clause end(s) under `execute if`: {}; read by a \
             row: {} ({}); opaque: {} ({})",
            table.rows().count(),
            c.clause_ends.len(),
            c.clause_ends.join(" | "),
            c.read_count(),
            c.read
                .iter()
                .map(|(r, ends)| format!("{} {}", r.word(), ends.join(", ")))
                .collect::<Vec<_>>()
                .join("; "),
            c.opaque.len(),
            c.opaque.join(" | "),
        );
        assert!(
            !c.clause_ends.is_empty(),
            "the tree holds clause ends under `execute if`"
        );
        assert_eq!(c.clause_ends.len(), c.read_count() + c.opaque.len());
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
        assert_eq!(
            c.read_count(),
            table.rows().count(),
            "each row reads one clause end"
        );
        assert!(c.is_whole());
        assert_eq!(
            clause_ends_under(tree(), &IF),
            clause_ends_under(tree(), &UNLESS),
            "`execute unless` holds the clause ends `execute if` holds"
        );
    }

    /// The clause ends under `execute if`, counted by a second method: the raw
    /// vendored JSON walked with no use of [`CommandTree`].
    #[test]
    fn the_clause_ends_under_execute_if_are_the_trees() {
        fn walk(v: &serde_json::Value, n: &mut usize) {
            if let Some(kids) = v.get("children").and_then(|c| c.as_object()) {
                for child in kids.values() {
                    let exec = child.get("executable").and_then(|e| e.as_bool()) == Some(true);
                    let redirect = child.get("redirect").is_some();
                    let leaf = child
                        .get("children")
                        .and_then(|c| c.as_object())
                        .is_none_or(|c| c.is_empty());
                    if exec || redirect || leaf {
                        *n += 1;
                    }
                    walk(child, n);
                }
            }
        }
        let raw: serde_json::Value =
            serde_json::from_str(include_str!("../../data/commands-1.21.11.json")).unwrap();
        let mut n = 0;
        walk(&raw["children"]["execute"]["children"]["if"], &mut n);
        let c = AtomTable::pinned().census(tree());
        println!(
            "clause ends under `execute if`, from the raw tree: {n}; from the census: {}",
            c.clause_ends.len()
        );
        assert_eq!(n, c.clause_ends.len());
    }

    /// A row naming no path is red.
    #[test]
    fn a_row_naming_no_path_is_red() {
        let planted = format!(
            "{}score target targetObjective resembles range\tstory\n",
            include_str!("../../data/condition-atoms-1.21.11.tsv")
        );
        let c = AtomTable::parse(&planted).unwrap().census(tree());
        println!("planted row naming no path: {:?}", c.rows_naming_nothing);
        assert_eq!(c.rows_naming_nothing.len(), 1);
        assert!(!c.is_whole());
    }

    /// A row reading no clause end — a path the tree holds that is no clause
    /// end — is red.
    #[test]
    fn a_row_reading_no_clause_end_is_red() {
        let planted = format!(
            "{}score target targetObjective\tstory\n",
            include_str!("../../data/condition-atoms-1.21.11.tsv")
        );
        let c = AtomTable::parse(&planted).unwrap().census(tree());
        println!(
            "planted row reading no clause end: {:?}",
            c.rows_reading_nothing
        );
        assert_eq!(c.rows_reading_nothing.len(), 1);
        assert!(c.rows_naming_nothing.is_empty());
        assert!(!c.is_whole());
    }

    /// A malformed or repeated row, or a reading the table does not have
    /// (`opaque` among them: it is what no row names), is refused naming its
    /// line.
    #[test]
    fn a_malformed_row_is_refused() {
        for bad in [
            "entity entities\topaque\n",
            "entity entities\n",
            "entity entities\tplace\nentity entities\tplace\n",
            "entity  entities\tplace\n",
        ] {
            let e = AtomTable::parse(bad).unwrap_err();
            assert!(e.starts_with("line "), "{e}");
        }
    }

    /// A sample token for an argument of the pinned tree, by its parser.
    fn sample(parser: &str, name: &str) -> &'static str {
        match (parser, name) {
            ("minecraft:entity", "source") => "@e[type=minecraft:pig,limit=1]",
            ("minecraft:entity", _) => "@a",
            ("minecraft:block_pos", _) => "1 2 3",
            ("minecraft:block_predicate", _) => "minecraft:stone",
            ("minecraft:resource_or_tag", _) => "minecraft:plains",
            ("minecraft:nbt_path", _) => "a",
            ("minecraft:resource_location", _) => "dwtest:x",
            ("minecraft:dimension", _) => "minecraft:overworld",
            ("minecraft:function", _) => "dwtest:f",
            ("minecraft:item_slots", _) => "armor.head",
            ("minecraft:item_predicate", _) => "minecraft:stick",
            ("minecraft:loot_predicate", _) => "dwtest:p",
            ("minecraft:score_holder", _) => "#other",
            ("minecraft:objective", _) => "o",
            ("minecraft:int_range", _) | ("minecraft:float_range", _) => "1..",
            _ => panic!("no sample for {parser} `{name}`: the pinned tree moved under this test"),
        }
    }

    /// The form a row's reading reads, as the argument tokens that put a
    /// clause in it.
    fn read_form(reading: Reading, name: &str) -> Option<&'static str> {
        match (reading, name) {
            (Reading::Story, "target") => Some("#dw_party"),
            (Reading::Story, "targetObjective") => Some("dw.s_laps"),
            (Reading::Story, "range") => Some("3.."),
            (Reading::Place, "entities") => Some("@a[x=10,dx=4,y=64,dy=2,z=-3,dz=5]"),
            (Reading::Holding, "entities") => Some("@a"),
            (Reading::Holding, "slots") => Some("weapon.mainhand"),
            (Reading::Holding, "item_predicate") => Some("minecraft:stick"),
            (Reading::Entry, "pos") => Some("0 0 0"),
            (Reading::Entry, "block") => Some("minecraft:lever[powered=true]"),
            _ => None,
        }
    }

    /// The clause ending at `end` under `polarity`, each argument its sample,
    /// or its read form for `reading`.
    fn clause_at(end: &[String], polarity: Polarity, reading: Option<Reading>) -> String {
        let mut words = vec![polarity.word().to_string()];
        let mut path: Vec<&str> = vec!["execute", polarity.word()];
        for seg in end {
            path.push(seg);
            match tree().parser_at(&path) {
                None => words.push(seg.clone()),
                Some(parser) => words.push(
                    reading
                        .and_then(|r| read_form(r, seg))
                        .unwrap_or_else(|| sample(parser, seg))
                        .to_string(),
                ),
            }
        }
        words.join(" ")
    }

    /// **A generated corpus of clauses, every clause end in both polarities,
    /// read as the table says** (spec-0145 §14 round 2): each clause end with
    /// sample arguments, and each end a row names in that row's read form
    /// too. A clause is read at its own end and polarity; it takes its row's
    /// reading exactly where the clause is in the read form and the polarity
    /// is one the reading reads (`story` and `entry` both, `place` and
    /// `holding` `if` alone), and is opaque everywhere else; `if function` and `unless
    /// function` are not one test.
    #[test]
    fn a_generated_corpus_is_read_as_the_table_says() {
        let table = AtomTable::pinned();
        let ends = clause_ends_under(tree(), &IF);
        let (mut read_n, mut opaque_n, mut refused_n) = (0, 0, 0);
        for end in &ends {
            let row = table.row_of(end).map(|r| r.reading);
            for polarity in [Polarity::If, Polarity::Unless] {
                let mut cases = vec![(clause_at(end, polarity, None), None)];
                if let Some(r) = row {
                    cases.push((clause_at(end, polarity, Some(r)), Some(r)));
                }
                for (clause, form) in cases {
                    let got = read(&clause, Subject::Party);
                    if end[0] == "function" {
                        assert_eq!(got.atom, Err(NotOne::Function), "`{clause}`");
                        refused_n += 1;
                        continue;
                    }
                    let a = got
                        .atom
                        .unwrap_or_else(|e| panic!("`{clause}` is not one test: {e:?}"));
                    assert_eq!(&a.end, end, "`{clause}` is read at its own end");
                    assert_eq!(a.polarity, polarity, "`{clause}`");
                    assert_eq!(a.row, row, "`{clause}` takes its end's row");
                    let reads_polarity = |r: Reading| {
                        matches!(r, Reading::Story | Reading::Entry) || polarity == Polarity::If
                    };
                    let want = form.filter(|r| reads_polarity(*r));
                    assert_eq!(a.reading(), want, "`{clause}`: {:?}", a.form);
                    if want.is_some() {
                        read_n += 1;
                    } else {
                        opaque_n += 1;
                    }
                }
            }
        }
        println!(
            "condition corpus: {} clause end(s) × 2 polarities, {} clause(s): {read_n} read, \
             {opaque_n} opaque, {refused_n} not one test (`if|unless function`)",
            ends.len(),
            read_n + opaque_n + refused_n
        );
        assert_eq!(refused_n, 2);
        assert!(read_n > 0 && opaque_n > 0);
    }

    /// The reading is the table's: a table without the `place` row reads the
    /// place form opaque, and with it, a place.
    #[test]
    fn the_reading_is_the_tables() {
        let clause = format!("if entity @a[{WITHIN}]");
        let with = atom(&clause, Subject::Party);
        assert_eq!(with.reading(), Some(Reading::Place));
        let without = AtomTable::parse(
            &include_str!("../../data/condition-atoms-1.21.11.tsv")
                .replace("entity entities\tplace\n", ""),
        )
        .unwrap();
        let p = tree().parse_line(&line_of(&clause)).unwrap();
        let a = read_parse(&without, &p[0], Subject::Party, &Fake).unwrap();
        assert_eq!(a.form, Form::Opaque(Opacity::NoRow));
        assert_eq!(a.reading(), None);
    }

    #[test]
    fn a_story_atom_reads_a_flag_or_a_datum_by_its_score_name() {
        let a = atom("if score #dw_party dw.f_gate matches 1", Subject::Party);
        assert_eq!(
            a.form,
            Form::Story {
                var: "flag/gate".into(),
                range: IntRange {
                    min: Some(1),
                    max: Some(1)
                }
            }
        );
        let a = atom(
            "unless score #dw_party dw.s_laps matches ..4",
            Subject::Party,
        );
        assert_eq!(a.polarity, Polarity::Unless);
        assert_eq!(
            a.form,
            Form::Story {
                var: "state/laps".into(),
                range: IntRange {
                    min: None,
                    max: Some(4)
                }
            }
        );
        let a = atom("unless score #dw_party dw.s_laps matches 3", Subject::Party);
        assert_eq!(
            a.reading(),
            Some(Reading::Story),
            "`unless` of one value is not-equals"
        );
        let a = atom("if score @s dw.s_mine matches 2..5", Subject::Player);
        assert_eq!(a.reading(), Some(Reading::Story));
        for opaque in [
            "unless score #dw_party dw.s_laps matches 2..5",
            "if score #someone dw.s_laps matches 1",
            "if score #dw_party dw.f_gate = #dw_party dw.s_laps",
            "if score #dw_party dw.s_laps matches 5..2",
        ] {
            assert_eq!(atom(opaque, Subject::Party).reading(), None, "`{opaque}`");
        }
    }

    #[test]
    fn a_place_atom_is_a_within_name_and_nothing_else() {
        let a = atom(&format!("if entity @a[{WITHIN}]"), Subject::Party);
        assert_eq!(
            a.form,
            Form::Place {
                place: "area/pen".into(),
                who: Who::Anyone
            }
        );
        let a = atom(&format!("if entity @s[{WITHIN}]"), Subject::Player);
        assert_eq!(
            a.form,
            Form::Place {
                place: "area/pen".into(),
                who: Who::Member
            }
        );
        for (opaque, subject) in [
            (format!("unless entity @a[{WITHIN}]"), Subject::Party),
            (format!("if entity @a[{WITHIN},tag=x]"), Subject::Party),
            (format!("if entity @e[{WITHIN}]"), Subject::Party),
            (format!("if entity @s[{WITHIN}]"), Subject::Party),
            ("if entity @a".to_string(), Subject::Party),
        ] {
            assert_eq!(atom(&opaque, subject).reading(), None, "`{opaque}`");
        }
    }

    #[test]
    fn a_holding_atom_is_one_bare_item_in_the_hand_or_the_inventory() {
        let a = atom(
            "if items entity @a container.* minecraft:stick",
            Subject::Party,
        );
        assert_eq!(
            a.form,
            Form::Holding {
                who: Who::Anyone,
                slots: Slots::Inventory,
                item: "minecraft:stick".into()
            }
        );
        let a = atom("if items entity @s weapon.mainhand stick", Subject::Player);
        assert_eq!(
            a.form,
            Form::Holding {
                who: Who::Member,
                slots: Slots::Mainhand,
                item: "minecraft:stick".into()
            }
        );
        for (opaque, subject) in [
            (
                "unless items entity @a container.* minecraft:stick",
                Subject::Party,
            ),
            (
                "if items entity @a[tag=x] container.* minecraft:stick",
                Subject::Party,
            ),
            (
                "if items entity @s container.* minecraft:stick",
                Subject::Party,
            ),
            (
                "if items entity @a armor.head minecraft:stick",
                Subject::Party,
            ),
            (
                "if items entity @a container.* #minecraft:logs",
                Subject::Party,
            ),
            (
                "if items entity @a container.* minecraft:stick[minecraft:rarity=epic]",
                Subject::Party,
            ),
            ("if items entity @a container.* *", Subject::Party),
            (
                "if items block 1 2 3 container.* minecraft:stick",
                Subject::Party,
            ),
        ] {
            assert_eq!(atom(opaque, subject).reading(), None, "`{opaque}`");
        }
    }

    /// Every arm of "not one test", read off the parse.
    #[test]
    fn a_clause_that_is_not_one_test_says_why() {
        for (clause, want) in [
            ("if function dwtest:f", NotOne::Function),
            ("unless function dwtest:f", NotOne::Function),
            ("if function dwtest:f if entity @a", NotOne::Function),
            ("as @a if entity @s", NotOne::Modifier("as".into())),
            (
                "if entity @a at @s if entity @e",
                NotOne::Modifier("at".into()),
            ),
            (
                "store result score #x o if entity @a",
                NotOne::Modifier("store".into()),
            ),
            ("if entity @a run say hi", NotOne::Run),
            ("if entity @a if entity @e", NotOne::Several(2)),
        ] {
            assert_eq!(read(clause, Subject::Party).atom, Err(want), "`{clause}`");
        }
        for unparsed in [
            "if score #x o matches",
            "if nothing",
            "if function",
            "if entity @a run",
        ] {
            assert!(
                read_clause(tree(), AtomTable::pinned(), unparsed, Subject::Party, &Fake).is_err(),
                "`{unparsed}` does not parse"
            );
        }
    }

    /// **The forms a `party` condition may not hold**, one arm each, read off
    /// the parse; and the forms that look like them and read neither the
    /// executor nor the position.
    #[test]
    fn the_forms_that_read_the_executor_or_the_position() {
        let arm = |clause: &str| -> Vec<PartyRead> { read(clause, Subject::Party).party_reads };
        assert_eq!(arm("if entity @s"), vec![PartyRead::Executor("@s".into())]);
        assert_eq!(
            arm("if data entity @s Inventory"),
            vec![PartyRead::Executor("@s".into())]
        );
        assert_eq!(arm("if entity @p"), vec![PartyRead::Nearest("@p".into())]);
        assert_eq!(
            arm("if score @n o matches 1"),
            vec![PartyRead::Nearest("@n".into())]
        );
        assert_eq!(
            arm("if items entity @e[sort=nearest,limit=1] weapon.mainhand stick"),
            vec![PartyRead::Sorted("@e[sort=nearest,limit=1]".into())]
        );
        assert_eq!(
            arm("if entity @a[distance=..5]"),
            vec![PartyRead::Distance("@a[distance=..5]".into())]
        );
        assert_eq!(
            arm("if entity @a[x=1,dx=3]"),
            vec![PartyRead::Volume("@a[x=1,dx=3]".into())]
        );
        assert_eq!(
            arm("if block ~ ~1 ~ stone"),
            vec![
                PartyRead::Relative("~".into()),
                PartyRead::Relative("~1".into()),
                PartyRead::Relative("~".into()),
            ]
        );
        assert_eq!(arm("if loaded ^ ^ ^2").len(), 3);
        for clean in [
            format!("if entity @a[{WITHIN}]"),
            "if entity @p[x=1,y=2,z=3]".to_string(),
            "if entity @a[x=1,y=2,z=3,distance=..4]".to_string(),
            "if entity @e[sort=nearest]".to_string(),
            "if entity @r".to_string(),
            "if entity @a[x=1,y=2,z=3,dx=1,sort=furthest,limit=1]".to_string(),
            "if block 1 2 3 stone".to_string(),
            "if score #dw_party dw.f_gate matches 1".to_string(),
        ] {
            assert_eq!(arm(&clean), vec![], "`{clean}`");
        }
    }

    /// The form a `block` clause is read in (spec-0148 §7.1, §7.2, §7.3).
    fn entry(clause: &str) -> Form {
        read(clause, Subject::Party)
            .atom
            .unwrap_or_else(|e| panic!("`{clause}` is one test: {e:?}"))
            .form
    }

    fn why(f: &Form) -> &'static str {
        match f {
            Form::Opaque(Opacity::Form(w)) => w,
            f => panic!("not opaque by its form: {f:?}"),
        }
    }

    /// **The entry row reads one more clause end** (criterion 11): the
    /// census's `entry` reading holds exactly `block pos block`.
    #[test]
    fn the_entry_row_reads_one_clause_end() {
        let c = AtomTable::pinned().census(tree());
        let entry = c.read.get(&Reading::Entry).cloned().unwrap_or_default();
        println!(
            "atom table: {}/{} clause ends read; entry: {entry:?}",
            c.read_count(),
            c.clause_ends.len()
        );
        assert_eq!(entry, vec!["block pos block".to_string()]);
        let without: String = include_str!("../../data/condition-atoms-1.21.11.tsv")
            .lines()
            .filter(|l| !l.ends_with("\tentry"))
            .map(|l| format!("{l}\n"))
            .collect();
        let before = AtomTable::parse(&without).unwrap().census(tree());
        assert_eq!(before.read_count() + 1, c.read_count());
        assert_eq!(before.clause_ends.len(), c.clause_ends.len());
    }

    /// Each input the table reads attains its own value: a lever's use
    /// stays, a plate's touch holds while a body stays, a target's shot
    /// lapses; `unless` asks the other of two values.
    #[test]
    fn a_lever_a_plate_and_a_target_are_entry_atoms() {
        use delvewright_dsl::blockshape::{Hold, PlayerInput as I};
        type Case<'a> = (&'a str, &'a str, &'a str, Vec<(I, Hold)>);
        let cases: [Case; 5] = [
            (
                "if block 0 0 0 minecraft:lever[powered=true]",
                "powered",
                "true",
                vec![(I::Use, Hold::Stays)],
            ),
            (
                "unless block 0 0 0 minecraft:lever[powered=true]",
                "powered",
                "false",
                vec![(I::Use, Hold::Stays)],
            ),
            (
                "if block 0 0 0 minecraft:stone_pressure_plate[powered=true]",
                "powered",
                "true",
                vec![(I::Touch, Hold::While)],
            ),
            (
                "if block 0 0 0 minecraft:target[power=15]",
                "power",
                "15",
                vec![(I::Shot, Hold::Lapses(8))],
            ),
            // A stone button is set by a hand, and its value lapses.
            (
                "if block 0 0 0 stone_button[powered=true]",
                "powered",
                "true",
                vec![(I::Use, Hold::Lapses(20))],
            ),
        ];
        for (clause, property, value, by) in cases {
            let Form::Entry(e) = entry(clause) else {
                panic!("`{clause}` is no entry: {:?}", entry(clause));
            };
            println!("{clause}: {e:?}");
            assert_eq!(e.anchor, "lever-a", "{clause}");
            assert_eq!(
                (e.property.as_str(), e.value.as_str()),
                (property, value),
                "{clause}"
            );
            assert_eq!(e.attained_by, by, "{clause}");
        }
        // An unpressed button is no act's value: it holds as assembled.
        let Form::Entry(e) = entry("if block 0 0 0 minecraft:stone_button[powered=false]") else {
            panic!("an unpressed button is read");
        };
        assert!(e.attained_by.is_empty() && e.act().is_none());
    }

    /// A clause over an iron door, with two properties, under `unless` of a
    /// many-valued property, over a block an input sets unread, or naming
    /// its point by number is opaque, each with its reason.
    #[test]
    fn a_block_clause_the_engine_cannot_lean_on_is_opaque_with_its_reason() {
        let cases = [
            (
                "if block 0 0 0 minecraft:iron_door[open=true]",
                "no input of a member sets",
            ),
            (
                "if block 0 0 0 minecraft:lever[powered=true,face=wall]",
                "exactly one property",
            ),
            (
                "unless block 0 0 0 minecraft:target[power=15]",
                "more than two values",
            ),
            (
                "if block 0 0 0 minecraft:candle[lit=true]",
                "does not read what an input sets",
            ),
            (
                "if block 0 0 0 #minecraft:buttons[powered=true]",
                "exactly one property",
            ),
            (
                "if block 1 2 3 minecraft:lever[powered=true]",
                "one `{{pos:…}}` name",
            ),
            (
                "if block 0 0 0 minecraft:lever[open=true]",
                "no such property",
            ),
        ];
        for (clause, want) in cases {
            let f = entry(clause);
            println!("{clause}: {f:?}");
            assert!(why(&f).contains(want), "{clause}: {f:?}");
        }
    }
}
