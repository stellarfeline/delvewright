//! spec-0022 — command-driven trap payloads, end-to-end.
//!
//! Redstone keeps exactly one job (the trigger); the consequence is commands.
//! These tests pin the two new payload verbs and, above all, the owner's
//! **saturation ruling**: a volley BLANKETS its kill zone, and that
//! is proven at compile time rather than hoped for at runtime.

use crate::common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildFailure, BuildOutput};
use delvec::compiler::load::load_campaign_dir;
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::{FullEntityRegistry, FullItemRegistry, PrefabRegistry};
use delvewright_dsl::{DSL_VERSION, parse_campaign, validate_campaign_with};

const NS: &str = "hello-world";

fn tmp(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A prefab copy exposing the spec-0022 surface: the `anchor/trap` trigger, a
/// `anchor/gallery` firing slot, a `anchor/killzone` REGION over the floor the
/// party crosses, and a `anchor/ceiling` region to bring down.
/// The trap stands at `[5, 1, 7]`, one cell past the doorway: the door is a gate
/// region the compiler clears, so a trigger inside it is erased (`DW0917`), and
/// the trigger block is written by `common::plan_structures_with_trap_triggers`.
fn payload_prefabs(name: &str, extra: &[(&str, serde_json::Value)]) -> PathBuf {
    let dir = tmp(name);
    common::copy_dir_all(&common::prefabs_dir(), &dir);
    let path = dir.join("hello-room.json");
    let mut meta: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let anchors = meta
        .get_mut("anchors")
        .and_then(|a| a.as_object_mut())
        .unwrap();
    anchors.insert(
        "anchor/trap".to_string(),
        serde_json::json!({ "pos": [5, 1, 7], "dispenser": [4, 1, 10] }),
    );
    anchors.insert(
        "anchor/lever".to_string(),
        serde_json::json!({ "pos": [3, 1, 6] }),
    );
    for (k, v) in extra {
        anchors.insert((*k).to_string(), v.clone());
    }
    std::fs::write(&path, serde_json::to_string_pretty(&meta).unwrap()).unwrap();
    dir
}

fn world_v06() -> serde_json::Value {
    serde_json::json!({
        "dsl_version": DSL_VERSION,
        "campaign_id": "hello-world",
        "stage": "world",
        "content": {
            "title": "The Keeper's Door",
            "theme": "A lonely keep at the edge of the moor.",
            "premise": "One locked door stands between you and the road home.",
            "seed": 20260729,
            "target_minutes": 5,
            "time": "noon",
            "horizon": { "base": "void", "attributes": { "audio/background_music": {} } },
            "weather": "clear",
            "areas": [ { "id": "area/keep", "name": "The Keep", "prefab": "prefab/hello-room" } ]
        }
    })
}

fn quests_v06(trap: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "dsl_version": DSL_VERSION,
        "campaign_id": "hello-world",
        "stage": "quests",
        "content": {
            "quests": [ {
                "id": "quest/open-the-door",
                "trigger": { "type": "campaign-start" },
                "objectives": [
                    { "type": "talk-to", "id": "obj/talk", "npc": "npc/keeper" },
                    { "type": "reach-anchor", "id": "obj/exit", "anchor": "anchor/exit", "radius": 2, "after": ["obj/talk"] }
                ],
                "on_objective_complete": { "obj/talk": [ { "type": "open-gate", "anchor": "anchor/door" } ] },
                "on_complete": [ { "type": "campaign-complete" } ]
            } ],
            "traps": [ trap ]
        }
    })
}

/// Build a hello-world variant carrying one payload trap.
fn build_payload(
    name: &str,
    trap: serde_json::Value,
    extra_anchors: &[(&str, serde_json::Value)],
) -> Result<BuildOutput, BuildFailure> {
    let camp_dir = tmp(&format!("{name}-camp"));
    let patch = serde_json::json!({
        "documents": { "world": world_v06(), "quests": quests_v06(trap) }
    });
    common::materialize_from(&common::hello_world_dir(), &patch, &camp_dir);
    let prefabs_dir = payload_prefabs(&format!("{name}-prefabs"), extra_anchors);

    let loaded = load_campaign_dir(&camp_dir).unwrap();
    let campaign = parse_campaign(&loaded.raw).expect("campaign parses");
    let prefabs = PrefabRegistry::load_dir(&prefabs_dir).unwrap();
    let items = FullItemRegistry::v1_21_11();
    let entities = FullEntityRegistry::v1_21_11();
    let diags = validate_campaign_with(&campaign, &items, &prefabs, &entities);
    assert!(diags.is_empty(), "must validate clean: {diags:#?}");

    let plan = Plan::build(&campaign, &prefabs).expect("plan builds");
    let structures = common::plan_structures_with_trap_triggers(&plan, &prefabs_dir);
    let tree = CommandTree::v1_21_11();
    common::build_and_look(
        &plan,
        &loaded.inputs,
        &structures,
        &tree,
        &prefabs,
        None,
        &BTreeMap::new(),
    )
}

fn text(out: &BuildOutput, key: &str) -> String {
    String::from_utf8(
        out.get(key)
            .unwrap_or_else(|| panic!("missing {key}"))
            .clone(),
    )
    .unwrap()
}

fn fn_body(out: &BuildOutput, name: &str) -> String {
    text(
        out,
        &format!("datapack/data/{NS}/function/{name}.mcfunction"),
    )
}

/// Every generated function name, for locating the content-keyed volley fns.
fn fn_names(out: &BuildOutput) -> Vec<String> {
    let prefix = format!("datapack/data/{NS}/function/");
    let mut v: Vec<String> = out
        .keys()
        .filter_map(|k| k.strip_prefix(&prefix)?.strip_suffix(".mcfunction"))
        .map(str::to_string)
        .collect();
    v.sort();
    v
}

fn gallery() -> (&'static str, serde_json::Value) {
    ("anchor/gallery", serde_json::json!({ "pos": [5, 2, 2] }))
}

/// The kill zone's centre: the spawn side's east corner, so its 3x3 patch
/// `[7..9] x [1..3]` can be watched before it is crossed — the west side of
/// the same room stands five blocks clear of it with an open line of sight,
/// which the hazard observability proof (`DW0388`, protection) asks of every
/// volley.
fn killzone() -> (&'static str, serde_json::Value) {
    ("anchor/killzone", serde_json::json!({ "pos": [8, 1, 2] }))
}

/// The kill zone as authored: the 3x3 floor patch centred on `anchor/killzone`.
fn zone_json() -> serde_json::Value {
    serde_json::json!({ "anchor": "anchor/killzone", "extent": [1, 0, 1] })
}

fn volley_trap(payload_extra: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "id": "trap/stair-volley",
        "at": "anchor/trap",
        "trigger": "pressure-plate",
        "lethality": "harmful",
        "reset": "rearm",
        "payload": [ payload_extra ]
    })
}

/// Validation-tier diagnostics for a payload trap (no build).
fn diags_for(
    name: &str,
    trap: serde_json::Value,
    extra_anchors: &[(&str, serde_json::Value)],
) -> Vec<delvewright_dsl::Diagnostic> {
    let camp_dir = tmp(&format!("{name}-camp"));
    let patch = serde_json::json!({
        "documents": { "world": world_v06(), "quests": quests_v06(trap) }
    });
    common::materialize_from(&common::hello_world_dir(), &patch, &camp_dir);
    let prefabs_dir = payload_prefabs(&format!("{name}-prefabs"), extra_anchors);
    let loaded = load_campaign_dir(&camp_dir).unwrap();
    let campaign = parse_campaign(&loaded.raw).expect("campaign parses");
    let prefabs = PrefabRegistry::load_dir(&prefabs_dir).unwrap();
    validate_campaign_with(
        &campaign,
        &FullItemRegistry::v1_21_11(),
        &prefabs,
        &FullEntityRegistry::v1_21_11(),
    )
}

fn codes(d: &[delvewright_dsl::Diagnostic]) -> Vec<&str> {
    d.iter().map(|x| x.code.as_str()).collect()
}

fn err_code(e: &BuildFailure) -> String {
    format!("{e:?}")
}

// ---------------------------------------------------------------------------
// The saturation contract
// ---------------------------------------------------------------------------

/// A volley BLANKETS its kill zone: every standable cell of the zone receives
/// an unconditional projectile every salvo, on a trajectory computed for that
/// cell. This is the whole ruling — a player inside the zone is hit wherever
/// they stand, so escaping means LEAVING the zone rather than strafing luckily.
#[test]
fn volley_saturates_every_standable_kill_zone_cell() {
    let out = build_payload(
        "p-saturate",
        volley_trap(serde_json::json!({
            "type": "volley",
            "from_anchor": "anchor/gallery",
            "kill_zone": zone_json()
        })),
        &[gallery(), killzone()],
    )
    .expect("builds");

    // The kill zone is the 3x3 floor patch [7..9] x [1..3] at y=65; every cell
    // of it is standable in the open room, so every cell must be covered.
    let salvo = fn_names(&out)
        .into_iter()
        .find(|n| n.starts_with("volley_") && n.ends_with("_s0"))
        .expect("a first-salvo function exists");
    let body = fn_body(&out, &salvo);
    let mut covered = 0;
    for x in 7..=9 {
        for z in 1..=3 {
            covered += 1;
            assert!(
                body.contains(&format!("x={x},dx=0,y=65,dy=0,z={z},dz=0")),
                "kill-zone cell [{x},65,{z}] gets no aimed shot:\n{body}"
            );
        }
    }
    assert_eq!(covered, 9);
    // Nine unconditional saturation shots (one per cell) + nine conditional
    // aimed extras. The unconditional ones are what make coverage independent
    // of where the player is standing THIS tick.
    let unconditional = body
        .lines()
        .filter(|l| l.starts_with("summon minecraft:arrow"))
        .count();
    assert_eq!(
        unconditional, 9,
        "saturation must be unconditional:\n{body}"
    );
    let aimed = body
        .lines()
        .filter(|l| l.starts_with("execute if entity @a[") && l.contains("summon minecraft:arrow"))
        .count();
    assert_eq!(aimed, 9, "one aimed extra per cell:\n{body}");

    // Projectiles fly the exact straight segment the coverage proof checked.
    assert!(body.contains("NoGravity:1b"), "{body}");
    // Deterministic damage — a random crit bonus would make assertions flaky.
    assert!(body.contains("crit:0b"), "{body}");
}

/// Salvos repeat the whole pattern on a `schedule` chain, so a volley costs
/// **nothing per tick** — the timed-gate precedent.
#[test]
fn volley_salvos_are_scheduled_and_cost_nothing_per_tick() {
    let out = build_payload(
        "p-salvos",
        volley_trap(serde_json::json!({
            "type": "volley",
            "from_anchor": "anchor/gallery",
            "kill_zone": zone_json(),
            "salvos": 4,
            "interval": 15
        })),
        &[gallery(), killzone()],
    )
    .expect("builds");

    let start = fn_names(&out)
        .into_iter()
        .find(|n| n.starts_with("volley_") && !n.contains("_s"))
        .expect("a volley start function exists");
    let body = fn_body(&out, &start);
    assert!(
        body.contains(&format!("function {NS}:{start}_s0")),
        "{body}"
    );
    for (i, at) in [(1, 15), (2, 30), (3, 45)] {
        assert!(
            body.contains(&format!("schedule function {NS}:{start}_s{i} {at}t")),
            "salvo {i} must be scheduled at {at}t:\n{body}"
        );
    }
    // Every salvo fires the identical saturating pattern.
    let s0 = fn_body(&out, &format!("{start}_s0"));
    for i in 1..4 {
        assert_eq!(s0, fn_body(&out, &format!("{start}_s{i}")));
    }
    let tick = fn_body(&out, "tick");
    assert!(
        !tick.contains("volley_"),
        "a volley costs nothing per tick: {tick}"
    );
}

/// The trigger fires the payload, edge-triggered so standing on a plate is one
/// event, and re-arms when the cell is vacated.
#[test]
fn a_payload_trap_emits_edge_triggered_detection() {
    let out = build_payload(
        "p-detect",
        volley_trap(serde_json::json!({
            "type": "volley",
            "from_anchor": "anchor/gallery",
            "kill_zone": zone_json()
        })),
        &[gallery(), killzone()],
    )
    .expect("builds");
    let tick = fn_body(&out, "tick");
    assert!(
        tick.contains(
            "execute unless score #trapfire_stair_volley dw.sys matches 1 if entity \
             @a[x=5,dx=0,y=65,dy=0,z=7,dz=0,tag=!dw_cutscene] run function \
             hello-world:trap_fire_stair_volley"
        ),
        "{tick}"
    );
    assert!(
        tick.contains(
            "execute unless entity @a[x=5,dx=0,y=65,dy=0,z=7,dz=0,tag=!dw_cutscene] run \
             scoreboard players set #trapfire_stair_volley dw.sys 0"
        ),
        "rearm clause missing: {tick}"
    );
    let fire = fn_body(&out, "trap_fire_stair_volley");
    assert!(fire.contains("scoreboard players set #trapfire_stair_volley dw.sys 1"));
    assert!(fire.contains("function hello-world:volley_"), "{fire}");
}

// ---------------------------------------------------------------------------
// The coverage proof
// ---------------------------------------------------------------------------

/// `DW0442`: a gallery slot that cannot see the whole zone is a BUILD ERROR
/// naming the uncovered cell — the compile-time form of the saturation ruling.
#[test]
fn volley_with_a_blocked_line_of_fire_is_dw0442() {
    // The gallery sits on the far side of the doorway wall (z=6) from the kill
    // zone, so the wall stops the shots.
    let e = build_payload(
        "p-blocked",
        volley_trap(serde_json::json!({
            "type": "volley",
            "from_anchor": "anchor/gallery-far",
            "kill_zone": zone_json()
        })),
        &[
            (
                "anchor/gallery-far",
                serde_json::json!({ "pos": [1, 1, 8] }),
            ),
            killzone(),
        ],
    )
    .expect_err("a blocked gallery slot must not build");
    let msg = err_code(&e);
    assert!(msg.contains("DW0442"), "{msg}");
    assert!(msg.contains("no line of fire"), "{msg}");
    // It names the cell it cannot cover, so the author can fix the geometry.
    assert!(msg.contains("kill-zone cell ["), "{msg}");
}

/// `DW0446`: a firing slot buried in solid geometry never releases anything.
#[test]
fn volley_slot_inside_solid_geometry_is_dw0446() {
    let e = build_payload(
        "p-slot",
        volley_trap(serde_json::json!({
            "type": "volley",
            "from_anchor": "anchor/gallery-solid",
            "kill_zone": zone_json()
        })),
        &[
            (
                "anchor/gallery-solid",
                serde_json::json!({ "pos": [5, 0, 2] }),
            ),
            killzone(),
        ],
    )
    .expect_err("a solid gallery slot must not build");
    assert!(err_code(&e).contains("DW0446"), "{}", err_code(&e));
}

/// `DW0444`: a kill zone with no standable cell has nothing to saturate.
#[test]
fn volley_kill_zone_with_no_standable_cell_is_dw0444() {
    let e = build_payload(
        "p-empty-zone",
        volley_trap(serde_json::json!({
            "type": "volley",
            "from_anchor": "anchor/gallery",
            "kill_zone": { "anchor": "anchor/killzone-air", "extent": [1, 0, 1] }
        })),
        &[
            gallery(),
            (
                "anchor/killzone-air",
                serde_json::json!({ "pos": [5, 4, 4] }),
            ),
        ],
    )
    .expect_err("an unstandable kill zone must not build");
    assert!(err_code(&e).contains("DW0444"), "{}", err_code(&e));
}

/// `DW0447`: a kill zone centred on an anchor no prefab provides cannot be
/// resolved — reported rather than silently degenerating to an empty (and so
/// vacuously "covered") zone.
#[test]
fn volley_kill_zone_on_an_unknown_anchor_is_dw0447() {
    let e = build_payload(
        "p-point-zone",
        volley_trap(serde_json::json!({
            "type": "volley",
            "from_anchor": "anchor/gallery",
            "kill_zone": { "anchor": "anchor/nope", "extent": [1, 0, 1] }
        })),
        &[gallery()],
    )
    .expect_err("an unresolvable kill-zone anchor must not build");
    assert!(err_code(&e).contains("DW0447"), "{}", err_code(&e));
}

// ---------------------------------------------------------------------------
// Validation tier
// ---------------------------------------------------------------------------

/// `DW0440`: a trap with neither a redstone `effect` nor a command `payload`
/// does nothing at all.
#[test]
fn a_trap_with_no_consequence_is_dw0440() {
    let d = diags_for(
        "p-mute",
        serde_json::json!({
            "id": "trap/mute",
            "at": "anchor/trap",
            "trigger": "pressure-plate"
        }),
        &[],
    );
    assert!(codes(&d).contains(&"DW0440"), "{d:#?}");
}

/// `DW0443`: the volley cadence is bounded — `salvos x cells` is an entity
/// count, and a volley spread over minutes stops reading as one trap event.
#[test]
fn volley_cadence_out_of_range_is_dw0443() {
    let d = diags_for(
        "p-salvos-hi",
        volley_trap(serde_json::json!({
            "type": "volley",
            "from_anchor": "anchor/gallery",
            "kill_zone": zone_json(),
            "salvos": 99
        })),
        &[gallery(), killzone()],
    );
    assert!(codes(&d).contains(&"DW0443"), "{d:#?}");

    let d = diags_for(
        "p-interval-0",
        volley_trap(serde_json::json!({
            "type": "volley",
            "from_anchor": "anchor/gallery",
            "kill_zone": zone_json(),
            "interval": 0
        })),
        &[gallery(), killzone()],
    );
    assert!(codes(&d).contains(&"DW0443"), "{d:#?}");
}

/// `DW0441` at validation tier: unknown projectile / block ids.
#[test]
fn unknown_payload_verb_ids_are_dw0441() {
    let d = diags_for(
        "p-bad-proj",
        volley_trap(serde_json::json!({
            "type": "volley",
            "projectile": "minecraft:not_a_projectile",
            "from_anchor": "anchor/gallery",
            "kill_zone": zone_json()
        })),
        &[gallery(), killzone()],
    );
    assert!(codes(&d).contains(&"DW0441"), "{d:#?}");

    let d = diags_for(
        "p-bad-block",
        volley_trap(serde_json::json!({
            "type": "collapse",
            "region_anchor": { "anchor": "anchor/ceiling", "extent": [0, 0, 0] },
            "falling_block": "minecraft:not_a_block"
        })),
        &[],
    );
    assert!(codes(&d).contains(&"DW0441"), "{d:#?}");
}

// ---------------------------------------------------------------------------
// Byte-identity
// ---------------------------------------------------------------------------

/// **An effect-only trap fires by command** (spec-0146 §7): with no `payload`
/// it gains the detector a payload trap has — two tick lines when `rearm`, one
/// when `once` — and `trap_fire_<id>` holds the two guarded lines of the act;
/// `trap_dispense_<id>` spends a round, summons the shot and sounds it, and
/// the spend modifier ships. No payload machinery is emitted.
#[test]
fn an_effect_only_trap_fires_by_command() {
    for (reset, want) in [("rearm", 2), ("once", 1)] {
        let out = build_payload(
            &format!("p-effect-{reset}"),
            serde_json::json!({
                "id": "trap/dart-hall",
                "at": "anchor/trap",
                "trigger": "pressure-plate",
                "effect": { "dispense": { "item": "minecraft:arrow", "count": 8 } },
                "lethality": "harmful",
                "reset": reset
            }),
            &[],
        )
        .expect("builds");
        let tick = fn_body(&out, "tick");
        let lines: Vec<&str> = tick.lines().filter(|l| l.contains("trapfire_")).collect();
        println!("{reset}: {} trap tick line(s): {lines:#?}", lines.len());
        assert_eq!(lines.len(), want, "{tick}");
        assert!(!tick.contains("volley_"), "{tick}");
        for n in fn_names(&out) {
            assert!(!n.starts_with("volley_"), "{n}");
            assert!(!n.starts_with("collapse_"), "{n}");
        }
        let fire = fn_body(&out, "trap_fire_dart_hall");
        assert_eq!(
            fire.lines().collect::<Vec<_>>(),
            vec![
                "scoreboard players set #trapfire_dart_hall dw.sys 1",
                "execute unless items block 4 65 10 container.0 minecraft:arrow run playsound \
                 minecraft:block.dispenser.fail block @a 4.500000 65.500000 10.500000 1.0 1.2",
                "execute if items block 4 65 10 container.0 minecraft:arrow run function \
                 hello-world:trap_dispense_dart_hall",
            ],
            "{fire}"
        );
        let act = fn_body(&out, "trap_dispense_dart_hall");
        assert_eq!(
            act.lines().collect::<Vec<_>>(),
            vec![
                "item modify block 4 65 10 container.0 hello-world:trap_spend",
                "summon minecraft:arrow 4.500000 65.600000 9.800000 \
                 {Motion:[0.000000d,0.000000d,-1.100000d],pickup:0b,crit:0b,\
                 item:{id:\"minecraft:arrow\",count:1}}",
                "playsound minecraft:block.dispenser.launch block @a 4.500000 65.500000 \
                 10.500000 1.0 1.2",
            ],
            "{act}"
        );
        let spend = text(
            &out,
            &format!("datapack/data/{NS}/item_modifier/trap_spend.json"),
        );
        assert!(spend.contains("minecraft:set_count"), "{spend}");
        let setup = fn_body(&out, "setup_finish");
        assert!(
            setup.contains("item replace block 4 65 10 container.0 with minecraft:arrow 8"),
            "{setup}"
        );
        let errors = emit::validate_emitted(&out, &CommandTree::v1_21_11());
        assert!(errors.is_empty(), "{errors:#?}");
    }
}

/// The second trap PackTest's text for a loaded trap (spec-0146 §7): the
/// dispenser placed with its facing and loaded with its rounds, one call of
/// the real `trap_fire_<id>` per round asserting one shot more at the mouth
/// and one round less, and one call more asserting neither moved.
#[test]
fn the_fire_packtest_counts_one_round_per_call() {
    let out = build_payload(
        "p-fire-packtest",
        serde_json::json!({
            "id": "trap/dart-hall",
            "at": "anchor/trap",
            "trigger": "pressure-plate",
            "effect": { "dispense": { "item": "minecraft:arrow", "count": 2 } },
            "lethality": "harmful"
        }),
        &[],
    )
    .expect("builds");
    let t = text(
        &out,
        &format!("packtest-datapack/data/{NS}/test/v06_trap_fire.mcfunction"),
    );
    println!("{t}");
    let t = common::before_hand_back(&t);
    let near = "@e[type=minecraft:arrow,x=4.500000,y=65.600000,z=9.800000,distance=..1]";
    let body: Vec<&str> = t
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .collect();
    let mut want = vec![
        "function hello-world:setup".to_string(),
        "setblock 4 65 10 minecraft:dispenser[facing=north]".to_string(),
        "item replace block 4 65 10 container.0 with minecraft:arrow 2".to_string(),
    ];
    for (k, shot, left) in [(1, 1, 1), (2, 1, 0), (3, 0, 0)] {
        want.extend([
            format!("execute store result score #tfire_b{k} dw.sys if entity {near}"),
            "function hello-world:trap_fire_dart_hall".to_string(),
            format!("execute store result score #tfire_a{k} dw.sys if entity {near}"),
            format!("scoreboard players operation #tfire_a{k} dw.sys -= #tfire_b{k} dw.sys"),
            format!("assert score #tfire_a{k} dw.sys matches {shot}"),
            format!(
                "execute store result score #tfire_n{k} dw.sys run data get block 4 65 10 \
                 Items[0].count"
            ),
            format!("assert score #tfire_n{k} dw.sys matches {left}"),
        ]);
    }
    // The suite's own prelude lines (a dummy reset, the placements a test
    // world lays) stand between `setup` and the template's; the template's own
    // lines are its tail, in order.
    assert!(body.contains(&want[0].as_str()), "{t}");
    assert!(body.contains(&want[1].as_str()), "{t}");
    let tail = &body[body.len() - (want.len() - 2)..];
    assert_eq!(
        tail,
        want[2..]
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .as_slice(),
        "{t}"
    );
}

// ---------------------------------------------------------------------------
// collapse
// ---------------------------------------------------------------------------

fn collapse_trap(zone: serde_json::Value, extra: serde_json::Value) -> serde_json::Value {
    let mut eff = serde_json::json!({ "type": "collapse", "region_anchor": zone });
    if let (Some(o), Some(x)) = (eff.as_object_mut(), extra.as_object()) {
        for (k, v) in x {
            o.insert(k.clone(), v.clone());
        }
    }
    serde_json::json!({
        "id": "trap/cave-in",
        "at": "anchor/trap",
        "trigger": "tripwire",
        "lethality": "harmful",
        "reset": "once",
        "payload": [ eff ]
    })
}

/// The ceiling over the room's north side, between its two north lanterns
/// (`hello-room` hangs them at local x 3 and 7): a collapse of the ceiling a
/// lantern hangs from drops the lantern as an item (`DW1002`), so the box
/// stays clear of both.
fn ceiling() -> (&'static str, serde_json::Value) {
    ("anchor/ceiling", serde_json::json!({ "pos": [5, 5, 3] }))
}

fn ceiling_zone() -> serde_json::Value {
    serde_json::json!({ "anchor": "anchor/ceiling", "extent": [1, 0, 1] })
}

/// A collapse deletes the region and drops it as `falling_block` entities —
/// the buried-alive beat redstone cannot express at all.
#[test]
fn collapse_drops_the_ceiling_and_clears_the_region() {
    let out = build_payload(
        "p-collapse",
        collapse_trap(ceiling_zone(), serde_json::json!({})),
        &[ceiling()],
    )
    .expect("builds");
    let name = fn_names(&out)
        .into_iter()
        .find(|n| n.starts_with("collapse_"))
        .expect("a collapse function exists");
    let body = fn_body(&out, &name);

    // Nine ceiling cells (the 3x3 box at y=69) each become a falling block.
    let summons = body
        .lines()
        .filter(|l| l.starts_with("summon minecraft:falling_block"))
        .count();
    assert_eq!(summons, 9, "{body}");
    assert!(
        body.contains("BlockState:{Name:\"minecraft:gravel\"}"),
        "default falling block is gravel: {body}"
    );
    // Impact damage is what makes it a trap rather than a scenery effect.
    assert!(body.contains("HurtEntities:1b"), "{body}");
    // …and the region is genuinely gone afterwards.
    assert!(body.contains("fill 4 69 2 6 69 4 minecraft:air"), "{body}");
    // A collapse with no `then_floor` schedules no paving pass.
    assert!(!body.contains("schedule"), "{body}");
}

/// `then_floor` paves the settled surface once the rubble has landed — a
/// scheduled second pass, because the debris is in flight when the trap fires.
#[test]
fn collapse_then_floor_paves_the_settled_surface() {
    let out = build_payload(
        "p-collapse-floor",
        collapse_trap(
            ceiling_zone(),
            serde_json::json!({ "falling_block": "minecraft:sand", "then_floor": "minecraft:gravel" }),
        ),
        &[ceiling()],
    )
    .expect("builds");
    let name = fn_names(&out)
        .into_iter()
        .find(|n| n.starts_with("collapse_") && !n.ends_with("_floor"))
        .expect("a collapse function exists");
    let body = fn_body(&out, &name);
    assert!(
        body.contains("BlockState:{Name:\"minecraft:sand\"}"),
        "{body}"
    );
    assert!(
        body.contains(&format!("schedule function {NS}:{name}_floor")),
        "{body}"
    );
    let floor = fn_body(&out, &format!("{name}_floor"));
    // One paving setblock per debris column, on the cell the completability
    // proof treated as the new walking surface.
    let n = floor.lines().filter(|l| l.starts_with("setblock ")).count();
    assert_eq!(n, 9, "{floor}");
    assert!(floor.contains("minecraft:gravel"), "{floor}");
}

/// `DW0444`: a collapse region holding no blocks would drop nothing.
#[test]
fn collapse_region_with_no_blocks_is_dw0444() {
    let e = build_payload(
        "p-collapse-empty",
        collapse_trap(
            serde_json::json!({ "anchor": "anchor/hollow", "extent": [1, 0, 1] }),
            serde_json::json!({}),
        ),
        &[("anchor/hollow", serde_json::json!({ "pos": [5, 3, 3] }))],
    )
    .expect_err("an empty collapse region must not build");
    assert!(err_code(&e).contains("DW0444"), "{}", err_code(&e));
}

/// `DW0445`: a collapse that buries the only route is a build error.
///
/// The proof runs on the world where the trap has ALREADY fired, because a
/// player will step on the trigger — the same pessimism the `shortcut` seal
/// applies in the other direction (a shortcut is proven never-taken).
#[test]
fn collapse_that_buries_the_critical_path_is_dw0445() {
    // The lintel over the only doorway: its debris falls into the doorway
    // columns and seals the one route from spawn to exit.
    let e = build_payload(
        "p-collapse-buries",
        collapse_trap(
            serde_json::json!({ "anchor": "anchor/lintel", "extent": [1, 1, 0] }),
            serde_json::json!({}),
        ),
        &[("anchor/lintel", serde_json::json!({ "pos": [4, 4, 6] }))],
    )
    .expect_err("burying the critical path must not build");
    let msg = err_code(&e);
    assert!(msg.contains("DW0445"), "{msg}");
    assert!(msg.contains("no longer completable"), "{msg}");
}

/// The runtime half of the saturation ruling: the generated PackTest asserts,
/// per kill-zone cell, that a projectile exists on the trajectory reaching it.
#[test]
fn volley_packtest_asserts_coverage_of_every_cell() {
    let out = build_payload(
        "p-packtest",
        volley_trap(serde_json::json!({
            "type": "volley",
            "from_anchor": "anchor/gallery",
            "kill_zone": zone_json()
        })),
        &[gallery(), killzone()],
    )
    .expect("builds");
    let t = text(
        &out,
        &format!("packtest-datapack/data/{NS}/test/v06_volley.mcfunction"),
    );
    // One saturation assertion per standable cell (9), each demanding a gain.
    let asserts = t
        .lines()
        .filter(|l| l.starts_with("assert score #vgain_"))
        .count();
    assert_eq!(asserts, 9, "{t}");
    // The occupied cell must show the aimed EXTRA on top of the saturation shot.
    assert!(
        t.contains("assert score #vgain_0 dw.sys matches 2.."),
        "{t}"
    );
    // …and moving between salvos does not help: the new cell takes the extra.
    assert!(t.contains("assert score #vg2_1 dw.sys matches 2.."), "{t}");
    // The dummy is pinned before any absolute-coordinate teleport.
    let tag_line = t.find("tag @p add dw_pt_volley").expect("dummy pinned");
    let first_tp = t.find("tp @a[tag=dw_pt_volley]").expect("dummy moved");
    assert!(tag_line < first_tp, "pin the dummy before teleporting: {t}");
}

/// The collapse PackTest proves the region is really gone and the debris really
/// spawned — the two facts the completability proof assumed.
#[test]
fn collapse_packtest_asserts_region_gone_and_debris_spawned() {
    let out = build_payload(
        "p-packtest-collapse",
        collapse_trap(ceiling_zone(), serde_json::json!({})),
        &[ceiling()],
    )
    .expect("builds");
    let t = text(
        &out,
        &format!("packtest-datapack/data/{NS}/test/v06_collapse.mcfunction"),
    );
    assert!(t.contains("assert score #cpost dw.sys matches 9.."), "{t}");
    let air = t.lines().filter(|l| l.starts_with("assert block ")).count();
    assert_eq!(air, 9, "{t}");
}

/// `DW1002`'s runtime arm over a trap: a collapse of the ceiling a lantern
/// hangs from (`hello-room`'s lantern at local `[3, 4, 3]`, under the ceiling
/// the box centred one cell west of [`ceiling`] takes) leaves the lantern with
/// nothing above it, and the server drops it as an item. The trap is a beat
/// nobody has to play; the arm judges it anyway.
#[test]
fn a_collapse_under_a_hanging_lantern_is_dw1002() {
    let e = build_payload(
        "p-collapse-lantern",
        collapse_trap(ceiling_zone(), serde_json::json!({})),
        &[("anchor/ceiling", serde_json::json!({ "pos": [4, 5, 3] }))],
    )
    .expect_err("a collapse that takes a lantern's ceiling must not build");
    let msg = err_code(&e);
    assert!(msg.contains("DW1002"), "{msg}");
    assert!(
        msg.contains("`minecraft:lantern[hanging=true]` at [3, 68, 3] (at load)"),
        "{msg}"
    );
    assert!(
        msg.contains("left by `fill 3 69 2 5 69 4 minecraft:air`"),
        "{msg}"
    );
}
