//! **The play in the documents** (spec-0147 round 1): every code the round
//! raises or widens is raised at its pointer and silent on the repaired
//! document, the half of the `play binding:` line that needs no world is
//! computed from the objects, and a `yields` is judged as every stack is.
//!
//! Every campaign here is the hello-world fixture with a party datum, a flag,
//! an opaque condition `condition/raced` read by the keeper's beat, and the
//! plays under test, validated by the binary over the pinned test library.

use crate::conditions::cond_campaign;
use crate::content_copy::{diags, run};

use std::path::PathBuf;

use serde_json::{Value, json};

/// The codes this round raises or widens.
const CODES: [&str; 6] = ["DW1159", "DW1160", "DW0112", "DW0503", "DW0847", "DW0143"];

/// The condition every play here leaves true: opaque (the engine cannot read
/// the campaign's own score), `party`, read by the keeper's beat so it is
/// not declared and inert.
fn raced() -> Value {
    json!([
        {"id": "condition/raced", "subject": "party",
         "test": ["if score #laps own.race matches 3.."]},
        {"id": "condition/near", "subject": "player",
         "test": ["if entity @s[distance=..4]"]},
    ])
}

/// The primary play every refusal below is one edit of: from the keeper's
/// word, walk the keep, use the keeper, wait.
fn primary() -> Value {
    json!({
        "id": "play/ring-the-laps",
        "given": {"requires_flags": ["flag/talked"]},
        "steps": [
            {"do": "go", "to": "area/keep"},
            {"do": "use-body", "body": "npc/keeper"},
            {"do": "wait", "ticks": 20},
        ],
        "then": {"condition": "condition/raced"},
        "within": 20,
    })
}

/// The hello-world campaign with `plays` declared and `edit` applied after.
fn play_campaign(name: &str, plays: Value, edit: impl FnOnce(&mut Value)) -> PathBuf {
    cond_campaign(&format!("play-{name}"), raced(), move |q| {
        q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "type": "narrate", "text": "The laps are raced.",
                "when": {"requires_conditions": ["condition/raced"]},
            }));
        q["content"]["plays"] = plays;
        edit(q);
    })
}

/// The diagnostics of a validate of `plays` whose code this round raises.
fn raised(name: &str, plays: Value) -> Vec<(String, String, String)> {
    raised_with(name, plays, |_| {})
}

fn raised_with(
    name: &str,
    plays: Value,
    edit: impl FnOnce(&mut Value),
) -> Vec<(String, String, String)> {
    let dir = play_campaign(name, plays, edit);
    let o = run("validate", &dir, &[]);
    diags(&o)
        .into_iter()
        .filter(|(c, _, _)| CODES.contains(&c.as_str()))
        .collect()
}

/// The primary with step `j` replaced by `step`.
fn with_step(j: usize, step: Value) -> Value {
    let mut p = primary();
    p["steps"][j] = step;
    p
}

/// The primary with its steps replaced.
fn with_steps(steps: Value) -> Value {
    let mut p = primary();
    p["steps"] = steps;
    p
}

#[test]
fn the_primary_validates_and_states_its_binding() {
    let dir = play_campaign("primary", json!([primary()]), |_| {});
    let o = run("validate", &dir, &[]);
    let got: Vec<_> = diags(&o)
        .into_iter()
        .filter(|(c, _, m)| {
            CODES.contains(&c.as_str()) || (c.as_str() == "DW1156" && m.contains("condition/raced"))
        })
        .collect();
    assert!(got.is_empty(), "{got:#?}");
    let all = String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr);
    let line = all
        .lines()
        .find(|l| l.contains("play binding:"))
        .unwrap_or_else(|| panic!("no play binding line: {all}"));
    println!("{line}");
    assert!(
        line.contains("play binding: 1 play(s) — 3 step(s) (go 1, look 0"),
        "{line}"
    );
    assert!(line.contains("use-body 1"), "{line}");
    assert!(line.contains("wait 1, answer 0), 0 granted"), "{line}");
    assert!(
        line.contains("yields: 0 read, 0 stated, 0 applied"),
        "{line}"
    );
    assert!(line.contains("1 condition(s) stated"), "{line}");
    assert!(line.contains("left to the build"), "{line}");
}

#[test]
fn a_campaign_with_no_play_states_zero() {
    let dir = crate::content_copy::campaign("play-none", &[]);
    let o = run("validate", &dir, &[]);
    let all = String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr);
    let line = all
        .lines()
        .find(|l| l.contains("play binding:"))
        .unwrap_or_else(|| panic!("no play binding line: {all}"));
    println!("{line}");
    assert!(
        line.contains(
            "play binding: 0 play(s) — 0 step(s) (go 0, look 0, hold 0, use-item 0, use-block 0, \
             use-body 0, strike-body 0, mount 0, dismount 0, sneak 0, jump 0, \
             drop 0, wait 0, answer 0), 0 granted; yields: 0 read, 0 stated, 0 applied; 0 condition(s) \
             stated"
        ),
        "{line}"
    );
}

/// One arm: the document that raises it, the code and pointer it is raised
/// at, and the repaired document that does not.
struct Arm {
    name: &'static str,
    code: &'static str,
    at: &'static str,
    bad: Value,
    good: Value,
}

/// **Each arm at its pointer, silent on the repaired document** (acceptance
/// 3): four arms of `DW1159`, nine of `DW1160`, each named.
#[test]
fn each_arm_of_dw1159_and_dw1160_is_raised_at_its_pointer() {
    let mut dup = primary();
    dup["steps"] = json!([{"do": "jump"}]);
    let mut dup_same = dup.clone();
    dup_same["id"] = json!("play/ring-the-laps");
    let mut renamed = dup.clone();
    renamed["id"] = json!("play/jump-once");
    let mut bad_id = primary();
    bad_id["id"] = json!("play/Ring_The_Laps");
    let mut no_time = primary();
    no_time["within"] = json!(0);
    let raft = || json!({"do": "mount", "vehicle": "vehicle/raft"});
    let off = || json!({"do": "dismount"});
    let arms = vec![
        Arm {
            name: "dw1159-malformed-id",
            code: "DW1159",
            at: "/content/plays/0/id",
            bad: json!([bad_id]),
            good: json!([primary()]),
        },
        Arm {
            name: "dw1159-repeated-id",
            code: "DW1159",
            at: "/content/plays/1/id",
            bad: json!([primary(), dup_same]),
            good: json!([primary(), renamed]),
        },
        Arm {
            name: "dw1159-no-step",
            code: "DW1159",
            at: "/content/plays/0/steps",
            bad: json!([with_steps(json!([]))]),
            good: json!([primary()]),
        },
        Arm {
            name: "dw1159-no-time",
            code: "DW1159",
            at: "/content/plays/0/within",
            bad: json!([no_time]),
            good: json!([primary()]),
        },
        Arm {
            name: "dw1160-a-field-the-kind-does-not-take",
            code: "DW1160",
            at: "/content/plays/0/steps/0",
            bad: json!([with_step(
                0,
                json!({"do": "go", "to": "area/keep", "with": "minecraft:stick"})
            )]),
            good: json!([primary()]),
        },
        Arm {
            name: "dw1160-a-granted-look",
            code: "DW1160",
            at: "/content/plays/0/steps/0",
            bad: json!([with_step(
                0,
                json!({"do": "look", "at": "area/keep", "granted": true})
            )]),
            good: json!([with_step(0, json!({"do": "look", "at": "area/keep"}))]),
        },
        Arm {
            name: "dw1160-a-grant-that-grants-nothing",
            code: "DW1160",
            at: "/content/plays/0/steps/1",
            bad: json!([with_step(
                1,
                json!({"do": "use-body", "body": "npc/keeper", "granted": true})
            )]),
            good: json!([with_step(
                1,
                json!({"do": "use-body", "body": "npc/keeper", "granted": true,
                                             "yields": {"item": "minecraft:paper"}})
            )]),
        },
        Arm {
            name: "dw1160-a-yield-on-no-act",
            code: "DW1160",
            at: "/content/plays/0/steps/2",
            bad: json!([with_step(
                2,
                json!({"do": "wait", "ticks": 20, "yields": {"item": "minecraft:paper"}})
            )]),
            good: json!([primary()]),
        },
        Arm {
            name: "dw1160-a-mount-while-mounted",
            code: "DW1160",
            at: "/content/plays/0/steps/1",
            bad: json!([with_steps(json!([raft(), raft(), off()]))]),
            good: json!([with_steps(json!([raft(), off()]))]),
        },
        Arm {
            name: "dw1160-a-ride-nobody-mounted",
            code: "DW1160",
            at: "/content/plays/0/steps/0",
            bad: json!([with_steps(json!([off()]))]),
            good: json!([with_steps(json!([raft(), off()]))]),
        },
        Arm {
            name: "dw1160-a-play-that-ends-in-the-saddle",
            code: "DW1160",
            at: "/content/plays/0/steps/0",
            bad: json!([with_steps(json!([raft()]))]),
            good: json!([with_steps(json!([raft(), off()]))]),
        },
        Arm {
            name: "dw1160-a-sneak-released-unheld",
            code: "DW1160",
            at: "/content/plays/0/steps/0",
            bad: json!([with_steps(json!([{"do": "sneak", "held": false}]))]),
            good: json!([with_steps(
                json!([{"do": "sneak", "held": true}, {"do": "sneak", "held": false}])
            )]),
        },
        Arm {
            name: "dw1160-a-use-that-places-a-block",
            code: "DW1160",
            at: "/content/plays/0/steps/1",
            bad: json!([with_step(
                1,
                json!({"do": "use-body", "body": "npc/keeper", "with": "minecraft:lily_pad"})
            )]),
            good: json!([with_step(
                1,
                json!({"do": "use-body", "body": "npc/keeper", "with": "minecraft:paper"})
            )]),
        },
    ];
    let mut counted: std::collections::BTreeMap<&str, usize> = Default::default();
    for arm in arms {
        let got = raised(arm.name, arm.bad);
        let hits: Vec<_> = got.iter().filter(|(c, _, _)| c == arm.code).collect();
        assert!(
            hits.iter().any(|(_, p, _)| p == arm.at),
            "{}: {} at {} not raised: {got:#?}",
            arm.name,
            arm.code,
            arm.at
        );
        println!("{} {}: {}", arm.name, arm.code, hits[0].2);
        let repaired = raised(&format!("{}-repaired", arm.name), arm.good);
        assert!(
            !repaired.iter().any(|(c, _, _)| c == arm.code),
            "{}: the repaired document still raises {}: {repaired:#?}",
            arm.name,
            arm.code
        );
        *counted.entry(arm.code).or_default() += 1;
    }
    println!("arms bound: {counted:?}");
    assert_eq!(counted.get("DW1159"), Some(&4));
    assert_eq!(counted.get("DW1160"), Some(&9));
}

/// **The widened codes** (acceptance 3, spec-0147 §11): `DW0112` for a
/// play's references, `DW0503` for a `player` term in its `given`, `DW0847`
/// for a `given` that cannot hold, and `DW0143` for an item a step names
/// and a `yields` stack — each at its pointer, silent on the primary.
#[test]
fn the_widened_codes_reach_a_play() {
    let mut nowhere = primary();
    nowhere["then"]["condition"] = json!("condition/nowhere");
    let mut players = primary();
    players["given"] = json!({"requires_conditions": ["condition/near"]});
    let mut datum = primary();
    datum["given"] =
        json!({"requires_state": [{"state": "state/tokens", "op": "at-least", "value": 1}]});
    let mut never = primary();
    never["given"] = json!({"requires_flags": ["flag/talked"], "forbids_flags": ["flag/talked"]});
    let mut given_nothing = primary();
    given_nothing["given"] = json!({"requires_conditions": ["condition/nowhere"]});
    let cases: Vec<(&str, Value, &str, &str)> = vec![
        (
            "then-nowhere",
            json!([nowhere]),
            "DW0112",
            "/content/plays/0/then/condition",
        ),
        (
            "given-nowhere",
            json!([given_nothing]),
            "DW0112",
            "/content/plays/0/given/requires_conditions/0",
        ),
        (
            "place-nowhere",
            json!([with_step(0, json!({"do": "go", "to": "area/nowhere"}))]),
            "DW0112",
            "/content/plays/0/steps/0/to",
        ),
        (
            "anchor-nowhere",
            json!([with_step(0, json!({"do": "go", "to": "anchor/nowhere"}))]),
            "DW0112",
            "/content/plays/0/steps/0/to",
        ),
        (
            "body-nowhere",
            json!([with_step(
                1,
                json!({"do": "use-body", "body": "npc/nobody"})
            )]),
            "DW0112",
            "/content/plays/0/steps/1/body",
        ),
        (
            "body-in-a-place",
            json!([with_step(0, json!({"do": "go", "to": "npc/keeper"}))]),
            "DW0112",
            "/content/plays/0/steps/0/to",
        ),
        (
            "vehicle-nowhere",
            json!([with_steps(
                json!([{"do": "mount", "vehicle": "vehicle/raft"}, {"do": "dismount"}])
            )]),
            "DW0112",
            "/content/plays/0/steps/0/vehicle",
        ),
        (
            "a-play-given-a-members-condition",
            json!([players]),
            "DW0503",
            "/content/plays/0/given/requires_conditions/0",
        ),
        (
            "a-play-given-a-members-datum",
            json!([datum]),
            "DW0503",
            "/content/plays/0/given/requires_state/0",
        ),
        (
            "a-given-that-never-holds",
            json!([never]),
            "DW0847",
            "/content/plays/0/given",
        ),
        (
            "with-nothing",
            json!([with_step(
                1,
                json!({"do": "use-body", "body": "npc/keeper", "with": "minecraft:nothing"})
            )]),
            "DW0143",
            "/content/plays/0/steps/1/with",
        ),
        (
            "yields-nothing",
            json!([with_step(
                1,
                json!({"do": "use-body", "body": "npc/keeper", "yields": {"item": "minecraft:nothing"}})
            )]),
            "DW0143",
            "/content/plays/0/steps/1/yields/item",
        ),
    ];
    let mut counted: std::collections::BTreeMap<&str, usize> = Default::default();
    for (name, plays, code, at) in cases {
        let got = raised(name, plays);
        let hit = got
            .iter()
            .find(|(c, p, _)| c == code && p == at)
            .unwrap_or_else(|| panic!("{name}: {code} at {at} not raised: {got:#?}"));
        println!("{name} {code}: {}", hit.2);
        *counted.entry(code).or_default() += 1;
    }
    println!("widened arms bound: {counted:?}");
    let primary = raised("widened-primary", json!([primary()]));
    assert!(primary.is_empty(), "the primary raises none: {primary:#?}");
}

/// The hello-world campaign with an axolotl actor set out at the keeper's
/// talk, and the plays given.
fn axolotl(name: &str, plays: Value) -> PathBuf {
    play_campaign(name, plays, |q| {
        q["content"]["actors"] = json!([{
            "id": "actor/axo", "entity": "minecraft:axolotl", "anchor": "spawn",
            "offset": [2, 0, 0], "facing": "south", "tier": "elite", "vulnerable": true,
        }]);
        q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap()
            .push(json!({"type": "spawn-actor", "actor": "actor/axo",
                         "happening": {"verb": "arrives", "text": "the axolotl is set out"}}));
    })
}

/// **A `yields` the table reads is read, and one it does not is stated**
/// (acceptance 8's second half, at validate): a performed bucket on an
/// axolotl yielding the axolotl bucket is a row of the table; the same use
/// yielding a cod bucket is not; a granted act's yield is applied.
#[test]
fn a_yield_is_read_stated_or_applied() {
    let scoop = |item: &str, granted: bool| {
        with_step(
            1,
            json!({"do": "use-body", "body": "actor/axo", "with": "minecraft:water_bucket",
                   "granted": granted, "yields": {"item": item}}),
        )
    };
    for (name, play, want) in [
        (
            "yield-read",
            scoop("minecraft:axolotl_bucket", false),
            "yields: 1 read, 0 stated, 0 applied",
        ),
        (
            "yield-stated",
            scoop("minecraft:cod_bucket", false),
            "yields: 0 read, 1 stated, 0 applied",
        ),
        (
            "yield-applied",
            scoop("minecraft:axolotl_bucket", true),
            "yields: 0 read, 0 stated, 1 applied",
        ),
    ] {
        let dir = axolotl(name, json!([play]));
        let o = run("validate", &dir, &[]);
        let all =
            String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr);
        let line = all
            .lines()
            .find(|l| l.contains("play binding:"))
            .unwrap_or_else(|| panic!("{name}: no play binding line: {all}"));
        println!("{name}: {line}");
        assert!(line.contains(want), "{name}: {line}");
    }
}

/// **The ninth arm in each form a use takes** (spec-0147 §2.2): a use in the
/// air of the item, and a use on a block or a body with it in hand, are each
/// refused at their step for both items the pinned jar's table holds; a
/// strike with it makes no use and is silent.
#[test]
fn a_use_holding_a_block_placing_item_is_refused_in_every_form() {
    let mut forms = 0;
    for item in ["minecraft:lily_pad", "minecraft:frogspawn"] {
        for (name, step) in [
            ("use-item", json!({"do": "use-item", "item": item})),
            (
                "use-block",
                json!({"do": "use-block", "at": "area/keep", "with": item}),
            ),
            (
                "use-body",
                json!({"do": "use-body", "body": "npc/keeper", "with": item}),
            ),
        ] {
            let tag = format!("{name}-{}", item.trim_start_matches("minecraft:"));
            let got = raised(&tag, json!([with_step(1, step)]));
            assert!(
                got.iter()
                    .any(|(c, p, _)| c == "DW1160" && p == "/content/plays/0/steps/1"),
                "{tag}: DW1160 not raised at the step: {got:#?}"
            );
            forms += 1;
        }
    }
    println!("forms refused: {forms}");
    let strike = raised(
        "strike-lily-pad",
        json!([with_step(
            1,
            json!({"do": "strike-body", "body": "npc/keeper", "with": "minecraft:lily_pad"})
        )]),
    );
    assert!(
        !strike.iter().any(|(c, _, _)| c == "DW1160"),
        "a strike makes no use: {strike:#?}"
    );
}
