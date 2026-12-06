//! Quiet guidance (spec-0093, spec-0104 §7.6): an objective says whether it is
//! announced, the campaign states the default, no marker is summoned, and the
//! proofs that stood on the marker and the announcement stand on the act
//! instead.
//!
//! Every test here builds a small hello-world-shaped campaign end to end and
//! reads the emitted bytes, or builds its plan and asks the rule that needs
//! places. Each surface is proven in both directions: the bytes move when the
//! declaration moves, and the rule reds on the perturbation only it could catch.

use crate::common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildOutput};
use delvec::compiler::load::load_campaign_dir;
use delvec::compiler::plan::Plan;
use delvec::compiler::promise;
use delvec::compiler::registry::PrefabRegistry;
use delvewright_dsl::{Campaign, parse_campaign};
use serde_json::{Value, json};

const NS: &str = "hello-world";

/// Materialise a hello-world variant whose quests and dialogue are given, with
/// the story layer (`happening`, cast) declared the way every fixture's is.
fn variant(name: &str, quests: Value, dialogue: Value) -> PathBuf {
    variant_with(name, quests, dialogue, json!({}))
}

/// [`variant`] with further stage documents (`"world-edits"` and the like).
fn variant_with(name: &str, mut quests: Value, mut dialogue: Value, extra: Value) -> PathBuf {
    let base = common::hello_world_dir();
    let npcs: Value =
        serde_json::from_str(&std::fs::read_to_string(base.join("npcs.json")).unwrap()).unwrap();
    // The story helper also writes a `title` and a `hint` onto every `kill` —
    // the lines the old rule demanded of every fight. These tests are about a
    // fight that is quiet on purpose, so a kill keeps only the lines it declared.
    let kills_without = |field: &str| -> Vec<String> {
        quests["content"]["quests"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|q| q["objectives"].as_array().cloned().unwrap_or_default())
            .filter(|o| o["type"] == "kill" && o.get(field).is_none())
            .map(|o| o["id"].as_str().unwrap().to_string())
            .collect()
    };
    let (untitled, unhinted) = (kills_without("title"), kills_without("hint"));
    common::declare_story(&mut quests, &npcs, &dialogue);
    for q in quests["content"]["quests"].as_array_mut().unwrap() {
        for o in q["objectives"].as_array_mut().unwrap() {
            if untitled.iter().any(|id| o["id"] == *id) {
                o.as_object_mut().unwrap().remove("title");
            }
            if unhinted.iter().any(|id| o["id"] == *id) {
                o.as_object_mut().unwrap().remove("hint");
            }
        }
    }
    common::declare_dialogue_story(&mut dialogue);
    let dst = std::env::temp_dir().join(format!("dw-quiet-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dst);
    let mut documents = json!({ "quests": quests, "dialogue": dialogue });
    for (k, v) in extra.as_object().unwrap() {
        documents[k] = v.clone();
    }
    common::materialize_from(&base, &json!({ "documents": documents }), &dst);
    dst
}

/// A stage-7 edit script that fills the exit anchor's own cell with a block the
/// piece did not author — what an unmarked `interact` has to stand on.
fn exit_cell_filled() -> Value {
    json!({ "world-edits": {
        "campaign_id": NS, "stage": "world-edits",
        "content": { "batches": [{
            "id": "batch/the-slate", "area": "area/keep",
            "note": "a slate set on the exit cell for an unmarked interact to stand on",
            "edits": [
                { "verb": "select", "name": "region/slate",
                  "shape": { "kind": "box", "min": [0, 0, 0], "max": [0, 0, 0],
                             "frame": { "kind": "anchor-relative", "anchor": "anchor/exit" } } },
                { "verb": "fill", "region": "region/slate",
                  "recipe": { "blocks": [
                      { "block": "minecraft:lectern[facing=north]", "weight": 1.0 },
                      { "block": "minecraft:chiseled_bookshelf", "weight": 1.0 } ] } }
            ]
        }] }
    } })
}

/// [`build_dir`] as a result, for the tests that expect a refusal.
fn load(dir: &Path) -> (delvec::compiler::load::LoadedCampaign, Campaign) {
    let loaded = load_campaign_dir(dir).expect("variant loads");
    let campaign = parse_campaign(&loaded.raw).expect("variant parses");
    (loaded, campaign)
}

/// Build a campaign directory end to end — the recipe every emission test uses.
fn build_dir(dir: &Path) -> BuildOutput {
    let (loaded, campaign) = load(dir);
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
    let skins: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let tree = CommandTree::v1_21_11();
    emit::build(
        &plan,
        &loaded.inputs,
        &structures,
        &tree,
        &prefabs,
        None,
        &skins,
    )
    .unwrap_or_else(|e| panic!("emission succeeds: {e:?}"))
}

fn fn_body<'a>(out: &'a BuildOutput, name: &str) -> Option<&'a str> {
    let path = format!("datapack/data/{NS}/function/{name}.mcfunction");
    out.get(&path).map(|b| std::str::from_utf8(b).unwrap())
}

/// Every shipped-datapack function body concatenated.
fn all_functions(out: &BuildOutput) -> String {
    let mut s = String::new();
    for (path, bytes) in out {
        if path.starts_with("datapack/") && path.ends_with(".mcfunction") {
            s.push_str(std::str::from_utf8(bytes).unwrap());
            s.push('\n');
        }
    }
    s
}

/// The keeper's cast entry every quest of a variant carries.
fn cast() -> Value {
    json!({ "npc/keeper": { "at": "anchor/keeper-stand", "dialogue": "dlg/greeting",
                            "doing": "keeping the gate" } })
}

/// The hello-world dialogue, with the completing option naming `objective`.
fn dialogue_completing(objective: &str) -> Value {
    json!({
        "campaign_id": NS, "stage": "dialogue",
        "content": { "dialogues": [{
            "npc": "npc/keeper", "root": "dlg/greeting",
            "nodes": [{
                "id": "dlg/greeting",
                "text": "Halt, traveler. This keep is mine to guard, and the door stays shut.",
                "options": [{
                    "label": "Open the door, please.",
                    "effects": [{ "type": "complete-objective", "objective": objective }]
                }]
            }]
        }] }
    })
}

// ---------------------------------------------------------------------------
// Markers and announcements
// ---------------------------------------------------------------------------

/// One quest: talk to the keeper, press a thing at the exit (an `interact` with
/// no `prop`), then stand at the keeper's post (a `reach-anchor`). `guidance` is
/// the campaign block; `press` and `stand` are extra fields on the two objectives.
fn guided_quests(guidance: Option<Value>, press: Value, stand: Value) -> Value {
    let mut press_obj = json!({
        "type": "interact", "id": "obj/press", "anchor": "anchor/exit",
        "title": "Press the plate", "after": ["obj/talk"]
    });
    for (k, v) in press.as_object().unwrap() {
        press_obj[k] = v.clone();
    }
    let mut stand_obj = json!({
        "type": "reach-anchor", "id": "obj/stand", "anchor": "anchor/keeper-stand",
        "radius": 2, "title": "Stand with the Keeper", "after": ["obj/press"]
    });
    for (k, v) in stand.as_object().unwrap() {
        stand_obj[k] = v.clone();
    }
    let mut content = json!({
        "quests": [{
            "id": "quest/open-the-door",
            "trigger": { "type": "campaign-start" },
            "objectives": [
                { "type": "talk-to", "id": "obj/talk", "npc": "npc/keeper" },
                press_obj,
                stand_obj
            ],
            "on_objective_complete": {
                "obj/talk": [{ "type": "open-gate", "anchor": "anchor/door" }]
            },
            "on_complete": [{ "type": "campaign-complete" }],
            "cast": cast()
        }]
    });
    if let Some(g) = guidance {
        content["guidance"] = g;
    }
    json!({ "campaign_id": NS, "stage": "quests", "content": content })
}

/// [`guided_quests`] with no press: the talk, then the stand. A test that puts
/// its own thing at the exit cell uses this, so the press does not stand on it.
fn unpressed_quests() -> Value {
    let mut q = guided_quests(None, json!({}), json!({}));
    let objs = q["content"]["quests"][0]["objectives"]
        .as_array_mut()
        .unwrap();
    objs.remove(1);
    objs[1]["after"] = json!(["obj/talk"]);
    q
}

fn guided(name: &str, guidance: Option<Value>, press: Value, stand: Value) -> BuildOutput {
    guided_with(name, guidance, press, stand, exit_cell_filled())
}

fn guided_with(
    name: &str,
    guidance: Option<Value>,
    press: Value,
    stand: Value,
    extra: Value,
) -> BuildOutput {
    build_dir(&variant_with(
        name,
        guided_quests(guidance, press, stand),
        dialogue_completing("obj/talk"),
        extra,
    ))
}

/// No objective summons a marker (spec-0104 §7.6): a prop-less `interact`
/// keeps its hitbox over the authored block and nothing glows beside it; a
/// `reach-anchor` places nothing and has no activation function.
#[test]
fn no_objective_summons_a_marker() {
    let out = guided("no-marker", None, json!({}), json!({}));
    let all = all_functions(&out);
    for item in ["minecraft:lantern", "minecraft:end_rod"] {
        assert!(
            !all.lines()
                .any(|l| l.contains("summon minecraft:item_display") && l.contains(item)),
            "no {item} display for an objective: {all}"
        );
    }
    assert!(
        all.contains("summon minecraft:interaction"),
        "the hitbox: {all}"
    );
    assert!(
        fn_body(&out, "activate_o_stand").is_none(),
        "a reach places nothing"
    );
}

/// An announcement is the objective's to hide and the campaign's to default:
/// the announce function, its once-flag and its tick line exist for exactly
/// the announced objectives; the completion line for every titled one
/// (spec-0137 §3); and the bot's completion marker is broadcast either way.
#[test]
fn an_announcement_follows_the_objective_and_then_the_campaign() {
    let out = guided("announce-default", None, json!({}), json!({}));
    assert!(fn_body(&out, "announce_o_press").is_some());
    assert!(fn_body(&out, "announce_o_stand").is_some());
    let setup = fn_body(&out, "setup").unwrap();
    assert!(
        setup.contains("dw.ann_press") && setup.contains("dw.ann_stand"),
        "{setup}"
    );
    let complete = fn_body(&out, "complete_o_press").unwrap();
    assert!(complete.contains("ui.objective.complete"), "{complete}");

    let out = guided(
        "announce-press-hidden",
        None,
        json!({ "announcement": "hidden" }),
        json!({}),
    );
    assert!(
        fn_body(&out, "announce_o_press").is_none(),
        "no announce function"
    );
    assert!(
        fn_body(&out, "announce_o_stand").is_some(),
        "the other is unchanged"
    );
    let setup = fn_body(&out, "setup").unwrap();
    assert!(!setup.contains("dw.ann_press"), "no once-flag: {setup}");
    let tick = fn_body(&out, "tick").unwrap();
    assert!(!tick.contains("announce_o_press"), "no tick line: {tick}");
    // spec-0137 §3: a hidden task is hidden only before it starts — its
    // completion is told as any titled objective's is.
    let complete = fn_body(&out, "complete_o_press").unwrap();
    assert!(
        complete.contains("ui.objective.complete"),
        "the completion is told: {complete}"
    );
    assert!(
        complete.contains("[dw:complete"),
        "the bot's marker stays: {complete}"
    );

    let out = guided(
        "announce-campaign-hidden",
        Some(json!({ "announcements": "hidden" })),
        json!({}),
        json!({ "announcement": "shown" }),
    );
    assert!(
        fn_body(&out, "announce_o_press").is_none(),
        "quiet by default"
    );
    assert!(
        fn_body(&out, "announce_o_stand").is_some(),
        "`announcement: shown` wins"
    );
}

// ---------------------------------------------------------------------------
// A pressable thing is a real block (spec-0117 §3a — DW1059)
// ---------------------------------------------------------------------------

/// The validation diagnostics of a materialised variant.
fn validate_dir(dir: &Path) -> Vec<delvewright_dsl::Diagnostic> {
    let (_, campaign) = load(dir);
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    common::validation_diagnostics(
        &campaign,
        &delvec::compiler::registry::FullItemRegistry::v1_21_11(),
        &prefabs,
        &delvec::compiler::registry::FullEntityRegistry::v1_21_11(),
    )
}

/// An interact with no prop asks the party to press a thing nothing names; it
/// is refused where it is written, naming the field.
#[test]
fn an_interact_with_no_block_is_dw1059() {
    let mut q = guided_quests(None, json!({}), json!({}));
    q["content"]["quests"][0]["objectives"][1]
        .as_object_mut()
        .unwrap()
        .remove("prop");
    let dir = variant("unmarked-on-air", q, dialogue_completing("obj/talk"));
    let d = validate_dir(&dir);
    let hit = d
        .iter()
        .find(|d| d.code == "DW1059")
        .unwrap_or_else(|| panic!("an interact with no prop is refused: {d:#?}"));
    assert!(hit.path.ends_with("/objectives/1/prop"), "{}", hit.path);
    assert!(hit.message.contains("obj/press"), "{}", hit.message);
}

/// A button prop is the whole body: the block is placed at `setup_finish`, no
/// box is summoned, vanilla's `default_block_use` at the cell is the
/// advancement, the generated PackTest grants it, and the critical path hands
/// the bot the block. A lamp is a block vanilla reports no use of: it is placed
/// and a box fitted over it stands from the start.
#[test]
fn a_prop_vanilla_reports_binds_the_interact_to_the_blocks_own_use() {
    let button = "minecraft:stone_button[face=floor,facing=north]";
    let out = guided(
        "lever-prop",
        None,
        json!({ "prop": { "block": button } }),
        json!({}),
    );
    let setup = fn_body(&out, "setup_finish").expect("setup_finish");
    assert!(
        setup.contains("setblock") && setup.contains(button),
        "{setup}"
    );
    assert!(
        !all_functions(&out).contains("\"dw_i_press\""),
        "no box for a block vanilla reports the use of"
    );
    let adv = out
        .get(&format!("datapack/data/{NS}/advancement/i_press.json"))
        .map(|b| std::str::from_utf8(b).unwrap().to_string())
        .expect("the interact's advancement");
    assert!(adv.contains("minecraft:default_block_use"), "{adv}");
    assert!(
        adv.contains("minecraft:stone_button") && adv.contains("location_check"),
        "{adv}"
    );
    // Format 23 (spec-0150 §5): the step hands the bot a use on the block's
    // own cell — the cell `setup_finish` places the button in — on a face.
    let path: serde_json::Value =
        serde_json::from_slice(out.get("critical-path.json").unwrap()).unwrap();
    let press = path["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| common::id_of(s) == Some("obj/press"))
        .unwrap_or_else(|| panic!("the step hands the bot the block: {path:#}"));
    let uses = common::inputs_of(press, "use-block");
    assert_eq!(uses.len(), 1, "the step hands the bot the block: {press:#}");
    let cell = &uses[0]["target"]["cell"];
    let at = format!("setblock {} {} {} {button}", cell[0], cell[1], cell[2]);
    assert!(
        setup.contains(&at),
        "the use is on the button's cell: {at}\n{setup}"
    );
    assert!(uses[0]["face"].is_string(), "{press:#}");
    let test = out
        .iter()
        .find(|(p, _)| p.ends_with("/test/verb_interact.mcfunction"))
        .map(|(_, b)| std::str::from_utf8(b).unwrap().to_string())
        .expect("the generated interact PackTest");
    assert!(
        test.contains("advancement grant") && test.contains("i_press"),
        "the PackTest drives the real advancement: {test}"
    );

    let out = guided(
        "lamp-prop",
        None,
        json!({ "prop": { "block": "minecraft:redstone_lamp" } }),
        json!({}),
    );
    let setup = fn_body(&out, "setup_finish").unwrap();
    assert!(
        setup.contains("minecraft:redstone_lamp") && setup.contains("\"dw_i_press\""),
        "a lamp is placed and the box is fitted over it from the start: {setup}"
    );
    let adv = std::str::from_utf8(
        out.get(&format!("datapack/data/{NS}/advancement/i_press.json"))
            .unwrap(),
    )
    .unwrap();
    assert!(adv.contains("player_interacted_with_entity"), "{adv}");
}

/// A `use` trigger with a bell prop: the bell is placed at setup, no hitbox is
/// summoned for it, the tick does not poll it, and its `press_` advancement is
/// the bell's own ring. The same trigger with no prop is DW1059.
#[test]
fn a_use_trigger_with_a_bell_prop_is_the_bell() {
    let with_prop = |prop: Option<Value>| {
        let mut q = unpressed_quests();
        let mut t = json!({
            "id": "trigger/the-bell", "at": "anchor/exit", "on": { "on": "use" },
            "effects": [{ "type": "set-flag", "flag": "flag/rung" }]
        });
        if let Some(p) = prop {
            t["prop"] = p;
        }
        q["content"]["triggers"] = json!([t]);
        q
    };
    let out = build_dir(&variant(
        "trigger-bell",
        with_prop(Some(
            json!({ "block": "minecraft:bell[attachment=floor,facing=north]" }),
        )),
        dialogue_completing("obj/talk"),
    ));
    let all = all_functions(&out);
    assert!(
        all.contains("setblock") && all.contains("minecraft:bell[attachment=floor,facing=north]"),
        "{all}"
    );
    assert!(
        !all.contains("dw_trig_the_bell\""),
        "no hitbox wears the trigger's tag: {all}"
    );
    let tick = fn_body(&out, "tick").unwrap();
    assert!(
        !tick.contains("trig_the_bell"),
        "the tick polls no record for it: {tick}"
    );
    let adv = std::str::from_utf8(
        out.get(&format!(
            "datapack/data/{NS}/advancement/press_the_bell.json"
        ))
        .expect("the trigger's press advancement"),
    )
    .unwrap();
    assert!(
        adv.contains("minecraft:default_block_use") && adv.contains("minecraft:bell"),
        "{adv}"
    );
    assert!(
        fn_body(&out, "press_the_bell").is_some(),
        "its dispatch function exists"
    );

    // The bell behind a flag gate: the press dispatch spells the gate the way
    // the tick does, as a well-formed `execute … if score … run function` the
    // emitter's command-tree check admits (a block-bound press was the first
    // dispatch ever to carry a gate, and its spelling had never been emitted).
    let mut gated = with_prop(Some(
        json!({ "block": "minecraft:bell[attachment=floor,facing=north]" }),
    ));
    gated["content"]["triggers"][0]["requires_flags"] = json!(["flag/rung"]);
    gated["content"]["triggers"][0]["once"] = json!(true);
    let out = build_dir(&variant(
        "trigger-bell-gated",
        gated,
        dialogue_completing("obj/talk"),
    ));
    let press = fn_body(&out, "press_the_bell").expect("the gated dispatch");
    assert!(
        press.contains("execute unless score #trig_the_bell dw.sys matches 1 if score #party dw.f_rung matches 1 run function"),
        "{press}"
    );

    // The same bell struck instead of rung: vanilla reports no left-click on a
    // block, so the bell is placed and the hitbox is fitted over it.
    let mut struck = with_prop(Some(
        json!({ "block": "minecraft:bell[attachment=floor,facing=north]" }),
    ));
    struck["content"]["triggers"][0]["on"] = json!({ "on": "strike" });
    let out = build_dir(&variant(
        "trigger-bell-struck",
        struck,
        dialogue_completing("obj/talk"),
    ));
    let all = all_functions(&out);
    assert!(
        all.contains("minecraft:bell[attachment=floor,facing=north]")
            && all.contains("dw_trig_the_bell\""),
        "the struck bell is placed and its hitbox stands over it: {all}"
    );

    // The same trigger with no prop, alone on the exit's open air: nothing
    // visible stands there.
    let on_air = with_prop(None);
    let dir = variant("trigger-on-air", on_air, dialogue_completing("obj/talk"));
    let d = validate_dir(&dir);
    assert!(
        d.iter()
            .any(|d| d.code == "DW1059" && d.message.contains("trigger/the-bell")),
        "a use trigger with no prop is refused: {d:#?}"
    );
}

// ---------------------------------------------------------------------------
// The button obeys the objective's gate (spec-0093 §6.3)
// ---------------------------------------------------------------------------

/// The island's muster/surf structure: a `talk-to` whose completion spawns the
/// wave, the `kill` on that wave, and a `talk-to` that ends the delve, gated
/// `after` the kill and on the flag the kill sets. Both buttons sit in the
/// keeper's one node from the first tick.
fn beach_quests(wave: Value, extra_roots: Value) -> Value {
    let mut content = json!({
        "quests": [{
            "id": "quest/open-the-door",
            "trigger": { "type": "campaign-start" },
            "objectives": [
                { "type": "talk-to", "id": "obj/muster", "npc": "npc/keeper" },
                { "type": "kill", "id": "obj/surf", "wave": "wave/surf", "after": ["obj/muster"] },
                { "type": "talk-to", "id": "obj/climb-out", "npc": "npc/keeper",
                  "after": ["obj/surf"], "requires_flags": ["flag/ashore"] }
            ],
            "on_objective_complete": {
                "obj/muster": [
                    { "type": "open-gate", "anchor": "anchor/door" },
                    { "type": "spawn-wave", "wave": "wave/surf" }
                ],
                "obj/surf": [{ "type": "set-flag", "flag": "flag/ashore" }]
            },
            "on_complete": [{ "type": "campaign-complete" }],
            "cast": cast()
        }],
        "waves": [wave]
    });
    for (k, v) in extra_roots.as_object().unwrap() {
        content[k] = v.clone();
    }
    json!({ "campaign_id": NS, "stage": "quests", "content": content })
}

/// hello-world's cast with the keeper watching: the second talk comes after the
/// fight at the exit, so the party walks back to the keeper from the south, behind
/// a stand that faces north (`DW1025`).
fn keeper_watching() -> Value {
    let mut npcs: Value = serde_json::from_str(
        &std::fs::read_to_string(common::hello_world_dir().join("npcs.json")).unwrap(),
    )
    .unwrap();
    npcs["content"]["npcs"][0]["watch"] = json!({ "who": "nearest", "within": 4 });
    json!({ "npcs": npcs })
}

fn beach_dialogue() -> Value {
    json!({
        "campaign_id": NS, "stage": "dialogue",
        "content": { "dialogues": [{
            "npc": "npc/keeper", "root": "dlg/greeting",
            "nodes": [{
                "id": "dlg/greeting",
                "text": "Twelve of us on this beach, Captain, and I do not like that smoke.",
                "options": [
                    { "label": "We climb.",
                      "effects": [{ "type": "complete-objective", "objective": "obj/muster" }] },
                    { "label": "Lead on.",
                      "effects": [{ "type": "complete-objective", "objective": "obj/climb-out" }] }
                ]
            }]
        }] }
    })
}

fn surf(follow_range: Option<f64>) -> Value {
    let mut mob = json!({ "entity": "minecraft:zombie", "count": 3 });
    if let Some(r) = follow_range {
        mob["attributes"] = json!({ "follow_range": r });
    }
    json!({ "id": "wave/surf", "anchor": "anchor/exit", "mobs": [mob] })
}

/// **The emission invariant that retired the skip rule** (ledger row `isl-55`): the
/// availability bit and the click handler of the button that completes
/// `obj/climb-out` both carry the objective's whole pending guard — `obj/surf`
/// complete and `flag/ashore` set — so "Lead on." is not on screen beside "We
/// climb." from the first tick, and a press before its turn completes nothing.
/// The generated `dialogue_mask` PackTest breaks each of those terms on its own.
#[test]
fn the_completing_button_carries_its_objectives_pending_guard() {
    let out = build_dir(&variant_with(
        "beach-button",
        beach_quests(surf(None), json!({})),
        beach_dialogue(),
        keeper_watching(),
    ));
    let dmask = fn_body(&out, "dmask_keeper_greeting").expect("the node is display-gated");
    let lead_on = dmask
        .lines()
        .find(|l| l.ends_with("run scoreboard players add @s dw.dmask 2"))
        .unwrap_or_else(|| panic!("bit 1 is `Lead on.`: {dmask}"));
    assert!(
        lead_on.contains("if score #party dw.o_surf matches 1"),
        "the `after` term: {lead_on}"
    );
    assert!(
        lead_on.contains("if score #party dw.f_ashore matches 1"),
        "the flag term: {lead_on}"
    );
    assert!(
        lead_on.contains("if score #party dw.qa_open_the_door matches 1")
            && lead_on.contains("unless score #party dw.o_climb_out matches 1"),
        "the quest-active and not-yet-done terms stay: {lead_on}"
    );
    let we_climb = dmask
        .lines()
        .find(|l| l.ends_with("run scoreboard players add @s dw.dmask 1"))
        .unwrap();
    assert!(
        !we_climb.contains("dw.o_surf") && !we_climb.contains("dw.f_ashore"),
        "`We climb.` carries only its own objective's guard: {we_climb}"
    );
    // The click handler is guarded the same way.
    let click = out
        .iter()
        .filter(|(p, _)| p.starts_with(&format!("datapack/data/{NS}/function/dlg_keeper_")))
        .map(|(_, b)| std::str::from_utf8(b).unwrap())
        .find(|b| b.contains("complete_o_climb_out"))
        .expect("the click handler for `Lead on.`");
    let line = click
        .lines()
        .find(|l| l.contains("complete_o_climb_out"))
        .unwrap();
    assert!(
        line.contains("if score #party dw.o_surf matches 1")
            && line.contains("if score #party dw.f_ashore matches 1"),
        "the click completes under the pending guard: {line}"
    );
    // The generated PackTest drives each term and asserts the bit gone.
    let mask_test = out
        .iter()
        .filter(|(p, _)| p.starts_with("packtest-datapack/") && p.ends_with(".mcfunction"))
        .map(|(_, b)| std::str::from_utf8(b).unwrap())
        .find(|b| b.contains("dmask_keeper_greeting") && b.contains("dw.o_surf 0"))
        .expect("a mask template breaks the `after` term");
    assert!(
        mask_test.contains("scoreboard players set #party dw.f_ashore 0"),
        "and the flag term: {mask_test}"
    );
}

/// spec-0093's button guard beside the one trigger-guard authority, in one
/// build: the keeper's `Lead on.` completes under its objective's
/// `pending_guard`, and a presser `use` trigger gated on the same flag answers
/// through `trigger_poll_guards`. The two gates are different rules (an
/// objective's turn, a trigger's arming) with one authority each; both lines
/// are single-spaced and the build's command-tree check walks them.
#[test]
fn the_button_guard_and_a_gated_press_answer_each_read_their_one_authority() {
    let out = build_dir(&variant_with(
        "beach-button-and-press",
        beach_quests(
            surf(None),
            json!({ "triggers": [{
                "id": "trigger/bell",
                "at": "anchor/exit",
                "on": { "on": "use" },
                // A lamp: a visible object vanilla reports no use of, so the
                // press is the click box fitted over it, the presser path this
                // pair is about.
                "prop": { "block": "minecraft:redstone_lamp" },
                "audience": "presser",
                "requires_flags": ["flag/ashore"],
                "effects": [{ "type": "narrate", "text": "The bell answers you alone.", "audience": "actor" }]
            }] }),
        ),
        beach_dialogue(),
        keeper_watching(),
    ));
    let press =
        fn_body(&out, "press_bell").expect("a presser trigger answers through its press function");
    assert!(
        press.lines().any(|l| l
            == format!(
                "execute unless score #trig_bell dw.sys matches 1 if score #party dw.f_ashore \
                 matches 1 run function {NS}:trig_bell"
            )),
        "the press answer reads the trigger's gate from the one authority: {press}"
    );
    let click = out
        .iter()
        .filter(|(p, _)| p.starts_with(&format!("datapack/data/{NS}/function/dlg_keeper_")))
        .map(|(_, b)| std::str::from_utf8(b).unwrap())
        .find(|b| b.contains("complete_o_climb_out"))
        .expect("the click handler for `Lead on.`");
    let line = click
        .lines()
        .find(|l| l.contains("complete_o_climb_out"))
        .unwrap();
    assert!(
        line.contains("if score #party dw.o_surf matches 1")
            && line.contains("if score #party dw.f_ashore matches 1")
            && !line.contains("  "),
        "the click completes under the pending guard, single-spaced: {line}"
    );
}

// ---------------------------------------------------------------------------
// DW0863 — a fight the party cannot find (spec-0093 §5, widened by spec-0104 §4)
// ---------------------------------------------------------------------------

/// The plan of a beach variant, judged by `DW0863` over an empty world — every
/// line clear, so what these tests move is the reach and the lines. The kill is
/// announced — titled, here with no hint unless a test gives it one — because
/// an unannounced objective, a hidden task, is owed nothing (spec-0137 §3).
fn signposts(name: &str, mut quests: Value) -> (promise::ActBinding, Result<(), String>) {
    let kill = &mut quests["content"]["quests"][0]["objectives"][1];
    if kill.get("title").is_none() {
        kill["title"] = json!("Clear the surf");
    }
    let dir = variant(name, quests, beach_dialogue());
    let (_, campaign) = load(&dir);
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let plan = Plan::build(&campaign, &prefabs).expect("plan builds");
    let world = delvec::compiler::nav::World::from_solid_cells(Default::default());
    let (b, v) = promise::check_acts_found(
        &plan,
        &world,
        &delvec::compiler::acts::walks(&plan, &Default::default()),
    );
    let v = match v.first() {
        None => Ok(()),
        Some(f) => Err(format!("{}: {}", f.code, f.message)),
    };
    (b, v)
}

/// An announced kill with no hint whose wave arrives where the act is — the keeper's post is
/// four blocks from the exit, inside the default reach — is found by the party
/// and raises nothing; the same wave with a two-block reach is not, and the
/// refusal names the site, the distance and the reach it was held to.
#[test]
fn a_fight_is_found_by_the_party_when_it_arrives_within_reach_of_the_act() {
    let (b, v) = signposts("found", beach_quests(surf(None), json!({})));
    assert!(v.is_ok(), "{v:?}");
    assert_eq!((b.announced, b.kills_in_reach, b.refused), (0, 1, 0));

    let (b, v) = signposts("out-of-reach", beach_quests(surf(Some(2.0)), json!({})));
    let msg = v.expect_err("a wave out of reach of its act is DW0863");
    assert!(msg.starts_with("DW0863"), "{msg}");
    assert!(msg.contains("4.0 blocks away"), "the distance: {msg}");
    assert!(msg.contains("reach of 2 blocks"), "the reach: {msg}");
    assert!(msg.contains("obj/muster"), "the firing site: {msg}");
    assert_eq!((b.announced, b.kills_in_reach, b.refused), (0, 0, 1));
}

/// **Criterion 10 for `DW0863`** (`tasks-findable`, spec-0151 §7): the
/// announced fight whose wave follows two blocks, four from the act, through
/// `delvec build` — refused with the intent declared, a row of the craft
/// report without it, the player trees equal.
#[test]
fn dw0863_a_fight_out_of_reach_both_ways() {
    let mut q = beach_quests(surf(Some(2.0)), json!({}));
    q["content"]["quests"][0]["objectives"][1]["title"] = json!("Clear the surf");
    let dir = variant("bothways-dw0863", q, beach_dialogue());
    let n = common::outcome::outcome_by_kind(
        &dir,
        &common::prefabs_dir(),
        "tasks-findable",
        "DW0863",
        &Path::new(env!("CARGO_TARGET_TMPDIR")).join("outcome-dw0863"),
    );
    println!("DW0863 outcome: {n} player file(s) compared");
}

/// The announced arm: a title and a hint make the same out-of-reach fight
/// findable; hide the announcement — on the objective or by the campaign — and
/// it is a hidden task, owed nothing (spec-0137 §3): its hint is on its page
/// once it has started, and nothing is refused.
#[test]
fn an_announced_fight_is_found_by_its_lines_and_a_hidden_one_is_owed_nothing() {
    let announced = |extra: Value, guidance: Option<Value>| {
        let mut q = beach_quests(surf(Some(2.0)), json!({}));
        let kill = &mut q["content"]["quests"][0]["objectives"][1];
        kill["title"] = json!("Hold the surf");
        kill["hint"] = json!("They come out of the water at the gate.");
        for (k, v) in extra.as_object().unwrap() {
            kill[k] = v.clone();
        }
        if let Some(g) = guidance {
            q["content"]["guidance"] = g;
        }
        q
    };
    let (b, v) = signposts("announced", announced(json!({}), None));
    assert!(v.is_ok(), "{v:?}");
    assert_eq!((b.announced, b.kills_in_reach), (1, 0));

    let (b, v) = signposts(
        "announced-hidden",
        announced(json!({ "announcement": "hidden" }), None),
    );
    assert!(v.is_ok(), "a hidden task is owed nothing: {v:?}");
    assert_eq!(
        (b.announced, b.hidden_hinted, b.refused),
        (0, 1, 0),
        "{}",
        b.line()
    );

    let (b, v) = signposts(
        "announced-campaign-hidden",
        announced(json!({}), Some(json!({ "announcements": "hidden" }))),
    );
    assert!(v.is_ok(), "the campaign default hides it too: {v:?}");
    assert_eq!(
        (b.announced, b.hidden_hinted, b.refused),
        (0, 1, 0),
        "{}",
        b.line()
    );
}

/// A root that places the party nowhere — the campaign's `on_death` — cannot
/// find the party for the fight, and the refusal says so by name.
#[test]
fn a_wave_fired_from_a_placeless_root_is_not_found_by_the_party() {
    let (b, v) = signposts(
        "placeless",
        beach_quests(
            surf(None),
            json!({ "on_death": [{ "type": "spawn-wave", "wave": "wave/surf" }] }),
        ),
    );
    let msg = v.expect_err("a death-fired wave places the party nowhere");
    assert!(msg.contains("places the party nowhere"), "{msg}");
    assert!(msg.contains("/content/on_death"), "{msg}");
    assert_eq!(b.refused, 1);
}

/// spec-0093 meets the plate's `step` trigger: a wave a stepped plate fires is
/// placed where the plate is — the act is a body on the plate's cell, so the
/// party stands there when the wave arrives — and is found by the party
/// within reach; in a single-area campaign the trigger's wave is the area's
/// (`DW0310`), so the plan builds.
#[test]
fn a_wave_a_stepped_plate_fires_is_found_where_the_plate_is() {
    let mut q = beach_quests(
        surf(None),
        json!({ "triggers": [{
            "id": "trigger/doormat",
            "at": "anchor/exit",
            "on": { "on": "step" },
            "effects": [{ "type": "spawn-wave", "wave": "wave/surf" }]
        }] }),
    );
    // The plate is the wave's only root.
    let muster = &mut q["content"]["quests"][0]["on_objective_complete"]["obj/muster"];
    muster
        .as_array_mut()
        .unwrap()
        .retain(|e| e["type"] != "spawn-wave");
    let (b, v) = signposts("stepped", q);
    assert!(v.is_ok(), "{v:?}");
    assert_eq!(
        (b.kills_in_reach, b.refused),
        (1, 0),
        "one site, the plate, placed and within reach"
    );
}

// ---------------------------------------------------------------------------
// DW0315 — a trigger-set checkpoint is rooted where the trigger is reachable
// ---------------------------------------------------------------------------

/// The v0.6 checkpoints showcase with one more trigger: approaching the shrine
/// sets the checkpoint there. The checkpoint records its trigger on the plan,
/// and the build — with the no-stranding proof rooted at the earliest
/// configuration that reaches the shrine, not at the entry — is green.
#[test]
fn a_checkpoint_set_by_an_approach_trigger_builds_and_names_its_trigger() {
    let base = common::compiler_fixtures_dir().join("v06-checkpoints");
    let mut quests: Value =
        serde_json::from_str(&std::fs::read_to_string(base.join("quests.json")).unwrap()).unwrap();
    quests["content"]["triggers"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id": "trigger/shrine-rest",
            "at": "anchor/objective",
            "on": { "on": "approach", "range": 3 },
            "effects": [{
                "type": "set-checkpoint", "anchor": "anchor/objective",
                "happening": { "verb": "gains", "text": "The shrine keeps them." }
            }]
        }));
    let dst = std::env::temp_dir().join(format!(
        "dw-quiet-trigger-checkpoint-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dst);
    common::materialize_from(&base, &json!({ "documents": { "quests": quests } }), &dst);
    common::copy_dir_all(&base.join("skins"), &dst.join("skins"));
    let (loaded, campaign) = load(&dst);
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let plan = Plan::build(&campaign, &prefabs).expect("plan builds");
    let cp = plan
        .checkpoints
        .iter()
        .find(|c| c.trigger.as_deref() == Some("trigger/shrine-rest"))
        .expect("the trigger's checkpoint is on the plan and names its trigger");
    assert_eq!(
        cp.fire_step, 0,
        "the plan keeps the entry; the proof re-roots it"
    );
    let mut structures: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for area in &plan.areas {
        for piece in &area.pieces {
            for t in &piece.templates {
                let bytes = std::fs::read(common::prefabs_dir().join(&t.structure_file)).unwrap();
                structures.insert(t.structure_file.clone(), bytes);
            }
        }
    }
    let mut skins: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for npc in &campaign.npcs.content.npcs {
        if let Some(skin) = &npc.skin {
            let png = std::fs::read(dst.join("skins").join(format!("{}.png", skin.texture_id)))
                .expect("skin png present");
            skins.insert(skin.texture_id.clone(), png);
        }
    }
    emit::build(
        &plan,
        &loaded.inputs,
        &structures,
        &CommandTree::v1_21_11(),
        &prefabs,
        None,
        &skins,
    )
    .unwrap_or_else(|e| panic!("a trigger-set checkpoint at the shrine builds: {e:?}"));
}

/// spec-0093 §6.5's block-bound press meets spec-0095's stand-ins: a bell rung
/// with `use` plays a cutscene that shows the party. The bell's press stays
/// vanilla's `default_block_use` (a player's act, which a stand-in cannot
/// make); the stand-ins are placed from the players in play and are fixtures
/// no box reaches; and the build's self-checks — the observer census
/// (`DW0926`), the fixture census (`DW0545`), the stand-in lifetime (`DW0971`)
/// and the command tree — all pass over the one datapack.
#[test]
fn a_bell_that_plays_a_cutscene_is_rung_by_a_player_and_shows_the_party() {
    let mut q = unpressed_quests();
    q["content"]["triggers"] = json!([{
        "id": "trigger/the-bell", "at": "anchor/exit", "on": { "on": "use" },
        "prop": { "block": "minecraft:bell[attachment=floor,facing=north]" },
        "effects": [{
            "type": "cutscene", "subject": "landscape", "seconds": 2,
            "path": [ { "anchor": "anchor/exit", "offset": [-2, 2, 0] },
                      { "anchor": "anchor/exit", "offset": [2, 2, 0] } ]
        }]
    }]);
    let out = build_dir(&variant(
        "bell-cutscene-standin",
        q,
        dialogue_completing("obj/talk"),
    ));
    let adv = std::str::from_utf8(
        out.get(&format!(
            "datapack/data/{NS}/advancement/press_the_bell.json"
        ))
        .expect("the bell's press advancement"),
    )
    .unwrap();
    assert!(
        adv.contains("minecraft:default_block_use")
            && !adv.contains("player_interacted_with_entity"),
        "{adv}"
    );
    let standin = fn_body(&out, "cs_standin").expect("the cutscene shows the party");
    assert!(standin.contains("\"dw_fixture\""), "{standin}");
    let census = delvec::compiler::observer::census(&out);
    assert!(census.unguarded.is_empty(), "{:?}", census.unguarded);
    delvec::compiler::affordance::check_fixtures(&out).expect("DW0545 holds");
}

/// A trigger's `prop` is placed by `setup_finish`, so it stands in the world the
/// server builds at load, and the world the engine writes for a camera
/// ([`delvec::compiler::view::beat::picture_base`]) must hold it too — or every
/// showcase frame shows air where the game shows the bell (`DW0955`). Judged
/// over every top-level `setblock` `setup_finish` emits, not over the prop alone:
/// a block the datapack places at load and the model does not lay is the class.
#[test]
fn every_block_setup_places_stands_in_the_picture_base() {
    let mut q = unpressed_quests();
    q["content"]["triggers"] = json!([{
        "id": "trigger/the-bell", "at": "anchor/exit", "on": { "on": "use" },
        "prop": { "block": "minecraft:bell[attachment=floor,facing=north]" },
        "effects": [{ "type": "set-flag", "flag": "flag/rung" }]
    }]);
    let dir = variant("picture-base-props", q, dialogue_completing("obj/talk"));
    let out = build_dir(&dir);
    let setup = fn_body(&out, "setup_finish").expect("setup_finish");

    let (_, campaign) = load(&dir);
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
    let assembled = delvec::compiler::assembled::assemble(&plan, &structures);
    let relight = delvec::compiler::light::relight_over(&plan, &assembled);
    let base = delvec::compiler::view::beat::picture_base(&plan, &assembled, &relight.placements);

    let mut judged = 0;
    for line in setup.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        let ["setblock", x, y, z, block] = w[..] else {
            continue;
        };
        let cell = [x.parse().unwrap(), y.parse().unwrap(), z.parse().unwrap()];
        let held = base.get(&cell).map(|b| b.as_str());
        assert_eq!(
            held,
            Some(delvec::compiler::blockstate::BlockState::new(block).as_str()),
            "setup_finish places {block} at {cell:?}; the written world holds {held:?}"
        );
        judged += 1;
    }
    assert!(
        setup.contains("minecraft:bell[attachment=floor,facing=north]"),
        "the prop is placed at setup: {setup}"
    );
    assert!(judged >= 1, "setblocks judged: {judged}\n{setup}");
}
