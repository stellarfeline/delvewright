//! **The reading of a write clause** (spec-0148 §2.1): for each clause of a
//! parse whose write class is one of the four facts, its form (the row of
//! [`FormTable`] that names its clause end), its target (one of five kinds,
//! read from the target argument's own tokens and the names they stood for)
//! and its value (literal when its tokens hold no `$(`).
//!
//! One pure function over a parse ([`read_parse`]) and the line it was parsed
//! from with the names its text held ([`Line`]); nothing reads a line's text
//! for a form, a target or a value. Which token a name stood for is read off
//! the byte ranges the walk splits the line into ([`token_spans`]), so a
//! position the author wrote as numbers and one a name expanded to are told
//! apart after expansion as before it.

use super::WriteClass;
use super::forms::{FormRow, FormTable, TargetArg, is_fact};
use super::names::{NameKind, Placed};
use crate::compiler::commands::{Parse, Step, token_spans};
use crate::compiler::writes::WriteTable;

/// A line as it is parsed: its text with every name replaced, and where each
/// name's replacement lies in it.
#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Line<'a> {
    /// The text the walk parses.
    pub text: &'a str,
    /// Every name the line held, each with its range in `text`.
    pub names: &'a [Placed],
}

impl<'a> Line<'a> {
    /// A line that held no name.
    pub fn bare(text: &'a str) -> Line<'a> {
        Line { text, names: &[] }
    }

    /// Whether the line is a macro line (`$…`): its arguments are substituted
    /// when it runs.
    pub fn is_macro(&self) -> bool {
        self.text.trim_start().starts_with('$')
    }
}

/// **The kind of a write's target** (spec-0148 §2.1), in the order of
/// adversity: a later kind is no better read than an earlier one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum TargetKind {
    /// A `pos` or `box` name standing for the whole position argument or
    /// arguments; a `body` name standing for the whole selector.
    Named,
    /// A position each of whose coordinates is `~` or `~<integer>`, on a line
    /// whose only clause before the write is `execute positioned {{pos:…}}`.
    Offset,
    /// A selector the author wrote.
    Selected,
    /// A position with `~` or `^` on any other line, or any target argument
    /// that holds `$(`.
    Computed,
    /// A position written as numbers.
    Literal,
}

impl TargetKind {
    /// The kind as the ledger and a message spell it.
    pub fn word(self) -> &'static str {
        match self {
            TargetKind::Named => "named",
            TargetKind::Offset => "offset",
            TargetKind::Selected => "selected",
            TargetKind::Computed => "computed",
            TargetKind::Literal => "literal",
        }
    }
}

/// One argument that decides a write's target, read.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Target {
    /// What the row names as the argument.
    pub arg: TargetArg,
    /// Its kind.
    pub kind: TargetKind,
    /// For [`TargetKind::Named`]: the name it stood for.
    pub name: Option<(NameKind, String)>,
    /// For [`TargetKind::Offset`]: the integers the named point is moved by.
    pub offset: Option<[i32; 3]>,
    /// Its tokens, as parsed: `["~", "~", "~"]` for the source's position,
    /// `["@s"]` for the executor.
    pub tokens: Vec<String>,
}

/// One argument of a write's value.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Value {
    /// The argument node's name.
    pub arg: String,
    /// Its tokens, as parsed.
    pub tokens: Vec<String>,
    /// Whether its tokens hold no `$(`.
    pub literal: bool,
}

/// **One write clause, read.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteReading<'t> {
    /// The clause's index in its parse.
    pub clause: usize,
    /// The clause's whole path of node names.
    pub path: Vec<String>,
    /// Its write class: one of the four facts.
    pub class: WriteClass,
    /// The row that names its clause end; `None` when no row does, and the
    /// clause has no form.
    pub row: Option<&'t FormRow>,
    /// Its target arguments, in the row's order; empty with no row.
    pub targets: Vec<Target>,
    /// Every other argument it passes, in its order; empty with no row.
    pub values: Vec<Value>,
    /// The anchor of the line's `execute positioned {{pos:…}}`, when that is
    /// the only clause before the write.
    pub positioned: Option<String>,
    /// Whether the parse is the write alone, or the write after the single
    /// clause `execute positioned {{pos:…}}` (spec-0148 §2.2's shape of a
    /// certain line).
    pub alone: bool,
}

impl WriteReading<'_> {
    /// The kind of the whole target: the most adverse of its arguments';
    /// `None` with no row.
    pub fn target_kind(&self) -> Option<TargetKind> {
        self.targets.iter().map(|t| t.kind).max()
    }

    /// Whether every argument of the value is literal.
    pub fn value_literal(&self) -> bool {
        self.values.iter().all(|v| v.literal)
    }
}

/// The parsers whose argument is a position.
fn is_position(parser: Option<&str>) -> bool {
    matches!(parser, Some("minecraft:vec3" | "minecraft:block_pos"))
}

/// A coordinate `~` or `~<integer>`: the integer.
fn relative(token: &str) -> Option<i32> {
    let rest = token.strip_prefix('~')?;
    if rest.is_empty() {
        Some(0)
    } else {
        rest.parse::<i32>().ok()
    }
}

/// **Read a position's tokens** (spec-0148 §2.1): named where a name stood for
/// it, offset where each coordinate is `~` or `~<integer>` under a named
/// `positioned`, literal where each is a number, computed otherwise.
fn position(
    tokens: &[String],
    name: Option<(NameKind, String)>,
    positioned: Option<&str>,
) -> (TargetKind, Option<(NameKind, String)>, Option<[i32; 3]>) {
    if name.is_some() {
        return (TargetKind::Named, name, None);
    }
    if tokens.iter().any(|t| t.contains("$(")) {
        return (TargetKind::Computed, None, None);
    }
    let rel: Vec<Option<i32>> = tokens.iter().map(|t| relative(t)).collect();
    if tokens.len() == 3 && rel.iter().all(Option::is_some) {
        return match positioned {
            Some(_) => (
                TargetKind::Offset,
                None,
                Some([rel[0].unwrap(), rel[1].unwrap(), rel[2].unwrap()]),
            ),
            None => (TargetKind::Computed, None, None),
        };
    }
    if tokens
        .iter()
        .any(|t| t.starts_with('~') || t.starts_with('^'))
    {
        return (TargetKind::Computed, None, None);
    }
    if tokens.iter().all(|t| t.parse::<f64>().is_ok()) {
        return (TargetKind::Literal, None, None);
    }
    (TargetKind::Computed, None, None)
}

/// The token range `lo..hi` each name covers exactly, in the line's tokens.
fn name_ranges(line: &Line<'_>) -> Vec<(usize, usize, NameKind, String)> {
    let Some(spans) = token_spans(line.text) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for p in line.names {
        let lo = spans.iter().position(|s| s.start == p.at.start);
        let hi = spans.iter().position(|s| s.end == p.at.end);
        if let (Some(lo), Some(hi)) = (lo, hi)
            && lo <= hi
        {
            out.push((lo, hi + 1, p.name.kind, p.name.id.clone()));
        }
    }
    out
}

/// **Read every write clause of a parse** (spec-0148 §2.1): each clause whose
/// class in the pinned write table is one of the four facts, with its form,
/// target and value. `line` is the line the parse was taken from.
pub fn read_parse<'t>(
    parse: &Parse,
    line: &Line<'_>,
    forms: &'t FormTable,
) -> Vec<WriteReading<'t>> {
    let writes = WriteTable::pinned();
    let names = name_ranges(line);
    // Each step's token range in the line.
    let mut ranges: Vec<Vec<(usize, usize)>> = Vec::new();
    let mut k = 0;
    for c in &parse.clauses {
        let mut r = Vec::new();
        for s in &c.steps {
            r.push((k, k + s.tokens.len()));
            k += s.tokens.len();
        }
        ranges.push(r);
    }
    let name_of = |lo: usize, hi: usize| -> Option<(NameKind, String)> {
        names
            .iter()
            .find(|(a, b, _, _)| *a == lo && *b == hi)
            .map(|(_, _, k, id)| (*k, id.clone()))
    };
    let positioned = positioned_prefix(parse).and_then(|pos| {
        let (lo, hi) = ranges[0][pos];
        name_of(lo, hi)
            .filter(|(k, _)| *k == NameKind::Pos)
            .map(|(_, id)| id)
    });
    let mut out = Vec::new();
    for (i, clause) in parse.clauses.iter().enumerate() {
        let class = writes.class_of(clause).class;
        if !is_fact(class) {
            continue;
        }
        let path: Vec<String> = clause.path().iter().map(|s| s.to_string()).collect();
        let prefixed = i == 2 && parse.clauses.len() == 3 && positioned.is_some();
        let is_alone = i + 1 == parse.clauses.len() && alone(parse, line);
        let at = if prefixed { positioned.clone() } else { None };
        let row = forms.row_of(&path);
        let mut reading = WriteReading {
            clause: i,
            path,
            class,
            row,
            targets: Vec::new(),
            values: Vec::new(),
            positioned: at.clone(),
            alone: is_alone,
        };
        let Some(row) = row else {
            out.push(reading);
            continue;
        };
        let step_at = |name: &str| clause.steps.iter().position(|s| s.name == name);
        let target_steps: Vec<usize> = row
            .targets
            .iter()
            .filter_map(|t| match t {
                TargetArg::Arg(a) => step_at(a),
                _ => None,
            })
            .collect();
        for t in &row.targets {
            let read = match t {
                TargetArg::Source => {
                    let tokens = vec!["~".to_string(); 3];
                    let (kind, name, offset) = position(&tokens, None, at.as_deref());
                    Target {
                        arg: t.clone(),
                        kind,
                        name,
                        offset,
                        tokens,
                    }
                }
                TargetArg::Executor => Target {
                    arg: t.clone(),
                    kind: TargetKind::Selected,
                    name: None,
                    offset: None,
                    tokens: vec!["@s".to_string()],
                },
                TargetArg::Arg(a) => {
                    let Some(s) = step_at(a) else {
                        continue;
                    };
                    let step: &Step = &clause.steps[s];
                    let (lo, hi) = ranges[i][s];
                    // A name standing for this argument, or for it and an
                    // adjacent target argument together (a box's two corners).
                    let name = name_of(lo, hi).or_else(|| {
                        target_steps.iter().find_map(|&o| {
                            let (olo, ohi) = ranges[i][o];
                            if olo == hi {
                                name_of(lo, ohi)
                            } else if ohi == lo {
                                name_of(olo, hi)
                            } else {
                                None
                            }
                        })
                    });
                    if is_position(step.parser()) {
                        let name = name.filter(|(k, _)| matches!(k, NameKind::Pos | NameKind::Box));
                        let (kind, name, offset) = position(&step.tokens, name, at.as_deref());
                        Target {
                            arg: t.clone(),
                            kind,
                            name,
                            offset,
                            tokens: step.tokens.clone(),
                        }
                    } else {
                        let name =
                            name.filter(|(k, _)| matches!(k, NameKind::Body | NameKind::Caught));
                        let kind = if name.is_some() {
                            TargetKind::Named
                        } else if step.tokens.iter().any(|t| t.contains("$(")) {
                            TargetKind::Computed
                        } else {
                            TargetKind::Selected
                        };
                        Target {
                            arg: t.clone(),
                            kind,
                            name,
                            offset: None,
                            tokens: step.tokens.clone(),
                        }
                    }
                }
            };
            reading.targets.push(read);
        }
        for (s, step) in clause.steps.iter().enumerate() {
            if step.parser().is_none() || target_steps.contains(&s) {
                continue;
            }
            reading.values.push(Value {
                arg: step.name.clone(),
                tokens: step.tokens.clone(),
                literal: !step.tokens.iter().any(|t| t.contains("$(")),
            });
        }
        out.push(reading);
    }
    out
}

/// **Whether a parse is one command alone** (spec-0148 §2.2's shape of a
/// certain line): one clause, or the command after the single clause
/// `execute positioned {{pos:…}}`.
pub fn alone(parse: &Parse, line: &Line<'_>) -> bool {
    if parse.clauses.len() == 1 {
        return true;
    }
    if parse.clauses.len() != 3 {
        return false;
    }
    let Some(pos) = positioned_prefix(parse) else {
        return false;
    };
    let names = name_ranges(line);
    let lo: usize = parse.clauses[0].steps[..pos]
        .iter()
        .map(|s| s.tokens.len())
        .sum();
    let hi = lo + parse.clauses[0].steps[pos].tokens.len();
    names
        .iter()
        .any(|(a, b, k, _)| *a == lo && *b == hi && *k == NameKind::Pos)
}

/// The index of the `pos` step of the parse's first clause when the parse is
/// `execute positioned <pos> run …` with nothing else before the command.
fn positioned_prefix(parse: &Parse) -> Option<usize> {
    let c = &parse.clauses;
    if c.len() < 3 || !c[0].is(&["execute", "positioned", "pos"]) || !c[1].is(&["execute", "run"]) {
        return None;
    }
    c[0].steps.iter().position(|s| s.name == "pos")
}

/// **A test line's names expanded as the build expands them**, to fixed
/// stand-ins: a `body` to a selector of one body, so it parses where an
/// argument takes one entity.
#[cfg(test)]
pub(crate) fn test_expand(line: &str) -> (String, Vec<Placed>) {
    super::names::replace_placed(line, |n| match n.kind {
        NameKind::Pos => "10 64 -3".to_string(),
        NameKind::Box => "10 64 -3 12 66 -1".to_string(),
        NameKind::Body => format!("@e[tag=dw_actor_{},limit=1]", n.id.replace(['/', '-'], "_")),
        NameKind::Own => format!("isle:{}", n.id),
        NameKind::Within => "x=1,dx=1,y=1,dy=1,z=1,dz=1".to_string(),
        NameKind::Score => "#x dw.flag".to_string(),
        NameKind::Caught => {
            crate::compiler::emit::caught_selector(&crate::compiler::plan::safe_local(&n.id))
        }
    })
}

#[cfg(test)]
mod tests {
    use super::super::forms::Form;
    use super::*;
    use crate::compiler::commands::CommandTree;

    fn expand(line: &str) -> (String, Vec<Placed>) {
        test_expand(line)
    }

    /// One clause read: its path, its forms, its target's kind, whether its
    /// value is literal.
    pub(crate) type Read = (String, Option<String>, Option<TargetKind>, bool);

    /// Read the write clauses of a test line, each parse.
    pub(crate) fn read(line: &str) -> Vec<Vec<Read>> {
        let (text, names) = expand(line);
        let l = Line {
            text: &text,
            names: &names,
        };
        CommandTree::pinned()
            .parse_line(&text)
            .unwrap_or_else(|e| panic!("{line}: {}", e.reason))
            .iter()
            .map(|p| {
                read_parse(p, &l, FormTable::pinned())
                    .into_iter()
                    .map(|r| {
                        (
                            r.path.join(" "),
                            r.row.map(FormRow::forms_words),
                            r.target_kind(),
                            r.value_literal(),
                        )
                    })
                    .collect()
            })
            .collect()
    }

    fn one(line: &str) -> Read {
        let r = read(line);
        assert_eq!(r[0].len(), 1, "{line}: {r:?}");
        r[0][0].clone()
    }

    #[test]
    fn a_named_target_is_read_through_its_name() {
        let (path, forms, kind, lit) = one("setblock {{pos:anchor/a}} minecraft:stone");
        assert_eq!(path, "setblock pos block");
        assert_eq!(forms.as_deref(), Some("set"));
        assert_eq!(kind, Some(TargetKind::Named));
        assert!(lit);
        assert_eq!(
            one("fill {{box:anchor/door}} minecraft:air").2,
            Some(TargetKind::Named)
        );
        assert_eq!(
            one("fill {{pos:anchor/a}} {{pos:anchor/b}} minecraft:air").2,
            Some(TargetKind::Named)
        );
        assert_eq!(
            one("clone {{box:anchor/src}} {{pos:anchor/dst}}").2,
            Some(TargetKind::Named)
        );
        assert_eq!(one("kill {{body:actor/guard}}").2, Some(TargetKind::Named));
    }

    #[test]
    fn the_same_numbers_written_are_literal() {
        // What `{{pos:…}}` expands to, written by hand: a coordinate.
        assert_eq!(
            one("setblock 10 64 -3 minecraft:stone").2,
            Some(TargetKind::Literal)
        );
        assert_eq!(
            one("fill {{pos:anchor/a}} 12 66 -1 minecraft:air").2,
            Some(TargetKind::Literal),
            "the most adverse argument decides"
        );
    }

    #[test]
    fn an_offset_needs_the_named_positioned_clause() {
        let r = read("execute positioned {{pos:anchor/a}} run setblock ~ ~1 ~-2 minecraft:stone");
        assert_eq!(r[0][0].2, Some(TargetKind::Offset));
        let (text, names) =
            expand("execute positioned {{pos:anchor/a}} run setblock ~ ~1 ~-2 minecraft:stone");
        let p = &CommandTree::pinned().parse_line(&text).unwrap()[0];
        let w = &read_parse(
            p,
            &Line {
                text: &text,
                names: &names,
            },
            FormTable::pinned(),
        )[0];
        assert_eq!(w.targets[0].offset, Some([0, 1, -2]));
        assert_eq!(w.positioned.as_deref(), Some("anchor/a"));
        assert!(w.alone);
        for computed in [
            "setblock ~ ~ ~ minecraft:stone",
            "execute positioned 1 2 3 run setblock ~ ~ ~ minecraft:stone",
            "execute as @a at @s run setblock ~ ~ ~ minecraft:stone",
            "execute positioned {{pos:anchor/a}} run setblock ~0.5 ~ ~ minecraft:stone",
            "execute positioned {{pos:anchor/a}} run setblock ^ ^ ^1 minecraft:stone",
            "$setblock $(x) 1 2 minecraft:stone",
        ] {
            assert_eq!(one(computed).2, Some(TargetKind::Computed), "{computed}");
        }
    }

    #[test]
    fn a_value_with_a_macro_is_not_literal() {
        assert!(!one("$setblock {{pos:anchor/a}} $(block)").3);
        assert!(one("setblock {{pos:anchor/a}} minecraft:oak_door[open=true]").3);
    }

    #[test]
    fn a_clause_end_no_row_names_has_no_form() {
        let (path, forms, kind, _) = one("setblock {{pos:anchor/a}} minecraft:stone destroy");
        assert_eq!(path, "setblock pos block destroy");
        assert_eq!(forms, None);
        assert_eq!(kind, None);
    }

    #[test]
    fn tp_redirects_and_teleport_is_read() {
        let r = read("tp {{body:actor/guard}} {{pos:anchor/a}}");
        let paths: Vec<&str> = r[0].iter().map(|x| x.0.as_str()).collect();
        assert_eq!(paths, ["tp", "teleport targets location"]);
        assert_eq!(r[0][0].1.as_deref(), Some(Form::Redirect.word()));
        assert_eq!(r[0][1].1.as_deref(), Some("put-body,put-party,change-own"));
        assert_eq!(r[0][1].2, Some(TargetKind::Named));
    }

    #[test]
    fn an_absent_position_is_the_sources() {
        assert_eq!(one("summon minecraft:pig").2, Some(TargetKind::Computed));
        assert_eq!(
            read("execute positioned {{pos:anchor/a}} run summon minecraft:pig")[0][0].2,
            Some(TargetKind::Offset)
        );
        assert_eq!(one("kill").2, Some(TargetKind::Selected), "the executor");
    }

    /// A sample token for an argument the corpus does not aim, by its parser.
    fn sample(parser: &str) -> &'static str {
        match parser {
            "brigadier:bool" => "true",
            "brigadier:double" | "brigadier:float" | "brigadier:integer" => "2",
            "minecraft:block_predicate" | "minecraft:block_state" => "minecraft:stone",
            "minecraft:entity" => "@e[type=minecraft:pig,limit=1]",
            "minecraft:entity_anchor" => "eyes",
            "minecraft:item_predicate" | "minecraft:item_stack" => "minecraft:stick",
            "minecraft:item_slot" => "weapon.mainhand",
            "minecraft:loot_modifier" | "minecraft:resource" | "minecraft:resource_location" => {
                "minecraft:speed"
            }
            "minecraft:nbt_compound_tag" => "{NoAI:1b}",
            "minecraft:nbt_path" => "Health",
            "minecraft:nbt_tag" => "1",
            "minecraft:rotation" => "0 0",
            "minecraft:vec3" | "minecraft:block_pos" => "1 2 3",
            other => panic!("the corpus has no sample for the parser `{other}`"),
        }
    }

    /// What the corpus writes for a target argument in kind `k`, and the kind
    /// the reading owes it; `None` where `k` is no kind of this argument.
    fn aimed(position: bool, k: TargetKind) -> Option<(&'static str, TargetKind)> {
        use TargetKind as K;
        Some(match (position, k) {
            (true, K::Named) => ("{{pos:anchor/a}}", K::Named),
            (true, K::Offset) => ("~ ~1 ~-1", K::Offset),
            (true, K::Computed) => ("~ ~ ~", K::Computed),
            (true, K::Literal) => ("4 70 -9", K::Literal),
            (false, K::Named) => ("{{body:actor/guard}}", K::Named),
            (false, K::Selected) => ("@e[type=minecraft:pig,limit=1]", K::Selected),
            (false, K::Computed) => ("$(who)", K::Computed),
            _ => return None,
        })
    }

    /// **The generated corpus** (spec-0148 §2.1, acceptance 3): for every row
    /// of the form table and every kind of target its arguments can take, a
    /// line ending at the row's clause end, its target written in that kind,
    /// is read in the row's forms with that kind; and the same line with a
    /// value argument made a macro argument reads its value as not literal.
    /// Each case is counted by kind, and the rows times the kinds each takes
    /// are the denominator.
    #[test]
    fn the_corpus_is_read_as_the_reading_says() {
        use TargetKind as K;
        let tree = CommandTree::pinned();
        let table = FormTable::pinned();
        let mut by_kind: std::collections::BTreeMap<&str, usize> = Default::default();
        let (mut cases, mut owed, mut values) = (0usize, 0usize, 0usize);
        for row in table.rows().filter(|r| r.forms != [Form::Redirect]) {
            let path: Vec<&str> = row.path.iter().map(String::as_str).collect();
            for k in [K::Named, K::Offset, K::Selected, K::Computed, K::Literal] {
                let mut words: Vec<String> = Vec::new();
                let mut expect: Option<K> = None;
                let mut applies = false;
                let mut value_arg: Option<usize> = None;
                for (i, node) in path.iter().enumerate() {
                    let Some(parser) = tree.parser_at(&path[..=i]) else {
                        words.push(node.to_string());
                        continue;
                    };
                    let target = row.targets.contains(&TargetArg::Arg(node.to_string()));
                    if !target {
                        if !sample(parser).contains(' ') {
                            value_arg.get_or_insert(words.len());
                        }
                        words.push(sample(parser).to_string());
                        continue;
                    }
                    let position = is_position(Some(parser));
                    let (word, kind) = match aimed(position, k) {
                        Some(a) => {
                            applies = true;
                            a
                        }
                        None => aimed(position, K::Named).unwrap(),
                    };
                    words.push(word.to_string());
                    expect = expect.max(Some(kind));
                }
                for t in &row.targets {
                    match t {
                        TargetArg::Source => {
                            applies |= matches!(k, K::Offset | K::Computed);
                            let kind = if k == K::Offset {
                                K::Offset
                            } else {
                                K::Computed
                            };
                            expect = expect.max(Some(kind));
                        }
                        TargetArg::Executor => {
                            applies |= k == K::Selected;
                            expect = expect.max(Some(K::Selected));
                        }
                        TargetArg::Arg(_) => {}
                    }
                }
                if !applies {
                    continue;
                }
                owed += 1;
                let mut line = words.join(" ");
                if k == K::Offset {
                    line = format!("execute positioned {{{{pos:anchor/o}}}} run {line}");
                }
                if line.contains("$(") {
                    line = format!("${line}");
                }
                let got = read(&line);
                let hit = got
                    .iter()
                    .flatten()
                    .find(|r| r.0 == row.spelling())
                    .unwrap_or_else(|| {
                        panic!("`{line}` reads no clause `{}`: {got:?}", row.spelling())
                    });
                assert_eq!(hit.1.as_deref(), Some(row.forms_words().as_str()), "{line}");
                assert_eq!(hit.2, expect, "`{line}` ({})", k.word());
                assert!(hit.3, "`{line}`: a value with no `$(` is literal");
                cases += 1;
                *by_kind.entry(k.word()).or_default() += 1;
                if let Some(v) = value_arg.filter(|_| k == K::Named) {
                    let mut w = words.clone();
                    w[v] = "$(v)".to_string();
                    let macro_line = format!("${}", w.join(" "));
                    let got = read(&macro_line);
                    let hit = got.iter().flatten().find(|r| r.0 == row.spelling());
                    if let Some(hit) = hit {
                        assert!(!hit.3, "`{macro_line}`: a value with `$(` is not literal");
                        values += 1;
                    }
                }
            }
        }
        println!(
            "write-reading corpus: {cases} of {owed} owed case(s) read as owed over {} row(s) \
             ({}); {values} macro value(s) read as not literal",
            table.rows().filter(|r| r.forms != [Form::Redirect]).count(),
            by_kind
                .iter()
                .map(|(k, n)| format!("{k} {n}"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        assert_eq!(cases, owed);
        for k in ["named", "offset", "selected", "computed", "literal"] {
            assert!(by_kind.get(k).copied().unwrap_or(0) > 0, "no case of `{k}`");
        }
        assert!(values > 0);
    }
}
