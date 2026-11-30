//! **A condition ships** (spec-0145 round 4): every new code is raised at its
//! pointer and silent on the repaired document; a gate reads a condition
//! through its views, leaning on a story-only one exactly as on the same
//! terms written in the gate's own fields and reading any other at its worst;
//! the build writes the condition tick, its seed, its guard term and its
//! ledger.
//!
//! Every campaign here is the hello-world fixture with a datum, a flag and
//! the conditions under test added, validated and built by the binary over
//! the pinned test library.

use crate::content_copy::{build, campaign, diags, run, tree};

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// The codes this round raises or widens.
const CODES: [&str; 14] = [
    "DW1146", "DW1147", "DW1148", "DW1153", "DW1154", "DW1155", "DW1156", "DW1157", "DW1158",
    "DW0112", "DW0503", "DW0847", "DW0502", "DW0501",
];

/// The hello-world campaign with a party datum `state/laps` the keeper's beat
/// sets to 3, a player datum `state/tokens`, the flag `flag/talked` the same
/// beat sets, `conditions` declared, and `edit` applied to the quests
/// document after.
pub(crate) fn cond_campaign(
    name: &str,
    conditions: Value,
    edit: impl FnOnce(&mut Value),
) -> PathBuf {
    let dir = campaign(&format!("cond-{name}"), &[]);
    let path = dir.join("quests.json");
    let mut q: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let talk = q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
        .as_array_mut()
        .unwrap();
    talk.push(json!({
        "type": "set-state", "state": "state/laps", "value": 3,
        "happening": {"text": "the laps are counted", "verb": "learns"},
    }));
    talk.push(json!({
        "type": "set-flag", "flag": "flag/talked",
        "happening": {"text": "the keeper has spoken", "verb": "learns"},
    }));
    talk.push(json!({
        "type": "set-state", "state": "state/tokens", "value": 1,
        "happening": {"text": "a token is handed over", "verb": "learns"},
    }));
    q["content"]["state"] = json!([
        {"id": "state/laps", "scope": "party", "initial": 0, "note": "laps run"},
        {"id": "state/tokens", "scope": "player", "initial": 0, "note": "tokens held"},
    ]);
    q["content"]["quests"][0]["on_complete"]
        .as_array_mut()
        .unwrap()
        .insert(
            0,
            json!({
                "type": "narrate", "text": "The laps are counted.",
                "when": {"requires_state": [{"state": "state/laps", "op": "at-least", "value": 0}]},
            }),
        );
    q["content"]["conditions"] = conditions;
    edit(&mut q);
    std::fs::write(&path, serde_json::to_vec_pretty(&q).unwrap()).unwrap();
    // The player datum is read where it is a player's: the lore's way back.
    let path = dir.join("dialogue.json");
    let mut d: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    d["content"]["dialogues"][0]["nodes"][1]["options"][0]["requires_state"] =
        json!([{"state": "state/tokens", "op": "at-least", "value": 0}]);
    std::fs::write(&path, serde_json::to_vec_pretty(&d).unwrap()).unwrap();
    dir
}

/// A line of narration in the keeper's beat, gated on `cond`.
fn gate_beat_on(q: &mut Value, cond: &str) {
    q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "type": "narrate", "text": "The laps are run.",
            "when": {"requires_conditions": [cond]},
        }));
}

/// The diagnostics of `verb` over `dir` whose code this round raises.
pub(crate) fn codes(verb: &str, dir: &Path) -> Vec<(String, String, String)> {
    let o = run(verb, dir, &[]);
    diags(&o)
        .into_iter()
        .filter(|(c, _, _)| CODES.contains(&c.as_str()))
        .collect()
}

/// The primary every refusal below is one edit of: a `party` condition on the
/// datum, read by the keeper's beat.
fn primary() -> Value {
    json!([{
        "id": "condition/laps-run", "subject": "party",
        "test": ["if score {{score:state/laps}} matches 3.."],
        "note": "three laps",
    }])
}

#[test]
fn the_primary_validates_and_states_its_binding() {
    let dir = cond_campaign("primary", primary(), |q| {
        gate_beat_on(q, "condition/laps-run")
    });
    let o = run("validate", &dir, &[]);
    let got: Vec<_> = diags(&o)
        .into_iter()
        .filter(|(c, _, _)| CODES.contains(&c.as_str()))
        .collect();
    assert!(got.is_empty(), "{got:#?}");
    let all = String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr);
    let line = all
        .lines()
        .find(|l| l.contains("condition binding:"))
        .unwrap_or_else(|| panic!("no binding line: {all}"));
    println!("{line}");
    assert!(
        line.contains("1 condition(s) — 1 party, 0 player"),
        "{line}"
    );
    assert!(line.contains("1 atom(s): 1 story"), "{line}");
    assert!(line.contains("standing: 1 story-only"), "{line}");
    assert!(
        line.contains("1 gate term(s) at 1 of 13 gate sites"),
        "{line}"
    );
    assert!(
        line.contains("leaned on at 1 site(s), read at worst at 0"),
        "{line}"
    );
}

#[test]
fn a_campaign_with_no_condition_states_zero() {
    let dir = campaign("cond-none", &[]);
    let o = run("validate", &dir, &[]);
    let all = String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr);
    let line = all
        .lines()
        .find(|l| l.contains("condition binding:"))
        .unwrap_or_else(|| panic!("no binding line: {all}"));
    println!("{line}");
    assert!(
        line.contains("0 condition(s) — 0 party, 0 player; 0 atom(s)"),
        "{line}"
    );
    assert!(line.contains("tick: 0 line(s)"), "{line}");
}

/// **Each code at its pointer, silent on the repaired document**
/// (acceptance 4, 5, 7, 11; spec-0145 §9): one edit of the primary per arm,
/// each raising exactly its code at the pointer named, and the primary (the
/// repair of every one) raising none.
#[test]
fn each_code_is_raised_at_its_pointer_and_silent_on_the_repaired_document() {
    let one = |subject: &str, clause: &str| json!([{"id": "condition/laps-run", "subject": subject, "test": [clause]}]);
    let at0 = "/content/conditions/0/test/0";
    type Edit = Box<dyn Fn(&mut Value)>;
    let gated: Edit = Box::new(|q| gate_beat_on(q, "condition/laps-run"));
    let cases: Vec<(&str, Value, Edit, &str, &str)> = vec![
        (
            "a-condition-with-no-test",
            json!([{"id": "condition/laps-run", "subject": "party", "test": []}]),
            Box::new(|q| gate_beat_on(q, "condition/laps-run")),
            "DW1153",
            "/content/conditions/0/test",
        ),
        (
            "a-malformed-id",
            json!([{"id": "condition/Laps", "subject": "party",
                     "test": ["if score {{score:state/laps}} matches 3.."]}]),
            Box::new(|q| gate_beat_on(q, "condition/Laps")),
            "DW1153",
            "/content/conditions/0/id",
        ),
        (
            "a-clause-that-runs-a-command",
            one("party", "if entity @a run say hi"),
            Box::new(|q| gate_beat_on(q, "condition/laps-run")),
            "DW1154",
            at0,
        ),
        (
            "a-clause-that-calls-a-function",
            one("party", "if function hello-world:f"),
            Box::new(|q| gate_beat_on(q, "condition/laps-run")),
            "DW1154",
            at0,
        ),
        (
            "a-clause-with-a-modifier",
            one("party", "as @a if entity @s"),
            Box::new(|q| gate_beat_on(q, "condition/laps-run")),
            "DW1154",
            at0,
        ),
        (
            "two-clauses-in-one",
            one("party", "if entity @a if entity @a"),
            Box::new(|q| gate_beat_on(q, "condition/laps-run")),
            "DW1154",
            at0,
        ),
        (
            "a-party-condition-that-reads-itself",
            one("party", "if entity @s"),
            Box::new(|q| gate_beat_on(q, "condition/laps-run")),
            "DW1155",
            at0,
        ),
        (
            "a-party-condition-at-a-relative-block",
            one("party", "if block ~ ~ ~ minecraft:stone"),
            Box::new(|q| gate_beat_on(q, "condition/laps-run")),
            "DW1155",
            at0,
        ),
        (
            "a-party-condition-by-distance",
            one("party", "if entity @a[distance=..3]"),
            Box::new(|q| gate_beat_on(q, "condition/laps-run")),
            "DW1155",
            at0,
        ),
        (
            "a-party-condition-by-volume",
            one("party", "if entity @a[dx=3]"),
            Box::new(|q| gate_beat_on(q, "condition/laps-run")),
            "DW1155",
            at0,
        ),
        (
            "a-condition-nothing-reads",
            primary(),
            Box::new(|_| {}),
            "DW1156",
            "/content/conditions/0",
        ),
        (
            "a-task-gated-on-a-score-of-the-contents",
            one("party", "if score #laps own.race matches 3.."),
            Box::new(|q| {
                q["content"]["quests"][0]["objectives"][1]["requires_conditions"] =
                    json!(["condition/laps-run"]);
            }),
            "DW1157",
            "/content/quests/0/objectives/1/requires_conditions/0",
        ),
        (
            "a-flag-read-as-zero",
            one("party", "if score {{score:flag/talked}} matches 0"),
            Box::new(|q| gate_beat_on(q, "condition/laps-run")),
            "DW1158",
            at0,
        ),
        (
            "a-clause-the-game-does-not-parse",
            one("party", "if nonsense"),
            Box::new(|q| gate_beat_on(q, "condition/laps-run")),
            "DW1147",
            at0,
        ),
        (
            "a-clause-with-macro-text",
            one("party", "if score #laps own.race matches $(n)"),
            Box::new(|q| gate_beat_on(q, "condition/laps-run")),
            "DW1147",
            at0,
        ),
        (
            "a-condition-on-a-block-the-game-lacks",
            one("party", "if block 0 64 0 minecraft:no_such_block"),
            Box::new(|q| gate_beat_on(q, "condition/laps-run")),
            "DW1148",
            at0,
        ),
        (
            "a-condition-over-a-condition",
            json!([
                {"id": "condition/laps-run", "subject": "party",
                 "test": ["if score {{score:condition/other}} matches 1"]},
                {"id": "condition/other", "subject": "party",
                 "test": ["if score {{score:state/laps}} matches 1.."]},
            ]),
            Box::new(|q| {
                gate_beat_on(q, "condition/laps-run");
                gate_beat_on(q, "condition/other");
            }),
            "DW1146",
            at0,
        ),
        (
            "a-gate-on-a-condition-nobody-declared",
            primary(),
            Box::new(|q| {
                gate_beat_on(q, "condition/laps-run");
                gate_beat_on(q, "condition/nobody");
            }),
            "DW0112",
            "/content/quests/0/on_objective_complete/obj/talk/5/when/requires_conditions/0",
        ),
        (
            "a-members-condition-on-the-partys-gate",
            one("player", "if score {{score:state/tokens}} matches 1.."),
            Box::new(|q| {
                q["content"]["quests"][0]["objectives"][1]["requires_conditions"] =
                    json!(["condition/laps-run"]);
            }),
            "DW0503",
            "/content/quests/0/objectives/1/requires_conditions/0",
        ),
        (
            "a-party-condition-on-a-members-datum",
            one("party", "if score {{score:state/tokens}} matches 1.."),
            Box::new(|q| gate_beat_on(q, "condition/laps-run")),
            "DW0503",
            at0,
        ),
        (
            "a-condition-that-contradicts-its-gate",
            primary(),
            Box::new(|q| {
                q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!({
                        "type": "narrate", "text": "Never.",
                        "when": {
                            "requires_conditions": ["condition/laps-run"],
                            "requires_state": [{"state": "state/laps", "op": "at-most", "value": 2}],
                        },
                    }));
            }),
            "DW0847",
            "/content/quests/0/on_objective_complete/obj/talk/4/when",
        ),
        (
            "a-condition-that-contradicts-itself",
            json!([{"id": "condition/laps-run", "subject": "party", "test": [
                "if score {{score:state/laps}} matches 5..",
                "if score {{score:state/laps}} matches ..3",
            ]}]),
            Box::new(|q| gate_beat_on(q, "condition/laps-run")),
            "DW0847",
            "/content/conditions/0/test",
        ),
    ];
    let mut raised = 0;
    for (name, conds, edit, code, pointer) in &cases {
        let dir = cond_campaign(name, conds.clone(), |q| edit(q));
        let got = codes("validate", &dir);
        let hit: Vec<_> = got.iter().filter(|(c, _, _)| c == code).collect();
        assert!(
            hit.iter().any(|(_, p, _)| p == pointer),
            "{name}: wants {code} at {pointer}, got {got:#?}"
        );
        println!("{name}: {code} at {pointer}: {}", hit[0].2);
        raised += 1;
    }
    let dir = cond_campaign("repaired", primary(), |q| gated(q));
    let got = codes("validate", &dir);
    assert!(
        got.is_empty(),
        "the repaired document raises none: {got:#?}"
    );
    println!(
        "condition refusals: {raised} of {} arm(s) raised at their pointer; the repaired \
         document raises 0",
        cases.len()
    );
}

/// **The same four forms validate in a `player` condition** (acceptance 5),
/// and a `player` condition validates on a dialogue option, a gate read as the
/// player.
#[test]
fn a_members_condition_holds_what_a_partys_may_not() {
    for (name, clause) in [
        ("self", "if entity @s"),
        ("relative", "if block ~ ~-1 ~ minecraft:stone"),
        ("distance", "if entity @a[distance=..3]"),
        ("volume", "if entity @a[dx=3]"),
    ] {
        let dir = cond_campaign(
            &format!("player-{name}"),
            json!([{"id": "condition/near", "subject": "player", "test": [clause]}]),
            |_| {},
        );
        let path = dir.join("dialogue.json");
        let mut d: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        d["content"]["dialogues"][0]["nodes"][0]["options"][0]["requires_conditions"] =
            json!(["condition/near"]);
        std::fs::write(&path, serde_json::to_vec_pretty(&d).unwrap()).unwrap();
        let got = codes("validate", &dir);
        assert!(got.is_empty(), "{name}: {got:#?}");
    }
}

/// The lowered tick line of the built tree for `dir`, and the tree.
pub(crate) fn built(dir: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    let out = dir.join("out");
    let r = build(dir, &out);
    assert!(
        r.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    tree(&out)
}

pub(crate) fn text(t: &std::collections::BTreeMap<String, Vec<u8>>, path: &str) -> String {
    String::from_utf8(
        t.get(path)
            .unwrap_or_else(|| panic!("no {path} in the tree"))
            .clone(),
    )
    .unwrap()
}

/// **The value** (acceptance 6): the condition tick holds two lines per
/// condition in declaration order and is called first by `tick`; `setup`
/// seeds each party condition; changing one clause of one condition moves
/// exactly that condition's second line. A story-only term the gate leans on
/// is written as its lowered terms; any other as the score read as holding.
#[test]
fn the_tick_holds_two_lines_per_condition_and_the_guard_reads_them() {
    let conds = json!([
        {"id": "condition/laps-run", "subject": "party",
         "test": ["if score {{score:state/laps}} matches 3.."]},
        {"id": "condition/near-pig", "subject": "player",
         "test": ["if entity @e[type=minecraft:pig,distance=..4]"]},
        {"id": "condition/pigs-out", "subject": "party",
         "test": ["unless entity @e[type=minecraft:pig]"]},
    ]);
    let edit = |q: &mut Value| {
        gate_beat_on(q, "condition/laps-run");
        gate_beat_on(q, "condition/pigs-out");
    };
    let dir = cond_campaign("tick", conds.clone(), edit);
    let path = dir.join("dialogue.json");
    let mut d: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    d["content"]["dialogues"][0]["nodes"][0]["options"][0]["requires_conditions"] =
        json!(["condition/near-pig"]);
    std::fs::write(&path, serde_json::to_vec_pretty(&d).unwrap()).unwrap();
    let t = built(&dir);
    let ns = "datapack/data/hello-world/function";
    let tick = text(&t, &format!("{ns}/condition_tick.mcfunction"));
    let lines: Vec<&str> = tick.lines().collect();
    println!("condition tick:\n{tick}");
    assert_eq!(lines.len(), 6, "two lines per condition: {tick}");
    assert_eq!(
        lines,
        [
            "execute unless entity @a[tag=dw_cutscene] run scoreboard players set #party dw.c_laps_run 0",
            "execute unless entity @a[tag=dw_cutscene] if score #party dw.s_laps matches 3.. run scoreboard players set #party dw.c_laps_run 1",
            "execute as @a[tag=!dw_cutscene] at @s run scoreboard players set @s dw.c_near_pig 0",
            "execute as @a[tag=!dw_cutscene] at @s if entity @e[type=minecraft:pig,distance=..4] run scoreboard players set @s dw.c_near_pig 1",
            "execute unless entity @a[tag=dw_cutscene] run scoreboard players set #party dw.c_pigs_out 0",
            "execute unless entity @a[tag=dw_cutscene] unless entity @e[type=minecraft:pig] run scoreboard players set #party dw.c_pigs_out 1",
        ]
    );
    let main_tick = text(&t, &format!("{ns}/tick.mcfunction"));
    assert_eq!(
        main_tick.lines().next(),
        Some("function hello-world:condition_tick"),
        "the condition tick is called first"
    );
    let setup: String = t
        .iter()
        .filter(|(k, _)| k.starts_with(&format!("{ns}/setup")))
        .map(|(_, v)| String::from_utf8_lossy(v).to_string())
        .collect();
    for l in [
        "scoreboard objectives add dw.c_laps_run dummy",
        "scoreboard objectives add dw.c_near_pig dummy",
        "scoreboard objectives add dw.c_pigs_out dummy",
        "scoreboard players set #party dw.c_laps_run 0",
        "scoreboard players set #party dw.c_pigs_out 0",
    ] {
        assert!(setup.lines().any(|x| x == l), "setup lacks `{l}`");
    }
    let all: String = t
        .iter()
        .filter(|(k, _)| k.starts_with("datapack/") && k.ends_with(".mcfunction"))
        .map(|(_, v)| String::from_utf8_lossy(v).to_string())
        .collect();
    assert!(
        all.contains("if score #party dw.c_pigs_out matches 1"),
        "an opaque term is its score read as holding"
    );
    assert!(
        all.contains("if score @s dw.c_near_pig matches 1"),
        "a player condition is read on @s where the option is computed"
    );
    assert!(
        !all.contains("if score #party dw.c_laps_run matches 1"),
        "a story-only term the gate leans on is written as its lowered terms"
    );
    let ledger: Value = serde_json::from_slice(&t["validation/conditions.json"]).unwrap();
    println!("validation/conditions.json: {ledger:#}");
    assert_eq!(ledger["conditions"], 3);
    assert_eq!(ledger["rows"].as_array().unwrap().len(), 3);
    assert_eq!(
        ledger["rows"][0]["clauses"][0]["row"],
        "score target targetObjective matches range"
    );

    // One clause of one condition changed moves exactly that condition's
    // second line.
    let mut moved = conds.clone();
    moved[2]["test"][0] = json!("unless entity @e[type=minecraft:cow]");
    let dir2 = cond_campaign("tick-moved", moved, edit);
    std::fs::write(
        dir2.join("dialogue.json"),
        serde_json::to_vec_pretty(&d).unwrap(),
    )
    .unwrap();
    let t2 = built(&dir2);
    let tick2 = text(&t2, &format!("{ns}/condition_tick.mcfunction"));
    let diff: Vec<usize> = tick
        .lines()
        .zip(tick2.lines())
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(
        diff,
        vec![5],
        "only the changed condition's second line moves"
    );
}

/// **A flag only a shut producer sets is `DW0203`, naming the condition**
/// (acceptance 8): the exit waits on a flag the keeper's beat sets under a
/// condition the proof cannot lean on. The same campaign with the condition
/// made story-only, on a flag the beat sets before it, completes.
#[test]
fn a_flag_only_a_shut_producer_sets_is_dw0203_naming_the_condition() {
    let edit = |q: &mut Value| {
        q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "type": "set-flag", "flag": "flag/opened",
                "when": {"requires_conditions": ["condition/raced"]},
                "happening": {"text": "the way is opened", "verb": "opens"},
            }));
        q["content"]["quests"][0]["objectives"][1]["requires_flags"] = json!(["flag/opened"]);
    };
    let opaque = cond_campaign(
        "shut-producer",
        json!([{"id": "condition/raced", "subject": "party",
                "test": ["if score #laps own.race matches 3.."]}]),
        edit,
    );
    let o = run("analyze", &opaque, &[]);
    let d = diags(&o);
    let hit = d
        .iter()
        .find(|(c, _, _)| c == "DW0203")
        .unwrap_or_else(|| panic!("no DW0203: {d:#?}"));
    println!("DW0203: {}", hit.2);
    assert!(hit.2.contains("condition/raced"), "{}", hit.2);
    assert!(
        hit.2.contains("if score #laps own.race matches 3.."),
        "{}",
        hit.2
    );

    let leaned = cond_campaign(
        "leaned-producer",
        json!([{"id": "condition/raced", "subject": "party",
                "test": ["if score {{score:flag/talked}} matches 1"]}]),
        edit,
    );
    let o = run("analyze", &leaned, &[]);
    let d = diags(&o);
    assert!(
        !d.iter().any(|(c, _, _)| c == "DW0203"),
        "a story-only condition is leaned on: {d:#?}"
    );
}

/// **A story-only condition answers as its terms written in the gate**
/// (acceptance 8): a generated pair of documents per case — the exit gated on
/// terms in its own fields, and on a condition whose clauses say the same —
/// raises the same completability codes at the same pointers.
#[test]
fn a_story_only_condition_answers_as_its_terms_in_the_gate() {
    let cases: Vec<(&str, Value, &str)> = vec![
        (
            "flag-set",
            json!({"requires_flags": ["flag/talked"]}),
            "if score {{score:flag/talked}} matches 1",
        ),
        (
            "flag-never",
            json!({"requires_flags": ["flag/never"]}),
            "if score {{score:flag/never}} matches 1",
        ),
        (
            "flag-forbidden",
            json!({"forbids_flags": ["flag/talked"]}),
            "unless score {{score:flag/talked}} matches 1",
        ),
        (
            "datum-reached",
            json!({"requires_state": [{"state": "state/laps", "op": "at-least", "value": 3}]}),
            "if score {{score:state/laps}} matches 3..",
        ),
        (
            "datum-unreached",
            json!({"requires_state": [{"state": "state/laps", "op": "at-least", "value": 4}]}),
            "if score {{score:state/laps}} matches 4..",
        ),
    ];
    let completability = ["DW0201", "DW0202", "DW0203", "DW0204", "DW0858", "DW0879"];
    for (name, terms, clause) in &cases {
        let written = cond_campaign(&format!("pair-w-{name}"), json!([]), |q| {
            for (k, v) in terms.as_object().unwrap() {
                q["content"]["quests"][0]["objectives"][1][k] = v.clone();
            }
        });
        let leaned = cond_campaign(
            &format!("pair-c-{name}"),
            json!([{"id": "condition/same", "subject": "party", "test": [clause]}]),
            |q| {
                q["content"]["quests"][0]["objectives"][1]["requires_conditions"] =
                    json!(["condition/same"]);
            },
        );
        let read = |dir: &Path| -> Vec<(String, String)> {
            let mut v: Vec<(String, String)> = diags(&run("analyze", dir, &[]))
                .into_iter()
                .filter(|(c, _, _)| completability.contains(&c.as_str()))
                .map(|(c, p, _)| (c, p))
                .collect();
            v.sort();
            v
        };
        let (a, b) = (read(&written), read(&leaned));
        println!("{name}: written {a:?}, condition {b:?}");
        assert_eq!(a, b, "{name}");
    }
}

/// **A way only a consumer read as open lays is `DW0546`** (acceptance 8,
/// spec-0145 §7): the keeper's forced beat clears the doorway's floor and lays
/// one plank back under a condition the proof cannot lean on — to the proof
/// that needs the plank, a beat the party can skip. The same plank under a
/// story-only condition on a flag the same beat sets first carries the path.
#[test]
fn a_way_only_a_consumer_read_as_open_lays_is_dw0546() {
    use crate::optional_footing::{
        FORCED_CLEAR, PLANK_FILL, parse_hw, prefabs_with_doorway_anchors, quests_doc, try_build,
    };
    let plank: Value = serde_json::from_str(PLANK_FILL).unwrap();
    let doc = |clause: &str| -> String {
        let mut q: Value = serde_json::from_str(&quests_doc(FORCED_CLEAR, "")).unwrap();
        let talk = q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap();
        talk.push(json!({"type": "set-flag", "flag": "flag/talked"}));
        let mut p = plank.clone();
        p["when"] = json!({"requires_conditions": ["condition/plank"]});
        talk.push(p);
        q["content"]["conditions"] =
            json!([{"id": "condition/plank", "subject": "party", "test": [clause]}]);
        serde_json::to_string(&q).unwrap()
    };
    let dir = prefabs_with_doorway_anchors("dw-condition-footing");
    let mut opaque = parse_hw(&doc("if score #planks own.laid matches 1.."));
    delvec::compiler::condition::install(&mut opaque);
    match try_build(&opaque, &dir) {
        Err(delvec::compiler::emit::BuildFailure::Diagnostic { code, message }) => {
            println!("{code}: {message}");
            assert_eq!(code, "DW0546", "{message}");
        }
        other => panic!("footing laid under an opaque condition carries no forced leg: {other:?}"),
    }
    let mut leaned = parse_hw(&doc("if score {{score:flag/talked}} matches 1"));
    delvec::compiler::condition::install(&mut leaned);
    try_build(&leaned, &dir)
        .expect("footing under a story-only condition that holds carries the path");
    let _ = std::fs::remove_dir_all(&dir);
}

/// **A condition on a score of the content's own builds** (spec-0145 §3): the
/// campaign's function keeps the score, a `run` effect calls it, and the tick
/// reads it; a score nothing has written is false to `if`, which is what the
/// author means, so the build refuses nothing. With no line of the build
/// creating the objective at all, the read is `DW0495`.
#[test]
fn a_condition_on_a_score_of_the_contents_builds() {
    let keep =
        b"scoreboard objectives add own.race dummy\nscoreboard players add #laps own.race 1\n";
    let make = |name: &str, with_function: bool| {
        let dir = cond_campaign(
            name,
            json!([{"id": "condition/raced", "subject": "party",
                    "test": ["if score #laps own.race matches 3.."]}]),
            |q| {
                gate_beat_on(q, "condition/raced");
                if with_function {
                    q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
                        .as_array_mut()
                        .unwrap()
                        .push(json!({"type": "run", "function": "keep"}));
                }
            },
        );
        if with_function {
            let p = dir.join("content/function/keep.mcfunction");
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, keep).unwrap();
        }
        dir
    };
    let dir = make("content-score", true);
    let t = built(&dir);
    let tick = text(
        &t,
        "datapack/data/hello-world/function/condition_tick.mcfunction",
    );
    assert!(
        tick.contains("if score #laps own.race matches 3.."),
        "{tick}"
    );
    let dir = make("content-score-uncreated", false);
    let out = dir.join("out");
    let r = build(&dir, &out);
    let d = diags(&r);
    println!("{d:#?}");
    assert!(
        !r.status.success(),
        "a read of an objective no line creates is refused"
    );
    let hit = d
        .iter()
        .find(|(c, _, _)| c == "DW0495")
        .unwrap_or_else(|| panic!("no DW0495: {d:#?}"));
    assert!(hit.2.contains("/content/conditions/0/test"), "{}", hit.2);
}

/// **A datum a condition not leaned on writes is undatable** (acceptance 8,
/// spec-0145 §7, the `to_abstain` side for a datum): the keeper's beat adds a
/// second `set-state` of `state/laps`, which a forced gate reads, gated on a
/// condition. Over a score of the content's own — a condition no proof leans
/// on — the write may or may not run, so no ordered walk can date the datum,
/// and the `DW0879` binding counts it undatable; over the keeper's own flag,
/// a story-only condition the proofs lean on, the write is dated and the
/// count is the campaign's without it.
#[test]
fn a_set_state_under_a_condition_not_leaned_on_is_undatable_in_the_dw0879_binding() {
    let undatable = |name: &str, clause: &str| -> (usize, String) {
        let dir = cond_campaign(
            name,
            json!([{"id": "condition/c", "subject": "party", "test": [clause]}]),
            |q| {
                q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!({
                        "type": "set-state", "state": "state/laps", "value": 5,
                        "when": {"requires_conditions": ["condition/c"]},
                        "happening": {"text": "the laps are counted again", "verb": "learns"},
                    }));
            },
        );
        let loaded = delvec::compiler::load::load_campaign_dir(&dir).expect("loads");
        let c = delvec::compiler::load::parse_loaded(&loaded).expect("parses");
        let (_, b) = delvec::compiler::statepath::check(&c);
        (b.walk.undatable, b.line())
    };
    let (opaque, line) = undatable("undatable-opaque", "if score #laps own.race matches 1..");
    println!("opaque: {line}");
    let (leaned, line) = undatable(
        "undatable-leaned",
        "if score {{score:flag/talked}} matches 1",
    );
    println!("leaned: {line}");
    assert!(
        opaque > leaned,
        "a write under a condition no proof leans on is undatable: {opaque} vs {leaned}"
    );
}
