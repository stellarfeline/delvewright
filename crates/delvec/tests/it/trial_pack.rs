//! **A play has a trial pack** (spec-0149 round 2): the build writes, for
//! every play it performs, a pack under `trials/<kebab>/` and a row of
//! `validation/trial-plan.json`; the pack's files hash to the row; no path
//! of the pack is one of the delve's; every line passes the one walk; two
//! builds write the same bytes; the key moves with what was tried and with
//! nothing else; a step no trial can perform is refused at validate
//! (`DW1164`).
//!
//! Every campaign is the hello-world fixture of `play_proof` with its play.

use crate::content_copy::{build, diags, run, tree};
use crate::play_proof::{CLAUSE, campaign, the_play};

use std::collections::BTreeMap;
use std::path::Path;

use delvec::compiler::plan::RUN_OUT_MARGIN_TICKS;
use delvec::compiler::trial::pack;
use serde_json::{Value, json};

/// One build's tree and printed text.
struct Built {
    ok: bool,
    text: String,
    files: BTreeMap<String, Vec<u8>>,
}

impl Built {
    fn json(&self, rel: &str) -> Value {
        self.files
            .get(rel)
            .and_then(|b| serde_json::from_slice(b).ok())
            .unwrap_or(Value::Null)
    }

    fn plan(&self) -> Value {
        self.json(pack::PLAN)
    }

    fn row(&self) -> Value {
        self.plan()["trials"][0].clone()
    }

    fn pack(&self, kebab: &str) -> BTreeMap<String, Vec<u8>> {
        let root = format!("{}/{kebab}/", pack::TRIALS);
        self.files
            .iter()
            .filter(|(k, _)| k.starts_with(&root))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }
}

fn built(dir: &Path) -> Built {
    let out = dir.with_extension("out");
    let _ = std::fs::remove_dir_all(&out);
    let o = build(dir, &out);
    let text = String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr);
    Built {
        ok: o.status.success(),
        text,
        files: if out.is_dir() {
            tree(&out)
        } else {
            BTreeMap::new()
        },
    }
}

fn green(name: &str, play: Value, edit: impl FnOnce(&mut Value)) -> Built {
    let b = built(&campaign(&format!("trial-{name}"), play, CLAUSE, edit));
    assert!(b.ok, "the build refused:\n{}", b.text);
    b
}

/// **Criterion 4, on the hello-world play**: one pack, one row, the files
/// hash to the row, the pack shadows nothing of the delve, every line
/// passes the walk, the manifest names every file, and the test is the one
/// the row names.
#[test]
fn a_play_has_a_trial_pack() {
    let b = green("pack", the_play(), |_| {});
    let plan = b.plan();
    assert_eq!(plan["stated"], 1, "{plan}");
    assert_eq!(plan["trials"].as_array().map(Vec::len), Some(1));
    assert_eq!(
        plan["instrument"],
        delvec::compiler::trial::INSTRUMENT.to_json()
    );
    let row = b.row();
    assert_eq!(row["play"], "play/run-the-laps");
    assert_eq!(row["pack"], "trials/run-the-laps");
    assert_eq!(row["test"], "dw_trial:run-the-laps");
    let plays = b.json("validation/plays.json");
    assert_eq!(row["premise"], plays["plays"][0]["premise"]);
    let files = b.pack("run-the-laps");
    println!("trial pack: {} file(s)", files.len());
    assert!(!files.is_empty());
    assert_eq!(
        row["trial_sha256"].as_str().unwrap(),
        pack::trial_sha256(&files)
    );
    assert_eq!(
        row["key"].as_str().unwrap(),
        pack::key(
            row["premise"].as_str().unwrap(),
            row["trial_sha256"].as_str().unwrap(),
            &delvec::compiler::trial::INSTRUMENT
        )
    );
    // Nothing of the pack shadows the delve's datapack. Two paths are shared
    // by every pack and do not shadow: `pack.mcmeta`, each pack's own, and a
    // function tag, which the game merges unless it says `replace` (the
    // pack's say nothing of it).
    let mut shared = Vec::new();
    for (k, v) in &files {
        let rest = k.strip_prefix("trials/run-the-laps/").unwrap();
        if !b.files.contains_key(&format!("datapack/{rest}")) {
            continue;
        }
        let merged = rest.starts_with("data/minecraft/tags/function/")
            && serde_json::from_slice::<Value>(v)
                .unwrap()
                .get("replace")
                .is_none();
        assert!(rest == "pack.mcmeta" || merged, "{k} shadows the delve");
        shared.push(rest.to_string());
    }
    println!("paths shared with the delve, none shadowing: {shared:?}");
    // The manifest names every file.
    let manifest = b.json("manifest.json");
    for k in files.keys().chain([&pack::PLAN.to_string()]) {
        assert!(
            manifest["outputs"].get(k).is_some(),
            "the manifest does not name {k}"
        );
    }
    let walked = pack::walk(&files).expect("every generated line passes the walk");
    println!("lines walked: {walked}");
    assert!(walked > 0);
    let test = String::from_utf8(
        files["trials/run-the-laps/data/dw_trial/test/run-the-laps.mcfunction"].clone(),
    )
    .unwrap();
    // The phases and the forms of §4 for the play's kinds.
    for want in [
        "# @dummy",
        "# @skyaccess true",
        "await score #placed dw.sys matches 1",
        "gamerule minecraft:random_tick_speed 0",
        "function dw_trial:run-the-laps/establish",
        "gamemode adventure @s",
        "item replace entity @s weapon.offhand with minecraft:air",
        "function dw_trial:run-the-laps/copy",
        "run tp @s ",
        "run rotate @s facing ",
        "function dw_trial:run-the-laps/hold_0",
        "run dummy @s use block ",
        "await delay 10t",
        "await score #latch dw.trial matches 1..2",
    ] {
        assert!(test.contains(want), "the test lacks `{want}`:\n{test}");
    }
    // The line table: each line it names is a failing line of the test.
    let lines: Vec<&str> = test.lines().collect();
    let table = row["lines"].as_array().unwrap();
    let mut codes: BTreeMap<String, usize> = BTreeMap::new();
    for l in table {
        let n = l["line"].as_u64().unwrap() as usize;
        let text = lines[n - 1];
        assert!(
            text.contains(" assert ") || text.contains(" fail ") || text.starts_with("await "),
            "line {n} is no failing line: {text}"
        );
        *codes
            .entry(l["code"].as_str().unwrap().to_string())
            .or_default() += 1;
    }
    println!("line table: {codes:?}");
    for c in ["DW1168", "DW1170", "DW1177", "DW1178"] {
        assert!(codes.contains_key(c), "no line is {c}");
    }
    // The watch compares cells, and DW1169 names each.
    assert!(
        row["watch"]["compared"].as_u64().unwrap() > 0,
        "{}",
        row["watch"]
    );
    assert_eq!(
        codes.get("DW1169").copied().unwrap_or(0) as u64,
        row["watch"]["compared"].as_u64().unwrap()
    );
    let line = b
        .text
        .lines()
        .find(|l| l.contains("trial packs:"))
        .expect("the build prints the trial binding");
    println!("{line}");
    assert!(line.contains("trial packs: 1 of 1 play(s)"));
}

/// **An outcome not held names what the trial observed** (spec-0149 §11):
/// every line of the outcome phase that refuses `then` names the step after
/// which its window opened, the play's last, and never an input step the
/// outcome may not rest on; whether the game took each input is recorded in
/// PackTest's sentence, never as the step the row names.
#[test]
fn an_outcome_not_held_names_the_step_its_window_follows() {
    let b = green("outcome", the_play(), |_| {});
    let row = b.row();
    let last = row["steps"].as_array().unwrap().len() - 1;
    let outcome: Vec<&Value> = row["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| l["arm"].as_str().unwrap().starts_with("then did not hold"))
        .collect();
    println!(
        "outcome lines: {} over {} step(s), the last {last}",
        outcome.len(),
        last + 1
    );
    // One line per input not taken, and one with every input taken.
    assert!(outcome.len() >= 2, "{outcome:?}");
    for l in &outcome {
        assert_eq!(l["code"], "DW1168", "{l}");
        assert_eq!(
            l["step"],
            json!(last),
            "an outcome line names another step: {l}"
        );
    }
}

/// A play that uses the block `prop` on the latch three times, the block laid
/// by the keeper's talk in front of it.
fn thrice(name: &str, prop: &str) -> Built {
    let mut p = the_play();
    p["steps"] = json!([
        {"do": "use-block", "at": "anchor/latch"},
        {"do": "wait", "ticks": 5},
        {"do": "use-block", "at": "anchor/latch"},
        {"do": "wait", "ticks": 5},
        {"do": "use-block", "at": "anchor/latch"},
    ]);
    let prop = prop.to_string();
    green(name, p, move |q| {
        q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "type": "set-block", "anchor": "anchor/latch", "block": prop,
                "happening": {"text": "a leaf is hung", "verb": "arrives"},
            }));
    })
}

/// **A block is found in full until the play uses it, and then by what a use
/// leaves alone**: the bind and the first use assert the whole state, so a
/// door that already stands open before the play is red; every later use
/// asserts the id and each property a use does not set, so a door shut or
/// open is found, and no door, another block and a door turned are not.
#[test]
fn a_block_used_again_is_asserted_by_what_a_use_leaves_alone() {
    for (name, prop, full, kept) in [
        (
            "door-thrice",
            "minecraft:oak_door[facing=north,half=lower,hinge=left,open=false,powered=false]",
            "minecraft:oak_door[facing=north,half=lower,hinge=left,open=false,powered=false]",
            "minecraft:oak_door[facing=north,half=lower,hinge=left,powered=false]",
        ),
        (
            "lever-thrice",
            "minecraft:lever[face=floor,facing=north,powered=false]",
            "minecraft:lever[face=floor,facing=north,powered=false]",
            "minecraft:lever[face=floor,facing=north]",
        ),
    ] {
        let b = thrice(name, prop);
        let test = String::from_utf8(
            b.pack("run-the-laps")["trials/run-the-laps/data/dw_trial/test/run-the-laps.mcfunction"]
                .clone(),
        )
        .unwrap();
        let lines: Vec<&str> = test.lines().collect();
        let row = b.row();
        let found = |arm: &str| -> Vec<(Value, String)> {
            row["lines"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|l| l["arm"] == arm)
                .map(|l| {
                    assert_eq!(l["code"], "DW1177", "{l}");
                    let text = lines[l["line"].as_u64().unwrap() as usize - 1];
                    let block = text.split_whitespace().last().unwrap();
                    (l["step"].clone(), block.to_string())
                })
                .collect()
        };
        assert_eq!(
            found("an act's target is not present"),
            [
                (json!(0), full.to_string()),
                (json!(2), kept.to_string()),
                (json!(4), kept.to_string()),
            ],
            "{name}"
        );
        assert!(
            found("a stands cell is not the block the build hashed")
                .iter()
                .any(|(_, b)| b == full),
            "{name}: the bind does not hold the whole state"
        );
    }
}

/// **Determinism**: two builds write the same packs and the same plan.
#[test]
fn two_builds_write_one_pack() {
    let a = green("twice-a", the_play(), |_| {});
    let b = green("twice-b", the_play(), |_| {});
    assert_eq!(a.pack("run-the-laps"), b.pack("run-the-laps"));
    assert_eq!(a.plan(), b.plan());
}

/// The quests document with `obj/mid`, a reach at the latch after
/// `obj/talk`, made the step `after` names.
fn with_mid(after_mid: bool) -> impl FnOnce(&mut Value) {
    move |q: &mut Value| {
        let objs = q["content"]["quests"][0]["objectives"]
            .as_array_mut()
            .unwrap();
        let mid = json!({
            "type": "reach-anchor", "id": "obj/mid", "anchor": "anchor/latch", "radius": 1,
            "title": "Stand at the latch", "hint": "By the keeper's latch.",
            "happening": {"text": "the party completes obj/mid", "verb": "arrives"},
        });
        if after_mid {
            let mut m = mid;
            m["after"] = json!(["obj/exit"]);
            objs.push(m);
        } else {
            let mut m = mid;
            m["after"] = json!(["obj/talk"]);
            objs[1]["after"] = json!(["obj/mid"]);
            objs.insert(1, m);
        }
    }
}

/// **Criterion 6, the path's two perturbations**: an objective added in
/// front of the play moves the test's bytes and the key and leaves the
/// premise; one added after it moves none of the three.
#[test]
fn the_key_moves_with_the_establishment_and_nothing_after() {
    let base = green("key-base", the_play(), |_| {}).row();
    let before = green("key-before", the_play(), with_mid(false)).row();
    let after = green("key-after", the_play(), with_mid(true)).row();
    for (what, r) in [("in front", &before), ("after", &after)] {
        println!(
            "an objective {what}: premise {} trial {} key {}",
            r["premise"] != base["premise"],
            r["trial_sha256"] != base["trial_sha256"],
            r["key"] != base["key"]
        );
    }
    assert_eq!(before["premise"], base["premise"]);
    assert_ne!(before["trial_sha256"], base["trial_sha256"]);
    assert_ne!(before["key"], base["key"]);
    assert_eq!(after["premise"], base["premise"]);
    assert_eq!(after["trial_sha256"], base["trial_sha256"]);
    assert_eq!(after["key"], base["key"]);
}

/// **Criterion 6, the premise's perturbations reach the key**: a word of the
/// play and a clause of its condition each move the premise and the key.
#[test]
fn a_moved_premise_moves_the_key() {
    let base = green("prem-base", the_play(), |_| {}).row();
    let mut p = the_play();
    p["within"] = json!(21);
    let word = green("prem-word", p, |_| {}).row();
    let clause = built(&campaign(
        "trial-prem-clause",
        the_play(),
        "if score #laps own.race matches 4..",
        |_| {},
    ));
    assert!(clause.ok, "{}", clause.text);
    for (what, r) in [("a word of the play", &word), ("a clause", &clause.row())] {
        assert_ne!(r["premise"], base["premise"], "{what} moves the premise");
        assert_ne!(r["key"], base["key"], "{what} moves the key");
    }
}

/// The ticks of the test's one settle (`await delay <S>t` after the
/// establishment).
fn settle_of(b: &Built) -> u32 {
    let test = String::from_utf8(
        b.files["trials/run-the-laps/data/dw_trial/test/run-the-laps.mcfunction"].clone(),
    )
    .unwrap();
    let lines: Vec<&str> = test.lines().collect();
    let est = lines
        .iter()
        .position(|l| l.contains("function dw_trial:run-the-laps/establish"))
        .expect("the test runs the establishment");
    lines[est..]
        .iter()
        .find_map(|l| {
            l.strip_prefix("await delay ")?
                .strip_suffix('t')?
                .parse()
                .ok()
        })
        .expect("a settle follows the establishment")
}

/// **The settle waits out what the establishment starts** (spec-0149 §3):
/// a cutscene the objective in front of the play fires, with no ending
/// behind it, holds the body until its `cs_end`; the test waits for that
/// tick before it binds, so the body is out of the cutscene. Placed
/// directly and inside a `sequence`, so the timeline's offset counts too.
#[test]
fn the_settle_waits_out_a_cutscene_the_establishment_starts() {
    let plain = green("settle-base", the_play(), |_| {});
    let base = settle_of(&plain);
    let cutscene = json!({
        "type": "cutscene", "subject": "landscape", "seconds": 3,
        "path": [{"anchor": "anchor/exit", "offset": [-2, 2, 0]},
                 {"anchor": "anchor/exit", "offset": [2, 2, 0]}],
    });
    let end = delvec::compiler::link::cutscene_end_offset(
        &serde_json::from_value(cutscene.clone()).unwrap(),
    )
    .unwrap();
    let with = |effect: Value| {
        move |q: &mut Value| {
            q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
                .as_array_mut()
                .unwrap()
                .push(effect);
        }
    };
    let shown = green("settle-direct", the_play(), with(cutscene.clone()));
    let direct = settle_of(&shown);
    let delayed = green(
        "settle-sequence",
        the_play(),
        with(json!({"type": "sequence", "steps": [{"at_ticks": 40, "effects": [cutscene]}]})),
    );
    let later = settle_of(&delayed);
    println!(
        "settle: {base} with nothing scheduled; {direct} after a cutscene ending at tick {end}; \
         {later} after the same at tick 40 of a sequence"
    );
    assert_eq!(base, RUN_OUT_MARGIN_TICKS);
    assert_eq!(direct, end + RUN_OUT_MARGIN_TICKS);
    assert_eq!(later, 40 + end + RUN_OUT_MARGIN_TICKS);
    // The bot, which walks the steps in front of the play, is told the same
    // ticks, counted from the step that starts them; nothing where nothing
    // runs on.
    assert_eq!(runs_out_of(&plain), None);
    for (b, settle) in [(&shown, direct), (&delayed, later)] {
        let (play, rows) = runs_out_of(b).expect("the play's step states what runs on");
        let talk = b.json("critical-path.json")["steps"]
            .as_array()
            .unwrap()
            .iter()
            .position(|s| s["objective"] == "obj/talk")
            .expect("the path talks");
        assert!(talk < play);
        assert_eq!(rows, json!([{ "step": talk, "ticks": settle }]));
    }
}

/// **A scene the delve's own tick starts is waited out too**: it is in no
/// step's schedule, so after each stretch the test waits until the body is out
/// of a cutscene, before the next stretch and before the play; the test's time
/// carries every scene the campaign declares.
#[test]
fn the_stage_waits_for_a_scene_the_tick_starts() {
    let scene = json!({
        "type": "cutscene", "subject": "landscape", "seconds": 3,
        "path": [{"anchor": "anchor/exit", "offset": [-2, 2, 0]},
                 {"anchor": "anchor/exit", "offset": [2, 2, 0]}],
    });
    let length = delvec::compiler::link::cutscene_end_offset(
        &serde_json::from_value(scene.clone()).unwrap(),
    )
    .unwrap();
    // The scene hangs on the end of the quest, which the play is in front of:
    // no step of the establishment starts it.
    let elsewhere = |q: &mut Value| {
        let done = &mut q["content"]["quests"][0]["on_complete"];
        match done.as_array_mut() {
            Some(list) => list.push(scene),
            None => *done = json!([scene]),
        }
    };
    let text = |b: &Built| {
        String::from_utf8(
            b.pack("run-the-laps")["trials/run-the-laps/data/dw_trial/test/run-the-laps.mcfunction"]
                .clone(),
        )
        .unwrap()
    };
    let timeout = |t: &str| -> u32 {
        t.lines()
            .find_map(|l| l.strip_prefix("# @timeout "))
            .unwrap()
            .parse()
            .unwrap()
    };
    let plain = text(&green("scene-none", the_play(), |_| {}));
    let with = text(&green("scene-elsewhere", the_play(), elsewhere));
    assert_eq!(timeout(&with), timeout(&plain) + length);
    let lines: Vec<&str> = with.lines().collect();
    let stretches: Vec<usize> = (0..lines.len())
        .filter(|&i| lines[i].contains("/establish_"))
        .collect();
    assert!(!stretches.is_empty());
    for i in &stretches {
        assert!(lines[i + 1].starts_with("await delay "), "{}", lines[i + 1]);
        assert_eq!(lines[i + 2], "await entity @s[tag=!dw_cutscene]");
    }
    println!("{} stretch(es), each waits for the scene", stretches.len());
}

/// The tick, counted from the first stretch of the establishment, at which the
/// test calls each of the delve's functions before the play, and the tick the
/// last wait ends.
fn staged(b: &Built) -> (Vec<(u32, String)>, u32) {
    let pack = b.pack("run-the-laps");
    let read =
        |rel: &str| String::from_utf8(pack[&format!("trials/run-the-laps/{rel}")].clone()).unwrap();
    let mut tick = 0;
    let mut end = 0;
    let mut calls = Vec::new();
    for l in read("data/dw_trial/test/run-the-laps.mcfunction").lines() {
        if let Some((_, name)) = l.split_once("run function dw_trial:run-the-laps/establish_") {
            let est = read(&format!(
                "data/dw_trial/function/run-the-laps/establish_{name}.mcfunction"
            ));
            calls.extend(
                est.lines()
                    .filter_map(|e| Some((tick, e.split_once("run function ")?.1.to_string()))),
            );
        } else if let Some(n) = l.strip_prefix("await delay ") {
            tick += n.strip_suffix('t').unwrap().parse::<u32>().unwrap();
            end = tick;
        } else if l.contains("#setting dw.trial 0") {
            return (calls, end);
        }
    }
    panic!("the test never ends the setting of the stage");
}

/// The tick `staged` calls the completion of `obj`.
fn done_at(calls: &[(u32, String)], obj: &str) -> u32 {
    let want = format!(":complete_o_{obj}");
    let at: Vec<u32> = calls
        .iter()
        .filter(|(_, f)| f.ends_with(&want))
        .map(|(t, _)| *t)
        .collect();
    assert_eq!(at.len(), 1, "{obj}: {calls:?}");
    at[0]
}

/// The quests document with `obj/mid` in front of the play, `limit` its
/// window where one is given, and two writes that meet at the latch: the
/// talk's, `after` ticks late, and `obj/mid`'s own.
fn two_writes(after: u32, limit: Option<u32>) -> impl FnOnce(&mut Value) {
    move |q: &mut Value| {
        with_mid(false)(q);
        let quest = &mut q["content"]["quests"][0];
        if let Some(ticks) = limit {
            quest["objectives"][1]["limit"] = json!({ "ticks": ticks });
        }
        let write =
            |block: &str| json!({"type": "set-block", "anchor": "anchor/latch", "block": block});
        let bundles = &mut quest["on_objective_complete"];
        bundles["obj/talk"].as_array_mut().unwrap().push(json!({
            "type": "sequence",
            "steps": [{"at_ticks": after, "effects": [write("minecraft:light")]}],
        }));
        bundles["obj/mid"] = json!([write("minecraft:air")]);
    }
}

/// **What a step starts has run out before the next step is made** (spec-0149
/// §3): the talk writes the latch's cell late, `obj/mid` writes it at once,
/// and the write that stands at the play is `obj/mid`'s, as in play. Where the
/// talk writes nothing late, the two steps share a tick.
#[test]
fn a_step_has_run_out_before_the_next_is_made() {
    let late = 40;
    let (calls, end) = staged(&green("stage-late", the_play(), two_writes(late, None)));
    let (talk, mid) = (done_at(&calls, "talk"), done_at(&calls, "mid"));
    println!(
        "talk at {talk}, its write at {}, mid at {mid}, the play from {end}",
        talk + late
    );
    assert!(
        mid > talk + late,
        "the talk's late write lands on mid's: {calls:?}"
    );
    assert_eq!(mid, talk + late + RUN_OUT_MARGIN_TICKS);
    assert_eq!(end, mid + RUN_OUT_MARGIN_TICKS);
    let (calls, end) = staged(&green("stage-plain", the_play(), with_mid(false)));
    assert_eq!(done_at(&calls, "talk"), done_at(&calls, "mid"));
    assert_eq!(end, RUN_OUT_MARGIN_TICKS);
}

/// **A window is kept**: the wait in front of a limited objective is made
/// where its window holds it, and where it does not, the objective is
/// completed inside the window and what still runs is waited for after it.
#[test]
fn a_wait_never_outlasts_a_limited_objective() {
    let late = 60;
    let margin = RUN_OUT_MARGIN_TICKS;
    let (calls, end) = staged(&green(
        "stage-wide",
        the_play(),
        two_writes(late, Some(600)),
    ));
    let (talk, mid) = (done_at(&calls, "talk"), done_at(&calls, "mid"));
    assert_eq!((mid - talk, end - mid), (late + margin, margin));
    let (calls, end) = staged(&green(
        "stage-tight",
        the_play(),
        two_writes(late, Some(40)),
    ));
    let (talk, mid) = (done_at(&calls, "talk"), done_at(&calls, "mid"));
    println!("in a window of 40: talk at {talk}, mid at {mid}, the play from {end}");
    assert_eq!((mid - talk, end - mid), (0, late + margin));
}

/// **Nothing hurts the body while the stage is set, and everything may once
/// the play begins** (spec-0149 §3): the cover is given with the first
/// stretch and again on every tick the stage is being set; the last wait ends
/// it; it lasts a second, the control interval is a second, and the test
/// refuses to make the first step while any of it stands. The body's death is
/// asked at the bind and after every step.
#[test]
fn the_cover_is_gone_before_the_first_step() {
    let b = green("cover", the_play(), two_writes(40, None));
    let pack = b.pack("run-the-laps");
    let read =
        |rel: &str| String::from_utf8(pack[&format!("trials/run-the-laps/{rel}")].clone()).unwrap();
    let cover = "effect give @s minecraft:resistance 1 100 true";
    let given: Vec<&String> = pack
        .iter()
        .filter(|(_, v)| String::from_utf8_lossy(v).contains("minecraft:resistance 1"))
        .map(|(k, _)| k)
        .collect();
    assert_eq!(given.len(), 2, "{given:?}");
    let fns = "data/dw_trial/function/run-the-laps";
    assert!(read(&format!("{fns}/establish_0.mcfunction")).contains(cover));
    let tick = read(&format!("{fns}/tick.mcfunction"));
    assert!(
        tick.contains(&format!(
            "execute if score #setting dw.trial matches 1 as @a[tag=dw_trial_body,limit=1] run {cover}"
        )),
        "{tick}"
    );
    let test = read("data/dw_trial/test/run-the-laps.mcfunction");
    let lines: Vec<&str> = test.lines().collect();
    let at = |needle: &str| {
        let hits: Vec<usize> = (0..lines.len())
            .filter(|&i| lines[i].contains(needle))
            .collect();
        assert_eq!(hits.len(), 1, "{needle}: {hits:?}");
        hits[0]
    };
    let ended = at("scoreboard players set #setting dw.trial 0");
    let control = (ended..lines.len())
        .find(|&i| lines[i] == format!("await delay {}t", pack::CONTROL_TICKS))
        .expect("a control interval follows the stage");
    let refused = at("the body is still covered");
    let first = (0..lines.len())
        .find(|&i| lines[i].contains("run tp @s "))
        .expect("the body is stood where the play starts");
    println!("ended at line {ended}, control {control}, refused {refused}, first step {first}");
    assert!(ended < control && control < refused && refused < first);
    let last_setting = lines
        .iter()
        .rposition(|l| l.contains("/establish_"))
        .unwrap();
    assert!(last_setting < ended);
    // Each step of the play still asks after the body's death.
    let row = b.row();
    let died = row["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| l["arm"] == "the body died")
        .count();
    assert_eq!(died, row["steps"].as_array().unwrap().len());
}

/// **A trigger the game has fired of itself is not fired again**: while a
/// stage waits, the delve's own tick fires a `when` trigger whose condition
/// the story brought about. A `once` trigger's drive reads its sentinel, a
/// repeatable `when` trigger's the latch that stands while its condition
/// holds, for the party or for the member; a repeatable press keeps nothing.
/// Two firings in one tick are both made.
#[test]
fn a_trigger_the_game_has_fired_is_not_fired_again() {
    use delvec::compiler::plan::{Drive, Plan, Step, WhenOf, establish, stages};
    use delvec::compiler::registry::PrefabRegistry;
    let when = |id: &str, once: bool, condition: &str| {
        json!({"id": id, "once": once, "on": {"on": "when", "condition": condition},
               "effects": [{"type": "narrate", "text": "It is so."}]})
    };
    let mut q: Value = serde_json::from_str(&crate::content_space::quests_doc(
        crate::content_space::OPEN,
        "anchor/exit",
        "",
    ))
    .unwrap();
    q["content"]["conditions"] = json!([
        {"id": "condition/ours", "subject": "party", "test": [CLAUSE]},
        {"id": "condition/mine", "subject": "player", "test": ["if entity @s[tag=own.mark]"]},
    ]);
    q["content"]["triggers"] = json!([
        when("trigger/first", true, "condition/ours"),
        when("trigger/each", false, "condition/ours"),
        when("trigger/own", false, "condition/mine"),
        {"id": "trigger/press", "at": "anchor/latch", "once": false, "on": {"on": "use"},
         "effects": [{"type": "narrate", "text": "A click."}]},
    ]);
    let mut c = crate::content_space::parse_hw(&q.to_string());
    delvec::compiler::condition::install(&mut c);
    let prefabs = PrefabRegistry::load_dir(&crate::common::prefabs_dir()).unwrap();
    let plan = Plan::build(&c, &prefabs).unwrap();
    let step = |id: &str| Step::When {
        of: WhenOf::Trigger(id.to_string()),
        place: None,
        pos: None,
        items: Vec::new(),
        hand: None,
        sets: Vec::new(),
    };
    let steps: Vec<Step> = [
        "trigger/first",
        "trigger/each",
        "trigger/each",
        "trigger/own",
    ]
    .iter()
    .map(|t| step(t))
    .collect();
    let lines = |settled: u32| -> Vec<String> {
        stages(&plan, &steps, steps.len(), &BTreeMap::new(), &|_| settled)
            .iter()
            .flat_map(|s| establish("ns", "@s", &s.drives))
            .collect()
    };
    let first =
        "execute as @s unless score #trig_first dw.sys matches 1 run function ns:when_first";
    let each = "execute as @s unless score #wh_each dw.sys matches 1 run function ns:when_each";
    let own = "execute as @s unless entity @s[tag=dw_wh_own] run function ns:when_own";
    assert_eq!(lines(30), [first, each, each, own]);
    assert_eq!(
        lines(0),
        [first, each, "execute as @s run function ns:when_each", own]
    );
    assert_eq!(
        delvec::compiler::plan::trigger_drive(&c, "trigger/press", false),
        Drive::Trigger {
            function: "trig_press".to_string(),
            unless_fired: None
        }
    );
}

/// The index of the exported path's one play step, and its `runs_out`.
fn runs_out_of(b: &Built) -> Option<(usize, Value)> {
    let path = b.json("critical-path.json");
    let steps = path["steps"].as_array().unwrap();
    let at = steps
        .iter()
        .position(|s| s["of"]["play"].is_string())
        .expect("the path performs the play");
    Some((at, steps[at].get("runs_out")?.clone()))
}

/// **No play, no pack**: the plan states zero and holds no row; no file
/// under `trials/`.
#[test]
fn no_play_no_pack() {
    let dir = crate::content_copy::campaign("trial-none", &[]);
    let b = built(&dir);
    assert!(b.ok, "{}", b.text);
    assert_eq!(b.plan()["stated"], 0);
    assert_eq!(b.plan()["trials"], json!([]));
    assert!(!b.files.keys().any(|k| k.starts_with("trials/")));
}

/// **Criterion 3**: each arm of `DW1164` is raised at its step by `delvec
/// validate`, and is silent on the same step granted and on the repair.
#[test]
fn a_step_no_trial_can_perform_is_refused_where_it_is_written() {
    let codes = |play: Value| {
        let dir = campaign("trial-1164", play, CLAUSE, |_| {});
        let o = run("validate", &dir, &[]);
        diags(&o)
            .into_iter()
            .filter(|(c, _, _)| c == "DW1164")
            .map(|(_, p, m)| (p, m))
            .collect::<Vec<_>>()
    };
    let with = |step: Value| {
        let mut p = the_play();
        p["steps"].as_array_mut().unwrap().insert(3, step);
        p
    };
    let held = codes(with(
        json!({"do": "use-item", "item": "minecraft:iron_sword", "for": 20}),
    ));
    println!("held use: {held:?}");
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].0, "/content/plays/0/steps/3");
    assert!(held[0].1.contains("held `for` ticks"));
    let granted = codes(with(json!({
        "do": "use-item", "item": "minecraft:iron_sword", "for": 20, "granted": true,
        "yields": {"item": "minecraft:stick", "count": 1}
    })));
    assert!(granted.is_empty(), "{granted:?}");
    let repaired = codes(with(
        json!({"do": "use-item", "item": "minecraft:iron_sword"}),
    ));
    assert!(repaired.is_empty(), "{repaired:?}");
    let mut saddle = the_play();
    let steps = saddle["steps"].as_array_mut().unwrap();
    steps.push(json!({"do": "mount", "vehicle": "vehicle/raft"}));
    steps.push(json!({"do": "jump"}));
    steps.push(json!({"do": "dismount"}));
    let jumped = codes(saddle);
    println!("mounted jump: {jumped:?}");
    assert_eq!(jumped.len(), 1);
    assert_eq!(jumped[0].0, "/content/plays/0/steps/6");
    assert!(jumped[0].1.contains("in the saddle"));
}

/// spec-0156: a play states an answer. The trial's body has a class, so it is
/// asked; the step fails where the question never came (`DW1168`), and the
/// exported path carries the command a click runs.
#[test]
fn a_play_answers_the_question_its_act_asks() {
    let play = |says: &str| {
        let mut p = the_play();
        p["steps"] = json!([
            {"do": "use-block", "at": "anchor/latch"},
            {"do": "answer", "confirm": "confirm/the-latch", "says": says},
            {"do": "wait", "ticks": 10},
        ]);
        p
    };
    let edit = |q: &mut Value| {
        q["content"]["confirms"] = json!([
            {"id": "confirm/the-latch", "question": "Lift the latch?", "yes": "Lift it",
             "no": "Leave it"},
        ]);
        q["content"]["triggers"] = json!([{
            "id": "trigger/latch", "on": {"on": "use"}, "at": "anchor/latch",
            "prop": {"block": "minecraft:bell"},
            "answers": {"done": "It is up already."},
            "confirm": "confirm/the-latch",
            "effects": [{"type": "narrate", "text": "It lifts.", "style": "chat"}],
        }]);
    };
    for (says, value) in [("yes", 2), ("no", 3)] {
        let b = green(&format!("answer-{says}"), play(says), edit);
        let pack: String = b
            .pack("run-the-laps")
            .values()
            .map(|v| String::from_utf8_lossy(v).into_owned())
            .collect();
        assert!(pack.contains("dw.classed 1"), "{pack}");
        assert!(
            pack.contains(&format!("trigger dw.cf set {value}")),
            "{pack}"
        );
        assert!(pack.contains("#cf_open"), "{pack}");
        let path = b.json("critical-path.json").to_string();
        assert!(
            path.contains(&format!(
                r#""commands":["/trigger dw.cf set {value}"],"confirm":"confirm/the-latch","do":"answer""#
            )),
            "{path}"
        );
    }
}
