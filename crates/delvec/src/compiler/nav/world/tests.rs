//! The world's tests: standability, the step rule, footprints, and the liveness
//! of staged volumes.

use super::*;
use crate::compiler::nav::testkit::*;
use crate::compiler::nav::*;
use crate::compiler::plan::RegionEvents;
use std::collections::{BTreeMap, BTreeSet};

/// A floor at `y - 1` over `[0,w) × [0,d)` with open air to `y + 3`, `solid`
/// extra cells, and one declared furniture region when `region` is `Some`.
fn floored_with_furniture(
    w: i32,
    d: i32,
    y: i32,
    extra: &[[i32; 3]],
    region: Option<([i32; 3], [i32; 3])>,
) -> World {
    floored_holding(w, d, y, extra, region, Vec::new())
}

/// [`floored_with_furniture`] with `seals` as the gates it was built holding.
fn floored_holding(
    w: i32,
    d: i32,
    y: i32,
    extra: &[[i32; 3]],
    region: Option<([i32; 3], [i32; 3])>,
    seals: Vec<crate::compiler::assembled::GateSeal>,
) -> World {
    let mut solid = BTreeSet::new();
    for x in 0..w {
        for z in 0..d {
            solid.insert([x, y - 1, z]);
        }
    }
    solid.extend(extra.iter().copied());
    World::from_occupancy(
        crate::compiler::assembled::Occupancy {
            standing: Default::default(),
            solid: solid.into(),
            tall: (BTreeSet::new()).into(),
            use_gates: (BTreeSet::new()).into(),
            flooded: (BTreeSet::new()).into(),
            partial: (BTreeMap::new()).into(),
            waterloggable: (BTreeSet::new()).into(),
            lava: (BTreeSet::new()).into(),
            climb: Default::default(),
            unheld_climb: Default::default(),
            material: Default::default(),
            footprints: Default::default(),
            tipping: Default::default(),
            leaves: Default::default(),
            hiding: Default::default(),
            hurting: Default::default(),
            rails: Default::default(),
        },
        Premises {
            ambient: Ambient::Void,
            base: "void",
            built: Vec::new(),
            lethal_regions: Vec::new(),
            staged_lethal: Vec::new(),
            loop_slabs: Vec::new(),
            furniture_regions: region
                .map(|r| vec![("anchor/table".to_string(), r)])
                .unwrap_or_default(),
            world_load_seals: seals,
            clocked_gates: BTreeSet::new(),
            objective_cells: Vec::new(),
            unbounded_fall: false,
            declared_jumps: Vec::new(),
        },
    )
}

/// **A gate seal is blamed where the body meets it, not only where the feet
/// stand** (`DW0317`). A walk down a ladder through a hole in a floor stands
/// its feet below the hole while its head is in it; the town's cellar way was
/// refused with no gate named, the counterfactual route's feet cells all
/// clear of the cover in the hole. The seal one cell over a route cell is
/// named; one two cells over, clear of a player's height, is not.
#[test]
fn a_gate_seal_at_the_head_of_a_route_cell_is_blamed() {
    let seal = |anchor: &str, at: [i32; 3]| crate::compiler::assembled::GateSeal {
        area: "area/a".to_string(),
        anchor: anchor.to_string(),
        region: (at, at),
        cells: 1,
        blocked: 1,
        foreign: 0,
        open_footprints: Vec::new(),
        hiding: Vec::new(),
        stand: None,
    };
    let feet = [3, 65, 3];
    let w = floored_holding(
        8,
        8,
        65,
        &[],
        None,
        vec![
            seal("anchor/hole", [3, 66, 3]),
            seal("anchor/over", [3, 67, 3]),
        ],
    );
    let named: Vec<&str> = w
        .gate_seals_over(&[feet])
        .iter()
        .map(|s| s.anchor.as_str())
        .collect();
    assert_eq!(named, ["anchor/hole"]);
}

/// **A body may not be proven to stand ON furniture** (spec-0065 §4.1, §9.3).
///
/// One solid block inside a furniture region, an air cell inside the same
/// region beside it, and the floor around both. Over the solid cell: refused.
/// Beside it, feet on the floor: untouched. With its feet in the region's
/// air cell and the floor under it: untouched, because the rule is the
/// support cell's membership, not the body's. The same world with the region
/// removed: all three stand.
#[test]
fn a_body_may_not_stand_on_a_solid_furniture_cell() {
    let top = [3, 65, 3];
    let region = ([3, 65, 3], [4, 65, 3]);
    let on = [3, 66, 3];
    let beside = [2, 65, 3];
    let over_air = [4, 65, 3];
    let fp = Footprint::player();
    let w = floored_with_furniture(8, 8, 65, &[top], Some(region));
    assert!(!w.standable_fp(on, &fp), "the table top is withheld");
    assert!(w.standable_fp(beside, &fp), "the floor beside it is not");
    assert!(
        w.standable_fp(over_air, &fp),
        "an air cell of the region withholds nothing"
    );
    assert_eq!(w.furniture_census(), (1, 1, 1));
    assert_eq!(w.furniture_over(&[on]), vec!["anchor/table"]);
    assert!(w.furniture_over(&[beside, over_air]).is_empty());

    let bare = floored_with_furniture(8, 8, 65, &[top], None);
    for c in [on, beside, over_air] {
        assert!(
            bare.standable_fp(c, &fp),
            "{c:?} stands with no declaration"
        );
    }
    assert_eq!(bare.furniture_census(), (0, 0, 0));
    // …and the counterfactuals lift it.
    assert!(w.without_exclusions().standable_fp(on, &fp));
    assert!(w.without_furniture().standable_fp(on, &fp));
}

/// **A body may not stand on the cell beside a killing volume's face.**
///
/// The impassable set used to be the volume's own cells, so the cell one east
/// of a box was standable, routable and exported — and a walker standing
/// anywhere in it reaches into the box, because a box selector is adjudicated
/// on hitbox intersection. Measured, twice, on the gallery's own ladder: the
/// bot died at `[12, 65, 21]` and `[12, 65, 24]`, both outside the west pit.
#[test]
fn a_walker_may_not_stand_on_the_cell_beside_a_volumes_face() {
    let pit = ([3, 65, 3], [5, 67, 5]);
    let w = floored_with_lethal(12, 12, 65, pit);
    // Inside: refused before and after — this is not what changed.
    assert!(!w.standable([4, 65, 4]));
    // The ring. Every cell that shares a face with the box, and the corners.
    for c in [
        [2, 65, 4],
        [6, 65, 4],
        [4, 65, 2],
        [4, 65, 6],
        [2, 65, 2],
        [6, 65, 6],
    ] {
        assert!(
            !w.standable(c),
            "a body standing anywhere in {c:?} reaches the box, so it is not footing"
        );
    }
    // …and the refusal stops there. Two cells out is real footing, or the
    // rule would be eating rooms rather than edges.
    assert!(w.standable([1, 65, 4]));
    assert!(w.standable([7, 65, 4]));
    assert!(w.standable([4, 65, 1]));
    // The declared cell count is unchanged: the ring is a routing answer, not
    // a redefinition of what the campaign declared, and `lethal-gate.json`
    // reports the declaration.
    assert_eq!(w.lethal_cells(), 3 * 3 * 3);
    assert!(w.is_lethal([4, 65, 4]));
    assert!(!w.is_lethal([6, 65, 4]));
}

/// A route that only exists by walking the ring is refused, and the refusal
/// can still NAME the volume — `lethal_volumes_over` reads the same widened
/// set, or the author would be sent to look at geometry that was never wrong.
#[test]
fn a_corridor_one_cell_wide_beside_a_volume_is_not_a_way_through() {
    // A 3x12 corridor with the pit filling all but one column of its width.
    let pit = ([0, 65, 4], [1, 67, 6]);
    let w = floored_with_lethal(3, 12, 65, pit);
    assert!(w.standable([2, 65, 1]), "the near end is footing");
    assert!(w.standable([2, 65, 10]), "so is the far end");
    // The only lane past the pit is x = 2, which is the ring.
    assert!(!w.standable([2, 65, 5]));
    assert_eq!(w.find_path([2, 65, 1], [2, 65, 10]), None);
    assert_eq!(
        w.lethal_volumes_over(&[[2, 65, 5]]),
        vec!["lethal/the-pit"],
        "the cell the counterfactual walk would have crossed names the volume"
    );
}

/// Anchor SEATING, not the boundary model ([`AnchorRoot`]). A ceiling anchor —
/// which every spec-0022 `collapse` payload must declare — is two blocks from
/// the cell on top of the roof and three from the floor of its own room, so an
/// unconfined nearest-standable snap seats it on the ROOF, a component no
/// player can walk to. Confining the snap to the declaring piece puts it back
/// on the floor. Both halves are asserted here: the confined seating is the
/// fix, the unconfined one is the defect it replaces.
#[test]
fn a_ceiling_anchor_seats_in_its_room_not_on_the_roof() {
    // A 7×7 room: floor y=63, ceiling y=68, walls between them.
    let mut solid = BTreeSet::new();
    for x in 0..7 {
        for z in 0..7 {
            solid.insert([x, 63, z]);
            solid.insert([x, 68, z]);
            for y in 64..68 {
                if x == 0 || x == 6 || z == 0 || z == 6 {
                    solid.insert([x, y, z]);
                }
            }
        }
    }
    let world = World::from_solid_cells(solid);
    let ceiling_anchor = [3, 67, 3];
    let (floor, roof) = ([3, 64, 3], [3, 69, 3]);

    // The defect: the nearest standable cell by squared distance is the roof
    // (Δy 2) rather than the room's own floor (Δy 3) — a solid ceiling in
    // between counts for nothing.
    let loose = world.walk_region(&[ceiling_anchor]);
    assert!(
        loose.contains(&roof),
        "unconfined snap climbs onto the roof"
    );
    assert!(
        !loose.contains(&floor),
        "and never reaches the room it was declared in"
    );

    // The fix: the piece AABB (y 63..=68) excludes the roof cell entirely.
    let seated = world.walk_region_rooted(&[AnchorRoot {
        at: ceiling_anchor,
        within: ([0, 63, 0], [6, 68, 6]),
    }]);
    assert!(seated.contains(&floor), "confined snap seats in the room");
    assert!(!seated.contains(&roof), "the roof is out of the piece");
}

#[test]
fn snap_finds_floor_in_front_of_a_solid_affordance() {
    // A solid altar block at the target; the nearest standable cell is beside
    // it (the NPC walks up to it, not into it).
    let world = floored(5, 5, 65, &[[2, 65, 2]]);
    assert!(world.snap_standable([2, 65, 2], 0).is_none());
    let snapped = world.snap_standable([2, 65, 2], 2).expect("floor nearby");
    assert!(world.standable(snapped));
    assert!((snapped[0] - 2).abs() + (snapped[2] - 2).abs() <= 1);
}

#[test]
fn snap_none_when_fully_embedded() {
    // A solid cell walled in by solids within the radius → no floor to snap to.
    let mut solid = BTreeSet::new();
    for dx in -2..=2 {
        for dy in -2..=2 {
            for dz in -2..=2 {
                solid.insert([10 + dx, 65 + dy, 10 + dz]);
            }
        }
    }
    let world = World::from_solid_cells(solid);
    assert!(world.snap_standable([10, 65, 10], 2).is_none());
}

#[test]
fn confined_cells_are_standable_distinct_and_ordered_by_distance() {
    // A 5×5 floored room. Placement floods standable cells from the anchor.
    let world = floored(5, 5, 65, &[]);
    let bounds = ([0, 64, 0], [4, 66, 4]);
    let cells = world.confined_standable_cells([2, 65, 2], bounds);
    // Every returned cell is standable, and all are distinct.
    for c in &cells {
        assert!(world.standable(*c), "non-standable cell {c:?}");
    }
    let uniq: BTreeSet<_> = cells.iter().copied().collect();
    assert_eq!(uniq.len(), cells.len(), "duplicate spawn cell");
    // The anchor's own snapped start comes first (distance 0), then its
    // cardinal neighbours (distance 1) before any distance-2 cell.
    assert_eq!(cells[0], [2, 65, 2]);
    // Non-increasing BFS distance is enforced by construction; spot-check that a
    // near cell precedes a far corner.
    let idx = |t: [i32; 3]| cells.iter().position(|c| *c == t).unwrap();
    assert!(idx([2, 65, 3]) < idx([0, 65, 0]));
}

#[test]
fn confined_cells_never_cross_a_socket_seam() {
    // Two 3-wide rooms sharing an open (air) seam at x=3 — as a mated jigsaw
    // socket would be. Confining to the left room's bounds must keep every
    // placement cell at x<=2, never flooding through the open seam into the
    // right room (the den↔mouth spill this fix prevents).
    let mut solid = BTreeSet::new();
    for x in 0..=6 {
        for z in 0..3 {
            solid.insert([x, 64, z]); // continuous floor across both rooms
            solid.insert([x, 67, z]); // ceiling
        }
    }
    let world = World::from_solid_cells(solid);
    let left_bounds = ([0, 64, 0], [2, 66, 2]);
    let cells = world.confined_standable_cells([1, 65, 1], left_bounds);
    assert!(!cells.is_empty());
    for c in &cells {
        assert!(
            c[0] <= 2,
            "placement {c:?} crossed the seam into the right room"
        );
    }
    // Sanity: the floor genuinely connects across the seam (an unconfined flood
    // would reach the right room), so confinement — not a wall — is what holds.
    assert!(world.find_path([1, 65, 1], [5, 65, 1]).is_some());
}

// --- spec-0016 §6: the aggro ring -----------------------------------

#[test]
fn aggro_ring_cells_sit_at_or_just_inside_the_radius() {
    // A 25×25 floored hall; the ring is drawn around its centre at radius 10.
    let world = floored(25, 25, 65, &[]);
    let bounds = ([0, 64, 0], [24, 66, 24]);
    let centre = [12, 65, 12];
    let ring = world.annulus_standable_cells(centre, bounds, 10.0, 1.0);
    assert!(!ring.is_empty(), "an open hall has a ring at radius 10");
    for c in &ring {
        assert!(world.standable(*c), "ring cell {c:?} is standable");
        let d = ((0..3)
            .map(|i| f64::from(c[i] - centre[i]).powi(2))
            .sum::<f64>())
        .sqrt();
        // One-sided on purpose: a cell OUTSIDE follow_range summons a mob
        // that perceives nobody and stands there.
        assert!(
            (9.0..=10.0).contains(&d),
            "ring cell {c:?} at distance {d} is outside [radius-1, radius]"
        );
    }
    // Ordered outermost-first — the edge of perception is where the fiction
    // (and the mechanic) puts them.
    let dist = |c: &[i32; 3]| {
        ((0..3)
            .map(|i| f64::from(c[i] - centre[i]).powi(2))
            .sum::<f64>())
        .sqrt()
    };
    assert!(
        dist(&ring[0]) >= dist(ring.last().unwrap()),
        "the ring is ordered outermost-first: {ring:?}"
    );
    // Deterministic (ADR-0006).
    assert_eq!(
        ring,
        world.annulus_standable_cells(centre, bounds, 10.0, 1.0)
    );
}

#[test]
fn aggro_ring_excludes_cells_that_cannot_see_the_defended_point() {
    // A hall with a full-height wall at x=12 splitting it in two, pierced by
    // nothing: cells on the far side are at ring distance but blind, so a mob
    // summoned there would acquire no target — the mechanic's whole point.
    let mut solid = BTreeSet::new();
    for x in 0..25 {
        for z in 0..9 {
            solid.insert([x, 64, z]);
            solid.insert([x, 68, z]);
        }
    }
    for z in 0..9 {
        for y in 65..=67 {
            solid.insert([18, y, z]);
        }
    }
    // Leave a floor-level gap so the far side stays walk-REACHABLE (this is a
    // sight test, not a reachability test).
    solid.remove(&[18, 65, 4]);
    solid.remove(&[18, 66, 4]);
    let world = World::from_solid_cells(solid);
    let bounds = ([0, 64, 0], [24, 67, 8]);
    let centre = [8, 65, 4];
    let ring = world.annulus_standable_cells(centre, bounds, 10.0, 1.0);
    assert!(!ring.is_empty(), "the near side offers ring cells");
    for c in &ring {
        assert!(
            world.has_line_of_sight(*c, centre),
            "ring cell {c:?} must see the defended point"
        );
    }
    // A far-side cell at exactly ring distance is excluded despite standing
    // and being reachable through the gap.
    let blind = [18 + 1, 65, 0];
    if world.standable(blind) {
        let d = ((0..3)
            .map(|i| f64::from(blind[i] - centre[i]).powi(2))
            .sum::<f64>())
        .sqrt();
        if (9.0..=10.0).contains(&d) {
            assert!(
                !ring.contains(&blind),
                "a blind cell at ring distance must be excluded"
            );
        }
    }
}

#[test]
fn aggro_ring_is_empty_when_the_room_is_smaller_than_the_radius() {
    // The DW0387 shape: a 5×5 room has no cell 20 blocks from its centre.
    let world = floored(5, 5, 65, &[]);
    let bounds = ([0, 64, 0], [4, 66, 4]);
    assert!(
        world
            .annulus_standable_cells([2, 65, 2], bounds, 20.0, 1.0)
            .is_empty()
    );
}

#[test]
fn confined_cells_deterministic_across_runs() {
    let world = floored(6, 4, 65, &[[3, 65, 1]]);
    let bounds = ([0, 64, 0], [5, 66, 3]);
    let a = world.confined_standable_cells([1, 65, 1], bounds);
    let b = world.confined_standable_cells([1, 65, 1], bounds);
    assert_eq!(a, b);
}

#[test]
fn step_up_needs_head_clearance_to_jump() {
    // Lower stand at x=0 (floor y64 → stand y65); raised stand at x=1,2 (floor
    // y65 → stand y66). Reaching the raised floor means jumping up one block at
    // x=0, whose head sweeps the cell two above the feet ([0,67,0]).
    let mk = |low_ceiling: bool| {
        let mut solid = BTreeSet::new();
        solid.insert([0, 64, 0]); // lower floor
        solid.insert([1, 65, 0]); // raised floor
        solid.insert([2, 65, 0]);
        if low_ceiling {
            solid.insert([0, 67, 0]); // ceiling two above the jumper's feet
        }
        World::from_solid_cells(solid)
    };
    // Open headroom: the jump-up is walkable.
    let open = mk(false);
    assert!(open.standable([0, 65, 0]) && open.standable([2, 66, 0]));
    assert!(open.find_path([0, 65, 0], [2, 66, 0]).is_some());
    // A ceiling two above the feet blocks the jump (the entity would head-bonk),
    // so no walkable path exists — the DW0311 case a runtime bot rejects with
    // "No path to the goal!".
    let low = mk(true);
    assert!(low.standable([0, 65, 0]) && low.standable([2, 66, 0]));
    assert!(low.find_path([0, 65, 0], [2, 66, 0]).is_none());
}

#[test]
fn fence_top_is_not_standable_and_fence_is_not_passable() {
    // The owner-hit island bug, modelled: a 1.5-tall oak_fence is neither a
    // floor (no walking player can jump 1.5 onto its top) nor a passable cell.
    let world = classified(3, 1, 65, &[[1, 65, 0]], &[]);
    assert!(
        !world.standable([1, 66, 0]),
        "a fence-top cell must not be standable (the old full-solid model's bug)"
    );
    assert!(
        !world.standable([1, 65, 0]),
        "the fence cell itself must not be passable"
    );
    // The two floor cells beside it are fine but no longer connected.
    assert!(world.standable([0, 65, 0]) && world.standable([2, 65, 0]));
    assert!(
        world.find_path([0, 65, 0], [2, 65, 0]).is_none(),
        "no route through or over a fence line"
    );
}

#[test]
fn open_fence_gate_is_a_passable_threshold_with_no_use_tag() {
    // An authored-open gate (block state open=true) is just a passable cell:
    // no use-gate tag, and even gate-incapable walkers pass it.
    let world = classified(3, 1, 65, &[], &[]); // flat; the "gate" cell is plain air
    assert!(world.find_path([0, 65, 0], [2, 65, 0]).is_some());
    assert!(!world.is_use_gate([1, 65, 0]));
}

#[test]
fn player_footprint_matches_pre_0_6_walkability() {
    // find_path (the delegating wrapper) must equal find_path_fp(player) — the
    // byte-identity guarantee for move-npc / critical-path.
    let world = floored(6, 3, 65, &[[3, 65, 1]]);
    let fp = Footprint::player();
    let a = [0, 65, 1];
    let b = [5, 65, 1];
    assert_eq!(world.find_path(a, b), world.find_path_fp(a, b, &fp));
    // Player footprint is one column, two cells tall.
    assert_eq!(fp.cols, vec![[0, 0]]);
    assert_eq!(fp.height, 2);
}

#[test]
fn tall_footprint_cannot_walk_a_two_high_gap_a_player_fits() {
    // `floored` gives a floor at y-1 and a ceiling at y+2 → two clear cells (y,
    // y+1): a player (2 tall) fits; a warden (2.9 → 3 tall) head-bonks the
    // ceiling, so its footprint has no walkable path (the DW0325 condition).
    let world = floored(6, 3, 65, &[]);
    let a = [0, 65, 1];
    let b = [5, 65, 1];
    let player = Footprint::player();
    let warden = entity_footprint("minecraft:warden", None);
    assert_eq!(warden.height, 3, "warden is 2.9 tall → 3 cells");
    assert!(
        world.find_path_fp(a, b, &player).is_some(),
        "a player fits the 2-high corridor"
    );
    assert!(
        !world.standable_fp(a, &warden),
        "a warden cannot stand under a 2-high ceiling"
    );
    assert!(
        world.find_path_fp(a, b, &warden).is_none(),
        "a warden cannot walk the 2-high corridor → unroutable"
    );
    // The best-effort blocked-cell reporter names a non-standable cell on the leg.
    let blocked = first_blocked_fp(&world, a, b, &warden);
    assert!(!world.standable_fp(blocked, &warden));
}

#[test]
fn dims_table_and_default_fallback() {
    // Sub-block-wide mobs are single-column; the default fallback is humanoid.
    assert_eq!(entity_footprint("minecraft:sheep", None).cols, vec![[0, 0]]);
    assert_eq!(entity_footprint("minecraft:sheep", None).height, 2); // 1.3 → 2
    assert_eq!(entity_footprint("minecraft:iron_golem", None).height, 3); // 2.7 → 3
    let unknown = entity_footprint("minecraft:some_new_mob", None);
    assert_eq!(unknown.cols, vec![[0, 0]]);
    assert_eq!(unknown.height, 2);
}

#[test]
fn step_up_from_a_bottom_slab_onto_a_full_block_is_impossible() {
    // THE regression the full-cube model proved wrong. Standing on a bottom
    // slab puts the feet at y=65.5; the neighbouring ledge's top face is at
    // y=67.0 — a **1.5-block** rise, past the ~1.25-block jump apex. The old
    // model saw an ordinary "+1 cell" step (feet cell 66 → 67) and proved a
    // route no player and no mineflayer bot can walk.
    let world = blocks_world(&[
        ([0, 64, 0], "minecraft:stone"), // support under the slab
        ([0, 65, 0], "minecraft:oak_slab[type=bottom]"), // stand at y=65.5
        ([1, 64, 0], "minecraft:stone"),
        ([1, 65, 0], "minecraft:stone"),
        ([1, 66, 0], "minecraft:stone"), // ledge top at y=67.0
    ]);
    // Both standing cells are standable in isolation…
    assert!(world.standable([0, 66, 0]), "the slab top is standable");
    assert!(world.standable([1, 67, 0]), "the ledge top is standable");
    // …but no step connects them: 1.5 blocks is not jumpable.
    assert!(
        !world.neighbors([0, 66, 0]).contains(&[1, 67, 0]),
        "a 1.5-block rise must not be a legal step: {:?}",
        world.neighbors([0, 66, 0])
    );
    assert!(
        world.find_path([0, 66, 0], [1, 67, 0]).is_none(),
        "no route may cross an unjumpable rise"
    );
    // The same ledge one cell lower IS reachable — a 0.5-block auto-step off
    // the slab. The rule rejects the impossible rise, not the block kind.
    let ok = blocks_world(&[
        ([0, 64, 0], "minecraft:stone"),
        ([0, 65, 0], "minecraft:oak_slab[type=bottom]"),
        ([1, 64, 0], "minecraft:stone"),
        ([1, 65, 0], "minecraft:stone"),
    ]);
    assert!(
        ok.neighbors([0, 66, 0]).contains(&[1, 66, 0]),
        "slab top → full block top is a 0.5 auto-step: {:?}",
        ok.neighbors([0, 66, 0])
    );
}

#[test]
fn a_step_crosses_at_the_higher_floor_under_any_lid() {
    // A doorway two blocks high, its floor a block, a slab, a carpet or nothing
    // lower than the floor beside it. The body crosses at the higher floor, so
    // the lintel stops it both ways past the 3/16 it has over its head, and a
    // doorway a course higher stops neither.
    for (beside, passes) in [
        ("minecraft:stone", false),
        ("minecraft:oak_slab[type=bottom]", false),
        ("minecraft:white_carpet", true),
        ("minecraft:air", true),
    ] {
        for lintel in [67, 68] {
            let world = blocks_world(&[
                ([0, 64, 0], "minecraft:stone"),
                ([0, lintel, 0], "minecraft:stone"),
                ([1, 64, 0], "minecraft:stone"),
                ([1, 65, 0], beside),
            ]);
            let door = [0, 65, 0];
            let up = i32::from(matches!(
                world.rest_kind([1, 66, 0]),
                Some(crate::compiler::nav::RestKind::Standing)
            ));
            let out = [1, 65 + up, 0];
            assert!(world.standable(door) && world.standable(out), "{beside}");
            let want = passes || lintel == 68;
            assert_eq!(
                world.neighbors(door).contains(&out),
                want,
                "out onto {beside} under a lintel at {lintel}"
            );
            assert_eq!(
                world.neighbors(out).contains(&door),
                want,
                "in from {beside} under a lintel at {lintel}"
            );
            assert_eq!(
                world.body_edge_cells(out).contains(&door),
                want,
                "a body's whole reach, in from {beside} under a lintel at {lintel}"
            );
        }
    }
}

#[test]
fn top_slab_and_double_slab_are_full_height_steps() {
    // A `type=top` slab's walkable face IS the cell top, so stepping onto it
    // from a full floor one cell down is an ordinary 1.0-block jump — legal
    // with headroom. The half-step rule must key on the slab HALF, not on the
    // word "slab".
    let world = blocks_world(&[
        ([0, 64, 0], "minecraft:stone"),
        ([1, 64, 0], "minecraft:stone"),
        ([1, 65, 0], "minecraft:oak_slab[type=top]"),
    ]);
    assert!(
        world.neighbors([0, 65, 0]).contains(&[1, 66, 0]),
        "a top slab is a full-height step up: {:?}",
        world.neighbors([0, 65, 0])
    );
    // And from a top slab, the next full block one cell up is a normal 1.0
    // rise — unlike the bottom-slab case above, this stays legal.
    let world = blocks_world(&[
        ([0, 64, 0], "minecraft:stone"),
        ([0, 65, 0], "minecraft:oak_slab[type=top]"),
        ([1, 64, 0], "minecraft:stone"),
        ([1, 65, 0], "minecraft:stone"),
    ]);
    assert!(
        world.neighbors([0, 66, 0]).contains(&[1, 66, 0]),
        "top slab → full block at the same standing cell is level"
    );
}

#[test]
fn snow_layers_step_by_layer_count_and_thin_snow_is_walked_over() {
    // `snow` collision is `(layers-1)*2/16`: one layer has NO collision box at
    // all (walked straight over — the floor is what is under it), five layers
    // is a half-block auto-step, and a deep drift plus a full block above is
    // past the jump apex.
    let thin = blocks_world(&[
        ([0, 64, 0], "minecraft:stone"),
        ([0, 65, 0], "minecraft:snow[layers=1]"),
    ]);
    assert!(
        thin.standable([0, 65, 0]),
        "a single snow layer is walked through, not stood on top of"
    );
    let drift = blocks_world(&[
        ([0, 64, 0], "minecraft:stone"),
        ([1, 64, 0], "minecraft:stone"),
        ([1, 65, 0], "minecraft:snow[layers=5]"), // top at +0.5
    ]);
    assert!(
        drift.neighbors([0, 65, 0]).contains(&[1, 66, 0]),
        "a 5-layer drift is a 0.5-block auto-step: {:?}",
        drift.neighbors([0, 65, 0])
    );
    let over = blocks_world(&[
        ([0, 64, 0], "minecraft:stone"),
        ([0, 65, 0], "minecraft:snow[layers=5]"), // stand at y=65.5
        ([1, 64, 0], "minecraft:stone"),
        ([1, 65, 0], "minecraft:stone"),
        ([1, 66, 0], "minecraft:stone"), // ledge top at y=67.0
    ]);
    assert!(
        !over.neighbors([0, 66, 0]).contains(&[1, 67, 0]),
        "1.5 blocks up off a drift is not jumpable: {:?}",
        over.neighbors([0, 66, 0])
    );
}

#[test]
fn walk_cells_visits_every_cell_in_order() {
    // A long axis-aligned run visits each cell once, in order; the first
    // matching cell wins.
    let seen = std::cell::RefCell::new(Vec::new());
    let out = walk_cells([0.5, 0.5, 0.5], [4.5, 0.5, 0.5], |c| {
        seen.borrow_mut().push(c);
        c[0] == 3
    });
    assert_eq!(out, Some([3, 0, 0]));
    assert_eq!(
        *seen.borrow(),
        vec![[0, 0, 0], [1, 0, 0], [2, 0, 0], [3, 0, 0]]
    );
}

/// The cost currency: a flat step is one block of level walking, and every
/// sixteenth of height change (either direction) costs [`ELEV_WEIGHT`] more.
#[test]
fn step_cost_prices_elevation_change_in_walking_distance() {
    let flat = step_cost_16(64 * 16, 64 * 16);
    assert_eq!(
        flat, STEP_COST_16,
        "a level step costs one block of walking"
    );
    // A full block up and the same block down cost alike — bobbing is bobbing.
    let up = step_cost_16(64 * 16, 65 * 16);
    let down = step_cost_16(65 * 16, 64 * 16);
    assert_eq!(up, down);
    assert_eq!(
        up,
        STEP_COST_16 * (1 + ELEV_WEIGHT),
        "a 1-block rise costs one flat step plus ELEV_WEIGHT blocks of detour"
    );
    // A half-block (slab / path lip) costs proportionally less, so intentional
    // slab stairs are not treated like lumpy ground.
    assert!(step_cost_16(64 * 16, 64 * 16 + 8) < up);
    assert!(step_cost_16(64 * 16, 64 * 16 + 8) > flat);
}

/// The weight's own derivation, executable at last.
///
/// `ELEV_WEIGHT`'s doc comment argued from a jump arc of ≈12 airborne ticks
/// against ≈4.6 ticks of flat walking per block, and both of those numbers
/// lived in prose, so the arithmetic could not go red if either moved. They
/// are entries of the metrics table now, and this asserts the relationship
/// rather than executing it: the weight is a TUNED number an owner playtest
/// settled (round 8), so deriving it at run time would let an edit to a
/// physics fact silently move every route in every campaign. Asserting it
/// makes the same edit a red that says which decision has to be re-taken.
#[test]
fn the_elevation_weight_is_the_integer_under_its_jump_arc() {
    use delvewright_dsl::metrics::{JUMP_AIRBORNE_TICKS, walk_ticks_per_block};
    let blocks_of_walking_per_block_of_climb = JUMP_AIRBORNE_TICKS / walk_ticks_per_block();
    assert!(
        (blocks_of_walking_per_block_of_climb - 2.59).abs() < 0.01,
        "a block of climb costs about 2.5 blocks of walking time; got {blocks_of_walking_per_block_of_climb}"
    );
    assert_eq!(
        ELEV_WEIGHT,
        blocks_of_walking_per_block_of_climb.floor() as u32,
        "the weight is deliberately the integer UNDER the physical figure — \
         overpaying for flatness is what would distort routes on legitimately \
         sloped terrain"
    );
}

/// spec-0088 §4.1: **the two readings of one gate**, over synthetic flag
/// writes and a synthetic replay, with the region model's own ancestry rule
/// (a strict predecessor on a linear path, or step 0).
#[cfg(test)]
mod staged_liveness_tests {
    use super::*;
    use crate::compiler::plan::StagedGate;
    use crate::compiler::plan::{DataReplay, FlagEvent};

    fn linear(g: usize, s: usize) -> bool {
        g == 0 || g < s
    }

    fn gate(req: &[&str], forb: &[&str], state: &[(&str, i32)]) -> StagedGate {
        StagedGate {
            unleaned: Vec::new(),
            requires_flags: req.iter().map(|s| s.to_string()).collect(),
            forbids_flags: forb.iter().map(|s| s.to_string()).collect(),
            requires_state: state
                .iter()
                .map(|(s, v)| delvewright_dsl::StateCompare {
                    state: delvewright_dsl::StateId(s.to_string()),
                    op: delvewright_dsl::CompareOp::AtLeast,
                    value: *v,
                })
                .collect(),
            terms: Vec::new(),
        }
    }

    fn events(flags: &[(&str, usize, bool)]) -> RegionEvents {
        let mut ev = RegionEvents::default();
        ev.flags = flags
            .iter()
            .map(|(f, s, forced)| FlagEvent {
                flag: f.to_string(),
                fire_step: *s,
                forced: *forced,
            })
            .collect();
        ev
    }

    fn at(g: &StagedGate, ev: &RegionEvents, steps: usize) -> Vec<(bool, bool)> {
        (0..steps)
            .map(|s| {
                let l = liveness_of(g, ev, s, &linear);
                (l.may, l.is)
            })
            .collect()
    }

    /// spec-0145 §7: a condition the gate does not lean on is absent to `may`
    /// and shut to `is` — the same flag set by a forced beat at step 2 makes
    /// the gate may-live from step 3 and live nowhere.
    #[test]
    fn a_condition_not_leaned_on_is_absent_to_may_and_shut_to_is() {
        let mut g = gate(&["flag/lid"], &[], &[]);
        g.unleaned = vec!["condition/pigs-about".to_string()];
        let ev = events(&[("flag/lid", 2, true)]);
        assert_eq!(
            at(&g, &ev, 5),
            vec![
                (false, false),
                (false, false),
                (false, false),
                (true, false),
                (true, false)
            ]
        );
    }

    /// A required flag only a trap payload sets: may be live from step 0, live
    /// on the forced route nowhere.
    #[test]
    fn a_required_flag_only_a_trap_sets_may_live_from_zero_and_is_never_live() {
        let g = gate(&["flag/sprung"], &[], &[]);
        let ev = events(&[("flag/sprung", 0, false)]);
        assert_eq!(at(&g, &ev, 4), vec![(true, false); 4]);
    }

    /// The same flag set by a forced objective at step k: both readings from
    /// the first arrival whose ancestry contains k.
    #[test]
    fn a_required_flag_a_forced_beat_sets_is_live_from_the_next_arrival() {
        let g = gate(&["flag/lid"], &[], &[]);
        let ev = events(&[("flag/lid", 2, true)]);
        assert_eq!(
            at(&g, &ev, 5),
            vec![
                (false, false),
                (false, false),
                (false, false),
                (true, true),
                (true, true)
            ]
        );
    }

    /// A forbidden flag a trap payload sets: may be live unchanged (an
    /// unguaranteed firing may never open), live on the forced route nowhere.
    #[test]
    fn a_forbidden_flag_a_trap_sets_leaves_may_live_and_kills_is_live() {
        let g = gate(&[], &["flag/cold"], &[]);
        let ev = events(&[("flag/cold", 0, false)]);
        assert_eq!(at(&g, &ev, 3), vec![(true, false); 3]);
        // Set only by a forced beat at step 1: live on the forced route until
        // it, dead after it.
        let ev = events(&[("flag/cold", 1, true)]);
        assert_eq!(
            at(&g, &ev, 4),
            vec![(true, true), (true, true), (false, false), (false, false)]
        );
    }

    /// A numeric term the replay decides true at step k: both readings from k;
    /// one an unforced root writes may hold everywhere.
    #[test]
    fn a_numeric_term_the_replay_decides_true_at_k_is_live_from_k() {
        let g = gate(&[], &[], &[("state/water", 3)]);
        let mut ev = RegionEvents::default();
        let vals = |v: i64| {
            [("state/water".to_string(), Some(v))]
                .into_iter()
                .collect::<BTreeMap<String, Option<i64>>>()
        };
        ev.data = DataReplay {
            before: [(1, vals(0)), (2, vals(1)), (3, vals(3))]
                .into_iter()
                .collect(),
            end: vals(3),
            unforced_writers: BTreeSet::new(),
        };
        assert_eq!(
            at(&g, &ev, 5),
            vec![
                (false, false),
                (false, false),
                (false, false),
                (true, true),
                (true, true)
            ]
        );
        ev.data.unforced_writers.insert("state/water".to_string());
        assert!(at(&g, &ev, 3).iter().all(|(may, _)| *may));
        // An undatable value may hold, and is never decided.
        ev.data.unforced_writers.clear();
        ev.data
            .before
            .insert(1, [("state/water".to_string(), None)].into_iter().collect());
        assert_eq!(at(&g, &ev, 2)[1], (true, false));
    }
}

/// A hall floor at y = 63 with a 2x2 hatch at x 3..4, z 3..4 over a cellar
/// whose floor is y = 59, the hatch's cells holding `hatch` (air when `None`).
fn hatch_over_cellar(hatch: Option<&str>) -> World {
    let mut cells: Vec<([i32; 3], &str)> = Vec::new();
    for x in 0..8 {
        for z in 0..8 {
            cells.push(([x, 59, z], "minecraft:stone"));
            let in_hatch = (3..=4).contains(&x) && (3..=4).contains(&z);
            if !in_hatch {
                cells.push(([x, 63, z], "minecraft:stone"));
            } else if let Some(b) = hatch {
                cells.push(([x, 63, z], b));
            }
        }
    }
    crate::compiler::nav::testkit::blocks_world(&cells)
}

/// **A floor holds a body by its collision, not by holding a block.** Iron bars
/// laid through a floor are posts a body falls between: the cell over the
/// hatch is no place to stand, and a body walking onto it lands in the cellar.
/// A closed iron trapdoor in the same cells covers them and holds the body.
#[test]
fn a_body_falls_between_bars_laid_through_a_floor_and_stands_on_a_trapdoor() {
    let over = [3, 64, 3];
    let beside = [2, 64, 3];
    let bars = hatch_over_cellar(Some("minecraft:iron_bars"));
    assert!(bars.is_sieve([3, 63, 3]), "the hatch's bars are a sieve");
    assert!(!bars.standable(over), "no body stands over bars");
    assert!(
        bars.body_edge_cells(beside).contains(&[3, 60, 3]),
        "a body stepping onto the bars falls into the cellar: {:?}",
        bars.body_edge_cells(beside)
    );
    for lid in [
        "minecraft:iron_trapdoor[facing=north,half=top,open=false]",
        "minecraft:iron_trapdoor[facing=north,half=bottom,open=false]",
        "minecraft:stone",
    ] {
        let shut = hatch_over_cellar(Some(lid));
        assert!(!shut.is_sieve([3, 63, 3]), "{lid}");
        assert!(shut.standable(over), "{lid} holds a body");
        assert!(
            !shut.body_edge_cells(beside).iter().any(|c| c[1] < 63),
            "{lid}: no move below the hatch"
        );
    }
    // One bar set in solid ground holds: every body over it meets the post.
    let mut cells: Vec<([i32; 3], &str)> = Vec::new();
    for x in 0..5 {
        for z in 0..5 {
            cells.push(([x, 59, z], "minecraft:stone"));
            cells.push((
                [x, 63, z],
                if [x, z] == [2, 2] {
                    "minecraft:iron_bars"
                } else {
                    "minecraft:stone"
                },
            ));
        }
    }
    let lone = crate::compiler::nav::testkit::blocks_world(&cells);
    assert!(!lone.is_sieve([2, 63, 2]));
    assert!(lone.standable([2, 64, 2]));
}

/// **The reach graph flies a sieve at its posts.** The same 2x2 hatch of bars
/// over a shaft too deep to survive: the cell relation proves no landing down
/// it, so only a launch can find the fall, and a launch over the bars drops
/// between their posts and dies. Read as whole cells, the bars were a floor a
/// launch walked across.
#[test]
fn a_launch_over_bars_drops_between_their_posts() {
    let mut cells: Vec<([i32; 3], &str)> = Vec::new();
    for x in 0..8 {
        for z in 0..8 {
            cells.push(([x, 20, z], "minecraft:stone"));
            let in_hatch = (3..=4).contains(&x) && (3..=4).contains(&z);
            cells.push((
                [x, 63, z],
                if in_hatch {
                    "minecraft:iron_bars"
                } else {
                    "minecraft:stone"
                },
            ));
            // A wall round the hall, so the one way down is the hatch.
            if x == 0 || z == 0 || x == 7 || z == 7 {
                for y in 64..=67 {
                    cells.push(([x, y, z], "minecraft:stone"));
                }
            }
        }
    }
    let bars = crate::compiler::nav::testkit::blocks_world(&cells);
    assert!(bars.is_sieve([3, 63, 3]));
    assert!(
        bars.fatal_launch([2, 64, 3]).is_some(),
        "a launch onto the bars falls between the posts"
    );
    let stone: Vec<([i32; 3], &str)> = cells.iter().map(|(c, _)| (*c, "minecraft:stone")).collect();
    let floor = crate::compiler::nav::testkit::blocks_world(&stone);
    assert!(
        floor.fatal_launch([2, 64, 3]).is_none(),
        "the same floor in stone kills no launch"
    );
}

/// The seal a world-load gate lays is read through its block too: a hatch of
/// bars sealed over an open shaft is no floor, and the same region sealed
/// with a block that covers its cells is.
#[test]
fn a_seal_of_bars_through_a_floor_is_no_floor() {
    let open = hatch_over_cellar(None);
    let cells: BTreeSet<[i32; 3]> =
        crate::compiler::assembled::region_cells([3, 63, 3], [4, 63, 4]).collect();
    let bar = delvewright_dsl::blockshape::server_footprint("minecraft:iron_bars");
    let fps: BTreeMap<[i32; 3], delvewright_dsl::blockshape::Footprint16> =
        cells.iter().map(|c| (*c, bar)).collect();
    let barred = open.with_sealed_by(&cells, &fps, &BTreeSet::new());
    assert!(!barred.standable([3, 64, 3]));
    assert!(barred.body_edge_cells([2, 64, 3]).contains(&[3, 60, 3]));
    let shut = open.with_sealed(&cells);
    assert!(shut.standable([3, 64, 3]));
    assert!(!shut.body_edge_cells([2, 64, 3]).iter().any(|c| c[1] < 63));
}

/// **A wall laid to take floor away has a top, and a confined walk keeps off
/// it** ([`World::walls_over`], [`World::wall_tops`]). A lane one wide: kept
/// floor at both ends, the middle five cells taken away and walled, and a
/// two-step stair at the near end that stands a body one below the wall's
/// top. Over the walled world alone a body climbs the stair, steps onto the
/// wall and walks across the taken floor on it — the shape that let `DW0838`'s
/// flood without the commons cross the commons from a place's open side
/// (spec-0123 §5 with the reach graph). Kept off the wall's top, it does not.
#[test]
fn a_confined_walk_keeps_off_the_top_of_the_wall_it_laid() {
    let mut solid: BTreeSet<[i32; 3]> = BTreeSet::new();
    for x in -1..=11 {
        solid.insert([x, 63, 0]); // the lane's floor
        for y in 63..=72 {
            solid.insert([x, y, -1]);
            solid.insert([x, y, 1]);
        }
    }
    for y in 64..=72 {
        solid.insert([-1, y, 0]);
        solid.insert([11, y, 0]);
    }
    solid.insert([1, 64, 0]); // the stair: one up, then two up
    solid.insert([2, 64, 0]);
    solid.insert([2, 65, 0]);
    let w = World::from_solid_cells(solid);
    let taken: BTreeSet<[i32; 3]> = (3..=7).map(|x| [x, 64, 0]).collect();
    let walls = World::walls_over(&taken, &|p| !w.solid_at(p));
    assert_eq!(walls.len(), 15, "three high over five cells");
    let tops = World::wall_tops(&walls);
    assert_eq!(tops.len(), 5);
    let walled = w.with_sealed(&walls);
    let far = [9, 64, 0];
    let over = walled.body_flood(&[[0, 64, 0]], &Confinement::none());
    assert!(over.contains(&[2, 66, 0]), "the stair is climbed");
    assert!(
        over.contains(&far),
        "over the walled world alone a body walks the wall's top across"
    );
    let kept = walled.body_flood(&[[0, 64, 0]], &Confinement::cells(&|c| !tops.contains(&c)));
    assert!(
        !kept.contains(&far),
        "kept off the wall's top, it does not cross"
    );
}

/// A bank at y = 63 round a one-cell pit at x 3, z 2 whose floor is y = 62,
/// the pit's cell at y 63 holding `stone` (the stepping stone) — what Pip's
/// pond is to the body: a leaf flush with its rim.
fn stepping_stone_in_a_pit(stone: &str) -> World {
    let mut cells: Vec<([i32; 3], &str)> = Vec::new();
    for x in 0..7 {
        for z in 0..5 {
            cells.push(([x, 62, z], "minecraft:stone"));
            cells.push((
                [x, 63, z],
                if [x, z] == [3, 2] {
                    stone
                } else {
                    "minecraft:moss_block"
                },
            ));
        }
    }
    crate::compiler::nav::testkit::blocks_world(&cells)
}

/// **No body is proven to stand on a big dripleaf.** The leaf stops a body and
/// catches it for a moment, then tips it off (`blockshape::tips_body`): a body
/// over it in game is in the pit a second later. The walk, the reach graph's
/// rest states and every landing read one standing rule, so none of them
/// proves a stand there; the same cell in moss is a floor all three hold.
#[test]
fn no_body_is_proven_to_stand_on_a_big_dripleaf() {
    let over = [3, 64, 2];
    let beside = [2, 64, 2];
    let moss = stepping_stone_in_a_pit("minecraft:moss_block");
    assert!(moss.standable(over), "moss holds a body");
    assert!(moss.body_edge_cells(beside).contains(&over));
    assert!(moss.rest_kind(over).is_some());
    for tilt in ["none", "unstable", "partial", "full"] {
        let leaf = format!("minecraft:big_dripleaf[facing=east,tilt={tilt},waterlogged=false]");
        let w = stepping_stone_in_a_pit(&leaf);
        assert!(
            w.is_solid([3, 63, 2]),
            "{leaf}: the leaf stops a body walking into it"
        );
        assert!(!w.standable(over), "{leaf}: no body stands on the leaf");
        assert!(
            !w.body_edge_cells(beside).contains(&over),
            "{leaf}: no step onto the leaf: {:?}",
            w.body_edge_cells(beside)
        );
        assert_eq!(w.rest_kind(over), None, "{leaf}: no rest on the leaf");
    }
}

/// **The predicates the rest relation is made of are private to the world**
/// (spec-0151 §6, criterion 7): a reader outside `nav::world` asks
/// [`World::rest_kind`], the edges or the closure, and cannot compose its own
/// answer from the parts. The compiler enforces the visibility; this pins the
/// declarations it enforces, so widening one is a red here and not a quiet
/// edit (the `compile_fail` examples on [`World::rest_kind`] hold the same
/// line from outside the crate). `is_standable` and `holds_body` — the two
/// public second answers the round removed — are held absent.
#[test]
fn the_predicates_of_the_rest_relation_are_private_to_the_world() {
    const PRIVATE: &str = "pub(in crate::compiler::nav::world) fn ";
    let sources = [
        ("body.rs", include_str!("body.rs")),
        ("climb.rs", include_str!("climb.rs")),
        ("reach.rs", include_str!("reach.rs")),
    ];
    let mut checked = 0usize;
    for name in [
        "standable",
        "standable_fp",
        "is_occupied",
        "climb_cell_fp",
        "perch_feet_16_player",
        "perched_feet",
    ] {
        let decls: Vec<(&str, &str)> = sources
            .iter()
            .flat_map(|(file, src)| {
                src.lines()
                    .filter(move |l| l.trim_start().contains(&format!("fn {name}(")))
                    .map(move |l| (*file, l.trim_start()))
            })
            .collect();
        assert_eq!(
            decls.len(),
            1,
            "`{name}` is declared once in the world: {decls:?}"
        );
        let (file, line) = decls[0];
        assert!(
            line.starts_with(PRIVATE) || line.starts_with(&format!("fn {name}(")),
            "{file}: `{name}` is nameable outside `nav::world`: {line}"
        );
        checked += 1;
    }
    for gone in ["fn is_standable(", "fn holds_body("] {
        for (file, src) in &sources {
            assert!(!src.contains(gone), "{file} declares `{gone}` again");
        }
    }
    eprintln!("rest predicates private to the world: {checked} declaration(s) checked");
}

/// Bars standing in a wall are joined, so no body goes between their posts,
/// and bars laid flat still let one through the squares between their arms.
#[test]
fn a_wall_of_bars_stops_a_body_and_a_floor_of_them_drops_it() {
    const BARS: &str = "minecraft:iron_bars[east=true,west=true]";
    const STONE: &str = "minecraft:stone";
    let hall = |filling: Option<&'static str>, top: i32| {
        let mut b: Vec<([i32; 3], &str)> = Vec::new();
        for x in 5..15 {
            for z in 80..92 {
                b.push(([x, 63, z], STONE));
            }
            for y in 64..70 {
                let gap = (9..12).contains(&x) && y < top;
                if let Some(block) = if gap { filling } else { Some(STONE) } {
                    b.push(([x, y, 85], block));
                }
            }
        }
        // A rise behind the wall: the course a jump lands on.
        b.push(([11, 64, 84], STONE));
        let w = blocks_world(&b);
        let reached = w.body_flood(&[[9, 64, 87]], &Confinement::none());
        (
            w.is_sieve([10, 65, 85]),
            reached
                .iter()
                .any(|c| c[2] < 85 && (5..15).contains(&c[0]) && c[1] < 67),
        )
    };
    for top in [66, 67] {
        assert_eq!(
            hall(Some(BARS), top),
            (true, false),
            "through a wall of bars"
        );
        assert!(hall(None, top).1, "through the same opening with none");
    }
    let bar = delvewright_dsl::blockshape::server_footprint("minecraft:iron_bars");
    let cells: BTreeSet<[i32; 3]> =
        crate::compiler::assembled::region_cells([3, 63, 3], [4, 63, 4]).collect();
    let fps = cells.iter().map(|c| (*c, bar)).collect();
    let floor = hatch_over_cellar(None).with_sealed_by(&cells, &fps, &BTreeSet::new());
    assert!(floor.body_edge_cells([2, 64, 3]).contains(&[3, 60, 3]));
}
