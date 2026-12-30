//! Walk supersession: one body, one live walk driver — for `move-npc` bodies
//! (`mv_tick_*`) and `move-actor` puppets (`ma_tick_*`) alike.
//!
//! A move compiles to a self-scheduling per-tick driver (`mv_tick_<npc>_<to>` /
//! `ma_tick_<actor>_<to>`) that teleports the body along a precomputed waypoint
//! polyline. The re-entry latch (`#mrun_<bare>` / `#arun_<bare>`) is keyed per
//! **(id, to, gate)** — it stops a walk from restarting itself, and nothing
//! else. Firing a SECOND move for the SAME body while an earlier leg still runs
//! therefore used to leave two drivers alive: both tp the same entity every tick, the
//! interleave garbles the path, and the leg with more remaining ticks writes the last
//! position — so the body parked at the FIRST leg's endpoint, not the last-fired one
//! (root-caused live on the island, 2026-08-06: a 408-tick beach→mouth walk overlapped
//! by a 21-tick walk to checkpoint-1 left the NPC at the mouth, 3.0 blocks off the
//! cast-ledger cell).
//!
//! The contract: **a later move for the same body supersedes any walk still running
//! for that body.** The superseded driver halts on its next tick and the new leg's tp
//! sequence runs alone from its own first waypoint. (Waypoints are precomputed from
//! the leg's planned start, so the new leg still snaps to its own first waypoint —
//! exactly what single-leg content already gets when a walk fires while its body
//! stands somewhere else.)
//!
//! These tests **execute the emitted commands**: a small interpreter for the mcfunction
//! subset the drivers use ([`Sim`]) runs the real start functions through the real
//! scheduler loop and reads the body's final position off the `tp` commands. Nothing
//! here asserts a spelling; the assertions are about where the body ends up.
//!
//! The one exception is the single-leg byte-identity pair
//! ([`a_single_walk_body_carries_no_supersession_machinery`],
//! [`a_single_leg_puppet_emits_byte_identical_functions`]): supersession machinery on
//! a body that cannot be superseded would change pre-existing campaigns' output, which
//! ADR-0006 forbids, so those two assert the exact bytes.

use crate::common;

use std::collections::BTreeMap;

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildOutput};
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::PrefabRegistry;
use delvewright_dsl::{Campaign, RawCampaign, parse_campaign};
use std::sync::LazyLock;

fn read_hw(name: &str) -> String {
    std::fs::read_to_string(common::hello_world_dir().join(name)).unwrap()
}

/// One `move-npc` for the keeper (the pre-existing single-walk shape).
static QUESTS_ONE_WALK: LazyLock<String> = LazyLock::new(|| {
    common::at_dsl_version(
        r#"{
  "dsl_version": "%dsl_version%",
  "campaign_id": "hello-world",
  "stage": "quests",
  "content": {
    "quests": [
      {
        "id": "quest/open-the-door",
        "trigger": { "type": "campaign-start" },
        "objectives": [
          { "type": "talk-to", "id": "obj/talk", "npc": "npc/keeper" },
          { "type": "reach-anchor", "id": "obj/exit", "anchor": "anchor/exit", "radius": 2,
            "after": ["obj/talk"] }
        ],
        "on_objective_complete": {
          "obj/talk": [
            { "type": "open-gate", "anchor": "anchor/door" },
            { "type": "move-npc", "npc": "npc/keeper", "to": { "anchor": "anchor/exit" } }
          ]
        },
        "on_complete": [ { "type": "campaign-complete" } ]
      }
    ]
  }
}"#,
    )
});

/// Two `move-npc` legs for the SAME body: a long one (keeper-stand → exit, 28
/// waypoint ticks) and a short one (exit → door, 21) — the island's overlap shape,
/// where the long leg outlives the short one and would win the tp race.
fn quests_two_walks() -> String {
    QUESTS_ONE_WALK.replacen(
        r#"{ "type": "move-npc", "npc": "npc/keeper", "to": { "anchor": "anchor/exit" } }"#,
        r#"{ "type": "move-npc", "npc": "npc/keeper", "to": { "anchor": "anchor/exit" } },
            { "type": "move-npc", "npc": "npc/keeper", "to": { "anchor": "anchor/door" } }"#,
        1,
    )
}

/// One `move-actor` leg for a puppet (the pre-existing single-leg shape).
static QUESTS_ONE_LEG: LazyLock<String> = LazyLock::new(|| {
    common::at_dsl_version(
        r#"{
  "dsl_version": "%dsl_version%",
  "campaign_id": "hello-world",
  "stage": "quests",
  "content": {
    "actors": [
      { "id": "actor/walker", "entity": "minecraft:villager", "anchor": "spawn" }
    ],
    "quests": [
      {
        "id": "quest/open-the-door",
        "trigger": { "type": "campaign-start" },
        "objectives": [
          { "type": "talk-to", "id": "obj/talk", "npc": "npc/keeper" },
          { "type": "reach-anchor", "id": "obj/exit", "anchor": "anchor/exit", "radius": 2,
            "after": ["obj/talk"] }
        ],
        "on_objective_complete": {
          "obj/talk": [
            { "type": "open-gate", "anchor": "anchor/door" },
            { "type": "spawn-actor", "actor": "actor/walker" },
            { "type": "move-actor", "actor": "actor/walker", "to": { "anchor": "anchor/exit" } }
          ]
        },
        "on_complete": [ { "type": "campaign-complete" } ]
      }
    ]
  }
}"#,
    )
});

/// Two `move-actor` legs for the SAME puppet: a long one (keeper-stand → exit) and a
/// short one (exit → door, planned from the first leg's target — moves chain) — the
/// island's overlap shape, where the long leg outlives the short one and would win
/// the tp race. No campaign authors this today, so the defect it exposes is latent.
fn quests_two_legs() -> String {
    QUESTS_ONE_LEG.replacen(
        r#"{ "type": "move-actor", "actor": "actor/walker", "to": { "anchor": "anchor/exit" } }"#,
        r#"{ "type": "move-actor", "actor": "actor/walker", "to": { "anchor": "anchor/exit" } },
            { "type": "move-actor", "actor": "actor/walker", "to": { "anchor": "anchor/door" } }"#,
        1,
    )
}

fn build_with(quests: String) -> BuildOutput {
    build_with_npcs(read_hw("npcs.json"), quests)
}

fn build_with_npcs(npcs: String, quests: String) -> BuildOutput {
    let raw = RawCampaign {
        world: read_hw("world.json"),
        npcs,
        classes: read_hw("classes.json"),
        quest_plan: read_hw("quest-plan.json"),
        quests,
        dialogue: read_hw("dialogue.json"),
        world_edits: None,
        geometry_brief: None,
        layout_graph: None,
        site_plan: None,
        detail_plan: None,
        design: None,
    };
    let campaign: Campaign = parse_campaign(&raw).expect("campaign parses");
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let plan = Plan::build(&campaign, &prefabs).expect("plan builds");
    let mut structures: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for area in &plan.areas {
        for piece in &area.pieces {
            for t in &piece.templates {
                let bytes = std::fs::read(common::prefabs_dir().join(&t.structure_file)).unwrap();
                structures.insert(t.structure_file.clone(), bytes);
            }
        }
    }
    emit::build(
        &plan,
        &BTreeMap::new(),
        &structures,
        &CommandTree::v1_21_11(),
        &prefabs,
        None,
        &BTreeMap::new(),
    )
    .expect("every emitted command validates")
}

const FN_DIR: &str = "datapack/data/hello-world/function";

/// Every emitted function whose name starts with `prefix` (`mv_` for walked NPCs,
/// `ma_` for move-actor puppets), keyed by bare name, blank lines dropped.
fn driver_fns(out: &BuildOutput, prefix: &str) -> BTreeMap<String, Vec<String>> {
    let mut m = BTreeMap::new();
    for (p, b) in out.iter() {
        if let Some(name) = p
            .strip_prefix(&format!("{FN_DIR}/"))
            .and_then(|n| n.strip_suffix(".mcfunction"))
            && name.starts_with(prefix)
        {
            let body = String::from_utf8(b.clone()).unwrap();
            m.insert(
                name.to_string(),
                body.lines()
                    .map(str::to_string)
                    .filter(|l| !l.trim().is_empty())
                    .collect(),
            );
        }
    }
    m
}

// ---------------------------------------------------------------------------
// A minimal mcfunction interpreter for the walk-driver subset.
// ---------------------------------------------------------------------------

/// One teleport the simulation observed: the tick it happened on, the function that
/// issued it, and where it put the body.
#[derive(Clone, Debug, PartialEq)]
struct Tp {
    tick: u32,
    func: String,
    pos: [f64; 3],
}

/// Executes the `mv_*` functions: `execute if/unless score` guards, the
/// `scoreboard players set/add/operation` writes, `schedule function … 1t`,
/// `return fail`, `function`, and `tp`. Anything else is inert (nothing else in a
/// walk driver moves the body).
struct Sim {
    fns: BTreeMap<String, Vec<String>>,
    scores: BTreeMap<(String, String), i64>,
    /// The tags the one walked body carries (`tag @e[…] add|remove <t>`), from
    /// what its summon gave it.
    tags: std::collections::BTreeSet<String>,
    /// Per tick, whether the body carried `dw_watch` when that tick's root
    /// `tick` — and so its watch line — ran: before any scheduled function.
    watch_at_tick: Vec<(u32, bool)>,
    /// Functions due on the NEXT tick (scheduled `1t`), in schedule order.
    /// `schedule function` defaults to `replace`, so a name appears at most once.
    pending: Vec<String>,
    tick: u32,
    tps: Vec<Tp>,
    /// Every call to a function outside the simulated set, in call order — a
    /// `despawn_npc_<n>` an arrival bundle runs, a `setup` a template runs.
    outside: Vec<String>,
}

impl Sim {
    fn new(fns: BTreeMap<String, Vec<String>>) -> Self {
        Self {
            fns,
            scores: BTreeMap::new(),
            tags: std::collections::BTreeSet::new(),
            watch_at_tick: Vec::new(),
            pending: Vec::new(),
            tick: 0,
            tps: Vec::new(),
            outside: Vec::new(),
        }
    }

    fn score(&self, player: &str, obj: &str) -> Option<i64> {
        self.scores
            .get(&(player.to_string(), obj.to_string()))
            .copied()
    }

    /// A `matches` range test. An unset score matches nothing.
    fn matches(v: Option<i64>, range: &str) -> bool {
        let Some(v) = v else { return false };
        match range.split_once("..") {
            None => range.parse::<i64>().map(|n| v == n).unwrap_or(false),
            Some(("", hi)) => v <= hi.parse::<i64>().unwrap(),
            Some((lo, "")) => v >= lo.parse::<i64>().unwrap(),
            Some((lo, hi)) => v >= lo.parse::<i64>().unwrap() && v <= hi.parse::<i64>().unwrap(),
        }
    }

    /// The `execute` clause chain of `line`; `None` when the line is a bare command.
    /// Returns (conditions hold, the command after `run`).
    fn eval_execute<'a>(&self, line: &'a str) -> (bool, &'a str) {
        let Some(rest) = line.strip_prefix("execute ") else {
            return (true, line);
        };
        let (clauses, cmd) = rest.split_once(" run ").expect("execute … run …");
        let tok: Vec<&str> = clauses.split_whitespace().collect();
        let mut i = 0;
        let mut hold = true;
        while i < tok.len() {
            let negate = match tok[i] {
                "if" => false,
                "unless" => true,
                other => panic!("unsupported execute clause `{other}` in `{line}`"),
            };
            assert_eq!(
                tok[i + 1],
                "score",
                "unsupported execute clause in `{line}`"
            );
            let a = self.score(tok[i + 2], tok[i + 3]);
            let ok = if tok[i + 4] == "matches" {
                let r = Self::matches(a, tok[i + 5]);
                i += 6;
                r
            } else {
                let op = tok[i + 4];
                let b = self.score(tok[i + 5], tok[i + 6]);
                i += 7;
                // A comparison against an unset score is false, both ways.
                match (a, b) {
                    (Some(a), Some(b)) => match op {
                        "<" => a < b,
                        "<=" => a <= b,
                        "=" => a == b,
                        ">=" => a >= b,
                        ">" => a > b,
                        other => panic!("unsupported comparison `{other}` in `{line}`"),
                    },
                    _ => false,
                }
            };
            hold &= ok ^ negate;
        }
        (hold, cmd)
    }

    /// Run `name` to completion (or to its `return`).
    fn call(&mut self, name: &str) {
        let body = self.fns.get(name).cloned().unwrap_or_default();
        for line in body {
            let (hold, cmd) = self.eval_execute(&line);
            if !hold {
                continue;
            }
            let tok: Vec<&str> = cmd.split_whitespace().collect();
            match tok.as_slice() {
                ["return", ..] => return,
                ["scoreboard", "players", "set", p, o, v] => {
                    self.scores
                        .insert((p.to_string(), o.to_string()), v.parse().unwrap());
                }
                ["scoreboard", "players", "add", p, o, v] => {
                    let cur = self.score(p, o).unwrap_or(0);
                    self.scores.insert(
                        (p.to_string(), o.to_string()),
                        cur + v.parse::<i64>().unwrap(),
                    );
                }
                ["scoreboard", "players", "operation", p, o, "=", p2, o2] => {
                    // Vanilla creates an unset source (and target) at 0 before
                    // it applies the operation.
                    let v = self.score(p2, o2).unwrap_or(0);
                    self.scores.insert((p2.to_string(), o2.to_string()), v);
                    self.scores.insert((p.to_string(), o.to_string()), v);
                }
                ["schedule", "function", f, "1t"] => {
                    let bare = f.split_once(':').map(|(_, n)| n).unwrap_or(f).to_string();
                    if !self.pending.contains(&bare) {
                        self.pending.push(bare);
                    }
                }
                ["function", f] => {
                    let bare = f.split_once(':').map(|(_, n)| n).unwrap_or(f).to_string();
                    if self.fns.contains_key(&bare) {
                        self.call(&bare);
                    } else {
                        self.outside.push(bare);
                    }
                }
                ["schedule", "clear", f] => {
                    let bare = f.split_once(':').map(|(_, n)| n).unwrap_or(f);
                    self.pending.retain(|p| p != bare);
                }
                ["tag", _sel, "add", t] => {
                    self.tags.insert(t.to_string());
                }
                ["tag", _sel, "remove", t] => {
                    self.tags.remove(*t);
                }
                ["tp", _sel, x, y, z, ..] => self.tps.push(Tp {
                    tick: self.tick,
                    func: name.to_string(),
                    pos: [x.parse().unwrap(), y.parse().unwrap(), z.parse().unwrap()],
                }),
                _ => {}
            }
        }
    }

    /// Advance one server tick: run everything scheduled for it, in schedule order.
    fn step(&mut self) {
        self.tick += 1;
        // The game runs the `#minecraft:tick` functions before the tick's
        // scheduled ones, so the watch line reads the tag as it stands here.
        self.watch_at_tick
            .push((self.tick, self.tags.contains("dw_watch")));
        for f in std::mem::take(&mut self.pending) {
            self.call(&f);
        }
    }

    fn run(&mut self, ticks: u32) {
        for _ in 0..ticks {
            self.step();
        }
    }

    fn final_pos(&self) -> Option<[f64; 3]> {
        self.tps.last().map(|t| t.pos)
    }
}

/// The last waypoint a driver teleports to — the walk's endpoint.
fn endpoint(fns: &BTreeMap<String, Vec<String>>, driver: &str) -> [f64; 3] {
    let last = fns[driver]
        .iter()
        .rfind(|l| l.contains(" run tp "))
        .unwrap_or_else(|| panic!("`{driver}` has no waypoint tp"));
    let t: Vec<&str> = last.split_whitespace().collect();
    let n = t.iter().position(|w| *w == "tp").unwrap();
    [
        t[n + 2].parse().unwrap(),
        t[n + 3].parse().unwrap(),
        t[n + 4].parse().unwrap(),
    ]
}

/// A later `move-npc` for the same body supersedes the walk still running: the first
/// driver stops teleporting, and the body ends at the SECOND walk's endpoint.
#[test]
fn later_move_npc_supersedes_the_running_walk() {
    let fns = driver_fns(&build_with(quests_two_walks()), "mv_");
    let (long_start, long_tick) = ("mv_keeper_exit", "mv_tick_keeper_exit");
    let (short_start, short_tick) = ("mv_keeper_door", "mv_tick_keeper_door");
    // Premise: the FIRST walk is the longer one, so under the defect its trailing
    // teleports overwrite the second walk's arrival (the island's shape).
    let long_len = fns[long_tick]
        .iter()
        .filter(|l| l.contains(" run tp "))
        .count();
    let short_len = fns[short_tick]
        .iter()
        .filter(|l| l.contains(" run tp "))
        .count();
    assert!(
        long_len > short_len + 5,
        "fixture premise: the first walk must outlast the second ({long_len} vs {short_len})"
    );

    let mut sim = Sim::new(fns.clone());
    sim.call(long_start);
    sim.run(6); // the long walk is under way …
    let cut = sim.tick;
    sim.call(short_start); // … and a second walk is fired for the same body
    sim.run(long_len as u32 + short_len as u32 + 10);

    let stale: Vec<&Tp> = sim
        .tps
        .iter()
        .filter(|t| t.tick > cut && t.func == long_tick)
        .collect();
    assert!(
        stale.is_empty(),
        "the superseded walk kept teleporting the body after tick {cut}: {} stray tp(s), \
         first at tick {} → {:?}",
        stale.len(),
        stale[0].tick,
        stale[0].pos
    );
    assert_eq!(
        sim.final_pos(),
        Some(endpoint(&fns, short_tick)),
        "the body must end at the LAST-FIRED walk's endpoint, not the superseded walk's \
         ({:?})",
        endpoint(&fns, long_tick)
    );
}

/// Supersession must not cancel a walk that nothing superseded: a single leg run to
/// completion still reaches its own endpoint, and a re-fire while it runs is still
/// refused (the pre-existing `#mrun_` re-entry latch).
#[test]
fn an_unsuperseded_walk_still_completes() {
    let fns = driver_fns(&build_with(quests_two_walks()), "mv_");
    let mut sim = Sim::new(fns.clone());
    sim.call("mv_keeper_exit");
    sim.run(4);
    sim.call("mv_keeper_exit"); // re-fire of the SAME walk: refused, walk continues
    sim.run(60);
    assert_eq!(
        sim.final_pos(),
        Some(endpoint(&fns, "mv_tick_keeper_exit")),
        "an unsuperseded walk reaches its own endpoint"
    );
    let restarts = sim.tps.iter().filter(|t| t.pos == sim.tps[0].pos).count();
    assert_eq!(
        restarts, 1,
        "the re-fire must not restart the walk from waypoint 0"
    );
}

/// A body with exactly one walk cannot be superseded by anything, so it carries no
/// supersession machinery at all — pre-existing single-walk campaigns stay
/// byte-identical (ADR-0006).
#[test]
fn a_single_walk_body_carries_no_supersession_machinery() {
    let fns = driver_fns(&build_with(QUESTS_ONE_WALK.to_string()), "mv_");
    assert_eq!(
        fns.keys().filter(|k| k.starts_with("mv_tick_")).count(),
        1,
        "fixture premise: exactly one walk"
    );
    for (name, body) in &fns {
        assert!(
            !body.iter().any(|l| l.contains("#mgen_")),
            "a single-walk body needs no walk generation: `{name}`:\n{}",
            body.join("\n")
        );
    }
}

// ---------------------------------------------------------------------------
// move-actor puppets — the same defect class, the same contract.
// ---------------------------------------------------------------------------

/// A later `move-actor` for the same puppet supersedes the leg still running: the
/// first driver stops teleporting, and the puppet ends at the SECOND leg's endpoint.
#[test]
fn later_move_actor_supersedes_the_running_leg() {
    let fns = driver_fns(&build_with(quests_two_legs()), "ma_");
    let (long_start, long_tick) = ("ma_walker_exit", "ma_tick_walker_exit");
    let (short_start, short_tick) = ("ma_walker_door", "ma_tick_walker_door");
    // Premise: the FIRST leg is the longer one, so under the defect its trailing
    // teleports overwrite the second leg's arrival (the island's shape).
    let long_len = fns[long_tick]
        .iter()
        .filter(|l| l.contains(" run tp "))
        .count();
    let short_len = fns[short_tick]
        .iter()
        .filter(|l| l.contains(" run tp "))
        .count();
    assert!(
        long_len > short_len + 5,
        "fixture premise: the first leg must outlast the second ({long_len} vs {short_len})"
    );

    let mut sim = Sim::new(fns.clone());
    sim.call(long_start);
    sim.run(6); // the long leg is under way …
    let cut = sim.tick;
    sim.call(short_start); // … and a second leg is fired for the same puppet
    sim.run(long_len as u32 + short_len as u32 + 10);

    let stale: Vec<&Tp> = sim
        .tps
        .iter()
        .filter(|t| t.tick > cut && t.func == long_tick)
        .collect();
    assert!(
        stale.is_empty(),
        "the superseded leg kept teleporting the puppet after tick {cut}: {} stray tp(s), \
         first at tick {} → {:?}",
        stale.len(),
        stale[0].tick,
        stale[0].pos
    );
    assert_eq!(
        sim.final_pos(),
        Some(endpoint(&fns, short_tick)),
        "the puppet must end at the LAST-FIRED leg's endpoint, not the superseded leg's \
         ({:?})",
        endpoint(&fns, long_tick)
    );
}

/// Supersession must not cancel a leg that nothing superseded: a single leg run to
/// completion still reaches its own endpoint, and a re-fire while it runs is still
/// refused (the pre-existing `#arun_` re-entry latch).
#[test]
fn an_unsuperseded_actor_leg_still_completes() {
    let fns = driver_fns(&build_with(quests_two_legs()), "ma_");
    let mut sim = Sim::new(fns.clone());
    sim.call("ma_walker_exit");
    sim.run(4);
    sim.call("ma_walker_exit"); // re-fire of the SAME leg: refused, walk continues
    sim.run(60);
    assert_eq!(
        sim.final_pos(),
        Some(endpoint(&fns, "ma_tick_walker_exit")),
        "an unsuperseded leg reaches its own endpoint"
    );
    let restarts = sim.tps.iter().filter(|t| t.pos == sim.tps[0].pos).count();
    assert_eq!(
        restarts, 1,
        "the re-fire must not restart the leg from waypoint 0"
    );
}

/// A puppet with exactly one leg cannot be superseded by anything, so it carries no
/// supersession machinery at all.
#[test]
fn a_single_leg_puppet_carries_no_supersession_machinery() {
    let fns = driver_fns(&build_with(QUESTS_ONE_LEG.to_string()), "ma_");
    assert_eq!(
        fns.keys().filter(|k| k.starts_with("ma_tick_")).count(),
        1,
        "fixture premise: exactly one leg"
    );
    for (name, body) in &fns {
        assert!(
            !body
                .iter()
                .any(|l| l.contains("#agen_") || l.contains("#aown_")),
            "a single-leg puppet needs no walk generation: `{name}`:\n{}",
            body.join("\n")
        );
    }
}

/// The exact bytes a single-leg puppet's start function and driver emit — every
/// line of both functions, captured verbatim.
/// Supersession is gated on a puppet owning two or more legs, so this campaign's
/// output must not move by a single byte (ADR-0006). A deliberate change to the walk
/// planner re-blesses this golden; a change to the driver's scaffolding does not.
const GOLDEN_ONE_LEG: &str = r#"== ma_tick_walker_exit
execute if score #at_walker_exit dw.sys matches 0 run tp @e[tag=dw_pup_walker] 5.5 65.0 2.5 0 0
execute if score #at_walker_exit dw.sys matches 1 run tp @e[tag=dw_pup_walker] 5.5 65.0 2.65 0 0
execute if score #at_walker_exit dw.sys matches 2 run tp @e[tag=dw_pup_walker] 5.5 65.0 2.8 0 0
execute if score #at_walker_exit dw.sys matches 3 run tp @e[tag=dw_pup_walker] 5.5 65.0 2.95 0 0
execute if score #at_walker_exit dw.sys matches 4 run tp @e[tag=dw_pup_walker] 5.5 65.0 3.1 0 0
execute if score #at_walker_exit dw.sys matches 5 run tp @e[tag=dw_pup_walker] 5.5 65.0 3.25 0 0
execute if score #at_walker_exit dw.sys matches 6 run tp @e[tag=dw_pup_walker] 5.5 65.0 3.4 0 0
execute if score #at_walker_exit dw.sys matches 7 run tp @e[tag=dw_pup_walker] 5.5 65.0 3.55 0 0
execute if score #at_walker_exit dw.sys matches 8 run tp @e[tag=dw_pup_walker] 5.5 65.0 3.7 0 0
execute if score #at_walker_exit dw.sys matches 9 run tp @e[tag=dw_pup_walker] 5.5 65.0 3.85 0 0
execute if score #at_walker_exit dw.sys matches 10 run tp @e[tag=dw_pup_walker] 5.5 65.0 4.0 0 0
execute if score #at_walker_exit dw.sys matches 11 run tp @e[tag=dw_pup_walker] 5.5 65.0 4.15 0 0
execute if score #at_walker_exit dw.sys matches 12 run tp @e[tag=dw_pup_walker] 5.5 65.0 4.3 0 0
execute if score #at_walker_exit dw.sys matches 13 run tp @e[tag=dw_pup_walker] 5.5 65.0 4.45 0 0
execute if score #at_walker_exit dw.sys matches 14 run tp @e[tag=dw_pup_walker] 5.5 65.0 4.6 0 0
execute if score #at_walker_exit dw.sys matches 15 run tp @e[tag=dw_pup_walker] 5.5 65.0 4.75 0 0
execute if score #at_walker_exit dw.sys matches 16 run tp @e[tag=dw_pup_walker] 5.5 65.0 4.9 0 0
execute if score #at_walker_exit dw.sys matches 17 run tp @e[tag=dw_pup_walker] 5.5 65.0 5.05 0 0
execute if score #at_walker_exit dw.sys matches 18 run tp @e[tag=dw_pup_walker] 5.5 65.0 5.2 0 0
execute if score #at_walker_exit dw.sys matches 19 run tp @e[tag=dw_pup_walker] 5.5 65.0 5.35 0 0
execute if score #at_walker_exit dw.sys matches 20 run tp @e[tag=dw_pup_walker] 5.5 65.0 5.5 0 0
execute if score #at_walker_exit dw.sys matches 21 run tp @e[tag=dw_pup_walker] 5.5 65.0 5.65 0 0
execute if score #at_walker_exit dw.sys matches 22 run tp @e[tag=dw_pup_walker] 5.5 65.0 5.8 0 0
execute if score #at_walker_exit dw.sys matches 23 run tp @e[tag=dw_pup_walker] 5.5 65.0 5.95 0 0
execute if score #at_walker_exit dw.sys matches 24 run tp @e[tag=dw_pup_walker] 5.5 65.0 6.1 0 0
execute if score #at_walker_exit dw.sys matches 25 run tp @e[tag=dw_pup_walker] 5.5 65.0 6.25 0 0
execute if score #at_walker_exit dw.sys matches 26 run tp @e[tag=dw_pup_walker] 5.5 65.0 6.4 0 0
execute if score #at_walker_exit dw.sys matches 27 run tp @e[tag=dw_pup_walker] 5.5 65.0 6.55 0 0
execute if score #at_walker_exit dw.sys matches 28 run tp @e[tag=dw_pup_walker] 5.5 65.0 6.7 0 0
execute if score #at_walker_exit dw.sys matches 29 run tp @e[tag=dw_pup_walker] 5.5 65.0 6.85 0 0
execute if score #at_walker_exit dw.sys matches 30 run tp @e[tag=dw_pup_walker] 5.5 65.0 7.0 0 0
execute if score #at_walker_exit dw.sys matches 31 run tp @e[tag=dw_pup_walker] 5.5 65.0 7.15 0 0
execute if score #at_walker_exit dw.sys matches 32 run tp @e[tag=dw_pup_walker] 5.5 65.0 7.3 0 0
execute if score #at_walker_exit dw.sys matches 33 run tp @e[tag=dw_pup_walker] 5.5 65.0 7.45 0 0
execute if score #at_walker_exit dw.sys matches 34 run tp @e[tag=dw_pup_walker] 5.5 65.0 7.6 0 0
execute if score #at_walker_exit dw.sys matches 35 run tp @e[tag=dw_pup_walker] 5.5 65.0 7.75 0 0
execute if score #at_walker_exit dw.sys matches 36 run tp @e[tag=dw_pup_walker] 5.5 65.0 7.9 0 0
execute if score #at_walker_exit dw.sys matches 37 run tp @e[tag=dw_pup_walker] 5.5 65.0 8.05 0 0
execute if score #at_walker_exit dw.sys matches 38 run tp @e[tag=dw_pup_walker] 5.5 65.0 8.2 0 0
execute if score #at_walker_exit dw.sys matches 39 run tp @e[tag=dw_pup_walker] 5.5 65.0 8.35 0 0
execute if score #at_walker_exit dw.sys matches 40 run tp @e[tag=dw_pup_walker] 5.5 65.0 8.5 180 0
scoreboard players add #at_walker_exit dw.sys 1
execute if score #at_walker_exit dw.sys matches 41.. run scoreboard players set #arun_walker_exit dw.sys 0
execute unless score #at_walker_exit dw.sys matches 41.. run schedule function hello-world:ma_tick_walker_exit 1t
== ma_walker_exit
execute if score #arun_walker_exit dw.sys matches 1 run return fail
scoreboard players set #arun_walker_exit dw.sys 1
scoreboard players set #at_walker_exit dw.sys 0
schedule function hello-world:ma_tick_walker_exit 1t"#;

/// Byte-identity for the single-leg case: a puppet with one `move-actor` leg emits
/// exactly what it emitted before supersession existed.
#[test]
fn a_single_leg_puppet_emits_byte_identical_functions() {
    let fns = driver_fns(&build_with(QUESTS_ONE_LEG.to_string()), "ma_");
    let mut got = String::new();
    for (name, body) in &fns {
        got.push_str(&format!("== {name}\n{}\n", body.join("\n")));
    }
    assert_eq!(
        got.trim_end(),
        GOLDEN_ONE_LEG.trim_end(),
        "single-leg move-actor emission moved"
    );
}

// ---------------------------------------------------------------------------
// A template that invokes a guarded driver directly.
// ---------------------------------------------------------------------------

/// The lines of the generated PackTest template `name` that reach a driver — its
/// score writes and its function calls — in file order. The rest of a template
/// (summons, kills, entity counts, asserts) moves no body along a walk.
fn template_driver_lines(out: &BuildOutput, name: &str) -> Vec<String> {
    let path = format!("packtest-datapack/data/hello-world/test/{name}.mcfunction");
    let body = out
        .iter()
        .find(|(p, _)| p.as_str() == path)
        .map(|(_, b)| String::from_utf8(b.clone()).unwrap())
        .unwrap_or_else(|| panic!("the build emits no `{path}`"));
    body.lines()
        .filter(|l| l.starts_with("scoreboard ") || l.starts_with("function "))
        .map(str::to_string)
        .collect()
}

/// The driver a template invokes directly (`function <ns>:<prefix>tick_<bare>`).
fn invoked_driver(lines: &[String], prefix: &str) -> String {
    lines
        .iter()
        .find_map(|l| {
            l.strip_prefix("function hello-world:")
                .filter(|f| f.starts_with(&format!("{prefix}tick_")))
        })
        .unwrap_or_else(|| panic!("the template invokes no `{prefix}tick_` driver"))
        .to_string()
}

/// Run `template` after a sibling left the suite-wide scoreboard as a real delve
/// leaves it: the template's own walk fired, then the body's other walk fired over
/// it, both run out. Returns the teleports the template's direct driver call made.
fn jump_after_sibling(
    fns: &BTreeMap<String, Vec<String>>,
    template: Vec<String>,
    prefix: &str,
) -> (String, Vec<Tp>) {
    let driver = invoked_driver(&template, prefix);
    let own_start = driver.replacen("tick_", "", 1);
    let other_start = fns
        .keys()
        .find(|k| {
            !k.starts_with(&format!("{prefix}tick_"))
                && !k.starts_with(&format!("{prefix}arrive_"))
                && **k != own_start
        })
        .unwrap_or_else(|| panic!("fixture premise: the body has a second walk"))
        .clone();
    let mut sim = Sim::new(fns.clone());
    sim.call(&own_start);
    sim.call(&other_start);
    sim.run(400);
    assert!(
        sim.pending.is_empty(),
        "fixture premise: the sibling's walks have run out"
    );
    let before = sim.tps.len();
    sim.fns.insert("template".to_string(), template);
    sim.call("template");
    let jumped = sim.tps[before..]
        .iter()
        .filter(|t| t.func == driver)
        .cloned()
        .collect();
    (driver, jumped)
}

/// `v04_move` jumps its NPC's driver to the last waypoint and runs it once. The
/// scoreboard is shared by the whole suite, so a sibling template that fired both
/// of the body's walks leaves this driver's stamp behind the body's generation: the
/// template claims the driver first, and the jump still lands the body on the
/// walk's endpoint.
#[test]
fn the_move_npc_template_claims_the_driver_it_invokes() {
    let out = build_with(quests_two_walks());
    let fns = driver_fns(&out, "mv_");
    let (driver, jumped) = jump_after_sibling(&fns, template_driver_lines(&out, "v04_move"), "mv_");
    assert_eq!(
        jumped.last().map(|t| t.pos),
        Some(endpoint(&fns, &driver)),
        "`v04_move` invoked `{driver}` after a sibling fired both walks, and the driver \
         teleported nothing: its stamp is behind the body's walk generation"
    );
}

/// A walk whose own `on_arrive` takes its body away (`despawn-npc` of the walker)
/// leaves nothing at the target after the arrival tick, by construction. The
/// template must read the body before the arrival bundle runs, and leave no
/// reschedule behind that would run it into a sibling template.
#[test]
fn the_move_npc_template_reads_the_body_before_its_arrival_takes_it_away() {
    let quests = QUESTS_ONE_WALK.replacen(
        r#"{ "type": "move-npc", "npc": "npc/keeper", "to": { "anchor": "anchor/exit" } }"#,
        r#"{ "type": "move-npc", "npc": "npc/keeper", "to": { "anchor": "anchor/exit" },
              "on_arrive": [ { "type": "despawn-npc", "npc": "npc/keeper" } ] }"#,
        1,
    );
    let out = build_with(quests);
    let fns = driver_fns(&out, "mv_");
    let path = "packtest-datapack/data/hello-world/test/v04_move.mcfunction";
    let template: Vec<String> = out
        .iter()
        .find(|(p, _)| p.as_str() == path)
        .map(|(_, b)| String::from_utf8(b.clone()).unwrap())
        .expect("the build emits `v04_move`")
        .lines()
        .filter(|l| {
            l.starts_with("scoreboard ") || l.starts_with("function ") || l.starts_with("schedule ")
        })
        .map(str::to_string)
        .collect();
    let driver = invoked_driver(&template, "mv_");
    let end = endpoint(&fns, &driver);
    let mut sim = Sim::new(fns);
    sim.fns.insert("template".to_string(), template);
    sim.call("template");
    assert!(
        !sim.outside.iter().any(|f| f == "despawn_npc_keeper"),
        "`v04_move` ran the walk's arrival, whose `despawn-npc` takes the body it then looks \
         for: {:?}",
        sim.outside
    );
    let last = sim.final_pos().expect("the template moved the body");
    let d = ((last[0] - end[0]).powi(2) + (last[1] - end[1]).powi(2) + (last[2] - end[2]).powi(2))
        .sqrt();
    assert!(
        d <= 1.0,
        "the body stands {d} from the walk's endpoint {end:?}"
    );
    sim.run(5);
    assert!(
        !sim.outside.iter().any(|f| f == "despawn_npc_keeper"),
        "the template left the driver scheduled, and its arrival ran a tick later"
    );
}

/// The same for `move-actor`: `v06_move_actor` claims the guarded leg driver it jumps.
#[test]
fn the_move_actor_template_claims_the_driver_it_invokes() {
    let out = build_with(quests_two_legs());
    let fns = driver_fns(&out, "ma_");
    let (driver, jumped) =
        jump_after_sibling(&fns, template_driver_lines(&out, "v06_move_actor"), "ma_");
    assert_eq!(
        jumped.last().map(|t| t.pos),
        Some(endpoint(&fns, &driver)),
        "`v06_move_actor` invoked `{driver}` after a sibling fired both legs, and the \
         driver teleported nothing: its stamp is behind the puppet's leg generation"
    );
}

// ---------------------------------------------------------------------------
// spec-0101: a watching body yields its yaw to the walk that owns it.
// ---------------------------------------------------------------------------

/// A watching keeper walked twice, the second walk superseding the first: the
/// live-watch tag is gone from the first start through the second walk's
/// arrival tick, and back on the tick after — the superseded driver dies without
/// arriving, so it never hands the yaw back early (spec-0101 §4.2, §4.4).
#[test]
fn a_watching_body_yields_to_the_walk_that_supersedes_and_resumes_on_its_arrival() {
    let npcs = common::patch_doc(&read_hw("npcs.json"), |d| {
        d["content"]["npcs"][0]["watch"] = serde_json::json!({ "who": "nearest", "within": 8 });
    });
    let out = build_with_npcs(npcs, quests_two_walks());
    let fns = driver_fns(&out, "mv_");
    let (long_start, long_tick) = ("mv_keeper_exit", "mv_tick_keeper_exit");
    let (short_start, short_tick) = ("mv_keeper_door", "mv_tick_keeper_door");
    let long_len = fns[long_tick]
        .iter()
        .filter(|l| l.contains(" run tp "))
        .count();
    let short_len = fns[short_tick]
        .iter()
        .filter(|l| l.contains(" run tp "))
        .count();
    assert!(
        long_len > short_len + 5,
        "fixture premise: the first walk must outlast the second ({long_len} vs {short_len})"
    );

    let mut sim = Sim::new(fns.clone());
    // As summoned: a watching body carries the tag from world init.
    sim.tags.insert("dw_watch".to_string());
    let first_start = sim.tick;
    sim.call(long_start);
    sim.run(6);
    sim.call(short_start);
    sim.run(long_len as u32 + short_len as u32 + 10);

    let arrival = sim
        .tps
        .iter()
        .rfind(|t| t.func == short_tick)
        .map(|t| t.tick)
        .expect("the second walk arrives");
    // Vacuity: the superseded walk must die without arriving, or its own arrival
    // would be what restored the tag.
    let first_arrival = endpoint(&fns, long_tick);
    assert!(
        !sim.tps
            .iter()
            .any(|t| t.func == long_tick && t.pos == first_arrival),
        "fixture premise: the superseded walk never reaches its own endpoint"
    );
    for &(tick, watching) in &sim.watch_at_tick {
        if tick > first_start && tick <= arrival {
            assert!(
                !watching,
                "tick {tick}: the watch line saw `dw_watch` while a walk owned the body \
                 (first start at tick {first_start}, second arrival at tick {arrival})"
            );
        }
        if tick > arrival {
            assert!(
                watching,
                "tick {tick}: the watch did not resume after the second walk arrived at tick \
                 {arrival}"
            );
        }
    }
    assert!(
        sim.watch_at_tick.iter().any(|&(t, _)| t > arrival),
        "the simulation ran past the arrival, so the resume was observed"
    );
}

/// A watching keeper whose one walk's `on_arrive` takes the body away
/// (`despawn-npc` of the walker): `watch_yield_npc_keeper` must read the body
/// before the arrival bundle runs — it fast-forwards the walk through the same
/// rule `v04_move` does — and leave no reschedule behind that would run the
/// arrival into a sibling template.
#[test]
fn the_watch_yield_template_reads_the_body_before_its_arrival_takes_it_away() {
    let npcs = common::patch_doc(&read_hw("npcs.json"), |d| {
        d["content"]["npcs"][0]["watch"] = serde_json::json!({ "who": "nearest", "within": 8 });
    });
    let quests = QUESTS_ONE_WALK.replacen(
        r#"{ "type": "move-npc", "npc": "npc/keeper", "to": { "anchor": "anchor/exit" } }"#,
        r#"{ "type": "move-npc", "npc": "npc/keeper", "to": { "anchor": "anchor/exit" },
              "on_arrive": [ { "type": "despawn-npc", "npc": "npc/keeper" } ] }"#,
        1,
    );
    let out = build_with_npcs(npcs, quests);
    let fns = driver_fns(&out, "mv_");
    let path = "packtest-datapack/data/hello-world/test/watch_yield_npc_keeper.mcfunction";
    let template: Vec<String> = out
        .iter()
        .find(|(p, _)| p.as_str() == path)
        .map(|(_, b)| String::from_utf8(b.clone()).unwrap())
        .expect("the build emits `watch_yield_npc_keeper`")
        .lines()
        .filter(|l| {
            l.starts_with("scoreboard ") || l.starts_with("function ") || l.starts_with("schedule ")
        })
        .map(str::to_string)
        .collect();
    let mut sim = Sim::new(fns);
    sim.tags.insert("dw_watch".to_string());
    sim.fns.insert("template".to_string(), template);
    sim.call("template");
    assert!(
        !sim.outside.iter().any(|f| f == "despawn_npc_keeper"),
        "`watch_yield_npc_keeper` ran the walk's arrival, whose `despawn-npc` takes the body \
         it then counts: {:?}",
        sim.outside
    );
    assert!(
        sim.final_pos().is_some(),
        "the template drove the walk: its driver teleported the body"
    );
    assert!(
        !sim.tags.contains("dw_watch"),
        "the template read the body while its walk still held the watch"
    );
    sim.run(5);
    assert!(
        !sim.outside.iter().any(|f| f == "despawn_npc_keeper"),
        "the template left the driver scheduled, and its arrival ran a tick later"
    );
}

/// The same rule reaches `move-actor`: a puppet whose one leg's `on_arrive` is
/// `despawn-actor` of that puppet is read by `v06_move_actor` on the waypoint
/// before arrival, and the arrival tick — the teleport to the endpoint and the
/// bundle after it — never runs, inside the template or a tick later.
#[test]
fn the_move_actor_template_reads_the_puppet_before_its_arrival_takes_it_away() {
    let quests = QUESTS_ONE_LEG.replacen(
        r#"{ "type": "move-actor", "actor": "actor/walker", "to": { "anchor": "anchor/exit" } }"#,
        r#"{ "type": "move-actor", "actor": "actor/walker", "to": { "anchor": "anchor/exit" },
              "on_arrive": [ { "type": "despawn-actor", "actor": "actor/walker", "style": "vanish" } ] }"#,
        1,
    );
    let out = build_with(quests);
    let fns = driver_fns(&out, "ma_");
    let path = "packtest-datapack/data/hello-world/test/v06_move_actor.mcfunction";
    let template: Vec<String> = out
        .iter()
        .find(|(p, _)| p.as_str() == path)
        .map(|(_, b)| String::from_utf8(b.clone()).unwrap())
        .expect("the build emits `v06_move_actor`")
        .lines()
        .filter(|l| {
            l.starts_with("scoreboard ") || l.starts_with("function ") || l.starts_with("schedule ")
        })
        .map(str::to_string)
        .collect();
    let driver = invoked_driver(&template, "ma_");
    let end = endpoint(&fns, &driver);
    let mut sim = Sim::new(fns);
    sim.fns.insert("template".to_string(), template);
    sim.call("template");
    assert!(
        sim.final_pos().is_some(),
        "the template drove the leg: its driver teleported the puppet"
    );
    sim.run(5);
    assert!(
        !sim.tps.iter().any(|t| t.pos == end),
        "`v06_move_actor` ran the leg's arrival tick, whose `despawn-actor` takes the puppet \
         it then looks for: {:?}",
        sim.tps.last()
    );
}

/// A walk's arrival bundle runs in the arrival tick, after the watch is
/// restored, and may say what the body does next: a `face` ends the watch, a
/// `face` to the watch gives it back, and a gated one is not known here.
/// `watch_yield_npc_keeper` reads the bundle and expects what it leaves.
#[test]
fn the_watch_yield_template_expects_what_the_arrival_bundle_leaves() {
    let template = |on_arrive: &str| -> String {
        let npcs = common::patch_doc(&read_hw("npcs.json"), |d| {
            d["content"]["npcs"][0]["watch"] = serde_json::json!({ "who": "nearest", "within": 8 });
        });
        let quests = QUESTS_ONE_WALK.replacen(
            r#"{ "type": "move-npc", "npc": "npc/keeper", "to": { "anchor": "anchor/exit" } }"#,
            &format!(
                r#"{{ "type": "move-npc", "npc": "npc/keeper",
                     "to": {{ "anchor": "anchor/exit" }}, "on_arrive": [ {on_arrive} ] }}"#
            ),
            1,
        );
        let out = build_with_npcs(npcs, quests);
        String::from_utf8(
            out["packtest-datapack/data/hello-world/test/watch_yield_npc_keeper.mcfunction"]
                .clone(),
        )
        .unwrap()
    };
    let face = |to: &str, when: &str| {
        format!(r#"{{ "type": "face", "audience": {{ "npc": "npc/keeper" }}, "to": {to}{when} }}"#)
    };
    let narrate = r#"{ "type": "narrate", "style": "chat", "text": "Here." }"#;
    let gate = r#", "when": { "requires_flags": ["flag/met"] }"#;
    for (bundle, verdict) in [
        (narrate.to_string(), Some(1)),
        (face("90", ""), Some(0)),
        (
            format!("{}, {}", face("90", ""), face(r#""watch""#, "")),
            Some(1),
        ),
        (
            format!(
                r#"{{ "type": "sequence", "steps": [
                       {{ "at_ticks": 0, "effects": [ {} ] }},
                       {{ "at_ticks": 20, "effects": [ {} ] }} ] }}"#,
                face("90", ""),
                face(r#""watch""#, "")
            ),
            Some(0),
        ),
        (face("90", gate), None),
    ] {
        let t = template(&bundle);
        let read: Vec<&str> = t
            .lines()
            .filter(|l| l.starts_with("assert score #wyp_"))
            .collect();
        let expected: Vec<String> = verdict
            .iter()
            .map(|v| format!("assert score #wyp_0_0 dw.sys matches {v}"))
            .collect();
        assert_eq!(read, expected, "arrival bundle {bundle}:\n{t}");
    }
}
