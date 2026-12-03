//! `tests/fixtures/die-retry` — the smallest campaign that lets the bot tier's
//! **die-retry** stage bind.
//!
//! # Why a fixture had to be built for it
//!
//! The die-retry stage's premise is *"dying is always safe"*: death → respawn at
//! the governing checkpoint → walk back → re-engage, with no progression lost. It
//! is the load-bearing combat proof of a souls-shaped delve, and its precondition
//! is an **armed checkpoint before a mandatory encounter**. An encounter with none
//! is excluded with an advisory — correctly, because where a campaign puts
//! its rest points is `DW0379`/`DW0315`/`DW0316`'s judgement, not the bot's.
//!
//! Measured 2026-08-11 across every campaign and fixture in **both** repos: not
//! one build satisfied it. `keep-trial` and `hollow-vigil` field encounters with
//! no checkpoint before them; `nobodys-cave-island` compiles to zero mandatory
//! encounters; the drowned bell has no stage documents yet. So the stage had
//! reported green over **zero scripted deaths** everywhere it had ever run — the
//! same shape as the island's combat floor gate examining zero enemies for
//! nineteen rounds. The run report now states that as a binding count
//! (`die_retry_binding`), and this fixture is what gives the stage something to
//! examine.
//!
//! # Why it is a keep and not a room
//!
//! The first version put the checkpoint and the guard in one `prefab/hello-room`,
//! four blocks apart. `DW0478` refuses that, and is right to: a respawn point
//! inside a hostile's perception radius delivers the party into contact on the
//! tick they arrive, which is a soft-lock and the opposite of the property this
//! fixture exists to exercise. No placement inside an 11x11x6 room can satisfy
//! it — the room's longest diagonal is under the default 16-block
//! `follow_range`, so the constraint is geometric and not a matter of where the
//! anchors sit. Shrinking `follow_range` to buy the clearance is what the
//! diagnostic tells an author not to do, because it retunes the fight to hide a
//! placement bug.
//!
//! So the area is the `pool/stone-keep` jigsaw, whose pieces carry every anchor
//! this fixture names (`keeper-stand`, `door`, `exit`) in separate rooms: the
//! guard rises 27.7 blocks from the stone the party comes back to, and the walk
//! between them IS the loop under test. It is still one area — areas sit
//! `AREA_SPACING` apart across void, which a pathfinder-free bot cannot cross.
//!
//! # What this test holds
//!
//! Not that the loop passes — a server and a bot decide that, and only a hand
//! run of `validation/bot-run.sh` does. What it holds is the property that
//! makes the loop *reachable at all*, and which nothing else in the repo asserts:
//! this campaign compiles to a mandatory encounter whose governing checkpoint is
//! set by an EARLIER step. Without it the fixture could quietly drift back into
//! the state every other campaign is in, and the ladder would go on passing.

use crate::common;

use std::collections::BTreeMap;

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildOutput};
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::PrefabRegistry;
use delvewright_dsl::{Campaign, RawCampaign};

fn fixture_dir() -> std::path::PathBuf {
    common::compiler_fixtures_dir().join("die-retry")
}

fn parse_dir(dir: &std::path::Path) -> Campaign {
    let read = |n: &str| std::fs::read_to_string(dir.join(n)).unwrap();
    crate::common::parse_raw(&RawCampaign {
        world: read("world.json"),
        npcs: read("npcs.json"),
        classes: read("classes.json"),
        quest_plan: read("quest-plan.json"),
        quests: read("quests.json"),
        dialogue: read("dialogue.json"),
        world_edits: None,
        geometry_brief: None,
        layout_graph: None,
        site_plan: None,
        detail_plan: None,
        design: None,
    })
    .expect("campaign parses")
}

fn build(campaign: &Campaign, dir: &std::path::Path) -> BuildOutput {
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let plan = Plan::build(campaign, &prefabs).expect("plan builds");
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
        &common::campaign_inputs(dir),
        &structures,
        &CommandTree::v1_21_11(),
        &prefabs,
        None,
        &BTreeMap::new(),
    )
    .expect("the die-retry fixture must build")
}

fn json(out: &BuildOutput, path: &str) -> serde_json::Value {
    let bytes = out.get(path).unwrap_or_else(|| panic!("{path} is emitted"));
    serde_json::from_slice(bytes).expect("valid json")
}

/// The one property that makes the die-retry stage reachable: a mandatory
/// encounter, with a checkpoint the campaign sets at an EARLIER step.
#[test]
fn the_fixture_gives_the_die_retry_stage_something_to_bind_on() {
    let campaign = parse_dir(&fixture_dir());
    let out = build(&campaign, &fixture_dir());
    let plan = json(&out, "validation/combat-plan.json");

    let encounters = plan["encounters"]
        .as_array()
        .expect("the plan carries an encounters array");
    assert_eq!(
        encounters.len(),
        1,
        "exactly one mandatory encounter — the SMALLEST thing that binds, so a \
         failure here is about the loop and never about which fight it was: {plan:#}"
    );
    let enc = &encounters[0];

    // The precondition, stated the way `checkpointPrecondition` reads it: a
    // governing checkpoint must EXIST. `null` here is the state of every other
    // campaign in both repos, and it is what makes the stage skip and report a
    // green having scripted no death.
    let cp = enc["checkpoint"].as_array().unwrap_or_else(|| {
        panic!(
            "the encounter has NO governing checkpoint, so the die-retry stage will \
             skip it and pass having proved nothing — which is the exact condition \
             this fixture was built to escape: {plan:#}"
        )
    });
    assert_eq!(cp.len(), 3, "the checkpoint resolves to a cell: {plan:#}");

    // …and it must be armed BEFORE the fight. A checkpoint set by the encounter's
    // own kill step is not a checkpoint the party can die back to.
    let step = enc["step"].as_u64().expect("the encounter names its step");
    assert!(
        step >= 1,
        "the encounter cannot be the first step of the path, or nothing can have \
         fired a checkpoint ahead of it: {plan:#}"
    );

    // A plain `set-checkpoint` is armed the moment it fires; a bonfire is armed
    // only once the party RESTS at it, which the die-retry precondition treats as
    // unarmed until the path performs the rest. This fixture uses the former on
    // purpose — it is the shorter of the two loops, and the stage's own
    // precondition check is what would otherwise be under test here.
    let path = json(&out, "critical-path.json");
    let rests = path["steps"]
        .as_array()
        .expect("the path has steps")
        .iter()
        .filter(|s| s["action"] == "rest")
        .count();
    assert_eq!(
        rests, 0,
        "this fixture arms its checkpoint with `set-checkpoint`, not a bonfire — a \
         bonfire would make the stage's precondition depend on a rest step and turn \
         the fixture into a test of the precondition rather than of the loop"
    );
}

/// The fixture stays minimal. A fixture that grows is a fixture whose ladder run
/// gets slower and whose failures stop being about the thing it exists for.
#[test]
fn the_fixture_stays_the_smallest_thing_that_binds() {
    let campaign = parse_dir(&fixture_dir());
    assert_eq!(campaign.quests.content.waves.len(), 1, "one wave");
    assert_eq!(campaign.quests.content.quests.len(), 2, "two quests");
    let out = build(&campaign, &fixture_dir());
    let steps = json(&out, "critical-path.json")["steps"]
        .as_array()
        .expect("the path has steps")
        .len();
    assert!(
        steps <= 6,
        "the whole path is a class pick, a conversation, a fight and the completion \
         assertion; {steps} steps means something else got added"
    );
}

/// The fixture with one story trigger the guard's own bodies may fire: a
/// census of `of` at the stone the party respawns at, and a trigger on it that
/// writes a flag no step of the path performs. `extra` patches the trigger.
fn fixture_with_an_unattended_trigger(
    tag: &str,
    of: serde_json::Value,
    extra: impl FnOnce(&mut serde_json::Value),
) -> std::path::PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("die-retry-unattended")
        .join(format!("{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    common::copy_dir_all(&fixture_dir(), &dir);
    common::patch_file(&dir.join("quests.json"), |q| {
        let content = q["content"].as_object_mut().unwrap();
        content.insert(
            "state".into(),
            serde_json::json!([{
                "id": "state/guards-at-the-stone", "scope": "party", "initial": 0,
                "counts": {"region": {"anchor": "anchor/keeper-stand", "extent": [2, 2, 2]},
                           "of": of}
            }]),
        );
        let on = common::census_when(&mut q["content"], "state/guards-at-the-stone");
        let content = q["content"].as_object_mut().unwrap();
        let mut trigger = serde_json::json!({
            "id": "trigger/stone-overrun",
            "on": on,
            "requires_state": [{"state": "state/guards-at-the-stone", "op": "at-least", "value": 1}],
            "forbids_flags": ["flag/stone-overrun"],
            "effects": [
                {"type": "set-flag", "flag": "flag/stone-overrun"},
                {"type": "narrate", "style": "chat", "text": "The guard reaches the Keeper's stone."}
            ]
        });
        extra(&mut trigger);
        content.insert("triggers".into(), serde_json::json!([trigger]));
    });
    dir
}

/// The fixture's one `kill` step, from its exported path.
fn kill_step(dir: &std::path::Path) -> serde_json::Value {
    let campaign = parse_dir(dir);
    let out = build(&campaign, dir);
    json(&out, "critical-path.json")["steps"]
        .as_array()
        .expect("the path has steps")
        .iter()
        .find(|s| s["action"] == "kill")
        .cloned()
        .expect("the fixture's path fights its guard")
}

/// **A fight whose own bodies may fire a story trigger the world never
/// performs says so on its `kill` step** (critical-path format 13). A
/// die-retry death takes the party back to the stone; the guard follows, the
/// census counts it, and the run is no longer in the world the path walks. So
/// the step names the trigger as `unattended`, and the die-retry stage takes no
/// death there. Perturbations, each of which only the binding to the fight's
/// own bodies can tell apart: a census of a kind the guard is not carries
/// nothing, and a trigger whose gate the path never opens carries nothing.
#[test]
fn a_fight_whose_bodies_may_fire_an_unperformed_trigger_names_it() {
    let planted = fixture_with_an_unattended_trigger(
        "zombie",
        serde_json::json!({"kind": "minecraft:zombie"}),
        |_| {},
    );
    let kill = kill_step(&planted);
    assert_eq!(
        kill["unattended"],
        serde_json::json!(["trigger/stone-overrun"]),
        "the guard may walk onto the stone while the party is away: {kill:#}"
    );
    let by_wave = fixture_with_an_unattended_trigger(
        "wave",
        serde_json::json!({"wave": "wave/guards"}),
        |_| {},
    );
    assert_eq!(
        kill_step(&by_wave)["unattended"],
        serde_json::json!(["trigger/stone-overrun"]),
        "a census of the fight's own wave counts its bodies too"
    );
    let sheep = fixture_with_an_unattended_trigger(
        "sheep",
        serde_json::json!({"kind": "minecraft:sheep"}),
        |_| {},
    );
    let kill = kill_step(&sheep);
    assert!(
        kill.get("unattended").is_none(),
        "no body of the fight is counted there: {kill:#}"
    );
    let shut = fixture_with_an_unattended_trigger(
        "shut",
        serde_json::json!({"kind": "minecraft:zombie"}),
        |t| {
            t["requires_flags"] = serde_json::json!(["flag/never"]);
        },
    );
    let kill = kill_step(&shut);
    assert!(
        kill.get("unattended").is_none(),
        "a trigger whose gate the path never opens cannot fire: {kill:#}"
    );
    // The fight reads the trigger's flag, so the path performs it in front of
    // the fight: by the fight it is the path's own, spent.
    let spent = fixture_with_an_unattended_trigger(
        "spent",
        serde_json::json!({"kind": "minecraft:zombie"}),
        |t| {
            // Its gate stays open once it has fired: only its being the
            // path's own act takes it off the fight's step.
            t.as_object_mut().unwrap().remove("requires_state");
            t.as_object_mut().unwrap().remove("forbids_flags");
        },
    );
    common::patch_file(&spent.join("quests.json"), |q| {
        q["content"]["quests"][1]["objectives"][0]["requires_flags"] =
            serde_json::json!(["flag/summoned", "flag/stone-overrun"]);
        // The census counts no guard until the talk seats the wave, so the
        // trigger, and the fight it arms, come after the talk: unannounced,
        // the fight owes no line from the talk's stand (`DW0863`).
        q["content"]["quests"][1]["objectives"][0]["announcement"] = serde_json::json!("hidden");
    });
    let campaign = parse_dir(&spent);
    let out = build(&campaign, &spent);
    let steps = json(&out, "critical-path.json")["steps"].clone();
    let steps = steps.as_array().unwrap();
    let at = |a: &str| {
        steps
            .iter()
            .position(|s| crate::common::kind_of(s) == a || crate::common::id_of(s) == Some(a))
    };
    let (trigger, kill) = (
        at("trigger/stone-overrun").expect("the path performs the trigger"),
        at("kill").unwrap(),
    );
    assert!(trigger < kill, "{steps:#?}");
    assert!(
        steps[kill].get("unattended").is_none(),
        "a trigger the path performed before the fight is not left to the fight's bodies: {:#}",
        steps[kill]
    );
}

/// **Every body an `unattended` trigger's census may count is one the
/// die-retry trial can hold.** The harness holds still, from a trial's first
/// death to its end, every body of the `story_bodies` rows whose `waves` name
/// the fight's wave; the census of each trigger the kill step names must be
/// one of those rows, or the trial at that fight is red for want of a body to
/// hold. Perturbation: a census of a kind the guard is not names no
/// `unattended` and needs no row.
#[test]
fn the_census_of_every_unattended_trigger_is_a_story_body_of_the_fight() {
    for (tag, of, set) in [
        (
            "hold-zombie",
            serde_json::json!({"kind": "minecraft:zombie"}),
            "minecraft:zombie",
        ),
        (
            "hold-wave",
            serde_json::json!({"wave": "wave/guards"}),
            "wave/guards",
        ),
    ] {
        let dir = fixture_with_an_unattended_trigger(tag, of, |_| {});
        let campaign = parse_dir(&dir);
        let out = build(&campaign, &dir);
        let path = json(&out, "critical-path.json");
        let kill = path["steps"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["action"] == "kill")
            .cloned()
            .unwrap();
        let wave = kill["wave"].as_str().unwrap();
        assert_eq!(
            kill["unattended"],
            serde_json::json!(["trigger/stone-overrun"])
        );
        let rows: Vec<&serde_json::Value> = path["story_bodies"]["bodies"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| {
                r["waves"]
                    .as_array()
                    .is_some_and(|w| w.iter().any(|x| x == wave))
            })
            .collect();
        assert!(
            rows.iter().any(|r| r["of"] == set
                && r["reads"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|x| x.as_str().unwrap().contains("state/guards-at-the-stone"))),
            "{tag}: the census of `trigger/stone-overrun` is a row naming {wave}: {:#}",
            path["story_bodies"]
        );
    }
}
