//! Assembled-world lighting model + deterministic relight pass (spec-0010).
//!
//! The compiler already owns the assembled voxel geometry (nav occupancy, spec-0008
//! addendum), so real light can be measured over the *assembled* world at compile
//! time rather than trusting the per-piece admission profile. This module:
//!
//! 1. Builds a **light-voxel field** over the assembled world (per-cell opacity +
//!    a block-light emitter table; 1.21.11 values), reusing the same static
//!    flood-estimate family as the cave generator (internal code — no
//!    attribution ledger entry). Block light floods from every emitter, −1 per
//!    step through light-passing cells; sky light is seeded geometrically at
//!    sky-open cells under the **darkest reachable (time, weather)** attenuation
//!    and floods the same way. A cell's light is the max of both.
//! 2. Collects **reachable walkable cells** (nav reachability from an area's entry
//!    anchors) below the area's target — sealed cavities are unreachable by
//!    construction and never counted, resolving the hollow-statue false-dark class.
//! 3. For an area declaring `lighting`, runs a **deterministic greedy relight**:
//!    place the declared fixture at the best valid site near the darkest deficient
//!    cell, re-flood, repeat until satisfied ([`Relight::placements`]) or no site
//!    remains (`DW0211`).
//! 4. Emits the mitigation gate: `DW0210` (measured-dark area, no declaration, no
//!    night-vision) / `DW0211` (declared fixture cannot reach `min_light`).
//!
//! Determinism (ADR-0006): every collection is a `BTreeMap`/`BTreeSet`, the flood
//! frontier drains in a fixed order, and site search breaks ties on
//! `(distance², y, z, x)` — same DSL + seed → byte-identical placements.

use crate::compiler::failure::Failure;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use delvewright_dsl::{AreaLighting, AreaMitigation, Campaign, Fixture, WorldTime, WorldWeather};

use crate::compiler::nav::World;
use crate::compiler::plan::{Plan, ResolvedAnchor};
use delvewright_dsl::{DwCode, ExitTier};

delvewright_dsl::dw_code! {
    /// `DW0210`: a reachable walkable cell measured below light 3 in an area with no
    /// `lighting` declaration and no night-vision class-kit mitigation (spec-0010).
    pub const DW_DARK_UNMITIGATED: DwCode = DwCode::new("DW0210", ExitTier::Analysis, Kind::Report(Intent::PlayInLight));
}
delvewright_dsl::dw_code! {
    /// `DW0211`: a declared fixture cannot raise every reachable walkable cell to
    /// `min_light` — no valid placement site remains (spec-0010).
    pub const DW_RELIGHT_UNSATISFIABLE: DwCode = DwCode::new("DW0211", ExitTier::Analysis, Kind::Claim(Claim::Declared));
}

/// The measured-darkness threshold: a reachable walkable cell below this, with no
/// declaration and no night-vision, is `DW0210` (spec-0010 mitigation hierarchy).
const DARK_THRESHOLD: u8 = 3;

/// How far from a deficient cell the relight pass searches for a valid fixture
/// site. Generous enough to reach a wall/ceiling/floor in any prefab room while
/// keeping the search bounded and deterministic.
const SITE_RADIUS: i32 = 8;

/// A single relight fixture placement: a block written at a world cell in the
/// init path (spec-0002 sealing/init ordering, after structure placement).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Placement {
    /// The world cell the block is written at.
    pub pos: [i32; 3],
    /// The block id (+ optional `[state]`) to `setblock`.
    pub block: String,
}

/// The result of the assembled-light + relight pass over a whole campaign.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Relight {
    /// Fixture placements, in deterministic emission order (area order, then
    /// greedy-placement order within each area).
    pub placements: Vec<Placement>,
    /// Gate diagnostics (`DW0210`/`DW0211`); non-empty means the build fails
    /// (exit 2). Sorted by `(code, message)`.
    pub diagnostics: Vec<Failure>,
    /// What the `DW0210` gate judged and what it left to a stand-in.
    pub binding: DarkBinding,
    /// Every cell the `DW0210` gate found dark: the objects its refusal is
    /// about, of which its words name a few.
    pub dark: BTreeSet<[i32; 3]>,
}

/// **What the `DW0210` gate examined**, stated on every build (spec-0122 §7.4):
/// the reachable cells it judged and how many measured dark, and the cells it
/// did not judge because they stand inside a stand-in — a massed place nobody
/// has designed yet, whose interior is dark because nobody has placed its
/// light. A fully detailed build excludes zero and says `0 under 0`.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct DarkBinding {
    /// Reachable cells the gate measured.
    pub judged: usize,
    /// Of those, the cells below light 3.
    pub dark: usize,
    /// Reachable cells inside a stand-in's frame, not judged.
    pub excluded: usize,
    /// The stand-ins: places the plan masses, with no detail row.
    pub standins: usize,
    /// The surveys taken, one per area with a start (and, in a batch's
    /// re-check, one more over the world before the batch), and what their
    /// reach graphs cost: the work charged and the ceilings it is held under
    /// ([`crate::compiler::nav::Ceiling`]), summed.
    pub cost: SurveyCost,
}

/// **What the darkness survey's reach graphs cost** (`DW1042`): the work each
/// area's closure was charged, and the ceiling its own world gives it,
/// summed over the surveys.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct SurveyCost {
    /// Surveys taken.
    pub surveys: usize,
    /// Launch states simulated plus template arcs credited, less what the
    /// world a batch was written over paid for.
    pub charged: u64,
    /// The ceilings, summed.
    pub ceiling: u64,
    /// The rest cells the ceilings count, summed.
    pub rest_cells: u64,
    /// The most one node is charged.
    pub per_node: u64,
}

impl SurveyCost {
    fn add(&mut self, reach: &crate::compiler::nav::Reach) {
        self.surveys += 1;
        self.charged += reach.charged();
        self.ceiling += reach.ceiling.work();
        self.rest_cells += reach.ceiling.rest_cells;
        self.per_node = self.per_node.max(reach.ceiling.per_node);
    }

    /// `DW0210 reach cost: S survey(s) charged W (…) of ceiling C (R rest
    /// cell(s) × at most P per node)`.
    pub fn line(&self) -> String {
        format!(
            "DW0210 reach cost: {} survey(s) charged {} (launch states simulated and template \
             arcs credited) of ceiling {} ({} rest cell(s) × at most {} per node)",
            self.surveys, self.charged, self.ceiling, self.rest_cells, self.per_node
        )
    }
}

impl DarkBinding {
    /// `DW0210 binding: N reachable cell(s) judged, D dark; E cell(s) under M
    /// stand-in(s) not judged`.
    pub fn line(&self) -> String {
        format!(
            "DW0210 binding: {} reachable cell(s) judged, {} dark; {} cell(s) under {} \
             stand-in(s) not judged",
            self.judged, self.dark, self.excluded, self.standins
        )
    }
}

// ---------------------------------------------------------------------------
// 1.21.11 block-light emitter table + opacity (ported from cave-generator)
// ---------------------------------------------------------------------------

/// The bare block id: strip a `minecraft:` namespace and any `[state]` /
/// `{nbt}` suffix, so `minecraft:lantern[hanging=true]` matches `lantern`.
fn base_id(name: &str) -> &str {
    let n = name.strip_prefix("minecraft:").unwrap_or(name);
    let end = n.find(['[', '{']).unwrap_or(n.len());
    &n[..end]
}

/// A block's blockstate property, defaulting when the name carries no state —
/// the assembled model stores full blockstates, and a vanilla
/// structure palette always carries the complete property set, so the default
/// only applies to the compiler's own bare-id fixture strings.
fn prop<'a>(name: &'a str, key: &str, default: &'a str) -> &'a str {
    crate::compiler::assembled::state_value(name, key).unwrap_or(default)
}

/// Block-light emission of a block (0 if not a source), **Minecraft Java
/// 1.21.11**, evaluated over the block's actual blockstate.
///
/// # The never-overestimate contract
///
/// This module's whole purpose is to prove no reachable walkable cell ships
/// darker than its area's `min_light` (`DW0210`/`DW0211`). That proof is only
/// sound if the model's light is a **lower bound** on the game's: modelling a
/// block brighter than vanilla lets a genuinely dark area pass the gate and ship
/// unmitigated — the exact failure the gate exists to prevent.
///
/// Seven blocks break that contract the moment a table collapses a
/// state-dependent block onto its *brightest* state: `sea_pickle`,
/// `redstone_ore`, `respawn_anchor`, `amethyst_cluster`, `brewing_stand`,
/// `brown_mushroom`, and `glow_item_frame` (which is not even a block — it is an
/// entity, and emits no block light in Java at all). Every entry below is the
/// verified 1.21.11 value for the state actually present.
///
/// Blocks absent from the table emit 0 — an underestimate, which is the safe
/// direction.
///
/// # What the values are measured against
///
/// Every value here is checked against the pinned game's own answer by
/// `emission_matches_the_pinned_game` (`crates/delvec/tests/it/emission_table.rs`),
/// over `crates/delvec/tests/fixtures/light/emission-1.21.11.tsv` — a dump of
/// `BlockState.getLightEmission()` for all 29,671 blockstates of the pinned
/// 1.21.11 server jar, regenerated by `tools/maintenance/dump-block-light.py`. The test
/// asserts the contract (`emission ≤ game`) over every state, so an entry that
/// is too bright is a red, not a design opinion.
///
/// # What the model evaluates, and the one exception
///
/// The model evaluates the blockstate the world **ships** with. It does not
/// simulate redstone, block entities, weathering or player action. Where the
/// world itself re-derives a light-bearing property at load time, the shipped
/// blockstate is not evidence of the shipped *light*, so the entry takes the
/// **minimum** over the states the world can drive the block to:
///
/// - `redstone_lamp` has no `onPlace`, and its `neighborChanged` schedules an
///   unlight the first time any neighbour updates while no signal is present —
///   which structure assembly does by writing the neighbouring blocks. A lamp
///   shipped `lit=true` is therefore not a stable configuration, and its entry
///   is the minimum over `lit`, i.e. **0**.
/// - `trial_spawner`'s `trial_spawner_state` is owned by its block entity
///   (`getTicker`); the minimum over its six states is **0**.
/// - `vault`'s `vault_state` is owned by its block entity too, but every one of
///   its states emits 6 or 12, so the minimum is **6** — a value that holds
///   whatever the block entity does.
///
/// `copper_bulb` is deliberately *not* in that list: its `onPlace` runs
/// `checkAndFlip`, which returns without touching `lit` whenever the neighbour
/// signal already agrees with `powered` (verified in the pinned jar's bytecode).
/// A bulb shipped `lit=true` in a room with no redstone stays lit, exactly as a
/// shipped `campfire[lit=true]` stays alight.
pub fn emission(name: &str) -> u8 {
    match base_id(name) {
        // --- unconditional 15 ---
        // beacon <https://minecraft.wiki/w/Beacon>;
        // conduit (active or not) <https://minecraft.wiki/w/Conduit>;
        // end_gateway <https://minecraft.wiki/w/End_Gateway_(block)>;
        // end_portal <https://minecraft.wiki/w/End_Portal_(block)>;
        // fire <https://minecraft.wiki/w/Fire>;
        // glowstone <https://minecraft.wiki/w/Glowstone>;
        // jack_o_lantern <https://minecraft.wiki/w/Jack_o%27Lantern>;
        // lantern <https://minecraft.wiki/w/Lantern>;
        // lava, incl. flowing <https://minecraft.wiki/w/Lava>;
        // lava_cauldron <https://minecraft.wiki/w/Cauldron>;
        // sea_lantern <https://minecraft.wiki/w/Sea_Lantern>;
        // shroomlight <https://minecraft.wiki/w/Shroomlight>;
        // the three froglights <https://minecraft.wiki/w/Froglight> — note there
        // is NO plain `minecraft:froglight` block, only these prefixed ids.
        //
        // The copper lantern family is 15 at EVERY oxidation stage, waxed or
        // not — unlike the copper bulb below, whose light does step down. All
        // eight ids measure 15 in every one of their four states.
        "beacon"
        | "conduit"
        | "end_gateway"
        | "end_portal"
        | "fire"
        | "glowstone"
        | "jack_o_lantern"
        | "lantern"
        | "lava"
        | "lava_cauldron"
        | "sea_lantern"
        | "shroomlight"
        | "ochre_froglight"
        | "verdant_froglight"
        | "pearlescent_froglight"
        | "copper_lantern"
        | "exposed_copper_lantern"
        | "weathered_copper_lantern"
        | "oxidized_copper_lantern"
        | "waxed_copper_lantern"
        | "waxed_exposed_copper_lantern"
        | "waxed_weathered_copper_lantern"
        | "waxed_oxidized_copper_lantern" => 15,

        // --- unconditional 14 ---
        // torch / wall_torch <https://minecraft.wiki/w/Torch>;
        // end_rod <https://minecraft.wiki/w/End_Rod>;
        // copper_torch / copper_wall_torch — one state each (plus `facing` on
        // the wall form), no lit/unlit axis, 14 throughout.
        "torch" | "wall_torch" | "end_rod" | "copper_torch" | "copper_wall_torch" => 14,

        // --- unconditional 10 ---
        // soul_lantern <https://minecraft.wiki/w/Soul_Lantern>;
        // soul_torch / soul_wall_torch <https://minecraft.wiki/w/Soul_Torch>;
        // soul_fire <https://minecraft.wiki/w/Soul_Fire>;
        // crying_obsidian <https://minecraft.wiki/w/Crying_Obsidian>.
        "soul_lantern" | "soul_torch" | "soul_wall_torch" | "soul_fire" | "crying_obsidian" => 10,

        // --- unconditional 7 ---
        // enchanting_table <https://minecraft.wiki/w/Enchanting_Table>;
        // ender_chest <https://minecraft.wiki/w/Ender_Chest>.
        "enchanting_table" | "ender_chest" => 7,

        // --- sculk_catalyst 6, both `bloom` states ---
        "sculk_catalyst" => 6,

        // --- vault: the block entity owns `vault_state`, so this is the
        // MINIMUM over its states (6 inactive, 12 active/unlocking/ejecting) ---
        "vault" => 6,

        // --- state-dependent, and the only OVERESTIMATE the table ever had ---
        // glow_lichen is a multiface decal: it emits 7 only where it is attached
        // to at least one face. Its default state — every face `false`, which is
        // exactly what a bare `minecraft:glow_lichen` places — emits **0** in
        // vanilla, and the flat 7 this arm used to return was a light the game
        // does not give. Two of its 128 states are affected; the other 126 are
        // unchanged at 7.
        "glow_lichen" => {
            let attached = ["down", "up", "north", "south", "east", "west"]
                .iter()
                .any(|f| prop(name, f, "false") == "true");
            if attached { 7 } else { 0 }
        }

        // --- small unconditional sources ---
        // The amethyst family is 5/4/2/1 by growth stage, NOT a flat 7
        // <https://minecraft.wiki/w/Amethyst_Cluster>,
        // <https://minecraft.wiki/w/Amethyst_Bud>.
        "amethyst_cluster" => 5,
        "large_amethyst_bud" => 4,
        "medium_amethyst_bud" => 2,
        "small_amethyst_bud" => 1,
        // magma_block 3 <https://minecraft.wiki/w/Magma_Block>.
        "magma_block" => 3,
        // brewing_stand 1 <https://minecraft.wiki/w/Brewing_Stand> and
        // brown_mushroom 1 <https://minecraft.wiki/w/Brown_Mushroom> — both were
        // modelled at 3.
        "brewing_stand" | "brown_mushroom" => 1,
        // nether_portal 11, both `axis` values.
        "nether_portal" => 11,
        // firefly_bush 2 — a single state, no properties at all.
        "firefly_bush" => 2,
        // dragon_egg 1; end_portal_frame 1 whether or not it carries an `eye`;
        // sculk_sensor / calibrated_sculk_sensor 1 in every phase, power level
        // and waterlogging.
        "dragon_egg" | "end_portal_frame" | "sculk_sensor" | "calibrated_sculk_sensor" => 1,

        // --- state-dependent ---
        // campfire / soul_campfire: `lit` defaults to TRUE, so a bare
        // `/setblock minecraft:campfire` really is a 15-light block (this is what
        // makes the relight fixture work); an authored `lit=false` campfire is
        // cold and dark <https://minecraft.wiki/w/Campfire>,
        // <https://minecraft.wiki/w/Soul_Campfire>.
        "campfire" => lit(name, "true", 15),
        "soul_campfire" => lit(name, "true", 10),
        // redstone_torch / redstone_wall_torch: `lit` defaults to TRUE
        // <https://minecraft.wiki/w/Redstone_Torch>.
        "redstone_torch" | "redstone_wall_torch" => lit(name, "true", 7),
        // redstone_ore / deepslate_redstone_ore: `lit` defaults to FALSE and the
        // lit value is 9, not 7. Idle ore is DARK — the old flat 7 is the entry
        // most likely to have hidden a real dark cavern
        // <https://minecraft.wiki/w/Redstone_Ore>.
        "redstone_ore" | "deepslate_redstone_ore" => lit(name, "false", 9),
        // furnace family: `lit` defaults to FALSE; lit value is 13
        // <https://minecraft.wiki/w/Furnace>, <https://minecraft.wiki/w/Smoker>,
        // <https://minecraft.wiki/w/Blast_Furnace>.
        "furnace" | "smoker" | "blast_furnace" => lit(name, "false", 13),
        // respawn_anchor: 0 / 3 / 7 / 11 / 15 by `charges`, which defaults to 0 —
        // a placed anchor is dark until charged
        // <https://minecraft.wiki/w/Respawn_Anchor>.
        "respawn_anchor" => match prop(name, "charges", "0") {
            "1" => 3,
            "2" => 7,
            "3" => 11,
            "4" => 15,
            _ => 0,
        },
        // sea_pickle: light ONLY underwater, `3 + 3 * pickles`; `waterlogged`
        // defaults to true and `pickles` to 1, so a default pickle is 6 — not the
        // 15 the old table claimed, and 0 the moment it is dry
        // <https://minecraft.wiki/w/Sea_Pickle>.
        "sea_pickle" => {
            if prop(name, "waterlogged", "true") == "true" {
                let n: u8 = prop(name, "pickles", "1").parse().unwrap_or(1);
                3 + 3 * n.clamp(1, 4)
            } else {
                0
            }
        }
        // cave vines light only while they carry glow berries (`berries` defaults
        // to false) <https://minecraft.wiki/w/Glow_Berries>.
        "cave_vines" | "cave_vines_plant" => {
            if prop(name, "berries", "false") == "true" {
                14
            } else {
                0
            }
        }
        // The technical light block: its `level`, default 15
        // <https://minecraft.wiki/w/Light_(block)>.
        "light" => prop(name, "level", "15").parse().unwrap_or(15).min(15),
        // copper bulb: 15 / 12 / 8 / 4 by oxidation stage, and ONLY while `lit`,
        // which defaults to FALSE — a bulb ships dark unless it was authored
        // lit. `lit` is a latch, not a live redstone read: `CopperBulbBlock`'s
        // `onPlace` → `checkAndFlip` returns without touching it whenever the
        // neighbour signal already agrees with `powered`, so the shipped state
        // stands. Waxed and unwaxed share the value at each stage.
        "copper_bulb" | "waxed_copper_bulb" => lit(name, "false", 15),
        "exposed_copper_bulb" | "waxed_exposed_copper_bulb" => lit(name, "false", 12),
        "weathered_copper_bulb" | "waxed_weathered_copper_bulb" => lit(name, "false", 8),
        "oxidized_copper_bulb" | "waxed_oxidized_copper_bulb" => lit(name, "false", 4),

        // --- the candle families, matched by suffix ---
        // Seventeen candle ids (plain + sixteen dyed) and seventeen candle-cake
        // ids, and the pinned registry has no OTHER block whose id ends that
        // way, so the suffix is exact rather than convenient.
        //
        // A candle is **3 per candle, and only while `lit`** — `candles` runs
        // 1..=4 and defaults to 1, `lit` defaults to FALSE. So a candle placed
        // the way vanilla places one is DARK, and a room lit by four lit candles
        // measures 12. This is the entry that made a candlelit room unbuildable:
        // it was absent, so every candle in the game measured 0.
        //
        // A candle cake carries exactly one candle: 3 when `lit`, else 0.
        id if id == "candle_cake" || id.ends_with("_candle_cake") => lit(name, "false", 3),
        // An UNLIT candle is not matched here at all and falls through to the
        // `_ => 0` below, which is the whole point: a candle placed the way
        // vanilla places one is dark at any count.
        id if (id == "candle" || id.ends_with("_candle"))
            && prop(name, "lit", "false") == "true" =>
        {
            let n: u8 = prop(name, "candles", "1").parse().unwrap_or(1);
            3 * n.clamp(1, 4)
        }

        // NOT a light source, and not a block at all: `glow_item_frame` is an
        // ENTITY in Java and emits no block light (the glow is an emissive
        // texture). The old table's 7 came from the Bedrock-only `Luminous` row
        // <https://minecraft.wiki/w/Glow_Item_Frame>.
        //
        // Also deliberately 0, and NOT an omission — see the module note on what
        // the model evaluates: `redstone_lamp` (any neighbour update unlights a
        // shipped `lit=true` lamp) and `trial_spawner` (its block entity owns
        // the state, and the minimum over that state is 0).
        _ => 0,
    }
}

/// The emission of a `lit`-gated block: `bright` when the block's `lit` state is
/// `true`, else 0. `default_lit` spells out the block's own default `lit` value
/// (`"true"` for campfires and redstone torches, `"false"` for redstone ore and
/// the furnace family), so a bare id evaluates to the state vanilla would place.
fn lit(name: &str, default_lit: &str, bright: u8) -> u8 {
    if prop(name, "lit", default_lit) == "true" {
        bright
    } else {
        0
    }
}

/// Whether a block id lets light pass (for the flood estimate). Full opaque rock
/// and masonry block light; air, water, glass, small non-full blocks and plants
/// pass it. An id absent from the world's block map is air → passes. Unknown
/// blocks are treated as opaque (conservative — never overestimates light),
/// matching the cave-generator's estimator.
///
/// ## Two halves, and the first is not this module's
///
/// **Every cell a body can occupy passes light**, and which cells those are is
/// decided by the one collision table, [`delvewright_dsl::blockshape::collision_class`],
/// the same answer [`crate::compiler::assembled::occupancy_of`] builds the nav
/// model from. So a block nav leaves walkable — air, a thin decoration, a
/// no-collision plant or fixture, a fence gate — is light-passing here by
/// construction, and a class the collision table gains later is light-passing
/// the day it is added. A **fluid** cell passes too: water and lava are lit
/// volumes, whatever a body does in them.
///
/// Why it has to be one rule: the conservative-opaque default is safe for a
/// block nav also treats as impassable — over-blocking light can only make
/// `DW0210`/`DW0211` stricter. It is not safe for a cell a body walks through:
/// that cell is measured at light 0 while the game lights it, a `DW0210` no
/// relighting can clear. A second list of walkable ids kept here went stale
/// against the collision table (signs, banners, buttons, levers, rails,
/// redstone dust, `light`, `structure_void` and several torch variants were
/// walkable and opaque), so the list is gone. `every_nav_passable_block_passes_light`
/// asserts the implication over every block the pinned registry names.
///
/// The second half is read from the pinned jar: a block a body **cannot**
/// occupy passes light exactly when the game's own light engine lets light
/// through it as it lets light through air — `getLightBlock()` 0 (block light
/// loses one a step, and sky light falls through it undiminished, as the
/// model's sky column takes it) and no `useShapeForLightOcclusion()` (a slab, a
/// stair and a snow layer stop light at the faces their shape covers, which a
/// cell that passes or stops whole cannot state). Anything else stops light
/// here: tinted glass and every full opaque cube (`getLightBlock()` 15), and,
/// on the side that under-measures, leaves, ice and a waterlogged block
/// (`getLightBlock()` 1, which dims sky light the model's column would carry
/// whole) and the shaped blocks. Glass, panes, bars, chains, lanterns, fences,
/// walls, doors and trapdoors pass. Read from
/// [`delvewright_dsl::blockshape::light_block`], the table
/// `tools/maintenance/dump-block-light.py` measures inside the pinned server
/// jar, and from no list here; a block the table does not hold stops light.
/// `every_light_passing_state_passes_light_in_the_pinned_jar` holds both halves
/// to the table over every state the pinned registry names.
pub fn passes_light(name: &str) -> bool {
    use delvewright_dsl::blockshape::{Collision, collision_class, light_block};
    match collision_class(name) {
        Collision::Air | Collision::Thin(_) | Collision::OpensByHand | Collision::Fluid => true,
        // A climbable is a cell a body is in (spec-0099), so it must pass light
        // or a player holding on a ladder is measured at light 0.
        Collision::Climbable => true,
        Collision::TallBarrier
        | Collision::PartialFloor(_)
        | Collision::FullCube
        | Collision::Tips => {
            light_block(name).is_some_and(|l| l.light_block == 0 && !l.shape_occludes)
        }
    }
}

// ---------------------------------------------------------------------------
// Assembled light model
// ---------------------------------------------------------------------------

/// A per-cell block-name model of the assembled world (spec-0010), built exactly
/// like the nav occupancy model — placed structures + solver seals + gate clears —
/// but keeping block *identity* so opacity and emission can be evaluated. Cells
/// absent from `blocks` are air.
pub struct LightModel {
    /// Non-air cells → block id: the assembled world's map, shared, plus the
    /// fixtures this model has placed.
    blocks: crate::compiler::cellset::CellMap<crate::compiler::blockstate::BlockState>,
    /// Inclusive world AABB of all cells (for the sky-column scan).
    min: [i32; 3],
    max: [i32; 3],
}

/// The inclusive box `cells` occupy, or the unit box at the origin when there
/// are none.
fn occupied_box(cells: impl Iterator<Item = [i32; 3]>) -> ([i32; 3], [i32; 3]) {
    let mut min = [i32::MAX; 3];
    let mut max = [i32::MIN; 3];
    let mut any = false;
    for c in cells {
        any = true;
        for a in 0..3 {
            min[a] = min[a].min(c[a]);
            max[a] = max[a].max(c[a]);
        }
    }
    if any {
        (min, max)
    } else {
        ([0, 0, 0], [0, 0, 0])
    }
}

impl LightModel {
    /// Build the assembled light model from the shared gravity-settled
    /// assembled-world model ([`crate::compiler::assembled`]): placed pieces, solver seals,
    /// gate clears, and unsupported falling blocks settled. Relight
    /// therefore evaluates opacity/emission over the same world the game assembles,
    /// so a `sand` floor that fell into the void is air here, not phantom rock.
    pub fn from_plan(plan: &Plan, structures: &BTreeMap<String, Vec<u8>>) -> Self {
        Self::from_shared(std::sync::Arc::new(
            crate::compiler::assembled::assembled_blocks(plan, structures),
        ))
    }

    /// Build directly from a cell→block map (test entry point; no plan needed),
    /// over the box the given cells occupy.
    pub fn from_blocks(blocks: BTreeMap<[i32; 3], String>) -> Self {
        let (min, max) = occupied_box(blocks.keys().copied());
        LightModel::from_blocks_within(blocks, min, max)
    }

    /// Build from a cell→block map over an **explicitly stated** box.
    ///
    /// [`Self::from_blocks`] infers the box from the cells it was handed, which
    /// is right when those cells ARE the world. A caller measuring one piece in
    /// isolation knows something the cell map cannot say: the piece stands in
    /// open air, so the sky reaches the cells *beside* it as well as the cells
    /// above it. Stating a box larger than the piece is how that is expressed —
    /// the extra cells are absent, therefore air, therefore sky-open, and sky
    /// light floods inward through every opening exactly as it does in the game.
    ///
    /// Inferring the box instead is what makes a roofed-but-open building read
    /// pitch dark: every one of its cells has a roof above it, none is sky-open,
    /// and the daylight that reaches it in the game arrives from the side.
    pub fn from_blocks_within(
        blocks: BTreeMap<[i32; 3], String>,
        min: [i32; 3],
        max: [i32; 3],
    ) -> Self {
        LightModel {
            blocks: crate::compiler::blockstate::interned(blocks).into(),
            min,
            max,
        }
    }

    /// [`Self::from_blocks`] over a shared map, without copying it; the box is
    /// the one its cells occupy.
    pub fn from_shared(blocks: std::sync::Arc<crate::compiler::blockstate::BlockMap>) -> Self {
        let (min, max) = occupied_box(blocks.keys());
        LightModel {
            blocks: crate::compiler::cellset::CellMap::from_shared(blocks),
            min,
            max,
        }
    }

    /// The block id at a cell (`"minecraft:air"` if absent).
    fn block_at(&self, c: [i32; 3]) -> &str {
        self.blocks
            .get(&c)
            .map(|s| s.as_str())
            .unwrap_or("minecraft:air")
    }

    /// Whether a cell lets light pass (air or a light-passing block).
    fn passes(&self, c: [i32; 3]) -> bool {
        match self.blocks.get(&c) {
            None => true,
            Some(name) => passes_light(name),
        }
    }

    /// Whether a cell is opaque (blocks both block light and sky light).
    fn opaque(&self, c: [i32; 3]) -> bool {
        !self.passes(c)
    }

    /// Whether a cell has open sky above it: no opaque block anywhere in its
    /// column from just above it to the top of the world AABB (cells above the
    /// AABB are open sky). Geometric — the sky-exposure test (spec-0010).
    ///
    /// Public because the daylight-burn proof ([`crate::compiler::daylight`], `DW0496`)
    /// asks the same question of the same assembled world: "the sky is above this
    /// cell" must have exactly one definition in the compiler, or the light model
    /// and the burn model can disagree about the same roof.
    pub fn sky_open(&self, c: [i32; 3]) -> bool {
        let mut y = c[1] + 1;
        while y <= self.max[1] {
            if self.opaque([c[0], y, c[2]]) {
                return false;
            }
            y += 1;
        }
        true
    }

    /// The inclusive box the light field covers: the model's box and the layer
    /// of air directly above it.
    ///
    /// Nothing is above the box, so that layer is open air under the sky, and it
    /// holds the cell a body stands in on the tallest block. The faces below and
    /// beside the box need no such layer: a standing cell is directly above its
    /// floor, which is inside the box.
    fn field_box(&self) -> ([i32; 3], [i32; 3]) {
        let mut max = self.max;
        max[1] += 1;
        (self.min, max)
    }

    /// Place / replace a block at a cell (relight fixture emission).
    fn set(&mut self, c: [i32; 3], block: &str) {
        self.blocks
            .insert(c, crate::compiler::blockstate::BlockState::new(block));
    }

    /// Flood the assembled light field and return per-cell light within the
    /// [`Self::field_box`].
    /// Block light is seeded at every emitter; sky light is seeded at every
    /// sky-open light-passing cell at `effective_sky`. Both propagate −1 per step
    /// through light-passing cells; a cell's value is the max reached. A seed cell
    /// may itself be opaque (a glowstone/shroomlight block) — it still lights its
    /// passing neighbours.
    ///
    /// Public because it is the compiler's ONE light flood, and `delvec prefab`'s
    /// per-piece probe asks the same question of a single prefab. A second copy
    /// of it is what shipped a probe with no sky term at all.
    ///
    /// The work is done by [`LightField`], which is the same field in a dense,
    /// index-addressed form; this entry point exists for callers that want one
    /// measurement and a map to read it out of.
    pub fn flood(&self, effective_sky: u8) -> BTreeMap<[i32; 3], u8> {
        LightField::new(self, effective_sky).clone_map()
    }
}

/// **The two light arrays a chunk stores** (spec-0112 §5.6), as the engine's one
/// flood computes them: the sky term seeded at 15 at every sky-open
/// light-passing cell with no emitter lit, and the block term seeded at every
/// emitter with the sky dark — the two terms [`LightModel::flood`] takes the
/// maximum of. Dense over the box they were computed over.
pub struct LightArrays {
    sky: LightField,
    block: LightField,
}

impl LightArrays {
    /// Flood both terms over the inclusive box `min..=max` holding `cells`
    /// (every other cell of the box is air). Nothing outside the box exists, so
    /// its top face is open sky.
    pub fn over<'c>(
        min: [i32; 3],
        max: [i32; 3],
        cells: impl Iterator<Item = ([i32; 3], &'c str)> + Clone,
    ) -> LightArrays {
        LightArrays {
            sky: LightField::over(min, max, 15, false, cells.clone()),
            block: LightField::over(min, max, 0, true, cells),
        }
    }

    /// The sky light at a cell (15 above the box, where nothing stands; 0
    /// beside or under it).
    pub fn sky(&self, c: [i32; 3]) -> u8 {
        if self.sky.holds(c) {
            self.sky.light_at(c)
        } else if c[1] > self.sky.max[1] {
            15
        } else {
            0
        }
    }

    /// The block light at a cell (0 outside the box).
    pub fn block(&self, c: [i32; 3]) -> u8 {
        self.block.light_at(c)
    }
}

// ---------------------------------------------------------------------------
// The flooded field, densely
// ---------------------------------------------------------------------------

/// Bit: this cell lets light pass ([`passes_light`]).
const P_PASSES: u8 = 0b1000_0000;
/// Bit: this cell has open sky above it ([`LightModel::sky_open`]).
const P_SKY: u8 = 0b0100_0000;
/// Mask: the cell's block-light emission ([`emission`], 0..=15).
const P_EMISSION: u8 = 0b0000_1111;

/// The flooded light field of a [`LightModel`], **densely indexed** over the
/// model's [`LightModel::field_box`].
///
/// # Why this exists rather than a map
///
/// A [`LightModel`] answers every question about a cell by looking a
/// `BTreeMap<[i32; 3], String>` up and reading the block id out of it, and the
/// relight pass asks those questions a great many times: once per cell of the
/// whole AABB to seed the flood, once per column step to decide whether the sky
/// reaches a cell, and once more per cell visited by the frontier — and then the
/// whole flood again for every fixture it places. The comparisons are string
/// comparisons and the lookups are tree descents, so a map of a million cells
/// costs a hundred million of them to light once, and a build of the metrics gym
/// spent better than 99% of its wall clock inside exactly that.
///
/// Nothing about the *answers* changes here. Two things about the questions do:
///
/// 1. Everything the flood needs to know about a cell is **three facts and a
///    number** — does light pass through it, is the sky above it, what does it
///    emit — so each cell is one byte, resolved from its block id once when the
///    field is built and never looked up again. A cell's byte is found by
///    arithmetic on its coordinates rather than by descending a tree.
/// 2. Light only ever **increases** when a fixture is placed into a cell whose
///    passability the fixture does not change, so the field after such a
///    placement is the old field with one brighter source flooded into it. That
///    is the [`Self::set`] fast path; a placement that changes passability (a
///    `shroomlight` written over a pane of glass, say) cannot use it and floods
///    the field again from nothing.
///
/// # The border
///
/// The array is padded by one cell on every face, and the padding is
/// permanently non-passing: light does not flow out of the field box, and
/// that is expressed as data, so the frontier walk needs no bounds test at all.
struct LightField {
    /// The field box, inclusive: every cell outside it is non-passing and dark.
    min: [i32; 3],
    max: [i32; 3],
    /// Effective sky light at a sky-open cell, as [`LightModel::flood`] takes it.
    sky: u8,
    /// Whether a block's emission seeds the flood (`false` for a sky-only field).
    emit: bool,
    /// The section grid covering the box: `slo` is the section of `min`, and
    /// `sdim` counts sections along each axis.
    slo: [i32; 3],
    sdim: [usize; 3],
    /// Per section: [`P_PASSES`] | [`P_SKY`] | [`P_EMISSION`] per cell, a
    /// uniform byte where every cell of the section reads alike.
    prop: Vec<Sec>,
    /// Per section: the flooded light value per cell, likewise.
    light: Vec<Sec>,
}

/// One section of a per-cell byte field (ADR-0037 §2): a single byte where
/// every cell reads alike — the sky over open ground, the dark under it, the
/// air of a lit room's middle — and 4,096 bytes otherwise.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Sec {
    Uniform(u8),
    Dense(Box<[u8; SEC_CELLS]>),
}

/// A section's side, in cells; its cells; the padded scratch side a visit
/// floods (the section and one ring of its neighbours' cells).
const SEC_SIDE: usize = 16;
const SEC_CELLS: usize = SEC_SIDE * SEC_SIDE * SEC_SIDE;
const PAD: usize = SEC_SIDE + 2;
const PAD_CELLS: usize = PAD * PAD * PAD;
/// Scratch strides: `x` by `PAD * PAD`, `y` by `PAD`, `z` by 1.
const SX: usize = PAD * PAD;
const SY: usize = PAD;

impl Sec {
    #[inline]
    fn get(&self, at: usize) -> u8 {
        match self {
            Sec::Uniform(v) => *v,
            Sec::Dense(a) => a[at],
        }
    }

    /// The section as a dense array, materialised from a uniform one.
    fn dense(&mut self) -> &mut [u8; SEC_CELLS] {
        if let Sec::Uniform(v) = *self {
            *self = Sec::Dense(Box::new([v; SEC_CELLS]));
        }
        match self {
            Sec::Dense(a) => a,
            Sec::Uniform(_) => unreachable!("materialised above"),
        }
    }

    /// Fold a dense section every cell of which reads alike back to one byte.
    fn compact(&mut self) {
        if let Sec::Dense(a) = self {
            let v = a[0];
            if a.iter().all(|b| *b == v) {
                *self = Sec::Uniform(v);
            }
        }
    }

    /// Bytes this section holds.
    #[cfg(test)]
    fn bytes(&self) -> usize {
        match self {
            Sec::Uniform(_) => 1,
            Sec::Dense(_) => SEC_CELLS,
        }
    }
}

/// A cell's index within its section: `x` leading, then `y`, then `z`.
#[inline]
fn local(c: [i32; 3]) -> usize {
    let lx = c[0].rem_euclid(SEC_SIDE as i32) as usize;
    let ly = c[1].rem_euclid(SEC_SIDE as i32) as usize;
    let lz = c[2].rem_euclid(SEC_SIDE as i32) as usize;
    (lx * SEC_SIDE + ly) * SEC_SIDE + lz
}

/// The padded scratch index of local coordinates `(lx, ly, lz)`, each in
/// `-1..=16` (`-1` and `16` are the neighbours' ring).
#[inline]
fn pad_index(lx: isize, ly: isize, lz: isize) -> usize {
    ((lx + 1) as usize) * SX + ((ly + 1) as usize) * SY + (lz + 1) as usize
}

impl LightField {
    /// Build and flood the field of `model` under `effective_sky`.
    fn new(model: &LightModel, effective_sky: u8) -> Self {
        let (min, max) = model.field_box();
        Self::over(
            min,
            max,
            effective_sky,
            true,
            model.blocks.iter().map(|(c, b)| (c, b.as_str())),
        )
    }

    /// Build and flood the field over the inclusive box `min..=max` holding
    /// `cells` (every other cell is air), under `effective_sky`, with the
    /// emitters' block light seeded when `emit` holds.
    fn over<'c>(
        min: [i32; 3],
        max: [i32; 3],
        effective_sky: u8,
        emit: bool,
        blocks: impl Iterator<Item = ([i32; 3], &'c str)>,
    ) -> Self {
        let side = SEC_SIDE as i32;
        let slo = [
            min[0].div_euclid(side),
            min[1].div_euclid(side),
            min[2].div_euclid(side),
        ];
        let shi = [
            max[0].div_euclid(side),
            max[1].div_euclid(side),
            max[2].div_euclid(side),
        ];
        let sdim = [0, 1, 2].map(|a| (shi[a] - slo[a] + 1) as usize);
        let n = sdim[0] * sdim[1] * sdim[2];
        let mut f = LightField {
            min,
            max,
            sky: effective_sky,
            emit,
            slo,
            sdim,
            // Every cell starts as air — passing, emitting nothing; the sky
            // flag is computed below.
            prop: vec![Sec::Uniform(P_PASSES); n],
            light: vec![Sec::Uniform(0); n],
        };
        // A section the box cuts: its cells outside the box are non-passing.
        for s in 0..n {
            let (lo, hi) = f.section_box(s);
            if (0..3).any(|a| lo[a] < min[a] || hi[a] > max[a]) {
                let d = f.prop[s].dense();
                for x in lo[0]..=hi[0] {
                    for y in lo[1]..=hi[1] {
                        for z in lo[2]..=hi[2] {
                            let c = [x, y, z];
                            if (0..3).any(|a| c[a] < min[a] || c[a] > max[a]) {
                                d[local(c)] = 0;
                            }
                        }
                    }
                }
            }
        }
        // Resolve each DISTINCT block id once. The assembled world is overwhelmingly
        // repeated ids, and `emission`/`passes_light` are a pair of string matches.
        // Keyed by the text's address and length: one interned state is one
        // key, and two keys never name different texts (a text that is not
        // interned only resolves again).
        let mut resolved: std::collections::HashMap<(usize, usize), u8> =
            std::collections::HashMap::new();
        for (c, name) in blocks {
            let Some(s) = f.section_of(c) else { continue };
            let packed = *resolved
                .entry((name.as_ptr() as usize, name.len()))
                .or_insert_with(|| {
                    let p = Self::pack(name);
                    if emit { p } else { p & !P_EMISSION }
                });
            f.prop[s].dense()[local(c)] = packed;
        }
        for s in 0..n {
            f.prop[s].compact();
        }
        f.compute_sky();
        f.flood();
        f
    }

    /// The section index of `c`, or `None` outside the field box.
    #[inline]
    fn section_of(&self, c: [i32; 3]) -> Option<usize> {
        if (0..3).any(|a| c[a] < self.min[a] || c[a] > self.max[a]) {
            return None;
        }
        let side = SEC_SIDE as i32;
        let sx = (c[0].div_euclid(side) - self.slo[0]) as usize;
        let sy = (c[1].div_euclid(side) - self.slo[1]) as usize;
        let sz = (c[2].div_euclid(side) - self.slo[2]) as usize;
        Some((sx * self.sdim[1] + sy) * self.sdim[2] + sz)
    }

    /// The section coordinates of section index `s`.
    #[inline]
    fn section_at(&self, s: usize) -> [i32; 3] {
        let sz = s % self.sdim[2];
        let rest = s / self.sdim[2];
        let sy = rest % self.sdim[1];
        let sx = rest / self.sdim[1];
        [
            self.slo[0] + sx as i32,
            self.slo[1] + sy as i32,
            self.slo[2] + sz as i32,
        ]
    }

    /// The inclusive cell box of section `s` (the whole section, box or not).
    fn section_box(&self, s: usize) -> ([i32; 3], [i32; 3]) {
        let k = self.section_at(s);
        let side = SEC_SIDE as i32;
        let lo = [k[0] * side, k[1] * side, k[2] * side];
        (lo, [lo[0] + side - 1, lo[1] + side - 1, lo[2] + side - 1])
    }

    /// The section index of the neighbour of `s` one step along axis `a`
    /// (`0..3`) in direction `d` (`-1` or `1`), or `None` off the grid.
    fn neighbour(&self, s: usize, a: usize, d: i32) -> Option<usize> {
        let mut k = self.section_at(s);
        k[a] += d;
        let i = (k[a] - self.slo[a]) as i64;
        if i < 0 || i >= self.sdim[a] as i64 {
            return None;
        }
        let sx = (k[0] - self.slo[0]) as usize;
        let sy = (k[1] - self.slo[1]) as usize;
        let sz = (k[2] - self.slo[2]) as usize;
        Some((sx * self.sdim[1] + sy) * self.sdim[2] + sz)
    }

    fn pack(block: &str) -> u8 {
        let e = emission(block);
        debug_assert!(e <= 15, "block light is 0..=15; `{block}` measured {e}");
        let mut p = e & P_EMISSION;
        if passes_light(block) {
            p |= P_PASSES;
        }
        p
    }

    /// The sky term: one top-down sweep per cell column, over each column of
    /// sections (column-local: nothing crosses a column).
    fn compute_sky(&mut self) {
        for sx in 0..self.sdim[0] {
            for sz in 0..self.sdim[2] {
                self.compute_sky_column(sx, sz);
            }
        }
    }

    /// The sky flags of one section column `(sx, sz)` of the grid.
    fn compute_sky_column(&mut self, sx: usize, sz: usize) {
        // Above the box is open sky.
        let mut open = [true; SEC_SIDE * SEC_SIDE];
        for sy in (0..self.sdim[1]).rev() {
            let s = (sx * self.sdim[1] + sy) * self.sdim[2] + sz;
            let base_y = (self.slo[1] + sy as i32) * SEC_SIDE as i32;
            let d = self.prop[s].dense();
            for ly in (0..SEC_SIDE).rev() {
                // A cell over the box is open sky, not a blocker: its
                // non-passing byte is the box's wall, which the sweep starts
                // under.
                if base_y + ly as i32 > self.max[1] {
                    continue;
                }
                for lx in 0..SEC_SIDE {
                    for lz in 0..SEC_SIDE {
                        let i = (lx * SEC_SIDE + ly) * SEC_SIDE + lz;
                        let col = lx * SEC_SIDE + lz;
                        if open[col] {
                            d[i] |= P_SKY;
                        } else {
                            d[i] &= !P_SKY;
                        }
                        if d[i] & P_PASSES == 0 {
                            open[col] = false;
                        }
                    }
                }
            }
            self.prop[s].compact();
        }
    }

    #[inline]
    fn seed_of(&self, p: u8) -> u8 {
        let mut seed = p & P_EMISSION;
        if self.sky > 0 && p & P_PASSES != 0 && p & P_SKY != 0 {
            seed = seed.max(self.sky);
        }
        seed
    }

    /// Flood the whole field from nothing: every section visited, and every
    /// section a neighbour brightened visited again, to the fixpoint
    /// (ADR-0037 §2). The field is the pointwise maximum over every seed of
    /// `seed − distance`, so the fixpoint is the one field whatever the order.
    fn flood(&mut self) {
        for l in &mut self.light {
            *l = Sec::Uniform(0);
        }
        let queue: std::collections::BTreeSet<usize> = (0..self.light.len()).collect();
        self.settle(queue);
    }

    /// Visit every queued section until none is queued.
    fn settle(&mut self, mut queue: std::collections::BTreeSet<usize>) {
        let mut scratch = Scratch::new();
        while let Some(s) = queue.pop_first() {
            for n in self.visit(s, &mut scratch) {
                queue.insert(n);
            }
        }
    }

    /// Flood section `s` over the light its neighbours' face cells hold and
    /// its own seeds; the neighbours whose face cells it brightened, which
    /// are to be visited again.
    fn visit(&mut self, s: usize, sc: &mut Scratch) -> Vec<usize> {
        let r = 0..SEC_SIDE as isize;
        // The section's own cells, then the six faces of the ring.
        for lx in r.clone() {
            for ly in r.clone() {
                for lz in r.clone() {
                    let at = ((lx as usize) * SEC_SIDE + ly as usize) * SEC_SIDE + lz as usize;
                    let i = pad_index(lx, ly, lz);
                    let p = self.prop[s].get(at);
                    sc.prop[i] = p;
                    sc.light[i] = self.light[s].get(at).max(self.seed_of(p));
                }
            }
        }
        let mut faces: [Option<usize>; 6] = [None; 6];
        for (f, (a, d)) in [(0, -1), (0, 1), (1, -1), (1, 1), (2, -1), (2, 1)]
            .into_iter()
            .enumerate()
        {
            faces[f] = self.neighbour(s, a, d);
            let fixed: isize = if d < 0 { -1 } else { SEC_SIDE as isize };
            let near: isize = if d < 0 { SEC_SIDE as isize - 1 } else { 0 };
            for u in r.clone() {
                for v in r.clone() {
                    let (lx, ly, lz) = match a {
                        0 => (fixed, u, v),
                        1 => (u, fixed, v),
                        _ => (u, v, fixed),
                    };
                    let i = pad_index(lx, ly, lz);
                    match faces[f] {
                        Some(n) => {
                            // The neighbour's cell on the shared face.
                            let (nx, ny, nz) = match a {
                                0 => (near, u, v),
                                1 => (u, near, v),
                                _ => (u, v, near),
                            };
                            let at =
                                ((nx as usize) * SEC_SIDE + ny as usize) * SEC_SIDE + nz as usize;
                            sc.prop[i] = self.prop[n].get(at);
                            sc.light[i] = self.light[n].get(at);
                        }
                        None => {
                            sc.prop[i] = 0;
                            sc.light[i] = 0;
                        }
                    }
                    sc.before[i] = sc.light[i];
                }
            }
        }
        sc.drain();
        // Store what changed; say which neighbours' faces were brightened.
        let mut changed = false;
        for lx in r.clone() {
            for ly in r.clone() {
                for lz in r.clone() {
                    let at = ((lx as usize) * SEC_SIDE + ly as usize) * SEC_SIDE + lz as usize;
                    let l = sc.light[pad_index(lx, ly, lz)];
                    if l != self.light[s].get(at) {
                        if !changed {
                            changed = true;
                        }
                        self.light[s].dense()[at] = l;
                    }
                }
            }
        }
        if changed {
            self.light[s].compact();
        }
        let mut again = Vec::new();
        for (f, (a, d)) in [(0, -1), (0, 1), (1, -1), (1, 1), (2, -1), (2, 1)]
            .into_iter()
            .enumerate()
        {
            let Some(n) = faces[f] else { continue };
            let fixed: isize = if d < 0 { -1 } else { SEC_SIDE as isize };
            let brighter = r.clone().any(|u| {
                r.clone().any(|v| {
                    let (lx, ly, lz) = match a {
                        0 => (fixed, u, v),
                        1 => (u, fixed, v),
                        _ => (u, v, fixed),
                    };
                    let i = pad_index(lx, ly, lz);
                    sc.light[i] > sc.before[i]
                })
            });
            if brighter {
                again.push(n);
            }
        }
        again
    }

    /// The flooded light at `c` (0 outside the box).
    fn light_at(&self, c: [i32; 3]) -> u8 {
        match self.section_of(c) {
            Some(s) => self.light[s].get(local(c)),
            None => 0,
        }
    }

    /// Whether `c` lies in the field box.
    fn holds(&self, c: [i32; 3]) -> bool {
        self.section_of(c).is_some()
    }

    fn set(&mut self, c: [i32; 3], block: &str) {
        let Some(s) = self.section_of(c) else { return };
        let at = local(c);
        let old = self.prop[s].get(at);
        let packed = Self::pack(block);
        let packed = if self.emit {
            packed
        } else {
            packed & !P_EMISSION
        };
        let new = packed | (old & P_SKY);
        self.prop[s].dense()[at] = new;
        self.prop[s].compact();
        if old & P_PASSES == new & P_PASSES && new & P_EMISSION >= old & P_EMISSION {
            // Light only rises: seed the cell and let the rise spread.
            let seed = self.seed_of(new);
            if seed > self.light[s].get(at) {
                self.light[s].dense()[at] = seed;
                self.light[s].compact();
                let mut queue = std::collections::BTreeSet::new();
                queue.insert(s);
                self.settle(queue);
            }
        } else {
            let k = self.section_at(s);
            self.compute_sky_column((k[0] - self.slo[0]) as usize, (k[2] - self.slo[2]) as usize);
            self.flood();
        }
    }

    /// Bytes the field holds: every section's property and light bytes.
    #[cfg(test)]
    fn bytes(&self) -> usize {
        self.prop
            .iter()
            .chain(self.light.iter())
            .map(Sec::bytes)
            .sum()
    }

    fn clone_map(&self) -> BTreeMap<[i32; 3], u8> {
        let mut out = BTreeMap::new();
        for s in 0..self.light.len() {
            if let Sec::Uniform(0) = self.light[s] {
                continue;
            }
            let (lo, hi) = self.section_box(s);
            for x in lo[0].max(self.min[0])..=hi[0].min(self.max[0]) {
                for y in lo[1].max(self.min[1])..=hi[1].min(self.max[1]) {
                    for z in lo[2].max(self.min[2])..=hi[2].min(self.max[2]) {
                        let c = [x, y, z];
                        let l = self.light[s].get(local(c));
                        if l > 0 {
                            out.insert(c, l);
                        }
                    }
                }
            }
        }
        out
    }
}

/// One visit's scratch: the section and the ring of its neighbours' cells,
/// flooded densely as the whole field once was.
struct Scratch {
    prop: Vec<u8>,
    light: Vec<u8>,
    /// The ring's light as loaded, to see which faces a visit brightened.
    before: Vec<u8>,
    buckets: [Vec<u32>; 16],
}

impl Scratch {
    fn new() -> Scratch {
        Scratch {
            prop: vec![0; PAD_CELLS],
            light: vec![0; PAD_CELLS],
            before: vec![0; PAD_CELLS],
            buckets: Default::default(),
        }
    }

    /// Whether padded index `i` is one of the section's own cells.
    #[inline]
    fn own(i: usize) -> bool {
        let x = i / SX;
        let y = (i / SY) % PAD;
        let z = i % PAD;
        (1..=SEC_SIDE).contains(&x) && (1..=SEC_SIDE).contains(&y) && (1..=SEC_SIDE).contains(&z)
    }

    /// The bucketed walk of the dense field, over the section: every lit cell
    /// (its own and the ring's) is a source; a value of 1 lights nothing, so
    /// the walk stops at 2. A ring cell pushes into the section only; the
    /// ring's own neighbours belong to the sections that hold them.
    fn drain(&mut self) {
        for b in &mut self.buckets {
            b.clear();
        }
        for i in 0..PAD_CELLS {
            let l = self.light[i];
            if l > 1 {
                self.buckets[l as usize].push(i as u32);
            }
        }
        let steps = [
            SX as isize,
            -(SX as isize),
            SY as isize,
            -(SY as isize),
            1isize,
            -1,
        ];
        for l in (2..=15usize).rev() {
            let cur = std::mem::take(&mut self.buckets[l]);
            let nl = (l - 1) as u8;
            for &i in &cur {
                let i = i as usize;
                if self.light[i] as usize != l {
                    continue;
                }
                let from_own = Self::own(i);
                for s in steps {
                    let Some(j) = i.checked_add_signed(s) else {
                        continue;
                    };
                    if j >= PAD_CELLS {
                        continue;
                    }
                    // A step off the padded cube's edge wraps a coordinate;
                    // such a `j` is never a face neighbour of `i`.
                    if !Self::adjacent(i, j) {
                        continue;
                    }
                    if !from_own && !Self::own(j) {
                        continue;
                    }
                    if self.prop[j] & P_PASSES == 0 || self.light[j] >= nl {
                        continue;
                    }
                    self.light[j] = nl;
                    self.buckets[nl as usize].push(j as u32);
                }
            }
        }
    }

    /// Whether padded indices `i` and `j` are face neighbours.
    #[inline]
    fn adjacent(i: usize, j: usize) -> bool {
        let (xi, yi, zi) = (i / SX, (i / SY) % PAD, i % PAD);
        let (xj, yj, zj) = (j / SX, (j / SY) % PAD, j % PAD);
        xi.abs_diff(xj) + yi.abs_diff(yj) + zi.abs_diff(zj) == 1
    }
}

// ---------------------------------------------------------------------------
// Sky attenuation constants (per declared time × weather)
// ---------------------------------------------------------------------------

/// **The sky light this engine judges at a `daytime` tick** (spec-0081 §5.1): 15
/// on the day plateau of the pinned `gameplay/sky_light_level` track (where it
/// reads exactly 1.0), and 4 — the night plateau — everywhere else. A twilight is
/// judged as night: the conservative direction, and the rule the six keywords
/// already followed (`day`/`noon` 15; `dusk`, `night`, `midnight`, `dawn` 4).
/// Reading the track's own value would raise `dusk` to 14 and `night`/`dawn` to
/// 8 — a loosening of `DW0210` this engine does not make.
pub fn sky_base_judged(daytime: i64) -> u8 {
    if delvewright_dsl::celestial::sky_light_factor(daytime) >= 1.0 {
        15
    } else {
        4
    }
}

/// The game's own sky light at a `daytime` tick: 15 × the pinned track,
/// rounded — printed beside the judged value so a creator sees the margin.
pub fn sky_light_game(daytime: i64) -> u8 {
    (15.0 * delvewright_dsl::celestial::sky_light_factor(daytime)).round() as u8
}

/// Effective sky light at a fully sky-open cell for a `(time, weather)` state.
///
/// **1.21.11 baseline verified live** (delvewright itzg VANILLA, 2026-07-31): at a
/// fully sky-open cell the *stored* sky light is 15 in every time/weather state
/// (`advance_time`/`advance_weather false` keeps the geometric value constant),
/// and all four `time set` keywords + all three `weather` states apply cleanly.
/// The *effective* (time-attenuated) brightness a player and mob-spawn logic see —
/// `skyLight − skyDarken` in `getMaxLocalRawBrightness` — is not directly
/// command-readable (the `location_check` light predicate exposes only the stored
/// value), so the per-state attenuation below follows the documented vanilla
/// `getSkyDarken` surface model, applied **conservatively** (it never overestimates
/// brightness):
///
/// | time \ weather | clear | rain | thunder |
/// |----------------|-------|------|---------|
/// | noon / day     | 15    | 12   | 7       |
/// | night / midnight | 4   | 4    | 4       |
///
/// Rationale: full daylight (noon/day, clear) is 15; a clear-night surface sits at
/// the vanilla floor of 4 (the value that lets hostile mobs spawn under open sky);
/// rain darkens daytime (skyDarken rises), thunder darkens it enough for daytime
/// hostile spawns (≤7). Weather darkening scales with the daylight factor (≈0 at
/// night), so night/midnight stay at their 4 floor regardless of weather.
pub fn effective_sky(time: WorldTime, weather: WorldWeather) -> u8 {
    let base = sky_base_judged(time.daytime_ticks());
    if base <= 4 {
        // Night floor: weather darkening is negligible at night.
        return base;
    }
    let atten: u8 = match weather {
        WorldWeather::Clear => 0,
        WorldWeather::Rain => 3,
        WorldWeather::Thunder => 8,
    };
    base.saturating_sub(atten)
}

/// The darkest effective sky light reachable in the campaign: the minimum of
/// [`effective_sky`] over the initial `(time, weather)` **and** every reachable
/// `set-time` / `set-weather` target (conservative — any declared switch counts).
/// Time and weather switch independently, so this is `effective_sky(darkest
/// reachable time, darkest reachable weather)`.
pub fn darkest_effective_sky(c: &Campaign) -> u8 {
    let (times, weathers) = reachable_time_weather(c);
    let mut darkest = 15u8;
    for &t in &times {
        for &w in &weathers {
            darkest = darkest.min(effective_sky(t, w));
        }
    }
    darkest
}

/// Every `(time, weather)` state the campaign can be in: the declared initial
/// state plus every reachable `set-time` / `set-weather` target, as two
/// independent sets (they switch independently).
///
/// The single scan behind both [`darkest_effective_sky`] (spec-0010's darkness
/// gate, which takes the worst of them) and `DW0496` ([`crate::compiler::daylight`],
/// which meets every one of them at a beat with no place in the quest DAG). One
/// reader of the campaign's clock, so the two proofs can never disagree about
/// what hours a delve reaches.
///
/// Times are collected **by clock** (spec-0081 §3.3): two spellings of one
/// clock are one state, kept under the first spelling the walk meets (the
/// world's, then the effect roots in their fixed order, then dialogue).
/// Deterministic (ADR-0006): ordered by clock, and weathers by their enum's
/// declaration order, never hash order.
pub fn reachable_time_weather(c: &Campaign) -> (Vec<WorldTime>, Vec<WorldWeather>) {
    let (clocks, weathers) = reachable_clocks(c);
    (clocks.into_iter().map(|(_, t)| t).collect(), weathers)
}

/// [`reachable_time_weather`] with each time's clock beside it, in clock order.
pub fn reachable_clocks(
    c: &Campaign,
) -> (Vec<(delvewright_dsl::Clock, WorldTime)>, Vec<WorldWeather>) {
    use delvewright_dsl::{Clock, TimeSite};
    let world = c.world.content.time;
    let mut times: BTreeMap<Clock, WorldTime> = BTreeMap::new();
    let mut weathers: BTreeSet<u8> = BTreeSet::new();
    let mut add_t = |t: WorldTime, site: TimeSite| {
        times.entry(t.clock(site, world)).or_insert(t);
    };
    let add_w = |w: WorldWeather, set: &mut BTreeSet<u8>| {
        set.insert(match w {
            WorldWeather::Clear => 0,
            WorldWeather::Rain => 1,
            WorldWeather::Thunder => 2,
        });
    };
    add_t(world, TimeSite::Sky);
    add_w(c.world.content.weather, &mut weathers);
    // Quest effects — every root, every depth. This scan hand-listed three of the
    // five roots AND was shallow, so a `set-time` inside a `sequence` step or an
    // `on_respawn` bundle was invisible to it. Under-reporting the reachable state
    // set is the direction that PASSES a delve that goes dark (spec-0010,
    // `DW0496`), which is why the shallow half mattered as much as the root half.
    delvewright_dsl::for_each_campaign_effect(c, &mut |_path, _site, e| {
        if let Some(t) = e.set_time() {
            add_t(t, TimeSite::Cut);
        }
        if let Some(w) = e.set_weather() {
            add_w(w, &mut weathers);
        }
    });
    // Dialogue effects. NOT a root: a `DialogueEffect::SetTime` / `SetWeather` is a
    // flat outcome of a conversation, in the dialogue vocabulary rather than the
    // quest one, so the root walk above does not and should not reach it. (What it
    // DOES reach in this stage is the `set-checkpoint` `on_respawn` bundle nested
    // inside one of these effects, which is quest-effect vocabulary.)
    for tree in &c.dialogue.content.dialogues {
        for node in &tree.nodes {
            for opt in &node.options {
                for e in &opt.effects {
                    if let Some(t) = e.set_time() {
                        add_t(t, TimeSite::Cut);
                    }
                    if let Some(w) = e.set_weather() {
                        add_w(w, &mut weathers);
                    }
                }
            }
        }
    }
    let weather_of = |d: u8| match d {
        0 => WorldWeather::Clear,
        1 => WorldWeather::Rain,
        _ => WorldWeather::Thunder,
    };
    (
        times.into_iter().collect(),
        weathers.into_iter().map(weather_of).collect(),
    )
}

// ---------------------------------------------------------------------------
// Night-vision mitigation (DSL v0.6 declaration)
// ---------------------------------------------------------------------------

/// Whether an area declares the `night-vision` darkness mitigation (DSL v0.6).
///
/// This is the **whole** night-vision signal. The pre-0.6 heuristic read a class
/// kit item's id or display *name* for `night_vision` / `night vision`, which
/// accepted a bare `minecraft:potion` renamed "Potion of Night Vision" — a water
/// bottle. `DW0210` passed while nothing in the shipped world granted night vision
/// (owner, island QA). The declaration is now both the gate's input and the thing
/// the compiler emits (`emit::night_vision_fns`), so the check cannot pass without
/// the feature existing.
///
/// It is also language-independent by construction: a declaration is not a
/// player-facing string, so `--lang` can never move the `DW0210` verdict (ADR-0006)
/// and no verdict has to be threaded around the localization pass any more.
pub fn area_night_vision(area: &delvewright_dsl::Area) -> bool {
    matches!(area.mitigation, Some(AreaMitigation::NightVision))
}

// ---------------------------------------------------------------------------
// Relight pass
// ---------------------------------------------------------------------------

/// Run the assembled-light + relight pass over the whole campaign (spec-0010).
///
/// For each area: measure reachable walkable cells under the darkest reachable sky
/// attenuation; if `lighting` is declared, greedily place fixtures until every
/// reachable walkable cell reaches `min_light` (or `DW0211`); otherwise gate on
/// measured darkness (`DW0210` unless a reachable cell is ≥ 3 or night-vision
/// mitigates). Never mutates the caller's inputs; returns placements + the
/// colliding-fixture cells for post-relight nav verification.
///
/// The night-vision mitigation is read **per area** from its `mitigation`
/// declaration ([`area_night_vision`]) — a schema field, never a player-facing
/// string — so the `DW0210` verdict is identical in every build language by
/// construction, with nothing to thread past the localization pass (ADR-0006).
pub fn relight(plan: &Plan, structures: &BTreeMap<String, Vec<u8>>) -> Relight {
    relight_over(
        plan,
        &crate::compiler::assembled::assemble(plan, structures),
    )
}

/// [`relight`] over an already-assembled (possibly **edited**) world model —
/// the spec-0017 re-entry point: after every edit batch, and for the final
/// build of an edited campaign, the relight pass runs over the edited geometry
/// instead of re-deriving the pristine assembly. Behavior-identical to
/// [`relight`] for an unedited world (both derive from the same
/// [`crate::compiler::assembled::Assembled`]).
pub fn relight_over(plan: &Plan, assembled: &crate::compiler::assembled::Assembled) -> Relight {
    relight_with(plan, assembled, &geometry_world(assembled), None)
}

/// The nav model of `assembled`'s geometry alone, with no campaign premise —
/// the world [`relight_with`] surveys (see the note there on why it declines
/// the premises). A caller that also needs the campaign's own world derives it
/// from this one with [`World::with_premises`] instead of classifying the
/// blocks a second time.
pub fn geometry_world(assembled: &crate::compiler::assembled::Assembled) -> World {
    World::from_occupancy(
        crate::compiler::assembled::occupancy_over(&assembled.blocks, &assembled.open_gates),
        crate::compiler::nav::Premises::geometry_only(),
    )
}

/// **The nav model of `assembled` with `relight`'s fixtures standing in it** —
/// the world every post-relight proof walks (spec-0010: verification re-runs
/// after placement).
///
/// A fixture is a block, so it is classified the way every block is: the map
/// with the placements written in goes through
/// [`crate::compiler::assembled::occupancy_over`], which reads the one collision
/// table ([`delvewright_dsl::blockshape::collision_class`]). A torch or a wall
/// torch adds nothing a body meets; a lantern is a floor at its measured height
/// whether it hangs or stands, and so is in the way of a body in its cell; a
/// campfire is what the table says it is. No fixture carries a flag of its own
/// saying whether it collides, so there is no second answer to drift from the
/// table's.
///
/// `geometry` is [`geometry_world`] of the same `assembled`, handed back under
/// `premises` when the pass placed nothing; `premises` are the campaign's
/// ([`crate::compiler::nav::Premises::of_plan`]), which the walked world states.
pub fn lit_world(
    assembled: &crate::compiler::assembled::Assembled,
    relight: &Relight,
    geometry: World,
    premises: crate::compiler::nav::Premises,
) -> World {
    lit_world_of(assembled, &relight.placements, geometry, premises)
}

/// [`lit_world`] with the fixtures `placements` standing in it.
pub fn lit_world_of(
    assembled: &crate::compiler::assembled::Assembled,
    placements: &[Placement],
    geometry: World,
    premises: crate::compiler::nav::Premises,
) -> World {
    if placements.is_empty() {
        return geometry.with_premises(premises);
    }
    let mut blocks = (*assembled.blocks).clone();
    for p in placements {
        blocks.insert(
            p.pos,
            crate::compiler::blockstate::BlockState::new(&p.block),
        );
    }
    World::from_occupancy(
        crate::compiler::assembled::occupancy_over(&blocks, &assembled.open_gates),
        premises,
    )
}

/// **The world the build's proofs walk, derived once**: the relight pass over
/// `assembled`, and the nav model of the same cells under the campaign's
/// premises ([`crate::compiler::nav::Premises::of_plan`]) with the pass's
/// fixtures standing in it ([`lit_world`]). The build and every reader of the
/// critical path take it through [`crate::compiler::holders::final_walk`],
/// which stands the holder stances in it; a view that stands a camera in the
/// build's world (`delvec frames --campaign`, `cameras`, `written-world`,
/// `edit`) takes it here.
pub fn final_world(
    plan: &Plan,
    assembled: &crate::compiler::assembled::Assembled,
) -> (World, Relight) {
    // The geometry is classified once: relight surveys it as it stands, and the
    // campaign's world is the same cells under the campaign's premises.
    let geometry = geometry_world(assembled);
    let relight = relight_with(plan, assembled, &geometry, None);
    let world = lit_world(
        assembled,
        &relight,
        geometry,
        crate::compiler::nav::Premises::of_plan(plan, assembled.gate_seals.clone()),
    );
    (world, relight)
}

/// **The world the build's proofs walk, as a derivation** (spec-0151 §2): the
/// fixture pass over `assembled` ([`place_fixtures`]), and the nav model of the
/// same cells under the campaign's premises with its fixtures standing in it.
/// It judges no darkness: [`judge_final_darkness`] does, over the same pass.
pub fn final_lit(plan: &Plan, assembled: &crate::compiler::assembled::Assembled) -> (World, Lit) {
    final_lit_with(plan, assembled, geometry_world(assembled))
}

/// [`final_lit`] over `geometry`, the [`geometry_world`] of `assembled` the
/// caller already holds.
pub fn final_lit_with(
    plan: &Plan,
    assembled: &crate::compiler::assembled::Assembled,
    geometry: World,
) -> (World, Lit) {
    let lit = place_fixtures(plan, assembled, &geometry, None);
    let world = lit_world_of(
        assembled,
        &lit.placements,
        geometry,
        crate::compiler::nav::Premises::of_plan(plan, assembled.gate_seals.clone()),
    );
    (world, lit)
}

/// **The darkness check over the build's world** (`DW0210`): [`judge_darkness`]
/// over the geometry of `assembled` and the fixture pass [`final_lit`] took.
pub fn judge_final_darkness(
    plan: &Plan,
    assembled: &crate::compiler::assembled::Assembled,
    lit: &Lit,
) -> (DarkBinding, Vec<Failure>) {
    let (binding, diagnostics, _) =
        judge_darkness(plan, assembled, &geometry_world(assembled), None, lit);
    (binding, diagnostics)
}

/// **The cells the `DW0210` survey judges in one area**: every standing state
/// of the reach graph from `starts`, snapped — or `DW1042` when the graph's
/// work passed `budget` (`None` in a build: the world's own ceiling,
/// [`crate::compiler::nav::Ceiling`]). A closure that
/// stopped at its budget is partial, and a survey over it judges a part of
/// the area and reports it as the whole: the cells it never reached read as
/// neither dark nor lit, and the binding counts what it happened to reach.
///
/// `since` is the world a batch of writes derived `nav` from: the survey of
/// that world, from the same starts, is taken first, and this one is charged
/// only what the batch changes ([`World::body_reach_snapped_since`]) — a
/// batch's re-check never pays for the whole island again.
pub(crate) fn surveyed_region(
    nav: &World,
    area: &str,
    starts: &[[i32; 3]],
    budget: Option<u64>,
    since: Option<&World>,
) -> Result<Surveyed, Failure> {
    let over = |reach: &crate::compiler::nav::Reach, budget: u64, which: &str| Failure {
        code: crate::compiler::nav::DW_REACH_BUDGET,
        message: format!(
            "the darkness survey (`DW0210`) of `{area}`{which} reads a reach graph whose work \
             passed its ceiling: {} launch state(s) simulated and {} template arc(s) credited, \
             {} of that work taken unchanged from the world the batch was written over, {} \
             charged, past the ceiling of {budget}. The ceiling is the world's own size — {} \
             cell(s) of the window a body could rest in, each charged at most {} launch(es) — \
             and a closure flies each node's launches once, so a closure past it charged some \
             launch twice. The survey is refused rather than taken over a partial graph — a \
             cell the closure never reached would be judged neither dark nor lit — and this is \
             a defect of the engine; it is not something the campaign wrote wrong",
            reach.simulated,
            reach.credited,
            reach.inherited,
            reach.charged(),
            reach.ceiling.rest_cells,
            reach.ceiling.per_node,
        ),
    };
    let (prior, reach) = match since {
        Some(base) => {
            let (prior, reach) = nav.body_reach_snapped_since(starts, budget, base);
            if let Some(budget) = prior.over_budget {
                return Err(over(&prior, budget, " over the world before the batch"));
            }
            (Some(prior), reach)
        }
        None => (None, nav.body_reach_snapped_within(starts, budget)),
    };
    if let Some(budget) = reach.over_budget {
        return Err(over(&reach, budget, ""));
    }
    Ok(Surveyed {
        cells: reach.standing(),
        prior,
        reach,
    })
}

/// A survey [`surveyed_region`] took: the cells it judges, its closure, and
/// the closure over the world a batch was written over when one was taken.
#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct Surveyed {
    /// Every standing state of the closure.
    pub cells: BTreeSet<[i32; 3]>,
    /// The closure over the world before the batch, taken first.
    #[serde(skip)]
    pub prior: Option<std::sync::Arc<crate::compiler::nav::Reach>>,
    /// The closure the cells are read from.
    #[serde(skip)]
    pub reach: std::sync::Arc<crate::compiler::nav::Reach>,
}

/// **The cells a relight fixture may neither stand in nor hang from** — the
/// one set both relight entry points (the area pass and the `relight` verb)
/// hand the siting rule.
///
/// - Every cell a required walk stands in (the critical path's legs and the
///   `move-npc` waypoints, planned over `nav`).
/// - Every cell a write of the campaign's own rewrites after load: a gate's
///   region (the datapack writes its block back at setup, and `open-gate` /
///   `close-gate` rewrite it), every region write the plan dates
///   (`fill-region`, `clear-region`, shortcut seals), and every `collapse`
///   region. A fixture in such a cell is overwritten or deleted by the write,
///   and a fixture hung from one is dropped by the game when its mount goes:
///   light the proof counted and the game does not keep, a lantern the walk
///   reads as standing where it has fallen, debris settled on a lantern that
///   is no longer there.
pub(crate) fn fixture_keep_out(plan: &Plan, nav: &World) -> BTreeSet<[i32; 3]> {
    use crate::compiler::assembled::region_cells;
    let moves = crate::compiler::nav::plan_moves(plan, nav).unwrap_or_default();
    let mut out = nav.required_path_cells(plan, &moves);
    for anchor in plan.anchors.values() {
        if let ResolvedAnchor::Gate { from, to, .. } = anchor {
            out.extend(region_cells(*from, *to));
        }
    }
    for ev in &*plan.region_events {
        out.extend(region_cells(ev.region.0, ev.region.1));
    }
    for (e, _) in crate::compiler::timeline::walk(plan) {
        if let Some((zone, _, _)) = e.collapse()
            && let Some((lo, hi)) = plan.zone_box(zone)
        {
            out.extend(region_cells(lo, hi));
        }
    }
    out
}

/// [`relight_over`] over `nav`, the [`geometry_world`] of `assembled`.
/// `since` is the [`geometry_world`] a batch of writes derived it from, when
/// one did: each area's survey is then charged what the batch changes
/// ([`surveyed_region`]). The fixture pass ([`place_fixtures`]) and the
/// darkness check ([`judge_darkness`]) composed, for a caller that is itself a
/// check (an edit batch's re-check) or reads both.
pub fn relight_with(
    plan: &Plan,
    assembled: &crate::compiler::assembled::Assembled,
    nav: &World,
    since: Option<&World>,
) -> Relight {
    let lit = place_fixtures(plan, assembled, nav, since);
    let (binding, diagnostics, dark) = judge_darkness(plan, assembled, nav, since, &lit);
    Relight {
        dark,
        placements: lit.placements,
        diagnostics,
        binding,
    }
}

/// One declared area's survey, as the fixture pass took it: what the
/// darkness check reads again rather than taking it twice.
#[derive(Clone, Debug, serde::Serialize)]
struct DeclaredSurvey {
    /// The area's index in `plan.areas`.
    area: usize,
    /// The survey; `None` when it could not be taken (`DW1042`, a shortfall).
    surveyed: Option<Surveyed>,
    /// The placements this area's pass wrote, as a range of
    /// [`Lit::placements`].
    placed: std::ops::Range<usize>,
}

/// **What the fixture pass derived** (spec-0010; spec-0151 §2): every fixture
/// a declared `lighting` placed, in emission order, and what it could not
/// derive — a declared area whose survey could not be taken (`DW1042`), a
/// fixture that cannot reach `min_light` (`DW0211`). It judges no darkness:
/// that is [`judge_darkness`]'s.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Lit {
    /// Fixture placements, in deterministic emission order (area order, then
    /// greedy-placement order within each area).
    pub placements: Vec<Placement>,
    /// What the pass could not derive, in the order it met it.
    pub short: Vec<Failure>,
    declared: Vec<DeclaredSurvey>,
}

/// The lighting an area declares, its bound places and its stand-ins: what
/// both halves of the pass read of an area, asked once each.
struct AreaCx<'c> {
    dsl_area: Option<&'c delvewright_dsl::Area>,
    lighting: Option<AreaLighting>,
    frames: Vec<BoundFrame>,
    standins: Vec<Vec<delvewright_dsl::siteplan::Aabb>>,
}

fn area_cx<'c>(c: &'c delvewright_dsl::Campaign, area_id: &str) -> AreaCx<'c> {
    let dsl_area = c
        .world
        .content
        .areas
        .iter()
        .find(|a| a.id.as_str() == area_id);
    // A site-plan campaign has no `areas[]` to carry a lighting declaration
    // — `DW0839` refuses one that does — and states its one setting on the
    // plan instead, so a blockout interior is walkable at night without
    // per-box surface. Read here rather than copied into a synthetic `Area`,
    // because `AreaLighting` is already the engine's "which fixture, to what
    // level" object and this pass is already the one that consumes it.
    let lighting = match dsl_area {
        Some(a) => a.lighting,
        None if area_id == delvewright_dsl::SITE_AREA => {
            c.site_plan.as_ref().and_then(|p| p.content.lighting)
        }
        None => None,
    };
    // **The fixture pass applies to DERIVED interiors only** (spec-0050 §3).
    //
    // A detail piece's frame is the piece's, and lighting is part of what a
    // place looks like: the whole hanging its own torches inside a building
    // somebody designed would be the whole writing inside a bound frame,
    // which is the one thing the fabric split says it does not do.
    //
    // The cells are not simply dropped, or a dark detailed place would be a
    // silence rather than a finding. They go to `survey_undeclared`, which
    // is the gate an area with no declaration already gets — so the piece
    // lights itself and is judged on whether it did.
    //
    // Empty for every campaign with no detail plan, so nothing moves for
    // anybody who has not opted in.
    //
    // The frame is kept WITH the row that bound it, not as a bare box. What
    // the author has to be told is not "some cells are dark" but *which
    // place is dark and which piece stands in it*, because that is the only
    // document the remedy is taken in — see [`DarkOwner`].
    let site = area_id == delvewright_dsl::SITE_AREA;
    let frames: Vec<BoundFrame> = if site {
        delvewright_dsl::Frame::all(c)
            .into_iter()
            .filter_map(|(f, b)| {
                let row = c
                    .detail_plan
                    .as_ref()
                    .and_then(|e| e.content.detail_of(&b.node))?;
                Some(BoundFrame {
                    place: b.node.0.clone(),
                    piece: row.piece.0.clone(),
                    lo: [f.lo[0] as i32, f.lo[1] as i32, f.lo[2] as i32],
                    hi: [f.hi[0] as i32, f.hi[1] as i32, f.hi[2] as i32],
                    owned: f.owned.clone(),
                })
            })
            .collect()
    } else {
        Vec::new()
    };
    // **A stand-in is not judged** (spec-0122 §7.4). A massed place — one
    // the plan allocates a box and no `details[]` row binds — is the
    // derivation's placeholder for a room nobody has designed yet; its
    // interior is dark because nobody has placed its light, and the light
    // is placed while the room is designed. Its cells leave the `DW0210`
    // survey, counted on the binding line; a declared `lighting` still
    // relights them, as it relights every cell the whole owns.
    let standins: Vec<Vec<delvewright_dsl::siteplan::Aabb>> = if site {
        delvewright_dsl::Frame::all(c)
            .into_iter()
            .filter(|(_, b)| {
                c.detail_plan
                    .as_ref()
                    .and_then(|e| e.content.detail_of(&b.node))
                    .is_none()
            })
            .map(|(f, _)| f.owned.clone())
            .collect()
    } else {
        Vec::new()
    };
    AreaCx {
        dsl_area,
        lighting,
        frames,
        standins,
    }
}

/// An area's entry anchors: every resolved Point anchor in it, and a gate's
/// near side. Reachable walkable cells flood out from these; a sealed cavity
/// has no reachable start and is never counted.
fn area_starts(plan: &Plan, area_id: &str) -> Vec<[i32; 3]> {
    plan.anchors
        .iter()
        .filter_map(|((aid, _), resolved)| {
            if aid != area_id {
                return None;
            }
            match resolved {
                ResolvedAnchor::Point { pos, .. } => Some(*pos),
                ResolvedAnchor::Gate { from, .. } => Some(*from),
            }
        })
        .collect()
}

/// The surveyed cells inside the area's bounds, split into the cells each
/// bound place owns (a cell is owned by at most one place, spec-0098 §2, so
/// the first owner is the only one) and the cells the whole owns.
#[allow(clippy::type_complexity)]
fn split_detailed<'f>(
    cells: &BTreeSet<[i32; 3]>,
    frames: &'f [BoundFrame],
    amin: [i32; 3],
    amax: [i32; 3],
) -> (
    BTreeSet<[i32; 3]>,
    BTreeMap<&'f BoundFrame, BTreeSet<[i32; 3]>>,
    BTreeSet<[i32; 3]>,
) {
    let reachable: BTreeSet<[i32; 3]> = cells
        .iter()
        .copied()
        .filter(|cell| in_bounds(*cell, amin, amax))
        .collect();
    let mut detailed_by_place: BTreeMap<&BoundFrame, BTreeSet<[i32; 3]>> = BTreeMap::new();
    for cell in &reachable {
        if let Some(f) = frames.iter().find(|f| f.owns(*cell)) {
            detailed_by_place.entry(f).or_default().insert(*cell);
        }
    }
    let detailed: BTreeSet<[i32; 3]> = detailed_by_place.values().flatten().copied().collect();
    let whole: BTreeSet<[i32; 3]> = reachable.difference(&detailed).copied().collect();
    (reachable, detailed_by_place, whole)
}

/// **The fixture pass** (spec-0010 §pass step 4; spec-0151 §2): over every
/// area that declares `lighting`, the cells a body can stand in that the
/// whole owns, lit by fixtures placed greedily until each reaches
/// `min_light`. A derivation: it places, and judges no darkness
/// ([`judge_darkness`]).
pub fn place_fixtures(
    plan: &Plan,
    assembled: &crate::compiler::assembled::Assembled,
    nav: &World,
    since: Option<&World>,
) -> Lit {
    let c = plan.campaign;
    let sky = darkest_effective_sky(c);
    let placement = delvewright_dsl::Placement::of(c);
    // The base assembled geometry (nav) and required-path cells fixtures must
    // avoid. **Geometry alone, and the decline is this pass's own**
    // ([`nav::Premises`]): the darkness survey floods `body_region` from an
    // area's anchors and asks what a player can SEE; the campaign's premises
    // are about what a player can survive, and applying them here would
    // shrink the survey rather than sharpen it.
    let required = fixture_keep_out(plan, nav);
    let mut model = LightModel::from_shared(std::sync::Arc::clone(&assembled.blocks));
    let mut out = Relight::default();
    let mut declared: Vec<DeclaredSurvey> = Vec::new();
    for (ai, area) in plan.areas.iter().enumerate() {
        let cx = area_cx(c, &area.area_id);
        let Some(spec) = cx.lighting else {
            continue;
        };
        let (amin, amax) = area.bounds();
        let starts = area_starts(plan, &area.area_id);
        // Every cell a body can stand in — a ledge a body jumps to is a cell
        // that must be lit (spec-0113 §5.1) — over a whole reach graph, or no
        // survey at all (`DW1042`).
        let surveyed = match surveyed_region(nav, &area.area_id, &starts, None, since) {
            Ok(s) => s,
            Err(f) => {
                out.diagnostics.push(f);
                declared.push(DeclaredSurvey {
                    area: ai,
                    surveyed: None,
                    placed: 0..0,
                });
                continue;
            }
        };
        let from = out.placements.len();
        let (reachable, _, whole) = split_detailed(&surveyed.cells, &cx.frames, amin, amax);
        if !reachable.is_empty() && !whole.is_empty() {
            relight_area(
                &mut model,
                nav,
                &whole,
                &required,
                &area.area_id,
                placement,
                spec,
                sky,
                amin,
                amax,
                &mut out,
            );
        }
        declared.push(DeclaredSurvey {
            area: ai,
            surveyed: Some(surveyed),
            placed: from..out.placements.len(),
        });
    }
    Lit {
        placements: out.placements,
        short: out.diagnostics,
        declared,
    }
}

/// **The darkness check** (`DW0210`, spec-0010; spec-0122 §7.4): over every
/// area, the cells a body can stand in measured over the world the fixture
/// pass `lit` leaves, area by area in its order; an area with no `lighting`
/// and every bound place judged for measured darkness, every stand-in's cells
/// left out and counted. Returns the binding and every diagnostic — the fixture
/// pass's shortfalls among them — sorted by `(code, message)`.
pub fn judge_darkness(
    plan: &Plan,
    assembled: &crate::compiler::assembled::Assembled,
    nav: &World,
    since: Option<&World>,
    lit_pass: &Lit,
) -> (DarkBinding, Vec<Failure>, BTreeSet<[i32; 3]>) {
    let c = plan.campaign;
    let sky = darkest_effective_sky(c);
    // Which surfaces this campaign HAS to declare lighting on, asked once. A
    // refusal below prescribes only those; see `delvewright_dsl::placement`.
    let placement = delvewright_dsl::Placement::of(c);
    let mut model = LightModel::from_shared(std::sync::Arc::clone(&assembled.blocks));
    let mut binding = DarkBinding::default();
    let mut diagnostics: Vec<Failure> = lit_pass.short.clone();
    // The dark set of the whole build, kept per SITE and reported once at the end
    // (`dark_diagnostic`). Accumulated rather than raised per area because the
    // build fails on its first diagnostic: raising one per area meant every area
    // but the alphabetically-first was measured and thrown away.
    //
    // A site is an area *and whose cells they are*, because those are two
    // different refusals with two different remedies — see [`DarkOwner`].
    let mut dark: BTreeMap<DarkSite, DarkSurvey> = BTreeMap::new();
    // The flooded field of `model` as it stands under `sky`: built on the first
    // survey that reads it and dropped whenever the model is written, so every
    // survey over one model reads one flood of it — the whole's survey and each
    // detailed place's alike — where a flood per survey re-lit the whole world
    // once per place for the same answer.
    let mut lit: Option<LightField> = None;

    for (ai, area) in plan.areas.iter().enumerate() {
        let (amin, amax) = area.bounds();
        let cx = area_cx(c, &area.area_id);
        let taken = lit_pass.declared.iter().find(|d| d.area == ai);
        let computed;
        let surveyed: &Surveyed = match taken {
            Some(d) => match &d.surveyed {
                Some(s) => s,
                // The fixture pass could not survey it (`DW1042`), and its
                // shortfall is among the diagnostics.
                None => continue,
            },
            None => {
                let starts = area_starts(plan, &area.area_id);
                match surveyed_region(nav, &area.area_id, &starts, None, since) {
                    Ok(s) => {
                        computed = s;
                        &computed
                    }
                    Err(f) => {
                        diagnostics.push(f);
                        continue;
                    }
                }
            }
        };
        if let Some(p) = &surveyed.prior {
            binding.cost.add(p);
        }
        binding.cost.add(&surveyed.reach);
        let (reachable_all, detailed_by_place, reachable) =
            split_detailed(&surveyed.cells, &cx.frames, amin, amax);
        if reachable_all.is_empty() {
            continue; // nothing a player can stand on / reach in this area
        }
        binding.standins += cx.standins.len();
        let under_standin = |cell: &[i32; 3]| {
            cx.standins.iter().any(|owned| {
                owned.iter().any(|(lo, hi)| {
                    (0..3).all(|i| i64::from(cell[i]) >= lo[i] && i64::from(cell[i]) <= hi[i])
                })
            })
        };
        if !reachable.is_empty() {
            match (cx.lighting, taken) {
                (Some(_), Some(d)) => {
                    // The fixtures the pass wrote into this area, into the
                    // model every later survey reads.
                    lit = None;
                    for p in &lit_pass.placements[d.placed.clone()] {
                        model.set(p.pos, &p.block);
                    }
                }
                _ => {
                    // Measured-darkness gate over the assembled reachable walkable
                    // cells the whole owns — every stand-in's left out, counted.
                    let (excluded, judged): (BTreeSet<[i32; 3]>, BTreeSet<[i32; 3]>) =
                        reachable.iter().copied().partition(|c| under_standin(c));
                    binding.excluded += excluded.len();
                    let night_vision = cx.dsl_area.is_some_and(area_night_vision);
                    let s = survey_undeclared(&model, &mut lit, &judged, sky, night_vision);
                    dark.entry(DarkSite {
                        area: area.area_id.clone(),
                        owner: DarkOwner::Whole,
                    })
                    .or_default()
                    .absorb(&s);
                }
            }
        }

        // **A detailed place is judged LAST**, over the model the pass leaves
        // behind. Light does not stop at a frame boundary: a piece standing off a
        // corridor the whole has just hung torches in is lit by them, and
        // measuring before that would report it dark for want of a fixture this
        // same pass was about to place three cells away. Ordering is the whole of
        // the difference — the set and the gate are the same either way.
        //
        // Kept per place rather than folded into the area, because the remedy is
        // per place: it is taken inside one piece, and an author handed the union
        // is told a room is dark without being told which one to open.
        for (frame, cells) in &detailed_by_place {
            let s = survey_undeclared(&model, &mut lit, cells, sky, false);
            dark.entry(DarkSite {
                area: area.area_id.clone(),
                owner: DarkOwner::Bound {
                    place: frame.place.clone(),
                    piece: frame.piece.clone(),
                    lo: frame.lo,
                },
            })
            .or_default()
            .absorb(&s);
        }
    }

    binding.judged = dark.values().map(|s| s.examined).sum();
    binding.dark = dark.values().map(|s| s.dark.len()).sum();
    if let Some(diag) = dark_diagnostic(&dark, nav, sky, placement) {
        diagnostics.push(diag);
    }

    diagnostics.sort_by(|a, b| (a.code, &a.message).cmp(&(b.code, &b.message)));
    let cells = dark.values().flat_map(|s| s.dark.keys().copied()).collect();
    (binding, diagnostics, cells)
}

/// Greedy relight of one declared area (spec-0010 §pass step 4). Repeatedly pick
/// the darkest deficient reachable walkable cell (ties by ascending `(y, z, x)`),
/// place the declared fixture at the best valid site near it, re-flood, and repeat
/// until no deficient cell remains or no site is available (`DW0211`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn relight_area(
    model: &mut LightModel,
    nav: &World,
    reachable: &BTreeSet<[i32; 3]>,
    required: &BTreeSet<[i32; 3]>,
    area_id: &str,
    placement: delvewright_dsl::Placement,
    spec: AreaLighting,
    sky: u8,
    amin: [i32; 3],
    amax: [i32; 3],
    out: &mut Relight,
) {
    let min_light = spec.min_light;
    // The field is flooded ONCE and carried through the loop: every fixture this
    // pass writes is a brighter source in a world whose geometry it does not
    // change, so [`LightField::set`] extends the measurement instead of taking it
    // again. The verdict is the same field either way — see its own doc comment
    // for the one case that cannot be extended and floods again.
    let mut field = LightField::new(model, sky);
    // The reachable cells in the order the darkest-cell rule breaks its ties:
    // ascending (y, z, x). Sorted once, so the scan below can keep the first cell
    // that attains the minimum rather than comparing coordinates every time.
    let mut order: Vec<[i32; 3]> = reachable.iter().copied().collect();
    order.sort_unstable_by_key(|c| [c[1], c[2], c[0]]);
    // A bounded loop: every iteration writes one fixture cell that was previously
    // unoccupied, so it terminates (cells are finite) — but cap for safety.
    let cap = (reachable.len() + 8) * 4;
    for _ in 0..cap {
        // Darkest deficient reachable cell, ties by ascending (y, z, x).
        let mut worst: Option<([i32; 3], u8)> = None;
        for &cell in &order {
            let l = field.light_at(cell);
            if l >= min_light {
                continue;
            }
            match worst {
                Some((_, wl)) if wl <= l => {}
                _ => worst = Some((cell, l)),
            }
        }
        let Some((dark, _)) = worst else {
            return; // satisfied
        };
        match pick_site(
            model,
            nav,
            required,
            reachable,
            spec.fixture,
            dark,
            amin,
            amax,
        ) {
            Some(site) => {
                model.set(site.pos, &site.block);
                field.set(site.pos, &site.block);
                out.placements.push(Placement {
                    pos: site.pos,
                    block: site.block,
                });
            }
            None => {
                out.diagnostics.push(Failure {
                    code: DW_RELIGHT_UNSATISFIABLE,
                    message: format!(
                        "area `{area_id}`: declared relight fixture `{}` cannot reach \
                         `min_light` {min_light} — the darkest reachable walkable cell at {dark:?} \
                         has no valid placement site left. Fix in {}: \
                         choose a fixture whose ATTACHMENT SURFACE this geometry has — what \
                         decides is the surface a fixture mounts on, not how much clearance it \
                         wants: `torch` takes a floor OR any wall face and `shroomlight` replaces \
                         any solid block bordering air, so those two site the most widely, while \
                         `lantern` needs a ceiling above it (a floor only off the walkable set) \
                         and `campfire` needs a floor AND is barred from every path cell and its \
                         four neighbours. Or lower the declared `min_light` \
                         (still within 1..=14), or open the room so a fixture site exists. Do NOT \
                         relax this by widening the reachable set — the cell is genuinely lit \
                         below target (spec-0010 DW0211)",
                        spec.fixture.token(),
                        placement.lighting_field()
                    ),
                });
                return;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// A brightness measurement over a set of cells
// ---------------------------------------------------------------------------

/// One **contiguous run of dark cells**: the cells a body can walk between
/// without ever leaving the dark, with the box they span and the darkest of
/// them.
///
/// A region is what "a room" means to the person who has to go and fix it, and
/// it is the unit the mitigation remedy is spent on — a fixture, a brighter
/// scene or a night-vision declaration is chosen per place, not per cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DarkRegion {
    /// How many dark cells the region holds.
    pub cells: usize,
    /// Lower corner of the region's axis-aligned extent.
    pub lo: [i32; 3],
    /// Upper corner of the region's axis-aligned extent.
    pub hi: [i32; 3],
    /// The darkest cell of the region and its measured light.
    pub darkest: ([i32; 3], u8),
}

/// A **brightness measurement over a set of world cells**: how many cells were
/// examined, and which of them measured below a threshold, each with the light
/// it actually has.
///
/// The object this belongs to is the *set of cells*, not any one diagnostic. A
/// gate that measures a set already holds every dark cell in it; folding that
/// set down to a single coordinate at the moment of reporting is where the
/// information is lost, and a designer told "one cell" and a designer told
/// "six places, and this one is 98% dark" do entirely different things next.
/// Whatever asks the question keeps the answer here and decides for itself how
/// much of it to say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DarkSurvey {
    /// How many cells were measured (the denominator every count here is of).
    pub examined: usize,
    /// The cells that measured below the threshold, with their light.
    pub dark: BTreeMap<[i32; 3], u8>,
}

impl DarkSurvey {
    /// Measure `cells` against `model` under `sky`, keeping every cell below
    /// `below`. A cell the flood never reached measures 0 — the never-overestimate
    /// direction (see [`emission`]).
    pub fn measure(
        model: &LightModel,
        cells: &BTreeSet<[i32; 3]>,
        sky: u8,
        below: u8,
    ) -> DarkSurvey {
        // The dense field itself, read per cell where it lies:
        // [`LightModel::flood`]'s map is this field's every lit cell copied
        // out — one entry per lit cell of the whole field box, tens of
        // millions for a site plan whose region reaches the horizon — and a
        // cell it does not hold reads 0, as an unlit or outside cell reads
        // here.
        Self::measure_in(&LightField::new(model, sky), cells, below)
    }

    /// [`Self::measure`] over a field already flooded from the model under
    /// the sky the survey asks.
    fn measure_in(light: &LightField, cells: &BTreeSet<[i32; 3]>, below: u8) -> DarkSurvey {
        let mut out = DarkSurvey {
            examined: cells.len(),
            dark: BTreeMap::new(),
        };
        for &cell in cells {
            let l = light.light_at(cell);
            if l < below {
                out.dark.insert(cell, l);
            }
        }
        out
    }

    /// Fold another measurement of a **disjoint** set of the same place into this
    /// one: the denominators add and the dark sets union. This is what lets an
    /// area measured in two passes (its own cells, then the cells inside a bound
    /// detail frame, which are judged after the pass has hung its fixtures) be
    /// reported as the one place a designer has to walk back into.
    pub fn absorb(&mut self, other: &DarkSurvey) {
        self.examined += other.examined;
        for (&cell, &l) in &other.dark {
            self.dark.insert(cell, l);
        }
    }

    /// The darkest cell measured, ties broken by ascending `[x, y, z]`. `None`
    /// when nothing measured dark.
    pub fn darkest(&self) -> Option<([i32; 3], u8)> {
        self.dark
            .iter()
            .map(|(&cell, &l)| (cell, l))
            .min_by_key(|&(cell, l)| (l, cell))
    }

    /// The dark cells grouped into contiguous regions, largest first (ties by
    /// ascending `lo`).
    ///
    /// Adjacency is [`World::neighbors`] — the engine's ONE answer to "can a body
    /// get from here to there", which is also the relation that produced the
    /// reachable set being measured. A second, private adjacency rule here (six
    /// face neighbours, say) would split a staircase into one region per step and
    /// would be a step rule this compiler proves nothing else under.
    ///
    /// The relation is **symmetrised** before the walk: a rise can be walkable
    /// downhill and refused uphill, so the directed edges alone would make the
    /// grouping depend on which cell the walk started from. Undirected components
    /// are order-independent, which is what determinism (ADR-0006) needs.
    pub fn regions(&self, nav: &World) -> Vec<DarkRegion> {
        let mut adj: BTreeMap<[i32; 3], BTreeSet<[i32; 3]>> = BTreeMap::new();
        for &cell in self.dark.keys() {
            adj.entry(cell).or_default();
            for n in nav.neighbors(cell) {
                if self.dark.contains_key(&n) {
                    adj.entry(cell).or_default().insert(n);
                    adj.entry(n).or_default().insert(cell);
                }
            }
        }

        let mut seen: BTreeSet<[i32; 3]> = BTreeSet::new();
        let mut out: Vec<DarkRegion> = Vec::new();
        for &start in self.dark.keys() {
            if !seen.insert(start) {
                continue;
            }
            let mut queue: VecDeque<[i32; 3]> = VecDeque::from([start]);
            let mut lo = start;
            let mut hi = start;
            let mut cells = 0usize;
            let mut darkest = (start, self.dark[&start]);
            while let Some(cur) = queue.pop_front() {
                cells += 1;
                for a in 0..3 {
                    lo[a] = lo[a].min(cur[a]);
                    hi[a] = hi[a].max(cur[a]);
                }
                let l = self.dark[&cur];
                if (l, cur) < (darkest.1, darkest.0) {
                    darkest = (cur, l);
                }
                for &n in adj.get(&cur).into_iter().flatten() {
                    if seen.insert(n) {
                        queue.push_back(n);
                    }
                }
            }
            out.push(DarkRegion {
                cells,
                lo,
                hi,
                darkest,
            });
        }
        out.sort_by_key(|r| (std::cmp::Reverse(r.cells), r.lo, r.hi));
        out
    }
}

/// The measured-darkness survey for an **undeclared** area (spec-0010 mitigation
/// hierarchy step 4): every reachable walkable cell below [`DARK_THRESHOLD`] under
/// the darkest reachable sky. Empty when the area declares the night-vision
/// mitigation. Sealed cavities are not in `reachable`, so they are never counted.
///
/// The verdict is unchanged from the fold this replaced: "the darkest cell is
/// below the threshold" and "some cell is below the threshold" are the same
/// predicate. What changed is that the cells that satisfied it are kept.
///
/// `lit` is the field of `model` under `sky` once some survey has flooded it;
/// the first survey that reads it floods it, and every later one over the same
/// model reads that flood.
fn survey_undeclared(
    model: &LightModel,
    lit: &mut Option<LightField>,
    reachable: &BTreeSet<[i32; 3]>,
    sky: u8,
    night_vision: bool,
) -> DarkSurvey {
    if night_vision {
        return DarkSurvey::default();
    }
    let field = lit.get_or_insert_with(|| LightField::new(model, sky));
    DarkSurvey::measure_in(field, reachable, DARK_THRESHOLD)
}

/// How many dark areas the `DW0210` report lists in full before it summarises the
/// rest, and how many regions it lists per area. A truncated list that does not
/// say it was truncated reads as "here is everything", so both caps are stated in
/// the message whenever they bite.
const DARK_AREAS_LISTED: usize = 8;
/// See [`DARK_AREAS_LISTED`].
const DARK_REGIONS_LISTED: usize = 4;

/// A bound place's frame, carried with the row that bound it.
///
/// The box alone is enough to *subtract* the frame from the fixture pass, which
/// is all the derivation ever needed; it is not enough to *report* one, because
/// the remedy for a dark bound place is taken in the piece and the author has to
/// be told which piece. Ordered so the report's grouping is total and
/// deterministic (ADR-0006).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct BoundFrame {
    /// The layout-graph node the `details[]` row binds.
    place: String,
    /// The prefab standing in it.
    piece: String,
    /// Lower corner of the frame, in world cells — the piece's own origin, so a
    /// world cell can be stated in the coordinates the author edits in.
    lo: [i32; 3],
    /// Upper corner of the frame, in world cells.
    hi: [i32; 3],
    /// The cells the place owns (spec-0098 §2): frames overlap as boxes, so a
    /// cell is the place's by ownership, never by lying in its frame.
    owned: Vec<delvewright_dsl::siteplan::Aabb>,
}

impl BoundFrame {
    fn owns(&self, c: [i32; 3]) -> bool {
        self.owned
            .iter()
            .any(|(lo, hi)| (0..3).all(|i| i64::from(c[i]) >= lo[i] && i64::from(c[i]) <= hi[i]))
    }
}

/// **Whose cells a dark measurement is over** — which is what decides the remedy,
/// and therefore what the refusal may prescribe.
///
/// The two halves of `DW0210` are not one rule with two wordings. They are two
/// different facts about the same world:
///
/// * [`Self::Whole`] — cells the derivation wrote and no `lighting` declaration
///   covers. The remedy is to declare one, or to brighten the scene.
/// * [`Self::Bound`] — cells inside a frame a `detail-plan` row bound. The
///   fixture pass does not enter a bound frame by design (spec-0050 §3: *a bound
///   place lights itself*), so declaring `lighting` — or raising one already
///   declared — changes nothing here. **The remedy is in the piece.**
///
/// Folding both into one per-area survey is how the refusal came to prescribe an
/// act its own reader had already taken: a plan carrying `lighting` and one dark
/// bound place was told to declare `lighting`. `CLAUDE.md`: *a gate that names a
/// remedy owes a check that the remedy is reachable.*
///
/// `Whole` sorts before `Bound` so the report reads outward-in, and so a campaign
/// with no detail plan produces exactly the message it produced before.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum DarkOwner {
    /// The whole's own derived interior.
    Whole,
    /// A place bound by a `detail-plan` row.
    Bound {
        /// The layout-graph node.
        place: String,
        /// The prefab standing in it.
        piece: String,
        /// The frame's lower corner, for stating a world cell in piece-local
        /// coordinates.
        lo: [i32; 3],
    },
}

/// One place a dark measurement was taken over: the area, and whose cells they
/// were.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct DarkSite {
    /// The area id the cells lie in.
    area: String,
    /// Whose cells they are.
    owner: DarkOwner,
}

/// Render one section's dark places — the per-place lines and their regions,
/// with both caps stated whenever they bite.
///
/// One renderer for both sections rather than two: the listing is the same
/// object either way (a place, its counts, its contiguous regions), and only the
/// label above it and the remedy below it differ.
fn list_dark_places(rows: &[(String, &DarkSurvey)], nav: &World, kind: &str, m: &mut String) {
    for (label, s) in rows.iter().take(DARK_AREAS_LISTED) {
        let regions = s.regions(nav);
        m.push_str(&format!(
            "  {label}: {d} of {e} measured cell(s) dark, in {r} contiguous region(s):\n",
            d = s.dark.len(),
            e = s.examined,
            r = regions.len(),
        ));
        for reg in regions.iter().take(DARK_REGIONS_LISTED) {
            m.push_str(&format!(
                "    - {c} cell(s) spanning {lo:?}..{hi:?}, darkest {dc:?} at light {dl}\n",
                c = reg.cells,
                lo = reg.lo,
                hi = reg.hi,
                dc = reg.darkest.0,
                dl = reg.darkest.1,
            ));
        }
        if regions.len() > DARK_REGIONS_LISTED {
            let rest: usize = regions
                .iter()
                .skip(DARK_REGIONS_LISTED)
                .map(|r| r.cells)
                .sum();
            m.push_str(&format!(
                "    - … and {k} further region(s) covering {rest} cell(s), not listed\n",
                k = regions.len() - DARK_REGIONS_LISTED,
            ));
        }
    }
    if rows.len() > DARK_AREAS_LISTED {
        let rest: usize = rows
            .iter()
            .skip(DARK_AREAS_LISTED)
            .map(|(_, s)| s.dark.len())
            .sum();
        m.push_str(&format!(
            "  … and {k} further dark {kind} covering {rest} cell(s), not listed\n",
            k = rows.len() - DARK_AREAS_LISTED,
        ));
    }
}

/// Totals for one section: dark cells, cells examined, and the darkest cell.
fn dark_totals(rows: &[(String, &DarkSurvey)]) -> (usize, usize, [i32; 3], u8) {
    let total: usize = rows.iter().map(|(_, s)| s.dark.len()).sum();
    let examined: usize = rows.iter().map(|(_, s)| s.examined).sum();
    let (cell, l) = rows
        .iter()
        .filter_map(|(_, s)| s.darkest())
        .min_by_key(|&(cell, l)| (l, cell))
        .expect("a non-empty dark section has a darkest cell");
    (total, examined, cell, l)
}

/// Build the one `DW0210` diagnostic for a whole build from the per-site surveys,
/// or `None` when nothing measured dark.
///
/// **One diagnostic, not one per area.** A build fails on its *first* diagnostic
/// (`emit::BuildFailure` carries one code and one message, as every other check in
/// this compiler does), so a per-area diagnostic per dark area meant the sort
/// picked the alphabetically-first area's message and the rest were never printed
/// at all. The object this gate measures is the campaign's dark set; the report
/// now says so, and nothing about the fail-fast build channel had to move.
///
/// **The remedy it prescribes is the one this author can reach.** `placement` is
/// the campaign's single placement authority, asked once in [`relight_over`] —
/// one campaign, one authority, so it belongs to the whole-build report exactly
/// as the report itself does, rather than being asked again per area. The second
/// half of the same rule is [`DarkOwner`]: a dark bound place is a different fact
/// with a different remedy, and it gets its own paragraph rather than being
/// folded into a sentence that would then be false about it.
///
/// A build whose dark set holds no bound place produces byte-for-byte the message
/// it produced before that split existed — which is every campaign with no detail
/// plan.
fn dark_diagnostic(
    sites: &BTreeMap<DarkSite, DarkSurvey>,
    nav: &World,
    sky: u8,
    placement: delvewright_dsl::Placement,
) -> Option<Failure> {
    // Worst first: the place with the most dark cells is the one whose remedy is
    // a different act. Ties by the label, which is unique, so the order is total.
    fn sorted(mut v: Vec<(String, &DarkSurvey)>) -> Vec<(String, &DarkSurvey)> {
        v.sort_by_key(|(label, s)| (std::cmp::Reverse(s.dark.len()), label.clone()));
        v
    }
    let whole: Vec<(String, &DarkSurvey)> = sorted(
        sites
            .iter()
            .filter(|(k, s)| !s.dark.is_empty() && k.owner == DarkOwner::Whole)
            .map(|(k, s)| (format!("area `{}`", k.area), s))
            .collect(),
    );
    let bound: Vec<(String, &DarkSurvey)> = sorted(
        sites
            .iter()
            .filter_map(|(k, s)| {
                if s.dark.is_empty() {
                    return None;
                }
                let DarkOwner::Bound { place, piece, lo } = &k.owner else {
                    return None;
                };
                // The darkest cell twice: once in world coordinates, which is
                // where the build measured it, and once in the piece's own, which
                // is where the author has to go and put a light.
                let (dc, _) = s.darkest()?;
                let local = [dc[0] - lo[0], dc[1] - lo[1], dc[2] - lo[2]];
                Some((
                    format!(
                        "place `{place}` in area `{}`, bound to `{piece}` (frame at {lo:?}, so its \
                         darkest cell {dc:?} is {local:?} in the piece's own coordinates)",
                        k.area
                    ),
                    s,
                ))
            })
            .collect(),
    );
    if whole.is_empty() && bound.is_empty() {
        return None;
    }

    let mut m = String::new();

    if !whole.is_empty() {
        // **A refusal offers only the surfaces this campaign HAS.** `mitigation`
        // lives on an `areas[]` entry, which a site-plan campaign is required to
        // leave empty (`DW0839`), so on a derived map the third way does not exist
        // and naming it sends the author at a document another gate refuses. The
        // count moves with the list rather than being written down beside it, so a
        // surface added or removed later cannot leave the sentence claiming a way
        // that is not offered.
        let (declared, ways, mitigation) = if placement.has_area_mitigation() {
            (
                " and no `mitigation`",
                "three ways",
                ", or declare `world.areas[].mitigation: \"night-vision\"` on it (the compiler \
                 then emits a clocked `effect give … night_vision` over its bounds)",
            )
        } else {
            ("", "two ways", "")
        };
        let n = whole.len();
        let (total, examined, wcell, wl) = dark_totals(&whole);
        m.push_str(&format!(
            "{n} area(s) measure dark: {total} of the {examined} reachable walkable cell(s) \
             measured in them are below light {DARK_THRESHOLD} under the darkest reachable (time, \
             weather) sky (effective {sky}), with no `lighting`{declared} declaration. The darkest \
             reachable walkable cell is at {wcell:?}, measured at light {wl} \
             (< {DARK_THRESHOLD}).\n"
        ));
        list_dark_places(&whole, nav, "area(s)", &mut m);
        m.push_str(&format!(
            "Mitigate each area one of {ways}: declare {} (a relight \
             `fixture` + `min_light`) for it, brighten the scene (`world.time`/`weather`)\
             {mitigation} — or re-arrange the room, or raise the \
             density of what is already lit in it, and measure again. A renamed potion in a class \
             kit is NOT a mitigation — it grants nothing. Do NOT lower `DARK_THRESHOLD` or trim \
             the reachable set — the darkness is real (spec-0010 DW0210)",
            placement.lighting_field()
        ));
    }

    if !bound.is_empty() {
        if !m.is_empty() {
            m.push('\n');
        }
        let n = bound.len();
        let (total, examined, wcell, wl) = dark_totals(&bound);
        m.push_str(&format!(
            "{n} bound place(s) measure dark: {total} of the {examined} reachable walkable cell(s) \
             measured in them are below light {DARK_THRESHOLD} under the darkest reachable (time, \
             weather) sky (effective {sky}). The darkest reachable walkable cell in them is at \
             {wcell:?}, measured at light {wl} (< {DARK_THRESHOLD}).\n"
        ));
        list_dark_places(&bound, nav, "bound place(s)", &mut m);
        m.push_str(&format!(
            "Light each of these places INSIDE THE PIECE BOUND TO IT. A bound place lights itself \
             (spec-0050 §3): the fixture pass writes into the derived interiors only and never \
             inside a bound frame, so declaring {} — or raising a `min_light` already declared \
             there — moves nothing in the cells listed above. Put emitters in the piece at the \
             cells named (the piece-local coordinates are the ones its program and its `.nbt` are \
             written in), re-export it and build again; or bind a different piece to the place, or \
             leave the place undetailed so the whole lights it. Light does cross a frame boundary, \
             so brightening what stands OUTSIDE the frame is a real remedy too. Do NOT lower \
             `DARK_THRESHOLD` or trim the reachable set — the darkness is real (spec-0050 §3, \
             spec-0010 DW0210)",
            placement.lighting_field()
        ));
    }
    Some(Failure {
        code: DW_DARK_UNMITIGATED,
        message: m,
    })
}

/// A valid fixture placement site: the world cell and the block to write. What
/// the block does to a body is not recorded here: [`lit_world`] reads it from
/// the one collision table, as it reads every other block.
struct Site {
    pos: [i32; 3],
    block: String,
}

/// Pick the best valid placement site for `fixture` near the dark cell `dark`,
/// per the fixture registry rule (spec-0010). `None` if no valid site exists
/// within [`SITE_RADIUS`].
///
/// The site is the valid candidate nearest `dark` (ties by ascending
/// `(distance², y, z, x)`), which maximises the light delivered to `dark`.
#[allow(clippy::too_many_arguments)]
fn pick_site(
    model: &LightModel,
    nav: &World,
    required: &BTreeSet<[i32; 3]>,
    reachable: &BTreeSet<[i32; 3]>,
    fixture: Fixture,
    dark: [i32; 3],
    amin: [i32; 3],
    amax: [i32; 3],
) -> Option<Site> {
    let mut best: Option<(i32, [i32; 3], Site)> = None;
    // Candidate order: scan a bounded box around `dark` in (y, z, x); rank by
    // (distance², y, z, x) — deterministic and nearest-first.
    for y in (dark[1] - SITE_RADIUS)..=(dark[1] + SITE_RADIUS) {
        for z in (dark[2] - SITE_RADIUS)..=(dark[2] + SITE_RADIUS) {
            for x in (dark[0] - SITE_RADIUS)..=(dark[0] + SITE_RADIUS) {
                let c = [x, y, z];
                if !in_bounds(c, amin, amax) {
                    continue;
                }
                let Some(site) = candidate(model, nav, required, reachable, fixture, c) else {
                    continue;
                };
                let d2 = (x - dark[0]).pow(2) + (y - dark[1]).pow(2) + (z - dark[2]).pow(2);
                let order = [site.pos[1], site.pos[2], site.pos[0]];
                let key = (d2, order);
                match &best {
                    Some((bd, bord, _)) if (*bd, *bord) <= key => {}
                    _ => best = Some((d2, order, site)),
                }
            }
        }
    }
    best.map(|(_, _, site)| site)
}

/// Evaluate cell `c` as a placement site for `fixture` (spec-0010 fixture
/// registry v1). Returns the [`Site`] if the fixture's rule is satisfied at `c`,
/// else `None`.
fn candidate(
    model: &LightModel,
    nav: &World,
    required: &BTreeSet<[i32; 3]>,
    reachable: &BTreeSet<[i32; 3]>,
    fixture: Fixture,
    c: [i32; 3],
) -> Option<Site> {
    let below = [c[0], c[1] - 1, c[2]];
    let above = [c[0], c[1] + 1, c[2]];
    let air = |cell: [i32; 3]| model.block_at(cell) == "minecraft:air";
    // **One siting rule** (`DW1002`, `light::fixture_keep_out`). A cell in
    // `required` — a walk's cell, or a cell the campaign rewrites after load (a
    // gate's region, a dated region write, a `collapse` region) — holds
    // nothing: a fixture there is overwritten, and a fixture hung from one
    // falls when its mount goes. Every other cell is the block standing there.
    let standing = |cell: [i32; 3]| -> &str {
        if required.contains(&cell) {
            "minecraft:air"
        } else {
            model.block_at(cell)
        }
    };
    // **A fixture is mounted on a block that holds it**, by the pinned jar's
    // own `canSurvive` rule (`delvewright_dsl::support`, measured): a torch on
    // a face sturdy at its centre, a wall torch on a full face, a lantern under
    // a ceiling face sturdy at its centre — so leaves, which the walker reads
    // as solid, hold none of them. Each neighbour is read through `standing`.
    // A fixture sited anywhere else is one the server drops at the first shape
    // update, and `DW1002` refuses the build that writes it.
    let held = |block: &str| -> bool {
        let at = |f: delvewright_dsl::blockshape::Face| -> &str {
            let o = f.offset();
            standing([c[0] + o[0], c[1] + o[1], c[2] + o[2]])
        };
        delvewright_dsl::support::needs(block).and_then(|n| n.kept(at)) == Some(true)
    };
    // A campfire needs nothing under it in the jar, and a shroomlight replaces
    // a block: both are still set on (or in) a solid block the walker reads as
    // one, never on leaves, and never on a cell `required` holds.
    let solid = |cell: [i32; 3]| {
        !required.contains(&cell)
            && nav.solid_at(cell)
            && !base_id(model.block_at(cell)).ends_with("_leaves")
    };
    let free = |cell: [i32; 3]| air(cell) && !required.contains(&cell);
    // A fixture the collision table says a body cannot share a cell with — a
    // lantern, hanging or standing; a campfire — is never sited in a cell a
    // standing body occupies: the feet or the head cell of a reachable or
    // required standing cell. A hanging lantern in a corridor's head cell is a
    // box the player walks into, and the walked world ([`lit_world`]) would
    // see it there and refuse the route; the pass sites it elsewhere instead.
    // A torch, which a body passes through, is not held to this.
    let body_cell = |cell: [i32; 3]| {
        let feet_below = [cell[0], cell[1] - 1, cell[2]];
        [cell, feet_below]
            .iter()
            .any(|f| reachable.contains(f) || required.contains(f))
    };
    let site = |block: String| {
        (delvewright_dsl::blockshape::passes_body(&block) || !body_cell(c))
            .then_some(Site { pos: c, block })
    };

    match fixture {
        // Floor torch on solid ground, off required paths (no collision); wall
        // torch on a wall face as fallback.
        Fixture::Torch => {
            if free(c) && held("minecraft:torch") {
                return site("minecraft:torch".to_string());
            }
            // wall_torch: an air cell (off path) with a solid horizontal neighbour
            // to mount against; face points away from the wall.
            if free(c) {
                for facing in ["east", "west", "south", "north"] {
                    let block = format!("minecraft:wall_torch[facing={facing}]");
                    if held(&block) {
                        return site(block);
                    }
                }
            }
            None
        }
        // Lantern hung under a ceiling block; floor-sitting as fallback.
        Fixture::Lantern => {
            if free(c)
                && held("minecraft:lantern[hanging=true]")
                && let Some(hung) = site("minecraft:lantern[hanging=true]".to_string())
            {
                return Some(hung);
            }
            if free(c) && held("minecraft:lantern[hanging=false]") && !reachable.contains(&c) {
                // A floor lantern is a 9/16 floor in its cell; keep it off
                // walkable cells so it can never wall a walker in.
                return site("minecraft:lantern[hanging=false]".to_string());
            }
            None
        }
        // Campfire on solid floor with headroom, never on or adjacent to a
        // required path cell (it is a damage source).
        Fixture::Campfire => {
            let adj_required = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]]
                .iter()
                .any(|d| required.contains(&[c[0] + d[0], c[1], c[2] + d[2]]));
            if air(c)
                && !required.contains(&c)
                && !adj_required
                && !reachable.contains(&c)
                && solid(below)
                && air(above)
            {
                return site("minecraft:campfire[lit=true]".to_string());
            }
            None
        }
        // Shroomlight embedded: replace a solid wall/ceiling block that borders an
        // air cell (so its light reaches the room). No walkability change (the cell
        // was already solid).
        Fixture::Shroomlight => {
            if solid(c) && !required.contains(&c) {
                let borders_air = [
                    [1, 0, 0],
                    [-1, 0, 0],
                    [0, 1, 0],
                    [0, -1, 0],
                    [0, 0, 1],
                    [0, 0, -1],
                ]
                .iter()
                .any(|d| air([c[0] + d[0], c[1] + d[1], c[2] + d[2]]));
                if borders_air {
                    return site("minecraft:shroomlight".to_string());
                }
            }
            None
        }
    }
}

// ---------------------------------------------------------------------------
// helpers
// ---------------------------------------------------------------------------

pub(crate) fn in_bounds(c: [i32; 3], min: [i32; 3], max: [i32; 3]) -> bool {
    (min[0]..=max[0]).contains(&c[0])
        && (min[1]..=max[1]).contains(&c[1])
        && (min[2]..=max[2]).contains(&c[2])
}

// ---------------------------------------------------------------------------
// Tests (spec-0010 acceptance criteria, synthetic in-code fixtures — ADR-0006)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use delvewright_dsl::{Fixture, WorldTime, WorldWeather};

    /// A stone room shell of size `[w, h, d]` with an air interior. Floor at y=0,
    /// ceiling at y=h-1 (omitted when `open_top`), walls on the x/z perimeter.
    fn room(w: i32, h: i32, d: i32, open_top: bool) -> BTreeMap<[i32; 3], String> {
        let mut m = BTreeMap::new();
        for x in 0..w {
            for y in 0..h {
                for z in 0..d {
                    let ceil = y == h - 1;
                    let shell = y == 0
                        || (ceil && !open_top)
                        || x == 0
                        || x == w - 1
                        || z == 0
                        || z == d - 1;
                    if shell {
                        m.insert([x, y, z], "minecraft:stone".to_string());
                    }
                }
            }
        }
        m
    }

    /// A nav world whose solid set is every non-air cell of `map`.
    /// **A survey over a partial reach graph is refused** (`DW1042`): the
    /// same room surveyed under its own ceiling is every standing cell of
    /// it, and under a ceiling of one launch it is no survey at all — never
    /// the part the closure reached before it stopped.
    #[test]
    fn a_survey_over_a_partial_reach_graph_is_refused() {
        let map = room(7, 4, 7, true);
        let nav = nav_of(&map);
        let start = [[3, 1, 3]];
        let Surveyed {
            cells: whole,
            reach,
            ..
        } = surveyed_region(&nav, "area/room", &start, None, None)
            .expect("the room's graph is under its own ceiling");
        assert!(reach.charged() > 0 && reach.charged() <= reach.ceiling.work());
        // The survey's cost is stated with the ceiling the world gives it.
        let mut cost = SurveyCost::default();
        cost.add(&reach);
        assert_eq!(cost.surveys, 1);
        let line = cost.line();
        assert!(
            line.contains(&format!("charged {} ", reach.charged()))
                && line.contains(&format!("of ceiling {} ", reach.ceiling.work())),
            "{line}"
        );
        assert_eq!(whole, nav.body_region(&start));
        assert!(whole.len() >= 25, "{}", whole.len());
        let partial = surveyed_region(&nav, "area/room", &start, Some(1), None);
        let f = partial.expect_err("a closure past its ceiling is no survey");
        assert_eq!(f.code.id(), "DW1042");
        assert!(f.message.contains("`area/room`"), "{}", f.message);
    }

    /// **A batch's re-check is charged what the batch changes** (`DW1042`).
    /// Two halls behind one wall, and the same halls with a doorway cut
    /// through it: the survey of the cut world, charged against the world it
    /// was cut in, pays for the second hall and the flights the doorway
    /// reaches, never again for the first hall's — so a ceiling both surveys
    /// fit under (the first hall's survey, and the cut's charge) admits it,
    /// where the cut world surveyed whole (a fresh graph of it, moved along
    /// x) is refused under that ceiling. Red before: the re-check paid for
    /// both halls.
    #[test]
    fn a_batch_re_check_is_charged_what_the_batch_changes() {
        let pair = |dx: i32| {
            let mut map: BTreeMap<[i32; 3], String> = room(61, 4, 30, true)
                .into_iter()
                .map(|(c, b)| ([c[0] + dx, c[1], c[2]], b))
                .collect();
            for y in 1..3 {
                for z in 1..29 {
                    map.insert([30 + dx, y, z], "minecraft:stone".to_string());
                }
            }
            let mut cut = map.clone();
            for y in 1..3 {
                cut.remove(&[30 + dx, y, 15]);
            }
            (nav_of(&map), nav_of(&cut))
        };
        let (base, nav) = pair(0);
        let start = [[5, 1, 5]];
        let (prior, reach) = nav.body_reach_snapped_since(&start, None, &base);
        assert_eq!(prior.over_budget, None);
        let whole = reach.simulated + reach.credited;
        assert!(
            reach.inherited > 0 && reach.charged() < whole,
            "the first hall's flights are not paid again: {} of {whole} charged",
            reach.charged()
        );
        assert!(
            reach.standing().iter().any(|c| c[0] > 30),
            "the doorway opens the second hall"
        );
        assert_eq!(reach.standing(), nav.body_region(&start));
        let budget = reach.charged().max(prior.charged());
        assert!(
            budget < whole,
            "a ceiling both fit under, which the whole does not: {budget} of {whole}"
        );
        assert!(surveyed_region(&nav, "area/room", &start, Some(budget), Some(&base)).is_ok());
        let (_, fresh) = pair(200);
        let f = surveyed_region(&fresh, "area/room", &[[205, 1, 5]], Some(budget), None)
            .expect_err("surveyed whole, the cut world is past the ceiling its charge fits");
        assert_eq!(f.code.id(), "DW1042");
        assert!(f.message.contains("charged"), "{}", f.message);
    }

    fn nav_of(map: &BTreeMap<[i32; 3], String>) -> World {
        World::from_solid_cells(map.keys().copied().collect())
    }

    /// Interior standable feet cells (the reachable set) of a room, seeded from the
    /// geometric centre floor cell (an interior entry anchor, like the real
    /// `spawn`) so the flood stays inside the shell rather than escaping onto the
    /// roof (roof cells are also standable).
    fn reachable_of(map: &BTreeMap<[i32; 3], String>) -> BTreeSet<[i32; 3]> {
        let nav = nav_of(map);
        let (min, max) = bounds(map);
        let center = [(min[0] + max[0]) / 2, min[1] + 1, (min[2] + max[2]) / 2];
        nav.body_region(&[center])
    }

    fn bounds(map: &BTreeMap<[i32; 3], String>) -> ([i32; 3], [i32; 3]) {
        let mut min = [i32::MAX; 3];
        let mut max = [i32::MIN; 3];
        for c in map.keys() {
            for a in 0..3 {
                min[a] = min[a].min(c[a]);
                max[a] = max[a].max(c[a]);
            }
        }
        (min, max)
    }

    /// A nav world built through the **real** collision classifier
    /// ([`crate::compiler::assembled::occupancy_of`]), so nav-passable blocks (pressure
    /// plates, tripwire, carpets, fence gates) keep their cells walkable exactly
    /// as the shipped model does — unlike [`nav_of`], which force-solids every
    /// non-air cell.
    fn nav_occ_of(map: &BTreeMap<[i32; 3], String>) -> World {
        World::from_occupancy(
            crate::compiler::assembled::occupancy_of(map.clone(), &BTreeSet::new()),
            crate::compiler::nav::Premises::geometry_only(),
        )
    }

    /// [`reachable_of`] over the real collision classifier, seeded at `start`.
    fn reachable_occ_of(map: &BTreeMap<[i32; 3], String>, start: [i32; 3]) -> BTreeSet<[i32; 3]> {
        nav_occ_of(map).body_region(&[start])
    }

    /// The `DW0210` diagnostic one undeclared area's survey produces, or `None`.
    /// The whole-build report ([`dark_diagnostic`]) applied to a single area, which
    /// is the unit the spec-0010 criterion tests below are about.
    fn undeclared_diag(
        model: &LightModel,
        nav: &World,
        reachable: &BTreeSet<[i32; 3]>,
        sky: u8,
        night_vision: bool,
        area_id: &str,
        placement: delvewright_dsl::Placement,
    ) -> Option<Failure> {
        let s = survey_undeclared(model, &mut None, reachable, sky, night_vision);
        dark_diagnostic(&BTreeMap::from([(whole(area_id), s)]), nav, sky, placement)
    }

    /// A **whole-owned** dark site. Every fixture in this module is a plain
    /// area with no detail plan behind it, which is the case the report must
    /// still produce byte for byte.
    fn whole(area: &str) -> DarkSite {
        DarkSite {
            area: area.to_string(),
            owner: DarkOwner::Whole,
        }
    }

    fn min_reachable_light(model: &LightModel, reachable: &BTreeSet<[i32; 3]>, sky: u8) -> u8 {
        let light = model.flood(sky);
        reachable
            .iter()
            .map(|c| light.get(c).copied().unwrap_or(0))
            .min()
            .unwrap_or(0)
    }

    // --- emitter + attenuation constants ---

    #[test]
    fn emitter_table_1_21_11() {
        assert_eq!(emission("minecraft:torch"), 14);
        assert_eq!(emission("minecraft:wall_torch"), 14);
        assert_eq!(emission("minecraft:lantern"), 15);
        assert_eq!(emission("minecraft:campfire"), 15);
        assert_eq!(emission("minecraft:shroomlight"), 15);
        assert_eq!(emission("minecraft:glowstone"), 15);
        assert_eq!(emission("minecraft:sea_lantern"), 15);
        assert_eq!(emission("minecraft:soul_lantern"), 10);
        // A bare `glow_lichen` is the FACELESS default state, which vanilla
        // lights at 0 — this used to assert 7, which was the table's only
        // overestimate. Attached to a face it is 7, as below.
        assert_eq!(emission("minecraft:glow_lichen"), 0);
        assert_eq!(emission("minecraft:glow_lichen[up=true]"), 7);
        assert_eq!(emission("minecraft:magma_block"), 3);
        assert_eq!(emission("minecraft:stone"), 0);
        assert_eq!(emission("minecraft:air"), 0);
    }

    #[test]
    fn emitter_table_never_overestimates_a_state_dependent_source() {
        // The seven entries that can break the never-overestimate contract,
        // each evaluated over the block's ACTUAL state. Modelling
        // any of these brighter than vanilla lets a genuinely dark area slip past
        // the DW0210/DW0211 gate and ship unmitigated.

        // Sea pickle: light ONLY underwater, 3 + 3*pickles. Was a flat 15.
        assert_eq!(
            emission("minecraft:sea_pickle[pickles=1,waterlogged=true]"),
            6
        );
        assert_eq!(
            emission("minecraft:sea_pickle[pickles=4,waterlogged=true]"),
            15
        );
        assert_eq!(
            emission("minecraft:sea_pickle[pickles=4,waterlogged=false]"),
            0,
            "a dry sea pickle is dark at any count"
        );

        // Redstone ore: dark until activated, and lit is 9 (not 7). Default unlit.
        assert_eq!(emission("minecraft:redstone_ore"), 0);
        assert_eq!(emission("minecraft:redstone_ore[lit=false]"), 0);
        assert_eq!(emission("minecraft:redstone_ore[lit=true]"), 9);
        assert_eq!(emission("minecraft:deepslate_redstone_ore"), 0);

        // Respawn anchor: 0 until charged. Was a flat 7.
        assert_eq!(emission("minecraft:respawn_anchor"), 0);
        assert_eq!(emission("minecraft:respawn_anchor[charges=0]"), 0);
        assert_eq!(emission("minecraft:respawn_anchor[charges=2]"), 7);
        assert_eq!(emission("minecraft:respawn_anchor[charges=4]"), 15);

        // Amethyst is 5/4/2/1 by growth stage, not a flat 7.
        assert_eq!(emission("minecraft:amethyst_cluster"), 5);
        assert_eq!(emission("minecraft:large_amethyst_bud"), 4);
        assert_eq!(emission("minecraft:small_amethyst_bud"), 1);

        // Brewing stand and brown mushroom are 1, not 3.
        assert_eq!(emission("minecraft:brewing_stand"), 1);
        assert_eq!(emission("minecraft:brown_mushroom"), 1);

        // Glow item frames emit NO block light in Java (they are entities; the
        // glow is an emissive texture). The old table's 7 was a Bedrock value.
        assert_eq!(emission("minecraft:glow_item_frame"), 0);

        // `minecraft:froglight` is not a block id — only the three variants are.
        assert_eq!(emission("minecraft:froglight"), 0);
        assert_eq!(emission("minecraft:ochre_froglight"), 15);
    }

    #[test]
    fn lit_state_blocks_default_to_the_state_vanilla_places() {
        // Campfires and redstone torches default to `lit=true`; furnaces and
        // redstone ore default to `lit=false`. A bare id must evaluate to the
        // state a `/setblock` with no properties actually produces — this is what
        // keeps the compiler's own campfire relight fixture worth 15.
        assert_eq!(emission("minecraft:campfire"), 15);
        assert_eq!(emission("minecraft:campfire[lit=false]"), 0);
        assert_eq!(emission("minecraft:soul_campfire"), 10);
        assert_eq!(emission("minecraft:soul_campfire[lit=false]"), 0);
        assert_eq!(emission("minecraft:redstone_torch"), 7);
        assert_eq!(emission("minecraft:redstone_torch[lit=false]"), 0);
        assert_eq!(emission("minecraft:furnace"), 0);
        assert_eq!(emission("minecraft:furnace[lit=true]"), 13);
        assert_eq!(emission("minecraft:blast_furnace[lit=true]"), 13);
        // Cave vines light only when they carry berries.
        assert_eq!(emission("minecraft:cave_vines"), 0);
        assert_eq!(emission("minecraft:cave_vines[age=3,berries=true]"), 14);
        // The technical light block reports its own level.
        assert_eq!(emission("minecraft:light"), 15);
        assert_eq!(emission("minecraft:light[level=4]"), 4);
    }

    #[test]
    fn effective_sky_attenuation_table() {
        // Full daylight.
        assert_eq!(effective_sky(WorldTime::Noon, WorldWeather::Clear), 15);
        assert_eq!(effective_sky(WorldTime::Day, WorldWeather::Clear), 15);
        // Night floor (weather-independent).
        assert_eq!(effective_sky(WorldTime::Night, WorldWeather::Clear), 4);
        assert_eq!(effective_sky(WorldTime::Midnight, WorldWeather::Clear), 4);
        assert_eq!(effective_sky(WorldTime::Midnight, WorldWeather::Thunder), 4);
        // Weather darkens daytime.
        assert_eq!(effective_sky(WorldTime::Noon, WorldWeather::Rain), 12);
        assert_eq!(effective_sky(WorldTime::Noon, WorldWeather::Thunder), 7);
        // Monotone: brighter ≥ darker.
        assert!(
            effective_sky(WorldTime::Noon, WorldWeather::Clear)
                >= effective_sky(WorldTime::Midnight, WorldWeather::Thunder)
        );
    }

    // --- flood + sky geometry ---

    /// The field is held by section, a byte where a section reads alike
    /// (ADR-0037 §2): a box of open air over a stone floor spends dense
    /// sections only where the floor and the one lamp lie, and the flood over
    /// it is the reference flood, cell for cell, whatever section the lamp
    /// stands in.
    #[test]
    fn a_field_is_held_by_section_and_floods_as_the_reference_does() {
        for lamp in [[5, 1, 5], [15, 1, 16], [31, 1, 0], [16, 16, 16]] {
            // A box of whole sections (3 x 3 x 3), so the sections the box
            // cuts — dense by their wall — are none; a world's judged box is
            // hundreds of sections wide and its cut sections a thin rind.
            let mut blocks: BTreeMap<[i32; 3], String> = BTreeMap::new();
            for x in 0..48 {
                for z in 0..48 {
                    blocks.insert([x, 0, z], "minecraft:stone".to_string());
                }
            }
            blocks.insert(lamp, "minecraft:glowstone".to_string());
            // A roof over one corner, so sky light is cut in some columns.
            for x in 32..48 {
                for z in 32..48 {
                    blocks.insert([x, 30, z], "minecraft:stone".to_string());
                }
            }
            let model = LightModel::from_blocks_within(blocks, [0, 0, 0], [47, 46, 47]);
            for sky in [15u8, 4, 0] {
                let field = LightField::new(&model, sky);
                assert_eq!(
                    field.clone_map(),
                    reference_flood(&model, sky),
                    "lamp {lamp:?} sky {sky}"
                );
                let sections = field.light.len();
                let dense = sections * SEC_CELLS * 2;
                assert!(
                    field.bytes() * 2 < dense,
                    "lamp {lamp:?} sky {sky}: {} bytes over {sections} sections against {dense} dense",
                    field.bytes()
                );
                let uniform = field
                    .light
                    .iter()
                    .filter(|s| matches!(s, Sec::Uniform(_)))
                    .count();
                // Under a full sky the floor's and the roof's sections, and the
                // shade under the roof, are dense; the open air is one byte.
                assert!(
                    uniform * 3 >= sections,
                    "{uniform} of {sections} sections uniform"
                );
            }
        }
    }

    #[test]
    fn flood_block_light_falls_off_by_one() {
        let mut map = room(5, 5, 5, false);
        map.insert([2, 1, 2], "minecraft:glowstone".to_string());
        let model = LightModel::from_blocks(map);
        let light = model.flood(0);
        assert_eq!(light.get(&[2, 1, 2]).copied().unwrap_or(0), 15);
        // One step away through air = 14.
        assert_eq!(light.get(&[2, 2, 2]).copied().unwrap_or(0), 14);
    }

    /// The light flood written the way it reads in the spec: one map, one queue,
    /// every seed pushed and every neighbour relaxed until nothing moves.
    ///
    /// It exists so the dense field has something to be WRONG against. The field
    /// packs a cell's opacity, sky exposure and emission into a byte, indexes by
    /// arithmetic and drains its frontier brightest-first; none of that is
    /// visible here, so the two share no premise beyond the rule the spec states.
    fn reference_flood(model: &LightModel, effective_sky: u8) -> BTreeMap<[i32; 3], u8> {
        // The occupied box and the open air above it, written out rather than
        // read from `field_box`.
        let (lo, mut hi) = (model.min, model.max);
        hi[1] += 1;
        let in_aabb = |c: [i32; 3]| in_bounds(c, lo, hi);
        let mut light: BTreeMap<[i32; 3], u8> = BTreeMap::new();
        let mut queue: VecDeque<([i32; 3], u8)> = VecDeque::new();
        for y in lo[1]..=hi[1] {
            for z in lo[2]..=hi[2] {
                for x in lo[0]..=hi[0] {
                    let c = [x, y, z];
                    let mut seed = emission(model.block_at(c));
                    if effective_sky > 0 && model.passes(c) && model.sky_open(c) {
                        seed = seed.max(effective_sky);
                    }
                    if seed > 0 {
                        let e = light.entry(c).or_insert(0);
                        if seed > *e {
                            *e = seed;
                            queue.push_back((c, seed));
                        }
                    }
                }
            }
        }
        const DIRS: [[i32; 3]; 6] = [
            [1, 0, 0],
            [-1, 0, 0],
            [0, 1, 0],
            [0, -1, 0],
            [0, 0, 1],
            [0, 0, -1],
        ];
        while let Some((c, l)) = queue.pop_front() {
            if light.get(&c).copied().unwrap_or(0) > l || l <= 1 {
                continue;
            }
            for d in DIRS {
                let n = [c[0] + d[0], c[1] + d[1], c[2] + d[2]];
                if !in_aabb(n) || !model.passes(n) {
                    continue;
                }
                let nl = l - 1;
                let e = light.entry(n).or_insert(0);
                if nl > *e {
                    *e = nl;
                    queue.push_back((n, nl));
                }
            }
        }
        light
    }

    /// A room with a glass roof, a glowstone in one corner, a lantern hung in
    /// another and a chimney of glass reaching the sky — enough shapes that
    /// opacity, emission and sky exposure all have something to say.
    fn mixed_room() -> BTreeMap<[i32; 3], String> {
        let mut m = room(9, 6, 9, false);
        for x in 3..=5 {
            for z in 3..=5 {
                m.insert([x, 5, z], "minecraft:glass".to_string());
            }
        }
        m.insert([1, 1, 1], "minecraft:glowstone".to_string());
        m.insert([7, 4, 7], "minecraft:lantern[hanging=true]".to_string());
        m.insert([2, 2, 6], "minecraft:oak_fence".to_string());
        m.insert([6, 3, 2], "minecraft:iron_bars".to_string());
        m
    }

    /// A sealed corridor twenty cells long with one emitter at the end of it, so
    /// the answer holds the WHOLE falloff: every value from the source down to 1,
    /// and then the dark beyond where it runs out.
    ///
    /// `mixed_room` alone cannot see the last step. Everything in it is within
    /// reach of a source, so a flood that stopped one level early — never letting
    /// a cell at 2 light its neighbour to 1 — measured the room exactly right and
    /// the comparison below stayed green. A test that cannot fail on the dimmest
    /// step is not testing the falloff.
    fn falloff_corridor() -> BTreeMap<[i32; 3], String> {
        let mut m = room(22, 4, 3, false);
        m.insert([1, 1, 1], "minecraft:glowstone".to_string());
        m
    }

    #[test]
    fn the_dense_field_measures_what_the_spec_flood_measures() {
        for (what, blocks) in [
            ("mixed room", mixed_room()),
            ("falloff", falloff_corridor()),
        ] {
            let model = LightModel::from_blocks(blocks);
            for sky in [0u8, 4, 7, 12, 15] {
                assert_eq!(
                    model.flood(sky),
                    reference_flood(&model, sky),
                    "the dense field and the spec flood disagree over the {what} at sky {sky}"
                );
            }
        }
        // The falloff really does reach the dimmest step, or the comparison above
        // is green about a shape it never met.
        let dim = LightModel::from_blocks(falloff_corridor()).flood(0);
        let mut seen = [false; 16];
        for &l in dim.values() {
            seen[l as usize] = true;
        }
        for (l, reached) in seen.iter().enumerate().skip(1) {
            assert!(reached, "no cell of the falloff corridor measures {l}");
        }
    }

    #[test]
    fn a_placed_fixture_extends_the_field_to_what_a_reflood_would_say() {
        // Every block the fixture registry writes, at cells the pass really uses:
        // air cells whose passability the fixture does not change.
        let writes: [([i32; 3], &str); 4] = [
            ([2, 1, 2], "minecraft:torch"),
            ([4, 2, 6], "minecraft:wall_torch[facing=east]"),
            ([6, 4, 4], "minecraft:lantern[hanging=true]"),
            ([3, 1, 7], "minecraft:campfire[lit=true]"),
        ];
        for sky in [0u8, 4, 15] {
            let mut model = LightModel::from_blocks(mixed_room());
            let mut field = LightField::new(&model, sky);
            for (c, block) in writes {
                model.set(c, block);
                field.set(c, block);
                let fresh = LightField::new(&model, sky);
                assert_eq!(
                    field.light, fresh.light,
                    "extending the field after writing {block} at {c:?} (sky {sky}) \
                     is not what a reflood measures"
                );
            }
            // …and the whole run agrees with the independent flood as well.
            assert_eq!(field.clone_map(), reference_flood(&model, sky));
        }
    }

    #[test]
    fn a_write_that_darkens_the_room_floods_the_field_again() {
        // The extension is only sound while the write cannot make anything
        // dimmer. Blocking a glass roof with stone can: the registry's own
        // fixtures cannot (each emits 14 or 15, which is at least what any cell
        // could have been conducting), so this case is constructed rather than
        // reached from `relight_area` — what it proves is that the field does not
        // simply keep the brighter answer it already had.
        let sky = 15;
        let mut model = LightModel::from_blocks(mixed_room());
        let mut field = LightField::new(&model, sky);
        let under_roof = [4, 4, 4];
        let before = field.light_at(under_roof);
        assert!(before > 0, "the glass roof lights the cell under it");
        for x in 3..=5 {
            for z in 3..=5 {
                let c = [x, 5, z];
                model.set(c, "minecraft:stone");
                field.set(c, "minecraft:stone");
            }
        }
        assert!(
            field.light_at(under_roof) < before,
            "roofing the room over left the cell under it as bright as before"
        );
        assert_eq!(field.clone_map(), reference_flood(&model, sky));
    }

    #[test]
    fn a_shroomlight_written_over_glass_agrees_with_a_reflood() {
        // The one production write that changes a cell's opacity: `shroomlight`
        // embeds by replacing a nav-solid block, and a nav-solid block is not
        // necessarily an opaque one.
        for sky in [0u8, 4, 15] {
            let mut model = LightModel::from_blocks(mixed_room());
            let mut field = LightField::new(&model, sky);
            for c in [[4, 5, 4], [2, 2, 6], [6, 3, 2]] {
                model.set(c, "minecraft:shroomlight");
                field.set(c, "minecraft:shroomlight");
            }
            assert_eq!(
                field.clone_map(),
                reference_flood(&model, sky),
                "a shroomlight over a light-passing solid (sky {sky})"
            );
        }
    }

    /// A floor with a glowstone standing on it as the tallest block, and an unlit
    /// stone beside it at the same height. The cell a body stands in on top of
    /// either is one above the occupied box.
    fn lamp_on_top() -> BTreeMap<[i32; 3], String> {
        let mut m = BTreeMap::new();
        for x in 0..3 {
            for z in 0..3 {
                m.insert([x, 0, z], "minecraft:stone".to_string());
            }
        }
        m.insert([1, 1, 1], "minecraft:glowstone".to_string());
        m.insert([2, 1, 2], "minecraft:stone".to_string());
        m
    }

    #[test]
    fn the_cell_on_the_tallest_block_reads_the_light_it_has() {
        let model = LightModel::from_blocks(lamp_on_top());
        let on_lamp = [1, 2, 1];
        let on_stone = [2, 2, 2];
        // Block light only: the glowstone below lights the cell on it to 14, and
        // the cell on the stone beside it, three steps away through air, to 12.
        let field = LightField::new(&model, 0);
        assert_eq!(field.light_at(on_lamp), 14, "the cell on the glowstone");
        assert_eq!(
            field.light_at(on_stone),
            12,
            "the cell on the stone beside it"
        );
        let flooded = model.flood(0);
        assert_eq!(flooded.get(&on_lamp).copied(), Some(14));
        assert_eq!(flooded.get(&on_stone).copied(), Some(12));
        // Sky light: the top of the build is open sky.
        for sky in [4u8, 15] {
            let field = LightField::new(&model, sky);
            assert_eq!(field.light_at(on_stone), sky.max(12), "sky {sky}");
            assert_eq!(field.light_at(on_lamp), sky.max(14), "sky {sky}");
        }
        // The brightness survey DW0211 reads finds neither cell dark.
        let cells = BTreeSet::from([on_lamp, on_stone]);
        let s = DarkSurvey::measure(&model, &cells, 0, 12);
        assert_eq!(s.examined, 2);
        assert!(s.dark.is_empty(), "{:?}", s.dark);
        // …and the dense field still agrees with the spec flood, top layer included.
        for sky in [0u8, 4, 15] {
            assert_eq!(model.flood(sky), reference_flood(&model, sky), "sky {sky}");
        }
    }

    #[test]
    fn a_dark_cell_on_an_unlit_tallest_block_still_reads_dark() {
        // A floor twenty-five long with a glowstone at one end and a stone pillar,
        // the tallest block, at the other: the cell on the pillar is 26 steps from
        // the source, beyond the reach of any light.
        let mut m = BTreeMap::new();
        for x in 0..25 {
            m.insert([x, 0, 0], "minecraft:stone".to_string());
        }
        m.insert([0, 1, 0], "minecraft:glowstone".to_string());
        m.insert([24, 1, 0], "minecraft:stone".to_string());
        m.insert([24, 2, 0], "minecraft:stone".to_string());
        let model = LightModel::from_blocks(m);
        let on_pillar = [24, 3, 0];
        let field = LightField::new(&model, 0);
        assert_eq!(field.light_at(on_pillar), 0);
        assert_eq!(model.flood(0).get(&on_pillar), None);
        let s = DarkSurvey::measure(&model, &BTreeSet::from([on_pillar]), 0, 1);
        assert_eq!(s.dark.get(&on_pillar).copied(), Some(0));
        // Nothing above the field is invented: two above the box is outside it.
        assert_eq!(field.light_at([24, 4, 0]), 0);
        assert_eq!(model.flood(0), reference_flood(&model, 0));
    }

    #[test]
    fn the_lowest_and_side_faces_of_the_box_read_their_light() {
        // A glowstone in each bottom corner of the box and one on each x/z face:
        // every one of those boundary cells is inside the field and reads its own
        // emission, and its in-box neighbour reads one less.
        let mut m = BTreeMap::new();
        for x in 0..5 {
            for z in 0..5 {
                m.insert([x, 0, z], "minecraft:stone".to_string());
            }
        }
        let lamps = [
            [0, 0, 0],
            [4, 0, 4],
            [0, 1, 2],
            [4, 1, 2],
            [2, 1, 0],
            [2, 1, 4],
        ];
        for c in lamps {
            m.insert(c, "minecraft:glowstone".to_string());
        }
        let model = LightModel::from_blocks(m);
        assert_eq!((model.min, model.max), ([0, 0, 0], [4, 1, 4]));
        let field = LightField::new(&model, 0);
        for c in lamps {
            assert_eq!(field.light_at(c), 15, "the glowstone at {c:?}");
        }
        assert_eq!(field.light_at([1, 1, 2]), 14, "beside the x-min face lamp");
        assert_eq!(field.light_at([3, 1, 2]), 14, "beside the x-max face lamp");
        assert_eq!(field.light_at([2, 1, 1]), 14, "beside the z-min face lamp");
        assert_eq!(field.light_at([2, 1, 3]), 14, "beside the z-max face lamp");
        // Outside the box on the bottom and side faces is not the world.
        for c in [[2, -1, 2], [-1, 1, 2], [5, 1, 2], [2, 1, -1], [2, 1, 5]] {
            assert_eq!(field.light_at(c), 0, "{c:?} is outside the field");
        }
        assert_eq!(model.flood(0), reference_flood(&model, 0));
    }

    #[test]
    fn sky_open_only_under_open_column() {
        let open = LightModel::from_blocks(room(5, 5, 5, true));
        // Interior floor cell has open sky above (no ceiling).
        assert!(open.sky_open([2, 1, 2]));
        let closed = LightModel::from_blocks(room(5, 5, 5, false));
        // A ceiling blocks the sky.
        assert!(!closed.sky_open([2, 1, 2]));
    }

    // --- Criterion 2: declared lantern reaches min_light, fixtures only ---

    #[test]
    fn crit2_declared_lantern_reaches_min_light() {
        let map = room(9, 5, 9, false); // enclosed, unlit
        let model_map = map.clone();
        let nav = nav_of(&map);
        let reachable = reachable_of(&map);
        let (amin, amax) = bounds(&map);
        let mut model = LightModel::from_blocks(model_map);
        let mut out = Relight::default();
        let spec = AreaLighting {
            fixture: Fixture::Lantern,
            min_light: 7,
        };
        relight_area(
            &mut model,
            &nav,
            &reachable,
            &BTreeSet::new(),
            "area/hall",
            delvewright_dsl::Placement::Prefabs,
            spec,
            0,
            amin,
            amax,
            &mut out,
        );
        assert!(
            out.diagnostics.is_empty(),
            "must satisfy: {:?}",
            out.diagnostics
        );
        assert!(!out.placements.is_empty(), "expected fixtures placed");
        for p in &out.placements {
            assert!(
                p.block.starts_with("minecraft:lantern"),
                "only registry lantern fixtures, got {}",
                p.block
            );
        }
        assert!(
            min_reachable_light(&model, &reachable, 0) >= 7,
            "every reachable cell must reach min_light 7"
        );
    }

    // --- Criterion 4: dark seam between two lit ends gets a fixture ---

    #[test]
    fn crit4_dark_seam_corridor_gets_a_fixture() {
        let mut map = room(21, 5, 3, false);
        map.insert([1, 3, 1], "minecraft:glowstone".to_string());
        map.insert([19, 3, 1], "minecraft:glowstone".to_string());
        let nav = nav_of(&map);
        let reachable = reachable_of(&map);
        let (amin, amax) = bounds(&map);
        // Seam (mid-corridor) is dark before relight.
        let pre = LightModel::from_blocks(map.clone());
        assert!(pre.flood(0).get(&[10, 1, 1]).copied().unwrap_or(0) < 7);
        let mut model = LightModel::from_blocks(map);
        let mut out = Relight::default();
        relight_area(
            &mut model,
            &nav,
            &reachable,
            &BTreeSet::new(),
            "area/corridor",
            delvewright_dsl::Placement::Prefabs,
            AreaLighting {
                fixture: Fixture::Torch,
                min_light: 7,
            },
            0,
            amin,
            amax,
            &mut out,
        );
        assert!(out.diagnostics.is_empty(), "{:?}", out.diagnostics);
        assert!(
            out.placements.iter().any(|p| (7..=13).contains(&p.pos[0])),
            "expected a fixture in the dark seam region, got {:?}",
            out.placements
        );
        assert!(min_reachable_light(&model, &reachable, 0) >= 7);
    }

    // --- Criterion 6: dark undeclared area → DW0210 ---

    #[test]
    fn crit6_dark_undeclared_is_dw0210() {
        let map = room(7, 5, 7, false); // enclosed, unlit
        let model = LightModel::from_blocks(map.clone());
        let reachable = reachable_of(&map);
        let diag = undeclared_diag(
            &model,
            &nav_of(&map),
            &reachable,
            0,
            false,
            "area/crypt",
            delvewright_dsl::Placement::Prefabs,
        );
        assert!(diag.is_some());
        assert_eq!(diag.unwrap().code, DW_DARK_UNMITIGATED);
    }

    /// **A prefab campaign is still offered all three ways**, byte-for-byte.
    ///
    /// The refusal's remedy is a function of the campaign's placement authority;
    /// the arm a prefab campaign takes offers the same three surfaces, names the
    /// same field, and prints the same "no `lighting` and no `mitigation`"
    /// subject it always did.
    ///
    /// The prescription is asserted whole rather than by clause, because the
    /// defect this guards against is a surface silently dropped from the list
    /// while the count beside it stays at three.
    #[test]
    fn dw0210_offers_a_prefab_campaign_every_way_it_always_had() {
        let map = room(7, 5, 7, false);
        let model = LightModel::from_blocks(map.clone());
        let reachable = reachable_of(&map);
        let msg = undeclared_diag(
            &model,
            &nav_of(&map),
            &reachable,
            0,
            false,
            "area/crypt",
            delvewright_dsl::Placement::Prefabs,
        )
        .expect("an enclosed unlit room is dark")
        .message;
        assert!(
            msg.contains("with no `lighting` and no `mitigation` declaration."),
            "a prefab campaign has both surfaces, so the subject names both: {msg}"
        );
        let expected = "Mitigate each area one of three ways: declare `world.areas[].lighting` \
                        (a relight `fixture` + `min_light`) for it, brighten the scene \
                        (`world.time`/`weather`), or declare `world.areas[].mitigation: \
                        \"night-vision\"` on it (the compiler then emits a clocked `effect give \
                        … night_vision` over its bounds) — or re-arrange the room, or raise the \
                        density of what is already lit in it, and measure again. A renamed \
                        potion in a class kit is NOT a mitigation — it grants nothing. Do NOT \
                        lower `DARK_THRESHOLD` or trim the reachable set — the darkness is real \
                        (spec-0010 DW0210)";
        let tail = &msg[msg.find("Mitigate each area").expect("the tail is there")..];
        assert_eq!(tail, expected);
    }

    /// **A derived map is offered only the surfaces it has.**
    ///
    /// Reproduced before this was written: a site-plan campaign with no
    /// `lighting` on its plan and `world.time: night` refused with *"declare
    /// `world.areas[].lighting` … or declare `world.areas[].mitigation`"* — two
    /// prescriptions `DW0839` and `DW0160` refuse — and never named the one
    /// document that would have worked. `mitigation` lives on an `areas[]`
    /// entry, which such a campaign is required to leave empty, so it is a
    /// capability a derived map does not have rather than a wording question.
    #[test]
    fn dw0210_on_a_derived_map_names_the_plan_and_drops_the_mitigation_it_cannot_declare() {
        let map = room(7, 5, 7, false);
        let model = LightModel::from_blocks(map.clone());
        let reachable = reachable_of(&map);
        let msg = undeclared_diag(
            &model,
            &nav_of(&map),
            &reachable,
            0,
            false,
            delvewright_dsl::SITE_AREA,
            delvewright_dsl::Placement::SitePlan,
        )
        .expect("an enclosed unlit room is dark")
        .message;
        assert!(
            msg.contains("declare the site plan's `lighting`"),
            "the one reachable declaration must be named: {msg}"
        );
        assert!(
            !msg.contains("world.areas"),
            "`DW0839` refuses `areas[]` here, so nothing may send the author to it: {msg}"
        );
        assert!(
            !msg.contains("mitigation: "),
            "a derived map has no per-area `mitigation` surface to declare: {msg}"
        );
        assert!(
            msg.contains("one of two ways"),
            "the count moves with the list of ways actually offered: {msg}"
        );
    }

    /// The `DW0211` half of the same pair: only the FIELD moves.
    #[test]
    fn dw0211_names_the_document_this_campaign_declares_lighting_in() {
        assert_eq!(
            delvewright_dsl::Placement::Prefabs.lighting_field(),
            "`world.areas[].lighting`"
        );
        assert_eq!(
            delvewright_dsl::Placement::SitePlan.lighting_field(),
            "the site plan's `lighting`"
        );
    }

    // --- Criterion 5: night-vision kit suppresses DW0210 ---

    #[test]
    fn crit5_night_vision_suppresses_dw0210() {
        let map = room(7, 5, 7, false);
        let model = LightModel::from_blocks(map.clone());
        let reachable = reachable_of(&map);
        assert!(
            undeclared_diag(
                &model,
                &nav_of(&map),
                &reachable,
                0,
                true,
                "area/crypt",
                delvewright_dsl::Placement::Prefabs
            )
            .is_none(),
            "night vision must mitigate an undeclared dark area"
        );
    }

    // --- Criterion 3: a sealed dark cavity is never counted ---

    #[test]
    fn crit3_sealed_cavity_not_counted() {
        // A lit main room plus a fully sealed (unreachable) dark air pocket: a
        // detached 3×3×3 stone cube with a hollow air centre (the hollow-statue
        // false-dark class). The cavity is enclosed on all six sides by stone.
        let mut map = room(9, 5, 9, false);
        map.insert([4, 3, 4], "minecraft:glowstone".to_string()); // light the room
        for dx in 0..3 {
            for dy in 0..3 {
                for dz in 0..3 {
                    map.insert([20 + dx, dy, 20 + dz], "minecraft:stone".to_string());
                }
            }
        }
        map.remove(&[21, 1, 21]); // hollow the cube's centre → a sealed dark cell
        let model = LightModel::from_blocks(map.clone());
        let reachable = reachable_of(&map);
        // The sealed cell is dark but not a reachable walkable cell.
        assert!(model.flood(0).get(&[21, 1, 21]).copied().unwrap_or(0) < 3);
        assert!(!reachable.contains(&[21, 1, 21]));
        // The lit room measures clean despite the dark sealed pocket.
        assert!(
            undeclared_diag(
                &model,
                &nav_of(&map),
                &reachable,
                0,
                false,
                "area/room",
                delvewright_dsl::Placement::Prefabs
            )
            .is_none(),
            "a sealed dark cavity must not trip DW0210"
        );
    }

    // --- Criterion 7: declared fixture with no valid site → DW0211 ---

    #[test]
    fn crit7_unsatisfiable_is_dw0211() {
        // A tiny dark floating platform: every air cell is a required path cell, so
        // no off-path torch site exists and there is no wall to mount a wall torch.
        let mut map = BTreeMap::new();
        for x in 0..3 {
            for z in 0..3 {
                map.insert([x, 0, z], "minecraft:stone".to_string());
            }
        }
        let nav = nav_of(&map);
        let reachable = reachable_of(&map);
        let (amin, amax) = bounds(&map);
        // Mark every reachable + head cell required (and the air above), leaving no
        // free site.
        let mut required: BTreeSet<[i32; 3]> = BTreeSet::new();
        for &c in &reachable {
            required.insert(c);
            required.insert([c[0], c[1] + 1, c[2]]);
        }
        let mut model = LightModel::from_blocks(map);
        let mut out = Relight::default();
        relight_area(
            &mut model,
            &nav,
            &reachable,
            &required,
            "area/ledge",
            delvewright_dsl::Placement::Prefabs,
            AreaLighting {
                fixture: Fixture::Torch,
                min_light: 7,
            },
            0,
            amin,
            amax,
            &mut out,
        );
        assert!(
            out.diagnostics
                .iter()
                .any(|d| d.code == DW_RELIGHT_UNSATISFIABLE),
            "expected DW0211, got {:?} / placements {:?}",
            out.diagnostics,
            out.placements
        );
    }

    // --- Criterion 9: sky-open shore at (noon, clear) needs no fixtures ---

    #[test]
    fn crit9_sky_shore_noon_clear_no_fixtures() {
        let map = room(9, 5, 9, true); // open top → sky-lit
        let nav = nav_of(&map);
        let reachable = reachable_of(&map);
        let (amin, amax) = bounds(&map);
        let sky = effective_sky(WorldTime::Noon, WorldWeather::Clear); // 15
        let mut model = LightModel::from_blocks(map);
        let mut out = Relight::default();
        relight_area(
            &mut model,
            &nav,
            &reachable,
            &BTreeSet::new(),
            "area/shore",
            delvewright_dsl::Placement::Prefabs,
            AreaLighting {
                fixture: Fixture::Torch,
                min_light: 7,
            },
            sky,
            amin,
            amax,
            &mut out,
        );
        assert!(
            out.placements.is_empty(),
            "sky-lit noon shore needs no fixtures: {:?}",
            out.placements
        );
        assert!(out.diagnostics.is_empty());
    }

    // --- Criterion 10: same shore under midnight demands mitigation ---

    #[test]
    fn crit10_sky_shore_midnight_demands_mitigation() {
        let map = room(9, 5, 9, true);
        let nav = nav_of(&map);
        let reachable = reachable_of(&map);
        let (amin, amax) = bounds(&map);
        let sky_night = effective_sky(WorldTime::Midnight, WorldWeather::Clear); // 4
        // Under a min_light-7 declaration, the sky-lit shore is deficient at night.
        let pre = LightModel::from_blocks(map.clone());
        assert!(min_reachable_light(&pre, &reachable, sky_night) < 7);
        let mut model = LightModel::from_blocks(map);
        let mut out = Relight::default();
        relight_area(
            &mut model,
            &nav,
            &reachable,
            &BTreeSet::new(),
            "area/shore",
            delvewright_dsl::Placement::Prefabs,
            AreaLighting {
                fixture: Fixture::Torch,
                min_light: 7,
            },
            sky_night,
            amin,
            amax,
            &mut out,
        );
        assert!(
            !out.placements.is_empty(),
            "midnight sky shore must demand fixtures"
        );
        assert!(min_reachable_light(&model, &reachable, sky_night) >= 7);
    }

    // --- Criterion 1: relight is deterministic (byte-identical placements) ---

    #[test]
    fn crit1_relight_is_deterministic() {
        let build = || {
            let map = room(11, 5, 11, false);
            let nav = nav_of(&map);
            let reachable = reachable_of(&map);
            let (amin, amax) = bounds(&map);
            let mut model = LightModel::from_blocks(map);
            let mut out = Relight::default();
            relight_area(
                &mut model,
                &nav,
                &reachable,
                &BTreeSet::new(),
                "area/hall",
                delvewright_dsl::Placement::Prefabs,
                AreaLighting {
                    fixture: Fixture::Lantern,
                    min_light: 9,
                },
                0,
                amin,
                amax,
                &mut out,
            );
            out.placements
        };
        assert_eq!(
            build(),
            build(),
            "relight placements must be byte-identical"
        );
    }

    // -----------------------------------------------------------------------
    // Occupancy-coupling invariant: nav-passable ⇒ light-passing
    // -----------------------------------------------------------------------

    /// The opacity table agrees with vanilla 1.21.11 for every block class the nav
    /// model leaves passable, and still calls a full solid cube opaque.
    ///
    /// Evidence: `filterLight` in the pinned `minecraft-data` 1.21.9 block dump
    /// (`harness/node_modules/minecraft-data/.../pc/1.21.9/blocks.json`) — 0 for
    /// every pressure plate, `tripwire`, `tripwire_hook`, every carpet, `snow`
    /// (the layer block) and every fence gate; 15 for the control cubes below.
    #[test]
    fn passes_light_matches_vanilla_filter_light() {
        // Trap triggers — the reported false-dark class (DW0342 needs these cells
        // walkable, so the light model must not call them opaque).
        for id in [
            "minecraft:oak_pressure_plate",
            "minecraft:oak_pressure_plate[powered=false]",
            "minecraft:stone_pressure_plate[powered=true]",
            "minecraft:polished_blackstone_pressure_plate",
            "minecraft:heavy_weighted_pressure_plate",
            "minecraft:light_weighted_pressure_plate",
            "minecraft:tripwire",
            "minecraft:tripwire[attached=true,powered=false]",
            "minecraft:tripwire_hook[facing=north]",
        ] {
            assert!(passes_light(id), "{id} is filterLight=0 in vanilla");
        }
        // Thin decoration (`is_thin_decoration`): carpets + shallow snow layers.
        for id in [
            "minecraft:white_carpet",
            "minecraft:black_carpet",
            "minecraft:moss_carpet",
            "minecraft:pale_moss_carpet[bottom=true]",
            "minecraft:snow",
            "minecraft:snow[layers=1]",
        ] {
            assert!(passes_light(id), "{id} is filterLight=0 in vanilla");
        }
        // A full snow layer is a solid-render cube: `getLightBlock()` 15 in the
        // pinned jar's light-block table (minecraft-data's per-block
        // `filterLight` 0 is the default state's, one layer).
        assert!(
            !passes_light("minecraft:snow[layers=8]"),
            "snow at 8 layers stops light in the pinned jar"
        );
        // No-collision vegetation: nav-passable feet cells, all
        // filterLight=0 in vanilla — the class, not a per-generator id list.
        for id in [
            "minecraft:pink_petals",
            "minecraft:tall_grass",
            "minecraft:large_fern",
            "minecraft:poppy",
            "minecraft:oxeye_daisy",
            "minecraft:cornflower",
            "minecraft:oak_sapling",
            "minecraft:wheat[age=3]",
            "minecraft:sweet_berry_bush",
        ] {
            assert!(passes_light(id), "{id} is filterLight=0 in vanilla");
        }
        // Fence gates — open = a passable threshold, closed = passable-with-use;
        // every wood passes light.
        for id in [
            "minecraft:oak_fence_gate",
            "minecraft:spruce_fence_gate[open=true]",
            "minecraft:dark_oak_fence_gate[facing=east,open=false]",
            "minecraft:warped_fence_gate",
        ] {
            assert!(passes_light(id), "{id} is filterLight=0 in vanilla");
        }
        // Control: full solid-render cubes stay opaque (filterLight=15). Note
        // `snow_block` is a full cube and must NOT be caught by the `snow` entry.
        for id in [
            "minecraft:stone",
            "minecraft:dirt",
            "minecraft:oak_planks",
            "minecraft:cobblestone",
            "minecraft:deepslate",
            "minecraft:sand",
            "minecraft:gravel",
            "minecraft:obsidian",
            "minecraft:snow_block",
        ] {
            assert!(!passes_light(id), "{id} is filterLight=15 in vanilla");
        }
    }

    /// **The invariant** (see [`passes_light`]): if
    /// [`crate::compiler::assembled::occupancy_of`] leaves a block's cell player-occupiable
    /// — absent from `solid`/`tall`/`flooded`, i.e. free air or a passable-with-use
    /// fence gate — then that block MUST pass light, or the gate measures a cell
    /// the player really stands in at light 0 and manufactures a `DW0210`.
    ///
    /// The candidates are **every state of every block the pinned registry
    /// names**, each driven through the real classifier over a one-cell world, so
    /// a passability change that forgets the light model fails here rather than
    /// in a campaign. A hand-picked candidate list is how signs, banners, buttons,
    /// levers, rails, redstone dust, `light`, `structure_void` and several torch
    /// variants stayed walkable and opaque while this test passed.
    #[test]
    fn every_nav_passable_block_passes_light() {
        let registry = delvewright_dsl::blocks::BlockRegistry::v1_21_11();
        let cell = [0, 0, 0];
        let (mut states, mut passable) = (0usize, 0usize);
        let mut passable_ids: BTreeSet<&str> = BTreeSet::new();
        let mut offenders: Vec<String> = Vec::new();
        for id in registry.ids() {
            let props = registry.properties(id).cloned().unwrap_or_default();
            let mut names = vec![String::new()];
            for (k, values) in &props {
                names = names
                    .iter()
                    .flat_map(|n| {
                        values.iter().map(move |v| {
                            let sep = if n.is_empty() { "" } else { "," };
                            format!("{n}{sep}{k}={v}")
                        })
                    })
                    .collect();
            }
            for state in names {
                let name = if state.is_empty() {
                    id.to_string()
                } else {
                    format!("{id}[{state}]")
                };
                states += 1;
                let mut map = BTreeMap::new();
                map.insert(cell, name.clone());
                let occ = crate::compiler::assembled::occupancy_of(map, &BTreeSet::new());
                // Player-occupiable: nothing a walker is blocked by lives here. A
                // closed fence gate is in `use_gates`, which the player walks through.
                let blocked = occ.solid.contains(&cell)
                    || occ.tall.contains(&cell)
                    || occ.flooded.contains(&cell);
                if blocked {
                    continue;
                }
                passable += 1;
                passable_ids.insert(id);
                if !passes_light(&name) {
                    offenders.push(name);
                }
            }
        }
        println!(
            "nav-passable ⇒ light-passing: {passable} passable state(s) of {} block(s), \
             out of {states} state(s) of {} block(s) in the pinned registry",
            passable_ids.len(),
            registry.len()
        );
        assert!(
            !registry.is_empty() && states >= registry.len(),
            "the enumeration bound {states} state(s) over {} block(s)",
            registry.len()
        );
        // The classes this test once could not see are among the candidates.
        for id in [
            "minecraft:oak_sign",
            "minecraft:white_wall_banner",
            "minecraft:stone_button",
            "minecraft:lever",
            "minecraft:rail",
            "minecraft:redstone_wire",
            "minecraft:light",
            "minecraft:structure_void",
            "minecraft:copper_wall_torch",
        ] {
            assert!(
                passable_ids.contains(id),
                "`{id}` must be a nav-passable candidate here"
            );
        }
        assert!(
            offenders.is_empty(),
            "occupancy leaves {} state(s) player-occupiable that the light model calls \
             opaque — a player standing there is measured at light 0 and trips a false \
             DW0210. First ten: {:?}",
            offenders.len(),
            &offenders[..offenders.len().min(10)]
        );
    }

    /// **The model never passes light the pinned game stops** — the
    /// direction a lower bound on light may not err in (`DW0210`/`DW0211` are
    /// sound only while the model never overestimates). Over every state of
    /// every block the pinned registry names, a state [`passes_light`] calls
    /// light-passing has `getLightBlock()` below 15 in the pinned jar's
    /// light-block table, and the table holds it. Tinted glass is the
    /// specimen: looked through (`occlusion_table.rs`), and light-opaque.
    #[test]
    fn every_light_passing_state_passes_light_in_the_pinned_jar() {
        use delvewright_dsl::blockshape::{light_block, light_block_row_count};
        assert!(
            !passes_light("minecraft:tinted_glass"),
            "tinted glass stops light"
        );
        for id in [
            "minecraft:glass",
            "minecraft:white_stained_glass",
            "minecraft:glass_pane",
            "minecraft:iron_bars",
            "minecraft:lantern",
        ] {
            assert!(passes_light(id), "{id} passes light in the pinned jar");
        }
        let registry = delvewright_dsl::blocks::BlockRegistry::v1_21_11();
        let (mut states, mut passing) = (0usize, 0usize);
        let mut offenders: Vec<String> = Vec::new();
        for id in registry.ids() {
            let props = registry.properties(id).cloned().unwrap_or_default();
            let mut names = vec![String::new()];
            for (k, values) in &props {
                names = names
                    .iter()
                    .flat_map(|n| {
                        values.iter().map(move |v| {
                            let sep = if n.is_empty() { "" } else { "," };
                            format!("{n}{sep}{k}={v}")
                        })
                    })
                    .collect();
            }
            for state in names {
                let name = if state.is_empty() {
                    id.to_string()
                } else {
                    format!("{id}[{state}]")
                };
                states += 1;
                if !passes_light(&name) {
                    continue;
                }
                passing += 1;
                if !light_block(&name).is_some_and(|l| l.light_block < 15) {
                    offenders.push(name);
                }
            }
        }
        println!(
            "light-passing ⇒ light-passing in the pinned jar: {passing} light-passing \
             state(s) of {states} in the pinned registry, over {} light-block table row(s)",
            light_block_row_count()
        );
        assert!(
            states >= registry.len() && passing > 0 && light_block_row_count() > 1000,
            "the enumeration bound {passing} of {states} state(s)"
        );
        assert!(
            offenders.is_empty(),
            "the light model passes light through {} state(s) the pinned jar stops it at \
             (or does not hold) — a cell measured lit that the game leaves dark. First ten: {:?}",
            offenders.len(),
            &offenders[..offenders.len().min(10)]
        );
    }

    /// Red-before / green-after: a **roofed, lit** room whose floor carries a
    /// pressure-plate trap trigger. The trigger cell is a reachable walkable cell
    /// (nav keeps it passable on purpose, for the `DW0342` avoidability proof), so
    /// with the pre-fix table it measured light 0 and the whole area failed
    /// `DW0210` — a lighting failure invented by the model. After the fix the cell
    /// measures exactly what the same cell measures with plain air in it.
    #[test]
    fn trap_trigger_cell_measures_real_light_not_zero() {
        let plate = [2, 1, 2];
        let mut map = room(9, 5, 9, false); // roofed → no sky light
        map.insert([4, 3, 4], "minecraft:glowstone".to_string()); // the room's lamp
        let mut with_plate = map.clone();
        with_plate.insert(
            plate,
            "minecraft:oak_pressure_plate[powered=false]".to_string(),
        );

        // The trigger cell really is a reachable walkable cell under the shipped
        // collision model (this is what makes the false DW0210 reachable at all).
        let reachable = reachable_occ_of(&with_plate, [4, 1, 4]);
        let nav = nav_occ_of(&with_plate);
        assert!(
            reachable.contains(&plate),
            "the plate cell must stay walkable (DW0342 premise)"
        );

        // It measures the same light as the identical cell with air in it.
        let bare = LightModel::from_blocks(map).flood(0);
        let lit = LightModel::from_blocks(with_plate).flood(0);
        let expect = bare.get(&plate).copied().unwrap_or(0);
        assert!(expect >= DARK_THRESHOLD, "fixture must be genuinely lit");
        assert_eq!(
            lit.get(&plate).copied().unwrap_or(0),
            expect,
            "a pressure plate is transparent in vanilla (filterLight=0); its cell \
             must measure the room's real light, not 0"
        );

        // …and the area is clean.
        let model = LightModel::from_blocks({
            let mut m = room(9, 5, 9, false);
            m.insert([4, 3, 4], "minecraft:glowstone".to_string());
            m.insert(
                plate,
                "minecraft:oak_pressure_plate[powered=false]".to_string(),
            );
            m
        });
        assert!(
            undeclared_diag(
                &model,
                &nav,
                &reachable,
                0,
                false,
                "area/keep",
                delvewright_dsl::Placement::Prefabs
            )
            .is_none(),
            "a lit roofed room with a trap trigger must not trip DW0210"
        );
    }

    /// No over-correction: the same roofed room **without** a lamp is genuinely
    /// dark, and the transparent trap trigger does not launder that away —
    /// `DW0210` still fires, by code.
    #[test]
    fn dark_roofed_room_with_a_trap_trigger_still_fails_dw0210() {
        let plate = [2, 1, 2];
        let mut map = room(9, 5, 9, false); // roofed, unlit
        map.insert(
            plate,
            "minecraft:oak_pressure_plate[powered=false]".to_string(),
        );
        let reachable = reachable_occ_of(&map, [4, 1, 4]);
        assert!(reachable.contains(&plate));
        let nav = nav_occ_of(&map);
        let model = LightModel::from_blocks(map);
        let diag = undeclared_diag(
            &model,
            &nav,
            &reachable,
            0,
            false,
            "area/crypt",
            delvewright_dsl::Placement::Prefabs,
        )
        .expect("a genuinely dark roofed room must still fail");
        assert_eq!(diag.code, DW_DARK_UNMITIGATED);
    }

    /// The same fix for the other two nav-passable classes: a carpet and a closed
    /// fence gate on the critical path measure the room's real light too.
    #[test]
    fn carpet_and_fence_gate_cells_measure_real_light() {
        for block in [
            "minecraft:white_carpet",
            "minecraft:oak_fence_gate[open=false]",
            "minecraft:spruce_fence_gate[open=false]",
        ] {
            let cell = [2, 1, 2];
            let mut map = room(9, 5, 9, false);
            map.insert([4, 3, 4], "minecraft:glowstone".to_string());
            let bare = LightModel::from_blocks(map.clone()).flood(0);
            map.insert(cell, block.to_string());
            let got = LightModel::from_blocks(map).flood(0);
            assert_eq!(
                got.get(&cell).copied().unwrap_or(0),
                bare.get(&cell).copied().unwrap_or(0),
                "{block} is filterLight=0 in vanilla; its cell must measure real light"
            );
        }
    }

    /// A no-collision fixture on a lit room's floor is a cell a body walks
    /// through, so it must measure the room's real light: a sign, a banner, a
    /// button, a lever, a rail, redstone dust, a `light` block, a structure void
    /// and every torch variant. Each one is placed where a player stands, the area
    /// is surveyed exactly as the build surveys it, and `DW0210` must not fire.
    #[test]
    fn a_no_collision_fixture_on_a_lit_floor_is_not_dw0210() {
        for block in [
            "minecraft:oak_sign[rotation=0]",
            "minecraft:oak_wall_sign[facing=north]",
            "minecraft:white_banner",
            "minecraft:stone_button[face=floor]",
            "minecraft:lever[face=floor]",
            "minecraft:rail",
            "minecraft:powered_rail",
            "minecraft:redstone_wire",
            "minecraft:light[level=0]",
            "minecraft:structure_void",
            "minecraft:redstone_wall_torch[lit=false]",
            "minecraft:copper_torch",
            "minecraft:copper_wall_torch",
        ] {
            let cell = [2, 1, 2];
            let mut map = room(9, 5, 9, false); // roofed: no sky light
            map.insert([4, 3, 4], "minecraft:glowstone".to_string());
            map.insert(cell, block.to_string());
            let reachable = reachable_occ_of(&map, [4, 1, 4]);
            assert!(
                reachable.contains(&cell),
                "{block}: the nav model must leave its cell walkable"
            );
            let nav = nav_occ_of(&map);
            let model = LightModel::from_blocks(map);
            let diag = undeclared_diag(
                &model,
                &nav,
                &reachable,
                0,
                false,
                "area/hall",
                delvewright_dsl::Placement::Prefabs,
            );
            assert!(
                diag.is_none(),
                "{block}: a lit room with this fixture on its floor reported \
                 dark:\n{}",
                diag.map(|d| d.message).unwrap_or_default()
            );
        }
    }

    /// The corrected opacity table does not disturb determinism: the same input
    /// still yields byte-identical light everywhere, including the new classes.
    #[test]
    fn corrected_opacity_is_deterministic() {
        let build = || {
            let mut map = room(11, 5, 11, false);
            map.insert([5, 3, 5], "minecraft:glowstone".to_string());
            map.insert(
                [2, 1, 2],
                "minecraft:oak_pressure_plate[powered=false]".to_string(),
            );
            map.insert([8, 1, 8], "minecraft:white_carpet".to_string());
            map.insert(
                [2, 1, 8],
                "minecraft:spruce_fence_gate[open=true]".to_string(),
            );
            LightModel::from_blocks(map).flood(0)
        };
        assert_eq!(build(), build());
    }

    // -----------------------------------------------------------------------
    // The report a designer is handed: how much is dark, and where
    //
    // `DW0210` prescribes re-arranging the room. Every assertion below is
    // computed from the fixture it is about — a count written down beside the
    // fixture is green on a gate that binds nothing.
    // -----------------------------------------------------------------------

    /// [`room`], translated. Two of these far apart are two places a body can
    /// never walk between, which is what makes them separate areas.
    fn room_at(w: i32, h: i32, d: i32, off: [i32; 3]) -> BTreeMap<[i32; 3], String> {
        room(w, h, d, false)
            .into_iter()
            .map(|(c, b)| ([c[0] + off[0], c[1] + off[1], c[2] + off[2]], b))
            .collect()
    }

    /// A corridor `w` long, one cell wide, roofed (no sky light), with a
    /// glowstone at each of `lamps`. Floor at `y=0`, walkable cells at
    /// `[x, 1, 1]` for `x in 1..=w-2`, head room at `y=1..=2`, ceiling at `y=3`
    /// — two cells of interior height, because one leaves no head clearance and
    /// nothing in it is standable at all.
    fn corridor(w: i32, lamps: &[[i32; 3]]) -> BTreeMap<[i32; 3], String> {
        let mut m = room(w, 4, 3, false);
        for &l in lamps {
            m.insert(l, "minecraft:glowstone".to_string());
        }
        m
    }

    /// **How much** is dark, per area — the fact that separates "one stubborn
    /// corner" from "the whole tower is unlit", which call for opposite
    /// responses. Two unlit rooms of different sizes: both are named, each with
    /// its own count, and the bigger one is reported first.
    #[test]
    fn dw0210_reports_every_dark_area_with_its_own_size() {
        let mut map = room_at(11, 5, 11, [0, 0, 0]);
        map.extend(room_at(7, 5, 7, [40, 0, 0]));
        let nav = nav_of(&map);
        let model = LightModel::from_blocks(map.clone());

        let big_cells = nav.body_region(&[[5, 1, 5]]);
        let small_cells = nav.body_region(&[[43, 1, 3]]);
        assert!(
            big_cells.len() > small_cells.len() && !small_cells.is_empty(),
            "fixture: two enclosed rooms of different sizes, got {} and {}",
            big_cells.len(),
            small_cells.len()
        );
        assert!(
            big_cells.is_disjoint(&small_cells),
            "fixture: the two rooms must not be connected"
        );

        let big = survey_undeclared(&model, &mut None, &big_cells, 0, false);
        let small = survey_undeclared(&model, &mut None, &small_cells, 0, false);
        assert_eq!(big.dark.len(), big_cells.len(), "the big room is all dark");
        assert_eq!(
            small.dark.len(),
            small_cells.len(),
            "and so is the small one"
        );

        let areas = BTreeMap::from([(whole("area/annex"), small), (whole("area/hall"), big)]);
        let diag = dark_diagnostic(&areas, &nav, 0, delvewright_dsl::Placement::Prefabs)
            .expect("two dark rooms must fail the gate");
        assert_eq!(diag.code, DW_DARK_UNMITIGATED);
        let m = &diag.message;

        // Both places are named — the whole point. Before this, the build failed
        // on one diagnostic and the alphabetically-first area's message was the
        // only one anyone saw.
        let hall = m
            .find(&format!(
                "area `area/hall`: {n} of {n} measured cell(s) dark",
                n = big_cells.len()
            ))
            .unwrap_or_else(|| panic!("the big room and its count are missing:\n{m}"));
        let annex = m
            .find(&format!(
                "area `area/annex`: {n} of {n} measured cell(s) dark",
                n = small_cells.len()
            ))
            .unwrap_or_else(|| panic!("the small room and its count are missing:\n{m}"));
        assert!(
            hall < annex,
            "worst first: the bigger dark area is the one whose remedy is a different act\n{m}"
        );
        assert!(
            m.contains(&format!(
                "2 area(s) measure dark: {t} of the {t} reachable walkable cell(s)",
                t = big_cells.len() + small_cells.len()
            )),
            "the campaign-wide total is missing:\n{m}"
        );
    }

    /// **Where**: the dark cells grouped into places, not listed as coordinates.
    /// One corridor, one lamp in the middle, dark at both ends — one area, two
    /// rooms, and the report says two.
    #[test]
    fn dw0210_groups_dark_cells_into_the_places_they_are_in() {
        let map = corridor(31, &[[15, 3, 1]]);
        let nav = nav_of(&map);
        let model = LightModel::from_blocks(map.clone());
        let reachable = nav.body_region(&[[15, 1, 1]]);
        let s = survey_undeclared(&model, &mut None, &reachable, 0, false);

        let regions = s.regions(&nav);
        assert_eq!(
            regions.len(),
            2,
            "fixture: a lamp mid-corridor leaves a dark run at each end, got {regions:?}"
        );
        assert_eq!(
            regions.iter().map(|r| r.cells).sum::<usize>(),
            s.dark.len(),
            "the regions must PARTITION the dark set — no cell counted twice, none dropped"
        );
        let (a, b) = (&regions[0], &regions[1]);
        assert!(
            a.hi[0] + 1 < b.lo[0] || b.hi[0] + 1 < a.lo[0],
            "fixture: the two dark runs are separated by lit corridor, got {a:?} and {b:?}"
        );
        for r in &regions {
            assert!(
                (0..3).all(|i| r.lo[i] <= r.darkest.0[i] && r.darkest.0[i] <= r.hi[i]),
                "a region's extent must contain its own darkest cell: {r:?}"
            );
        }

        let diag = dark_diagnostic(
            &BTreeMap::from([(whole("area/gallery"), s.clone())]),
            &nav,
            0,
            delvewright_dsl::Placement::Prefabs,
        )
        .expect("a dark-ended corridor must fail the gate");
        let m = &diag.message;
        assert!(
            m.contains(&format!("in {} contiguous region(s)", regions.len())),
            "the region count is missing:\n{m}"
        );
        for r in &regions {
            assert!(
                m.contains(&format!(
                    "- {c} cell(s) spanning {lo:?}..{hi:?}, darkest {dc:?} at light {dl}",
                    c = r.cells,
                    lo = r.lo,
                    hi = r.hi,
                    dc = r.darkest.0,
                    dl = r.darkest.1,
                )),
                "region {r:?} is missing from the report:\n{m}"
            );
        }
    }

    /// **The single-cell fact, kept.** One dark cell must still be named, and the
    /// report must not have become noise on the way: one region, one line.
    #[test]
    fn dw0210_still_names_the_one_cell_when_only_one_is_dark() {
        let map = corridor(15, &[[0, 1, 1]]);
        let nav = nav_of(&map);
        let model = LightModel::from_blocks(map.clone());
        let reachable = nav.body_region(&[[7, 1, 1]]);
        let s = survey_undeclared(&model, &mut None, &reachable, 0, false);
        assert_eq!(
            s.dark.len(),
            1,
            "fixture: a lamp at one end leaves exactly the far cell dark, got {:?}",
            s.dark
        );
        let (cell, level) = s.darkest().expect("one dark cell has a darkest");

        let diag = dark_diagnostic(
            &BTreeMap::from([(whole("area/hall"), s)]),
            &nav,
            0,
            delvewright_dsl::Placement::Prefabs,
        )
        .expect("one dark cell is still a failed build");
        let m = &diag.message;
        assert!(
            m.contains(&format!(
                "The darkest reachable walkable cell is at {cell:?}, measured at light {level}"
            )),
            "the exemplar cell is missing:\n{m}"
        );
        assert!(
            m.contains(&format!(
                "area `area/hall`: 1 of {} measured cell(s) dark, in 1 contiguous region(s)",
                reachable.len()
            )),
            "the one-cell count is missing:\n{m}"
        );
        assert_eq!(
            m.lines()
                .filter(|l| l.trim_start().starts_with("- "))
                .count(),
            1,
            "one dark cell must produce one region line, not a wall of them:\n{m}"
        );
    }

    /// A lit area reports nothing at all — the gate stays silent where it always
    /// was, and the report is not a thing that fires on its own.
    #[test]
    fn a_lit_area_produces_no_report() {
        let mut map = room(9, 5, 9, false);
        map.insert([4, 3, 4], "minecraft:glowstone".to_string());
        let nav = nav_of(&map);
        let model = LightModel::from_blocks(map.clone());
        let reachable = nav.body_region(&[[4, 1, 4]]);
        let s = survey_undeclared(&model, &mut None, &reachable, 0, false);
        assert!(!reachable.is_empty(), "fixture: the room is walkable");
        assert!(s.dark.is_empty(), "fixture: the room is lit");
        assert!(
            dark_diagnostic(
                &BTreeMap::from([(whole("area/hall"), s)]),
                &nav,
                0,
                delvewright_dsl::Placement::Prefabs
            )
            .is_none(),
            "a lit area must produce no diagnostic"
        );
    }

    /// **A truncated list says what it dropped.** More dark regions than the
    /// report lists: the ones it did not print are counted, in cells, in the
    /// message. A list silently cut at N reads as "here is everything".
    #[test]
    fn a_capped_region_list_states_what_it_dropped() {
        // Lamps every 26 cells leave a dark run between each pair and at both
        // ends — more runs than `DARK_REGIONS_LISTED`.
        let lamps: Vec<[i32; 3]> = (0..4).map(|i| [15 + 26 * i, 3, 1]).collect();
        let map = corridor(108, &lamps);
        let nav = nav_of(&map);
        let model = LightModel::from_blocks(map.clone());
        let reachable = nav.body_region(&[[15, 1, 1]]);
        let s = survey_undeclared(&model, &mut None, &reachable, 0, false);
        let regions = s.regions(&nav);
        assert!(
            regions.len() > DARK_REGIONS_LISTED,
            "fixture: more dark runs than the report lists, got {}",
            regions.len()
        );

        let diag = dark_diagnostic(
            &BTreeMap::from([(whole("area/undercroft"), s)]),
            &nav,
            0,
            delvewright_dsl::Placement::Prefabs,
        )
        .expect("a corridor with dark runs must fail the gate");
        let m = &diag.message;
        let dropped: usize = regions
            .iter()
            .skip(DARK_REGIONS_LISTED)
            .map(|r| r.cells)
            .sum();
        assert!(
            m.contains(&format!(
                "… and {k} further region(s) covering {dropped} cell(s), not listed",
                k = regions.len() - DARK_REGIONS_LISTED,
            )),
            "the cut list does not say what it cut:\n{m}"
        );
        assert!(
            m.contains(&format!("in {} contiguous region(s)", regions.len())),
            "the full region count must be stated even where the list is cut:\n{m}"
        );
    }

    /// The same obligation for the other cap: more dark areas than the report
    /// lists, and it says how many and how many cells they hold.
    #[test]
    fn a_capped_area_list_states_what_it_dropped() {
        let n = DARK_AREAS_LISTED + 1;
        let mut map = BTreeMap::new();
        for i in 0..n {
            map.extend(room_at(5, 4, 5, [20 * i as i32, 0, 0]));
        }
        let nav = nav_of(&map);
        let model = LightModel::from_blocks(map.clone());
        let mut areas = BTreeMap::new();
        for i in 0..n {
            let cells = nav.body_region(&[[20 * i as i32 + 2, 1, 2]]);
            assert!(!cells.is_empty(), "fixture: room {i} must be walkable");
            areas.insert(
                whole(&format!("area/cell-{i:02}")),
                survey_undeclared(&model, &mut None, &cells, 0, false),
            );
        }
        let dark_total: usize = areas.values().map(|s| s.dark.len()).sum();
        let diag = dark_diagnostic(&areas, &nav, 0, delvewright_dsl::Placement::Prefabs)
            .expect("nine unlit rooms must fail the gate");
        let m = &diag.message;
        assert!(
            m.contains(&format!("{n} area(s) measure dark: {dark_total} of the")),
            "the campaign-wide area and cell counts are missing:\n{m}"
        );
        let listed: usize = m
            .lines()
            .filter(|l| l.trim_start().starts_with("area `"))
            .count();
        assert_eq!(listed, DARK_AREAS_LISTED, "the list must be cut:\n{m}");
        // The report's own ordering, re-derived here rather than read off it.
        let mut order: Vec<(usize, String)> = areas
            .iter()
            .map(|(id, s)| (s.dark.len(), id.area.clone()))
            .collect();
        order.sort_by_key(|(c, id)| (std::cmp::Reverse(*c), id.clone()));
        let dropped: usize = order.iter().skip(DARK_AREAS_LISTED).map(|(c, _)| c).sum();
        assert!(
            m.contains(&format!(
                "… and {k} further dark area(s) covering {dropped} cell(s), not listed",
                k = n - DARK_AREAS_LISTED,
            )),
            "the cut area list does not say what it cut:\n{m}"
        );
    }

    /// Determinism (ADR-0006): the report is a pure function of the measurement.
    /// The grouping walk in particular must not depend on iteration order.
    #[test]
    fn the_dark_report_is_deterministic() {
        let map = corridor(31, &[[15, 3, 1]]);
        let nav = nav_of(&map);
        let model = LightModel::from_blocks(map.clone());
        let reachable = nav.body_region(&[[15, 1, 1]]);
        let build = || {
            let s = survey_undeclared(&model, &mut None, &reachable, 0, false);
            (
                s.regions(&nav),
                dark_diagnostic(
                    &BTreeMap::from([(whole("area/gallery"), s)]),
                    &nav,
                    0,
                    delvewright_dsl::Placement::Prefabs,
                )
                .map(|d| d.message),
            )
        };
        assert_eq!(build(), build());
    }

    /// **A relight fixture is classified by the collision table, like every
    /// block** ([`lit_world`]). A 1-wide, 2-high corridor: a hanging lantern
    /// at head height is a floor at 10/16 in that cell, so a body cannot pass
    /// under it — the game's lantern box is in the way — and the far end is cut
    /// off; a torch on the floor and a wall torch at head height leave the walk
    /// exactly as it was. The fixture carries no flag of its own saying whether
    /// it collides, so a perturbation that drops the placements from the walked
    /// world reds the lantern half of this test.
    #[test]
    fn a_fixture_reaches_the_walk_through_the_collision_table() {
        let mut blocks: BTreeMap<[i32; 3], String> = BTreeMap::new();
        for x in 0..=6 {
            blocks.insert([x, 64, 0], "minecraft:stone".to_string()); // floor
            blocks.insert([x, 67, 0], "minecraft:stone".to_string()); // ceiling
            for y in 65..=66 {
                blocks.insert([x, y, -1], "minecraft:stone".to_string());
                blocks.insert([x, y, 1], "minecraft:stone".to_string());
            }
        }
        let assembled = crate::compiler::assembled::Assembled {
            blocks: std::sync::Arc::new(crate::compiler::blockstate::interned(blocks)),
            settled: Default::default(),
            open_gates: BTreeSet::new(),
            gate_seals: Vec::new(),
            reached: Default::default(),
            overwritten: Default::default(),
        };
        let walk_with = |placements: &[([i32; 3], &str)]| {
            let relight = Relight {
                placements: placements
                    .iter()
                    .map(|(pos, block)| Placement {
                        pos: *pos,
                        block: (*block).to_string(),
                    })
                    .collect(),
                ..Relight::default()
            };
            lit_world(
                &assembled,
                &relight,
                geometry_world(&assembled),
                crate::compiler::nav::Premises::geometry_only(),
            )
            .body_region(&[[0, 65, 0]])
        };
        let open = walk_with(&[]);
        assert!(
            open.contains(&[6, 65, 0]),
            "the bare corridor walks end to end"
        );
        for fixture in [
            ([3, 65, 0], "minecraft:torch"),
            ([3, 66, 0], "minecraft:wall_torch[facing=south]"),
        ] {
            assert_eq!(
                walk_with(&[fixture]),
                open,
                "`{}` has no collision box: the walk is the bare corridor's",
                fixture.1
            );
        }
        let lantern = walk_with(&[([3, 66, 0], "minecraft:lantern[hanging=true]")]);
        assert!(
            !lantern.contains(&[3, 65, 0]) && !lantern.contains(&[6, 65, 0]),
            "a hanging lantern at head height is in the body's way, and the far end \
             of a 1-wide corridor is cut off: {lantern:?}"
        );
    }

    /// **A fixture a body cannot share a cell with is never sited in a body's
    /// cell.** The relight's own siting reads the collision table too: in a
    /// 2-high corridor whose floor cell is reachable, the head cell under the
    /// ceiling is refused to a hanging lantern (a body walking there would walk
    /// into it, and one falling in would land on it), while a torch may still
    /// take the floor cell, and a lantern still hangs over a 3-high room's
    /// head cell — unless its ceiling is a cell the campaign rewrites.
    #[test]
    fn a_blocking_fixture_is_not_sited_in_a_body_cell() {
        let room = |ceiling: i32| {
            let mut blocks: BTreeMap<[i32; 3], String> = BTreeMap::new();
            blocks.insert([0, 64, 0], "minecraft:stone".to_string());
            blocks.insert([0, ceiling, 0], "minecraft:stone".to_string());
            let shared = std::sync::Arc::new(crate::compiler::blockstate::interned(blocks));
            let nav = World::from_occupancy(
                crate::compiler::assembled::occupancy_over(&shared, &BTreeSet::new()),
                crate::compiler::nav::Premises::geometry_only(),
            );
            (LightModel::from_shared(shared), nav)
        };
        let reachable: BTreeSet<[i32; 3]> = [[0, 65, 0]].into_iter().collect();
        let none = BTreeSet::new();
        let site = |ceiling: i32, fixture: Fixture, c: [i32; 3]| {
            let (model, nav) = room(ceiling);
            candidate(&model, &nav, &none, &reachable, fixture, c).map(|s| s.block)
        };
        assert_eq!(
            site(67, Fixture::Lantern, [0, 66, 0]),
            None,
            "the head cell of a reachable standing cell takes no lantern"
        );
        assert_eq!(
            site(67, Fixture::Torch, [0, 65, 0]).as_deref(),
            Some("minecraft:torch"),
            "a torch, which a body passes through, still takes the floor cell"
        );
        assert_eq!(
            site(68, Fixture::Lantern, [0, 67, 0]).as_deref(),
            Some("minecraft:lantern[hanging=true]"),
            "over a 3-high room's head cell a lantern still hangs"
        );
        // The same lantern under a ceiling the campaign rewrites after load (a
        // `collapse` region, a gate, a region write — [`fixture_keep_out`]):
        // its mount goes, so it is not hung there.
        let (model, nav) = room(68);
        let keep_out: BTreeSet<[i32; 3]> = [[0, 68, 0]].into_iter().collect();
        assert!(
            candidate(
                &model,
                &nav,
                &keep_out,
                &reachable,
                Fixture::Lantern,
                [0, 67, 0]
            )
            .is_none(),
            "a lantern is not hung from a cell a write removes"
        );
    }

    /// **One siting rule: the jar's support table, read through the keep-out
    /// set.** A lantern hangs only from a ceiling the measured `canSurvive`
    /// rule says holds it, and a cell `fixture_keep_out` holds reads as air to
    /// that rule. Under stone it hangs; under leaves, which the walker reads as
    /// solid, it does not (the table says leaves hold no lantern); under stone a
    /// write of the campaign removes it does not. A torch on a floor follows the
    /// same rule: stone holds it, the same stone in the keep-out set does not.
    #[test]
    fn a_fixture_is_held_by_the_support_table_outside_the_keep_out() {
        let room = |ceiling: &str| {
            let mut blocks: BTreeMap<[i32; 3], String> = BTreeMap::new();
            blocks.insert([0, 64, 0], "minecraft:stone".to_string());
            blocks.insert([0, 68, 0], ceiling.to_string());
            let shared = std::sync::Arc::new(crate::compiler::blockstate::interned(blocks));
            let nav = World::from_occupancy(
                crate::compiler::assembled::occupancy_over(&shared, &BTreeSet::new()),
                crate::compiler::nav::Premises::geometry_only(),
            );
            (LightModel::from_shared(shared), nav)
        };
        let reachable: BTreeSet<[i32; 3]> = [[0, 65, 0]].into_iter().collect();
        let site = |ceiling: &str, keep_out: &[[i32; 3]], fixture: Fixture, c: [i32; 3]| {
            let (model, nav) = room(ceiling);
            let keep_out: BTreeSet<[i32; 3]> = keep_out.iter().copied().collect();
            candidate(&model, &nav, &keep_out, &reachable, fixture, c).map(|s| s.block)
        };
        let hung = Some("minecraft:lantern[hanging=true]".to_string());
        assert_eq!(
            site("minecraft:stone", &[], Fixture::Lantern, [0, 67, 0]),
            hung
        );
        assert!(
            nav_solid("minecraft:oak_leaves"),
            "the walker reads leaves as solid, so only the table refuses them"
        );
        assert_eq!(
            site("minecraft:oak_leaves", &[], Fixture::Lantern, [0, 67, 0]),
            None,
            "leaves hold no lantern"
        );
        assert_eq!(
            site(
                "minecraft:stone",
                &[[0, 68, 0]],
                Fixture::Lantern,
                [0, 67, 0]
            ),
            None,
            "a ceiling a write removes holds no lantern"
        );
        assert_eq!(
            site("minecraft:stone", &[], Fixture::Torch, [0, 66, 0]),
            None,
            "a torch is not sited in mid-air"
        );
        // The floor cell over the stone at y = 64 is reachable; a torch passes
        // a body, so it may stand there.
        assert_eq!(
            site("minecraft:stone", &[], Fixture::Torch, [0, 65, 0]).as_deref(),
            Some("minecraft:torch")
        );
        assert_eq!(
            site("minecraft:stone", &[[0, 64, 0]], Fixture::Torch, [0, 65, 0]),
            None,
            "a floor a write removes holds no torch"
        );

        fn nav_solid(block: &str) -> bool {
            let mut blocks: BTreeMap<[i32; 3], String> = BTreeMap::new();
            blocks.insert([0, 64, 0], block.to_string());
            let shared = std::sync::Arc::new(crate::compiler::blockstate::interned(blocks));
            World::from_occupancy(
                crate::compiler::assembled::occupancy_over(&shared, &BTreeSet::new()),
                crate::compiler::nav::Premises::geometry_only(),
            )
            .solid_at([0, 64, 0])
        }
    }
}
