//! A leg from a cell a write has changed since the body came there.
//!
//! The room is a stone tank: a floor at `y = 60` over `x 0..=5, z 0..=2` (the
//! body stands at 61), walled all round, with a shore at `x = 6..=7` whose floor
//! tops out at `shore`. Step 1 brings the body to `[1, 61, 1]`, step 2 writes,
//! step 3 is the shore.

use super::*;
use crate::compiler::nav::route::leg::{judge_leg, route_walked_legs};
use crate::compiler::nav::testkit::{at_step, linear};
use crate::compiler::nav::{DW_CRITICAL_UNROUTABLE, LegRoute, verify_exported_routes};
use crate::compiler::plan::{RegionEvent, RegionWrite};

const STOOD: [i32; 3] = [1, 61, 1];

/// The tank, its shore's floor block at `shore`.
fn tank(shore: i32) -> World {
    World::from_solid_cells(walls(shore))
}

fn walls(shore: i32) -> BTreeSet<[i32; 3]> {
    let mut solid = BTreeSet::new();
    for x in -1..=8 {
        for z in -1..=3 {
            let rim = x == -1 || x == 8 || z == -1 || z == 3;
            let top = if rim {
                70
            } else if x >= 6 {
                shore
            } else {
                60
            };
            for y in 59..=top {
                solid.insert([x, y, z]);
            }
        }
    }
    solid
}

fn write(at: usize, box_: ([i32; 3], [i32; 3]), block: &str) -> RegionEvent {
    let kind = match block {
        "minecraft:air" => RegionWrite::Clear,
        "minecraft:water" | "minecraft:lava" => RegionWrite::Flood,
        _ => RegionWrite::Fill,
    };
    RegionEvent::forced(box_, kind, at).laying(block)
}

/// The tank's water, its surface at `top`.
fn sea(top: i32) -> ([i32; 3], [i32; 3]) {
    ([0, 61, 0], [5, top, 2])
}

fn leg(world: &World, to: [i32; 3], events: Vec<RegionEvent>) -> Result<LegRoute, String> {
    let events = RegionEvents::from(events);
    let ends = [at_step(STOOD, 1), at_step(to, 3)];
    judge_leg(world, &ends, &events, &linear).map_err(|f| {
        assert_eq!(f.code, DW_CRITICAL_UNROUTABLE, "{}", f.message);
        f.message
    })?;
    let mut legs = route_walked_legs(world, &ends, &events, &linear);
    assert_eq!(legs.len(), 1, "a leg the judge passes is routed");
    let leg = legs.remove(0).0;
    verify_exported_routes(world, std::slice::from_ref(&leg)).expect("the export holds the leg");
    Ok(leg)
}

/// The sea comes in over the cell the body stood in: it floats up, and swims
/// to the shore. No floor stands within the snap's reach of it.
#[test]
fn a_start_the_sea_has_flooded_swims_up_and_ashore() {
    let l = leg(
        &tank(65),
        [7, 66, 1],
        vec![write(2, sea(65), "minecraft:water")],
    )
    .expect("the shore is flush with the surface");
    assert_eq!(l.cells[0], [1, 65, 1], "afloat over where it stood");
    assert_eq!(l.cells.last(), Some(&[7, 66, 1]));
    assert!(
        l.water.len() == 5 && l.water.iter().all(|c| c[1] == 65),
        "it stays at the surface, where it breathes: {:?}",
        l.water
    );
}

/// The same sea with the shore two courses over the surface: no way out of the
/// water, and the refusal says where the body stood and what the proof assumed.
#[test]
fn a_flooded_start_with_no_shore_is_refused() {
    let said = refused(
        &tank(67),
        [7, 68, 1],
        vec![write(2, sea(65), "minecraft:water")],
    );
    assert!(said.contains("stands at [1, 61, 1]"), "{said}");
    assert!(said.contains("put it under water"), "{said}");
}

/// Judged alone: a refusal of whatever code the leg's own blame gives.
fn refused(world: &World, to: [i32; 3], events: Vec<RegionEvent>) -> String {
    judge_leg(
        world,
        &[at_step(STOOD, 1), at_step(to, 3)],
        &RegionEvents::from(events),
        &linear,
    )
    .expect_err("the body has no way on")
    .message
}

/// The harbour's own order: the world is built wet, an early act lets the sea
/// out, the body comes to the bare floor, and the sea is let in again.
#[test]
fn a_start_the_tide_has_come_back_over_swims_ashore() {
    let (lo, hi) = sea(65);
    let wet = crate::compiler::assembled::region_cells(lo, hi).collect();
    let world = World::from_solid_and_flooded(walls(65), wet);
    let out = write(0, sea(65), "minecraft:air");
    let dry = leg(&world, [5, 61, 1], vec![out.clone()]).expect("the floor is bare");
    assert!(dry.water.is_empty(), "{:?}", dry.water);
    let back = write(2, sea(65), "minecraft:water");
    let l = leg(&world, [7, 66, 1], vec![out, back]).expect("the sea is swum");
    assert_eq!(l.cells[0], [1, 65, 1]);
}

/// Water the party may never pour, and lava, are no water to start in: both
/// are refused as a start nothing changed is, and the first says that the
/// doubt is why.
#[test]
fn a_start_under_lava_or_unforced_water_is_judged_as_before() {
    let world = tank(65);
    let pour = RegionEvent::unforced(sea(65), RegionWrite::Flood, 2, "the payload of trap `t`")
        .laying("minecraft:water");
    let said = refused(&world, [7, 66, 1], vec![pour]);
    assert!(said.contains("visited anchor [1, 61, 1]"), "{said}");
    assert!(said.contains("may have reached that cell"), "{said}");
    assert!(!said.contains("Fix the prefab"), "{said}");
    let said = refused(
        &world,
        [7, 66, 1],
        vec![write(2, sea(65), "minecraft:lava")],
    );
    assert!(!said.contains("since it came there"), "{said}");
}

/// A start no write has touched is the snapped cell, whatever is written
/// elsewhere, and so is one whose water was there when the body came: an
/// anchor in a flooded cell with no floor near it is refused.
#[test]
fn a_start_the_world_has_not_changed_is_judged_as_before() {
    let world = tank(60);
    let far = write(2, ([5, 61, 0], [5, 61, 0]), "minecraft:stone");
    let l = leg(&world, [7, 61, 1], vec![far]).expect("the floor is open");
    assert_eq!(l.cells[0], STOOD);
    assert!(l.water.is_empty());

    let deep = tank(66);
    let said = refused(
        &deep,
        [7, 67, 1],
        vec![write(0, sea(66), "minecraft:water")],
    );
    assert!(said.contains("visited anchor [1, 61, 1]"), "{said}");
    assert!(!said.contains("since it came there"), "{said}");
}

/// The floor is taken from under the body: it starts where it comes down, and a
/// pit with nothing to stand on inside the fall it survives is no start.
#[test]
fn a_start_whose_floor_is_gone_is_where_the_body_falls_to() {
    // A cellar under the tank, open to the shore by a stair at x = 3..=5.
    let mut solid = BTreeSet::new();
    for x in -1..=8 {
        for z in 0..=2 {
            solid.insert([x, 60, z]);
            solid.insert([x, 50, z]);
        }
    }
    let world = World::from_solid_cells(solid.clone());
    let hole = write(2, ([1, 60, 1], [1, 60, 1]), "minecraft:air");
    let l = leg(&world, [7, 51, 1], vec![hole.clone()]).expect("the cellar's floor is walked");
    assert_eq!(l.cells[0], [1, 51, 1]);

    solid.retain(|c| c[1] == 60);
    let said = refused(&World::from_solid_cells(solid), [7, 61, 1], vec![hole]);
    assert!(said.contains("taken its floor"), "{said}");
    assert!(said.contains("there is no such place"), "{said}");
}

/// A block two high is laid where the body stands: it gets out on an open side.
/// Walled in on all four, it has nowhere.
#[test]
fn a_start_that_is_built_over_gets_out_beside_the_block() {
    let world = tank(60);
    let pillar = write(2, ([1, 61, 1], [1, 62, 1]), "minecraft:stone");
    let l = leg(&world, [7, 61, 1], vec![pillar]).expect("three sides are open");
    let d = (l.cells[0][0] - 1).abs() + (l.cells[0][2] - 1).abs();
    assert_eq!((d, l.cells[0][1]), (1, 61), "{:?}", l.cells);

    let hall = write(2, ([0, 61, 0], [2, 70, 2]), "minecraft:stone");
    let said = refused(&world, [7, 61, 1], vec![hall]);
    assert!(said.contains("built over it"), "{said}");
    assert!(said.contains("there is no such place"), "{said}");
}

/// The cells an act is made from after the sea came in are the shore's: the
/// walk region of a flooded start is what its own route reaches.
#[test]
fn the_region_of_a_flooded_start_is_what_its_route_reaches() {
    let world = tank(65);
    let events = RegionEvents::from(vec![write(2, sea(65), "minecraft:water")]);
    let from = at_step(STOOD, 1);
    let st = world.walked_leg_region_state(&events, &linear, 1, 3);
    let wet = world.with_region_state(&st);
    let start = LegStart::of(&world, &wet, &events, &linear, &from, 3, false);
    assert_eq!(start.stood(), Some(STOOD));
    let region = start.region(&wet, STOOD);
    assert_eq!(region.len(), 6, "{region:?}");
    for c in &region {
        assert!(start.route(&wet, *c).is_some(), "{c:?}");
    }
    // A leg inside step 1 has no write between its ends.
    let same = LegStart::of(&world, &wet, &events, &linear, &from, 1, false);
    assert_eq!(same.stood(), None);
    assert!(same.floor().is_none());
}
