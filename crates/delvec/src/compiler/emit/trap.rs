//! Traps: gate hardware, payload verbs (`volley`, `collapse`), fire guards (spec-0011, spec-0022).

use super::*;

/// The content key naming a spec-0022 trap-payload verb's generated function.
/// FNV-1a over the **verb's** `Debug` rendering, so two identical `volley`s share
/// one function body. The guard is not part of it: emission wraps the call, never
/// the body, so a gated and an ungated `volley` of the same shape are one body
/// (ADR-0006 — no wall-clock / hash-order input).
pub(super) fn payload_verb_key(eff: &QuestEffect) -> String {
    let s = format!("{:?}", eff.verb);
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// The generated function name for a `volley` effect.
pub(super) fn volley_fn(eff: &QuestEffect) -> String {
    format!("volley_{}", payload_verb_key(eff))
}

/// The generated function name for a `collapse` effect.
pub(super) fn collapse_fn(eff: &QuestEffect) -> String {
    format!("collapse_{}", payload_verb_key(eff))
}

/// Trap flag-gating hardware: for every trap that declares a flag gate, the
/// trigger block its `anchor/trap` prefab metadata declares — the thing the gate
/// physically removes and restores.
///
/// The compiler owns world mutation, so "the trap is inactive while a flag is set"
/// is implemented as exactly that: the plate or tripwire is taken out of the world
/// and put back on the flag transition. The block comes from prefab metadata for
/// the same reason a `close-gate`'s fill block does (`DW0343`): the hardware is
/// baked into the `.nbt` and only the prefab author knows what it is. It is
/// restored **verbatim, blockstate and all** — stamping a bare id over an authored
/// state silently changes the block (the `DW0354` lesson).
///
/// Only a trigger whose entire state is the block itself can be gated this way. A
/// `trapped-chest` trigger carries a **block entity with an inventory** that removal
/// would destroy and the compiler could not restore, so a flag gate on one is
/// rejected (`DW0363`) rather than shipped as folklore. So is a gated trap whose
/// prefab declares no `trigger_block` at all: be loud, do not guess.
pub(super) fn trap_gate_hardware(
    plan: &Plan,
    prefabs: &crate::compiler::registry::PrefabRegistry,
) -> Result<BTreeMap<String, String>, BuildFailure> {
    let mut out = BTreeMap::new();
    for t in plan.traps.iter().filter(|t| trap_is_gated(t)) {
        let declared = prefabs.trap_trigger_block(&t.at_anchor);
        let gatable = declared
            .map(|b| b.split('[').next().unwrap_or(b))
            .is_some_and(crate::compiler::assembled::is_passable_trap_trigger);
        if !gatable {
            let what = match declared {
                Some(b) => format!("declares `trigger_block` `{b}`"),
                None => "declares no `trigger_block`".to_string(),
            };
            return Err(BuildFailure::Diagnostic {
                code: DW_TRAP_GATE_UNSUPPORTED,
                message: format!(
                    "trap `{}` declares a gate (`requires_flags`/`forbids_flags`/ \
                     `requires_state`), but its `anchor/trap` marker `{}` {what}. A gate \
                     physically removes the trigger from the world while it is shut and puts \
                     it back after, so \
                     it is only sound for a trigger whose whole state is the block: a pressure \
                     plate or a tripwire. A `trapped-chest` trigger carries a block entity with \
                     an inventory that removal would destroy. Declare the plate/tripwire as \
                     `trigger_block` on the anchor's prefab metadata (with its blockstate, as a \
                     gate anchor declares its fill `block`), switch the trap to a \
                     `pressure-plate`/`tripwire` trigger, or drop the gate and gate the \
                     story beat that arms the trap instead.",
                    t.id, t.at_anchor,
                ),
            });
        }
        out.insert(t.safe.clone(), declared.unwrap_or_default().to_string());
    }
    Ok(out)
}

/// Whether `t` declares a gate at all — flags, negative flags, or (DSL v0.10) a
/// numeric comparison. An ungated trap emits nothing new, so every existing
/// campaign stays byte-identical.
///
/// All three axes, not two: the arming machinery a gated trap gets is the same
/// machinery whichever axis shut it, and a trap gated only by a number that
/// quietly skipped it would be armed forever.
pub(super) fn trap_is_gated(t: &plan::TrapPlan) -> bool {
    !t.requires_flags.is_empty()
        || !t.forbids_flags.is_empty()
        || !t.requires_state.is_empty()
        || !t.unleaned.is_empty()
}

/// The authored gate of a planned trap, read off its DSL declaration so every
/// emission site reads the gate through [`Plan::gate_terms`] — the one rule that
/// says which holder a term lives on.
pub(super) fn trap_gate_of<'a>(plan: &Plan<'a>, t: &plan::TrapPlan) -> Gate<'a> {
    plan.campaign
        .quests
        .content
        .traps
        .iter()
        .find(|d| d.id.as_str() == t.id)
        .map_or(Gate::OPEN, delvewright_dsl::Trap::gate)
}

/// The clauses of `trap_gate_tick`, which the tick calls: open and shut every
/// gated trap's hardware.
///
/// Edge-triggered on a per-trap sentinel `#trapgate_<safe>` (1 = armed, i.e. the
/// trigger block is in the world) so the `setblock` fires only on a transition —
/// a per-tick unconditional write would be both wasteful and wrong (it would also
/// fight the disarm path).
///
/// The gate is **campaign state**, so every term is read where the campaign
/// writes it: [`Plan::gate_terms`] — a flag on the party holder, a datum on its
/// declared holder (party-scoped here by `DW0503`). A trap reads its gate through
/// the same rule every other gate consumer uses; a selector asking whether some
/// player carries a flag score matches nobody, because no flag is written on a
/// player.
///
/// Shutting is one clause per term because "not (every term holds)" is a
/// disjunction: any single term failing shuts the gate on its own. Each is
/// idempotent behind the sentinel. Opening is one clause carrying the whole
/// conjunction.
pub(super) fn trap_gate_tick(plan: &Plan) -> Vec<String> {
    let ns = &plan.namespace;
    let mut out = Vec::new();
    for t in plan.traps.iter().filter(|t| trap_is_gated(t)) {
        let id = &t.safe;
        let gate = trap_gate_of(plan, t);
        out.extend(trap_gate_shut_clauses(plan, t));
        out.push(format!(
            "execute unless score #trapgate_{id} dw.sys matches 1{} run function {ns}:trap_gate_on_{id}",
            gate_cond(plan, gate)
        ));
    }
    out
}

/// One shutting clause per term of `t`'s gate, each guarded by the armed
/// sentinel: "not (every term holds)" is a disjunction, so any single term
/// failing disarms the trap on its own. The tick and the world-start seed read
/// the gate through these same clauses.
pub(super) fn trap_gate_shut_clauses(plan: &Plan, t: &plan::TrapPlan) -> Vec<String> {
    let ns = &plan.namespace;
    let id = &t.safe;
    plan.gate_terms(trap_gate_of(plan, t))
        .iter()
        .map(|term| {
            format!(
                "execute if score #trapgate_{id} dw.sys matches 1 {} run function {ns}:trap_gate_off_{id}",
                term.clause(true)
            )
        })
        .collect()
}

/// The body of `trap_gate_init`, which `setup_finish` calls once, before the
/// first tick: put every gated trap's hardware in the state its gate says.
///
/// Arm the trap (`trap_gate_on`), then run the gate's shutting clauses — the
/// same ones the tick runs — so any term that fails in the world the campaign
/// starts in (a required flag nothing has set, a datum whose declared initial
/// fails its comparison) takes the trigger straight back out. Reading only
/// `requires_flags` here left a trap gated by a failing `requires_state` term
/// armed for the first tick.
pub(super) fn trap_gate_init(plan: &Plan, hardware: &BTreeMap<String, String>) -> Vec<String> {
    let ns = &plan.namespace;
    let mut out = Vec::new();
    for t in plan.traps.iter().filter(|t| trap_is_gated(t)) {
        if !hardware.contains_key(&t.safe) {
            continue;
        }
        out.push(format!("function {ns}:trap_gate_on_{}", t.safe));
        out.extend(trap_gate_shut_clauses(plan, t));
    }
    out
}

/// The `trap_gate_on_<safe>` / `trap_gate_off_<safe>` pair per gated trap: flip the
/// sentinel and write the trigger cell. `on` restores the authored block verbatim
/// (state and all); `off` clears it to air, which is what the plate/tripwire cell
/// is when the piece does not carry one.
pub(super) fn trap_gate_fns(
    plan: &Plan,
    hardware: &BTreeMap<String, String>,
) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for t in plan.traps.iter().filter(|t| trap_is_gated(t)) {
        let id = &t.safe;
        let c = t.trigger_cell;
        let Some(block) = hardware.get(id) else {
            continue;
        };
        out.push((
            format!("trap_gate_on_{id}"),
            lines(&[
                format!("scoreboard players set #trapgate_{id} dw.sys 1"),
                format!("setblock {} {} {} {block}", c[0], c[1], c[2]),
            ]),
        ));
        out.push((
            format!("trap_gate_off_{id}"),
            lines(&[
                format!("scoreboard players set #trapgate_{id} dw.sys 0"),
                format!("setblock {} {} {} minecraft:air", c[0], c[1], c[2]),
            ]),
        ));
    }
    out
}

/// `setup_finish` commands for traps: load each `dispense` trap's dispenser
/// with its rounds (`item replace block … container.0`, the same deterministic
/// mechanism as a `collect` chest — no raw NBT). A disarm's block and box are
/// placed with every pressable's ([`press_setup`]). The dispenser is fired by
/// `trap_fire_<id>` (spec-0146 §7); nothing in the piece is wired to it.
pub(super) fn trap_setup(plan: &Plan, gate_hardware: &BTreeMap<String, String>) -> Vec<String> {
    let mut out = Vec::new();
    for t in &plan.traps {
        // Load the dispenser with the declared rounds.
        if let (Some(disp), Some((item, count))) = (t.dispenser, &t.payload) {
            out.push(format!(
                "item replace block {} {} {} container.0 with {item} {count}",
                disp[0], disp[1], disp[2]
            ));
        }
    }
    // A gated trap's hardware is seeded once, here, so there is never a tick in
    // which the trap is live before its gate has been read.
    if plan
        .traps
        .iter()
        .any(|t| trap_is_gated(t) && gate_hardware.contains_key(&t.safe))
    {
        out.push(format!("function {}:trap_gate_init", plan.namespace));
    }
    out
}

/// Per-tick disarm detection for disarmable traps (spec-0011), reusing the v0.4
/// interaction-entity `use` primitive: when a player right-clicks the disarm
/// affordance, fire the disarm once. Empty for a campaign with no disarmable traps.
pub(super) fn trap_tick(plan: &Plan) -> Vec<String> {
    let ns = &plan.namespace;
    let mut out = Vec::new();
    // spec-0146 §7: every trap's detector. The trigger is a block the party
    // sees; the engine detects it and fires every effect by command. A
    // plate/tripwire is a POSITION test on the trigger cell (the `reach-anchor`
    // idiom), a trapped chest its own reported use. Neither reads block power.
    out.extend(trap_fire_tick(plan));
    for t in &plan.traps {
        if t.disarm.is_none() || !disarm_by_box(plan, &t.id, false) {
            continue;
        }
        let id = &t.safe;
        out.push(format!(
            "execute unless score #trapdis_{id} dw.sys matches 1 if entity @e[tag=dw_trapdis_{id},nbt={{interaction:{{}}}}] run function {ns}:trap_disarm_{id}"
        ));
        out.push(format!(
            "execute as @e[tag=dw_trapdis_{id}] run data remove entity @s interaction"
        ));
    }
    // The gate clauses live in their own function so the generated PackTest can
    // run exactly the clauses the tick runs, and nothing else the tick does.
    if plan.traps.iter().any(trap_is_gated) {
        out.push(format!("function {ns}:trap_gate_tick"));
    }
    out
}

/// Disarm functions (`trap_disarm_<id>`) for disarmable traps (spec-0011). Firing
/// once (`#trapdis_<id>` sentinel): set the disarm flag party-wide (so
/// `requires_flags` reads elsewhere see it) and **empty the dispenser**, which
/// the fire's guard reads (spec-0146 §7): an empty dispenser clicks and fires
/// nothing. Then every trap's `trap_fire_<id>` and `trap_dispense_<id>`.
pub(super) fn trap_fns(
    plan: &Plan,
    gate_hardware: &BTreeMap<String, String>,
    dispense: &crate::compiler::dispense::Acts,
) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for t in &plan.traps {
        let Some(dis) = &t.disarm else {
            continue;
        };
        let id = &t.safe;
        let mut body: Vec<String> = Vec::new();
        body.push(format!("scoreboard players set #trapdis_{id} dw.sys 1"));
        body.push(format!(
            "scoreboard players set {} {} 1",
            plan::PARTY,
            plan::flag_score(&dis.sets_flag)
        ));
        if let Some(disp) = t.dispenser {
            // Empty the dispenser: the fire's guard reads the slot, so no round
            // left means the trap clicks and fires nothing.
            body.push(format!(
                "data modify block {} {} {} Items set value []",
                disp[0], disp[1], disp[2]
            ));
        }
        // The disarm is spent (spec-0117): its box returns over the thrown
        // block, unless released to the player's hand.
        if let Some(p) = super::press::press_of_owner(
            plan,
            &crate::compiler::pressable::Owner::TrapDisarm { id: t.id.clone() },
        ) {
            body.extend(super::press::settle_lines(plan, p));
        }
        out.push((format!("trap_disarm_{id}"), lines(&body)));
    }
    out.extend(trap_payload_fns(plan, dispense));
    out.extend(trap_dispense_fns(plan, dispense));
    out.extend(trap_gate_fns(plan, gate_hardware));
    let gate_tick = trap_gate_tick(plan);
    if !gate_tick.is_empty() {
        out.push(("trap_gate_tick".to_string(), lines(&gate_tick)));
    }
    let gate_init = trap_gate_init(plan, gate_hardware);
    if !gate_init.is_empty() {
        out.push(("trap_gate_init".to_string(), lines(&gate_init)));
    }
    out
}

/// A planned `volley`: the proven per-cell geometry plus its authored cadence.
#[derive(serde::Serialize)]
pub(super) struct VolleyEmit {
    pub(super) key: String,
    pub(super) geom: crate::compiler::nav::VolleyGeometry,
    projectile: String,
    pub(super) salvos: u32,
    interval: u32,
}

/// A planned `collapse`: the settled debris plus its authored materials.
#[derive(serde::Serialize)]
pub(super) struct CollapseEmit {
    pub(super) key: String,
    pub(super) geom: crate::compiler::nav::CollapseGeometry,
    falling_block: String,
    then_floor: Option<String>,
}

/// Every spec-0022 payload verb in the campaign, resolved and proven. Empty for
/// a campaign that uses none, so its output stays byte-identical.
#[derive(Default, serde::Serialize)]
pub(super) struct PayloadPlans {
    pub(super) volleys: Vec<VolleyEmit>,
    pub(super) collapses: Vec<CollapseEmit>,
}

/// Resolve and PROVE every `volley` / `collapse` in the campaign against the
/// assembled world (spec-0022).
///
/// Coverage is proven by construction: [`crate::compiler::nav::plan_volley`] returns one
/// shot per standable kill-zone cell or an error naming the cell it cannot
/// reach, and the emitter writes exactly those shots. There is no path by which
/// a volley ships covering less than its declared zone.
pub(super) fn plan_payload_verbs(
    plan: &Plan,
    world: &crate::compiler::nav::World,
    blocks: &crate::compiler::blockstate::BlockMap,
) -> Result<PayloadPlans, BuildFailure> {
    let mut out = PayloadPlans::default();
    let placement = delvewright_dsl::Placement::of(plan.campaign);
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for eff in all_campaign_effects(plan.campaign) {
        let key = payload_verb_key(eff);
        if let Some((projectile, from_anchor, kill_zone, salvos, interval)) = eff.volley() {
            if !seen.insert(format!("v{key}")) {
                continue;
            }
            let label = format!("volley from `{from_anchor}` into `{}`", kill_zone.anchor);
            let from = plan
                .point_any(from_anchor.as_str())
                .ok_or_else(|| payload_anchor_failure(placement, &label, from_anchor.as_str()))?;
            let region = plan.zone_box(kill_zone).ok_or_else(|| {
                payload_anchor_failure(placement, &label, kill_zone.anchor.as_str())
            })?;
            let geom = crate::compiler::nav::plan_volley(world, from, region, &label)?;
            out.volleys.push(VolleyEmit {
                key,
                geom,
                projectile: projectile.to_string(),
                salvos,
                interval,
            });
        } else if let Some((region_anchor, falling_block, then_floor)) = eff.collapse() {
            if !seen.insert(format!("c{key}")) {
                continue;
            }
            let label = format!("collapse of `{}`", region_anchor.anchor);
            let region = plan.zone_box(region_anchor).ok_or_else(|| {
                payload_anchor_failure(placement, &label, region_anchor.anchor.as_str())
            })?;
            let geom = crate::compiler::nav::plan_collapse(world, blocks, region, &label)?;
            out.collapses.push(CollapseEmit {
                key,
                geom,
                falling_block: falling_block.to_string(),
                then_floor: then_floor.map(str::to_string),
            });
        }
    }
    // A trap is proven in its SPRUNG state (see `check_collapses`).
    let labelled: Vec<(String, std::collections::BTreeSet<[i32; 3]>)> = out
        .collapses
        .iter()
        .map(|c| {
            (
                format!("collapse `{}`", c.key),
                c.geom.walls(&c.falling_block, c.then_floor.as_deref()),
            )
        })
        .collect();
    crate::compiler::nav::check_collapses(plan, world, &labelled)?;
    Ok(out)
}

/// The `DW0441` failure for a payload-verb anchor that no placed piece provides.
pub(super) fn payload_anchor_failure(
    placement: delvewright_dsl::Placement,
    label: &str,
    anchor: &str,
) -> BuildFailure {
    BuildFailure::Diagnostic {
        code: DW_PAYLOAD_ANCHOR_UNRESOLVED,
        message: format!(
            "{label}: anchor `{anchor}` is not provided by any placed prefab piece, so the \
             volume it centres cannot be resolved — {}",
            placement.anchor_remedy(
                "use an anchor name the prefab metadata actually exposes (anchor names come \
                 from prefab metadata; do NOT invent one)"
            ),
        ),
    }
}

/// Format a `Motion` component deterministically. Fixed precision, so the same
/// DSL and seed produce byte-identical NBT on every platform (ADR-0006).
pub(super) fn motion_component(v: f64) -> String {
    format!("{v:.6}")
}

/// The generated functions for every `volley` (spec-0022).
///
/// One start function fans out into one function per salvo — the `sequence`
/// scheduling shape, so a volley costs **nothing per tick**: no polling, no
/// clock, just `schedule` hops the server owns. Each salvo function is:
///
/// 1. the **saturation** — one projectile per standable kill-zone cell,
///    unconditional, with the compile-time velocity that reaches that cell. This
///    is the contract: the zone is blanketed, so a player inside it is hit no
///    matter which cell they are standing in, and moving between salvos does not
///    help.
/// 2. the **aimed extra** — a second projectile toward whichever cells actually
///    hold a player this tick, selected by a plain vanilla block-volume selector
///    (`@a[x=…,dx=0,…]`). Standing still therefore costs double fire, exactly as
///    spec-0022 asks, using only compile-time velocities: no runtime vector
///    arithmetic, no scoreboard math, no folklore.
///
/// Projectiles are summoned `NoGravity` so the flown path is the straight
/// segment the coverage proof checked, and `crit:0b` so damage is deterministic
/// (a random crit bonus would make the PackTest flaky).
pub(super) fn volley_fns(plan: &Plan, payloads: &PayloadPlans) -> Vec<(String, String)> {
    let ns = &plan.namespace;
    let mut out = Vec::new();
    for v in &payloads.volleys {
        let base = format!("volley_{}", v.key);
        let mut start: Vec<String> = Vec::new();
        for i in 0..v.salvos {
            let at = i * v.interval;
            if at == 0 {
                start.push(format!("function {ns}:{base}_s{i}"));
            } else {
                start.push(format!("schedule function {ns}:{base}_s{i} {at}t"));
            }
        }
        out.push((base.clone(), lines(&start)));

        let src = crate::compiler::nav::volley_source(v.geom.from);
        let pos = format!(
            "{} {} {}",
            motion_component(src[0]),
            motion_component(src[1]),
            motion_component(src[2])
        );
        let mut body: Vec<String> = Vec::new();
        for shot in &v.geom.shots {
            body.push(format!(
                "summon {} {pos} {{Motion:[{}d,{}d,{}d],NoGravity:1b,crit:0b,pickup:0b}}",
                v.projectile,
                motion_component(shot.motion[0]),
                motion_component(shot.motion[1]),
                motion_component(shot.motion[2])
            ));
        }
        for shot in &v.geom.shots {
            let c = shot.cell;
            body.push(format!(
                "execute if entity @a[x={},dx=0,y={},dy=0,z={},dz=0,tag=!{CUTSCENE_TAG}] run \
                 summon {} {pos} {{Motion:[{}d,{}d,{}d],NoGravity:1b,crit:0b,pickup:0b}}",
                c[0],
                c[1],
                c[2],
                v.projectile,
                motion_component(shot.motion[0]),
                motion_component(shot.motion[1]),
                motion_component(shot.motion[2])
            ));
        }
        let salvo_body = lines(&body);
        for i in 0..v.salvos {
            out.push((format!("{base}_s{i}"), salvo_body.clone()));
        }
    }
    out
}

/// Ticks of slack allowed for debris to finish falling before `then_floor`
/// paves the landing surface. A falling block accelerates at 0.04 b/t², so this
/// is generous for any box-garden room height.
pub(super) const COLLAPSE_SETTLE_SLACK: i32 = 20;

/// The generated functions for every `collapse` (spec-0022).
///
/// Summon one `falling_block` per region cell that holds a block, then delete
/// the region. `HurtEntities` gives the impact damage; the debris pile then
/// suffocates whoever it lands on — the buried-alive beat redstone cannot
/// express at all. When `then_floor` is authored, a scheduled second function
/// paves the settled surface once the rubble has landed.
pub(super) fn collapse_fns(plan: &Plan, payloads: &PayloadPlans) -> Vec<(String, String)> {
    let ns = &plan.namespace;
    let mut out = Vec::new();
    for c in &payloads.collapses {
        let base = format!("collapse_{}", c.key);
        let mut body: Vec<String> = Vec::new();
        for cell in &c.geom.drops {
            body.push(format!(
                "summon minecraft:falling_block {} {} {} \
                 {{BlockState:{{Name:\"{}\"}},Time:1,DropItem:0b,HurtEntities:1b,\
                 FallHurtMax:40,FallHurtAmount:2.0f}}",
                f64::from(cell[0]) + 0.5,
                cell[1],
                f64::from(cell[2]) + 0.5,
                c.falling_block
            ));
        }
        let (lo, hi) = c.geom.region;
        body.push(format!(
            "fill {} {} {} {} {} {} minecraft:air",
            lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]
        ));
        if c.then_floor.is_some() {
            let delay = c.geom.max_fall * 4 + COLLAPSE_SETTLE_SLACK;
            body.push(format!("schedule function {ns}:{base}_floor {delay}t"));
        }
        out.push((base.clone(), lines(&body)));
        if let Some(floor) = &c.then_floor {
            // Pave only the TOP cell of each debris column: the surface the
            // party walks on afterwards, which is what the completability proof
            // reasoned about.
            let mut tops: BTreeMap<[i32; 2], i32> = BTreeMap::new();
            for d in &c.geom.debris {
                let e = tops.entry([d[0], d[2]]).or_insert(d[1]);
                *e = (*e).max(d[1]);
            }
            let floor_body: Vec<String> = tops
                .into_iter()
                .map(|(col, y)| format!("setblock {} {y} {} {floor}", col[0], col[1]))
                .collect();
            out.push((format!("{base}_floor"), lines(&floor_body)));
        }
    }
    out
}

/// The guard clauses that must hold for a trap's command payload to fire: the
/// flag gate (when the trap declares one) and the disarm latch (when it has a
/// disarm affordance).
///
/// The disarm latch is load-bearing: a command payload has no ammunition to
/// remove, so "disarmed" has to be read at fire time or the affordance would
/// be decorative.
pub(super) fn trap_fire_guard(t: &plan::TrapPlan) -> String {
    let mut g = String::new();
    if trap_is_gated(t) {
        g.push_str(&format!("if score #trapgate_{} dw.sys matches 1 ", t.safe));
    }
    if t.disarm.is_some() {
        g.push_str(&format!(
            "unless score #trapdis_{} dw.sys matches 1 ",
            t.safe
        ));
    }
    g
}

/// Per-tick trigger detection for every trap (spec-0146 §7).
///
/// Edge-triggered on a per-trap sentinel (`#trapfire_<safe>`), so stepping onto
/// a plate fires the trap ONCE rather than every tick the player stands there.
/// A `rearm` trap clears the sentinel when the trigger cell is vacated (the
/// plate pops back up); a `once` trap never clears it, which is exactly the
/// survivability discharge `DW0342` reasons about. A plate or tripwire trap
/// costs one line per tick and a second when `rearm`; a trapped-chest trap
/// costs none to detect and one when `rearm`.
pub(super) fn trap_fire_tick(plan: &Plan) -> Vec<String> {
    let ns = &plan.namespace;
    let mut out = Vec::new();
    for t in &plan.traps {
        let id = &t.safe;
        let guard = trap_fire_guard(t);
        match t.trigger {
            // spec-0117: the trapped chest the trap names is the body, and its
            // own press is the detector (`trapfire_<id>`'s advancement); a
            // `rearm` trap's latch is lifted on the tick after it fires.
            delvewright_dsl::TrapTrigger::TrappedChest => {
                if matches!(t.reset, delvewright_dsl::TrapReset::Rearm) {
                    out.push(format!("scoreboard players set #trapfire_{id} dw.sys 0"));
                }
            }
            delvewright_dsl::TrapTrigger::PressurePlate
            | delvewright_dsl::TrapTrigger::Tripwire => {
                let at = step_cell_terms(t.trigger_cell);
                out.push(format!(
                    "execute unless score #trapfire_{id} dw.sys matches 1 {guard}if entity \
                     @a[{at}] run function {ns}:trap_fire_{id}"
                ));
                if matches!(t.reset, delvewright_dsl::TrapReset::Rearm) {
                    out.push(format!(
                        "execute unless entity @a[{at}] run scoreboard players set \
                         #trapfire_{id} dw.sys 0"
                    ));
                }
            }
        }
    }
    out
}

/// The `trap_fire_<id>` function per trap (spec-0146 §7): latch the sentinel,
/// perform the dispense act if the trap declares one, then run the authored
/// payload bundle if it has one.
///
/// The bundle is emitted under [`Audience::Scheduled`] — there is no acting
/// player. That is the honest audience for a trap: the dungeon fires at the
/// party, not at whoever happened to touch the plate, and a `volley` salvo chain
/// re-enters under the server command source anyway (where `@s` resolves to
/// nothing). Player-facing effects therefore address `@a`, and a `carrier: "one"`
/// hand-off has no answer here — the same structural guarantee scheduled
/// sequences have.
pub(super) fn trap_payload_fns(
    plan: &Plan,
    dispense: &crate::compiler::dispense::Acts,
) -> Vec<(String, String)> {
    let ns = &plan.namespace;
    let mut out = Vec::new();
    for t in &plan.traps {
        // A trapped chest's press reaches its payload through the chest's own
        // `default_block_use`, as the player who opened it.
        if t.trigger == delvewright_dsl::TrapTrigger::TrappedChest {
            let id = &t.safe;
            let guard = trap_fire_guard(t);
            out.push((
                format!("trap_open_{id}"),
                lines(&[
                    format!("advancement revoke @s only {ns}:trapfire_{id}"),
                    format!(
                        "execute unless score #trapfire_{id} dw.sys matches 1 {guard}run function {ns}:trap_fire_{id}"
                    ),
                ]),
            ));
        }
        let mut body = vec![format!(
            "scoreboard players set #trapfire_{} dw.sys 1",
            t.safe
        )];
        if let Some(a) = dispense.get(&t.safe) {
            body.extend(dispense_fire_lines(ns, &t.safe, a));
        }
        body.extend(emit_effect_bundle(
            plan,
            &t.payload_effects,
            root_audience(delvewright_dsl::EffectRootKind::TrapPayload),
        ));
        out.push((format!("trap_fire_{}", t.safe), lines(&body)));
    }
    out
}

/// Whether a trap's (`timed: false`) or a timed gate's (`timed: true`) disarm
/// is read off its box's record (its block reports no press of its own) rather
/// than by its block's `default_block_use`.
pub(super) fn disarm_by_box(plan: &Plan, id: &str, timed: bool) -> bool {
    let owner = if timed {
        crate::compiler::pressable::Owner::TimedGateDisarm { id: id.to_string() }
    } else {
        crate::compiler::pressable::Owner::TrapDisarm { id: id.to_string() }
    };
    super::press::press_of_owner(plan, &owner)
        .is_some_and(|p| p.boxed_in(crate::compiler::pressable::State::Open))
}

/// The advancement rewards of every disarm whose block reports its own press
/// (spec-0117): `trapdis_press_<trap>` / `tgdis_press_<gate>`, as the presser —
/// revoke, mark the press acted, then disarm if not yet spent.
pub(super) fn disarm_press_fns(plan: &Plan) -> Vec<(String, String)> {
    let ns = &plan.namespace;
    let mut out = Vec::new();
    let mut one = |kind: &str, safe: &str, func: &str| {
        out.push((
            format!("{kind}_press_{safe}"),
            lines(&[
                format!("advancement revoke @s only {ns}:{kind}_{safe}"),
                format!(
                    "execute unless score #{kind}_{safe} dw.sys matches 1 run tag @s add {}",
                    super::press::acted_tag(&format!("{kind}_{safe}"))
                ),
                format!(
                    "execute unless score #{kind}_{safe} dw.sys matches 1 run function {ns}:{func}_{safe}"
                ),
            ]),
        ));
    };
    for t in &plan.traps {
        if t.disarm.is_some()
            && !disarm_by_box(plan, &t.id, false)
            && super::press::press_of_owner(
                plan,
                &crate::compiler::pressable::Owner::TrapDisarm { id: t.id.clone() },
            )
            .is_some()
        {
            one("trapdis", &t.safe, "trap_disarm");
        }
    }
    for g in &plan.timed_gates {
        if g.disarm.is_some()
            && !disarm_by_box(plan, &g.id, true)
            && super::press::press_of_owner(
                plan,
                &crate::compiler::pressable::Owner::TimedGateDisarm { id: g.id.clone() },
            )
            .is_some()
        {
            one("tgdis", &g.safe, "tgate_disarm");
        }
    }
    out
}

/// The item modifier a trap's dispenser spends one round with: `set_count` of
/// -1 added (spec-0146 §7).
pub(super) const TRAP_SPEND: &str = "trap_spend";

/// The `trap_spend` item modifier.
pub(super) fn trap_spend_modifier() -> serde_json::Value {
    json!({"function": "minecraft:set_count", "count": -1, "add": true})
}

/// A block-centre coordinate triple, written as every emitted position is.
fn centre(c: [i32; 3]) -> String {
    format!(
        "{} {} {}",
        motion_component(f64::from(c[0]) + 0.5),
        motion_component(f64::from(c[1]) + 0.5),
        motion_component(f64::from(c[2]) + 0.5)
    )
}

/// The two guarded lines of `trap_fire_<id>` for a dispense act: an empty
/// dispenser clicks, a loaded one fires.
pub(super) fn dispense_fire_lines(
    ns: &str,
    safe: &str,
    a: &crate::compiler::dispense::DispenseAct,
) -> Vec<String> {
    let d = a.cell;
    let fail = &delvewright_dsl::dispense::shot().fail;
    vec![
        format!(
            "execute unless items block {} {} {} container.0 {} run playsound {} {} @a {} {} {}",
            d[0],
            d[1],
            d[2],
            a.item,
            fail.id,
            fail.source,
            centre(d),
            fail.volume,
            fail.pitch
        ),
        format!(
            "execute if items block {} {} {} container.0 {} run function {ns}:trap_dispense_{safe}",
            d[0], d[1], d[2], a.item
        ),
    ]
}

/// The body of `trap_dispense_<id>`: spend one round, summon the shot the
/// game's dispenser would fire without its scatter, and sound the launch.
pub(super) fn dispense_act_lines(
    ns: &str,
    a: &crate::compiler::dispense::DispenseAct,
) -> Vec<String> {
    let d = a.cell;
    let launch = &delvewright_dsl::dispense::shot().launch;
    let p = a.position;
    let m = a.motion;
    vec![
        format!(
            "item modify block {} {} {} container.0 {ns}:{TRAP_SPEND}",
            d[0], d[1], d[2]
        ),
        format!(
            "summon {} {} {} {} {{Motion:[{}d,{}d,{}d],pickup:0b,crit:0b,item:{{id:\"{}\",count:1}}}}",
            a.entity,
            motion_component(p[0]),
            motion_component(p[1]),
            motion_component(p[2]),
            motion_component(m[0]),
            motion_component(m[1]),
            motion_component(m[2]),
            a.item
        ),
        format!(
            "playsound {} {} @a {} {} {}",
            launch.id,
            launch.source,
            centre(d),
            launch.volume,
            launch.pitch
        ),
    ]
}

/// The `trap_dispense_<id>` function of every trap whose dispense act
/// resolved (spec-0146 §7).
pub(super) fn trap_dispense_fns(
    plan: &Plan,
    dispense: &crate::compiler::dispense::Acts,
) -> Vec<(String, String)> {
    plan.traps
        .iter()
        .filter_map(|t| {
            let a = dispense.get(&t.safe)?;
            Some((
                format!("trap_dispense_{}", t.safe),
                lines(&dispense_act_lines(&plan.namespace, a)),
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::commands::CommandTree;

    /// The act's emitted lines for every facing a dispenser has — the four
    /// of a wall and up and down: the guard pair of `trap_fire_<id>` and the
    /// three lines of `trap_dispense_<id>`, each through the one command walk,
    /// the `Motion` 1.1 along the facing and the summon 0.7 from the centre
    /// and 0.1 up.
    #[test]
    fn the_emitted_act_for_each_facing() {
        let tree = CommandTree::pinned();
        let d = [10, 64, -3];
        for (facing, pos, motion) in [
            (
                "north",
                "10.500000 64.600000 -3.200000",
                "0.000000d,0.000000d,-1.100000d",
            ),
            (
                "south",
                "10.500000 64.600000 -1.800000",
                "0.000000d,0.000000d,1.100000d",
            ),
            (
                "west",
                "9.800000 64.600000 -2.500000",
                "-1.100000d,0.000000d,0.000000d",
            ),
            (
                "east",
                "11.200000 64.600000 -2.500000",
                "1.100000d,0.000000d,0.000000d",
            ),
            (
                "up",
                "10.500000 65.300000 -2.500000",
                "0.000000d,1.100000d,0.000000d",
            ),
            (
                "down",
                "10.500000 63.900000 -2.500000",
                "0.000000d,-1.100000d,0.000000d",
            ),
        ] {
            let a = crate::compiler::dispense::act_at(d, facing, "minecraft:arrow").unwrap();
            let fire = dispense_fire_lines("gallery", "plate", &a);
            let act = dispense_act_lines("gallery", &a);
            assert_eq!(
                fire,
                vec![
                    "execute unless items block 10 64 -3 container.0 minecraft:arrow run \
                     playsound minecraft:block.dispenser.fail block @a 10.500000 64.500000 \
                     -2.500000 1.0 1.2"
                        .to_string(),
                    "execute if items block 10 64 -3 container.0 minecraft:arrow run function \
                     gallery:trap_dispense_plate"
                        .to_string(),
                ]
            );
            assert_eq!(
                act,
                vec![
                    "item modify block 10 64 -3 container.0 gallery:trap_spend".to_string(),
                    format!(
                        "summon minecraft:arrow {pos} {{Motion:[{motion}],pickup:0b,crit:0b,\
                         item:{{id:\"minecraft:arrow\",count:1}}}}"
                    ),
                    "playsound minecraft:block.dispenser.launch block @a 10.500000 64.500000 \
                     -2.500000 1.0 1.2"
                        .to_string(),
                ],
                "{facing}"
            );
            for line in fire.iter().chain(&act) {
                println!("{facing}: {line}");
                assert!(tree.parse_line(line).is_ok(), "{facing}: {line}");
            }
        }
    }

    /// The spend modifier: `set_count` of -1, added.
    #[test]
    fn the_spend_modifier_takes_one() {
        assert_eq!(
            trap_spend_modifier(),
            json!({"function": "minecraft:set_count", "count": -1, "add": true})
        );
    }
}
