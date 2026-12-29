//! **What a block state does to a body that walks into it** (spec-0056) — the
//! one authority, for every crate in this workspace.
//!
//! One question: *given a vanilla block state, may a body occupy its cell, may a
//! body stand on it, and if so at what height?* Every walk in this repository
//! asks it — `delvec`'s route proofs, the grammar back end's contract gates, the
//! admission pipeline's light probe — and until spec-0056 each of them answered
//! it privately. Three copies, measured disagreeing in both directions: the
//! grammar walk read *air or a skull* and called a torch a wall; the light probe
//! kept a nine-id list that called open water walkable; `delvec` alone had a real
//! collision table and could not lend it to either.
//!
//! # Why this module is in `delvewright-dsl`
//!
//! The same argument that placed [`crate::metrics::step_allowed`], and it has two
//! halves.
//!
//! *Reachability.* Two readers ask this table the same question and share no
//! dependency edge with each other: the engine (`delvec::schem`'s walk,
//! `delvec::grammar`'s contract checker, the compiler's navigation model) and
//! the prefab generators, which are a workspace of their own that may not depend
//! on `delvec`. `delvewright-dsl` is the one crate both can depend on, and both
//! do — the generators through `prefab-invariants`, which re-exports this
//! module under the name their invariants already spell.
//!
//! *Object class.* A collision box is a fact about **a vanilla block state under
//! the pinned game version** (ADR-0009, Minecraft Java 1.21.11) — the same kind of
//! pinned-physics fact, in the same sixteenths, as the auto-step and jump-apex
//! budgets already in [`crate::metrics`]. [`collision_top_16`] is what a correct
//! rise measurement is made *of*: `metrics` says how far a body may climb, this
//! module says from what height to what height.
//!
//! # The rule, in one table
//!
//! [`Collision`] is the classification and [`collision_class`] computes it. Its
//! three answers are what a walk needs and all a walk gets:
//!
//! | class | [`Collision::passes_body`] | [`Collision::supports_body`] | [`Collision::floor_top_16`] |
//! |---|---|---|---|
//! | [`Collision::Air`] | yes | no | — |
//! | [`Collision::Thin`] (top < 8/16) | yes | no | — (the body rests on the block below) |
//! | [`Collision::PartialFloor`] (8..16, or a measured box under 8 — [`measured_thin_floor_16`]) | no | yes | the measured top |
//! | [`Collision::FullCube`] | no | yes | 16 |
//! | [`Collision::TallBarrier`] (fence, wall) | no | **no** | — |
//! | [`Collision::OpensByHand`] | **yes** | no | — |
//! | [`Collision::Fluid`] | no | no | — |
//! | [`Collision::Climbable`] (ladder, vines) | yes | no | — (what holds the body is the climb) |
//! | [`Collision::Tips`] (big dripleaf) | no | **no** | — (the leaf tips a body standing on it off) |
//!
//! Two rows are not the naive complement of each other, and that is the whole
//! reason there are two columns. A **fluid** cell is a cell whose water or lava
//! the *block* brings — a free `water`/`lava` block, and equally a `seagrass`
//! tuft or a `kelp` stem, whose vanilla block carries a water source in its own
//! cell ([`is_submerged_by_nature`]). A **tall barrier** is 1.5 blocks on a 1-block
//! cell: a body neither passes through it nor reaches its top face by jumping. A
//! **door a hand opens** — a fence gate, a wooden or copper door or trapdoor
//! ([`opens_by_hand`]) — is the mirror: adventure mode permits the right-click
//! that opens it, so a body gets through in either state — and for a *closure*
//! claim such a door was never a seal anyway, so reading it as a hole is the
//! sound direction. An iron door or trapdoor is not one: it is what its collision
//! box makes it. A **fluid** is
//! neither, from the other side: spec-0038 forbids a route crediting water, and
//! nothing stands on a surface.
//!
//! Sub-8/16 is [`THIN_HEIGHT_16`], and it is not a rounding: vanilla's auto-step
//! is 0.6 blocks ([`crate::metrics::MAX_AUTO_STEP_16`] = 9/16), so a carpet, a
//! shallow snow drift, a candle or a pressure plate is stepped **over** rather
//! than onto and never constitutes a floor level of its own.
//!
//! # What one boolean cannot carry, said out loud
//!
//! A walk's `passable` answers for a body *and* for a sightline, and for the
//! class this module changed most — empty collision — the two agree: glow lichen
//! neither collides nor occludes. They part for partial-height blocks, where a
//! slab stops a body and not an eye. This module answers the **body** question;
//! a caller asking about a sightline gets the full-cube reading, which refuses
//! claims it should sometimes grant. That is the refusing direction, and it is
//! recorded here rather than hidden (spec-0056 §3.3). Splitting the two needs a
//! second per-cell answer with its own conservative direction per claim sign, and
//! that surface is not proposed.
//!
//! # The direction of every error here is stated per entry
//!
//! Anything no rule here names is read from the pinned jar's own collision
//! boxes ([`measured_collision`], `crates/dsl/data/collision-tops-1.21.11.tsv`):
//! a block with an empty box is passed (a coral fan, hanging moss), save the
//! few a walk is never routed through ([`is_empty_and_shut`]); a box that tops
//! out at 8..15 sixteenths is a
//! [`Collision::PartialFloor`] at that height — an upward dripstone tip at 11, a
//! chest at 14 — and so is one that tops out under 8 ([`measured_thin_floor_16`]),
//! its top rounded up to a whole sixteenth (a lily pad's 1.5 is 2): still a
//! cell no body passes, as the full cube it was read as, but a floor at the
//! game's height rather than a block higher, which admitted a landing the game
//! refuses. A trapdoor and a block that hurts keep their classes. Everything else is a
//! [`Collision::FullCube`], which
//! **over-blocks**: it can only make a walk refuse a step vanilla admits, never
//! admit one vanilla refuses. So a box this module does not route through is
//! left a wall on purpose rather than guessed at, and the places that happens
//! say so ([`is_no_collision_fixture`]).

/// A full block's collision height in sixteenths — the unit [`collision_top_16`]
/// reports in. Vanilla builds every partial collision box out of sixteenths, so
/// integer sixteenths represent every case exactly (no float ordering, ADR-0006).
pub const FULL_HEIGHT_16: u8 = 16;

/// Below this collision height a block is **stepped over, not onto**: the walker's
/// feet stay on whatever supports it. 8/16 = half a block, the slab step. Anything
/// thinner (carpet 1/16, a candle 6/16, a 1–4-layer snow drift ≤ 6/16) is under the
/// vanilla 0.6-block auto-step, so modelling it as a floor *level* of its own would
/// be noise; modelling it as a full cube is a lie.
pub const THIN_HEIGHT_16: u8 = 8;

/// The bare block id of a (possibly blockstate-carrying) block name: strips a
/// trailing `[state]` / `{nbt}` suffix, keeping the namespace
/// (`minecraft:oak_slab[type=top]` → `minecraft:oak_slab`).
///
/// Every classifier below matches on this, and the state-sensitive ones read the
/// property they need with [`state_value`]. Waterlogging, slab halves and
/// snow-layer counts are block *state*, and a model that throws the state away
/// cannot tell a half-step from a full cube.
pub fn base_id(name: &str) -> &str {
    match name.find(['[', '{']) {
        Some(i) => &name[..i],
        None => name,
    }
}

/// The value of blockstate property `key` in an `id[k=v,…]` block name, or
/// `None` when the name carries no state or lacks that property.
pub fn state_value<'a>(name: &'a str, key: &str) -> Option<&'a str> {
    let open = name.find('[')?;
    let close = name[open..].find(']')? + open;
    name[open + 1..close].split(',').find_map(|kv| {
        let (k, v) = kv.split_once('=')?;
        (k.trim() == key).then_some(v.trim())
    })
}

/// The namespace-free bare id (`minecraft:oak_slab[type=top]` → `oak_slab`).
///
/// Public because the namespace is optional everywhere a human writes a block:
/// a prefab palette always carries `minecraft:`, an author's `fill-region` block
/// is a hand-written string, and both are legal. Every classifier here goes
/// through this so the two spellings cannot get different answers.
pub fn bare_id(name: &str) -> &str {
    let id = base_id(name);
    id.strip_prefix("minecraft:").unwrap_or(id)
}

/// The air block variants that count as "no block" — passable, transparent, and
/// never a floor.
///
/// Namespace-insensitive, unlike the predicate this replaced: a bare `air` in a
/// hand-written `fill-region` is the same block as `minecraft:air`, and a
/// namespace-sensitive reading classified it by the full-cube default, i.e. as
/// floor a route proof would walk on.
pub fn is_air(name: &str) -> bool {
    matches!(bare_id(name), "air" | "cave_air" | "void_air")
}

/// **The blocks whose use vanilla reports** (spec-0093 §6.5): the lever, every
/// button and the bell of the pinned registry. A right-click on one is the
/// block's own default interaction — the lever's `powered` toggles, the
/// button's pulses, the bell rings — and the pinned game's
/// `minecraft:default_block_use` advancement criterion fires for the player who
/// did it, at the block's cell [cited — the pinned registries dump,
/// `tools/spike-area-effect-arrow/registries-1.21.11.json`, lists the criterion;
/// the *Lever*, *Button* and *Bell* wiki pages: use flips, presses, rings]. A
/// pressure plate is stepped on, not used, and belongs to the step machinery; a
/// lamp, a sign, a lectern's shelf are objects vanilla reports no use of, so an
/// act on one keeps its hit area fitted over the visible block.
///
/// Read by suffix rather than listed where the registry has a family, so a pin
/// that adds a button adds it here: `#buttons` is every id ending in `_button`.
pub fn is_hand_pressed(name: &str) -> bool {
    let id = bare_id(name);
    id == "lever" || id == "bell" || id.ends_with("_button")
}

/// Whether a cell's block is a **free fluid** — water or lava occupying the whole
/// cell with no host block. **The one answer to "is this block id a fluid"** in
/// this workspace.
///
/// What it covers, and why each case is the way it is:
/// - **Block state is irrelevant.** A flowing `minecraft:water[level=3]` answers
///   the same as a source. Both leave a body swimming rather than standing, which
///   is the only question a collision model asks; the *reach* of a flow is a
///   world question, not this predicate's.
/// - **So is the namespace**, and that is not cosmetic: a bare `water` passes DSL
///   block validation and is emitted verbatim, and a namespace-sensitive
///   comparison would read it as an ordinary solid and prove a floor made of it.
/// - **`minecraft:lava` counts.** Nothing stands on lava either, and a model that
///   answered only for water would prove a lava surface walkable.
/// - **A waterlogged block does NOT count.** `oak_stairs[waterlogged=true]` is a
///   cell occupied by its *host* block — solid, standable, and simultaneously a
///   flood source for its neighbours. Folding it in here would delete a floor the
///   game plainly has.
pub fn is_fluid(name: &str) -> bool {
    matches!(bare_id(name), "water" | "lava")
}

/// Whether a block **fills its own cell with water by nature** — a plant or a
/// column whose block has no `waterlogged` property to set because its cell is
/// unconditionally a water source.
///
/// This is not [`is_fluid`]'s question and it is not the waterlogging one
/// either, which is why it is a third predicate rather than an arm of one of
/// them. [`is_fluid`] asks whether the cell holds a *free* fluid with no host
/// block; waterlogging is a block *state* an author sets on an ordinary solid.
/// These ids are neither: each has a host block, the host has an empty collision
/// shape, and vanilla gives the cell a water source regardless of state
/// (`SeagrassBlock`, `TallSeagrassBlock`, `KelpBlock`, `KelpPlantBlock` and
/// `BubbleColumnBlock` all answer `Fluids.WATER` from `getFluidState`, Minecraft
/// Java 1.21.11). A body put into one of these cells is in water: it swims, and
/// it stands on nothing.
///
/// # The measurement that made this a predicate rather than a footnote
///
/// The shipped island and cave tilesets both scatter seagrass across the top
/// water block of a shore — `cave-generator` says so in its own words, *seagrass
/// is a water-filled block in vanilla, so it stands IN the sea's own cell rather
/// than above it* — and the collision table disagreed with the generator that
/// wrote the bytes. Three cells in the whole content library, and they were
/// enough to make two pieces' walk planes measure one course below their floors,
/// which put a pool's members into disagreement and refused it at build after
/// the seating command had called it seatable. A tuft of grass standing in the
/// sea is not a floor, and until this predicate existed nothing said so.
///
/// **Excluded, and not because they are dry.** `sea_pickle` and the coral fans
/// carry a `waterlogged` property, so their cell's fluid is a state an author
/// wrote and reads correctly through it; folding them in here would call a dry
/// coral fan on a museum shelf a body of water. Anything whose fluid state was
/// not read out of the pin is left in the collision default, which over-blocks
/// (module header) rather than admitting a step the game refuses.
///
/// Takes a full block name (state suffix allowed), like every predicate here.
pub fn is_submerged_by_nature(name: &str) -> bool {
    matches!(
        bare_id(name),
        "seagrass" | "tall_seagrass" | "kelp" | "kelp_plant" | "bubble_column"
    )
}

/// Whether a block is a **1.5-block-tall barrier**: fences (`*_fence`, incl.
/// `nether_brick_fence`) and walls (`*_wall`). Vanilla gives these a collision box
/// 1.5 blocks tall on a 1-block cell, which breaks the full-cube assumption in
/// BOTH directions:
///
/// - **Not standable on top by a walking player**: a normal jump rises ~1.25
///   blocks ([`crate::metrics::MAX_JUMP_RISE_16`]), so a 1.5-tall top face is
///   unreachable by walking or jumping — a "legal +1 step onto a fence top" is a
///   proof of a route no player and no bot can walk.
/// - **Not passable through**: the barrier fills its cell for a walker, and its
///   top half also blocks the cell above.
///
/// Fence **gates** are excluded — they are the openable case, see
/// [`is_fence_gate`].
pub fn is_tall_barrier(name: &str) -> bool {
    let id = bare_id(name);
    id.ends_with("_fence") || id.ends_with("_wall")
}

/// Whether a block is a fence gate (`*_fence_gate` — every vanilla fence gate is
/// a wooden, right-click-openable one).
///
/// Closed, it is a 1.5-tall barrier like a fence but **passable-with-use**:
/// opening it is a right-click USE interaction vanilla permits in adventure mode,
/// the same action a human player performs. So a body gets through, and a caller
/// that needs to know whether a *non-player* walker does asks this predicate by
/// name rather than reading it out of the passability answer.
pub fn is_fence_gate(name: &str) -> bool {
    bare_id(name).ends_with("_fence_gate")
}

/// The set types a hand does not open: a door or trapdoor of one of these
/// materials moves only by redstone. `BlockSetType.IRON` is constructed with
/// `canOpenByHand = false` in the pinned jar, and `GOLD`, the other, names no
/// door (`docs/reference/doors-by-hand.md`, the read site and the reading).
/// A fence gate consults no set type: every one opens by hand.
const HELD_SET_TYPES: &[&str] = &["iron"];

/// **The doors a hand opens**, derived from the pinned block-state registry
/// (spec-0123 §3.1): every `*_door`, `*_trapdoor` and `*_fence_gate` id the
/// registry names, split by its set type into the ones an adventure-mode body
/// opens with an empty hand and the ones it does not. Never written by hand —
/// the registry is the list, [`HELD_SET_TYPES`] the one fact read from the jar.
#[derive(Debug)]
pub struct DoorsByHand {
    /// Bare ids a hand opens, sorted.
    pub passable: Vec<String>,
    /// Bare ids a hand does not open (`iron_door`, `iron_trapdoor`), sorted.
    pub held: Vec<String>,
}

impl DoorsByHand {
    /// The binding line every build prints:
    /// `doors by hand: N block(s) passable, M held`.
    pub fn line(&self) -> String {
        format!(
            "doors by hand: {} block(s) passable, {} held",
            self.passable.len(),
            self.held.len()
        )
    }
}

/// The door family a bare id belongs to, and its material: `oak_door` is
/// `Some(("oak", "door"))`; anything else `None`.
fn door_family(id: &str) -> Option<(&str, &str)> {
    for kind in ["fence_gate", "trapdoor", "door"] {
        if let Some(material) = id.strip_suffix(kind).and_then(|m| m.strip_suffix('_')) {
            return Some((material, kind));
        }
    }
    None
}

/// [`DoorsByHand`] over the pinned registry, computed once.
pub fn doors_by_hand() -> &'static DoorsByHand {
    static DOORS: std::sync::OnceLock<DoorsByHand> = std::sync::OnceLock::new();
    DOORS.get_or_init(|| {
        let mut passable = Vec::new();
        let mut held = Vec::new();
        for id in crate::blocks::BlockRegistry::v1_21_11().ids() {
            let bare = bare_id(id);
            let Some((material, kind)) = door_family(bare) else {
                continue;
            };
            if kind != "fence_gate" && HELD_SET_TYPES.contains(&material) {
                held.push(bare.to_string());
            } else {
                passable.push(bare.to_string());
            }
        }
        passable.sort();
        held.sort();
        DoorsByHand { passable, held }
    })
}

/// **Does a player open this block by hand, in adventure mode?** — the one
/// predicate the walk, every route proof and the bar rule read (spec-0123
/// §3.1): a door, trapdoor or fence gate in [`doors_by_hand`]'s passable set,
/// in any state. An iron door or iron trapdoor is not; a body passes it only
/// where it stands open. A player who opens one can leave it open, so a proof
/// about where a mob can walk once the party has been through asks this too
/// (`DW0923`).
pub fn opens_by_hand(name: &str) -> bool {
    let bare = bare_id(name);
    door_family(bare).is_some()
        && doors_by_hand()
            .passable
            .binary_search_by(|p| p.as_str().cmp(bare))
            .is_ok()
}

/// **Whether the leaf `name` holds stands open**, for a block a hand opens
/// ([`opens_by_hand`]): its `open` property, `false` where the state states
/// none (the property's default). `None` for any other block.
pub fn hand_leaf_open(name: &str) -> Option<bool> {
    opens_by_hand(name).then(|| state_value(name, "open") == Some("true"))
}

/// **`name` with its `open` property set to `open`**, every other property as
/// written. What a hand's use leaves of a leaf: a use sets `open` alone, but
/// for a fence gate opened towards the player, whose turned `facing` keeps the
/// outline it had.
pub fn with_open(name: &str, open: bool) -> String {
    let (id, props) = name
        .split_once('[')
        .map_or((name, ""), |(id, p)| (id, p.trim_end_matches(']')));
    let mut kept: Vec<String> = props
        .split(',')
        .map(str::trim)
        .filter(|kv| !kv.is_empty() && kv.split_once('=').is_none_or(|(k, _)| k.trim() != "open"))
        .map(str::to_string)
        .collect();
    kept.push(format!("open={open}"));
    kept.sort();
    format!("{id}[{}]", kept.join(","))
}

/// **A leaf: a door's or a trapdoor's collision shape, per state**
/// (`docs/reference/doors-by-hand.md`, *A leaf's shape*): measured from the
/// pinned jar, where every door id takes the same box for the same `facing`,
/// `hinge` and `open`, and every trapdoor id the same box for the same
/// `facing`, `half` and `open`. Both are one shape class: a plate
/// [`LEAF_THICKNESS_16`] thick standing in one cell.
///
/// - **Open**: a full-height panel against ONE side of the cell
///   ([`Leaf::panel`]) — for a trapdoor the side opposite `facing`, for a door
///   the side its hinge turns it to.
/// - **Shut** ([`Shut`]): a trapdoor's full-width plate at the top or the
///   bottom of the cell; a door's full-height panel against the side opposite
///   `facing`.
///
/// What the shape does to a body is [`Leaf::stops_crossing`], the one rule
/// the nav model asks of every horizontal movement past a door or a trapdoor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct Leaf {
    /// The bare id of the block whose leaf this is.
    pub block: &'static str,
    /// The face of its own cell the open leaf stands against.
    pub panel: Face,
    /// Where the shut leaf stands.
    pub shut: Shut,
    /// Whether the block stands open.
    pub open: bool,
    /// Whether a hand toggles it ([`opens_by_hand`]): a body may set it to
    /// either state before it moves.
    pub by_hand: bool,
}

/// Where a [`Leaf`] stands when it is shut.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum Shut {
    /// A trapdoor's plate across the whole cell, at the top of it (`half=top`)
    /// or at the bottom.
    Plate {
        /// Whether the plate is the top one.
        top: bool,
    },
    /// A door's full-height panel against this face of its cell.
    Panel(Face),
}

/// A leaf's thickness, open or shut, in sixteenths (measured: every door and
/// trapdoor box is 3/16 across its thin axis).
pub const LEAF_THICKNESS_16: i64 = 3;

/// [`Leaf`] for a door or trapdoor block state, or `None` for any other block.
/// A property the name leaves out is read at the block's pinned default.
///
/// Read from the pinned jar's own tables, never from a rule written here: each
/// panel's face is where that state's collision footprint lies
/// (`collision-footprints-1.21.11.tsv`), and a trapdoor's plate height and a
/// door's full height are the state's vertical extent
/// (`collision-tops-1.21.11.tsv`). A block whose tables say anything else
/// answers `None`, and the nav model then reads it by its collision class
/// alone.
pub fn leaf(name: &str) -> Option<Leaf> {
    let bare = bare_id(name);
    let (_, kind) = door_family(bare)?;
    let block = door_family_id(bare)?;
    let id = namespaced_id(name);
    let defaults = crate::blocks::BlockRegistry::v1_21_11().default_state(&id);
    let prop = |k: &str| {
        state_value(name, k)
            .map(str::to_string)
            .or_else(|| defaults.and_then(|d| d.get(k)).cloned())
    };
    let facing = prop("facing")?;
    let (axis, value) = match kind {
        "trapdoor" => ("half", prop("half")?),
        "door" => ("hinge", prop("hinge")?),
        _ => return None,
    };
    let state = |open: bool| format!("{id}[facing={facing},{axis}={value},open={open}]");
    let panel = edge_band(&server_footprint(&state(true)))?;
    let full = i64::from(FULL_HEIGHT_16);
    let span = |open: bool| -> Option<(i64, i64)> {
        let (lo, hi) = measured_collision(&state(open))?.span?;
        Some((i64::from(lo.whole()?), i64::from(hi.whole()?)))
    };
    let shut = if kind == "trapdoor" {
        match span(false)? {
            (a, b) if b == full && a == full - LEAF_THICKNESS_16 => Shut::Plate { top: true },
            (0, LEAF_THICKNESS_16) => Shut::Plate { top: false },
            _ => return None,
        }
    } else {
        if span(false)? != (0, full) || span(true)? != (0, full) {
            return None;
        }
        Shut::Panel(edge_band(&server_footprint(&state(false)))?)
    };
    Some(Leaf {
        block,
        panel,
        shut,
        open: prop("open").as_deref() == Some("true"),
        by_hand: opens_by_hand(name),
    })
}

/// The registry's own `&'static` spelling of a door-family bare id.
fn door_family_id(bare: &str) -> Option<&'static str> {
    let d = doors_by_hand();
    d.passable
        .iter()
        .chain(d.held.iter())
        .find(|p| p.as_str() == bare)
        .map(String::as_str)
}

/// The horizontal face a footprint stands against when it is exactly a band
/// [`LEAF_THICKNESS_16`] deep along one whole side of the cell, or `None`.
fn edge_band(fp: &Footprint16) -> Option<Face> {
    let t = LEAF_THICKNESS_16 as usize;
    let band = |covered: &dyn Fn(usize, usize) -> bool| {
        (0..16).all(|z| (0..16).all(|x| (fp[z] >> x & 1 == 1) == covered(x, z)))
    };
    Face::HORIZONTAL.into_iter().find(|f| match f {
        Face::North => band(&|_, z| z < t),
        Face::South => band(&|_, z| z >= 16 - t),
        Face::West => band(&|x, _| x < t),
        Face::East => band(&|x, _| x >= 16 - t),
        _ => false,
    })
}

impl Leaf {
    /// **This leaf as one number**, distinct for every distinct leaf: its
    /// block's place in [`doors_by_hand`]'s lists (passable, then held), where
    /// it stands shut, its panel's face, and whether it stands open and opens
    /// by hand, each in bits of its own. What the reach graph's node bank
    /// records of a cell that holds one.
    pub fn ordinal(self) -> u16 {
        let d = doors_by_hand();
        let block = d
            .passable
            .iter()
            .chain(d.held.iter())
            .position(|p| p.as_str() == self.block)
            .expect("a leaf's block is a door-family block");
        let block = u16::try_from(block)
            .ok()
            .filter(|b| *b < 1 << 8)
            .expect("the door family fits eight bits");
        let shut = match self.shut {
            Shut::Plate { top: false } => 0,
            Shut::Plate { top: true } => 1,
            Shut::Panel(f) => 2 + f as u16,
        };
        block << 8
            | shut << 5
            | (self.panel as u16) << 2
            | u16::from(self.open) << 1
            | u16::from(self.by_hand)
    }

    /// Whether this is a door's leaf (its shut leaf a panel), not a trapdoor's.
    pub fn is_door(self) -> bool {
        matches!(self.shut, Shut::Panel(_))
    }

    /// The vertical band a trapdoor's shut plate fills, in sixteenths above
    /// its cell floor; `None` for a door.
    pub fn plate_16(self) -> Option<(i64, i64)> {
        let full = i64::from(FULL_HEIGHT_16);
        match self.shut {
            Shut::Plate { top: true } => Some((full - LEAF_THICKNESS_16, full)),
            Shut::Plate { top: false } => Some((0, LEAF_THICKNESS_16)),
            Shut::Panel(_) => None,
        }
    }

    /// **Does this leaf stop a body crossing `face` of its own cell?** The
    /// body sweeps the vertical band `lo_80..hi_80`, measured from this cell's
    /// floor in eightieths of a block (the unit a body's 1.8 is whole in),
    /// centred in the column on each side, as every body in the nav model is.
    ///
    /// A panel spans the whole cell on its face; a body centred in its column
    /// clears a panel on any other face (its box spans 0.2..0.8 of the cell, a
    /// side panel starts at 0.8125) unless it is `wide` — wider than 10/16 —
    /// and then it meets a panel on any face of the cell. A trapdoor's shut
    /// plate spans every face at its own height; a shut bottom plate is
    /// stepped over (3/16 is under the auto-step), so it stops nothing. Where
    /// the mover may use it (`may_use`) a leaf a hand opens stops the crossing
    /// only when BOTH states do — the body sets it before it moves; otherwise
    /// it is judged in the state it stands in. A door's two panels stand on
    /// two different faces, so a narrow body that may use a door is never
    /// stopped by it.
    pub fn stops_crossing(
        self,
        face: Face,
        lo_80: i64,
        hi_80: i64,
        may_use: bool,
        wide: bool,
    ) -> bool {
        let meets = |a: i64, b: i64| lo_80 < b * 5 && hi_80 > a * 5;
        let full = meets(0, i64::from(FULL_HEIGHT_16));
        let open_stops = (wide || face == self.panel) && full;
        let shut_stops = match self.shut {
            Shut::Plate { .. } => {
                matches!(self.shut, Shut::Plate { top: true })
                    && self.plate_16().is_some_and(|(a, b)| meets(a, b))
            }
            Shut::Panel(f) => (wide || face == f) && full,
        };
        if may_use && self.by_hand {
            open_stops && shut_stops
        } else if self.open {
            open_stops
        } else {
            shut_stops
        }
    }

    /// **The other ways this block can be set down**, standing as open as it
    /// stands now: every `facing` with every `hinge` (a door) or `half` (a
    /// trapdoor), each read back from the jar's tables by [`leaf`], with the
    /// properties that name it (`facing=north,hinge=left`). What a refusal
    /// offers as the remedy: the caller keeps the ones that clear the faces a
    /// way crosses.
    pub fn turnings(self) -> Vec<(String, Leaf)> {
        let axis = if self.is_door() {
            ("hinge", ["left", "right"])
        } else {
            ("half", ["top", "bottom"])
        };
        let mut out = Vec::new();
        for facing in Face::HORIZONTAL {
            for value in axis.1 {
                let props = format!("facing={},{}={value}", facing.name(), axis.0);
                let name = format!("minecraft:{}[{props},open={}]", self.block, self.open);
                if let Some(l) = leaf(&name) {
                    out.push((props, l));
                }
            }
        }
        out
    }
}

/// Thin, walkable trap-trigger blocks (spec-0011) a player steps *onto* rather
/// than being blocked by: pressure plates and tripwire.
///
/// Named separately from the rest of the empty-collision class because a caller
/// needs the *trap* fact as well as the collision fact — nav must route a player
/// ONTO a critical-path trap trigger (the hazard `DW0342` reasons about) instead
/// of routing around a "solid" plate and calling every trap avoidable. Their
/// collision shape is empty, so [`collision_top_16`] answers 0 for them too and
/// the two facts cannot disagree.
pub fn is_passable_trap_trigger(name: &str) -> bool {
    let id = bare_id(name);
    id.ends_with("_pressure_plate") || matches!(id, "tripwire" | "tripwire_hook")
}

/// Vanilla's **no-collision vegetation class**: blocks whose collision shape is
/// EMPTY — a walker passes straight through and stands on whatever is below
/// (they are visual/light-model content only).
///
/// Modelling one as a full cube is wrong in both directions. A `short_grass` tuft
/// on a valley terrace splits a deliberate 2-block riser into two climbable
/// 1-block steps, so `DW0854` refuses a landform vanilla cannot climb
/// (rejects-valid); and, worse, any walkability proof that stands a body ON a
/// tuft or flower cell is unsound (accepts-invalid).
///
/// The list is a class callers name; whether a block it does not hold is passed
/// is the measured table's answer ([`collision_top_16`]).
/// Sources: Minecraft Java 1.21.11 block shapes — every id here has an empty
/// collision shape. Deliberately excluded because they DO collide (or attach in
/// ways this model does not represent): `azalea`/`flowering_azalea`,
/// `big_dripleaf`, `bamboo`, `cactus`, `chorus_*`, `pointed_dripstone`,
/// `scaffolding`, `sea_pickle`, `cocoa`, lily `pad` (a platform), all leaves, and
/// anything not certainly collision-free — the conservative full-cube default
/// keeps those sound.
///
/// **Five members of this list never reach [`Collision::Thin`]**, and the reason
/// is not their collision box: `seagrass`, `tall_seagrass`, `kelp`, `kelp_plant`
/// and `bubble_column` bring a water source with them, so
/// [`collision_class`] answers [`Collision::Fluid`] for them one arm earlier
/// ([`is_submerged_by_nature`]). They stay in this list because the statement it
/// makes about them — an empty collision shape — is true and is what a caller
/// asking about collision alone should get.
///
/// Takes a **bare** id ([`bare_id`]), not a full block name.
pub fn is_no_collision_plant(id: &str) -> bool {
    id.ends_with("_sapling")
        || matches!(
            id,
            // grasses + ground cover
            "short_grass"
                | "tall_grass"
                | "fern"
                | "large_fern"
                | "dead_bush"
                | "bush"
                | "firefly_bush"
                | "short_dry_grass"
                | "tall_dry_grass"
                | "seagrass"
                | "tall_seagrass"
                | "pink_petals"
                | "wildflowers"
                | "leaf_litter"
                | "hanging_roots"
                | "mangrove_propagule"
                // small + tall flowers
                | "dandelion"
                | "poppy"
                | "blue_orchid"
                | "allium"
                | "azure_bluet"
                | "red_tulip"
                | "orange_tulip"
                | "white_tulip"
                | "pink_tulip"
                | "oxeye_daisy"
                | "cornflower"
                | "lily_of_the_valley"
                | "wither_rose"
                | "torchflower"
                | "sunflower"
                | "lilac"
                | "rose_bush"
                | "peony"
                | "pitcher_plant"
                // mushrooms + nether flora
                | "brown_mushroom"
                | "red_mushroom"
                | "crimson_fungus"
                | "warped_fungus"
                | "crimson_roots"
                | "warped_roots"
                | "nether_sprouts"
                | "nether_wart"
                // crops
                | "wheat"
                | "carrots"
                | "potatoes"
                | "beetroots"
                | "melon_stem"
                | "pumpkin_stem"
                | "attached_melon_stem"
                | "attached_pumpkin_stem"
                | "torchflower_crop"
                | "sweet_berry_bush"
                | "sugar_cane"
                | "bamboo_sapling"
                // climbing / hanging plants
                | "vine"
                | "glow_lichen"
                // glow lichen's sculk twin: every one of its 128 states has an
                // empty collision shape in the pinned jar's table
                | "sculk_vein"
                | "spore_blossom"
                | "small_dripleaf"
                | "kelp"
                | "kelp_plant"
                | "cave_vines"
                | "cave_vines_plant"
                | "twisting_vines"
                | "twisting_vines_plant"
                | "weeping_vines"
                | "weeping_vines_plant"
        )
}

/// Vanilla's **no-collision fixture class**: the things a builder hangs on a wall
/// or lays on a floor, whose collision shape is EMPTY.
///
/// This is the class the owner's report named — *a torch counting as a solid
/// block is obviously an engine bug*. A wall torch occupies the air cell beside
/// the wall it is fixed to; a body walks through that cell in the game, and a
/// model that calls it a full cube severs a corridor for every proof downstream.
/// The same is true of a sign, a banner, a lever, a button, a rail and a
/// pressure plate.
///
/// Sources: Minecraft Java 1.21.11 block shapes — every id here is declared
/// `noCollission()`.
///
/// **Deliberately excluded, and the reason is not that they collide.** `fire`,
/// `soul_fire`, `cobweb`, `nether_portal` and `end_portal` have empty collision
/// boxes too, and are left in the full-cube default on purpose: a body passing
/// through one is not a body that may be *routed* through one, and this module's
/// answer is consumed by proofs that would credit the step. Reading them as walls
/// over-blocks, which is the direction this module's errors are allowed to run.
///
/// Chains and end rods are also excluded, because their shapes were not read
/// out of the pin; the full-cube default keeps them sound. A lantern is a
/// partial floor ([`collision_top_16`]) and a ladder is climbable
/// ([`climbable`]), answered there rather than here.
///
/// Takes a **bare** id ([`bare_id`]), not a full block name.
pub fn is_no_collision_fixture(id: &str) -> bool {
    id.ends_with("_torch")
        || id.ends_with("_sign")
        || id.ends_with("_banner")
        || id.ends_with("_button")
        || id.ends_with("_rail")
        || matches!(
            id,
            "torch"
                | "lever"
                | "rail"
                | "redstone_wire"
                // A cell a data pack lights or leaves undecided: neither is a
                // block a body meets.
                | "light"
                | "structure_void"
        )
}

/// The height of a block's **collision box top face**, in sixteenths of a block
/// (0 = no collision at all, 16 = a full cube). Anything not listed is the
/// pinned jar's measured floor height where its box is one
/// ([`measured_collision`]: from the cell floor to 8..15), else a full cube —
/// the conservative default.
///
/// Modelling a slab or a snow layer as a full 1×1×1 cube misplaces the surface a
/// walker stands on by up to a whole block, which makes the step rule prove
/// step-ups vanilla refuses (from a bottom slab up onto a full block is a
/// **1.5-block** rise, above the ~1.25-block jump apex) and refuse step-ups
/// vanilla allows (onto a bottom slab is a 0.5-block auto-step needing no jump
/// headroom at all).
///
/// Sources (Minecraft Java 1.21.11 block shapes):
/// - **Slabs**: `type=bottom` occupies the lower half → 8; `type=top` and
///   `type=double` reach the cell top → 16. `type` **defaults to `bottom`**, so a
///   bare `minecraft:oak_slab` is a half-step.
/// - **Snow layers** (`minecraft:snow`): collision height is `(layers - 1) * 2`
///   sixteenths (`SnowLayerBlock` indexes its shape table at `layers - 1`), so
///   `layers=1` has **no** collision box (you walk through it) and `layers=8` is
///   14/16. The *outline* shape is `layers * 2`, which is what the block looks
///   like — the collision box is what a walker stands on. `layers` defaults to 1.
/// - **Carpets**: 1/16 (`pale_moss_carpet` only when `bottom=true`; its default
///   wall-vine form has no collision box at all).
/// - **Candles**: 6/16 for every count (`CandleBlock`'s four shapes are all
///   `…,0,…→…,6,…`), so a candle on a floor is stepped over, never onto.
/// - **Flower pots** (`flower_pot`, `potted_*`): 6/16.
/// - **`dirt_path` / `farmland`**: 15/16 (the one-pixel dip you step down into).
/// - **Empty**: [`is_no_collision_plant`] and [`is_no_collision_fixture`] → 0.
pub fn collision_top_16(name: &str) -> u8 {
    if let Some(top) = explicit_top_16(name) {
        return top;
    }
    // Every block no rule above names: the pinned jar's own collision box. An
    // empty one is 0 (a coral fan, hanging moss), save the few a walk is never
    // routed through ([`is_empty_and_shut`]). One that tops out at a floor
    // height is that floor (an upward dripstone tip at 11, a chest at 14, a
    // chain lying across at 9.5, read 10) — or under the thin line
    // ([`measured_thin_floor_16`]: a lily pad at 1.5, a repeater at 2). A block
    // the table does not hold stays the full-cube default, which over-blocks.
    if measured_collision(name).is_some_and(|m| m.span.is_none()) && !is_empty_and_shut(name) {
        return 0;
    }
    measured_partial_floor_16(name)
        .or_else(|| measured_thin_floor_16(name))
        .unwrap_or(FULL_HEIGHT_16)
}

/// **The blocks whose collision box is empty and which no walk is routed
/// through**: fire and a portal do something to the body that crosses them, a
/// cobweb and powder snow hold it, a moving piston is a block on its way
/// elsewhere, and a wall state with no post and no arm is one the game
/// re-derives from its neighbours. Reading them shut over-blocks, on purpose.
/// A fence gate standing open is not judged by its box: a hand sets it
/// ([`opens_by_hand`]), and its class answers. Every other empty box in the
/// pinned table is passed.
pub fn is_empty_and_shut(name: &str) -> bool {
    matches!(
        bare_id(name),
        "fire"
            | "soul_fire"
            | "cobweb"
            | "powder_snow"
            | "nether_portal"
            | "end_portal"
            | "end_gateway"
            | "moving_piston"
    ) || is_tall_barrier(name)
        || tips_body(name)
        || opens_by_hand(name)
}

/// The heights [`collision_top_16`]'s own rules name, ahead of the measured
/// table; `None` for a block none names.
fn explicit_top_16(name: &str) -> Option<u8> {
    let id = bare_id(name);
    if id.ends_with("_slab") {
        return Some(match state_value(name, "type") {
            Some("top") | Some("double") => FULL_HEIGHT_16,
            // `bottom` — and the default state, which omits the property.
            _ => 8,
        });
    }
    if id == "snow" {
        let layers: u8 = state_value(name, "layers")
            .and_then(|v| v.parse().ok())
            .unwrap_or(1);
        return Some(layers.clamp(1, 8).saturating_sub(1) * 2);
    }
    if id == "pale_moss_carpet" {
        // The odd one out: a floor carpet only when `bottom=true` (1/16); its
        // wall-vine form (`bottom=false`, the default) has NO collision box.
        return Some(u8::from(state_value(name, "bottom") == Some("true")));
    }
    if id.ends_with("_carpet") || id == "moss_carpet" {
        return Some(1);
    }
    if id == "candle" || id.ends_with("_candle") {
        return Some(6);
    }
    if id == "flower_pot" || id.starts_with("potted_") {
        return Some(6);
    }
    if matches!(id, "dirt_path" | "farmland") {
        return Some(15);
    }
    // A lantern's collision is two stacked boxes, the cap's top at 9/16 standing
    // and 10/16 hanging (one sixteenth lower and higher). Measured standing on
    // the pinned server: a mob on a floor lantern stood at its cell floor plus
    // 0.5625. A full cube here made the step onto one a 1.5-block rise from a
    // bottom slab, where in game it is a jump a mob takes.
    if matches!(id, "lantern" | "soul_lantern") || id.ends_with("copper_lantern") {
        return Some(if state_value(name, "hanging") == Some("true") {
            10
        } else {
            9
        });
    }
    if is_air(name)
        || is_passable_trap_trigger(name)
        || is_no_collision_plant(id)
        || is_no_collision_fixture(id)
    {
        return Some(0);
    }
    None
}

/// **A measured box under the thin line that stays a floor**: one no rule of
/// [`collision_top_16`] names, resting on its cell floor and topping out under
/// [`THIN_HEIGHT_16`] — its top in whole sixteenths rounded up (a lily pad's
/// 1.5 is 2, a repeater 2, a daylight detector 6, a turtle egg 7). It stays a
/// cell a body cannot pass ([`Collision::PartialFloor`], as the full cube it was
/// read as stood), so nothing walks or swims through it, and a body stands on
/// it at its own top: a full cube there is a floor a whole block higher than
/// the game's, and a jump proven onto a lily pad's phantom top overshoots the
/// real one into its pond. Not a trapdoor (a door a hand opens) and not a block
/// that hurts (a campfire stays the wall it was rather than a step through the
/// fire). `None` for any other block.
pub fn measured_thin_floor_16(name: &str) -> Option<u8> {
    let id = bare_id(name);
    if id.ends_with("_trapdoor") || hurts_body(name) || explicit_top_16(name).is_some() {
        return None;
    }
    measured_floor_16(name).filter(|t| *t < THIN_HEIGHT_16)
}

/// The measured top of a block whose collision box tops out under a full
/// cube, in whole sixteenths rounded up (a lily pad's 1.5 is 2), wherever the
/// box starts: a body stands on its top, whatever is open under it. `None` for
/// any other box.
fn measured_floor_16(name: &str) -> Option<u8> {
    let (_, hi) = measured_collision(name)?.span?;
    let den = i32::try_from(hi.den).ok()?.max(1);
    let top = (hi.num + den - 1).div_euclid(den);
    if !(1..i32::from(FULL_HEIGHT_16)).contains(&top) {
        return None;
    }
    u8::try_from(top).ok()
}

/// The pinned jar's collision-box extent per blockstate, in sixteenths:
/// `crates/dsl/data/collision-tops-1.21.11.tsv`, written by
/// `tools/maintenance/dump-collision-tops.py` from
/// `BlockState.getCollisionShape` inside the pinned server jar (provenance in
/// `crates/delvec/data/PROVENANCE.md`).
const COLLISION_TSV: &str = include_str!("../data/collision-tops-1.21.11.tsv");

/// A collision-box bound in sixteenths of a block above the cell floor,
/// exactly: every vanilla box is built in sixteenths, and the few that are not
/// (a chain's 6.5) are kept as the fraction the table spells rather than
/// rounded. Negative for a box that reaches into the cell below (a piston
/// head's arm, a pitcher crop's root).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sixteenths {
    /// Numerator.
    pub num: i32,
    /// Denominator (1 for a whole sixteenth).
    pub den: u32,
}

impl Sixteenths {
    /// The bound as a whole number of sixteenths, or `None` for a fraction.
    pub fn whole(self) -> Option<i32> {
        (self.den == 1).then_some(self.num)
    }

    fn parse(s: &str) -> Option<Sixteenths> {
        match s.split_once('/') {
            Some((n, d)) => Some(Sixteenths {
                num: n.parse().ok()?,
                den: d.parse().ok()?,
            }),
            None => Some(Sixteenths {
                num: s.parse().ok()?,
                den: 1,
            }),
        }
    }
}

/// One blockstate's collision box, vertically: `None` for an empty shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeasuredExtent {
    /// The bottom and top of the box above the cell floor, or `None` when the
    /// game gives the state no collision at all.
    pub span: Option<(Sixteenths, Sixteenths)>,
}

/// A per-blockstate table measured from the pinned jar, keyed by namespaced
/// block id: each row's distinguishing properties and the value they select.
/// Every measured per-blockstate table in this crate is this shape, written by
/// the one collapse in `tools/maintenance/dump-collision-tops.py` (the support
/// tables, `crate::support`, then write each block's most common value once,
/// last and bare), and read by the one lookup [`pinned_row`].
pub(crate) type PinnedRows<T> = std::collections::BTreeMap<String, Vec<(Vec<(String, String)>, T)>>;

/// Parse a measured table: `#` lines skipped, every other line
/// `block[props]<TAB>a<TAB>b<TAB>count`, the two value columns handed to `value`.
pub(crate) fn pinned_rows<T>(
    tsv: &str,
    what: &str,
    value: impl Fn(&str, &str) -> T,
) -> PinnedRows<T> {
    let mut out = PinnedRows::new();
    for line in tsv.lines().filter(|l| !l.starts_with('#')) {
        let cols: Vec<&str> = line.split('\t').collect();
        let [state, a, b, _count] = cols[..] else {
            panic!("{what} table row is not four columns: {line:?}");
        };
        let id = base_id(state).to_string();
        let props: Vec<(String, String)> = state
            .find('[')
            .map(|open| {
                state[open + 1..state.len() - 1]
                    .split(',')
                    .filter_map(|kv| kv.split_once('='))
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        out.entry(id).or_default().push((props, value(a, b)));
    }
    out
}

/// The row of a measured table this block state selects — the FIRST row of its
/// block whose properties it matches ([`state_has`]) — or `None` when the table
/// does not hold the block.
pub(crate) fn pinned_row<'r, T>(rows: &'r PinnedRows<T>, name: &str) -> Option<&'r T> {
    let id = namespaced_id(name);
    rows.get(id.as_ref())?
        .iter()
        .find(|(props, _)| state_has(name, props))
        .map(|(_, e)| e)
}

/// The namespaced block id of a block name (`oak_slab[type=top]` →
/// `minecraft:oak_slab`).
pub(crate) fn namespaced_id(name: &str) -> std::borrow::Cow<'_, str> {
    let id = base_id(name);
    if id.contains(':') {
        std::borrow::Cow::Borrowed(id)
    } else {
        std::borrow::Cow::Owned(format!("minecraft:{id}"))
    }
}

/// Whether a block state carries every one of `props`. A property the name
/// leaves out is read at the block's pinned default
/// ([`crate::blocks::BlockRegistry::default_state`]) — what the game resolves
/// it to. The one property comparison every measured-table reader makes.
pub(crate) fn state_has(name: &str, props: &[(String, String)]) -> bool {
    if props.is_empty() {
        return true;
    }
    let defaults = crate::blocks::BlockRegistry::v1_21_11().default_state(&namespaced_id(name));
    props.iter().all(|(k, v)| {
        state_value(name, k).or_else(|| defaults.and_then(|d| d.get(k)).map(String::as_str))
            == Some(v.as_str())
    })
}

fn measured_rows() -> &'static PinnedRows<MeasuredExtent> {
    static ROWS: std::sync::OnceLock<PinnedRows<MeasuredExtent>> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        pinned_rows(COLLISION_TSV, "collision", |lo, hi| MeasuredExtent {
            span: (lo != "-").then(|| {
                (
                    Sixteenths::parse(lo).expect("collision table bottom parses"),
                    Sixteenths::parse(hi).expect("collision table top parses"),
                )
            }),
        })
    })
}

/// **The pinned jar's collision box for this block state**, or `None` when the
/// table does not hold the block (a non-`minecraft:` id, or one the pin lacks).
///
/// A property the name leaves out is read at the block's pinned default
/// ([`crate::blocks::BlockRegistry::default_state`]) — what the game resolves it
/// to — so a bare `minecraft:pointed_dripstone` is the upward tip it places.
pub fn measured_collision(name: &str) -> Option<MeasuredExtent> {
    pinned_row(measured_rows(), name).copied()
}

// ---------------------------------------------------------------------------
// The outline a crosshair picks (spec-0117 §2b)
// ---------------------------------------------------------------------------

/// The pinned jar's outline-shape table: `crates/dsl/data/outline-shapes-1.21.11.tsv`,
/// every blockstate's `BlockState.getShape(EmptyBlockGetter.INSTANCE, BlockPos.ZERO)`
/// as its boxes in sixteenths (`tools/maintenance/dump-outline-shapes.py`). An
/// outline is not a collision shape: a lever and a button have no collision and
/// a real outline, and the outline is what the crosshair's pick hits.
const OUTLINE_TSV: &str = include_str!("../data/outline-shapes-1.21.11.tsv");

/// One box of a block's outline, in sixteenths of a block from the cell's
/// minimum corner, exactly as the measured table spells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutlineBox {
    /// The minimum corner `(x, y, z)`.
    pub min: [Sixteenths; 3],
    /// The maximum corner `(x, y, z)`.
    pub max: [Sixteenths; 3],
}

fn outline_rows() -> &'static PinnedRows<Vec<OutlineBox>> {
    static ROWS: std::sync::OnceLock<PinnedRows<Vec<OutlineBox>>> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        pinned_rows(OUTLINE_TSV, "outline", |boxes, _count| {
            if boxes == "-" {
                return Vec::new();
            }
            boxes
                .split(';')
                .map(|b| {
                    let v: Vec<Sixteenths> = b
                        .split(',')
                        .map(|x| Sixteenths::parse(x).expect("outline table bound parses"))
                        .collect();
                    let [x0, y0, z0, x1, y1, z1] = v[..] else {
                        panic!("outline table box is not six bounds: {b:?}");
                    };
                    OutlineBox {
                        min: [x0, y0, z0],
                        max: [x1, y1, z1],
                    }
                })
                .collect()
        })
    })
}

/// **The pinned jar's outline for this block state**: its boxes, empty for a
/// state the game gives no outline (air, a fluid, `structure_void`, `light`),
/// or `None` when the table does not hold the block (a non-`minecraft:` id, or
/// one the pin lacks). The one authority for *what is this blockstate's
/// outline*, beside [`measured_collision`].
///
/// A property the name leaves out is read at the block's pinned default, as
/// every measured table here is read ([`state_has`]); a door's two halves share
/// one outline, so its `half` never selects a row.
pub fn outline(name: &str) -> Option<&'static [OutlineBox]> {
    pinned_row(outline_rows(), name).map(Vec::as_slice)
}

/// **The outline the server can give this block state**: the boxes of every
/// row the state selects with its shape-carrying properties free — a bar's or
/// a pane's connections, a fence's or a wall's arms, which the game re-derives
/// from the neighbours whatever the template wrote — as one list (their
/// union). A click box fitted to it encloses the block whichever arms the
/// server gives it; for a block with no such property it is [`outline`].
/// Empty for a state with no outline, and for a block the table does not hold.
/// The union, where [`server_footprint`] takes the intersection: an outline
/// must be covered whatever the neighbours do, a floor only where it holds.
pub fn server_outline(name: &str) -> Vec<OutlineBox> {
    let id = namespaced_id(name);
    let reg = crate::blocks::BlockRegistry::v1_21_11();
    let derived = reg.shape_carrying(&id);
    if derived.is_empty() {
        return outline(name)
            .map(<[OutlineBox]>::to_vec)
            .unwrap_or_default();
    }
    let Some(rows) = outline_rows().get(id.as_ref()) else {
        return Vec::new();
    };
    let defaults = reg.default_state(&id);
    let mut out: Vec<OutlineBox> = Vec::new();
    for (props, boxes) in rows {
        let selected = props.iter().all(|(k, v)| {
            derived.iter().any(|d| d == k)
                || state_value(name, k)
                    .or_else(|| defaults.and_then(|d| d.get(k)).map(String::as_str))
                    == Some(v.as_str())
        });
        if selected {
            for b in boxes {
                if !out.contains(b) {
                    out.push(*b);
                }
            }
        }
    }
    out
}

/// Whether the pinned game gives this block state an outline at all — a box a
/// crosshair can land on. False for an empty outline and for a block the table
/// does not hold.
pub fn has_outline(name: &str) -> bool {
    outline(name).is_some_and(|b| !b.is_empty())
}

/// How many rows the outline table holds, and how many blockstates they stand
/// for — the table's own binding count (spec-0117 criterion 21).
pub fn outline_table_counts() -> (usize, usize) {
    let mut rows = 0;
    let mut states = 0;
    for line in OUTLINE_TSV.lines().filter(|l| !l.starts_with('#')) {
        rows += 1;
        states += line
            .rsplit('\t')
            .next()
            .and_then(|c| c.parse::<usize>().ok())
            .unwrap_or(0);
    }
    (rows, states)
}

// ---------------------------------------------------------------------------
// The faces a use takes effect on (spec-0150 §2.1)
// ---------------------------------------------------------------------------

/// The pinned jar's press-face table: `crates/dsl/data/press-faces-1.21.11.tsv`,
/// written by `tools/maintenance/dump-press-faces.py` (provenance in
/// `crates/delvec/data/PROVENANCE.md`). One row per state group of a block whose
/// use reads the face or the height a click hits it at.
const PRESS_FACES_TSV: &str = include_str!("../data/press-faces-1.21.11.tsv");

/// **Where on a block a player's use takes effect**: the faces, and the height
/// in the cell a hit must not be above. A use that lands anywhere else is
/// received and does nothing (a bell's top, a bookshelf's side).
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct PressFaces {
    /// Per face, in the protocol's order: down, up, north, south, west, east.
    pub faces: [bool; 6],
    /// The height in the cell, from its floor, a hit must not be above.
    pub below: Option<f64>,
}

impl PressFaces {
    /// Every face, at every height: a block the table does not hold.
    pub const ANY: PressFaces = PressFaces {
        faces: [true; 6],
        below: None,
    };

    /// Whether a hit on `face` (an index into the protocol's order) at
    /// `height` in the cell takes the use.
    #[must_use]
    pub fn takes(&self, face: usize, height: f64) -> bool {
        self.faces.get(face).copied().unwrap_or(false) && self.below.is_none_or(|b| height <= b)
    }
}

fn press_face_rows() -> &'static PinnedRows<PressFaces> {
    static ROWS: std::sync::OnceLock<PinnedRows<PressFaces>> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        pinned_rows(PRESS_FACES_TSV, "press-face", |faces, below| {
            let mut f = [false; 6];
            for c in faces.chars() {
                let i = "dunswe".find(c).unwrap_or_else(|| {
                    panic!("press-face table face {c:?} is none of d u n s w e")
                });
                f[i] = true;
            }
            PressFaces {
                faces: f,
                below: (below != "-")
                    .then(|| below.parse().expect("press-face table height parses")),
            }
        })
    })
}

/// **Where on this block state a player's use takes effect** — the one
/// authority (spec-0150 §2.1). A block the table does not hold takes it on
/// every face at every height ([`PressFaces::ANY`]); a property the name leaves
/// out is read at the block's pinned default, as every measured table here is.
#[must_use]
pub fn press_faces(name: &str) -> PressFaces {
    pinned_row(press_face_rows(), name)
        .copied()
        .unwrap_or(PressFaces::ANY)
}

/// The measured floor height of a block whose collision box tops out in
/// [`THIN_HEIGHT_16`]..[`FULL_HEIGHT_16`] ([`measured_floor_16`]) — a body
/// stands on it lower than on a full cube and cannot walk through it. `None`
/// for any other box.
fn measured_partial_floor_16(name: &str) -> Option<u8> {
    measured_floor_16(name).filter(|t| *t >= THIN_HEIGHT_16)
}

// ---------------------------------------------------------------------------
// What a body climbs, and what holds it there (spec-0099)
// ---------------------------------------------------------------------------

/// **The blocks a body climbs**, in pinned Minecraft Java 1.21.11: the members
/// of the block tag `#minecraft:climbable`, namespaced, in the tag's own order.
///
/// **Cited**: `data/minecraft/tags/block/climbable.json` inside the pinned server
/// jar (`versions.toml` `server_jar_sha256` `f83b8e09…1726`). Being in this tag
/// is the whole of what makes a body climb: `LivingEntity.onClimbable()` answers
/// true when the block in the body's FEET cell (`getInBlockState()` at
/// `blockPosition()`) is in it, and the one other case — an open trapdoor over a
/// ladder of the same facing (`trapdoorUsableAsLadder`) — is not modelled
/// (spec-0099 §3.4).
pub const CLIMBABLE_1_21_11: &[&str] = &[
    "minecraft:ladder",
    "minecraft:vine",
    "minecraft:scaffolding",
    "minecraft:weeping_vines",
    "minecraft:weeping_vines_plant",
    "minecraft:twisting_vines",
    "minecraft:twisting_vines_plant",
    "minecraft:cave_vines",
    "minecraft:cave_vines_plant",
];

/// One of a block's six faces, in the order the face table spells them
/// (`d u n s w e`).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum Face {
    /// `-y`.
    Down,
    /// `+y`.
    Up,
    /// `-z`.
    North,
    /// `+z`.
    South,
    /// `-x`.
    West,
    /// `+x`.
    East,
}

impl Face {
    /// The four horizontal faces, in the table's order.
    pub const HORIZONTAL: [Face; 4] = [Face::North, Face::South, Face::West, Face::East];

    /// The unit step from a cell to the neighbour across this face.
    pub fn offset(self) -> [i32; 3] {
        match self {
            Face::Down => [0, -1, 0],
            Face::Up => [0, 1, 0],
            Face::North => [0, 0, -1],
            Face::South => [0, 0, 1],
            Face::West => [-1, 0, 0],
            Face::East => [1, 0, 0],
        }
    }

    /// The face on the other side.
    pub fn opposite(self) -> Face {
        match self {
            Face::Down => Face::Up,
            Face::Up => Face::Down,
            Face::North => Face::South,
            Face::South => Face::North,
            Face::West => Face::East,
            Face::East => Face::West,
        }
    }

    /// The face's name as a blockstate property spells it (`north`, …).
    pub fn name(self) -> &'static str {
        match self {
            Face::Down => "down",
            Face::Up => "up",
            Face::North => "north",
            Face::South => "south",
            Face::West => "west",
            Face::East => "east",
        }
    }

    /// The face a blockstate value names, or `None`.
    pub fn from_name(name: &str) -> Option<Face> {
        [
            Face::Down,
            Face::Up,
            Face::North,
            Face::South,
            Face::West,
            Face::East,
        ]
        .into_iter()
        .find(|f| f.name() == name)
    }

    fn letter(self) -> char {
        self.name().chars().next().expect("a face has a name")
    }
}

/// The three plants that grow a column of themselves, a head and a body block
/// each (`GrowingPlantHeadBlock` / `GrowingPlantBodyBlock`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum GrowingVine {
    /// `weeping_vines` / `weeping_vines_plant` — grows down.
    Weeping,
    /// `twisting_vines` / `twisting_vines_plant` — grows up.
    Twisting,
    /// `cave_vines` / `cave_vines_plant` — grows down.
    Cave,
}

impl GrowingVine {
    /// The plant's two block ids, head first.
    pub fn members(self) -> [&'static str; 2] {
        match self {
            GrowingVine::Weeping => ["minecraft:weeping_vines", "minecraft:weeping_vines_plant"],
            GrowingVine::Twisting => ["minecraft:twisting_vines", "minecraft:twisting_vines_plant"],
            GrowingVine::Cave => ["minecraft:cave_vines", "minecraft:cave_vines_plant"],
        }
    }

    /// The direction the plant grows. **Cited**: the `growthDirection` each
    /// head and body block hands `GrowingPlantBlock`'s constructor in the pinned
    /// jar — `Direction.DOWN` for weeping and cave vines, `UP` for twisting.
    pub fn growth(self) -> Face {
        match self {
            GrowingVine::Twisting => Face::Up,
            GrowingVine::Weeping | GrowingVine::Cave => Face::Down,
        }
    }
}

/// **What holds a climbable where it is** — the rule each kind's
/// `canSurvive` states in the pinned jar. A climbable whose rule fails is
/// removed by the game at the next shape update it receives, so a model that
/// credits it credits a climb that is not there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum Climbable {
    /// `ladder[facing=F]`. **Cited**, `LadderBlock.canSurvive`: the block at
    /// `pos.relative(F.getOpposite())` answers `isFaceSturdy(…, F)` — the ladder
    /// hangs on the face of the block behind it. Its collision box is a
    /// 3/16-thick panel against that face (`Block.boxZ(16, 13, 16)` rotated to
    /// the facing), so a body centred in the cell is clear of it.
    Ladder {
        /// The way the ladder faces: away from the block that holds it.
        facing: Face,
    },
    /// `vine`, with the horizontal faces its state sets. **Cited**,
    /// `VineBlock.canSupportAtFace`: a face is held when the neighbour across
    /// it is a full face to `MultifaceBlock.canAttachTo` (its support shape's
    /// face, or its collision shape's), or when the vine above carries the same
    /// face. The `up` face is not counted as a hold here (spec-0099 §3.2).
    Vine {
        /// The horizontal faces the state sets, in [`Face::HORIZONTAL`] order.
        faces: [bool; 4],
    },
    /// A growing plant's head or body. **Cited**, `GrowingPlantBlock.canSurvive`:
    /// the block it grows from — `pos.relative(growth.getOpposite())` — is the
    /// same plant, or answers `isFaceSturdy(…, growth)`.
    Growing(GrowingVine),
    /// `scaffolding`: in the tag, and **not** modelled as a climb (spec-0099
    /// §3.3) — the nav model reads it as the full cube its stable shape is.
    Scaffolding,
}

/// The [`Climbable`] a block state is, or `None` when it is not in
/// [`CLIMBABLE_1_21_11`].
pub fn climbable(name: &str) -> Option<Climbable> {
    let id = base_id(name);
    let ns = if id.contains(':') {
        std::borrow::Cow::Borrowed(id)
    } else {
        std::borrow::Cow::Owned(format!("minecraft:{id}"))
    };
    if !CLIMBABLE_1_21_11.contains(&ns.as_ref()) {
        return None;
    }
    Some(match ns.as_ref() {
        "minecraft:ladder" => Climbable::Ladder {
            // `facing` defaults to north (the pinned default state).
            facing: state_value(name, "facing")
                .and_then(Face::from_name)
                .unwrap_or(Face::North),
        },
        "minecraft:vine" => Climbable::Vine {
            faces: Face::HORIZONTAL.map(|f| state_value(name, f.name()) == Some("true")),
        },
        "minecraft:scaffolding" => Climbable::Scaffolding,
        other => Climbable::Growing(
            [
                GrowingVine::Weeping,
                GrowingVine::Twisting,
                GrowingVine::Cave,
            ]
            .into_iter()
            .find(|g| g.members().contains(&other))
            .expect("every other member of the tag is a growing vine"),
        ),
    })
}

/// The pinned jar's full-face table: `crates/dsl/data/faces-1.21.11.tsv`,
/// written by `tools/maintenance/dump-faces.py` (provenance in
/// `crates/delvec/data/PROVENANCE.md`).
const FACES_TSV: &str = include_str!("../data/faces-1.21.11.tsv");

/// One state's two face answers, as six-bit masks over [`Face`] order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FullFaces {
    sturdy: u8,
    full: u8,
}

fn face_mask(letters: &str) -> u8 {
    if letters == "-" {
        return 0;
    }
    [
        Face::Down,
        Face::Up,
        Face::North,
        Face::South,
        Face::West,
        Face::East,
    ]
    .iter()
    .enumerate()
    .filter(|(_, f)| letters.contains(f.letter()))
    .fold(0, |m, (i, _)| m | (1 << i))
}

fn face_rows() -> &'static PinnedRows<FullFaces> {
    static ROWS: std::sync::OnceLock<PinnedRows<FullFaces>> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        pinned_rows(FACES_TSV, "faces", |s, f| FullFaces {
            sturdy: face_mask(s),
            full: face_mask(f),
        })
    })
}

fn face_bit(face: Face) -> u8 {
    1 << (face as u8)
}

/// **Is this face of this block state sturdy?** — the pinned jar's
/// `BlockState.isFaceSturdy(level, pos, face)` (`SupportType.FULL`), read from
/// the measured table. `false` for a block the table does not hold, which is
/// the refusing answer for every rule that asks it: nothing hangs there.
pub fn face_is_sturdy(name: &str, face: Face) -> bool {
    pinned_row(face_rows(), name).is_some_and(|r| r.sturdy & face_bit(face) != 0)
}

/// **Is this face of this block state's collision shape the whole square?** —
/// the pinned jar's `Block.isFaceFull(getCollisionShape(…), face)`, read from the
/// measured table. `false` for a block the table does not hold.
pub fn face_is_full(name: &str, face: Face) -> bool {
    pinned_row(face_rows(), name).is_some_and(|r| r.full & face_bit(face) != 0)
}

// ---------------------------------------------------------------------------
// Whether a floor holds a body standing over it (the collision footprint)
// ---------------------------------------------------------------------------

/// The pinned jar's collision-footprint table:
/// `crates/dsl/data/collision-footprints-1.21.11.tsv`, the horizontal (x, z)
/// projection of every blockstate's collision shape on a 16x16 grid of
/// sixteenths (`tools/maintenance/dump-collision-footprints.py`).
const FOOTPRINT_TSV: &str = include_str!("../data/collision-footprints-1.21.11.tsv");

/// One block state's collision **footprint**: sixteen rows, `z = 0..15`, bit `x`
/// set when the sixteenth-square `(x, z)` lies inside one of its collision boxes.
pub type Footprint16 = [u16; 16];

/// A footprint that covers the whole cell.
pub const FULL_FOOTPRINT: Footprint16 = [0xFFFF; 16];

/// **The footprint of a leaf's panel standing against `face`** of its cell:
/// [`LEAF_THICKNESS_16`] deep along that face, the whole width of it — the
/// footprint the pinned table gives an open door or trapdoor whose panel
/// stands there. Row `z`, bit `x`, as every [`Footprint16`].
#[must_use]
pub fn panel_footprint(face: Face) -> Footprint16 {
    let t = LEAF_THICKNESS_16 as usize;
    let mut fp = [0u16; 16];
    let strip: u16 = (1u16 << t) - 1;
    for (z, row) in fp.iter_mut().enumerate() {
        *row = match face {
            Face::West => strip,
            Face::East => strip << (16 - t),
            Face::North if z < t => 0xFFFF,
            Face::South if z >= 16 - t => 0xFFFF,
            _ => 0,
        };
    }
    fp
}

/// A footprint that covers nothing.
pub const EMPTY_FOOTPRINT: Footprint16 = [0; 16];

fn footprint_rows() -> &'static PinnedRows<Footprint16> {
    static ROWS: std::sync::OnceLock<PinnedRows<Footprint16>> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        pinned_rows(FOOTPRINT_TSV, "footprint", |fp, _covered| match fp {
            "full" => FULL_FOOTPRINT,
            "-" => EMPTY_FOOTPRINT,
            hex => {
                let mut rows = EMPTY_FOOTPRINT;
                for (z, row) in rows.iter_mut().enumerate() {
                    *row = u16::from_str_radix(&hex[z * 4..z * 4 + 4], 16)
                        .expect("footprint table row parses");
                }
                rows
            }
        })
    })
}

/// **The footprint the server holds for this block state** — the pinned jar's
/// collision footprint, with every property the server re-derives from the
/// neighbours taken at its least.
///
/// A pane's or a bar's connections, a fence's and a wall's arms are not the
/// author's to set: the game re-derives them from what stands beside the block
/// whenever the block or a neighbour updates, so the bytes a structure carries
/// are not what the server holds. Those properties are the block's
/// shape-carrying ones ([`crate::blocks::BlockRegistry::shape_carrying`]), and
/// the footprint read here is the **intersection** over every value they take:
/// iron bars are their 2x2-sixteenth post, whatever arms the template wrote.
/// That can only report a gap the server closes, never close one it leaves
/// open — the direction every reader of [`body_falls_through`] needs.
///
/// A block the table does not hold (a foreign namespace) is [`FULL_FOOTPRINT`],
/// the full-cube default this module takes for everything it cannot read.
pub fn server_footprint(name: &str) -> Footprint16 {
    let id = namespaced_id(name);
    let Some(rows) = footprint_rows().get(id.as_ref()) else {
        return FULL_FOOTPRINT;
    };
    let reg = crate::blocks::BlockRegistry::v1_21_11();
    let derived = reg.shape_carrying(&id);
    let defaults = reg.default_state(&id);
    let mut out = FULL_FOOTPRINT;
    let mut any = false;
    for (props, fp) in rows {
        let selected = props.iter().all(|(k, v)| {
            derived.iter().any(|d| d == k)
                || state_value(name, k)
                    .or_else(|| defaults.and_then(|d| d.get(k)).map(String::as_str))
                    == Some(v.as_str())
        });
        if selected {
            any = true;
            for (o, r) in out.iter_mut().zip(fp) {
                *o &= r;
            }
        }
    }
    if any { out } else { FULL_FOOTPRINT }
}

/// Whether this block state's server footprint covers its whole cell.
pub fn footprint_is_full(name: &str) -> bool {
    server_footprint(name) == FULL_FOOTPRINT
}

/// The side of the smallest square of whole sixteenths a standing body's
/// footprint fits through: [`crate::metrics::PLAYER_WIDTH`] (0.6 = 9.6/16)
/// rounded up, because every gap the footprint grid reports is a whole number
/// of sixteenths and a gap of 9 is narrower than the body while a gap of 10 is
/// not.
pub fn body_side_16() -> usize {
    (crate::metrics::PLAYER_WIDTH * 16.0).ceil() as usize
}

/// **Does a body over the centre cell of this course fall through it?** —
/// the question a floor answers, asked of the blocks' collision footprints
/// rather than of whether the cells hold a block.
///
/// `layer[dz][dx]` is the footprint of the cell at `(dx − 1, dz − 1)` from the
/// centre, all in one horizontal course, and `under` the same for the course
/// below it; a cell a body passes through (air, a torch, a fence-gate opening)
/// is [`EMPTY_FOOTPRINT`]. The answer is `true` when a square of
/// [`body_side_16`] sixteenths, placed anywhere on the grid with its centre
/// over the centre cell, meets no covered sixteenth in either course: a body
/// there drops between the boxes and on down. A square that clears the course
/// and lands on the course below beside the hole is a body standing on that
/// floor, which is no fall through anything — the grating over a ladder's
/// hole, whose post every body over the one-cell hole meets. That is how iron bars or a pane laid
/// flat through a floor fail to hold a body: each cell is a post, and a 2x2 of
/// them leaves a gap of 14 sixteenths between the posts, wider than a body.
/// One cell of bars set in solid ground holds, because every placement of the
/// body over it meets the post or the ground around it.
pub fn body_falls_through(layer: &[[Footprint16; 3]; 3], under: &[[Footprint16; 3]; 3]) -> bool {
    let side = body_side_16();
    let covered = |x: usize, z: usize| {
        let bit = 1 << (x % 16);
        layer[z / 16][x / 16][z % 16] & bit != 0 || under[z / 16][x / 16][z % 16] & bit != 0
    };
    // A centre in 16..32 on both axes puts the square's low corner at centre − side/2.
    let half = side / 2;
    for z0 in (16 - half)..(32 - half) {
        for x0 in (16 - half)..(32 - half) {
            if (z0..z0 + side).all(|z| (x0..x0 + side).all(|x| !covered(x, z))) {
                return true;
            }
        }
    }
    false
}

/// **Every footprint [`server_footprint`] can answer**, sorted and without
/// repeats: [`FULL_FOOTPRINT`], and for each block of the pinned table and each
/// assignment of the properties the server does not re-derive, the
/// intersection of the rows that assignment selects — the intersection
/// `server_footprint` takes. A footprint's position here names it the same way
/// in every build (ADR-0006), which a reader that packs a footprint into a
/// small code needs ([`server_footprint_index`]).
pub fn server_footprint_palette() -> &'static [Footprint16] {
    static PALETTE: std::sync::OnceLock<Vec<Footprint16>> = std::sync::OnceLock::new();
    PALETTE.get_or_init(|| {
        let reg = crate::blocks::BlockRegistry::v1_21_11();
        let mut out = std::collections::BTreeSet::from([FULL_FOOTPRINT]);
        for (id, rows) in footprint_rows() {
            let derived = reg.shape_carrying(id);
            let mut groups: std::collections::BTreeMap<Vec<(String, String)>, Footprint16> =
                std::collections::BTreeMap::new();
            for (props, fp) in rows {
                let key: Vec<(String, String)> = props
                    .iter()
                    .filter(|(k, _)| !derived.iter().any(|d| d == k))
                    .cloned()
                    .collect();
                let acc = groups.entry(key).or_insert(FULL_FOOTPRINT);
                for (o, r) in acc.iter_mut().zip(fp) {
                    *o &= r;
                }
            }
            out.extend(groups.into_values());
        }
        out.into_iter().collect()
    })
}

/// The position of `fp` in [`server_footprint_palette`], or `None` for a
/// footprint the server never holds.
pub fn server_footprint_index(fp: &Footprint16) -> Option<usize> {
    server_footprint_palette().binary_search(fp).ok()
}

// ---------------------------------------------------------------------------
// What a block hides from the eye (spec-0118 §0.2, sight-through-blocks.md)
// ---------------------------------------------------------------------------

/// The pinned jar's occlusion table: `crates/dsl/data/occlusion-1.21.11.tsv`,
/// written by `tools/maintenance/dump-block-light.py` (with
/// `tools/maintenance/blocklight/OcclusionDump.java`) from the game's own
/// `BlockState.canOcclude()`, `Block.isShapeFullBlock(getOcclusionShape())` and
/// `isSolidRender()` inside the pinned server jar (provenance in
/// `crates/delvec/data/PROVENANCE.md`).
const OCCLUSION_TSV: &str = include_str!("../data/occlusion-1.21.11.tsv");

fn occlusion_rows() -> &'static PinnedRows<bool> {
    static ROWS: std::sync::OnceLock<PinnedRows<bool>> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        pinned_rows(OCCLUSION_TSV, "occlusion", |hides, solid| {
            let flag = |s: &str| match s {
                "true" => true,
                "false" => false,
                _ => panic!("occlusion table flag is neither true nor false: {s:?}"),
            };
            let (h, s) = (flag(hides), flag(solid));
            assert_eq!(h, s, "the occlusion table's two readings part");
            h
        })
    })
}

/// **Whether a block state hides what stands behind it from the eye** — the
/// one sight predicate (`docs/reference/sight-through-blocks.md` §2): the
/// pinned game draws it as a full opaque cube and culls the face behind it.
/// Read from the pinned jar's occlusion table and never from the collision
/// class: iron bars, glass, a pane, a fence, a wall, a stair, a slab, a door,
/// a trapdoor, leaves and a campfire collide and are looked through. Air, and
/// a block the table does not hold, hide nothing — the direction a proof that
/// a thing is *hidden* may err in.
#[must_use]
pub fn hides(name: &str) -> bool {
    if is_air(name) {
        return false;
    }
    pinned_row(occlusion_rows(), name).copied().unwrap_or(false)
}

/// How many rows the occlusion table holds — the binding count a test states.
#[must_use]
pub fn occlusion_row_count() -> usize {
    occlusion_rows().values().map(Vec::len).sum()
}

// ---------------------------------------------------------------------------
// What a block takes from light passing through it
// ---------------------------------------------------------------------------

/// The pinned jar's light-block table: `crates/dsl/data/light-block-1.21.11.tsv`,
/// written by `tools/maintenance/dump-block-light.py` (with
/// `tools/maintenance/blocklight/LightBlockDump.java`) from the game's own
/// `BlockState.getLightBlock()` and `useShapeForLightOcclusion()` inside the
/// pinned server jar (provenance in `crates/delvec/data/PROVENANCE.md`).
const LIGHT_BLOCK_TSV: &str = include_str!("../data/light-block-1.21.11.tsv");

/// What the pinned game's light engine does to light entering a block state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LightBlock {
    /// `getLightBlock()`: `15` stops light; below it light passes, losing
    /// `max(1, light_block)` a step.
    pub light_block: u8,
    /// `useShapeForLightOcclusion()`: the engine also stops light at the faces
    /// the block's occlusion shape covers (a slab, a stair, a snow layer).
    pub shape_occludes: bool,
}

fn light_block_rows() -> &'static PinnedRows<LightBlock> {
    static ROWS: std::sync::OnceLock<PinnedRows<LightBlock>> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        pinned_rows(LIGHT_BLOCK_TSV, "light-block", |lb, shape| LightBlock {
            light_block: lb
                .parse::<u8>()
                .ok()
                .filter(|v| *v <= 15)
                .unwrap_or_else(|| panic!("light-block table value is not 0..=15: {lb:?}")),
            shape_occludes: match shape {
                "true" => true,
                "false" => false,
                _ => panic!("light-block table flag is neither true nor false: {shape:?}"),
            },
        })
    })
}

/// **What the pinned game's light engine does to light entering a block
/// state**, read from the pinned jar's light-block table and from no list
/// here. `None` for a block the table does not hold — a caller asking whether
/// light passes treats that as stopping it, the direction a lower bound on
/// light may err in.
#[must_use]
pub fn light_block(name: &str) -> Option<LightBlock> {
    pinned_row(light_block_rows(), name).copied()
}

/// How many rows the light-block table holds — the binding count a test states.
#[must_use]
pub fn light_block_row_count() -> usize {
    light_block_rows().values().map(Vec::len).sum()
}

// ---------------------------------------------------------------------------
// What redstone does to a block (spec-0100 §4.2)
// ---------------------------------------------------------------------------

/// The pinned jar's redstone table: `crates/dsl/data/redstone-1.21.11.tsv`,
/// written by `tools/maintenance/dump-redstone.py` (provenance in
/// `crates/delvec/data/PROVENANCE.md`). One row per block id.
const REDSTONE_TSV: &str = include_str!("../data/redstone-1.21.11.tsv");

/// Whether a block conducts a strong signal to its neighbours, as the game's
/// `isRedstoneConductor` answers it over every state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Conductor {
    /// Every state conducts, whatever its shape (mud, soul sand).
    Always,
    /// No state conducts, whatever its shape (glass, leaves, a redstone block).
    Never,
    /// The game's default: a state conducts exactly when its collision shape is
    /// the full block, which the dumper measured equal to "all six collision
    /// faces full" on every state, so it is read from the face table.
    Shape,
}

/// One block's five redstone facts: three measured, two read (spec-0146 §2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RedstoneRow {
    /// Whether it conducts a strong signal.
    pub conductor: Conductor,
    /// Whether any state is a signal source (`isSignalSource`).
    pub source: bool,
    /// Whether any of its classes invokes a `SignalGetter` read: a block whose
    /// behaviour power can change.
    pub reads: bool,
    /// For a relay — a source that emits only what it receives — the property
    /// and value of the state in which it emits nothing (`power`, `0` for wire;
    /// `powered`, `false` for a repeater). `None` for every other block.
    pub relay: Option<(&'static str, &'static str)>,
    /// Whether one of its reading methods also asks whether the cell above it
    /// is powered (a dispenser, a dropper, the pistons).
    pub reads_above: bool,
}

fn redstone_rows() -> &'static std::collections::BTreeMap<String, RedstoneRow> {
    static ROWS: std::sync::OnceLock<std::collections::BTreeMap<String, RedstoneRow>> =
        std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        let flag = |s: &str, line: &str| match s {
            "true" => true,
            "false" => false,
            _ => panic!("redstone table flag is neither true nor false: {line:?}"),
        };
        REDSTONE_TSV
            .lines()
            .filter(|l| !l.starts_with('#'))
            .map(|line| {
                let cols: Vec<&str> = line.split('\t').collect();
                let [id, conductor, source, reads, relay, reads_above] = cols[..] else {
                    panic!("redstone table row is not six columns: {line:?}");
                };
                let conductor = match conductor {
                    "always" => Conductor::Always,
                    "never" => Conductor::Never,
                    "shape" => Conductor::Shape,
                    _ => panic!("redstone table conductor is not always/never/shape: {line:?}"),
                };
                (
                    id.to_string(),
                    RedstoneRow {
                        conductor,
                        source: flag(source, line),
                        reads: flag(reads, line),
                        relay: match relay {
                            "-" => None,
                            kv => Some(kv.split_once('=').unwrap_or_else(|| {
                                panic!("redstone table relay is neither - nor k=v: {line:?}")
                            })),
                        },
                        reads_above: flag(reads_above, line),
                    },
                )
            })
            .collect()
    })
}

/// **The pinned jar's redstone row for this block**, or `None` when the table
/// does not hold it (a foreign namespace, an id the pin lacks). Every reader
/// below answers the most adverse value for such an id (spec-0146 §2): an
/// origin, a conductor, a reader that reads above.
pub fn redstone_row(name: &str) -> Option<RedstoneRow> {
    let id = base_id(name);
    let id = if id.contains(':') {
        std::borrow::Cow::Borrowed(id)
    } else {
        std::borrow::Cow::Owned(format!("minecraft:{id}"))
    };
    redstone_rows().get(id.as_ref()).copied()
}

/// The number of rows the redstone table holds — one per pinned block id.
pub fn redstone_row_count() -> usize {
    redstone_rows().len()
}

/// **Does this block state conduct a strong signal to its neighbours?** —
/// `isRedstoneConductor` as the pinned jar answers it: `always`/`never` per
/// block, else the state's collision shape being the full block (all six faces
/// full in the face table). `true` for a block the table does not hold.
pub fn redstone_conductor(name: &str) -> bool {
    match redstone_row(name).map(|r| r.conductor) {
        Some(Conductor::Always) | None => true,
        Some(Conductor::Never) => false,
        Some(Conductor::Shape) => [
            Face::Down,
            Face::Up,
            Face::North,
            Face::South,
            Face::West,
            Face::East,
        ]
        .into_iter()
        .all(|f| face_is_full(name, f)),
    }
}

/// **Is this block a signal source?** (`isSignalSource` on any state). `true`
/// for a block the table does not hold.
pub fn redstone_source(name: &str) -> bool {
    redstone_row(name).is_none_or(|r| r.source)
}

/// **Does this block read a redstone signal?** — whether its block, block-entity
/// or nested classes invoke a `SignalGetter` read, so power reaching it can
/// change what it does. `true` for a block the table does not hold.
pub fn redstone_reader(name: &str) -> bool {
    redstone_row(name).is_none_or(|r| r.reads)
}

/// **Does this block read a signal at the cell above it too?** — a reader one of
/// whose reading methods asks whether the cell above is powered (spec-0146 §2:
/// `DispenserBlock.neighborChanged`, `PistonBaseBlock.getNeighborSignal`).
/// `true` for a block the table does not hold.
pub fn redstone_reads_above(name: &str) -> bool {
    redstone_row(name).is_none_or(|r| r.reads && r.reads_above)
}

/// **Can this block state emit a signal with no signal reaching it?** — an
/// origin (spec-0146 §2): every source in every state, except a relay at rest.
/// A relay's resting property is read from the state, or from the block's
/// default state when the name leaves it out (a bare `minecraft:redstone_wire`
/// is at rest). Never asks whether a lever is thrown: a source that is not a
/// relay is an origin in every state, so the answer can only refuse more.
/// `true` for a block the table does not hold, and for a relay whose resting
/// property neither the state nor its default names.
pub fn redstone_origin(name: &str) -> bool {
    let Some(row) = redstone_row(name) else {
        return true;
    };
    if !row.source {
        return false;
    }
    let Some((key, rest)) = row.relay else {
        return true;
    };
    let value = state_value(name, key).map(str::to_string).or_else(|| {
        crate::blocks::BlockRegistry::v1_21_11()
            .default_state(&namespaced_id(name))
            .and_then(|d| d.get(key))
            .cloned()
    });
    value.as_deref() != Some(rest)
}

/// **Is this block a relay at rest?** — a source that emits only what it
/// receives, in the state in which it emits nothing: a signal source that is
/// not an origin (spec-0146 §2).
pub fn redstone_relay_at_rest(name: &str) -> bool {
    redstone_source(name) && !redstone_origin(name)
}

// ---------------------------------------------------------------------------
// What a player's input sets (spec-0146 §6)
// ---------------------------------------------------------------------------

/// The pinned jar's block behaviour table: `crates/dsl/data/block-behaviour-1.21.11.tsv`,
/// written by `tools/maintenance/dump-block-behaviour.py` (provenance in
/// `crates/delvec/data/PROVENANCE.md`). One row per block id.
const BLOCK_BEHAVIOUR_TSV: &str = include_str!("../data/block-behaviour-1.21.11.tsv");

/// One of a player's inputs on a block (ADR-0041 §4.6), each the game's hooks
/// the behaviour table measures it by.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum PlayerInput {
    /// Use a block: `BlockBehaviour.useWithoutItem`, `useItemOn`.
    Use,
    /// Go to a place: `BlockBehaviour.entityInside`, `Block.stepOn`, `Block.fallOn`.
    Touch,
    /// Strike a block: `BlockBehaviour.attack`.
    Strike,
    /// Use the held item, at range: `BlockBehaviour.onProjectileHit`.
    Shot,
    /// A wind charge's burst: `BlockBehaviour.onExplosionHit`, which a wind
    /// charge's explosion reaches with `Explosion.canTriggerBlocks()` true
    /// (spec-0148 §7.3, U9). Never an act the path performs; it may be made
    /// wherever a wind charge can land.
    Burst,
}

impl PlayerInput {
    /// The five inputs, in the table's order.
    pub const ALL: [PlayerInput; 5] = [
        Self::Use,
        Self::Touch,
        Self::Strike,
        Self::Shot,
        Self::Burst,
    ];

    /// The input's name in the table's `set_by` column.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Use => "use",
            Self::Touch => "touch",
            Self::Strike => "strike",
            Self::Shot => "shot",
            Self::Burst => "burst",
        }
    }

    fn bit(self) -> u8 {
        1 << (self as u8)
    }
}

/// **The set of a player's inputs that may set a block of one id** — the
/// entry class of ADR-0041 §4.3 (spec-0146 §6). An input is in the set when
/// one of its hooks reaches a call that sets a block through the block's own
/// classes. It says that the block may be set, never which property moves, to
/// what, or whether one block of the class refuses the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SetBy(u8);

impl SetBy {
    /// No input of a player sets the block by a path through its own classes.
    pub const NONE: SetBy = SetBy(0);
    /// Every input: the most adverse class, for a block no table holds.
    pub const ALL: SetBy = SetBy(0b1_1111);

    /// Whether `input` may set the block.
    #[must_use]
    pub fn contains(self, input: PlayerInput) -> bool {
        self.0 & input.bit() != 0
    }

    /// Whether no input sets the block.
    #[must_use]
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The inputs in the set, in the table's order.
    pub fn inputs(self) -> impl Iterator<Item = PlayerInput> {
        PlayerInput::ALL
            .into_iter()
            .filter(move |i| self.contains(*i))
    }
}

/// How a value an input set holds (spec-0148 §6.1, the `sets` column).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum Hold {
    /// It stands until an input sets it again.
    Stays,
    /// It holds while the input lasts: a body stays in the cell.
    While,
    /// It lapses by itself after this many game ticks.
    Lapses(u32),
}

/// The bodies a `touch` counts (spec-0148 §6.1): read from the hook that counts
/// them, never assumed to be a member's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum TouchBy {
    /// Any entity (`BlockSetType.PressurePlateSensitivity.EVERYTHING`, a weighted
    /// plate's `Entity` count).
    Entity,
    /// A living entity (`PressurePlateSensitivity.MOBS`): a member, a mob.
    Living,
    /// An arrow lying in the block's shape (`ButtonBlock.checkPressed` counts
    /// `AbstractArrow`): a member's body does not press it.
    Arrow,
}

/// One property an input sets: the values it can set it to and how each holds.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Setting {
    /// The block state property set.
    pub property: &'static str,
    /// Every value the input can set it to.
    pub values: Vec<&'static str>,
    /// How the value holds.
    pub hold: Hold,
    /// For a `touch`, the bodies it counts; `None` for any other input.
    pub by: Option<TouchBy>,
}

/// **What one input sets on a block** (spec-0148 §6.1): the `sets` column for
/// that input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputSets {
    /// Not read: the input sets nothing a proof may lean on and may set
    /// anything (spec-0148 §7.3). The answer for an id no table holds.
    Unread,
    /// The input sets nothing of the block: it is not in `set_by`, or its hook
    /// runs and changes nothing (an iron door's `use`).
    Nothing,
    /// The properties it sets.
    Sets(Vec<Setting>),
}

/// Where a block carries a fluid (spec-0148 §6.1, `flows`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlowsIn {
    /// Every state carries one: water, lava, and the blocks whose cell is water
    /// by nature.
    Every,
    /// The states whose property holds one of the values (`waterlogged=true`).
    When(&'static str, Vec<&'static str>),
}

/// **What a block does by itself** (spec-0148 §6.1, the `self` column): with no
/// signal and no input. Every flag false is `rests`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SelfBehaviour {
    /// A state carries a fluid, which flows (§6.2).
    pub flows: Option<FlowsIn>,
    /// Its class is the game's `Fallable`: it falls into a cell a falling block
    /// may enter.
    pub falls: bool,
    /// The support table gives a state a support, or leaves it unjudged: it
    /// goes when what it stands on or hangs from goes.
    pub breaks: bool,
    /// A tick of it is not read: it is taken to turn into any block within its
    /// own cell (§6.1).
    pub unread: bool,
}

impl SelfBehaviour {
    /// Whether no measure found the block: it does nothing by itself.
    #[must_use]
    pub fn rests(&self) -> bool {
        *self == SelfBehaviour::default()
    }

    /// Whether the state named carries a fluid. A state that does not name the
    /// qualifying property is taken to carry one.
    #[must_use]
    pub fn flows_in(&self, name: &str) -> bool {
        match &self.flows {
            None => false,
            Some(FlowsIn::Every) => true,
            Some(FlowsIn::When(p, vals)) => state_value(name, p).is_none_or(|v| vals.contains(&v)),
        }
    }
}

/// **Whether a reader keeps a state it was given with no signal to hold it**
/// (spec-0148 §6.1, the `kept` column).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum Kept {
    /// The block reads no signal (the redstone table): nothing to keep.
    NotReader,
    /// It keeps any state.
    Keeps,
    /// It keeps a state whose property holds the value; a state that does not
    /// may revert to the signal it reads (a door laid with `powered=true` and no
    /// signal closes at its next neighbour update).
    KeepsWhen(&'static str, &'static str),
    /// It reverts to what its signal says.
    Reverts,
    /// With no signal it returns to the state whose property holds the value
    /// (dust to `power=0`, a repeater to `powered=false`): a state laid with
    /// it is kept, any other may come to hold it.
    RevertsTo(&'static str, &'static str),
    /// Not read: it may hold any state of its id. The answer for an id no table
    /// holds.
    Unread,
}

impl Kept {
    /// Whether a state of the block is kept as written, read by its own
    /// properties; a state that does not name the property is taken not to be.
    #[must_use]
    pub fn keeps(self, name: &str) -> bool {
        match self {
            Kept::NotReader | Kept::Keeps => true,
            Kept::KeepsWhen(p, v) | Kept::RevertsTo(p, v) => state_value(name, p) == Some(v),
            Kept::Reverts | Kept::Unread => false,
        }
    }
}

/// One row of the behaviour table.
#[derive(Debug, Clone, PartialEq, Eq)]
struct BehaviourRow {
    set_by: SetBy,
    sets: [InputSets; 5],
    self_: SelfBehaviour,
    kept: Kept,
}

fn parse_sets(cell: &'static str, set_by: SetBy, line: &str) -> [InputSets; 5] {
    let mut out = [
        InputSets::Nothing,
        InputSets::Nothing,
        InputSets::Nothing,
        InputSets::Nothing,
        InputSets::Nothing,
    ];
    let mut seen = SetBy::NONE;
    if cell != "-" {
        for entry in cell.split(';') {
            let (inp, body) = entry
                .split_once('=')
                .unwrap_or_else(|| panic!("behaviour `sets` entry has no input: {line:?}"));
            let input = PlayerInput::ALL
                .into_iter()
                .find(|i| i.name() == inp)
                .unwrap_or_else(|| panic!("behaviour `sets` input is not one of five: {line:?}"));
            seen.0 |= input.bit();
            out[input as usize] = match body {
                "unread" => InputSets::Unread,
                "none" => InputSets::Nothing,
                _ => InputSets::Sets(
                    body.split('&')
                        .map(|setting| {
                            let parts: Vec<&'static str> = setting.split(':').collect();
                            let (property, values, hold, by) = match parts[..] {
                                [p, v, h] => (p, v, h, None),
                                [p, v, h, b] => (p, v, h, Some(b)),
                                _ => panic!("behaviour setting is not 3 or 4 fields: {line:?}"),
                            };
                            let hold = match hold {
                                "stays" => Hold::Stays,
                                "while" => Hold::While,
                                h => Hold::Lapses(
                                    h.strip_prefix("lapses=")
                                        .and_then(|t| t.parse().ok())
                                        .unwrap_or_else(|| {
                                            panic!("behaviour hold {h:?}: {line:?}")
                                        }),
                                ),
                            };
                            let by = by.map(|b| match b {
                                "entity" => TouchBy::Entity,
                                "living" => TouchBy::Living,
                                "arrow" => TouchBy::Arrow,
                                _ => panic!("behaviour touch body {b:?}: {line:?}"),
                            });
                            Setting {
                                property,
                                values: values.split('|').collect(),
                                hold,
                                by,
                            }
                        })
                        .collect(),
                ),
            };
        }
    }
    assert_eq!(
        seen, set_by,
        "`sets` names the inputs of `set_by`: {line:?}"
    );
    out
}

fn parse_self(cell: &'static str, line: &str) -> SelfBehaviour {
    let mut out = SelfBehaviour::default();
    if cell == "rests" {
        return out;
    }
    for token in cell.split(',') {
        match token {
            "flows" => out.flows = Some(FlowsIn::Every),
            "falls" => out.falls = true,
            "breaks" => out.breaks = true,
            "unread" => out.unread = true,
            t => {
                let q = t
                    .strip_prefix("flows[")
                    .and_then(|q| q.strip_suffix(']'))
                    .unwrap_or_else(|| panic!("behaviour `self` token {t:?}: {line:?}"));
                let (p, vals) = q
                    .split_once('=')
                    .unwrap_or_else(|| panic!("behaviour `flows` qualifier {q:?}: {line:?}"));
                out.flows = Some(FlowsIn::When(p, vals.split('|').collect()));
            }
        }
    }
    assert!(
        !out.rests(),
        "a `self` cell that is not `rests` says something: {line:?}"
    );
    out
}

fn parse_kept(cell: &'static str, line: &str) -> Kept {
    match cell {
        "-" => Kept::NotReader,
        "keeps" => Kept::Keeps,
        "reverts" => Kept::Reverts,
        "unread" => Kept::Unread,
        k => {
            let pair = |prefix: &str| {
                k.strip_prefix(prefix)
                    .and_then(|q| q.strip_suffix(']'))
                    .and_then(|q| q.split_once('='))
            };
            if let Some((p, v)) = pair("keeps[") {
                Kept::KeepsWhen(p, v)
            } else if let Some((p, v)) = pair("reverts[") {
                Kept::RevertsTo(p, v)
            } else {
                panic!("behaviour `kept` {k:?}: {line:?}")
            }
        }
    }
}

fn block_behaviour_rows() -> &'static std::collections::BTreeMap<String, BehaviourRow> {
    static ROWS: std::sync::OnceLock<std::collections::BTreeMap<String, BehaviourRow>> =
        std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        BLOCK_BEHAVIOUR_TSV
            .lines()
            .filter(|l| !l.starts_with('#'))
            .map(|line| {
                let cols: Vec<&'static str> = line.split('\t').collect();
                let [id, set_by, sets, self_, kept] = cols[..] else {
                    panic!("block behaviour row is not five columns: {line:?}");
                };
                let mut set = SetBy::NONE;
                if set_by != "-" {
                    for name in set_by.split(',') {
                        let input = PlayerInput::ALL
                            .into_iter()
                            .find(|i| i.name() == name)
                            .unwrap_or_else(|| {
                                panic!("block behaviour input is not one of five: {line:?}")
                            });
                        set.0 |= input.bit();
                    }
                }
                let row = BehaviourRow {
                    set_by: set,
                    sets: parse_sets(sets, set, line),
                    self_: parse_self(self_, line),
                    kept: parse_kept(kept, line),
                };
                (id.to_string(), row)
            })
            .collect()
    })
}

/// **Which of a player's inputs may set this block?** — the measured `set_by`
/// of the block's id, read by id whatever the state. [`SetBy::ALL`] for a block
/// the table does not hold: nothing may rest on its state.
pub fn block_set_by(name: &str) -> SetBy {
    block_behaviour_rows()
        .get(namespaced_id(name).as_ref())
        .map_or(SetBy::ALL, |r| r.set_by)
}

/// **What does this input set on this block?** (spec-0148 §6.1) — the `sets`
/// column for one input, read by id whatever the state. [`InputSets::Unread`]
/// for a block the table does not hold.
pub fn block_sets(name: &str, input: PlayerInput) -> InputSets {
    block_behaviour_rows()
        .get(namespaced_id(name).as_ref())
        .map_or(InputSets::Unread, |r| r.sets[input as usize].clone())
}

/// **What still holds of a block once a player's `inputs` were made on it**:
/// its state without every property one of them sets ([`block_sets`]). Its id
/// alone where one of them is unread, which may set anything. An input that
/// sets nothing leaves the state whole.
pub fn state_kept_under(name: &str, inputs: impl IntoIterator<Item = PlayerInput>) -> String {
    let mut set: std::collections::BTreeSet<&'static str> = std::collections::BTreeSet::new();
    for i in inputs {
        match block_sets(name, i) {
            InputSets::Unread => return base_id(name).to_string(),
            InputSets::Nothing => {}
            InputSets::Sets(s) => set.extend(s.iter().map(|s| s.property)),
        }
    }
    let Some((id, props)) = name.split_once('[') else {
        return name.to_string();
    };
    let kept: Vec<&str> = props
        .trim_end_matches(']')
        .split(',')
        .filter(|kv| {
            kv.split_once('=')
                .is_none_or(|(k, _)| !set.contains(k.trim()))
        })
        .collect();
    if kept.is_empty() {
        id.to_string()
    } else {
        format!("{id}[{}]", kept.join(","))
    }
}

/// **What does this block do by itself?** (spec-0148 §6.1) — the `self`
/// column, read by id. For a block the table does not hold, every class at
/// once: it flows in every state, falls, breaks and is unread.
pub fn block_self(name: &str) -> SelfBehaviour {
    block_behaviour_rows()
        .get(namespaced_id(name).as_ref())
        .map_or(
            SelfBehaviour {
                flows: Some(FlowsIn::Every),
                falls: true,
                breaks: true,
                unread: true,
            },
            |r| r.self_.clone(),
        )
}

/// **Does this reader keep a state it was given with no signal?** (spec-0148
/// §6.1) — the `kept` column, read by id. [`Kept::Unread`] for a block the
/// table does not hold.
pub fn block_kept(name: &str) -> Kept {
    block_behaviour_rows()
        .get(namespaced_id(name).as_ref())
        .map_or(Kept::Unread, |r| r.kept)
}

/// The number of rows the block behaviour table holds — one per pinned block id.
pub fn block_behaviour_row_count() -> usize {
    block_behaviour_rows().len()
}

/// Whether a block is thin enough to be **walked over rather than onto**
/// ([`THIN_HEIGHT_16`]): its cell is passable and never a floor level of its own,
/// so a walker standing there rests on the block below it. Vanilla agrees — none
/// of these blocks obstructs a 1.8-block-tall walker, and every one of them is
/// under the 0.6-block auto-step.
pub fn is_thin_decoration(name: &str) -> bool {
    collision_top_16(name) < THIN_HEIGHT_16 && measured_thin_floor_16(name).is_none()
}

/// Whether a block is a **partial-height floor**: it fills its cell for passage
/// purposes but its walkable top face sits below the cell top (a bottom slab, a
/// deep snow drift). Its height is [`collision_top_16`].
pub fn is_partial_floor(name: &str) -> bool {
    let h = collision_top_16(name);
    (THIN_HEIGHT_16..FULL_HEIGHT_16).contains(&h) || measured_thin_floor_16(name).is_some()
}

/// **What a block state does to a body.** The classification every walk in this
/// workspace reads; see the module header for the table it stands for.
///
/// Deliberately an enum rather than a pair of booleans: the six classes are not
/// the four corners of two independent questions, and naming them is what lets a
/// caller that needs more than passability — a gate is openable, a fluid drowns —
/// ask for the distinction instead of re-deriving it from a block name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Collision {
    /// One of the three air blocks: nothing here at all.
    Air,
    /// An empty or sub-auto-step collision box — a torch, a carpet, a candle, a
    /// pressure plate, a tuft of grass. Carries the measured top face, which is
    /// under [`THIN_HEIGHT_16`] by construction and is **not** a floor level.
    Thin(u8),
    /// A floor whose walkable top face is below the cell top: a bottom slab, a
    /// deep snow drift, a `dirt_path`. Carries that height in sixteenths.
    PartialFloor(u8),
    /// A full 1×1×1 cube — the conservative default for everything unrecognised.
    FullCube,
    /// A fence or a wall: 1.5 blocks tall on a 1-block cell, so a body neither
    /// passes through it nor reaches its top.
    TallBarrier,
    /// A door, trapdoor or fence gate a hand opens ([`opens_by_hand`]): a body
    /// opens it with the adventure-legal right-click and walks through, in
    /// either state the block stands in. Never a floor.
    OpensByHand,
    /// Water or lava filling the cell: a body swims, and stands on nothing.
    Fluid,
    /// A block a body **climbs** ([`climbable`], every member of
    /// `#minecraft:climbable` but scaffolding): a ladder's 3/16 panel against its
    /// support, or a vine's empty box. A body centred in the cell is clear of
    /// it, and stands on nothing there — what holds a body in this cell is the
    /// climb, and the climb is the nav model's to judge, with the hold its
    /// support gives it (spec-0099).
    Climbable,
    /// A block whose box stops a body but **tips it off** when it stands on it
    /// ([`tips_body`]): a big dripleaf's leaf. A body does not pass its cell and
    /// is never proven to rest on it; a body that lands on one is held for a
    /// moment and then falls through.
    Tips,
}

impl Collision {
    /// **Can a body's own volume occupy this cell?**
    pub fn passes_body(self) -> bool {
        matches!(
            self,
            Collision::Air | Collision::Thin(_) | Collision::OpensByHand | Collision::Climbable
        )
    }

    /// **Can a body stand on this cell?** Not the complement of
    /// [`Collision::passes_body`], and that is the whole reason it is a separate
    /// question — a torch is neither, and lava is neither from the other side.
    pub fn supports_body(self) -> bool {
        matches!(self, Collision::PartialFloor(_) | Collision::FullCube)
    }

    /// The walkable top face of this block, in sixteenths above its own cell
    /// floor, for a class that supports a body. `None` for every class that does
    /// not, so a caller cannot silently read a height off a torch.
    pub fn floor_top_16(self) -> Option<u8> {
        match self {
            Collision::PartialFloor(h) => Some(h),
            Collision::FullCube => Some(FULL_HEIGHT_16),
            _ => None,
        }
    }
}

/// Classify a vanilla block state — **the one rule**.
///
/// The order of the arms is the rule: a fluid is a fluid whatever else it looks
/// like; a thin decoration is stepped over before anything asks whether it is a
/// gate; and only then do the two 1.5-tall classes separate from the ordinary
/// floor.
///
/// **A cell whose water the block brings with it is a fluid cell** — the
/// [`is_submerged_by_nature`] arm sits beside [`is_fluid`] and above the
/// thin-decoration arm, because a seagrass tuft is both a no-collision plant and
/// a body of water, and the collision model's answer is the water's. Reading it
/// as a thin decoration made the sea's own cell report as a place a body's feet
/// go.
pub fn collision_class(name: &str) -> Collision {
    if is_air(name) {
        return Collision::Air;
    }
    if is_fluid(name) || is_submerged_by_nature(name) {
        return Collision::Fluid;
    }
    if climbable(name).is_some_and(|c| c != Climbable::Scaffolding) {
        return Collision::Climbable;
    }
    if tips_body(name) {
        return Collision::Tips;
    }
    let top = collision_top_16(name);
    if let Some(h) = measured_thin_floor_16(name) {
        return Collision::PartialFloor(h);
    }
    if top < THIN_HEIGHT_16 {
        return Collision::Thin(top);
    }
    if opens_by_hand(name) {
        return Collision::OpensByHand;
    }
    if is_tall_barrier(name) {
        return Collision::TallBarrier;
    }
    if top < FULL_HEIGHT_16 {
        return Collision::PartialFloor(top);
    }
    Collision::FullCube
}

/// **Does this block tip a body standing on it off?** — `big_dripleaf`, in
/// every state.
///
/// *Cited* (the pinned jar, `BigDripleafBlock`, `javap -c` under the pinned
/// server mappings; `docs/reference/body-movement.md` §7): a body on the ground
/// over the leaf (its feet above the cell floor plus 11/16) turns a `tilt=none`
/// leaf that no redstone powers to `unstable`; the scheduled ticks take it to
/// `partial` after 10 ticks and to `full` 10 ticks later, and a `full` leaf has
/// no collision box (`collision-tops-1.21.11.tsv`), so the body falls through
/// within a second. Every state answers yes: a `full` leaf placed by a structure
/// stays empty, which this reads as a wall rather than a gap (the refusing
/// direction), and a powered leaf that does not tip is read as one that does
/// (refusing again). The stem has no collision box and is a thin plant.
pub fn tips_body(name: &str) -> bool {
    bare_id(name) == "big_dripleaf"
}

/// **Can a body's own volume occupy a cell holding this block?** —
/// [`collision_class`] then [`Collision::passes_body`].
pub fn passes_body(name: &str) -> bool {
    collision_class(name).passes_body()
}

/// **Can a body stand on a cell holding this block?** —
/// [`collision_class`] then [`Collision::supports_body`].
pub fn supports_body(name: &str) -> bool {
    collision_class(name).supports_body()
}

/// The walkable top face of this block in sixteenths, or `None` when a body
/// cannot stand on it at all — [`collision_class`] then
/// [`Collision::floor_top_16`].
pub fn floor_top_16(name: &str) -> Option<u8> {
    collision_class(name).floor_top_16()
}

// ---------------------------------------------------------------------------
// What a block does to a body that touches it (spec-0062 §3)
// ---------------------------------------------------------------------------

/// **The blocks vanilla hurts a body with**, in pinned Minecraft Java 1.21.11 —
/// bare ids, sorted, one authority.
///
/// Provenance is [`crate::metrics::Provenance::VanillaRule`] and the qualifier
/// matters: this repository has **not** measured a running server for every row.
/// The rule each row states is that standing in, on or against the block deals
/// damage to a player with no armour enchantment and no status effect, per the
/// Minecraft Wiki's own per-block pages for the pinned version (`Lava`, `Fire`,
/// `Soul Fire`, `Magma Block`, `Cactus`, `Sweet Berry Bush`, `Wither Rose`,
/// `Pointed Dripstone`, `Campfire`, `Soul Campfire`, `Powder Snow`).
///
/// It is a table of **signals**, not of hazards the engine models. Nothing here
/// kills anybody in a delve — the killing is a declared `lethal_volumes[]` box
/// and a `/damage` on the death edge. What this list answers is the one question
/// spec-0062 §3 asks: *would a player looking at this floor read it as dangerous
/// before they stood on it?* A block that hurts is a block that reads that way;
/// `minecraft:stone` is not, whatever a declaration claims.
///
/// Two rows never meet a cell a body can stand in, and they are in the list
/// deliberately rather than by oversight: `lava` and `powder_snow` are a fluid
/// and a body-swallowing block, so no walked cell holds either — but a killing
/// volume drawn one course under a lava surface is the ordinary lava lake, and
/// its declaration may say so.
pub const HURTING_BLOCKS_1_21_11: &[&str] = &[
    "minecraft:cactus",
    "minecraft:campfire",
    "minecraft:fire",
    "minecraft:lava",
    "minecraft:magma_block",
    "minecraft:pointed_dripstone",
    "minecraft:powder_snow",
    "minecraft:soul_campfire",
    "minecraft:soul_fire",
    "minecraft:sweet_berry_bush",
    "minecraft:wither_rose",
];

/// **Does this block state damage a body that meets it?** —
/// [`HURTING_BLOCKS_1_21_11`], asked of the bare id.
///
/// State-insensitive by construction, and the direction is the sound one for
/// what asks: a `campfire[lit=false]` is a cold campfire, but a rule that reads
/// a *signal* off the bytes wants the block a player recognises, and a player
/// reads a fire pit as a fire pit. The reverse error — accepting `stone` because
/// somebody wrote it in a `shown_by` — is the one this predicate exists to make
/// impossible.
/// The list is written the way a creator writes a block — namespaced, because
/// that is what a `shown_by` entry and a diagnostic's own printed set both are —
/// and matched the way every other classifier here matches, on the bare id. One
/// list, both readings.
#[must_use]
pub fn hurts_body(name: &str) -> bool {
    let bare = bare_id(name);
    HURTING_BLOCKS_1_21_11.iter().any(|id| bare_id(id) == bare)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The press-face table is read as the dumper wrote it: a floor bell
    /// rings on its axis below 0.8124 of its height, a wall bell across it, a
    /// ceiling bell on every side, a bookshelf on its front; a lever, which
    /// the table does not hold, on every face. A property the name leaves out
    /// is read at the default (a bare bell is a floor bell facing north).
    #[test]
    fn the_press_face_table_reads_as_written() {
        // d u n s w e
        let f = |n: &str| press_faces(n).faces;
        assert_eq!(
            f("minecraft:bell[attachment=floor,facing=south,powered=false]"),
            [false, false, true, true, false, false]
        );
        assert_eq!(
            f("minecraft:bell[attachment=single_wall,facing=north]"),
            [false, false, false, false, true, true]
        );
        assert_eq!(
            f("minecraft:bell[attachment=ceiling,facing=east]"),
            [false, false, true, true, true, true]
        );
        assert_eq!(
            f("minecraft:chiseled_bookshelf[facing=west]"),
            [false, false, false, false, true, false]
        );
        assert_eq!(
            f("minecraft:bell"),
            [false, false, true, true, false, false]
        );
        assert_eq!(
            press_faces("minecraft:lever[face=wall,facing=east]"),
            PressFaces::ANY
        );
        let bell = press_faces("minecraft:bell[attachment=floor,facing=north]");
        assert!(bell.takes(2, 0.8124) && !bell.takes(2, 0.8125) && !bell.takes(1, 0.5));
        let rows = PRESS_FACES_TSV
            .lines()
            .filter(|l| !l.starts_with('#'))
            .count();
        assert_eq!(rows, 68, "the table's row count");
    }

    /// A measured box under the thin line is a floor at its own top, rounded
    /// up, that a body still cannot pass: a lily pad stands a body 2/16 over
    /// its water and a swimmer cannot pass under it, never a full cube a block
    /// higher (the jump the festival town's pond route took onto that phantom
    /// top overshot the real one). A trapdoor keeps the class a door has.
    #[test]
    fn a_thin_measured_box_is_a_floor_at_its_own_top() {
        for (name, top) in [
            ("minecraft:lily_pad", 2),
            ("minecraft:repeater", 2),
            ("minecraft:comparator", 2),
            ("minecraft:turtle_egg", 7),
            ("minecraft:daylight_detector", 6),
        ] {
            assert_eq!(collision_top_16(name), top, "{name}");
            assert_eq!(
                collision_class(name),
                Collision::PartialFloor(top),
                "{name}"
            );
            assert!(supports_body(name) && !passes_body(name), "{name}");
            assert!(!is_thin_decoration(name), "{name}");
        }
        assert_eq!(
            collision_class("minecraft:oak_trapdoor"),
            Collision::OpensByHand
        );
        assert_eq!(
            collision_class("minecraft:iron_trapdoor"),
            Collision::FullCube,
            "an iron trapdoor is what its box makes it, as before"
        );
        // A box that starts over the cell floor is stood on at its own top.
        assert_eq!(collision_top_16("minecraft:iron_chain[axis=x]"), 10);
        // A block that hurts stays a wall to a walk, not a step through fire.
        assert_eq!(
            collision_top_16("minecraft:campfire[lit=true]"),
            FULL_HEIGHT_16
        );
    }

    /// The table in the module header, asserted row by row. Every other test here
    /// is a measurement of one block; this one is the RULE, and it is what reds if
    /// somebody decides a fence gate should seal or a fluid should hold a body up.
    #[test]
    fn the_rule_is_the_table() {
        let rows: &[(Collision, bool, bool, Option<u8>)] = &[
            (Collision::Air, true, false, None),
            (Collision::Thin(0), true, false, None),
            (Collision::Thin(6), true, false, None),
            (Collision::PartialFloor(8), false, true, Some(8)),
            (Collision::PartialFloor(15), false, true, Some(15)),
            (Collision::FullCube, false, true, Some(16)),
            (Collision::TallBarrier, false, false, None),
            (Collision::OpensByHand, true, false, None),
            (Collision::Fluid, false, false, None),
            (Collision::Climbable, true, false, None),
            (Collision::Tips, false, false, None),
        ];
        assert_eq!(rows.len(), 11, "the table lost a row");
        for &(class, passes, supports, top) in rows {
            assert_eq!(class.passes_body(), passes, "{class:?}: passes_body");
            assert_eq!(class.supports_body(), supports, "{class:?}: supports_body");
            assert_eq!(class.floor_top_16(), top, "{class:?}: floor_top_16");
        }
    }

    /// **A tuft of grass standing in the sea is not a floor.** Every id whose
    /// vanilla block brings its own water source answers [`Collision::Fluid`],
    /// so nothing stands on one and nothing walks through one — the same answer
    /// the water it replaced gave.
    ///
    /// Stated with its denominator, and with the neighbours that must NOT move:
    /// a dry tuft of the same shape is still a thin decoration a body steps
    /// over, and a coral fan carries its water as a `waterlogged` state that is
    /// read where states are read.
    #[test]
    fn a_block_that_brings_its_own_water_is_a_fluid_cell() {
        let submerged = [
            "minecraft:seagrass",
            "minecraft:tall_seagrass",
            "minecraft:kelp",
            "minecraft:kelp_plant",
            "minecraft:bubble_column",
        ];
        assert_eq!(submerged.len(), 5, "the class lost a member");
        for id in submerged {
            assert!(is_submerged_by_nature(id), "{id}");
            assert_eq!(collision_class(id), Collision::Fluid, "{id}");
            assert!(!passes_body(id), "{id}: a body does not walk through water");
            assert!(!supports_body(id), "{id}: a body does not stand on water");
        }
        // The dry members of the same no-collision plant class are unmoved.
        for id in [
            "minecraft:short_grass",
            "minecraft:fern",
            "minecraft:dead_bush",
        ] {
            assert!(!is_submerged_by_nature(id), "{id}");
            assert_eq!(collision_class(id), Collision::Thin(0), "{id}");
        }
        // And a waterlogged host block is still its host: a floor, not a sea.
        assert!(!is_submerged_by_nature(
            "minecraft:oak_stairs[waterlogged=true]"
        ));
        assert!(supports_body("minecraft:oak_stairs[waterlogged=true]"));
    }

    /// **The owner's case.** A torch, a candle, a carpet and a pressure plate are
    /// things a builder puts in a room she expects to walk across. Every one of
    /// them answered "full cube" before spec-0056 — the wall a body could not get
    /// past.
    #[test]
    fn a_torch_is_not_a_wall() {
        for id in [
            "minecraft:torch",
            "minecraft:wall_torch",
            "minecraft:soul_torch",
            "minecraft:soul_wall_torch",
            "minecraft:redstone_torch",
            "minecraft:redstone_wall_torch",
            "minecraft:white_candle",
            "minecraft:candle[candles=4,lit=true]",
            "minecraft:red_carpet",
            "minecraft:stone_pressure_plate",
            "minecraft:oak_pressure_plate",
            "minecraft:lever",
            "minecraft:stone_button",
            "minecraft:oak_sign",
            "minecraft:oak_wall_sign",
            "minecraft:white_wall_banner",
            "minecraft:rail",
            "minecraft:powered_rail",
            "minecraft:redstone_wire",
            "minecraft:flower_pot",
            "minecraft:potted_cactus",
            "minecraft:glow_lichen",
            "minecraft:sculk_vein",
            "minecraft:snow[layers=1]",
            // Namespaceless spellings reach the same answer.
            "torch",
            "red_carpet",
        ] {
            assert!(passes_body(id), "a body must get past {id}");
            assert!(!supports_body(id), "and must not stand on {id}");
            assert!(collision_top_16(id) < THIN_HEIGHT_16, "{id} is not thin");
        }
    }

    /// The other direction: the conservative default is still a wall, and the
    /// no-collision blocks this module deliberately declines to admit are still
    /// walls. A green here that came from admitting everything would be no gate
    /// at all.
    #[test]
    fn the_conservative_default_still_refuses() {
        for id in [
            "minecraft:stone",
            "minecraft:oak_stairs[facing=north]",
            // A door a hand opens passes (spec-0123 §3.1); an iron one does not.
            "minecraft:iron_door[half=lower]",
            "minecraft:chain",
            "minecraft:end_rod",
            "minecraft:iron_bars",
            // Empty collision in vanilla, refused here on purpose: a body that
            // passes through is not a body that may be routed through.
            "minecraft:fire",
            "minecraft:cobweb",
            "minecraft:nether_portal",
        ] {
            assert!(!passes_body(id), "{id} must still stop a body");
            assert_eq!(collision_class(id), Collision::FullCube, "{id}");
        }
    }

    /// **The climbable class is the tag, and the tag is the jar's.** Every
    /// member answers a [`Climbable`]; every member but scaffolding is a cell a
    /// body passes and does not stand on; scaffolding stays the full cube its
    /// stable shape is; and a block that merely looks like a climb — glow lichen
    /// on a wall, a chain, a hanging root — is not one.
    #[test]
    fn the_climbable_class_is_the_pinned_tag() {
        assert_eq!(CLIMBABLE_1_21_11.len(), 9, "the tag lost a member");
        for id in CLIMBABLE_1_21_11 {
            let c = climbable(id).unwrap_or_else(|| panic!("{id} is in the tag"));
            if c == Climbable::Scaffolding {
                assert_eq!(collision_class(id), Collision::FullCube, "{id}");
            } else {
                assert_eq!(collision_class(id), Collision::Climbable, "{id}");
                assert!(passes_body(id) && !supports_body(id), "{id}");
            }
        }
        for id in [
            "minecraft:glow_lichen",
            "minecraft:chain",
            "minecraft:hanging_roots",
            "minecraft:stone",
        ] {
            assert_eq!(climbable(id), None, "{id} is not climbed");
        }
        // The state is read: a ladder's facing, a vine's faces, and the default.
        assert_eq!(
            climbable("minecraft:ladder[facing=east,waterlogged=false]"),
            Some(Climbable::Ladder { facing: Face::East })
        );
        assert_eq!(
            climbable("ladder"),
            Some(Climbable::Ladder {
                facing: Face::North
            })
        );
        assert_eq!(
            climbable("minecraft:vine[north=true,west=true]"),
            Some(Climbable::Vine {
                faces: [true, false, true, false]
            })
        );
        assert_eq!(
            climbable("minecraft:cave_vines_plant[berries=true]"),
            Some(Climbable::Growing(GrowingVine::Cave))
        );
        assert_eq!(GrowingVine::Twisting.growth(), Face::Up);
        assert_eq!(GrowingVine::Weeping.growth(), Face::Down);
    }

    /// **The face table answers the two questions apart.** A full block is
    /// sturdy and full on every face; a bottom slab only underneath; leaves have
    /// an EMPTY support shape and a full collision box — which is the whole
    /// reason a vine hangs on leaves and a ladder does not; a ladder's own panel
    /// is full on the face it shows the wall.
    #[test]
    fn the_face_table_reads_the_jar() {
        let all = [
            Face::Down,
            Face::Up,
            Face::North,
            Face::South,
            Face::West,
            Face::East,
        ];
        for f in all {
            assert!(face_is_sturdy("minecraft:stone", f), "stone {f:?}");
            assert!(face_is_full("minecraft:oak_planks", f), "planks {f:?}");
            assert!(
                !face_is_sturdy("minecraft:oak_leaves", f),
                "leaves {f:?} hold no ladder"
            );
            assert!(
                face_is_full("minecraft:oak_leaves", f),
                "leaves {f:?} hold a vine"
            );
            assert!(!face_is_sturdy("minecraft:air", f), "air {f:?}");
        }
        assert!(face_is_sturdy("minecraft:oak_slab", Face::Down));
        assert!(!face_is_sturdy("minecraft:oak_slab", Face::Up));
        assert!(face_is_sturdy("minecraft:oak_slab[type=top]", Face::Up));
        assert!(face_is_sturdy(
            "minecraft:ladder[facing=north]",
            Face::South
        ));
        assert!(!face_is_sturdy(
            "minecraft:ladder[facing=north]",
            Face::North
        ));
        // An id the pin does not hold holds nothing.
        assert!(!face_is_sturdy("minecraft:not_a_block", Face::Up));
    }

    /// Two classes that are neither passable nor floor, and one that is passable
    /// and not floor — the three rows the naive complement gets wrong.
    #[test]
    fn tall_barriers_gates_and_fluids_are_not_the_complement_of_each_other() {
        for fence in ["minecraft:oak_fence", "minecraft:cobblestone_wall"] {
            assert_eq!(collision_class(fence), Collision::TallBarrier, "{fence}");
            assert!(!passes_body(fence) && !supports_body(fence), "{fence}");
        }
        for gate in [
            "minecraft:oak_fence_gate",
            "minecraft:oak_fence_gate[open=false]",
        ] {
            assert_eq!(collision_class(gate), Collision::OpensByHand, "{gate}");
            assert!(passes_body(gate) && !supports_body(gate), "{gate}");
        }
        for fluid in [
            "minecraft:water",
            "water[level=3]",
            "minecraft:lava",
            "lava",
        ] {
            assert_eq!(collision_class(fluid), Collision::Fluid, "{fluid}");
            assert!(!passes_body(fluid) && !supports_body(fluid), "{fluid}");
        }
        // A big dripleaf's leaf stops a body and tips it off: neither.
        for tilt in ["none", "unstable", "partial", "full"] {
            let leaf =
                format!("minecraft:big_dripleaf[facing=north,tilt={tilt},waterlogged=false]");
            assert_eq!(collision_class(&leaf), Collision::Tips, "{leaf}");
            assert!(!passes_body(&leaf) && !supports_body(&leaf), "{leaf}");
        }
        assert_eq!(collision_class("minecraft:big_dripleaf"), Collision::Tips);
        // A waterlogged block is its host block, and a body stands on it.
        let stair = "minecraft:oak_stairs[facing=north,waterlogged=true]";
        assert_eq!(collision_class(stair), Collision::FullCube);
        assert!(supports_body(stair));
    }

    /// State sensitivity: the same block id, two collision boxes. A model that
    /// dropped the state would answer one of each pair wrong.
    #[test]
    fn the_state_decides_the_height() {
        let cases: &[(&str, u8)] = &[
            ("minecraft:oak_slab", 8),
            ("minecraft:oak_slab[type=bottom]", 8),
            ("minecraft:oak_slab[type=top]", 16),
            ("minecraft:oak_slab[type=double]", 16),
            ("minecraft:snow", 0),
            ("minecraft:snow[layers=1]", 0),
            ("minecraft:snow[layers=5]", 8),
            ("minecraft:snow[layers=8]", 14),
            ("minecraft:red_carpet", 1),
            ("minecraft:moss_carpet", 1),
            ("minecraft:pale_moss_carpet", 0),
            ("minecraft:pale_moss_carpet[bottom=true]", 1),
            ("minecraft:dirt_path", 15),
            ("minecraft:farmland", 15),
            ("minecraft:stone", 16),
        ];
        for &(name, want) in cases {
            assert_eq!(collision_top_16(name), want, "{name}");
        }
        assert_eq!(
            floor_top_16("minecraft:oak_slab[type=bottom]"),
            Some(8),
            "a bottom slab is a floor at half height, not a full cube"
        );
        assert_eq!(
            floor_top_16("minecraft:snow[layers=5]"),
            Some(8),
            "a five-layer drift is a floor at half height"
        );
        assert_eq!(
            floor_top_16("minecraft:torch"),
            None,
            "nothing stands on a torch, so it has no floor height to read"
        );
    }

    /// A block whose name merely contains a class's name is not in that class.
    #[test]
    fn a_name_that_contains_a_class_is_not_in_it() {
        for id in [
            "minecraft:water_cauldron",
            "minecraft:lava_cauldron",
            "minecraft:torchflower",
            "minecraft:white_candle_cake",
        ] {
            assert!(!is_fluid(id), "{id}");
        }
        // `torchflower` is a plant with an empty collision box; it reaches that
        // answer through the plant class, not through the `_torch` suffix.
        assert!(is_no_collision_plant("torchflower"));
        assert!(!is_no_collision_fixture("torchflower"));
        // A candle CAKE is a cake: the jar's 14/16 cake box, not a 6/16 candle.
        assert_eq!(
            collision_class("minecraft:white_candle_cake"),
            Collision::PartialFloor(14)
        );
    }

    /// **The hurting-block set is the set spec-0062 §3 names, and it is spelled
    /// in ids the pinned game has** (spec-0062 criterion 2).
    ///
    /// Three assertions, and the third is the one that pins the table rather
    /// than restating it: every row resolves in the 1.21.11 block registry, so a
    /// typo or a renamed id is a red here instead of a `shown_by` nobody can
    /// satisfy. The denominator is stated because a list that silently lost a
    /// row would otherwise pass every membership assertion it still had.
    #[test]
    fn the_hurting_block_set_is_the_blocks_vanilla_hurts_with() {
        let named = [
            "minecraft:lava",
            "minecraft:fire",
            "minecraft:soul_fire",
            "minecraft:magma_block",
            "minecraft:cactus",
            "minecraft:sweet_berry_bush",
            "minecraft:wither_rose",
            "minecraft:pointed_dripstone",
            "minecraft:campfire",
            "minecraft:soul_campfire",
            "minecraft:powder_snow",
        ];
        assert_eq!(
            HURTING_BLOCKS_1_21_11.len(),
            named.len(),
            "the hurting-block table and spec-0062 §3 disagree about how many blocks vanilla \
             hurts a body with"
        );
        for id in named {
            assert!(hurts_body(id), "{id} is a block vanilla hurts a body with");
            // The bare spelling and a state suffix are the same block.
            assert!(hurts_body(bare_id(id)), "{id}, bare");
        }
        assert!(hurts_body("minecraft:campfire[lit=true]"));
        // The floor a player reads as safe, whatever a declaration claims.
        for id in [
            "minecraft:stone",
            "minecraft:air",
            "minecraft:oak_planks",
            "minecraft:water",
        ] {
            assert!(!hurts_body(id), "{id} shows a player nothing");
        }
        let registry = crate::blocks::BlockRegistry::v1_21_11();
        for id in HURTING_BLOCKS_1_21_11 {
            assert!(
                registry.properties(id).is_some(),
                "{id} is not a block of the pinned 1.21.11 registry"
            );
        }
        assert!(
            HURTING_BLOCKS_1_21_11.windows(2).all(|w| w[0] < w[1]),
            "the hurting-block table is not sorted, so its printed set is not deterministic"
        );
    }

    /// A lantern is two stacked boxes, not a cube: its cap tops out at 9/16
    /// standing and 10/16 hanging, for every lantern the pinned version has, and
    /// the full-cube lanterns that only share the name stay full cubes.
    #[test]
    fn a_lantern_is_a_partial_floor() {
        for id in [
            "minecraft:lantern",
            "minecraft:soul_lantern",
            "minecraft:copper_lantern",
            "minecraft:waxed_oxidized_copper_lantern",
        ] {
            assert!(!passes_body(id), "{id} still stops a body");
            assert_eq!(collision_top_16(id), 9, "{id}");
            assert_eq!(collision_class(id), Collision::PartialFloor(9), "{id}");
            assert_eq!(
                collision_top_16(&format!("{id}[hanging=true,waterlogged=false]")),
                10,
                "{id}"
            );
        }
        for id in ["minecraft:sea_lantern", "minecraft:jack_o_lantern"] {
            assert_eq!(collision_top_16(id), FULL_HEIGHT_16, "{id}");
        }
    }

    /// **A body stands on an upward dripstone tip 11/16 into its cell**, where
    /// the pinned jar's collision box tops out
    /// (`collision-tops-1.21.11.tsv`: `thickness=tip,vertical_direction=up`
    /// is `0..11`). The default state is that tip. Every other thickness, and a
    /// tip hanging down, reaches the cell top and stays a full height.
    #[test]
    fn a_dripstone_tip_is_a_partial_floor() {
        for id in [
            "minecraft:pointed_dripstone",
            "minecraft:pointed_dripstone[thickness=tip,vertical_direction=up]",
            "pointed_dripstone[thickness=tip,vertical_direction=up,waterlogged=true]",
        ] {
            assert_eq!(collision_top_16(id), 11, "{id}");
            assert_eq!(collision_class(id), Collision::PartialFloor(11), "{id}");
            assert!(!passes_body(id), "{id} still stops a body");
        }
        for id in [
            "minecraft:pointed_dripstone[thickness=tip,vertical_direction=down]",
            "minecraft:pointed_dripstone[thickness=base,vertical_direction=up]",
            "minecraft:pointed_dripstone[thickness=frustum,vertical_direction=up]",
            "minecraft:pointed_dripstone[thickness=middle,vertical_direction=up]",
            "minecraft:pointed_dripstone[thickness=tip_merge,vertical_direction=up]",
        ] {
            assert_eq!(collision_top_16(id), FULL_HEIGHT_16, "{id}");
        }
    }

    /// **Every height this module answers is the pinned jar's, and every one
    /// that is not is on this list with its direction.**
    ///
    /// Over every row of the measured table (each a blockstate class the jar's
    /// `getCollisionShape` answers one way), [`collision_top_16`] equals the
    /// measured top (0 for an empty box, a fraction rounded up), or the row is
    /// one of the classes below. The first four over-block, the direction this
    /// module's errors may run; the last admits a step the game refuses.
    #[test]
    fn every_height_is_the_jars_or_a_named_difference() {
        let mut judged = 0usize;
        let mut exact = 0usize;
        let mut bad: Vec<String> = Vec::new();
        let mut named: std::collections::BTreeMap<&str, usize> = Default::default();
        for (id, rows) in measured_rows() {
            for (props, extent) in rows {
                let state = if props.is_empty() {
                    id.clone()
                } else {
                    let kv: Vec<String> = props.iter().map(|(k, v)| format!("{k}={v}")).collect();
                    format!("{id}[{}]", kv.join(","))
                };
                judged += 1;
                let e = i32::from(collision_top_16(&state));
                let top = extent.span.map_or(0, |(_, hi)| {
                    let den = hi.den as i32;
                    (hi.num + den - 1).div_euclid(den)
                });
                if e == top {
                    exact += 1;
                    continue;
                }
                let why = if e == 16 && is_fluid(&state) {
                    "a fluid, which its class answers first"
                } else if e == 16 && extent.span.is_none() && is_empty_and_shut(&state) {
                    if opens_by_hand(&state) {
                        "a gate standing open, which its class answers first"
                    } else {
                        "empty, kept shut"
                    }
                } else if e == 16 && top == 24 && is_tall_barrier(&state) {
                    "a fence or a wall, which its class answers first"
                } else if e == 16 && hurts_body(&state) {
                    "a block that hurts, kept a wall"
                } else if e == 16 && id == "minecraft:piston_head" && top == 20 {
                    "a piston's arm in the cell over it"
                } else if e == 16 && top == 24 && id.ends_with("_fence_gate") {
                    "a shut fence gate, which its class answers first"
                } else if e == 16 && id.ends_with("_trapdoor") {
                    "a trapdoor, whose leaf answers for it"
                } else if e == 0 && id.ends_with("_wall_hanging_sign") && top == 16 {
                    "ADMITS: a hanging sign's bracket, 14..16, read as empty"
                } else {
                    bad.push(format!("{state}: module {e}, jar {:?}", extent.span));
                    continue;
                };
                *named.entry(why).or_default() += 1;
            }
        }
        assert!(judged > 5000, "the table bound {judged} row(s)");
        assert!(
            bad.is_empty(),
            "{} of {judged} row(s) disagree and are named by nothing: {bad:#?}",
            bad.len()
        );
        assert_eq!(
            named.get("ADMITS: a hanging sign's bracket, 14..16, read as empty"),
            Some(&12),
            "{named:#?}"
        );
        eprintln!("collision heights: {judged} measured row(s), {exact} exact; {named:#?}");
    }

    /// **A plant with no box is no wall**, on the pinned jar's word and not on
    /// a list of ids: a coral fan on a stair, moss hanging in a doorway. The
    /// empty boxes a walk is never routed through stay shut.
    #[test]
    fn an_empty_box_is_passed_unless_it_is_kept_shut() {
        for name in [
            "minecraft:dead_brain_coral_fan[waterlogged=false]",
            "minecraft:dead_tube_coral_wall_fan[facing=north,waterlogged=false]",
            "minecraft:dead_horn_coral[waterlogged=false]",
            "minecraft:pale_hanging_moss[tip=true]",
            "minecraft:resin_clump[north=true]",
            "minecraft:open_eyeblossom",
            "minecraft:cactus_flower",
            "minecraft:frogspawn",
            "minecraft:big_dripleaf_stem[facing=north,waterlogged=false]",
        ] {
            assert_eq!(collision_class(name), Collision::Thin(0), "{name}");
        }
        for name in [
            "minecraft:dead_brain_coral_block",
            "minecraft:fire",
            "minecraft:powder_snow",
            "minecraft:end_gateway",
        ] {
            assert!(!passes_body(name), "{name}");
        }
    }

    /// **The redstone table reads the jar** (spec-0100 §4.2): every spot check the
    /// spec names, and one row per pinned block. A missing row answers `true` to
    /// every question (spec-0146 §2), so `stone` reading no signal and being no
    /// source is what proves the table is read at all.
    #[test]
    fn the_redstone_table_reads_the_jar() {
        for id in [
            "minecraft:oak_door",
            "minecraft:iron_door",
            "minecraft:rail",
            "minecraft:bell",
            "minecraft:redstone_lamp",
            "minecraft:copper_bulb",
            "minecraft:big_dripleaf",
            "minecraft:calibrated_sculk_sensor",
        ] {
            assert!(redstone_reader(id), "{id} reads a signal");
        }
        for id in [
            "minecraft:stone",
            "minecraft:lever",
            "minecraft:stone_pressure_plate",
            "minecraft:sculk_sensor",
            "minecraft:sculk_shrieker",
            "minecraft:sculk_catalyst",
        ] {
            assert!(!redstone_reader(id), "{id} reads no signal");
        }
        for id in [
            "minecraft:lever",
            "minecraft:sculk_sensor",
            "minecraft:lightning_rod",
        ] {
            assert!(redstone_source(id), "{id} is a source");
        }
        assert!(!redstone_source("minecraft:stone"));
        assert_eq!(
            redstone_row("minecraft:stone").map(|r| r.conductor),
            Some(Conductor::Shape)
        );
        assert_eq!(
            redstone_row("minecraft:glass").map(|r| r.conductor),
            Some(Conductor::Never)
        );
        assert!(redstone_conductor("minecraft:stone"));
        assert!(!redstone_conductor("minecraft:glass"));
        // `shape` is read per state: a bottom slab does not conduct, a double does.
        assert!(!redstone_conductor("minecraft:stone_slab[type=bottom]"));
        assert!(redstone_conductor("minecraft:stone_slab[type=double]"));
        assert!(!redstone_reader("minecraft:stone"));
        assert!(redstone_row("minecraft:not_a_block").is_none());
        let registry = crate::blocks::BlockRegistry::v1_21_11().len();
        eprintln!(
            "redstone table: {} row(s) against {registry} pinned block id(s)",
            redstone_row_count()
        );
        assert_eq!(
            redstone_row_count(),
            registry,
            "one row per pinned block id"
        );
    }

    /// **An id no table holds is the most adverse block** (spec-0146 §2, §6): an
    /// origin, a conductor, a reader that reads above, and set by every input of
    /// a player. The pinned registry admits no such id, so this is the only
    /// place the answer binds.
    #[test]
    fn an_unmeasured_id_is_the_most_adverse_block() {
        for id in [
            "minecraft:not_a_block",
            "other:lever",
            "not_a_block[power=0]",
        ] {
            assert!(redstone_row(id).is_none(), "{id} is in no table");
            assert!(redstone_source(id), "{id}: a source");
            assert!(redstone_origin(id), "{id}: an origin");
            assert!(!redstone_relay_at_rest(id), "{id}: no relay at rest");
            assert!(redstone_conductor(id), "{id}: a conductor");
            assert!(redstone_reader(id), "{id}: a reader");
            assert!(redstone_reads_above(id), "{id}: a reader that reads above");
            assert_eq!(block_set_by(id), SetBy::ALL, "{id}: every input");
            for input in PlayerInput::ALL {
                assert!(block_set_by(id).contains(input), "{id}: {input:?}");
                assert_eq!(
                    block_sets(id, input),
                    InputSets::Unread,
                    "{id}: {input:?} unread"
                );
            }
            let me = block_self(id);
            assert_eq!(me.flows, Some(FlowsIn::Every), "{id}: flows in every state");
            assert!(
                me.falls && me.breaks && me.unread,
                "{id}: falls, breaks, unread"
            );
            assert_eq!(block_kept(id), Kept::Unread, "{id}: may hold any state");
        }
    }

    /// **Origins and relays** (spec-0146 §2, acceptance criterion 2): wire at
    /// `power=0`, a bare `minecraft:redstone_wire`, and a repeater at
    /// `powered=false` (and bare) are at rest; wire at any other power and a
    /// repeater at `powered=true` are origins; a comparator is an origin in both
    /// states; every other source of the table is an origin in every state.
    #[test]
    fn origins_and_relays() {
        for id in [
            "minecraft:redstone_wire[power=0]",
            "minecraft:redstone_wire",
            "redstone_wire[east=side,power=0,west=side]",
            "minecraft:repeater[powered=false]",
            "minecraft:repeater",
            "minecraft:repeater[delay=4,facing=east,locked=true,powered=false]",
        ] {
            assert!(redstone_source(id), "{id} is a source");
            assert!(!redstone_origin(id), "{id} is at rest");
            assert!(redstone_relay_at_rest(id), "{id} is a relay at rest");
        }
        for p in 1..=15 {
            let id = format!("minecraft:redstone_wire[power={p}]");
            assert!(redstone_origin(&id), "{id} is an origin");
        }
        assert!(redstone_origin("minecraft:repeater[powered=true]"));
        for st in ["[powered=false]", "[powered=true]", ""] {
            let id = format!("minecraft:comparator{st}");
            assert!(redstone_origin(&id), "{id} is an origin in every state");
        }
        let reg = crate::blocks::BlockRegistry::v1_21_11();
        let mut sources = 0;
        let mut relays = Vec::new();
        for id in reg.ids() {
            let row = redstone_row(id).expect("every pinned id has a row");
            if !row.source {
                assert!(!redstone_origin(id), "{id} is no source and no origin");
                assert!(row.relay.is_none(), "{id}: only a source can be a relay");
                continue;
            }
            sources += 1;
            match row.relay {
                Some(_) => relays.push(id),
                None => {
                    assert!(redstone_origin(id), "{id} is an origin");
                    for (k, v) in reg.default_state(id).into_iter().flatten() {
                        let explicit = format!("{id}[{k}={v}]");
                        assert!(redstone_origin(&explicit), "{explicit} is an origin");
                    }
                }
            }
        }
        eprintln!(
            "origins and relays: {sources} source row(s), {} relay(s) {relays:?}, {} origin(s) in every state",
            relays.len(),
            sources - relays.len()
        );
        assert_eq!(relays, ["minecraft:redstone_wire", "minecraft:repeater"]);
    }

    /// **The readers that read above** (spec-0146 §2, R2): a dispenser and a
    /// dropper fire on a signal at the cell above them, a piston extends on one
    /// at a neighbour of the cell above; a door, which asks at its other half, a
    /// trapdoor and a lamp ask at their own cell.
    #[test]
    fn the_readers_that_read_above() {
        let reg = crate::blocks::BlockRegistry::v1_21_11();
        let above: Vec<&str> = reg.ids().filter(|id| redstone_reads_above(id)).collect();
        eprintln!(
            "reads above: {} of {} pinned block id(s): {above:?}",
            above.len(),
            reg.len()
        );
        for id in [
            "minecraft:dispenser",
            "minecraft:dropper",
            "minecraft:piston",
            "minecraft:sticky_piston",
        ] {
            assert!(
                redstone_reader(id) && redstone_reads_above(id),
                "{id} reads above"
            );
        }
        for id in [
            "minecraft:oak_door",
            "minecraft:oak_trapdoor",
            "minecraft:redstone_lamp",
            "minecraft:redstone_wire",
            "minecraft:stone",
        ] {
            assert!(!redstone_reads_above(id), "{id} asks at its own cell");
        }
        for id in &above {
            assert!(redstone_reader(id), "{id} reads above and so reads");
        }
    }

    /// **The block behaviour table is complete** (spec-0146 §6, acceptance
    /// criterion 10): one row per pinned block id, every row parsed.
    #[test]
    fn the_block_behaviour_table_is_complete() {
        let reg = crate::blocks::BlockRegistry::v1_21_11();
        eprintln!(
            "block behaviour table: {} row(s) against {} pinned block id(s); {} set by an input",
            block_behaviour_row_count(),
            reg.len(),
            reg.ids().filter(|id| !block_set_by(id).is_empty()).count()
        );
        assert_eq!(
            block_behaviour_row_count(),
            reg.len(),
            "one row per pinned block id"
        );
        for id in reg.ids() {
            assert!(
                block_behaviour_rows().contains_key(id),
                "{id} has a behaviour row"
            );
        }
        assert!(block_set_by("minecraft:stone").is_empty());
        // Read by id whatever the state, bare or namespaced.
        assert_eq!(
            block_set_by("lever[powered=true]"),
            block_set_by("minecraft:lever")
        );
    }

    /// **The three columns of spec-0148 §6.1 class every block their measures
    /// find**: `sets` names exactly the inputs of `set_by`, each read or
    /// `unread`; `kept` is stated for exactly the readers of the redstone table
    /// (its measure); every `self` cell parses. The counts per column are
    /// printed with their denominators.
    #[test]
    fn the_behaviour_columns_class_every_block_their_measures_find() {
        let reg = crate::blocks::BlockRegistry::v1_21_11();
        let (mut found, mut read, mut unread, mut none) = (0, 0, 0, 0);
        let mut selfs = std::collections::BTreeMap::<&str, usize>::new();
        let (mut readers, mut kept_read, mut kept_unread) = (0, 0, 0);
        for id in reg.ids() {
            let set_by = block_set_by(id);
            if !set_by.is_empty() {
                found += 1;
                let per: Vec<InputSets> = set_by.inputs().map(|i| block_sets(id, i)).collect();
                if per.contains(&InputSets::Unread) {
                    assert!(
                        per.iter().all(|s| *s == InputSets::Unread),
                        "{id}: a class is read whole or not at all"
                    );
                    unread += 1;
                } else {
                    read += 1;
                }
            }
            for input in PlayerInput::ALL {
                if !set_by.contains(input) {
                    assert_eq!(block_sets(id, input), InputSets::Nothing, "{id}: {input:?}");
                } else if block_sets(id, input) == InputSets::Nothing {
                    none += 1;
                }
            }
            let me = block_self(id);
            if me.rests() {
                *selfs.entry("rests").or_default() += 1;
            }
            for (on, name) in [
                (me.flows.is_some(), "flows"),
                (me.falls, "falls"),
                (me.breaks, "breaks"),
                (me.unread, "unread"),
            ] {
                if on {
                    *selfs.entry(name).or_default() += 1;
                }
            }
            let kept = block_kept(id);
            assert_eq!(
                kept != Kept::NotReader,
                redstone_reader(id),
                "{id}: `kept` is stated for exactly the readers"
            );
            if redstone_reader(id) {
                readers += 1;
                if kept == Kept::Unread {
                    kept_unread += 1;
                } else {
                    kept_read += 1;
                }
            }
        }
        eprintln!(
            "behaviour columns over {} pinned block id(s): sets {found} found, {read} read \
             ({none} input(s) set nothing), {unread} unread; self {selfs:?}; kept {readers} \
             reader(s), {kept_read} read, {kept_unread} unread",
            reg.len()
        );
        assert_eq!(found, read + unread);
        assert_eq!(readers, kept_read + kept_unread);
        assert!(
            read > 0 && kept_read > 0,
            "the rows spec-0148 §6.1 enters as read are read"
        );
    }

    /// **`flows` agrees with the collision model's fluids** (spec-0148 §6.1): every
    /// id `collision_class` answers `Fluid` for — a free fluid, or a cell that is
    /// water by nature, a list kept by hand in `is_submerged_by_nature` — flows
    /// in every state, and no other id does. A waterloggable block flows in its
    /// `waterlogged=true` states alone.
    #[test]
    fn flows_agrees_with_the_collision_models_fluids() {
        let reg = crate::blocks::BlockRegistry::v1_21_11();
        let every: Vec<&str> = reg
            .ids()
            .filter(|id| block_self(id).flows == Some(FlowsIn::Every))
            .collect();
        let fluid: Vec<&str> = reg
            .ids()
            .filter(|id| collision_class(id) == Collision::Fluid)
            .collect();
        let logged = reg
            .ids()
            .filter(|id| matches!(block_self(id).flows, Some(FlowsIn::When(..))))
            .count();
        eprintln!(
            "flows compared: {} flow in every state {every:?}; {} fluids by collision {fluid:?}; \
             {logged} flow in some states",
            every.len(),
            fluid.len()
        );
        assert!(!fluid.is_empty());
        assert_eq!(every, fluid);
        for id in reg.ids() {
            if let Some(FlowsIn::When(p, vals)) = block_self(id).flows {
                assert_eq!((p, vals), ("waterlogged", vec!["true"]), "{id}");
            }
        }
        assert!(block_self("minecraft:oak_slab").flows_in("minecraft:oak_slab[waterlogged=true]"));
        assert!(
            !block_self("minecraft:oak_slab").flows_in("minecraft:oak_slab[waterlogged=false]")
        );
    }

    /// **`sets` agrees with the doors a hand opens** (spec-0148 §6.1), a list
    /// made by another method (`doors_by_hand`, from the set types
    /// `docs/reference/doors-by-hand.md` records): each opened by hand has `use`
    /// setting `open` to both values, which stays; the iron door and the iron
    /// trapdoor have no input; each reads a door's state back as kept while it
    /// is unpowered.
    #[test]
    fn sets_agrees_with_the_doors_a_hand_opens() {
        let doors = doors_by_hand();
        eprintln!(
            "doors compared: {} opened by hand, {} held {:?}",
            doors.passable.len(),
            doors.held.len(),
            doors.held
        );
        assert!(doors.passable.len() > 40, "doors, trapdoors and gates");
        for id in &doors.passable {
            let InputSets::Sets(set) = block_sets(id, PlayerInput::Use) else {
                panic!("{id}: `use` is read");
            };
            let open = set
                .iter()
                .find(|s| s.property == "open")
                .unwrap_or_else(|| panic!("{id}: `use` sets `open`"));
            let mut vals = open.values.clone();
            vals.sort_unstable();
            assert_eq!(vals, ["false", "true"], "{id}");
            assert_eq!(open.hold, Hold::Stays, "{id}");
            assert_eq!(block_kept(id), Kept::KeepsWhen("powered", "false"), "{id}");
        }
        assert_eq!(doors.held, ["iron_door", "iron_trapdoor"]);
        for id in &doors.held {
            assert_eq!(block_sets(id, PlayerInput::Use), InputSets::Nothing, "{id}");
            for input in PlayerInput::ALL {
                assert!(
                    !matches!(block_sets(id, input), InputSets::Sets(_)),
                    "{id}: no input sets it"
                );
            }
        }
        assert!(
            block_kept("minecraft:oak_door").keeps("minecraft:oak_door[open=true,powered=false]")
        );
        assert!(
            !block_kept("minecraft:oak_door").keeps("minecraft:oak_door[open=true,powered=true]")
        );
    }

    /// **The lever, the buttons and the plates are read** (spec-0148 §6.1): every
    /// block a hand presses but the bell, and every block a step fires but the
    /// tripwire, has its inputs read, with the hold each states.
    #[test]
    fn the_lever_the_buttons_and_the_plates_are_read() {
        let reg = crate::blocks::BlockRegistry::v1_21_11();
        let pressed: Vec<&str> = reg
            .ids()
            .filter(|id| is_hand_pressed(id) && *id != "minecraft:bell")
            .collect();
        let stepped: Vec<&str> = crate::stepped_blocks()
            .into_iter()
            .filter(|id| *id != "minecraft:tripwire")
            .collect();
        eprintln!(
            "read rows compared: {} pressed by hand, {} stepped",
            pressed.len(),
            stepped.len()
        );
        assert!(pressed.len() > 10 && stepped.len() > 10);
        for id in pressed.iter().chain(&stepped) {
            for input in block_set_by(id).inputs() {
                assert_ne!(
                    block_sets(id, input),
                    InputSets::Unread,
                    "{id}: {input:?} is read"
                );
            }
        }
        let lever = block_sets("minecraft:lever", PlayerInput::Use);
        assert!(
            matches!(&lever, InputSets::Sets(s) if s[0].property == "powered" && s[0].hold == Hold::Stays)
        );
        let stone = block_sets("minecraft:stone_button", PlayerInput::Use);
        assert!(matches!(&stone, InputSets::Sets(s) if s[0].hold == Hold::Lapses(20)));
        assert_eq!(
            block_sets("minecraft:stone_button", PlayerInput::Touch),
            InputSets::Nothing
        );
        let oak = block_sets("minecraft:oak_button", PlayerInput::Use);
        assert!(matches!(&oak, InputSets::Sets(s) if s[0].hold == Hold::Lapses(30)));
        let arrow = block_sets("minecraft:oak_button", PlayerInput::Touch);
        assert!(matches!(&arrow, InputSets::Sets(s) if s[0].by == Some(TouchBy::Arrow)));
        for (id, by) in [
            ("minecraft:oak_pressure_plate", TouchBy::Entity),
            ("minecraft:stone_pressure_plate", TouchBy::Living),
            ("minecraft:light_weighted_pressure_plate", TouchBy::Entity),
        ] {
            let plate = block_sets(id, PlayerInput::Touch);
            assert!(
                matches!(&plate, InputSets::Sets(s) if s[0].hold == Hold::While && s[0].by == Some(by)),
                "{id}: {plate:?}"
            );
        }
    }

    /// **`set_by` agrees with the blocks a hand presses** (spec-0146 §6), a list
    /// made by another method (`is_hand_pressed`, by id and suffix): each has
    /// `use`, except `minecraft:bell`, which rings and sets no state, and whose
    /// row says so.
    #[test]
    fn set_by_agrees_with_the_blocks_a_hand_presses() {
        let reg = crate::blocks::BlockRegistry::v1_21_11();
        let pressed: Vec<&str> = reg.ids().filter(|id| is_hand_pressed(id)).collect();
        eprintln!(
            "hand-pressed blocks compared: {} {pressed:?}",
            pressed.len()
        );
        assert!(
            pressed.len() > 2,
            "the list binds the buttons, the lever and the bell"
        );
        for id in pressed {
            if id == "minecraft:bell" {
                assert!(block_set_by(id).is_empty(), "{id} rings and sets no state");
            } else {
                assert!(
                    block_set_by(id).contains(PlayerInput::Use),
                    "{id} is set by a use"
                );
            }
        }
    }

    /// **`set_by` agrees with the blocks a step fires** (spec-0146 §6):
    /// every block of [`crate::stepped_blocks`] — held equal to the game's
    /// `#pressure_plates` tag plus the tripwire string by its own test — has
    /// `touch`.
    #[test]
    fn set_by_agrees_with_the_blocks_a_step_fires() {
        let stepped = crate::stepped_blocks();
        eprintln!("stepped blocks compared: {} {stepped:?}", stepped.len());
        assert!(
            stepped.contains(&"minecraft:tripwire"),
            "the string is compared"
        );
        for id in stepped {
            assert!(
                block_set_by(id).contains(PlayerInput::Touch),
                "{id} is set by a touch"
            );
        }
    }

    /// **`set_by` agrees with the target** (spec-0146 §6): a projectile sets
    /// `minecraft:target` (`TargetBlock.onProjectileHit`).
    #[test]
    fn set_by_agrees_with_the_target() {
        eprintln!("target compared: minecraft:target");
        assert!(block_set_by("minecraft:target").contains(PlayerInput::Shot));
    }

    /// **The redstone table agrees with the Minecraft Wiki** — the second method,
    /// sharing nothing with the dumper's reflection and bytecode read. Each row
    /// below is compared against the wording of the wiki's *Conductivity* page
    /// (<https://minecraft.wiki/w/Conductivity>) and the navbox of its
    /// *Mechanism* page (<https://minecraft.wiki/w/Mechanism>):
    ///
    /// - conductive: "Stone" (listed); "most conductive blocks are full solid
    ///   blocks with the exception of soul sand and mud" — the two `always` rows;
    /// - non-conductive: "Glass", "Leaves", "Glowstone", "Ice", "TNT",
    ///   "Observer", "Piston", "Block of redstone", "Copper bulb" (listed); the
    ///   page also says "Blocks of redstone, observers, and pistons are full
    ///   solid blocks … but are non-conductive";
    /// - power emission (navbox): block of redstone, buttons, daylight detector,
    ///   detector rail, jukebox, lectern, lever, lightning rod, observer,
    ///   pressure plates, comparator, redstone torch, sculk sensor, target,
    ///   trapped chest, tripwire hook;
    /// - mechanisms (navbox): bell, big dripleaf, copper bulb, doors, fence gate,
    ///   head, note block, redstone lamp, shelf, TNT, trapdoors, crafter,
    ///   dispenser, dropper, hopper, piston, activator and powered rails. The
    ///   navbox's "misc." group also lists the armor stand and the creaking
    ///   heart, neither of which reacts to power (an entity, and a block that
    ///   only emits a comparator signal); the table's `false` for
    ///   `creaking_heart` is the one row compared that disagrees with the
    ///   group's wording, and the group is not a claim that it reads power.
    #[test]
    fn the_redstone_table_agrees_with_the_wiki() {
        for id in ["stone", "soul_sand", "mud"] {
            assert!(redstone_conductor(id), "wiki: {id} is conductive");
        }
        assert_eq!(
            redstone_row("soul_sand").map(|r| r.conductor),
            Some(Conductor::Always)
        );
        assert_eq!(
            redstone_row("mud").map(|r| r.conductor),
            Some(Conductor::Always)
        );
        for id in [
            "glass",
            "oak_leaves",
            "glowstone",
            "ice",
            "tnt",
            "observer",
            "piston",
            "redstone_block",
            "copper_bulb",
        ] {
            assert!(!redstone_conductor(id), "wiki: {id} is non-conductive");
        }
        for id in [
            "redstone_block",
            "oak_button",
            "daylight_detector",
            "detector_rail",
            "jukebox",
            "lectern",
            "lever",
            "lightning_rod",
            "observer",
            "stone_pressure_plate",
            "comparator",
            "redstone_torch",
            "sculk_sensor",
            "target",
            "trapped_chest",
            "tripwire_hook",
        ] {
            assert!(redstone_source(id), "wiki power emission: {id}");
        }
        for id in [
            "bell",
            "big_dripleaf",
            "copper_bulb",
            "oak_door",
            "iron_door",
            "copper_door",
            "oak_fence_gate",
            "creeper_head",
            "note_block",
            "redstone_lamp",
            "oak_shelf",
            "tnt",
            "oak_trapdoor",
            "iron_trapdoor",
            "crafter",
            "dispenser",
            "dropper",
            "hopper",
            "piston",
            "activator_rail",
            "powered_rail",
        ] {
            assert!(redstone_reader(id), "wiki mechanism: {id}");
        }
        assert!(!redstone_reader("creaking_heart"));
    }

    /// What a use leaves alone, per reading of the `sets` column: the
    /// properties it sets go, an unread use keeps the id, one that sets
    /// nothing keeps the state.
    #[test]
    fn a_used_block_keeps_what_the_use_does_not_set() {
        let under = |b: &str| state_kept_under(b, [PlayerInput::Use]);
        for (block, kept) in [
            (
                "minecraft:oak_trapdoor[facing=east,half=top,open=true,powered=false,waterlogged=false]",
                "minecraft:oak_trapdoor[facing=east,half=top,powered=false,waterlogged=false]",
            ),
            (
                "minecraft:oak_fence_gate[facing=south,in_wall=false,open=false,powered=false]",
                "minecraft:oak_fence_gate[in_wall=false,powered=false]",
            ),
            (
                "minecraft:lever[face=wall,facing=west,powered=false]",
                "minecraft:lever[face=wall,facing=west]",
            ),
            (
                "minecraft:oak_trapdoor[open=true]",
                "minecraft:oak_trapdoor",
            ),
            ("minecraft:cake[bites=0]", "minecraft:cake"),
            (
                "minecraft:iron_door[half=lower,open=false]",
                "minecraft:iron_door[half=lower,open=false]",
            ),
            ("minecraft:stone", "minecraft:stone"),
        ] {
            assert_eq!(under(block), kept, "{block}");
        }
        let lever = "minecraft:lever[face=wall,facing=west,powered=false]";
        assert_eq!(state_kept_under(lever, []), lever);
        assert_eq!(state_kept_under(lever, [PlayerInput::Touch]), lever);
    }

    /// **The sculk blocks are half floors** (spec-0100 §2.1): the three 8/16
    /// blocks are a bottom slab to the nav model and the catalyst a full cube,
    /// read from the measured collision table.
    #[test]
    fn the_sculk_blocks_are_half_floors() {
        for id in [
            "minecraft:sculk_sensor",
            "minecraft:calibrated_sculk_sensor",
            "minecraft:sculk_shrieker",
        ] {
            assert_eq!(collision_class(id), Collision::PartialFloor(8), "{id}");
        }
        assert_eq!(
            collision_class("minecraft:sculk_catalyst"),
            Collision::FullCube
        );
        assert_eq!(
            collision_class("minecraft:stone_slab[type=bottom]"),
            collision_class("minecraft:sculk_sensor"),
            "a sensor is a bottom slab to a body"
        );
    }

    /// The barriers a hand opens: every fence gate, door and trapdoor except the
    /// two iron ones.
    #[test]
    fn the_player_opens_wood_and_copper_and_not_iron() {
        for id in [
            "minecraft:oak_fence_gate[open=false]",
            "minecraft:spruce_door[half=lower]",
            "minecraft:copper_door",
            "minecraft:dark_oak_trapdoor",
            "minecraft:waxed_copper_trapdoor",
        ] {
            assert!(opens_by_hand(id), "{id}");
        }
        for id in [
            "minecraft:iron_door",
            "minecraft:iron_trapdoor",
            "minecraft:oak_fence",
            "minecraft:iron_bars",
            "minecraft:stone",
        ] {
            assert!(!opens_by_hand(id), "{id}");
        }
    }

    /// The passable set is the registry's door family minus the two iron ones,
    /// counted from the registry itself rather than from a number written here
    /// (spec-0123 criterion 17), and the binding line states it.
    /// Every leaf the registry's door family can stand as has an ordinal of
    /// its own.
    #[test]
    fn a_leaf_ordinal_names_one_leaf() {
        let d = doors_by_hand();
        let mut seen: std::collections::BTreeMap<u16, Leaf> = std::collections::BTreeMap::new();
        let mut leaves = 0;
        for id in d.passable.iter().chain(d.held.iter()) {
            for facing in ["north", "south", "west", "east"] {
                for axis in ["half=top", "half=bottom", "hinge=left", "hinge=right"] {
                    for open in [false, true] {
                        let name = format!("minecraft:{id}[facing={facing},{axis},open={open}]");
                        let Some(l) = leaf(&name) else {
                            continue;
                        };
                        leaves += 1;
                        if let Some(other) = seen.insert(l.ordinal(), l) {
                            assert_eq!(other, l, "{name} shares an ordinal");
                        }
                    }
                }
            }
        }
        assert!(leaves > 0, "no leaf read");
        assert!(seen.len() > 1, "{} distinct leaves", seen.len());
    }

    #[test]
    fn doors_by_hand_is_the_registry_less_the_two_iron_ones() {
        let family = crate::blocks::BlockRegistry::v1_21_11()
            .ids()
            .map(bare_id)
            .filter(|id| {
                id.ends_with("_door") || id.ends_with("_trapdoor") || id.ends_with("_fence_gate")
            })
            .count();
        let doors = doors_by_hand();
        assert!(
            family > 2,
            "the registry names {family} door-family block(s)"
        );
        assert_eq!(doors.passable.len(), family - 2);
        assert_eq!(doors.held, vec!["iron_door", "iron_trapdoor"]);
        assert_eq!(
            doors.line(),
            format!("doors by hand: {} block(s) passable, 2 held", family - 2)
        );
        for id in &doors.passable {
            let closed = format!("minecraft:{id}[open=false]");
            assert!(passes_body(&closed), "{closed} is passed by a body");
        }
        for id in [
            "minecraft:iron_door",
            "minecraft:iron_door[open=true]",
            "minecraft:iron_trapdoor[half=top]",
        ] {
            assert!(!opens_by_hand(id), "{id}");
            assert_ne!(collision_class(id), Collision::OpensByHand, "{id}");
        }
        for id in [
            "minecraft:oak_door[half=lower,open=false]",
            "minecraft:oak_door[half=upper,open=true]",
            "minecraft:oak_trapdoor[half=top,open=false]",
            "minecraft:oak_trapdoor[half=bottom,open=true]",
        ] {
            assert!(passes_body(id) && !supports_body(id), "{id}");
        }
    }

    /// The footprint table reads the jar: a bar with no connection is a
    /// 2x2-sixteenth post at the cell centre, an arm adds a 2-sixteenth strip to
    /// its face, and a closed iron trapdoor of either half covers the cell.
    #[test]
    fn the_footprint_table_reads_the_jar() {
        let post = {
            let mut f = EMPTY_FOOTPRINT;
            f[7] = 0x0180;
            f[8] = 0x0180;
            f
        };
        assert_eq!(
            pinned_row(
                footprint_rows(),
                "minecraft:iron_bars[east=false,north=false,south=false,west=false]"
            ),
            Some(&post)
        );
        // Whatever arms the bytes carry, the server re-derives them: the post.
        assert_eq!(
            server_footprint("minecraft:iron_bars[east=true,north=true,south=true,west=true]"),
            post
        );
        assert_eq!(server_footprint("minecraft:glass_pane"), post);
        for half in ["top", "bottom"] {
            let lid = format!("minecraft:iron_trapdoor[facing=north,half={half},open=false]");
            assert!(footprint_is_full(&lid), "{lid}");
        }
        assert!(!footprint_is_full(
            "minecraft:iron_trapdoor[facing=north,open=true]"
        ));
        assert!(footprint_is_full("minecraft:stone"));
        assert_eq!(server_footprint("minecraft:air"), EMPTY_FOOTPRINT);
        assert_eq!(body_side_16(), 10);
    }

    /// A floor of bars over a drop lets a body through between its posts; one
    /// bar set in solid ground does not, and nor does a closed iron trapdoor.
    #[test]
    fn a_body_falls_between_bars_and_not_through_a_trapdoor() {
        let bar = server_footprint("minecraft:iron_bars");
        let stone = FULL_FOOTPRINT;
        // The north-west cell of a 2x2 hatch of bars in a stone floor.
        let hatch = [[stone, stone, stone], [stone, bar, bar], [stone, bar, bar]];
        let shaft = [
            [stone, stone, stone],
            [stone, EMPTY_FOOTPRINT, EMPTY_FOOTPRINT],
            [stone, EMPTY_FOOTPRINT, EMPTY_FOOTPRINT],
        ];
        assert!(body_falls_through(&hatch, &shaft));
        // The same hatch laid on solid ground: nothing to fall into.
        assert!(!body_falls_through(&hatch, &[[stone; 3]; 3]));
        // One cell of bars in a stone floor.
        let lone = [[stone; 3], [stone, bar, stone], [stone; 3]];
        let hole = [[stone; 3], [stone, EMPTY_FOOTPRINT, stone], [stone; 3]];
        assert!(!body_falls_through(&lone, &hole));
        // A lone post standing in a room over a one-cell hole (a grating): a
        // body over it that clears the post is over the floor beside the hole.
        let room = [
            [EMPTY_FOOTPRINT; 3],
            [EMPTY_FOOTPRINT, bar, EMPTY_FOOTPRINT],
            [EMPTY_FOOTPRINT; 3],
        ];
        assert!(!body_falls_through(&room, &hole));
        // A 2x1 row read at its posts leaves 14 sixteenths between them along x
        // and the whole cell along z: a body fits. The server joins those posts
        // with arms that close the gap, so this is the reading that reports a
        // gap the server closes — the direction `server_footprint` is taken in.
        let row = [[stone; 3], [stone, bar, bar], [stone; 3]];
        let trench = [
            [stone; 3],
            [stone, EMPTY_FOOTPRINT, EMPTY_FOOTPRINT],
            [stone; 3],
        ];
        assert!(body_falls_through(&row, &trench));
        let lid = server_footprint("minecraft:iron_trapdoor[half=top,open=false]");
        let shut = [[stone, stone, stone], [stone, lid, lid], [stone, lid, lid]];
        assert!(!body_falls_through(&shut, &shaft));
        // A bar beside an open shaft: a body over its edge is over the shaft.
        let edge = [[stone; 3], [EMPTY_FOOTPRINT, bar, stone], [stone; 3]];
        let pit = [
            [stone; 3],
            [EMPTY_FOOTPRINT, EMPTY_FOOTPRINT, stone],
            [stone; 3],
        ];
        assert!(body_falls_through(&edge, &pit));
    }

    /// The palette holds every footprint the server answers for every state of
    /// the pinned table, and nothing twice.
    #[test]
    fn the_footprint_palette_holds_every_server_footprint() {
        let palette = server_footprint_palette();
        assert!(
            palette.windows(2).all(|w| w[0] < w[1]),
            "sorted, no repeats"
        );
        let mut states = 0usize;
        for (id, rows) in footprint_rows() {
            for (props, _) in rows {
                let name = if props.is_empty() {
                    id.clone()
                } else {
                    let p: Vec<String> = props.iter().map(|(k, v)| format!("{k}={v}")).collect();
                    format!("{id}[{}]", p.join(","))
                };
                let fp = server_footprint(&name);
                assert!(server_footprint_index(&fp).is_some(), "{name}");
                states += 1;
            }
        }
        assert!(states > 1000, "the table binds: {states} state(s)");
        assert!(server_footprint_index(&server_footprint("minecraft:iron_bars")).is_some());
        assert!(server_footprint_index(&FULL_FOOTPRINT).is_some());
        assert!(
            palette.len() < 1 << 16,
            "a footprint's index fits sixteen bits: {}",
            palette.len()
        );
    }

    /// **An open leaf's panel is the footprint the server gives its state.**
    /// The reach graph's simulator holds an open door's or trapdoor's cell as
    /// [`panel_footprint`] of the leaf's panel face, so the face [`leaf`] reads
    /// and the box the jar's footprint table holds are one answer: for every
    /// open door and trapdoor state of the pinned registry, the two agree, and
    /// the panel is a footprint the palette indexes. Stated with its
    /// denominator.
    #[test]
    fn an_open_leafs_panel_is_the_servers_footprint() {
        let ids: Vec<&str> = crate::blocks::BlockRegistry::v1_21_11()
            .ids()
            .filter(|id| bare_id(id).ends_with("_trapdoor") || bare_id(id).ends_with("_door"))
            .collect();
        let mut asked = 0;
        for id in &ids {
            let door = bare_id(id).ends_with("_door");
            for facing in Face::HORIZONTAL {
                for third in if door {
                    ["left", "right"]
                } else {
                    ["top", "bottom"]
                } {
                    let name = if door {
                        format!(
                            "{id}[facing={},half=lower,hinge={third},open=true]",
                            facing.name()
                        )
                    } else {
                        format!("{id}[facing={},half={third},open=true]", facing.name())
                    };
                    let l = leaf(&name).unwrap_or_else(|| panic!("{name}: no leaf"));
                    let fp = panel_footprint(l.panel);
                    assert_eq!(server_footprint(&name), fp, "{name}");
                    assert!(server_footprint_index(&fp).is_some(), "{name}");
                    asked += 1;
                }
            }
        }
        assert!(
            ids.len() > 21,
            "the pinned registry's doors and trapdoors: {}",
            ids.len()
        );
        assert_eq!(asked, ids.len() * 8);
    }

    /// **A trapdoor's shape is the jar's, per state.** Every trapdoor the pinned
    /// registry holds, in every `facing`, `half` and `open`, reads a [`Leaf`]
    /// out of the two measured tables, and what they say is one rule: the open
    /// panel stands against the face opposite `facing`, the closed plate is at
    /// the top for `half=top` and at the bottom otherwise. Stated with its
    /// denominator, so a table that lost a row reds here.
    #[test]
    fn a_trapdoor_reads_its_shape_from_the_jar() {
        let ids: Vec<&str> = crate::blocks::BlockRegistry::v1_21_11()
            .ids()
            .filter(|id| bare_id(id).ends_with("_trapdoor"))
            .collect();
        assert_eq!(ids.len(), 21, "the pinned registry's trapdoors");
        let mut read = 0;
        for id in &ids {
            for facing in Face::HORIZONTAL {
                for half in ["top", "bottom"] {
                    for open in [false, true] {
                        let name =
                            format!("{id}[facing={},half={half},open={open}]", facing.name());
                        let h = leaf(&name).unwrap_or_else(|| panic!("{name}: no leaf"));
                        assert_eq!(h.panel, facing.opposite(), "{name}");
                        assert_eq!(h.shut, Shut::Plate { top: half == "top" }, "{name}");
                        assert_eq!(h.block, bare_id(id), "{name}");
                        assert_eq!(h.open, open, "{name}");
                        assert_eq!(h.by_hand, opens_by_hand(id), "{name}");
                        read += 1;
                    }
                }
            }
        }
        assert_eq!(read, 21 * 16);
        assert_eq!(leaf("minecraft:oak_fence_gate"), None);
        assert_eq!(leaf("minecraft:stone"), None);
    }

    /// **Both states of a hatch over a stair stop the climb** — the shape of
    /// the trap, in eightieths of the hatch cell's floor. A body on the tread
    /// one course under the hatch (feet at -80) stepping up under it onto the
    /// top tread (feet at 0) sweeps -80..144: the open panel of a hatch turned
    /// ACROSS the climb stands on the face it crosses, and the closed top plate
    /// (65..80) is in the band. Turned ALONG the climb, the open panel is on a
    /// side face and the body opens it and passes. A body whose head only
    /// reaches into the cell (feet at -80, head at 64) passes under the closed
    /// plate, which is the 1/80 the pinned shapes leave.
    #[test]
    fn a_hatch_turned_across_the_climb_shuts_it_in_both_states() {
        let across = leaf("minecraft:oak_trapdoor[facing=north,half=top,open=false]").unwrap();
        assert!(across.stops_crossing(Face::South, -80, 144, true, false));
        let along = leaf("minecraft:oak_trapdoor[facing=east,half=top,open=false]").unwrap();
        assert!(!along.stops_crossing(Face::South, -80, 144, true, false));
        assert!(along.stops_crossing(Face::West, -80, 144, true, false));
        // Under the closed plate, a body standing below passes.
        assert!(!across.stops_crossing(Face::South, -80, 64, true, false));
        // A hatch nobody may use is judged in its own state.
        assert!(across.stops_crossing(Face::South, -80, 144, false, false));
        assert!(!across.stops_crossing(Face::South, -80, 64, false, false));
        let open_iron = leaf("minecraft:iron_trapdoor[facing=north,half=top,open=true]").unwrap();
        assert!(open_iron.stops_crossing(Face::South, 0, 144, true, false));
        assert!(!open_iron.stops_crossing(Face::North, 0, 144, true, false));
        // A closed bottom plate is stepped over.
        let low = leaf("minecraft:oak_trapdoor[facing=north,half=bottom,open=false]").unwrap();
        assert!(!low.stops_crossing(Face::North, 0, 144, false, false));
    }
    /// **A door's leaf is the jar's, per state** (`docs/reference/doors-by-hand.md`,
    /// *A leaf's shape*). Every door the pinned registry holds, in every
    /// `facing`, `hinge`, `half` and `open`, reads a [`Leaf`] out of the two
    /// measured tables, and what they say is one rule: shut, the panel stands
    /// against the face opposite `facing`; open, against the face opposite
    /// `facing` turned clockwise for `hinge=left` and counter-clockwise for
    /// `hinge=right` (`DoorBlock.getShape`); `half` moves nothing. Stated with
    /// its denominator, so a table that lost a row reds here.
    #[test]
    fn a_door_reads_its_leaf_from_the_jar() {
        let ids: Vec<&str> = crate::blocks::BlockRegistry::v1_21_11()
            .ids()
            .filter(|id| {
                let bare = bare_id(id);
                bare.ends_with("_door") && !bare.ends_with("_trapdoor")
            })
            .collect();
        assert_eq!(ids.len(), 21, "the pinned registry's doors");
        let cw = |f: Face| match f {
            Face::North => Face::East,
            Face::East => Face::South,
            Face::South => Face::West,
            _ => Face::North,
        };
        let mut read = 0;
        for id in &ids {
            for facing in Face::HORIZONTAL {
                for hinge in ["left", "right"] {
                    for half in ["lower", "upper"] {
                        for open in [false, true] {
                            let name = format!(
                                "{id}[facing={},half={half},hinge={hinge},open={open}]",
                                facing.name()
                            );
                            let l = leaf(&name).unwrap_or_else(|| panic!("{name}: no leaf"));
                            assert_eq!(l.shut, Shut::Panel(facing.opposite()), "{name}");
                            let turned = if hinge == "left" {
                                cw(facing)
                            } else {
                                cw(cw(cw(facing)))
                            };
                            assert_eq!(l.panel, turned.opposite(), "{name}");
                            assert_eq!(l.open, open, "{name}");
                            assert_eq!(l.by_hand, opens_by_hand(id), "{name}");
                            assert!(l.is_door(), "{name}");
                            read += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(read, 21 * 32);
    }

    /// **A door stops a crossing only where its leaf stands**, and a body that
    /// may use it is never stopped: its two panels stand on two faces, so the
    /// body sets it to the state whose panel is not on the face it crosses.
    /// A body that may not use it meets it as it stands; a wide body meets a
    /// panel on every face of its cell in both states. Every door state, every
    /// face, both kinds of mover, counted.
    #[test]
    fn a_door_stops_a_crossing_only_where_its_leaf_stands() {
        let mut asked = 0;
        for facing in Face::HORIZONTAL {
            for hinge in ["left", "right"] {
                for open in [false, true] {
                    let name = format!(
                        "minecraft:oak_door[facing={},half=lower,hinge={hinge},open={open}]",
                        facing.name()
                    );
                    let l = leaf(&name).unwrap();
                    let standing = if open {
                        l.panel
                    } else {
                        match l.shut {
                            Shut::Panel(f) => f,
                            _ => unreachable!(),
                        }
                    };
                    for face in Face::HORIZONTAL {
                        assert!(
                            !l.stops_crossing(face, 0, 144, true, false),
                            "{name} {face:?}"
                        );
                        assert_eq!(
                            l.stops_crossing(face, 0, 144, false, false),
                            face == standing,
                            "{name} {face:?}"
                        );
                        assert!(
                            l.stops_crossing(face, 0, 144, true, true),
                            "{name} {face:?}"
                        );
                        // The iron door of the same state, which no hand opens.
                        let iron = leaf(&name.replace("oak_door", "iron_door")).unwrap();
                        assert_eq!(
                            iron.stops_crossing(face, 0, 144, true, false),
                            face == standing,
                            "{name} {face:?}"
                        );
                        asked += 1;
                    }
                }
            }
        }
        assert_eq!(asked, 4 * 2 * 2 * 4);
        // The turnings of a door are its eight `facing` × `hinge`, read back.
        let l = leaf("minecraft:spruce_door[facing=east,hinge=left,open=true]").unwrap();
        let turnings = l.turnings();
        assert_eq!(turnings.len(), 8);
        assert!(
            turnings
                .iter()
                .all(|(_, t)| t.open && t.block == "spruce_door")
        );
    }

    // -----------------------------------------------------------------------
    // spec-0117 §2b: the outline table against the bytecode's constants.
    //
    // The SECOND METHOD: every shape below is built from the constants §2b
    // reads out of the pinned jar's `<clinit>`s and `makeShapes` bodies, with
    // `Block.cube` / `column` / `boxZ`, `Shapes.or` / `join(ONLY_FIRST)` and the
    // four rotations re-stated here, sharing no configuration with the runtime
    // dump the table came from. Two shapes are equal when they cover the same
    // sixteenth cells, so a different decomposition into boxes is no difference.
    // -----------------------------------------------------------------------

    use std::collections::BTreeSet;

    /// A box in sixteenths: `[x0, y0, z0, x1, y1, z1]`.
    type B = [i32; 6];

    /// `Block.cube(s)`: the cube of side `s` centred in the cell.
    fn cube(s: i32) -> B {
        let a = 8 - s / 2;
        [a, a, a, 16 - a, 16 - a, 16 - a]
    }
    /// `Block.cube(x, y, z)`: the centred box of three extents.
    fn cube3(x: i32, y: i32, z: i32) -> B {
        [
            8 - x / 2,
            8 - y / 2,
            8 - z / 2,
            8 + x / 2,
            8 + y / 2,
            8 + z / 2,
        ]
    }
    /// `Block.column(xz, y0, y1)`.
    fn column(xz: i32, y0: i32, y1: i32) -> B {
        [8 - xz / 2, y0, 8 - xz / 2, 8 + xz / 2, y1, 8 + xz / 2]
    }
    /// `Block.column(x, z, y0, y1)`.
    fn column4(x: i32, z: i32, y0: i32, y1: i32) -> B {
        [8 - x / 2, y0, 8 - z / 2, 8 + x / 2, y1, 8 + z / 2]
    }
    /// `Block.boxZ(xy, z0, z1)`.
    fn box_z(xy: i32, z0: i32, z1: i32) -> B {
        [8 - xy / 2, 8 - xy / 2, z0, 8 + xy / 2, 8 + xy / 2, z1]
    }
    /// `Block.boxZ(x, y, z0, z1)`.
    fn box_z4(x: i32, y: i32, z0: i32, z1: i32) -> B {
        [8 - x / 2, 8 - y / 2, z0, 8 + x / 2, 8 + y / 2, z1]
    }
    /// `Block.boxZ(x, y0, y1, z0, z1)`.
    fn box_z5(x: i32, y0: i32, y1: i32, z0: i32, z1: i32) -> B {
        [8 - x / 2, y0, z0, 8 + x / 2, y1, z1]
    }

    /// The shape a list of boxes covers, as its set of sixteenth cells.
    fn cells(boxes: &[B]) -> BTreeSet<(i32, i32, i32)> {
        let mut out = BTreeSet::new();
        for b in boxes {
            for x in b[0]..b[3] {
                for y in b[1]..b[4] {
                    for z in b[2]..b[5] {
                        out.insert((x, y, z));
                    }
                }
            }
        }
        out
    }

    /// `Shapes.join(a, b, ONLY_FIRST)`: `a` minus `b`.
    fn minus(a: &[B], b: B) -> BTreeSet<(i32, i32, i32)> {
        let cut = cells(&[b]);
        cells(a).difference(&cut).copied().collect()
    }

    /// One quarter turn about Y, clockwise seen from above (north → east):
    /// `(x, z) → (16 − z, x)` — the step `rotateHorizontal` takes from the
    /// canonical north shape.
    fn quarter(b: B) -> B {
        [16 - b[5], b[1], b[0], 16 - b[2], b[4], b[3]]
    }

    /// The canonical north shape turned to `facing`.
    fn turn(b: B, facing: &str) -> B {
        let n = match facing {
            "north" => 0,
            "east" => 1,
            "south" => 2,
            "west" => 3,
            other => panic!("not a horizontal facing: {other}"),
        };
        (0..n).fold(b, |b, _| quarter(b))
    }

    /// `rotateHorizontalAxis`: the canonical shape on the z axis for
    /// north/south, turned once onto the x axis for east/west.
    fn on_axis(b: B, facing: &str) -> B {
        match facing {
            "north" | "south" => b,
            _ => quarter(b),
        }
    }

    /// `rotateAttachFace`: the canonical wall shape (hanging on the cell's
    /// south face, facing north) laid on the floor or hung from the ceiling —
    /// the depth toward the wall becomes height — then turned to `facing`.
    fn attach(b: B, face: &str, facing: &str) -> B {
        let laid = match face {
            "wall" => b,
            // The depth `z` runs down from the top: z → 16 − y.
            "floor" => [b[0], 16 - b[5], b[1], b[3], 16 - b[2], b[4]],
            // The depth runs up from the bottom: z → y.
            "ceiling" => [b[0], b[2], 16 - b[4], b[3], b[5], 16 - b[1]],
            other => panic!("not a face: {other}"),
        };
        turn(laid, facing)
    }

    /// The table's row for `state`, as the cells it covers, asserting the
    /// table holds the state.
    fn table(state: &str) -> BTreeSet<(i32, i32, i32)> {
        let boxes = outline(state).unwrap_or_else(|| panic!("the table holds no row for {state}"));
        assert!(!boxes.is_empty(), "{state} has an outline");
        let whole = |s: Sixteenths| s.whole().expect("every §2b bound is a whole sixteenth");
        let v: Vec<B> = boxes
            .iter()
            .map(|b| {
                [
                    whole(b.min[0]),
                    whole(b.min[1]),
                    whole(b.min[2]),
                    whole(b.max[0]),
                    whole(b.max[1]),
                    whole(b.max[2]),
                ]
            })
            .collect();
        cells(&v)
    }

    const FACINGS: [&str; 4] = ["north", "east", "south", "west"];
    const FACES: [&str; 3] = ["floor", "wall", "ceiling"];

    #[test]
    fn the_lever_outline_is_the_bytecodes() {
        let canonical = box_z4(6, 8, 10, 16);
        let mut compared = 0;
        for face in FACES {
            for facing in FACINGS {
                for powered in ["false", "true"] {
                    let state =
                        format!("minecraft:lever[face={face},facing={facing},powered={powered}]");
                    assert_eq!(
                        table(&state),
                        cells(&[attach(canonical, face, facing)]),
                        "{state}"
                    );
                    compared += 1;
                }
            }
        }
        assert_eq!(compared, 24);
    }

    #[test]
    fn the_button_outline_is_the_bytecodes() {
        let canonical = box_z4(6, 4, 8, 16);
        let mut compared = 0;
        for button in ["minecraft:stone_button", "minecraft:oak_button"] {
            for face in FACES {
                for facing in FACINGS {
                    for (powered, cut) in [("false", cube(12)), ("true", cube(14))] {
                        let state =
                            format!("{button}[face={face},facing={facing},powered={powered}]");
                        assert_eq!(
                            table(&state),
                            minus(&[attach(canonical, face, facing)], cut),
                            "{state}"
                        );
                        compared += 1;
                    }
                }
            }
        }
        assert_eq!(compared, 48);
    }

    #[test]
    fn the_bell_outline_is_the_bytecodes() {
        let bell = [column(6, 6, 13), column(8, 4, 6)];
        let mut compared = 0;
        for facing in FACINGS {
            let mut ceiling = bell.to_vec();
            ceiling.push(column(2, 13, 16));
            let floor = vec![on_axis(cube3(16, 16, 8), facing)];
            let mut double = bell.to_vec();
            double.push(on_axis(column4(2, 16, 13, 15), facing));
            let mut single = bell.to_vec();
            single.push(turn(box_z5(2, 13, 15, 0, 13), facing));
            for (attachment, shape) in [
                ("ceiling", ceiling),
                ("floor", floor),
                ("double_wall", double),
                ("single_wall", single),
            ] {
                let state = format!("minecraft:bell[attachment={attachment},facing={facing}]");
                assert_eq!(table(&state), cells(&shape), "{state}");
                compared += 1;
            }
        }
        assert_eq!(compared, 16);
    }

    #[test]
    fn the_door_outline_is_the_bytecodes() {
        let leaf = box_z(16, 13, 16);
        let clockwise = |f: &str| match f {
            "north" => "east",
            "east" => "south",
            "south" => "west",
            _ => "north",
        };
        let counter = |f: &str| match f {
            "north" => "west",
            "west" => "south",
            "south" => "east",
            _ => "north",
        };
        let mut compared = 0;
        for door in [
            "minecraft:oak_door",
            "minecraft:spruce_door",
            "minecraft:iron_door",
        ] {
            for facing in FACINGS {
                for hinge in ["left", "right"] {
                    for open in ["false", "true"] {
                        let toward = match (open, hinge) {
                            ("false", _) => facing,
                            (_, "left") => clockwise(facing),
                            _ => counter(facing),
                        };
                        for half in ["lower", "upper"] {
                            let state = format!(
                                "{door}[facing={facing},half={half},hinge={hinge},open={open}]"
                            );
                            assert_eq!(table(&state), cells(&[turn(leaf, toward)]), "{state}");
                            compared += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(compared, 96);
    }

    #[test]
    fn the_trapdoor_outline_is_the_bytecodes() {
        let mut compared = 0;
        for facing in FACINGS {
            for (half, open, shape) in [
                ("bottom", "false", [0, 0, 0, 16, 3, 16]),
                ("top", "false", [0, 13, 0, 16, 16, 16]),
                ("bottom", "true", turn(box_z(16, 13, 16), facing)),
                ("top", "true", turn(box_z(16, 13, 16), facing)),
            ] {
                let state =
                    format!("minecraft:oak_trapdoor[facing={facing},half={half},open={open}]");
                assert_eq!(table(&state), cells(&[shape]), "{state}");
                compared += 1;
            }
        }
        assert_eq!(compared, 16);
    }

    #[test]
    fn the_fence_gate_campfire_and_chest_outlines_are_the_bytecodes() {
        let mut compared = 0;
        for facing in FACINGS {
            let state =
                format!("minecraft:oak_fence_gate[facing={facing},in_wall=false,open=false]");
            assert_eq!(
                table(&state),
                cells(&[on_axis(cube3(16, 16, 4), facing)]),
                "{state}"
            );
            compared += 1;
        }
        for lit in ["true", "false"] {
            let state = format!("minecraft:campfire[lit={lit}]");
            assert_eq!(table(&state), cells(&[column(16, 0, 7)]), "{state}");
            compared += 1;
        }
        let half = box_z5(14, 0, 14, 0, 15);
        let clockwise = |f: &str| match f {
            "north" => "east",
            "east" => "south",
            "south" => "west",
            _ => "north",
        };
        let counter = |f: &str| match f {
            "north" => "west",
            "west" => "south",
            "south" => "east",
            _ => "north",
        };
        for facing in FACINGS {
            for (kind, shape) in [
                ("single", column(14, 0, 14)),
                ("left", turn(half, clockwise(facing))),
                ("right", turn(half, counter(facing))),
            ] {
                let state = format!("minecraft:chest[facing={facing},type={kind}]");
                assert_eq!(table(&state), cells(&[shape]), "{state}");
                compared += 1;
            }
        }
        assert_eq!(compared, 18);
    }

    /// A state with no outline is not a body: air, a fluid and `light` carry
    /// `-`, and a foreign block is not in the table. `structure_void` is NOT
    /// one of them, whatever a reading of its class suggests: the pinned jar
    /// gives it a six-sixteenth cube (`[5,11]` on every axis), and the table is
    /// the measurement.
    #[test]
    fn a_state_with_no_outline_has_none() {
        for s in [
            "minecraft:air",
            "minecraft:water",
            "minecraft:lava",
            "minecraft:light",
        ] {
            assert_eq!(outline(s), Some(&[][..]), "{s}");
            assert!(!has_outline(s), "{s}");
        }
        assert_eq!(outline("modded:thing"), None);
        assert!(has_outline("minecraft:structure_void"));
        // A bar's arms are the server's: the union covers all four.
        let bars = server_outline("minecraft:iron_bars");
        let (x0, x1) = (
            bars.iter().map(|b| b.min[0].num).min().unwrap(),
            bars.iter().map(|b| b.max[0].num).max().unwrap(),
        );
        assert_eq!((x0, x1), (0, 16), "{bars:?}");
        assert_eq!(server_outline("minecraft:lever").len(), 1);
        assert!(has_outline("minecraft:stone"));
        assert!(has_outline("minecraft:lever"));
    }

    /// Every blockstate of the pinned registry is stood for by the table: the
    /// states its rows stand for sum to the product of every block's property
    /// value counts in `blocks-1.21.11.json` (spec-0117 criterion 21).
    #[test]
    fn the_outline_table_stands_for_every_blockstate() {
        let reg = crate::blocks::BlockRegistry::v1_21_11();
        let registry_states: usize = reg
            .ids()
            .map(|id| {
                reg.properties(id)
                    .map_or(1, |p| p.values().map(Vec::len).product::<usize>())
            })
            .sum();
        let (rows, states) = outline_table_counts();
        assert!(rows > 0 && registry_states > 0);
        assert_eq!(states, registry_states, "{rows} rows");
    }
}
