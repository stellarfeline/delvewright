//! The campaign mechanism PackTest vs scheduled endings and declared branches.
//!
//! Two defects in one template, both structural:
//!
//!   1. `campaign-complete` may sit at any nesting depth (spec-0025 / DW0481);
//!      the-wake schedules it 250t into its closing `sequence`. The old template
//!      drove every completion and `assert`ed **in the same tick**, so the
//!      assert was structurally unreachable ("Expected #party dw.campaign to
//!      match 1, but got 0 on tick 0").
//!   2. It drove BOTH branches' terminal objectives in one tick — a state no
//!      playthrough reaches; the template did not model branches at all.
//!
//! The fixes under test: a scheduled ending is `await`ed with the timeout sized
//! by the tail the emitter itself scheduled; a branch campaign drives one
//! coherent per-branch path per scheduler-serialized phase; and the ending tail
//! is exported on the terminal `assert-complete` step (`ending_tail_ticks`) so
//! the harness completion window covers it too.

use crate::common;

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildOutput};
use delvec::compiler::load::load_campaign_dir;
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::PrefabRegistry;
use delvewright_dsl::parse_campaign;

/// Per-call scratch dir (cargo runs tests in parallel; see `packtest_batch.rs`).
fn scratch_dir(kind: &str) -> std::path::PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    std::env::temp_dir().join(format!(
        "dw-packtest-campaign-{kind}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ))
}

/// Build a campaign directory through the real emitter (mirrors the other
/// integration suites' builders).
fn build_dir(dir: &Path) -> BuildOutput {
    let loaded = load_campaign_dir(dir).unwrap();
    let campaign = parse_campaign(&loaded.raw).expect("valid campaign parses");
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
    let tree = CommandTree::v1_21_11();
    emit::build(
        &plan,
        &loaded.inputs,
        &structures,
        &tree,
        &prefabs,
        None,
        &BTreeMap::new(),
    )
    .expect("emission succeeds")
}

fn text(out: &BuildOutput, path: &str) -> String {
    String::from_utf8(
        out.get(path)
            .unwrap_or_else(|| panic!("missing {path}: {:?}", out.keys()))
            .clone(),
    )
    .unwrap()
}

/// hello-world with its finale `campaign-complete` moved 240t into a closing
/// `sequence` — the-wake's shape, minimized.
fn build_scheduled_hello_world() -> BuildOutput {
    let src = common::hello_world_dir();
    let dst = scratch_dir("sched");
    let _ = std::fs::remove_dir_all(&dst);
    std::fs::create_dir_all(&dst).unwrap();
    for f in common::STAGE_FILES {
        std::fs::copy(src.join(f), dst.join(f)).unwrap();
    }
    let search = r#"        "on_complete": [
          {
            "happening": {
              "text": "the delve is complete",
              "verb": "survives"
            },
            "type": "campaign-complete"
          }
        ]"#;
    let replace = r#"        "on_complete": [
          {
            "type": "sequence",
            "steps": [
              { "at_ticks": 0, "effects": [ { "type": "narrate", "style": "chat", "text": "The door swings wide." } ] },
              { "at_ticks": 240, "effects": [ { "type": "campaign-complete",
                  "happening": { "verb": "survives", "text": "the delve is complete" } } ] }
            ]
          }
        ]"#;
    let qp = dst.join("quests.json");
    let q = std::fs::read_to_string(&qp)
        .unwrap()
        .replace(search, replace);
    assert!(q.contains("at_ticks"), "quests.json patch applied");
    std::fs::write(&qp, q).unwrap();
    let out = build_dir(&dst);
    let _ = std::fs::remove_dir_all(&dst);
    out
}

/// branch-two-endings with the bolt branch's `campaign-complete` moved 200t into
/// a `sequence` — a branch campaign whose branches differ in ending tail.
fn build_scheduled_branch_fixture() -> BuildOutput {
    let src = common::compiler_fixtures_dir().join("branch-two-endings");
    let dst = scratch_dir("branch-sched");
    let _ = std::fs::remove_dir_all(&dst);
    std::fs::create_dir_all(&dst).unwrap();
    for f in common::STAGE_FILES {
        std::fs::copy(src.join(f), dst.join(f)).unwrap();
    }
    // Wrap the losing ending in a `sequence` so the ending fires 200 ticks
    // later — the AWAITED-ending shape the template below must handle.
    common::patch_file(&dst.join("quests.json"), |d| {
        let effects = common::objective_effects(d, 1, "obj/bolt");
        let idx = effects
            .iter()
            .position(|e| e["type"] == "campaign-complete")
            .expect("quest/bolt still ends the campaign on obj/bolt");
        let ending = effects[idx].clone();
        effects[idx] = serde_json::json!({
            "type": "sequence",
            "steps": [ { "at_ticks": 200, "effects": [ending] } ]
        });
    });
    let out = build_dir(&dst);
    let _ = std::fs::remove_dir_all(&dst);
    out
}

/// A scheduled ending is AWAITED, with the template timeout sized by the tail
/// the emitter itself scheduled — never a same-tick assert (the-wake defect 1).
#[test]
fn scheduled_ending_campaign_template_awaits_the_tail() {
    let out = build_scheduled_hello_world();
    let test = text(
        &out,
        "packtest-datapack/data/hello-world/test/campaign.mcfunction",
    );
    assert!(
        test.contains("await score #party dw.campaign matches 1"),
        "the template must await the scheduled ending:\n{test}"
    );
    assert!(
        !test.contains("assert score"),
        "a same-tick assert is structurally unreachable past a scheduled ending:\n{test}"
    );
    assert!(
        test.contains("# @timeout 340"),
        "timeout = 100 base + the 240t scheduled tail:\n{test}"
    );
    // The template spans ticks, so shared progression state (quest-active
    // baselines) is hoisted into the drive function: the template's only
    // cross-tick surface is the completion objective it alone owns
    // (packtest_batch::party_state_across_ticks_is_owned).
    assert!(
        test.contains("function hello-world:pt_camp_drive"),
        "the drive is hoisted into pt_camp_drive:\n{test}"
    );
    let drive = text(
        &out,
        "packtest-datapack/data/hello-world/function/pt_camp_drive.mcfunction",
    );
    for line in [
        "scoreboard players set #party dw.campaign 0",
        "run function hello-world:complete_o_talk",
        "run function hello-world:complete_o_exit",
    ] {
        assert!(
            drive.contains(line),
            "drive must contain `{line}`:\n{drive}"
        );
    }

    // The same tail is exported for the harness tier: the terminal
    // `assert-complete` step carries `ending_tail_ticks`.
    let cp: serde_json::Value = serde_json::from_slice(&out["critical-path.json"]).unwrap();
    let last = cp["steps"].as_array().unwrap().last().unwrap();
    assert_eq!(last["action"], "assert-complete");
    assert_eq!(
        last["ending_tail_ticks"], 240,
        "the exported completion window must cover the scheduled tail: {last}"
    );
}

/// A synchronous-ending, branch-free campaign keeps the single-TICK template:
/// it asserts on the spot rather than awaiting, and its exported path carries no
/// tail field. The baseline and drive live in `pt_camp_drive` in both shapes —
/// see the emitter for the pair that makes hoisting unconditional — so what
/// distinguishes this shape is the close, not where the drive sits.
#[test]
fn synchronous_ending_keeps_the_single_tick_template() {
    let out = build_dir(&common::hello_world_dir());
    let test = text(
        &out,
        "packtest-datapack/data/hello-world/test/campaign.mcfunction",
    );
    assert!(test.contains("assert score #party dw.campaign matches 1"));
    assert!(test.contains("# @timeout 100"));
    assert!(!test.contains("await"));
    assert!(test.contains("function hello-world:pt_camp_drive"));
    // The template's own body touches ONE `#party` score — the one it asserts.
    // Everything else is inside the hoisted drive
    // (`packtest_batch::party_state_across_ticks_is_owned` reads this body).
    assert_eq!(
        test.matches("#party").count(),
        1,
        "the template body holds only the score it asserts:\n{test}"
    );
    let cp: serde_json::Value = serde_json::from_slice(&out["critical-path.json"]).unwrap();
    let last = cp["steps"].as_array().unwrap().last().unwrap();
    assert_eq!(last["action"], "assert-complete");
    assert!(
        last.get("ending_tail_ticks").is_none(),
        "no tail field for a synchronous ending: {last}"
    );
}

/// A branch campaign's mechanism test drives one coherent path per branch —
/// never both terminals in one pass (the-wake defect 2) — with each phase's
/// verdict taken after that branch's own scheduled tail.
#[test]
fn branch_campaign_template_drives_each_branch_coherently() {
    let out = build_scheduled_branch_fixture();
    let ns = "hello-world"; // the fixture reuses hello-world's campaign_id

    let test = text(
        &out,
        &format!("packtest-datapack/data/{ns}/test/campaign.mcfunction"),
    );
    assert!(
        test.contains("await score #camp_phase dw.sys matches 2"),
        "one verdict per reachable branch:\n{test}"
    );
    assert!(
        test.contains(&format!("function {ns}:pt_camp_run_0")),
        "the template starts the phase chain:\n{test}"
    );
    // timeout = 100 base + (hold: 0 tail + 20 margin) + (bolt: 200 tail + 20 margin)
    assert!(
        test.contains("# @timeout 340"),
        "timeout sums each phase's tail + margin:\n{test}"
    );

    let run0 = text(
        &out,
        &format!("packtest-datapack/data/{ns}/function/pt_camp_run_0.mcfunction"),
    );
    let run1 = text(
        &out,
        &format!("packtest-datapack/data/{ns}/function/pt_camp_run_1.mcfunction"),
    );

    // Phase 0 = branch/hold: decide -> watch -> walk-out, never the bolt terminal.
    for f in [
        "complete_o_decide",
        "complete_o_watch",
        "complete_o_walk_out",
    ] {
        assert!(run0.contains(f), "hold phase drives {f}:\n{run0}");
    }
    assert!(
        !run0.contains("complete_o_bolt"),
        "the hold phase must not drive the bolt branch's terminal:\n{run0}"
    );
    // The branch's scripted dialogue choice is emulated as the flag it sets.
    assert!(
        run0.contains("scoreboard players set #party dw.f_wait 1"),
        "hold phase sets its branch flag:\n{run0}"
    );
    assert!(
        !run0.contains("dw.f_flee 1"),
        "hold phase must not set the sibling branch's flag:\n{run0}"
    );

    // Phase 1 = branch/bolt: decide -> bolt, never the hold-only objectives.
    assert!(
        run1.contains("complete_o_bolt"),
        "bolt phase drives its terminal:\n{run1}"
    );
    assert!(
        !run1.contains("complete_o_watch") && !run1.contains("complete_o_walk_out"),
        "the bolt phase must not drive the hold branch's objectives:\n{run1}"
    );
    assert!(
        run1.contains("scoreboard players set #party dw.f_flee 1"),
        "bolt phase sets its branch flag:\n{run1}"
    );
    // Each phase re-baselines the whole progression surface (a prior phase's
    // completed quest would otherwise keep its guarded on_complete from
    // re-firing).
    for line in [
        "scoreboard players set #party dw.campaign 0",
        "scoreboard players set #party dw.q_bolt 0",
        "scoreboard players set #party dw.o_decide 0",
        "scoreboard players set #party dw.f_wait 0",
    ] {
        assert!(
            run1.contains(line),
            "phase re-baseline must contain `{line}`:\n{run1}"
        );
    }
    // The bolt phase's verdict waits out ITS ending tail (200t) + margin.
    assert!(
        run1.contains(&format!("schedule function {ns}:pt_camp_check_1 220t")),
        "the bolt verdict is scheduled past the branch's 200t tail:\n{run1}"
    );
    assert!(
        run0.contains(&format!("schedule function {ns}:pt_camp_check_0 20t")),
        "the hold verdict needs only the margin (synchronous ending):\n{run0}"
    );

    // The checks: verdict + chain to the next phase; the last check ends the chain.
    let chk0 = text(
        &out,
        &format!("packtest-datapack/data/{ns}/function/pt_camp_check_0.mcfunction"),
    );
    let chk1 = text(
        &out,
        &format!("packtest-datapack/data/{ns}/function/pt_camp_check_1.mcfunction"),
    );
    for chk in [&chk0, &chk1] {
        assert!(
            chk.contains("execute if score #party dw.campaign matches 1 run")
                && chk.contains("scoreboard players add #camp_phase dw.sys 1"),
            "each check takes the phase verdict:\n{chk}"
        );
    }
    assert!(chk0.contains(&format!("function {ns}:pt_camp_run_1")));
    assert!(
        !chk1.contains("pt_camp_run"),
        "the last check ends the chain:\n{chk1}"
    );

    // Every phase function is reachable from the template through the packtest
    // function graph (PackTest scans /test/ only; an orphan under /function/
    // would never run).
    let mut reached: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut frontier = vec![test.clone()];
    while let Some(body) = frontier.pop() {
        for (path, bytes) in &out {
            let Some(name) = path
                .strip_prefix(&format!("packtest-datapack/data/{ns}/function/"))
                .and_then(|p| p.strip_suffix(".mcfunction"))
            else {
                continue;
            };
            if body.contains(&format!("{ns}:{name}")) && reached.insert(name.to_string()) {
                frontier.push(String::from_utf8(bytes.clone()).unwrap());
            }
        }
    }
    for path in out.keys() {
        if let Some(name) = path
            .strip_prefix(&format!("packtest-datapack/data/{ns}/function/"))
            .and_then(|p| p.strip_suffix(".mcfunction"))
            && name.starts_with("pt_camp_")
        {
            assert!(
                reached.contains(name),
                "phase function `{name}` is not reachable from the campaign template"
            );
        }
    }

    // Harness tier: each branch path exports its OWN ending tail.
    let bolt: serde_json::Value =
        serde_json::from_slice(&out[&common::world_file_of(&out, "branch/bolt", "path")]).unwrap();
    let last = bolt["steps"].as_array().unwrap().last().unwrap();
    assert_eq!(last["ending_tail_ticks"], 200, "bolt path tail: {last}");
    let hold: serde_json::Value =
        serde_json::from_slice(&out[&common::world_file_of(&out, "branch/hold", "path")]).unwrap();
    let last = hold["steps"].as_array().unwrap().last().unwrap();
    assert!(
        last.get("ending_tail_ticks").is_none(),
        "hold's ending is synchronous: {last}"
    );
}

/// The unpatched branch fixture (both endings synchronous) still gets the
/// branch-aware phased template — branch coherence is about exclusivity, not
/// about scheduling.
#[test]
fn synchronous_branch_campaign_still_gets_per_branch_phases() {
    let out = build_dir(&common::compiler_fixtures_dir().join("branch-two-endings"));
    let ns = "hello-world";
    let test = text(
        &out,
        &format!("packtest-datapack/data/{ns}/test/campaign.mcfunction"),
    );
    assert!(test.contains("await score #camp_phase dw.sys matches 2"));
    assert!(
        test.contains("# @timeout 140"),
        "100 base + 2 × 20t margin:\n{test}"
    );
    let run0 = text(
        &out,
        &format!("packtest-datapack/data/{ns}/function/pt_camp_run_0.mcfunction"),
    );
    assert!(!run0.contains("complete_o_bolt"));
}

/// The campaign template's drive functions: `pt_camp_drive` (one coherent
/// drive) or each `pt_camp_run_<i>` (one per branch phase), by name.
fn campaign_drive_fns(out: &BuildOutput, ns: &str) -> Vec<(String, String)> {
    let prefix = format!("packtest-datapack/data/{ns}/function/");
    out.iter()
        .filter_map(|(p, b)| {
            let name = p.strip_prefix(&prefix)?.strip_suffix(".mcfunction")?;
            (name == "pt_camp_drive" || name.starts_with("pt_camp_run_"))
                .then(|| (name.to_string(), String::from_utf8(b.clone()).unwrap()))
        })
        .collect()
}

/// Every drive of the campaign template opens on the world a fresh delve
/// has: each declared wave's bodies killed and its seating holders reset,
/// then every item entity and experience orb killed, all before the first
/// progression write — so what a phase costs, and what its waves fight,
/// does not depend on the phases or batches before it. Quantified over the
/// fixture's declared waves, which the fixture is checked to have.
#[test]
fn every_campaign_drive_clears_the_world_an_earlier_drive_left() {
    let dir = common::compiler_fixtures_dir().join("souls-bonfire");
    let raw = delvec::compiler::load::load_campaign_dir(&dir).unwrap().raw;
    let campaign = parse_campaign(&raw).unwrap();
    let ns = campaign.quests.campaign_id.as_str().to_string();
    let waves: Vec<&delvewright_dsl::Wave> = campaign.quests.content.waves.iter().collect();
    assert!(
        waves.len() >= 2 && waves.iter().any(|w| w.respawns_on_rest),
        "the fixture declares waves, one of them resting"
    );
    let out = build_dir(&dir);
    let drives = campaign_drive_fns(&out, &ns);
    assert!(!drives.is_empty(), "the campaign template has a drive");
    for (name, body) in &drives {
        let lines: Vec<&str> = body.lines().collect();
        let first_progression = lines
            .iter()
            .position(|l| l.starts_with("scoreboard players set #party "))
            .unwrap_or_else(|| panic!("{name} re-baselines the progression:\n{body}"));
        let world = &lines[..first_progression];
        let at = |want: &str| {
            world
                .iter()
                .position(|l| *l == want)
                .unwrap_or_else(|| panic!("{name} opens with `{want}`:\n{body}"))
        };
        let mut last_wave = 0;
        for w in &waves {
            let safe = delvec::compiler::plan::safe_local(w.id.as_str());
            last_wave = last_wave.max(at(&format!("kill @e[tag=dw_wave_{safe}]")));
            at(&format!("scoreboard players reset #{safe} dw.wave"));
            let seat = format!("scoreboard players reset #wseat_{safe} dw.sys");
            assert_eq!(
                world.contains(&seat.as_str()),
                w.respawns_on_rest,
                "{name}: a resting wave's seated mark is reset, and only a resting wave's:\n{body}"
            );
        }
        let items = at("kill @e[type=minecraft:item]");
        let orbs = at("kill @e[type=minecraft:experience_orb]");
        assert!(
            last_wave < items && last_wave < orbs,
            "{name}: the drops are killed after the bodies whose deaths drop them:\n{body}"
        );
    }

    // The world-wide kill puts the template in a batch of its own, whose first
    // commands dismiss every body but its own dummy.
    let test = text(
        &out,
        &format!("packtest-datapack/data/{ns}/test/campaign.mcfunction"),
    );
    assert!(
        test.contains(&format!("# @environment {ns}:solo/campaign")),
        "the campaign template runs alone:\n{test}"
    );
    let commands: Vec<&str> = test
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .collect();
    assert_eq!(
        commands[..4],
        [
            "scoreboard players reset @s",
            "tag @s add dw_pt_alone",
            "execute as @a[tag=!dw_pt_alone] run dummy @s leave",
            "tag @s remove dw_pt_alone",
        ],
        "the campaign template dismisses every other body first:\n{test}"
    );
}

/// The branch shape clears the world at the head of every phase, not only
/// the first.
#[test]
fn every_branch_phase_clears_the_world() {
    let out = build_dir(&common::compiler_fixtures_dir().join("branch-two-endings"));
    let drives = campaign_drive_fns(&out, "hello-world");
    assert_eq!(drives.len(), 2, "one drive per branch phase");
    for (name, body) in &drives {
        let items = body
            .lines()
            .position(|l| l == "kill @e[type=minecraft:item]")
            .unwrap_or_else(|| panic!("{name} kills the items:\n{body}"));
        let progression = body
            .lines()
            .position(|l| l.starts_with("scoreboard players set #party "))
            .unwrap();
        assert!(items < progression, "{name}:\n{body}");
    }
    // The world-wide item kill alone makes this template solo: the fixture
    // takes no body by any other line, so the solo record names the kill.
    let solo: serde_json::Value =
        serde_json::from_slice(&out["validation/packtest-solo.json"]).unwrap();
    let campaign = solo["solo"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["template"] == "campaign")
        .unwrap_or_else(|| panic!("the campaign template runs alone: {solo}"));
    assert!(
        campaign["takes"]
            .as_str()
            .unwrap()
            .ends_with("kill @e[type=minecraft:item]"),
        "the item kill is what makes it solo: {campaign}"
    );
}

/// The gallery — the engine's own campaign, built on every PR — carries the
/// same isolation: its campaign template is solo, dismisses every other body
/// first, and opens every drive by killing each of the gallery's declared
/// waves and every dropped item before its first progression write.
#[test]
fn the_gallery_campaign_template_runs_alone_on_a_fresh_world() {
    let root = common::repo_root();
    let quests: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("gallery/quests.json")).unwrap()).unwrap();
    let ns = quests["campaign_id"].as_str().unwrap().to_string();
    let waves: Vec<String> = quests["content"]["waves"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|w| w["id"].as_str().unwrap().to_string())
                .collect()
        })
        .unwrap_or_default();
    assert!(!waves.is_empty(), "the gallery declares waves");
    let dir = common::gallery_primary_built();
    let read =
        |rel: &str| std::fs::read_to_string(dir.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
    let test = read(&format!(
        "packtest-datapack/data/{ns}/test/campaign.mcfunction"
    ));
    assert!(
        test.contains(&format!("# @environment {ns}:solo/campaign")),
        "the gallery's campaign template runs alone:\n{test}"
    );
    assert!(
        test.contains("execute as @a[tag=!dw_pt_alone] run dummy @s leave"),
        "and dismisses every other body:\n{test}"
    );
    // A body an earlier batch left beside a scene's trigger sets the scene off
    // again between two batches: the next begins with none running.
    assert!(
        test.contains("tag @s remove dw_pt_alone\nscoreboard players reset #cs_live dw.sys\n"),
        "and begins with no scene running:\n{test}"
    );
    let fn_dir = dir.join(format!("packtest-datapack/data/{ns}/function"));
    let mut drives = 0;
    for entry in std::fs::read_dir(&fn_dir).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().to_string();
        let Some(stem) = name.strip_suffix(".mcfunction") else {
            continue;
        };
        if stem != "pt_camp_drive" && !stem.starts_with("pt_camp_run_") {
            continue;
        }
        drives += 1;
        let body = std::fs::read_to_string(fn_dir.join(&name)).unwrap();
        let lines: Vec<&str> = body.lines().collect();
        let progression = lines
            .iter()
            .position(|l| l.starts_with("scoreboard players set #party "))
            .unwrap_or_else(|| panic!("{stem} re-baselines the progression"));
        for w in &waves {
            let kill = format!(
                "kill @e[tag=dw_wave_{}]",
                delvec::compiler::plan::safe_local(w)
            );
            assert!(
                lines[..progression].contains(&kill.as_str()),
                "{stem} opens with `{kill}`:\n{body}"
            );
        }
        assert!(
            lines[..progression].contains(&"kill @e[type=minecraft:item]"),
            "{stem} kills the dropped items first:\n{body}"
        );
    }
    assert!(drives > 0, "the gallery's campaign template has a drive");
}

/// An ending's way may lead through more than objectives: here the bolt branch
/// is open only once a scene of the choice has run out, and then only by a
/// trigger. Its phase makes the path the build proved for that story world,
/// step after step, and waits a scene out before the act that needs it; the
/// other branch's phase never performs the trigger.
#[test]
fn a_branch_phase_makes_the_triggers_and_waits_of_its_proven_path() {
    let src = common::compiler_fixtures_dir().join("branch-two-endings");
    let dst = scratch_dir("branch-steps");
    let _ = std::fs::remove_dir_all(&dst);
    std::fs::create_dir_all(&dst).unwrap();
    for f in common::STAGE_FILES {
        std::fs::copy(src.join(f), dst.join(f)).unwrap();
    }
    common::patch_file(&dst.join("quests.json"), |d| {
        common::objective_effects(d, 0, "obj/decide").push(serde_json::json!({
            "type": "sequence",
            "when": { "requires_flags": ["flag/flee"] },
            "steps": [ { "at_ticks": 60, "effects": [
                { "type": "set-flag", "flag": "flag/scene-over" }
            ] } ]
        }));
        d["content"]["triggers"] = serde_json::json!([{
            "id": "trigger/unbar",
            "at": "anchor/door",
            "on": { "on": "approach", "range": 2 },
            "once": true,
            "requires_flags": ["flag/scene-over"],
            "effects": [ { "type": "set-flag", "flag": "flag/unbarred" } ]
        }]);
        d["content"]["quests"][1]["objectives"][0]["requires_flags"] =
            serde_json::json!(["flag/flee", "flag/unbarred"]);
    });
    let out = build_dir(&dst);
    let _ = std::fs::remove_dir_all(&dst);
    let ns = "hello-world";
    let phase = |i: usize| -> Vec<(String, String)> {
        let mut at = format!("pt_camp_run_{i}");
        let mut chain = Vec::new();
        loop {
            let body = text(
                &out,
                &format!("packtest-datapack/data/{ns}/function/{at}.mcfunction"),
            );
            let next = body
                .lines()
                .find_map(|l| l.strip_prefix(&format!("schedule function {ns}:")))
                .and_then(|l| l.split_whitespace().next())
                .expect("a stretch schedules the next, or the check")
                .to_string();
            chain.push((at, body));
            if next == format!("pt_camp_check_{i}") {
                return chain;
            }
            at = next;
        }
    };
    let bolt = phase(1);
    let place = |needle: &str| {
        bolt.iter()
            .position(|(_, b)| b.contains(needle))
            .unwrap_or_else(|| panic!("the bolt phase never runs `{needle}`: {bolt:#?}"))
    };
    let (decide, unbar, run) = (
        place("complete_o_decide"),
        place(&format!("function {ns}:trig_unbar")),
        place("complete_o_bolt"),
    );
    assert!(
        decide < unbar && unbar <= run,
        "the choice, then its scene run out, then the trigger, then the way out: {bolt:#?}"
    );
    let waited: u32 = bolt[decide..unbar]
        .iter()
        .map(|(_, b)| {
            b.lines()
                .find(|l| l.starts_with("schedule function"))
                .and_then(|l| l.split_whitespace().last())
                .and_then(|t| t.strip_suffix('t'))
                .and_then(|t| t.parse::<u32>().ok())
                .unwrap()
        })
        .sum();
    assert!(waited >= 60, "the scene takes 60 ticks, waited {waited}");
    let fresh = "scoreboard players reset #trig_unbar dw.sys";
    for i in [0, 1] {
        assert!(
            phase(i)[0].1.contains(fresh),
            "every phase starts with the trigger unfired"
        );
    }
    assert!(
        !phase(0)
            .iter()
            .any(|(_, b)| b.contains(&format!("function {ns}:trig_unbar"))),
        "the hold path has no use for the trigger"
    );
}
