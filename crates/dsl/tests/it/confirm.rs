//! spec-0156 — `confirms[]` and the `confirm` of an act; spec-0157 — the gate
//! of `world.respawn_wait`. What the documents say and what is refused.

use crate::common;

use delvewright_dsl::{ActRef, RawCampaign, check_campaign, confirmed_acts, parse_campaign};
use serde_json::{Value, json};

struct Docs {
    world: Value,
    quests: Value,
    dialogue: Value,
}

fn doc(name: &str) -> Value {
    serde_json::from_str(&common::read_valid(name)).unwrap()
}

/// The hello-world campaign, its door and its exit each asking first.
fn docs() -> Docs {
    let mut quests = doc("quests.json");
    let mut dialogue = doc("dialogue.json");
    quests["content"]["confirms"] = json!([
        {"id": "confirm/the-door", "question": "Have the door opened?", "yes": "Open it",
         "no": "Leave it"},
    ]);
    quests["content"]["quests"][0]["objectives"][1]["confirm"] = json!("confirm/the-door");
    dialogue["content"]["dialogues"][0]["nodes"][0]["options"][1]["confirm"] =
        json!("confirm/the-door");
    Docs {
        world: doc("world.json"),
        quests,
        dialogue,
    }
}

impl Docs {
    fn raw(&self) -> RawCampaign {
        RawCampaign {
            world: self.world.to_string(),
            npcs: common::read_valid("npcs.json"),
            classes: common::read_valid("classes.json"),
            quest_plan: common::read_valid("quest-plan.json"),
            quests: self.quests.to_string(),
            dialogue: self.dialogue.to_string(),
            world_edits: None,
            geometry_brief: None,
            layout_graph: None,
            site_plan: None,
            detail_plan: None,
            design: None,
        }
    }

    /// Every diagnostic, as `(code, path)`.
    fn found(&self) -> Vec<(String, String)> {
        check_campaign(&self.raw())
            .into_iter()
            .map(|d| (d.code.to_string(), d.path))
            .collect()
    }
}

fn one(code: &str, path: &str) -> Vec<(String, String)> {
    vec![(code.to_string(), path.to_string())]
}

#[test]
fn one_confirmation_is_named_by_two_acts_and_validates_clean() {
    let d = docs();
    assert_eq!(d.found(), []);
    let c = parse_campaign(&d.raw()).unwrap();
    assert_eq!(c.quests.content.confirms[0].seconds(), 60, "the default");
    // The acts in their one order: options before objectives.
    let acts: Vec<ActRef> = confirmed_acts(&c).into_iter().map(|a| a.act).collect();
    assert_eq!(
        acts,
        [
            ActRef::Option {
                npc: "npc/keeper".into(),
                node: "dlg/greeting".into(),
                option: 1,
            },
            ActRef::Objective {
                quest: "quest/open-the-door".into(),
                id: "obj/exit".into(),
            },
        ]
    );
}

#[test]
fn a_confirmation_declared_wrongly_is_dw1198() {
    for (field, value) in [
        ("question", json!("  ")),
        ("yes", json!("")),
        ("no", json!("Open it")),
        ("seconds", json!(9)),
        ("seconds", json!(301)),
    ] {
        let mut d = docs();
        d.quests["content"]["confirms"][0][field] = value.clone();
        assert_eq!(
            d.found(),
            one("DW1198", &format!("/content/confirms/0/{field}")),
            "{field} {value}"
        );
    }
    for ok in [10, 300] {
        let mut d = docs();
        d.quests["content"]["confirms"][0]["seconds"] = json!(ok);
        assert_eq!(d.found(), [], "{ok}");
    }
}

#[test]
fn a_confirmation_no_act_names_is_dw1198() {
    let mut d = docs();
    d.quests["content"]["confirms"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id": "confirm/idle", "question": "?", "yes": "a", "no": "b"}));
    assert_eq!(d.found(), one("DW1198", "/content/confirms/1"));
}

#[test]
fn an_act_that_names_no_declared_confirmation_is_dw0112() {
    let mut d = docs();
    d.quests["content"]["quests"][0]["objectives"][1]["confirm"] = json!("confirm/the-gate");
    let found = d.found();
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, "DW0112");
}

/// Every arm of what cannot wait: an option that opens a page, a wipe, and an
/// act with nothing to do.
#[test]
fn an_act_that_cannot_wait_is_dw1199() {
    let option = "/content/dialogues/0/nodes/0/options/1";
    let mut d = docs();
    d.dialogue["content"]["dialogues"][0]["nodes"][0]["options"][1]["next"] = json!("dlg/lore");
    assert!(
        d.found()
            .contains(&("DW1199".to_string(), format!("{option}/confirm"))),
        "{:?}",
        d.found()
    );

    let mut d = docs();
    d.dialogue["content"]["dialogues"][0]["nodes"][0]["options"][0] =
        json!({"label": "Nothing.", "confirm": "confirm/the-door"});
    assert!(
        d.found()
            .iter()
            .any(|(c, p)| c == "DW1199" && p == "/content/dialogues/0/nodes/0/options/0/confirm"),
        "{:?}",
        d.found()
    );

    for (on, effects, refused) in [
        (json!({"on": "wipe"}), json!([NARRATE.clone()]), true),
        (json!({"on": "use"}), json!([]), true),
        (json!({"on": "use"}), json!([NARRATE.clone()]), false),
    ] {
        let mut d = docs();
        let mut t = json!({
            "id": "trigger/ring", "on": on, "effects": effects, "confirm": "confirm/the-door",
        });
        if t["on"]["on"] == "use" {
            t["at"] = json!("anchor/keeper-stand");
        }
        d.quests["content"]["triggers"] = json!([t]);
        assert_eq!(
            d.found()
                .iter()
                .any(|(c, p)| c == "DW1199" && p == "/content/triggers/0/confirm"),
            refused,
            "{t}: {:?}",
            d.found()
        );
    }
}

static NARRATE: std::sync::LazyLock<Value> =
    std::sync::LazyLock::new(|| json!({"type": "narrate", "text": "It rings.", "style": "chat"}));

#[test]
fn a_respawn_wait_takes_the_gate_other_surfaces_take() {
    let wait = |when: Option<Value>| {
        let mut d = docs();
        d.world["content"]["respawn_wait"] = json!({"seconds": 20});
        d.quests["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap()
            .push(json!({"type": "set-checkpoint", "anchor": "anchor/keeper-stand"}));
        if let Some(w) = when {
            d.world["content"]["respawn_wait"]["when"] = w;
        }
        d.found()
    };
    assert_eq!(wait(None), []);
    // An empty gate says nothing (`DW0925`), as on every other surface.
    assert_eq!(
        wait(Some(json!({}))),
        one("DW0925", "/content/respawn_wait/when")
    );
    // Its terms are walked as any gate's are: a datum nothing declares.
    let unset = wait(Some(
        json!({"requires_state": [{"state": "state/night", "op": "at-least", "value": 1}]}),
    ));
    assert_eq!(unset.len(), 1, "{unset:?}");
    assert!(
        unset[0].1.starts_with("/content/respawn_wait/when"),
        "{unset:?}"
    );
}
