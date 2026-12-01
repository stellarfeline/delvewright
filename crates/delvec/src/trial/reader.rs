//! **The verdict reader** (spec-0149 §6): one run's log and exit status,
//! mapped through the plan's line table to exactly one of green, red or not
//! judged, with the code, the arm, the step and PackTest's own message.
//!
//! The reader reads what the server and the ladder's entry say, in their own
//! words — `Loaded <n> tests`, `<test> failed on line <n>! <message>`, `All
//! <n> required tests passed`, the load check's `REFUSED` lines, the watch's
//! hang and heap exits — and never a second copy of the test: a failing
//! line's meaning is the plan's.

use serde_json::Value;

use crate::compiler::trial::{
    DW_TRIAL_ALREADY, DW_TRIAL_OUTCOME, DW_TRIAL_UNESTABLISHED, DW_TRIAL_UNRUN, DW_TRIAL_WATCH,
    Instrument,
};

/// What a run was found to say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The code.
    pub code: &'static str,
    /// The arm, in words.
    pub arm: String,
    /// The play's step, from 0, where the arm names one.
    pub step: Option<usize>,
    /// The cell, where the arm names one.
    pub cell: Option<[i32; 3]>,
    /// The failing line of the test, where one failed.
    pub line: Option<usize>,
    /// PackTest's own sentence, where it printed one.
    pub message: Option<String>,
}

/// **A run's verdict** (spec-0149 §6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The test loaded alone, the load check is clean, and it passed.
    Green,
    /// `DW1168`, `DW1169` or `DW1170`: the play did not do what it states.
    Red(Finding),
    /// `DW1177` or `DW1178`: nothing was learned about the play.
    NotJudged(Finding),
}

impl Verdict {
    /// The verdict's name, as the ledger and the rows print it.
    pub fn name(&self) -> &'static str {
        match self {
            Verdict::Green => "green",
            Verdict::Red(_) => "red",
            Verdict::NotJudged(_) => "not judged",
        }
    }

    /// The finding, for a red or a not-judged run.
    pub fn finding(&self) -> Option<&Finding> {
        match self {
            Verdict::Green => None,
            Verdict::Red(f) | Verdict::NotJudged(f) => Some(f),
        }
    }
}

/// The arm of a run that ended with no failure line the plan maps.
fn unrun(arm: &str, message: Option<String>) -> Verdict {
    Verdict::NotJudged(Finding {
        code: DW_TRIAL_UNRUN.id(),
        arm: arm.to_string(),
        step: None,
        cell: None,
        line: None,
        message,
    })
}

/// The log with every terminal colour sequence removed.
pub fn plain(log: &str) -> String {
    let mut out = String::with_capacity(log.len());
    let mut chars = log.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for d in chars.by_ref() {
                    if d.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

/// The `<n>` of the server's `Loaded <n> tests`.
fn loaded_tests(log: &str) -> Option<usize> {
    log.lines().find_map(|l| {
        let i = l.find("Loaded ")?;
        let mut words = l[i + "Loaded ".len()..].split_whitespace();
        let n = words.next()?.parse().ok()?;
        (words.next()? == "tests").then_some(n)
    })
}

/// Every `<test> failed on line <n>! <message>` the server printed, in order.
fn failures(log: &str) -> Vec<(String, usize, String)> {
    log.lines()
        .filter_map(|l| {
            let at = l.find(" failed on line ")?;
            let test = l[..at].rsplit(' ').next()?.to_string();
            let rest = &l[at + " failed on line ".len()..];
            let bang = rest.find("! ")?;
            let n: usize = rest[..bang].parse().ok()?;
            Some((test, n, rest[bang + 2..].trim().to_string()))
        })
        .collect()
}

fn code_of(code: &str) -> Option<&'static str> {
    [
        DW_TRIAL_OUTCOME,
        DW_TRIAL_WATCH,
        DW_TRIAL_ALREADY,
        DW_TRIAL_UNESTABLISHED,
        DW_TRIAL_UNRUN,
    ]
    .into_iter()
    .map(|c| c.id())
    .find(|c| *c == code)
}

/// **Read one run** (spec-0149 §6): `log` is what the ladder's entry
/// printed, `status` its exit status, `test` the test the plan names and
/// `lines` the plan's line table.
pub fn read(log: &str, status: i32, test: &str, lines: &[Value]) -> Verdict {
    let log = plain(log);
    if log.contains("load check: REFUSED") {
        let refused: Vec<&str> = log
            .lines()
            .filter_map(|l| l.split("load check: REFUSED ").nth(1))
            .collect();
        return unrun(
            "the server refused a resource at load",
            Some(format!("REFUSED {}", refused.join(", "))),
        );
    }
    if status == 125 || log.contains("java.lang.OutOfMemoryError") {
        return unrun("the run ended with no verdict: out of heap", None);
    }
    if status == 124 || log.contains("was still running after") {
        return unrun(
            "the run ended with no verdict: a hang, stopped by the watch",
            None,
        );
    }
    let Some(loaded) = loaded_tests(&log) else {
        return unrun(
            "the run ended with no verdict: the server did not start",
            None,
        );
    };
    if loaded == 0 {
        return unrun("the run ended with no verdict: no test loaded", None);
    }
    if loaded != 1 {
        return unrun(
            &format!("the run ended with no verdict: {loaded} tests loaded, not one"),
            None,
        );
    }
    let fails = failures(&log);
    if let Some((t, n, message)) = fails.first() {
        if t != test {
            return unrun(
                &format!("a test the pack does not hold failed (`{t}`, not `{test}`)"),
                Some(message.clone()),
            );
        }
        let Some(row) = lines.iter().find(|r| r["line"].as_u64() == Some(*n as u64)) else {
            return unrun(
                &format!("line {n} of the test failed, and the plan maps no such line"),
                Some(message.clone()),
            );
        };
        let Some(code) = row["code"].as_str().and_then(code_of) else {
            return unrun(
                &format!("line {n} of the test failed, and the plan maps it to no trial code"),
                Some(message.clone()),
            );
        };
        let finding = Finding {
            code,
            arm: row["arm"].as_str().unwrap_or_default().to_string(),
            step: row["step"].as_u64().map(|s| s as usize),
            cell: serde_json::from_value(row["cell"].clone()).ok(),
            line: Some(*n),
            message: Some(message.clone()),
        };
        return if code == DW_TRIAL_UNESTABLISHED.id() || code == DW_TRIAL_UNRUN.id() {
            Verdict::NotJudged(finding)
        } else {
            Verdict::Red(finding)
        };
    }
    if status != 0 {
        return unrun(
            &format!("the run ended with no verdict: no failure line and exit status {status}"),
            None,
        );
    }
    if !log.contains("required tests passed") {
        return unrun(
            "the run ended with no verdict: the server reported no summary",
            None,
        );
    }
    if !log.contains("load check: bound to") {
        return unrun(
            "the run ended with no verdict: the load check did not run",
            None,
        );
    }
    Verdict::Green
}

/// **What one run observed of its instrument**: the game and PackTest from
/// the server's own load lines, the image and the jar from the line the
/// ladder's entry prints for a trial (`==> packtest: instrument: …`). A
/// member not observed is `None`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Observed {
    /// `Loading Minecraft <v> with Fabric Loader`.
    pub minecraft: Option<String>,
    /// The `packtest <v>` row of the mod list.
    pub packtest: Option<String>,
    /// `toolserver_image=<sha256:…>`.
    pub toolserver_image: Option<String>,
    /// `server_jar_sha256=<hex>`.
    pub server_jar_sha256: Option<String>,
}

impl Observed {
    /// Read from a run's log.
    pub fn of(log: &str) -> Observed {
        let log = plain(log);
        let word_after = |marker: &str| -> Option<String> {
            log.lines().find_map(|l| {
                let i = l.find(marker)? + marker.len();
                l[i..]
                    .split_whitespace()
                    .next()
                    .map(str::to_string)
                    .filter(|w| !w.is_empty() && w != "unobserved")
            })
        };
        Observed {
            minecraft: word_after("Loading Minecraft "),
            packtest: log.lines().find_map(|l| {
                let t = l.trim_start_matches(|c: char| c.is_whitespace() || c == '-');
                t.strip_prefix("packtest ")
                    .map(|v| v.trim().to_string())
                    .filter(|_| l.trim_start().starts_with('-'))
            }),
            toolserver_image: word_after("instrument: toolserver_image="),
            server_jar_sha256: word_after("server_jar_sha256="),
        }
    }

    /// The JSON the ledger records.
    pub fn to_json(&self) -> Value {
        serde_json::json!({
            "minecraft": self.minecraft,
            "packtest": self.packtest,
            "toolserver_image": self.toolserver_image,
            "server_jar_sha256": self.server_jar_sha256,
        })
    }

    /// Every member that is not the plan's, in words; empty when the run
    /// observed exactly the plan's instrument.
    pub fn differences(&self, plan: &Instrument) -> Vec<String> {
        let mut out = Vec::new();
        let mut cmp = |what: &str, got: &Option<String>, want: &str| match got {
            Some(g) if g == want => {}
            Some(g) => out.push(format!("{what} {g}, the plan's {want}")),
            None => out.push(format!("{what} not observed, the plan's {want}")),
        };
        cmp("minecraft", &self.minecraft, plan.minecraft);
        cmp("packtest", &self.packtest, plan.packtest);
        cmp(
            "toolserver image",
            &self.toolserver_image,
            plan.toolserver_image,
        );
        cmp(
            "server jar",
            &self.server_jar_sha256,
            plan.server_jar_sha256,
        );
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn table() -> Vec<Value> {
        vec![
            json!({"line": 7, "code": "DW1178", "arm": "the delve did not load in the test's time"}),
            json!({"line": 20, "code": "DW1168", "arm": "then did not hold in its window", "step": 2}),
        ]
    }

    const PASS: &str = "x | [main/INFO]: Loaded 1 tests\nAll 2 required tests passed :)\nload check: bound to 3 shipped resource(s)\n";

    #[test]
    fn a_pass_alone_and_loaded_is_green() {
        assert_eq!(read(PASS, 0, "dw_trial:a", &table()), Verdict::Green);
    }

    #[test]
    fn a_status_with_no_failure_line_is_never_green() {
        let v = read(PASS, 1, "dw_trial:a", &table());
        assert_eq!(v.finding().unwrap().code, "DW1178");
    }

    #[test]
    fn a_failure_is_the_plans_line() {
        let log = format!(
            "{PASS}[Server thread/ERROR]: \u{1b}[0;31mdw_trial:a failed on line 20! Expected #latch dw.trial to match 1, but got 2 on tick 63\u{1b}[0m\n"
        );
        let v = read(&log, 1, "dw_trial:a", &table());
        let Verdict::Red(f) = v else { panic!("{v:?}") };
        assert_eq!(f.code, "DW1168");
        assert_eq!(f.step, Some(2));
        assert_eq!(
            f.message.as_deref(),
            Some("Expected #latch dw.trial to match 1, but got 2 on tick 63")
        );
        let v = read(
            &log.replace("line 20", "line 21"),
            1,
            "dw_trial:a",
            &table(),
        );
        assert_eq!(v.finding().unwrap().code, "DW1178");
        let v = read(&log.replace("line 20", "line 7"), 1, "dw_trial:a", &table());
        assert!(matches!(v, Verdict::NotJudged(_)));
    }

    #[test]
    fn the_instrument_line_is_read() {
        let log = "Loading Minecraft 1.21.11 with Fabric Loader 0.19.3\n\t- packtest 2.4.0\n==> packtest: instrument: toolserver_image=sha256:ab server_jar_sha256=cd\n";
        let o = Observed::of(log);
        assert_eq!(o.minecraft.as_deref(), Some("1.21.11"));
        assert_eq!(o.packtest.as_deref(), Some("2.4.0"));
        assert_eq!(o.toolserver_image.as_deref(), Some("sha256:ab"));
        assert_eq!(o.server_jar_sha256.as_deref(), Some("cd"));
        let o = Observed::of(
            "==> packtest: instrument: toolserver_image=unobserved server_jar_sha256=unobserved",
        );
        assert_eq!(o, Observed::default());
    }
}
