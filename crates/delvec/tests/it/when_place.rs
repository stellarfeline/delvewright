//! Where a `when` objective happens, for guidance (spec-0154): the compass
//! aims at the anchor, the person or the nearest living body its `where`
//! names, `compass` and `highlight` work on it as on the other kinds, nothing
//! but guidance reads it, and the build lists every followed objective the
//! compass has nothing to point at for.
//!
//! Every campaign is the keep-trial fixture with one `when` objective,
//! `obj/hush`, opened once its guard is down.

use crate::common;
use crate::guidance_followed::{load, try_build};
use crate::when_objective::{IN_KEEP, out, when_campaign};

use std::path::PathBuf;

use delvec::compiler::emit::BuildOutput;
use delvec::compiler::notes;
use delvec::compiler::promise;
use serde_json::{Value, json};

/// keep-trial with `obj/hush` carrying `fields`, and a second wave beside its
/// guard so that `waves` has two to name.
fn hush(name: &str, fields: &Value) -> PathBuf {
    let text = std::fs::read_to_string(common::keep_trial_dir().join("quests.json")).unwrap();
    let mut q: Value = serde_json::from_str(&text).unwrap();
    let c = &mut q["content"];
    let mut late = c["waves"][0].clone();
    late["id"] = json!("wave/late");
    late["anchor"] = json!("anchor/objective");
    c["waves"].as_array_mut().unwrap().push(late);
    c["quests"][0]["on_objective_complete"]["obj/talk"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "type": "spawn-wave", "wave": "wave/late",
            "happening": { "text": "wave/late arrives", "verb": "arrives" }
        }));
    c["conditions"] = json!([{
        "id": "condition/quiet", "subject": "party",
        "test": ["if score {{score:flag/cleared}} matches 1"]
    }]);
    let mut o = json!({
        "type": "when", "id": "obj/hush", "after": ["obj/slay"],
        "condition": "condition/quiet",
        "title": "Hear the keep fall quiet", "hint": "The guard is down.",
        "happening": { "text": "the keep falls quiet", "verb": "learns" }
    });
    for (k, v) in fields.as_object().unwrap() {
        o[k] = v.clone();
    }
    c["quests"][1]["objectives"]
        .as_array_mut()
        .unwrap()
        .insert(1, o);
    let dir = std::env::temp_dir().join(format!("dw-when-place-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    common::materialize_from(
        &common::keep_trial_dir(),
        &json!({ "documents": { "quests": q } }),
        &dir,
    );
    // English alone: the added lines have no translation to be complete with.
    let _ = std::fs::remove_dir_all(dir.join("l10n"));
    let world = dir.join("world.json");
    let mut w: Value = serde_json::from_slice(&std::fs::read(&world).unwrap()).unwrap();
    w["content"].as_object_mut().unwrap().remove("languages");
    std::fs::write(&world, serde_json::to_vec_pretty(&w).unwrap()).unwrap();
    dir
}

/// The build, and the one `compass targets:` line it says.
fn built(name: &str, fields: &Value) -> (BuildOutput, String) {
    let dir = hush(name, fields);
    let (out, said) = notes::capture(|| try_build(&dir).expect("builds"));
    let mut lines = said.into_iter().filter_map(|l| match l {
        notes::Line::Note(s) | notes::Line::Err(s) => s.contains("compass targets: ").then_some(s),
    });
    let line = lines.next().expect("the build says its compass targets");
    assert_eq!(lines.next(), None, "one line");
    (out, line)
}

fn body<'a>(out: &'a BuildOutput, name: &str) -> &'a str {
    out.get(&format!(
        "datapack/data/keep-trial/function/{name}.mcfunction"
    ))
    .map(|b| std::str::from_utf8(b).unwrap())
    .unwrap_or_else(|| panic!("{name} emitted"))
}

/// What the followed-objective dispatch runs for `obj/hush`, the ordinal the
/// menu's button gives it.
fn aim(out: &BuildOutput) -> Vec<String> {
    let k = body(out, "compass_menu")
        .lines()
        .find(|l| l.contains("Hear the keep fall quiet"))
        .and_then(|l| l.split("trigger dw.cpick set ").nth(1))
        .map(|r| {
            r.chars()
                .take_while(char::is_ascii_digit)
                .collect::<String>()
        })
        .expect("the menu offers it");
    let mine = format!("execute if score @s dw.track matches {k} run ");
    body(out, "compass_aim_followed")
        .lines()
        .filter_map(|l| l.strip_prefix(&mine))
        .map(str::to_string)
        .collect()
}

const LIVE: &str = "scoreboard players set @s dw.tbody 1";

/// The needle points at the anchor's cell, and is not re-aimed.
#[test]
fn an_anchor_is_a_place_the_compass_points_at() {
    let (out, line) = built("anchor", &json!({ "where": { "anchor": "anchor/door" } }));
    let a = aim(&out);
    assert_eq!(a.len(), 1, "{a:?}");
    assert!(
        a[0].starts_with("function keep-trial:compass_aim {x:"),
        "{a:?}"
    );
    assert!(line.contains(", 0 with nothing to point at"), "{line}");
}

/// The needle follows the person, re-read on the clock.
#[test]
fn an_npc_is_a_body_the_compass_follows() {
    let (out, line) = built("npc", &json!({ "where": { "npc": "npc/keeper" } }));
    let a = aim(&out);
    assert_eq!(a.len(), 2, "{a:?}");
    assert_eq!(a[0], LIVE);
    assert!(a[1].ends_with("compass_aim_body_hush"), "{a:?}");
    assert!(
        body(&out, "compass_aim_body_hush").contains("@e[tag=dw_npc_keeper,"),
        "the keeper's own body"
    );
    assert!(line.contains(", 0 with nothing to point at"), "{line}");
}

/// The needle follows the wave's nearest living body; with none alive it
/// points at the anchor stated, else at the wave's own.
#[test]
fn a_wave_is_followed_by_its_nearest_living_body() {
    let rest = |f: Value, name: &str| -> String {
        let (out, _) = built(name, &json!({ "where": f }));
        assert_eq!(
            aim(&out),
            [LIVE, "function keep-trial:compass_aim_wave_hush"]
        );
        let b = body(&out, "compass_aim_wave_hush");
        assert!(
            b.contains(
                "execute at @s run tag @e[tag=dw_wave_guards,sort=nearest,limit=1] add dw_caim"
            ),
            "{b}"
        );
        b.lines()
            .find(|l| l.starts_with("execute unless entity @e[tag=dw_caim"))
            .unwrap_or_else(|| panic!("a fallback: {b}"))
            .to_string()
    };
    let own = rest(json!({ "wave": "wave/guards" }), "wave");
    assert!(own.ends_with("compass_aim {x:11,y:65,z:12}"), "{own}");
    let stated = rest(
        json!({ "wave": "wave/guards", "anchor": "anchor/door" }),
        "wave-anchor",
    );
    assert_ne!(own, stated, "the stated anchor is where it rests");
}

/// Of several waves the needle follows the nearest living body of any: every
/// body takes one tag for the length of the aim, and gives it back.
#[test]
fn several_waves_are_followed_as_one() {
    let (out, line) = built(
        "waves",
        &json!({ "where": { "waves": ["wave/guards", "wave/late"], "anchor": "anchor/door" } }),
    );
    assert_eq!(
        aim(&out),
        [LIVE, "function keep-trial:compass_aim_wave_hush"]
    );
    let b: Vec<&str> = body(&out, "compass_aim_wave_hush").lines().collect();
    assert_eq!(
        b[..6],
        [
            "tag @e[tag=dw_caim] remove dw_caim",
            "tag @e[tag=dw_caimw] remove dw_caimw",
            "tag @e[tag=dw_wave_guards] add dw_caimw",
            "tag @e[tag=dw_wave_late] add dw_caimw",
            "execute at @s run tag @e[tag=dw_caimw,sort=nearest,limit=1] add dw_caim",
            "tag @e[tag=dw_caimw] remove dw_caimw",
        ],
        "{b:#?}"
    );
    assert!(line.contains(", 0 with nothing to point at"), "{line}");
}

/// Omitted, the needle spins and the build names the objective; hidden, no
/// player follows it and it is not in the count.
#[test]
fn an_objective_with_no_target_is_listed_and_a_hidden_one_is_not() {
    let (out, line) = built("bare", &json!({}));
    assert_eq!(aim(&out), ["function keep-trial:compass_spin"]);
    assert!(
        line.contains("6 objective(s) followed, 1 with nothing to point at")
            && line.contains("the needle spins on obj/hush: ")
            && line.ends_with("; 0 whose every place is gated"),
        "{line}"
    );
    let (out, line) = built("hidden", &json!({ "compass": "hidden" }));
    assert!(!body(&out, "compass_menu").contains("Hear the keep fall quiet"));
    assert!(
        line.contains("5 objective(s) followed, 0 with nothing to point at;"),
        "{line}"
    );
}

/// **Guidance alone reads it**: the exported path, and every function but the
/// compass's, are the same bytes with and without a `where`.
#[test]
fn a_where_moves_guidance_and_nothing_else() {
    let (without, _) = built("without", &json!({}));
    let (with, _) = built("with", &json!({ "where": { "wave": "wave/guards" } }));
    assert_eq!(
        without.get("critical-path.json").expect("a path"),
        with.get("critical-path.json").expect("a path")
    );
    let moved: Vec<&String> = with
        .iter()
        .filter(|(p, b)| p.starts_with("datapack/") && without.get(*p) != Some(b))
        .map(|(p, _)| p)
        .filter(|p| !p.contains("/function/compass_"))
        .collect();
    // `load` declares the length of the longest chain, which an aim is on.
    assert!(
        moved
            .iter()
            .all(|p| p.ends_with("/function/load.mcfunction")),
        "{moved:?}"
    );
}

/// A highlight lights the npc or the one wave a `where` names, and is
/// `DW1016` where it names no one body.
#[test]
fn a_highlight_lights_the_body_its_where_names() {
    let lit = |name: &str, at: Value| {
        let mut f = json!({ "highlight": { "within": 6 } });
        if !at.is_null() {
            f["where"] = at;
        }
        let dir = hush(name, &f);
        let codes: Vec<String> = promise::check_highlights(&load(&dir).1)
            .0
            .iter()
            .map(|d| d.code.to_string())
            .collect();
        (dir, codes)
    };
    for (name, at, tag) in [
        ("hl-npc", json!({ "npc": "npc/keeper" }), "dw_npc_keeper"),
        (
            "hl-wave",
            json!({ "wave": "wave/guards" }),
            "dw_wave_guards",
        ),
    ] {
        let (dir, codes) = lit(name, at);
        assert!(codes.is_empty(), "{name}: {codes:?}");
        let out = try_build(&dir).expect("builds");
        let on = body(&out, "hl_on_o_hush");
        assert!(on.contains(&format!("@e[tag={tag}")), "{name}: {on}");
    }
    for (name, at) in [
        ("hl-anchor", json!({ "anchor": "anchor/door" })),
        (
            "hl-waves",
            json!({ "waves": ["wave/guards"], "anchor": "anchor/door" }),
        ),
        ("hl-list", json!([{ "npc": "npc/keeper" }])),
        ("hl-none", Value::Null),
    ] {
        assert_eq!(lit(name, at).1, ["DW1016"], "{name}");
    }
}

/// **Places in order**: the needle points at the first whose gate holds; a
/// list that ends ungated always has one, and one whose every place is gated
/// is named by the build and spins where none holds.
#[test]
fn a_list_points_at_the_first_place_whose_gate_holds() {
    let gated = json!({ "when": { "requires_flags": ["flag/cleared"] }, "wave": "wave/guards" });
    let (out, line) = built(
        "list",
        &json!({ "where": [gated, { "npc": "npc/keeper" }, { "anchor": "anchor/door" }] }),
    );
    assert_eq!(
        aim(&out),
        [LIVE, "function keep-trial:compass_aim_first_hush"]
    );
    assert_eq!(
        body(&out, "compass_aim_first_hush")
            .lines()
            .collect::<Vec<_>>(),
        [
            "execute if score #party dw.f_cleared matches 1 run return run function \
             keep-trial:compass_aim_wave_hush.0",
            "function keep-trial:compass_aim_body_hush.1",
        ],
        "nothing after an ungated place is reached"
    );
    assert!(body(&out, "compass_aim_wave_hush.0").contains("dw_wave_guards"));
    assert!(line.ends_with("; 0 whose every place is gated"), "{line}");

    let (out, line) = built("list-gated", &json!({ "where": [gated] }));
    assert_eq!(
        body(&out, "compass_aim_first_hush").lines().last(),
        Some("function keep-trial:compass_spin")
    );
    assert!(
        line.contains("; 1 whose every place is gated — the needle spins on obj/hush while"),
        "{line}"
    );
}

/// A name nothing declares is refused where it is written.
#[test]
fn a_where_naming_nothing_is_refused_at_its_key() {
    for (name, at, code, key) in [
        ("no-npc", json!({ "npc": "npc/nobody" }), "DW0112", "npc"),
        ("no-wave", json!({ "wave": "wave/none" }), "DW0170", "wave"),
        (
            "no-second",
            json!({ "waves": ["wave/guards", "wave/none"], "anchor": "anchor/door" }),
            "DW0170",
            "waves/1",
        ),
        (
            "no-listed",
            json!([{ "anchor": "anchor/door" }, { "npc": "npc/nobody" }]),
            "DW0112",
            "1/npc",
        ),
    ] {
        let dir = hush(name, &json!({ "where": at }));
        let d = crate::content_copy::diags(&crate::content_copy::run("validate", &dir, &[]));
        let path = format!("/content/quests/1/objectives/1/where/{key}");
        assert!(
            d.iter().any(|(c, p, _)| c == code && *p == path),
            "{name}: {d:#?}"
        );
    }
    // An area of one piece knows its anchors; keep-trial's is drawn.
    let dir = when_campaign("where-nowhere", &["reach", "talk"], out(&[IN_KEEP]), |q| {
        q["content"]["quests"][0]["objectives"][1]["where"] = json!({ "anchor": "anchor/nowhere" });
    });
    let d = crate::content_copy::diags(&crate::content_copy::run("validate", &dir, &[]));
    assert!(
        d.iter()
            .any(|(c, p, _)| c == "DW0142" && p == "/content/quests/0/objectives/1/where/anchor"),
        "{d:#?}"
    );
}
