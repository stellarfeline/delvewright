//! **The runner: the one file of `delvec` that starts a process** (spec-0149
//! §7). A trial is run through the ladder's own entry,
//! `<engine>/validation/packtest-run.sh --trial <kebab>`, in a compose
//! project of its own; this file starts that script, and the shell that
//! asks the ladder's one budget rule (`tools/lib/packtest-budget.sh`) the
//! budget of a trial pack, and probes Docker Compose. Nothing reachable
//! from `build`, `validate` or `analyze` reaches here (a test of
//! `delvec::trial` holds it by the crate's own source).
//!
//! The script's temporary files go under the play's run directory in the
//! campaign's `.out/`, never the system's temporary directory.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

/// The ladder's entry, relative to the engine tree.
pub const ENTRY: &str = "validation/packtest-run.sh";

/// The ladder's one budget rule, relative to the engine tree.
pub const BUDGET: &str = "tools/lib/packtest-budget.sh";

/// The variable that names the engine tree when `--engine` does not.
pub const ENGINE_VAR: &str = "DELVEWRIGHT_ENGINE";

/// **What a trial needs on the machine** (spec-0149 §7): the engine tree,
/// `EULA=TRUE`, and Docker with Compose v2. The engine tree, or every
/// reason one is missing.
///
/// # Errors
///
/// Each missing prerequisite, named.
pub fn prerequisites(engine: Option<&Path>) -> Result<PathBuf, Vec<String>> {
    let mut why = Vec::new();
    let named = engine
        .map(Path::to_path_buf)
        .or_else(|| std::env::var_os(ENGINE_VAR).map(PathBuf::from));
    let root = match named {
        None => {
            why.push(format!(
                "no engine tree: name one with `--engine <dir>` or `{ENGINE_VAR}` (the \
                 Delvewright checkout that holds {ENTRY})"
            ));
            None
        }
        Some(d) if !d.join(ENTRY).is_file() || !d.join(BUDGET).is_file() => {
            why.push(format!(
                "the engine tree {} holds no {ENTRY} and {BUDGET}",
                d.display()
            ));
            None
        }
        Some(d) => Some(std::path::absolute(&d).unwrap_or(d)),
    };
    match std::env::var("EULA") {
        Ok(v) if v.eq_ignore_ascii_case("true") => {}
        _ => why.push(
            "`EULA=TRUE` is not in the environment: accepting Mojang's EULA \
             (https://aka.ms/MinecraftEULA) is yours to do, and no tool sets it"
                .to_string(),
        ),
    }
    let compose = Command::new("docker")
        .args(["compose", "version"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    if !compose.is_ok_and(|s| s.success()) {
        why.push(
            "`docker compose version` did not answer: Docker with Compose v2 is needed".to_string(),
        );
    }
    match root {
        Some(r) if why.is_empty() => Ok(r),
        _ => Err(why),
    }
}

/// **A trial pack's budget**, as the ladder's one rule computes it:
/// `(seconds, ticks)`, the seconds being the start-up allowance plus the
/// ticks its test declares at 20 a second.
///
/// # Errors
///
/// The rule refused the pack, in its own words.
pub fn budget(engine: &Path, build: &Path, kebab: &str) -> Result<(u64, u64), String> {
    let out = Command::new("bash")
        .arg("-c")
        .arg(". \"$1\" && dw_packtest_budget \"$2\" \"$3\"")
        .arg("budget")
        .arg(engine.join(BUDGET))
        .arg(build)
        .arg(format!("trials/{kebab}"))
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("bash could not be started ({e})"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    let mut w = text.split_whitespace().map(str::parse::<u64>);
    match (out.status.success(), w.next(), w.next(), w.next()) {
        (true, Some(Ok(s)), Some(Ok(_)), Some(Ok(t))) => Ok((s, t)),
        _ => Err(String::from_utf8_lossy(&out.stderr).trim().to_string()),
    }
}

/// One run's result.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Ran {
    /// Everything the entry printed, stdout and stderr in one stream.
    pub log: String,
    /// Its exit status; `-1` when it ended on a signal.
    pub status: i32,
    /// Wall seconds from its start to its end.
    pub seconds: f64,
    /// Where the log is kept.
    pub log_path: PathBuf,
}

/// **Run one trial** through the ladder's entry, in compose project
/// `project`, its whole output kept at `<run_dir>/server.log`.
///
/// # Errors
///
/// The entry could not be started, or its log written or read.
pub fn run_one(
    engine: &Path,
    build: &Path,
    kebab: &str,
    project: &str,
    run_dir: &Path,
) -> Result<Ran, String> {
    let tmp = run_dir.join("tmp");
    std::fs::create_dir_all(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
    let log_path = run_dir.join("server.log");
    let file =
        std::fs::File::create(&log_path).map_err(|e| format!("{}: {e}", log_path.display()))?;
    let err = file
        .try_clone()
        .map_err(|e| format!("{}: {e}", log_path.display()))?;
    let start = Instant::now();
    let status = Command::new("bash")
        .arg(engine.join(ENTRY))
        .arg("--project")
        .arg(project)
        .arg("--output")
        .arg(build)
        .arg("--trial")
        .arg(kebab)
        .current_dir(engine)
        .env("TMPDIR", &tmp)
        .stdin(Stdio::null())
        .stdout(file)
        .stderr(err)
        .status()
        .map_err(|e| format!("{ENTRY} could not be started ({e})"))?;
    let seconds = start.elapsed().as_secs_f64();
    let _ = std::fs::remove_dir_all(&tmp);
    let log = std::fs::read(&log_path)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .map_err(|e| format!("{}: {e}", log_path.display()))?;
    Ok(Ran {
        log,
        status: status.code().unwrap_or(-1),
        seconds,
        log_path,
    })
}
