//! **A camera pictures the world as a story beat leaves it** (spec-0089).
//!
//! The fixture is hello-world with three more region writes, each in a corner
//! of `hello-room` no leg walks:
//!
//! - completing `obj/talk` (forced) opens the door **and** fills a pillar of
//!   gold at `anchor/pillar`;
//! - completing `obj/exit` (forced, the last objective) fills a second cell
//!   of the pillar's column one higher (`anchor/pillar-top`), so the end state
//!   holds a write no earlier configuration does;
//! - a trapped chest's payload (a beat nobody has to play) lays a plank at
//!   `anchor/plank`.
//!
//! Every world here is written by [`delvec::compiler::view::world`] and read
//! back by `tools/lib/anvil.py`, the reader `tools/ci/check-written-world.py`
//! uses, so what is asserted is what the renderer is handed.

use crate::common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use delvec::compiler::blockstate::BlockMap;
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::PrefabRegistry;
use delvec::compiler::view::{beat, camera, world};
use delvewright_dsl::{Campaign, DSL_VERSION, RawCampaign, parse_campaign};

fn tmp(tag: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("post-beat-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn hw(name: &str) -> String {
    std::fs::read_to_string(common::hello_world_dir().join(name)).unwrap()
}

/// The pinned library with three more point anchors on `hello-room`: a floor
/// corner for the pillar, a ceiling cell for the collapse, a far floor corner
/// for the plank (local coordinates; the room's origin is the world's).
fn prefabs(tag: &str) -> PathBuf {
    let dir = tmp(&format!("{tag}-prefabs"));
    common::copy_dir_all(&common::prefabs_dir(), &dir);
    let path = dir.join("hello-room.json");
    let mut meta: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    meta["anchors"]["anchor/pillar"] = serde_json::json!({ "pos": [1, 1, 1] });
    meta["anchors"]["anchor/pillar-top"] = serde_json::json!({ "pos": [1, 3, 1] });
    meta["anchors"]["anchor/plank"] = serde_json::json!({ "pos": [9, 1, 9] });
    meta["anchors"]["anchor/pulse"] = serde_json::json!({ "pos": [9, 1, 5] });
    std::fs::write(&path, serde_json::to_string_pretty(&meta).unwrap()).unwrap();
    dir
}

const PILLAR: &str = r#"{ "type": "fill-region",
    "region": { "anchor": "anchor/pillar", "extent": [0, 1, 0] },
    "block": "minecraft:gold_block" }"#;

const CAP: &str = r#"{ "type": "fill-region",
    "region": { "anchor": "anchor/pillar-top", "extent": [0, 0, 0] },
    "block": "minecraft:copper_block" }"#;

const PLANK: &str = r#"{ "type": "fill-region",
    "region": { "anchor": "anchor/plank", "extent": [0, 0, 0] },
    "block": "minecraft:oak_planks" }"#;

fn quests() -> String {
    format!(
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
        "on_objective_complete": {{
          "obj/talk": [ {{ "type": "open-gate", "anchor": "anchor/door" }}, {PILLAR} ],
          "obj/exit": [ {CAP} ]
        }},
        "on_complete": [ {{ "type": "campaign-complete" }} ]
      }}
    ],
    "traps": [ {{
      "id": "trap/plank-drop",
      "at": "anchor/exit",
      "trigger": "trapped-chest",
      "lethality": "nonlethal",
      "payload": [ {PLANK} ]
    }} ]
  }}
}}"#
    )
}

fn campaign() -> Campaign {
    campaign_over(&quests())
}

fn campaign_over(quests: &str) -> Campaign {
    parse_campaign(&RawCampaign {
        world: hw("world.json"),
        npcs: hw("npcs.json"),
        classes: hw("classes.json"),
        quest_plan: hw("quest-plan.json"),
        quests: quests.to_string(),
        dialogue: hw("dialogue.json"),
        world_edits: None,
        geometry_brief: None,
        layout_graph: None,
        site_plan: None,
        detail_plan: None,
        design: None,
    })
    .expect("campaign parses")
}

fn cam(name: &str, after: Option<&str>) -> camera::Camera {
    camera::Camera {
        after: after.map(|s| camera::CameraAfter::parse(s).unwrap()),
        answers: Some("concept/keep".into()),
        fov: 70.0,
        height: 90,
        name: name.into(),
        note: None,
        pitch: 10.0,
        pos: [5.5, 66.62, 2.5],
        sky: None,
        source: camera::Source::Estimated,
        spp: 16,
        stage: None,
        width: 160,
        yaw: 0.0,
    }
}

/// Where every camera stands, and the worlds they stand in, for the fixture.
fn stands(tag: &str, cams: &[camera::Camera]) -> Result<(beat::Stands, BlockMap), String> {
    stands_in(tag, &campaign(), cams)
}

fn stands_in(
    tag: &str,
    c: &Campaign,
    cams: &[camera::Camera],
) -> Result<(beat::Stands, BlockMap), String> {
    let lib = prefabs(tag);
    let reg = PrefabRegistry::load_dir(&lib).unwrap();
    let plan = Plan::build(c, &reg).expect("plan builds");
    let structures = common::plan_structures_with_trap_triggers(&plan, &lib);
    let assembled = delvec::compiler::assembled::assemble(&plan, &structures);
    let world = delvec::compiler::nav::World::from_occupancy(
        delvec::compiler::assembled::occupancy_over(&assembled.blocks, &assembled.open_gates),
        delvec::compiler::nav::Premises::of_plan(&plan, assembled.gate_seals.clone()),
    );
    let relight = delvec::compiler::light::relight_over(&plan, &assembled);
    let base = beat::picture_base(&plan, &assembled, &relight.placements);
    beat::stands(&plan, &world, &base, cams, &Default::default()).map(|s| (s, base))
}

/// Read a written world back through `tools/lib/anvil.py`: every non-air cell
/// as `"x,y,z" -> state`.
fn read_back(dir: &Path) -> BTreeMap<String, String> {
    let lib = common::repo_root().join("tools/lib");
    let script = format!(
        "import sys, json, pathlib\nsys.path.insert(0, {lib:?})\nimport anvil\n\
         cells = anvil.cells(pathlib.Path({dir:?}))\n\
         print(json.dumps({{f'{{x}},{{y}},{{z}}': s for (x, y, z), s in cells.items()}}))\n",
        lib = lib.display().to_string(),
        dir = dir.display().to_string(),
    );
    let path = dir.with_extension("read.py");
    std::fs::write(&path, script).unwrap();
    let o = Command::new("python3")
        .arg(&path)
        .output()
        .expect("python3 runs");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}

fn write(
    tag: &str,
    key: &str,
    blocks: &BlockMap,
) -> (world::WrittenWorld, BTreeMap<String, String>) {
    let dir = tmp(&format!("{tag}-{key}"));
    let w = world::write(
        blocks,
        &|_| "minecraft:plains".to_string(),
        [5, 65, 2],
        &world::Ground::void(),
        &dir,
    )
    .unwrap();
    (w, read_back(&dir))
}

fn base_name(s: Option<&String>) -> Option<&str> {
    s.map(|s| s.split('[').next().unwrap())
}

/// **Criterion 2 — the configuration is the proofs'.**
#[test]
fn a_camera_after_a_step_holds_what_the_proofs_hold_there() {
    let cams = [
        cam("before", None),
        cam("after-talk", Some("obj/talk")),
        cam("after-exit", Some("obj/exit")),
    ];
    let (stood, _) = stands("c2", &cams).expect("every camera stands somewhere");
    let keys: Vec<&str> = stood.stands.iter().map(|s| s.key.as_str()).collect();
    assert_eq!(keys, ["at-load", "after-obj-talk", "after-obj-exit"]);
    let map = |k: &str| &stood.worlds.iter().find(|(key, _)| key == k).unwrap().1;
    let (_, load) = write("c2", "at-load", map("at-load"));
    let (_, talk) = write("c2", "after-talk", map("after-obj-talk"));
    let (_, exit) = write("c2", "after-exit", map("after-obj-exit"));

    // The forced fill: in the world after `obj/talk`, not at load.
    for y in 64..=66 {
        let cell = format!("1,{y},1");
        if y == 64 {
            continue; // the floor
        }
        assert_eq!(
            base_name(talk.get(&cell)),
            Some("minecraft:gold_block"),
            "{cell}"
        );
        assert_ne!(
            base_name(load.get(&cell)),
            Some("minecraft:gold_block"),
            "{cell}"
        );
    }
    // The door the same beat opens: shut at load, open after.
    assert_eq!(base_name(load.get("4,65,6")), Some("minecraft:iron_bars"));
    assert_eq!(talk.get("4,65,6"), None, "the door is open after obj/talk");
    // After the last step: every forced write — the pillar, the door, and
    // the cap only the last step lays.
    assert_eq!(base_name(exit.get("1,65,1")), Some("minecraft:gold_block"));
    assert_eq!(exit.get("4,65,6"), None);
    assert_eq!(
        base_name(exit.get("1,67,1")),
        Some("minecraft:copper_block")
    );
    assert_ne!(
        base_name(talk.get("1,67,1")),
        Some("minecraft:copper_block")
    );
    // The unforced plank is in no picture.
    for (what, w) in [("load", &load), ("talk", &talk), ("exit", &exit)] {
        assert_ne!(
            base_name(w.get("9,65,9")),
            Some("minecraft:oak_planks"),
            "{what}"
        );
    }
    let after_exit = &stood.stands[2];
    assert_eq!(after_exit.unforced, 1, "the plank is counted as not laid");
    assert!(after_exit.cells_moved > 0);
}

/// **A block only a pressed button writes is in no world** (`DW0955`). A
/// trigger's `set-block` lays a redstone block beside a bell for a few ticks and
/// clears it; the party presses the button, or does not, so the world at load
/// and every world a camera stands in hold air there, as the server does. The
/// walk still takes the cell as written (the region model is unchanged).
#[test]
fn a_block_only_a_pressed_button_writes_is_in_no_world() {
    let mut doc: serde_json::Value = serde_json::from_str(&quests()).unwrap();
    doc["content"]["triggers"] = serde_json::json!([{
        "id": "trigger/ring",
        "at": "anchor/exit",
        "on": { "on": "use" },
        "prop": { "block": "minecraft:stone_button[face=floor,facing=east,powered=false]" },
        "answers": { "done": "Already done." },
        "effects": [
            { "type": "set-block", "anchor": "anchor/pulse", "block": "minecraft:redstone_block" },
            { "type": "sequence", "steps": [ { "at_ticks": 4, "effects": [
                { "type": "set-block", "anchor": "anchor/pulse", "block": "minecraft:air" }
            ] } ] }
        ]
    }]);
    let c = campaign_over(&doc.to_string());
    let cams = [cam("before", None), cam("after-exit", Some("obj/exit"))];
    let (stood, _) = stands_in("pressed", &c, &cams).expect("every camera stands somewhere");
    for (key, name) in [("at-load", "load"), ("after-obj-exit", "exit")] {
        let map = &stood.worlds.iter().find(|(k, _)| k == key).unwrap().1;
        let (_, back) = write("pressed", key, map);
        assert_ne!(
            base_name(back.get("9,65,5")),
            Some("minecraft:redstone_block"),
            "the {name} world holds a block only a pressed button writes"
        );
        // The control: the world is the fixture's, not an empty one.
        assert!(!back.is_empty(), "the {name} world is the fixture's");
    }
}

/// **Criterion 2's second half**: one function lays region writes over a
/// block map — `nav::lay_writes`, which a configuration's bytes
/// (`RegionState::blocks_over`) and a picture's moment
/// (`view::moment::Laid`) both lay through — and every site that walks a
/// state's laid writes is in `compiler/nav`.
#[test]
fn one_function_lays_a_configuration() {
    let src = common::repo_root().join("crates/delvec/src");
    let mut sites = Vec::new();
    let mut writers = Vec::new();
    let mut stack = vec![src];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let text = std::fs::read_to_string(&p).unwrap();
                for (i, line) in text.lines().enumerate() {
                    let t = line.trim_start();
                    let walks_laid = t.starts_with("for ")
                        && t.contains("laid")
                        && t.contains("block")
                        && (t.contains(" in &") || t.ends_with(" in laid {"));
                    if walks_laid {
                        sites.push(format!("{}:{}", p.display(), i + 1));
                    }
                    if t.contains("fn lay_writes(") {
                        writers.push(format!("{}:{}", p.display(), i + 1));
                    }
                }
            }
        }
    }
    eprintln!(
        "laid-write sites: {} — {sites:?}; writers: {writers:?}",
        sites.len()
    );
    assert_eq!(writers.len(), 1, "{writers:?}");
    assert!(
        writers[0].contains("compiler/nav/route/region.rs"),
        "{writers:?}"
    );
    assert!(!sites.is_empty());
    assert!(
        sites.iter().all(|s| s.contains("compiler/nav/")),
        "{sites:?}"
    );
}

/// **A setup write and a later beat on one cell**: the placements ledger lays
/// stone at the pillar's foot at world setup, and `obj/talk`'s fill lays gold
/// there. The world after `obj/talk` holds the gold — every write in firing
/// order — and its count of moved cells is the count of cells its bytes
/// differ from load's in.
#[test]
fn a_beat_s_write_lands_over_the_setup_s() {
    let lib = prefabs("setup-row");
    let c = campaign();
    let reg = PrefabRegistry::load_dir(&lib).unwrap();
    let plan = Plan::build(&c, &reg).expect("plan builds");
    let structures = common::plan_structures_with_trap_triggers(&plan, &lib);
    let assembled = delvec::compiler::assembled::assemble(&plan, &structures);
    let world = delvec::compiler::nav::World::from_occupancy(
        delvec::compiler::assembled::occupancy_over(&assembled.blocks, &assembled.open_gates),
        delvec::compiler::nav::Premises::of_plan(&plan, assembled.gate_seals.clone()),
    );
    let relight = delvec::compiler::light::relight_over(&plan, &assembled);
    let base = beat::picture_base(&plan, &assembled, &relight.placements);
    let setup = delvec::compiler::placed::Placed::block(
        delvec::compiler::placed::Firing::Setup,
        [1, 65, 1],
        "minecraft:stone",
    );
    let ledger = delvec::compiler::placed::Ledger { rows: vec![setup] };
    let cams = [cam("before", None), cam("after-talk", Some("obj/talk"))];
    let stood = beat::stands(&plan, &world, &base, &cams, &ledger).unwrap();
    let map = |k: &str| &stood.worlds.iter().find(|(key, _)| key == k).unwrap().1;
    let (load, talk) = (map("at-load"), map("after-obj-talk"));
    let at = |m: &BlockMap, c: [i32; 3]| m.get(&c).map(|s| s.as_str().to_string());
    assert_eq!(at(load, [1, 65, 1]).as_deref(), Some("minecraft:stone"));
    assert_eq!(
        at(talk, [1, 65, 1])
            .as_deref()
            .map(|s| s.split('[').next().unwrap()),
        Some("minecraft:gold_block"),
        "the beat's fill lands over the setup's stone"
    );
    let mut cells: std::collections::BTreeSet<[i32; 3]> = load.keys().collect();
    cells.extend(talk.keys());
    let differ = cells
        .iter()
        .filter(|c| at(load, **c) != at(talk, **c))
        .count();
    assert_eq!(
        stood.stands[1].cells_moved, differ,
        "the count is the bytes'"
    );
}

/// **Criterion 3 — refusals**, each under `DW0721`'s rules with the remedy
/// stated, through the one reader every caller asks.
#[test]
fn a_camera_s_after_is_refused_where_it_names_nothing_to_picture() {
    let cases = [
        (
            "obj/nowhere",
            "is no step of the critical path",
            "Steps: obj/talk, obj/exit",
        ),
        (
            "obj/talk@branch/none",
            "names no branch the build declares",
            "Branches",
        ),
    ];
    for (after, said, remedy) in cases {
        let err = stands("c3", &[cam("x", Some(after))]).unwrap_err();
        assert!(err.contains(said) && err.contains(remedy), "{after}: {err}");
        assert!(
            err.contains("camera `x`"),
            "{after}: the camera is named: {err}"
        );
    }
    // `--after` that does not parse.
    for bad in ["talk", "obj/", "obj/talk@", "step/3"] {
        let err = camera::CameraAfter::parse(bad).unwrap_err();
        assert!(err.contains("<step>[@<path>]"), "{bad}: {err}");
    }
}

/// A plain hello-room campaign whose `on_objective_complete` is `bundles`,
/// planned, assembled and asked where `cams` stand.
fn plain_stands(
    bundles: serde_json::Value,
    cams: &[camera::Camera],
) -> Result<beat::Stands, String> {
    let lib = common::prefabs_dir();
    let mut q: serde_json::Value = serde_json::from_str(&quests()).unwrap();
    q["content"]["quests"][0]["on_objective_complete"] = bundles;
    // A first step before the keeper, so a step exists before any beat fires.
    q["content"]["quests"][0]["objectives"] = serde_json::json!([
        { "type": "reach-anchor", "id": "obj/look", "anchor": "anchor/keeper-stand", "radius": 2 },
        { "type": "talk-to", "id": "obj/talk", "npc": "npc/keeper", "after": ["obj/look"] },
        { "type": "reach-anchor", "id": "obj/exit", "anchor": "anchor/exit", "radius": 2,
          "after": ["obj/talk"] }
    ]);
    q["content"]["traps"] = serde_json::json!([]);
    let c = parse_campaign(&RawCampaign {
        world: hw("world.json"),
        npcs: hw("npcs.json"),
        classes: hw("classes.json"),
        quest_plan: hw("quest-plan.json"),
        quests: q.to_string(),
        dialogue: hw("dialogue.json"),
        world_edits: None,
        geometry_brief: None,
        layout_graph: None,
        site_plan: None,
        detail_plan: None,
        design: None,
    })
    .unwrap();
    let reg = PrefabRegistry::load_dir(&lib).unwrap();
    // The route proofs are the build's; the plan is what a camera is asked of.
    let plan = Plan::build(&c, &reg).unwrap();
    let structures = common::plan_structures_with_trap_triggers(&plan, &lib);
    let assembled = delvec::compiler::assembled::assemble(&plan, &structures);
    let world = delvec::compiler::nav::World::from_occupancy(
        delvec::compiler::assembled::occupancy_over(&assembled.blocks, &assembled.open_gates),
        delvec::compiler::nav::Premises::of_plan(&plan, assembled.gate_seals.clone()),
    );
    let base = beat::picture_base(&plan, &assembled, &[]);
    beat::stands(&plan, &world, &base, cams, &Default::default())
}

/// **Criterion 3 — an after equal to load**: a step after which no block moves
/// is refused, naming the first step after which one does — or saying the path
/// moves none.
#[test]
fn a_step_after_which_nothing_moves_is_refused_naming_the_first_that_does() {
    // After `obj/look` nothing has fired, so the world is the load world;
    // `obj/talk` opens the door.
    let door = serde_json::json!({
        "obj/talk": [ { "type": "open-gate", "anchor": "anchor/door" } ]
    });
    let err = plain_stands(door.clone(), &[cam("t", Some("obj/look"))]).unwrap_err();
    assert!(
        err.contains("is the world at load — no block, no member of the cast and no sky differs")
            && err.contains("REMOVE `after` from camera `t`")
            && err.contains("the first on the critical path is `obj/talk`"),
        "{err}"
    );
    let ok = plain_stands(door, &[cam("e", Some("obj/talk"))]).unwrap();
    assert_eq!(ok.stands[0].cells_moved, 6, "the door's six cells");
    // A path that moves nothing at all says so.
    let err = plain_stands(serde_json::json!({}), &[cam("t", Some("obj/look"))]).unwrap_err();
    assert!(
        err.contains(
            "the critical path moves no block, no member of the cast and no sky after a step it carries once"
        ),
        "{err}"
    );
}

/// **Criterion 4 — the writer is whole and deterministic.**
#[test]
fn the_writer_is_whole_and_deterministic() {
    let (stood, _) = stands("c4", &[cam("x", Some("obj/talk"))]).unwrap();
    let blocks = &stood.worlds[0].1;
    let biome = |c: [i32; 3]| -> String {
        if c[0] < 4 {
            "minecraft:plains".into()
        } else {
            "minecraft:desert".into()
        }
    };
    let a = world::encode(blocks, &biome, [5, 65, 2], &world::Ground::void());
    let b = world::encode(blocks, &biome, [5, 65, 2], &world::Ground::void());
    assert_eq!(a, b, "two writes of one map are byte-identical");
    let dir = tmp("c4-x");
    let w = world::write(blocks, &biome, [5, 65, 2], &world::Ground::void(), &dir).unwrap();
    assert_eq!(w, a, "the files written are the bytes encoded");
    let back = read_back(&dir);
    // Read back cell for cell equal, every state completed by the pinned
    // defaults the writer fills.
    let reg = delvewright_dsl::blocks::BlockRegistry::v1_21_11();
    let mut compared = 0usize;
    for (c, s) in blocks {
        let key = format!("{},{},{}", c[0], c[1], c[2]);
        let got = back
            .get(&key)
            .unwrap_or_else(|| panic!("{key} not read back"));
        let (name, _) = s.as_str().split_once('[').unwrap_or((s.as_str(), ""));
        assert!(got.starts_with(name), "{key}: wrote {s}, read {got}");
        for (k, v) in s
            .as_str()
            .split_once('[')
            .map(|(_, p)| p.trim_end_matches(']'))
            .unwrap_or("")
            .split(',')
            .filter(|p| !p.is_empty())
            .filter_map(|p| p.split_once('='))
        {
            assert!(got.contains(&format!("{k}={v}")), "{key}: {s} vs {got}");
        }
        if let Some(d) = reg.default_state(name) {
            for k in d.keys() {
                assert!(
                    got.contains(&format!("{k}=")),
                    "{key}: {got} lacks default {k}"
                );
            }
        }
        compared += 1;
    }
    assert_eq!(compared, blocks.len());
    assert_eq!(
        back.len(),
        blocks.len(),
        "nothing read back that was not written"
    );
    // The bytes: zero timestamps, the pinned DataVersion, full status, sections
    // only where cells are, packing at max(4, ceil(log2 n)) / ceil(log2 n).
    let o = Command::new("python3")
        .arg("-c")
        .arg(format!(
            "import sys, pathlib, struct\nsys.path.insert(0, {lib:?})\nimport anvil\n\
             d = pathlib.Path({dir:?})\n\
             for f in sorted((d / 'region').glob('r.*.mca')):\n\
             \x20   raw = f.read_bytes()\n\
             \x20   assert raw[4096:8192] == bytes(4096), 'timestamps'\n\
             \x20   for cx, cz, ts, comp, root in anvil.region_chunks(f):\n\
             \x20       r = root.value\n\
             \x20       assert ts == 0 and comp == 2\n\
             \x20       assert r['DataVersion'].value == {dv} and r['Status'].value == 'minecraft:full', r\n\
             \x20       for s in r['sections'].value:\n\
             \x20           assert s.value['Y'].kind == anvil.T_BYTE, 'a section Y is a byte'\n\
             \x20           bs = s.value['block_states'].value; n = len(bs['palette'].value)\n\
             \x20           assert any(p.value['Name'].value != 'minecraft:air' for p in bs['palette'].value)\n\
             \x20           if n == 1: assert 'data' not in bs\n\
             \x20           else: assert len(bs['data'].value) == -(-4096 // (64 // max(4, (n - 1).bit_length())))\n\
             \x20           bi = s.value['biomes'].value; m = len(bi['palette'].value)\n\
             \x20           if m == 1: assert 'data' not in bi\n\
             \x20           else: assert len(bi['data'].value) == -(-64 // (64 // anvil.biome_bits(m)))\n\
             print('ok')\n",
            lib = common::repo_root().join("tools/lib").display().to_string(),
            dir = dir.display().to_string(),
            dv = world::DATA_VERSION,
        ))
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
}

// ---------------------------------------------------------------------------
// Through the binary: hello-world, whose `obj/talk` opens the door
// ---------------------------------------------------------------------------

const BIN: &str = env!("CARGO_BIN_EXE_delvec");

fn run(args: &[&str]) -> (i32, String) {
    let o = Command::new(BIN).args(args).output().unwrap();
    (
        o.status.code().unwrap_or(-1),
        format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        ),
    )
}

/// A hello-world copy with one approved picture and `cameras` as its record
/// (the fixture's lens, `tests/fixtures/post-beat-camera/cameras.json`, with
/// `after` per camera as given).
fn hello(tag: &str, cameras: &[(&str, Option<&str>)]) -> PathBuf {
    let camp = tmp(&format!("{tag}-camp"));
    common::copy_dir_all(&common::hello_world_dir(), &camp);
    std::fs::create_dir_all(camp.join("design/concept")).unwrap();
    std::fs::write(camp.join("design/concept/keep.png"), b"not read").unwrap();
    std::fs::write(
        camp.join("design.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "dsl_version": DSL_VERSION, "campaign_id": "hello-world", "stage": "design",
            "content": {"references": [
                {"name": "concept/keep", "shows": "x", "time": "noon", "weather": "clear"}
            ]}
        }))
        .unwrap(),
    )
    .unwrap();
    let fixture: serde_json::Value = serde_json::from_slice(
        &std::fs::read(
            common::repo_root().join("crates/delvec/tests/fixtures/post-beat-camera/cameras.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let base = fixture["cameras"][0].clone();
    let cams: Vec<serde_json::Value> = cameras
        .iter()
        .map(|(name, after)| {
            let mut c = base.clone();
            c["name"] = serde_json::json!(name);
            if let Some(a) = after {
                c["after"] = serde_json::json!({ "step": a });
            }
            c
        })
        .collect();
    std::fs::write(
        camp.join("design/cameras.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"campaign_id": "hello-world", "cameras": cams}),
        )
        .unwrap(),
    )
    .unwrap();
    camp
}

fn built(tag: &str, camp: &Path) -> PathBuf {
    let out = tmp(&format!("{tag}-out"));
    let (code, log) = run(&[
        "build",
        camp.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        common::prefabs_dir().to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{log}");
    out
}

fn cameras(build: &Path, camp: &Path, out: &Path, extra: &[&str]) -> (i32, String) {
    let mut args = vec![
        "--prefabs",
        common::prefabs_dir().to_str().unwrap().to_owned().leak(),
        "cameras",
        build.to_str().unwrap(),
        "--campaign",
        camp.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        // Every frame here is drawn on the CPU backend, whose bytes are a
        // function of the inputs alone.
        "--backend",
        "cpu",
    ];
    args.extend_from_slice(extra);
    run(&args)
}

fn json(path: &Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

/// **Criterion 8 — the binding line**, on a record with no `after` and on one
/// with, the count of moved cells equal to the cells `blocks_over` changed
/// (hello-world's door: its six cells), and the step's position read off the
/// build's own path.
#[test]
fn cameras_print_where_every_camera_stands() {
    let camp = hello("c8-plain", &[("hero", None)]);
    let out = built("c8-plain", &camp);
    let scenes = tmp("c8-plain-scenes");
    let (code, log) = cameras(&out, &camp, &scenes, &["--hq"]);
    assert_eq!(code, 0, "{log}");
    assert!(log.contains("after: hero at load"), "{log}");
    assert!(
        log.contains("configurations: 1 written for 1 camera(s), 0 after a step, 1 at load"),
        "{log}"
    );
    assert_eq!(
        log.matches("\nworld: ").count() + usize::from(log.starts_with("world: ")),
        1,
        "{log}"
    );
    assert!(log.contains("world: at-load "), "{log}");

    let camp = hello("c8-door", &[("hero", None), ("door", Some("obj/talk"))]);
    let out = built("c8-door", &camp);
    let steps = json(&out.join("critical-path.json"))["steps"]
        .as_array()
        .unwrap()
        .len();
    let talk = json(&out.join("critical-path.json"))["steps"]
        .as_array()
        .unwrap()
        .iter()
        .position(|s| s["objective"] == "obj/talk")
        .unwrap();
    let scenes = tmp("c8-door-scenes");
    let (code, log) = cameras(&out, &camp, &scenes, &["--hq"]);
    assert_eq!(code, 0, "{log}");
    let want = format!(
        "after: door after obj/talk (step {} of {steps} on the critical path): 6 cells moved from load, 0 of the cast moved, sky as at load, 0 unforced write(s) not laid, 0 block entit(ies) omitted; biomes: at load; clock: as the picture",
        talk + 1
    );
    assert!(log.contains(&want), "`{want}` in:\n{log}");
    assert!(
        log.contains("configurations: 2 written for 2 camera(s), 1 after a step, 1 at load"),
        "{log}"
    );
    assert!(log.contains("world: after-obj-talk "), "{log}");
    let door = json(&scenes.join("hello-world_camera_door.manifest.json"));
    assert_eq!(door["world"]["key"], "after-obj-talk", "{door}");
    // The keeper watches and the lens is within his reach: the frame stands
    // in its world's copy with him turned to the lens.
    assert_eq!(
        door["world"]["path"], "worlds/after-obj-talk.facing-hello-world_camera_door",
        "{door}"
    );
    let hero = json(&scenes.join("hello-world_camera_hero.manifest.json"));
    assert_eq!(hero["world"]["key"], "at-load", "{hero}");
    // The six cells are the door's, read back from the two written worlds.
    let load = read_back(&scenes.join("worlds/at-load"));
    let after = read_back(&scenes.join("worlds/after-obj-talk"));
    let moved: Vec<&String> = load
        .keys()
        .chain(after.keys())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .filter(|k| load.get(*k) != after.get(*k))
        .collect();
    assert_eq!(moved.len(), 6, "{moved:?}");
}

/// **Criterion 7 — byte identity.** Two runs over one record, plan and
/// prefabs draw byte-identical frames and manifests and write byte-identical
/// worlds.
#[test]
fn a_camera_frame_is_the_same_bytes_twice() {
    let camp = hello("c7", &[("hero", None)]);
    let out = built("c7", &camp);
    let mut runs = Vec::new();
    for r in ["a", "b"] {
        let scenes = tmp(&format!("c7-{r}"));
        let (code, log) = cameras(&out, &camp, &scenes, &["--hq"]);
        assert_eq!(code, 0, "{log}");
        runs.push((
            std::fs::read(scenes.join("hello-world_camera_hero.png")).unwrap(),
            std::fs::read(scenes.join("hello-world_camera_hero.manifest.json")).unwrap(),
            std::fs::read(scenes.join("worlds/at-load/level.dat")).unwrap(),
            std::fs::read(scenes.join("worlds/at-load/region/r.0.0.mca")).unwrap(),
        ));
    }
    assert_eq!(runs[0], runs[1], "two runs, one set of bytes");
}

/// **Criterion 1 — the surface.** `delvec schema cameras` exports `after`;
/// `place-camera --after` writes it; `--candidates --pick` carries a
/// candidate's `after` verbatim; `--bracket` writes every candidate with its
/// camera's `after`.
#[test]
fn the_record_carries_after_through_every_writer() {
    let (code, schema) = run(&["schema", "--stage", "cameras"]);
    assert_eq!(code, 0, "{schema}");
    let v: serde_json::Value = serde_json::from_str(&schema).unwrap();
    let defs = v.to_string();
    assert!(
        defs.contains("\"after\"") && defs.contains("CameraAfter"),
        "{schema}"
    );

    let camp = hello("c1", &[("hero", None)]);
    let out = built("c1", &camp);
    // --bracket: every candidate of a camera taken after a step carries it.
    common::patch_file(&camp.join("design/cameras.json"), |v| {
        v["cameras"][0]["after"] = serde_json::json!({"step": "obj/talk"});
    });
    let scenes = tmp("c1-scenes");
    let (code, log) = cameras(&out, &camp, &scenes, &["--bracket", "yaw=8", "--draft"]);
    assert_eq!(code, 0, "{log}");
    let cands = json(&scenes.join("candidates.json"));
    let afters: Vec<&serde_json::Value> = cands["cameras"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| &c["after"])
        .collect();
    assert_eq!(afters.len(), 3);
    assert!(afters.iter().all(|a| a["step"] == "obj/talk"), "{cands}");
    // --candidates --pick: verbatim.
    std::fs::remove_file(camp.join("design/cameras.json")).unwrap();
    let pick = |extra: &[&str]| {
        let mut args = vec![
            "--prefabs",
            common::prefabs_dir().to_str().unwrap().to_owned().leak(),
            "place-camera",
            camp.to_str().unwrap().to_owned().leak(),
            "--name",
            "hero",
            "--answers",
            "concept/keep",
            "--candidates",
            scenes
                .join("candidates.json")
                .to_str()
                .unwrap()
                .to_owned()
                .leak(),
            "--pick",
            "hero.yaw+8",
        ];
        args.extend_from_slice(extra);
        run(&args)
    };
    let (code, log) = pick(&[]);
    assert_eq!(code, 0, "{log}");
    assert!(log.contains("after: hero after obj/talk"), "{log}");
    assert_eq!(
        json(&camp.join("design/cameras.json"))["cameras"][0]["after"]["step"],
        "obj/talk"
    );
    // --after writes it, and keys stay alphabetical: `after` first.
    let (code, log) = pick(&["--after", "obj/exit"]);
    assert_eq!(code, 0, "{log}");
    let text = std::fs::read_to_string(camp.join("design/cameras.json")).unwrap();
    assert!(
        text.contains("\"after\": {\n        \"step\": \"obj/exit\"\n      },\n      \"answers\""),
        "{text}"
    );
}

/// **Criterion 10 — the plan states each shot's configuration.** Every POV
/// shot carries `after: {step, cells_moved}`; the legs walked once the door is
/// open stand in its configuration, and the build wrote that world.
#[test]
fn the_plan_states_where_every_review_frame_stands() {
    let camp = hello("c10", &[("hero", None)]);
    let out = built("c10", &camp);
    let plan = json(&out.join("render-plan.json"));
    let pov: Vec<&serde_json::Value> = plan["shots"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["kind"] == "pov")
        .collect();
    assert!(!pov.is_empty());
    assert!(
        pov.iter().all(|s| s["after"]["cells_moved"].is_u64()),
        "every POV shot states it"
    );
    let moved = pov
        .iter()
        .filter(|s| s["after"]["cells_moved"].as_u64() > Some(0))
        .count();
    // The leg to the exit is walked through the open door: six cells moved,
    // after `obj/talk`; the legs before it stand at load.
    for s in &pov {
        if s["objective"] == "obj/exit" {
            assert_eq!(
                s["after"],
                serde_json::json!({"step": "obj/talk", "cells_moved": 6}),
                "{s}"
            );
        } else {
            assert_eq!(s["after"]["cells_moved"], 0, "{s}");
        }
    }
    assert!(moved > 0 && moved < pov.len(), "{moved} of {}", pov.len());
    // A shot that stands after a step that moved cells stands in that step's
    // world; a shot at load stands in the load world.
    for s in &pov {
        let at_load = s["after"]["cells_moved"] == 0;
        assert_eq!(s["world"] == "at-load", at_load, "{s}");
        assert!(
            out.join("validation/worlds")
                .join(s["world"].as_str().unwrap())
                .join("level.dat")
                .is_file(),
            "the build wrote the world the shot names: {s}"
        );
    }
}

/// `delvec written-world <campaign> -o <dir>`: the load world, no camera record.
fn written_world(camp: &Path, dir: &Path) -> (i32, String) {
    run(&[
        "--prefabs",
        common::prefabs_dir().to_str().unwrap(),
        "written-world",
        camp.to_str().unwrap(),
        "-o",
        dir.to_str().unwrap(),
    ])
}

/// **The written load world needs no camera record.** A campaign with no
/// `design/` at all (the pinned hello-world: no `design.json`, no
/// `design/cameras.json`) — a demo level built without a design gate — is
/// written by `delvec written-world`; and on a campaign that does carry a
/// record, the world it writes is `delvec cameras`' `worlds/at-load` byte for
/// byte, because both go through the one writer.
#[test]
fn the_load_world_is_written_without_a_camera_record() {
    let camp = tmp("ww-bare-camp");
    common::copy_dir_all(&common::hello_world_dir(), &camp);
    assert!(!camp.join("design").exists() && !camp.join("design.json").exists());
    let written = tmp("ww-bare-world");
    let (code, log) = written_world(&camp, &written);
    assert_eq!(code, 0, "{log}");
    assert!(log.contains("world: at-load "), "{log}");
    assert!(written.join("level.dat").is_file(), "{log}");
    assert!(!read_back(&written).is_empty(), "{log}");

    let camp = hello("ww-same", &[("door", Some("obj/talk"))]);
    let out = built("ww-same", &camp);
    let scenes = tmp("ww-same-scenes");
    // A record whose every camera stands after a step: `cameras` writes no
    // load world of its own, and `written-world` still does.
    let (code, log) = cameras(&out, &camp, &scenes, &["--hq"]);
    assert_eq!(code, 0, "{log}");
    assert!(!scenes.join("worlds/at-load").exists(), "{log}");
    let camp_hero = hello("ww-hero", &[("hero", None)]);
    let scenes = tmp("ww-hero-scenes");
    let (code, log) = cameras(
        &built("ww-hero", &camp_hero),
        &camp_hero,
        &scenes,
        &["--hq"],
    );
    assert_eq!(code, 0, "{log}");
    let direct = tmp("ww-hero-world");
    let (code, log) = written_world(&camp_hero, &direct);
    assert_eq!(code, 0, "{log}");
    for f in ["level.dat", "region/r.0.0.mca"] {
        assert_eq!(
            std::fs::read(scenes.join("worlds/at-load").join(f)).unwrap(),
            std::fs::read(direct.join(f)).unwrap(),
            "{f}"
        );
    }
}

/// **A cell no write reached holds the generator's block** (`DW0955`). On
/// an `ocean` base the server is a superflat — bedrock at the build floor,
/// stone to the sea floor (54), water to sea level (62) — and the datapack
/// writes over it, so wherever no write reaches, the generator's block is what
/// the server shows: under a piece standing over open sea, beside it, down to
/// bedrock. A cell a write did reach keeps the write, air included: the
/// pocket of air the template places in its own plinth, under sea level, is
/// air in the server and in the written world, never sea.
///
/// The shore room stands at origin `[0, 60, 0]`, eleven wide, its plinth solid
/// over y 60..62; the template here also places one air cell in the plinth.
#[test]
fn a_cell_no_write_reached_holds_the_horizon_generators_block() {
    let pf = common::ocean_prefabs_dir("ww-ocean-prefabs", common::OceanRoom::Shore);
    // One air cell the template places, inside the plinth and under the sea.
    let meta: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(pf.join("hello-room.json")).unwrap())
            .unwrap();
    let size: Vec<i32> = meta["structure"]["size"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_i64().unwrap() as i32)
        .collect();
    let mut cells: Vec<([i32; 3], &str)> = Vec::new();
    for x in 0..size[0] {
        for z in 0..size[2] {
            for y in 0..3 {
                let block = match [x, y, z] {
                    [1, 2, 1] => "minecraft:water",
                    [5, 0, 5] => "minecraft:air",
                    _ => "minecraft:stone",
                };
                cells.push(([x, y, z], block));
            }
            let lamp = matches!((x, z), (3, 3) | (3, 7) | (7, 3) | (7, 7));
            for y in 3..size[1] {
                if x == 0 || x == size[0] - 1 || z == 0 || z == size[2] - 1 || y == size[1] - 1 {
                    let roof = y == size[1] - 1;
                    cells.push((
                        [x, y, z],
                        if roof && lamp {
                            "minecraft:glowstone"
                        } else {
                            "minecraft:stone"
                        },
                    ));
                }
            }
        }
    }
    std::fs::write(
        pf.join("hello-room.nbt"),
        common::structure_nbt([size[0], size[1], size[2]], &cells),
    )
    .unwrap();
    let camp = tmp("ww-ocean-camp");
    common::copy_dir_all(&common::hello_world_dir(), &camp);
    let mut doc: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(camp.join("world.json")).unwrap()).unwrap();
    doc["content"]["horizon"] = common::horizon("ocean");
    doc["content"]["boundary"] = serde_json::json!({});
    std::fs::write(camp.join("world.json"), doc.to_string()).unwrap();
    let written = tmp("ww-ocean-world");
    let (code, log) = run(&[
        "--prefabs",
        pf.to_str().unwrap(),
        "written-world",
        camp.to_str().unwrap(),
        "-o",
        written.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{log}");
    let back = read_back(&written);
    let at = |x: i32, y: i32, z: i32| base_name(back.get(&format!("{x},{y},{z}")));
    // The room is where this test says it is.
    assert_eq!(at(3, 68, 3), Some("minecraft:glowstone"), "{log}");
    assert_eq!(at(5, 61, 5), Some("minecraft:stone"), "{log}");
    // The air the template places under the sea stays air.
    assert_eq!(at(5, 60, 5), None, "{log}");
    // Under the piece and beside it, inside its chunk: the generator's stack.
    for (x, z) in [(5, 5), (12, 5), (5, 14)] {
        let under = if (x, z) == (5, 5) { 59 } else { 62 };
        for y in 55..=under {
            assert_eq!(at(x, y, z), Some("minecraft:water"), "{x},{y},{z}: {log}");
        }
        for y in [54, 40, 0, -63] {
            assert_eq!(at(x, y, z), Some("minecraft:stone"), "{x},{y},{z}: {log}");
        }
        assert_eq!(
            at(x, -64, z),
            Some("minecraft:bedrock"),
            "{x},-64,{z}: {log}"
        );
    }
    // Above the stack the generator lays nothing.
    assert_eq!(at(12, 63, 5), None, "{log}");
    let line = log
        .lines()
        .find(|l| l.starts_with("world: at-load "))
        .unwrap_or_else(|| panic!("{log}"));
    let ground: usize = line
        .split(", ")
        .find_map(|p| p.strip_suffix(" ground cell(s)"))
        .unwrap_or_else(|| panic!("{line}"))
        .parse()
        .unwrap();
    // One chunk, every cell of it under sea level that no write reached.
    assert_eq!(
        ground,
        back.values()
            .filter(|s| {
                ["minecraft:water", "minecraft:stone", "minecraft:bedrock"]
                    .contains(&base_name(Some(*s)).unwrap())
            })
            .count()
            - cells_written_below_sea(&back, &cells),
        "{line}"
    );
}

/// How many of the read-back water/stone/bedrock cells the template itself
/// wrote (the room's own plinth, walls and pool), so the ground count is held
/// to the cells the generator alone accounts for.
fn cells_written_below_sea(back: &BTreeMap<String, String>, cells: &[([i32; 3], &str)]) -> usize {
    cells
        .iter()
        .filter(|(c, b)| {
            ["minecraft:water", "minecraft:stone"].contains(b)
                && back.contains_key(&format!("{},{},{}", c[0], c[1] + 60, c[2]))
        })
        .count()
}

/// **`DW0955` — the cross-check reds on a world that is not the server's.**
/// The gate is the instrument (`tools/ci/check-written-world.py`); this holds
/// its code to the engine's declaration and its two perturbations: one cell
/// moved in a copy of the written world reds it, a gravel column the server
/// settled lands in the gravity class and does not. The written world is
/// `delvec written-world`'s, on a campaign with no camera record.
/// Copy `from`'s bodies (`entities/r.*.mca`) into `into`: a "server" world a
/// cell perturbation writes holds the same bodies the written world does, so
/// the placed-object comparison judges nothing but what the case perturbs.
fn bodies_of(from: &Path, into: &Path) {
    let src = from.join("entities");
    let dst = into.join("entities");
    std::fs::create_dir_all(&dst).unwrap();
    for e in std::fs::read_dir(&src).unwrap() {
        let p = e.unwrap().path();
        std::fs::copy(&p, dst.join(p.file_name().unwrap())).unwrap();
    }
}

/// **`DW1040` — the placed-object cross-check** (spec-0112 §8.2): the written
/// load world against a copy whose keeper carries another tag reds under the
/// engine's own code, naming the body; a copy whose keeper carries a key the
/// server writes for itself (`Motion`) is the bookkeeping class, not red.
#[test]
fn the_written_world_cross_check_reds_on_a_body_the_server_does_not_hold() {
    use delvec::compiler::view::world::{EntityRecord, Nbt, WorldInput};
    let camp = tmp("dw1040-camp");
    common::copy_dir_all(&common::hello_world_dir(), &camp);
    let out = built("dw1040", &camp);
    let written = tmp("dw1040-written");
    let (code, log) = written_world(&camp, &written);
    assert_eq!(code, 0, "{log}");
    let gate = common::repo_root().join("tools/ci/check-written-world.py");
    let check = |server: &Path| {
        let o = Command::new("python3")
            .arg(&gate)
            .arg(&out)
            .arg(&written)
            .arg(server)
            .output()
            .unwrap();
        (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).to_string(),
        )
    };
    let (code, said) = check(&written);
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("objects binding: "), "{said}");
    // The keeper as the build summons it, re-written into a copy with one
    // field moved: its tag, then its UUID.
    let blocks: BlockMap = read_back(&written)
        .into_iter()
        .map(|(k, v)| {
            let c: Vec<i32> = k.split(',').map(|n| n.parse().unwrap()).collect();
            (
                [c[0], c[1], c[2]],
                delvec::compiler::blockstate::BlockState::new(&v),
            )
        })
        .collect();
    let ledger: serde_json::Value =
        serde_json::from_slice(&std::fs::read(out.join("validation/placed.json")).unwrap())
            .unwrap();
    let rows = delvec::compiler::placed::Ledger::from_json(&ledger);
    let bodies: Vec<EntityRecord> = rows
        .rows
        .iter()
        .filter(|r| r.fired == delvec::compiler::placed::Firing::Setup)
        .filter_map(|r| r.entity_record())
        .collect();
    assert!(!bodies.is_empty(), "the hello world summons a keeper");
    let write_with = |dir: &Path, bodies: &[EntityRecord]| {
        let none = BTreeMap::new();
        world::write_world(
            &WorldInput {
                blocks: &blocks,
                biome: &|_| "minecraft:plains".into(),
                spawn: [5, 65, 2],
                ground: &world::Ground::void(),
                extent: None,
                block_entities: &none,
                entities: bodies,
                day_time: None,
            },
            dir,
        )
        .unwrap();
    };
    let mut retagged = bodies.clone();
    retagged[0].tags = vec!["dw_npc".into(), "dw_npc_stranger".into()];
    retagged[0].nbt.set("Tags", Nbt::List(Vec::new()));
    let moved = tmp("dw1040-retagged");
    write_with(&moved, &retagged);
    let (code, said) = check(&moved);
    assert_eq!(code, 1, "{said}");
    assert!(
        said.contains(world::DW_WRITTEN_OBJECTS.id()) && said.contains("DW1040"),
        "{said}"
    );
    assert!(said.contains("written, not in the server save"), "{said}");
    // A key the server writes for itself (`Motion`): bookkeeping, not a finding.
    let mut reuuid = bodies.clone();
    reuuid[0].nbt.set(
        "Motion",
        Nbt::List(vec![Nbt::Double(0.0), Nbt::Double(-0.08), Nbt::Double(0.0)]),
    );
    let other = tmp("dw1040-uuid");
    write_with(&other, &reuuid);
    let (code, said) = check(&other);
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("bookkeeping: "), "{said}");
}

#[test]
fn the_written_world_cross_check_reds_on_a_cell_the_server_does_not_hold() {
    let camp = tmp("dw0955-camp");
    common::copy_dir_all(&common::hello_world_dir(), &camp);
    let out = built("dw0955", &camp);
    let written = tmp("dw0955-written");
    let (code, log) = written_world(&camp, &written);
    assert_eq!(code, 0, "{log}");
    let gate = common::repo_root().join("tools/ci/check-written-world.py");
    let check = |server: &Path| {
        let o = Command::new("python3")
            .arg(&gate)
            .arg(&out)
            .arg(&written)
            .arg(server)
            .output()
            .unwrap();
        (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).to_string(),
        )
    };
    // The written world against itself: green, every class zero.
    let (code, said) = check(&written);
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("model: 0 differing cell(s)"), "{said}");
    // A "server" world with one cell moved: red, under the engine's own code.
    let mut blocks: BlockMap = read_back(&written)
        .into_iter()
        .map(|(k, v)| {
            let c: Vec<i32> = k.split(',').map(|n| n.parse().unwrap()).collect();
            (
                [c[0], c[1], c[2]],
                delvec::compiler::blockstate::BlockState::new(&v),
            )
        })
        .collect();
    let floor = [3, 64, 3];
    assert!(blocks.contains_key(&floor));
    blocks.insert(
        floor,
        delvec::compiler::blockstate::BlockState::new("minecraft:gold_block"),
    );
    let moved = tmp("dw0955-moved");
    world::write(
        &blocks,
        &|_| "minecraft:plains".into(),
        [5, 65, 2],
        &world::Ground::void(),
        &moved,
    )
    .unwrap();
    bodies_of(&written, &moved);
    let (code, said) = check(&moved);
    assert_eq!(code, 1, "{said}");
    assert!(
        said.contains(world::DW_CAMERA_STEP_WORLD.id()) && said.contains("DW0955"),
        "{said}"
    );
    assert!(said.contains("model: 1 differing cell(s)"), "{said}");
    // A settled gravel the server holds and the model does not: the gravity
    // class, counted, not red.
    blocks.insert(
        floor,
        delvec::compiler::blockstate::BlockState::new(read_back(&written)["3,64,3"].as_str()),
    );
    blocks.insert(
        [3, 65, 3],
        delvec::compiler::blockstate::BlockState::new("minecraft:gravel"),
    );
    let settled = tmp("dw0955-settled");
    world::write(
        &blocks,
        &|_| "minecraft:plains".into(),
        [5, 65, 2],
        &world::Ground::void(),
        &settled,
    )
    .unwrap();
    bodies_of(&written, &settled);
    let (code, said) = check(&settled);
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("gravity: 1 differing cell(s)"), "{said}");
    assert!(
        said.contains(&format!(
            "{} gravity: 1 differing cell(s)",
            world::DW_CAMERA_STEP_WORLD_CLASS.id()
        )) && said.contains("DW1192"),
        "{said}"
    );

    // Turf the server's random tick turned — a grass block written where the
    // server holds dirt (decay under a cover), dirt written where it holds
    // grass (spread) — lands in the random-tick class, counted, not red.
    let turf = [3, 65, 3];
    let mut grassed = blocks.clone();
    grassed.insert(
        floor,
        delvec::compiler::blockstate::BlockState::new("minecraft:grass_block[snowy=false]"),
    );
    grassed.insert(
        turf,
        delvec::compiler::blockstate::BlockState::new("minecraft:dirt"),
    );
    let mut ticked = blocks.clone();
    ticked.insert(
        floor,
        delvec::compiler::blockstate::BlockState::new("minecraft:dirt"),
    );
    ticked.insert(
        turf,
        delvec::compiler::blockstate::BlockState::new("minecraft:grass_block[snowy=false]"),
    );
    let (wa, wb) = (tmp("dw0955-turf-written"), tmp("dw0955-turf-server"));
    world::write(
        &grassed,
        &|_| "minecraft:plains".into(),
        [5, 65, 2],
        &world::Ground::void(),
        &wa,
    )
    .unwrap();
    world::write(
        &ticked,
        &|_| "minecraft:plains".into(),
        [5, 65, 2],
        &world::Ground::void(),
        &wb,
    )
    .unwrap();
    let o = Command::new("python3")
        .arg(&gate)
        .arg(&out)
        .arg(&wa)
        .arg(&wb)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&o.stdout).to_string();
    assert_eq!(o.status.code(), Some(0), "{said}");
    assert!(said.contains("random-tick: 2 differing cell(s)"), "{said}");
    // The same pair on a block that is not turf is the model's, and reds.
    ticked.insert(
        turf,
        delvec::compiler::blockstate::BlockState::new("minecraft:stone"),
    );
    world::write(
        &ticked,
        &|_| "minecraft:plains".into(),
        [5, 65, 2],
        &world::Ground::void(),
        &wb,
    )
    .unwrap();
    let o = Command::new("python3")
        .arg(&gate)
        .arg(&out)
        .arg(&wa)
        .arg(&wb)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&o.stdout).to_string();
    assert_eq!(o.status.code(), Some(1), "{said}");
    assert!(said.contains("model: 1 differing cell(s)"), "{said}");

    // A `structure_void` the server holds where the model has air — what a
    // template shipped with its voids writes into the world — is a model cell,
    // red; and `--record` writes the verdict named by the build's manifest.
    blocks.remove(&[3, 65, 3]);
    let over = [3, 65, 3];
    blocks.insert(
        over,
        delvec::compiler::blockstate::BlockState::new("minecraft:structure_void"),
    );
    let voided = tmp("dw0955-voided");
    world::write(
        &blocks,
        &|_| "minecraft:plains".into(),
        [5, 65, 2],
        &world::Ground::void(),
        &voided,
    )
    .unwrap();
    bodies_of(&written, &voided);
    let record = tmp("dw0955-record").join("written-world.json");
    let o = Command::new("python3")
        .arg(&gate)
        .arg(&out)
        .arg(&written)
        .arg(&voided)
        .arg("--record")
        .arg(&record)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&o.stdout).to_string();
    assert_eq!(o.status.code(), Some(1), "{said}");
    assert!(said.contains("model: 1 differing cell(s)"), "{said}");
    assert!(said.contains("server minecraft:structure_void"), "{said}");
    let doc: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&record).unwrap()).unwrap();
    assert_eq!(doc["verdict"], "fail", "{doc}");
    assert_eq!(doc["classes"]["model"], 1, "{doc}");
    assert_eq!(doc["model_sample"][0]["server"], "minecraft:structure_void");
    let manifest = std::fs::read(out.join("manifest.json")).unwrap();
    let sha = {
        use sha2::Digest;
        format!("{:x}", sha2::Sha256::digest(&manifest))
    };
    assert_eq!(doc["manifest_sha256"], sha.as_str(), "{doc}");
    // The same record on a green.
    let o = Command::new("python3")
        .arg(&gate)
        .arg(&out)
        .arg(&written)
        .arg(&written)
        .arg("--record")
        .arg(&record)
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0));
    let doc: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&record).unwrap()).unwrap();
    assert_eq!(doc["verdict"], "pass", "{doc}");
    assert_eq!(doc["classes"]["model"], 0, "{doc}");
}

/// spec-0089 meets spec-0092 and spec-0080's repaints on one beat: a camera
/// after a step that repaints a volume and strikes a bolt states what its
/// world does not carry. The bolt writes no block (its fire is the game's,
/// not the configuration's), so the moved cells are the door's six alone;
/// the repaint is spec-0089's recorded debt (its §6.3, decision 7) — the
/// written world takes the biome map at load — and the line says so rather
/// than picturing a sky the beat changed as unchanged without a word.
#[test]
fn a_camera_after_a_repaint_and_a_strike_names_the_biomes_it_does_not_lay() {
    let camp = hello("c-repaint", &[("door", Some("obj/talk"))]);
    common::patch_file(&camp.join("world.json"), |w| {
        w["content"]["atmospheres"] = serde_json::json!([{
            "id": "atmosphere/hush", "precipitation": "none",
            "attributes": { "visual/fog_end_distance": 26.0, "visual/sky_color": "#3b4a1e", "audio/background_music": {} }
        }]);
    });
    common::patch_file(&camp.join("quests.json"), |q| {
        let beat = q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap();
        beat.push(serde_json::json!({
            "type": "set-atmosphere", "atmosphere": "atmosphere/hush",
            "region": { "anchor": "anchor/door", "extent": [2, 2, 2] },
            "happening": { "verb": "opens", "text": "the air at the door goes still" }
        }));
        beat.push(serde_json::json!({
            "type": "lightning", "at": { "anchor": "anchor/exit" },
            "happening": { "verb": "survives", "text": "a bolt strikes the road outside" }
        }));
    });
    let out = built("c-repaint", &camp);
    let scenes = tmp("c-repaint-scenes");
    let (code, log) = cameras(&out, &camp, &scenes, &["--hq"]);
    assert_eq!(code, 0, "{log}");
    let line = log
        .lines()
        .find(|l| l.starts_with("after: door after obj/talk"))
        .unwrap_or_else(|| panic!("{log}"));
    assert!(
        line.contains(": 6 cells moved from load, 0 of the cast moved, sky as at load, 0 unforced write(s) not laid,"),
        "the bolt writes no block: {line}"
    );
    assert!(
        line.contains("; biomes: at load;"),
        "the repaint is not laid, and the line says so: {line}"
    );
}

/// **A filled brewing stand is written with its bottles** (`DW0955`). The
/// server's `BrewingStandBlockEntity.serverTick` sets `has_bottle_<n>` from
/// whether bottle slot `n` holds a stack, on the stand's first tick, so once
/// `setup_finish` has filled it the stand shows what the fill put there,
/// whatever the piece wrote: a stand whose `loot` lands a stack in slot 0 by
/// position and one in `container.2` by name (spec-0111 §3.3) shows those two
/// bottles and none in slot 1, and a stand no fill reaches shows none though
/// its piece wrote one.
#[test]
fn a_filled_brewing_stand_is_written_with_its_bottles() {
    let lib = tmp("brew-prefabs");
    common::copy_dir_all(&common::prefabs_dir(), &lib);
    let path = lib.join("hello-room.json");
    let mut meta: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    meta["anchors"]["anchor/filled-stand"] = serde_json::json!({ "pos": [1, 1, 1] });
    meta["anchors"]["anchor/empty-stand"] = serde_json::json!({ "pos": [9, 1, 9] });
    std::fs::write(&path, serde_json::to_string_pretty(&meta).unwrap()).unwrap();

    let camp = tmp("brew-camp");
    common::copy_dir_all(&common::hello_world_dir(), &camp);
    let stand = |anchor: &str, n: usize, written: &str| {
        [
            serde_json::json!({
                "verb": "select", "name": format!("region/s{n}"),
                "shape": {"frame": {"kind": "anchor-relative", "anchor": anchor},
                          "kind": "box", "min": [0, 0, 0], "max": [0, 0, 0]}
            }),
            serde_json::json!({
                "verb": "fill", "region": format!("region/s{n}"),
                "recipe": {"blocks": [{"block": written, "weight": 1.0}]}
            }),
        ]
    };
    let empty = "minecraft:brewing_stand[has_bottle_0=false,has_bottle_1=false,has_bottle_2=false]";
    let one = "minecraft:brewing_stand[has_bottle_0=true,has_bottle_1=false,has_bottle_2=false]";
    let mut edits: Vec<serde_json::Value> = stand("anchor/filled-stand", 0, empty).into();
    edits.extend(stand("anchor/empty-stand", 1, one));
    std::fs::write(
        camp.join("world-edits.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "dsl_version": DSL_VERSION, "campaign_id": "hello-world", "stage": "world-edits",
            "content": {"batches": [{"area": "area/keep", "id": "batch/stands", "edits": edits}]}
        }))
        .unwrap(),
    )
    .unwrap();
    common::patch_file(&camp.join("quests.json"), |q| {
        q["content"]["loot"] = serde_json::json!([{
            "id": "loot/two-bottles", "anchor": "anchor/filled-stand",
            "items": [
                {"item": "minecraft:glass_bottle", "count": 1, "slot": "container.0"},
                {"item": "minecraft:potion", "count": 1, "slot": "container.2",
                 "contents": {"potion": "minecraft:healing"}}
            ]
        }]);
    });

    let written = tmp("brew-world");
    let (code, log) = run(&[
        "--prefabs",
        lib.to_str().unwrap(),
        "written-world",
        camp.to_str().unwrap(),
        "-o",
        written.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{log}");
    let back = read_back(&written);
    // The two stands, by their column: the room's local (1, 1) and (9, 9).
    let stands: Vec<(&String, &String)> = back
        .iter()
        .filter(|(_, s)| s.starts_with("minecraft:brewing_stand"))
        .collect();
    assert_eq!(stands.len(), 2, "{stands:?}");
    let at = |x: &str| {
        stands
            .iter()
            .find(|(c, _)| c.starts_with(&format!("{x},")))
            .map(|(_, s)| s.as_str())
    };
    assert_eq!(
        at("1"),
        Some("minecraft:brewing_stand[has_bottle_0=true,has_bottle_1=false,has_bottle_2=true]"),
        "the filled stand shows the two bottles its loot lands in the named slots 0 and 2"
    );
    assert_eq!(
        at("9"),
        Some(empty),
        "a stand no fill reaches shows no bottle, though its piece wrote one"
    );
}

/// **A picture after an `apply-edits` stands in the edited world**, the one
/// the build writes for the same step: every cell the batch writes holds the
/// batch's block after its beat, and not at load. A block the campaign's own
/// function sets on the same beat stands there too: the build and the camera
/// command date both kinds of write by one reading.
#[test]
fn a_camera_after_an_edit_that_waits_sees_it_laid() {
    let camp = hello(
        "edit-beat",
        &[("before", None), ("after", Some("obj/talk"))],
    );
    let edits = common::compiler_fixtures_dir().join("v06-edits");
    std::fs::copy(
        edits.join("world-edits.json"),
        camp.join("world-edits.json"),
    )
    .unwrap();
    common::patch_file(&camp.join("world-edits.json"), |w| {
        for b in w["content"]["batches"].as_array_mut().unwrap() {
            if b["id"] == "batch/lamplight" {
                b["applied"] = serde_json::json!("by-effect");
            }
        }
    });
    common::patch_file(&camp.join("quests.json"), |q| {
        q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap()
            .push(
                serde_json::json!({"type": "apply-edits", "batch": "batch/lamplight",
                "happening": {"text": "the keep is lit", "verb": "learns"}}),
            );
        q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"type": "run", "function": "crown"}));
    });
    std::fs::create_dir_all(camp.join("content/function")).unwrap();
    std::fs::write(
        camp.join("content/function/crown.mcfunction"),
        "execute positioned {{pos:anchor/door-knock}} run setblock ~ ~2 ~ minecraft:gold_block\n",
    )
    .unwrap();
    let out = built("edit-beat", &camp);
    let shots = tmp("edit-beat-shots");
    let (code, log) = cameras(&out, &camp, &shots, &[]);
    assert_eq!(code, 0, "{log}");
    let load = read_back(&shots.join("worlds/at-load"));
    let after = read_back(&shots.join("worlds/after-obj-talk"));
    let edit = std::fs::read_to_string(
        out.join("datapack/data/hello-world/function/edit_lamplight.mcfunction"),
    )
    .unwrap();
    let mut held = 0;
    for l in edit.lines().filter(|l| l.starts_with("setblock ")) {
        let w: Vec<&str> = l.split(' ').collect();
        let cell = format!("{},{},{}", w[1], w[2], w[3]);
        let id = w[4].split('[').next().unwrap();
        let at = |m: &BTreeMap<String, String>| m.get(&cell).is_some_and(|b| b.starts_with(id));
        assert!(at(&after), "`{l}` is not in the picture's world");
        assert!(!at(&load), "`{l}` is in the world at load");
        held += 1;
    }
    assert!(held > 0, "the batch wrote no block: {edit}");
    let gold = |m: &BTreeMap<String, String>| {
        m.values()
            .filter(|b| b.starts_with("minecraft:gold_block"))
            .count()
    };
    assert_eq!(
        (gold(&load), gold(&after)),
        (0, 1),
        "the function's block is in the picture's world after its beat alone"
    );
    let built = read_back(&out.join("validation/worlds/after-obj-talk"));
    assert_eq!(
        built, after,
        "the build and the camera command write one world"
    );
}
