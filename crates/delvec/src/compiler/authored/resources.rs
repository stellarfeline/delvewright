//! **The JSON kinds `content/` holds, judged with no server** (spec-0144 §3):
//! each discriminator is a value of its pinned registry and each reference to
//! the campaign's own resources names one that ships (`DW1148`); no field the
//! table of §3 classes as a write reaches the proof model (`DW1149`). The
//! resource's whole structure is the pinned game's to judge (§8).
//!
//! | Kind | Judged by |
//! |---|---|
//! | `tags/function` | each value an authored function or function tag |
//! | `tags/item`, `tags/block`, `tags/entity_type`, `tags/enchantment` | each value in that pinned registry or an authored resource of that kind; a `#` value a pinned tag of that registry or an authored one |
//! | `advancement` | `/criteria/*/trigger` in the pinned `trigger_type`; `/parent` an authored advancement; `/rewards/function` an authored function; `/rewards/loot`, `/rewards/recipes`, `/rewards/experience` writes of Holdings |
//! | `predicate` | every object's `condition` in the pinned `loot_condition_type`; a `reference` names an authored predicate |
//! | `enchantment` | its effects ([`super::enchantment`]); `/supported_items`, `/primary_items` items or item tags, `/exclusive_set` enchantments or enchantment tags |
//!
//! The condition rule reads every object of an advancement, a predicate and an
//! enchantment that holds a `condition`, so a criterion's `conditions` and an
//! effect's `requirements` are held to it as a predicate file is.
//!
//! [`calls`] is the one reading of which functions a JSON resource calls: the
//! judgement counts them and the build's count of functions nothing calls reads
//! them, for every JSON resource of the finished tree.

use serde_json::Value;

use super::enchantment::{self, Refusal, segment};
use super::function::{Judge, location};
use super::{
    DW_AUTHORED_ID_UNKNOWN, DW_AUTHORED_WRITE_REACHES_PROOFS, DW_CONTENT_FILE_UNSHIPPABLE,
};

/// The registry a tag kind's values are entries of (`None` for a kind that is
/// no tag).
fn tag_registry(kind: &str) -> Option<&str> {
    kind.strip_prefix("tags/")
}

/// What judging a JSON resource counted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Counts {
    /// Calls of the campaign's own functions (a function tag's values, a
    /// reward's function, a `run_function`).
    pub calls: usize,
    /// References to the campaign's own resources and ids of a pinned
    /// registry, each judged.
    pub ids: usize,
    /// Enchantment effect entries judged.
    pub effects: usize,
}

/// **Judge one JSON resource of the kind `kind`** (a content kind directory).
pub fn judge(kind: &str, v: &Value, judge: &Judge<'_>) -> (Vec<Refusal>, Counts) {
    let mut out = Vec::new();
    let mut c = Counts::default();
    match kind {
        "advancement" => {
            advancement(v, judge, &mut out, &mut c);
            conditions(v, "", judge, &mut out, &mut c);
        }
        "predicate" => conditions(v, "", judge, &mut out, &mut c),
        "enchantment" => {
            let mut e = enchantment::Counts::default();
            enchantment::effects(judge, v, &mut out, &mut e);
            c.effects += e.entries;
            c.calls += e.calls;
            for (field, registry) in [
                ("supported_items", "item"),
                ("primary_items", "item"),
                ("exclusive_set", "enchantment"),
            ] {
                if let Some(set) = v.get(field) {
                    holder_set(set, registry, &format!("/{field}"), judge, &mut out, &mut c);
                }
            }
            conditions(v, "", judge, &mut out, &mut c);
        }
        k if tag_registry(k).is_some() => tag(k, v, judge, &mut out, &mut c),
        _ => {}
    }
    (out, c)
}

/// A tag's `values`: each a string or `{"id": …}`, `#` for a tag.
fn tag(kind: &str, v: &Value, judge: &Judge<'_>, out: &mut Vec<Refusal>, c: &mut Counts) {
    let registry = tag_registry(kind).expect("a tag kind");
    let Some(values) = v.get("values").and_then(Value::as_array) else {
        out.push(Refusal {
            code: DW_CONTENT_FILE_UNSHIPPABLE,
            pointer: String::new(),
            message: "holds no `values` array: a tag is `{\"values\": [<id>, …]}`".to_string(),
        });
        return;
    };
    for (i, value) in values.iter().enumerate() {
        let pointer = format!("/values/{i}");
        let id = value
            .as_str()
            .or_else(|| value.get("id").and_then(Value::as_str));
        let Some(id) = id else {
            out.push(Refusal {
                code: DW_CONTENT_FILE_UNSHIPPABLE,
                pointer,
                message: "is neither an id nor `{\"id\": …}`".to_string(),
            });
            continue;
        };
        c.ids += 1;
        let held = judge.held(id, registry, true);
        if registry == "function" {
            // A function tag holds only the campaign's own: the game ships no
            // function the content may call.
            if held.is_ok() {
                c.calls += 1;
            } else {
                out.push(Refusal {
                    code: DW_AUTHORED_ID_UNKNOWN,
                    pointer,
                    message: format!(
                        "names `{id}`, and a function tag holds only the campaign's own functions \
                         and tags: a file under `content/function/` or `content/tags/function/`, \
                         named `{{{{own:<path>}}}}` or `{}:<path>`",
                        judge.ns
                    ),
                });
            }
        } else if let Err(why) = held {
            out.push(Refusal {
                code: DW_AUTHORED_ID_UNKNOWN,
                pointer,
                message: format!("{why}. A `{kind}` value is a `{registry}` or a tag of them"),
            });
        }
    }
}

/// An advancement's parent, triggers and rewards.
fn advancement(v: &Value, judge: &Judge<'_>, out: &mut Vec<Refusal>, c: &mut Counts) {
    if let Some(parent) = v.get("parent").and_then(Value::as_str) {
        c.ids += 1;
        if !own(judge, parent) || judge.held(parent, "advancement", false).is_err() {
            out.push(Refusal {
                code: DW_AUTHORED_ID_UNKNOWN,
                pointer: "/parent".to_string(),
                message: format!(
                    "names the parent `{parent}`, and an authored advancement's parent is one of \
                     the campaign's own: a file under `content/advancement/`, named \
                     `{{{{own:<path>}}}}` or `{}:<path>`",
                    judge.ns
                ),
            });
        }
    }
    if let Some(criteria) = v.get("criteria").and_then(Value::as_object) {
        for (name, criterion) in criteria {
            let Some(trigger) = criterion.get("trigger").and_then(Value::as_str) else {
                continue;
            };
            c.ids += 1;
            if let Err(why) = pinned_only(trigger, "trigger_type") {
                out.push(Refusal {
                    code: DW_AUTHORED_ID_UNKNOWN,
                    pointer: format!("/criteria/{}/trigger", segment(name)),
                    message: why,
                });
            }
        }
    }
    let Some(rewards) = v.get("rewards") else {
        return;
    };
    if let Some(f) = rewards.get("function").and_then(Value::as_str) {
        if !f.is_empty() && judge.held(f, "function", false).is_ok() {
            c.calls += 1;
        } else {
            out.push(Refusal {
                code: DW_AUTHORED_ID_UNKNOWN,
                pointer: "/rewards/function".to_string(),
                message: format!(
                    "calls `{f}`, and a reward calls only the campaign's own function: a file \
                     under `content/function/`, named `{{{{own:<path>}}}}` or `{}:<path>`",
                    judge.ns
                ),
            });
        }
    }
    for field in ["loot", "recipes", "experience"] {
        if rewards.get(field).is_some() {
            out.push(Refusal {
                code: DW_AUTHORED_WRITE_REACHES_PROOFS,
                pointer: format!("/rewards/{field}"),
                message: format!(
                    "rewards `{field}`, a write of Holdings: it changes what a player holds, which \
                     the proof model holds, and the step that reads or bounds such a write has \
                     not landed. Remove it; a reward that calls the campaign's own function is \
                     admitted"
                ),
            });
        }
    }
}

/// Every object below `v` that holds a `condition`: the condition in the
/// pinned `loot_condition_type`, and a `reference`'s `name` an authored
/// predicate.
fn conditions(v: &Value, pointer: &str, judge: &Judge<'_>, out: &mut Vec<Refusal>, c: &mut Counts) {
    match v {
        Value::Object(o) => {
            if let Some(cond) = o.get("condition").and_then(Value::as_str) {
                c.ids += 1;
                if let Err(why) = pinned_only(cond, "loot_condition_type") {
                    out.push(Refusal {
                        code: DW_AUTHORED_ID_UNKNOWN,
                        pointer: format!("{pointer}/condition"),
                        message: why,
                    });
                } else if location(cond) == "minecraft:reference" {
                    let name = o.get("name").and_then(Value::as_str).unwrap_or("");
                    c.ids += 1;
                    if name.is_empty() || judge.held(name, "predicate", false).is_err() {
                        out.push(Refusal {
                            code: DW_AUTHORED_ID_UNKNOWN,
                            pointer: format!("{pointer}/name"),
                            message: format!(
                                "refers to the predicate `{name}`, and a reference names one of \
                                 the campaign's own: a file under `content/predicate/`, named \
                                 `{{{{own:<path>}}}}` or `{}:<path>`",
                                judge.ns
                            ),
                        });
                    }
                }
            }
            for (k, child) in o {
                conditions(child, &format!("{pointer}/{}", segment(k)), judge, out, c);
            }
        }
        Value::Array(a) => {
            for (i, child) in a.iter().enumerate() {
                conditions(child, &format!("{pointer}/{i}"), judge, out, c);
            }
        }
        _ => {}
    }
}

/// A holder set of `registry`: one id or `#tag` as a string, or a list of ids.
fn holder_set(
    set: &Value,
    registry: &str,
    pointer: &str,
    judge: &Judge<'_>,
    out: &mut Vec<Refusal>,
    c: &mut Counts,
) {
    let ids: Vec<(String, &str, bool)> = match set {
        Value::String(s) => vec![(pointer.to_string(), s.as_str(), true)],
        Value::Array(a) => a
            .iter()
            .enumerate()
            .filter_map(|(i, v)| v.as_str().map(|s| (format!("{pointer}/{i}"), s, false)))
            .collect(),
        _ => Vec::new(),
    };
    for (at, id, tag_ok) in ids {
        c.ids += 1;
        if let Err(why) = judge.held(id, registry, tag_ok) {
            out.push(Refusal {
                code: DW_AUTHORED_ID_UNKNOWN,
                pointer: at,
                message: format!("{why}. It holds `{registry}` ids or one tag of them"),
            });
        }
    }
}

/// Whether `id` is in the campaign's namespace.
fn own(judge: &Judge<'_>, id: &str) -> bool {
    location(id)
        .split_once(':')
        .is_some_and(|(ns, _)| ns == judge.ns)
}

/// An id held to a pinned registry the content adds nothing to.
fn pinned_only(raw: &str, registry: &str) -> Result<(), String> {
    let id = location(raw);
    let reg = crate::compiler::registry::pinned(registry).expect("a vendored registry");
    if reg.contains(&id) {
        Ok(())
    } else {
        Err(format!(
            "names `{raw}`, and the pinned 1.21.11 `{registry}` registry holds no `{id}`. Name \
             one the game registers"
        ))
    }
}

/// **The functions a JSON resource of the kind `kind` calls**, as written: a
/// function tag's values, an advancement's reward, every `run_function` of an
/// enchantment's effects. The one reading the judgement and the build's count
/// of uncalled functions share.
pub fn calls(kind: &str, v: &Value) -> Vec<String> {
    let mut out = Vec::new();
    match kind {
        "tags/function" => {
            for value in v
                .get("values")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                if let Some(id) = value
                    .as_str()
                    .or_else(|| value.get("id").and_then(Value::as_str))
                {
                    out.push(id.to_string());
                }
            }
        }
        "advancement" => {
            if let Some(f) = v.pointer("/rewards/function").and_then(Value::as_str) {
                out.push(f.to_string());
            }
        }
        "enchantment" => run_functions(v.get("effects").unwrap_or(&Value::Null), &mut out),
        _ => {}
    }
    out
}

/// Every `run_function` effect's `function` below `v`.
fn run_functions(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Object(o) => {
            if o.get("type")
                .and_then(Value::as_str)
                .is_some_and(|t| location(t) == "minecraft:run_function")
                && let Some(f) = o.get("function").and_then(Value::as_str)
            {
                out.push(f.to_string());
            }
            for child in o.values() {
                run_functions(child, out);
            }
        }
        Value::Array(a) => a.iter().for_each(|c| run_functions(c, out)),
        _ => {}
    }
}

/// The content kind of a datapack path `datapack/data/<ns>/<kind>/…`, for the
/// JSON kinds [`calls`] reads.
pub fn kind_of_shipped(path: &str) -> Option<&'static str> {
    let rest = path.strip_prefix("datapack/data/")?;
    let (_, rest) = rest.split_once('/')?;
    ["tags/function/", "advancement/", "enchantment/"]
        .into_iter()
        .find(|k| rest.starts_with(k))
        .map(|k| k.trim_end_matches('/'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::authored::function::OwnResources;
    use crate::compiler::reserved::Reserved;
    use serde_json::json;
    use std::collections::BTreeMap;

    #[derive(serde::Serialize, serde::Deserialize)]
    struct Own(BTreeMap<&'static str, Vec<&'static str>>);
    impl OwnResources for Own {
        fn holds(&self, kind: &str, path: &str) -> bool {
            self.0.get(kind).is_some_and(|p| p.contains(&path))
        }
    }

    fn codes(kind: &str, v: Value) -> Vec<(&'static str, String)> {
        let own = Own(BTreeMap::from([
            ("function", vec!["strike"]),
            ("predicate", vec!["dark"]),
            ("advancement", vec!["root"]),
            ("enchantment", vec!["spark"]),
            ("tags/item", vec!["blades"]),
            ("tags/enchantment", vec!["sparks"]),
        ]));
        let reserved = Reserved::default();
        let j = Judge {
            ns: "isle",
            own: &own,
            reserved: &reserved,
            scope: None,
        };
        let mut r: Vec<_> = judge(kind, &v, &j)
            .0
            .into_iter()
            .map(|r| (r.code.id(), r.pointer))
            .collect();
        r.sort();
        r
    }

    fn ok(kind: &str, v: Value) {
        assert_eq!(codes(kind, v), vec![], "{kind}");
    }

    /// **Each discriminator and reference arm, red and green** (spec-0144 §3,
    /// §14 item 5): every arm a JSON kind has, given a value outside its
    /// registry or naming nothing the campaign ships, is `DW1148` at its
    /// pointer, and the repaired value is silent.
    #[test]
    fn each_arm_is_red_and_green() {
        // (kind, red, green, pointer)
        let cases: Vec<(&str, Value, Value, &str)> = vec![
            (
                "advancement",
                json!({"criteria": {"t": {"trigger": "minecraft:sneezed"}}}),
                json!({"criteria": {"t": {"trigger": "minecraft:tick"}}}),
                "/criteria/t/trigger",
            ),
            (
                "advancement",
                json!({"parent": "isle:nowhere", "criteria": {}}),
                json!({"parent": "isle:root", "criteria": {}}),
                "/parent",
            ),
            (
                "advancement",
                json!({"parent": "minecraft:story/root", "criteria": {}}),
                json!({"parent": "isle:root", "criteria": {}}),
                "/parent",
            ),
            (
                "advancement",
                json!({"criteria": {}, "rewards": {"function": "isle:nowhere"}}),
                json!({"criteria": {}, "rewards": {"function": "isle:strike"}}),
                "/rewards/function",
            ),
            (
                "advancement",
                json!({"criteria": {"t": {"trigger": "minecraft:tick", "conditions": {"player": [{"condition": "minecraft:reference", "name": "isle:light"}]}}}}),
                json!({"criteria": {"t": {"trigger": "minecraft:tick", "conditions": {"player": [{"condition": "minecraft:reference", "name": "isle:dark"}]}}}}),
                "/criteria/t/conditions/player/0/name",
            ),
            (
                "predicate",
                json!({"condition": "minecraft:moon_phase"}),
                json!({"condition": "minecraft:weather_check", "raining": true}),
                "/condition",
            ),
            (
                "predicate",
                json!([{"condition": "minecraft:inverted", "term": {"condition": "minecraft:reference", "name": "isle:nowhere"}}]),
                json!([{"condition": "minecraft:inverted", "term": {"condition": "minecraft:reference", "name": "isle:dark"}}]),
                "/0/term/name",
            ),
            (
                "enchantment",
                json!({"effects": {"minecraft:sparkle": []}}),
                json!({"effects": {"minecraft:damage": []}}),
                "/effects/minecraft:sparkle",
            ),
            (
                "enchantment",
                json!({"effects": {"post_attack": [{"effect": {"type": "minecraft:whistle"}}]}}),
                json!({"effects": {"post_attack": [{"effect": {"type": "minecraft:play_sound"}}]}}),
                "/effects/post_attack/0/effect/type",
            ),
            (
                "enchantment",
                json!({"effects": {"post_attack": [{"effect": {"type": "run_function", "function": "isle:nowhere"}}]}}),
                json!({"effects": {"post_attack": [{"effect": {"type": "run_function", "function": "isle:strike"}}]}}),
                "/effects/post_attack/0/effect/function",
            ),
            (
                "enchantment",
                json!({"effects": {"attributes": [{"attribute": "minecraft:mana"}]}}),
                json!({"effects": {"attributes": [{"attribute": "minecraft:luck"}]}}),
                "/effects/attributes/0/attribute",
            ),
            (
                "enchantment",
                json!({"supported_items": "#isle:spoons"}),
                json!({"supported_items": "#isle:blades"}),
                "/supported_items",
            ),
            (
                "enchantment",
                json!({"primary_items": ["minecraft:iron_sword", "minecraft:laser"]}),
                json!({"primary_items": ["minecraft:iron_sword"]}),
                "/primary_items/1",
            ),
            (
                "enchantment",
                json!({"exclusive_set": "#minecraft:exclusive_set/nothing"}),
                json!({"exclusive_set": "#isle:sparks"}),
                "/exclusive_set",
            ),
            (
                "enchantment",
                json!({"exclusive_set": ["isle:flare"]}),
                json!({"exclusive_set": ["isle:spark", "minecraft:sharpness"]}),
                "/exclusive_set/0",
            ),
            (
                "enchantment",
                json!({"effects": {"damage": [{"effect": {"type": "minecraft:add", "value": 1}, "requirements": {"condition": "minecraft:weather_vane"}}]}}),
                json!({"effects": {"damage": [{"effect": {"type": "minecraft:add", "value": 1}, "requirements": {"condition": "minecraft:weather_check"}}]}}),
                "/effects/damage/0/requirements/condition",
            ),
            (
                "tags/item",
                json!({"values": ["minecraft:iron_sword", "minecraft:laser"]}),
                json!({"values": ["minecraft:iron_sword", "#minecraft:swords"]}),
                "/values/1",
            ),
            (
                "tags/item",
                json!({"values": ["#isle:spoons"]}),
                json!({"values": ["#isle:blades"]}),
                "/values/0",
            ),
            (
                "tags/block",
                json!({"values": [{"id": "minecraft:moonstone", "required": false}]}),
                json!({"values": [{"id": "minecraft:stone", "required": false}]}),
                "/values/0",
            ),
            (
                "tags/entity_type",
                json!({"values": ["#minecraft:dragons"]}),
                json!({"values": ["#minecraft:undead", "minecraft:zombie"]}),
                "/values/0",
            ),
            (
                "tags/enchantment",
                json!({"values": ["isle:flare"]}),
                json!({"values": ["isle:spark", "minecraft:sharpness", "#minecraft:curse"]}),
                "/values/0",
            ),
        ];
        for (kind, red, green, at) in &cases {
            let got = codes(kind, red.clone());
            assert_eq!(got, vec![("DW1148", at.to_string())], "{kind} {red}");
            ok(kind, green.clone());
        }
        println!(
            "JSON kinds: {} discriminator and reference arm(s) red and green",
            cases.len()
        );
    }

    /// **An effect or a reward classed as a write is `DW1149`** at its
    /// pointer, a held effect judged through its holder, and the same file
    /// with an admitted effect is silent.
    #[test]
    fn a_write_is_refused_where_it_is_written() {
        let cases: Vec<(&str, Value, &str)> = vec![
            (
                "enchantment",
                json!({"effects": {"post_attack": [{"effect": {"type": "minecraft:replace_block"}}]}}),
                "/effects/post_attack/0/effect/type",
            ),
            (
                "enchantment",
                json!({"effects": {"tick": [{"effect": {"type": "all_of", "effects": [{"type": "play_sound"}, {"type": "summon_entity"}]}}]}}),
                "/effects/tick/0/effect/effects/1/type",
            ),
            (
                "enchantment",
                json!({"effects": {"location_changed": [{"effect": {"type": "minecraft:attribute", "attribute": "minecraft:movement_speed"}}]}}),
                "/effects/location_changed/0/effect/type",
            ),
            (
                "enchantment",
                json!({"effects": {"attributes": [{"attribute": "minecraft:movement_speed"}]}}),
                "/effects/attributes/0/attribute",
            ),
            (
                "enchantment",
                json!({"effects": {"damage_protection": []}}),
                "/effects/damage_protection",
            ),
            (
                "advancement",
                json!({"criteria": {}, "rewards": {"loot": ["minecraft:chests/simple_dungeon"]}}),
                "/rewards/loot",
            ),
            (
                "advancement",
                json!({"criteria": {}, "rewards": {"experience": 10}}),
                "/rewards/experience",
            ),
            (
                "advancement",
                json!({"criteria": {}, "rewards": {"recipes": ["minecraft:stick"]}}),
                "/rewards/recipes",
            ),
        ];
        for (kind, v, at) in &cases {
            assert_eq!(
                codes(kind, v.clone()),
                vec![("DW1149", at.to_string())],
                "{v}"
            );
        }
        ok(
            "enchantment",
            json!({"effects": {
                "post_attack": [{"enchanted": "attacker", "affected": "victim", "effect": {"type": "all_of", "effects": [
                    {"type": "minecraft:play_sound", "sound": "minecraft:block.amethyst_block.chime"},
                    {"type": "minecraft:spawn_particles"},
                    {"type": "minecraft:run_function", "function": "isle:strike"}]}}],
                "attributes": [{"attribute": "attack_damage"}],
                "damage": [{"effect": {"type": "minecraft:add", "value": 1}}]
            }}),
        );
        ok(
            "advancement",
            json!({"criteria": {"t": {"trigger": "minecraft:tick"}}, "rewards": {"function": "isle:strike"}}),
        );
        println!("JSON kinds: {} write arm(s) refused", cases.len());
    }

    #[test]
    fn the_calls_of_a_resource_are_read_once() {
        assert_eq!(
            calls(
                "enchantment",
                &json!({"effects": {"tick": [{"effect": {"type": "all_of", "effects": [{"type": "run_function", "function": "isle:a"}]}}]}})
            ),
            vec!["isle:a"]
        );
        assert_eq!(
            calls("advancement", &json!({"rewards": {"function": "isle:b"}})),
            vec!["isle:b"]
        );
        assert_eq!(
            kind_of_shipped("datapack/data/isle/advancement/x.json"),
            Some("advancement")
        );
        assert_eq!(
            kind_of_shipped("datapack/data/isle/tags/function/x.json"),
            Some("tags/function")
        );
        assert_eq!(kind_of_shipped("datapack/data/isle/predicate/x.json"), None);
    }
}
