//! **The outcome is the kind's** (spec-0151 §7, §8, criterion 10): helpers
//! that declare a campaign's intents and build it both ways.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Declare `intents` in `<dir>/world.json` (spec-0151 §8), replacing any the
/// document declares.
pub fn declare_intents(dir: &Path, intents: &[&str]) {
    super::patch_file(&dir.join("world.json"), |w| {
        w["content"]["intents"] = serde_json::json!(intents);
    });
}

/// `campaign` with `intents` declared, for a build made in process.
pub fn with_intents(
    mut campaign: delvewright_dsl::Campaign,
    intents: &[delvewright_dsl::Intent],
) -> delvewright_dsl::Campaign {
    campaign.world.content.intents = intents.to_vec();
    campaign
}

/// One `delvec build` of `dir` into `out`: its exit status and its stdout and
/// stderr together.
pub fn build(dir: &Path, prefabs: &Path, out: &Path, look: bool) -> (i32, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_delvec"));
    cmd.arg("build")
        .arg(dir)
        .arg("-o")
        .arg(out)
        .arg("--prefabs")
        .arg(prefabs);
    if look {
        cmd.arg("--look");
    }
    let o = cmd.output().expect("run delvec build");
    (
        o.status.code().unwrap_or(-1),
        format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        ),
    )
}

/// The files of a build's player tree, by path.
pub fn player_tree(out: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut stack: Vec<PathBuf> = vec![out.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap_or_else(|e| panic!("read {d:?}: {e}")) {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            let rel = p
                .strip_prefix(out)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if delvec::compiler::check::is_player_path(&rel) {
                files.insert(rel, std::fs::read(&p).unwrap());
            }
        }
    }
    files
}

/// **Criterion 10 for one code.** The campaign at `dir`, which raises `code`:
/// built with no intent declared it exits 0 and `validation/craft-report.json`
/// holds a row of `code` under `intent`; with `intent` declared it is refused,
/// naming `code`; and the declared campaign's player tree (a look build, which
/// runs no check) equals the reporting build's, file for file. `scratch` is a
/// directory the helper owns. Returns the number of player files compared.
pub fn outcome_by_kind(
    dir: &Path,
    prefabs: &Path,
    intent: &str,
    code: &str,
    scratch: &Path,
) -> usize {
    let _ = std::fs::remove_dir_all(scratch);
    let reporting = scratch.join("reporting");
    let declared = scratch.join("declared");
    super::copy_campaign(dir, &reporting);
    super::copy_campaign(dir, &declared);
    declare_intents(&reporting, &[]);
    declare_intents(&declared, &[intent]);

    let out_r = scratch.join("out-reporting");
    let (status, log) = build(&reporting, prefabs, &out_r, false);
    assert_eq!(
        status, 0,
        "{code}: with `{intent}` undeclared the build reports and goes on:\n{log}"
    );
    let report: serde_json::Value = serde_json::from_slice(
        &std::fs::read(out_r.join("validation/craft-report.json")).expect("craft report written"),
    )
    .unwrap();
    let rows: Vec<&serde_json::Value> = report["reports"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["code"] == code)
        .collect();
    assert!(
        !rows.is_empty(),
        "{code}: no row of the code in the craft report:\n{report:#}"
    );
    assert!(rows.iter().all(|r| r["intent"] == intent), "{rows:?}");
    assert!(
        log.contains("checks: ") && log.contains("→ validation/craft-report.json"),
        "{code}: the build states its checks line:\n{log}"
    );

    let out_d = scratch.join("out-declared");
    let (status, log) = build(&declared, prefabs, &out_d, false);
    assert_ne!(
        status, 0,
        "{code}: with `{intent}` declared the build refuses:\n{log}"
    );
    assert!(
        log.lines()
            .any(|l| l.starts_with(&format!("{code} [error]"))),
        "{code}: the refusal names the code:\n{log}"
    );

    let out_l = scratch.join("out-declared-look");
    let (status, log) = build(&declared, prefabs, &out_l, true);
    assert_eq!(status, 0, "{code}: the declared campaign's look:\n{log}");
    let a = player_tree(&out_r);
    let b = player_tree(&out_l);
    assert!(!a.is_empty(), "{code}: no player file compared");
    assert_eq!(
        a.keys().collect::<Vec<_>>(),
        b.keys().collect::<Vec<_>>(),
        "{code}: the two player trees hold different paths"
    );
    for (p, bytes) in &a {
        assert!(
            b[p] == *bytes,
            "{code}: `{p}` differs between the two builds"
        );
    }
    a.len()
}

/// Write `campaign`'s stage documents into `dir`, as `delvec build` reads
/// them: each document serialized as it parsed.
pub fn write_campaign(campaign: &delvewright_dsl::Campaign, dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    let put = |name: &str, v: serde_json::Value| {
        std::fs::write(
            dir.join(name),
            delvewright_dsl::to_canonical_string(&v).expect("a document serializes"),
        )
        .unwrap();
    };
    put("world.json", json(&campaign.world));
    put("npcs.json", json(&campaign.npcs));
    put("classes.json", json(&campaign.classes));
    put("quest-plan.json", json(&campaign.quest_plan));
    put("quests.json", json(&campaign.quests));
    put("dialogue.json", json(&campaign.dialogue));
    if let Some(e) = &campaign.world_edits {
        put("world-edits.json", json(e));
    }
}

/// A stage document as JSON, every translation tag a test's campaign was
/// tagged with read back as its English (`delvewright_dsl::untag`): the
/// document an author writes.
fn json<T: serde::Serialize>(v: &T) -> serde_json::Value {
    fn untagged(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::String(s) => {
                if let Some((_, english)) = delvewright_dsl::untag(s) {
                    *s = english.to_string();
                }
            }
            serde_json::Value::Array(a) => a.iter_mut().for_each(untagged),
            serde_json::Value::Object(o) => o.values_mut().for_each(untagged),
            _ => {}
        }
    }
    let mut v = serde_json::to_value(v).expect("a document serializes");
    untagged(&mut v);
    v
}

/// [`outcome_by_kind`] over a campaign made in process: written to
/// `scratch/campaign` first.
pub fn outcome_of(
    campaign: &delvewright_dsl::Campaign,
    prefabs: &Path,
    intent: &str,
    code: &str,
    scratch: &Path,
) -> usize {
    let dir = scratch.with_extension("campaign");
    let _ = std::fs::remove_dir_all(&dir);
    write_campaign(campaign, &dir);
    outcome_by_kind(&dir, prefabs, intent, code, scratch)
}
