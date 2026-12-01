//! **`delvec trial`, the ledger and the gate** (spec-0149 round 4): the
//! verdict reader over every recorded log of round 1, each arm named; one
//! answer to "is it tried" from `delvec trial --status` and from the staging
//! gate over one generated set of ledgers; the command's exit table, run end
//! to end against a stand-in of the ladder's entry that replays a recorded
//! log; the build's tree byte-identical with the ledger absent, green and
//! red; and the instrument's pins bound through the command.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use delvec::compiler::trial::{INSTRUMENT, Instrument, pack};
use delvec::trial::ledger::seal;
use delvec::trial::reader::{self, Verdict};
use serde_json::{Value, json};

use crate::content_copy::{build, tree};
use crate::play_proof::{CLAUSE, campaign, the_play};

const BIN: &str = env!("CARGO_BIN_EXE_delvec");

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn fixtures() -> PathBuf {
    repo().join("tools/tests/fixtures/trial-logs")
}

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("trial-command")
        .join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn sha256(b: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(b)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect()
}

// ---------------------------------------------------------------- reader --

/// **Criterion 12: the verdict reader over every recorded log.** Each log of
/// round 1 (`tools/tests/fixtures/trial-logs/carry-*.json`, its scratch
/// test's line table beside it) is read with its exit status and classed
/// with the code, the arm and the verdict its record states; the log hashes
/// to the record's `log_sha256`; and the passing log read with a status that
/// is not zero is `DW1178`, never green.
#[test]
fn the_reader_classes_every_recorded_log() {
    let mut records: Vec<PathBuf> = std::fs::read_dir(fixtures())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.extension().is_some_and(|x| x == "json")
                && p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("carry-")
        })
        .collect();
    records.sort();
    let mut arms: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for r in &records {
        let rec: Value = serde_json::from_slice(&std::fs::read(r).unwrap()).unwrap();
        let log_bytes = std::fs::read(fixtures().join(rec["log"].as_str().unwrap())).unwrap();
        assert_eq!(
            sha256(&log_bytes),
            rec["log_sha256"].as_str().unwrap(),
            "{}: the log is not the one recorded",
            r.display()
        );
        let log = String::from_utf8_lossy(&log_bytes);
        let status = i32::try_from(rec["exit"].as_i64().unwrap()).unwrap();
        let lines = rec["lines"].as_array().unwrap();
        let v = reader::read(&log, status, rec["test"].as_str().unwrap(), lines);
        let shows = &rec["shows"];
        assert_eq!(
            v.name(),
            shows["verdict"].as_str().unwrap(),
            "{}: {v:?}",
            r.display()
        );
        match v.finding() {
            None => assert!(shows["code"].is_null(), "{}", r.display()),
            Some(f) => {
                assert_eq!(f.code, shows["code"].as_str().unwrap(), "{}", r.display());
                assert_eq!(f.arm, shows["arm"].as_str().unwrap(), "{}", r.display());
                if let Some(n) = f.line {
                    assert_eq!(
                        Some(n as u64),
                        shows["failure_line"].as_u64(),
                        "{}",
                        r.display()
                    );
                }
                arms.entry(f.code.to_string()).or_default().push(format!(
                    "{} ({})",
                    f.arm,
                    r.file_stem().unwrap().to_string_lossy()
                ));
            }
        }
    }
    // The passing log with a status that is not zero, and with no load check.
    let pass = std::fs::read_to_string(fixtures().join("carry-survival.out")).unwrap();
    let rec: Value =
        serde_json::from_slice(&std::fs::read(fixtures().join("carry-survival.json")).unwrap())
            .unwrap();
    let lines = rec["lines"].as_array().unwrap();
    let v = reader::read(&pass, 1, "dwtrial:carry", lines);
    assert_eq!(v.finding().map(|f| f.code), Some("DW1178"), "{v:?}");
    let v = reader::read(
        &pass.replace("load check: bound to", "load check: skipped"),
        0,
        "dwtrial:carry",
        lines,
    );
    assert_eq!(v.finding().map(|f| f.code), Some("DW1178"), "{v:?}");
    assert_eq!(
        reader::read(&pass, 0, "dwtrial:carry", lines),
        Verdict::Green
    );
    let n: usize = arms.values().map(Vec::len).sum();
    println!(
        "trial reader: {} recorded log(s), {n} arm(s) classed over {} code(s):",
        records.len(),
        arms.len()
    );
    for (code, a) in &arms {
        println!("  {code}: {}", a.join("; "));
    }
    assert_eq!(records.len(), 19);
    for code in ["DW1168", "DW1169", "DW1170", "DW1177", "DW1178"] {
        assert!(arms.contains_key(code), "no recorded log classed {code}");
    }
}

/// **A red outcome names what the trial observed** (spec-0149 §11): the
/// gallery's spark play tried with the Tide Spark's strike function taken out
/// of its content (`spark-strike-unanswered`, recorded on the pinned image).
/// The outcome rests on the blow; the carrot wave the game never consumes,
/// green run or red, is not it. The row names the step after which the
/// window opened, the play's last, and PackTest's sentence says which input
/// the game did not take, as an observation.
#[test]
fn a_red_outcome_names_the_step_its_window_follows() {
    let rec: Value = serde_json::from_slice(
        &std::fs::read(fixtures().join("spark-strike-unanswered.json")).unwrap(),
    )
    .unwrap();
    let log_bytes = std::fs::read(fixtures().join(rec["log"].as_str().unwrap())).unwrap();
    assert_eq!(sha256(&log_bytes), rec["log_sha256"].as_str().unwrap());
    let log = String::from_utf8_lossy(&log_bytes);
    let status = i32::try_from(rec["exit"].as_i64().unwrap()).unwrap();
    let v = reader::read(
        &log,
        status,
        rec["test"].as_str().unwrap(),
        rec["lines"].as_array().unwrap(),
    );
    let f = v.finding().expect("the run is red");
    let shows = &rec["shows"];
    let last = rec["steps"].as_u64().unwrap() as usize - 1;
    println!(
        "spark-strike-unanswered: {} {} at step {:?} of {} — {}",
        v.name(),
        f.code,
        f.step,
        last + 1,
        f.message.as_deref().unwrap_or("")
    );
    assert_eq!(v.name(), "red");
    assert_eq!(f.code, shows["code"].as_str().unwrap());
    assert_eq!(f.arm, shows["arm"].as_str().unwrap());
    assert_eq!(
        f.step,
        Some(last),
        "the row names another step than the window's"
    );
    assert_eq!(Some(last as u64), shows["step"].as_u64());
}

// ------------------------------------------------------- a stand-in tree --

const KEBAB: &str = "carry";
const PLAY: &str = "play/carry";
const OTHER: &str = "play/other";

/// A build tree with two trials, written as the build writes them: the
/// packs, the plan sealed row by row, the plays record. The first trial's
/// test and line table are the recorded logs' (`dwtrial:carry`), so a
/// recorded log replays against it. `instrument` keys every trial.
fn stand_in(dir: &Path, instrument: &Instrument) -> PathBuf {
    let build = dir.join("build");
    let rec: Value =
        serde_json::from_slice(&std::fs::read(fixtures().join("carry-adventure.json")).unwrap())
            .unwrap();
    let mut plays = Vec::new();
    let mut rows = Vec::new();
    for (i, (play, kebab)) in [(PLAY, KEBAB), (OTHER, "other")].into_iter().enumerate() {
        let premise = sha256(play.as_bytes());
        let files: BTreeMap<String, Vec<u8>> = [
            (format!("trials/{kebab}/pack.mcmeta"), b"{}\n".to_vec()),
            (
                format!("trials/{kebab}/data/dw_trial/test/{kebab}.mcfunction"),
                format!("# @dummy\n# @timeout {}\n\nsay {i}\n", 100 + i).into_bytes(),
            ),
        ]
        .into_iter()
        .collect();
        for (p, b) in &files {
            let f = build.join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, b).unwrap();
        }
        let tsha = pack::trial_sha256(&files);
        let (test, lines) = if i == 0 {
            (rec["test"].clone(), rec["lines"].clone())
        } else {
            (json!(format!("dw_trial:{kebab}")), json!([]))
        };
        rows.push(seal(json!({
            "play": play, "premise": premise, "pack": format!("trials/{kebab}"),
            "test": test, "trial_sha256": tsha, "key": pack::key(&premise, &tsha, instrument),
            "timeout_ticks": 100,
            "steps": [{"do": "hold", "how": "performed", "by": "item replace from", "says": "hold minecraft:axolotl_bucket"},
                      {"do": "go", "how": "granted", "by": "tp", "says": "go anchor/upper (granted)"},
                      {"do": "use-item", "how": "performed", "by": "dummy use item", "says": "use-item minecraft:axolotl_bucket"}],
            "watch": {"cells": 10, "compared": 6, "entry": 2, "engine": 1, "block_entity": 1},
            "lines": lines, "then": "condition/pip-in-the-upper-pond", "within": 40,
        })));
        plays.push(json!({"id": play, "premise": premise}));
    }
    let write = |rel: &str, v: &Value| {
        let f = build.join(rel);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, serde_json::to_vec_pretty(v).unwrap()).unwrap();
    };
    write("manifest.json", &json!({"stand_in": true}));
    write(
        "validation/plays.json",
        &json!({"stated": plays.len(), "plays": plays}),
    );
    let ins = json!({
        "minecraft": instrument.minecraft, "server_jar_sha256": instrument.server_jar_sha256,
        "toolserver_image": instrument.toolserver_image, "packtest": instrument.packtest,
    });
    write(
        pack::PLAN,
        &json!({"instrument": ins, "stated": rows.len(), "trials": rows}),
    );
    build
}

fn plan_key(build: &Path, play: &str) -> String {
    let plan: Value =
        serde_json::from_slice(&std::fs::read(build.join(pack::PLAN)).unwrap()).unwrap();
    plan["trials"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["play"] == play)
        .unwrap()["key"]
        .as_str()
        .unwrap()
        .to_string()
}

fn write_ledger(camp: &Path, rows: &[Value]) {
    let f = camp.join(".out/trial-ledger.json");
    std::fs::create_dir_all(f.parent().unwrap()).unwrap();
    std::fs::write(
        f,
        serde_json::to_vec_pretty(&json!({"rows": rows})).unwrap(),
    )
    .unwrap();
}

fn verdict_row(build: &Path, play: &str, verdict: &str, key: Option<&str>) -> Value {
    let mut r = json!({
        "play": play, "premise": sha256(play.as_bytes()),
        "key": key.map_or_else(|| plan_key(build, play), str::to_string),
        "verdict": verdict,
    });
    if verdict == "red" {
        r["code"] = json!("DW1168");
        r["step"] = json!(2);
        r["arm"] = json!("then did not hold in its window");
    }
    seal(r)
}

fn trial(camp: &Path, build: &Path, extra: &[&str], env: &[(&str, &str)]) -> Output {
    let mut c = Command::new(BIN);
    c.arg("trial")
        .arg(camp)
        .arg("--build")
        .arg(build)
        .args(extra)
        .env_remove("DELVEWRIGHT_ENGINE")
        .env_remove("EULA");
    for (k, v) in env {
        c.env(k, v);
    }
    c.output().expect("run delvec trial")
}

/// Each premise's state as `delvec trial --status --json` prints it.
fn states_by_delvec(camp: &Path, build: &Path) -> (BTreeMap<String, String>, i32) {
    let o = trial(camp, build, &["--status", "--json"], &[]);
    let states = String::from_utf8_lossy(&o.stdout)
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .map(|v| {
            (
                v["play"].as_str().unwrap().to_string(),
                v["state"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    (states, o.status.code().unwrap_or(-1))
}

/// The gate's `premise_state`, by the gate's own reading of the two files.
const GATE_STATES: &str = r#"
import importlib.util, json, pathlib, sys
spec = importlib.util.spec_from_file_location("staging_gate", sys.argv[1])
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)
build, camp = pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3])
plays = json.loads((build / "validation" / "plays.json").read_text())["plays"]
states, _ = gate.premise_states(build, camp, plays)
print(json.dumps({k: v[0] for k, v in states.items()}, sort_keys=True))
"#;

fn states_by_gate(camp: &Path, build: &Path) -> BTreeMap<String, String> {
    let python = std::env::var("DELVEWRIGHT_PYTHON").unwrap_or_else(|_| "python3".to_string());
    let o = Command::new(python)
        .arg("-c")
        .arg(GATE_STATES)
        .arg(repo().join("tools/creator/staging-gate.py"))
        .arg(build)
        .arg(camp)
        .output()
        .expect("python3 runs the gate");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}

/// **Criterion 13: one answer to "is it tried".** Six ledgers over one
/// plan — no row, a green row at the key, a red row at the key, a green row
/// at another key, a row whose own hash does not hold, an unreadable ledger
/// — asked of `delvec trial --status` and of the staging gate: the two agree
/// on every premise of every case.
#[test]
fn delvec_and_the_gate_answer_one_question() {
    let dir = scratch("agreement");
    let build = stand_in(&dir, &INSTRUMENT);
    let camp = dir.join("camp");
    std::fs::create_dir_all(&camp).unwrap();
    let broken = {
        let mut r = verdict_row(&build, PLAY, "green", None);
        r["verdict"] = json!("green ");
        r
    };
    let cases: Vec<(&str, Option<Vec<Value>>, &str)> = vec![
        ("no row", Some(vec![]), "untried"),
        (
            "a green row at the key",
            Some(vec![verdict_row(&build, PLAY, "green", None)]),
            "tried",
        ),
        (
            "a red row at the key",
            Some(vec![verdict_row(&build, PLAY, "red", None)]),
            "red",
        ),
        (
            "a green row at another key",
            Some(vec![verdict_row(
                &build,
                PLAY,
                "green",
                Some(&"c3".repeat(32)),
            )]),
            "untried",
        ),
        (
            "a row whose own hash does not hold",
            Some(vec![broken]),
            "untried",
        ),
        ("an unreadable ledger", None, "untried"),
    ];
    let mut asked = 0;
    for (case, rows, want) in &cases {
        match rows {
            Some(r) => write_ledger(&camp, r),
            None => std::fs::write(camp.join(".out/trial-ledger.json"), "{ not json").unwrap(),
        }
        let (by_delvec, _) = states_by_delvec(&camp, &build);
        let by_gate = states_by_gate(&camp, &build);
        println!("{case}: delvec {by_delvec:?}, gate {by_gate:?}");
        assert_eq!(by_delvec.len(), 2, "{case}");
        assert_eq!(by_delvec, by_gate, "{case}: the two consumers disagree");
        assert_eq!(by_delvec[PLAY], *want, "{case}");
        assert_eq!(by_delvec[OTHER], "untried", "{case}");
        asked += by_delvec.len();
    }
    println!(
        "one answer: {} case(s) x 2 consumer(s), {asked} premise state(s) compared, 0 disagree",
        cases.len()
    );
}

// ----------------------------------------------------------- exit table --

/// An engine tree whose ladder entry replays a recorded log: `cat` of
/// `$DW_FAKE_LOG`, exit `$DW_FAKE_STATUS`, and a mark that it ran; the
/// budget rule is the real one; `docker` answers.
fn stand_in_engine(dir: &Path) -> (PathBuf, String) {
    let engine = dir.join("engine");
    let entry = engine.join("validation/packtest-run.sh");
    std::fs::create_dir_all(entry.parent().unwrap()).unwrap();
    std::fs::write(
        &entry,
        "#!/usr/bin/env bash\necho \"$*\" >> \"$DW_FAKE_RAN\"\ncat \"$DW_FAKE_LOG\"\nexit \"$DW_FAKE_STATUS\"\n",
    )
    .unwrap();
    let budget = engine.join("tools/lib/packtest-budget.sh");
    std::fs::create_dir_all(budget.parent().unwrap()).unwrap();
    std::fs::copy(repo().join("tools/lib/packtest-budget.sh"), &budget).unwrap();
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let docker = bin.join("docker");
    std::fs::write(&docker, "#!/bin/sh\nexit 0\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&docker, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    (engine, path)
}

/// A replayed log with the instrument line the entry prints for a trial.
fn with_instrument(log: &str) -> String {
    format!(
        "==> packtest: instrument: toolserver_image={} server_jar_sha256={}\n{log}",
        INSTRUMENT.toolserver_image, INSTRUMENT.server_jar_sha256
    )
}

fn ran_count(ran: &Path) -> usize {
    std::fs::read_to_string(ran)
        .map(|s| s.lines().count())
        .unwrap_or(0)
}

/// **Criterion 15: the exit table**, one run for each status, through the
/// command end to end: `4` a premise untried (`--status`, no ledger); `1` a
/// tree whose pack does not hash to the plan, and a due trial with no
/// engine named; `3` a recorded not-judged log (the control arm, `DW1177`)
/// replayed through the reader, which writes no row; `2` a recorded red log
/// (`DW1168`), whose row names the step as the document writes it, and a
/// second run with nothing changed that starts no server; `0` every premise
/// green.
#[test]
fn the_exit_table_end_to_end() {
    let dir = scratch("exit-table");
    let build = stand_in(&dir, &INSTRUMENT);
    let camp = dir.join("camp");
    std::fs::create_dir_all(&camp).unwrap();
    let (engine, path) = stand_in_engine(&dir);
    let ran = dir.join("ran.txt");
    let mut table: Vec<(i32, &str)> = Vec::new();

    // 4: untried.
    let o = trial(&camp, &build, &["--status"], &[]);
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    assert_eq!(o.status.code(), Some(4), "{err}");
    assert!(
        err.contains("premises: 2 stated — 0 tried, 0 red, 2 untried"),
        "{err}"
    );
    assert!(
        err.contains("trial binding: 2 premise(s) — 0 due, 2 kept; ran 0"),
        "{err}"
    );
    table.push((4, "--status, no ledger"));

    // 1: no engine named for a due trial; nothing runs.
    let o = trial(&camp, &build, &["--play", PLAY], &[("PATH", &path)]);
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    assert_eq!(o.status.code(), Some(1), "{err}");
    assert!(
        err.contains("no engine tree") && err.contains("EULA=TRUE"),
        "{err}"
    );
    table.push((1, "a due trial with no engine and no EULA"));

    // 1: a pack that does not hash to the plan.
    let t = build.join(format!("trials/{KEBAB}/pack.mcmeta"));
    let keep = std::fs::read(&t).unwrap();
    std::fs::write(&t, b"{ }\n").unwrap();
    let o = trial(&camp, &build, &["--status"], &[]);
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    assert_eq!(o.status.code(), Some(1), "{err}");
    assert!(
        err.contains("DW1178") && err.contains("is not the one the build wrote"),
        "{err}"
    );
    std::fs::write(&t, keep).unwrap();
    table.push((1, "a pack that does not hash to the plan"));

    let env = |log: &Path, status: &str| -> Vec<(String, String)> {
        vec![
            ("PATH".into(), path.clone()),
            ("EULA".into(), "TRUE".into()),
            ("DW_FAKE_LOG".into(), log.display().to_string()),
            ("DW_FAKE_STATUS".into(), status.into()),
            ("DW_FAKE_RAN".into(), ran.display().to_string()),
        ]
    };
    let run = |log: &Path, status: &str, extra: &[&str]| -> Output {
        let e = env(log, status);
        let e: Vec<(&str, &str)> = e.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let mut args = vec!["--engine", engine.to_str().unwrap()];
        args.extend_from_slice(extra);
        trial(&camp, &build, &args, &e)
    };
    let replay = |name: &str| -> PathBuf {
        let p = dir.join(format!("{name}.log"));
        std::fs::write(
            &p,
            with_instrument(
                &std::fs::read_to_string(fixtures().join(format!("{name}.out"))).unwrap(),
            ),
        )
        .unwrap();
        p
    };

    // 3: the control arm replayed.
    let o = run(&replay("carry-control"), "1", &["--play", PLAY]);
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    assert_eq!(o.status.code(), Some(3), "{err}");
    assert!(err.contains("not judged — DW1177"), "{err}");
    assert!(
        err.contains(&format!(
            "{}",
            camp.join(".out/trial-runs/carry/server.log").display()
        )),
        "{err}"
    );
    let ledger: Value =
        serde_json::from_slice(&std::fs::read(camp.join(".out/trial-ledger.json")).unwrap())
            .unwrap();
    assert_eq!(ledger["rows"], json!([]), "a not-judged run writes no row");
    assert_eq!(ran_count(&ran), 1);
    table.push((3, "carry-control.out replayed: DW1177, not judged"));

    // 2: the red arm replayed; the row says the step in the author's words.
    let o = run(&replay("carry-adventure"), "1", &["--play", PLAY]);
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    assert_eq!(o.status.code(), Some(2), "{err}");
    assert!(err.contains("red — DW1168"), "{err}");
    assert!(
        err.contains("Expected #latch dw.trial to match 1, but got 2"),
        "{err}"
    );
    let ledger: Value =
        serde_json::from_slice(&std::fs::read(camp.join(".out/trial-ledger.json")).unwrap())
            .unwrap();
    let row = &ledger["rows"][0];
    assert_eq!(row["verdict"], "red");
    assert_eq!(row["code"], "DW1168");
    assert_eq!(row["key"], plan_key(&build, PLAY));
    assert_eq!(row["instrument"]["minecraft"], "1.21.11");
    assert_eq!(row["instrument"]["packtest"], "2.4.0");
    let mut keys: Vec<&str> = row
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "arm",
            "code",
            "delvec",
            "instrument",
            "key",
            "measured",
            "message",
            "play",
            "premise",
            "sha256",
            "verdict"
        ],
        "a row carries no clock and no host (the recorded line 44 names no step)"
    );
    // A second run with nothing changed starts no server and is still red.
    let o = run(&replay("carry-adventure"), "1", &[]);
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    assert_eq!(o.status.code(), Some(2), "{err}");
    assert_eq!(
        ran_count(&ran),
        3,
        "the default run ran only the untried trial: {err}"
    );
    assert!(err.contains("premise play/carry: red — DW1168"), "{err}");
    table.push((
        2,
        "carry-adventure.out replayed: DW1168, red; kept on the next run",
    ));

    // An observed instrument that is not the plan's writes no row.
    let p = dir.join("no-instrument.log");
    std::fs::copy(fixtures().join("carry-survival.out"), &p).unwrap();
    let o = run(&p, "0", &["--all", "--play", OTHER]);
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    assert_eq!(o.status.code(), Some(2), "{err}");
    assert!(
        err.contains("the instrument observed is not the plan's"),
        "{err}"
    );

    // 0: every premise green (the second trial's green log; the first's row
    // replaced by a green run of the recorded passing log under its test).
    let o = run(&replay("carry-survival"), "0", &["--all", "--play", PLAY]);
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    assert!(err.contains("trial play/carry: green"), "{err}");
    let green_other = dir.join("other.log");
    std::fs::write(
        &green_other,
        with_instrument(&std::fs::read_to_string(fixtures().join("carry-survival.out")).unwrap()),
    )
    .unwrap();
    let o = run(&green_other, "0", &[]);
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    assert_eq!(o.status.code(), Some(0), "{err}");
    assert!(err.contains("premises: 2 stated — 2 tried, 0 red, 0 untried — each tested from one state, none proven"), "{err}");
    table.push((0, "every premise green"));

    // With every row current, nothing is due and no server starts.
    let before = ran_count(&ran);
    let o = run(&green_other, "0", &[]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(ran_count(&ran), before);
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    assert!(err.contains("— 0 due, 2 kept; ran 0"), "{err}");

    let mut seen: Vec<i32> = table.iter().map(|(s, _)| *s).collect();
    seen.sort_unstable();
    seen.dedup();
    println!(
        "exit table: {} run(s) over {} status(es):",
        table.len(),
        seen.len()
    );
    for (s, what) in &table {
        println!("  {s}: {what}");
    }
    assert_eq!(seen, vec![0, 1, 2, 3, 4]);
}

/// **Criterion 6, through the command: a changed pin moves every key.** A
/// plan keyed by an instrument that is not this engine's is refused by
/// name; and the same packs keyed by a moved pin give every play a key no
/// row of the current ledger holds, so each reads untried.
#[test]
fn a_moved_pin_moves_every_key_through_the_command() {
    let dir = scratch("pin");
    let build = stand_in(&dir, &INSTRUMENT);
    let camp = dir.join("camp");
    std::fs::create_dir_all(&camp).unwrap();
    write_ledger(
        &camp,
        &[
            verdict_row(&build, PLAY, "green", None),
            verdict_row(&build, OTHER, "green", None),
        ],
    );
    let (s, code) = states_by_delvec(&camp, &build);
    assert_eq!(code, 0);
    assert!(s.values().all(|v| v == "tried"), "{s:?}");
    let moved = Instrument {
        packtest: "2.4.1",
        ..INSTRUMENT
    };
    let dir2 = dir.join("moved");
    let build2 = stand_in(&dir2, &moved);
    let o = trial(&camp, &build2, &["--status"], &[]);
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    assert_eq!(o.status.code(), Some(1), "{err}");
    assert!(
        err.contains("names the instrument") && err.contains("2.4.1"),
        "{err}"
    );
    for play in [PLAY, OTHER] {
        assert_ne!(plan_key(&build, play), plan_key(&build2, play), "{play}");
    }
    println!("pins: a moved packtest pin moved 2 of 2 key(s) and the command refused the plan");
}

// ------------------------------------------------------------ the build --

/// **Criterion 14: the build is outside all of it.** One campaign built with
/// its ledger absent, holding a green row at the plan's key, and holding a
/// red one: three trees byte for byte the same, one `manifest.json`, three
/// different `premises:` lines.
#[test]
fn the_build_is_outside_the_ledger() {
    let dir = campaign("trial-ledger-outside", the_play(), CLAUSE, |_| {});
    let out = dir.with_extension("out");
    let built = |tag: &str| -> (BTreeMap<String, Vec<u8>>, String) {
        let _ = std::fs::remove_dir_all(&out);
        let o = build(&dir, &out);
        let text = String::from_utf8_lossy(&o.stderr).to_string();
        assert!(o.status.success(), "{tag}: {text}");
        let line = text
            .lines()
            .find(|l| l.starts_with("premises:"))
            .unwrap_or_else(|| panic!("{tag}: no premises line\n{text}"))
            .to_string();
        (tree(&out), line)
    };
    let _ = std::fs::remove_file(dir.join(".out/trial-ledger.json"));
    let (absent, l0) = built("absent");
    let plan: Value = serde_json::from_slice(&absent[pack::PLAN]).unwrap();
    let row = &plan["trials"][0];
    let sealed = |v: &str| {
        let mut r = json!({"play": row["play"], "premise": row["premise"], "key": row["key"], "verdict": v});
        if v == "red" {
            r["code"] = json!("DW1168");
            r["step"] = json!(0);
        }
        seal(r)
    };
    write_ledger(&dir, &[sealed("green")]);
    let (green, l1) = built("green");
    write_ledger(&dir, &[sealed("red")]);
    let (red, l2) = built("red");
    println!("absent: {l0}\ngreen:  {l1}\nred:    {l2}");
    assert_eq!(absent, green, "the tree moved with a green ledger");
    assert_eq!(absent, red, "the tree moved with a red ledger");
    assert_eq!(absent["manifest.json"], red["manifest.json"]);
    assert!(l0.contains("0 tried, 0 red, 1 untried"), "{l0}");
    assert!(l1.contains("1 tried, 0 red, 0 untried"), "{l1}");
    assert!(l2.contains("0 tried, 1 red, 0 untried"), "{l2}");
    assert!(l0 != l1 && l1 != l2 && l0 != l2);
    println!(
        "build outside the ledger: 3 build(s), {} file(s) each, 1 manifest, 3 premises line(s)",
        absent.len()
    );
}
