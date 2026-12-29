//! spec-0082 — a fixed thing that can be hit and hits back.
//!
//! The fixture is the hello-world keep with one assembly standing on its exit:
//! a three-part rig whose `strike` clip lays a 3 × 3 slab over the exit and
//! whose hitbox is counted by a `strike-assembly` trigger. Three strikes set
//! `flag/struck`, which the exit's `reach-anchor` waits on, so the critical
//! path performs the trigger three times.

use crate::common;

use common::assembly_fixture::*;
use delvec::compiler::emit::BuildOutput;
use delvec::compiler::registry::PrefabRegistry;
use delvec::compiler::registry::{FullEntityRegistry, FullItemRegistry};
use delvewright_dsl::rig::Rig;
use serde_json::{Value, json};

const NS: &str = "hello-world";

/// One emitted function's body.
pub fn function(out: &BuildOutput, name: &str) -> String {
    let path = format!("datapack/data/{NS}/function/{name}.mcfunction");
    String::from_utf8(
        out.get(&path)
            .unwrap_or_else(|| panic!("no `{name}` emitted"))
            .clone(),
    )
    .unwrap()
}

/// Every shipped function, concatenated.
pub fn all_functions(out: &BuildOutput) -> String {
    let mut s = String::new();
    for (path, bytes) in out {
        if path.starts_with("datapack/") && path.ends_with(".mcfunction") {
            s.push_str(std::str::from_utf8(bytes).unwrap());
            s.push('\n');
        }
    }
    s
}

// ---------------------------------------------------------------------------
// AC3 — emission
// ---------------------------------------------------------------------------

/// One root, one `block_display` per part each riding the root, one hitbox; one
/// function per clip frame with one `data merge` per part; one driver. Every
/// line of it was walked against `CommandTree::v1_21_11()` by `emit::build`,
/// which refuses an invalid line (`BuildFailure::Validation`).
#[test]
fn the_body_is_a_root_its_riding_parts_and_a_hitbox() {
    let out = build_fixture();
    let summon = function(&out, "asm_summon_limb");
    let count = |needle: &str| summon.lines().filter(|l| l.contains(needle)).count();
    assert_eq!(count("summon minecraft:item_display"), 1, "{summon}");
    assert_eq!(count("summon minecraft:block_display"), 3, "{summon}");
    assert_eq!(count("ride @e[tag=dw_asm_limb_p"), 3, "{summon}");
    for i in 0..3 {
        assert!(
            summon.contains(&format!(
                "ride @e[tag=dw_asm_limb_p{i},limit=1] mount @e[tag=dw_asm_limb_root,limit=1]"
            )),
            "{summon}"
        );
    }
    assert_eq!(count("summon minecraft:interaction"), 1, "{summon}");
    assert!(summon.contains("\"dw_asm_limb_hit\""), "{summon}");
    // One function per frame, one `data merge` per part in each.
    let r = rig();
    let frames: Vec<(usize, usize)> = r
        .clips
        .values()
        .enumerate()
        .flat_map(|(k, c)| (0..c.frames.len()).map(move |f| (k, f)))
        .collect();
    assert_eq!(frames.len(), r.frame_count());
    for (k, f) in frames {
        let body = function(&out, &format!("asm_frame_limb_{k}_{f}"));
        assert_eq!(
            body.lines()
                .filter(|l| l.contains("data merge entity @s"))
                .count(),
            3,
            "{body}"
        );
    }
    // One driver.
    let tick = function(&out, "tick");
    assert_eq!(
        tick.lines()
            .filter(|l| l.contains("function hello-world:asm_tick_limb"))
            .count(),
        1,
        "{tick}"
    );
    assert!(
        function(&out, "asm_apply_limb")
            .starts_with("$function hello-world:asm_frame_limb_$(c)_$(f)")
    );
}

/// `facing: north` turns every emitted translation's `x` and `z` against
/// `south` (a half turn about the mark), and leaves `y` alone.
#[test]
fn facing_turns_every_translation_about_the_mark() {
    let south = build_fixture();
    let q = quests_with(|q| assembly(q)["facing"] = json!("north"));
    let north = try_build(&campaign(&q), &prefabs_with(rig())).expect("builds");
    let translation = |out: &BuildOutput, f: &str| -> Vec<[f64; 3]> {
        function(out, f)
            .lines()
            .filter_map(|l| {
                let t = l.split("translation:[").nth(1)?.split(']').next()?;
                let v: Vec<f64> = t
                    .split(',')
                    .map(|x| x.trim_end_matches('f').parse().unwrap())
                    .collect();
                Some([v[0], v[1], v[2]])
            })
            .collect()
    };
    // `strike`'s last frame: the slab at [-1.5, 0, -1.5].
    let k = rig().clip_index("strike").unwrap();
    let s = translation(&south, &format!("asm_frame_limb_{k}_1"));
    let n = translation(&north, &format!("asm_frame_limb_{k}_1"));
    assert_eq!(s.len(), 3);
    for (a, b) in s.iter().zip(&n) {
        assert_eq!(b[0], -a[0], "x turns: {a:?} -> {b:?}");
        assert_eq!(b[1], a[1], "y stays: {a:?} -> {b:?}");
        assert_eq!(b[2], -a[2], "z turns: {a:?} -> {b:?}");
    }
    assert!(
        s.iter().zip(&n).any(|(a, b)| a != b),
        "facing moved nothing"
    );
}

/// Two builds are byte-identical (ADR-0006).
#[test]
fn two_builds_are_byte_identical() {
    assert_eq!(build_fixture(), build_fixture());
}

/// A changed frame translation moves a `data merge` line: the rig's numbers
/// are what ship, so the element is bound by perturbation (spec-0039).
#[test]
fn perturbing_a_frame_translation_moves_a_data_merge_line() {
    let base = build_fixture();
    let mut r = rig();
    r.clips.get_mut("idle").unwrap().frames[1][0].translation[0] += 0.25;
    let moved = try_build(&campaign(&quests()), &prefabs_with(r)).expect("builds");
    let k = rig().clip_index("idle").unwrap();
    let name = format!("asm_frame_limb_{k}_1");
    assert_ne!(function(&base, &name), function(&moved, &name));
    assert!(function(&moved, &name).contains("translation:[-0.2500f,0.1000f,-0.5000f]"));
}

// ---------------------------------------------------------------------------
// AC4 — hits
// ---------------------------------------------------------------------------

/// `strike-assembly` polls and clears the assembly's own hitbox, and its
/// bundle's three effects land in declared order in one function.
#[test]
fn a_strike_reads_and_clears_the_hitbox_and_counts_in_order() {
    let out = build_fixture();
    let tick = function(&out, "tick");
    assert!(
        tick.contains(
            "if entity @e[tag=dw_asm_limb_hit,nbt={attack:{}}] run function hello-world:trig_limb_struck"
        ),
        "{tick}"
    );
    assert!(
        tick.contains("execute as @e[tag=dw_asm_limb_hit] run data remove entity @s attack"),
        "{tick}"
    );
    let trig = function(&out, "trig_limb_struck");
    let at = |needle: &str| {
        trig.lines()
            .position(|l| l.contains(needle))
            .unwrap_or_else(|| panic!("no `{needle}` in:\n{trig}"))
    };
    let add = at("scoreboard players add #party dw.s_hits 1");
    let cue = at("function hello-world:asm_cue_limb_");
    let flag = at("scoreboard players set #party dw.f_struck 1");
    assert!(add < cue && cue < flag, "{trig}");
    assert!(
        trig.lines()
            .nth(cue)
            .unwrap()
            .contains("dw.s_hits matches 3..")
    );
}

/// `audience: presser` on a `strike-assembly` is admitted and dispatched as
/// the striker by `minecraft:player_hurt_entity` on the assembly's own hitbox,
/// with no tick poll and no `attack` clear (spec-0119); `at` on a
/// `strike-assembly` is `DW0194`.
#[test]
fn presser_on_a_strike_assembly_dispatches_as_the_striker_and_at_is_refused() {
    let q = quests_with(|q| {
        trigger(q)["audience"] = json!("presser");
        trigger(q)["once"] = json!(false);
    });
    let codes = validation_codes(&q, rig());
    assert!(!codes.iter().any(|(c, _, _)| c == "DW0427"), "{codes:?}");
    let out = try_build(&campaign(&q), &prefabs_with(rig()))
        .unwrap_or_else(|e| panic!("a presser blow on the limb builds: {e:?}"));
    let adv: serde_json::Value = serde_json::from_slice(
        out.get("datapack/data/hello-world/advancement/press_limb_struck.json")
            .expect("the press advancement"),
    )
    .unwrap();
    assert_eq!(
        adv["criteria"]["interact"]["trigger"],
        "minecraft:player_hurt_entity"
    );
    assert_eq!(
        adv["criteria"]["interact"]["conditions"]["entity"]["nbt"],
        "{Tags:[\"dw_asm_limb_hit\"]}"
    );
    let tick = function(&out, "tick");
    assert!(
        !tick.contains("run function hello-world:trig_limb_struck")
            && !tick.contains("run data remove entity @s attack"),
        "a presser blow is neither polled nor cleared: {tick}"
    );
    let q = quests_with(|q| trigger(q)["at"] = json!("anchor/exit"));
    let codes = validation_codes(&q, rig());
    assert!(
        codes
            .iter()
            .any(|(c, _, m)| c == "DW0194" && m.contains("assembly `assembly/limb`'s hitbox")),
        "{codes:?}"
    );
}

/// A `strike-assembly` on an assembly with no hitbox is `DW0936`.
#[test]
fn a_strike_on_an_assembly_with_no_hitbox_is_dw0936() {
    let q = quests_with(|q| {
        assembly(q).as_object_mut().unwrap().remove("hitbox");
    });
    let m = refusal(&q, rig(), "DW0936");
    assert!(m.contains("declares no `hitbox`"), "{m}");
}

// ---------------------------------------------------------------------------
// AC5 — the hitbox
// ---------------------------------------------------------------------------

/// Width 7 and height 23 are refused; width 6 and height 22 build.
#[test]
fn the_hitbox_bounds() {
    for (w, h, want) in [
        (7.0, 2.0, Some("DW0936")),
        (1.0, 23.0, Some("DW0936")),
        (6.0, 22.0, None),
    ] {
        let q = quests_with(|q| {
            assembly(q)["hitbox"] = json!({ "width": w, "height": h });
        });
        assert_eq!(build_code(&q, rig()).as_deref(), want, "{w} x {h}");
    }
}

/// A hitbox beside the parts is refused naming the cells they stand in.
#[test]
fn a_hitbox_off_the_parts_is_refused_naming_their_cells() {
    let q = quests_with(|q| {
        assembly(q)["hitbox"] = json!({ "width": 1.0, "height": 2.0, "offset": [3, 0, 0] });
    });
    let m = refusal(&q, rig(), "DW0936");
    assert!(m.contains("[5, 65, 8]") && m.contains("meets none"), "{m}");
}

/// The hitbox is in `compiler::eclipse`'s enumeration: a body posted on its
/// cell is `DW0359`.
#[test]
fn a_body_on_the_hitbox_is_dw0359() {
    let q = quests_with(|q| {
        q["content"]["actors"] = json!([
            { "id": "actor/watcher", "entity": "minecraft:villager", "anchor": "anchor/exit" }
        ]);
    });
    let m = refusal(&q, rig(), "DW0359");
    assert!(
        m.contains("assembly hitbox") || m.contains("assembly/limb"),
        "{m}"
    );
}

// ---------------------------------------------------------------------------
// AC6 — reach
// ---------------------------------------------------------------------------

/// A performed strike whose hitbox is out of every walkable eye's reach is
/// `DW0937`; the mark one cell lower builds. The bound is the constant
/// `DW0924` reads.
#[test]
fn a_performed_strike_out_of_reach_is_dw0937_and_one_cell_lower_is_not() {
    assert_eq!(delvec::compiler::strand::STRIKE_REACH, 3.0);
    // The strike is not this test's subject: a mark raised off the floor
    // lays its slab in the air, which the strike check refuses.
    let at = |dy: i32| {
        quests_with(|q| {
            assembly(q)["at"] = json!({ "anchor": "anchor/exit", "offset": [0, dy, 0] });
            assembly(q)["hitbox"] = json!({ "width": 1.0, "height": 2.0, "offset": [0, 2, 0] });
            assembly(q).as_object_mut().unwrap().remove("strikes");
        })
    };
    let m = refusal(&at(3), rig(), "DW0937");
    assert!(
        m.contains("trigger/limb-struck") && m.contains("3 blocks"),
        "{m}"
    );
    assert_eq!(build_code(&at(2), rig()), None);
}

// ---------------------------------------------------------------------------
// AC7 — the strike, end to end
// ---------------------------------------------------------------------------

/// Shape 1: a landing box one cell wider than the arming region's keep-out is
/// refused; the box inside it builds.
#[test]
fn shape_one_end_to_end() {
    let landing = |e: [u32; 3]| {
        quests_with(|q| {
            assembly(q)["strikes"]["while_in"]["extent"] = json!([0, 0, 0]);
            assembly(q)["strikes"]["pattern"][0]["on_land"][0]["in"]["extent"] = json!(e);
        })
    };
    let m = refusal(&landing([1, 0, 0]), rig(), "DW0938");
    assert!(m.contains("never wound up"), "{m}");
    assert_eq!(build_code(&landing([0, 0, 0]), rig()), None);
}

/// Shape 2: a strike clip whose last frame never comes down is refused naming
/// the cells; the clip that lays the slab builds.
#[test]
fn shape_two_end_to_end() {
    let q = quests_with(|q| {
        assembly(q)["strikes"]["pattern"][0]["strike"] = json!("windup");
    });
    let m = refusal(&q, rig(), "DW0938");
    assert!(
        m.contains("[5, 65, 8]") && m.contains("never comes down on"),
        "{m}"
    );
    assert_eq!(build_code(&quests(), rig()), None);
}

/// Defect 1 end to end: the same slab laid two courses above the floor hangs
/// over the head of anybody standing there. A floor-to-three-above band read
/// it as reaching them; it never comes down within a block of the floor, and
/// the build is refused naming the landing cell.
#[test]
fn a_limb_that_never_reaches_the_body_is_refused() {
    let q = quests_with(|q| {
        assembly(q)["at"] = json!({ "anchor": "anchor/exit", "offset": [0, 2, 0] });
        assembly(q)["hitbox"] = json!({ "width": 1.0, "height": 4.0, "offset": [0, -2, 0] });
    });
    let m = refusal(&q, rig(), "DW0938");
    assert!(
        m.contains("never comes down on") && m.contains("[5, 65, 8]"),
        "{m}"
    );
    assert!(m.contains("comes down on no standable cell"), "{m}");
}

/// The fixture rig with its strike laying a slab three wide and seven long,
/// centred on the mark, its length along z.
fn long_rig() -> Rig {
    let mut r = rig();
    let last = r
        .clips
        .get_mut("strike")
        .unwrap()
        .frames
        .last_mut()
        .unwrap();
    last[0].translation = [-1.5, 0.0, -3.5];
    last[0].scale = [3.0, 0.5, 7.0];
    r
}

/// Defect 2 end to end: a one-cell landing under a seven-long limb is refused
/// naming the cells it comes down on and does not catch; the landing along the
/// limb's line, one cell in from its ends, builds.
#[test]
fn a_one_cell_landing_under_a_long_limb_is_refused() {
    let m = refusal(&quests(), long_rig(), "DW0938");
    assert!(
        m.contains("comes down on") && m.contains("does not land on"),
        "{m}"
    );
    let along = quests_with(|q| {
        let l = &mut assembly(q)["strikes"]["pattern"][0]["on_land"][0]["in"];
        *l = json!({ "anchor": "anchor/exit", "extent": [0, 0, 2] });
        assembly(q)["strikes"]["while_in"] =
            json!({ "anchor": "anchor/exit", "extent": [2, 1, 7] });
    });
    assert_eq!(build_code(&along, long_rig()), None);
}

/// An aimed pattern: the root turns to the facing nearest its target before
/// the wind-up, one landing function per facing a player can draw, each
/// tagging the turned region's players once; the blow lands one cadence after
/// the strike's last frame is applied; the record states every facing.
#[test]
fn an_aimed_strike_turns_and_lands_per_facing() {
    let q = quests_with(|q| {
        assembly(q)["strikes"]["aim"] = json!({ "facings": 4 });
        assembly(q)["strikes"]["while_in"] =
            json!({ "anchor": "anchor/exit", "extent": [2, 1, 2] });
    });
    let out = match try_build(&campaign(&q), &prefabs_with(rig())) {
        Ok(o) => o,
        Err(e) => panic!("{e:?}"),
    };
    let begin = function(&out, "asm_begin_limb");
    assert!(
        begin.contains("facing entity @a[") && begin.contains("Rotation[0] 4"),
        "{begin}"
    );
    for k in 0..4 {
        assert!(
            begin.contains(&format!("function {NS}:asm_aim_limb_{k}")),
            "{begin}"
        );
        let land = function(&out, &format!("asm_land_limb_0_{k}"));
        assert!(land.contains("add dw_asm_limb_struck"), "{land}");
        assert!(land.contains("run damage @s 4 minecraft:generic"), "{land}");
    }
    assert!(
        function(&out, "asm_aim_limb_1")
            .starts_with("tp @e[tag=dw_asm_limb_root,limit=1] 5.5 65 8.5 -90 0"),
        "{}",
        function(&out, "asm_aim_limb_1")
    );
    let tick = function(&out, "asm_tick_limb");
    assert!(
        tick.contains("if score #asm_limb_t dw.sys >= #asm_limb_tpf dw.sys run function hello-world:asm_land_limb"),
        "{tick}"
    );
    let record: Value =
        serde_json::from_slice(out.get("validation/assembly.json").unwrap()).unwrap();
    assert_eq!(record["facings"], 4, "{record:#}");
    assert_eq!(record["strike_steps"][0]["facing_count"], 4);
}

/// A one-frame wind-up, a hold of 0 and a blow of 40 build green with no
/// warning about the assembly at all: no telegraph rule and no one-shot rule
/// crept in (spec-0016 §3, applied in spec-0082 §5.4).
#[test]
fn no_telegraph_or_damage_rule_end_to_end() {
    let q = quests_with(|q| {
        let step = &mut assembly(q)["strikes"]["pattern"][0];
        step["windup"] = json!("retract");
        step["hold"] = json!(0);
        step["on_land"][0]["amount"] = json!(40);
    });
    assert_eq!(rig().clips["retract"].frames.len(), 1);
    let (out, warnings) = try_build_warned(&campaign(&q), &prefabs_with(rig())).expect("builds");
    for w in &warnings {
        assert!(
            !w.message.contains("assembly") && !w.code.starts_with("DW093"),
            "a finding about the blow: {} {}",
            w.code,
            w.message
        );
    }
    let record: Value =
        serde_json::from_slice(out.get("validation/assembly.json").unwrap()).unwrap();
    assert_eq!(record["strike_steps"][0]["hold"], 0);
    assert_eq!(record["strike_steps"][0]["amounts"], json!([40]));
    assert_eq!(record["strike_steps"][0]["windup_ticks"], 1);
}

// ---------------------------------------------------------------------------
// the path, the record and the suite
// ---------------------------------------------------------------------------

/// The count is three performances, after the beat that spawns the thing, each
/// naming the assembly and standing at its mark.
#[test]
fn the_path_strikes_three_times_after_the_spawn() {
    let out = build_fixture();
    let cp: Value = serde_json::from_slice(out.get("critical-path.json").unwrap()).unwrap();
    let steps = cp["steps"].as_array().unwrap();
    let talk = steps
        .iter()
        .position(|s| crate::common::id_of(s) == Some("obj/talk"))
        .unwrap();
    let strikes: Vec<usize> = steps
        .iter()
        .enumerate()
        .filter(|(_, s)| crate::common::kind_of(s) == "trigger")
        .map(|(i, _)| i)
        .collect();
    // The bot's witness of the blow stands between the spawn and the first
    // strike: struck on the landing cell, spared outside the arming region.
    assert_eq!(strikes, vec![talk + 3, talk + 4, talk + 5], "{cp:#}");
    let (struck, spared) = (&steps[talk + 1], &steps[talk + 2]);
    assert_eq!(struck["action"], "witness-strike");
    assert_eq!(struck["expect"], "struck");
    assert_eq!(struck["pos"], json!([5, 65, 8]));
    assert_eq!(struck["amount"], 4);
    assert_eq!(spared["expect"], "spared");
    assert_eq!(struck["window_ticks"], spared["window_ticks"]);
    // Format 23 (spec-0150 §5): each is a `perform` step whose act is a
    // blow on the assembly's hitbox, which stands on its mark.
    for i in strikes {
        assert_eq!(steps[i]["action"], "perform");
        let blows = crate::common::inputs_of(&steps[i], "strike-body");
        assert_eq!(blows.len(), 1, "{}", steps[i]);
        let t = &blows[0]["target"];
        assert_eq!(t["body"], "@e[type=minecraft:interaction,tag=dw_asm_limb]");
        assert_eq!(t["at"], json!([5.5, 65.0, 8.5]), "{}", steps[i]);
        assert!(steps[i].get("anchor").is_none());
    }
}

/// The staging record states the step's numbers beside its caught cells.
#[test]
fn the_staging_record_states_the_blow() {
    let out = build_fixture();
    let record: Value =
        serde_json::from_slice(out.get("validation/assembly.json").unwrap()).unwrap();
    assert_eq!(record["declared"], 1);
    assert_eq!(record["parts"], 3);
    assert_eq!(record["hitboxes"], 1);
    let step = &record["strike_steps"][0];
    assert_eq!(step["windup_ticks"], 3);
    assert_eq!(step["hold"], 10);
    // Two frames at one tick: applied on tick 2, drawn whole on tick 3.
    assert_eq!(step["strike_ticks"], 3);
    assert_eq!(step["facing_count"], 1);
    assert_eq!(step["facings"][0]["stand"], json!([5, 65, 8]));
    assert_eq!(step["amounts"], json!([4]));
    assert_eq!(step["caught"].as_array().unwrap().len(), 9, "{record:#}");
}

/// The suite carries the three templates, and the spawn template counts the
/// root's passengers against the part count.
#[test]
fn the_generated_packtests() {
    let out = build_fixture();
    let t = |n: &str| {
        String::from_utf8(
            out.get(&format!("packtest-datapack/data/{NS}/test/{n}.mcfunction"))
                .unwrap_or_else(|| panic!("no `{n}` template"))
                .clone(),
        )
        .unwrap()
    };
    let spawn = t("asm_spawn_limb");
    assert!(spawn.contains("on passengers run scoreboard players add #asmn_limb dw.sys 1"));
    assert!(spawn.contains("assert score #asmn_limb dw.sys matches 3"));
    let hits = t("asm_hits_limb_limb_struck");
    assert!(hits.contains("{attack:{player:[I;0,0,0,1],timestamp:0L}}"));
    assert!(hits.contains("assert score #party dw.s_hits matches 1"));
    let k = rig().clip_index("retract").unwrap();
    assert!(hits.contains(&format!("assert score #asm_limb_clip dw.sys matches {k}")));
    let land = t("asm_land_limb");
    assert!(land.contains("assert score #asm_limb_lands dw.sys matches 1"));
}

// ---------------------------------------------------------------------------
// AC2 — the rig, at validation
// ---------------------------------------------------------------------------

/// A strike step's own pace: its wind-up and strike play as emitted clips
/// after the rig's own, at the step's cadence, and the record times the
/// wind-up and the landing by it; a cadence outside the rig's bounds is
/// `DW0935` naming the field.
#[test]
fn a_strike_step_sets_its_own_pace() {
    let q = quests_with(|q| {
        assembly(q)["strikes"]["pattern"][0]["ticks_per_frame"] = json!(4);
    });
    let out = match try_build(&campaign(&q), &prefabs_with(rig())) {
        Ok(o) => o,
        Err(e) => panic!("{e:?}"),
    };
    // The rig has four clips (0..=3); the paced wind-up is 4, the strike 5.
    let begin = function(&out, "asm_begin_limb");
    assert!(
        begin.contains("function hello-world:asm_play_limb_4"),
        "{begin}"
    );
    assert!(
        function(&out, "asm_swing_limb").contains("function hello-world:asm_play_limb_5"),
        "{}",
        function(&out, "asm_swing_limb")
    );
    assert!(
        function(&out, "asm_play_limb_4").contains("#asm_limb_tpf dw.sys 4"),
        "{}",
        function(&out, "asm_play_limb_4")
    );
    assert!(
        function(&out, "asm_frame_limb_5_1").contains("interpolation_duration:4,"),
        "{}",
        function(&out, "asm_frame_limb_5_1")
    );
    let record: Value =
        serde_json::from_slice(out.get("validation/assembly.json").unwrap()).unwrap();
    // Two frames each: applied on tick 5, the strike drawn whole on tick 9.
    assert_eq!(record["strike_steps"][0]["windup_ticks"], 5);
    assert_eq!(record["strike_steps"][0]["strike_ticks"], 9);
    for tpf in [0, 21] {
        let q = quests_with(|q| {
            assembly(q)["strikes"]["pattern"][0]["ticks_per_frame"] = json!(tpf);
        });
        let codes = validation_codes(&q, rig());
        assert!(
            codes.iter().any(|(c, p, _)| c == "DW0935"
                && p == "/content/assemblies/0/strikes/pattern/0/ticks_per_frame"),
            "{tpf}: {codes:?}"
        );
    }
}

/// Each structural defect of the rig is `DW0935` naming its field, and a clip
/// the rig lacks is `DW0935` listing the clips.
#[test]
fn a_broken_rig_is_dw0935_naming_the_field() {
    let refused = |r: Rig, field: &str| {
        let codes = validation_codes(&quests(), r);
        assert!(
            codes
                .iter()
                .any(|(c, _, m)| c == "DW0935" && m.contains(field)),
            "{field}: {codes:?}"
        );
    };
    let mut r = rig();
    r.parts[1].block = "minecraft:not_a_block".into();
    refused(r, "/parts/1/block");
    let mut r = rig();
    r.clips.get_mut("idle").unwrap().frames[0].pop();
    refused(r, "/clips/idle/frames/0");
    let mut r = rig();
    r.clips.get_mut("windup").unwrap().frames[1][2].scale = [1.0, 0.0, 1.0];
    refused(r, "/clips/windup/frames/1/2");
    for tpf in [0, 21] {
        let mut r = rig();
        r.clips.get_mut("strike").unwrap().ticks_per_frame = tpf;
        refused(r, "/clips/strike/ticks_per_frame");
    }
    let q = quests_with(|q| assembly(q)["initial"] = json!("fly"));
    let codes = validation_codes(&q, rig());
    assert!(
        codes.iter().any(|(c, p, m)| c == "DW0935"
            && p.ends_with("/initial")
            && m.contains("`idle`, `retract`, `strike`, `windup`")),
        "{codes:?}"
    );
    let q = quests_with(|q| trigger(q)["effects"][1]["clip"] = json!("fly"));
    assert!(
        validation_codes(&q, rig())
            .iter()
            .any(|(c, p, _)| c == "DW0935" && p.ends_with("/clip")),
        "{:?}",
        validation_codes(&q, rig())
    );
    let codes = validation_codes(&quests(), rig());
    assert!(codes.iter().all(|(c, _, _)| c != "DW0935"), "{codes:?}");
}

/// A rig the library does not hold is `DW0935`.
#[test]
fn a_missing_rig_is_dw0935() {
    let codes = common::validation_diagnostics(
        &campaign(&quests()),
        &FullItemRegistry::v1_21_11(),
        &PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap(),
        &FullEntityRegistry::v1_21_11(),
    );
    assert!(
        codes
            .iter()
            .any(|d| d.code == "DW0935" && d.message.contains("rigs/limb/rig.json")),
        "{codes:?}"
    );
}

// ---------------------------------------------------------------------------
// AC2 / AC10 — the command line
// ---------------------------------------------------------------------------

const BIN: &str = env!("CARGO_BIN_EXE_delvec");

/// A library directory holding only `rigs/limb/rig.json` (written from `r`).
fn rig_library(name: &str, r: &Rig) -> std::path::PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    let rigs = dir.join("rigs").join("limb");
    std::fs::create_dir_all(&rigs).unwrap();
    std::fs::write(
        rigs.join("rig.json"),
        serde_json::to_string_pretty(r).unwrap(),
    )
    .unwrap();
    dir
}

fn run(args: &[&str]) -> std::process::Output {
    std::process::Command::new(BIN)
        .args(args)
        .output()
        .expect("run delvec")
}

/// `delvec rig describe` prints the parts, every clip with its length in ticks
/// and per clip its last-frame footprint; two runs are byte-identical.
#[test]
fn rig_describe_prints_the_rig_and_is_deterministic() {
    let lib = rig_library("assembly_rig_describe", &rig());
    let lib = lib.to_str().unwrap();
    let a = run(&["--prefabs", lib, "rig", "describe", "rig/limb"]);
    let b = run(&["--prefabs", lib, "rig", "describe", "rig/limb"]);
    assert_eq!(
        a.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&a.stderr)
    );
    assert_eq!(a.stdout, b.stdout);
    let text = String::from_utf8(a.stdout).unwrap();
    assert!(
        text.contains("rig rig/limb: 3 part(s), 4 clip(s)"),
        "{text}"
    );
    assert!(
        text.contains("clip strike: 2 frame(s) every 1 tick(s), 2 tick(s)"),
        "{text}"
    );
    // The strike's last frame: the 3 x 3 slab round the mark.
    assert!(
        text.contains(
            "last-frame footprint, 10 cell(s) relative to the mark: [-1, 0, -1] [-1, 0, 0] [-1, 0, 1] [0, 0, -1] [0, 0, 0]"
        ),
        "{text}"
    );
    // `--facing` turns the footprint: a part one cell in front faces behind.
    let mut r = rig();
    r.clips.get_mut("retract").unwrap().frames[0][0].translation = [-0.5, 0.0, 1.5];
    let lib = rig_library("assembly_rig_describe_facing", &r);
    let north = run(&[
        "--prefabs",
        lib.to_str().unwrap(),
        "rig",
        "describe",
        "rig/limb",
        "--facing",
        "north",
    ]);
    let text = String::from_utf8(north.stdout).unwrap();
    assert!(text.contains("facing north"), "{text}");
    assert!(text.contains("[0, 0, -2]"), "{text}");
}

/// A rig that breaks a rule is refused with `DW0935` naming the field; a rig
/// the library does not hold is refused too.
#[test]
fn rig_describe_refuses_a_broken_or_missing_rig() {
    let mut r = rig();
    r.clips.get_mut("idle").unwrap().ticks_per_frame = 21;
    let lib = rig_library("assembly_rig_describe_broken", &r);
    let out = run(&[
        "--prefabs",
        lib.to_str().unwrap(),
        "rig",
        "describe",
        "rig/limb",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        said.contains("DW0935") && said.contains("/clips/idle/ticks_per_frame"),
        "{said}"
    );
    let out = run(&[
        "--prefabs",
        lib.to_str().unwrap(),
        "rig",
        "describe",
        "rig/absent",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        said.contains("DW0935") && said.contains("rigs/absent/rig.json"),
        "{said}"
    );
}

/// The binding line is printed on every build: zeroes on a campaign with no
/// assembly, one assembly on the fixture.
#[test]
fn the_binding_line_is_printed_on_every_build() {
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("assembly_binding_line");
    let _ = std::fs::remove_dir_all(&tmp);
    // The primary without the element: hello-world as shipped.
    let plain = run(&[
        "--prefabs",
        common::prefabs_dir().to_str().unwrap(),
        "build",
        common::hello_world_dir().to_str().unwrap(),
        "-o",
        tmp.join("plain-out").to_str().unwrap(),
    ]);
    assert_eq!(
        plain.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&plain.stderr)
    );
    assert!(
        String::from_utf8_lossy(&plain.stderr).contains(
            "assembly binding: 0 assembl(ies) declared, 0 part(s), 0 clip(s), 0 hitbox(es) \
             examined, 0 strike step(s) checked over 0 facing(s) and 0 locked cell(s), 0 refused"
        ),
        "{}",
        String::from_utf8_lossy(&plain.stderr)
    );
    // The fixture: a library with the rig, a campaign directory with the
    // assembly.
    let lib = tmp.join("prefabs");
    common::copy_dir_all(&common::prefabs_dir(), &lib);
    let rigs = lib.join("rigs").join("limb");
    std::fs::create_dir_all(&rigs).unwrap();
    std::fs::write(
        rigs.join("rig.json"),
        serde_json::to_string(&rig()).unwrap(),
    )
    .unwrap();
    let dir = tmp.join("campaign");
    std::fs::create_dir_all(&dir).unwrap();
    for f in common::STAGE_FILES {
        std::fs::copy(common::hello_world_dir().join(f), dir.join(f)).unwrap();
    }
    std::fs::write(dir.join("quests.json"), quests().to_string()).unwrap();
    let with = run(&[
        "--prefabs",
        lib.to_str().unwrap(),
        "build",
        dir.to_str().unwrap(),
        "-o",
        tmp.join("out").to_str().unwrap(),
    ]);
    let err = String::from_utf8_lossy(&with.stderr);
    assert_eq!(with.status.code(), Some(0), "{err}");
    assert!(
        err.contains(
            "assembly binding: 1 assembl(ies) declared, 3 part(s), 4 clip(s), 1 hitbox(es) \
             examined, 1 strike step(s) checked over 1 facing(s) and 0 locked cell(s), 0 \
             refused"
        ),
        "{err}"
    );
    assert!(
        err.contains("assembly cost: 3 display part(s) in all"),
        "{err}"
    );
}

/// The press ledger (`DW0426`'s artifact) records a `strike-assembly` as a
/// press resolved to the assembly's hitbox, so the strike is counted where
/// every other click is.
#[test]
fn the_press_ledger_records_the_strike_on_the_hitbox() {
    let out = build_fixture();
    let v: Value =
        serde_json::from_slice(out.get("validation/press-bodies.json").unwrap()).unwrap();
    // The strike and its `not_yet` answer (spec-0117) both ride the hitbox.
    assert_eq!(v["examined"], 2, "{v:#}");
    assert_eq!(v["presses"][0]["trigger"], "trigger/limb-struck");
    assert_eq!(
        v["presses"][1]["trigger"],
        "trigger/dw-answer-trig-limb-struck-not-yet"
    );
    assert!(
        v["presses"][0]["body"]
            .as_str()
            .unwrap()
            .contains("rides assembly `assembly/limb`'s hitbox, 1 x 2 standing on [5, 65, 8]"),
        "{v:#}"
    );
}

// ---------------------------------------------------------------------------
// spec-0094 — a strike locks where the player stands
// ---------------------------------------------------------------------------

/// The fixture rig with two more strikes: `near` lays the first part along
/// the floor one to four cells in front of the mark, `far` three to seven;
/// the other two parts stay on the mark.
fn reaching_rig() -> Rig {
    let mut r = rig();
    let pose = |from: f64, to: f64| {
        let mut f = r.clips["strike"].frames.last().unwrap().clone();
        f[0].translation = [-0.5, 0.0, from];
        f[0].scale = [1.0, 0.3, to - from];
        f
    };
    let first = r.clips["strike"].frames[0].clone();
    let (near, far) = (pose(1.0, 4.0), pose(3.0, 7.0));
    for (name, last) in [("near", near), ("far", far)] {
        let mut c = r.clips["strike"].clone();
        c.frames = vec![first.clone(), last];
        r.clips.insert(name.to_string(), c);
    }
    r
}

/// The fixture's thing moved to the room's west wall, facing east, locking
/// onto whoever is nearest in the 3 × 3 round the exit with `near`, then
/// `far`; its blow derived.
fn locked_quests() -> Value {
    quests_with(|q| {
        // The thing stands round the doorway's corner from the keeper's post,
        // out of his sight: the party steps into the room first, and strikes
        // it from there (spec-0104 §4 — an act is in sight of where the party
        // stands).
        let quest = &mut q["content"]["quests"][0];
        quest["objectives"].as_array_mut().unwrap().insert(
            1,
            json!({ "type": "reach-anchor", "id": "obj/step-in", "anchor": "anchor/exit",
                    "radius": 1, "after": ["obj/talk"],
                    "title": "Go through the door", "hint": "Past the keeper.",
                    "happening": { "verb": "arrives", "text": "the party steps in" } }),
        );
        quest["objectives"][2]["after"] = json!(["obj/step-in"]);
        quest["on_objective_complete"]["obj/step-in"] = json!([{ "type": "set-flag", "flag": "flag/stepped-in",
                     "happening": { "verb": "learns", "text": "the room is open" } }]);
        trigger(q)["requires_flags"] = json!(["flag/stepped-in"]);
        let a = assembly(q);
        a["at"] = json!({ "anchor": "anchor/exit", "offset": [-4, 0, 0] });
        a["facing"] = json!("east");
        a["strikes"]["while_in"] = json!({ "anchor": "anchor/exit", "extent": [3, 1, 1] });
        let step = &mut a["strikes"]["pattern"][0];
        step["strike"] = json!("near");
        step["lock"] = json!({
            "within": { "anchor": "anchor/exit", "extent": [1, 0, 1] },
            "pick": "nearest",
            "reaches": ["far"]
        });
        step["on_land"] = json!([{ "type": "damage", "amount": 4 }]);
    })
}

/// A locked step chooses its target from the mark, reads its feet cell into
/// the lock region's frame, dispatches on it to one function per cell of the
/// region — each turning the root to the yaw proved for it — and swings and
/// lands with the pose and the landing proved there; a step locked onto a
/// region winds up only while somebody is in it. Every line was walked
/// against the pinned command tree by the build.
#[test]
fn a_locked_strike_turns_to_the_cell_it_locks() {
    let out = match try_build(&campaign(&locked_quests()), &prefabs_with(reaching_rig())) {
        Ok(o) => o,
        Err(e) => panic!("{e:?}"),
    };
    let lock = function(&out, "asm_lock_limb_0");
    assert!(
        lock.contains("tag @a[x=4,dx=2,y=65,dy=0,z=7,dz=2,tag=!dw_cutscene] add dw_asm_limb_target_c")
            && lock.contains("execute positioned 1.5 65 8.5 run tag @a[tag=dw_asm_limb_target_c,sort=nearest,limit=1]")
            && lock.contains("data get entity @a[tag=dw_asm_limb_target,limit=1] Pos[0]")
            && lock.contains("function hello-world:asm_lockat_limb_0 with storage dw:asm limb"),
        "{lock}"
    );
    assert_eq!(
        function(&out, "asm_lockat_limb_0"),
        "$function hello-world:asm_lockc_limb_0_$(l0)_$(l1)_$(l2)\n"
    );
    let cells: Vec<&String> = out
        .keys()
        .filter(|k| k.contains("/function/asm_lockc_limb_0_"))
        .collect();
    assert_eq!(cells.len(), 9, "one per cell of the 3 x 1 x 3 region");
    // The exit's own cell is straight ahead; the cell north of it turned.
    assert!(
        function(&out, "asm_lockc_limb_0_1_0_1")
            .starts_with("tp @e[tag=dw_asm_limb_root,limit=1] 1.5 65 8.5 0 0\n"),
        "{}",
        function(&out, "asm_lockc_limb_0_1_0_1")
    );
    assert!(
        !function(&out, "asm_lockc_limb_0_1_0_0").contains(" 8.5 0 0\n"),
        "{}",
        function(&out, "asm_lockc_limb_0_1_0_0")
    );
    assert!(function(&out, "asm_begin_limb").contains("function hello-world:asm_lock_limb_0"));
    assert_eq!(
        function(&out, "asm_swingat_limb"),
        "$function hello-world:asm_play_limb_$(r)\n"
    );
    assert!(function(&out, "asm_swing_limb").contains("asm_swingat_limb with storage dw:asm limb"));
    assert_eq!(
        function(&out, "asm_landat_limb_0"),
        "$function hello-world:asm_land_limb_0_$(q)\n"
    );
    let land = function(&out, "asm_land_limb_0_0");
    assert!(land.contains("run damage @s 4 minecraft:generic"), "{land}");
    let tick = function(&out, "asm_tick_limb");
    assert!(
        tick.contains("if score #asm_limb_armed dw.sys matches 1 if score #asm_limb_step dw.sys matches 0 if entity @a[x=4,dx=2,y=65,dy=0,z=7,dz=2,tag=!dw_cutscene] run function hello-world:asm_begin_limb"),
        "{tick}"
    );
    let record: Value =
        serde_json::from_slice(out.get("validation/assembly.json").unwrap()).unwrap();
    assert_eq!(record["locks"], 9, "{record:#}");
    assert_eq!(record["strike_steps"][0]["locked"], true);
    let clips: Vec<&str> = record["strike_steps"][0]["facings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["clip"].as_str().unwrap())
        .collect();
    assert!(
        clips.contains(&"near") && clips.contains(&"far"),
        "{clips:?}"
    );
    // The bot witnesses the lock on two cells a turn apart, then is spared.
    let path: Value = serde_json::from_slice(out.get("critical-path.json").unwrap()).unwrap();
    let w: Vec<&Value> = path["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["action"] == "witness-strike")
        .collect();
    assert_eq!(
        w.iter()
            .map(|s| s["expect"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["struck", "struck", "spared"]
    );
    assert_ne!(w[0]["yaw"], w[1]["yaw"]);
    // Two builds are byte-identical (ADR-0006).
    let again = try_build(&campaign(&locked_quests()), &prefabs_with(reaching_rig())).unwrap();
    assert_eq!(out, again);
    // The generated suite drives the dispatch with proved cells.
    let t = out
        .get("packtest-datapack/data/hello-world/test/asm_lock_limb_0.mcfunction")
        .expect("the lock template");
    let t = std::str::from_utf8(t).unwrap();
    assert!(t.contains("function hello-world:asm_lockat_limb_0 with storage dw:asm limb"));
}

/// Without `far` the cells only it reaches are `DW0968`, named; a lock region
/// past `while_in` is `DW0968`.
#[test]
fn a_lock_that_cannot_strike_where_it_locks_is_dw0968() {
    let q = quests_with(|q| *q = locked_quests());
    let mut no_far = q.clone();
    assembly(&mut no_far)["strikes"]["pattern"][0]["lock"]["reaches"] = json!([]);
    let m = refusal(&no_far, reaching_rig(), "DW0968");
    assert!(m.contains("[6, 65, 8]") && !m.contains("[4, 65, 8]"), "{m}");
    let mut past = q;
    assembly(&mut past)["strikes"]["pattern"][0]["lock"]["within"]["extent"] = json!([4, 0, 1]);
    let m = refusal(&past, reaching_rig(), "DW0968");
    assert!(m.contains("outside the arming region"), "{m}");
    assert_eq!(build_code(&locked_quests(), reaching_rig()), None);
}

/// A locked blow with its own box, a nested one, and a lock in an aimed
/// pattern are `DW0969`; a reach the rig lacks is `DW0935`; `arm-strikes` on a
/// thing with no `strikes` is `DW0970`.
#[test]
fn the_lock_shape_and_arming_refusals() {
    let has = |q: &Value, code: &str, at: &str| {
        let d = validation_codes(q, reaching_rig());
        assert!(
            d.iter().any(|(c, p, _)| c == code && p.ends_with(at)),
            "{code} at {at}: {d:?}"
        );
    };
    let mut boxed = locked_quests();
    assembly(&mut boxed)["strikes"]["pattern"][0]["on_land"][0]["in"] =
        json!({ "anchor": "anchor/exit", "extent": [0, 0, 0] });
    has(&boxed, "DW0969", "/on_land/0/in");
    let mut nested = locked_quests();
    assembly(&mut nested)["strikes"]["pattern"][0]["on_land"] = json!([{
        "type": "sequence",
        "steps": [{ "at_ticks": 0, "effects": [{ "type": "damage", "amount": 4 }] }]
    }]);
    has(&nested, "DW0969", "/on_land/0/steps/0/effects/0");
    let mut aimed = locked_quests();
    assembly(&mut aimed)["strikes"]["aim"] = json!({ "facings": 4 });
    has(&aimed, "DW0969", "/pattern/0/lock");
    let mut missing = locked_quests();
    assembly(&mut missing)["strikes"]["pattern"][0]["lock"]["reaches"] = json!(["fly"]);
    has(&missing, "DW0935", "/lock/reaches/0");
    let mut idle = locked_quests();
    assembly(&mut idle)
        .as_object_mut()
        .unwrap()
        .remove("strikes");
    trigger(&mut idle)["effects"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "type": "arm-strikes", "assembly": "assembly/limb" }));
    has(&idle, "DW0970", "/assembly");
    assert!(
        validation_codes(&locked_quests(), reaching_rig()).is_empty(),
        "{:?}",
        validation_codes(&locked_quests(), reaching_rig())
    );
}

/// A clip the story plays stands the pattern down: the cue writes `armed`
/// 0, every begin line reads it, and `arm-strikes` — the only other writer
/// besides the summon — writes 1. The suite drives it on the pinned server
/// (`asm_hold_<s>`): no wind-up over the cue with a body in the region, one
/// after the re-arm.
#[test]
fn a_clip_the_story_plays_holds_until_the_pattern_is_rearmed() {
    let q = quests_with(|q| {
        trigger(q)["effects"]
            .as_array_mut()
            .unwrap()
            .push(json!({ "type": "arm-strikes", "assembly": "assembly/limb",
                          "when": { "requires_state": [ { "state": "state/hits", "op": "at-least", "value": 9 } ] } }));
    });
    let out = try_build(&campaign(&q), &prefabs_with(rig())).expect("builds");
    let k = rig().clip_index("retract").unwrap();
    let cue = function(&out, &format!("asm_cue_limb_{k}"));
    assert!(
        cue.contains("scoreboard players set #asm_limb_armed dw.sys 0"),
        "{cue}"
    );
    let tick = function(&out, "asm_tick_limb");
    let begins: Vec<&str> = tick
        .lines()
        .filter(|l| l.contains("asm_begin_limb"))
        .collect();
    assert!(!begins.is_empty());
    assert!(
        begins
            .iter()
            .all(|l| l.contains("if score #asm_limb_armed dw.sys matches 1")),
        "{tick}"
    );
    assert_eq!(
        function(&out, "asm_rearm_limb"),
        "scoreboard players set #asm_limb_armed dw.sys 1\nscoreboard players set #asm_limb_step dw.sys 0\n"
    );
    assert!(all_functions(&out).contains("function hello-world:asm_rearm_limb"));
    assert!(
        function(&out, "asm_summon_limb")
            .contains("scoreboard players set #asm_limb_armed dw.sys 1")
    );
    let t = out
        .get("packtest-datapack/data/hello-world/test/asm_hold_limb.mcfunction")
        .expect("the hold template");
    let t = std::str::from_utf8(t).unwrap();
    let cue_at = t.find("asm_cue_limb_").unwrap();
    let rearm_at = t.find("asm_rearm_limb").unwrap();
    assert!(cue_at < rearm_at, "{t}");
    assert!(
        t.contains("assert score #asm_limb_sm dw.sys matches 0"),
        "{t}"
    );
    assert!(
        t.contains("assert score #asm_limb_sm dw.sys matches 1"),
        "{t}"
    );
}

/// An aimed wind-up chooses its target from the mark: no selector both
/// states the arming box and sorts.
#[test]
fn an_aimed_wind_up_chooses_its_target_from_the_mark() {
    let q = quests_with(|q| {
        assembly(q)["strikes"]["aim"] = json!({ "facings": 4 });
        assembly(q)["strikes"]["while_in"] =
            json!({ "anchor": "anchor/exit", "extent": [2, 1, 2] });
    });
    let out = try_build(&campaign(&q), &prefabs_with(rig())).expect("builds");
    let begin = function(&out, "asm_begin_limb");
    assert!(
        begin.contains("execute positioned 5.5 65 8.5 run tag @a[tag=dw_asm_limb_target_c,sort=nearest,limit=1] add dw_asm_limb_target"),
        "{begin}"
    );
    assert!(
        begin.contains("facing entity @a[tag=dw_asm_limb_target,limit=1] feet"),
        "{begin}"
    );
    assert!(
        begin
            .lines()
            .all(|l| !(l.contains("x=") && l.contains("sort="))),
        "{begin}"
    );
}

/// spec-0110 §5.8: every display the summon stands — the root and each part —
/// carries one `view_range`, the derived floor for an assembly no shot frames.
#[test]
fn every_display_of_an_assembly_carries_its_view_range() {
    let out = common::assembly_fixture::build_fixture();
    let key = out
        .keys()
        .find(|k| k.ends_with("/asm_summon_limb.mcfunction"))
        .expect("the limb's summon");
    let body = String::from_utf8(out[key].clone()).unwrap();
    let displays: Vec<&str> = body
        .lines()
        .filter(|l| {
            l.starts_with("summon minecraft:item_display")
                || l.starts_with("summon minecraft:block_display")
        })
        .collect();
    assert_eq!(displays.len(), 4, "root + 3 parts");
    assert!(
        displays.iter().all(|l| l.contains("view_range:1.00f")),
        "{displays:#?}"
    );
}

/// The fixture with the limb brought by a `when` trigger on `tests` instead of
/// by the talk, built: the firings of its summon's rows, and the bodies the
/// written load world holds.
fn brought_by_a_condition(tests: Value) -> (Vec<Value>, u64) {
    let q = quests_with(|q| {
        let c = &mut q["content"];
        let talk = c["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap();
        let spawn = talk.pop().unwrap();
        assert_eq!(spawn["type"], "spawn-assembly");
        c["conditions"] = json!([{ "id": "condition/there", "subject": "party", "test": tests }]);
        c["triggers"].as_array_mut().unwrap().push(json!({
            "id": "trigger/there", "once": true,
            "on": { "on": "when", "condition": "condition/there" },
            "effects": [spawn]
        }));
    });
    let out = try_build(&campaign(&q), &prefabs_with(rig())).expect("builds");
    let read = |p: &str| -> Value { serde_json::from_slice(&out[p]).unwrap() };
    let fired: Vec<Value> = read("validation/placed.json")["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["function"] == "asm_summon_limb")
        .map(|r| r["fired"].clone())
        .collect();
    let load = read("validation/review-frames.json")["worlds"]
        .as_array()
        .unwrap()
        .iter()
        .find(|w| w["key"] == "at-load")
        .expect("the load world")["entities"]
        .as_u64()
        .unwrap();
    (fired, load)
}

/// **What fires by itself as the world loads stands in the written load
/// world**: an assembly a `when` trigger brings on an NPC that stands from
/// setup is there with nobody playing. One whose condition also asks for a
/// player is not.
#[test]
fn an_assembly_a_condition_true_at_load_brings_stands_in_the_load_world() {
    let (at_load, with) = brought_by_a_condition(json!(["if entity {{body:npc/keeper}}"]));
    assert!(!at_load.is_empty());
    assert!(at_load.iter().all(|f| f == "setup"), "{at_load:?}");
    let (played, without) =
        brought_by_a_condition(json!(["if entity {{body:npc/keeper}}", "if entity @a"]));
    assert_eq!(played.len(), at_load.len());
    assert!(
        played.iter().all(|f| f.get("unforced").is_some()),
        "{played:?}"
    );
    // The root, its three parts and the hitbox.
    assert_eq!(with, without + 5);
}
