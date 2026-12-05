//! **A `collect` got by a use on a body is reached as the click question
//! reaches it** (`DW0426`).
//!
//! The shape a town met: an axolotl in a pond below its bank, its collect
//! anchored at the axolotl's own cell. The anchor's cell is water, so the
//! route proof's walk ends at the standable cell the anchor snaps to, up on
//! the bank — a cell the collect's old rule (within three cells of its anchor)
//! said completes it. From that bank no eye is within the entity reach of the
//! body's box, and the export, asking the click question, found no stance and
//! raised `DW1179` — the engine answering one press two ways. The collect's
//! stance is now the click question's own (`nav::gathered_stances`), and a
//! collect it finds none for is the content's refusal: a press no player can
//! make (`DW0426`).
//!
//! The fixture builds hello-world with a stage-7 edit script around
//! `anchor/latch` (local `[2, 1, 5]`): a bank two courses high over the
//! room's west end, a three-by-three pond two courses deep cut into it with
//! the latch at the middle of its south edge, and a step up onto the bank
//! from the spawn's side.

use crate::common;

use std::collections::BTreeMap;

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildFailure, BuildOutput};
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::PrefabRegistry;
use delvewright_dsl::{DSL_VERSION, RawCampaign, parse_campaign};
use serde_json::json;

fn read_hw(name: &str) -> String {
    std::fs::read_to_string(common::hello_world_dir().join(name)).unwrap()
}

/// Hello-world with `actor/pip`, an axolotl wearing an answer box, set out at
/// `anchor/latch` on the keeper's talk, and `obj/scoop`, a gathered collect of
/// its bucket anchored at the same cell.
fn quests() -> String {
    common::patch_doc(&read_hw("quests.json"), |doc| {
        doc["content"]["actors"] = json!([{
            "id": "actor/pip", "entity": "minecraft:axolotl", "anchor": "anchor/latch",
            "facing": "south",
            "answers": { "touched": "Pip peers at you.", "struck": "Pip blows a bubble." }
        }]);
        common::objective_effects(doc, 0, "obj/talk").push(json!({
            "type": "spawn-actor", "actor": "actor/pip",
            "happening": { "verb": "arrives", "text": "Pip is set out" }
        }));
        let objectives = doc["content"]["quests"][0]["objectives"]
            .as_array_mut()
            .unwrap();
        objectives.insert(
            1,
            json!({
                "type": "collect", "id": "obj/scoop", "after": ["obj/talk"],
                "item": "minecraft:axolotl_bucket", "count": 1, "anchor": "anchor/latch",
                "gathered": true,
                "happening": { "verb": "gains", "text": "the party scoop Pip" }
            }),
        );
        objectives[2]["after"] = json!(["obj/scoop"]);
    })
}

/// One box relative to `anchor/latch`, filled with `block`.
fn fill(name: &str, min: [i32; 3], max: [i32; 3], block: &str) -> [serde_json::Value; 2] {
    [
        json!({ "verb": "select", "name": name, "shape": {
            "kind": "box",
            "frame": { "kind": "anchor-relative", "anchor": "anchor/latch" },
            "min": min, "max": max } }),
        json!({ "verb": "fill", "region": name, "recipe": {
            "blocks": [ { "block": block, "weight": 1.0 } ] } }),
    ]
}

/// The bank, `high` courses of stone over the room's west end, and the pond
/// cut into it, water to the bank's top course.
fn edits(high: i32) -> String {
    let mut e: Vec<serde_json::Value> = Vec::new();
    // The bank: local x 1..4, z 1..5.
    e.extend(fill(
        "region/bank",
        [-1, 0, -4],
        [2, high - 1, 0],
        "minecraft:stone",
    ));
    // The pond: local x 1..3, z 3..5.
    e.extend(fill(
        "region/pond",
        [-1, 0, -2],
        [1, high - 1, 0],
        "minecraft:water",
    ));
    // The step: local [5, 1, 1], one course, beside the bank's corner.
    e.extend(fill(
        "region/step",
        [3, 0, -4],
        [3, 0, -4],
        "minecraft:stone",
    ));
    json!({
        "dsl_version": DSL_VERSION,
        "campaign_id": "hello-world",
        "stage": "world-edits",
        "content": { "batches": [ {
            "id": "batch/pond",
            "area": "area/keep",
            "note": "a bank two courses high with a pond cut into it, the latch at the pond's south edge",
            "edits": e
        } ] }
    })
    .to_string()
}

fn build(world_edits: Option<String>) -> Result<BuildOutput, BuildFailure> {
    let raw = RawCampaign {
        world: read_hw("world.json"),
        npcs: read_hw("npcs.json"),
        classes: read_hw("classes.json"),
        quest_plan: read_hw("quest-plan.json"),
        quests: quests(),
        dialogue: read_hw("dialogue.json"),
        world_edits,
        geometry_brief: None,
        layout_graph: None,
        site_plan: None,
        detail_plan: None,
        design: None,
    };
    let campaign = parse_campaign(&raw).unwrap_or_else(|d| panic!("campaign parses: {d:#?}"));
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
}

/// The town's shape, one course deeper: the bank two courses high, the
/// latch's cell water two courses deep, the bank's top three courses over the
/// body's feet. The anchor's cell is water, so the walk into the collect ends
/// at the standable cell it snaps to — across the room's dividing wall (local
/// `[2, 1, 7]`, four squared cells off, inside the old three-cell rule), from
/// which every line to the body crosses the wall. No cell of the walk has its
/// eye in reach and in sight of the body: from the bank's top it is at least
/// 3.2 blocks above the body's box. At the base revision this was `DW1179`;
/// it is a press no player can make: `DW0426`, naming the collect, the body
/// and the reach.
#[test]
fn a_body_no_stance_reaches_is_dw0426_not_dw1179() {
    let err = match build(Some(edits(2))) {
        Ok(_) => panic!("a body no eye reaches is refused"),
        Err(e) => e,
    };
    let BuildFailure::Diagnostic { code, message } = err else {
        panic!("expected a coded build diagnostic, got {err:?}");
    };
    eprintln!("{code}: {message}");
    assert_eq!(
        code,
        delvec::compiler::pressable::DW_TRIGGER_UNPRESSABLE,
        "{message}"
    );
    for want in [
        "`obj/scoop`",
        "`actor/pip`",
        "minecraft:water_bucket",
        "within 3 blocks",
        "blocks off",
    ] {
        assert!(message.contains(want), "names {want}: {message}");
    }
}

/// The same room with the bank one course high and the pond one deep: the
/// bank's edge beside the body (local `[4, 2, 5]`) has its eye 2.73 blocks
/// from the body's box, in sight. Admitted: the export's use on the body is
/// made from the stance the route proof walked to.
#[test]
fn a_body_a_stance_reaches_is_admitted_from_that_stance() {
    let out = build(Some(edits(1))).unwrap_or_else(|e| panic!("admitted: {e:?}"));
    let path: serde_json::Value =
        serde_json::from_slice(out.get("critical-path.json").expect("exported")).unwrap();
    let steps = path["steps"].as_array().unwrap();
    let collect = steps
        .iter()
        .find(|s| s["of"]["id"] == "obj/scoop")
        .unwrap_or_else(|| panic!("the collect is a perform step: {steps:#?}"));
    let use_body = collect["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["do"] == "use-body")
        .expect("a use on the body");
    let stand = use_body["stand"].clone();
    assert!(stand.is_array(), "{use_body}");
    // The route proof's leg into the step ends where the use is made from.
    let legs: serde_json::Value = serde_json::from_slice(
        out.get("validation/critical-path-waypoints.json")
            .expect("the waypoint export"),
    )
    .unwrap();
    let text = legs.to_string();
    assert!(
        text.contains(&stand.to_string().replace(' ', "")),
        "the stance {stand} is a waypoint: {text}"
    );
}
