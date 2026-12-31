//! **Where a fall ends that leaves a body among bars.** A body over bars laid
//! through a floor drops between them ([`super::super::Floors::sieve`]), and
//! where the floor under them is close the bars stand where the body then
//! stands: round its head, or round its feet. No rest state of the graph is
//! that place — a cell with bars in it is a cell a body does not walk into —
//! so the cell relation's fall and every launch that ends there lead nowhere,
//! and the graph alone would say no body gets in.
//!
//! [`World::held_places`] finds each such place, whether a body of a closure
//! gets into it, and where it gets out to, all three flown tick by tick at the
//! posts and arms the bars have. What a place it does not leave is worth is
//! the leave proof's to say (`DW0921`).

use super::*;
use delvewright_dsl::metrics::unarmoured_survivable_fall_blocks;

/// A place a body falls into between bars and rests in among them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    /// The cell its feet are in.
    pub feet: [i32; 3],
    /// A cell of the closure it gets in from.
    pub from: [i32; 3],
    /// The rest states a body in it gets out to by one movement after another.
    pub exits: Vec<[i32; 3]>,
}

/// The facings a body among bars is flown at, over a turn.
const FACINGS: u32 = 32;
/// The positions a body is followed through among bars, each an eighth of a
/// block: the gaps of one patch hold far fewer.
const POSITIONS: usize = 4096;
/// The columns a sprinting jump that lands among bars can start from.
const LAUNCH_COLUMNS: i32 = 5;

/// Where a body is on a tick something holds it.
enum At<'a> {
    /// In these rest states of the graph.
    Rest(Vec<[i32; 3]>),
    /// On its feet at a position no rest state holds.
    Among(&'a State),
}

impl World {
    /// The bars a body falls between onto a floor so close under them that
    /// they stand where it stands: each with its patch — the bars it touches
    /// at its own height, whose tops lead to it.
    fn shallow_bars(&self) -> Vec<BTreeSet<[i32; 3]>> {
        let shallow = |s: &[i32; 3]| {
            // A floor two under the bars, whose head room they stand in, or
            // one right under them.
            [1, 2].iter().any(|k| {
                let f = [s[0], s[1] - k, s[2]];
                self.is_solid(f)
                    && !self.is_sieve(f)
                    && (1..*k).all(|j| !self.is_occupied([s[0], s[1] - j, s[2]]))
            })
        };
        let mut left: BTreeSet<[i32; 3]> = self
            .floors
            .sieve
            .iter()
            .filter(|c| self.is_bars(**c))
            .copied()
            .collect();
        let mut out = Vec::new();
        while let Some(start) = left.pop_first() {
            let mut patch = BTreeSet::from([start]);
            let mut queue = vec![start];
            while let Some(c) = queue.pop() {
                for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let n = [c[0] + dx, c[1], c[2] + dz];
                    if left.remove(&n) {
                        patch.insert(n);
                        queue.push(n);
                    }
                }
            }
            if patch.iter().any(shallow) {
                out.push(patch);
            }
        }
        out
    }

    /// **Every place a body of `reached` falls into and rests in among bars**,
    /// with the cell it gets in from and the rest states it gets out to, in
    /// the order of the places' cells.
    pub fn held_places(&self, reached: &BTreeSet<[i32; 3]>) -> Vec<Held> {
        let patches = if self.floors.sieve.is_empty() {
            Vec::new()
        } else {
            self.shallow_bars()
        };
        if patches.is_empty() {
            return Vec::new();
        }
        let params = ReachParams::shipped(self.unbounded_fall);
        let memo = self.graph_memo(&params);
        let mut out: BTreeMap<[i32; 3], Held> = BTreeMap::new();
        for patch in &patches {
            // A bar with no room over it is no way in: no body drops from
            // over it or walks along it, so none is launched at it either.
            let patch: &BTreeSet<[i32; 3]> = &patch
                .iter()
                .filter(|s| self.room_over(**s))
                .copied()
                .collect();
            let over = self.gets_over(&memo, patch, reached);
            // Dropped over every half cell of the bars it gets over: the gaps
            // between bars lie on the lines between their cells.
            let mut spots: BTreeMap<[i64; 3], (State, [i32; 3])> = BTreeMap::new();
            for (s, from) in &over {
                let top = self.bars_top(*s);
                for (hx, hz) in (0..3).flat_map(|x| (0..3).map(move |z| (x, z))) {
                    // Not over the post itself, which a stack of bars goes on
                    // up through.
                    if (hx, hz) == (1, 1) {
                        continue;
                    }
                    let start = State {
                        on_ground: false,
                        ..State::standing(
                            [
                                f64::from(s[0]) + f64::from(hx) * 0.5,
                                f64::from(top[1]) + 1.0,
                                f64::from(s[2]) + f64::from(hz) * 0.5,
                            ],
                            &Attributes::PLAYER,
                        )
                    };
                    // A body stands in no block: under a low ceiling, or half
                    // a cell over in a walled column, there is none to drop.
                    if !self.clear_for(&start) {
                        continue;
                    }
                    self.fly(&memo, start, &Input::default(), &mut |at| {
                        if let At::Among(st) = at
                            && st.pos[1] < f64::from(s[1]) + 1.0 - TOUCH
                        {
                            spots.entry(eighths(st)).or_insert((*st, *from));
                        }
                        true
                    });
                }
            }
            for (st, from) in spots.into_values() {
                let feet = cell_of(st.pos);
                if out.contains_key(&feet) {
                    continue;
                }
                let exits = self.exits_from(&memo, st);
                out.insert(feet, Held { feet, from, exits });
            }
        }
        out.into_values().collect()
    }

    /// The highest bars of the stack `s` is in: a body gets over the stack,
    /// and falls between all of it.
    fn bars_top(&self, s: [i32; 3]) -> [i32; 3] {
        let mut top = s;
        while self.is_bars([top[0], top[1] + 1, top[2]]) {
            top[1] += 1;
        }
        top
    }

    /// Whether a body has room to stand over the stack `s` is in.
    fn room_over(&self, s: [i32; 3]) -> bool {
        let top = self.bars_top(s);
        (1..=2).all(|k| !self.is_occupied([top[0], top[1] + k, top[2]]))
    }

    /// Whether every cell the body of `st` has a part in is free of blocks.
    fn clear_for(&self, st: &State) -> bool {
        let half = Attributes::PLAYER.width / 2.0;
        let (lo, hi) = (
            cell_of([st.pos[0] - half, st.pos[1], st.pos[2] - half]),
            cell_of([st.pos[0] + half, st.pos[1] + 1.0, st.pos[2] + half]),
        );
        (lo[0]..=hi[0])
            .all(|x| (lo[1]..=hi[1]).all(|y| (lo[2]..=hi[2]).all(|z| !self.is_occupied([x, y, z]))))
    }

    /// The bars of `patch` a body of `reached` gets over, each with the cell
    /// of `reached` it does so from: from beside them at their top or higher
    /// with nothing between, by a sprinting jump that comes down among them,
    /// and along their tops from any of those. A body has room over each bar of
    /// `patch`.
    fn gets_over(
        &self,
        memo: &GraphMemo,
        patch: &BTreeSet<[i32; 3]>,
        reached: &BTreeSet<[i32; 3]>,
    ) -> BTreeMap<[i32; 3], [i32; 3]> {
        let fp = Footprint::player();
        let deepest = unarmoured_survivable_fall_blocks() as i32;
        let lands = |c: &[i32; 3]| {
            matches!(
                self.rest_kind(*c),
                Some(RestKind::Standing | RestKind::Holding)
            )
        };
        let mut over: BTreeMap<[i32; 3], [i32; 3]> = BTreeMap::new();
        for s in patch {
            let top = self.bars_top(*s)[1];
            'up: for y in top + 1..=s[1] + deepest {
                if self.is_occupied([s[0], y, s[2]]) {
                    break;
                }
                for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let c = [s[0] + dx, y, s[2] + dz];
                    if reached.contains(&c)
                        && lands(&c)
                        && self.fall_beside(c, (-dx, -dz), &fp).is_some()
                    {
                        over.insert(*s, c);
                        break 'up;
                    }
                }
            }
        }
        self.along_the_tops(patch, &mut over);
        let left: Vec<[i32; 3]> = patch
            .iter()
            .filter(|s| !over.contains_key(*s))
            .copied()
            .collect();
        if left.is_empty() {
            return over;
        }
        let mut near: BTreeSet<[i32; 3]> = BTreeSet::new();
        for s in &left {
            for x in s[0] - LAUNCH_COLUMNS..=s[0] + LAUNCH_COLUMNS {
                near.extend(
                    reached
                        .range([x, s[1], i32::MIN]..=[x, s[1] + deepest, i32::MAX])
                        .filter(|c| (c[2] - s[2]).abs() <= LAUNCH_COLUMNS && lands(c)),
                );
            }
        }
        let near: Vec<[i32; 3]> = near.into_iter().collect();
        let hits = par_map(&near, |c| {
            let mut hit: BTreeSet<[i32; 3]> = BTreeSet::new();
            let Some(feet) = feet_of(&memo.dense, *c) else {
                return hit;
            };
            let st = State::standing(
                [f64::from(c[0]) + 0.5, feet, f64::from(c[2]) + 0.5],
                &Attributes::PLAYER,
            );
            for i in inputs() {
                self.fly(memo, st, &i, &mut |at| {
                    if let At::Among(st) = at {
                        let feet = cell_of(st.pos);
                        let head = cell_of([st.pos[0], st.pos[1] + 1.0, st.pos[2]]);
                        // Every bar of the patch in a column the body has a
                        // part in, at or under it: a stack holds it higher.
                        for [x, y, z] in [feet, head] {
                            hit.extend(
                                patch
                                    .range([x, i32::MIN, z]..=[x, y, z])
                                    .filter(|b| b[2] == z && self.bars_top(**b)[1] >= y),
                            );
                        }
                    }
                    false
                });
            }
            hit
        });
        for (c, hit) in near.iter().zip(hits) {
            for s in hit {
                over.entry(s).or_insert(*c);
            }
        }
        self.along_the_tops(patch, &mut over);
        over
    }

    /// Carry `over` along the tops of `patch`, to every bar beside one of
    /// them.
    fn along_the_tops(&self, patch: &BTreeSet<[i32; 3]>, over: &mut BTreeMap<[i32; 3], [i32; 3]>) {
        let mut queue: Vec<[i32; 3]> = over.keys().copied().collect();
        while let Some(s) = queue.pop() {
            let from = over[&s];
            for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let n = [s[0] + dx, s[1], s[2] + dz];
                if patch.contains(&n)
                    && self.bars_top(n)[1] == self.bars_top(s)[1]
                    && !over.contains_key(&n)
                {
                    over.insert(n, from);
                    queue.push(n);
                }
            }
        }
    }

    /// The rest states a body at rest among bars gets out to: walked and
    /// jumped toward every facing with the keys held, from there and from
    /// every place among the bars that takes it to, until no new one is found.
    fn exits_from(&self, memo: &GraphMemo, start: State) -> Vec<[i32; 3]> {
        let mut seen: BTreeSet<[i64; 3]> = BTreeSet::from([eighths(&start)]);
        let mut queue = vec![start];
        let mut out: BTreeSet<[i32; 3]> = BTreeSet::new();
        while let Some(at) = queue.pop() {
            for i in inputs() {
                self.fly(memo, at, &i, &mut |at| match at {
                    At::Rest(cells) => {
                        out.extend(cells);
                        true
                    }
                    At::Among(st) => {
                        if seen.len() < POSITIONS && seen.insert(eighths(st)) {
                            queue.push(*st);
                        }
                        false
                    }
                });
            }
        }
        out.into_iter().collect()
    }

    /// Fly `st` under `input` for one launch's ticks, handing `visit` where
    /// the body is each tick something holds it, until `visit` says that is
    /// enough or the body dies.
    fn fly(
        &self,
        memo: &GraphMemo,
        mut st: State,
        input: &Input,
        visit: &mut dyn FnMut(At<'_>) -> bool,
    ) {
        let world = Sim(&memo.dense);
        let body = Attributes::PLAYER;
        for _ in 0..LAUNCH_TICKS {
            sim::tick(&world, &body, Rules::Game, &mut st, input);
            if self.kills(&st)
                || st.in_lava
                || (!self.unbounded_fall && st.landing_damage >= body.max_health)
            {
                return;
            }
            let here = cell_of(st.pos);
            let held = if st.in_water || self.rest_kind(here) == Some(RestKind::Holding) {
                self.rest_kind(here).map(|_| vec![here])
            } else if st.on_ground {
                Some(
                    landing_cells(&memo.dense, &body, st.pos)
                        .into_iter()
                        .filter(|c| self.rest_kind(*c).is_some())
                        .collect(),
                )
            } else {
                None
            };
            let enough = match held {
                None => false,
                Some(cells) if cells.is_empty() => visit(At::Among(&st)),
                Some(cells) => visit(At::Rest(cells)),
            };
            if enough {
                return;
            }
        }
    }
}

/// Forward at every facing: walking, and sprinting with the jump held.
fn inputs() -> impl Iterator<Item = Input> {
    (0..FACINGS).flat_map(|k| {
        let walk = Input::forward(f64::from(k) * (360.0 / f64::from(FACINGS)) - 180.0);
        let mut jump = walk;
        jump.sprint = true;
        jump.jump = true;
        [walk, jump]
    })
}

fn eighths(st: &State) -> [i64; 3] {
    st.pos.map(|v| (v * 8.0).round() as i64)
}
