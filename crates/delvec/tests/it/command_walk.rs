//! One walk of the pinned command tree, over the gallery's emitted tree
//! (spec-0144 §5.1, §5.3).
//!
//! * **The agreement.** Every line of every vanilla function the gallery's
//!   primary ships is asked of the emitter's check (the finished tree's
//!   validation, `emit::validate_emitted`) and of the walk
//!   (`CommandTree::parse_line`); a line the two answer differently is red.
//!   The corpus is the gallery's whole emitted tree; the gallery's authored
//!   functions join it when a campaign can carry them. The count is printed.
//! * **The prefixes.** Every objective, tag and team an emitted line of the
//!   gallery names carries the prefix the emitter writes it under
//!   (`compiler::reserved`), so the prefix half of the engine's names and the
//!   emitted half agree.

use crate::common;

use std::collections::BTreeMap;
use std::path::Path;

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{BuildOutput, validate_emitted};
use delvec::compiler::reserved::reserved;

/// The gallery's primary, built once per run.
fn gallery() -> &'static Path {
    common::gallery_primary_built()
}

/// Every file of the built tree, by its path inside it.
fn tree_of(dir: &Path) -> BuildOutput {
    fn walk(base: &Path, dir: &Path, out: &mut BuildOutput) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                let rel = path
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, std::fs::read(&path).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

#[test]
fn the_emitters_check_and_the_walk_agree_on_every_gallery_line() {
    let out = tree_of(gallery());
    let tree = CommandTree::pinned();
    let refused_by_emitter: Vec<String> = validate_emitted(&out, tree)
        .into_iter()
        .map(|e| e.line)
        .collect();
    let (mut lines, mut parsed, mut ambiguous, mut functions) = (0usize, 0usize, 0usize, 0usize);
    let mut disagree = Vec::new();
    for (path, bytes) in &out {
        if !path.ends_with(".mcfunction") || path.starts_with("packtest-datapack/") {
            continue;
        }
        functions += 1;
        for line in std::str::from_utf8(bytes).unwrap().lines() {
            lines += 1;
            let walk = tree.parse_line(line);
            let emitter_ok = !refused_by_emitter.iter().any(|l| l == line);
            if walk.is_ok() != emitter_ok {
                disagree.push(format!("{path}: {line}"));
            }
            if let Ok(p) = walk {
                parsed += usize::from(!p.is_empty());
                ambiguous += usize::from(p.len() > 1);
            }
        }
    }
    println!(
        "command walk agreement: {lines} line(s) of {functions} emitted function(s) asked of \
         the emitter's check and of the walk, {parsed} with a parse ({ambiguous} with more \
         than one), {} refused by both, {} answered differently; authored lines: 0",
        refused_by_emitter.len(),
        disagree.len()
    );
    assert!(
        functions > 0 && lines > 0,
        "the corpus binds to the gallery"
    );
    assert!(disagree.is_empty(), "{disagree:#?}");
    assert!(refused_by_emitter.is_empty(), "{refused_by_emitter:#?}");
}

#[test]
fn every_objective_tag_and_team_the_gallery_emits_carries_its_prefix() {
    let out = tree_of(gallery());
    let r = reserved(&out);
    let counts: Vec<String> = r
        .emitted()
        .iter()
        .map(|(k, names)| format!("{} {}", k.name(), names.len()))
        .collect();
    println!(
        "engine names the gallery's emitted lines name: {}",
        counts.join(", ")
    );
    for kind in ["objective", "tag", "team"] {
        assert!(
            r.emitted().keys().any(|k| k.name() == kind),
            "the gallery names at least one {kind}"
        );
    }
    let unprefixed = r.unprefixed();
    assert!(unprefixed.is_empty(), "{unprefixed:?}");
}
