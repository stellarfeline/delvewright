//! **The placements ledger** (spec-0112 §4): every block, block entity and body
//! the datapack places outside the structure templates, and every removal, as
//! one record each — and the command that does it is written from the record.
//!
//! A [`Placed`] row is the object (a block at a cell, a container's item, a
//! body with its whole summon compound, a removal by tag) and when it fires: at
//! world setup, at a critical-path step, or on a beat nobody has to play. The
//! emitter makes every placing line of the functions this module names through
//! [`Placed::command`], so the line and the record cannot disagree; the build
//! writes the ledger as `validation/placed.json`, and a configuration's world
//! ([`crate::compiler::view::review`]) lays every row its arrival holds
//! ([`rows_at`]). The region writes stay [`crate::compiler::plan::RegionEvent`]:
//! a row is a single cell or a single body, a region event is a box.
//!
//! `nbt` is the summon's whole compound as the command carries it — a
//! mannequin's `profile`, a `block_display`'s `block_state` and
//! `transformation`, an `item_display`'s `item` — parsed back by [`parse_snbt`]
//! into the compound the written world holds, so the body written is the body
//! the server would hold.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::compiler::view::world::{EntityRecord, Nbt};

/// When a row's command runs.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub enum Firing {
    /// In `setup_finish`, before any beat.
    Setup,
    /// At the completion, activation or performance of `critical_path[i]`.
    Step(usize),
    /// On a beat nobody has to play (a sprung trap, an optional quest the path
    /// does not play), named:
    /// no configuration lays it.
    Unforced(String),
}

/// What a row places.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub enum PlacedObject {
    /// `setblock <x> <y> <z> <state>`.
    Block { cell: [i32; 3], state: String },
    /// `item replace block <x> <y> <z> <slot> with <stack>`: a container's item.
    Item {
        cell: [i32; 3],
        slot: String,
        stack: String,
    },
    /// `data merge block <x> <y> <z> <nbt>`: keys written into the block
    /// entity standing at the cell — a sign's text (spec-0128 §8).
    Data { cell: [i32; 3], nbt: String },
    /// `summon <kind> <x> <y> <z> <nbt>`: a body, a hitbox, a marker, an
    /// assembly part. `pos` is the command's own coordinate text.
    Entity {
        kind: String,
        pos: [String; 3],
        nbt: String,
    },
    /// `kill @e[tag=<tag>]`, or `<prefix> kill @e[tag=<tag>]`: every earlier
    /// body carrying the tag is removed.
    Removed { tag: String, line: String },
}

/// One row of the ledger.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Placed {
    pub fired: Firing,
    pub object: PlacedObject,
    /// The function whose line this row is; empty for a row no function has
    /// been read for yet.
    pub function: String,
}

impl Placed {
    /// A block written at setup or at a firing.
    pub fn block(fired: Firing, cell: [i32; 3], state: &str) -> Placed {
        Placed {
            fired,
            object: PlacedObject::Block {
                cell,
                state: state.to_string(),
            },
            function: String::new(),
        }
    }

    /// A body summoned at `pos` (the command's coordinate text) with its
    /// whole compound `nbt` (`{…}`).
    pub fn entity(fired: Firing, kind: &str, pos: [String; 3], nbt: String) -> Placed {
        Placed {
            fired,
            object: PlacedObject::Entity {
                kind: kind.to_string(),
                pos,
                nbt,
            },
            function: String::new(),
        }
    }

    /// The row a `summon <kind> <x> <y> <z> <nbt>` line states. `None` for any
    /// other line.
    pub fn of_summon(fired: Firing, line: &str) -> Option<Placed> {
        let rest = line.strip_prefix("summon ")?;
        let mut it = rest.splitn(5, ' ');
        let kind = it.next()?;
        let x = it.next()?;
        let y = it.next()?;
        let z = it.next()?;
        // A summon with no compound keeps none: the line is written back as
        // it was read.
        let nbt = it.next().unwrap_or("");
        Some(Placed::entity(
            fired,
            kind,
            [x.to_string(), y.to_string(), z.to_string()],
            nbt.to_string(),
        ))
    }

    /// The row a `setblock <x> <y> <z> <state>`, `item replace block <x> <y>
    /// <z> <slot> with <stack>` or `data merge block <x> <y> <z> <nbt>` line
    /// states. `None` for any other line.
    pub fn of_block_line(fired: Firing, line: &str) -> Option<Placed> {
        if let Some(rest) = line.strip_prefix("data merge block ") {
            let mut it = rest.splitn(4, ' ');
            let cell = [
                it.next()?.parse().ok()?,
                it.next()?.parse().ok()?,
                it.next()?.parse().ok()?,
            ];
            return Some(Placed::data(fired, cell, it.next()?));
        }
        if let Some(rest) = line.strip_prefix("setblock ") {
            let mut it = rest.splitn(4, ' ');
            let c = [
                it.next()?.parse().ok()?,
                it.next()?.parse().ok()?,
                it.next()?.parse().ok()?,
            ];
            return Some(Placed::block(fired, c, it.next()?));
        }
        let rest = line.strip_prefix("item replace block ")?;
        let mut it = rest.splitn(4, ' ');
        let c = [
            it.next()?.parse().ok()?,
            it.next()?.parse().ok()?,
            it.next()?.parse().ok()?,
        ];
        let tail = it.next()?;
        let (slot, stack) = tail.split_once(" with ")?;
        Some(Placed {
            fired,
            object: PlacedObject::Item {
                cell: c,
                slot: slot.to_string(),
                stack: stack.to_string(),
            },
            function: String::new(),
        })
    }

    /// Keys `nbt` (`{…}`) written into the block entity at `cell`.
    pub fn data(fired: Firing, cell: [i32; 3], nbt: &str) -> Placed {
        Placed {
            fired,
            object: PlacedObject::Data {
                cell,
                nbt: nbt.to_string(),
            },
            function: String::new(),
        }
    }

    /// A removal of every body tagged `tag`, by the line `line`.
    pub fn removed(fired: Firing, tag: &str, line: &str) -> Placed {
        Placed {
            fired,
            object: PlacedObject::Removed {
                tag: tag.to_string(),
                line: line.to_string(),
            },
            function: String::new(),
        }
    }

    /// **The one way a placing line is written**: the command this row runs.
    pub fn command(&self) -> String {
        match &self.object {
            PlacedObject::Block { cell, state } => {
                format!("setblock {} {} {} {state}", cell[0], cell[1], cell[2])
            }
            PlacedObject::Item { cell, slot, stack } => format!(
                "item replace block {} {} {} {slot} with {stack}",
                cell[0], cell[1], cell[2]
            ),
            PlacedObject::Data { cell, nbt } => {
                format!("data merge block {} {} {} {nbt}", cell[0], cell[1], cell[2])
            }
            PlacedObject::Entity { kind, pos, nbt } => {
                let line = format!("summon {kind} {} {} {}", pos[0], pos[1], pos[2]);
                if nbt.is_empty() {
                    line
                } else {
                    format!("{line} {nbt}")
                }
            }
            PlacedObject::Removed { line, .. } => line.clone(),
        }
    }

    /// The row as `validation/placed.json` states it.
    pub fn to_json(&self, plan: &crate::compiler::plan::Plan) -> Value {
        let fired = match &self.fired {
            Firing::Setup => json!("setup"),
            Firing::Step(i) => json!({
                "step": i,
                "id": plan.critical_path.get(*i).and_then(crate::compiler::view::beat::step_id),
            }),
            Firing::Unforced(blame) => json!({ "unforced": blame }),
        };
        let object = match &self.object {
            PlacedObject::Block { cell, state } => json!({"block": state, "cell": cell}),
            PlacedObject::Item { cell, slot, stack } => {
                json!({"item": stack, "slot": slot, "cell": cell})
            }
            PlacedObject::Data { cell, nbt } => json!({"data": nbt, "cell": cell}),
            PlacedObject::Entity { kind, pos, .. } => {
                let tags = self.entity_record().map(|e| e.tags).unwrap_or_default();
                json!({"entity": kind, "pos": pos, "tags": tags})
            }
            PlacedObject::Removed { tag, .. } => json!({"removed": tag}),
        };
        json!({
            "fired": fired,
            "function": self.function,
            "object": object,
            "command": self.command(),
        })
    }

    /// The body this row summons, as the written world holds it: the parsed
    /// compound, the numeric position, the yaw its `Rotation` states and its
    /// `Tags`. `None` for a row that summons nothing, or a position given
    /// relative to an executor (`~`), which no world can write.
    pub fn entity_record(&self) -> Option<EntityRecord> {
        let PlacedObject::Entity { kind, pos, nbt } = &self.object else {
            return None;
        };
        let p = [
            pos[0].parse::<f64>().ok()?,
            pos[1].parse::<f64>().ok()?,
            pos[2].parse::<f64>().ok()?,
        ];
        let mut compound = if nbt.is_empty() {
            Nbt::Compound(Vec::new())
        } else {
            parse_snbt(nbt).unwrap_or(Nbt::Compound(Vec::new()))
        };
        let yaw = match compound.get("Rotation") {
            Some(Nbt::List(r)) => match r.first() {
                Some(Nbt::Float(f)) => *f,
                Some(Nbt::Double(d)) => *d as f32,
                Some(Nbt::Int(i)) => *i as f32,
                _ => 0.0,
            },
            _ => 0.0,
        };
        let tags = match compound.get("Tags") {
            Some(Nbt::List(t)) => t
                .iter()
                .filter_map(|x| match x {
                    Nbt::Str(s) => Some(s.clone()),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        };
        let kind = if kind.contains(':') {
            kind.clone()
        } else {
            format!("minecraft:{kind}")
        };
        let (p, yaw) = as_the_server_holds(&kind, p, yaw, &mut compound);
        Some(EntityRecord {
            kind,
            pos: p,
            yaw,
            tags,
            nbt: compound,
        })
    }
}

/// **A summoned body as the pinned server holds it once it stands**: what
/// the game recomputes from the summon's compound, so the body written is the
/// body the save holds (`DW1040`). Measured against the pinned server's save
/// of the gallery (`tools/ci/check-written-world.py`):
///
/// - an item frame or glow item frame hangs on the face of its `block_pos`
///   its `Facing` turns away from: its position is that cell's centre less
///   0.46875 along the facing, and its rotation is the facing's — a yaw of
///   the facing's horizontal index times 90 (south 0, west 90, north 180,
///   east 270) for a wall, a pitch of −90 (up) or 90 (down) for a floor or a
///   ceiling;
/// - an armour stand that is not a marker saves no `Marker`, and its `Pose`
///   saves only the parts that differ from the stand's default pose (head and
///   body 0 0 0, left arm −10 0 −10, right arm −15 0 10, left leg −1 0 −1,
///   right leg 1 0 1).
fn as_the_server_holds(kind: &str, p: [f64; 3], yaw: f32, c: &mut Nbt) -> ([f64; 3], f32) {
    match kind {
        "minecraft:item_frame" | "minecraft:glow_item_frame" => {
            let facing = match c.get("Facing") {
                Some(Nbt::Byte(b)) => i32::from(*b),
                Some(Nbt::Int(i)) => *i,
                _ => return (p, yaw),
            };
            let Some(Nbt::IntArray(bp)) = c.get("block_pos") else {
                return (p, yaw);
            };
            let [bx, by, bz] = [bp[0], bp[1], bp[2]].map(f64::from);
            let (d, rot): ([f64; 3], [f32; 2]) = match facing {
                0 => ([0.0, -1.0, 0.0], [0.0, 90.0]),
                1 => ([0.0, 1.0, 0.0], [0.0, -90.0]),
                2 => ([0.0, 0.0, -1.0], [180.0, 0.0]),
                3 => ([0.0, 0.0, 1.0], [0.0, 0.0]),
                4 => ([-1.0, 0.0, 0.0], [90.0, 0.0]),
                5 => ([1.0, 0.0, 0.0], [270.0, 0.0]),
                _ => return (p, yaw),
            };
            const DEPTH: f64 = 0.46875;
            let pos = [
                bx + 0.5 - d[0] * DEPTH,
                by + 0.5 - d[1] * DEPTH,
                bz + 0.5 - d[2] * DEPTH,
            ];
            c.set(
                "Pos",
                Nbt::List(pos.iter().map(|v| Nbt::Double(*v)).collect()),
            );
            c.set(
                "Rotation",
                Nbt::List(vec![Nbt::Float(rot[0]), Nbt::Float(rot[1])]),
            );
            (pos, rot[0])
        }
        "minecraft:armor_stand" => {
            const DEFAULT_POSE: [(&str, [f32; 3]); 6] = [
                ("Head", [0.0, 0.0, 0.0]),
                ("Body", [0.0, 0.0, 0.0]),
                ("LeftArm", [-10.0, 0.0, -10.0]),
                ("RightArm", [-15.0, 0.0, 10.0]),
                ("LeftLeg", [-1.0, 0.0, -1.0]),
                ("RightLeg", [1.0, 0.0, 1.0]),
            ];
            let angles = |v: &Nbt| -> Option<[f32; 3]> {
                let Nbt::List(l) = v else { return None };
                let f = |x: &Nbt| match x {
                    Nbt::Float(f) => Some(*f),
                    Nbt::Double(d) => Some(*d as f32),
                    Nbt::Int(i) => Some(*i as f32),
                    _ => None,
                };
                (l.len() == 3).then(|| Some([f(&l[0])?, f(&l[1])?, f(&l[2])?]))?
            };
            if let Nbt::Compound(e) = c {
                e.retain(|(k, v)| !(k == "Marker" && *v == Nbt::Byte(0)));
                for (k, v) in e.iter_mut() {
                    if k == "Pose"
                        && let Nbt::Compound(parts) = v
                    {
                        parts.retain(|(part, a)| {
                            !DEFAULT_POSE
                                .iter()
                                .any(|(n, d)| n == part && angles(a) == Some(*d))
                        });
                    }
                }
            }
            (p, yaw)
        }
        _ => (p, yaw),
    }
}

/// The whole ledger of a build, in emission order.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Ledger {
    pub rows: Vec<Placed>,
}

impl Ledger {
    /// Record `rows` and hand back their commands, in order.
    pub fn record(&mut self, rows: Vec<Placed>) -> Vec<String> {
        let lines = rows.iter().map(Placed::command).collect();
        self.rows.extend(rows);
        lines
    }

    /// `validation/placed.json`: every row with its firing, its object and its
    /// command, and the counts by firing and by object.
    pub fn to_json(&self, plan: &crate::compiler::plan::Plan) -> Value {
        let mut by_object: BTreeMap<&str, usize> = BTreeMap::new();
        let mut by_firing: BTreeMap<&str, usize> = BTreeMap::new();
        for r in &self.rows {
            *by_object
                .entry(match r.object {
                    PlacedObject::Block { .. } => "block",
                    PlacedObject::Item { .. } => "item",
                    PlacedObject::Data { .. } => "data",
                    PlacedObject::Entity { .. } => "entity",
                    PlacedObject::Removed { .. } => "removed",
                })
                .or_default() += 1;
            *by_firing
                .entry(match r.fired {
                    Firing::Setup => "setup",
                    Firing::Step(_) => "step",
                    Firing::Unforced(_) => "unforced",
                })
                .or_default() += 1;
        }
        json!({
            "rows": self.rows.iter().map(|r| r.to_json(plan)).collect::<Vec<_>>(),
            "by_object": by_object,
            "by_firing": by_firing,
        })
    }
}

impl Ledger {
    /// The body rows a world cannot hold as written: a position that is no
    /// absolute number (a summon run `at` something), or a compound that does
    /// not read as SNBT. Each is named on the build's binding line; none is
    /// written into a frame's world.
    pub fn unplaceable(&self) -> Vec<&Placed> {
        self.rows
            .iter()
            .filter(|r| match &r.object {
                PlacedObject::Entity { pos, nbt, .. } => {
                    pos.iter().any(|p| p.parse::<f64>().is_err())
                        || (!nbt.is_empty() && parse_snbt(nbt).is_err())
                }
                _ => false,
            })
            .collect()
    }

    /// Read a ledger back from the `validation/placed.json` a build wrote:
    /// each row from its firing and its command. A row whose command no longer
    /// reads as a placing line is dropped.
    pub fn from_json(v: &Value) -> Ledger {
        let mut rows = Vec::new();
        for r in v["rows"].as_array().into_iter().flatten() {
            let fired = match &r["fired"] {
                Value::String(s) if s == "setup" => Firing::Setup,
                f if f.get("step").is_some() => {
                    Firing::Step(f["step"].as_u64().unwrap_or(0) as usize)
                }
                f => Firing::Unforced(f["unforced"].as_str().unwrap_or("").to_string()),
            };
            let Some(cmd) = r["command"].as_str() else {
                continue;
            };
            if let Some((_, mut row)) = row_of_line(&fired, cmd) {
                row.function = r["function"].as_str().unwrap_or("").to_string();
                rows.push(row);
            }
        }
        Ledger { rows }
    }
}

/// [`rows_at`] under a stated ancestry (`ancestor(step, arrival)`), for a
/// reader that holds the plan's ancestry rather than the plan.
pub fn rows_under<'a>(
    ledger: &'a Ledger,
    arrival: usize,
    ancestor: &(dyn Fn(usize, usize) -> bool + Sync),
) -> Vec<&'a Placed> {
    let holds = |f: &Firing| match f {
        Firing::Setup => true,
        Firing::Step(i) => *i < arrival && ancestor(*i, arrival),
        Firing::Unforced(_) => false,
    };
    let order = |f: &Firing| match f {
        Firing::Setup => 0usize,
        Firing::Step(i) => i + 1,
        Firing::Unforced(_) => usize::MAX,
    };
    let mut held: Vec<(usize, usize, &Placed)> = ledger
        .rows
        .iter()
        .enumerate()
        .filter(|(_, r)| holds(&r.fired))
        .map(|(i, r)| (order(&r.fired), i, r))
        .collect();
    held.sort_by_key(|(o, i, _)| (*o, *i));
    let mut out: Vec<&Placed> = Vec::new();
    for (_, _, r) in held {
        if let PlacedObject::Removed { tag, .. } = &r.object {
            out.retain(|x| {
                x.entity_record()
                    .is_none_or(|e| !e.tags.iter().any(|t| t == tag))
            });
            continue;
        }
        out.push(r);
    }
    out
}

/// **What a configuration holds of the ledger** (spec-0112 §4.3): every row
/// fired at setup or at a step that is a causal ancestor of `arrival`, applied
/// in firing order, a removal deleting every earlier body carrying its tag.
/// Unforced rows are never laid.
pub fn rows_at<'a>(
    plan: &crate::compiler::plan::Plan,
    ledger: &'a Ledger,
    arrival: usize,
) -> Vec<&'a Placed> {
    rows_under(ledger, arrival, &|i, a| plan.gate_fired_before(i, a))
}

// ------------------------------------------------------------- the ledger

/// The unseen-removal tag a story's removal hands a body to
/// (`compiler::emit`'s `UNSEEN_TAG`).
const UNSEEN_TAG: &str = "dw_unseen";

/// Split an `execute … run <command>` line into its prefix (`execute … run `)
/// and the command it runs; a bare command has an empty prefix.
fn split_run(line: &str) -> (&str, &str) {
    if line.starts_with("execute ")
        && let Some(i) = line.rfind(" run ")
    {
        let (p, c) = line.split_at(i + 5);
        return (p, c);
    }
    ("", line)
}

/// The tag a removal line removes the bodies of: `kill @e[tag=<t>]`, or the
/// unseen hand-off `execute as @e[tag=<t>] run data merge entity @s
/// {Tags:["dw_unseen"]…}` (the body leaves the world under it).
fn removal_tag(line: &str) -> Option<String> {
    if let Some(t) = line
        .strip_prefix("kill @e[tag=")
        .and_then(|r| r.strip_suffix(']'))
        .filter(|t| !t.contains(',') && !t.contains('['))
    {
        return Some(t.to_string());
    }
    let rest = line.strip_prefix("execute as @e[tag=")?;
    let (t, tail) = rest.split_once("] run data merge entity @s {Tags:[\"")?;
    (tail.starts_with(UNSEEN_TAG) && !t.contains(',')).then(|| t.to_string())
}

/// The row a placing line states, at `fired`, with the prefix the line runs
/// under. `None` for a line that places nothing.
fn row_of_line(fired: &Firing, line: &str) -> Option<(String, Placed)> {
    if let Some(tag) = removal_tag(line) {
        return Some((String::new(), Placed::removed(fired.clone(), &tag, line)));
    }
    let (prefix, cmd) = split_run(line);
    if !prefix.is_empty()
        && cmd.starts_with("kill ")
        && let Some(tag) = removal_tag(cmd)
    {
        return Some((
            prefix.to_string(),
            Placed::removed(fired.clone(), &tag, cmd),
        ));
    }
    let row = Placed::of_summon(fired.clone(), cmd)
        .or_else(|| Placed::of_block_line(fired.clone(), cmd))?;
    Some((prefix.to_string(), row))
}

/// **One exported path, as the ledger fires its functions along it**: the
/// critical path, or one branch's path (spec-0025) — its steps, the step each
/// objective is completed at, what it fires ([`crate::compiler::plan::firing_of`]'s
/// input) and its causal ancestry. A row's firing is a step of THIS path.
pub struct OnPath<'p> {
    pub steps: &'p [crate::compiler::plan::Step],
    pub obj_step: &'p BTreeMap<String, usize>,
    pub(crate) firing: &'p crate::compiler::plan::PathFiring,
    pub ancestors: &'p BTreeMap<usize, std::collections::BTreeSet<usize>>,
}

impl<'p> OnPath<'p> {
    /// The critical path, as the build's ledger fires it.
    pub fn critical(plan: &'p crate::compiler::plan::Plan) -> OnPath<'p> {
        OnPath {
            steps: &plan.critical_path,
            obj_step: &plan.objective_steps,
            firing: &plan.path_firing,
            ancestors: &plan.strict_ancestor_steps,
        }
    }
}

impl Ledger {
    /// **This ledger fired along `path`**: every distinct row of every function
    /// the ledger reads ([`firings_of`]), one row per firing of its function on
    /// that path, in the ledger's own order. On the critical path this is the
    /// ledger the build wrote; on a branch's path a beat the branch plays is a
    /// step of the branch, and one the critical path forces and the branch
    /// never plays is unforced. A row whose function no rule reads keeps the
    /// firing it was recorded with.
    pub fn on_path(&self, plan: &crate::compiler::plan::Plan, path: &OnPath<'_>) -> Ledger {
        let mut rows: Vec<Placed> = Vec::new();
        let mut seen: std::collections::BTreeSet<(String, String)> = Default::default();
        for r in &self.rows {
            let key = (r.function.clone(), r.command());
            match firings_of(plan, path, &r.function) {
                Some(firings) => {
                    if !seen.insert(key) {
                        continue;
                    }
                    for f in firings {
                        let mut x = r.clone();
                        x.fired = f;
                        rows.push(x);
                    }
                }
                None => rows.push(r.clone()),
            }
        }
        Ledger { rows }
    }
}

/// Which functions the ledger reads, and how each one fires: `setup_finish`,
/// a shortcut gate's `seal_arm_`, an area `interact`'s `area_obj_<id>`, a holder's `holder_<id>` and an `at-load` vehicle's `vehicle_seat_<v>` at setup; `activate_<obj>` at the step
/// its objective activates on; a
/// `complete_<obj>` at its objective's step and a `complete_q_<quest>` at its
/// last objective's; a `trig_<trigger>` at the trigger's own step, or at setup
/// where the trigger fires by itself as the world loads
/// ([`crate::compiler::condition::fires_at_load`]); a `trap_`
/// or `loop_` function unforced; and a beat's function —
/// `spawn_npc_<n>`, `despawn_npc_<n>`, `spawn_actor_<a>`, `despawn_actor_<a>`,
/// `asm_summon_<s>`, `asm_despawn_<s>`, and a `by-story` vehicle's
/// `vehicle_seat_<v>` — at every step an effect that runs it fires, unforced
/// where the effect is.
fn firings_of(
    plan: &crate::compiler::plan::Plan,
    path: &OnPath<'_>,
    name: &str,
) -> Option<Vec<Firing>> {
    use crate::compiler::plan::safe_local;
    if name == "setup_finish" {
        return Some(vec![Firing::Setup]);
    }
    if name == "tick" {
        // A boxed press's reconciliation pair (spec-0117 §3a): the box returns
        // while its press is not open, which no configuration is held to lay.
        return Some(vec![Firing::Unforced(
            "a press's click box the tick returns while the press is not open".to_string(),
        )]);
    }
    let objectives = || {
        plan.campaign
            .quests
            .content
            .quests
            .iter()
            .flat_map(|q| q.objectives.iter().map(move |o| (q, o)))
    };
    if let Some(safe) = name.strip_prefix("activate_o_") {
        let (_, o) = objectives().find(|(_, o)| safe_local(o.id().as_str()) == safe)?;
        return Some(vec![activation_on(path, o.id().as_str())]);
    }
    if let Some(safe) = name.strip_prefix("complete_o_") {
        // On a path that plays the objective it completes at its step, an
        // optional quest's included, as `plan::firing_of` dates its bundle.
        let (_, o) = objectives().find(|(_, o)| safe_local(o.id().as_str()) == safe)?;
        return Some(vec![match path.obj_step.get(o.id().as_str()) {
            Some(s) => Firing::Step(*s),
            _ => Firing::Unforced(format!(
                "the completion of `{}`, which the critical path does not force",
                o.id().as_str()
            )),
        }]);
    }
    if let Some(safe) = name.strip_prefix("complete_q_") {
        // A quest's completion fires at the step its last objective completes
        // on, when every objective of it is on the critical path.
        let q = plan
            .campaign
            .quests
            .content
            .quests
            .iter()
            .find(|q| safe_local(q.id.as_str()) == safe)?;
        let steps: Option<Vec<usize>> = q
            .objectives
            .iter()
            .map(|o| path.obj_step.get(o.id().as_str()).copied())
            .collect();
        return Some(vec![match steps.and_then(|s| s.into_iter().max()) {
            Some(s) => Firing::Step(s),
            _ => Firing::Unforced(format!(
                "the completion of `{}`, which the critical path does not force",
                q.id.as_str()
            )),
        }]);
    }
    if let Some(safe) = name.strip_prefix("trig_") {
        // An environment trigger's effects fire at the step the trigger is,
        // when the critical path carries it; a trigger no step is fires when a
        // player happens to.
        let t = plan
            .campaign
            .quests
            .content
            .triggers
            .iter()
            .find(|t| safe_local(t.id.as_str()) == safe)?;
        let step = path
            .steps
            .iter()
            .position(|st| crate::compiler::view::beat::step_id(st) == Some(t.id.as_str()));
        if crate::compiler::condition::fires_at_load(plan.campaign, t) {
            return Some(vec![Firing::Setup]);
        }
        return Some(vec![match step {
            Some(s) => Firing::Step(s),
            None => Firing::Unforced(format!(
                "trigger `{}`, which the critical path does not carry",
                t.id.as_str()
            )),
        }]);
    }
    if let Some(safe) = name.strip_prefix("seal_arm_") {
        // A sealed gate's own answer box (spec-0117 §3a): a shortcut gate's,
        // and a served gate's sealed from load, is armed at world init
        // (`setup_finish`, `emit::shortcut`, `emit::press::load_seal_setup`);
        // a `close-gate` target's when a beat seals it, which no
        // configuration is held to lay.
        if plan
            .shortcuts
            .iter()
            .any(|s| safe_local(&s.gate_anchor) == safe)
            || crate::compiler::pressable::load_sealed_served_gates(plan)
                .iter()
                .any(|g| safe_local(g) == safe)
        {
            return Some(vec![Firing::Setup]);
        }
        return Some(vec![Firing::Unforced(format!(
            "the answer box of gate `{safe}`, armed when a beat seals it"
        ))]);
    }
    if name.starts_with("area_obj_") {
        // An area `interact`'s tiles (`emit::press::area_fns`): its box stands
        // in every state, so it is summoned once at world init, its one call
        // site `setup_finish` (`emit::press::press_setup`).
        return Some(vec![Firing::Setup]);
    }
    if name.starts_with("holder_") {
        // An item holder's body (spec-0111 §4.1): summoned at world init, its
        // one call site `setup_finish` (`emit::holders::holder_setup`). Its
        // `item replace entity` fills place nothing the ledger records.
        return Some(vec![Firing::Setup]);
    }
    if let Some(safe) = name.strip_prefix("vehicle_seat_") {
        // A vehicle's body (spec-0135 §2). Seated `at-load`, it is seated at
        // world init by `setup_finish` (`emit::vehicle::vehicle_setup`); a
        // `seat-vehicle` beat and the re-seat run the same function and put
        // the same body on the same mark, so every frame's world holds it from
        // setup. Seated `by-story`, nothing seats it at load: it stands from
        // the step a `seat-vehicle` naming it fires, as a beat's body does.
        let at_load = plan
            .vehicles
            .iter()
            .find(|v| v.safe == safe)
            .is_none_or(|v| v.seated == delvewright_dsl::VehicleSeated::AtLoad);
        if at_load {
            return Some(vec![Firing::Setup]);
        }
    }
    if name.starts_with("shortcut_open_") {
        return Some(vec![Firing::Unforced(
            "a shortcut's opening, which fires only if the party opens it from its far side"
                .to_string(),
        )]);
    }
    if name.starts_with("trap_") {
        return Some(vec![Firing::Unforced(
            "a trap's state or payload, which fires when a player springs it".to_string(),
        )]);
    }
    if name.starts_with("loop_") {
        return Some(vec![Firing::Unforced(
            "a loop's crossing, which fires as the party crosses it".to_string(),
        )]);
    }
    let beats = [
        ("spawn_npc_", "spawn-npc"),
        ("despawn_npc_", "despawn-npc"),
        ("spawn_actor_", "spawn-actor"),
        ("despawn_actor_", "despawn-actor"),
        ("asm_summon_", "spawn-assembly"),
        ("asm_despawn_", "despawn-assembly"),
        ("vehicle_seat_", "seat-vehicle"),
    ];
    let (prefix, verb) = beats.iter().find(|(p, _)| name.starts_with(p))?;
    let safe = &name[prefix.len()..];
    // spec-0135 §13: a body of a vehicle of several is seated by the
    // vehicle's own `seat-vehicle`.
    let group;
    let safe = match plan
        .vehicles
        .iter()
        .find(|v| *verb == "seat-vehicle" && v.safe == safe)
    {
        Some(v) => {
            group = v.group_safe();
            group.as_str()
        }
        None => safe,
    };
    let mut out: Vec<Firing> = Vec::new();
    crate::compiler::plan::for_each_gate_effect(plan.campaign, &mut |site, e| {
        use delvewright_dsl::Verb;
        let target = match (&e.verb, *verb) {
            (Verb::SpawnNpc { npc, .. }, "spawn-npc") => npc.as_str(),
            (Verb::DespawnNpc { npc, .. }, "despawn-npc") => npc.as_str(),
            (Verb::SpawnActor { actor }, "spawn-actor") => actor.as_str(),
            (Verb::DespawnActor { actor, .. }, "despawn-actor") => actor.as_str(),
            (Verb::SpawnAssembly { assembly }, "spawn-assembly") => assembly.as_str(),
            (Verb::DespawnAssembly { assembly }, "despawn-assembly") => assembly.as_str(),
            (Verb::SeatVehicle { vehicle }, "seat-vehicle") => vehicle.as_str(),
            _ => return,
        };
        if safe_local(target) != safe {
            return;
        }
        let (step, forced) = crate::compiler::plan::firing_of(site, path.firing);
        let f = if path.firing.at_load.contains(&site.path) {
            Firing::Setup
        } else if forced {
            Firing::Step(step)
        } else {
            Firing::Unforced(format!("the `{verb}` at `{}`", site.path))
        };
        if !out.contains(&f) {
            out.push(f);
        }
    });
    if out.is_empty() {
        out.push(Firing::Unforced(format!(
            "a `{verb}` no quest effect fires (a dialogue option's)"
        )));
    }
    Some(out)
}

/// The step an objective's activation fires at: the latest critical step its
/// own step causally follows; when it follows none, its quest is a
/// campaign-start quest, which the party's first class pick arms
/// (`emit::class`'s `class_apply_`), so it fires at the `select-class` step —
/// never at world load, where the pinned server's save holds no such body.
pub fn activation_firing(plan: &crate::compiler::plan::Plan, objective: &str) -> Firing {
    activation_on(&OnPath::critical(plan), objective)
}

/// [`activation_firing`] on `path`.
fn activation_on(path: &OnPath<'_>, objective: &str) -> Firing {
    let Some(s) = path.obj_step.get(objective) else {
        return Firing::Unforced(format!(
            "the activation of `{objective}`, which the critical path never reaches"
        ));
    };
    match path
        .ancestors
        .get(s)
        .and_then(|a| a.iter().copied().filter(|a| a < s).max())
    {
        Some(a) => Firing::Step(a),
        None => path
            .steps
            .iter()
            .position(|st| matches!(st, crate::compiler::plan::Step::SelectClass { .. }))
            .map_or(Firing::Setup, Firing::Step),
    }
}

/// **The ledger of a build's functions** (spec-0112 §4): every placing line of
/// the functions [`firings_of`] reads becomes a row at each firing of its
/// function, and the line is written back from the row ([`Placed::command`]),
/// so a line and its row cannot disagree. Returns the ledger and how many
/// placing lines it read.
pub fn ledger_of_functions(
    plan: &crate::compiler::plan::Plan,
    functions: &mut [(String, String)],
) -> (Ledger, usize) {
    let mut ledger = Ledger::default();
    let mut lines_read = 0usize;
    for (name, body) in functions.iter_mut() {
        let Some(firings) = firings_of(plan, &OnPath::critical(plan), name) else {
            continue;
        };
        let mut out: Vec<String> = Vec::new();
        for line in body.lines() {
            match row_of_line(&firings[0], line) {
                Some((prefix, row)) => {
                    lines_read += 1;
                    out.push(format!("{prefix}{}", row.command()));
                    for f in &firings {
                        let mut r = row.clone();
                        r.fired = f.clone();
                        r.function = name.clone();
                        ledger.rows.push(r);
                    }
                }
                None => out.push(line.to_string()),
            }
        }
        let mut rewritten = out.join("\n");
        if body.ends_with('\n') {
            rewritten.push('\n');
        }
        *body = rewritten;
    }
    (ledger, lines_read)
}

// ------------------------------------------------------------------- SNBT

/// Parse an SNBT value — the text a command's compound carries — into a tag.
/// Compounds keep their written key order. `Err` names where the text stops
/// being SNBT.
pub fn parse_snbt(text: &str) -> Result<Nbt, String> {
    let mut p = Parser {
        s: text.as_bytes(),
        i: 0,
    };
    p.ws();
    let v = p.value()?;
    p.ws();
    if p.i != p.s.len() {
        return Err(format!("trailing text at byte {}", p.i));
    }
    Ok(v)
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn ws(&mut self) {
        while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }

    fn expect(&mut self, c: u8) -> Result<(), String> {
        self.ws();
        if self.peek() == Some(c) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("expected `{}` at byte {}", c as char, self.i))
        }
    }

    fn value(&mut self) -> Result<Nbt, String> {
        self.ws();
        match self.peek() {
            Some(b'{') => self.compound(),
            Some(b'[') => self.list(),
            Some(b'"') | Some(b'\'') => Ok(Nbt::Str(self.quoted()?)),
            Some(_) => self.scalar(),
            None => Err("unexpected end".to_string()),
        }
    }

    fn compound(&mut self) -> Result<Nbt, String> {
        self.expect(b'{')?;
        let mut entries = Vec::new();
        self.ws();
        if self.peek() == Some(b'}') {
            self.i += 1;
            return Ok(Nbt::Compound(entries));
        }
        loop {
            self.ws();
            let key = match self.peek() {
                Some(b'"') | Some(b'\'') => self.quoted()?,
                _ => self.bare_key(),
            };
            if key.is_empty() {
                return Err(format!("a key at byte {}", self.i));
            }
            self.expect(b':')?;
            let v = self.value()?;
            entries.push((key, v));
            self.ws();
            match self.peek() {
                Some(b',') => self.i += 1,
                Some(b'}') => {
                    self.i += 1;
                    return Ok(Nbt::Compound(entries));
                }
                _ => return Err(format!("`,` or `}}` at byte {}", self.i)),
            }
        }
    }

    fn list(&mut self) -> Result<Nbt, String> {
        self.expect(b'[')?;
        self.ws();
        // A typed array: `[B;…]`, `[I;…]`, `[L;…]`.
        if let (Some(t), Some(b';')) = (self.peek(), self.s.get(self.i + 1).copied())
            && matches!(t, b'B' | b'I' | b'L')
        {
            self.i += 2;
            let mut items = Vec::new();
            loop {
                self.ws();
                if self.peek() == Some(b']') {
                    self.i += 1;
                    break;
                }
                items.push(self.scalar()?);
                self.ws();
                if self.peek() == Some(b',') {
                    self.i += 1;
                }
            }
            let int = |n: &Nbt| match n {
                Nbt::Byte(v) => i64::from(*v),
                Nbt::Short(v) => i64::from(*v),
                Nbt::Int(v) => i64::from(*v),
                Nbt::Long(v) => *v,
                _ => 0,
            };
            return Ok(match t {
                b'B' => Nbt::ByteArray(items.iter().map(|n| int(n) as i8).collect()),
                b'I' => Nbt::IntArray(items.iter().map(|n| int(n) as i32).collect()),
                _ => Nbt::LongArray(items.iter().map(int).collect()),
            });
        }
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.i += 1;
            return Ok(Nbt::List(items));
        }
        loop {
            items.push(self.value()?);
            self.ws();
            match self.peek() {
                Some(b',') => self.i += 1,
                Some(b']') => {
                    self.i += 1;
                    return Ok(Nbt::List(items));
                }
                _ => return Err(format!("`,` or `]` at byte {}", self.i)),
            }
        }
    }

    fn quoted(&mut self) -> Result<String, String> {
        let q = self.s[self.i];
        self.i += 1;
        let mut out = Vec::new();
        while let Some(c) = self.peek() {
            self.i += 1;
            if c == b'\\' {
                let Some(n) = self.peek() else {
                    return Err("an escape at the end".to_string());
                };
                self.i += 1;
                match n {
                    b'n' => out.push(b'\n'),
                    b't' => out.push(b'\t'),
                    other => out.push(other),
                }
            } else if c == q {
                return String::from_utf8(out).map_err(|e| e.to_string());
            } else {
                out.push(c);
            }
        }
        Err("an unterminated string".to_string())
    }

    /// An unquoted compound key: the bare characters but `:`, which ends it.
    fn bare_key(&mut self) -> String {
        let start = self.i;
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.' | b'+') {
                self.i += 1;
            } else {
                break;
            }
        }
        String::from_utf8_lossy(&self.s[start..self.i]).to_string()
    }

    fn bare(&mut self) -> String {
        let start = self.i;
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.' | b'+' | b':') {
                self.i += 1;
            } else {
                break;
            }
        }
        String::from_utf8_lossy(&self.s[start..self.i]).to_string()
    }

    fn scalar(&mut self) -> Result<Nbt, String> {
        self.ws();
        let word = self.bare();
        if word.is_empty() {
            return Err(format!("a value at byte {}", self.i));
        }
        match word.as_str() {
            "true" => return Ok(Nbt::Byte(1)),
            "false" => return Ok(Nbt::Byte(0)),
            _ => {}
        }
        let (num, suffix) = match word.as_bytes().last() {
            Some(c) if c.is_ascii_alphabetic() => (&word[..word.len() - 1], Some(*c)),
            _ => (word.as_str(), None),
        };
        let parsed = match suffix.map(|c| c.to_ascii_lowercase()) {
            Some(b'b') => num.parse::<i8>().ok().map(Nbt::Byte),
            Some(b's') => num.parse::<i16>().ok().map(Nbt::Short),
            Some(b'l') => num.parse::<i64>().ok().map(Nbt::Long),
            Some(b'f') => num.parse::<f32>().ok().map(Nbt::Float),
            Some(b'd') => num.parse::<f64>().ok().map(Nbt::Double),
            None if !num.contains('.') && !num.contains('e') => {
                num.parse::<i32>().ok().map(Nbt::Int)
            }
            None => num.parse::<f64>().ok().map(Nbt::Double),
            _ => None,
        };
        // A bare word that is no number is a string, as the game reads one.
        Ok(parsed.unwrap_or(Nbt::Str(word)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A summoned frame and stand are written as the pinned server's save of
    /// the gallery holds them: the frame on its face, turned by its facing;
    /// the stand with no `Marker:0b`.
    #[test]
    fn a_holder_body_is_written_as_the_server_holds_it() {
        let frame = Placed::of_summon(
            Firing::Setup,
            "summon minecraft:glow_item_frame 17.5 68.5 29.5 {Facing:2b,Pos:[17.5d,68.5d,29.5d],block_pos:[I;17,68,29],Fixed:0b}",
        )
        .unwrap()
        .entity_record()
        .unwrap();
        assert_eq!(frame.pos, [17.5, 68.5, 29.96875]);
        assert_eq!(frame.yaw, 180.0);
        let south = Placed::of_summon(
            Firing::Setup,
            "summon minecraft:item_frame 10.5 68.5 1.5 {Facing:3b,block_pos:[I;10,68,1]}",
        )
        .unwrap()
        .entity_record()
        .unwrap();
        assert_eq!(south.pos, [10.5, 68.5, 1.03125]);
        assert_eq!(south.yaw, 0.0);
        let stand = Placed::of_summon(
            Firing::Setup,
            "summon minecraft:armor_stand 18.5 67 28.5 {Rotation:[180f,0.0f],Marker:0b,ShowArms:1b,Pose:{Head:[0f,0f,0f],RightArm:[-15f,0f,10f],LeftArm:[-30f,0f,-10f]}}",
        )
        .unwrap()
        .entity_record()
        .unwrap();
        assert_eq!(stand.nbt.get("Marker"), None);
        assert_eq!(
            stand.nbt.get("Pose"),
            Some(&Nbt::Compound(vec![(
                "LeftArm".to_string(),
                Nbt::List(vec![Nbt::Float(-30.0), Nbt::Float(0.0), Nbt::Float(-10.0)])
            )])),
            "the default parts leave, a posed arm stays"
        );
        assert_eq!(stand.nbt.get("ShowArms"), Some(&Nbt::Byte(1)));
    }

    #[test]
    fn snbt_reads_what_a_summon_carries() {
        let v = parse_snbt(
            r#"{profile:{texture:"delvewright:npc/a",model:"wide"},immovable:1b,pose:"standing",Rotation:[90f,0f],description:{text:"Keeper"},Tags:["dw_npc","dw_npc_keeper"],Pos:[1.5d,2.0d,3.5d],arr:[I;1,2,3],x:-4,y:1.25,z:'it\'s'}"#,
        )
        .unwrap();
        assert_eq!(v.get("immovable"), Some(&Nbt::Byte(1)));
        assert_eq!(
            v.get("Rotation"),
            Some(&Nbt::List(vec![Nbt::Float(90.0), Nbt::Float(0.0)]))
        );
        assert_eq!(v.get("arr"), Some(&Nbt::IntArray(vec![1, 2, 3])));
        assert_eq!(v.get("x"), Some(&Nbt::Int(-4)));
        assert_eq!(v.get("y"), Some(&Nbt::Double(1.25)));
        assert_eq!(v.get("z"), Some(&Nbt::Str("it's".into())));
        assert_eq!(
            v.get("description").and_then(|d| d.get("text")),
            Some(&Nbt::Str("Keeper".into()))
        );
    }

    #[test]
    fn a_row_writes_the_line_it_was_read_from() {
        for line in [
            "summon minecraft:interaction 5.5 65 4.5 {width:1.0f,height:2.0f,response:1b,Tags:[\"dw_borne\",\"dw_npc_keeper\"]}",
            "setblock 3 64 9 minecraft:lever[face=wall,facing=north]",
            "item replace block 1 65 2 container.0 with minecraft:emerald 3",
        ] {
            let row = Placed::of_summon(Firing::Setup, line)
                .or_else(|| Placed::of_block_line(Firing::Setup, line))
                .unwrap();
            assert_eq!(row.command(), line);
        }
        let row = Placed::of_summon(
            Firing::Setup,
            "summon minecraft:mannequin 5.5 65 4.5 {Rotation:[180f,0f],Tags:[\"dw_npc\",\"dw_npc_k\"]}",
        )
        .unwrap();
        let e = row.entity_record().unwrap();
        assert_eq!(e.pos, [5.5, 65.0, 4.5]);
        assert_eq!(e.yaw, 180.0);
        assert_eq!(e.tags, ["dw_npc", "dw_npc_k"]);
    }
}
