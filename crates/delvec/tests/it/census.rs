//! spec-0134 §1 — a datum counts bodies in a box, and a trigger fires when one
//! enters. Proven on the souls-bonfire fixture: `state/sheep-home` counts the
//! `wave/ambush` sheep in a box at the wave's own anchor; `trigger/sheep-in`,
//! a `when` over the datum (spec-0145 §5.3), fires when the first one is
//! counted; the shrine's approach is gated on two.
//!
//! What the document tier refuses is `DW1088` in its two shapes; what the
//! emitter writes is the `census_tick` store line and the `when` edge on the
//! tick; what the nav proof asks (`DW1089`) is `nav::counted`'s unit tests over
//! a fenced pen.

use crate::common;

use std::collections::BTreeMap;

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildOutput};
use delvec::compiler::load::load_campaign_dir;
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::PrefabRegistry;
use delvewright_dsl::{Diagnostic, RawCampaign, validate_campaign};
use serde_json::{Value, json};

const NS: &str = "souls-bonfire";

fn fixture() -> std::path::PathBuf {
    common::compiler_fixtures_dir().join("souls-bonfire")
}

fn read(name: &str) -> String {
    std::fs::read_to_string(fixture().join(name)).unwrap()
}

/// The fixture's quests with the census, its trigger and its gate, then
/// `mutate`.
fn quests(mutate: impl FnOnce(&mut Value)) -> Value {
    let mut q: Value = serde_json::from_str(&read("quests.json")).unwrap();
    let c = &mut q["content"];
    c["state"] = json!([{
        "id": "state/sheep-home", "scope": "party",
        "counts": {"region": {"anchor": "anchor/wave", "extent": [2, 1, 2]},
                   "of": {"wave": "wave/ambush"}}
    }]);
    let on = common::census_when(&mut q["content"], "state/sheep-home");
    let c = &mut q["content"];
    c["triggers"].as_array_mut().unwrap().push(json!({
        "id": "trigger/sheep-in",
        "on": on,
        "effects": [
            {"type": "narrate", "text": "Something woolly is home.", "style": "chat"}
        ]
    }));
    c["triggers"][0]["requires_state"] =
        json!([{"state": "state/sheep-home", "op": "at-least", "value": 2}]);
    mutate(&mut q);
    q
}

fn campaign(q: &Value) -> delvewright_dsl::Campaign {
    common::parse_raw(&RawCampaign {
        world: read("world.json"),
        npcs: read("npcs.json"),
        classes: read("classes.json"),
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

fn diags(q: &Value) -> Vec<Diagnostic> {
    validate_campaign(&campaign(q))
}

fn codes(d: &[Diagnostic], code: &str) -> Vec<String> {
    d.iter()
        .filter(|x| x.code == code)
        .map(|x| x.path.clone())
        .collect()
}

fn build(c: &delvewright_dsl::Campaign) -> BuildOutput {
    let loaded = load_campaign_dir(&fixture()).unwrap();
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let plan = Plan::build(c, &prefabs).expect("plan builds");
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
        &loaded.inputs,
        &structures,
        &CommandTree::v1_21_11(),
        &prefabs,
        None,
        &BTreeMap::new(),
    )
    .expect("emission succeeds")
}

fn function(out: &BuildOutput, name: &str) -> Option<String> {
    out.get(&format!("datapack/data/{NS}/function/{name}.mcfunction"))
        .map(|b| String::from_utf8(b.clone()).unwrap())
}

#[test]
fn a_census_and_its_trigger_validate() {
    let d = diags(&quests(|_| {}));
    assert!(codes(&d, "DW1088").is_empty(), "{d:#?}");
    assert!(codes(&d, "DW0502").is_empty(), "the gate reads it: {d:#?}");
    assert!(
        codes(&d, "DW0501").is_empty(),
        "the census writes it: {d:#?}"
    );
}

/// The perturbation the spec names: an author's write of the counted datum.
#[test]
fn an_authors_write_of_a_counted_datum_is_dw1088() {
    let q = quests(|q| {
        q["content"]["triggers"][0]["effects"]
            .as_array_mut()
            .unwrap()
            .push(json!({"type": "add-state", "state": "state/sheep-home", "amount": 1}));
    });
    assert_eq!(
        codes(&diags(&q), "DW1088"),
        vec!["/content/triggers/0/effects/1/state"]
    );
}

#[test]
fn a_player_scoped_census_is_dw1088() {
    let q = quests(|q| q["content"]["state"][0]["scope"] = json!("player"));
    assert_eq!(codes(&diags(&q), "DW1088"), vec!["/content/state/0/scope"]);
}

#[test]
fn a_census_of_an_undeclared_wave_is_dw0112() {
    let q = quests(|q| {
        q["content"]["state"][0]["counts"]["of"] = json!({"wave": "wave/nobody"});
    });
    assert_eq!(
        codes(&diags(&q), "DW0112"),
        vec!["/content/state/0/counts/of/wave"]
    );
}

#[test]
fn the_census_tick_writes_the_count_and_offers_the_edge() {
    let out = build(&campaign(&quests(|_| {})));
    let tick = function(&out, "census_tick").expect("a census emits its tick");
    let lines: Vec<&str> = tick.lines().collect();
    let store = lines[0];
    assert!(
        store.starts_with(
            "execute store result score #party dw.s_sheep_home if entity @e[tag=dw_wave_ambush,x="
        ) && store.ends_with(",tag=!dw_fixture]"),
        "{tick}"
    );
    // The box: the wave anchor ± [2, 1, 2] — dx = dz = 4, dy = 2.
    assert!(store.contains(",dx=4,") && store.contains(",dy=2,") && store.contains(",dz=4,"));
    // The census tick writes the counts and dispatches nothing.
    assert!(!tick.contains("sheep_in"), "{tick}");
    assert_eq!(
        *lines.last().unwrap(),
        "schedule function souls-bonfire:census_tick 10t replace"
    );
    // The edge (spec-0145 §5.3): on the main tick, after the condition tick —
    // whether the condition's lowered term holds now, the latch down while it
    // does not, the fire when it holds and the latch is down.
    let main = function(&out, "tick").expect("the tick");
    let at = |needle: &str| {
        main.lines()
            .position(|l| l == needle)
            .unwrap_or_else(|| panic!("no `{needle}` in the tick:\n{main}"))
    };
    let now = at("scoreboard players set #whn_sheep_in dw.sys 0");
    let holds = at(
        "execute if score #party dw.s_sheep_home matches 1.. run scoreboard players set \
         #whn_sheep_in dw.sys 1",
    );
    let down = at(
        "execute if score #whn_sheep_in dw.sys matches 0 run scoreboard players set #wh_sheep_in \
         dw.sys 0",
    );
    // `once` (the default) guards the edge with the trigger's own sentinel.
    let fire = at(
        "execute unless score #trig_sheep_in dw.sys matches 1 unless score #wh_sheep_in dw.sys \
         matches 1 if score #whn_sheep_in dw.sys matches 1 run function \
         souls-bonfire:when_sheep_in",
    );
    assert!(now < holds && holds < down && down < fire, "{main}");
    let dispatch = function(&out, "when_sheep_in").expect("the dispatch");
    assert_eq!(
        dispatch.lines().collect::<Vec<_>>(),
        vec![
            "scoreboard players set #wh_sheep_in dw.sys 1",
            "function souls-bonfire:trig_sheep_in"
        ]
    );
    // Started once, in setup.
    let all: String = out
        .iter()
        .filter(|(k, _)| k.ends_with(".mcfunction"))
        .map(|(_, v)| String::from_utf8_lossy(v).to_string())
        .collect();
    assert_eq!(
        all.matches("schedule function souls-bonfire:census_tick 10t replace")
            .count(),
        2,
        "once in setup, once in the tick itself"
    );
    // A gate on the datum reads it as any datum's.
    assert!(
        all.contains("if score #party dw.s_sheep_home matches 2.."),
        "the shrine's gate"
    );
}

#[test]
fn a_repeatable_census_trigger_re_arms_at_zero_and_has_no_once_guard() {
    let q = quests(|q| {
        let t = q["content"]["triggers"].as_array_mut().unwrap();
        t.last_mut().unwrap()["once"] = json!(false);
    });
    let tick = function(&build(&campaign(&q)), "tick").unwrap();
    assert!(!tick.contains("#trig_sheep_in"), "{tick}");
    assert!(tick.contains(
        "execute if score #whn_sheep_in dw.sys matches 0 run scoreboard players set #wh_sheep_in \
         dw.sys 0"
    ));
    assert!(tick.contains("execute unless score #wh_sheep_in dw.sys matches 1 if score"));
}

#[test]
fn no_census_emits_no_tick() {
    let loaded = load_campaign_dir(&fixture()).unwrap();
    let c = common::parse_raw(&loaded.raw).unwrap();
    let out = build(&c);
    assert!(function(&out, "census_tick").is_none());
    let all: String = out
        .values()
        .map(|v| String::from_utf8_lossy(v).to_string())
        .collect();
    assert!(!all.contains("census_tick"));
}

/// **A census gate on the path is answered by the census its step performs**
/// (`DW0879`). `obj/shrine`, on the critical path, waits on two sheep home.
/// Nothing on the path writes the datum — the engine does, from the bodies in
/// the box, and the step's census puts the two there — so the state-gate walk
/// reads the term as the census answers it (`StateCompare::census_bodies`,
/// the row the manifest hands the harness), never against the path's writes.
/// Red before: the walk read the datum's declared `initial` and refused the
/// gate as one the path had never written.
#[test]
fn a_census_gate_on_the_path_is_answered_by_its_census() {
    let q = quests(|q| {
        let trial = q["content"]["quests"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|x| x["id"] == "quest/trial")
            .unwrap();
        let shrine = trial["objectives"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|o| o["id"] == "obj/shrine")
            .unwrap();
        shrine["requires_state"] =
            json!([{"state": "state/sheep-home", "op": "at-least", "value": 2}]);
    });
    let c = campaign(&q);
    let (d, b) = delvec::compiler::statepath::check(&c);
    assert!(
        d.iter().all(|x| x.code != "DW0879"),
        "a census gate is not judged against the path's writes: {d:#?}"
    );
    // Once per path walked: the critical path and each branch world's own.
    assert!(b.paths >= 1, "{b:?}");
    assert_eq!(
        b.walk.census, b.paths,
        "the shrine's term, answered by its census on every path: {b:?}"
    );
    assert!(b.line().contains(&format!(
        "{} answered by the census its step performs",
        b.paths
    )));
    // The perturbation toward the defect: the same datum without `counts` is a
    // datum nothing writes, and the walk refuses the gate on it.
    let mut plain = q.clone();
    plain["content"]["state"][0]
        .as_object_mut()
        .unwrap()
        .remove("counts");
    let plain_c = campaign(&plain);
    let (d, _) = delvec::compiler::statepath::check(&plain_c);
    assert!(
        d.iter().any(|x| x.code == "DW0879"),
        "an uncounted datum nothing writes is still refused: {d:#?}"
    );
}

/// **A census term on a performed press is answered by its step's census**
/// (spec-0145 §5.3, round 6, declared a loosening of `DW1080`): the shrine's
/// hum, an approach the path performs to pay the flag the shrine reads, waits
/// on two sheep home in its own `requires_state`. No press writes the datum —
/// the engine does, from the bodies in the box, and the step's census row puts
/// them there — so the press drive leaves the term out and the plan builds.
/// The same datum without `counts` is one nothing writes, and the drive
/// refuses the flag behind it: `DW1080`.
#[test]
fn a_census_term_on_a_performed_press_builds_and_an_uncounted_one_is_dw1080() {
    let q = quests(|q| {
        let c = &mut q["content"];
        c["triggers"][0]["effects"]
            .as_array_mut()
            .unwrap()
            .push(json!({"type": "set-flag", "flag": "flag/hummed"}));
        let shrine = c["quests"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .flat_map(|x| x["objectives"].as_array_mut().unwrap().iter_mut())
            .find(|o| o["id"] == "obj/shrine")
            .unwrap();
        shrine["requires_flags"]
            .as_array_mut()
            .unwrap()
            .push(json!("flag/hummed"));
    });
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let counted = campaign(&q);
    if let Err(e) = Plan::build(&counted, &prefabs) {
        panic!("a census term on a performed press: {e:?}");
    }
    let mut plain = q.clone();
    plain["content"]["state"][0]
        .as_object_mut()
        .unwrap()
        .remove("counts");
    let plain_c = campaign(&plain);
    match Plan::build(&plain_c, &prefabs) {
        Err(e) => {
            let said = format!("{e:?}");
            println!("{said}");
            assert!(said.contains("DW1080"), "{said}");
        }
        Ok(_) => panic!("an uncounted datum no press writes is still DW1080"),
    }
}

/// **A `when` on a counted datum carries its census** (spec-0145 §5.2,
/// acceptance 9): the shrine's approach waits on a `when` whose condition is a
/// `story` atom on the census, so the exported step names the census row its
/// term needs — the box and the two bodies — as every gated step does, and it
/// has no place and so no leg.
#[test]
fn a_when_on_a_counted_datum_carries_its_census_row() {
    let q = quests(|q| {
        q["content"]["conditions"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "id": "condition/flock-home", "subject": "party",
                "test": ["if score {{score:state/sheep-home}} matches 2.."]
            }));
        let trial = q["content"]["quests"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|x| x["id"] == "quest/trial")
            .unwrap();
        let objectives = trial["objectives"].as_array_mut().unwrap();
        let at = objectives
            .iter()
            .position(|o| o["id"] == "obj/shrine")
            .unwrap();
        objectives.insert(
            at,
            json!({
                "type": "when", "id": "obj/herd", "after": ["obj/door"],
                "condition": "condition/flock-home",
                "happening": {"text": "the flock is home", "verb": "learns"},
            }),
        );
        objectives[at + 1]["after"] = json!(["obj/herd"]);
    });
    let mut c = campaign(&q);
    delvec::compiler::condition::install(&mut c);
    let d = validate_campaign(&c);
    for code in ["DW0112", "DW1156", "DW1157"] {
        assert!(codes(&d, code).is_empty(), "{code}: {d:#?}");
    }
    let out = build(&c);
    let path: Value = serde_json::from_slice(&out["critical-path.json"]).unwrap();
    let step = path["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["action"] == "perform" && s["of"]["verb"] == "when")
        .unwrap_or_else(|| panic!("no when step: {path:#}"));
    println!("when step: {step}");
    // Format 23 (spec-0150 §5): a `perform` step of the verb; standing
    // nowhere, it makes no input.
    assert_eq!(step["of"]["id"], "obj/herd");
    assert_eq!(
        step["passes"],
        serde_json::json!([{"complete": "obj/herd"}])
    );
    assert!(
        step["steps"].as_array().is_some_and(|i| i.is_empty()),
        "no place, no leg: {step}"
    );
    let census = step["census"]
        .as_array()
        .expect("the step carries its census");
    assert_eq!(census.len(), 1, "{step}");
    assert_eq!(census[0]["state"], "state/sheep-home");
    assert_eq!(census[0]["count"], 2);
}
