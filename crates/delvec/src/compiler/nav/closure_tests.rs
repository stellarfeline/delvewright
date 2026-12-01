//! **What a block does by itself, as the walk reads it** (spec-0148 §5.3,
//! §6.2, acceptance criterion 10): the closure's frames, entered in the region
//! model, refuse a leg that needs passage through them and stand, to a proof
//! that needs closure, as having happened. Each test is red with its closure
//! forced empty.

use super::testkit::*;
use super::*;
use crate::compiler::blockstate::{BlockMap, BlockState};
use crate::compiler::mayhold::{Behaviour, Closure, Write, close_without};
use crate::compiler::plan::{RegionEvent, RegionEvents, RegionWrite, frame_events};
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
    let (passage, closing) = frame_events(closure);
    let mut e = RegionEvents::from(writes);
    e.extend(passage);
    e.closure_frames = closing;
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
    let rest = ev
        .iter()
        .find(|e| e.is_frame() && e.region == ([3, 65, 1], [3, 65, 1]))
        .expect("the corridor's cell under the sand may hold it");
    assert!(!rest.is_forced(), "a cell a fall may fill is never footing");
    route_visited(&w, &legs, &ev, &linear).expect_err("the column is closed to passage");
}

/// A lily pad a member may place is, to a proof that needs passage, a cell
/// over the water that may be walled and is never footing; to a proof that
/// needs closure — the shut model — it is laid. With the member's placing
/// forced empty, neither reading holds it.
#[test]
fn a_lily_pad_a_member_may_place_is_laid_to_the_shut_model_and_never_footing() {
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
    let ev = events(&on, Vec::new());
    let passage = w.region_state_at(&ev, 1, &linear);
    assert!(passage.unforced.contains(&cell), "never footing to passage");
    assert!(!passage.solid.contains(&cell));
    let closing = w.region_state_at(&ev.closure_reading(), 1, &linear);
    assert!(closing.solid.contains(&cell), "laid, to the shut model");
    assert!(
        closing
            .laid
            .iter()
            .any(|(r, blk)| r.0 == cell && blk.as_deref() == Some("minecraft:lily_pad"))
    );
    let off = close_without(&b, &[], &pad, &[Behaviour::Placed]);
    let ev = events(&off, Vec::new());
    assert!(
        !w.region_state_at(&ev.closure_reading(), 1, &linear)
            .solid
            .contains(&cell),
        "with the placing forced empty the shut model reads open water"
    );
}
