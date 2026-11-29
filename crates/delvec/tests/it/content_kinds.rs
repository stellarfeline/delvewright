//! The JSON kinds a campaign's `content/` holds (spec-0144 §3, §6, round 5):
//! each kind ships, each is refused where its JSON does not parse, where a
//! discriminator is outside its registry or a reference names nothing, and
//! where an effect or a reward is a write; an authored enchantment is a value
//! a stack's `enchantments` may name (`DW0433`), and a sword carrying one
//! builds with its effect calling the campaign's own function.
//!
//! Every campaign here is the hello-world fixture with a `content/` added
//! (`content_copy`'s helpers), built and validated by the binary over the
//! pinned test library.

use crate::common;
use crate::content_copy::{build, campaign, content_codes, diags, run, tree};

const SPARK: &str = r##"{
  "anvil_cost": 1,
  "description": {"text": "Spark"},
  "effects": {
    "minecraft:post_attack": [
      {
        "affected": "victim",
        "effect": {
          "effects": [
            {"pitch": 1.2, "sound": "minecraft:block.amethyst_block.chime", "type": "minecraft:play_sound", "volume": 1.0},
            {"function": "{{own:spark_strike}}", "type": "minecraft:run_function"}
          ],
          "type": "minecraft:all_of"
        },
        "enchanted": "attacker"
      }
    ]
  },
  "max_cost": {"base": 1, "per_level_above_first": 0},
  "max_level": 1,
  "min_cost": {"base": 1, "per_level_above_first": 0},
  "slots": ["mainhand"],
  "supported_items": "#{{own:blades}}",
  "weight": 1
}
"##;

const STRIKE: &[u8] = b"scoreboard players add #strikes own.strikes 1\n";
const SETUP: &[u8] = b"scoreboard objectives add own.strikes dummy\n";
const SETUP_ADV: &[u8] =
    br##"{"criteria": {"joined": {"trigger": "minecraft:tick"}}, "rewards": {"function": "{{own:spark_ready}}"}}"##;
const BLADES: &[u8] = br##"{"values": ["minecraft:iron_sword"]}"##;

/// One file of every JSON kind, each valid.
fn every_kind() -> Vec<(&'static str, &'static [u8])> {
    vec![
        ("content/enchantment/spark.json", SPARK.as_bytes()),
        ("content/function/spark_strike.mcfunction", STRIKE),
        ("content/function/spark_ready.mcfunction", SETUP),
        ("content/advancement/spark_ready.json", SETUP_ADV),
        (
            "content/predicate/raining.json",
            br##"{"condition": "minecraft:weather_check", "raining": true}"##,
        ),
        ("content/tags/item/blades.json", BLADES),
        (
            "content/tags/block/stones.json",
            br##"{"values": ["minecraft:stone", "#minecraft:logs"]}"##,
        ),
        (
            "content/tags/entity_type/foes.json",
            br##"{"values": ["minecraft:zombie", "#minecraft:undead"]}"##,
        ),
        (
            "content/tags/enchantment/sparks.json",
            br##"{"values": ["{{own:spark}}", "minecraft:sharpness"]}"##,
        ),
    ]
}

/// The kit sword of the hello-world fixture, carrying `enchantments`.
fn with_sword(dir: &std::path::Path, enchantments: serde_json::Value) {
    common::patch_file(&dir.join("classes.json"), |v| {
        v["content"]["classes"][0]["kit"][0]["enchantments"] = enchantments;
    });
}

/// **Every JSON kind ships, and the sword it makes builds** (spec-0144 §3, §6,
/// §14 item 5): one file of each admitted kind validates clean; the build
/// ships each at `data/<ns>/<kind>/<path>.json` with its `own` names
/// replaced; the kit sword carries the authored enchantment beside a pinned
/// one; the functions the advancement and the enchantment call are counted as
/// called; and the ledger and the binding line state the kinds, the effects
/// judged and the enchantment-effect table's counts.
#[test]
fn every_json_kind_ships_and_the_sword_builds() {
    let dir = campaign("kinds-all", &every_kind());
    with_sword(
        &dir,
        serde_json::json!({"hello-world:spark": 1, "minecraft:sharpness": 1}),
    );
    let o = run("validate", &dir, &[]);
    assert!(
        o.status.success(),
        "{}\n{:#?}",
        String::from_utf8_lossy(&o.stderr),
        diags(&o)
    );
    let out = dir.join("out");
    let r = build(&dir, &out);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stdout));
    let t = tree(&out);
    for (rel, _) in every_kind() {
        let at = format!(
            "datapack/data/hello-world/{}",
            rel.strip_prefix("content/").unwrap()
        );
        let shipped = String::from_utf8(t[&at].clone()).unwrap();
        assert!(!shipped.contains("{{"), "{at}: {shipped}");
    }
    let spark =
        String::from_utf8(t["datapack/data/hello-world/enchantment/spark.json"].clone()).unwrap();
    assert!(spark.contains("\"#hello-world:blades\""), "{spark}");
    assert!(spark.contains("\"hello-world:spark_strike\""), "{spark}");
    let kit_line = t
        .iter()
        .filter(|(k, _)| k.starts_with("datapack/") && k.ends_with(".mcfunction"))
        .filter_map(|(_, v)| String::from_utf8(v.clone()).ok())
        .flat_map(|b| b.lines().map(str::to_string).collect::<Vec<_>>())
        .find(|l| l.contains("\"hello-world:spark\":1"))
        .expect("an emitted line hands the sword with the authored enchantment");
    println!("the sword: {kit_line}");
    assert!(kit_line.contains("\"minecraft:sharpness\":1"), "{kit_line}");
    let ledger: serde_json::Value = serde_json::from_slice(&t["validation/content.json"]).unwrap();
    assert_eq!(ledger["kinds"].as_object().unwrap().len(), 8, "{ledger}");
    assert_eq!(ledger["uncalled"], serde_json::json!([]), "{ledger}");
    assert_eq!(ledger["enchantment_effects"], 4, "{ledger}");
    assert_eq!(
        ledger["tables"]["enchantment_effects"],
        serde_json::json!({"classed": 38, "registries": 97})
    );
    let stderr = String::from_utf8_lossy(&r.stderr);
    let line = stderr
        .lines()
        .find(|l| l.contains("content binding:"))
        .expect("the build prints its content binding");
    println!("{line}");
    assert!(line.contains("9 file(s) of 8 kind(s)"), "{line}");
    assert!(line.contains("0 function(s) nothing calls"), "{line}");
    assert!(line.contains("enchantment effects 38/97"), "{line}");
}

/// **An authored enchantment is a value of the enchantment registry for this
/// campaign** (spec-0144 §6, `DW0433` widened): a stack naming one the
/// campaign does not ship is refused at the enchantment's pointer, and
/// admitted once the file is there.
#[test]
fn a_stack_names_an_enchantment_the_campaign_ships() {
    let dw0433 = |dir: &std::path::Path| -> Vec<(String, String)> {
        diags(&run("validate", dir, &[]))
            .into_iter()
            .filter(|(c, _, _)| c == "DW0433")
            .map(|(_, p, m)| (p, m))
            .collect()
    };
    let bare = campaign(
        "ench-none",
        &[
            ("content/function/spark_strike.mcfunction", STRIKE),
            ("content/tags/item/blades.json", BLADES),
        ],
    );
    with_sword(&bare, serde_json::json!({"hello-world:spark": 1}));
    let got = dw0433(&bare);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].0.ends_with("/kit/0/enchantments/hello-world:spark"),
        "{}",
        got[0].0
    );
    assert!(got[0].1.contains("content/enchantment/"), "{}", got[0].1);
    let shipped = campaign(
        "ench-shipped",
        &[
            ("content/enchantment/spark.json", SPARK.as_bytes()),
            ("content/function/spark_strike.mcfunction", STRIKE),
            ("content/tags/item/blades.json", BLADES),
        ],
    );
    with_sword(&shipped, serde_json::json!({"hello-world:spark": 1}));
    assert!(dw0433(&shipped).is_empty());
    // Another namespace is no campaign's own.
    with_sword(&shipped, serde_json::json!({"other:spark": 1}));
    assert_eq!(dw0433(&shipped).len(), 1);
}

/// **Each kind: unparseable JSON, a discriminator outside its registry, a
/// reference to nothing, and a write** (spec-0144 acceptance 7), each raised
/// by `delvec validate` at the file and pointer, and silent repaired.
#[test]
fn each_kind_is_refused_where_it_is_wrong() {
    // (case, file, bad, good, code, path)
    let cases: &[(&str, &str, &str, &str, &str, &str)] = &[
        (
            "advancement-json",
            "content/advancement/a.json",
            "{\"criteria\": ",
            "{\"criteria\": {\"t\": {\"trigger\": \"minecraft:tick\"}}}",
            "DW1145",
            "content/advancement/a.json",
        ),
        (
            "advancement-trigger",
            "content/advancement/a.json",
            "{\"criteria\": {\"t\": {\"trigger\": \"minecraft:sneezed\"}}}",
            "{\"criteria\": {\"t\": {\"trigger\": \"minecraft:tick\"}}}",
            "DW1148",
            "content/advancement/a.json#/criteria/t/trigger",
        ),
        (
            "advancement-reward",
            "content/advancement/a.json",
            "{\"criteria\": {\"t\": {\"trigger\": \"minecraft:tick\"}}, \"rewards\": {\"function\": \"hello-world:nowhere\"}}",
            "{\"criteria\": {\"t\": {\"trigger\": \"minecraft:tick\"}}, \"rewards\": {\"function\": \"hello-world:spark_strike\"}}",
            "DW1148",
            "content/advancement/a.json#/rewards/function",
        ),
        (
            "advancement-loot",
            "content/advancement/a.json",
            "{\"criteria\": {\"t\": {\"trigger\": \"minecraft:tick\"}}, \"rewards\": {\"experience\": 5}}",
            "{\"criteria\": {\"t\": {\"trigger\": \"minecraft:tick\"}}}",
            "DW1149",
            "content/advancement/a.json#/rewards/experience",
        ),
        (
            "predicate-json",
            "content/predicate/p.json",
            "{\"condition\"",
            "{\"condition\": \"minecraft:weather_check\"}",
            "DW1145",
            "content/predicate/p.json",
        ),
        (
            "predicate-condition",
            "content/predicate/p.json",
            "{\"condition\": \"minecraft:moon_phase\"}",
            "{\"condition\": \"minecraft:weather_check\"}",
            "DW1148",
            "content/predicate/p.json#/condition",
        ),
        (
            "predicate-reference",
            "content/predicate/p.json",
            "{\"condition\": \"minecraft:reference\", \"name\": \"hello-world:nowhere\"}",
            "{\"condition\": \"minecraft:reference\", \"name\": \"hello-world:p\"}",
            "DW1148",
            "content/predicate/p.json#/name",
        ),
        (
            "enchantment-json",
            "content/enchantment/e.json",
            "{\"effects\": [",
            "{\"effects\": {}}",
            "DW1145",
            "content/enchantment/e.json",
        ),
        (
            "enchantment-effect-type",
            "content/enchantment/e.json",
            "{\"effects\": {\"minecraft:post_attack\": [{\"effect\": {\"type\": \"minecraft:whistle\"}}]}}",
            "{\"effects\": {\"minecraft:post_attack\": [{\"effect\": {\"type\": \"minecraft:play_sound\"}}]}}",
            "DW1148",
            "content/enchantment/e.json#/effects/minecraft:post_attack/0/effect/type",
        ),
        (
            "an-enchantment-that-lays-blocks",
            "content/enchantment/e.json",
            "{\"effects\": {\"minecraft:hit_block\": [{\"effect\": {\"type\": \"minecraft:replace_block\"}}]}}",
            "{\"effects\": {\"minecraft:hit_block\": [{\"effect\": {\"type\": \"minecraft:spawn_particles\"}}]}}",
            "DW1149",
            "content/enchantment/e.json#/effects/minecraft:hit_block/0/effect/type",
        ),
        (
            "enchantment-items",
            "content/enchantment/e.json",
            "{\"supported_items\": \"#hello-world:spoons\"}",
            "{\"supported_items\": \"#minecraft:swords\"}",
            "DW1148",
            "content/enchantment/e.json#/supported_items",
        ),
        (
            "tag-item",
            "content/tags/item/t.json",
            "{\"values\": [\"minecraft:laser\"]}",
            "{\"values\": [\"minecraft:stick\"]}",
            "DW1148",
            "content/tags/item/t.json#/values/0",
        ),
        (
            "tag-block",
            "content/tags/block/t.json",
            "{\"values\": [\"#minecraft:moonstones\"]}",
            "{\"values\": [\"#minecraft:logs\"]}",
            "DW1148",
            "content/tags/block/t.json#/values/0",
        ),
        (
            "tag-entity-type",
            "content/tags/entity_type/t.json",
            "{\"values\": [\"minecraft:dragonling\"]}",
            "{\"values\": [\"minecraft:zombie\"]}",
            "DW1148",
            "content/tags/entity_type/t.json#/values/0",
        ),
        (
            "tag-enchantment",
            "content/tags/enchantment/t.json",
            "{\"values\": [\"hello-world:nowhere\"]}",
            "{\"values\": [\"minecraft:sharpness\"]}",
            "DW1148",
            "content/tags/enchantment/t.json#/values/0",
        ),
        (
            "tag-json",
            "content/tags/item/t.json",
            "{\"values\": [}",
            "{\"values\": []}",
            "DW1145",
            "content/tags/item/t.json",
        ),
    ];
    for (name, rel, bad, good, code, at) in cases {
        let dir = campaign(
            &format!("kind-{name}"),
            &[
                (rel, bad.as_bytes()),
                ("content/function/spark_strike.mcfunction", STRIKE),
            ],
        );
        let got = content_codes(&dir);
        assert_eq!(got.len(), 1, "{name}: {got:#?}");
        assert_eq!(got[0].0, *code, "{name}: {}", got[0].2);
        assert_eq!(got[0].1, *at, "{name}: {}", got[0].2);
        let dir = campaign(
            &format!("kind-{name}-repaired"),
            &[
                (rel, good.as_bytes()),
                ("content/function/spark_strike.mcfunction", STRIKE),
            ],
        );
        let got = content_codes(&dir);
        assert!(got.is_empty(), "{name} repaired: {got:#?}");
    }
    println!(
        "JSON kinds: {} case(s) raised at their pointer and silent repaired",
        cases.len()
    );
}
