//! **Cold equals kept** (spec-0151 §10; criterion 12): over every fixture
//! campaign and the gallery primary, a cold build, a second build with
//! nothing changed and a third after the store is deleted write three equal
//! trees and equal stderr but for the `proofs:` line; the second runs zero
//! checks. And every field the fingerprint's derive leaves out is listed here
//! with its reason (spec-0151 §15.2).
//!
//! What stderr is compared over: every line before the `proofs:` line, which
//! is the build verb's last. What follows it is printed by the process once
//! the verb has returned — the reach machine's and the section stores' run
//! statistics (`nav::persist_reach_cache`, `sections::report`) — and states
//! how this run computed, which a kept check by its nature changes: a build
//! that keeps every check takes no closure.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::common;

/// Every file under `root`, relative path → bytes.
fn read_tree(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                let rel = p
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, std::fs::read(&p).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    if root.is_dir() {
        walk(root, root, &mut out);
    }
    out
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let p = e.unwrap().path();
        let name = p.file_name().unwrap();
        if name == ".out" {
            continue;
        }
        let dst = to.join(name);
        if p.is_dir() {
            copy_dir(&p, &dst);
        } else {
            std::fs::copy(&p, &dst).unwrap();
        }
    }
}

/// One build: its exit status, its tree, the stderr before its `proofs:`
/// line, and the ledger it left.
struct Built {
    status: Option<i32>,
    tree: BTreeMap<String, Vec<u8>>,
    stderr: Vec<String>,
    proofs: Option<String>,
    ledger: Option<serde_json::Value>,
}

fn build(campaign: &Path, prefabs: &Path, out: &Path, cold: bool) -> Built {
    build_verifying(campaign, prefabs, out, cold, false)
}

/// [`build`], with `DELVEC_STORED_VERIFY` set when `verify`: every stored
/// derivation kept is derived too, and a difference stops the build.
fn build_verifying(campaign: &Path, prefabs: &Path, out: &Path, cold: bool, verify: bool) -> Built {
    let _ = std::fs::remove_dir_all(out);
    let _ = std::fs::remove_file(campaign.join(".out/proof-ledger.json"));
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_delvec"));
    cmd.arg("build")
        .arg(campaign)
        .arg("-o")
        .arg(out)
        .arg("--prefabs")
        .arg(prefabs)
        .env_remove("DELVEC_REACH_CACHE")
        .env_remove("DELVEC_PHASE_TIMING")
        .env_remove("DELVEC_STORED_VERIFY");
    if verify {
        cmd.env("DELVEC_STORED_VERIFY", "1");
    }
    if cold {
        cmd.arg("--cold");
    }
    let o = cmd.output().unwrap();
    let text = String::from_utf8_lossy(&o.stderr).to_string();
    let mut stderr = Vec::new();
    let mut proofs = None;
    for line in text.lines() {
        if line.starts_with("proofs: ") {
            proofs = Some(line.to_string());
            break;
        }
        // The build's cost (spec-0152 §11) is the machine's, and counts the
        // checks kept: a build refused before its `proofs:` line prints it
        // last, and it is the one line not compared.
        if line.starts_with("cost: ") {
            continue;
        }
        stderr.push(line.to_string());
    }
    let tree = read_tree(out);
    let _ = std::fs::remove_dir_all(out);
    Built {
        status: o.status.code(),
        tree,
        stderr,
        proofs,
        ledger: std::fs::read(campaign.join(".out/proof-ledger.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok()),
    }
}

#[derive(Default)]
struct Counts {
    campaigns: usize,
    refused: Vec<String>,
    files: usize,
    checks_cold: usize,
    kept_second: usize,
    ran_third: usize,
    store_bytes: u64,
    stored: usize,
    stored_bytes: u64,
}

/// The stored derivations a ledger shows (spec-0152 §4): each one's id,
/// outcome, value print and value size, in the order derived.
fn stored(ledger: &Option<serde_json::Value>) -> Vec<(String, String, String, u64)> {
    ledger
        .as_ref()
        .and_then(|l| l["stored"].as_array())
        .map(|rows| {
            rows.iter()
                .map(|r| {
                    (
                        r["id"].as_str().unwrap_or_default().to_string(),
                        r["outcome"].as_str().unwrap_or_default().to_string(),
                        r["print"].as_str().unwrap_or_default().to_string(),
                        r["bytes"].as_u64().unwrap_or(0),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

fn n(ledger: &Option<serde_json::Value>, key: &str) -> usize {
    ledger.as_ref().and_then(|l| l[key].as_u64()).unwrap_or(0) as usize
}

/// Build `campaign` cold, again, and again with its store deleted; hold the
/// three to each other.
fn three(name: &str, campaign: &Path, prefabs: &Path, scratch: &Path, c: &mut Counts) {
    let out = scratch.join(format!("{name}-out"));
    let first = build(campaign, prefabs, &out, true);
    let store = campaign.join(".out/proofs");
    let store_bytes: u64 = std::fs::read_dir(&store)
        .map(|es| {
            es.filter_map(Result::ok)
                .filter_map(|e| e.metadata().ok())
                .map(|m| m.len())
                .sum()
        })
        .unwrap_or(0);
    // The second build derives every value it keeps and stops on a
    // difference (spec-0152 §4: the value decoded equals the value derived).
    let second = build_verifying(campaign, prefabs, &out, false, true);
    let _ = std::fs::remove_dir_all(&store);
    let third = build(campaign, prefabs, &out, false);
    assert!(
        matches!(first.status, Some(0..=3)),
        "{name}: the cold build ended in an internal error ({:?}):\n{}",
        first.status,
        first.stderr.join("\n")
    );
    for (which, b) in [("second", &second), ("third", &third)] {
        assert_eq!(
            b.status, first.status,
            "{name}: the {which} build exits otherwise than the cold one"
        );
        assert!(
            b.tree == first.tree,
            "{name}: the {which} build's tree differs from the cold build's: {:?}",
            first
                .tree
                .keys()
                .chain(b.tree.keys())
                .filter(|k| first.tree.get(*k) != b.tree.get(*k))
                .take(5)
                .collect::<Vec<_>>()
        );
        if b.stderr != first.stderr {
            let at = b
                .stderr
                .iter()
                .zip(&first.stderr)
                .position(|(x, y)| x != y)
                .unwrap_or(b.stderr.len().min(first.stderr.len()));
            panic!(
                "{name}: the {which} build's stderr differs from the cold build's at line {at}:\n  \
                 cold:  {:?}\n  {which}: {:?}",
                first.stderr.get(at),
                b.stderr.get(at)
            );
        }
    }
    if first.status != Some(0) {
        c.refused.push(name.to_string());
        return;
    }
    for (which, b) in [("cold", &first), ("second", &second), ("third", &third)] {
        assert!(
            b.proofs.is_some() && b.ledger.is_some(),
            "{name}: the {which} build printed no `proofs:` line or left no ledger"
        );
    }
    let checks = n(&first.ledger, "checks");
    assert!(checks > 0, "{name}: the cold build ran no check");
    assert_eq!(
        n(&first.ledger, "kept"),
        0,
        "{name}: a cold build kept a check"
    );
    assert_eq!(
        n(&second.ledger, "ran"),
        0,
        "{name}: the second build ran a check with nothing changed: {}; ran: {}",
        second.proofs.clone().unwrap_or_default(),
        ran_rows(&second.ledger)
    );
    assert_eq!(
        n(&second.ledger, "kept"),
        checks,
        "{name}: the second build's count"
    );
    assert_eq!(
        n(&third.ledger, "ran"),
        checks,
        "{name}: the build after the store was deleted kept a check"
    );
    // **A stored derivation is kept, and its value is the one derived**
    // (spec-0152 §4, §14.2): the cold build derives every one, the second
    // decodes every one, the build after the store is gone derives every one
    // again; each value's print is the same in all three.
    let (s1, s2, s3) = (
        stored(&first.ledger),
        stored(&second.ledger),
        stored(&third.ledger),
    );
    let ids = |v: &[(String, String, String, u64)]| {
        v.iter()
            .map(|r| (r.0.clone(), r.2.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        ids(&s1),
        ids(&s2),
        "{name}: the second build's stored values"
    );
    assert_eq!(
        ids(&s1),
        ids(&s3),
        "{name}: the third build's stored values"
    );
    for (which, v, want) in [
        ("cold", &s1, "derived"),
        ("second", &s2, "kept"),
        ("third", &s3, "derived"),
    ] {
        assert!(
            v.iter().all(|r| r.1 == want),
            "{name}: the {which} build's stored derivations are not all {want}: {v:?}"
        );
    }
    let verified = second
        .ledger
        .as_ref()
        .and_then(|l| l["stored"].as_array())
        .map_or(0, |rows| {
            rows.iter().filter(|r| r["verified"] == true).count()
        });
    assert_eq!(
        verified,
        s2.len(),
        "{name}: the second build did not derive every value it kept"
    );
    c.stored += s1.len();
    c.stored_bytes += s1.iter().map(|r| r.3).sum::<u64>();
    c.campaigns += 1;
    c.files += first.tree.len();
    c.checks_cold += checks;
    c.kept_second += n(&second.ledger, "kept");
    c.ran_third += n(&third.ledger, "ran");
    c.store_bytes += store_bytes;
}

/// The checks a ledger shows ran, each with the fact that had moved.
fn ran_rows(ledger: &Option<serde_json::Value>) -> String {
    ledger
        .as_ref()
        .and_then(|l| l["rows"].as_array())
        .map(|rows| {
            rows.iter()
                .filter(|r| r["outcome"] == "ran")
                .take(8)
                .map(|r| format!("{} (moved {})", r["check"], r["moved"]))
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default()
}

/// The words of a caught panic.
fn panic_words(e: &(dyn std::any::Any + Send)) -> String {
    e.downcast_ref::<String>()
        .cloned()
        .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_default()
}

fn scratch(tag: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("dw-proof-store-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Every fixture campaign: each directory with a `world.json` under the DSL's
/// valid fixtures and this crate's own.
fn fixture_campaigns() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for root in [
        common::repo_root().join("crates/dsl/fixtures/valid"),
        common::compiler_fixtures_dir(),
    ] {
        let mut dirs: Vec<PathBuf> = std::fs::read_dir(&root)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.join("world.json").is_file())
            .collect();
        dirs.sort();
        out.extend(dirs);
    }
    out
}

fn report(what: &str, total: usize, c: &Counts) {
    eprintln!(
        "proof store binding ({what}): {} of {total} campaign(s) built three times ({} refused \
         at every build, the same way: {}); {} file(s) equal in all three trees; {} check(s) ran \
         cold, {} kept by the second build, {} ran again once the store was deleted; store {} \
         byte(s) after the cold builds; {} stored derivation(s), {} value byte(s), each kept by \
         the second build, derived again there and found equal, and derived by the third",
        c.campaigns,
        c.refused.len(),
        c.refused.join(", "),
        c.files,
        c.checks_cold,
        c.kept_second,
        c.ran_third,
        c.store_bytes,
        c.stored,
        c.stored_bytes
    );
}

/// **Criterion 12 over every fixture campaign.**
#[test]
fn every_fixture_campaign_builds_the_same_cold_kept_and_after_its_store_is_gone() {
    let scratch = scratch("fixtures");
    let mut c = Counts::default();
    let mut failed: Vec<String> = Vec::new();
    let fixtures = fixture_campaigns();
    for dir in &fixtures {
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        let campaign = scratch.join(&name);
        copy_dir(dir, &campaign);
        // Every fixture is built before any is judged (`--no-fail-fast` for
        // one test): a failure names its campaign and the run goes on.
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            three(&name, &campaign, &common::prefabs_dir(), &scratch, &mut c)
        }));
        if let Err(e) = r {
            failed.push(panic_words(&*e));
        }
    }
    let _ = std::fs::remove_dir_all(&scratch);
    report("fixtures", fixtures.len(), &c);
    assert!(
        failed.is_empty(),
        "{} of {} fixture campaign(s) failed:\n{}",
        failed.len(),
        fixtures.len(),
        failed.join("\n")
    );
    assert!(c.campaigns > 0 && c.kept_second > 0 && c.stored > 0);
}

/// **Criterion 12 over the gallery primary.**
#[test]
fn the_gallery_primary_builds_the_same_cold_kept_and_after_its_store_is_gone() {
    let scratch = scratch("gallery");
    let (campaign, prefabs) = common::gallery_primary_at(&scratch.join("gallery"));
    let mut c = Counts::default();
    three("gallery", &campaign, &prefabs, &scratch, &mut c);
    // **A look reads the stored derivations** (spec-0152 §4): built over
    // the store the third build left, it decodes every one and derives none.
    let look = Command::new(env!("CARGO_BIN_EXE_delvec"))
        .arg("build")
        .arg(&campaign)
        .arg("-o")
        .arg(scratch.join("look-out"))
        .arg("--prefabs")
        .arg(&prefabs)
        .arg("--look")
        .env_remove("DELVEC_REACH_CACHE")
        .env("DELVEC_PHASE_TIMING", "1")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&look.stderr);
    let marks = |how: &str| {
        text.lines()
            .filter(|l| l.contains("phase: derivation ") && l.contains(&format!(" {how} in ")))
            .count()
    };
    let (kept, derived) = (marks("kept"), marks("derived"));
    eprintln!("look binding: {kept} stored derivation(s) kept, {derived} derived");
    assert_eq!(
        (kept, derived),
        (c.stored, 0),
        "the look over a full store keeps every stored derivation (status {:?})",
        look.status
    );
    let _ = std::fs::remove_dir_all(&scratch);
    report("gallery primary", 1, &c);
    assert_eq!(c.campaigns, 1, "the gallery primary's proven build refused");
    assert!(c.stored > 0, "the gallery primary derived no stored value");
}

// ------------------------------------------------------------ the holes

/// **Every field the fingerprint's derive leaves out, with its reason**
/// (spec-0151 §15.2). The fingerprint is serde's `Serialize` derive read by a
/// canonical encoder (`compiler::check::fingerprint`); a field it skips, or
/// encodes by a function of its own, is not in the fingerprint as itself.
/// Each row: the file, the attribute or impl, the item it stands on, and why
/// the hole is not one a check can be kept across.
const HOLES: &[(&str, &str, &str, &str)] = &[
    (
        "crates/dsl/src/celestial.rs",
        "impl Serialize",
        "impl Serialize for MoonPhase",
        "a unit enum written as its variant's name: one name a variant, nothing left out",
    ),
    (
        "crates/dsl/src/diagnostic.rs",
        "impl Serialize",
        "impl Serialize for DwCode",
        "the code's id; its tier and kind are the one declaration's of that id",
    ),
    (
        "crates/dsl/src/diagnostic.rs",
        "impl Serialize",
        "impl Serialize for Kind",
        "the kind's name with its claim or intent: every field of every variant",
    ),
    (
        "crates/dsl/src/diagnostic.rs",
        "impl Serialize",
        "impl Serialize for Diagnostic",
        "every field: the code, the severity, the kind with its claim or intent, the outcome (the severity's word), the stage, the path and the message",
    ),
    (
        "crates/dsl/src/diagnostic.rs",
        "skip",
        "None",
        "`Intent::None` is the report no declaration can make refuse: a document cannot declare it, so no value a document holds is it",
    ),
    (
        "crates/dsl/src/world.rs",
        "impl Serialize",
        "impl Serialize for WorldTime",
        "each variant as its keyword or its whole inner value: nothing left out",
    ),
    (
        "crates/dsl/src/quest/mod.rs",
        "skip_serializing",
        "pub ambushes: Vec<Ambush>",
        "a field of the campaign, which reaches a check inside a plan or as the campaign the document checks judge; each one's fingerprint carries the field beside it (`check::campaign_basis`)",
    ),
    (
        "crates/delvec/src/compiler/mayhold.rs",
        "skip",
        "flooded: std::sync::OnceLock<BTreeSet<[i32; 3]>>",
        "a cache of what the barriers and sources beside it flood, taken from them alone when first asked: the fields it is derived from are printed",
    ),
    (
        "crates/delvec/src/shared.rs",
        "impl Serialize",
        "impl<T: serde::Serialize> serde::Serialize for Shared<T>",
        "the value held, as itself: only that copies share it is left out",
    ),
    (
        "crates/delvec/src/shared.rs",
        "impl Serialize",
        "impl<T: serde::Serialize> serde::Serialize for Log<T>",
        "every entry in order, as the list it is: only which of them copies share is left out",
    ),
    (
        "crates/delvec/src/compiler/plan/path/region.rs",
        "skip",
        "by_box: std::sync::OnceLock<ByBox>",
        "an index of `writes` beside it, made from them alone when first asked and dropped when they change: `writes` is printed",
    ),
    (
        "crates/delvec/src/compiler/assembled.rs",
        "skip",
        "last: Option<[i32; 3]>",
        "the section last marked, which only saves the marking a second look-up; every section and cell marked is printed",
    ),
    (
        "crates/delvec/src/compiler/edit.rs",
        "skip",
        "dated: crate::par::Once<Dated>",
        "a memo of one plan dated over `writes`, checked against the plan it is asked for; the plan and `writes` are printed",
    ),
    (
        "crates/dsl/src/quest/mod.rs",
        "skip",
        "pub ambushes_expanded: bool",
        "a field of the campaign, which reaches a check inside a plan or as the campaign the document checks judge; each one's fingerprint carries the field beside it (`check::campaign_basis`)",
    ),
    (
        "crates/dsl/src/quest/verb.rs",
        "skip",
        "read: Vec<QuestEffect>",
        "a field of the campaign, which reaches a check inside a plan or as the campaign the document checks judge; each one's fingerprint carries the field beside it (`check::campaign_basis`)",
    ),
    (
        "crates/dsl/src/siteplan/mod.rs",
        "serialize_with = \"whole_as_integer\"",
        "pub eye: [f64; 3]",
        "every coordinate, in its shortest round-trip spelling: nothing left out",
    ),
    (
        "crates/dsl/src/siteplan/mod.rs",
        "serialize_with = \"whole_as_integer\"",
        "pub look_at: [f64; 3]",
        "every coordinate, in its shortest round-trip spelling: nothing left out",
    ),
    (
        "crates/delvec/src/grammar/block.rs",
        "impl Serialize",
        "impl Serialize for BlockState",
        "the block state's canonical text, its id and every property",
    ),
    (
        "crates/delvec/src/grammar/gates.rs",
        "skip",
        "pub stranded_sheltered: BTreeSet<[i32; 3]>",
        "a field of a grammar program's gate report, which no fact a check reads holds",
    ),
    (
        "crates/delvec/src/schem/nbt.rs",
        "impl Serialize",
        "impl Serialize for Nbt",
        "the tag tree whole, as the NBT it is",
    ),
    (
        "crates/delvec/src/compiler/cellset.rs",
        "impl Serialize",
        "impl<V: Copy + Eq + serde::Serialize> serde::Serialize for CellMap<V>",
        "every (cell, value) the map holds, in cell order: the contents, never the shared storage",
    ),
    (
        "crates/delvec/src/compiler/cellset.rs",
        "impl Serialize",
        "impl serde::Serialize for CellSet",
        "every cell the set holds, in cell order: the contents, never the shared storage",
    ),
    (
        "crates/delvec/src/compiler/light.rs",
        "skip",
        "pub prior: Option<std::sync::Arc<crate::compiler::nav::Reach>>",
        "the survey's own reach closure, derived from the world and the plan's starts; the only check that reads `lit`, `build/darkness`, reads the plan and `assembled` it is derived from, and the closure's standing cells are `cells`, which the fingerprint carries",
    ),
    (
        "crates/delvec/src/compiler/light.rs",
        "skip",
        "pub reach: std::sync::Arc<crate::compiler::nav::Reach>",
        "the survey's own reach closure, derived from the world and the plan's starts; the only check that reads `lit`, `build/darkness`, reads the plan and `assembled` it is derived from, and the closure's standing cells are `cells`, which the fingerprint carries",
    ),
    (
        "crates/delvec/src/compiler/sections.rs",
        "impl Serialize",
        "impl<V: Copy + Eq + serde::Serialize + Send + Sync> serde::Serialize for SectionMap<V>",
        "every (cell, value) the map holds, in cell order; the canonical encoder reads its sections' fingerprints, each over its cells in key order with their values (spec-0152 §3): the contents, never the sections, palettes and scratch records that hold them",
    ),
    (
        "crates/delvec/src/compiler/check/fingerprint.rs",
        "impl Serialize",
        "impl Serialize for Bytes32",
        "a fingerprint's 32 bytes, as a byte string: nothing left out",
    ),
    (
        "crates/delvec/src/compiler/view/viewer/resources.rs",
        "skip",
        "pub opaque: bool",
        "a field of the viewer's texture atlas, which no fact a check reads holds",
    ),
    (
        "crates/delvec/src/compiler/view/viewer/resources.rs",
        "skip",
        "pub translucent: bool",
        "a field of the viewer's texture atlas, which no fact a check reads holds",
    ),
    (
        "crates/delvec/src/compiler/nav/world/mod.rs",
        "skip",
        "pub(in crate::compiler::nav) fingerprint: std::sync::OnceLock<[u8; 32]>",
        "a memo of the world's own content digest, computed from the other fields",
    ),
    (
        "crates/delvec/src/compiler/assembly.rs",
        "with = \"crate::compiler::check::statics::pairs\"",
        "pub plans: Locks",
        "every entry, key and value, as the list of the map's entries in key order: nothing left out",
    ),
    (
        "crates/delvec/src/compiler/nav/route/region.rs",
        "with = \"crate::compiler::check::statics::pairs\"",
        "pub(in crate::compiler::nav) framed_floors: BTreeMap<[i32; 3], u8>",
        "every entry, key and value, as the list of the map's entries in key order: nothing left out",
    ),
    (
        "crates/delvec/src/compiler/nav/route/region.rs",
        "with = \"crate::compiler::check::statics::pairs\"",
        "pub(in crate::compiler::nav) floors_laid: BTreeMap<[i32; 3], u8>",
        "every entry, key and value, as the list of the map's entries in key order: nothing left out",
    ),
    (
        "crates/delvec/src/compiler/nav/route/region.rs",
        "with = \"crate::compiler::check::statics::pairs\"",
        "pub(in crate::compiler::nav) fill_footprints:",
        "every entry, key and value, as the list of the map's entries in key order: nothing left out",
    ),
    (
        "crates/delvec/src/compiler/nav/route/region.rs",
        "with = \"crate::compiler::check::statics::pairs\"",
        "pub(in crate::compiler::nav) fill_shapes: BTreeMap<[i32; 3], FillShape>",
        "every entry, key and value, as the list of the map's entries in key order: nothing left out",
    ),
    (
        "crates/delvec/src/compiler/play.rs",
        "with = \"crate::compiler::check::statics::pairs\"",
        "pub cells: BTreeMap<[i32; 3], String>",
        "every entry, key and value, as the list of the map's entries in key order: nothing left out",
    ),
    (
        "crates/delvec/src/compiler/view/review.rs",
        "with = \"crate::compiler::check::statics::pairs\"",
        "laid: BTreeMap<[i32; 3], Option<String>>",
        "every entry, key and value, as the list of the map's entries in key order: nothing left out",
    ),
];

/// Every place under `crates/*/src` where the derive is told to leave a field
/// out or to encode it by hand, and every hand-written `Serialize`.
fn holes_in_tree() -> Vec<(String, String, String)> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    let root = common::repo_root();
    let mut files = Vec::new();
    for c in ["crates/dsl/src", "crates/delvec/src"] {
        walk(&root.join(c), &mut files);
    }
    files.sort();
    let mut out = Vec::new();
    for f in files {
        let rel = f
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let text = std::fs::read_to_string(&f).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for (i, l) in lines.iter().enumerate() {
            let t = l.trim();
            if t.starts_with("//") {
                continue;
            }
            let hole = if let Some(inner) = t.strip_prefix("#[serde(") {
                inner
                    .split(',')
                    .map(str::trim)
                    .map(|a| a.trim_end_matches(")]").trim_end_matches(')'))
                    .find(|a| {
                        *a == "skip"
                            || *a == "skip_serializing"
                            || a.starts_with("serialize_with")
                            || a.starts_with("with =")
                            || a.starts_with("with=")
                    })
                    .map(str::to_string)
            } else if (t.starts_with("impl") || t.starts_with("unsafe impl"))
                && (t.contains(" Serialize for ") || t.contains("::Serialize for "))
            {
                Some("impl Serialize".to_string())
            } else {
                None
            };
            let Some(hole) = hole else { continue };
            // The item it stands on: the impl's own line, or the next line that
            // is not an attribute or a comment.
            let item = if hole == "impl Serialize" {
                t.trim_end_matches('{').trim().to_string()
            } else {
                lines[i + 1..]
                    .iter()
                    .map(|l| l.trim())
                    .find(|l| !l.starts_with("#[") && !l.starts_with("//"))
                    .unwrap_or("")
                    .trim_end_matches(',')
                    .to_string()
            };
            out.push((rel.clone(), hole, item));
        }
    }
    out
}

/// **A field left out of a fingerprint is listed with its reason**: red on
/// one the table does not list, and on a row the tree no longer has.
#[test]
fn every_hole_in_a_fingerprint_is_listed_with_its_reason() {
    let found = holes_in_tree();
    let listed: Vec<(String, String, String)> = HOLES
        .iter()
        .map(|(f, h, i, why)| {
            assert!(
                !why.trim().is_empty(),
                "{f}: `{i}` is listed with no reason"
            );
            (f.to_string(), h.to_string(), i.to_string())
        })
        .collect();
    let unlisted: Vec<_> = found.iter().filter(|h| !listed.contains(h)).collect();
    let stale: Vec<_> = listed.iter().filter(|h| !found.contains(h)).collect();
    eprintln!(
        "fingerprint holes: {} found under crates/*/src, {} listed with a reason",
        found.len(),
        listed.len()
    );
    assert!(
        unlisted.is_empty(),
        "a field the fingerprint leaves out is not listed with its reason \
         (tests/it/proof_store.rs HOLES): {unlisted:#?}"
    );
    assert!(
        stale.is_empty(),
        "a listed hole the tree no longer has: {stale:#?}"
    );
}

// ------------------------------------------------- a round runs what moved

/// The checks that read a world section and what a line of a shipped
/// function moves: `tree/plays` alone, whose trial packs carry each premise's
/// hash, which covers the SHA-256 of every shipped `content/` file (spec-0147
/// §7). A line of dialogue moves none of them (spec-0152 §9): `tree/plays`
/// reads the plan with its dialogue unspoken, the premises `tree/play-record`
/// keeps and the chain measure's reads of the packs, and `tree/render-plan`,
/// `tree/branch-paths` and `tree/signal-coverage` read projections of the
/// plan and of the tree a word and a line that lays no block do not move.
const WORLD_AND_CONTENT: &[&str] = &["tree/plays"];

/// Replace the one occurrence of `old` in `path` with `new`.
fn replace_once(path: &Path, old: &str, new: &str) {
    let text = std::fs::read_to_string(path).unwrap();
    assert_eq!(
        text.matches(old).count(),
        1,
        "{}: the edit's text `{old}` is not there exactly once",
        path.display()
    );
    std::fs::write(path, text.replacen(old, new, 1)).unwrap();
}

/// The world-reading checks a ledger shows ran, and how many read the world.
fn world_ran(ledger: &Option<serde_json::Value>) -> (Vec<String>, usize) {
    let rows = ledger
        .as_ref()
        .and_then(|l| l["rows"].as_array())
        .cloned()
        .unwrap_or_default();
    let world: Vec<&serde_json::Value> = rows.iter().filter(|r| r["world"] == true).collect();
    let mut ran: Vec<String> = world
        .iter()
        .filter(|r| r["outcome"] == "ran")
        .map(|r| r["check"].as_str().unwrap_or_default().to_string())
        .collect();
    ran.dedup();
    (ran, world.len())
}

/// **Criterion 13 on the gallery primary** (spec-0151), and spec-0152
/// criterion 9: from the store a cold build left, one line of dialogue runs
/// no check that read a world section, and one line of a shipped function
/// that writes no fact of the proof model runs none but the ones that read
/// the shipped content's hash ([`WORLD_AND_CONTENT`]); each keeps the rest.
#[test]
fn a_round_on_the_gallery_runs_no_world_check_a_word_or_an_unread_line_did_not_move() {
    let scratch = scratch("round");
    let (campaign, prefabs) = common::gallery_primary_at(&scratch.join("gallery"));
    let out = scratch.join("out");
    let cold = build(&campaign, &prefabs, &out, true);
    assert_eq!(
        cold.status,
        Some(0),
        "the cold build:\n{}",
        cold.stderr.join("\n")
    );
    let (_, world) = world_ran(&cold.ledger);
    assert!(
        world > 0,
        "the cold build's ledger names no check that read a world section"
    );
    let store = scratch.join("store");
    copy_dir_with_out(&campaign.join(".out"), &store);
    type Edit = fn(&Path);
    let edits: [(&str, Edit, &[&str]); 2] = [
        (
            "one line of dialogue",
            |c: &Path| {
                replace_once(
                    &c.join("dialogue.json"),
                    "\"What is this place?\"",
                    "\"What is this hall?\"",
                );
                replace_once(
                    &c.join("l10n/zh-cn.json"),
                    "\"dlg.curator.curator-root.opt.0.label\": \"What is this place?\"",
                    "\"dlg.curator.curator-root.opt.0.label\": \"What is this hall?\"",
                );
                replace_once(
                    &c.join("l10n/zh-cn.json"),
                    "\"dlg.curator.curator-root.opt.0.label\": \"这里是什么地方？\"",
                    "\"dlg.curator.curator-root.opt.0.label\": \"这是什么厅？\"",
                );
            },
            &[],
        ),
        (
            "one line of a function that writes no fact of the proof model",
            |c: &Path| {
                replace_once(
                    &c.join("content/function/count/bow.mcfunction"),
                    "0.3 0.3 0.3 0 6",
                    "0.3 0.3 0.3 0 8",
                );
            },
            WORLD_AND_CONTENT,
        ),
    ];
    for (what, edit, allowed) in edits {
        let edited = scratch.join("edited");
        let _ = std::fs::remove_dir_all(&edited);
        copy_dir(&campaign, &edited);
        copy_dir_with_out(&store, &edited.join(".out"));
        edit(&edited);
        let b = build(&edited, &prefabs, &out, false);
        assert_eq!(b.status, Some(0), "{what}:\n{}", b.stderr.join("\n"));
        let (ran, world) = world_ran(&b.ledger);
        let ledger = b.ledger.as_ref().unwrap();
        eprintln!(
            "a round on the gallery, {what}: {}; {world} check(s) read a world section, these ran: \
             {ran:?}",
            b.proofs.clone().unwrap_or_default()
        );
        assert!(
            n(&b.ledger, "ran") > 0 && n(&b.ledger, "kept") > 0,
            "{what}: the build ran or kept nothing, so the edit measured nothing: {ledger}"
        );
        let stray: Vec<&String> = ran
            .iter()
            .filter(|c| !allowed.contains(&c.as_str()))
            .collect();
        assert!(
            stray.is_empty(),
            "{what}: a check that read a world section ran: {stray:?} ({})",
            ran_rows(&b.ledger)
        );
    }
    let _ = std::fs::remove_dir_all(&scratch);
}

/// Copy a directory whole, `.out` included.
fn copy_dir_with_out(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let p = e.unwrap().path();
        let dst = to.join(p.file_name().unwrap());
        if p.is_dir() {
            copy_dir_with_out(&p, &dst);
        } else {
            std::fs::copy(&p, &dst).unwrap();
        }
    }
}
