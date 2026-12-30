//! Region events: every region write the path performs, and when it fires.

use super::*;

/// **One runtime region write**, collected in deterministic content order — the
/// single completability model of "a box the delve fills or clears while it is
/// running", whichever verb spelled it.
///
/// Five verbs produce these and none of them owns the rule: `close-gate` fills a
/// prefab gate anchor's region with the block that anchor declares and `open-gate`
/// clears it (DSL v0.6); `fill-region` and `clear-region` do the same to an
/// author-declared box (DSL v0.10, spec-0031); `open-way` does it to the cells a
/// placed piece's spatial contract exports, in the direction that contract
/// declares (DSL v0.12, spec-0042); a `shortcut`'s gate is registered filled from
/// world-load. The occupancy model (`crate::compiler::assembled`) treats every
/// *gate* cell as always passable — the conservative "assume the gate the player
/// needs is opened" stance `DW0306` checks — and a `fill` is the physical dual:
/// the critical-path / checkpoint reachability proofs treat the region as
/// **solid** on any walked leg reached *after* the latest write at or before it is
/// a fill, so a path that must cross it fails `DW0311`/`DW0315`. A `clear` is the
/// other direction, and is credited the same way: the region is **passable** from
/// the DAG point at which it fires (`nav::World::with_cleared`).
///
/// The type is named for the object it acts on — a region — and not for the verb
/// that first needed it (CLAUDE.md): the third consumer inherits this proof
/// instead of re-deriving it, which is exactly what `open-gate`/`close-gate`
/// having owned it privately prevented.
/// What a runtime region write leaves in the region — read straight off the
/// command the verb emits, because that is the only thing the model may conclude.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum RegionWrite {
    /// Every cell becomes solid: `close-gate` (the gate anchor's declared block),
    /// `fill-region` (the author's block), a `shortcut`'s world-load seal.
    ///
    /// "Solid" is a claim about the **block**, not about the write. Only a write
    /// whose block collides leaves a wall or a floor behind, so the block is
    /// classified once, by [`RegionWrite::of_block`]: a fluid lands in
    /// [`RegionWrite::Flood`], a block a body passes through in
    /// [`RegionWrite::Pass`]. A partial floor (a bottom slab) is modelled as a
    /// full cube here — the region model carries no partial heights — which can
    /// only refuse a step vanilla admits.
    Fill,
    /// Every cell becomes a block **a body passes through**: a `fill-region` /
    /// `close-gate` / `open-way` whose block has no collision a walk reads — a
    /// sculk vein, glow lichen, a flower, a torch (no box), a carpet (a box under
    /// the auto-step), a vine or a ladder (a climb, not a wall)
    /// ([`delvewright_dsl::blockshape::Collision::Thin`],
    /// [`delvewright_dsl::blockshape::Collision::Climbable`]).
    ///
    /// To the walk it is a [`RegionWrite::Clear`] — the fill destroys whatever
    /// the box held and leaves cells a body occupies — credited only when the
    /// party is forced to cause it, and dated by its step even under a trigger,
    /// because it can only open a region. To the bytes it is a fill: it lays its
    /// block, so the configuration's block map shows the vein, not air.
    Pass,
    /// Every cell becomes **free fluid**: a `fill-region` / `close-gate` /
    /// `shortcut` seal whose block is water or lava
    /// ([`crate::compiler::assembled::is_fluid`]).
    ///
    /// A separate case from [`RegionWrite::Fill`] because the two conclusions are
    /// opposite where it matters. A fill of stone is impassable **and** floor; a
    /// fill of water is impassable and **never** floor. Collapsing them says a body
    /// stands on a water surface, and the nav model's `flooded` set — impassable,
    /// never standable — is precisely the set that already says otherwise, so this
    /// is a classification the model was missing, not a capability.
    ///
    /// This marks the written cells; the fluid's spread beyond them, and the
    /// water a clear lets in, are frames the closure of what a cell may hold
    /// derives (`mayhold::close`, [`derived_frames`], spec-0148 §6.2).
    Flood,
    /// Every cell becomes empty: `clear-region`, whose emitted
    /// `fill … minecraft:air` carries no `replace` filter and so removes whatever
    /// is there.
    Clear,
    /// **Only the gate's own block** becomes empty: `open-gate`, whose emitted fill
    /// is `replace`-filtered to the block the gate anchor declares.
    ///
    /// A third case rather than a synonym for [`RegionWrite::Clear`], because the
    /// emitted commands differ and so does what may be concluded from them. The
    /// assembled world already holds every gate cell empty, so an unseal removes
    /// nothing the model believed was there — an unfiltered clear does. Collapsing
    /// the two says an `open-gate` deletes a `collapse`'s debris resting in the
    /// doorway, which in game it plainly does not (`DW0445`, measured:
    /// `v06_trap_payloads::collapse_that_buries_the_critical_path_is_dw0445` goes
    /// green — i.e. stops proving anything — the moment they are collapsed). An
    /// unseal still takes part in latest-write-wins, which is how a later
    /// `open-gate` cancels an earlier `close-gate`.
    Unseal,
}

impl RegionWrite {
    /// **The one place a block id becomes a region write's conclusion.** Every
    /// site that turns "this verb fills that box with that block" into a model
    /// update goes through here, so no two of them can disagree about what a
    /// fluid leaves behind.
    ///
    /// It reads [`delvewright_dsl::blockshape::collision_class`] — the collision
    /// table measured from the pinned jar, the one the static occupancy model
    /// classifies every assembled cell by — because the question "what does this
    /// block do to a walker" belongs to the block, not to the verb that wrote it.
    /// A waterlogged block a body would collide with is deliberately a
    /// [`RegionWrite::Fill`]: its cell is occupied by the host block and is
    /// genuine floor (see `is_fluid`'s note). A waterlogged block a body passes
    /// through leaves the cell's water free, and is a [`RegionWrite::Flood`].
    /// An air block is a [`RegionWrite::Clear`]: `fill … minecraft:air` is what a
    /// `clear-region` emits.
    pub fn of_block(block: &str) -> RegionWrite {
        use delvewright_dsl::blockshape::{Collision, collision_class};
        match collision_class(block) {
            Collision::Air => RegionWrite::Clear,
            Collision::Fluid => RegionWrite::Flood,
            Collision::Thin(_) | Collision::Climbable => {
                if crate::compiler::assembled::is_waterlogged(block) {
                    RegionWrite::Flood
                } else {
                    RegionWrite::Pass
                }
            }
            // spec-0148 §6.2: a door, trapdoor or fence gate laid open, in a
            // state no signal takes back, stays open and is read as written —
            // a block a body passes through.
            Collision::OpensByHand if laid_open(block) => RegionWrite::Pass,
            // An iron door or iron trapdoor laid open is the same plate at the
            // side of its cell, and no hand shuts it.
            _ if stands_open_for_good(block) => RegionWrite::Pass,
            Collision::PartialFloor(_)
            | Collision::FullCube
            | Collision::TallBarrier
            | Collision::OpensByHand
            | Collision::Tips => RegionWrite::Fill,
        }
    }

    /// Whether this write **overwrites** the region with a block, rather than
    /// emptying it — true for [`RegionWrite::Fill`], [`RegionWrite::Flood`] and
    /// [`RegionWrite::Pass`], because a `fill … minecraft:water` or a
    /// `fill … minecraft:sculk_vein` destroys whatever was in the box exactly as
    /// a `fill … minecraft:stone` does. It says nothing about whether the result
    /// is standable or passable; that is [`RegionWrite::closes`]'s.
    pub fn fills(&self) -> bool {
        matches!(
            self,
            RegionWrite::Fill | RegionWrite::Flood | RegionWrite::Pass
        )
    }

    /// Whether this write **can make the region impassable** —
    /// [`RegionWrite::Fill`] and [`RegionWrite::Flood`]. A write that closes is
    /// credited even when nobody has to cause it, and a trigger's is assumed
    /// from the start; a write that only opens (a clear, an unseal, a pass) is
    /// credited only when forced, at its own step.
    pub fn closes(&self) -> bool {
        matches!(self, RegionWrite::Fill | RegionWrite::Flood)
    }
}

/// Whether `block` is laid with `open=true` and no state it may come to hold
/// with no signal is shut ([`crate::compiler::mayhold::kept_variants`]).
fn laid_open(block: &str) -> bool {
    let open = block
        .split_once('[')
        .and_then(|(_, r)| r.strip_suffix(']'))
        .is_some_and(|props| {
            props.split(',').any(|kv| {
                kv.split_once('=')
                    .is_some_and(|(k, v)| k.trim() == "open" && v.trim() == "true")
            })
        });
    open && !crate::compiler::mayhold::kept_variants(block)
        .iter()
        .any(|v| v.contains("open=false"))
}

/// Whether `block` is a door or trapdoor no hand moves
/// ([`delvewright_dsl::blockshape::Leaf::by_hand`]) laid open and dry, in a
/// state it keeps.
fn stands_open_for_good(block: &str) -> bool {
    delvewright_dsl::blockshape::leaf(block).is_some_and(|l| l.open && !l.by_hand)
        && laid_open(block)
        && !crate::compiler::assembled::is_waterlogged(block)
}

/// One resolved region write: the inclusive world box, what the write leaves in
/// it, and the block its command lays (`None` for air: a clear or an unseal). A
/// verb resolves to a LIST of these, because a way is a region of as many boxes
/// as its contract gave it and each is written by its own `fill`.
pub(crate) type ResolvedWrite = (([i32; 3], [i32; 3]), RegionWrite, Option<String>);

/// **What one effect writes into the world, resolved** — the one reading of
/// "this effect lays that block in that box" every model of runtime writes
/// takes: the region model ([`collect_region_events`]), the sculk proofs'
/// every-block-at-once list (`mayhold::runtime_writes`) and the loop's tiling
/// (`r#loop`). Empty for an effect that writes no block, and for one whose
/// anchor, box or way does not resolve (`DW0142`/`DW0343`/`DW0360`/`DW0547`'s
/// finding, raised elsewhere).
///
/// Five spellings of one write, none of which owns it. A gate (`close-gate`,
/// `open-gate`) names a prefab gate anchor and takes that anchor's box, its
/// block and its `replace`-filtered clear; a `fill-region` / `clear-region`
/// names its own anchor-centred box; a `set-block` is the one-cell case at a
/// point anchor; an `open-way` names a placed piece's exported way and takes
/// its cells, its block and its direction from the piece's metadata. What each
/// leaves is read off its block ([`RegionWrite::of_block`]), never off the verb.
pub(crate) fn effect_writes(
    e: &QuestEffect,
    anchors: &BTreeMap<(String, String), ResolvedAnchor>,
    ways: &crate::compiler::ways::WayStaging,
) -> Vec<ResolvedWrite> {
    let laid = |b: &str| {
        let write = RegionWrite::of_block(b);
        let block = (write != RegionWrite::Clear).then(|| b.to_string());
        (write, block)
    };
    if let Some((anchor, fills)) = e.gate_region_write() {
        return gate_region_block_any(anchors, anchor.as_str())
            .map(|(from, to, gate_block)| {
                vec![if fills {
                    (
                        (from, to),
                        RegionWrite::of_block(&gate_block),
                        Some(gate_block),
                    )
                } else {
                    ((from, to), RegionWrite::Unseal, None)
                }]
            })
            .unwrap_or_default();
    }
    if let Some((zone, block)) = e.region_write() {
        return zone_box_in(anchors, zone)
            .map(|r| {
                vec![match block {
                    Some(b) => (r, RegionWrite::of_block(b), Some(b.to_string())),
                    None => (r, RegionWrite::Clear, None),
                }]
            })
            .unwrap_or_default();
    }
    if let Some((anchor, block)) = e.set_block() {
        // The emitter's own resolution (`anchor_point_any`): the first anchor of
        // that name, a gate's `from` corner when it names a gate.
        return point_any_in(anchors, anchor.as_str())
            .map(|p| {
                let (write, block) = laid(block);
                vec![((p, p), write, block)]
            })
            .unwrap_or_default();
    }
    if let Some((piece, name)) = e.way_write() {
        return ways
            .resolve(piece.as_str(), name)
            .map(|w| {
                let (write, block) = match w.sign {
                    crate::compiler::ways::Sign::Laid => {
                        (RegionWrite::of_block(&w.block), Some(w.block.clone()))
                    }
                    crate::compiler::ways::Sign::Cleared => (RegionWrite::Clear, None),
                };
                w.boxes.iter().map(|b| (*b, write, block.clone())).collect()
            })
            .unwrap_or_default();
    }
    Vec::new()
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct RegionEvent {
    /// The region's inclusive corners (absolute world coords).
    pub region: ([i32; 3], [i32; 3]),
    /// What this write leaves in the region.
    pub write: RegionWrite,
    /// The `critical_path` step index at which this firing happens.
    pub fire_step: usize,
    /// **Whether the party is guaranteed to cause this firing**, computed from the
    /// quest graph and the effect's root — never asserted by an author, because the
    /// DSL has no surface on which to assert it (see [`collect_region_events`]).
    ///
    /// Private, with [`RegionEvent::forced`] / [`RegionEvent::unforced`] as the only
    /// ways in, so a `RegionEvent` **cannot be built without answering this
    /// question**. It is the same move [`RegionWrite::of_block`] makes for the block:
    /// the model's premises are constructed, not defaulted.
    forced: bool,
    /// The beat this firing hangs off, in words, for a diagnostic to name. Empty for
    /// a forced write, which never needs blaming.
    blame: String,
    /// **The block this write lays**, as its emitted command writes it
    /// (spec-0088 §5): the fill's block for a [`RegionWrite::Fill`] or
    /// [`RegionWrite::Flood`], `None` for a clear or an unseal (air) and for a
    /// world-load seal (the bytes already hold what the prefab put there).
    /// Read only by [`crate::compiler::nav`]'s per-configuration block map, which
    /// `DW0891` asks whether a cell is shown in that configuration.
    block: Option<String>,
    /// **Pressed, not standing**: a trigger's fill, which the walk assumes up from
    /// load (a wall is never assumed down before somebody strikes it) but which no
    /// bytes hold at load or at any arrival — the party presses the button, or
    /// does not, and the world is as the prefabs and the forced writes left it
    /// until then. Read by [`RegionEvent::is_pressed`] only; the walk's own
    /// reading of the event is unchanged.
    pressed: bool,
    /// **Written with no neighbour update** (`strict`): the water beside a
    /// quiet clear stays as it is until something else updates it, so what it
    /// leaves there is either.
    quiet: bool,
    /// Its place among the writes fired with it, where the campaign declares
    /// one: `None` for a prop, a gate or a load write.
    turn: Option<Turn>,
}

impl RegionEvent {
    /// A write the party **cannot avoid causing**: a quest bundle they must complete,
    /// an environment trigger, or a wall the placed world is born holding.
    pub fn forced(region: ([i32; 3], [i32; 3]), write: RegionWrite, fire_step: usize) -> Self {
        RegionEvent {
            region,
            write,
            fire_step,
            forced: true,
            blame: String::new(),
            block: None,
            pressed: false,
            quiet: false,
            turn: None,
        }
    }

    /// A write that **may never happen**: a sprung trap, a bought offer, a death, a
    /// shortcut taken from the far side. `blame` names the beat in words.
    pub fn unforced(
        region: ([i32; 3], [i32; 3]),
        write: RegionWrite,
        fire_step: usize,
        blame: impl Into<String>,
    ) -> Self {
        RegionEvent {
            region,
            write,
            fire_step,
            forced: false,
            blame: blame.into(),
            block: None,
            pressed: false,
            quiet: false,
            turn: None,
        }
    }

    /// This write, fired by the line whose place is `turn`.
    #[must_use]
    pub fn at_turn(mut self, turn: &Turn) -> Self {
        self.turn = Some(turn.clone());
        self
    }

    /// Its place among the writes fired with it.
    pub fn turn(&self) -> Option<&Turn> {
        self.turn.as_ref()
    }

    /// This write, a trigger's fill: modelled as standing for the walk, laid in
    /// no bytes (see [`Self::pressed`]).
    #[must_use]
    pub fn pressed(mut self) -> Self {
        self.pressed = true;
        self
    }

    /// This write, made with no neighbour update (see [`Self::quiet`]).
    #[must_use]
    pub fn quietly(mut self) -> Self {
        self.quiet = true;
        self
    }

    /// Whether this write updates no neighbour.
    pub fn is_quiet(&self) -> bool {
        self.quiet
    }

    /// Whether this write is a trigger's fill, which the party must press to
    /// cause and which therefore stands in no world's bytes.
    pub fn is_pressed(&self) -> bool {
        self.pressed
    }

    /// This write, stating the block its command lays (see [`Self::block`]).
    #[must_use]
    pub fn laying(mut self, block: &str) -> Self {
        self.block = Some(block.to_string());
        self
    }

    /// The block this write lays, when it lays one.
    pub fn block(&self) -> Option<&str> {
        self.block.as_deref()
    }

    /// Whether this write overwrites the region with a block
    /// ([`RegionWrite::fills`]).
    pub fn fills(&self) -> bool {
        self.write.fills()
    }

    /// Whether the party is guaranteed to cause this firing.
    pub fn is_forced(&self) -> bool {
        self.forced
    }

    /// The beat this firing hangs off, in words; empty when it is forced.
    pub fn blame(&self) -> &str {
        &self.blame
    }
}

/// **One clock write the campaign can perform** (spec-0112 §7.6): a `set-time`
/// or `set-weather` effect, the critical-path step it fires at, and whether the
/// party is forced to cause it — dated by the same [`firing_of`] the region
/// writes are. A configuration's clock is the latest forced one of each kind
/// whose step is a causal ancestor of the arrival, else the world's own.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct ClockEvent {
    /// The `critical_path` step at which it fires.
    pub fire_step: usize,
    /// Whether the party is guaranteed to cause it.
    pub forced: bool,
    /// The time the effect sets, for a `set-time`.
    pub time: Option<delvewright_dsl::WorldTime>,
    /// The weather it sets, for a `set-weather`.
    pub weather: Option<delvewright_dsl::WorldWeather>,
}

/// Every clock write a path's effects perform, in the walk's order
/// ([`for_each_gate_effect`]). A dialogue's `set-time` is no effect root of the
/// quest graph and is not dated here: no configuration lays it.
pub(crate) fn collect_clock_events(campaign: &Campaign, path: &PathFiring) -> Vec<ClockEvent> {
    let mut out = Vec::new();
    for_each_gate_effect(campaign, &mut |site, e| {
        let (time, weather) = (e.set_time(), e.set_weather());
        if time.is_none() && weather.is_none() {
            return;
        }
        for (fire_step, forced) in firings_of(site, path) {
            out.push(ClockEvent {
                fire_step,
                forced,
                time,
                weather,
            });
        }
    });
    out
}

/// One `set-flag` the campaign can perform (spec-0088 §4.2): the flag, the
/// critical-path step it fires at, and whether the party is forced to cause it —
/// read by [`firing_of`] for an effect, off the path's own `talk-to` choice for
/// a dialogue option, and unforced at step 0 for a disarm.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct FlagEvent {
    /// The flag set.
    pub flag: String,
    /// The `critical_path` step at which it fires.
    pub fire_step: usize,
    /// Whether the party is guaranteed to cause it.
    pub forced: bool,
}

/// The replay's datum values along one path (spec-0088 §4.1): what each
/// declared datum holds as the party walks up to each objective step, and at the
/// end — `None` where no ordered walk can name it — plus every datum some
/// unforced root writes. What a staged volume's numeric terms are read against.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct DataReplay {
    /// Critical-path step of an objective → every datum's value before it.
    pub before: BTreeMap<usize, BTreeMap<String, Option<i64>>>,
    /// Every datum's value once the path has played.
    pub end: BTreeMap<String, Option<i64>>,
    /// Datums an unforced firing writes.
    pub unforced_writers: BTreeSet<String>,
}

impl DataReplay {
    /// The values the party holds walking the leg that arrives at `arrival`:
    /// the first objective step at or after it, else the end of the path.
    pub fn at(&self, arrival: usize) -> &BTreeMap<String, Option<i64>> {
        self.before
            .range(arrival..)
            .next()
            .map_or(&self.end, |(_, v)| v)
    }
}

/// **Everything the region model reads off one path**: the runtime region
/// writes, and — for a lethal volume live from a story stage (spec-0088) — every
/// flag write and the replay's datum values, in the same step space.
///
/// One value, so the exported path and each branch path ([`Plan::branch_gate_model`])
/// hand the region model their own flags with their own writes, and no caller
/// can route a leg with one path's writes and another's flags. Derefs to the
/// writes, which is what every reader that predates staged volumes reads.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct RegionEvents {
    writes: Vec<RegionEvent>,
    /// Every `set-flag` the campaign can perform, with its step and forcedness.
    pub flags: Vec<FlagEvent>,
    /// The replay's datum values along the path.
    pub data: DataReplay,
    /// Per path step, the completion volumes a leg arriving there keeps out of
    /// ([`PathFiring::keep_out`]). Empty for a path no step of which has one.
    pub keep_out: Vec<Vec<crate::compiler::reach::KeepOut>>,
    /// Per path step, the objectives armed while the party walks to it
    /// ([`PathFiring::armed`]). Empty for a path the region model was handed
    /// without a replay.
    pub armed: Vec<BTreeSet<String>>,
    /// Every opening an authored line would make that no proof leans on
    /// (spec-0148 §3.1), kept so a refusal can name the line and its remedy.
    pub unleaned: Vec<UnleanedOpening>,
    /// Every frame of the world (spec-0148 §5): a box whose cells some write
    /// may change at any time, read at its worst on both sides by every
    /// proof. Path-independent: the same frames stand at every step.
    pub frames: Vec<Frame>,
    /// The index of `writes` by box, taken when first asked and dropped by
    /// any change to them ([`RegionEvents::by_box`]).
    #[serde(skip)]
    by_box: std::sync::OnceLock<ByBox>,
}

/// **A frame** (spec-0148 §5): a box of the world inside which a write the
/// engine cannot read exactly may land, at any time from world load on, laying
/// any of `blocks` or clearing a cell.
///
/// One kind of thing, whatever bounds it: a frame the author declares for a
/// function's computed writes (`frames[]`, [`crate::compiler::authored::frames`])
/// and a frame the engine derives are both one of these. Every proof reads it
/// at its worst for its own claim: to passage and footing every cell is
/// impassable and no floor (`nav::route`); to closure every cell may be open
/// (`nav::shutmodel`); and every block it lays may stand in every cell of it
/// (`compiler::mayhold`, read by the signal rule).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
pub struct Frame {
    /// The box's inclusive corners (any corner order).
    pub region: ([i32; 3], [i32; 3]),
    /// Every block a write inside it may lay, namespaced, sorted.
    pub blocks: Vec<String>,
    /// The frame in words, naming what bounds it and the lines it covers.
    pub label: String,
    /// What bounds it: the author's declaration, or what a block does by
    /// itself (spec-0148 §5.1, §6.2).
    pub origin: FrameOrigin,
    /// **When it takes effect** (spec-0148 §5.1): the writes that cause it,
    /// each a box and the block laid there (`mayhold::Cause`). The frame is
    /// absent from a configuration until a write of the path's own events
    /// with one of these boxes and blocks has fired, by the rule every
    /// runtime write takes, and present once one has; a cause the path holds
    /// no event for stands from world load. `None` — a declared frame, and a
    /// derived one no dated write causes alone — stands throughout.
    pub causes: Option<Vec<crate::compiler::mayhold::Cause>>,
}

/// **What bounds a frame** (spec-0148 §5.1, §5.2): one kind of frame, two
/// origins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
pub enum FrameOrigin {
    /// A `frames[]` entry of the campaign's own.
    Declared,
    /// What a block does by itself, derived by the engine
    /// (`mayhold::close`).
    Derived(crate::compiler::mayhold::Behaviour),
    /// Where a solid body the content makes may stand: its free-body reach
    /// (spec-0148 §8.4, `sculk::solid_body_frames`). It lays no block.
    Body,
}

impl Frame {
    /// Every cell of the box.
    pub fn cells(&self) -> impl Iterator<Item = [i32; 3]> {
        let (a, b) = self.region;
        let lo = [0, 1, 2].map(|i| a[i].min(b[i]));
        let hi = [0, 1, 2].map(|i| a[i].max(b[i]));
        crate::compiler::assembled::region_cells(lo, hi)
    }

    /// Whether `c` lies in the box.
    pub fn contains(&self, c: [i32; 3]) -> bool {
        let (a, b) = self.region;
        (0..3).all(|i| a[i].min(b[i]) <= c[i] && c[i] <= a[i].max(b[i]))
    }

    /// **Whether the frame stands in a configuration** (spec-0148 §5.1):
    /// always for a frame with no dated cause, and for one a cause of which
    /// the path holds no event laying; else while some cause stands — its
    /// box's latest fired write, by the latest-write-wins rule every region
    /// write takes, lays the cause's block. So a frame is absent before its
    /// write fires, and lapses once a later write — a clear of the source a
    /// flow came from — replaces what caused it.
    pub fn stands(&self, fired: &FiredWrites<'_>) -> bool {
        let Some(causes) = &self.causes else {
            return true;
        };
        causes.iter().any(|(region, block)| {
            let Some(on) = fired.events.by_box().get(region) else {
                return true;
            };
            let block = Some(block.as_str());
            let writes = || on.iter().map(|&i| &fired.events.writes[i as usize]);
            !writes().any(|w| w.block() == block)
                || writes()
                    .find(|w| fired.at(w.fire_step))
                    .is_some_and(|w| w.block() == block)
        })
    }
}

/// The writes of a path by their box ([`RegionEvents::by_box`]).
type ByBox = std::collections::HashMap<([i32; 3], [i32; 3]), Vec<u32>>;

/// **The writes of a configuration, box by box**: which blocks the path ever
/// lays in each box, and the latest write there that has fired. One for every
/// frame of a configuration ([`Frame::stands`]), which asks it of the boxes
/// its causes name and no other.
pub struct FiredWrites<'a> {
    events: &'a RegionEvents,
    fired: &'a dyn Fn(usize) -> bool,
    /// What `fired` said of each step asked.
    asked: std::cell::RefCell<BTreeMap<usize, bool>>,
}

impl<'a> FiredWrites<'a> {
    /// Over `events`, where `fired(step)` says a write at `step` has fired.
    pub fn of(events: &'a RegionEvents, fired: &'a dyn Fn(usize) -> bool) -> Self {
        FiredWrites {
            events,
            fired,
            asked: Default::default(),
        }
    }

    fn at(&self, step: usize) -> bool {
        *self
            .asked
            .borrow_mut()
            .entry(step)
            .or_insert_with(|| (self.fired)(step))
    }
}

impl RegionEvents {
    /// The writes of each box, the latest first: by step, and within a step
    /// the one listed last. Taken once for a list of writes.
    fn by_box(&self) -> &ByBox {
        self.by_box.get_or_init(|| {
            let mut out = ByBox::new();
            for (i, w) in self.writes.iter().enumerate() {
                let i = u32::try_from(i).expect("under 4 G writes");
                out.entry(w.region).or_default().push(i);
            }
            for l in out.values_mut() {
                l.sort_by_key(|&i| std::cmp::Reverse((self.writes[i as usize].fire_step, i)));
            }
            out
        })
    }
}

impl RegionEvents {
    /// The volumes a leg arriving at step `step` keeps out of.
    pub fn keep_out_at(&self, step: usize) -> &[crate::compiler::reach::KeepOut] {
        self.keep_out.get(step).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Whether any step of the path keeps out of a volume at all.
    pub fn has_keep_out(&self) -> bool {
        self.keep_out.iter().any(|k| !k.is_empty())
    }
}

impl RegionEvents {
    /// How many region writes the path carries: one more than this bounds
    /// the distinct region states a proof judges (`nav::shutmodel`).
    pub fn writes(&self) -> usize {
        self.writes.len()
    }
}

impl From<Vec<RegionEvent>> for RegionEvents {
    fn from(writes: Vec<RegionEvent>) -> Self {
        RegionEvents {
            writes,
            ..RegionEvents::default()
        }
    }
}

impl std::ops::Deref for RegionEvents {
    type Target = Vec<RegionEvent>;
    fn deref(&self) -> &Vec<RegionEvent> {
        &self.writes
    }
}

impl<'a> IntoIterator for &'a RegionEvents {
    type Item = &'a RegionEvent;
    type IntoIter = std::slice::Iter<'a, RegionEvent>;
    fn into_iter(self) -> Self::IntoIter {
        self.writes.iter()
    }
}

impl std::ops::DerefMut for RegionEvents {
    fn deref_mut(&mut self) -> &mut Vec<RegionEvent> {
        self.by_box = std::sync::OnceLock::new();
        &mut self.writes
    }
}

/// Collect every `open-gate` / `close-gate` firing (DSL v0.6) that emission can
/// lower, resolving each anchor to its gate region and rooting it at its firing
/// step. Feeds the `close-gate` completability model in `crate::compiler::nav`
/// (`DW0311`/`DW0315`/`DW0342`/`DW0410`).
///
/// Walks [`for_each_gate_effect`] — the **same** traversal the seal planner
/// walks — so the model and the emission cannot disagree
/// about which firings exist. A model that saw only three of the five roots
/// emission reaches would leave a `close-gate` in a `traps[].payload` or a
/// dialogue option's `on_respawn` bundle filled in the datapack while every nav
/// proof believed the wall was open. Nesting is descended by that traversal, so a
/// gate effect inside a `sequence` step / lifecycle bundle is registered at its
/// root's firing step. An effect whose anchor is not a resolvable gate is skipped
/// (a point anchor / bad close-gate is a validation concern, `DW0142`/`DW0343`).
///
/// **When** a firing happens is read off the site's [`EffectRoot`]:
///
/// - a quest `on_objective_complete` fires at that objective's step, an
///   `on_complete` at the quest's completion step — the player is *forced* through
///   both on a path that plays them, so both directions are modelled; on a path
///   that never plays them they are unforced ([`firing_of`]);
/// - an environment trigger's **openings** fire at the `trigger` step the path
///   performs it in (`trigger_step`), and a trigger the path never performs opens
///   nothing; its **fills** seal every leg from step 0 — a wall is assumed up
///   from the start and never assumed down before somebody strikes it — and
///   are floor only from the step the path performs it in. A consequence the story dates is struck by
///   nobody: both its directions fire at the step whose completion opens its
///   gate, as a quest bundle's do;
/// - a trap payload and a dialogue-hosted `on_respawn` bundle have no step of
///   their own (a sprung trap, a death), so both are rooted conservatively at
///   step 0, which precedes every leg.
///
/// The **optional** roots — a trap the party may never trip, a death nobody is
/// forced to suffer, an offer nobody is forced to buy — register their *filling*
/// writes only. An unguaranteed firing may be assumed to have happened exactly when
/// assuming so is conservative: it can seal a region (the proof must survive the
/// seal), it can never unseal one (the proof may not lean on a wall the player might
/// never open). That is the same rule a shortcut gate already obeys — sealed for the
/// whole model, because the delve must be finishable the long way.
///
/// **A fill from such a root is registered, and marked unforced, because "it sealed"
/// and "you can stand on it" are two different conclusions and only the first is
/// conservative.** The same solid block that walls a doorway floors the cell above
/// it, so a fill assumed-to-have-happened both blocks the party (harder — sound) and
/// carries them (easier — unsound). Dropping the event would lose the seal; keeping
/// it as an ordinary fill lends the forced path footing off a beat nobody has to
/// play. So the event is kept and the *uncertainty travels with it*
/// ([`RegionEvent::is_forced`]); `crate::compiler::nav` is where the two conclusions part.
///
/// A **flood** needs no such split and gets none: a flooded cell is impassable and
/// never floor, which is already the pointwise-worst of "the water is there" and "it
/// is not", so an unforced flood is exactly as conservative as a forced one.
/// **One firing's writes, dated** — the one rule every runtime write of the
/// region model is registered by. A trigger's closing write stands from load as
/// a wall and as no floor (unforced at step 0): a wall is never assumed down
/// before somebody strikes it, and nobody stands on a block that is not laid
/// yet. From the step a path is sure to perform the trigger at, the block is
/// there, wall and floor. Its openings are dated by that step alone
/// (`by_trigger` is false of a consequence the story dates). An
/// optional firing may make a region impassable, never passable.
fn dated_writes(
    resolved: Vec<ResolvedWrite>,
    fire_step: usize,
    forced: bool,
    by_trigger: bool,
    blame: &dyn Fn() -> String,
) -> Vec<RegionEvent> {
    let mut out = Vec::new();
    for (region, write, laid) in resolved {
        let pressed = write.closes() && by_trigger;
        if pressed {
            let ev = RegionEvent::unforced(region, write, 0, blame()).pressed();
            out.push(match &laid {
                Some(b) => ev.laying(b),
                None => ev,
            });
            if !forced {
                continue;
            }
        }
        if !write.closes() && !forced {
            continue;
        }
        let ev = if forced {
            RegionEvent::forced(region, write, fire_step)
        } else {
            RegionEvent::unforced(region, write, fire_step, blame())
        };
        let ev = if pressed { ev.pressed() } else { ev };
        out.push(match &laid {
            Some(b) => ev.laying(b),
            None => ev,
        });
    }
    out
}

/// **An `apply-edits` firing** (spec-0134 §6): the batch, and how the path
/// fires it — dated by the region model's own rule, its cells added once the
/// edit replay has resolved them ([`edit_events`]).
#[derive(Clone, Debug, serde::Serialize)]
pub struct EditFiring {
    /// The batch it applies.
    pub batch: String,
    /// The critical-path step it fires at.
    pub fire_step: usize,
    /// Whether the party is certain to cause it.
    pub forced: bool,
    /// Whether a trigger fires it.
    pub by_trigger: bool,
    /// The beat it hangs off, in words, for when it is unforced.
    pub blame: String,
    /// Its place among the lines fired with it.
    pub turn: Turn,
}

/// **A by-effect batch's cells as dated runtime writes** (spec-0134 §6): for
/// every firing of `apply-edits`, the cells the replay resolved for its batch
/// (`writes`: batch id → cell → block), registered as one-cell writes under the
/// rule every runtime write takes ([`dated_writes`]), each with its block's
/// collision class ([`RegionWrite::of_block`]).
pub fn edit_events(
    firings: &[EditFiring],
    writes: &BTreeMap<String, BTreeMap<[i32; 3], String>>,
) -> Vec<RegionEvent> {
    let mut out = Vec::new();
    for f in firings {
        let Some(cells) = writes.get(&f.batch) else {
            continue;
        };
        let resolved: Vec<ResolvedWrite> = cells
            .iter()
            .map(|(cell, block)| {
                let write = RegionWrite::of_block(block);
                let laid = (write != RegionWrite::Clear).then(|| block.clone());
                ((*cell, *cell), write, laid)
            })
            .collect();
        let blame = f.blame.clone();
        out.extend(
            dated_writes(resolved, f.fire_step, f.forced, f.by_trigger, &|| {
                blame.clone()
            })
            .into_iter()
            .map(|ev| ev.at_turn(&f.turn)),
        );
    }
    out
}

/// **A `run` firing** (spec-0148 §3): the effect, the function it names, and
/// how the path fires it — dated by the region model's own rule, its writes
/// added once the content's account is read ([`authored_events`]).
#[derive(Clone, Debug, serde::Serialize)]
pub struct RunFiring {
    /// The effect's pointer.
    pub at: String,
    /// The function it names, under `content/function/`.
    pub function: String,
    /// The critical-path step it fires at.
    pub fire_step: usize,
    /// Whether the party is certain to cause it.
    pub forced: bool,
    /// Whether a trigger fires it.
    pub by_trigger: bool,
    /// Whether the `run` itself runs exactly once where it fires: no
    /// `audience` and no `in`, or addressed to the party (spec-0148 §2.2).
    pub certain: bool,
    /// The beat it hangs off, in words, for when it is unforced.
    pub blame: String,
    /// Its place among the lines fired with it.
    pub turn: Turn,
}

/// The remedy for a write of the campaign's own a proof would need and does
/// not lean on (spec-0148 §3.1), in words.
pub const REMEDY: &str = "Date the write: make the line certain — a plain line, with no \
                          `execute` and no `return` before it, in a function a `run` with no \
                          `audience` runs from a task's completion or a consequence the party \
                          cannot skip — or move its condition to the event's gate (the `run` \
                          effect's `when`)";

/// An opening no proof leans on, kept to be named: the region, and the
/// authored line that would open it with why it is not leaned on.
pub type UnleanedOpening = (([i32; 3], [i32; 3]), String);

/// **What the campaign's own lines write, as dated runtime writes**
/// (spec-0148 §3, §4.2): for every `run` firing, every read write of Space its
/// function reaches ([`crate::compiler::authored::space::Account::under_run`]),
/// each decomposed onto the regions it covers whole and registered under the
/// rule every runtime write takes ([`dated_writes`]): a certain line under a
/// forced root at the root's step; the same line where the root, the `run` or
/// the form is not exact, unforced at the root's step; an uncertain line,
/// unforced from world load on. A write no `run` reaches, in a function an
/// advancement or an enchantment enters, is unforced from world load on.
///
/// Returns the events and every opening the rule drops (an unforced write
/// may make a region impassable, never passable), each with the line, so a
/// proof that misses it can say what would have opened it.
pub(crate) fn authored_events(
    firings: &[RunFiring],
    account: &crate::compiler::authored::space::Account,
    regions: &[([i32; 3], [i32; 3])],
) -> (Vec<RegionEvent>, Vec<UnleanedOpening>) {
    use crate::compiler::authored::space::{Dated, decompose};
    let mut out = Vec::new();
    let mut dropped = Vec::new();
    let mut add = |w: &crate::compiler::authored::space::SpaceWrite,
                   step: usize,
                   forced: bool,
                   by_trigger: bool,
                   turn: Option<&Turn>,
                   why: String| {
        let writes = decompose(&w.writes, regions);
        if !forced {
            for (region, write, _) in &writes {
                if !write.closes() {
                    dropped.push((
                        *region,
                        format!("the content line {} ({why}). {REMEDY}", w.words()),
                    ));
                }
            }
        }
        let blame = format!("the content line {}, {why}. {REMEDY}", w.words());
        out.extend(
            dated_writes(writes, step, forced, by_trigger, &|| blame.clone())
                .into_iter()
                .map(|ev| if w.quiet { ev.quietly() } else { ev })
                .map(|ev| match turn {
                    Some(t) => ev.at_turn(&t.in_content(&w.function, w.line)),
                    None => ev,
                }),
        );
    };
    for f in firings {
        for (w, dated) in account.under_run(&f.function, &f.at, f.certain) {
            match dated {
                Dated::Certain => add(
                    w,
                    f.fire_step,
                    f.forced,
                    f.by_trigger,
                    Some(&f.turn),
                    format!("reached from {}", f.blame),
                ),
                Dated::AtRoot => add(
                    w,
                    f.fire_step,
                    false,
                    false,
                    Some(&f.turn),
                    if f.certain && w.sure {
                        format!("reached from {}", f.blame)
                    } else if w.sure {
                        format!(
                            "run by the `run` at `{}`, which runs once for each one it \
                             addresses and may run for none",
                            f.at
                        )
                    } else {
                        format!("a `{}`, which may keep what a cell held", w.form.word())
                    },
                ),
                Dated::Uncertain => add(
                    w,
                    0,
                    false,
                    false,
                    None,
                    format!(
                        "an uncertain line under the `run` at `{}`: {}",
                        f.at,
                        account
                            .certainty
                            .why_uncertain(&w.function, w.line)
                            .unwrap_or_else(|| "it is not reached certainly".to_string())
                    ),
                ),
            }
        }
    }
    for w in account.loose() {
        add(
            w,
            0,
            false,
            false,
            None,
            "in a function no `run` reaches, entered by an advancement or an enchantment"
                .to_string(),
        );
    }
    (out, dropped)
}

/// **The frames the engine derives** (spec-0148 §5.1, §6.2): one frame per
/// cell of `closure` — a cell a fluid may flow into, a falling block or a
/// member's placing may lay a block in, or a floor block may leave empty
/// where no write empties it too — each read by every proof as any frame is
/// (`RegionEvents::frames`). A reader's other state is no frame: it changes
/// no cell's passage, and the account of what a cell may hold carries it.
pub(crate) fn derived_frames(closure: &crate::compiler::mayhold::Closure) -> Vec<Frame> {
    use crate::compiler::mayhold::Behaviour;
    use delvewright_dsl::blockshape::{Collision, collision_class};
    let mut out = Vec::new();
    for d in &closure.derived {
        if d.behaviour == Behaviour::Kept {
            continue;
        }
        let block = match d.leaves.as_deref() {
            None => d.write.block.clone(),
            Some(left) => {
                // Only footing is at stake: a cell a block leaves empty is
                // more open, and one a write empties as well is the region
                // model's own.
                if d.emptied
                    || !matches!(
                        collision_class(left),
                        Collision::FullCube | Collision::PartialFloor(_) | Collision::Tips
                    )
                {
                    continue;
                }
                left.to_string()
            }
        };
        out.push(Frame {
            region: d.write.region,
            blocks: vec![block],
            label: format!("{} (spec-0148 §6.2)", d.write.label),
            origin: FrameOrigin::Derived(d.behaviour),
            causes: d.causes.clone(),
        });
    }
    out
}

pub(in crate::compiler::plan) fn collect_region_events(
    campaign: &Campaign,
    anchors: &BTreeMap<(String, String), ResolvedAnchor>,
    path: &PathFiring,
    ways: &crate::compiler::ways::WayStaging,
    (edit_firings, run_firings): (&mut Vec<EditFiring>, &mut Vec<RunFiring>),
) -> Vec<RegionEvent> {
    // spec-0051 §8.6: a bundle rooted in an OPTIONAL quest is one the party
    // may never fire. The exported path plays the finale's closure alone, so
    // there it is unforced and lays no footing; a story world that performs
    // the quest has its steps on its own path, and there it fires
    // ([`firing_of`]). Crediting it on a path that does not play it is the
    // direction that ships if it is wrong.
    let mut out = Vec::new();
    for_each_gate_effect(campaign, &mut |site, e| {
        // How a firing is BLAMED when it turns out to be unforced. Worded off the
        // root the site already carries, so the diagnostic names the beat an author
        // can go and look at rather than a JSON pointer alone.
        let blame = || match site.root {
            EffectRoot::TrapPayload(t) => {
                format!(
                    "the payload of trap `{}`, which the party may never spring",
                    t.id
                )
            }
            EffectRoot::DialogueRespawn => format!(
                "a `set-checkpoint` `on_respawn` bundle at `{}`, which runs only if somebody dies",
                site.path
            ),
            EffectRoot::ShortcutUnlock => format!(
                "a shortcut's `on_unlock` bundle at `{}`, which fires only if the party opens the \
                 shortcut from its far side",
                site.path
            ),
            EffectRoot::OnDeath => format!(
                "the campaign's `on_death` bundle at `{}`, which runs only if somebody dies",
                site.path
            ),
            EffectRoot::ShopOffer => format!(
                "a shop offer's effects at `{}`, which fire only if the party buys it",
                site.path
            ),
            EffectRoot::OnKill(f) => format!(
                "the `on_kill` bundle of {} `{}`, which fires only on a kill a player is \
                 credited with",
                f.word(),
                f.id()
            ),
            EffectRoot::LoopCross(l) => format!(
                "the `on_cross` bundle of loop `{}` at `{}`, which fires only on a crossing \
                 the path does not make",
                l.id, site.path
            ),
            EffectRoot::ObjectiveExpire { quest, objective } => format!(
                "the `on_expire` bundle of `{objective}` in quest `{quest}`, which fires only in \
                 a world where its clock runs out first"
            ),
            // The two DAG roots reach this arm when this path never plays the
            // beat at all — an optional quest (spec-0051 §8.6) the exported path
            // or a skipping world leaves out, or a branch the path does not take;
            // on a path that plays the beat it is forced and a forced event
            // carries no blame. Naming the quest is the whole value: "a beat
            // nobody has to play" is unactionable, and "the completion of quest
            // `quest/crypt`" sends the author to the strand that laid the footing.
            EffectRoot::ObjectiveComplete { quest, objective }
                if !path.obj_step.contains_key(objective) =>
            {
                format!("the `{objective}` bundle of quest `{quest}`, which this path never plays")
            }
            // On the path and still unforced: the line's own gate,
            // or one enclosing it, does not hold where the path reaches it (or
            // holds only on a value no ordered walk can date).
            EffectRoot::ObjectiveComplete { objective, .. } => format!(
                "the line at `{}` of the `{objective}` bundle, whose gate does not hold where \
                 this path plays it",
                site.path
            ),
            EffectRoot::QuestComplete(q) if !path.quests.contains(q.id.as_str()) => format!(
                "the completion of quest `{}`, which this path never plays",
                q.id
            ),
            EffectRoot::QuestComplete(q) => format!(
                "the line at `{}` of quest `{}`'s completion, whose gate does not hold where \
                 this path plays it",
                site.path, q.id
            ),
            // A trigger the path performs, before the step it performs it at.
            EffectRoot::Trigger(t) if path.trigger_step.contains_key(t.id.as_str()) => format!(
                "the effects of trigger `{}`, which are in the world only once it is performed",
                t.id
            ),
            EffectRoot::Trigger(t) => format!(
                "the effects of trigger `{}`, which the critical path never performs",
                t.id
            ),
            EffectRoot::AssemblyLand(m) => format!(
                "a strike `on_land` bundle of assembly `{}` at `{}`, which fires only if a \
                 blow lands on a player who stood in its reach",
                m.id, site.path
            ),
        };
        // A trigger somebody strikes. A consequence the story dates is struck by
        // nobody: its bundle stands or falls with its step, as a quest's does.
        let by_trigger = matches!(site.root, EffectRoot::Trigger(t)
            if consequence_step(path, t.id.as_str()).is_none());
        for (fire_step, forced) in firings_of(site, path) {
            // spec-0134 §6: a world-edits batch that waits for its beat is resolved
            // against the assembled world, which the plan does not hold; its firing
            // is dated here, by the same rule as every write, and its cells are
            // added when the replay has resolved them ([`edit_events`]).
            if let Some(batch) = e.apply_edits() {
                edit_firings.push(EditFiring {
                    batch: batch.as_str().to_string(),
                    fire_step,
                    forced,
                    by_trigger,
                    blame: blame(),
                    turn: site.turn.clone(),
                });
                continue;
            }
            // spec-0148 §4.2: a `run` is the sixth spelling of a write. What its
            // function writes is read from the campaign's content at the build;
            // its firing is dated here, by the same rule as every write, and its
            // writes are added once the content is read ([`authored_events`]).
            if let Verb::Run { function, .. } = &e.verb {
                run_firings.push(RunFiring {
                    at: site.path.clone(),
                    function: function.clone(),
                    fire_step,
                    forced,
                    by_trigger,
                    certain: crate::compiler::authored::space::run_is_certain(e),
                    blame: blame(),
                    turn: site.turn.clone(),
                });
                continue;
            }
            // The one reading of what this effect writes ([`effect_writes`]).
            let resolved = effect_writes(e, anchors, ways);
            if resolved.is_empty() {
                continue; // an unresolvable anchor is DW0142/DW0343/DW0360's finding
            }
            out.extend(
                dated_writes(resolved, fire_step, forced, by_trigger, &|| blame())
                    .into_iter()
                    .map(|ev| ev.at_turn(&site.turn)),
            );
        }
    });
    // The props an objective places when it ACTIVATES (gap 13): a conjured
    // `collect` chest — the one activation write left; an `interact`'s block
    // stands from load (spec-0117 §5.1). A runtime write like any other, read
    // off the same one place the emitter reads it ([`activation_prop`]).
    //
    // Activation has no step of its own: the objective is placed the tick its
    // gate first holds, which is some point before it completes and after load.
    // So the prop is registered the way a write whose firing is uncertain is:
    // sealed from load (unforced — it walls, and lays no footing a leg may
    // stand on before it exists), and forced from the step the path completes
    // the objective at (it is certainly there by then, wall and floor).
    for q in &campaign.quests.content.quests {
        let area = campaign
            .quest_plan
            .content
            .quests
            .iter()
            .find(|p| p.id.as_str() == q.id.as_str())
            .map_or("", |p| p.area.as_str());
        for o in &q.objectives {
            let Some((cell, block)) = activation_prop(anchors, area, o) else {
                continue;
            };
            let write = RegionWrite::of_block(&block);
            let region = (cell, cell);
            if write.closes() {
                out.push(
                    RegionEvent::unforced(
                        region,
                        write,
                        0,
                        format!(
                            "the `{block}` objective `{}` places when it activates, a point no \
                             critical-path step dates",
                            o.id()
                        ),
                    )
                    .laying(&block),
                );
            }
            if let Some(&step) = path.obj_step.get(o.id().as_str()) {
                out.push(RegionEvent::forced(region, write, step).laying(&block));
            }
        }
    }
    out
}

/// **The block an objective places when it activates, and where** (gap 13):
/// a `collect` conjures a `minecraft:chest` at its anchor unless it adopts a
/// holder already in the world (a container, a frame or a stand) or its item
/// is dropped by a fight. `None` for every other objective — an `interact`'s
/// block stands from load (spec-0117 §5.1, [`Plan::load_prop_events`]) — and
/// for an anchor that is not a point in the quest's area.
///
/// The one list: the activation function the datapack runs
/// (`emit::objective::activation_commands`) and the region model
/// ([`collect_region_events`]) both read it, so the block the model walls a
/// leg with is the block the server places.
pub(crate) fn activation_prop(
    anchors: &BTreeMap<(String, String), ResolvedAnchor>,
    area: &str,
    o: &Objective,
) -> Option<([i32; 3], String)> {
    let point = |anchor: &str| match anchors.get(&(area.to_string(), anchor.to_string())) {
        Some(ResolvedAnchor::Point { pos, .. }) => Some(*pos),
        _ => None,
    };
    match o {
        Objective::Collect {
            anchor, dropped_by, ..
        } => {
            if dropped_by.is_some()
                || o.collect_gathered()
                || o.collect_holder()
                    .is_some_and(|c| point_any_in(anchors, c.as_str()).is_some())
            {
                return None;
            }
            point(anchor.as_str()).map(|p| (p, "minecraft:chest".to_string()))
        }
        _ => None,
    }
}

/// Every flag write one path's world can hold, dated ([`region_events_of`]),
/// and every datum an unforced firing writes.
fn flag_events(
    campaign: &Campaign,
    path: &PathFiring,
    npcs: &[NpcPlan],
) -> (Vec<FlagEvent>, BTreeSet<String>) {
    let mut flags: Vec<FlagEvent> = Vec::new();
    let mut unforced_writers: BTreeSet<String> = BTreeSet::new();
    for_each_gate_effect(campaign, &mut |site, e| {
        let set = match &e.verb {
            Verb::SetFlag { flag, .. } => Some(flag.as_str()),
            _ => None,
        };
        let writes_state = e.writes_state().map(|(id, _)| id.as_str().to_string());
        if set.is_none() && writes_state.is_none() {
            return;
        }
        // A bundle of a quest this path's world never completes never fires on
        // it: the world that completes it is a different path, judged on its
        // own.
        let quest = match &site.root {
            EffectRoot::ObjectiveComplete { quest, .. } => Some(*quest),
            EffectRoot::QuestComplete(q) => Some(q.id.as_str()),
            _ => None,
        };
        if quest.is_some_and(|q| !path.quests.contains(q)) {
            return;
        }
        let (fire_step, forced) = firing_of(site, path);
        if let Some(flag) = set {
            flags.push(FlagEvent {
                flag: flag.to_string(),
                fire_step,
                forced,
            });
        }
        if let Some(id) = writes_state
            && !forced
        {
            unforced_writers.insert(id);
        }
    });
    for npc in npcs {
        for opt in &npc.options {
            for f in &opt.sets_flags {
                flags.push(FlagEvent {
                    flag: f.clone(),
                    fire_step: 0,
                    forced: false,
                });
                for (obj, (who, n)) in &path.talk_taken {
                    if *who == npc.npc_id
                        && i32::try_from(*n).is_ok_and(|n| n == opt.n)
                        && let Some(&step) = path.obj_step.get(obj)
                    {
                        flags.push(FlagEvent {
                            flag: f.clone(),
                            fire_step: step,
                            forced: true,
                        });
                    }
                }
            }
        }
    }
    let disarms = campaign
        .quests
        .content
        .traps
        .iter()
        .filter_map(|t| t.disarm.as_ref().map(|d| d.sets_flag.as_str()))
        .chain(
            campaign
                .quests
                .content
                .timed_gates
                .iter()
                .filter_map(|g| g.disarm.as_ref().map(|d| d.sets_flag.as_str())),
        );
    for f in disarms {
        flags.push(FlagEvent {
            flag: f.to_string(),
            fire_step: 0,
            forced: false,
        });
    }
    // A branch alternative this path's world does not take is set by nothing
    // on this path, whatever root its setters hang off.
    flags.retain(|e| e.forced || !path.branch_excluded.contains(&e.flag));
    (flags, unforced_writers)
}

/// **The flags the consequence `t` waits on**, where those are the whole of
/// its gate and it fires once: `None` for a gate that forbids a flag or reads
/// a datum, whose turn to true no flag dates, and for one that fires again.
pub(super) fn awaited_flags(
    campaign: &Campaign,
    t: &delvewright_dsl::EnvTrigger,
) -> Option<Vec<delvewright_dsl::FlagId>> {
    let gate = t.gate().to_act(delvewright_dsl::Conditions::of(campaign));
    (t.once
        && gate.forbids_flags().is_empty()
        && gate.requires_state().is_empty()
        && !gate.requires_flags().is_empty())
    .then(|| gate.requires_flags().to_vec())
}

/// **Keep the consequences the story dates** ([`PathFiring::consequences`]):
/// one whose gate waits on a flag nothing can set before the step it fires at
/// here. A flag an act nobody orders may set as well — a disarm, a dialogue
/// button, a purchase — may open the gate earlier than the path does, so its
/// consequence is no dated firing and is read as a trigger the path never
/// performs: its fills stand from load and its openings are not credited.
///
/// A consequence may wait on another's flag, so the rule is taken until no
/// more fall.
pub(super) fn keep_dated_consequences(
    campaign: &Campaign,
    path: &mut PathFiring,
    npcs: &[NpcPlan],
) {
    while !path.consequences.is_empty() {
        let (flags, _) = flag_events(campaign, path, npcs);
        let dated = |id: &str| {
            let at = consequence_step(path, id)?;
            let t = campaign
                .quests
                .content
                .triggers
                .iter()
                .find(|t| t.id.as_str() == id)?;
            awaited_flags(campaign, t)?
                .iter()
                .any(|f| {
                    flags
                        .iter()
                        .filter(|e| e.flag == f.as_str())
                        .map(|e| e.fire_step)
                        .min()
                        == Some(at)
                })
                .then_some(())
        };
        let kept: BTreeMap<String, String> = path
            .consequences
            .iter()
            .filter(|(id, _)| dated(id).is_some())
            .map(|(id, o)| (id.clone(), o.clone()))
            .collect();
        if kept.len() == path.consequences.len() {
            return;
        }
        path.consequences = kept;
    }
}

/// The step a dated consequence fires at on `path`.
fn consequence_step(path: &PathFiring, id: &str) -> Option<usize> {
    path.obj_step.get(path.consequences.get(id)?).copied()
}

/// **Every flag write and datum the region model reads off one path**
/// (spec-0088 §4.2): the [`RegionEvents`] beside `writes`, in the path's own
/// step space.
///
/// The flags are collected by the walk [`collect_region_events`] takes, and
/// dated by the same [`firing_of`]:
///
/// - a `set-flag` effect at any root: [`firing_of`]'s step and forcedness;
/// - a dialogue option's `set-flag`: unforced at step 0 — a button can be
///   pressed whenever its own gate holds, which no step bounds — and, for the
///   option a `talk-to` on this path takes, forced at that objective's step too;
/// - a trap's or a timed gate's `disarm.sets_flag`: unforced at step 0 — an act
///   nothing forces;
///
/// and a setter in a bundle of a quest this path's world never completes, or an
/// unforced setter of a branch flag this path's world never holds
/// ([`PathFiring::branch_excluded`]), is dropped: the world that takes that
/// alternative is a different path, judged on its own.
///
/// The data are the guaranteed replay's values ([`PathFiring::data_before`]),
/// keyed by critical-path step, plus every datum an unforced firing writes.
pub(crate) fn region_events_of(
    campaign: &Campaign,
    writes: Vec<RegionEvent>,
    path: &PathFiring,
    npcs: &[NpcPlan],
) -> RegionEvents {
    let (flags, unforced_writers) = flag_events(campaign, path, npcs);
    let before = path
        .data_before
        .iter()
        .filter_map(|(obj, vals)| Some((*path.obj_step.get(obj)?, vals.clone())))
        .collect();
    RegionEvents {
        writes,
        flags,
        data: DataReplay {
            before,
            end: path.data_end.clone(),
            unforced_writers,
        },
        keep_out: path.keep_out.clone(),
        armed: path.armed.clone(),
        unleaned: Vec::new(),
        frames: Vec::new(),
        by_box: Default::default(),
    }
}

/// **The loop half of a path's datum replay and flags** (spec-0086 §5.2 ×
/// spec-0088 §4.1): the data only loops write are dated by the path's exercise
/// steps — each objective step after an exercise, and the end of the path,
/// reads the loop-owned values the exercise left — and every flag an
/// exercise's `on_cross` set is set, forced, at that step. So a loop slab's
/// gate is read by [`crate::compiler::nav::liveness_of`] from the same events
/// every staged gate is, and a loop-owned datum is never an undatable write.
pub(in crate::compiler::plan) fn with_loop_exercises(
    mut events: RegionEvents,
    spliced: &crate::compiler::r#loop::Spliced,
) -> RegionEvents {
    for id in &spliced.owned {
        events.data.unforced_writers.remove(id);
    }
    for ex in &spliced.exercises {
        // The leg that arrives at the exercise step itself is walked before its
        // crossings: it reads the values as they stood, not as they will be.
        let standing = events.data.at(ex.step).clone();
        events.data.before.entry(ex.step).or_insert(standing);
        for (step, vals) in events.data.before.iter_mut() {
            if *step > ex.step {
                for (id, v) in &ex.owned_after {
                    vals.insert(id.clone(), Some(*v));
                }
            }
        }
        for (id, v) in &ex.owned_after {
            events.data.end.insert(id.clone(), Some(*v));
        }
        for f in &ex.flags_after {
            events.flags.push(FlagEvent {
                flag: f.clone(),
                fire_step: ex.step,
                forced: true,
            });
        }
    }
    events
}

/// **When a firing happens, and whether the party can avoid causing it** — read
/// off the site's [`EffectRoot`] and nowhere else.
///
/// One function because it is one reading. [`collect_region_events`] credits the
/// geometry from it and [`collect_way_openings`] states the disposition from it;
/// two copies of this match would be two instruments that agree until the day a
/// root is added to one of them.
///
/// - a quest `on_objective_complete` fires at that objective's step, an
///   `on_complete` at the quest's completion step — the player is *forced*
///   through both on a path that plays them, an optional quest's included (a
///   story world that performs it plays its steps, and every later leg of that
///   path finds what they opened); a path that never performs the objective,
///   or never completes the quest (an optional quest the exported path or a
///   skipping world leaves out, a branch it does not take), is unforced at
///   step 0;
/// - an environment trigger fires at the `trigger` step the path performs it in,
///   forced; a consequence the story dates ([`PathFiring::consequences`]) at the
///   step whose completion opens its gate, forced; one the path never performs
///   is unforced at step 0;
/// - a trap payload and a dialogue-hosted `on_respawn` bundle have no step of
///   their own (a sprung trap, a death), so both are rooted conservatively at
///   step 0, which precedes every leg.
///
/// The **optional** roots — a trap the party may never trip, a death nobody is
/// forced to suffer, an offer nobody is forced to buy, a shortcut opened from its
/// far side — are unforced: every shortcut gate is registered sealed at step 0 so
/// the delve is proven completable with no shortcut ever taken, which is exactly
/// "the party may never fire this bundle".
pub(crate) fn firing_of(site: &GateSite<'_>, path: &PathFiring) -> (usize, bool) {
    if path.at_load.contains(&site.path) {
        return (0, true);
    }
    let fires = path.fires(&site.path);
    match &site.root {
        // Fired at the objective's own step on a path that performs it, and
        // forced there only for a line the path's replay fires with its whole
        // gate decided open. A path that never performs the objective never
        // fires its bundle, so it is unforced there — exactly a trigger the
        // path never performs. The quest's optionality is not read: a path
        // that plays an optional quest's objective is a world whose party
        // played it, and every later leg of that path finds what it opened;
        // a world that skips the quest has no step for it, and the exported
        // path plays the finale's closure alone.
        EffectRoot::ObjectiveComplete { objective, .. } => match path.obj_step.get(*objective) {
            Some(&s) => (s, fires),
            None => (0, false),
        },
        // The same rule over the quest: its completion fires on a path that
        // completes it, and on no other.
        EffectRoot::QuestComplete(q) if path.quests.contains(q.id.as_str()) => {
            (quest_complete_step(q, &path.obj_step), fires)
        }
        EffectRoot::QuestComplete(_) => (0, false),
        // spec-0133 §6: an expiry is dated at its objective's own step, and
        // fires only on a path whose replay expires the objective there — a
        // story world's expiry witness. On every other path the replay never
        // fires it, so it is unforced, exactly as a completion bundle is on a
        // path that expires the objective instead.
        EffectRoot::ObjectiveExpire { objective, .. } => match path.obj_step.get(*objective) {
            Some(&s) => (s, fires),
            None => (0, false),
        },
        // Performed by the path at its own `trigger` step, or not at all: a
        // trigger nobody on the path fires is as optional as a trap nobody
        // springs. A line of it is forced only where its gate holds at that step.
        EffectRoot::Trigger(t) => match path.press_step(t.id.as_str(), &site.path) {
            Some(s) => (s, fires),
            // spec-0145 §5.3: a consequence is performed by nobody and fires
            // at the step whose completion opens its gate.
            None => match consequence_step(path, t.id.as_str()) {
                Some(s) => (s, fires),
                None => (0, false),
            },
        },
        EffectRoot::TrapPayload(_)
        | EffectRoot::DialogueRespawn
        | EffectRoot::ShortcutUnlock
        | EffectRoot::OnDeath
        | EffectRoot::ShopOffer
        | EffectRoot::OnKill(_)
        | EffectRoot::AssemblyLand(_)
        | EffectRoot::LoopCross(_) => (0, false),
    }
}

/// **Every firing of a line on a path**: [`firing_of`]'s, then each later press
/// of its trigger that is sure to fire it again ([`PathFiring::pressed_again`]).
pub(crate) fn firings_of(site: &GateSite<'_>, path: &PathFiring) -> Vec<(usize, bool)> {
    let first = firing_of(site, path);
    let again = path.pressed_again(&site.path).iter().map(|&s| (s, first.1));
    std::iter::once(first).chain(again).collect()
}

/// The first step of the exported path whose bundle is sure to fire a
/// `spawn-wave` of `wave` ([`firing_of`]), or `None` where nothing on the path is.
pub(crate) fn spawn_step(plan: &Plan, wave: &str) -> Option<usize> {
    let mut first: Option<usize> = None;
    for_each_gate_effect(plan.campaign, &mut |site, e| {
        if e.spawn_wave().is_some_and(|w| w.as_str() == wave) {
            let (step, forced) = firing_of(site, &plan.path_firing);
            if forced {
                first = Some(first.map_or(step, |f| f.min(step)));
            }
        }
    });
    first
}

/// The critical-path step an effect root's bundle fires at on the default path,
/// for a reader that orders writes along it (spec-0086 §4.6): an objective's
/// step, a quest's completion step, and step `0` — preceding everything — for
/// every root with no step of its own.
pub(crate) fn root_step(plan: &Plan, root: &EffectRoot<'_>) -> usize {
    match root {
        EffectRoot::ObjectiveComplete { objective, .. } => {
            plan.objective_steps.get(*objective).copied().unwrap_or(0)
        }
        EffectRoot::QuestComplete(q) => quest_complete_step(q, &plan.objective_steps),
        _ => 0,
    }
}

/// Every `open-way` the campaign writes, with the quest-DAG point it fires at and
/// whether the party is forced to cause it (spec-0042 §2.5).
///
/// The same [`for_each_gate_effect`] walk and the same [`firing_of`] reading the
/// region-write model uses, so an `open-way` nested in a `sequence` step, a trap
/// payload or a shop offer is found by existing rather than by being remembered —
/// and is judged unforced there for the same reason its fill is.
pub(crate) fn collect_way_openings(
    campaign: &Campaign,
    path: &PathFiring,
) -> Vec<crate::compiler::ways::WayOpening> {
    let mut out = Vec::new();
    for_each_gate_effect(campaign, &mut |site, e| {
        let Some((piece, name)) = e.way_write() else {
            return;
        };
        let (fire_step, forced) = firing_of(site, path);
        out.push(crate::compiler::ways::WayOpening {
            prefab_id: piece.as_str().to_string(),
            way: name.to_string(),
            path: site.path.clone(),
            stage: site.stage,
            fire_step,
            forced,
        });
    });
    out
}

impl Plan<'_> {
    /// **The props the datapack sets at load, as region writes** — every
    /// pressable's block (spec-0117 §5.1; [`crate::compiler::pressable::props`],
    /// the list `setup_finish` writes, a door's two halves included), forced at
    /// step 0: nobody plays a beat for a lever to stand where the world was
    /// shipped with it. What each leaves is read
    /// off its block ([`RegionWrite::of_block`]), so a lever or a button is a
    /// pass and a chiselled block is a wall.
    ///
    /// Added to every path's events ([`Plan::build`],
    /// [`Plan::branch_gate_model`]) once the plan exists, because the list is the
    /// plan's: the synthesized press answers join the author's triggers there.
    ///
    /// A door's two halves are one write over its two cells, laid with its
    /// lower half: what each cell holds is [`crate::compiler::region_fill`]'s
    /// answer for its course, as for every other write of a two-high block. A
    /// write per half would make each cell its own region's bottom course, and
    /// the upper half would be laid as a lower one.
    pub(crate) fn load_prop_events(&self) -> Vec<RegionEvent> {
        self.presses()
            .iter()
            .filter(|p| p.places_block)
            .map(|p| {
                let cells = p.cells();
                let region = (cells[0], *cells.last().expect("a press has a cell"));
                let write = RegionWrite::of_block(&p.block);
                let ev = RegionEvent::forced(region, write, 0);
                if write == RegionWrite::Clear {
                    ev
                } else {
                    ev.laying(&p.block)
                }
            })
            .chain(self.shot_targets().into_iter().map(|(_, cell, block)| {
                RegionEvent::forced((cell, cell), RegionWrite::of_block(&block), 0).laying(&block)
            }))
            .collect()
    }

    /// **The target blocks a `shot` trigger places** (spec-0134 §2): each
    /// `shot` trigger's prop at its anchor's cell, `(trigger id, cell, block)`,
    /// in declaration order. Laid at load like every prop, and stood in the
    /// region model as a forced write at step 0.
    pub(crate) fn shot_targets(&self) -> Vec<(String, [i32; 3], String)> {
        self.campaign
            .quests
            .content
            .triggers
            .iter()
            .filter(|t| matches!(t.on, delvewright_dsl::TriggerOn::Shot))
            .filter_map(|t| {
                let cell = self.point_any(t.at_anchor()?)?;
                let block = t.prop.as_ref()?.block.clone();
                Some((t.id.as_str().to_string(), cell, block))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A frame stands by the latest fired write of its cause's box**
    /// ([`Frame::stands`], [`FiredWrites`]): over generated writes to a few
    /// boxes, several a step, and frames of one and two causes, the answer
    /// read off the box index is the one a walk over every write in order
    /// gives, at every step. A write changed after the index was taken is
    /// read as changed. Perturbation: a tie within a step given to the first
    /// listed.
    #[test]
    fn a_frame_stands_by_the_latest_fired_write_of_its_box() {
        let mut seed = 11u64;
        let mut next = |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n as u64) as usize
        };
        let blocks = ["minecraft:stone", "minecraft:sand", "minecraft:water"];
        let boxed = |i: usize| ([i as i32, 0, 0], [i as i32, 3, 3]);
        let walked = |events: &RegionEvents, f: &Frame, fired: &dyn Fn(usize) -> bool| {
            f.causes.as_ref().unwrap().iter().any(|(region, block)| {
                let mut lays: BTreeSet<&str> = BTreeSet::new();
                let mut latest: Option<&RegionEvent> = None;
                let mut held = false;
                for ev in events.iter().filter(|ev| ev.region == *region) {
                    held = true;
                    lays.extend(ev.block());
                    if fired(ev.fire_step) && latest.is_none_or(|l| ev.fire_step >= l.fire_step) {
                        latest = Some(ev);
                    }
                }
                !held
                    || !lays.contains(block.as_str())
                    || latest.is_some_and(|l| l.block() == Some(block.as_str()))
            })
        };
        let (mut standing, mut lapsed) = (0, 0);
        for _ in 0..60 {
            let writes: Vec<RegionEvent> = (0..12)
                .map(|_| {
                    let (at, step) = (boxed(next(3)), next(5));
                    match next(4) {
                        3 => RegionEvent::forced(at, RegionWrite::Clear, step),
                        b => RegionEvent::forced(at, RegionWrite::Fill, step).laying(blocks[b]),
                    }
                })
                .collect();
            let mut events = RegionEvents::from(writes);
            for round in 0..2 {
                for causes in 1..=2 {
                    let f = Frame {
                        region: boxed(9),
                        blocks: Vec::new(),
                        label: String::new(),
                        origin: FrameOrigin::Declared,
                        causes: Some(
                            (0..causes)
                                .map(|_| (boxed(next(4)), blocks[next(3)].to_string()))
                                .collect(),
                        ),
                    };
                    for arrival in 0..6 {
                        let fired = |s: usize| s < arrival && s != 2;
                        let stands = f.stands(&FiredWrites::of(&events, &fired));
                        assert_eq!(stands, walked(&events, &f, &fired), "round {round}");
                        standing += usize::from(stands);
                        lapsed += usize::from(!stands);
                    }
                }
                let last = events.len() - 1;
                events[last] =
                    RegionEvent::forced(boxed(0), RegionWrite::Fill, 4).laying("minecraft:sand");
            }
        }
        assert!(
            standing > 100 && lapsed > 100,
            "{standing} stand, {lapsed} do not"
        );
    }

    /// **A shut trapdoor bar stops a body.** The pinned jar's collision box of
    /// a closed trapdoor is its plate across the whole cell, 0..3/16 at the
    /// bottom half and 13..16/16 at the top, whatever its facing
    /// (`collision-tops-1.21.11.tsv`; facing only places an open panel). A body
    /// passes through neither plate, so a region write laying one, or the
    /// world's own bar of one, walls its cell: an iron trapdoor (a hand does
    /// not open it) is a [`RegionWrite::Fill`] in every closed state, never a
    /// pass, and a body cannot drop through it into the cell below. A wooden
    /// trapdoor is a door a hand opens: the static model passes a body through
    /// its cell in either state.
    #[test]
    fn a_shut_trapdoor_bar_is_a_fill_in_every_closed_state() {
        use delvewright_dsl::blockshape::passes_body;
        let mut judged = 0usize;
        for half in ["bottom", "top"] {
            for facing in ["north", "south", "east", "west"] {
                let iron = format!(
                    "minecraft:iron_trapdoor[facing={facing},half={half},open=false,\
                     powered=false,waterlogged=false]"
                );
                assert_eq!(RegionWrite::of_block(&iron), RegionWrite::Fill, "{iron}");
                assert!(RegionWrite::of_block(&iron).closes(), "{iron}");
                assert!(!passes_body(&iron), "{iron}");
                let oak = iron.replace("iron_trapdoor", "oak_trapdoor");
                assert_eq!(RegionWrite::of_block(&oak), RegionWrite::Fill, "{oak}");
                assert!(passes_body(&oak), "a hand opens {oak}");
                judged += 1;
            }
        }
        assert_eq!(judged, 8, "two halves, four facings");
    }
}
