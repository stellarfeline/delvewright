//! **A repeatable press the path needs twice is made twice**: what a press
//! gives is read in the state of the step it is made in front of, so a line
//! whose gate opens between two steps brings the same trigger back, with a
//! place of its own, and a flag the first press gave brings no second.
//!
//! hello-room with a cord on the wall over `[2,2,5]`: pulled by day it is
//! tried, pulled at night it is pulled, and the knock at the door between the
//! two makes it night.

use crate::common;
use crate::optional_footing::{parse_hw, prefabs_with_doorway_anchors, try_build};

use delvec::compiler::emit::BuildFailure;
use delvewright_dsl::DSL_VERSION;
use serde_json::{Value, json};

/// The exported steps of the campaign: `night` is what the knock at the door
/// plays, `last` the flag the way out waits on.
fn steps(name: &str, night: Value, last: &str) -> Result<Vec<Value>, BuildFailure> {
    built(name, night, last, |_| {})
}

/// [`steps`] with `edit` applied to the quests' content.
fn built(
    name: &str,
    night: Value,
    last: &str,
    edit: impl FnOnce(&mut Value),
) -> Result<Vec<Value>, BuildFailure> {
    let dir = prefabs_with_doorway_anchors(&format!("dw-press-again-{name}"));
    let meta = dir.join("hello-room.json");
    let mut m: Value = serde_json::from_slice(&std::fs::read(&meta).unwrap()).unwrap();
    m["anchors"]["anchor/cord"] = json!({"pos": [2, 2, 5]});
    m["anchors"]["anchor/fence"] = json!({"pos": [4, 1, 3]});
    std::fs::write(&meta, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    let mut knock = vec![json!({"type": "set-flag", "flag": "flag/night"})];
    knock.extend(night.as_array().unwrap().iter().cloned());
    let mut q = json!({
        "dsl_version": DSL_VERSION, "campaign_id": "hello-world", "stage": "quests",
        "content": {
            "quests": [{
                "id": "quest/open-the-door", "trigger": {"type": "campaign-start"},
                "objectives": [
                    {"type": "talk-to", "id": "obj/talk", "npc": "npc/keeper"},
                    {"type": "reach-anchor", "id": "obj/knock", "anchor": "anchor/door-knock",
                     "radius": 1, "after": ["obj/talk"], "requires_flags": ["flag/tried"]},
                    {"type": "reach-anchor", "id": "obj/exit", "anchor": "anchor/exit",
                     "radius": 2, "after": ["obj/knock"], "requires_flags": [last]}
                ],
                "on_objective_complete": {
                    "obj/talk": [{"type": "open-gate", "anchor": "anchor/door"}],
                    "obj/knock": knock
                },
                "on_complete": [{"type": "campaign-complete"}]
            }],
            "triggers": [{
                "id": "trigger/cord", "on": {"on": "use"}, "at": "anchor/cord", "once": false,
                "prop": {"block": "minecraft:lever[face=wall,facing=north]"},
                "effects": [
                    {"type": "set-flag", "flag": "flag/tried"},
                    {"type": "set-flag", "flag": "flag/pulled",
                     "when": {"requires_flags": ["flag/night"]}}
                ]
            }]
        }
    });
    edit(&mut q["content"]);
    let out = try_build(&parse_hw(&q.to_string()), &dir);
    let _ = std::fs::remove_dir_all(&dir);
    out.map(|t| {
        let p: Value = serde_json::from_slice(&t["critical-path.json"]).unwrap();
        p["steps"].as_array().unwrap().clone()
    })
}

/// Where each step stands on the path, by its id.
fn at(steps: &[Value], id: &str) -> Vec<usize> {
    steps
        .iter()
        .enumerate()
        .filter(|(_, s)| common::id_of(s) == Some(id))
        .map(|(i, _)| i)
        .collect()
}

/// The inputs of a step, by kind.
fn inputs(s: &Value) -> Vec<&str> {
    s["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["do"].as_str().unwrap())
        .collect()
}

/// The cord is pulled in front of the knock, which waits on the try, and again
/// in front of the way out, which waits on what only a pull at night gives;
/// each press walks to its own stance.
#[test]
fn a_press_that_gives_more_later_is_made_again_in_front_of_the_step_that_waits() {
    let s = steps("twice", json!([]), "flag/pulled").expect("builds");
    let cord = at(&s, "trigger/cord");
    let (knock, exit) = (at(&s, "obj/knock")[0], at(&s, "obj/exit")[0]);
    assert_eq!(cord.len(), 2, "{s:#?}");
    assert!(
        cord[0] < knock && knock < cord[1] && cord[1] < exit,
        "{cord:?}"
    );
    for i in cord {
        assert!(inputs(&s[i]).contains(&"go"), "{:#}", s[i]);
        assert!(inputs(&s[i]).contains(&"use-block"), "{:#}", s[i]);
    }
}

/// What the first press gave for good is owed by nobody again.
#[test]
fn a_flag_the_first_press_gave_brings_no_second_press() {
    let s = steps("once", json!([]), "flag/tried").expect("builds");
    assert_eq!(at(&s, "trigger/cord").len(), 1, "{s:#?}");
}

/// A flag that waits on a count of the pulls is paid by as many pulls in front
/// of the step that reads it, and the pull at night is still its own.
#[test]
fn a_flag_behind_a_count_of_presses_is_paid_where_it_is_read() {
    let s = built("counted", json!([]), "flag/pulled", |c| {
        c["state"] = json!([{"id": "state/pulls", "scope": "party", "initial": 0,
                             "note": "pulls made"}]);
        // The keeper lets the party at the cord, so the first pull stands in
        // front of the very step that reads its flag.
        c["triggers"][0]["requires_flags"] = json!(["flag/talked"]);
        c["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap()
            .push(json!({"type": "set-flag", "flag": "flag/talked"}));
        let e = c["triggers"][0]["effects"].as_array_mut().unwrap();
        e[0]["when"] = json!({"requires_state":
            [{"state": "state/pulls", "op": "at-least", "value": 2}]});
        e.insert(
            0,
            json!({"type": "add-state", "state": "state/pulls", "amount": 1}),
        );
    })
    .expect("builds");
    let cord = at(&s, "trigger/cord");
    let knock = at(&s, "obj/knock")[0];
    assert_eq!(cord.iter().filter(|i| **i < knock).count(), 2, "{cord:?}");
    assert_eq!(cord.iter().filter(|i| **i > knock).count(), 1, "{cord:?}");
}

/// Night fences the party in beside the door, in reach of the cord and off
/// every walk to the first pull's stance: the second pull is made from where
/// the party stands, with no walk.
#[test]
fn a_press_in_reach_from_where_the_party_was_left_needs_no_walk() {
    let fence = json!([{"type": "fill-region",
        "region": {"anchor": "anchor/fence", "extent": [0, 0, 2]},
        "block": "minecraft:oak_fence[north=true,south=true]"}]);
    // An actor declared between the two and summoned by nobody stands nowhere.
    let s = built("held", fence, "flag/pulled", |c| {
        c["actors"] = json!([{"id": "actor/nobody", "entity": "minecraft:zombie",
                              "anchor": "anchor/latch", "offset": [1, 0, 0]}]);
    })
    .expect("builds");
    let cord = at(&s, "trigger/cord");
    assert_eq!(cord.len(), 2, "{s:#?}");
    assert!(!inputs(&s[cord[1]]).contains(&"go"), "{:#}", s[cord[1]]);
    assert!(
        inputs(&s[cord[1]]).contains(&"use-block"),
        "{:#}",
        s[cord[1]]
    );
}

/// Night shuts the party in where it stands: a clear of its own cell, and six
/// ticks later an iron trapdoor laid open there, a plate at the side of the
/// cell the body stands beside. It is no block to stand on, so the second pull
/// is made from the cell itself, with no walk over the top.
#[test]
fn a_press_beside_an_open_iron_trapdoor_is_made_from_the_cell_it_stands_in() {
    let own = json!({"anchor": "anchor/door-knock", "extent": [0, 0, 0]});
    let shut = json!([
        {"type": "fill-region", "region": {"anchor": "anchor/fence", "extent": [0, 0, 2]},
         "block": "minecraft:oak_fence[north=true,south=true]"},
        {"type": "clear-region", "region": own},
        {"type": "sequence", "steps": [{"at_ticks": 6, "effects": [
            {"type": "fill-region", "region": own,
             "block": "minecraft:iron_trapdoor[facing=east,half=bottom,open=true]"}]}]}
    ]);
    let s = steps("plate", shut, "flag/pulled").expect("builds");
    let cord = at(&s, "trigger/cord");
    assert_eq!(cord.len(), 2, "{s:#?}");
    assert!(!inputs(&s[cord[1]]).contains(&"go"), "{:#}", s[cord[1]]);
}

/// The same with the cord walled off from the party's eye: a press nobody can
/// make from there stays refused.
#[test]
fn a_press_out_of_reach_from_where_the_party_was_left_is_refused() {
    let wall = json!([{"type": "fill-region",
        "region": {"anchor": "anchor/fence", "extent": [0, 3, 2]},
        "block": "minecraft:stone"}]);
    match steps("walled", wall, "flag/pulled") {
        Err(BuildFailure::Diagnostic { code, message }) => {
            assert_eq!(code, "DW0311", "{message}");
        }
        Err(e) => panic!("{e:?}"),
        Ok(s) => panic!("a press through a wall was exported: {s:#?}"),
    }
}
