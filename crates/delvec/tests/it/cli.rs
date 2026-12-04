//! Process-level CLI tests: exit-code + diagnostic matrix, and the ADR-0006
//! double-build byte-identity determinism gate.

use crate::common;

use delvewright_dsl::DSL_VERSION;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_delvec");

fn delvec(args: &[&str]) -> Output {
    Command::new(BIN).args(args).output().expect("run delvec")
}

fn code(out: &Output) -> i32 {
    out.status.code().unwrap_or(-1)
}

fn tmp(name: &str) -> std::path::PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn version_line() {
    let out = delvec(&["--version"]);
    assert_eq!(code(&out), 0);
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(
        s.contains(&format!("delvec {}", env!("CARGO_PKG_VERSION"))),
        "{s}"
    );
    // spec-0031 raised the implemented DSL to 0.10.0, in three additive parts:
    // runtime state — the stage-5 `state[]` declaration, the
    // `set-state`/`add-state`/`clear-state` verbs and the `requires_state`
    // numeric comparison carried by every gate consumer — the campaign-wide
    // `on_death` bundle, effect root R7, and the stage-5 `lethal_volumes`
    // declaration. 0.11.0 carries two surfaces and one obligation: spec-0034's
    // per-body `traversal` declaration — what a body can do when it moves —
    // carried by the stage-2 NPC and the stage-5 actor through one shared type;
    // and the press-answer lift, a `narrate` `actionbar` style (the reply strip
    // every compiler-written line already used) plus a trigger's `audience:
    // presser` (dispatch as the player who right-clicked), which together make
    // "a pressable thing answers the presser" an ordinary trigger and retire
    // `close-gate`'s private copy of it. The obligation is `DW0429`: at 0.11.0 a
    // sealed body nothing answers is an error.
    // 0.12.0 (spec-0042) adds one verb: `open-way`, a campaign opening a placed
    // piece's contingent way — the broken flight a beat repairs, the bridge a
    // beat lowers. It carries no region, no block and no sign; all three come
    // from the piece's own exported metadata, so the effect and the building
    // cannot disagree about what a way is.
    // 0.13.0 (spec-0049) adds two documents and no field: `geometry-brief.json`,
    // the whole map's written brief reduced to a list of named numbers, and
    // `layout-graph.json`, the campaign's space as a graph — places, the
    // connections between them, the authored critical path, and where each quest
    // beat happens. No coordinate appears in either; the embedding is a later
    // stage's document.
    // 0.14.0 (spec-0049) adds one document and no field: `site-plan.json`, the
    // geometric embedding of that graph and the whole map's design of record —
    // the region, a box per place, a seam per connection on a face the two boxes
    // share, the mass the whole itself owns, and the guarded comparisons that
    // hold all of it to the brief's numbers. It is a version of its own because
    // a version names one surface, and a campaign at 0.13.0 states its space as
    // a graph with no way to embed it, which is exactly the state the ordering
    // wants reachable.
    // 0.15.0 (spec-0050) adds one document and no field: `detail-plan.json`,
    // which piece stands in which of the plan's places. It has no coordinate, no
    // region, no extent, no datum, no seam and no offset — absent fields, not
    // optional ones — so a part is structurally unable to move the box the whole
    // gave it, and the only path from a binding to placed bytes is the compiler
    // computing the frame from the site plan inside `Plan::build`.
    // 0.16.0 (spec-0026) generalizes the stage-1 `horizon` from one of two names
    // into a base and that base's params, and lands `valley` — the first base
    // that BUILDS terrain instead of picking a world generator. The two string
    // shorthands that predate it stay writable where they always were and their
    // output does not move; what the version buys is a spelling for something
    // the old surface had none for.
    // 0.17.0 (spec-0051) makes `mandatory: false` legal on a stage-4 quest. It
    // adds no field — `mandatory` has existed since v0 and was refused at every
    // version — and changes what the completability proof MEANS: below it every
    // quest is on the critical path by refusal, and at it the mainline is proven
    // in the skip world, the replay in which no optional objective is ever
    // completed. No committed document carries the value, so every campaign that
    // compiled before compiles byte-identically.
    // 0.18.0 (spec-0052) lets a layout-graph node declare `stations[]` — the
    // named places INSIDE a place — and those names join the campaign's anchor
    // vocabulary at the same authority as every synthesized one. It widens what
    // a quest is ENTITLED TO NAME, which is orthogonal to every surface below
    // it: a campaign at 0.17.0 states its space as a graph, embeds it as a plan
    // and details its places, and still has no way to name the fire pit in the
    // camp. No committed document carries `stations[]`, so every campaign that
    // compiled before compiles byte-identically.
    // 0.19.0 (spec-0053) is a place that is a ROUTE and a hand-off that is not a
    // DOOR: a site-plan seam declares a `contact` span in place of a standard
    // `opening`. One number for both halves because they are the same claim seen
    // from each side of a boundary — a route is a place and a front is a meeting the standard opening set cannot name —
    // and a campaign that could state the first and not the second would have a
    // cliff road it could only join to the world through a doorway, which is the
    // workaround the version exists to remove. No committed document carries
    // either surface, so every campaign that compiled before compiles
    // byte-identically.
    assert!(s.contains(&format!("dsl {DSL_VERSION}")), "{s}");
    assert!(s.contains("mc 1.21.11"), "{s}");
}

#[test]
fn valid_campaign_validates_and_analyzes() {
    let hw = common::hello_world_dir();
    let pf = common::prefabs_dir();
    let v = delvec(&[
        "validate",
        hw.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
    ]);
    assert_eq!(
        code(&v),
        0,
        "validate: {}",
        String::from_utf8_lossy(&v.stdout)
    );
    let a = delvec(&[
        "analyze",
        hw.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
    ]);
    assert_eq!(
        code(&a),
        0,
        "analyze: {}",
        String::from_utf8_lossy(&a.stdout)
    );
}

#[test]
fn build_is_byte_identical_across_runs() {
    let hw = common::hello_world_dir();
    let pf = common::prefabs_dir();
    let out_a = tmp("det-a");
    let out_b = tmp("det-b");
    for out in [&out_a, &out_b] {
        let r = delvec(&[
            "build",
            hw.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
            "--prefabs",
            pf.to_str().unwrap(),
        ]);
        assert_eq!(code(&r), 0, "build: {}", String::from_utf8_lossy(&r.stderr));
    }
    let a = read_tree(&out_a);
    let b = read_tree(&out_b);
    assert_eq!(a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>());
    for (path, bytes) in &a {
        assert_eq!(bytes, &b[path], "byte mismatch in {path}");
    }
    // Sanity: the tree actually contains the key contract outputs.
    assert!(a.contains_key("manifest.json"));
    assert!(a.contains_key("critical-path.json"));
    assert!(a.contains_key("datapack/pack.mcmeta"));
    assert!(a.contains_key("server/server.properties"));
}

#[test]
fn invalid_fixtures_exit_1_with_expected_code() {
    let dir = common::dsl_invalid_dir();
    let pf = common::prefabs_dir();
    let mut count = 0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let patch: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let expect = patch["expect"].as_str().unwrap();
        let stem = path.file_stem().unwrap().to_str().unwrap();
        let camp = tmp(&format!("inv-{stem}"));
        common::materialize(&patch, &camp);
        common::declare_story_dir(&camp);
        // A fixture of a `report` code (spec-0151 §7) refuses only under its
        // declared intent; without it the same campaign validates, the code
        // reported.
        if let Some(intent) = delvewright_dsl::diagnostic::kind_of(expect).and_then(|k| k.intent())
        {
            let out = delvec(&[
                "validate",
                camp.to_str().unwrap(),
                "--prefabs",
                pf.to_str().unwrap(),
                "--json",
            ]);
            let stdout = String::from_utf8_lossy(&out.stdout);
            assert_eq!(
                code(&out),
                0,
                "fixture {stem} reports undeclared:\n{stdout}"
            );
            assert!(
                stdout.contains(expect),
                "fixture {stem}: {expect} reported:\n{stdout}"
            );
            common::outcome::declare_intents(&camp, &[intent.name()]);
        }

        let out = delvec(&[
            "validate",
            camp.to_str().unwrap(),
            "--prefabs",
            pf.to_str().unwrap(),
            "--json",
        ]);
        let stdout = String::from_utf8_lossy(&out.stdout);

        // DW0143 is registry-dependent: the fixture's "unknown" item
        // (`minecraft:diamond_hoe`) is rejected by the DSL's 5-item vendored
        // subset but is a REAL 1.21.11 item. The compiler injects the full
        // registry, so it correctly accepts it (exit 0) — proving the full
        // registry is wired. See `full_item_registry_accepts_real_items`.
        if expect == "DW0143" {
            assert_eq!(
                code(&out),
                0,
                "DW0143 fixture should pass against the full registry"
            );
            count += 1;
            continue;
        }

        assert_eq!(
            code(&out),
            1,
            "fixture {stem} should exit 1 (validation failure)"
        );
        assert!(
            stdout.contains(expect),
            "fixture {stem}: expected code {expect} in diagnostics:\n{stdout}"
        );
        count += 1;
    }
    assert!(
        count >= 20,
        "expected the full invalid-fixture matrix, saw {count}"
    );
}

#[test]
fn keep_crawl_builds_and_double_build_is_byte_identical() {
    let kc = common::keep_crawl_dir();
    let pf = common::prefabs_dir();
    let out_a = tmp("kc-det-a");
    let out_b = tmp("kc-det-b");
    for out in [&out_a, &out_b] {
        let r = delvec(&[
            "build",
            kc.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
            "--prefabs",
            pf.to_str().unwrap(),
        ]);
        assert_eq!(
            code(&r),
            0,
            "keep-crawl build: {}",
            String::from_utf8_lossy(&r.stderr)
        );
    }
    let a = read_tree(&out_a);
    let b = read_tree(&out_b);
    assert_eq!(a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>());
    for (path, bytes) in &a {
        assert_eq!(bytes, &b[path], "keep-crawl byte mismatch in {path}");
    }
    // The pool area shipped several distinct structures.
    let structures = a.keys().filter(|p| p.contains("/structure/keep-")).count();
    assert!(
        structures >= 3,
        "multiple keep pieces shipped, saw {structures}"
    );
}

/// **The build does not depend on where it was launched from** (ADR-0006, and
/// `CLAUDE.md`'s forbidden zone on ambient state).
///
/// The double-build gate above runs both of its builds in ONE process with one
/// working directory, so it is structurally blind to a value the compiler reads
/// out of the filesystem ABOVE the inputs it was handed. One such value shipped:
/// `manifest.json`'s `content_sha` walked up from `std::env::current_dir()` for
/// a `versions.toml` and copied its `[content].sha`. The same campaign, the same
/// prefabs and the same seed then produced a different `manifest.json` from the
/// engine checkout (`f38ed73a…`) than from anywhere else (`unpinned`) — and the
/// content release workflow had to rewrite the engine's `versions.toml` before
/// building to make the field say something true.
///
/// So this is the perturbation the other gate cannot make: one build from a
/// directory that CONTAINS a `versions.toml` naming a pin, one from a sibling
/// that does not. The two directories are constructed here rather than borrowed
/// from the machine, so the discriminating condition is a fact of the test and
/// never of what happens to sit above `$TMPDIR` on some runner. Nothing else
/// about the two runs differs: both name the campaign and the prefab directory
/// by absolute path, exactly as the skill tells an author to.
#[test]
fn the_working_directory_cannot_reach_the_build() {
    let hw = common::hello_world_dir();
    let pf = common::prefabs_dir();

    let here = tmp("cwd-pinned");
    std::fs::write(
        here.join("versions.toml"),
        // A pin the walk-up would find in the cwd itself, before any real one
        // further up. Deliberately not the repository's own value: the two runs
        // have to be able to disagree for the test to be able to fail.
        "[content]\nsha = \"0123456789abcdef0123456789abcdef01234567\"\n",
    )
    .unwrap();
    let elsewhere = tmp("cwd-bare");

    let mut trees = Vec::new();
    for (i, cwd) in [&here, &elsewhere].into_iter().enumerate() {
        let out = tmp(&format!("cwd-out-{i}"));
        let r = Command::new(BIN)
            .current_dir(cwd)
            .args([
                "build",
                hw.to_str().unwrap(),
                "-o",
                out.to_str().unwrap(),
                "--prefabs",
                pf.to_str().unwrap(),
            ])
            .output()
            .expect("run delvec");
        assert_eq!(
            code(&r),
            0,
            "build from {}: {}",
            cwd.display(),
            String::from_utf8_lossy(&r.stderr)
        );
        trees.push(read_tree(&out));
    }

    let (a, b) = (&trees[0], &trees[1]);
    assert_eq!(
        a.keys().collect::<Vec<_>>(),
        b.keys().collect::<Vec<_>>(),
        "the two builds emitted different path sets"
    );
    assert!(
        !a.is_empty(),
        "zero emitted paths compared — this gate binds to nothing"
    );
    for (path, bytes) in a {
        assert_eq!(
            bytes, &b[path],
            "{path} differs between a build launched from a directory holding a \
             versions.toml and one launched from a bare directory. Something the \
             compiler emitted is a function of the working directory rather than \
             of the documents, prefabs and flags it was given."
        );
    }
}

/// The two `DW03xx` build/solver diagnostics: an unsatisfiable required anchor
/// (`DW0302`) and a `pieces` range too small for the required roles (`DW0303`).
/// Both pass validate + analyze (the DSL cannot see pool-area anchors) and fail
/// at build with exit 3 and their exact code in `--json`.
#[test]
fn pool_build_diagnostics_exit_3_with_dw03xx() {
    let pf = common::prefabs_dir();
    for (fixture, expect) in [
        ("keep-unsatisfiable-anchor.json", "DW0302"),
        ("keep-range-too-small.json", "DW0303"),
    ] {
        let patch: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(common::compiler_fixtures_dir().join(fixture)).unwrap(),
        )
        .unwrap();
        let camp = tmp(&format!("pool-{expect}"));
        common::materialize_from(&common::keep_crawl_dir(), &patch, &camp);
        common::declare_story_dir(&camp);

        // validate + analyze pass (pool anchors are invisible to the DSL layer).
        let v = delvec(&[
            "analyze",
            camp.to_str().unwrap(),
            "--prefabs",
            pf.to_str().unwrap(),
        ]);
        assert_eq!(code(&v), 0, "{fixture}: analyze should pass");

        let out = tmp(&format!("pool-{expect}-out"));
        let b = delvec(&[
            "build",
            camp.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
            "--prefabs",
            pf.to_str().unwrap(),
            "--json",
        ]);
        assert_eq!(code(&b), 3, "{fixture}: build should exit 3");
        let stdout = String::from_utf8_lossy(&b.stdout);
        assert!(
            stdout.contains(expect),
            "{fixture}: expected {expect} in build diagnostics:\n{stdout}"
        );
    }
}

/// Gate-aware reachability (M2 fix 7, DW0306): a layout where an objective's
/// anchor is sealed behind a gate that only a later objective opens passes
/// validate + analyze (neither models sealed gates) but fails at build with exit 3
/// and DW0306. The clean keep-trial fixture (gate opened when the keeper is
/// greeted) builds fine — the same solver/seed, only the open-gate timing differs.
#[test]
fn gate_deadlock_exits_3_with_dw0305() {
    let pf = common::prefabs_dir();
    let patch: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(
            common::compiler_fixtures_dir().join("keep-trial-gate-deadlock.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let camp = tmp("gate-deadlock");
    common::materialize_from(&common::keep_trial_dir(), &patch, &camp);
    common::declare_story_dir(&camp);
    // This build-error fixture alters keep-trial's strings; it is not an i18n test,
    // so drop the language declaration + sidecar (would otherwise fail coverage).
    common::make_english_only(&camp);

    // validate + analyze pass — sealed-gate reachability is invisible to them.
    let a = delvec(&[
        "analyze",
        camp.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
    ]);
    assert_eq!(
        code(&a),
        0,
        "analyze should pass: {}",
        String::from_utf8_lossy(&a.stdout)
    );

    // build fails at DW0306.
    let out = tmp("gate-deadlock-out");
    let b = delvec(&[
        "build",
        camp.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(code(&b), 3, "gate deadlock should exit 3");
    let stdout = String::from_utf8_lossy(&b.stdout);
    assert!(stdout.contains("DW0306"), "expected DW0306:\n{stdout}");

    // The clean keep-trial (gate opened at the greeting) builds fine.
    let clean = tmp("gate-clean-out");
    let r = delvec(&[
        "build",
        common::keep_trial_dir().to_str().unwrap(),
        "-o",
        clean.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
    ]);
    assert_eq!(
        code(&r),
        0,
        "clean keep-trial builds: {}",
        String::from_utf8_lossy(&r.stderr)
    );
}

#[test]
fn unreachable_finale_exits_2_with_dw0201() {
    let patch: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(common::compiler_fixtures_dir().join("unreachable-finale.json"))
            .unwrap(),
    )
    .unwrap();
    let pf = common::prefabs_dir();
    let camp = tmp("unreachable-finale");
    common::materialize(&patch, &camp);
    common::declare_story_dir(&camp);

    // validate passes (no DSL rule violated) ...
    let v = delvec(&[
        "validate",
        camp.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
    ]);
    assert_eq!(
        code(&v),
        0,
        "validate should pass: {}",
        String::from_utf8_lossy(&v.stdout)
    );

    // ... but analyze rejects it with exit 2 and DW0201.
    let a = delvec(&[
        "analyze",
        camp.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(code(&a), 2, "analyze should exit 2");
    let stdout = String::from_utf8_lossy(&a.stdout);
    assert!(stdout.contains("DW0201"), "expected DW0201:\n{stdout}");
    // The finale is armed by a quest that waits on the finale's own flag, so it
    // never activates — the same deep fixpoint that proves the finale
    // unreachable also proves the quest itself is a dead branch (DW0202): the
    // two codes are companions here.
    assert!(stdout.contains("DW0202"), "expected DW0202:\n{stdout}");

    // build also stops at analysis (exit 2), never emitting.
    let out = tmp("unreachable-out");
    let b = delvec(&[
        "build",
        camp.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
    ]);
    assert_eq!(code(&b), 2, "build should exit 2 on unreachable finale");
}

/// `DW0204`: a campaign whose two endings are both unconditionally completable
/// puts both on one critical path, so the first ending's `campaign-complete`
/// fires mid-path — the delve would end before the finale. `validate` passes
/// (nothing structural is wrong); only the flow model's ordered path replay sees
/// it, at exit 2 like every other `DW02xx`.
#[test]
fn incoherent_critical_path_exits_2_with_dw0204() {
    let camp = tmp("double-ending");
    let mut quests: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(
            common::compiler_fixtures_dir().join("branch-endings/quests.json"),
        )
        .unwrap(),
    )
    .unwrap();
    // Strip every flag gate: both endings become reachable in one playthrough.
    for quest in quests["content"]["quests"].as_array_mut().unwrap() {
        for obj in quest["objectives"].as_array_mut().unwrap() {
            obj.as_object_mut().unwrap().remove("requires_flags");
        }
        if let Some(map) = quest
            .get_mut("on_objective_complete")
            .and_then(|m| m.as_object_mut())
        {
            for effs in map.values_mut() {
                for e in effs.as_array_mut().unwrap() {
                    e.as_object_mut().unwrap().remove("requires_flags");
                }
            }
        }
    }
    common::materialize_from(
        &common::compiler_fixtures_dir().join("branch-endings"),
        &serde_json::json!({ "documents": { "quests": quests } }),
        &camp,
    );
    // With no gate left there is no fork, so the declared branch point goes too.
    common::patch_file(&camp.join("quest-plan.json"), |d| {
        d["content"]
            .as_object_mut()
            .unwrap()
            .remove("branch_points");
    });
    let pf = common::prefabs_dir();

    let v = delvec(&[
        "validate",
        camp.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
    ]);
    assert_eq!(
        code(&v),
        0,
        "validate should pass: {}",
        String::from_utf8_lossy(&v.stdout)
    );

    let a = delvec(&[
        "analyze",
        camp.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(code(&a), 2, "analyze should exit 2");
    let stdout = String::from_utf8_lossy(&a.stdout);
    assert!(stdout.contains("DW0204"), "expected DW0204:\n{stdout}");

    let b = delvec(&[
        "build",
        camp.to_str().unwrap(),
        "-o",
        camp.join("out").to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
    ]);
    assert_eq!(code(&b), 2, "build must refuse an incoherent critical path");
}

/// `DW0203`: an objective can never complete because its own `requires_flags`
/// gate can only ever be satisfied by an effect on its *own* completion (a
/// self-cycle) — a genuinely deep reachability deadlock no static DSL rule
/// catches (see `self-flag-deadlock.json`).
#[test]
fn self_flag_deadlock_exits_2_with_dw0203() {
    let patch: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(common::compiler_fixtures_dir().join("self-flag-deadlock.json"))
            .unwrap(),
    )
    .unwrap();
    let pf = common::prefabs_dir();
    let camp = tmp("self-flag-deadlock");
    common::materialize(&patch, &camp);
    common::declare_story_dir(&camp);

    // validate passes (DW0172 does not fire: flag/loop IS produced by a real
    // set-flag effect; the dialogue-level checks don't see the self-cycle either).
    let v = delvec(&[
        "validate",
        camp.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
    ]);
    assert_eq!(
        code(&v),
        0,
        "validate should pass: {}",
        String::from_utf8_lossy(&v.stdout)
    );

    let a = delvec(&[
        "analyze",
        camp.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(code(&a), 2, "analyze should exit 2");
    let stdout = String::from_utf8_lossy(&a.stdout);
    assert!(stdout.contains("DW0203"), "expected DW0203:\n{stdout}");
}

/// `DW0300`: the prefab metadata resolves fine (the solver places the piece),
/// but the referenced `.nbt` structure file is missing from the prefabs dir at
/// build time — a prefab-library defect, not a campaign one. Uses a private
/// copy of the real prefabs dir (never mutate `campaigns/prefabs` itself, which
/// is a checkout of the separate content repo).
#[test]
fn missing_structure_file_exits_3_with_dw0300() {
    let prefabs_copy = tmp("dw0300-prefabs");
    common::copy_dir_all(&common::prefabs_dir(), &prefabs_copy);
    std::fs::remove_file(prefabs_copy.join("hello-room.nbt")).unwrap();

    let hw = common::hello_world_dir();
    let out = tmp("dw0300-out");
    let b = delvec(&[
        "build",
        hw.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        prefabs_copy.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(code(&b), 3, "missing structure file should exit 3");
    let stdout = String::from_utf8_lossy(&b.stdout);
    assert!(stdout.contains("DW0300"), "expected DW0300:\n{stdout}");
}

/// `DW0301`: a `prefab_pool` area needs the solver to place an `entry`-role
/// piece first, but the pool declares none — a prefab-library metadata defect.
/// keep-crawl's `pool/stone-keep` normally has exactly one (`keep-spawn-hall`);
/// this test relabels it away in a private copy of `pools.json`.
#[test]
fn pool_without_entry_piece_exits_3_with_dw0301() {
    let prefabs_copy = tmp("dw0301-prefabs");
    common::copy_dir_all(&common::prefabs_dir(), &prefabs_copy);
    let pools_path = prefabs_copy.join("pools.json");
    let mut pools: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&pools_path).unwrap()).unwrap();
    let members = pools["pools"]["pool/stone-keep"]["members"]
        .as_array_mut()
        .unwrap();
    let mut relabeled = false;
    for m in members.iter_mut() {
        if m["role"] == "entry" {
            m["role"] = serde_json::json!("connector");
            relabeled = true;
        }
    }
    assert!(relabeled, "pool/stone-keep must have had an entry member");
    std::fs::write(&pools_path, serde_json::to_string_pretty(&pools).unwrap()).unwrap();

    let kc = common::keep_crawl_dir();
    let out = tmp("dw0301-out");
    let b = delvec(&[
        "build",
        kc.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        prefabs_copy.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(code(&b), 3, "entry-less pool should exit 3");
    let stdout = String::from_utf8_lossy(&b.stdout);
    assert!(stdout.contains("DW0301"), "expected DW0301:\n{stdout}");
}

/// A *kill-less* `spawn-wave` (spec-0008 §4 "live threat" — no `kill`
/// objective ever drains it, exactly like `v04-showcase`'s `wave/ambush`) whose
/// `anchor` no prefab of the campaign provides is refused where it is written:
/// `DW0142` at `/content/waves/0/anchor`, at analyze. Wave anchors used to be
/// the one anchor reference validation never asked, so this passed analyze and
/// failed only at build; the resolver validation asks is the one the build
/// places anchors from.
#[test]
fn a_wave_anchor_no_prefab_provides_is_refused_at_analyze() {
    let patch: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(common::compiler_fixtures_dir().join("dangling-spawn-wave.json"))
            .unwrap(),
    )
    .unwrap();
    let pf = common::prefabs_dir();
    let camp = tmp("dangling-spawn-wave");
    common::materialize(&patch, &camp);
    common::declare_story_dir(&camp);
    let a = delvec(&[
        "analyze",
        camp.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(code(&a), 1, "{}", String::from_utf8_lossy(&a.stdout));
    let stdout = String::from_utf8_lossy(&a.stdout);
    assert!(
        stdout.contains("DW0142") && stdout.contains("/content/waves/0/anchor"),
        "expected DW0142 at the wave's anchor:\n{stdout}"
    );
}

/// `DW0310`: a `spawn-wave` fired only from a global root (a trigger) in a
/// campaign of two areas. The wave's anchor is a name an area provides, so it
/// validates, but a global root carries no area, so the build cannot say which
/// area's assembly must place it — and refuses the dangling spawn rather than
/// ship a `function … spawn_<wave>` with nothing behind it.
#[test]
fn a_wave_fired_only_by_a_trigger_in_two_areas_exits_3_with_dw0310() {
    let camp = tmp("dw0310-two-areas");
    common::copy_dir_all(&common::compiler_fixtures_dir().join("first-leg"), &camp);
    // The vault on a piece a party is put down in (first_leg.rs's arrivable
    // variant), its objective at that piece's `anchor/exit`.
    common::patch_file(&camp.join("world.json"), |w| {
        for a in w["content"]["areas"].as_array_mut().unwrap() {
            if a["id"] == "area/vault" {
                a["prefab"] = serde_json::json!("prefab/cave-shore");
            }
        }
    });
    common::patch_file(&camp.join("quests.json"), |v| {
        for x in v["content"]["quests"].as_array_mut().unwrap() {
            if x["id"] == "quest/vault" {
                x["objectives"][0]["anchor"] = serde_json::json!("anchor/exit");
            }
        }
        v["content"]["waves"] = serde_json::json!([{
            "id": "wave/ambush", "anchor": "anchor/exit",
            "mobs": [{ "entity": "minecraft:sheep", "count": 1 }]
        }]);
        v["content"]["triggers"] = serde_json::json!([{
            "id": "trigger/ambush", "at": "anchor/keeper-stand",
            "on": { "on": "approach", "range": 3 },
            "effects": [{ "type": "spawn-wave", "wave": "wave/ambush",
                "happening": { "verb": "arrives", "text": "A sheep wanders onto the shore." } }]
        }]);
    });
    let pf = common::shown_prefabs_dir("first-leg");
    let out = tmp("dw0310-two-areas-out");
    let b = delvec(&[
        "build",
        camp.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
        "--json",
    ]);
    let stdout = String::from_utf8_lossy(&b.stdout);
    assert_eq!(code(&b), 3, "a dangling spawn should exit 3:\n{stdout}");
    assert!(stdout.contains("DW0310"), "expected DW0310:\n{stdout}");
}

// ---------------------------------------------------------------------------
// i18n (spec-0001/0002 addendum): --lang build, l10n sidecar coverage
// ---------------------------------------------------------------------------

/// Overwrite `camp/l10n/zh-cn.json`'s `content` after `mutate` edits it, keeping
/// the rest of the envelope. Used to synthesize DW0180/DW0181 fixtures from the
/// real keep-trial sidecar.
fn mutate_sidecar(
    camp: &Path,
    mutate: impl FnOnce(&mut serde_json::Map<String, serde_json::Value>),
) {
    let path = camp.join("l10n/zh-cn.json");
    let mut doc: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let content = doc["content"].as_object_mut().unwrap();
    mutate(content);
    std::fs::write(&path, serde_json::to_string_pretty(&doc).unwrap()).unwrap();
}

/// keep-trial declares `zh-cn`; a full zh-cn sidecar makes both an `en` build and a
/// `--lang zh-cn` build succeed. The zh-cn build is deterministic, records the
/// language in the manifest, differs from `en` only in string-bearing files, and
/// keeps `critical-path.json` byte-identical (the bot contract is language-neutral).
#[test]
fn lang_build_localizes_only_strings_and_is_deterministic() {
    let kt = common::keep_trial_dir();
    let pf = common::prefabs_dir();
    let en = tmp("kt-lang-en");
    let zh_a = tmp("kt-lang-zh-a");
    let zh_b = tmp("kt-lang-zh-b");
    let build = |out: &Path, lang: Option<&str>| {
        let mut args = vec!["build", kt.to_str().unwrap(), "-o", out.to_str().unwrap()];
        args.extend(["--prefabs", pf.to_str().unwrap()]);
        if let Some(l) = lang {
            args.extend(["--lang", l]);
        }
        let r = delvec(&args);
        assert_eq!(
            code(&r),
            0,
            "build {lang:?}: {}",
            String::from_utf8_lossy(&r.stderr)
        );
    };
    build(&en, None); // default = en
    build(&zh_a, Some("zh-cn"));
    build(&zh_b, Some("zh-cn"));

    let en_t = read_tree(&en);
    let zh = read_tree(&zh_a);
    let zh2 = read_tree(&zh_b);

    // Deterministic: same DSL + seed + lang → byte-identical.
    assert_eq!(
        zh.keys().collect::<Vec<_>>(),
        zh2.keys().collect::<Vec<_>>()
    );
    for (p, b) in &zh {
        assert_eq!(b, &zh2[p], "zh-cn double-build mismatch in {p}");
    }

    // i18n v2 (spec-0029): the DEFAULT build additionally ships the language
    // carrier — a resource pack holding one lang file per declared language plus
    // `en_us.json` — while a `--lang` bake, whose strings are already swapped,
    // ships none. keep-trial has no skins, so before v2 neither build had a pack.
    let pack_only = ["resourcepack.zip", "SKINS.md"];
    for p in pack_only {
        assert!(en_t.contains_key(p), "the default build must ship `{p}`");
        assert!(
            !zh.contains_key(p),
            "a `--lang` bake must ship no `{p}`: its strings are already baked"
        );
    }
    assert_eq!(
        en_t.keys()
            .filter(|p| !pack_only.contains(&p.as_str()))
            .collect::<Vec<_>>(),
        zh.keys().collect::<Vec<_>>()
    );
    let differing: Vec<&String> = en_t
        .iter()
        .filter(|(p, _)| !pack_only.contains(&p.as_str()))
        .filter(|(p, b)| *b != &zh[*p])
        .map(|(p, _)| p)
        .collect();
    assert!(
        differing.iter().any(|p| p.contains("/dialog/")),
        "expected localized dialog files to differ, got {differing:?}"
    );
    // Language-neutral outputs stay byte-identical between en and zh-cn.
    assert_eq!(
        en_t["critical-path.json"], zh["critical-path.json"],
        "critical-path.json must be language-neutral"
    );
    for p in &differing {
        assert!(
            p.contains("/dialog/")
                || p.contains("/function/")
                || p.contains("/advancement/")
                // The journal's pages (spec-0104 §8.3) are text components.
                || p.contains("/item_modifier/")
                || p.contains("packtest-datapack/")
                // render-plan.json embeds each NPC's display name in its
                // `expect` checklist ("NPC named X faces the camera"); the vision
                // tier verifies the localized in-game name tag, so it localizes
                // with the build (unlike the bot-facing critical-path.json).
                || p.as_str() == "render-plan.json"
                // The placements ledger is the placing lines of the functions,
                // each summon's compound (a body's `CustomName`) included, and
                // the review worlds hold those bodies: both localize with the
                // functions they are read off; the review record names each
                // world by its sha256.
                || p.as_str() == "validation/placed.json"
                || p.starts_with("validation/worlds/")
                || p.as_str() == "validation/review-frames.json"
                // The journal ledger names each owed page by the key the page
                // carries; a bake writes its hints as text with no key.
                || p.as_str() == "validation/journal-starts.json"
                || p.as_str() == "manifest.json",
            "unexpected non-string file differs between en and zh-cn: {p}"
        );
    }

    // The manifest records the non-canonical language; en's manifest does not.
    let zh_manifest = String::from_utf8(zh["manifest.json"].clone()).unwrap();
    assert!(
        zh_manifest.contains("\"language\": \"zh-cn\""),
        "{zh_manifest}"
    );
    let en_manifest = String::from_utf8(en_t["manifest.json"].clone()).unwrap();
    assert!(
        !en_manifest.contains("\"language\""),
        "en manifest must omit language"
    );
}

/// An undeclared `--lang` is a validation-class rejection of the requested build
/// (exit 1); `--lang en` always works even when the campaign declares no languages.
#[test]
fn undeclared_lang_exits_1() {
    let pf = common::prefabs_dir();
    let out = tmp("kt-lang-fr-out");
    let b = delvec(&[
        "build",
        common::keep_trial_dir().to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
        "--lang",
        "fr",
    ]);
    assert_eq!(code(&b), 1, "undeclared --lang should exit 1");

    // --lang en on an English-only campaign is a no-op success.
    let hw_out = tmp("hw-lang-en-out");
    let r = delvec(&[
        "build",
        common::hello_world_dir().to_str().unwrap(),
        "-o",
        hw_out.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
        "--lang",
        "en",
    ]);
    assert_eq!(code(&r), 0, "--lang en must always succeed");
}

/// A declared language whose sidecar is missing an inventory key fails validation
/// with `DW0180` (under-coverage); an orphan key fails with `DW0181`.
#[test]
fn l10n_coverage_gaps_fire_dw0180_and_dw0181() {
    let pf = common::prefabs_dir();

    // DW0180: drop a required key.
    let miss = tmp("l10n-missing");
    common::materialize_from(&common::keep_trial_dir(), &serde_json::json!({}), &miss);
    mutate_sidecar(&miss, |c| {
        c.remove("world.title")
            .expect("key present in the real sidecar");
    });
    let out = delvec(&[
        "validate",
        miss.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(code(&out), 1, "missing key should exit 1");
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("DW0180"), "expected DW0180:\n{s}");

    // DW0181: add an orphan key not in the inventory.
    let orph = tmp("l10n-orphan");
    common::materialize_from(&common::keep_trial_dir(), &serde_json::json!({}), &orph);
    mutate_sidecar(&orph, |c| {
        c.insert("world.subtitle".into(), serde_json::json!("多余的键"));
    });
    let out = delvec(&[
        "validate",
        orph.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(code(&out), 1, "orphan key should exit 1");
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("DW0181"), "expected DW0181:\n{s}");
}

/// AUDIT-P0: the machine completion-marker channel is **reserved** (`DW0182`). The
/// validation bot's only proof that an objective completed is the anchored
/// `[dw:complete <campaign> <token>]` chat line; if authored — or LLM-translated —
/// player-visible text could carry that sigil, a step could be made to pass without
/// its objective ever completing. Both halves are closed: the English source and
/// every declared language's sidecar.
#[test]
fn reserved_marker_sigil_in_player_text_fires_dw0182() {
    let pf = common::prefabs_dir();

    // Authored English: a world title carrying the sigil.
    let authored = tmp("marker-authored");
    common::materialize_from(&common::keep_trial_dir(), &serde_json::json!({}), &authored);
    let world_path = authored.join("world.json");
    let mut world: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&world_path).unwrap()).unwrap();
    world["content"]["title"] = serde_json::json!("Keep Trial [dw:complete keep-trial obj/enter]");
    std::fs::write(&world_path, serde_json::to_string_pretty(&world).unwrap()).unwrap();
    let out = delvec(&[
        "validate",
        authored.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(
        code(&out),
        1,
        "a forged marker in authored text must exit 1"
    );
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("DW0182"), "expected DW0182:\n{s}");

    // Translated: the English stays clean, the sidecar smuggles the sigil through.
    let translated = tmp("marker-translated");
    common::materialize_from(
        &common::keep_trial_dir(),
        &serde_json::json!({}),
        &translated,
    );
    mutate_sidecar(&translated, |c| {
        c.insert(
            "world.title".into(),
            serde_json::json!("[dw:complete keep-trial campaign]"),
        );
    });
    let out = delvec(&[
        "validate",
        translated.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(
        code(&out),
        1,
        "a forged marker in a translation must exit 1"
    );
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("DW0182"), "expected DW0182:\n{s}");
}

/// Recursively copy a directory tree (campaign dir incl. `skins/`).
fn copy_dir(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for entry in std::fs::read_dir(src).unwrap() {
        let path = entry.unwrap().path();
        let to = dst.join(path.file_name().unwrap());
        if path.is_dir() {
            copy_dir(&path, &to);
        } else {
            std::fs::copy(&path, &to).unwrap();
        }
    }
}

/// Copy the v04-showcase campaign into a temp dir, replacing one substring in
/// `quests.json` (a targeted patch), and return the campaign dir.
/// A copy of the v0.4 showcase with `quests.json` patched STRUCTURALLY (see
/// `common::patch_doc`: a textual splice that stops matching is a silent no-op,
/// and the test then asserts against an unpatched campaign).
fn showcase_with_quests_patch(
    name: &str,
    f: impl FnOnce(&mut serde_json::Value),
) -> std::path::PathBuf {
    let camp = tmp(name);
    copy_dir(&common::compiler_fixtures_dir().join("v04-showcase"), &camp);
    common::patch_file(&camp.join("quests.json"), f);
    camp
}

/// The showcase's one `cutscene` effect: `quests[1].on_objective_complete
/// ["obj/slay"][3]`. Panics if it moves, which is the point.
fn showcase_cutscene(d: &mut serde_json::Value) -> &mut serde_json::Value {
    let e = &mut common::objective_effects(d, 1, "obj/slay")[3];
    assert_eq!(e["type"], "cutscene", "the showcase cutscene has moved");
    e
}

/// The v0.4 showcase — exercising the collision-safe walked `move-npc` path and a
/// valid cutscene — builds and is byte-identical across a double build (ADR-0006
/// determinism gate over the new A*-planned per-tick emission).
#[test]
fn v04_showcase_double_build_is_byte_identical() {
    let dir = common::compiler_fixtures_dir().join("v04-showcase");
    let pf = common::prefabs_dir();
    let out_a = tmp("v04-det-a");
    let out_b = tmp("v04-det-b");
    for out in [&out_a, &out_b] {
        let r = delvec(&[
            "build",
            dir.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
            "--prefabs",
            pf.to_str().unwrap(),
        ]);
        assert_eq!(
            code(&r),
            0,
            "showcase build: {}",
            String::from_utf8_lossy(&r.stderr)
        );
    }
    let a = read_tree(&out_a);
    let b = read_tree(&out_b);
    assert_eq!(a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>());
    for (path, bytes) in &a {
        assert_eq!(bytes, &b[path], "showcase byte mismatch in {path}");
    }
    // The A*-planned walked path shipped a multi-waypoint per-tick driver.
    let tick = String::from_utf8(
        a["datapack/data/v04-showcase/function/mv_tick_keeper_objective.mcfunction"].clone(),
    )
    .unwrap();
    let tps = tick.matches("run tp @e[tag=dw_npc_keeper]").count();
    assert!(
        tps > 20,
        "expected a many-tick walked path, saw {tps} waypoints"
    );
}

/// Every per-tick `tp` of a walked `move-npc` carries the **bearing of the segment
/// it is about to walk**, so the body faces where it is going instead of gliding
/// backwards on a stale yaw (owner playtest, island round 13). Asserted against the
/// real emitted driver.
///
/// **Measured per RUN of one held bearing, not per tick, and that is forced by the
/// emission rather than chosen.** Two things moved under this test. The walked path
/// is string-pulled, so a leg across open ground is now one straight diagonal rather
/// than a staircase of cardinal steps; and the yaw is read off the unrounded samples
/// while the position is rounded to 0.01 of a block, because reading it off the
/// rounded ones made a perfectly straight run twitch its bearing on nearly every
/// tick. A single tick's rounded delta therefore no longer fixes that tick's true
/// bearing — over a 0.15-block step, 0.005 of rounding on a component is degrees of
/// direction. Over a whole run it does, and the tolerance below is **derived** from
/// the rounding and the run's own length, tightening as the baseline grows. A stale
/// or absent yaw — what this test exists to catch — is tens of degrees out and fails
/// at any length.
#[test]
fn walked_move_npc_tps_carry_the_segment_bearing() {
    let dir = common::compiler_fixtures_dir().join("v04-showcase");
    let pf = common::prefabs_dir();
    let out = tmp("mv-yaw");
    let r = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
    ]);
    assert_eq!(
        code(&r),
        0,
        "showcase build: {}",
        String::from_utf8_lossy(&r.stderr)
    );
    let tick = std::fs::read_to_string(
        out.join("datapack/data/v04-showcase/function/mv_tick_keeper_objective.mcfunction"),
    )
    .unwrap();

    // (x, y, z, yaw, pitch) per tp line, in tick order.
    let mut wp: Vec<(f64, f64, f64, i32, i32)> = Vec::new();
    for line in tick.lines() {
        let Some((_, tail)) = line.split_once("run tp @e[tag=dw_npc_keeper] ") else {
            continue;
        };
        let f: Vec<&str> = tail.split_whitespace().collect();
        assert_eq!(
            f.len(),
            5,
            "a walked tp must carry x y z yaw pitch — a bare position leaves the body's \
             stale facing: {line}"
        );
        wp.push((
            f[0].parse().unwrap(),
            f[1].parse().unwrap(),
            f[2].parse().unwrap(),
            f[3].parse().unwrap(),
            f[4].parse().unwrap(),
        ));
    }
    assert!(wp.len() > 20, "expected a many-tick walked path");

    for w in &wp {
        assert_eq!(w.4, 0, "a level walk is emitted with pitch 0");
    }

    // Maximal runs of one held bearing. The yaw at tick i is the bearing of the
    // motion from i to i+1, so run `a..=b` is the motion from `wp[a]` to `wp[b+1]`.
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut start = 0usize;
    for i in 1..=wp.len() {
        if i == wp.len() || wp[i].3 != wp[start].3 {
            runs.push((start, i - 1));
            start = i;
        }
    }
    // A corner turns: this route is not a straight line, so the driver must show
    // more than one bearing.
    assert!(
        runs.len() > 1,
        "expected a direction change mid-walk, saw only yaw {}",
        wp[0].3
    );

    for &(a, b) in &runs {
        let yaw = wp[a].3;
        let e = if b + 1 < wp.len() { b + 1 } else { b };
        let (dx, dz) = (wp[e].0 - wp[a].0, wp[e].2 - wp[a].2);
        let d = (dx * dx + dz * dz).sqrt();
        if d < 1e-9 {
            // The one motionless run is the arrival tick, whose yaw is the
            // destination anchor's rule rather than a bearing — checked below.
            assert_eq!(b, wp.len() - 1, "a motionless run mid-walk at tick {a}");
            continue;
        }
        // Each endpoint is rounded by up to 0.005 per component, so the emitted
        // coordinates fix this run's direction only to within `atan(0.01 / d)`;
        // the emitted yaw is itself a whole degree. Both terms are derived from
        // the rounding, not picked.
        let slack = 1.0 + (0.01f64 / d).atan().to_degrees();
        let bearing = ((((-dx).atan2(dz).to_degrees().round() as i32) % 360) + 360) % 360;
        let off = (yaw - bearing)
            .rem_euclid(360)
            .min((bearing - yaw).rem_euclid(360));
        assert!(
            f64::from(off) <= slack,
            "ticks {a}..{b} hold yaw {yaw} but their own motion over {d:.2} blocks bears \
             {bearing} — {off} deg out, against {slack:.2} deg of coordinate rounding"
        );
        // A held bearing must mean a straight run: every emitted point on it stays
        // on the chord, to within what the same rounding can move it.
        for w in &wp[a..=e] {
            let cross = ((w.0 - wp[a].0) * dz - (w.2 - wp[a].2) * dx).abs() / d;
            assert!(
                cross <= 0.03,
                "ticks {a}..{b} hold one yaw but bow {cross:.3} blocks off the straight line"
            );
        }
    }

    // The arrival tick is deliberately NOT a tangent: it carries the destination
    // anchor's declared facing, or the reverse of the last leg (`nav::arrival_yaw`).
    // This fixture's anchor declares one, so the final yaw differs from the bearing
    // the body arrived on — which is what keeps the exemption above from being
    // vacuous: delete the arrival rule and this line reds.
    assert_ne!(
        wp[wp.len() - 1].3,
        wp[wp.len() - 2].3,
        "the arrival tick still carries the path tangent — `nav::arrival_yaw` did not fire"
    );

    // The point of string-pulling: a long open leg is ONE held bearing, not a
    // staircase of them, and not a bearing that twitches every tick.
    let longest = runs.iter().map(|&(a, b)| b - a + 1).max().unwrap();
    assert!(
        longest >= 50,
        "expected one long straight run across the open ground, but the longest held \
         bearing is only {longest} tick(s) — the walked path is not being straightened, \
         or its yaw is being read off the rounded coordinates"
    );
}

/// A `move-npc` whose destination cannot be reached over the solved geometry fails
/// the build with exit 3 and `DW0307` (spec-0008 addendum). keep-crawl places the
/// keeper in the gatehouse and `anchor/objective` in the keep — two areas across
/// the inter-area void, with no floor between — so the keeper cannot walk there.
/// (Only the quests stage is bumped to 0.4.0; the v0.4-effect gate keys off it.)
#[test]
fn move_unroutable_exits_3_with_dw0307() {
    let pf = common::prefabs_dir();
    let camp = tmp("mv-cross-void");
    copy_dir(&common::keep_crawl_dir(), &camp);
    common::patch_file(&camp.join("quests.json"), |d| {
        d["dsl_version"] = serde_json::json!(DSL_VERSION);
        common::objective_effects(d, 1, "obj/arrive").push(serde_json::json!({
            "type": "move-npc", "npc": "npc/keeper", "to": { "anchor": "anchor/objective" }
        }));
    });
    common::declare_story_dir(&camp);
    let out = tmp("mv-cross-void-out");
    let b = delvec(&[
        "build",
        camp.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(
        code(&b),
        3,
        "unroutable move should exit 3: {}",
        String::from_utf8_lossy(&b.stderr)
    );
    let stdout = String::from_utf8_lossy(&b.stdout);
    assert!(stdout.contains("DW0307"), "expected DW0307:\n{stdout}");
    common::cli_look_counts_a_shortfall(&camp, &pf, "DW0307");
}

/// A `move-actor` whose destination cannot be reached over the assembled geometry
/// for the actor's footprint fails the build with exit 3 and `DW0325` (spec-0014).
/// Reuses keep-crawl's cross-void geometry: an actor spawned in the gatehouse is
/// walked to `anchor/objective` in the keep — two areas across the inter-area void.
#[test]
fn move_actor_unroutable_exits_3_with_dw0325() {
    let pf = common::prefabs_dir();
    let camp = tmp("ma-cross-void");
    copy_dir(&common::keep_crawl_dir(), &camp);
    common::patch_file(&camp.join("quests.json"), |d| {
        d["dsl_version"] = serde_json::json!(DSL_VERSION);
        common::objective_effects(d, 1, "obj/arrive").push(serde_json::json!({
            "type": "move-actor", "actor": "actor/beast", "to": { "anchor": "anchor/objective" }
        }));
        d["content"]["actors"] = serde_json::json!([
            { "id": "actor/beast", "entity": "minecraft:zombie", "answers": { "struck": "It does not stir.", "touched": "Cold, and still." }, "anchor": "anchor/keeper-stand" }
        ]);
    });
    common::declare_story_dir(&camp);
    let out = tmp("ma-cross-void-out");
    let b = delvec(&[
        "build",
        camp.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(
        code(&b),
        3,
        "unroutable move-actor should exit 3: {}",
        String::from_utf8_lossy(&b.stderr)
    );
    let stdout = String::from_utf8_lossy(&b.stdout);
    assert!(stdout.contains("DW0325"), "expected DW0325:\n{stdout}");
    common::cli_look_counts_a_shortfall(&camp, &pf, "DW0325");
}

/// A cutscene whose camera dolly clips a solid block fails the build with exit 3
/// and `DW0308` (spec-0008 addendum). Here the first camera waypoint is lifted
/// into the shrine ceiling.
#[test]
fn cutscene_clip_exits_3_with_dw0308() {
    let pf = common::prefabs_dir();
    // Lift the FIRST camera waypoint one block, into the shrine ceiling.
    let camp = showcase_with_quests_patch("cs-clip", |d| {
        showcase_cutscene(d)["path"][0]["offset"] = serde_json::json!([0, 3, 2]);
    });
    // `DW0308` reports under `shots-read` (spec-0151 §7): refused with the
    // intent declared, a row of the craft report without it.
    let n = common::outcome::outcome_by_kind(
        &camp,
        &pf,
        "shots-read",
        "DW0308",
        &tmp("cs-clip-outcome"),
    );
    println!("DW0308 outcome: {n} player file(s) compared");
}

/// A cutscene whose aim sweeps faster than the 6°/tick angular budget fails the
/// build with exit 3 and `DW0347`: the showcase's known-air dolly is
/// sped up to 1 s and aimed at a `look_at` subject passing 1 block abeam —
/// ~8.6°/tick at closest approach, a spin, not a shot.
#[test]
fn cutscene_over_angular_budget_exits_3_with_dw0347() {
    let pf = common::prefabs_dir();
    // Halve the duration and add a `look_at` (v0.6 surface) the pan cannot
    // reach inside the budget.
    let camp = showcase_with_quests_patch("cs-spin", |d| {
        d["dsl_version"] = serde_json::json!(DSL_VERSION);
        let cs = showcase_cutscene(d);
        cs["seconds"] = serde_json::json!(1);
        cs["look_at"] = serde_json::json!({ "anchor": "anchor/objective", "offset": [1, 2, 1] });
    });
    let n = common::outcome::outcome_by_kind(
        &camp,
        &pf,
        "shots-read",
        "DW0347",
        &tmp("cs-spin-outcome"),
    );
    println!("DW0347 outcome: {n} player file(s) compared");
}

/// Wave-capacity guard: a `spawn-wave` whose mob count exceeds the
/// standable footing of its own room fails the build with `DW0312` and exit 2
/// (analysis-tier — a content-design capacity mistake, like reachability `DW02xx`,
/// not a compiler/geometry defect). keep-vertical's single wave is blown up past
/// any room's cell count; the diagnostic names the wave so a zero-context author
/// knows to shrink it or use a bigger room, not to touch the socket seams.
#[test]
fn oversized_wave_exits_2_with_dw0312() {
    let pf = common::prefabs_dir();
    let camp = tmp("wave-overflow");
    copy_dir(&common::keep_vertical_dir(), &camp);
    let qp = camp.join("quests.json");
    let mut quests: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&qp).unwrap()).unwrap();
    // Far more mobs than any assembled room can seat on distinct standable cells.
    // A name tag marks one body, so a crowd of this size wears none.
    quests["content"]["waves"][0]["mobs"][0]["count"] = serde_json::json!(100_000);
    if let Some(m) = quests["content"]["waves"][0]["mobs"][0].as_object_mut() {
        m.remove("name");
    }
    std::fs::write(&qp, serde_json::to_string_pretty(&quests).unwrap()).unwrap();

    let out = tmp("wave-overflow-out");
    let b = delvec(&[
        "build",
        camp.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(
        code(&b),
        2,
        "oversized wave should exit 2 (analysis-tier capacity guard): {}",
        String::from_utf8_lossy(&b.stderr)
    );
    let stdout = String::from_utf8_lossy(&b.stdout);
    assert!(stdout.contains("DW0312"), "expected DW0312:\n{stdout}");
    assert!(
        stdout.contains("wave/guards"),
        "the diagnostic must name the offending wave:\n{stdout}"
    );
    common::cli_look_counts_a_shortfall(&camp, &pf, "DW0312");
}

fn read_tree(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut map = BTreeMap::new();
    fn walk(base: &Path, dir: &Path, map: &mut BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(base, &path, map);
            } else {
                let rel = path
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                map.insert(rel, std::fs::read(&path).unwrap());
            }
        }
    }
    walk(root, root, &mut map);
    map
}

/// spec-0013: a v0.6 ocean + boundary campaign builds, is byte-identical across a
/// double build (determinism gate over the new generator-settings + boundary
/// emission), ships the ocean superflat generator-settings, wires the boundary
/// clock (`dw:cp` init, `dw:region` mirror, scheduled tick + macro return), and
/// emits the boundary PackTests. Only the stage-1 world doc is v0.6 (per-stage
/// versions; the v0.6 gate keys off `world`).
#[test]
fn v06_ocean_boundary_builds_byte_identical_and_wires_return() {
    // An ocean fixture stands on a shore, not in the sea: see
    // `common::ocean_prefabs_dir`.
    let pf = common::ocean_prefabs_dir("v06-ocean-prefabs", common::OceanRoom::Shore);
    let camp = tmp("v06-ocean");
    copy_dir(&common::hello_world_dir(), &camp);
    let world = common::at_dsl_version(
        r#"{
  "dsl_version": "%dsl_version%",
  "campaign_id": "hello-world",
  "stage": "world",
  "content": {
    "title": "The Keeper's Door",
    "theme": "A lonely keep at the edge of the moor.",
    "premise": "One locked door stands between you and the road home.",
    "seed": 20260729,
    "target_minutes": 5,
    "time": "noon",
    "weather": "clear",
    "horizon": { "base": "ocean", "attributes": { "audio/background_music": {} } },
    "boundary": { "margin": 20 },
    "areas": [
      { "id": "area/keep", "name": "The Keep", "prefab": "prefab/hello-room" }
    ]
  }
}"#,
    );
    std::fs::write(camp.join("world.json"), world).unwrap();

    let out_a = tmp("v06-ocean-a");
    let out_b = tmp("v06-ocean-b");
    for out in [&out_a, &out_b] {
        let r = delvec(&[
            "build",
            camp.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
            "--prefabs",
            pf.to_str().unwrap(),
        ]);
        assert_eq!(
            code(&r),
            0,
            "ocean build: {}",
            String::from_utf8_lossy(&r.stderr)
        );
    }
    let a = read_tree(&out_a);
    let b = read_tree(&out_b);
    assert_eq!(a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>());
    for (path, bytes) in &a {
        assert_eq!(bytes, &b[path], "ocean byte mismatch in {path}");
    }

    // Ocean superflat generator-settings shipped (bedrock/stone/water).
    let props = String::from_utf8(a["server/server.properties"].clone()).unwrap();
    // spec-0109 §3.2: the ocean ground is the delve's own `<ns>:ocean` — the
    // pinned `minecraft:ocean` under the delve's id, carrying the declared
    // music — named in the generator settings, and no vanilla biome is
    // overridden.
    assert!(
        props.contains("generator-settings={\"biome\":\"hello-world:ocean\""),
        "expected ocean generator-settings, got:\n{props}"
    );
    assert!(a.contains_key("datapack/data/hello-world/worldgen/biome/ocean.json"));
    assert!(!a.contains_key("datapack/data/minecraft/worldgen/biome/ocean.json"));
    assert!(
        props.contains("minecraft:water"),
        "ocean must layer water: {props}"
    );

    // Boundary clock wired in setup: dw:cp init + dw:region mirror + scheduled tick.
    let setup =
        String::from_utf8(a["datapack/data/hello-world/function/setup_finish.mcfunction"].clone())
            .unwrap();
    assert!(
        setup.contains("data modify storage dw:cp pos set value"),
        "dw:cp init missing: {setup}"
    );
    assert!(
        setup.contains("data modify storage dw:region bounds set value"),
        "dw:region mirror missing: {setup}"
    );
    assert!(
        setup.contains("schedule function hello-world:boundary_tick 20t"),
        "boundary clock not started: {setup}"
    );

    // The macro return teleports to the last checkpoint and shows the message.
    let ret = String::from_utf8(
        a["datapack/data/hello-world/function/boundary_return.mcfunction"].clone(),
    )
    .unwrap();
    assert!(
        ret.contains("$tp @s $(x) $(y) $(z)"),
        "macro tp missing: {ret}"
    );
    assert!(
        ret.contains("title @s actionbar"),
        "actionbar message missing: {ret}"
    );

    // The render layer must be TOLD the horizon, never guess it from blocks:
    // an ocean-horizon delve's written worlds carry the generator's sea up to
    // the compiler's sea-level datum.
    let rp: serde_json::Value = serde_json::from_slice(&a["render-plan.json"]).unwrap();
    assert_eq!(rp["horizon"]["kind"], "ocean", "render plan horizon: {rp}");
    assert_eq!(rp["horizon"]["sea_level"], 62);

    // Boundary PackTests emitted.
    assert!(
        a.contains_key("packtest-datapack/data/hello-world/test/v06_boundary_return.mcfunction"),
        "boundary return packtest missing"
    );
    assert!(
        a.contains_key("packtest-datapack/data/hello-world/test/v06_boundary_inside.mcfunction"),
        "boundary inside packtest missing"
    );
}

/// spec-0013: absent `horizon`/`boundary` builds the void world — the empty-layer
/// generator over the delve's own raining void biome — and no boundary wiring
/// leaks in.
#[test]
fn v06_absent_fields_keep_void_output_unchanged() {
    let pf = common::prefabs_dir();
    let out = tmp("v06-void");
    let r = delvec(&[
        "build",
        common::hello_world_dir().to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
    ]);
    assert_eq!(
        code(&r),
        0,
        "void build: {}",
        String::from_utf8_lossy(&r.stderr)
    );
    let tree = read_tree(&out);
    let props = String::from_utf8(tree["server/server.properties"].clone()).unwrap();
    assert!(
        props.contains("generator-settings={\"biome\":\"hello-world:void\",\"layers\":[]}"),
        "void generator-settings lays the delve's own void biome: {props}"
    );
    // A declared weather is the weather the party stands in: the biome the
    // generator lays is one the datapack defines, and it precipitates.
    let biome: serde_json::Value =
        serde_json::from_slice(&tree["datapack/data/hello-world/worldgen/biome/void.json"])
            .expect("the generator's biome is defined by the datapack");
    assert_eq!(biome["has_precipitation"], serde_json::json!(true));
    let tag: serde_json::Value = serde_json::from_slice(
        &tree["datapack/data/minecraft/tags/worldgen/biome/without_wandering_trader_spawns.json"],
    )
    .unwrap();
    assert_eq!(tag["values"], serde_json::json!(["hello-world:void"]));
    assert!(
        !tree.contains_key("datapack/data/hello-world/function/boundary_tick.mcfunction"),
        "no boundary function without a declared boundary"
    );
    // A void horizon emits no `horizon` key at all, so the render plan of a
    // campaign that declares nothing stays byte-identical.
    let rp: serde_json::Value = serde_json::from_slice(&tree["render-plan.json"]).unwrap();
    assert!(rp.get("horizon").is_none(), "void must not stamp a horizon");
}

/// A routable v0.6 campaign (patched hello-world) builds cleanly and the emitted
/// datapack carries the actor mechanics: a NoAI/no-loot puppet summon, a per-tick
/// move-actor tp, a `sequence` scheduling its second step at the exact tick, an
/// `unleash` that swaps the puppet for a real-AI twin, and the on-arrive vanish
/// (relocate-then-kill). Asserted against the concatenated function bodies.
#[test]
fn v06_actor_datapack_emits_the_mechanics() {
    let pf = common::prefabs_dir();
    let camp = tmp("v06-actors");
    copy_dir(&common::hello_world_dir(), &camp);
    common::patch_file(&camp.join("quests.json"), |d| {
        d["dsl_version"] = serde_json::json!(DSL_VERSION);
        common::objective_effects(d, 0, "obj/talk").extend([
            serde_json::json!({ "type": "spawn-actor", "actor": "actor/giant" }),
            serde_json::json!({
                "type": "move-actor", "actor": "actor/giant", "to": { "anchor": "anchor/exit" },
                "on_arrive": [
                    { "type": "despawn-actor", "actor": "actor/giant", "style": "vanish" }
                ]
            }),
            serde_json::json!({ "type": "unleash-actor", "actor": "actor/giant" }),
            serde_json::json!({ "type": "sequence", "steps": [
                { "at_ticks": 0,
                  "effects": [ { "type": "spawn-actor", "actor": "actor/giant" } ] },
                { "at_ticks": 40,
                  "effects": [
                      { "type": "despawn-actor", "actor": "actor/giant", "style": "kill" }
                  ] }
            ] }),
        ]);
        d["content"]["actors"] = serde_json::json!([
            { "id": "actor/giant", "entity": "minecraft:zombie", "answers": { "struck": "It does not stir.", "touched": "Cold, and still." }, "name": "The Sleeper",
              "anchor": "spawn", "facing": "east" }
        ]);
    });
    common::declare_story_dir(&camp);
    let out = tmp("v06-actors-out");
    let b = delvec(&[
        "build",
        camp.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(
        code(&b),
        0,
        "v0.6 actor campaign should build: {}",
        String::from_utf8_lossy(&b.stdout)
    );

    let fn_dir = out.join("datapack/data/hello-world/function");
    let mut all = String::new();
    for e in std::fs::read_dir(&fn_dir).unwrap() {
        let p = e.unwrap().path();
        if p.extension().and_then(|s| s.to_str()) == Some("mcfunction") {
            all.push_str(&std::fs::read_to_string(&p).unwrap());
            all.push('\n');
        }
    }

    assert!(
        all.contains("summon minecraft:zombie") && all.contains("NoAI:1b"),
        "puppet is a NoAI zombie"
    );
    assert!(
        all.contains("DeathLootTable:\"minecraft:empty\""),
        "puppet drops no loot"
    );
    assert!(
        all.contains("dw_pup_giant"),
        "puppet carries its marker tag"
    );
    assert!(
        all.contains("execute unless entity @e[tag=dw_actor_giant] run summon minecraft:zombie"),
        "spawn-actor is idempotent"
    );
    assert!(
        all.contains("tp @e[tag=dw_pup_giant]"),
        "move-actor teleports the puppet"
    );
    assert!(
        all.contains("execute as @e[tag=dw_actor_giant] at @s run tp @s ~ -128 ~"),
        "on-arrive vanish relocates each actor down ITS OWN column \
         (round-8: the bare `tp @e[…] ~ -128 ~` resolved against the command source, \
         dropping the body at world spawn's x/z)"
    );
    assert!(
        all.contains(" 40t"),
        "sequence schedules its second step at tick 40"
    );
    assert!(
        all.contains("execute at @e[tag=dw_pup_giant,limit=1] run summon minecraft:zombie")
            && all.contains("execute as @e[tag=dw_pup_giant] at @s run tp @s ~ -128 ~")
            && !all.contains("kill @e[tag=dw_pup_giant]"),
        "unleash summons a twin at the puppet then removes the puppet unseen, never \
         killing it beside the twin"
    );
}

/// spec-0013 sea-level datum: an `ocean` world places its areas at
/// `sea_level - island waterline` (y=60) so the island tileset's authored
/// waterline (local y=2) meets the world ocean (y=62) and its walk plane (local
/// y=3) is the vanilla-normal one block above the sea. A `void` world is
/// unchanged at y=64 — the byte-identity guarantee for every existing campaign.
#[test]
fn ocean_areas_sit_on_the_sea_level_datum_void_unchanged() {
    let pf = common::ocean_prefabs_dir("datum-ocean-prefabs", common::OceanRoom::Shore);

    let place_line = |horizon: Option<&str>, name: &str| -> String {
        let camp = tmp(name);
        copy_dir(&common::hello_world_dir(), &camp);
        let mut world: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(camp.join("world.json")).unwrap())
                .unwrap();
        if let Some(h) = horizon {
            world["dsl_version"] = serde_json::json!(DSL_VERSION);
            let content = world["content"].as_object_mut().unwrap();
            content.insert("horizon".into(), common::horizon(h));
            content.insert("boundary".into(), serde_json::json!({ "margin": 20 }));
        }
        std::fs::write(
            camp.join("world.json"),
            serde_json::to_string_pretty(&world).unwrap(),
        )
        .unwrap();
        let out = tmp(&format!("{name}-out"));
        let r = delvec(&[
            "build",
            camp.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
            "--prefabs",
            pf.to_str().unwrap(),
        ]);
        assert_eq!(code(&r), 0, "build: {}", String::from_utf8_lossy(&r.stderr));
        std::fs::read_to_string(out.join("datapack/data/hello-world/function/place_all.mcfunction"))
            .unwrap()
    };

    let ocean = place_line(Some("ocean"), "datum-ocean");
    assert!(
        ocean.contains("place template hello-world:hello-room 0 60 0"),
        "ocean areas must sit at sea_level-2 (y=60):\n{ocean}"
    );
    let void = place_line(None, "datum-void");
    assert!(
        void.contains("place template hello-world:hello-room 0 64 0"),
        "void areas must stay at y=64 (byte-identity):\n{void}"
    );
}

/// **The shore**, engine-owned (`prefab/test-shore`, synthesised here): a
/// beach whose water runs out of its own outer faces, `13 x 8 x 16`.
///
/// Land for `z < SHORE_SEA_Z`: a stone plinth to local y=2, so the walk plane
/// is y=3, one block clear of the sea (the island convention), with four
/// glowstones set in its top course so the beach is lit at night and `DW0210`
/// is not what this is about. Sea for `z >= SHORE_SEA_Z`: a stone bed to y=1
/// and water at y=2 — the sea's own plane once an `ocean` area seats the piece
/// at `63 - walk_y` = 60 — open to the piece's east, west and south faces. Its
/// own bytes pass the piece-level containment rule; the run directions that
/// leave its faces are the ones that rule deliberately does not judge,
/// *whatever this piece is placed against decides where that water goes*. No
/// block in it asks a neighbour for anything it does not have (`DW1002`).
const SHORE_SIZE: [i32; 3] = [13, 8, 16];
const SHORE_SEA_Z: i32 = 9;

fn shore_cells() -> Vec<([i32; 3], &'static str)> {
    let [sx, _, sz] = SHORE_SIZE;
    let mut cells = Vec::new();
    for x in 0..sx {
        for z in 0..sz {
            if z < SHORE_SEA_Z {
                for y in 0..=2 {
                    let lamp = y == 2 && matches!((x, z), (3, 2) | (9, 2) | (3, 6) | (9, 6));
                    cells.push((
                        [x, y, z],
                        if lamp {
                            "minecraft:glowstone"
                        } else {
                            "minecraft:stone"
                        },
                    ));
                }
            } else {
                cells.push(([x, 0, z], "minecraft:stone"));
                cells.push(([x, 1, z], "minecraft:sand"));
                cells.push(([x, 2, z], "minecraft:water"));
            }
        }
    }
    cells
}

/// A private copy of the library holding `prefab/test-shore` — what the shore
/// test seats, so no content-repository piece is this engine's test surface.
fn shore_prefabs(tag: &str) -> std::path::PathBuf {
    let pf = common::shown_prefabs_dir(tag);
    common::write_single_prefab(
        &pf,
        "test-shore",
        SHORE_SIZE,
        &shore_cells(),
        serde_json::json!({
            "entry": { "pos": [6, 3, 4], "facing": "south", "role": "entry" },
            "anchor/crew-a": { "pos": [4, 3, 4], "facing": "east" },
            "anchor/camp-fire": { "pos": [8, 3, 4], "facing": "north" },
        }),
    );
    common::declare_shown_faces(&pf, "test-shore");
    // The piece's claims about itself: its land plane, and the plane its sea
    // meets (`waterline_y`, spec-0060 §4) — both read off `shore_cells`.
    let path = pf.join("test-shore.json");
    let mut doc: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    doc["walk_y"] = serde_json::json!(3);
    doc["waterline_y"] = serde_json::json!(2);
    std::fs::write(&path, serde_json::to_string_pretty(&doc).unwrap()).unwrap();
    pf
}

/// `DW0318`, both horizons, one placement of [`shore_cells`].
///
/// Placed on an `ocean` horizon base the water meets the sea the piece depicts
/// and the build is green. Placed on a `void` base — the base a delve that wants
/// nothing around its map writes — the identical geometry pours water off the
/// edge of the world, forever.
fn beach_camp_campaign(name: &str, ocean: bool) -> std::path::PathBuf {
    let camp = tmp(name);
    copy_dir(&common::hello_world_dir(), &camp);
    let edit = |file: &str, f: &dyn Fn(&mut serde_json::Value)| {
        let p = camp.join(file);
        let mut doc: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
        f(&mut doc);
        if ocean {
            doc["dsl_version"] = serde_json::json!(DSL_VERSION);
        }
        std::fs::write(&p, serde_json::to_string_pretty(&doc).unwrap()).unwrap();
    };
    edit("world.json", &|d| {
        d["content"]["areas"][0]["prefab"] = serde_json::json!("prefab/test-shore");
        if ocean {
            let c = d["content"].as_object_mut().unwrap();
            c.insert("horizon".into(), common::horizon("ocean"));
            c.insert("boundary".into(), serde_json::json!({ "margin": 20 }));
        }
    });
    // The fixture's quest hangs on `hello-room`'s anchors; re-seat it on this
    // piece's own, and drop the gate effect (this piece declares no gate).
    edit("npcs.json", &|d| {
        d["content"]["npcs"][0]["anchor"] = serde_json::json!("anchor/crew-a");
    });
    edit("quests.json", &|d| {
        d["content"]["quests"][0]["cast"]["npc/keeper"]["at"] = serde_json::json!("anchor/crew-a");
        d["content"]["quests"][0]["objectives"][1]["anchor"] =
            serde_json::json!("anchor/camp-fire");
        d["content"]["quests"][0]
            .as_object_mut()
            .unwrap()
            .remove("on_objective_complete");
    });
    if ocean {
        for f in ["quest-plan.json", "classes.json", "dialogue.json"] {
            edit(f, &|_| {});
        }
    }
    camp
}

#[test]
fn a_shoreline_piece_placed_against_the_void_leaks_dw0318_and_against_the_sea_does_not() {
    // The shore stands under an open sky, so `DW0885` asks it which of its
    // sides are finished surface; this fixture is about where its water goes.
    let pf = shore_prefabs("dw0318");

    // --- void: the water runs out of the world ------------------------------
    let camp = beach_camp_campaign("dw0318-void", false);
    let out = tmp("dw0318-void-out");
    let r = delvec(&[
        "build",
        camp.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
    ]);
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    // Refused at VALIDATION, before a block is placed: that this piece's water
    // runs off a `void` world is a fact about the piece's own bytes and the
    // declared base, so `DW0886` says it at the document tier rather than
    // letting the author spend a build to reach `DW0318`'s finding about the
    // assembled world. `DW0318` keeps judging that world — see
    // `integration_pairs::a_leaking_world_gets_no_boundary_verdict_through_the_entry_point`,
    // which reaches it with a piece whose water is contained in its own bytes.
    assert_eq!(code(&r), 1, "refused at validation:\n{log}");
    assert!(log.contains("DW0886"), "expected DW0886:\n{log}");
    assert!(
        log.contains("prefab/test-shore"),
        "names the piece the water came from:\n{log}"
    );
    assert!(
        log.contains("run direction(s)") && log.contains("DW0318"),
        "states its count and names the build-tier rule it stands in front of:\n{log}"
    );
    assert!(
        !log.contains("place template"),
        "and nothing was placed:\n{log}"
    );

    // --- ocean: the sea holds the water, and the piece stands clear of it ---
    //
    // What it asserts is the green with the binding that makes it a
    // measurement: every walk cell judged against the sea, none at or below
    // it, over a non-zero count.
    let camp = beach_camp_campaign("dw0318-ocean", true);
    let out = tmp("dw0318-ocean-out");
    let r = delvec(&[
        "build",
        camp.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
    ]);
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    assert_eq!(code(&r), 0, "the shore builds on an ocean:\n{log}");
    let sea_walk = log
        .lines()
        .find(|l| l.starts_with("sea walk-plane binding:"))
        .unwrap_or_else(|| panic!("every ocean build states this binding:\n{log}"));
    assert!(
        sea_walk.contains("0 stand at or below it"),
        "no body stands in the sea:\n{sea_walk}"
    );
    let judged: usize = sea_walk
        .split(" of ")
        .next()
        .and_then(|s| s.rsplit(' ').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    assert!(
        judged > 0,
        "and the zero is over a non-empty population — a zero over nothing is the unbound \
         vacuity mode, not a pass:\n{sea_walk}"
    );
    // The water itself is not the finding here: under an ocean there IS a sea
    // for it to meet, which is what the void half proved there is not.
    assert!(
        !log.contains("run direction(s)"),
        "the ocean puts a sea against the face the void left open:\n{log}"
    );
}

/// `DW0344`, **first arm**: in an `ocean` world a placed piece whose declared
/// waterline does not land at sea level (y=62) is a build error — the piece
/// would float above the sea (an unclimbable shore) or drown under it. Nothing
/// downstream can catch this: nav, boundary, POV and PackTest all derive from
/// the very placement that is wrong.
///
/// The perturbation is the piece's **walk plane**, and that is what makes this
/// arm reachable at all. An ocean area's origin is derived as
/// `walk_ref_y - walk_y` (spec-0060 §3.2), and a shore stands its walk plane one
/// block above its own waterline; so a piece that declares a waterline of 2 and
/// a walk plane of 3 lands its water exactly on the sea, and the same piece
/// declaring a walk plane of 2 lands it one block over. The two declarations are
/// claims about one building and this is the rule that holds them to each other.
#[test]
fn ocean_waterline_off_sea_level_is_refused_at_validation_with_dw0344() {
    let prefabs_copy = common::ocean_prefabs_dir("dw0344-arm1-prefabs", common::OceanRoom::Shore);
    let meta_path = prefabs_copy.join("hello-room.json");
    let read_meta = || -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(&meta_path).unwrap()).unwrap()
    };
    let write_meta = |m: &serde_json::Value| {
        std::fs::write(&meta_path, serde_json::to_string_pretty(m).unwrap()).unwrap();
    };

    let camp = tmp("dw0344-arm1-camp");
    copy_dir(&common::hello_world_dir(), &camp);
    let mut world: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(camp.join("world.json")).unwrap()).unwrap();
    world["dsl_version"] = serde_json::json!(DSL_VERSION);
    let content = world["content"].as_object_mut().unwrap();
    content.insert("horizon".into(), common::horizon("ocean"));
    content.insert("boundary".into(), serde_json::json!({ "margin": 20 }));
    std::fs::write(
        camp.join("world.json"),
        serde_json::to_string_pretty(&world).unwrap(),
    )
    .unwrap();

    let build = |tag: &str| -> (i32, String) {
        let out = tmp(tag);
        let r = delvec(&[
            "build",
            camp.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
            "--prefabs",
            prefabs_copy.to_str().unwrap(),
        ]);
        (
            code(&r),
            format!(
                "{}{}",
                String::from_utf8_lossy(&r.stdout),
                String::from_utf8_lossy(&r.stderr)
            ),
        )
    };

    // Green: the shore piece's two declarations agree, so its water lands on the
    // sea and the build states the binding it was held to.
    let (ok, log) = build("dw0344-arm1-ok");
    assert_eq!(ok, 0, "a consistent shore must build:\n{log}");
    assert!(
        log.contains("waterline binding: horizon base `ocean`; 1 of 1 placed piece(s) declare a `waterline_y`"),
        "the binding count is stated on a green build too — a count only says \
         something when the run that found nothing prints it:\n{log}"
    );

    // Red: the same bytes, one declaration moved. The piece now claims a walk
    // plane one course lower, so the area is seated one block higher and the
    // waterline the piece really authors hangs a block over the sea.
    let mut meta = read_meta();
    meta["walk_y"] = serde_json::json!(2);
    write_meta(&meta);
    let (bad, log) = build("dw0344-arm1-bad");
    // **Refused at VALIDATION, exit 1, before a block is placed.** The two
    // numbers are both in the document and the area's origin is derived from one
    // of them, so `pos.y + waterline_y == 62` is exactly `waterline_y ==
    // walk_y - 1` — nothing has to be placed to know it. The code is the same
    // (`DW0344`), which is the point: this is the placement question asked one
    // stage earlier, not a second rule with a second number.
    assert_eq!(
        bad, 1,
        "off-level waterline is refused at validation:\n{log}"
    );
    assert!(log.contains("DW0344"), "expected DW0344:\n{log}");
    assert!(
        log.contains("block(s) above this world's sea plane"),
        "it says which way and by how much:\n{log}"
    );
    assert!(
        !log.contains("place template"),
        "and nothing was placed:\n{log}"
    );
    // The remedy names the number that would make it right, so the move is one
    // an author can take rather than one they have to derive.
    assert!(
        log.contains("`walk_y: 3`"),
        "the refusal names the walk plane that seats this waterline on the sea:\n{log}"
    );

    // A `void` world has no sea for a waterline to miss, so the WATERLINE
    // declaration is not checked there. The walk plane is put back first: it is
    // a measurement of the blocks and `DW0888` holds it to them on every base,
    // so leaving the perturbed number in place would refuse this arm for the
    // half of the edit it is not about.
    meta["walk_y"] = serde_json::json!(3);
    write_meta(&meta);
    let void_camp = tmp("dw0344-arm1-void-camp");
    copy_dir(&common::hello_world_dir(), &void_camp);
    let out_void = tmp("dw0344-arm1-void-out");
    let v = delvec(&[
        "build",
        void_camp.to_str().unwrap(),
        "-o",
        out_void.to_str().unwrap(),
        "--prefabs",
        prefabs_copy.to_str().unwrap(),
    ]);
    assert_eq!(
        code(&v),
        0,
        "void world must ignore waterline metadata: {}",
        String::from_utf8_lossy(&v.stderr)
    );
}

/// **A shore that says nothing about where it meets the sea is refused before
/// anything is placed** (`DW0886`), and the run states its binding count either
/// way.
///
/// This was `DW0344`'s second arm, and it asked the wrong question: does the
/// placement BOX reach the sea plane. The box's minimum y is the area origin, so
/// under one global ocean datum that was true of every piece in every ocean
/// world whatever its bytes held, and the refusal's own second remedy — raise
/// the piece clear of the sea — could not be performed by any amount of
/// authoring (spec-0060 §1.2). The question the rule was always about is
/// whether the piece states where its own water meets the world's, and that is
/// a fact about the document and its `.nbt`: nothing has to be placed to know
/// it, so it is refused at validation.
///
/// Both directions, because a one-directional gate proves nothing: with the
/// declaration present the build is green and the seating line says what it
/// examined; with it gone the campaign is REFUSED at exit 1, having placed
/// nothing, and names the number the bytes hold. A non-ocean world raises
/// nothing either way — "does not apply" and "applies and examined nothing" are
/// different states.
#[test]
fn an_ocean_world_whose_shore_declares_no_waterline_is_refused_dw0886() {
    let prefabs_copy = common::ocean_prefabs_dir("dw0886-prefabs", common::OceanRoom::Shore);
    let meta_path = prefabs_copy.join("hello-room.json");
    let mut meta: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&meta_path).unwrap()).unwrap();

    let ocean_camp = tmp("dw0886-camp");
    copy_dir(&common::hello_world_dir(), &ocean_camp);
    let mut world: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(ocean_camp.join("world.json")).unwrap())
            .unwrap();
    world["dsl_version"] = serde_json::json!(DSL_VERSION);
    let content = world["content"].as_object_mut().unwrap();
    content.insert("horizon".into(), common::horizon("ocean"));
    content.insert("boundary".into(), serde_json::json!({ "margin": 20 }));
    std::fs::write(
        ocean_camp.join("world.json"),
        serde_json::to_string_pretty(&world).unwrap(),
    )
    .unwrap();

    let build = |tag: &str, camp: &std::path::Path| -> (i32, String) {
        let out = tmp(tag);
        let r = delvec(&[
            "build",
            camp.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
            "--prefabs",
            prefabs_copy.to_str().unwrap(),
        ]);
        (
            code(&r),
            format!(
                "{}{}",
                String::from_utf8_lossy(&r.stdout),
                String::from_utf8_lossy(&r.stderr)
            ),
        )
    };

    // Bound: the placed piece declares the waterline its bytes hold, the datum
    // is really checked, and the build is green.
    let (bound_code, bound) = build("dw0886-bound-out", &ocean_camp);
    assert_eq!(
        bound_code, 0,
        "a bound ocean datum at the piece's own waterline must build:\n{bound}"
    );
    assert!(
        bound.contains("seating binding: horizon base `ocean`")
            && bound.contains("1 waterline declaration(s) examined, 1 borne out by the bytes"),
        "the seating line states its denominators on a green run too:\n{bound}"
    );

    // Unbound: the declaration is gone — which is precisely what an admission
    // step that did not model the field left behind. The campaign is refused
    // before a single piece is placed.
    meta.as_object_mut().unwrap().remove("waterline_y");
    std::fs::write(&meta_path, serde_json::to_string_pretty(&meta).unwrap()).unwrap();
    let (unbound_code, unbound) = build("dw0886-unbound-out", &ocean_camp);
    assert_eq!(
        unbound_code, 1,
        "refused at validation, not at the build:\n{unbound}"
    );
    assert!(
        unbound.contains("DW0886"),
        "under the pairing's own code:\n{unbound}"
    );
    assert!(
        !unbound.contains("place template"),
        "and nothing was placed:\n{unbound}"
    );
    assert!(
        unbound.contains("prefab/hello-room") && unbound.contains("declares no `waterline_y`"),
        "it names the piece and what is missing:\n{unbound}"
    );
    // A diagnostic that refuses owes the author a move, and this one's is the
    // number its own bytes hold.
    assert!(
        unbound.contains("DECLARE `waterline_y: 2`"),
        "the move names the local y this piece's top water block stands at:\n{unbound}"
    );

    // A world with no ocean horizon is not in scope at all: "does not apply" and
    // "applies and examined nothing" are different states, and the line says which.
    let void_camp = tmp("dw0886-void-camp");
    copy_dir(&common::hello_world_dir(), &void_camp);
    let (void_code, void) = build("dw0886-void-out", &void_camp);
    assert_eq!(
        void_code, 0,
        "a world with no ocean horizon has no datum to bind to:\n{void}"
    );
    assert!(
        void.contains("horizon base `void` has no sea"),
        "a non-ocean world says the invariant does not apply:\n{void}"
    );
}

/// `DW0345`, and **the name is not what carries it**. Every campaign must
/// resolve an ENTRY POINT — the one cell that is `setworldspawn`, the
/// class-apply teleport, the first-join placement and the `dw:cp` seed — and the
/// only thing that says which cell that is, is the anchor's declared `role`.
/// Resolving none used to compile clean and ship a delve with no start, which a
/// dedicated server papers over (vanilla spawn search finds the surface) and the
/// integrated singleplayer server does not (it drops the join at the build
/// floor, inside stone).
///
/// The two halves are one perturbation applied to one document: **rename** the
/// entry anchor to a word no resolver has ever heard of and the delve still
/// starts, because the role travelled with it; take the **role** off and leave
/// the name it historically had, and the build is refused. A test that only
/// renamed would pass on an engine that still matched a spelling.
#[test]
fn the_entry_point_is_the_role_and_no_name_supplies_it() {
    let prefabs_copy = tmp("dw0345-prefabs");
    common::copy_dir_all(&common::prefabs_dir(), &prefabs_copy);
    let meta_path = prefabs_copy.join("hello-room.json");
    let read_meta = || -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(&meta_path).unwrap()).unwrap()
    };
    let write_meta = |meta: &serde_json::Value| {
        std::fs::write(&meta_path, serde_json::to_string_pretty(meta).unwrap()).unwrap();
    };
    let entry_key = |meta: &serde_json::Value| -> String {
        meta["anchors"]
            .as_object()
            .unwrap()
            .iter()
            .find(|(_, a)| a.get("role") == Some(&serde_json::Value::from("entry")))
            .map(|(k, _)| k.clone())
            .expect("hello-room declares an entry anchor by role")
    };

    // Rename it to a word nothing has ever resolved by. The role rides with it.
    let mut meta = read_meta();
    let key = entry_key(&meta);
    let anchors = meta["anchors"].as_object_mut().unwrap();
    let v = anchors.remove(&key).unwrap();
    anchors.insert("lobby".into(), v);
    write_meta(&meta);

    let out_renamed = tmp("dw0345-out-renamed");
    let renamed = delvec(&[
        "build",
        common::hello_world_dir().to_str().unwrap(),
        "-o",
        out_renamed.to_str().unwrap(),
        "--prefabs",
        prefabs_copy.to_str().unwrap(),
    ]);
    assert_eq!(
        code(&renamed),
        0,
        "the entry is the role, so any name resolves: {}",
        String::from_utf8_lossy(&renamed.stderr)
    );
    let setup_finish = std::fs::read_to_string(
        out_renamed.join("datapack/data/hello-world/function/setup_finish.mcfunction"),
    )
    .unwrap();
    assert!(
        setup_finish.contains("setworldspawn "),
        "a renamed entry must still drive setworldspawn:\n{setup_finish}"
    );

    // Now put the historical spelling back and take the ROLE off. A name has
    // never been able to supply an entry point, so this is a hard build error
    // rather than a silently start-less delve.
    let mut meta = read_meta();
    let anchors = meta["anchors"].as_object_mut().unwrap();
    let mut v = anchors.remove("lobby").unwrap();
    v.as_object_mut().unwrap().remove("role");
    anchors.insert("spawn".into(), v);
    write_meta(&meta);

    let out = tmp("dw0345-out");
    let b = delvec(&[
        "build",
        common::hello_world_dir().to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        prefabs_copy.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(code(&b), 3, "a campaign with no entry anchor must exit 3");
    let stdout = String::from_utf8_lossy(&b.stdout);
    assert!(stdout.contains("DW0345"), "expected DW0345:\n{stdout}");
}

// ---------------------------------------------------------------------------
// `l10n-inventory` (external-translation tooling contract, docs/reference/i18n.md)
// ---------------------------------------------------------------------------

/// Parse `l10n-inventory` stdout into its JSON document.
fn inventory_doc(campaign: &Path, lang: &str) -> serde_json::Value {
    let out = delvec(&["l10n-inventory", campaign.to_str().unwrap(), "--lang", lang]);
    assert_eq!(
        code(&out),
        0,
        "l10n-inventory: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).expect("l10n-inventory emits one JSON document")
}

fn inventory_keys(doc: &serde_json::Value) -> BTreeSet<String> {
    doc["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["key"].as_str().unwrap().to_string())
        .collect()
}

/// The contract that makes external translation tooling safe: the key set
/// `l10n-inventory` reports is **exactly** the key set the coverage check
/// (`DW0180`) demands. Proven against the machinery itself — empty the sidecar,
/// collect every key `validate` names as missing, and compare sets. If either
/// side ever grows a key the other lacks, a translated campaign would either fail
/// validation or ship an untranslated string, and this test fails first.
#[test]
fn l10n_inventory_is_exactly_the_dw0180_coverage_set() {
    let pf = common::prefabs_dir();
    let camp = tmp("l10n-inventory-coverage");
    common::materialize_from(&common::keep_trial_dir(), &serde_json::json!({}), &camp);
    mutate_sidecar(&camp, |c| c.clear());

    let v = delvec(&[
        "validate",
        camp.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(code(&v), 1, "an empty sidecar must fail coverage");
    let demanded: BTreeSet<String> = String::from_utf8_lossy(&v.stdout)
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|d| d["code"] == "DW0180")
        .filter_map(|d| {
            let msg = d["message"].as_str()?;
            let (_, rest) = msg.split_once("inventory key `")?;
            let (key, _) = rest.split_once('`')?;
            Some(key.to_string())
        })
        .collect();
    assert!(!demanded.is_empty(), "expected DW0180 keys");

    let reported = inventory_keys(&inventory_doc(&camp, "zh-cn"));
    assert_eq!(
        reported, demanded,
        "l10n-inventory must report exactly the keys DW0180 demands"
    );
}

/// Inventory rows carry what a translator needs: canonical English, the NPC whose
/// dialogue tree the line belongs to (resolving to a declared NPC — the guard
/// against key-scheme drift), and the translation the current sidecar already has
/// (so a re-run only fills gaps). For a language with no sidecar, every row is
/// untranslated.
#[test]
fn l10n_inventory_carries_speakers_and_existing_translations() {
    let kt = common::keep_trial_dir();
    let doc = inventory_doc(&kt, "zh-cn");
    assert_eq!(doc["campaign_id"], "keep-trial");
    assert_eq!(doc["declared"], true);
    assert_eq!(doc["sidecar_present"], true);

    let npc_ids: BTreeSet<&str> = doc["npcs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["id"].as_str().unwrap())
        .collect();
    assert!(npc_ids.contains("keeper"), "{npc_ids:?}");
    // Persona context a translator needs is present; plot-only fields are not.
    let keeper = doc["npcs"].as_array().unwrap()[0].clone();
    assert!(keeper["speech_style"].is_string());
    assert!(
        keeper.get("secret").is_none(),
        "persona secret must not leak"
    );

    let mut speakers = 0;
    for e in doc["entries"].as_array().unwrap() {
        let key = e["key"].as_str().unwrap();
        assert!(e["en"].is_string(), "{key} has no English source");
        assert!(
            e["existing"].is_string(),
            "{key}: the full keep-trial sidecar must round-trip"
        );
        if let Some(sp) = e["speaker"].as_str() {
            speakers += 1;
            assert!(npc_ids.contains(sp), "{key}: unknown speaker `{sp}`");
        }
        assert_eq!(
            key.starts_with("dlg.") || key.starts_with("npc."),
            e["speaker"].is_string(),
            "{key}: speaker presence must follow the key scheme"
        );
    }
    assert!(speakers > 0, "keep-trial has dialogue");

    // A language with no sidecar: same keys, nothing translated yet.
    let fresh = inventory_doc(&kt, "ja");
    assert_eq!(fresh["sidecar_present"], false);
    assert_eq!(fresh["declared"], false);
    assert_eq!(inventory_keys(&fresh), inventory_keys(&doc));
    for e in fresh["entries"].as_array().unwrap() {
        assert!(e.get("existing").is_none(), "{}", e["key"]);
    }
}
/// Every row carries the kind of text it is and, where the documents hold any,
/// the situation it is said in — the intent a transcreator writes from
/// (`tools/creator/i18n-translate.py`). Bound over the gallery, which declares one
/// instance of every surface: a key the scheme grows that [`key_kind`] does not
/// know is a `null` kind here, and a dialogue option that loses the NPC line it
/// answers is a missing situation.
#[test]
fn l10n_inventory_rows_carry_kind_and_situation() {
    let gallery = common::repo_root().join("gallery");
    let doc = inventory_doc(&gallery, "zh-cn");
    let entries = doc["entries"].as_array().unwrap();
    assert!(!entries.is_empty());
    let mut kinds = BTreeSet::new();
    let mut situated = 0;
    for e in entries {
        let key = e["key"].as_str().unwrap();
        let kind = e["kind"]
            .as_str()
            .unwrap_or_else(|| panic!("{key}: no kind — key_kind does not know this key"));
        kinds.insert(kind.to_string());
        if let Some(lines) = e["situation"].as_array() {
            assert!(!lines.is_empty(), "{key}: an empty situation is omitted");
            situated += 1;
        }
        if kind == "option-label" && key.starts_with("dlg.") {
            let lines = e["situation"].as_array().expect("an option answers a line");
            assert!(
                lines
                    .iter()
                    .any(|l| l.as_str().unwrap().starts_with("Answers the NPC line: ")),
                "{key}: {lines:?}"
            );
        }
    }
    eprintln!(
        "kind bound on {} of {} rows; situation on {situated}",
        entries.len(),
        entries.len()
    );
    assert!(situated > 0);
    for k in ["dialogue", "option-label", "objective", "narration", "name"] {
        assert!(kinds.contains(k), "gallery binds no `{k}` row: {kinds:?}");
    }
}

/// An art title's row carries every character the `delve:art` font draws, and
/// only a narrate row carries a set (`tools/creator/i18n-translate.py` holds a row
/// to it, so a translation in a script the font lacks is refused before `DW0328`).
/// Bound over the gallery, which declares an art `narrate`.
#[test]
fn l10n_inventory_hands_an_art_row_the_glyphs_its_font_draws() {
    let gallery = common::repo_root().join("gallery");
    let doc = inventory_doc(&gallery, "zh-cn");
    let mut art = 0;
    for e in doc["entries"].as_array().unwrap() {
        let key = e["key"].as_str().unwrap();
        let Some(glyphs) = e.get("glyphs") else {
            continue;
        };
        art += 1;
        let glyphs = glyphs.as_str().unwrap();
        assert!(
            key.ends_with(".narrate") || key.starts_with("containers."),
            "{key}"
        );
        assert!(glyphs.contains('A') && glyphs.contains('a') && glyphs.contains(' '));
        assert!(
            !glyphs.contains('\u{6C34}'),
            "{key}: Han is not an art glyph"
        );
        let en = e["en"].as_str().unwrap();
        assert!(
            en.chars()
                .filter(|c| !"[]|".contains(*c))
                .all(|c| glyphs.contains(c))
                || en.contains("[["),
            "{key}: the English art title `{en}` passes DW0328, so its set covers it"
        );
    }
    assert!(
        art > 0,
        "the gallery declares an art narrate: 0 art rows bound"
    );
    println!("art rows bound: {art}");
}

/// A row whose recorded `source` differs from the English it reads now is
/// `stale` — the `DW0187` condition — so a translating tool redoes it instead of
/// re-recording the new English against the old translation.
#[test]
fn l10n_inventory_marks_stale_rows() {
    let dir = tmp("inventory-stale");
    common::copy_dir_all(&common::keep_trial_dir(), &dir);
    let doc = inventory_doc(&dir, "zh-cn");
    let key = doc["entries"][0]["key"].as_str().unwrap().to_string();
    let sidecar = dir.join("l10n").join("zh-cn.json");
    common::patch_file(&sidecar, |v| {
        v["source"][&key] = serde_json::json!("An English line nobody wrote.");
    });
    let doc = inventory_doc(&dir, "zh-cn");
    let stale: Vec<&str> = doc["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["stale"] == true)
        .map(|e| e["key"].as_str().unwrap())
        .collect();
    assert_eq!(stale, vec![key.as_str()]);
}

/// A warning-tier diagnostic (`DW0330`) is **reported but does not fail the run**:
/// `delvec` exits non-zero only on `Severity::Error`. This exit-code contract is what
/// makes an advisory rule possible at all — without it a warning would be an error
/// wearing a different label. Errors are unaffected (see the `DW0180`/`DW0181` test,
/// which still exits 1).
#[test]
fn dw0330_warning_reports_but_does_not_fail_the_build() {
    let pf = common::prefabs_dir();
    let dir = tmp("textfit-warning");

    let mut quests: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(common::hello_world_dir().join("quests.json")).unwrap(),
    )
    .unwrap();
    // `narrate` is a v0.4 effect; the hello-world fixture is v0.3.
    quests["dsl_version"] = serde_json::json!(DSL_VERSION);
    // An on-screen title far wider than any screen renders.
    quests["content"]["quests"][0]["on_complete"]
        .as_array_mut()
        .unwrap()
        .insert(
            0,
            serde_json::json!({
                "type": "narrate",
                "style": "title",
                "text": "A Title So Long That No Screen Anywhere Could Ever Hope To Show It"
            }),
        );
    common::materialize_from(
        &common::hello_world_dir(),
        &serde_json::json!({ "documents": { "quests": quests } }),
        &dir,
    );

    let out = delvec(&[
        "validate",
        dir.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
    ]);
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("DW0330"), "expected DW0330 to be reported:\n{s}");
    assert!(
        s.contains("warning"),
        "DW0330 must render at warning severity:\n{s}"
    );
    assert_eq!(code(&out), 0, "a warning must not fail validate:\n{s}");

    // …and the same holds through a full build.
    let built = tmp("textfit-warning-out");
    let out = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        built.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
    ]);
    assert_eq!(
        code(&out),
        0,
        "a warning must not fail build:\n{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

/// `DW0309` — a mannequin NPC declares a `skin`, but `skins/<texture_id>.png` is
/// not in the campaign directory. A build error, not a silent skip: the mannequin
/// would otherwise be summoned pointing at a texture the resource pack never
/// received, and ship as the default skin.
#[test]
fn a_missing_skin_png_is_dw0309() {
    let dir = tmp("skin-missing");
    let mut npcs: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(common::hello_world_dir().join("npcs.json")).unwrap(),
    )
    .unwrap();
    npcs["dsl_version"] = DSL_VERSION.into();
    npcs["content"]["npcs"][0]["skin"] =
        serde_json::json!({ "texture_id": "keeper", "model": "wide" });
    common::materialize_from(
        &common::hello_world_dir(),
        &serde_json::json!({ "documents": { "npcs": npcs } }),
        &dir,
    );
    // Deliberately do NOT create `skins/keeper.png`.
    let out = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        tmp("skin-missing-out").to_str().unwrap(),
        "--prefabs",
        common::prefabs_dir().to_str().unwrap(),
    ]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stderr.contains("DW0309") || stdout.contains("DW0309"),
        "expected DW0309 for a missing skin PNG:\nstderr: {stderr}\nstdout: {stdout}"
    );
    assert_ne!(code(&out), 0, "a missing skin PNG must fail the build");
}

/// A v0.6 campaign whose only skinned body is a stage-5 **actor**, patched onto
/// hello-world. Shared by the two tests below so the negative and the positive
/// are the same campaign minus one file.
fn actor_skin_campaign(name: &str) -> std::path::PathBuf {
    let camp = tmp(name);
    copy_dir(&common::hello_world_dir(), &camp);
    common::patch_file(&camp.join("quests.json"), |d| {
        d["dsl_version"] = serde_json::json!(DSL_VERSION);
        common::objective_effects(d, 0, "obj/talk").push(serde_json::json!({
            "type": "spawn-actor", "actor": "actor/giant"
        }));
        d["content"]["actors"] = serde_json::json!([
            { "id": "actor/giant", "entity": "minecraft:zombie", "answers": { "struck": "It does not stir.", "touched": "Cold, and still." }, "name": "The Sleeper",
              "anchor": "anchor/exit", "facing": "east",
              "skin": { "texture_id": "giant-idle", "model": "wide" } }
        ]);
    });
    common::declare_story_dir(&camp);
    camp
}

/// `DW0309` for an **actor**, by the same code and at the same tier as for an
/// npc — the whole point of the walk being over bodies.
///
/// This is the deletion experiment's other half. `read_skins` used to enumerate
/// `campaign.npcs.content.npcs`, so this exact campaign built green, emitted
/// `profile:{texture:"delvewright:npc/giant-idle"}` into the puppet's summon,
/// and shipped a resource pack with no such texture in it. Nothing said
/// anything. Same deletion as `a_missing_skin_png_is_dw0309`, and it must now
/// cost the same thing.
#[test]
fn a_missing_actor_skin_png_is_dw0309() {
    let camp = actor_skin_campaign("actor-skin-missing");
    // Deliberately do NOT create `skins/giant-idle.png`.
    let out = delvec(&[
        "build",
        camp.to_str().unwrap(),
        "-o",
        tmp("actor-skin-missing-out").to_str().unwrap(),
        "--prefabs",
        common::prefabs_dir().to_str().unwrap(),
    ]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stderr.contains("DW0309") || stdout.contains("DW0309"),
        "expected DW0309 for an actor's missing skin PNG:\nstderr: {stderr}\nstdout: {stdout}"
    );
    assert!(
        stderr.contains("actor/giant") || stdout.contains("actor/giant"),
        "the refusal must NAME the declaration that asked for the file:\n\
         stderr: {stderr}\nstdout: {stdout}"
    );
    assert_eq!(
        code(&out),
        3,
        "an actor's missing skin PNG must fail the build at the same tier an npc's does"
    );
}

/// **Baked and served, for either class.** With both PNGs on disk, the pack
/// carries both textures and `SKINS.md` lists both.
///
/// The positive direction of the same fact: an emitted
/// `delvewright:npc/<id>` is only true if the pack holds
/// `assets/delvewright/textures/npc/<id>.png`, and until this walk was
/// over bodies exactly one of these two was in there. `<id>` is the delve's own
/// texture id (`dsl::pack_texture_id`), derived here rather than written out, so
/// this test asserts the pairing and `skin_namespace.rs` asserts the namespace.
#[test]
fn every_declared_skin_is_baked_into_the_pack() {
    let camp = actor_skin_campaign("actor-skin-baked");
    // Give the stage-2 npc a skin too, so one build carries one of each class.
    common::patch_file(&camp.join("npcs.json"), |d| {
        d["dsl_version"] = serde_json::json!(DSL_VERSION);
        d["content"]["npcs"][0]["skin"] =
            serde_json::json!({ "texture_id": "keeper", "model": "slim" });
    });
    let skins = camp.join("skins");
    std::fs::create_dir_all(&skins).unwrap();
    // Distinctive payloads: the archive is written with the STORE method, so
    // finding these bytes proves the FILE was baked, not merely that a path
    // string was written somewhere.
    std::fs::write(skins.join("keeper.png"), b"NPC-SKIN-KEEPER-PAYLOAD").unwrap();
    std::fs::write(skins.join("giant-idle.png"), b"ACTOR-SKIN-GIANT-PAYLOAD").unwrap();

    let out = tmp("actor-skin-baked-out");
    let b = delvec(&[
        "build",
        camp.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        common::prefabs_dir().to_str().unwrap(),
    ]);
    assert_eq!(
        code(&b),
        0,
        "both PNGs present, so the build must be green: {}\n{}",
        String::from_utf8_lossy(&b.stderr),
        String::from_utf8_lossy(&b.stdout)
    );

    let zip = std::fs::read(out.join("resourcepack.zip")).expect("a skinned campaign ships a pack");
    let text = String::from_utf8_lossy(&zip).to_string();
    // Binding, stated: 2 skin declarations of 2 body classes, and both must be in
    // the archive. A pass that found one of them is the defect this test exists
    // for, so both are asserted separately and named.
    let campaign_id = {
        let world: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(camp.join("world.json")).unwrap())
                .unwrap();
        world["campaign_id"].as_str().unwrap().to_string()
    };
    for (class, id, payload) in [
        ("npc/keeper", "keeper", "NPC-SKIN-KEEPER-PAYLOAD"),
        ("actor/giant", "giant-idle", "ACTOR-SKIN-GIANT-PAYLOAD"),
    ] {
        let baked = delvewright_dsl::pack_texture_id(&campaign_id, id);
        assert!(
            text.contains(&format!("assets/delvewright/textures/npc/{baked}.png")),
            "`{class}` declares `skin.texture_id` `{id}` and the pack has no entry for it — \
             its mannequin would ship pointing at a texture nothing serves"
        );
        assert!(
            text.contains(payload),
            "`{class}`'s PNG bytes are not in the pack: the entry was named but the file was \
             not baked"
        );
    }

    let note = std::fs::read_to_string(out.join("SKINS.md")).unwrap();
    assert!(
        note.contains("`keeper`") && note.contains("`giant-idle`"),
        "SKINS.md tells the host what the pack carries; it must list every baked skin: {note}"
    );
}

// ---------------------------------------------------------------------------
// spec-0025 — the branch artifacts, and the v0.8 emission fence
// ---------------------------------------------------------------------------

/// The two-branch fixture builds, emits both spec-0025 artifacts under
/// `validation/`, hashes them into the manifest like every other output, and is
/// byte-identical across runs (ADR-0006).
#[test]
fn branch_artifacts_are_emitted_hashed_and_byte_identical() {
    let fx = common::compiler_fixtures_dir().join("branch-two-endings");
    let pf = common::prefabs_dir();
    let out_a = tmp("branch-a");
    let out_b = tmp("branch-b");
    for out in [&out_a, &out_b] {
        let r = delvec(&[
            "build",
            fx.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
            "--prefabs",
            pf.to_str().unwrap(),
        ]);
        assert_eq!(code(&r), 0, "build: {}", String::from_utf8_lossy(&r.stderr));
    }
    let a = read_tree(&out_a);
    let b = read_tree(&out_b);
    assert_eq!(a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>());
    for (path, bytes) in &a {
        assert_eq!(bytes, &b[path], "byte mismatch in {path}");
    }
    for f in [
        "validation/branch-plan.json",
        "validation/world-chronicle-0.md",
        "validation/world-chronicle-1.md",
    ] {
        assert!(a.contains_key(f), "missing {f}: {:?}", a.keys());
    }
    // Validation metadata, never shipped gameplay: nothing under `datapack/`.
    assert!(!a.keys().any(|k| k.starts_with("datapack/branch")));
    // Listed in the manifest like `critical-path-waypoints.json`.
    let manifest: serde_json::Value =
        serde_json::from_slice(&a["manifest.json"]).expect("manifest parses");
    let outputs = manifest["outputs"].as_object().expect("outputs map");
    for f in [
        "validation/branch-plan.json",
        "validation/world-chronicle-0.md",
    ] {
        assert!(outputs.contains_key(f), "manifest does not hash {f}");
    }
}

/// **The harness tier's input** (spec-0025 §3): one EXECUTABLE path per reachable
/// branch, in the ordinary `critical-path.json` contract, with the branch's
/// scripted dialogue choice inside its own `talk-to` step.
///
/// The identity that makes a branch run mean something: the branch the exported
/// path already walks gets a byte-identical file, so "branch coverage" is coverage
/// of the same contract the ladder has always proven — not of a second, less
/// tested one. The sibling branch differs in exactly the two ways the story does:
/// the option it takes at the fork, and the objectives it reaches afterwards.
#[test]
fn each_branch_gets_an_executable_path_in_the_critical_path_contract() {
    let fx = common::compiler_fixtures_dir().join("branch-two-endings");
    let pf = common::prefabs_dir();
    let out = tmp("branch-paths");
    let r = delvec(&[
        "build",
        fx.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
    ]);
    assert_eq!(code(&r), 0, "build: {}", String::from_utf8_lossy(&r.stderr));
    let tree = read_tree(&out);
    let plan: serde_json::Value =
        serde_json::from_slice(&tree["validation/branch-plan.json"]).unwrap();
    let file = |id: &str, what: &str| {
        format!(
            "validation/world-{what}-{}.json",
            common::world_of_branch(&plan, id)
        )
    };

    // The exported branch's path IS the exported path.
    assert_eq!(
        tree[&file("branch/hold", "path")],
        tree["critical-path.json"],
        "the branch the critical path already walks must get the same bytes"
    );

    let bolt: serde_json::Value =
        serde_json::from_slice(&tree[&file("branch/bolt", "path")]).unwrap();
    // Same contract the harness parses — the version fields the bot checks first.
    assert_eq!(
        bolt["format_version"],
        delvec::compiler::plan::CRITICAL_PATH_FORMAT_VERSION
    );
    assert_eq!(bolt["campaign_id"], "hello-world");
    let steps = bolt["steps"].as_array().unwrap();
    // The scripted choice rides inside the step: the bolt branch takes the option
    // the hold branch does not, and a dialog button is unclickable by a bot, so
    // the `/trigger` line the button runs is what the harness sends.
    let talk = steps
        .iter()
        .find(|s| s["action"] == "talk-to")
        .expect("a talk-to step");
    assert_eq!(talk["objective"], "obj/decide");
    assert_eq!(talk["command"], "/trigger dw.dlg_keeper set 3");
    // ...and the storyline after the fork is the bolt branch's, not the hold
    // branch's — the whole point of walking it.
    let objectives: Vec<&str> = steps
        .iter()
        .filter_map(|s| s["objective"].as_str().or(s["of"]["id"].as_str()))
        .collect();
    assert!(objectives.contains(&"obj/bolt"), "{objectives:?}");
    assert!(!objectives.contains(&"obj/watch"), "{objectives:?}");
    assert!(!objectives.contains(&"obj/walk-out"), "{objectives:?}");
    // Terminal step: the branch ends the campaign, like every proven path.
    assert_eq!(steps.last().unwrap()["action"], "assert-complete");

    // Validation metadata, hashed like the rest — never shipped gameplay.
    let manifest: serde_json::Value = serde_json::from_slice(&tree["manifest.json"]).unwrap();
    for f in [file("branch/hold", "path"), file("branch/bolt", "path")] {
        assert!(
            manifest["outputs"].as_object().unwrap().contains_key(&f),
            "manifest does not hash {f}"
        );
    }
    assert!(!tree.keys().any(|k| k.starts_with("datapack/branch")));
}

/// Every REACHABLE branch gets its own waypoint artifact
/// (`validation/branch-waypoints-<slug>.json`) in the `critical-path-waypoints`
/// shape, derived from the branch's OWN path over the same assembled world its
/// per-branch DW0311 proof ran over.
///
/// Two identities pin the derivation: the branch the exported path already walks
/// gets **byte-identical** waypoints (same routes, same thinning), and a
/// fork-divergent sibling gets waypoints whose leg destinations are ITS OWN step
/// positions — never the exported path's, which is a different sequence whose
/// origins/indices must not be inherited (the same trap `Plan::branch_gate_model`
/// documents for gate fire-steps).
#[test]
fn each_reachable_branch_gets_its_own_waypoint_artifact() {
    let fx = common::compiler_fixtures_dir().join("branch-two-endings");
    let pf = common::prefabs_dir();
    let out = tmp("branch-waypoints");
    let r = delvec(&[
        "build",
        fx.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
    ]);
    assert_eq!(code(&r), 0, "build: {}", String::from_utf8_lossy(&r.stderr));
    let tree = read_tree(&out);
    let plan: serde_json::Value =
        serde_json::from_slice(&tree["validation/branch-plan.json"]).unwrap();
    let file = |id: &str, what: &str| {
        format!(
            "validation/world-{what}-{}.json",
            common::world_of_branch(&plan, id)
        )
    };

    // The branch the exported path walks: same routes, same bytes.
    assert_eq!(
        tree[&file("branch/hold", "waypoints")],
        tree["validation/critical-path-waypoints.json"],
        "the branch the critical path already walks must get identical waypoints"
    );

    // The fork-divergent sibling: its legs follow ITS path, not the exported one.
    assert_ne!(
        tree[&file("branch/bolt", "waypoints")],
        tree["validation/critical-path-waypoints.json"],
        "a fork-divergent branch must not inherit the exported path's legs"
    );
    let cell = |p: &serde_json::Value| -> Vec<i64> {
        p.as_array()
            .unwrap()
            .iter()
            .map(|n| n.as_i64().unwrap())
            .collect()
    };
    // A leg's destination: its `to` and the cell it ends at (format 23,
    // spec-0150 §3: a `perform` step names its stance, not its anchor).
    let leg_destinations = |wp: &serde_json::Value| -> Vec<(Vec<i64>, Vec<i64>)> {
        wp["legs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| {
                (
                    cell(&l["to"]),
                    cell(l["waypoints"].as_array().unwrap().last().unwrap()),
                )
            })
            .collect()
    };
    let step_positions = |cp: &serde_json::Value| -> Vec<Vec<i64>> {
        cp["steps"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|s| {
                let stands: Vec<Vec<i64>> = s["steps"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|i| i.get("stand").map(cell))
                    .collect();
                s.get("pos").map(cell).into_iter().chain(stands)
            })
            .collect()
    };
    for slug in ["branch/hold", "branch/bolt"] {
        let wp: serde_json::Value =
            serde_json::from_slice(&tree[&file(slug, "waypoints")]).unwrap();
        let cp: serde_json::Value = serde_json::from_slice(&tree[&file(slug, "path")]).unwrap();
        assert_eq!(wp["campaign_id"], "hello-world");
        let legs = leg_destinations(&wp);
        assert!(
            !legs.is_empty(),
            "{slug}: a branch with walked legs exports them"
        );
        let positions = step_positions(&cp);
        for (to, end) in &legs {
            assert!(
                positions.contains(to) || positions.contains(end),
                "{slug}: leg destination {to:?} is not one of ITS OWN path's step \
                 positions {positions:?} — the legs must follow the branch's own path"
            );
        }
        // Every leg carries a non-empty proven polyline (the harness contract).
        for l in wp["legs"].as_array().unwrap() {
            assert!(!l["waypoints"].as_array().unwrap().is_empty());
        }
    }

    // Validation metadata, hashed like the rest — never shipped gameplay.
    let manifest: serde_json::Value = serde_json::from_slice(&tree["manifest.json"]).unwrap();
    for f in [
        file("branch/hold", "waypoints"),
        file("branch/bolt", "waypoints"),
    ] {
        assert!(
            manifest["outputs"].as_object().unwrap().contains_key(&f),
            "manifest does not hash {f}"
        );
    }
    assert!(!tree.keys().any(|k| k.starts_with("datapack/branch")));
}

/// A campaign that declares no branch point emits no branch path — the whole
/// harness tier is opt-in, and hello-world's output is untouched by spec-0025.
#[test]
fn a_campaign_without_branches_emits_no_branch_path() {
    let out = tmp("no-branch-paths");
    let r = delvec(&[
        "build",
        common::hello_world_dir().to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        common::prefabs_dir().to_str().unwrap(),
    ]);
    assert_eq!(code(&r), 0, "build: {}", String::from_utf8_lossy(&r.stderr));
    let tree = read_tree(&out);
    assert!(
        !tree.keys().any(|k| k.starts_with("validation/branch-")),
        "{:?}",
        tree.keys().collect::<Vec<_>>()
    );
}

// ---------------------------------------------------------------------------
// `delvec build --perturb` — the observer, shown its own defect
// ---------------------------------------------------------------------------
//
// The stage-5 blockout battery claims to OBSERVE the built bytes rather than
// replay the arithmetic that laid them (`compiler.md`, "why the battery is an
// observer and not a replay"). Until this flag existed that claim could only be
// read off a `cargo test` transcript: `blockout::Perturb` is reachable from Rust
// and from nowhere else, and a doctored PLAN cannot stand in for a doctored
// derivation, because the observer compares the plan against bytes derived from
// that same plan — a plan edit reds at stage 4 before a block is laid.
//
// The subject is the METRICS GYM, generated by the engine under test from its
// own metrics table. It needs no prefab content, no content checkout and no
// pin — the build is handed an empty prefab library, exactly as
// `tools/ci/determinism-subject.sh` does — so what these tests measure cannot
// depend on a second repository.

/// The gym, and the empty prefab library it is built against — generated once
/// for every test that reads it, in whichever process asks first
/// (`common::built`), because it is a pure function of the engine.
fn gym() -> &'static (std::path::PathBuf, std::path::PathBuf) {
    static GYM: std::sync::OnceLock<(std::path::PathBuf, std::path::PathBuf)> =
        std::sync::OnceLock::new();
    GYM.get_or_init(|| {
        let root = common::built::built(
            "perturb-gym",
            common::built::Inputs::new().text("the metrics gym, and an empty prefab library"),
            |root| {
                let dir = root.join("gym");
                std::fs::create_dir_all(root.join("prefabs")).unwrap();
                let out = delvec(&["metrics", "--gym", dir.to_str().unwrap()]);
                assert_eq!(
                    code(&out),
                    0,
                    "the gym must generate: {}",
                    String::from_utf8_lossy(&out.stderr)
                );
            },
        );
        let dir = root.join("gym");
        assert!(dir.join("site-plan.json").is_file(), "the gym has a plan");
        (dir, root.join("prefabs"))
    })
}

/// A digest of every file under `dir`, so a run that wrote something beside its
/// input cannot pass for one that wrote nothing.
fn tree_fingerprint(dir: &Path) -> BTreeMap<String, u64> {
    fn walk(dir: &Path, base: &Path, out: &mut BTreeMap<String, u64>) {
        for e in std::fs::read_dir(dir).expect("a directory under test is readable") {
            let p = e.expect("a directory entry").path();
            if p.is_dir() {
                walk(&p, base, out);
            } else {
                let bytes = std::fs::read(&p).expect("a file under test is readable");
                let mut h: u64 = 1469598103934665603;
                for b in &bytes {
                    h = (h ^ u64::from(*b)).wrapping_mul(1099511628211);
                }
                out.insert(
                    p.strip_prefix(base)
                        .expect("under base")
                        .display()
                        .to_string(),
                    h,
                );
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

/// Run one perturbed build over the gym and return what it said.
///
/// The invariants that hold for EVERY knob are asserted here rather than in each
/// test, so a knob added later gets them without anybody remembering: the run
/// exits at the build tier, it names the knob it was asked for, it says it wrote
/// no tree, and the campaign directory it read is byte-identical afterwards.
fn perturbed(knob: &str, place: Option<&str>) -> String {
    let (dir, prefabs) = gym();
    let before = tree_fingerprint(dir);
    let mut args = vec![
        "build",
        dir.to_str().unwrap(),
        "--prefabs",
        prefabs.to_str().unwrap(),
        "--perturb",
        knob,
    ];
    if let Some(p) = place {
        args.push("--perturb-place");
        args.push(p);
    }
    let out = delvec(&args);
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(
        code(&out),
        3,
        "a perturbed build exits at the build tier whatever the observer says: {err}"
    );
    assert!(
        err.contains(&format!("`{knob}`")),
        "the run must name the defect it asked for: {err}"
    );
    assert!(
        err.contains("NO output tree"),
        "the run must say it writes nothing: {err}"
    );
    assert_eq!(
        tree_fingerprint(dir),
        before,
        "a perturbed build wrote into the campaign directory it was reading"
    );
    err
}

/// **The structural guarantee, at the argument level**: a perturbed build has
/// nowhere to write.
///
/// `--out` and `--perturb` are declared as conflicting arguments, so this is not
/// a decision the program makes after deriving — the invocation carrying both is
/// refused by the parser and no code runs at all. That is what makes a perturbed
/// tree unadmittable rather than merely unadmitted: `tools/creator/staging-gate.py`
/// fingerprints a build by hashing its `manifest.json`, and a tree that was
/// never written has no manifest and therefore no identity to bind a token to.
#[test]
fn a_perturbed_build_is_refused_an_output_directory() {
    let (dir, prefabs) = gym();
    let out_dir = tmp("perturb-forbidden-out");
    // `tmp` creates the directory; the point is that nothing is written INTO it.
    let r = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "--prefabs",
        prefabs.to_str().unwrap(),
        "--out",
        out_dir.to_str().unwrap(),
        "--perturb",
        "short-walls",
    ]);
    let err = String::from_utf8_lossy(&r.stderr);
    assert_eq!(code(&r), 2, "clap refuses the combination: {err}");
    assert!(
        err.contains("--out") && err.contains("--perturb"),
        "the refusal must name both arguments: {err}"
    );
    assert!(
        tree_fingerprint(&out_dir).is_empty(),
        "the refused invocation wrote an output tree"
    );
    assert!(!out_dir.join("manifest.json").exists());
}

/// The knobs whose defect this campaign's own shape gives the observer nothing
/// to see are refused too, in those words.
///
/// This is a fact about the GYM, stated so it can go stale loudly: the gym's
/// plan declares no `contact` crossing for `wall-contacts` to wall, no
/// `box-height` identity for `low-ceiling` to shorten, and no `barred` way for
/// `bury-barred` to wall behind. If the gym grows any of them,
/// this test reds — and that red is the finding that a knob became demonstrable
/// here, not a flake.
#[test]
fn a_defect_this_campaign_has_nothing_for_is_still_refused() {
    for (knob, place, why) in [
        ("wall-contacts", None, "the gym allocates no contact"),
        ("bury-barred", None, "the gym declares no barred way"),
        (
            "low-ceiling",
            Some("node/bay-3"),
            "the gym declares no box-height identity",
        ),
    ] {
        let err = perturbed(knob, place);
        assert!(
            err.contains("NOTHING refused"),
            "`{knob}` ({why}) must report that no observer fired: {err}"
        );
    }
}

/// `DW0836`: every hole cut one cell over.
#[test]
fn perturb_slide_openings_reddens_dw0836() {
    let err = perturbed("slide-openings", None);
    assert!(err.contains("DW0836"), "{err}");
    assert!(
        err.contains("the built world does not have the opening the plan allocated"),
        "the refusal must name the seam: {err}"
    );
}

/// `DW0836`: one place's mass laid at a height the plan did not choose.
#[test]
fn perturb_sink_reddens_dw0836_on_the_realized_rise() {
    let err = perturbed("sink", Some("node/bay-3"));
    assert!(err.contains("DW0836"), "{err}");
    assert!(
        err.contains("spans a climb of"),
        "the realized rise must be what disagreed: {err}"
    );
}

/// `DW0837`: one place left solid.
#[test]
fn perturb_brick_up_reddens_dw0837() {
    let err = perturbed("brick-up", Some("node/bay-3"));
    assert!(err.contains("DW0837"), "{err}");
    assert!(
        err.contains("no body can reach `node/bay-3`"),
        "the refusal must name the place: {err}"
    );
}

/// `DW0838`: walls a course tall, and both observers that see it.
///
/// The build STOPS at its first refusal — `emit::BuildFailure` carries one code
/// and one message — and for this defect that is `DW0836`, because walls a
/// course tall also leave every wall open above its allocation. `DW0838` is the
/// code the knob is documented to redden and the one row 60 of
/// `docs/demo-levels.md` promises a reader will see naming the wall course, so
/// the battery states its whole refusal set and prints the messages after the
/// first. Asserting both is what keeps that from silently regressing to one.
#[test]
fn perturb_short_walls_reddens_dw0838_beside_dw0836() {
    let err = perturbed("short-walls", None);
    assert!(
        err.contains("DW0836") && err.contains("DW0838"),
        "one defect, two observers: {err}"
    );
    assert!(
        err.contains("joined by geometry the plan allocated no seam for"),
        "`DW0838` must name the crossing it found: {err}"
    );
    // On the gym's open site, a stand-in whose shell came out short lets a
    // body onto the commons: a stand-in has no opening but its seams, so that
    // is the derivation's own leak (spec-0098 §14).
    assert!(
        err.contains("is a stand-in") && err.contains("a cell outside every place's claim"),
        "`DW0838` must name a stand-in leaking onto the commons: {err}"
    );
    assert!(
        err.contains("blockout battery:") && err.contains("refusal(s)"),
        "the battery must state its whole refusal set: {err}"
    );
}

/// The arity and the place are refused before anything derives, and each refusal
/// says what the flag would have decided.
#[test]
fn the_perturbation_flag_refuses_what_it_cannot_attribute() {
    let (dir, prefabs) = gym();
    let base = |extra: &[&str]| -> Output {
        let mut args = vec![
            "build",
            dir.to_str().unwrap(),
            "--prefabs",
            prefabs.to_str().unwrap(),
        ];
        args.extend_from_slice(extra);
        delvec(&args)
    };

    // Two knobs at once: the code that fires would say nothing about which
    // defect it saw.
    let r = base(&["--perturb", "short-walls", "--perturb", "brick-up"]);
    assert_eq!(code(&r), 1);
    assert!(
        String::from_utf8_lossy(&r.stderr).contains("exactly one knob"),
        "{}",
        String::from_utf8_lossy(&r.stderr)
    );

    // A place-taking knob with no place would derive a clean map and report an
    // observer that failed to observe — true about the wrong thing.
    let r = base(&["--perturb", "brick-up"]);
    assert_eq!(code(&r), 1);
    assert!(
        String::from_utf8_lossy(&r.stderr).contains("--perturb-place"),
        "{}",
        String::from_utf8_lossy(&r.stderr)
    );

    // A place on a knob that damages the whole derivation decides nothing.
    let r = base(&["--perturb", "short-walls", "--perturb-place", "node/pit"]);
    assert_eq!(code(&r), 1);
    assert!(
        String::from_utf8_lossy(&r.stderr).contains("not one place"),
        "{}",
        String::from_utf8_lossy(&r.stderr)
    );

    // A place no box declares, checked against the site plan's own boxes.
    let r = base(&["--perturb", "brick-up", "--perturb-place", "node/nowhere"]);
    assert_eq!(code(&r), 1);
    let err = String::from_utf8_lossy(&r.stderr);
    assert!(err.contains("declares no such place"), "{err}");
    assert!(
        err.contains("node/bay-3"),
        "the refusal must list what the plan does declare: {err}"
    );

    // An unknown knob is refused by the parser, which lists the value set it
    // takes from `Knob::ALL` — so a seventh defect is offered here for free.
    let r = base(&["--perturb", "no-such-defect"]);
    assert_eq!(code(&r), 2);
    let err = String::from_utf8_lossy(&r.stderr);
    for knob in [
        "slide-openings",
        "sink",
        "short-walls",
        "brick-up",
        "low-ceiling",
        "wall-contacts",
        "open-stairwells",
        "bury-barred",
    ] {
        assert!(err.contains(knob), "`{knob}` is not offered: {err}");
    }
}

/// An ordinary build is untouched: no `--perturb`, an output tree, exit 0.
///
/// The pair matters more than either half — the demonstration is only worth
/// anything beside a run of the same campaign that passes, and row 60 of
/// `docs/demo-levels.md` shows exactly that pairing.
#[test]
fn the_unperturbed_gym_builds_and_writes_its_tree() {
    let (shared, prefabs) = gym();
    // A proven build keeps its proofs beside the campaign it built (spec-0151
    // §10.9). The shared gym is the campaign every perturbed build reads and
    // fingerprints before and after, so this build reads a private copy: run
    // beside them on the shared one, its store lands between their two
    // fingerprints.
    let dir = &tmp("perturb-clean-gym").join("gym");
    common::copy_campaign(shared, dir);
    let out_dir = tmp("perturb-clean-out");
    let r = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "--prefabs",
        prefabs.to_str().unwrap(),
        "--out",
        out_dir.to_str().unwrap(),
    ]);
    assert_eq!(
        code(&r),
        0,
        "the gym builds clean: {}",
        String::from_utf8_lossy(&r.stderr)
    );
    assert!(
        out_dir.join("manifest.json").is_file(),
        "the tree a staging admission token binds to"
    );
    let err = String::from_utf8_lossy(&r.stderr);
    assert!(
        err.contains("blockout battery binding:"),
        "the observer states what it examined even when it finds nothing: {err}"
    );
    assert!(
        !err.contains("perturbed build"),
        "an ordinary build says nothing about perturbation: {err}"
    );
}

/// spec-0102 §5.1: every build prints the pulse binding, and a campaign that
/// declares no pulse prints a measured zero.
#[test]
fn a_build_with_no_pulse_prints_a_zero_pulse_binding() {
    let pf = common::prefabs_dir();
    let out = tmp("pulse-zero-out");
    let r = delvec(&[
        "build",
        common::keep_trial_dir().to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        pf.to_str().unwrap(),
    ]);
    let stderr = String::from_utf8_lossy(&r.stderr);
    assert_eq!(code(&r), 0, "{stderr}");
    assert!(
        stderr.contains("pulse binding: 0 pulse(s), 0 staged;"),
        "the zero is printed:\n{stderr}"
    );
    assert!(!out.join("validation/pulses.json").exists());
}
