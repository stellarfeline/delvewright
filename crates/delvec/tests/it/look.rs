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

/// **Criterion 5 over the gallery**: for a derivation that records shortfalls,
/// `(the check that refuses them, the code, the committed probe that has
/// one)`. The derivations whose fixtures are their own crate's — the trap
/// gates (`v06_traps`), the stake table (`rest_behind_opened_door`), the wave
/// seats, lanes, walks, payloads, the branch transport, the party seats, the
/// authored account and the fixture pass — are bound there through
/// `common::build_and_look`.
const SHORTFALL_FIXTURES: &[(&str, &str, &str)] = &[
    ("plan/shortfalls", "DW0850", "two-plates-for-one-body"),
    (
        "plan/shortfalls",
        "DW0548",
        "a-way-only-a-free-trigger-opens",
    ),
    ("plan/shortfalls", "DW1080", "a-latch-no-press-sets"),
    (
        "plan/shortfalls",
        "DW1107",
        "a-donkey-ridden-again-from-where-it-was-left",
    ),
    ("plan/shortfalls", "DW1119", "a-course-nobody-starts"),
    (
        "plan/shortfalls",
        "DW1124",
        "a-mode-that-holds-the-next-step",
    ),
    ("build/dispense", "DW1166", "a-dispenser-facing-a-wall"),
    ("build/dispense", "DW1167", "a-dispense-with-no-dispenser"),
    ("build/holder-census", "DW1037", "a-stand-on-air"),
    ("world/pulses", "DW0994", "a-beat-in-solid-rock"),
];

/// A derivation that cannot derive (spec-0151 §3), `(the code, the committed
/// probe that has one, words only the derivation's stop says)`: stopped in
/// every mode. `DW1149` has a document arm too (the content checks); the
/// words are `sculk::solid_body_frames`' own, so the stop held is the
/// derivation's.
const UNDERIVABLE_FIXTURE: (&str, &str, &str) = (
    "DW1149",
    "a-ghast-made-in-the-works",
    "and nothing bounds where it may go",
);

/// The probes `names` materialised into `dest`, one directory each, by
/// `tools/ci/gallery_domain.py` — the one authority on what a point is. Each
/// test materialises its own, since a build writes beside its campaign.
fn materialise_probes(dest: &Path, names: &[&str]) {
    run(
        common::python()
            .arg(common::repo_root().join("tools/ci/gallery_domain.py"))
            .arg("probes")
            .arg(dest)
            .args(names),
        "materialising the probes",
    );
}

fn run(cmd: &mut Command, what: &str) {
    let o = cmd.output().unwrap_or_else(|e| panic!("{what}: {e}"));
    assert!(
        o.status.success(),
        "{what} exited {:?}\n{}{}",
        o.status,
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
}

/// Every probe under `gallery/probes/`, by name, sorted.
fn gallery_probes() -> Vec<String> {
    let mut probes: Vec<String> = std::fs::read_dir(common::repo_root().join("gallery/probes"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("probe.json").is_file())
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    probes.sort();
    probes
}

/// **Criterion 5, one fixture**: the derivation's shortfall is refused by the
/// proven build with its code and the shortfall's words, and counted by the
/// look build. One test a fixture, so a partition holds one cold build of the
/// gallery rather than all of them (spec-0126 §5.4: a slow test's remedy is a
/// split).
fn shortfall_fixture(i: usize) {
    let (derivation, code, probe) = SHORTFALL_FIXTURES[i];
    let prefabs = common::gallery_prefabs_full();
    let scratch = scratch(&format!("shortfall-{i}"));
    materialise_probes(&scratch.join("points"), &[probe]);
    let campaign = scratch.join("points").join(probe);
    let out = scratch.join("out");
    let proven = build(&campaign, &prefabs, &out, false);
    let plog = String::from_utf8_lossy(&proven.stderr).into_owned();
    assert!(
        matches!(proven.status.code(), Some(1..=3)),
        "{derivation} ({code}): the proven build did not refuse ({:?}):\n{plog}",
        proven.status.code()
    );
    let refusal = plog
        .lines()
        .find(|l| l.starts_with(&format!("{code} [error]")) || l.contains(&format!("{code}]")))
        .unwrap_or_else(|| panic!("{derivation}: the proven build refused without {code}:\n{plog}"))
        .to_string();
    let look = build(&campaign, &prefabs, &out, true);
    let llog = String::from_utf8_lossy(&look.stderr).into_owned();
    assert!(
        look.status.success(),
        "{derivation} ({code}): the look build failed ({:?}):\n{llog}",
        look.status.code()
    );
    let line = llog
        .lines()
        .find(|l| l.starts_with("look: unproven — "))
        .unwrap_or_else(|| panic!("{derivation}: the look build says nothing of itself"));
    let short: usize = line
        .split("; ")
        .nth(1)
        .and_then(|t| t.split(' ').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    assert!(
        short > 0 && line.contains(&format!("{code}: ")),
        "{derivation}: the look build did not count the {code} shortfall: `{line}`"
    );
    let words = line
        .split(&format!("{code}: "))
        .nth(1)
        .and_then(|w| w.split(['…', ';', ')']).next())
        .unwrap_or_default()
        .trim()
        .to_string();
    assert!(
        !words.is_empty() && refusal.contains(&words),
        "{derivation}: the proven refusal is not the shortfall's words `{words}`: {refusal}"
    );
    let _ = std::fs::remove_dir_all(&scratch);
    eprintln!(
        "shortfall binding (gallery): {derivation} ({code}) on `{probe}`, refused by the proven \
         build with its code and counted by the look build ({short} shortfall(s))"
    );
}

/// One test for each row of [`SHORTFALL_FIXTURES`], by its index; the count is
/// held to the table by [`every_shortfall_fixture_has_its_test`].
macro_rules! shortfall_tests {
    ($($name:ident = $i:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                shortfall_fixture($i);
            }
        )*
        const SHORTFALL_TESTS: &[usize] = &[$($i),*];
    };
}

shortfall_tests! {
    a_gallery_shortfall_is_refused_where_it_was_00 = 0,
    a_gallery_shortfall_is_refused_where_it_was_01 = 1,
    a_gallery_shortfall_is_refused_where_it_was_02 = 2,
    a_gallery_shortfall_is_refused_where_it_was_03 = 3,
    a_gallery_shortfall_is_refused_where_it_was_04 = 4,
    a_gallery_shortfall_is_refused_where_it_was_05 = 5,
    a_gallery_shortfall_is_refused_where_it_was_06 = 6,
    a_gallery_shortfall_is_refused_where_it_was_07 = 7,
    a_gallery_shortfall_is_refused_where_it_was_08 = 8,
    a_gallery_shortfall_is_refused_where_it_was_09 = 9,
}

/// **Criterion 5's binding**: every row of the table has exactly one test, so
/// the split binds every derivation the table names.
#[test]
fn every_shortfall_fixture_has_its_test() {
    let mut held: Vec<usize> = SHORTFALL_TESTS.to_vec();
    held.sort_unstable();
    assert_eq!(
        held,
        (0..SHORTFALL_FIXTURES.len()).collect::<Vec<_>>(),
        "a shortfall fixture with no test, or a test with no fixture"
    );
    let derivations: BTreeMap<&str, ()> = SHORTFALL_FIXTURES
        .iter()
        .map(|(d, _, _)| (*d, ()))
        .collect();
    eprintln!(
        "shortfall binding (gallery): {} derivation(s) bound by {} fixture(s), one test each",
        derivations.len(),
        SHORTFALL_FIXTURES.len()
    );
}

/// A solid body whose reach nothing bounds is underivable (`DW1149`): the
/// proven build and the look build stop with the same code, the look build
/// writing no tree.
#[test]
fn an_underivable_gallery_input_stops_in_every_mode() {
    let prefabs = common::gallery_prefabs_full();
    let scratch = scratch("underivable");
    materialise_probes(&scratch.join("points"), &[UNDERIVABLE_FIXTURE.1]);
    let campaign = scratch.join("points").join(UNDERIVABLE_FIXTURE.1);
    let out = scratch.join("underivable-out");
    for look in [false, true] {
        let o = build(&campaign, &prefabs, &out, look);
        let log = String::from_utf8_lossy(&o.stderr).into_owned();
        assert!(
            matches!(o.status.code(), Some(1..=3))
                && log.lines().any(|l| l
                    .starts_with(&format!("{} [error]", UNDERIVABLE_FIXTURE.0))
                    && l.contains(UNDERIVABLE_FIXTURE.2)),
            "{} (look: {look}): the build did not stop at the derivation with the code ({:?}):\n{log}",
            UNDERIVABLE_FIXTURE.0,
            o.status.code()
        );
    }
    assert!(
        !out.join("manifest.json").exists(),
        "an underivable input writes no tree"
    );
    let _ = std::fs::remove_dir_all(&scratch);
}

/// **Criterion 6 over the gallery's refusal probes, one shard**: the probes at
/// positions `k − 1` modulo [`PROBE_SHARDS`] of the sorted list under
/// `gallery/probes/` — the primary plus one declared edit the engine must
/// refuse — materialised and built `--look` against the prefab directory the
/// coverage gate builds them with. Each ends with success or a diagnostic's
/// tier, never the internal one. A shard states how many it built and how each
/// of the rest stopped, and refuses a run that examined fewer probes than its
/// positions hold. The probes are split as the coverage gate splits them, so
/// no partition holds the whole sweep (spec-0126 §5.4).
fn probe_shard(k: usize) {
    let probes = gallery_probes();
    assert!(
        probes.len() >= PROBE_SHARDS,
        "the gallery holds {} probe(s), fewer than its {PROBE_SHARDS} shards",
        probes.len()
    );
    let mine: Vec<&str> = probes
        .iter()
        .enumerate()
        .filter(|(i, _)| i % PROBE_SHARDS == k - 1)
        .map(|(_, n)| n.as_str())
        .collect();
    let prefabs = common::gallery_prefabs_full();
    let scratch = scratch(&format!("probes-{k}"));
    let points = scratch.join("points");
    materialise_probes(&points, &mine);
    let lanes = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .clamp(1, 8);
    let outcomes: Vec<(String, Option<i32>, String)> = std::thread::scope(|s| {
        let chunks: Vec<&[&str]> = mine.chunks(mine.len().div_ceil(lanes).max(1)).collect();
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
                                name.to_string(),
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
        "look binding (gallery probes, shard {k} of {PROBE_SHARDS}): {} of {} probe(s) at this \
         shard's positions, of {} in the gallery, built --look — {} built, {} stopped with a \
         validation tier, {} with an analysis tier, {} with a build tier, {} internal",
        outcomes.len(),
        mine.len(),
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
    assert_eq!(
        outcomes.len(),
        mine.len(),
        "every probe of the shard is examined"
    );
    assert!(!mine.is_empty(), "shard {k} holds no probe");
}

/// One test for each shard of the probe sweep, by its number from one; the
/// shards are held to [`PROBE_SHARDS`] by
/// [`the_probe_shards_cover_every_probe_once`].
macro_rules! probe_shards {
    ($($name:ident = $k:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                probe_shard($k);
            }
        )*
        const PROBE_SHARD_TESTS: &[usize] = &[$($k),*];
    };
}

/// How many shards the probe sweep is split into.
const PROBE_SHARDS: usize = 12;

probe_shards! {
    no_look_build_of_a_gallery_probe_ends_in_an_internal_error_01_of_12 = 1,
    no_look_build_of_a_gallery_probe_ends_in_an_internal_error_02_of_12 = 2,
    no_look_build_of_a_gallery_probe_ends_in_an_internal_error_03_of_12 = 3,
    no_look_build_of_a_gallery_probe_ends_in_an_internal_error_04_of_12 = 4,
    no_look_build_of_a_gallery_probe_ends_in_an_internal_error_05_of_12 = 5,
    no_look_build_of_a_gallery_probe_ends_in_an_internal_error_06_of_12 = 6,
    no_look_build_of_a_gallery_probe_ends_in_an_internal_error_07_of_12 = 7,
    no_look_build_of_a_gallery_probe_ends_in_an_internal_error_08_of_12 = 8,
    no_look_build_of_a_gallery_probe_ends_in_an_internal_error_09_of_12 = 9,
    no_look_build_of_a_gallery_probe_ends_in_an_internal_error_10_of_12 = 10,
    no_look_build_of_a_gallery_probe_ends_in_an_internal_error_11_of_12 = 11,
    no_look_build_of_a_gallery_probe_ends_in_an_internal_error_12_of_12 = 12,
}

/// **Criterion 6's binding**: the shards are exactly `1..=PROBE_SHARDS`, so
/// every probe's position falls in one shard and no shard is missing; states
/// the probe count the shards split.
#[test]
fn the_probe_shards_cover_every_probe_once() {
    let mut held: Vec<usize> = PROBE_SHARD_TESTS.to_vec();
    held.sort_unstable();
    assert_eq!(
        held,
        (1..=PROBE_SHARDS).collect::<Vec<_>>(),
        "a probe shard with no test, or a test with no shard"
    );
    let probes = gallery_probes();
    assert!(!probes.is_empty(), "the gallery holds no probe");
    eprintln!(
        "look binding (gallery probes): {} probe(s) split over {PROBE_SHARDS} shard test(s), one \
         position each",
        probes.len()
    );
}

/// **A wave with no room is left out alone**: two waves of a campaign, one
/// asking more seats than its room has. The proven build refuses it; the look
/// build writes the other wave's spawn, and warns of the one it left out by
/// name.
#[test]
fn a_look_leaves_out_only_the_wave_it_cannot_seat() {
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR")).join("look-one-wave");
    let _ = std::fs::remove_dir_all(&scratch);
    let campaign = scratch.join("souls-bonfire");
    for (rel, bytes) in read_tree(&common::compiler_fixtures_dir().join("souls-bonfire")) {
        let to = campaign.join(rel);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(to, bytes).unwrap();
    }
    let quests = campaign.join("quests.json");
    let mut doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&quests).unwrap()).unwrap();
    let waves = doc["content"]["waves"].as_array_mut().unwrap();
    assert_eq!(waves.len(), 2, "the fixture's premise");
    assert_eq!(waves[1]["id"], "wave/ambush");
    waves[1]["mobs"][0]["count"] = 600.into();
    std::fs::write(&quests, serde_json::to_vec(&doc).unwrap()).unwrap();

    let prefabs = common::prefabs_dir();
    let proven = build(&campaign, &prefabs, &scratch.join("proven"), false);
    let words = String::from_utf8_lossy(&proven.stderr);
    assert_eq!(proven.status.code(), Some(3), "{words}");
    assert!(words.contains("DW0312"), "{words}");

    let out = scratch.join("look");
    let look = build(&campaign, &prefabs, &out, true);
    let words = String::from_utf8_lossy(&look.stderr);
    assert!(look.status.success(), "{words}");
    let warned: Vec<&str> = words
        .lines()
        .filter(|l| l.starts_with("DW0312 [warning] look: "))
        .collect();
    assert_eq!(warned.len(), 1, "{words}");
    assert!(warned[0].contains("wave/ambush"), "{}", warned[0]);
    let function = out.join("datapack/data/souls-bonfire/function");
    assert!(function.join("spawn_guards.mcfunction").is_file());
    assert!(!function.join("spawn_ambush.mcfunction").is_file());
}
