//! **The signal model covers what the emitter lays** (spec-0146 §4,
//! acceptance criteria 5 and 7), on every point of the gallery the build can
//! write: every block the finished tree's `space` lines lay that the rule
//! reads is one `DW1047`'s model holds possible in that cell, and every reader
//! of the world is judged. The measure is `signal::emitted_coverage`, taken by
//! the build where the tree, the world and the writes stand together and
//! written to `validation/signal.json`; a lever planted in an emitted line with
//! no write behind it reds it (`compiler::signal::tests`).
//!
//! The points are enumerated from the container: the primary and every
//! directory of `gallery/overlays/`, each materialised by
//! `tools/ci/gallery_domain.py` and built against the one prefab directory
//! `tools/ci/gallery-prefabs.py` produces, as the baseline builds them. Every
//! point assembles a world, so every one writes the ledger.

use crate::common;
use std::path::{Path, PathBuf};

fn python() -> std::process::Command {
    let mut cmd = std::process::Command::new(
        std::env::var("DELVEWRIGHT_PYTHON").unwrap_or_else(|_| "python3".to_string()),
    );
    common::build_toolchain(&mut cmd);
    cmd
}

fn run(cmd: &mut std::process::Command, what: &str) {
    let out = cmd.output().unwrap_or_else(|e| panic!("{what}: {e}"));
    assert!(
        out.status.success(),
        "{what} exited {:?}\n{}{}",
        out.status,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Every point of the gallery: the primary, then every overlay directory in
/// name order.
fn points(root: &Path) -> Vec<String> {
    let mut overlays: Vec<String> = std::fs::read_dir(root.join("gallery/overlays"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    overlays.sort();
    let mut all = vec!["primary".to_string()];
    all.extend(overlays);
    all
}

/// The `delvec` this test was built with, installed as a fresh file for
/// `tools/ci/gallery-prefabs.py`, and the path it was installed at.
///
/// The tool refuses an instrument whose mtime is older than the newest
/// compiler source in the checkout (`tools/lib/delvec_bin.py`). The binary
/// cargo hands a test (`CARGO_BIN_EXE_delvec`) is current with the tree by
/// cargo's own build graph — it is built in the same build as this test — but
/// its mtime is not: a test run from a nextest archive, as every CI partition
/// runs, extracts the binary with the build job's timestamp into a checkout
/// made later, and the tool refuses it as stale. So the binary is installed
/// as a fresh copy after the checkout, exactly as `.github/actions/delvec-binary`
/// installs the run's binary for the jobs that take it; the copy is the same
/// bytes, and cargo's build is what makes them current.
fn installed_delvec() -> PathBuf {
    let to = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("signal-emitted-delvec-{}", std::process::id()));
    let _ = std::fs::remove_file(&to);
    std::fs::copy(env!("CARGO_BIN_EXE_delvec"), &to)
        .unwrap_or_else(|e| panic!("installing the test's delvec at {}: {e}", to.display()));
    // A copy may carry the source's timestamps (a clone does, on macOS), so
    // the installed file's mtime is written here, as `install` writes it.
    std::fs::File::options()
        .write(true)
        .open(&to)
        .and_then(|f| f.set_modified(std::time::SystemTime::now()))
        .unwrap_or_else(|e| panic!("stamping {}: {e}", to.display()));
    assert_eq!(
        std::fs::read(&to).unwrap(),
        std::fs::read(env!("CARGO_BIN_EXE_delvec")).unwrap(),
        "the installed delvec is not the bytes cargo built"
    );
    to
}

/// Every point built, once per tree and engine: `<dir>/<point>/build`.
fn every_point_built() -> (PathBuf, Vec<String>) {
    let root = common::repo_root();
    let points = points(&root);
    let dir = common::built::built(
        "gallery-every-point-built",
        common::built::Inputs::new()
            .text("every gallery point, built against the full prefab directory")
            .tracked(&root, "gallery")
            .tracked(&root, "tools/ci/gallery_domain.py")
            .tracked(&root, "tools/ci/gallery-prefabs.py"),
        |dir| {
            let prefabs = dir.join("prefabs");
            let delvec = installed_delvec();
            run(
                python()
                    .arg(root.join("tools/ci/gallery-prefabs.py"))
                    .arg("--delvec")
                    .arg(&delvec)
                    .arg("--out")
                    .arg(&prefabs),
                "gallery-prefabs.py",
            );
            let _ = std::fs::remove_file(&delvec);
            for p in &points {
                run(
                    python()
                        .arg(root.join("tools/ci/gallery_domain.py"))
                        .args(["materialise", "--point", p])
                        .arg(dir.join(p).join("src")),
                    &format!("materialising `{p}`"),
                );
            }
            std::thread::scope(|s| {
                for p in &points {
                    let prefabs = &prefabs;
                    s.spawn(move || {
                        run(
                            std::process::Command::new(env!("CARGO_BIN_EXE_delvec"))
                                .arg("build")
                                .arg(dir.join(p).join("src"))
                                .arg("-o")
                                .arg(dir.join(p).join("build"))
                                .arg("--prefabs")
                                .arg(prefabs),
                            &format!("building `{p}`"),
                        );
                    });
                }
            });
        },
    );
    (dir, points)
}

#[test]
fn every_gallery_points_emitted_space_lines_are_covered_and_every_reader_judged() {
    let (dir, points) = every_point_built();
    let mut ledgers = 0;
    for p in &points {
        let out = dir.join(p).join("build");
        assert!(
            !out.join("validation/gate-signal.json").exists(),
            "`{p}`: the retired ledger is no longer written"
        );
        let path = out.join("validation/signal.json");
        assert!(
            path.is_file(),
            "`{p}` assembles a world and writes no signal.json"
        );
        ledgers += 1;
        let ledger: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let emitted = &ledger["emitted"];
        eprintln!("{p}: {}", ledger["line"].as_str().unwrap());
        eprintln!("{p}: {}", emitted["line"].as_str().unwrap());
        assert_eq!(ledger["pair_count"], 0, "`{p}`");
        assert_eq!(ledger["readers_judged"], ledger["readers"], "`{p}`");
        assert!(emitted["lines"].as_u64().unwrap() > 0, "`{p}`: {emitted}");
        assert_eq!(
            emitted["uncovered"].as_array().unwrap().len(),
            0,
            "`{p}`: {:#}",
            emitted["uncovered"]
        );
    }
    eprintln!(
        "{} point(s) of the gallery built, {ledgers} signal ledger(s) read, every one at zero \
         uncovered",
        points.len()
    );
    assert_eq!(ledgers, points.len());
    // The primary binds the measure: readers, and lines the model covers.
    let primary: serde_json::Value = serde_json::from_slice(
        &std::fs::read(dir.join("primary/build/validation/signal.json")).unwrap(),
    )
    .unwrap();
    assert!(primary["readers"].as_u64().unwrap() > 0);
    assert!(primary["emitted"]["space_lines"].as_u64().unwrap() > 0);
    assert!(primary["emitted"]["covered"].as_u64().unwrap() > 0);
}
