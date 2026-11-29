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

use crate::compiler::commands::{Clause, ClauseEnd, CommandError, CommandTree, Parse, Selector};

/// The path every clause end of the table is under, and the two roots a
/// clause may begin at.
pub const IF: [&str; 2] = ["execute", "if"];
/// The root of a clause of the other polarity.
pub const UNLESS: [&str; 2] = ["execute", "unless"];

/// What a row says a clause ending at its node may be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Reading {
    /// A flag or a datum of the story, read by its score.
    Story,
    /// A member standing in a named box.
    Place,
    /// An item a member holds.
    Holding,
}

impl Reading {
    /// Every reading, in the table's order.
    pub const ALL: [Reading; 3] = [Reading::Story, Reading::Place, Reading::Holding];

    /// The reading's name as the table spells it.
    pub fn word(self) -> &'static str {
        match self {
            Reading::Story => "story",
            Reading::Place => "place",
            Reading::Holding => "holding",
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
#[derive(Debug, Clone, Default, PartialEq, Eq)]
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
                    "line {line}: no reading `{}`; a row states `story`, `place` or `holding`, \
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Subject {
    /// One value for the party, tested with no executor and at no position the
    /// format promises.
    Party,
    /// One value per member, tested as that member at that member's place.
    Player,
}

/// A clause's polarity: its root literal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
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
}

/// An integer range as `matches` takes it: both bounds inclusive, either
/// absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Who {
    /// `@a`: any member.
    Anyone,
    /// `@s` in a `player` condition: the member the condition is of.
    Member,
}

/// The slots a `holding` atom reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Slots {
    /// `weapon.mainhand`: the held stack.
    Mainhand,
    /// `container.*`: every inventory slot.
    Inventory,
}

/// Why an atom is opaque.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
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
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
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
    }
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
    if subject == Subject::Party && !r.party_reads.is_empty() {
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
            Form::Holding { item, .. } => ClauseAtom::Holding { item },
            Form::Opaque(o) => ClauseAtom::Opaque {
                why: opacity_words(&o),
            },
        },
    }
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
}

/// **Install the reading on the campaign** ([`table_of`]), which
/// [`delvewright_dsl::Conditions::of`] reads back. The loader calls it; a
/// caller that changes `conditions` calls it again.
pub fn install(c: &mut delvewright_dsl::Campaign) {
    let t = table_of(c);
    c.condition_reading = Some(t);
}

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
    /// is one the reading reads (`story` both, `place` and `holding` `if`
    /// alone), and is opaque everywhere else; `if function` and `unless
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
                    let reads_polarity =
                        |r: Reading| r == Reading::Story || polarity == Polarity::If;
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
}
