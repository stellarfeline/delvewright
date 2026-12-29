//! **What a click meets first** (spec-0147 §5.3): one question, one answer.
//!
//! A player's use (a right-click) or blow (a left-click) is aimed from an eye
//! at a target — a block, an area's tiles, a body, or a box the engine stands.
//! What it lands on is decided by the client's pick [cited — the pinned
//! client, `LocalPlayer.pick(Entity, double, double, float)`,
//! `docs/reference/authored-content.md`, *Record: what a click reaches*]:
//!
//! * the block ray is traced to the greater of the two reaches and stops at
//!   the first block it meets; a block hit farther than the block reach
//!   ([`BLOCK_INTERACTION_REACH`]) is a miss;
//! * the entity ray keeps the nearest box it enters only when that box is
//!   **strictly** nearer than the block hit, and only within the entity reach
//!   ([`INTERACTION_REACH`]); an entity met first beyond it is a miss — the
//!   click lands on nothing;
//! * a use and a blow are picked alike: the reach is the target's class, a
//!   block or an entity, never the button.
//!
//! The engine models a block as its cell ([`World::solid_at`]) and an entity
//! as its box, and asks the sight rule every press proof has always asked: a
//! ray from the eye to the target's centre or one of its eight corners pulled
//! inward, walked cell by cell, that crosses no solid cell but the
//! eye's own feet cell and the target's cells, and that enters the target
//! within its reach — the pick is cut at the reach along the ray it casts, so
//! a box whose nearest point is in reach is still missed along a ray that
//! enters it beyond. Along the first such ray this
//! module asks which of the scene's other things — the bodies and the engine's
//! own boxes ([`Scene`]) — the ray enters before the target.
//!
//! ## One entry point
//!
//! [`meets`] answers it from one eye; [`stance`] finds the stance a click from
//! which meets the target; [`reaches`] is [`meets`] over a scene that holds
//! nothing but the world — the question every press proof asked before a scene
//! existed (`nav::stance_cells`, `nav::interaction_stances`, `nav::area_click`,
//! a rider's act, `nav::vehicle::eye_acts_on`), each of which now asks it here.
//! The ray, the reach and the sight sampler are private: a second copy cannot
//! be built from its parts. `crates/delvec/tests/it/click_agreement.rs` asks the
//! same generated cases of every consumer and of this module, red on any
//! difference.

use std::collections::BTreeSet;

use crate::compiler::crosshair::{BLOCK_INTERACTION_REACH, INTERACTION_REACH};
use crate::compiler::nav::{BodyBox, World};

/// The input a click is: a use (right-click) or a blow (left-click). Both are
/// picked by the same rays ([`meets`]); the input is carried so an answer says
/// what was made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum Input {
    /// A right-click: `use_item_on` on a block, `interact` on an entity.
    Use,
    /// A left-click: `block_dig` start on a block, `attack` on an entity.
    Strike,
}

impl Input {
    /// The word a message names it by.
    pub fn word(self) -> &'static str {
        match self {
            Input::Use => "a use",
            Input::Strike => "a blow",
        }
    }
}

/// Where the eye a click is made from stands.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub enum Eye {
    /// A body standing in this feet cell: the eye
    /// [`delvewright_dsl::metrics::PLAYER_EYE_HEIGHT`] over the floor the model
    /// gives the cell, at its centre; the feet cell never blocks its ray.
    Foot([i32; 3]),
    /// An eye at a point that stands in no cell of its own — a seated
    /// rider's (spec-0135 §5, `docs/reference/vehicles-animals-and-targets.md`
    /// §15): no cell is passed as its own.
    At([f64; 3]),
}

impl Eye {
    /// The eye's point in `world`.
    pub fn point(self, world: &World) -> [f64; 3] {
        match self {
            Eye::Foot(p) => [
                f64::from(p[0]) + 0.5,
                world.feet_y(p) + delvewright_dsl::metrics::PLAYER_EYE_HEIGHT,
                f64::from(p[2]) + 0.5,
            ],
            Eye::At(e) => e,
        }
    }

    /// The cell the ray may pass through as the eye's own.
    fn own(self) -> Option<[i32; 3]> {
        match self {
            Eye::Foot(p) => Some(p),
            Eye::At(_) => None,
        }
    }
}

/// What owns a box the engine stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
pub enum BoxOwner {
    /// An NPC's dialogue hitbox, enclosing its body.
    Dialogue,
    /// An actor's answer box, enclosing its body (spec-0119).
    Answer,
    /// A press's click box over its block, a gate's own box, or one tile of an
    /// area (spec-0117, `compiler::clickbox`).
    Press,
    /// An assembly's declared hitbox (spec-0082).
    Assembly,
}

impl BoxOwner {
    /// The words a message names it by.
    pub fn word(self) -> &'static str {
        match self {
            BoxOwner::Dialogue => "NPC's dialogue box",
            BoxOwner::Answer => "actor's answer box",
            BoxOwner::Press => "press's click box",
            BoxOwner::Assembly => "assembly's hitbox",
        }
    }
}

/// A thing a click can meet.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
pub enum Thing {
    /// The block in a cell.
    Block([i32; 3]),
    /// The tiles of an area `interact`, as the area's inclusive corners: every
    /// tile is the one press, so the area is one thing.
    Area([i32; 3], [i32; 3]),
    /// A body, by its id (`npc/…`, `actor/…`, a wave's body).
    Body(String),
    /// A box the engine stands, by its tag.
    Box {
        /// The tag the box wears (`dw_npc_<id>`, `dw_abody_<id>`, a press's tag).
        tag: String,
        /// What owns it.
        owner: BoxOwner,
    },
}

impl Thing {
    /// Whether the pick reads it as an entity (a box or a body) rather than a
    /// block: the reach it is clicked at and the tie it loses to a block.
    fn is_entity(&self) -> bool {
        !matches!(self, Thing::Block(_))
    }

    /// How a message names it.
    pub fn describe(&self) -> String {
        match self {
            Thing::Block(c) => format!("the block at {c:?}"),
            Thing::Area(lo, hi) => format!("the area {lo:?}..{hi:?}"),
            Thing::Body(id) => format!("the body of `{id}`"),
            Thing::Box { tag, owner } => format!("the {} `{tag}`", owner.word()),
        }
    }
}

/// What a click is aimed at: the thing, and the box the pick enters it by.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Target {
    /// The thing.
    pub thing: Thing,
    /// Its box, in world coordinates. A block's is its cell; an area's the
    /// whole of its box; a body's or an engine box's, the box it stands in.
    pub bx: BodyBox,
    /// For a block a use is made on: the state's outline and the faces the
    /// use takes effect on ([`Target::pressed`]); `None` for anything else.
    pub pressed: Option<Pressed>,
}

/// **A block a use is made on, as the click meets it**: the outline the
/// client's pick hits ([`delvewright_dsl::blockshape::outline`]) and where on
/// it the use takes effect ([`delvewright_dsl::blockshape::press_faces`], the
/// pinned jar's own rule, read once: a bell rings only on some sides, below
/// 0.8124 of its height). A click aimed at a [`Target`] that carries one is
/// aimed at a face the use takes effect on, at a point of the outline the
/// ray meets first.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Pressed {
    /// The block state, as the world holds it.
    pub state: String,
    /// The outline's boxes, in world coordinates; the whole cell for a block
    /// the outline table does not hold.
    pub boxes: Vec<BodyBox>,
    /// The faces the use takes effect on, and the height it must be hit below.
    pub takes: delvewright_dsl::blockshape::PressFaces,
}

impl Target {
    /// `thing` boxed in `bx`.
    pub fn of(thing: Thing, bx: BodyBox) -> Self {
        Target {
            thing,
            bx,
            pressed: None,
        }
    }

    /// The block in `cell`, boxed as its cell.
    pub fn block(cell: [i32; 3]) -> Self {
        Target::of(Thing::Block(cell), BodyBox::block(cell))
    }

    /// **The block in `cell` holding `state`, as a use on it is made**: its
    /// cell, with the outline and the faces the use takes effect on
    /// ([`Pressed`]). A use aimed at it is aimed at one of those faces.
    ///
    /// **The face a door's half turns to its other half is met by no click**:
    /// the two halves are one panel, in every state, so the other half stands
    /// against the whole of it.
    pub fn pressed(cell: [i32; 3], state: &str) -> Self {
        use delvewright_dsl::blockshape;
        let s16 = |v: blockshape::Sixteenths| f64::from(v.num) / f64::from(v.den) / 16.0;
        let base = cell.map(f64::from);
        let boxes = match blockshape::outline(state) {
            Some(bs) => bs
                .iter()
                .map(|b| BodyBox {
                    lo: [0, 1, 2].map(|i| base[i] + s16(b.min[i])),
                    hi: [0, 1, 2].map(|i| base[i] + s16(b.max[i])),
                })
                .collect(),
            None => vec![BodyBox::block(cell)],
        };
        let mut takes = blockshape::press_faces(state);
        if blockshape::leaf(state).is_some_and(|l| l.is_door()) {
            match blockshape::state_value(state, "half") {
                Some("lower") => takes.faces[1] = false,
                Some("upper") => takes.faces[0] = false,
                _ => {}
            }
        }
        Target {
            thing: Thing::Block(cell),
            bx: BodyBox::block(cell),
            pressed: Some(Pressed {
                state: state.to_string(),
                boxes,
                takes,
            }),
        }
    }

    /// The area over `lo..=hi`, boxed whole.
    pub fn area(lo: [i32; 3], hi: [i32; 3]) -> Self {
        Target::of(
            Thing::Area(lo, hi),
            BodyBox {
                lo: lo.map(f64::from),
                hi: [
                    f64::from(hi[0]) + 1.0,
                    f64::from(hi[1]) + 1.0,
                    f64::from(hi[2]) + 1.0,
                ],
            },
        )
    }

    /// The reach the pick clicks it at: the block reach for a block, the
    /// entity reach for everything else.
    pub fn reach(&self) -> f64 {
        if self.thing.is_entity() {
            INTERACTION_REACH
        } else {
            BLOCK_INTERACTION_REACH
        }
    }
}

/// **The scene a click is made in**: the world's blocks, and the things that
/// stand in it — the bodies and the engine's own boxes — each with its box.
/// A box set aside (an answer box while its window is open,
/// [`crate::compiler::bodies::windows_for`]) is not in it.
#[derive(Clone, serde::Serialize)]
pub struct Scene<'w> {
    world: &'w World,
    things: Vec<Target>,
}

impl<'w> Scene<'w> {
    /// The world with nothing standing in it.
    pub fn new(world: &'w World) -> Self {
        Scene {
            world,
            things: Vec::new(),
        }
    }

    /// The scene with `thing` standing in `bx`.
    #[must_use]
    pub fn with(mut self, thing: Thing, bx: BodyBox) -> Self {
        self.things.push(Target::of(thing, bx));
        self
    }

    /// Stand `thing` in `bx`.
    pub fn stand(&mut self, thing: Thing, bx: BodyBox) {
        self.things.push(Target::of(thing, bx));
    }

    /// The world it is made in.
    pub fn world(&self) -> &'w World {
        self.world
    }

    /// What stands in it, in the order it was stood.
    pub fn things(&self) -> &[Target] {
        &self.things
    }
}

/// What a click from one eye at one target comes to.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub enum Verdict {
    /// It meets the target first, aimed at `aim`.
    Meets {
        /// The point aimed at.
        aim: [f64; 3],
    },
    /// Some ray reaches the target past every block, and on the first of them
    /// `by` is met first — or nothing is (`None`): an entity met first beyond
    /// the entity reach is a miss.
    Taken {
        /// The point aimed at.
        aim: [f64; 3],
        /// What the click meets instead; `None` for a miss.
        by: Option<Thing>,
    },
    /// No point of the target is within its reach of the eye.
    OutOfReach,
    /// Within reach, but every ray to it crosses a solid block first.
    Unseen,
    /// A block a use is made on ([`Pressed`]) is in reach and in sight, and
    /// no face of it the use takes effect on is met first from the eye: each
    /// is turned away from it, hidden behind a block or another box of the
    /// outline, or out of reach.
    NoFace,
}

impl Verdict {
    /// Whether the click meets its target.
    pub fn meets(&self) -> bool {
        matches!(self, Verdict::Meets { .. })
    }

    /// How a message names what the click meets.
    pub fn describe(&self, target: &Target) -> String {
        match self {
            Verdict::Meets { .. } => target.thing.describe(),
            Verdict::Taken { by: Some(t), .. } => t.describe(),
            Verdict::Taken { by: None, .. } => {
                "nothing: an entity is met first beyond the entity reach, and the pick misses"
                    .to_string()
            }
            Verdict::OutOfReach => format!(
                "nothing: no point of {} is within {} blocks of the eye",
                target.thing.describe(),
                target.reach()
            ),
            Verdict::Unseen => format!(
                "a block: every line to {} crosses a solid block first",
                target.thing.describe()
            ),
            Verdict::NoFace if target.pressed.as_ref().is_some_and(|p| p.boxes.is_empty()) => {
                format!(
                    "nothing: {} holds `{}`, which has no outline a click can land on",
                    target.thing.describe(),
                    target.pressed.as_ref().map_or("", |p| p.state.as_str())
                )
            }
            Verdict::NoFace => {
                let (state, faces, below) = target.pressed.as_ref().map_or_else(
                    || (String::new(), String::new(), None),
                    |p| {
                        (
                            p.state.clone(),
                            FACES
                                .iter()
                                .enumerate()
                                .filter(|(i, _)| p.takes.faces[*i])
                                .map(|(_, f)| *f)
                                .collect::<Vec<_>>()
                                .join(", "),
                            p.takes.below,
                        )
                    },
                );
                format!(
                    "no face the use takes effect on: the game takes a use of `{state}` only on \
                     its {faces} face(s){}, and from here each is turned away, hidden, or out of \
                     reach",
                    below.map_or_else(String::new, |b| format!(
                        ", at or below {b} of the block's height"
                    ))
                )
            }
        }
    }
}

/// **What a click from `eye` at `target` meets first** in `scene` — the one
/// question, answered (see the module docs). `target` itself never stands in
/// its own way: a thing equal to it in the scene is skipped.
pub fn meets(scene: &Scene<'_>, eye: Eye, target: &Target, _input: Input) -> Verdict {
    let world = scene.world;
    let e = eye.point(world);
    let reach = target.reach();
    if !within(e, &target.bx, reach) {
        return Verdict::OutOfReach;
    }
    let mut taken: Option<Verdict> = None;
    // Whether some ray reached the target clear of every block, but entered
    // it past the reach.
    let mut beyond = false;
    // A block a use is made on is aimed at a face the use takes effect on,
    // at the point of its outline the ray meets first; anything else at the
    // centre or a corner of its box.
    let candidates: Vec<([f64; 3], Option<f64>)> = match &target.pressed {
        Some(p) => face_aims(p, e, target.bx.lo[1])
            .into_iter()
            .filter_map(|(aim, face)| {
                let (t, point, f) = first_hit(e, aim, &p.boxes)?;
                (f == face && dist(point, aim) < 1e-6 && t <= reach).then_some((aim, Some(t)))
            })
            .collect(),
        None => match target.thing {
            Thing::Area(lo, hi) => area_aims(lo, hi, e)
                .into_iter()
                .map(|a| (a, None))
                .collect(),
            _ => aims(&target.bx).into_iter().map(|a| (a, None)).collect(),
        },
    };
    for (aim, at) in candidates {
        if !clear(world, e, eye.own(), &target.bx, aim) {
            continue;
        }
        let Some(t_target) = at.or_else(|| entry(e, aim, &target.bx)) else {
            continue;
        };
        // The pick reaches the target where this ray enters it, not where
        // the box is nearest the eye: a ray that enters past the reach
        // misses, though another point of the box is within it.
        if t_target > reach {
            beyond = true;
            continue;
        }
        // The nearest other thing this ray enters before the target. A block
        // target wins a tie with an entity (the pick keeps an entity only when
        // strictly nearer); two entities at one distance are a tie the client
        // breaks by iteration order, which the campaign cannot decide, so the
        // other is taken to win it.
        let mut first: Option<(f64, &Target)> = None;
        for other in &scene.things {
            if other.thing == target.thing {
                continue;
            }
            let Some(t) = entry(e, aim, &other.bx) else {
                continue;
            };
            let before = if target.thing.is_entity() {
                t <= t_target
            } else {
                t < t_target
            };
            if before && first.is_none_or(|(f, _)| t < f) {
                first = Some((t, other));
            }
        }
        match first {
            None => return Verdict::Meets { aim },
            Some((t, other)) => {
                if taken.is_none() {
                    let by = (t <= INTERACTION_REACH).then(|| other.thing.clone());
                    taken = Some(Verdict::Taken { aim, by });
                }
            }
        }
    }
    taken.unwrap_or_else(|| {
        // A pressed block some ray reaches, but on no face its use takes.
        if beyond {
            Verdict::OutOfReach
        } else if target.pressed.is_some()
            && aims(&target.bx)
                .into_iter()
                .any(|a| clear(world, e, eye.own(), &target.bx, a))
        {
            Verdict::NoFace
        } else {
            Verdict::Unseen
        }
    })
}

/// **Whether an eye acts on a box at `reach`** with nothing standing in the
/// way: a ray at one of its aims enters it within `reach`, in sight past every
/// solid cell but the eye's own and the box's. The question every press proof
/// that reads no body or box asks ([`meets`] over [`Scene::new`]).
pub fn reaches(world: &World, eye: Eye, bx: &BodyBox, reach: f64) -> bool {
    let e = eye.point(world);
    within(e, bx, reach)
        && aims(bx).into_iter().any(|a| {
            clear(world, e, eye.own(), bx, a) && entry(e, a, bx).is_some_and(|t| t <= reach)
        })
}

/// A stance a click meets its target from.
#[derive(Clone, Debug, PartialEq)]
pub struct Click {
    /// The feet cell stood in.
    pub stance: [i32; 3],
    /// The point aimed at.
    pub aim: [f64; 3],
}

/// Why no stance clicks a target: the stance tried nearest `near` among those
/// whose eye is within reach, and what a click from it meets; `None` when no
/// cell of the walk is within reach at all.
#[derive(Clone, Debug, PartialEq)]
pub struct NoStance {
    /// The stance tried and its verdict.
    pub tried: Option<([i32; 3], Verdict)>,
}

/// **The stance a click from which meets `target` first**: among the cells
/// of `walk` — the closure the caller hands — that hold a standing body
/// ([`World::rest_kind`], a fence, wall or gate top a body perches on
/// included), within the target's reach plus two, outside the target's own
/// cells, the one nearest `near` (ties in cell order) whose click [`meets`]
/// the target. The click question rests on the body question and never
/// answers it: where a body stands is the rest relation's. A refusal names
/// the nearest stance tried and what it met instead.
pub fn stance(
    scene: &Scene<'_>,
    target: &Target,
    input: Input,
    walk: &BTreeSet<[i32; 3]>,
    near: [i32; 3],
) -> Result<Click, NoStance> {
    let world = scene.world;
    let reach = target.reach();
    let span = reach.ceil() as i32 + 2;
    let lo = target.bx.lo.map(|v| v.floor() as i32);
    let hi = target.bx.hi.map(|v| v.floor() as i32);
    let own = target.bx.cells();
    let d2 = |a: [i32; 3]| -> i64 { (0..3).map(|i| i64::from(a[i] - near[i]).pow(2)).sum() };
    let mut best: Option<(i64, Click)> = None;
    let mut tried: Option<(i64, [i32; 3], Verdict)> = None;
    for x in lo[0] - span..=hi[0] + span {
        for y in lo[1] - span..=hi[1] + span {
            for z in lo[2] - span..=hi[2] + span {
                let c = [x, y, z];
                if !walk.contains(&c)
                    || world.rest_kind(c) != Some(crate::compiler::nav::RestKind::Standing)
                    || own.contains(&c)
                {
                    continue;
                }
                let v = meets(scene, Eye::Foot(c), target, input);
                let k = d2(c);
                match v {
                    Verdict::Meets { aim } => {
                        if best.as_ref().is_none_or(|(b, _)| k < *b) {
                            best = Some((k, Click { stance: c, aim }));
                        }
                    }
                    Verdict::OutOfReach => {}
                    other => {
                        if tried.as_ref().is_none_or(|(b, _, _)| k < *b) {
                            tried = Some((k, c, other));
                        }
                    }
                }
            }
        }
    }
    best.map(|(_, c)| c).ok_or(NoStance {
        tried: tried.map(|(_, c, v)| (c, v)),
    })
}

/// The six faces of a cell, in the order the protocol numbers them
/// (`block_place.direction`): the names the exported `face` takes
/// (spec-0150 §3).
pub const FACES: [&str; 6] = ["down", "up", "north", "south", "west", "east"];

/// **Where a click aimed at `aim` lands on `bx`, and the face it lands on**
/// (spec-0150 §3): the point at which the ray from `eye` through `aim` enters
/// the box, and the face of the box that point lies on, one of [`FACES`].
/// `None` when the ray starts inside the box or never enters it — a click
/// [`meets`] answered with `aim` always enters its target's box.
pub fn lands(
    world: &World,
    eye: Eye,
    bx: &BodyBox,
    aim: [f64; 3],
) -> Option<([f64; 3], &'static str)> {
    let e = eye.point(world);
    let t = entry(e, aim, bx)?;
    if t <= 0.0 {
        return None;
    }
    let d = [aim[0] - e[0], aim[1] - e[1], aim[2] - e[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let p = [0, 1, 2].map(|i| e[i] + d[i] / len * t);
    // The face is the one the point lies on: the axis whose plane it is
    // nearest, on the side the eye is.
    face_at(e, p, bx).map(|f| (p, f))
}

/// **Where a click aimed at `aim` lands on `target`, and the face** — for a
/// block a use is made on ([`Target::pressed`]) the first point of its
/// outline the ray meets, else [`lands`] on its box.
pub fn lands_on(
    world: &World,
    eye: Eye,
    target: &Target,
    aim: [f64; 3],
) -> Option<([f64; 3], &'static str)> {
    match &target.pressed {
        Some(p) => first_hit(eye.point(world), aim, &p.boxes).map(|(_, point, f)| (point, f)),
        None => lands(world, eye, &target.bx, aim),
    }
}

/// The face of `bx` a point `p` the ray from `e` entered it at lies on: the
/// plane it is nearest of those on the eye's side.
fn face_at(e: [f64; 3], p: [f64; 3], bx: &BodyBox) -> Option<&'static str> {
    let mut best: Option<(f64, &'static str)> = None;
    for (i, (lo_face, hi_face)) in [("west", "east"), ("down", "up"), ("north", "south")]
        .into_iter()
        .enumerate()
    {
        for (plane, face, outside) in [
            (bx.lo[i], lo_face, e[i] < bx.lo[i]),
            (bx.hi[i], hi_face, e[i] > bx.hi[i]),
        ] {
            let gap = (p[i] - plane).abs();
            if outside && best.is_none_or(|(g, _)| gap < g) {
                best = Some((gap, face));
            }
        }
    }
    best.map(|(_, f)| f)
}

/// The first of `boxes` the ray from `e` through `aim` enters, beyond the eye:
/// the distance, the point and the face. `None` when it enters none, or
/// starts inside one.
fn first_hit(
    e: [f64; 3],
    aim: [f64; 3],
    boxes: &[BodyBox],
) -> Option<(f64, [f64; 3], &'static str)> {
    let d = [aim[0] - e[0], aim[1] - e[1], aim[2] - e[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if len == 0.0 {
        return None;
    }
    let mut best: Option<(f64, usize)> = None;
    for (k, b) in boxes.iter().enumerate() {
        let Some(t) = entry(e, aim, b) else {
            continue;
        };
        if t <= 0.0 {
            return None;
        }
        if best.is_none_or(|(bt, _)| t < bt) {
            best = Some((t, k));
        }
    }
    let (t, k) = best?;
    let p = [0, 1, 2].map(|i| e[i] + d[i] / len * t);
    face_at(e, p, &boxes[k]).map(|f| (t, p, f))
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// **The points a use on a pressed block is aimed at**, with the face each
/// lies on: on every face of every box of the outline that the use takes
/// effect on and that is turned toward the eye, the interior points of a
/// [`GRID`] grid over it, centre first, then its point nearest the eye, cut at
/// the height the use must be hit below.
/// The faces are tried most turned toward the eye first (ties in the
/// protocol's face order, then box order).
/// The divisions of a face's side [`face_aims`] samples it at.
pub const GRID: i32 = 8;

fn face_aims(p: &Pressed, e: [f64; 3], floor: f64) -> Vec<([f64; 3], &'static str)> {
    // Per face of the protocol's order: its axis and whether it is the box's
    // high side.
    const SIDES: [(usize, bool); 6] = [
        (1, false),
        (1, true),
        (2, false),
        (2, true),
        (0, false),
        (0, true),
    ];
    let cap = p.takes.below.map(|b| floor + b);
    let mut faces: Vec<(f64, usize, usize, Vec<[f64; 3]>)> = Vec::new();
    for (k, b) in p.boxes.iter().enumerate() {
        for (fi, &(axis, high)) in SIDES.iter().enumerate() {
            if !p.takes.faces[fi] {
                continue;
            }
            let plane = if high { b.hi[axis] } else { b.lo[axis] };
            let out = if high {
                e[axis] - plane
            } else {
                plane - e[axis]
            };
            if out <= 1e-9 {
                continue;
            }
            // The face's rectangle over the two other axes, cut at the cap.
            let mut lo = b.lo;
            let mut hi = b.hi;
            if let Some(c) = cap {
                if axis == 1 {
                    if plane > c {
                        continue;
                    }
                } else {
                    hi[1] = hi[1].min(c);
                    if hi[1] <= lo[1] {
                        continue;
                    }
                }
            }
            lo[axis] = plane;
            hi[axis] = plane;
            let mid = [0, 1, 2].map(|i| (lo[i] + hi[i]) / 2.0);
            // The centre, then the interior points of an eighths grid over
            // the face, nearest the centre first (ties in grid order): a face
            // half hidden is still met where it shows.
            let others: Vec<usize> = (0..3).filter(|i| *i != axis).collect();
            let (a, c) = (others[0], others[1]);
            let mut grid: Vec<(i32, [f64; 3])> = Vec::new();
            for ka in 1..GRID {
                for kc in 1..GRID {
                    let mut q = mid;
                    q[a] = lo[a] + (hi[a] - lo[a]) * f64::from(ka) / f64::from(GRID);
                    q[c] = lo[c] + (hi[c] - lo[c]) * f64::from(kc) / f64::from(GRID);
                    let half = GRID / 2;
                    grid.push(((ka - half).pow(2) + (kc - half).pow(2), q));
                }
            }
            grid.sort_by_key(|(d, _)| *d);
            let mut pts: Vec<[f64; 3]> = grid.into_iter().map(|(_, q)| q).collect();
            // Last, the face's point nearest the eye, a hundredth inside its
            // edges: a face whose only part within reach is a sliver along
            // its near edge is met there.
            let mut near = mid;
            for i in [a, c] {
                let m = (0.01f64).min((hi[i] - lo[i]) / 4.0);
                near[i] = e[i].clamp(lo[i] + m, hi[i] - m);
            }
            pts.push(near);
            let to = [0, 1, 2].map(|i| e[i] - mid[i]);
            let cos = out / (to[0] * to[0] + to[1] * to[1] + to[2] * to[2]).sqrt();
            faces.push((cos, fi, k, pts));
        }
    }
    faces.sort_by(|x, y| {
        y.0.partial_cmp(&x.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(x.1.cmp(&y.1))
            .then(x.2.cmp(&y.2))
    });
    faces
        .into_iter()
        .flat_map(|(_, fi, _, pts)| pts.into_iter().map(move |q| (q, FACES[fi])))
        .collect()
}

// ---------------------------------------------------------------------------
// The scene a plan stands, and the agreement with the press proofs.
// ---------------------------------------------------------------------------

/// A box of `(w, h)` standing on `cell`, centred on the cell's centre and
/// rising from its floor — how the engine stands a body and the box over it.
fn standing_box(cell: [i32; 3], (w, h): (f64, f64)) -> BodyBox {
    let [x, y, z] = cell.map(f64::from);
    BodyBox {
        lo: [x + 0.5 - w / 2.0, y, z + 0.5 - w / 2.0],
        hi: [x + 0.5 + w / 2.0, y + h, z + 0.5 + w / 2.0],
    }
}

/// The actors some line of the campaign summons: `spawn-actor`, and
/// `unleash-actor` for one that enters by it.
fn summoned_actors(c: &delvewright_dsl::Campaign) -> std::collections::BTreeSet<&str> {
    use delvewright_dsl::Verb;
    let mut out = std::collections::BTreeSet::new();
    delvewright_dsl::for_each_effect_root(c, &mut |_, list| {
        for e in list {
            e.visit_deep(&mut |x| {
                if let Verb::SpawnActor { actor } | Verb::UnleashActor { actor } = &x.verb {
                    out.insert(actor.as_str());
                }
            });
        }
    });
    out
}

/// **Everything the engine stands, each at its mark**: every press's click box
/// and every area's tiles (a box that stands in any of its states), every NPC's
/// body and dialogue box, every actor's body and, where it wears one, its answer
/// box, and every assembly's hitbox — in that order, each class in declaration
/// order. An actor no line of the campaign summons stands nowhere, so it is not
/// here. A body is stood at its declared mark; a body the story moves, at the
/// mark it starts from. Read by a question about a scene the story has not
/// placed yet: what a click could meet at a press's own state is what the
/// caller narrows it to ([`Scene::stand`]).
pub fn standing(plan: &crate::compiler::plan::Plan<'_>) -> Vec<Target> {
    use delvewright_dsl::BodyRef;
    let c = plan.campaign;
    let mut out = Vec::new();
    for p in plan.presses() {
        if let Some(a) = &p.area {
            for t in &a.tiles {
                let (lo, hi) = t.aabb();
                out.push(Target {
                    thing: Thing::Area(a.region.0, a.region.1),
                    bx: BodyBox { lo, hi },
                    pressed: None,
                });
            }
            continue;
        }
        // A box several presses share is one entity, summoned by the first of
        // them and carrying every rider's tag (`pressable::box_tags`).
        let one_already = out
            .iter()
            .any(|t: &Target| matches!(&t.thing, Thing::Box { tag, .. } if *tag == p.tag));
        if crate::compiler::pressable::box_summoned_by_another(plan, p) || one_already {
            continue;
        }
        if let Some(b) = &p.click_box {
            let (lo, hi) = b.aabb();
            out.push(Target {
                thing: Thing::Box {
                    tag: p.tag.clone(),
                    owner: BoxOwner::Press,
                },
                bx: BodyBox { lo, hi },
                pressed: None,
            });
        }
    }
    for n in &c.npcs.content.npcs {
        let Some(cell) = plan.body_point(BodyRef::Npc(n)) else {
            continue;
        };
        let entity = crate::compiler::nav::npc_body_entity(n);
        out.push(Target {
            thing: Thing::Body(n.id.as_str().to_string()),
            bx: standing_box(cell, crate::compiler::nav::entity_dims(&entity, None)),
            pressed: None,
        });
        out.push(Target {
            thing: Thing::Box {
                tag: format!(
                    "dw_npc_{}",
                    crate::compiler::plan::safe_local(n.id.as_str())
                ),
                owner: BoxOwner::Dialogue,
            },
            bx: standing_box(cell, crate::compiler::bodies::npc_hitbox_dims(n)),
            pressed: None,
        });
    }
    let summoned = summoned_actors(c);
    for a in &c.quests.content.actors {
        if !summoned.contains(a.id.as_str()) {
            continue;
        }
        let Some(cell) = plan.body_point(BodyRef::Actor(a)) else {
            continue;
        };
        out.push(Target {
            thing: Thing::Body(a.id.as_str().to_string()),
            bx: standing_box(cell, crate::compiler::nav::actor_body_dims(c, a)),
            pressed: None,
        });
        if !crate::compiler::bodies::actor_box_trigger_tags(c, a.id.as_str()).is_empty() {
            out.push(Target {
                thing: Thing::Box {
                    tag: crate::compiler::bodies::answer_box_tag(a.id.as_str()),
                    owner: BoxOwner::Answer,
                },
                bx: standing_box(
                    cell,
                    crate::compiler::bodies::answer_box_dims(
                        &crate::compiler::nav::actor_body_entity(a),
                        a.attributes.as_ref(),
                    ),
                ),
                pressed: None,
            });
        }
    }
    for p in crate::compiler::assembly::placed(plan) {
        let Some(h) = &p.decl.hitbox else {
            continue;
        };
        out.push(Target {
            thing: Thing::Box {
                tag: format!("dw_asm_{}", p.safe),
                owner: BoxOwner::Assembly,
            },
            bx: standing_box(p.hitbox_cell(), (h.width, h.height)),
            pressed: None,
        });
    }
    out
}

/// **What a press step of a path is aimed at**, by the thing the press proofs
/// say takes it ([`crate::compiler::pressable::trigger_body`], the press table's
/// states): an area's tiles; an `interact`'s or a trigger's click box where one
/// stands while it is open, else its block; an NPC's dialogue box; an actor's
/// answer box; an assembly's hitbox. `None` for a step that is no click — a
/// talk, a walk, a fight, a container, a use in the air, a shot — and for a
/// click whose body nothing resolves (`DW0426`'s). The third member is the tag
/// of the box that stands aside while this press is made: a press's own box
/// over a block that reports its own use while open, or an answer box whose
/// window the collect opens.
pub fn press_target(
    plan: &crate::compiler::plan::Plan<'_>,
    standing: &[Target],
    step: &crate::compiler::plan::Step,
) -> Option<(&'static str, Target, Option<String>)> {
    use crate::compiler::plan::Step;
    use crate::compiler::pressable::{State, press_of_objective};
    match step {
        Step::Interact {
            area: Some((lo, hi)),
            ..
        } => Some(("interact", Target::area(*lo, *hi), None)),
        Step::Interact { objective_id, .. } => {
            let p = press_of_objective(plan, objective_id)?;
            if p.block_detects(State::Open) {
                Some((
                    "interact",
                    Target::pressed(p.cell, &p.block),
                    Some(p.tag.clone()),
                ))
            } else {
                boxed(plan, standing, &p.tag).map(|t| ("interact", t, None))
            }
        }
        Step::Trigger { trigger_id, .. } => trigger_target(plan, standing, trigger_id),
        Step::Collect {
            objective_id,
            gathered: true,
            dropped: None,
            ..
        } => gathered_target(plan, standing, objective_id)
            .map(|(b, aside)| ("collect", b, Some(aside))),
        _ => None,
    }
}

/// The standing box that carries `tag`: a box of the engine's by its own
/// tag, or the one press box whose summon carries it among its riders'.
fn boxed(plan: &crate::compiler::plan::Plan<'_>, standing: &[Target], tag: &str) -> Option<Target> {
    let own = |g: &str| {
        standing
            .iter()
            .find(|t| matches!(&t.thing, Thing::Box { tag: h, .. } if h == g))
            .cloned()
    };
    own(tag).or_else(|| {
        plan.presses()
            .iter()
            .find(|q| {
                own(&q.tag).is_some()
                    && crate::compiler::pressable::box_tags(plan, q)
                        .iter()
                        .any(|t| t == tag)
            })
            .and_then(|q| own(&q.tag))
    })
}

/// **The click box of the press whose block stands in `cell`**, where that
/// box stands in every state the press can be in
/// ([`crate::compiler::pressable::PressPlan::boxed_always`]): the thing a hand
/// put to that block meets, so a use on the block is a use on the box. `None`
/// for a cell no press stands its block in, for a press over an area, and for
/// a press whose box comes and goes with its state: there the block takes the
/// use in one state and the box in another, and nothing here says which holds.
pub fn own_box(
    plan: &crate::compiler::plan::Plan<'_>,
    standing: &[Target],
    cell: [i32; 3],
) -> Option<Target> {
    plan.presses()
        .iter()
        .filter(|p| p.area.is_none() && p.boxed_always() && p.cells().contains(&cell))
        .find_map(|p| boxed(plan, standing, &p.tag))
}

/// **What a click trigger is aimed at** (the trigger arm of
/// [`press_target`]): its kind, the thing the press proofs say takes it, and
/// the tag of a box that stands aside while it is made. `None` for a trigger
/// that is no click or whose body nothing resolves. Read by the export, the
/// route proof's keep-out stance and a link's stand cells alike.
pub fn trigger_target(
    plan: &crate::compiler::plan::Plan<'_>,
    standing: &[Target],
    trigger_id: &str,
) -> Option<(&'static str, Target, Option<String>)> {
    use crate::compiler::pressable::{Body, press_of_trigger, trigger_body};
    let t = plan
        .emitted_triggers_unlocalized()
        .into_iter()
        .find(|t| t.id.as_str() == trigger_id)?;
    if !t.on.is_click() {
        return None;
    }
    let kind = t.on.kind();
    if let Some(n) = t.on.npc_target() {
        return boxed(
            plan,
            standing,
            &format!("dw_npc_{}", crate::compiler::plan::safe_local(n.as_str())),
        )
        .map(|b| (kind, b, None));
    }
    if let Some(a) = t.on.actor_target() {
        return boxed(
            plan,
            standing,
            &crate::compiler::bodies::answer_box_tag(a.as_str()),
        )
        .map(|b| (kind, b, None));
    }
    if let Some(a) = t.on.assembly_target() {
        return boxed(
            plan,
            standing,
            &format!("dw_asm_{}", crate::compiler::plan::safe_local(a.as_str())),
        )
        .map(|b| (kind, b, None));
    }
    match trigger_body(plan, &t) {
        Body::Block { cell, block } => Some((
            kind,
            if kind.starts_with("strike") {
                Target::block(cell)
            } else {
                Target::pressed(cell, &block)
            },
            press_of_trigger(plan, trigger_id).map(|p| p.tag.clone()),
        )),
        Body::Rides { tag, .. } => boxed(plan, standing, &tag).map(|b| (kind, b, None)),
        Body::Nothing => None,
    }
}

/// The input a press of `kind` is: a blow for a strike, a use otherwise.
pub fn input_of(kind: &str) -> Input {
    if kind.starts_with("strike") {
        Input::Strike
    } else {
        Input::Use
    }
}

/// **The scene a press is made in at the marks**: the world with everything
/// `standing` stands, the box `aside` set aside (an answer box while its
/// window is open, a press's own box over a block that reports its own use).
pub fn scene_at<'w>(world: &'w World, standing: &[Target], aside: Option<&str>) -> Scene<'w> {
    let mut scene = Scene::new(world);
    for t in standing {
        if !matches!((&t.thing, aside), (Thing::Box { tag, .. }, Some(a)) if tag == a) {
            scene.stand(t.thing.clone(), t.bx);
        }
    }
    scene
}

/// One press as the click question aims it: the target, the box that steps
/// aside while it is made, and the input.
pub type PressAim = (Target, Option<String>, Input);

/// **What a path's presses are aimed at** — each step [`press_target`]
/// aims, and each link's trigger ([`trigger_target`]) — with everything the
/// engine stands at its mark ([`standing`]). Built once; judged in a world by
/// [`PressReach`].
#[derive(Clone, Debug, Default)]
pub struct PressTargets {
    standing: Vec<Target>,
    steps: Vec<Option<PressAim>>,
    links: std::collections::BTreeMap<String, PressAim>,
}

impl PressTargets {
    /// No press at all.
    pub const fn empty() -> Self {
        PressTargets {
            standing: Vec::new(),
            steps: Vec::new(),
            links: std::collections::BTreeMap::new(),
        }
    }

    /// Presses stated outright: what stands, each step's press, each link's
    /// — a fixture's, where no plan holds them.
    pub fn from_parts(
        standing: Vec<Target>,
        steps: Vec<Option<PressAim>>,
        links: std::collections::BTreeMap<String, PressAim>,
    ) -> Self {
        PressTargets {
            standing,
            steps,
            links,
        }
    }

    /// The presses of `steps` and of every link `plan` declares.
    pub fn new(
        plan: &crate::compiler::plan::Plan<'_>,
        steps: &[crate::compiler::plan::Step],
    ) -> Self {
        let standing = standing(plan);
        let steps = steps
            .iter()
            .map(|s| press_target(plan, &standing, s).map(|(k, t, aside)| (t, aside, input_of(k))))
            .collect();
        let links = plan
            .links
            .iter()
            .filter_map(|l| {
                trigger_target(plan, &standing, &l.trigger_id)
                    .map(|(k, t, aside)| (l.trigger_id.clone(), (t, aside, input_of(k))))
            })
            .collect();
        PressTargets {
            standing,
            steps,
            links,
        }
    }

    /// Step `i`'s press, where it is one.
    pub fn step(&self, i: usize) -> Option<&PressAim> {
        self.steps.get(i)?.as_ref()
    }

    /// A link's press, by its trigger.
    pub fn link(&self, trigger: &str) -> Option<&PressAim> {
        self.links.get(trigger)
    }

    /// These presses judged in `world`.
    pub fn reach<'a>(&'a self, world: &'a World) -> PressReach<'a> {
        PressReach { world, t: self }
    }
}

/// **Whether a body standing in a cell makes a press** — the one answer
/// every reader of "can the party make this press from here" asks: a click
/// from the cell's eye that [`meets`] the target first among everything the
/// engine stands at its mark, the target's aside box set aside.
#[derive(Clone, Copy)]
pub struct PressReach<'a> {
    world: &'a World,
    t: &'a PressTargets,
}

impl<'a> PressReach<'a> {
    /// Whether a body in `cell` makes `aimed`.
    pub fn makes_aimed(&self, aimed: &PressAim, cell: [i32; 3]) -> bool {
        let (t, aside, input) = aimed;
        let scene = scene_at(self.world, &self.t.standing, aside.as_deref());
        meets(&scene, Eye::Foot(cell), t, *input).meets()
    }

    /// Whether step `i` is a press the question aims.
    pub fn is_press(&self, i: usize) -> bool {
        self.t.step(i).is_some()
    }

    /// Whether a body in `cell` makes step `i`'s press: `None` for a step
    /// that is no press.
    pub fn makes(&self, i: usize, cell: [i32; 3]) -> Option<bool> {
        self.t.step(i).map(|a| self.makes_aimed(a, cell))
    }

    /// Whether an eye at `eye` (a rider's, a seat's) makes step `i`'s
    /// press: `None` for a step that is no press.
    pub fn makes_from(&self, i: usize, eye: Eye) -> Option<bool> {
        let (t, aside, input) = self.t.step(i)?;
        let scene = scene_at(self.world, &self.t.standing, aside.as_deref());
        Some(meets(&scene, eye, t, *input).meets())
    }

    /// Whether a body in `cell` makes the press of link `trigger`: `None`
    /// for a link whose trigger is no click the question aims.
    pub fn makes_link(&self, trigger: &str, cell: [i32; 3]) -> Option<bool> {
        self.t.link(trigger).map(|a| self.makes_aimed(a, cell))
    }

    /// **Whether a body in `cell` completes step `i` of `steps` without
    /// walking further**: the press's own answer ([`Self::makes`]) for a
    /// press, else [`crate::compiler::plan::Step::completes_from`].
    pub fn completes_from(
        &self,
        steps: &[crate::compiler::plan::Step],
        i: usize,
        cell: [i32; 3],
    ) -> bool {
        match self.makes(i, cell) {
            Some(m) => m,
            None => steps.get(i).is_some_and(|s| s.completes_from(cell)),
        }
    }
}

/// **What a `collect` got by a use on a body is aimed at** — the body of the
/// first actor its use is owed on ([`crate::compiler::bodies::owed_uses`]),
/// as `standing` stands it — and the tag of the answer box that steps aside
/// while the collect is open. The one answer [`press_target`] gives the
/// export and the route proof's stance for the collect is chosen by
/// (`nav::fix_stances`). `None` for a collect no use on a body is owed.
pub fn gathered_target(
    plan: &crate::compiler::plan::Plan<'_>,
    standing: &[Target],
    objective: &str,
) -> Option<(Target, String)> {
    let u = crate::compiler::bodies::owed_uses(plan.campaign)
        .into_iter()
        .find(|u| u.objective == objective)?;
    standing
        .iter()
        .find(|t| t.thing == Thing::Body(u.actor.id.as_str().to_string()))
        .cloned()
        .map(|b| {
            (
                b,
                crate::compiler::bodies::answer_box_tag(u.actor.id.as_str()),
            )
        })
}

/// **How far the eye in `cell` is from the nearest point of `bx`**, in
/// blocks: the measure a reach is held to ([`meets`]), for a refusal that
/// names how far out of reach the nearest stance is.
pub fn eye_gap(world: &World, eye: Eye, bx: &BodyBox) -> f64 {
    gap(eye.point(world), bx)
}

/// **What the click question answered of the presses the paths perform**
/// (spec-0147 §16, round 2): per press step of every walked path, asked from
/// the stance the route proof's leg into the step ends at.
#[derive(Clone, Debug, Default)]
pub struct Agreement {
    /// Paths read.
    pub paths: usize,
    /// Press steps on them (the denominator), by kind.
    pub presses: std::collections::BTreeMap<&'static str, usize>,
    /// Of those, the steps a walked leg ends in.
    pub asked: usize,
    /// Of those, the clicks that meet their target with nothing standing in
    /// the way — the question the press proofs ask.
    pub sighted: usize,
    /// Of those, the clicks that meet it first among everything the engine
    /// stands at its mark ([`standing`]).
    pub first: usize,
    /// Press steps no walked leg ends in: carried to, or made from a seat.
    pub unwalked: usize,
    /// Each asked click that does not meet its target, named.
    pub misses: Vec<String>,
}

impl Agreement {
    /// The binding line, zeroes included.
    pub fn line(&self) -> String {
        let total: usize = self.presses.values().sum();
        let kinds: Vec<String> = self
            .presses
            .iter()
            .map(|(k, n)| format!("{n} {k}"))
            .collect();
        format!(
            "click agreement (spec-0147 §5.3): {total} press step(s) on {} path(s) ({}); {} asked \
             from the stance the route proof's leg ends at, {} meeting the target with nothing \
             standing, {} meeting it first among the bodies and boxes at their marks; {} with no \
             walked leg into it{}{}",
            self.paths,
            if kinds.is_empty() {
                "none".to_string()
            } else {
                kinds.join(", ")
            },
            self.asked,
            self.sighted,
            self.first,
            self.unwalked,
            if self.misses.is_empty() {
                ""
            } else {
                "; not met: "
            },
            self.misses.join("; ")
        )
    }
}

/// [`Agreement`] over `paths` — each `(slug, steps, legs)` — in `world`.
pub fn agreement(
    plan: &crate::compiler::plan::Plan<'_>,
    world: &World,
    paths: &[(
        String,
        Vec<crate::compiler::plan::Step>,
        Vec<crate::compiler::nav::LegRoute>,
    )],
) -> Agreement {
    let standing = standing(plan);
    let mut a = Agreement {
        paths: paths.len(),
        ..Agreement::default()
    };
    for (slug, steps, legs) in paths {
        for (i, step) in steps.iter().enumerate() {
            let Some((kind, target, aside)) = press_target(plan, &standing, step) else {
                continue;
            };
            *a.presses.entry(kind).or_default() += 1;
            let Some(leg) = legs.iter().rev().find(|l| l.to_step == i) else {
                a.unwalked += 1;
                continue;
            };
            let Some(&cell) = leg.cells.last() else {
                a.unwalked += 1;
                continue;
            };
            a.asked += 1;
            let owned = leg.proven_world(world);
            let w: &World = owned.as_ref().unwrap_or(world);
            let empty = Scene::new(w);
            let sight = meets(&empty, Eye::Foot(cell), &target, Input::Use);
            if sight.meets() {
                a.sighted += 1;
            }
            let full = scene_at(w, &standing, aside.as_deref());
            let v = meets(&full, Eye::Foot(cell), &target, Input::Use);
            if v.meets() {
                a.first += 1;
            } else {
                a.misses.push(format!(
                    "`{slug}` step {i} ({kind}, {}) from {cell:?} meets {}",
                    target.thing.describe(),
                    v.describe(&target)
                ));
            }
        }
    }
    a
}

// ---------------------------------------------------------------------------
// The private parts: the reach, the sampler, the ray's entry into a box.
// ---------------------------------------------------------------------------

/// Whether `eye` is within `reach` of the nearest point of `bx` — the measure
/// the server reads a block use and an entity interaction by
/// (`Player.isWithinBlockInteractionRange`, `isWithinEntityInteractionRange`:
/// the eye to the target's box).
fn within(eye: [f64; 3], bx: &BodyBox, reach: f64) -> bool {
    gap(eye, bx) <= reach
}

/// The distance from `eye` to the nearest point of `bx`.
fn gap(eye: [f64; 3], bx: &BodyBox) -> f64 {
    let gap = |e: f64, lo: f64, hi: f64| (lo - e).max(e - hi).max(0.0);
    let d = [
        gap(eye[0], bx.lo[0], bx.hi[0]),
        gap(eye[1], bx.lo[1], bx.hi[1]),
        gap(eye[2], bx.lo[2], bx.hi[2]),
    ];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

/// The points of an area over `lo..=hi` a click is aimed at, in the order
/// they are tried: each cell of its top face, nearest the eye first (ties in
/// cell order), at that cell's own aims ([`aims`]) — a use lands on the tile
/// it enters wherever on the face it is aimed, so every top cell is a point
/// the click can be made at, and the area's stance (`nav::area_click`) is
/// chosen by these same aims.
fn area_aims(lo: [i32; 3], hi: [i32; 3], eye: [f64; 3]) -> Vec<[f64; 3]> {
    let mut cells: Vec<[i32; 3]> = Vec::new();
    for x in lo[0]..=hi[0] {
        for z in lo[2]..=hi[2] {
            cells.push([x, hi[1], z]);
        }
    }
    let d = |c: &[i32; 3]| -> f64 {
        (0..3)
            .map(|i| (f64::from(c[i]) + 0.5 - eye[i]).powi(2))
            .sum::<f64>()
    };
    cells.sort_by(|a, b| d(a).total_cmp(&d(b)).then(a.cmp(b)));
    cells
        .into_iter()
        .flat_map(|c| aims(&BodyBox::block(c)))
        .collect()
}

/// The points of `bx` a click is aimed at, in the order they are tried: the
/// centre, then the eight corners pulled inward (a tenth of a block, or a
/// quarter of a side too thin for that).
fn aims(bx: &BodyBox) -> Vec<[f64; 3]> {
    let mid = |i: usize| (bx.lo[i] + bx.hi[i]) / 2.0;
    let inset = |i: usize| (0.1f64).min((bx.hi[i] - bx.lo[i]) / 4.0);
    let mut out = vec![[mid(0), mid(1), mid(2)]];
    for dx in [bx.lo[0] + inset(0), bx.hi[0] - inset(0)] {
        for dy in [bx.lo[1] + inset(1), bx.hi[1] - inset(1)] {
            for dz in [bx.lo[2] + inset(2), bx.hi[2] - inset(2)] {
                out.push([dx, dy, dz]);
            }
        }
    }
    out
}

/// Whether the line from `eye` to `aim` crosses no solid cell but the eye's
/// own (`own`, or the cell the eye is in when it has none) and the cells `bx`
/// stands in: every cell the line passes through for a length, walked
/// exactly (a line sampled each tenth of a block missed a corner it cut).
fn clear(world: &World, eye: [f64; 3], own: Option<[i32; 3]>, bx: &BodyBox, aim: [f64; 3]) -> bool {
    let p = own.unwrap_or_else(|| eye.map(|v| v.floor() as i32));
    let cells = bx.cells();
    let d = [aim[0] - eye[0], aim[1] - eye[1], aim[2] - eye[2]];
    // Every cell the segment from the eye to the aim passes through for a
    // length, in order (a voxel walk, as the client's `traverseBlocks` does):
    // the parameter `t` runs from 0 at the eye to 1 at the aim. A crossing
    // through an edge or a corner steps every axis it crosses at once, so a
    // cell the segment only touches along a line is not entered.
    let mut c = eye.map(|v| v.floor() as i32);
    let mut next = [f64::INFINITY; 3];
    let mut delta = [f64::INFINITY; 3];
    let mut step = [0i32; 3];
    for i in 0..3 {
        if d[i].abs() > 1e-12 {
            step[i] = if d[i] > 0.0 { 1 } else { -1 };
            let edge = if d[i] > 0.0 {
                f64::from(c[i]) + 1.0
            } else {
                f64::from(c[i])
            };
            next[i] = (edge - eye[i]) / d[i];
            delta[i] = 1.0 / d[i].abs();
        }
    }
    loop {
        let t = next[0].min(next[1]).min(next[2]);
        // The aim is reached: what lies at or past it is the target's.
        if t >= 1.0 - 1e-9 {
            return true;
        }
        for i in 0..3 {
            if next[i] - t <= 1e-12 {
                c[i] += step[i];
                next[i] += delta[i];
            }
        }
        if !(c == p || cells.contains(&c) || !world.solid_at(c)) {
            return false;
        }
    }
}

/// The distance from `eye`, along the ray through `aim`, at which the ray
/// enters `bx`; `0` when the eye is inside it; `None` when the ray, cast on
/// past `aim` without end, never enters it.
fn entry(eye: [f64; 3], aim: [f64; 3], bx: &BodyBox) -> Option<f64> {
    let d = [aim[0] - eye[0], aim[1] - eye[1], aim[2] - eye[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if len == 0.0 {
        return Some(0.0);
    }
    let u = d.map(|v| v / len);
    let (mut t0, mut t1) = (0.0f64, f64::INFINITY);
    for i in 0..3 {
        if u[i].abs() < 1e-12 {
            if eye[i] < bx.lo[i] || eye[i] > bx.hi[i] {
                return None;
            }
            continue;
        }
        let a = (bx.lo[i] - eye[i]) / u[i];
        let b = (bx.hi[i] - eye[i]) / u[i];
        let (near, far) = if a < b { (a, b) } else { (b, a) };
        t0 = t0.max(near);
        t1 = t1.min(far);
        if t0 > t1 {
            return None;
        }
    }
    Some(t0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A solid floor at `y - 1` and ceiling at `y + 2` over `[0,w) × [0,d)`,
    /// with `walls` solid.
    fn floored(w: i32, d: i32, y: i32, walls: &[[i32; 3]]) -> World {
        let mut solid = BTreeSet::new();
        for x in 0..w {
            for z in 0..d {
                solid.insert([x, y - 1, z]);
                solid.insert([x, y + 2, z]);
            }
        }
        solid.extend(walls.iter().copied());
        World::from_solid_cells(solid)
    }

    /// A 9 x 9 floor at y=64 (standing at 65), a ceiling at 67.
    fn hall() -> World {
        floored(9, 9, 65, &[])
    }

    fn body(cell: [i32; 3], w: f64, h: f64) -> BodyBox {
        let [x, y, z] = cell.map(f64::from);
        BodyBox {
            lo: [x + 0.5 - w / 2.0, y, z + 0.5 - w / 2.0],
            hi: [x + 0.5 + w / 2.0, y + h, z + 0.5 + w / 2.0],
        }
    }

    /// A click from the west at a block's centre lands on its west face, on
    /// the plane of that face; from above, on its top.
    #[test]
    fn a_click_lands_on_the_face_toward_the_eye() {
        let w = hall();
        let cell = [5, 65, 4];
        let bx = BodyBox::block(cell);
        let aim = [5.5, 65.5, 4.5];
        let (p, face) = lands(&w, Eye::Foot([3, 65, 4]), &bx, aim).unwrap();
        assert_eq!(face, "west");
        assert!((p[0] - 5.0).abs() < 1e-9, "{p:?}");
        let (p, face) = lands(&w, Eye::At([5.5, 67.5, 4.5]), &bx, aim).unwrap();
        assert_eq!(face, "up");
        assert!((p[1] - 66.0).abs() < 1e-9, "{p:?}");
        assert!(lands(&w, Eye::At([5.5, 65.5, 4.5]), &bx, aim).is_none());
    }

    /// **A door's half is never aimed at through its other half**: from every
    /// cell round it, every half of a door in every way it stands, shut or
    /// open, is met on the point the pick of the whole door meets first. The
    /// face between the halves is a point of the lower panel's own outline
    /// that the upper panel covers.
    #[test]
    fn a_door_is_pressed_on_a_face_the_other_half_leaves_bare() {
        let w = floored(9, 9, 65, &[]);
        let cell = [4, 65, 4];
        let (mut met, mut seam) = (0, 0);
        for facing in ["north", "south", "east", "west"] {
            for hinge in ["left", "right"] {
                for open in [false, true] {
                    let half = |h: &str| {
                        format!(
                            "minecraft:oak_door[facing={facing},half={h},hinge={hinge},open={open},powered=false]"
                        )
                    };
                    let halves = [
                        Target::pressed(cell, &half("lower")),
                        Target::pressed([4, 66, 4], &half("upper")),
                    ];
                    let whole: Vec<BodyBox> = halves
                        .iter()
                        .flat_map(|t| t.pressed.as_ref().unwrap().boxes.clone())
                        .collect();
                    for (dx, dz) in (-2..=2).flat_map(|x| (-2..=2).map(move |z| (x, z))) {
                        if (dx, dz) == (0, 0) {
                            continue;
                        }
                        let eye = Eye::Foot([4 + dx, 65, 4 + dz]);
                        for t in &halves {
                            let Verdict::Meets { aim } = meets(&Scene::new(&w), eye, t, Input::Use)
                            else {
                                continue;
                            };
                            met += 1;
                            seam += usize::from((aim[1] - 66.0).abs() < 1e-9);
                            let (_, p, _) = first_hit(eye.point(&w), aim, &whole).unwrap();
                            assert!(
                                dist(p, aim) < 1e-6,
                                "{} from {eye:?}: aimed at {aim:?}, the door is met at {p:?}",
                                t.pressed.as_ref().unwrap().state
                            );
                        }
                    }
                }
            }
        }
        assert!(met > 300, "{met} presses judged");
        assert_eq!(seam, 0, "no press is aimed at the face between the halves");
    }

    /// The face and height a use on `state` lands at from `eye`, aimed as the
    /// click question aims it at the block in `cell`: whether the game takes
    /// it ([`delvewright_dsl::blockshape::press_faces`]).
    fn taken(
        w: &World,
        eye: Eye,
        cell: [i32; 3],
        target: &Target,
        aim: [f64; 3],
        state: &str,
    ) -> (bool, &'static str) {
        let (p, face) = lands_on(w, eye, target, aim).expect("the click lands");
        let i = FACES.iter().position(|f| *f == face).unwrap();
        let takes =
            delvewright_dsl::blockshape::press_faces(state).takes(i, p[1] - f64::from(cell[1]));
        (takes, face)
    }

    /// The press of round 4's red: a floor bell facing south, clicked from
    /// the cell beside it on its own floor. Aimed at the cell, as the export
    /// aimed it, the click lands on its top, which never rings (red before:
    /// can only turn the bot's walk red; and the build exported a press no
    /// click from that stance rings, so a proof could pass that a player
    /// cannot make — it can let something ship). Aimed by the face rule, no
    /// face of the bell's that rings is turned toward that eye: the click
    /// question says so, and finds the stance north or south of it, from
    /// which the click lands on a ringing face below 0.8124 of its height.
    #[test]
    fn a_floor_bell_is_rung_on_a_face_of_its_axis() {
        let state = "minecraft:bell[attachment=floor,facing=south]";
        let w = floored(9, 9, 65, &[[4, 65, 4]]);
        let cell = [4, 65, 4];
        let eye = Eye::Foot([3, 65, 4]);
        let cellwise = Target::block(cell);
        let Verdict::Meets { aim } = meets(&Scene::new(&w), eye, &cellwise, Input::Use) else {
            panic!("the cell is met from beside it");
        };
        assert_eq!(taken(&w, eye, cell, &cellwise, aim, state), (false, "up"));
        let pressed = Target::pressed(cell, state);
        assert_eq!(
            meets(&Scene::new(&w), eye, &pressed, Input::Use),
            Verdict::NoFace
        );
        let walk = w.walk_region(&[[0, 65, 0]]);
        let c = stance(&Scene::new(&w), &pressed, Input::Use, &walk, [3, 65, 4])
            .expect("a ringing stance");
        let (ok, face) = taken(&w, Eye::Foot(c.stance), cell, &pressed, c.aim, state);
        assert!(
            ok && (face == "north" || face == "south"),
            "{face} from {:?}",
            c.stance
        );
    }

    /// A wall bell (single, facing north: its bracket along z) rings only on
    /// its east and west faces. From the cell beside it the eye looks down
    /// on it: aimed at the cell, the click lands on the cell's top (red
    /// before, both directions as the floor bell's); aimed by the face rule
    /// it lands on the bell's own east face, which rings.
    #[test]
    fn a_wall_bell_is_rung_across_its_bracket() {
        let state = "minecraft:bell[attachment=single_wall,facing=north]";
        let w = floored(9, 9, 65, &[]);
        let cell = [4, 65, 4];
        let eye = Eye::Foot([5, 65, 4]);
        let cellwise = Target::block(cell);
        let Verdict::Meets { aim } = meets(&Scene::new(&w), eye, &cellwise, Input::Use) else {
            panic!("the cell is met");
        };
        assert_eq!(taken(&w, eye, cell, &cellwise, aim, state), (false, "up"));
        let pressed = Target::pressed(cell, state);
        let Verdict::Meets { aim } = meets(&Scene::new(&w), eye, &pressed, Input::Use) else {
            panic!("a ringing face is met");
        };
        assert_eq!(taken(&w, eye, cell, &pressed, aim, state), (true, "east"));
    }

    /// A ceiling bell rings on any side and never on its underside. From the
    /// cell straight below it, aimed at the cell, the click lands on its
    /// bottom (red before); by the face rule no side is turned toward that
    /// eye, and the stance beside it rings it on a side.
    #[test]
    fn a_ceiling_bell_is_rung_on_a_side() {
        let state = "minecraft:bell[attachment=ceiling,facing=north]";
        let mut solid = BTreeSet::new();
        for x in 0..9 {
            for z in 0..9 {
                solid.insert([x, 64, z]);
                solid.insert([x, 68, z]);
            }
        }
        let w = World::from_solid_cells(solid);
        let cell = [4, 67, 4];
        let eye = Eye::Foot([4, 65, 4]);
        let cellwise = Target::block(cell);
        let Verdict::Meets { aim } = meets(&Scene::new(&w), eye, &cellwise, Input::Use) else {
            panic!("the cell is met from below");
        };
        assert_eq!(taken(&w, eye, cell, &cellwise, aim, state), (false, "down"));
        let pressed = Target::pressed(cell, state);
        assert_eq!(
            meets(&Scene::new(&w), eye, &pressed, Input::Use),
            Verdict::NoFace
        );
        let walk = w.walk_region(&[[0, 65, 0]]);
        let c = stance(&Scene::new(&w), &pressed, Input::Use, &walk, [4, 65, 4]).expect("a side");
        let (ok, face) = taken(&w, Eye::Foot(c.stance), cell, &pressed, c.aim, state);
        assert!(
            ok && !matches!(face, "up" | "down"),
            "{face} from {:?}",
            c.stance
        );
    }

    /// A lever and a button take a use on every face: the face rule changes
    /// nothing of whether the game takes the click (already correct, by the
    /// table holding neither). What it changes is where the click is aimed:
    /// a point of the block's own outline, the one the client's pick meets,
    /// not of its cell.
    #[test]
    fn a_lever_and_a_button_take_any_face_of_their_outline() {
        let w = floored(9, 9, 65, &[[3, 65, 4], [3, 66, 4]]);
        for (state, cell, from) in [
            (
                "minecraft:lever[face=floor,facing=north,powered=false]",
                [4, 65, 4],
                [5, 65, 4],
            ),
            (
                "minecraft:stone_button[face=wall,facing=east,powered=false]",
                [4, 66, 4],
                [6, 65, 4],
            ),
        ] {
            assert_eq!(
                delvewright_dsl::blockshape::press_faces(state),
                delvewright_dsl::blockshape::PressFaces::ANY
            );
            let eye = Eye::Foot(from);
            let cellwise = Target::block(cell);
            let Verdict::Meets { aim } = meets(&Scene::new(&w), eye, &cellwise, Input::Use) else {
                panic!("{state}: the cell is met");
            };
            assert!(taken(&w, eye, cell, &cellwise, aim, state).0, "{state}");
            let pressed = Target::pressed(cell, state);
            let Verdict::Meets { aim } = meets(&Scene::new(&w), eye, &pressed, Input::Use) else {
                panic!("{state}: its outline is met");
            };
            let (p, _) = lands_on(&w, eye, &pressed, aim).unwrap();
            let on = pressed
                .pressed
                .as_ref()
                .unwrap()
                .boxes
                .iter()
                .any(|b| (0..3).all(|i| p[i] >= b.lo[i] - 1e-9 && p[i] <= b.hi[i] + 1e-9));
            assert!(on, "{state}: {p:?} lies on its outline");
            assert!(taken(&w, eye, cell, &pressed, aim, state).0, "{state}");
        }
    }

    #[test]
    fn a_click_on_an_open_floor_meets_its_body() {
        let w = hall();
        let t = Target {
            thing: Thing::Body("npc/a".into()),
            bx: body([4, 65, 4], 0.6, 1.8),
            pressed: None,
        };
        let v = meets(&Scene::new(&w), Eye::Foot([2, 65, 4]), &t, Input::Use);
        assert!(v.meets(), "{v:?}");
        assert!(reaches(&w, Eye::Foot([2, 65, 4]), &t.bx, INTERACTION_REACH));
    }

    /// The live gallery walk of the closing round: from the skiff's seat the
    /// spark's hand on the slip stone was aimed at the stone's south face near
    /// its east edge, and the line to that point cuts the corner of the rim
    /// block south of it for a sixtieth of a block. Sampled each tenth of a
    /// block, the sight rule stepped over that corner and passed; the
    /// client's pick met the neighbour's east face first (the bot: "the click
    /// lands on the east face of polished_deepslate at [517,65,143], not the
    /// south face of [517,65,142]"). Red before: a proof passed that no
    /// player can make, so it could let something ship. Walked cell by cell,
    /// the line is blocked; a line that only touches a cell along an edge is
    /// not.
    #[test]
    fn a_line_that_cuts_a_corner_of_a_solid_cell_is_blocked() {
        let w = World::from_solid_cells(BTreeSet::from([[5, 64, 2], [5, 64, 3]]));
        let target = BodyBox::block([5, 64, 2]);
        let eye = [7.5, 66.2, 5.5];
        assert!(!clear(&w, eye, None, &target, [5.99, 64.9, 3.0]));
        // Clear of the corner, a point well inside the face is blocked too:
        // the whole south face is behind its neighbour.
        assert!(!clear(&w, eye, None, &target, [5.5, 64.5, 3.0]));
        // The top face, over which nothing stands, is in sight.
        assert!(clear(&w, eye, None, &target, [5.9, 65.0, 2.9]));
        // A line through the corner two cells share touches neither's inside.
        let edge = World::from_solid_cells(BTreeSet::from([[1, 0, 0], [0, 0, 1]]));
        assert!(clear(
            &edge,
            [0.5, 0.5, 0.5],
            None,
            &BodyBox::block([2, 0, 2]),
            [2.5, 0.5, 2.5]
        ));
    }

    /// The live gallery walk of the closing round: a salmon in the basin,
    /// clicked from the rim above it. The ray at its box's centre enters the
    /// box 3.02 blocks from the eye, past the entity reach, and the pinned
    /// client's pick misses (the bot: "the click meets nothing within 3
    /// blocks"); the ray at its nearest corner enters it within the reach.
    /// Red before: the click question answered `Meets` at the centre, because
    /// it judged the reach by the box's nearest point and not by where the
    /// ray it aims along enters — a proof passed that no player can make, so
    /// it could let something ship. Now an aim whose ray enters past the
    /// reach is never taken, and a body no ray reaches within it is out of
    /// reach.
    #[test]
    fn a_body_is_met_only_where_the_ray_enters_it_within_reach() {
        let mut solid = BTreeSet::new();
        for x in 0..9 {
            for z in 0..9 {
                solid.insert([x, 63, z]);
            }
        }
        // The rim the eye stands on, a block over the floor the body lies on.
        for z in 0..9 {
            solid.insert([1, 64, z]);
        }
        let w = World::from_solid_cells(solid);
        // A salmon's box (0.7 x 0.4), two cells along and one across, a block
        // below the rim's top, as the gallery's basin holds it.
        let t = Target {
            thing: Thing::Body("actor/salmon".into()),
            bx: body([2, 64, 3], 0.7, 0.4),
            pressed: None,
        };
        let eye = Eye::Foot([1, 65, 1]);
        let e = eye.point(&w);
        let centre = entry(e, [2.5, 64.2, 3.5], &t.bx).unwrap();
        assert!(centre > INTERACTION_REACH, "{centre}");
        let Verdict::Meets { aim } = meets(&Scene::new(&w), eye, &t, Input::Use) else {
            panic!("the body is met at a point within the reach");
        };
        let t_in = entry(e, aim, &t.bx).unwrap();
        assert!(
            t_in <= INTERACTION_REACH,
            "aimed at {aim:?}, entered at {t_in}"
        );
        // Two cells back, no ray enters it within the reach.
        let far = Eye::Foot([1, 65, 0]);
        assert_eq!(
            meets(&Scene::new(&w), far, &t, Input::Use),
            Verdict::OutOfReach
        );
    }

    #[test]
    fn a_planted_box_in_front_of_the_target_is_named() {
        let w = hall();
        let t = Target {
            thing: Thing::Body("actor/a".into()),
            bx: body([5, 65, 4], 0.6, 1.8),
            pressed: None,
        };
        let planted = Thing::Box {
            tag: "dw_npc_b".into(),
            owner: BoxOwner::Dialogue,
        };
        let scene = Scene::new(&w).with(planted.clone(), body([4, 65, 4], 1.0, 2.0));
        let v = meets(&scene, Eye::Foot([3, 65, 4]), &t, Input::Strike);
        assert_eq!(
            v,
            Verdict::Taken {
                aim: [5.5, 65.9, 4.5],
                by: Some(planted.clone())
            }
        );
        assert!(v.describe(&t).contains("dw_npc_b"), "{}", v.describe(&t));
        // Taken out of the scene, the same click meets its target.
        assert!(meets(&Scene::new(&w), Eye::Foot([3, 65, 4]), &t, Input::Strike).meets());
        // Every stance on the near side is taken; one round the box is not.
        let walk = w.walk_region(&[[0, 65, 0]]);
        let s = stance(&scene, &t, Input::Strike, &walk, [3, 65, 4]).expect("a stance round it");
        assert!(meets(&scene, Eye::Foot(s.stance), &t, Input::Strike).meets());
        assert_ne!(s.stance, [3, 65, 4]);
    }

    #[test]
    fn an_enclosing_box_takes_the_click_meant_for_its_body() {
        let w = hall();
        let t = Target {
            thing: Thing::Body("actor/a".into()),
            bx: body([4, 65, 4], 0.6, 1.8),
            pressed: None,
        };
        let answer = Thing::Box {
            tag: "dw_abody_a".into(),
            owner: BoxOwner::Answer,
        };
        let scene = Scene::new(&w).with(answer.clone(), body([4, 65, 4], 1.0, 2.0));
        let walk = w.walk_region(&[[0, 65, 0]]);
        let no = stance(&scene, &t, Input::Use, &walk, [2, 65, 4]).expect_err("boxed from all");
        let (_, v) = no.tried.expect("a stance was tried");
        assert!(matches!(v, Verdict::Taken { by: Some(ref b), .. } if *b == answer));
        // Aimed at the box itself, the same click meets it.
        let boxed = Target {
            thing: answer,
            bx: body([4, 65, 4], 1.0, 2.0),
            pressed: None,
        };
        assert!(meets(&scene, Eye::Foot([2, 65, 4]), &boxed, Input::Use).meets());
    }

    #[test]
    fn a_block_wins_a_tie_and_an_entity_beyond_reach_is_a_miss() {
        let w = floored(9, 9, 65, &[[7, 65, 4]]);
        let t = Target::block([7, 65, 4]);
        // A box that is the block's own cell: the block wins the tie.
        let scene = Scene::new(&w).with(Thing::Body("x".into()), BodyBox::block([7, 65, 4]));
        let v = meets(&scene, Eye::Foot([5, 65, 4]), &t, Input::Use);
        assert!(v.meets(), "{v:?}");
        // A box met before the block but beyond the entity reach: a miss.
        let far = t;
        let pillar = BodyBox {
            lo: [6.95, 64.0, 4.0],
            hi: [7.5, 67.0, 5.0],
        };
        let scene = Scene::new(&w).with(Thing::Body("y".into()), pillar);
        match meets(&scene, Eye::Foot([3, 65, 4]), &far, Input::Use) {
            Verdict::Taken { by: None, .. } => {}
            other => panic!("expected a miss, got {other:?}"),
        }
    }

    #[test]
    fn a_wall_hides_and_reach_bounds() {
        let w = floored(9, 9, 65, &[[5, 65, 4]]);
        let t = Target::block([5, 65, 4]);
        assert!(meets(&Scene::new(&w), Eye::Foot([1, 65, 4]), &t, Input::Use).meets());
        let mut walled: Vec<[i32; 3]> = (0..9).flat_map(|z| [[3, 65, z], [3, 66, z]]).collect();
        walled.push([5, 65, 4]);
        let w = floored(9, 9, 65, &walled);
        assert_eq!(
            meets(&Scene::new(&w), Eye::Foot([1, 65, 4]), &t, Input::Use),
            Verdict::Unseen
        );
        let far = Target::block([8, 64, 8]);
        assert_eq!(
            meets(
                &Scene::new(&hall()),
                Eye::Foot([0, 65, 0]),
                &far,
                Input::Use
            ),
            Verdict::OutOfReach
        );
    }
}
