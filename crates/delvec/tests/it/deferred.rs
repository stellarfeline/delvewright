//! spec-0134 §6 — a fill waits for its beat. `loot[].filled: "by-effect"`
//! moves a fill out of `setup_finish` into its own `fill_<loot>` function,
//! which the `fill-loot` verb calls (emission is proven in `emit::loot`'s
//! unit tests, `a_fill_that_waits_is_its_own_function`); here, the document
//! tier's `DW1093` both ways and `DW0112` for a fill nobody declares.
//!
//! The world-edits half: `applied: "by-effect"` on a batch takes its writes
//! out of the world build into its own `edit_<batch>` function, which the
//! `apply-edits` verb calls; `DW1094` both ways; and the light proof judges
//! the batch applied (a batch that takes the hall's lamps is `DW0210`) as
//! well as the world without it (the final build).

use crate::common;

use delvewright_dsl::{DSL_VERSION, Diagnostic, RawCampaign, parse_campaign, validate_campaign};
use serde_json::{Value, json};

fn read_hw(name: &str) -> String {
    std::fs::read_to_string(common::hello_world_dir().join(name)).unwrap()
}

fn diags(filled: Option<&str>, fill_loot: Option<&str>) -> Vec<Diagnostic> {
    let mut q: Value = serde_json::from_str(&read_hw("quests.json")).unwrap();
    q["dsl_version"] = json!(DSL_VERSION);
    let mut l = json!({"id": "loot/supplies", "anchor": "anchor/keeper-stand",
                       "items": [{"item": "minecraft:bread", "count": 3}]});
    if let Some(f) = filled {
        l["filled"] = json!(f);
    }
    q["content"]["loot"] = json!([l]);
    if let Some(id) = fill_loot {
        q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap()
            .push(json!({"type": "fill-loot", "loot": id,
                         "happening": {"text": "the supplies are laid out", "verb": "learns"}}));
    }
    let c = parse_campaign(&RawCampaign {
        world: read_hw("world.json"),
        npcs: read_hw("npcs.json"),
        classes: read_hw("classes.json"),
        quest_plan: read_hw("quest-plan.json"),
        quests: q.to_string(),
        dialogue: read_hw("dialogue.json"),
        world_edits: None,
        geometry_brief: None,
        layout_graph: None,
        site_plan: None,
        detail_plan: None,
        design: None,
    })
    .expect("parses");
    validate_campaign(&c)
}

fn codes(d: &[Diagnostic], code: &str) -> Vec<String> {
    d.iter()
        .filter(|x| x.code == code)
        .map(|x| x.path.clone())
        .collect()
}

#[test]
fn a_fill_that_waits_and_its_beat_agree() {
    let d = diags(Some("by-effect"), Some("loot/supplies"));
    assert!(codes(&d, "DW1093").is_empty(), "{d:#?}");
    assert!(codes(&d, "DW0112").is_empty(), "{d:#?}");
}

#[test]
fn a_fill_nothing_fires_is_dw1093() {
    let d = diags(Some("by-effect"), None);
    assert_eq!(
        codes(&d, "DW1093"),
        vec!["/content/loot/0/filled"],
        "{d:#?}"
    );
}

#[test]
fn a_second_fill_of_a_filled_holder_is_dw1093() {
    let d = diags(None, Some("loot/supplies"));
    assert_eq!(
        codes(&d, "DW1093"),
        vec!["/content/quests/0/on_objective_complete/obj/talk/1/loot"],
        "{d:#?}"
    );
    let d = diags(Some("at-load"), Some("loot/supplies"));
    assert_eq!(codes(&d, "DW1093").len(), 1, "{d:#?}");
}

#[test]
fn a_fill_nobody_declares_is_dw0112() {
    let d = diags(Some("by-effect"), Some("loot/nowhere"));
    assert!(
        codes(&d, "DW0112")
            .contains(&"/content/quests/0/on_objective_complete/obj/talk/1/loot".to_string()),
        "{d:#?}"
    );
    assert_eq!(codes(&d, "DW1093"), vec!["/content/loot/0/filled"]);
}

// ---------------------------------------------------------------------------
// The world-edits half: a batch that waits for its beat
// ---------------------------------------------------------------------------

const BIN: &str = env!("CARGO_BIN_EXE_delvec");

fn edits_copy(name: &str) -> std::path::PathBuf {
    let dst = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dst);
    common::copy_dir_all(&common::compiler_fixtures_dir().join("v06-edits"), &dst);
    dst
}

/// Mark `batch` `applied: by-effect` (or leave it), and push an `apply-edits`
/// of `apply` on the keeper's talk.
fn defer(dir: &std::path::Path, batch: Option<&str>, apply: Option<&str>) {
    let b = batch.map(str::to_string);
    common::patch_file(&dir.join("world-edits.json"), move |w| {
        if let Some(b) = b {
            for x in w["content"]["batches"].as_array_mut().unwrap() {
                if x["id"] == b.as_str() {
                    x["applied"] = json!("by-effect");
                }
            }
        }
    });
    let a = apply.map(str::to_string);
    common::patch_file(&dir.join("quests.json"), move |q| {
        if let Some(a) = a {
            q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
                .as_array_mut()
                .unwrap()
                .push(json!({"type": "apply-edits", "batch": a,
                             "happening": {"text": "the keep is dressed", "verb": "learns"}}));
        }
    });
}

fn run(args: &[&str]) -> std::process::Output {
    std::process::Command::new(BIN)
        .args(args)
        .current_dir(common::repo_root())
        .output()
        .expect("run delvec")
}

fn build_dir(dir: &std::path::Path, out: &std::path::Path) -> std::process::Output {
    let _ = std::fs::remove_dir_all(out);
    run(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        &common::prefabs_dir().display().to_string(),
    ])
}

fn all_functions(out: &std::path::Path) -> std::collections::BTreeMap<String, String> {
    let fdir = out.join("datapack/data/hello-world/function");
    std::fs::read_dir(&fdir)
        .unwrap()
        .map(|e| {
            let p = e.unwrap().path();
            (
                p.file_stem().unwrap().to_string_lossy().to_string(),
                std::fs::read_to_string(&p).unwrap(),
            )
        })
        .collect()
}

/// A batch that waits for its beat is its own function, holding exactly the
/// writes the world build held for it, and the beat calls it; the world build
/// no longer writes them.
#[test]
fn a_batch_that_waits_is_its_own_function_and_its_beat_calls_it() {
    let at_build = edits_copy("deferred-edit-at-build");
    let out_a = at_build.with_extension("out");
    assert!(build_dir(&at_build, &out_a).status.success());
    let before = all_functions(&out_a);
    let dir = edits_copy("deferred-edit-by-effect");
    defer(&dir, Some("batch/lamplight"), Some("batch/lamplight"));
    let out = dir.with_extension("out");
    let r = build_dir(&dir, &out);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let fns = all_functions(&out);
    let edit = fns
        .get("edit_lamplight")
        .expect("edit_lamplight is emitted");
    assert!(!edit.trim().is_empty());
    for l in edit.lines() {
        assert!(l.starts_with("fill ") || l.starts_with("setblock "), "{l}");
    }
    let built = |fns: &std::collections::BTreeMap<String, String>| -> Vec<String> {
        fns.iter()
            .filter(|(k, _)| k.starts_with("world_build"))
            .flat_map(|(_, v)| v.lines().map(str::to_string).collect::<Vec<_>>())
            .collect()
    };
    let (was, now) = (built(&before), built(&fns));
    for l in edit.lines() {
        assert!(was.iter().any(|w| w == l), "the at-build world wrote `{l}`");
        assert!(
            !now.iter().any(|w| w == l),
            "the world build still writes `{l}`"
        );
    }
    assert!(
        fns.values().any(|b| b
            .lines()
            .any(|l| l == "function hello-world:edit_lamplight")),
        "the beat calls the batch"
    );
    assert!(!before.contains_key("edit_lamplight"));
}

/// The light proof judges the batch applied: a batch that takes the keep's
/// four lanterns waits for its beat and is still `DW0210`.
#[test]
fn a_batch_that_takes_the_lamps_is_dw0210_though_it_waits() {
    let dir = edits_copy("deferred-edit-dark");
    common::patch_file(&dir.join("world-edits.json"), |w| {
        w["content"]["batches"].as_array_mut().unwrap().push(json!({
            "id": "batch/lights-out", "area": "area/keep", "applied": "by-effect",
            "edits": [
                {"verb": "select", "name": "region/lamp-row",
                 "shape": {"kind": "box", "frame": {"kind": "piece-local", "piece": 0,
                           "prefab": "prefab/hello-room"}, "min": [1, 4, 1], "max": [9, 4, 9]}},
                {"verb": "select", "name": "region/lamps",
                 "shape": {"kind": "palette-match", "blocks": ["minecraft:lantern"],
                           "within": "region/lamp-row"}},
                {"verb": "carve", "region": "region/lamps"}
            ]
        }));
    });
    defer(&dir, None, Some("batch/lights-out"));
    // `DW0210` reports under `play-in-light` (spec-0151 §7): undeclared the
    // dark batch ships with a row; declared, it is refused naming the batch.
    let n = common::outcome::outcome_by_kind(
        &dir,
        &common::prefabs_dir(),
        "play-in-light",
        "DW0210",
        &dir.with_extension("outcome"),
    );
    println!("DW0210 outcome: {n} player file(s) compared");
    common::outcome::declare_intents(&dir, &["play-in-light"]);
    let out = dir.with_extension("out");
    let r = build_dir(&dir, &out);
    let err = String::from_utf8_lossy(&r.stderr).to_string();
    assert!(!r.status.success(), "the dark batch built");
    assert!(err.contains("DW0210"), "{err}");
    assert!(err.contains("batch/lights-out"), "{err}");
}

/// **A finding the campaign's intents only report ends no judgement**: a
/// waiting batch that takes the lanterns and breaches the outer wall is dark,
/// which is reported, and is refused for the breach behind it.
#[test]
fn a_reported_dark_batch_is_still_judged_for_the_breach_it_leaves() {
    let dir = edits_copy("deferred-edit-dark-and-breached");
    common::patch_file(&dir.join("world-edits.json"), |w| {
        let frame = json!({"kind": "piece-local", "piece": 0, "prefab": "prefab/hello-room"});
        w["content"]["batches"].as_array_mut().unwrap().push(json!({
            "id": "batch/lights-out", "area": "area/keep", "applied": "by-effect",
            "edits": [
                {"verb": "select", "name": "region/lamp-row",
                 "shape": {"kind": "box", "frame": frame, "min": [1, 4, 1], "max": [9, 4, 9]}},
                {"verb": "select", "name": "region/lamps",
                 "shape": {"kind": "palette-match", "blocks": ["minecraft:lantern"],
                           "within": "region/lamp-row"}},
                {"verb": "carve", "region": "region/lamps"},
                {"verb": "select", "name": "region/wall",
                 "shape": {"kind": "box", "frame": frame, "min": [4, 1, 0], "max": [6, 2, 0]}},
                {"verb": "carve", "region": "region/wall"}
            ]
        }));
    });
    defer(&dir, None, Some("batch/lights-out"));
    let r = build_dir(&dir, &dir.with_extension("out"));
    let err = String::from_utf8_lossy(&r.stderr).to_string();
    assert_eq!(r.status.code(), Some(3), "{err}");
    assert!(
        err.lines()
            .any(|l| l.contains("DW0322") && l.contains("batch/lights-out")),
        "{err}"
    );
}

/// **The finished world's refusal is said before a waiting batch's.** A
/// waiting batch that breaches a wall is refused under its own name; with a
/// batch applied at build breaching the wall across the room, the finished
/// world is refused too, and that refusal is the one printed, beside the
/// batch that made it.
#[test]
fn a_waiting_batch_never_speaks_for_a_refused_finished_world() {
    let breach = |id: &str, z: i32| {
        json!({
            "id": id, "area": "area/keep",
            "edits": [
                {"verb": "select", "name": "region/wall",
                 "shape": {"kind": "box", "frame": {"kind": "piece-local", "piece": 0,
                           "prefab": "prefab/hello-room"}, "min": [4, 1, z], "max": [6, 2, z]}},
                {"verb": "carve", "region": "region/wall"}
            ]
        })
    };
    let mut waiting = breach("batch/wall-down", 0);
    waiting["applied"] = json!("by-effect");
    let refused = |name: &str, more: Option<serde_json::Value>| {
        let dir = edits_copy(name);
        common::patch_file(&dir.join("world-edits.json"), |w| {
            let batches = w["content"]["batches"].as_array_mut().unwrap();
            batches.push(waiting.clone());
            batches.extend(more);
        });
        defer(&dir, None, Some("batch/wall-down"));
        let r = build_dir(&dir, &dir.with_extension("out"));
        let err = String::from_utf8_lossy(&r.stderr).to_string();
        assert_eq!(r.status.code(), Some(3), "{err}");
        let from = err.find("DW0322 [error]").expect(&err);
        let len = err[from..].find("[refuses: ").expect(&err);
        err[from..from + len].to_string()
    };
    let alone = refused("deferred-edit-breach", None);
    assert!(
        alone.contains("after world-edits batch `batch/wall-down`"),
        "{alone}"
    );
    assert!(!alone.contains("made this"), "{alone}");
    let both = refused(
        "deferred-edit-two-breaches",
        Some(breach("batch/far-wall-down", 10)),
    );
    assert!(
        both.contains("World-edits batch `batch/far-wall-down` made this"),
        "{both}"
    );
    assert!(!both.contains("batch/wall-down"), "{both}");
}

/// **A waiting batch is judged beside the others that wait.** A partition laid
/// at build shuts the exit until `batch/partition-down` carves it at the
/// keeper's beat; `batch/lights`, applied at the same beat, touches no way. The
/// world `batch/lights` leaves has the partition carved from that beat on, as
/// the finished world has, so the build is not refused for a way the story has
/// opened.
#[test]
fn a_waiting_batch_is_judged_beside_what_the_others_write_at_their_beats() {
    let dir = edits_copy("deferred-edit-beside");
    let batch = |id: &str, select: Value, edit: Value| {
        json!({"id": id, "area": "area/keep", "edits": [
            {"verb": "select", "name": "region/r", "shape": {"kind": "box",
             "frame": {"kind": "piece-local", "piece": 0, "prefab": "prefab/hello-room"},
             "min": select[0], "max": select[1]}},
            edit
        ]})
    };
    let row = json!([[1, 1, 5], [9, 4, 5]]);
    let stone = json!({"verb": "fill", "region": "region/r",
                       "recipe": {"blocks": [{"block": "minecraft:stone", "weight": 1.0}]}});
    let carve = json!({"verb": "carve", "region": "region/r"});
    let mut down = batch("batch/partition-down", row.clone(), carve);
    let mut lights = batch("batch/lights", json!([[1, 1, 1], [1, 1, 1]]), stone.clone());
    down["applied"] = json!("by-effect");
    lights["applied"] = json!("by-effect");
    common::patch_file(&dir.join("world-edits.json"), move |w| {
        // Only the batches this test is about.
        w["content"]["batches"] = json!([batch("batch/partition", row, stone), lights, down]);
    });
    defer(&dir, None, Some("batch/partition-down"));
    defer(&dir, None, Some("batch/lights"));
    let r = build_dir(&dir, &dir.with_extension("out"));
    let err = String::from_utf8_lossy(&r.stderr).to_string();
    assert!(r.status.success(), "{err}");
}

#[test]
fn a_batch_nothing_applies_and_a_second_write_are_dw1094() {
    let dir = edits_copy("deferred-edit-unapplied");
    defer(&dir, Some("batch/lamplight"), None);
    let r = run(&["validate", dir.to_str().unwrap()]);
    let all = format!(
        "{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    assert!(!r.status.success());
    assert!(
        all.contains("DW1094") && all.contains("/content/batches/6/applied"),
        "{all}"
    );
    let dir = edits_copy("deferred-edit-twice");
    defer(&dir, None, Some("batch/lamplight"));
    let r = run(&["validate", dir.to_str().unwrap()]);
    let all = format!(
        "{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    assert!(!r.status.success());
    assert!(
        all.contains("DW1094")
            && all.contains("/content/quests/0/on_objective_complete/obj/talk/1/batch"),
        "{all}"
    );
}

/// **The batch's cells are dated runtime writes, and the frames after its beat
/// carry them** (spec-0134 §6): every cell the replay resolved for a by-effect
/// batch is a forced write of the region model at the step its `apply-edits`
/// fires at, laying the batch's block; the frame world of an arrival after
/// that step holds the block, and the one before it does not.
#[test]
fn a_batch_that_waits_is_written_at_its_beat_and_the_frames_after_it_carry_it() {
    use delvec::compiler::load::load_campaign_dir;
    use delvec::compiler::plan::Plan;
    use delvec::compiler::registry::PrefabRegistry;
    let dir = edits_copy("deferred-edit-dated");
    defer(&dir, Some("batch/lamplight"), Some("batch/lamplight"));
    let loaded = load_campaign_dir(&dir).unwrap();
    let c = parse_campaign(&loaded.raw).expect("parses");
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let plan = Plan::build(&c, &prefabs).expect("plan builds");
    let mut structures = std::collections::BTreeMap::new();
    for area in &plan.areas {
        for piece in &area.pieces {
            for t in &piece.templates {
                let bytes = std::fs::read(common::prefabs_dir().join(&t.structure_file)).unwrap();
                structures.insert(t.structure_file.clone(), bytes);
            }
        }
    }
    let replay = delvec::compiler::edit::replay(&plan, &prefabs, &structures)
        .expect("replays")
        .expect("the fixture has edits");
    let cells = replay
        .by_effect_writes
        .get("batch/lamplight")
        .expect("the batch's cells are resolved")
        .clone();
    assert!(!cells.is_empty());
    let edited = plan
        .with_edit_writes(&replay.by_effect_writes)
        .expect("the batch's cells join the region model");
    // The step `obj/talk` completes at, where the `apply-edits` fires.
    let firing = plan.edit_firings.first().expect("one firing").fire_step;
    for (cell, block) in &cells {
        assert!(
            edited
                .region_events
                .iter()
                .any(|e| e.region == (*cell, *cell)
                    && e.fire_step == firing
                    && e.block() == Some(block.as_str())),
            "{cell:?} `{block}` is a write at step {firing}"
        );
        assert!(
            !plan
                .region_events
                .iter()
                .any(|e| e.region == (*cell, *cell)),
            "the plan before the replay holds no write at {cell:?}"
        );
    }
    // `Plan::relinked` rebuilds the path; the batch's cells, resolved once by
    // the replay, are dated again on it, as the authored writes and frames
    // are.
    let relinked = edited
        .relinked(&prefabs, delvec::compiler::plan::LinkTakes::default())
        .expect("relinks");
    for (cell, block) in &cells {
        assert!(
            relinked
                .region_events
                .iter()
                .any(|e| e.region == (*cell, *cell) && e.block() == Some(block.as_str())),
            "the relinked plan keeps the batch's write at {cell:?}"
        );
    }
    let world = delvec::compiler::nav::World::from_plan(&edited, &structures);
    let frames = delvec::compiler::view::review::frame_worlds(&edited, &world);
    let base = delvec::compiler::blockstate::BlockMap::new();
    let (cell, block) = cells.iter().next().unwrap();
    let laid = |s: usize| {
        frames
            .at(s)
            .config
            .blocks(&base)
            .get(cell)
            .map(|b| b.as_str().to_string())
    };
    assert_eq!(
        laid(firing + 1).as_deref(),
        Some(block.as_str()),
        "after the beat"
    );
    assert_ne!(laid(0).as_deref(), Some(block.as_str()), "before it");
}

/// **A path's writes are read alike whichever path it is**: the model
/// [`delvec::compiler::plan::Plan::branch_gate_model`] builds for a story
/// world that walks what the main path walks is the main path's own, write for
/// write and in one order — with a content line and a batch the same beat
/// applies both among them, the two kinds joined to a plan after it is made.
#[test]
fn a_world_that_walks_the_main_path_reads_the_main_paths_writes() {
    use delvec::compiler::authored::{content, space::Account};
    use delvec::compiler::load::load_campaign_dir;
    use delvec::compiler::plan::Plan;
    use delvec::compiler::registry::PrefabRegistry;
    let dir = edits_copy("deferred-edit-agrees");
    defer(&dir, Some("batch/lamplight"), Some("batch/lamplight"));
    common::patch_file(&dir.join("quests.json"), |q| {
        q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap()
            .push(json!({"type": "run", "function": "lay",
                         "happening": {"text": "a stone is laid", "verb": "learns"}}));
    });
    let loaded = load_campaign_dir(&dir).unwrap();
    let c = parse_campaign(&loaded.raw).expect("parses");
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let plan = Plan::build(&c, &prefabs).expect("plan builds");
    let mut structures = std::collections::BTreeMap::new();
    for area in &plan.areas {
        for piece in &area.pieces {
            for t in &piece.templates {
                let bytes = std::fs::read(common::prefabs_dir().join(&t.structure_file)).unwrap();
                structures.insert(t.structure_file.clone(), bytes);
            }
        }
    }
    let lines = std::collections::BTreeMap::from([(
        "content/function/lay.mcfunction".to_string(),
        b"setblock {{pos:anchor/exit}} minecraft:stone\n".to_vec(),
    )]);
    let account = Account::read(&plan, &content::from_inputs(&lines), &Default::default())
        .unwrap_or_else(|e| panic!("the account reads: {e:?}"));
    let plan = plan
        .with_authored(std::sync::Arc::new(account))
        .expect("the content writes a block");
    let replay = delvec::compiler::edit::replay(&plan, &prefabs, &structures)
        .expect("replays")
        .expect("the fixture has edits");
    let plan = plan
        .with_edit_writes(&replay.by_effect_writes)
        .expect("the batch's cells join the region model");
    let flow = delvec::compiler::flow::Flow::new(&c);
    let cp = plan
        .branch_critical_path(&flow, &flow.playthrough())
        .expect("the path builds");
    let (events, _) = plan.branch_gate_model(&cp);
    let rows = |e: &delvec::compiler::plan::RegionEvents| -> Vec<String> {
        e.iter().map(|w| format!("{w:?}")).collect()
    };
    let (main, world) = (rows(&plan.region_events), rows(&events));
    // Binding: a write of each kind that joins after the plan is made.
    let hung = replay.by_effect_writes["batch/lamplight"]
        .values()
        .next()
        .expect("the batch writes a cell");
    for kind in ["minecraft:stone", hung.as_str()] {
        assert!(main.iter().any(|w| w.contains(kind)), "{kind}: {main:#?}");
    }
    assert_eq!(main, world);
}

/// One by-effect batch selecting `region/<name>` at `[x, y, z]` in the keep's
/// room and filling it with `block`, as the town's night batch writes its cloth
/// and its lamps.
fn hung(id: &str, rows: &[(&str, [i64; 3], [i64; 3], &str)]) -> Value {
    let mut edits = Vec::new();
    for (name, min, max, block) in rows {
        edits.push(json!({"verb": "select", "name": name,
            "shape": {"kind": "box", "frame": {"kind": "piece-local", "piece": 0,
                      "prefab": "prefab/hello-room"}, "min": min, "max": max}}));
        edits.push(json!({"verb": "fill", "region": name,
            "recipe": {"blocks": [{"block": block, "weight": 1.0}]}}));
    }
    json!({"id": id, "area": "area/keep", "applied": "by-effect", "edits": edits})
}

const CLOTH: (&str, [i64; 3], [i64; 3], &str) =
    ("region/cloth", [8, 4, 4], [9, 4, 5], "minecraft:red_wool");
const LAMP: (&str, [i64; 3], [i64; 3], &str) = (
    "region/lamp",
    [9, 3, 5],
    [9, 3, 5],
    "minecraft:lantern[hanging=true,waterlogged=false]",
);

/// Add `batches` to the keep's world edits, and apply each at the objective
/// named beside it.
fn hang(dir: &std::path::Path, batches: Vec<(Value, &'static str)>) {
    let applies: Vec<(String, &'static str)> = batches
        .iter()
        .map(|(b, at)| (b["id"].as_str().unwrap().to_string(), *at))
        .collect();
    common::patch_file(&dir.join("world-edits.json"), move |w| {
        let list = w["content"]["batches"].as_array_mut().unwrap();
        for (b, _) in &batches {
            list.push(b.clone());
        }
    });
    common::patch_file(&dir.join("quests.json"), move |q| {
        let on = &mut q["content"]["quests"][0]["on_objective_complete"];
        for (id, at) in &applies {
            if on.get(*at).is_none() {
                on[*at] = json!([]);
            }
            on[*at].as_array_mut().unwrap().push(json!({
                "type": "apply-edits", "batch": id,
                "happening": {"text": "the keep is dressed", "verb": "learns"}}));
        }
    });
}

/// **A lantern a by-effect batch hangs under the cloth the same batch writes
/// is held** (`DW1002`'s runtime arm, `compiler::attached`): the batch is one
/// function the beat runs whole, so wherever the lantern stands the cloth is
/// over it, whichever row the batch writes first. Built end to end, so the
/// shape the emitter gives a batch's function is the one the arm reads.
#[test]
fn a_lantern_a_batch_hangs_under_its_own_cloth_builds() {
    for (name, rows) in [
        ("deferred-edit-lamp-under-cloth", vec![CLOTH, LAMP]),
        ("deferred-edit-lamp-before-cloth", vec![LAMP, CLOTH]),
    ] {
        let dir = edits_copy(name);
        hang(
            &dir,
            vec![(hung("batch/festival-night", &rows), "obj/talk")],
        );
        let out = dir.with_extension("out");
        let r = build_dir(&dir, &out);
        let all = format!(
            "{}{}",
            String::from_utf8_lossy(&r.stdout),
            String::from_utf8_lossy(&r.stderr)
        );
        assert!(r.status.success(), "{name}: {all}");
        assert!(!all.contains("error[DW1002]"), "{name}: {all}");
        let fns = all_functions(&out);
        let edit = fns
            .get("edit_festival_night")
            .expect("the batch is its own function");
        assert!(
            edit.lines().any(|l| l.contains("minecraft:lantern"))
                && edit.lines().any(|l| l.contains("minecraft:red_wool")),
            "{name}: the batch writes both: {edit}"
        );
    }
}

/// **A lantern whose cloth another beat writes is still refused**: the lamps'
/// batch runs when the keeper is talked to, the cloth's only once the party is
/// through the door, so between the two the lantern hangs under air.
#[test]
fn a_lantern_whose_cloth_a_later_beat_writes_is_dw1002() {
    let dir = edits_copy("deferred-edit-lamp-cloth-later");
    hang(
        &dir,
        vec![
            (hung("batch/festival-lamps", &[LAMP]), "obj/talk"),
            (hung("batch/festival-cloth", &[CLOTH]), "obj/exit"),
        ],
    );
    let out = dir.with_extension("out");
    let r = build_dir(&dir, &out);
    let all = format!(
        "{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    assert!(!r.status.success(), "the unheld lantern built: {all}");
    assert!(all.contains("DW1002"), "{all}");
    assert!(all.contains("minecraft:lantern"), "{all}");
}
