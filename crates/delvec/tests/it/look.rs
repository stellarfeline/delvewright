//! **A look build is the player tree** (spec-0151 §2, §4; criteria 1, 3, 6):
//! over every fixture campaign and the gallery primary, `delvec build --look`
//! writes exactly the player tree the proven build writes, file for file and
//! byte for byte, and no proving file; every path either build writes is
//! classed by `check::tree_of`; and no look build ends in an internal error.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::common;
use delvec::compiler::check::{Tree, tree_of};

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

/// `delvec build` of `campaign` over `prefabs` into `out`, a look when `look`.
fn build(campaign: &Path, prefabs: &Path, out: &Path, look: bool) -> std::process::Output {
    let _ = std::fs::remove_dir_all(out);
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_delvec"));
    cmd.arg("build")
        .arg(campaign)
        .arg("-o")
        .arg(out)
        .arg("--prefabs")
        .arg(prefabs);
    if look {
        cmd.arg("--look");
    }
    cmd.output().unwrap()
}

/// The exit status a look build may end with: success, or a diagnostic's
/// tier (1 validation, 2 analysis, 3 build) — never the internal one.
fn not_internal(status: &std::process::ExitStatus) -> bool {
    matches!(status.code(), Some(0..=3))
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

/// What comparing one campaign's two builds found.
#[derive(Default)]
struct Compared {
    campaigns: usize,
    refused: Vec<String>,
    player_files: usize,
    proving_files: usize,
    paths: usize,
}

/// Compare the proven and the look build of `campaign`.
fn compare(name: &str, campaign: &Path, prefabs: &Path, scratch: &Path, c: &mut Compared) {
    let proven_dir = scratch.join(format!("{name}-proven"));
    let look_dir = scratch.join(format!("{name}-look"));
    let proven = build(campaign, prefabs, &proven_dir, false);
    let look = build(campaign, prefabs, &look_dir, true);
    assert!(
        not_internal(&look.status),
        "{name}: the look build ended in an internal error ({:?}):\n{}",
        look.status.code(),
        String::from_utf8_lossy(&look.stderr)
    );
    assert!(
        not_internal(&proven.status),
        "{name}: the proven build ended in an internal error ({:?}):\n{}",
        proven.status.code(),
        String::from_utf8_lossy(&proven.stderr)
    );
    if !proven.status.success() {
        c.refused.push(name.to_string());
        return;
    }
    assert!(
        look.status.success(),
        "{name}: the proven build passes and the look build fails:\n{}",
        String::from_utf8_lossy(&look.stderr)
    );
    assert!(
        String::from_utf8_lossy(&look.stderr).contains("look: unproven — "),
        "{name}: the look build does not say it is unproven"
    );
    let proven = read_tree(&proven_dir);
    let look = read_tree(&look_dir);
    c.campaigns += 1;
    for path in proven.keys().chain(look.keys()) {
        c.paths += 1;
        assert!(
            tree_of(path).is_some(),
            "{name}: `{path}` is classed by no row of `check::tree_of` (criterion 1)"
        );
    }
    for (path, bytes) in &proven {
        match tree_of(path) {
            Some(Tree::Player) => {
                assert!(
                    look.get(path) == Some(bytes),
                    "{name}: `{path}` differs between the proven build and the look build"
                );
                c.player_files += 1;
            }
            Some(Tree::Proving) => {
                assert!(
                    !look.contains_key(path),
                    "{name}: the look build wrote the proving file `{path}`"
                );
                c.proving_files += 1;
            }
            _ => {}
        }
    }
    for path in look.keys() {
        assert!(
            path == "manifest.json" || proven.contains_key(path),
            "{name}: the look build wrote `{path}`, which the proven build did not"
        );
    }
    let manifest = |t: &BTreeMap<String, Vec<u8>>| -> serde_json::Value {
        serde_json::from_slice(&t["manifest.json"]).unwrap()
    };
    let lm = manifest(&look);
    assert_eq!(lm["look_only"], true, "{name}: the look manifest's mark");
    assert!(
        manifest(&proven).get("look_only").is_none(),
        "{name}: a proven manifest carries no `look_only`"
    );
    let indexed = lm["outputs"].as_object().unwrap();
    assert!(
        indexed.keys().all(|k| tree_of(k) == Some(Tree::Player)),
        "{name}: the look manifest indexes a file outside the player tree"
    );
}

fn scratch(tag: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("dw-look-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// **Criteria 1 and 3 over every fixture campaign**: the look build's tree is
/// the proven build's player tree, file for file, with no exception; every
/// path is classed. States its counts and refuses a run that compared none.
#[test]
fn every_fixture_campaigns_look_is_its_player_tree() {
    let scratch = scratch("fixtures");
    let mut c = Compared::default();
    let fixtures = fixture_campaigns();
    for dir in &fixtures {
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        compare(&name, dir, &common::prefabs_dir(), &scratch, &mut c);
    }
    let _ = std::fs::remove_dir_all(&scratch);
    eprintln!(
        "look binding (fixtures): {} of {} fixture campaign(s) compared ({} refused by the \
         proven build: {}); {} player file(s) equal in both builds, {} proving file(s) absent \
         from the look builds; {} path(s) classed",
        c.campaigns,
        fixtures.len(),
        c.refused.len(),
        c.refused.join(", "),
        c.player_files,
        c.proving_files,
        c.paths
    );
    assert!(c.campaigns > 0 && c.player_files > 0 && c.proving_files > 0);
}

/// **Criteria 1 and 3 over the gallery primary.**
#[test]
fn the_gallery_primarys_look_is_its_player_tree() {
    let scratch = scratch("gallery");
    let (campaign, prefabs) = common::gallery_primary_at(&scratch.join("gallery"));
    let mut c = Compared::default();
    compare("gallery", &campaign, &prefabs, &scratch, &mut c);
    let _ = std::fs::remove_dir_all(&scratch);
    eprintln!(
        "look binding (gallery primary): {} player file(s) equal in both builds, {} proving \
         file(s) absent from the look build; {} path(s) classed",
        c.player_files, c.proving_files, c.paths
    );
    assert_eq!(c.campaigns, 1, "the gallery primary's proven build refused");
    assert!(c.player_files > 0 && c.proving_files > 0);
}

/// **Criterion 6: no look build ends in an internal error** — over every
/// committed document set `delvec validate` refuses among the DSL's invalid
/// fixtures, materialised over hello-world.
#[test]
fn no_look_build_of_a_refused_document_ends_in_an_internal_error() {
    let scratch = scratch("refused");
    let mut sets = 0usize;
    let mut refused = 0usize;
    let mut built = 0usize;
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(common::dsl_invalid_dir())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    dirs.sort();
    for patch in &dirs {
        let name = patch.file_stem().unwrap().to_string_lossy().to_string();
        let Ok(doc) = serde_json::from_slice::<serde_json::Value>(&std::fs::read(patch).unwrap())
        else {
            continue;
        };
        if doc.get("documents").is_none() {
            continue;
        }
        let dst = scratch.join(&name);
        common::materialize(&doc, &dst);
        let v = Command::new(env!("CARGO_BIN_EXE_delvec"))
            .arg("validate")
            .arg(&dst)
            .arg("--prefabs")
            .arg(common::prefabs_dir())
            .output()
            .unwrap();
        sets += 1;
        if v.status.success() {
            continue;
        }
        refused += 1;
        let look = build(
            &dst,
            &common::prefabs_dir(),
            &scratch.join(format!("{name}-out")),
            true,
        );
        assert!(
            not_internal(&look.status),
            "{name}: the look build of a refused document ended in an internal error ({:?}):\n{}",
            look.status.code(),
            String::from_utf8_lossy(&look.stderr)
        );
        if look.status.success() {
            built += 1;
        }
    }
    let _ = std::fs::remove_dir_all(&scratch);
    eprintln!(
        "look binding (refused documents): {refused} of {sets} invalid fixture(s) refused by \
         validate, each built --look without an internal error ({built} built, the rest \
         stopped with a diagnostic's tier)"
    );
    assert!(refused > 0);
}

/// **Criterion 6 over the gallery's refusal probes**: every probe under
/// `gallery/probes/` — the primary plus one declared edit the engine must
/// refuse — materialised by `tools/ci/gallery_domain.py`, the one authority on
/// what a point is, and built `--look` against the prefab directory
/// `tools/ci/gallery-prefabs.py` produces, as the coverage gate builds them.
/// Each ends with success or a diagnostic's tier, never the internal one.
/// States how many it built and how each of the rest stopped, and refuses a
/// run that examined fewer probes than the directory holds.
#[test]
fn no_look_build_of_a_gallery_probe_ends_in_an_internal_error() {
    let root = common::repo_root();
    let scratch = scratch("probes");
    let prefabs = scratch.join("prefabs");
    let delvec = common::installed_delvec("look-probes");
    let run = |cmd: &mut Command, what: &str| {
        let o = cmd.output().unwrap_or_else(|e| panic!("{what}: {e}"));
        assert!(
            o.status.success(),
            "{what} exited {:?}\n{}{}",
            o.status,
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        );
    };
    run(
        common::python()
            .arg(root.join("tools/ci/gallery-prefabs.py"))
            .arg("--delvec")
            .arg(&delvec)
            .arg("--out")
            .arg(&prefabs),
        "gallery-prefabs.py",
    );
    let _ = std::fs::remove_file(&delvec);
    let points = scratch.join("points");
    run(
        common::python()
            .arg(root.join("tools/ci/gallery_domain.py"))
            .arg("probes")
            .arg(&points),
        "materialising the probes",
    );
    let mut probes: Vec<String> = std::fs::read_dir(root.join("gallery/probes"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("probe.json").is_file())
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    probes.sort();
    let lanes = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .clamp(1, 8);
    let outcomes: Vec<(String, Option<i32>, String)> = std::thread::scope(|s| {
        let chunks: Vec<&[String]> = probes.chunks(probes.len().div_ceil(lanes).max(1)).collect();
        let handles: Vec<_> = chunks
            .into_iter()
            .map(|chunk| {
                let (points, prefabs, scratch) = (&points, &prefabs, &scratch);
                s.spawn(move || {
                    chunk
                        .iter()
                        .map(|name| {
                            let out = scratch.join(format!("{name}-out"));
                            let o = build(&points.join(name), prefabs, &out, true);
                            let _ = std::fs::remove_dir_all(&out);
                            let _ = std::fs::remove_dir_all(points.join(name));
                            (
                                name.clone(),
                                o.status.code(),
                                String::from_utf8_lossy(&o.stderr).into_owned(),
                            )
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    });
    let _ = std::fs::remove_dir_all(&scratch);
    let internal: Vec<String> = outcomes
        .iter()
        .filter(|(_, code, _)| !matches!(code, Some(0..=3)))
        .map(|(name, code, log)| {
            let tail: Vec<&str> = log.lines().rev().take(6).collect();
            format!("{name} ({code:?}): {}", tail.join(" / "))
        })
        .collect();
    let by = |c: i32| {
        outcomes
            .iter()
            .filter(|(_, code, _)| *code == Some(c))
            .count()
    };
    eprintln!(
        "look binding (gallery probes): {} of {} probe(s) built --look — {} built, {} stopped \
         with a validation tier, {} with an analysis tier, {} with a build tier, {} internal",
        outcomes.len(),
        probes.len(),
        by(0),
        by(1),
        by(2),
        by(3),
        internal.len()
    );
    assert!(
        internal.is_empty(),
        "{} look build(s) of a gallery probe ended in an internal error:\n{}",
        internal.len(),
        internal.join("\n")
    );
    assert_eq!(outcomes.len(), probes.len(), "every probe is examined");
    assert!(!probes.is_empty(), "the gallery holds no probe");
}
