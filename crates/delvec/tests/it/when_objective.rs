//! **The `when` objective** (spec-0145 §5.2, round 5): a task that completes
//! while a declared condition holds. Each of the three attainments — a member
//! in a named place, an item a member holds, a datum the path holds — is red
//! on its own perturbation and green on its repair; an opaque condition on one
//! is `DW1157`; the build writes its tick line, its exported step and its
//! PackTest.
//!
//! Every campaign is the hello-world fixture with the reach to the exit made
//! a `when` objective on the condition under test, validated, analysed and
//! built by the binary over the pinned test library.

use crate::conditions::{built, cond_campaign, text};
use crate::content_copy::{diags, run};

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// The exit made a `when` on `condition/out`, with `conditions` declared,
/// `edit` applied after, and the planned line's activity declared as
/// `activity` — the acts its expansion performs (`DW1079`).
fn when_campaign(
    name: &str,
    activity: &[&str],
    conditions: Value,
    edit: impl FnOnce(&mut Value),
) -> PathBuf {
    let dir = cond_campaign(&format!("when-{name}"), conditions, |q| {
        q["content"]["quests"][0]["objectives"][1] = json!({
            "type": "when", "id": "obj/exit", "after": ["obj/talk"],
            "condition": "condition/out",
            "title": "Go through the door",
            "hint": "Past the keeper, through the door he opens.",
            "happening": {"text": "the party completes obj/exit", "verb": "arrives"},
        });
        edit(q);
    });
    let path = dir.join("quest-plan.json");
    let mut p: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    p["content"]["quests"][0]["activity"] = json!(activity);
    std::fs::write(&path, serde_json::to_vec_pretty(&p).unwrap()).unwrap();
    dir
}

/// One `party` condition `condition/out` over `test`.
fn out(test: &[&str]) -> Value {
    json!([{"id": "condition/out", "subject": "party", "test": test}])
}

/// The keeper's beat hands the party `item`.
fn give(q: &mut Value, item: &str) {
    q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "type": "give-item", "item": item, "count": 1,
            "happening": {"text": "the keeper hands something over", "verb": "gains"},
        }));
}

/// Every diagnostic `verb` raises over `dir`, as `(code, path, message)`.
fn all(verb: &str, dir: &Path) -> Vec<(String, String, String)> {
    diags(&run(verb, dir, &[]))
}

/// A private copy of the pinned test library whose `hello-room` declares
/// `anchor/loft`: a region of the room's air two courses above its floor,
/// over air, so no cell of it is one a body stands in.
fn loft_library() -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("when-loft-library");
    let _ = std::fs::remove_dir_all(&dir);
    crate::common::copy_dir_all(&crate::common::prefabs_dir(), &dir);
    let path = dir.join("hello-room.json");
    let mut meta: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    meta["anchors"]["anchor/loft"] = json!({"region": {"from": [2, 3, 3], "to": [3, 3, 4]}});
    std::fs::write(&path, serde_json::to_vec_pretty(&meta).unwrap()).unwrap();
    dir
}

/// The build's refusal over `dir` and the library at `prefabs`: its code
/// and message, or `None` when it builds.
fn build_refusal_over(dir: &Path, prefabs: &Path) -> Option<(String, String)> {
    let r = std::process::Command::new(env!("CARGO_BIN_EXE_delvec"))
        .arg("build")
        .arg(dir)
        .arg("-o")
        .arg(dir.join("out"))
        .arg("--prefabs")
        .arg(prefabs)
        .arg("--json")
        .output()
        .expect("run delvec");
    if r.status.success() {
        return None;
    }
    diags(&r)
        .into_iter()
        .find(|(c, _, _)| c.starts_with("DW"))
        .map(|(c, _, m)| (c, m))
}

const IN_KEEP: &str = "if entity @a[{{within:area/keep}}]";

/// **A place**: the box a member stands in. A box with no standable cell —
/// a span of the keep's air a course above its floor — is `DW0850`; the keep itself, which the party
/// stands in, builds, and its tick line reads the condition's score.
#[test]
fn a_box_with_no_standable_cell_is_dw0850_and_the_keep_builds() {
    let bars = when_campaign(
        "bars",
        &["reach", "talk"],
        out(&["if entity @a[{{within:anchor/loft}}]"]),
        |_| {},
    );
    let got =
        build_refusal_over(&bars, &loft_library()).expect("a box nobody can stand in is refused");
    println!("{}: {}", got.0, got.1);
    assert_eq!(got.0, "DW0850", "{}", got.1);
    assert!(got.1.contains("obj/exit"), "{}", got.1);

    let keep = when_campaign("keep", &["reach", "talk"], out(&[IN_KEEP]), |_| {});
    let t = built(&keep);
    let tick = text(&t, "datapack/data/hello-world/function/tick.mcfunction");
    let line = tick
        .lines()
        .find(|l| l.ends_with("run function hello-world:complete_o_exit"))
        .unwrap_or_else(|| panic!("no completion line for the when: {tick}"));
    println!("{line}");
    assert!(
        line.starts_with("execute as @a if score #party dw.qa_"),
        "{line}"
    );
    assert!(
        line.contains(" if score #party dw.c_out matches 1 run "),
        "a derived condition is read by its score: {line}"
    );
    // The exported step: the cell, inside the box, and no items.
    let path: Value = serde_json::from_slice(&t["critical-path.json"]).unwrap();
    assert_eq!(
        path["format_version"],
        delvec::compiler::plan::CRITICAL_PATH_FORMAT_VERSION
    );
    let step = path["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["action"] == "when")
        .unwrap_or_else(|| panic!("no when step: {path:#}"));
    println!("when step: {step}");
    assert_eq!(step["objective"], "obj/exit");
    assert_eq!(step["items"], json!([]));
    assert_eq!(step["hand"], Value::Null);
    let (lo, hi, stand) = (&step["place"]["lo"], &step["place"]["hi"], &step["stand"]);
    for i in 0..3 {
        let (l, h, s) = (
            lo[i].as_i64().unwrap(),
            hi[i].as_i64().unwrap(),
            stand[i].as_i64().unwrap(),
        );
        assert!(l <= s && s <= h, "the stand is a cell of the box: {step}");
    }
    let ledger: Value = serde_json::from_slice(&t["validation/conditions.json"]).unwrap();
    assert_eq!(ledger["when_objectives"], 1);
    assert_eq!(ledger["rows"][0]["standing"], "derived");
    assert_eq!(
        ledger["rows"][0]["read_by"][0]["consumer"],
        "when objective"
    );
}

/// **A held item**: an item nothing on the path supplies is `DW0204`, naming
/// the step and the item; the keeper handing it over repairs it, and the
/// exported step carries the item.
#[test]
fn an_item_nothing_supplies_is_dw0204_and_a_supply_repairs_it() {
    let cond = out(&[IN_KEEP, "if items entity @a container.* minecraft:stick"]);
    let bare = when_campaign(
        "unsupplied",
        &["reach", "take", "talk"],
        cond.clone(),
        |_| {},
    );
    let d = all("analyze", &bare);
    let hit = d
        .iter()
        .find(|(c, _, _)| c == "DW0204")
        .unwrap_or_else(|| panic!("no DW0204: {d:#?}"));
    println!("DW0204 at {}: {}", hit.1, hit.2);
    assert_eq!(hit.1, "/content/quests/0/objectives/1");
    assert!(
        hit.2.contains("obj/exit") && hit.2.contains("minecraft:stick"),
        "{}",
        hit.2
    );

    let supplied = when_campaign("supplied", &["reach", "take", "talk"], cond, |q| {
        give(q, "minecraft:stick")
    });
    let d = all("analyze", &supplied);
    assert!(!d.iter().any(|(c, _, _)| c == "DW0204"), "{d:#?}");
    let t = built(&supplied);
    let path: Value = serde_json::from_slice(&t["critical-path.json"]).unwrap();
    let step = path["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["action"] == "when")
        .unwrap();
    assert_eq!(step["items"], json!(["minecraft:stick"]));
    assert_eq!(step["hand"], Value::Null, "container.* reads no hand");
}

/// **A datum**: a `story` atom is a term of the objective's gate at its step.
/// The keeper's beat sets the laps to 3 and a datum the path has cleared
/// after is `DW0879`; uncleared, it holds there and the campaign is green.
#[test]
fn a_datum_the_path_has_cleared_is_dw0879_and_held_it_is_green() {
    let cond = out(&["if score {{score:state/laps}} matches 3.."]);
    let cleared = when_campaign("cleared", &["talk"], cond.clone(), |q| {
        q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "type": "clear-state", "state": "state/laps",
                "happening": {"text": "the count is wiped", "verb": "loses"},
            }));
    });
    let d = all("analyze", &cleared);
    let hit = d
        .iter()
        .find(|(c, _, _)| c == "DW0879")
        .unwrap_or_else(|| panic!("no DW0879: {d:#?}"));
    println!("DW0879 at {}: {}", hit.1, hit.2);
    assert!(hit.2.contains("state/laps"), "{}", hit.2);

    let held = when_campaign("held", &["talk"], cond, |_| {});
    let d = all("analyze", &held);
    let blocking: Vec<_> = d
        .iter()
        .filter(|(c, _, _)| ["DW0879", "DW0203", "DW0204", "DW1157"].contains(&c.as_str()))
        .collect();
    assert!(blocking.is_empty(), "{blocking:#?}");
    // A story-only condition is written as its lowered terms.
    let t = built(&held);
    let tick = text(&t, "datapack/data/hello-world/function/tick.mcfunction");
    let line = tick
        .lines()
        .find(|l| l.ends_with("run function hello-world:complete_o_exit"))
        .unwrap();
    println!("{line}");
    assert!(
        line.contains(" if score #party dw.s_laps matches 3.. run "),
        "{line}"
    );
    assert!(!line.contains("dw.c_out"), "{line}");
}

/// **The when arm of `DW1157`**: a `when` waiting on a script's own score —
/// a condition the engine cannot derive — is refused at its `condition`; a
/// `when` naming no declared condition is `DW0112`.
#[test]
fn an_opaque_condition_on_a_when_is_dw1157_and_an_undeclared_one_dw0112() {
    let opaque = when_campaign(
        "opaque",
        &["talk"],
        out(&["if score #laps own.race matches 3.."]),
        |_| {},
    );
    let d = all("validate", &opaque);
    let hit = d
        .iter()
        .find(|(c, _, _)| c == "DW1157")
        .unwrap_or_else(|| panic!("no DW1157: {d:#?}"));
    println!("DW1157 at {}: {}", hit.1, hit.2);
    assert_eq!(hit.1, "/content/quests/0/objectives/1/condition");
    assert!(
        hit.2.contains("if score #laps own.race matches 3.."),
        "{}",
        hit.2
    );
    assert!(
        !d.iter().any(|(c, _, _)| c == "DW1156"),
        "a when reads its condition: {d:#?}"
    );

    let derived = when_campaign("derived", &["reach", "talk"], out(&[IN_KEEP]), |_| {});
    let d = all("validate", &derived);
    assert!(!d.iter().any(|(c, _, _)| c == "DW1157"), "{d:#?}");

    let undeclared = when_campaign("undeclared", &["talk"], out(&[IN_KEEP]), |q| {
        q["content"]["quests"][0]["objectives"][1]["condition"] = json!("condition/nobody");
        q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap()
            .push(json!({"type": "narrate", "text": "Out.",
                         "when": {"requires_conditions": ["condition/out"]}}));
    });
    let d = all("validate", &undeclared);
    assert!(
        d.iter()
            .any(|(c, p, _)| c == "DW0112" && p == "/content/quests/0/objectives/1/condition"),
        "{d:#?}"
    );
}

/// **The generated PackTest completes the objective** by bringing its
/// condition about, and not before: the template breaks the condition and
/// asserts the objective pending, then puts the dummy in the place with the
/// item in hand and asserts it done.
#[test]
fn the_generated_packtest_completes_the_when_and_not_before() {
    let dir = when_campaign(
        "packtest",
        &["reach", "take", "talk"],
        json!([{"id": "condition/out", "subject": "player", "test": [
            IN_KEEP.replace("@a", "@s"),
            "if items entity @s weapon.mainhand minecraft:stick",
            "if score {{score:state/laps}} matches 3..",
        ]}]),
        |q| give(q, "minecraft:stick"),
    );
    let t = built(&dir);
    let body = text(
        &t,
        "packtest-datapack/data/hello-world/test/verb_when_exit.mcfunction",
    );
    println!("verb_when_exit:\n{body}");
    let lines: Vec<&str> = body.lines().collect();
    let at = |needle: &str| {
        lines
            .iter()
            .position(|l| l.contains(needle))
            .unwrap_or_else(|| panic!("no `{needle}` in the template:\n{body}"))
    };
    let pending = at("assert score #party dw.o_exit matches 0");
    let done = at("assert score #party dw.o_exit matches 1");
    assert!(pending < done);
    let broken = &lines[..pending];
    let brought = &lines[pending..done];
    assert!(broken.iter().any(|l| l.ends_with("dw.s_laps 2")), "{body}");
    // Broken for every member, not the dummy alone: a sibling's dummy left
    // in the keep with a stick in hand would complete the objective.
    assert!(
        broken.contains(&"clear @a minecraft:stick")
            && broken.iter().any(|l| l.starts_with("tp @a ")),
        "{body}"
    );
    assert!(
        broken
            .iter()
            .any(|l| l.starts_with("clear ") && l.ends_with("minecraft:stick"))
    );
    assert!(brought.iter().any(|l| l.ends_with("dw.s_laps 3")), "{body}");
    assert!(
        brought
            .iter()
            .any(|l| l.contains("weapon.mainhand with minecraft:stick"))
    );
    assert!(brought.iter().any(|l| l.starts_with("tp ")));
    assert!(brought.contains(&"function hello-world:tick"));
    // The template never drives the condition's own score: the tick judges it.
    assert!(
        !lines
            .iter()
            .any(|l| l.contains("dw.c_out") && l.ends_with(" 1")),
        "{body}"
    );
    // The exported step holds the stick in the hand.
    let path: Value = serde_json::from_slice(&t["critical-path.json"]).unwrap();
    let step = path["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["action"] == "when")
        .unwrap();
    assert_eq!(step["hand"], "minecraft:stick");
}
