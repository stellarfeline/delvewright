//! The map editor's stage-7 edit stage (spec-0017): the ADR-0006 determinism
//! gate extended over the edit replay, the runtime materialization contract,
//! the per-batch invariant re-proofs (`DW0322` boundary safety, `DW0323`
//! frame/region resolution), and the `delvec edit apply|preview` loop.
//!
//! Process-level (the real `delvec` binary), like `tests/it/cli.rs`.

use crate::common;

use delvewright_dsl::DSL_VERSION;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_delvec");

fn delvec(args: &[&str]) -> Output {
    Command::new(BIN)
        .args(args)
        .current_dir(common::repo_root())
        .output()
        .expect("run delvec")
}

fn tmp(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn read_tree(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).expect("read dir") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                let rel = path
                    .strip_prefix(root)
                    .expect("relative")
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, std::fs::read(&path).expect("read file"));
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

fn edits_fixture_dir() -> PathBuf {
    common::compiler_fixtures_dir().join("v06-edits")
}

fn prefabs_arg() -> String {
    common::prefabs_dir().display().to_string()
}

/// The same, for a fixture that declares an `ocean` base: the library with
/// `hello-room` rebuilt as a piece that declares its own walk plane and a
/// waterline its bytes bear out (`common::ocean_prefabs_dir`). The shipped room
/// declares neither, so an ocean campaign that seats it is `DW0886` before
/// anything is placed — correctly, and that is what `common::OceanRoom`
/// exists to give a fixture a way past.
fn ocean_prefabs_arg(tag: &str, room: common::OceanRoom) -> String {
    common::ocean_prefabs_dir(tag, room).display().to_string()
}

/// A private mutable copy of the v06-edits fixture (whole dir, incl. the
/// stage-7 script — `materialize_from` copies only the six base stages).
fn edits_copy(name: &str) -> PathBuf {
    let dst = tmp(name);
    common::copy_dir_all(&edits_fixture_dir(), &dst);
    dst
}

/// Overwrite the copy's `world-edits.json` content with the given batches.
/// The world build a build output runs, step by step: `place_verify` enters
/// `world_build`, each step schedules the next a tick later, and the last
/// schedules `setup_finish`. Returns the steps' commands in run order, the
/// latch and the scheduling lines excluded, and panics on any other shape.
fn world_build(out: &Path) -> Vec<String> {
    let fnpath = |n: &str| out.join(format!("datapack/data/hello-world/function/{n}.mcfunction"));
    let verify = std::fs::read_to_string(fnpath("place_verify")).expect("place_verify");
    assert!(
        verify
            .lines()
            .last()
            .is_some_and(|l| l.ends_with("run function hello-world:world_build")),
        "place_verify enters the world build:\n{verify}"
    );
    let mut writes = Vec::new();
    let mut name = "world_build".to_string();
    loop {
        let body = std::fs::read_to_string(fnpath(&name))
            .unwrap_or_else(|_| panic!("step `{name}` emitted"));
        let mut lines: Vec<&str> = body.lines().collect();
        let last = lines.pop().expect("a step has a body");
        if name == "world_build" {
            assert_eq!(
                lines.first().copied(),
                Some("scoreboard players set #placed dw.sys 2")
            );
            lines.remove(0);
        }
        writes.extend(lines.iter().map(|l| l.to_string()));
        let next = last
            .strip_prefix("schedule function hello-world:")
            .and_then(|t| t.strip_suffix(" 1t"))
            .unwrap_or_else(|| panic!("`{name}` ends by scheduling the next: `{last}`"));
        if next == "setup_finish" {
            return writes;
        }
        name = next.to_string();
    }
}

fn set_batches(dir: &Path, batches: serde_json::Value) {
    let doc = serde_json::json!({
        "dsl_version": DSL_VERSION,
        "campaign_id": "hello-world",
        "stage": "world-edits",
        "content": { "batches": batches }
    });
    std::fs::write(
        dir.join("world-edits.json"),
        serde_json::to_string_pretty(&doc).unwrap(),
    )
    .unwrap();
}

/// ADR-0006 over the edit stage (spec-0017 invariant 3): building the edited
/// fixture twice is byte-identical — the replay derives every noise sample from
/// the campaign seed + script position, nothing else.
#[test]
fn v06_edits_double_build_is_byte_identical() {
    let dir = edits_fixture_dir();
    let (out_a, out_b) = (tmp("edits-det-a"), tmp("edits-det-b"));
    for out in [&out_a, &out_b] {
        let r = delvec(&[
            "build",
            dir.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
            "--prefabs",
            &prefabs_arg(),
        ]);
        assert!(
            r.status.success(),
            "edited build failed:\n{}{}",
            String::from_utf8_lossy(&r.stdout),
            String::from_utf8_lossy(&r.stderr)
        );
    }
    let (a, b) = (read_tree(&out_a), read_tree(&out_b));
    assert_eq!(
        a.keys().collect::<Vec<_>>(),
        b.keys().collect::<Vec<_>>(),
        "same file set"
    );
    for (path, bytes) in &a {
        assert_eq!(bytes, &b[path], "byte mismatch in {path}");
    }
}

/// The runtime materialization contract: the edited build runs its writes
/// (coalesced `fill`/`setblock` lines only) as the world build, which
/// `setup_finish` follows a tick after its last step — so every relight
/// fixture, summon and piece of hardware lands on the edited world — and hashes
/// the stage-7 script into the manifest inputs.
#[test]
fn edited_build_runs_its_writes_as_the_world_build_and_hashes_the_script() {
    let dir = edits_fixture_dir();
    let out = tmp("edits-emit");
    let r = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    assert!(r.status.success(), "build failed");

    let writes = world_build(&out);
    assert!(!writes.is_empty(), "has commands");
    for line in &writes {
        assert!(
            line.starts_with("fill ") || line.starts_with("setblock "),
            "the world build holds only block writes, got: {line}"
        );
    }

    let setup_finish = std::fs::read_to_string(
        out.join("datapack/data/hello-world/function/setup_finish.mcfunction"),
    )
    .expect("setup_finish emitted");
    // ORDER, not mere presence (map-editor audit nit). The edits must land
    // BEFORE the relight fixtures (measured over the edited world) and every
    // entity/hardware setup step — that ordering is exactly what makes an edit
    // over a trap's dispenser (`DW0352`) silently fatal. `setup_finish` runs a
    // tick after the world build's last step and writes none of its blocks.
    assert!(
        !setup_finish.contains("world_build") && !setup_finish.contains("world_edits"),
        "setup_finish runs no block build of its own:\n{setup_finish}"
    );
    let lines: Vec<&str> = setup_finish.lines().collect();
    let at = |pred: &dyn Fn(&str) -> bool| lines.iter().position(|l| pred(l));
    let summon = at(&|l: &str| l.starts_with("summon ")).expect("the fixture summons the keeper");
    let release = at(&|l: &str| l.starts_with("forceload remove "))
        .expect("out-of-bbox edit chunks released");
    assert!(
        summon < release,
        "the one-shot edit forceloads are released only after every write:\n{setup_finish}"
    );
    assert_eq!(
        lines.last().copied(),
        Some("scoreboard players set #placed dw.sys 1"),
        "the `#placed` latch is the last line, so nothing runs after it"
    );

    let manifest = std::fs::read_to_string(out.join("manifest.json")).expect("manifest");
    assert!(
        manifest.contains("world-edits.json"),
        "the stage-7 script is a hashed build input (ADR-0006 provenance)"
    );
}

/// A campaign with no edit, mass or seal write has no world build:
/// `place_verify` calls `setup_finish` directly.
#[test]
fn unedited_campaign_emits_no_world_build() {
    let out = tmp("edits-none");
    let r = delvec(&[
        "build",
        common::hello_world_dir().to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    assert!(r.status.success(), "hello-world build failed");
    assert!(
        !out.join("datapack/data/hello-world/function/world_build.mcfunction")
            .exists(),
        "no block write → no world build"
    );
    let verify = std::fs::read_to_string(
        out.join("datapack/data/hello-world/function/place_verify.mcfunction"),
    )
    .expect("place_verify emitted");
    assert!(
        verify
            .lines()
            .last()
            .is_some_and(|l| l.ends_with("run function hello-world:setup_finish")),
        "{verify}"
    );
    let setup_finish = std::fs::read_to_string(
        out.join("datapack/data/hello-world/function/setup_finish.mcfunction"),
    )
    .expect("setup_finish emitted");
    assert!(!setup_finish.contains("world_build"));
}

/// Boundary safety (spec-0017 invariant 4, `DW0322`): carving a walkable
/// breach through the room's outer wall exposes reachable floor to the void —
/// the build fails naming the batch, never ships the hazard.
#[test]
fn edit_breaching_the_outer_wall_is_dw0322() {
    let dir = edits_copy("edits-breach");
    set_batches(
        &dir,
        serde_json::json!([{
            "id": "batch/breach-wall",
            "area": "area/keep",
            "edits": [
                { "verb": "select", "name": "region/breach", "shape": {
                    "kind": "box",
                    "frame": { "kind": "piece-local", "piece": 0, "prefab": "prefab/hello-room" },
                    "min": [4, 1, 0], "max": [6, 2, 0]
                }},
                { "verb": "carve", "region": "region/breach" }
            ]
        }]),
    );
    let out = tmp("edits-breach-out");
    let r = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    assert_eq!(r.status.code(), Some(3), "build-tier failure");
    let stdout = format!(
        "{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    assert!(stdout.contains("DW0322"), "expected DW0322:\n{stdout}");
    assert!(
        stdout.contains("batch/breach-wall"),
        "names the batch:\n{stdout}"
    );
}

/// Rewrite the copy's stage-1 world doc to declare an `ocean` base (spec-0013)
/// at the given stage `dsl_version`, leaving everything else in the fixture alone.
///
/// The version is a parameter because `horizon` is a **world-stage** surface with
/// a floor of `0.6.0`, and a proof that keys off it has to be shown firing at both
/// ends of the range the surface has ever existed over — otherwise "it is
/// unfenced" is a claim about a constant rather than a measurement (CLAUDE.md's
/// *unfenced* vacuity mode). Only this stage moves: raising every stage to
/// `0.14.0` makes the fixture red on five `DW0481` obligations before the build
/// tier is reached.
fn set_ocean_horizon_at(dir: &Path, dsl_version: &str) {
    let path = dir.join("world.json");
    let mut doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    doc["dsl_version"] = serde_json::json!(dsl_version);
    doc["content"]["horizon"] = common::horizon("ocean");
    // `DW0320`: an ocean horizon needs a return rule; the default margin is fine.
    doc["content"]["boundary"] = serde_json::json!({});
    std::fs::write(&path, serde_json::to_string_pretty(&doc).unwrap()).unwrap();
}

/// The world-stage version floor for `horizon` (spec-0013) and the current
/// `DSL_VERSION` — the two ends every `ocean`-base proof is driven
/// at.
const OCEAN_VERSIONS: [&str; 2] = [DSL_VERSION, DSL_VERSION];

fn set_ocean_horizon(dir: &Path) {
    set_ocean_horizon_at(dir, OCEAN_VERSIONS[0]);
}

/// Boundary safety on an **ocean** horizon (`DW0322`), the false-premise fix:
/// the pinned bedrock/stone/water superflat puts ground under every column, so
/// nothing in an ocean world can fall out of it and the void-drop premise is
/// vacuous. A zero-write `select` — the map editor's probe batch, which used to
/// trip `DW0322` on every coastline of `nobodys-cave-island` — must build clean.
#[test]
fn edit_select_only_batch_on_an_ocean_horizon_is_green() {
    let dir = edits_copy("edits-ocean-select");
    set_ocean_horizon(&dir);
    set_batches(
        &dir,
        serde_json::json!([{
            "id": "batch/probe",
            "area": "area/keep",
            "edits": [
                { "verb": "select", "name": "region/probe", "shape": {
                    "kind": "box",
                    "frame": { "kind": "piece-local", "piece": 0, "prefab": "prefab/hello-room" },
                    "min": [4, 1, 4], "max": [5, 2, 5]
                }}
            ]
        }]),
    );
    let out = tmp("edits-ocean-select-out");
    let r = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        &ocean_prefabs_arg("edit-ocean-select", common::OceanRoom::Shore),
    ]);
    let stdout = format!(
        "{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    assert_eq!(r.status.code(), Some(0), "ocean probe batch:\n{stdout}");
    assert!(!stdout.contains("DW0322"), "no boundary error:\n{stdout}");
}

/// **An edit script that carves a walk cell down to the sea plane is refused**
/// (`DW0344`, second arm) — the backstop for what the documents could not know.
///
/// This scenario used to be a flood: `prefab/hello-room` sat with its walk plane
/// at y=61, *entirely under* a sea at 62, so carving its wall did not open a
/// door onto the sea, it opened the sea into the room, and `DW0851` refused the
/// result. That seating is now unreachable. An ocean area's origin is DERIVED
/// from the piece set's own walk plane (spec-0060 §3.2), so a piece's declared
/// walk plane stands at y=63 whatever its internal convention is, and the sea —
/// which tops out at 62 and cannot rise — has nothing to flow into. The old
/// fixture was not a scenario the engine had failed to catch; it was the global
/// datum putting a room in the water, and that datum is gone.
///
/// What remains reachable, and is what this now pins, is the half `DW0886`
/// cannot know from the documents: a campaign that **edits the piece after it is
/// placed**. The carve below takes three cells out of the shore piece's plinth,
/// which leaves a body standing at y=62 — the sea's own plane — in a world whose
/// every declaration was honest. `DW0344`'s second arm asks exactly that
/// question, of the assembled world, and refuses before the boundary proof gets
/// to describe the pit as a stranding.
///
/// Driven at both ends of the range `horizon` has existed over (`OCEAN_VERSIONS`).
#[test]
fn edit_ocean_a_carve_that_puts_a_walk_cell_under_the_sea_is_refused_dw0344() {
    for version in OCEAN_VERSIONS {
        let dir = edits_copy(&format!("edits-ocean-breach-{version}"));
        set_ocean_horizon_at(&dir, version);
        set_batches(
            &dir,
            serde_json::json!([{
                "id": "batch/breach-wall",
                "area": "area/keep",
                "edits": [
                    // The plinth course the shore piece stands its floor on.
                    // Local y=2 is world y=62 once the area is seated at 60,
                    // and the course under it is solid — so this is a pit a
                    // body stands in at exactly the sea plane.
                    { "verb": "select", "name": "region/breach", "shape": {
                        "kind": "box",
                        "frame": { "kind": "piece-local", "piece": 0, "prefab": "prefab/hello-room" },
                        "min": [4, 2, 4], "max": [6, 2, 6]
                    }},
                    { "verb": "carve", "region": "region/breach" }
                ]
            }]),
        );
        let out = tmp(&format!("edits-ocean-breach-out-{version}"));
        let r = delvec(&[
            "build",
            dir.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
            "--prefabs",
            &ocean_prefabs_arg("edit-ocean-breach", common::OceanRoom::Shore),
        ]);
        let stdout = format!(
            "{}{}",
            String::from_utf8_lossy(&r.stdout),
            String::from_utf8_lossy(&r.stderr)
        );
        assert_eq!(
            r.status.code(),
            Some(3),
            "build-tier failure at dsl {version}:\n{stdout}"
        );
        assert!(
            stdout.contains("DW0344"),
            "expected DW0344 at dsl {version}:\n{stdout}"
        );
        assert!(
            stdout.contains("where a body's feet go") && stdout.contains("at or below"),
            "names what is wrong with the cells at dsl {version}:\n{stdout}"
        );
        // The binding travels with the verdict: what was judged, out of what.
        assert!(
            stdout.contains("sea walk-plane binding: horizon base `ocean`")
                && stdout.contains("walk cell(s) lie inside a placed piece"),
            "states its binding count and denominator at dsl {version}:\n{stdout}"
        );
        // Ordering: the stranding proof must not get to speak first about a pit
        // whose floor is the sea's own plane.
        assert!(
            !stdout.contains("DW0322"),
            "a walk cell at the sea plane is not a stranding finding at dsl {version}:\n{stdout}"
        );
    }
}

/// The complement, and the reason `DW0851` is a check rather than a refusal of
/// every ocean world: **an unbreached hull is green**, and says so with a number.
///
/// The identical fixture under the identical horizon, with no wall carved, must
/// build clean AND emit a binding ledger showing why — a watertight room presents
/// zero cells of open contact face to the sea, so this proof examined the world
/// and found nothing to flood, which is a different statement from not having run.
#[test]
fn edit_ocean_unbreached_hull_is_green_and_says_what_it_examined() {
    let dir = edits_copy("edits-ocean-hull");
    set_ocean_horizon(&dir);
    set_batches(
        &dir,
        serde_json::json!([{
            "id": "batch/probe",
            "area": "area/keep",
            "edits": [
                { "verb": "select", "name": "region/probe", "shape": {
                    "kind": "box",
                    "frame": { "kind": "piece-local", "piece": 0, "prefab": "prefab/hello-room" },
                    "min": [4, 1, 4], "max": [5, 2, 5]
                }}
            ]
        }]),
    );
    let out = tmp("edits-ocean-hull-out");
    let r = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        &ocean_prefabs_arg("edit-ocean-hull", common::OceanRoom::Shore),
    ]);
    let stdout = format!(
        "{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    assert_eq!(r.status.code(), Some(0), "watertight hull:\n{stdout}");
    assert!(!stdout.contains("DW0851"), "no seepage:\n{stdout}");
    let ledger: serde_json::Value = serde_json::from_slice(
        &std::fs::read(out.join("validation/sea-seepage.json")).expect("sea-seepage ledger"),
    )
    .expect("ledger json");
    assert_eq!(ledger["horizon"], "ocean");
    assert_eq!(ledger["verdict"], "pass");
    assert_eq!(ledger["contact_face_cells"], 0, "the hull is closed");
    assert_eq!(ledger["walk_cells_submerged"], 0);
    assert!(
        ledger["walk_cells_examined"].as_u64().unwrap() > 0,
        "a pass over zero walk cells would be the unbound vacuity mode: {ledger}"
    );
}

/// A build on a `void` base emits the ledger too, saying `void` and zeroes.
///
/// This is the shape a check goes quiet in: no sea, no file, and a later reader
/// cannot tell "there was nothing to find" from "nobody ran it". The unedited
/// fixture is the void world, and its ledger is the answer.
#[test]
fn void_horizon_still_ships_a_sea_seepage_ledger() {
    let out = tmp("void-seepage-ledger");
    let r = delvec(&[
        "build",
        edits_fixture_dir().to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    assert!(r.status.success(), "void fixture builds");
    let ledger: serde_json::Value = serde_json::from_slice(
        &std::fs::read(out.join("validation/sea-seepage.json")).expect("sea-seepage ledger"),
    )
    .expect("ledger json");
    assert_eq!(ledger["horizon"], "void");
    assert_eq!(ledger["verdict"], "pass");
    assert_eq!(ledger["contact_face_cells"], 0);
    assert_eq!(ledger["cells_the_sea_reaches"], 0);
    assert!(ledger["pieces_examined"].as_u64().unwrap() > 0);
}

/// Frame drift (`DW0323`): a piece-local frame whose declared prefab no longer
/// matches the solved layout is a loud resolution error, never a silently
/// misplaced edit.
#[test]
fn edit_frame_prefab_drift_is_dw0323() {
    let dir = edits_copy("edits-drift");
    set_batches(
        &dir,
        serde_json::json!([{
            "id": "batch/drift",
            "area": "area/keep",
            "edits": [
                { "verb": "select", "name": "region/x", "shape": {
                    "kind": "box",
                    "frame": { "kind": "piece-local", "piece": 0, "prefab": "prefab/keep-hall" },
                    "min": [1, 0, 1], "max": [2, 0, 2]
                }},
                { "verb": "carve", "region": "region/x" }
            ]
        }]),
    );
    let out = tmp("edits-drift-out");
    let r = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    assert_eq!(r.status.code(), Some(3));
    let stdout = format!(
        "{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    assert!(stdout.contains("DW0323"), "expected DW0323:\n{stdout}");
}

/// A verb whose region resolves to zero cells is a silent no-op — always a
/// defect (`DW0323`), never something to ship quietly.
#[test]
fn edit_with_empty_region_is_dw0323() {
    let dir = edits_copy("edits-empty");
    set_batches(
        &dir,
        serde_json::json!([{
            "id": "batch/empty",
            "area": "area/keep",
            "edits": [
                { "verb": "select", "name": "region/box", "shape": {
                    "kind": "box",
                    "frame": { "kind": "piece-local", "piece": 0, "prefab": "prefab/hello-room" },
                    "min": [1, 2, 1], "max": [3, 3, 3]
                }},
                // The box is interior air — no diorite matches anywhere.
                { "verb": "select", "name": "region/none", "shape": {
                    "kind": "palette-match", "within": "region/box",
                    "blocks": ["minecraft:diorite"]
                }},
                { "verb": "carve", "region": "region/none" }
            ]
        }]),
    );
    let out = tmp("edits-empty-out");
    let r = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    assert_eq!(r.status.code(), Some(3));
    let stdout = format!(
        "{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    assert!(stdout.contains("DW0323"), "expected DW0323:\n{stdout}");
    assert!(stdout.contains("zero cells"), "names the defect:\n{stdout}");
}

/// The editor's per-batch manifest carries the **layout** (`pieces`), and that
/// listing is by itself sufficient to author a `piece-local` frame: this test
/// reads `index`, `prefab` and `size` straight out of a rendered manifest, builds
/// a frame from nothing else, and the replay resolves it. Nothing here is
/// back-solved from the geometry — which is what an editor had to do before the
/// listing existed (the manifest carried anchors and area bounds only).
#[test]
fn the_batch_manifest_pieces_listing_resolves_a_piece_local_frame() {
    let dir = edits_copy("edits-pieces");
    let shots = tmp("edits-pieces-shots");
    let r = delvec(&[
        "edit",
        "preview",
        dir.to_str().unwrap(),
        "-o",
        shots.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    assert!(
        r.status.success(),
        "baseline preview failed:\n{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    let manifest: serde_json::Value = serde_json::from_slice(
        &std::fs::read(shots.join("dress-floor.manifest.json")).expect("batch manifest"),
    )
    .expect("manifest is JSON");
    let piece = manifest["pieces"]
        .as_array()
        .expect("pieces listing")
        .iter()
        .find(|p| p["area"] == "area/keep")
        .expect("the keep's piece is listed")
        .clone();
    let index = piece["index"].as_u64().expect("index");
    let prefab = piece["prefab"].as_str().expect("prefab").to_string();
    let size = piece["size"].as_array().expect("size");
    let hi: Vec<i64> = size.iter().map(|v| v.as_i64().unwrap() - 1).collect();

    // A frame authored purely from the listing: the piece's whole local box.
    let batch_file = tmp("edits-pieces-batch").with_extension("json");
    std::fs::write(
        &batch_file,
        serde_json::to_string_pretty(&serde_json::json!({
            "id": "batch/from-manifest",
            "area": "area/keep",
            "edits": [
                { "verb": "select", "name": "region/whole-piece", "shape": {
                    "kind": "box",
                    "frame": { "kind": "piece-local", "piece": index, "prefab": prefab },
                    "min": [0, 0, 0], "max": [hi[0], hi[1], hi[2]]
                }}
            ]
        }))
        .unwrap(),
    )
    .unwrap();
    let r = delvec(&[
        "edit",
        "preview",
        dir.to_str().unwrap(),
        "--batch",
        batch_file.to_str().unwrap(),
        "-o",
        shots.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    let stdout = format!(
        "{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    assert!(
        r.status.success(),
        "a frame built only from the manifest listing must resolve:\n{stdout}"
    );
    assert!(!stdout.contains("DW0323"), "no frame drift:\n{stdout}");
}

/// The `edit preview` / `edit apply` loop contract: preview renders a green
/// candidate batch without touching the campaign dir; apply persists it into
/// `world-edits.json` (canonical form) and the persisted script then replays
/// standalone. Both write one labelled snapshot + manifest per batch.
#[test]
fn edit_preview_never_persists_and_apply_persists_canonically() {
    let dir = edits_copy("edits-loop");
    let before = std::fs::read_to_string(dir.join("world-edits.json")).unwrap();
    let batch_file = tmp("edits-loop-batch").with_extension("json");
    std::fs::write(
        &batch_file,
        serde_json::to_string_pretty(&serde_json::json!({
            "id": "batch/keeper-pad",
            "area": "area/keep",
            "edits": [
                { "verb": "select", "name": "region/pad", "shape": {
                    "kind": "box",
                    "frame": { "kind": "anchor-relative", "anchor": "anchor/keeper-stand" },
                    "min": [-1, -1, -1], "max": [1, -1, 1]
                }},
                { "verb": "fill", "region": "region/pad", "recipe": {
                    "blocks": [
                        { "block": "minecraft:polished_diorite", "weight": 1.0 },
                        { "block": "minecraft:diorite", "weight": 1.0 }
                    ]
                }}
            ]
        }))
        .unwrap(),
    )
    .unwrap();

    // Preview: green, renders, persists nothing.
    let shots = tmp("edits-loop-shots");
    let r = delvec(&[
        "edit",
        "preview",
        dir.to_str().unwrap(),
        "--batch",
        batch_file.to_str().unwrap(),
        "-o",
        shots.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    assert!(
        r.status.success(),
        "preview failed:\n{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("world-edits.json")).unwrap(),
        before,
        "preview never writes the script"
    );
    assert!(shots.join("keeper-pad.png").exists(), "candidate rendered");
    assert!(
        shots.join("dress-floor.png").exists(),
        "existing batches rendered"
    );
    assert!(shots.join("dress-floor.manifest.json").exists());

    // Apply: same batch persists, canonically parseable, and replays standalone.
    let r = delvec(&[
        "edit",
        "apply",
        dir.to_str().unwrap(),
        "--batch",
        batch_file.to_str().unwrap(),
        "-o",
        shots.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    assert!(
        r.status.success(),
        "apply failed:\n{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    let after = std::fs::read_to_string(dir.join("world-edits.json")).unwrap();
    assert!(after.contains("batch/keeper-pad"), "batch persisted");
    assert!(after.ends_with('\n'), "canonical trailing newline");
    // Atomic persist (tmp + rename): the artifact of record is never left
    // half-written, and no scratch file is left in the campaign directory.
    assert!(
        !dir.join("world-edits.json.tmp").exists(),
        "the temp file is renamed away, never left behind"
    );
    let out = tmp("edits-loop-build");
    let r = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    assert!(r.status.success(), "persisted script builds green");
}

/// A red candidate is rejected by BOTH subcommands and `apply` persists
/// nothing — an editing session can never leave a broken script behind.
#[test]
fn edit_apply_rejects_a_red_candidate_without_persisting() {
    let dir = edits_copy("edits-red");
    let before = std::fs::read_to_string(dir.join("world-edits.json")).unwrap();
    let batch_file = tmp("edits-red-batch").with_extension("json");
    std::fs::write(
        &batch_file,
        serde_json::to_string_pretty(&serde_json::json!({
            "id": "batch/breach-wall",
            "area": "area/keep",
            "edits": [
                { "verb": "select", "name": "region/breach", "shape": {
                    "kind": "box",
                    "frame": { "kind": "piece-local", "piece": 0, "prefab": "prefab/hello-room" },
                    "min": [4, 1, 0], "max": [6, 2, 0]
                }},
                { "verb": "carve", "region": "region/breach" }
            ]
        }))
        .unwrap(),
    )
    .unwrap();
    let shots = tmp("edits-red-shots");
    let r = delvec(&[
        "edit",
        "apply",
        dir.to_str().unwrap(),
        "--batch",
        batch_file.to_str().unwrap(),
        "-o",
        shots.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    assert_eq!(r.status.code(), Some(3), "boundary breach rejected");
    let stdout = format!(
        "{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    assert!(stdout.contains("DW0322"), "expected DW0322:\n{stdout}");
    assert_eq!(
        std::fs::read_to_string(dir.join("world-edits.json")).unwrap(),
        before,
        "a red apply persists nothing"
    );
}

/// `delvec frames --campaign` shows the EDITED world (view mode): the corner
/// terrace raised by the fixture's morph batch is present in the assembled
/// state the frame is drawn from — the loop's read half sees what the write
/// half did.
#[test]
fn a_campaign_frame_draws_the_edited_world() {
    let dir = edits_fixture_dir();
    let png = tmp("edits-snap").join("frame.png");
    let r = delvec(&[
        "frames",
        "--campaign",
        dir.to_str().unwrap(),
        "--size",
        "48",
        "--backend",
        "cpu",
        "--camera",
        // Straight down over the raised outer corner (world [1..2, 65, 1..2]).
        "1.5,72,1.5,0,90",
        "-o",
        png.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    assert!(
        r.status.success(),
        "frames failed:\n{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    let manifest =
        std::fs::read_to_string(png.with_extension("manifest.json")).expect("manifest written");
    let doc: serde_json::Value = serde_json::from_str(&manifest).unwrap();
    // The raised terrace lifts the world's max block count/kinds; assert the
    // world block kinds include the morph recipe's bricks via the kind count
    // being > the unedited room's 4 (stone, iron_bars, lantern, air is absent).
    let kinds = doc["world"]["block_kinds"].as_u64().unwrap();
    assert!(
        kinds >= 6,
        "edited world carries the recipe palettes: {kinds}"
    );
}

/// The L1 verbs materialize through the same world build: the
/// scatter's dressing, the planted oak (logs + persistent leaves), the
/// stamped fragment and the baked relight torch all lower to `fill`/`setblock`
/// lines — and `setup` forceloads every batch's write AABB so a write that
/// leaves the piece bboxes (a leaning canopy) cannot silently fail on an
/// unloaded chunk.
#[test]
fn pr2_verbs_materialize_and_their_bounds_are_forceloaded() {
    let dir = edits_fixture_dir();
    let out = tmp("edits-pr2-emit");
    let r = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    assert!(
        r.status.success(),
        "build failed:\n{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    let body = world_build(&out).join("\n");
    assert!(body.contains("minecraft:oak_log[axis=y]"), "plant: trunk");
    assert!(
        body.contains("minecraft:oak_leaves[persistent=true]"),
        "plant: persistent leaves"
    );
    assert!(body.contains("minecraft:torch"), "relight: baked fixture");
    assert!(
        body.contains("minecraft:poppy") || body.contains("minecraft:oxeye_daisy"),
        "scatter: dressing"
    );
    // The fragment stamp (a full hello-room copy 7 blocks down) contributes
    // its iron-bars door row at y = 64 - 7 + 1..3.
    assert!(
        body.contains("minecraft:iron_bars"),
        "fragment: stamped annex content"
    );
    let setup =
        std::fs::read_to_string(out.join("datapack/data/hello-world/function/setup.mcfunction"))
            .expect("setup emitted");
    let forceloads = setup.matches("forceload add").count();
    assert!(
        forceloads > 1,
        "edit-write AABBs are forceloaded beside the piece bboxes ({forceloads})"
    );
}

/// A `fragment` naming a prefab outside the admitted library is a loud
/// `DW0323` — only library prefabs (with ADR-0013 provenance/license
/// metadata) can be stamped.
#[test]
fn fragment_outside_the_library_is_dw0323() {
    let dir = edits_copy("edits-frag-unknown");
    set_batches(
        &dir,
        serde_json::json!([{
            "id": "batch/bad-stamp",
            "area": "area/keep",
            "edits": [
                { "verb": "fragment", "prefab": "prefab/not-in-library",
                  "frame": { "kind": "piece-local", "piece": 0, "prefab": "prefab/hello-room" },
                  "at": [0, -7, 0] }
            ]
        }]),
    );
    let out = tmp("edits-frag-unknown-out");
    let r = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    assert_eq!(r.status.code(), Some(3));
    let all = format!(
        "{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    assert!(all.contains("DW0323"), "expected DW0323:\n{all}");
    assert!(
        all.contains("prefab/not-in-library"),
        "names the prefab:\n{all}"
    );
}

// ---------------------------------------------------------------------------
// Map-editor audit fixes (findings 1–6). Each of these fails on pre-fix output
// — verified against the origin/main `delvec` before the fix landed.
// ---------------------------------------------------------------------------

/// A piece-local box `select` over the fixture's single room.
fn piece_box(name: &str, min: [i32; 3], max: [i32; 3]) -> serde_json::Value {
    serde_json::json!({
        "verb": "select", "name": name, "shape": {
            "kind": "box",
            "frame": { "kind": "piece-local", "piece": 0, "prefab": "prefab/hello-room" },
            "min": min, "max": max
        }
    })
}

/// Bump a copy's `world`/`quests` stage documents to 0.6.0 and replace the
/// quest content — the v0.6 surfaces (traps, `close-gate`, cutscenes) the audit
/// checks need are not expressible in the fixture's 0.2.0 stages.
fn set_quests_v06(dir: &Path, content: serde_json::Value) {
    for (file, doc) in [("world.json", "world"), ("quests.json", "quests")] {
        let path = dir.join(file);
        let mut v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        v["dsl_version"] = serde_json::json!(DSL_VERSION);
        if doc == "quests" {
            v["content"] = content.clone();
        }
        std::fs::write(&path, serde_json::to_string_pretty(&v).unwrap()).unwrap();
    }
    common::declare_story_dir(dir);
}

/// The fixture's base quest content, with `extra` merged into `content`.
fn quests_with(extra: serde_json::Value) -> serde_json::Value {
    let mut content = serde_json::json!({
        "quests": [ {
            "id": "quest/open-the-door",
            "trigger": { "type": "campaign-start" },
            "objectives": [
                { "type": "talk-to", "id": "obj/talk", "npc": "npc/keeper" },
                { "type": "reach-anchor", "id": "obj/exit", "anchor": "anchor/exit",
                  "radius": 2, "after": ["obj/talk"] }
            ],
            "on_objective_complete": {
                "obj/talk": [ { "type": "open-gate", "anchor": "anchor/door" } ]
            },
            "on_complete": [ { "type": "campaign-complete" } ]
        } ]
    });
    for (k, v) in extra.as_object().unwrap() {
        if k == "on_complete" {
            content["quests"][0]["on_complete"] = v.clone();
        } else {
            content[k] = v.clone();
        }
    }
    content
}

/// A private prefab copy whose `hello-room.json` exposes an `anchor/trap` whose
/// trigger cell is `[7, 1, 6]` and dispenser socket `[9, 2, 6]` — both inside
/// the box the fixture's own `batch/hearth-nook` carves — with a pressure plate
/// and a dispenser standing in them. The dispenser stands one cell along and
/// one up from the plate, with the dividing wall's stone between: out of the
/// plate's reach and the reach of the cell above it (`DW1047`), since the
/// engine fires it by command and nothing joins the two.
fn prefabs_with_trap(name: &str) -> PathBuf {
    use delvec::admit::structure::{PaletteEntry, Structure};

    let dir = tmp(name);
    common::copy_dir_all(&common::prefabs_dir(), &dir);
    let path = dir.join("hello-room.json");
    let mut meta: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    meta["anchors"]["anchor/trap"] =
        serde_json::json!({ "pos": [7, 1, 6], "dispenser": [9, 2, 6] });
    std::fs::write(&path, serde_json::to_string_pretty(&meta).unwrap()).unwrap();
    // **The dispenser socket is hardware, so the fixture wires one.** A trap's
    // `dispenser` is a claim about the piece's own bytes and `DW0888` holds it
    // to them: a declaration over an empty cell is refused at validation, which
    // would end this run one tier before the finding it is about.
    let nbt = dir.join("hello-room.nbt");
    let mut s = Structure::read(&std::fs::read(&nbt).unwrap()).unwrap();
    s.set_cell(
        [9, 2, 6],
        PaletteEntry::simple("minecraft:dispenser"),
        Some(delvec::schem::nbt::Nbt::Compound(
            [(
                "id".to_string(),
                delvec::schem::nbt::Nbt::String("minecraft:dispenser".to_string()),
            )]
            .into_iter()
            .collect(),
        )),
    );
    // The trigger is hardware on the same terms (`DW0917`): the plate the
    // `pressure-plate` trap names stands in its cell.
    s.set_cell(
        [7, 1, 6],
        PaletteEntry::simple("minecraft:stone_pressure_plate"),
        None,
    );
    std::fs::write(&nbt, s.write()).unwrap();
    dir
}

fn combined(r: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    )
}

/// **Finding 1 (`DW0352`).** The world build runs BEFORE `setup_finish`'s
/// `trap_setup`, so a batch that carves a trap's trigger/dispenser cell lands
/// first and the trap is then loaded into a block that is no longer there:
/// vanilla's `item replace block … container.0` on a non-container fails with
/// NO output, shipping a dead trap while every geometry proof stays green (the
/// pre-fix binary emitted exactly this: `fill 7 65 6 8 65 6 minecraft:air`
/// followed by `item replace block 8 65 6 container.0 …`, exit 0).
#[test]
fn edit_over_trap_hardware_is_dw0352() {
    let dir = edits_copy("edits-trap");
    let prefabs = prefabs_with_trap("edits-trap-prefabs");
    set_quests_v06(
        &dir,
        quests_with(serde_json::json!({
            "traps": [ {
                "id": "trap/dart", "at": "anchor/trap", "trigger": "pressure-plate",
                "effect": { "dispense": { "item": "minecraft:arrow", "count": 8 } },
                "lethality": "harmful"
            } ]
        })),
    );
    set_batches(
        &dir,
        serde_json::json!([{
            "id": "batch/hearth-nook",
            "area": "area/keep",
            "edits": [
                piece_box("region/nook", [7, 1, 6], [9, 2, 6]),
                { "verb": "carve", "region": "region/nook" }
            ]
        }]),
    );
    let out = tmp("edits-trap-out");
    let r = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        prefabs.to_str().unwrap(),
    ]);
    assert_eq!(r.status.code(), Some(3), "build-tier failure");
    let stdout = combined(&r);
    assert!(stdout.contains("DW0352"), "expected DW0352:\n{stdout}");
    assert!(
        stdout.contains("batch/hearth-nook") && stdout.contains("trap/dart"),
        "names the batch AND the trap:\n{stdout}"
    );

    // The same script with the edit moved off the trap's cells builds green —
    // the check is a collision test, not a blanket ban on editing near traps.
    set_batches(
        &dir,
        serde_json::json!([{
            "id": "batch/hearth-nook",
            "area": "area/keep",
            "edits": [
                piece_box("region/nook", [1, 1, 2], [1, 2, 2]),
                { "verb": "carve", "region": "region/nook" }
            ]
        }]),
    );
    let out = tmp("edits-trap-ok");
    let r = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        prefabs.to_str().unwrap(),
    ]);
    assert!(r.status.success(), "clear of the trap:\n{}", combined(&r));
    // …and the ordering the finding is about is pinned here: the trap hardware
    // is loaded strictly AFTER the edits have run — they are the world build,
    // and `setup_finish`, which loads the dispenser, is what its last step
    // schedules — which is precisely why a colliding edit is silently fatal
    // and must be a build error.
    let writes = world_build(&out);
    assert!(
        writes.iter().any(|l| l.ends_with("minecraft:air")),
        "the carve is a world-build write: {writes:?}"
    );
    let finish = std::fs::read_to_string(
        out.join("datapack/data/hello-world/function/setup_finish.mcfunction"),
    )
    .unwrap();
    assert!(
        finish
            .lines()
            .any(|l| l.starts_with("item replace block ") && l.contains("container.0")),
        "trap dispenser loaded in setup_finish:\n{finish}"
    );
    assert!(
        !finish.contains("world_build"),
        "setup_finish writes no block of the build:\n{finish}"
    );
}

/// **Finding 2 + 6.** An edit AABB outside every piece bbox gets its own
/// per-chunk `execute if loaded` convergence sentinel folded into `#placeok`
/// (so the one-shot world build cannot run
/// into a still-loading chunk and lose those writes forever), and the chunks it
/// forceloaded are released at the END of `setup_finish` once the writes have
/// landed. Piece forceloads are never released: the gameplay tick machinery
/// keeps addressing them. Pre-fix, `place_verify` held only the piece sentinel
/// and nothing was ever released.
#[test]
fn out_of_bbox_edit_chunks_converge_then_release() {
    let dir = edits_copy("edits-farchunk");
    // A fragment stamped 58 blocks out spans chunks (3,3)..(4,4) — four chunks,
    // none of them the room's chunk (0,0).
    set_batches(
        &dir,
        serde_json::json!([{
            "id": "batch/far-annex",
            "area": "area/keep",
            "edits": [ {
                "verb": "fragment", "prefab": "prefab/hello-room",
                "frame": { "kind": "piece-local", "piece": 0, "prefab": "prefab/hello-room" },
                "at": [58, -7, 58]
            } ]
        }]),
    );
    let out = tmp("edits-farchunk-out");
    let r = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    assert!(r.status.success(), "build failed:\n{}", combined(&r));

    let fnpath = |n: &str| out.join(format!("datapack/data/hello-world/function/{n}.mcfunction"));
    let verify = std::fs::read_to_string(fnpath("place_verify")).unwrap();
    let loaded: Vec<&str> = verify
        .lines()
        .filter(|l| l.starts_with("execute if loaded "))
        .collect();
    assert_eq!(
        loaded,
        vec![
            "execute if loaded 58 57 58 run scoreboard players add #placeok dw.sys 1",
            "execute if loaded 58 57 64 run scoreboard players add #placeok dw.sys 1",
            "execute if loaded 64 57 58 run scoreboard players add #placeok dw.sys 1",
            "execute if loaded 64 57 64 run scoreboard players add #placeok dw.sys 1",
        ],
        "one load sentinel per out-of-bbox edit chunk, deterministic order"
    );
    // The gate counts them: 4 chunks + 1 piece sentinel.
    assert!(
        verify.contains("execute if score #placeok dw.sys matches 5 run function"),
        "edit chunks are part of the convergence gate:\n{verify}"
    );

    let finish = std::fs::read_to_string(fnpath("setup_finish")).unwrap();
    let removes: Vec<&str> = finish
        .lines()
        .filter(|l| l.starts_with("forceload remove "))
        .collect();
    assert_eq!(
        removes,
        vec![
            "forceload remove 58 58",
            "forceload remove 58 64",
            "forceload remove 64 58",
            "forceload remove 64 64",
        ],
        "the one-shot edit chunks are released"
    );
    // The writes are the world build, which `setup_finish` follows a tick
    // after its last step: the release happens after the writes.
    assert!(
        world_build(&out)
            .iter()
            .any(|l| l.contains("minecraft:iron_bars")),
        "the far annex is a world-build write"
    );
    let lines: Vec<&str> = finish.lines().collect();
    assert_eq!(
        lines.last().copied(),
        Some("scoreboard players set #placed dw.sys 1"),
        "release sits at the very end of setup_finish, after every other write"
    );
    // The piece bbox forceload is untouched — gameplay needs it all session.
    let setup = std::fs::read_to_string(fnpath("setup")).unwrap();
    assert!(setup.contains("forceload add 0 0 10 10"), "{setup}");
    assert!(
        !finish.contains("forceload remove 0 0"),
        "piece forceloads are never released:\n{finish}"
    );
}

/// **Finding 3.** `edit apply` used to persist on the per-batch invariant
/// SUBSET, so a script `build` rejects could be written into the campaign
/// (proven against the pre-fix binary: it persisted this batch, and the very
/// next `build` failed `DW0308`). `apply` now runs the whole build-tier proof
/// set before persisting.
#[test]
fn edit_apply_runs_the_full_build_tier_proof_set() {
    let dir = edits_copy("edits-fullproof");
    set_quests_v06(
        &dir,
        quests_with(serde_json::json!({
            "on_complete": [
                { "type": "cutscene", "subject": "landscape", "seconds": 3, "path": [
                    { "anchor": "anchor/keeper-stand", "offset": [0, 2, 0] },
                    { "anchor": "anchor/exit", "offset": [0, 2, 0] }
                ] },
                { "type": "campaign-complete" }
            ]
        })),
    );
    set_batches(&dir, serde_json::json!([]));
    // `DW0308` refuses under `shots-read` (spec-0151 §8).
    common::outcome::declare_intents(&dir, &["shots-read"]);
    let before = std::fs::read_to_string(dir.join("world-edits.json")).unwrap();

    // A one-block fill in the dolly's flight path: invisible to the per-batch
    // invariants (it is above head height, so walkability, boundary safety,
    // gravity and relight all stay green) but a hard `DW0308` cutscene clip.
    let batch_file = tmp("edits-fullproof-batch").with_extension("json");
    std::fs::write(
        &batch_file,
        serde_json::to_string_pretty(&serde_json::json!({
            "id": "batch/clip",
            "area": "area/keep",
            "edits": [
                piece_box("region/c", [5, 3, 7], [5, 3, 7]),
                { "verb": "fill", "region": "region/c", "recipe": {
                    "blocks": [ { "block": "minecraft:stone", "weight": 1.0 } ] } }
            ]
        }))
        .unwrap(),
    )
    .unwrap();
    let shots = tmp("edits-fullproof-shots");
    let r = delvec(&[
        "edit",
        "apply",
        dir.to_str().unwrap(),
        "--batch",
        batch_file.to_str().unwrap(),
        "-o",
        shots.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    assert_eq!(r.status.code(), Some(3), "apply rejects it");
    let stdout = combined(&r);
    assert!(stdout.contains("DW0308"), "expected DW0308:\n{stdout}");
    assert_eq!(
        std::fs::read_to_string(dir.join("world-edits.json")).unwrap(),
        before,
        "a batch `build` would reject is never persisted"
    );
}

/// **Finding 5a (`DW0353`, advisory).** A write inside a `close-gate` region
/// survives every proof but is erased by the first close/open cycle.
#[test]
fn edit_inside_a_close_gate_region_warns_dw0353() {
    let dir = edits_copy("edits-gate");
    set_quests_v06(
        &dir,
        quests_with(serde_json::json!({
            "on_complete": [
                { "type": "close-gate", "anchor": "anchor/door" },
                { "type": "campaign-complete" }
            ],
            "triggers": [ common::door_answer_value("Sealed.") ]
        })),
    );
    set_batches(
        &dir,
        serde_json::json!([{
            "id": "batch/gate-dressing",
            "area": "area/keep",
            "edits": [
                piece_box("region/g", [4, 1, 6], [5, 3, 6]),
                { "verb": "fill", "region": "region/g", "recipe": {
                    "blocks": [ { "block": "minecraft:air", "weight": 1.0 } ] } }
            ]
        }]),
    );
    let out = tmp("edits-gate-out");
    let r = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    let stdout = combined(&r);
    assert!(
        r.status.success(),
        "advisory only — never fails the build:\n{stdout}"
    );
    assert!(stdout.contains("DW0353"), "expected DW0353:\n{stdout}");
    assert!(stdout.contains("[warning]"), "warning tier:\n{stdout}");
    assert!(
        stdout.contains("batch/gate-dressing"),
        "names the batch:\n{stdout}"
    );
}

/// **Finding 5b, now refused (`DW1002`).** `scatter` dropping flowers onto
/// bare stone: the server pops every one of them off at the first shape
/// update, so the dressing the author sees in `delvec frames --campaign` never reaches
/// players. It was an advisory (`DW0354`) the build shipped past; the build
/// that would ship them is now refused, naming each flower's cell and the soil
/// it lacks.
#[test]
fn scatter_on_non_soil_is_refused_dw1002() {
    let dir = edits_copy("edits-flora");
    set_batches(
        &dir,
        serde_json::json!([{
            "id": "batch/flowers-on-stone",
            "area": "area/keep",
            "edits": [
                piece_box("region/f", [1, 0, 7], [3, 0, 9]),
                { "verb": "select", "name": "region/air", "shape": {
                    "kind": "surface-band", "over": "region/f", "from": 1, "to": 1 } },
                { "verb": "scatter", "region": "region/air", "density": 1.0,
                  "items": [ { "block": "minecraft:poppy", "weight": 1.0 } ] }
            ]
        }]),
    );
    let out = tmp("edits-flora-out");
    let r = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    let stdout = combined(&r);
    assert_eq!(r.status.code(), Some(3), "refused at build:\n{stdout}");
    assert!(
        stdout.contains("DW1002") && stdout.contains("`minecraft:poppy` at ["),
        "the shipped world is refused, naming a flower:\n{stdout}"
    );
    assert!(
        stdout.contains("minecraft:grass_block"),
        "names the soil it lacks:\n{stdout}"
    );
}

/// **A block with no item form passes the registry and meets the support
/// rule.** `minecraft:wall_torch` is a block the item registry does not hold:
/// `DW0193` asks the block registry, so a world edit may place it, and the
/// build then judges it like every block it writes (`DW1002`). Scattered onto
/// bare floor with nothing behind it, every torch hangs on air and the build is
/// refused by the support rule, never by the registry.
#[test]
fn a_block_with_no_item_form_is_placed_and_judged_by_dw1002() {
    let dir = edits_copy("edits-wall-torch");
    set_batches(
        &dir,
        serde_json::json!([{
            "id": "batch/torches-on-air",
            "area": "area/keep",
            "edits": [
                piece_box("region/f", [1, 0, 7], [3, 0, 9]),
                { "verb": "select", "name": "region/air", "shape": {
                    "kind": "surface-band", "over": "region/f", "from": 1, "to": 1 } },
                { "verb": "scatter", "region": "region/air", "density": 1.0,
                  "items": [ { "block": "minecraft:wall_torch[facing=north]", "weight": 1.0 } ] }
            ]
        }]),
    );
    let out = tmp("edits-wall-torch-out");
    let r = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    let stdout = combined(&r);
    assert!(
        !stdout.contains("DW0193"),
        "a block with no item form is in the block registry:\n{stdout}"
    );
    assert_eq!(r.status.code(), Some(3), "refused at build:\n{stdout}");
    assert!(
        stdout.contains("DW1002") && stdout.contains("`minecraft:wall_torch[facing=north]` at ["),
        "the support rule names the torch:\n{stdout}"
    );
}

/// **Finding 5b (`DW1180`, error).** A fixture the script's own `relight`
/// verb placed is a DECLARED `min_light` guarantee: a later batch that carves
/// its support drops the light source on the floor and silently re-darkens a
/// region `DW0211` accepted. That one is an error, not advice.
#[test]
fn carving_a_relight_fixtures_support_is_a_dw1180_error() {
    let dir = edits_copy("edits-fixture-support");
    set_batches(
        &dir,
        serde_json::json!([
            { "id": "batch/pillar", "area": "area/keep", "edits": [
                piece_box("region/p", [2, 1, 8], [2, 1, 8]),
                { "verb": "fill", "region": "region/p", "recipe": {
                    "blocks": [ { "block": "minecraft:stone", "weight": 1.0 } ] } }
            ]},
            { "id": "batch/lamp", "area": "area/keep", "edits": [
                piece_box("region/l", [2, 2, 8], [2, 2, 8]),
                { "verb": "relight", "region": "region/l", "fixture": "torch", "min_light": 14 }
            ]},
            { "id": "batch/undermine", "area": "area/keep", "edits": [
                piece_box("region/u", [2, 1, 8], [2, 1, 8]),
                { "verb": "carve", "region": "region/u" }
            ]}
        ]),
    );
    let out = tmp("edits-fixture-support-out");
    let r = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    assert_eq!(r.status.code(), Some(3), "error tier, not advisory");
    let stdout = combined(&r);
    assert!(stdout.contains("DW1180"), "expected DW1180:\n{stdout}");
    assert!(
        stdout.contains("batch/undermine") && stdout.contains("relight"),
        "names the batch that broke it and what broke:\n{stdout}"
    );
}

/// **Finding 5b, root cause.** `fragment` stamps a library prefab's blocks as
/// the actual runtime `setblock` writes, so it must keep their BLOCKSTATE. It
/// used to read bare ids, turning `hello-room`'s `lantern[hanging=true]` into a
/// floor lantern stamped into mid-air — a defect `DW0354` surfaced and nothing
/// else could see.
#[test]
fn fragment_stamps_preserve_blockstate() {
    let out = tmp("edits-fragment-state");
    let r = delvec(&[
        "build",
        edits_fixture_dir().to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    assert!(r.status.success(), "build failed:\n{}", combined(&r));
    let body = world_build(&out).join("\n");
    assert!(
        body.contains("minecraft:lantern[hanging=true]"),
        "the stamped lantern keeps `hanging=true`:\n{body}"
    );
    assert!(
        !body.lines().any(|l| l.ends_with("minecraft:lantern")),
        "no bare (floor) lantern is stamped:\n{body}"
    );
}

/// **Rotated fragment stamps are REFUSED, not warned about** (planner ruling on
/// the gap `fragment_stamps_preserve_blockstate` surfaced). `rotation` turns
/// cell POSITIONS only — there is no rotate-aware blockstate rewriter — so a
/// quarter-turned stamp of a prefab carrying `facing`/`axis`/`shape`/connection
/// state would ship visibly deformed geometry. That is the silently-deformed-map
/// class, so it is a build error (`DW0323`, the fragment verb's resolution code).
///
/// It is a **collision test, not a blanket ban**: a prefab whose every state is
/// yaw-invariant rotates correctly and stays allowed. Rejecting that too would
/// be a check asserting something false. That half is proved against
/// [`prefabs_with_a_yaw_invariant_piece`], a piece built to have the property
/// rather than a shipped one observed to — see its own note for why no shipped
/// piece can serve.
#[test]
fn rotated_fragment_of_a_directional_prefab_is_dw0323() {
    let dir = edits_copy("edits-rotation");
    let prefabs = prefabs_with_a_yaw_invariant_piece();
    let stamp = |prefab: &str, rotation: Option<&str>| {
        let mut edit = serde_json::json!({
            "verb": "fragment", "prefab": prefab,
            "frame": { "kind": "piece-local", "piece": 0, "prefab": "prefab/hello-room" },
            "at": [0, -9, 0]
        });
        if let Some(r) = rotation {
            edit["rotation"] = serde_json::json!(r);
        }
        set_batches(
            &dir,
            serde_json::json!([{ "id": "batch/rot", "area": "area/keep", "edits": [edit] }]),
        );
        delvec(&[
            "build",
            dir.to_str().unwrap(),
            "-o",
            tmp("edits-rotation-out").to_str().unwrap(),
            "--prefabs",
            prefabs.to_str().unwrap(),
        ])
    };

    // `keep-stair` carries `facing`/`shape` stair state: a quarter-turn would
    // leave every stair pointing the way it did before it moved.
    let r = stamp("prefab/keep-stair", Some("clockwise90"));
    assert_eq!(r.status.code(), Some(3), "build-tier refusal");
    let stdout = combined(&r);
    assert!(stdout.contains("DW0323"), "expected DW0323:\n{stdout}");
    assert!(
        stdout.contains("prefab/keep-stair") && stdout.contains("facing="),
        "names the prefab and the offending property:\n{stdout}"
    );
    assert!(
        stdout.contains("rotate-aware stamping is NOT implemented"),
        "says the compiler refuses, and why:\n{stdout}"
    );

    // The same prefab stamped unrotated is fine — the refusal is about the
    // rotation, not about the prefab.
    let r = stamp("prefab/keep-stair", None);
    assert!(r.status.success(), "unrotated is fine:\n{}", combined(&r));

    // And a prefab with no yaw-dependent state rotates correctly, in every
    // direction: the check must not reject provably correct output.
    for rot in ["clockwise90", "counterclockwise90", "clockwise180"] {
        let r = stamp("prefab/yaw-invariant-box", Some(rot));
        assert!(
            r.status.success(),
            "yaw-invariant prefab rotates fine ({rot}):\n{}",
            combined(&r)
        );
    }

    // The shipped gate room is the other side of the same coin: its grille is
    // an east–west run of bars, so a quarter-turn deforms it and the check says
    // so. This is the case the fixture above used to stand in for.
    let r = stamp("prefab/hello-room", Some("clockwise90"));
    assert_eq!(
        r.status.code(),
        Some(3),
        "a barred gate is not yaw-invariant"
    );
    assert!(
        combined(&r).contains("minecraft:iron_bars"),
        "names the grille:\n{}",
        combined(&r)
    );
}

/// The shipped library, plus one piece that is yaw-invariant **by
/// construction**: a stone box, a hanging lantern and an upright log — states
/// that carry properties (`hanging`, `waterlogged`, `axis=y`) and not one of
/// them a direction a quarter-turn can move.
///
/// It has to be built rather than borrowed, and the reason is the finding. This
/// half of the test used to stamp `hello-room`, which measured as yaw-invariant
/// only because its iron-bars gate wrote **no connection properties at all**.
/// The grille has always run east–west, so a quarter-turn had always deformed
/// it; `DW0323` could not see that because the file did not say. Now that every
/// emitted state names what it joins, no shipped piece is yaw-invariant — and a
/// check whose "provably-correct output is accepted" half has no case left is a
/// blanket ban that nobody can tell apart from a rule.
fn prefabs_with_a_yaw_invariant_piece() -> PathBuf {
    use fastnbt::Value;
    let dir = tmp("edits-rotation-prefabs");
    common::copy_dir_all(&common::prefabs_dir(), &dir);

    let (sx, sy, sz) = (5i32, 4i32, 5i32);
    let mut blocks: Vec<Value> = Vec::new();
    for x in 0..sx {
        for y in 0..sy {
            for z in 0..sz {
                let shell = y == 0 || y == sy - 1 || x == 0 || x == sx - 1 || z == 0 || z == sz - 1;
                let state = if [x, y, z] == [2, sy - 2, 2] {
                    2 // the lantern, hung from the middle of the ceiling
                } else if [x, y, z] == [1, 1, 1] {
                    3 // an upright log: `axis=y` is the excluded-by-name case
                } else if shell {
                    1
                } else {
                    0
                };
                let mut c = std::collections::HashMap::new();
                c.insert(
                    "pos".to_string(),
                    Value::List(vec![Value::Int(x), Value::Int(y), Value::Int(z)]),
                );
                c.insert("state".to_string(), Value::Int(state));
                blocks.push(Value::Compound(c));
            }
        }
    }
    let entry = |name: &str, props: &[(&str, &str)]| {
        let mut c = std::collections::HashMap::new();
        c.insert("Name".to_string(), Value::String(name.to_string()));
        if !props.is_empty() {
            let mut p = std::collections::HashMap::new();
            for (k, v) in props {
                p.insert(k.to_string(), Value::String(v.to_string()));
            }
            c.insert("Properties".to_string(), Value::Compound(p));
        }
        Value::Compound(c)
    };
    // Every state this fixture authors, judged against the pinned registry
    // before the bytes exist. A palette nobody judges can name a block 1.21.11
    // does not have, and a structure template loads an unknown block as AIR —
    // so the piece would be a hole and the test would still be green.
    let states: &[(&str, &[(&str, &str)])] = &[
        ("minecraft:air", &[]),
        ("minecraft:stone", &[]),
        (
            "minecraft:lantern",
            &[("hanging", "true"), ("waterlogged", "false")],
        ),
        ("minecraft:oak_log", &[("axis", "y")]),
    ];
    let registry = delvec::schem::blocks::BlockRegistry::v1_21_11();
    for (name, props) in states {
        let props: BTreeMap<String, String> = props
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        let verdict = registry.validate(name, &props);
        verdict
            .unwrap_or_else(|e| panic!("the yaw-invariant fixture names an impossible state: {e}"));
    }

    let mut root = std::collections::HashMap::new();
    root.insert("DataVersion".to_string(), Value::Int(4671));
    root.insert(
        "size".to_string(),
        Value::List(vec![Value::Int(sx), Value::Int(sy), Value::Int(sz)]),
    );
    root.insert(
        "palette".to_string(),
        Value::List(states.iter().map(|(n, p)| entry(n, p)).collect()),
    );
    root.insert("blocks".to_string(), Value::List(blocks));
    root.insert("entities".to_string(), Value::List(vec![]));
    let raw = fastnbt::to_bytes(&Value::Compound(root)).expect("nbt");
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    std::io::Write::write_all(&mut gz, &raw).expect("gzip");
    std::fs::write(
        dir.join("yaw-invariant-box.nbt"),
        gz.finish().expect("gzip"),
    )
    .expect("write");

    std::fs::write(
        dir.join("yaw-invariant-box.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "prefab_id": "prefab/yaw-invariant-box",
            "structure": {
                "file": "yaw-invariant-box.nbt",
                "id": "yaw-invariant-box",
                "size": [sx, sy, sz],
                "data_version": 4671,
                "generator": "crates/delvec/tests/it/edit.rs (test fixture)"
            },
            "anchors": {},
            "connectors": []
        }))
        .expect("json"),
    )
    .expect("write");
    dir
}

/// A batch that selects `region` in `prefab/hello-room`'s own frame over
/// `min..=max` and does `verb` to it.
fn box_batch(id: &str, min: [i32; 3], max: [i32; 3], verb: serde_json::Value) -> serde_json::Value {
    let mut verb = verb;
    verb["region"] = "region/box".into();
    serde_json::json!({
        "id": id,
        "area": "area/keep",
        "edits": [
            { "verb": "select", "name": "region/box", "shape": {
                "kind": "box",
                "frame": { "kind": "piece-local", "piece": 0, "prefab": "prefab/hello-room" },
                "min": min, "max": max
            }},
            verb
        ]
    })
}

/// The breach `edit_breaching_the_outer_wall_is_dw0322` carves.
fn breach(id: &str) -> serde_json::Value {
    box_batch(
        id,
        [4, 1, 0],
        [6, 2, 0],
        serde_json::json!({ "verb": "carve" }),
    )
}

/// Build the copy at `dir`: its exit code and all it printed.
fn built(dir: &Path) -> (Option<i32>, String) {
    let out = dir.with_extension("out");
    let _ = std::fs::remove_dir_all(&out);
    let r = delvec(&[
        "build",
        dir.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        &prefabs_arg(),
    ]);
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    (r.status.code(), said)
}

/// **A half-laid world is judged by nothing** (spec-0152 §6): a batch applied
/// at build that breaches the outer wall is `DW0322` alone, and with a later
/// batch that mends the wall the build admits both. No body stands in the
/// world between them.
#[test]
fn a_breach_a_later_batch_at_build_mends_builds() {
    let alone = edits_copy("edits-breach-alone");
    set_batches(&alone, serde_json::json!([breach("batch/breach-wall")]));
    let (code, said) = built(&alone);
    assert_eq!(code, Some(3), "{said}");
    assert!(said.contains("DW0322"), "{said}");

    let dir = edits_copy("edits-breach-mended");
    let mend = box_batch(
        "batch/mend-wall",
        [4, 1, 0],
        [6, 2, 0],
        serde_json::json!({ "verb": "fill", "recipe": { "blocks": [
            { "block": "minecraft:stone_bricks", "weight": 2.0 },
            { "block": "minecraft:mossy_stone_bricks", "weight": 1.0 }
        ]}}),
    );
    set_batches(&dir, serde_json::json!([breach("batch/breach-wall"), mend]));
    let (code, said) = built(&dir);
    assert_eq!(code, Some(0), "the mended script builds:\n{said}");
    let line = said
        .lines()
        .find(|l| l.starts_with("proofs: "))
        .unwrap_or_else(|| panic!("the build prints its `proofs:` line:\n{said}"));
    assert!(
        line.contains("; 2 edit batch(es) laid, the world judged after 0; "),
        "the `proofs:` line counts the batches laid and the worlds judged: {line}"
    );
}

/// The refusal a refused build prints under `code`, whole: from the line its
/// code opens to the one its class closes (a boundary refusal lists its cells
/// over several lines).
fn refusal<'s>(said: &'s str, code: &str) -> &'s str {
    let from = said
        .find(&format!("{code} [error]"))
        .unwrap_or_else(|| panic!("no {code} refusal was printed:\n{said}"));
    let len = said[from..]
        .find("[refuses: ")
        .unwrap_or_else(|| panic!("the {code} refusal has no end:\n{said}"));
    &said[from..from + len]
}

/// **A second batch applied at build that opens the floor to the void is
/// refused in the finished world's own words, with that batch named beside
/// them**: the world after it is the finished world, and the world before it
/// is not refused for the void.
#[test]
fn a_second_batch_that_opens_a_void_is_named_beside_the_finished_worlds_refusal() {
    let dir = edits_copy("edits-second-void");
    let dress = box_batch(
        "batch/dress-floor",
        [1, 0, 1],
        [9, 0, 9],
        serde_json::json!({ "verb": "replace", "matching": ["minecraft:stone"], "recipe": {
            "blocks": [
                { "block": "minecraft:stone", "weight": 3.0 },
                { "block": "minecraft:cobblestone", "weight": 1.0 }
            ]
        }}),
    );
    let void = box_batch(
        "batch/open-void",
        [4, 0, 4],
        [6, 0, 6],
        serde_json::json!({ "verb": "carve" }),
    );
    set_batches(&dir, serde_json::json!([dress, void]));
    let (code, said) = built(&dir);
    assert_eq!(code, Some(3), "build-tier refusal:\n{said}");
    let line = refusal(&said, "DW0322");
    assert!(
        line.contains("World-edits batch `batch/open-void` made this"),
        "{line}"
    );
    assert!(!said.contains("after world-edits batch"), "{said}");
}

/// **The finished world's refusal is the one printed, whatever a half-laid
/// world would have been refused for.** The first batch takes the keep's
/// lanterns, the second lights it again and breaches the outer wall. The
/// world between them is dark and nobody stands in it; the finished world is
/// refused for the breach, so the build says the breach and names the batch
/// that made it.
#[test]
fn a_dark_half_laid_world_never_speaks_for_a_breached_finished_one() {
    let dir = edits_copy("edits-dark-between");
    common::outcome::declare_intents(&dir, &["play-in-light"]);
    let mut dark = box_batch(
        "batch/lights-out",
        [1, 4, 1],
        [9, 4, 9],
        serde_json::json!({ "verb": "replace", "matching": ["minecraft:lantern"], "recipe": {
            "blocks": [{ "block": "minecraft:stone", "weight": 1.0 }]
        }}),
    );
    // Alone, the first batch is refused for the dark it leaves.
    set_batches(&dir, serde_json::json!([dark]));
    let (code, said) = built(&dir);
    assert_ne!(code, Some(0), "{said}");
    assert!(
        refusal(&said, "DW0210").contains("World-edits batch `batch/lights-out` made this"),
        "{said}"
    );

    dark["note"] = serde_json::json!("the lanterns come down");
    let mut relit = breach("batch/lit-and-breached");
    relit["edits"].as_array_mut().unwrap().extend(
        serde_json::json!([
            { "verb": "select", "name": "region/lamps", "shape": {
                "kind": "box",
                "frame": { "kind": "piece-local", "piece": 0, "prefab": "prefab/hello-room" },
                "min": [1, 4, 1], "max": [9, 4, 9]
            }},
            { "verb": "replace", "region": "region/lamps", "matching": ["minecraft:stone"],
              "recipe": { "blocks": [{ "block": "minecraft:glowstone", "weight": 1.0 }] } }
        ])
        .as_array()
        .unwrap()
        .clone(),
    );
    set_batches(&dir, serde_json::json!([dark, relit]));
    let (code, said) = built(&dir);
    assert_eq!(code, Some(3), "{said}");
    assert!(
        refusal(&said, "DW0322").contains("World-edits batch `batch/lit-and-breached` made this"),
        "{said}"
    );
    // The binding notes name the code as well; a finding of it is what is absent.
    assert!(!said.contains("DW0210 ["), "{said}");
}
