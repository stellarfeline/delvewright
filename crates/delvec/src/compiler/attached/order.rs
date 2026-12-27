//! **Which runtime write has always run before another** — read off the
//! shipped functions, by the certainty every dated line is read by
//! ([`crate::compiler::authored::certainty`], spec-0148 §2.2): a certain line,
//! a certain call, a `schedule`, and the ways a function is entered.
//!
//! A line `R` has always run before a line `W` when, on every way `W`'s
//! function is entered, `R` stands earlier: earlier in the same function,
//! inside a function an earlier certain call runs, or in the same standing
//! before the call that enters. A scheduled entry is entered after the whole
//! function that schedules it, and after every step the same function
//! schedules sooner, where both schedules replace and the sooner step is
//! entered no other way.
//!
//! Every doubt is an answer of no: a function named anywhere but by a call or
//! a schedule this reads — an advancement's reward, a function tag, a dialog,
//! a clickable text, a macro's computed name, a `schedule clear` — may be
//! entered on its own, and a function entered through itself is not followed.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::compiler::authored::certainty::{Certainty, Function, Program, Way, certainty};
use crate::compiler::authored::reading::Line;
use crate::compiler::commands::CommandTree;

/// A function's name as some text holds it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Named {
    /// Whole.
    Is(String),
    /// Computed by a macro past this prefix.
    From(String),
}

/// Every name of namespace `ns` in `text`.
fn names_in(ns: &str, text: &str) -> Vec<Named> {
    let of_path = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || "_-./".contains(c);
    let key = format!("{ns}:");
    let mut out = Vec::new();
    for (at, _) in text.match_indices(&key) {
        if text[..at].chars().next_back().is_some_and(of_path) {
            continue;
        }
        let rest = &text[at + key.len()..];
        let end = rest.find(|c| !of_path(c)).unwrap_or(rest.len());
        let name = rest[..end].to_string();
        out.push(if rest[end..].starts_with("$(") {
            Named::From(name)
        } else {
            Named::Is(name)
        });
    }
    out
}

/// **The functions something outside the functions names**: every one of
/// `functions` whose id stands in the text of any other file of the datapack.
pub(crate) fn named_outside<'f>(
    ns: &str,
    functions: impl IntoIterator<Item = &'f str>,
    files: &BTreeMap<String, Vec<u8>>,
) -> BTreeSet<String> {
    let known: BTreeSet<&str> = functions.into_iter().collect();
    let root = format!("datapack/data/{ns}/function/");
    let own = |file: &str| {
        file.strip_prefix(&root)
            .and_then(|f| f.strip_suffix(".mcfunction"))
            .is_some_and(|f| known.contains(f))
    };
    files
        .iter()
        .filter(|(file, _)| file.starts_with("datapack/") && !file.ends_with(".nbt") && !own(file))
        .flat_map(|(_, bytes)| names_in(ns, &String::from_utf8_lossy(bytes)))
        .flat_map(|n| matching(&known, &n))
        .collect()
}

/// The functions of `known` a name may be.
fn matching(known: &BTreeSet<&str>, n: &Named) -> Vec<String> {
    match n {
        Named::Is(f) => known
            .get(f.as_str())
            .map(|f| f.to_string())
            .into_iter()
            .collect(),
        Named::From(p) => known
            .range(p.as_str()..)
            .take_while(|f| f.starts_with(p.as_str()))
            .map(|f| f.to_string())
            .collect(),
    }
}

/// Ticks a plain, replacing `schedule function` line waits; `None` for any
/// other line.
fn ticks(line: &str) -> Option<u64> {
    let t: Vec<&str> = line.split_whitespace().collect();
    let ["schedule", "function", _, wait, mode @ ..] = &t[..] else {
        return None;
    };
    matches!(mode, [] | ["replace"])
        .then(|| wait.strip_suffix('t')?.parse().ok())
        .flatten()
}

/// How the functions that write blocks at runtime are entered.
#[derive(Default)]
pub(super) struct Order {
    /// Per function, the ways into it a caller's line gives, each with the
    /// ticks a schedule waits.
    ways: BTreeMap<String, Vec<(String, usize, Entered)>>,
    /// Per function, its certain calls, by line.
    calls: BTreeMap<String, Vec<(usize, String)>>,
    /// Per function, what its certain plain schedules run, and when.
    schedules: BTreeMap<String, Vec<(u64, String)>>,
    /// The functions that may be entered some way this does not read.
    open: BTreeSet<String>,
    asked: RefCell<HashMap<(String, usize, String, usize), bool>>,
}

/// How a line enters a function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Entered {
    /// It runs there and then.
    Called,
    /// It runs this many ticks later.
    After(u64),
}

/// A point of a function: before a line, or its end.
#[derive(Clone, Copy)]
enum Until {
    Line(usize),
    End,
}

impl Until {
    fn after(self, line: usize) -> bool {
        match self {
            Until::Line(l) => line < l,
            Until::End => true,
        }
    }
}

impl Order {
    /// Read the ways into every function of `writers`, and into every function
    /// on the way. `outside` is [`named_outside`]'s.
    pub(super) fn of(
        ns: &str,
        bodies: &BTreeMap<&str, &str>,
        writers: &BTreeSet<&str>,
        outside: &BTreeSet<String>,
    ) -> Order {
        let known: BTreeSet<&str> = bodies.keys().copied().collect();
        // Which lines name which function.
        let mut named: BTreeMap<String, BTreeSet<(&str, usize)>> = BTreeMap::new();
        for (from, body) in bodies {
            for (i, line) in body.lines().enumerate() {
                for n in names_in(ns, line) {
                    for f in matching(&known, &n) {
                        named.entry(f).or_default().insert((from, i + 1));
                    }
                }
            }
        }
        // Every function a writer is entered through.
        let mut over: BTreeSet<&str> = writers.clone();
        let mut todo: Vec<&str> = over.iter().copied().collect();
        while let Some(f) = todo.pop() {
            for (from, _) in named.get(f).into_iter().flatten() {
                if over.insert(from) {
                    todo.push(from);
                }
            }
        }
        let lines_of = |f: &str| -> BTreeMap<usize, &str> {
            bodies[f]
                .lines()
                .enumerate()
                .filter(|(_, l)| l.contains("function") || l.contains("return"))
                .map(|(i, l)| (i + 1, l.trim()))
                .collect()
        };
        let texts: BTreeMap<&str, BTreeMap<usize, &str>> =
            over.iter().map(|f| (*f, lines_of(f))).collect();
        let program = Program {
            ns: ns.to_string(),
            functions: texts
                .iter()
                .map(|(f, lines)| Function {
                    path: f.to_string(),
                    lines: lines.iter().map(|(n, l)| (*n, Line::bare(l))).collect(),
                })
                .collect(),
            ..Program::default()
        };
        let c: Certainty = certainty(&program, CommandTree::pinned());
        let mut o = Order::default();
        for (f, st) in &c.functions {
            let mut read: BTreeSet<(&str, usize)> = BTreeSet::new();
            for e in &st.entries {
                let (from, line, entered) = match &e.way {
                    Way::Call { from, line } => (from, *line, Some(Entered::Called)),
                    Way::Schedule { from, line } => (
                        from,
                        *line,
                        ticks(texts[from.as_str()][line]).map(Entered::After),
                    ),
                    _ => continue,
                };
                let Some(entered) = entered else { continue };
                read.insert((from, line));
                o.ways
                    .entry(f.clone())
                    .or_default()
                    .push((from.clone(), line, entered));
                let certain_line = matches!(c.functions[from].lines.get(&line), Some(None));
                match entered {
                    Entered::Called if e.certain => {
                        o.calls
                            .entry(from.clone())
                            .or_default()
                            .push((line, f.clone()));
                    }
                    Entered::After(n) if certain_line => {
                        o.schedules
                            .entry(from.clone())
                            .or_default()
                            .push((n, f.clone()));
                    }
                    _ => {}
                }
            }
            if outside.contains(f)
                || named
                    .get(f)
                    .is_some_and(|at| at.iter().any(|w| !read.contains(w)))
            {
                o.open.insert(f.clone());
            }
        }
        o
    }

    /// **Whether line `r` of function `rf` has always run when line `w` of
    /// `wf` runs.** Asked only of an `r` its function always runs whole
    /// (unconditional, in a function with no `return`).
    pub(super) fn before(&self, (rf, r): (&str, usize), (wf, w): (&str, usize)) -> bool {
        if rf == wf && r < w {
            return true;
        }
        // Past its own function's lines, `w` matters only by the calls above it.
        let above = self
            .calls
            .get(wf)
            .into_iter()
            .flatten()
            .map(|(l, _)| l + 1)
            .filter(|l| *l <= w)
            .max()
            .unwrap_or(0);
        let key = (rf.to_string(), r, wf.to_string(), above);
        if let Some(a) = self.asked.borrow().get(&key) {
            return *a;
        }
        let a = self.stands((rf, r), wf, Until::Line(above), &mut Vec::new());
        self.asked.borrow_mut().insert(key, a);
        a
    }

    fn stands(&self, r: (&str, usize), f: &str, until: Until, through: &mut Vec<String>) -> bool {
        if (r.0 == f && until.after(r.1)) || self.runs_above(r.0, f, until) {
            return true;
        }
        let Some(ways) = self.ways.get(f) else {
            return false;
        };
        if self.open.contains(f) || through.iter().any(|t| t == f) {
            return false;
        }
        through.push(f.to_string());
        let all = ways.iter().all(|(from, line, entered)| match entered {
            Entered::Called => self.stands(r, from, Until::Line(*line), through),
            Entered::After(n) => {
                self.sooner(r.0, from, *n) || self.stands(r, from, Until::End, through)
            }
        });
        through.pop();
        all
    }

    /// Whether a certain call of `f` above `until` runs `target` whole.
    fn runs_above(&self, target: &str, f: &str, until: Until) -> bool {
        self.calls
            .get(f)
            .into_iter()
            .flatten()
            .any(|(l, g)| until.after(*l) && self.runs(g, target))
    }

    /// Whether running `f` runs `target`, by certain calls alone. A certain
    /// call is never a line of a function on a cycle of schedules; one on a
    /// cycle of calls is refused by the game's own depth, so the walk is cut
    /// at the number of functions.
    fn runs(&self, f: &str, target: &str) -> bool {
        let mut seen: BTreeSet<&str> = BTreeSet::from([f]);
        let mut todo = vec![f];
        while let Some(g) = todo.pop() {
            if g == target {
                return true;
            }
            for (_, h) in self.calls.get(g).into_iter().flatten() {
                if seen.insert(h) {
                    todo.push(h);
                }
            }
        }
        false
    }

    /// Whether `from` surely schedules, sooner than `n` ticks, a step that
    /// runs `target` and is entered no other way.
    fn sooner(&self, target: &str, from: &str, n: u64) -> bool {
        self.schedules
            .get(from)
            .into_iter()
            .flatten()
            .any(|(m, g)| {
                *m < n
                    && !self.open.contains(g)
                    && self.ways.get(g).is_some_and(|w| w.len() == 1)
                    && self.runs(g, target)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(fns: &[(&str, &str)], outside: &[&str]) -> Order {
        let bodies: BTreeMap<&str, &str> = fns.iter().copied().collect();
        let writers = BTreeSet::from(["take", "lay"]);
        let outside = outside.iter().map(|s| s.to_string()).collect();
        Order::of("t", &bodies, &writers, &outside)
    }

    /// `take` clears a cell, `lay` writes under it.
    fn taken(fns: &[(&str, &str)], outside: &[&str]) -> bool {
        let mut all = vec![
            ("take", "setblock 0 65 0 minecraft:air"),
            ("lay", "setblock 0 64 0 minecraft:tuff"),
        ];
        all.extend(fns);
        order(&all, outside).before(("take", 1), ("lay", 1))
    }

    /// The order a write is entered in, one arrangement a row.
    #[test]
    fn a_line_has_always_run_only_where_every_way_in_passes_it() {
        let seq = "function t:s0\nschedule function t:s1 4t";
        let (s0, s1) = (("s0", "function t:take"), ("s1", "function t:lay"));
        for (says, fns, outside, want) in [
            (
                "one function calls both, in order",
                vec![("go", "function t:take\nfunction t:lay")],
                vec![],
                true,
            ),
            (
                "reversed",
                vec![("go", "function t:lay\nfunction t:take")],
                vec![],
                false,
            ),
            (
                "two steps of one sequence",
                vec![("go", seq), s0, s1],
                vec!["go"],
                true,
            ),
            (
                "the removal's step scheduled, sooner",
                vec![
                    ("go", "schedule function t:s0 4t\nschedule function t:s1 8t"),
                    s0,
                    s1,
                ],
                vec!["go"],
                true,
            ),
            (
                "scheduled for the same tick",
                vec![
                    ("go", "schedule function t:s0 4t\nschedule function t:s1 4t"),
                    s0,
                    s1,
                ],
                vec!["go"],
                false,
            ),
            (
                "scheduled later",
                vec![
                    ("go", "schedule function t:s0 8t\nschedule function t:s1 4t"),
                    s0,
                    s1,
                ],
                vec!["go"],
                false,
            ),
            (
                "a schedule that appends",
                vec![
                    (
                        "go",
                        "schedule function t:s0 4t\nschedule function t:s1 8t append",
                    ),
                    s0,
                    s1,
                ],
                vec!["go"],
                false,
            ),
            (
                "the sooner step scheduled elsewhere too",
                vec![
                    ("go", "schedule function t:s0 4t\nschedule function t:s1 8t"),
                    ("late", "schedule function t:s0 40t"),
                    s0,
                    s1,
                ],
                vec!["go"],
                false,
            ),
            (
                "the later line of the scheduling function",
                vec![("go", "schedule function t:s1 4t\nfunction t:s0"), s0, s1],
                vec!["go"],
                true,
            ),
            (
                "the removal's step behind a condition",
                vec![
                    (
                        "go",
                        "execute if score #a dw.sys matches 1 run function t:s0\nschedule function t:s1 4t",
                    ),
                    s0,
                    s1,
                ],
                vec!["go"],
                false,
            ),
            (
                "the removal behind a condition in its step",
                vec![
                    ("go", seq),
                    (
                        "s0",
                        "execute if score #a dw.sys matches 1 run function t:take",
                    ),
                    s1,
                ],
                vec!["go"],
                false,
            ),
            (
                "after a return",
                vec![(
                    "go",
                    "execute if score #a dw.sys matches 1 run return 0\nfunction t:take\nfunction t:lay",
                )],
                vec![],
                false,
            ),
            (
                "the later write behind a condition",
                vec![(
                    "go",
                    "function t:take\nexecute if score #a dw.sys matches 1 run function t:lay",
                )],
                vec![],
                true,
            ),
            (
                "a second caller that skips the removal",
                vec![("go", seq), s0, s1, ("other", "function t:lay")],
                vec!["go"],
                false,
            ),
            (
                "a second caller that does not",
                vec![
                    ("go", seq),
                    s0,
                    s1,
                    ("other", "function t:take\nfunction t:lay"),
                ],
                vec!["go"],
                true,
            ),
            (
                "a removal in the caller's caller",
                vec![
                    ("top", "function t:take\nfunction t:go"),
                    ("go", "function t:lay"),
                ],
                vec!["top"],
                true,
            ),
            (
                "entered from outside the functions",
                vec![("go", seq), s0, s1],
                vec!["go", "s1"],
                false,
            ),
            (
                "named by a clickable text",
                vec![
                    ("go", seq),
                    s0,
                    s1,
                    (
                        "say",
                        "tellraw @a {text:\"x\",click_event:{action:\"run_command\",command:\"/function t:lay\"}}",
                    ),
                ],
                vec!["go"],
                false,
            ),
            (
                "named by a macro",
                vec![("go", seq), s0, s1, ("any", "$function t:l$(n)")],
                vec!["go"],
                false,
            ),
            (
                "its schedule cleared somewhere",
                vec![
                    ("go", "schedule function t:s0 4t\nschedule function t:s1 8t"),
                    s0,
                    s1,
                    ("stop", "schedule clear t:s0"),
                ],
                vec!["go"],
                false,
            ),
            ("entered by nothing", vec![], vec![], false),
            (
                "entered through itself",
                vec![("go", "function t:lay\nschedule function t:go 4t")],
                vec![],
                false,
            ),
        ] {
            assert_eq!(taken(&fns, &outside), want, "{says}");
        }
    }

    /// A name is read whole, past what stands before it, and as a prefix where
    /// a macro ends it.
    #[test]
    fn a_function_named_in_another_file_is_found() {
        let files: BTreeMap<String, Vec<u8>> = [
            (
                "datapack/data/t/advancement/a.json",
                "{\"function\": \"t:take\"}",
            ),
            (
                "datapack/data/t/tags/function/b.json",
                "{\"values\":[\"nott:lay\",\"t:lays\"]}",
            ),
            ("datapack/data/t/function/lay.mcfunction", "function t:lay"),
            ("creator/x.json", "t:lay"),
        ]
        .into_iter()
        .map(|(f, b)| (f.to_string(), b.as_bytes().to_vec()))
        .collect();
        let got = named_outside("t", ["take", "lay"], &files);
        assert_eq!(got, BTreeSet::from(["take".to_string()]));
        assert_eq!(
            names_in("t", "$function t:l$(n)"),
            [Named::From("l".into())]
        );
    }
}
