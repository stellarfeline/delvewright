//! Vehicles (spec-0135 §2, §3): the seat, the re-seat, the removal, and what
//! boarding one does.

use super::*;
use crate::compiler::nav::vehicle::{CART_TRACK_OVER_RAIL_CELL, VehiclePlan, boat_rest_y};
use delvewright_dsl::{EquipSlot, VehicleKind};

/// Ticks between two re-seat checks: a replace-mode `schedule`, so a vehicle
/// costs nothing per tick (spec-0135 §3).
pub(crate) const RESEAT_TICKS: u32 = 100;

/// The tag a re-seat marks a riderless body away from its mark with, for the
/// one function call that follows.
const RESEAT_TAG: &str = "dw_vehicle_reseat";

/// **How far (blocks) a body may stand from where it rests at its mark and
/// still be at it** ([`rest_point`]). A body nobody has moved reads its rest
/// to the save's precision — a boat within 1e-11, a mount held without its
/// AI and a cart on its level rail exactly (the record §5, §11) — and every
/// proof of a ride, a click on the body among them, is made against that
/// rest. A body a hundredth of a block off has been moved, and is seated
/// again: a body in a boat's water shoves it more than a block in half a
/// second (the record §5, T19), and a click proved with seven hundredths of
/// a block to spare misses a body moved by more.
const AT_MARK: &str = "0.01";

/// The advancement a boarding answers through, and its reward function.
pub(super) const BOARD: &str = "vehicle_board";

/// **Where a seated body rests at its mark**: where it is summoned
/// ([`summon_point`]), a cart lifted onto its level rail's track
/// ([`CART_TRACK_OVER_RAIL_CELL`]), where the game puts it at once. The point
/// the re-seat measures a body against.
pub(super) fn rest_point(v: &VehiclePlan) -> [f64; 3] {
    let p = summon_point(v);
    if v.kind == VehicleKind::Minecart {
        [p[0], p[1] + CART_TRACK_OVER_RAIL_CELL, p[2]]
    } else {
        p
    }
}

/// Where a vehicle's body is summoned: the mark's cell centre, a boat afloat
/// in its water cell where the server keeps it ([`boat_rest_y`]).
fn summon_point(v: &VehiclePlan) -> [f64; 3] {
    let p = crate::compiler::nav::cell_center(v.seat);
    if v.kind == VehicleKind::Boat {
        [p[0], boat_rest_y(v.seat[1]), p[2]]
    } else {
        p
    }
}

/// The summon of one vehicle's body.
pub(super) fn vehicle_summon(plan: &Plan, v: &VehiclePlan) -> String {
    let decl = &plan.campaign.quests.content.vehicles[v.index];
    let p = summon_point(v);
    let y = p[1];
    let mut nbt: Vec<String> = vec!["Invulnerable:1b".to_string()];
    if v.kind == VehicleKind::Mount {
        nbt.push("PersistenceRequired:1b".to_string());
        nbt.push("Silent:1b".to_string());
        // **A riderless mount waits** (the record §11, §13): without its AI it
        // neither walks nor turns, so it stands at its mark facing the way it
        // was seated, and the save holds the yaw the summon wrote; boarding
        // gives it its AI back ([`boarding_lines`]).
        nbt.push("NoAI:1b".to_string());
        if v.tame {
            nbt.push("Tame:1b".to_string());
        }
    }
    nbt.push(format!("Rotation:[{}f,0f]", v.yaw));
    // spec-0135 §13: a body of several carries the vehicle's tag and its own.
    if v.several() {
        nbt.push(format!(
            "Tags:[\"dw_vehicle\",\"{}\",\"{}\"]",
            v.group_tag(),
            v.tag()
        ));
    } else {
        nbt.push(format!("Tags:[\"dw_vehicle\",\"{}\"]", v.tag()));
    }
    if let Some(n) = &decl.name {
        nbt.push(format!(
            "CustomName:{},CustomNameVisible:1b",
            snbt_component(n)
        ));
    }
    if v.kind == VehicleKind::Mount {
        // The saddle is the engine's unless a piece is declared there; every
        // drop chance is zero (a ride is never loot).
        let mut items: Vec<String> = Vec::new();
        let mut chances: Vec<String> = Vec::new();
        for slot in EquipSlot::ALL {
            let piece = decl.equipment.as_ref().and_then(|e| e.filled(slot));
            let item = match (piece, slot) {
                (Some(p), _) => format!("{}:{}", slot.nbt(), super::stack::nbt(&p.stack())),
                (None, EquipSlot::Saddle) => {
                    format!("{}:{{id:\"minecraft:saddle\",count:1}}", slot.nbt())
                }
                (None, _) => continue,
            };
            items.push(item);
            chances.push(format!("{}:0.0f", slot.nbt()));
        }
        nbt.push(format!(
            "equipment:{{{}}},drop_chances:{{{}}}",
            items.join(","),
            chances.join(",")
        ));
        let attrs = wrap_attribute_entries(attribute_entries(decl.attributes.as_ref()));
        if let Some(a) = attrs.strip_prefix(',') {
            nbt.push(a.to_string());
        } else if !attrs.is_empty() {
            nbt.push(attrs);
        }
    }
    // DSL v0.83: the body's variant, by the one emission rule.
    if let Some(var) =
        delvewright_dsl::variant_nbt(&v.entity, decl.variant.as_ref()).strip_prefix(',')
    {
        nbt.push(var.to_string());
    }
    format!(
        "summon {} {} {} {} {{{}}}",
        v.entity,
        fmt_f64(p[0]),
        fmt_f64(y),
        fmt_f64(p[2]),
        nbt.join(",")
    )
}

/// **The vehicle body actor `actor` is seated on** (spec-0135 §13): the plan
/// of the one body of the vehicle whose `rider` it is, or `None` for an
/// actor on its own feet.
pub(super) fn rider_vehicle<'p>(plan: &'p Plan, actor: &str) -> Option<&'p VehiclePlan> {
    let v = delvewright_dsl::vehicle_of_rider(plan.campaign, actor)?;
    plan.vehicles.iter().find(|p| p.id == v.id.as_str())
}

/// **The actor's body put aboard its vehicle** (spec-0135 §13), by the pinned
/// game's `ride <actor> mount <vehicle>`, whenever both stand: the puppet,
/// held as it is, on the vehicle held without its AI; or the twin, a free
/// body, on a mount given its AI back, as a player's boarding gives it. A
/// line that finds no body, or no vehicle, does nothing. Empty for an actor
/// that is no vehicle's rider.
pub(super) fn rider_aboard_lines(plan: &Plan, actor: &str) -> Vec<String> {
    let Some(v) = rider_vehicle(plan, actor) else {
        return Vec::new();
    };
    let safe = plan::safe_local(actor);
    let tag = v.tag();
    let twin =
        format!("@e[tag=dw_actor_{safe},tag=!dw_pup_{safe},type=!minecraft:interaction,limit=1]");
    let mut out = vec![
        format!(
            "execute if entity @e[tag={tag}] as @e[tag=dw_pup_{safe},limit=1] run ride @s mount @e[tag={tag},limit=1]"
        ),
        format!(
            "execute if entity @e[tag={tag}] as {twin} run ride @s mount @e[tag={tag},limit=1]"
        ),
    ];
    if v.kind == VehicleKind::Mount {
        out.push(format!(
            "execute as {twin} on vehicle run data merge entity @s[tag={tag}] {{NoAI:0b}}"
        ));
    }
    out
}

/// The removal of one vehicle's bodies: a rider set down, the body leaving
/// unseen — the removal a wave's re-seat performs.
pub(super) fn vehicle_removal_lines(ns: &str, v: &VehiclePlan) -> Vec<String> {
    removal_lines(ns, &v.tag(), false, Exit::Unseen)
}

/// What a `seat-vehicle` runs: the seat function, and the re-seat chain
/// armed — the one `setup_finish` runs, so a seat after a despawn brings the
/// re-seat back with the body.
pub(super) fn vehicle_seat_lines(ns: &str, v: &VehiclePlan) -> Vec<String> {
    vec![
        format!("function {ns}:vehicle_seat_{}", v.safe),
        format!(
            "schedule function {ns}:vehicle_reseat_{} {RESEAT_TICKS}t replace",
            v.safe
        ),
    ]
}

/// What a `despawn-vehicle` runs: the removal, and the re-seat chain cleared —
/// a re-seat that found the body missing would put back what the story took
/// away.
pub(super) fn vehicle_despawn_lines(ns: &str, v: &VehiclePlan) -> Vec<String> {
    let mut out = vehicle_removal_lines(ns, v);
    out.push(format!("schedule clear {ns}:vehicle_reseat_{}", v.safe));
    out
}

/// The bodies of the vehicle a `seat-vehicle` / `despawn-vehicle` names, as
/// planned, in body order.
pub(super) fn vehicle_bodies<'p>(plan: &'p Plan, id: &str) -> Vec<&'p VehiclePlan> {
    plan.vehicles.iter().filter(|v| v.id == id).collect()
}

/// The `dw.sys` holder a vehicle whose count scales writes the party size to
/// when the story seats it (spec-0135 §13): the size its bodies were seated
/// for, which its re-seat reads to put back only the bodies that party has.
pub(super) fn vehicle_party(group_safe: &str) -> String {
    format!("#pn_v_{group_safe}")
}

/// **What a `seat-vehicle` runs** for vehicle `id` (spec-0135 §2, §13): for
/// a vehicle of one body, that body's seat and its re-seat armed; for one of
/// several, the function that seats them all, `vehicle_seat_<id>`.
pub(super) fn vehicle_seat_effect_lines(plan: &Plan, id: &str) -> Vec<String> {
    let ns = &plan.namespace;
    let bodies = vehicle_bodies(plan, id);
    match bodies.as_slice() {
        [] => Vec::new(),
        [v] if !v.several() => vehicle_seat_lines(ns, v),
        [v, ..] => vec![format!("function {ns}:vehicle_seat_{}", v.group_safe())],
    }
}

/// **What a `despawn-vehicle` runs** for vehicle `id`: every body removed
/// and every re-seat cleared.
pub(super) fn vehicle_despawn_effect_lines(plan: &Plan, id: &str) -> Vec<String> {
    let ns = &plan.namespace;
    let bodies = vehicle_bodies(plan, id);
    match bodies.as_slice() {
        [] => Vec::new(),
        [v] if !v.several() => vehicle_despawn_lines(ns, v),
        [v, ..] => {
            let mut out = removal_lines(ns, &v.group_tag(), false, Exit::Unseen);
            out.extend(
                bodies
                    .iter()
                    .map(|b| format!("schedule clear {ns}:vehicle_reseat_{}", b.safe)),
            );
            out
        }
    }
}

/// `setup_finish` lines: each vehicle seated at load seated, and its re-seat
/// chain started; a vehicle seated `by-story` waits for its `seat-vehicle`.
/// Empty for a campaign that declares none, so its `setup_finish` is
/// byte-identical.
pub(super) fn vehicle_setup(plan: &Plan) -> Vec<String> {
    let mut out = Vec::new();
    for v in plan
        .vehicles
        .iter()
        .filter(|v| v.seated == delvewright_dsl::VehicleSeated::AtLoad && v.body == 0)
    {
        out.extend(vehicle_seat_effect_lines(plan, &v.id));
    }
    out
}

/// The function that seats every body of a vehicle of several (spec-0135
/// §13): the party counted when the count scales, every standing body
/// removed and every re-seat cleared, then each body the party has seated
/// and its re-seat armed. `None` for a vehicle of one body.
///
/// A vehicle whose count scales seats its bodies in `vehicle_seat_<id>_party`,
/// which reads the party size its seat measured — so a PackTest, whose party
/// is its own dummy, states the size it judges and seats the vehicle at it
/// (the wave's split, spec-0134 §4).
fn vehicle_group_seat(plan: &Plan, first: &VehiclePlan) -> Vec<(String, String)> {
    if !first.several() {
        return Vec::new();
    }
    let ns = &plan.namespace;
    let g = first.group_safe();
    let bodies = vehicle_bodies(plan, &first.id);
    let mut out = Vec::new();
    let mut fns = Vec::new();
    if first.count.scales() {
        fns.push((
            format!("vehicle_seat_{g}"),
            lines(&[
                format!(
                    "execute store result score {} dw.sys if entity @a[tag=!dw_cutscene]",
                    vehicle_party(&g)
                ),
                format!("function {ns}:{}", vehicle_party_seat_fn(&g)),
            ]),
        ));
    }
    out.extend(vehicle_despawn_effect_lines(plan, &first.id));
    for b in &bodies {
        let guard = match b.threshold {
            None => String::new(),
            Some(t) => format!(
                "execute if score {} dw.sys matches {t}.. run ",
                vehicle_party(&g)
            ),
        };
        for line in vehicle_seat_lines(ns, b) {
            out.push(format!("{guard}{line}"));
        }
    }
    let name = if first.count.scales() {
        vehicle_party_seat_fn(&g)
    } else {
        format!("vehicle_seat_{g}")
    };
    fns.push((name, lines(&out)));
    fns
}

/// The function that seats a vehicle whose count scales at the party size
/// its seat measured (spec-0135 §13).
pub(super) fn vehicle_party_seat_fn(group_safe: &str) -> String {
    format!("vehicle_seat_{group_safe}_party")
}

/// Two functions per vehicle: `vehicle_seat_<s>` (any standing body removed
/// unseen, then the summon, a mount held still) and `vehicle_reseat_<s>` (a
/// body missing, or a riderless body away from its mark, seated again; the
/// chain re-armed) — so a vehicle nobody rides is at its mark, which is where
/// every proof of a ride starts.
pub(super) fn emit_vehicle_functions(plan: &Plan) -> Vec<(String, String)> {
    let ns = &plan.namespace;
    let mut fns = Vec::new();
    for v in &plan.vehicles {
        let tag = v.tag();
        // spec-0135 §13: a body past the count's base is put back only when
        // the party it was seated for had it.
        let missing = match v.threshold {
            None => String::new(),
            Some(t) => format!(
                "if score {} dw.sys matches {t}.. ",
                vehicle_party(&v.group_safe())
            ),
        };
        if v.body == 0 {
            fns.extend(vehicle_group_seat(plan, v));
        }
        let mut seat = vehicle_removal_lines(ns, v);
        seat.push(vehicle_summon(plan, v));
        // spec-0135 §13: the actor it seats, put aboard when it stands.
        if let Some(r) = &plan.campaign.quests.content.vehicles[v.index].rider {
            seat.extend(rider_aboard_lines(plan, r.as_str()));
        }
        fns.push((format!("vehicle_seat_{}", v.safe), lines(&seat)));
        let p = rest_point(v);
        let mut reseat = vec![
            format!(
                "execute as @e[tag={tag}] unless entity @s[x={},y={},z={},distance=..{AT_MARK}] run tag @s add {RESEAT_TAG}",
                fmt_f64(p[0]),
                fmt_f64(p[1]),
                fmt_f64(p[2]),
            ),
            format!(
                "execute as @e[tag={tag},tag={RESEAT_TAG}] on passengers on vehicle run tag @s remove {RESEAT_TAG}"
            ),
            format!(
                "execute if entity @e[tag={tag},tag={RESEAT_TAG}] run function {ns}:vehicle_seat_{}",
                v.safe
            ),
            format!(
                "execute unless entity @e[tag={tag}] {missing}run function {ns}:vehicle_seat_{}",
                v.safe
            ),
            format!("tag @e[tag={RESEAT_TAG}] remove {RESEAT_TAG}"),
            format!(
                "schedule function {ns}:vehicle_reseat_{} {RESEAT_TICKS}t replace",
                v.safe
            ),
        ];
        if v.left == delvewright_dsl::VehicleLeft::WhereLeft {
            // spec-0135 §3: a body its rider left stays where it was left —
            // never re-seated while it stands, a mount held there without
            // its AI as at its mark; only a missing body is seated again.
            reseat = vec![
                format!("tag @e[tag={tag}] add {RESEAT_TAG}"),
                format!(
                    "execute as @e[tag={tag},tag={RESEAT_TAG}] on passengers on vehicle run tag @s remove {RESEAT_TAG}"
                ),
            ];
            if v.kind == VehicleKind::Mount {
                reseat.push(format!(
                    "execute as @e[tag={tag},tag={RESEAT_TAG}] run data merge entity @s {{NoAI:1b}}"
                ));
            }
            reseat.extend([
                format!("tag @e[tag={RESEAT_TAG}] remove {RESEAT_TAG}"),
                format!(
                    "execute unless entity @e[tag={tag}] {missing}run function {ns}:vehicle_seat_{}",
                    v.safe
                ),
                format!(
                    "schedule function {ns}:vehicle_reseat_{} {RESEAT_TICKS}t replace",
                    v.safe
                ),
            ]);
        }
        fns.push((format!("vehicle_reseat_{}", v.safe), lines(&reseat)));
    }
    if let Some(board) = boarding_lines(plan) {
        fns.push((BOARD.to_string(), lines(&board)));
    }
    fns
}

/// **What boarding a vehicle does** (the record §11), run as the player who
/// boarded, by the `minecraft:started_riding` advancement: a cart is pushed
/// the way it faces — the rails take it from there — and a mount is given its
/// speed back. `None` for a campaign with no cart and no mount, which emits
/// neither the function nor the advancement.
fn boarding_lines(plan: &Plan) -> Option<Vec<String>> {
    let ns = &plan.namespace;
    let mut out = Vec::new();
    for v in &plan.vehicles {
        match v.kind {
            VehicleKind::Minecart => {
                let push = crate::compiler::rail::CART_PUSH;
                out.push(format!(
                    "execute on vehicle run data merge entity @s[tag={}] {{Motion:[{}d,0.0d,{}d]}}",
                    v.tag(),
                    fmt_f64(f64::from(v.facing[0]) * push),
                    fmt_f64(f64::from(v.facing[1]) * push),
                ));
            }
            VehicleKind::Mount => out.push(format!(
                "execute on vehicle run data merge entity @s[tag={}] {{NoAI:0b}}",
                v.tag()
            )),
            VehicleKind::Boat => {}
        }
    }
    if out.is_empty() {
        return None;
    }
    out.push(format!("advancement revoke @s only {ns}:{BOARD}"));
    Some(out)
}

/// The advancement [`boarding_lines`] answers through, when the campaign has
/// a cart or a mount.
pub(super) fn boarding_advancement(plan: &Plan) -> Option<(String, Value)> {
    boarding_lines(plan)?;
    Some((
        BOARD.to_string(),
        json!({
            "criteria": { "board": { "trigger": "minecraft:started_riding" } },
            "rewards": { "function": format!("{}:{BOARD}", plan.namespace) }
        }),
    ))
}
