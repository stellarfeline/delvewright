//! **The worlds review frames stand in** (spec-0112 §3–§5, §7).
//!
//! A review frame is a picture of one configuration: a block map, the light it
//! makes and a clock. A POV frame stands in its leg's configuration, a
//! cutscene frame in the configuration arriving at the step after the one that
//! fires it, and every other kind at load. The bytes are the engine's, never a
//! server's: each world is written by [`crate::compiler::view::world`] from the
//! model the proofs read ([`crate::compiler::nav::Configuration::blocks`] over
//! [`crate::compiler::view::beat::picture_base`]), so two builds of one tree
//! write byte-identical worlds (ADR-0006).
//!
//! [`frame_worlds`] enumerates the distinct configurations the critical path
//! arrives under — its region state and its clock — keyed by first arrival:
//! [`AT_LOAD`], or `after-<step>` for the step whose completion brought it
//! about. [`WorldMaker`] writes one. [`review_record`] is what the build states
//! about them: per world its counts and hashes, per shot its world, mode and
//! what it shows.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use delvewright_dsl::{TimeSite, WorldTime, WorldWeather};

use crate::compiler::blockstate::BlockMap;
use crate::compiler::nav::{Configuration, World};
use crate::compiler::plan::Plan;
use crate::compiler::view::beat::{AT_LOAD, PathModel, after_key, step_id};
use crate::compiler::view::world::{EntityRecord, Ground, Nbt, Taken, WorldInput, WrittenWorld};

/// **A configuration's clock** (spec-0112 §7.6): the latest forced `set-time`
/// and `set-weather` whose step is a causal ancestor of the arrival, else the
/// world's declared `time` and `weather`.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Clock {
    pub time: WorldTime,
    /// Whether `time` is the world's own (`Sky`) or a cut's (`Cut`).
    pub site: TimeSite,
    pub weather: WorldWeather,
    /// The step that set the time, when a step did.
    pub time_by: Option<usize>,
    /// The step that set the weather, when a step did.
    pub weather_by: Option<usize>,
}

impl Clock {
    /// The world's own clock.
    pub fn of_world(plan: &Plan) -> Clock {
        let w = &plan.campaign.world.content;
        Clock {
            time: w.time,
            site: TimeSite::Sky,
            weather: w.weather,
            time_by: None,
            weather_by: None,
        }
    }

    /// The clock arriving at `arrival` on the critical path.
    pub fn at(plan: &Plan, arrival: usize) -> Clock {
        let mut c = Clock::of_world(plan);
        let mut time_at: Option<usize> = None;
        let mut weather_at: Option<usize> = None;
        for ev in plan.clock_events.iter().filter(|e| e.forced) {
            if !(ev.fire_step < arrival && plan.gate_fired_before(ev.fire_step, arrival)) {
                continue;
            }
            if let Some(t) = ev.time
                && time_at.is_none_or(|s| ev.fire_step >= s)
            {
                time_at = Some(ev.fire_step);
                c.time = t;
                c.site = TimeSite::Cut;
                c.time_by = Some(ev.fire_step);
            }
            if let Some(w) = ev.weather
                && weather_at.is_none_or(|s| ev.fire_step >= s)
            {
                weather_at = Some(ev.fire_step);
                c.weather = w;
                c.weather_by = Some(ev.fire_step);
            }
        }
        c
    }

    /// The `daytime` tick the sun is a function of.
    pub fn daytime_ticks(&self) -> i64 {
        self.time.daytime_ticks()
    }

    /// `level.dat`'s `DayTime`: the absolute clock, its day included.
    pub fn day_time(&self, plan: &Plan) -> i64 {
        self.clock(plan).absolute()
    }

    /// The day and `daytime` this clock sets, at its site in the plan's world.
    pub fn clock(&self, plan: &Plan) -> delvewright_dsl::Clock {
        self.time.clock(self.site, plan.campaign.world.content.time)
    }

    /// The step that set this clock last, by id, or `None` for the world's
    /// own.
    pub fn set_by(&self, plan: &Plan) -> Option<String> {
        let s = self.time_by.max(self.weather_by)?;
        plan.critical_path
            .get(s)
            .and_then(step_id)
            .map(str::to_string)
            .or_else(|| Some(format!("step {}", s + 1)))
    }

    /// The `sky` a shot states: `{time, daytime_ticks, weather, set_by}`.
    pub fn to_json(&self, plan: &Plan) -> Value {
        json!({
            "time": self.time,
            "daytime_ticks": self.daytime_ticks(),
            "weather": self.weather.keyword(),
            "set_by": self.set_by(plan),
        })
    }
}

/// One world a review frame stands in.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct FrameWorld {
    /// [`AT_LOAD`], or `after-<step>`.
    pub key: String,
    /// The first critical-path arrival under it.
    pub arrival: usize,
    /// The step it is after, by id; `None` at load.
    pub after: Option<String>,
    pub config: Configuration,
    pub clock: Clock,
    /// The cells the configuration's writes lay and the block each lays: what
    /// makes two configurations one world.
    #[serde(with = "crate::compiler::check::statics::pairs")]
    laid: BTreeMap<[i32; 3], Option<String>>,
    /// The ledger rows its arrival holds, by index into the build's ledger
    /// ([`crate::compiler::placed::rows_at`]).
    pub rows: Vec<usize>,
}

/// Every distinct world the critical path arrives under, and per arrival
/// (`0..=critical_path.len()`) the index of its world and its own
/// configuration — the one the proofs ask of a frame standing there, which
/// may hold a write no world lays (an unforced fill).
#[derive(serde::Serialize, serde::Deserialize)]
pub struct FrameWorlds {
    pub worlds: Vec<FrameWorld>,
    pub per_arrival: Vec<usize>,
    pub arrivals: Vec<Configuration>,
    /// Every walked leg a frame stands on, `(from_step, to_step)`, with the
    /// configuration it is walked under ([`crate::compiler::nav::leg_configuration`])
    /// and the index of its world.
    pub legs: Vec<LegWorld>,
}

/// One walked leg's world: the configuration the route proof walks it under.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct LegWorld {
    pub from: usize,
    pub to: usize,
    pub config: Configuration,
    pub world: usize,
}

impl FrameWorlds {
    /// The world of arrival `s` (the end state past the path's last step).
    pub fn at(&self, s: usize) -> &FrameWorld {
        let i = self
            .per_arrival
            .get(s)
            .or(self.per_arrival.last())
            .copied()
            .unwrap_or(0);
        &self.worlds[i]
    }

    /// The world keyed `key`.
    pub fn get(&self, key: &str) -> Option<&FrameWorld> {
        self.worlds.iter().find(|w| w.key == key)
    }

    /// How many configurations a frame can stand in: every arrival
    /// (`0..arrivals.len()`), then every leg.
    pub fn stand_count(&self) -> usize {
        self.arrivals.len() + self.legs.len()
    }

    /// The configuration of stand `i` ([`FrameWorlds::stand_count`]'s order).
    pub fn stand_config(&self, i: usize) -> &Configuration {
        match i.checked_sub(self.arrivals.len()) {
            None => &self.arrivals[i],
            Some(l) => &self.legs[l].config,
        }
    }

    /// The index into [`FrameWorlds::worlds`] of stand `i`'s world.
    pub fn stand_world(&self, i: usize) -> usize {
        match i.checked_sub(self.arrivals.len()) {
            None => self.per_arrival[i],
            Some(l) => self.legs[l].world,
        }
    }

    /// The stand of the walked leg `from → to`, when this set holds it.
    pub fn leg_stand(&self, from: usize, to: usize) -> Option<usize> {
        self.legs
            .iter()
            .position(|l| l.from == from && l.to == to)
            .map(|l| self.arrivals.len() + l)
    }
}

/// **The configurations the critical path arrives under**, one per distinct
/// region state and clock, in first-arrival order — the load world first.
pub fn frame_worlds(plan: &Plan, world: &World) -> FrameWorlds {
    frame_worlds_with(plan, world, None, &[])
}

/// [`frame_worlds`], a world's identity also holding the placements ledger's
/// rows its arrival holds, with the world of every walked leg of `legs`
/// (`(from_step, to_step)`) a frame stands on.
pub fn frame_worlds_with(
    plan: &Plan,
    world: &World,
    ledger: Option<&crate::compiler::placed::Ledger>,
    legs: &[(usize, usize)],
) -> FrameWorlds {
    let path = PathModel::critical(plan);
    // Every clock a configuration holds is one the campaign can reach
    // (`light::reachable_clocks`, the set `DW0890` holds the design to): two
    // walks of one campaign's set-time and set-weather effects, which must agree.
    let (reachable_times, reachable_weathers) =
        crate::compiler::light::reachable_clocks(plan.campaign);
    let world_time = plan.campaign.world.content.time;
    let mut worlds: Vec<FrameWorld> = Vec::new();
    let mut per_arrival = Vec::new();
    let mut arrivals = Vec::new();
    for s in 0..=plan.critical_path.len() {
        let config = path.at(plan, world, s);
        arrivals.push(path.at(plan, world, s));
        let clock = Clock::at(plan, s);
        let at = clock.time.clock(clock.site, world_time);
        assert!(
            reachable_times.iter().any(|(c, _)| *c == at)
                && reachable_weathers.contains(&clock.weather),
            "the clock arriving at step {s} ({at:?}, {:?}) is no clock the campaign reaches — the \
             clock walk and `light::reachable_clocks` disagree",
            clock.weather
        );
        let rows: Vec<usize> = match ledger {
            Some(l) => crate::compiler::placed::rows_at(plan, l, s)
                .into_iter()
                .filter_map(|r| l.rows.iter().position(|x| std::ptr::eq(x, r)))
                .collect(),
            None => Vec::new(),
        };
        let after = plan.critical_path[..s]
            .iter()
            .rev()
            .find_map(step_id)
            .map(str::to_string);
        let i = world_of(&mut worlds, s, after, config, clock, rows);
        per_arrival.push(i);
    }
    // Every walked leg a frame stands on, in the state the route proof walks
    // it under (spec-0112 §5 item 1): a leg the ancestry does not connect to
    // its start is walked with the start's writes, which its arrival's
    // configuration does not hold — a door the start opened.
    let ancestor = |g: usize, s: usize| plan.gate_fired_before(g, s);
    let mut leg_worlds: Vec<LegWorld> = Vec::new();
    for &(from, to) in legs {
        if leg_worlds.iter().any(|l| l.from == from && l.to == to) {
            continue;
        }
        let config = crate::compiler::nav::leg_configuration(
            world,
            &plan.region_events,
            &ancestor,
            from,
            to,
        );
        let fired = crate::compiler::nav::leg_fired(&ancestor, from, to);
        let rows: Vec<usize> = match ledger {
            Some(l) => crate::compiler::placed::rows_under(l, to, &fired)
                .into_iter()
                .filter_map(|r| l.rows.iter().position(|x| std::ptr::eq(x, r)))
                .collect(),
            None => Vec::new(),
        };
        let after = plan
            .critical_path
            .get(from)
            .and_then(step_id)
            .map(str::to_string)
            .or_else(|| {
                plan.critical_path[..to.min(plan.critical_path.len())]
                    .iter()
                    .rev()
                    .find_map(step_id)
                    .map(str::to_string)
            });
        let clock = Clock::at(plan, to);
        let i = world_of(
            &mut worlds,
            to,
            after,
            crate::compiler::nav::leg_configuration(
                world,
                &plan.region_events,
                &ancestor,
                from,
                to,
            ),
            clock,
            rows,
        );
        leg_worlds.push(LegWorld {
            from,
            to,
            config,
            world: i,
        });
    }
    FrameWorlds {
        worlds,
        per_arrival,
        arrivals,
        legs: leg_worlds,
    }
}

/// The index of the world `config` lays under `clock` with `rows`, pushing a
/// new one keyed after `after` when no world already is it. **One world per
/// distinct bytes, clock and rows**: two region states that lay the same cells
/// (one differs only in a write no configuration lays) are one picture.
fn world_of(
    worlds: &mut Vec<FrameWorld>,
    arrival: usize,
    after: Option<String>,
    config: Configuration,
    clock: Clock,
    rows: Vec<usize>,
) -> usize {
    let laid: BTreeMap<[i32; 3], Option<String>> = config.laid();
    if let Some(i) = worlds
        .iter()
        .position(|w| w.laid == laid && w.clock == clock && w.rows == rows)
    {
        return i;
    }
    let mut key = match (&after, worlds.is_empty()) {
        (_, true) | (None, _) => AT_LOAD.to_string(),
        (Some(a), false) => after_key(a, None),
    };
    // A key is a world's identity: a second world under one key (two states
    // between one step and the next, or a leg's beside an arrival's) takes the
    // arrival as a suffix, and a further number while that is taken.
    if worlds.iter().any(|w| w.key == key) {
        let base = format!("{key}-at-{}", arrival + 1);
        key = base.clone();
        let mut n = 2;
        while worlds.iter().any(|w| w.key == key) {
            key = format!("{base}-{n}");
            n += 1;
        }
    }
    worlds.push(FrameWorld {
        key,
        arrival,
        after: if worlds.is_empty() { None } else { after },
        config,
        clock,
        laid,
        rows,
    });
    worlds.len() - 1
}

/// A region a configuration's writes lay, `(min, max)` inclusive.
pub type Region = ([i32; 3], [i32; 3]);

/// **The one writer of a review frame's world**: everything a world is made of
/// beyond its configuration, gathered once per build. `delvec build`, `delvec
/// written-world`, `delvec cameras` and `delvec frames --campaign` all write
/// through it, so a world is one function of its configuration.
#[derive(Clone)]
pub struct WorldMaker {
    biome: crate::compiler::horizon::BiomeMap,
    spawn: [i32; 3],
    /// The generator's ground, held out of every cell the build and its setup
    /// reach.
    ground: Ground,
    /// The loaded extent every chunk of which is written.
    pub extent: ([i32; 3], [i32; 3]),
    /// The height of the level generator's surface — the top of an ocean's
    /// sea — where the declared horizon lays ground past the build; `None`
    /// where it lays none (`void`, `valley`).
    pub surface: Option<i32>,
    /// The templates' block entities, by cell, with the block they belong to.
    template_block_entities: BTreeMap<[i32; 3], (crate::compiler::blockstate::BlockState, Nbt)>,
}

impl WorldMaker {
    /// Gather the writer's inputs from a build's assembly; `picture` is the
    /// bytes a picture starts from ([`crate::compiler::view::beat::picture_base`]).
    pub fn new(
        plan: &Plan,
        assembled: &crate::compiler::assembled::Assembled,
        picture: &BlockMap,
        structures: &BTreeMap<String, Vec<u8>>,
    ) -> WorldMaker {
        let mut ground = Ground::of_base(
            delvewright_dsl::horizon_base(&plan.campaign.world.content.horizon),
            (*assembled.reached).clone(),
        );
        for c in picture.keys() {
            ground.mark(c);
        }
        let surface = match delvewright_dsl::horizon_base(&plan.campaign.world.content.horizon) {
            delvewright_dsl::HorizonBase::Ocean => Some(crate::compiler::plan::SEA_LEVEL),
            delvewright_dsl::HorizonBase::Void | delvewright_dsl::HorizonBase::Valley => None,
        };
        WorldMaker {
            surface,
            biome: crate::compiler::horizon::biome_map(plan),
            spawn: plan.campaign_start().map_or([0, 64, 0], |(_, p)| p),
            ground,
            extent: crate::compiler::render_plan::loaded_extent(plan),
            template_block_entities: crate::compiler::assembled::template_block_entities(
                plan, structures,
            ),
        }
    }

    /// The block entities a block map holds: one at every cell whose block
    /// carries one ([`crate::compiler::registry::block_entity_type`]), because
    /// the server makes it whenever it places the block, compound or none —
    /// the template's compound wherever the cell still holds the template's
    /// block, and otherwise the type alone, every other key being the
    /// server's own default for that type.
    pub fn block_entities(&self, blocks: &BlockMap) -> BTreeMap<[i32; 3], Nbt> {
        blocks
            .iter()
            .filter_map(|(c, state)| Some((c, self.block_entity(c, state)?)))
            .collect()
    }

    /// The block entity the block `state` at `c` carries
    /// ([`WorldMaker::block_entities`]'s rule, for one cell).
    fn block_entity(
        &self,
        c: [i32; 3],
        state: &crate::compiler::blockstate::BlockState,
    ) -> Option<Nbt> {
        let kind = crate::compiler::registry::block_entity_type(
            crate::compiler::assembled::base_id(state.as_str()),
        )?;
        Some(match self.template_block_entities.get(&c) {
            Some((placed, nbt)) if placed == state => nbt.clone(),
            _ => Nbt::Compound(vec![("id".to_string(), Nbt::Str(kind.to_string()))]),
        })
    }

    /// The generator's ground with the regions written (`laid`) held out of it.
    fn ground_over(&self, laid: &[Region]) -> Ground {
        let mut ground = self.ground.clone();
        for (lo, hi) in laid {
            ground.mark_box(*lo, *hi);
        }
        ground
    }

    /// The ledger `rows` put into `bes`, the block entities of a world's
    /// blocks: a container's item into the container's compound, a sign's
    /// keys into its block entity. Returns the bodies the rows summon — or
    /// `bodies`, where the caller states them.
    fn rows_into(
        bes: &mut BTreeMap<[i32; 3], Nbt>,
        rows: &[&crate::compiler::placed::Placed],
        bodies: Option<&[EntityRecord]>,
    ) -> Vec<EntityRecord> {
        use crate::compiler::placed::PlacedObject;
        let mut items: BTreeMap<[i32; 3], Vec<(String, String)>> = BTreeMap::new();
        let mut data: Vec<([i32; 3], &str)> = Vec::new();
        let mut entities: Vec<EntityRecord> = Vec::new();
        for r in rows {
            match &r.object {
                // Laid with the moment's writes, in firing order.
                PlacedObject::Block { .. } => {}
                PlacedObject::Item { cell, slot, stack } => {
                    items
                        .entry(*cell)
                        .or_default()
                        .push((slot.clone(), stack.clone()));
                }
                PlacedObject::Data { cell, nbt } => data.push((*cell, nbt.as_str())),
                PlacedObject::Entity { .. } => entities.extend(r.entity_record()),
                PlacedObject::Removed { .. } => {}
            }
        }
        if let Some(b) = bodies {
            entities = b.to_vec();
        }
        for (cell, stacks) in &items {
            // An item goes into the container's block entity; a cell whose
            // block carries none holds no item, on the server as here.
            let Some(entry) = bes.get_mut(cell) else {
                continue;
            };
            let mut list: Vec<Nbt> = match entry.get("Items") {
                Some(Nbt::List(l)) => l.clone(),
                _ => Vec::new(),
            };
            for (slot, stack) in stacks {
                if let Some(item) = item_compound(slot, stack) {
                    list.push(item);
                }
            }
            entry.set("Items", Nbt::List(list));
        }
        // Keys a `data merge block` writes go into the block entity at its
        // cell, in firing order; a cell whose block carries none takes no
        // keys, on the server as here.
        for (cell, nbt) in data {
            let (Some(entry), Ok(Nbt::Compound(keys))) =
                (bes.get_mut(&cell), crate::compiler::placed::parse_snbt(nbt))
            else {
                continue;
            };
            for (k, v) in keys {
                entry.set(&k, v);
            }
        }
        entities
    }

    /// The box every chunk of which is written: the build's loaded extent,
    /// widened by `extent` (a picture's horizon).
    fn extent_with(&self, extent: Option<([i32; 3], [i32; 3])>) -> ([i32; 3], [i32; 3]) {
        match extent {
            Some((lo, hi)) => (
                std::array::from_fn(|i| lo[i].min(self.extent.0[i])),
                std::array::from_fn(|i| hi[i].max(self.extent.1[i])),
            ),
            None => self.extent,
        }
    }

    /// **Encode a world**: `blocks` (a moment's bytes, every write and every
    /// ledger block row already laid in firing order —
    /// [`crate::compiler::view::moment::Laid`]) with the regions written
    /// (`laid`) held out of the generator's ground, the ledger `rows` its
    /// arrival holds put in (a container's item into the container's
    /// compound, a sign's keys into its block entity, and — unless `bodies`
    /// states them — each body into the entity file), its block entities, its
    /// light and `day_time`. `extent` widens the box every chunk of which is
    /// written beyond the build's loaded extent (a picture's horizon).
    #[allow(clippy::too_many_arguments)]
    pub fn encode_blocks(
        &self,
        blocks: BlockMap,
        laid: &[Region],
        day_time: i64,
        rows: &[&crate::compiler::placed::Placed],
        bodies: Option<&[EntityRecord]>,
        extent: Option<([i32; 3], [i32; 3])>,
    ) -> (BlockMap, WrittenWorld) {
        let ground = self.ground_over(laid);
        let mut bes = self.block_entities(&blocks);
        let entities = Self::rows_into(&mut bes, rows, bodies);
        let biome = |c: [i32; 3]| self.biome.at(c).0.to_string();
        let w = crate::compiler::view::world::encode_world(&WorldInput {
            blocks: &blocks,
            biome: &biome,
            spawn: self.spawn,
            ground: &ground,
            extent: Some(self.extent_with(extent)),
            block_entities: &bes,
            entities: &entities,
            day_time: Some(day_time),
        });
        (blocks, w)
    }

    /// A configuration's world over `picture`, at `clock`, with the ledger
    /// rows `rows` laid, every write in firing order.
    pub fn encode(
        &self,
        plan: &Plan,
        picture: &BlockMap,
        config: &Configuration,
        clock: &Clock,
        rows: &[&crate::compiler::placed::Placed],
    ) -> (BlockMap, WrittenWorld) {
        let laid = crate::compiler::view::moment::Laid::of(&config.laid_writes(), rows);
        self.encode_blocks(
            laid.bytes(picture),
            &laid.regions(),
            clock.day_time(plan),
            rows,
            None,
            None,
        )
    }

    /// **A configuration's world, kept as the basis later worlds are encoded
    /// from** ([`WorldMaker::encode_from`]): [`WorldMaker::encode`]'s world,
    /// with what a difference from it is taken against.
    fn encode_basis(
        &self,
        moment: Moment,
        rows: &[&crate::compiler::placed::Placed],
    ) -> (WrittenWorld, Basis) {
        let ground = self.ground_over(&moment.regions);
        let base_bes = self.block_entities(&moment.blocks);
        let mut bes = base_bes.clone();
        let entities = Self::rows_into(&mut bes, rows, None);
        let biome = |c: [i32; 3]| self.biome.at(c).0.to_string();
        let (w, kept) = crate::compiler::view::world::encode_world_kept(&WorldInput {
            blocks: &moment.blocks,
            biome: &biome,
            spawn: self.spawn,
            ground: &ground,
            extent: Some(self.extent_with(None)),
            block_entities: &bes,
            entities: &entities,
            day_time: Some(moment.day_time),
        });
        crate::compiler::notes::mark("review world: basis encoded");
        let grid = crate::compiler::framing::VoxelGrid::build(&moment.blocks);
        let regions = moment.regions.iter().copied().collect();
        (
            w,
            Basis {
                kept,
                blocks: moment.blocks,
                regions,
                base_bes,
                grid,
            },
        )
    }

    /// **A configuration's world encoded as its difference from `basis`**
    /// (spec-0152 §8): the bytes [`WorldMaker::encode`] writes for it, with
    /// the chunks no differing cell reaches taken from the basis
    /// ([`crate::compiler::view::world::encode_world_from`]). The cells that
    /// may differ are those either world's writes reach: both lay their
    /// writes over one picture, under one generator. Returns the cells whose
    /// block differs, each with the block it holds here, for the sight grid.
    fn encode_from(
        &self,
        moment: &Moment,
        rows: &[&crate::compiler::placed::Placed],
        basis: &Basis,
    ) -> (WrittenWorld, Taken, Vec<Moved>) {
        let ground = self.ground_over(&moment.regions);
        let mut regions: std::collections::BTreeSet<Region> = basis.regions.clone();
        regions.extend(moment.regions.iter().copied());
        let reached = || {
            regions
                .iter()
                .flat_map(|(lo, hi)| crate::compiler::assembled::region_cells(*lo, *hi))
        };
        let mut moved: std::collections::BTreeMap<[i32; 3], Option<String>> = BTreeMap::new();
        for c in reached() {
            let now = moment.blocks.get(&c);
            if now != basis.blocks.get(&c) {
                moved.insert(c, now.map(|s| s.as_str().to_string()));
            }
        }
        // The block entities the blocks carry: the basis's, where its block
        // still stands.
        let mut bes = basis.base_bes.clone();
        for c in moved.keys() {
            bes.remove(c);
            if let Some(state) = moment.blocks.get(c)
                && let Some(nbt) = self.block_entity(*c, state)
            {
                bes.insert(*c, nbt);
            }
        }
        let entities = Self::rows_into(&mut bes, rows, None);
        let biome = |c: [i32; 3]| self.biome.at(c).0.to_string();
        let (w, taken) = crate::compiler::view::world::encode_world_from(
            &WorldInput {
                blocks: &moment.blocks,
                biome: &biome,
                spawn: self.spawn,
                ground: &ground,
                extent: Some(self.extent_with(None)),
                block_entities: &bes,
                entities: &entities,
                day_time: Some(moment.day_time),
            },
            &basis.kept,
            reached(),
        );
        (w, taken, moved.into_iter().collect())
    }
}

/// A cell whose block differs from the basis's, with the block it holds
/// (`None`: none).
type Moved = ([i32; 3], Option<String>);

/// A configuration's world before it is encoded: its blocks over the
/// picture, the regions its writes reach, and its clock.
struct Moment {
    blocks: BlockMap,
    regions: Vec<Region>,
    day_time: i64,
}

impl Moment {
    fn of(
        plan: &Plan,
        picture: &BlockMap,
        config: &Configuration,
        clock: &Clock,
        rows: &[&crate::compiler::placed::Placed],
    ) -> Moment {
        let laid = crate::compiler::view::moment::Laid::of(&config.laid_writes(), rows);
        Moment {
            blocks: laid.bytes(picture),
            regions: laid.regions(),
            day_time: clock.day_time(plan),
        }
    }
}

/// **What a world encoded first keeps for the worlds encoded as its
/// difference**: its encoder's kept state, its blocks, the regions its writes
/// reach, the block entities its blocks carry before its rows are put in,
/// and its sight grid.
struct Basis {
    kept: crate::compiler::view::world::Kept,
    blocks: BlockMap,
    regions: std::collections::BTreeSet<Region>,
    base_bes: BTreeMap<[i32; 3], Nbt>,
    grid: crate::compiler::framing::VoxelGrid,
}

/// A container slot's item compound from an `item replace` stack:
/// `container.<n>` and `<id>[<components>] <count>`. `None` for a slot that is
/// no container slot or a stack that does not read.
fn item_compound(slot: &str, stack: &str) -> Option<Nbt> {
    let n: i8 = slot.strip_prefix("container.")?.parse().ok()?;
    let (item, count) = stack.rsplit_once(' ')?;
    let count: i32 = count.parse().ok()?;
    let (id, comps) = match item.split_once('[') {
        Some((id, rest)) => (id, Some(rest.strip_suffix(']')?)),
        None => (item, None),
    };
    let mut c = vec![
        ("Slot".to_string(), Nbt::Byte(n)),
        ("id".to_string(), Nbt::Str(id.to_string())),
        ("count".to_string(), Nbt::Int(count)),
    ];
    if let Some(comps) = comps {
        let mut entries = Vec::new();
        for part in split_top_level(comps) {
            let (k, v) = part.split_once('=')?;
            let key = if k.contains(':') {
                k.to_string()
            } else {
                format!("minecraft:{k}")
            };
            entries.push((key, crate::compiler::placed::parse_snbt(v).ok()?));
        }
        c.push(("components".to_string(), Nbt::Compound(entries)));
    }
    Some(Nbt::Compound(c))
}

/// Split `text` at the commas no bracket, brace or quote encloses.
fn split_top_level(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut quote, mut start) = (0i32, None::<char>, 0usize);
    let mut escaped = false;
    for (i, ch) in text.char_indices() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '[' | '{' => depth += 1,
            ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                out.push(&text[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

/// A body a world holds, as a frame shows it: the target (kind `body`, named
/// by its first tag that is no class tag and its cell), its entity kind without
/// the namespace, and the compass direction it faces.
pub struct BodyTarget {
    pub target: crate::compiler::framing::Target,
    pub kind: String,
    pub facing: &'static str,
}

/// The bodies of `rows` as targets a frame can show (spec-0112 §7.5).
pub fn body_targets(rows: &[&crate::compiler::placed::Placed]) -> Vec<BodyTarget> {
    // The tags that say what class of body a thing is, not which one.
    let class = [
        crate::compiler::affordance::FIXTURE_TAG,
        crate::compiler::affordance::BORNE_TAG,
        "dw_npc",
        "dw_marker",
        "dw_actor",
        "dw_watch",
        "dw_unseen",
    ];
    // An entity the game draws nothing for is no body a frame can show: a
    // hitbox (`interaction`) and a `marker` carry a body's tags, not its looks.
    let invisible = ["minecraft:interaction", "minecraft:marker"];
    let mut out: Vec<BodyTarget> = Vec::new();
    for r in rows {
        let Some(e) = r.entity_record() else { continue };
        if invisible.contains(&e.kind.as_str()) {
            continue;
        }
        // A display entity with nothing to display draws nothing in the game
        // either: an assembly's root `item_display`, which carries no item.
        let shows_nothing = match e.kind.as_str() {
            "minecraft:item_display" => e.nbt.get("item").is_none(),
            "minecraft:block_display" => e.nbt.get("block_state").is_none(),
            "minecraft:text_display" => e.nbt.get("text").is_none(),
            _ => false,
        };
        if shows_nothing {
            continue;
        }
        let id = e
            .tags
            .iter()
            .find(|t| !class.contains(&t.as_str()))
            .cloned()
            .unwrap_or_else(|| e.kind.clone());
        let cell = [
            e.pos[0].floor() as i32,
            e.pos[1].floor() as i32,
            e.pos[2].floor() as i32,
        ];
        let yaw = (f64::from(e.yaw)).rem_euclid(360.0);
        let facing = match ((yaw + 45.0) / 90.0).floor() as i32 % 4 {
            0 => "south",
            1 => "west",
            2 => "north",
            _ => "east",
        };
        let mut name = format!("{id}@{},{},{}", cell[0], cell[1], cell[2]);
        let same = out
            .iter()
            .filter(|b| b.target.id.starts_with(&name))
            .count();
        if same > 0 {
            name = format!("{name}#{}", same + 1);
        }
        out.push(BodyTarget {
            target: crate::compiler::framing::Target::point(name, "body", String::new(), cell),
            kind: e
                .kind
                .strip_prefix("minecraft:")
                .unwrap_or(&e.kind)
                .to_string(),
            facing,
        });
    }
    out
}

/// The binding line of one written world (spec-0112 §9), and how long it took
/// to write where the caller times it. A build's line states no time: a line
/// a check says is the same in every build of the same inputs, kept or run
/// (spec-0151 §10.5), and the time is the phase log's (`notes::mark`).
pub fn world_line(key: &str, w: &WrittenWorld, dir: &str, ms: Option<u128>) -> String {
    format!(
        "world: {key} {} chunk(s), {} cell(s), {} ground cell(s), {} block entit(ies), {} \
         entit(ies), light arrays over {} chunk(s), sha256 {} -> {dir}{}",
        w.chunks,
        w.cells,
        w.ground,
        w.block_entities,
        w.entities,
        w.chunks,
        w.sha256,
        ms.map(|ms| format!(", written in {ms} ms"))
            .unwrap_or_default()
    )
}

/// What the build states about one written world in `validation/review-frames.json`.
pub fn world_json(key: &str, w: &WrittenWorld) -> Value {
    json!({
        "key": key,
        "chunks": w.chunks,
        "cells": w.cells,
        "ground_cells": w.ground,
        "block_entities": w.block_entities,
        "entities": w.entities,
        "light_cells": w.light_cells,
        "light_sha256": w.light_sha256,
        "sha256": w.sha256,
    })
}

/// The camera a plan shot states, read back from its JSON.
pub fn shot_camera(shot: &Value) -> Option<crate::compiler::framing::Camera> {
    let cam = &shot["camera"];
    let p = cam["pos"].as_array()?;
    Some(crate::compiler::framing::Camera {
        pos: [
            p.first()?.as_f64()?,
            p.get(1)?.as_f64()?,
            p.get(2)?.as_f64()?,
        ],
        yaw: cam["yaw"].as_f64()?,
        pitch: cam["pitch"].as_f64()?,
        fov: cam["fov"]
            .as_f64()
            .unwrap_or(crate::compiler::render_plan::DEFAULT_FOV_DEG),
    })
}

/// One target as a shot's `shows` lists it: the manifest's entry, which the
/// frame copies verbatim, with the body's kind and facing where it is one.
fn shown(r: &crate::compiler::framing::ResolvedTarget<'_>, bodies: &[BodyTarget]) -> Value {
    let mut v = r.entry();
    if let Some(b) = bodies.iter().find(|b| b.target == *r.target()) {
        v["body"] = json!(b.kind);
        v["facing"] = json!(b.facing);
    }
    v
}

/// What one shot shows (spec-0112 §7.5): its `shows` and `out_of_frame`, by
/// the one sight rule ([`crate::compiler::framing::resolve_targets`]) over the
/// grid of the world it stands in.
pub fn frame_row(
    grid: &crate::compiler::framing::VoxelGrid,
    cam: &crate::compiler::framing::Camera,
    size: u32,
    targets: &[crate::compiler::framing::Target],
    bodies: &[BodyTarget],
) -> (Vec<Value>, Vec<Value>) {
    let (inside, outside) =
        crate::compiler::framing::resolve_targets(grid, cam, size, size, targets);
    (
        inside.iter().map(|r| shown(r, bodies)).collect(),
        outside
            .iter()
            .map(|t| crate::compiler::framing::target_json(t))
            .collect(),
    )
}

/// What [`write_review`] made: the binding lines it owes the build's output.
#[derive(serde::Serialize)]
pub struct Review {
    pub lines: Vec<String>,
}

/// **The build's review record** (spec-0112 §5.1, §9): every world a shot of
/// `doc` (the render plan just built) stands in — and the load world, always —
/// written under `validation/worlds/<key>/` into `out`, and
/// `validation/review-frames.json` beside them: per world its counts and
/// hashes, per shot its world, mode, sky and what it shows
/// ([`crate::compiler::framing::resolve_targets`] over the shot's own world).
/// What a build's review set is made of beyond its plan and picture: the
/// worlds its frames stand in, the placements ledger they lay, and the
/// cutscene proof whose shots are framed.
pub struct ReviewOf<'a> {
    pub frames: &'a FrameWorlds,
    pub ledger: &'a crate::compiler::placed::Ledger,
    pub cutscenes: &'a crate::compiler::nav::CutsceneProof,
}

pub fn write_review(
    plan: &Plan,
    picture: &BlockMap,
    maker: &WorldMaker,
    of: ReviewOf<'_>,
    doc: &Value,
    out: &mut BTreeMap<String, Vec<u8>>,
) -> Review {
    let ReviewOf {
        frames,
        ledger,
        cutscenes,
    } = of;
    let shots = doc["shots"].as_array().cloned().unwrap_or_default();
    // The worlds asked: the load world, then every key a shot names, in
    // first-asked order.
    let mut keys: Vec<String> = vec![frames.worlds[0].key.clone()];
    for s in &shots {
        if let Some(k) = s["world"].as_str()
            && !keys.iter().any(|x| x == k)
        {
            keys.push(k.to_string());
        }
    }
    let targets = crate::compiler::framing::collect_targets(plan);
    let size = crate::compiler::view::frames::REVIEW_SIZE;
    let mut lines = Vec::new();
    let mut worlds_json = Vec::new();
    let mut shot_rows: BTreeMap<usize, Value> = BTreeMap::new();
    let mut sha_of: BTreeMap<String, String> = BTreeMap::new();
    // A world is a function of its writes in firing order, its rows and its
    // clock's day time; a world whose three equal an earlier one's is that
    // world's bytes under its own key, and the shots standing in it are
    // framed in the earlier one's grid.
    type Identity = (Vec<crate::compiler::nav::LaidWrite>, Vec<usize>, i64);
    let identity = |fw: &FrameWorld| -> Identity {
        let rows: Vec<&crate::compiler::placed::Placed> =
            fw.rows.iter().map(|i| &ledger.rows[*i]).collect();
        (
            crate::compiler::view::moment::Laid::of(&fw.config.laid_writes(), &rows).ops,
            fw.rows.clone(),
            fw.clock.day_time(plan),
        )
    };
    let mut first_of: Vec<(Identity, String)> = Vec::new();
    // Each key's world: the first key with its identity.
    let mut same_as: BTreeMap<String, String> = BTreeMap::new();
    for key in &keys {
        let Some(fw) = frames.get(key) else { continue };
        let id = identity(fw);
        let first = match first_of.iter().find(|(i, _)| *i == id) {
            Some((_, k)) => k.clone(),
            None => {
                first_of.push((id, key.clone()));
                key.clone()
            }
        };
        same_as.insert(key.clone(), first);
    }
    drop(first_of);
    let mut written: BTreeMap<String, WrittenWorld> = BTreeMap::new();
    let mut basis: Option<Basis> = None;
    let mut taken = Taken::default();
    let mut encoded = 0usize;
    for key in &keys {
        let Some(fw) = frames.get(key) else { continue };
        let dir = format!("validation/worlds/{key}");
        let first = same_as.get(key).cloned().unwrap_or_else(|| key.clone());
        if first != *key {
            // The earlier world's bytes under this key.
            let w = written
                .get(&first)
                .expect("a world's first key is written before it")
                .clone();
            let from = format!("validation/worlds/{first}/");
            let files: Vec<(String, Vec<u8>)> = out
                .range(from.clone()..)
                .take_while(|(k, _)| k.starts_with(&from))
                .map(|(k, v)| (format!("{dir}/{}", &k[from.len()..]), v.clone()))
                .collect();
            out.extend(files);
            crate::compiler::notes::mark(&format!("review world {key}: the bytes of {first}"));
            lines.push(world_line(key, &w, &dir, None));
            worlds_json.push(world_json(key, &w));
            sha_of.insert(key.clone(), w.sha256.clone());
            continue;
        }
        let started = std::time::Instant::now();
        let rows: Vec<&crate::compiler::placed::Placed> =
            fw.rows.iter().map(|i| &ledger.rows[*i]).collect();
        let moment = Moment::of(plan, picture, &fw.config, &fw.clock, &rows);
        crate::compiler::notes::mark(&format!("review world {key}: laid"));
        encoded += 1;
        // The first world encoded — the load world — is encoded whole and
        // kept; every later one as its difference from it.
        let (mut w, moved, moment) = match &basis {
            None => {
                let (w, b) = maker.encode_basis(moment, &rows);
                taken.encoded += w.chunks;
                basis = Some(b);
                (w, None, None)
            }
            Some(b) => {
                let (w, t, moved) = maker.encode_from(&moment, &rows, b);
                taken.encoded += t.encoded;
                taken.taken += t.taken;
                (w, Some(moved), Some(moment))
            }
        };
        crate::compiler::notes::mark(&format!("review world {key}: encoded"));
        let bodies = body_targets(&rows);
        let mut targets = targets.clone();
        targets.extend(bodies.iter().map(|b| b.target.clone()));
        let ms = started.elapsed().as_millis();
        crate::compiler::notes::mark(&format!("review world {key}: written in {ms} ms"));
        lines.push(world_line(key, &w, &dir, None));
        worlds_json.push(world_json(key, &w));
        sha_of.insert(key.clone(), w.sha256.clone());
        // The world's files move into the output; the encoded world keeps
        // no second copy of them.
        for (rel, bytes) in std::mem::take(&mut w.files) {
            out.insert(format!("{dir}/{rel}"), bytes);
        }
        written.insert(key.clone(), w);
        // What each shot standing in this world shows: one grid, one sight
        // rule. The basis's grid, rewritten where this world's blocks differ
        // and restored after; built whole where the rewrite would move its
        // bounds.
        let b = basis.as_mut().expect("the basis is encoded first");
        let mut own: Option<crate::compiler::framing::VoxelGrid> = None;
        let undo = match &moved {
            None => None,
            Some(moved) => {
                let cells: Vec<([i32; 3], Option<&str>)> =
                    moved.iter().map(|(c, s)| (*c, s.as_deref())).collect();
                match b.grid.rewrite(&cells) {
                    Some(undo) => Some(undo),
                    None => {
                        let blocks = &moment
                            .as_ref()
                            .expect("a difference keeps its moment")
                            .blocks;
                        own = Some(crate::compiler::framing::VoxelGrid::build(blocks));
                        None
                    }
                }
            }
        };
        // The grid answers every sight question the shots ask; the world's
        // block map is not read again.
        drop(moment);
        crate::compiler::notes::mark("review world: grid built");
        let grid = own.as_ref().unwrap_or(&b.grid);
        for (i, s) in shots.iter().enumerate() {
            let Some(at) = s["world"].as_str() else {
                continue;
            };
            if same_as.get(at) != Some(key) {
                continue;
            }
            let Some(cam) = shot_camera(s) else { continue };
            let (shows, out_of_frame) = frame_row(grid, &cam, size, &targets, &bodies);
            shot_rows.insert(
                i,
                json!({
                    "id": s["id"],
                    "world": at,
                    "mode": s["mode"],
                    "sky": s["sky"],
                    "size": size,
                    "shows": shows,
                    "out_of_frame": out_of_frame,
                }),
            );
        }
        if let Some(undo) = undo {
            b.grid.restore(undo);
        }
    }
    drop(basis);
    let distinct: std::collections::BTreeSet<&String> = sha_of.values().collect();
    let review_worlds = format!(
        "review worlds: {} written, {} distinct by sha256, {encoded} encoded ({} the bytes of an \
         earlier world's writes, rows and day time); {} chunk(s) encoded, {} taken from the load \
         world",
        sha_of.len(),
        distinct.len(),
        sha_of.len() - encoded,
        taken.encoded,
        taken.taken,
    );
    let rows: Vec<Value> = shot_rows.into_values().collect();
    // The canonical hash: everything the engine derives about the set, and
    // never a pixel (spec-0112 §6.3).
    let digest_input: Vec<Value> = rows
        .iter()
        .zip(&shots)
        .map(|(r, s)| {
            json!({
                "id": r["id"],
                "world": r["world"],
                "world_sha256": sha_of.get(r["world"].as_str().unwrap_or("")),
                "camera": s["camera"],
                "mode": r["mode"],
                "sky": r["sky"],
                "shows": r["shows"],
            })
        })
        .collect();
    let digest = {
        use sha2::{Digest, Sha256};
        let bytes = serde_json::to_vec(&digest_input).expect("the digest input serializes");
        format!("{:x}", Sha256::digest(&bytes))
    };
    let at_load = rows.iter().filter(|r| r["world"] == AT_LOAD).count();
    let quick = rows.iter().filter(|r| r["mode"] == "quick").count();
    let light_quick = shots.iter().filter(|s| light_question(s)).count();
    let cutscene_frames = shots.iter().filter(|s| s["kind"] == "cutscene").count();
    let framed_shots: std::collections::BTreeSet<(usize, usize, usize)> = cutscenes
        .frames
        .iter()
        .map(|f| (f.step, f.n, f.shot))
        .collect();
    let framed: std::collections::BTreeSet<(usize, usize)> =
        framed_shots.iter().map(|(s, n, _)| (*s, *n)).collect();
    let framed_names: Vec<String> = framed
        .iter()
        .map(|(s, n)| {
            let id = plan
                .critical_path
                .get(*s)
                .and_then(crate::compiler::view::beat::step_id)
                .map_or_else(|| format!("step-{}", s + 1), str::to_string);
            format!("{id} #{n}")
        })
        .collect();
    lines.insert(
        0,
        format!(
            "review frames: {} shot(s) in {} world(s) ({at_load} at load, {} after a step); \
             {quick} quick, {} hq, {light_quick} light frame(s) rendered quick; \
             {cutscene_frames} cutscene frame(s) of {} shot(s) in {} cutscene(s), {} cutscene(s) \
             no critical step fires{}; cameras proven clear: {} of {} in their own worlds",
            rows.len(),
            keys.len(),
            rows.len() - at_load,
            rows.len() - quick,
            framed_shots.len(),
            framed.len(),
            cutscenes.unfired.len(),
            if cutscenes.unfired.is_empty() {
                String::new()
            } else {
                format!(": {}", cutscenes.unfired.join(", "))
            },
            doc["camera_eye_proof"]["cameras"].as_u64().unwrap_or(0),
            shots.len(),
        ),
    );
    lines.insert(1, review_worlds);
    let record = json!({
        "worlds": worlds_json,
        "cutscenes": {
            "framed": framed_names,
            "unfired": cutscenes.unfired,
        },
        "shots": rows,
        "shots_digest": digest,
        "unchecked": UNCHECKED,
    });
    let mut bytes = serde_json::to_vec_pretty(&record).expect("the review record serializes");
    bytes.push(b'\n');
    out.insert("validation/review-frames.json".to_string(), bytes);
    Review { lines }
}

/// Whether a shot's question is light or atmosphere (spec-0112 §6.1 item 4):
/// its area declares `lighting` or carries a `dark` stamp, its sky was set by
/// a step, or its weather is not clear. Such a shot is drawn hq from phase 2;
/// until then it is drawn quick and counted.
pub fn light_question(shot: &Value) -> bool {
    shot.get("lighting").is_some()
        || !shot["sky"]["set_by"].is_null()
        || shot["sky"]["weather"]
            .as_str()
            .is_some_and(|w| w != "clear")
}

/// What no review frame shows, by name (spec-0112 §11).
pub const UNCHECKED: [&str; 5] = [
    "beds, shulker boxes, the conduit, open lids, a ringing bell, italic or obfuscated sign text",
    "the weather in the air, clouds and hq-mode fog; under rain or thunder, the sunrise and sunset fan",
    "a night-vision room's lightmap: judge in game under night vision",
    "a body's pose at a tick, the party and its stand-ins, a collapse's debris, a set-atmosphere repaint, a flood's spread past its laid cells, an unforced write",
    "a cutscene no critical step fires",
];
