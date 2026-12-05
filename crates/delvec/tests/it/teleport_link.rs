//! spec-0083 — **the route proof takes a teleport as a link.**
//!
//! `tests/fixtures/ferry` is the primary: one area, two places with a solid wall
//! between them and no walk across, a near hull the party boards
//! (`obj/board`), and one `use` trigger, `once: false`, whose `teleport` carries
//! whoever stands in the hull onto the far landing. Every probe below is that
//! primary plus one declared edit, built through the real `delvec build` entry
//! point, so the validation funnel (`DW0933`, `DW0934`) and the build
//! (`DW0311`, `DW0932`) are each reached the way an author reaches them.
//!
//! The piece is synthesised here ([`ferry_prefabs`]) rather than drawn from the
//! content library: the property under test is "two places no walk joins", and
//! a piece that holds it by construction is the only one whose geometry a
//! reader can check from this file.

use crate::common;

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

use common::ferry::ferry_prefabs;

/// A private copy of the primary with `quests.json` edited by `patch`.
fn campaign(who: &str, patch: impl FnOnce(&mut Value)) -> PathBuf {
    let src = common::compiler_fixtures_dir().join("ferry");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("teleport-link-{who}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for f in common::STAGE_FILES {
        std::fs::copy(src.join(f), dir.join(f)).unwrap();
    }
    common::patch_file(&dir.join("quests.json"), patch);
    dir
}

/// What one `delvec build` run said.
struct Run {
    status: i32,
    stderr: String,
    out: PathBuf,
}

impl Run {
    fn green(&self) -> &Self {
        assert_eq!(self.status, 0, "expected a green build:\n{}", self.stderr);
        self
    }

    fn refused(&self, code: &str) -> String {
        assert_ne!(self.status, 0, "expected {code}, got a green build");
        let line = self
            .stderr
            .lines()
            .find(|l| l.starts_with(code) && l.contains("[error]"))
            .unwrap_or_else(|| panic!("expected {code}:\n{}", self.stderr));
        line.to_string()
    }

    fn json(&self, rel: &str) -> Value {
        serde_json::from_str(
            &std::fs::read_to_string(self.out.join(rel))
                .unwrap_or_else(|e| panic!("{rel}: {e}\n{}", self.stderr)),
        )
        .unwrap()
    }
}

fn build(dir: &Path) -> Run {
    let out = dir.with_extension("out");
    let _ = std::fs::remove_dir_all(&out);
    let o = Command::new(env!("CARGO_BIN_EXE_delvec"))
        .arg("build")
        .arg(dir)
        .arg("--out")
        .arg(&out)
        .arg("--prefabs")
        .arg(ferry_prefabs())
        .output()
        .expect("delvec runs");
    Run {
        status: o.status.code().unwrap_or(-1),
        // Validation refusals print on stdout and build refusals on stderr;
        // a reader of the run reads both.
        stderr: format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        ),
        out,
    }
}

fn trigger_mut(q: &mut Value) -> &mut Value {
    &mut q["content"]["triggers"][0]
}

/// The trigger step that carries, from `critical-path.json`.
pub(crate) fn carrying_step(path: &Value) -> Option<Value> {
    path["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| crate::common::kind_of(s) == "trigger" && s.get("transport").is_some())
        .cloned()
}

#[test]
fn a_link_is_a_leg_and_the_path_takes_it() {
    let run = build(&campaign("primary", |_| {}));
    run.green();
    let path = run.json("critical-path.json");
    let step = carrying_step(&path).expect("a trigger step carries the party");
    assert_eq!(crate::common::id_of(&step), Some("trigger/tiller"));
    // The world origin of the one area is the area's own; the `to` cell and the
    // stand cell are absolute, so read the anchor resolution off the step the
    // compiler wrote and check it against the piece's own geometry. Format 23
    // (spec-0150 §3): the stand is where the `go` walks, the tiller where the
    // act is aimed.
    let to = step["transport"].as_array().unwrap().clone();
    let stand: Vec<Value> = crate::common::stand_of(&step)
        .unwrap()
        .iter()
        .map(|v| json!(v))
        .collect();
    let pos: Vec<Value> = crate::common::act_cell(&step)
        .unwrap()
        .iter()
        .map(|v| json!(v))
        .collect();
    let v = |a: &Vec<Value>, i: usize| a[i].as_i64().unwrap();
    // The tiller is at local x=7 and the hull's volume spans local x 2..4: the
    // stand cell is the volume's east column, three west of the tiller.
    assert_eq!(
        v(&pos, 0) - v(&stand, 0),
        3,
        "stand {stand:?}, tiller {pos:?}"
    );
    // The far landing is at local x=13: six east of the tiller.
    assert_eq!(v(&to, 0) - v(&pos, 0), 6);
    assert!(
        run.stderr.contains("1 carried by a link"),
        "the binding line counts the carried leg:\n{}",
        run.stderr
    );
    let gate = run.json("validation/teleport-gate.json");
    assert_eq!(gate["teleports"]["links"], 1);
    assert_eq!(gate["teleports"]["gathers"], 0);
    assert_eq!(gate["legs_carried"], 1);
}

/// The reach step right after the carrying trigger step.
fn reach_after_carry(path: &Value) -> Value {
    let steps = path["steps"].as_array().unwrap();
    let at = steps
        .iter()
        .position(|s| crate::common::kind_of(s) == "trigger" && s.get("transport").is_some())
        .expect("a trigger step carries the party");
    steps[at + 1].clone()
}

#[test]
fn a_trigger_in_front_of_a_stealth_objective_is_walked_sneaking() {
    // The carrying press is performed in front of `obj/far-shore`, so it is
    // walked as part of the walk to it: a `stealth` far shore makes the press a
    // `sneak` step as well as the reach, and the primary leaves both plain.
    let run = build(&campaign("stealth-after-carry", |q| {
        q["content"]["quests"][0]["objectives"][1]["stealth"] = json!(true);
    }));
    run.green();
    let path = run.json("critical-path.json");
    let carry = carrying_step(&path).expect("a trigger step carries the party");
    assert!(crate::common::crouched(&carry), "{carry}");
    let reach = reach_after_carry(&path);
    assert_eq!(crate::common::id_of(&reach), Some("obj/far-shore"));
    assert!(crate::common::crouched(&reach), "{reach}");

    let run = build(&campaign("plain-after-carry", |_| {}));
    run.green();
    let path = run.json("critical-path.json");
    let carry = carrying_step(&path).expect("a trigger step carries the party");
    assert!(!crate::common::crouched(&carry), "{carry}");
}

#[test]
fn a_reach_the_landing_puts_the_party_inside_completes_on_the_landing() {
    // The far beat moved onto the landing itself: the carry sets the party down
    // inside its completion volume, so the server completes it on arrival,
    // during the trigger step. The exported path says so, and the bot asserts
    // the marker there instead of finding the delve finished a step early.
    let run = build(&campaign("landed", |q| {
        q["content"]["quests"][0]["objectives"][1]["anchor"] = json!("anchor/far-landing");
    }));
    run.green();
    let reach = reach_after_carry(&run.json("critical-path.json"));
    // Format 23 (spec-0150 §5): a reach completed on its landing makes no
    // input; the bot is walked nowhere for it.
    assert_eq!(crate::common::id_of(&reach), Some("obj/far-shore"));
    assert_eq!(reach["steps"], json!([]), "{reach}");

    // The primary's far shore stands five blocks past the landing: the party
    // walks there, and the step carries no mark.
    let run = build(&campaign("walked-on", |_| {}));
    run.green();
    let reach = reach_after_carry(&run.json("critical-path.json"));
    assert_eq!(crate::common::id_of(&reach), Some("obj/far-shore"));
    assert!(crate::common::stand_of(&reach).is_some(), "{reach}");
}

#[test]
fn a_way_onward_that_fires_once_is_refused_with_the_link_remedy() {
    let run = build(&campaign("once", |q| {
        trigger_mut(q).as_object_mut().unwrap().remove("once");
        // A press that fires once owes its settled line (spec-0117).
        trigger_mut(q)["answers"]["done"] = json!("The ferry has crossed for good.");
    }));
    let line = run.refused("DW0311");
    assert!(line.contains("the `teleport` at"), "{line}");
    assert!(line.contains("\"once\": false"), "{line}");
    for word in ["doorway", "gap", "fence"] {
        assert!(!line.contains(word), "`{word}` in {line}");
    }
}

#[test]
fn a_teleport_in_the_far_objectives_bundle_is_a_gather_and_refused_the_same_way() {
    let run = build(&campaign("gather", |q| {
        let tp = q["content"]["triggers"][0]["effects"][0].clone();
        q["content"]["triggers"] = json!([]);
        q["content"]["quests"][0]["on_objective_complete"]["obj/far-shore"] = json!([tp]);
    }));
    let line = run.refused("DW0311");
    assert!(line.contains("the `teleport` at"), "{line}");
    assert!(line.contains("\"once\": false"), "{line}");
    for word in ["doorway", "gap", "fence"] {
        assert!(!line.contains(word), "`{word}` in {line}");
    }
}

// ---------------------------------------------------------------------------
// Criterion 2 — the gate holds the link shut.
// ---------------------------------------------------------------------------

#[test]
fn a_flag_no_earlier_step_sets_holds_the_link_shut() {
    // `flag/landed` is set by the far shore's own completion: at the leg into
    // the far shore it is not held, so the link does not exist for that leg.
    let run = build(&campaign("shut-flag", |q| {
        trigger_mut(q)["requires_flags"] = json!(["flag/landed"]);
        q["content"]["quests"][0]["on_objective_complete"]["obj/far-shore"] = json!([{
            "type": "set-flag", "flag": "flag/landed",
            "happening": {"verb": "gains", "subject": "anchor/far-shore",
                          "text": "The far shore is reached."}
        }]);
    }));
    let line = run.refused("DW0311");
    assert!(line.contains("`trigger/tiller`"), "{line}");
    assert!(line.contains("shut at this step"), "{line}");
}

#[test]
fn a_flag_the_step_before_sets_opens_the_link() {
    // The primary: `obj/board`'s completion sets `flag/boarded`, which the
    // tiller requires.
    let q: Value = serde_json::from_str(
        &std::fs::read_to_string(common::compiler_fixtures_dir().join("ferry/quests.json"))
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        q["content"]["triggers"][0]["requires_flags"],
        json!(["flag/boarded"])
    );
    build(&campaign("open-flag", |_| {})).green();
}

/// **A condition is a term of the link's gate** (spec-0145 §7): a condition
/// the trigger leans on holds the link shut where its lowered flag is not yet
/// held, though the trigger's own fields state nothing, and a condition it
/// does not lean on (a body the engine does not own) is read shut, so no leg
/// rests on the link. Each is `DW0311` at the leg into the far shore.
#[test]
fn a_condition_on_the_trigger_holds_the_link_shut() {
    let landed = json!([{
        "type": "set-flag", "flag": "flag/landed",
        "happening": {"verb": "gains", "subject": "anchor/far-shore",
                      "text": "The far shore is reached."}
    }]);
    let cases = [
        (
            "leaned",
            json!({"id": "condition/landed", "subject": "party",
                   "test": ["if score {{score:flag/landed}} matches 1"]}),
        ),
        (
            "opaque",
            json!({"id": "condition/landed", "subject": "party",
                   "test": ["if entity @e[type=minecraft:pig]"]}),
        ),
    ];
    for (name, cond) in cases {
        let run = build(&campaign(&format!("shut-condition-{name}"), |q| {
            q["content"]["conditions"] = json!([cond]);
            trigger_mut(q)["requires_conditions"] = json!(["condition/landed"]);
            q["content"]["quests"][0]["on_objective_complete"]["obj/far-shore"] = landed.clone();
        }));
        let line = run.refused("DW0311");
        assert!(line.contains("`trigger/tiller`"), "{name}: {line}");
        assert!(line.contains("shut at this step"), "{name}: {line}");
        println!("{name}: {line}");
    }
}

#[test]
fn a_state_term_the_paths_writes_leave_false_holds_the_link_shut() {
    // `state/tide` starts at 0 and nothing on the path writes it, so the
    // teleport's `when` — read through the Flow replay's data — is false at
    // the leg into the far shore.
    let run = build(&campaign("shut-state", |q| {
        q["content"]["state"] = json!([{
            "id": "state/tide", "initial": 0, "scope": "party",
            "note": "Whether the strait is in flood; only reaching the far shore raises it."
        }]);
        q["content"]["quests"][0]["on_objective_complete"]["obj/far-shore"] = json!([{
            "type": "set-state", "state": "state/tide", "value": 1
        }]);
        trigger_mut(q)["effects"][0]["when"] =
            json!({"requires_state": [{"state": "state/tide", "op": "equals", "value": 1}]});
    }));
    let line = run.refused("DW0311");
    assert!(line.contains("`trigger/tiller`"), "{line}");
    assert!(line.contains("shut at this step"), "{line}");
}

// ---------------------------------------------------------------------------
// Criterion 3 — the four faults of DW0932.
// ---------------------------------------------------------------------------

#[test]
fn a_volume_with_no_stand_cell_is_dw0932() {
    // The hull shrunk to its middle column: local x 3, an eye 3.5 from the
    // tiller's box — past a strike.
    let run = build(&campaign("no-stand", |q| {
        trigger_mut(q)["effects"][0]["from"]["extent"] = json!([0, 1, 1]);
    }));
    let line = run.refused("DW0932");
    assert!(line.contains("no stand cell"), "{line}");
}

#[test]
fn a_to_inside_its_own_volume_is_dw0932() {
    let run = build(&campaign("to-inside", |q| {
        trigger_mut(q)["effects"][0]["to"] = json!({"anchor": "anchor/boat"});
    }));
    let line = run.refused("DW0932");
    assert!(line.contains("`to` inside `from`"), "{line}");
}

/// The tiller's bundle as a `sequence`: an optional floor laid under
/// `far-air` at `deck_tick`, and the teleport onto `far-air` at tick 2.
fn over_air(q: &mut Value, deck_tick: Option<u32>) {
    let mut steps = vec![];
    if let Some(t) = deck_tick {
        steps.push(json!({"at_ticks": t, "effects": [{
            "type": "fill-region", "block": "minecraft:stone",
            "region": {"anchor": "anchor/far-deck", "extent": [0, 0, 0]}
        }]}));
    }
    steps.push(json!({"at_ticks": 2, "effects": [{
        "type": "teleport",
        "from": {"anchor": "anchor/boat", "extent": [1, 1, 1]},
        "to": {"anchor": "anchor/far-air"}
    }]}));
    trigger_mut(q)["effects"] = json!([{"type": "sequence", "steps": steps}]);
}

#[test]
fn a_to_over_air_at_the_teleports_tick_is_dw0932() {
    let run = build(&campaign("to-air", |q| over_air(q, None)));
    let line = run.refused("DW0932");
    assert!(line.contains("`to` not standable"), "{line}");
    // A floor laid AFTER the teleport is no floor at its tick.
    let run = build(&campaign("to-air-late", |q| over_air(q, Some(3))));
    let line = run.refused("DW0932");
    assert!(line.contains("`to` not standable"), "{line}");
}

#[test]
fn a_to_over_a_floor_the_same_root_lays_earlier_is_green() {
    build(&campaign("to-deck", |q| over_air(q, Some(0)))).green();
}

#[test]
fn a_link_between_two_areas_is_dw0932() {
    let dir = campaign("two-areas", |q| {
        trigger_mut(q)["effects"][0]["to"] = json!({"anchor": "anchor/keeper-stand"});
    });
    common::patch_file(&dir.join("world.json"), |w| {
        w["content"]["areas"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id": "area/keep", "name": "The Keep", "prefab": "prefab/hello-room"}));
    });
    let run = build(&dir);
    let line = run.refused("DW0932");
    assert!(line.contains("different areas"), "{line}");
}

// ---------------------------------------------------------------------------
// Criterion 4 — the cutscene order.
// ---------------------------------------------------------------------------

/// A one-second cutscene in the west room.
fn cutscene() -> Value {
    json!({
        "type": "cutscene", "subject": "landscape", "seconds": 1,
        "path": [
            {"anchor": "anchor/boat", "offset": [0, 2, 1]},
            {"anchor": "anchor/boat", "offset": [2, 2, 1]}
        ]
    })
}

fn teleport() -> Value {
    json!({
        "type": "teleport",
        "from": {"anchor": "anchor/boat", "extent": [1, 1, 1]},
        "to": {"anchor": "anchor/far-landing"}
    })
}

/// The carry over the whole west room's floor (x 1..=7, z 1..=7, y 3): after a
/// cutscene the carry takes everyone or no one, so every cell the tiller —
/// hung on the wall at y 4, where nobody stands — is pulled from must lie
/// inside the volume (spec-0092 §10, `DW0932`).
fn teleport_whole_room() -> Value {
    json!({
        "type": "teleport",
        "from": {"anchor": "anchor/boat", "extent": [4, 0, 3]},
        "to": {"anchor": "anchor/far-landing"}
    })
}

fn cutscene_then_teleport(q: &mut Value, tick: u32) {
    trigger_mut(q)["effects"] = json!([{"type": "sequence", "steps": [
        {"at_ticks": 0, "effects": [cutscene()]},
        {"at_ticks": tick, "effects": [teleport_whole_room()]}
    ]}]);
}

/// The tick `cs_end` runs at, read off the emitted driver: the `matches N..`
/// of the line that calls `cs_end_<bare>`.
fn emitted_cs_end_tick(out: &Path) -> u32 {
    let dir = out.join("datapack/data/ferry/function");
    for e in std::fs::read_dir(&dir).unwrap() {
        let p = e.unwrap().path();
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if !name.starts_with("cs_tick_") {
            continue;
        }
        for line in std::fs::read_to_string(&p).unwrap().lines() {
            if line.contains("run function ferry:cs_end_") && line.starts_with("execute if") {
                let n = line
                    .split("matches ")
                    .nth(1)
                    .unwrap()
                    .split("..")
                    .next()
                    .unwrap();
                return n.parse().unwrap();
            }
        }
    }
    panic!("no cs_tick driver emitted under {}", dir.display());
}

#[test]
fn a_teleport_under_its_roots_cutscene_is_dw0933_at_the_emitted_tick() {
    // Green one tick past `cs_end`, and the emission says which tick that is.
    let green = build(&campaign("cs-after", |q| cutscene_then_teleport(q, 22)));
    green.green();
    let end = emitted_cs_end_tick(&green.out);
    assert_eq!(end, 21, "a one-second shot ends at tick 20 + 1");
    // At the tick `cs_end` runs, refused, naming that tick.
    let run = build(&campaign("cs-at", |q| cutscene_then_teleport(q, end)));
    let line = run.refused("DW0933");
    assert!(line.contains(&format!("runs at tick {end}")), "{line}");
    assert!(
        line.contains(&format!("tick {} or later", end + 1)),
        "{line}"
    );
    // In one flat bundle with the cutscene, refused too.
    let run = build(&campaign("cs-flat", |q| {
        trigger_mut(q)["effects"] = json!([cutscene(), teleport()]);
    }));
    let line = run.refused("DW0933");
    assert!(line.contains("one flat bundle"), "{line}");
}

/// Two `when`-gated sequences of the one trigger: the first plays the cutscene
/// under `forbids flag/crossed` and sets that flag at `set_at`; the second
/// carries at tick 0 under `teleport_when`.
fn branched(q: &mut Value, set_at: u32, teleport_when: Value) {
    trigger_mut(q)["effects"] = json!([
        {"type": "sequence", "when": {"forbids_flags": ["flag/crossed"]}, "steps": [
            {"at_ticks": 0, "effects": [cutscene()]},
            {"at_ticks": set_at, "effects": [{"type": "set-flag", "flag": "flag/crossed"}]}
        ]},
        {"type": "sequence", "when": teleport_when, "steps": [
            {"at_ticks": 0, "effects": [teleport()]}
        ]}
    ]);
}

#[test]
fn a_teleport_whose_gate_excludes_the_cutscenes_is_not_dw0933() {
    // The cutscene plays only while `flag/crossed` is unset, the carry only once
    // it is set, and nothing in the press sets it before both gates are read:
    // one press plays one branch, so the carry never fires under the camera.
    let run = build(&campaign("cs-exclusive", |q| {
        branched(q, 40, json!({"requires_flags": ["flag/crossed"]}));
    }));
    assert!(
        !run.stderr.contains("DW0933"),
        "exclusive gates refused:\n{}",
        run.stderr
    );
    run.green();
}

#[test]
fn gates_that_can_both_hold_under_the_cutscene_are_still_dw0933() {
    // Distinct flags: `forbids flag/crossed` and `requires flag/paid` both hold
    // once the toll is paid, so both branches can play in one press.
    let run = build(&campaign("cs-distinct", |q| {
        branched(q, 40, json!({"requires_flags": ["flag/paid"]}));
        q["content"]["triggers"][0]["effects"]
            .as_array_mut()
            .unwrap()
            .push(json!({"type": "set-flag", "flag": "flag/paid"}));
    }));
    run.refused("DW0933");
    // The cutscene's branch sets `flag/crossed` at tick 0, inside the press
    // itself, so the carry's gate reads it set: both branches play at once.
    let run = build(&campaign("cs-self-opened", |q| {
        branched(q, 0, json!({"requires_flags": ["flag/crossed"]}));
    }));
    run.refused("DW0933");
}

/// The carrying step's `cutscene_seconds` covers the cutscene its `sequence`
/// plays, read against the tick the emitted driver calls `cs_end` at: a
/// cutscene on the sequence's first step, and one on a later step that starts
/// `at_ticks` after the trigger fires. A step that exported no hold, or one
/// shorter than the emitted bracket, leaves the bot walking in spectator,
/// stranded at the camera (`compiler::hold`). A `sequence` inside a `sequence`
/// is refused (`DW0329`), so one level is every depth a timeline has.
#[test]
fn the_carrying_step_waits_out_a_cutscene_its_sequence_plays() {
    assert_carrying_hold("cs-hold-first", 0, |q| cutscene_then_teleport(q, 22));
    assert_carrying_hold("cs-hold-later", 30, |q| {
        trigger_mut(q)["effects"] = json!([{"type": "sequence", "steps": [
            {"at_ticks": 0, "effects": [{"type": "narrate", "text": "The tiller creaks."}]},
            {"at_ticks": 30, "effects": [cutscene()]},
            {"at_ticks": 52, "effects": [teleport_whole_room()]}
        ]}]);
    });
}

/// Build the primary with `patch` and assert the carrying step's
/// `cutscene_seconds` is the whole seconds to `cs_end`, for a cutscene that
/// starts `start` ticks after the trigger fires.
fn assert_carrying_hold(who: &str, start: u32, patch: impl FnOnce(&mut Value)) {
    let run = build(&campaign(who, patch));
    run.green();
    let end = start + emitted_cs_end_tick(&run.out);
    let path = run.json("critical-path.json");
    let step = carrying_step(&path).expect("a trigger step carries the party");
    let secs = step["cutscene_seconds"]
        .as_u64()
        .unwrap_or_else(|| panic!("{who}: the carrying step owes no cutscene hold: {step}"));
    assert_eq!(
        secs,
        u64::from(end.div_ceil(20)),
        "{who}: `cs_end` runs at tick {end} after the trigger fires"
    );
}

// ---------------------------------------------------------------------------
// spec-0108 §3.6 — a cutscene's `then` runs when the camera returns.
// ---------------------------------------------------------------------------

/// The one-second cutscene with `then`.
fn cutscene_with_then(then: Value) -> Value {
    let mut c = cutscene();
    c["then"] = then;
    c
}

/// The lines of the one emitted `cs_end_<bare>` function.
fn cs_end_lines(out: &Path) -> (String, Vec<String>) {
    let dir = out.join("datapack/data/ferry/function");
    let mut found = Vec::new();
    for e in std::fs::read_dir(&dir).unwrap() {
        let p = e.unwrap().path();
        let name = p.file_stem().unwrap().to_string_lossy().to_string();
        if name.starts_with("cs_end_") {
            let body = std::fs::read_to_string(&p).unwrap();
            found.push((name, body.lines().map(str::to_string).collect()));
        }
    }
    assert_eq!(found.len(), 1, "one cutscene, one cs_end: {found:?}");
    found.pop().unwrap()
}

/// spec-0108 criterion 6, one fixture and two edits: the carry inside the
/// cutscene's `then` is dated after the bracket by construction and raises no
/// `DW0933`; the same carry as the cutscene's sibling does.
#[test]
fn a_teleport_in_then_is_not_dw0933_and_the_same_sibling_is() {
    let run = build(&campaign("then-carry", |q| {
        trigger_mut(q)["effects"] = json!([cutscene_with_then(json!([teleport_whole_room()]))]);
    }));
    assert!(!run.stderr.contains("DW0933"), "{}", run.stderr);
    run.green();
    let path = run.json("critical-path.json");
    assert!(
        carrying_step(&path).is_some(),
        "the carry in `then` is the link the path takes"
    );
    let run = build(&campaign("then-sibling", |q| {
        trigger_mut(q)["effects"] = json!([cutscene(), teleport_whole_room()]);
    }));
    let line = run.refused("DW0933");
    assert!(
        line.contains("`then`"),
        "the remedy names `then` first: {line}"
    );
}

/// spec-0108 criterion 6: the `then` lines are lowered into `cs_end_<bare>`
/// after its last restore line (`#cs_live` decremented), through the
/// scheduled-bundle emitter — a party line addresses `@a`, never `@s`.
#[test]
fn then_is_lowered_after_the_restore_under_the_scheduled_audience() {
    let run = build(&campaign("then-order", |q| {
        trigger_mut(q)["effects"] = json!([cutscene_with_then(json!([
            {"type": "narrate", "text": "The camera lets go.", "style": "chat"},
            teleport_whole_room()
        ]))]);
    }));
    run.green();
    let (_, end) = cs_end_lines(&run.out);
    let live = end
        .iter()
        .position(|l| l == "scoreboard players remove #cs_live dw.sys 1")
        .unwrap_or_else(|| panic!("no #cs_live line: {end:#?}"));
    let tell = end
        .iter()
        .position(|l| l.starts_with("tellraw "))
        .unwrap_or_else(|| panic!("no narrate line: {end:#?}"));
    let tp = end
        .iter()
        .rposition(|l| l.starts_with("function ferry:teleport_"))
        .unwrap_or_else(|| panic!("no carry line: {end:#?}"));
    assert!(
        live < tell && tell < tp,
        "restore, then `then` in order: {end:#?}"
    );
    assert!(end[tell].starts_with("tellraw @a "), "{}", end[tell]);
    assert!(
        end[live + 1..].iter().all(|l| !l.contains("@s")),
        "a `then` runs from the server source: {end:#?}"
    );
}

/// spec-0108 criterion 6: a cutscene with an empty `then` emits the same
/// `cs_end_<bare>`, under the same name, as one that omits the field.
#[test]
fn an_empty_then_emits_the_same_cs_end_as_none() {
    let omitted = build(&campaign("then-omitted", |q| cutscene_then_teleport(q, 22)));
    omitted.green();
    let empty = build(&campaign("then-empty", |q| {
        cutscene_then_teleport(q, 22);
        trigger_mut(q)["effects"][0]["steps"][0]["effects"][0]["then"] = json!([]);
    }));
    empty.green();
    assert_eq!(cs_end_lines(&omitted.out), cs_end_lines(&empty.out));
}

// ---------------------------------------------------------------------------
// Criterion 11 — the binding line and the ledger.
// ---------------------------------------------------------------------------

#[test]
fn the_binding_line_partitions_every_leg() {
    let run = build(&campaign("binding", |_| {}));
    run.green();
    let line = run
        .stderr
        .lines()
        .find(|l| l.starts_with("DW0311 binding:"))
        .expect("the binding line is printed");
    let nums: Vec<usize> = line
        .split(|c: char| !c.is_ascii_digit())
        .filter(|t| !t.is_empty())
        .map(|t| t.parse().unwrap())
        .collect();
    // [0311, legs, walked, crossings, carried, links, live, taken, gathers]
    let (legs, walked, crossings, carried) = (nums[1], nums[2], nums[3], nums[4]);
    assert_eq!(walked + crossings + carried, legs, "{line}");
    // Visited positions: the entry, the hull, the stand cell, the far landing,
    // the far shore — five, so four legs.
    let path = run.json("critical-path.json");
    // Format 23 (spec-0150 §3): a `perform` step names its position as the
    // stance its inputs walk to; a carrying trigger names its landing.
    let positioned = path["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s.get("pos").is_some() || crate::common::stand_of(s).is_some())
        .count();
    let carried_steps = path["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| crate::common::kind_of(s) == "trigger" && s.get("transport").is_some())
        .count();
    // Each carrying trigger stands for two positions (its stand and its `to`).
    assert_eq!(legs, 1 + positioned + carried_steps - 1, "{line}");
    let gate = run.json("validation/teleport-gate.json");
    let t = &gate["teleports"];
    assert_eq!(
        t["links"].as_u64().unwrap() + t["gathers"].as_u64().unwrap(),
        t["declared"].as_u64().unwrap()
    );
}

// ---------------------------------------------------------------------------
// Criterion 12 — the graph draws the carry.
// ---------------------------------------------------------------------------

/// The ferry's layout graph: the west shore and the east shore, the hull a
/// station of the west and the far landing a station of the east, joined by
/// one `carry` edge gated on the flag boarding sets — and by nothing else.
fn ferry_graph(edges: Value) -> Value {
    json!({
        "campaign_id": "ferry", "dsl_version": delvewright_dsl::DSL_VERSION, "stage": "layout-graph",
        "content": {
            "nodes": [
                {"id": "node/west-shore", "intent": "jetty",
                 "stations": [{"anchor": "anchor/boat", "kind": "point"}]},
                {"id": "node/east-shore", "intent": "landing",
                 "stations": [{"anchor": "anchor/far-landing", "kind": "point"}]}
            ],
            "edges": edges,
            "entry": "node/west-shore",
            "goal": "node/east-shore",
            "critical_path": ["node/west-shore", "node/east-shore"],
            "beats": [
                {"quest": "quest/cross", "objective": "obj/board", "node": "node/west-shore"},
                {"quest": "quest/cross", "objective": "obj/far-shore", "node": "node/east-shore"}
            ]
        }
    })
}

fn carry_edge() -> Value {
    json!({"class": "carry", "id": "edge/strait", "a": "node/west-shore",
           "b": "node/east-shore", "one_way": "a-to-b",
           "gating": {"flags": ["flag/boarded"]}})
}

fn with_graph(who: &str, graph: Value, patch: impl FnOnce(&mut Value)) -> PathBuf {
    let dir = campaign(who, patch);
    std::fs::write(
        dir.join("layout-graph.json"),
        serde_json::to_string_pretty(&graph).unwrap(),
    )
    .unwrap();
    dir
}

#[test]
fn a_carry_edge_the_link_realises_is_green() {
    let run = build(&with_graph(
        "graph-green",
        ferry_graph(json!([carry_edge()])),
        |_| {},
    ));
    run.green();
    assert!(run.stderr.contains("1 carry)"), "{}", run.stderr);
}

#[test]
fn a_link_no_carry_edge_joins_is_dw0934_naming_both_places() {
    // The only edge left joins the shores by a walk the quests never take —
    // the link's direction has no carry.
    let run = build(&with_graph(
        "graph-no-edge",
        ferry_graph(json!([{"class": "vision", "id": "edge/across",
                            "a": "node/west-shore", "b": "node/east-shore"}])),
        |_| {},
    ));
    let line = run.refused("DW0934");
    assert!(
        line.contains("node/west-shore") && line.contains("node/east-shore"),
        "{line}"
    );
}

#[test]
fn a_carry_edge_no_link_realises_is_dw0934_naming_both_places() {
    // Both directions owed; only west → east is a link.
    let mut edge = carry_edge();
    edge.as_object_mut().unwrap().remove("one_way");
    let run = build(&with_graph(
        "graph-no-link",
        ferry_graph(json!([edge])),
        |_| {},
    ));
    let line = run.refused("DW0934");
    assert!(
        line.contains("from `node/east-shore` to `node/west-shore`"),
        "{line}"
    );
}

#[test]
fn the_schema_exports_carry_with_one_way_and_a_required_gating() {
    let o = Command::new(env!("CARGO_BIN_EXE_delvec"))
        .args(["schema", "--stage", "all"])
        .output()
        .expect("delvec runs");
    assert!(o.status.success());
    let text = String::from_utf8_lossy(&o.stdout);
    let schema: Value = serde_json::from_str(&text).unwrap();
    // Find the `carry` variant wherever the export put the edge union.
    fn find(v: &Value) -> Option<&Value> {
        match v {
            Value::Object(m) => {
                let is_carry = m
                    .get("properties")
                    .and_then(|p| p.get("class"))
                    .and_then(|c| c.get("const").or_else(|| c.get("enum")))
                    .is_some_and(|c| c == "carry" || c == &json!(["carry"]));
                if is_carry {
                    return Some(v);
                }
                m.values().find_map(find)
            }
            Value::Array(a) => a.iter().find_map(find),
            _ => None,
        }
    }
    let carry = find(&schema).expect("the schema exports a `carry` edge");
    assert!(carry["properties"].get("one_way").is_some(), "{carry}");
    let required: Vec<&str> = carry["required"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r.as_str().unwrap())
        .collect();
    assert!(required.contains(&"gating"), "{carry}");
    assert!(!required.contains(&"one_way"), "{carry}");
}

// ---------------------------------------------------------------------------
// Criterion 5 — one enumeration.
// ---------------------------------------------------------------------------

/// Every `.rs` file under `crates/delvec/src/`, with its text.
fn sources() -> Vec<(PathBuf, String)> {
    fn walk(dir: &Path, out: &mut Vec<(PathBuf, String)>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&p).unwrap();
                out.push((p, text));
            }
        }
    }
    let mut out = Vec::new();
    walk(&common::repo_root().join("crates/delvec/src"), &mut out);
    out
}

#[test]
fn the_seal_lifting_list_is_gone_and_one_function_marks_a_ride() {
    let all = sources();
    assert!(all.len() > 50, "the walk read {} file(s)", all.len());
    for (p, text) in &all {
        for gone in ["transit_teleports", "is_teleport_source"] {
            assert!(!text.contains(gone), "{} still names `{gone}`", p.display());
        }
    }
    // Every place a visited position is MARKED as arrived at by a ride — a
    // `transport_before:` field set to anything but `false` — is inside
    // `positions_of`, in the production text of the `nav` module: every file
    // under `compiler/nav/`, the only module that can build a visited position,
    // read through the one rule of what is production (`common::source_scan`).
    let prod =
        common::source_scan::production_sources(&common::repo_root().join("crates/delvec/src"));
    let navs: Vec<(String, &str)> = prod
        .iter()
        .filter(|(rel, _)| rel.starts_with("compiler/nav/"))
        .map(|(rel, body)| (rel.clone(), body.as_str()))
        .collect();
    assert!(
        navs.len() >= 2,
        "the nav module read {} file(s)",
        navs.len()
    );
    let homes: Vec<&(String, &str)> = navs
        .iter()
        .filter(|(_, b)| b.contains("fn positions_of("))
        .collect();
    assert_eq!(homes.len(), 1, "positions_of is defined once");
    let (home, body) = homes[0];
    let start = body.find("fn positions_of(").expect("positions_of");
    let end = start + body[start..].find("\n}\n").expect("its end");
    let mut marks = 0usize;
    for (path, text) in &navs {
        for (i, _) in text.match_indices("transport_before:") {
            let rest = &text[i + "transport_before:".len()..];
            let value = rest.trim_start().split([',', '\n']).next().unwrap().trim();
            if value == "false" || value == "bool" {
                continue;
            }
            marks += 1;
            assert!(
                path == home && (start..end).contains(&i),
                "a ride is marked outside `positions_of`, in {path}: `transport_before: {value}`"
            );
        }
    }
    assert!(
        marks >= 2,
        "positions_of marks a crossing and a link ({marks} found)"
    );
    let body = navs.iter().map(|(_, b)| *b).collect::<Vec<_>>().join("\n");
    // The readers all enumerate through it: the two `_with` forms read it
    // themselves, and every other reader reads it or one of them.
    for reader in [
        "pub fn check_critical_path_bound(",
        "pub fn check_branch_path(",
        "pub fn branch_path_routes(",
        "fn critical_positions(",
        "fn critical_positions_with(",
        "fn walked_critical_positions_with(",
    ] {
        let at = body.find(reader).unwrap_or_else(|| panic!("{reader}"));
        let f = &body[at..at + body[at..].find("\n}\n").unwrap()];
        assert!(
            f.contains("positions_of(")
                || f.contains("critical_positions(")
                || f.contains("critical_positions_with("),
            "{reader} does not read positions_of"
        );
    }
}

#[test]
fn the_waypoints_skip_the_carried_leg_and_export_its_two_walked_halves() {
    let run = build(&campaign("waypoints", |_| {}));
    run.green();
    let step = carrying_step(&run.json("critical-path.json")).unwrap();
    let (stand, to) = (
        json!(crate::common::stand_of(&step).expect("the stand cell")),
        step["transport"].clone(),
    );
    let wp = run.json("validation/critical-path-waypoints.json");
    let legs = wp["legs"].as_array().unwrap();
    assert!(
        !legs.iter().any(|l| l["from"] == stand && l["to"] == to),
        "the carried leg is exported as a walk: {legs:?}"
    );
    assert!(
        legs.iter().any(|l| l["to"] == stand),
        "no leg walks into the stand cell"
    );
    assert!(
        legs.iter().any(|l| l["from"] == to),
        "no leg walks on from the landing"
    );
    // Perturbed so the link is never taken — the far shore moved into the
    // west room, where a walk reaches it — the export walks every leg and the
    // carried pair is gone with the link.
    let dir = campaign("waypoints-walked", |q| {
        q["content"]["quests"][0]["objectives"][1]["anchor"] = json!("spawn");
    });
    let walked = build(&dir);
    walked.green();
    assert!(carrying_step(&walked.json("critical-path.json")).is_none());
    let wp = walked.json("validation/critical-path-waypoints.json");
    assert!(
        !wp["legs"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l["from"] == to)
    );
}

// ---------------------------------------------------------------------------
// Criterion 8 — a way out.
// ---------------------------------------------------------------------------

/// The strait with its pit cut, and a rescue lever beside the pit whose
/// repeatable `teleport` lifts whoever stands in the pit onto the far landing,
/// gated on `gate`.
fn pit_campaign(who: &str, gate: &str) -> PathBuf {
    let gate = gate.to_string();
    let dir =
        campaign(who, move |q| {
            q["content"]["triggers"].as_array_mut().unwrap().push(json!({
            "id": "trigger/rescue", "at": "anchor/rescue", "on": {"on": "use"}, "once": false,
            "prop": {"block": "minecraft:oak_sign[rotation=0]"},
            "answers": {"not_yet": "Not yet."},
            "requires_flags": [gate],
            "effects": [{"type": "teleport",
                         "from": {"anchor": "anchor/pit", "extent": [0, 0, 0]},
                         "to": {"anchor": "anchor/far-landing"}}]
        }));
            q["content"]["quests"][0]["on_objective_complete"]["obj/far-shore"] = json!([{
                "type": "set-flag", "flag": "flag/landed",
                "happening": {"verb": "gains", "subject": "anchor/far-shore",
                              "text": "The far shore is reached."}
            }]);
        });
    common::patch_file(&dir.join("world.json"), |w| {
        w["content"]["areas"][0]["prefab"] = json!("prefab/ferry-strait-pit");
    });
    dir
}

#[test]
fn a_pocket_whose_only_exit_is_a_live_links_stand_cell_is_not_a_trap() {
    // Live while the far shore is next: `flag/boarded` is held from the
    // boarding on.
    let run = build(&pit_campaign("pit-live", "flag/boarded"));
    run.green();
    let line = run
        .stderr
        .lines()
        .find(|l| l.starts_with("DW0921 binding:"))
        .expect("the leave proof states its binding");
    assert!(
        line.contains("1 link stand cell(s) served as a way out;"),
        "{line}"
    );
    // Shut in that configuration — `flag/landed` is set only once the far
    // shore is reached — the pit is a place a body gets into and not out of.
    let run = build(&pit_campaign("pit-shut", "flag/landed"));
    let line = run.refused("DW0921");
    assert!(line.contains("[17, "), "{line}");
}

// ---------------------------------------------------------------------------
// Criterion 7 — two populations.
// ---------------------------------------------------------------------------

/// A `reach` whose anchor stands on a raised walk, on the far side of the link,
/// with a radius that reaches the floor beside the walk: the party completes it
/// from the floor and never climbs round by the step. The far shore is
/// reached only by the link, so a population walked from the entry alone never
/// stood there — `DW0881` judges it because the stands-at population roots at
/// the link's `to` too.
#[test]
fn a_raised_reach_on_the_far_side_of_a_link_is_dw0881() {
    let dir = campaign("ledge", |q| {
        let far = &mut q["content"]["quests"][0]["objectives"][1];
        far["anchor"] = json!("anchor/ledge");
        far["radius"] = json!(2);
    });
    common::patch_file(&dir.join("world.json"), |w| {
        w["content"]["areas"][0]["prefab"] = json!("prefab/ferry-strait-ledge");
    });
    let run = build(&dir);
    let line = run.refused("DW0881");
    assert!(line.contains("obj/far-shore"), "{line}");
}

/// The ferry with a crossing after the far shore — a second area, the keep,
/// whose entry point the compiler carries the party to — and a trap on the far
/// landing whose payload is a gather onto the far deck.
fn populations_campaign() -> PathBuf {
    let dir = campaign("populations", |q| {
        let quests = q["content"]["quests"].as_array_mut().unwrap();
        quests[0]["on_complete"] = json!([]);
        quests.push(json!({
            "id": "quest/keep",
            "happening": {"verb": "arrives", "subject": "spawn", "text": "Beyond the strait, the keep."},
            "trigger": {"type": "quest-complete", "quest": "quest/cross"},
            "objectives": [{"id": "obj/keep", "type": "reach-anchor", "anchor": "anchor/exit",
                "radius": 1,
                "happening": {"verb": "arrives", "subject": "anchor/exit", "text": "They reach the keep's door."}}],
            "on_complete": [{"type": "campaign-complete",
                "happening": {"verb": "arrives", "subject": "anchor/exit", "text": "The journey ends."}}]
        }));
        q["content"]["traps"] = json!([{
            "id": "trap/drop", "at": "anchor/far-landing", "trigger": "pressure-plate",
            "lethality": "harmful", "reset": "rearm",
            "payload": [{"type": "teleport",
                         "from": {"anchor": "anchor/far-landing", "extent": [0, 0, 0]},
                         "to": {"anchor": "anchor/far-deck"}}]
        }]);
    });
    common::patch_file(&dir.join("world.json"), |w| {
        w["content"]["areas"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id": "area/keep", "name": "The Keep", "prefab": "prefab/hello-room"}));
    });
    common::patch_file(&dir.join("quest-plan.json"), |p| {
        p["content"]["finale"] = json!("quest/keep");
        p["content"]["quests"].as_array_mut().unwrap().push(json!({
            "act": 1, "area": "area/keep", "depends_on": ["quest/cross"],
            "goal": "Walk to the keep's door.", "activity": ["reach"], "id": "quest/keep", "mandatory": true, "npcs": []
        }));
    });
    dir
}

#[test]
fn the_put_at_roots_hold_every_destination_and_the_stands_at_roots_no_gather() {
    use delvec::compiler::plan::Plan;
    use delvec::compiler::registry::PrefabRegistry;
    let dir = populations_campaign();
    let loaded = delvec::compiler::load::load_campaign_dir(&dir).unwrap();
    let campaign = delvewright_dsl::parse_campaign(&loaded.raw).expect("parses");
    let prefabs = PrefabRegistry::load_dir(&ferry_prefabs()).unwrap();
    let plan = Plan::build(&campaign, &prefabs).unwrap_or_else(|e| panic!("{}", e.failure.message));
    assert_eq!(plan.links.len(), 1, "the tiller");
    assert_eq!(plan.gathers.len(), 1, "the trap payload");
    let crossing: Vec<[i32; 3]> = plan.transport.values().copied().collect();
    assert_eq!(crossing.len(), 1, "one crossing, into the keep");
    let entry = plan.campaign_start().map(|(_, p)| p);
    // The roots read the seats off a world; this campaign sets no checkpoint,
    // so a world of no blocks seats nothing and moves no root.
    let world = delvec::compiler::nav::World::from_plan(&plan, &std::collections::BTreeMap::new())
        .with_rest_seats(&plan);
    assert!(plan.checkpoints.is_empty());
    let put = delvec::compiler::lethal::put_at_roots(&plan, &world, entry);
    let stands = delvec::compiler::lethal::stands_at_roots(&plan, &world, entry);
    let (link_to, gather_to) = (plan.links[0].to, plan.gathers[0].to);
    assert!(
        put.contains(&link_to) && put.contains(&gather_to),
        "{put:?}"
    );
    assert!(put.contains(&crossing[0]), "{put:?}");
    assert!(
        stands.contains(&link_to) && stands.contains(&crossing[0]),
        "{stands:?}"
    );
    assert!(
        !stands.contains(&gather_to),
        "a trap's gather is no place the party certainly stands"
    );
}

// ---------------------------------------------------------------------------
// Criterion 6 — branches.
// ---------------------------------------------------------------------------

/// `branch-transport`, with the bolt branch's way past the keep's door made a
/// link instead of an `open-gate`: a lever at the entry, `once: false`, live
/// only while `flag/<gate>` is held, carrying whoever stands by the Keeper out
/// past the door onto the exit. The hold branch no longer crosses the door at
/// all — it walks out by the entry — so the door has no opener anywhere.
///
/// The hold branch's own `open-gate` is removed rather than kept because the
/// region model credits a bundle whose objective is absent from a branch's
/// path at that path's step 0, forced (`plan::firing_of`'s `unwrap_or(0)`),
/// which would open the door for the bolt branch too and leave the link
/// nothing to carry.
fn branch_link_campaign(who: &str, gate: &str) -> PathBuf {
    let src = common::compiler_fixtures_dir().join("branch-transport");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("teleport-link-{who}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for f in common::STAGE_FILES {
        std::fs::copy(src.join(f), dir.join(f)).unwrap();
    }
    let gate = gate.to_string();
    common::patch_file(&dir.join("quests.json"), move |q| {
        let decide = &mut q["content"]["quests"][0]["on_objective_complete"]["obj/decide"];
        decide
            .as_array_mut()
            .unwrap()
            .retain(|e| e["type"] != "open-gate");
        let hold = &mut q["content"]["quests"][3];
        assert_eq!(hold["id"], "quest/hold");
        hold["on_objective_complete"]["obj/watch"] = json!([]);
        hold["objectives"][1]["anchor"] = json!("spawn");
        // The bolt is out of sight of the decision once the vault's sign
        // stands at spawn, so it is announced with a hint (DW0863).
        for quest in q["content"]["quests"].as_array_mut().unwrap() {
            for o in quest["objectives"].as_array_mut().unwrap() {
                if o["id"] == "obj/bolt" {
                    o["title"] = json!("Go to the bolt");
                    o["hint"] = json!("Past the door, by the far wall.");
                }
            }
        }
        q["content"]["triggers"] = json!([{
            "id": "trigger/vault", "at": "spawn", "on": {"on": "use"}, "once": false,
            "prop": {"block": "minecraft:oak_sign[rotation=0]"},
            "answers": {"not_yet": "Not yet."},
            "requires_flags": [gate],
            "effects": [{"type": "teleport",
                         "from": {"anchor": "anchor/keeper-stand", "extent": [1, 1, 1]},
                         "to": {"anchor": "anchor/exit"}}]
        }]);
    });
    dir
}

/// Every `world-path-<k>.json` a build wrote, by `k`.
fn branch_paths(run: &Run) -> Vec<(String, Value)> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(run.out.join("validation")).unwrap() {
        let p = e.unwrap().path();
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if let Some(slug) = name
            .strip_prefix("world-path-")
            .and_then(|s| s.strip_suffix(".json"))
        {
            let v: Value = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
            out.push((slug.to_string(), v));
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

#[test]
fn a_link_live_on_one_branch_is_taken_on_that_branch_alone() {
    let run = build(&branch_link_campaign("branch-live", "flag/flee"));
    run.green();
    let paths = branch_paths(&run);
    assert_eq!(
        paths.len(),
        2,
        "two reachable branches: {:?}",
        paths.iter().map(|p| &p.0).collect::<Vec<_>>()
    );
    let carried: Vec<&str> = paths
        .iter()
        .filter(|(_, v)| carrying_step(v).is_some())
        .map(|(s, _)| s.as_str())
        .collect();
    assert_eq!(
        carried.len(),
        1,
        "exactly one branch takes the link: {carried:?}"
    );
    let plan = run.json("validation/branch-plan.json");
    assert_eq!(
        carried[0],
        common::world_of_branch(&plan, "branch/bolt").to_string(),
        "{carried:?}"
    );
    let step = paths
        .iter()
        .find(|(s, _)| s == carried[0])
        .and_then(|(_, v)| carrying_step(v))
        .unwrap();
    assert_eq!(crate::common::id_of(&step), Some("trigger/vault"));
    assert!(crate::common::stand_of(&step).is_some());
    // The default path (the hold branch) walks.
    assert!(carrying_step(&run.json("critical-path.json")).is_none());
}

#[test]
fn a_branchs_link_made_shut_reds_that_branchs_proof() {
    // `flag/wait` is the hold branch's flag: on the bolt branch the lever is
    // shut, and the bolt branch's leg past the door has no way.
    let run = build(&branch_link_campaign("branch-shut", "flag/wait"));
    // The leg crosses the keep's door, so the refusal is the door's own
    // (`DW0317`, the leg family's gate counterfactual) — naming the link too.
    let line = run.refused("DW0317");
    assert!(line.contains("branch `branch/bolt`"), "{line}");
    assert!(line.contains("shut at this step"), "{line}");
}

// ---------------------------------------------------------------------------
// A site plan whose second place only a link reaches (the demo level's shape).
// ---------------------------------------------------------------------------

/// `tests/fixtures/ferry-site`: two boxes no seam joins, the strait drawn as
/// two one-way `carry` edges, a ferry in each. The blockout battery seeds a
/// carried place the way it seeds a declared fall, so the far boathouse is a
/// place the built world reaches (`DW0837`), and the route proof takes both
/// links. Before the battery read `carry`, this campaign was refused
/// "no body can reach `node/far` in the built world".
#[test]
fn a_site_plan_place_only_a_link_reaches_is_reached_and_carried_to() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("teleport-link-ferry-site");
    let _ = std::fs::remove_dir_all(&dir);
    common::copy_dir_all(&common::compiler_fixtures_dir().join("ferry-site"), &dir);
    let run = build(&dir);
    run.green();
    assert!(!run.stderr.contains("DW0837 [error]"), "{}", run.stderr);
    assert!(
        run.stderr.contains("2 carried by a link"),
        "both ferries carry:\n{}",
        run.stderr
    );
    let path = run.json("critical-path.json");
    let carried = path["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| crate::common::kind_of(s) == "trigger" && s.get("transport").is_some())
        .count();
    assert_eq!(carried, 2);
    // Without the far ferry's carry edge the graph cannot say the party comes
    // home, and the walk back has no way: refused, never green.
    common::patch_file(&dir.join("layout-graph.json"), |g| {
        g["content"]["edges"].as_array_mut().unwrap().truncate(1);
    });
    let run = build(&dir);
    assert_ne!(run.status, 0, "{}", run.stderr);
}

/// spec-0083 × the review tools: every `pov/…` shot the build's render plan
/// names is one `delvec frames --shot` draws, from the world the build wrote
/// for it — the frame reads the build's own plan, with the taken link spliced
/// in (`nav::with_links_taken`), so no review tool re-derives the path and
/// numbers the legs differently.
#[test]
fn every_pov_shot_the_build_names_is_one_frames_draws() {
    let dir = campaign("pov-shots", |_| {});
    let run = build(&dir);
    run.green();
    let plan = run.json("render-plan.json");
    let pov: Vec<String> = plan["shots"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|s| s["id"].as_str())
        .filter(|id| id.starts_with("pov/"))
        .map(str::to_string)
        .collect();
    assert!(!pov.is_empty(), "the ferry's path names pov shots");
    let frames = dir.with_extension("frames");
    let _ = std::fs::remove_dir_all(&frames);
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_delvec"));
    cmd.arg("frames")
        .arg(&run.out)
        .arg("-o")
        .arg(&frames)
        .args(["--size", "16", "--backend", "cpu"]);
    for id in &pov {
        cmd.arg("--shot").arg(id);
    }
    let o = cmd.output().expect("delvec runs");
    assert!(
        o.status.success(),
        "of {} pov shot(s) the build named, frames refused: {}",
        pov.len(),
        String::from_utf8_lossy(&o.stderr)
    );
    let index: Value =
        serde_json::from_slice(&std::fs::read(frames.join("shot-index.json")).unwrap()).unwrap();
    assert_eq!(index["count"], pov.len());
}
