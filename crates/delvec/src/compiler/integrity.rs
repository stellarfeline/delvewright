//! Build integrity of the emitted call graph — no `function <ns>:<name>` the
//! compiler writes may point at a function the compiler never wrote (`DW0497`).
//!
//! ## The defect class this closes
//!
//! Emission has two halves for almost every verb: the **call site** (compiled
//! from the effect tree, wherever the author put the verb) and the **machinery**
//! (compiled from a per-feature registration walk). When those two walks
//! disagree about what exists, the call site still emits — vanilla resolves an
//! unknown function to nothing at all, with no log line a player or a bot would
//! see — and the feature silently does not happen.
//!
//! The island's round-21 build is the canonical instance. `wave/storm-surf` was
//! fired from a top-level effect chain and got its full support machinery;
//! `wave/storm-shore` and `wave/storm-fire` were fired from step 7 of a
//! `sequence`, and the wave-machinery emitter — which registered only waves
//! reachable from top-level chains — produced nothing for them. `seq_under_ram`
//! still shipped `function nobodys-cave-island:spawn_storm_shore`. Two of three
//! storm waves never spawned. Every build-tier proof was green; the only thing
//! that noticed was the compiler's own generated census PackTest, because it
//! walks `waves[]` rather than the effect tree, and it failed on a *server*,
//! four minutes into a ladder run, with `Expected #wcen_d to have a score`.
//!
//! That gap is not about waves. It is about any emitter whose call walk and
//! machinery walk are two different pieces of code, and it is decidable from the
//! finished tree with no knowledge of the feature at all: **a call must have a
//! callee**. So this check is deliberately feature-blind. It runs last, over the
//! bytes that ship, in the same family as the affordance-hardware self-check
//! ([`crate::compiler::affordance`]) and the exported-waypoint self-check — a proof that
//! judges commands, not intent.
//!
//! ## Scope
//!
//! * **The campaign's own namespace only.** `function minecraft:…` (or any other
//!   pack's namespace) targets a tree this compiler does not emit and cannot
//!   reason about; it is never this diagnostic's business.
//! * **Functions, not function tags.** `function #<ns>:<tag>` names a tag, whose
//!   membership is a separate artifact; the `#` form is skipped.
//! * **Tiered resolution.** The shipped `datapack/` is what a delve image
//!   contains (ADR-0010), so a shipped function may only call shipped functions
//!   — a shipped call into `packtest-datapack/` or `creator-datapack/` resolves
//!   in CI and dangles in the player's world, which is the same bug wearing a
//!   different hat. The two overlays load *beside* the shipped pack, so their
//!   own functions may call either their own tier or the shipped one. The
//!   PackTest server also loads the creator overlay (its suite proves the hand
//!   camera, spec-0069), so a PackTest body may call a creator function; a
//!   creator function never calls into the PackTest suite, which a playtest
//!   server does not load.

use crate::compiler::commands::CommandTree;
use crate::compiler::failure::Failure;
use delvewright_dsl::{DwCode, ExitTier};
use std::collections::{BTreeMap, BTreeSet};

delvewright_dsl::dw_code! {
    /// `DW0497`: an emitted `function <ns>:<name>` call whose target function is not
    /// in the emitted tree.
    ///
    /// Build-tier (exit 3). The call compiles, the datapack loads, and the verb
    /// simply never happens — the failure shape that cost the island round 21 two of
    /// its three storm waves.
    pub const DW_DANGLING_FUNCTION_CALL: DwCode = DwCode::new("DW0497", ExitTier::Build, Kind::Validity);
}

/// Which emitted datapack a function belongs to. Determines what it may call:
/// the shipped pack ships alone, the overlays ship beside it.
///
/// Shared with [`crate::compiler::seeding`], the other feature-blind proof read off the
/// finished tree: the tier a body ships in is a fact about the build output, not
/// about either check, so both read it from here rather than each keeping a copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Tier {
    /// `datapack/` — the delve itself (ADR-0010).
    Shipped,
    /// `packtest-datapack/` — the generated PackTest overlay (validation only).
    PackTest,
    /// `creator-datapack/` — the playtest-only creator overlay (spec-0006).
    Creator,
}

impl Tier {
    /// The tier a build-output path belongs to, or `None` for a non-datapack
    /// artifact (`server/`, `critical-path.json`, the resource pack, …).
    pub(crate) fn of(path: &str) -> Option<Tier> {
        match path.split_once('/')?.0 {
            "datapack" => Some(Tier::Shipped),
            "packtest-datapack" => Some(Tier::PackTest),
            "creator-datapack" => Some(Tier::Creator),
            _ => None,
        }
    }

    /// Whether a caller in `self` may resolve a call against a callee in `other`.
    fn may_call(self, other: Tier) -> bool {
        self == other
            || other == Tier::Shipped
            || (self == Tier::PackTest && other == Tier::Creator)
    }
}

/// One `function <ns>:<name>` reference found in an emitted body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallSite {
    /// The unqualified name the call targets (`spawn_storm_shore`).
    pub target: String,
    /// 1-based line number within the calling function's body.
    pub line: usize,
    /// The whole command, trimmed — so the message shows what actually ships.
    pub command: String,
}

/// Every internal (`<ns>:`) function call in one function body, in line order.
///
/// Read off the walk ([`CommandTree::parse_line`]): every argument the pinned
/// tree parses with `minecraft:function` — `function`, `schedule function`,
/// `execute if|unless function`, at any depth of `execute … run` and `return
/// run`, on a macro line too. So the word inside a `tellraw` payload or a
/// quoted string is never a call, and no call form is missed because nobody
/// wrote it down. A function tag (`#ns:tag`) is not a function, and a line the
/// tree does not parse (a PackTest-only command) calls nothing. A macro
/// argument (`$function ns:x_$(k)`) names its function at run time, so it is
/// not a name this check can resolve and is not read. Where a line has more
/// than one parse, the calls of every parse are read, once each.
pub fn call_sites(ns: &str, body: &str) -> Vec<CallSite> {
    let tree = CommandTree::pinned();
    let mut out = Vec::new();
    for (i, raw) in body.lines().enumerate() {
        let Ok(parses) = tree.parse_line(raw) else {
            continue;
        };
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for parse in &parses {
            for named in parse.functions_named() {
                // `function #ns:tag` names a function TAG, not a function; a
                // macro argument names nothing until it runs.
                if named.starts_with('#') || named.contains("$(") {
                    continue;
                }
                let Some((arg_ns, name)) = named.split_once(':') else {
                    continue;
                };
                if arg_ns != ns || !seen.insert(named) {
                    continue;
                }
                out.push(CallSite {
                    target: name.to_string(),
                    line: i + 1,
                    command: raw.trim().to_string(),
                });
            }
        }
    }
    out
}

/// The name a `function <ns>:<name>` call would use to reach this artifact, or
/// `None` if the artifact is not a callable function.
///
/// Callable bodies live under `data/<ns>/function/**`; a PackTest `test/` body is
/// a *caller* the test runner drives, never something another function can call.
fn callable_name(path: &str) -> Option<&str> {
    path.rsplit_once("/function/")?
        .1
        .strip_suffix(".mcfunction")
}

/// Prove the emitted call graph is closed (`DW0497`).
///
/// `functions` maps an emitted `.mcfunction` **artifact path** to its body — the
/// build output's own key, so nothing can collide and be silently dropped (which
/// would be this very defect class, inside its own check). This is the
/// unit-testable core: [`check_tree`] is it, applied to a finished build.
///
/// Iteration is over `BTreeMap`/`BTreeSet` throughout, so the reported fix list
/// is byte-stable across runs (ADR-0006).
pub fn check_functions(ns: &str, functions: &BTreeMap<String, String>) -> Result<(), Failure> {
    check_calls(ns, functions, |_| true)
}

/// [`check_functions`], judging the call sites of the artifacts `judged`
/// admits and resolving against every artifact.
fn check_calls(
    ns: &str,
    functions: &BTreeMap<String, String>,
    judged: impl Fn(&str) -> bool,
) -> Result<(), Failure> {
    // The callable set per tier, keyed by the name a `function ns:<name>` uses.
    let mut emitted: BTreeMap<Tier, BTreeSet<&str>> = BTreeMap::new();
    for path in functions.keys() {
        if let Some(tier) = Tier::of(path)
            && let Some(name) = callable_name(path)
        {
            emitted.entry(tier).or_default().insert(name);
        }
    }
    let resolves = |from: Tier, target: &str| {
        emitted
            .iter()
            .any(|(t, names)| from.may_call(*t) && names.contains(target))
    };

    let mut dangling: Vec<String> = Vec::new();
    for (path, body) in functions {
        let Some(tier) = Tier::of(path) else {
            continue;
        };
        if !judged(path) {
            continue;
        }
        for site in call_sites(ns, body) {
            if resolves(tier, &site.target) {
                continue;
            }
            // The artifact path, not the bare name: it identifies the calling
            // function AND the tier it ships in, which is half the answer to
            // "which emitter forgot to register what".
            dangling.push(format!(
                "`{path}` line {}: `{}` — no function `{ns}:{}` is emitted",
                site.line, site.command, site.target
            ));
        }
    }
    if dangling.is_empty() {
        return Ok(());
    }
    Err(Failure {
        code: DW_DANGLING_FUNCTION_CALL,
        message: format!(
            "the emitted datapack calls {n} function(s) it never emits — each call \
             loads without error and does nothing at all, so the verb behind it \
             simply never happens (the island round-21 defect: two of three storm \
             waves were fired from a `sequence` step, the wave-machinery emitter \
             registered only top-level sites, and `function <ns>:spawn_…` shipped \
             pointing at nothing). This is a compiler defect, not content: an \
             emitter's call walk and its machinery walk have gone out of \
             agreement. Fix the emitter so both derive from one traversal — never \
             silence this by deleting the call site.\n{list}",
            n = dangling.len(),
            list = dangling.join("\n"),
        ),
    })
}

/// [`check_functions`] over a finished build output.
///
/// Reads every emitted `.mcfunction` — including the PackTest overlay's `test/`
/// bodies, which are call sites too (the island's generated census test called
/// the very machinery that was missing) — and resolves against every
/// `<tier>/data/<ns>/function/**` name the tree ships. An authored function is
/// a callee and never a call site ([`crate::compiler::finished::INTEGRITY`]):
/// `DW1148` judges its calls.
pub fn check_tree(
    ns: &str,
    out: &BTreeMap<String, Vec<u8>>,
    authored: &crate::compiler::finished::Authored,
) -> Result<(), Failure> {
    let mut functions: BTreeMap<String, String> = BTreeMap::new();
    for (path, bytes) in out {
        if Tier::of(path).is_none() {
            continue;
        }
        let Ok(body) = std::str::from_utf8(bytes) else {
            continue;
        };
        if path.ends_with(".mcfunction") {
            functions.insert(path.clone(), body.to_string());
        } else if let Some(call) = advancement_reward_call(path, body) {
            functions.insert(path.clone(), call);
        }
    }
    check_calls(ns, &functions, |p| {
        crate::compiler::finished::INTEGRITY.judges(authored, p)
    })
}

/// An advancement's `rewards.function` as the call it is, or `None` for any
/// other artifact.
///
/// An advancement reward is a call site like any `function <ns>:<name>` line:
/// vanilla runs it when the advancement is granted, and resolves an unknown
/// name to nothing, silently. So the reward is read here as the one-line body
/// `function <reward>` under the advancement's own path, and the same
/// resolution judges it — a kill advancement whose reward was never emitted is
/// a dangling call, not a different defect.
fn advancement_reward_call(path: &str, body: &str) -> Option<String> {
    if !path.ends_with(".json") || !path.contains("/advancement/") {
        return None;
    }
    let value: serde_json::Value = serde_json::from_str(body).ok()?;
    let reward = value.get("rewards")?.get("function")?.as_str()?;
    Some(format!("function {reward}\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
        entries
            .iter()
            .map(|(p, b)| (p.to_string(), b.to_string()))
            .collect()
    }

    #[test]
    fn a_closed_graph_passes() {
        let m = tree(&[
            (
                "datapack/data/isle/function/tick.mcfunction",
                "execute as @a run function isle:cp_respawn_check\n",
            ),
            (
                "datapack/data/isle/function/cp_respawn_check.mcfunction",
                "say ok\n",
            ),
        ]);
        assert!(check_functions("isle", &m).is_ok());
    }

    #[test]
    fn a_shipped_function_may_not_call_the_packtest_overlay() {
        let m = tree(&[
            (
                "datapack/data/isle/function/tick.mcfunction",
                "function isle:pt_camp_drive\n",
            ),
            (
                "packtest-datapack/data/isle/function/pt_camp_drive.mcfunction",
                "say fixture\n",
            ),
        ]);
        let e = check_functions("isle", &m).expect_err("the shipped pack ships alone");
        assert_eq!(e.code, "DW0497");
    }

    #[test]
    fn a_packtest_function_may_call_the_shipped_pack() {
        let m = tree(&[
            (
                "datapack/data/isle/function/spawn_x.mcfunction",
                "say mobs\n",
            ),
            (
                "packtest-datapack/data/isle/test/wave_census.mcfunction",
                "function isle:spawn_x\n",
            ),
        ]);
        assert!(check_functions("isle", &m).is_ok());
    }

    /// A PackTest `test/` body is a caller, never a callee: nothing may reach it
    /// with `function <ns>:<name>`, because it is not registered as a function.
    #[test]
    fn a_packtest_test_body_is_not_callable() {
        let m = tree(&[
            (
                "packtest-datapack/data/isle/function/pt_drive.mcfunction",
                "function isle:wave_census\n",
            ),
            (
                "packtest-datapack/data/isle/test/wave_census.mcfunction",
                "say fixture\n",
            ),
        ]);
        let e = check_functions("isle", &m).expect_err("a test body is not a function");
        assert_eq!(e.code, "DW0497");
    }

    /// The PackTest server loads the creator overlay, and a playtest server does
    /// not load the suite: the call resolves one way only.
    #[test]
    fn the_suite_may_call_the_overlay_and_not_the_other_way() {
        let m = tree(&[
            (
                "packtest-datapack/data/isle/test/camera.mcfunction",
                "execute at @s run function isle:creator/camera/cam\n",
            ),
            (
                "creator-datapack/data/isle/function/creator/camera/cam.mcfunction",
                "say stamp\n",
            ),
        ]);
        assert!(check_functions("isle", &m).is_ok());
        let m = tree(&[
            (
                "creator-datapack/data/isle/function/creator/tick.mcfunction",
                "function isle:pt_drive\n",
            ),
            (
                "packtest-datapack/data/isle/function/pt_drive.mcfunction",
                "say drive\n",
            ),
        ]);
        let e = check_functions("isle", &m).expect_err("the overlay cannot reach the suite");
        assert_eq!(e.code, "DW0497");
    }

    /// The call forms the walk reads: `execute if function` runs its function,
    /// so it is a call; a macro argument names nothing until it runs; a word in
    /// a chat payload is never a call.
    #[test]
    fn every_function_argument_is_a_call_and_nothing_else_is() {
        let body = "execute if function isle:a run say hi\n\
                    $function isle:b_$(k)\n\
                    $execute as @a run function isle:c\n\
                    tellraw @a {\"text\":\"run function isle:d\"}\n\
                    say function isle:e\n\
                    return run function isle:f\n";
        let targets: Vec<String> = call_sites("isle", body)
            .into_iter()
            .map(|c| c.target)
            .collect();
        assert_eq!(targets, vec!["a", "c", "f"]);
    }

    #[test]
    fn a_comment_naming_a_function_is_not_a_call() {
        let m = tree(&[(
            "datapack/data/isle/function/tick.mcfunction",
            "# function isle:not_a_call\n",
        )]);
        assert!(check_functions("isle", &m).is_ok());
    }

    /// **An authored function is a callee and never a call site**
    /// (spec-0144 §2, `finished::INTEGRITY`): an emitted call to an authored
    /// function resolves; an authored call to nothing is `DW1148`'s, so this
    /// check does not judge it; the same call in an emitted file is `DW0497`.
    #[test]
    fn an_authored_function_is_resolved_against_and_not_judged() {
        let mine = "datapack/data/isle/function/mine.mcfunction";
        let ledger = serde_json::to_vec(&serde_json::json!({
            "rows": [{ "file": "content/function/mine.mcfunction", "ships_at": mine }]
        }))
        .unwrap();
        let mut out: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        out.insert(
            "datapack/data/isle/function/tick.mcfunction".to_string(),
            b"function isle:mine\n".to_vec(),
        );
        out.insert(mine.to_string(), b"function isle:nowhere\n".to_vec());
        let none = crate::compiler::finished::Authored::default();
        assert_eq!(check_tree("isle", &out, &none).unwrap_err().code, "DW0497");
        out.insert(
            crate::compiler::authored::content::LEDGER.to_string(),
            ledger,
        );
        let authored = crate::compiler::finished::Authored::of(&out);
        assert!(check_tree("isle", &out, &authored).is_ok());
    }
}
