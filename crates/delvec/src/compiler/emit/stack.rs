//! **The item stack, written** (spec-0134 §5): the components a
//! [`delvewright_dsl::Stack`] carries, rendered in each of the three syntaxes
//! the game reads a stack in — a command's item argument (`give`, `item
//! replace`), an entity's NBT (a summoned body's `equipment`) and a loot
//! table's functions (a body's declared drop). Which components a stack carries
//! and what each holds is decided once, in [`components`]; the three writers
//! only spell them, so a stack written at one site and the same stack written
//! at another are the same item.

use super::*;

/// One component a stack carries: its id (with `minecraft:`), its value in
/// SNBT and its value in JSON.
pub(super) struct Component {
    id: String,
    snbt: String,
    json: Value,
}

impl Component {
    /// A component written only by a site, not by the stack (the flask's
    /// `use_remainder`): its id and SNBT value.
    pub(super) fn site(id: &str, snbt: String) -> Self {
        Component {
            id: id.to_string(),
            snbt,
            json: Value::Null,
        }
    }
}

/// **Every component the stack carries**, in the one fixed order — the display
/// name, the enchantments (stored, on a book), the potion's contents, the
/// rocket's stars. A stack that declares none of them carries none, so a plain
/// stack is written bare.
pub(super) fn components(s: &delvewright_dsl::Stack) -> Vec<Component> {
    let mut out = Vec::new();
    if let Some(n) = &s.name {
        let v = tr_with(n, &[("italic", json!(false))]);
        out.push(Component {
            id: "minecraft:custom_name".to_string(),
            snbt: v.to_string(),
            json: v,
        });
    }
    if !s.enchantments.is_empty() {
        let body = s
            .enchantments
            .iter()
            .map(|(id, lvl)| format!("\"{id}\":{lvl}"))
            .collect::<Vec<_>>()
            .join(",");
        let json: serde_json::Map<String, Value> = s
            .enchantments
            .iter()
            .map(|(id, lvl)| (id.clone(), json!(lvl)))
            .collect();
        out.push(Component {
            id: delvewright_dsl::enchantment_component(&s.item).to_string(),
            snbt: format!("{{{body}}}"),
            json: Value::Object(json),
        });
    }
    if let Some(pc) = &s.contents {
        let mut j = serde_json::Map::new();
        if let Some(p) = &pc.potion {
            j.insert("potion".into(), json!(p));
        }
        if !pc.effects.is_empty() {
            let effs: Vec<Value> = pc
                .effects
                .iter()
                .map(|e| {
                    let mut o = serde_json::Map::new();
                    o.insert("id".into(), json!(e.effect));
                    if let Some(d) = e.duration {
                        o.insert("duration".into(), json!(d));
                    }
                    if let Some(a) = e.amplifier {
                        o.insert("amplifier".into(), json!(a));
                    }
                    Value::Object(o)
                })
                .collect();
            j.insert("custom_effects".into(), Value::Array(effs));
        }
        if let Some(v) = pc.color.as_deref().and_then(delvewright_dsl::color::packed) {
            j.insert("custom_color".into(), json!(v));
        }
        out.push(Component {
            id: "minecraft:potion_contents".to_string(),
            snbt: super::class::potion_contents_snbt(pc),
            json: Value::Object(j),
        });
    }
    if let Some(fw) = &s.fireworks {
        let flight = fw.flight.unwrap_or(delvewright_dsl::firework::MIN_FLIGHT);
        let packed = |list: &[String]| -> Vec<Value> {
            list.iter()
                .filter_map(|c| delvewright_dsl::color::packed(c))
                .map(|n| json!(n))
                .collect()
        };
        let bursts: Vec<Value> = fw
            .explosions
            .iter()
            .map(|e| {
                let mut o = serde_json::Map::new();
                o.insert("shape".into(), json!(e.shape.token()));
                o.insert("colors".into(), Value::Array(packed(&e.colors)));
                if !e.fade_colors.is_empty() {
                    o.insert("fade_colors".into(), Value::Array(packed(&e.fade_colors)));
                }
                if e.trail {
                    o.insert("has_trail".into(), json!(true));
                }
                if e.twinkle {
                    o.insert("has_twinkle".into(), json!(true));
                }
                Value::Object(o)
            })
            .collect();
        out.push(Component {
            id: delvewright_dsl::firework::FIREWORKS_COMPONENT.to_string(),
            snbt: super::firework::fireworks_value(flight, &fw.explosions),
            json: json!({"flight_duration": flight, "explosions": bursts}),
        });
    }
    // spec-0144 §7: the authored components, after the typed ones, in the
    // order of the component each key names ([`authored::key`]); a removal is
    // `!<id>`, whose value is the empty compound every form writes it with.
    let mut authored: Vec<(authored::Key, &Value)> = s
        .components
        .iter()
        .map(|(k, v)| (authored::key(k), v))
        .collect();
    authored.sort_by(|a, b| a.0.cmp(&b.0));
    for (k, v) in authored {
        if k.removed {
            out.push(Component {
                id: format!("!{}", k.id),
                snbt: "{}".to_string(),
                json: json!({}),
            });
        } else {
            out.push(Component {
                id: k.id,
                snbt: snbt_of(v),
                json: sorted(v),
            });
        }
    }
    out
}

use crate::compiler::authored::components as authored;

/// **A component's value, from the game's JSON form to SNBT** (spec-0144 §7):
/// the one conversion the command and the NBT writers share. A string is
/// written as JSON writes it (every JSON escape is an SNBT escape); an integer
/// is an int, or a long past an int's range; any other number a double; a
/// boolean `true`/`false`; an object a compound with its keys quoted, in
/// sorted order; an array a list. `null` has no NBT form and is refused before
/// a stack is written (`DW0100`, [`authored::check`]); it is written as the
/// empty compound if it is ever reached. The game's codecs read a number from
/// whatever numeric tag carries it, which is what lets one conversion serve
/// every component (spec-0144 U6, asserted on the server by the class-apply
/// PackTest).
pub(crate) fn snbt_of(v: &Value) -> String {
    match v {
        Value::Null => "{}".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                if i32::try_from(i).is_ok() {
                    i.to_string()
                } else {
                    format!("{i}L")
                }
            } else if let Some(u) = n.as_u64() {
                format!("{u}L")
            } else {
                let f = n.as_f64().unwrap_or(0.0);
                format!("{f:?}d")
            }
        }
        Value::String(t) => Value::String(t.clone()).to_string(),
        Value::Array(a) => format!("[{}]", a.iter().map(snbt_of).collect::<Vec<_>>().join(",")),
        Value::Object(o) => {
            let mut keys: Vec<&String> = o.keys().collect();
            keys.sort();
            format!(
                "{{{}}}",
                keys.iter()
                    .map(|k| format!("{}:{}", Value::String((*k).clone()), snbt_of(&o[*k])))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        }
    }
}

/// A JSON value with every object's keys in sorted order — the loot form of
/// an authored component.
fn sorted(v: &Value) -> Value {
    match v {
        Value::Array(a) => Value::Array(a.iter().map(sorted).collect()),
        Value::Object(o) => {
            let mut keys: Vec<&String> = o.keys().collect();
            keys.sort();
            Value::Object(
                keys.into_iter()
                    .map(|k| (k.clone(), sorted(&o[k])))
                    .collect(),
            )
        }
        other => other.clone(),
    }
}

/// The inside of a compound's SNBT, `a:1,b:2` of `{a:1,b:2}`.
fn compound_body(snbt: &str) -> &str {
    snbt.strip_prefix('{')
        .and_then(|t| t.strip_suffix('}'))
        .unwrap_or(snbt)
}

/// The stack's components and a site's, as one list: a `custom_data` both
/// carry is one compound, the site's mark first and the author's keys after
/// it (spec-0144 §7), so the engine's mark and the author's data are one
/// component the game reads once.
fn with_site(s: &delvewright_dsl::Stack, site: Vec<Component>) -> Vec<Component> {
    let mut own = components(s);
    let mut rest = Vec::new();
    for c in site {
        match own.iter_mut().find(|o| o.id == c.id) {
            Some(o) if c.id == "minecraft:custom_data" => {
                let a = compound_body(&c.snbt);
                let b = compound_body(&o.snbt);
                o.snbt = match (a.is_empty(), b.is_empty()) {
                    (true, _) => format!("{{{b}}}"),
                    (_, true) => format!("{{{a}}}"),
                    _ => format!("{{{a},{b}}}"),
                };
            }
            // Any other component a site writes is the site's alone: an
            // authored one of the same id is refused before a stack is written
            // (`DW1149`: every component a site writes is outside `none`).
            Some(o) => *o = c,
            None => rest.push(c),
        }
    }
    own.extend(rest);
    own
}

/// The stack's item argument tail, `[name=…,…]`, as `give` and `item replace`
/// read it, with the site's own components after the stack's; `""` when there
/// are none.
pub(super) fn command_suffix(s: &delvewright_dsl::Stack, site: Vec<Component>) -> String {
    let all: Vec<String> = with_site(s, site)
        .into_iter()
        .map(|c| match c.id.strip_prefix('!') {
            Some(removed) => format!("!{}", removed.strip_prefix("minecraft:").unwrap_or(removed)),
            None => format!(
                "{}={}",
                c.id.strip_prefix("minecraft:").unwrap_or(&c.id),
                c.snbt
            ),
        })
        .collect();
    if all.is_empty() {
        String::new()
    } else {
        format!("[{}]", all.join(","))
    }
}

/// **The item predicate a stack's authored components are asserted by**
/// (spec-0144 §8): `<item>[<component>=<value>,…,!<removed>]`, each authored
/// component an exact test spelled by the command writer, so a component the
/// game dropped or read differently fails it. `None` for a stack that carries
/// no authored component.
pub(super) fn authored_predicate(s: &delvewright_dsl::Stack) -> Option<String> {
    if s.components.is_empty() {
        return None;
    }
    let only = delvewright_dsl::Stack {
        components: s.components.clone(),
        ..delvewright_dsl::Stack::of(s.item.clone())
    };
    Some(format!("{}{}", s.item, command_suffix(&only, vec![])))
}

/// The stack as an entity's item NBT, `{id:"…",count:N[,components:{…}]}` —
/// a summoned body's worn piece.
pub(super) fn nbt(s: &delvewright_dsl::Stack) -> String {
    let comps = components(s);
    let tail = if comps.is_empty() {
        String::new()
    } else {
        format!(
            ",components:{{{}}}",
            comps
                .iter()
                .map(|c| format!("\"{}\":{}", c.id, c.snbt))
                .collect::<Vec<_>>()
                .join(",")
        )
    };
    format!("{{id:\"{}\",count:{}{tail}}}", s.item, s.count)
}

/// The stack as a loot-table entry: `minecraft:item`, a `set_count` when there
/// is more than one, and a `set_components` carrying every component.
pub(super) fn loot_entry(s: &delvewright_dsl::Stack) -> Value {
    let mut entry = json!({ "type": "minecraft:item", "name": s.item });
    let mut functions: Vec<Value> = Vec::new();
    if s.count != 1 {
        functions.push(json!({"function": "minecraft:set_count", "count": s.count}));
    }
    let comps = components(s);
    if !comps.is_empty() {
        let map: serde_json::Map<String, Value> =
            comps.into_iter().map(|c| (c.id, c.json)).collect();
        functions.push(json!({"function": "minecraft:set_components", "components": map}));
    }
    if !functions.is_empty() {
        entry["functions"] = Value::Array(functions);
    }
    entry
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rocket() -> delvewright_dsl::Stack {
        serde_json::from_value(json!({
            "item": "minecraft:firework_rocket", "count": 2, "name": "Signal",
            "enchantments": {"minecraft:unbreaking": 1},
            "fireworks": {"explosions": [{"shape": "burst", "colors": ["#ff0000"]}]}
        }))
        .unwrap()
    }

    use crate::compiler::view::world::Nbt;

    /// Does an SNBT tag hold the same value as the JSON form? A number equals
    /// a number of any tag (U6: the game's codecs read whichever carries it),
    /// a boolean the byte `true`/`false` parses to, a compound an object with
    /// the same keys.
    fn same(j: &Value, n: &Nbt) -> bool {
        let num = |n: &Nbt| -> Option<f64> {
            Some(match n {
                Nbt::Byte(v) => f64::from(*v),
                Nbt::Short(v) => f64::from(*v),
                Nbt::Int(v) => f64::from(*v),
                Nbt::Long(v) => *v as f64,
                Nbt::Float(v) => f64::from(*v),
                Nbt::Double(v) => *v,
                _ => return None,
            })
        };
        match (j, n) {
            (Value::Bool(b), Nbt::Byte(v)) => i8::from(*b) == *v,
            (Value::Number(a), n) => num(n).is_some_and(|b| a.as_f64() == Some(b)),
            (Value::String(a), Nbt::Str(b)) => a == b,
            (Value::Array(a), Nbt::List(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(x, y)| same(x, y))
            }
            (Value::Object(a), Nbt::Compound(b)) => {
                a.len() == b.len() && b.iter().all(|(k, v)| a.get(k).is_some_and(|x| same(x, v)))
            }
            _ => false,
        }
    }

    /// A deterministic corpus of component values: nested compounds and
    /// lists of ints (an int's range and past it), doubles, booleans and
    /// strings that carry what a quoted string must escape.
    fn corpus() -> Vec<Value> {
        let strings = [
            "",
            "plain",
            "two words",
            "a \"quoted\" word",
            "back\\slash",
            "line\nbreak\ttab",
            "colon: and, comma",
            "{braces} [brackets]",
            "ünïcødé 灯",
        ];
        let numbers = [
            json!(0),
            json!(1),
            json!(-7),
            json!(2147483647),
            json!(2147483648_i64),
            json!(-9000000000_i64),
            json!(0.5),
            json!(1.0),
            json!(-2.25),
            json!(1e-7),
        ];
        let mut state: u64 = 0x5eed;
        let mut next = move |m: usize| -> usize {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((state >> 33) as usize) % m
        };
        fn build(
            depth: u32,
            next: &mut dyn FnMut(usize) -> usize,
            s: &[&str],
            n: &[Value],
        ) -> Value {
            match if depth == 0 { next(3) } else { next(5) } {
                0 => json!(s[next(s.len())]),
                1 => n[next(n.len())].clone(),
                2 => json!(next(2) == 1),
                3 => Value::Array((0..next(4)).map(|_| build(depth - 1, next, s, n)).collect()),
                _ => Value::Object(
                    (0..next(4))
                        .map(|i| (format!("k{i}_{}", next(100)), build(depth - 1, next, s, n)))
                        .collect(),
                ),
            }
        }
        let mut out: Vec<Value> = strings.iter().map(|t| json!(t)).collect();
        out.extend(numbers.iter().cloned());
        for _ in 0..200 {
            out.push(build(3, &mut next, &strings, &numbers));
        }
        out
    }

    /// **The three forms agree** (spec-0144 §7, §14 item 2): for every value
    /// of the corpus, carried as an authored component, the command's item
    /// argument and the entity NBT parse back (by `placed::parse_snbt`, a
    /// reader that shares nothing with the writer) to the value the loot
    /// entry holds.
    #[test]
    fn the_three_forms_agree_on_a_generated_set_of_values() {
        let values = corpus();
        for v in &values {
            let mut s = delvewright_dsl::Stack::of("minecraft:stick");
            s.components
                .insert("custom_data".into(), json!({ "v": v.clone() }));
            let loot = loot_entry(&s);
            let j = &loot["functions"][0]["components"]["minecraft:custom_data"];
            assert_eq!(j, &json!({ "v": sorted(v) }), "the loot form is the value");
            let cmd = command_suffix(&s, vec![]);
            let body = cmd
                .strip_prefix("[custom_data=")
                .and_then(|t| t.strip_suffix(']'))
                .unwrap_or_else(|| panic!("{cmd}"));
            let parsed =
                crate::compiler::placed::parse_snbt(body).unwrap_or_else(|e| panic!("{e}: {body}"));
            assert!(same(j, &parsed), "command form {body} is not {j}");
            let n = crate::compiler::placed::parse_snbt(&nbt(&s)).unwrap();
            let Nbt::Compound(top) = n else { panic!() };
            let comps = &top.iter().find(|(k, _)| k == "components").unwrap().1;
            let Nbt::Compound(comps) = comps else {
                panic!()
            };
            assert_eq!(comps.len(), 1);
            assert_eq!(comps[0].0, "minecraft:custom_data");
            assert!(same(j, &comps[0].1), "NBT form is not {j}");
        }
        println!("three-form agreement: {} values", values.len());
    }

    /// A removal, an unnamespaced key and the order of the authored keys are
    /// one reading in all three forms; the authored keys follow the typed ones.
    #[test]
    fn authored_keys_are_read_once_in_every_form() {
        let s: delvewright_dsl::Stack = serde_json::from_value(json!({
            "item": "minecraft:iron_sword", "name": "Edge",
            "components": {
                "rarity": "epic",
                "!minecraft:tooltip_display": {},
                "minecraft:enchantment_glint_override": true
            }
        }))
        .unwrap();
        let cmd = command_suffix(&s, vec![]);
        assert!(cmd.starts_with("[custom_name="), "{cmd}");
        assert!(
            cmd.ends_with(",enchantment_glint_override=true,rarity=\"epic\",!tooltip_display]"),
            "{cmd}"
        );
        let n = nbt(&s);
        assert!(
            n.ends_with(
                ",\"minecraft:enchantment_glint_override\":true,\"minecraft:rarity\":\"epic\",\"!minecraft:tooltip_display\":{}}}"
            ),
            "{n}"
        );
        let e = loot_entry(&s);
        let comps = &e["functions"][0]["components"];
        assert_eq!(comps["minecraft:rarity"], "epic");
        assert_eq!(comps["!minecraft:tooltip_display"], json!({}));
        assert_eq!(comps["minecraft:enchantment_glint_override"], true);
        assert_eq!(
            authored_predicate(&s).unwrap(),
            "minecraft:iron_sword[enchantment_glint_override=true,rarity=\"epic\",!tooltip_display]"
        );
    }

    /// The engine's `custom_data` mark and the author's are one compound, the
    /// mark first.
    #[test]
    fn the_engines_mark_and_the_authors_data_are_one_compound() {
        let mut s = delvewright_dsl::Stack::of("minecraft:paper");
        s.components
            .insert("custom_data".into(), json!({"page": 3}));
        let site = vec![Component::site(
            "minecraft:custom_data",
            "{dw_collect:\"q/a\"}".to_string(),
        )];
        assert_eq!(
            command_suffix(&s, site),
            "[custom_data={dw_collect:\"q/a\",\"page\":3}]"
        );
    }

    /// The three writers spell the same components in the same order.
    #[test]
    fn the_three_writers_agree() {
        let s = rocket();
        let cmd = command_suffix(&s, vec![]);
        assert!(cmd.starts_with("[custom_name="), "{cmd}");
        assert!(
            cmd.contains(
                ",enchantments={\"minecraft:unbreaking\":1},fireworks={flight_duration:1b"
            ),
            "{cmd}"
        );
        let n = nbt(&s);
        assert!(
            n.starts_with(
                "{id:\"minecraft:firework_rocket\",count:2,components:{\"minecraft:custom_name\":"
            ),
            "{n}"
        );
        assert!(
            n.contains("\"minecraft:fireworks\":{flight_duration:1b"),
            "{n}"
        );
        let e = loot_entry(&s);
        let comps = &e["functions"][1]["components"];
        assert_eq!(comps["minecraft:fireworks"]["flight_duration"], 1);
        assert_eq!(
            comps["minecraft:fireworks"]["explosions"][0]["colors"][0],
            16711680
        );
        assert_eq!(comps["minecraft:enchantments"]["minecraft:unbreaking"], 1);
        assert_eq!(e["functions"][0]["count"], 2);
        // A bare stack is written bare everywhere.
        let bare = delvewright_dsl::Stack::of("minecraft:stick");
        assert_eq!(command_suffix(&bare, vec![]), "");
        assert_eq!(nbt(&bare), "{id:\"minecraft:stick\",count:1}");
        assert_eq!(
            loot_entry(&bare),
            json!({"type": "minecraft:item", "name": "minecraft:stick"})
        );
    }
}
