//! **Every code is raised by a check that lists it, or by a derivation that
//! cannot derive** (spec-0151 §5), and every code a check or the underivable
//! list names is declared.
//!
//! The registry of declared codes is the binary's (`delvec codes`), which
//! holds the codes of the verbs the library does not declare; the checks are
//! the bench's registry and the derivations' stops are `check::UNDERIVABLE`.
//! The other direction — a check raising a code it does not list — is stopped
//! where it is raised, by the bench, in every build of the test profile; the
//! unit tests of `compiler::check` hold that stop.

use std::collections::BTreeSet;
use std::process::Command;

use delvec::compiler::check::{Check, UNDERIVABLE};
use delvec::compiler::emit::bench::REGISTRY;

/// **Codes raised where no bench runs**, `(code, who raises it)`: a verb with
/// no build (the format verb, the calibration verb, the gym verb, the detail
/// verb, the sculpt verb, the view verbs) and the stages before the
/// bench (loading a campaign directory, reading the prefab library, claiming
/// an output directory). Each is a code of a verb's own exit table that no
/// build's checks can raise.
const NO_BENCH: &[(&str, &str)] = &[
    ("DW0390", "delvec metrics calibrate"),
    ("DW0391", "delvec metrics calibrate"),
    ("DW0392", "delvec metrics calibrate"),
    ("DW0770", "delvec fmt"),
    ("DW0771", "delvec fmt"),
    ("DW0772", "delvec fmt"),
    ("DW0773", "delvec fmt"),
    ("DW0774", "delvec fmt"),
    ("DW0840", "delvec gym"),
    ("DW0874", "loading a campaign directory"),
    ("DW0882", "delvec detail"),
    ("DW0951", "delvec sculpt"),
    ("DW0952", "delvec sculpt"),
    ("DW0955", "the view verbs"),
    ("DW0967", "claiming an output directory"),
    ("DW1039", "the view verbs"),
    ("DW1040", "the view verbs"),
    ("DW1062", "reading the prefab library"),
    ("DW1100", "the view verbs"),
    ("DW1192", "the view verbs"),
];

/// **Recorded debt**, `(code, what is owed)`: a code no check yet raises. Each
/// is a finding about the tree, never a pass.
const DEBT: &[(&str, &str)] = &[(
    "DW0361",
    "emission refuses two different files under one name (`insert_unique`); the refusal is a \
     check's once emission records the collision instead of judging it",
)];

/// **A code raised at two tiers**, `(code, the checks that list it, the
/// derivation that stops at it, why both)`: the codes a check lists that
/// `check::UNDERIVABLE` holds too. Each is one rule with two raise sites — a
/// check that judges the input where the bench meets it, and a derivation
/// that cannot derive from the same input where it meets it — and each site
/// needs its entry: the bench stops a check that raises a code it does not
/// list, and `Underivable::new` stops a code the list does not hold. The test
/// holds this table to the overlap, code and checks, in both directions.
const TWO_TIERS: &[(&str, &[&str], &str, &str)] = &[
    (
        "DW0300",
        &[
            "tree/branch-artifacts",
            "tree/branch-paths",
            "tree/play-record",
            "tree/plays",
            "world/exported-paths",
        ],
        "the plan's derivations (`plan::DW_BUILD`, an internal invariant)",
        "the engine's own invariant, stated where it is broken: a derivation that cannot go \
         on, and a check that finds the tree it judges missing what an emitter owed",
    ),
    (
        "DW0859",
        &["world/exported-paths"],
        "plan::path (`PlanError::new`: an anchor two places name)",
        "the exported path stops where it meets the ambiguity; a story world's path is built \
         by the check that judges it, and meets the same input there",
    ),
    (
        "DW0872",
        &["world/exported-paths"],
        "plan::path (`PlanError::new`: a crossing with no entry)",
        "the exported path stops where it meets the crossing; a story world's path is built \
         by the check that judges it, and meets the same input there",
    ),
    (
        "DW0873",
        &["world/exported-paths"],
        "plan::path (`PlanError::new`: the spawn leg crosses)",
        "the exported path stops where it meets the leg; a story world's path is built by the \
         check that judges it, and meets the same input there",
    ),
    (
        "DW1142",
        &["world/exported-paths"],
        "plan::path (`PlanError::new`: a party carry crossed)",
        "the exported path stops where it meets the carry; a story world's path is built by \
         the check that judges it, and meets the same input there",
    ),
    (
        "DW0853",
        &["document/validate"],
        "plan::surround::build_surround (`PlanError::new`)",
        "the horizon's ranges are judged on the document; the valley generator restates the \
         fence where it derives the surround, under the same code, for a caller that plans \
         without validating",
    ),
    (
        "DW0855",
        &["document/validate"],
        "plan::surround::build_surround (`PlanError::new`)",
        "a surround with no stated extent is judged on the document; the plan has no rectangle \
         to derive the surround around when it meets one",
    ),
    (
        "DW1146",
        &[
            "document/conditions",
            "document/content",
            "tree/content",
            "world/exported-paths",
        ],
        "plan::path (`PlanError::new`: a place or a block a wait names resolves nowhere)",
        "a name the content writes is judged against the documents and against the built tree; \
         the path stops at a name that resolves to no box or point, where it cannot place the \
         wait",
    ),
    (
        "DW1149",
        &["document/components", "document/content"],
        "sculk::solid_body_frames (`emit::underivable`)",
        "an authored write that reaches a proof is judged on the content; a solid body whose \
         reach nothing bounds is met only once the world is walked, and has no frame to derive",
    ),
];

/// The overlap of the checks' codes and `underivable`: each code, with the
/// ids of the checks that list it, in registry order.
fn overlap<'a>(registry: &[&'a Check], underivable: &[&'a str]) -> Vec<(&'a str, Vec<&'a str>)> {
    let mut out: Vec<(&str, Vec<&str>)> = underivable
        .iter()
        .map(|code| {
            let mut by: Vec<&str> = registry
                .iter()
                .filter(|c| c.codes.contains(code))
                .map(|c| c.id)
                .collect();
            by.sort_unstable();
            (*code, by)
        })
        .filter(|(_, by)| !by.is_empty())
        .collect();
    out.sort_unstable();
    out
}

/// **Every code both a check and a derivation raise is a code of two tiers,
/// stated with why** — red on an overlap the table does not state, on a row
/// the tree no longer has, and on a row whose checks are not the ones that
/// list the code.
#[test]
fn every_code_a_check_and_a_derivation_both_raise_is_stated_with_why() {
    let found = overlap(REGISTRY, UNDERIVABLE);
    let stated: Vec<(&str, Vec<&str>)> = TWO_TIERS
        .iter()
        .map(|(code, by, derivation, why)| {
            assert!(
                !derivation.trim().is_empty() && !why.trim().is_empty(),
                "`{code}` is stated with no derivation or no reason"
            );
            let mut by = by.to_vec();
            by.sort_unstable();
            (*code, by)
        })
        .collect();
    let mut stated_sorted = stated.clone();
    stated_sorted.sort_unstable();
    eprintln!(
        "two-tier binding: {} code(s) of {} in `UNDERIVABLE` are also listed by a check, {} \
         stated",
        found.len(),
        UNDERIVABLE.len(),
        stated.len()
    );
    assert_eq!(
        found, stated_sorted,
        "the codes a check lists that `UNDERIVABLE` also holds (left) are not the ones \
         `TWO_TIERS` states (right)"
    );
    // Not vacuous: a code taken out of `UNDERIVABLE` leaves the overlap, and
    // the table no longer equals it.
    let first = TWO_TIERS[0].0;
    let fewer: Vec<&str> = UNDERIVABLE
        .iter()
        .copied()
        .filter(|c| *c != first)
        .collect();
    assert_ne!(overlap(REGISTRY, &fewer), stated_sorted);
}

/// One declared code of the binary's registry: whether it has an exit tier (a
/// bare `&str` code belongs to a verb with its own exit table).
struct Declared {
    code: String,
    tiered: bool,
}

fn declared() -> Vec<Declared> {
    let o = Command::new(env!("CARGO_BIN_EXE_delvec"))
        .arg("codes")
        .output()
        .expect("delvec codes runs");
    assert!(o.status.success(), "delvec codes failed");
    String::from_utf8(o.stdout)
        .unwrap()
        .lines()
        .map(|l| {
            let v: serde_json::Value = serde_json::from_str(l).expect("a registry row");
            Declared {
                code: v["code"].as_str().unwrap().to_string(),
                tiered: !v["tier"].is_null(),
            }
        })
        .collect()
}

/// The pipeline codes `registry` and `underivable` leave unbound, the exemptions
/// taken off.
fn unbound<'a>(registry: &[&Check], underivable: &[&str], all: &'a [Declared]) -> Vec<&'a str> {
    let held: BTreeSet<&str> = registry
        .iter()
        .flat_map(|c| c.codes.iter().copied())
        .chain(underivable.iter().copied())
        .collect();
    all.iter()
        .filter(|d| {
            d.tiered
                && !held.contains(d.code.as_str())
                && !NO_BENCH.iter().any(|(c, _)| *c == d.code)
                && !DEBT.iter().any(|(c, _)| *c == d.code)
        })
        .map(|d| d.code.as_str())
        .collect()
}

#[test]
fn every_declared_code_is_held_to_a_check_or_to_underivable() {
    let all = declared();
    let ids: BTreeSet<&str> = all.iter().map(|d| d.code.as_str()).collect();
    let listed: usize = REGISTRY.iter().map(|c| c.codes.len()).sum();
    for c in REGISTRY {
        for code in c.codes {
            assert!(
                ids.contains(code),
                "`{}` lists `{code}`, which no declaration names",
                c.id
            );
        }
    }
    for code in UNDERIVABLE {
        assert!(
            ids.contains(code),
            "`UNDERIVABLE` lists `{code}`, which no declaration names"
        );
    }
    for (code, who) in NO_BENCH {
        assert!(
            ids.contains(code),
            "`NO_BENCH` names `{code}`, which no declaration names"
        );
        assert!(
            !REGISTRY.iter().any(|c| c.codes.contains(code)) && !UNDERIVABLE.contains(code),
            "`{code}` is raised by {who} and a check lists it: the exemption is stale"
        );
    }
    for (code, _) in DEBT {
        assert!(
            ids.contains(code),
            "`DEBT` names `{code}`, which no declaration names"
        );
        assert!(
            !REGISTRY.iter().any(|c| c.codes.contains(code)) && !UNDERIVABLE.contains(code),
            "`{code}` is bound now: its debt is paid"
        );
    }
    let pipeline = all.iter().filter(|d| d.tiered).count();
    let unbound = unbound(REGISTRY, UNDERIVABLE, &all);
    let distinct: BTreeSet<&str> = REGISTRY
        .iter()
        .flat_map(|c| c.codes.iter().copied())
        .collect();
    eprintln!(
        "codes binding: {} check(s) listing {listed} code(s) ({} distinct), {} code(s) bound to \
         underivable; of {pipeline} pipeline code(s), {} unbound, {} raised where no bench runs, \
         {} recorded as debt ({} bare verb code(s) outside the pipeline)",
        REGISTRY.len(),
        distinct.len(),
        UNDERIVABLE.len(),
        unbound.len(),
        NO_BENCH.len(),
        DEBT.len(),
        all.len() - pipeline,
    );
    assert!(
        unbound.is_empty(),
        "{} declared code(s) are raised by no check and by no derivation: {unbound:?}",
        unbound.len()
    );
    assert!(!REGISTRY.is_empty() && listed > 0 && !UNDERIVABLE.is_empty());
}

/// The binding is not vacuous: take the check that lists the most codes out of
/// the registry and the codes only it lists are unbound, exactly those; take
/// every check out and every pipeline code is.
#[test]
fn a_check_left_out_leaves_its_codes_unbound() {
    let all = declared();
    let victim = REGISTRY
        .iter()
        .max_by_key(|c| c.codes.len())
        .expect("a registry");
    let rest: Vec<&Check> = REGISTRY
        .iter()
        .copied()
        .filter(|c| !std::ptr::eq(*c, *victim))
        .collect();
    let others: BTreeSet<&str> = rest
        .iter()
        .flat_map(|c| c.codes.iter().copied())
        .chain(UNDERIVABLE.iter().copied())
        .collect();
    let only: BTreeSet<&str> = victim
        .codes
        .iter()
        .copied()
        .filter(|c| {
            !others.contains(c)
                && !NO_BENCH.iter().any(|(n, _)| n == c)
                && !DEBT.iter().any(|(n, _)| n == c)
        })
        .collect();
    let got: BTreeSet<&str> = unbound(&rest, UNDERIVABLE, &all).into_iter().collect();
    assert!(
        !only.is_empty(),
        "`{}` lists a code no other check lists",
        victim.id
    );
    assert_eq!(got, only, "leaving out `{}`", victim.id);
    let none: Vec<&Check> = Vec::new();
    assert_eq!(
        unbound(&none, &[], &all).len(),
        all.iter().filter(|d| d.tiered).count() - NO_BENCH.len() - DEBT.len(),
        "with no check and no stop, every pipeline code is unbound"
    );
}

/// What stops a derivation is a validity code (spec-0151 §3).
#[test]
fn every_underivable_code_is_of_the_validity_kind() {
    let o = Command::new(env!("CARGO_BIN_EXE_delvec"))
        .arg("codes")
        .output()
        .unwrap();
    let rows: Vec<serde_json::Value> = String::from_utf8(o.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    for code in UNDERIVABLE {
        let row = rows
            .iter()
            .find(|r| r["code"] == *code)
            .unwrap_or_else(|| panic!("`{code}` is undeclared"));
        assert_eq!(row["kind"], "validity", "`{code}` stops a derivation");
    }
}
