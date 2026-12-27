//! spec-0133 — a beat settles two ways. The compiler's half of the timed
//! beat, proven on emitted bytes: the clock is scheduled at the declared tick
//! on the start event the limit names (§3), cleared at completion, and the
//! expiry settles only a pending objective, marks it, tells the party and
//! fires `on_expire`; every guard of the objective reads the expired score;
//! the countdown is a bar drawn and removed on both settlements; the window is
//! measured against the walk (`DW1084`, §6); the PackTest owes two templates
//! per limit (§8); and `despawn-wave` is the re-seat's own removal (§2).
//!
//! The fixture is hello-world: talk to the keeper, then go through the door
//! he opens. The limit is on the door (`obj/exit`, a `reach-anchor`).

use crate::common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildFailure, BuildOutput};
use delvec::compiler::load::load_campaign_dir;
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::{FullEntityRegistry, FullItemRegistry, PrefabRegistry};
use delvewright_dsl::{parse_campaign, validate_campaign_with};
use serde_json::{Value, json};

const NS: &str = "hello-world";

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dw-limit-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// hello-world with `limit` on `obj/exit` and `patch` applied to the quests
/// document after it.
fn fixture(tag: &str, limit: Value, patch: impl FnOnce(&mut Value)) -> PathBuf {
    let dir = scratch(tag);
    common::copy_dir_all(&common::hello_world_dir(), &dir);
    common::patch_file(&dir.join("quests.json"), |v| {
        v["content"]["quests"][0]["objectives"][1]["limit"] = limit;
        patch(v);
    });
    dir
}

/// The window the fixture declares unless a test says otherwise: a minute,
/// with an expiry that tells the party and writes a flag.
fn minute() -> Value {
    json!({
        "ticks": 1200,
        "on_expire": [
            {"type": "narrate", "text": "The keeper bars the door again.",
             "happening": {"text": "the door closes on the party", "verb": "seals"}},
            {"type": "set-flag", "flag": "flag/late",
             "happening": {"text": "the party came too late", "verb": "learns"}}
        ]
    })
}

fn build_result(dir: &Path) -> Result<BuildOutput, BuildFailure> {
    let loaded = load_campaign_dir(dir).unwrap();
    let campaign = parse_campaign(&loaded.raw).expect("fixture parses");
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let diags = validate_campaign_with(
        &campaign,
        &FullItemRegistry::v1_21_11(),
        &prefabs,
        &FullEntityRegistry::v1_21_11(),
    );
    let errors: Vec<_> = diags
        .iter()
        .filter(|d| d.severity() == delvewright_dsl::Severity::Error)
        .collect();
    assert!(errors.is_empty(), "the fixture must validate: {errors:#?}");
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
    common::build_and_look(
        &plan,
        &loaded.inputs,
        &structures,
        &CommandTree::v1_21_11(),
        &prefabs,
        None,
        &BTreeMap::new(),
    )
}

fn build(dir: &Path) -> BuildOutput {
    build_result(dir).unwrap_or_else(|e| panic!("the fixture builds: {e:?}"))
}

/// A datapack function's text.
fn func(out: &BuildOutput, name: &str) -> String {
    let path = format!("datapack/data/{NS}/function/{name}.mcfunction");
    String::from_utf8(
        out.get(&path)
            .unwrap_or_else(|| panic!("no function `{name}` in the build"))
            .clone(),
    )
    .unwrap()
}

/// A PackTest template's text.
fn template(out: &BuildOutput, name: &str) -> String {
    let path = format!("packtest-datapack/data/{NS}/test/{name}.mcfunction");
    String::from_utf8(
        out.get(&path)
            .unwrap_or_else(|| panic!("no template `{name}` in the build"))
            .clone(),
    )
    .unwrap()
}

/// The index of the first line of `text` containing `needle`.
fn line_of(text: &str, needle: &str) -> usize {
    text.lines()
        .position(|l| l.contains(needle))
        .unwrap_or_else(|| panic!("no line containing `{needle}` in:\n{text}"))
}

#[test]
fn a_limited_objective_settles_done_or_expired() {
    let dir = fixture("two", minute(), |_| {});
    let out = build(&dir);
    // Told to the harness's enrolled clients alone.
    let spoken = common::harness_lines(&out);
    for token in ["complete", "expired"] {
        assert!(spoken.contains_key(token), "{token}: {spoken:?}");
    }
    // The clock starts at the objective's own activation, at the declared tick,
    // in replace mode.
    let act = func(&out, "activate_o_exit");
    assert!(
        act.contains(&format!(
            "schedule function {NS}:expire_o_exit 1200t replace"
        )),
        "{act}"
    );
    // Completion settles it and clears the clock.
    let done = func(&out, "complete_o_exit");
    assert!(
        done.contains("scoreboard players set #party dw.os_exit 1"),
        "{done}"
    );
    assert!(
        done.contains(&format!("schedule clear {NS}:expire_o_exit")),
        "a done objective is never expired: its completion clears the clock\n{done}"
    );
    // The expiry settles only a pending objective.
    let exp = func(&out, "expire_o_exit");
    assert!(
        exp.contains("unless score #party dw.o_exit matches 1")
            && exp.contains("unless score #party dw.x_exit matches 1")
            && exp.contains(&format!("run function {NS}:settle_expired_o_exit")),
        "{exp}"
    );
    // The settlement: expired, settled, marked before `on_expire`, told.
    let settle = func(&out, "settle_expired_o_exit");
    assert!(
        settle.contains("scoreboard players set #party dw.x_exit 1"),
        "{settle}"
    );
    assert!(
        settle.contains("scoreboard players set #party dw.os_exit 1"),
        "{settle}"
    );
    let marker = line_of(&settle, &format!("[dw:expired {NS} obj/exit]"));
    let first_effect = line_of(&settle, "dw.f_late");
    assert!(
        marker < first_effect,
        "the marker precedes the first `on_expire` line\n{settle}"
    );
    assert!(
        settle.contains("delvewright.ui.limit.expired"),
        "an announced objective's expiry is told\n{settle}"
    );
    assert!(settle.contains("block.note_block.bass"), "{settle}");
    assert!(
        settle.contains(&format!("function {NS}:check_q_open_the_door")),
        "the quest's completion is checked on expiry\n{settle}"
    );
    // The quest counts the expired objective as settled.
    let check = func(&out, "check_q_open_the_door");
    assert!(
        check.contains("if score #party dw.os_exit matches 1"),
        "{check}"
    );
    // Every driver of the objective reads the expired score.
    let tick = func(&out, "tick");
    let drivers: Vec<&str> = tick
        .lines()
        .filter(|l| l.contains("complete_o_exit") || l.contains("announce_o_exit"))
        .collect();
    assert!(!drivers.is_empty(), "the objective has drivers\n{tick}");
    for d in &drivers {
        assert!(
            d.contains("unless score #party dw.x_exit matches 1"),
            "a driver of a limited objective must be closed by its expiry: {d}"
        );
    }
}

/// An objective `after` a limited one is open once the limited one is
/// settled either way — its `after` term reads the settled score.
#[test]
fn an_objective_after_a_limited_one_opens_on_either_settlement() {
    let dir = fixture("after", minute(), |v| {
        let objs = v["content"]["quests"][0]["objectives"]
            .as_array_mut()
            .unwrap();
        // Limit the talk instead, so the door is the dependent.
        let lim = objs[1].as_object_mut().unwrap().remove("limit").unwrap();
        objs[0]["limit"] = lim;
    });
    let out = build(&dir);
    let tick = func(&out, "tick");
    let exit_driver = tick
        .lines()
        .find(|l| l.contains("run function hello-world:complete_o_exit"))
        .unwrap_or_else(|| panic!("no exit driver in\n{tick}"));
    assert!(
        exit_driver.contains("if score #party dw.os_talk matches 1"),
        "the dependent's `after` term reads the settled score: {exit_driver}"
    );
    // A talk-to's completing dialogue option is closed by its expiry too.
    let any_option_guard = out
        .iter()
        .filter(|(p, _)| p.ends_with(".mcfunction") && p.starts_with("datapack/"))
        .filter_map(|(_, b)| std::str::from_utf8(b).ok())
        .flat_map(str::lines)
        .any(|l| l.contains("dw.x_talk") && l.contains("unless score"));
    assert!(any_option_guard, "the talk's option guard reads its expiry");
}

/// **Perturbation of criterion 2:** without the `schedule clear` in
/// `complete_<obj>`, a done objective's clock is still live and would expire
/// it. The assertion that the line is there is the one that reds.
#[test]
fn a_done_objective_is_never_expired() {
    let dir = fixture("never", minute(), |_| {});
    let out = build(&dir);
    let done = func(&out, "complete_o_exit");
    let set = line_of(&done, "scoreboard players set #party dw.o_exit 1");
    let clear = line_of(&done, &format!("schedule clear {NS}:expire_o_exit"));
    assert!(set < clear || clear < set, "both lines are present");
    // And the expiry itself is refused once the done score is set.
    let exp = func(&out, "expire_o_exit");
    assert!(
        exp.contains("unless score #party dw.o_exit matches 1"),
        "{exp}"
    );
}

#[test]
fn the_three_starts_schedule_where_they_say() {
    // activation: in the objective's own activation.
    let out = build(&fixture("start-act", minute(), |_| {}));
    assert!(func(&out, "activate_o_exit").contains("expire_o_exit 1200t replace"));
    // quest-start: in the quest's activation.
    let mut l = minute();
    l["from"] = json!("quest-start");
    l["ticks"] = json!(2400);
    let out = build(&fixture("start-quest", l, |_| {}));
    let qa = func(&out, "activate_q_open_the_door");
    assert!(qa.contains("expire_o_exit 2400t replace"), "{qa}");
    let tick = func(&out, "tick");
    assert!(
        tick.lines().any(|l| l.starts_with("execute if score #party dw.qa_open_the_door matches 1")
            && l.ends_with(&format!(
                "unless score #actq_open_the_door dw.sys matches 1 run function {NS}:activate_q_open_the_door"
            ))),
        "{tick}"
    );
    // {objective}: in the named objective's activation.
    let mut l = minute();
    l["from"] = json!({"objective": "obj/talk"});
    l["ticks"] = json!(3600);
    let out = build(&fixture("start-obj", l, |_| {}));
    let talk = func(&out, "activate_o_talk");
    assert!(talk.contains("expire_o_exit 3600t replace"), "{talk}");
    assert!(
        !out.contains_key(&format!(
            "datapack/data/{NS}/function/activate_q_open_the_door.mcfunction"
        )),
        "no quest-start clock, no quest activation function"
    );
}

#[test]
fn the_countdown_is_drawn_and_removed_on_both_settlements() {
    let out = build(&fixture("bar", minute(), |_| {}));
    let bar = format!("{NS}:limit_exit");
    let act = func(&out, "activate_o_exit");
    assert!(act.contains(&format!("bossbar add {bar}")), "{act}");
    assert!(act.contains(&format!("bossbar set {bar} max 60")), "{act}");
    assert!(
        act.contains(&format!("function {NS}:limit_show_o_exit")),
        "the start draws the bar: {act}"
    );
    assert!(
        act.contains(&format!(
            "schedule function {NS}:limit_tick_o_exit 20t replace"
        )),
        "{act}"
    );
    let step = func(&out, "limit_tick_o_exit");
    assert!(
        step.contains(&format!(
            "schedule function {NS}:limit_tick_o_exit 20t replace"
        )),
        "{step}"
    );
    let show = func(&out, "limit_show_o_exit");
    assert!(show.contains("delvewright.ui.limit.countdown"), "{show}");
    assert!(show.contains("Go through the door"), "{show}");
    assert!(show.contains(&format!("bossbar set {bar} name")), "{show}");
    for f in ["complete_o_exit", "settle_expired_o_exit"] {
        let body = func(&out, f);
        assert!(
            body.contains(&format!("bossbar remove {bar}")),
            "{f}: {body}"
        );
        assert!(
            body.contains(&format!("schedule clear {NS}:limit_tick_o_exit")),
            "{f}: {body}"
        );
    }
    for s in [
        delvewright_dsl::chrome::LIMIT_COUNTDOWN,
        delvewright_dsl::chrome::LIMIT_EXPIRED,
    ] {
        assert!(delvewright_dsl::chrome::ALL.contains(&s));
    }
}

/// spec-0141 §6: a member who first joins after the clock started is shown
/// its bar. The bar's players are restated on every redraw — the step the
/// clock runs once a second — not only at the start, and the suite carries a
/// two-member template that spawns the member after the start and asserts the
/// bar reaches every player present after the first redraw.
#[test]
fn a_member_who_joins_after_the_start_is_shown_the_bar() {
    let out = build(&fixture("late-bar", minute(), |_| {}));
    let bar = format!("{NS}:limit_exit");
    let show = func(&out, "limit_show_o_exit");
    assert!(
        show.lines()
            .any(|l| l == format!("bossbar set {bar} players @a")),
        "the redraw restates the bar's players: {show}"
    );
    let step = func(&out, "limit_tick_o_exit");
    assert!(
        step.contains(&format!("function {NS}:limit_show_o_exit")),
        "the once-a-second step redraws: {step}"
    );
    let pt = template(&out, "party_limit_bar_o_exit");
    let start = line_of(&pt, "function hello-world:activate_o_exit");
    let spawn = line_of(&pt, "dummy dwlb0p1 spawn");
    let wait = line_of(&pt, "await delay 21t");
    let read = line_of(&pt, &format!("run bossbar get {bar} players"));
    assert!(
        start < spawn && spawn < wait && wait < read,
        "the member arrives after the start and is read after a redraw: {pt}"
    );
    assert!(pt.contains("if entity @a"), "{pt}");
    assert!(pt.contains("dummy dwlb0p1 leave"), "{pt}");
    assert!(
        pt.contains(&format!("bossbar remove {bar}")),
        "the template stops the clock it started: {pt}"
    );
    let b = emit::absent_binding(
        &Plan::build(
            &parse_campaign(
                &load_campaign_dir(&fixture("late-bar-b", minute(), |_| {}))
                    .unwrap()
                    .raw,
            )
            .unwrap(),
            &PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap(),
        )
        .unwrap(),
        &out,
    );
    assert_eq!((b.limits, b.limits_judged), (1, 1), "{}", b.line());
    // A clock too short to redraw is shown once, to whoever is there: no
    // template, and nothing to bind.
    let mut short = minute();
    short["ticks"] = json!(20);
    let out = build(&fixture("late-bar-short", short, |_| {}));
    assert!(
        !out.contains_key(&format!(
            "packtest-datapack/data/{NS}/test/party_limit_bar_o_exit.mcfunction"
        )),
        "a clock that never redraws owes no late-member template"
    );
}

/// §8: two templates per limit, the expiry stepping `ticks + 1`.
#[test]
fn the_packtest_owes_two_templates_per_limit() {
    let mut l = minute();
    l["ticks"] = json!(300);
    let out = build(&fixture("pt", l, |_| {}));
    let exp = template(&out, "limit_o_exit_expires");
    assert!(exp.contains("await delay 301t"), "{exp}");
    assert!(
        exp.contains("assert score #party dw.x_exit matches 1"),
        "{exp}"
    );
    assert!(
        exp.contains("#lim_done_exit"),
        "the done score is read: {exp}"
    );
    assert!(
        exp.contains("assert score #party dw.f_late matches 1"),
        "{exp}"
    );
    assert!(
        exp.contains("#lim_open_exit"),
        "the drivers' guard is read: {exp}"
    );
    let done = template(&out, "limit_o_exit_done");
    assert!(done.contains("await delay 301t"), "{done}");
    assert!(
        done.contains("function hello-world:complete_o_exit"),
        "{done}"
    );
    assert!(
        done.contains("assert score #party dw.o_exit matches 1"),
        "{done}"
    );
    assert!(
        done.contains("#lim_x_exit"),
        "the expired score is read: {done}"
    );
}

/// §2: `despawn-wave` is the re-seat's own removal. `souls-bonfire`'s
/// `wave/guards` is re-seated at a rest; the door's completion takes it
/// home, and the lines it emits are the re-seat's, before its spawn.
#[test]
fn despawn_wave_is_the_reseat_removal() {
    let dir = scratch("despawn");
    common::copy_dir_all(&common::compiler_fixtures_dir().join("souls-bonfire"), &dir);
    common::patch_file(&dir.join("quests.json"), |v| {
        let q = &mut v["content"]["quests"][1];
        q["on_objective_complete"]["obj/door"]
            .as_array_mut()
            .expect("the door has a bundle")
            .push(json!({
                "type": "despawn-wave", "wave": "wave/guards",
                "happening": {"text": "the guards are taken home", "verb": "departs"}
            }));
    });
    let loaded = load_campaign_dir(&dir).unwrap();
    let campaign = parse_campaign(&loaded.raw).expect("fixture parses");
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
    let out = common::build_and_look(
        &plan,
        &loaded.inputs,
        &structures,
        &CommandTree::v1_21_11(),
        &prefabs,
        None,
        &BTreeMap::new(),
    )
    .expect("builds");
    let read = |name: &str| {
        String::from_utf8(
            out[&format!("datapack/data/souls-bonfire/function/{name}.mcfunction")].clone(),
        )
        .unwrap()
    };
    let reseat = read("wave_reseat_guards");
    let removal: Vec<&str> = reseat
        .lines()
        .filter(|l| !l.contains("function souls-bonfire:spawn_guards"))
        .collect();
    assert!(!removal.is_empty(), "the re-seat removes: {reseat}");
    let done = read("complete_o_door");
    let lines: Vec<&str> = done.lines().collect();
    let at = lines
        .windows(removal.len())
        .position(|w| w == removal.as_slice())
        .unwrap_or_else(|| {
            panic!("the re-seat's removal is not in the despawn:\n{done}\n---\n{reseat}")
        });
    assert!(at > 0);
}

// ---------------------------------------------------------------------------
// §6 — the window, measured against the walk (`DW1084`).
// ---------------------------------------------------------------------------

fn delvec_build(dir: &Path) -> (i32, String, PathBuf) {
    let out = dir.with_extension("out");
    let _ = std::fs::remove_dir_all(&out);
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_delvec"))
        .args([
            "build",
            dir.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
            "--prefabs",
            common::prefabs_dir().to_str().unwrap(),
        ])
        .output()
        .expect("delvec runs");
    (
        o.status.code().unwrap_or(-1),
        format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        ),
        out,
    )
}

fn limit_ledger(out: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(out.join("validation/limit.json")).unwrap())
        .unwrap()
}

/// A window longer than the walk is green and the line states walk, window
/// and percentage; the same window one tick shorter than the walk is
/// `DW1084`, naming the objective, the start cell and both tick counts.
/// The perturbation moves the window alone across the walk it measured.
#[test]
fn a_window_shorter_than_its_walk_is_refused() {
    let (code, log, _) = delvec_build(&fixture("walk-green", minute(), |_| {}));
    assert_eq!(code, 0, "{log}");
    let line = log
        .lines()
        .find(|l| l.starts_with("limit binding (DW1084):"))
        .unwrap_or_else(|| panic!("no binding line:\n{log}"));
    assert!(line.contains("1 objective(s) carry a limit"), "{line}");
    assert!(
        line.contains("of 1200 tick(s)") && line.contains("%) — obj/exit"),
        "{line}"
    );
    // The perturbation is taken from the spawn (`quest-start`), the longer
    // walk, so a window one tick under it is still a legal window.
    let mut l = minute();
    l["from"] = json!("quest-start");
    let (code, log, out) = delvec_build(&fixture("walk-measure", l, |_| {}));
    assert_eq!(code, 0, "{log}");
    let ledger = limit_ledger(&out);
    let walk = ledger["limits"][0]["walk_ticks"].as_u64().expect("walked");
    assert!(
        walk > 20,
        "the door is more than five blocks from the spawn: {ledger}"
    );
    // Exactly the walk: green (the party sprints it exactly).
    let mut l = minute();
    l["from"] = json!("quest-start");
    l["ticks"] = json!(walk);
    let (code, log, _) = delvec_build(&fixture("walk-equal", l, |_| {}));
    assert_eq!(code, 0, "a window the walk equals is green:\n{log}");
    // One tick under: refused.
    let mut l = minute();
    l["from"] = json!("quest-start");
    l["ticks"] = json!(walk - 1);
    let (code, log, _) = delvec_build(&fixture("walk-red", l, |_| {}));
    assert_ne!(code, 0, "{log}");
    assert!(log.contains("DW1084"), "{log}");
    assert!(log.contains("obj/exit"), "{log}");
    assert!(log.contains(&format!("{} tick(s)", walk - 1)), "{log}");
    assert!(log.contains(&format!("{walk} tick(s)")), "{log}");
    assert!(
        log.contains("[5, 65, 2]") || log.contains("step 0"),
        "the start is named: {log}"
    );
}

/// `from: quest-start` measures from the step that opens the quest — the
/// spawn, for hello-world's campaign-start quest — which is a longer walk
/// than from the keeper.
#[test]
fn quest_start_measures_from_the_triggering_step() {
    let (_, log, out) = delvec_build(&fixture("qs-act", minute(), |_| {}));
    let act = limit_ledger(&out)["limits"][0].clone();
    let mut l = minute();
    l["from"] = json!("quest-start");
    let (code, log2, out) = delvec_build(&fixture("qs-quest", l, |_| {}));
    assert_eq!(code, 0, "{log}\n{log2}");
    let qs = limit_ledger(&out)["limits"][0].clone();
    assert!(
        qs["walk_ticks"].as_u64() > act["walk_ticks"].as_u64(),
        "quest-start walks from the spawn, past the keeper: {qs} vs {act}"
    );
    assert_ne!(qs["walk_from"], act["walk_from"], "{qs} vs {act}");
}

/// spec-0133 §3: a clock started before its objective opens — here at the
/// keeper's talk — can run out while the objective is still closed. The clock
/// marks it run out (`#lx_<obj>`), and the objective is **born expired**: the
/// tick it opens it settles expired, `on_expire` firing, never left with no
/// window at all. The old behaviour had neither the mark nor the driver, and
/// left such an objective open forever with no clock.
#[test]
fn an_objective_whose_clock_ran_out_before_it_opened_is_born_expired() {
    let mut l = minute();
    l["from"] = json!({"objective": "obj/talk"});
    let out = build(&fixture("born", l, |_| {}));
    let exp = func(&out, "expire_o_exit");
    assert!(
        exp.contains(
            "execute unless score #party dw.o_exit matches 1 run scoreboard players set #lx_exit dw.sys 1"
        ),
        "the clock marks a not-done objective run out, open or not:\n{exp}"
    );
    let tick = func(&out, "tick");
    let born = tick
        .lines()
        .find(|l| l.starts_with("execute if score #lx_exit dw.sys matches 1"))
        .unwrap_or_else(|| panic!("no born-expired driver in\n{tick}"));
    assert!(
        born.contains("if score #party dw.o_talk matches 1")
            && born.contains("unless score #party dw.x_exit matches 1")
            && born.ends_with(&format!("run function {NS}:settle_expired_o_exit")),
        "it settles the objective the tick its own guard opens, once: {born}"
    );
    assert!(func(&out, "setup").contains("scoreboard players set #lx_exit dw.sys 0"));
    // A clock from the objective's own activation cannot run out before it
    // opens: no driver.
    let out = build(&fixture("born-act", minute(), |_| {}));
    assert!(!func(&out, "tick").contains("#lx_exit dw.sys matches 1"));
}

/// spec-0133 §3: a `quest-start` clock on a quest active at world load starts
/// at the first player's arrival — the first-join hook `join_place` keys on —
/// never at tick 1 of a world nobody has entered.
#[test]
fn a_quest_start_clock_at_world_load_waits_for_the_first_arrival() {
    let mut l = minute();
    l["from"] = json!("quest-start");
    let out = build(&fixture("arrival", l, |_| {}));
    let tick = func(&out, "tick");
    let driver = tick
        .lines()
        .find(|l| l.ends_with(&format!("run function {NS}:activate_q_open_the_door")))
        .unwrap_or_else(|| panic!("no quest-start driver in\n{tick}"));
    let joined = out.contains_key(&format!(
        "datapack/data/{NS}/function/join_place.mcfunction"
    ));
    let arrival = if joined {
        " if entity @a[tag=dw_joined] "
    } else {
        " if entity @a "
    };
    assert!(driver.contains(arrival), "{driver}");
}

/// §8 and `DW0807`: every objective kind that may carry a `limit` keeps its
/// generated PackTests' batch-state ownership. keep-trial has one objective of
/// each of the five kinds (talk-to, kill, collect, interact, reach-anchor);
/// with a limit on every one, the build must not refuse a template that reads
/// an expired score it never writes, and each verb template that drives a
/// limited objective writes that score itself.
#[test]
fn every_limited_objective_kind_owns_its_expired_score_in_packtest() {
    let dir = scratch("kinds");
    common::copy_dir_all(&common::keep_trial_dir(), &dir);
    let mut kinds = Vec::new();
    common::patch_file(&dir.join("quests.json"), |v| {
        for q in v["content"]["quests"].as_array_mut().unwrap() {
            for o in q["objectives"].as_array_mut().unwrap() {
                kinds.push(o["type"].as_str().unwrap().to_string());
                o["limit"] = json!({"ticks": 72000});
            }
        }
    });
    kinds.sort();
    assert_eq!(
        kinds,
        ["collect", "interact", "kill", "reach-anchor", "talk-to"],
        "the fixture binds every kind that may carry a limit"
    );
    let out = match build_result(&dir) {
        Ok(out) => out,
        Err(e) => panic!("a campaign whose every objective is limited builds: {e:?}"),
    };
    let ns = "keep-trial";
    let mut judged = 0;
    for name in [
        "verb_collect",
        "verb_interact",
        "collect_preheld",
        "verb_kill",
        "verb_flag_gate",
    ] {
        let path = format!("packtest-datapack/data/{ns}/test/{name}.mcfunction");
        let Some(bytes) = out.get(&path) else {
            continue;
        };
        let t = String::from_utf8(bytes.clone()).unwrap();
        assert!(
            t.lines()
                .any(|l| l.starts_with("scoreboard players set #party dw.x_")),
            "`{name}` drives a limited objective and writes its expired score\n{t}"
        );
        judged += 1;
    }
    assert!(
        judged >= 4,
        "the kill, collect and interact verb templates were judged: {judged}"
    );
}

/// §8 and `DW0807`: a limited objective's templates write every score its
/// guard reads, the numeric terms of its gate among them. `obj/exit` waits on
/// `state/keys` (the keeper's talk hands one over) and carries a limit: the
/// expiry template's closing guard reads `dw.s_keys`, so the template drives
/// it open — at the start and again in the tick it reads the guard — and puts
/// it back at the end. Red before: `limit_o_exit_expires` read the datum and
/// never wrote it, and the build refused it (`DW0807`).
#[test]
fn a_limited_objectives_templates_own_its_numeric_gate() {
    let dir = fixture("numeric", minute(), |v| {
        v["content"]["state"] = json!([{"id": "state/keys", "scope": "party"}]);
        let q = &mut v["content"]["quests"][0];
        q["objectives"][1]["requires_state"] =
            json!([{"state": "state/keys", "op": "at-least", "value": 1}]);
        q["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap()
            .push(json!({"type": "add-state", "state": "state/keys", "amount": 1}));
    });
    let out = match build_result(&dir) {
        Ok(out) => out,
        Err(e) => panic!("a limited objective with a numeric gate builds: {e:?}"),
    };
    let exp = template(&out, "limit_o_exit_expires");
    let drive = "scoreboard players set #party dw.s_keys 1";
    let open = line_of(&exp, "#lim_open_exit");
    let first = line_of(&exp, drive);
    assert!(
        first < line_of(&exp, "await delay"),
        "driven open before the clock runs:\n{exp}"
    );
    assert!(
        exp.lines()
            .take(open)
            .skip(line_of(&exp, "await delay"))
            .any(|l| l == drive),
        "driven open again in the tick the guard is read:\n{exp}"
    );
    assert!(
        exp.lines()
            .skip(open)
            .any(|l| l == "scoreboard players set #party dw.s_keys 0"),
        "put back at the end:\n{exp}"
    );
    let done = template(&out, "limit_o_exit_done");
    assert!(done.contains(drive), "{done}");
}

/// §8: a limit's templates hold the objective's state still while the clock
/// runs. Measured on the town's PackTest: a dummy an earlier template handed
/// the collect's item stayed on the server and completed the objective inside
/// the expiry template's window (`#lim_done` 1, by turns with the suite's
/// order); and a census the gate reads was put back to the bodies in its box
/// (none) by the engine's `census_tick`, so the objective stopped being
/// pending and its clock settled nothing (`dw.x` 0 at the wake). keep-trial
/// with a limit on its collect and on its shrine, the shrine gated on a
/// census of the guards: the collect's templates take the item from every
/// player before the clock; the shrine's stop the census tick before it and
/// start it again at the end. Red before: neither line was written.
#[test]
fn a_limits_templates_hold_its_state_still_while_the_clock_runs() {
    let dir = scratch("held-still");
    common::copy_dir_all(&common::keep_trial_dir(), &dir);
    common::patch_file(&dir.join("quests.json"), |v| {
        v["content"]["state"] = json!([{
            "id": "state/guards-home", "scope": "party",
            "counts": {"region": {"anchor": "anchor/keeper-stand", "extent": [3, 1, 3]},
                       "of": {"wave": "wave/guards"}}
        }]);
        for q in v["content"]["quests"].as_array_mut().unwrap() {
            for o in q["objectives"].as_array_mut().unwrap() {
                if o["id"] == "obj/key" || o["id"] == "obj/shrine" {
                    o["limit"] = json!({"ticks": 72000});
                }
                if o["id"] == "obj/shrine" {
                    o["requires_state"] =
                        json!([{"state": "state/guards-home", "op": "at-least", "value": 1}]);
                }
            }
        }
    });
    let out = match build_result(&dir) {
        Ok(out) => out,
        Err(e) => panic!("the fixture builds: {e:?}"),
    };
    let tpl = |name: &str| {
        let path = format!("packtest-datapack/data/keep-trial/test/{name}.mcfunction");
        String::from_utf8(
            out.get(&path)
                .unwrap_or_else(|| panic!("no {path}"))
                .clone(),
        )
        .unwrap()
    };
    for name in ["limit_o_key_expires", "limit_o_key_done"] {
        let t = tpl(name);
        let clear = line_of(&t, "clear @a minecraft:tripwire_hook");
        assert!(clear < line_of(&t, "await delay"), "{name}:\n{t}");
    }
    for name in ["limit_o_shrine_expires", "limit_o_shrine_done"] {
        let t = tpl(name);
        let stop = line_of(&t, "schedule clear keep-trial:census_tick");
        assert!(
            stop > line_of(&t, "function keep-trial:setup"),
            "{name}:\n{t}"
        );
        assert!(stop < line_of(&t, "await delay"), "{name}:\n{t}");
        assert!(
            line_of(&t, "schedule function keep-trial:census_tick 10t replace")
                > line_of(&t, "await delay"),
            "started again after the wait:\n{t}"
        );
    }
    // A limit whose gate reads no census leaves the tick alone.
    assert!(!tpl("limit_o_key_expires").contains("census_tick"));
}

/// spec-0104 §6 × spec-0133 §3: the compass template drives which objectives
/// are open, and a limited objective is open only while its expired score is
/// not 1, and settles for the objectives `after` it on its settled score. The
/// template owns both, as it owns the objective's own score: an expiry
/// template that stopped before its own close leaves the expired score at 1,
/// and in the gallery's PackTest `guide_compass` read the open set that
/// sibling left (red by turns with the suite's order). Red before: the
/// template wrote `dw.o_<obj>` and neither of the two.
#[test]
fn the_compass_template_owns_a_limited_objectives_settlement() {
    let out = build(&fixture("compass", minute(), |_| {}));
    let Some(bytes) = out.get(&format!(
        "packtest-datapack/data/{NS}/test/guide_compass.mcfunction"
    )) else {
        panic!("hello-world emits the compass template");
    };
    let t = String::from_utf8(bytes.clone()).unwrap();
    let drive = line_of(&t, "function hello-world:compass_give");
    for owned in [
        "scoreboard players set #party dw.x_exit 0",
        "scoreboard players set #party dw.os_exit ",
    ] {
        assert!(
            line_of(&t, owned) < drive,
            "`{owned}` before the drive:\n{t}"
        );
    }
}

/// keep-trial with a limit on `obj/shrine`, gated on a census of the guards
/// and nothing else, `from` as given: the town's goats, in small. `obj/door`
/// carries a limit and no gate.
fn census_gated(tag: &str, from: Value) -> PathBuf {
    let dir = scratch(tag);
    common::copy_dir_all(&common::keep_trial_dir(), &dir);
    common::patch_file(&dir.join("quests.json"), |v| {
        v["content"]["state"] = json!([{
            "id": "state/guards-home", "scope": "party",
            "counts": {"region": {"anchor": "anchor/keeper-stand", "extent": [3, 1, 3]},
                       "of": {"wave": "wave/guards"}}
        }]);
        for q in v["content"]["quests"].as_array_mut().unwrap() {
            for o in q["objectives"].as_array_mut().unwrap() {
                if o["id"] == "obj/shrine" {
                    o["limit"] = json!({"ticks": 72000, "from": from.clone()});
                    o.as_object_mut().unwrap().remove("requires_flags");
                    o["requires_state"] =
                        json!([{"state": "state/guards-home", "op": "at-least", "value": 1}]);
                }
                if o["id"] == "obj/door" {
                    o["limit"] = json!({"ticks": 72000});
                }
            }
        }
    });
    dir
}

/// A keep-trial build's file as text.
fn keep_trial_file(out: &BuildOutput, path: &str) -> String {
    String::from_utf8(out.get(path).unwrap_or_else(|| panic!("no {path}")).clone()).unwrap()
}

/// **A clock settles its task whatever became of the bodies its gate counts**
/// (spec-0133 §3 as amended). A census the gate reads drops for good when a
/// body it counts dies, and a clock held to the gate would then never settle:
/// the town's `obj/pen-the-goats` (`at-least 3` goats in the pen) with a goat
/// dead, a soft-lock. Neither the expiry nor the born-expired driver reads the
/// census; the completion still does. Red when either reads the objective's
/// pending guard in place of its open guard.
#[test]
fn an_expiry_settles_whatever_its_census_reads() {
    let census = "dw.s_guards_home";
    let out = build(&census_gated("census-exp", json!("activation")));
    let exp = keep_trial_file(
        &out,
        "datapack/data/keep-trial/function/expire_o_shrine.mcfunction",
    );
    assert!(
        exp.contains("run function keep-trial:settle_expired_o_shrine"),
        "{exp}"
    );
    assert!(!exp.contains(census), "the expiry reads the census:\n{exp}");
    let tick = keep_trial_file(&out, "datapack/data/keep-trial/function/tick.mcfunction");
    let complete = tick
        .lines()
        .find(|l| l.contains("run function keep-trial:complete_o_shrine"))
        .unwrap_or_else(|| panic!("{tick}"));
    assert!(
        complete.contains(&format!("if score #party {census} matches 1..")),
        "the completion still reads the census: {complete}"
    );

    let out = build(&census_gated("census-born", json!("quest-start")));
    let tick = keep_trial_file(&out, "datapack/data/keep-trial/function/tick.mcfunction");
    let born = tick
        .lines()
        .find(|l| l.starts_with("execute if score #lx_shrine dw.sys matches 1"))
        .unwrap_or_else(|| panic!("no born-expired driver in\n{tick}"));
    assert!(!born.contains(census), "{born}");
    assert!(
        born.ends_with("run function keep-trial:settle_expired_o_shrine"),
        "{born}"
    );
}

/// **The runtime half**: per limited objective with a gate, a third template,
/// `limit_<obj>_expires_shut`, opens everything the expiry template opens,
/// then shuts exactly one term of the gate — here the census, driven below
/// its bound with the census tick held — runs the clock, and asserts the
/// objective expired, not done, and its gate still shut at the wake. An
/// objective whose limit has no gate owes none.
#[test]
fn a_gated_limit_owes_a_template_that_expires_with_its_gate_shut() {
    let out = build(&census_gated("census-shut", json!("activation")));
    let t = keep_trial_file(
        &out,
        "packtest-datapack/data/keep-trial/test/limit_o_shrine_expires_shut.mcfunction",
    );
    let wait = line_of(&t, "await delay 72001t");
    let open = "scoreboard players set #party dw.s_guards_home 1";
    let shut = "scoreboard players set #party dw.s_guards_home 0";
    let opened = t
        .lines()
        .position(|l| l == open)
        .unwrap_or_else(|| panic!("{t}"));
    let shut_at = t
        .lines()
        .position(|l| l == shut)
        .unwrap_or_else(|| panic!("{t}"));
    assert!(
        opened < shut_at && shut_at < wait,
        "opened, then shut, before the clock:\n{t}"
    );
    assert!(
        line_of(&t, "schedule clear keep-trial:census_tick") < wait,
        "{t}"
    );
    assert!(
        line_of(&t, "function keep-trial:activate_o_shrine") < wait,
        "{t}"
    );
    for after in [
        "assert score #party dw.x_shrine matches 1",
        "assert score #lim_sd_shrine dw.sys matches 0",
        "assert score #lim_sg_shrine dw.sys matches 0",
    ] {
        assert!(line_of(&t, after) > wait, "`{after}` after the wait:\n{t}");
    }
    let gate_read = line_of(&t, "run scoreboard players set #lim_sg_shrine dw.sys 1");
    assert!(
        t.lines()
            .nth(gate_read)
            .unwrap()
            .contains("if score #party dw.s_guards_home matches 1.."),
        "{t}"
    );
    assert!(
        !out.contains_key(
            "packtest-datapack/data/keep-trial/test/limit_o_door_expires_shut.mcfunction"
        ),
        "an ungated limit owes no shut-gate template"
    );
    assert!(
        out.contains_key("packtest-datapack/data/keep-trial/test/limit_o_door_expires.mcfunction")
    );
}
