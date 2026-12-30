use super::*;

/// The campaign mechanism test: the whole objective -> quest -> campaign chain,
/// driven on one pinned dummy (one coherent drive, or one per branch phase).
pub(super) fn emit_campaign_packtest(
    plan: &Plan,
    out: &mut BuildOutput,
    moves: &[crate::compiler::nav::MovePlan],
    actor_moves: &[crate::compiler::nav::ActorMovePlan],
    paths: &[crate::compiler::nav::ProvenPath],
) {
    let ns = &plan.namespace;
    let c = plan.campaign;
    // The completion objective + value the critical path asserts on.
    let (comp_obj, comp_val) = plan
        .critical_path
        .iter()
        .find_map(|s| match s {
            Step::AssertComplete { objective, value } => Some((objective.clone(), *value)),
            _ => None,
        })
        .unwrap_or_else(|| ("dw.campaign".to_string(), 1));

    // Mechanism test: on a dummy player, run the real generated init, activate the
    // campaign-start quests (as class selection does), drive each objective's
    // generated completion function (as the dialog `/trigger` and the reach
    // proximity check do), then assert the completion objective is set. This
    // proves the compiler's objective -> quest -> campaign chain end to end
    // without needing dialog-UI clicks or bot movement (verified live: passes on
    // Fabric + PackTest 2.4.0).
    //
    // Two structural facts of the campaign shape the template (the-wake):
    //
    //   * `campaign-complete` may sit at any nesting depth (spec-0025 / DW0481) —
    //     the-wake schedules it 250t into its closing `sequence`. A same-tick
    //     `assert` after the drive is then structurally unreachable ("got 0 on
    //     tick 0"), so a campaign whose ending has a scheduled tail must AWAIT
    //     the completion objective, with the timeout sized by the tail the
    //     emitter itself scheduled.
    //   * Declared `branch_points` make some terminal objectives mutually
    //     exclusive: driving every objective in one pass reaches a state no
    //     playthrough can (both endings fired in one tick). A branch campaign
    //     therefore drives one coherent per-branch path per phase, serialized
    //     through the vanilla scheduler.
    //
    // Both shapes open with the SAME full progression re-baseline
    // ([`campaign_progression_baseline`]) — see that function for the defect
    // that cost this its own intermittent red.
    let (pin, sel) = pin_dummy("dw_t_camp");
    let party = plan::PARTY;
    let branches: Vec<crate::compiler::branch::RealizedBranch> =
        crate::compiler::branch::realize(c)
            .into_iter()
            .filter(|r| r.world.is_some())
            .collect();
    if branches.is_empty() {
        // No declared branch points (or nothing reachable — already DW0482):
        // one coherent drive over every objective, exactly as before.
        let quests: BTreeSet<&str> = c
            .quests
            .content
            .quests
            .iter()
            .map(|q| q.id.as_str())
            .collect();
        let tail = quests_ending_tail(c, &quests, moves, actor_moves);
        // Baseline + drive. The baseline is the WHOLE progression surface
        // ([`campaign_progression_baseline`]), not just the score this template
        // asserts: the chain it drives is guarded, so a term a sibling left set
        // silently turns the drive into a no-op. spec-0018: the whole chain is
        // PARTY state, so the baseline, the activation and the assert all address
        // `#party`; the dummy is still what DRIVES it (`execute as {sel} run …`),
        // which is exactly the multiplayer claim — one player's action advances
        // the party.
        let mut drive: Vec<String> = campaign_world_baseline(plan);
        drive.extend(campaign_progression_baseline(c, &comp_obj));
        let drives: Vec<plan::Drive> = c
            .quests
            .content
            .quests
            .iter()
            .flat_map(|q| &q.objectives)
            .map(|o| plan::Drive::Objective {
                id: o.id().as_str().to_string(),
                flags: Vec::new(),
            })
            .collect();
        drive.extend(plan::establish(ns, &sel, &drives));
        let mut body: Vec<String> = Vec::new();
        body.push(format!(
            "#> {}: objective completions set {comp_obj} (Delvewright mechanism test)",
            artifact_title(c)
        ));
        body.push("# @dummy".to_string());
        // The baseline + drive live in `pt_camp_drive`, a suite `function/`
        // called on the drive tick, in BOTH shapes — the scheduled-ending one
        // because its template spans ticks, and the synchronous one because of
        // the pair below.
        //
        // `tests/it/packtest_batch.rs::party_state_across_ticks_is_owned` reads each
        // template's OWN text and demands that a `#party` score awaited across
        // ticks be touched by exactly one template. The whole-ledger baseline
        // ([`campaign_progression_baseline`]) touches every progression score, so
        // written inline it would refuse any campaign whose suite also awaits one
        // of them across ticks — `sched_arrive_flag`, emitted for a `move-npc`
        // whose `on_arrive` sets a flag, awaits exactly that. There would then be
        // NO green state: `DW0807` demands the baseline and that test refuses it.
        // Hoisting is the state that satisfies both, so it is unconditional
        // rather than a property of the ending's shape. The hoisted writes stay
        // atomic-with-the-drive either way — one mcfunction, one tick.
        let (close, timeout) = if tail == 0 {
            (
                format!("assert score {party} {comp_obj} matches {comp_val}"),
                100,
            )
        } else {
            // Scheduled ending: the ending lands `tail` ticks after the terminal
            // drive, so the template awaits it — never a weaker assert, since
            // `await` fails the test at timeout exactly as `assert` fails it on
            // the spot.
            (
                format!("await score {party} {comp_obj} matches {comp_val}"),
                100 + tail,
            )
        };
        body.push(format!("# @timeout {timeout}"));
        body.push(String::new());
        body.push(format!("function {ns}:setup"));
        // Pin this test's own dummy and drive the whole chain on it alone (see
        // `pin_dummy`): `@a`-wide quest/objective writes would land on every
        // sibling test's dummy in the batch, and the closing `@p` assert could
        // read a foreign one.
        body.push(pin);
        body.push(format!("function {ns}:pt_camp_drive"));
        body.push(close);
        out.insert(
            format!("packtest-datapack/data/{ns}/function/pt_camp_drive.mcfunction"),
            lines(&drive).into_bytes(),
        );
        out.insert(
            format!("packtest-datapack/data/{ns}/test/campaign.mcfunction"),
            lines(&body).into_bytes(),
        );
    } else {
        emit_branch_campaign_packtest(
            plan,
            out,
            &branches,
            (moves, actor_moves),
            paths,
            (&comp_obj, comp_val),
            (&pin, &sel),
        );
    }
}

/// Ticks between one PackTest campaign phase's ending window closing and its
/// verdict being taken — slack for the scheduler landing the ending's last
/// function plus the completion write itself.
const CAMPAIGN_PHASE_MARGIN_TICKS: u32 = 20;

/// The campaign-playthrough template's opening baseline: **the whole party
/// progression ledger, set to the campaign's start state**, in one place for
/// both shapes of that template.
///
/// The completion objective, every declared flag, and every quest's
/// active/complete score plus every objective score go to 0; then the
/// campaign-start quests go active. What follows it is a drive of the real
/// completion functions, so the template plays the campaign from its beginning
/// rather than from wherever the batch happens to have left it.
///
/// ## Why the whole ledger, and not just the score the template asserts
///
/// The chain the drive runs is **guarded**: `check_q_<quest>` fires
/// `complete_q_<quest>` only `unless score #party dw.q_<quest> matches 1`, which
/// is right for the shipped campaign (a quest completes once) and fatal for a
/// template that re-drives it. `#party` is batch-global (spec-0018), and the
/// suite's own siblings reach that ledger through the campaign's real `tick` —
/// so one sibling calling `function <ns>:tick` while another sibling's dummies
/// stand in a `reach` volume can complete the terminal quest outright. The
/// campaign template then zeroes only `dw.campaign`, drives every objective, and
/// every `check_q_*` declines: **the drive becomes a silent no-op and the assert
/// reads 0 on tick 0**.
///
/// Measured, on the shipped bytes of `souls-bonfire`: PackTest runs the suite as
/// one batch in a RANDOMISED order, and in the order that reproduced it
/// `verb_kill` (which runs the real `tick`, completing `obj/slay` and starting
/// the closing cutscene, whose camera every dummy in the batch then spectates)
/// and `v04_interact_cleanup`/`verb_interact` (which complete `obj/door`) landed
/// before `campaign`; the next server tick completed `obj/shrine` on the
/// spectating dummies, `check_q_trial` fired, and `dw.campaign` was already
/// decided. The template that ran afterwards could not re-drive any of it.
///
/// The branch shape of the template has always done this — its phases re-run the
/// same campaign, so it met the wall on its second phase and fixed it there.
/// This is that fix reaching the shape that meets the wall through a *sibling*
/// instead of through its own second phase, and it is one function rather than
/// two spellings on purpose: a hand-rolled subset of a baseline is how a gate
/// gets a hole (`crate::compiler::batchstate`, `DW0807`).
///
/// ## Why this is not a new order-dependence
///
/// Every term zeroed here is written again by the drive that follows it, in the
/// same atomic `mcfunction` — the template body in the single-tick shape,
/// `pt_camp_drive` in the scheduled-ending shape, `pt_camp_run_<i>` in the
/// branch shape. Vanilla runs a function to completion before any other
/// function, so no sibling can observe the zeroed intermediate state.
/// [`campaign_progression_baseline`] for a template that is not the
/// campaign's own: the whole party ledger at the campaign's start, under the
/// completion objective the critical path asserts on.
pub(super) fn fresh_ledger(plan: &Plan) -> Vec<String> {
    let comp_obj = plan
        .critical_path
        .iter()
        .find_map(|s| match s {
            Step::AssertComplete { objective, .. } => Some(objective.clone()),
            _ => None,
        })
        .unwrap_or_else(|| "dw.campaign".to_string());
    campaign_progression_baseline(plan.campaign, &comp_obj)
}

/// The campaign-playthrough template's opening **world** baseline: the bodies
/// and drops an earlier drive left standing are gone, as they are in a fresh
/// delve, before [`campaign_progression_baseline`] and the drive run.
///
/// Each phase of the template re-drives the campaign, and the drive seats every
/// wave on its path; a seated wave is never removed by the drive, so without
/// this each phase adds its waves to the bodies every earlier phase left. The
/// stacks it hands out drop as item entities once the dummy's inventory is
/// full. Measured on the town campaign (30 phases, one dummy): 269 sheep, 120
/// cows, 119 pillagers and ~60 items standing by the last phase; the hostile
/// waves killed the template's own dummy; and the drops of a crowd of bodies
/// on the server (2.7 thousand items in one entity section with 90 bodies
/// present) collapsed the tick rate. What a phase costs, and whom its waves
/// fight, then depended on how many phases ran before it.
///
/// Per declared wave: its bodies and mounts are killed, and the holders a
/// seating writes — the countdown, and a resting wave's seated mark — are
/// reset to no entry, the state of a wave never seated (a countdown at no
/// entry completes no `kill` objective, and an unseated wave is not re-seated
/// by a rest). Then every item entity and experience orb
/// in the world is killed, so the deaths' own drops go with them.
///
/// The item kill is world-wide, so it makes the template solo
/// (`crate::compiler::solo`): it runs in a batch of its own, where every other
/// body on the server is dismissed at its entry and no sibling's item exists.
fn campaign_world_baseline(plan: &Plan) -> Vec<String> {
    let mut b: Vec<String> = Vec::new();
    for w in &plan.campaign.quests.content.waves {
        let id = w.id.as_str();
        b.push(format!("kill @e[tag={}]", plan::wave_tag(id)));
        if super::super::mount::wave_rides(w) {
            b.push(format!(
                "kill @e[tag={}]",
                super::super::mount::wave_mount_tag(id)
            ));
        }
        b.push(format!(
            "scoreboard players reset {} {}",
            plan::wave_counter(id),
            plan::WAVE_OBJECTIVE
        ));
        if w.respawns_on_rest {
            b.push(format!(
                "scoreboard players reset {} dw.sys",
                super::super::wave::wave_seated_holder(id)
            ));
        }
    }
    b.push(format!("kill @e[type={WORLD_DROP_ITEM}]"));
    b.push(format!("kill @e[type={WORLD_DROP_ORB}]"));
    b
}

/// The item entity the world baseline clears.
const WORLD_DROP_ITEM: &str = "minecraft:item";

/// The experience orb the world baseline clears.
const WORLD_DROP_ORB: &str = "minecraft:experience_orb";

fn campaign_progression_baseline(c: &delvewright_dsl::Campaign, comp_obj: &str) -> Vec<String> {
    let party = plan::PARTY;
    let mut b: Vec<String> = Vec::new();
    b.push(format!("scoreboard players set {party} {comp_obj} 0"));
    // spec-0140: the map in no mode, as a fresh delve's is.
    if !c.quests.content.modes.is_empty() {
        b.push(format!(
            "scoreboard players set {party} {} 0",
            super::super::mode::MODE_SCORE
        ));
    }
    for f in declared_flags(c) {
        b.push(format!(
            "scoreboard players set {party} {} 0",
            plan::flag_score(&f)
        ));
    }
    // spec-0145 §3: a `party` condition starts at 0, as `setup` seeds it;
    // the condition tick recomputes it from the world on every tick.
    for d in &c.quests.content.conditions {
        if d.subject == delvewright_dsl::StateScope::Party {
            b.push(format!(
                "scoreboard players set {party} {} 0",
                plan::condition_score(d.id.as_str())
            ));
        }
    }
    for q in &c.quests.content.quests {
        b.push(format!(
            "scoreboard players set {party} {} 0",
            quest_score(q.id.as_str())
        ));
        b.push(format!(
            "scoreboard players set {party} {} 0",
            quest_active_score(q.id.as_str())
        ));
        for o in &q.objectives {
            b.push(format!(
                "scoreboard players set {party} {} 0",
                obj_score(o.id().as_str())
            ));
            // spec-0133: a limited objective's two settlement scores start
            // clear, as a fresh delve's do.
            if o.limit().is_some() {
                for s in [
                    expired_score(o.id().as_str()),
                    settled_score(o.id().as_str()),
                ] {
                    b.push(format!("scoreboard players set {party} {s} 0"));
                }
            } else if super::super::quorum::is_member(c, o.id().as_str()) {
                // spec-0134 §7: a quorum member's settlement score starts
                // clear, as a fresh delve's does.
                b.push(format!(
                    "scoreboard players set {party} {} 0",
                    settled_score(o.id().as_str())
                ));
            }
            // A failable objective's failure starts clear, as a fresh
            // delve's does.
            b.extend(super::super::limit::failure_clear_lines(c, o.id().as_str()));
        }
    }
    for qid in campaign_start_quests(c) {
        b.push(format!(
            "scoreboard players set {party} {} 1",
            quest_active_score(qid)
        ));
    }
    // The party's data are party progression too (spec-0031): a datum a gate on
    // the playthrough reads — an ending chosen on a tally (spec-0108) — starts
    // each phase at its declared `initial`, as a fresh delve does.
    for s in &c.quests.content.state {
        if s.scope == delvewright_dsl::StateScope::Party {
            b.push(format!(
                "scoreboard players set {party} {} {}",
                plan::state_score(s.id.as_str()),
                s.initial
            ));
        }
    }
    b
}

/// The branch-aware campaign mechanism test: ONE template that
/// drives each reachable branch's coherent path as its own phase, serialized
/// through the vanilla scheduler, and awaits one verdict per phase.
///
/// Why one template rather than one per branch: every phase's verdict is the
/// shared completion objective, and a template that spans ticks must be the sole
/// owner of every `#party` score it depends on across ticks
/// (`tests/it/packtest_batch.rs::party_state_across_ticks_is_owned`) — two
/// concurrently-running branch templates zeroing and awaiting `dw.campaign`
/// would hand each other false verdicts in an order the compiler does not
/// control. Phases are strictly ordered by construction: phase *i*'s scheduled
/// check is what starts phase *i + 1*.
///
/// Each phase (`pt_camp_run_<i>`) opens with the WHOLE progression re-baseline
/// ([`campaign_progression_baseline`]: a prior phase's terminal quest would
/// otherwise stay `dw.q_* = 1` and its completion-guarded `on_complete` never
/// re-fire) and every trigger unfired ([`trigger_baseline`]), then makes the
/// path the build proved for this branch's story world, step after step
/// ([`plan::stages`], the one a play's trial makes the steps in front of the
/// play by): every act on it, a trigger, a purchase and a choice as much as an
/// objective, and after a step that starts a scene, a walk or a late write the
/// ticks it runs. An ending may hang on any of these: a flag a purchase sets,
/// on offer only once a scene has ended. Nothing hurts the test's body
/// meanwhile, which no party stands beside. A branch whose world exports no
/// path is driven over its objectives alone, in one tick.
///
/// The phase's verdict is taken once its last step has run out
/// (`pt_camp_check_<i>`): completion objective at its expected value counts the
/// phase into `#camp_phase`, and the template's single closing `await` demands
/// every phase counted. A missed ending leaves the count short and the await
/// times out red.
#[allow(clippy::too_many_arguments)]
fn emit_branch_campaign_packtest(
    plan: &Plan,
    out: &mut BuildOutput,
    branches: &[crate::compiler::branch::RealizedBranch],
    (moves, actor_moves): (
        &[crate::compiler::nav::MovePlan],
        &[crate::compiler::nav::ActorMovePlan],
    ),
    paths: &[crate::compiler::nav::ProvenPath],
    (comp_obj, comp_val): (&str, i32),
    (pin, sel): (&str, &str),
) {
    let ns = &plan.namespace;
    let c = plan.campaign;
    let party = plan::PARTY;
    let n = branches.len();
    let mut timeout: u32 = 100;
    for (i, r) in branches.iter().enumerate() {
        let stages = branch_stages(plan, r, moves, actor_moves, paths);
        // A wait is counted from the tick after the line in front of it.
        timeout += stages.iter().map(|s| s.wait).sum::<u32>();
        timeout += u32::try_from(stages.len() - 1).unwrap_or(u32::MAX);
        let mut run: Vec<String> = Vec::new();
        run.push(format!(
            "# Phase {i}: branch `{}` — full progression re-baseline, then this branch's",
            r.branch.id
        ));
        run.push("# path only, step after step, each run out before the next.".to_string());
        run.extend(campaign_world_baseline(plan));
        run.extend(campaign_progression_baseline(c, comp_obj));
        run.extend(trigger_baseline(plan, sel));
        let mut name = format!("pt_camp_run_{i}");
        for (k, stage) in stages.iter().enumerate() {
            run.push(format!(
                "effect give {sel} minecraft:resistance infinite 100 true"
            ));
            run.extend(plan::establish(ns, sel, &stage.drives));
            let next = if k + 1 < stages.len() {
                format!("pt_camp_step_{i}_{}", k + 1)
            } else {
                format!("pt_camp_check_{i}")
            };
            run.push(format!("schedule function {ns}:{next} {}t", stage.wait));
            out.insert(
                format!("packtest-datapack/data/{ns}/function/{name}.mcfunction"),
                lines(&run).into_bytes(),
            );
            run.clear();
            name = next;
        }

        let mut chk = vec![format!(
            "execute if score {party} {comp_obj} matches {comp_val} run \
             scoreboard players add #camp_phase dw.sys 1"
        )];
        if i + 1 < n {
            chk.push(format!("function {ns}:pt_camp_run_{}", i + 1));
        }
        out.insert(
            format!("packtest-datapack/data/{ns}/function/pt_camp_check_{i}.mcfunction"),
            lines(&chk).into_bytes(),
        );
    }

    let mut body: Vec<String> = Vec::new();
    body.push(format!(
        "#> {}: each branch's coherent path sets {comp_obj} (Delvewright mechanism test)",
        artifact_title(c)
    ));
    body.push("# @dummy".to_string());
    body.push(format!("# @timeout {timeout}"));
    body.push(String::new());
    body.push(format!("function {ns}:setup"));
    body.push(pin.to_string());
    // Own init for the phase counter — on the shared batch server "never set"
    // is not 0, and `#camp_phase` belongs to this template alone.
    body.push("scoreboard players set #camp_phase dw.sys 0".to_string());
    // The phase chain: pt_camp_run_0 -> pt_camp_check_0 -> pt_camp_run_1 -> …
    // (each check is scheduled by its run and starts the next run).
    body.push(format!("function {ns}:pt_camp_run_0"));
    body.push(format!("await score #camp_phase dw.sys matches {n}"));
    out.insert(
        format!("packtest-datapack/data/{ns}/test/campaign.mcfunction"),
        lines(&body).into_bytes(),
    );
}

/// What one branch phase makes, and the ticks it waits after each stretch: the
/// proven path of the branch's story world, or, where that world exports none,
/// its objectives in one tick and the ending's own tail.
fn branch_stages(
    plan: &Plan,
    r: &crate::compiler::branch::RealizedBranch,
    moves: &[crate::compiler::nav::MovePlan],
    actor_moves: &[crate::compiler::nav::ActorMovePlan],
    paths: &[crate::compiler::nav::ProvenPath],
) -> Vec<plan::Stage> {
    let slug = r.world.map(|k| format!("world-{k}"));
    if let Some((_, steps, _)) = paths
        .iter()
        .find(|(s, _, _)| Some(s.as_str()) == slug.as_deref())
    {
        return plan::stages(plan, steps, steps.len(), &BTreeMap::new(), &|b| {
            super::super::manifest::settled_tail(b, moves, actor_moves)
        });
    }
    let quests: BTreeSet<&str> = r.path.iter().map(|s| s.quest.as_str()).collect();
    let tail = quests_ending_tail(plan.campaign, &quests, moves, actor_moves);
    vec![plan::Stage {
        drives: r
            .path
            .iter()
            .map(|step| plan::Drive::Objective {
                id: step.objective.clone(),
                flags: step
                    .talk_option
                    .map(|opt| option_sets_flags(plan, &step.objective, opt).to_vec())
                    .unwrap_or_default(),
            })
            .collect(),
        wait: tail + CAMPAIGN_PHASE_MARGIN_TICKS,
    }]
}

/// Every trigger as a fresh delve holds it: the sentinel a `once` trigger is
/// fired at most once by, and the latch a `when` trigger keeps while its
/// condition holds, at no entry. A phase that performs a trigger an earlier
/// phase performed would otherwise find it spent.
fn trigger_baseline(plan: &Plan, sel: &str) -> Vec<String> {
    let content = &plan.campaign.quests.content;
    let mut b = Vec::new();
    let ambushes = content
        .ambushes
        .iter()
        .map(|a| a.to_trigger(&content.actors));
    for t in content.triggers.iter().cloned().chain(ambushes) {
        let id = plan::safe_local(t.id.as_str());
        if t.once {
            b.push(format!("scoreboard players reset #trig_{id} dw.sys"));
        }
        if let Some(k) = t.on.when_condition() {
            b.push(if plan::condition_is_party(plan.campaign, k.as_str()) {
                format!("scoreboard players reset #wh_{id} dw.sys")
            } else {
                format!("tag {sel} remove {}{id}", plan::WHEN_TAG)
            });
        }
    }
    b
}

/// The flags the branch-scripted dialogue option at flat index `n` (1-based, per
/// the NPC the `talk-to` objective names) sets when chosen — what the campaign
/// phase drive emulates in place of a UI click. Empty when the objective is not
/// a `talk-to` or names no such option.
fn option_sets_flags<'p>(plan: &'p Plan, objective: &str, n: usize) -> &'p [String] {
    let npc = plan
        .campaign
        .quests
        .content
        .quests
        .iter()
        .flat_map(|q| &q.objectives)
        .find_map(|o| match o {
            Objective::TalkTo { id, npc, .. } if id.as_str() == objective => Some(npc.as_str()),
            _ => None,
        });
    npc.and_then(|npc_id| plan.npcs.iter().find(|p| p.npc_id == npc_id))
        .and_then(|p| p.options.iter().find(|o| o.n == n as i32))
        .map(|o| o.sets_flags.as_slice())
        .unwrap_or(&[])
}
