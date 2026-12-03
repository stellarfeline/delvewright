//! spec-0134 §2/§3 — a target block is shot, and an item is raised. Proven
//! over hello-world in a synthetic stone room (`water_route`'s, dry): a
//! `shot` trigger at `anchor/exit` places its target there, owes a bow and
//! arrows (`DW1090`) and a stance that sees the target (`DW1091`), and is
//! dispatched by a `target_hit` advancement bounded to the target's cell; a
//! `use-item` trigger is dispatched by a `using_item` advancement with the
//! item and the box.

use crate::common;

use std::collections::BTreeMap;

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildFailure, BuildOutput};
use delvec::compiler::load::load_campaign_dir;
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::{FullEntityRegistry, FullItemRegistry, PrefabRegistry};
use delvewright_dsl::{Diagnostic, RawCampaign, parse_campaign, validate_campaign_with};
use serde_json::{Value, json};

fn read(name: &str) -> String {
    std::fs::read_to_string(common::hello_world_dir().join(name)).unwrap()
}

/// One palette entry of the synthetic room. Every id the room is made of is
/// judged against the pinned registry before a byte is written: an id the
/// version lacks would load as air and quietly remove the cells it fills.
fn pal_entry(name: &str) -> fastnbt::Value {
    let registry = delvewright_dsl::blocks::BlockRegistry::v1_21_11();
    let verdict = registry.validate(name, &std::collections::BTreeMap::new());
    assert!(
        verdict.is_ok(),
        "the room's `{name}` is not a block: {verdict:?}"
    );
    let mut c = std::collections::HashMap::new();
    c.insert("Name".to_string(), fastnbt::Value::String(name.to_string()));
    fastnbt::Value::Compound(c)
}

/// An 11×6×11 stone room, lit, with `walls` stone cells inside it.
fn room(walls: &[(i32, i32, i32)]) -> Vec<u8> {
    use fastnbt::Value;
    let (sx, sy, sz) = (11i32, 6i32, 11i32);
    let mut cells: BTreeMap<(i32, i32, i32), i32> = BTreeMap::new();
    for x in 0..sx {
        for y in 0..sy {
            for z in 0..sz {
                if y == 0 || y == sy - 1 || x == 0 || x == sx - 1 || z == 0 || z == sz - 1 {
                    cells.insert((x, y, z), 1);
                }
            }
        }
    }
    for w in walls {
        cells.insert(*w, 1);
    }
    for x in [2, sx / 2, sx - 3] {
        for z in [2, sz / 2, sz - 3] {
            cells.insert((x, sy - 2, z), 2);
        }
    }
    let blocks: Vec<Value> = cells
        .into_iter()
        .map(|((x, y, z), state)| {
            let mut c = std::collections::HashMap::new();
            c.insert(
                "pos".to_string(),
                Value::List(vec![Value::Int(x), Value::Int(y), Value::Int(z)]),
            );
            c.insert("state".to_string(), Value::Int(state));
            Value::Compound(c)
        })
        .collect();
    let mut root = std::collections::HashMap::new();
    root.insert("DataVersion".to_string(), Value::Int(4671));
    root.insert(
        "size".to_string(),
        Value::List(vec![Value::Int(sx), Value::Int(sy), Value::Int(sz)]),
    );
    root.insert(
        "palette".to_string(),
        Value::List(vec![
            pal_entry("minecraft:air"),
            pal_entry("minecraft:stone"),
            pal_entry("minecraft:glowstone"),
        ]),
    );
    root.insert("blocks".to_string(), Value::List(blocks));
    root.insert("entities".to_string(), Value::List(vec![]));
    let raw = fastnbt::to_bytes(&Value::Compound(root)).unwrap();
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    std::io::Write::write_all(&mut gz, &raw).unwrap();
    gz.finish().unwrap()
}

/// hello-world with a `shot` at the exit and a `use-item` at the keeper,
/// then `mutate` over (classes, quests).
fn docs(mutate: impl FnOnce(&mut Value, &mut Value)) -> (Value, Value) {
    let mut classes: Value = serde_json::from_str(&read("classes.json")).unwrap();
    classes["content"]["classes"][0]["kit"]
        .as_array_mut()
        .unwrap()
        .extend([
            json!({"item": "minecraft:bow", "count": 1}),
            json!({"item": "minecraft:arrow", "count": 16}),
            json!({"item": "minecraft:spyglass", "count": 1}),
        ]);
    let mut q: Value = serde_json::from_str(&read("quests.json")).unwrap();
    let t = q["content"]
        .as_object_mut()
        .unwrap()
        .entry("triggers")
        .or_insert(json!([]));
    t.as_array_mut().unwrap().extend([
        json!({"id": "trigger/hit-the-mark", "at": "anchor/exit",
               "on": {"on": "shot"}, "prop": {"block": "minecraft:target"},
               "effects": [{"type": "narrate", "text": "A clean hit.", "style": "chat"}]}),
        json!({"id": "trigger/look-out", "at": "anchor/keeper-stand",
               "on": {"on": "use-item", "item": "minecraft:spyglass", "range": 2},
               "effects": [{"type": "narrate", "text": "Far off, a sail.", "style": "chat"}]}),
    ]);
    mutate(&mut classes, &mut q);
    (classes, q)
}

fn campaign(classes: &Value, q: &Value) -> delvewright_dsl::Campaign {
    parse_campaign(&RawCampaign {
        world: read("world.json"),
        npcs: read("npcs.json"),
        classes: classes.to_string(),
        quest_plan: read("quest-plan.json"),
        quests: q.to_string(),
        dialogue: read("dialogue.json"),
        world_edits: None,
        geometry_brief: None,
        layout_graph: None,
        site_plan: None,
        detail_plan: None,
        design: None,
    })
    .expect("parses")
}

fn diags(classes: &Value, q: &Value) -> Vec<Diagnostic> {
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    validate_campaign_with(
        &campaign(classes, q),
        &FullItemRegistry::v1_21_11(),
        &prefabs,
        &FullEntityRegistry::v1_21_11(),
    )
}

fn codes(d: &[Diagnostic], code: &str) -> Vec<String> {
    d.iter()
        .filter(|x| x.code == code)
        .map(|x| x.path.clone())
        .collect()
}

fn build(
    classes: &Value,
    q: &Value,
    walls: &[(i32, i32, i32)],
) -> Result<BuildOutput, BuildFailure> {
    let c = campaign(classes, q);
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let plan = Plan::build(&c, &prefabs).expect("plan builds");
    let nbt = room(walls);
    let mut structures: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for area in &plan.areas {
        for t in area.pieces.iter().flat_map(|p| &p.templates) {
            structures.insert(t.structure_file.clone(), nbt.clone());
        }
    }
    emit::build(
        &plan,
        &load_campaign_dir(&common::hello_world_dir())
            .unwrap()
            .inputs,
        &structures,
        &CommandTree::v1_21_11(),
        &prefabs,
        None,
        &BTreeMap::new(),
    )
}

fn json_at(out: &BuildOutput, path: &str) -> Value {
    serde_json::from_slice(out.get(path).unwrap_or_else(|| panic!("no {path}"))).unwrap()
}

#[test]
fn a_shot_and_a_raised_item_validate() {
    let (c, q) = docs(|_, _| {});
    let d = diags(&c, &q);
    assert!(codes(&d, "DW1090").is_empty(), "{d:#?}");
    assert!(codes(&d, "DW0143").is_empty(), "{d:#?}");
}

#[test]
fn a_shot_with_no_prop_or_another_block_is_dw1090() {
    let (c, q) = docs(|_, q| {
        q["content"]["triggers"][0]
            .as_object_mut()
            .unwrap()
            .remove("prop");
    });
    assert_eq!(codes(&diags(&c, &q), "DW1090"), vec!["/content/triggers/0"]);
    let (c, q) = docs(|_, q| {
        q["content"]["triggers"][0]["prop"]["block"] = json!("minecraft:hay_block");
    });
    assert_eq!(
        codes(&diags(&c, &q), "DW1090"),
        vec!["/content/triggers/0/prop/block"]
    );
}

/// The pair `DW1090` and `DW0964` (CLAUDE.md, *Pairs*): the remedy `DW1090`
/// names for a `shot` with no prop — `"prop": {"block": "minecraft:target"}`
/// — is reachable, refused by neither rule; and `DW0964`'s remedy for a prop
/// on an event with no cell — make the trigger a `shot` — is reachable too.
#[test]
fn the_prop_dw1090_asks_for_is_not_dw0964() {
    use delvec::compiler::promise;
    let promise_codes = |c: &Value, q: &Value| -> Vec<String> {
        promise::check(&campaign(c, q))
            .0
            .iter()
            .map(|d| d.code.clone())
            .collect()
    };
    // Without a prop: DW1090, and its message names the prop to add.
    let (c, q) = docs(|_, q| {
        q["content"]["triggers"][0]
            .as_object_mut()
            .unwrap()
            .remove("prop");
    });
    let d = diags(&c, &q);
    let asked = d
        .iter()
        .find(|x| x.code == "DW1090")
        .expect("a shot with no prop is DW1090");
    assert!(
        asked
            .message
            .contains(r#""prop": {"block": "minecraft:target"}"#),
        "{}",
        asked.message
    );
    // With exactly that prop: neither DW1090 nor DW0964.
    let (c, q) = docs(|_, q| {
        q["content"]["triggers"][0]["prop"] = json!({"block": "minecraft:target"});
    });
    assert!(codes(&diags(&c, &q), "DW1090").is_empty());
    let p = promise_codes(&c, &q);
    assert!(
        !p.iter().any(|x| x == "DW0964"),
        "the prop DW1090 asks for is refused by DW0964: {p:?}"
    );
    // DW0964 on the same prop under an `approach`, and its remedy (`shot`) clears it.
    let (c, q) = docs(|_, q| {
        q["content"]["triggers"][0]["on"] = json!({"on": "approach", "range": 3});
    });
    let p = promise_codes(&c, &q);
    assert!(p.iter().any(|x| x == "DW0964"), "{p:?}");
    let msg = promise::check(&campaign(&c, &q))
        .0
        .into_iter()
        .find(|x| x.code == "DW0964")
        .unwrap()
        .message;
    assert!(
        msg.contains("`shot`"),
        "DW0964 names the shot as a remedy: {msg}"
    );
}

#[test]
fn a_raised_item_outside_the_registry_is_dw0143() {
    let (c, q) = docs(|_, q| {
        q["content"]["triggers"][1]["on"]["item"] = json!("minecraft:telescope");
    });
    assert_eq!(
        codes(&diags(&c, &q), "DW0143"),
        vec!["/content/triggers/1/on/item"]
    );
}

#[test]
fn the_shot_and_the_raised_item_are_dispatched_by_their_own_criteria() {
    let (c, q) = docs(|_, _| {});
    let out = build(&c, &q, &[]).expect("builds");
    let shot = json_at(
        &out,
        "datapack/data/hello-world/advancement/press_hit_the_mark.json",
    );
    assert_eq!(shot["criteria"]["act"]["trigger"], "minecraft:target_hit");
    let pos = &shot["criteria"]["act"]["conditions"]["projectile"][0]["predicate"]["location"]["position"];
    // The exit anchor is world [5, 65, 8]; the cell grown by half a block.
    assert_eq!(pos["x"], json!({"min": 4.5, "max": 6.5}));
    assert_eq!(pos["y"], json!({"min": 64.5, "max": 66.5}));
    assert_eq!(
        shot["rewards"]["function"],
        "hello-world:press_hit_the_mark"
    );
    let raised = json_at(
        &out,
        "datapack/data/hello-world/advancement/press_look_out.json",
    );
    assert_eq!(raised["criteria"]["act"]["trigger"], "minecraft:using_item");
    assert_eq!(
        raised["criteria"]["act"]["conditions"]["item"]["items"],
        "minecraft:spyglass"
    );
    // The setup places the target.
    let all: String = out
        .iter()
        .filter(|(k, _)| k.ends_with(".mcfunction"))
        .map(|(_, v)| String::from_utf8_lossy(v).to_string())
        .collect();
    assert!(all.contains("setblock 5 65 8 minecraft:target"));
    // The press dispatch revokes and fires the bundle.
    let press = String::from_utf8(
        out["datapack/data/hello-world/function/press_hit_the_mark.mcfunction"].clone(),
    )
    .unwrap();
    assert!(press.starts_with("advancement revoke @s only hello-world:press_hit_the_mark"));
    assert!(press.contains("function hello-world:trig_hit_the_mark"));
}

/// The kit rule `DW1096` shares (`MovementItems::first_held`): a bow in one
/// class's kit of two is a path with no bow.
#[test]
fn a_bow_in_one_class_of_two_is_dw1090() {
    let (c, q) = docs(|c, _| {
        let mut second = c["content"]["classes"][0].clone();
        second["id"] = json!("class/second");
        second["name"] = json!("Second");
        second["kit"]
            .as_array_mut()
            .unwrap()
            .retain(|k| k["item"] != "minecraft:bow");
        c["content"]["classes"].as_array_mut().unwrap().push(second);
    });
    match build(&c, &q, &[]) {
        Err(BuildFailure::Diagnostic { code, message }) => {
            assert_eq!(code, "DW1090", "{message}");
        }
        other => panic!("expected DW1090, got {other:?}"),
    }
}

#[test]
fn a_shot_with_no_bow_in_any_hand_is_dw1090() {
    let (c, q) = docs(|c, _| {
        c["content"]["classes"][0]["kit"]
            .as_array_mut()
            .unwrap()
            .retain(|k| k["item"] != "minecraft:bow");
    });
    match build(&c, &q, &[]) {
        Err(BuildFailure::Diagnostic { code, message }) => {
            assert_eq!(code, "DW1090", "{message}");
            assert!(message.contains("a bow or a crossbow"), "{message}");
        }
        other => panic!("expected DW1090, got {other:?}"),
    }
}

// `DW1091` over a walled hall, and the stance seeing the centre by the sight
// rule's own walk, are `nav::shot`'s unit tests: a refusal here would need
// a world the critical path still crosses, which this room cannot hold.

#[test]
fn a_raised_item_the_game_never_holds_in_use_is_dw1092() {
    let (c, q) = docs(|_, q| {
        q["content"]["triggers"][1]["on"]["item"] = json!("minecraft:snowball");
    });
    let d = diags(&c, &q);
    assert_eq!(codes(&d, "DW1092"), vec!["/content/triggers/1/on/item"]);
    assert!(codes(&d, "DW0143").is_empty(), "{d:#?}");
    // The spyglass is held in use; the primary is clean of the code.
    let (c, q) = docs(|_, _| {});
    assert!(codes(&diags(&c, &q), "DW1092").is_empty());
}

#[test]
fn the_use_duration_table_is_the_pinned_games() {
    use delvewright_dsl::trigger::item_use_duration;
    // Read from the jar by `tools/maintenance/extract-item-use-duration.py`.
    assert_eq!(item_use_duration("minecraft:spyglass"), Some(1200));
    assert_eq!(item_use_duration("minecraft:bow"), Some(72000));
    assert_eq!(item_use_duration("minecraft:goat_horn"), Some(140));
    assert_eq!(item_use_duration("minecraft:snowball"), None);
    assert_eq!(item_use_duration("minecraft:stone"), None);
}

/// **A shot that counts up a gate is loosed by the path** (spec-0134 §2 ×
/// `DW0985`). The mark is repeatable and adds one hit a time; the exit waits
/// on three. Nothing on the quest DAG shoots, so the presses that drive the
/// gate are the plan's: the critical path carries three `shot` steps in
/// front of the exit, each from the proven stance. Red before: a `shot` was
/// not a hand act the drive could schedule (`drive::pressable`), so the path
/// walked to the exit and waited on a gate nobody opened.
#[test]
fn a_shot_that_counts_a_gate_up_is_on_the_path() {
    let (c, q) = docs(|_, q| {
        q["content"]["state"] = json!([{"id": "state/hits", "scope": "party"}]);
        let t = &mut q["content"]["triggers"][0];
        t["once"] = json!(false);
        t["effects"]
            .as_array_mut()
            .unwrap()
            .push(json!({"type": "add-state", "state": "state/hits", "amount": 1}));
        let exit = q["content"]["quests"][0]["objectives"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|o| o["id"] == "obj/exit")
            .unwrap();
        exit["requires_state"] = json!([{"state": "state/hits", "op": "at-least", "value": 3}]);
    });
    let d = diags(&c, &q);
    assert!(
        d.iter()
            .all(|x| x.severity() != delvewright_dsl::Severity::Error),
        "{d:#?}"
    );
    let out = build(&c, &q, &[]).expect("builds");
    let cp = json_at(&out, "critical-path.json");
    let steps = cp["steps"].as_array().unwrap();
    let exit = steps
        .iter()
        .position(|s| crate::common::id_of(s) == Some("obj/exit"))
        .expect("the exit is on the path");
    let shots: Vec<&Value> = steps[..exit]
        .iter()
        .filter(|s| {
            crate::common::kind_of(s) == "trigger"
                && crate::common::id_of(s) == Some("trigger/hit-the-mark")
        })
        .collect();
    assert_eq!(
        shots.len(),
        3,
        "three hits in front of the exit: {steps:#?}"
    );
    // Format 23 (spec-0150 §5): a shot is the bow held, the look along the
    // arc and the draw, loosed from its stance, with its tries.
    for s in shots {
        assert_eq!(s["tries"], 20, "{s}");
        assert_eq!(crate::common::inputs_of(s, "look").len(), 1, "{s}");
        assert_eq!(
            crate::common::inputs_of(s, "use-item")[0]["item"],
            "minecraft:bow",
            "{s}"
        );
        assert!(
            crate::common::stand_of(s).is_some(),
            "loosed from the stance: {s}"
        );
    }
}

/// spec-0134 §2 × spec-0135: the route proof that takes a campaign's links
/// and rides (`nav::take_links`, run by `with_links_taken` whenever a
/// campaign declares a vehicle, a link or a keep-out) walks a shot's leg to
/// its stance, as every other proof does — and is the first proof over the
/// plan to ask, so it fixes the stance. Measured on the town with Sverre's
/// boats declared: the take walked the belfry shot's leg to the target in the
/// tower, failed, took no ride, and the build refused the leg (`DW0311`).
/// Red before: `take_links` read the positions with no stance fixed.
#[test]
fn the_take_of_rides_and_links_fixes_a_shots_stance() {
    let (c, q) = docs(|_, q| {
        q["content"]["state"] = json!([{"id": "state/hits", "scope": "party"}]);
        let t = &mut q["content"]["triggers"][0];
        t["once"] = json!(false);
        t["effects"]
            .as_array_mut()
            .unwrap()
            .push(json!({"type": "add-state", "state": "state/hits", "amount": 1}));
        let exit = q["content"]["quests"][0]["objectives"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|o| o["id"] == "obj/exit")
            .unwrap();
        exit["requires_state"] = json!([{"state": "state/hits", "op": "at-least", "value": 3}]);
    });
    let camp = campaign(&c, &q);
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let plan = Plan::build(&camp, &prefabs).expect("plan builds");
    let nbt = room(&[]);
    let mut structures: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for area in &plan.areas {
        for t in area.pieces.iter().flat_map(|p| &p.templates) {
            structures.insert(t.structure_file.clone(), nbt.clone());
        }
    }
    let assembled = delvec::compiler::assembled::assemble(&plan, &structures);
    // The geometry alone: the relight pass over it would ask first.
    let world = delvec::compiler::light::geometry_world(&assembled);
    assert!(
        plan.act_stances.is_none(),
        "the plan is built without stances"
    );
    // The stances are a derivation over the world, carried by the plan it
    // makes (spec-0151 §2): the take walks the shot's leg to the stance.
    let (stances, clicks) = delvec::compiler::nav::stances(&plan, &world);
    assert!(
        stances.contains_key("trigger/hit-the-mark"),
        "the shot's stance is derived over the world: {stances:?}"
    );
    let plan = plan.with_stances(stances, clicks);
    let _ = delvec::compiler::nav::take_links(&plan, &world);
    assert!(
        plan.act_stances
            .as_ref()
            .is_some_and(|m| m.contains_key("trigger/hit-the-mark"))
    );
}

/// spec-0148 §7.2, as a `shot` trigger's stance is chosen: **a target in a
/// half of the room the party is carried to is loosed at from there.** A
/// stone wall across the room at `z = 7`, past the keeper's door, seals the
/// exit's end from where the party begins; the keeper's talk carries the
/// party through it (`teleport` to three cells west of the exit), and the
/// exit owes the flag the hit
/// pays. The stance is chosen on the leg into the shot — from the landing —
/// so the build is green and the step is loosed from a cell of the far half;
/// before, it was chosen only in the walk from where the party begins, which
/// never reaches the far end, and the build was `DW1091`. With the carry
/// removed the stance is still chosen where the path stands the party (the
/// exit, in the far end), and the build is refused for the leg no walk
/// makes.
#[test]
fn a_shot_where_the_party_is_carried_is_loosed_from_the_leg_into_it() {
    let carried = |carry: bool| {
        docs(|_, q| {
            let t = &mut q["content"]["triggers"][0];
            t["requires_flags"] = json!(["flag/talked"]);
            t["effects"]
                .as_array_mut()
                .unwrap()
                .push(json!({"type": "set-flag", "flag": "flag/hit"}));
            let quest = &mut q["content"]["quests"][0];
            let mut talk = vec![json!({"type": "set-flag", "flag": "flag/talked"})];
            if carry {
                talk.push(json!({"type": "teleport", "from": "party",
                                 "to": {"anchor": "anchor/exit", "offset": [-3, 0, 0]}}));
            }
            quest["on_objective_complete"]["obj/talk"] = json!(talk);
            let exit = quest["objectives"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|o| o["id"] == "obj/exit")
                .unwrap();
            exit["requires_flags"] = json!(["flag/hit"]);
            // Its cube kept inside the far end, off the wall.
            exit["radius"] = json!(1);
        })
    };
    let wall: Vec<(i32, i32, i32)> = (1..=9)
        .flat_map(|x| (1..=4).map(move |y| (x, y, 7)))
        .collect();
    let (c, q) = carried(true);
    let out = build(&c, &q, &wall).unwrap_or_else(|e| panic!("{e:?}"));
    let cp = json_at(&out, "critical-path.json");
    let shot = cp["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| {
            crate::common::kind_of(s) == "trigger"
                && crate::common::id_of(s) == Some("trigger/hit-the-mark")
        })
        .unwrap_or_else(|| panic!("the shot is on the path: {cp:#}"))
        .clone();
    println!("the shot: {shot}");
    let stand = crate::common::stand_of(&shot).expect("loosed from a stance");
    let z = stand[2];
    assert!(
        z >= 8,
        "loosed from the far end, where the party is: {shot}"
    );
    let (c, q) = carried(false);
    match build(&c, &q, &wall) {
        Err(BuildFailure::Diagnostic { code, message }) => {
            println!("{code}: {message}");
            assert_ne!(
                code.to_string(),
                "DW1091",
                "chosen where the path stands the party"
            );
        }
        other => panic!("with no carry: {:?}", other.map(|_| "a tree")),
    }
}
