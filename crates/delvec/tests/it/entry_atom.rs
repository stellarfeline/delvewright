//! spec-0148 §7, round 5 — **the entry atom**: a condition reads the state
//! of a block a member acts on — a lever thrown, a plate stood on, a target
//! hit — and the build proves the party can reach and work the block, and
//! that nothing else writes its cell.
//!
//! * each attainment green, and red on its own perturbation: a lever nobody
//!   can reach (`DW0426`), a plate in a cell nobody stands in (`DW0850`), a
//!   target with no bow in supply (`DW1090`);
//! * a clause over a cell a write reaches is no entry (`DW1157`, naming the
//!   write);
//! * two plates in one condition are `DW0850`;
//! * the exported `when` step carries each block to set, at the current
//!   path format.
//!
//! Every campaign is `hello-world` (floor at local `y` 1, world `y` 65): the
//! keeper's room, its door opened when the keeper is spoken to, and a `when`
//! objective between the talk and the exit.

use crate::content_space::{RUN, inputs, message, parse_hw, prefabs_with, try_build, verdict};

use std::collections::BTreeMap;
use std::path::Path;

use delvec::admit::structure::{PaletteEntry, Structure};
use delvewright_dsl::DSL_VERSION;

/// The local cells the blocks are planted at (world = local + `[0, 64, 0]`).
const LEVER: [i32; 3] = [2, 1, 5];
const LEVER_B: [i32; 3] = [3, 1, 3];
const PLATE: [i32; 3] = [2, 1, 2];
const PLATE_B: [i32; 3] = [8, 1, 2];
const TARGET: [i32; 3] = [9, 3, 1];
/// A cell beside the lever a story may pour water into.
const SPRING: [i32; 3] = [3, 1, 5];

/// The library with the four anchors added to `hello-room` and `plant`
/// applied to its structure.
fn library(name: &str, plant: impl FnOnce(&mut Structure)) -> std::path::PathBuf {
    let dir = prefabs_with(
        &format!("entry-{name}"),
        &[
            ("lever-a", LEVER),
            ("lever-b", LEVER_B),
            ("plate-a", PLATE),
            ("plate-b", PLATE_B),
            ("target-a", TARGET),
            ("spring", SPRING),
        ],
    );
    let nbt = dir.join("hello-room.nbt");
    let mut s = Structure::read(&std::fs::read(&nbt).unwrap()).unwrap();
    plant(&mut s);
    std::fs::write(&nbt, s.write()).unwrap();
    dir
}

fn lever(s: &mut Structure) {
    s.set_cell(
        LEVER,
        PaletteEntry::with_props(
            "minecraft:lever",
            &[("face", "floor"), ("facing", "north"), ("powered", "false")],
        ),
        None,
    );
}

fn plate(s: &mut Structure, at: [i32; 3]) {
    s.set_cell(
        at,
        PaletteEntry::with_props("minecraft:stone_pressure_plate", &[("powered", "false")]),
        None,
    );
}

fn target(s: &mut Structure) {
    s.set_cell(
        TARGET,
        PaletteEntry::with_props("minecraft:target", &[("power", "0")]),
        None,
    );
}

/// `hello-world` with `obj/block` (a `when` on `condition/c`, whose clauses
/// are `test`) between the talk and the exit; `talk` is the talk's bundle.
fn campaign(test: &[&str], talk: &str) -> delvewright_dsl::Campaign {
    let test: Vec<String> = test.iter().map(|t| format!("{t:?}")).collect();
    let mut c = parse_hw(&format!(
        r#"{{
  "dsl_version": "{DSL_VERSION}",
  "campaign_id": "hello-world",
  "stage": "quests",
  "content": {{
    "quests": [
      {{
        "id": "quest/open-the-door",
        "trigger": {{ "type": "campaign-start" }},
        "objectives": [
          {{ "type": "talk-to", "id": "obj/talk", "npc": "npc/keeper" }},
          {{ "type": "when", "id": "obj/block", "after": ["obj/talk"],
             "condition": "condition/c",
             "happening": {{ "text": "the block is set", "verb": "learns" }} }},
          {{ "type": "reach-anchor", "id": "obj/exit", "anchor": "anchor/exit",
             "radius": 2, "after": ["obj/block"] }}
        ],
        "on_objective_complete": {{ "obj/talk": [ {talk} ] }},
        "on_complete": [ {{ "type": "campaign-complete" }} ]
      }}
    ],
    "conditions": [ {{ "id": "condition/c", "subject": "party", "test": [{}] }} ]
  }}
}}"#,
        test.join(", ")
    ));
    delvec::compiler::condition::install(&mut c);
    c
}

const OPEN: &str = r#"{ "type": "open-gate", "anchor": "anchor/door" }"#;

/// The talk's bundle with a bow and arrows handed.
fn armed() -> String {
    format!(
        r#"{OPEN}, {{ "type": "give-item", "item": "minecraft:bow", "count": 1 }},
           {{ "type": "give-item", "item": "minecraft:arrow", "count": 16 }}"#
    )
}

const THROWN: &str = "if block {{pos:lever-a}} minecraft:lever[powered=true]";
const PRESSED: &str = "if block {{pos:plate-a}} minecraft:stone_pressure_plate[powered=true]";
const PRESSED_B: &str = "if block {{pos:plate-b}} minecraft:stone_pressure_plate[powered=true]";
const HIT: &str = "if block {{pos:target-a}} minecraft:target[power=15]";

fn build(
    dir: &Path,
    c: &delvewright_dsl::Campaign,
) -> Result<delvec::compiler::emit::BuildOutput, delvec::compiler::emit::BuildFailure> {
    try_build(c, dir, &BTreeMap::new())
}

/// A JSON file of a green build.
fn json(
    r: &Result<delvec::compiler::emit::BuildOutput, delvec::compiler::emit::BuildFailure>,
    path: &str,
) -> serde_json::Value {
    let out = r.as_ref().unwrap_or_else(|_| panic!("{}", verdict(r)));
    let bytes = out
        .get(path)
        .unwrap_or_else(|| panic!("the build wrote no {path}"));
    serde_json::from_slice(bytes).unwrap()
}

/// The `sets` of the exported `when` step.
/// The path's first `when` step: at format 23 a `perform` step of the verb
/// (spec-0150 §5).
fn when_of(path: &serde_json::Value) -> serde_json::Value {
    let steps = path["steps"].as_array().unwrap();
    steps
        .iter()
        .find(|s| s["action"] == "perform" && s["of"]["verb"] == "when")
        .unwrap_or_else(|| panic!("no when step: {path:#}"))
        .clone()
}

/// **The acts a `when` step's rows make** (spec-0150 §5): at format 23 each
/// row is its inputs — a use a `use-block` on its cell, a shot the `look`
/// along its arc before the bow's held `use-item` — each with the stance it
/// is made from; a touch makes no input of its own (it is the step's place
/// `go`, [`place_of`]). The row's `value` and `hold` are not exported: the
/// act the compiler chose for them is.
fn acts_of(w: &serde_json::Value) -> Vec<serde_json::Value> {
    let inputs = w["steps"].as_array().unwrap();
    inputs
        .iter()
        .enumerate()
        .filter_map(|(k, i)| match i["do"].as_str() {
            Some("use-block") => Some(serde_json::json!({
                "input": "use", "cell": i["target"]["cell"], "stand": i["stand"],
            })),
            Some("look")
                if inputs
                    .get(k + 1)
                    .is_some_and(|n| n["do"] == "use-item" && n["item"] == "minecraft:bow") =>
            {
                Some(serde_json::json!({
                    "input": "shot", "cell": i["target"]["cell"], "stand": i["stand"],
                }))
            }
            _ => None,
        })
        .collect()
}

/// The acts of the path's first `when` step ([`acts_of`]).
fn sets_of(path: &serde_json::Value) -> Vec<serde_json::Value> {
    acts_of(&when_of(path))
}

/// The cell a `when` step's place is waited on from: the stance of its last
/// `go` made on foot.
fn place_of(w: &serde_json::Value) -> serde_json::Value {
    w["steps"]
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .find(|i| i["do"] == "go")
        .map(|i| i["stand"].clone())
        .unwrap_or(serde_json::Value::Null)
}

#[test]
fn a_lever_is_thrown_by_hand_and_one_nobody_can_reach_is_dw0426() {
    let green = library("lever", lever);
    let r = build(&green, &campaign(&[THROWN], OPEN));
    let path = json(&r, "critical-path.json");
    assert_eq!(
        path["format_version"],
        delvec::compiler::plan::CRITICAL_PATH_FORMAT_VERSION
    );
    let sets = sets_of(&path);
    println!("the lever's row: {sets:#?}");
    assert_eq!(sets.len(), 1);
    assert_eq!(sets[0]["input"], "use");
    assert_eq!(sets[0]["cell"], serde_json::json!([2, 65, 5]));
    assert!(sets[0]["stand"].is_array(), "a use names its stand");
    // The use is walked to its stance: a `go` there, then the click.
    let w = when_of(&path);
    let kinds: Vec<&str> = w["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["do"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["go", "use-block"]);
    let conds = json(&r, "validation/conditions.json");
    println!("conditions: {}", conds["rows"][0]["clauses"]);
    assert_eq!(conds["rows"][0]["clauses"][0]["reading"], "entry");
    let ww = json(&r, "validation/world-writes.json");
    println!("entries: {}", ww["entries"]);
    assert_eq!(ww["entries"]["use"], 1);
    // Cased in glass, every cell round it: no eye sees it.
    let red = library("lever-walled", |s| {
        lever(s);
        for x in 1..=3 {
            for y in 1..=3 {
                for z in 4..=6 {
                    if [x, y, z] != LEVER {
                        s.set_cell([x, y, z], PaletteEntry::simple("minecraft:glass"), None);
                    }
                }
            }
        }
    });
    let (code, m) = message(build(&red, &campaign(&[THROWN], OPEN)));
    println!("{code}: {m}");
    assert_eq!(code, "DW0426");
    assert!(m.contains("lever-a"), "{m}");
}

#[test]
fn a_plate_is_stood_on_and_one_nobody_stands_in_is_dw0850() {
    let green = library("plate", |s| plate(s, PLATE));
    let r = build(&green, &campaign(&[PRESSED], OPEN));
    let path = json(&r, "critical-path.json");
    let w = when_of(&path);
    println!("the plate's step: {w:#}");
    // A touch makes no input: the step is the `go` onto the plate.
    assert!(acts_of(&w).is_empty(), "a touch is the stand");
    assert_eq!(w["steps"].as_array().unwrap().len(), 1, "{w}");
    assert_eq!(place_of(&w), serde_json::json!([2, 65, 2]));
    // A block over the plate: no body stands in its cell.
    let red = library("plate-covered", |s| {
        plate(s, PLATE);
        s.set_cell([2, 2, 2], PaletteEntry::simple("minecraft:stone"), None);
    });
    let (code, m) = message(build(&red, &campaign(&[PRESSED], OPEN)));
    println!("{code}: {m}");
    assert_eq!(code, "DW0850");
}

#[test]
fn two_plates_for_one_body_are_dw0850() {
    let dir = library("two-plates", |s| {
        plate(s, PLATE);
        plate(s, PLATE_B);
    });
    // The plan refuses it: the path's own `when` step cannot be built.
    let prefabs = delvec::compiler::registry::PrefabRegistry::load_dir(&dir).unwrap();
    let c = campaign(&[PRESSED, PRESSED_B], OPEN);
    let Err(e) = delvec::compiler::plan::Plan::build(&c, &prefabs) else {
        panic!("two plates for one body planned");
    };
    let (code, m) = (e.failure.code.to_string(), e.failure.message.clone());
    println!("{code}: {m}");
    assert_eq!(code, "DW0850");
    // One plate is the repair.
    let one = build(&dir, &campaign(&[PRESSED], OPEN));
    assert_eq!(verdict(&one), "ok");
    assert!(m.contains("plate-a") && m.contains("plate-b"), "{m}");
}

#[test]
fn a_target_is_hit_by_an_arrow_and_one_with_no_bow_in_supply_is_dw1090() {
    let dir = library("target", target);
    let r = build(&dir, &campaign(&[HIT], &armed()));
    let path = json(&r, "critical-path.json");
    let sets = sets_of(&path);
    println!("the target's row: {sets:#?}");
    assert_eq!(sets[0]["input"], "shot");
    assert_eq!(sets[0]["cell"], serde_json::json!([9, 67, 1]));
    assert!(sets[0]["stand"].is_array());
    assert_eq!(when_of(&path)["tries"], 20, "a shot takes its tries");
    let (code, m) = message(build(&dir, &campaign(&[HIT], OPEN)));
    println!("{code}: {m}");
    assert_eq!(code, "DW1090");
}

/// **A lapsing shot made from the step's own stand is judged by a shot's
/// range, not the hand's.** The plate and the target in one condition: the
/// target's power lapses, so it is hit from the plate. Seven blocks off, out
/// of the hand's reach and in a shot's, it builds, and its row is loosed
/// from the plate; with no bow in supply it is `DW1090`, as a shot from any
/// stance is; a target two blocks off, in the hand's reach and under a
/// shot's minimum distance, is `DW0850`.
#[test]
fn a_lapsing_shot_from_the_stand_is_judged_by_a_shots_range() {
    let dir = library("plate-target", |s| {
        plate(s, PLATE);
        target(s);
    });
    let r = build(&dir, &campaign(&[PRESSED, HIT], &armed()));
    let path = json(&r, "critical-path.json");
    let sets = sets_of(&path);
    println!("the rows: {sets:#?}");
    let shot = sets
        .iter()
        .find(|s| s["input"] == "shot")
        .expect("a shot row");
    // A momentary row has no stance of its own: it is made from the step's,
    // after the walk onto the plate, with no `go` of its own.
    let w = when_of(&path);
    assert_eq!(
        place_of(&w),
        serde_json::json!([2, 65, 2]),
        "loosed from the plate"
    );
    assert_eq!(shot["stand"], place_of(&w), "{shot}");
    let kinds: Vec<&str> = w["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["do"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["go", "hold", "look", "use-item"], "{w}");
    let (code, m) = message(build(&dir, &campaign(&[PRESSED, HIT], OPEN)));
    println!("{code}: {m}");
    assert_eq!(code, "DW1090");
    // The target two cells along the floor from the plate.
    const NEAR: [i32; 3] = [4, 1, 2];
    let near = prefabs_with(
        "entry-plate-target-near",
        &[("plate-a", PLATE), ("target-a", NEAR)],
    );
    let nbt = near.join("hello-room.nbt");
    let mut st = Structure::read(&std::fs::read(&nbt).unwrap()).unwrap();
    plate(&mut st, PLATE);
    st.set_cell(
        NEAR,
        PaletteEntry::with_props("minecraft:target", &[("power", "0")]),
        None,
    );
    std::fs::write(&nbt, st.write()).unwrap();
    let (code, m) = message(build(&near, &campaign(&[PRESSED, HIT], &armed())));
    println!("{code}: {m}");
    assert_eq!(code, "DW0850");
    assert!(m.contains("arrow") && m.contains("target-a"), "{m}");
}

#[test]
fn a_lever_whose_cell_a_write_reaches_is_no_entry() {
    let dir = library("lever-written", lever);
    let talk = format!(
        r#"{OPEN}, {{ "type": "set-block", "anchor": "lever-a",
            "block": "minecraft:lever[face=floor,facing=north,powered=true]" }}"#
    );
    let (code, m) = message(build(&dir, &campaign(&[THROWN], &talk)));
    println!("{code}: {m}");
    assert_eq!(code, "DW1157");
    assert!(m.contains("may be written by"), "{m}");
    assert!(m.contains("set-block"), "{m}");
}

/// spec-0148 §7.1 with §6.2: a write that may reach the lever's cell is also
/// what a block does by itself — water the story pours beside the lever may
/// flow into its cell, a derived frame, and the clause is no entry, naming
/// the flow; with nothing poured it is an entry.
#[test]
fn a_lever_water_may_flow_into_is_no_entry() {
    let dir = library("lever-flooded", lever);
    let pour = |at: &str| {
        format!(
            r#"{OPEN}, {{ "type": "set-block", "anchor": "{at}", "block": "minecraft:water" }}"#
        )
    };
    let (code, m) = message(build(&dir, &campaign(&[THROWN], &pour("spring"))));
    println!("{code}: {m}");
    assert_eq!(code, "DW1157");
    assert!(m.contains("may flow here"), "{m}");
    // The pour is dated by the talk's bundle, so its spread is a frame dated
    // by the write that causes it — absent until the talk — and the cell is
    // still one a frame may stand over: an entry's cell is opaque at any
    // date.
    assert!(
        m.contains("has fired"),
        "the flow is dated by its cause: {m}"
    );
    // The same lever with nothing poured is an entry.
    let dry = build(&dir, &campaign(&[THROWN], OPEN));
    assert_eq!(verdict(&dry), "ok");
}

/// spec-0148 §7.1 with §5.1 and §8.4: an entry's cell is opaque where any
/// frame may ever stand over it — whatever its origin and whatever its date.
/// The plate's clause is an entry on the plan as built; a frame over its cell
/// of each origin the region model carries — a solid body's reach, a derived
/// flow dated by the write that causes it, a declared frame — makes it opaque,
/// naming the frame; a frame one cell off leaves it an entry.
#[test]
fn a_frame_of_any_origin_and_any_date_over_an_entrys_cell_makes_it_opaque() {
    use delvec::compiler::blockstate::{BlockMap, BlockState};
    use delvec::compiler::mayhold::Behaviour;
    use delvec::compiler::plan::{Frame, FrameOrigin};
    let dir = library("plate-framed", |s| plate(s, PLATE));
    let prefabs = delvec::compiler::registry::PrefabRegistry::load_dir(&dir).unwrap();
    let c = campaign(&[PRESSED], OPEN);
    let plan = delvec::compiler::plan::Plan::build(&c, &prefabs).unwrap();
    let cell = [PLATE[0], PLATE[1] + 64, PLATE[2]];
    let mut blocks = BlockMap::new();
    blocks.insert(
        cell,
        BlockState::new("minecraft:stone_pressure_plate[powered=false]"),
    );
    let why = |p: &delvec::compiler::plan::Plan| {
        let j = delvec::compiler::entry::judge(p, &blocks).0;
        assert_eq!(j.len(), 1);
        j[0].why.clone()
    };
    assert_eq!(why(&plan), None, "the plate is an entry as built");
    let frame = |at: [i32; 3], origin: FrameOrigin, causes, label: &str| Frame {
        region: (at, at),
        blocks: Vec::new(),
        label: label.to_string(),
        origin,
        causes,
    };
    let dated = Some(vec![(
        ([3, 65, 2], [3, 65, 2]),
        "minecraft:water".to_string(),
    )]);
    let cases = [
        (
            FrameOrigin::Body,
            None,
            "the solid `minecraft:oak_boat` may stand here",
        ),
        (
            FrameOrigin::Derived(Behaviour::Flows),
            dated.clone(),
            "water may flow here, once the talk's write has fired",
        ),
        (FrameOrigin::Declared, None, "the frame of `scatter`"),
    ];
    for (origin, causes, label) in cases {
        let over = plan
            .with_body_frames(std::sync::Arc::new(vec![frame(
                cell,
                origin,
                causes.clone(),
                label,
            )]))
            .unwrap();
        let w = why(&over).unwrap_or_else(|| panic!("{origin:?} over the plate left an entry"));
        println!("{origin:?}: {w}");
        assert!(w.contains("may be written by") && w.contains(label), "{w}");
        let off = plan
            .with_body_frames(std::sync::Arc::new(vec![frame(
                [cell[0] + 1, cell[1], cell[2]],
                origin,
                causes,
                label,
            )]))
            .unwrap();
        assert_eq!(why(&off), None, "{origin:?} one cell off");
    }
}

/// `hello-world` with no `when` objective: the keeper's door is opened by
/// `trigger/w`, a `when` trigger on `condition/c` (whose clauses are `test`)
/// gated on the flag the talk sets, so the exit is reached only once the
/// party performs it after the talk (spec-0148 §7.2: a `when` trigger over
/// entry atoms is an act the party performs); `talk` is the rest of the
/// talk's bundle.
fn trigger_campaign(test: &[&str], talk: &str) -> delvewright_dsl::Campaign {
    trigger_campaign_doing(test, talk, OPEN)
}

/// [`trigger_campaign`] with `trigger/w`'s bundle `effects`.
fn trigger_campaign_doing(test: &[&str], talk: &str, effects: &str) -> delvewright_dsl::Campaign {
    let test: Vec<String> = test.iter().map(|t| format!("{t:?}")).collect();
    let mut c = parse_hw(&format!(
        r#"{{
  "dsl_version": "{DSL_VERSION}",
  "campaign_id": "hello-world",
  "stage": "quests",
  "content": {{
    "quests": [
      {{
        "id": "quest/open-the-door",
        "trigger": {{ "type": "campaign-start" }},
        "objectives": [
          {{ "type": "talk-to", "id": "obj/talk", "npc": "npc/keeper" }},
          {{ "type": "reach-anchor", "id": "obj/exit", "anchor": "anchor/exit",
             "radius": 2, "after": ["obj/talk"] }}
        ],
        "on_objective_complete": {{ "obj/talk": [
          {{ "type": "set-flag", "flag": "flag/talked" }}, {talk} ] }},
        "on_complete": [ {{ "type": "campaign-complete" }} ]
      }}
    ],
    "triggers": [
      {{ "id": "trigger/w", "on": {{ "on": "when", "condition": "condition/c" }},
         "requires_flags": ["flag/talked"], "effects": [ {effects} ] }}
    ],
    "conditions": [ {{ "id": "condition/c", "subject": "party", "test": [{}] }} ]
  }}
}}"#,
        test.join(", ")
    ));
    delvec::compiler::condition::install(&mut c);
    c
}

/// The talk's bundle: a word, no door.
const SAID: &str = r#"{ "type": "narrate", "style": "chat", "text": "Find the way in." }"#;

/// The talk's bundle with a bow and arrows handed and no door.
fn armed_only() -> String {
    format!(
        r#"{SAID}, {{ "type": "give-item", "item": "minecraft:bow", "count": 1 }},
           {{ "type": "give-item", "item": "minecraft:arrow", "count": 16 }}"#
    )
}

/// The exported `when` step that performs `trigger/w`, and the index of the
/// exit's step after it.
fn trigger_step(path: &serde_json::Value) -> serde_json::Value {
    let steps = path["steps"].as_array().unwrap();
    let w = steps
        .iter()
        .position(|s| {
            s["action"] == "perform"
                && s["of"] == serde_json::json!({"verb": "when", "id": "trigger/w"})
        })
        .unwrap_or_else(|| panic!("the path performs no `when` trigger: {path:#}"));
    let exit = steps
        .iter()
        .position(|s| crate::common::id_of(s) == Some("obj/exit"))
        .unwrap_or_else(|| panic!("no exit step: {path:#}"));
    assert!(
        w < exit,
        "the trigger is performed before the door it opens is walked: {path:#}"
    );
    steps[w].clone()
}

/// spec-0148 §7.2: **a `when` trigger over entry atoms is performed by the
/// path** — the step carries each block to set with its stance (a use's and
/// a shot's) or its place (a touch's), and the door the trigger opens is
/// walked after it. Each attainment is refused as an objective's is: a lever
/// nobody can reach is `DW0426`, a plate nobody stands on `DW0850`, a target
/// with no bow in supply `DW1090`.
#[test]
fn a_when_trigger_over_entry_atoms_is_performed_and_refused_as_an_objective_is() {
    // The lever: thrown by hand from a stance.
    let green = library("trigger-lever", lever);
    let r = build(&green, &trigger_campaign(&[THROWN], SAID));
    let path = json(&r, "critical-path.json");
    let w = trigger_step(&path);
    println!("the lever's trigger step: {w:#}");
    let sets = acts_of(&w);
    assert_eq!(sets.len(), 1);
    assert_eq!(sets[0]["input"], "use");
    assert_eq!(sets[0]["cell"], serde_json::json!([2, 65, 5]));
    assert!(sets[0]["stand"].is_array(), "a use names its stand");
    assert_eq!(
        w["passes"],
        serde_json::json!([{"fired": "trigger/w", "once": true}])
    );
    let red = library("trigger-lever-walled", |s| {
        lever(s);
        for x in 1..=3 {
            for y in 1..=3 {
                for z in 4..=6 {
                    if [x, y, z] != LEVER {
                        s.set_cell([x, y, z], PaletteEntry::simple("minecraft:glass"), None);
                    }
                }
            }
        }
    });
    let (code, m) = message(build(&red, &trigger_campaign(&[THROWN], SAID)));
    println!("{code}: {m}");
    assert_eq!(code, "DW0426");
    assert!(m.contains("trigger/w") && m.contains("lever-a"), "{m}");

    // The plate: stood on, the step's place its cell.
    let green = library("trigger-plate", |s| plate(s, PLATE));
    let r = build(&green, &trigger_campaign(&[PRESSED], SAID));
    let w = trigger_step(&json(&r, "critical-path.json"));
    println!("the plate's trigger step: {w:#}");
    assert!(acts_of(&w).is_empty(), "a touch is the stand: {w}");
    assert_eq!(place_of(&w), serde_json::json!([2, 65, 2]));
    let red = library("trigger-plate-covered", |s| {
        plate(s, PLATE);
        s.set_cell([2, 2, 2], PaletteEntry::simple("minecraft:stone"), None);
    });
    let (code, m) = message(build(&red, &trigger_campaign(&[PRESSED], SAID)));
    println!("{code}: {m}");
    assert_eq!(code, "DW0850");

    // The target: shot from a stance, with a bow and arrows in supply.
    let dir = library("trigger-target", target);
    let r = build(&dir, &trigger_campaign(&[HIT], &armed_only()));
    let w = trigger_step(&json(&r, "critical-path.json"));
    println!("the target's trigger step: {w:#}");
    assert_eq!(acts_of(&w)[0]["input"], "shot");
    assert!(acts_of(&w)[0]["stand"].is_array());
    let (code, m) = message(build(&dir, &trigger_campaign(&[HIT], SAID)));
    println!("{code}: {m}");
    assert_eq!(code, "DW1090");
    assert!(m.contains("trigger/w"), "{m}");

    // Two plates for one body: the path's own step cannot be built, and the
    // plan is refused as for an objective — never a trigger skipped.
    let dir = library("trigger-two-plates", |s| {
        plate(s, PLATE);
        plate(s, PLATE_B);
    });
    let prefabs = delvec::compiler::registry::PrefabRegistry::load_dir(&dir).unwrap();
    let c = trigger_campaign(&[PRESSED, PRESSED_B], SAID);
    let Err(e) = delvec::compiler::plan::Plan::build(&c, &prefabs) else {
        panic!("two plates for one body planned");
    };
    println!("{}: {}", e.failure.code, e.failure.message);
    assert_eq!(e.failure.code.to_string(), "DW0850");
    assert!(
        e.failure.message.contains("trigger/w"),
        "{}",
        e.failure.message
    );
}

/// spec-0148 §7.2 with §4.2: **a `when` trigger whose bundle opens the way by
/// the campaign's own line is performed** — the line is read only at the
/// build, and the path performs the trigger because its `run` reaches a line
/// that writes the world's blocks. The door is opened by
/// `fill {{box:anchor/door}} minecraft:air` in the function the trigger runs,
/// once the lever is thrown; the step carries the lever's row, and the
/// region model dates the fill at the trigger's step. With the line deleted
/// the trigger opens nothing and the exit is refused (`DW0317`).
#[test]
fn a_when_trigger_that_opens_the_way_by_a_content_line_is_performed() {
    let dir = library("trigger-run", lever);
    let body = "fill {{box:anchor/door}} minecraft:air\n";
    let campaign = |body: &str| {
        let mut c = trigger_campaign_doing(&[THROWN], SAID, RUN);
        delvec::compiler::authored::content::install_reads(
            &mut c,
            &delvec::compiler::authored::content::from_inputs(&inputs(body)),
        );
        c
    };
    let r = try_build(&campaign(body), &dir, &inputs(body));
    let path = json(&r, "critical-path.json");
    let w = trigger_step(&path);
    println!("the trigger step: {w:#}");
    assert_eq!(acts_of(&w)[0]["input"], "use");
    assert!(acts_of(&w)[0]["stand"].is_array(), "a use names its stand");
    // The datapack announces the trigger's firing, the line the step passes on.
    let out = r.as_ref().unwrap();
    let fired = out
        .iter()
        .filter(|(k, _)| k.ends_with(".mcfunction"))
        .filter(|(_, v)| {
            let t = String::from_utf8_lossy(v);
            t.contains("[dw:complete hello-world trigger/w]")
        })
        .count();
    println!("functions announcing `trigger/w`: {fired}");
    assert!(fired > 0, "no fired marker for the performed trigger");
    // The line deleted: nothing opens the door.
    let (code, m) = message(try_build(
        &campaign("say nothing\n"),
        &dir,
        &inputs("say nothing\n"),
    ));
    println!("{code}: {m}");
    assert_eq!(code, "DW0317");
}

/// spec-0148 §7.1: **an atom that holds as the cell stands at its step owes
/// no act.** Lever `a` is to be thrown and lever `b` left down; `b` is
/// assembled down, and nothing on the path throws it, so the exported step
/// carries `a`'s row alone — a row for `b` would send the bot to throw it,
/// breaking the condition it waits on. Asked of every input alike.
#[test]
fn a_lever_left_as_it_stands_owes_no_row() {
    let dir = library("lever-left", |s| {
        lever(s);
        s.set_cell(
            LEVER_B,
            PaletteEntry::with_props(
                "minecraft:lever",
                &[("face", "floor"), ("facing", "north"), ("powered", "false")],
            ),
            None,
        );
    });
    let left = "unless block {{pos:lever-b}} minecraft:lever[powered=true]";
    let r = build(&dir, &campaign(&[THROWN, left], OPEN));
    let sets = sets_of(&json(&r, "critical-path.json"));
    println!("the rows: {sets:#?}");
    assert_eq!(sets.len(), 1, "lever `b` stands as asked: {sets:#?}");
    assert_eq!(sets[0]["cell"], serde_json::json!([2, 65, 5]));
    assert_eq!(sets[0]["input"], "use");
}

/// **The entry bot fixture** (`crates/delvec/tests/fixtures/entry-bot`):
/// hello-world with a target shot (`obj/hit`), a plate stood on
/// (`obj/stand`), and a `when` trigger over a lever thrown and a lever left
/// down whose `run` opens the keeper's door by the campaign's own `fill`.
/// Built by the binary over the test library with the four blocks planted;
/// the exported path carries one row per act owed, and none for the lever
/// left as it stands.
///
/// It is also how the run against the pinned server is made: with
/// `DW_ENTRY_BOT_OUT=<dir>` the build is written to `<dir>` (relative to
/// `validation/`, or absolute), and
/// `EULA=TRUE validation/bot-run.sh --project <id> --output <dir>` walks it.
#[test]
fn the_entry_bot_fixture_builds_with_one_row_per_act_owed() {
    let dir = library("bot", |s| {
        lever(s);
        s.set_cell(
            LEVER_B,
            PaletteEntry::with_props(
                "minecraft:lever",
                &[("face", "floor"), ("facing", "north"), ("powered", "false")],
            ),
            None,
        );
        plate(s, PLATE);
        target(s);
    });
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let fixture = root.join("tests/fixtures/entry-bot");
    let out = match std::env::var("DW_ENTRY_BOT_OUT") {
        Ok(d) if Path::new(&d).is_absolute() => std::path::PathBuf::from(d),
        Ok(d) => root.join("../../validation").join(d),
        Err(_) => Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("entry-bot-out-{}", std::process::id())),
    };
    let _ = std::fs::remove_dir_all(&out);
    let r = std::process::Command::new(env!("CARGO_BIN_EXE_delvec"))
        .arg("build")
        .arg(&fixture)
        .arg("-o")
        .arg(&out)
        .arg("--prefabs")
        .arg(&dir)
        .output()
        .unwrap();
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let path: serde_json::Value =
        serde_json::from_slice(&std::fs::read(out.join("critical-path.json")).unwrap()).unwrap();
    let steps = path["steps"].as_array().unwrap();
    // Format 23 (spec-0150 §5): each `when` step is a `perform` step, and
    // each row it owes is made as inputs — a shot as the bow held, the look
    // along its arc and the draw, a use as a `use-block` on the cell, a touch
    // as the `go` into the place.
    let inputs = |w: &serde_json::Value| -> Vec<String> {
        w["steps"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["do"].as_str().unwrap().to_string())
            .collect()
    };
    let whens: Vec<(String, Vec<String>)> = steps
        .iter()
        .filter(|s| s["action"] == "perform" && s["of"]["verb"] == "when")
        .map(|s| (s["of"]["id"].as_str().unwrap().to_string(), inputs(s)))
        .collect();
    println!("when steps: {whens:?}");
    use serde_json::json;
    let v = |xs: &[&str]| xs.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    assert_eq!(
        whens,
        vec![
            (
                "obj/hit".to_string(),
                v(&["go", "hold", "look", "use-item"])
            ),
            ("obj/stand".to_string(), v(&["go"])),
            ("trigger/levers".to_string(), v(&["go", "use-block"])),
        ]
    );
    let of = |id: &str| {
        steps
            .iter()
            .find(|s| s["of"]["id"] == id)
            .unwrap_or_else(|| panic!("no step of {id}"))
    };
    // The shot is aimed at its block and takes its tries; the lever's use
    // lands on the lever's cell, on a face, and states the lever's outline
    // (spec-0150 §3, `target.outline`: what the bot's pick meets there).
    let hit = of("obj/hit");
    assert_eq!(hit["steps"][2]["target"], json!({"cell": [9, 67, 1]}));
    assert_eq!(hit["tries"], 20);
    let levers = of("trigger/levers");
    assert_eq!(levers["steps"][1]["target"]["cell"], json!([2, 65, 5]));
    assert!(
        levers["steps"][1]["target"]["outline"]
            .as_array()
            .is_some_and(|o| !o.is_empty()),
        "{levers}"
    );
    assert!(levers["steps"][1]["face"].is_string(), "{levers}");
    assert_eq!(
        levers["passes"],
        json!([{"fired": "trigger/levers", "once": true}])
    );
    let at = |f: &dyn Fn(&serde_json::Value) -> bool| steps.iter().position(f).unwrap();
    assert!(
        at(&|s| s["of"]["id"] == "trigger/levers") < at(&|s| s["of"]["id"] == "obj/exit"),
        "the door is opened before the exit is walked"
    );
    println!("built at {}", out.display());
}
