//! The critical path and the manifest.

use super::*;

/// **The DW codes the engine that wrote this manifest carries**: every code its
/// registry declares, sorted, once each. A ledger row's `dw` carrier is judged
/// against the engine that BUILT a tree (`tools/creator/staging-gate.py`), and
/// `delvec_version` cannot answer that — every unreleased revision states the
/// same version — so the build states the set itself. A function of the
/// binary, never of the checkout or the clock.
pub(super) fn dw_codes() -> Vec<&'static str> {
    let codes: BTreeSet<&'static str> = delvewright_dsl::diagnostic::declared()
        .iter()
        .map(|d| d.code)
        .collect();
    codes.into_iter().collect()
}

/// The scheduled tail (ticks) between firing `effs` and a `campaign-complete`
/// nested anywhere inside it — `None` when the bundle reaches none.
///
/// spec-0025 / DW0481 admit the ending at any nesting depth (the-wake schedules
/// its finale 250t into the closing `sequence`), so every consumer that waits
/// for the ending — the campaign PackTest, the harness completion window — must
/// wait out the tail the emitter itself scheduled. `sequence` steps add their
/// `at_ticks`; a `move-npc` / `move-actor` `on_arrive` adds the planned walk
/// duration; a cutscene's `then` adds the cutscene's length plus one tick
/// (spec-0108 §3.6). Reaction bundles (`on_respawn` / `on_rest` / `on_caught`)
/// are skipped: driving objective completions never fires them, and `DW0204`
/// proves the path's ending does not live exclusively there. Flag gates are
/// ignored — a gated ending yields an upper bound, and waiting longer can only
/// wait, never wrongly pass.
///
/// **The aftermath is waited out too** (spec-0108 §3.6, §6.3): where the bundle
/// reaches an ending, the tail is the later of the ending and the last effect
/// of the bundle that changes the world ([`Verb::changes_world`]), so a run
/// that asserts the world the ending left reads it after the last change landed.
pub(super) fn campaign_complete_tail(
    effs: &[QuestEffect],
    moves: &[crate::compiler::nav::MovePlan],
    actor_moves: &[crate::compiler::nav::ActorMovePlan],
) -> Option<u32> {
    let ending = scheduled_tail(effs, moves, actor_moves, &|e| {
        matches!(e.verb, Verb::CampaignComplete { .. })
    })?;
    let aftermath =
        scheduled_tail(effs, moves, actor_moves, &|e| e.verb.changes_world()).unwrap_or(0);
    Some(ending.max(aftermath))
}

/// The latest tick, counted from firing `effs`, at which an effect `pick`
/// accepts runs — along the bundle's own schedule (`sequence` steps, `on_arrive`
/// walks, a cutscene's `then`), reaction bundles skipped. `None` when nothing
/// on the schedule is picked.
pub(super) fn scheduled_tail(
    effs: &[QuestEffect],
    moves: &[crate::compiler::nav::MovePlan],
    actor_moves: &[crate::compiler::nav::ActorMovePlan],
    pick: &dyn Fn(&QuestEffect) -> bool,
) -> Option<u32> {
    scheduled_end(effs, moves, actor_moves, &|e| pick(e).then_some(0))
}

/// **The tick, counted from firing `effs`, by which everything it schedules
/// has run out** (spec-0149 §3, the settle): every effect on the bundle's own
/// timeline counts, and one that runs a timeline of its own counts to that
/// timeline's end — a cutscene to the tick its `cs_end` runs (the camera
/// returned and the body out of the cutscene), a `move-npc` / `move-actor` to
/// its planned walk's arrival. Reaction bundles are skipped, as
/// [`scheduled_tail`] skips them; gates are not read, so the answer is an
/// upper bound. `0` for an empty bundle.
pub(super) fn settled_tail(
    effs: &[QuestEffect],
    moves: &[crate::compiler::nav::MovePlan],
    actor_moves: &[crate::compiler::nav::ActorMovePlan],
) -> u32 {
    scheduled_end(effs, moves, actor_moves, &|e| {
        Some(match &e.verb {
            Verb::Cutscene { .. } => crate::compiler::link::cutscene_end_offset(e).unwrap_or(0),
            Verb::MoveNpc { npc, to, .. } => npc_walk_ticks(moves, npc.as_str(), to),
            Verb::MoveActor { actor, to, .. } => actor_walk_ticks(actor_moves, actor.as_str(), to),
            _ => 0,
        })
    })
    .unwrap_or(0)
}

/// The planned walk of `npc` to `to`, in ticks; `0` when none is planned.
fn npc_walk_ticks(
    moves: &[crate::compiler::nav::MovePlan],
    npc: &str,
    to: &delvewright_dsl::Mark,
) -> u32 {
    moves
        .iter()
        .find(|m| m.npc == npc && m.to == *to)
        .map(|m| m.ticks() as u32)
        .unwrap_or(0)
}

/// The planned walk of `actor` to `to`, in ticks; `0` when none is planned.
fn actor_walk_ticks(
    actor_moves: &[crate::compiler::nav::ActorMovePlan],
    actor: &str,
    to: &delvewright_dsl::Mark,
) -> u32 {
    actor_moves
        .iter()
        .find(|m| m.actor == actor && m.to == *to)
        .map(|m| m.ticks() as u32)
        .unwrap_or(0)
}

/// The one walk of a bundle's schedule: the latest tick, counted from firing
/// `effs`, at which an effect is still running, where `own` says how long an
/// effect runs from the tick it fires (`None`: it does not count). `sequence`
/// steps play `at_ticks` after the sequence, an `on_arrive` bundle when the
/// planned walk arrives, a cutscene's `then` one tick past its `cs_end`;
/// reaction bundles are skipped.
fn scheduled_end(
    effs: &[QuestEffect],
    moves: &[crate::compiler::nav::MovePlan],
    actor_moves: &[crate::compiler::nav::ActorMovePlan],
    own: &dyn Fn(&QuestEffect) -> Option<u32>,
) -> Option<u32> {
    effs.iter()
        .filter_map(|e| {
            let own_end = own(e);
            let nested = match &e.verb {
                Verb::Sequence { steps } => steps
                    .iter()
                    .filter_map(|s| {
                        scheduled_end(&s.effects, moves, actor_moves, own).map(|t| s.at_ticks + t)
                    })
                    .max(),
                Verb::MoveNpc {
                    npc, to, on_arrive, ..
                } => scheduled_end(on_arrive, moves, actor_moves, own)
                    .map(|t| t + npc_walk_ticks(moves, npc.as_str(), to)),
                Verb::MoveActor {
                    actor,
                    to,
                    on_arrive,
                    ..
                } => scheduled_end(on_arrive, moves, actor_moves, own)
                    .map(|t| t + actor_walk_ticks(actor_moves, actor.as_str(), to)),
                Verb::Cutscene { then, .. } => {
                    let end = crate::compiler::link::cutscene_end_offset(e).unwrap_or(0);
                    scheduled_end(then, moves, actor_moves, own).map(|t| end + 1 + t)
                }
                _ => None,
            };
            match (own_end, nested) {
                (Some(a), Some(b)) => Some(a.max(b)),
                (a, b) => a.or(b),
            }
        })
        .max()
}

/// The ending tail a driven run of `quest_ids` can schedule: the max
/// [`campaign_complete_tail`] over those quests' `on_objective_complete` bundles
/// and `on_complete`. `0` when the ending is synchronous.
pub(super) fn quests_ending_tail(
    c: &delvewright_dsl::Campaign,
    quest_ids: &BTreeSet<&str>,
    moves: &[crate::compiler::nav::MovePlan],
    actor_moves: &[crate::compiler::nav::ActorMovePlan],
) -> u32 {
    c.quests
        .content
        .quests
        .iter()
        .filter(|q| quest_ids.contains(q.id.as_str()))
        .flat_map(|q| {
            q.on_objective_complete
                .values()
                .map(|effs| effs.as_slice())
                .chain(std::iter::once(q.on_complete.as_slice()))
        })
        .filter_map(|effs| campaign_complete_tail(effs, moves, actor_moves))
        .max()
        .unwrap_or(0)
}

/// Lay a path's steps out as its exported `critical-path.json` carries them
/// ([`Plan::exported_layout`]): each step of the walked path, a **`rest`** step
/// where the party rests at each bonfire (spec-0016 §1; [`Plan::rest_after`]),
/// and each witnessed assembly's witness steps (spec-0082 §5.4).
///
/// A bonfire arms an affordance and moves nothing until the party rests — which is
/// souls-correct and was also invisible to the validation ladder: the proven path
/// walked past every bonfire without touching it, so the checkpoint never moved,
/// and a die-retry trial respawned the bot at world spawn instead of at the fire
/// it had just walked past. Resting is the intended loop, so the proven path
/// performs it, choosing **rest and save**.
///
/// This is a *path export* change only: `plan.critical_path` is untouched, so
/// every `fire_step` index, every nav proof and every other consumer sees exactly
/// what it saw before. A campaign with no bonfire and no witness is laid out as
/// its steps, byte-identical.
///
/// **Rest step shape** (the harness contract):
/// ```json
/// { "action": "rest", "bonfire": 0, "anchor": "anchor/keeper-stand",
///   "pos": [44, 65, 2], "command": "/trigger dw.rest set 2" }
/// ```
/// The bot walks to `pos`, right-clicks the `dw_bonfire_<bonfire>` interaction —
/// which is what opens the dialog and what *enables* the trigger — and then sends
/// `command`, the exact chat line the "rest and save" button runs.
fn laid_out(
    plan: &Plan,
    layout: &plan::ExportedLayout,
    steps: Vec<Value>,
    witnesses: &[(String, Vec<Value>)],
    rest_presses: &BTreeMap<usize, Value>,
    runs_out: &dyn Fn(usize) -> Vec<(usize, u32)>,
) -> Vec<Value> {
    let mut steps: Vec<Option<Value>> = steps.into_iter().map(Some).collect();
    let mut out: Vec<Value> = Vec::with_capacity(layout.entries.len());
    for entry in &layout.entries {
        match entry {
            plan::Exported::Step(i) => out.push(steps[*i].take().expect("each step is laid once")),
            plan::Exported::Rest(cp) => {
                let bf = plan
                    .bonfires()
                    .find(|b| b.index == *cp)
                    .expect("a laid rest is a bonfire's");
                let mut rest = json!({
                    "action": "rest",
                    "bonfire": bf.index,
                    "anchor": bf.anchor,
                    "pos": bf.at,
                    "command": "/trigger dw.rest set 2"
                });
                // spec-0117: a rest point whose block reports its own press is
                // pressed as itself, by the `use-block` the click question aims
                // (spec-0150 §2.1); a boxed one through its box.
                if let Some(block) = rest_block(plan, bf.index) {
                    rest["block"] = json!(block);
                    if let Some(press) = rest_presses.get(cp) {
                        rest["press"] = press.clone();
                    }
                }
                // A rest plays the bonfire's `on_rest`: every cutscene on its
                // timeline is waited out after the rest (`compiler::hold`).
                if let Some(secs) = crate::compiler::hold::rest_hold(&bf.on_respawn)
                    && secs > 0
                {
                    rest["cutscene_seconds"] = json!(secs);
                }
                out.push(rest);
            }
            // spec-0147 §9: the play performed in front of a `when` step.
            // The build proves it over the world once the campaign's content
            // has shipped, and writes the step into this slot then
            // (`play::record::fill`).
            plan::Exported::Play(i) => {
                let mut slot = json!({ "action": "play" });
                slot[crate::compiler::play::record::SLOT] = json!(i);
                let started: Vec<Value> = runs_out(*i)
                    .into_iter()
                    .map(|(k, ticks)| json!({ "step": layout.step(k), "ticks": ticks }))
                    .collect();
                if !started.is_empty() {
                    slot[crate::compiler::play::record::RUNS_OUT] = json!(started);
                }
                out.push(slot);
            }
            plan::Exported::Witness { assembly, k } => {
                let ws = witnesses
                    .iter()
                    .find(|(id, _)| id == assembly)
                    .map(|(_, ws)| ws)
                    .expect("a laid witness is an assembly's");
                out.push(ws[*k].clone());
            }
        }
    }
    laid_pursuers(&mut out);
    out
}

/// The block of bonfire `index`'s rest point, where the block reports its own
/// press (spec-0117); `None` for a rest point pressed through its box.
fn rest_block(plan: &Plan, index: usize) -> Option<String> {
    plan.presses()
        .iter()
        .find(|p| p.owner == crate::compiler::pressable::Owner::Bonfire { index })
        .filter(|p| p.block_detects(crate::compiler::pressable::State::Open))
        .map(|p| p.block.clone())
}

/// A step the layout lays between two walked steps — a rest, a witness —
/// is walked beside the bodies loose on BOTH sides of it (spec-0132 §5.3):
/// one loose before and after was loose throughout. A laid step at either end
/// of the path, or beside a step that names none, is walked beside none.
fn laid_pursuers(out: &mut [Value]) {
    let rows =
        |v: &Value| -> Option<Vec<Value>> { v.get("pursuers").and_then(Value::as_array).cloned() };
    let walked: Vec<Option<Vec<Value>>> = out.iter().map(rows).collect();
    for i in 0..out.len() {
        if walked[i].is_some() {
            continue;
        }
        let before = walked[..i].iter().rev().flatten().next();
        let after = walked[i + 1..].iter().flatten().next();
        let both: Vec<Value> = match (before, after) {
            (Some(b), Some(a)) => b
                .iter()
                .filter(|p| a.iter().any(|q| q.get("actor") == p.get("actor")))
                .cloned()
                .collect(),
            _ => Vec::new(),
        };
        if let Some(obj) = out[i].as_object_mut() {
            obj.insert("pursuers".to_string(), Value::Array(both));
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emit_critical_path(
    plan: &Plan,
    moves: &[crate::compiler::nav::MovePlan],
    actor_moves: &[crate::compiler::nav::ActorMovePlan],
    routes: &[crate::compiler::nav::LegRoute],
    layout: &plan::ExportedLayout,
    witnesses: &[(String, Vec<Value>)],
    world: &crate::compiler::nav::World,
    blocks: &crate::compiler::blockstate::BlockMap,
) -> Result<(Value, plan::perform::Binding), crate::compiler::failure::Failure> {
    let en_route = crate::compiler::hold::en_route_holds(plan, &plan.critical_path, routes);
    // What one world shows after the exported path's ending (spec-0108 §6.3):
    // the lines the mainline's own story world fires — that world dates what
    // the mainline's replay cannot, an elective act's datum — and of those only
    // the ones decided there. A line the replay opened on an undatable term
    // fires in some worlds and not others, so no one world shows it.
    let flow = crate::compiler::flow::Flow::new(plan.campaign);
    let fired: BTreeSet<String> = match flow.mainline_story_world() {
        Some(k) => shown(&flow.story().runs[k].fired, &flow.story().runs[k].undecided),
        None => {
            let journal = flow.journal(&flow.playthrough());
            let undecided: BTreeSet<String> =
                journal.iter().flat_map(|j| j.undecided.clone()).collect();
            let fired: BTreeSet<String> = journal.into_iter().flat_map(|j| j.fired).collect();
            shown(&fired, &undecided)
        }
    };
    critical_path_json(
        plan,
        &plan.critical_path,
        &plan.critical_path_transport,
        &plan.critical_path_sneak,
        &plan.path_firing,
        CutsceneHolds {
            after: &plan.critical_path_cutscene,
            en_route: &en_route,
        },
        moves,
        actor_moves,
        &fired,
        layout,
        witnesses,
        routes,
        PathOf {
            world,
            slug: "critical-path",
            blocks,
        },
    )
}

/// **Which path a `critical-path.json` is written for** (spec-0150 §5):
/// the world its presses are asked in and the slug a message names it by.
#[derive(Clone, Copy)]
pub(super) struct PathOf<'w> {
    pub(super) world: &'w crate::compiler::nav::World,
    pub(super) slug: &'w str,
    /// The assembled blocks: what a click's ray crosses (spec-0150 §3,
    /// `crosses`).
    pub(super) blocks: &'w crate::compiler::blockstate::BlockMap,
}

/// The lines a run fires that one world shows: every fired pointer whose gate
/// the run decided — `fired` without `undecided`.
pub(super) fn shown(fired: &BTreeSet<String>, undecided: &BTreeSet<String>) -> BTreeSet<String> {
    fired.difference(undecided).cloned().collect()
}

/// Serialize a step list in the `critical-path.json` contract (format 2).
///
/// One serializer for the exported path and for every spec-0025 per-branch path:
/// a branch run must consume a contract the harness already parses, so the branch
/// tier cannot drift into a second, less-tested shape.
/// The two per-step cutscene numbers a path exports (`compiler::hold`):
/// `cutscene_seconds` and `en_route_cutscene_seconds`, each aligned 1:1 with
/// the path's steps.
#[derive(Clone, Copy)]
pub(super) struct CutsceneHolds<'a> {
    pub(super) after: &'a [Option<u32>],
    pub(super) en_route: &'a [Option<u32>],
}

/// **How long after its own act an objective that runs a race's course may
/// wait for that race to be over** (spec-0139 §3), in ticks: the race's
/// `grace_ticks` — the race is over that long after its first finisher at the
/// latest — or, for a race with no grace, the longest walk any of its listed
/// racers is planned (a party's finish waits on them alone). `None` for an
/// objective with no course, and for a race with neither, whose end is the
/// party's own finish.
pub(super) fn race_wait_ticks(
    plan: &Plan,
    objective: &str,
    actor_moves: &[crate::compiler::nav::ActorMovePlan],
) -> Option<u64> {
    let (_, o) = plan::objective_quest(plan.campaign, objective)?;
    let race = plan.campaign.quests.content.race(o.course()?.as_str())?;
    if let Some(g) = race.grace_ticks {
        return Some(u64::from(g));
    }
    actor_moves
        .iter()
        .filter(|m| race.racers.iter().any(|a| a.as_str() == m.actor))
        .map(|m| m.ticks() as u64)
        .max()
        .filter(|t| *t > 0)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn critical_path_json(
    plan: &Plan,
    walked: &[plan::Step],
    transports: &[Option<[i32; 3]>],
    sneak: &[bool],
    firing: &plan::PathFiring,
    holds: CutsceneHolds<'_>,
    moves: &[crate::compiler::nav::MovePlan],
    actor_moves: &[crate::compiler::nav::ActorMovePlan],
    fired: &BTreeSet<String>,
    layout: &plan::ExportedLayout,
    witnesses: &[(String, Vec<Value>)],
    routes: &[crate::compiler::nav::LegRoute],
    of: PathOf<'_>,
) -> Result<(Value, plan::perform::Binding), crate::compiler::failure::Failure> {
    // spec-0150 §5: the collapsed kinds are re-stated as `perform` steps,
    // their presses asked of the click question from where the leg ends.
    let ctx = plan::perform::Ctx::new(plan, of.world, of.slug, walked, routes)
        .with_story(plan::perform::story_moves(plan, firing, moves, actor_moves))
        .with_blocks(of.blocks);
    let mut binding = plan::perform::Binding {
        paths: 1,
        ..plan::perform::Binding::default()
    };
    // spec-0108 §6.3: what the world the ending left looks like, for the bot to
    // read after the campaign marker and the tail — each aftermath line of the
    // scene of every ending this path's replay fires, that fires itself.
    let aftermath = path_aftermath(plan, fired);
    // Scheduled-ending tail for THIS path's quests: exported on the
    // terminal `assert-complete` step as `ending_tail_ticks`, so the harness
    // completion window covers a `sequence`-scheduled finale (the-wake: 250t)
    // exactly as it already covers `cutscene_seconds`. Omitted when 0, keeping
    // every synchronous-ending path byte-identical.
    let path_quests: BTreeSet<&str> = {
        let objs: BTreeSet<&str> = walked.iter().filter_map(plan::Step::objective).collect();
        plan.campaign
            .quests
            .content
            .quests
            .iter()
            .filter(|q| q.objectives.iter().any(|o| objs.contains(o.id().as_str())))
            .map(|q| q.id.as_str())
            .collect()
    };
    let ending_tail = quests_ending_tail(plan.campaign, &path_quests, moves, actor_moves);
    let keep_out = &firing.keep_out;
    let waits = plan::fights::Reader::of(plan.campaign);
    // spec-0150 §3: what the timelines this path starts give after the step
    // that starts them.
    let late = plan::given::Late::of(plan.campaign, firing);
    // spec-0132 §5.3: the `outrun` bodies loose while each step is walked.
    let pursuers = plan::pursuers_by_step(plan.campaign, &plan.namespace, walked, firing);
    // The latest a `kill` step's wave is seated after the step opens, when an
    // earlier completion seats it later than at once (`combat::seat_ticks`).
    let seats = crate::compiler::combat::seat_ticks(plan.campaign, walked);
    // spec-0148 §7.1: a row whose cell already holds its value when the step
    // comes owes no act, and is not handed to the bot.
    let owes = crate::compiler::entry::owed(walked, plan.entry_assembled.as_ref());
    let steps: Vec<Value> = walked
        .iter()
        .enumerate()
        .map(|(i, s)| -> Result<Value, crate::compiler::failure::Failure> {
            let transport = &transports[i];
            let mut step = match s {
                Step::SelectClass { class_id, command } => json!({
                    "action": "select-class", "class": class_id, "command": command
                }),
                Step::TalkTo { objective_id: Some(objective_id), npc_id, pos, command, via, .. } => {
                    let mut v = json!({
                        "action": "talk-to", "objective": objective_id, "npc": npc_id,
                        "pos": pos, "command": command
                    });
                    // The buttons the click's dialog is answered with before
                    // `command`; present only where there is one.
                    if !via.is_empty() && let Some(obj) = v.as_object_mut() {
                        obj.insert("via".to_string(), json!(via));
                    }
                    v
                }
                // A story world's choice (format 10): an option that completes
                // no objective, passed on the flags it sets (`sets`), read as
                // the mock step reads its terms.
                Step::TalkTo { objective_id: None, npc_id, pos, command, via, sets } => {
                    let mut v = json!({
                        "action": "choose", "npc": npc_id, "pos": pos, "command": command,
                        "sets": sets.iter().map(|t| json!({
                            "objective": t.objective, "holder": t.holder(),
                            "min": t.min, "max": t.max, "negate": t.negate,
                        })).collect::<Vec<_>>(),
                    });
                    if !via.is_empty() && let Some(obj) = v.as_object_mut() {
                        obj.insert("via".to_string(), json!(via));
                    }
                    v
                }
                // `completion` is the volume the server adjudicates in, not a
                // second description of it: it comes off the same
                // `plan::reach_completion` call the tick line is formatted from.
                // `radius` stays beside it as the AUTHORED number, which is a
                // different fact and is what a report cites.
                Step::Reach { objective_id, anchor_id, pos, radius, completion } => json!({
                    "action": "reach", "objective": objective_id, "anchor": anchor_id,
                    "pos": pos, "radius": radius, "completion": completion.to_json()
                }),
                Step::Kill { objective_id, wave_id, pos, tag, count } => {
                    let mut v = json!({
                        "action": "kill", "objective": objective_id, "wave": wave_id,
                        "pos": pos, "tag": tag, "count": count
                    });
                    // Present only on a kill whose wave a beat seats later
                    // than the completion before it, so every other path is
                    // byte-identical.
                    if let Some(t) = seats[i]
                        && let Some(obj) = v.as_object_mut()
                    {
                        obj.insert("seat_ticks".to_string(), json!(t));
                    }
                    // Format 13: the world-writing triggers this path never
                    // performs that the fight's own bodies may fire while it
                    // is taken (`combat::fight_may_fire`). Present only when
                    // there is one, so every other path is byte-identical.
                    let away = firing.unattended.get(i).map_or_else(Vec::new, |u| {
                        crate::compiler::combat::fight_may_fire(plan.campaign, wave_id, u)
                    });
                    if !away.is_empty()
                        && let Some(obj) = v.as_object_mut()
                    {
                        obj.insert("unattended".to_string(), json!(away));
                    }
                    v
                }
                Step::Collect { objective_id, item, count, pos, dropped, gathered } => {
                    let mut v = json!({
                        "action": "collect", "objective": objective_id, "item": item,
                        "count": count, "pos": pos
                    });
                    // v0.9: present only on a drop-gated collect, so every
                    // pre-0.9 campaign's `critical-path.json` is byte-identical.
                    if let Some(w) = dropped
                        && let Some(obj) = v.as_object_mut()
                    {
                        obj.insert("dropped_by".to_string(), json!(w));
                    }
                    // v0.81: present only on a gathered collect, so every
                    // other `critical-path.json` is byte-identical.
                    if *gathered
                        && let Some(obj) = v.as_object_mut()
                    {
                        obj.insert("gathered".to_string(), json!(true));
                        // Format 17: the act, where it is a use on a body
                        // (`bodies::use_yielding`) — the item held and the kind
                        // used — so the bot performs it instead of being handed
                        // the item.
                        if let Some((tool, kind)) = crate::compiler::bodies::use_yielding(item) {
                            obj.insert("use".to_string(), json!({ "item": tool, "on": kind }));
                        }
                    }
                    v
                }
                Step::Interact { objective_id, anchor_id, pos, command, requires_item, block, .. } => {
                    let mut v = json!({
                        "action": "interact", "objective": objective_id, "anchor": anchor_id,
                        "pos": pos, "command": command, "requires_item": requires_item,
                        "block": block
                    });
                    // An area: the stance the build proved clicks it (where
                    // the route's leg ends), the cell of its top face and the
                    // point the bot aims at, and the tiles it may land on —
                    // every one of them the one press.
                    if let (Some(c), Some(p)) = (
                        plan.area_clicks.as_ref().and_then(|m| m.get(objective_id.as_str())),
                        crate::compiler::pressable::press_of_objective(plan, objective_id),
                    ) && let (Some(obj), Some(a)) = (v.as_object_mut(), &p.area)
                    {
                        obj.insert("stand".to_string(), json!(c.stance));
                        obj.insert(
                            "area".to_string(),
                            json!({
                                "cell": c.cell,
                                "aim": c.aim,
                                "tiles": a.tiles.iter().map(|t| {
                                    let (lo, hi) = t.aabb();
                                    json!({"min": lo, "max": hi})
                                }).collect::<Vec<_>>(),
                            }),
                        );
                    }
                    v
                }
                // A path act that proves no objective: it passes on the trigger's
                // own fired marker (`[dw:complete <campaign> trigger/<id>]`,
                // broadcast from its bundle), never on the click landing. `anchor`
                // / `npc` / `range` are present exactly when the kind has one.
                Step::Trigger { trigger_id, on, anchor_id, npc_id, assembly_id, pos, range, stand, block, item, held: _ } => {
                    let mut v = json!({
                        "action": "trigger", "trigger": trigger_id, "on": on, "pos": pos
                    });
                    if let Some(obj) = v.as_object_mut() {
                        // spec-0083 §4: a trigger that carries the party says
                        // where to stand to be carried; its `transport` is the
                        // link's `to`, written below like every carried step's.
                        // spec-0134 §2: a shot is loosed from the stance the
                        // build proved sees its target.
                        let shot = plan
                            .act_stances
                            .as_ref()
                            .and_then(|m| m.get(trigger_id.as_str()))
                            .copied();
                        if let Some(c) = stand.or(shot) {
                            obj.insert("stand".to_string(), json!(c));
                        }
                        if let Some(a) = anchor_id {
                            obj.insert("anchor".to_string(), json!(a));
                        }
                        if let Some(n) = npc_id {
                            obj.insert("npc".to_string(), json!(n));
                        }
                        if let Some(m) = assembly_id {
                            obj.insert("assembly".to_string(), json!(m));
                        }
                        if let Some(r) = range {
                            obj.insert("range".to_string(), json!(r));
                        }
                        if let Some(b) = block {
                            obj.insert("block".to_string(), json!(b));
                        }
                        if let Some(i) = item {
                            obj.insert("item".to_string(), json!(i));
                        }
                    }
                    v
                }
                // spec-0086 §6: a loop exercised on the path. `transport` is the
                // landing, written by the shared marker below from the same
                // per-step transport the route proof reads.
                Step::Loop { loop_id, pos, cross, offset, times, transport } => json!({
                    "action": "loop", "loop": loop_id, "pos": pos, "cross": cross,
                    "offset": offset, "times": times, "transport": transport
                }),
                // spec-0135 §6: a ride — walk to `board`, mount, be carried
                // along `medium` at `rate`, leave at `leave`.
                Step::Ride {
                    vehicle_id, kind, pos, medium, rate, transport, steering_item, body, boards,
                    stays,
                } => {
                    let mut v = json!({
                        "action": "ride", "vehicle": vehicle_id, "kind": kind,
                        "board": pos, "pos": pos, "medium": medium, "rate": rate,
                        "leave": transport, "body": body, "boards": boards, "stays": stays
                    });
                    if let (Some(item), Some(obj)) = (steering_item, v.as_object_mut()) {
                        obj.insert("steering_item".to_string(), json!(item));
                    }
                    v
                }
                // spec-0108 §6.5: an act the bot runs as the engine's own bundle
                // function, asserting the terms it changes before and after.
                Step::Mock { act, kind, function, before, after } => {
                    let term = |t: &plan::GateTerm| json!({
                        "objective": t.objective, "holder": t.holder(),
                        "min": t.min, "max": t.max, "negate": t.negate,
                    });
                    json!({
                        "action": "mock", "act": act, "kind": kind,
                        "function": format!("{}:{function}", plan.namespace),
                        "before": before.iter().map(term).collect::<Vec<_>>(),
                        "after": after.iter().map(term).collect::<Vec<_>>(),
                    })
                }
                // Format 24 (spec-0153 §2): the party falls and comes back on
                // `seat`.
                Step::Wipe { trigger_id, seat } => json!({
                    "action": "wipe", "trigger": trigger_id, "seat": seat
                }),
                // spec-0133 §8: a lapse — walk to `stand`, do nothing, pass on
                // the expiry marker. `stand` is a cell of the proven route.
                Step::Expire { objective_id, wait_ticks, pos, aboard, .. } => {
                    let stand = lapse_stand(i, walked, keep_out, routes).unwrap_or(*pos);
                    // `pos` is the critical position, where the path left the
                    // party and the proven leg into this step ends, as every
                    // positioned step names its leg; `stand` is the cell the
                    // party waits on.
                    let mut v = json!({
                        "action": "expire", "objective": objective_id,
                        "wait_ticks": wait_ticks, "stand": stand, "pos": pos
                    });
                    if let (Some(vehicle), Some(obj)) = (aboard, v.as_object_mut()) {
                        obj.insert("aboard".to_string(), json!(vehicle));
                    }
                    v
                }
                // Format 19 (spec-0145 §5.2): a `when` — walk to `stand`, the
                // cell the build proved the party reaches inside `place`, where
                // the condition names a place; hold `items`; wait for the
                // objective's marker. The census rows its `story` terms need
                // ride on it as on every gated step. Format 20 (§5.3): it names
                // exactly one of `objective` and `trigger` — a `when` trigger
                // the path performs passes on the trigger's own fired marker.
                Step::When { of, place, pos, items, hand, sets } => {
                    let mut v = match of {
                        plan::WhenOf::Objective(id) => json!({
                            "action": "when", "objective": id, "items": items, "hand": hand,
                        }),
                        plan::WhenOf::Trigger(id) => json!({
                            "action": "when", "trigger": id, "items": items, "hand": hand,
                        }),
                    };
                    if let (Some((lo, hi)), Some(obj)) = (place, v.as_object_mut()) {
                        let stand = plan
                            .act_stances
                            .as_ref()
                            .and_then(|m| m.get(of.id()))
                            .copied()
                            .or(*pos);
                        obj.insert("pos".to_string(), json!(pos));
                        obj.insert("stand".to_string(), json!(stand));
                        obj.insert("place".to_string(), json!({ "lo": lo, "hi": hi }));
                    }
                    // Format 22 (spec-0148 §7.2): each block the party sets
                    // for the condition, in order, each `use` and `shot` with
                    // the stance the build fixed for it — every row that owes
                    // an act ([`crate::compiler::entry::owed`]).
                    let rows: Vec<Value> = sets
                        .iter()
                        .enumerate()
                        .filter(|(k, _)| owes[i][*k])
                        .map(|(k, e)| {
                            let mut r = json!({
                                "cell": e.cell, "block": e.block, "input": e.input.name(),
                                "property": e.property, "value": e.value,
                                "hold": crate::compiler::entry::hold_word(e.hold),
                            });
                            let own = plan
                                .act_stances
                                .as_ref()
                                .and_then(|m| m.get(&plan::EntrySet::stance_key(of, k)))
                                .copied();
                            if let (Some(at), Some(o)) = (own, r.as_object_mut()) {
                                o.insert("stand".to_string(), json!(at));
                            }
                            // A shot sets the value where it lands: the arc is
                            // loosed through the centre of the face toward the
                            // stance it is loosed from (`nav::Aim::Face`), the
                            // point the build proved its arc to.
                            let from = own.or_else(|| {
                                plan.act_stances.as_ref().and_then(|m| m.get(of.id())).copied()
                            });
                            if let (delvewright_dsl::blockshape::PlayerInput::Shot, Some(at), Some(o)) =
                                (e.input, from, r.as_object_mut())
                            {
                                let eye = crate::compiler::nav::eye_of(at);
                                o.insert(
                                    "aim".to_string(),
                                    json!(crate::compiler::nav::Aim::Face.point(eye, e.cell)),
                                );
                            }
                            r
                        })
                        .collect();
                    if let Some(obj) = v.as_object_mut() {
                        obj.insert("sets".to_string(), Value::Array(rows));
                    }
                    v
                }
                Step::AssertComplete { objective, value } => {
                    let mut v = json!({
                        "action": "assert-complete", "scoreboard": { "objective": objective, "value": value }
                    });
                    if ending_tail > 0
                        && let Some(obj) = v.as_object_mut()
                    {
                        obj.insert("ending_tail_ticks".to_string(), json!(ending_tail));
                    }
                    if !aftermath.is_empty()
                        && let Some(obj) = v.as_object_mut()
                    {
                        obj.insert("aftermath".to_string(), Value::Array(aftermath.clone()));
                    }
                    v
                }
            };
            // gap 8: mark a step whose completion teleports the player to another
            // area with the absolute destination, so the harness waits for the
            // position discontinuity before starting the next step.
            // A `wipe` whose landing is its own seat carries nobody on: `seat`
            // says where the party stands.
            let seated = matches!(s, Step::Wipe { seat, .. } if *transport == Some(*seat));
            if let (Some(pos), Some(obj), false) = (transport, step.as_object_mut(), seated) {
                obj.insert("transport".to_string(), json!(pos));
            }
            // A reach the previous step's landing puts the party inside completes
            // on that landing (`plan::completed_on_landing`); present only when
            // true, so every path without one is byte-identical.
            if plan::completed_on_landing(walked, transports, i)
                && let Some(obj) = step.as_object_mut()
            {
                obj.insert("completed_on_landing".to_string(), json!(true));
            }
            // DSL v0.4 harness hints. `sneak` is emitted ONLY when true (absent =
            // false, per the harness contract). `cutscene_seconds` is a positive
            // integer on the step whose completion triggers the cutscene.
            if sneak[i]
                && let Some(obj) = step.as_object_mut()
            {
                obj.insert("sneak".to_string(), json!(true));
            }
            // The completion volumes this step keeps out of (`DW0311`): every
            // `reach` armed while the party performs it and not its own. The bot
            // keeps every walk of the step out of them by the selector's hitbox
            // rule. Present only when non-empty.
            // A lapse keeps out of its own objective's volume as well as the
            // armed ones (spec-0133 §8).
            let own: Vec<crate::compiler::reach::KeepOut> = match s {
                Step::Expire { avoid, .. } => avoid.clone(),
                _ => Vec::new(),
            };
            let joined: Option<Vec<crate::compiler::reach::KeepOut>> =
                (!own.is_empty()).then(|| {
                    keep_out
                        .get(i)
                        .into_iter()
                        .flatten()
                        .cloned()
                        .chain(own.iter().cloned())
                        .collect()
                });
            if let Some(ko) = joined.as_ref().or(keep_out.get(i))
                && !ko.is_empty()
                && let Some(obj) = step.as_object_mut()
            {
                obj.insert(
                    "keep_out".to_string(),
                    Value::Array(
                        ko.iter()
                            .map(crate::compiler::reach::KeepOut::to_json)
                            .collect(),
                    ),
                );
            }
            if let Some(secs) = holds.after[i]
                && secs > 0
                && let Some(obj) = step.as_object_mut()
            {
                obj.insert("cutscene_seconds".to_string(), json!(secs));
            }
            // Format 8 (spec-0134 §1): a step gated on a counted datum carries
            // the census the harness stands in for the mob's own walk —
            // present only when the step's gate reads one.
            let mut census = step_census(plan, s);
            // Format 25: the waves a `when` step's condition asks to fall. A
            // datum that counts one of them down is met by the fall, so no
            // body is placed for it.
            let fights = match s {
                Step::When { of, .. } => waits.of_step(of),
                _ => Vec::new(),
            };
            if !fights.is_empty() {
                let settled: BTreeSet<&str> = fights
                    .iter()
                    .flat_map(|f| &f.settles)
                    .map(|t| t.objective.as_str())
                    .collect();
                census.retain(|r| {
                    r["count"] != 0
                        || r["objective"].as_str().is_none_or(|o| !settled.contains(o))
                });
                if let Some(obj) = step.as_object_mut() {
                    obj.insert(
                        "fights".to_string(),
                        Value::Array(fights.iter().map(|f| fight_json(plan, f)).collect()),
                    );
                }
            }
            // spec-0135 §5: a ride whose objective waits for its own rider
            // carries that census — the bot, aboard at the ride's end, is the
            // body it counts.
            if let Step::Ride { vehicle_id, .. } = s
                && let Some(o) = walked.get(i + 1).and_then(|n| n.objective())
                && let Some(obj) = plan
                    .campaign
                    .quests
                    .content
                    .quests
                    .iter()
                    .flat_map(|q| &q.objectives)
                    .find(|x| x.id().as_str() == o)
            {
                for (decl, need) in crate::compiler::nav::vehicle::riders_gates(plan.campaign, obj)
                {
                    let Some((lo, hi)) = decl.counts.as_ref().and_then(|k| plan.zone_box(&k.region))
                    else {
                        continue;
                    };
                    census.push(json!({
                        "state": decl.id.as_str(),
                        "objective": plan::state_score(decl.id.as_str()),
                        "riders": format!("dw_vehicle_{}", plan::safe_local(vehicle_id)),
                        "region": [lo, hi],
                        "count": need,
                    }));
                }
            }
            if !census.is_empty()
                && let Some(obj) = step.as_object_mut()
            {
                obj.insert("census".to_string(), Value::Array(census));
            }
            // Format 18 (spec-0139 §3–§4): a step whose objective runs a
            // race's course completes when that race is over, which is up to
            // the race's grace after its first finisher — or, with no grace,
            // when its slowest listed racer is in — whatever the party did.
            if let Some(ticks) = s.objective().and_then(|o| race_wait_ticks(plan, o, actor_moves))
                && let Some(obj) = step.as_object_mut()
            {
                obj.insert("race_wait_ticks".to_string(), json!(ticks));
            }
            // Format 6: every step says which bodies it is walked beside —
            // empty included, because a step that cannot say is one the
            // harness refuses to walk under the pursuit rule.
            if let Some(obj) = step.as_object_mut() {
                obj.insert(
                    "pursuers".to_string(),
                    Value::Array(pursuers[i].iter().map(plan::Pursuer::to_json).collect()),
                );
            }
            // The longest a cutscene fired by something this step's walk passes
            // can hold the party (`compiler::hold::en_route_holds`); present only
            // when one can.
            if let Some(secs) = holds.en_route.get(i).copied().flatten()
                && secs > 0
                && let Some(obj) = step.as_object_mut()
            {
                obj.insert("en_route_cutscene_seconds".to_string(), json!(secs));
            }
            // Format 23 (spec-0150 §5): a kind whose acts are inputs of the
            // alphabet is written as them, keeping the keys every positioned
            // step carries where they apply.
            let given = late.given(plan.campaign, firing, i, s);
            if let Some(mut p) = plan::perform::restate(&ctx, i, s, &step, sneak[i], &mut binding)?
            {
                if !given.is_empty() {
                    binding.given.steps += 1;
                    binding.given.terms += given.len();
                    p.given = given.iter().map(plan::perform::term_json).collect();
                }
                if let Step::When { of: waited, .. } = s {
                    let w = &mut binding.whens;
                    w.steps += 1;
                    if !fights.is_empty() {
                        w.fought += 1;
                        w.waves.extend(fights.iter().map(|f| f.wave.clone()));
                    } else if !p.steps.is_empty() {
                        w.inputs += 1;
                    } else if step.get("census").is_some() {
                        w.placed += 1;
                    } else {
                        let made: BTreeSet<&str> = walked[..=i]
                            .iter()
                            .flat_map(|s| [s.objective(), s.trigger()])
                            .flatten()
                            .filter(|id| *id != waited.id())
                            .chain(
                                firing
                                    .trigger_step
                                    .iter()
                                    .filter(|(_, at)| **at <= i)
                                    .map(|(t, _)| t.as_str()),
                            )
                            .collect();
                        match waits.never_met(waited, &made) {
                            Some(why) => {
                                w.unmet.push(format!("`{}` of {} — {why}", waited.id(), of.slug));
                                if let Some(obj) = step.as_object_mut() {
                                    obj.insert("unmet".to_string(), json!(why));
                                }
                            }
                            None => w.waited += 1,
                        }
                    }
                }
                let mut v = p.to_json();
                for k in plan::perform::KEPT {
                    if let (Some(x), Some(obj)) = (step.get(*k), v.as_object_mut()) {
                        obj.insert((*k).to_string(), x.clone());
                    }
                }
                return Ok(v);
            }
            if !given.is_empty() {
                let scores: Vec<&str> = given.iter().map(|t| t.objective.as_str()).collect();
                binding.given.unstated.push(format!(
                    "`{}` of {} reads {}",
                    s.objective().or(s.trigger()).unwrap_or_default(),
                    of.slug,
                    scores.join(", ")
                ));
            }
            Ok(step)
        })
        .collect::<Result<Vec<Value>, _>>()?;
    // A rest whose block reports its own press (spec-0117) is pressed as a
    // `use-block` the click question aims (spec-0150 §2.1), from a stance
    // walked to from the step laid before it.
    let mut rest_presses: BTreeMap<usize, Value> = BTreeMap::new();
    let mut after: Option<usize> = None;
    for entry in &layout.entries {
        match entry {
            plan::Exported::Step(i) => after = Some(*i),
            plan::Exported::Rest(cp) => {
                let Some(bf) = plan.bonfires().find(|b| b.index == *cp) else {
                    continue;
                };
                if let Some(p) = rest_block(plan, bf.index) {
                    let act = ctx.rest_press(after, bf.index, bf.at, &p, &mut binding)?;
                    rest_presses.insert(*cp, act.to_json());
                }
            }
            _ => {}
        }
    }
    let steps = laid_out(plan, layout, steps, witnesses, &rest_presses, &|at| {
        plan::run_out(plan.campaign, walked, at, &|b| {
            settled_tail(b, moves, actor_moves)
        })
    });
    let confirms = super::confirm::path_confirms(plan, &steps, fired);
    let mut path = json!({
            // Campaign-derived (not the compiler's max supported version): a v0.2
            // campaign emits a v0.2 critical path, a v0.3 campaign a v0.3 one.
            "version": plan.campaign.world.dsl_version,
            // The bot-contract version, independent of the DSL version: `2` = every
            // objective-bearing step names the objective it proves, and completion is
            // proved by the anchored marker channel. The harness refuses anything else.
            "format_version": plan::CRITICAL_PATH_FORMAT_VERSION,
            "campaign_id": plan.namespace,
            // Format 24: the player tag the datapack speaks the harness's lines
            // to. The harness enrols every bot of a run under it.
            "harness_tag": plan::HARNESS_TAG,
            // Format 4: the delve's cast statement — which entity kinds are never a
            // combat target. It rides on the path rather than on `combat-plan.json`
            // because it is a fact about the WORLD the bot walks, not about a fight:
            // a delve with NPCs and no combat ships no combat plan at all, and its
            // bot must still know not to swing back at a quest-giver when a fall
            // takes its health. See `combat::non_combatants`.
            "non_combatants": crate::compiler::combat::non_combatants_json(plan.campaign),
            // Format 14: the bodies whose death the story reads, which no act of
            // the harness may kill or harm. See `combat::story_bodies_json`.
            "story_bodies": crate::compiler::combat::story_bodies_json(plan),
            "steps": steps
    });
    // Format 26: the questions the campaign asks before an act (spec-0156), and
    // which of them this path's story says yes to. Present only for a campaign
    // that declares a confirmation.
    if let (Some(rows), Some(obj)) = (confirms, path.as_object_mut()) {
        obj.insert("confirms".to_string(), rows);
    }
    Ok((path, binding))
}

/// **Where the lapse of step `i` is waited** ([`expire_stand`]): `None` for a
/// step that is no lapse, and the seat's medium cell for one waited aboard —
/// a lapse waited out after an act from the seat (spec-0135 §5) is waited
/// where the party sits, in the vehicle the route proof seated it in. The one
/// answer the exported step and the waypoint export read (spec-0150 §3).
pub(crate) fn lapse_stand(
    i: usize,
    walked: &[Step],
    keep_out: &[Vec<crate::compiler::reach::KeepOut>],
    routes: &[crate::compiler::nav::LegRoute],
) -> Option<[i32; 3]> {
    let Step::Expire {
        pos,
        avoid,
        aggro,
        aboard,
        ..
    } = walked.get(i)?
    else {
        return None;
    };
    if aboard.is_some() {
        return Some(*pos);
    }
    let keep: &[crate::compiler::reach::KeepOut] = keep_out.get(i).map_or(&[], Vec::as_slice);
    // A body stands on every cell a `talk-to` walks to; the world model holds
    // no entity, so those cells are named.
    let bodies: BTreeSet<[i32; 3]> = walked
        .iter()
        .filter_map(|x| match x {
            Step::TalkTo { pos, .. } => Some(*pos),
            _ => None,
        })
        .collect();
    Some(expire_stand(i, *pos, avoid, keep, *aggro, &bodies, routes))
}

/// **Where a lapse waits** (spec-0133 §8): a cell of the route the walk proof
/// proved into this step — or, walking back, into an earlier one — outside the
/// objective's own completion volume, outside every volume armed at the step,
/// and outside a wave's notice. The last such cell the party reaches, so the
/// wait stands where the walk already is. `pos` when no route cell qualifies
/// (a campaign that walks no world).
fn expire_stand(
    i: usize,
    pos: [i32; 3],
    avoid: &[crate::compiler::reach::KeepOut],
    keep: &[crate::compiler::reach::KeepOut],
    aggro: Option<([i32; 3], f64)>,
    bodies: &BTreeSet<[i32; 3]>,
    routes: &[crate::compiler::nav::LegRoute],
) -> [i32; 3] {
    let ok = |c: [i32; 3]| {
        !bodies.contains(&c)
            && !avoid
                .iter()
                .chain(keep)
                .any(|k| k.completion.contains_cell(c))
            && aggro.is_none_or(|(at, r)| {
                let d2: i64 = (0..3).map(|a| i64::from(c[a] - at[a]).pow(2)).sum();
                (d2 as f64) > r * r
            })
    };
    let mut legs: Vec<&crate::compiler::nav::LegRoute> =
        routes.iter().filter(|r| r.to_step <= i).collect();
    legs.sort_by_key(|r| std::cmp::Reverse(r.to_step));
    legs.into_iter()
        .flat_map(|r| r.cells.iter().rev().copied())
        .find(|c| ok(*c))
        .unwrap_or(pos)
}

/// `manifest.json` — the compiler's SHA-256 index over what it READ and what it
/// WROTE, plus the versions that decide how the one becomes the other.
///
/// Every value here is a function of the arguments this build was given. It used
/// to carry one that was not: `content_sha`, resolved by walking up from
/// `std::env::current_dir()` for a `versions.toml` and reading its
/// `[content].sha`. That made the manifest a function of where the operator was
/// standing — the same campaign, the same prefabs and the same seed produced a
/// different `manifest.json` from the engine checkout than from anywhere else —
/// which is exactly the ambient state ADR-0006 and `CLAUDE.md`'s forbidden zone
/// rule out, and the one flavour of it the double-build gate structurally cannot
/// see, because both of its builds share a working directory. It is gone rather
/// than repaired: a git revision is a property of a checkout, never of the bytes
/// the compiler was handed, so there was no honest value for the compiler to
/// compute. The question it pretended to answer — which content commit built
/// this delve — is answered by the party that actually knows the revision, in
/// the shipped image's `org.opencontainers.image.revision` and
/// `…delvewright.campaign-commit` labels.
pub(super) fn emit_manifest(
    plan: &Plan,
    input_bytes: &BTreeMap<String, Vec<u8>>,
    out: &BuildOutput,
    language: Option<&str>,
    resource_pack: Option<&(String, bool)>,
    look_only: bool,
) -> Value {
    let inputs: BTreeMap<String, String> = input_bytes
        .iter()
        .map(|(k, v)| (k.clone(), sha256_hex(v)))
        .collect();
    let outputs: BTreeMap<String, String> = out
        .iter()
        .map(|(k, v)| (k.clone(), sha256_hex(v)))
        .collect();
    let mut manifest = json!({
        "campaign_id": plan.namespace,
        "delvec_version": DELVEC_VERSION,
        "dsl_version": plan.campaign.world.dsl_version,
        "dw_codes": dw_codes(),
        "mc_version": MC_VERSION,
        "inputs": inputs,
        "outputs": outputs
    });
    // Record the build language ONLY for a non-canonical build. English is the
    // implicit canonical language, so an `en` build's manifest is byte-identical to
    // a pre-i18n one (preserving the determinism regression for all campaigns that
    // do not localize).
    if let Some(lang) = language
        && lang != delvewright_dsl::CANONICAL_LANG
    {
        manifest
            .as_object_mut()
            .expect("manifest is a JSON object")
            .insert("language".to_string(), Value::String(lang.to_string()));
    }
    // Record the NPC-skin resource-pack SHA-1 (spec-0009: the pack bytes — and so
    // this hash — are part of the byte-identity contract). Absent for a campaign
    // with no skinned NPCs, keeping such builds byte-identical.
    //
    // Beside it, `resource_pack_overrides_vanilla` (spec-0084 §4.2): whether the
    // pack carries an `assets/minecraft/` entry. Written once, here, from the
    // archive paths the pack was built from, and read by every host-side script
    // — never re-derived from the zip.
    // The test-level declaration (`world.test_level`, spec-0122 §7.2), carried
    // so the staging gate can read that this build was compiled from it. Absent
    // for every other campaign, which keeps their manifests byte-identical.
    if plan.campaign.world.content.test_level {
        manifest
            .as_object_mut()
            .expect("manifest is a JSON object")
            .insert("test_level".to_string(), Value::Bool(true));
    }
    // spec-0151 §4: a look build is the player tree alone, unproven; its
    // manifest says so, and indexes nothing else. Absent from a proven build.
    if look_only {
        manifest
            .as_object_mut()
            .expect("manifest is a JSON object")
            .insert("look_only".to_string(), Value::Bool(true));
    }
    if let Some((sha1, overrides)) = resource_pack {
        let m = manifest.as_object_mut().expect("manifest is a JSON object");
        m.insert(
            "resource_pack_sha1".to_string(),
            Value::String(sha1.to_string()),
        );
        m.insert(
            "resource_pack_overrides_vanilla".to_string(),
            Value::Bool(*overrides),
        );
    }
    manifest
}

/// The aftermath a path's bot reads after the ending (spec-0108 §6.3): for each
/// ending whose `campaign-complete` the path's replay fires, every aftermath
/// effect of its scene that fires too, with what the bot can observe of it —
/// the §6.2 observable, or what a player's own body shows (`health` after
/// `damage`, an `effect` given or cleared) — or `emission-only`.
pub(super) fn path_aftermath(plan: &Plan, fired: &BTreeSet<String>) -> Vec<Value> {
    let scenes = crate::compiler::ending::Scenes::of(plan.campaign);
    let mut by_path: BTreeMap<String, &QuestEffect> = BTreeMap::new();
    delvewright_dsl::for_each_campaign_effect(plan.campaign, &mut |p, _, e| {
        by_path.insert(p.to_string(), e);
    });
    let mut seen: BTreeSet<usize> = BTreeSet::new();
    let mut out = Vec::new();
    for e in &scenes.endings {
        if !fired.contains(&e.path) || !seen.insert(e.scene) {
            continue;
        }
        for x in &scenes.scenes[e.scene].aftermath {
            if !fired.contains(&x.path) {
                continue;
            }
            let Some(eff) = by_path.get(&x.path) else {
                continue;
            };
            let observable = match &eff.verb {
                Verb::Damage { amount, .. } => json!({"kind": "health", "amount": amount}),
                Verb::GiveEffect { effect, .. } => json!({"kind": "effect", "effect": effect}),
                Verb::ClearEffect { effect, .. } => {
                    json!({"kind": "no-effect", "effect": effect})
                }
                _ => observation(plan, eff).unwrap_or(Value::String("emission-only".into())),
            };
            out.push(json!({"path": x.path, "verb": x.verb, "observable": observable}));
        }
    }
    out
}

/// **The census a step is gated on** (spec-0134 §1): for every numeric term
/// of the step's own gate (its objective's `requires_state`, or its trigger's)
/// that names a counted datum, the row `{state, select, region, count}` the
/// harness performs by command — `select` is the selector's body terms,
/// `region` the box's corners, `count` the bodies the term needs. In
/// declaration order; empty for a step whose gate reads no census.
/// **One census per datum a step reads**, with the bodies it places: a
/// `when` trigger's condition term and the trigger's own gate on the same
/// datum are one census, and two rows would put two bodies in a box whose
/// gate counts one. The row places the most any of its terms needs.
fn census_needs<'a>(
    terms: impl Iterator<Item = &'a delvewright_dsl::StateCompare>,
) -> Vec<(&'a delvewright_dsl::StateCompare, i32)> {
    let mut need: Vec<(&delvewright_dsl::StateCompare, i32)> = Vec::new();
    for cmp in terms {
        let n = cmp.census_bodies();
        match need.iter_mut().find(|(c, _)| c.state == cmp.state) {
            Some((_, m)) => *m = (*m).max(n),
            None => need.push((cmp, n)),
        }
    }
    need
}

/// One wave a `when` step's condition asks to fall, as the export writes it
/// (format 25): the wave's own tag, census and blow — the ones a `kill` step
/// uses — beside the terms the blow is struck under.
fn fight_json(plan: &Plan, f: &plan::fights::StepFight) -> Value {
    let ns = &plan.namespace;
    let terms =
        |ts: &[plan::GateTerm]| -> Vec<Value> { ts.iter().map(plan::perform::term_json).collect() };
    json!({
        "wave": f.wave,
        "tag": plan::wave_tag(&f.wave),
        "census": format!("{ns}:wave_census_{}", plan::safe_local(&f.wave)),
        "strike": format!("{ns}:{}", crate::compiler::muster::strike_fn(&f.wave)),
        "settles": terms(&f.settles),
        "after": terms(&f.after),
    })
}

pub(super) fn step_census(plan: &Plan, s: &plan::Step) -> Vec<Value> {
    let q = &plan.campaign.quests.content;
    // A `when` trigger over a census (spec-0145 §5.3) is performed by the
    // census its condition reads: its gate awaits the condition, so the terms
    // read to act carry the bodies it needs.
    // The census rows a step needs are the ones its gate must hold at for the
    // step to act: the gate read to act.
    let conditions = delvewright_dsl::Conditions::of(plan.campaign);
    let gate = if let Some(o) = s.objective() {
        q.quests
            .iter()
            .flat_map(|x| &x.objectives)
            .find(|x| x.id().as_str() == o)
            .map(|x| x.gate())
    } else if let Some(t) = s.trigger() {
        q.triggers
            .iter()
            .find(|x| x.id.as_str() == t)
            .map(|x| x.gate())
    } else {
        None
    }
    .unwrap_or(delvewright_dsl::Gate::OPEN)
    .to_act(conditions);
    let terms = gate.requires_state();
    census_needs(terms.iter())
        .into_iter()
        .filter_map(|(cmp, count)| {
            let decl = q.state_decl(cmp.state.as_str())?;
            let k = decl.counts.as_ref()?;
            let (lo, hi) = plan.zone_box(&k.region)?;
            // A vehicle's riders are placed by no teleport: the count is
            // raised by a body that boards, which the ride step does.
            let select = super::census::census_terms(plan, &k.of)?;
            let mut row = json!({
                "state": cmp.state.as_str(),
                "objective": plan::state_score(cmp.state.as_str()),
                "select": select,
                "region": [lo, hi],
                "count": count,
            });
            // A census of a kind declares no body of its own: every body of
            // the kind in the world is some other object's (a wave's, an
            // actor's), and one taken out of its fight leaves the fight short
            // — a named elite included. The harness places bodies of the kind
            // it summons for the act and removes after.
            if let delvewright_dsl::CensusOf::Kind(kind) = &k.of
                && let Some(o) = row.as_object_mut()
            {
                o.insert("stand_in".to_string(), json!(kind));
            }
            Some(row)
        })
        .collect()
}

#[cfg(test)]
mod census_need_tests {
    use super::*;

    /// The cake's census: the trigger's gate (at least 1) and its own entry
    /// deed (at least 1) on one datum are one row of one body; before, they
    /// were two rows, two pillagers were put on the stage and the game read 2.
    #[test]
    fn a_deed_and_its_gate_on_one_datum_place_one_census() {
        let cmp = |state: &str, value: i32| -> delvewright_dsl::StateCompare {
            serde_json::from_value(json!({"state": state, "op": "at-least", "value": value}))
                .expect("a term")
        };
        let (a, b, c) = (
            cmp("state/cake", 1),
            cmp("state/cake", 1),
            cmp("state/pen", 3),
        );
        let need = census_needs([&a, &c, &b].into_iter());
        let got: Vec<(&str, i32)> = need.iter().map(|(x, n)| (x.state.as_str(), *n)).collect();
        assert_eq!(got, vec![("state/cake", 1), ("state/pen", 3)]);
        let d = cmp("state/cake", 2);
        assert_eq!(census_needs([&a, &d].into_iter())[0].1, 2);
    }
}
