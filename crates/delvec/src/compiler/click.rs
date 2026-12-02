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
//! inward, sampled each tenth of a block, that crosses no solid cell but the
//! eye's own feet cell and the target's cells. Along the first such ray this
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
#[derive(Clone, Copy, Debug, PartialEq)]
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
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
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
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
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    /// The thing.
    pub thing: Thing,
    /// Its box, in world coordinates. A block's is its cell; an area's the
    /// whole of its box; a body's or an engine box's, the box it stands in.
    pub bx: BodyBox,
}

impl Target {
    /// The block in `cell`, boxed as its cell.
    pub fn block(cell: [i32; 3]) -> Self {
        Target {
            thing: Thing::Block(cell),
            bx: BodyBox::block(cell),
        }
    }

    /// The area over `lo..=hi`, boxed whole.
    pub fn area(lo: [i32; 3], hi: [i32; 3]) -> Self {
        Target {
            thing: Thing::Area(lo, hi),
            bx: BodyBox {
                lo: lo.map(f64::from),
                hi: [
                    f64::from(hi[0]) + 1.0,
                    f64::from(hi[1]) + 1.0,
                    f64::from(hi[2]) + 1.0,
                ],
            },
        }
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
#[derive(Clone)]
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
        self.things.push(Target { thing, bx });
        self
    }

    /// Stand `thing` in `bx`.
    pub fn stand(&mut self, thing: Thing, bx: BodyBox) {
        self.things.push(Target { thing, bx });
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
#[derive(Clone, Debug, PartialEq)]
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
    for aim in aims(&target.bx) {
        if !clear(world, e, eye.own(), &target.bx, aim) {
            continue;
        }
        let Some(t_target) = entry(e, aim, &target.bx) else {
            continue;
        };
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
    taken.unwrap_or(Verdict::Unseen)
}

/// **Whether an eye acts on a box at `reach`** with nothing standing in the
/// way: within `reach` of its nearest point, and in sight of it past every
/// solid cell but the eye's own and the box's. The question every press proof
/// that reads no body or box asks ([`meets`] over [`Scene::new`]).
pub fn reaches(world: &World, eye: Eye, bx: &BodyBox, reach: f64) -> bool {
    let e = eye.point(world);
    within(e, bx, reach)
        && aims(bx)
            .into_iter()
            .any(|a| clear(world, e, eye.own(), bx, a))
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

/// **The stance a click from which meets `target` first**: among the
/// standable cells of `walk` within the target's reach plus two, outside the
/// target's own cells, the one nearest `near` (ties in cell order) whose click
/// [`meets`] the target. A refusal names the nearest stance tried and what it
/// met instead.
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
                if !walk.contains(&c) || !world.is_standable(c) || own.contains(&c) {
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
    best.map(|(_, f)| (p, f))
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

/// **Everything the engine stands, each at its mark**: every press's click box
/// and every area's tiles (a box that stands in any of its states), every NPC's
/// body and dialogue box, every actor's body and, where it wears one, its answer
/// box, and every assembly's hitbox — in that order, each class in declaration
/// order. A body is stood at its declared mark; a body the story moves, at the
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
            bx: standing_box(cell, crate::compiler::nav::entity_dims(&entity)),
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
        });
    }
    for a in &c.quests.content.actors {
        let Some(cell) = plan.body_point(BodyRef::Actor(a)) else {
            continue;
        };
        out.push(Target {
            thing: Thing::Body(a.id.as_str().to_string()),
            bx: standing_box(cell, crate::compiler::nav::actor_body_dims(c, a)),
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
                    ),
                ),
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
    use crate::compiler::pressable::{
        Body, State, press_of_objective, press_of_trigger, trigger_body,
    };
    // The standing box that carries `tag`: a box of the engine's by its own
    // tag, or the one press box whose summon carries it among its riders'.
    let boxed = |tag: &str| {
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
    };
    match step {
        Step::Interact {
            area: Some((lo, hi)),
            ..
        } => Some(("interact", Target::area(*lo, *hi), None)),
        Step::Interact { objective_id, .. } => {
            let p = press_of_objective(plan, objective_id)?;
            if p.block_detects(State::Open) {
                Some(("interact", Target::block(p.cell), Some(p.tag.clone())))
            } else {
                boxed(&p.tag).map(|t| ("interact", t, None))
            }
        }
        Step::Trigger { trigger_id, .. } => {
            let t = plan
                .emitted_triggers_unlocalized()
                .into_iter()
                .find(|t| t.id.as_str() == trigger_id)?;
            if !t.on.is_click() {
                return None;
            }
            let kind = t.on.kind();
            if let Some(n) = t.on.npc_target() {
                return boxed(&format!(
                    "dw_npc_{}",
                    crate::compiler::plan::safe_local(n.as_str())
                ))
                .map(|b| (kind, b, None));
            }
            if let Some(a) = t.on.actor_target() {
                return boxed(&crate::compiler::bodies::answer_box_tag(a.as_str()))
                    .map(|b| (kind, b, None));
            }
            if let Some(a) = t.on.assembly_target() {
                return boxed(&format!(
                    "dw_asm_{}",
                    crate::compiler::plan::safe_local(a.as_str())
                ))
                .map(|b| (kind, b, None));
            }
            match trigger_body(plan, &t) {
                Body::Block { cell, .. } => Some((
                    kind,
                    Target::block(cell),
                    press_of_trigger(plan, trigger_id).map(|p| p.tag.clone()),
                )),
                Body::Rides { tag, .. } => boxed(&tag).map(|b| (kind, b, None)),
                Body::Nothing => None,
            }
        }
        Step::Collect {
            objective_id,
            gathered: true,
            dropped: None,
            ..
        } => {
            let u = crate::compiler::bodies::owed_uses(plan.campaign)
                .into_iter()
                .find(|u| u.objective == objective_id)?;
            standing
                .iter()
                .find(|t| t.thing == Thing::Body(u.actor.id.as_str().to_string()))
                .cloned()
                .map(|b| {
                    (
                        "collect",
                        b,
                        Some(crate::compiler::bodies::answer_box_tag(u.actor.id.as_str())),
                    )
                })
        }
        _ => None,
    }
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
            let mut full = Scene::new(w);
            for t in &standing {
                if !matches!((&t.thing, &aside), (Thing::Box { tag, .. }, Some(a)) if tag == a) {
                    full.stand(t.thing.clone(), t.bx);
                }
            }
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
    let gap = |e: f64, lo: f64, hi: f64| (lo - e).max(e - hi).max(0.0);
    let d = [
        gap(eye[0], bx.lo[0], bx.hi[0]),
        gap(eye[1], bx.lo[1], bx.hi[1]),
        gap(eye[2], bx.lo[2], bx.hi[2]),
    ];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() <= reach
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
/// stands in, sampled each tenth of a block.
fn clear(world: &World, eye: [f64; 3], own: Option<[i32; 3]>, bx: &BodyBox, aim: [f64; 3]) -> bool {
    let p = own.unwrap_or_else(|| eye.map(|v| v.floor() as i32));
    let cells = bx.cells();
    let d = [aim[0] - eye[0], aim[1] - eye[1], aim[2] - eye[2]];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let steps = (len / 0.1).ceil().max(1.0) as i32;
    (1..steps).all(|i| {
        let f = f64::from(i) / f64::from(steps);
        let c = [
            (eye[0] + d[0] * f).floor() as i32,
            (eye[1] + d[1] * f).floor() as i32,
            (eye[2] + d[2] * f).floor() as i32,
        ];
        c == p || cells.contains(&c) || !world.solid_at(c)
    })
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

    #[test]
    fn a_click_on_an_open_floor_meets_its_body() {
        let w = hall();
        let t = Target {
            thing: Thing::Body("npc/a".into()),
            bx: body([4, 65, 4], 0.6, 1.8),
        };
        let v = meets(&Scene::new(&w), Eye::Foot([2, 65, 4]), &t, Input::Use);
        assert!(v.meets(), "{v:?}");
        assert!(reaches(&w, Eye::Foot([2, 65, 4]), &t.bx, INTERACTION_REACH));
    }

    #[test]
    fn a_planted_box_in_front_of_the_target_is_named() {
        let w = hall();
        let t = Target {
            thing: Thing::Body("actor/a".into()),
            bx: body([5, 65, 4], 0.6, 1.8),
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
