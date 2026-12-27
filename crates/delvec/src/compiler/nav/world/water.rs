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
            self.flooded.contains(c) || self.standing.logged.contains(c) || st.undone.contains(c)
        };
        if !st.cleared.iter().any(|c| cleared(c) && drained(c)) {
            return None;
        }
        let laid = |c: &Cell| st.flooded.contains(c) || st.logged.contains(c);
        let kept = |c: &Cell| {
            !cleared(c) && (st.logged.contains(c) || !st.solid.contains(c)) && self.is_source(*c)
        };
        let walled = |c: &Cell| {
            !st.flooded.contains(c)
                && (st.solid.contains(c) || (!cleared(c) && self.stops_fluid(*c)))
        };
        // At its wettest.
        let may_hold =
            |c: &Cell| laid(c) || st.framed_fluid.contains(c) || kept(c) || self.ambient_water(*c);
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
                || self.ambient_water(*c)
        };

        // The cells whose water the clear decides: the cleared ones, and every
        // cell joined to them that was wet or may be flowed into, up to the
        // sources that stay.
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
                    && (self.flooded.contains(&n) || st.flow_framed.contains(&n))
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
            ..Settled::default()
        };
        for c in &asked {
            if !wettest.wet.contains_key(c) {
                out.dry.insert(*c);
            } else if !forced.wet.contains_key(c) {
                out.unsure.insert(*c);
            }
        }
        for c in forced.wet.keys() {
            // Beyond the cells asked, only water nothing else accounts for:
            // the ambient sea let in.
            if !seeds.contains(c) && !st.flow_framed.contains(c) {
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
