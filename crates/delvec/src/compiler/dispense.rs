//! **A trap's dispenser is fired by a command** (spec-0146 §7): the socket, its
//! facing and its mouth, resolved over the assembled world for the emitter,
//! and the two refusals of a declared act that does nothing (`DW1167`) or
//! cannot happen (`DW1166`).
//!
//! A trap's `effect: {dispense: {item, count}}` names a dispenser the piece
//! holds at its anchor's `dispenser` socket. The engine loads it at setup and,
//! each time the trap's detector fires, spends one round from the slot and
//! summons the projectile the pinned game's dispenser would shoot — at the
//! dispenser's centre plus `offset` of its facing and `lift` up, moving along
//! the facing at `power` — without the game's scatter (ADR-0006). The numbers
//! and the entity are the table's (`delvewright_dsl::dispense`), read from the
//! pinned jars; nothing here is tuned. The piece wires nothing to the
//! dispenser: `DW1047` refuses any origin in its reach.
//!
//! Asked of the assembled world (the edited one when a stage-7 script
//! exists) in the pass that proves the trigger blocks (`DW0917`), and of every
//! block a runtime write may lay in the mouth cell (`mayhold::possible`).

use std::collections::BTreeMap;

use crate::compiler::blockstate::BlockMap;
use crate::compiler::failure::Failure;
use crate::compiler::mayhold::Write;
use crate::compiler::plan::{ResolvedAnchor, TrapPlan};
use delvewright_dsl::{DwCode, ExitTier};

delvewright_dsl::dw_code! {
    /// A trap's dispenser faces a cell that may hold a block a body cannot pass
    /// through: the projectile is placed 0.2 of a block into that cell, so the
    /// act the trap declares cannot happen.
    pub const DW_DISPENSE_MOUTH_BLOCKED: DwCode = DwCode::new("DW1166", ExitTier::Build, Kind::Claim(Claim::Declared));
}

delvewright_dsl::dw_code! {
    /// A trap declares a `dispense` effect on an anchor whose seated piece
    /// names no `dispenser` socket, or whose socket cell holds no dispenser in
    /// the assembled world: the act the trap declares does nothing.
    pub const DW_DISPENSE_NO_DISPENSER: DwCode = DwCode::new("DW1167", ExitTier::Build, Kind::Claim(Claim::Declared));
}

/// One trap's dispense act, resolved: everything the emitter writes.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct DispenseAct {
    /// The dispenser's cell (the anchor's `dispenser` socket).
    pub cell: [i32; 3],
    /// The dispenser's `facing`, as the assembled world holds it.
    pub facing: String,
    /// The unit step of that facing.
    pub step: [i32; 3],
    /// The cell the dispenser faces.
    pub mouth_cell: [i32; 3],
    /// Where the projectile is summoned: the centre plus `offset` of the
    /// facing plus `lift` up.
    pub position: [f64; 3],
    /// The projectile's motion: the facing times `power`.
    pub motion: [f64; 3],
    /// The entity the act summons.
    pub entity: String,
    /// The item the dispenser holds and spends.
    pub item: String,
}

/// Every trap's act, by the trap's sanitized name.
pub type Acts = BTreeMap<String, DispenseAct>;

/// The unit step of a dispenser `facing`, or `None` for a value the block does
/// not take.
pub fn facing_step(facing: &str) -> Option<[i32; 3]> {
    Some(match facing {
        "down" => [0, -1, 0],
        "up" => [0, 1, 0],
        "north" => [0, 0, -1],
        "south" => [0, 0, 1],
        "west" => [-1, 0, 0],
        "east" => [1, 0, 0],
        _ => return None,
    })
}

/// The act a dispenser at `cell` facing `facing` performs with `item`, or
/// `None` when the item has no command form or the facing is not one.
pub fn act_at(cell: [i32; 3], facing: &str, item: &str) -> Option<DispenseAct> {
    let step = facing_step(facing)?;
    let entity = delvewright_dsl::dispense::act(item)?.form.clone()?;
    let shot = delvewright_dsl::dispense::shot();
    let mut position = [0.0; 3];
    let mut motion = [0.0; 3];
    for i in 0..3 {
        let f = f64::from(step[i]);
        position[i] = f64::from(cell[i]) + 0.5 + shot.offset * f;
        motion[i] = shot.power * f;
    }
    position[1] += shot.lift;
    Some(DispenseAct {
        cell,
        facing: facing.to_string(),
        step,
        mouth_cell: [cell[0] + step[0], cell[1] + step[1], cell[2] + step[2]],
        position,
        motion,
        entity,
        item: item.to_string(),
    })
}

/// What [`resolve`] examined.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
pub struct DispenseBinding {
    /// Traps of the plan.
    pub traps: usize,
    /// Traps that declare a `dispense` effect.
    pub effects: usize,
    /// Of those, the ones whose socket resolved to a dispenser.
    pub sockets: usize,
    /// Blocks the mouth cells may hold, judged.
    pub mouth_blocks: usize,
}

impl DispenseBinding {
    /// The binding line, printed before the verdict, zeroes included.
    pub fn line(&self) -> String {
        format!(
            "dispense binding: {} trap(s) declare a dispense effect of {}; {} resolve a dispenser \
             at their socket; {} block(s) the mouth cells may hold judged passable",
            self.effects, self.traps, self.sockets, self.mouth_blocks
        )
    }
}

fn areas_of(anchors: &BTreeMap<(String, String), ResolvedAnchor>, name: &str) -> String {
    let areas: Vec<String> = anchors
        .keys()
        .filter(|(_, n)| n == name)
        .map(|(a, _)| format!("`{a}`"))
        .collect();
    if areas.is_empty() {
        "no area".to_string()
    } else {
        areas.join(", ")
    }
}

/// **Resolve every trap's dispense act** over the assembled world and every
/// block a runtime write may lay (`writes`): `DW1167` for an effect whose
/// anchor names no socket or whose socket holds no dispenser, `DW1166` for a
/// dispenser facing a cell that may hold a block a body cannot pass through.
/// Every trap that declares an effect is judged; the first refusal in trap
/// order names every trap of its code.
pub fn resolve(
    blocks: &BlockMap,
    writes: &[Write],
    traps: &[TrapPlan],
    anchors: &BTreeMap<(String, String), ResolvedAnchor>,
) -> (DispenseBinding, Result<Acts, Failure>) {
    let mut b = DispenseBinding {
        traps: traps.len(),
        ..DispenseBinding::default()
    };
    let mut acts = Acts::new();
    let mut none: Vec<String> = Vec::new();
    let mut blocked: Vec<String> = Vec::new();
    let mut unformed: Vec<String> = Vec::new();
    for t in traps {
        let Some((item, _)) = &t.payload else {
            continue;
        };
        b.effects += 1;
        let Some(cell) = t.dispenser else {
            none.push(format!(
                "  trap `{}` dispenses `{item}` from anchor `{}` (in {}), whose piece names no \
                 `dispenser` socket",
                t.id,
                t.at_anchor,
                areas_of(anchors, &t.at_anchor)
            ));
            continue;
        };
        let found = blocks.get(&cell).map_or("minecraft:air", |s| s.as_str());
        if delvewright_dsl::blockshape::base_id(found) != "minecraft:dispenser" {
            none.push(format!(
                "  trap `{}` dispenses `{item}` from anchor `{}`'s socket at [{}, {}, {}], which \
                 holds `{found}` in the assembled world, not a dispenser",
                t.id, t.at_anchor, cell[0], cell[1], cell[2]
            ));
            continue;
        }
        let facing = delvewright_dsl::blockshape::state_value(found, "facing")
            .map(str::to_string)
            .or_else(|| {
                delvewright_dsl::blocks::BlockRegistry::v1_21_11()
                    .default_state("minecraft:dispenser")
                    .and_then(|d| d.get("facing").cloned())
            })
            .unwrap_or_default();
        let Some(act) = act_at(cell, &facing, item) else {
            unformed.push(format!(
                "  trap `{}` dispenses `{item}` from a dispenser facing `{facing}`",
                t.id
            ));
            continue;
        };
        b.sockets += 1;
        let m = act.mouth_cell;
        for (block, how) in crate::compiler::mayhold::possible(blocks, writes, m) {
            b.mouth_blocks += 1;
            if !delvewright_dsl::blockshape::passes_body(block) {
                blocked.push(format!(
                    "  trap `{}`: the dispenser at [{}, {}, {}] faces `{facing}`, into \
                     [{}, {}, {}], which holds `{block}` {how}",
                    t.id, cell[0], cell[1], cell[2], m[0], m[1], m[2]
                ));
            }
        }
        acts.insert(t.safe.clone(), act);
    }
    if !none.is_empty() {
        return (
            b,
            Err(Failure {
                code: DW_DISPENSE_NO_DISPENSER,
                message: format!(
                    "{} trap(s) declare a `dispense` effect with no dispenser to fire.\n{}\n\
                     The engine fires a trap's dispenser by a command at the cell the trap's \
                     anchor names as its `dispenser` socket; with no socket, or no dispenser in \
                     it, the effect the trap declares does nothing. The moves: give the piece a \
                     dispenser facing the lane, joined to nothing, and name its cell as the \
                     anchor's `dispenser` (a prefab-library change); or put the trap on an \
                     anchor whose piece has one; or drop the `effect` and say what it was for in \
                     the trap's `payload` (`volley`, `damage`).",
                    none.len(),
                    none.join("\n")
                ),
            }),
        );
    }
    if !unformed.is_empty() {
        return (
            b,
            Err(Failure {
                code: delvewright_dsl::trap::TRAP_DISPENSE_NO_FORM,
                message: format!(
                    "{} trap(s) dispense an item the engine has no command form for, or from a \
                     dispenser with no facing.\n{}",
                    unformed.len(),
                    unformed.join("\n")
                ),
            }),
        );
    }
    if !blocked.is_empty() {
        return (
            b,
            Err(Failure {
                code: DW_DISPENSE_MOUTH_BLOCKED,
                message: format!(
                    "{} trap dispenser(s) face a cell a body cannot pass through.\n{}\n\
                     The engine places the shot 0.2 of a block into the cell the dispenser \
                     faces, as the game's dispenser does, so a block there that a body cannot \
                     pass through takes the shot before it leaves. The moves: turn the \
                     dispenser to face the lane, or clear the cell it faces (a prefab-library \
                     change), or move the write that lays that block.",
                    blocked.len(),
                    blocked.join("\n")
                ),
            }),
        );
    }
    (b, Ok(acts))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::blockstate::interned;
    use delvewright_dsl::{Lethality, TrapReset, TrapTrigger};

    fn trap(socket: Option<[i32; 3]>, item: &str) -> TrapPlan {
        TrapPlan {
            id: "trap/plate".to_string(),
            safe: "plate".to_string(),
            trigger: TrapTrigger::PressurePlate,
            at_anchor: "anchor/march".to_string(),
            trigger_cell: [0, 0, 5],
            dispenser: socket,
            payload: Some((item.to_string(), 4)),
            payload_effects: Vec::new(),
            lethality: Lethality::Harmful,
            reset: TrapReset::Rearm,
            disarm: None,
            requires_flags: Vec::new(),
            forbids_flags: Vec::new(),
            requires_state: Vec::new(),
            unleaned: Vec::new(),
        }
    }

    fn world(cells: &[([i32; 3], &str)]) -> BlockMap {
        let mut m = BTreeMap::new();
        for (c, b) in cells {
            m.insert(*c, b.to_string());
        }
        interned(m)
    }

    /// The act for all six facings: the position is 0.7 along the facing from
    /// the centre and 0.1 up, the motion 1.1 along the facing.
    #[test]
    fn the_act_for_each_facing() {
        let d = [10, 64, -3];
        for (facing, step) in [
            ("north", [0, 0, -1]),
            ("south", [0, 0, 1]),
            ("west", [-1, 0, 0]),
            ("east", [1, 0, 0]),
            ("up", [0, 1, 0]),
            ("down", [0, -1, 0]),
        ] {
            let a = act_at(d, facing, "minecraft:arrow").unwrap();
            assert_eq!(a.step, step);
            assert_eq!(
                a.mouth_cell,
                [d[0] + step[0], d[1] + step[1], d[2] + step[2]]
            );
            for i in 0..3 {
                let f = f64::from(step[i]);
                let lift = if i == 1 { 0.1 } else { 0.0 };
                assert!((a.position[i] - (f64::from(d[i]) + 0.5 + 0.7 * f + lift)).abs() < 1e-9);
                assert!((a.motion[i] - 1.1 * f).abs() < 1e-9);
            }
            assert_eq!(a.entity, "minecraft:arrow");
        }
        assert_eq!(
            act_at(d, "east", "minecraft:spectral_arrow")
                .unwrap()
                .entity,
            "minecraft:spectral_arrow"
        );
        assert_eq!(
            act_at(d, "east", "minecraft:tipped_arrow").unwrap().entity,
            "minecraft:arrow"
        );
        assert!(act_at(d, "east", "minecraft:snowball").is_none());
        assert!(act_at(d, "sideways", "minecraft:arrow").is_none());
    }

    /// `DW1167`: an effect on an anchor with no socket, and on a socket that
    /// holds no dispenser; silent on the repaired world.
    #[test]
    fn an_effect_with_no_dispenser_is_dw1167() {
        let (b, r) = resolve(
            &world(&[]),
            &[],
            &[trap(None, "minecraft:arrow")],
            &BTreeMap::new(),
        );
        let e = r.unwrap_err();
        assert_eq!(e.code, "DW1167");
        assert!(e.message.contains("trap/plate"), "{}", e.message);
        assert!(
            e.message.contains("names no `dispenser` socket"),
            "{}",
            e.message
        );
        assert_eq!((b.effects, b.sockets), (1, 0));

        let e = resolve(
            &world(&[([0, 1, 0], "minecraft:stone")]),
            &[],
            &[trap(Some([0, 1, 0]), "minecraft:arrow")],
            &BTreeMap::new(),
        )
        .1
        .unwrap_err();
        assert_eq!(e.code, "DW1167");
        assert!(e.message.contains("minecraft:stone"), "{}", e.message);

        let (b, r) = resolve(
            &world(&[(
                [0, 1, 0],
                "minecraft:dispenser[facing=south,triggered=false]",
            )]),
            &[],
            &[trap(Some([0, 1, 0]), "minecraft:arrow")],
            &BTreeMap::new(),
        );
        let acts = r.unwrap();
        assert_eq!(acts["plate"].mouth_cell, [0, 1, 1]);
        assert_eq!((b.effects, b.sockets, b.mouth_blocks), (1, 1, 1));
        println!("{}", b.line());
    }

    /// `DW1166`: a dispenser facing a full block, or a cell a write may fill;
    /// silent when it faces open air or a plate.
    #[test]
    fn a_dispenser_facing_a_wall_is_dw1166() {
        let disp = "minecraft:dispenser[facing=east,triggered=false]";
        let e = resolve(
            &world(&[([0, 1, 0], disp), ([1, 1, 0], "minecraft:stone_bricks")]),
            &[],
            &[trap(Some([0, 1, 0]), "minecraft:arrow")],
            &BTreeMap::new(),
        )
        .1
        .unwrap_err();
        assert_eq!(e.code, "DW1166");
        assert!(e.message.contains("[1, 1, 0]"), "{}", e.message);
        assert!(
            e.message.contains("minecraft:stone_bricks"),
            "{}",
            e.message
        );

        let wall = Write {
            region: ([1, 0, 0], [1, 3, 0]),
            block: "minecraft:iron_bars".to_string(),
            label: "`close-gate` at `/content/quests/0`".to_string(),
        };
        let e = resolve(
            &world(&[([0, 1, 0], disp)]),
            std::slice::from_ref(&wall),
            &[trap(Some([0, 1, 0]), "minecraft:arrow")],
            &BTreeMap::new(),
        )
        .1
        .unwrap_err();
        assert_eq!(e.code, "DW1166");
        assert!(e.message.contains("close-gate"), "{}", e.message);

        for mouth in ["minecraft:air", "minecraft:stone_pressure_plate"] {
            let (_, r) = resolve(
                &world(&[([0, 1, 0], disp), ([1, 1, 0], mouth)]),
                &[],
                &[trap(Some([0, 1, 0]), "minecraft:arrow")],
                &BTreeMap::new(),
            );
            assert!(r.is_ok(), "{mouth}");
        }
    }

    /// A dispenser whose state names no facing takes the block's default
    /// (`north`), as the game reads it.
    #[test]
    fn a_bare_dispenser_faces_its_default() {
        let (_, r) = resolve(
            &world(&[([0, 1, 0], "minecraft:dispenser")]),
            &[],
            &[trap(Some([0, 1, 0]), "minecraft:arrow")],
            &BTreeMap::new(),
        );
        assert_eq!(r.unwrap()["plate"].facing, "north");
    }

    /// A trap with no effect is not judged and binds nothing.
    #[test]
    fn a_trap_with_no_effect_is_not_judged() {
        let mut t = trap(None, "minecraft:arrow");
        t.payload = None;
        let (b, r) = resolve(&world(&[]), &[], &[t], &BTreeMap::new());
        assert!(r.unwrap().is_empty());
        assert_eq!((b.traps, b.effects), (1, 0));
    }
}
