//! Deep quest/objective reachability analysis (ADR-0005 static layer, exit 2).
//!
//! This is the compiler's *semantic* reachability, distinct from the DSL's
//! *structural* stage-4 check (`DW0132`, convergent-sink). It merges the stage-5
//! trigger graph, intra-quest objective `after` ordering, and the stage-6
//! dialogue graph into one model and asks: can the finale actually complete —
//! and is the path it proves one a real player can walk?
//!
//! ## Model
//!
//! The reachability fixpoint itself lives in [`crate::compiler::flow`], which solves it
//! **per branch world** over a producer model that is conditional on its gating
//! context (flag gates, dialogue-branch XOR, reaction bundles). This module is
//! the diagnostic surface over that model:
//!
//! - A quest is **active** if triggered by `campaign-start`, or by
//!   `quest-complete(X)` where X can complete — in some world.
//! - An objective is **completable** if, in some world, its quest is active, all
//!   its `after` prerequisites are completable, its `requires_flags` are all
//!   producible, and its type is satisfiable (`talk-to`: a completing dialogue
//!   option is reachable from its NPC's tree `root` through options whose own
//!   gates are satisfied, and is that world's selected branch alternative).
//! - A quest **completes** if it is active and every objective is completable.
//! - The finale is reachable iff the finale quest completes in some world.
//! - The **exported critical path** is one world's playthrough, and it must
//!   replay legally step by step (`DW0204`).
//!
//! The lighting gate (`DW0210`/`DW0211`) is not here: it belongs to the
//! compiler's assembled-world light model ([`crate::compiler::light`], spec-0010),
//! which measures real light over the placed geometry (per-seam, sealed-cavity
//! aware).
//!
//! ## Codes (`DW02xx`)
//!
//! | Code | Meaning |
//! |------|---------|
//! | `DW0201` | Finale quest can never complete (unreachable finale). |
//! | `DW0202` | Quest can never be triggered (unreachable / dead quest). |
//! | `DW0203` | Objective can never be completed (deadlock — e.g. an `after` chain that can't be satisfied). |
//! | `DW0204` | The exported critical path is not a coherent single-branch playthrough. |
//! | `DW0210`/`DW0211` | Assembled-light gate — see [`crate::compiler::light`]. |
//! | `DW0358` | A declared `min_players: n` (n ≥ 2) has no n-agent division of labour. |
//!
//! ## Party size (spec-0018)
//!
//! Completability is proven with **`min_players` agents**. For the default
//! `min_players: 1` that is exactly the proof above — a party of one is legal,
//! and every pre-spec-0018 campaign keeps its verdict byte-for-byte. For a
//! declared mandatory-n design the same playthrough is additionally required to
//! contain an AND-join the party can actually split n ways
//! ([`crate::compiler::flow::Flow::divide`]).
//!
//! ## Optional participation
//!
//! The owner's contract — *the mainline must be completable with zero optional
//! participation* — is proven on the critical path by `DW0204`: a mainline
//! objective gated on a flag only off-path content sets is not a playthrough.
//! The order half needs no rule (spec-0093 §6.3): every objective driver,
//! the dialogue button included, is emitted under the objective's own pending
//! guard, so a beat cannot be completed before the beats it declares `after`.

use delvewright_dsl::{AnchorRegistry, Campaign, Diagnostic, Objective};

use crate::compiler::flow::Flow;

/// Stable analysis codes.
pub mod codes {
    use delvewright_dsl::{DwCode, ExitTier};

    delvewright_dsl::dw_code! {
        /// Finale quest can never complete.
        pub const FINALE_UNREACHABLE: DwCode = DwCode::new("DW0201", ExitTier::Analysis, Kind::Claim(Claim::Completable));
    }
    delvewright_dsl::dw_code! {
        /// Quest can never be triggered.
        pub const QUEST_UNREACHABLE: DwCode = DwCode::new("DW0202", ExitTier::Analysis, Kind::Claim(Claim::Completable));
    }
    delvewright_dsl::dw_code! {
        /// Objective can never be completed (deadlock).
        pub const OBJECTIVE_DEADLOCK: DwCode = DwCode::new("DW0203", ExitTier::Analysis, Kind::Claim(Claim::Attainable));
    }
    /// The exported critical path is not a walkable playthrough.
    pub const PATH_INCOHERENT: DwCode = crate::compiler::flow::DW_PATH_INCOHERENT;
    delvewright_dsl::dw_code! {
        /// A declared `min_players: n` has no n-agent division of labour (spec-0018).
        pub const PARTY_UNDIVIDABLE: DwCode = DwCode::new("DW0358", ExitTier::Build, Kind::Claim(Claim::Completable));
    }
    // DW0210 (dark-area mitigation) is declared in `crate::compiler::light`
    // (spec-0010), measured over the assembled world.
}

/// Run reachability analysis. Returns `DW02xx` diagnostics (sorted); empty means
/// the finale and every quest/objective are reachable in at least one branch
/// world, and the exported critical path replays as a legal playthrough.
pub fn analyze_campaign(c: &Campaign, prefabs: &dyn AnchorRegistry) -> Vec<Diagnostic> {
    let quests = &c.quests.content.quests;
    let flow = Flow::new(c);
    let active = flow.any_active();
    let completable = flow.any_completable();
    let completed = flow.any_completed();

    let mut diags = Vec::new();
    // spec-0145 §7: the quests no world completes, and the consumers of theirs
    // a condition the proof cannot lean on shuts — the cause DW0201 and DW0202
    // name, through the one sentence.
    let uncompleted: std::collections::BTreeSet<String> = quests
        .iter()
        .map(|q| q.id.as_str().to_string())
        .filter(|q| !completed.contains(q.as_str()))
        .collect();
    let shut_upstream = crate::compiler::condition::shut_cause_of_quests(c, &uncompleted);

    // The layout graph's reachability proofs (`DW0816` / `DW0817` / `DW0819`)
    // are not raised here. This pass runs only on a campaign that validates, and
    // a campaign at the graph step carries `DW0150` by construction (the plan is
    // written and stage 5 is not), so a proof here would not run at the step it
    // exists for. They run in `dsl::layout::check`, which `delvec validate` goes
    // through, at one call site (`delvewright_dsl::layout::reachability`);
    // `analyze` and `build` both validate first, so a graph fault cannot reach a
    // built world.

    // DW0202: quests never activated, in any world.
    for (i, q) in quests.iter().enumerate() {
        if !active.contains(q.id.as_str()) {
            diags.push(Diagnostic::new(
                codes::QUEST_UNREACHABLE,
                "quests",
                format!("/content/quests/{i}"),
                format!(
                    "quest `{}` can never be triggered — its `quest-complete` trigger names a \
                     quest that itself never completes (a dead branch). Point the trigger at a \
                     completable quest, or make the source quest completable{shut_upstream}",
                    q.id
                ),
            ));
        }
    }

    // DW0203: objectives in active quests that never become completable.
    for (qi, q) in quests.iter().enumerate() {
        if !active.contains(q.id.as_str()) {
            continue; // covered by DW0202
        }
        for (oi, obj) in q.objectives.iter().enumerate() {
            if !completable.contains(obj.id().as_str()) {
                let why = match obj {
                    Objective::TalkTo { npc, .. } => {
                        format!(
                            "no dialogue option reachable from `{npc}`'s root fires \
                             `complete-objective` for it in any branch of the campaign (or its \
                             prerequisites are unsatisfiable) — add a reachable completing \
                             option, or satisfy the blocking `after`/`requires_flags` \
                             prerequisite"
                        )
                    }
                    _ => "its `after` prerequisites or `requires_flags` can never all be \
                          satisfied in one branch of the campaign — break the unsatisfiable \
                          chain, or produce the gating flag from a producer reachable on the \
                          same branch (a `set-flag` gated on the very flag it sets, or one \
                          nested in an `on_caught`/`on_respawn` reaction bundle, is not a \
                          producer)"
                        .to_string(),
                };
                // spec-0145 §7: each consumer that would have set a flag this
                // objective needs, and is shut by a condition.
                let needs: std::collections::BTreeSet<String> = obj
                    .gate()
                    .to_act(delvewright_dsl::Conditions::of(c))
                    .requires_flags()
                    .iter()
                    .map(|f| f.as_str().to_string())
                    .collect();
                let shut = format!(
                    "{}{}",
                    crate::compiler::condition::shut_sentence(
                        &crate::compiler::condition::shut_producers(c, &needs),
                    ),
                    crate::compiler::condition::stated_sentence(c, &needs)
                );
                diags.push(Diagnostic::new(
                    codes::OBJECTIVE_DEADLOCK,
                    "quests",
                    format!("/content/quests/{qi}/objectives/{oi}"),
                    format!(
                        "objective `{}` can never be completed: {why}{shut}",
                        obj.id()
                    ),
                ));
            }
        }
    }

    // DW0201: the finale never completes, in any world.
    let finale = c.quest_plan.content.finale.as_str();
    let mut critical_ok = false;
    if !completed.contains(finale) {
        diags.push(Diagnostic::new(
            codes::FINALE_UNREACHABLE,
            "quest-plan",
            "/content/finale",
            format!(
                "finale quest `{finale}` can never complete (deep reachability) — some objective \
                 on the finale's completion path is unreachable. Look for the accompanying \
                 `DW0202`/`DW0203` on the blocking quest/objective and fix that; the finale \
                 clears once every quest on its `depends_on` chain can complete{shut_upstream}"
            ),
        ));
    } else {
        // DW0204: the path the compiler would export must replay as a legal
        // playthrough — every step activatable and completable at its position,
        // `campaign-complete` exactly at the end.
        let path = flow.playthrough();
        if let Err(f) = flow.replay(&path) {
            // spec-0145 §7: the consumers of the failing step's quest a
            // condition the proof cannot lean on shuts.
            let at: std::collections::BTreeSet<String> = path
                .steps
                .iter()
                .find(|s| s.objective == f.objective)
                .map(|s| s.quest.clone())
                .into_iter()
                .collect();
            let shut = crate::compiler::condition::shut_cause_of_quests(c, &at);
            diags.push(Diagnostic::new(
                codes::PATH_INCOHERENT,
                "quests",
                "/content/quests".to_string(),
                format!("{}{shut}", f.message()),
            ));
        } else {
            critical_ok = true;
            // ... and every item a step presents reaches the party's hands on
            // the path before it (`Flow::item_debts`).
            for (i, why) in flow.item_debts(&path) {
                diags.push(Diagnostic::new(
                    codes::PATH_INCOHERENT,
                    "quests",
                    objective_path(c, &path.steps[i].objective),
                    format!(
                        "the exported critical path is not a playthrough any player can walk: \
                         {why}. {ITEM_SUPPLY_REMEDY}"
                    ),
                ));
            }
            // DW0358 (spec-0018): completability is proven with `min_players`
            // agents. n = 1 is the single-agent proof just made; n >= 2 must also
            // admit a real division of labour on that same playthrough.
            let n = crate::compiler::plan::min_players(c) as usize;
            if n >= 2
                && let Err(f) = flow.divide(&path, n)
            {
                diags.push(Diagnostic::new(
                    codes::PARTY_UNDIVIDABLE,
                    "world",
                    "/content/min_players".to_string(),
                    f.message(),
                ));
            }
        }
        // DW0204 quantifies over every path the build exports. Each reachable
        // branch's own world path (`validation/world-path-<k>.json`) is walked by
        // the world runs exactly as the critical path is walked by the bot ladder, so
        // it replays under the same rule: every step legal at its position and
        // `campaign-complete` at its final step, never with objective steps ahead.
        // The worlds are the ones the export walks: `branch::realize` over the same
        // deterministic `Flow`.
        for r in crate::compiler::branch::realize(c) {
            let Some(w) = r.world else { continue };
            if let Err(f) = flow.replay(&flow.story_playthrough(w)) {
                diags.push(Diagnostic::new(
                    codes::PATH_INCOHERENT,
                    "quests",
                    "/content/quests".to_string(),
                    f.message_on(&format!(
                        "branch `{}`'s exported path (`validation/world-path-{w}.json`)",
                        r.branch.id
                    )),
                ));
            }
        }
        // ... and every story world's path performs what it reads: a flag a
        // step reads, or the option its selection chose, that no act the world
        // performs can pay on its path (`Flow::story_debts`) is a walk nobody
        // can make, whichever world exports it.
        let story = flow.story();
        for (k, run) in story.runs.iter().enumerate() {
            if run.incoherent.is_some() {
                continue;
            }
            for (i, why) in flow.item_debts(&run.playthrough) {
                diags.push(Diagnostic::new(
                    codes::PATH_INCOHERENT,
                    "quests",
                    objective_path(c, &run.playthrough.steps[i].objective),
                    format!(
                        "world/{k}'s exported path (`validation/world-path-{k}.json`) is not a \
                         playthrough any player can walk: {why}. {ITEM_SUPPLY_REMEDY}"
                    ),
                ));
            }
            for why in &run.unpaid {
                diags.push(Diagnostic::new(
                    codes::PATH_INCOHERENT,
                    "quests",
                    "/content/quests".to_string(),
                    format!(
                        "world/{k}'s exported path (`validation/world-path-{k}.json`) is not a \
                         playthrough any player can walk: {why}. A story world's path performs \
                         every act the flags it reads come from — the trigger, the dialogue \
                         option, the purchase — so each must be performable on it before the \
                         step that reads it: give the act a producer of its own gate on the \
                         path, or move the reading behind one"
                    ),
                ));
            }
        }
    }

    // spec-0147 §4.2: every play is performed by an exported path (`DW1161`),
    // and every `when` trigger a path performs is paid by a play performable
    // in front of it (`DW0204`).
    if completed.contains(finale) {
        diags.extend(crate::compiler::play::judge_performances(c, &flow, critical_ok).0);
    }

    // DW0210 belongs to the assembled-world light model (`crate::compiler::light`,
    // spec-0010), not to this pass. This pass does not read `prefabs`.
    let _ = prefabs;

    diags.sort_by(|a, b| (&a.code, &a.path).cmp(&(&b.code, &b.path)));
    // spec-0151 §8: a report whose intent the campaign declares refuses.
    delvewright_dsl::under_intents(&mut diags, &c.world.content.declared_intents());
    diags
}

/// The remedy every `DW0204` an unsupplied presented item raises states.
const ITEM_SUPPLY_REMEDY: &str = "A step that presents an item is walked by a party that has \
    been handed it on the same path: put a `collect` of the item, or a `give-item` in a bundle \
    the path fires, in front of the step, or add it to every class's kit";

/// The stage-5 JSON pointer of an objective, so a diagnostic points at the beat
/// itself rather than at the document.
pub fn objective_path(c: &Campaign, objective: &str) -> String {
    for (qi, q) in c.quests.content.quests.iter().enumerate() {
        for (oi, o) in q.objectives.iter().enumerate() {
            if o.id().as_str() == objective {
                return format!("/content/quests/{qi}/objectives/{oi}");
            }
        }
    }
    "/content/quests".to_string()
}
