//! **What water is left once a campaign's writes have cleared cells of it**:
//! the pinned game's own rule (`FlowingFluid`), read over one region state.
//!
//! A clear takes away what its cells held, a water source among it. What the
//! cell holds afterwards is what the game lets back in: every source still
//! standing beside or over the cleared cells — a source cell no write cleared,
//! a waterlogged block, water another write laid, the ambient sea — flows into
//! them, and two of them beside a supported cell make it a source again. That
//! is the one flow model's answer ([`crate::compiler::assembled::flood`]'s two
//! phases), asked of the cells the clear reaches and seeded by the sources
//! round them. A cleared cell it does not reach is dry, and so is a flowing
//! cell whose source went.
//!
//! The question is asked twice. **At its wettest**: with every wall a frame, an
//! unforced write or an opening no proof leans on may take away read as gone,
//! and every fluid that may be laid read as laid. A cell dry there is dry
//! whatever the campaign does, and only such a cell is taken out of the water.
//! **As the forced writes leave it**: a cell wet there is water a body swims; a
//! cell wet only in the first reading may be either, so it is no floor and no
//! water to swim.
//!
//! A clear written with no neighbour update (`strict`) is a third case: the
//! source beside it does not flow in, and a flow whose source it took does not
//! drain, until something else updates the cell. Round such a clear every cell
//! the two readings do not both leave as it stands may be either.

use crate::compiler::assembled::flow;
use crate::compiler::cellset::CellSet;
use crate::compiler::nav::route::region::RegionState;
use crate::compiler::nav::world::World;
use std::collections::BTreeSet;

type Cell = [i32; 3];

/// **What the flow rule reads of a world beside its collision classes**: which
/// flooded cells are no source, and which blocks hold a source or stop a fluid
/// without the classes saying so. Empty on a world built from bare cell sets,
/// whose every flooded cell is then a source.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Standing {
    /// Flooded cells that are no source: water that only flows there.
    pub flowing: CellSet,
    /// Cells whose block stops a fluid and holds a source of its own
    /// (`waterlogged=true`).
    pub logged: CellSet,
    /// Cells whose block stops a fluid and no body: a gate standing open, a
    /// ladder.
    pub stops: CellSet,
    /// Cells of the ambient sea a clear emptied: what holds in them now is
    /// what `flooded` says, never the world generator's layers.
    pub drained: CellSet,
}

/// What the water of one region state is ([`World::settled_water`]).
#[derive(Debug, Default)]
pub(in crate::compiler::nav) struct Settled {
    /// Cells a clear or a source's going leaves dry for certain.
    pub(in crate::compiler::nav) dry: BTreeSet<Cell>,
    /// Cells the forced writes leave wet, and those of them that only flow.
    wet: BTreeSet<Cell>,
    flowing: BTreeSet<Cell>,
    /// Cells that may be wet and may be dry.
    unsure: BTreeSet<Cell>,
    /// Whether some source that flows here is lava: water let in beside it is
    /// then read as lava too, which no body comes out of.
    molten: bool,
    /// The cells the clear decides that the ambient sea held.
    drained: BTreeSet<Cell>,
}

fn faces(c: Cell) -> [Cell; 6] {
    [
        [c[0] - 1, c[1], c[2]],
        [c[0] + 1, c[1], c[2]],
        [c[0], c[1], c[2] - 1],
        [c[0], c[1], c[2] + 1],
        [c[0], c[1] + 1, c[2]],
        [c[0], c[1] - 1, c[2]],
    ]
}

impl World {
    /// Whether the block at `c` stops a fluid as this world stands.
    fn stops_fluid(&self, c: Cell) -> bool {
        self.solid.contains(&c)
            || self.tall.contains(&c)
            || self.use_gates.contains(&c)
            || self.standing.stops.contains(&c)
    }

    /// Whether `c` holds a fluid source as this world stands.
    fn is_source(&self, c: Cell) -> bool {
        (self.flooded.contains(&c) && !self.standing.flowing.contains(&c))
            || self.standing.logged.contains(&c)
    }

    /// **The water of this world under `st`**, or `None` where `st` clears no
    /// cell that holds any.
    pub(in crate::compiler::nav) fn settled_water(&self, st: &RegionState) -> Option<Settled> {
        // A cell another proof holds shut, and one only a write no proof leans
        // on would open, keep the water they have.
        let cleared = |c: &Cell| {
            st.cleared.contains(c) && !st.may_drain.contains(c) && !self.pinned.contains(c)
        };
        let drained = |c: &Cell| {
            self.flooded.contains(c)
                || self.standing.logged.contains(c)
                || st.undone.contains(c)
                || self.ambient_water(*c)
        };
        if !st.cleared.iter().any(|c| cleared(c) && drained(c)) {
            return None;
        }
        let laid = |c: &Cell| st.flooded.contains(c) || st.logged.contains(c);
        let kept = |c: &Cell| {
            !cleared(c) && (st.logged.contains(c) || !st.solid.contains(c)) && self.is_source(*c)
        };
        // The generator's water is a block like any other: a cell of the sea
        // cleared, or laid over, is no longer a source of it.
        let ambient = |c: &Cell| self.ambient_water(*c) && !cleared(c) && !st.solid.contains(c);
        let walled = |c: &Cell| {
            !st.flooded.contains(c)
                && (st.solid.contains(c) || (!cleared(c) && self.stops_fluid(*c)))
        };
        // At its wettest.
        let may_hold = |c: &Cell| laid(c) || st.framed_fluid.contains(c) || kept(c) || ambient(c);
        let may_stop = |c: &Cell| {
            walled(c)
                && !st.may_drain.contains(c)
                && !st.may_open.contains(c)
                && (!st.framed.contains(c) || st.flow_framed.contains(c))
        };
        // As the forced writes leave it.
        let holds = |c: &Cell| {
            (st.flooded.contains(c) && !st.flood_unswum.contains(c))
                || (st.logged.contains(c) && !st.unforced.contains(c))
                || kept(c)
                || ambient(c)
        };

        // The cells whose water the clear decides: the cleared ones, and every
        // cell joined to them that was wet, may be flowed into or holds a wall
        // that may go, up to the sources that stay.
        let mut asked: BTreeSet<Cell> = st
            .cleared
            .iter()
            .filter(|c| cleared(c) && !may_hold(c) && !may_stop(c))
            .copied()
            .collect();
        let mut next: Vec<Cell> = asked.iter().copied().collect();
        let mut seeds: BTreeSet<Cell> = BTreeSet::new();
        while let Some(c) = next.pop() {
            for (i, n) in faces(c).into_iter().enumerate() {
                if may_hold(&n) {
                    // A source below a cell never rises into it.
                    if i != 5 {
                        seeds.insert(n);
                    }
                } else if !may_stop(&n)
                    && (self.flooded.contains(&n)
                        || st.flow_framed.contains(&n)
                        || st.framed.contains(&n))
                    && asked.insert(n)
                {
                    next.push(n);
                }
            }
        }
        let floor = asked
            .iter()
            .chain(&seeds)
            .map(|c| c[1])
            .min()
            .unwrap_or_default()
            - 1;
        let wettest = flow(&may_stop, &walled, &may_hold, seeds.iter().copied(), floor);
        let sure: Vec<Cell> = seeds.iter().filter(|c| holds(c)).copied().collect();
        let forced = flow(&walled, &walled, &holds, sure.into_iter(), floor);

        let mut out = Settled {
            molten: seeds
                .iter()
                .any(|c| self.lava.contains(c) || st.flood_lava.contains(c)),
            drained: asked
                .iter()
                .filter(|c| self.ambient_water(**c))
                .copied()
                .collect(),
            ..Settled::default()
        };
        let quiet = asked.iter().any(|c| st.quiet.contains(c));
        for c in &asked {
            if !wettest.wet.contains_key(c) && (!quiet || cleared(c)) {
                out.dry.insert(*c);
            } else if quiet || !forced.wet.contains_key(c) {
                out.unsure.insert(*c);
            }
        }
        for c in forced.wet.keys() {
            // Beyond the cells asked, only water nothing else accounts for:
            // the ambient sea let in.
            if !quiet && !seeds.contains(c) && !st.flow_framed.contains(c) {
                out.wet.insert(*c);
                if !forced.formed.contains(c) {
                    out.flowing.insert(*c);
                }
            }
        }
        Some(out)
    }

    /// This world, `st`'s writes laid, with its water as `settled` has it.
    pub(in crate::compiler::nav) fn with_settled_water(
        mut self,
        settled: &Settled,
        st: &RegionState,
    ) -> World {
        for c in &settled.dry {
            self.flooded.remove(c);
            self.lava.remove(c);
            self.unswum.remove(c);
            self.standing.flowing.remove(c);
        }
        for c in &settled.drained {
            // A cell of the sea the clear leaves unsure may still be the sea.
            if settled.unsure.contains(c) && self.ambient_water(*c) {
                self.flooded.insert(*c);
            }
            self.standing.drained.insert(*c);
        }
        for c in &settled.unsure {
            if self.flooded.contains(c) {
                self.unswum.insert(*c);
            }
        }
        for c in &settled.wet {
            if self.is_occupied(*c) && !self.flooded.contains(c) {
                continue; // a wall another write of this state lays
            }
            if self.flooded.insert(*c) && settled.molten {
                self.lava.insert(*c);
            }
            if settled.flowing.contains(c) {
                self.standing.flowing.insert(*c);
            } else {
                self.standing.flowing.remove(c);
            }
        }
        for c in &st.cleared {
            if !self.pinned.contains(c) {
                self.standing.logged.remove(c);
                self.standing.stops.remove(c);
            }
        }
        for c in &st.logged {
            self.standing.logged.insert(*c);
        }
        for c in &st.flooded {
            self.standing.flowing.remove(c);
            self.standing.stops.remove(c);
        }
        self.fingerprint = std::sync::OnceLock::new();
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::nav::testkit::*;
    use crate::compiler::plan::{RegionEvent, RegionEvents, RegionWrite};

    /// A trench seven cells long under an open top, `z` one cell wide between
    /// stone sides: floor at 63, `cells` at `y = 64`, standing at 65 at the
    /// ends. `cells[i]` is the block at `x = i`.
    fn trench(cells: [&str; 7]) -> World {
        let mut b: Vec<([i32; 3], &str)> = Vec::new();
        for (x, name) in (0..).zip(cells) {
            b.push(([x, 63, 1], "minecraft:stone"));
            if name != "minecraft:air" {
                b.push(([x, 64, 1], name));
            }
            for z in [0, 2] {
                b.push(([x, 64, z], "minecraft:stone"));
            }
        }
        for x in [-1, 7] {
            b.push(([x, 64, 1], "minecraft:stone"));
        }
        blocks_world(&b)
    }

    const W: &str = "minecraft:water";

    fn after(world: &World, events: Vec<RegionEvent>) -> World {
        let st = world.region_state_at(&RegionEvents::from(events), 9, &linear);
        world.with_region_state(&st)
    }

    fn clear(from: i32, to: i32, step: usize) -> RegionEvent {
        RegionEvent::forced(([from, 64, 1], [to, 64, 1]), RegionWrite::Clear, step)
    }

    fn pour(from: i32, to: i32, step: usize) -> RegionEvent {
        RegionEvent::forced(([from, 64, 1], [to, 64, 1]), RegionWrite::Flood, step).laying(W)
    }

    fn wet(w: &World) -> Vec<i32> {
        (0..7)
            .filter(|x| w.flooded.contains(&[*x, 64, 1]))
            .collect()
    }

    /// A pool cleared whole is dry, and a body stands on its floor.
    #[test]
    fn a_pool_cleared_whole_is_dry() {
        let pool = trench([W; 7]);
        assert_eq!(wet(&pool), [0, 1, 2, 3, 4, 5, 6]);
        let w = after(&pool, vec![clear(0, 6, 1)]);
        assert!(wet(&w).is_empty(), "{:?}", wet(&w));
        assert!(w.standable([3, 64, 1]), "the pool's floor is walked");
    }

    /// Cleared with one source left at its end, the pool is flowed into again:
    /// no cell of it is dry floor.
    #[test]
    fn a_pool_with_its_mouth_left_open_is_flowed_into() {
        let w = after(&trench([W; 7]), vec![clear(1, 6, 1)]);
        assert_eq!(wet(&w), [0, 1, 2, 3, 4, 5, 6]);
        assert!(!w.standable([3, 64, 1]));
        // Two sources beside one supported cell make it a source again.
        let w = after(&trench([W; 7]), vec![clear(3, 3, 1)]);
        assert_eq!(wet(&w), [0, 1, 2, 3, 4, 5, 6]);
        assert!(!w.standing.flowing.contains(&[3, 64, 1]));
    }

    /// A region opened before the leg and still in its way is said to be what
    /// it is: opened, and flowed into again.
    #[test]
    fn an_opened_region_that_fills_again_is_blamed_on_the_water() {
        let events = RegionEvents::from(vec![clear(1, 6, 1)]);
        let pool = trench([W; 7]);
        let seal = crate::compiler::assembled::GateSeal {
            area: "area/a".to_string(),
            anchor: "anchor/pool".to_string(),
            region: ([1, 64, 1], [6, 64, 1]),
            cells: 6,
            blocked: 6,
            foreign: 0,
            open_footprints: Vec::new(),
            hiding: Vec::new(),
            stand: None,
        };
        let said = |w: &World| {
            crate::compiler::nav::route::region::gate_blame(&[&seal], &events, &linear, 9, w)
        };
        let refilled = said(&after(&pool, vec![clear(1, 6, 1)]));
        assert!(
            refilled.contains("6 cell(s) of it hold water"),
            "{refilled}"
        );
        let dry = said(&after(&pool, vec![clear(0, 6, 1)]));
        assert!(!dry.contains("hold water"), "{dry}");
        // Beside a region nothing opens, the opened one is not the one blamed.
        let shut = crate::compiler::assembled::GateSeal {
            anchor: "anchor/step".to_string(),
            region: ([9, 64, 1], [9, 64, 1]),
            ..seal.clone()
        };
        let both = crate::compiler::nav::route::region::gate_blame(
            &[&seal, &shut],
            &events,
            &linear,
            9,
            &after(&pool, vec![clear(0, 6, 1)]),
        );
        assert!(both.contains("stands open on it"), "{both}");
        assert!(!both.contains("compiler defect"), "{both}");
    }

    /// Water flows seven cells and no further along a level floor: past them
    /// the cleared pool is dry.
    #[test]
    fn a_flow_reaches_as_far_as_the_game_lets_it() {
        let mut b: Vec<([i32; 3], &str)> = Vec::new();
        for x in 0..12 {
            b.push(([x, 63, 1], "minecraft:stone"));
            b.push(([x, 64, 1], W));
            b.push(([x, 64, 0], "minecraft:stone"));
            b.push(([x, 64, 2], "minecraft:stone"));
        }
        b.push(([-1, 64, 1], "minecraft:stone"));
        b.push(([12, 64, 1], "minecraft:stone"));
        let w = after(&blocks_world(&b), vec![clear(1, 11, 1)]);
        let wet: Vec<i32> = (0..12)
            .filter(|x| w.flooded.contains(&[*x, 64, 1]))
            .collect();
        assert_eq!(wet, [0, 1, 2, 3, 4, 5, 6, 7]);
    }

    /// A waterlogged block is a source: the cells cleared beside it are wet.
    #[test]
    fn a_cell_cleared_beside_a_waterlogged_block_is_flowed_into() {
        let logged =
            "minecraft:oak_stairs[facing=north,half=bottom,shape=straight,waterlogged=true]";
        let w = after(&trench([logged, W, W, W, W, W, W]), vec![clear(1, 6, 1)]);
        assert_eq!(wet(&w), [1, 2, 3, 4, 5, 6]);
        let bare =
            "minecraft:oak_stairs[facing=north,half=bottom,shape=straight,waterlogged=false]";
        let w = after(&trench([bare, W, W, W, W, W, W]), vec![clear(1, 6, 1)]);
        assert!(wet(&w).is_empty());
    }

    /// Cleared with no neighbour update, the pool may stand empty beside its
    /// source or be flowed into, so it is no floor and no water to swim; and a
    /// flow whose source goes the same way may stand on.
    #[test]
    fn a_quiet_clear_leaves_its_neighbours_either_way() {
        let w = after(&trench([W; 7]), vec![clear(1, 6, 1).quietly()]);
        assert_eq!(wet(&w), [0, 1, 2, 3, 4, 5, 6]);
        assert!(w.unswum.contains(&[3, 64, 1]) && !w.standable([3, 64, 1]));
        let w = after(&trench([W; 7]), vec![clear(0, 6, 1).quietly()]);
        assert!(wet(&w).is_empty(), "every cell of it was cleared");
        const F: &str = "minecraft:water[level=1]";
        let w = after(
            &trench([W, F, F, F, F, F, F]),
            vec![clear(0, 0, 1).quietly()],
        );
        assert_eq!(wet(&w), [1, 2, 3, 4, 5, 6]);
        assert!(w.unswum.contains(&[3, 64, 1]));
        let w = after(&trench([W, F, F, F, F, F, F]), vec![clear(0, 0, 1)]);
        assert!(wet(&w).is_empty(), "the flow drains: {:?}", wet(&w));
    }

    /// The water put back closes the way again, whichever boxes the writes
    /// name; and a later clear opens it once more.
    #[test]
    fn the_water_put_back_is_water_again() {
        let pool = trench([W; 7]);
        let w = after(&pool, vec![clear(0, 6, 1), pour(0, 6, 2)]);
        assert_eq!(wet(&w), [0, 1, 2, 3, 4, 5, 6]);
        let w = after(&pool, vec![clear(0, 6, 1), pour(0, 3, 2), pour(4, 6, 3)]);
        assert_eq!(wet(&w), [0, 1, 2, 3, 4, 5, 6]);
        let w = after(
            &pool,
            vec![clear(0, 6, 1), pour(0, 3, 2), pour(4, 6, 3), clear(0, 6, 4)],
        );
        // The same box again: the clear is that box's latest write.
        assert!(wet(&w).is_empty(), "{:?}", wet(&w));
    }

    /// A dry block laid over a fluid, or in place of a waterlogged one, by a
    /// later write of another box is no source; laid before it, the fluid
    /// stands.
    #[test]
    fn a_dry_block_laid_over_water_holds_none() {
        const LOGGED: &str = "minecraft:sea_pickle[pickles=4,waterlogged=true]";
        const DRY: &str = "minecraft:sea_pickle[pickles=4,waterlogged=false]";
        const GRAVEL: &str = "minecraft:gravel";
        // Two boxes over the pool's first cell: that cell alone, and it with
        // the wall beside it.
        let lay = |b: &str, x0: i32, step: usize| {
            RegionEvent::forced(([x0, 64, 1], [0, 64, 1]), RegionWrite::Fill, step).laying(b)
        };
        let left = |first: RegionEvent, then: RegionEvent| {
            wet(&after(&trench([W; 7]), vec![first, then, clear(1, 6, 3)]))
        };
        let (none, all) = ([0_i32; 0], [1, 2, 3, 4, 5, 6]);
        assert_eq!(left(lay(LOGGED, -1, 1), lay(DRY, 0, 2)), none);
        assert_eq!(left(lay(LOGGED, -1, 1), lay(GRAVEL, 0, 2)), none);
        assert_eq!(left(pour(-1, 0, 1), lay(GRAVEL, 0, 2)), none);
        assert_eq!(left(lay(DRY, 0, 1), lay(LOGGED, -1, 2)), all);
        // The block is a wall, and a body stands on it; one a beat the party may
        // never play lays is a wall, and no body rests in it or over it.
        let w = after(&trench([W; 7]), vec![lay(GRAVEL, 0, 2)]);
        assert!(w.solid.contains(&[0, 64, 1]) && !w.holds_water([0, 64, 1]));
        let maybe =
            RegionEvent::unforced(([0, 64, 1], [0, 64, 1]), RegionWrite::Fill, 2, "a lever")
                .laying(GRAVEL);
        let w = after(&trench([W; 7]), vec![maybe]);
        assert_eq!(w.rest_kind([0, 64, 1]), None);
        let poured = left(lay(GRAVEL, 0, 1), pour(-1, 0, 2));
        assert!(all.iter().all(|x| poured.contains(x)), "{poured:?}");
    }

    /// A waterlogged block that may break leaves its water only while it may
    /// stand: past a clear of it, or a dry block a forced write lays in its
    /// place, there is none to break, and a later wet one brings it back.
    #[test]
    fn a_wet_block_replaced_can_no_longer_break_into_water() {
        const LOGGED: &str = "minecraft:sea_pickle[pickles=4,waterlogged=true]";
        const DRY: &str = "minecraft:sea_pickle[pickles=4,waterlogged=false]";
        let lay = |b: &str, step: usize| {
            RegionEvent::forced(([0, 64, 1], [0, 64, 1]), RegionWrite::Fill, step).laying(b)
        };
        let left = |mut events: Vec<RegionEvent>| {
            events.push(clear(1, 6, 1));
            let mut events = RegionEvents::from(events);
            events.frames.push(crate::compiler::plan::Frame {
                region: ([0, 64, 1], [0, 64, 1]),
                blocks: vec![LOGGED.to_string()],
                label: "may break".to_string(),
                origin: crate::compiler::plan::FrameOrigin::Derived(
                    crate::compiler::mayhold::Behaviour::Breaks,
                ),
                causes: None,
            });
            let world = trench([LOGGED, W, W, W, W, W, W]);
            let w = world.with_region_state(&world.region_state_at(&events, 9, &linear));
            (1..7).filter(|x| w.standable([*x, 64, 1])).count()
        };
        assert_eq!(left(vec![]), 0, "it stands, and may break");
        assert_eq!(left(vec![lay(DRY, 2)]), 6, "a dry one stands in its place");
        assert_eq!(left(vec![lay(DRY, 2), lay(LOGGED, 3)]), 0, "wet again");
        let maybe =
            RegionEvent::unforced(([0, 64, 1], [0, 64, 1]), RegionWrite::Fill, 2, "a lever")
                .laying(DRY);
        assert_eq!(left(vec![maybe]), 0, "a write nothing forces takes nothing");
    }

    /// A way closed only by water that may come back is refused by the block
    /// that may let it in, off the way as that block stands; with a dry one laid
    /// in its place the way is walked.
    #[test]
    fn a_way_that_may_flood_again_names_the_block_that_may_flood_it() {
        const LOGGED: &str = "minecraft:sea_pickle[pickles=4,waterlogged=true]";
        const DRY: &str = "minecraft:sea_pickle[pickles=4,waterlogged=false]";
        let mut b: Vec<([i32; 3], &str)> = Vec::new();
        for x in -2..9 {
            let sunk = (0..7).contains(&x);
            b.push(([x, 63, 1], "minecraft:stone"));
            b.push(([x, 64, 1], if sunk { W } else { "minecraft:stone" }));
            for (y, z) in (64..68).flat_map(|y| [(y, 0), (y, 2)]) {
                let pickle = [x, y, z] == [3, 64, 0];
                b.push(([x, y, z], if pickle { DRY } else { "minecraft:stone" }));
            }
        }
        let world = blocks_world(&b);
        let across = |then: Option<RegionEvent>| {
            let mut writes = vec![clear(0, 6, 1)];
            writes.extend(then);
            let mut events = RegionEvents::from(writes);
            events.frames.push(crate::compiler::plan::Frame {
                region: ([3, 64, 0], [3, 64, 0]),
                blocks: vec![LOGGED.to_string()],
                label: "the pickle may break".to_string(),
                origin: crate::compiler::plan::FrameOrigin::Derived(
                    crate::compiler::mayhold::Behaviour::Breaks,
                ),
                causes: None,
            });
            crate::compiler::nav::route::leg::route_visited(
                &world,
                &[at_step([-2, 65, 1], 1), at_step([8, 65, 1], 9)],
                &events,
                &linear,
            )
        };
        let said = across(None)
            .expect_err("the pickle may be a source")
            .message;
        assert!(
            said.contains("[3, 64, 0] (the pickle may break) may leave a source"),
            "{said}"
        );
        let dry = RegionEvent::forced(([3, 64, 0], [3, 64, 0]), RegionWrite::Fill, 2).laying(DRY);
        across(Some(dry)).expect("dry, the basin is walked");
    }

    /// A basin let dry beside water a wall holds back: a frame that may take
    /// the wall away floods the way again, and the refusal names that block.
    #[test]
    fn a_way_a_wall_keeps_dry_names_the_wall_that_may_go() {
        let mut b: Vec<([i32; 3], &str)> = Vec::new();
        for x in -2..9 {
            let sunk = (0..7).contains(&x);
            b.push(([x, 63, 1], "minecraft:stone"));
            b.push(([x, 64, 1], if sunk { W } else { "minecraft:stone" }));
            for (y, z) in (64..68).flat_map(|y| [(y, 0), (y, 2)]) {
                b.push(([x, y, z], "minecraft:stone"));
            }
        }
        b.push(([3, 63, -1], "minecraft:stone"));
        b.push(([3, 64, -1], W));
        for c in [[2, 64, -1], [4, 64, -1], [3, 64, -2]] {
            b.push((c, "minecraft:stone"));
        }
        let world = blocks_world(&b);
        let across = |framed: bool| {
            let mut events = RegionEvents::from(vec![clear(0, 6, 1)]);
            if framed {
                events.frames.push(crate::compiler::plan::Frame {
                    region: ([3, 64, 0], [3, 64, 0]),
                    blocks: Vec::new(),
                    label: "the wall may fall".to_string(),
                    origin: crate::compiler::plan::FrameOrigin::Derived(
                        crate::compiler::mayhold::Behaviour::Falls,
                    ),
                    causes: None,
                });
            }
            crate::compiler::nav::route::leg::route_visited(
                &world,
                &[at_step([-2, 65, 1], 1), at_step([8, 65, 1], 9)],
                &events,
                &linear,
            )
        };
        across(false).expect("behind its wall the water stays, and the basin is walked");
        let said = across(true).expect_err("the wall may go").message;
        assert!(
            said.contains(
                "the block at [3, 64, 0] holds water back, and it may go (the wall may fall)"
            ),
            "{said}"
        );
    }

    /// **A block a write lays is the block a piece holds.** Over one room, every
    /// cell stands a body and leads to the same cells whether the block came with
    /// the piece or by a forced fill, and whichever fill was last is the one read.
    #[test]
    fn a_filled_block_is_walked_as_the_placed_one() {
        const LAID: [&str; 9] = [
            "minecraft:stone",
            "minecraft:oak_slab[type=bottom]",
            "minecraft:oak_slab[type=top]",
            "minecraft:snow[layers=5]",
            "minecraft:dirt_path",
            "minecraft:oak_fence",
            "minecraft:cobblestone_wall",
            "minecraft:iron_bars",
            "minecraft:big_dripleaf[tilt=none]",
        ];
        let room = |extra: &[(Cell, &'static str)]| {
            let mut b: Vec<(Cell, &str)> = extra.to_vec();
            for c in crate::compiler::assembled::region_cells([-1, 63, -1], [5, 63, 5]) {
                b.push((c, "minecraft:stone"));
            }
            // A ledge a body steps to off a full block and not off a slab.
            for z in 0..5 {
                b.extend([
                    ([4, 64, z], "minecraft:stone"),
                    ([4, 65, z], "minecraft:stone"),
                ]);
            }
            blocks_world(&b)
        };
        let row = |z| [3, 64, z];
        let fill = |b: &str, step| {
            RegionEvent::forced((row(0), row(4)), RegionWrite::Fill, step).laying(b)
        };
        let mut moved = 0;
        for block in LAID {
            let placed = room(&(0..5).map(|z| (row(z), block)).collect::<Vec<_>>());
            for writes in [
                vec![fill(block, 1)],
                vec![
                    fill(block, 2),
                    RegionEvent::forced((row(1), row(3)), RegionWrite::Fill, 1)
                        .laying("minecraft:oak_fence"),
                ],
            ] {
                let bare = room(&[]);
                let events = RegionEvents::from(writes);
                let filled = bare.with_region_state(&bare.region_state_at(&events, 9, &linear));
                for c in crate::compiler::assembled::region_cells([0, 64, 0], [4, 67, 4]) {
                    assert_eq!(filled.rest_kind(c), placed.rest_kind(c), "{block} at {c:?}");
                    assert_eq!(
                        filled.body_edge_cells(c),
                        placed.body_edge_cells(c),
                        "{block} from {c:?}"
                    );
                    moved += usize::from(bare.body_edge_cells(c) != placed.body_edge_cells(c));
                }
            }
        }
        assert!(moved > 100, "{moved} cell(s) the blocks moved");
    }

    /// The sea outside every placed piece is water like any other: a clear
    /// that takes it too leaves no source behind, one that stops short of it
    /// is flowed into, and a wall laid over it holds none.
    #[test]
    fn a_clear_empties_the_sea_the_generator_laid() {
        // A walled dock in the open sea: a piece's box at x 0..=1, the sea's
        // own cells at x 2..=3, stone all round but over the top
        // course.
        let mut stone: BTreeSet<Cell> = BTreeSet::new();
        for x in -1..5 {
            for z in 0..3 {
                stone.insert([x, 61, z]);
                if !((0..4).contains(&x) && z == 1) {
                    stone.insert([x, 62, z]);
                }
            }
        }
        let flooded: BTreeSet<Cell> = [[0, 62, 1], [1, 62, 1]].into();
        let world = ocean(stone, flooded, vec![([-1, 61, 0], [1, 66, 2])]);
        assert!(world.ambient_water([2, 62, 1]) && world.ambient_water([3, 62, 1]));
        let write = |x0: i32, x1: i32, w: RegionWrite, step: usize| {
            RegionEvent::forced(([x0, 62, 1], [x1, 62, 1]), w, step)
        };
        let w = after(&world, vec![write(0, 3, RegionWrite::Clear, 1)]);
        for x in 0..4 {
            assert!(!w.holds_water([x, 62, 1]), "x {x} is dry");
            assert!(w.standable([x, 62, 1]), "x {x} is floor");
        }
        let w = after(&world, vec![write(0, 2, RegionWrite::Clear, 1)]);
        for x in 0..4 {
            assert!(w.holds_water([x, 62, 1]), "x {x} fills from the sea left");
        }
        let w = after(
            &world,
            vec![
                write(3, 3, RegionWrite::Fill, 1),
                write(0, 2, RegionWrite::Clear, 2),
            ],
        );
        assert!(w.standable([2, 62, 1]), "the wall stands where the sea was");
    }

    /// Cleared cells the ambient sea stands beside are sea again.
    #[test]
    fn a_hole_under_the_sea_line_beside_the_sea_fills() {
        let mut solid: BTreeSet<Cell> = BTreeSet::new();
        for x in 0..5 {
            for z in 0..3 {
                solid.insert([x, 60, z]);
            }
        }
        let flooded: BTreeSet<Cell> = [[1, 61, 1], [2, 61, 1]].into();
        let closed: BTreeSet<Cell> = (0..5)
            .flat_map(|x| (0..3).map(move |z| [x, 61, z]))
            .filter(|c| !flooded.contains(c))
            .collect();
        let drain = |x0: i32| RegionEvent::forced(([x0, 61, 1], [2, 61, 1]), RegionWrite::Clear, 1);
        let lid = |s: &BTreeSet<Cell>| -> BTreeSet<Cell> { s.union(&closed).copied().collect() };
        let world = ocean(lid(&solid), flooded, vec![([0, 60, 0], [4, 66, 2])]);
        let w = after(&world, vec![drain(1)]);
        assert!(!w.flooded.contains(&[1, 61, 1]), "a walled basin dries");
        let w = after(&world, vec![drain(0)]);
        assert!(
            w.flooded.contains(&[1, 61, 1]),
            "its wall cleared, the sea is in"
        );
    }

    /// A cell a proof of closure alone reads open keeps its water: no proof
    /// leans on a drain the party may not have made.
    #[test]
    fn a_drain_nothing_forces_dries_nothing() {
        let pool = trench([W; 7]);
        let mut events = RegionEvents::from(vec![]);
        events
            .unleaned
            .push((([0, 64, 1], [6, 64, 1]), "a lever".to_string()));
        let st = pool.region_state_at(&events, 9, &linear);
        assert_eq!(wet(&pool.with_region_state(&st)).len(), 7);
        assert_eq!(wet(&pool.with_region_state(&st.frames_open())).len(), 7);
    }
}
