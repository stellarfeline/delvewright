//! `DW1047` row by row (spec-0146 §5), each arm perturbed toward the vacuous
//! shape (acceptance criterion 4), the tests the sensor-reach rule and the shut-gate rule
//! carried before they were this rule, and the emitted-lines model.

use super::*;
use crate::compiler::blockstate::BlockState;

const LEVER: &str = "minecraft:lever[face=wall,facing=east,powered=false]";
const FLOOR_LEVER: &str = "minecraft:lever[face=floor,facing=north,powered=false]";
const OAK_DOOR: &str =
    "minecraft:oak_door[facing=north,half=lower,hinge=left,open=false,powered=false]";
const IRON_DOOR: &str =
    "minecraft:iron_door[facing=north,half=lower,hinge=left,open=false,powered=false]";
const DUST_REST: &str = "minecraft:redstone_wire";
const DUST_LIT: &str =
    "minecraft:redstone_wire[east=side,north=none,power=15,south=none,west=side]";
const DISPENSER: &str = "minecraft:dispenser[facing=east,triggered=false]";
const PLATE: &str = "minecraft:stone_pressure_plate[powered=false]";

fn map(cells: &[([i32; 3], &str)]) -> BlockMap {
    cells
        .iter()
        .map(|(c, s)| (*c, BlockState::new(s)))
        .collect()
}

/// A stone floor at y = 0 over x, z in -4..=8, with `extra` laid over it.
fn on_floor(extra: &[([i32; 3], &str)]) -> BlockMap {
    let mut cells: Vec<([i32; 3], &str)> = Vec::new();
    for x in -4..=8 {
        for z in -4..=8 {
            cells.push(([x, 0, z], "minecraft:stone"));
        }
    }
    cells.extend_from_slice(extra);
    map(&cells)
}

fn verdict(blocks: &BlockMap) -> (SignalBinding, Option<Failure>) {
    prove(blocks, &[])
}

fn refused(blocks: &BlockMap) -> Failure {
    let (b, f) = verdict(blocks);
    let f = f.unwrap_or_else(|| panic!("refused, but stood: {}", b.line()));
    assert_eq!(f.code.id(), "DW1047");
    f
}

fn stands(blocks: &BlockMap) -> SignalBinding {
    let (b, f) = verdict(blocks);
    assert!(f.is_none(), "stood, but refused: {f:?}");
    assert!(b.pairs.is_empty());
    b
}

// ---------------------------------------------------------------------------
// §5, row by row
// ---------------------------------------------------------------------------

/// A lever on a wall, a door three cells away: stands. The trigger on the
/// lever and the effect that opens the door are commands, which the rule does
/// not read.
#[test]
fn a_lever_three_cells_from_a_door_stands() {
    let b = stands(&on_floor(&[
        ([-1, 1, 0], "minecraft:stone"),
        ([0, 1, 0], LEVER),
        ([3, 1, 0], OAK_DOOR),
    ]));
    assert_eq!((b.readers, b.judged, b.entries, b.sources), (1, 1, 1, 1));
    assert_eq!(b.nearest, Some(3));
    assert_eq!(b.source_rows[0].class, SourceClass::Entry);
    assert_eq!(b.source_rows[0].set_by, vec!["use", "burst"]);
}

/// A lever on the wall beside a door is refused, naming both cells and the
/// way; so is a lever on the far side of the block beside the door, through
/// that block.
#[test]
fn a_lever_beside_a_door_or_beyond_the_block_beside_it_is_refused() {
    let f = refused(&on_floor(&[([1, 1, 0], LEVER), ([2, 1, 0], OAK_DOOR)]));
    assert!(f.message.contains("[1, 1, 0]"), "{}", f.message);
    assert!(f.message.contains("[2, 1, 0]"), "{}", f.message);
    assert!(f.message.contains("six face neighbours"), "{}", f.message);
    assert!(
        f.message.contains("a player's input sets (use, burst)"),
        "{}",
        f.message
    );
    assert!(
        f.message.contains("a trigger on the entry"),
        "{}",
        f.message
    );

    let f = refused(&on_floor(&[
        ([0, 1, 0], OAK_DOOR),
        ([1, 1, 0], "minecraft:stone"),
        ([2, 1, 0], LEVER),
    ]));
    assert!(f.message.contains("[2, 1, 0]"), "{}", f.message);
    assert!(f.message.contains("[0, 1, 0]"), "{}", f.message);
    assert!(
        f.message.contains("beside [1, 1, 0]") && f.message.contains("minecraft:stone"),
        "{}",
        f.message
    );
}

/// A pressure plate on the floor in front of a wooden door.
#[test]
fn a_plate_in_front_of_a_door_is_refused() {
    let f = refused(&on_floor(&[([0, 1, 0], PLATE), ([0, 1, 1], OAK_DOOR)]));
    assert!(f.message.contains("(touch)"), "{}", f.message);
}

/// A plate on a fence post as a table, a trapdoor beside the plate: a body on
/// the table would flip the trapdoor.
#[test]
fn a_plate_on_a_fence_beside_a_trapdoor_is_refused() {
    refused(&on_floor(&[
        ([0, 1, 0], "minecraft:oak_fence"),
        ([0, 2, 0], PLATE),
        (
            [1, 2, 0],
            "minecraft:oak_trapdoor[facing=north,half=top,open=false]",
        ),
    ]));
}

/// A redstone torch on a wall with no reader in reach is a light. The torch
/// is itself a reader (it reads the block it hangs on), and no origin stands
/// in its reach.
#[test]
fn a_redstone_torch_with_no_reader_in_reach_stands() {
    let b = stands(&on_floor(&[
        ([-1, 1, 0], "minecraft:stone"),
        (
            [0, 1, 0],
            "minecraft:redstone_wall_torch[facing=east,lit=true]",
        ),
    ]));
    assert_eq!((b.origins, b.entries, b.readers), (1, 0, 1));
    assert_eq!(b.nearest, None, "the torch's only reader is itself");
}

fn dust_line(extra: &[([i32; 3], &str)]) -> BlockMap {
    let mut cells = vec![
        ([0, 1, 0], DUST_REST),
        ([1, 1, 0], DUST_REST),
        ([2, 1, 0], DUST_REST),
        ([1, 1, 1], OAK_DOOR),
    ];
    cells.extend_from_slice(extra);
    on_floor(&cells)
}

/// A line of dust at rest across a floor, a door beside it: no origin
/// reaches the dust, and dust at rest is no origin.
#[test]
fn a_line_of_dust_at_rest_beside_a_door_stands() {
    let b = stands(&dust_line(&[]));
    assert_eq!((b.relays_at_rest, b.origins, b.entries), (3, 0, 0));
    assert_eq!(b.readers, 4, "three dust cells and the door");
}

/// The same line with a lever, a torch or a redstone block beside any cell of
/// it: the origin reaches a reader, the dust.
#[test]
fn the_dust_line_with_an_origin_beside_it_is_refused() {
    for origin in [
        FLOOR_LEVER,
        "minecraft:redstone_torch[lit=true]",
        "minecraft:redstone_block",
    ] {
        let f = refused(&dust_line(&[([3, 1, 0], origin)]));
        assert!(f.message.contains("[2, 1, 0]"), "{origin}: {}", f.message);
    }
}

/// Dust laid with `power=15` beside dust at rest, or diagonally above it.
#[test]
fn lit_dust_beside_or_diagonally_above_dust_is_refused() {
    refused(&map(&[([0, 1, 0], DUST_LIT), ([1, 1, 0], DUST_REST)]));
    let f = refused(&map(&[([0, 2, 0], DUST_LIT), ([1, 1, 0], DUST_REST)]));
    assert!(f.message.contains("one step up or down"), "{}", f.message);
    assert_eq!(
        verdict(&map(&[([0, 2, 0], DUST_LIT), ([1, 1, 0], DUST_REST)]))
            .0
            .pairs[0]
            .via,
        Via::Diagonal
    );
}

/// A dispenser in a wall and a plate on the floor, where neither the
/// dispenser nor the cell above it is a neighbour of the plate or of a
/// conductor beside it.
#[test]
fn a_dispenser_out_of_a_plates_reach_stands() {
    let b = stands(&on_floor(&[
        ([4, 1, 0], DISPENSER),
        ([5, 1, 0], "minecraft:stone"),
        ([5, 2, 0], "minecraft:stone"),
        ([4, 2, 0], "minecraft:stone"),
        ([0, 1, 0], PLATE),
    ]));
    assert_eq!(b.reading_above, 1);
    assert_eq!(b.entries, 1);
}

/// A lever on the block above a dispenser: reached only through the cell
/// above, which is glass and conducts nothing.
fn lever_over_dispenser() -> BlockMap {
    map(&[
        ([0, 1, 0], DISPENSER),
        ([0, 2, 0], "minecraft:glass"),
        ([0, 3, 0], FLOOR_LEVER),
    ])
}

#[test]
fn a_lever_over_a_dispenser_is_refused_through_the_cell_above() {
    let f = refused(&lever_over_dispenser());
    assert!(
        f.message.contains("reads the cell above it, [0, 2, 0]"),
        "{}",
        f.message
    );
    assert!(matches!(
        verdict(&lever_over_dispenser()).0.pairs[0].via,
        Via::Above([0, 2, 0], None)
    ));
}

/// A piston, a TNT block, a redstone lamp, a note block, with no origin in
/// reach: each stands, and never acts.
#[test]
fn readers_with_no_origin_in_reach_stand() {
    let b = stands(&on_floor(&[
        ([0, 1, 0], "minecraft:piston[extended=false,facing=up]"),
        ([2, 1, 0], "minecraft:tnt"),
        ([4, 1, 0], "minecraft:redstone_lamp[lit=false]"),
        ([6, 1, 0], "minecraft:note_block"),
    ]));
    assert_eq!(
        (b.readers, b.judged, b.reading_above, b.sources),
        (4, 4, 1, 0)
    );
    assert!(
        b.line().ends_with("no origin to measure against"),
        "{}",
        b.line()
    );
}

/// A comparator beside a chest, no reader in the comparator's reach (§12).
#[test]
fn a_comparator_beside_a_chest_stands() {
    let b = stands(&on_floor(&[
        (
            [0, 1, 0],
            "minecraft:chest[facing=north,type=single,waterlogged=false]",
        ),
        (
            [1, 1, 0],
            "minecraft:comparator[facing=west,mode=compare,powered=false]",
        ),
    ]));
    // A comparator is an origin in every state, and a player's use sets its
    // mode, so it is classed an entry.
    assert_eq!((b.entries, b.origins), (1, 0));
    for powered in ["false", "true"] {
        assert!(redstone_origin(&format!(
            "minecraft:comparator[facing=west,mode=compare,powered={powered}]"
        )));
    }
}

/// A trapped chest sunk in a floor beside a shut seam's hatch, as the gate
/// rule refused it.
#[test]
fn a_trapped_chest_beside_a_hatch_is_refused() {
    let hatch = delvewright_dsl::siteplan::SEAM_HATCH;
    refused(&on_floor(&[
        ([4, 0, 4], hatch),
        (
            [5, 0, 4],
            "minecraft:trapped_chest[facing=north,type=single,waterlogged=false]",
        ),
    ]));
}

// ---------------------------------------------------------------------------
// Acceptance criterion 4: each arm perturbed toward the vacuous shape
// ---------------------------------------------------------------------------

fn passes_with(facts: Facts, blocks: &BlockMap) -> bool {
    prove_with(facts, blocks, &[]).1.is_none()
}

#[test]
fn with_reads_above_forced_false_a_lever_over_a_dispenser_passes() {
    assert!(!passes_with(PINNED, &lever_over_dispenser()));
    let forced = Facts {
        reads_above: |_| false,
        ..PINNED
    };
    assert!(passes_with(forced, &lever_over_dispenser()));
}

#[test]
fn with_every_relay_forced_to_rest_lit_dust_beside_dust_passes() {
    let lit_beside = map(&[([0, 1, 0], DUST_LIT), ([1, 1, 0], DUST_REST)]);
    assert!(!passes_with(PINNED, &lit_beside));
    let forced = Facts {
        origin: |n| redstone_origin(n) && redstone_row(n).is_none_or(|r| r.relay.is_none()),
        ..PINNED
    };
    assert!(passes_with(forced, &lit_beside));
}

#[test]
fn with_every_relay_forced_an_origin_dust_at_rest_beside_dust_reds() {
    let rest_beside = map(&[([0, 1, 0], DUST_REST), ([1, 1, 0], DUST_REST)]);
    assert!(passes_with(PINNED, &rest_beside));
    let forced = Facts {
        origin: redstone_source,
        ..PINNED
    };
    assert!(!passes_with(forced, &rest_beside));
}

#[test]
fn with_the_diagonal_arm_removed_lit_dust_diagonally_above_dust_passes() {
    let diagonal = map(&[([0, 2, 0], DUST_LIT), ([1, 1, 0], DUST_REST)]);
    assert!(!passes_with(PINNED, &diagonal));
    let forced = Facts {
        diagonal: false,
        ..PINNED
    };
    assert!(passes_with(forced, &diagonal));
}

// ---------------------------------------------------------------------------
// The two arms of the retired sensor-reach rule, now this rule's
// ---------------------------------------------------------------------------

/// A sensor's reach — its neighbours, extended through a conducting cell
/// above — is this rule's for an origin that is a sculk sensor.
#[test]
fn a_sensor_reaches_its_neighbours_and_through_a_conductor_above() {
    let s = [0, 1, 0];
    refused(&map(&[
        (s, "minecraft:sculk_sensor"),
        ([1, 1, 0], IRON_DOOR),
    ]));
    refused(&map(&[
        (s, "minecraft:sculk_sensor"),
        ([0, 2, 0], "minecraft:stone"),
        ([1, 2, 0], IRON_DOOR),
    ]));
    // Glass above does not conduct: the same door is out of reach.
    let b = stands(&map(&[
        (s, "minecraft:sculk_sensor"),
        ([0, 2, 0], "minecraft:glass"),
        ([1, 2, 0], IRON_DOOR),
    ]));
    assert_eq!((b.origins, b.readers), (1, 1));
}

/// A calibrated sensor with a lever on its input side: the lever is an
/// origin in a face neighbour of a reader. Air behind it stands.
#[test]
fn a_calibrated_sensor_with_a_lever_behind_it_is_refused() {
    let cal = "minecraft:calibrated_sculk_sensor[facing=north,power=0,sculk_sensor_phase=inactive,waterlogged=false]";
    refused(&map(&[([0, 1, 0], cal), ([0, 1, 1], FLOOR_LEVER)]));
    stands(&map(&[([0, 1, 0], cal)]));
}

/// **The loosening spec-0146 §12 declares, in those words**: a lone
/// conductor in a calibrated sensor's input cell is no longer refused.
/// Nothing can strongly power it, because any origin beside it reaches the
/// sensor through it.
#[test]
fn a_lone_conductor_in_a_calibrated_sensors_input_cell_is_no_longer_refused() {
    let cal = "minecraft:calibrated_sculk_sensor[facing=north,power=0,sculk_sensor_phase=inactive,waterlogged=false]";
    stands(&map(&[([0, 1, 0], cal), ([0, 1, 1], "minecraft:stone")]));
    let f = refused(&map(&[
        ([0, 1, 0], cal),
        ([0, 1, 1], "minecraft:stone"),
        ([0, 1, 2], "minecraft:redstone_block"),
    ]));
    assert!(f.message.contains("beside [0, 1, 1]"), "{}", f.message);
}

/// A runtime write that lays a reader beside a sensor is the same pair later:
/// the write is named.
#[test]
fn a_runtime_write_beside_a_sensor_is_judged() {
    let blocks = map(&[([0, 1, 0], "minecraft:sculk_sensor")]);
    let w = Write {
        region: ([1, 1, 0], [1, 1, 0]),
        block: IRON_DOOR.to_string(),
        label: "`fill-region` at `/content/quests/0/on_complete/0`".to_string(),
    };
    let (b, f) = prove(&blocks, std::slice::from_ref(&w));
    let f = f.expect("refused");
    assert!(f.message.contains("fill-region"), "{}", f.message);
    assert_eq!(b.readers_written, 1);
}

// ---------------------------------------------------------------------------
// The shut-gate rule, now this rule's
// ---------------------------------------------------------------------------

const HATCH: &str = delvewright_dsl::siteplan::SEAM_HATCH;

/// A stone floor at y = 10 over x, z in 0..=8, with a hatch at [4, 10, 4].
fn floor_with_hatch() -> BlockMap {
    let mut m = BlockMap::new();
    for x in 0..=8 {
        for z in 0..=8 {
            m.insert([x, 10, z], BlockState::new("minecraft:stone"));
        }
    }
    m.insert([4, 10, 4], BlockState::new(HATCH));
    m
}

#[test]
fn a_lever_beside_a_hatch_is_refused_and_moved_away_passes() {
    let mut m = floor_with_hatch();
    m.insert([5, 11, 4], BlockState::new(FLOOR_LEVER));
    let (b, f) = prove(&m, &[]);
    let f = f.expect("a lever beside a hatch is refused");
    assert!(f.message.contains("[4, 10, 4]"), "{}", f.message);
    assert!(f.message.contains("[5, 11, 4]"), "{}", f.message);
    assert_eq!((b.readers, b.sources, b.nearest), (1, 1, Some(2)));
    m.remove(&[5, 11, 4]);
    m.insert([7, 11, 4], BlockState::new(FLOOR_LEVER));
    let (b, f) = prove(&m, &[]);
    assert!(f.is_none(), "{f:?}");
    assert_eq!(b.nearest, Some(4));
}

#[test]
fn a_source_beside_a_non_conductor_does_not_reach() {
    let mut m = floor_with_hatch();
    m.insert([5, 10, 4], BlockState::new("minecraft:glass"));
    m.insert([5, 11, 4], BlockState::new(FLOOR_LEVER));
    assert!(prove(&m, &[]).1.is_none());
}

#[test]
fn a_source_a_runtime_write_lays_is_judged() {
    let m = floor_with_hatch();
    let w = Write {
        region: ([4, 11, 5], [4, 11, 5]),
        block: "minecraft:redstone_torch[lit=true]".into(),
        label: "`set-block` at `quests[0]`".into(),
    };
    let (b, f) = prove(&m, std::slice::from_ref(&w));
    assert!(f.expect("refused").message.contains("laid by `set-block`"));
    assert_eq!(b.origins_written, 1);
    assert_eq!(b.readers_written, 1, "the torch is a reader too");
}

/// Bars read no signal: a lever beside them stands.
#[test]
fn bars_read_no_signal() {
    let mut m = floor_with_hatch();
    m.insert(
        [4, 10, 4],
        BlockState::new(delvewright_dsl::siteplan::SEAM_BAR),
    );
    m.insert([5, 11, 4], BlockState::new(FLOOR_LEVER));
    let b = stands(&m);
    assert_eq!(b.readers, 0);
}

/// **A lever a piece carries is an origin this rule judges.** The admission
/// audit admits every block of the pin outside the code-injection forbid
/// list, so a prefab may lay a lever by hand; laid beside a reader, that lever
/// is judged here.
#[test]
fn a_lever_a_piece_carries_is_an_origin_dw1047_judges() {
    assert!(!crate::admit::audit::hard_forbidden_block(FLOOR_LEVER));
    let mut m = floor_with_hatch();
    m.insert([5, 11, 4], BlockState::new(FLOOR_LEVER));
    assert_eq!(prove(&m, &[]).1.expect("refused").code.id(), "DW1047");
}

// ---------------------------------------------------------------------------
// The binding and the doors
// ---------------------------------------------------------------------------

#[test]
fn the_binding_line_states_every_count() {
    let b = stands(&dust_line(&[([-3, 1, 0], FLOOR_LEVER)]));
    assert_eq!(
        b.line(),
        "DW1047 binding: 4 cell(s) that may hold a reader judged of 4 (0 reading above, 0 in a \
         shut gate, 0 laid by a write); 4 cell(s) that may hold a source examined — 1 a \
         player's input sets, 3 relay(s) at rest and not origins, 0 other origin(s) (0 laid by \
         a write); 0 pair(s) in reach, the nearest origin 3 block(s) from a reader"
    );
    let j = b.to_json();
    assert_eq!(j["readers_judged"], 4);
    assert_eq!(j["source_cells"].as_array().unwrap().len(), 4);
    assert_eq!(j["source_cells"][0]["class"], "entry");
}

#[test]
fn an_empty_world_passes_with_its_zeroes_stated() {
    let b = stands(&BlockMap::new());
    assert!(
        b.line().starts_with("DW1047 binding: 0 cell(s)"),
        "{}",
        b.line()
    );
    assert!(b.line().ends_with("no origin to measure against"));
}

/// A door judges the piece's own blocks: a lever beside a door in a grid is
/// refused, and moved away it stands.
#[test]
fn at_door_judges_a_piece_grid() {
    use crate::grammar::block::BlockState as Gb;
    use crate::grammar::geom::Box3;
    use crate::grammar::model::VoxelModel;
    let parse = |s: &str| -> Gb { s.parse().expect("a state") };
    let mut m = VoxelModel::new(Box3::at_origin([6, 3, 3]));
    m.set([0, 0, 1], &parse("minecraft:stone")).unwrap();
    m.set([1, 1, 1], &parse(FLOOR_LEVER)).unwrap();
    m.set([2, 1, 1], &parse(OAK_DOOR)).unwrap();
    let (b, f) = at_door(&m);
    assert_eq!(f.expect("refused").code.id(), "DW1047");
    assert_eq!((b.readers, b.entries), (1, 1));
    let mut m = VoxelModel::new(Box3::at_origin([6, 3, 3]));
    m.set([0, 1, 1], &parse(FLOOR_LEVER)).unwrap();
    m.set([5, 1, 1], &parse(OAK_DOOR)).unwrap();
    assert!(at_door(&m).1.is_none());
}

// ---------------------------------------------------------------------------
// The model covers what the emitter lays (acceptance criterion 7)
// ---------------------------------------------------------------------------

fn tree_of(lines: &str) -> crate::compiler::emit::BuildOutput {
    let mut out = crate::compiler::emit::BuildOutput::new();
    out.insert(
        "datapack/data/x/function/setup.mcfunction".to_string(),
        lines.as_bytes().to_vec(),
    );
    out
}

#[test]
fn a_lever_planted_in_an_emitted_function_with_no_write_behind_it_reds() {
    let tree = crate::compiler::commands::CommandTree::pinned();
    let blocks = map(&[([1, 2, 3], "minecraft:stone")]);
    let lines = format!(
        "say hello\nsetblock 1 2 3 {FLOOR_LEVER}\nfill 0 0 0 1 1 1 minecraft:air\ndata merge block 1 2 3 {{}}\nsetblock ~ ~ ~ minecraft:stone\n"
    );
    let out = tree_of(&lines);
    let cov = emitted_coverage(&out, tree, &blocks, &[]);
    assert_eq!((cov.lines, cov.space_lines), (5, 4), "{}", cov.line());
    assert_eq!(cov.uncovered.len(), 1, "{}", cov.line());
    assert_eq!(cov.uncovered[0].2, [1, 2, 3]);
    assert_eq!(cov.excluded.get(INERT), Some(&1));
    assert_eq!(cov.excluded.get(NO_BLOCK), Some(&1));
    assert_eq!(cov.excluded.get(NOT_LITERAL), Some(&1));
    // With the write the model reads behind it, the line is covered.
    let w = Write {
        region: ([1, 2, 3], [1, 2, 3]),
        block: FLOOR_LEVER.to_string(),
        label: "a prop".to_string(),
    };
    let cov = emitted_coverage(&out, tree, &blocks, std::slice::from_ref(&w));
    assert!(cov.uncovered.is_empty(), "{}", cov.line());
    assert_eq!(cov.covered, 1);
}

/// **The model covers what ships, authored lines apart** (spec-0148 §4.2,
/// acceptance criterion 7): a lever an authored function lays with no write
/// behind it is uncovered and counted as authored; with the write the
/// account reads behind it, it is covered and counted as authored.
#[test]
fn a_lever_planted_in_an_authored_function_with_no_write_behind_it_reds() {
    let tree = crate::compiler::commands::CommandTree::pinned();
    let blocks = map(&[([1, 2, 3], "minecraft:stone")]);
    let mut out = tree_of("fill 0 0 0 1 1 1 minecraft:air\n");
    let at = "datapack/data/x/function/open.mcfunction";
    out.insert(
        at.to_string(),
        format!("setblock 1 2 3 {FLOOR_LEVER}\n").into_bytes(),
    );
    out.insert(
        crate::compiler::authored::content::LEDGER.to_string(),
        serde_json::to_vec(&serde_json::json!({
            "rows": [{ "ships_at": at, "file": "content/function/open.mcfunction" }]
        }))
        .unwrap(),
    );
    let cov = emitted_coverage(&out, tree, &blocks, &[]);
    eprintln!("{}", cov.line());
    assert_eq!((cov.space_lines, cov.authored_space_lines), (2, 1));
    assert_eq!(cov.uncovered.len(), 1, "{}", cov.line());
    assert_eq!(cov.uncovered[0].0, at);
    assert_eq!(cov.authored_covered, 0);
    let w = Write {
        region: ([1, 2, 3], [1, 2, 3]),
        block: FLOOR_LEVER.to_string(),
        label: "the content line".to_string(),
    };
    let cov = emitted_coverage(&out, tree, &blocks, std::slice::from_ref(&w));
    assert!(cov.uncovered.is_empty(), "{}", cov.line());
    assert_eq!((cov.covered, cov.authored_covered), (1, 1));
}
