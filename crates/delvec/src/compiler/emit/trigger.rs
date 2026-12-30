//! Environment, step and press triggers.

use super::*;

/// Command storage holding the UUID of the player who most recently struck (or
/// used) a click trigger, for the duration of that trigger's own effect bundle.
///
/// Vanilla writes the clicking player's UUID into the `minecraft:interaction`
/// entity's `attack` / `interaction` record; `data modify … set from entity` is the
/// intended primitive for moving it, and command storage is the intended place to
/// park it. Written at the top of `trig_<id>` and removed at the bottom, so it is
/// live exactly while the trigger's synchronous effects run and can never go stale.
pub(super) const STRIKER_STORAGE: &str = "dw:strike";

/// The storage path under [`STRIKER_STORAGE`] holding the striking player's UUID.
pub(super) const STRIKER_PATH: &str = "player";

/// Whether `t` is a click trigger (`strike` / `strike-npc` / `use`) — the forms
/// whose interaction entity records *which player* acted.
pub(super) fn trigger_is_click(t: &delvewright_dsl::EnvTrigger) -> bool {
    t.on.is_click()
}

/// The tag of the `minecraft:interaction` a click trigger's record is read off:
/// the trigger's own `dw_trig_<id>` (worn by the box it summons, or added to the
/// NPC hitbox or press body it rides), or — for a `strike-assembly`
/// (spec-0082) — the assembly's own hitbox, which the trigger rides without
/// tagging it, since the assembly summons and kills that box itself.
pub(super) fn trigger_carrier_tag(t: &delvewright_dsl::EnvTrigger) -> String {
    match t.on.assembly_target() {
        Some(a) => crate::compiler::assembly::hit_tag(&plan::safe_local(a.as_str())),
        None => format!("dw_trig_{}", plan::safe_local(t.id.as_str())),
    }
}

/// The NBT record a click trigger reads off its interaction entity: a left-click
/// writes `attack`, a right-click writes `interaction`.
pub(super) fn trigger_record(t: &delvewright_dsl::EnvTrigger) -> &'static str {
    match t.on {
        delvewright_dsl::TriggerOn::Use | delvewright_dsl::TriggerOn::UseActor { .. } => {
            "interaction"
        }
        _ => "attack",
    }
}

/// **The advancement criterion that names the player for a press of this
/// kind** — the one table the press dispatch is read off.
///
/// A right-click on an interaction entity is reported by
/// `minecraft:player_interacted_with_entity`; a left-click on one by
/// `minecraft:player_hurt_entity`, which vanilla grants to the attacking player
/// with the interaction as `this` (`Interaction.skipAttackInteraction`,
/// measured on the pinned jar: `docs/reference/click-attribution.md` §3, its
/// instrument `tools/maintenance/probe-click-attribution.py`). A step is named by
/// the cell's selector on the tick, not by a criterion, and an approach by
/// nothing. `EnvTrigger::attributes_its_actor` is the DSL-side statement of the
/// same table, held equal to it by an agreement test.
pub fn press_criterion(on: &delvewright_dsl::TriggerOn) -> Option<&'static str> {
    use delvewright_dsl::TriggerOn;
    match on {
        TriggerOn::Use | TriggerOn::UseActor { .. } => {
            Some("minecraft:player_interacted_with_entity")
        }
        TriggerOn::Strike
        | TriggerOn::StrikeNpc { .. }
        | TriggerOn::StrikeAssembly { .. }
        | TriggerOn::StrikeActor { .. } => Some("minecraft:player_hurt_entity"),
        // spec-0134 §2/§3: the shooter and the holder are named by their own
        // criteria (`shot_criterion`, `use_item_criterion`), not an interaction.
        TriggerOn::Shot => Some("minecraft:target_hit"),
        TriggerOn::UseItem { .. } => Some("minecraft:using_item"),
        TriggerOn::Step | TriggerOn::Approach { .. } | TriggerOn::When { .. } | TriggerOn::Wipe => {
            None
        }
    }
}

/// Whether the player whose click fired this trigger is captured: its effect
/// tree reaches an `unleash-actor`, the only reason to. Campaigns that never
/// unleash from a click stay byte-identical.
pub(super) fn trigger_captures(t: &delvewright_dsl::EnvTrigger) -> bool {
    trigger_is_click(t) && trigger_unleashes(t)
}

/// Whether a trigger's bundle unleashes an actor, at any depth.
pub(super) fn trigger_unleashes(t: &delvewright_dsl::EnvTrigger) -> bool {
    let mut all = Vec::new();
    for e in &t.effects {
        push_effect_deep(e, &mut all);
    }
    all.iter()
        .any(|e| matches!(&e.verb, Verb::UnleashActor { .. }))
}

/// **The actors a click can provoke** (spec-0132 §3.1): every actor an
/// `unleash-actor` names at the TOP LEVEL of a click trigger's own bundle — the
/// one place the striker is held — whose species has a target primitive
/// ([`aggro_lock_lines`]) and that does not enter. Each gets `unleash_struck_<id>`
/// (the plain arrival, then the lock), called from that bundle alone; every
/// other `unleash-actor` — a story beat, a nested timeline, an approach — calls
/// `unleash_<id>`, which holds no lock line at all, so no stale or foreign
/// striker can ever seed a body nobody struck. An entering actor arrives the way
/// its kind does, with no target: its kind's own hearing and sniff find the
/// walker (`warden-behaviour.md` §6).
pub(super) fn struck_unleashed(c: &delvewright_dsl::Campaign) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for t in c
        .quests
        .content
        .triggers
        .iter()
        .filter(|t| trigger_is_click(t))
    {
        for e in &t.effects {
            let Verb::UnleashActor { actor } = &e.verb else {
                continue;
            };
            let Some(a) = c.quests.content.actors.iter().find(|a| a.id == *actor) else {
                continue;
            };
            if a.entrance.is_none()
                && !aggro_lock_lines(&a.entity, &plan::safe_local(a.id.as_str())).is_empty()
            {
                out.insert(a.id.as_str().to_string());
            }
        }
    }
    out
}

/// `DW0426`: every click trigger must be anchored somewhere a player can click.
///
/// Build tier (exit 3), raised before any function is emitted. The trigger
/// declares an anchor, a click and a full effect bundle, and the press lands on
/// nothing — the beat never happens and every board stays green, which is the
/// unbound-vacuity class this whole task came out of.
pub(super) fn check_trigger_bodies(
    plan: &Plan,
) -> Result<crate::compiler::pressable::PressLedger, BuildFailure> {
    let mut ledger = crate::compiler::pressable::PressLedger {
        bodies: crate::compiler::pressable::PressLedger::bodies_of(plan),
        presses: Vec::new(),
    };
    // Every trigger this build EMITS, not only the campaign's own: an answer
    // the compiler synthesizes lands on a body exactly as an authored click
    // does, and a proof that walked the authored list alone would leave the
    // compiler's own presses unexamined and the ledger's count short.
    for t in &plan.emitted_triggers_unlocalized() {
        // A position trigger has no body to press; a `step`'s cell is judged by
        // `DW0917` against the assembled world instead.
        if !t.on.is_click() {
            continue;
        }
        // spec-0119: a body's answer lands on the box its body owns.
        if let Some(a) = crate::compiler::bodies::answer_of(plan.campaign, t.id.as_str()) {
            ledger.push(
                t.id.as_str(),
                t.on.kind(),
                a.body.id(),
                &crate::compiler::pressable::describe(&crate::compiler::pressable::trigger_body(
                    plan, t,
                )),
            );
            continue;
        }
        // A `strike-assembly` (spec-0082) lands on the assembly's own hitbox.
        if let Some(a) = t.on.assembly_target() {
            let placed = crate::compiler::assembly::placed(plan);
            if let Some(p) = placed.iter().find(|p| p.decl.id == *a)
                && let Some(h) = &p.decl.hitbox
            {
                ledger.push(
                    t.id.as_str(),
                    t.on.kind(),
                    &p.decl.at.display(),
                    &format!(
                        "rides assembly `{a}`'s hitbox, {} x {} standing on {:?}",
                        h.width,
                        h.height,
                        p.hitbox_cell()
                    ),
                );
            }
            continue;
        }
        // A `strike-npc`, and a `strike` at an NPC's stand, ride the NPC.
        if npc_ridden_by(plan, t).is_some() {
            ledger.push(
                t.id.as_str(),
                t.on.kind(),
                t.at_anchor().unwrap_or("-"),
                "rides the NPC's dialogue hitbox",
            );
            continue;
        }
        let Some(at) = t.at_anchor() else {
            continue;
        };
        if let Some(message) = crate::compiler::pressable::region_anchor_refusal(plan, t) {
            return Err(BuildFailure::Diagnostic {
                code: delvewright_dsl::PRESS_TARGET_UNREAL,
                message,
            });
        }
        let body = crate::compiler::pressable::trigger_body(plan, t);
        if body != crate::compiler::pressable::Body::Nothing {
            ledger.push(
                t.id.as_str(),
                t.on.kind(),
                at,
                &crate::compiler::pressable::describe(&body),
            );
            continue;
        }
        return Err(BuildFailure::Diagnostic {
            code: crate::compiler::pressable::DW_TRIGGER_UNPRESSABLE,
            message: format!(
                "trigger `{}` watches a `{}` on anchor `{}`, but nothing at that anchor is \
                 pressable: it resolves to no placed point with a block, so the compiler has no \
                 cell to put the trigger's block at and the press can never land. The trigger's \
                 effects would simply never run, with every check green. Prescription: {}, or \
                 drop the trigger.",
                t.id,
                t.on.kind(),
                at,
                delvewright_dsl::Placement::of(plan.campaign).anchor_remedy(
                    "anchor it on a point a prefab provides (anchor names come from prefab \
                     metadata; do NOT invent one)"
                ),
            ),
        });
    }
    Ok(ledger)
}

/// The three gate fragments a trigger's dispatch clause carries: its
/// at-most-once guard, its forbidden flags and its required flags and state.
/// One authority for [`env_trigger_tick`], the assembly PackTest that runs the
/// very clause a blow on a hitbox meets (spec-0082), and [`press_dispatch_fn`],
/// which re-states the gate for a presser trigger.
///
/// **Every fragment is space-TERMINATED** (`unless score … matches 1 `) or
/// empty, so a caller concatenates them straight in front of the next clause
/// or `run`. The required half is assembled from [`party_flag_gate`] and
/// [`state_cond`], which are space-PREFIXED, and re-spaced here once: a caller
/// that spliced the prefixed form in front of `run` shipped `… matches 1run`
/// (and `execute  if …`), which 1.21.11 refuses.
pub(super) fn trigger_poll_guards(
    plan: &Plan,
    t: &delvewright_dsl::EnvTrigger,
) -> (String, String, String) {
    let id = plan::safe_local(t.id.as_str());
    let once_guard = if t.once {
        format!("unless score #trig_{id} dw.sys matches 1 ")
    } else {
        String::new()
    };
    // Flags are party state (spec-0018): the gate is a single `#party` read,
    // positive and negative alike. `unless … matches 1` is unset-safe (an
    // uninitialized flag score counts as "not set").
    let required = format!(
        "{}{}{}",
        party_flag_gate(t.gate().written().requires_flags),
        // DSL v0.10 (spec-0031). A trigger's arming gate is a party predicate
        // (`DW0503` keeps `player`-scoped data out of it).
        state_cond(plan, t.gate().written().requires_state, false),
        // spec-0145 §5.1: each condition the trigger requires.
        condition_cond(
            plan,
            &t.gate()
                .written()
                .requires_conditions
                .iter()
                .map(|c| c.as_str().to_string())
                .collect::<Vec<_>>()
        )
    );
    let flag_guard = if required.is_empty() {
        required
    } else {
        format!("{} ", required.trim_start())
    };
    let forbid_guard: String = t
        .gate()
        .written()
        .forbids_flags
        .iter()
        .map(|f| {
            format!(
                "unless score {} {} matches 1 ",
                plan::PARTY,
                plan::flag_score(f.as_str())
            )
        })
        .collect();
    // spec-0117 §5.3: a trigger that `serves` a thing is open only while that
    // thing is open — its objective pending (the objective's own
    // `pending_guard`, read, not restated) or its gate sealed.
    let mut flag_guard = flag_guard;
    match &t.serves {
        Some(delvewright_dsl::Serves::Objective(o)) => {
            if let Some((q, obj)) = plan.campaign.quests.content.quests.iter().find_map(|q| {
                q.objectives
                    .iter()
                    .find(|x| x.id().as_str() == o.as_str())
                    .map(|x| (q, x))
            }) {
                let pg = serving_guard(plan.campaign, obj, &quest_active_score(q.id.as_str()));
                flag_guard.push_str(&format!("{} ", pg.trim()));
            }
        }
        Some(delvewright_dsl::Serves::Gate(g)) => {
            flag_guard.push_str(&super::press::gate_terms(plan, g.as_str()).0);
            // A shortcut door's own answer speaks only to a presser on its
            // sealed side; the far side hears the shortcut's `not_yet`.
            if t.addresses_presser() {
                flag_guard.push_str(&super::press::side_term(plan, g.as_str(), true));
            }
        }
        None => {}
    }
    // spec-0117 §5.2: an answer is held to the one state it answers.
    if let Some((_, g)) = super::press::answer_guard(plan, t) {
        flag_guard.push_str(&g);
    }
    (once_guard, forbid_guard, flag_guard)
}

/// A click trigger's tick clause and the clear that consumes its record:
/// `(poll, clear)`.
///
/// The two click streams are separate NBT fields on ONE
/// `minecraft:interaction`: a left-click writes `attack`, a right-click writes
/// `interaction`. That is what lets a `strike-npc` trigger share the hitbox
/// with the NPC's dialogue — the dialogue advancement reads the right-click,
/// this reads the left-click, and neither consumes the other's record. The
/// poll fires when the interaction entity has recorded the event and (if
/// gated) the party holds the flags; the clear removes the record. The
/// carrier is the trigger's own tag, or — for a `strike-assembly` — the
/// assembly's hitbox (spec-0082 §4.3).
/// Whether a trigger's body is a block a hand presses (spec-0093 §6.5) — read
/// from the one authority, [`crate::compiler::pressable::trigger_body`].
pub(super) fn trigger_is_block_bound(plan: &Plan, t: &delvewright_dsl::EnvTrigger) -> bool {
    matches!(
        crate::compiler::pressable::trigger_body(plan, t),
        crate::compiler::pressable::Body::Block { .. }
    )
}

/// The `minecraft:default_block_use` criterion for a press of `block` at `cell`
/// (spec-0093 §6.5): vanilla's own report that a player used a block with its
/// default interaction — a lever flipped, a button pressed — held to the block's
/// id and its exact position, so a lever elsewhere fires nothing here. The
/// `location` conditions are loot-table predicates, as the pinned format spells
/// them.
pub(super) fn block_use_criterion(block: &str, cell: [i32; 3]) -> serde_json::Value {
    let id = crate::compiler::pressable::block_id(block);
    // The criterion hands its predicates the block's CENTRE (`x + 0.5`), so the
    // range is the whole cell `[x, x + 1]`, which the centre is inside and the
    // neighbouring cells' centres are not.
    let cell_span = |v: i32| json!({ "min": v, "max": v + 1 });
    json!({
        "trigger": "minecraft:default_block_use",
        "conditions": {
            "location": [{
                "condition": "minecraft:location_check",
                "predicate": {
                    "block": { "blocks": [id] },
                    "position": {
                        "x": cell_span(cell[0]),
                        "y": cell_span(cell[1]),
                        "z": cell_span(cell[2])
                    }
                }
            }]
        }
    })
}

pub(super) fn click_trigger_poll(plan: &Plan, t: &delvewright_dsl::EnvTrigger) -> (String, String) {
    let ns = &plan.namespace;
    let id = plan::safe_local(t.id.as_str());
    let (once_guard, forbid_guard, flag_guard) = trigger_poll_guards(plan, t);
    let rec = trigger_record(t);
    let carrier = trigger_carrier_tag(t);
    if let Some(n) = super::confirm::trigger_number(plan, t) {
        // spec-0156: the question is the clicking player's, whom the record
        // names: `on attacker` for a blow, `on target` for a use.
        let who = if rec == "attack" {
            "attacker"
        } else {
            "target"
        };
        return (
            format!(
                "execute {once_guard}{forbid_guard}{flag_guard}as @e[tag={carrier},nbt={{{rec}:{{}}}}] \
                 on {who} run function {ns}:{}",
                super::confirm::ask_fn(n)
            ),
            format!("execute as @e[tag={carrier}] run data remove entity @s {rec}"),
        );
    }
    (
        format!(
            "execute {once_guard}{forbid_guard}if entity @e[tag={carrier},nbt={{{rec}:{{}}}}] {flag_guard}run function {ns}:trig_{id}"
        ),
        format!("execute as @e[tag={carrier}] run data remove entity @s {rec}"),
    )
}

/// Environment-trigger per-tick checks for the `tick` function. Empty for a
/// campaign with no triggers.
///
/// **Two phases, not one, for the click triggers** (round-8 island QA). A click
/// trigger is `if <record present> run <effects>` followed by `data remove` of the
/// record — the removal is what makes a held-down click fire exactly once. Emitting
/// that pair *per trigger*, inline, is only sound while at most one trigger reads a
/// given interaction entity. Several `strike-npc` triggers legitimately ride ONE
/// NPC hitbox (see [`npc_hitbox_trigger_tags`]) — the island's giant carries
/// `wake-the-giant` (requires `flag/asleep`) and `his-house` (forbids it), one
/// hitbox, mutually exclusive gates. Inline removal made the FIRST-DECLARED trigger
/// consume the record even when its own gate was shut, so `his-house` could never
/// see a click and never fired: a suppressed trigger starved its siblings, and which
/// one starved depended on declaration order.
///
/// So the record is read by every trigger first and cleared afterwards: all fire
/// clauses in declaration order, then all clear clauses. The semantics become
/// order-independent — every trigger sharing a hitbox sees the same click, and each
/// fires exactly when its own gate says so. Consumption is unchanged (the record is
/// gone by the end of the same `tick` pass, so a held click still fires once).
///
/// Byte impact: a campaign whose click triggers are its last-declared triggers is
/// unchanged; any other ordering moves the clear clauses to the end of the block.
pub(super) fn env_trigger_tick(plan: &Plan, chrome: &delvewright_dsl::Chrome) -> Vec<String> {
    use delvewright_dsl::TriggerOn;
    let ns = &plan.namespace;
    let mut out = Vec::new();
    // Phase 2, accumulated while phase 1 is emitted: `(tag, record)` for every
    // click trigger, in declaration order (deterministic).
    let mut clears: Vec<String> = Vec::new();
    for t in &plan.emitted_triggers(chrome) {
        // A `presser` trigger is not polled at all (DSL v0.11): its dispatch is a
        // `player_interacted_with_entity` advancement, which is the only vanilla
        // primitive that knows WHO pressed. It therefore also emits no `data
        // remove` — an advancement observes the click without consuming it, which
        // is what lets a press answer share one hitbox with a polled trigger and
        // neither eat the other's record (round-8: adjudicate conditionally,
        // consume unconditionally).
        // A `step` is polled whoever it addresses: a body in the cell is the
        // event, and with `presser` the same selector names the actor.
        if matches!(t.on, TriggerOn::Step) {
            out.extend(step_trigger_poll(plan, t));
            continue;
        }
        // spec-0145 §5.3: a `when` is polled whoever it addresses — the
        // condition's turn to true is the event, and a `player` condition's
        // member is its presser.
        if matches!(t.on, TriggerOn::When { .. }) {
            out.extend(when_trigger_poll(plan, t));
            continue;
        }
        if t.addresses_presser() {
            continue;
        }
        // spec-0093 §6.5: a block a hand presses is dispatched by its
        // `default_block_use` advancement, not read off a record on the tick.
        if trigger_is_block_bound(plan, t) {
            continue;
        }
        let id = plan::safe_local(t.id.as_str());
        let (once_guard, forbid_guard, flag_guard) = trigger_poll_guards(plan, t);
        match &t.on {
            TriggerOn::Strike
            | TriggerOn::Use
            | TriggerOn::StrikeNpc { .. }
            | TriggerOn::StrikeAssembly { .. }
            | TriggerOn::StrikeActor { .. }
            | TriggerOn::UseActor { .. } => {
                let (poll, clear) = click_trigger_poll(plan, t);
                out.push(poll);
                // Several triggers may ride one hitbox (an NPC's, an
                // assembly's); it is cleared once, after every one of them has
                // been offered it.
                if !clears.contains(&clear) {
                    clears.push(clear);
                }
            }
            TriggerOn::Approach { range } => {
                if let Some(p) = t.at_anchor().and_then(|at| anchor_point_any(plan, at)) {
                    // spec-0156: an approach that asks does so once per
                    // approach: its latch comes down when nobody is in range.
                    if let Some(n) = super::confirm::trigger_number(plan, t) {
                        let near = format!("entity @a[distance=..{range}{}]", observer_guard(plan));
                        let latch = super::confirm::approach_latch(n);
                        out.push(format!(
                            "execute positioned {} {} {} unless {near} run scoreboard players set \
                             {latch} 0",
                            p[0], p[1], p[2]
                        ));
                        out.push(format!(
                            "execute {once_guard}{forbid_guard}{}unless score {latch} matches 1 \
                             positioned {} {} {} if {near} {flag_guard}run function {ns}:{}",
                            super::confirm::free_guard(plan, t),
                            p[0],
                            p[1],
                            p[2],
                            super::confirm::ask_fn(n)
                        ));
                        continue;
                    }
                    // The proximity test stays per-player (`@a[distance=…]` — SOME
                    // party member walked in); the flag gate is a party read
                    // alongside it, no longer merged into the selector.
                    out.push(format!(
                        "execute {once_guard}{forbid_guard}positioned {} {} {} if entity @a[distance=..{range}{}] {flag_guard}run function {ns}:trig_{id}",
                        p[0], p[1], p[2], observer_guard(plan)
                    ));
                }
            }
            // Polled above.
            TriggerOn::Step => {}
            // Polled above.
            TriggerOn::When { .. } => {}
            // Dispatched after the respawn edge ([`wipe_trigger_tick`]).
            TriggerOn::Wipe => {}
            // spec-0134 §2/§3: dispatched by their own advancements, which
            // name the shooter and the holder; nothing is polled.
            TriggerOn::Shot | TriggerOn::UseItem { .. } => {}
        }
    }
    out.extend(clears);
    out
}

/// The selector terms for a body standing in a step cell: a player whose
/// hitbox is in the cell, and who is not only watching. One authority for a
/// plate or tripwire trap's detection ([`trap_fire_tick`]) and a `step`
/// trigger's ([`step_trigger_poll`]), so the two fire on the same body.
pub(super) fn step_cell_terms(c: [i32; 3]) -> String {
    format!("{},tag=!{CUTSCENE_TAG}", step_cell_box(c))
}

/// The volume half of [`step_cell_terms`]: the one block at `c`.
pub(super) fn step_cell_box(c: [i32; 3]) -> String {
    format!("x={},dx=0,y={},dy=0,z={},dz=0", c[0], c[1], c[2])
}

/// The tick clauses of a `step` trigger.
///
/// **Party.** Edge-latched on `#stp_<id>`: `step_<id>` sets it when it
/// dispatches, and it is cleared once no player is in the cell, so a plate
/// stood on fires once and fires again only after it is stepped off and on —
/// the shape a plate or tripwire trap's `rearm` has.
///
/// **Presser.** The same selector, run `as` each player in the cell who does
/// not carry `dw_stp_<id>`; `step_<id>` tags that player, and the tag comes off
/// when they leave the cell. So every player who steps on is dispatched once
/// per step, as `@s` — the act and the actor are one fact, a body in the cell,
/// and nothing about who acted is inferred after the event.
pub(super) fn step_trigger_poll(plan: &Plan, t: &delvewright_dsl::EnvTrigger) -> Vec<String> {
    let ns = &plan.namespace;
    let id = plan::safe_local(t.id.as_str());
    let Some(c) = t.at_anchor().and_then(|at| anchor_point_any(plan, at)) else {
        return Vec::new();
    };
    let sel = step_cell_terms(c);
    let free = super::confirm::free_guard(plan, t);
    if t.addresses_presser() {
        return vec![
            format!("execute {free}as @a[{sel},tag=!{STEP_TAG}{id}] run function {ns}:step_{id}"),
            format!(
                "execute as @a[tag={STEP_TAG}{id}] unless entity @s[{}] run tag @s remove \
                 {STEP_TAG}{id}",
                step_cell_box(c)
            ),
        ];
    }
    let (once_guard, forbid_guard, flag_guard) = trigger_poll_guards(plan, t);
    vec![
        format!(
            "execute {free}{once_guard}{forbid_guard}unless score #stp_{id} dw.sys matches 1 if \
             entity @a[{sel}] {flag_guard}run function {ns}:step_{id}"
        ),
        format!("execute unless entity @a[{sel}] run scoreboard players set #stp_{id} dw.sys 0"),
    ]
}

/// The tag a `presser` `step` trigger puts on a player standing in its cell,
/// suffixed with the trigger's safe id.
pub(super) const STEP_TAG: &str = "dw_stp_";

/// The tag a `when` trigger over a `player` condition puts on a member whose
/// condition holds this tick, suffixed with the trigger's safe id.
pub(super) const WHEN_NOW_TAG: &str = "dw_whn_";

/// **The tick clauses of a `when` trigger** (spec-0145 §5.3): polled on the
/// tick, after the condition tick, and edge-latched, as a `step` is.
///
/// The condition is read as a gate reads it (`plan::condition_gate_terms`):
/// a story-only condition as its lowered terms, which read the state the
/// proofs read; any other as its own score.
///
/// **Party.** `#whn_<id>` is set to whether the condition holds now; the
/// latch `#wh_<id>` comes down whenever it does not; the trigger fires when
/// it holds, the latch is down and its own gate is open, and `when_<id>`
/// raises the latch. So it fires on each turn to true, and on arming where
/// the condition already holds.
///
/// **Player.** The same per member, with tags: each member whose condition
/// holds is marked `dw_whn_<id>`, a member it does not hold for loses the
/// latch `dw_wh_<id>`, and the trigger fires as each marked, unlatched member
/// — its presser — whose `when_<id>` latches them.
pub(super) fn when_trigger_poll(plan: &Plan, t: &delvewright_dsl::EnvTrigger) -> Vec<String> {
    let ns = &plan.namespace;
    let id = plan::safe_local(t.id.as_str());
    let Some(condition) = t.on.when_condition() else {
        return Vec::new();
    };
    let terms: String = plan::condition_gate_terms(plan.campaign, condition.as_str())
        .iter()
        .map(|g| format!(" {}", g.clause(false)))
        .collect();
    let (once_guard, forbid_guard, flag_guard) = trigger_poll_guards(plan, t);
    let free = super::confirm::free_guard(plan, t);
    if plan::condition_is_party(plan.campaign, condition.as_str()) {
        let now = format!("#whn_{id} dw.sys");
        let latch = format!("#wh_{id} dw.sys");
        return vec![
            format!("scoreboard players set {now} 0"),
            format!("execute{terms} run scoreboard players set {now} 1"),
            format!("execute if score {now} matches 0 run scoreboard players set {latch} 0"),
            format!(
                "execute {free}{once_guard}{forbid_guard}unless score {latch} matches 1 if score \
                 {now} matches 1 {flag_guard}run function {ns}:when_{id}"
            ),
        ];
    }
    let now = format!("{WHEN_NOW_TAG}{id}");
    let latch = format!("{}{id}", plan::WHEN_TAG);
    vec![
        format!("tag @a remove {now}"),
        format!("execute as @a{terms} run tag @s add {now}"),
        format!("tag @a[tag=!{now}] remove {latch}"),
        format!(
            "execute {free}as @a[tag={now},tag=!{latch}] {once_guard}{forbid_guard}{flag_guard}run \
             function {ns}:when_{id}"
        ),
    ]
}

/// The dispatch function of a `when` trigger (spec-0145 §5.3): `when_<id>`,
/// which raises the latch [`when_trigger_poll`] reads — the party's score, or
/// the member's tag — and runs `trig_<id>`. Reached from a tick clause that
/// already carries the trigger's gate.
pub(super) fn when_dispatch_fn(
    plan: &Plan,
    t: &delvewright_dsl::EnvTrigger,
    id: &str,
) -> (String, String) {
    let party =
        t.on.when_condition()
            .is_none_or(|k| plan::condition_is_party(plan.campaign, k.as_str()));
    let latch = if party {
        format!("scoreboard players set #wh_{id} dw.sys 1")
    } else {
        format!("tag @s add {}{id}", plan::WHEN_TAG)
    };
    (
        format!("when_{id}"),
        lines(&[latch, super::confirm::trigger_call(plan, t)]),
    )
}

/// The dispatch function of a `step` trigger: `step_<id>`, which latches the
/// step ([`step_trigger_poll`]) and runs `trig_<id>`.
///
/// A party step reaches it from a tick clause that already carries the
/// trigger's gate. A presser step reaches it once per player who steps on, so
/// the gate — `once`, the forbidden flags, the required flags and state — is
/// stated here, spelled by [`trigger_poll_guards`] as the tick spells it.
pub(super) fn step_dispatch_fn(
    plan: &Plan,
    t: &delvewright_dsl::EnvTrigger,
    id: &str,
) -> (String, String) {
    let call = super::confirm::trigger_call(plan, t);
    if !t.addresses_presser() {
        return (
            format!("step_{id}"),
            lines(&[
                format!("scoreboard players set #stp_{id} dw.sys 1"),
                super::confirm::trigger_call(plan, t),
            ]),
        );
    }
    let (once_guard, forbid_guard, flag_guard) = trigger_poll_guards(plan, t);
    let conds = format!("{once_guard}{forbid_guard}{}", flag_guard.trim_start());
    let conds = conds.trim_end();
    let dispatch = if conds.is_empty() {
        call
    } else {
        format!("execute {conds} run {call}")
    };
    let mut body = vec![format!("tag @s add {STEP_TAG}{id}")];
    if let Some((prelude, _)) = super::press::answer_guard(plan, t) {
        body.push(prelude);
    }
    body.push(dispatch);
    (format!("step_{id}"), lines(&body))
}

/// Environment-trigger effect functions (`trig_<id>`). A trigger is a **party
/// event** (spec-0018): the beat fires once and its player-facing effects address
/// `@a` on their own (see [`Audience::Party`]), so the bundle is emitted plainly
/// — no outer `as @a`, which under party state would fire every `fill`, driver
/// start and party-holder write once per player. `once` sets a global sentinel so
/// the trigger fires at most once.
///
/// The function is dispatched from `env_trigger_tick` without an executor for an
/// `approach`/`strike`/`use` trigger, so nothing here may rely on `@s` — the
/// party model means nothing needs to.
///
/// **`#trig_<id>` is written by every trigger, not only `once` ones** (round-8).
/// `once` *reads* it as its at-most-once guard, but the write is what makes trigger
/// dispatch observable at all: without it a repeatable trigger firing leaves no
/// machine-readable trace, and the shared-hitbox starvation bug — where a trigger
/// simply never fired — was invisible to every automated check the repo had. One
/// scoreboard write on a rare event buys a PackTest that can assert *which* of two
/// triggers on one hitbox actually ran (`v06_shared_hitbox`). Byte impact: one added
/// line per non-`once` trigger function.
///
/// **An `audience: presser` trigger reverses both of those** (DSL v0.11). Its
/// bundle is emitted under [`Audience::Solo`] — `@s` is the player who pressed —
/// and it is reached from a second, tiny function [`press_dispatch_fn`] that the
/// interaction advancement rewards, rather than from the tick. Everything else is
/// identical, which is the point: a press answer is not a mechanism, it is this
/// mechanism with a different addressee.
pub(super) fn env_trigger_fns(
    plan: &Plan,
    chrome: &delvewright_dsl::Chrome,
) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for t in &plan.emitted_triggers(chrome) {
        let id = plan::safe_local(t.id.as_str());
        if matches!(t.on, delvewright_dsl::TriggerOn::Step) {
            out.push(step_dispatch_fn(plan, t, &id));
        } else if matches!(t.on, delvewright_dsl::TriggerOn::When { .. }) {
            out.push(when_dispatch_fn(plan, t, &id));
        } else if t.addresses_presser()
            || trigger_is_block_bound(plan, t)
            || act_criterion(plan, t).is_some()
        {
            out.push(press_dispatch_fn(plan, t, &id));
        }
        let mut body: Vec<String> = Vec::new();
        body.push(format!("scoreboard players set #trig_{id} dw.sys 1"));
        // The fired marker a critical-path `trigger` step passes on — the same
        // anchored channel an objective's completion uses, with the trigger's own
        // id as the token, broadcast before any effect can teleport or end the
        // delve. Only a trigger a path could perform carries one
        // (`plan::trigger_may_be_performed`), so no other bundle moves a byte.
        if plan::trigger_may_be_performed(plan.campaign, t) {
            body.push(plan::tell_harness(&json!({
                "text": plan::marker_line(&plan.namespace, t.id.as_str()),
                "color": "dark_gray"
            })));
        }
        // Striker capture. The click record is still on
        // the hitbox here — `env_trigger_tick` clears every record only after every
        // trigger has been offered it — so this is the one place the acting player's
        // UUID is knowable. Parked in storage rather than passed as an argument
        // because `unleash-actor` may sit behind any amount of nesting inside this
        // bundle, and removed again below so it can never leak into a later beat.
        let capture = trigger_captures(t);
        // A trigger that asked first is reached after the record is gone:
        // `cf_do_<n>` has parked the player who began it (spec-0156).
        if capture && t.confirm.is_none() {
            let rec = trigger_record(t);
            body.push(format!(
                "data modify storage {STRIKER_STORAGE} {STRIKER_PATH} set from entity @e[tag={},limit=1] {rec}.player",
                trigger_carrier_tag(t)
            ));
        }
        // The trigger's own flag gate is already proven by `env_trigger_tick`
        // (or by `press_<id>`) before it dispatches here; each effect still
        // carries its own gate.
        let struck = if capture {
            struck_unleashed(plan.campaign)
        } else {
            BTreeSet::new()
        };
        for e in &t.effects {
            let mut lines_of: Vec<String> = Vec::new();
            emit_gated_effect(plan, e, trigger_audience(t), &mut lines_of);
            // A top-level unleash of an actor this click provokes calls its
            // struck arrival, which locks the twin onto the striker held here.
            if let Verb::UnleashActor { actor } = &e.verb
                && struck.contains(actor.as_str())
            {
                let safe = plan::safe_local(actor.as_str());
                let plain = format!("function {}:unleash_{safe}", plan.namespace);
                let provoked = format!("function {}:unleash_struck_{safe}", plan.namespace);
                for l in &mut lines_of {
                    if l.ends_with(&plain) {
                        *l = format!("{}{provoked}", &l[..l.len() - plain.len()]);
                    }
                }
            }
            body.extend(lines_of);
        }
        if capture {
            body.push(format!(
                "data remove storage {STRIKER_STORAGE} {STRIKER_PATH}"
            ));
        }
        // spec-0117 §5.2: an answer writes its trace and plays the refusal cue.
        if let Some(a) = crate::compiler::pressable::answer_of(plan, t.id.as_str()) {
            body.extend(super::press::answer_body_tail(plan, a));
        }
        out.push((format!("trig_{id}"), lines(&body)));
    }
    out
}

/// The audience one trigger's bundle is emitted under.
///
/// [`root_audience`] answers for the root *class*, and remains the authority the
/// DSL's `EffectRootKind::runs_with_acting_player` is bound to. A trigger is the
/// one root whose audience is a per-declaration fact (DSL v0.11), and this is
/// where that is resolved — bound to the DSL by
/// `EffectRootOwner::runs_with_acting_player`, which `DW0503` reads, so the
/// validator and the emitter cannot disagree about whether `@s` exists.
pub(super) fn trigger_audience(t: &delvewright_dsl::EnvTrigger) -> Audience {
    if t.addresses_presser() {
        Audience::Solo
    } else {
        root_audience(delvewright_dsl::EffectRootKind::Trigger)
    }
}

/// The advancement reward function of an `audience: presser` trigger (DSL v0.11):
/// `press_<id>`, which revokes its own grant and then runs the trigger's bundle
/// **as the player who right-clicked**.
///
/// This is `seal_hint_<safe>` generalized off the verb it was built onto. The
/// revoke is what makes the object answer *every* press rather than only the
/// first — a wall is not consumed by being asked — and `once`, the flag gate and
/// the state gate are re-stated here because for a presser trigger this function
/// takes the place of the tick clause that would otherwise have carried them.
/// They are the trigger's own, read from [`trigger_poll_guards`] — the one
/// authority `env_trigger_tick` reads — so the two dispatch routes gate
/// identically.
pub(super) fn press_dispatch_fn(
    plan: &Plan,
    t: &delvewright_dsl::EnvTrigger,
    id: &str,
) -> (String, String) {
    let ns = &plan.namespace;
    let (once_guard, forbid_guard, flag_guard) = trigger_poll_guards(plan, t);
    // An ungated press answer — which is every one the compiler synthesizes —
    // calls its bundle outright. `execute run function …` is legal and would
    // work, but a conditionless `execute` in shipped output reads as a guard
    // somebody deleted.
    let call = super::confirm::trigger_call(plan, t);
    let dispatch = if once_guard.is_empty() && forbid_guard.is_empty() && flag_guard.is_empty() {
        call
    } else {
        format!("execute {once_guard}{forbid_guard}{flag_guard}run {call}")
    };
    let mut body = vec![format!("advancement revoke @s only {ns}:press_{id}")];
    // An answer reads its owner's state, computed as the presser, first.
    if let Some((prelude, _)) = super::press::answer_guard(plan, t) {
        body.push(prelude);
    } else if plan.answers().iter().any(|a| {
        a.owner
            == crate::compiler::pressable::Owner::Trigger {
                id: t.id.as_str().to_string(),
            }
    }) {
        // The act: a press that acts marks its presser for this tick, so the
        // trigger's `done` answer on the same report stays quiet.
        let tag = super::press::acted_tag(&format!("trig_{id}"));
        body.push(
            if once_guard.is_empty() && forbid_guard.is_empty() && flag_guard.is_empty() {
                format!("tag @s add {tag}")
            } else {
                format!("execute {once_guard}{forbid_guard}{flag_guard}run tag @s add {tag}")
            },
        );
    }
    body.push(dispatch);
    (format!("press_{id}"), lines(&body))
}

/// The span a criterion's position predicate gives one cell, grown by
/// `grow` blocks on each side.
fn cell_span(v: i32, grow: f64) -> serde_json::Value {
    json!({ "min": f64::from(v) - grow, "max": f64::from(v) + 1.0 + grow })
}

/// How far past the target block's faces an arrow that struck it may stand
/// when the criterion reads it: an arrow stops at the face, its centre
/// outside the cell by at most its own half-length.
pub(super) const SHOT_FACE_MARGIN: f64 = 0.5;

/// **The criterion that names the player for a shot or a raised item**
/// (spec-0134 §2/§3), or `None` for every other kind and for one whose place
/// does not resolve.
///
/// A `shot`: `minecraft:target_hit`, granted to the shooting player, its
/// `projectile` bounded to the target's cell (grown by [`SHOT_FACE_MARGIN`]).
/// A `use-item`: `minecraft:using_item` with the item, the player inside the
/// box of half-extent `range` around the anchor.
pub(super) fn act_criterion(
    plan: &Plan,
    t: &delvewright_dsl::EnvTrigger,
) -> Option<serde_json::Value> {
    use delvewright_dsl::TriggerOn;
    let at = t.at_anchor().and_then(|a| anchor_point_any(plan, a));
    match &t.on {
        TriggerOn::Shot => {
            let c = at?;
            let m = SHOT_FACE_MARGIN;
            Some(json!({
                "trigger": "minecraft:target_hit",
                "conditions": {
                    "projectile": [{
                        "condition": "minecraft:entity_properties",
                        "entity": "this",
                        "predicate": { "location": { "position": {
                            "x": cell_span(c[0], m), "y": cell_span(c[1], m), "z": cell_span(c[2], m)
                        }}}
                    }]
                }
            }))
        }
        TriggerOn::UseItem { item, range } => {
            let c = at?;
            let r = f64::from(*range);
            Some(json!({
                "trigger": "minecraft:using_item",
                "conditions": {
                    "item": { "items": item },
                    "player": [{
                        "condition": "minecraft:entity_properties",
                        "entity": "this",
                        "predicate": { "location": { "position": {
                            "x": cell_span(c[0], r), "y": cell_span(c[1], r), "z": cell_span(c[2], r)
                        }}}
                    }]
                }
            }))
        }
        _ => None,
    }
}

#[cfg(test)]
mod press_criterion_agreement {
    use super::press_criterion;
    use delvewright_dsl::TriggerOn;

    /// **One table, two statements** (spec-0119 §5.2): the DSL's
    /// `attributes_its_actor` admits a presser exactly where the emitter has a
    /// criterion that names one, or a step's cell selector does — over every
    /// `TriggerOn` variant. A new variant is a compile error in the match below
    /// until it is placed in the table.
    #[test]
    fn attributes_its_actor_and_the_criterion_table_agree_over_every_variant() {
        let every = [
            TriggerOn::Strike,
            TriggerOn::Use,
            TriggerOn::Approach { range: 3 },
            TriggerOn::Step,
            TriggerOn::StrikeNpc {
                npc: delvewright_dsl::NpcId("npc/x".to_string()),
            },
            TriggerOn::StrikeAssembly {
                assembly: delvewright_dsl::AssemblyId("assembly/x".to_string()),
            },
            TriggerOn::When {
                condition: delvewright_dsl::ConditionId("condition/x".to_string()),
            },
            TriggerOn::Wipe,
            TriggerOn::Shot,
            TriggerOn::UseItem {
                item: "minecraft:spyglass".to_string(),
                range: 2,
            },
            TriggerOn::StrikeActor {
                actor: delvewright_dsl::ActorId("actor/x".to_string()),
            },
            TriggerOn::UseActor {
                actor: delvewright_dsl::ActorId("actor/x".to_string()),
            },
        ];
        let mut compared = 0;
        for on in &every {
            // Exhaustive by construction: a new variant fails to compile here.
            let named_by_selector = match on {
                TriggerOn::Step => true,
                TriggerOn::Strike
                | TriggerOn::Use
                | TriggerOn::Approach { .. }
                | TriggerOn::StrikeNpc { .. }
                | TriggerOn::StrikeAssembly { .. }
                | TriggerOn::When { .. }
                | TriggerOn::Wipe
                | TriggerOn::Shot
                | TriggerOn::UseItem { .. }
                | TriggerOn::StrikeActor { .. }
                | TriggerOn::UseActor { .. } => false,
            };
            assert_eq!(
                on.attributes_its_actor(),
                press_criterion(on).is_some() || named_by_selector,
                "`{}`: the DSL and the emitter disagree about who is named",
                on.kind()
            );
            compared += 1;
        }
        assert_eq!(compared, 12);
        assert_eq!(
            press_criterion(&TriggerOn::Strike),
            Some("minecraft:player_hurt_entity")
        );
        assert_eq!(
            press_criterion(&TriggerOn::Use),
            Some("minecraft:player_interacted_with_entity")
        );
    }
}
