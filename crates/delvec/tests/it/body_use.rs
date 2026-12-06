//! A box steps aside for the body's own use: an actor's answer box encloses
//! its body and takes every right-click meant for it, so while a gathered
//! `collect` whose item a use on a body of that kind yields is open, the box is
//! not standing (`bodies::owed_uses`). Proven over hello-world with an axolotl
//! set out at the keeper's talk and a collect of its bucket.

use crate::common;

use std::collections::BTreeMap;

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildOutput};
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::{FullEntityRegistry, FullItemRegistry, PrefabRegistry};
use delvewright_dsl::{Campaign, RawCampaign, parse_campaign};
use serde_json::json;

const FN_DIR: &str = "datapack/data/hello-world/function";

fn read_hw(name: &str) -> String {
    std::fs::read_to_string(common::hello_world_dir().join(name)).unwrap()
}

/// Hello-world with `actor/pip`, a boxed body of `kind`, spawned at the talk,
/// and `obj/scoop`, a gathered collect of `item` after the talk.
fn raw(kind: &str, item: &str) -> RawCampaign {
    let quests = common::patch_doc(&read_hw("quests.json"), |doc| {
        doc["content"]["actors"] = json!([{
            "id": "actor/pip", "entity": kind, "anchor": "spawn",
            "offset": [2, 0, 0], "facing": "south",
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
                "item": item, "count": 1, "anchor": "spawn", "gathered": true,
                "happening": { "verb": "gains", "text": "the party scoop Pip" }
            }),
        );
        objectives[2]["after"] = json!(["obj/scoop"]);
    });
    RawCampaign {
        world: read_hw("world.json"),
        npcs: read_hw("npcs.json"),
        classes: read_hw("classes.json"),
        quest_plan: read_hw("quest-plan.json"),
        quests,
        dialogue: read_hw("dialogue.json"),
        world_edits: None,
        geometry_brief: None,
        layout_graph: None,
        site_plan: None,
        detail_plan: None,
        design: None,
    }
}

fn campaign(r: &RawCampaign) -> Campaign {
    parse_campaign(r).unwrap_or_else(|d| panic!("campaign parses: {d:#?}"))
}

fn errors(c: &Campaign) -> Vec<(String, String)> {
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    common::validation_diagnostics(
        c,
        &FullItemRegistry::v1_21_11(),
        &prefabs,
        &FullEntityRegistry::v1_21_11(),
    )
    .iter()
    .filter(|d| d.severity() == delvewright_dsl::Severity::Error)
    .map(|d| (d.code.to_string(), d.path.clone()))
    .collect()
}

fn build(c: &Campaign) -> BuildOutput {
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let plan = Plan::build(c, &prefabs).expect("plan builds");
    let mut s = BTreeMap::new();
    for area in &plan.areas {
        for piece in &area.pieces {
            for t in &piece.templates {
                let bytes = std::fs::read(common::prefabs_dir().join(&t.structure_file)).unwrap();
                s.insert(t.structure_file.clone(), bytes);
            }
        }
    }
    emit::build(
        &plan,
        &BTreeMap::new(),
        &s,
        &CommandTree::v1_21_11(),
        &prefabs,
        None,
        &BTreeMap::new(),
    )
    .unwrap_or_else(|e| panic!("build fails: {e:?}"))
}

fn function(out: &BuildOutput, name: &str) -> Option<String> {
    out.get(&format!("{FN_DIR}/{name}.mcfunction"))
        .map(|b| String::from_utf8(b.clone()).unwrap())
}

fn summons_box(line: &str) -> bool {
    line.contains("summon minecraft:interaction") && line.contains("\"dw_abody_pip\"")
}

#[test]
fn a_box_over_a_body_a_gathered_use_is_owed_on_steps_aside_while_the_collect_is_open() {
    let c = campaign(&raw("minecraft:axolotl", "minecraft:axolotl_bucket"));
    assert!(errors(&c).is_empty(), "{:#?}", errors(&c));
    let uses = delvec::compiler::bodies::owed_uses(&c);
    assert_eq!(uses.len(), 1, "{uses:#?}");
    assert_eq!(
        (uses[0].objective, uses[0].tool, uses[0].kind),
        ("obj/scoop", "minecraft:water_bucket", "minecraft:axolotl")
    );
    let out = build(&c);

    let act = function(&out, "activate_o_scoop").expect("the collect activates");
    assert!(
        act.lines().any(|l| l == "kill @e[tag=dw_abody_pip]"),
        "the box steps aside when the collect opens:\n{act}"
    );
    let tick = function(&out, "tick").unwrap();
    assert!(
        tick.lines()
            .any(|l| l.ends_with("run function hello-world:activate_o_scoop")),
        "the tick drives the activation"
    );

    let spawn = function(&out, "spawn_actor_pip").unwrap();
    let held = [
        "scoreboard players set #abody_aside dw.sys 0",
        "execute if score #act_scoop dw.sys matches 1 unless score #party dw.o_scoop matches 1 \
         run scoreboard players set #abody_aside dw.sys 1",
    ];
    for l in held {
        assert!(spawn.lines().any(|s| s == l), "{l}\n---\n{spawn}");
    }
    let summon = spawn
        .lines()
        .find(|l| summons_box(l))
        .expect("the box is summoned");
    assert!(
        summon.starts_with(
            "execute if score #abody_aside dw.sys matches 0 at @e[tag=dw_pup_pip,limit=1]"
        ),
        "a spawn inside the window never stands the box: {summon}"
    );

    let done = function(&out, "complete_o_scoop").unwrap();
    assert!(
        done.lines()
            .any(|l| summons_box(l) && l.starts_with("execute if score #abody_aside")),
        "the box returns over a body that still stands once the collect is done:\n{done}"
    );
    let order = |needle: &str| done.lines().position(|l| l.contains(needle)).unwrap();
    assert!(
        order("dw.o_scoop 1") < order("set #abody_aside dw.sys 0"),
        "the collect is done before the box asks whether it is open:\n{done}"
    );
}

/// The window belongs to the box, and a caller that is not the collect asks
/// it by actor and tool (spec-0147 §5.3): the use the collect is owed is
/// admitted while that collect is open; an empty hand, another tool and another
/// body are admitted by no window.
#[test]
fn a_use_another_caller_states_shares_the_window_the_collect_opens() {
    use delvec::compiler::bodies::windows_for;
    let c = campaign(&raw("minecraft:axolotl", "minecraft:axolotl_bucket"));
    assert_eq!(
        windows_for(&c, "actor/pip", "minecraft:water_bucket"),
        vec!["obj/scoop"]
    );
    assert!(windows_for(&c, "actor/pip", "").is_empty(), "an empty hand");
    assert!(windows_for(&c, "actor/pip", "minecraft:bucket").is_empty());
    assert!(windows_for(&c, "actor/nobody", "minecraft:water_bucket").is_empty());
    // A gathered item no use on the body yields opens no window at all.
    let c = campaign(&raw("minecraft:axolotl", "minecraft:cod_bucket"));
    assert!(windows_for(&c, "actor/pip", "minecraft:water_bucket").is_empty());
}

/// The perturbation only the table can answer: the same body and the same
/// gathered collect, its item one no use on an axolotl yields. Nothing steps
/// aside, and the spawn's box line is the unheld summon it always was.
#[test]
fn a_gathered_item_no_use_on_the_body_yields_leaves_its_box_standing() {
    let c = campaign(&raw("minecraft:axolotl", "minecraft:cod_bucket"));
    assert!(errors(&c).is_empty(), "{:#?}", errors(&c));
    assert!(delvec::compiler::bodies::owed_uses(&c).is_empty());
    let out = build(&c);
    assert!(
        function(&out, "activate_o_scoop").is_none(),
        "a gathered collect owed no use places nothing and activates nothing"
    );
    let spawn = function(&out, "spawn_actor_pip").unwrap();
    assert!(!spawn.contains("#abody_aside"), "{spawn}");
    let summon = spawn.lines().find(|l| summons_box(l)).unwrap();
    assert!(
        summon.starts_with("execute at @e[tag=dw_pup_pip,limit=1]"),
        "{summon}"
    );
    let done = function(&out, "complete_o_scoop").unwrap();
    assert!(!done.contains("dw_abody_pip"), "{done}");
}

/// The quantifier is the kind: a cod's box steps aside for a gathered cod
/// bucket, as an axolotl's does for an axolotl bucket — the class is a body
/// with a use and a box, not one creature.
#[test]
fn every_bucketable_kind_is_the_object_of_its_own_bucket() {
    for (item, _, kind) in delvec::compiler::bodies::BODY_USES {
        let c = campaign(&raw(kind, item));
        let uses = delvec::compiler::bodies::owed_uses(&c);
        assert_eq!(uses.len(), 1, "{kind} / {item}: {uses:#?}");
        assert_eq!(uses[0].kind, *kind);
    }
}

/// The activation is driven on a server: its template stands the body and its
/// box, runs the collect activation, and asserts the box is gone.
#[test]
fn the_activation_template_reads_the_box_standing_then_gone() {
    let c = campaign(&raw("minecraft:axolotl", "minecraft:axolotl_bucket"));
    let out = build(&c);
    let path = "packtest-datapack/data/hello-world/test/obj_activate_scoop.mcfunction";
    let t =
        String::from_utf8(out.get(path).unwrap_or_else(|| panic!("no {path}")).clone()).unwrap();
    let at = |needle: &str| {
        t.lines()
            .position(|l| l.contains(needle))
            .unwrap_or_else(|| panic!("{needle}\n---\n{t}"))
    };
    let spawn = at("function hello-world:spawn_actor_pip");
    let stood = at("assert score #fx1_scoop dw.sys matches 1");
    let act = at("function hello-world:activate_o_scoop");
    let gone = at("assert score #fx1_scoop dw.sys matches 0");
    assert!(spawn < stood && stood < act && act < gone, "{t}");
    assert!(
        t.lines()
            .any(|l| l.starts_with("execute if score #fx0_scoop_0 dw.sys matches 0 run kill")),
        "a body the template stood is removed again:\n{t}"
    );
}

/// The critical path states the act a gathered item is got by, where it is a
/// use on a body — the same lookup the box steps aside for — and states none
/// for an item no use yields.
#[test]
fn the_critical_path_carries_the_use_a_gathered_item_is_got_by() {
    let step_of = |item: &str| {
        let out = build(&campaign(&raw("minecraft:axolotl", item)));
        let cp: serde_json::Value =
            serde_json::from_slice(out.get("critical-path.json").unwrap()).unwrap();
        cp["steps"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| crate::common::id_of(s) == Some("obj/scoop"))
            .cloned()
            .expect("the collect is on the path")
    };
    // Format 23 (spec-0150 §5): a use on a body the engine stands is a
    // `perform` step of the verb: the use with the tool on that body,
    // yielding the item.
    let scoop = step_of("minecraft:axolotl_bucket");
    assert_eq!(scoop["action"], "perform", "{scoop}");
    assert_eq!(crate::common::kind_of(&scoop), "collect");
    let uses = crate::common::inputs_of(&scoop, "use-body");
    assert_eq!(uses.len(), 1, "{scoop}");
    assert_eq!(uses[0]["item"], "minecraft:water_bucket");
    assert_eq!(uses[0]["target"]["kind"], "minecraft:axolotl");
    assert_eq!(uses[0]["yields"]["item"], "minecraft:axolotl_bucket");
    assert!(step_of("minecraft:cod_bucket")["use"].is_object());
    assert!(step_of("minecraft:feather")["use"].is_null());
}
