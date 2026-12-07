//! A PackTest drive that opens an objective's guard clears every settlement
//! score the guard reads (the expired, lapsed and failed scores), and the
//! dialogue-mask drive breaks each as its own term.
//!
//! Two proofs on emitted bytes, over `and-join` with its greeting option that
//! completes `obj/talk` made, in turn, limited, failable and a quorum member.
//! The mask: the runtime `dmask_` body's own settlement terms are the list
//! read; the `dlg_mask_` template must write each to 0 before its first run of
//! the mask, and to 1 once as the one term that hides the option. The probe: in
//! every emitted PackTest file, a line that reads a settlement score as an
//! `unless` guard term has that score written to 0 on an earlier line.

use crate::common;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildOutput};
use delvec::compiler::load::load_campaign_dir;
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::PrefabRegistry;
use delvewright_dsl::parse_campaign;
use serde_json::{Value, json};

const NS: &str = "and-join";

fn build(dir: &Path) -> BuildOutput {
    let loaded = load_campaign_dir(dir).unwrap();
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

/// `and-join`, `patch` applied to its quest document.
fn fixture(patch: impl FnOnce(&mut Value)) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let dst = std::env::temp_dir().join(format!(
        "dw-mask-settled-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dst);
    std::fs::create_dir_all(&dst).unwrap();
    let src = common::compiler_fixtures_dir().join("and-join");
    for f in common::STAGE_FILES {
        std::fs::copy(src.join(f), dst.join(f)).unwrap();
    }
    common::patch_file(&dst.join("quests.json"), |d| {
        d["dsl_version"] = json!(delvewright_dsl::DSL_VERSION);
        patch(d);
    });
    dst
}

fn limited(d: &mut Value) {
    d["content"]["quests"][0]["objectives"][0]["limit"] = json!({"ticks": 1200});
}

fn failable(d: &mut Value) {
    common::objective_effects(d, 1, "obj/ward-north")
        .push(json!({"type": "fail-objective", "objective": "obj/talk"}));
}

fn quorum_member(d: &mut Value) {
    d["content"]["quests"][1]["objectives"][2]["after"] = json!([
        {"any": ["obj/talk", "obj/ward-north"], "at_least": 1},
        "obj/ward-south"
    ]);
}

fn text(out: &BuildOutput, key: &str) -> String {
    String::from_utf8(out[key].clone()).unwrap()
}

const SCORES: [&str; 3] = ["dw.x_talk", "dw.os_talk", "dw.of_talk"];

/// The settlement scores of `obj/talk` the emitted runtime mask reads as
/// `unless … matches 1` terms.
fn read_by_the_mask(out: &BuildOutput) -> BTreeSet<&'static str> {
    let suffix = format!("/data/{NS}/function/dmask_warden_greeting.mcfunction");
    let keys: Vec<&String> = out
        .keys()
        .filter(|k| k.ends_with(&suffix) && !k.starts_with("packtest-datapack/"))
        .collect();
    assert_eq!(keys.len(), 1, "one runtime mask body, found {keys:?}");
    let mask = text(out, keys[0]);
    SCORES
        .into_iter()
        .filter(|s| mask.contains(&format!("unless score #party {s} matches 1")))
        .collect()
}

fn judged_mask(out: &BuildOutput, what: &str, expect: &[&str]) {
    let read = read_by_the_mask(out);
    assert_eq!(
        read.iter().copied().collect::<Vec<_>>(),
        expect,
        "{what}: the runtime mask reads other settlement scores than the case declares"
    );
    let key = format!("packtest-datapack/data/{NS}/test/dlg_mask_warden_greeting.mcfunction");
    let body = text(out, &key);
    let lines: Vec<&str> = body.lines().collect();
    let first_run = lines
        .iter()
        .position(|l| l.contains(&format!("run function {NS}:dmask_")))
        .expect("the template runs the mask");
    for s in &read {
        let clear = format!("scoreboard players set #party {s} 0");
        let shut = format!("scoreboard players set #party {s} 1");
        assert!(
            lines[..first_run].contains(&clear.as_str()),
            "{what}: `{key}` runs the mask before clearing `{s}`, which the mask reads"
        );
        assert!(
            lines.contains(&shut.as_str()),
            "{what}: `{key}` never breaks `{s}` as the term that hides the option"
        );
    }
}

/// Every `unless score #party <settlement> matches 1` read in an `execute` line
/// of an emitted PackTest file is preceded in that file by the write of 0.
fn judged_probes(out: &BuildOutput, what: &str) -> usize {
    let mut probes = 0;
    for (k, v) in out {
        if !(k.starts_with("packtest-datapack/data/") && k.contains("/test/")) {
            continue;
        }
        let body = String::from_utf8(v.clone()).unwrap();
        let lines: Vec<&str> = body.lines().collect();
        for (i, l) in lines.iter().enumerate() {
            if !l.starts_with("execute") {
                continue;
            }
            for s in SCORES {
                if l.contains(&format!("unless score #party {s} matches 1")) {
                    probes += 1;
                    let clear = format!("scoreboard players set #party {s} 0");
                    assert!(
                        lines[..i].contains(&clear.as_str()),
                        "{what}: `{k}`:{} reads `{s}` with no earlier write of 0",
                        i + 1
                    );
                }
            }
        }
    }
    probes
}

/// A case: its name, the patch that makes the objective settle that way, and
/// the settlement scores the runtime mask then reads.
type Case = (&'static str, fn(&mut Value), &'static [&'static str]);

#[test]
fn every_dialogue_mask_drive_clears_each_settlement_score_its_guard_reads() {
    let cases: [Case; 3] = [
        ("limited", limited, &["dw.x_talk"]),
        ("failable", failable, &["dw.of_talk"]),
        ("quorum member", quorum_member, &["dw.os_talk"]),
    ];
    for (what, patch, expect) in cases {
        let dir = fixture(patch);
        let out = build(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        judged_mask(&out, what, expect);
        judged_probes(&out, what);
    }
}

#[test]
fn a_limited_failable_objective_is_cleared_of_both() {
    let dir = fixture(|d| {
        limited(d);
        failable(d);
    });
    let out = build(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    judged_mask(&out, "limited and failable", &["dw.of_talk", "dw.x_talk"]);
    assert!(judged_probes(&out, "limited and failable") > 0);
}
