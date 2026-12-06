//! **A build's binding notes have one outlet.**
//!
//! Every proof the build runs states what it bound — its counts, zeroes
//! included — as one line on stderr (`CLAUDE.md`, vacuity). Those lines are the
//! whole's census: `delvec build` prints them as they are computed. A caller
//! that runs the build for a narrower question — `detail --check`, whose author
//! is asking about one place — may [`hold`] them instead, and gets every line
//! back, in the order it was said, to write where its reader can find it.
//!
//! A refusal is never a note: it is printed where it is raised, held or not.
//!
//! **A check run beside others says into its own record** (spec-0152 §7):
//! inside [`capture`] every note and every line printed with [`err`] on the
//! thread — or on a helper a map started from it (`crate::par`) — is kept,
//! in order, and printed when the bench folds the check's yield
//! ([`replay`]), so what a build prints is what running its checks in
//! registry order prints.
use std::sync::OnceLock;
use std::sync::{Arc, Mutex};

/// The lines said while a hold is open; `None` when nothing holds them.
static HELD: Mutex<Option<Vec<String>>> = Mutex::new(None);

/// One line a captured stretch said.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// A binding note ([`say`]).
    Note(String),
    /// A line printed on stderr ([`err`]).
    Err(String),
}

/// **A record of what a stretch said**, shared by the thread that opened it
/// and every helper a map started from that thread.
#[derive(Clone)]
pub struct Said(Arc<Mutex<Vec<Line>>>);

thread_local! {
    static SAID: std::cell::RefCell<Option<Said>> = const { std::cell::RefCell::new(None) };
}

/// The record this thread says into, for a map to hand its helpers.
pub fn inherited() -> Option<Said> {
    SAID.with(|s| s.borrow().clone())
}

/// Say into `said` on this thread: a map's helper takes its caller's record.
pub fn inherit(said: Option<Said>) {
    SAID.with(|s| *s.borrow_mut() = said);
}

/// Run `f` with every note and [`err`] line said on this thread (and on
/// the helpers its maps start) kept rather than printed: `f`'s value, and
/// the lines, in order. A panic in `f` is `f`'s: the record is closed and
/// the panic goes on.
pub fn capture<R>(f: impl FnOnce() -> R) -> (R, Vec<Line>) {
    struct Restore(Option<Said>);
    impl Drop for Restore {
        fn drop(&mut self) {
            inherit(self.0.take());
        }
    }
    let said = Said(Arc::new(Mutex::new(Vec::new())));
    let was = SAID.with(|s| s.borrow_mut().replace(said.clone()));
    let restore = Restore(was);
    let r = f();
    drop(restore);
    let lines = std::mem::take(
        &mut *said
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    );
    (r, lines)
}

/// Say what a captured stretch said, in order, as it would have been said.
pub fn replay(lines: Vec<Line>) {
    for line in lines {
        match line {
            Line::Note(l) => say(l),
            Line::Err(l) => err(l),
        }
    }
}

/// Keep `line` in this thread's record, when one is open; give it back
/// otherwise.
fn kept(line: Line) -> Option<Line> {
    SAID.with(|s| match s.borrow().as_ref() {
        Some(said) => {
            said.0
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(line);
            None
        }
        None => Some(line),
    })
}

/// **Print a line on stderr** that is not a note: a refusal's further lines
/// a check prints beside the refusal it returns, an unjudged claim's line.
/// Never held; kept by an open [`capture`].
pub fn err(line: String) {
    if let Some(Line::Err(line)) = kept(Line::Err(line)) {
        eprintln!("{line}");
    }
}

/// **Phase timing** (`DELVEC_PHASE_TIMING`): when the variable is set, every
/// note printed on stderr is prefixed with the wall seconds since the process
/// started, the process's CPU seconds so far and its thread count (the last
/// two read from `/proc/self/stat`, so on Linux only), and [`mark`] prints a
/// line of its own at a phase boundary that owns no note. It is the log's
/// alone: a held note is kept without its stamp and a mark is never held, so
/// what a hold hands its caller, and every byte of a build's output, are the
/// same with the variable set or unset. Unset, stderr is unchanged too.
static START: OnceLock<std::time::Instant> = OnceLock::new();

/// Whether phase timing is on (`DELVEC_PHASE_TIMING` set).
pub fn timing() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("DELVEC_PHASE_TIMING").is_some())
}

/// Start the wall clock; called once at the top of `main` so validation and
/// analysis are on it. A later first stamp starts it itself.
pub fn start_clock() {
    START.get_or_init(std::time::Instant::now);
}

/// The process's CPU seconds (user + system) and thread count, read from
/// `/proc/self/stat`; `None` where there is no such file.
fn cpu_and_threads() -> Option<(f64, u64)> {
    let s = std::fs::read_to_string("/proc/self/stat").ok()?;
    // Fields after the parenthesised command name: utime is field 14, stime
    // 15, num_threads 20 (1-based over the whole line).
    let rest = &s[s.rfind(')')? + 2..];
    let f: Vec<&str> = rest.split_whitespace().collect();
    let utime: f64 = f.get(11)?.parse().ok()?;
    let stime: f64 = f.get(12)?.parse().ok()?;
    let threads: u64 = f.get(17)?.parse().ok()?;
    Some(((utime + stime) / 100.0, threads))
}

/// The timing prefix: `[t=+W s cpu=C s thr=N] `.
fn stamp() -> String {
    let wall = START
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_secs_f64();
    match cpu_and_threads() {
        Some((cpu, thr)) => format!("[t=+{wall:.1}s cpu={cpu:.1}s thr={thr}] "),
        None => format!("[t=+{wall:.1}s] "),
    }
}

/// Print a phase mark on stderr when phase timing is on; nothing otherwise.
/// A mark is never held. Every mark is recorded with its wall and CPU
/// seconds, for the build's cost (`check::cost`, spec-0152 §11).
pub fn mark(what: &str) {
    let wall = wall();
    let cpu = cpu_and_threads().map(|(c, _)| c);
    MARKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .push(Mark {
            what: what.to_string(),
            wall,
            cpu,
            checks_ns: crate::compiler::check::cost::checks_ns(),
            prints_ns: crate::compiler::check::cost::fingerprints_ns(),
        });
    if timing() {
        eprintln!("{}phase: {what}", stamp());
    }
}

/// One phase mark, as recorded.
#[derive(Debug, Clone)]
pub struct Mark {
    /// What it marks.
    pub what: String,
    /// Wall seconds since the clock started.
    pub wall: f64,
    /// The process's CPU seconds, where the platform reports them.
    pub cpu: Option<f64>,
    /// The checks' nanoseconds by then (`check::cost`).
    pub checks_ns: u64,
    /// The fingerprints' nanoseconds by then.
    pub prints_ns: u64,
}

static MARKS: Mutex<Vec<Mark>> = Mutex::new(Vec::new());

/// Every phase mark so far, in the order made.
pub fn marks() -> Vec<Mark> {
    MARKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

/// The wall seconds since the clock started.
pub fn wall() -> f64 {
    START
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_secs_f64()
}

/// Say one binding note: kept by this thread's open [`capture`], or printed
/// on stderr (stamped when phase timing is on), or kept, unstamped, by the
/// open [`hold`].
pub fn say(line: String) {
    let Some(Line::Note(line)) = kept(Line::Note(line)) else {
        return;
    };
    let mut held = HELD
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    match held.as_mut() {
        Some(lines) => lines.push(line),
        None if timing() => eprintln!("{}{line}", stamp()),
        None => eprintln!("{line}"),
    }
}

/// Hold every note said until [`Hold::take`] (or the hold's drop): the notes
/// are kept, in the order they were said, and not printed.
#[must_use = "a hold lets go of its notes when dropped"]
pub fn hold() -> Hold {
    let mut held = HELD
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    assert!(held.is_none(), "one hold of the build's notes at a time");
    *held = Some(Vec::new());
    Hold { open: true }
}

/// An open hold of the build's notes.
#[derive(serde::Serialize)]
pub struct Hold {
    open: bool,
}

impl Hold {
    /// Close the hold: every note said since it opened, in order.
    pub fn take(mut self) -> Vec<String> {
        self.open = false;
        HELD.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
            .unwrap_or_default()
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        if self.open {
            HELD.lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .take();
        }
    }
}

/// Say one binding note, formatted as `eprintln!` formats ([`say`]).
#[macro_export]
macro_rules! note {
    ($($arg:tt)*) => {
        $crate::compiler::notes::say(format!($($arg)*))
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hold_keeps_every_note_in_order_and_lets_go_when_taken() {
        // Other tests' builds may say notes while this one holds: read only
        // this test's own.
        let mine = |lines: Vec<String>| -> Vec<String> {
            lines
                .into_iter()
                .filter(|l| l.starts_with("notes-test "))
                .collect()
        };
        let h = hold();
        say("notes-test first".to_string());
        crate::note!("notes-test second {}", 2);
        assert_eq!(
            mine(h.take()),
            vec![
                "notes-test first".to_string(),
                "notes-test second 2".to_string()
            ]
        );
        // Closed: a note said now is printed, and the next hold starts empty.
        say("notes-test printed".to_string());
        let h = hold();
        assert!(mine(h.take()).is_empty());
    }

    /// A capture keeps what its thread and its maps' helpers say, in order,
    /// and a replay says it as it was said.
    #[test]
    fn a_capture_keeps_what_its_thread_and_helpers_say() {
        let ((), lines) = capture(|| {
            say("notes-capture one".to_string());
            err("notes-capture refusal".to_string());
            // Each item waits for the others, so they stand on several
            // threads at once and the helpers say their own lines.
            let gate = std::sync::Barrier::new(3);
            crate::par::with_threads(3, || {
                crate::par::map(&[0usize, 1, 2], |_| {
                    gate.wait();
                    say("notes-capture helper".to_string());
                })
            });
            say("notes-capture last".to_string());
        });
        assert_eq!(
            lines[..2],
            [
                Line::Note("notes-capture one".to_string()),
                Line::Err("notes-capture refusal".to_string()),
            ]
        );
        assert_eq!(
            lines[2..],
            [
                Line::Note("notes-capture helper".to_string()),
                Line::Note("notes-capture helper".to_string()),
                Line::Note("notes-capture helper".to_string()),
                Line::Note("notes-capture last".to_string()),
            ]
        );
        let h = hold();
        replay(lines);
        let held: Vec<String> = h
            .take()
            .into_iter()
            .filter(|l| l.starts_with("notes-capture "))
            .collect();
        assert_eq!(held.len(), 5, "{held:?}");
    }
}
