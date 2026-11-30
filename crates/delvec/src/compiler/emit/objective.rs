//! Objectives: activation, completion cleanup, and the interact tag.

use super::*;

/// Objective id → function-name-safe token (`obj/talk` → `o_talk`).
pub(super) fn safe_obj_fn(obj_id: &str) -> String {
    format!("o_{}", plan::safe_local(obj_id))
}

/// Scoreboard (dummy, `dw.sys`) holder for the "already holding the item" per-tick
/// collect completion check (gap 13).
pub(super) const COLLECT_HOLD: &str = "dw.hold";

/// The `dw.sys` holder the party's held count of a `collect`'s item is summed
/// into (spec-0141 §3.1): every player's [`COLLECT_HOLD`], added up on the tick
/// that judges the objective.
pub(super) const COLLECT_PARTY: &str = "#hold";

/// The fake-player sentinel on `dw.sys` that guards an objective's activation
/// placement so it runs exactly once, world-wide (gap 13).
pub(super) fn activation_flag(obj_id: &str) -> String {
    format!("#act_{}", plan::safe_local(obj_id))
}

/// Whether the campaign declares any `collect` objective (gates the `dw.hold`
/// scratch declaration so campaigns without collect stay byte-identical).
pub(super) fn has_collect_objective(c: &delvewright_dsl::Campaign) -> bool {
    c.quests
        .content
        .quests
        .iter()
        .flat_map(|q| &q.objectives)
        .any(|o| matches!(o, Objective::Collect { .. }))
}

/// **The stack a `collect`'s holder is filled with** (spec-0111 §4.2), as a
/// command's item argument with its count: the item, its `custom_name` when
/// the collect names it, and — when the collect adopts a holder — the
/// placement's identity ([`crate::compiler::holders::placement_mark`]) as a
/// `custom_data` component. The one spelling every site that places, hands
/// over or restores the stack writes, so the stack a holder carries and the
/// stack a PackTest presents are one item.
pub(super) fn collect_stack(o: &Objective) -> Option<String> {
    let Objective::Collect {
        item,
        count,
        item_name,
        ..
    } = o
    else {
        return None;
    };
    let mut s = delvewright_dsl::Stack::of(item);
    s.name = item_name.clone();
    let site = crate::compiler::holders::placement_mark(o)
        .map(|m| super::stack::Component::site("minecraft:custom_data", m))
        .into_iter()
        .collect();
    Some(format!(
        "{item}{} {count}",
        super::stack::command_suffix(&s, site)
    ))
}

/// **What completes a `collect`, as an item predicate** (spec-0111 §4.2): the
/// item id, narrowed to the stack its holder placed when it adopts one
/// (`<item>[custom_data~<mark>]`). The per-tick held check and every PackTest
/// count read it; the completion advancement reads the same mark through
/// [`collect_advancement_item`].
pub(super) fn collect_predicate(o: &Objective) -> Option<String> {
    let Objective::Collect { item, .. } = o else {
        return None;
    };
    Some(match crate::compiler::holders::placement_mark(o) {
        Some(m) => format!("{item}[custom_data~{m}]"),
        None => item.clone(),
    })
}

/// The `inventory_changed` item predicate of a `collect`'s completion
/// advancement: the item, the count and — for a holder's stack — the
/// placement's `custom_data`, the predicate [`collect_predicate`] writes in
/// command syntax.
pub(super) fn collect_advancement_item(o: &Objective) -> Option<Value> {
    let Objective::Collect { item, count, .. } = o else {
        return None;
    };
    let mut v = json!({ "items": item, "count": { "min": count } });
    if let Some(m) = crate::compiler::holders::placement_mark(o) {
        v["predicates"] = json!({ "minecraft:custom_data": m });
    }
    Some(v)
}

/// The world-placement commands run when an objective ACTIVATES (gap 13): a
/// `collect` chest + item fill, or an `interact`'s window opening (its click
/// box removed where the block acts on its own). Empty for
/// objectives that place nothing (`talk-to`, `kill`, `reach-anchor`) or an
/// unresolvable anchor — both the `tick` activation driver and the
/// `activate_<obj>` function key off this being non-empty, so they never diverge.
pub(super) fn activation_commands(
    plan: &Plan,
    holders: &[crate::compiler::holders::OwnedHolder],
    area: &str,
    o: &Objective,
) -> Vec<String> {
    activation_lines(plan, holders, area, o)
        .into_iter()
        .map(|l| match activation_row(&l) {
            Some(r) => r.command(),
            None => {
                assert!(
                    l.starts_with("item replace entity ")
                        || l.starts_with("data merge entity ")
                        || l.starts_with("kill @e[tag="),
                    "an activation places blocks, items and bodies, fills a holder, or opens \
                     a pressable's window: {l}"
                );
                l
            }
        })
        .collect()
}

/// The ledger row one activation line states (spec-0112 §4): a block, a
/// container item or a body, fired at setup here (the ledger re-reads the
/// function at its own firing). `None` for a line that places nothing the
/// ledger records — a holder entity's `item replace entity` fill and a
/// frame's unfreezing (spec-0111 §3.4) — which is written as it was made.
fn activation_row(line: &str) -> Option<crate::compiler::placed::Placed> {
    let f = crate::compiler::placed::Firing::Setup;
    crate::compiler::placed::Placed::of_summon(f.clone(), line)
        .or_else(|| crate::compiler::placed::Placed::of_block_line(f, line))
}

fn activation_lines(
    plan: &Plan,
    holders: &[crate::compiler::holders::OwnedHolder],
    area: &str,
    o: &Objective,
) -> Vec<String> {
    let mut cmds = Vec::new();
    match o {
        Objective::Collect {
            id,
            anchor,
            fill_count,
            dropped_by,
            ..
        } => {
            // v0.9: a drop-gated collect is provisioned by the fight,
            // not by the world. Place nothing and fill nothing — the item exists
            // only once the boss dies, which is exactly what makes the chain
            // provable (`DW0493`) instead of merely intended.
            if dropped_by.is_some() {
                return cmds;
            }
            // v0.81: a gathered item comes from an act of the world (a line,
            // a bucket); the engine places nothing for it. Where the act is a
            // use on a boxed body, the box steps aside so the use is the
            // body's own (`bodies::owed_uses`).
            if o.collect_gathered() {
                cmds.extend(
                    owed_actors(plan, id.as_str())
                        .into_iter()
                        .filter_map(|a| super::actor::actor_answer_box_kill(plan.campaign, a)),
                );
                return cmds;
            }
            // spec-0111 §3.4: an adopted holder ENTITY — a frame or a stand
            // the piece carries — is filled by `item replace entity` in its
            // first slot, a frame unfrozen to give it up; the engine summoned
            // the body at `setup_finish`.
            let stack = collect_stack(o).expect("a collect has a stack");
            if let Some(lines) = collect_holder_activation(holders, id.as_str(), &stack) {
                return lines;
            }
            // v0.8: an ADOPTED container is prefab furniture standing
            // in the room already — fill it where it stands, place nothing. Absent
            // `holder`, the compiler keeps conjuring its own chest at the
            // anchor exactly as it always has. The adopted cell comes from
            // `plan.collect_fills`, the same resolution `DW0438` proved.
            let adopted = plan
                .collect_fills
                .iter()
                .find(|f| f.objective_id == id.as_str());
            let Some(pos) = adopted
                .map(|f| f.cell)
                .or_else(|| plan.point(area, anchor.as_str()))
            else {
                return cmds;
            };
            // The conjured chest, from the one list the region model reads.
            if let Some((p, block)) = plan::activation_prop(&plan.anchors, area, o) {
                cmds.push(format!("setblock {} {} {} {block}", p[0], p[1], p[2]));
            }
            // The objective's own stack lands in the slot the collect names
            // (`container.0` when it names none); each padding stack repeats it
            // in the slots after it, so the container READS full (vanilla
            // fullness is occupied slots, not stack size). Positional and total
            // — no RNG, nothing to reseed (ADR-0006). The adopted fill's slots
            // are the holder class's one landing rule (spec-0111 §3.4).
            let slots: Vec<String> = adopted.map_or_else(
                || {
                    (0..=*fill_count)
                        .map(|n| format!("container.{n}"))
                        .collect()
                },
                |f| {
                    crate::compiler::holders::collect_slots(
                        delvewright_dsl::holders::HolderFamily::Container,
                        f,
                    )
                },
            );
            for slot in slots {
                cmds.push(format!(
                    "item replace block {} {} {} {slot} with {stack}",
                    pos[0], pos[1], pos[2]
                ));
            }
        }
        Objective::Interact { id, .. } => {
            // spec-0117 §5.1: the block stands from `setup_finish`; activation
            // only opens the window — a block that acts on its own loses its
            // box, so the press is the block's own.
            cmds.extend(super::press::interact_activation(plan, id.as_str()));
        }
        Objective::ReachAnchor { .. }
        | Objective::TalkTo { .. }
        | Objective::Kill { .. }
        | Objective::When { .. } => {}
    }
    cmds
}

/// The actors whose answer box steps aside while gathered collect `oid` is
/// open ([`crate::compiler::bodies::owed_uses`]), each once, in declaration
/// order.
fn owed_actors<'p>(plan: &'p Plan, oid: &str) -> Vec<&'p delvewright_dsl::Actor> {
    let mut out: Vec<&delvewright_dsl::Actor> = Vec::new();
    for u in crate::compiler::bodies::owed_uses(plan.campaign) {
        if u.objective == oid && !out.iter().any(|a| a.id == u.actor.id) {
            out.push(u.actor);
        }
    }
    out
}

/// The commands run when an objective COMPLETES for the pressable it is: an
/// `interact`'s click box returns over its settled block, or a retained box
/// goes when the block is released; a gathered `collect` owed a use on a
/// boxed body stands the box again over a body that still stands.
/// `talk-to`, `kill`, `reach-anchor` and every other `collect` place no
/// pressable and contribute nothing.
pub(super) fn completion_cleanup(plan: &Plan, o: &Objective) -> Vec<String> {
    completion_lines(plan, o)
}

/// spec-0117 §5.1: a completed `interact` keeps its block and answers `done`
/// through its box, which returns where the block acts on its own — unless
/// released, when the block is vanilla's.
fn completion_lines(plan: &Plan, o: &Objective) -> Vec<String> {
    match o {
        Objective::Interact { id, .. } => super::press::interact_completion(plan, id.as_str()),
        Objective::Collect { id, .. } if o.collect_gathered() => owed_actors(plan, id.as_str())
            .into_iter()
            .flat_map(|a| super::actor::actor_answer_box_stand(plan.campaign, a))
            .collect(),
        Objective::ReachAnchor { .. }
        | Objective::Collect { .. }
        | Objective::TalkTo { .. }
        | Objective::Kill { .. }
        | Objective::When { .. } => Vec::new(),
    }
}

/// `(objective id, quest id)` for every `interact` objective, in declared order.
pub(super) fn interact_objectives(c: &delvewright_dsl::Campaign) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for q in &c.quests.content.quests {
        for o in &q.objectives {
            if matches!(o, Objective::Interact { .. }) {
                out.push((o.id().as_str().to_string(), q.id.as_str().to_string()));
            }
        }
    }
    out
}

/// The `interact` and `collect` reward functions their advancements run.
pub(super) fn reward_fns(plan: &Plan) -> Vec<(String, String)> {
    let ns = &plan.namespace;
    let c = plan.campaign;
    let mut fns: Vec<(String, String)> = Vec::new();
    for q in &c.quests.content.quests {
        let qa = quest_active_score(q.id.as_str());
        for o in &q.objectives {
            match o {
                Objective::Interact { id, .. } => {
                    // Human click path: the interaction advancement sets the same
                    // trigger the bot chats; the per-tick handler applies guards.
                    fns.push((
                        format!("i_reward_{}", plan::safe_local(id.as_str())),
                        lines(&[
                            format!(
                                "advancement revoke @s only {ns}:i_{}",
                                plan::safe_local(id.as_str())
                            ),
                            format!(
                                "scoreboard players set @s {} 1",
                                plan::interact_trigger(id.as_str())
                            ),
                        ]),
                    ));
                }
                Objective::Collect { id, .. } => {
                    // inventory_changed reward: complete (if the quest/after/flags
                    // guards hold), then re-arm.
                    fns.push((
                        format!("c_reward_{}", plan::safe_local(id.as_str())),
                        lines(&[
                            format!(
                                "execute{} run function {ns}:complete_{}",
                                pending_guard(plan, o, &qa),
                                safe_obj_fn(id.as_str())
                            ),
                            format!(
                                "advancement revoke @s only {ns}:c_{}",
                                plan::safe_local(id.as_str())
                            ),
                        ]),
                    ));
                }
                _ => {}
            }
        }
    }
    fns
}
