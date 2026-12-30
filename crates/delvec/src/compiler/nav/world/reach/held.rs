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
            // Dropped over every half cell of the patch: the gaps between bars
            // lie on the lines between their cells.
            let mut spots: BTreeMap<[i64; 3], State> = BTreeMap::new();
            for s in patch {
                for (hx, hz) in (0..3).flat_map(|x| (0..3).map(move |z| (x, z))) {
                    // Not over the post itself, which a stack of bars goes on
                    // up through.
                    if (hx, hz) == (1, 1) {
                        continue;
                    }
                    let over = State {
                        on_ground: false,
                        ..State::standing(
                            [
                                f64::from(s[0]) + f64::from(hx) * 0.5,
                                f64::from(s[1]) + 1.0,
                                f64::from(s[2]) + f64::from(hz) * 0.5,
                            ],
                            &Attributes::PLAYER,
                        )
                    };
                    self.fly(&memo, over, &Input::default(), &mut |at| {
                        if let At::Among(st) = at
                            && st.pos[1] < f64::from(s[1]) + 1.0 - TOUCH
                        {
                            spots.entry(eighths(st)).or_insert(*st);
                        }
                        true
                    });
                }
            }
            if spots.is_empty() {
                continue;
            }
            let Some(from) = self.gets_onto(&memo, patch, reached) else {
                continue;
            };
            for st in spots.into_values() {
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

    /// A cell of `reached` a body gets over `patch` from: beside it at the
    /// bars' top or higher, with nothing between, or one a sprinting jump
    /// leaves to come down between its bars.
    fn gets_onto(
        &self,
        memo: &GraphMemo,
        patch: &BTreeSet<[i32; 3]>,
        reached: &BTreeSet<[i32; 3]>,
    ) -> Option<[i32; 3]> {
        let fp = Footprint::player();
        let deepest = unarmoured_survivable_fall_blocks() as i32;
        let lands = |c: &[i32; 3]| {
            matches!(
                self.rest_kind(*c),
                Some(RestKind::Standing | RestKind::Holding)
            )
        };
        for s in patch {
            let mut y = s[1] + 1;
            while y <= s[1] + deepest && !self.is_occupied([s[0], y, s[2]]) {
                for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let c = [s[0] + dx, y, s[2] + dz];
                    if reached.contains(&c)
                        && lands(&c)
                        && self.fall_beside(c, (-dx, -dz), &fp).is_some()
                    {
                        return Some(c);
                    }
                }
                y += 1;
            }
        }
        let lo = patch.first()?;
        let (mut a, mut b) = (*lo, *lo);
        for s in patch {
            for i in [0, 2] {
                a[i] = a[i].min(s[i]);
                b[i] = b[i].max(s[i]);
            }
        }
        let near: Vec<[i32; 3]> = (a[0] - LAUNCH_COLUMNS..=b[0] + LAUNCH_COLUMNS)
            .flat_map(|x| {
                reached
                    .range([x, lo[1], i32::MIN]..=[x, lo[1] + deepest, i32::MAX])
                    .copied()
            })
            .filter(|c| c[2] >= a[2] - LAUNCH_COLUMNS && c[2] <= b[2] + LAUNCH_COLUMNS)
            .filter(lands)
            .collect();
        let hits = par_map(&near, |c| {
            let Some(feet) = feet_of(&memo.dense, *c) else {
                return false;
            };
            let st = State::standing(
                [f64::from(c[0]) + 0.5, feet, f64::from(c[2]) + 0.5],
                &Attributes::PLAYER,
            );
            inputs().any(|i| {
                let mut hit = false;
                self.fly(memo, st, &i, &mut |at| {
                    hit = matches!(at, At::Among(st)
                        if patch.contains(&cell_of(st.pos))
                            || patch.contains(&cell_of([st.pos[0], st.pos[1] + 1.0, st.pos[2]])));
                    hit
                });
                hit
            })
        });
        near.iter().zip(hits).find_map(|(c, hit)| hit.then_some(*c))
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
