//! A generated PackTest template hands back the world it found: the blocks its
//! drive may have written are laid as the load lays them, and nothing its drive
//! scheduled is left to run.
//!
//! Every template of a suite runs on one server and one world, in an order the
//! compiler does not choose, and solo batches (`crate::compiler::solo`) share
//! that world too. Scores are owned by the template that reads them
//! (`crate::compiler::batchstate`); a block is not a score. A campaign's own
//! effects rewrite the world — a case turns into a sea lantern when its
//! objective completes, a town is laid in ruins half a minute after a trigger
//! fires — so a template that drives such an effect would leave a world in
//! which a sibling that runs after it reads the effect's block, and the same
//! bytes would give a red or a green by order alone.
//!
//! Three rules, all read off the finished tree so
//! they reach templates not yet written:
//!
//! - **What was written.** Per function of play that writes blocks, the suite
//!   ships `pt_back/<function>`, which lays the load's block at every cell the
//!   function writes ([`lay_back`]). A template ends with one call per such
//!   function it may have run: every one it dispatches in its own tick, and,
//!   where the template `await`s and so lets the server tick, every one
//!   reached through `schedule` and through the root `tick` too. A
//!   pressable's cell a template's own lines write is laid back from
//!   [`crate::compiler::pressable::props`], the list `setup_finish` lays.
//! - **What was left standing.** A drive leaves more than blocks: a write on
//!   the schedule, the engine's and the content's marks (a scene live, a
//!   trigger that has fired, a count), a body it summoned. A template that may
//!   leave any of them ends with `pt_quiet` ([`quiet`]), which makes all of
//!   them what the load makes them: every function play schedules is cleared,
//!   every named score a function of play writes is forgotten, or set as the
//!   load sets it, and every body only play summons is gone. The clocks the
//!   load itself starts keep running.
//! - **What it did to the load's own bodies.** A drive kills a villager, walks
//!   one off, seats a pig. A template that may touch one ends with `pt_bodies`:
//!   the load's bodies are killed and given again by the function that gives
//!   them.
//!
//! What stays, and why no sibling meets it: the party's scores and a body's own
//! scores and tags (each template establishes the first, and the body goes with
//! its test), a bossbar, a biome, the time, the storage a macro is called from
//! (written by the same function that reads it).
//!
//! A template that lets the server tick runs in a batch of its own
//! (`crate::compiler::solo`), so no sibling's leftovers run in its ticks and
//! its `pt_quiet` stops nobody else's drive. Everything is appended last, after
//! every assertion and every `await`, so the template's own reading is
//! untouched; a template that fails stops before it, and only the templates
//! after a red one can meet its leftovers.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use crate::compiler::batchstate::dispatch_target;

/// The directory of the functions that lay the load back.
const BACK_DIR: &str = "pt_back";

/// The function that leaves nothing of play scheduled.
pub const QUIET_FN: &str = "pt_quiet";

/// The remark that opens each part of a hand-back, in the order the parts
/// stand in a template: the marks and bodies play left, the load's bodies, the
/// blocks. A template's own lines end before the first of them.
pub const REMARKS: [&str; 3] = [
    "# What this template's drive left, but blocks, as the load leaves it.",
    "# The load's bodies this template's drive may have touched, given again.",
    "# The world this template's drive may have written, laid back.",
];

/// The function that gives the load's bodies again.
const BODIES_FN: &str = "pt_bodies";

/// Whether a function of the suite is one a template hands its world back by.
/// It runs after every assertion, so it decides none, and it is thousands of
/// lines long: a reading of what decides a template's outcome leaves it out.
pub fn hands_back(function: &str) -> bool {
    function == QUIET_FN
        || function == BODIES_FN
        || function
            .strip_prefix(BACK_DIR)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// How many templates were examined, and what each hands back.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HandbackBinding {
    /// Generated PackTest templates examined.
    pub templates: usize,
    /// Pressable cells in the world.
    pub cells: usize,
    /// Functions of play whose writes the suite can lay back.
    pub writers: usize,
    /// What `pt_quiet` does.
    pub quiet: Quiet,
    /// `(template, pressables laid back, functions laid back)` per template
    /// that may have written the world.
    pub handed: Vec<(String, usize, usize)>,
    /// Bodies the load gives, which `pt_bodies` gives again.
    pub given: usize,
    /// The templates that end with `pt_bodies`.
    pub bodied: Vec<String>,
    /// The templates that end with `pt_quiet`.
    pub quieted: Vec<String>,
}

impl HandbackBinding {
    /// The record written to `validation/packtest-handback.json`.
    pub fn to_json(&self) -> Value {
        json!({
            "templates": self.templates,
            "pressable_cells": self.cells,
            "writers": self.writers,
            "quiet": {
                "scheduled": self.quiet.scheduled,
                "marks_forgotten": self.quiet.forgotten,
                "marks_reloaded": self.quiet.reloaded,
                "marks_kept": self.quiet.kept,
                "bodies": self.quiet.bodies,
                "body_kills": self.quiet.kills,
                "bodies_the_load_gives_too": self.quiet.shared,
            },
            "handing_back": self.handed.len(),
            "handed": self.handed.iter().map(|(t, n, f)| json!({"template": t, "cells": n, "functions": f})).collect::<Vec<_>>(),
            "quieted": self.quieted,
            "bodies_given_again": self.given,
            "bodied": self.bodied,
        })
    }

    /// The build line.
    pub fn line(&self) -> String {
        format!(
            "packtest hand-back binding: {} of {} template(s) may write the world ({} pressable cell(s), {} function(s) of play that write blocks) and lay it back when they end; {} end with the load's state: none of {} function(s) left scheduled, {} mark(s) of play forgotten, {} set as the load sets them and {} kept, {} kind(s) of body only play summons gone; {} may touch one of the load's {} body(ies) and end with them given again",
            self.handed.len(),
            self.templates,
            self.cells,
            self.writers,
            self.quieted.len(),
            self.quiet.scheduled,
            self.quiet.forgotten,
            self.quiet.reloaded,
            self.quiet.kept.len(),
            self.quiet.bodies,
            self.bodied.len(),
            self.given
        )
    }
}

/// The command a line runs, and the `execute` chain in front of it; `None` for
/// a comment.
fn command(line: &str) -> Option<(&str, &str)> {
    let line = line.trim();
    if line.starts_with('#') {
        return None;
    }
    Some(match line.rfind(" run ") {
        Some(i) if line.starts_with("execute ") => (&line[..i], &line[i + " run ".len()..]),
        _ => ("", line),
    })
}

/// The cells a line writes with `setblock` or `fill`, at absolute coordinates
/// or relative to the absolute place an `execute positioned` puts it at; any
/// other place is one this cannot name.
fn written_cells(line: &str) -> Option<([i32; 3], [i32; 3])> {
    let (chain, payload) = command(line)?;
    let toks: Vec<&str> = payload.split_whitespace().collect();
    let n = match toks.first().copied() {
        Some("setblock") => 3,
        Some("fill") => 6,
        _ => return None,
    };
    let chain: Vec<&str> = chain.split_whitespace().collect();
    let origin: Option<Vec<i32>> = chain
        .iter()
        .rposition(|w| *w == "positioned")
        .and_then(|i| chain.get(i + 1..i + 4))
        .and_then(|p| {
            p.iter()
                .map(|t| t.parse::<f64>().ok().map(|v| v.floor() as i32))
                .collect()
        });
    let cell = |i: usize, t: &str| -> Option<i32> {
        match t.strip_prefix('~') {
            None => t.parse().ok(),
            Some("") => Some(origin.as_ref()?[i]),
            Some(d) => Some(origin.as_ref()?[i] + d.parse::<i32>().ok()?),
        }
    };
    let v: Vec<i32> = toks
        .get(1..=n)?
        .iter()
        .enumerate()
        .map(|(i, t)| cell(i % 3, t))
        .collect::<Option<_>>()?;
    if n == 3 {
        let c = [v[0], v[1], v[2]];
        Some((c, c))
    } else {
        Some((
            [v[0].min(v[3]), v[1].min(v[4]), v[2].min(v[5])],
            [v[0].max(v[3]), v[1].max(v[4]), v[2].max(v[5])],
        ))
    }
}

/// **The lines that lay the load back over what each function of play
/// writes**, by the function's name: a `setblock`, or a `fill` along x, per run
/// of one block, `strict`, so no neighbour is updated and nothing drops while
/// the cells are half laid. `load` is the functions the load runs, whose writes
/// are the load, and `at` the block it leaves at a cell.
pub fn lay_back(
    functions: &BTreeMap<String, String>,
    load: &[String],
    at: &dyn Fn([i32; 3]) -> &'static str,
) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (name, body) in functions {
        if load.contains(name) {
            continue;
        }
        // `[y, z, x]`, so a run along x is a run of the set.
        let cells: BTreeSet<[i32; 3]> = body
            .lines()
            .filter_map(written_cells)
            .flat_map(|(lo, hi)| crate::compiler::assembled::region_cells(lo, hi))
            .map(|[x, y, z]| [y, z, x])
            .collect();
        // Each run: its first cell, its last x, its block.
        let mut runs: Vec<([i32; 3], i32, &'static str)> = Vec::new();
        for c in cells {
            let block = at([c[2], c[0], c[1]]);
            match runs.last_mut() {
                Some((from, to, b)) if *b == block && from[..2] == c[..2] && *to + 1 == c[2] => {
                    *to = c[2];
                }
                _ => runs.push((c, c[2], block)),
            }
        }
        let text: String = runs
            .into_iter()
            .map(|([y, z, x], to, block)| {
                if x == to {
                    format!("setblock {x} {y} {z} {block} strict\n")
                } else {
                    format!("fill {x} {y} {z} {to} {y} {z} {block} strict\n")
                }
            })
            .collect();
        if !text.is_empty() {
            out.insert(name.clone(), text);
        }
    }
    out
}

/// Every function of the tree by its bare name: the player's pack, the
/// creator's and the suite's.
pub fn functions(ns: &str, out: &BTreeMap<String, Vec<u8>>) -> BTreeMap<String, String> {
    ["datapack", "creator-datapack", "packtest-datapack"]
        .iter()
        .flat_map(|pack| files(out, &format!("{pack}/data/{ns}/function/")))
        .collect()
}

/// The `.mcfunction` files under `prefix`, by the rest of their path.
fn files(out: &BTreeMap<String, Vec<u8>>, prefix: &str) -> BTreeMap<String, String> {
    out.iter()
        .filter_map(|(p, b)| {
            let name = p.strip_prefix(prefix)?.strip_suffix(".mcfunction")?;
            Some((name.to_string(), std::str::from_utf8(b).ok()?.to_string()))
        })
        .collect()
}

/// The function a line puts on the schedule.
fn scheduled(ns: &str, line: &str) -> Option<String> {
    let (_, payload) = command(line)?;
    payload
        .starts_with("schedule function ")
        .then(|| dispatch_target(ns, payload))
        .flatten()
}

/// The functions a body dispatches; the scheduled ones only where `later`.
fn calls(ns: &str, body: &str, later: bool) -> Vec<String> {
    body.lines()
        .filter(|l| later || scheduled(ns, l).is_none())
        .filter_map(|l| dispatch_target(ns, l))
        .collect()
}

/// Every function `roots` reach, themselves included; through `schedule` too
/// where `later`.
fn reached(
    ns: &str,
    fns: &BTreeMap<String, String>,
    mut roots: Vec<String>,
    later: bool,
) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    while let Some(f) = roots.pop() {
        let Some(b) = fns.get(&f) else { continue };
        if seen.insert(f) {
            roots.extend(calls(ns, b, later));
        }
    }
    seen
}

/// The mark a line writes, `(holder, objective)`: a score of a name, the
/// engine's or the campaign's, set by a verb or by an `execute store`. The
/// party's own is each template's to establish (`crate::compiler::batchstate`),
/// and a selector's goes with its body.
fn marks_of(line: &str) -> Vec<(&str, &str)> {
    let line = line.trim().trim_start_matches('$');
    let Some((chain, payload)) = command(line) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    if let Some(rest) = payload.strip_prefix("scoreboard players ") {
        let mut t = rest.split_whitespace();
        if let (Some("set" | "add" | "remove" | "reset" | "operation"), Some(h), Some(o)) =
            (t.next(), t.next(), t.next())
        {
            found.push((h, o));
        }
    }
    let words: Vec<&str> = chain.split_whitespace().collect();
    for w in words.windows(5) {
        if let ["store", "result" | "success", "score", h, o] = w {
            found.push((h, o));
        }
    }
    found.retain(|(h, _)| {
        !h.starts_with(['@', '*']) && !h.contains("$(") && *h != crate::compiler::plan::PARTY
    });
    found
}

/// Every mark a body writes.
fn marks(body: &str) -> BTreeSet<(&str, &str)> {
    body.lines().flat_map(marks_of).collect()
}

/// How a line writes the mark: the verb and the value, or `store`.
fn write_of<'a>(line: &'a str, mark: (&str, &str)) -> Option<(&'a str, &'a str)> {
    if !marks_of(line).contains(&mark) {
        return None;
    }
    if command(line)?.0.contains(" store ") {
        return Some(("store", ""));
    }
    let mut t = command(line)?
        .1
        .strip_prefix("scoreboard players ")?
        .split_whitespace();
    let verb = t.next()?;
    Some((verb, t.nth(2).unwrap_or_default()))
}

/// The tags of each body a function summons, a passenger's apart from its
/// vehicle's: one set per `Tags` list.
fn bodies(body: &str) -> Vec<BTreeSet<&str>> {
    body.lines()
        .filter(|l| command(l).is_some_and(|(_, p)| p.starts_with("summon ")))
        .flat_map(|l| l.split("Tags:[").skip(1))
        .filter_map(|rest| rest.split_once(']'))
        .map(|(list, _)| {
            list.split(',')
                .map(|t| t.trim().trim_matches('"'))
                .filter(|t| !t.is_empty())
                .collect()
        })
        .collect()
}

/// What `pt_quiet` does, counted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Quiet {
    /// Functions of play it clears from the schedule.
    pub scheduled: usize,
    /// Marks of play it forgets, the load writing none of them.
    pub forgotten: usize,
    /// Marks of play it sets to the one value the load gives them.
    pub reloaded: usize,
    /// Marks the load writes in a way no one line repeats, `holder objective`:
    /// they stay as play leaves them.
    pub kept: Vec<String>,
    /// Bodies play summons and the load does not, by their `Tags` lists.
    pub bodies: usize,
    /// The selections that kill them.
    pub kills: usize,
    /// `Tags` lists the load gives a body too, which stay.
    pub shared: usize,
}

/// `pt_quiet`: the state the load leaves, but for the blocks. Every function
/// play schedules is cleared; every mark a function of play writes is what the
/// load makes it, which is nothing where the load writes none; every body only
/// play summons is gone. A mark left standing decides a sibling: a cutscene is
/// refused while its run mark stands, a trigger that has fired fires no more.
/// The clocks the load starts keep running.
fn quiet(ns: &str, fns: &BTreeMap<String, String>) -> (String, Quiet) {
    let load = reached(
        ns,
        fns,
        ["load", "setup", "setup_finish", "place_all", "place_verify"]
            .map(str::to_string)
            .to_vec(),
        false,
    );
    let on_schedule = |of: &mut dyn Iterator<Item = &String>| -> BTreeSet<String> {
        of.flat_map(|f| fns[f].lines().filter_map(|l| scheduled(ns, l)))
            .collect()
    };
    let started = on_schedule(&mut load.iter());
    let clear: BTreeSet<String> = on_schedule(&mut fns.keys().filter(|f| !load.contains(*f)))
        .into_iter()
        .filter(|f| !started.contains(f) && !load.contains(f))
        .collect();
    let play = || {
        fns.iter()
            .filter(|(f, _)| !load.contains(*f))
            .map(|(_, b)| b)
    };
    let mut q = Quiet {
        scheduled: clear.len(),
        ..Quiet::default()
    };
    let mut text = String::new();
    for f in &clear {
        text.push_str(&format!("schedule clear {ns}:{f}\n"));
    }
    // The marks. A score a line gives 0 more of is 0 where it was not.
    let loaded: BTreeSet<(&str, &str)> = load.iter().flat_map(|f| marks(&fns[f])).collect();
    for mark in play().flat_map(|b| marks(b)).collect::<BTreeSet<_>>() {
        let (holder, objective) = mark;
        if !loaded.contains(&mark) {
            text.push_str(&format!("scoreboard players reset {holder} {objective}\n"));
            q.forgotten += 1;
            continue;
        }
        let writes: BTreeSet<(&str, &str)> = load
            .iter()
            .flat_map(|f| fns[f].lines().filter_map(|l| write_of(l, mark)))
            .collect();
        let one = writes.iter().next().filter(|_| writes.len() == 1);
        match one {
            Some(("set", v)) | Some(("add", v @ "0")) => {
                text.push_str(&format!(
                    "scoreboard players set {holder} {objective} {v}\n"
                ));
                q.reloaded += 1;
            }
            _ => q.kept.push(format!("{holder} {objective}")),
        }
    }
    // The bodies, by the fewest tags that reach them all; a clock the load
    // starts summons as the load does.
    let clocks = reached(ns, fns, started.into_iter().collect(), false);
    let stays: BTreeSet<&str> = load
        .iter()
        .chain(&clocks)
        .flat_map(|f| bodies(&fns[f]))
        .flatten()
        .collect();
    let mut left: Vec<BTreeSet<&str>> = Vec::new();
    for mut tags in play().flat_map(|b| bodies(b)) {
        tags.retain(|t| !stays.contains(t) && !t.contains("$("));
        if tags.is_empty() {
            q.shared += 1;
        } else if !left.contains(&tags) {
            left.push(tags);
        }
    }
    q.bodies = left.len();
    for tag in cover(left) {
        text.push_str(&format!("kill @e[type=!minecraft:player,tag={tag}]\n"));
        q.kills += 1;
    }
    (text, q)
}

/// The tags that select every one of the bodies, the widest first.
fn cover(mut left: Vec<BTreeSet<&str>>) -> Vec<&str> {
    let mut found = Vec::new();
    while !left.is_empty() {
        let mut reach: BTreeMap<&str, usize> = BTreeMap::new();
        for t in left.iter().flatten() {
            *reach.entry(t).or_default() += 1;
        }
        let most = reach.values().copied().max().unwrap_or_default();
        let Some(tag) = reach.iter().find(|(_, n)| **n == most).map(|(t, _)| *t) else {
            break;
        };
        found.push(tag);
        left.retain(|b| !b.contains(tag));
    }
    found
}

/// `pt_bodies`: the bodies the load gives, given again. Each is killed by its
/// tags, and `setup_finish`, which gives them, runs again. Returns the text,
/// how many bodies it is, and their tags; `None` where the load gives none.
fn bodies_again(
    ns: &str,
    fns: &BTreeMap<String, String>,
) -> Option<(String, usize, BTreeSet<String>)> {
    let given: Vec<BTreeSet<&str>> = reached(ns, fns, vec!["setup_finish".to_string()], false)
        .iter()
        .flat_map(|f| bodies(&fns[f]))
        .filter(|tags| !tags.is_empty())
        .collect();
    let n = given.len();
    let tags = given.iter().flatten().map(|t| t.to_string()).collect();
    let mut text: String = cover(given)
        .into_iter()
        .map(|t| format!("kill @e[type=!minecraft:player,tag={t}]\n"))
        .collect();
    text.push_str(&format!("function {ns}:setup_finish\n"));
    (n > 0).then_some((text, n, tags))
}

/// Whether a line does something to a body that carries one of the tags: it
/// kills, moves, turns, tags, seats, strikes or rewrites it, or runs a function
/// as it.
fn touches(line: &str, tags: &BTreeSet<String>) -> bool {
    const VERBS: [&str; 13] = [
        "kill",
        "tp",
        "teleport",
        "rotate",
        "tag",
        "data",
        "ride",
        "effect",
        "damage",
        "item",
        "attribute",
        "team",
        "function",
    ];
    command(line.trim_start_matches('$')).is_some_and(|(_, p)| {
        p.split_whitespace()
            .next()
            .is_some_and(|v| VERBS.contains(&v))
    }) && line
        .split("tag=")
        .skip(1)
        .filter_map(|r| r.split([',', ']']).next())
        .any(|t| tags.contains(t))
}

/// Of `asked`, each `(function, cell)` whose function writes the cell, itself
/// or through a function it dispatches, `schedule` included.
pub fn writers(
    ns: &str,
    out: &BTreeMap<String, Vec<u8>>,
    asked: &[(String, [i32; 3])],
) -> BTreeSet<(String, [i32; 3])> {
    if asked.is_empty() {
        return BTreeSet::new();
    }
    let fns = functions(ns, out);
    asked
        .iter()
        .filter(|(f, cell)| {
            reached(ns, &fns, vec![f.clone()], true)
                .iter()
                .flat_map(|g| fns[g].lines().filter_map(written_cells))
                .any(|b| holds(&b, *cell))
        })
        .cloned()
        .collect()
}

/// Whether the inclusive box holds the cell.
fn holds((lo, hi): &([i32; 3], [i32; 3]), c: [i32; 3]) -> bool {
    (0..3).all(|i| lo[i] <= c[i] && c[i] <= hi[i])
}

/// Make each template hand back what its drive may have left (the module
/// header), in place, and return the binding. `back` is what [`lay_back`]
/// made.
pub fn hand_back(
    ns: &str,
    props: &[crate::compiler::light::Placement],
    back: &BTreeMap<String, String>,
    out: &mut BTreeMap<String, Vec<u8>>,
) -> HandbackBinding {
    let fns = functions(ns, out);
    let test_prefix = format!("packtest-datapack/data/{ns}/test/");
    let fn_prefix = format!("packtest-datapack/data/{ns}/function/");
    let templates = files(out, &test_prefix);
    let (quiet, does) = quiet(ns, &fns);
    let again = bodies_again(ns, &fns);
    let mut binding = HandbackBinding {
        given: again.as_ref().map_or(0, |(_, n, _)| *n),
        templates: templates.len(),
        cells: props.len(),
        writers: back.len(),
        quiet: does,
        ..HandbackBinding::default()
    };
    let moves = |b: &str| {
        b.lines().any(|l| scheduled(ns, l).is_some())
            || !marks(b).is_empty()
            || !bodies(b).is_empty()
    };
    let mut used: BTreeSet<&String> = BTreeSet::new();
    for (name, body) in &templates {
        let waits = body.lines().any(|l| l.trim_start().starts_with("await "));
        let mut roots = calls(ns, body, waits);
        if waits {
            roots.push("tick".to_string());
        }
        let run = reached(ns, &fns, roots, waits);
        // What the template's own lines write, and what a function of its
        // drive writes that no lines lay back.
        let own: Vec<([i32; 3], [i32; 3])> = body
            .lines()
            .chain(
                run.iter()
                    .filter(|f| !back.contains_key(*f))
                    .flat_map(|f| fns[f].lines()),
            )
            .filter_map(written_cells)
            .collect();
        let pressed: Vec<&crate::compiler::light::Placement> = props
            .iter()
            .filter(|p| own.iter().any(|b| holds(b, p.pos)))
            .collect();
        let laid: Vec<&String> = back.keys().filter(|f| run.contains(*f)).collect();
        let quiets = waits || moves(body) || run.iter().any(|f| moves(&fns[f]));
        let bodied = again.as_ref().is_some_and(|(_, _, tags)| {
            body.lines()
                .chain(run.iter().flat_map(|f| fns[f].lines()))
                .any(|l| touches(l, tags))
        });
        if pressed.is_empty() && laid.is_empty() && !quiets && !bodied {
            continue;
        }
        let mut text = body.clone();
        if !text.ends_with('\n') {
            text.push('\n');
        }
        if quiets {
            text.push_str(&format!("{}\nfunction {ns}:{QUIET_FN}\n", REMARKS[0]));
            binding.quieted.push(name.clone());
        }
        if bodied {
            text.push_str(&format!("{}\nfunction {ns}:{BODIES_FN}\n", REMARKS[1]));
            binding.bodied.push(name.clone());
        }
        if !pressed.is_empty() || !laid.is_empty() {
            text.push_str(&format!("{}\n", REMARKS[2]));
            for f in &laid {
                text.push_str(&format!("function {ns}:{BACK_DIR}/{f}\n"));
            }
            for p in &pressed {
                let [x, y, z] = p.pos;
                text.push_str(&format!("setblock {x} {y} {z} {}\n", p.block));
            }
            binding
                .handed
                .push((name.clone(), pressed.len(), laid.len()));
            used.extend(laid);
        }
        out.insert(format!("{test_prefix}{name}.mcfunction"), text.into_bytes());
    }
    for f in used {
        out.insert(
            format!("{fn_prefix}{BACK_DIR}/{f}.mcfunction"),
            back[f].clone().into_bytes(),
        );
    }
    if let Some((text, _, _)) = again.filter(|_| !binding.bodied.is_empty()) {
        out.insert(
            format!("{fn_prefix}{BODIES_FN}.mcfunction"),
            text.into_bytes(),
        );
    }
    if !binding.quieted.is_empty() {
        out.insert(
            format!("{fn_prefix}{QUIET_FN}.mcfunction"),
            quiet.into_bytes(),
        );
    }
    binding
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(entries: &[(&str, &str)]) -> BTreeMap<String, Vec<u8>> {
        entries
            .iter()
            .map(|(p, b)| (p.to_string(), b.as_bytes().to_vec()))
            .collect()
    }

    #[test]
    fn a_template_whose_drive_writes_a_pressable_lays_it_back_and_no_other_does() {
        let props = vec![crate::compiler::light::Placement {
            pos: [15, 67, 9],
            block: "minecraft:stone_button[face=floor,facing=north]".to_string(),
        }];
        let mut out = tree(&[
            (
                "datapack/data/n/function/complete.mcfunction",
                "execute if score #p dw.f matches 1 run setblock 15 67 9 minecraft:sea_lantern\n",
            ),
            (
                "datapack/data/n/function/tick.mcfunction",
                "execute as @a[scores={dw.i=1..}] run function n:complete\n",
            ),
            (
                "packtest-datapack/data/n/test/completes.mcfunction",
                "#> completes\n# @dummy\nfunction n:complete\n",
            ),
            (
                "packtest-datapack/data/n/test/waits.mcfunction",
                "#> waits\n# @dummy\nawait score #p dw.sys matches 1\n",
            ),
            (
                "packtest-datapack/data/n/test/reads.mcfunction",
                "#> reads\n# @dummy\nassert block 15 67 9 minecraft:stone_button\n",
            ),
        ]);
        let b = hand_back("n", &props, &BTreeMap::new(), &mut out);
        assert_eq!(b.templates, 3);
        assert_eq!(
            b.handed,
            vec![("completes".to_string(), 1, 0), ("waits".to_string(), 1, 0)]
        );
        assert!(
            std::str::from_utf8(&out["packtest-datapack/data/n/test/completes.mcfunction"])
                .unwrap()
                .ends_with("setblock 15 67 9 minecraft:stone_button[face=floor,facing=north]\n")
        );
        assert_eq!(
            std::str::from_utf8(&out["packtest-datapack/data/n/test/reads.mcfunction"]).unwrap(),
            "#> reads\n# @dummy\nassert block 15 67 9 minecraft:stone_button\n"
        );
    }

    #[test]
    fn a_fill_over_the_cell_counts_and_a_relative_write_names_nothing() {
        assert_eq!(
            written_cells("fill 10 60 5 20 70 15 minecraft:air"),
            Some(([10, 60, 5], [20, 70, 15]))
        );
        assert_eq!(written_cells("setblock ~ ~1 ~ minecraft:stone"), None);
        assert_eq!(
            written_cells("execute positioned 10 60 5 run fill ~-1 ~ ~2 ~3 ~1 ~2 minecraft:air"),
            Some(([9, 60, 7], [13, 61, 7]))
        );
        assert_eq!(written_cells("# setblock 1 2 3 minecraft:stone"), None);
    }

    /// A story step sends a villager of the load away and a sibling reads it:
    /// the template that drives the step ends with the load's bodies given
    /// again, and the one that only reads ends as it is.
    #[test]
    fn a_villager_sent_away_stands_for_the_next_template() {
        let mut out = tree(&[
            (
                "datapack/data/n/function/setup_finish.mcfunction",
                "summon minecraft:villager 1 60 1 {Tags:[\"dw_npc\",\"dw_npc_a\"]}\n\
                 summon minecraft:villager 3 60 1 {Tags:[\"dw_npc\",\"dw_npc_b\"]}\n\
                 execute unless entity @e[tag=dw_i_box] run summon minecraft:interaction 5 60 1 {Tags:[\"dw_i_box\"]}\n",
            ),
            (
                "datapack/data/n/function/leave.mcfunction",
                "execute as @e[tag=dw_npc_a,tag=dw_npc] at @s run tp @s ~ -128 ~\n",
            ),
            (
                "datapack/data/n/function/step.mcfunction",
                "function n:leave\n",
            ),
            (
                "datapack/data/n/function/count.mcfunction",
                "execute if entity @e[tag=!dw_npc_a,tag=dw_npc_c] run kill @s\n",
            ),
            (
                "packtest-datapack/data/n/test/drives.mcfunction",
                "#> drives\n# @dummy\nfunction n:step\n",
            ),
            (
                "packtest-datapack/data/n/test/reads.mcfunction",
                "#> reads\n# @dummy\nfunction n:count\nassert entity @e[tag=dw_npc_a]\n",
            ),
        ]);
        let b = hand_back("n", &[], &BTreeMap::new(), &mut out);
        assert_eq!((b.given, &b.bodied), (3, &vec!["drives".to_string()]));
        let read = |p: &str| std::str::from_utf8(&out[p]).unwrap().to_string();
        assert!(
            read("packtest-datapack/data/n/test/drives.mcfunction")
                .ends_with("function n:pt_bodies\n")
        );
        assert!(
            read("packtest-datapack/data/n/test/reads.mcfunction")
                .ends_with("assert entity @e[tag=dw_npc_a]\n")
        );
        assert_eq!(
            read("packtest-datapack/data/n/function/pt_bodies.mcfunction"),
            "kill @e[type=!minecraft:player,tag=dw_npc]\n\
             kill @e[type=!minecraft:player,tag=dw_i_box]\nfunction n:setup_finish\n"
        );
    }

    /// A trigger's sequence lays a ruin twenty ticks on, over a block a sibling
    /// reads: the template that fires it ends with the sequence off the
    /// schedule, and the one that lets the ticks pass lays the load back.
    #[test]
    fn a_scheduled_ruin_outlives_no_template() {
        let mut out = tree(&[
            (
                "datapack/data/n/function/setup.mcfunction",
                "scoreboard players set #placed dw.sys 0\n\
                 scoreboard players set #asked dw.sys 0\nscoreboard players set #asked dw.sys 1\n\
                 summon minecraft:marker ~ ~ ~ {Tags:[\"keeper\"]}\n",
            ),
            (
                "datapack/data/n/function/setup_finish.mcfunction",
                "setblock 1 60 1 minecraft:lantern\nschedule function n:clock 10t\n",
            ),
            (
                "datapack/data/n/function/clock.mcfunction",
                "schedule function n:clock 10t\n",
            ),
            (
                "datapack/data/n/function/fire.mcfunction",
                "scoreboard players set #run dw.sys 1\nschedule function n:ruin 20t\n\
                 execute store result score #hp dw.sys run data get entity @s Health\n\
                 summon minecraft:marker ~ ~ ~ {Tags:[\"seat\",\"dust\"],Passengers:[{id:\"minecraft:pig\",Tags:[\"rider\",\"dust\"]}]}\n\
                 summon minecraft:marker ~ ~ ~ {Tags:[\"keeper\"]}\n",
            ),
            (
                "datapack/data/n/function/ruin.mcfunction",
                "fill 0 60 1 3 60 1 minecraft:dead_bush\nfunction n:ruined\n",
            ),
            (
                "datapack/data/n/function/ruined.mcfunction",
                "scoreboard players set #run dw.sys 0\nscoreboard players add falls town 1\n\
                 scoreboard players set #party dw.f_fallen 1\nscoreboard players set #placed dw.sys 1\n\
                 scoreboard players add #asked dw.sys 1\nscoreboard players add @s town 1\n",
            ),
            (
                "packtest-datapack/data/n/test/fires.mcfunction",
                "#> fires\n# @dummy\nfunction n:fire\nassert score #run dw.sys matches 1\n",
            ),
            (
                "packtest-datapack/data/n/test/waits.mcfunction",
                "#> waits\n# @dummy\nfunction n:fire\nawait score #run dw.sys matches 0\n",
            ),
            (
                "datapack/data/n/function/spend.mcfunction",
                "scoreboard players set #spent dw.sys 1\n",
            ),
            (
                "packtest-datapack/data/n/test/spends.mcfunction",
                "#> spends\n# @dummy\nfunction n:spend\n",
            ),
            (
                "packtest-datapack/data/n/test/reads.mcfunction",
                "#> reads\n# @dummy\nassert score #party dw.f_fallen matches 0\n",
            ),
        ]);
        let load = ["setup".to_string(), "setup_finish".to_string()];
        let back = lay_back(&functions("n", &out), &load, &|c| {
            if c == [1, 60, 1] {
                "minecraft:lantern"
            } else {
                "minecraft:air"
            }
        });
        assert_eq!(
            back["ruin"],
            "setblock 0 60 1 minecraft:air strict\n\
             setblock 1 60 1 minecraft:lantern strict\n\
             fill 2 60 1 3 60 1 minecraft:air strict\n"
        );
        assert_eq!(back.len(), 1, "the load's own writes are the load");
        let b = hand_back("n", &[], &back, &mut out);
        assert_eq!(b.quieted, ["fires", "spends", "waits"].map(str::to_string));
        assert_eq!(b.handed, vec![("waits".to_string(), 0, 1)]);
        let read = |p: &str| std::str::from_utf8(&out[p]).unwrap().to_string();
        assert!(
            read("packtest-datapack/data/n/test/fires.mcfunction")
                .ends_with("function n:pt_quiet\n"),
            "the ruin lands after the template that fired it"
        );
        assert!(
            read("packtest-datapack/data/n/test/waits.mcfunction").ends_with(
                "function n:pt_quiet\n\
                 # The world this template's drive may have written, laid back.\n\
                 function n:pt_back/ruin\n"
            ),
            "the ruin the template let land stands after it"
        );
        assert_eq!(
            read("packtest-datapack/data/n/function/pt_quiet.mcfunction"),
            "schedule clear n:ruin\nscoreboard players reset #hp dw.sys\n\
             scoreboard players set #placed dw.sys 0\nscoreboard players reset #run dw.sys\n\
             scoreboard players reset #spent dw.sys\nscoreboard players reset falls town\n\
             kill @e[type=!minecraft:player,tag=dust]\n",
            "the clock the load starts keeps running, every mark and body is the load's"
        );
        assert_eq!(
            b.quiet,
            Quiet {
                scheduled: 1,
                forgotten: 4,
                reloaded: 1,
                kept: vec!["#asked dw.sys".to_string()],
                bodies: 2,
                kills: 1,
                shared: 1,
            }
        );
    }
}
