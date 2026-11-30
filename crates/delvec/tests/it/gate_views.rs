//! **The readers of a gate, per view** (spec-0145 §7, acceptance criterion 2).
//!
//! A gate's terms are private to the `dsl` crate, so the build is what proves
//! that no file under `crates/delvec/src` reads one without choosing a view.
//! This states the census that choice produced: for each of the three views,
//! every source file that calls it and how many times, with the totals. A view
//! no reader takes is red — a view nothing calls is one whose meaning nothing
//! exercises.
//!
//! A call is a `.written()`, `.to_act(` or `.to_abstain(` on a line of code;
//! a line that is a comment is not a call and is not counted.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The three views, as their calls are spelled.
const VIEWS: [(&str, &str); 3] = [
    ("written", ".written()"),
    ("to_act", ".to_act("),
    ("to_abstain", ".to_abstain("),
];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("read {}: {e}", dir.display()))
        .map(|e| e.expect("a directory entry").path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[test]
fn every_view_of_a_gate_has_readers_and_the_census_is_stated() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&root, &mut files);
    assert!(!files.is_empty(), "no source file under {}", root.display());

    let mut per_view: BTreeMap<&str, BTreeMap<String, usize>> = BTreeMap::new();
    for f in &files {
        let text = std::fs::read_to_string(f).expect("a source file reads");
        let rel = f
            .strip_prefix(&root)
            .expect("under src")
            .display()
            .to_string();
        for line in text.lines().filter(|l| !l.trim_start().starts_with("//")) {
            for (view, call) in VIEWS {
                let n = line.matches(call).count();
                if n > 0 {
                    *per_view
                        .entry(view)
                        .or_default()
                        .entry(rel.clone())
                        .or_default() += n;
                }
            }
        }
    }

    println!(
        "gate views: {} source file(s) under crates/delvec/src read",
        files.len()
    );
    let mut zero = Vec::new();
    for (view, _) in VIEWS {
        let readers = per_view.get(view).cloned().unwrap_or_default();
        let calls: usize = readers.values().sum();
        println!("  {view}: {calls} call(s) in {} file(s)", readers.len());
        for (file, n) in &readers {
            println!("    {file}: {n}");
        }
        if calls == 0 {
            zero.push(view);
        }
    }
    assert!(
        zero.is_empty(),
        "no reader takes the view(s) {zero:?}: a view nothing calls is one whose meaning \
         nothing exercises"
    );
}
