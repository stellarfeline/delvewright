//! `validation/death-plan.json` — **the bot tier's contract for dying** (spec-0031
//! lethal volumes, spec-0032 `on_death` + the recovery stake).
//!
//! # Why this artifact has to exist at all
//!
//! What follows a death — the respawn seat, the forfeit, the walk back, the
//! recovery — is observed by the mineflayer tier, which drives a real client
//! through it, and a real client needs to be *told what the campaign promised*
//! before it can say whether the promise was kept. `combat-plan.json` is the same idea for fighting; this is
//! the same idea for dying.
//!
//! # What it carries, and what it deliberately does not
//!
//! Every field here is a **declaration** — a lethal volume's box and its wording,
//! a stake's forfeit rule and its collect policy, the currency's objective, the
//! respawn seats — plus the one thing the compiler *computed* and therefore owes a
//! runtime check on: [`crate::compiler::stake`]'s placement table, as (seat, region) → anchor.
//!
//! It carries **no emitted function name, no generated command and no objective
//! the engine invented for its own bookkeeping** (`dw.kl0_*`, `#stk_amt`, …). That
//! is the whole discipline of the file: an assertion written by reading the
//! emitter cannot fail when the emitter is wrong, so the bot is handed the promise
//! and left to observe reality against it. The one apparent exception, the
//! currency's scoreboard objective, is not one: spec-0032 *decided* that a
//! currency IS a scoreboard ledger ("Currency is a ledger, not an item"), so its
//! objective is the declaration, not an implementation detail.
//!
//! # Binding (`docs/reference/playtest-methodology.md` rule 1)
//!
//! [`DeathPlanGate`] states what the bot tier will be able to examine before it
//! examines anything: how many volumes, stakes, seats and table rows exist. A plan
//! that binds to nothing says so in the file, so a green run over an empty contract
//! can never read as a proven death loop.

use delvewright_dsl::Verb;
use delvewright_dsl::{Campaign, QuestEffect};
use serde_json::{Value, json};

use crate::compiler::nav::{LegRoute, World};
use crate::compiler::plan::{GateTerm, Plan};
use crate::compiler::stake::StakeTable;

/// The contract's own shape version, beside the campaign's `dsl_version` (which
/// this artifact carries as `version`, exactly as `combat-plan.json` does). Bumped
/// when a field the harness reads changes meaning; the harness refuses a
/// `format_version` it does not know, so an old bot can never silently
/// under-assert a new build.
///
/// Version 2 adds each volume's `keep_out` box — the cells a player's own body
/// may not stand in — and the bot requires it. That is exactly the case the
/// version exists for: a bot reading a v1 plan would find no `keep_out`, fall
/// back to the volume's cells, and route itself along the ring of cells the
/// volume kills from, reporting a navigation fault for a correct kill.
///
/// Version 3 makes `drops_stake` carry each `drop-stake` effect's **gate**
/// instead of only the stake's name. A `drop-stake` is gated like every other
/// effect (`when`), so "this death forfeits this stake" is a conditional promise
/// — and a plan that states it unconditionally makes the bot assert a forfeit the
/// campaign never promised under the state in force. The gallery declares two of
/// its four `drop-stake` effects behind `flag/hall-sealed`, which is set long
/// before the death-loop stage runs; every run reported the engine's correct
/// refusal to take those two purses as "the death took the wrong amount". The
/// version exists for exactly this: a v2 bot reading a v3 plan, or the reverse,
/// would under-assert without saying so.
///
/// Version 4 makes every `lethal_volumes[]` row carry its **gate**
/// (`gate.terms`, spec-0088): the same [`GateTerm`] rows a `drop-stake`'s gates
/// carry, empty for a volume live from world-load. A volume live from a story
/// stage is impassable to the bot only while its gate reads open, and is entered
/// by the death loop only when it does; a v3 bot reading a v4 plan would avoid a
/// pit the proof crossed before the beat, and enter one that was not yet live.
///
/// Version 5 adds `crush_gates[]` — every `crush: true` timed gate, with its
/// clock, the sides a body can be caught from, the gate that keeps it live and
/// the exported step whose leg first crosses it — and gives every respawn seat
/// `in_force_after`, the exported step after which it is the seat a death
/// returns to. A v4 bot reading a v5 plan would walk none of the crush deaths
/// the plan promises, and report the respawn half as unexamined in silence.
///
/// Version 6 gives every crush gate `trial_at` and `trial_mouth`: the one
/// boundary its death is walked at and the mouth walked to. A v5 bot reading a
/// v6 plan would pick the boundary by what its pathfinder found live, which
/// differs from run to run.
///
/// Version 7 gives every `lethal_volumes[]` row `dealt_by` (spec-0148 §10):
/// `engine` where the engine kills whatever enters, `content` where the
/// engine kills nobody and the campaign's own line does the harm, which may
/// or may not kill. The bot keeps out of both, and walks into only an
/// `engine` volume to die there; a v6 bot reading a v7 plan would wait on a
/// kill the engine never makes, in a volume where whether a body dies is
/// the content's.
pub const DEATH_PLAN_FORMAT_VERSION: u32 = 7;

/// What the bot tier will be able to examine — counted at build time, so a reader
/// of the artifact alone can tell an empty contract from a proven one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeathPlanGate {
    /// Lethal volumes that resolved to a box (a place the bot can walk into and die).
    pub volumes: usize,
    /// Effects the campaign's `on_death` bundle fires, at every nesting depth.
    pub on_death_effects: usize,
    /// Recovery stakes declared.
    pub stakes: usize,
    /// Respawn seats the placement table is keyed on.
    pub seats: usize,
    /// Rows of the placement table — one per (seat, death region) pair.
    pub rows: usize,
    /// `crush: true` timed gates: places a body can be killed by a closing edge.
    pub crush_gates: usize,
}

impl DeathPlanGate {
    /// Whether this contract lets the bot tier prove anything about dying.
    ///
    /// A campaign with no lethal volume has nowhere for the bot to *cause* a death
    /// from content, and a campaign with no `on_death` has no consequence to
    /// assert. Either alone makes the plan inert.
    pub fn unbound(&self) -> bool {
        self.volumes == 0 || self.on_death_effects == 0
    }

    /// Why the contract binds to nothing, for the run report to print verbatim.
    /// `None` when it binds.
    pub fn reason(&self) -> Option<String> {
        match (self.volumes, self.on_death_effects) {
            (0, 0) => Some(
                "this campaign declares neither a lethal volume nor an `on_death` bundle: the bot \
                 tier has no content-caused death to walk into and no promised consequence to \
                 assert"
                    .to_string(),
            ),
            (0, _) => Some(
                "this campaign declares an `on_death` bundle but no lethal volume, so the bot \
                 tier has no place it can walk into to CAUSE a death from content — the promise \
                 is untestable from a client until the campaign declares one"
                    .to_string(),
            ),
            (_, 0) => Some(
                "this campaign declares a lethal volume but no `on_death` bundle: the bot can die \
                 in it, and there is no declared consequence for the death to have"
                    .to_string(),
            ),
            _ => None,
        }
    }

    /// The ledger, as it rides inside the artifact.
    pub fn to_json(&self) -> Value {
        json!({
            "lethal_volumes": self.volumes,
            "on_death_effects": self.on_death_effects,
            "stakes": self.stakes,
            "respawn_seats": self.seats,
            "placement_rows": self.rows,
            "crush_gates": self.crush_gates,
            "unbound": self.unbound(),
            "reason": self.reason(),
        })
    }
}

/// Every effect in `effs`, at every nesting depth.
///
/// Reads [`QuestEffect::nested_effect_lists`] — the DSL's own answer to "what does
/// this effect contain" — rather than matching on the variants that happen to nest
/// today. A hand-rolled descent here would be the three-of-five defect in a new
/// place: it would silently stop counting the moment a later verb grew a body.
pub(super) fn deep_effects(effs: &[QuestEffect]) -> Vec<&QuestEffect> {
    let mut out: Vec<&QuestEffect> = Vec::new();
    let mut stack: Vec<&[QuestEffect]> = vec![effs];
    while let Some(list) = stack.pop() {
        for e in list {
            out.push(e);
            for nested in e.nested_effect_lists() {
                stack.push(nested);
            }
        }
    }
    out
}

/// **Every `drop-stake` this bundle can fire, with the gate that decides it.**
///
/// One entry per stake id, carrying every *alternative* gate the bundle reaches it
/// under: a stake dropped by two effects is forfeited when EITHER fires, so the
/// entry is a disjunction and each alternative is the conjunction of its own
/// effect's gate with every ancestor's. A `sequence` that is gated and whose step
/// holds an ungated `drop-stake` promises the drop only while the sequence's gate
/// is open, and a descent that read the leaf's own gate alone would hand the bot
/// tier an unconditional promise the campaign never made.
///
/// Pre-order in declaration order at every depth, so the artifact is byte-stable
/// (ADR-0006). The terms are [`crate::compiler::plan::Plan::gate_terms`]'s — the
/// same reduction the emitter renders into the `execute` guard, never a second
/// reading of the same declaration.
fn drop_stake_gates(plan: &Plan, effs: &[QuestEffect]) -> Vec<(String, Vec<Vec<GateTerm>>)> {
    fn walk(
        plan: &Plan,
        effs: &[QuestEffect],
        inherited: &[GateTerm],
        out: &mut Vec<(String, Vec<Vec<GateTerm>>)>,
    ) {
        for e in effs {
            let mut here = inherited.to_vec();
            here.extend(plan.gate_terms(e.gate()));
            if let Verb::DropStake { stake, .. } = &e.verb {
                let id = stake.as_str();
                match out.iter_mut().find(|(s, _)| s == id) {
                    Some((_, alts)) => {
                        if !alts.contains(&here) {
                            alts.push(here.clone());
                        }
                    }
                    None => out.push((id.to_string(), vec![here.clone()])),
                }
            }
            for nested in e.nested_effect_lists() {
                walk(plan, nested, &here, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(plan, effs, &[], &mut out);
    out
}

/// One gate term as the bot tier reads it: the ledger, who holds it, the closed
/// interval with open ends, and whether the gate wants the range to FAIL.
///
/// The holder is carried as the selector the server answers to, for the same
/// reason a volume's `keep_out` box is carried rather than derived: a `party`
/// datum lives on the engine's party fake player, and a bot that mapped the
/// declared scope onto that name itself would hold a piece of the compiler's
/// knowledge in another language, where no Rust test reaches it.
fn term_json(t: &GateTerm) -> Value {
    json!({
        "objective": t.objective,
        "holder": t.holder(),
        "min": t.min,
        "max": t.max,
        "negate": t.negate,
    })
}

/// An l10n-tagged authored string, split into the key the delve ships it under and
/// the canonical English a client that has no translation will actually read.
///
/// The bot asserts the **English**, because that is what a run against the default
/// build puts on the wire (every component carries `fallback`); the key travels
/// beside it so a localized run can assert the same line by its key instead.
///
/// The English is the **visible** text (spec-0096): a chat line reads a styled
/// span as its own text, so the bot's needle carries no markup.
fn worded(s: &str) -> (Option<&str>, std::borrow::Cow<'_, str>) {
    match delvewright_dsl::l10n::untag(s) {
        Some((key, english)) => (Some(key), delvewright_dsl::textstyle::visible(english)),
        None => (None, delvewright_dsl::textstyle::visible(s)),
    }
}

/// **A death plan's words** (spec-0151 §10.8): every field [`build`] writes
/// from a word of the campaign — each lethal volume's message, each stake's
/// collected message and its currency's name — written again from `plan`. A
/// death plan [`build`] made over the plan with its words erased, worded by
/// the plan of the same stage, is the one [`build`] makes over that plan.
pub fn word(dp: &mut Value, plan: &Plan) {
    if let Some(vs) = dp.get_mut("lethal_volumes").and_then(Value::as_array_mut) {
        for (v, vol) in vs.iter_mut().zip(&plan.lethal_volumes) {
            let (key, english) = worded(&vol.message);
            v["message"] = json!(english);
            v["message_key"] = json!(key);
        }
    }
    if let Some(ss) = dp.get_mut("stakes").and_then(Value::as_array_mut) {
        for (j, st) in ss.iter_mut().zip(&plan.campaign.quests.content.stakes) {
            let (key, msg) = worded(&st.collected_message);
            j["collected_message"] = json!(msg);
            j["collected_message_key"] = json!(key);
            j["currency"] = currency(plan.campaign, st.state.as_str());
        }
    }
}

/// A `[lo, hi]` inclusive box, as the harness reads it.
fn boxed(lo: [i32; 3], hi: [i32; 3]) -> Value {
    json!({ "lo": lo, "hi": hi })
}

/// The declared currencies, keyed by the state id a stake names, with the
/// scoreboard objective spec-0032 decided they are kept in.
fn currency(c: &Campaign, state_id: &str) -> Value {
    let decl = c
        .quests
        .content
        .state
        .iter()
        .find(|s| s.id.as_str() == state_id);
    let (name_key, name) = match decl.and_then(|d| d.name.as_deref()) {
        Some(n) => {
            let (k, e) = worded(n);
            (k.map(str::to_string), Some(e.to_string()))
        }
        None => (None, None),
    };
    json!({
        "state": state_id,
        // spec-0032: "Currency is a ledger, not an item" — the objective IS the
        // declaration, which is why naming it here is not reading the emitter.
        "objective": crate::compiler::plan::state_score(state_id),
        "initial": decl.map(|d| d.initial),
        "scope": decl.map(|d| match d.scope {
            delvewright_dsl::StateScope::Player => "player",
            delvewright_dsl::StateScope::Party => "party",
        }),
        "name": name,
        "name_key": name_key,
    })
}

/// **The exported step after which seat `cp` is where a death returns the
/// party** — the bot tier's key for "the checkpoint that governs a death here".
///
/// `-1` for the entry spawn (in force from the start). A plain `set-checkpoint`
/// is in force once the step that fires it completes — during the carry before
/// it, for a `reach` that completes on landing ([`Plan::completes_at`]); a
/// bonfire once the party rests at it, which is the `rest` step itself. Both indices are read off the
/// exported path's layout ([`crate::compiler::plan::Plan::exported_layout`]),
/// the one place the exported coordinates are decided — never counted here.
/// `null` for a checkpoint a trigger sets (it moves on the party's own act, at
/// no step the path can name, so the bot accepts it as in force whenever it is
/// met), and for a bonfire the path never rests at.
fn in_force_after(plan: &Plan, cp: i32, layout: &crate::compiler::plan::ExportedLayout) -> Value {
    if cp < 0 {
        return json!(-1);
    }
    match plan.checkpoints.iter().find(|k| k.index as i32 == cp) {
        Some(k) if k.trigger.is_some() => Value::Null,
        Some(k) if k.rest => layout.rest(k.index).map_or(Value::Null, |i| json!(i)),
        Some(k) => json!(plan.completes_at(layout, k.fire_step)),
        None => Value::Null,
    }
}

/// **Every `crush: true` timed gate, as the bot tier walks its death.**
///
/// Each row carries the region a closing edge judges, the clock, the sides a
/// body can be caught from ([`crate::compiler::nav::gate_approaches`]), the gate
/// that keeps the closing edge live (a disarm's flag, unset), and `crossed_at`:
/// the exported index of the first critical-path step whose proven leg crosses
/// the gate, `null` when no proven leg does; `trial_at` and `trial_mouth`: the
/// exported boundary after which the bot tier walks this gate's death and the
/// mouth it walks to ([`crate::compiler::nav::first_mouth_reach`]), both `null`
/// when no leg start reaches a mouth. Declaration order (ADR-0006).
fn crush_gates(
    plan: &Plan,
    world: &World,
    routes: &[LegRoute],
    layout: &crate::compiler::plan::ExportedLayout,
) -> Vec<Value> {
    plan.timed_gates
        .iter()
        .filter(|g| g.crush)
        .map(|g| {
            let region = crate::compiler::waypoints::normalized_region(g.gate_region);
            let approaches: Vec<Value> = crate::compiler::nav::gate_approaches(world, region)
                .iter()
                .map(|a| json!({ "mouth": a.mouth, "stand": a.stand }))
                .collect();
            let crossed_at = routes
                .iter()
                .find(|leg| crate::compiler::waypoints::leg_crosses_gate(&leg.cells, region))
                .map(|leg| layout.step(leg.to_step));
            // The one boundary the bot tier walks this death at, and the mouth it
            // walks to: decided here, over the proven legs, so a run never picks
            // its boundary by what its own pathfinder happens to find live.
            let kept: Vec<([i32; 3], [i32; 3])> = plan
                .timed_gates
                .iter()
                .filter(|o| o.crush && o.id != g.id)
                .map(|o| crate::compiler::waypoints::normalized_region(o.gate_region))
                .collect();
            let trial = crate::compiler::nav::first_mouth_reach(
                world,
                routes,
                region,
                &crate::compiler::nav::gate_approaches(world, region),
                &kept,
            );
            let (trial_at, trial_mouth) = match trial {
                Some((from_step, a)) => (json!(layout.step(from_step)), json!(a.mouth)),
                None => (Value::Null, Value::Null),
            };
            // A disarm stops the clock for good, so the closing edge is live only
            // while the disarm's flag is unset — the declaration, never the
            // engine's jam bookkeeping.
            let terms: Vec<Value> = g
                .disarm
                .iter()
                .map(|d| {
                    term_json(&GateTerm {
                        objective: crate::compiler::plan::flag_score(&d.sets_flag),
                        party: true,
                        min: Some(1),
                        max: None,
                        negate: true,
                    })
                })
                .collect();
            json!({
                "id": g.id,
                "region": boxed(region.0, region.1),
                "open_ticks": g.open_ticks,
                "closed_ticks": g.closed_ticks,
                "phase": g.phase,
                "approaches": approaches,
                "crossed_at": crossed_at,
                "trial_at": trial_at,
                "trial_mouth": trial_mouth,
                "gate": { "terms": terms },
            })
        })
        .collect()
}

/// Build the artifact for a campaign that has a death loop to prove.
///
/// Returns `None` — no file, no byte moved — for a campaign that declares no
/// lethal volume, no `on_death` and no stake. Every campaign written before
/// spec-0031 is in that set, which is the feature's byte-identity guarantee.
///
/// `table` is [`crate::compiler::stake::build`]'s answer, `None` for a campaign that declares
/// no stake. Its absence is recorded as an empty placement rather than as a hole:
/// the seats are still enumerated, because "respawn puts the player where the
/// checkpoint in force says" is a promise a lethal volume makes with or without a
/// purse to lose.
pub fn build(
    plan: &Plan,
    world: &World,
    entry: Option<[i32; 3]>,
    table: Option<&StakeTable>,
    routes: &[LegRoute],
    layout: &crate::compiler::plan::ExportedLayout,
) -> Option<Value> {
    let c = plan.campaign;
    let on_death = plan.on_death();
    let stakes = &c.quests.content.stakes;
    let crush = crush_gates(plan, world, routes, layout);
    if plan.lethal_volumes.is_empty()
        && on_death.is_empty()
        && stakes.is_empty()
        && crush.is_empty()
    {
        return None;
    }

    let volumes: Vec<Value> = plan
        .lethal_volumes
        .iter()
        .map(|v| {
            let (key, english) = worded(&v.message);
            // **The box a player's own body must keep out of**, computed here and
            // exported rather than left for the harness to work out. The bot
            // excludes a volume from its pathfinder and credits a death to it by
            // comparing a position against a box, and both questions are about a
            // BODY: `region` is the volume, `keep_out` is the volume widened by
            // the player's half-width, and a bot that re-derived the second from
            // the first would be this engine's cell-versus-hitbox rule written a
            // second time, in another language, where no Rust test reaches it.
            let (klo, khi) = delvewright_dsl::metrics::keep_out_box(
                delvewright_dsl::metrics::Body::PLAYER,
                v.region.0,
                v.region.1,
            );
            json!({
                "id": v.id,
                "region": boxed(v.region.0, v.region.1),
                "keep_out": boxed(klo, khi),
                "message": english,
                "message_key": key,
                "damage_type": v.damage_type.id(),
                "dealt_by": if v.dealt_by_content() { "content" } else { "engine" },
                "gate": {
                    "terms": v
                        .staged
                        .as_ref()
                        .map(|g| g.terms.iter().map(term_json).collect::<Vec<_>>())
                        .unwrap_or_default(),
                },
            })
        })
        .collect();

    let deep = deep_effects(on_death);
    let drops: Vec<Value> = drop_stake_gates(plan, on_death)
        .iter()
        .map(|(stake, alts)| {
            json!({
                "stake": stake,
                "gates": alts
                    .iter()
                    .map(|terms| json!({ "terms": terms.iter().map(term_json).collect::<Vec<_>>() }))
                    .collect::<Vec<_>>(),
            })
        })
        .collect();

    let stakes_json: Vec<Value> = stakes
        .iter()
        .map(|s| {
            let (msg_key, msg) = worded(&s.collected_message);
            let forfeit = match s.forfeit() {
                delvewright_dsl::Forfeit::All => json!({ "kind": "all" }),
                delvewright_dsl::Forfeit::None => json!({ "kind": "none" }),
                delvewright_dsl::Forfeit::Proportion { percent } => {
                    json!({ "kind": "proportion", "percent": percent })
                }
                delvewright_dsl::Forfeit::Fixed { amount } => {
                    json!({ "kind": "fixed", "amount": amount })
                }
            };
            json!({
                "id": s.id,
                "currency": currency(c, s.state.as_str()),
                "forfeit": forfeit,
                "max_live": s.max_live(),
                "on_full": s.on_full().token(),
                "collect_by": s.collect_by().token(),
                "collected_message": msg,
                "collected_message_key": msg_key,
                "marker_item": s.marker_item(),
            })
        })
        .collect();

    // The seats. Taken from the placement table when there is one — so the bot
    // compares against exactly the seats the table was keyed on — and derived the
    // same way when there is not, which is [`crate::compiler::stake::seats`]'s whole reason
    // for being public.
    let seats_src = match table {
        Some(t) => t.seats.clone(),
        None => crate::compiler::stake::seats(plan, world, entry),
    };
    let seats: Vec<Value> = seats_src
        .iter()
        .map(|s| {
            json!({
                "cp": s.cp,
                "label": s.label,
                "cell": s.cell,
                "in_force_after": in_force_after(plan, s.cp, layout),
            })
        })
        .collect();

    // The regions and rows. A region carries the lethal volume's id when it IS one,
    // so the harness matches a death region to the box it walked into by NAME
    // rather than by reproducing this module's ordering arithmetic.
    let (regions, rows) = match table {
        Some(t) => (
            t.regions
                .iter()
                .map(|r| {
                    // Matched by BOX, not by index. The table happens to order its
                    // lethal regions exactly as `plan.lethal_volumes` does today, and
                    // an index here would inherit that as an invisible contract — a
                    // later reordering in `compiler::stake` would silently hand the
                    // bot tier the wrong volume's name and every assertion would
                    // still be green.
                    let volume = r.lethal.then(|| {
                        plan.lethal_volumes
                            .iter()
                            .find(|v| v.region == r.region)
                            .map(|v| v.id.clone())
                    });
                    json!({
                        "label": r.label,
                        "lethal": r.lethal,
                        "volume": volume.flatten(),
                        "region": boxed(r.region.0, r.region.1),
                    })
                })
                .collect::<Vec<_>>(),
            t.rows
                .iter()
                .map(|r| {
                    json!({
                        "seat": r.seat,
                        "region": r.region,
                        "anchor": t.anchors[r.anchor],
                    })
                })
                .collect::<Vec<_>>(),
        ),
        None => (Vec::new(), Vec::new()),
    };

    let gate = DeathPlanGate {
        volumes: plan.lethal_volumes.len(),
        on_death_effects: deep.len(),
        stakes: stakes.len(),
        seats: seats.len(),
        rows: rows.len(),
        crush_gates: crush.len(),
    };

    Some(json!({
        "campaign_id": c.world.campaign_id,
        "version": c.world.dsl_version,
        "format_version": DEATH_PLAN_FORMAT_VERSION,
        "lethal_volumes": volumes,
        "on_death": { "effects": deep.len(), "drops_stake": drops },
        "stakes": stakes_json,
        "placement": { "seats": seats, "regions": regions, "rows": rows },
        "crush_gates": crush,
        "binding": gate.to_json(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A contract with no lethal volume cannot prove a content-caused death, and
    /// says so rather than passing quietly — playtest-methodology rule 1.
    #[test]
    fn a_plan_with_no_volume_is_unbound_and_names_the_reason() {
        let g = DeathPlanGate {
            volumes: 0,
            on_death_effects: 3,
            stakes: 1,
            seats: 2,
            rows: 4,
            crush_gates: 0,
        };
        assert!(g.unbound());
        let why = g.reason().expect("an unbound gate owes a reason");
        assert!(why.contains("no lethal volume"), "{why}");
        assert_eq!(g.to_json()["unbound"], json!(true));
    }

    /// …and the mirror: a place to die with nothing promised for it.
    #[test]
    fn a_plan_with_no_on_death_is_unbound_too() {
        let g = DeathPlanGate {
            volumes: 1,
            on_death_effects: 0,
            ..DeathPlanGate::default()
        };
        assert!(g.unbound());
        assert!(g.reason().unwrap().contains("no `on_death` bundle"));
    }

    #[test]
    fn a_plan_with_both_binds() {
        let g = DeathPlanGate {
            volumes: 1,
            on_death_effects: 1,
            stakes: 1,
            seats: 2,
            rows: 4,
            crush_gates: 0,
        };
        assert!(!g.unbound());
        assert_eq!(g.reason(), None);
        assert_eq!(g.to_json()["placement_rows"], json!(4));
    }

    /// The nested descent counts what a `sequence` hides. Written against the DSL's
    /// own `nested_effect_lists`, so a verb that grows a body later is counted
    /// without anybody remembering to come back here.
    #[test]
    fn deep_effects_reaches_inside_a_sequence() {
        let json = serde_json::json!([
            { "type": "narrate", "text": "you fall" },
            { "type": "sequence", "steps": [
                { "at_ticks": 0, "effects": [ { "type": "drop-stake", "stake": "stake/embers" } ] }
            ] }
        ]);
        let effs: Vec<QuestEffect> = serde_json::from_value(json).expect("fixture parses");
        let deep = deep_effects(&effs);
        assert_eq!(deep.len(), 3, "narrate + sequence + the nested drop-stake");
        assert!(
            deep.iter()
                .any(|e| matches!(&e.verb, Verb::DropStake { .. })),
            "a nested drop-stake must be reachable — a hand-rolled walk over the top \
             level would report this campaign as promising nothing on death"
        );
    }

    /// The wording split: the bot asserts the English a default build puts on the
    /// wire, and carries the key for a localized run.
    #[test]
    fn worded_splits_a_tagged_string_into_key_and_english() {
        let tagged = delvewright_dsl::l10n::tag("lethal.the-drop.message", "The floor gives way.");
        assert_eq!(
            worded(&tagged),
            (
                Some("lethal.the-drop.message"),
                "The floor gives way.".into()
            )
        );
        assert_eq!(worded("untagged"), (None, "untagged".into()));
        let styled = delvewright_dsl::l10n::tag(
            "lethal.the-drop.message",
            "The [[obfuscated|floor]] gives way.",
        );
        assert_eq!(
            worded(&styled),
            (
                Some("lethal.the-drop.message"),
                "The floor gives way.".into()
            )
        );
    }
}
