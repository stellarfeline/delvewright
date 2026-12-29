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
//! Two leftovers, and one rule for each, both read off the finished tree so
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
//! - **What was scheduled.** A drive that calls `schedule` leaves a write to
//!   come after the template has ended. A template whose drive reaches a
//!   `schedule` ends with `pt_quiet`: every function play schedules is cleared,
//!   and the engine's own marks such a function had still to clear (a walk
//!   running, a scene live) are forgotten with it. The clocks the load itself
//!   starts keep running.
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
const QUIET_FN: &str = "pt_quiet";

/// How many templates were examined, and what each hands back.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HandbackBinding {
    /// Generated PackTest templates examined.
    pub templates: usize,
    /// Pressable cells in the world.
    pub cells: usize,
    /// Functions of play whose writes the suite can lay back.
    pub writers: usize,
    /// Functions of play that `pt_quiet` clears from the schedule.
    pub scheduled: usize,
    /// `(template, pressables laid back, functions laid back)` per template
    /// that may have written the world.
    pub handed: Vec<(String, usize, usize)>,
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
            "scheduled": self.scheduled,
            "handing_back": self.handed.len(),
            "handed": self.handed.iter().map(|(t, n, f)| json!({"template": t, "cells": n, "functions": f})).collect::<Vec<_>>(),
            "quieted": self.quieted,
        })
    }

    /// The build line.
    pub fn line(&self) -> String {
        format!(
            "packtest hand-back binding: {} of {} template(s) may write the world ({} pressable cell(s), {} function(s) of play that write blocks) and lay it back when they end; {} end with none of {} function(s) left scheduled",
            self.handed.len(),
            self.templates,
            self.cells,
            self.writers,
            self.quieted.len(),
            self.scheduled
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

/// The engine's own marks a body writes: `#<name>` on `dw.sys`.
fn marks(body: &str) -> BTreeSet<&str> {
    body.lines()
        .filter_map(|l| {
            let mut t = command(l)?
                .1
                .strip_prefix("scoreboard players ")?
                .split_whitespace();
            let verb = t.next()?;
            let holder = t.next()?;
            (matches!(verb, "set" | "add" | "remove" | "reset" | "operation")
                && holder.starts_with('#')
                && t.next() == Some("dw.sys"))
            .then_some(holder)
        })
        .collect()
}

/// `pt_quiet`: every function play schedules cleared, and every mark one of
/// them would have written forgotten, but the clocks the load starts and the
/// marks it writes. Returns the text and how many functions it clears.
fn quiet(ns: &str, fns: &BTreeMap<String, String>) -> (String, usize) {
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
    let of = |set: &BTreeSet<String>| -> BTreeSet<&str> {
        set.iter()
            .filter_map(|f| fns.get(f))
            .flat_map(|b| marks(b))
            .collect()
    };
    let mut forgotten = of(&clear);
    for kept in of(&load).into_iter().chain(of(&started)) {
        forgotten.remove(kept);
    }
    let mut text = String::new();
    for f in &clear {
        text.push_str(&format!("schedule clear {ns}:{f}\n"));
    }
    for m in forgotten {
        text.push_str(&format!("scoreboard players reset {m} dw.sys\n"));
    }
    (text, clear.len())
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
    let (quiet, cleared) = quiet(ns, &fns);
    let mut binding = HandbackBinding {
        templates: templates.len(),
        cells: props.len(),
        writers: back.len(),
        scheduled: cleared,
        ..HandbackBinding::default()
    };
    let schedules = |b: &str| b.lines().any(|l| scheduled(ns, l).is_some());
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
        let quiets = waits || schedules(body) || run.iter().any(|f| schedules(&fns[f]));
        if pressed.is_empty() && laid.is_empty() && !quiets {
            continue;
        }
        let mut text = body.clone();
        if !text.ends_with('\n') {
            text.push('\n');
        }
        if quiets {
            text.push_str("# Nothing this template's drive scheduled runs after it.\n");
            text.push_str(&format!("function {ns}:{QUIET_FN}\n"));
            binding.quieted.push(name.clone());
        }
        if !pressed.is_empty() || !laid.is_empty() {
            text.push_str("# The world this template's drive may have written, laid back.\n");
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

    /// A trigger's sequence lays a ruin twenty ticks on, over a block a sibling
    /// reads: the template that fires it ends with the sequence off the
    /// schedule, and the one that lets the ticks pass lays the load back.
    #[test]
    fn a_scheduled_ruin_outlives_no_template() {
        let mut out = tree(&[
            (
                "datapack/data/n/function/setup.mcfunction",
                "scoreboard players set #placed dw.sys 0\n",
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
                "scoreboard players set #run dw.sys 1\nschedule function n:ruin 20t\n",
            ),
            (
                "datapack/data/n/function/ruin.mcfunction",
                "scoreboard players set #run dw.sys 0\nfill 0 60 1 3 60 1 minecraft:dead_bush\n",
            ),
            (
                "packtest-datapack/data/n/test/fires.mcfunction",
                "#> fires\n# @dummy\nfunction n:fire\nassert score #run dw.sys matches 1\n",
            ),
            (
                "packtest-datapack/data/n/test/waits.mcfunction",
                "#> waits\n# @dummy\nfunction n:fire\nawait score #run dw.sys matches 0\n",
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
        assert_eq!(b.quieted, vec!["fires".to_string(), "waits".to_string()]);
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
            "schedule clear n:ruin\nscoreboard players reset #run dw.sys\n",
            "the clock the load starts keeps running"
        );
    }
}
