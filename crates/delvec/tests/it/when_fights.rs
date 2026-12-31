//! **What a `when` step's condition asks to fall** (spec-0145 §5.2, format 25):
//! the exported step names each wave the condition needs down, the terms the
//! fall is for and the terms the blow waits behind, derived from the
//! condition, from the triggers that write what it reads and from `on_kill`;
//! and the build's `when binding:` line counts what every `when` step gives
//! the bot to do.
//!
//! Every campaign is the hello-world fixture with a wave or two seated by the
//! keeper's beat, a datum counting each, and `obj/down`, a `when` objective
//! between the keeper and the exit, waiting on `condition/c`.

use crate::conditions::{built, cond_campaign};
use crate::content_copy::run;

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// The campaign waiting on `condition/c` of `conditions`, with `triggers`, and
/// `edit` applied last. A datum neither names is not declared.
fn waiting(
    name: &str,
    conditions: Value,
    triggers: Value,
    edit: impl FnOnce(&mut Value),
) -> PathBuf {
    let read = format!("{conditions}{triggers}");
    cond_campaign(&format!("wf-{name}"), conditions, |q| {
        let c = &mut q["content"];
        c["waves"] = json!([
            {"id": "wave/guest", "anchor": "anchor/exit",
             "mobs": [{"entity": "minecraft:husk", "count": 1}]},
            {"id": "wave/rush", "anchor": "anchor/exit",
             "mobs": [{"entity": "minecraft:zombie", "count": 2}]}
        ]);
        let state = c["state"].as_array_mut().unwrap();
        for w in ["guest", "rush"] {
            if !read.contains(&format!("state/up-{w}")) {
                continue;
            }
            state.push(json!({
                "id": format!("state/up-{w}"), "scope": "party",
                "note": "bodies still standing",
                "counts": {"region": {"anchor": "anchor/exit", "extent": [16, 8, 16]},
                           "of": {"wave": format!("wave/{w}")}}
            }));
        }
        if read.contains("state/guest") {
            state.push(json!({"id": "state/guest", "scope": "party", "initial": 0,
                          "note": "0 waits, 1 fighting, 2 down"}));
        }
        let quest = &mut c["quests"][0];
        let talk = quest["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap();
        for w in ["guest", "rush"] {
            talk.push(json!({"type": "spawn-wave", "wave": format!("wave/{w}"),
                "happening": {"text": "they come", "verb": "arrives", "subject": format!("wave/{w}")}}));
        }
        let objectives = quest["objectives"].as_array_mut().unwrap();
        objectives[1]["after"] = json!(["obj/down"]);
        objectives.insert(
            1,
            json!({"id": "obj/down", "type": "when", "condition": "condition/c",
                   "after": ["obj/talk"], "title": "Bring it down", "hint": "It is slow.",
                   "happening": {"text": "it falls", "verb": "survives"}}),
        );
        c["triggers"] = triggers;
        edit(q);
    })
}

/// The exported `when` step of `obj/down`, and the build's `when binding:` line.
fn exported(dir: &Path) -> (Value, String) {
    let t = built(dir);
    let path: Value = serde_json::from_slice(&t["critical-path.json"]).unwrap();
    assert_eq!(
        path["format_version"],
        delvec::compiler::plan::CRITICAL_PATH_FORMAT_VERSION
    );
    let step = path["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| crate::common::id_of(s) == Some("obj/down"))
        .unwrap_or_else(|| panic!("no step waits on obj/down: {path:#}"))
        .clone();
    let again = dir.join("out-line");
    let o = run("build", dir, &["-o", again.to_str().unwrap()]);
    let all = String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr);
    let line = all
        .lines()
        .find(|l| l.contains("when binding"))
        .unwrap_or_else(|| panic!("no when binding line: {all}"))
        .to_string();
    (step, line)
}

/// A term's objective and range, as the export writes it.
fn terms(v: &Value) -> Vec<(String, Value, Value)> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|t| {
            (
                t["objective"].as_str().unwrap().to_string(),
                t["min"].clone(),
                t["max"].clone(),
            )
        })
        .collect()
}

fn at_most(score: &str, n: i32) -> (String, Value, Value) {
    (score.to_string(), Value::Null, json!(n))
}
fn just(score: &str, n: i32) -> (String, Value, Value) {
    (score.to_string(), json!(n), json!(n))
}
fn at_least(score: &str, n: i32) -> (String, Value, Value) {
    (score.to_string(), json!(n), Value::Null)
}

/// **A counted group down to a number**: each wave the condition counts down is
/// one row, settled by its own count; no body is placed for it, and no blow
/// waits on the term beside them, which no body has to stand for.
#[test]
fn a_condition_that_counts_waves_down_asks_each_to_fall() {
    let dir = waiting(
        "counted",
        json!([{"id": "condition/c", "subject": "party", "test": [
            "if score {{score:state/laps}} matches 3",
            "if score {{score:state/up-guest}} matches 0",
            "unless score {{score:state/up-rush}} matches 1.."]}]),
        json!([]),
        |_| {},
    );
    let (step, line) = exported(&dir);
    let fights = step["fights"].as_array().unwrap();
    let got: Vec<&str> = fights.iter().map(|f| f["wave"].as_str().unwrap()).collect();
    assert_eq!(got, ["wave/guest", "wave/rush"], "{step:#}");
    assert_eq!(terms(&fights[0]["settles"]), [just("dw.s_up_guest", 0)]);
    assert_eq!(terms(&fights[1]["settles"]), [at_most("dw.s_up_rush", 0)]);
    for f in fights {
        assert_eq!(f["after"], json!([]), "{step:#}");
    }
    assert_eq!(fights[0]["strike"], "hello-world:wave_strike_guest");
    assert_eq!(fights[0]["census"], "hello-world:wave_census_guest");
    assert!(step.get("census").is_none(), "no body is placed: {step:#}");
    assert!(
        line.contains("1 `when` step(s): 1 fought (2 wave(s))") && line.contains("0 of 1 give"),
        "{line}"
    );
}

/// The guest's two triggers: it is met while it stands, and its fall counts
/// only once it is met.
fn guest(ashore: &[&str]) -> (Value, Value) {
    (
        json!([
            {"id": "condition/c", "subject": "party",
             "test": ["if score {{score:state/guest}} matches 2.."]},
            {"id": "condition/ashore", "subject": "party", "test": ashore},
            {"id": "condition/falls", "subject": "party", "test": [
                "if score {{score:state/guest}} matches 1",
                "if score {{score:state/up-guest}} matches 0"]}
        ]),
        json!([
            {"id": "trigger/ashore", "on": {"on": "when", "condition": "condition/ashore"},
             "effects": [{"type": "set-state", "state": "state/guest", "value": 1}]},
            {"id": "trigger/falls", "on": {"on": "when", "condition": "condition/falls"},
             "effects": [{"type": "set-state", "state": "state/guest", "value": 2}]}
        ]),
    )
}

/// **A state the campaign sets from the fall**: the row is settled by the state
/// the step waits for or by the count, and the blow waits behind the state
/// that is reached only while the body stands. With that state reached by no
/// standing body, nothing is waited behind.
#[test]
fn a_blow_waits_behind_the_state_that_needs_its_body_standing() {
    let (c, t) = guest(&[
        "if score {{score:state/laps}} matches 3",
        "if score {{score:state/up-guest}} matches 1..",
    ]);
    let (step, line) = exported(&waiting("guest", c, t, |_| {}));
    let fights = step["fights"].as_array().unwrap();
    assert_eq!(fights.len(), 1, "{step:#}");
    assert_eq!(fights[0]["wave"], "wave/guest");
    assert_eq!(
        terms(&fights[0]["settles"]),
        [at_least("dw.s_guest", 2), just("dw.s_up_guest", 0)]
    );
    assert_eq!(terms(&fights[0]["after"]), [just("dw.s_guest", 1)]);
    assert!(line.contains("1 fought (1 wave(s))"), "{line}");

    let (c, t) = guest(&["if score {{score:state/laps}} matches 3"]);
    let (step, _) = exported(&waiting("guest-unbound", c, t, |_| {}));
    assert_eq!(step["fights"][0]["after"], json!([]), "{step:#}");

    // Read with none standing, the state is no reason to hold the blow.
    let (c, t) = guest(&["if score {{score:state/up-guest}} matches 0"]);
    let (step, _) = exported(&waiting("guest-fallen", c, t, |_| {}));
    assert_eq!(step["fights"][0]["after"], json!([]), "{step:#}");
}

/// **A line a kill pays** is asked for by the wave whose bodies pay it, and the
/// blow waits for the gate the line pays under.
#[test]
fn a_datum_a_kill_pays_asks_the_wave_to_fall() {
    let dir = waiting(
        "on-kill",
        json!([{"id": "condition/c", "subject": "party",
                "test": ["if score {{score:state/guest}} matches 2.."]}]),
        json!([]),
        |q| {
            q["content"]["waves"][1]["on_kill"] = json!({"effects": [
                {"type": "set-state", "state": "state/guest", "value": 2,
                 "when": {"requires_flags": ["flag/talked"]}}]});
        },
    );
    let (step, _) = exported(&dir);
    let fights = step["fights"].as_array().unwrap();
    assert_eq!(fights.len(), 1, "{step:#}");
    assert_eq!(fights[0]["wave"], "wave/rush");
    assert_eq!(terms(&fights[0]["settles"]), [at_least("dw.s_guest", 2)]);
    assert_eq!(terms(&fights[0]["after"]), [just("dw.f_talked", 1)]);
}

/// **A step with nothing for the bot to do** is counted apart by whether the
/// story meets it on its own.
#[test]
fn a_step_waiting_never_meets_is_named_and_one_it_meets_is_not() {
    let dir = waiting(
        "waited",
        json!([{"id": "condition/c", "subject": "party",
                "test": ["if score {{score:state/laps}} matches 3"]}]),
        json!([]),
        |_| {},
    );
    let (step, line) = exported(&dir);
    assert!(
        step.get("unmet").is_none() && step.get("fights").is_none(),
        "{step:#}"
    );
    assert!(line.contains("1 waited on; 0 of 1 give"), "{line}");
    // A flag an option of the keeper's dialogue raises, and one on the step's
    // own gate.
    let dir = waiting(
        "chosen",
        json!([{"id": "condition/c", "subject": "party",
                "test": ["if score {{score:flag/asked}} matches 1"]}]),
        json!([]),
        |q| {
            q["content"]["quests"][0]["objectives"][1]["requires_flags"] = json!(["flag/talked"]);
        },
    );
    let d = dir.join("dialogue.json");
    let mut doc: Value = serde_json::from_slice(&std::fs::read(&d).unwrap()).unwrap();
    let nodes = doc["content"]["dialogues"][0]["nodes"]
        .as_array_mut()
        .unwrap();
    for o in nodes
        .iter_mut()
        .filter_map(|n| n.get_mut("options")?.as_array_mut())
        .flatten()
    {
        if let Some(e) = o.get_mut("effects").and_then(Value::as_array_mut) {
            e.push(json!({"type": "set-flag", "flag": "flag/asked"}));
        }
    }
    std::fs::write(&d, serde_json::to_vec_pretty(&doc).unwrap()).unwrap();
    let (step, _) = exported(&dir);
    assert!(step.get("unmet").is_none(), "{step:#}");
    // A datum only a blow on the keeper writes, which no step of the path makes.
    let dir = waiting(
        "unmet",
        json!([{"id": "condition/c", "subject": "party",
                "test": ["if score {{score:state/laps}} matches 9"]}]),
        json!([{"id": "trigger/shove", "on": {"on": "strike-npc", "npc": "npc/keeper"},
                "effects": [{"type": "set-state", "state": "state/laps", "value": 9}]}]),
        |_| {},
    );
    let (step, line) = exported(&dir);
    let why = step["unmet"].as_str().unwrap_or_else(|| panic!("{step:#}"));
    assert!(
        why.contains("`state/laps` at 9") && why.contains("only `trigger/shove` writes it"),
        "{why}"
    );
    assert!(
        line.contains("1 of 1 give the bot nothing to do") && line.contains("`obj/down`"),
        "{line}"
    );
}
