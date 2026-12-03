//! spec-0137 — the journal keeps what was done. The compiler's half, proven on
//! emitted bytes: the surface in the schema; a recorded objective's finished
//! entry as one head page and one page per line the story can write, each its
//! own item modifier appended under its own held score; `record-outcome` as
//! the held score set and the epoch moved; the bytes of a campaign that
//! records nothing; a hidden task kept once it is over; `DW1104`; the pages
//! measured in every language; the ledger and the PackTest.
//!
//! The fixture is hello-world: talk to the keeper (`obj/talk`), then go
//! through the door he opens (`obj/exit`).

use crate::common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildOutput};
use delvec::compiler::load::load_campaign_dir;
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::{FullEntityRegistry, FullItemRegistry, PrefabRegistry};
use delvewright_dsl::{parse_campaign, validate_campaign_with};
use serde_json::{Value, json};

const NS: &str = "hello-world";

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dw-records-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// hello-world with `quests` and `dialogue` patched.
fn fixture(
    tag: &str,
    quests: impl FnOnce(&mut Value),
    dialogue: impl FnOnce(&mut Value),
) -> PathBuf {
    let dir = scratch(tag);
    common::copy_dir_all(&common::hello_world_dir(), &dir);
    common::patch_file(&dir.join("quests.json"), quests);
    common::patch_file(&dir.join("dialogue.json"), dialogue);
    dir
}

fn outcome(objective: &str, line: &str) -> Value {
    json!({"type": "record-outcome", "objective": objective, "line": line})
}

/// The three-site door: a `record`, a line on the keeper's answer, a line in
/// `obj/talk`'s completion bundle, a line in the quest's `on_complete`, and a
/// minute's `limit` with its own line in `on_expire`.
fn three_ways(tag: &str) -> PathBuf {
    fixture(
        tag,
        |q| {
            let exit = &mut q["content"]["quests"][0]["objectives"][1];
            exit["record"] = json!("The keeper's door was the only way on.");
            exit["limit"] = json!({"ticks": 1200, "on_expire": [
                outcome("obj/exit", "We waited too long, and the door shut on us.")
            ]});
            common::objective_effects(q, 0, "obj/talk")
                .push(outcome("obj/exit", "He opened it the moment we asked."));
            q["content"]["quests"][0]["on_complete"]
                .as_array_mut()
                .unwrap()
                .insert(
                    0,
                    outcome("obj/exit", "We went through, and did not look back."),
                );
        },
        |d| {
            d["content"]["dialogues"][0]["nodes"][0]["options"][1]["effects"]
                .as_array_mut()
                .unwrap()
                .insert(0, outcome("obj/exit", "We asked the keeper, politely."));
        },
    )
}

fn diagnostics(dir: &Path) -> Vec<delvewright_dsl::Diagnostic> {
    let loaded = load_campaign_dir(dir).unwrap();
    let campaign = parse_campaign(&loaded.raw).expect("fixture parses");
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    validate_campaign_with(
        &campaign,
        &FullItemRegistry::v1_21_11(),
        &prefabs,
        &FullEntityRegistry::v1_21_11(),
    )
}

fn build(dir: &Path) -> BuildOutput {
    let errors: Vec<_> = diagnostics(dir)
        .into_iter()
        .filter(|d| d.severity() == delvewright_dsl::Severity::Error)
        .collect();
    assert!(errors.is_empty(), "the fixture must validate: {errors:#?}");
    let loaded = load_campaign_dir(dir).unwrap();
    let mut campaign = parse_campaign(&loaded.raw).expect("fixture parses");
    // As the build does: every authored string carries its key to the page.
    delvewright_dsl::l10n::tag_translatables(&mut campaign);
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let plan = Plan::build(&campaign, &prefabs).expect("plan builds");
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
    .unwrap_or_else(|e| panic!("the fixture builds: {e:?}"))
}

fn text(out: &BuildOutput, path: &str) -> String {
    String::from_utf8(
        out.get(path)
            .unwrap_or_else(|| panic!("no `{path}` in the build"))
            .clone(),
    )
    .unwrap()
}

fn func(out: &BuildOutput, name: &str) -> String {
    text(
        out,
        &format!("datapack/data/{NS}/function/{name}.mcfunction"),
    )
}

fn modifier_path(name: &str) -> String {
    format!("datapack/data/{NS}/item_modifier/{name}.json")
}

fn modifier(out: &BuildOutput, name: &str) -> Value {
    serde_json::from_str(&text(out, &modifier_path(name))).unwrap()
}

/// The translate keys a modifier's page carries, in order.
fn keys(v: &Value) -> Vec<String> {
    let mut out = Vec::new();
    fn walk(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::Object(m) => {
                if let Some(k) = m.get("translate").and_then(Value::as_str) {
                    out.push(k.to_string());
                }
                for x in m.values() {
                    walk(x, out);
                }
            }
            Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    walk(v, &mut out);
    out
}

fn ends(keys: &[String], suffix: &str) -> bool {
    keys.iter().any(|k| k.ends_with(suffix))
}

/// Criterion 1: the surface in the exported schema.
#[test]
fn the_schema_carries_the_record_and_the_outcome() {
    let quests = delvewright_dsl::stage_schema(delvewright_dsl::Stage::Quests);
    let kinds = quests["$defs"]["Objective"]["oneOf"].as_array().unwrap();
    // spec-0145 §5.2 adds the sixth, `when`.
    assert_eq!(kinds.len(), 6, "six objective kinds");
    for k in kinds {
        assert!(
            k["properties"].get("record").is_some(),
            "every kind carries `record`: {k}"
        );
    }
    let verb = quests["$defs"]["QuestEffect"]["oneOf"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["properties"]["type"]["const"] == "record-outcome")
        .expect("the verb record-outcome is exported");
    for f in ["objective", "line"] {
        assert!(verb["properties"].get(f).is_some(), "{f}: {verb}");
        assert!(
            verb["required"].as_array().unwrap().iter().any(|r| r == f),
            "{f} is required"
        );
    }
    let dialogue = delvewright_dsl::stage_schema(delvewright_dsl::Stage::Dialogue);
    let arm = dialogue["$defs"]["DialogueEffect"]["oneOf"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["properties"]["type"]["const"] == "record-outcome")
        .expect("the dialogue arm is exported");
    assert!(arm["properties"].get("line").is_some());
}

/// Criterion 2 (amended): one head page and one page per line, each its own
/// committed modifier; the ordinals in walk order with the option's last.
#[test]
fn each_state_of_a_finished_entry_is_one_committed_page() {
    let dir = three_ways("pages");
    let out = build(&dir);
    let head = keys(&modifier(&out, "journal_done_exit"));
    assert!(
        ends(&head, ".title"),
        "the head carries the title: {head:?}"
    );
    assert!(
        ends(&head, ".record"),
        "the head carries the record: {head:?}"
    );
    // Walk order: `on_objective_complete[obj/talk]` (1), the quest's
    // `on_complete` (2), the limit's `on_expire` (3), the answer (4).
    let want = [
        (1, ".oc.talk.1.outcome"),
        (2, ".done.0.outcome"),
        (3, ".ox.exit.0.outcome"),
        (4, ".opt.1.fx.0.outcome"),
    ];
    let mut read = 0;
    for (k, suffix) in want {
        let page = keys(&modifier(&out, &format!("journal_done_exit.{k}")));
        assert_eq!(page.len(), 1, "line {k} is a page of its own: {page:?}");
        assert!(page[0].ends_with(suffix), "line {k}: {page:?}");
        read += 1;
    }
    assert!(!out.contains_key(&modifier_path("journal_done_exit.5")));
    assert_eq!(read + 1, 5, "5 of 5 files read");
    // An expired task is a finished entry like any other: no page of its own.
    assert!(
        !out.keys().any(|k| k.contains("journal_expired")),
        "no expired page exists"
    );
}

/// Criterion 3: the rewrite and the write.
#[test]
fn the_story_writes_the_way_and_the_book_follows() {
    let dir = three_ways("write");
    let out = build(&dir);
    let write = func(&out, "journal_write");
    let settled = "if score #party dw.os_exit matches 1";
    assert!(
        write.contains(&format!(
            "$execute {settled} run item modify entity @s $(slot) {NS}:journal_done_exit"
        )),
        "{write}"
    );
    for k in 1..=4 {
        assert!(
            write.contains(&format!(
                "$execute {settled} if score #jr_exit.{k} dw.guide matches 1 run item modify entity @s $(slot) {NS}:journal_done_exit.{k}"
            )),
            "line {k}: {write}"
        );
    }
    let writes = |f: &str, k: usize| {
        f.contains(&format!("scoreboard players set #jr_exit.{k} dw.guide 1"))
            && f.contains("scoreboard players add #epoch dw.guide 1")
    };
    let all: String = out
        .iter()
        .filter(|(p, _)| p.starts_with(&format!("datapack/data/{NS}/function/")))
        .map(|(_, b)| String::from_utf8_lossy(b).into_owned())
        .collect::<Vec<_>>()
        .join("\n");
    for k in 1..=4 {
        assert!(writes(&all, k), "site {k} is written somewhere");
    }
    let option = func(&out, "dlg_keeper_2");
    assert!(writes(&option, 4), "the answer writes its line: {option}");
    let setup = func(&out, "setup");
    for k in 1..=4 {
        assert!(
            setup.contains(&format!("scoreboard players set #jr_exit.{k} dw.guide 0")),
            "line {k} is seeded: {setup}"
        );
    }
}

/// Criterion 4: a campaign that records nothing keeps its journal's bytes.
#[test]
fn an_unrecorded_campaign_emits_what_it_emitted() {
    let dir = fixture("plain", |_| {}, |_| {});
    let out = build(&dir);
    let write = func(&out, "journal_write");
    let finished: Vec<&str> = write
        .lines()
        .filter(|l| l.contains("journal_done_"))
        .collect();
    assert_eq!(
        finished,
        vec![
            "$execute if score #party dw.o_talk matches 1 run item modify entity @s $(slot) hello-world:journal_done_talk",
            "$execute if score #party dw.o_exit matches 1 run item modify entity @s $(slot) hello-world:journal_done_exit",
        ],
        "{write}"
    );
    let done = modifier(&out, "journal_done_exit");
    assert_eq!(
        done["pages"][0]["extra"].as_array().unwrap().len(),
        3,
        "heading, gap, title: {done}"
    );
    assert!(!out.keys().any(|k| k.contains("journal_done_exit.1")));
    assert!(!out.contains_key("validation/journal-records.json"));
    assert!(
        !out.values()
            .any(|b| String::from_utf8_lossy(b).contains("#jr_"))
    );
    // Perturbation: one `record` adds that objective's head bytes and the ledger.
    let dir = fixture(
        "plain-rec",
        |q| q["content"]["quests"][0]["objectives"][1]["record"] = json!("A door."),
        |_| {},
    );
    let out = build(&dir);
    let done = modifier(&out, "journal_done_exit");
    assert!(ends(&keys(&done), ".record"), "{done}");
    assert!(out.contains_key("validation/journal-records.json"));
}

/// Criterion 5 (amended): a hidden task is hidden before it starts, shows
/// its hint once started, tells its completion, and is kept once over.
#[test]
fn a_task_nobody_announced_is_kept_once_done() {
    let hidden = |q: &mut Value, record: bool, hint: bool| {
        let exit = &mut q["content"]["quests"][0]["objectives"][1];
        exit["announcement"] = json!("hidden");
        if !hint {
            exit.as_object_mut().unwrap().remove("hint");
        }
        if record {
            exit["record"] = json!("The door was the only way on.");
        }
    };
    let dir = fixture("hidden", |q| hidden(q, true, false), |_| {});
    let out = build(&dir);
    assert!(!out.contains_key(&format!(
        "datapack/data/{NS}/function/announce_o_exit.mcfunction"
    )));
    assert!(!out.contains_key(&modifier_path("journal_open_exit")));
    assert!(out.contains_key(&modifier_path("journal_done_exit")));
    let complete = func(&out, "complete_o_exit");
    assert!(
        complete.contains("objective.complete") || complete.contains("Objective complete"),
        "the completion is told: {complete}"
    );
    // Not recorded and no hint: no page at all.
    let dir = fixture("hidden-bare", |q| hidden(q, false, false), |_| {});
    let out = build(&dir);
    assert!(
        !out.keys()
            .any(|k| k.contains("journal_done_exit") || k.contains("journal_open_exit"))
    );
    // A hint: an open page once it starts, still no announcement.
    let dir = fixture("hidden-hint", |q| hidden(q, false, true), |_| {});
    let out = build(&dir);
    assert!(out.contains_key(&modifier_path("journal_open_exit")));
    assert!(!out.contains_key(&format!(
        "datapack/data/{NS}/function/announce_o_exit.mcfunction"
    )));
}

fn records_check(dir: &Path) -> Vec<delvewright_dsl::Diagnostic> {
    let c = common::campaign_at(dir);
    delvec::compiler::recording::check(&c).0
}

fn has_1104(d: &[delvewright_dsl::Diagnostic]) -> usize {
    d.iter().filter(|x| x.code.as_str() == "DW1104").count()
}

/// A second quest whose one objective never opens: its gate reads a flag
/// nothing sets.
fn stranded(q: &mut Value) {
    q["content"]["quests"].as_array_mut().unwrap().push(json!({
        "id": "quest/stranded",
        "on_complete": [],
        "trigger": {"type": "campaign-start"},
        "happening": {"text": "the party hears of a far door", "verb": "learns"},
        "objectives": [{
            "type": "reach-anchor", "id": "obj/far", "anchor": "anchor/exit", "radius": 2,
            "requires_flags": ["flag/never"],
            "happening": {"text": "the party reaches the far door", "verb": "arrives"},
            "limit": {"ticks": 1200, "on_expire": [outcome("obj/far", "It closed before we came.")]}
        }]
    }));
}

/// Criterion 6: `DW1104`, three refused shapes and two passing.
#[test]
fn dw1104_a_way_no_story_reaches() {
    // Refused 1: a site behind a flag nothing sets.
    let dir = fixture(
        "w1",
        |q| {
            let mut e = outcome("obj/exit", "We forced it.");
            e["when"] = json!({"requires_flags": ["flag/never"]});
            common::objective_effects(q, 0, "obj/talk").push(e);
        },
        |_| {},
    );
    assert_eq!(
        has_1104(&records_check(&dir)),
        1,
        "behind a flag nothing sets"
    );
    // Refused 2 and 3: an `on_expire` of an objective no world expires, and a
    // site naming an objective that settles in no world.
    let dir = fixture(
        "w2",
        |q| {
            stranded(q);
            common::objective_effects(q, 0, "obj/talk")
                .push(outcome("obj/far", "We set out for the far door."));
        },
        |_| {},
    );
    let d = records_check(&dir);
    assert_eq!(has_1104(&d), 2, "{d:#?}");
    assert!(d.iter().any(|x| x.path.contains("/limit/on_expire")));
    assert!(d.iter().any(|x| x.path.contains("/on_objective_complete/")));
    // Passing: the same site ungated; a recorded objective with a way that
    // has no line.
    let dir = fixture(
        "w3",
        |q| {
            q["content"]["quests"][0]["objectives"][1]["record"] = json!("A door.");
            common::objective_effects(q, 0, "obj/talk").push(outcome("obj/exit", "We asked."));
        },
        |_| {},
    );
    assert_eq!(has_1104(&records_check(&dir)), 0);
    let dir = fixture(
        "w4",
        |q| {
            q["content"]["quests"][0]["objectives"][1]["limit"] = json!({"ticks": 1200});
            common::objective_effects(q, 0, "obj/talk").push(outcome("obj/exit", "We asked."));
        },
        |_| {},
    );
    assert_eq!(has_1104(&records_check(&dir)), 0, "the expiry has no line");
}

fn happening(text: &str) -> Value {
    json!({"text": text, "verb": "arrives"})
}

/// **A line whose way is a count reaches the world that counts it.** Two
/// timed objectives each keep a thing when done; the door's line for "kept
/// nothing" needs both to run out. The story worlds lost one at a time, so
/// no world held it and `DW1104` refused a line a party can see. The witness
/// search over the acts the line turns on — the two expiries, which write the
/// count by not writing it — takes the pair. The line for "kept both", which
/// the world that does everything shows, passes as before.
#[test]
fn dw1104_a_line_two_expiries_reach_is_shown() {
    let dir = fixture(
        "count",
        |q| {
            let c = &mut q["content"];
            c["state"] = json!([{"id": "state/kept", "scope": "party", "initial": 0,
                                 "note": "The things the party kept."}]);
            let quest = &mut c["quests"][0];
            let timed = |id: &str| {
                json!({"type": "reach-anchor", "id": id, "anchor": "anchor/exit", "radius": 2,
                       "after": ["obj/talk"], "happening": happening("the party keeps a thing"),
                       "limit": {"ticks": 1200}})
            };
            let objectives = quest["objectives"].as_array_mut().unwrap();
            objectives.insert(1, timed("obj/a"));
            objectives.insert(2, timed("obj/b"));
            objectives[3]["after"] = json!(["obj/a", "obj/b"]);
            let keep = json!([{"type": "add-state", "state": "state/kept", "amount": 1}]);
            quest["on_objective_complete"]["obj/a"] = keep.clone();
            quest["on_objective_complete"]["obj/b"] = keep;
            let mut none = outcome("obj/exit", "We came through with nothing kept.");
            none["when"] = json!({"requires_state": [
                {"state": "state/kept", "op": "at-most", "value": 0}]});
            let mut both = outcome("obj/exit", "We came through with both.");
            both["when"] = json!({"requires_state": [
                {"state": "state/kept", "op": "at-least", "value": 2}]});
            quest["on_objective_complete"]["obj/exit"] = json!([none, both]);
        },
        |_| {},
    );
    let d = records_check(&dir);
    assert_eq!(has_1104(&d), 0, "{d:#?}");
}

/// **A line whose way is an optional task left half done reaches the world
/// that leaves it so.** A lent mule is borrowed in one optional quest and
/// brought back in another; the finale's line for "never brought back" needs
/// the borrowing done, the lending trigger fired and the return not taken.
/// The witness search ran over the acts an ending or a fork turns on, which
/// hold the trigger and the return but not the borrowing, so the world it
/// found never settled the borrowing and `DW1104` refused the line. The acts
/// the line turns on hold its objective's quest.
#[test]
fn dw1104_a_line_an_optional_task_left_half_done_reaches_is_shown() {
    let dir = scratch("lent");
    common::copy_dir_all(&common::hello_world_dir(), &dir);
    common::patch_file(&dir.join("quest-plan.json"), |p| {
        let qs = p["content"]["quests"].as_array_mut().unwrap();
        for (id, deps) in [
            ("quest/borrow", json!([])),
            ("quest/return", json!(["quest/borrow"])),
        ] {
            qs.push(
                json!({"id": id, "act": 1, "activity": ["reach"], "area": "area/keep",
                           "depends_on": deps, "goal": "Lend and return the mule.",
                           "mandatory": false, "npcs": []}),
            );
        }
    });
    common::patch_file(&dir.join("quests.json"), |q| {
        let c = &mut q["content"];
        c["triggers"] = json!([{"id": "trigger/lend", "at": "anchor/exit",
            "on": {"on": "approach", "range": 4},
            "effects": [{"type": "set-flag", "flag": "flag/out"}]}]);
        let qs = c["quests"].as_array_mut().unwrap();
        qs.push(json!({
            "id": "quest/borrow", "trigger": {"type": "campaign-start"},
            "happening": {"text": "the party hears of a mule", "verb": "learns"},
            "objectives": [{"type": "reach-anchor", "id": "obj/borrow", "anchor": "anchor/exit",
                "radius": 2, "requires_flags": ["flag/out"], "record": "We borrowed the mule.",
                "happening": happening("the party takes the mule")}],
            "on_complete": []}));
        qs.push(json!({
            "id": "quest/return", "trigger": {"type": "quest-complete", "quest": "quest/borrow"},
            "happening": {"text": "the mule must go home", "verb": "learns"},
            "objectives": [{"type": "reach-anchor", "id": "obj/return", "anchor": "anchor/exit",
                "radius": 2, "happening": happening("the party brings the mule home")}],
            "on_objective_complete": {"obj/return": [{"type": "set-flag", "flag": "flag/home"}]},
            "on_complete": []}));
        let mut lost = outcome("obj/borrow", "We never brought the mule back.");
        lost["when"] = json!({"requires_flags": ["flag/out"], "forbids_flags": ["flag/home"]});
        qs[0]["on_complete"].as_array_mut().unwrap().insert(0, lost);
    });
    let d = records_check(&dir);
    assert_eq!(has_1104(&d), 0, "{d:#?}");
}

/// Criterion 7 (amended): every finished page measured, in every language;
/// an overlong record and an overlong line each warn `DW0330` naming the
/// objective and, for a line, its site.
#[test]
fn a_finished_page_fits_in_every_language() {
    let dir = three_ways("fit");
    let c = common::campaign_at(&dir);
    let (_, measured) = delvec::compiler::textfit::check_book_pages(&c, &BTreeMap::new());
    let finished = measured
        .iter()
        .filter(|(_, p, _)| p.starts_with("finished page of"))
        .count();
    // Σ over recorded objectives of (1 + sites) × languages = (1 + 4) × 1.
    assert_eq!(finished, 5, "{measured:#?}");
    let long =
        "We waited at the door until the light went grey and the birds went quiet. ".repeat(7);
    let dir = fixture(
        "fit-long",
        |q| {
            q["content"]["quests"][0]["objectives"][1]["record"] = json!(long.clone());
            common::objective_effects(q, 0, "obj/talk").push(outcome("obj/exit", &long));
        },
        |_| {},
    );
    let c = common::campaign_at(&dir);
    let (d, _) = delvec::compiler::textfit::check_book_pages(&c, &BTreeMap::new());
    let over: Vec<&String> = d
        .iter()
        .filter(|x| x.code.as_str() == "DW0330")
        .map(|x| &x.message)
        .collect();
    assert_eq!(over.len(), 2, "{over:#?}");
    assert!(over.iter().all(|m| m.contains("obj/exit")));
    assert!(over.iter().any(|m| m.contains("on_objective_complete")));
    assert!(over.iter().all(|m| m.contains("`en`")));
}

/// Criterion 8 (compiler half): one PackTest per recorded objective, its count
/// the ledger's.
#[test]
fn every_recorded_objective_owes_its_packtest() {
    let dir = three_ways("pt");
    let out = build(&dir);
    let ledger: Value =
        serde_json::from_str(&text(&out, "validation/journal-records.json")).unwrap();
    let n = ledger["objectives"].as_array().unwrap().len();
    let templates = out
        .keys()
        .filter(|k| k.contains("/test/guide_journal_record_"))
        .count();
    assert_eq!((n, templates), (1, 1));
    let t = text(
        &out,
        &format!("packtest-datapack/data/{NS}/test/guide_journal_record_exit.mcfunction"),
    );
    assert!(t.contains("function hello-world:journal_rewrite"), "{t}");
    assert!(t.contains("#jr_exit.4"), "{t}");
}

/// The ledger: every recorded objective, and per world what its walk writes.
#[test]
fn the_ledger_says_what_each_world_leaves_written() {
    let dir = three_ways("ledger");
    let out = build(&dir);
    let ledger: Value =
        serde_json::from_str(&text(&out, "validation/journal-records.json")).unwrap();
    let o = &ledger["objectives"][0];
    assert_eq!(o["objective"], "obj/exit");
    assert_eq!(o["outcomes"].as_array().unwrap().len(), 4);
    assert!(o["record_key"].as_str().unwrap().ends_with(".record"));
    let worlds = ledger["worlds"].as_array().unwrap();
    assert!(!worlds.is_empty());
    let rows: Vec<&Value> = worlds
        .iter()
        .flat_map(|w| w["finished"].as_array().unwrap())
        .collect();
    // The world that completes the door writes the answer, the talk's line
    // and the quest's; the world that lets it expire writes the expiry's.
    assert!(
        rows.iter().any(
            |r| r["settles"] == "done" && r["written"] == json!([1, 2, 4])
                || r["settles"] == "done" && r["written"] == json!([4, 1, 2])
        ),
        "{rows:#?}"
    );
    assert!(rows.iter().any(|r| r["settles"] == "expired"), "{rows:#?}");
    assert_eq!(
        ledger["counts"]["rows"].as_u64().unwrap() as usize,
        rows.len()
    );
}

/// **A task the story loses before the party takes it settles failed.** An
/// optional dare the party never takes, lost by the first step's bundle: no
/// walk steps it, and the book writes its finished page under its settled
/// score the moment the loss fires. The ledger said `open` — the walk has no
/// step for it — so the bot, reading the page the book wrote, reported a
/// record "shown while the task is open" (the festival town's pig race, lost
/// at dusk).
#[test]
fn a_task_lost_before_it_is_taken_settles_failed() {
    let dir = fixture(
        "lost-dare",
        |q| {
            q["content"]["quests"].as_array_mut().unwrap().push(json!({
                "id": "quest/dare", "trigger": {"type": "campaign-start"},
                "happening": {"text": "the party hears of a dare", "verb": "learns"},
                "objectives": [{"type": "reach-anchor", "id": "obj/dare", "anchor": "anchor/exit",
                    "radius": 2, "announcement": "hidden", "requires_flags": ["flag/dared"],
                    "record": "The keeper dared anyone to run the door.",
                    "happening": happening("the party takes the dare")}],
                "on_complete": []}));
            common::objective_effects(q, 0, "obj/talk")
                .push(json!({"type": "fail-objective", "objective": "obj/dare"}));
            // The dare opens only once the delve is over: no walk takes it.
            q["content"]["quests"][0]["on_complete"]
                .as_array_mut()
                .unwrap()
                .push(json!({"type": "set-flag", "flag": "flag/dared",
                    "happening": happening("the keeper names his dare")}));
        },
        |_| {},
    );
    common::patch_file(&dir.join("quest-plan.json"), |p| {
        p["content"]["quests"].as_array_mut().unwrap().push(json!({
            "id": "quest/dare", "act": 1, "activity": ["reach"], "area": "area/keep",
            "depends_on": [], "goal": "Run the keeper's dare.", "mandatory": false, "npcs": []}));
    });
    let out = build(&dir);
    // The book: the dare's finished page, under its settled score.
    let write = func(&out, "journal_write");
    assert!(
        write
            .lines()
            .any(|l| l.contains("if score #party dw.os_dare matches 1")
                && l.ends_with(&format!("{NS}:journal_done_dare"))),
        "{write}"
    );
    // The ledger: no walk steps the dare, and every world settles it failed.
    let ledger: Value =
        serde_json::from_str(&text(&out, "validation/journal-records.json")).unwrap();
    let rows: Vec<&Value> = ledger["worlds"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|w| w["finished"].as_array().unwrap())
        .filter(|r| r["objective"] == "obj/dare")
        .collect();
    assert!(!rows.is_empty(), "{ledger}");
    for r in &rows {
        assert_eq!(r["settles"], "failed", "{ledger}");
    }
    let path = text(&out, "critical-path.json");
    assert!(
        !path.contains("obj/dare"),
        "the walk steps the dare: {path}"
    );
}

/// The one numbering's keys are the inventory's keys.
#[test]
fn every_site_key_is_an_inventory_key() {
    let dir = three_ways("keys");
    let c = common::campaign_at(&dir);
    let inv: std::collections::BTreeSet<String> =
        delvewright_dsl::l10n::inventory(&c).into_keys().collect();
    let sites = delvewright_dsl::record::outcome_sites(&c);
    assert_eq!(sites.len(), 4);
    for s in &sites {
        assert!(inv.contains(&s.key), "{} is not in the inventory", s.key);
    }
    assert!(
        inv.contains("obj.open_the_door.exit.record")
            || inv.contains("obj.open-the-door.exit.record")
    );
}

/// The reviewer's table: every recorded objective, its record, each line
/// with its site and the worlds that end holding it.
#[test]
fn the_reviewers_table_counts_the_worlds_per_line() {
    let dir = three_ways("table");
    let c = common::campaign_at(&dir);
    let t = delvec::compiler::recording::review_table(&c);
    assert!(
        t[0].contains("1 recorded objective(s), 4 line(s)"),
        "{t:#?}"
    );
    assert!(
        t.iter().any(|l| l.contains("record: The keeper's door")),
        "{t:#?}"
    );
    assert_eq!(
        t.iter().filter(|l| l.contains("    line ")).count(),
        4,
        "{t:#?}"
    );
    assert!(
        t.iter()
            .any(|l| l.contains("We waited too long") && l.contains("held in 1 of")),
        "{t:#?}"
    );
    let none = fixture("table-none", |_| {}, |_| {});
    assert!(delvec::compiler::recording::review_table(&common::campaign_at(&none)).is_empty());
}
