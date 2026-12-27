//! **Footing the critical path stands on must come from a firing the party cannot
//! skip.**
//!
//! `hello-room`'s only doorway stands on the floor cells `[3,64,6]..[5,64,6]`; take
//! them away and the two halves of the room are separated by open void. The campaign
//! below takes them away on a beat the party is *forced* through (the keeper's
//! `on_objective_complete` bundle clears the box) and lays one cell of them back from
//! a **trap payload** — a bundle nobody is forced to spring.
//!
//! The completability model registers a fill from an optional root because a fill is
//! conservative *for passage*: assuming a wall is there can only make the proof
//! harder. It is not conservative for **footing**, and that is the asymmetry these
//! tests pin: the same solid block that walls a doorway also floors the cell above
//! it, so an unforced fill was being leaned on to carry the forced path.
//!
//! The party that never opens the trapped chest walks to the doorway and finds void.

use crate::common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildOutput};
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::PrefabRegistry;
use delvewright_dsl::{Campaign, DSL_VERSION, RawCampaign, parse_campaign};

fn hw(name: &str) -> String {
    std::fs::read_to_string(common::hello_world_dir().join(name)).unwrap()
}

/// A private copy of the prefab library with two extra `hello-room` point anchors on
/// the floor of the only doorway: `anchor/doorstep` (local `[4,0,6]` → world
/// `[4,64,6]`) and `anchor/plank` (local `[5,0,6]` → world `[5,64,6]`).
///
/// Two anchors because the model keys a runtime write by its **box**, so a clear over
/// `[3,64,6]..[5,64,6]` and a fill over `[5,64,6]` are two independent writes rather
/// than one overwriting the other — which is what lets the fixture state "the forced
/// beat takes the floor, the optional beat puts one cell of it back".
pub(crate) fn prefabs_with_doorway_anchors(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    common::copy_dir_all(&common::prefabs_dir(), &dir);
    let path = dir.join("hello-room.json");
    let mut meta: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    meta["anchors"]["anchor/doorstep"] = serde_json::json!({ "pos": [4, 0, 6] });
    meta["anchors"]["anchor/plank"] = serde_json::json!({ "pos": [5, 0, 6] });
    std::fs::write(&path, serde_json::to_string_pretty(&meta).unwrap()).unwrap();
    dir
}

/// The forced beat: completing `obj/talk` opens the door **and** clears the whole
/// doorway floor out from under it.
pub(crate) const FORCED_CLEAR: &str = r#", { "type": "clear-region",
        "region": { "anchor": "anchor/doorstep", "extent": [1, 0, 0] } }"#;

/// A hello-world `quests` doc with an optional `traps` body and an extra forced
/// effect bundle spliced in.
pub(crate) fn quests_doc(forced_extra: &str, traps: &str) -> String {
    quests_with(forced_extra, traps, "", "")
}

/// [`quests_doc`] with a `triggers` body and what the last objective says
/// besides (`exit_extra`).
fn quests_with(forced_extra: &str, traps: &str, triggers: &str, exit_extra: &str) -> String {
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
             "radius": 2, "after": ["obj/talk"]{exit_extra} }}
        ],
        "on_objective_complete": {{
          "obj/talk": [ {{ "type": "open-gate", "anchor": "anchor/door" }}{forced_extra} ]
        }},
        "on_complete": [ {{ "type": "campaign-complete" }} ]
      }}
    ],
    "traps": [ {traps} ],
    "triggers": [ {triggers} ]
  }}
}}"#
    )
}

/// A `fill-region` of a solid block over `[5,64,6]`, spelled as the body of whichever
/// root the caller is testing.
pub(crate) const PLANK_FILL: &str = r#"{ "type": "fill-region",
        "region": { "anchor": "anchor/plank", "extent": [0, 0, 0] },
        "block": "minecraft:oak_planks" }"#;

pub(crate) fn parse_hw(quests: &str) -> Campaign {
    let raw = RawCampaign {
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
    };
    parse_campaign(&raw).expect("campaign parses")
}

pub(crate) fn try_build(
    c: &Campaign,
    prefab_dir: &Path,
) -> Result<BuildOutput, emit::BuildFailure> {
    let prefabs = PrefabRegistry::load_dir(prefab_dir).unwrap();
    let plan = Plan::build(c, &prefabs).expect("plan builds");
    let structures = common::plan_structures_with_trap_triggers(&plan, prefab_dir);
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

/// The control that gives the fixture its meaning: with the forced clear and **no
/// plank at all**, the doorway has no floor and the delve is refused. Whatever the
/// two tests below conclude, they conclude it about a campaign that is broken without
/// the fill.
#[test]
fn the_forced_clear_alone_strands_the_party() {
    let dir = prefabs_with_doorway_anchors("dw-optional-footing-control");
    let c = parse_hw(&quests_doc(FORCED_CLEAR, ""));
    match try_build(&c, &dir) {
        Err(emit::BuildFailure::Diagnostic { code, .. }) => {
            assert_eq!(
                code, "DW0311",
                "clearing the only doorway floor must be an ordinary unroutable leg"
            );
        }
        other => panic!("a doorway over void must be refused: {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// **The reproduction.** The plank is laid from a `traps[].payload` — a bundle the
/// party may never spring — and it is the only footing the forced leg has.
#[test]
fn optional_footing_on_the_forced_path_is_refused() {
    let dir = prefabs_with_doorway_anchors("dw-optional-footing-trap");
    let traps = format!(
        r#"{{
      "id": "trap/plank-drop",
      "at": "anchor/exit",
      "trigger": "trapped-chest",
      "lethality": "nonlethal",
      "payload": [ {PLANK_FILL} ]
    }}"#
    );
    let c = parse_hw(&quests_doc(FORCED_CLEAR, &traps));
    match try_build(&c, &dir) {
        Err(emit::BuildFailure::Diagnostic { code, message }) => {
            assert_eq!(code, "DW0546", "wrong code: {message}");
            assert!(
                message.contains("trap/plank-drop"),
                "the message must name the beat that lays the footing: {message}"
            );
            assert!(
                message.contains("[5, 64, 6]"),
                "the message must name the box that lays the footing: {message}"
            );
        }
        other => panic!("footing laid from a trap payload may not carry a forced leg: {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The other direction, and the one that makes the fix a fix rather than a second
/// blanket refusal: the **identical** campaign with the plank moved onto the keeper's
/// own forced bundle builds. Same box, same block, same verb, same route — only the
/// root differs, which is the whole claim.
#[test]
fn the_same_plank_from_a_forced_beat_builds() {
    let dir = prefabs_with_doorway_anchors("dw-optional-footing-forced");
    let forced = format!("{FORCED_CLEAR}, {PLANK_FILL}");
    let c = parse_hw(&quests_doc(&forced, ""));
    try_build(&c, &dir).expect("footing laid by a beat the party cannot skip carries the path");
    let _ = std::fs::remove_dir_all(&dir);
}

/// **A trigger's fill floors nothing before the trigger is performed.** The
/// plank is laid by a use on the far side, past the void: assumed standing from
/// load it carried the forced leg to the exit over a cell no command had laid.
#[test]
fn a_plank_a_trigger_lays_carries_no_leg_before_the_press() {
    let dir = prefabs_with_doorway_anchors("dw-optional-footing-trigger-far");
    let triggers = format!(
        r#"{{ "id": "trigger/plank", "on": {{ "on": "use" }},
             "prop": {{ "block": "minecraft:lever[face=floor,facing=north]" }}, "at": "anchor/exit",
             "effects": [ {PLANK_FILL} ] }}"#
    );
    let c = parse_hw(&quests_with(FORCED_CLEAR, "", &triggers, ""));
    match try_build(&c, &dir) {
        Err(emit::BuildFailure::Diagnostic { code, message }) => {
            assert_eq!(code, "DW0546", "wrong code: {message}");
            assert!(message.contains("trigger/plank"), "{message}");
            assert!(message.contains("[5, 64, 6]"), "{message}");
        }
        other => panic!("a plank nobody has laid yet may not carry a leg: {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The other direction: the same plank from a use on the near side, which the
/// path performs in front of the leg that crosses it, floors that leg.
#[test]
fn a_plank_the_path_has_laid_by_a_press_carries_the_next_leg() {
    let dir = prefabs_with_doorway_anchors("dw-optional-footing-trigger-near");
    let triggers = format!(
        r#"{{ "id": "trigger/plank", "on": {{ "on": "use" }},
             "prop": {{ "block": "minecraft:lever[face=floor,facing=north]" }}, "at": "anchor/latch", "requires_flags": ["flag/talked"],
             "effects": [ {PLANK_FILL}, {{ "type": "set-flag", "flag": "flag/laid" }} ] }}"#
    );
    let talked = r#", { "type": "set-flag", "flag": "flag/talked" }"#;
    let c = parse_hw(&quests_with(
        &format!("{FORCED_CLEAR}{talked}"),
        "",
        &triggers,
        r#", "requires_flags": ["flag/laid"]"#,
    ));
    try_build(&c, &dir).expect("a plank laid by a press the path has made is floor");
    let _ = std::fs::remove_dir_all(&dir);
}
