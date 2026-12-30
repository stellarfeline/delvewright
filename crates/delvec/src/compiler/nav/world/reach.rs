//! **The reach graph** (spec-0113 §4): where a vanilla body can be in a
//! [`World`], as rest states joined by movements the body simulator
//! ([`delvewright_dsl::metrics::body`]) proves by flying them, tick by tick,
//! over the assembled world with every premise the world carries applied.
//!
//! Nodes are cells, each in the one rest state the world gives it
//! ([`RestKind`]). Edges from a standing cell are the walk relation's
//! ([`World::neighbors_fp`]) and every launch of the launch set (§4.3) that
//! comes to rest somewhere else; from a water cell, the six water cells beside
//! it and every simulated climb out; from a climb cell, the climb's own moves
//! and every simulated let-go. The graph over-approximates where a body can be:
//! a proof that reads it can only turn red where the walk relation was green.
//!
//! **Templates propose, simulation disposes** (§3.3). The launch set from a
//! cell is first flown once over a template world — an endless floor of the
//! launch cell's support class, the launch column's own cells over it, air
//! everywhere else — recording every cell each launch read and what the
//! template held there. A world cell whose cells match a launch's record
//! answers exactly as the template did, so it is credited without a tick; a
//! launch whose record meets anything else is flown over the real world.
//!
//! The work is bounded by the world's own size ([`Ceiling`]) and the bound
//! refused, never truncated ([`DW_REACH_BUDGET`]).

use super::World;
use crate::compiler::nav::world::Ambient;
use crate::compiler::nav::world::body::Footprint;
use delvewright_dsl::metrics::body::{
    self as sim, Aabb, Attributes, CollisionWorld, Fluid, Input, Material, Rules, State, cell_floor,
};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex, OnceLock};

/// The rest state a cell holds a body in (spec-0113 §4.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub enum RestKind {
    /// On a collision top: a floor, a partial block, a fence, wall or gate top.
    Standing,
    /// At the top of water.
    Afloat,
    /// In water with water over it.
    Submerged,
    /// On a climbable the world keeps (spec-0099).
    Holding,
}

/// How one edge of the graph moves a body (spec-0113 §5.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub enum EdgeKind {
    /// Walking or sprinting on the ground, the walk relation's steps included.
    Walk,
    /// Off a ledge without a jump.
    Fall,
    /// With the jump pressed.
    Jump,
    /// Swimming or sinking from water cell to water cell.
    Dive,
    /// On a climbable, or out of water onto a ledge.
    Climb,
    /// Out of the world: into the void, or into the open sea (§4.7).
    Exit,
}

impl EdgeKind {
    /// Every kind, in the order the binding line counts them.
    pub const ALL: [EdgeKind; 6] = [
        EdgeKind::Walk,
        EdgeKind::Fall,
        EdgeKind::Jump,
        EdgeKind::Dive,
        EdgeKind::Climb,
        EdgeKind::Exit,
    ];
}

/// Where the body went at the end of an edge, in words a report can use: the
/// launch's shape and how far it fell, so a refusal reads "a sprint jump
/// north-east up one" rather than a pair of coordinates.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
pub struct Edge {
    /// The rest cell the movement ends in.
    pub to: [i32; 3],
    /// The movement's kind.
    pub kind: EdgeKind,
    /// The facing the launch flew at, whole degrees (`None` for a cell-relation
    /// move).
    pub yaw: Option<i16>,
    /// Whether the launch was sprinting.
    pub sprint: bool,
}

/// **One route a body takes through the reach graph** ([`World::body_route`]):
/// where it starts, and each move as the cell it leaves and the edge it takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodyRoute {
    /// The rest state the route starts in.
    pub start: [i32; 3],
    /// Each move, in order: the cell it leaves and the edge it takes.
    pub moves: Vec<([i32; 3], Edge)>,
}

impl BodyRoute {
    /// The cell the route ends in.
    #[must_use]
    pub fn end(&self) -> [i32; 3] {
        self.moves.last().map_or(self.start, |(_, e)| e.to)
    }

    /// The route in words, cell by cell: `[x, y, z]` then each move as its
    /// kind and shape and the cell it ends in — "`[3, 64, 2]` → a walk →
    /// `[4, 64, 2]` → a sprint jump north up 1 → `[4, 65, 5]`". A route of
    /// more than `limit` moves names its first and last `limit / 2` and
    /// counts the moves between.
    #[must_use]
    pub fn words(&self, world: &World, limit: usize) -> String {
        let step = |(from, e): &([i32; 3], Edge)| {
            format!(
                " → {} → {:?}",
                crate::compiler::nav::leave::movement_words(world, *from, e),
                e.to
            )
        };
        let mut s = format!("{:?}", self.start);
        if self.moves.len() <= limit.max(2) {
            for m in &self.moves {
                s.push_str(&step(m));
            }
        } else {
            let half = (limit / 2).max(1);
            for m in &self.moves[..half] {
                s.push_str(&step(m));
            }
            let skipped = self.moves.len() - 2 * half;
            let resume = &self.moves[self.moves.len() - half..];
            s.push_str(&format!(" → … {skipped} move(s) … → {:?}", resume[0].0));
            for m in resume {
                s.push_str(&step(m));
            }
        }
        s
    }
}

// ---------------------------------------------------------------------------
// The world the simulator reads: a dense snapshot of the assembled world.
// ---------------------------------------------------------------------------

/// A cell's code: bits 0..=4 the collision shape (`0` none, `1..=16` a floor
/// that many sixteenths tall, [`BARRIER`] a fence-class 1.5-block box), bit 5
/// water, bit 6 lava, bit 7 a kept climbable, bits 8..=11 the [`Material`], bit
/// 12 [`TIPS`], bits 28..=31 the [`ARMS`] of a bar, and bits 16..=27 the footprint of a **sieve** ([`super::Floors::sieve`]): one plus
/// its position in [`delvewright_dsl::blockshape::server_footprint_palette`],
/// `0` for a shape that covers its cell.
type Code = u32;
const SHAPE: Code = 0x1f;
const MATERIAL: Code = 0xf00;
const POSTS_SHIFT: u32 = 16;
const POSTS: Code = 0xfff;
/// The arms of an iron bar's or a pane's post toward the bar beside it: the bit
/// that holds each, the step to that neighbour, and the arm's box in the cell
/// as `[x0, z0, x1, z1]`. The server joins two that stand side by side, so a body
/// between them meets one wall and not two posts.
const ARMS: [(Code, [i32; 2], [f64; 4]); 4] = [
    (1 << 28, [0, -1], [0.4375, 0.0, 0.5625, 0.4375]),
    (1 << 29, [0, 1], [0.4375, 0.5625, 0.5625, 1.0]),
    (1 << 30, [-1, 0], [0.0, 0.4375, 0.4375, 0.5625]),
    (1 << 31, [1, 0], [0.5625, 0.4375, 1.0, 0.5625]),
];
/// A fence, wall or gate: a full-width box 1.5 tall. The model carries no
/// post-and-arm geometry, so a barrier is read as its whole cell — more top to
/// land on and less room to squeeze past (stated in `docs/reference/compiler.md`).
const BARRIER: Code = 24;
const WATER: Code = 1 << 5;
const LAVA: Code = 1 << 6;
const CLIMB: Code = 1 << 7;
/// A solid cell whose block tips a body standing on it off
/// ([`super::Floors::tipping`]: a big dripleaf's leaf). Its box stops a body
/// and catches a fall, but no landing on it is a rest ([`landing_cells`]).
const TIPS: Code = 1 << 12;

fn material_code(m: Material) -> Code {
    (match m {
        Material::Plain => 0,
        Material::Ice => 1,
        Material::BlueIce => 2,
        Material::Slime => 3,
        Material::Honey => 4,
        Material::SoulSand => 5,
        Material::Hay => 6,
        Material::Bed => 7,
        Material::Cobweb => 8,
        Material::Climbable => 9,
    }) << 8
}

fn material_of_code(c: Code) -> Material {
    match (c >> 8) & 0xf {
        1 => Material::Ice,
        2 => Material::BlueIce,
        3 => Material::Slime,
        4 => Material::Honey,
        5 => Material::SoulSand,
        6 => Material::Hay,
        7 => Material::Bed,
        8 => Material::Cobweb,
        _ if c & CLIMB != 0 => Material::Climbable,
        _ => Material::Plain,
    }
}

impl World {
    /// The [`ARMS`] of the bar at the sieve cell `c`. Bars standing side by side
    /// in a wall, more than one course high, are joined; every other neighbour a
    /// bar joins is a whole cell, and leaves a post no gap a body fits. One
    /// course laid flat keeps its posts alone: the launches flown would miss the
    /// squares between its arms, and the fall through it is the reading that
    /// hides no pit.
    fn bar_arms(&self, c: [i32; 3]) -> Code {
        static POST: OnceLock<delvewright_dsl::blockshape::Footprint16> = OnceLock::new();
        let post = POST
            .get_or_init(|| delvewright_dsl::blockshape::server_footprint("minecraft:iron_bars"));
        let bar = |c: [i32; 3]| {
            self.solid.contains(&c)
                && self.partial.get(&c).is_none()
                && self.floors.footprints.get(&c) == Some(post)
        };
        let wall = |c: [i32; 3]| bar(c) && [-1, 1].iter().any(|dy| bar([c[0], c[1] + dy, c[2]]));
        if !wall(c) {
            return 0;
        }
        ARMS.iter()
            .filter(|(_, [dx, dz], _)| wall([c[0] + dx, c[1], c[2] + dz]))
            .fold(0, |arms, (arm, ..)| arms | arm)
    }
}

/// A sieve's collision boxes, by footprint position: the footprint's covered
/// sixteenths as rectangles, each row's runs merged down the rows that repeat
/// them, as `[x0, z0, x1, z1]` in blocks inside the cell.
fn posts_of(index: usize) -> &'static [[f64; 4]] {
    static RECTS: OnceLock<Vec<Vec<[f64; 4]>>> = OnceLock::new();
    &RECTS.get_or_init(|| {
        delvewright_dsl::blockshape::server_footprint_palette()
            .iter()
            .map(|fp| {
                let mut out: Vec<[f64; 4]> = Vec::new();
                let mut z = 0;
                while z < 16 {
                    let row = fp[z];
                    let mut z1 = z + 1;
                    while z1 < 16 && fp[z1] == row {
                        z1 += 1;
                    }
                    let mut x = 0;
                    while x < 16 {
                        if row & (1 << x) == 0 {
                            x += 1;
                            continue;
                        }
                        let x0 = x;
                        while x < 16 && row & (1 << x) != 0 {
                            x += 1;
                        }
                        out.push([
                            x0 as f64 / 16.0,
                            z as f64 / 16.0,
                            x as f64 / 16.0,
                            z1 as f64 / 16.0,
                        ]);
                    }
                    z = z1;
                }
                out
            })
            .collect()
    })[index]
}

/// The collision top of a code's shape above its cell floor, in blocks.
fn top_of(c: Code) -> Option<f64> {
    match c & SHAPE {
        0 => None,
        BARRIER => Some(1.5),
        h => Some(f64::from(h) / 16.0),
    }
}

/// What lies outside the snapshot's window.
#[derive(Debug, Clone, Copy, serde::Serialize)]
enum Outside {
    Void,
    Ocean { level: i32, floor_top: i32 },
}

/// A window-long array held in pages, each page **hash-consed and paged**
/// ([`pages`], ADR-0037 §2): every array of one value type in the process
/// holds one copy of a page's values however many arrays hold it, and at most
/// a budget of pages is in memory at once, the rest read back from a scratch
/// file when asked. The quest configurations of one campaign are worlds that
/// differ in a few cells, and every graph a build takes is kept for the
/// build's life, so each keeps its own copy of only the pages those cells lie
/// in; and within one window the open sea, the air over it and the sea floor
/// repeat column after column, so a page of them is held once. Read only by
/// index: what a build emits never depends on which pages are resident.
#[derive(serde::Serialize)]
pub(in crate::compiler::nav) struct Chunked<T> {
    pages: Vec<u32>,
    len: usize,
    _t: std::marker::PhantomData<T>,
}

/// A page of a [`Chunked`] array holds `1 << CHUNK_CELLS_BITS` values.
const CHUNK_CELLS_BITS: u32 = pages::PAGE_BITS;
const CHUNK_CELLS_MASK: usize = (1 << CHUNK_CELLS_BITS) - 1;

impl<T: pages::Paged> Chunked<T> {
    fn new(values: &[T]) -> Chunked<T> {
        let store = T::store();
        Chunked {
            pages: values
                .chunks(1 << CHUNK_CELLS_BITS)
                .map(|v| store.intern(v))
                .collect(),
            len: values.len(),
            _t: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    fn len(&self) -> usize {
        self.len
    }

    /// The value at index `i`.
    #[inline(always)]
    fn get(&self, i: usize) -> T {
        T::store().at(self.pages[i >> CHUNK_CELLS_BITS], i & CHUNK_CELLS_MASK)
    }

    /// The indices at which this array and `other`, of one length, differ —
    /// a page both hold is skipped unread.
    fn differences(&self, other: &Chunked<T>) -> Vec<usize> {
        let store = T::store();
        let mut out = Vec::new();
        for (k, (a, b)) in self.pages.iter().zip(&other.pages).enumerate() {
            if a == b {
                continue;
            }
            let (pa, pb) = (store.page(*a), store.page(*b));
            let n = (self.len - (k << CHUNK_CELLS_BITS)).min(1 << CHUNK_CELLS_BITS);
            for (j, (x, y)) in pa.iter().zip(pb.iter()).take(n).enumerate() {
                if x != y {
                    out.push((k << CHUNK_CELLS_BITS) | j);
                }
            }
        }
        out
    }

    /// How many pages this array holds that `other` does not share.
    #[cfg(test)]
    fn own_chunks(&self, other: &Chunked<T>) -> usize {
        self.pages
            .iter()
            .zip(&other.pages)
            .filter(|(a, b)| a != b)
            .count()
    }
}

/// A dense snapshot of a [`World`] over its window: the built volume grown by
/// [`WINDOW_MARGIN`] (spec-0113 §4.7).
#[derive(serde::Serialize)]
pub(in crate::compiler::nav) struct Dense {
    lo: [i32; 3],
    dims: [i32; 3],
    cells: Chunked<Code>,
    outside: Outside,
    /// Whether any cell holds water, lava or a cobweb, here or outside.
    wet: bool,
}

/// **The reach window round the modelled cells `lo..=hi`** (spec-0113 §4.7):
/// [`WINDOW_MARGIN`] cells out in x and z, two courses under, [`WINDOW_OVER`]
/// over, under an ocean (`sea` = the floor's top and the level) down to the
/// sea floor and over the level, and the top rounded up to a course one under
/// a multiple of [`WINDOW_TOP_STEP`]: every cell over the modelled ones holds
/// what a cell over the window holds, so the rounding answers nothing
/// differently, and two worlds whose tallest blocks differ by a few courses
/// share a window, and so a lineage and a node bank. One rule, read by the
/// snapshot ([`Dense`]) and by the cost the engine states before the proofs
/// run (`compiler::cost`, ADR-0037 §3).
pub(crate) fn window_box(
    mut lo: [i32; 3],
    mut hi: [i32; 3],
    sea: Option<(i32, i32)>,
) -> ([i32; 3], [i32; 3]) {
    lo[0] -= WINDOW_MARGIN;
    lo[2] -= WINDOW_MARGIN;
    hi[0] += WINDOW_MARGIN;
    hi[2] += WINDOW_MARGIN;
    hi[1] += WINDOW_OVER;
    lo[1] -= 2;
    if let Some((floor_top, level)) = sea {
        lo[1] = lo[1].min(floor_top);
        hi[1] = hi[1].max(level + WINDOW_OVER);
    }
    hi[1] |= WINDOW_TOP_STEP - 1;
    (lo, hi)
}

/// The reach chunk's side ([`chunks::SIDE`]), for the cost stated before the
/// proofs run.
pub(crate) fn chunk_side() -> i32 {
    chunks::SIDE
}

/// The most cell-relation moves out of one node: the walk and the fall to
/// the eight columns round a cell at three heights, two climb moves, six
/// dives.
const CELL_MOVES: usize = 8 * 3 + 2 + 6;

/// How many launches the shipped launch set flies out of a standing node, and
/// the most cell-relation moves beside them ([`CELL_MOVES`]): the most edges a
/// node's list can hold.
pub(crate) fn edges_per_node_at_most() -> usize {
    launch_set(false, FACING_STEP_DEG, &[-1.0, 0.0, 1.0]).len() + CELL_MOVES
}

/// **The reach graph's scratch files for one world, bounded** (ADR-0037 §3):
/// what the files hold for a graph over one world whose closure reached every
/// rest candidate with every edge its envelope allows — the figure the cost
/// states per configuration (`compiler::cost`), never measured.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScratchBound {
    /// The snapshot's pages: every page of the window's two arrays, once.
    pub snapshot: usize,
    /// The node tables: an entry per candidate in each of the two, the
    /// cell-relation edges in one and every edge in the other.
    pub tables: usize,
    /// One closure's successor and predecessor lists, a record per edge in
    /// each, and one chunk's records once more (a chunk rewritten whole takes
    /// its room before its pieces free).
    pub lists: usize,
    /// The bank's file: the cap the build sets on what the banks keep
    /// (`set_bank_cap`), the graph's own tables and lists — a variant past it
    /// is not kept, and the next world that asks re-flies the node.
    pub bank: usize,
}

impl ScratchBound {
    /// The four terms summed.
    pub fn total(&self) -> usize {
        self.snapshot
            .saturating_add(self.tables)
            .saturating_add(self.lists)
            .saturating_add(self.bank)
    }
}

/// What the reach scratch bound is computed from ([`scratch_bound_of`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScratchInputs {
    /// Rest candidates over the window, and their edges at most, in all
    /// and in the fullest reach chunk (the rest census).
    pub states: usize,
    pub items: usize,
    pub chunk_items: usize,
    /// The window's cells.
    pub cells: usize,
}

/// The bound for one world from `i` ([`ScratchBound`]).
pub(crate) fn scratch_bound_of(i: ScratchInputs) -> ScratchBound {
    let ScratchInputs {
        states,
        items,
        chunk_items,
        cells,
    } = i;
    let snapshot = cells
        .div_ceil(pages::PAGE_CELLS)
        .saturating_mul(pages::PAGE_CELLS * pages::CELL_BYTES);
    let cell_moves = items.min(states.saturating_mul(CELL_MOVES));
    let tables = (2 * states)
        .saturating_mul(chunks::TABLE_ENTRY)
        .saturating_add(
            items
                .saturating_add(cell_moves)
                .saturating_mul(chunks::TABLE_EDGE),
        );
    let lists = items
        .saturating_add(chunk_items)
        .saturating_mul(chunks::SUCC_RECORD + chunks::PRED_RECORD);
    let bank = tables.saturating_add(lists);
    ScratchBound {
        snapshot,
        tables,
        lists,
        bank,
    }
}

/// The lists' working set when nothing has been decoded yet, and the most a
/// reach chunk `height` cells tall can decode to when every cell of it is a
/// node with `edges` edges ([`chunks`]).
pub(crate) fn lists_floor_and_bound(height: usize, edges: usize) -> (usize, usize) {
    (
        chunks::floor(),
        chunks::chunk_bound((chunks::SIDE as usize).pow(2) * height, edges),
    )
}

/// The most a reach chunk of `states` nodes holding `items` edges in all
/// decodes to ([`chunks::decoded_bound`]): the cost's bound over the rest
/// census (`compiler::cost`).
pub(crate) fn lists_bound_of(states: usize, items: usize) -> usize {
    chunks::decoded_bound(states, items)
}

/// **How far a launch lands from its cell, horizontally, in columns**: the
/// farthest arc flown is a sprint jump at `3.63` cells and a fall drifts under
/// `4.5` ([`WINDOW_MARGIN`]), so a landing cell lies within this many columns
/// of the launch cell in `x` and in `z`. The cost's envelope (`compiler::cost`):
/// a node's distinct edges are at most the rest cells within it.
pub(crate) const LAUNCH_REACH: i32 = 5;
const _: () = assert!(LAUNCH_REACH <= WINDOW_MARGIN);

/// The snapshot's need for a window `height` cells tall ([`pages::need_for`]).
pub(crate) fn snapshot_need_for(height: usize) -> usize {
    pages::need_for(height, chunks::SIDE as usize)
}

/// How far the window reaches past the built volume, horizontally: past the
/// farthest arc a launch flies (a sprint jump carries `3.63`, a fall drifts
/// under `4.5`), so a body that leaves the window has left the content.
const WINDOW_MARGIN: i32 = 8;
/// How far the window reaches over the highest modelled cell, at least.
const WINDOW_OVER: i32 = 6;
/// The window's top is the course one under a multiple of this.
const WINDOW_TOP_STEP: i32 = 16;

impl Dense {
    fn of(world: &World) -> Dense {
        let mut lo = [i32::MAX; 3];
        let mut hi = [i32::MIN; 3];
        let mut note = |c: [i32; 3]| {
            for i in 0..3 {
                lo[i] = lo[i].min(c[i]);
                hi[i] = hi[i].max(c[i]);
            }
        };
        // The window is the modelled cells' extent, never the premises': two
        // views of one world (one with its campaign's premises, one with
        // geometry alone) share a window, and so a lineage. Under an ocean the
        // placed pieces' boxes join it, because they decide where the sea is.
        if matches!(world.ambient, Ambient::Ocean(_)) {
            for (_, (a, b)) in &world.built {
                note(*a);
                note(*b);
            }
        }
        for set in [
            &world.solid,
            &world.tall,
            &world.use_gates,
            &world.flooded,
            &world.standing.drained,
        ] {
            for c in set.iter() {
                note(c);
            }
        }
        for c in world.climb.iter() {
            note(c);
        }
        let outside = match &world.ambient {
            Ambient::Void => Outside::Void,
            Ambient::Ocean(sea) => Outside::Ocean {
                level: sea.level,
                floor_top: sea.floor_top,
            },
        };
        if lo[0] == i32::MAX {
            return Dense {
                lo: [0; 3],
                dims: [0; 3],
                cells: Chunked::new(&[]),
                outside,
                wet: matches!(outside, Outside::Ocean { .. }),
            };
        }
        let sea = match outside {
            Outside::Ocean { floor_top, level } => Some((floor_top, level)),
            Outside::Void => None,
        };
        let (lo, hi) = window_box(lo, hi, sea);
        let dims = [hi[0] - lo[0] + 1, hi[1] - lo[1] + 1, hi[2] - lo[2] + 1];
        let n = dims.iter().map(|d| *d as usize).product();
        // The snapshot's resident budget holds this window's 3 x 3 rings.
        pages::window(dims[1] as usize, chunks::SIDE as usize);
        let mut d = Dense {
            lo,
            dims,
            cells: Chunked::new(&[]),
            outside,
            wet: matches!(outside, Outside::Ocean { .. })
                || !world.flooded.is_empty()
                || world.material.iter().any(|(_, m)| *m == Material::Cobweb),
        };
        let mut cells: Vec<Code> = vec![0; n];
        // The ambient first, outside every placed piece; then the model's own
        // cells, which win wherever they are.
        if let Outside::Ocean { level, floor_top } = outside {
            let mut built = vec![false; n];
            for (_, (a, b)) in &world.built {
                for x in a[0].min(b[0])..=a[0].max(b[0]) {
                    for y in a[1].min(b[1])..=a[1].max(b[1]) {
                        for z in a[2].min(b[2])..=a[2].max(b[2]) {
                            if let Some(i) = d.index([x, y, z]) {
                                built[i] = true;
                            }
                        }
                    }
                }
            }
            for x in lo[0]..=hi[0] {
                for z in lo[2]..=hi[2] {
                    for y in lo[1]..=hi[1] {
                        let i = d.index([x, y, z]).expect("inside");
                        if built[i] {
                            continue;
                        }
                        cells[i] = if y <= floor_top {
                            16
                        } else if y <= level {
                            WATER
                        } else {
                            0
                        };
                    }
                }
            }
        }
        let mut set = |c: [i32; 3], f: &dyn Fn(Code) -> Code| {
            if let Some(i) = d.index(c) {
                cells[i] = f(cells[i]);
            }
        };
        for c in world.standing.drained.iter() {
            set(c, &|_| 0);
        }
        for c in world.solid.iter() {
            let top = world.partial.get(&c).copied().unwrap_or(16) as Code;
            set(c, &|_| top.max(1));
        }
        for c in world.floors.tipping.iter() {
            if world.solid.contains(c) {
                set(*c, &|v| v | TIPS);
            }
        }
        for c in world.tall.iter().chain(world.use_gates.iter()) {
            set(c, &|_| BARRIER);
        }
        for c in world.flooded.iter() {
            let lava = world.lava.contains(&c);
            set(c, &|_| if lava { LAVA } else { WATER });
        }
        for c in world.climb.iter() {
            set(c, &|v| (v & !SHAPE) | CLIMB);
        }
        for (c, m) in world.material.iter() {
            let m = material_code(*m);
            set(c, &|v| (v & !MATERIAL) | m);
        }
        // A sieve is read at its posts (main's floor rule, the nav model's
        // `Floors`): a body over it falls between them and one walking into it
        // meets them. A cell some later pass turned into a barrier or a fluid
        // is that instead.
        for c in world.floors.sieve.iter() {
            let Some(fp) = world.floors.footprints.get(c) else {
                continue;
            };
            let index = delvewright_dsl::blockshape::server_footprint_index(fp)
                .expect("a sieve's footprint is one the server holds");
            set(*c, &|v| {
                if v & SHAPE == 0 || v & SHAPE == BARRIER || v & (WATER | LAVA) != 0 {
                    v
                } else {
                    v | ((index as Code + 1) << POSTS_SHIFT)
                }
            });
        }
        for c in world.floors.sieve.iter() {
            let arms = world.bar_arms(*c);
            set(*c, &|v| if v >> POSTS_SHIFT == 0 { v } else { v | arms });
        }
        // An open door's or trapdoor's leaf ([`super::Floors::leaves`]) is no
        // collision class: the cell relation asks it of every crossing
        // ([`World::leaf_stopping`]), and the simulator meets it here, from
        // the same reading. Where the leaf stops a crossing of its panel's face
        // for this view's body ([`delvewright_dsl::blockshape::Leaf::stops_crossing`],
        // with the view's use of a leaf a hand opens), its cell holds the open
        // panel, the whole cell high, as a sieve's posts are held; where it
        // stops none, the cell stays clear. A shut leaf is a gate or a solid
        // cell already.
        for (c, l) in world.floors.leaves.iter() {
            if !l.open {
                continue;
            }
            let full_80 = i64::from(delvewright_dsl::blockshape::FULL_HEIGHT_16) * 5;
            if !l.stops_crossing(l.panel, 0, full_80, world.floors.leaf_use, false) {
                continue;
            }
            let index = delvewright_dsl::blockshape::server_footprint_index(
                &delvewright_dsl::blockshape::panel_footprint(l.panel),
            )
            .expect("an open leaf's panel is a footprint the server holds");
            set(*c, &|v| {
                if v & SHAPE != 0 || v & (WATER | LAVA) != 0 {
                    v
                } else {
                    v | 16 | ((index as Code + 1) << POSTS_SHIFT)
                }
            });
        }
        d.cells = Chunked::new(&cells);
        d
    }

    #[inline]
    fn index(&self, c: [i32; 3]) -> Option<usize> {
        let x = c[0].wrapping_sub(self.lo[0]) as u32;
        let y = c[1].wrapping_sub(self.lo[1]) as u32;
        let z = c[2].wrapping_sub(self.lo[2]) as u32;
        if x < self.dims[0] as u32 && y < self.dims[1] as u32 && z < self.dims[2] as u32 {
            Some(
                ((x as usize * self.dims[2] as usize) + z as usize) * self.dims[1] as usize
                    + y as usize,
            )
        } else {
            None
        }
    }

    #[inline]
    fn code(&self, c: [i32; 3]) -> Code {
        match self.index(c) {
            Some(i) => self.cells.get(i),
            None => match self.outside {
                Outside::Void => 0,
                Outside::Ocean { level, floor_top } => {
                    if c[1] <= floor_top {
                        16
                    } else if c[1] <= level {
                        WATER
                    } else {
                        0
                    }
                }
            },
        }
    }

    /// Whether `c` lies on the window's horizontal rim.
    fn on_rim(&self, c: [i32; 3]) -> bool {
        self.dims[0] > 0
            && (c[0] <= self.lo[0]
                || c[2] <= self.lo[2]
                || c[0] >= self.lo[0] + self.dims[0] - 1
                || c[2] >= self.lo[2] + self.dims[2] - 1)
    }

    fn inside(&self, c: [i32; 3]) -> bool {
        self.index(c).is_some()
    }

    /// The cell at window index `i` ([`Dense::index`]'s inverse).
    fn coords(&self, i: usize) -> [i32; 3] {
        let (dy, dz) = (self.dims[1] as usize, self.dims[2] as usize);
        [
            self.lo[0] + (i / dy / dz) as i32,
            self.lo[1] + (i % dy) as i32,
            self.lo[2] + ((i / dy) % dz) as i32,
        ]
    }

    fn bottom(&self) -> i32 {
        self.lo[1]
    }
}

/// Anything the launch procedure reads cells through: a world's snapshot, the
/// template, or a recorder around either.
trait Codes {
    fn code(&self, c: [i32; 3]) -> Code;
    /// Whether any cell can hold water, lava or a cobweb.
    fn wet(&self) -> bool;
}

impl Codes for Dense {
    fn code(&self, c: [i32; 3]) -> Code {
        Dense::code(self, c)
    }
    fn wet(&self) -> bool {
        self.wet
    }
}

/// [`Codes`] as the simulator's [`CollisionWorld`].
struct Sim<'a, C: Codes + ?Sized>(&'a C);

impl<C: Codes + ?Sized> CollisionWorld for Sim<'_, C> {
    #[inline]
    fn shapes(&self, c: [i32; 3], out: &mut Vec<Aabb>) {
        let code = self.0.code(c);
        if let Some(top) = top_of(code) {
            let (x, y, z) = (f64::from(c[0]), f64::from(c[1]), f64::from(c[2]));
            match (code >> POSTS_SHIFT) & POSTS {
                0 => out.push(Aabb::new(x, y, z, x + 1.0, y + top, z + 1.0)),
                p => {
                    let arms = ARMS.iter().filter(|(arm, ..)| code & arm != 0);
                    let posts = posts_of(p as usize - 1).iter();
                    for r in posts.chain(arms.map(|(.., r)| r)) {
                        out.push(Aabb::new(
                            x + r[0],
                            y,
                            z + r[1],
                            x + r[2],
                            y + top,
                            z + r[3],
                        ));
                    }
                }
            }
        }
    }
    #[inline]
    fn material(&self, c: [i32; 3]) -> Material {
        material_of_code(self.0.code(c))
    }
    fn may_hold_fluid_or_web(&self) -> bool {
        self.0.wet()
    }
    fn fluid(&self, c: [i32; 3]) -> Option<Fluid> {
        let v = self.0.code(c);
        if v & WATER != 0 {
            Some(Fluid::SOURCE_WATER)
        } else if v & LAVA != 0 {
            Some(Fluid {
                lava: true,
                ..Fluid::SOURCE_WATER
            })
        } else {
            None
        }
    }
}

/// The cells round a launch cell a launch's start reads — its support and
/// every cell its box overhangs at an edge position — copied once per node
/// out of `inner`, so a node's thousands of edge positions read an array; a
/// cell outside the box is read through `inner`.
struct NearStart<'a, C: Codes + ?Sized> {
    inner: &'a C,
    codes: [Code; 45],
    /// Set when a read fell outside the box.
    escaped: std::cell::Cell<bool>,
}

impl<'a, C: Codes + ?Sized> NearStart<'a, C> {
    #[inline]
    fn slot(c: [i32; 3]) -> Option<usize> {
        let (x, y, z) = (c[0] + 1, c[1] + 2, c[2] + 1);
        ((0..3).contains(&x) && (0..5).contains(&y) && (0..3).contains(&z))
            .then(|| ((x * 3 + z) * 5 + y) as usize)
    }

    fn new(inner: &'a C) -> Self {
        let mut codes = [0; 45];
        for x in -1..=1 {
            for z in -1..=1 {
                for y in -2..=2 {
                    let i = Self::slot([x, y, z]).expect("inside");
                    codes[i] = inner.code([x, y, z]);
                }
            }
        }
        NearStart {
            inner,
            codes,
            escaped: std::cell::Cell::new(false),
        }
    }
}

impl<C: Codes + ?Sized> Codes for NearStart<'_, C> {
    #[inline]
    fn code(&self, c: [i32; 3]) -> Code {
        match Self::slot(c) {
            Some(i) => self.codes[i],
            None => {
                self.escaped.set(true);
                self.inner.code(c)
            }
        }
    }
    fn wet(&self) -> bool {
        self.inner.wet()
    }
}

/// The edge positions found from a node whose [`NearStart`] cells hold
/// `codes`, by direction: shared by every node with those codes, since an
/// edge position read only inside the box is a function of them alone. At
/// most [`EDGE_TABLES`] tables are kept; past that a node keeps its own.
type EdgeTable = std::sync::RwLock<
    HashMap<(u64, u64), Option<[f64; 3]>, std::hash::BuildHasherDefault<flights::Mix>>,
>;

const EDGE_TABLES: usize = 4096;

/// The edge tables of a process, by the codes their nodes hold.
type EdgeTables = std::sync::RwLock<HashMap<[Code; 45], Arc<EdgeTable>>>;

/// How a node finds the shared table for its codes: [`shared_edges`] in
/// every build; a test hands another to reach the node-local path.
type FindEdges<'f> = &'f (dyn Fn(&[Code; 45]) -> Option<Arc<EdgeTable>> + Sync);

fn shared_edges(codes: &[Code; 45]) -> Option<Arc<EdgeTable>> {
    static T: OnceLock<EdgeTables> = OnceLock::new();
    edges_in(T.get_or_init(Default::default), EDGE_TABLES, codes)
}

/// The table for `codes` in `tables`, made if there is room for it: at most
/// `cap` tables are kept, and past that `None` (the node keeps its own).
fn edges_in(tables: &EdgeTables, cap: usize, codes: &[Code; 45]) -> Option<Arc<EdgeTable>> {
    if let Some(e) = tables.read().expect("edge tables").get(codes) {
        return Some(Arc::clone(e));
    }
    let mut w = tables.write().expect("edge tables");
    if w.len() >= cap && !w.contains_key(codes) {
        return None;
    }
    Some(Arc::clone(w.entry(*codes).or_default()))
}

/// The template world of one launch class: an endless floor of `support` at
/// `y = -1`, the launch column `column` at `x = z = 0`, air everywhere else.
#[derive(serde::Serialize)]
struct Template {
    support: Code,
    column: [Code; COLUMN],
}

/// How many cells of the launch column a launch class carries: the feet cell
/// and three over it, the room a jump's arc uses.
const COLUMN: usize = 4;

impl Codes for Template {
    fn wet(&self) -> bool {
        [self.support]
            .iter()
            .chain(&self.column)
            .any(|v| v & (WATER | LAVA) != 0 || (v >> 8) & 0xf == 8)
    }
    fn code(&self, c: [i32; 3]) -> Code {
        if c[1] == -1 {
            self.support
        } else if c[0] == 0 && c[2] == 0 && (0..COLUMN as i32).contains(&c[1]) {
            self.column[c[1] as usize]
        } else {
            0
        }
    }
}

/// A [`Codes`] that writes down every cell it is asked about.
struct Recorder<'a, C: Codes> {
    inner: &'a C,
    seen: std::cell::RefCell<Vec<[i32; 3]>>,
}

impl<C: Codes> Codes for Recorder<'_, C> {
    fn wet(&self) -> bool {
        self.inner.wet()
    }
    fn code(&self, c: [i32; 3]) -> Code {
        self.seen.borrow_mut().push(c);
        self.inner.code(c)
    }
}

#[cfg(test)]
thread_local! {
    /// The flight memo's answers on this thread: kept flights taken, and
    /// kept flights refused (another floor, a volume near).
    static MEMO_ANSWERS: std::cell::Cell<(u64, u64)> = const { std::cell::Cell::new((0, 0)) };
}

/// The window round a launch cell, read relative to it (the template's origin
/// put at `at`), noting every window cell it reads in `track` ([`bank`]), and
/// **answered from a slot after the first read**: a node's thousands of
/// launches, and every flight-memo walk among them, read the same few hundred
/// cells over and over, and the snapshot does not change under one expansion,
/// so a cell's code is read from the snapshot once per expansion and from its
/// slot after ([`flights::near_slot`]; a cell further off is read through the
/// snapshot every time). What the bank records is what it was without the
/// slots: a cell is noted the first time each run asks for it ([`Local::code`],
/// [`Local::next_run`]), and a read a slot answers still grows the run's and
/// the scope's box by the cell. A read that notes nothing ([`Local::peek`]) is
/// the flight memo's walk, which reads the same slots and leaves no mark.
pub(super) struct Local<'a> {
    dense: &'a Dense,
    at: [i32; 3],
    track: Option<&'a bank::Track<'a>>,
    /// Per near slot, the expansion the cell was read for and its code: what
    /// a walk reads, kept apart from `noted` so a walk touches less.
    codes: Vec<std::cell::Cell<(u32, Code)>>,
    /// Per near slot, the run the cell was last noted in (`0`: not yet in
    /// this expansion) and its window index ([`NO_INDEX`] outside it).
    noted: Vec<std::cell::Cell<(u32, u32)>>,
    /// This expansion's stamp: a slot carrying it holds this node's reading.
    node: u32,
    /// The current run's stamp: a slot carrying it was noted this run.
    run: std::cell::Cell<u32>,
}

/// The window index of a cell outside the window.
const NO_INDEX: u32 = u32::MAX;

/// A thread's slots for [`Local`], with the stamp of the last run.
type LocalSlots = (
    u32,
    Vec<std::cell::Cell<(u32, Code)>>,
    Vec<std::cell::Cell<(u32, u32)>>,
);

thread_local! {
    static LOCAL: std::cell::RefCell<LocalSlots> = const { std::cell::RefCell::new((0, Vec::new(), Vec::new())) };
}

/// The next stamp on this thread; the slots are wiped when it wraps.
fn next_stamp(
    codes: &[std::cell::Cell<(u32, Code)>],
    noted: &[std::cell::Cell<(u32, u32)>],
) -> u32 {
    LOCAL.with(|l| {
        let mut l = l.borrow_mut();
        l.0 = l.0.wrapping_add(1);
        if l.0 == 0 {
            for s in codes {
                s.set((0, 0));
            }
            for s in noted {
                s.set((0, 0));
            }
            l.0 = 1;
        }
        l.0
    })
}

impl<'a> Local<'a> {
    fn new(dense: &'a Dense, at: [i32; 3], track: Option<&'a bank::Track<'a>>) -> Self {
        let (codes, noted) = LOCAL.with(|l| {
            let mut l = l.borrow_mut();
            let mut codes = std::mem::take(&mut l.1);
            let mut noted = std::mem::take(&mut l.2);
            if codes.is_empty() {
                codes = vec![std::cell::Cell::new((0, 0)); flights::NEAR_SLOTS];
                noted = vec![std::cell::Cell::new((0, 0)); flights::NEAR_SLOTS];
            }
            (codes, noted)
        });
        let node = next_stamp(&codes, &noted);
        let local = Local {
            dense,
            at,
            track,
            codes,
            noted,
            node,
            run: std::cell::Cell::new(0),
        };
        local.next_run();
        local
    }

    /// Note no later read as noted before: each cell is noted again the
    /// first time a run asks for it, so a run notes every cell it reads
    /// whatever the runs before it read. The slots' codes stay.
    fn next_run(&self) {
        self.run.set(next_stamp(&self.codes, &self.noted));
    }

    /// The window cell `c` lies in, and its code, read from the snapshot.
    #[inline(always)]
    fn read(&self, a: [i32; 3]) -> (u32, Code) {
        match self.dense.index(a) {
            Some(i) => (i as u32, self.dense.cells.get(i)),
            None => (NO_INDEX, self.dense.code(a)),
        }
    }

    /// Note the cell `a` at window index `index` as read by this run: the
    /// window cell as read, a cell past the window into the run's box.
    #[inline(always)]
    fn note(&self, index: u32, a: [i32; 3]) {
        if let Some(t) = self.track {
            if index == NO_INDEX {
                t.extend((a, a));
            } else {
                t.note(index as usize, a);
            }
        }
    }

    /// `c`'s code, noting nothing: a slot's answer, else the snapshot's,
    /// kept in the slot for the expansion.
    #[inline(always)]
    pub(super) fn peek(&self, c: [i32; 3]) -> Code {
        let Some(s) = flights::near_slot(c) else {
            let a = [c[0] + self.at[0], c[1] + self.at[1], c[2] + self.at[2]];
            return self.read(a).1;
        };
        let (node, code) = self.codes[s].get();
        if node == self.node {
            return code;
        }
        let a = [c[0] + self.at[0], c[1] + self.at[1], c[2] + self.at[2]];
        let (index, code) = self.read(a);
        self.codes[s].set((self.node, code));
        self.noted[s].set((0, index));
        code
    }
}

impl Drop for Local<'_> {
    fn drop(&mut self) {
        let codes = std::mem::take(&mut self.codes);
        let noted = std::mem::take(&mut self.noted);
        LOCAL.with(|l| {
            let mut l = l.borrow_mut();
            l.1 = codes;
            l.2 = noted;
        });
    }
}

impl Codes for Local<'_> {
    fn wet(&self) -> bool {
        self.dense.wet
    }
    /// `c`'s code, noted as read: the first time this run asks for a cell it
    /// is noted as the snapshot read notes it, and every later time the
    /// run's box grows by it.
    #[inline(always)]
    fn code(&self, c: [i32; 3]) -> Code {
        let a = [c[0] + self.at[0], c[1] + self.at[1], c[2] + self.at[2]];
        let Some(s) = flights::near_slot(c) else {
            let (index, code) = self.read(a);
            self.note(index, a);
            return code;
        };
        let (node, code) = self.codes[s].get();
        if node == self.node {
            let (run, index) = self.noted[s].get();
            if run == self.run.get() {
                if let Some(t) = self.track {
                    t.extend((a, a));
                }
            } else {
                self.note(index, a);
                self.noted[s].set((self.run.get(), index));
            }
            return code;
        }
        let (index, code) = self.read(a);
        self.note(index, a);
        self.codes[s].set((self.node, code));
        self.noted[s].set((self.run.get(), index));
        code
    }
}

// ---------------------------------------------------------------------------
// The launch set (spec-0113 §4.3).
// ---------------------------------------------------------------------------

/// The facing step, in degrees (spec-0113 §4.3: one degree, through the
/// game's own sine table).
pub const FACING_STEP_DEG: f64 = 1.0;

/// The facings a water node's climbs out are flown at ([`World::climb_out`]):
/// every sixteenth of a turn.
const CLIMB_OUT_FACINGS: u32 = 16;

/// The heights in its cell a water node's climbs out start from
/// ([`World::climb_out`]): its foot and its top.
const CLIMB_OUT_LIFTS: [f64; 2] = [0.05, 0.6];

/// How a launch leaves its cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
enum Mode {
    /// From the cell centre (a climb's: at rest), the jump pressed on tick
    /// `press` (`None`: never).
    Approach { press: Option<u8> },
    /// From the furthest supported position toward the exit edge at a
    /// saturated sprint: the jump pressed on tick `0` (the last supported tick)
    /// or `1` (the lagged `onGround` tick), or never.
    Edge { press: Option<u8> },
    /// From the furthest supported position at a walk, never jumping.
    WalkOff,
    /// From the furthest supported position at rest, tipping off it.
    Creep,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Launch {
    yaw: f64,
    strafe: f64,
    mode: Mode,
    /// The saturated velocity of the launch's input.
    vel: [f64; 3],
    /// The horizontal directions the launch can carry a body in: bit 0 `+x`,
    /// 1 `-x`, 2 `+z`, 3 `-z`. Every horizontal push a launch gets is along its
    /// facing (the sprint jump's boost) or its input (the run-up and the
    /// acceleration), and a collision only zeroes a component, so a component
    /// neither has positive never becomes positive.
    signs: u8,
}

/// The horizontal directions the vectors `vs` push a body in ([`Launch::signs`]).
fn signs_of(vs: &[[f64; 2]]) -> u8 {
    let mut s = 0u8;
    for v in vs {
        if v[0] > 1e-12 {
            s |= 1;
        }
        if v[0] < -1e-12 {
            s |= 2;
        }
        if v[1] > 1e-12 {
            s |= 4;
        }
        if v[1] < -1e-12 {
            s |= 8;
        }
    }
    s
}

/// Which launches a node's open envelope asks for: bit `(rx + 1) * 3 + (rz + 1)`
/// set when some open cell needs a carry of sign `rx` along `x` and `rz` along
/// `z` (`0`: either). `0` asks for none; [`ALL_QUADRANTS`] for every launch.
type Quadrants = u16;
const ALL_QUADRANTS: Quadrants = 0x1ff;

fn quadrant_bit(rx: i32, rz: i32) -> Quadrants {
    1 << ((rx + 1) * 3 + (rz + 1))
}

impl Launch {
    /// Whether this launch can carry a body toward a cell needing `rx`, `rz`.
    fn serves(&self, q: Quadrants) -> bool {
        if q == ALL_QUADRANTS {
            return true;
        }
        (0..9).any(|i| {
            if q & (1 << i) == 0 {
                return false;
            }
            let (rx, rz) = (i / 3 - 1, i % 3 - 1);
            let x = match rx {
                1 => self.signs & 1 != 0,
                -1 => self.signs & 2 != 0,
                _ => true,
            };
            let z = match rz {
                1 => self.signs & 4 != 0,
                -1 => self.signs & 8 != 0,
                _ => true,
            };
            x && z
        })
    }
}

/// The launch set (spec-0113 §4.3), at a facing step of `step` degrees and the
/// strafe values `strafes`. From a standing cell, at each facing: from the
/// furthest supported position toward the exit edge, a saturated sprint with
/// the jump pressed on the last supported tick or on the lagged one, or never
/// (sprinting off); a walk off; and a tip off from rest — walking off at its
/// fastest and its slowest. From a climb, a push off at each facing from rest.
fn launch_set(holding: bool, step: f64, strafes: &[f64]) -> Vec<Launch> {
    let mut out = Vec::new();
    let n = (360.0 / step).round() as i32;
    for k in 0..n {
        let yaw = f64::from(k) * step - 180.0;
        for &strafe in strafes {
            let vel = |sprint: bool| {
                saturated(&Input {
                    forward: 1,
                    strafe,
                    jump: false,
                    sprint,
                    sneak: false,
                    yaw,
                    magnitude: 1.0,
                })
            };
            let (run, walk) = (vel(true), vel(false));
            let r = (yaw as f32) * (std::f32::consts::PI / 180.0);
            let facing = [-f64::from(r.sin()), f64::from(r.cos())];
            let signs = signs_of(&[facing, [run[0], run[2]], [walk[0], walk[2]]]);
            let mut push = |mode: Mode, vel: [f64; 3]| {
                out.push(Launch {
                    yaw,
                    strafe,
                    mode,
                    vel,
                    signs,
                })
            };
            if holding {
                push(Mode::Approach { press: None }, run);
                continue;
            }
            for press in [Some(0), Some(1), None] {
                push(Mode::Edge { press }, run);
            }
            push(Mode::WalkOff, walk);
            push(Mode::Creep, walk);
        }
    }
    out
}

/// [`launch_set`] at `params`, built once per process.
fn shared_launch_set(holding: bool, params: &ReachParams) -> Arc<Vec<Launch>> {
    type Sets = Mutex<HashMap<(bool, String), Arc<Vec<Launch>>>>;
    static MEMO: OnceLock<Sets> = OnceLock::new();
    let memo = MEMO.get_or_init(|| Mutex::new(HashMap::new()));
    let key = (
        holding,
        format!("{}:{:?}", params.facing_step, params.strafes),
    );
    if let Some(l) = memo.lock().expect("memo").get(&key) {
        return Arc::clone(l);
    }
    let l = Arc::new(launch_set(holding, params.facing_step, &params.strafes));
    memo.lock()
        .expect("memo")
        .entry(key)
        .or_insert_with(|| Arc::clone(&l))
        .clone()
}

/// The parameters a graph is built at: the facing step and strafe values
/// (§4.3; the convergence test builds a finer graph beside the shipped one),
/// and whether every fall is survivable (§4.2).
#[derive(Debug, Clone, PartialEq)]
pub struct ReachParams {
    /// Degrees between facings.
    pub facing_step: f64,
    /// The strafe inputs taken at each facing.
    pub strafes: Vec<f64>,
    /// Whether no fall kills (a kit reduces fall damage, §4.2).
    pub unbounded_fall: bool,
    /// The work past which a closure is refused rather than finished
    /// (`DW1042`): launches simulated plus template arcs credited. `None` is
    /// the world's own ceiling ([`Ceiling`]); a test lowers it to make a
    /// partial closure.
    pub budget: Option<u64>,
}

impl ReachParams {
    /// The shipped launch set: every degree, strafe `−1`, `0`, `+1`.
    pub fn shipped(unbounded_fall: bool) -> ReachParams {
        ReachParams {
            facing_step: FACING_STEP_DEG,
            strafes: vec![-1.0, 0.0, 1.0],
            unbounded_fall,
            budget: None,
        }
    }

    /// The most work one node of the graph can be charged in one closure:
    /// every launch of the larger launch set (a standing node's, or a holding
    /// node's), or a water node's climbs out — whichever is more. Each launch
    /// is either flown or credited as one member of one template arc, and a
    /// closure flies a node's launches once.
    fn per_node(&self) -> u64 {
        let launches = shared_launch_set(false, self)
            .len()
            .max(shared_launch_set(true, self).len());
        let climbs = CLIMB_OUT_FACINGS as usize * CLIMB_OUT_LIFTS.len();
        launches.max(climbs) as u64
    }

    fn key(&self) -> String {
        format!(
            "{}:{:?}:{}",
            self.facing_step, self.strafes, self.unbounded_fall
        )
    }
}

/// What one launch did.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
enum Outcome {
    /// Nothing new: it came back to rest in its own cell, or never settled.
    Nowhere,
    /// It died: a lethal fall, lava, or (over the real world) a killing volume.
    Dead(Death),
    /// It left the world: below the window's floor with nothing under it.
    LeftWorld,
    /// It came to rest in these cells (relative to the launch cell), in this
    /// state, by this kind of movement.
    Rest(Vec<([i32; 3], RestKind)>, EdgeKind),
}

/// What killed a body a launch flew.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
pub enum Death {
    /// A declared killing volume.
    Volume,
    /// Lava.
    Lava,
    /// A fall it does not survive.
    Fall,
    /// Out of the world, into the void.
    Void,
}

/// The ticks a launch is flown for before it is called unsettled: long enough
/// to fall the window's whole height.
const LAUNCH_TICKS: usize = 160;

fn cell_of(p: [f64; 3]) -> [i32; 3] {
    [cell_floor(p[0]), cell_floor(p[1]), cell_floor(p[2])]
}

/// The feet height a body standing in `c` rests at, read through `codes`:
/// on the collision top of the block under the cell.
fn feet_of<C: Codes + ?Sized>(codes: &C, c: [i32; 3]) -> Option<f64> {
    top_of(codes.code([c[0], c[1] - 1, c[2]])).map(|t| f64::from(c[1] - 1) + t)
}

/// The cells a body that touched down with its feet at `p` rests in: every
/// cell whose support has a collision box with its top at the feet that the
/// body's exact box stands over — overlapping it by more than the simulator's
/// touch tolerance, the way the game finds a body's supporting block
/// (spec-0113 §4.3). Nothing is credited when the box at `p` meets a solid.
fn landing_cells<C: Codes + ?Sized>(codes: &C, body: &Attributes, p: [f64; 3]) -> Vec<[i32; 3]> {
    let h = body.width / 2.0;
    let bb = Aabb::new(
        p[0] - h,
        p[1],
        p[2] - h,
        p[0] + h,
        p[1] + body.height,
        p[2] + h,
    );
    let world = Sim(codes);
    let mut boxes = Vec::new();
    // The box itself must be clear: a solid it overlaps by more than the
    // touch tolerance is a position no body holds.
    let inner = Aabb::new(
        bb.min[0] + TOUCH,
        bb.min[1] + TOUCH,
        bb.min[2] + TOUCH,
        bb.max[0] - TOUCH,
        bb.max[1] - TOUCH,
        bb.max[2] - TOUCH,
    );
    for x in cell_floor(bb.min[0])..=cell_floor(bb.max[0]) {
        for z in cell_floor(bb.min[2])..=cell_floor(bb.max[2]) {
            // From the cell under the feet: a barrier there reaches half a
            // block over its own cell.
            for y in cell_floor(bb.min[1]) - 1..=cell_floor(bb.max[1]) {
                world.shapes([x, y, z], &mut boxes);
            }
        }
    }
    if boxes.iter().any(|b| b.intersects(&inner)) {
        return Vec::new();
    }
    let mut out = Vec::new();
    let y0 = cell_floor(p[1] - 1e-7);
    // A barrier's top is half a block into the cell over it: the cell under the
    // feet cell's support is asked only for feet at a half.
    let half = ((p[1] - f64::from(cell_floor(p[1]))) - 0.5).abs() < 1e-6;
    for x in cell_floor(bb.min[0])..=cell_floor(bb.max[0]) {
        for z in cell_floor(bb.min[2])..=cell_floor(bb.max[2]) {
            for sy in [y0, y0 - 1].into_iter().take(if half { 2 } else { 1 }) {
                // A leaf that tips holds the body a moment, never a rest.
                if codes.code([x, sy, z]) & TIPS != 0 {
                    continue;
                }
                boxes.clear();
                world.shapes([x, sy, z], &mut boxes);
                let under = boxes.iter().any(|b| {
                    (b.max[1] - p[1]).abs() < 1e-6
                        && b.min[0] < bb.max[0] - TOUCH
                        && b.max[0] > bb.min[0] + TOUCH
                        && b.min[2] < bb.max[2] - TOUCH
                        && b.max[2] > bb.min[2] + TOUCH
                });
                if under {
                    out.push([x, sy + 1, z]);
                }
            }
        }
    }
    out
}

/// The overlap under which a box only touches another: the simulator's
/// collision tolerance (`body-movement.md` §4).
const TOUCH: f64 = 1e-7;

fn water_kind<C: Codes + ?Sized>(codes: &C, c: [i32; 3]) -> RestKind {
    let up = codes.code([c[0], c[1] + 1, c[2]]);
    if up & WATER != 0 || top_of(up).is_some() {
        RestKind::Submerged
    } else {
        RestKind::Afloat
    }
}

/// The furthest position along `dir` from the centre of `c` that the body's box
/// is still supported at — the box overhanging the cell's faces by up to its
/// half width, the support any collision top at the feet under the box — found
/// by halving.
fn edge_position<C: Codes + ?Sized>(
    codes: &C,
    body: &Attributes,
    c: [i32; 3],
    feet: f64,
    dir: [f64; 2],
) -> Option<[f64; 3]> {
    let centre = [f64::from(c[0]) + 0.5, feet, f64::from(c[2]) + 0.5];
    let at = |t: f64| [centre[0] + dir[0] * t, feet, centre[2] + dir[1] * t];
    let world = Sim(codes);
    let mut boxes = Vec::new();
    // Every cell under and in the box is read, in this order, whatever the
    // answer (a template records what a launch read).
    let ok = |p: [f64; 3], boxes: &mut Vec<Aabb>| {
        let bb = Aabb::new(
            p[0] - body.width / 2.0,
            p[1],
            p[2] - body.width / 2.0,
            p[0] + body.width / 2.0,
            p[1] + body.height,
            p[2] + body.width / 2.0,
        );
        let mut meets = false;
        let mut stands = false;
        for x in cell_floor(bb.min[0])..=cell_floor(bb.max[0]) {
            for z in cell_floor(bb.min[2])..=cell_floor(bb.max[2]) {
                for y in (cell_floor(bb.min[1]) - 1)..=cell_floor(bb.max[1]) {
                    boxes.clear();
                    world.shapes([x, y, z], boxes);
                    for b in boxes.iter() {
                        // No overlap at all: a box that starts a hair inside a
                        // block is not collided with it, and walks through it.
                        meets |= b.intersects(&bb);
                        stands |= (b.max[1] - feet).abs() < 1e-7
                            && b.min[0] < bb.max[0]
                            && b.max[0] > bb.min[0]
                            && b.min[2] < bb.max[2]
                            && b.max[2] > bb.min[2];
                    }
                }
            }
        }
        !meets && stands
    };
    if !ok(centre, &mut boxes) {
        return None;
    }
    // The furthest the centre may go inside the cell along `dir`.
    // The box may hang past the cell's face by its half width and still stand
    // on the cell's own support; the centre goes no further than that.
    let half = body.width / 2.0;
    let reach = |d: f64, c0: f64| {
        if d > 1e-9 {
            (c0 + 1.0 + half - 1e-6 - (c0 + 0.5)) / d
        } else if d < -1e-9 {
            (c0 - half + 1e-6 - (c0 + 0.5)) / d
        } else {
            f64::INFINITY
        }
    };
    let t_max = reach(dir[0], f64::from(c[0])).min(reach(dir[1], f64::from(c[2])));
    if ok(at(t_max), &mut boxes) {
        return Some(at(t_max));
    }
    let (mut lo, mut hi) = (0.0, t_max);
    for _ in 0..24 {
        let mid = (lo + hi) / 2.0;
        if ok(at(mid), &mut boxes) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some(at(lo))
}

/// The saturated velocity a body holding `input` reaches on plain ground
/// (spec-0113 §4.3, "taken from the simulator's own approach rather than
/// assumed"), computed once per launch when the launch set is built.
fn saturated(input: &Input) -> [f64; 3] {
    sim::saturated_velocity(&Attributes::PLAYER, Rules::Game, Material::Plain, input)
}

/// The furthest supported positions [`edge_position`] found from one cell, by
/// direction: every launch along a direction starts there, whatever its gait.
type EdgeMemo = std::cell::RefCell<
    HashMap<
        (u64, u64),
        (Option<[f64; 3]>, Option<bank::Box3>),
        std::hash::BuildHasherDefault<flights::Mix>,
    >,
>;

/// How a launch finds its edge position: through a memo that, given the
/// direction and the way to compute it, answers once per direction.
type EdgeAt<'a> = &'a dyn Fn([f64; 2], &dyn Fn() -> Option<[f64; 3]>) -> Option<[f64; 3]>;

/// Fly one launch from cell `c` over `codes`; `killed` says whether a body box
/// meets a killing volume (always `false` over a template).
#[allow(clippy::too_many_arguments)]
fn fly<C: Codes + ?Sized>(
    codes: &C,
    c: [i32; 3],
    holding: bool,
    launch: &Launch,
    unbounded_fall: bool,
    bottom: i32,
    killed: &dyn Fn(&State) -> bool,
    edges: Option<EdgeAt<'_>>,
) -> (Outcome, Option<Aabb>) {
    match launch_start(codes, c, holding, launch, edges) {
        Start::Done(o, swept) => (o, swept),
        Start::Run(st, press) => {
            let f = run(codes, c, launch, st, press, unbounded_fall, bottom, killed);
            (f.outcome, f.swept)
        }
    }
}

/// A launch's outcome and swept box, flown here or kept from a flight that
/// met the same cells ([`flights`]).
enum Flown {
    Here(Outcome, Option<Aabb>),
    Kept(flights::Kept),
}

/// Where a launch starts: the state it is flown from and the tick its jump is
/// pressed on, or the outcome it has without a tick.
#[derive(serde::Serialize)]
enum Start {
    Done(Outcome, Option<Aabb>),
    Run(State, Option<u8>),
}

/// The input a launch holds on every tick (its jump pressed apart).
fn launch_input(launch: &Launch) -> Input {
    Input {
        forward: 1,
        strafe: launch.strafe,
        jump: false,
        sprint: !matches!(launch.mode, Mode::WalkOff | Mode::Creep),
        sneak: false,
        yaw: launch.yaw,
        magnitude: 1.0,
    }
}

/// The state a launch from cell `c` starts in ([`fly`]'s first half).
fn launch_start<C: Codes + ?Sized>(
    codes: &C,
    c: [i32; 3],
    holding: bool,
    launch: &Launch,
    edges: Option<EdgeAt<'_>>,
) -> Start {
    let body = Attributes::PLAYER;
    let vel = launch.vel;
    let speed = (vel[0] * vel[0] + vel[2] * vel[2]).sqrt();
    let dir = if speed > 0.0 {
        [vel[0] / speed, vel[2] / speed]
    } else {
        [0.0, 0.0]
    };
    let feet = if holding {
        Some(f64::from(c[1]))
    } else {
        feet_of(codes, c)
    };
    let Some(feet) = feet else {
        return Start::Done(Outcome::Nowhere, None);
    };
    let (st, press): (State, Option<u8>) = match launch.mode {
        Mode::Approach { press } => {
            let mut st =
                State::standing([f64::from(c[0]) + 0.5, feet, f64::from(c[2]) + 0.5], &body);
            st.vel = if holding { [0.0; 3] } else { vel };
            st.on_ground = !holding;
            (st, press)
        }
        Mode::Edge { .. } | Mode::WalkOff | Mode::Creep if !holding => {
            let found = match edges {
                Some(m) => m(dir, &|| edge_position(codes, &body, c, feet, dir)),
                None => edge_position(codes, &body, c, feet, dir),
            };
            let Some(p) = found else {
                return Start::Done(Outcome::Nowhere, None);
            };
            let mut st = State::standing(p, &body);
            st.vel = match launch.mode {
                // At rest on the edge: only the tick of gravity a resting body
                // carries.
                Mode::Creep => [0.0, -body.gravity * f64::from(0.98f32), 0.0],
                _ => vel,
            };
            let press = match launch.mode {
                Mode::Edge { press } => press,
                _ => None,
            };
            (st, press)
        }
        _ => return Start::Done(Outcome::Nowhere, None),
    };
    Start::Run(st, press)
}

/// One launch's flight from its start ([`fly`]'s second half): what it did,
/// the box it swept, and the feet heights the floor of the world was checked
/// against — what a cached flight needs to be the same flight under another
/// floor ([`flights`]).
struct Flight {
    outcome: Outcome,
    swept: Option<Aabb>,
    /// The lowest feet height the floor check passed (`+∞`: it never ran).
    floor: f64,
    /// The feet height the flight left the world at ([`Outcome::LeftWorld`]
    /// alone; `NaN` otherwise).
    left_at: f64,
}

/// Fly a launch from `st`, its jump pressed on tick `press`, from cell `c`.
#[allow(clippy::too_many_arguments)]
fn run<C: Codes + ?Sized>(
    codes: &C,
    c: [i32; 3],
    launch: &Launch,
    mut st: State,
    press: Option<u8>,
    unbounded_fall: bool,
    bottom: i32,
    killed: &dyn Fn(&State) -> bool,
) -> Flight {
    let body = Attributes::PLAYER;
    let world = Sim(codes);
    let input = launch_input(launch);
    let mut floor = f64::INFINITY;
    let done = |outcome: Outcome, swept: Option<Aabb>, floor: f64| Flight {
        outcome,
        swept,
        floor,
        left_at: f64::NAN,
    };
    // An approach pressed late must still be supported when it presses.
    let mut jumped = false;
    let mut airborne = false;
    let mut bbox: Option<Aabb> = None;
    let mut still = 0;
    let origin = [c[0], c[2]];
    for t in 0..LAUNCH_TICKS {
        let mut i = input;
        if let Some(p) = press
            && t >= usize::from(p)
        {
            if t == usize::from(p) && !st.on_ground {
                // The press comes on a tick the body is no longer on the
                // ground: that launch is another one's.
                return done(Outcome::Nowhere, bbox, floor);
            }
            i.jump = true;
        }
        let was_ground = st.on_ground;
        sim::tick(&world, &body, Rules::Game, &mut st, &i);
        if i.jump && was_ground && st.vel[1] > 0.0 && !st.in_water {
            jumped = true;
        }
        let bb = st.aabb(&body);
        bbox = Some(match bbox {
            None => bb,
            Some(b) => Aabb::new(
                b.min[0].min(bb.min[0]),
                b.min[1].min(bb.min[1]),
                b.min[2].min(bb.min[2]),
                b.max[0].max(bb.max[0]),
                b.max[1].max(bb.max[1]),
                b.max[2].max(bb.max[2]),
            ),
        });
        if killed(&st) {
            return done(Outcome::Dead(Death::Volume), bbox, floor);
        }
        if st.in_lava {
            return done(Outcome::Dead(Death::Lava), bbox, floor);
        }
        if !unbounded_fall && st.landing_damage >= body.max_health {
            return done(Outcome::Dead(Death::Fall), bbox, floor);
        }
        let kind = if jumped {
            EdgeKind::Jump
        } else if airborne {
            EdgeKind::Fall
        } else {
            EdgeKind::Walk
        };
        let here = cell_of(st.pos);
        if st.in_water {
            let mut w = here;
            if codes.code(w) & WATER == 0 {
                w[1] += 1;
            }
            if codes.code(w) & WATER == 0 {
                return done(Outcome::Nowhere, bbox, floor);
            }
            let rel = [w[0] - c[0], w[1] - c[1], w[2] - c[2]];
            return done(
                Outcome::Rest(vec![(rel, water_kind(codes, w))], kind),
                bbox,
                floor,
            );
        }
        if here != c && codes.code(here) & CLIMB != 0 {
            let rel = [here[0] - c[0], here[1] - c[1], here[2] - c[2]];
            let kind = if kind == EdgeKind::Walk {
                EdgeKind::Climb
            } else {
                kind
            };
            return done(
                Outcome::Rest(vec![(rel, RestKind::Holding)], kind),
                bbox,
                floor,
            );
        }
        if st.on_ground {
            let moved = [here[0], here[2]] != origin || here[1] != c[1];
            if airborne || moved {
                let cells: Vec<([i32; 3], RestKind)> = landing_cells(codes, &body, st.pos)
                    .into_iter()
                    .filter(|r| *r != c)
                    .map(|r| ([r[0] - c[0], r[1] - c[1], r[2] - c[2]], RestKind::Standing))
                    .collect();
                if !cells.is_empty() || airborne {
                    return done(
                        if cells.is_empty() {
                            Outcome::Nowhere
                        } else {
                            Outcome::Rest(cells, kind)
                        },
                        bbox,
                        floor,
                    );
                }
            }
            if st.vel[0].abs() < 1e-4 && st.vel[2].abs() < 1e-4 {
                still += 1;
                if still > 3 {
                    return done(Outcome::Nowhere, bbox, floor);
                }
            }
        } else {
            airborne = true;
        }
        if st.pos[1] < f64::from(bottom) {
            return Flight {
                outcome: Outcome::LeftWorld,
                swept: bbox,
                floor,
                left_at: st.pos[1],
            };
        }
        floor = floor.min(st.pos[1]);
    }
    done(Outcome::Nowhere, bbox, floor)
}

// ---------------------------------------------------------------------------
// Templates.
// ---------------------------------------------------------------------------

/// One deduplicated template arc: the cells it read and what the template held
/// there, its outcome, the box it swept, and the launches that share both.
struct TemplateArc {
    read: Vec<([i32; 3], Code)>,
    outcome: Outcome,
    swept: Option<Aabb>,
    members: Vec<Launch>,
}

/// The cells a launch read, with what each held.
type ReadSet = Vec<([i32; 3], Code)>;

/// Every arc of one launch class, flown once over its template.
struct TemplateClass {
    arcs: Vec<TemplateArc>,
}

type ClassKey = (Code, [Code; COLUMN], bool, String);

fn template_class(key: &ClassKey, params: &ReachParams) -> Arc<TemplateClass> {
    static MEMO: OnceLock<Mutex<HashMap<ClassKey, Arc<TemplateClass>>>> = OnceLock::new();
    let memo = MEMO.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(t) = memo.lock().expect("memo").get(key) {
        return Arc::clone(t);
    }
    let template = Template {
        support: key.0,
        column: key.1,
    };
    let holding = key.2;
    let launches = shared_launch_set(holding, params);
    // The template's floor is endless, so a body never leaves the world over it.
    let flown: Vec<(ReadSet, Outcome, Option<Aabb>, Launch)> = par_map(&launches, |l| {
        let rec = Recorder {
            inner: &template,
            seen: std::cell::RefCell::new(Vec::new()),
        };
        let (outcome, swept) = fly(
            &rec,
            [0, 0, 0],
            holding,
            l,
            params.unbounded_fall,
            i32::MIN,
            &|_| false,
            None,
        );
        let mut seen = rec.seen.into_inner();
        seen.sort_unstable();
        seen.dedup();
        let read = seen.into_iter().map(|c| (c, template.code(c))).collect();
        (read, outcome, swept, *l)
    });
    let mut index: HashMap<(ReadSet, Outcome), usize> = HashMap::new();
    let mut arcs: Vec<TemplateArc> = Vec::new();
    for (read, outcome, swept, l) in flown {
        match index.get(&(read.clone(), outcome.clone())) {
            Some(&i) => {
                let a = &mut arcs[i];
                a.members.push(l);
                a.swept = union(a.swept, swept);
            }
            None => {
                index.insert((read.clone(), outcome.clone()), arcs.len());
                arcs.push(TemplateArc {
                    read,
                    outcome,
                    swept,
                    members: vec![l],
                });
            }
        }
    }
    let t = Arc::new(TemplateClass { arcs });
    memo.lock()
        .expect("memo")
        .insert(key.clone(), Arc::clone(&t));
    t
}

fn union(a: Option<Aabb>, b: Option<Aabb>) -> Option<Aabb> {
    match (a, b) {
        (Some(a), Some(b)) => Some(Aabb::new(
            a.min[0].min(b.min[0]),
            a.min[1].min(b.min[1]),
            a.min[2].min(b.min[2]),
            a.max[0].max(b.max[0]),
            a.max[1].max(b.max[1]),
            a.max[2].max(b.max[2]),
        )),
        (a, None) => a,
        (None, b) => b,
    }
}

// ---------------------------------------------------------------------------
// The graph.
// ---------------------------------------------------------------------------

/// The edges out of one node as they are gathered: the first launch that
/// reaches a cell by a kind of movement names it. Gathered by hash and put
/// in key order once at the end ([`sorted_edges`]): the order is the same,
/// and a launch's landing is a probe, not a tree walk.
type Edges =
    HashMap<([i32; 3], EdgeKind), (Option<i16>, bool), std::hash::BuildHasherDefault<flights::Mix>>;

/// `edges` in key order: cell, then kind.
fn sorted_edges(edges: Edges) -> Vec<bank::NamedEdge> {
    let mut v: Vec<_> = edges.into_iter().collect();
    v.sort_unstable_by_key(|(k, _)| *k);
    v
}

/// Everything one node of the graph leads to.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub(in crate::compiler::nav) struct NodeEdges {
    /// The node's own rest state.
    pub kind: Option<RestKind>,
    /// The edges, ordered and deduplicated.
    pub edges: Vec<Edge>,
    /// Some launch from here leaves the world (spec-0113 §4.7).
    pub leaves_world: bool,
    /// The node is in the open sea (spec-0113 §4.7).
    pub open_sea: bool,
    /// Some launch from here dies of lava, of the fall or of the void — the
    /// first such death in launch order.
    pub dies: Option<Death>,
    /// Launches flown over the real world.
    pub simulated: u64,
    /// Template arcs credited without a tick.
    pub credited: u64,
    /// Every cell the node's launches read or reached, as an inclusive box: a
    /// world that differs from this one in no cell of it gives the node the
    /// same launches ([`GraphMemo::lineage`]).
    pub read: Option<([i32; 3], [i32; 3])>,
}

/// Nodes flown together in one parallel batch, gathered whole chunks at a
/// time.
const FLY_GROUP: usize = 2048;

/// A closure taken over a graph, with the roots it was taken from.
type Closure = (Vec<[i32; 3]>, Arc<Reach>);

/// A node and the quadrants of its launch set that were flown.
type FlownKey = ([i32; 3], Quadrants);

/// [`crate::par::map`] with this thread's chunk side ([`chunks::side_here`])
/// and resident budget ([`budget::override_here`]) in force on every worker:
/// the one way the reach graph spreads work over cores, so a test's side or
/// budget binds the lists and pages its workers grow as it binds its own.
fn par_map<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let side = chunks::side_here();
    let b = budget::override_here();
    let cap = bank::cap_here();
    crate::par::map(items, |x| {
        chunks::at_side(side, || {
            budget::with_budget(b, || bank::with_cap(cap, || f(x)))
        })
    })
}

/// **The build's cap on the banks' files** (ADR-0037 §3): set from the cost
/// before the proofs run; a variant that would pass it is not kept
/// (`bank::set_cap`).
pub fn set_bank_cap(bytes: u64) {
    bank::set_cap(bytes);
}

/// Write the node banks this run grew to `DELVEC_REACH_CACHE`, when it names a
/// directory (`reach/persist.rs`); a run that ends calls it once.
pub fn persist_reach_cache() {
    let (loads, records, releases) = chunks::traffic();
    // A run that took no closure and read no list back says nothing of them.
    if chunks::visited() > 0 || loads > 0 {
        let needs: Vec<String> = budget::needs_stated()
            .iter()
            .map(|(name, b)| format!("{name} {b} byte(s)"))
            .collect();
        eprintln!(
            "reach budget: {} byte(s) resident at the end, under one budget of {} byte(s), the \
             sum of the working sets stated: {} (ADR-0037 §1)",
            budget::resident(),
            budget::budget(),
            needs.join(", ")
        );
        eprintln!(
            "reach lists: {} byte(s) held in the scratch file; working set {} byte(s) (3 x 3 chunks of \
             the largest decoded, {} byte(s), and their buffered pushes); {loads} chunk read(s) \
             back over {records} record(s), {releases} chunk(s) given up (ADR-0037 §2)",
            chunks::spilled().kept,
            chunks::working_set(),
            chunks::largest()
        );
        eprintln!("reach closures: {} (ADR-0037 §2)", chunks::visits());
        let (pages, bytes, loads, hits, misses) = pages::traffic();
        eprintln!(
            "reach snapshot: {pages} distinct page(s) of {} cell(s) over {bytes} byte(s) in the \
             scratch file; {} resident at the end, working set {} byte(s) (the 3 x 3 rings of the \
             tallest window, 4 times over); {loads} page(s) read back; {hits} of {} page read(s) \
             served by a thread's recent pages (ADR-0037 §2)",
            pages::PAGE_CELLS,
            pages::resident(),
            pages::need(),
            hits + misses
        );
        let (portals, faces, most) = chunks::portals();
        eprintln!(
            "reach portals: {portals} portal edge(s) over {faces} face cell(s), summed over the \
             closures taken, the most in one closure {most}, at a chunk side of {} (ADR-0037 §2)",
            chunks::side_here()
        );
        let (graphs, worlds, params) = graphs_memoised();
        let bound = bound_worlds_memoised();
        eprintln!(
            "reach graphs: {graphs} graph(s) memoised over the run, one per distinct world and \
             parameters: {worlds} distinct world(s), {bound} of them the configurations the \
             reach binding counts (ADR-0037 §3's figure) and {} premise variants and \
             counterfactuals that are worlds of their own; {params} parameter set(s)",
            worlds.saturating_sub(bound)
        );
        let c = CLOSURES.lock().expect("closures");
        let [st, af, su, ho] = c.census;
        eprintln!(
            "reach states: the most in one closure {} state(s) ({st} standing, {af} afloat, {su} \
             submerged, {ho} holding), {} of them plain sea summarised in {} component(s), over {} \
             closure(s) (ADR-0037 §3's rest states, per closure)",
            c.most, c.plain, c.components, c.taken
        );
    }
    let (variants, bytes) = bank::census_all();
    if variants > 0 {
        eprintln!(
            "reach bank: {variants} node variant(s) kept over {bytes} byte(s) in the spill file; \
             in memory, one slot per variant"
        );
    }
    let files = [
        ("the lists' and tables'", chunks::spilled()),
        ("the bank's", bank::usage_all()),
        ("the snapshot's", pages::usage()),
    ];
    let all = files
        .iter()
        .fold(spill::Usage::default(), |a, (_, u)| a + *u);
    if all.written > 0 {
        let cap = bank::cap_stated().map_or(String::new(), |(c, refused)| {
            format!(", under a cap of {c} byte(s) with {refused} variant(s) refused")
        });
        let parts: Vec<String> = files
            .iter()
            .map(|(name, u)| {
                format!(
                    "{name} {} written, at most {} long, {} kept at the end{}",
                    u.written,
                    u.longest,
                    u.kept,
                    if *name == "the bank's" {
                        cap.as_str()
                    } else {
                        ""
                    }
                )
            })
            .collect();
        eprintln!(
            "reach scratch: {} byte(s) written to the scratch files, at most {} byte(s) on disk \
             (the sum of each file's longest), {} kept at the end; {} (ADR-0037 §2)",
            all.written,
            all.longest,
            all.kept,
            parts.join("; ")
        );
    }
    bank::persist_all();
}

/// Name the directory the node banks live in when `DELVEC_REACH_CACHE` is not
/// set (`reach/persist.rs`): the verb that knows its campaign calls it before
/// any reach is asked.
pub fn default_reach_cache(dir: std::path::PathBuf) {
    persist::default_dir(dir);
}

/// Read no node bank this run (`delvec build --cold`, spec-0151 §10.10):
/// every bank starts empty and is written back over what was there.
pub fn reach_cache_cold() {
    persist::cold();
}

/// Every graph memoised in the process, by its world's fingerprint and its
/// parameters' key ([`World::graph_memo`]).
type Graphs = Mutex<HashMap<([u8; 32], String), Arc<crate::par::Once<Arc<GraphMemo>>>>>;
static GRAPHS: OnceLock<Graphs> = OnceLock::new();

/// **Let the graphs of `worlds` go** ([`World::reach_key`]): every graph kept
/// over one, with its node tables and the closures taken over it, is freed
/// once nothing else holds it. For a world no later stage asks about — one an
/// edit batch leaves; one that is asked again is built again and answers the
/// same, its nodes taken from the bank. Each is still counted among the run's
/// graphs.
pub(crate) fn let_graphs_go(worlds: &[[u8; 32]]) {
    let Some(graphs) = GRAPHS.get() else {
        return;
    };
    let gone: Vec<_> = graphs
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .iter_mut()
        .filter(|((w, _), _)| worlds.contains(w))
        .map(|(_, cell)| std::mem::take(cell))
        .collect();
    // Freed outside the lock.
    drop(gone);
}

/// How many graphs the process has memoised — one per distinct (world,
/// parameters) a closure was asked of — and over how many distinct worlds and
/// parameter sets: the configurations, as built, with the premise variants and
/// counterfactuals that are worlds of their own.
fn graphs_memoised() -> (usize, usize, usize) {
    use std::collections::HashSet;
    GRAPHS.get().map_or((0, 0, 0), |m| {
        m.lock().map_or((0, 0, 0), |g| {
            let worlds: HashSet<&[u8; 32]> = g.keys().map(|(w, _)| w).collect();
            let params: HashSet<&str> = g.keys().map(|(_, p)| p.as_str()).collect();
            (g.len(), worlds.len(), params.len())
        })
    })
}

/// The worlds the reach binding folded a closure of (`ReachBinding::add`):
/// the configurations a build judged, by fingerprint — the worlds ADR-0037 §3's
/// configurations figure bounds, told apart from the premise variants and
/// counterfactuals the proofs build beside them.
static BOUND_WORLDS: OnceLock<Mutex<std::collections::HashSet<[u8; 32]>>> = OnceLock::new();

/// How many of the distinct worlds memoised are configurations the binding
/// counts.
fn bound_worlds_memoised() -> usize {
    let bound = BOUND_WORLDS.get().and_then(|b| b.lock().ok());
    let Some(bound) = bound else {
        return 0;
    };
    GRAPHS.get().map_or(0, |m| {
        m.lock().map_or(0, |g| {
            let worlds: std::collections::HashSet<&[u8; 32]> = g.keys().map(|(w, _)| w).collect();
            worlds.iter().filter(|w| bound.contains(**w)).count()
        })
    })
}

/// The run's closures: how many were taken, and the largest — its states by
/// kind, its plain-sea states and the components they were flooded in — so
/// the cost's per-closure bound on states (`compiler::cost`) is read against
/// the closure it bounds.
#[derive(Default)]
struct ClosureStats {
    taken: u64,
    most: usize,
    census: [usize; 4],
    plain: usize,
    components: u64,
}
static CLOSURES: Mutex<ClosureStats> = Mutex::new(ClosureStats {
    taken: 0,
    most: 0,
    census: [0; 4],
    plain: 0,
    components: 0,
});

/// Note a closure taken ([`World::body_reach_at`]).
fn closure_taken(reach: &Reach) {
    let mut s = CLOSURES.lock().expect("closures");
    s.taken += 1;
    let n = reach.states.len();
    if n > s.most {
        s.most = n;
        s.census = reach.census();
        s.plain = reach.states.plain_len();
        s.components = reach.sea_components;
    }
}

/// The memo of one world's graph: its snapshot and every node expanded so far.
pub(in crate::compiler::nav) struct GraphMemo {
    dense: Dense,
    /// Each node's cell-relation edges (and, for water, its climbs out), kept
    /// by reach chunk ([`chunks`]) under the quadrants `0`.
    nodes: chunks::Table<(Quadrants, NodeEdges)>,
    /// Each standing or holding node's launches, flown, under the quadrants
    /// flown, kept by reach chunk.
    flown: chunks::Table<(Quadrants, NodeEdges)>,
    /// Per column of the window, the cells a body could rest in, and whether
    /// nothing in it arrests a fall (under a void).
    columns: Columns,
    /// The graph built last over a world like this one — the same window,
    /// ambient and launch set — and every cell the two worlds' snapshots,
    /// killing volumes or furniture differ in. A node of that graph whose
    /// launches read none of those cells is this graph's node too: a quest
    /// configuration that differs from another by a gate re-flies only the
    /// nodes beside the gate (spec-0113 §7). Held weakly: a graph let go
    /// ([`let_graphs_go`]) is not kept by the ones built after it, and its
    /// nodes are then taken from the bank, which holds the same.
    lineage: Option<(std::sync::Weak<GraphMemo>, Vec<[i32; 3]>)>,
    /// The killing volumes' and furniture's cells, for a later graph's diff.
    premise_cells: BTreeSet<[i32; 3]>,
    /// Every leaf's cell and ordinal, for a later graph's diff: a leaf is
    /// read by a node's world queries, and not every leaf moves a cell's code.
    leaf_cells: BTreeMap<[i32; 3], u16>,
    /// Every closure taken over this graph, with the roots it was taken from.
    closures: Mutex<Vec<Closure>>,
    /// Held while a closure over this graph is looked for and taken: checks
    /// run side by side (spec-0152 §7) that ask for one closure take it once,
    /// the later finding the earlier's; a check that waits for it lends its
    /// place to the closure's maps ([`crate::par::lock`]).
    taking: Mutex<()>,
    /// Per window cell, what the world's queries read that the snapshot's
    /// code does not carry ([`Raw`]).
    extra: Raw,
    /// The nodes every graph of this window flew ([`bank`]).
    bank: Arc<bank::Bank>,
}

impl GraphMemo {
    /// What this graph holds in the scratch files: its snapshot's pages
    /// (those its two arrays hold, each once), its two node tables, and the
    /// lists of every closure taken over it — against [`scratch_bound_of`].
    #[cfg(test)]
    pub(in crate::compiler::nav) fn scratch_held(&self) -> ScratchBound {
        let snapshot = self.dense.cells.pages.len() * pages::PAGE_CELLS * 4
            + self.extra.cells.pages.len() * pages::PAGE_CELLS * 2;
        let tables = (self.nodes.spilled_bytes() + self.flown.spilled_bytes()) as usize;
        let lists = self
            .closures
            .lock()
            .expect("closures")
            .iter()
            .map(|(_, r)| r.spilled_bytes() as usize)
            .sum();
        ScratchBound {
            snapshot,
            tables,
            lists,
            bank: self.bank.usage().kept as usize,
        }
    }

    /// The launches of `key` this graph flew, if it flew them.
    fn flown_at(&self, key: &FlownKey) -> Option<Arc<NodeEdges>> {
        self.flown.with(key.0, |l| {
            l.iter()
                .find(|(q, _)| *q == key.1)
                .map(|(_, e)| Arc::new(e.clone()))
        })
    }

    /// A node of the lineage's graph whose read box this world leaves alone.
    fn inherited(&self, key: &FlownKey) -> Option<Arc<NodeEdges>> {
        let (base, diff) = self.lineage.as_ref()?;
        let e = base.upgrade()?.flown_at(key)?;
        let (lo, hi) = e.read?;
        read_clear(diff, lo, hi).then_some(e)
    }
}

/// Whether no cell of `diff` (sorted) lies in the inclusive box `lo..=hi`: a
/// node whose launches read only that box flies the same in both worlds.
fn read_clear(diff: &[[i32; 3]], lo: [i32; 3], hi: [i32; 3]) -> bool {
    let lo_i = diff.partition_point(|c| c[0] < lo[0]);
    diff[lo_i..]
        .iter()
        .take_while(|c| c[0] <= hi[0])
        .all(|c| !(lo[1] <= c[1] && c[1] <= hi[1] && lo[2] <= c[2] && c[2] <= hi[2]))
}

/// **Every cell a world of the window `dense` differs from `base`'s in**,
/// sorted: its snapshot's codes, its killing volumes' and furniture's cells,
/// and its leaves — what a node's flight reads ([`GraphMemo::lineage`]).
fn diff_against(
    dense: &Dense,
    premise_cells: &BTreeSet<[i32; 3]>,
    leaf_cells: &BTreeMap<[i32; 3], u16>,
    base: &GraphMemo,
) -> Vec<[i32; 3]> {
    let mut diff: Vec<[i32; 3]> = dense
        .cells
        .differences(&base.dense.cells)
        .into_iter()
        .map(|i| dense.coords(i))
        .collect();
    diff.extend(
        premise_cells
            .symmetric_difference(&base.premise_cells)
            .copied(),
    );
    diff.extend(
        leaf_cells
            .iter()
            .filter(|(c, l)| base.leaf_cells.get(*c) != Some(*l))
            .chain(
                base.leaf_cells
                    .iter()
                    .filter(|(c, _)| !leaf_cells.contains_key(*c)),
            )
            .map(|(c, _)| *c),
    );
    diff.sort_unstable();
    diff.dedup();
    diff
}

/// **The world a closure is charged against** (`DW1042`): the graph of the
/// world this one was derived from by a batch of writes, the closure taken
/// there from the same roots, and every cell the two worlds differ in. A
/// flight of the closure that the earlier closure took, over a read box the
/// writes leave alone, flies the same here ([`GraphMemo::lineage`]'s rule) and
/// was paid for there: it is not charged again. What a closure is charged is
/// therefore what the batch changes — the flights its writes reach and the
/// states it opens — and a function of the two worlds and the roots alone,
/// never of what any cache holds.
pub(crate) struct Since {
    base: Arc<GraphMemo>,
    reach: Arc<Reach>,
    diff: Vec<[i32; 3]>,
}

impl Since {
    /// Whether the earlier closure flew `key` over a box `diff` leaves alone.
    fn paid(&self, key: &FlownKey) -> bool {
        self.reach.flown_mask(key.0) & key.1 == key.1
            && self
                .base
                .flown_at(key)
                .and_then(|e| e.read)
                .is_some_and(|(lo, hi)| read_clear(&self.diff, lo, hi))
    }
}

/// The envelope index: per column of the window, the heights of every cell a
/// body could possibly rest in (a superset of the rest states: no premise is
/// applied), and the lowest cell that stops a fall (a shape, water or lava),
/// `None` for a column that holds nothing at all.
struct Columns {
    /// The columns in runs of [`COLUMN_RUN`], in column order; a run that
    /// reads as the lineage's does is the lineage's.
    runs: Vec<Arc<ColumnRun>>,
    /// The rest cells of every column.
    rest_cells: usize,
    /// Some cell of the window holds slime, which throws a body further than
    /// any launch: the envelope proves nothing and every node is flown.
    slime: bool,
}

/// How many columns one [`ColumnRun`] holds.
const COLUMN_RUN: usize = 1024;

/// A run of columns of the envelope index.
#[derive(PartialEq, Eq)]
struct ColumnRun {
    /// Every column's heights, column after column ([`Columns::rest`]).
    heights: Vec<i32>,
    /// Where each column's heights start in `heights`, and where the last
    /// ends.
    starts: Vec<u32>,
    lowest: Vec<Option<i32>>,
}

impl Columns {
    /// The heights of every cell of column `col` a body could rest in, from
    /// the bottom.
    #[inline]
    fn rest(&self, col: usize) -> &[i32] {
        let (r, c) = (&self.runs[col / COLUMN_RUN], col % COLUMN_RUN);
        &r.heights[r.starts[c] as usize..r.starts[c + 1] as usize]
    }

    /// The lowest cell of column `col` that stops a fall.
    #[inline]
    fn lowest(&self, col: usize) -> Option<i32> {
        self.runs[col / COLUMN_RUN].lowest[col % COLUMN_RUN]
    }

    /// The columns of `d`, sharing each run `like` holds alike.
    fn of(d: &Dense, like: Option<&Columns>) -> Columns {
        let n = (d.dims[0].max(0) * d.dims[2].max(0)) as usize;
        let runs: Vec<usize> = (0..n.div_ceil(COLUMN_RUN)).collect();
        let runs = par_map(&runs, |&r| {
            let (run, slime) = ColumnRun::of(d, r * COLUMN_RUN..((r + 1) * COLUMN_RUN).min(n));
            let kept = like.and_then(|l| l.runs.get(r)).filter(|k| ***k == run);
            (kept.map_or_else(|| Arc::new(run), Arc::clone), slime)
        });
        Columns {
            rest_cells: runs.iter().map(|(r, _)| r.heights.len()).sum(),
            slime: runs.iter().any(|(_, s)| *s),
            runs: runs.into_iter().map(|(r, _)| r).collect(),
        }
    }
}

impl ColumnRun {
    /// The columns `cols` of `d`, and whether one holds slime.
    fn of(d: &Dense, cols: std::ops::Range<usize>) -> (ColumnRun, bool) {
        let mut heights: Vec<i32> = Vec::new();
        let mut starts: Vec<u32> = Vec::with_capacity(cols.len() + 1);
        let mut lowest: Vec<Option<i32>> = vec![None; cols.len()];
        let mut slime = false;
        for (at, col) in cols.enumerate() {
            let (x, z) = (col as i32 / d.dims[2], col as i32 % d.dims[2]);
            starts.push(u32::try_from(heights.len()).expect("under 4 G rest cells"));
            let mut below: Code = match d.outside {
                Outside::Void => 0,
                Outside::Ocean { .. } => 16,
            };
            for y in 0..d.dims[1] {
                let c = [d.lo[0] + x, d.lo[1] + y, d.lo[2] + z];
                let v = d.code(c);
                if v & (SHAPE | WATER | LAVA) != 0 && lowest[at].is_none() {
                    lowest[at] = Some(c[1]);
                }
                if material_of_code(v) == Material::Slime {
                    slime = true;
                }
                let open = v & SHAPE == 0;
                // A body stands with two cells of room; water and a climb
                // hold it in one.
                let head = d.code([c[0], c[1] + 1, c[2]]) & SHAPE == 0;
                if open && (v & (WATER | CLIMB) != 0 || (head && top_of(below).is_some())) {
                    heights.push(c[1]);
                }
                // A barrier's top stands a body in the cell over the one
                // above it as well; a cell under a barrier is a rest cell
                // for nothing.
                below = v;
            }
        }
        starts.push(u32::try_from(heights.len()).expect("under 4 G rest cells"));
        heights.shrink_to_fit();
        (
            ColumnRun {
                heights,
                starts,
                lowest,
            },
            slime,
        )
    }
}

/// A world with nothing in it.
struct EmptyCodes;

impl Codes for EmptyCodes {
    fn code(&self, _: [i32; 3]) -> Code {
        0
    }
    fn wet(&self) -> bool {
        false
    }
}

/// How far a launch can carry a body horizontally before its feet fall more
/// than `k` blocks below where they left, for every `k` the window can hold:
/// the furthest any launch of the set flies over an empty world (a sprint jump,
/// a sprint off, a walk off), with half a block of margin. Simulated once.
fn carry_table() -> &'static [f64] {
    static TABLE: OnceLock<Vec<f64>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let world = Sim(&EmptyCodes);
        let body = Attributes::PLAYER;
        let mut table = vec![0.0f64; 1024];
        for strafe in [-1.0, 0.0, 1.0] {
            for sprint in [true, false] {
                for jump in [true, false] {
                    let input = Input {
                        forward: 1,
                        strafe,
                        jump,
                        sprint,
                        sneak: false,
                        yaw: 0.0,
                        magnitude: 1.0,
                    };
                    let mut st = State::standing([0.0; 3], &body);
                    st.vel = saturated(&input);
                    let mut far = 0.0f64;
                    for _ in 0..2000 {
                        sim::tick(&world, &body, Rules::Game, &mut st, &input);
                        far = far.max((st.pos[0] * st.pos[0] + st.pos[2] * st.pos[2]).sqrt());
                        // Until the feet are `k` under the start, the body is no
                        // further than `far`.
                        let k = (-st.pos[1]).floor().max(0.0) as usize;
                        if k >= table.len() {
                            break;
                        }
                        for t in table.iter_mut().skip(k) {
                            *t = t.max(far);
                        }
                    }
                }
            }
        }
        table.iter().map(|v| v + 0.5).collect()
    })
}

/// The widest Chebyshev distance, in columns, a launch from a cell can put a
/// body's box over after a fall of at most `k` blocks: the carry, plus the
/// launch position's offset in its cell and the box's half width.
fn reach_columns(k: i32) -> i32 {
    let t = carry_table();
    let k = (k.max(0) as usize).min(t.len() - 1);
    cell_floor(t[k] + 1.0 + Attributes::PLAYER.width / 2.0)
}

/// Per window cell of `d`, the world's raw membership: bit 0 tall, 1 a
/// use-gate, 2 a killing cell, 3 furniture, 4 waterloggable, 5 flooded, 6
/// lava, 7 solid, bits 8..=12 the partial height plus one (`0`: none), 13 a
/// sieve ([`super::Floors::sieve`]: never a floor, and a fall passes it), and
/// [`LEAF_BIT`] a door's or a trapdoor's leaf, and [`TIPPING_BIT`] a leaf that
/// tips ([`super::Floors::tipping`]) — every cell set a world query
/// reads, so two worlds equal here, in the snapshot and in their leaves
/// ([`Raw::at`]) answer every query about the cell alike.
fn raw_membership(w: &World, d: &Dense) -> Chunked<u16> {
    let mut x = vec![0u16; d.cells.len()];
    let mut set = |c: [i32; 3], v: u16| {
        if let Some(i) = d.index(c) {
            x[i] |= v;
        }
    };
    for c in w.tall.iter() {
        set(c, 1);
    }
    for c in w.use_gates.iter() {
        set(c, 1 << 1);
    }
    for c in w.lethal.iter() {
        set(c, 1 << 2);
    }
    for c in w.furniture.iter() {
        set(c, 1 << 3);
    }
    for c in w.waterloggable.iter() {
        set(c, 1 << 4);
    }
    for c in w.flooded.iter() {
        set(c, 1 << 5);
    }
    for c in w.lava.iter() {
        set(c, 1 << 6);
    }
    for c in w.solid.iter() {
        set(c, 1 << 7);
    }
    for (c, v) in w.partial.iter() {
        set(c, (u16::from(*v) + 1) << 8);
    }
    for c in w.floors.sieve.iter() {
        set(*c, 1 << 13);
    }
    for c in w.floors.leaves.keys() {
        set(*c, LEAF_BIT);
    }
    for c in w.floors.tipping.iter() {
        set(*c, TIPPING_BIT);
    }
    Chunked::new(&x)
}

/// The raw membership bit of a cell that holds a door's or a trapdoor's leaf.
const LEAF_BIT: u16 = 1 << 14;

/// The raw membership bit of a cell that holds a leaf that tips a body off.
const TIPPING_BIT: u16 = 1 << 15;

/// Per window cell, what a world query reads of it that the snapshot's code
/// does not carry: its raw membership ([`raw_membership`]) and, at a cell
/// holding a leaf, the leaf's ordinal
/// ([`delvewright_dsl::blockshape::Leaf::ordinal`]).
pub(in crate::compiler::nav) struct Raw {
    cells: Chunked<u16>,
    leaves: BTreeMap<u32, u16>,
}

impl Raw {
    fn of(w: &World, d: &Dense) -> Raw {
        Raw {
            cells: raw_membership(w, d),
            leaves: w
                .floors
                .leaves
                .iter()
                .filter_map(|(c, l)| Some((d.index(*c)? as u32, l.ordinal())))
                .collect(),
        }
    }

    /// The cell at index `i`: its raw membership, and above it its leaf's
    /// ordinal (`0` where it holds none).
    #[inline]
    pub(in crate::compiler::nav) fn at(&self, i: usize) -> u32 {
        let x = self.cells.get(i);
        let mut v = u32::from(x);
        if x & LEAF_BIT != 0 {
            v |= u32::from(self.leaves[&(i as u32)]) << 16;
        }
        v
    }
}

/// Note that the world was asked for the leaf at `c`: the one point read of
/// a leaf ([`World::leaf_read`]) calls it, so the node bank records every leaf
/// cell an expansion read ([`bank`]).
pub(in crate::compiler::nav) fn note_leaf_read(c: [i32; 3]) {
    bank::leaf_read(c);
}

impl World {
    /// **This world's content digest** — the sha256 of every cell set the reach
    /// graph reads and every premise it applies, in cell order. Two worlds with
    /// one digest are one graph (spec-0113 §7).
    pub fn fingerprint(&self) -> [u8; 32] {
        *self.fingerprint.get_or_init(|| {
            use sha2::{Digest, Sha256};
            let mut h = Sha256::new();
            let mut cells = |tag: &[u8], it: &mut dyn Iterator<Item = [i32; 3]>| {
                h.update(tag);
                for c in it {
                    for v in c {
                        h.update(v.to_le_bytes());
                    }
                }
            };
            cells(b"solid", &mut self.solid.iter());
            cells(b"tall", &mut self.tall.iter());
            cells(b"gates", &mut self.use_gates.iter());
            cells(b"flooded", &mut self.flooded.iter());
            cells(b"lava", &mut self.lava.iter());
            cells(b"climb", &mut self.climb.iter());
            cells(b"furniture", &mut self.furniture.iter());
            if !self.standing.drained.is_empty() {
                cells(b"drained", &mut self.standing.drained.iter());
            }
            h.update(b"partial");
            for (c, v) in self.partial.iter() {
                for x in c {
                    h.update(x.to_le_bytes());
                }
                h.update([*v]);
            }
            h.update(b"material");
            for (c, v) in self.material.iter() {
                for x in c {
                    h.update(x.to_le_bytes());
                }
                h.update((material_code(*v) as u16).to_le_bytes());
            }
            // A sieve and a leg's keep-out move the rest states (`standable_fp`)
            // without moving a cell set above; a world with neither hashes as
            // it did before they existed.
            if !self.floors.sieve.is_empty() {
                h.update(b"sieve");
                for c in self.floors.sieve.iter() {
                    for x in c {
                        h.update(x.to_le_bytes());
                    }
                    if let Some(fp) = self.floors.footprints.get(c) {
                        for r in fp {
                            h.update(r.to_le_bytes());
                        }
                    }
                    let arms = self.bar_arms(*c);
                    if arms != 0 {
                        h.update(arms.to_le_bytes());
                    }
                }
            }
            // A leaf that tips moves the rest states (`standable_fp`) as a
            // sieve does; a world with none hashes as it did before.
            if !self.floors.tipping.is_empty() {
                h.update(b"tipping");
                for c in self.floors.tipping.iter() {
                    for x in c {
                        h.update(x.to_le_bytes());
                    }
                }
            }
            if !self.keep_out.is_empty() {
                h.update(b"keep-out");
                h.update(self.keep_out_digest().as_bytes());
            }
            h.update(b"lethal");
            for (id, (lo, hi)) in &self.lethal_regions {
                h.update(id.as_bytes());
                for x in lo.iter().chain(hi) {
                    h.update(x.to_le_bytes());
                }
            }
            h.update(b"built");
            for (id, (lo, hi)) in &self.built {
                h.update(id.as_bytes());
                for x in lo.iter().chain(hi) {
                    h.update(x.to_le_bytes());
                }
            }
            h.update(self.ambient.name().as_bytes());
            h.update([u8::from(self.unbounded_fall)]);
            // The declared jumps are moves of the graph's cell relation: two
            // worlds that differ only in them are two graphs, and sharing one
            // memo answered a world without a jump with the closure of the
            // world that had it. A world with none hashes as it did before.
            if !self.declared_jumps.is_empty() {
                h.update(b"declared-jumps");
                for (from, to) in &self.declared_jumps {
                    for x in from.iter().chain(to) {
                        h.update(x.to_le_bytes());
                    }
                }
            }
            // A door's or a trapdoor's leaf stops crossings the cell relation
            // and the simulator both read (`World::leaf_stopping`, `Dense::of`):
            // two worlds that differ only in their leaves, or in whether the
            // body may set one, are two graphs. A world with no leaf hashes as
            // it did before.
            if !self.floors.leaves.is_empty() {
                h.update(b"leaves");
                h.update([u8::from(self.floors.leaf_use)]);
                for (c, l) in &self.floors.leaves {
                    for x in c {
                        h.update(x.to_le_bytes());
                    }
                    h.update(format!("{l:?}").as_bytes());
                }
            }
            h.finalize().into()
        })
    }

    /// The memo of this world's graph at `params`, shared by every world with
    /// this world's digest.
    pub(in crate::compiler::nav) fn graph_memo(&self, params: &ReachParams) -> Arc<GraphMemo> {
        // One cell per digest, taken under the lock and filled outside it: the
        // first thread to ask builds the graph, and every other thread that
        // asks for the same digest meanwhile waits for that one rather than
        // building a copy of its own — a copy that would be thrown away, and
        // would have been made the next graph's lineage with none of the
        // nodes the kept one goes on to fly.
        let key = (
            self.fingerprint(),
            format!("{}:{}", params.key(), chunks::side_here()),
        );
        let cell = Arc::clone(
            GRAPHS
                .get_or_init(|| Mutex::new(HashMap::new()))
                .lock()
                .expect("memo")
                .entry(key)
                .or_default(),
        );
        Arc::clone(cell.get_or_init(|| self.build_graph(params)))
    }

    /// What this world's reach graphs are kept under ([`let_graphs_go`]).
    pub(crate) fn reach_key(&self) -> [u8; 32] {
        self.fingerprint()
    }

    /// A new graph memo over this world at `params`, with the latest graph of
    /// its window as its lineage; it becomes the next one's.
    fn build_graph(&self, params: &ReachParams) -> Arc<GraphMemo> {
        crate::compiler::notes::mark("reach graph: build start");
        let dense = Dense::of(self);
        // A declared jump's launch cell is a premise cell too: a node whose
        // jumps differ from the lineage's is not the lineage's node.
        let premise_cells: BTreeSet<[i32; 3]> = self
            .lethal
            .iter()
            .chain(self.furniture.iter())
            .chain(self.declared_jumps.iter().map(|(from, _)| *from))
            .collect();
        // The lineage: the first graph over a world with this window, ambient
        // and launch set.
        static SEEDS: OnceLock<Mutex<HashMap<String, Arc<GraphMemo>>>> = OnceLock::new();
        let seed_key = format!(
            "{}:{}:{}:{:?}:{:?}:{}:{}",
            params.key(),
            chunks::side_here(),
            self.ambient.name(),
            dense.lo,
            dense.dims,
            self.unbounded_fall,
            self.keep_out_digest()
        );
        let seeds = SEEDS.get_or_init(|| Mutex::new(HashMap::new()));
        let seed = seeds.lock().expect("memo").get(&seed_key).cloned();
        // A snapshot's chunks are interned across the process (`Chunked`), so
        // every chunk the lineage holds alike is already its allocation.
        let extra = Raw::of(self, &dense);
        let leaf_cells: BTreeMap<[i32; 3], u16> = self
            .floors
            .leaves
            .iter()
            .map(|(c, l)| (*c, l.ordinal()))
            .collect();
        let lineage = seed.map(|base| {
            let diff = diff_against(&dense, &premise_cells, &leaf_cells, &base);
            (base, diff)
        });
        let columns = Columns::of(&dense, lineage.as_ref().map(|(b, _)| &b.columns));
        // The bank's key: the lineage's, and what a node's flights and world
        // queries read that no window cell carries — the world outside the
        // window, whether any cell is wet, whether any climb or leaf stands,
        // and the leaves outside the window.
        let bank = bank::bank(format!(
            "{seed_key}:{:?}:{}:{}",
            dense.outside,
            dense.wet,
            self.bank_digest(&dense)
        ));
        let g = Arc::new(GraphMemo {
            columns,
            extra,
            bank,
            dense,
            nodes: chunks::Table::default(),
            flown: chunks::Table::default(),
            lineage: lineage.map(|(b, d)| (Arc::downgrade(&b), d)),
            premise_cells,
            leaf_cells,
            closures: Mutex::new(Vec::new()),
            taking: Mutex::new(()),
        });
        // The latest graph is the next one's lineage: configurations are asked
        // about in story order, and the one before differs least.
        seeds.lock().expect("memo").insert(seed_key, Arc::clone(&g));
        if crate::compiler::notes::timing() {
            crate::compiler::notes::mark(&format!(
                "reach graph: built, window {:?} at {:?}, lineage {}, lineage diff {} cell(s), premise {}, leaves {}, keep-out {}, unbounded fall {}, ambient {}, world {}",
                g.dense.dims,
                g.dense.lo,
                g.lineage.is_some(),
                g.lineage.as_ref().map_or(0, |(_, d)| d.len()),
                g.premise_cells.len(),
                g.leaf_cells.len(),
                self.keep_out.len(),
                self.unbounded_fall,
                self.ambient.name(),
                self.fingerprint()
                    .iter()
                    .take(4)
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>()
            ));
        }
        g
    }

    /// What a node's world queries read beyond the cells round it: the climb
    /// holds and whether the world keeps a climb. (The declared jumps out of
    /// a node are the node's own, [`World::jumps_from`].)
    /// The leg's keep-out volumes ([`World::keep_out`]), which every rest
    /// state judges and no window cell carries: part of the lineage's key and
    /// so of the bank's. Empty for a world with none.
    fn keep_out_digest(&self) -> String {
        if self.keep_out.is_empty() {
            return String::new();
        }
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        for (id, (lo, hi)) in &self.keep_out {
            h.update(id.as_bytes());
            for x in lo.iter().chain(hi) {
                h.update(x.to_le_bytes());
            }
        }
        h.finalize().iter().map(|b| format!("{b:02x}")).collect()
    }

    /// What a node's world queries read that no window cell's code or raw
    /// fact ([`Raw`]) carries: whether the world keeps any climb (the climb
    /// moves' guard); whether it holds any leaf, and whether the body may set
    /// one a hand opens (the crossing rule's guard and premise); and every
    /// leaf outside the window, which no window cell records. A leaf inside
    /// the window is its cell's ([`Raw::at`]), so a door moved in one place
    /// misses only the nodes that read its cells. Nothing else the climb
    /// rule holds (what keeps each climbable, what the map holds and the
    /// world does not) is read by a node: the climbables themselves are the
    /// snapshot's codes.
    fn bank_digest(&self, dense: &Dense) -> String {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update([u8::from(self.has_climbs())]);
        if !self.floors.leaves.is_empty() {
            h.update(b"leaves");
            h.update([u8::from(self.floors.leaf_use)]);
            for (c, l) in &self.floors.leaves {
                if dense.index(*c).is_none() {
                    for x in c {
                        h.update(x.to_le_bytes());
                    }
                    h.update(l.ordinal().to_le_bytes());
                }
            }
        }
        h.finalize().iter().map(|b| format!("{b:02x}")).collect()
    }

    /// Where the declared jumps out of `c` land, in declaration order: the one
    /// move the walk relation lends a node from beyond the cells round it.
    fn jumps_from(&self, c: [i32; 3]) -> Vec<[i32; 3]> {
        self.declared_jumps
            .iter()
            .filter(|(from, _)| *from == c)
            .map(|(_, to)| *to)
            .collect()
    }

    /// The killing volumes near the inclusive cell box `b`, as [`bank`]
    /// compares them: every volume [`World::lethal_near`] could find near a
    /// box inside it.
    fn volumes_near(&self, b: ([i32; 3], [i32; 3])) -> bank::Volumes {
        let mut v: bank::Volumes = self
            .lethal_regions
            .iter()
            .map(|(_, r)| *r)
            .filter(|v| bank::near(v, &b))
            .collect();
        v.sort_unstable();
        v
    }

    /// **The rest states of the reach graph a body holds with its body in
    /// `c`**: `c` itself where it is a rest state ([`World::rest_kind`]), and
    /// the water rest state under it ([`RestKind::Afloat`],
    /// [`RestKind::Submerged`]) whose head is in `c` — a body afloat on a sea
    /// whose surface lies one cell under a plane has its head in that plane.
    /// A standing or holding body under `c` is not counted: its feet are not
    /// in `c` and it does not pass through `c` unless it moves there. The one
    /// answer to "where does a body in this cell rest" that the seam profile
    /// (`DW0877`) and the contract's swum water ([`swum_at`](World::swum_at))
    /// both ask, so the two cannot drift on what water holds.
    pub fn rests_with_body_in(&self, c: [i32; 3]) -> Vec<[i32; 3]> {
        let mut out = Vec::with_capacity(2);
        if self.rest_kind(c).is_some() {
            out.push(c);
        }
        out.extend(self.swum_at(c).into_iter().filter(|x| *x != c));
        out
    }

    /// **The water rest states a body swims in with its feet or head in
    /// `c`**: `c` and the cell under it, each where it is
    /// [`RestKind::Afloat`] or [`RestKind::Submerged`].
    pub fn swum_at(&self, c: [i32; 3]) -> Vec<[i32; 3]> {
        [c, [c[0], c[1] - 1, c[2]]]
            .into_iter()
            .filter(|x| {
                matches!(
                    self.rest_kind(*x),
                    Some(RestKind::Afloat | RestKind::Submerged)
                )
            })
            .collect()
    }

    /// The rest state `c` holds a body in, if any (spec-0113 §4.1).
    ///
    /// **The one answer to where a body rests** (spec-0151 §6): a reader
    /// outside `nav::world` asks this relation, the edges out of a state or the
    /// closure, and never a predicate the relation is made of — those are
    /// private to the world. Standing here counts a fence, wall or gate top a
    /// body perches on.
    ///
    /// ```
    /// use delvec::compiler::nav::{RestKind, World};
    /// let w = World::from_solid_cells([[0, 64, 0]].into());
    /// assert_eq!(w.rest_kind([0, 65, 0]), Some(RestKind::Standing));
    /// assert_eq!(w.rest_kind([0, 66, 0]), None);
    /// ```
    ///
    /// Each predicate it is made of, named from outside, does not compile:
    ///
    /// ```compile_fail
    /// let w = delvec::compiler::nav::World::from_solid_cells([[0, 64, 0]].into());
    /// w.is_standable([0, 65, 0]);
    /// ```
    ///
    /// ```compile_fail
    /// let w = delvec::compiler::nav::World::from_solid_cells([[0, 64, 0]].into());
    /// w.standable([0, 65, 0]);
    /// ```
    ///
    /// ```compile_fail
    /// let w = delvec::compiler::nav::World::from_solid_cells([[0, 64, 0]].into());
    /// w.standable_fp([0, 65, 0], &delvec::compiler::nav::Footprint::player());
    /// ```
    ///
    /// ```compile_fail
    /// let w = delvec::compiler::nav::World::from_solid_cells([[0, 64, 0]].into());
    /// w.is_occupied([0, 65, 0]);
    /// ```
    ///
    /// ```compile_fail
    /// let w = delvec::compiler::nav::World::from_solid_cells([[0, 64, 0]].into());
    /// w.climb_cell_fp([0, 65, 0], &delvec::compiler::nav::Footprint::player());
    /// ```
    ///
    /// ```compile_fail
    /// let w = delvec::compiler::nav::World::from_solid_cells([[0, 64, 0]].into());
    /// w.holds_body([0, 65, 0]);
    /// ```
    pub fn rest_kind(&self, c: [i32; 3]) -> Option<RestKind> {
        let fp = Footprint::player();
        if self.is_water(c) || self.ambient_water(c) {
            let up = [c[0], c[1] + 1, c[2]];
            return Some(
                if self.is_water(up) || self.ambient_water(up) || self.is_occupied(up) {
                    RestKind::Submerged
                } else {
                    RestKind::Afloat
                },
            );
        }
        if self.standable_fp(c, &fp) || self.perch_feet_16_player(c) {
            return Some(RestKind::Standing);
        }
        if self.climb_cell_fp(c, &fp) {
            return Some(RestKind::Holding);
        }
        None
    }

    /// **Whether `c` is a plain-sea cell** (ADR-0037 §2): a submerged rest
    /// state each of whose six neighbours lies inside the window and holds a
    /// water rest state, with no collision top in the 3 × 3 × 2 cells round it
    /// and over it — so [`World::expand`] gives it exactly the six dives: no
    /// climb out, no open-sea flag, no launch. The closure keeps such a cell
    /// as a state and nothing else: [`World::close`] floods it with its
    /// component rather than expanding it, and [`Reach::succ`] and
    /// [`Reach::preds`] compute its dives ([`plain_dives`]). A pure fact of
    /// the world: no closure order enters it.
    fn plain_sea(&self, dense: &Dense, c: [i32; 3]) -> bool {
        if !summarising() || self.rest_kind(c) != Some(RestKind::Submerged) {
            return false;
        }
        for dx in -1..=1 {
            for dz in -1..=1 {
                for dy in 0..=1 {
                    if top_of(dense.code([c[0] + dx, c[1] + dy, c[2] + dz])).is_some() {
                        return false;
                    }
                }
            }
        }
        six_of(c).into_iter().all(|n| {
            dense.inside(n)
                && matches!(
                    self.rest_kind(n),
                    Some(RestKind::Afloat | RestKind::Submerged)
                )
        })
    }

    /// Whether a body in the water at `c` stands: the water is one cell deep
    /// over a floor, with air over it — the shallows a body wades.
    pub fn wades(&self, c: [i32; 3]) -> bool {
        let up = [c[0], c[1] + 1, c[2]];
        (self.is_water(c) || self.ambient_water(c))
            && self.is_solid([c[0], c[1] - 1, c[2]])
            && !(self.is_water(up) || self.ambient_water(up) || self.is_occupied(up))
    }

    /// Whether a body in `c` stands on a fence, wall or gate top — a standing
    /// rest state the walk relation never stands a body in (spec-0113 §4.1).
    pub fn is_perched(&self, c: [i32; 3]) -> bool {
        !self.standable_fp(c, &Footprint::player()) && self.perch_feet_16_player(c)
    }

    /// Whether a body in `c` would stand on the top of a wall that may not be
    /// there: one a write nothing forces, a loop's slab or a frame may lay
    /// ([`World::with_unforced`]). A real barrier's top is a rest; this is none.
    pub fn perches_on_doubt(&self, c: [i32; 3]) -> bool {
        self.pinned.contains(&[c[0], c[1] - 1, c[2]]) && self.is_perched(c)
    }

    /// **The feet height of a body perched in `c`** ([`World::is_perched`]):
    /// the barrier's collision top under it, as [`feet_of`] reads a support —
    /// `None` where no body perches.
    pub(in crate::compiler::nav::world) fn perched_feet(&self, c: [i32; 3]) -> Option<f64> {
        if !self.is_perched(c) {
            return None;
        }
        top_of(BARRIER).map(|t| f64::from(c[1] - 1) + t)
    }

    fn perch_feet_16_player(&self, c: [i32; 3]) -> bool {
        let fp = Footprint::player();
        let support = [c[0], c[1] - 1, c[2]];
        (self.tall.contains(&support) || self.use_gates.contains(&support))
            && (0..=2).all(|dy| !self.is_occupied([c[0], c[1] + dy, c[2]]))
            && !self.meets_lethal_fp(c, &fp)
    }

    /// Whether a body's box at `st` meets a killing volume of this world.
    fn kills(&self, st: &State) -> bool {
        if self.lethal_regions.is_empty() {
            return false;
        }
        let body =
            delvewright_dsl::metrics::Body::new(delvewright_dsl::metrics::PLAYER_WIDTH, st.height);
        self.lethal_regions.iter().any(|(_, (lo, hi))| {
            delvewright_dsl::metrics::body_meets_volume(st.pos, body, *lo, *hi)
        })
    }

    /// Whether a killing volume reaches into the box `b`.
    fn lethal_near(&self, b: &Aabb) -> bool {
        self.lethal_regions.iter().any(|(_, (lo, hi))| {
            (0..3).all(|i| {
                f64::from(lo[i]) <= b.max[i] + 1.0 && f64::from(hi[i]) + 1.0 >= b.min[i] - 1.0
            })
        })
    }

    /// The cells the world is asked about a node `c` itself ([`bank`]): its
    /// rest state, its walk and its climb (a step to the four cells beside it,
    /// one up or down, standable with a floor under and two cells of room),
    /// the support and launch column, and what [`World::rest_kind`] asks
    /// about where a declared jump out of it lands.
    fn node_boxes(&self, c: [i32; 3]) -> Vec<bank::Box3> {
        let mut out = vec![(
            [c[0] - 1, c[1] - 2, c[2] - 1],
            [c[0] + 1, c[1] + COLUMN as i32, c[2] + 1],
        )];
        for (from, to) in &self.declared_jumps {
            if *from == c {
                out.push(rest_box(*to));
            }
        }
        out
    }

    /// Every edge out of `c` (spec-0113 §4.3), computed over `memo`'s snapshot.
    fn expand(
        &self,
        memo: &GraphMemo,
        params: &ReachParams,
        c: [i32; 3],
        wanted: Quadrants,
        banked: Option<&bank::Expansion<'_>>,
    ) -> NodeEdges {
        self.expand_with(memo, params, c, wanted, banked, &shared_edges)
    }

    /// [`World::expand`], finding its nodes' shared edge tables by `find`.
    fn expand_with(
        &self,
        memo: &GraphMemo,
        params: &ReachParams,
        c: [i32; 3],
        wanted: Quadrants,
        banked: Option<&bank::Expansion<'_>>,
        find: FindEdges<'_>,
    ) -> NodeEdges {
        let fly_launches = wanted != 0;
        let track = banked.map(|b| &b.track);
        let leaf_watch = bank::LeafWatch::open(track.is_some());
        if let Some(t) = track {
            for (lo, hi) in self.node_boxes(c) {
                t.mark_box(lo, hi);
            }
        }
        let fp = Footprint::player();
        let mut out = NodeEdges {
            kind: self.rest_kind(c),
            ..NodeEdges::default()
        };
        let Some(kind) = out.kind else {
            return out;
        };
        let dense = &memo.dense;
        let mut edges: Edges = HashMap::default();
        // A node's launches land in a few cells many times over: each cell's
        // rest state is asked of the world once a run (so each run notes the
        // cells it asks about).
        let kinds: std::cell::RefCell<
            HashMap<[i32; 3], Option<RestKind>, std::hash::BuildHasherDefault<flights::Mix>>,
        > = std::cell::RefCell::default();
        let accept = |to: [i32; 3], want: RestKind| -> bool {
            let k = *kinds.borrow_mut().entry(to).or_insert_with(|| {
                if let Some(t) = track {
                    let (lo, hi) = rest_box(to);
                    t.mark_box(lo, hi);
                }
                self.rest_kind(to)
            });
            match k {
                Some(k) => k == want || (want == RestKind::Standing && k == RestKind::Holding),
                None => false,
            }
        };
        match kind {
            RestKind::Afloat | RestKind::Submerged => {
                if matches!(self.ambient, Ambient::Ocean(_)) && dense.on_rim(c) {
                    out.open_sea = true;
                }
                for d in [
                    [1, 0, 0],
                    [-1, 0, 0],
                    [0, 1, 0],
                    [0, -1, 0],
                    [0, 0, 1],
                    [0, 0, -1],
                ] {
                    let n = [c[0] + d[0], c[1] + d[1], c[2] + d[2]];
                    if dense.inside(n)
                        && matches!(
                            self.rest_kind(n),
                            Some(RestKind::Afloat | RestKind::Submerged)
                        )
                    {
                        edges.entry((n, EdgeKind::Dive)).or_insert((None, false));
                    }
                }
                // Out of the water: pressed into whatever is beside, the jump
                // held, from low in the cell and from its top.
                let beside =
                    (-1..=1)
                        .flat_map(|dx| (-1..=1).map(move |dz| [c[0] + dx, c[1], c[2] + dz]))
                        .chain((-1..=1).flat_map(|dx| {
                            (-1..=1).map(move |dz| [c[0] + dx, c[1] + 1, c[2] + dz])
                        }))
                        .any(|n| top_of(dense.code(n)).is_some());
                if beside {
                    self.climb_out(memo, params, c, &mut edges, &mut out);
                }
            }
            RestKind::Standing | RestKind::Holding if !fly_launches => {
                // The cell relation: the walk and the climb, a wade in and a
                // straight drop into the next column — moves the launches below
                // make too, taken first because they are cheap.
                let walks = self.neighbors_fp(c, &fp);
                for n in self.moves_of(c, &fp) {
                    if self.rest_kind(n).is_some() {
                        let kind = if self.climb_cell_fp(n, &fp) || self.climb_cell_fp(c, &fp) {
                            EdgeKind::Climb
                        } else if walks.contains(&n) {
                            EdgeKind::Walk
                        } else {
                            EdgeKind::Fall
                        };
                        edges.entry((n, kind)).or_insert((None, false));
                    }
                }
                if kind == RestKind::Holding {
                    for n in self.climb_moves_fp(c, &fp) {
                        edges.entry((n, EdgeKind::Climb)).or_insert((None, false));
                    }
                }
            }
            RestKind::Standing | RestKind::Holding => {
                for n in self.neighbors_fp(c, &fp) {
                    if self.rest_kind(n).is_some() {
                        let kind = if self.climb_cell_fp(n, &fp) || self.climb_cell_fp(c, &fp) {
                            EdgeKind::Climb
                        } else {
                            EdgeKind::Walk
                        };
                        edges.entry((n, kind)).or_insert((None, false));
                    }
                }
                if kind == RestKind::Holding {
                    for n in self.climb_moves_fp(c, &fp) {
                        edges.entry((n, EdgeKind::Climb)).or_insert((None, false));
                    }
                }
                let holding = kind == RestKind::Holding;
                let support = dense.code([c[0], c[1] - 1, c[2]]);
                let mut column = [0; COLUMN];
                for (i, v) in column.iter_mut().enumerate() {
                    *v = dense.code([c[0], c[1] + i as i32, c[2]]);
                }
                let class = template_class(&(support, column, holding, params.key()), params);
                let killed = |st: &State| self.kills(st);
                let edge_memo: EdgeMemo = std::cell::RefCell::new(HashMap::default());
                // Its cells are among the node's own (`node_boxes`).
                let local = Local::new(dense, c, track);
                // The flight memo is walked through a reader that notes
                // nothing: a kept flight may read on past where this one ends
                // (a deeper floor, a world without this one's volumes), and
                // what a node records is what its own flights read.
                // The flight memo is walked through the slots without
                // noting; the cells a walk read are kept for a kept
                // flight to note.
                let mut walked: Vec<[i32; 3]> = Vec::with_capacity(1024);
                let near = NearStart::new(&local);
                // An edge position read cells: a launch that takes it from the
                // memo reads them too, for the run it is in.
                // Nodes whose cells round them hold the same codes find the same
                // edge positions: those read inside the box are shared.
                let shared = find(&near.codes);
                let edge_at = |dir: [f64; 2], compute: &dyn Fn() -> Option<[f64; 3]>| {
                    let k = (dir[0].to_bits(), dir[1].to_bits());
                    let held = edge_memo.borrow().get(&k).copied();
                    if let Some((v, b)) = held {
                        if let (Some(t), Some(b)) = (track, b) {
                            t.extend(b);
                        }
                        return v;
                    }
                    if let Some(v) = shared
                        .as_ref()
                        .and_then(|t| t.read().expect("edges").get(&k).copied())
                    {
                        // Read inside the box, so no cell to note: the
                        // node's own memo answers the direction's other
                        // launches and runs.
                        edge_memo.borrow_mut().insert(k, (v, None));
                        return v;
                    }
                    near.escaped.set(false);
                    let saved = track.map(|t| t.begin_scope());
                    let v = compute();
                    let b = track.and_then(|t| t.end_scope(saved.flatten()));
                    match &shared {
                        Some(t) if !near.escaped.get() => {
                            t.write().expect("edges").insert(k, v);
                        }
                        _ => {
                            edge_memo.borrow_mut().insert(k, (v, b));
                        }
                    }
                    v
                };
                // The box the launches read: the cell's own neighbourhood, and
                // every swept box grown by the cells a tick and a landing read
                // around it.
                let mut read: bank::Box3 = (
                    [c[0] - 2, c[1] - 2, c[2] - 2],
                    [c[0] + 2, c[1] + COLUMN as i32 + 1, c[2] + 2],
                );
                let grow = |into: &mut Option<bank::Box3>, b: &Aabb| {
                    let lo = [
                        cell_floor(b.min[0]) - 2,
                        cell_floor(b.min[1]) - 3,
                        cell_floor(b.min[2]) - 2,
                    ];
                    let hi = [
                        cell_floor(b.max[0]) + 2,
                        cell_floor(b.max[1]) + 3,
                        cell_floor(b.max[2]) + 2,
                    ];
                    *into = Some(match *into {
                        None => (lo, hi),
                        Some((a, b)) => (
                            [a[0].min(lo[0]), a[1].min(lo[1]), a[2].min(lo[2])],
                            [b[0].max(hi[0]), b[1].max(hi[1]), b[2].max(hi[2])],
                        ),
                    });
                };
                let n = class.arcs.len();
                let runs = if banked.is_some() { bank::GROUPS } else { 1 };
                // The leaf cells the node's own queries read are read.
                if let Some(b) = leaf_watch.since() {
                    read = bank::union(Some(read), Some(b)).expect("a box");
                }
                for g in 0..runs {
                    let (lo, hi) = (g * n / runs, (g + 1) * n / runs);
                    if let Some(b) = banked {
                        b.begin_run();
                    }
                    let summary = match banked.and_then(|b| b.reuse(g, runs)) {
                        Some(s) => s,
                        None => {
                            // A run reads what it reads whatever the runs
                            // before it read, or took as written: the cells,
                            // the rest states and the edge positions that
                            // read a cell are its own (one that read only the
                            // launch cell's box, read before the first run,
                            // is every run's).
                            kinds.borrow_mut().clear();
                            edge_memo.borrow_mut().retain(|_, (_, b)| b.is_none());
                            local.next_run();
                            leaf_watch.since();
                            let mut gedges: Edges = HashMap::default();
                            let mut gout = NodeEdges::default();
                            let mut gread: Option<bank::Box3> = None;
                            for arc in &class.arcs[lo..hi] {
                                if !arc.members.iter().any(|l| l.serves(wanted)) {
                                    continue;
                                }
                                let matches =
                                    arc.read.iter().all(|(r, code)| local.code(*r) == *code)
                                        && !arc.swept.is_some_and(|b| {
                                            self.lethal_near(&b.offset([
                                                f64::from(c[0]),
                                                f64::from(c[1]),
                                                f64::from(c[2]),
                                            ]))
                                        });
                                if let Some(b) = arc.swept {
                                    grow(
                                        &mut gread,
                                        &b.offset([
                                            f64::from(c[0]),
                                            f64::from(c[1]),
                                            f64::from(c[2]),
                                        ]),
                                    );
                                }
                                if matches {
                                    gout.credited += 1;
                                    let l = arc.members[0];
                                    self.record(
                                        c,
                                        &arc.outcome,
                                        &l,
                                        &accept,
                                        &mut gedges,
                                        &mut gout,
                                    );
                                    continue;
                                }
                                for l in arc.members.iter().filter(|l| l.serves(wanted)) {
                                    gout.simulated += 1;
                                    let at = [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])];
                                    let bottom = dense.bottom() - c[1];
                                    let kills = |st: &State| {
                                        let mut s = *st;
                                        s.pos = [
                                            st.pos[0] + at[0],
                                            st.pos[1] + at[1],
                                            st.pos[2] + at[2],
                                        ];
                                        killed(&s)
                                    };
                                    let flown = match launch_start(
                                        &near,
                                        [0, 0, 0],
                                        holding,
                                        l,
                                        Some(&edge_at),
                                    ) {
                                        Start::Done(o, swept) => Flown::Here(o, swept),
                                        Start::Run(st, press) => {
                                            let key = flights::Key::new(
                                                l,
                                                &st,
                                                press,
                                                dense.wet,
                                                params.unbounded_fall,
                                            );
                                            // Flown through each reader's own type, so
                                            // the simulator's reads are not dispatched.
                                            macro_rules! run_here {
                                                ($codes:expr) => {
                                                    run(
                                                        $codes,
                                                        [0, 0, 0],
                                                        l,
                                                        st,
                                                        press,
                                                        params.unbounded_fall,
                                                        bottom,
                                                        &kills,
                                                    )
                                                };
                                            }
                                            match flights::lookup(&key, &local, &mut walked) {
                                                Some(leaf)
                                                    if leaf.holds_at(bottom)
                                                        && !leaf.swept.is_some_and(|b| {
                                                            self.lethal_near(&b.offset(at))
                                                        }) =>
                                                {
                                                    // The kept flight is this
                                                    // one: the cells it read
                                                    // are read here, as flying
                                                    // would read them.
                                                    for r in &walked {
                                                        local.code(*r);
                                                    }
                                                    #[cfg(test)]
                                                    MEMO_ANSWERS.with(|m| {
                                                        m.set((m.get().0 + 1, m.get().1))
                                                    });
                                                    Flown::Kept(leaf)
                                                }
                                                Some(_) => {
                                                    #[cfg(test)]
                                                    MEMO_ANSWERS.with(|m| {
                                                        m.set((m.get().0, m.get().1 + 1))
                                                    });
                                                    let f = run_here!(&local);
                                                    Flown::Here(f.outcome, f.swept)
                                                }
                                                None => {
                                                    let reads = flights::Reads::new(&local);
                                                    let f = run_here!(&reads);
                                                    flights::record(key, reads, &f);
                                                    Flown::Here(f.outcome, f.swept)
                                                }
                                            }
                                        }
                                    };
                                    let (o, swept) = match &flown {
                                        Flown::Here(o, swept) => (o, *swept),
                                        Flown::Kept(leaf) => (&leaf.outcome, leaf.swept),
                                    };
                                    if let Some(b) = swept {
                                        grow(&mut gread, &b.offset(at));
                                    }
                                    self.record(c, o, l, &accept, &mut gedges, &mut gout);
                                }
                            }
                            // The leaf cells the run's landings read grow the
                            // node's read box as its sweeps do.
                            bank::Summary {
                                edges: sorted_edges(gedges),
                                leaves_world: gout.leaves_world,
                                dies: gout.dies,
                                simulated: gout.simulated,
                                credited: gout.credited,
                                grown: bank::union(gread, leaf_watch.since()),
                            }
                        }
                    };
                    // Runs merge in their order, as their launches would:
                    // the first to name an edge names it.
                    for (k, v) in &summary.edges {
                        edges.entry(*k).or_insert(*v);
                    }
                    out.leaves_world |= summary.leaves_world;
                    if let Some(d) = summary.dies {
                        out.dies.get_or_insert(d);
                    }
                    out.simulated += summary.simulated;
                    out.credited += summary.credited;
                    if let Some((a, b)) = summary.grown {
                        for i in 0..3 {
                            read.0[i] = read.0[i].min(a[i]);
                            read.1[i] = read.1[i].max(b[i]);
                        }
                    }
                    if let (Some(b), Some(t)) = (banked, track) {
                        b.ran(t.end_run(), summary);
                    }
                }
                out.read = Some(read);
            }
        }
        out.edges = sorted_edges(edges)
            .into_iter()
            .map(|((to, kind), (yaw, sprint))| Edge {
                to,
                kind,
                yaw,
                sprint,
            })
            .collect();
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn record(
        &self,
        c: [i32; 3],
        outcome: &Outcome,
        l: &Launch,
        accept: &dyn Fn([i32; 3], RestKind) -> bool,
        edges: &mut Edges,
        out: &mut NodeEdges,
    ) {
        match outcome {
            Outcome::LeftWorld => {
                out.leaves_world = true;
                out.dies.get_or_insert(Death::Void);
            }
            Outcome::Rest(cells, kind) => {
                for (rel, rest) in cells {
                    let to = [c[0] + rel[0], c[1] + rel[1], c[2] + rel[2]];
                    if to != c && accept(to, *rest) {
                        edges.entry((to, *kind)).or_insert((
                            Some(l.yaw.round() as i16),
                            !matches!(l.mode, Mode::WalkOff | Mode::Creep),
                        ));
                    }
                }
            }
            Outcome::Dead(d @ (Death::Lava | Death::Fall | Death::Void)) => {
                out.dies.get_or_insert(*d);
            }
            Outcome::Nowhere | Outcome::Dead(Death::Volume) => {}
        }
    }

    /// **Whether a body afloat in `c` climbs out onto the standing cell `to`**,
    /// as the reach graph flies it ([`World::climb_out`]): one of the simulated
    /// ways out of the water lands a body standing in `to`. The route's swim
    /// asks it where the cell band ([`super::AFLOAT_CLIMB_OUT_CELLS`]) stops
    /// short of a floor whose top a partial support brings back into reach — a
    /// lily pad on the water, whose standing cell is two over the water's top
    /// cell and whose floor is two sixteenths over the band's.
    pub(in crate::compiler::nav) fn climbs_out_onto(&self, c: [i32; 3], to: [i32; 3]) -> bool {
        let params = ReachParams::shipped(self.unbounded_fall);
        let memo = self.graph_memo(&params);
        let mut edges: Edges = HashMap::default();
        let mut out = NodeEdges::default();
        self.climb_out(&memo, &params, c, &mut edges, &mut out);
        edges.contains_key(&(to, EdgeKind::Climb))
    }

    /// The simulated ways out of the water at `c`: facing every sixteenth of a
    /// turn, forward with the jump held, from the cell's foot and its top.
    fn climb_out(
        &self,
        memo: &GraphMemo,
        params: &ReachParams,
        c: [i32; 3],
        edges: &mut Edges,
        out: &mut NodeEdges,
    ) {
        let body = Attributes::PLAYER;
        let world = Sim(&memo.dense);
        for k in 0..CLIMB_OUT_FACINGS {
            let yaw = f64::from(k) * (360.0 / f64::from(CLIMB_OUT_FACINGS)) - 180.0;
            for lift in CLIMB_OUT_LIFTS {
                out.simulated += 1;
                let mut st = State::standing(
                    [
                        f64::from(c[0]) + 0.5,
                        f64::from(c[1]) + lift,
                        f64::from(c[2]) + 0.5,
                    ],
                    &body,
                );
                st.on_ground = false;
                let mut input = Input::forward(yaw);
                input.jump = true;
                let mut left_water = false;
                for _ in 0..60 {
                    sim::tick(&world, &body, Rules::Game, &mut st, &input);
                    if self.kills(&st) || st.in_lava {
                        break;
                    }
                    if !params.unbounded_fall && st.landing_damage >= body.max_health {
                        break;
                    }
                    if !st.in_water {
                        left_water = true;
                    }
                    if left_water && st.on_ground && !st.in_water {
                        for to in landing_cells(&memo.dense, &body, st.pos) {
                            if self.rest_kind(to) == Some(RestKind::Standing) {
                                edges
                                    .entry((to, EdgeKind::Climb))
                                    .or_insert((Some(yaw.round() as i16), false));
                            }
                        }
                        break;
                    }
                }
            }
        }
    }

    /// **Where a body can be** from `roots`: the closure of the reach graph
    /// (spec-0113 §4), built at the shipped launch set.
    pub fn body_reach(&self, roots: &[[i32; 3]]) -> Arc<Reach> {
        self.body_reach_at(roots, &ReachParams::shipped(self.unbounded_fall))
    }

    /// **Every edge of the reach graph out of `c`**: its cell relation and
    /// every launch of the launch set, flown — where one movement takes a body
    /// standing, swimming or holding in `c`. Empty when `c` is no rest state.
    pub fn body_edges(&self, c: [i32; 3]) -> Vec<Edge> {
        let params = ReachParams::shipped(self.unbounded_fall);
        let memo = self.graph_memo(&params);
        let mut out = self.expand(&memo, &params, c, 0, None).edges;
        if matches!(
            self.rest_kind(c),
            Some(RestKind::Standing | RestKind::Holding)
        ) {
            out.extend(
                self.flown(&memo, &params, c, ALL_QUADRANTS)
                    .edges
                    .iter()
                    .cloned(),
            );
        }
        out.sort();
        out.dedup_by(|a, b| a.to == b.to && a.kind == b.kind);
        out
    }

    /// **Every rest state a body reaches from `seeds` by the reach graph's
    /// moves, confined by `confinement`**: the closure of [`World::body_edges`]
    /// in which a move is taken only where the confinement admits it — the
    /// cells a body may rest in, and a licence between declared regions
    /// ([`super::Confinement`]). A seed that is no rest state is kept and moves
    /// nowhere.
    ///
    /// The one confined walk over the graph: a consumer that adds a
    /// confinement of its own (a declared edge's licence, a wall's plane, the
    /// ways a plan cut) states it as one of the shared shapes and keeps no walk
    /// or admission of its own. Unconfined it reaches exactly the states
    /// [`World::body_reach`] does (`compiler::nav::world::reach::agreement`).
    /// Over a world of one piece ([`World::of_piece`]) no move leads out of
    /// the piece's box, whatever the confinement says: the one confinement every
    /// per-piece reader shares, so none can forget it.
    pub fn body_flood(
        &self,
        seeds: &[[i32; 3]],
        confinement: &super::Confinement<'_>,
    ) -> BTreeSet<[i32; 3]> {
        // Taken as [`World::body_reach_at`] takes a closure: the cell
        // relation's moves first, then the launches of each standing or
        // holding state toward the directions its envelope still asks for
        // ([`World::envelope_open`], read against the cells this flood holds),
        // then the cell relation again from what they reached, until no state
        // has a direction left to fly. A direction the envelope does not ask
        // for holds no cell a body could rest in that the flood lacks, so a
        // launch flown there would only land where the flood already is: the
        // set is the closure of [`World::body_edges`] under the confinement,
        // with no launch flown that could not add to it. The states are taken
        // in cell order, their flights in chunks as `body_reach_at` takes
        // them, so the work and the answer are both deterministic.
        let params = ReachParams::shipped(self.unbounded_fall);
        let memo = self.graph_memo(&params);
        let mut seen: BTreeSet<[i32; 3]> = seeds.iter().copied().collect();
        // What the envelope reads the flood's cells through: the window's
        // bitmap, and the cells outside the window by name.
        let mut held = Reach::default();
        let hold = |held: &mut Reach, c: [i32; 3]| {
            held.states.insert(&memo.dense, c, RestKind::Standing);
        };
        for c in &seen {
            hold(&mut held, *c);
        }
        let mut flown: HashMap<[i32; 3], Quadrants> = HashMap::new();
        // The cells reached since the last round asked its launches: the
        // only ones the next round need ask ([`World::round`]).
        let mut fresh: Vec<[i32; 3]> = seen.iter().copied().collect();
        let take = |seen: &mut BTreeSet<[i32; 3]>,
                    held: &mut Reach,
                    fresh: &mut Vec<[i32; 3]>,
                    next: &mut Vec<[i32; 3]>,
                    cur: [i32; 3],
                    edges: &[Edge]| {
            for edge in edges {
                if !seen.contains(&edge.to)
                    && self.in_piece(edge.to)
                    && confinement.admits(cur, edge.to)
                {
                    seen.insert(edge.to);
                    hold(held, edge.to);
                    fresh.push(edge.to);
                    next.push(edge.to);
                }
            }
        };
        let close = |seen: &mut BTreeSet<[i32; 3]>,
                     held: &mut Reach,
                     fresh: &mut Vec<[i32; 3]>,
                     mut frontier: Vec<[i32; 3]>| {
            while !frontier.is_empty() {
                let edges = self.cell_edges(&memo, &params, &frontier);
                let mut next: Vec<[i32; 3]> = Vec::new();
                for (cur, e) in frontier.iter().zip(edges) {
                    take(seen, held, fresh, &mut next, *cur, &e.edges);
                }
                next.sort_unstable();
                frontier = next;
            }
        };
        let start: Vec<[i32; 3]> = seen.iter().copied().collect();
        close(&mut seen, &mut held, &mut fresh, start);
        loop {
            let mut standing: Vec<[i32; 3]> = std::mem::take(&mut fresh)
                .into_iter()
                .filter(|c| {
                    matches!(
                        self.rest_kind(*c),
                        Some(RestKind::Standing | RestKind::Holding)
                    )
                })
                .collect();
            standing.sort_unstable();
            standing.dedup();
            let todo: Vec<[i32; 3]> = self
                .left_to_fly(&memo, &held, &standing, &|c| {
                    flown.get(&c).copied().unwrap_or(0)
                })
                .into_iter()
                .map(|(c, _)| c)
                .collect();
            if todo.is_empty() {
                break;
            }
            for chunk in todo.chunks(2048) {
                let chunk = self.left_to_fly(&memo, &held, chunk, &|c| {
                    flown.get(&c).copied().unwrap_or(0)
                });
                let out: Vec<Arc<NodeEdges>> = self.flown_all(&memo, &params, &chunk);
                let mut next: Vec<[i32; 3]> = Vec::new();
                for ((c, q), e) in chunk.iter().zip(out) {
                    *flown.entry(*c).or_insert(0) |= *q;
                    take(&mut seen, &mut held, &mut fresh, &mut next, *c, &e.edges);
                }
                next.sort_unstable();
                close(&mut seen, &mut held, &mut fresh, next);
            }
        }
        seen
    }

    /// **The route a body takes from `seeds` to the first rest state `goal`
    /// holds**, over the moves whose closure [`World::body_flood`] is under the
    /// same confinement — every edge of [`World::body_edges`] the confinement
    /// admits: the start, then each move as the cell it leaves and the edge it
    /// takes. Fewest moves first, ties broken in cell order, so a
    /// report names one route and two runs name the same one (ADR-0006).
    /// `None` when the closure holds no state `goal` holds.
    pub fn body_route(
        &self,
        seeds: &[[i32; 3]],
        confinement: &super::Confinement<'_>,
        goal: &dyn Fn([i32; 3]) -> bool,
    ) -> Option<BodyRoute> {
        if let Some(&start) = seeds.iter().filter(|s| goal(**s)).min() {
            return Some(BodyRoute {
                start,
                moves: Vec::new(),
            });
        }
        let mut came: BTreeMap<[i32; 3], ([i32; 3], Edge)> = BTreeMap::new();
        let mut end: Option<[i32; 3]> = None;
        self.confined_closure(seeds, confinement, |from, edge| {
            came.insert(edge.to, (from, edge.clone()));
            if goal(edge.to) {
                end = Some(edge.to);
                return true;
            }
            false
        });
        let mut at = end?;
        let mut moves: Vec<([i32; 3], Edge)> = Vec::new();
        while let Some((from, edge)) = came.get(&at) {
            moves.push((*from, edge.clone()));
            at = *from;
        }
        moves.reverse();
        Some(BodyRoute { start: at, moves })
    }

    /// The breadth-first confined closure [`World::body_route`] takes, over
    /// every edge of [`World::body_edges`]: each move the confinement admits
    /// into a state not yet reached is handed to `taken` (the cell it leaves
    /// and the edge), which stops the walk by returning `true`. Run to the end
    /// it is the set [`World::body_flood`] returns, which skips the launches
    /// that cannot add to it and so names no fewest-move route; the agreement
    /// test holds the two sets equal (`reach::agreement`).
    fn confined_closure(
        &self,
        seeds: &[[i32; 3]],
        confinement: &super::Confinement<'_>,
        mut taken: impl FnMut([i32; 3], &Edge) -> bool,
    ) -> BTreeSet<[i32; 3]> {
        // Taken a frontier at a time, each frontier's edges flown in parallel
        // as [`World::body_reach`] flies a round: the closure is the same set
        // whatever order its states are expanded in, since whether a move is
        // taken depends only on its two ends, and the frontier is kept in
        // cell order, so the work and the answer are both deterministic.
        let mut seen: BTreeSet<[i32; 3]> = seeds.iter().copied().collect();
        let mut frontier: Vec<[i32; 3]> = seen.iter().copied().collect();
        while !frontier.is_empty() {
            let edges: Vec<Vec<Edge>> = par_map(&frontier, |c| self.body_edges(*c));
            let mut next: BTreeSet<[i32; 3]> = BTreeSet::new();
            for (cur, out) in frontier.iter().zip(edges) {
                for edge in out {
                    if !seen.contains(&edge.to)
                        && self.in_piece(edge.to)
                        && confinement.admits(*cur, edge.to)
                    {
                        seen.insert(edge.to);
                        next.insert(edge.to);
                        if taken(*cur, &edge) {
                            return seen;
                        }
                    }
                }
            }
            frontier = next.into_iter().collect();
        }
        seen
    }

    /// The cell relation's edges of each of `cells` (no launch flown), from
    /// the graph's memo where it holds them. The nodes the memo holds are
    /// read under one lock; the rest are expanded across the cores only when
    /// there are enough of them to pay for the threads.
    fn cell_edges(
        &self,
        memo: &GraphMemo,
        params: &ReachParams,
        cells: &[[i32; 3]],
    ) -> Vec<Arc<NodeEdges>> {
        // A plain-sea cell's edges are computed, never kept in the table
        // (ADR-0037 §2).
        let mut out: Vec<Option<Arc<NodeEdges>>> = cells
            .iter()
            .map(|c| {
                if self.plain_sea(&memo.dense, *c) {
                    return Some(Arc::new(plain_node(*c)));
                }
                memo.nodes
                    .with(*c, |l| l.first().map(|(_, e)| Arc::new(e.clone())))
            })
            .collect();
        let missing: Vec<[i32; 3]> = cells
            .iter()
            .zip(&out)
            .filter(|(_, e)| e.is_none())
            .map(|(c, _)| *c)
            .collect();
        if !missing.is_empty() {
            let fresh: Vec<NodeEdges> = if missing.len() >= 64 {
                par_map(&missing, |c| self.expand(memo, params, *c, 0, None))
            } else {
                missing
                    .iter()
                    .map(|c| self.expand(memo, params, *c, 0, None))
                    .collect()
            };
            let mut fresh = missing.iter().zip(fresh);
            for (c, slot) in cells.iter().zip(out.iter_mut()) {
                if slot.is_none() {
                    let (m, e) = fresh.next().expect("one per missing node");
                    debug_assert_eq!(m, c);
                    let (_, kept) = memo.nodes.find_or_push(*c, |_| true, (0, e));
                    *slot = Some(Arc::new(kept));
                }
            }
        }
        out.into_iter().map(|e| e.expect("expanded")).collect()
    }

    /// **The floor a body reaches from `entry`**: the cells of `standable` in
    /// the unconfined closure of the reach graph's moves from `entry`
    /// ([`World::body_flood`], every move admitted) — the walk, the climb,
    /// every fall, every swim and every jump of the launch set. A cell of
    /// `entry` that is no rest state is kept and moves nowhere.
    ///
    /// The one answer every per-piece reader takes to "which floor can a body
    /// get to" over [`World::of_piece`]: `reachable-floor`, the sculpt's entry
    /// reading, the light probe's measured cells and the enclosure survey
    /// (`compiler::nav::world::reach::agreement`).
    pub fn floor_reached(
        &self,
        standable: &BTreeSet<[i32; 3]>,
        entry: &BTreeSet<[i32; 3]>,
    ) -> BTreeSet<[i32; 3]> {
        let seeds: Vec<[i32; 3]> = entry.iter().copied().collect();
        self.body_flood(&seeds, &super::Confinement::none())
            .intersection(standable)
            .copied()
            .collect()
    }

    /// **Where a body let go in `c` comes to rest**: `c` itself when it is a
    /// rest state; otherwise a body at rest with its feet at the bottom centre
    /// of `c` and no key held, flown by the graph's simulator until it stands,
    /// swims or holds, and the rest states it lands in. Empty when it dies
    /// (lava, a killing volume, a fall it does not survive) or does not come
    /// to rest within one launch's ticks.
    ///
    /// What a way in that a body falls through hands the walk beyond it: the
    /// mouth of a shaft holds nothing to stand on, and where the fall ends is
    /// the graph's to say.
    pub fn released_at(&self, c: [i32; 3]) -> Vec<[i32; 3]> {
        if self.rest_kind(c).is_some() {
            return vec![c];
        }
        let params = ReachParams::shipped(self.unbounded_fall);
        let memo = self.graph_memo(&params);
        let world = Sim(&memo.dense);
        let body = Attributes::PLAYER;
        let pos = [
            f64::from(c[0]) + 0.5,
            f64::from(c[1]),
            f64::from(c[2]) + 0.5,
        ];
        let mut st = State {
            on_ground: false,
            ..State::standing(pos, &body)
        };
        let idle = Input::default();
        for _ in 0..LAUNCH_TICKS {
            sim::tick(&world, &body, Rules::Game, &mut st, &idle);
            if self.kills(&st)
                || st.in_lava
                || (!self.unbounded_fall && st.landing_damage >= body.max_health)
            {
                return Vec::new();
            }
            let here = cell_of(st.pos);
            if st.in_water || self.rest_kind(here) == Some(RestKind::Holding) {
                return self.rest_kind(here).map(|_| vec![here]).unwrap_or_default();
            }
            if st.on_ground {
                return landing_cells(&memo.dense, &body, st.pos)
                    .into_iter()
                    .filter(|to| self.rest_kind(*to).is_some())
                    .collect();
            }
        }
        Vec::new()
    }

    /// **Fly a declared jump's window** (spec-0113 §4.4) from `from` toward
    /// `to` under `rules`: facing every whole degree within
    /// [`delvewright_dsl::metrics::DECLARED_JUMP_FACING_DEG`] of the line
    /// between the two cells, strafe `0`, the forward key (the move vector at
    /// [`delvewright_dsl::metrics::DECLARED_JUMP_INPUT`]), sprinting when
    /// `sprint`, from rest at the back of a straight run-up of `run_up` cells
    /// behind `from` along the jump's axis, the jump pressed on each of the
    /// last [`delvewright_dsl::metrics::DECLARED_JUMP_PRESS_TICKS`] supported
    /// ticks before the edge. Every launch must touch down on `to`'s support
    /// with the exact box over it by at least
    /// [`delvewright_dsl::metrics::DECLARED_JUMP_OVERLAP`] on both axes.
    /// `Ok(())` when all land; the first that does not, otherwise.
    pub fn declared_jump(
        &self,
        from: [i32; 3],
        to: [i32; 3],
        sprint: bool,
        run_up: u32,
        rules: Rules,
    ) -> Result<(), JumpMiss> {
        use delvewright_dsl::metrics as m;
        let params = ReachParams::shipped(self.unbounded_fall);
        let memo = self.graph_memo(&params);
        let world = Sim(&memo.dense);
        let body = Attributes::PLAYER;
        let axis = jump_axis(from, to);
        let back = [
            from[0] - axis[0] * run_up as i32,
            from[1],
            from[2] - axis[1] * run_up as i32,
        ];
        let Some(feet) = feet_of(&memo.dense, back) else {
            return Err(JumpMiss {
                facing: 0.0,
                press: 0,
                ended: [
                    f64::from(back[0]) + 0.5,
                    f64::from(back[1]),
                    f64::from(back[2]) + 0.5,
                ],
                rules,
            });
        };
        let Some(land_feet) = feet_of(&memo.dense, to) else {
            return Err(JumpMiss {
                facing: 0.0,
                press: 0,
                ended: [
                    f64::from(to[0]) + 0.5,
                    f64::from(to[1]),
                    f64::from(to[2]) + 0.5,
                ],
                rules,
            });
        };
        // The landing support: `to`'s own floor and the floor round it at the
        // same height the walk joins to it, out to
        // [`delvewright_dsl::metrics::DECLARED_JUMP_LANDING_REACH`] cells — the
        // far side a body that made the jump stands on, whatever cell of it a
        // facing off the line or a long run-up puts it in.
        let fp = Footprint::player();
        let reach = m::DECLARED_JUMP_LANDING_REACH as i32;
        let mut landing: Vec<[i32; 3]> = vec![to];
        let mut i = 0;
        while i < landing.len() {
            let c = landing[i];
            i += 1;
            for n in self.neighbors_walk_fp(c, &fp) {
                if !landing.contains(&n)
                    && (n[0] - to[0]).abs() <= reach
                    && (n[2] - to[2]).abs() <= reach
                    && feet_of(&memo.dense, n).is_some_and(|f| (f - land_feet).abs() < 1e-6)
                {
                    landing.push(n);
                }
            }
        }
        let (dx, dz) = (f64::from(to[0] - from[0]), f64::from(to[2] - from[2]));
        let yaw0 = (-dx).atan2(dz).to_degrees();
        let start = [f64::from(back[0]) + 0.5, feet, f64::from(back[2]) + 0.5];
        // A body at rest on a floor carries the one tick of gravity its last
        // collision left (`(0 − g)·0.98`), and stays on the ground for it.
        let rest = |p: [f64; 3]| {
            let mut st = State::standing(p, &body);
            st.vel[1] = -body.gravity * f64::from(0.98f32);
            st
        };
        let window = m::DECLARED_JUMP_FACING_DEG as i32;
        for k in -window..=window {
            let yaw = yaw0 + f64::from(k);
            let mut input = Input::forward(yaw);
            input.sprint = sprint;
            // The run without a jump: the last ticks that still start on the
            // ground with the box over the launch cell's column are the window
            // a press may come on.
            let mut st = rest(start);
            let mut supported: Vec<usize> = Vec::new();
            for t in 0..(run_up as usize + 4) * 12 {
                let over = st.on_ground && box_over_column(&st, &body, from);
                if over {
                    supported.push(t);
                }
                sim::tick(&world, &body, rules, &mut st, &input);
                if !st.on_ground && !supported.is_empty() {
                    break;
                }
            }
            let presses: Vec<usize> = supported
                .iter()
                .rev()
                .take(m::DECLARED_JUMP_PRESS_TICKS as usize)
                .copied()
                .collect();
            if presses.is_empty() {
                return Err(JumpMiss {
                    facing: yaw,
                    press: 0,
                    ended: st.pos,
                    rules,
                });
            }
            for p in presses {
                let mut st = rest(start);
                let mut airborne = false;
                let mut landed = None;
                for t in 0..400 {
                    let mut i = input;
                    i.jump = t >= p;
                    sim::tick(&world, &body, rules, &mut st, &i);
                    if self.kills(&st) || st.in_lava || st.in_water {
                        break;
                    }
                    if !self.unbounded_fall && st.landing_damage >= body.max_health {
                        break;
                    }
                    if !st.on_ground {
                        airborne = true;
                    } else if airborne {
                        landed = Some(st);
                        break;
                    }
                }
                let ok = landed.is_some_and(|l| {
                    let bb = l.aabb(&body);
                    let over = |lo: f64, hi: f64, c: i32| {
                        hi.min(f64::from(c) + 1.0) - lo.max(f64::from(c))
                    };
                    (l.pos[1] - land_feet).abs() < 1e-6
                        && landing.iter().any(|c| {
                            over(bb.min[0], bb.max[0], c[0]) >= m::DECLARED_JUMP_OVERLAP
                                && over(bb.min[2], bb.max[2], c[2]) >= m::DECLARED_JUMP_OVERLAP
                        })
                });
                if !ok {
                    return Err(JumpMiss {
                        facing: yaw,
                        press: p,
                        ended: landed.map_or(st.pos, |l| l.pos),
                        rules,
                    });
                }
            }
        }
        Ok(())
    }

    /// The straight run-up behind `from` along the jump toward `to`: how many
    /// cells, up to [`delvewright_dsl::metrics::DECLARED_JUMP_RUN_UP_CAP`], a body
    /// walks in a line into `from` — each a standing state the walk relation
    /// joins to the next.
    pub fn run_up(&self, from: [i32; 3], to: [i32; 3]) -> u32 {
        let fp = Footprint::player();
        let axis = jump_axis(from, to);
        let mut n = 0u32;
        let mut cur = from;
        while n < delvewright_dsl::metrics::DECLARED_JUMP_RUN_UP_CAP {
            let prev = [cur[0] - axis[0], cur[1], cur[2] - axis[1]];
            if !self.standable_fp(prev, &fp) || !self.neighbors_walk_fp(prev, &fp).contains(&cur) {
                break;
            }
            n += 1;
            cur = prev;
        }
        n
    }

    /// The cells [`World::body_edges`] leads to from `c`.
    pub fn body_edge_cells(&self, c: [i32; 3]) -> Vec<[i32; 3]> {
        let mut out: Vec<[i32; 3]> = self.body_edges(c).iter().map(|e| e.to).collect();
        out.dedup();
        out
    }

    /// How a body standing or holding in `c` dies by one of its launches, if
    /// any does — of lava, of a fall it does not survive or out of the world (a
    /// killing volume is the keep-out's to say).
    pub fn fatal_launch(&self, c: [i32; 3]) -> Option<Death> {
        let params = ReachParams::shipped(self.unbounded_fall);
        let memo = self.graph_memo(&params);
        if matches!(
            self.rest_kind(c),
            Some(RestKind::Standing | RestKind::Holding)
        ) {
            self.flown(&memo, &params, c, ALL_QUADRANTS).dies
        } else {
            self.expand(&memo, &params, c, ALL_QUADRANTS, None).dies
        }
    }

    /// [`World::body_reach`] from `starts` each snapped to the nearest
    /// standable cell first, as [`World::walk_region`] snaps them; a start
    /// with none within [`crate::compiler::nav::SNAP_RADIUS`] contributes nothing.
    pub fn body_reach_snapped(&self, starts: &[[i32; 3]]) -> Arc<Reach> {
        self.body_reach_snapped_within(starts, None)
    }

    /// [`World::body_reach_snapped`] under a work ceiling of `budget` rather
    /// than the world's own ([`Ceiling`], `None`): the closure a proof that
    /// must refuse a partial graph (`DW1042`) reads, and the ceiling a test
    /// lowers to make one.
    pub fn body_reach_snapped_within(
        &self,
        starts: &[[i32; 3]],
        budget: Option<u64>,
    ) -> Arc<Reach> {
        let seats: Vec<[i32; 3]> = starts
            .iter()
            .filter_map(|s| self.snap(*s, crate::compiler::nav::SNAP_RADIUS))
            .collect();
        let mut params = ReachParams::shipped(self.unbounded_fall);
        params.budget = budget;
        self.body_reach_at(&seats, &params)
    }

    /// [`World::body_reach_snapped_within`] **charged against `base`**, the
    /// world this one was derived from by a batch of writes ([`Since`]): the
    /// closure over `base` from the same starts is taken first, under the
    /// same ceiling, and returned beside this one — a `base` past the ceiling
    /// is refused before this world is asked. Where the two worlds do not
    /// share a window, an ambient, a fall rule and keep-out volumes, no flight
    /// is shared and this world's closure is charged whole.
    pub fn body_reach_snapped_since(
        &self,
        starts: &[[i32; 3]],
        budget: Option<u64>,
        base: &World,
    ) -> (Arc<Reach>, Arc<Reach>) {
        let prior = base.body_reach_snapped_within(starts, budget);
        if prior.over_budget.is_some() {
            return (Arc::clone(&prior), prior);
        }
        let mut params = ReachParams::shipped(self.unbounded_fall);
        params.budget = budget;
        let memo = self.graph_memo(&params);
        let base_memo = base.graph_memo(&params);
        let alike = memo.dense.lo == base_memo.dense.lo
            && memo.dense.dims == base_memo.dense.dims
            && self.unbounded_fall == base.unbounded_fall
            && self.ambient.name() == base.ambient.name()
            && self.keep_out_digest() == base.keep_out_digest();
        let since = alike.then(|| Since {
            diff: diff_against(
                &memo.dense,
                &memo.premise_cells,
                &memo.leaf_cells,
                &base_memo,
            ),
            base: base_memo,
            reach: Arc::clone(&prior),
        });
        let seats: Vec<[i32; 3]> = starts
            .iter()
            .filter_map(|s| self.snap(*s, crate::compiler::nav::SNAP_RADIUS))
            .collect();
        let reach = self.body_reach_charged(&seats, &params, since.as_ref());
        (prior, reach)
    }

    /// **Every cell a body can stand in** from `starts` (snapped as
    /// [`World::body_reach_snapped`] snaps them): the standing states of the
    /// reach graph — the region every proof that asks "can a player be here"
    /// reads (spec-0113 §5.1).
    pub fn body_region(&self, starts: &[[i32; 3]]) -> BTreeSet<[i32; 3]> {
        self.body_reach_snapped(starts).standing()
    }

    /// [`World::body_region`] from roots seated in the AABB that declares each
    /// ([`crate::compiler::nav::AnchorRoot`]).
    pub fn body_region_rooted(
        &self,
        roots: &[crate::compiler::nav::AnchorRoot],
    ) -> BTreeSet<[i32; 3]> {
        self.body_reach_rooted(roots).standing()
    }

    /// [`World::body_reach`] at `params`.
    ///
    /// The closure is taken in rounds. Each round first closes over the cheap
    /// edges — the cell relation of every standing and holding node, and every
    /// water node's swims and climbs out — and then flies the launch set from
    /// every standing or holding node whose **envelope** still holds a cell the
    /// closure has not reached: a cell a body could rest in, inside the columns
    /// a launch can carry it over for the fall it would take, or (under a void)
    /// a column with nothing in it. A node whose envelope holds neither cannot
    /// add a state by any launch, so its launches are not flown; the closure is
    /// the one every node's launches would give. Rounds end when no node is
    /// left to fly.
    ///
    /// The closure is shared, never copied: every caller that asks for a
    /// closure this graph already took gets the one the graph keeps. A caller
    /// that must grow it (`fly_toward`, `fly_cells`) takes its own copy then,
    /// and only then (`Arc::make_mut`).
    pub fn body_reach_at(&self, roots: &[[i32; 3]], params: &ReachParams) -> Arc<Reach> {
        self.body_reach_charged(roots, params, None)
    }

    /// [`World::body_reach_at`], each flight `since` paid for left uncharged
    /// ([`Since`], [`Reach::charged`]).
    fn body_reach_charged(
        &self,
        roots: &[[i32; 3]],
        params: &ReachParams,
        since: Option<&Since>,
    ) -> Arc<Reach> {
        let memo = self.graph_memo(params);
        let ceiling = Ceiling {
            rest_cells: memo.columns.rest_cells as u64,
            per_node: params.per_node(),
        };
        let budget = params.budget.unwrap_or_else(|| ceiling.work());
        let start: Vec<[i32; 3]> = roots
            .iter()
            .copied()
            .filter(|r| self.rest_kind(*r).is_some())
            .collect();
        let _taking = crate::par::lock(&memo.taking);
        // A closure this graph already took is this one when every root lies
        // in it and, over its own edges, the roots reach every root it was
        // taken from: then each closure holds the other.
        let done: Vec<Closure> = memo.closures.lock().expect("memo").clone();
        for (from, c) in &done {
            if start.iter().all(|r| c.states.contains_key(r)) && c.reaches_all(&start, from) {
                // A lower ceiling than the closure was taken under refuses
                // it (`DW1042`): that copy, and only that one, is its own.
                if c.charged() > budget {
                    let mut r = (**c).clone();
                    r.over_budget = Some(budget);
                    return Arc::new(r);
                }
                crate::compiler::notes::mark("reach closure: reused");
                return Arc::clone(c);
            }
        }
        let mut reach = Reach {
            ceiling,
            ..Reach::default()
        };
        let mut visits = chunks::Visits::default();
        let mut fresh: Vec<[i32; 3]> = Vec::new();
        self.close(
            &memo,
            params,
            &mut reach,
            start.clone(),
            &mut visits,
            &mut fresh,
        );
        let mut rounds = 0usize;
        loop {
            rounds += 1;
            // A round: every standing or holding state whose envelope holds a
            // cell the closure has not reached flies the launches that can
            // reach it, each judged against the closure as the round found it
            // — so which launches are flown never depends on the order the
            // chunks are visited in — and then the closure is taken over what
            // they reached. Only the states the last close reached are asked
            // ([`World::round`]): a state asked in an earlier round has
            // nothing left to fly.
            let todo = self.round(&memo, &reach, &mut fresh);
            if todo.is_empty() {
                break;
            }
            let new = self.fly_chunks(&memo, params, &mut reach, &todo, &mut visits, since);
            // The budget is refused, never truncated (`DW1042`): a closure
            // whose round passed it stops there and says so, and every proof
            // that reads it refuses the build.
            if reach.charged() > budget {
                reach.over_budget = Some(budget);
                reach.portals = visits.report();
                return Arc::new(reach);
            }
            self.close(&memo, params, &mut reach, new, &mut visits, &mut fresh);
        }
        reach.portals = visits.report();
        if crate::compiler::notes::timing() {
            crate::compiler::notes::mark(&format!(
                "reach closure: taken over {} root(s) in {rounds} round(s): {} state(s), {} simulated, {} credited",
                start.len(),
                reach.states.len(),
                reach.simulated,
                reach.credited
            ));
        }
        closure_taken(&reach);
        // The closure is kept as a copy taken in one sweep, its lists at
        // their length; the one the rounds grew is dropped here.
        let reach = Arc::new(reach.clone());
        memo.closures
            .lock()
            .expect("memo")
            .push((start, Arc::clone(&reach)));
        reach
    }

    /// Fly, of each of `cells` — standing or holding states of `reach` — the
    /// launches not yet flown that can carry a body toward a cell a body could
    /// rest in that `settled` does not hold, or out of the world
    /// ([`World::envelope_toward`]), and close over what they reach. Every
    /// launch it leaves out lands, if anywhere, on a cell `settled` holds.
    /// With `one`, only the first such direction of each cell is flown.
    /// Whether any launch was flown.
    pub fn fly_toward(
        &self,
        reach: &mut Arc<Reach>,
        cells: &[[i32; 3]],
        settled: &dyn Fn([i32; 3]) -> bool,
        one: bool,
    ) -> bool {
        let params = ReachParams::shipped(self.unbounded_fall);
        let memo = self.graph_memo(&params);
        let todo: Vec<([i32; 3], Quadrants)> = cells
            .iter()
            .copied()
            .filter(|c| {
                matches!(
                    reach.states.get(c),
                    Some(RestKind::Standing | RestKind::Holding)
                )
            })
            .filter_map(|c| {
                let q = self.envelope_toward(&memo, c, settled) & !reach.flown_mask(c);
                let q = if one { q & q.wrapping_neg() } else { q };
                (q != 0).then_some((c, q))
            })
            .collect();
        if todo.is_empty() {
            return false;
        }
        self.fly_into(&memo, &params, Arc::make_mut(reach), &todo);
        true
    }

    /// Fly every launch of `cells` — standing or holding states of `reach` —
    /// and close over what they reach. The caller that needs a node's every
    /// edge (the moves a blinded body makes, `DW0943`) asks this of the nodes
    /// it judges.
    pub fn fly_cells(&self, reach: &mut Arc<Reach>, cells: &[[i32; 3]]) {
        let params = ReachParams::shipped(self.unbounded_fall);
        let memo = self.graph_memo(&params);
        let todo: Vec<([i32; 3], Quadrants)> = cells
            .iter()
            .copied()
            .filter(|c| {
                reach.flown_mask(*c) != ALL_QUADRANTS
                    && matches!(
                        reach.states.get(c),
                        Some(RestKind::Standing | RestKind::Holding)
                    )
            })
            .map(|c| (c, ALL_QUADRANTS))
            .collect();
        if todo.is_empty() {
            return;
        }
        self.fly_into(&memo, &params, Arc::make_mut(reach), &todo);
    }

    /// The launches of the standing or holding node `c` serving `q`, flown:
    /// from this graph's memo, the lineage, the bank, or flown here and
    /// banked. Every reader of a node's launches asks here or
    /// [`World::flown_all`]. A node another worker is flying is waited for
    /// ([`World::flown_or`]).
    fn flown(
        &self,
        memo: &GraphMemo,
        params: &ReachParams,
        c: [i32; 3],
        q: Quadrants,
    ) -> Arc<NodeEdges> {
        self.flown_or(memo, params, c, q, true)
            .expect("a node is given up only where it is not waited for")
    }

    /// [`World::flown`] of each of `nodes`, in order. **Closures over nearly
    /// one world taken beside each other share the flights**: they ask for the
    /// same nodes in the same order, so a node another worker is flying is
    /// passed over and the next one flown, and what was passed over is
    /// collected from the bank once the rest are done.
    fn flown_all(
        &self,
        memo: &GraphMemo,
        params: &ReachParams,
        nodes: &[FlownKey],
    ) -> Vec<Arc<NodeEdges>> {
        let mut out: Vec<Option<Arc<NodeEdges>>> =
            par_map(nodes, |(c, q)| self.flown_or(memo, params, *c, *q, false));
        let passed: Vec<usize> = (0..nodes.len()).filter(|&i| out[i].is_none()).collect();
        let late = par_map(&passed, |&i| {
            self.flown(memo, params, nodes[i].0, nodes[i].1)
        });
        for (i, e) in passed.into_iter().zip(late) {
            out[i] = Some(e);
        }
        out.into_iter()
            .map(|e| e.expect("one answer per node"))
            .collect()
    }

    /// The launches of `c` serving `q`. The node is claimed while it is flown
    /// ([`bank::Claim`]), so two worlds that hold it alike fly it once; where
    /// another worker holds the claim, `None` when not to `wait`, else that
    /// flight waited for and the bank asked again. A flight is a pure function
    /// of the world and the node, so who flew it moves no answer and no count.
    fn flown_or(
        &self,
        memo: &GraphMemo,
        params: &ReachParams,
        c: [i32; 3],
        q: Quadrants,
        wait: bool,
    ) -> Option<Arc<NodeEdges>> {
        let key = (c, q);
        if let Some(e) = memo.flown_at(&key) {
            return Some(e);
        }
        let volumes = |b| self.volumes_near(b);
        let jumps = self.jumps_from(c);
        let e = match memo.inherited(&key) {
            Some(e) => e,
            None => {
                let mut waited: Option<Vec<u64>> = None;
                loop {
                    let seen =
                        match memo
                            .bank
                            .find(&key, &memo.dense, &memo.extra, &jumps, &volumes)
                        {
                            bank::Found::Edges(e) => break e,
                            bank::Found::Among(seen) => seen,
                        };
                    // A flight waited for that left nothing new in the bank
                    // (past its cap, or a panic) will leave nothing for the
                    // next to ask either: fly the node here, claimed or not.
                    let alone = waited.as_ref() == Some(&seen);
                    let claim = match memo.bank.claim(&key) {
                        Ok(claim) => Some(claim),
                        Err(_) if alone => None,
                        Err(_) if !wait => return None,
                        Err(flight) => {
                            flight.wait();
                            waited = Some(seen);
                            continue;
                        }
                    };
                    // One kept between the look and the claim is looked at.
                    if !alone && memo.bank.digests(&key) != seen {
                        continue;
                    }
                    let x = memo.bank.expansion(
                        &key,
                        &memo.dense,
                        &memo.extra,
                        &self.node_boxes(c),
                        &jumps,
                        &volumes,
                    );
                    let e = Arc::new(self.expand(memo, params, c, q, Some(&x)));
                    if let Some(b) = e.read {
                        memo.bank
                            .keep(key, x, &memo.extra, jumps, self.volumes_near(b), &e);
                    }
                    drop(claim);
                    break e;
                }
            }
        };
        let (_, kept) = memo
            .flown
            .find_or_push(c, |(k, _)| *k == q, (q, (*e).clone()));
        Some(Arc::new(kept))
    }

    /// Fly `cells` and close over what they reach: the growth a reader asks
    /// for ([`World::fly_toward`], [`World::fly_cells`]).
    fn fly_into(
        &self,
        memo: &GraphMemo,
        params: &ReachParams,
        reach: &mut Reach,
        cells: &[([i32; 3], Quadrants)],
    ) {
        let mut visits = chunks::Visits::default();
        let new = self.fly_chunks(memo, params, reach, cells, &mut visits, None);
        self.close(memo, params, reach, new, &mut visits, &mut Vec::new());
        let [p, f] = visits.report();
        reach.portals[0] += p;
        reach.portals[1] += f;
    }

    /// The round's work: every standing or holding state of `reach` with the
    /// launches its envelope still asks for ([`World::envelope_open`]) and
    /// that it has not flown, judged against `reach` as it stands — in cell
    /// order. Only `fresh` — the standing and holding states reached since
    /// the last round, emptied here — can have any: the envelope asks only
    /// toward cells the closure has not reached, so it only shrinks as the
    /// closure grows, and a state asked in an earlier round flew every
    /// direction it asked for then and asks for no new one now. The round is
    /// the one every state would give.
    fn round(
        &self,
        memo: &GraphMemo,
        reach: &Reach,
        fresh: &mut Vec<[i32; 3]>,
    ) -> Vec<([i32; 3], Quadrants)> {
        let mut nodes = std::mem::take(fresh);
        nodes.sort_unstable();
        nodes.dedup();
        self.left_to_fly(memo, reach, &nodes, &|c| reach.flown_mask(c))
    }

    /// Fly `cells` — standing or holding states of `reach`, each with the
    /// quadrants to fly — **reach chunk by reach chunk** (ADR-0037 §2): the
    /// launches of a chunk's nodes are flown together and joined while the
    /// chunk's lists are the ones being read. Every edge is joined; no target
    /// becomes a state here, so no launch of the batch is judged against
    /// another's landing. The targets not yet states, in cell order, for
    /// [`World::close`].
    fn fly_chunks(
        &self,
        memo: &GraphMemo,
        params: &ReachParams,
        reach: &mut Reach,
        cells: &[([i32; 3], Quadrants)],
        visits: &mut chunks::Visits,
        since: Option<&Since>,
    ) -> Vec<[i32; 3]> {
        let side = chunks::side_here();
        let mut by_chunk: BTreeMap<chunks::Key, Vec<FlownKey>> = BTreeMap::new();
        for (c, q) in cells {
            by_chunk
                .entry(chunks::chunk_of(*c, side))
                .or_default()
                .push((*c, *q));
        }
        // Chunks are flown in groups large enough to keep the cores busy, and
        // joined chunk by chunk.
        let groups: Vec<Vec<(chunks::Key, Vec<FlownKey>)>> = {
            let mut groups = Vec::new();
            let mut group = Vec::new();
            let mut n = 0;
            for (k, v) in by_chunk {
                n += v.len();
                group.push((k, v));
                if n >= FLY_GROUP {
                    groups.push(std::mem::take(&mut group));
                    n = 0;
                }
            }
            if !group.is_empty() {
                groups.push(group);
            }
            groups
        };
        let mut new: Vec<[i32; 3]> = Vec::new();
        for group in groups {
            let batch: Vec<([i32; 3], Quadrants)> =
                group.iter().flat_map(|(_, v)| v.iter().copied()).collect();
            let flown: Vec<Arc<NodeEdges>> = self.flown_all(memo, params, &batch);
            let mut flown = flown.into_iter();
            for (k, v) in &group {
                visits.visit(*k);
                for (c, q) in v {
                    let e = flown.next().expect("one flight per node");
                    *reach.flown.entry(*c).or_insert(0) |= *q;
                    reach.simulated += e.simulated;
                    reach.credited += e.credited;
                    if since.is_some_and(|s| s.paid(&(*c, *q))) {
                        reach.inherited += e.simulated + e.credited;
                    }
                    if e.leaves_world {
                        reach.leaves_world.insert(*c);
                    }
                    if let Some(d) = e.dies {
                        reach.fatal.insert(*c, d);
                    }
                    let have: BTreeSet<([i32; 3], EdgeKind)> = reach
                        .succ
                        .with(*c, |l| l.iter().map(|x| (x.to, x.kind)).collect());
                    for edge in &e.edges {
                        if have.contains(&(edge.to, edge.kind)) {
                            continue;
                        }
                        reach.join(*c, edge);
                        visits.joined(*c, edge.to, side);
                        if !reach.states.contains_key(&edge.to) {
                            new.push(edge.to);
                        }
                    }
                }
            }
        }
        new.sort_unstable();
        new.dedup();
        new
    }

    /// Close `reach` over the cheap edges from `frontier`, **reach chunk by
    /// reach chunk** (ADR-0037 §2): a frontier per chunk; a chunk's frontier
    /// is closed inside the chunk, each edge that leaves it pushed onto the
    /// frontier of the chunk it lands in, and the next chunk with a frontier
    /// taken, until none has one. The closure is the same set whatever order
    /// the chunks are taken in, and every reached state's cell-relation edges
    /// are joined once. Every standing or holding state reached is added to
    /// `fresh`, for the round that asks its launches ([`World::round`]).
    fn close(
        &self,
        memo: &GraphMemo,
        params: &ReachParams,
        reach: &mut Reach,
        frontier: Vec<[i32; 3]>,
        visits: &mut chunks::Visits,
        fresh: &mut Vec<[i32; 3]>,
    ) {
        let side = chunks::side_here();
        let mut queued: std::collections::HashSet<[i32; 3]> = std::collections::HashSet::new();
        let mut fronts: BTreeMap<chunks::Key, Vec<[i32; 3]>> = BTreeMap::new();
        for c in frontier {
            if !reach.states.contains_key(&c) && queued.insert(c) {
                fronts.entry(chunks::chunk_of(c, side)).or_default().push(c);
            }
        }
        while let Some((k, mut local)) = fronts.pop_first() {
            visits.visit(k);
            local.sort_unstable();
            while !local.is_empty() {
                // The plain sea is flooded, not expanded (ADR-0037 §2): a
                // frontier cell that is plain takes its whole component into
                // the states in one sweep, and the component's boundary —
                // water cells that are not plain — joins the frontier of the
                // chunk each lies in. The rest of the frontier is expanded as
                // every node is.
                let mut next: Vec<[i32; 3]> = Vec::new();
                let mut expand: Vec<[i32; 3]> = Vec::with_capacity(local.len());
                for c in &local {
                    if reach.states.contains_key(c) {
                        // Flooded by a component this frontier reached first.
                        continue;
                    }
                    if self.plain_sea(&memo.dense, *c) {
                        reach.sea_components += 1;
                        self.flood_plain(memo, reach, *c, |b| {
                            if queued.insert(b) {
                                let to = chunks::chunk_of(b, side);
                                if to == k {
                                    next.push(b);
                                } else {
                                    fronts.entry(to).or_default().push(b);
                                }
                            }
                        });
                    } else {
                        expand.push(*c);
                    }
                }
                let expanded = self.cell_edges(memo, params, &expand);
                for (c, e) in expand.iter().zip(expanded) {
                    reach.simulated += e.simulated;
                    reach.credited += e.credited;
                    let Some(kind) = e.kind else {
                        continue;
                    };
                    reach.states.insert(&memo.dense, *c, kind);
                    if matches!(kind, RestKind::Standing | RestKind::Holding) {
                        fresh.push(*c);
                    }
                    if e.leaves_world {
                        reach.leaves_world.insert(*c);
                    }
                    if e.open_sea {
                        reach.open_sea.insert(*c);
                    }
                    for edge in &e.edges {
                        reach.join(*c, edge);
                        visits.joined(*c, edge.to, side);
                        if !reach.states.contains_key(&edge.to) && queued.insert(edge.to) {
                            let to = chunks::chunk_of(edge.to, side);
                            if to == k {
                                next.push(edge.to);
                            } else {
                                fronts.entry(to).or_default().push(edge.to);
                            }
                        }
                    }
                }
                next.sort_unstable();
                local = next;
            }
        }
    }

    /// Flood the plain-sea component of `start` ([`World::plain_sea`]) into
    /// `reach`'s states, breadth first over the six neighbours, each plain
    /// cell kept as a plain-sea state with its six dives counted; every
    /// neighbour that is not plain and not yet a state — water, since a plain
    /// cell's six neighbours are — is handed to `boundary`. The frontier held
    /// is one layer of the flood, never the component.
    fn flood_plain(
        &self,
        memo: &GraphMemo,
        reach: &mut Reach,
        start: [i32; 3],
        mut boundary: impl FnMut([i32; 3]),
    ) {
        let dense = &memo.dense;
        let mut front: std::collections::VecDeque<[i32; 3]> = std::collections::VecDeque::new();
        reach.states.insert_plain(dense, start);
        front.push_back(start);
        while let Some(c) = front.pop_front() {
            reach.kinds[EdgeKind::Dive as usize] += 6;
            for n in six_of(c) {
                if reach.states.contains_key(&n) {
                    continue;
                }
                if self.plain_sea(dense, n) {
                    reach.states.insert_plain(dense, n);
                    front.push_back(n);
                } else {
                    boundary(n);
                }
            }
        }
    }

    /// Which launches from `c` could still add to `reach` ([`Quadrants`]):
    /// those that can carry a body toward a cell of its envelope a body could
    /// rest in and the closure has not reached, or (under a void) toward a
    /// column with nothing at or below `c`'s height to stop a fall — an empty
    /// column, and one whose every block is overhead (a ledge's underside, a
    /// cliff's lip), which a body walks or jumps under and falls out of the
    /// world through. `0` when there is none.
    fn envelope_open(&self, memo: &GraphMemo, reach: &Reach, c: [i32; 3]) -> Quadrants {
        self.envelope_toward(memo, c, &|x| reach.states.contains_key(&x))
    }

    /// Each of `cells` with the directions [`World::envelope_open`] still asks
    /// for less those `flown` says were flown, in the order of `cells`, the
    /// cells with none left out. A cell every direction of which was flown
    /// asks for none and is not measured; the rest are measured across the
    /// cores, a block of cells to a task, since each answer reads `reach` and
    /// `flown` and nothing another answer writes.
    fn left_to_fly(
        &self,
        memo: &GraphMemo,
        reach: &Reach,
        cells: &[[i32; 3]],
        flown: &(dyn Fn([i32; 3]) -> Quadrants + Sync),
    ) -> Vec<([i32; 3], Quadrants)> {
        let one = |c: &[i32; 3]| -> Option<([i32; 3], Quadrants)> {
            let done = flown(*c);
            if done == ALL_QUADRANTS {
                return None;
            }
            let q = self.envelope_open(memo, reach, *c) & !done;
            (q != 0).then_some((*c, q))
        };
        const BLOCK: usize = 4096;
        if cells.len() <= BLOCK {
            return cells.iter().filter_map(one).collect();
        }
        let blocks: Vec<&[[i32; 3]]> = cells.chunks(BLOCK).collect();
        par_map(&blocks, |b| b.iter().filter_map(one).collect::<Vec<_>>())
            .into_iter()
            .flatten()
            .collect()
    }

    /// Which launches from `c` can carry a body toward a cell of its envelope
    /// a body could rest in that `settled` does not hold, or (under a void)
    /// out of the world ([`World::envelope_open`], whose `settled` is the
    /// closure's cells). A launch the answer leaves out lands, if anywhere,
    /// on a cell `settled` holds.
    fn envelope_toward(
        &self,
        memo: &GraphMemo,
        c: [i32; 3],
        settled: &dyn Fn([i32; 3]) -> bool,
    ) -> Quadrants {
        let d = &memo.dense;
        if memo.columns.slime || d.dims[0] == 0 {
            return ALL_QUADRANTS;
        }
        let void = matches!(d.outside, Outside::Void);
        let deepest = c[1] - d.bottom() + 1;
        let r = reach_columns(deepest);
        let need = |dx: i32, dz: i32| -> Quadrants {
            let s = |v: i32| {
                if v >= 2 {
                    1
                } else if v <= -2 {
                    -1
                } else {
                    0
                }
            };
            quadrant_bit(s(dx), s(dz))
        };
        let mut q: Quadrants = 0;
        for dx in -r..=r {
            for dz in -r..=r {
                let bit = need(dx, dz);
                if q & bit != 0 {
                    continue;
                }
                let x = c[0] + dx - d.lo[0];
                let z = c[2] + dz - d.lo[2];
                let cheb = dx.abs().max(dz.abs());
                if x < 0 || z < 0 || x >= d.dims[0] || z >= d.dims[2] {
                    // Outside the window: the void, or the open sea a water
                    // node on the rim already stands for.
                    if void {
                        q |= bit;
                    }
                    continue;
                }
                let col = (x * d.dims[2] + z) as usize;
                if void && memo.columns.lowest(col).is_none_or(|y| y > c[1]) {
                    q |= bit;
                    continue;
                }
                for &y in memo.columns.rest(col) {
                    if y > c[1] + 2 {
                        break;
                    }
                    if cheb <= reach_columns(c[1] - y + 1) && !settled([c[0] + dx, y, c[2] + dz]) {
                        q |= bit;
                        break;
                    }
                }
            }
        }
        q
    }
}

/// The six neighbours of `c`, in the order [`World::expand`] asks about them.
fn six_of(c: [i32; 3]) -> [[i32; 3]; 6] {
    [
        [c[0] + 1, c[1], c[2]],
        [c[0] - 1, c[1], c[2]],
        [c[0], c[1] + 1, c[2]],
        [c[0], c[1] - 1, c[2]],
        [c[0], c[1], c[2] + 1],
        [c[0], c[1], c[2] - 1],
    ]
}

/// The edges of a plain-sea cell ([`World::plain_sea`]): a dive to each of its
/// six neighbours, in the order [`World::expand`] gathers edges (cell order of
/// the target).
fn plain_dives(c: [i32; 3]) -> Vec<Edge> {
    let mut out: Vec<Edge> = six_of(c)
        .into_iter()
        .map(|to| Edge {
            to,
            kind: EdgeKind::Dive,
            yaw: None,
            sprint: false,
        })
        .collect();
    out.sort_unstable_by_key(|e| e.to);
    out
}

/// Everything a plain-sea cell leads to, as [`World::expand`] would give it:
/// submerged, its six dives, nothing flown and nothing flagged
/// (`a_plain_sea_cell_is_the_one_expand_gives` holds the two equal).
fn plain_node(c: [i32; 3]) -> NodeEdges {
    NodeEdges {
        kind: Some(RestKind::Submerged),
        edges: plain_dives(c),
        ..NodeEdges::default()
    }
}

/// Whether the closure summarises the plain sea ([`World::plain_sea`]):
/// always, outside the tests that hold the summarised closure to the plain
/// one.
#[cfg(not(test))]
fn summarising() -> bool {
    true
}

#[cfg(test)]
thread_local! {
    static SUMMARISING: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

#[cfg(test)]
fn summarising() -> bool {
    SUMMARISING.with(|s| s.get())
}

/// Run `f` with the plain sea expanded cell by cell, as every other cell is,
/// on this thread: the test knob the agreement test turns.
#[cfg(test)]
fn unsummarised<R>(f: impl FnOnce() -> R) -> R {
    SUMMARISING.with(|s| s.set(false));
    let out = f();
    SUMMARISING.with(|s| s.set(true));
    out
}

/// The cells [`World::rest_kind`] asks about for a cell `c` of the player's
/// one column: its floor, itself and the two cells over it (head room, a perch
/// top's third cell, the water over a swimmer).
fn rest_box(c: [i32; 3]) -> bank::Box3 {
    ([c[0], c[1] - 1, c[2]], [c[0], c[1] + 2, c[2]])
}

/// The cardinal axis a jump from `from` to `to` runs along: the larger of its
/// two horizontal components, as a unit `[dx, dz]`.
fn jump_axis(from: [i32; 3], to: [i32; 3]) -> [i32; 2] {
    let (dx, dz) = (to[0] - from[0], to[2] - from[2]);
    if dx.abs() >= dz.abs() {
        [dx.signum(), 0]
    } else {
        [0, dz.signum()]
    }
}

/// Whether the body's box at `st` lies over `cell`'s column at all.
fn box_over_column(st: &State, body: &Attributes, cell: [i32; 3]) -> bool {
    let bb = st.aabb(body);
    bb.max[0] > f64::from(cell[0])
        && bb.min[0] < f64::from(cell[0]) + 1.0
        && bb.max[2] > f64::from(cell[2])
        && bb.min[2] < f64::from(cell[2]) + 1.0
}

/// A declared jump's launch that misses (spec-0113 §5.2): its facing, the tick
/// its jump was pressed on, where the body ended, and the rules it flew under.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JumpMiss {
    /// The facing, the game's degrees.
    pub facing: f64,
    /// The tick of the run the jump was pressed on.
    pub press: usize,
    /// Where the body's feet ended.
    pub ended: [f64; 3],
    /// The rules the launch flew under.
    pub rules: Rules,
}

/// **The work a closure can be charged at most** (`DW1042`), computed from
/// the world it is taken over: every cell of the window a body could rest in
/// ([`Columns`], a superset of the rest states), each charged at most once in a
/// closure for at most the most one node's launches cost
/// ([`ReachParams::per_node`]). A closure that passes it has flown some
/// node's launches twice; it never passes it because the map is large, so the
/// cost of a closure is stated, never capped by a hand constant.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
pub struct Ceiling {
    /// Cells of the window a body could rest in.
    pub rest_cells: u64,
    /// The most work one node is charged.
    pub per_node: u64,
}

impl Ceiling {
    /// The ceiling: rest cells times the most one node is charged.
    #[must_use]
    pub fn work(&self) -> u64 {
        self.rest_cells.saturating_mul(self.per_node)
    }
}

/// The closure of the reach graph from a set of roots.
///
/// Its edge lists are kept by reach chunk ([`chunks`], ADR-0037 §2) and read
/// back when asked for ([`Reach::succ`], [`Reach::preds`]); the states and the
/// flags stay in memory.
#[derive(Debug, Clone, Default)]
pub struct Reach {
    /// Every rest state reached, roots included: a bit per window cell and
    /// the kinds by block ([`states::States`]).
    pub states: states::States,
    /// Every reached state's edges, in the order they were found.
    succ: chunks::Lists<Edge>,
    /// Every reached state's predecessors, with the edge that joins them, in
    /// the order they were found.
    preds: chunks::Lists<([i32; 3], Edge)>,
    /// How many edges of each kind `succ` holds, in [`EdgeKind::ALL`]'s order.
    kinds: [usize; 6],
    /// The states some launch from which leaves the world.
    pub leaves_world: BTreeSet<[i32; 3]>,
    /// The states in the open sea.
    pub open_sea: BTreeSet<[i32; 3]>,
    /// The flown states some launch from which dies of lava, of the fall or of
    /// the void.
    pub fatal: BTreeMap<[i32; 3], Death>,
    /// Launches flown over the real world, summed over the states expanded.
    pub simulated: u64,
    /// Template arcs credited, summed likewise.
    pub credited: u64,
    /// Of `simulated` and `credited`, the work of flights the world this one
    /// was derived from already paid for ([`Since`]): zero for a closure
    /// charged whole.
    pub inherited: u64,
    /// The standing and holding states whose launches have been flown, with
    /// the [`Quadrants`] flown.
    flown: BTreeMap<[i32; 3], Quadrants>,
    /// Set to the budget when the closure's work passed it (`DW1042`): the
    /// closure is then partial, and no proof may take a verdict over it.
    pub over_budget: Option<u64>,
    /// The world's own ceiling the closure was taken under ([`Ceiling`]).
    pub ceiling: Ceiling,
    /// The portal edges the closure joined — edges whose ends lie in
    /// different reach chunks — and the face cells they land on, at the chunk
    /// side it was taken at (ADR-0037 §2); a reader's growth adds its own.
    /// Never read by a proof: the counts depend on the side.
    pub portals: [u64; 2],
    /// How many plain-sea components the closure flooded ([`World::close`]).
    pub sea_components: u64,
}

impl Reach {
    /// The edges out of `c`, in the order they were found: a plain-sea
    /// state's are its six dives, computed ([`plain_dives`]); every other
    /// state's are read from its chunk's list.
    pub fn succ(&self, c: [i32; 3]) -> Vec<Edge> {
        if self.states.plain(&c) {
            return plain_dives(c);
        }
        self.succ.get(c)
    }

    /// The predecessors of `c`, each with the edge that joins it to `c`, in
    /// the order the closure joined them, with the plain-sea neighbours'
    /// dives, which were never joined, added after: the set every reader of
    /// the predecessors asks for, in no particular order.
    fn preds_raw(&self, c: [i32; 3]) -> Vec<([i32; 3], Edge)> {
        let mut ps = self.preds.get(c);
        for n in six_of(c) {
            if self.states.plain(&n) {
                ps.push((
                    n,
                    Edge {
                        to: c,
                        kind: EdgeKind::Dive,
                        yaw: None,
                        sprint: false,
                    },
                ));
            }
        }
        ps
    }

    /// The predecessors of `c`, each with the edge that joins it to `c`, in
    /// cell order of the predecessor and, from one predecessor, in the order
    /// its edges were found — an order no chunk side or visit order moves,
    /// since the closure joins edges into one cell from many chunks. A
    /// plain-sea predecessor's one edge, its dive, is computed
    /// ([`Reach::preds_raw`]).
    pub fn preds(&self, c: [i32; 3]) -> Vec<([i32; 3], Edge)> {
        let mut ps = self.preds_raw(c);
        ps.sort_by_key(|(p, _)| *p);
        ps
    }

    /// The first predecessor of `c`, in [`Reach::preds`]'s order, `pick` holds
    /// for, with its edge.
    pub fn first_pred(
        &self,
        c: [i32; 3],
        pick: impl Fn(&[i32; 3]) -> bool,
    ) -> Option<([i32; 3], Edge)> {
        self.preds_raw(c)
            .into_iter()
            .filter(|(p, _)| pick(p))
            .min_by_key(|(p, _)| *p)
    }

    /// Add the edge `from` → `edge.to`.
    fn join(&mut self, from: [i32; 3], edge: &Edge) {
        self.preds.push(edge.to, (from, edge.clone()));
        self.succ.push(from, edge.clone());
        self.kinds[edge.kind as usize] += 1;
    }

    /// Whether, over this closure's own edges, `from` reaches every one of
    /// `targets` — walked reach chunk by reach chunk ([`Reach::walk`]).
    fn reaches_all(&self, from: &[[i32; 3]], targets: &[[i32; 3]]) -> bool {
        let mut want: BTreeSet<[i32; 3]> = targets.iter().copied().collect();
        for f in from {
            want.remove(f);
        }
        if want.is_empty() {
            return true;
        }
        let mut done = false;
        self.walk(
            from.iter().copied(),
            true,
            |c| self.succ(c).into_iter().map(|e| e.to).collect(),
            |n| {
                want.remove(&n);
                done = want.is_empty();
                (true, done)
            },
        );
        done
    }

    /// The reach chunk a cell's lists are kept in.
    fn chunk_key(&self, c: [i32; 3]) -> chunks::Key {
        chunks::chunk_of(c, self.succ.side())
    }

    /// The reach chunk `c`'s lists are kept in: a reader that keeps a
    /// frontier per chunk keys it by this.
    pub fn chunk(&self, c: [i32; 3]) -> (i32, i32) {
        self.chunk_key(c)
    }

    /// Put `cells` in the order their lists are kept in: reach chunk by reach
    /// chunk, cell order within a chunk. A reader whose answer does not
    /// depend on the order it reads cells in reads them so.
    pub fn in_chunk_order(&self, cells: &mut [[i32; 3]]) {
        cells.sort_unstable_by_key(|c| (self.chunk_key(*c), *c));
    }

    /// `f` of each of `cells` and its predecessors ([`Reach::preds`]'s
    /// order), the cells taken in chunk order ([`Reach::in_chunk_order`]).
    pub fn preds_by_chunk(
        &self,
        cells: impl IntoIterator<Item = [i32; 3]>,
        mut f: impl FnMut([i32; 3], &[([i32; 3], Edge)]),
    ) {
        let mut cells: Vec<[i32; 3]> = cells.into_iter().collect();
        self.in_chunk_order(&mut cells);
        for c in cells {
            f(c, &self.preds(c));
        }
    }

    /// Every state from which a movement sequence over this closure's edges
    /// reaches one of `seeds`, `seeds` included: walked backwards over the
    /// predecessor lists, reach chunk by reach chunk ([`Reach::walk`]). A
    /// predecessor `admit` refuses is not entered. With `sea`, the open sea is
    /// one place: reaching any of it reaches all of it (spec-0113 §4.7).
    pub fn reaching(
        &self,
        seeds: impl IntoIterator<Item = [i32; 3]>,
        admit: impl Fn(&[i32; 3]) -> bool,
        sea: bool,
    ) -> BTreeSet<[i32; 3]> {
        let seeds: Vec<[i32; 3]> = seeds.into_iter().collect();
        let mut out: BTreeSet<[i32; 3]> = seeds.iter().copied().collect();
        self.walk(
            seeds,
            sea,
            |c| {
                self.preds_raw(c)
                    .into_iter()
                    .map(|(p, _)| p)
                    .filter(|p| admit(p))
                    .collect()
            },
            |n| {
                out.insert(n);
                (true, false)
            },
        );
        out
    }

    /// **A walk over this closure, reach chunk by reach chunk**: from
    /// `seeds`, each cell's neighbours (`step`: its successors or its
    /// predecessors, read from the lists kept in its chunk) are entered once;
    /// a frontier is kept per chunk, a chunk's frontier walked to the end
    /// before the next chunk's is taken, so each chunk's lists are read while
    /// they are the ones in memory. With `sea`, a cell of the open sea enters
    /// every open-sea cell, once. `enter` is told each cell entered for the
    /// first time (seeds are not told) and answers whether to walk on from it
    /// and whether to stop. The cells entered are the same whatever the
    /// order, so the walk answers every question about the set it reaches.
    fn walk(
        &self,
        seeds: impl IntoIterator<Item = [i32; 3]>,
        sea: bool,
        step: impl Fn([i32; 3]) -> Vec<[i32; 3]>,
        mut enter: impl FnMut([i32; 3]) -> (bool, bool),
    ) {
        let mut seen: std::collections::HashSet<[i32; 3]> = std::collections::HashSet::new();
        let mut fronts: BTreeMap<chunks::Key, Vec<[i32; 3]>> = BTreeMap::new();
        for s in seeds {
            if seen.insert(s) {
                fronts.entry(self.chunk_key(s)).or_default().push(s);
            }
        }
        let mut sea_joined = !sea;
        while let Some((k, mut local)) = fronts.pop_first() {
            while let Some(cur) = local.pop() {
                let mut next = step(cur);
                if !sea_joined && self.open_sea.contains(&cur) {
                    sea_joined = true;
                    next.extend(self.open_sea.iter().copied());
                }
                for n in next {
                    if !seen.insert(n) {
                        continue;
                    }
                    let (on, stop) = enter(n);
                    if stop {
                        return;
                    }
                    if on {
                        let kn = self.chunk_key(n);
                        if kn == k {
                            local.push(n);
                        } else {
                            fronts.entry(kn).or_default().push(n);
                        }
                    }
                }
            }
        }
    }

    /// **The work this closure is charged** against its budget (`DW1042`):
    /// launches simulated and template arcs credited, less what the world it
    /// was derived from already paid for ([`Reach::inherited`]).
    pub fn charged(&self) -> u64 {
        (self.simulated + self.credited).saturating_sub(self.inherited)
    }

    fn flown_mask(&self, c: [i32; 3]) -> Quadrants {
        self.flown.get(&c).copied().unwrap_or(0)
    }

    /// Whether `c` is a standing or holding state some launch of which has
    /// not been flown.
    pub fn unflown(&self, c: [i32; 3]) -> bool {
        matches!(
            self.states.get(&c),
            Some(RestKind::Standing | RestKind::Holding)
        ) && self.flown_mask(c) != ALL_QUADRANTS
    }

    /// The reached cells.
    pub fn cells(&self) -> BTreeSet<[i32; 3]> {
        self.states.keys().collect()
    }

    /// The reached standing states.
    pub fn standing(&self) -> BTreeSet<[i32; 3]> {
        self.states
            .iter()
            .filter(|(_, k)| *k == RestKind::Standing)
            .map(|(c, _)| c)
            .collect()
    }

    /// Whether a body stands at `c` in it: a member of [`Self::standing`],
    /// asked without listing them.
    pub fn stands_at(&self, c: [i32; 3]) -> bool {
        self.states.get(&c) == Some(&RestKind::Standing)
    }

    /// The successors of `c`, open-sea states joined to one another.
    pub fn next(&self, c: [i32; 3]) -> impl Iterator<Item = [i32; 3]> + '_ {
        let sea = self.open_sea.contains(&c);
        self.succ(c).into_iter().map(|e| e.to).chain(
            sea.then(|| self.open_sea.iter().copied())
                .into_iter()
                .flatten(),
        )
    }

    /// The bytes this closure's two lists take in the scratch file.
    #[cfg(test)]
    pub(in crate::compiler::nav) fn spilled_bytes(&self) -> u64 {
        self.succ.spilled_bytes() + self.preds.spilled_bytes()
    }

    /// How many states of each kind: standing, afloat, submerged, holding.
    pub fn census(&self) -> [usize; 4] {
        let mut n = [0; 4];
        for k in self.states.values() {
            n[k as usize] += 1;
        }
        n
    }

    /// How many edges of each kind, in [`EdgeKind::ALL`]'s order; the exit
    /// edges are the states that leave the world or lie in the open sea.
    pub fn edge_census(&self) -> [usize; 6] {
        let mut n = self.kinds;
        n[EdgeKind::Exit as usize] += self.leaves_world.len() + self.open_sea.len();
        n
    }
}

/// **The reach binding** (spec-0113 §5.5): what the graph was built over and
/// how much work it took, summed over the configurations a build judged.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReachBinding {
    /// Distinct configurations.
    pub configurations: usize,
    /// Rest states by kind: standing, afloat, submerged, holding.
    pub states: [usize; 4],
    /// Edges by kind, in [`EdgeKind::ALL`]'s order.
    pub edges: [usize; 6],
    /// Launches flown over the real world.
    pub simulated: u64,
    /// Template arcs credited without a tick.
    pub credited: u64,
    /// Each configuration's ceiling ([`Ceiling`]), summed: its rest cells,
    /// and the most one node is charged.
    pub ceiling: Ceiling,
    /// Whether every fall is survivable (§4.2).
    pub unbounded_fall: bool,
    /// The sha256 of each configuration's occupancy, in configuration order.
    pub digests: Vec<String>,
}

impl ReachBinding {
    /// Fold one configuration's closure in.
    pub fn add(&mut self, world: &World, reach: &Reach) {
        self.configurations += 1;
        BOUND_WORLDS
            .get_or_init(|| Mutex::new(std::collections::HashSet::new()))
            .lock()
            .expect("bound worlds")
            .insert(world.fingerprint());
        for (a, b) in self.states.iter_mut().zip(reach.census()) {
            *a += b;
        }
        for (a, b) in self.edges.iter_mut().zip(reach.edge_census()) {
            *a += b;
        }
        self.simulated += reach.simulated;
        self.credited += reach.credited;
        self.ceiling.rest_cells += reach.ceiling.rest_cells;
        self.ceiling.per_node = self.ceiling.per_node.max(reach.ceiling.per_node);
        self.unbounded_fall |= world.unbounded_fall;
        self.digests.push(
            world
                .fingerprint()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect(),
        );
    }

    /// Fold another binding in: its configurations follow this one's.
    pub fn merge(&mut self, other: ReachBinding) {
        self.configurations += other.configurations;
        for (a, b) in self.states.iter_mut().zip(other.states) {
            *a += b;
        }
        for (a, b) in self.edges.iter_mut().zip(other.edges) {
            *a += b;
        }
        self.simulated += other.simulated;
        self.credited += other.credited;
        self.ceiling.rest_cells += other.ceiling.rest_cells;
        self.ceiling.per_node = self.ceiling.per_node.max(other.ceiling.per_node);
        self.unbounded_fall |= other.unbounded_fall;
        self.digests.extend(other.digests);
    }

    /// The work the graph took: launches simulated plus template arcs
    /// credited — the count each configuration's [`Ceiling`] bounds.
    pub fn work(&self) -> u64 {
        self.simulated + self.credited
    }

    /// The line a build prints.
    pub fn line(&self) -> String {
        let [s, a, u, h] = self.states;
        let [w, f, j, d, c, x] = self.edges;
        format!(
            "reach binding: {} configuration(s); {} rest state(s) ({s} standing, {a} afloat, {u} \
             submerged, {h} holding); {} edge(s) ({w} walk, {f} fall, {j} jump, {d} dive, {c} climb, \
             {x} exit); {} launch state(s) simulated, {} template arc(s) credited; {} of ceiling {} \
             ({} rest cell(s) over the configurations' windows × at most {} per node); \
             survivable fall {} (unbounded: {})",
            self.configurations,
            s + a + u + h,
            w + f + j + d + c + x,
            self.simulated,
            self.credited,
            self.work(),
            self.ceiling.work(),
            self.ceiling.rest_cells,
            self.ceiling.per_node,
            if self.unbounded_fall {
                "any".to_string()
            } else {
                format!(
                    "{} blocks",
                    delvewright_dsl::metrics::unarmoured_survivable_fall_blocks()
                )
            },
            if self.unbounded_fall { "yes" } else { "no" },
        )
    }

    /// `validation/reach-graph.json`: the same counts, per kind, with each
    /// configuration's occupancy sha256.
    pub fn to_json(&self) -> serde_json::Value {
        let [s, a, u, h] = self.states;
        let [w, f, j, d, c, x] = self.edges;
        serde_json::json!({
            "ceiling": {"per_node": self.ceiling.per_node, "rest_cells": self.ceiling.rest_cells, "work": self.ceiling.work()},
            "configurations": self.configurations,
            "credited": self.credited,
            "edges": {"climb": c, "dive": d, "exit": x, "fall": f, "jump": j, "walk": w},
            "occupancy_sha256": self.digests,
            "simulated": self.simulated,
            "states": {"afloat": a, "holding": h, "standing": s, "submerged": u, "total": s + a + u + h},
            "unbounded_fall": self.unbounded_fall,
        })
    }
}

mod bank;
pub(crate) mod budget;
mod chunks;
mod flights;
mod held;
pub(in crate::compiler::nav) mod pages;
mod persist;
pub(crate) mod spill;
pub mod states;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod agreement;
