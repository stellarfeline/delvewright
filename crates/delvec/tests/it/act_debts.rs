//! The exported path performs every act it owes a flag to (`Flow::act_debts`).
//!
//! The fixture is hello-world whose last step, `obj/exit`, reads `flag/paid`,
//! and one act that sets it: a shop offer, a trap's disarm or a trap's
//! payload. None of the three is a trigger and none is on the quest DAG; the
//! replay credits each wherever its gate holds, because a player can perform
//! it there. The exported path is what the bot walks, so the act is a step of
//! it — a `mock` that runs the act's own function — in front of the step that
//! reads the flag, asserted by the flag it sets. A path that is credited with
//! the flag and carries no such step is a walk the bot cannot make: it waits at
//! the exit for a completion nothing on its path causes.
//!
//! The trap stands at `anchor/trap` and its disarm at `anchor/lever`, the cells
//! `v06_traps` adds to a private copy of the hello-room prefab.

use crate::common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit;
use delvec::compiler::load::load_campaign_dir;
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::{FullEntityRegistry, FullItemRegistry, PrefabRegistry};
use delvewright_dsl::{parse_campaign, validate_campaign_with};
use serde_json::{Value, json};

fn tmp(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("act-debts-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A private prefab copy whose `hello-room.json` gains `anchor/trap` (a
/// pressure plate's cell, its dispenser in the outer wall) and `anchor/lever`.
fn prefabs(name: &str) -> PathBuf {
    let dir = tmp(&format!("{name}-prefabs"));
    common::copy_dir_all(&common::prefabs_dir(), &dir);
    let path = dir.join("hello-room.json");
    let mut meta: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let anchors = meta["anchors"].as_object_mut().unwrap();
    anchors.insert(
        "anchor/trap".to_string(),
        json!({ "pos": [5, 1, 7], "dispenser": [4, 1, 10],
                "trigger_block": "minecraft:oak_pressure_plate[powered=false]" }),
    );
    anchors.insert("anchor/lever".to_string(), json!({ "pos": [3, 1, 6] }));
    std::fs::write(&path, serde_json::to_string_pretty(&meta).unwrap()).unwrap();
    dir
}

/// hello-world with `obj/exit` reading `flag/paid`, `content` merged into the
/// quests document's content, built against the patched prefabs: the
/// exported path's steps.
fn exported_steps(name: &str, content: Value, reads: bool) -> Vec<Value> {
    let base = common::hello_world_dir();
    let mut quests: Value =
        serde_json::from_str(&std::fs::read_to_string(base.join("quests.json")).unwrap()).unwrap();
    if reads {
        quests["content"]["quests"][0]["objectives"][1]["requires_flags"] = json!(["flag/paid"]);
    }
    for (k, v) in content.as_object().unwrap() {
        quests["content"][k] = v.clone();
    }
    let camp = tmp(&format!("{name}-camp"));
    common::materialize_from(&base, &json!({ "documents": { "quests": quests } }), &camp);
    let prefabs_dir = prefabs(name);
    let loaded = load_campaign_dir(&camp).unwrap();
    let campaign = parse_campaign(&loaded.raw).expect("campaign parses");
    let prefabs = PrefabRegistry::load_dir(&prefabs_dir).unwrap();
    let diags = validate_campaign_with(
        &campaign,
        &FullItemRegistry::v1_21_11(),
        &prefabs,
        &FullEntityRegistry::v1_21_11(),
    );
    assert!(diags.is_empty(), "{name} must validate clean: {diags:#?}");
    let plan = Plan::build(&campaign, &prefabs).expect("plan builds");
    let structures = common::plan_structures_with_trap_triggers(&plan, &prefabs_dir);
    let out = emit::build(
        &plan,
        &loaded.inputs,
        &structures,
        &CommandTree::v1_21_11(),
        &prefabs,
        None,
        &BTreeMap::new(),
    )
    .unwrap_or_else(|e| panic!("{name} builds: {e:?}"));
    let path: Value = serde_json::from_slice(out.get("critical-path.json").unwrap()).unwrap();
    path["steps"].as_array().unwrap().clone()
}

/// The index of the exported step that performs `obj/exit`.
fn exit_at(steps: &[Value]) -> usize {
    steps
        .iter()
        .position(|s| s["of"]["id"] == "obj/exit" || s["objective"] == "obj/exit")
        .unwrap_or_else(|| panic!("no step completes obj/exit: {steps:#?}"))
}

/// The `mock` steps of `steps`, by act.
fn mocks(steps: &[Value]) -> Vec<(usize, &Value)> {
    steps
        .iter()
        .enumerate()
        .filter(|(_, s)| common::kind_of(s) == "mock")
        .collect()
}

/// The flag term a mock asserts held after it and not before it.
fn asserts_paid(step: &Value) {
    let term = |held: bool| json!({"objective": "dw.f_paid", "holder": "#party", "min": 1, "max": 1, "negate": !held});
    assert!(
        step["before"].as_array().unwrap().contains(&term(false)),
        "the act is asserted unperformed first: {step:#}"
    );
    assert!(
        step["after"].as_array().unwrap().contains(&term(true)),
        "the act is asserted by the flag it pays: {step:#}"
    );
}

/// Each act, the quests content that declares it, and the mock it is performed
/// by: `(name, content, act, kind, function)`.
fn acts() -> Vec<(
    &'static str,
    Value,
    &'static str,
    &'static str,
    &'static str,
)> {
    let trap = |extra: Value| {
        let mut t = json!({
            "id": "trap/darts", "at": "anchor/trap", "trigger": "pressure-plate",
            "effect": { "dispense": { "item": "minecraft:arrow", "count": 8 } },
            "lethality": "harmful"
        });
        for (k, v) in extra.as_object().unwrap() {
            t[k] = v.clone();
        }
        json!({ "traps": [t] })
    };
    vec![
        (
            "purchase",
            json!({ "shops": [{
                "id": "shop/stall", "anchor": "anchor/lever", "title": "The Stall",
                "prop": {"block": "minecraft:barrel[facing=up,open=false]"},
                "offers": [{
                    "label": "Pay the toll",
                    "effects": [{"type": "set-flag", "flag": "flag/paid"}]
                }]
            }] }),
            "shop/stall/offer-0",
            "shop-offer",
            "hello-world:shop_pick_0_0",
        ),
        (
            "disarm",
            trap(json!({ "disarm": {
                "via": "anchor/lever", "sets_flag": "flag/paid",
                "prop": { "block": "minecraft:lever[face=floor,facing=north]" },
                "answers": { "done": "The darts are already stopped." }
            } })),
            "trap/darts/disarm",
            "trap-disarm",
            "hello-world:trap_disarm_darts",
        ),
        (
            "payload",
            trap(json!({ "payload": [{"type": "set-flag", "flag": "flag/paid"}] })),
            "trap/darts",
            "trap",
            "hello-world:trap_fire_darts",
        ),
    ]
}

/// **A path that owes a flag to a purchase, a disarm or a trap's payload
/// performs that act** (spec-0151 §13): one `mock` of it, in front of the step
/// that reads the flag, asserted by the flag it pays; and the same campaign
/// with nothing reading the flag performs no act at all. Perturbation:
/// `Flow::debt_walk_credits` crediting every producer but a trigger's at the
/// ground (the withholding the debt walk had for triggers alone) → red for
/// each of the three (no mock is exported).
#[test]
fn a_path_performs_the_purchase_the_disarm_and_the_payload_it_owes_a_flag_to() {
    let mut bound = 0usize;
    // Every act is asked before any is judged, so a red names each act whose
    // path does not perform it.
    let mut unperformed: Vec<&str> = Vec::new();
    for (name, content, _, _, _) in acts() {
        if mocks(&exported_steps(name, content, true)).is_empty() {
            unperformed.push(name);
        }
    }
    assert!(
        unperformed.is_empty(),
        "the exported path performs no act it owes `flag/paid` to, for: {unperformed:?}"
    );
    for (name, content, act, kind, function) in acts() {
        let steps = exported_steps(name, content.clone(), true);
        let exit = exit_at(&steps);
        let owed = mocks(&steps);
        assert_eq!(
            owed.len(),
            1,
            "{name}: the path performs the act it owes `flag/paid` to, once: {steps:#?}"
        );
        let (at, step) = owed[0];
        assert_eq!(step["act"], act, "{name}: {step:#}");
        assert_eq!(step["kind"], kind, "{name}: {step:#}");
        assert_eq!(step["function"], function, "{name}: {step:#}");
        assert!(
            at < exit,
            "{name}: the act comes in front of its reader: {steps:#?}"
        );
        asserts_paid(step);
        bound += 1;
        // The control: nothing reads the flag, so nothing is owed.
        let steps = exported_steps(&format!("{name}-unread"), content, false);
        assert!(
            mocks(&steps).is_empty(),
            "{name}: a path that reads no flag of the act performs none: {steps:#?}"
        );
    }
    eprintln!("acts owed and performed: {bound} of 3");
    assert_eq!(bound, 3);
}
