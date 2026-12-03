//! **The six shapes of where a body rests, as generated worlds** (spec-0151
//! §6): dry floor, a step, a water surface, a swim, a body afloat and a flush
//! ledge. One generator, asked by the two agreement tests that rest on it —
//! the body question's (`nav::world::reach::agreement`, every reader of where
//! a body rests) and the click question's (`tests/it/click_agreement.rs`,
//! where a click is made from) — so a course of the six shapes is also a world
//! a click is asked in.
//!
//! A course may carry a fence post a body perches on ([`Course::with_post`]).
//! Each course carries its blocks, and [`Course::rests`] reads where a body
//! rests off those blocks and nothing of the engine's: the cases, not a
//! measurement, drawn from a fixed seed (ADR-0006).

use super::{Premises, RestKind, World};
use std::collections::{BTreeMap, BTreeSet};

/// A shape every reader of "can a body stand, cross or reach here" is asked
/// over. Each names the state its courses exist to produce.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Shape {
    /// A level floor.
    Dry,
    /// A floor that rises one course part-way along.
    Step,
    /// A bank beside open water that runs to the end of the course.
    WaterSurface,
    /// Two banks joined by water that runs under a wall standing on its
    /// surface: open water at either bank, and between them water whose top
    /// cell has stone over it, so the one way across is under water.
    Swim,
    /// Two banks either side of a pool four deep and open to the sky.
    Afloat,
    /// Two banks whose floor is the course the water's surface lies in: the
    /// standing cell is one over the top water cell.
    FlushLedge,
}

impl Shape {
    /// Every shape, in the order the agreement counts them.
    pub const ALL: [Shape; 6] = [
        Shape::Dry,
        Shape::Step,
        Shape::WaterSurface,
        Shape::Swim,
        Shape::Afloat,
        Shape::FlushLedge,
    ];

    /// The shape's name in a binding line.
    pub fn name(self) -> &'static str {
        match self {
            Shape::Dry => "dry",
            Shape::Step => "step",
            Shape::WaterSurface => "water surface",
            Shape::Swim => "swim",
            Shape::Afloat => "afloat",
            Shape::FlushLedge => "flush ledge",
        }
    }
}

/// Stone, the courses' one solid.
pub const STONE: &str = "minecraft:stone";
/// The fence a post is built of ([`Course::with_post`]).
pub const FENCE: &str = "minecraft:oak_fence";
/// Still water, the courses' one fluid.
pub const WATER: &str = "minecraft:water";
/// The course the banks' floor lies in.
pub const FLOOR: i32 = 10;

/// One generated course over a shape: its blocks, the cell a body starts in,
/// the wall plane across its middle and the extent every cell is asked over.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Course {
    /// The shape the course is drawn from.
    pub shape: Shape,
    /// Every block of the course; every other cell is air.
    pub blocks: BTreeMap<[i32; 3], &'static str>,
    /// The near bank's cell a body starts in.
    pub root: [i32; 3],
    /// The `x` of a plane across the course's middle.
    pub plane: i32,
    /// Inclusive corners of the cells asked.
    pub span: ([i32; 3], [i32; 3]),
}

/// A fixed-seed linear congruential generator: the cases, not a measurement.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self, n: u64) -> i32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) % n) as i32
    }
}

/// **A course of `shape`**: three cells wide over `z` 0..=2, running east from
/// `x = 0`, its lengths drawn from `seed`, in a stone basin that holds its
/// water.
pub fn course(shape: Shape, seed: u64) -> Course {
    let mut r = Lcg(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ shape as u64);
    let near = 2 + r.next(3);
    let mid = match shape {
        Shape::Swim => 3 + r.next(2),
        _ => 1 + r.next(3),
    };
    let far = 2 + r.next(3);
    let mut blocks: BTreeMap<[i32; 3], &'static str> = BTreeMap::new();
    let mut column = |x: i32, from: i32, to: i32, block: &'static str| {
        for y in from..=to {
            for z in 0..=2 {
                blocks.insert([x, y, z], block);
            }
        }
    };
    let bed = match shape {
        Shape::Afloat => FLOOR - 4,
        _ => FLOOR - 2,
    };
    for x in 0..near {
        column(x, bed, FLOOR, STONE);
    }
    for x in near..near + mid {
        match shape {
            Shape::Dry => column(x, bed, FLOOR, STONE),
            Shape::Step => column(x, bed, FLOOR + 1, STONE),
            Shape::WaterSurface | Shape::Afloat | Shape::FlushLedge => {
                column(x, bed, bed, STONE);
                column(x, bed + 1, FLOOR, WATER);
            }
            Shape::Swim => {
                column(x, bed, bed, STONE);
                column(x, bed + 1, FLOOR, WATER);
                if x > near && x < near + mid - 1 {
                    column(x, FLOOR + 1, FLOOR + 4, STONE);
                }
            }
        }
    }
    for x in near + mid..near + mid + far {
        match shape {
            Shape::Dry | Shape::Swim | Shape::Afloat | Shape::FlushLedge => {
                column(x, bed, FLOOR, STONE)
            }
            Shape::Step => column(x, bed, FLOOR + 1, STONE),
            Shape::WaterSurface => {
                column(x, bed, bed, STONE);
                column(x, bed + 1, FLOOR, WATER);
            }
        }
    }
    let end = near + mid + far - 1;
    // A stone basin round the course, to the floor's course: still water stays
    // where the course put it, so the blocks are the whole truth.
    for x in -1..=end + 1 {
        for z in -1..=3 {
            if x == -1 || x == end + 1 || z == -1 || z == 3 {
                for y in bed..=FLOOR {
                    blocks.insert([x, y, z], STONE);
                }
            }
        }
    }
    Course {
        shape,
        blocks,
        root: [0, FLOOR + 1, 1],
        plane: near + mid / 2,
        span: ([0, bed, 0], [end, FLOOR + 4, 2]),
    }
}

impl Course {
    /// The course's world, through the real classifier and nothing else:
    /// geometry only, no horizon, volume or gate.
    pub fn world(&self) -> World {
        let map: BTreeMap<[i32; 3], String> = self
            .blocks
            .iter()
            .map(|(c, b)| (*c, (*b).to_string()))
            .collect();
        World::from_occupancy(
            crate::compiler::assembled::occupancy_of(map, &BTreeSet::new()),
            Premises::geometry_only(),
        )
    }

    /// Every cell of the span, in x, y, z order.
    pub fn cells(&self) -> Vec<[i32; 3]> {
        let (lo, hi) = self.span;
        let mut out = Vec::new();
        for x in lo[0]..=hi[0] {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    out.push([x, y, z]);
                }
            }
        }
        out
    }

    /// **The course with a fence post a body perches on**: an oak fence on
    /// the near bank's floor at `x = 2` in the middle lane, and a stone step
    /// west of it a body climbs onto the post from. The cell over the post is
    /// a standing rest state the walk relation never stands a body in.
    pub fn with_post(mut self) -> Self {
        self.blocks.insert(Self::POST, FENCE);
        self.blocks.insert([1, FLOOR + 1, 1], STONE);
        self
    }

    /// Where [`Course::with_post`] puts its post.
    pub const POST: [i32; 3] = [2, FLOOR + 1, 1];

    /// **Where a body rests in `c`, read off the blocks the course was built
    /// from** and nothing of the engine's: in water, afloat with air over it
    /// and under water otherwise; in air over stone with air over it,
    /// standing; in air over a fence with air over it two courses up, standing
    /// on its top; nowhere else. The courses hold whole stone, still water and
    /// a fence post only, which is what makes these lines the whole rule.
    pub fn rests(&self, c: [i32; 3]) -> Option<RestKind> {
        let at = |c: [i32; 3]| self.blocks.get(&c).copied();
        let up = at([c[0], c[1] + 1, c[2]]);
        match at(c) {
            Some(WATER) if up.is_none() => Some(RestKind::Afloat),
            Some(WATER) => Some(RestKind::Submerged),
            Some(_) => None,
            None if at([c[0], c[1] - 1, c[2]]) == Some(STONE) && up.is_none() => {
                Some(RestKind::Standing)
            }
            None if at([c[0], c[1] - 1, c[2]]) == Some(FENCE)
                && up.is_none()
                && at([c[0], c[1] + 2, c[2]]).is_none() =>
            {
                Some(RestKind::Standing)
            }
            None => None,
        }
    }

    /// Whether a body standing in `c` stands on a fence post's top, read off
    /// the blocks.
    pub fn perched(&self, c: [i32; 3]) -> bool {
        self.blocks.get(&[c[0], c[1] - 1, c[2]]) == Some(&FENCE)
            && self.rests(c) == Some(RestKind::Standing)
    }
}
