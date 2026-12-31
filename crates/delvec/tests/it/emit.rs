//! In-process emission tests: every emitted command validates, and
//! `critical-path.json` matches its documented shape with its `/trigger`
//! commands backed by enabled trigger objectives.

use crate::common;

use std::collections::BTreeMap;

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildOutput};
use delvec::compiler::load::load_campaign_dir;
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::PrefabRegistry;
use delvewright_dsl::DSL_VERSION;
use delvewright_dsl::parse_campaign;

/// The i18n key inventory is derived from the stage docs (player-visible strings
/// only), and `localize` swaps exactly those strings — English-only campaigns have
/// no inventory beyond their strings, and authoring-context fields are excluded.
#[test]
fn l10n_inventory_and_localize() {
    let loaded = load_campaign_dir(&common::keep_trial_dir()).unwrap();
    let mut campaign = parse_campaign(&loaded.raw).expect("valid keep-trial parses");

    let inv = delvewright_dsl::l10n::inventory(&campaign);
    // Player-visible keys are present with their canonical English values.
    assert_eq!(
        inv.get("world.title").map(String::as_str),
        Some("Trial of the Keep")
    );
    assert_eq!(
        inv.get("npc.keeper.name").map(String::as_str),
        Some("The Keeper")
    );
    assert_eq!(
        inv.get("obj.trial.slay.title").map(String::as_str),
        Some("Clear the Guard")
    );
    assert!(inv.contains_key("wave.guards.mob.0.name"));
    // Authoring-context fields are NOT player-visible → never inventoried.
    assert!(!inv.keys().any(|k| k.contains("theme")
        || k.contains("premise")
        || k.contains("persona")
        || k.contains("archetype")));

    // Localize with the shipped zh-cn sidecar and confirm the swap.
    let doc: delvewright_dsl::L10nDoc =
        serde_json::from_slice(&loaded.l10n["zh-cn"]).expect("sidecar parses");
    delvewright_dsl::localize(&mut campaign, &doc.content);
    assert_eq!(campaign.world.content.title, "要塞的试炼");
    // Non-inventoried fields are untouched by localization (stay English/source).
    assert_eq!(campaign.world.content.theme, loaded_theme());
}

fn loaded_theme() -> &'static str {
    "A ruined keep on the moor, guarded by the restless dead."
}

fn build_hello_world() -> BuildOutput {
    let loaded = load_campaign_dir(&common::hello_world_dir()).unwrap();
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

fn text<'a>(out: &'a BuildOutput, path: &str) -> &'a str {
    std::str::from_utf8(out.get(path).unwrap_or_else(|| panic!("missing {path}"))).unwrap()
}

/// Build any campaign directory (generalizes `build_hello_world`).
fn build_campaign_dir(dir: &std::path::Path) -> BuildOutput {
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

/// gap 10 regression: NO emitted dialog carries an empty `actions` list. A
/// `minecraft:multi_action` with `"actions": []` is rejected by the 1.21.11 dialog
/// codec ("List must have contents") and aborts registry load at server boot — a
/// terminal (option-less) node must instead ship as `minecraft:notice`.
#[test]
fn no_emitted_dialog_has_empty_actions() {
    for dir in [
        common::hello_world_dir(),
        common::keep_crawl_dir(),
        common::keep_trial_dir(),
        common::keep_vertical_dir(),
    ] {
        let out = build_campaign_dir(&dir);
        for (path, bytes) in &out {
            let Some(rest) = path.strip_prefix("datapack/") else {
                continue;
            };
            if !(rest.contains("/dialog/") && rest.ends_with(".json")) {
                continue;
            }
            let v: serde_json::Value = serde_json::from_slice(bytes).unwrap();
            if let Some(actions) = v.get("actions") {
                assert!(
                    !actions.as_array().expect("actions is a list").is_empty(),
                    "dialog {path} has an empty `actions` list (server will not boot)"
                );
            }
        }
    }
}

/// gap 10: a dialogue node with empty options (schema: "empty closes the dialog")
/// is emitted as `minecraft:notice` — an implicit single close button — NOT a
/// `multi_action` with an empty `actions` list. Materializes a keep-trial variant
/// whose `dlg/lore` node is made terminal and asserts the emitted shape.
#[test]
fn terminal_dialogue_node_emits_notice() {
    let tmp = std::env::temp_dir().join(format!("dw-notice-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    common::materialize_from(&common::keep_trial_dir(), &serde_json::json!({}), &tmp);
    common::make_english_only(&tmp); // drop the zh-cn sidecar; build English-only

    // Make `dlg/lore` terminal: empty its options.
    let dpath = tmp.join("dialogue.json");
    let mut dlg: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&dpath).unwrap()).unwrap();
    let mut found = false;
    for tree in dlg["content"]["dialogues"].as_array_mut().unwrap() {
        for node in tree["nodes"].as_array_mut().unwrap() {
            if node["id"] == "dlg/lore" {
                node["options"] = serde_json::json!([]);
                found = true;
            }
        }
    }
    assert!(found, "dlg/lore node present in keep-trial");
    std::fs::write(&dpath, serde_json::to_string_pretty(&dlg).unwrap()).unwrap();

    let out = build_campaign_dir(&tmp);
    let key = "datapack/data/keep-trial/dialog/keeper_lore.json";
    let v: serde_json::Value =
        serde_json::from_slice(out.get(key).expect("keeper_lore dialog emitted")).unwrap();
    assert_eq!(
        v["type"], "minecraft:notice",
        "an option-less node ships as a notice"
    );
    assert!(
        v.get("actions").is_none(),
        "a notice carries no `actions` list"
    );
    // A node that still has options remains a multi_action (control case).
    let greet: serde_json::Value = serde_json::from_slice(
        out.get("datapack/data/keep-trial/dialog/keeper_greet__m1.json")
            .expect("keeper_greet dialog emitted"),
    )
    .unwrap();
    assert_eq!(greet["type"], "minecraft:multi_action");
    assert!(!greet["actions"].as_array().unwrap().is_empty());

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn every_emitted_command_validates() {
    let out = build_hello_world();
    let tree = CommandTree::v1_21_11();
    let errors = emit::validate_emitted(&out, &tree);
    assert!(
        errors.is_empty(),
        "emitted commands failed validation: {:#?}",
        errors
    );
}

#[test]
fn render_plan_shape_and_expect_vocabulary() {
    let out = build_hello_world();
    let rp: serde_json::Value =
        serde_json::from_slice(out.get("render-plan.json").unwrap()).unwrap();

    assert_eq!(rp["campaign_id"], "hello-world");
    assert!(rp["layout_aabb"]["min"].is_array());
    assert!(rp["layout_aabb"]["max"].is_array());
    let shots = rp["shots"].as_array().unwrap();
    assert!(!shots.is_empty(), "at least one shot");

    // Every shot carries a camera (pos/yaw/pitch) and a non-empty expect list.
    for s in shots {
        let cam = &s["camera"];
        assert_eq!(cam["pos"].as_array().unwrap().len(), 3);
        assert!(cam["yaw"].is_number());
        assert!(cam["pitch"].is_number());
        assert!(!s["expect"].as_array().unwrap().is_empty());
    }

    let kinds: Vec<&str> = shots.iter().map(|s| s["kind"].as_str().unwrap()).collect();
    // hello-world: a spawn, the keeper NPC, an interior, and the door gate.
    assert!(kinds.contains(&"spawn"), "spawn shot present: {kinds:?}");
    assert!(kinds.contains(&"npc"), "npc shot present: {kinds:?}");
    assert!(
        kinds.contains(&"interior"),
        "interior shot present: {kinds:?}"
    );
    assert!(kinds.contains(&"gate"), "gate shot present: {kinds:?}");

    // The NPC shot names the keeper in its expect checklist (localizable string).
    let npc = shots.iter().find(|s| s["kind"] == "npc").unwrap();
    let expect = npc["expect"].as_array().unwrap();
    assert!(
        expect
            .iter()
            .any(|e| e.as_str().unwrap().contains("faces the camera")),
        "npc expect names the NPC + facing: {expect:?}"
    );

    // The spawn shot is first (deterministic ordering).
    assert_eq!(shots[0]["kind"], "spawn");

    // Player-POV tier: first-person cameras along the walked critical path.
    let pov: Vec<&serde_json::Value> = shots.iter().filter(|s| s["kind"] == "pov").collect();
    assert!(
        !pov.is_empty(),
        "hello-world has a walked leg, so it emits player-POV shots: {kinds:?}"
    );
    for s in &pov {
        let cam = &s["camera"];
        // Eye is at 1.62 above the standing cell floor (feet cell Y + 1.62).
        let y = cam["pos"][1].as_f64().unwrap();
        let cell_y = s["standing_cell"][1].as_f64().unwrap();
        assert!(
            (y - (cell_y + 1.62)).abs() < 1e-6,
            "POV eye at cell_y+1.62: eye_y={y} cell_y={cell_y}"
        );
        // POV shots carry the first-person FOV and a leg/objective.
        assert_eq!(cam["fov"].as_f64().unwrap(), 70.0);
        assert!(s["leg"].is_number());
        assert!(s["objective"].is_string(), "POV names the served objective");
        // The first expect entry is the one-sentence first-person description.
        let line = s["expect"][0].as_str().unwrap();
        assert!(
            line.starts_with("First-person view"),
            "POV expect leads with the description: {line}"
        );
    }
    // POV shots sort after the overhead/orbit kinds (deterministic suffix).
    let first_pov = shots.iter().position(|s| s["kind"] == "pov").unwrap();
    assert!(
        shots[first_pov..].iter().all(|s| s["kind"] == "pov"),
        "POV shots form the trailing block"
    );
}

/// The plan states what the clear-eye proof (`DW0724`) examined, and what it had
/// to move.
///
/// A proof whose only output is a successful build is one nobody can tell apart
/// from a proof that ran over nothing, so `camera_eye_proof` is emitted whether
/// the verdict is a pass or not, and it counts *every* camera the plan holds —
/// not the one kind the proof used to be bound to.
#[test]
fn the_render_plan_states_what_the_clear_eye_proof_examined() {
    let out = build_hello_world();
    let rp: serde_json::Value =
        serde_json::from_slice(out.get("render-plan.json").unwrap()).unwrap();
    let shots = rp["shots"].as_array().unwrap();
    let proof = &rp["camera_eye_proof"];
    assert_eq!(
        proof["cameras"].as_u64().unwrap() as usize,
        shots.len(),
        "the proof binds to every shot in the plan, not to a subset: {proof}"
    );
    let pulled = proof["pulled_in"].as_u64().unwrap() as usize;
    // hello-world is a small room, so its NPC and gate stand-offs are inside the
    // wall: the count is a real reading, not a structural zero.
    let moved: Vec<&serde_json::Value> = shots
        .iter()
        .filter(|s| !s["camera"]["requested_pos"].is_null())
        .collect();
    let ids: Vec<&str> = moved.iter().map(|s| s["id"].as_str().unwrap()).collect();
    // The spawn camera stands outside the hall, so its sight line crosses the
    // hall's wall: a frame drawn from real geometry would show the wall, and
    // it is pulled in to the farthest point that sees the spawn (spec-0112
    // §7.4).
    assert_eq!(
        ids,
        ["spawn", "npc/keeper", "gate/keep/door/a"],
        "hello-world's two buried stand-offs and its walled-off spawn camera are pulled in: {proof}"
    );
    assert_eq!(
        moved.len(),
        pulled,
        "every pulled-in camera says so on its own shot"
    );
    for s in &moved {
        let cam = &s["camera"];
        assert_ne!(
            cam["pos"], cam["requested_pos"],
            "a camera that records a requested position actually moved off it"
        );
        assert!(
            cam["standoff"].as_str().unwrap().contains("pulled-in"),
            "the shot says why the stand-off was not honoured: {cam}"
        );
    }
    // A camera that stands where it asked to says nothing extra, so the plans of
    // campaigns with no buried stand-off do not grow keys.
    for s in shots
        .iter()
        .filter(|s| s["camera"]["requested_pos"].is_null())
    {
        assert!(s["camera"]["standoff"].is_null(), "quiet when unmoved: {s}");
    }
}

#[test]
fn critical_path_shape_and_commands() {
    let out = build_hello_world();
    let cp: serde_json::Value =
        serde_json::from_slice(out.get("critical-path.json").unwrap()).unwrap();

    assert_eq!(cp["version"], DSL_VERSION);
    assert_eq!(cp["campaign_id"], "hello-world");
    let steps = cp["steps"].as_array().unwrap();
    assert_eq!(steps.len(), 4);
    assert_eq!(steps[0]["action"], "select-class");
    assert_eq!(steps[1]["action"], "talk-to");
    // Format 23 (spec-0150 §5): the reach is a `perform` step of the verb.
    assert_eq!(steps[2]["action"], "perform");
    assert_eq!(
        steps[2]["of"],
        serde_json::json!({"verb": "reach", "id": "obj/exit"})
    );
    assert_eq!(steps[3]["action"], "assert-complete");
    // amended contract fields
    assert_eq!(steps[0]["command"], "/trigger dw.class set 1");
    assert_eq!(steps[1]["command"], "/trigger dw.dlg_keeper set 2");
    assert_eq!(steps[3]["scoreboard"]["objective"], "dw.campaign");
    assert_eq!(steps[3]["scoreboard"]["value"], 1);

    // Each interactive step's /trigger objective must be enabled every tick, so
    // both the dialog buttons and the bot's chat command work.
    //
    // `dw.class` is the ONE-SHOT exception: `class_apply_<c>` ends in a
    // teleport to the campaign entry, so a trigger left armed after a class is a
    // live warp back to the start of the delve. Its arming is therefore the same
    // every-tick guarantee, made conditional on not-yet-classed and per-player —
    // a strictly narrower enable, checked here at both ends (the tick drives it,
    // and `class_arm` is what actually enables it).
    let tick = text(&out, "datapack/data/hello-world/function/tick.mcfunction");
    for step in steps {
        if let Some(cmd) = step["command"].as_str() {
            // command form: "/trigger <objective> set <n>"
            let objective = cmd.split_whitespace().nth(1).unwrap();
            if objective == "dw.class" {
                assert!(
                    tick.contains("execute as @a run function hello-world:class_arm"),
                    "the class trigger's arming path is not driven every tick: {tick}"
                );
                let arm = text(
                    &out,
                    "datapack/data/hello-world/function/class_arm.mcfunction",
                );
                assert!(
                    arm.contains(
                        "execute unless score @s dw.classed matches 1 run scoreboard players \
                         enable @s dw.class"
                    ),
                    "an unclassed player's class trigger must still be armed every tick: {arm}"
                );
                continue;
            }
            assert!(
                tick.contains(&format!("scoreboard players enable @a {objective}")),
                "trigger objective {objective} is not enabled in tick"
            );
        }
    }

    // The completion objective exists but is NOT put on the sidebar: a raw
    // internal id (`dw.campaign`) must never surface to players. The bot
    // observes completion via the chat token, not the sidebar.
    let setup = text(&out, "datapack/data/hello-world/function/setup.mcfunction");
    assert!(setup.contains("scoreboard objectives add dw.campaign dummy"));
    assert!(
        !setup.contains("setdisplay sidebar"),
        "no raw-id sidebar display leaks to players: {setup}"
    );
    // Completion still sets the objective (chat-token marker + PackTest assert).
    // spec-0018: on the PARTY holder — the delve ends for everyone at once.
    let complete = text(
        &out,
        "datapack/data/hello-world/function/campaign_complete.mcfunction",
    );
    assert!(complete.contains("scoreboard players set #party dw.campaign 1"));
    // `@s` appears only as each member inside `execute as @a at @s`: the cue
    // plays at every member of the party, to that member.
    assert!(
        complete
            .lines()
            .filter(|l| l.contains("@s"))
            .all(|l| l.starts_with("execute as @a at @s run ")),
        "campaign completion addresses the party, never one player: {complete}"
    );
    assert!(complete.contains("[dw:complete hello-world campaign]"));
}

/// **The class trigger is one-shot per player**, sealed at the compiler.
///
/// `class_apply_<c>` ends in `teleport @s <campaign entry point>`, so a `tick`
/// that ran `enable @a dw.class` unconditionally forever would let anything that
/// can chat a command re-class mid-run and warp itself back to the start of
/// the delve. The seal is the vanilla trigger pattern — re-enable only what is
/// meant to be usable — and it is per-PLAYER, because classing is per-player: a
/// second player still on the class screen must keep an armed trigger while the
/// first is sealed.
#[test]
fn the_class_trigger_is_one_shot_and_the_seal_is_per_player() {
    let out = build_hello_world();
    let tick = text(&out, "datapack/data/hello-world/function/tick.mcfunction");

    // The unconditional party-wide enable is gone from the tick…
    assert!(
        !tick.contains("scoreboard players enable @a dw.class"),
        "the class trigger must never be re-armed party-wide and unconditionally: {tick}"
    );
    // …replaced by the arming path, driven every tick, as each player.
    assert!(
        tick.contains("execute as @a run function hello-world:class_arm"),
        "the arming path must run every tick: {tick}"
    );

    // The seal itself: enabled only for a player who has not classed, and read
    // off that player's OWN score (`@s`), never the party holder.
    let arm = text(
        &out,
        "datapack/data/hello-world/function/class_arm.mcfunction",
    );
    let armed: Vec<&str> = arm.lines().filter(|l| l.contains("enable")).collect();
    assert_eq!(armed.len(), 1, "one arming line, not a family: {arm}");
    assert_eq!(
        armed[0],
        "execute unless score @s dw.classed matches 1 run scoreboard players enable @s dw.class"
    );
    assert!(
        !arm.contains("#party"),
        "the seal is per-player: one player's class must not lock another's screen: {arm}"
    );

    // The state the seal reads is written by the apply, which also consumes the
    // trigger (`reset` clears the score AND re-locks it).
    let apply = text(
        &out,
        "datapack/data/hello-world/function/class_apply_wanderer.mcfunction",
    );
    assert!(
        apply.contains("scoreboard players reset @s dw.class"),
        "{apply}"
    );
    assert!(
        apply.contains("scoreboard players set @s dw.classed 1"),
        "{apply}"
    );

    // Second seal: a `dw.class` score arriving by any other route is inert, so
    // the dispatch cannot warp an already-classed player either.
    let dispatch = tick
        .lines()
        .find(|l| l.contains(":class_apply_"))
        .expect("the class dispatch is emitted");
    assert!(
        dispatch.contains("unless score @s dw.classed matches 1"),
        "the dispatch must not re-apply a class to a classed player: {dispatch}"
    );

    // And the claim is proved on a live server, not only in the emitted text.
    let seal = String::from_utf8(
        out.get("packtest-datapack/data/hello-world/test/class_trigger_once.mcfunction")
            .expect("the one-shot PackTest is emitted")
            .clone(),
    )
    .unwrap();
    assert!(
        seal.contains("assert score #cls_arm1 dw.sys matches 1"),
        "an unclassed player's trigger must still work — the seal is not a ban: {seal}"
    );
    assert!(
        seal.contains("assert score #cls_arm2 dw.sys matches 0"),
        "the second trigger must fail: {seal}"
    );
    assert!(
        seal.contains("assert score #cls_still dw.sys matches 1")
            && seal.contains("assert score #cls_x2 dw.sys matches"),
        "class and position must both be asserted stable: {seal}"
    );
}

/// The bot-completion oracle (AUDIT-P0). Two halves that must agree:
///   * `critical-path.json` names, on every objective-bearing step, the `obj/<id>`
///     that step must prove — and declares `format_version` so a pre-oracle path
///     (position-only, unverifiable) can never be run;
///   * the datapack broadcasts exactly one anchored marker line per objective, on
///     the objective's own completion, plus the `campaign` token at the end.
///
/// Pinned literally: this string IS the wire format the harness parses, so any
/// drift in it must break here rather than silently in a live run.
#[test]
fn completion_marker_channel_is_anchored_and_per_objective() {
    let out = build_hello_world();
    let cp: serde_json::Value =
        serde_json::from_slice(out.get("critical-path.json").unwrap()).unwrap();

    // The contract version is explicit and independent of the DSL version.
    // Enumerated, never restated: a literal here goes stale the moment the
    // ledger moves, and reads as a fact until someone checks it.
    assert_eq!(
        cp["format_version"],
        delvec::compiler::plan::CRITICAL_PATH_FORMAT_VERSION
    );
    assert_eq!(cp["version"], DSL_VERSION);

    let steps = cp["steps"].as_array().unwrap();
    // Every objective-bearing step names its objective; the framing steps do not.
    // Format 23 (spec-0150 §3): a collapsed step names its objective as
    // what it performs and as the completion it passes on.
    assert_eq!(steps[1]["objective"], "obj/talk");
    assert_eq!(steps[2]["of"]["id"], "obj/exit");
    assert_eq!(
        steps[2]["passes"],
        serde_json::json!([{"complete": "obj/exit"}])
    );
    assert!(
        steps[0]["objective"].is_null(),
        "select-class proves no objective"
    );
    assert!(
        steps[3]["objective"].is_null(),
        "assert-complete is proved by the campaign token, not an objective"
    );

    // Each named objective's completion function broadcasts exactly its own
    // anchored marker — campaign id included, whole line, no other objective's.
    for (obj, func) in [
        ("obj/talk", "complete_o_talk"),
        ("obj/exit", "complete_o_exit"),
    ] {
        let body = text(
            &out,
            &format!("datapack/data/hello-world/function/{func}.mcfunction"),
        );
        assert!(
            body.contains(&format!(
                r#"tellraw @a[tag=dw_harness] {{"color":"dark_gray","text":"[dw:complete hello-world {obj}]"}}"#
            )),
            "{func} must tell the harness the anchored marker for {obj}: {body}"
        );
        // The marker fires as the score flips, before any effect that could
        // teleport the player or complete the campaign.
        let marker_at = body.find("[dw:complete").expect("marker present");
        let score_at = body
            .find("scoreboard players set #party dw.o_")
            .expect("score set");
        assert!(
            score_at < marker_at,
            "marker follows its own score set: {body}"
        );
    }

    // The unanchored legacy token is gone: it was matchable as a substring of any
    // chat line, which is exactly what made a step passable without completing.
    let all: String = out
        .values()
        .filter_map(|v| String::from_utf8(v.clone()).ok())
        .collect();
    assert!(
        !all.contains("[Delvewright] complete"),
        "the unanchored completion token must not survive anywhere in the build"
    );
}

/// The compiler exports the DW0311-proven critical-path routes as a
/// deterministic validation artifact (`validation/critical-path-waypoints.json`) so
/// the harness can navigate the bot leg-by-leg. It is validation metadata, cleanly
/// separated from the shipped datapack (lives under `validation/`, not `datapack/`),
/// and each leg's `to` matches a `critical-path.json` step position so the harness
/// can key a leg by its destination.
#[test]
fn critical_path_waypoints_artifact_shape() {
    let out = build_hello_world();
    let wp: serde_json::Value = serde_json::from_slice(
        out.get("validation/critical-path-waypoints.json")
            .expect("waypoints artifact emitted (hello-world walks talk→exit)"),
    )
    .unwrap();

    assert_eq!(wp["version"], DSL_VERSION);
    assert_eq!(wp["campaign_id"], "hello-world");
    let legs = wp["legs"].as_array().expect("legs is an array");
    assert!(!legs.is_empty(), "hello-world has at least one walked leg");

    // The set of leg destinations is a subset of the critical-path step
    // positions and the stances a `perform` step's inputs stand in (format 23,
    // spec-0150 §3: the harness matches a leg by where it ends).
    let cp: serde_json::Value =
        serde_json::from_slice(out.get("critical-path.json").unwrap()).unwrap();
    let cell = |p: &serde_json::Value| -> Vec<i64> {
        p.as_array()
            .unwrap()
            .iter()
            .map(|n| n.as_i64().unwrap())
            .collect()
    };
    let step_positions: std::collections::BTreeSet<Vec<i64>> = cp["steps"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| {
            let own = s.get("pos").map(cell);
            let stands: Vec<Vec<i64>> = s["steps"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|i| i.get("stand").map(cell))
                .collect();
            own.into_iter().chain(stands)
        })
        .collect();
    for leg in legs {
        let to: Vec<i64> = leg["to"]
            .as_array()
            .expect("leg.to is an array")
            .iter()
            .map(|n| n.as_i64().unwrap())
            .collect();
        let end = cell(leg["waypoints"].as_array().unwrap().last().unwrap());
        assert!(
            step_positions.contains(&to) || step_positions.contains(&end),
            "leg destination {to:?} (ending at {end:?}) is not a critical-path step position \
             or stance"
        );
        let wps = leg["waypoints"].as_array().expect("waypoints is an array");
        assert!(!wps.is_empty(), "a walked leg has at least its endpoints");
        // The last waypoint is the leg's snapped goal near `to` (within snap radius).
        let last: Vec<i64> = wps
            .last()
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n.as_i64().unwrap())
            .collect();
        let d = (0..3).map(|i| (last[i] - to[i]).abs()).sum::<i64>();
        assert!(d <= 9, "final waypoint {last:?} far from leg target {to:?}");
    }

    // The artifact is NOT part of the shipped datapack (it is validation metadata).
    assert!(
        !out.keys().any(|p| p.starts_with("datapack/validation")),
        "waypoints artifact must not live inside the datapack"
    );

    // The spec-0016 §4 timed-gate keys are ADDITIVE. hello-world declares
    // no gate clock, so neither the gate table nor any per-leg mark appears and the
    // artifact carries neither key (ADR-0006).
    assert!(
        wp.get("timed_gates").is_none(),
        "no gate table for a campaign with no clock: {wp}"
    );
    for leg in legs {
        assert!(
            leg.get("timed_gates").is_none(),
            "no per-leg gate mark either: {leg}"
        );
    }
}

/// Regressions for bugs found during the live 1.21.11 load shakeout (M1).
#[test]
fn live_load_shakeout_fixes() {
    let out = build_hello_world();

    // 1. pack.mcmeta: 1.21.11 rejects a bare `pack_format` for formats >81 —
    //    it requires min_format/max_format. We emit both as [94, 1].
    let mcmeta: serde_json::Value =
        serde_json::from_slice(out.get("datapack/pack.mcmeta").unwrap()).unwrap();
    assert_eq!(mcmeta["pack"]["min_format"], serde_json::json!([94, 1]));
    assert_eq!(mcmeta["pack"]["max_format"], serde_json::json!([94, 1]));
    assert!(
        mcmeta["pack"].get("pack_format").is_none(),
        "bare pack_format must not be emitted (rejected on 1.21.11)"
    );

    // 2. The interaction advancement's `entity` condition must be the single
    //    sub-predicate object form; the loot-condition list form failed to load
    //    ("No key entity in MapLike").
    let adv: serde_json::Value = serde_json::from_slice(
        out.get("datapack/data/hello-world/advancement/keeper_interact.json")
            .unwrap(),
    )
    .unwrap();
    let entity = &adv["criteria"]["interact"]["conditions"]["entity"];
    assert!(
        entity.is_object(),
        "entity condition must be an object, not a list"
    );
    assert_eq!(entity["type"], "minecraft:interaction");

    // 3. Placement is verification-driven (2026-07-31): setup forceloads and
    //    defers placement to the steps the tick runs through `place_all`
    //    (freshly-forceloaded far chunks are not reliably loaded in-tick, so a
    //    same-function `place template` can silently no-op). A step moves on once
    //    its own sentinels verify; `setup_finish` runs after the last and owns everything that needs real blocks,
    //    including setworldspawn.
    let setup = text(&out, "datapack/data/hello-world/function/setup.mcfunction");
    assert!(
        setup.contains("forceload add"),
        "forceload emitted in setup"
    );
    assert!(
        !setup.contains("place template"),
        "placement must not run in setup (unverifiable in-tick)"
    );
    let place_all = text(
        &out,
        "datapack/data/hello-world/function/place_all.mcfunction",
    );
    assert_eq!(
        place_all
            .lines()
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>(),
        [
            "execute if score #place dw.sys matches 1 run function hello-world:place_verify",
            "execute if score #place dw.sys matches 0 run function hello-world:world_place",
        ],
        "one step a tick, the last first so a step that lands does not start the next"
    );
    let step = text(
        &out,
        "datapack/data/hello-world/function/world_place.mcfunction",
    );
    assert!(
        step.contains("place template") && step.contains("execute if block"),
        "a step places and reads its own templates back"
    );
    assert_eq!(
        step.lines().last(),
        Some(
            "execute if score #placeok dw.sys matches 1 run scoreboard players set #place dw.sys 1"
        ),
        "a step moves on only once every template of it landed"
    );
    let verify = text(
        &out,
        "datapack/data/hello-world/function/place_verify.mcfunction",
    );
    assert!(
        verify.contains("setup_finish"),
        "place_verify gates setup_finish"
    );
    let finish = text(
        &out,
        "datapack/data/hello-world/function/setup_finish.mcfunction",
    );
    assert!(finish.contains("setworldspawn "), "setworldspawn in finish");
    let tick = text(&out, "datapack/data/hello-world/function/tick.mcfunction");
    assert!(
        tick.contains("if score #placed dw.sys matches 0 run function hello-world:place_all"),
        "tick runs the placement until it has landed"
    );

    // 4. campaign_complete broadcasts the machine-readable completion marker the
    //    validation bot reads (mineflayer cannot read 1.21.11 scoreboard scores).
    let complete = text(
        &out,
        "datapack/data/hello-world/function/campaign_complete.mcfunction",
    );
    assert!(
        complete.contains("[dw:complete hello-world campaign]"),
        "completion marker must be broadcast for the bot"
    );
}

/// The generated PackTest suite registers at the path PackTest auto-discovers
/// (`data/<ns>/test/`, NOT under `function/`) and is a real test (directives +
/// `assert`) that drives the completion chain — verified live on Fabric +
/// PackTest 2.4.0.
#[test]
fn packtest_suite_is_a_real_test() {
    let out = build_hello_world();
    let test = text(
        &out,
        "packtest-datapack/data/hello-world/test/campaign.mcfunction",
    );
    assert!(test.contains("# @dummy"), "declares a dummy player");
    assert!(
        test.contains("function hello-world:setup"),
        "runs the real generated init"
    );
    // The baseline and the drive are hoisted into `pt_camp_drive` — one
    // mcfunction, called on the drive tick, so the writes stay atomic with the
    // drive while the template's own body stays down to the score it asserts.
    assert!(
        test.contains("function hello-world:pt_camp_drive"),
        "calls its own hoisted drive"
    );
    let drive = text(
        &out,
        "packtest-datapack/data/hello-world/function/pt_camp_drive.mcfunction",
    );
    assert!(
        drive.contains("run function hello-world:complete_o_talk"),
        "drives the talk objective completion"
    );
    assert!(
        drive.contains("run function hello-world:complete_o_exit"),
        "drives the reach objective completion"
    );
    assert!(
        test.contains("tag @p add dw_t_camp"),
        "pins its own dummy (batch model: one dummy per test, all coexisting)"
    );
    assert!(
        test.contains("assert score #party dw.campaign matches 1"),
        "asserts the campaign objective is set on the PARTY holder (spec-0018): the \
         pinned dummy DRIVES the chain, the party carries the result"
    );
    // PackTest scans `data/<ns>/test/` only, so nothing that is supposed to RUN
    // may hide under `function/`. The suite datapack may still carry mechanism
    // functions there (the scheduled-executor probe: a template hands it to the
    // vanilla scheduler, which is the whole point of that test) — so the rule is
    // reachability, not absence: every `function/` file must be named by some
    // template under `test/`. An orphan there is a test PackTest never runs.
    let templates: String = out
        .iter()
        .filter(|(p, _)| p.starts_with("packtest-datapack/") && p.contains("/test/"))
        .map(|(_, b)| String::from_utf8(b.clone()).unwrap())
        .collect();
    for path in out.keys() {
        if !path.starts_with("packtest-datapack/")
            || !path.contains("/function/")
            || !path.ends_with(".mcfunction")
        {
            continue;
        }
        let name = path
            .split_once("/function/")
            .unwrap()
            .1
            .trim_end_matches(".mcfunction");
        assert!(
            templates.contains(&format!("hello-world:{name}")),
            "packtest mechanism function `{path}` is not driven by any template — \
             PackTest scans /test/ and would never run it"
        );
    }
}

/// Environment sealing (spec-0002 "Environment sealing"): the bootstrap seals the
/// box garden with the exact 1.21.11 gamerule commands (verified live — 1.21.11
/// renamed the legacy camelCase rules to a snake_case registry) plus a fixed time
/// of day. `load` states the rules on every start, outside the `#init` guard, so
/// a world that already exists runs under them; the PackTest suite reads each
/// one back from the running server.
#[test]
fn environment_sealing_emitted() {
    let out = build_hello_world();
    let setup = text(&out, "datapack/data/hello-world/function/setup.mcfunction");
    let load = text(&out, "datapack/data/hello-world/function/load.mcfunction");
    let rules = text(
        &out,
        "datapack/data/hello-world/function/world_rules.mcfunction",
    );

    // Exact 1.21.11 forms — the old camelCase spellings are rejected live.
    let expected = [
        "gamerule spawn_mobs false",                          // was doMobSpawning
        "gamerule advance_time false",                        // was doDaylightCycle
        "gamerule advance_weather false",                     // was doWeatherCycle
        "gamerule fire_spread_radius_around_player 0",        // was doFireTick (now an int radius)
        "gamerule mob_griefing false",                        // was mobGriefing
        "gamerule respawn_radius 0",                          // was spawnRadius (spawn scatter off)
        "gamerule pvp false",                                 // was the property `pvp`
        "gamerule allow_entering_nether_using_portals false", // was `allow-nether`
    ];
    for cmd in expected {
        assert!(
            rules.lines().any(|l| l.trim() == cmd),
            "sealing command missing / wrong form: `{cmd}`\nworld_rules:\n{rules}"
        );
    }
    assert!(setup.lines().any(|l| l == "time set noon"), "{setup}");

    // Every start states the rules, and before a new world is set up.
    let at = |line: &str| {
        load.lines()
            .position(|l| l == line)
            .unwrap_or_else(|| panic!("`load` has no line `{line}`:\n{load}"))
    };
    assert!(
        at("function hello-world:world_rules")
            < at("execute unless score #init dw.sys matches 1 run function hello-world:setup")
    );

    // The PackTest suite reads back every rule stated, twice: as booted, and
    // after each was set to another value and the rules run again.
    let test = text(
        &out,
        "packtest-datapack/data/hello-world/test/world_rules_hold.mcfunction",
    );
    let stated: Vec<&str> = rules
        .lines()
        .filter_map(|l| l.strip_prefix("gamerule "))
        .collect();
    assert_eq!(stated.len(), 12, "{rules}");
    let again = test
        .find("function hello-world:world_rules")
        .expect("the test runs the rules again");
    for rule in stated {
        let (name, value) = rule.split_once(' ').unwrap();
        let n = match value {
            "true" => "1",
            "false" => "0",
            n => n,
        };
        let read = format!("run gamerule {name}\nassert score #rule_{name} dw.sys matches {n}\n");
        for half in [&test[..again], &test[again..]] {
            assert_eq!(half.matches(&read).count(), 1, "`{rule}` in:\n{test}");
        }
        assert!(!test.contains(&format!("\ngamerule {rule}\n")), "{rule}");
    }

    // The legacy camelCase identifiers must never be emitted (they don't parse on
    // 1.21.11) — guards against a regression to the pre-1.21.11 spelling.
    for legacy in [
        "doMobSpawning",
        "doDaylightCycle",
        "doWeatherCycle",
        "doFireTick",
        "mobGriefing",
        "spawnRadius",
    ] {
        assert!(
            !setup.contains(legacy) && !rules.contains(legacy),
            "legacy gamerule name `{legacy}` must not be emitted (rejected on 1.21.11)"
        );
    }

    // Every emitted sealing command still validates against the vendored 1.21.11
    // command tree (covered broadly by `every_emitted_command_validates`, asserted
    // here per-line for a precise failure).
    let tree = CommandTree::v1_21_11();
    for cmd in expected {
        assert!(
            tree.validate_line(cmd).is_ok(),
            "sealing command fails the 1.21.11 command-tree validator: `{cmd}`"
        );
    }
}

/// Datapack-owned FIRST-JOIN placement (singleplayer parity). The integrated
/// (singleplayer) server does not reliably honour the emitted level.dat spawn and
/// drops the first join at the superflat floor — inside stone. No rung of the
/// validation ladder runs an integrated server, so this is asserted statically:
/// the tick function must drive a once-per-player `join_place`, and `join_place`
/// must teleport to the campaign entry point (the same cell `class_apply_*` uses)
/// and then mark the player, so a relog never re-teleports.
#[test]
fn first_join_placement_emitted() {
    let out = build_hello_world();
    let tick = text(&out, "datapack/data/hello-world/function/tick.mcfunction");
    let join = text(
        &out,
        "datapack/data/hello-world/function/join_place.mcfunction",
    );

    // Driver: gated on placement being verified (so the teleport lands on real
    // geometry) and on the absence of the per-player tag (so it fires once).
    let driver = "execute if score #placed dw.sys matches 1 as @a[tag=!dw_joined] \
                  run function hello-world:join_place";
    assert!(
        tick.lines().any(|l| l.trim() == driver),
        "tick must drive first-join placement: `{driver}`\ntick:\n{tick}"
    );

    // Whoever joins while the world is still being written waits out of its way.
    let waits = "execute unless score #placed dw.sys matches 1 \
                 as @a[tag=!dw_joined,gamemode=!spectator] run function hello-world:join_wait";
    assert!(tick.lines().any(|l| l.trim() == waits), "{waits}\n{tick}");
    let wait = text(
        &out,
        "datapack/data/hello-world/function/join_wait.mcfunction",
    );
    assert!(wait.starts_with("gamemode spectator @s\n"), "{wait}");
    assert!(
        join.starts_with("gamemode adventure @s[gamemode=spectator]\n"),
        "the mode is given back: {join}"
    );

    // The teleport target is the campaign entry point — identical to the cell the
    // class-apply handler teleports to.
    let tp = join
        .lines()
        .find(|l| l.starts_with("teleport @s "))
        .expect("join_place teleports the player");
    let class_apply_path = out
        .keys()
        .find(|p| p.contains("/function/class_apply_"))
        .expect("a class-apply handler is emitted")
        .clone();
    let class_apply = text(&out, &class_apply_path);
    assert!(
        class_apply.lines().any(|l| l.trim() == tp),
        "first-join placement must use the campaign entry point (`{tp}`)\n\
         {class_apply_path}:\n{class_apply}"
    );
    assert!(
        join.lines().any(|l| l.trim() == "tag @s add dw_joined"),
        "join_place must mark the player so a relog never re-teleports\n{join}"
    );

    // Both lines are real 1.21.11 commands.
    let tree = CommandTree::v1_21_11();
    for line in join.lines().filter(|l| !l.trim().is_empty()) {
        assert!(
            tree.validate_line(line).is_ok(),
            "join_place line fails the 1.21.11 command-tree validator: `{line}`"
        );
    }
}

/// The compiler-generated PackTest suite includes a sealed-state test that asserts
/// the one sealing value with a vanilla read-back path: the pinned time of day.
#[test]
fn packtest_sealed_state_test_emitted() {
    let out = build_hello_world();
    let test = text(
        &out,
        "packtest-datapack/data/hello-world/test/sealed_state.mcfunction",
    );
    assert!(test.contains("# @dummy"), "declares a dummy player");
    assert!(
        test.contains("function hello-world:setup"),
        "runs the real generated bootstrap (which applies sealing)"
    );
    assert!(
        test.contains("run time query daytime"),
        "queries the world time"
    );
    assert!(
        test.contains("assert score #sealtime_sealed dw.sys matches 6000"),
        "asserts time is noon (daytime 6000) via the test-unique holder"
    );
}

/// The creator overlay (spec-0006 M2) is a self-contained `creator-datapack/`
/// subtree: a `dw.note` trigger + a per-tick stamp handler that macro-emits one
/// machine-readable `[DelveNote]` line, plus a `layout.json` for the harvester. Its
/// `.mcfunction`s are plain vanilla (validated by `every_emitted_command_validates`)
/// and its bytes ride the determinism gate (`build_is_byte_identical_across_runs`).
#[test]
fn creator_overlay_emitted() {
    let out = build_hello_world();

    // pack.mcmeta uses the same [94,1] format contract.
    let mcmeta: serde_json::Value =
        serde_json::from_slice(out.get("creator-datapack/pack.mcmeta").unwrap()).unwrap();
    assert_eq!(mcmeta["pack"]["min_format"], serde_json::json!([94, 1]));

    // load/tick tags add the overlay functions (they MERGE with the main datapack's
    // same-named tags at load time).
    let load: serde_json::Value = serde_json::from_slice(
        out.get("creator-datapack/data/minecraft/tags/function/load.json")
            .unwrap(),
    )
    .unwrap();
    assert_eq!(load["values"][0], "hello-world:creator/init");
    let tick: serde_json::Value = serde_json::from_slice(
        out.get("creator-datapack/data/minecraft/tags/function/tick.json")
            .unwrap(),
    )
    .unwrap();
    assert_eq!(tick["values"][0], "hello-world:creator/tick");

    // The trigger is registered and armed every tick, then dispatched on fire.
    let init = text(
        &out,
        "creator-datapack/data/hello-world/function/creator/init.mcfunction",
    );
    assert!(init.contains("scoreboard objectives add dw.note trigger"));
    let tickf = text(
        &out,
        "creator-datapack/data/hello-world/function/creator/tick.mcfunction",
    );
    assert!(tickf.contains("scoreboard players enable @a dw.note"));
    assert!(tickf.contains("scores={dw.note=1..}"));
    assert!(tickf.contains("run function hello-world:creator/stamp"));

    // The stamp reads the player position off entity NBT (macro source) and
    // invokes the emit macro `with storage`.
    let stamp = text(
        &out,
        "creator-datapack/data/hello-world/function/creator/stamp.mcfunction",
    );
    assert!(stamp.contains("run data get entity @s Pos[0]"));
    assert!(stamp.contains("data modify storage hello-world:note area set value \"area/keep\""));
    assert!(stamp.contains("if entity @s[tag=dw_npc_keeper]"));
    assert!(stamp.contains("run scoreboard players get #party dw.o_talk"));
    assert!(stamp.contains("function hello-world:creator/emit with storage hello-world:note"));

    // The emit line is a single `say` macro (server-log-reachable, unlike a
    // tellraw system message) carrying the spec's `[DelveNote]` fields, with real
    // DSL objective ids baked in and live values macro-substituted.
    let emit = text(
        &out,
        "creator-datapack/data/hello-world/function/creator/emit.mcfunction",
    );
    let emit = emit.trim();
    assert!(emit.starts_with("$say [DelveNote] "), "emit line: {emit}");
    assert!(emit.contains("pos=[$(x),$(y),$(z)]"));
    assert!(emit.contains("area=$(area)"));
    assert!(emit.contains("obj/talk:$(o_talk)"));
    assert!(emit.contains("obj/exit:$(o_exit)"));
    assert!(emit.contains("nearest_npc=$(npc)"));

    // layout.json is the harvester's only campaign input: area→prefab and
    // objective→quest.
    let layout: serde_json::Value =
        serde_json::from_slice(out.get("creator-datapack/layout.json").unwrap()).unwrap();
    assert_eq!(layout["campaign_id"], "hello-world");
    assert_eq!(layout["areas"][0]["id"], "area/keep");
    assert_eq!(layout["areas"][0]["prefab"], "prefab/hello-room");
    assert_eq!(layout["objectives"][0]["id"], "obj/talk");
    assert_eq!(layout["objectives"][0]["quest"], "quest/open-the-door");
}

/// The overlay is playtest-only and must never enter the shipped delve datapack:
/// the two subtrees are strictly separate, and no `dw.note`/creator machinery
/// leaks into `datapack/` (the CI image-exclusion check is the runtime backstop).
#[test]
fn creator_overlay_absent_from_shipped_datapack() {
    let out = build_hello_world();
    for (path, bytes) in &out {
        if path.starts_with("datapack/") {
            let body = std::str::from_utf8(bytes).unwrap_or("");
            assert!(
                !path.contains("creator")
                    && !body.contains("dw.note")
                    && !body.contains("DelveNote"),
                "creator overlay leaked into shipped datapack at {path}"
            );
        }
    }
}

#[test]
fn dialog_buttons_run_the_trigger_commands() {
    let out = build_hello_world();
    // The keeper greeting dialog's "open the door" button runs the same command
    // the critical path records (set 2).
    let dlg: serde_json::Value = serde_json::from_slice(
        out.get("datapack/data/hello-world/dialog/keeper_greeting__m1.json")
            .unwrap(),
    )
    .unwrap();
    let actions = dlg["actions"].as_array().unwrap();
    let commands: Vec<&str> = actions
        .iter()
        .map(|a| a["action"]["command"].as_str().unwrap())
        .collect();
    assert!(commands.contains(&"/trigger dw.dlg_keeper set 2"));
    for a in actions {
        assert_eq!(a["action"]["type"], "minecraft:run_command");
    }
}

/// The gravity-despawn diagnostic (DW0313) fires at build time for a
/// prefab whose gravity floor is unsupported over the void, and passes once a
/// non-falling substrate is added — exercised against a real plan (real piece
/// AABBs for attribution) with synthetic structure bytes.
mod gravity_despawn {
    use super::*;
    use std::collections::HashMap;
    use std::io::Write;

    /// Gzip-framed structure NBT from `(local pos, block id)` cells.
    fn structure_nbt(cells: &[([i32; 3], &str)]) -> Vec<u8> {
        use fastnbt::Value;
        let mut names: Vec<String> = Vec::new();
        let mut blocks: Vec<Value> = Vec::new();
        for (p, n) in cells {
            let state = names.iter().position(|x| x == n).unwrap_or_else(|| {
                names.push((*n).to_string());
                names.len() - 1
            });
            let mut b = HashMap::new();
            b.insert(
                "pos".to_string(),
                Value::List(p.iter().map(|v| Value::Int(*v)).collect()),
            );
            b.insert("state".to_string(), Value::Int(state as i32));
            blocks.push(Value::Compound(b));
        }
        let palette = Value::List(
            names
                .iter()
                .map(|n| {
                    let mut c = HashMap::new();
                    c.insert("Name".to_string(), Value::String(n.clone()));
                    Value::Compound(c)
                })
                .collect(),
        );
        let mut root = HashMap::new();
        root.insert("palette".to_string(), palette);
        root.insert("blocks".to_string(), Value::List(blocks));
        let raw = fastnbt::to_bytes(&Value::Compound(root)).unwrap();
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(&raw).unwrap();
        enc.finish().unwrap()
    }

    #[test]
    fn unsupported_sand_floor_is_dw0313_and_substrate_passes() {
        let loaded = load_campaign_dir(&common::hello_world_dir()).unwrap();
        let campaign = parse_campaign(&loaded.raw).unwrap();
        let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
        let plan = Plan::build(&campaign, &prefabs).unwrap();

        // Unsupported: one sand cell at each piece's local origin → over void.
        let mut bad: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        // Supported: a stone substrate under the sand surface → nothing despawns.
        let mut good: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        for area in &plan.areas {
            for t in area.pieces.iter().flat_map(|p| &p.templates) {
                bad.entry(t.structure_file.clone())
                    .or_insert_with(|| structure_nbt(&[([0, 0, 0], "minecraft:sand")]));
                good.entry(t.structure_file.clone()).or_insert_with(|| {
                    structure_nbt(&[
                        ([0, 0, 0], "minecraft:stone"),
                        ([0, 1, 0], "minecraft:sand"),
                    ])
                });
            }
        }

        assert_eq!(
            delvec::compiler::assembled::DW_GRAVITY_DESPAWN,
            "DW0313",
            "the gravity-despawn diagnostic's code is part of its contract"
        );
        let msg = delvec::compiler::assembled::gravity_despawn_error(&plan, &bad)
            .expect("an unsupported sand floor must raise the gravity-despawn error");
        assert!(msg.contains("despawn") && msg.contains("substrate"));
        assert!(msg.contains("Do NOT swap the floor palette"));

        assert!(
            delvec::compiler::assembled::gravity_despawn_error(&plan, &good).is_none(),
            "a substrate-supported sand floor must pass"
        );
    }
}

/// Singleplayer pause-freeze parity: a dialogue handler must RE-ARM the trigger it
/// consumes, in the same function. `scoreboard players reset` re-locks a trigger;
/// the per-tick `scoreboard players enable @a` cannot close the window, because the
/// handler's last act is to show the next dialog node and the integrated
/// (singleplayer) server freezes ticking while a screen is open — the player's next
/// click is then executed before the tick ever runs again and vanilla rejects it.
/// A dedicated server never pauses, so the validation ladder cannot see this.
#[test]
fn dialogue_handler_rearms_its_own_trigger() {
    let out = build_hello_world();
    let handlers: Vec<String> = out
        .keys()
        .filter(|p| p.contains("/function/dlg_"))
        .cloned()
        .collect();
    assert!(!handlers.is_empty(), "hello-world emits dialogue handlers");

    for path in &handlers {
        let body = text(&out, path);
        let lines: Vec<&str> = body.lines().map(str::trim).collect();
        let reset = lines
            .iter()
            .position(|l| l.starts_with("scoreboard players reset @s dw.dlg_"))
            .unwrap_or_else(|| panic!("{path} must consume its trigger:\n{body}"));
        let obj = lines[reset]
            .rsplit(' ')
            .next()
            .expect("reset names an objective");
        // Immediately after the reset — before any `return fail` gate can
        // short-circuit the rest of the handler, and before any `dialog show`.
        assert_eq!(
            lines.get(reset + 1).copied(),
            Some(format!("scoreboard players enable @s {obj}").as_str()),
            "{path} must re-arm `{obj}` immediately after resetting it:\n{body}"
        );
    }

    // Belt-and-braces: the per-tick re-enable is still there.
    let tick = text(&out, "datapack/data/hello-world/function/tick.mcfunction");
    assert!(
        tick.lines()
            .any(|l| l.trim().starts_with("scoreboard players enable @a dw.dlg_")),
        "the per-tick re-enable stays as belt-and-braces:\n{tick}"
    );

    // The emitted PackTest drives the real freeze scenario: use the trigger, run
    // the handler, use it again — with the tick function never running.
    let pt = text(
        &out,
        "packtest-datapack/data/hello-world/test/dialogue_trigger_rearm.mcfunction",
    );
    assert!(
        !pt.contains("hello-world:tick"),
        "the re-arm PackTest must NOT run the tick function (that is the freeze):\n{pt}"
    );
    assert_eq!(
        pt.lines()
            .filter(|l| l
                .trim()
                .starts_with("execute as @a[tag=dw_t_rearm,limit=1] run trigger "))
            .count(),
        2,
        "the re-arm PackTest uses the trigger twice, on its pinned dummy:\n{pt}"
    );
    assert_eq!(
        pt.lines()
            .filter(|l| l
                .trim()
                .starts_with("assert score @a[tag=dw_t_rearm,limit=1] "))
            .count(),
        2,
        "both uses are asserted on the pinned dummy:\n{pt}"
    );
}

// ---------------------------------------------------------------------------
// spec-0073: a fight shows its health
// ---------------------------------------------------------------------------

/// The emission half of spec-0073, read off whole real builds of the
/// `souls-bonfire` fixture (the one fixture with a bonfire, so the re-seat
/// capture sites exist) with the bar surface declared in-test.
mod health_bar {
    use std::collections::BTreeMap;

    use delvec::compiler::commands::CommandTree;
    use delvec::compiler::emit::{self, BuildOutput};
    use delvec::compiler::healthbar;
    use delvec::compiler::load::load_campaign_dir;
    use delvec::compiler::plan::Plan;
    use delvec::compiler::registry::{FullEntityRegistry, FullItemRegistry, PrefabRegistry};
    use delvewright_dsl::{Campaign, parse_campaign, validate_campaign_with};
    use serde_json::json;

    use super::common;

    const NS: &str = "souls-bonfire";

    fn fixture_dir() -> std::path::PathBuf {
        common::compiler_fixtures_dir().join(NS)
    }

    /// The fixture, with `wave/guards` cut to ONE named body and the given bar
    /// on it, plus the barrow-warden actor (staged, and unleashed when
    /// `unleash`) carrying `actor_bar`. `vulnerable` marks the actor damageable.
    fn campaign(
        wave_bar: Option<serde_json::Value>,
        actor_bar: Option<serde_json::Value>,
        unleash: bool,
        vulnerable: bool,
    ) -> Campaign {
        let loaded = load_campaign_dir(&fixture_dir()).unwrap();
        let mut c = parse_campaign(&loaded.raw).expect("souls-bonfire parses");
        for w in &mut c.quests.content.waves {
            if w.id.as_str() == "wave/guards" {
                // One body under the bar, and a name tag on it: a name marks a
                // single body, never the fixture's unnamed pair.
                w.mobs[0].count = 1.into();
                w.mobs[0].name = Some("Keep Guard".to_string());
                w.health_bar = wave_bar
                    .clone()
                    .map(|b| serde_json::from_value(b).expect("bar parses"));
            }
        }
        let mut a = json!({
            "id": "actor/barrow-warden",
            "entity": "minecraft:wither_skeleton",
            "name": "The Barrow Warden",
            "anchor": "anchor/wave",
            "facing": "north",
        });
        if vulnerable {
            a["vulnerable"] = json!(true);
        } else {
            // An inert monster-kind body in reach owes its lines (`DW1055`).
            a["answers"] = json!({ "struck": "It does not stir.", "touched": "Cold, and still." });
        }
        if let Some(b) = actor_bar {
            a["health_bar"] = b;
        }
        c.quests
            .content
            .actors
            .push(serde_json::from_value(a).expect("actor parses"));
        let trigger = c
            .quests
            .content
            .triggers
            .iter_mut()
            .find(|t| t.id.as_str() == "trigger/gate-ward")
            .expect("the fixture's strike trigger");
        trigger.effects.push(
            serde_json::from_value(json!({"type": "spawn-actor", "actor": "actor/barrow-warden"}))
                .unwrap(),
        );
        if unleash {
            trigger.effects.push(
                serde_json::from_value(
                    json!({"type": "unleash-actor", "actor": "actor/barrow-warden"}),
                )
                .unwrap(),
            );
        }
        c
    }

    /// Validate (the DSL tier and the compiler's DW0911), plan and emit.
    /// `emit::build` holds every emitted line to the pinned command tree, so a
    /// clean build is itself the proof that every bar line is a command the
    /// server parses.
    fn build(c: &Campaign) -> BuildOutput {
        let loaded = load_campaign_dir(&fixture_dir()).unwrap();
        let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
        let tree = CommandTree::v1_21_11();
        let mut diags = validate_campaign_with(
            c,
            &FullItemRegistry::v1_21_11(),
            &prefabs,
            &FullEntityRegistry::v1_21_11(),
        );
        diags.extend(healthbar::check_vocabulary(c, &tree));
        assert!(
            diags
                .iter()
                .all(|d| d.severity() == delvewright_dsl::Severity::Warning),
            "the fixture must validate clean: {diags:#?}"
        );
        // The default (all-languages) build tags every player-visible string
        // with its l10n key before planning, exactly as `delvec build` does, so
        // a title lowers to `{"translate", "fallback"}`.
        let mut c = c.clone();
        delvewright_dsl::tag_translatables(&mut c);
        let c = &c;
        let plan = Plan::build(c, &prefabs).expect("plan builds");
        let mut structures: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        for area in &plan.areas {
            for piece in &area.pieces {
                for t in &piece.templates {
                    let bytes =
                        std::fs::read(common::prefabs_dir().join(&t.structure_file)).unwrap();
                    structures.insert(t.structure_file.clone(), bytes);
                }
            }
        }
        let mut skins: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        for npc in &c.npcs.content.npcs {
            if let Some(skin) = &npc.skin {
                let png = std::fs::read(
                    fixture_dir()
                        .join("skins")
                        .join(format!("{}.png", skin.texture_id)),
                )
                .expect("skin png present");
                skins.insert(skin.texture_id.clone(), png);
            }
        }
        emit::build(
            &plan,
            &loaded.inputs,
            &structures,
            &tree,
            &prefabs,
            None,
            &skins,
        )
        .expect("every emitted command validates")
    }

    fn text(out: &BuildOutput, path: &str) -> String {
        String::from_utf8(
            out.get(path)
                .unwrap_or_else(|| panic!("{path} emitted"))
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

    fn has_func(out: &BuildOutput, name: &str) -> bool {
        out.contains_key(&format!("datapack/data/{NS}/function/{name}.mcfunction"))
    }

    /// One bar on a `count: 1` wave: the world-init lines, the tick line, the
    /// refresh and its accumulation, and the capture inside `spawn_<wave>`.
    /// The derived title is the mob's own name under the name's own key.
    #[test]
    fn a_bar_on_a_one_body_wave_emits_init_tick_refresh_and_capture() {
        let out = build(&campaign(Some(json!({"range": 12})), None, true, false));
        let id = format!("{NS}:hb_wave_guards");
        let setup = func(&out, "setup");
        for want in [
            format!("bossbar remove {id}"),
            format!(
                "bossbar add {id} {{\"fallback\":\"Keep Guard\",\"translate\":\"delve.{NS}.wave.guards.mob.0.name\"}}"
            ),
            format!("bossbar set {id} players"),
            "scoreboard players set #hbm_wave_guards dw.sys 0".to_string(),
        ] {
            assert!(
                setup.lines().any(|l| l == want),
                "setup lacks `{want}`:\n{setup}"
            );
        }
        assert!(
            !setup.contains(&format!("bossbar set {id} color"))
                && !setup.contains(&format!("bossbar set {id} style")),
            "no colour or style declared → no line; the game's default stands:\n{setup}"
        );
        let tick = func(&out, "tick");
        assert!(
            tick.lines()
                .any(|l| l == format!("function {NS}:hb_wave_guards")),
            "{tick}"
        );
        let refresh = func(&out, "hb_wave_guards");
        let live = "tag=dw_wave_guards,nbt=!{Health:0.0f}";
        for want in [
            format!(
                "execute unless entity @e[{live},limit=1] run return run bossbar set {id} visible false"
            ),
            format!("execute as @e[{live}] run function {NS}:hb_acc_wave_guards"),
            format!(
                "execute store result bossbar {id} value run scoreboard players get #hbv_wave_guards dw.sys"
            ),
            format!(
                "execute as @e[{live}] at @s run tag @a[distance=..12,tag=!dw_cutscene,nbt=!{{Health:0.0f}}] add dw_hb_wave_guards"
            ),
            format!("bossbar set {id} players @a[tag=dw_hb_wave_guards]"),
            format!("bossbar set {id} visible true"),
        ] {
            assert!(
                refresh.lines().any(|l| l == want),
                "refresh lacks `{want}`:\n{refresh}"
            );
        }
        assert!(func(&out, "hb_acc_wave_guards").contains("data get entity @s Health 1"));
        assert!(
            func(&out, "hb_macc_wave_guards").contains("attribute @s minecraft:max_health get 1")
        );
        let spawn = func(&out, "spawn_guards");
        assert_eq!(
            spawn.lines().last(),
            Some(format!("function {NS}:hb_max_wave_guards").as_str()),
            "the capture runs after every body the spawn summons:\n{spawn}"
        );
    }

    /// A bar on an unleashed actor reads the twin only (`tag=!dw_pup_<id>`), and
    /// every function that summons the actor's bodies captures its max:
    /// `spawn_actor_<id>`, `unleash_<id>` and — with a bonfire — the re-seat's
    /// `actor_restand_<id>`.
    #[test]
    fn a_bar_on_an_unleashed_actor_narrows_to_the_twin_and_captures_everywhere() {
        let out = build(&campaign(None, Some(json!({"range": 16})), true, false));
        let refresh = func(&out, "hb_actor_barrow_warden");
        // The warden declares `answers` (spec-0119), so its puppet wears an
        // answer box beside it: the bar excludes the box as it excludes the
        // puppet, and reads the twin alone.
        assert!(
            refresh.contains(
                "tag=dw_actor_barrow_warden,tag=!dw_pup_barrow_warden,tag=!dw_abody_barrow_warden,nbt=!{Health:0.0f}"
            ),
            "{refresh}"
        );
        let capture = format!("function {NS}:hb_max_actor_barrow_warden");
        for f in [
            "spawn_actor_barrow_warden",
            "unleash_barrow_warden",
            "actor_restand_barrow_warden",
        ] {
            let body = func(&out, f);
            assert_eq!(
                body.lines().last(),
                Some(capture.as_str()),
                "`{f}` ends with the capture:\n{body}"
            );
        }
    }

    /// A `vulnerable` actor nothing unleashes is a damageable puppet: the bar
    /// reads the puppet itself, so no `tag=!dw_pup_` narrowing is emitted.
    #[test]
    fn a_vulnerable_actor_nothing_unleashes_is_read_without_narrowing() {
        let out = build(&campaign(None, Some(json!({"range": 16})), false, true));
        let refresh = func(&out, "hb_actor_barrow_warden");
        assert!(refresh.contains("tag=dw_actor_barrow_warden,nbt=!{Health:0.0f}"));
        assert!(!refresh.contains("dw_pup_"), "{refresh}");
        assert!(
            func(&out, "spawn_actor_barrow_warden")
                .contains("function souls-bonfire:hb_max_actor_barrow_warden")
        );
    }

    /// Two fights, two bars: two ids, two refreshes, and the generated suite's
    /// several-bars template counts both.
    #[test]
    fn two_fights_emit_two_ids() {
        let out = build(&campaign(
            Some(json!({"range": 12, "style": "notched_10"})),
            Some(json!({"range": 16, "color": "purple"})),
            true,
            false,
        ));
        let setup = func(&out, "setup");
        let adds: Vec<&str> = setup
            .lines()
            .filter(|l| l.starts_with("bossbar add "))
            .collect();
        assert_eq!(adds.len(), 2, "{setup}");
        assert!(adds[0].starts_with(&format!("bossbar add {NS}:hb_wave_guards ")));
        assert!(adds[1].starts_with(&format!("bossbar add {NS}:hb_actor_barrow_warden ")));
        assert!(setup.contains(&format!("bossbar set {NS}:hb_wave_guards style notched_10")));
        assert!(setup.contains(&format!(
            "bossbar set {NS}:hb_actor_barrow_warden color purple"
        )));
        assert!(has_func(&out, "hb_wave_guards") && has_func(&out, "hb_actor_barrow_warden"));
        let several = text(
            &out,
            &format!("packtest-datapack/data/{NS}/test/health_bar_several.mcfunction"),
        );
        assert!(
            several.contains("assert score #n_hbl dw.sys matches 2"),
            "{several}"
        );
        // One template per bar, each driving its own refresh.
        for key in ["wave_guards", "actor_barrow_warden"] {
            let t = text(
                &out,
                &format!("packtest-datapack/data/{NS}/test/health_bar_{key}.mcfunction"),
            );
            assert!(t.contains(&format!("function {NS}:hb_{key}")), "{t}");
            assert!(t.contains(&format!("function {NS}:bonfire_rest_0")), "{t}");
        }
        // The wave's bodies declare `max_health` 12, so its template asserts the
        // literal rather than asking the server.
        let wave_t = text(
            &out,
            &format!("packtest-datapack/data/{NS}/test/health_bar_wave_guards.mcfunction"),
        );
        assert!(
            wave_t.contains("assert score #m_hb0 dw.sys matches 12"),
            "{wave_t}"
        );
        let actor_t = text(
            &out,
            &format!("packtest-datapack/data/{NS}/test/health_bar_actor_barrow_warden.mcfunction"),
        );
        assert!(actor_t.contains("max_health base get 1"), "{actor_t}");
    }

    /// Perturbation: a declared number reaches the byte it names. Moving
    /// `range` moves the audience's `distance`; removing `color` removes the
    /// `set color` line.
    #[test]
    fn range_and_color_reach_the_bytes_they_name() {
        let a = build(&campaign(
            Some(json!({"range": 12, "color": "red"})),
            None,
            true,
            false,
        ));
        let b = build(&campaign(Some(json!({"range": 20})), None, true, false));
        assert!(func(&a, "hb_wave_guards").contains("distance=..12,"));
        assert!(func(&b, "hb_wave_guards").contains("distance=..20,"));
        assert!(!func(&b, "hb_wave_guards").contains("distance=..12,"));
        assert!(func(&a, "setup").contains(&format!("bossbar set {NS}:hb_wave_guards color red")));
        assert!(!func(&b, "setup").contains("color"));
    }

    /// ADR-0006: two builds of the same bar-carrying campaign are byte-equal.
    #[test]
    fn a_bar_carrying_build_is_deterministic() {
        let c = campaign(
            Some(json!({"range": 12})),
            Some(json!({"range": 16, "color": "red"})),
            true,
            false,
        );
        assert_eq!(build(&c), build(&c));
    }

    /// A campaign that declares no bar emits no bar byte — no `bossbar`, no
    /// `hb_` function, no capture, no template.
    #[test]
    fn no_bar_no_bytes() {
        let out = build(&campaign(None, None, true, false));
        for (path, bytes) in &out {
            assert!(
                !path.contains("hb_") && !path.contains("health_bar"),
                "{path}"
            );
            if path.ends_with(".mcfunction") {
                let s = std::str::from_utf8(bytes).unwrap();
                assert!(
                    !s.contains("bossbar") && !s.contains(":hb_"),
                    "{path}:\n{s}"
                );
            }
        }
    }

    /// `DW0911`: a colour or style the pinned game does not draw. The message
    /// lists the literals the tree lists — read from the tree, never a copy.
    #[test]
    fn dw0911_a_colour_or_style_the_pinned_game_does_not_draw() {
        let tree = CommandTree::v1_21_11();
        let c = campaign(
            Some(json!({"range": 12, "color": "crimson", "style": "notched_7"})),
            None,
            true,
            false,
        );
        let d = healthbar::check_vocabulary(&c, &tree);
        assert_eq!(d.len(), 2, "{d:#?}");
        assert!(d.iter().all(|x| x.code == "DW0911"));
        assert_eq!(d[0].path, "/content/waves/0/health_bar/color");
        assert!(d[0].message.contains("`crimson`"), "{}", d[0].message);
        assert!(
            d[0].message
                .contains("blue, green, pink, purple, red, white, yellow"),
            "{}",
            d[0].message
        );
        assert_eq!(d[1].path, "/content/waves/0/health_bar/style");
        assert!(d[1].message.contains("`notched_7`"), "{}", d[1].message);
        let ok = campaign(
            Some(json!({"range": 12, "color": "red", "style": "notched_20"})),
            None,
            true,
            false,
        );
        assert!(healthbar::check_vocabulary(&ok, &tree).is_empty());
    }

    /// A private copy of the fixture directory with the given quests patch,
    /// under cargo's own per-target temp directory.
    fn fixture_copy(whose: &str, patch: impl FnOnce(&mut serde_json::Value)) -> std::path::PathBuf {
        let dir =
            std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("health-bar-{whose}"));
        let _ = std::fs::remove_dir_all(&dir);
        common::copy_dir_all(&fixture_dir(), &dir);
        common::patch_file(&dir.join("quests.json"), patch);
        dir
    }

    fn delvec(args: &[&std::ffi::OsStr]) -> std::process::Output {
        std::process::Command::new(env!("CARGO_BIN_EXE_delvec"))
            .arg("--prefabs")
            .arg(common::prefabs_dir())
            .args(args)
            .output()
            .expect("delvec runs")
    }

    /// Through the CLI: `DW0911` is raised at `delvec validate`, where the field
    /// is entered, and stops the run at the validation tier (exit 1).
    #[test]
    fn dw0911_stops_delvec_validate() {
        let dir = fixture_copy("dw0911", |q| {
            q["content"]["waves"][0]["health_bar"] = json!({"range": 12, "color": "crimson"});
        });
        let out = delvec(&["validate".as_ref(), dir.as_os_str()]);
        let all = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(out.status.code(), Some(1), "{all}");
        assert!(all.contains("DW0911"), "{all}");
    }

    /// Through the CLI: a `boss`-billed wave with no bar is advised (`DW0912`)
    /// and the BUILD STILL EXITS 0 — the advisory stops nothing.
    #[test]
    fn dw0912_is_advice_and_the_build_exits_zero() {
        let dir = fixture_copy("dw0912", |q| {
            q["content"]["waves"][1]["tier"] = json!("boss");
        });
        let out_dir = dir.with_extension("out");
        let out = delvec(&[
            "build".as_ref(),
            dir.as_os_str(),
            "-o".as_ref(),
            out_dir.as_os_str(),
        ]);
        let all = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(out.status.code(), Some(0), "{all}");
        assert!(all.contains("DW0912"), "{all}");
        assert!(all.contains("wave/ambush"), "{all}");
    }
}

// ---------------------------------------------------------------------------
// spec-0074: a kill pays — the `on_kill` emission, beside the wave and actor
// machinery it rides
// ---------------------------------------------------------------------------

/// `souls-bonfire` (a `respawns_on_rest` wave of two, a plain wave, a bonfire)
/// with one party datum and one player datum declared, a vulnerable actor on the
/// guards' anchor, and `mutate` applied — then built in process.
fn build_fight(mutate: impl FnOnce(&mut delvewright_dsl::Campaign)) -> BuildOutput {
    let dir = common::compiler_fixtures_dir().join("souls-bonfire");
    let loaded = load_campaign_dir(&dir).unwrap();
    let mut campaign = parse_campaign(&loaded.raw).expect("fixture parses");
    let content = &mut campaign.quests.content;
    content.state.push(
        serde_json::from_str(r#"{ "id": "state/purse", "scope": "party", "initial": 0 }"#).unwrap(),
    );
    content.state.push(
        serde_json::from_str(r#"{ "id": "state/coin", "scope": "player", "initial": 0 }"#).unwrap(),
    );
    let anchor = content.waves[0].anchor.as_str().to_string();
    content.actors.push(
        serde_json::from_str(&format!(
            r#"{{ "id": "actor/moth", "entity": "minecraft:bat", "anchor": "{anchor}",
                  "vulnerable": true }}"#
        ))
        .unwrap(),
    );
    mutate(&mut campaign);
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
    .expect("emission succeeds")
}

fn on_kill(json: &str) -> Option<delvewright_dsl::OnKill> {
    Some(serde_json::from_str(json).expect("on_kill parses"))
}

fn fight_lines<'a>(out: &'a BuildOutput, name: &str) -> Vec<&'a str> {
    text(
        out,
        &format!("datapack/data/souls-bonfire/function/{name}.mcfunction"),
    )
    .lines()
    .collect()
}

/// An `every-kill` wave: the bundle function increments its ledger FIRST and
/// then runs the effects as the credited player; `k_reward_<wave>` calls it
/// unguarded, after the credited-kill ledger and before the re-arm. A `party`
/// datum writes `#party`, a `player` datum writes `@s` (the killer).
#[test]
fn an_every_kill_wave_pays_unguarded_between_the_ledger_and_the_rearm() {
    let out = build_fight(|c| {
        c.quests.content.waves[0].on_kill = on_kill(
            r#"{ "fires": "every-kill", "effects": [
                  { "type": "add-state", "state": "state/purse", "amount": 3 },
                  { "type": "add-state", "state": "state/coin", "amount": 2 } ] }"#,
        );
    });
    assert_eq!(
        fight_lines(&out, "on_kill_w_guards"),
        vec![
            "scoreboard players add #kf_w_guards dw.sys 1",
            "scoreboard players add #party dw.s_purse 3",
            "scoreboard players add @s dw.s_coin 2",
        ]
    );
    assert_eq!(
        fight_lines(&out, "k_reward_guards"),
        vec![
            "scoreboard players remove #guards dw.wave 1",
            "scoreboard players add #wcred_guards dw.sys 1",
            "function souls-bonfire:on_kill_w_guards",
            "advancement revoke @s only souls-bonfire:k_guards",
        ]
    );
    let setup = text(
        &out,
        "datapack/data/souls-bonfire/function/setup.mcfunction",
    );
    let cred = setup
        .lines()
        .position(|l| l == "scoreboard players set #wcred_guards dw.sys 0")
        .expect("the credited ledger is seeded");
    assert_eq!(
        setup.lines().nth(cred + 1),
        Some("scoreboard players set #kf_w_guards dw.sys 0"),
        "the payment ledger is seeded beside the credited ledger"
    );
}

/// A `first-kill` wave of three bodies pays at most three times over the delve:
/// the call is guarded on the ledger `..2`. Perturbation: the same wave stating
/// `every-kill` loses the guard, and changing the amount moves the operand.
#[test]
fn a_first_kill_wave_of_three_is_guarded_on_its_ledger() {
    let bundle = |fires: &str, amount: i32| {
        format!(
            r#"{{ "fires": "{fires}", "effects": [
                  {{ "type": "add-state", "state": "state/purse", "amount": {amount} }} ] }}"#
        )
    };
    let three = |c: &mut delvewright_dsl::Campaign, json: &str| {
        c.quests.content.waves[0].mobs[0].count = 3.into();
        c.quests.content.waves[0].on_kill = on_kill(json);
    };
    let first = build_fight(|c| three(c, &bundle("first-kill", 1)));
    let reward = fight_lines(&first, "k_reward_guards");
    assert_eq!(
        reward[2],
        "execute if score #kf_w_guards dw.sys matches ..2 run function \
         souls-bonfire:on_kill_w_guards"
    );
    let every = build_fight(|c| three(c, &bundle("every-kill", 1)));
    assert_eq!(
        fight_lines(&every, "k_reward_guards")[2],
        "function souls-bonfire:on_kill_w_guards",
        "changing `fires` removes the guard"
    );
    let moved = build_fight(|c| three(c, &bundle("first-kill", 7)));
    assert_eq!(
        fight_lines(&moved, "on_kill_w_guards")[1],
        "scoreboard players add #party dw.s_purse 7",
        "changing the amount moves the operand"
    );
    assert_eq!(
        fight_lines(&first, "on_kill_w_guards")[1],
        "scoreboard players add #party dw.s_purse 1"
    );
}

/// An actor with a bundle gets its own kill advancement over its own tag, a
/// reward that pays (guarded `..0` for one body) and re-arms, and the bundle
/// function; `setup` seeds its ledger. An actor without one gets none of it.
#[test]
fn an_actor_bundle_gets_its_own_kill_advancement_reward_and_function() {
    let out = build_fight(|c| {
        c.quests.content.actors[0].on_kill = on_kill(
            r#"{ "fires": "first-kill", "effects": [
                  { "type": "add-state", "state": "state/coin", "amount": 1 } ] }"#,
        );
    });
    let adv: serde_json::Value = serde_json::from_str(text(
        &out,
        "datapack/data/souls-bonfire/advancement/ka_moth.json",
    ))
    .unwrap();
    assert_eq!(
        adv["criteria"]["slain"]["trigger"],
        "minecraft:player_killed_entity"
    );
    assert_eq!(
        adv["criteria"]["slain"]["conditions"]["entity"]["nbt"],
        "{Tags:[\"dw_actor_moth\"]}"
    );
    assert_eq!(adv["rewards"]["function"], "souls-bonfire:ka_reward_moth");
    assert_eq!(
        fight_lines(&out, "ka_reward_moth"),
        vec![
            "execute if score #kf_a_moth dw.sys matches ..0 run function \
             souls-bonfire:on_kill_a_moth",
            "advancement revoke @s only souls-bonfire:ka_moth",
        ]
    );
    assert_eq!(
        fight_lines(&out, "on_kill_a_moth"),
        vec![
            "scoreboard players add #kf_a_moth dw.sys 1",
            "scoreboard players add @s dw.s_coin 1",
        ]
    );
    assert!(
        text(
            &out,
            "datapack/data/souls-bonfire/function/setup.mcfunction"
        )
        .lines()
        .any(|l| l == "scoreboard players set #kf_a_moth dw.sys 0")
    );
    let bare = build_fight(|_| {});
    for path in [
        "datapack/data/souls-bonfire/advancement/ka_moth.json",
        "datapack/data/souls-bonfire/function/ka_reward_moth.mcfunction",
        "datapack/data/souls-bonfire/function/on_kill_a_moth.mcfunction",
    ] {
        assert!(!bare.contains_key(path), "no bundle, no `{path}`");
    }
}

/// **No bundle, no byte moved.** A build whose fights declare no `on_kill` is
/// the build the previous engine made: removing the bundle leaves
/// `k_reward_<wave>` and `setup` exactly as they are without one, and no
/// `on_kill_*`/`ka_*` artifact or `#kf_` holder exists anywhere in the tree.
/// Two builds of one bundle are byte-equal (ADR-0006).
#[test]
fn removing_the_bundle_is_byte_identical_and_a_build_is_deterministic() {
    let bare = build_fight(|_| {});
    let dressed = |c: &mut delvewright_dsl::Campaign| {
        c.quests.content.waves[0].on_kill = on_kill(
            r#"{ "fires": "every-kill", "effects": [
                  { "type": "add-state", "state": "state/purse", "amount": 1 } ] }"#,
        );
    };
    let with = build_fight(dressed);
    let reward = "datapack/data/souls-bonfire/function/k_reward_guards.mcfunction";
    assert_ne!(text(&bare, reward), text(&with, reward));
    let removed = build_fight(|c| {
        dressed(c);
        c.quests.content.waves[0].on_kill = None;
    });
    assert_eq!(removed, bare, "removing the bundle restores every byte");
    assert!(
        bare.keys()
            .all(|p| !p.contains("/on_kill_") && !p.contains("/ka_")),
        "a tree with no bundle carries no bundle artifact"
    );
    assert!(
        bare.values()
            .filter_map(|b| std::str::from_utf8(b).ok())
            .all(|t| !t.contains("#kf_")),
        "a tree with no bundle carries no payment ledger"
    );
    assert_eq!(build_fight(dressed), with, "two builds are byte-equal");
}

/// **An interior overview stands over the whole stack it looks down into**
/// (`DW0724`). A plan may stand one place over another — two treehouses up one
/// trunk, a loft over a cellar — and the dollhouse eye three courses over the
/// lower piece then sits inside the upper one. The fixture: hello-world's room,
/// with a second piece placed directly over its top course and over the column
/// its overview eye stands in, its whole box solid. The overview must stand
/// over the upper piece where it asked to, not be pulled down through it.
#[test]
fn an_interior_overview_stands_over_a_place_stacked_over_its_eye() {
    use delvec::compiler::plan::PiecePlacement;
    use delvec::compiler::solver::Rotation;
    let loaded = load_campaign_dir(&common::hello_world_dir()).unwrap();
    let campaign = parse_campaign(&loaded.raw).expect("valid campaign parses");
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let mut plan = Plan::build(&campaign, &prefabs).expect("plan builds");
    let mut structures: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for area in &plan.areas {
        for piece in &area.pieces {
            for t in &piece.templates {
                let bytes = std::fs::read(common::prefabs_dir().join(&t.structure_file)).unwrap();
                structures.insert(t.structure_file.clone(), bytes);
            }
        }
    }
    let (min, max) = plan.areas[0].pieces[0].bbox();
    let upper = PiecePlacement {
        prefab_id: plan.areas[0].pieces[0].prefab_id.clone(),
        templates: Vec::new(),
        pos: [min[0] - 4, max[1] + 1, min[2] - 4],
        size: [6, 6, 6],
        rotation: Rotation::None,
        mated: Vec::new(),
    };
    let (ulo, uhi) = upper.bbox();
    assert!(
        ulo[0] <= min[0] - 2
            && uhi[0] >= min[0] - 2
            && ulo[2] <= min[2] - 2
            && uhi[2] >= min[2] - 2,
        "the upper piece covers the lower one's overview column — without that this proves nothing"
    );
    let mut solid = std::collections::BTreeSet::new();
    for x in ulo[0]..=uhi[0] {
        for y in ulo[1]..=uhi[1] {
            for z in ulo[2]..=uhi[2] {
                solid.insert([x, y, z]);
            }
        }
    }
    plan.areas[0].pieces.push(upper);
    let world =
        delvec::compiler::nav::World::from_plan(&plan, &structures).with_extra_solid(&solid);
    let frames = delvec::compiler::view::review::frame_worlds(&plan, &world);
    let picture = delvec::compiler::blockstate::BlockMap::new();
    let (rp, _) = delvec::compiler::render_plan::render_plan(
        &plan,
        &prefabs,
        &[],
        &[],
        &world,
        &frames,
        &picture,
    )
    .expect("every camera's eye is proven clear");
    let shot = rp["shots"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["kind"] == "interior")
        .expect("the lower room's overview");
    let cam = &shot["camera"];
    assert!(
        cam["requested_pos"].is_null(),
        "the overview stands where it asked to, over the stack: {cam}"
    );
    assert!(
        cam["pos"][1].as_f64().unwrap() > f64::from(uhi[1]) + 1.0,
        "the eye is over the upper piece's top course ({}): {cam}",
        uhi[1]
    );
}
