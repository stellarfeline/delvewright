//! **A showcase camera placed by hand** (spec-0069): the harvest pass, the
//! record writer, and the build's proof that every camera in
//! `design/cameras.json` photographs the scene.
//!
//! Every test drives the real binary over real files: the loop this surface
//! serves is an agent running `delvec harvest`, `delvec place-camera` and
//! `delvec build` one after another, so the files between them are the thing
//! under test.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::common;

/// A scratch directory under the test binary's own target tmp.
fn tmp(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("hand-camera-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn delvec(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_delvec"))
        .args(args)
        .output()
        .expect("delvec runs")
}

fn log(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

fn json(path: &Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

/// One overlay layout, enough for the harvester.
fn layout(dir: &Path) -> PathBuf {
    let p = dir.join("layout.json");
    std::fs::write(
        &p,
        serde_json::to_vec_pretty(&serde_json::json!({
            "version": delvewright_dsl::DSL_VERSION,
            "campaign_id": "hello-world",
            "areas": [{"id": "area/keep", "prefab": "keep", "origin": [0, 64, 0], "size": [11, 6, 11]}],
            "objectives": [{"id": "obj/talk", "quest": "quest/open-the-door"}],
            "npcs": [],
            "anchors": [],
            "shots": []
        }))
        .unwrap(),
    )
    .unwrap();
    p
}

const NOTE: &str = "[08:57:05] [Server thread/INFO]: [Not Secure] [delve-creator] [DelveNote] pos=[5,65,2] area=area/keep quests=obj/talk:0 nearest_npc=none\n\
[08:57:09] [Server thread/INFO]: <delve-creator> the door sticks\n";
const SHOT: &str = "[08:58:00] [Server thread/INFO]: [Not Secure] [delve-creator] [DelveShot] shot=1 beat=1 ptr=/content/quests/0/on_complete/0 idx=0 seconds=5 look_at=5,67,4 path=5,67,8\n";
const CAMERA: &str = "[08:59:00] [Server thread/INFO]: [Not Secure] [delve-creator] [DelveCamera] slot=1 eye=5500,66620,2500 yaw=1130 pitch=1000 in=air\n\
[08:59:30] [Server thread/INFO]: [Not Secure] [delve-creator] [DelveCamera] slot=1 eye=5500,66620,3500 yaw=1130 pitch=1250 in=air\n";

/// **Criterion 4 — one harvest pass.** A log holding a note, a shot and camera
/// stamps yields all three reports from one run; two stamps on one slot keep
/// the last and count 2; a log with no camera stamp writes no camera report.
#[test]
fn one_harvest_pass_writes_every_report_the_log_carries() {
    let dir = tmp("harvest");
    let manifest = layout(&dir);
    let server_log = dir.join("server.log");
    std::fs::write(&server_log, format!("{NOTE}{SHOT}{CAMERA}")).unwrap();
    let (notes, shots, cams) = (
        dir.join("playtest-report.json"),
        dir.join("rehearsal-report.json"),
        dir.join("camera-report.json"),
    );
    let r = delvec(&[
        "harvest",
        server_log.to_str().unwrap(),
        manifest.to_str().unwrap(),
        "-o",
        notes.to_str().unwrap(),
        "--rehearsal-out",
        shots.to_str().unwrap(),
        "--camera-out",
        cams.to_str().unwrap(),
    ]);
    assert!(r.status.success(), "{}", log(&r));
    assert_eq!(json(&notes)["notes"].as_array().unwrap().len(), 1);
    assert_eq!(json(&shots)["shots"].as_array().unwrap().len(), 1);
    let report = json(&cams);
    assert_eq!(report["campaign_id"], "hello-world");
    let cameras = report["cameras"].as_array().unwrap();
    assert_eq!(cameras.len(), 1);
    assert_eq!(cameras[0]["stamps"], 2);
    assert_eq!(cameras[0]["eye"], serde_json::json!([5.5, 66.62, 3.5]));
    assert_eq!(cameras[0]["pitch"], 12.5);

    // A note-only session writes no camera report.
    let quiet = tmp("harvest-quiet");
    let quiet_log = quiet.join("server.log");
    std::fs::write(&quiet_log, format!("{NOTE}{SHOT}")).unwrap();
    let quiet_cams = quiet.join("camera-report.json");
    let r = delvec(&[
        "harvest",
        quiet_log.to_str().unwrap(),
        manifest.to_str().unwrap(),
        "-o",
        quiet.join("playtest-report.json").to_str().unwrap(),
        "--rehearsal-out",
        quiet.join("rehearsal-report.json").to_str().unwrap(),
        "--camera-out",
        quiet_cams.to_str().unwrap(),
    ]);
    assert!(r.status.success(), "{}", log(&r));
    assert!(
        !quiet_cams.exists(),
        "a log with no camera stamp writes no camera report"
    );
}

/// A campaign directory holding what `place-camera` reads: `design.json` rows.
fn design_rows(dir: &Path) {
    std::fs::write(
        dir.join("design.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "dsl_version": delvewright_dsl::DSL_VERSION,
            "campaign_id": "hello-world",
            "stage": "design",
            "content": {"references": [
                {"name": "concept/keep", "shows": "x", "time": "noon", "weather": "clear"}
            ]}
        }))
        .unwrap(),
    )
    .unwrap();
}

fn harvested_report(dir: &Path) -> PathBuf {
    let manifest = layout(dir);
    let server_log = dir.join("server.log");
    std::fs::write(&server_log, CAMERA).unwrap();
    let report = dir.join("camera-report.json");
    let r = delvec(&[
        "harvest",
        server_log.to_str().unwrap(),
        manifest.to_str().unwrap(),
        "-o",
        dir.join("playtest-report.json").to_str().unwrap(),
        "--camera-out",
        report.to_str().unwrap(),
    ]);
    assert!(r.status.success(), "{}", log(&r));
    report
}

/// **Criteria 5 and 7 — no conversion, and precedence.** A harvested pose is
/// written into the record exactly as stamped (the record speaks Minecraft's
/// rotation); an estimate written over the hand row is refused naming the row;
/// once the row is deleted the same write succeeds.
#[test]
fn a_hand_row_is_written_as_stamped_and_no_estimate_replaces_it() {
    let camp = tmp("place");
    design_rows(&camp);
    let report = harvested_report(&camp);
    let place = |extra: &[&str]| {
        let mut args = vec![
            "place-camera",
            camp.to_str().unwrap(),
            "--name",
            "keep-hero",
        ];
        args.extend_from_slice(extra);
        delvec(&args)
    };
    let hand = [
        "--report",
        report.to_str().unwrap(),
        "--slot",
        "1",
        "--fov",
        "62",
        "--answers",
        "concept/keep",
    ];
    let r = place(&hand);
    assert!(r.status.success(), "{}", log(&r));
    // The count the write moved (spec-0070 §5), printed where the creator is.
    assert!(
        log(&r).contains("answers: 1 of 1 approved image(s)"),
        "{}",
        log(&r)
    );
    let record = json(&camp.join("design/cameras.json"));
    let row = &record["cameras"][0];
    assert_eq!(row["source"], "hand");
    assert_eq!(row["pos"], serde_json::json!([5.5, 66.62, 3.5]));
    assert_eq!(
        (row["yaw"].as_f64(), row["pitch"].as_f64()),
        (Some(11.3), Some(12.5))
    );
    assert_eq!(row["fov"], 62.0);

    // The estimate the bracket would have handed over.
    let cands = camp.join("candidates.json");
    let mut estimate = record.clone();
    estimate["cameras"][0]["source"] = serde_json::json!("estimated");
    estimate["cameras"][0]["name"] = serde_json::json!("keep-hero.yaw+8");
    estimate["cameras"][0]["yaw"] = serde_json::json!(19.3);
    std::fs::write(&cands, serde_json::to_vec_pretty(&estimate).unwrap()).unwrap();
    let from_estimate = [
        "--candidates",
        cands.to_str().unwrap(),
        "--pick",
        "keep-hero.yaw+8",
    ];
    let r = place(&from_estimate);
    assert_eq!(r.status.code(), Some(2), "{}", log(&r));
    assert!(log(&r).contains("DW0721"), "{}", log(&r));
    assert!(
        log(&r).contains("`keep-hero` was placed by hand"),
        "{}",
        log(&r)
    );
    assert_eq!(
        json(&camp.join("design/cameras.json")),
        record,
        "a refusal writes nothing"
    );

    let r = place(&["--delete"]);
    assert!(r.status.success(), "{}", log(&r));
    assert!(!camp.join("design/cameras.json").exists());
    let r = place(&from_estimate);
    assert!(r.status.success(), "{}", log(&r));
    let row = &json(&camp.join("design/cameras.json"))["cameras"][0];
    assert_eq!(row["source"], "estimated");
    assert_eq!(row["yaw"], 19.3);

    // A slot nobody stamped, and a new hand row with no image to answer.
    let r = place(&[
        "--report",
        report.to_str().unwrap(),
        "--slot",
        "4",
        "--fov",
        "70",
    ]);
    assert_eq!(r.status.code(), Some(2), "{}", log(&r));
    assert!(log(&r).contains("slot 4"), "{}", log(&r));
    let r = delvec(&[
        "place-camera",
        camp.to_str().unwrap(),
        "--name",
        "cellar",
        "--report",
        report.to_str().unwrap(),
        "--slot",
        "1",
        "--fov",
        "70",
    ]);
    assert_eq!(r.status.code(), Some(2), "{}", log(&r));
    assert!(log(&r).contains("--answers"), "{}", log(&r));
    // `--fov` is asked, never assumed.
    let r = place(&["--report", report.to_str().unwrap(), "--slot", "1"]);
    assert!(!r.status.success(), "{}", log(&r));
}

// ---------------------------------------------------------------------------
// The build's proof (criterion 6) and byte identity (criterion 11)
// ---------------------------------------------------------------------------

fn camera_row(name: &str, source: &str, pos: [f64; 3], yaw: f64, pitch: f64) -> serde_json::Value {
    serde_json::json!({
        "answers": "concept/keep", "fov": 70.0, "height": 90,
        "name": name, "pitch": pitch, "pos": pos, "source": source, "spp": 16,
        "width": 160, "yaw": yaw
    })
}

/// A hello-world copy, with a camera record when one is given.
///
/// A record arrives with the design record it answers: `concept/keep`'s row and
/// the approved file under `design/concept/`. A record beside no `design.json`
/// at all is a state of its own (`DW0721`, spec-0070 §6) and is built
/// deliberately, by `hello_with_orphan_record`, rather than by every case here.
fn hello_with(tag: &str, cameras: Option<serde_json::Value>) -> PathBuf {
    let camp = hello_with_orphan_record(tag, cameras.clone());
    if cameras.is_some() {
        design_rows(&camp);
        std::fs::create_dir_all(camp.join("design/concept")).unwrap();
        std::fs::write(camp.join("design/concept/keep.png"), b"not read").unwrap();
    }
    camp
}

/// The same, and the design record is NOT written: the record answers rows that
/// are not there.
fn hello_with_orphan_record(tag: &str, cameras: Option<serde_json::Value>) -> PathBuf {
    let camp = tmp(&format!("camp-{tag}"));
    common::copy_dir_all(&common::hello_world_dir(), &camp);
    if let Some(cams) = cameras {
        std::fs::create_dir_all(camp.join("design")).unwrap();
        std::fs::write(
            camp.join("design/cameras.json"),
            serde_json::to_vec_pretty(&serde_json::json!({
                "campaign_id": "hello-world", "cameras": cams
            }))
            .unwrap(),
        )
        .unwrap();
    }
    camp
}

fn build(tag: &str, camp: &Path) -> (i32, String, PathBuf) {
    let out = tmp(&format!("out-{tag}"));
    let r = delvec(&[
        "build",
        camp.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--prefabs",
        common::prefabs_dir().to_str().unwrap(),
    ]);
    (r.status.code().unwrap_or(-1), log(&r), out)
}

/// The eye of hello-world's first player-POV shot: a point the build itself
/// proves clear, and the floor cell under the body standing there.
fn clear_eye_and_floor(tag: &str) -> ([f64; 3], [f64; 3], serde_json::Value) {
    let (code, out, dir) = build(tag, &hello_with(tag, None));
    assert_eq!(code, 0, "{out}");
    let plan = json(&dir.join("render-plan.json"));
    assert!(
        plan["camera_eye_proof"].get("showcase").is_none(),
        "a campaign with no camera record states no showcase count"
    );
    let pov = plan["shots"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["kind"] == "pov")
        .expect("hello-world has a walked POV")
        .clone();
    let pos: Vec<f64> = serde_json::from_value(pov["camera"]["pos"].clone()).unwrap();
    let stand: Vec<i32> = serde_json::from_value(pov["standing_cell"].clone()).unwrap();
    let floor = [
        f64::from(stand[0]) + 0.5,
        f64::from(stand[1]) - 0.5,
        f64::from(stand[2]) + 0.5,
    ];
    (pos.try_into().unwrap(), floor, plan)
}

#[test]
fn the_build_proves_every_showcase_camera_photographs_the_scene() {
    let (eye, floor, plain) = clear_eye_and_floor("plain-proof");

    // Green: a hand camera at a proven-clear eye looking into the keep.
    let camp = hello_with(
        "green",
        Some(serde_json::json!([camera_row(
            "hero", "hand", eye, 0.0, 10.0
        )])),
    );
    let (code, out, dir) = build("green", &camp);
    assert_eq!(code, 0, "{out}");
    let plan = json(&dir.join("render-plan.json"));
    assert_eq!(plan["camera_eye_proof"]["showcase"], 1);
    // Never pulled in: the record's camera is not a plan shot, so nothing moved
    // it and the plan's own cameras are the plain build's.
    assert_eq!(plan["shots"], plain["shots"]);
    assert_eq!(
        plan["camera_eye_proof"]["pulled_in"],
        plain["camera_eye_proof"]["pulled_in"]
    );

    // Red: the same row with its eye inside the floor, placed by hand — and the
    // estimate in the same cell reds identically, with its own remedy.
    for (source, remedy) in [
        ("hand", "fire `/trigger dw.cam` again"),
        ("estimated", "move the camera"),
    ] {
        let camp = hello_with(
            &format!("buried-{source}"),
            Some(serde_json::json!([camera_row(
                "hero", source, floor, 0.0, 10.0
            )])),
        );
        // A showcase eye in a block reports under `shots-read` (spec-0151
        // §7): declared, it refuses.
        common::outcome::declare_intents(&camp, &["shots-read"]);
        let (code, out, _) = build(&format!("buried-{source}"), &camp);
        assert_eq!(code, 3, "{source}: {out}");
        assert!(out.contains("DW0724"), "{source}: {out}");
        assert!(out.contains("showcase camera `hero`"), "{source}: {out}");
        assert!(out.contains(remedy), "{source}: {out}");
    }

    // Red: a clear eye above the keep, looking up at empty sky.
    let sky = [eye[0], 120.0, eye[2]];
    let camp = hello_with(
        "sky",
        Some(serde_json::json!([camera_row(
            "hero", "hand", sky, 0.0, -45.0
        )])),
    );
    let n = common::outcome::outcome_by_kind(
        &camp,
        &common::prefabs_dir(),
        "shots-read",
        "DW0724",
        &std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("outcome-dw0724"),
    );
    println!("DW0724 outcome: {n} player file(s) compared");
    common::outcome::declare_intents(&camp, &["shots-read"]);
    let (code, out, _) = build("sky", &camp);
    assert_eq!(code, 3, "{out}");
    assert!(
        out.contains("DW0724") && out.contains("framed extent"),
        "{out}"
    );

    // Red: a record that is not a record stops the build under its own code.
    let camp = hello_with("bad-record", Some(serde_json::json!([{"name": "hero"}])));
    let (code, out, _) = build("bad-record", &camp);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("DW0721"), "{out}");
}

// ---------------------------------------------------------------------------
// The camera side at the build (spec-0070 criterion 5)
// ---------------------------------------------------------------------------

/// **A camera answering no row is refused by the build**, under the record's own
/// code and with the record's own sentence — the rule `delvec cameras` has
/// always held and the build read past. Before placement: the tree a previous
/// build wrote into the same `-o` is byte-unchanged.
#[test]
fn a_camera_that_answers_no_row_is_refused_by_the_build() {
    let (eye, _, _) = clear_eye_and_floor("stray-plain");

    // A row nobody drew: the record names `concept/a-view-nobody-drew`, the
    // design record holds `concept/keep`.
    let mut row = camera_row("hero", "estimated", eye, 0.0, 10.0);
    row["answers"] = serde_json::json!("concept/a-view-nobody-drew");
    let camp = hello_with("stray", Some(serde_json::json!([row])));
    let (code, out, tree) = build("stray", &camp);
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("DW0721"), "{out}");
    assert!(
        out.contains("camera `hero` answers `concept/a-view-nobody-drew`")
            && out.contains("Rows: concept/keep"),
        "the refusal names the camera and lists the rows:\n{out}"
    );
    assert!(!tree.join("manifest.json").is_file(), "nothing was written");

    // And the same record beside no `design.json` at all: every camera answers a
    // row that does not exist, because there are no rows.
    let camp = hello_with_orphan_record(
        "stray-no-doc",
        Some(serde_json::json!([camera_row(
            "hero",
            "estimated",
            eye,
            0.0,
            10.0
        )])),
    );
    let (code, out, _) = build("stray-no-doc", &camp);
    assert_eq!(code, 3, "{out}");
    assert!(
        out.contains("DW0721") && out.contains("Rows: none"),
        "{out}"
    );

    // Green: the same camera answering the row that is there.
    let camp = hello_with(
        "stray-green",
        Some(serde_json::json!([camera_row(
            "hero",
            "estimated",
            eye,
            0.0,
            10.0
        )])),
    );
    let (code, out, tree) = build("stray-green", &camp);
    assert_eq!(code, 0, "{out}");
    assert_eq!(
        json(&tree.join("render-plan.json"))["camera_eye_proof"]["showcase"],
        1
    );
}

/// **The placing instruments are not refused** (spec-0070 criterion 3): on a
/// record that answers one of two approved images, `delvec validate` exits 0
/// and `delvec cameras` (quick) draws the one camera against the last built
/// tree and prints the count. The build of that same campaign is refused
/// (`DW0900`), and the tree it was refused over is unchanged.
#[test]
fn the_instruments_that_close_the_hole_run_on_the_record_with_a_hole_in_it() {
    let (eye, _, _) = clear_eye_and_floor("partial-plain");
    let camp = hello_with(
        "partial",
        Some(serde_json::json!([camera_row(
            "hero",
            "estimated",
            eye,
            0.0,
            10.0
        )])),
    );
    // A second approved picture, with no camera.
    std::fs::write(camp.join("design/concept/gate.png"), b"not read").unwrap();
    let mut doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(camp.join("design.json")).unwrap()).unwrap();
    doc["content"]["references"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({
            "name": "concept/gate", "shows": "the gate at its best",
            "time": "noon", "weather": "clear"
        }));
    std::fs::write(
        camp.join("design.json"),
        serde_json::to_vec_pretty(&doc).unwrap(),
    )
    .unwrap();

    // The last built tree: the same campaign before the second picture was
    // approved builds, and that tree is what a quick frame draws against.
    let built = tmp("partial-built");
    let r = delvec(&[
        "build",
        hello_with(
            "partial-built-src",
            Some(serde_json::json!([camera_row(
                "hero",
                "estimated",
                eye,
                0.0,
                10.0
            )])),
        )
        .to_str()
        .unwrap(),
        "-o",
        built.to_str().unwrap(),
        "--prefabs",
        common::prefabs_dir().to_str().unwrap(),
    ]);
    assert!(r.status.success(), "{}", log(&r));
    let before: Vec<u8> = std::fs::read(built.join("manifest.json")).unwrap();

    // Validation passes and states the count.
    let r = delvec(&[
        "validate",
        camp.to_str().unwrap(),
        "--prefabs",
        common::prefabs_dir().to_str().unwrap(),
    ]);
    assert_eq!(r.status.code(), Some(0), "{}", log(&r));
    assert!(
        log(&r).contains("showcase cameras: 1 in design/cameras.json answering 1 of 2"),
        "{}",
        log(&r)
    );

    // A quick frame (the default) draws the one camera and prints the count.
    let shots = tmp("partial-preview");
    let r = delvec(&[
        "cameras",
        built.to_str().unwrap(),
        "--campaign",
        camp.to_str().unwrap(),
        "-o",
        shots.to_str().unwrap(),
        "--prefabs",
        common::prefabs_dir().to_str().unwrap(),
    ]);
    assert_eq!(r.status.code(), Some(0), "{}", log(&r));
    assert!(
        log(&r).contains("previewed 1 camera frame(s)")
            && log(&r).contains("answers: 1 of 2 approved image(s)")
            && log(&r).contains("concept/gate"),
        "{}",
        log(&r)
    );

    // The build into that same tree is refused, and the tree is byte-unchanged.
    let r = delvec(&[
        "build",
        camp.to_str().unwrap(),
        "-o",
        built.to_str().unwrap(),
        "--prefabs",
        common::prefabs_dir().to_str().unwrap(),
    ]);
    assert_eq!(r.status.code(), Some(3), "{}", log(&r));
    assert!(log(&r).contains("DW0900"), "{}", log(&r));
    assert_eq!(
        std::fs::read(built.join("manifest.json")).unwrap(),
        before,
        "the refusal is before anything is written"
    );
}

/// **Criterion 11 — byte identity.** Two builds of a campaign with a hand row
/// write byte-identical `render-plan.json` and `manifest.json`, and `delvec
/// cameras` over each writes byte-identical scenes — and so do the weather
/// skies (spec-0079 criterion 4): the campaign is played in the rain, so the
/// hand row's sky is DERIVED rain (`noon+rain` from its row), and a second
/// camera STATES a thunder sky of its own (`dusk+thunder`).
#[test]
fn a_hand_row_builds_byte_identically() {
    let (eye, _, _) = clear_eye_and_floor("plain-twice");
    let mut stated = camera_row("stormy", "estimated", eye, 90.0, 10.0);
    stated["sky"] = serde_json::json!({"time": "dusk", "weather": "thunder"});
    let rows = serde_json::json!([camera_row("hero", "hand", eye, 0.0, 10.0), stated]);
    let mut outs = Vec::new();
    for run in ["a", "b"] {
        let camp = hello_with(&format!("twice-{run}"), Some(rows.clone()));
        // Played in the rain, and the picture drawn in it (`DW0890` holds the two
        // equal).
        common::patch_file(&camp.join("world.json"), |v| {
            v["content"]["weather"] = serde_json::json!("rain");
        });
        common::patch_file(&camp.join("design.json"), |v| {
            v["content"]["references"][0]["weather"] = serde_json::json!("rain");
        });
        let (code, out, dir) = build(&format!("twice-{run}"), &camp);
        assert_eq!(code, 0, "{out}");
        let scenes = tmp(&format!("scenes-{run}"));
        let r = delvec(&[
            "cameras",
            dir.to_str().unwrap(),
            "--campaign",
            camp.to_str().unwrap(),
            "-o",
            scenes.to_str().unwrap(),
            "--draft",
            "--backend",
            "cpu",
            "--prefabs",
            common::prefabs_dir().to_str().unwrap(),
        ]);
        assert!(r.status.success(), "{}", log(&r));
        let said = log(&r);
        assert!(
            said.contains("sky: hero noon+rain derived from concept/keep — rain sky at daytime 6000")
                && said.contains("sky: stormy dusk+thunder stated — thunder sky at daytime 12000")
                && said.contains("skies: 1 derived, 1 stated, over 2 camera(s); weathers emitted: {rain, thunder}"),
            "{said}"
        );
        let review = dir.join("validation/review-frames.json");
        outs.push((
            std::fs::read(dir.join("render-plan.json")).unwrap(),
            json(&dir.join("manifest.json")),
            std::fs::read(scenes.join("hello-world_camera_hero_draft.png")).unwrap(),
            std::fs::read(&review).unwrap(),
            std::fs::read(scenes.join("hello-world_camera_stormy_draft.png")).unwrap(),
            std::fs::read(scenes.join("worlds/at-load/region/r.0.0.mca")).unwrap(),
        ));
    }
    assert_eq!(outs[0].0, outs[1].0, "render-plan.json");
    assert_eq!(outs[0].2, outs[1].2, "the hand row's frame");
    assert_eq!(outs[0].4, outs[1].4, "the stated-thunder frame");
    assert_ne!(
        outs[0].2, outs[0].4,
        "a rain sky and a thunder sky at another hour draw different frames"
    );
    assert_eq!(outs[0].5, outs[1].5, "the written world");
    assert_eq!(outs[0].3, outs[1].3, "the review record");
    let inputs = &outs[0].1["inputs"];
    assert!(
        inputs.to_string().contains("design/cameras.json"),
        "the record is a hashed build input: {inputs}"
    );
}

/// **The record's field list in `compiler.md` is held to the reader's own
/// structs**, in both directions.
///
/// That paragraph is what a creator writing `design/cameras.json` by hand reads,
/// and it omitted the top-level `campaign_id` — which the reader requires, and
/// without which it refuses `DW0721`. Nothing caught it: `delvec schema` covers
/// the stage documents and this record is deliberately not one, `check-dw-codes`
/// binds codes rather than fields, and no gate in the tree held a prose field
/// list to a struct. This is that gate, and it lives here rather than in
/// `tools/ci/` because the fields come out of serde — asking Rust, not parsing
/// it.
#[test]
fn the_record_s_documented_fields_are_the_reader_s_fields() {
    use delvec::compiler::view::camera;

    // Serialised through the reader's own structs, so these keys are the
    // structs' and not this literal's.
    let sheet = camera::parse_sheet(
        br#"{"campaign_id":"c","cameras":[{"after":{"path":"branch/b","step":"obj/x"},
            "answers":"concept/a",
            "fov":70.0,"height":900,"name":"one","pitch":0.0,"pos":[0.5,70.0,0.5],
            "sky":{"time":"dusk","weather":"rain"},
            "source":"estimated","spp":300,"width":1600,"yaw":0.0,
            "stage":{"atmosphere":"minecraft:swamp","candle_flames":true,"clouds":1.0,"fog":true,
              "lamp_face":1.0,"hide":[{"entity":"minecraft:cat","pos":[0.0,0.0,0.0],"radius":1.0}],
              "assemblies":[{"clip":"c","facing":"west","pos":[0.0,0.0,0.0],"rig":"rig/r","tick":0.0}],
              "bodies":[{"aloft":true,"angry":true,"dying":1.0,"entity":"minecraft:mannequin",
                "head_yaw":1.0,"joints":{"head":[0.0,0.0,0.0]},"nbt":"{}","pitch":0.0,
                "pos":[0.0,0.0,0.0],"riding":true,"skin":"s","swing":0.5,"using":1.0,
                "walk":{"at":1.0,"width":1.0},"yaw":0.0}]}}]}"#,
    )
    .expect("the literal is a record");
    let value = serde_json::to_value(&sheet).unwrap();
    let mut fields: Vec<String> = value.as_object().unwrap().keys().cloned().collect();
    fields.extend(
        value["cameras"][0]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<Vec<String>>(),
    );
    for nested in ["sky", "after"] {
        fields.extend(
            value["cameras"][0][nested]
                .as_object()
                .unwrap()
                .keys()
                .cloned()
                .collect::<Vec<String>>(),
        );
    }
    fields.sort();
    fields.dedup();

    let md = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/reference/compiler.md"),
    )
    .expect("the reference page");
    let head = "At the top level, both";
    let tail = "Keys are alphabetical";
    let from = md.find(head).expect("the record's field paragraph");
    let to = md[from..].find(tail).expect("the paragraph's end") + from;
    let para = &md[from..to];

    // Forward: every field the reader has is named.
    let missing: Vec<&String> = fields
        .iter()
        .filter(|f| !para.contains(&format!("`{f}`")))
        .collect();
    assert!(
        missing.is_empty(),
        "`docs/reference/compiler.md` does not name {} of the record's {} field(s): {:?}. A \
         creator writing the record by hand reads that paragraph and nothing else.",
        missing.len(),
        fields.len(),
        missing
    );

    // Backward: every bare identifier it backticks is a field — except the two
    // values of `source`, which are named where the field is.
    const VALUES: &[&str] = &["estimated", "hand"];
    let mut named = 0usize;
    for token in para.split('`').skip(1).step_by(2) {
        if token.is_empty()
            || !token
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        {
            continue;
        }
        if VALUES.contains(&token) {
            continue;
        }
        assert!(
            fields.iter().any(|f| f == token),
            "`docs/reference/compiler.md` names `{token}` as a field of the camera record; the \
             reader has {fields:?}"
        );
        named += 1;
    }
    eprintln!(
        "camera record fields binding: {} field(s) on the reader's structs, {named} backticked \
         mention(s) in the documented paragraph",
        fields.len()
    );
    assert_eq!(fields.len(), 19, "the record's fields");
    assert!(named >= fields.len(), "every field named at least once");

    // The stage's own table names every field a stage has.
    let head = "**What a picture is staged with**";
    let from = md.find(head).expect("the stage's section");
    let to = md[from..]
        .find("**The moment a camera stands in**")
        .expect("the section's end")
        + from;
    let stage = &value["cameras"][0]["stage"];
    let mut fields: Vec<&String> = Vec::new();
    for v in [
        stage,
        &stage["hide"][0],
        &stage["assemblies"][0],
        &stage["bodies"][0],
        &stage["bodies"][0]["walk"],
    ] {
        fields.extend(v.as_object().unwrap().keys());
    }
    let missing: Vec<&&String> = fields
        .iter()
        .filter(|f| !md[from..to].contains(&format!("`{f}`")))
        .collect();
    assert_eq!(fields.len(), 33, "the stage's fields");
    assert!(
        missing.is_empty(),
        "the stage's section does not name {missing:?}"
    );
}
