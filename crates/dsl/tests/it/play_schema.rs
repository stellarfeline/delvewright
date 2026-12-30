//! **The play in the exported schema** (spec-0147 §1, §2.1; acceptance 2):
//! the stage-5 schema exports `plays[]` with exactly the fields of a play,
//! and a step of exactly the fourteen kinds with exactly the fields each
//! takes — read off the one table (`STEP_KINDS`) the refusal `DW1160` reads
//! too — and a document holding a step of every kind is accepted by the
//! schema and read back by the parser unchanged.

use crate::common;

use std::collections::BTreeSet;

use delvewright_dsl::{STEP_KINDS, Stage, StepKind, stage_schema};
use serde_json::{Value, json};

fn defs() -> serde_json::Map<String, Value> {
    stage_schema(Stage::Quests)["$defs"]
        .as_object()
        .expect("the stage schema has $defs")
        .clone()
}

fn keys(v: &Value) -> BTreeSet<String> {
    v.as_object()
        .map(|o| o.keys().cloned().collect())
        .unwrap_or_default()
}

#[test]
fn the_schema_exports_a_play_with_exactly_its_fields() {
    let defs = defs();
    let play = defs.get("Play").expect("the schema exports `Play`");
    let props = keys(&play["properties"]);
    let want: BTreeSet<String> = ["id", "given", "steps", "then", "within", "note"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert_eq!(props, want, "a play's fields are §1's");
    let required: BTreeSet<String> = play["required"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        required,
        ["id", "steps", "then", "within"]
            .iter()
            .map(|s| s.to_string())
            .collect()
    );
    assert!(
        play["properties"]["given"]
            .to_string()
            .contains("#/$defs/Guard"),
        "`given` is the one gate, the `Guard` an effect's `when` carries: {}",
        play["properties"]["given"]
    );
    let quests = &stage_schema(Stage::Quests)["$defs"];
    let content = quests
        .as_object()
        .unwrap()
        .values()
        .find(|d| d["properties"].get("plays").is_some())
        .expect("a stage-5 content object holds `plays`");
    assert!(
        content["properties"]["plays"]
            .to_string()
            .contains("#/$defs/Play")
    );
}

#[test]
fn the_schema_exports_a_step_of_exactly_the_fourteen_kinds() {
    let defs = defs();
    let step = defs.get("PlayStep").expect("the schema exports `PlayStep`");
    let arms = step["oneOf"]
        .as_array()
        .expect("a step is one of its kinds");
    assert_eq!(arms.len(), 14, "fourteen kinds");
    let common_keys: BTreeSet<&str> = ["do", "granted", "yields", "note"].into_iter().collect();
    for (arm, (kind, tag, fields)) in arms.iter().zip(STEP_KINDS.iter()) {
        assert_eq!(arm["properties"]["do"]["const"], json!(tag));
        assert_eq!(arm["additionalProperties"], json!(false), "{tag}");
        let own: BTreeSet<String> = keys(&arm["properties"])
            .into_iter()
            .filter(|k| !common_keys.contains(k.as_str()))
            .collect();
        let want: BTreeSet<String> = fields.iter().map(|f| f.key.to_string()).collect();
        assert_eq!(own, want, "`{tag}` takes exactly its fields");
        assert_eq!(
            arm["properties"].get("granted").is_some(),
            kind.may_be_granted(),
            "`{tag}`: `granted` where a result can be applied"
        );
        assert_eq!(
            arm["properties"].get("yields").is_some(),
            kind.is_act(),
            "`{tag}`: `yields` on an act"
        );
    }
    println!(
        "step kinds exported: {} of {}",
        arms.len(),
        StepKind::ALL.len()
    );
}

/// One step of every kind, as an author writes it.
fn every_kind() -> Value {
    json!([
        {"do": "go", "to": "area/keep", "granted": true},
        {"do": "look", "at": "npc/keeper"},
        {"do": "hold", "item": "minecraft:stick"},
        {"do": "use-item", "item": "minecraft:bow", "for": 20},
        {"do": "use-block", "at": "anchor/door", "with": "minecraft:stick"},
        {"do": "use-body", "body": "npc/keeper", "with": "minecraft:water_bucket",
         "granted": true, "yields": {"item": "minecraft:axolotl_bucket", "count": 1}},
        {"do": "strike-body", "body": "wave/eels", "with": "minecraft:iron_sword"},
        {"do": "mount", "vehicle": "vehicle/raft"},
        {"do": "dismount"},
        {"do": "sneak", "held": true},
        {"do": "jump"},
        {"do": "drop", "item": "minecraft:stick", "all": true},
        {"do": "wait", "ticks": 10, "note": "the bell settles"},
        {"do": "answer", "confirm": "confirm/the-bell", "says": "no"},
    ])
}

fn quests_with(steps: Value) -> Value {
    let mut q: Value = serde_json::from_str(&common::read_valid("quests.json")).unwrap();
    q["content"]["plays"] = json!([{
        "id": "play/every-input",
        "given": {"requires_flags": ["flag/talked"]},
        "steps": steps,
        "then": {"condition": "condition/raced"},
        "within": 20,
    }]);
    q
}

#[test]
fn a_step_of_every_kind_is_accepted_and_read_back() {
    let q = quests_with(every_kind());
    let schema = stage_schema(Stage::Quests);
    let validator = jsonschema::validator_for(&schema).expect("compile schema");
    if let Err(e) = validator.validate(&q) {
        panic!("a step of every kind is refused by the schema: {e}");
    }
    let content: delvewright_dsl::QuestsContent =
        serde_json::from_value(q["content"].clone()).expect("the parser reads it");
    let steps = &content.plays[0].steps;
    assert_eq!(
        steps.iter().map(|s| s.kind).collect::<Vec<_>>(),
        StepKind::ALL.to_vec()
    );
    let back = serde_json::to_value(&content.plays[0].steps).unwrap();
    assert_eq!(back, every_kind(), "a step is written back as it was read");
}

/// The schema states each kind with exactly its fields, so a field another
/// kind takes is refused there; the parser reads it, for `DW1160` to name.
#[test]
fn a_field_of_another_kind_is_refused_by_the_schema_and_read_by_the_parser() {
    let q = quests_with(json!([{"do": "go", "to": "area/keep", "with": "minecraft:stick"}]));
    let schema = stage_schema(Stage::Quests);
    let validator = jsonschema::validator_for(&schema).expect("compile schema");
    assert!(
        validator.validate(&q).is_err(),
        "`with` on a `go` is refused"
    );
    let content: Result<delvewright_dsl::QuestsContent, _> =
        serde_json::from_value(q["content"].clone());
    assert!(content.is_ok(), "the parser reads it: {content:?}");
    let q = quests_with(json!([{"do": "go", "to": "area/keep", "colour": "red"}]));
    let content: Result<delvewright_dsl::QuestsContent, _> =
        serde_json::from_value(q["content"].clone());
    assert!(content.is_err(), "a field no kind takes is the parser's");
}

/// **A strike on a block is no kind** (spec-0147 §2.3): an adventure-mode
/// player's blow on a block reaches no block's answer, so the alphabet has no
/// step for it, and a step that states one is refused by the schema and by
/// the parser as any unknown kind is.
#[test]
fn a_strike_on_a_block_is_no_kind() {
    let q = quests_with(json!([{"do": "strike-block", "at": "anchor/door"}]));
    let schema = stage_schema(Stage::Quests);
    let validator = jsonschema::validator_for(&schema).expect("compile schema");
    assert!(
        validator.validate(&q).is_err(),
        "`strike-block` is refused by the schema"
    );
    let content: Result<delvewright_dsl::QuestsContent, _> =
        serde_json::from_value(q["content"].clone());
    let e = content.expect_err("`strike-block` is refused by the parser");
    println!("parser: {e}");
    assert!(e.to_string().contains("strike-block"), "{e}");
}
