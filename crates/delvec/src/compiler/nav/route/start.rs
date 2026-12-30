//! **Where a walked leg starts from** ([`LegStart`]): the cell the body came to
//! stand in, or, where a write has since flooded that cell, built over it or
//! taken its floor, the places the body comes to from there.
//!
//! A leg is proven in the world as it stands when the party walks it; the body
//! stands where it arrived, which may be before the writes that made that
//! world. Every reader that starts a leg from such a cell asks this one
//! question ([`LegStart::of`]).

use crate::compiler::nav::route::VisitedPos;
use crate::compiler::nav::route::region::RegionState;
use crate::compiler::nav::world::World;
use crate::compiler::nav::world::body::Footprint;
use crate::compiler::plan::RegionEvents;
use std::collections::BTreeSet;

/// The four sides of a cell.
const SIDES: [[i32; 2]; 4] = [[-1, 0], [1, 0], [0, -1], [0, 1]];

/// What a write did to the cell a body stands in before it sets off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::compiler::nav) enum Change {
    /// Water a body swims in stands in the cell.
    Flooded,
    /// Nothing stands under the cell any more.
    Dropped,
    /// A block stands in the cell, or at the body's head.
    BuiltOver,
}

/// Where a walked leg starts from.
#[derive(Debug, Clone)]
pub(in crate::compiler::nav) struct LegStart {
    /// The ways the body comes to a place it can set off from, each the cells
    /// it passes and that place last, in the order they are tried. Empty when
    /// the body stands nowhere.
    ways: Vec<Vec<[i32; 3]>>,
    /// The cell the body stood in and what a write did to it since, when one
    /// did.
    changed: Option<([i32; 3], Change)>,
    /// The cell the body stood in, where a write that may or may not have been
    /// made reaches it and the start is judged as one nothing changed.
    doubt: Option<[i32; 3]>,
}

impl LegStart {
    /// **Where the body that stands at `from` sets off from on its leg to step
    /// `to_step`**, `leg` being the world that leg is walked in
    /// ([`World::walked_leg_region_state`]) and `world` the one it is laid
    /// over.
    ///
    /// The body stands where it arrived: `from` snapped in the world as the
    /// path holds it at `from`'s own step. Where that cell still stands a body
    /// in `leg`, or no write the leg credits has moved its blocks, the start is
    /// `from` snapped in `leg` ([`World::snap_endpoint`] with `off_cell`).
    /// Otherwise it is what the write leaves the body
    /// ([`World::displaced`]). A leg inside one step has nothing between its
    /// ends.
    pub(in crate::compiler::nav) fn of(
        world: &World,
        leg: &World,
        region_events: &RegionEvents,
        ancestor: &(dyn Fn(usize, usize) -> bool + Sync),
        from: &VisitedPos,
        to_step: usize,
        off_cell: bool,
    ) -> LegStart {
        let as_it_stands = || LegStart {
            ways: leg
                .snap_endpoint(from.pos, off_cell)
                .map(|c| vec![c])
                .into_iter()
                .collect(),
            changed: None,
            doubt: None,
        };
        if from.src_step >= to_step {
            return as_it_stands();
        }
        let now = world.walked_leg_region_state(region_events, ancestor, from.src_step, to_step);
        let Some(stood) = arrived_at(world, region_events, ancestor, from, &now) else {
            return as_it_stands();
        };
        if leg.walk_stands(stood) {
            return as_it_stands();
        }
        let Some((change, ways)) = leg.displaced(stood, &now) else {
            return LegStart {
                doubt: (leg.doubtful(stood, &now) && !now.flood_lava.contains(&stood))
                    .then_some(stood),
                ..as_it_stands()
            };
        };
        LegStart {
            ways,
            changed: Some((stood, change)),
            doubt: None,
        }
    }

    /// The place the leg is named as starting from: the first the body comes to.
    pub(in crate::compiler::nav) fn floor(&self) -> Option<[i32; 3]> {
        self.ways.first().and_then(|w| w.last()).copied()
    }

    /// The cell the body stood in, where a write has changed it since.
    pub(in crate::compiler::nav) fn stood(&self) -> Option<[i32; 3]> {
        self.changed.map(|(c, _)| c)
    }

    /// Whether the body stood in a cell a write that may or may not have been
    /// made reaches, so that nothing says where it stands now.
    pub(in crate::compiler::nav) fn in_doubt(&self) -> bool {
        self.doubt.is_some()
    }

    /// **The route to `goal` in `w`** from the first place that has one: the
    /// route leg's own walk ([`World::find_route`]). It starts at that place and
    /// holds none of the cells the body passes to it: a body rises, falls or is
    /// moved there with nobody steering it, so a leg exported from it is one the
    /// bot walks from wherever the wait has left it.
    pub(in crate::compiler::nav) fn route(
        &self,
        w: &World,
        goal: [i32; 3],
    ) -> Option<Vec<[i32; 3]>> {
        self.ways.iter().find_map(|way| {
            let start = *way.last()?;
            if self.changed.is_some() {
                w.find_route_afloat(start, goal)
            } else {
                w.find_route(start, goal)
            }
        })
    }

    /// **The walk to `goal` that enters no cell `avoid` names**
    /// ([`World::find_path_avoiding`]), swimming where the body starts in a
    /// place the world has changed: a way that passes such a cell is no walk
    /// round them.
    pub(in crate::compiler::nav) fn walk_avoiding(
        &self,
        w: &World,
        goal: [i32; 3],
        avoid: &dyn Fn([i32; 3]) -> bool,
    ) -> Option<Vec<[i32; 3]>> {
        self.ways.iter().find_map(|way| {
            let (&start, lead) = way.split_last()?;
            if self.changed.is_none() {
                return w.find_path_avoiding(start, goal, &Footprint::player(), avoid);
            }
            if lead.iter().any(|c| avoid(*c)) {
                return None;
            }
            w.swim_path_avoiding(start, goal, avoid)
        })
    }

    /// **Every cell the leg's walk stands in** from here: the walk region of
    /// `from` as [`World::walk_region`] takes it, or, where the world has
    /// changed under the body, every cell the route leg's walk and swim reach
    /// from the places it comes to.
    pub(in crate::compiler::nav) fn region(&self, w: &World, from: [i32; 3]) -> BTreeSet<[i32; 3]> {
        if self.changed.is_none() {
            return w.walk_region(&[from]);
        }
        w.swim_region(self.ways.iter().filter_map(|way| way.last().copied()))
    }

    /// What a refusal of this leg says of its start; empty where no write has
    /// changed it, and where one that may have still leaves the body a floor.
    pub(in crate::compiler::nav) fn words(&self) -> String {
        let Some((c, change)) = self.changed else {
            return match self.doubt {
                Some(c) if self.ways.is_empty() => format!(
                    " The party stands at {c:?} when it sets off on this leg, and a write since \
                     it came there may have reached that cell or may not have, so no proof starts \
                     the body from it: a line that may keep what a cell held (`keep`, `replace \
                     <filter>`), one behind a guard, one the party may skip, or a frame. Write \
                     it as a line that is certain — a bare `fill` or `setblock` of the cells it \
                     is to change, run by a completion on the path — and the leg starts where \
                     that leaves the body. `validation/world-writes.json` says of every line \
                     whether it is certain, and why not."
                ),
                _ => String::new(),
            };
        };
        let (what, then) = match change {
            Change::Flooded => (
                "put it under water",
                "the proof starts the body afloat there, up to the surface and on to any shore it \
                 can swim to",
            ),
            Change::Dropped => (
                "taken its floor",
                "the proof starts the body where it falls to: the first floor or water straight \
                 under it, within the fall it survives",
            ),
            Change::BuiltOver => (
                "built over it",
                "the proof starts the body where it gets out to: an open cell beside it, or the \
                 top of a block one high",
            ),
        };
        let nowhere = if self.ways.is_empty() {
            ", and there is no such place"
        } else {
            ""
        };
        format!(
            " The party stands at {c:?} when it sets off on this leg, and a write since it came \
             there has {what}: {then}{nowhere}."
        )
    }
}

/// The cell a body that arrived at `from` stands in: `from` snapped in the
/// world as the path holds it at `from`'s step. `None` when it stood nowhere,
/// or when the leg's state `now` holds the ground just as it was then.
fn arrived_at(
    world: &World,
    region_events: &RegionEvents,
    ancestor: &(dyn Fn(usize, usize) -> bool + Sync),
    from: &VisitedPos,
    now: &RegionState,
) -> Option<[i32; 3]> {
    let then = world.arrival_region_state(region_events, ancestor, from.src_step);
    if then.same_ground(now) {
        return None;
    }
    snapped_in(world, &then, from)
}

/// **The cell the body stands in when it sets off from `from`**, for a caller
/// that carries the body itself rather than a visited position: where it
/// arrived, in the world as the path held it then.
pub(in crate::compiler::nav) fn stands_since(
    world: &World,
    region_events: &RegionEvents,
    ancestor: &(dyn Fn(usize, usize) -> bool + Sync),
    from: &VisitedPos,
) -> Option<[i32; 3]> {
    let then = world.arrival_region_state(region_events, ancestor, from.src_step);
    snapped_in(world, &then, from)
}

/// `from` snapped in `world` as the state `then` leaves it.
fn snapped_in(world: &World, then: &RegionState, from: &VisitedPos) -> Option<[i32; 3]> {
    if then.is_empty() {
        return world.snap_endpoint(from.pos, from.talk_to);
    }
    world
        .with_region_state(then)
        .snap_endpoint(from.pos, from.talk_to)
}

impl World {
    /// **What a write leaves a body that stood in `c`**, where `c` no longer
    /// stands one: what the write did, and the ways the body comes to a place
    /// it sets off from. `None` where no block round `c` is what moved it — an
    /// armed volume, a declared piece of furniture — and where the write may
    /// not have been made, or its fluid is one no body swims: those are judged
    /// as a start nothing changed.
    ///
    /// - Flooded: the body rises to the surface over it, where it can.
    /// - Its floor gone: it drops straight down, as a body stepping into that
    ///   column does.
    /// - Built over: the client moves a body out of a block it stands in
    ///   toward an open side, and a body whose head is free jumps onto a block
    ///   one high (`docs/reference/body-movement.md`). Every side and the top
    ///   are tried, for which of them it takes is the player's.
    fn displaced(&self, c: [i32; 3], now: &RegionState) -> Option<(Change, Vec<Vec<[i32; 3]>>)> {
        if self.swims_in(c) {
            return Some((Change::Flooded, vec![self.risen(c)]));
        }
        if self.doubtful(c, now) {
            return None;
        }
        if self.without_exclusions().without_keep_out().walk_stands(c) {
            return None;
        }
        let fits = |x: [i32; 3]| {
            [x, [x[0], x[1] + 1, x[2]]]
                .into_iter()
                .all(|y| self.is_clear(y) || self.is_water(y))
        };
        if fits(c) {
            let ways = self.dropped(c).into_iter().collect();
            return Some((Change::Dropped, ways));
        }
        let top = [c[0], c[1] + 1, c[2]];
        let ways = SIDES
            .into_iter()
            .map(|[dx, dz]| [c[0] + dx, c[1], c[2] + dz])
            .filter(|n| fits(*n))
            .filter_map(|n| {
                if self.swims_in(n) {
                    Some(self.risen(n))
                } else {
                    self.dropped(n)
                }
            })
            .chain(self.walk_stands(top).then(|| vec![top]))
            .collect();
        Some((Change::BuiltOver, ways))
    }

    /// Whether a write that may not have been made, or a fluid no body swims,
    /// reaches the floor, the cell or the head of a body in `c`.
    fn doubtful(&self, c: [i32; 3], now: &RegionState) -> bool {
        [[c[0], c[1] - 1, c[2]], c, [c[0], c[1] + 1, c[2]]]
            .iter()
            .any(|x| {
                now.unforced.contains(x)
                    || now.held.contains(x)
                    || now.framed.contains(x)
                    || (now.flooded.contains(x) && !self.is_water(*x))
            })
    }

    /// The water a body in `c` rises through: `c` up to the surface over it, or
    /// `c` alone where the water has none.
    fn risen(&self, c: [i32; 3]) -> Vec<[i32; 3]> {
        match self.surface_over(c) {
            Some(top) => (c[1]..=top[1]).map(|y| [c[0], y, c[2]]).collect(),
            None => vec![c],
        }
    }

    /// Where a body in `c` with nothing under it comes down
    /// ([`World::settle_fp`]); `c` itself where it stands.
    fn dropped(&self, c: [i32; 3]) -> Option<Vec<[i32; 3]>> {
        let from = i64::from(c[1]) * delvewright_dsl::metrics::FULL_16;
        self.settle_fp(c[0], c[2], c[1], from, &Footprint::player())
            .map(|n| vec![n])
    }
}

#[cfg(test)]
mod tests;
