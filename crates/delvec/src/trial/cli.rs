//! **`delvec trial`** (spec-0149 §7): run the trials that are due, read each
//! verdict, keep it in the campaign's ledger, and say the state of every
//! premise of the build.
//!
//! Exit status, its own table, over every premise of the build after the
//! run, whatever the run was narrowed to: `0` every premise is tried; `2` a
//! premise is red; `3` none is red and a trial was not judged; `4` none is
//! red, none failed to be judged, and a premise is untried; `1` the
//! invocation or its inputs were refused before anything ran.

use std::collections::{BTreeMap, VecDeque};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Mutex;

use clap::Args;
use serde_json::{Value, json};

use super::plan::{self, Trial};
use super::reader::{self, Observed, Verdict};
use super::{Ledger, RUNS, State, ledger, premises, run};
use crate::compiler::DELVEC_VERSION;
use crate::compiler::trial::INSTRUMENT;

/// `delvec trial`'s arguments.
#[derive(Args, Clone, Debug)]
pub struct TrialArgs {
    /// The campaign directory: where the ledger lives
    /// (`<campaign>/.out/trial-ledger.json`). No stage document is read.
    pub campaign_dir: PathBuf,
    /// The tree `delvec build` wrote: its trial packs and its plan.
    #[arg(long, value_name = "BUILD_TREE")]
    pub build: PathBuf,
    /// Run only the trials of these plays (`play/<id>`). Repeatable.
    #[arg(long = "play", value_name = "PLAY")]
    pub plays: Vec<String>,
    /// Run every trial, whatever the ledger holds: the cold run.
    #[arg(long, conflicts_with = "status")]
    pub all: bool,
    /// Run nothing and start no process: print each premise's state.
    #[arg(long)]
    pub status: bool,
    /// Trials run side by side, each in a compose project of its own.
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..))]
    pub jobs: u32,
    /// The engine tree that holds `validation/packtest-run.sh` (default:
    /// `$DELVEWRIGHT_ENGINE`).
    #[arg(long, value_name = "DIR")]
    pub engine: Option<PathBuf>,
}

/// One run's outcome, as the command keeps it.
#[derive(serde::Serialize, serde::Deserialize)]
struct Outcome {
    play: String,
    verdict: Verdict,
    seconds: f64,
    log_path: PathBuf,
    observed: Observed,
    log_sha256: String,
}

/// **The exit status** (spec-0149 §7): over every premise after the run,
/// and whether a trial of this run was not judged.
pub fn exit_of(states: &[State], not_judged: bool) -> u8 {
    if states.contains(&State::Red) {
        2
    } else if not_judged {
        3
    } else if states.contains(&State::Untried) {
        4
    } else {
        0
    }
}

fn refuse(lines: &[String], code: &str) -> ExitCode {
    eprintln!("delvec trial: refused before anything ran ({code}):");
    for l in lines {
        eprintln!("  {l}");
    }
    ExitCode::from(1)
}

/// The row a judged run writes into the ledger.
fn ledger_row(t: &Trial, o: &Outcome, manifest_sha256: &str) -> Value {
    let mut row = json!({
        "play": t.play,
        "premise": t.premise,
        "key": t.key,
        "verdict": o.verdict.name(),
        "instrument": o.observed.to_json(),
        "delvec": DELVEC_VERSION,
        "measured": {
            "manifest_sha256": manifest_sha256,
            "trial_sha256": t.trial_sha256,
            "log_sha256": o.log_sha256,
        },
    });
    if let Some(f) = o.verdict.finding() {
        row["code"] = json!(f.code);
        row["arm"] = json!(f.arm);
        if let Some(s) = f.step {
            row["step"] = json!(s);
        }
        if let Some(m) = &f.message {
            row["message"] = json!(m);
        }
    }
    ledger::seal(row)
}

/// The printed row of one run.
fn print_row(t: &Trial, o: &Outcome) {
    let then = t.row["then"].as_str().unwrap_or("its condition");
    let within = t.row["within"].as_u64().unwrap_or(0);
    match o.verdict.finding() {
        None => eprintln!(
            "trial {}: green — {then} held within {within} tick(s) of the last step ({:.0} s)",
            t.play, o.seconds
        ),
        Some(f) => {
            let step = f
                .step
                .filter(|j| *j < t.row["steps"].as_array().map_or(0, Vec::len))
                .map(|j| format!(" at {}", t.step_says(j)))
                .unwrap_or_default();
            let cell = f
                .cell
                .map(|c| format!(" (cell {} {} {})", c[0], c[1], c[2]))
                .unwrap_or_default();
            eprintln!(
                "trial {}: {} — {}{step}: {}{cell}; awaited {then} within {within} tick(s); the \
                 server said: {}; log {} ({:.0} s)",
                t.play,
                o.verdict.name(),
                f.code,
                f.arm,
                f.message.as_deref().unwrap_or("nothing"),
                o.log_path.display(),
                o.seconds
            );
        }
    }
}

/// The remedies a red row's code names (spec-0149 §11).
fn remedy(code: &str) -> &'static str {
    match code {
        "DW1168" => {
            "the content does not answer an input the outcome rests on (repair the content), or the \
             steps are not what a player does (restate them), or the window is short (raise \
             `within`), or the step takes skill, luck or a creature's behaviour (grant it where it \
             has a result to apply), or the mechanism cannot be tried (rest the claim on a \
             condition the engine derives)"
        }
        "DW1169" => {
            "something the play does reaches the world: move it, or make the change the story's \
             own effect, which the engine dates and every later proof reads"
        }
        "DW1170" => "tighten the condition, or the `given`, until the play is what makes it true",
        _ => {
            "nothing was learned about the play; the next `delvec trial` runs it again. A tree or \
             machine fault is the engine's, not the campaign's"
        }
    }
}

/// `delvec trial`.
pub fn run(args: &TrialArgs, json_out: bool) -> ExitCode {
    let started = std::time::Instant::now();
    if !args.campaign_dir.is_dir() {
        return refuse(
            &[format!(
                "the campaign directory {} does not exist",
                args.campaign_dir.display()
            )],
            "invocation",
        );
    }
    let build = std::path::absolute(&args.build).unwrap_or_else(|_| args.build.clone());
    let tree = match plan::read(&build) {
        Ok(t) => t,
        Err(why) => {
            return refuse(
                &why.iter()
                    .map(|w| format!("{}: {w}", crate::compiler::trial::DW_TRIAL_UNRUN.id()))
                    .collect::<Vec<_>>(),
                "DW1178, the build tree",
            );
        }
    };
    for p in &args.plays {
        if tree.trial(p).is_none() {
            return refuse(
                &[format!(
                    "--play {p}: the build has no trial of that play; it has {}",
                    tree.trials
                        .iter()
                        .map(|t| t.play.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                )],
                "invocation",
            );
        }
    }
    let led = Ledger::read(&args.campaign_dir);
    if let Some(why) = led.unreadable() {
        eprintln!("trial ledger: unreadable, read as empty ({why}); the next write replaces it");
    }
    if led.dropped() > 0 {
        eprintln!(
            "trial ledger: {} row(s) whose own hash does not hold, not read; the next write \
             drops them",
            led.dropped()
        );
    }
    let selected: Vec<&Trial> = tree
        .trials
        .iter()
        .filter(|t| args.plays.is_empty() || args.plays.contains(&t.play))
        .collect();
    let due: Vec<&Trial> = if args.status {
        Vec::new()
    } else {
        selected
            .iter()
            .copied()
            .filter(|t| args.all || super::state_of(&t.key, led.row(&t.play)) == State::Untried)
            .collect()
    };

    // ---- run ----
    let mut outcomes: Vec<Outcome> = Vec::new();
    if !due.is_empty() {
        let engine = match run::prerequisites(args.engine.as_deref()) {
            Ok(e) => e,
            Err(why) => return refuse(&why, "the machine"),
        };
        for t in &due {
            match run::budget(&engine, &build, &t.kebab) {
                Ok((s, ticks)) => eprintln!(
                    "trial {}: budget {s} s = the start-up allowance + {ticks} tick(s) the test \
                     declares at 20/s",
                    t.play
                ),
                Err(why) => {
                    return refuse(
                        &[format!("the budget rule refused trials/{}: {why}", t.kebab)],
                        "DW1178, the build tree",
                    );
                }
            }
        }
        let queue: Mutex<VecDeque<(usize, &Trial)>> =
            Mutex::new(due.iter().copied().enumerate().collect());
        let done: Mutex<Vec<(usize, Result<Outcome, String>)>> = Mutex::new(Vec::new());
        let pid = std::process::id();
        std::thread::scope(|s| {
            for _ in 0..args.jobs.min(u32::try_from(due.len()).unwrap_or(u32::MAX)) {
                s.spawn(|| {
                    loop {
                        let next = queue
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner)
                            .pop_front();
                        let Some((i, t)) = next else { break };
                        eprintln!("trial {}: running on a server of its own", t.play);
                        let dir = args.campaign_dir.join(RUNS).join(&t.kebab);
                        let project = format!("dw-trial-{pid}-{i}");
                        let got =
                            run::run_one(&engine, &build, &t.kebab, &project, &dir).map(|ran| {
                                let mut verdict =
                                    reader::read(&ran.log, ran.status, &t.test, t.lines());
                                let observed = Observed::of(&ran.log);
                                let diff = observed.differences(&INSTRUMENT);
                                if !matches!(verdict, Verdict::NotJudged(_)) && !diff.is_empty() {
                                    verdict = Verdict::NotJudged(reader::Finding {
                                        code: crate::compiler::trial::DW_TRIAL_UNRUN.id(),
                                        arm: "the instrument observed is not the plan's"
                                            .to_string(),
                                        step: None,
                                        cell: None,
                                        line: None,
                                        message: Some(diff.join("; ")),
                                    });
                                }
                                Outcome {
                                    play: t.play.clone(),
                                    verdict,
                                    seconds: ran.seconds,
                                    log_path: ran.log_path,
                                    observed,
                                    log_sha256: super::sha256(ran.log.as_bytes()),
                                }
                            });
                        done.lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner)
                            .push((i, got));
                    }
                });
            }
        });
        let mut done = done
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        done.sort_by_key(|(i, _)| *i);
        for (i, got) in done {
            match got {
                Ok(o) => outcomes.push(o),
                Err(why) => {
                    let t = due[i];
                    eprintln!("trial {}: the run could not be made: {why}", t.play);
                    outcomes.push(Outcome {
                        play: t.play.clone(),
                        verdict: Verdict::NotJudged(reader::Finding {
                            code: crate::compiler::trial::DW_TRIAL_UNRUN.id(),
                            arm: "the run ended with no verdict: the entry could not be run"
                                .to_string(),
                            step: None,
                            cell: None,
                            line: None,
                            message: Some(why),
                        }),
                        seconds: 0.0,
                        log_path: args
                            .campaign_dir
                            .join(RUNS)
                            .join(&t.kebab)
                            .join("server.log"),
                        observed: Observed::default(),
                        log_sha256: String::new(),
                    });
                }
            }
        }
        for o in &outcomes {
            if let Some(t) = tree.trial(&o.play) {
                print_row(t, o);
            }
        }
        // ---- the ledger: judged runs replace their play's row ----
        let new: Vec<Value> = outcomes
            .iter()
            .filter(|o| !matches!(o.verdict, Verdict::NotJudged(_)))
            .filter_map(|o| Some(ledger_row(tree.trial(&o.play)?, o, &tree.manifest_sha256)))
            .collect();
        match led.write(&args.campaign_dir, &tree.keys(), new) {
            Ok(n) => eprintln!(
                "trial ledger: {n} row(s) written to {}",
                Ledger::path(&args.campaign_dir).display()
            ),
            Err(e) => {
                eprintln!(
                    "internal error: the trial ledger {} cannot be written: {e}",
                    Ledger::path(&args.campaign_dir).display()
                );
                return ExitCode::from(10);
            }
        }
    }

    // ---- what the build's premises are now ----
    let led_after = if due.is_empty() {
        led
    } else {
        Ledger::read(&args.campaign_dir)
    };
    let after = premises(&tree.plays, &tree.plan, &led_after);
    for (play, premise, state) in &after.each {
        let row = led_after.row(play);
        let mut said = format!("premise {play}: {}", state.name());
        if *state == State::Red
            && let Some(r) = row
        {
            let step = r["step"]
                .as_u64()
                .and_then(|j| tree.trial(play).map(|t| t.step_says(j as usize)))
                .map(|s| format!(" at {s}"))
                .unwrap_or_default();
            said.push_str(&format!(
                " — {}{step}: {}. {}",
                r["code"].as_str().unwrap_or("?"),
                r["arm"].as_str().unwrap_or("?"),
                remedy(r["code"].as_str().unwrap_or_default())
            ));
        }
        if args.status || *state != State::Tried {
            eprintln!("{said}");
        }
        if json_out {
            let mut v = json!({"play": play, "premise": premise, "state": state.name()});
            if let Some(t) = tree.trial(play) {
                v["key"] = json!(t.key);
            }
            if *state == State::Red
                && let Some(r) = row
            {
                v["code"] = r["code"].clone();
                v["step"] = r["step"].clone();
            }
            println!("{v}");
        }
    }

    // ---- the binding line ----
    let ran: Vec<&Trial> = outcomes
        .iter()
        .filter_map(|o| tree.trial(&o.play))
        .collect();
    let mut by_kind: BTreeMap<(String, bool), usize> = BTreeMap::new();
    let (mut granted, mut applied) = (0, 0);
    let (mut w, mut c, mut e, mut o_, mut b) = (0, 0, 0, 0, 0);
    for t in &ran {
        for s in t.row["steps"].as_array().into_iter().flatten() {
            match s["how"].as_str() {
                Some("performed") => {
                    *by_kind
                        .entry((
                            s["do"].as_str().unwrap_or("?").to_string(),
                            s["mounted"].as_bool().unwrap_or(false),
                        ))
                        .or_default() += 1;
                }
                Some("granted") => granted += 1,
                Some("applied") => applied += 1,
                _ => {}
            }
        }
        let n = |k: &str| t.row["watch"][k].as_u64().unwrap_or(0);
        w += n("compared");
        c += n("cells");
        e += n("entry");
        o_ += n("engine");
        b += n("block_entity");
    }
    let count = |v: &str| outcomes.iter().filter(|o| o.verdict.name() == v).count();
    let not_judged = count("not judged");
    eprintln!(
        "trial binding: {} premise(s) — {} due, {} kept; ran {}: {} green, {} red, {} not \
         judged; steps: {} performed ({}), {granted} granted, {applied} applied; cells: {w} \
         compared of {c} in the boxes ({e} an entry's own, {o_} the engine's own, {b} a block \
         entity's); {:.0} s",
        after.stated(),
        due.len(),
        after.stated().saturating_sub(due.len()),
        outcomes.len(),
        count("green"),
        count("red"),
        not_judged,
        by_kind.values().sum::<usize>(),
        crate::compiler::trial::pack::kinds_words(&by_kind),
        started.elapsed().as_secs_f64(),
    );
    eprintln!("{}", after.line());
    let states: Vec<State> = after.each.iter().map(|(_, _, s)| *s).collect();
    if states.contains(&State::Red) {
        eprintln!(
            "A red trial is repaired in the campaign, never by running it again, editing the \
             ledger or `--stage-anyway`: a change to what the play reads moves its key, and the \
             next `delvec trial` runs it."
        );
    }
    ExitCode::from(exit_of(&states, not_judged > 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_exit_table() {
        use State::*;
        assert_eq!(exit_of(&[Tried, Tried], false), 0);
        assert_eq!(exit_of(&[], false), 0);
        assert_eq!(exit_of(&[Tried, Red, Untried], true), 2);
        assert_eq!(exit_of(&[Tried, Untried], true), 3);
        assert_eq!(exit_of(&[Tried, Untried], false), 4);
    }
}
