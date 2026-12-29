//! **A premise in the story** (spec-0147 round 4): an opaque condition a
//! play's `then` names is stated, and the proofs lean on it where a step
//! waits on it — a `when` objective (Completable), a `when` trigger performed
//! as an act (Attainable), a `yields` as a supply (Performable) — each a pair
//! of generated documents, red without the play and green with it. A debt no
//! performable play pays is `DW0204` naming the term; a play nothing performs
//! is `DW1161`; a `then` over a condition the engine derives is `DW1163`; a
//! condition only a play names is `DW1156`; a gate on a stated condition is
//! still `DW1157`.
//!
//! Every campaign is the hello-world fixture (via `cond_campaign`: the
//! keeper's beat sets `flag/talked` and the datum `state/laps`) with one
//! opaque condition, analysed by the binary over the pinned test library.
//! No world is read.

use crate::conditions::cond_campaign;
use crate::content_copy::{diags, run};

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// The condition every play here states: opaque, since the engine cannot
/// read the campaign's own score.
fn raced() -> Value {
    json!([{"id": "condition/raced", "subject": "party",
            "test": ["if score #laps own.race matches 3.."]}])
}

/// A play leaving `condition/raced` true, performed from `given`.
fn play(id: &str, given: Value) -> Value {
    let mut p = json!({
        "id": id,
        "steps": [
            {"do": "go", "to": "area/keep"},
            {"do": "use-body", "body": "npc/keeper"},
            {"do": "wait", "ticks": 20},
        ],
        "then": {"condition": "condition/raced"},
        "within": 20,
    });
    if !given.is_null() {
        p["given"] = given;
    }
    p
}

/// The keeper's word given: the plays here are performed after it.
fn after_talk() -> Value {
    json!({"requires_flags": ["flag/talked"]})
}

/// The hello-world campaign with `condition/raced`, `plays`, `edit` applied
/// to the quests document, and the planned quest's activity `activity`.
fn story(name: &str, plays: Value, activity: &[&str], edit: impl FnOnce(&mut Value)) -> PathBuf {
    let dir = cond_campaign(&format!("story-{name}"), raced(), |q| {
        q["content"]["plays"] = plays;
        edit(q);
    });
    let path = dir.join("quest-plan.json");
    let mut p: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    p["content"]["quests"][0]["activity"] = json!(activity);
    std::fs::write(&path, serde_json::to_vec_pretty(&p).unwrap()).unwrap();
    dir
}

/// The exit made a `when` objective on `condition/raced`.
fn exit_waits(q: &mut Value) {
    q["content"]["quests"][0]["objectives"][1] = json!({
        "type": "when", "id": "obj/exit", "after": ["obj/talk"],
        "condition": "condition/raced",
        "title": "Go through the door",
        "hint": "Past the keeper, through the door he opens.",
        "happening": {"text": "the party completes obj/exit", "verb": "arrives"},
    });
}

/// A `when` trigger on `condition/raced` that sets `flag/raced`, and the exit
/// gated on that flag.
fn trigger_opens_exit(q: &mut Value) {
    q["content"]["triggers"] = json!([{
        "id": "trigger/raced",
        "on": {"on": "when", "condition": "condition/raced"},
        "effects": [
            {"type": "set-flag", "flag": "flag/raced"},
            {"type": "narrate", "style": "chat", "text": "The laps are run."}
        ]
    }]);
    q["content"]["quests"][0]["objectives"][1]["requires_flags"] = json!(["flag/raced"]);
}

/// Every diagnostic an `analyze` of `dir` prints, as `(code, path, message)`.
fn analysed(dir: &Path) -> Vec<(String, String, String)> {
    diags(&run("analyze", dir, &[]))
}

/// Every diagnostic and the whole printed text of a `validate` of `dir`.
fn validated(dir: &Path) -> (Vec<(String, String, String)>, String) {
    let o = run("validate", dir, &[]);
    let all = String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr);
    (diags(&o), all)
}

/// The diagnostics whose code is `code`.
fn with_code(d: &[(String, String, String)], code: &str) -> Vec<(String, String, String)> {
    d.iter().filter(|(c, _, _)| c == code).cloned().collect()
}

/// The diagnostics of a refusing tier: everything an `analyze` prints.
fn refusals(d: &[(String, String, String)]) -> Vec<String> {
    d.iter().map(|(c, p, _)| format!("{c} {p}")).collect()
}

/// **The missing play is found before the story is walked**: an objective that
/// waits on a condition no play states is met in no story world, so the checks
/// that search the worlds would try every participation there is. They are not
/// run beside `DW1157` and are named as such; with the play stated they run.
#[test]
fn a_missing_play_is_reported_before_the_story_is_walked() {
    let red = story("unwalked-red", json!([]), &["talk"], exit_waits);
    let (d, said) = validated(&red);
    assert_eq!(with_code(&d, "DW1157").len(), 1, "{d:#?}");
    let line = said
        .lines()
        .find(|l| l.contains("story checks:"))
        .unwrap_or_else(|| panic!("the checks not run are not named: {said}"));
    println!("{line}");
    assert!(line.contains("8 of 8 not run") && line.contains("document/branches"));
    assert!(
        !said.contains("contradiction binding:"),
        "the story was walked"
    );

    let green = story(
        "unwalked-green",
        json!([play("play/run-the-laps", after_talk())]),
        &["talk"],
        exit_waits,
    );
    let (d, said) = validated(&green);
    assert!(with_code(&d, "DW1157").is_empty(), "{d:#?}");
    assert!(!said.contains("story checks:"), "{said}");
    assert!(said.contains("contradiction binding:"), "{said}");
}

/// **A place is no statement of the condition**: an objective that says where
/// it happens (spec-0154), in one form or as a list, and waits on a condition
/// no play states is `DW1157` at its `condition` all the same, reported before
/// the story is walked; with the play stated, the same document is walked.
#[test]
fn a_stated_place_does_not_hide_a_missing_play() {
    for (name, place) in [
        ("placed-one", json!({"npc": "npc/keeper"})),
        (
            "placed-list",
            json!([
                {"npc": "npc/keeper", "when": {"forbids_flags": ["flag/talked"]}},
                {"anchor": "anchor/door"},
            ]),
        ),
    ] {
        let placed = |q: &mut Value| {
            exit_waits(q);
            q["content"]["quests"][0]["objectives"][1]["where"] = place.clone();
        };
        let (d, said) = validated(&story(name, json!([]), &["talk"], placed));
        let missing = with_code(&d, "DW1157");
        assert_eq!(missing.len(), 1, "{name}: {d:#?}");
        assert!(missing[0].1.ends_with("/condition"), "{name}: {missing:?}");
        assert!(
            said.contains("story checks: 8 of 8 not run"),
            "{name}: {said}"
        );
        assert!(!said.contains("contradiction binding:"), "{name}: {said}");

        let plays = json!([play("play/run-the-laps", after_talk())]);
        let (d, said) = validated(&story(&format!("{name}-stated"), plays, &["talk"], placed));
        assert_eq!(refusals(&d), Vec::<String>::new(), "{name}");
        assert!(said.contains("contradiction binding:"), "{name}: {said}");
    }
}

/// **Completable** (spec-0147 §4.3, row 1; acceptance 5): a `when` objective
/// on an opaque condition is `DW1157` at its `condition`; with a play that
/// states the condition it validates, analyses clean, and the condition's
/// standing is `stated`.
#[test]
fn a_when_objective_rests_on_a_play() {
    let red = story("complete-red", json!([]), &["talk"], exit_waits);
    let d = analysed(&red);
    let hit = with_code(&d, "DW1157");
    assert_eq!(hit.len(), 1, "{d:#?}");
    assert_eq!(hit[0].1, "/content/quests/0/objectives/1/condition");
    println!("red: {}", hit[0].2);
    assert!(hit[0].2.contains("state the play"), "{}", hit[0].2);

    let green = story(
        "complete-green",
        json!([play("play/run-the-laps", after_talk())]),
        &["talk"],
        exit_waits,
    );
    let d = analysed(&green);
    assert!(d.is_empty(), "{:#?}", refusals(&d));
    let (_, all) = validated(&green);
    let line = all
        .lines()
        .find(|l| l.contains("condition binding:"))
        .unwrap_or_else(|| panic!("no binding line: {all}"));
    println!("{line}");
    assert!(
        line.contains("standing: 0 story-only, 0 derived, 0 opaque, 1 stated"),
        "{line}"
    );
    let line = all.lines().find(|l| l.contains("play binding:")).unwrap();
    assert!(line.contains("1 condition(s) stated"), "{line}");
}

/// **Attainable** (spec-0147 §4.3, row 2; acceptance 5): a flag only a
/// `when` trigger over an opaque condition sets is set nowhere (`DW0203`);
/// with a play that states the condition the trigger is an act, the flag is
/// held where the path performs it, and the analysis is clean.
#[test]
fn a_when_trigger_over_a_stated_condition_is_an_act() {
    let red = story(
        "attain-red",
        json!([]),
        &["reach", "talk"],
        trigger_opens_exit,
    );
    let d = analysed(&red);
    let hit = with_code(&d, "DW0203");
    assert!(!hit.is_empty(), "{d:#?}");
    println!("red: {}", hit[0].2);

    let green = story(
        "attain-green",
        json!([play("play/run-the-laps", after_talk())]),
        &["reach", "talk"],
        trigger_opens_exit,
    );
    let d = analysed(&green);
    assert!(d.is_empty(), "{:#?}", refusals(&d));
    let (_, all) = validated(&green);
    let line = all
        .lines()
        .find(|l| l.contains("condition binding:"))
        .unwrap();
    println!("{line}");
    assert!(
        line.contains("1 when trigger(s) (0 consequence, 1 act, 0 free)"),
        "{line}"
    );
}

/// **Performable** (spec-0147 §4.3, row 3): an item a step presents that only
/// a play's `yields` supplies. Without the yield nothing supplies it at all
/// (`DW0849`); with the yield on a play performed only after the step that
/// presents the item, it is not in the party's hands there (`DW0204` on the
/// path, naming the item); with the play performed in front of it, it is in
/// supply and the analysis is clean.
#[test]
fn a_yields_is_a_supply() {
    // The exit waits on the stated condition; the offer presents the heart,
    // after the exit (`late`) or before it, the exit then after the offer.
    let edit = |late: bool| {
        move |q: &mut Value| {
            exit_waits(q);
            let mut offer = json!({
                "type": "interact", "id": "obj/offer", "after": ["obj/exit"],
                "anchor": "anchor/exit", "requires_item": "minecraft:heart_of_the_sea",
                "prop": {"block": "minecraft:lever"},
                "answers": {
                    "not_yet": "Not yet.",
                    "missing_item": "You hold nothing it wants.",
                    "done": "It is done.",
                },
                "title": "Present the heart",
                "hint": "At the door.",
                "happening": {"text": "the party completes obj/offer", "verb": "gains"},
            });
            if !late {
                offer["after"] = json!(["obj/talk"]);
                q["content"]["quests"][0]["objectives"][1]["after"] = json!(["obj/offer"]);
            }
            q["content"]["quests"][0]["objectives"]
                .as_array_mut()
                .unwrap()
                .push(offer);
        }
    };
    let bare = play("play/run-the-laps", after_talk());
    let mut yielding = bare.clone();
    yielding["steps"][1]["yields"] = json!({"item": "minecraft:heart_of_the_sea", "count": 1});

    let none = story("perform-none", json!([bare]), &["talk", "use"], edit(true));
    let (d, _) = validated(&none);
    let hit = with_code(&d, "DW0849");
    assert_eq!(hit.len(), 1, "{d:#?}");
    println!("no yield: {}", hit[0].2);

    let early = story(
        "perform-early",
        json!([yielding.clone()]),
        &["talk", "use"],
        edit(false),
    );
    let d = analysed(&early);
    let hit = with_code(&d, "DW0204");
    // The critical path, and the story world that walks it, each owe it.
    assert!(!hit.is_empty(), "{d:#?}");
    println!("yielded too late: {}", hit[0].2);
    for (_, at, m) in &hit {
        assert_eq!(at, "/content/quests/0/objectives/2");
        assert!(m.contains("minecraft:heart_of_the_sea"), "{m}");
        assert!(m.contains("`yields` of a play"), "{m}");
    }

    let green = story(
        "perform-green",
        json!([yielding]),
        &["talk", "use"],
        edit(true),
    );
    let d = analysed(&green);
    assert!(d.is_empty(), "{:#?}", refusals(&d));
}

/// **A debt whose only play cannot start** (spec-0147 §4.2; acceptance 6):
/// the play's `given` forbids the flag the keeper's beat sets before the
/// step, so no play pays the `when` objective there — `DW0204`, naming the
/// step, the condition, the play and the term. Its repair, a `given` that
/// holds there, is silent.
#[test]
fn a_debt_no_performable_play_pays_names_the_term() {
    let shut = story(
        "debt-shut",
        json!([play(
            "play/run-the-laps",
            json!({"forbids_flags": ["flag/talked"]})
        )]),
        &["talk"],
        exit_waits,
    );
    let d = analysed(&shut);
    let hit = with_code(&d, "DW0204");
    assert_eq!(hit.len(), 1, "{d:#?}");
    let m = &hit[0].2;
    println!("red: {m}");
    for want in [
        "obj/exit",
        "condition/raced",
        "play/run-the-laps",
        "forbids `flag/talked`",
    ] {
        assert!(m.contains(want), "{want} not in {m}");
    }
    let open = story(
        "debt-open",
        json!([play("play/run-the-laps", after_talk())]),
        &["talk"],
        exit_waits,
    );
    assert!(with_code(&analysed(&open), "DW0204").is_empty());
}

/// **A trigger owed a play no performable play pays** (spec-0147 §4.2): the
/// path performs the `when` trigger to pay the exit's flag, and the only play
/// that states its condition forbids a flag the path holds there — `DW0204`
/// at the step, naming the trigger, the condition and the term.
#[test]
fn a_trigger_the_path_performs_is_owed_a_performable_play() {
    let shut = story(
        "trigger-shut",
        json!([play(
            "play/run-the-laps",
            json!({"forbids_flags": ["flag/talked"]})
        )]),
        &["reach", "talk"],
        trigger_opens_exit,
    );
    let d = analysed(&shut);
    let hit = with_code(&d, "DW0204");
    assert_eq!(hit.len(), 1, "{d:#?}");
    let m = &hit[0].2;
    println!("red: {m}");
    assert_eq!(hit[0].1, "/content/quests/0/objectives/1");
    for want in ["trigger/raced", "condition/raced", "forbids `flag/talked`"] {
        assert!(m.contains(want), "{want} not in {m}");
    }
}

/// **A play nothing performs** (spec-0147 §4.2; `DW1161`): a play whose
/// condition nothing waits on, and a second play of a condition the first
/// already pays, are each refused at their pointer; the repair is silent.
#[test]
fn a_play_no_path_performs_is_dw1161() {
    // Nothing waits: the condition is read only by a gate on a line.
    let idle = story(
        "unperformed-idle",
        json!([play("play/run-the-laps", after_talk())]),
        &["reach", "talk"],
        |q| {
            q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
                .as_array_mut()
                .unwrap()
                .push(json!({
                    "type": "narrate", "text": "The laps are run.",
                    "when": {"requires_conditions": ["condition/raced"]},
                }));
        },
    );
    let d = analysed(&idle);
    let hit = with_code(&d, "DW1161");
    assert_eq!(hit.len(), 1, "{d:#?}");
    assert_eq!(hit[0].1, "/content/plays/0");
    println!("idle: {}", hit[0].2);
    assert!(hit[0].2.contains("nothing waits on"), "{}", hit[0].2);

    // A second play of the same condition: the first pays every debt.
    let second = story(
        "unperformed-second",
        json!([
            play("play/run-the-laps", after_talk()),
            play("play/run-them-again", after_talk()),
        ]),
        &["talk"],
        exit_waits,
    );
    let d = analysed(&second);
    let hit = with_code(&d, "DW1161");
    assert_eq!(hit.len(), 1, "{d:#?}");
    assert_eq!(hit[0].1, "/content/plays/1");
    println!("second: {}", hit[0].2);
    assert!(hit[0].2.contains("play/run-the-laps"), "{}", hit[0].2);

    let one = story(
        "performed",
        json!([play("play/run-the-laps", after_talk())]),
        &["talk"],
        exit_waits,
    );
    assert!(with_code(&analysed(&one), "DW1161").is_empty());
}

/// **A play for what the engine derives** (spec-0147 §3.1; `DW1163`): a
/// `then` over a story-only and over a derived condition is refused at the
/// play's `then`, naming how the engine attains it; over an opaque one it is
/// silent.
#[test]
fn a_then_over_a_derived_condition_is_dw1163() {
    for (name, test, says) in [
        (
            "story-only",
            "if score {{score:flag/talked}} matches 1",
            "story-only",
        ),
        ("derived", "if entity @a[{{within:area/keep}}]", "area/keep"),
    ] {
        let dir = cond_campaign(
            &format!("story-derived-{name}"),
            json!([{"id": "condition/raced", "subject": "party", "test": [test]}]),
            |q| {
                exit_waits(q);
                q["content"]["plays"] = json!([play("play/run-the-laps", after_talk())]);
            },
        );
        let (d, _) = validated(&dir);
        let hit = with_code(&d, "DW1163");
        assert_eq!(hit.len(), 1, "{name}: {d:#?}");
        assert_eq!(hit[0].1, "/content/plays/0/then/condition");
        println!("{name}: {}", hit[0].2);
        assert!(hit[0].2.contains(says), "{}", hit[0].2);
    }
    let opaque = story(
        "derived-opaque",
        json!([play("play/run-the-laps", after_talk())]),
        &["talk"],
        exit_waits,
    );
    assert!(with_code(&validated(&opaque).0, "DW1163").is_empty());
}

/// **A condition only a play names** (spec-0147 §11; the widened `DW1156`):
/// a play's `then` is no reader, so the condition is declared and inert, and
/// the message says the play does not count; waiting on it is the repair.
#[test]
fn a_condition_only_a_play_names_is_inert() {
    let dir = story(
        "only-a-play",
        json!([play("play/run-the-laps", after_talk())]),
        &["talk"],
        |_| {},
    );
    let (d, _) = validated(&dir);
    let hit = with_code(&d, "DW1156");
    assert_eq!(hit.len(), 1, "{d:#?}");
    assert_eq!(hit[0].1, "/content/conditions/0");
    println!("{}", hit[0].2);
    assert!(
        hit[0].2.contains("a play's `then` names it"),
        "{}",
        hit[0].2
    );
    let read = story(
        "only-a-play-read",
        json!([play("play/run-the-laps", after_talk())]),
        &["talk"],
        exit_waits,
    );
    assert!(with_code(&validated(&read).0, "DW1156").is_empty());
}

/// **A gate does not lean on a stated condition** (spec-0147 §4.1;
/// acceptance 5): an objective whose gate requires it is still `DW1157`, and
/// the message says why a play does not carry a gate.
#[test]
fn a_gate_on_a_stated_condition_is_still_dw1157() {
    let dir = story(
        "gated",
        json!([play("play/run-the-laps", after_talk())]),
        &["reach", "talk"],
        |q| {
            q["content"]["quests"][0]["objectives"][1]["requires_conditions"] =
                json!(["condition/raced"]);
        },
    );
    let (d, _) = validated(&dir);
    let hit = with_code(&d, "DW1157");
    assert_eq!(hit.len(), 1, "{d:#?}");
    assert_eq!(
        hit[0].1,
        "/content/quests/0/objectives/1/requires_conditions/0"
    );
    println!("{}", hit[0].2);
    assert!(
        hit[0].2.contains("never that it stays true"),
        "{}",
        hit[0].2
    );
}

/// **The completability messages name the play** (spec-0147 §11, the widened
/// `DW0203`): a flag only a `when` trigger over a stated condition sets, whose
/// only play is performed from a flag the exit's own completion sets, is set
/// in no world; the refusal names the trigger, its condition, the play and
/// what its `given` requires.
#[test]
fn a_deadlock_for_want_of_a_play_names_it() {
    let dir = story(
        "deadlock-named",
        json!([play(
            "play/run-the-laps",
            json!({"requires_flags": ["flag/late"]})
        )]),
        &["reach", "talk"],
        |q| {
            trigger_opens_exit(q);
            q["content"]["quests"][0]["on_objective_complete"]["obj/exit"] = json!([{
                "type": "set-flag", "flag": "flag/late",
                "happening": {"text": "the door is passed", "verb": "learns"},
            }]);
        },
    );
    let d = analysed(&dir);
    let hit = with_code(&d, "DW0203");
    assert!(!hit.is_empty(), "{d:#?}");
    let m = &hit[0].2;
    println!("{m}");
    for want in [
        "trigger/raced",
        "condition/raced",
        "play/run-the-laps",
        "requires `flag/late`",
    ] {
        assert!(m.contains(want), "{want} not in {m}");
    }
}
