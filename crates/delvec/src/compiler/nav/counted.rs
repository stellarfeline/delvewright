//! **A census's bodies can reach its box** (spec-0134 §1, `DW1089`).
//!
//! A counted datum rests on a mob's own AI to bring its bodies into the box,
//! and the ruling judges it like combat: the process is skipped and the
//! result judged. What the compiler proves is the geometry the process needs —
//! for a census `of` a wave or an actor, the walk from each body's seat (the
//! wave's spawn anchor, the actor's mark) to some cell of the counted box is
//! connected **for that body's footprint** (`entity_footprint`, the walk
//! `DW0386` proves a lane on and `DW0325` an actor's move on), over the world
//! with no gate a mob opens. A census `of` a kind or an NPC names no seat a
//! mob walks from, and is stated unproven on the binding line.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use delvewright_dsl::CensusOf;

use super::{Footprint, SNAP_RADIUS, World, entity_footprint};
use crate::compiler::failure::Failure;
use crate::compiler::plan::Plan;

use super::DW_CENSUS_UNREACHED;

/// What the census proof examined, zeroes included.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CensusBinding {
    /// Counted data declared.
    pub datums: usize,
    /// Bodies' seats proven connected to their box.
    pub proven: usize,
    /// Counted data `of` a kind or an NPC, which name no seat.
    pub unproven: usize,
}

impl CensusBinding {
    /// The binding line.
    pub fn line(&self) -> String {
        format!(
            "census binding (DW1089): {} counted datum(s); {} body seat(s) proven to reach \
             their box at their footprint; {} census(es) of a kind or an NPC name no seat and \
             are not proven",
            self.datums, self.proven, self.unproven
        )
    }
}

/// How far round a census's box the walk between two of its cells may stray
/// when [`Walks::seat_cells`] asks which other cells the first reached one joins: a
/// cell joined only by a longer way round is left out, never let in.
const CELL_JOIN_MARGIN: i32 = 2;

/// An inclusive cell box, `(lo, hi)`.
type Region = ([i32; 3], [i32; 3]);

/// Cells in [`box_stands`] order, shared by every condition that asks for them.
type Cells = Rc<Vec<[i32; 3]>>;

/// A body's walk, told apart by everything its footprint holds.
type Kind = String;

/// **Every walk the census proof asks, each asked once**: a flood from a seat
/// over the whole world, and one from the cell it first reaches over the box,
/// kept for every later condition that asks the same. Each flood is linear in
/// the cells it meets, so the proof's time grows with the box and the seats and
/// never with the box's square.
struct Walks<'w> {
    world: &'w World,
    /// The standable cells of a box, in [`box_stands`] order.
    stands: BTreeMap<(Region, Kind), Cells>,
    /// Every cell a body starting here walks to.
    from_seat: BTreeMap<([i32; 3], Kind), BTreeSet<[i32; 3]>>,
    /// The box's standable cells joined to its cell of this place in the order.
    joined: BTreeMap<(Region, Kind, usize), Cells>,
    /// How many floods were walked.
    floods: usize,
}

impl<'w> Walks<'w> {
    fn new(world: &'w World) -> Self {
        Walks {
            world,
            stands: BTreeMap::new(),
            from_seat: BTreeMap::new(),
            joined: BTreeMap::new(),
            floods: 0,
        }
    }

    /// **The cells of `region` a body seated at `seat` walks into**, in
    /// [`box_stands`] order: the first standable cell its walk reaches, and
    /// every later standable cell of the box that one joins by a walk kept
    /// within [`CELL_JOIN_MARGIN`] of the box. Empty when the walk enters the
    /// box nowhere. A cell that stands but which the body's walk never meets —
    /// a pocket sealed off inside the box, a cake's top course — is no place to
    /// put it.
    fn seat_cells(&mut self, seat: [i32; 3], region: Region, fp: &Footprint) -> Cells {
        let world = self.world;
        let kind = format!("{fp:?}");
        let Some(start) = world.snap_standable_fp(seat, SNAP_RADIUS, fp) else {
            return Rc::default();
        };
        let goals = Rc::clone(
            self.stands
                .entry((region, kind.clone()))
                .or_insert_with(|| Rc::new(box_stands(world, region, std::slice::from_ref(fp)))),
        );
        if goals.is_empty() {
            return Rc::default();
        }
        let floods = &mut self.floods;
        let walked = self
            .from_seat
            .entry((start, kind.clone()))
            .or_insert_with(|| {
                *floods += 1;
                world.walk_flood(start, fp, &|_| false)
            });
        let Some(first) = goals.iter().position(|g| walked.contains(g)) else {
            return Rc::default();
        };
        // The cells before `first` are none the seat's walk reaches, and one
        // the reached cell joined would be, so they stay out.
        let joined = self.joined.entry((region, kind, first)).or_insert_with(|| {
            *floods += 1;
            let (lo, hi) = region;
            let m = CELL_JOIN_MARGIN;
            let outside = move |c: [i32; 3]| (0..3).any(|i| c[i] < lo[i] - m || c[i] > hi[i] + m);
            let joins = world.walk_flood(goals[first], fp, &outside);
            Rc::new(
                goals[first..]
                    .iter()
                    .filter(|g| joins.contains(*g))
                    .copied()
                    .collect(),
            )
        });
        Rc::clone(joined)
    }
}

/// The `DW1089` refusal itself.
fn unreached(
    datum: &str,
    who: &str,
    seat: [i32; 3],
    region: ([i32; 3], [i32; 3]),
    entity: &str,
) -> Failure {
    Failure {
        code: DW_CENSUS_UNREACHED,
        message: format!(
            "`{datum}` counts the bodies in {:?}..{:?}, but {who} seated at {seat:?} cannot walk \
             into that box at its footprint ({entity}) over the world with no gate a mob opens — \
             the count can never rise for it. Open a way from the seat to the box (a gate the mob \
             passes, a gap its body fits), or move the box or the seat",
            region.0, region.1
        ),
    }
}

/// A body as the refusal names it: its kind, and its size where it declares one.
pub(in crate::compiler::nav) fn sized_words(
    entity: &str,
    attributes: Option<&delvewright_dsl::MobAttributes>,
) -> String {
    match attributes.and_then(|a| a.scale) {
        Some(s) => format!("{entity} at `scale` {s}"),
        None => entity.to_string(),
    }
}

/// What the census proof established: its binding, and per counted datum
/// the cells its bodies are placed on.
#[derive(Clone, Debug, Default)]
pub struct CensusProof {
    /// The binding line's counts.
    pub binding: CensusBinding,
    /// **Where a census places its bodies** (spec-0134 §1), per counted datum,
    /// in placement order: for a census of a wave or an actor, the cells of
    /// its box that body's own walk from its seat reaches ([`Walks::seat_cells`],
    /// for every mob kind of a wave) — so no body is put inside a block, onto
    /// a floor's course, or into a pocket of the box it could never walk to;
    /// for a census of a kind or an NPC, which names no seat, every cell of
    /// the box a body of the set stands in ([`box_stands`]). A vehicle's
    /// riders are placed by boarding and take none.
    pub cells: BTreeMap<String, Vec<[i32; 3]>>,
}

/// The census proof over the assembled world: every wave's spawn anchor (for
/// each mob kind of the wave) and every actor's mark reaches its box
/// (`DW1089`), and the cells each census places its bodies on, from the same
/// walk over the same world with no gate a mob opens.
pub fn check_censuses(plan: &Plan, world: &World) -> Result<CensusProof, Failure> {
    let entity_world;
    let world: &World = if world.has_use_gates() {
        entity_world = world.without_gate_use();
        &entity_world
    } else {
        world
    };
    let c = plan.campaign;
    let mut proof = CensusProof::default();
    let mut walks = Walks::new(world);
    let b = &mut proof.binding;
    for s in &c.quests.content.state {
        let Some(k) = &s.counts else {
            continue;
        };
        b.datums += 1;
        let Some(region) = plan.zone_box(&k.region) else {
            continue;
        };
        let seats: Vec<(String, [i32; 3], String, Footprint)> = match &k.of {
            CensusOf::Wave(w) => {
                let Some(wave) = c.quests.content.waves.iter().find(|x| x.id == *w) else {
                    continue;
                };
                let Some(area) = crate::compiler::plan::wave_area(c, w.as_str()) else {
                    continue;
                };
                let Some(seat) = plan.point(area, wave.anchor.as_str()) else {
                    continue;
                };
                wave.mobs
                    .iter()
                    .map(|m| {
                        (
                            format!("a `{}` of `{}`", m.entity, w.as_str()),
                            seat,
                            sized_words(&m.entity, m.attributes.as_ref()),
                            super::mob_footprint(m),
                        )
                    })
                    .collect()
            }
            CensusOf::Actor(a) => {
                let Some(actor) = c.quests.content.actors.iter().find(|x| x.id == *a) else {
                    continue;
                };
                let Some(seat) = plan.body_point(delvewright_dsl::BodyRef::Actor(actor)) else {
                    continue;
                };
                vec![(
                    format!("`{}`", a.as_str()),
                    seat,
                    sized_words(&super::actor_body_entity(actor), actor.attributes.as_ref()),
                    super::actor_footprint(c, actor),
                )]
            }
            CensusOf::Npc(n) => {
                b.unproven += 1;
                let worn = c
                    .npcs
                    .content
                    .npcs
                    .iter()
                    .find(|x| x.id == *n)
                    .map(|x| delvewright_dsl::BodyRef::Npc(x).worn_entity().to_string());
                let fps: Vec<Footprint> = worn.iter().map(|e| entity_footprint(e, None)).collect();
                proof
                    .cells
                    .insert(s.id.as_str().to_string(), box_stands(world, region, &fps));
                continue;
            }
            CensusOf::Kind(kind) => {
                b.unproven += 1;
                proof.cells.insert(
                    s.id.as_str().to_string(),
                    box_stands(world, region, &[entity_footprint(kind, None)]),
                );
                continue;
            }
            CensusOf::Riders(_) => {
                b.unproven += 1;
                continue;
            }
        };
        // Every body of the set walks to the cells it is put on: the box's
        // cells each seat-and-kind's walk reaches, kept where all agree.
        let mut cells: Option<Vec<[i32; 3]>> = None;
        for (who, seat, entity, fp) in seats {
            let reached = walks.seat_cells(seat, region, &fp);
            if reached.is_empty() {
                return Err(unreached(s.id.as_str(), &who, seat, region, &entity));
            }
            b.proven += 1;
            cells = Some(match cells {
                None => reached.to_vec(),
                Some(prev) => {
                    let reached: BTreeSet<_> = reached.iter().collect();
                    prev.into_iter().filter(|c| reached.contains(c)).collect()
                }
            });
        }
        proof
            .cells
            .insert(s.id.as_str().to_string(), cells.unwrap_or_default());
    }
    Ok(proof)
}

/// The cells of `region` every footprint of `fps` stands in, nearest the
/// box's horizontal centre first, then lowest, then by cell.
pub(in crate::compiler::nav) fn box_stands(
    world: &World,
    region: ([i32; 3], [i32; 3]),
    fps: &[Footprint],
) -> Vec<[i32; 3]> {
    let (lo, hi) = region;
    let centre2 = [lo[0] + hi[0], lo[2] + hi[2]];
    let mut cells: Vec<[i32; 3]> = crate::compiler::assembled::region_cells(lo, hi)
        .filter(|cell| fps.iter().all(|fp| world.walk_stands_fp(*cell, fp)))
        .collect();
    cells.sort_by_key(|cell| {
        let dx = 2 * cell[0] - centre2[0];
        let dz = 2 * cell[2] - centre2[1];
        (dx * dx + dz * dz, cell[1], *cell)
    });
    cells
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::nav::testkit::floored;

    fn seat_cells(world: &World, seat: [i32; 3], region: Region, fp: &Footprint) -> Vec<[i32; 3]> {
        Walks::new(world).seat_cells(seat, region, fp).to_vec()
    }

    fn seat_reaches(world: &World, seat: [i32; 3], region: Region, fp: &Footprint) -> bool {
        !seat_cells(world, seat, region, fp).is_empty()
    }

    /// A goat's pen across a fence (a two-high wall at x = 5) from its seat;
    /// with `gate` the fence has a one-cell gap.
    fn pen(gate: bool) -> World {
        let mut walls: Vec<[i32; 3]> = Vec::new();
        for z in 0..5 {
            if gate && z == 2 {
                continue;
            }
            walls.push([5, 65, z]);
            walls.push([5, 66, z]);
        }
        floored(10, 5, 65, &walls)
    }

    #[test]
    fn a_goat_across_a_fence_from_its_pen_does_not_reach_it_and_a_gate_lets_it() {
        let goat = entity_footprint("minecraft:goat", None);
        let pen_box = ([7, 65, 1], [9, 65, 3]);
        assert!(!seat_reaches(&pen(false), [1, 65, 2], pen_box, &goat));
        assert!(seat_reaches(&pen(true), [1, 65, 2], pen_box, &goat));
        let f = unreached(
            "state/goats-home",
            "a goat",
            [1, 65, 2],
            pen_box,
            "minecraft:goat",
        );
        assert_eq!(f.code, "DW1089");
    }

    /// A box that takes in the floor course under its standing course (the
    /// stage's box, two courses tall from the floor) holds only the cells a
    /// body stands in: never the floor's own cells, where a body put there
    /// suffocates, and never a wall's.
    #[test]
    fn a_census_places_on_standable_cells_only_and_never_in_the_floor() {
        let world = pen(false);
        let goat = entity_footprint("minecraft:goat", None);
        let cells = box_stands(
            &world,
            ([3, 64, 1], [6, 65, 3]),
            std::slice::from_ref(&goat),
        );
        assert!(!cells.is_empty());
        assert!(cells.iter().all(|c| c[1] == 65), "{cells:?}");
        assert!(cells.iter().all(|c| c[0] != 5), "a wall's cell: {cells:?}");
        let distinct: BTreeSet<_> = cells.iter().collect();
        assert_eq!(distinct.len(), cells.len());
        // The old placement, the box's centre on its floor course, is no
        // cell a body stands in.
        assert!(!cells.contains(&[5, 64, 2]));
    }

    /// A pen whose centre cell is sealed off by a two-high ring of wall: it
    /// stands (floor under it, headroom over it) and no walk meets it.
    fn sealed_centre() -> World {
        let mut walls: Vec<[i32; 3]> = Vec::new();
        for y in [65, 66] {
            for z in 2..=4 {
                walls.push([5, y, z]);
                walls.push([7, y, z]);
            }
            walls.push([6, y, 2]);
            walls.push([6, y, 4]);
        }
        floored(12, 7, 65, &walls)
    }

    /// **A census places a body only on a cell its walk reaches.** The sealed
    /// centre is the box's first standable cell, where the placement used to
    /// start; the body's own walk from its seat never meets it, so it is no
    /// cell of the census. Every other cell the walk reaches is kept, in the
    /// same order, and the answer agrees with the reach proof's.
    #[test]
    fn a_census_places_on_no_cell_its_walk_never_meets() {
        let world = sealed_centre();
        let goat = entity_footprint("minecraft:goat", None);
        let pen_box = ([4, 65, 1], [8, 65, 5]);
        let stands = box_stands(&world, pen_box, std::slice::from_ref(&goat));
        assert_eq!(
            stands[0],
            [6, 65, 3],
            "the sealed centre stands, and comes first"
        );
        let cells = seat_cells(&world, [1, 65, 3], pen_box, &goat);
        assert!(!cells.contains(&[6, 65, 3]), "{cells:?}");
        let expected: Vec<[i32; 3]> = stands
            .iter()
            .copied()
            .filter(|c| *c != [6, 65, 3])
            .collect();
        assert_eq!(cells, expected);
        assert!(seat_reaches(&world, [1, 65, 3], pen_box, &goat));
        // A seat inside the sealed cell reaches only it.
        assert_eq!(
            seat_cells(&world, [6, 65, 3], pen_box, &goat),
            vec![[6, 65, 3]]
        );
        // No walk in, no cell, and the proof refuses alike.
        let fenced = pen(false);
        let pen_box = ([7, 65, 1], [9, 65, 3]);
        assert!(seat_cells(&fenced, [1, 65, 2], pen_box, &goat).is_empty());
        assert!(!seat_reaches(&fenced, [1, 65, 2], pen_box, &goat));
    }

    /// The answer asked a cell at a time of the one router: what
    /// [`Walks::seat_cells`] answers by flood.
    fn seat_cells_by_search(
        world: &World,
        seat: [i32; 3],
        region: Region,
        fp: &Footprint,
    ) -> Vec<[i32; 3]> {
        let Some(start) = world.snap_standable_fp(seat, SNAP_RADIUS, fp) else {
            return Vec::new();
        };
        let goals = box_stands(world, region, std::slice::from_ref(fp));
        let Some(first) = goals
            .iter()
            .position(|g| world.find_path_fp(start, *g, fp).is_some())
        else {
            return Vec::new();
        };
        let (lo, hi) = region;
        let m = CELL_JOIN_MARGIN;
        let outside = move |c: [i32; 3]| (0..3).any(|i| c[i] < lo[i] - m || c[i] > hi[i] + m);
        goals[first..]
            .iter()
            .filter(|g| {
                world
                    .find_path_avoiding(goals[first], **g, fp, &outside)
                    .is_some()
            })
            .copied()
            .collect()
    }

    /// **The flood is the per-cell search**: over generated rooms of columns of
    /// every height a step, a jump or neither climbs, slabs, fences, ladders,
    /// lintels and one-way moves (a declared jump; a ladder no wall holds the
    /// way back up to), for bodies one and two cells wide, two and three tall,
    /// asked in one memo so an answer kept for one seat or box is read by
    /// another.
    #[test]
    fn a_flood_answers_what_a_search_for_each_cell_answers() {
        let (mut some, mut none, mut partial, mut one_way) = (0, 0, 0, 0);
        for seed in 0..160u64 {
            let mut x = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
            let mut next = |n: u64| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                (x % n) as i32
            };
            const W: i32 = 11;
            let mut blocks: Vec<([i32; 3], &str)> = Vec::new();
            let mut top = BTreeMap::new();
            for cx in 0..W {
                for cz in 0..W {
                    // One room in four is near flat, so a walk covers it all.
                    let flat = seed % 4 == 0 && next(8) != 0;
                    let h = [0, 0, 0, 0, 0, 1, 1, 2, 4][next(9) as usize];
                    let h = if flat { 0 } else { h };
                    for y in 0..=h {
                        blocks.push(([cx, 64 + y, cz], "minecraft:stone"));
                    }
                    let y = 65 + h;
                    top.insert([cx, cz], y);
                    match if flat { 9 } else { next(14) } {
                        0 => blocks.push(([cx, y, cz], "minecraft:oak_slab[type=bottom]")),
                        1 => blocks.push(([cx, y, cz], "minecraft:oak_fence")),
                        2 => blocks.push(([cx, y + 2, cz], "minecraft:stone")),
                        3 => blocks.push(([cx, y, cz], "minecraft:ladder[facing=west]")),
                        _ => {}
                    }
                }
            }
            let mut world = crate::compiler::nav::testkit::blocks_world(&blocks);
            for _ in 0..3 {
                let mut cell = || {
                    let (cx, cz) = (next(W as u64), next(W as u64));
                    [cx, top[&[cx, cz]], cz]
                };
                world.declared_jumps.push((cell(), cell()));
            }
            let mut walks = Walks::new(&world);
            for entity in [
                "minecraft:goat",
                "minecraft:iron_golem",
                "minecraft:chicken",
            ] {
                let fp = entity_footprint(entity, None);
                for region in [([3, 64, 3], [8, 69, 8]), ([0, 64, 0], [10, 69, 10])] {
                    for _ in 0..3 {
                        let (cx, cz) = (next(W as u64), next(W as u64));
                        let seat = [cx, top[&[cx, cz]], cz];
                        let want = seat_cells_by_search(&world, seat, region, &fp);
                        let got = walks.seat_cells(seat, region, &fp);
                        assert_eq!(
                            *got, want,
                            "seed {seed}: {entity} at {seat:?} into {region:?}"
                        );
                        let stands = box_stands(&world, region, std::slice::from_ref(&fp)).len();
                        match want.len() {
                            0 => none += 1,
                            n if n < stands => partial += 1,
                            _ => some += 1,
                        }
                        if let (Some(a), Some(b)) = (want.first(), want.last()) {
                            one_way += usize::from(world.find_path_fp(*b, *a, &fp).is_none());
                        }
                    }
                }
            }
        }
        for (what, n) in [
            ("all", some),
            ("none", none),
            ("partial", partial),
            ("one-way", one_way),
        ] {
            assert!(
                n > 20,
                "{what}: {n} (all {some}, none {none}, partial {partial}, one-way {one_way})"
            );
        }
    }

    /// **A condition more is no flood more**: the walks taken for a box and its
    /// seats are the same however many conditions count them.
    #[test]
    fn the_floods_do_not_grow_with_the_conditions() {
        let world = pen(true);
        let bodies = ["minecraft:goat", "minecraft:iron_golem"].map(|e| entity_footprint(e, None));
        let pen_box = ([6, 65, 0], [9, 65, 4]);
        let floods = |conditions: usize| {
            let mut walks = Walks::new(&world);
            for _ in 0..conditions {
                for fp in &bodies {
                    for seat in [[1, 65, 2], [2, 65, 2], [3, 65, 1]] {
                        walks.seat_cells(seat, pen_box, fp);
                    }
                }
            }
            walks.floods
        };
        // At most one flood a body and seat, and one a body in the box.
        assert!((1..=8).contains(&floods(1)), "{}", floods(1));
        assert_eq!(floods(40), floods(1));
    }

    #[test]
    fn the_binding_line_states_every_count() {
        let b = CensusBinding {
            datums: 2,
            proven: 3,
            unproven: 1,
        };
        assert!(
            b.line()
                .starts_with("census binding (DW1089): 2 counted datum(s); 3 body")
        );
    }
}
