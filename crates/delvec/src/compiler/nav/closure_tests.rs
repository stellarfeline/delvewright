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

/// **And the reverse**: the story's water recedes. A forced fill of water at
/// step 1 floods the floor; a forced clear of its source at step 3 takes the
/// water away again, since flowing water with no source left does not stay.
/// The crossing on a leg between the two is refused; the crossing after the
/// clear builds. With the frame read as standing once caused, whatever a
/// later write leaves in its cause's box, the crossing after is refused too.
#[test]
fn water_the_story_clears_uncovers_a_way_after_and_not_before() {
    let b = floor_21x3();
    let w = world(&b);
    let source = [10, 65, 0];
    let writes = vec![wr(source, "minecraft:water"), wr(source, "minecraft:air")];
    let fill =
        RegionEvent::forced((source, source), RegionWrite::Flood, 1).laying("minecraft:water");
    let clear = RegionEvent::forced((source, source), RegionWrite::Clear, 3);
    let dated: std::collections::BTreeMap<_, _> =
        [(((source, source), "minecraft:water".to_string()), 1usize)].into();
    let closure = crate::compiler::mayhold::close_dated(&b, &writes, &[], &dated);
    let ev = events(&closure, vec![fill.clone(), clear]);
    let (a, z) = ([0, 65, 1], [20, 65, 1]);
    let err = route_visited(&w, &[at_step(a, 1), at_step(z, 2)], &ev, &linear)
        .expect_err("while the story's water stands, the floor is no way");
    assert!(
        err.message
            .contains("once a test write of `minecraft:water` has fired"),
        "{}",
        err.message
    );
    route_visited(&w, &[at_step(a, 3), at_step(z, 4)], &ev, &linear)
        .expect("once the story clears the source, the floor is a way again");
    // The perturbation: the fill alone, never cleared — the water stays.
    route_visited(
        &w,
        &[at_step(a, 3), at_step(z, 4)],
        &events(&closure, vec![fill]),
        &linear,
    )
    .expect_err("water the story never clears still stands after step 3");
}

/// **A flow is dated by its own causes, not by its step**: the story raises
/// water in a basin far off and floods the floor at the same step 1, then
/// clears the floor's source at step 3. The basin's water stands on; the
/// floor's spread lapses with its own source, and the crossing after the
/// clear builds. Dated by every write of its step, the floor's spread would
/// stand while the basin's water does, and keep the drained floor walled.
#[test]
fn a_flow_lapses_with_its_own_source_whatever_else_its_step_wrote() {
    let mut cells = Vec::new();
    for x in (0..21).chain(100..121) {
        for z in 0..3 {
            cells.push(([x, 64, z], "minecraft:stone"));
        }
    }
    let b = blocks(&cells);
    let w = world(&b);
    let source = [10, 65, 0];
    let basin = [110, 65, 0];
    let writes = vec![
        wr(source, "minecraft:water"),
        wr(basin, "minecraft:water"),
        wr(source, "minecraft:air"),
    ];
    let fill =
        RegionEvent::forced((source, source), RegionWrite::Flood, 1).laying("minecraft:water");
    let raise =
        RegionEvent::forced((basin, basin), RegionWrite::Flood, 1).laying("minecraft:water");
    let clear = RegionEvent::forced((source, source), RegionWrite::Clear, 3);
    let dated: std::collections::BTreeMap<_, _> = [
        (((source, source), "minecraft:water".to_string()), 1usize),
        (((basin, basin), "minecraft:water".to_string()), 1usize),
    ]
    .into();
    let closure = crate::compiler::mayhold::close_dated(&b, &writes, &[], &dated);
    let floor_spread: Vec<_> = closure
        .derived
        .iter()
        .filter(|d| d.behaviour == Behaviour::Flows && d.write.region.0[0] < 50)
        .collect();
    assert!(!floor_spread.is_empty(), "the floor's source spreads");
    for d in &floor_spread {
        assert_eq!(
            d.causes.as_deref(),
            Some(&[((source, source), "minecraft:water".to_string())][..]),
            "the floor's spread is caused by the floor's source alone: {}",
            d.write.label
        );
    }
    let ev = events(&closure, vec![fill, raise, clear]);
    let (a, z) = ([0, 65, 1], [20, 65, 1]);
    route_visited(&w, &[at_step(a, 1), at_step(z, 2)], &ev, &linear)
        .expect_err("while the floor's water stands, the floor is no way");
    route_visited(&w, &[at_step(a, 3), at_step(z, 4)], &ev, &linear)
        .expect("once the floor's source is cleared, the floor is a way, whatever the basin holds");
}

/// **Rising water as a way up** (spec-0148 §5.1, the nav model's own
/// reading of the water a forced write lays): two ledges five blocks above
/// the floor of a walled shaft, too far apart to jump between, and the
/// shaft filled with water to the ledges' feet at step 2. Before the fill a
/// body that drops into the shaft cannot climb out to the far ledge; after
/// it the party swims across the surface and climbs out. The filled cells
/// are the write's own and swum, and the walls leave the water nowhere to
/// spread, so no frame walls them.
#[test]
fn water_the_story_raises_carries_the_party_up_to_a_ledge() {
    let mut cells = Vec::new();
    for x in -1..=11 {
        for z in -1..=3 {
            cells.push(([x, 64, z], "minecraft:stone"));
            let wall = x == -1 || x == 11 || z == -1 || z == 3;
            let ledge = x <= 1 || x >= 8;
            if wall || ledge {
                for y in 65..=69 {
                    cells.push(([x, y, z], "minecraft:stone"));
                }
            }
            if wall {
                for y in 70..=72 {
                    cells.push(([x, y, z], "minecraft:stone"));
                }
            }
        }
    }
    let b = blocks(&cells);
    let w = world(&b);
    let shaft = ([2, 65, 0], [7, 69, 2]);
    let writes = vec![Write {
        region: shaft,
        block: "minecraft:water".to_string(),
        label: "a test fill of the shaft".to_string(),
    }];
    let dated: std::collections::BTreeMap<_, _> =
        [((shaft, "minecraft:water".to_string()), 2usize)].into();
    let closure = crate::compiler::mayhold::close_dated(&b, &writes, &[], &dated);
    let ev = events(
        &closure,
        vec![RegionEvent::forced(shaft, RegionWrite::Flood, 2).laying("minecraft:water")],
    );
    assert!(
        ev.frames.is_empty(),
        "the walled shaft leaves the water nowhere to flow: {:?}",
        ev.frames
    );
    let (near, far) = ([0, 70, 1], [10, 70, 1]);
    route_visited(&w, &[at_step(near, 1), at_step(far, 2)], &ev, &linear)
        .expect_err("before the water rises, the far ledge is out of reach");
    route_visited(&w, &[at_step(near, 2), at_step(far, 3)], &ev, &linear)
        .expect("once the water rises, the party swims across to the far ledge");
}

/// **Two writes of one step stand in the order their timeline fires them**
/// (`plan::Turn`): a story raises water in a walled shaft and, eight ticks on
/// in the same `sequence`, lays a hull of planks across it. The planks hold
/// the cells they were laid in, so no body swims through them and the far
/// ledge stays out of reach. The perturbation is the order alone: with the
/// water laid eight ticks after the planks, it stands where they stood and the
/// party swims across.
#[test]
fn a_hull_laid_over_the_water_of_its_own_step_is_not_swum_through() {
    use crate::compiler::plan::Turn;
    let mut cells = Vec::new();
    for x in -1..=11 {
        for z in -1..=3 {
            cells.push(([x, 64, z], "minecraft:stone"));
            let wall = x == -1 || x == 11 || z == -1 || z == 3;
            if wall || x <= 1 || x >= 8 {
                for y in 65..=69 {
                    cells.push(([x, y, z], "minecraft:stone"));
                }
            }
            if wall || x == 4 || x == 5 {
                for y in 70..=74 {
                    cells.push(([x, y, z], "minecraft:stone"));
                }
            }
        }
    }
    let b = blocks(&cells);
    let w = world(&b);
    let shaft = ([2, 65, 0], [7, 69, 2]);
    let hull = ([4, 65, 0], [5, 69, 2]);
    let seq = |step: usize| Turn::in_sequence("quests", "/a/sequence", (step, 8 * step as u32), 0);
    let at = |water: usize, planks: usize| {
        let closure = crate::compiler::mayhold::close_dated(&b, &[], &[], &Default::default());
        events(
            &closure,
            vec![
                RegionEvent::forced(shaft, RegionWrite::Flood, 2)
                    .laying("minecraft:water")
                    .at_turn(&seq(water)),
                RegionEvent::forced(hull, RegionWrite::Fill, 2)
                    .laying("minecraft:spruce_planks")
                    .at_turn(&seq(planks)),
            ],
        )
    };
    let legs = [at_step([0, 70, 1], 2), at_step([10, 70, 1], 3)];
    route_visited(&w, &legs, &at(0, 1), &linear)
        .expect_err("the planks laid after the water stop a swimmer");
    route_visited(&w, &legs, &at(1, 0), &linear)
        .expect("water laid after the planks stands where they stood");
}
