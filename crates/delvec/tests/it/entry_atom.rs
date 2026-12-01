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

use crate::content_space::{message, parse_hw, prefabs_with, try_build, verdict};

use std::collections::BTreeMap;
use std::path::Path;

use delvec::admit::structure::{PaletteEntry, Structure};
use delvewright_dsl::DSL_VERSION;

/// The local cells the blocks are planted at (world = local + `[0, 64, 0]`).
const LEVER: [i32; 3] = [2, 1, 5];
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
fn sets_of(path: &serde_json::Value) -> Vec<serde_json::Value> {
    let steps = path["steps"].as_array().unwrap();
    let w = steps
        .iter()
        .find(|s| s["action"] == "when")
        .unwrap_or_else(|| panic!("no when step: {path:#}"));
    w["sets"].as_array().unwrap().clone()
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
    assert_eq!(sets[0]["value"], "true");
    assert!(sets[0]["stand"].is_array(), "a use names its stand");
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
    let sets = sets_of(&path);
    println!("the plate's row: {sets:#?}");
    assert_eq!(sets[0]["input"], "touch");
    assert!(sets[0].get("stand").is_none(), "a touch is the stand");
    let w = path["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["action"] == "when")
        .unwrap()
        .clone();
    assert_eq!(w["place"]["lo"], serde_json::json!([2, 65, 2]));
    assert_eq!(w["stand"], serde_json::json!([2, 65, 2]));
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
    let sets = sets_of(&json(&r, "critical-path.json"));
    println!("the target's row: {sets:#?}");
    assert_eq!(sets[0]["input"], "shot");
    assert_eq!(sets[0]["hold"], "lapses=8");
    assert!(sets[0]["stand"].is_array());
    let (code, m) = message(build(&dir, &campaign(&[HIT], OPEN)));
    println!("{code}: {m}");
    assert_eq!(code, "DW1090");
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

/// spec-0148 §7.1 with §8.4: an entry's cell is opaque where any frame may
/// ever stand over it, of any origin — here the reach of a solid body the
/// content makes. A plate on the roof and a boat a function makes on it:
/// the conditions ledger reads the clause opaque, naming the boat; with no
/// boat the same clause is an entry. The condition is asked by nothing, so
/// the build stands and the ledger is what says it.
#[test]
fn a_plate_a_solid_body_may_stand_on_is_no_entry() {
    use delvec::compiler::authored::content;
    const ROOF: [i32; 3] = [5, 5, 5];
    let dir = prefabs_with("entry-boat", &[("plate-roof", ROOF)]);
    let nbt = dir.join("hello-room.nbt");
    let mut s = Structure::read(&std::fs::read(&nbt).unwrap()).unwrap();
    plate(&mut s, ROOF);
    s.set_cell(
        [ROOF[0], ROOF[1] - 1, ROOF[2]],
        PaletteEntry::simple("minecraft:stone"),
        None,
    );
    std::fs::write(&nbt, s.write()).unwrap();
    let quests = crate::content_space::quests_doc(
        &format!("{OPEN}, {}", crate::content_space::RUN),
        "anchor/exit",
        r#", "conditions": [ { "id": "condition/c", "subject": "party",
             "test": ["if block {{pos:plate-roof}} minecraft:stone_pressure_plate[powered=true]"] } ]"#,
    );
    let reading = |body: &str| {
        let mut c = parse_hw(&quests);
        delvec::compiler::condition::install(&mut c);
        let inputs = crate::content_space::inputs(body);
        content::install_reads(&mut c, &content::from_inputs(&inputs));
        let r = try_build(&c, &dir, &inputs);
        let conds = json(&r, "validation/conditions.json");
        println!("`{}`: {}", body.trim(), conds["rows"][0]["clauses"][0]);
        conds["rows"][0]["clauses"][0].clone()
    };
    let bare = reading("say nothing\n");
    assert_eq!(bare["reading"], "entry", "{bare}");
    let boat = reading("summon minecraft:oak_boat {{pos:plate-roof}}\n");
    assert_eq!(boat["reading"], "opaque", "{boat}");
    assert!(boat.to_string().contains("oak_boat"), "{boat}");
}
