//! **A build states what it spent** (spec-0152 §11): the wall, split four
//! ways, the checks that ran and were kept, and the operating system's own
//! peak resident set.
//!
//! The four parts are a partition of the wall:
//!
//! - **fingerprints** — every fact's fingerprint the bench takes
//!   ([`fingerprinted`]), inside a check or out;
//! - **checks** — every check's run or verified trace on the bench, less the
//!   fingerprints taken inside it ([`checked`]);
//! - **emission** — the stretch from the `datapack emission + guidance:
//!   start` mark to the `emit: done` mark, less the checks and fingerprints
//!   inside it;
//! - **derivations** — the rest: loading, validating, planning, deriving the
//!   world and its models, writing the tree.
//!
//! The figures are read from the build's own clocks; nothing of them enters
//! the build tree. `delvec build` prints the line last and writes the same
//! figures, with one row a phase mark, to `<campaign>/.out/build-cost.json`.

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

static CHECK_NS: AtomicU64 = AtomicU64::new(0);
static PRINT_NS: AtomicU64 = AtomicU64::new(0);
static RAN: AtomicUsize = AtomicUsize::new(0);
static KEPT: AtomicUsize = AtomicUsize::new(0);
static STORED_KEPT: AtomicUsize = AtomicUsize::new(0);
static FILE: Mutex<Option<PathBuf>> = Mutex::new(None);

/// The mark emission starts at.
pub const EMISSION_START: &str = "datapack emission + guidance: start";
/// The mark emission ends at.
pub const EMISSION_END: &str = "emit: done";

thread_local! {
    /// The fingerprints taken on this thread, in nanoseconds: a check's own,
    /// where checks run beside each other.
    static PRINT_NS_HERE: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// A fingerprint that took `ns`.
pub fn fingerprinted(ns: u64) {
    PRINT_NS.fetch_add(ns, Ordering::Relaxed);
    PRINT_NS_HERE.with(|h| h.set(h.get().saturating_add(ns)));
}

/// The fingerprints taken on this thread so far, in nanoseconds.
pub fn fingerprints_here() -> u64 {
    PRINT_NS_HERE.with(std::cell::Cell::get)
}

/// **Checks that ran side by side** (spec-0152 §7): their bench times sum to
/// `members_ns`, `printed_ns` of it fingerprints, over a wall of `wall_ns`.
/// What the sum holds beyond the wall is taken back from the checks' and the
/// fingerprints' shares in proportion, so the four parts stay a partition of
/// the wall.
pub fn overlapped(members_ns: u64, printed_ns: u64, wall_ns: u64) {
    let over = members_ns.saturating_sub(wall_ns);
    if over == 0 || members_ns == 0 {
        return;
    }
    let printed = printed_ns.min(members_ns);
    let from_prints =
        u64::try_from(u128::from(over) * u128::from(printed) / u128::from(members_ns))
            .unwrap_or(u64::MAX);
    let from_checks = over - from_prints;
    let _ = PRINT_NS.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
        Some(v.saturating_sub(from_prints))
    });
    let _ = CHECK_NS.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
        Some(v.saturating_sub(from_checks))
    });
}

/// The fingerprints taken so far, in nanoseconds.
pub fn fingerprints_ns() -> u64 {
    PRINT_NS.load(Ordering::Relaxed)
}

/// The checks' time so far, in nanoseconds.
pub fn checks_ns() -> u64 {
    CHECK_NS.load(Ordering::Relaxed)
}

/// A check that ran (`ran`) or was kept, which took `ns` on the bench with
/// `printed_ns` of it fingerprints.
pub fn checked(ran: bool, ns: u64, printed_ns: u64) {
    CHECK_NS.fetch_add(ns.saturating_sub(printed_ns), Ordering::Relaxed);
    if ran {
        RAN.fetch_add(1, Ordering::Relaxed);
    } else {
        KEPT.fetch_add(1, Ordering::Relaxed);
    }
}

/// A stored derivation's value decoded from the store.
pub fn kept_derivation() {
    STORED_KEPT.fetch_add(1, Ordering::Relaxed);
}

/// Write the build's cost to `path` when the build ends ([`finish`]).
pub fn write_to(path: PathBuf) {
    *FILE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(path);
}

/// What a build spent, computed from its clocks and its phase marks.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Cost {
    /// The wall, seconds.
    pub wall_s: f64,
    /// Everything but emission, checks and fingerprints, seconds.
    pub derivations_s: f64,
    /// Emission, seconds.
    pub emission_s: f64,
    /// Checks, seconds.
    pub checks_s: f64,
    /// Check runs that ran.
    pub ran: usize,
    /// Check runs that were kept.
    pub kept: usize,
    /// Stored derivations decoded from the store.
    pub stored_kept: usize,
    /// Fingerprints, seconds.
    pub fingerprints_s: f64,
    /// The process's peak resident set, bytes, as the operating system
    /// reports it.
    pub peak_resident_bytes: Option<u64>,
    /// One row a phase mark: what it marks, its wall and CPU seconds.
    pub phases: Vec<Phase>,
}

/// One phase mark.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Phase {
    /// What the mark says.
    pub mark: String,
    /// The wall, seconds since the process started.
    pub wall_s: f64,
    /// The process's CPU seconds, where the platform reports them.
    pub cpu_s: Option<f64>,
}

impl Cost {
    /// The cost so far.
    pub fn now() -> Cost {
        let marks = crate::compiler::notes::marks();
        let wall_s = crate::compiler::notes::wall();
        let secs = |ns: u64| ns as f64 / 1e9;
        let checks_s = secs(checks_ns());
        let fingerprints_s = secs(fingerprints_ns());
        let start = marks.iter().find(|m| m.what == EMISSION_START);
        let end = marks.iter().rev().find(|m| m.what == EMISSION_END);
        let emission_s = match (start, end) {
            (Some(a), Some(b)) if b.wall >= a.wall => {
                let inner = secs(b.checks_ns.saturating_sub(a.checks_ns))
                    + secs(b.prints_ns.saturating_sub(a.prints_ns));
                (b.wall - a.wall - inner).max(0.0)
            }
            _ => 0.0,
        };
        Cost {
            wall_s,
            derivations_s: (wall_s - checks_s - fingerprints_s - emission_s).max(0.0),
            emission_s,
            checks_s,
            ran: RAN.load(Ordering::Relaxed),
            kept: KEPT.load(Ordering::Relaxed),
            stored_kept: STORED_KEPT.load(Ordering::Relaxed),
            fingerprints_s,
            peak_resident_bytes: crate::compiler::view::frameset::peak_rss_bytes(),
            phases: marks
                .into_iter()
                .map(|m| Phase {
                    mark: m.what,
                    wall_s: m.wall,
                    cpu_s: m.cpu,
                })
                .collect(),
        }
    }

    /// `cost: wall W s — derivations D s, emission E s, checks C s (R ran, K
    /// kept), fingerprints F s; peak resident P`.
    pub fn line(&self) -> String {
        let peak = match self.peak_resident_bytes {
            Some(b) => format!("{:.2} GB ({} kB)", b as f64 / 1e9, b / 1024),
            None => "not reported by this platform".to_string(),
        };
        format!(
            "cost: wall {:.1} s — derivations {:.1} s, emission {:.1} s, checks {:.1} s ({} ran, {} \
             kept), fingerprints {:.1} s; peak resident {peak}",
            self.wall_s,
            self.derivations_s,
            self.emission_s,
            self.checks_s,
            self.ran,
            self.kept,
            self.fingerprints_s,
        )
    }

    /// The figures as `.out/build-cost.json` holds them.
    pub fn json(&self) -> serde_json::Value {
        let mut v = serde_json::to_value(self).expect("a cost serializes");
        v["format"] = "delvewright-build-cost/1".into();
        v
    }
}

/// **The build's last line**: the cost, printed on stderr and written where
/// [`write_to`] named.
pub fn finish() {
    let cost = Cost::now();
    let path = FILE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take();
    if let Some(path) = path {
        let mut bytes = serde_json::to_vec_pretty(&cost.json()).expect("json serializes");
        bytes.push(b'\n');
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Err(e) = std::fs::write(&path, bytes) {
            eprintln!(
                "note: the build's cost was not written to {}: {e}",
                path.display()
            );
        }
    }
    eprintln!("{}", cost.line());
}
