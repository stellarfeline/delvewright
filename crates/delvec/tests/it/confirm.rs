//! **An act that asks first** (spec-0156): what the build emits for the
//! hello-world door and exit, each naming the one confirmation, what it writes
//! of it into the exported path and the generated tests, and that a campaign
//! that declares none carries none of it.

use crate::content_copy::{build, campaign, diags, run, tree};

use std::collections::BTreeMap;

use serde_json::{Value, json};

type Tree = BTreeMap<String, Vec<u8>>;

fn doc(name: &str) -> Value {
    let p = crate::common::hello_world_dir().join(name);
    serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap()
}

/// Hello-world with `edit` applied to its quests, dialogue and classes.
fn built(name: &str, edit: impl FnOnce(&mut Value, &mut Value, &mut Value)) -> Tree {
    let (mut q, mut d, mut c) = (
        doc("quests.json"),
        doc("dialogue.json"),
        doc("classes.json"),
    );
    edit(&mut q, &mut d, &mut c);
    let bytes = |v: &Value| serde_json::to_vec_pretty(v).unwrap();
    let dir = campaign(
        &format!("confirm-{name}"),
        &[
            ("quests.json", &bytes(&q)),
            ("dialogue.json", &bytes(&d)),
            ("classes.json", &bytes(&c)),
        ],
    );
    let out = dir.with_extension("out");
    let _ = std::fs::remove_dir_all(&out);
    let o = build(&dir, &out);
    assert!(
        o.status.success(),
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    tree(&out)
}

/// The door (a dialogue option, act 1) and the exit (a place, act 2) both ask.
fn asks(q: &mut Value, d: &mut Value) {
    q["content"]["confirms"] = json!([
        {"id": "confirm/the-door", "question": "Have the door opened?", "yes": "Open it",
         "no": "Leave it", "seconds": 40},
    ]);
    q["content"]["quests"][0]["objectives"][1]["confirm"] = json!("confirm/the-door");
    d["content"]["dialogues"][0]["nodes"][0]["options"][1]["confirm"] = json!("confirm/the-door");
}

fn text<'a>(t: &'a Tree, path: &str) -> &'a str {
    std::str::from_utf8(t.get(path).unwrap_or_else(|| panic!("no {path}"))).unwrap()
}

fn function<'a>(t: &'a Tree, name: &str) -> &'a str {
    text(
        t,
        &format!("datapack/data/hello-world/function/{name}.mcfunction"),
    )
}

#[test]
fn a_campaign_that_declares_none_carries_nothing_of_it() {
    let t = built("none", |_, _, _| {});
    for (p, b) in t.iter().filter(|(p, _)| p.contains("datapack/")) {
        let s = String::from_utf8_lossy(b);
        assert!(
            !s.contains("dw.cf") && !s.contains("#cf_") && !p.contains("/cf_"),
            "{p} speaks of a confirmation"
        );
    }
    let path: Value = serde_json::from_str(text(&t, "critical-path.json")).unwrap();
    assert_eq!(path["confirms"], Value::Null);
}

#[test]
fn an_act_that_asks_stops_at_its_question_and_happens_once_all_agree() {
    let t = built("asks", |q, d, _| asks(q, d));
    // The option's handler ends in its question; what it does is its own.
    let handler = function(&t, "dlg_keeper_2");
    assert!(
        handler
            .trim_end()
            .ends_with("function hello-world:cf_ask_1"),
        "{handler}"
    );
    assert!(!handler.contains("complete_"), "{handler}");
    assert!(function(&t, "cf_do_1").contains("complete_"));
    // The exit's place asks, and completes nothing on the tick.
    let tick = function(&t, "tick");
    assert!(tick.contains("run function hello-world:cf_ask_2"), "{tick}");
    assert!(!tick.contains("complete_exit"), "{tick}");
    // One way to carry an act out, and it is behind the last yes.
    let callers: Vec<&String> = t
        .iter()
        .filter(|(p, b)| {
            p.starts_with("datapack/") && String::from_utf8_lossy(b).contains("hello-world:cf_do_")
        })
        .map(|(p, _)| p)
        .collect();
    assert_eq!(callers.len(), 1, "{callers:?}");
    assert!(callers[0].ends_with("/cf_pass.mcfunction"));
    assert!(function(&t, "cf_tick").contains(
        "execute unless entity @a[tag=dw_cf_wait] run return run function hello-world:cf_pass"
    ));
}

/// A question takes nobody's screen but that of whoever began it from one:
/// everybody asked has a line in chat, a sound and the line over the hotbar.
#[test]
fn only_the_screen_the_act_was_made_on_is_taken() {
    let t = built("screen", |q, d, _| asks(q, d));
    let shows: Vec<(&String, String)> = t
        .iter()
        .filter(|(p, _)| p.contains("/function/cf_") && p.starts_with("datapack/"))
        .flat_map(|(p, b)| {
            String::from_utf8_lossy(b)
                .lines()
                .filter(|l| {
                    l.contains("dialog show") || l.contains("gamemode") || l.contains("tp ")
                })
                .map(|l| (p, l.to_string()))
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(shows.len(), 2, "{shows:?}");
    for (p, l) in &shows {
        assert!(l.ends_with("dialog show @s hello-world:confirm_1"), "{l}");
        assert!(p.ends_with("cf_ask_1.mcfunction") || p.ends_with("cf_again.mcfunction"));
    }
    let told = function(&t, "cf_told");
    assert_eq!(
        told.lines().next(),
        Some("scoreboard players enable @s dw.cf"),
        "whoever is asked may answer at once: a wait that ends this tick had it locked"
    );
    assert_eq!(
        told.matches("tellraw @s").count(),
        2,
        "one line per act: {told}"
    );
    assert!(told.contains("playsound"), "{told}");
    let line = function(&t, "cf_line");
    assert!(line.contains(r#""keybind":"key.chat""#), "{line}");
    assert!(line.contains("@a[tag=dw_cf_wait]"), "the names: {line}");
}

/// A serial is never given twice, so an answer kept from an earlier question
/// is no answer to a later one: `setup` runs on every load.
#[test]
fn the_serial_of_a_question_outlives_a_reload() {
    let t = built("serial", |q, d, _| asks(q, d));
    for (p, b) in t.iter().filter(|(p, _)| p.starts_with("datapack/")) {
        assert!(
            !String::from_utf8_lossy(b).contains("players set #cf_n "),
            "{p} takes the serial back"
        );
    }
}

/// Each field moves an emitted byte.
#[test]
fn each_field_moves_an_emitted_byte() {
    let base = built("field", |q, d, _| asks(q, d));
    for (field, value) in [
        ("question", json!("Really?")),
        ("yes", json!("Do")),
        ("no", json!("Do not")),
        ("seconds", json!(41)),
    ] {
        let moved = built(&format!("field-{field}"), |q, d, _| {
            asks(q, d);
            q["content"]["confirms"][0][field] = value;
        });
        let differs = base
            .iter()
            .filter(|(p, b)| {
                (p.starts_with("datapack/") || p.starts_with("resourcepack"))
                    && moved.get(*p) != Some(*b)
            })
            .count();
        assert!(differs > 0, "`{field}` moves nothing");
    }
}

#[test]
fn the_exported_path_names_each_question_and_its_answer() {
    let t = built("path", |q, d, _| asks(q, d));
    let path: Value = serde_json::from_str(text(&t, "critical-path.json")).unwrap();
    assert_eq!(
        path["format_version"],
        delvec::compiler::plan::CRITICAL_PATH_FORMAT_VERSION
    );
    let rows = path["confirms"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for (i, r) in rows.iter().enumerate() {
        let n = i + 1;
        assert_eq!(r["id"], "confirm/the-door");
        assert_eq!(r["says"], "yes", "{r}");
        assert_eq!(r["yes"], format!("/trigger dw.cf set {}", 2 * n));
        assert_eq!(r["no"], format!("/trigger dw.cf set {}", 2 * n + 1));
        assert!(!r["steps"].as_array().unwrap().is_empty(), "{r}");
        assert_eq!(r["ticks"], 800, "{r}");
    }
}

/// An offer no step kind drives is taken by a `mock` step: the path that takes it
/// says yes at that step, and the path that never does says no.
#[test]
fn an_offer_a_mock_step_takes_is_answered_yes() {
    let fixture = crate::common::compiler_fixtures_dir().join("ending-runs");
    let files: Vec<(String, Vec<u8>)> = std::fs::read_dir(&fixture)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .map(|p| {
            let name = p.file_name().unwrap().to_str().unwrap().to_string();
            let mut v: Value = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
            if name == "quests.json" {
                v["content"]["confirms"] = json!([
                    {"id": "confirm/the-candle", "question": "Buy the candle?", "yes": "Buy it",
                     "no": "Leave it"},
                ]);
                v["content"]["shops"][0]["offers"][0]["confirm"] = json!("confirm/the-candle");
            }
            (name, serde_json::to_vec_pretty(&v).unwrap())
        })
        .collect();
    let files: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(n, b)| (n.as_str(), b.as_slice()))
        .collect();
    let dir = campaign("confirm-mock-offer", &files);
    let out = dir.with_extension("out");
    let _ = std::fs::remove_dir_all(&out);
    let o = build(&dir, &out);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stdout));
    let t = tree(&out);
    let (mut taken, mut left) = (0, 0);
    for (name, bytes) in t.iter().filter(|(p, _)| p.ends_with(".json")) {
        let Ok(path) = serde_json::from_slice::<Value>(bytes) else {
            continue;
        };
        let (Some(steps), Some(rows)) = (path["steps"].as_array(), path["confirms"].as_array())
        else {
            continue;
        };
        let at: Vec<usize> = (0..steps.len())
            .filter(|i| steps[*i]["act"] == "shop/stall/offer-0")
            .collect();
        assert_eq!(rows.len(), 1, "{name}");
        assert_eq!(rows[0]["steps"], json!(at), "{name}: {}", rows[0]);
        let says = if at.is_empty() { "no" } else { "yes" };
        assert_eq!(rows[0]["says"], says, "{name}: {}", rows[0]);
        *(if at.is_empty() { &mut left } else { &mut taken }) += 1;
    }
    assert!(taken >= 2 && left >= 2, "{taken} taken, {left} left");
}

/// Four templates per act, each alone on its server; and a template that makes
/// a confirmed act on the way to something else answers its question.
#[test]
fn every_act_has_its_four_generated_tests() {
    let t = built("suite", |q, d, _| asks(q, d));
    let test = "packtest-datapack/data/hello-world/test/";
    for n in 1..=2 {
        for case in ["one", "all", "stop", "left"] {
            let b = text(&t, &format!("{test}confirm_{n}_{case}.mcfunction"));
            assert!(
                b.contains("# @environment hello-world:solo/confirm_"),
                "{b}"
            );
            let spawned = b.matches(" spawn\n").count();
            assert_eq!(spawned, if case == "one" { 0 } else { 2 }, "{b}");
        }
    }
    let rearm = text(&t, &format!("{test}dialogue_trigger_rearm.mcfunction"));
    let lines: Vec<&str> = rearm.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.contains("hello-world:dlg_keeper_2"))
        .expect("the re-arm drives the terminal option");
    assert_eq!(lines[at + 1], "function hello-world:pt_cf_yes");
}

/// With no class to take, nobody is waited for to take one.
#[test]
fn a_campaign_with_no_class_asks_everybody_present() {
    let t = built("classless", |q, d, c| {
        asks(q, d);
        c["content"]["classes"] = json!([]);
    });
    let tick = function(&t, "cf_tick");
    assert!(tick.contains("execute as @a unless score"), "{tick}");
    assert!(!tick.contains("dw.classed"), "{tick}");
}

/// An act made on every tick, an item held in use, does not ask on every tick:
/// its question is shown again only once the act has rested.
#[test]
fn an_act_held_down_asks_once() {
    let t = built("held", |q, d, _| asks(q, d));
    let again = function(&t, "cf_again");
    let shows: Vec<&str> = again
        .lines()
        .filter(|l| l.ends_with("scoreboard players set @s dw.cf_q 0"))
        .collect();
    assert_eq!(
        shows,
        ["execute if score #cf_v dw.sys matches 40.. run scoreboard players set @s dw.cf_q 0"],
        "{again}"
    );
    let kept = "scoreboard players operation @s dw.cf_at = #cf_t dw.sys";
    assert!(again.contains(kept), "{again}");
    assert!(function(&t, "cf_told").contains(kept));
}

/// The binary refuses what cannot be asked, by its own code: a question no act
/// names (`DW1198`) and one on an option that turns a page (`DW1199`).
#[test]
fn the_build_refuses_a_question_nothing_asks_and_one_that_cannot_wait() {
    let refused = |name: &str, edit: &dyn Fn(&mut Value, &mut Value)| {
        let (mut q, mut d) = (doc("quests.json"), doc("dialogue.json"));
        asks(&mut q, &mut d);
        edit(&mut q, &mut d);
        let bytes = |v: &Value| serde_json::to_vec_pretty(v).unwrap();
        let dir = campaign(
            &format!("confirm-refused-{name}"),
            &[("quests.json", &bytes(&q)), ("dialogue.json", &bytes(&d))],
        );
        diags(&run("validate", &dir, &[]))
            .into_iter()
            .map(|(c, p, _)| (c, p))
            .collect::<Vec<_>>()
    };
    assert_eq!(refused("repaired", &|_, _| {}), []);
    assert_eq!(
        refused("unnamed", &|q, _| {
            let mut other = q["content"]["confirms"][0].clone();
            other["id"] = json!("confirm/other");
            q["content"]["confirms"].as_array_mut().unwrap().push(other);
        }),
        [("DW1198".to_string(), "/content/confirms/1".to_string())]
    );
    let next = refused("page", &|_, d| {
        let options = &mut d["content"]["dialogues"][0]["nodes"][0]["options"];
        let at = options
            .as_array()
            .unwrap()
            .iter()
            .position(|o| o.get("next").is_some())
            .expect("the keeper turns a page");
        options[at]["confirm"] = json!("confirm/the-door");
    });
    assert_eq!(next.len(), 1, "{next:?}");
    assert_eq!(next[0].0, "DW1199");
}
