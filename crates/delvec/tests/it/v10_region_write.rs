//! DSL v0.10 region writes (spec-0031): `fill-region` / `clear-region` — what the
//! compiler emits, what the completability proof concludes, and the proof that
//! `open-gate` / `close-gate` are now the same operation with the box and the
//! block read off a prefab anchor.
//!
//! The `hello-room` prefab is the fixture because its geometry is a corridor with
//! exactly one doorway (`anchor/door`, gate region `[4,1,6]..[5,3,6]`), which makes
//! "the only route runs through this box" a two-line declaration.

use crate::common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildOutput};
use delvec::compiler::plan::{Plan, RegionWrite};
use delvec::compiler::registry::PrefabRegistry;
use delvewright_dsl::{Campaign, DSL_VERSION, RawCampaign, parse_campaign};

fn hw(name: &str) -> String {
    std::fs::read_to_string(common::hello_world_dir().join(name)).unwrap()
}

/// A private copy of the prefab library with one extra `hello-room` point anchor.
fn prefabs_with_anchor(name: &str, anchor: &str, pos: [i32; 3]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    common::copy_dir_all(&common::prefabs_dir(), &dir);
    let path = dir.join("hello-room.json");
    let mut meta: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    meta["anchors"][anchor] = serde_json::json!({ "pos": pos });
    std::fs::write(&path, serde_json::to_string_pretty(&meta).unwrap()).unwrap();
    dir
}

/// A private copy of the prefab library with a `anchor/shelf` point anchor high in
/// a corner — a box no route touches, so an emission case can write a region
/// without also testing reachability.
fn prefabs_with_shelf(name: &str) -> PathBuf {
    prefabs_with_anchor(name, "anchor/shelf", [1, 4, 1])
}

/// A private copy of the prefab library with `anchor/doorstep` on the **floor cell
/// under the doorway** (local `[4,0,6]` → world `[4,64,6]`).
///
/// `hello-room`'s floor is a single slab at y=64 over open void, and its one
/// doorway is `x ∈ {4,5}, z = 6`, so `[4,64,6]` / `[5,64,6]` are the entire footing
/// of the only route between the two halves of the room. A region write over them
/// decides whether the delve is completable at all — which is what makes it the
/// honest fixture for "what does this write leave behind".
fn prefabs_with_doorstep(name: &str) -> PathBuf {
    prefabs_with_anchor(name, "anchor/doorstep", [4, 0, 6])
}

/// A hello-world `quests` doc at 0.10.0 whose `obj/talk` bundle carries `effects`
/// (a raw JSON array body) after the open-gate.
fn quests_doc(effects: &str) -> String {
    format!(
        r#"{{
  "dsl_version": "{DSL_VERSION}",
  "campaign_id": "hello-world",
  "stage": "quests",
  "content": {{
    "quests": [
      {{
        "id": "quest/open-the-door",
        "trigger": {{ "type": "campaign-start" }},
        "objectives": [
          {{ "type": "talk-to", "id": "obj/talk", "npc": "npc/keeper" }},
          {{ "type": "reach-anchor", "id": "obj/exit", "anchor": "anchor/exit",
             "radius": 2, "after": ["obj/talk"] }}
        ],
        "on_objective_complete": {{
          "obj/talk": [ {{ "type": "open-gate", "anchor": "anchor/door" }}{effects} ]
        }},
        "on_complete": [ {{ "type": "campaign-complete" }} ]
      }}
    ]
  }}
}}"#
    )
}

fn parse_hw(quests: &str) -> Campaign {
    let raw = RawCampaign {
        world: hw("world.json"),
        npcs: hw("npcs.json"),
        classes: hw("classes.json"),
        quest_plan: hw("quest-plan.json"),
        quests: quests.to_string(),
        dialogue: hw("dialogue.json"),
        world_edits: None,
        geometry_brief: None,
        layout_graph: None,
        site_plan: None,
        detail_plan: None,
        design: None,
    };
    parse_campaign(&raw).expect("campaign parses")
}

fn try_build(c: &Campaign, prefab_dir: &Path) -> Result<BuildOutput, emit::BuildFailure> {
    let prefabs = PrefabRegistry::load_dir(prefab_dir).unwrap();
    let plan = Plan::build(c, &prefabs).expect("plan builds");
    let mut structures: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for area in &plan.areas {
        for piece in &area.pieces {
            for t in &piece.templates {
                let bytes = std::fs::read(prefab_dir.join(&t.structure_file)).unwrap();
                structures.insert(t.structure_file.clone(), bytes);
            }
        }
    }
    emit::build(
        &plan,
        &BTreeMap::new(),
        &structures,
        &CommandTree::v1_21_11(),
        &prefabs,
        None,
        &BTreeMap::new(),
    )
}

fn all_functions(out: &BuildOutput) -> String {
    let mut s = String::new();
    for (path, bytes) in out {
        if path.starts_with("datapack/") && path.ends_with(".mcfunction") {
            s.push_str(std::str::from_utf8(bytes).unwrap());
            s.push('\n');
        }
    }
    s
}

// --- emission ---------------------------------------------------------------

/// A `fill-region` lowers to one `fill` over the resolved box with the authored
/// block, and a `clear-region` to the same `fill` with air — and, unlike
/// `open-gate`, **no `replace` filter**: an author's clear empties the box, it does
/// not scrub one block id out of it.
#[test]
fn region_writes_emit_one_fill_over_the_resolved_box() {
    let dir = prefabs_with_shelf("dw-region-write-emit");
    // anchor/shelf is [1,4,1]; extent [1,0,1] → [0,4,0]..[2,4,2].
    let c = parse_hw(&quests_doc(
        r#", { "type": "fill-region",
              "region": { "anchor": "anchor/shelf", "extent": [1, 0, 1] },
              "block": "minecraft:oak_planks" },
           { "type": "clear-region",
              "region": { "anchor": "anchor/shelf", "extent": [1, 0, 1] } }"#,
    ));
    let out = try_build(&c, &dir).expect("a region write off the route builds");
    let all = all_functions(&out);
    assert!(
        all.contains("fill 0 68 0 2 68 2 minecraft:oak_planks\n"),
        "fill-region must emit one fill over the resolved box:\n{all}"
    );
    assert!(
        all.contains("fill 0 68 0 2 68 2 minecraft:air\n"),
        "clear-region must emit the same fill with air:\n{all}"
    );
    assert!(
        !all.contains("fill 0 68 0 2 68 2 minecraft:air replace"),
        "an authored clear carries no `replace` filter — that is the gate's:\n{all}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// The gate verbs are the same operation with the box and the block read off the
/// prefab anchor: `close-gate` fills `anchor/door`'s region with its declared
/// `minecraft:iron_bars`, `open-gate` clears it `replace`-filtered to that block.
///
/// Byte-for-byte the commands they emitted before the capability moved — this is
/// the regression that keeps "a campaign written today compiles and emits
/// identically tomorrow" a test rather than a promise.
#[test]
fn the_gate_verbs_emit_exactly_what_they_always_did() {
    // The seal fires on `on_complete`, after the exit is reached: sealing it
    // earlier walls the only route, which is `DW0311` and a different test.
    let c = parse_hw(
        &quests_doc("")
            .replace(
                r#"[ { "type": "campaign-complete" } ]"#,
                r#"[ { "type": "close-gate", "anchor": "anchor/door" },
             { "type": "campaign-complete" } ]"#,
            )
            .replacen(
                r#""content": {"#,
                &format!(
                    r#""content": {{ "triggers": [ {} ],"#,
                    common::door_answer("Sealed.")
                ),
                1,
            ),
    );
    let out = try_build(&c, &common::prefabs_dir()).expect("the gate campaign builds");
    let all = all_functions(&out);
    assert!(
        all.contains("fill 4 65 6 5 67 6 minecraft:air replace minecraft:iron_bars\n"),
        "open-gate: a `replace`-filtered clear of the gate anchor's box:\n{all}"
    );
    assert!(
        all.contains("fill 4 65 6 5 67 6 minecraft:iron_bars\n"),
        "close-gate: an unfiltered fill with the anchor's declared block:\n{all}"
    );
}

// --- the completability model ----------------------------------------------

/// Every verb that writes a region arrives at the one model, with the right
/// reading of what it leaves behind: a fill is solid, an author's clear empties the
/// box, and an `open-gate` is neither — it removes only the gate's own block, which
/// the assembled world already holds absent.
#[test]
fn every_region_write_reaches_the_one_model() {
    let dir = prefabs_with_shelf("dw-region-write-model");
    let c = parse_hw(&quests_doc(
        r#", { "type": "fill-region",
              "region": { "anchor": "anchor/shelf", "extent": [0, 0, 0] },
              "block": "minecraft:oak_planks" },
           { "type": "clear-region",
              "region": { "anchor": "anchor/shelf", "extent": [1, 0, 1] } },
           { "type": "close-gate", "anchor": "anchor/door" }"#,
    ));
    let prefabs = PrefabRegistry::load_dir(&dir).unwrap();
    let plan = Plan::build(&c, &prefabs).expect("plan builds");
    let writes: Vec<RegionWrite> = plan.region_events.iter().map(|e| e.write).collect();
    assert_eq!(
        writes.iter().filter(|w| **w == RegionWrite::Unseal).count(),
        1,
        "the open-gate is collected as an Unseal: {writes:?}"
    );
    assert_eq!(
        writes.iter().filter(|w| **w == RegionWrite::Fill).count(),
        2,
        "the fill-region and the close-gate are both Fills: {writes:?}"
    );
    assert_eq!(
        writes.iter().filter(|w| **w == RegionWrite::Clear).count(),
        1,
        "the clear-region is a Clear: {writes:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// --- what the write LEAVES: a fluid is not a floor --------------------------

/// The classification, at the model's front door: a region write's conclusion is
/// read off the **block**, not off the verb or the box.
///
/// Water, flowing water and lava are `Flood` in whatever spelling they arrive,
/// **including without a namespace** — `fill-region` takes a hand-written string, a
/// bare `water` passes block validation and is emitted verbatim as `fill … water`,
/// and vanilla resolves it. A waterlogged block is `Fill`, because its cell is
/// occupied by its host block and a body stands on it: "is this cell wet" and "is
/// this block a fluid" are two questions and only the second one is asked here.
#[test]
fn a_region_write_reads_its_conclusion_off_the_block() {
    for fluid in [
        "minecraft:water",
        "minecraft:water[level=3]",
        "minecraft:lava",
        "minecraft:lava[level=0]",
        "water",
        "lava",
    ] {
        assert_eq!(
            RegionWrite::of_block(fluid),
            RegionWrite::Flood,
            "`{fluid}` fills a box with fluid; nothing stands on it"
        );
    }
    for solid in [
        "minecraft:stone",
        "minecraft:oak_stairs[waterlogged=true]",
        "minecraft:oak_slab[type=bottom,waterlogged=true]",
        "minecraft:iron_bars",
    ] {
        assert_eq!(
            RegionWrite::of_block(solid),
            RegionWrite::Fill,
            "`{solid}` occupies its cell with a block, waterlogged or not"
        );
    }
    // The pinned collision table (`crates/dsl/data/collision-tops-1.21.11.tsv`)
    // gives these no box (`sculk_vein`, `glow_lichen`, `poppy`, `torch`), a box
    // under the auto-step (`white_carpet`, 1/16), or a climb (`vine`): a body
    // occupies the cell, so the write is a Pass, not a wall.
    for pass in [
        "minecraft:sculk_vein[down=true]",
        "minecraft:sculk_vein",
        "glow_lichen",
        "minecraft:poppy",
        "minecraft:torch",
        "minecraft:white_carpet",
        "minecraft:vine[north=true]",
    ] {
        assert_eq!(
            RegionWrite::of_block(pass),
            RegionWrite::Pass,
            "`{pass}` leaves cells a body passes through"
        );
    }
    // The same vein waterlogged leaves the cell's water free; a seagrass tuft
    // brings its own; air is what a clear writes.
    for wet in [
        "minecraft:sculk_vein[down=true,waterlogged=true]",
        "minecraft:seagrass",
    ] {
        assert_eq!(RegionWrite::of_block(wet), RegionWrite::Flood, "`{wet}`");
    }
    assert_eq!(RegionWrite::of_block("minecraft:air"), RegionWrite::Clear);
}

/// `hello-world` whose `obj/talk` bundle fills the doorway — the only way from
/// the keeper to the exit — with `block` after opening it: world
/// `[3,65,6]..[5,67,6]` (`anchor/doorway`, local `[4,2,6]`, extent `[1,1,0]`:
/// the box is anchor-centred, so it stands on the doorstep and leaves it).
fn doorway_filled_with(block: &str) -> (Campaign, PathBuf) {
    doorway_filled_with_in("doorway", block)
}

/// [`doorway_filled_with`] in a prefab copy named by `tag`, so two tests that
/// fill with the same block never share a directory.
fn doorway_filled_with_in(tag: &str, block: &str) -> (Campaign, PathBuf) {
    let dir = prefabs_with_anchor(
        &format!(
            "dw-region-write-{tag}-{}",
            block.replace([':', '[', ']', '=', ','], "-")
        ),
        "anchor/doorway",
        [4, 2, 6],
    );
    let c = parse_hw(&quests_doc(&format!(
        r#", {{ "type": "fill-region",
              "region": {{ "anchor": "anchor/doorway", "extent": [1, 1, 0] }},
              "block": "{block}" }}"#
    )));
    (c, dir)
}

/// **A fill of a block a body passes through leaves the route walkable**: a
/// `fill-region` of a carpet (1/16, under the auto-step) over the only doorway,
/// on the leg the party must still walk, builds; the identical fill of stone is
/// refused — same box, same verb, same
/// step, only the block differs. Before the block was classified through the
/// collision table, every non-fluid block was modelled as a wall here, and the
/// vein was refused as stone is.
///
/// A `sculk_vein[down=true]` (no collision box) and a poppy reach the route
/// model as the same pass — the route proof lets them by — and the same
/// three-high box of them is refused for another reason: a
/// vein over a vein and a poppy over a poppy are blocks the server drops, and
/// the build says so (`DW1002`) once the write lands.
#[test]
fn a_fill_of_a_block_a_body_passes_through_leaves_the_route_walkable() {
    for (block, kept) in [
        ("minecraft:sculk_vein[down=true]", false),
        ("minecraft:white_carpet", true),
        ("minecraft:poppy", false),
    ] {
        let (c, dir) = doorway_filled_with(block);
        let prefabs = PrefabRegistry::load_dir(&dir).unwrap();
        let plan = Plan::build(&c, &prefabs).expect("plan builds");
        assert!(
            plan.region_events
                .iter()
                .any(|e| e.write == RegionWrite::Pass
                    && e.block() == Some(block)
                    && e.region == ([3, 65, 6], [5, 67, 6])),
            "`{block}` reaches the model as a Pass that lays its block"
        );
        match (kept, try_build(&c, &dir)) {
            (true, Ok(_)) => {}
            (false, Err(emit::BuildFailure::Diagnostic { code, message })) => {
                assert_eq!(code, "DW1002", "`{block}`: wrong code: {message}");
                assert!(message.contains(block), "`{block}` is named: {message}");
            }
            (_, other) => panic!("a fill of `{block}` over the doorway (kept: {kept}): {other:?}"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
    let (stone, dir) = doorway_filled_with("minecraft:stone");
    match try_build(&stone, &dir) {
        Err(emit::BuildFailure::Diagnostic { code, message }) => {
            assert_eq!(code, "DW0311", "wrong code: {message}");
        }
        other => panic!("a fill of stone over the only doorway must be refused: {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// **The sculk family reads every runtime write, whatever the walk makes of
/// it** (spec-0100 × the collision-table classification): the vein a
/// `fill-region` lays is a Pass to the walk and still reaches the sculk
/// proofs' list of laid blocks, so the containment proof judges it; and the
/// rest rule refuses a sensor laid out of rest by the same fill, a half-floor
/// the walk reads as a Fill — the region class decides the walk, never
/// whether the rest rule runs.
///
/// The fill is three high, so it stacks veins on veins, and a vein is held
/// only by a full face under it: the sculk proofs (run with the route proofs)
/// let it by, and the build is refused afterwards by the support rule
/// (`DW1002`), naming only the stacked veins — never the course on the floor.
#[test]
fn the_sculk_proofs_judge_a_runtime_write_whatever_the_walk_makes_of_it() {
    let vein = "minecraft:sculk_vein[down=true]";
    let (c, dir) = doorway_filled_with_in("sculk", vein);
    let prefabs = PrefabRegistry::load_dir(&dir).unwrap();
    let plan = Plan::build(&c, &prefabs).expect("plan builds");
    let laid = delvec::compiler::mayhold::runtime_writes(&plan);
    assert!(
        laid.iter()
            .any(|w| w.block == vein && w.region == ([3, 65, 6], [5, 67, 6])),
        "the vein the Pass lays reaches the sculk proofs: {laid:?}"
    );
    match try_build(&c, &dir) {
        Err(emit::BuildFailure::Diagnostic { code, message }) => {
            assert_eq!(code, "DW1002", "past every sculk proof: {message}");
            assert!(
                message.contains(&format!("`{vein}` at [")),
                "the stacked veins are named: {message}"
            );
            assert!(
                !message.contains(", 65, 6] (in the box"),
                "the course on the floor is held: {message}"
            );
        }
        other => panic!("a vein stacked on a vein is dropped: {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&dir);

    let active = "minecraft:sculk_sensor[sculk_sensor_phase=active]";
    assert_eq!(RegionWrite::of_block(active), RegionWrite::Fill);
    let (c, dir) = doorway_filled_with_in("sculk", active);
    match try_build(&c, &dir) {
        Err(emit::BuildFailure::Diagnostic { code, message }) => {
            assert_eq!(code, "DW0999", "wrong code: {message}");
        }
        other => panic!("a sensor laid out of rest must be refused: {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A `fill-region` whose block is a **fluid** is collected as a `Flood`, not as a
/// `Fill` — the plan-level half of the same claim, over the real verb.
#[test]
fn a_fill_region_of_water_is_collected_as_a_flood() {
    let dir = prefabs_with_shelf("dw-region-write-fluid-model");
    let c = parse_hw(&quests_doc(
        r#", { "type": "fill-region",
              "region": { "anchor": "anchor/shelf", "extent": [0, 0, 0] },
              "block": "minecraft:water" }"#,
    ));
    let prefabs = PrefabRegistry::load_dir(&dir).unwrap();
    let plan = Plan::build(&c, &prefabs).expect("plan builds");
    let writes: Vec<RegionWrite> = plan.region_events.iter().map(|e| e.write).collect();
    assert_eq!(
        writes.iter().filter(|w| **w == RegionWrite::Flood).count(),
        1,
        "the water fill must reach the model as a Flood: {writes:?}"
    );
    assert_eq!(
        writes.iter().filter(|w| **w == RegionWrite::Fill).count(),
        0,
        "and must NOT reach it as a Fill: {writes:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// **The soundness hole, end to end.** `hello-room`'s only doorway stands on two
/// floor cells over open void. A runtime `fill-region` replaces whatever is in its
/// box — so filling those cells with `minecraft:water` deletes the floor and leaves
/// water with open void under it: a sheet that runs down, not a pool a body swims
/// (spec-0134 §10 swims only water something holds), and the party cannot cross.
///
/// Before a region write's conclusion was read off its block, this campaign built
/// **green**: the model added the box to `solid` whatever the block, so it proved a
/// route that walks the party across a pond in mid-air. The refusal is `DW0544` and
/// not `DW0311` because the geometry is not the defect — the author filled that box
/// on purpose and has to be told that the fluid is what took the footing away.
#[test]
fn a_water_fill_over_the_only_footing_is_dw0543() {
    let dir = prefabs_with_doorstep("dw-region-write-water-doorstep");
    // anchor/doorstep is world [4,64,6]; extent [1,0,0] → [3,64,6]..[5,64,6],
    // which is the whole floor of the only doorway.
    let water = parse_hw(&quests_doc(
        r#", { "type": "fill-region",
              "region": { "anchor": "anchor/doorstep", "extent": [1, 0, 0] },
              "block": "minecraft:water" }"#,
    ));
    match try_build(&water, &dir) {
        Err(emit::BuildFailure::Diagnostic { code, message }) => {
            assert_eq!(code, "DW0544", "wrong code: {message}");
            assert!(
                message.contains("[3, 64, 6]..[5, 64, 6]"),
                "the message must name the fluid-filled box: {message}"
            );
            assert!(
                message.contains("water or lava"),
                "the message must say what the box holds: {message}"
            );
        }
        other => panic!("a water floor under the only doorway must be refused: {other:?}"),
    }
    // The control: the identical campaign with a block that IS floor builds. Same
    // box, same verb, same fire step, same route — only the block differs, which is
    // the whole claim.
    let planks = parse_hw(&quests_doc(
        r#", { "type": "fill-region",
              "region": { "anchor": "anchor/doorstep", "extent": [1, 0, 0] },
              "block": "minecraft:oak_planks" }"#,
    ));
    try_build(&planks, &dir).expect("the same write with a solid block is floor, and routes");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Lava is the same defect wearing a different id, and it is the case a
/// water-only classifier would have shipped.
#[test]
fn a_lava_fill_over_the_only_footing_is_dw0543_too() {
    let dir = prefabs_with_doorstep("dw-region-write-lava-doorstep");
    let lava = parse_hw(&quests_doc(
        r#", { "type": "fill-region",
              "region": { "anchor": "anchor/doorstep", "extent": [1, 0, 0] },
              "block": "minecraft:lava" }"#,
    ));
    match try_build(&lava, &dir) {
        Err(emit::BuildFailure::Diagnostic { code, message }) => {
            assert_eq!(code, "DW0544", "wrong code: {message}");
        }
        other => panic!("a lava floor under the only doorway must be refused: {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The namespace-less spelling reaches the same refusal. It is a separate case
/// because it is a separate *failure mode*: the classifier that compares against
/// `minecraft:water` accepts this campaign in silence, and the author is handed a
/// world where the doorway floor is water.
#[test]
fn a_bare_water_fill_is_refused_exactly_like_the_namespaced_one() {
    let dir = prefabs_with_doorstep("dw-region-write-bare-water-doorstep");
    let bare = parse_hw(&quests_doc(
        r#", { "type": "fill-region",
              "region": { "anchor": "anchor/doorstep", "extent": [1, 0, 0] },
              "block": "water" }"#,
    ));
    match try_build(&bare, &dir) {
        Err(emit::BuildFailure::Diagnostic { code, message }) => {
            assert_eq!(code, "DW0544", "wrong code: {message}");
        }
        other => panic!("`water` is the same block as `minecraft:water`: {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// --- floor the campaign LAYS, end to end ------------------------------------

/// A `quests` doc whose second objective is reached by walking onto a step the
/// campaign **fills at runtime**: `obj/talk` lays a block in `anchor/exit`'s cell
/// (world `[5,65,8]`), and `obj/exit` then stands on top of it at `anchor/perch`
/// (world `[5,66,8]`). The step does not exist in the assembled world; it exists
/// only from the point in the quest graph where the fill fires.
fn quests_doc_over_a_laid_step() -> String {
    common::at_dsl_version(
        r#"{
  "dsl_version": "%dsl_version%",
  "campaign_id": "hello-world",
  "stage": "quests",
  "content": {
    "quests": [
      {
        "id": "quest/open-the-door",
        "trigger": { "type": "campaign-start" },
        "objectives": [
          { "type": "talk-to", "id": "obj/talk", "npc": "npc/keeper" },
          { "type": "reach-anchor", "id": "obj/exit", "anchor": "anchor/perch",
            "radius": 2, "after": ["obj/talk"] }
        ],
        "on_objective_complete": {
          "obj/talk": [
            { "type": "open-gate", "anchor": "anchor/door" },
            { "type": "fill-region",
              "region": { "anchor": "anchor/exit", "extent": [0, 0, 0] },
              "block": "minecraft:oak_planks" }
          ]
        },
        "on_complete": [ { "type": "campaign-complete" } ]
      }
    ]
  }
}"#,
    )
    .to_string()
}

/// **A critical path that crosses floor the campaign lays at runtime ships.**
///
/// The whole delve, end to end: the party talks to the keeper, that lays a plank
/// in the cell at `[5,65,8]`, and the last objective is reached by standing on it
/// at `[5,66,8]`. Nothing in the assembled world holds that step — it is authored
/// as a runtime region write, which is exactly what `fill-region` is for.
///
/// This campaign could not be built. The completability proof credited the plank
/// (it has read the leg's runtime region state since spec-0031), so the leg routed
/// — and the waypoint self-check then re-judged those very cells against the BARE
/// assembled world, where the plank does not exist, and refused the build `DW0314`
/// for a waypoint with "no floor". Two halves of the compiler disagreeing about
/// one world, with the router right and the check wrong.
///
/// The leg now carries the world it was proven over, so there is nothing left to
/// disagree with.
#[test]
fn a_critical_path_over_a_runtime_laid_step_builds() {
    let dir = prefabs_with_anchor("dw-region-write-laid-step", "anchor/perch", [5, 2, 8]);
    let laid = parse_hw(&quests_doc_over_a_laid_step());
    let out = try_build(&laid, &dir)
        .expect("a critical path over floor the campaign lays at runtime must build");

    // Bound, not assumed. Three things must be true or this test proves nothing:
    // the delve really does emit the fill, the exported waypoints really do stand
    // on the laid step, and the step really is absent from the assembled world.
    let functions = all_functions(&out);
    assert!(
        functions.contains("fill 5 65 8 5 65 8 minecraft:oak_planks"),
        "the campaign must actually lay the step it walks on"
    );
    let waypoints: serde_json::Value = out
        .iter()
        .find(|(p, _)| p.as_str() == "validation/critical-path-waypoints.json")
        .map(|(_, b)| serde_json::from_slice(b).unwrap())
        .expect("the proven critical path must be exported for the harness");
    let stands_on_the_step = waypoints["legs"]
        .as_array()
        .expect("legs")
        .iter()
        .flat_map(|l| l["waypoints"].as_array().expect("waypoints").iter())
        .any(|w| w.as_array().map(|c| c == &[5, 66, 8]).unwrap_or(false));
    assert!(
        stands_on_the_step,
        "the exported route must actually stand on the laid step: {waypoints:#}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// --- `set-block`: the one-cell write, in the same one model ----------------

/// The four cells of the only doorway a body's height takes — feet and head,
/// west and east (local `[4..5, 1..2, 6]` → world `[4..5, 65..66, 6]`) — as
/// `(anchor, local cell, world cell)`. Four `set-block`s there leave a body no
/// way through: a feet-cell block alone is a step a body climbs onto, under
/// the doorway's third cell.
const DOORWAY_BODY: [(&str, [i32; 3], [i32; 3]); 4] = [
    ("anchor/feet-west", [4, 1, 6], [4, 65, 6]),
    ("anchor/feet-east", [5, 1, 6], [5, 65, 6]),
    ("anchor/head-west", [4, 2, 6], [4, 66, 6]),
    ("anchor/head-east", [5, 2, 6], [5, 66, 6]),
];

/// A private copy of the prefab library with a point anchor on each cell of
/// [`DOORWAY_BODY`].
fn prefabs_with_doorway_body(name: &str) -> PathBuf {
    let (first, pos, _) = DOORWAY_BODY[0];
    let dir = prefabs_with_anchor(name, first, pos);
    let path = dir.join("hello-room.json");
    let mut meta: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    for (anchor, pos, _) in &DOORWAY_BODY[1..] {
        meta["anchors"][anchor] = serde_json::json!({ "pos": pos });
    }
    std::fs::write(&path, serde_json::to_string_pretty(&meta).unwrap()).unwrap();
    dir
}

/// `hello-world` whose `obj/talk` bundle, after opening the doorway, sets
/// `block` on every cell of [`DOORWAY_BODY`], feet first — on the leg to the
/// exit the party must still walk.
fn doorway_set_with(tag: &str, block: &str) -> (Campaign, PathBuf) {
    let dir = prefabs_with_doorway_body(&format!("dw-set-block-{tag}"));
    let effects: String = DOORWAY_BODY
        .iter()
        .map(|(anchor, _, _)| {
            format!(r#", {{ "type": "set-block", "anchor": "{anchor}", "block": "{block}" }}"#)
        })
        .collect();
    let c = parse_hw(&quests_doc(&effects));
    (c, dir)
}

/// **A `set-block` that walls the critical path after its beat is refused**
/// (`DW0311`): stone set on the doorway's feet and head cells by the beat
/// that opens it leave the leg to the exit no way through. Before a
/// `set-block` entered the region model, every proof routed through the stone
/// and the build shipped a delve whose own beat made it impassable.
#[test]
fn a_set_block_that_walls_the_critical_path_is_dw0311() {
    let (c, dir) = doorway_set_with("stone", "minecraft:stone");
    let prefabs = PrefabRegistry::load_dir(&dir).unwrap();
    let plan = Plan::build(&c, &prefabs).expect("plan builds");
    for (_, _, cell) in DOORWAY_BODY {
        assert!(
            plan.region_events
                .iter()
                .any(|e| e.write == RegionWrite::Fill
                    && e.is_forced()
                    && e.block() == Some("minecraft:stone")
                    && e.region == (cell, cell)),
            "the set-block at {cell:?} reaches the model as a forced Fill laying stone"
        );
    }
    match try_build(&c, &dir) {
        Err(emit::BuildFailure::Diagnostic { code, message }) => {
            assert_eq!(code, "DW0311", "wrong code: {message}");
        }
        other => panic!("a set-block wall over the only doorway must be refused: {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// **The same `set-block`s of a block a body passes through build**: a
/// `minecraft:light` on each cell (no collision box in the pinned collision
/// table, and held by nothing, so it stands wherever it is set) reaches the
/// model as a Pass and leaves the leg walkable — same anchors, same beat, only
/// the block differs. The datapack still sets all four.
#[test]
fn a_set_block_of_a_non_colliding_block_in_the_same_place_builds() {
    let (c, dir) = doorway_set_with("light", "minecraft:light");
    let prefabs = PrefabRegistry::load_dir(&dir).unwrap();
    let plan = Plan::build(&c, &prefabs).expect("plan builds");
    assert_eq!(
        plan.region_events
            .iter()
            .filter(|e| e.write == RegionWrite::Pass && e.block() == Some("minecraft:light"))
            .count(),
        DOORWAY_BODY.len(),
        "every set-block reaches the model as a Pass"
    );
    let out = try_build(&c, &dir).expect("light blocks in the doorway leave it walkable");
    let functions = all_functions(&out);
    for (_, _, [x, y, z]) in DOORWAY_BODY {
        let line = format!("setblock {x} {y} {z} minecraft:light");
        assert!(functions.contains(&line), "the datapack sets `{line}`");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// **A pressable's prop stands from load** (spec-0117 §5.1, criterion 2): an
/// `interact` whose `prop` is stone is a write the region model registers forced
/// at step 0, laying the block `setup_finish` sets — nobody plays a beat for it
/// to stand where the world was shipped with it.
#[test]
fn a_prop_is_forced_from_step_zero() {
    let dir = prefabs_with_shelf("dw-activation-prop");
    let doc = quests_doc("").replace(
        r#"{ "type": "talk-to", "id": "obj/talk", "npc": "npc/keeper" },"#,
        r#"{ "type": "talk-to", "id": "obj/talk", "npc": "npc/keeper" },
          { "type": "interact", "id": "obj/press", "anchor": "anchor/shelf",
            "prop": { "block": "minecraft:stone" }, "after": ["obj/talk"],
            "answers": { "not_yet": "Not yet.", "done": "Done." } },"#,
    );
    assert!(
        doc.contains("obj/press"),
        "the interact objective was spliced in"
    );
    let c = parse_hw(&doc);
    let prefabs = PrefabRegistry::load_dir(&dir).unwrap();
    let plan = Plan::build(&c, &prefabs).expect("plan builds");
    let cell = [1, 68, 1];
    let at: Vec<_> = plan
        .region_events
        .iter()
        .filter(|e| e.region == (cell, cell) && e.block() == Some("minecraft:stone"))
        .collect();
    assert!(
        at.iter()
            .any(|e| e.is_forced() && e.fire_step == 0 && e.write == RegionWrite::Fill),
        "forced, from load: {at:?}"
    );
    assert!(
        !at.iter().any(|e| !e.is_forced()),
        "no activation write is left for an interact's block: {at:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// **A gated trap's trigger toggle writes nothing a body meets**: the
/// datapack's `trap_gate_on` / `trap_gate_off` set the trigger cell to its
/// authored block or to air, and a gate is admitted only over the blocks
/// `is_passable_trap_trigger` accepts. Judged by collision, over every block of
/// the pinned registry: each one it accepts passes a body and floors nothing,
/// so neither state of the toggle can change a walk, and the region model does
/// not carry it.
#[test]
fn every_gatable_trap_trigger_block_is_one_a_body_passes() {
    use delvewright_dsl::blocks::BlockRegistry;
    use delvewright_dsl::blockshape::{
        collision_class, is_passable_trap_trigger, passes_body, supports_body,
    };
    let accepted: Vec<&str> = BlockRegistry::v1_21_11()
        .ids()
        .filter(|id| is_passable_trap_trigger(id))
        .collect();
    assert!(
        accepted.len() > 2,
        "the rule binds the plates and the tripwire: {accepted:?}"
    );
    for id in &accepted {
        assert!(
            passes_body(id) && !supports_body(id),
            "`{id}` is a gatable trap trigger but collides: {:?}",
            collision_class(id)
        );
    }
    eprintln!(
        "gatable trap triggers: {} block(s) of {} in the registry judged by collision",
        accepted.len(),
        BlockRegistry::v1_21_11().len()
    );
}
