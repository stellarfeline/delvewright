//! spec-0077: a fallen player waits — `world.respawn_wait { seconds, alone }`.
//!
//! Driven by the `souls-bonfire` fixture (a bonfire, a wave it re-seats), with
//! the wait declared on the parsed campaign. The live behaviour is proven by
//! `harness/probe/respawn-wait-party.ts`; these pin what the build emits and
//! what it refuses.

use crate::common;

use std::collections::BTreeMap;

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildFailure, BuildOutput};
use delvec::compiler::load::load_campaign_dir;
use delvec::compiler::observer;
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::{FullEntityRegistry, FullItemRegistry, PrefabRegistry};
use delvewright_dsl::{Campaign, RespawnWait, parse_campaign, validate_campaign_with};

const NS: &str = "souls-bonfire";

fn fixture_dir() -> std::path::PathBuf {
    common::compiler_fixtures_dir().join(NS)
}

fn fixture() -> Campaign {
    let loaded = load_campaign_dir(&fixture_dir()).unwrap();
    parse_campaign(&loaded.raw).expect("souls-bonfire parses")
}

fn with_wait(seconds: u16, alone: bool) -> Campaign {
    let mut c = fixture();
    c.world.content.respawn_wait = Some(RespawnWait {
        seconds,
        alone,
        when: None,
    });
    c
}

fn codes(c: &Campaign) -> Vec<String> {
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    validate_campaign_with(
        c,
        &FullItemRegistry::v1_21_11(),
        &prefabs,
        &FullEntityRegistry::v1_21_11(),
    )
    .into_iter()
    .map(|d| d.code.to_string())
    .collect()
}

fn try_build(c: &Campaign) -> Result<BuildOutput, BuildFailure> {
    let loaded = load_campaign_dir(&fixture_dir()).unwrap();
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    assert!(codes(c).is_empty(), "{:?}", codes(c));
    let plan = Plan::build(c, &prefabs).expect("plan builds");
    let mut structures: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for area in &plan.areas {
        for piece in &area.pieces {
            for t in &piece.templates {
                let bytes = std::fs::read(common::prefabs_dir().join(&t.structure_file)).unwrap();
                structures.insert(t.structure_file.clone(), bytes);
            }
        }
    }
    let mut skins: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for npc in &c.npcs.content.npcs {
        if let Some(skin) = &npc.skin {
            let png = std::fs::read(
                fixture_dir()
                    .join("skins")
                    .join(format!("{}.png", skin.texture_id)),
            )
            .unwrap();
            skins.insert(skin.texture_id.clone(), png);
        }
    }
    emit::build(
        &plan,
        &loaded.inputs,
        &structures,
        &CommandTree::v1_21_11(),
        &prefabs,
        None,
        &skins,
    )
}

fn build(c: &Campaign) -> BuildOutput {
    try_build(c).unwrap_or_else(|e| panic!("builds: {e:?}"))
}

fn fn_body<'a>(out: &'a BuildOutput, name: &str) -> &'a str {
    let path = format!("datapack/data/{NS}/function/{name}.mcfunction");
    std::str::from_utf8(
        out.get(&path)
            .unwrap_or_else(|| panic!("missing fn {name}")),
    )
    .unwrap()
}

fn text_lines(out: &BuildOutput) -> Vec<&str> {
    out.iter()
        .filter(|(p, _)| p.starts_with("datapack/") && p.ends_with(".mcfunction"))
        .flat_map(|(_, b)| std::str::from_utf8(b).unwrap().lines())
        .collect()
}

fn datapack_text(out: &BuildOutput) -> String {
    out.iter()
        .filter(|(p, _)| p.starts_with("datapack/"))
        .map(|(_, b)| String::from_utf8_lossy(b).into_owned())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Absent, nothing of the wait is emitted: no `rw_*` function, no clock, and the
/// respawn edge fires `cp_respawn_fire` directly.
#[test]
fn absent_emits_nothing_of_the_wait() {
    let out = build(&fixture());
    assert!(!out.keys().any(|p| p.contains("/function/rw_")));
    assert!(!datapack_text(&out).contains("dw.rwait"));
    assert!(
        fn_body(&out, "cp_respawn_check").contains(&format!("run function {NS}:cp_respawn_fire"))
    );
}

/// Acceptance 3: the edge puts the player in spectator under the observation
/// tag and starts the clock; the release compares against `seconds × 20`; the
/// wipe detector counts a waiting player as down; `alone: false` gates the wait
/// on a second player present.
#[test]
fn declared_the_edge_waits_and_the_wipe_counts_a_waiter_as_down() {
    let out = build(&with_wait(10, false));
    let check = fn_body(&out, "cp_respawn_check");
    assert!(
        check.contains(&format!("run function {NS}:rw_begin")),
        "{check}"
    );
    assert!(!check.contains("cp_respawn_fire"), "{check}");

    let start = fn_body(&out, "rw_start");
    for line in [
        "scoreboard players set @s dw.rwait 1",
        "tag @s add dw_cutscene",
        "gamemode spectator @s",
    ] {
        assert!(
            start.lines().any(|l| l == line),
            "rw_start lacks `{line}`: {start}"
        );
    }

    let tick = fn_body(&out, "rw_tick");
    assert!(
        tick.contains(&format!(
            "execute if score @s dw.rwait matches 200.. run return run function {NS}:rw_release"
        )),
        "{tick}"
    );
    assert!(tick.contains("delvewright.ui.respawn.wait"), "{tick}");
    assert!(
        tick.contains(&format!(
            "unless predicate {NS}:sneak_held run spectate @p[tag=!dw_cutscene,"
        )),
        "{tick}"
    );
    assert!(out.contains_key(&format!("datapack/data/{NS}/predicate/sneak_held.json")));

    let begin = fn_body(&out, "rw_begin");
    assert!(
        begin.contains("if score #present dw.sys matches 2.. if entity @s[tag=!dw_wiped]"),
        "{begin}"
    );
    assert!(
        !begin.contains("matches ..1"),
        "alone: false never waits alone: {begin}"
    );
    assert!(
        begin.ends_with(&format!("function {NS}:cp_respawn_fire\n")),
        "{begin}"
    );

    let tickfn = fn_body(&out, "tick");
    assert!(
        tickfn.contains(
            "execute as @a unless data entity @s {Health:0.0f} unless score @s dw.rwait matches 1.. run scoreboard players add #alive dw.sys 1"
        ),
        "the wipe detector counts a waiting player as down"
    );
    assert!(tickfn.contains(&format!(
        "execute if score #alive dw.sys matches 0 as @a if score @s dw.rwait matches 1.. run function {NS}:rw_release"
    )));

    let release = fn_body(&out, "rw_release");
    assert!(release.contains("gamemode adventure @s"), "{release}");
    assert!(release.contains("tag @s remove dw_cutscene"), "{release}");
    assert!(
        release.ends_with(&format!("function {NS}:cp_respawn_fire\n")),
        "{release}"
    );
}

/// spec-0157: the wait's gate is read where the player comes back and nowhere
/// else — each of its terms, shut, fires the respawn at once — so a gate that
/// turns while somebody waits changes nothing for them. Taken away, the build
/// is the ungated one byte for byte.
#[test]
fn a_gated_wait_reads_its_gate_once_on_the_way_back() {
    let plain = build(&with_wait(10, false));
    let mut c = with_wait(10, false);
    let flag = c
        .quests
        .content
        .quests
        .iter()
        .flat_map(|q| q.on_objective_complete.values().flatten())
        .find_map(|e| match &e.verb {
            delvewright_dsl::Verb::SetFlag { flag } => Some(flag.as_str().to_string()),
            _ => None,
        })
        .unwrap_or_else(|| "flag/night".to_string());
    let when = serde_json::json!({"forbids_flags": [flag]});
    c.world.content.respawn_wait.as_mut().unwrap().when =
        Some(serde_json::from_value(when).unwrap());
    let gated = build(&c);
    let moved: Vec<&String> = gated
        .iter()
        .filter(|(p, b)| p.starts_with("datapack/") && plain.get(*p) != Some(*b))
        .map(|(p, _)| p)
        // Its first line is the command budget of the whole tree.
        .filter(|p| !p.ends_with("/load.mcfunction"))
        .collect();
    assert_eq!(
        moved,
        [&format!("datapack/data/{NS}/function/rw_begin.mcfunction")],
        "the gate is read in one place"
    );
    // Its generated test states the gate it is played under, then the gate shut.
    let test = |out: &BuildOutput| -> String {
        let p = format!("packtest-datapack/data/{NS}/test/v06_checkpoint_wait.mcfunction");
        String::from_utf8(out[&p].clone()).unwrap()
    };
    let score = delvec::compiler::plan::flag_score(&flag);
    let states = |v: u8| format!("scoreboard players set #party {score} {v}\n");
    let t = test(&gated);
    let plays: Vec<usize> = t
        .match_indices(":cp_respawn_check")
        .map(|(i, _)| i)
        .collect();
    assert_eq!(plays.len(), 2, "{t}");
    assert!(t[..plays[0]].contains(&states(0)), "{t}");
    assert!(t[plays[0]..plays[1]].contains(&states(1)), "{t}");
    assert_eq!(test(&plain).matches(":cp_respawn_check").count(), 1);
    let begin = fn_body(&gated, "rw_begin");
    let first = begin.lines().next().unwrap();
    assert!(
        first.starts_with("execute if score #party dw.f_")
            && first.ends_with(&format!("run return run function {NS}:cp_respawn_fire")),
        "{begin}"
    );
    assert!(begin.ends_with(fn_body(&plain, "rw_begin")), "{begin}");
}

/// **A member who waits does not hold the party's conditions** (spec-0145 §3: a
/// cutscene holds them): with a wait declared, the tick asks a party condition
/// while anybody is in play, and every selector of a clause leaves the watchers
/// out, so one flying past a place does not answer for the party. The lines
/// without a wait are pinned in `conditions.rs`.
#[test]
fn a_waiting_member_does_not_hold_the_partys_conditions() {
    let mut raw = load_campaign_dir(&fixture_dir()).unwrap().raw;
    raw.quests = common::patch_doc(&raw.quests, |q| {
        q["content"]["conditions"] = serde_json::json!([
            {"id": "condition/gathered", "subject": "party",
             "test": ["if entity @a", "unless entity @a[distance=9..]"]},
            {"id": "condition/summoned", "subject": "party",
             "test": ["if score {{score:flag/summoned}} matches 1"]},
        ]);
        q["content"]["triggers"][0]["requires_conditions"] =
            serde_json::json!(["condition/gathered", "condition/summoned"]);
    });
    let mut c = delvec::compiler::load::parse_raw(&raw).expect("the fixture parses");
    c.world.content.respawn_wait = with_wait(20, false).world.content.respawn_wait;
    let out = build(&c);
    let waited = fn_body(&out, "condition_tick");
    let lines: Vec<&str> = waited.lines().collect();
    assert_eq!(
        lines[..2],
        [
            "execute unless score #cs_live dw.sys matches 1.. if entity @a[tag=!dw_cutscene] run scoreboard players set #party dw.c_gathered 0",
            "execute unless score #cs_live dw.sys matches 1.. if entity @a[tag=!dw_cutscene] if entity @a[tag=!dw_cutscene] unless entity @a[distance=9..,tag=!dw_cutscene] run scoreboard players set #party dw.c_gathered 1",
        ]
    );
    // The generated test of a condition the campaign's story answers lets go of
    // both holds each time it asks: a scene its own first tick began holds it too.
    let test = format!("packtest-datapack/data/{NS}/test/condition_summoned.mcfunction");
    let test = String::from_utf8(out[&test].clone()).unwrap();
    let let_go = "tag @a remove dw_cutscene\nscoreboard players set #cs_live dw.sys 0\n";
    assert_eq!(test.matches(let_go).count(), 2, "{test}");
}

/// `alone: true` waits with nobody else present, holds the watcher on the
/// checkpoint, and ends a wait at a wipe only with a second player present.
#[test]
fn alone_true_waits_alone() {
    let out = build(&with_wait(10, true));
    let begin = fn_body(&out, "rw_begin");
    assert!(
        begin.contains(&format!(
            "execute if score #present dw.sys matches ..1 run return run function {NS}:rw_start"
        )),
        "{begin}"
    );
    assert!(fn_body(&out, "rw_tick").contains(&format!("run function {NS}:rw_watch_fire")));
    assert!(fn_body(&out, "rw_watch_fire").contains(&format!("function {NS}:cp_seat_0")));
    assert!(fn_body(&out, "tick").contains(
        "execute if score #alive dw.sys matches 0 if score #present dw.sys matches 2.. as @a"
    ));
}

/// Acceptance 2's rule, on the fixture: each field moves an emitted byte.
#[test]
fn each_field_moves_an_emitted_byte() {
    let ten = build(&with_wait(10, false));
    let eleven = build(&with_wait(11, false));
    let alone = build(&with_wait(10, true));
    assert_ne!(fn_body(&ten, "rw_tick"), fn_body(&eleven, "rw_tick"));
    assert_ne!(fn_body(&ten, "rw_begin"), fn_body(&alone, "rw_begin"));
}

/// Acceptance 4: every positional player selector in the build excludes the
/// observation tag or stands at an allowed site, and both counts bind.
#[test]
fn every_positional_player_selector_is_guarded_or_allowed() {
    let out = build(&with_wait(10, false));
    let c = observer::census(&out);
    let allowed: usize = c.allowed.values().sum();
    println!("{}", c.binding());
    for (site, n) in &c.allowed {
        println!("  allowed `{site}`: {n}");
    }
    assert!(c.selectors > 0 && c.functions > 0, "{c:?}");
    assert!(c.guarded > 0, "nothing excludes the tag: {c:?}");
    assert!(allowed > 0, "no allowed site bound: {c:?}");
    assert_eq!(c.guarded + allowed + c.unguarded.len(), c.selectors);
    assert!(c.unguarded.is_empty(), "{:?}", c.unguarded);
    let ledger = out
        .get("validation/observer-census.json")
        .expect("the census ledger ships with a declared wait");
    let ledger: serde_json::Value = serde_json::from_slice(ledger).unwrap();
    assert_eq!(ledger["unguarded"], 0);
    assert_eq!(ledger["positional_player_selectors"], c.selectors);
}

/// `DW0926`: the census reds when a guard is taken away — the perturbation
/// only this gate could catch — and the build-tier refusal says it is the
/// engine's defect.
#[test]
fn the_census_finds_a_selector_whose_guard_is_removed() {
    let mut out = build(&with_wait(10, false));
    let (path, body) = out
        .iter()
        .find(|(p, b)| {
            p.starts_with("datapack/")
                && p.ends_with(".mcfunction")
                && String::from_utf8_lossy(b).contains(",tag=!dw_cutscene]")
        })
        .map(|(p, b)| (p.clone(), String::from_utf8_lossy(b).into_owned()))
        .expect("some selector carries the guard");
    out.insert(
        path,
        body.replacen(",tag=!dw_cutscene]", "]", 1).into_bytes(),
    );
    let c = observer::census(&out);
    assert_eq!(c.unguarded.len(), 1, "{:?}", c.unguarded);
    let refusal = observer::check(&out).expect_err("an unguarded selector is refused");
    assert_eq!(refusal.code.to_string(), "DW0926");
    assert!(
        refusal.message.contains("ENGINE SELF-CHECK"),
        "{}",
        refusal.message
    );
}

/// `DW0925`: `seconds` outside `1..=120`.
#[test]
fn dw0925_refuses_seconds_out_of_range() {
    for bad in [0u16, 121] {
        assert!(
            codes(&with_wait(bad, false)).iter().any(|c| c == "DW0925"),
            "seconds = {bad}"
        );
    }
    for ok in [1u16, 120] {
        assert!(codes(&with_wait(ok, false)).is_empty(), "seconds = {ok}");
    }
}

/// `DW0925`: a wait in a campaign with no checkpoint or bonfire to come back to.
#[test]
fn dw0925_refuses_a_wait_with_no_checkpoint() {
    let loaded = load_campaign_dir(&fixture_dir()).unwrap();
    let mut raw = loaded.raw.clone();
    let mut quests: serde_json::Value = serde_json::from_str(&raw.quests).unwrap();
    fn strip(v: &mut serde_json::Value) -> usize {
        let mut n = 0;
        match v {
            serde_json::Value::Array(items) => {
                let before = items.len();
                items.retain(|e| e.get("type").and_then(|t| t.as_str()) != Some("bonfire"));
                n += before - items.len();
                for e in items {
                    n += strip(e);
                }
            }
            serde_json::Value::Object(m) => {
                for (_, e) in m.iter_mut() {
                    n += strip(e);
                }
            }
            _ => {}
        }
        n
    }
    assert_eq!(
        strip(&mut quests),
        1,
        "the fixture's one bonfire is removed"
    );
    raw.quests = serde_json::to_string(&quests).unwrap();
    let mut c = parse_campaign(&raw).expect("parses without its bonfire");
    assert!(!delvewright_dsl::validate::declares_checkpoint(&c));
    let without: Vec<String> = codes(&c);
    assert!(!without.iter().any(|c| c == "DW0925"), "{without:?}");
    c.world.content.respawn_wait = Some(RespawnWait {
        seconds: 10,
        alone: false,
        when: None,
    });
    let with: Vec<String> = codes(&c);
    assert_eq!(
        with.iter().filter(|c| *c == "DW0925").count(),
        1,
        "{with:?}"
    );
}

/// What the shipped tree says about a waiting player's answer channels
/// (spec-0077 §5: a waiting player is asked nothing and answers nothing).
#[derive(Debug)]
struct AnswerLock {
    /// Every trigger objective any shipped function declares.
    triggers: std::collections::BTreeSet<String>,
    /// Of those, the ones `rw_lock` does not reset for `@s`.
    unlocked: Vec<String>,
    /// Does `rw_start` lock on entry?
    start_locks: bool,
    /// The tick's lock line, if it is there and not held by a cutscene.
    tick_lock: Option<usize>,
    /// `scoreboard players enable` lines in the tick AFTER the lock line: they
    /// would re-arm a waiting player's channel before the next command lands.
    late_enables: Vec<String>,
    /// `scoreboard players enable` lines outside the tick that do not name `@s`.
    foreign_enables: Vec<(String, String)>,
    /// `scoreboard players enable` lines in `rw_release`.
    release_enables: usize,
}

impl AnswerLock {
    fn holds(&self) -> bool {
        !self.triggers.is_empty()
            && self.unlocked.is_empty()
            && self.start_locks
            && self.tick_lock.is_some()
            && self.late_enables.is_empty()
            && self.foreign_enables.is_empty()
            && self.release_enables == 0
    }
}

/// Read every shipped (`datapack/`) function — the tier a player's server
/// runs; `creator-datapack/` is a creator session's overlay and never ships.
fn answer_lock(out: &BuildOutput) -> AnswerLock {
    let funcs: BTreeMap<String, String> = out
        .iter()
        .filter(|(p, _)| p.starts_with("datapack/") && p.ends_with(".mcfunction"))
        .filter_map(|(p, b)| {
            let name = p.rsplit_once("/function/")?.1.strip_suffix(".mcfunction")?;
            Some((name.to_string(), String::from_utf8_lossy(b).into_owned()))
        })
        .collect();
    let triggers: std::collections::BTreeSet<String> = funcs
        .values()
        .flat_map(|b| b.lines())
        .filter_map(|l| {
            l.trim()
                .strip_prefix("scoreboard objectives add ")?
                .strip_suffix(" trigger")
                .map(str::to_string)
        })
        .collect();
    let lock = funcs.get("rw_lock").map(String::as_str).unwrap_or("");
    let unlocked = triggers
        .iter()
        .filter(|t| {
            !lock
                .lines()
                .any(|l| l == format!("scoreboard players reset @s {t}"))
        })
        .cloned()
        .collect();
    let call = format!("function {NS}:rw_lock");
    let start_locks = funcs
        .get("rw_start")
        .is_some_and(|b| b.lines().any(|l| l == call));
    let tick: Vec<&str> = funcs["tick"].lines().collect();
    let tick_lock = tick
        .iter()
        .position(|l| *l == format!("execute as @a if score @s dw.rwait matches 1.. run {call}"));
    let late_enables = tick
        .iter()
        .skip(tick_lock.map_or(0, |i| i + 1))
        .filter(|l| l.contains("scoreboard players enable "))
        .map(|l| l.to_string())
        .collect();
    let foreign_enables = funcs
        .iter()
        .filter(|(n, _)| n.as_str() != "tick")
        .flat_map(|(n, b)| b.lines().map(move |l| (n, l)))
        .filter(|(_, l)| {
            l.contains("scoreboard players enable ") && !l.contains("scoreboard players enable @s ")
        })
        .map(|(n, l)| (n.clone(), l.to_string()))
        .collect();
    let release_enables = funcs
        .get("rw_release")
        .map_or(0, |b| b.matches("scoreboard players enable").count());
    AnswerLock {
        triggers,
        unlocked,
        start_locks,
        tick_lock,
        late_enables,
        foreign_enables,
        release_enables,
    }
}

/// spec-0077 §5: every trigger objective the shipped tree declares — the
/// class pick, the bonfire, each NPC's dialog, each interact — is locked for a
/// waiting player on entry and on every tick of the wait, after every per-tick
/// re-arm, whether or not a cutscene holds the clock; the release re-arms
/// nothing of its own.
#[test]
fn a_waiting_player_has_every_answer_channel_locked() {
    let out = build(&with_wait(10, false));
    let a = answer_lock(&out);
    println!(
        "answer-lock binding: {} of {} trigger objective(s) reset by rw_lock: {:?}",
        a.triggers.len() - a.unlocked.len(),
        a.triggers.len(),
        a.triggers
    );
    for kind in ["dw.class", "dw.rest", "dw.dlg_", "dw.i_"] {
        assert!(
            a.triggers.iter().any(|t| t.starts_with(kind)),
            "the fixture declares no `{kind}` trigger: {:?}",
            a.triggers
        );
    }
    assert!(a.holds(), "{a:?}");
    // Absent, nothing is locked.
    assert!(
        !build(&fixture()).contains_key(&format!("datapack/data/{NS}/function/rw_lock.mcfunction"))
    );
}

/// The perturbations only the answer-lock check catches: a channel dropped
/// from the lock, the entry lock removed, the tick lock held by a cutscene, and
/// a per-tick re-arm moved after the lock.
#[test]
fn the_answer_lock_check_finds_each_hole() {
    let base = build(&with_wait(10, false));
    let path = |n: &str| format!("datapack/data/{NS}/function/{n}.mcfunction");
    let edit = |n: &str, f: &dyn Fn(&str) -> String| {
        let mut out = base.clone();
        let body = String::from_utf8_lossy(&out[&path(n)]).into_owned();
        let after = f(&body);
        assert_ne!(after, body, "the perturbation of `{n}` changed nothing");
        out.insert(path(n), after.into_bytes());
        answer_lock(&out)
    };

    let dropped = edit("rw_lock", &|b| {
        b.lines()
            .filter(|l| !l.ends_with(" dw.rest"))
            .map(|l| format!("{l}\n"))
            .collect()
    });
    assert_eq!(dropped.unlocked, vec!["dw.rest".to_string()], "{dropped:?}");
    assert!(!dropped.holds());

    let no_entry = edit("rw_start", &|b| {
        b.replace(&format!("function {NS}:rw_lock\n"), "")
    });
    assert!(!no_entry.start_locks && !no_entry.holds());

    let held = edit("tick", &|b| {
        b.replace(
            "execute as @a if score @s dw.rwait matches 1.. run function",
            "execute unless score #cs_live dw.sys matches 1.. as @a if score @s dw.rwait matches 1.. run function",
        )
    });
    assert!(held.tick_lock.is_none() && !held.holds());

    let late = edit("tick", &|b| {
        let enable = b
            .lines()
            .find(|l| l.starts_with("scoreboard players enable @a dw.dlg_"))
            .expect("a per-tick dialog re-arm")
            .to_string();
        let mut out: String = b
            .lines()
            .filter(|l| *l != enable)
            .map(|l| format!("{l}\n"))
            .collect();
        out.push_str(&format!("{enable}\n"));
        out
    });
    assert_eq!(late.late_enables.len(), 1, "{late:?}");
    assert!(!late.holds());
}

/// A cutscene viewer is out of play whether or not the campaign declares a wait:
/// every positional player selector excludes the tag (or stands at an allowed
/// site), the census binds, and an approach trigger carries the exclusion.
#[test]
fn a_campaign_with_no_wait_guards_every_positional_selector() {
    let out = build(&fixture());
    let c = observer::census(&out);
    assert!(c.selectors > 0 && c.guarded > 0, "{c:?}");
    assert!(c.unguarded.is_empty(), "{:?}", c.unguarded);
    let ledger = out
        .get("validation/observer-census.json")
        .expect("the census ledger ships with every build");
    let ledger: serde_json::Value = serde_json::from_slice(ledger).unwrap();
    assert_eq!(ledger["unguarded"], 0);
    let approach: Vec<&str> = text_lines(&out)
        .into_iter()
        .filter(|l| l.contains("if entity @a[distance=..") && l.contains(":trig_"))
        .collect();
    assert!(!approach.is_empty(), "the fixture has no approach trigger");
    for l in approach {
        assert!(l.contains("tag=!dw_cutscene"), "{l}");
    }
}

/// spec-0085's `in` box meets the unconditional census (`DW0926`): a boxed
/// message, sound or item is addressed to the bodies standing in the box, so
/// its selector excludes a cutscene watcher, while a boxed status effect stays
/// at the allowed `status effect` site. Without the exclusion every build that
/// narrates into a box fails the engine's own self-check.
#[test]
fn a_boxed_audience_excludes_the_watcher_but_a_boxed_status_effect_is_allowed() {
    use delvewright_dsl::{StealthZone, Verb};
    let mut c = fixture();
    let zone: StealthZone =
        serde_json::from_value(serde_json::json!({ "anchor": "anchor/gate", "extent": [2, 1, 2] }))
            .unwrap();
    let beat = c.quests.content.quests[0]
        .on_objective_complete
        .values_mut()
        .next()
        .unwrap();
    let mut boxed = 0;
    for e in beat.iter_mut() {
        if matches!(e.verb, Verb::Narrate(..) | Verb::GiveItem { .. }) {
            e.within = Some(zone.clone());
            boxed += 1;
        }
    }
    assert_eq!(boxed, 2, "the fixture's beat narrates and gives an item");
    let mut blind: delvewright_dsl::QuestEffect = serde_json::from_value(serde_json::json!({
        "type": "give-effect", "effect": "minecraft:slowness", "seconds": 3,
        "in": { "anchor": "anchor/gate", "extent": [2, 1, 2] }
    }))
    .unwrap();
    blind.within = Some(zone);
    beat.push(blind);
    let out = build(&c);
    let census = observer::census(&out);
    assert!(census.unguarded.is_empty(), "{:?}", census.unguarded);
    let lines = text_lines(&out);
    let subtitle = lines
        .iter()
        .find(|l| l.contains(" subtitle ") && l.contains("dx="))
        .unwrap_or_else(|| panic!("the boxed narrate"));
    assert!(subtitle.contains(",tag=!dw_cutscene]"), "{subtitle}");
    let give = lines
        .iter()
        .find(|l| l.starts_with("give @a[") && l.contains("dx="))
        .unwrap_or_else(|| panic!("the boxed give-item"));
    assert!(give.contains(",tag=!dw_cutscene]"), "{give}");
    let effect = lines
        .iter()
        .find(|l| l.contains("effect give @a[") && l.contains("minecraft:slowness"))
        .unwrap_or_else(|| panic!("the boxed status effect"));
    assert!(
        !effect.contains("dw_cutscene"),
        "the allowed site: {effect}"
    );
    assert!(
        census.allowed.get("status effect").copied().unwrap_or(0) > 0,
        "{census:?}"
    );
}
