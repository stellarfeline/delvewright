//! **What a block does by itself, as the walk reads it** (spec-0148 §5.3,
//! §6.2, acceptance criterion 10): the closure's frames, entered in the region
//! model, refuse a leg that needs passage through them and stand, to a proof
//! that needs closure, as having happened. Each test is red with its closure
//! forced empty.

use super::testkit::*;
use super::*;
use crate::compiler::blockstate::{BlockMap, BlockState};
use crate::compiler::mayhold::{Behaviour, Closure, Write, close_without};
use crate::compiler::plan::{RegionEvent, RegionEvents, RegionWrite, derived_frames};
use std::collections::BTreeSet;

fn blocks(cells: &[([i32; 3], &str)]) -> BlockMap {
    cells
        .iter()
        .map(|(c, s)| (*c, BlockState::new(s)))
        .collect()
}

fn world(b: &BlockMap) -> World {
    World::from_occupancy(
        crate::compiler::assembled::occupancy_over(b, &BTreeSet::new()),
        Premises::geometry_only(),
    )
}

fn wr(c: [i32; 3], block: &str) -> Write {
    Write {
        region: (c, c),
        block: block.to_string(),
        label: format!("a test write of `{block}`"),
    }
}

/// The region events of `writes` and of what `closure` derives.
fn events(closure: &Closure, writes: Vec<RegionEvent>) -> RegionEvents {
    let mut e = RegionEvents::from(writes);
    e.frames = derived_frames(closure);
    e
}

/// A water source a forced write lays beside an open floor floods the floor:
/// the leg across it is refused. With the fluid closure forced empty, only
/// the written cell is wet, and the leg walks round it.
#[test]
fn a_route_across_a_floor_a_written_source_floods_is_refused() {
    let mut cells = Vec::new();
    for x in 0..21 {
        for z in 0..3 {
            cells.push(([x, 64, z], "minecraft:stone"));
        }
    }
    let b = blocks(&cells);
    let w = world(&b);
    let source = [10, 65, 0];
    let writes = vec![wr(source, "minecraft:water")];
    let own = || {
        vec![RegionEvent::forced((source, source), RegionWrite::Flood, 0).laying("minecraft:water")]
    };
    let legs = [at_step([0, 65, 1], 1), at_step([20, 65, 1], 2)];
    let off = close_without(&b, &writes, &[], &[Behaviour::Flows]);
    route_visited(&w, &legs, &events(&off, own()), &linear)
        .expect("with the flow forced empty the leg walks round the one wet cell");
    let on = close_without(&b, &writes, &[], &[]);
    let err = route_visited(&w, &legs, &events(&on, own()), &linear)
        .expect_err("a floor the written source floods is no floor and no way");
    eprintln!("{}: {}", err.code, err.message.lines().next().unwrap_or(""));
}

/// A sand block a write lays in the air over a one-wide corridor may fall
/// down the column beneath it to the floor: the column is no way to a proof
/// that needs passage, and the cell it may come to rest in is no footing (no
/// write the party causes lays it). With the fall closure forced empty, the
/// corridor routes under the sand.
#[test]
fn a_column_a_written_sand_block_may_fall_down_is_closed_to_passage() {
    let mut cells = Vec::new();
    for x in 0..7 {
        cells.push(([x, 64, 1], "minecraft:stone"));
    }
    let b = blocks(&cells);
    let w = world(&b);
    let sand = [3, 70, 1];
    let writes = vec![wr(sand, "minecraft:sand")];
    let own =
        || vec![RegionEvent::forced((sand, sand), RegionWrite::Fill, 0).laying("minecraft:sand")];
    let legs = [at_step([0, 65, 1], 1), at_step([6, 65, 1], 2)];
    let off = close_without(&b, &writes, &[], &[Behaviour::Falls]);
    route_visited(&w, &legs, &events(&off, own()), &linear)
        .expect("with the fall forced empty the corridor routes under the sand");
    let on = close_without(&b, &writes, &[], &[]);
    let ev = events(&on, own());
    assert!(
        ev.frames
            .iter()
            .any(|f| f.region == ([3, 65, 1], [3, 65, 1])),
        "the corridor's cell under the sand is framed: never footing, never a way"
    );
    route_visited(&w, &legs, &ev, &linear).expect_err("the column is closed to passage");
}

/// A lily pad a member may place frames the cell over the water: to a proof
/// that needs passage it is walled and never footing; to a proof that needs
/// closure the cell is open (`RegionState::frames_open`). With the member's
/// placing forced empty, neither reading holds it.
#[test]
fn a_lily_pad_a_member_may_place_frames_the_cell_over_the_water() {
    let mut cells = Vec::new();
    for x in 0..3 {
        cells.push(([x, 63, 0], "minecraft:stone"));
        cells.push(([x, 64, 0], "minecraft:water"));
    }
    let b = blocks(&cells);
    let w = world(&b);
    let pad = vec!["minecraft:lily_pad".to_string()];
    let cell = [1, 65, 0];
    let on = close_without(&b, &[], &pad, &[]);
    let st = w.region_state_at(&events(&on, Vec::new()), 1, &linear);
    assert!(st.framed.contains(&cell), "never footing to passage");
    assert!(!st.frames_open().framed.contains(&cell));
    let off = close_without(&b, &[], &pad, &[Behaviour::Placed]);
    assert!(
        !w.region_state_at(&events(&off, Vec::new()), 1, &linear)
            .framed
            .contains(&cell)
    );
}

/// A stone floor 21 long and 3 wide at y = 64, open above.
fn floor_21x3() -> BlockMap {
    let mut cells = Vec::new();
    for x in 0..21 {
        for z in 0..3 {
            cells.push(([x, 64, z], "minecraft:stone"));
        }
    }
    blocks(&cells)
}

/// **A derived frame is dated by the write that causes it** (spec-0148 §5.1):
/// a forced fill of water at story step 2 floods the floor beside it. The
/// party crosses the floor on the leg that arrives at step 2, before the
/// write fires, and the crossing builds; a crossing demanded on the leg after
/// it is refused, naming the write. Undated (the closure as it stood before
/// this reading), the spread walls the floor from world load and the first
/// crossing is refused too.
#[test]
fn a_floor_the_story_floods_is_crossed_before_and_refused_after() {
    let b = floor_21x3();
    let w = world(&b);
    let source = [10, 65, 0];
    let writes = vec![wr(source, "minecraft:water")];
    let own = || {
        vec![RegionEvent::forced((source, source), RegionWrite::Flood, 2).laying("minecraft:water")]
    };
    let dated: std::collections::BTreeMap<_, _> =
        [(((source, source), "minecraft:water".to_string()), 2usize)].into();
    let (a, z) = ([0, 65, 1], [20, 65, 1]);
    let before = [at_step(a, 1), at_step(z, 2)];
    let after = [at_step(a, 1), at_step(z, 2), at_step(a, 3)];

    let closure = crate::compiler::mayhold::close_dated(&b, &writes, &[], &dated);
    assert!(
        closure
            .derived
            .iter()
            .filter(|d| d.behaviour == Behaviour::Flows)
            .all(|d| d.causes.is_some()),
        "every cell the written source floods is caused by it"
    );
    route_visited(&w, &before, &events(&closure, own()), &linear)
        .expect("before the story floods it, the floor is crossed");
    let err = route_visited(&w, &after, &events(&closure, own()), &linear)
        .expect_err("after the story floods it, the floor is no floor and no way");
    assert!(
        err.message
            .contains("once a test write of `minecraft:water` has fired"),
        "the refusal names the write that floods the floor: {}",
        err.message
    );

    // The perturbation toward the shape this reading replaces: undated, the
    // spread stands from world load and the crossing before is refused.
    let undated = close_without(&b, &writes, &[], &[]);
    route_visited(&w, &before, &events(&undated, own()), &linear)
        .expect_err("an undated spread walls the floor before the write");
}

/// **And the reverse**: water a forced clear empties at step 2 uncovers a
/// way across a basin. Before the clear the basin is water and the leg is
/// refused; after it the leg builds, and the basin's cleared cells hold no
/// frame, since no water is left to flow back into them.
#[test]
fn water_the_story_clears_uncovers_a_way_after_and_not_before() {
    let mut cells = Vec::new();
    for x in 0..21 {
        for z in 0..3 {
            cells.push(([x, 64, z], "minecraft:stone"));
            if !(8..=12).contains(&x) {
                cells.push(([x, 65, z], "minecraft:stone"));
            }
        }
    }
    // The basin: a sunk floor at y = 63 under three water layers it holds
    // at y = 64..65, walled by the floor's two raised ends.
    for x in 8..=12 {
        for z in 0..3 {
            cells.push(([x, 63, z], "minecraft:stone"));
            cells.retain(|(c, _)| *c != [x, 64, z]);
            cells.push(([x, 64, z], "minecraft:water"));
            cells.push(([x, 65, z], "minecraft:water"));
        }
    }
    let b = blocks(&cells);
    let w = world(&b);
    let basin = ([8, 64, 0], [12, 65, 2]);
    let writes = vec![Write {
        region: basin,
        block: "minecraft:air".to_string(),
        label: "a test clear of the basin".to_string(),
    }];
    let own = || vec![RegionEvent::forced(basin, RegionWrite::Clear, 2)];
    let closure = crate::compiler::mayhold::close_dated(&b, &writes, &[], &Default::default());
    let ev = events(&closure, own());
    assert!(
        !ev.frames
            .iter()
            .any(|f| { f.origin == crate::compiler::plan::FrameOrigin::Derived(Behaviour::Flows) }),
        "no water is left to flow back into the cleared basin: {:?}",
        ev.frames
    );
    let (a, z) = ([0, 66, 1], [20, 66, 1]);
    route_visited(&w, &[at_step(a, 1), at_step(z, 2)], &ev, &linear)
        .expect_err("before the clear, the basin is water the walk does not cross");
    route_visited(
        &w,
        &[at_step(a, 1), at_step(a, 2), at_step(z, 3)],
        &ev,
        &linear,
    )
    .expect("after the clear, the basin's floor is a way across");
}
