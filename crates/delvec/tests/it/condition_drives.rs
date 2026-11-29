//! **A template drives a gate read to act** (spec-0145 §5.1, §7): every
//! generated PackTest that opens or breaks a gate drives the gate's own terms
//! with the lowered terms of every condition it leans on, and a template over
//! a gate that requires a condition it does not lean on is skipped by name,
//! counted on the `condition binding:` line and listed in
//! `validation/conditions.json`.
//!
//! The vehicle for the sites the gallery carries is the gallery primary with
//! the written term each restating condition repeats struck from its site, so
//! the condition is the only place the term is stated and the campaign means
//! what it meant: a cast placement, a trap, a loop, a lethal volume and a
//! pulse. A drive that read only the written terms leaves that term undriven,
//! and the assertion below names the line it would have lacked.

use crate::common;
use crate::conditions::cond_campaign;
use crate::content_copy::{build, tree};

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use delvec::compiler::plan::{flag_score, state_score};
use serde_json::{Value, json};

/// The one template whose file name is `name`, among the suite's.
fn template<'a>(t: &'a BTreeMap<String, Vec<u8>>, name: &str) -> &'a str {
    let suffix = format!("/test/{name}.mcfunction");
    let hits: Vec<&String> = t
        .keys()
        .filter(|k| k.starts_with("packtest-datapack/") && k.ends_with(&suffix))
        .collect();
    assert_eq!(hits.len(), 1, "one template `{name}`: {hits:?}");
    std::str::from_utf8(&t[hits[0]]).unwrap()
}

/// Strike `field`'s `value` from the object at `ptr`.
fn strike(doc: &mut Value, ptr: &str, field: &str, value: &Value) {
    let o = doc.pointer_mut(ptr).unwrap_or_else(|| panic!("{ptr}"));
    let list = o[field]
        .as_array_mut()
        .unwrap_or_else(|| panic!("{ptr}/{field}"));
    let before = list.len();
    list.retain(|v| v != value);
    assert_eq!(list.len() + 1, before, "{ptr}/{field} held {value}");
    if list.is_empty() {
        o.as_object_mut().unwrap().remove(field);
    }
}

#[test]
fn every_gallery_drive_reads_the_terms_a_condition_alone_states() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("condition-drives");
    let (campaign, prefabs) = common::gallery_primary_at(&dir.join("gallery"));
    let sealed = json!("flag/hall-sealed");
    let lid = json!("flag/lid-fell");
    common::patch_file(&campaign.join("quests.json"), |q| {
        // `condition/hall-unsealed` is `unless` the sealed flag.
        strike(
            q,
            "/content/quests/1/cast/npc~1marshal/0",
            "forbids_flags",
            &sealed,
        );
        strike(q, "/content/traps/1", "forbids_flags", &sealed);
        strike(q, "/content/loops/0", "forbids_flags", &sealed);
        // `condition/lid-fell` is the lid's flag.
        strike(q, "/content/lethal_volumes/2/when", "requires_flags", &lid);
        strike(q, "/content/pulses/0/when", "requires_flags", &lid);
    });
    let out = dir.join("build");
    let _ = std::fs::remove_dir_all(&out);
    let r = Command::new(env!("CARGO_BIN_EXE_delvec"))
        .arg("build")
        .arg(&campaign)
        .arg("-o")
        .arg(&out)
        .arg("--prefabs")
        .arg(&prefabs)
        .output()
        .expect("delvec runs");
    assert!(
        r.status.success(),
        "the struck gallery builds:\n{}",
        String::from_utf8_lossy(&r.stderr)
    );
    let t = tree(&out);
    // The struck placement's own phase of the ladder: its header to the next.
    let q: Value =
        serde_json::from_str(&std::fs::read_to_string(campaign.join("quests.json")).unwrap())
            .unwrap();
    let quest = q["content"]["quests"][1]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let ladder = template(&t, "cast_ladder_marshal");
    let head = format!("quest `{quest}` placement 0 ->");
    let phase: Vec<&str> = ladder
        .lines()
        .skip_while(|l| !(l.starts_with("# -- clause") && l.contains(&head)))
        .enumerate()
        .take_while(|(i, l)| *i == 0 || !l.starts_with("# -- clause"))
        .map(|(_, l)| l)
        .collect();
    assert!(!phase.is_empty(), "the struck placement's phase: {ladder}");
    assert!(
        phase
            .iter()
            .any(|l| l.starts_with("# forbidden `flag/hall-sealed` raised")),
        "the struck placement's phase breaks the condition's term:\n{}",
        phase.join("\n")
    );
    println!("cast_ladder_marshal: `{quest}` placement 0 breaks `flag/hall-sealed`");
    let sealed = flag_score("flag/hall-sealed");
    let lid = flag_score("flag/lid-fell");
    // Each site: the template, and the line a drive of the condition's
    // lowered term writes there.
    let cases: [(&str, String); 5] = [
        (
            "v06_trap_gate",
            format!("scoreboard players set #party {sealed} 1"),
        ),
        (
            "loop_long_gallery",
            format!("scoreboard players reset #party {sealed}"),
        ),
        (
            "lethal_lid_pit",
            format!("scoreboard players set #party {lid} 1"),
        ),
        (
            "pulse_the_heart",
            format!("scoreboard players set #party {lid} 1"),
        ),
        (
            "pulse_the_heart_shut",
            format!("scoreboard players set #party {lid} 1"),
        ),
    ];
    for (name, line) in &cases {
        let body = template(&t, name);
        assert!(
            body.lines().any(|l| l.trim() == line.as_str()),
            "`{name}` drives the condition's term with `{line}`:\n{body}"
        );
        println!("{name}: `{line}`");
    }
    println!(
        "{} drive(s) read the condition's lowered term",
        cases.len() + 1
    );
}

/// A `party` condition the engine leans on (the laps datum at least 3) gating
/// the hello-world lore option, whose own gate reads only the tokens datum:
/// the dialogue mask's template drives the laps to a value that opens it,
/// and breaks it on its own.
#[test]
fn the_dialogue_mask_drives_a_leaned_condition_the_option_does_not_restate() {
    let dir = cond_campaign(
        "drive-dialogue",
        json!([{"id": "condition/laps-run", "subject": "party",
                "test": ["if score {{score:state/laps}} matches 3.."]}]),
        |_| {},
    );
    common::patch_file(&dir.join("dialogue.json"), |d| {
        d["content"]["dialogues"][0]["nodes"][1]["options"][0]["requires_conditions"] =
            json!(["condition/laps-run"]);
    });
    let out = dir.with_extension("out");
    let _ = std::fs::remove_dir_all(&out);
    let o = build(&dir, &out);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let t = tree(&out);
    let laps = state_score("state/laps");
    let masks: Vec<(&String, &str)> = t
        .iter()
        .filter(|(k, _)| k.contains("/test/dlg_mask_"))
        .map(|(k, v)| (k, std::str::from_utf8(v).unwrap()))
        .collect();
    let (name, body) = masks
        .iter()
        .find(|(_, b)| b.contains(&laps))
        .unwrap_or_else(|| panic!("no mask template drives `{laps}`: {masks:#?}"));
    // Opened at its boundary, and broken below it.
    for line in [
        format!("scoreboard players set #party {laps} 3"),
        format!("scoreboard players set #party {laps} 2"),
    ] {
        assert!(
            body.lines().any(|l| l.trim() == line),
            "{name} writes `{line}`:\n{body}"
        );
    }
    println!("{name}: the laps driven to 3 and broken at 2");
}

/// An opaque `party` condition (a body the engine does not own) gating the
/// same option: no template brings it about, so the option's bit is skipped
/// by name in the mask's own text, and the build counts and lists the skip.
/// The same campaign with the option ungated skips nothing.
#[test]
fn a_template_over_a_condition_not_leaned_on_is_skipped_by_name_and_counted() {
    let pigs = json!([{"id": "condition/pigs-about", "subject": "party",
                       "test": ["if entity @e[type=minecraft:pig]"]}]);
    let run = |name: &str, gated: bool| {
        let dir = cond_campaign(name, pigs.clone(), |_| {});
        common::patch_file(&dir.join("dialogue.json"), |d| {
            if gated {
                d["content"]["dialogues"][0]["nodes"][1]["options"][0]["requires_conditions"] =
                    json!(["condition/pigs-about"]);
            }
        });
        if !gated {
            // Read by name instead, so the condition is not inert (DW1156).
            common::patch_file(&dir.join("quests.json"), |q| {
                q["content"]["quests"][0]["on_complete"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!({"type": "narrate", "text": "Pigs.",
                                 "when": {"requires_conditions": ["condition/pigs-about"]}}));
            });
        }
        let out = dir.with_extension("out");
        let _ = std::fs::remove_dir_all(&out);
        let o = build(&dir, &out);
        assert!(
            o.status.success(),
            "{name}: {:#?}",
            crate::content_copy::diags(&o)
        );
        let all =
            String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr);
        let line = all
            .lines()
            // The build's own line, which counts the suite it wrote; the
            // validation pass before it prints the line without a suite.
            .find(|l| l.contains("condition binding:") && l.contains("PackTest:"))
            .unwrap_or_else(|| panic!("no build binding line: {all}"))
            .to_string();
        (tree(&out), line)
    };
    let (t, line) = run("skip-gated", true);
    println!("{line}");
    assert!(
        line.contains("PackTest: 1 template(s) skipped by name"),
        "{line}"
    );
    let ledger: Value = serde_json::from_slice(&t["validation/conditions.json"]).unwrap();
    let skipped = ledger["templates_skipped"].as_array().unwrap();
    assert_eq!(skipped.len(), 1, "{ledger:#}");
    let template = skipped[0]["template"].as_str().unwrap();
    assert!(template.starts_with("dlg_mask_"), "{template}");
    assert_eq!(skipped[0]["conditions"], json!(["condition/pigs-about"]));
    let file = template.split(':').next().unwrap();
    let body = std::str::from_utf8(
        t.iter()
            .find(|(k, _)| k.ends_with(&format!("/test/{file}.mcfunction")))
            .map(|(_, v)| v)
            .unwrap_or_else(|| panic!("no `{file}`")),
    )
    .unwrap();
    assert!(
        body.lines()
            .any(|l| l.starts_with("# skipped: ") && l.contains("`condition/pigs-about`")),
        "{file} says what it skips:\n{body}"
    );
    println!("skipped: {template}");
    let (_, line) = run("skip-ungated", false);
    assert!(
        line.contains("PackTest: 0 template(s) skipped by name"),
        "{line}"
    );
}
