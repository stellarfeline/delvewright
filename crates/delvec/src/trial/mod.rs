//! **`delvec trial`: the trials that are due, run on the pinned server, and
//! the campaign's ledger of their verdicts** (spec-0149 §6 to §11).
//!
//! The build writes one trial pack per play and `validation/trial-plan.json`
//! (`compiler::trial`) and starts no process. This module is the other side:
//! it reads the plan and the campaign's ledger
//! (`<campaign>/.out/trial-ledger.json`), answers the one question "what is
//! the state of this premise" ([`state_of`]), runs each due trial through the
//! ladder's own entry (`validation/packtest-run.sh --trial`, [`run`] — the
//! only file of this crate that starts a process), reads each run's verdict
//! from the server's log through the plan's line table ([`reader`]) and keeps
//! it in the ledger ([`ledger`]).
//!
//! A premise is **tried** when the ledger holds a green row at the plan's key
//! for its play, **red** when it holds a red row there, and **untried**
//! otherwise. A tried premise is tested from one state, never proven.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

pub mod cli;
pub mod ledger;
pub mod plan;
pub mod reader;
pub mod run;

pub use ledger::Ledger;

/// The ledger, under the campaign directory nothing commits
/// (`detail::REACH_BANK`'s `.out/`).
pub const LEDGER: &str = ".out/trial-ledger.json";

/// Where each play's last server log is kept, `<RUNS>/<kebab>/server.log`.
pub const RUNS: &str = ".out/trial-runs";

/// **The state of a premise** (spec-0149 §9).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum State {
    /// A green row at the plan's key.
    Tried,
    /// A red row at the plan's key.
    Red,
    /// No row at the plan's key.
    Untried,
}

impl State {
    /// The state's name, as every consumer prints it.
    pub fn name(self) -> &'static str {
        match self {
            State::Tried => "tried",
            State::Red => "red",
            State::Untried => "untried",
        }
    }
}

/// **The one answer to "what is the state of this premise"** (spec-0149
/// §8): the plan's key for the play against the ledger's row for it. `row`
/// is a row whose own hash holds ([`Ledger`] keeps no other); a row at
/// another key, or none, is untried. The staging gate asks the same
/// comparison of the same two files (`premise_state` in
/// `tools/creator/staging-gate.py`), held to this by an agreement test.
pub fn state_of(plan_key: &str, row: Option<&Value>) -> State {
    let Some(row) = row else {
        return State::Untried;
    };
    if row["key"].as_str() != Some(plan_key) {
        return State::Untried;
    }
    match row["verdict"].as_str() {
        Some("green") => State::Tried,
        Some("red") => State::Red,
        _ => State::Untried,
    }
}

/// **Every premise a build states, with its state**: one entry per row of
/// `validation/plays.json`, in its order. A play whose plan row is missing,
/// or names another premise, is untried: no verdict can be of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Premises {
    /// `(play, premise, state)`, in the record's order.
    pub each: Vec<(String, String, State)>,
}

impl Premises {
    /// The premises in `state`.
    pub fn count(&self, state: State) -> usize {
        self.each.iter().filter(|(_, _, s)| *s == state).count()
    }

    /// The premises stated.
    pub fn stated(&self) -> usize {
        self.each.len()
    }

    /// **The `premises:` line** (spec-0149 §9), the last binding line of
    /// `delvec build` and of `delvec trial`, written here and nowhere else.
    pub fn line(&self) -> String {
        let n = self.stated();
        if n == 0 {
            return "premises: 0 stated".to_string();
        }
        let (t, x, u) = (
            self.count(State::Tried),
            self.count(State::Red),
            self.count(State::Untried),
        );
        let tail = if x + u > 0 {
            "staging refuses this build; a tried premise is tested from one state, not proven"
        } else {
            "each tested from one state, none proven"
        };
        format!("premises: {n} stated — {t} tried, {x} red, {u} untried — {tail}")
    }
}

/// The premises of a build, read from its records and the campaign's ledger.
/// `plays` is `validation/plays.json`, `plan` `validation/trial-plan.json`
/// (`Value::Null` when absent).
pub fn premises(plays: &Value, plan: &Value, ledger: &Ledger) -> Premises {
    let keys: BTreeMap<&str, (&str, &str)> = plan["trials"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| {
            Some((
                r["play"].as_str()?,
                (r["premise"].as_str()?, r["key"].as_str()?),
            ))
        })
        .collect();
    let each = plays["plays"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|r| {
            let play = r["id"].as_str().unwrap_or_default().to_string();
            let premise = r["premise"].as_str().unwrap_or_default().to_string();
            let state = match keys.get(play.as_str()) {
                Some((p, key)) if *p == premise => state_of(key, ledger.row(&play)),
                _ => State::Untried,
            };
            (play, premise, state)
        })
        .collect();
    Premises { each }
}

/// **The build's `premises:` line**: read from the tree's two records (as
/// the build holds them, before they are written) and the campaign's ledger.
/// The build reads the ledger for this line alone; no byte it writes depends
/// on it.
pub fn build_line(files: &BTreeMap<String, Vec<u8>>, campaign_dir: &Path) -> String {
    let json = |rel: &str| -> Value {
        files
            .get(rel)
            .and_then(|b| serde_json::from_slice(b).ok())
            .unwrap_or(Value::Null)
    };
    let plays = json(crate::compiler::play::record::LEDGER);
    let plan = json(crate::compiler::trial::pack::PLAN);
    let ledger = Ledger::read(campaign_dir);
    let mut line = premises(&plays, &plan, &ledger).line();
    if let Some(why) = ledger.unreadable() {
        line.push_str(&format!(
            " (the trial ledger is unreadable and read as empty: {why})"
        ));
    }
    line
}

/// The SHA-256 of `bytes`, as hex.
pub(crate) fn sha256(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The SHA-256 of `value`'s canonical form (`dsl::canonical`).
pub(crate) fn canonical_sha(value: &Value) -> String {
    sha256(
        delvewright_dsl::canonical::to_canonical_string(value)
            .expect("a JSON value serializes")
            .as_bytes(),
    )
}

/// Whether a record's own `sha256` is the SHA-256 of its canonical form
/// without that member.
pub(crate) fn self_hash_holds(v: &Value) -> bool {
    let Some(obj) = v.as_object() else {
        return false;
    };
    let Some(want) = obj.get("sha256").and_then(Value::as_str) else {
        return false;
    };
    let mut rest = obj.clone();
    rest.remove("sha256");
    canonical_sha(&Value::Object(rest)) == want
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn row(key: &str, verdict: &str) -> Value {
        json!({"play": "play/a", "key": key, "verdict": verdict})
    }

    #[test]
    fn the_state_is_the_key_and_the_verdict() {
        assert_eq!(state_of("k", None), State::Untried);
        assert_eq!(state_of("k", Some(&row("k", "green"))), State::Tried);
        assert_eq!(state_of("k", Some(&row("k", "red"))), State::Red);
        assert_eq!(state_of("k", Some(&row("j", "green"))), State::Untried);
        assert_eq!(state_of("k", Some(&row("j", "red"))), State::Untried);
        assert_eq!(state_of("k", Some(&row("k", "maybe"))), State::Untried);
    }

    #[test]
    fn the_line_says_tried_never_proven() {
        let p = |s: &[State]| Premises {
            each: s
                .iter()
                .enumerate()
                .map(|(i, s)| (format!("play/{i}"), String::new(), *s))
                .collect(),
        };
        assert_eq!(p(&[]).line(), "premises: 0 stated");
        assert_eq!(
            p(&[State::Tried, State::Tried]).line(),
            "premises: 2 stated — 2 tried, 0 red, 0 untried — each tested from one state, none \
             proven"
        );
        assert_eq!(
            p(&[State::Tried, State::Red, State::Untried]).line(),
            "premises: 3 stated — 1 tried, 1 red, 1 untried — staging refuses this build; a \
             tried premise is tested from one state, not proven"
        );
        for s in [State::Tried, State::Red, State::Untried] {
            assert!(!p(&[s]).line().contains(" proven,"));
        }
    }

    /// **No source file reachable from `build`, `validate` or `analyze`
    /// starts a process** (spec-0149 §7, criterion 14): of every Rust source
    /// of this crate, the runner is the one that names a process.
    #[test]
    fn only_the_runner_starts_a_process() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        fn walk(d: &Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(d).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    out.push(p);
                }
            }
        }
        walk(&root, &mut files);
        files.sort();
        let names = [
            "process::Command",
            "process::Stdio",
            "process::Child",
            "process::{",
        ];
        let mut starts: Vec<String> = Vec::new();
        for f in &files {
            let text = std::fs::read_to_string(f).unwrap();
            // A source naming the pattern only inside this test is not one.
            let body = if f.ends_with("trial/mod.rs") {
                text.split("fn only_the_runner_starts_a_process")
                    .next()
                    .unwrap_or_default()
                    .to_string()
            } else {
                text
            };
            if names.iter().any(|n| body.contains(n)) {
                starts.push(
                    f.strip_prefix(&root)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/"),
                );
            }
        }
        println!(
            "process starts: {} of {} source file(s) name one: {}",
            starts.len(),
            files.len(),
            starts.join(", ")
        );
        assert!(files.len() > 100, "the walk read {} file(s)", files.len());
        assert_eq!(starts, vec!["trial/run.rs".to_string()]);
    }
}
