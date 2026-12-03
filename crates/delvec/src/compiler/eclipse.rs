//! Body-eclipse proof: an NPC/actor body may not stand in front of an
//! interaction affordance (`DW0359`, build tier) — and no affordance may share a
//! cell with a sealed gate's answer hitboxes (`DW0422`, v0.8; see
//! [`check_seal_collisions`], same box arithmetic, same tier) or with **another
//! affordance** (`DW0878`; see [`check_affordance_contests`]).
//!
//! The three read one authority — [`affordances`] — so what they cover between
//! them is decided by which PAIR each names, never by which affordance classes
//! each remembered.
//!
//! ## The defect this exists for (owner playtest, island round 7)
//!
//! `npc/polyphemus` — a **warden**-bodied mannequin, 0.9 × 2.9 blocks — stands
//! on `anchor/fire-pit`. So does the `obj/harden` interact affordance, and so
//! does `obj/blind`'s. All three are entities in one cell, and the giant's body
//! is the biggest of them: the player's crosshair ray-picks the `Invulnerable`
//! NPC every time, the interaction entity behind it is never reached, and the
//! harden beat — a required objective — is **unreachable**. A campaign
//! soft-lock, with every other proof green.
//!
//! `DW0350` already forbids one shape of this: a `use` **trigger** sharing an
//! NPC's exact anchor. It is a symbolic DSL-tier check (same anchor name =
//! conflict) and it sees only triggers — an NPC body occluding an *objective's*
//! affordance, or an affordance in the cell next door that a 1.95-wide ravager's
//! shoulder covers, passed silently. This is the geometric statement of the same
//! rule, over the **assembled** world: bodies and affordances are boxes with
//! real sizes at real cells, and a body may not sit on (or immediately in front
//! of) an affordance box.
//!
//! ## The model
//!
//! * **Body.** An NPC's body is its `base_entity`'s standing hitbox
//!   ([`crate::compiler::nav::entity_dims`] — the one dims table in the compiler), or the
//!   player-model mannequin's 0.6 × 1.8 when the NPC declares a `skin` (the
//!   compiler then summons `minecraft:mannequin`, not the base entity). An
//!   actor's body is its `entity`, likewise. Horizontally the box is centred on
//!   its anchor cell's centre and is `width` across; vertically it rises
//!   `height` from the anchor cell's floor. `deferred` NPCs count: they arrive
//!   at the very same anchor later, and a soft-lock that starts at minute 30 is
//!   still a soft-lock.
//! * **Affordance.** Every right-click target the compiler summons is a
//!   `minecraft:interaction` standing on its anchor cell's column, two blocks
//!   tall, measured here as that column (`1.0 × 2.0`). The emitted box is the
//!   column one click-box margin larger on every face
//!   ([`crate::compiler::clickbox`]); the margin exists to beat the blocks in
//!   the column and never decides which cells a body or another box shares. Five
//!   sources, one shape: `interact` objectives, `use`/`strike` env triggers,
//!   `bonfire` rest affordances, `shortcut` unlock affordances, and trap /
//!   `timed-gate` `disarm` affordances.
//! * **Eclipse — error.** The two boxes overlap in all three axes. The
//!   affordance is inside the body; nothing the player can do with a crosshair
//!   reaches it.
//! * **Crowding — warning.** They do not overlap, but the horizontal gap
//!   between them is ≤ [`CROWD_GAP`] (1 block) and their vertical spans still
//!   overlap. Whether an adjacent body actually shadows the affordance depends
//!   on the approach angle the player happens to take, which the compiler
//!   cannot know — so it reports the measurement and leaves the verdict to the
//!   owner's QA hour (`Severity::Warning` is exactly for this). Two blocks of
//!   clearance is silent.
//!
//! ## Two exemptions, both about not inventing certainty
//!
//! **A `strike` trigger on an NPC's own anchor** summons no entity of its own:
//! `emit::strike_trigger_tags_at` puts the trigger's tag on the NPC's hitbox
//! instead, and `env_trigger_setup` suppresses the standalone summon. There is
//! no second entity to eclipse, so there is nothing here to report — the giant's
//! un-strikeable *body* is a different defect with a different fix (routing the
//! `attack` event through the NPC's own interaction), not a placement error.
//!
//! **A body the campaign ever moves** (`move-npc` / `move-actor`, at any nesting
//! depth) is skipped entirely. This is the *parked-body* rule: it reads a
//! declared standing anchor, which for a walker is only a starting mark. The
//! canonical shape is an NPC who stands on a lever from world init and walks
//! away on the very beat that arms it — a body and an affordance that coexist
//! for a few ticks and never block anything. Deciding those needs a timeline
//! ("is the body still there when the affordance goes live?"), and the compiler
//! will not guess one; [`crate::compiler::continuity`] takes the same no-false-certainty
//! stance about the same NPC lifecycle. The cost is a known blind spot — an NPC
//! *walked onto* an affordance and left there — which wants a `move-npc`
//! destination rule of its own, not a guess bolted onto this one.
//!
//! ## Why this is build tier, and not `analyze`
//!
//! Because its input is an anchor's **cell**, and a cell is not a document fact.
//! On a site plan the synthesized vocabulary is read off the DERIVED MASS —
//! [`crate::compiler::blockout`]'s `footing` and `station_cell` — for a reason that
//! module states in its own words: a box's floor centre *"is sometimes wrong — a
//! stair the plan hosts in that box legitimately stands on it — so an anchor
//! placed by arithmetic over the plan alone lands inside the massing perhaps one
//! box in five"*. On a prefab map the cell is what placement produces. Neither
//! exists at `validate` or at `analyze`, so this rule stated at either tier
//! would be a second implementation over positions nobody has computed. It runs
//! at the first point in the pipeline where its own inputs exist, which is also
//! why a slow build argues nothing here: the time is spent producing the cells,
//! upstream of every check that reads them.
//!
//! ## Prescription, and the fix that is never prescribed
//!
//! Move the NPC's anchor, or move the interaction's anchor. **Never** make the
//! NPC intangible/non-pickable to let clicks pass through it: an NPC the party
//! cannot click is an NPC they cannot talk to, which trades a dead objective for
//! a dead character. The affordance and the body each need their own cell.

use crate::compiler::failure::Failure;
use delvewright_dsl::Verb;
use std::collections::BTreeSet;

use delvewright_dsl::{Campaign, Diagnostic};

use crate::compiler::nav::entity_dims;
use crate::compiler::plan::Plan;
use delvewright_dsl::{DwCode, ExitTier};

delvewright_dsl::dw_code! {
    /// `DW0359`: an NPC or actor body stands on an interaction affordance, so the
    /// player's crosshair reaches the body instead of the affordance. A body
    /// immediately beside one is [`DW_BODY_CROWDING`].
    pub const DW_BODY_ECLIPSE: DwCode = DwCode::new("DW0359", ExitTier::Build, Kind::Claim(Claim::Performable));
}
delvewright_dsl::dw_code! {
    /// An NPC or actor body stands immediately in front of an interaction
    /// affordance, close enough to shadow it from some approach angles. Which
    /// angles a player takes is not something the compiler can know, so it is an
    /// advisory (exit 0).
    pub const DW_BODY_CROWDING: DwCode = DwCode::new("DW1181", ExitTier::Build, Kind::Report(Intent::BodiesApart));
}

delvewright_dsl::dw_code! {
    /// `DW0422`: a **pressable body's hitbox** shares a cell with another
    /// compiler-owned interaction affordance (DSL v0.8; widened to the whole
    /// pressable class in v0.11).
    ///
    /// A compiler-owned press body is one `minecraft:interaction` per clickable cell
    /// of the thing being pressed. Any other affordance whose own 1.0 × 2.0 box
    /// occupies one of those cells is in an exact ray-pick contest with it, and the
    /// client resolves such a contest by iteration order — so one of the two silently
    /// stops receiving clicks, which is precisely the defect (`DESIGN.md`, island
    /// round 13) that made a second hitbox on the boulder unshippable. Triggers
    /// anchored **on the body itself** are not a collision: they ride its hitboxes and
    /// summon nothing (`emit::env_trigger_setup`), the same merge
    /// `strike`-on-an-NPC's-anchor has used since round 6.
    ///
    /// **Two things about the binding.** It walks [`pressable_bodies`] — seals *and*
    /// sealed shortcut doors — because a ray-pick contest is a property of having
    /// hitboxes, not of the verb that first had them; keyed to `close-gate` it
    /// examined zero objects on any campaign whose only pressable thing was a door.
    /// And the contest is tested against the **cell**, not the emitted `1.02f` box:
    /// the protrusion exists to beat the block the body stands in, and
    /// `clickbox::CLICK_MARGIN`'s own contract is that a hundredth of a block never reaches
    /// into a neighbouring cell's affordances.
    pub const DW_SEAL_HITBOX_COLLISION: DwCode = DwCode::new("DW0422", ExitTier::Build, Kind::Claim(Claim::Performable));
}

delvewright_dsl::dw_code! {
    /// `DW0878`: **two interaction affordances stand on one cell** — two
    /// `minecraft:interaction` boxes the party clicks, coincident, so the pick ray is
    /// an exact tie.
    ///
    /// The pair `DW0359`, `DW0422` and `DW0489` between them do not reach. Each of
    /// the three names one side of its pair:
    ///
    /// * `DW0359` needs one side to be a standing **body** (an NPC or actor at an
    ///   anchor) — here neither side is a body;
    /// * `DW0422` needs one side to be a compiler-owned **pressable body** (a
    ///   `close-gate` seal's shell, a sealed shortcut door) — here neither side is;
    /// * `DW0489` needs both sides to be **NPCs in the cast ledger**, and its whole
    ///   model is that ledger: scenes, flag co-presence, and a tier read off the
    ///   dialogue root a right-click opens. An affordance has no ledger entry and no
    ///   dialogue root, so the rule cannot be stated over it.
    ///
    /// So the pairing that was left unexamined is affordance-against-affordance, and
    /// it shipped: the gallery declares the `interact` objective `obj/press-the-case`
    /// and the `use` trigger `trigger/read-the-label` both on `anchor/pedestal`, two
    /// `1.0 × 2.0` boxes at the same cell. The build was green and the bot's
    /// crosshair could acquire neither.
    ///
    /// **The predicate is exact coincidence, and deliberately nothing wider.** Every
    /// affordance box is `1.0 × 2.0` at a cell centre, so two of them are identical
    /// exactly when their cells are, and identical boxes are entered by any ray at
    /// the same distance — an exact tie the client resolves by entity iteration
    /// order, which is not decidable from the campaign at all. Boxes that merely
    /// overlap (two affordances one block apart vertically share a one-block band)
    /// are at different ray distances from every stance, and a player aims past them
    /// by moving the crosshair up or down; refusing those would be a false certainty,
    /// and this is the same line [`DW_SEAL_HITBOX_COLLISION`] draws when it tests the
    /// cell rather than the emitted box.
    ///
    /// **The pair must be able to share a MOMENT, not only a cell** — see
    /// [`can_share_a_moment`], which is where the rule's quantifier actually lives.
    /// A box armed by a quest beat and killed on completion is not in a contest with
    /// one down another arm of the story.
    ///
    /// **One box is not two.** A left-click and a right-click of one block on one
    /// cell, each boxed in every state
    /// ([`crate::compiler::pressable::PressPlan::shares_box_with`]),
    /// are summoned as ONE `minecraft:interaction` wearing both riders' tags.
    /// There is no second entity for the pick to tie with, and the entity keeps
    /// a left-click in `attack` and a right-click in `interaction`, separately
    /// (`docs/reference/click-attribution.md`), so a `use` and a `strike` on one
    /// pumpkin each hear their own click. Two presses on one button would both
    /// hear one click, and a box that comes and goes with its owner's window
    /// would move for both: those do not share, and stay a contest.
    ///
    /// **Boundary.** Affordance-against-affordance only. A body over an affordance is
    /// `DW0359`'s rule and an affordance in a pressable body's cells is `DW0422`'s;
    /// neither is re-litigated here (one code, one rule).
    pub const DW_AFFORDANCE_CONTEST: DwCode = DwCode::new("DW0878", ExitTier::Build, Kind::Claim(Claim::Performable));
}

/// Every affordance the compiler summons stands on one cell's column — one cell
/// across, centred on the cell (the emitted box adds the click-box margin,
/// which these proofs do not measure; see the module docs).
const AFFORDANCE_WIDTH: f64 = 1.0;

/// …and two cells tall, rising from the cell floor.
const AFFORDANCE_HEIGHT: f64 = 2.0;

/// The horizontal clearance below which a neighbouring body is close enough to
/// shadow the affordance from a plausible approach angle (warning tier). One
/// block: at two blocks of clearance the body is out of the crosshair cone for
/// any player standing at the affordance.
const CROWD_GAP: f64 = 1.0;

/// A standing body: an NPC or an actor at its declared anchor.
#[derive(serde::Serialize, serde::Deserialize)]
struct Body {
    /// `npc` or `actor`, for the message.
    kind: &'static str,
    /// The declaring id (`npc/polyphemus`).
    id: String,
    /// The entity id whose hitbox the body wears (`minecraft:warden`, or
    /// `minecraft:mannequin` for a skinned NPC).
    entity: String,
    /// `(width, height)` of the box the body occupies, a mount included
    /// (spec-0135 §13).
    dims: (f64, f64),
    /// The declared standing anchor.
    anchor: String,
    /// The resolved anchor cell (feet).
    pos: [i32; 3],
    /// JSON pointer at the declaration, for the diagnostic path.
    path: String,
}

/// The column every compiler-summoned press affordance stands on: `1.0 × 2.0`.
pub(crate) const AFFORDANCE_SIZE: (f64, f64) = (AFFORDANCE_WIDTH, AFFORDANCE_HEIGHT);

/// An interaction affordance: one `minecraft:interaction` entity at a cell.
pub(crate) struct Affordance {
    /// The box's `(width, height)`: [`AFFORDANCE_SIZE`] for every press body
    /// the compiler summons, the declared size for an assembly's hitbox
    /// (spec-0082).
    pub(crate) size: (f64, f64),
    /// What declares it (`interact objective`, `trigger`, …), for the message.
    pub(crate) kind: &'static str,
    /// The declaring id (`obj/harden`).
    pub(crate) id: String,
    /// The anchor it sits on.
    pub(crate) anchor: String,
    /// The resolved cell.
    pub(crate) pos: [i32; 3],
    /// When this box is in the world — see [`Arming`]. Read only by `DW0878`;
    /// `DW0359` and `DW0422` judge an affordance's PLACE, which does not depend
    /// on when it is armed.
    pub(crate) arming: Arming,
    /// For a block pressed on its own, the block: two such presses of one
    /// block on one cell are one body that one press reaches (spec-0117
    /// criterion 2), not a contest.
    pub(crate) own_block: Option<String>,
    /// The press this affordance is, as its index in [`Plan::presses`]: two
    /// presses that share one click box
    /// ([`crate::compiler::pressable::PressPlan::shares_box_with`]) are one
    /// `minecraft:interaction`, which keeps a left-click and a right-click in
    /// two records of its own, not a contest.
    pub(crate) press: Option<usize>,
    /// The box itself as `(min, max)` corners, for an affordance that is no
    /// column at a cell centre: a tile of an area's click boxes
    /// ([`crate::compiler::pressable::AreaBody`]), judged by the box it spans
    /// as an assembly's hitbox is.
    pub(crate) span: Option<([f64; 3], [f64; 3])>,
}

/// When an affordance's `minecraft:interaction` box exists.
///
/// Two boxes on one cell are only a contest if they can be there at the same
/// time, and the compiler knows this from its own emitter rather than from a
/// model it would have to invent.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Arming {
    /// Placed at world setup or by a beat that never retires it — a trigger's
    /// body, a bonfire, a shortcut's unlock hardware, a disarm lever, a shop.
    /// Live for the rest of the run once it exists, so it shares a moment with
    /// anything.
    Persistent,
    /// An `interact` objective's box, which `emit::activation_commands` summons
    /// under `emit::pending_guard` — its quest active, its `after` set complete,
    /// its own gate open — and `emit::completion_cleanup` kills the moment the
    /// objective completes. Carries the declaring quest and the objective's own
    /// flag gate, which [`crate::compiler::flow::Flow::can_be_open_together`]
    /// reads off the objective the box's `id` names.
    Objective,
}

/// An axis-aligned interval `[lo, hi)`.
#[derive(Clone, Copy)]
struct Span {
    lo: f64,
    hi: f64,
}

impl Span {
    /// Positive-length overlap (touching faces do not overlap).
    fn overlaps(self, other: Span) -> bool {
        self.lo < other.hi && other.lo < self.hi
    }

    /// The empty gap between two spans (0 when they touch or overlap).
    fn gap(self, other: Span) -> f64 {
        (other.lo - self.hi).max(self.lo - other.hi).max(0.0)
    }
}

/// A body's box: the entity hitbox centred on its anchor cell's centre, rising
/// from the cell floor.
fn body_box(pos: [i32; 3], width: f64, height: f64) -> [Span; 3] {
    let half = width / 2.0;
    [
        Span {
            lo: pos[0] as f64 + 0.5 - half,
            hi: pos[0] as f64 + 0.5 + half,
        },
        Span {
            lo: pos[1] as f64,
            hi: pos[1] as f64 + height,
        },
        Span {
            lo: pos[2] as f64 + 0.5 - half,
            hi: pos[2] as f64 + 0.5 + half,
        },
    ]
}

/// The affordance's box — a 1.0 × 2.0 × 1.0 interaction entity at a cell centre,
/// i.e. exactly that cell's column, two blocks tall.
#[cfg(test)]
fn affordance_box(pos: [i32; 3]) -> [Span; 3] {
    body_box(pos, AFFORDANCE_WIDTH, AFFORDANCE_HEIGHT)
}

impl Affordance {
    /// This affordance's box: its size, centred on its cell, rising from the
    /// cell's floor.
    fn boxed(&self) -> [Span; 3] {
        if let Some((lo, hi)) = self.span {
            return [0, 1, 2].map(|i| Span {
                lo: lo[i],
                hi: hi[i],
            });
        }
        body_box(self.pos, self.size.0, self.size.1)
    }

    /// Whether this is a standard press body rather than a sized hitbox.
    fn is_standard(&self) -> bool {
        // A press's box is fitted inside its own cell(s) expanded by one click
        // margin (spec-0117 §3a, `DW1013`): two such boxes contest only on one
        // cell, never across a shared face's centimetre. Only an assembly's
        // declared hitbox is judged by the box it spans.
        self.span.is_none() && (self.size == AFFORDANCE_SIZE || self.kind != "assembly hitbox")
    }
}

/// The verdict for one (body, affordance) pair.
#[derive(serde::Serialize, serde::Deserialize)]
enum Verdict {
    /// Boxes overlap in all three axes: the affordance is unreachable.
    Eclipsed,
    /// Boxes are apart but within [`CROWD_GAP`] horizontally, spans overlapping
    /// vertically. Carries the measured horizontal gap.
    Crowded(f64),
    /// Clear.
    Clear,
}

/// Compare one body box against one affordance box.
fn verdict(body: [Span; 3], aff: [Span; 3]) -> Verdict {
    if !body[1].overlaps(aff[1]) {
        // No shared vertical band: the body is entirely above or below the
        // affordance and cannot be in front of it at all.
        return Verdict::Clear;
    }
    if body[0].overlaps(aff[0]) && body[2].overlaps(aff[2]) {
        return Verdict::Eclipsed;
    }
    // Chebyshev separation: "one block away" means one block on the worse axis,
    // which is how a player reads adjacency in a block world.
    let gap = body[0].gap(aff[0]).max(body[2].gap(aff[2]));
    if gap <= CROWD_GAP {
        Verdict::Crowded(gap)
    } else {
        Verdict::Clear
    }
}

/// Every npc/actor id the campaign ever **moves**, at any nesting depth — the
/// bodies whose declared anchor is only a starting mark (see the module docs).
fn walkers(c: &Campaign) -> BTreeSet<&str> {
    // Every root, inherited from the single enumeration. This walk had grown the
    // dialogue `on_respawn` root by hand and never got `traps[].payload` — the one
    // walker on the sweep that was blind to R4 alone, which is exactly what
    // enumerating roots by hand produces: each copy misses a different one.
    let mut out = BTreeSet::new();
    delvewright_dsl::for_each_campaign_effect(c, &mut |_path, _site, e| match &e.verb {
        Verb::MoveNpc { npc, .. } => {
            out.insert(npc.as_str());
        }
        Verb::MoveActor { actor, .. } => {
            out.insert(actor.as_str());
        }
        _ => {}
    });
    out
}

/// Every standing body in the campaign, in declaration order (NPCs then actors).
/// A body whose anchor does not resolve is skipped: `DW0345`/`DW0360`/`DW0325`
/// own unresolved anchors, and guessing a position here would report a geometry
/// defect for what is really a dangling reference.
fn bodies(plan: &Plan) -> Vec<Body> {
    let c = plan.campaign;
    let walkers = walkers(c);
    let mut out = Vec::new();
    for (i, n) in c.npcs.content.npcs.iter().enumerate() {
        if walkers.contains(n.id.as_str()) {
            continue;
        }
        let Some(pos) = plan.body_point(delvewright_dsl::BodyRef::Npc(n)) else {
            continue;
        };
        // A skinned NPC is summoned as `minecraft:mannequin` — the player model,
        // not the declared base entity (see `emit::npc_summon_commands`). Model
        // what ships, not what is declared.
        let entity = crate::compiler::nav::npc_body_entity(n);
        out.push(Body {
            kind: "npc",
            id: n.id.as_str().to_string(),
            dims: entity_dims(&entity),
            entity,
            anchor: delvewright_dsl::BodyRef::Npc(n).mark().display(),
            pos,
            path: format!("/content/npcs/{i}"),
        });
    }
    for (i, a) in c.quests.content.actors.iter().enumerate() {
        if walkers.contains(a.id.as_str()) {
            continue;
        }
        let Some(pos) = plan.body_point(delvewright_dsl::BodyRef::Actor(a)) else {
            continue;
        };
        let entity = crate::compiler::nav::actor_body_entity(a);
        out.push(Body {
            kind: "actor",
            id: a.id.as_str().to_string(),
            entity,
            dims: crate::compiler::nav::actor_body_dims(plan.campaign, a),
            anchor: delvewright_dsl::BodyRef::Actor(a).mark().display(),
            pos,
            path: format!("/content/actors/{i}"),
        });
    }
    out
}

/// The affordance authority as `(kind, label, cell)` — the same list
/// [`affordances`] builds, flattened for a consumer that only needs to ask *what
/// stands where*.
///
/// Public so a proof outside this module can assert its own membership in it. The
/// pressable class ([`crate::compiler::pressable`]) is the authority every
/// interaction point is read from; this is its cell-resolved view, and an
/// affordance it misses is invisible to every proof built on it.
pub fn affordance_cells(plan: &Plan) -> Vec<(&'static str, String, [i32; 3])> {
    affordances(plan)
        .into_iter()
        .map(|a| {
            (
                a.kind,
                format!("`{}` at anchor `{}`", a.id, a.anchor),
                a.pos,
            )
        })
        .collect()
}

/// The `(width, height)` of a block's outline envelope, in blocks: the square
/// in plan an `interaction` of the same reach would be.
fn outline_size(block: &str) -> (f64, f64) {
    let Some(boxes) = delvewright_dsl::blockshape::outline(block).filter(|b| !b.is_empty()) else {
        return AFFORDANCE_SIZE;
    };
    let v =
        |s: delvewright_dsl::blockshape::Sixteenths| f64::from(s.num) / (16.0 * f64::from(s.den));
    let lo = |a: usize| boxes.iter().map(|b| v(b.min[a])).fold(f64::MAX, f64::min);
    let hi = |a: usize| boxes.iter().map(|b| v(b.max[a])).fold(f64::MIN, f64::max);
    ((hi(0) - lo(0)).max(hi(2) - lo(2)), hi(1) - lo(1))
}

/// Every interaction affordance the compiler will summon, in a deterministic
/// order (objectives, triggers, bonfires, shortcut unlocks, trap disarms, shops).
///
/// The single authority on the set, read by `DW0359` here, by `DW0542`
/// ([`crate::compiler::teleport`]) and by [`affordance_cells`] — so an affordance added to
/// the engine enters every one of those proofs by existing rather than by being
/// remembered once per proof. spec-0032's shop is the case that proved the claim
/// needed a test: it was registered with `crate::compiler::affordance` (visibility and
/// retirement) and NOT here, so it was invisible to every proof that asks where an
/// affordance stands, and two fixtures shipped a brazier behind an NPC's body.
pub(crate) fn affordances(plan: &Plan) -> Vec<Affordance> {
    use crate::compiler::pressable::{Form, Owner, State};
    let mut out = Vec::new();
    // spec-0117: every interaction point is a real block, and a block contests
    // nothing a ray picks among entities. Its click box, where it has one, is
    // the affordance — fitted to the block, standing in the states the press
    // table says.
    for (pi, p) in plan.presses().iter().enumerate() {
        // An area: one affordance per tile, each the box it spans — a body
        // inside the area is in front of every use over it (`DW0359`), and
        // another affordance inside it is never reached (`DW0878`).
        if let (Some(a), Owner::Interact { id, .. }) = (&p.area, &p.owner) {
            for t in &a.tiles {
                let (lo, hi) = t.aabb();
                out.push(Affordance {
                    size: (hi[0] - lo[0], hi[1] - lo[1]),
                    kind: "interact area",
                    id: id.clone(),
                    anchor: p.anchor.clone(),
                    pos: [
                        ((lo[0] + hi[0]) / 2.0).floor() as i32,
                        (lo[1] + crate::compiler::clickbox::CLICK_MARGIN).floor() as i32,
                        ((lo[2] + hi[2]) / 2.0).floor() as i32,
                    ],
                    arming: Arming::Persistent,
                    own_block: None,
                    press: Some(pi),
                    span: Some((lo, hi)),
                });
            }
            continue;
        }
        // A block pressed on its own is pressed at its outline; a body that
        // stands nearer the eye takes the click from it exactly as from a box.
        let size = match &p.click_box {
            Some(b) => {
                let (lo, hi) = b.aabb();
                (hi[0] - lo[0], hi[1] - lo[1])
            }
            None => outline_size(&p.block),
        };
        let (kind, id) = match &p.owner {
            Owner::Interact { id, .. } => ("interact objective", id.clone()),
            Owner::Trigger { id } | Owner::GateAnswer { id, .. } => ("trigger", id.clone()),
            Owner::Shortcut { id } => ("shortcut unlock", id.clone()),
            Owner::Bonfire { index } => ("bonfire", format!("bonfire #{index}")),
            Owner::Shop { index } => ("shop", format!("shop #{index}")),
            Owner::TrapDisarm { id } => ("trap disarm", id.clone()),
            Owner::TimedGateDisarm { id } => ("timed-gate disarm", id.clone()),
        };
        // An `interact`'s box that goes at activation stands only while the
        // objective is not pending; every other box is held to the persistent
        // reading, the conservative direction for a contest.
        let arming = match &p.owner {
            Owner::Interact { .. } if p.form == Form::ActsOnOwn && !p.boxed_in(State::Open) => {
                Arming::Objective
            }
            _ => Arming::Persistent,
        };
        out.push(Affordance {
            size,
            kind,
            id,
            anchor: p.anchor.clone(),
            pos: p.cell,
            arming,
            own_block: (p.click_box.is_none() && p.form == Form::Own).then(|| p.block.clone()),
            press: Some(pi),
            span: None,
        });
    }
    // spec-0082 assemblies: a declared hitbox is a compiler-summoned
    // `minecraft:interaction` a player strikes, at the size the assembly
    // declares — so a body posted on it is `DW0359` and another press body
    // inside it is `DW0878`, exactly as for every press body.
    for p in crate::compiler::assembly::placed(plan) {
        let Some(h) = &p.decl.hitbox else {
            continue;
        };
        out.push(Affordance {
            size: (h.width, h.height),
            kind: "assembly hitbox",
            id: p.decl.id.as_str().to_string(),
            anchor: p.decl.at.display(),
            pos: p.hitbox_cell(),
            // Between a `spawn-assembly` and a `despawn-assembly`; held to the
            // persistent reading, the conservative direction for a contest.
            arming: Arming::Persistent,
            own_block: None,
            press: None,
            span: None,
        });
    }
    // spec-0032 recovery stakes are deliberately ABSENT, and that is a decision
    // rather than an omission — the same discipline the `approach` trigger and the
    // `strike-npc` skips above are recorded with.
    //
    // A stake's marker is summoned at RUNTIME, at a position chosen at runtime from
    // the compile-time placement table (or at the death point itself), once per
    // death per player. There is no compile-time cell for this proof — or for any
    // other proof that reasons about where an affordance stands — to test, so a
    // stake cannot be eclipsed by a body at build time in any sense this check can
    // decide. What CAN be said about it statically is said where it belongs: the
    // anchor is walkable, is reachable from the respawn point in force, and stands
    // on ground the runtime does not rewrite (`crate::compiler::stake`, `DW0525`/`DW0526`).
    out
}

/// Prove no body eclipses an interaction affordance (`DW0359`).
///
/// Returns the crowding **warnings** on success; the first eclipse is an error
/// (build tier, exit 3) and stops the build. Both are produced in
/// body-then-affordance declaration order, so the report is deterministic.
///
/// Empty for every campaign whose bodies and affordances keep two blocks apart —
/// which is every campaign that already compiled clean, so output stays
/// byte-identical.
pub fn check_body_eclipse(plan: &Plan) -> Result<Vec<Diagnostic>, Failure> {
    let bodies = bodies(plan);
    let affordances = affordances(plan);
    let mut warnings = Vec::new();
    for b in &bodies {
        let (w, h) = b.dims;
        let bbox = body_box(b.pos, w, h);
        for a in &affordances {
            match verdict(bbox, a.boxed()) {
                Verdict::Clear => {}
                Verdict::Eclipsed => return Err(eclipse_error(b, a, w, h)),
                Verdict::Crowded(gap) => warnings.push(crowding_warning(b, a, w, h, gap)),
            }
        }
    }
    Ok(warnings)
}

/// The box one seal-answer hitbox occupies: its cell, grown by
/// [`crate::compiler::clickbox::CLICK_MARGIN`] on every side so the entity is strictly nearer
/// the player than the sealed block it stands in (an exactly-coincident box loses
/// the client's ray-pick to the block, and the seal answers with silence).
fn seal_box(cell: [i32; 3]) -> [Span; 3] {
    // **The cell, not the emitted box.** The shipped entity is one
    // `CLICK_MARGIN` larger on every face, and that protrusion exists for exactly
    // one purpose: to be strictly nearer the eye than the BLOCK it stands in, so
    // the press reaches the entity instead of the wall. `CLICK_MARGIN`'s own doc
    // states the other half of that contract — *a hundredth of a block never
    // reaches into a neighbouring cell's own affordances*.
    //
    // Testing the protruded box against a neighbour's affordance breaks that
    // contract from the proof side: two boxes sharing a 1 cm sliver are at
    // genuinely different ray distances and the client picks the nearer one, so
    // there is no tie and nothing to report. What `DW0422` is about is
    // **co-location** — an affordance standing in a cell the body occupies —
    // which is an exact tie the client resolves by iteration order.
    //
    // The distinction was invisible while this bound to `close-gate` seals alone
    // (no fixture had an affordance in an adjoining cell). Widening it to every
    // pressable body immediately produced a false `DW0422` on the `souls-shortcut`
    // fixture: `npc/keeper`'s dialogue hitbox stands at `[5,65,4]`, edge-adjacent
    // to the door's press cell `[4,65,5]`, overlapping it by one centimetre on
    // two axes and by nothing a player could ever experience.
    [
        Span {
            lo: cell[0] as f64,
            hi: cell[0] as f64 + 1.0,
        },
        Span {
            lo: cell[1] as f64,
            hi: cell[1] as f64 + 1.0,
        },
        Span {
            lo: cell[2] as f64,
            hi: cell[2] as f64 + 1.0,
        },
    ]
}

/// Prove no other affordance contests a seal's answer hitboxes (`DW0422`).
///
/// Build tier (exit 3), pure box arithmetic over resolved cells — it runs beside
/// [`check_body_eclipse`], before any occupancy model. Empty (and byte-identical)
/// for a campaign that seals no gate, and for every campaign whose other
/// affordances simply are not inside a sealed region.
pub fn check_seal_collisions(plan: &Plan) -> Result<(), Failure> {
    let mut affordances = affordances(plan);
    // An NPC's dialogue hitbox is an affordance too — the one whose loss the
    // round-6 island proved (Polyphemus untalkable after the boulder seal, because
    // a second entity in his cell took every right-click). It is not in
    // `affordances()` because `DW0359` models the NPC as a *body* there; here the
    // contest is hitbox-vs-hitbox, so the hitbox is what counts. Walkers are
    // skipped for the same reason `DW0359` skips them: a declared anchor is only a
    // starting mark, and the compiler will not guess a timeline (`bodies` applies
    // the parked-body rule).
    affordances.extend(
        bodies(plan)
            .into_iter()
            .filter(|b| b.kind == "npc")
            .map(|b| Affordance {
                size: AFFORDANCE_SIZE,
                kind: "npc dialogue hitbox",
                id: b.id,
                anchor: b.anchor,
                pos: b.pos,
                arming: Arming::Persistent,
                own_block: None,
                press: None,
                span: None,
            }),
    );
    for body in pressable_bodies(plan) {
        for &cell in &body.cells {
            let sbox = seal_box(cell);
            for a in &affordances {
                // The gate's own answer is the body itself.
                // The gate's own answers are the body itself; a second answer
                // on one cell is two presses on one cell (`DW0896`).
                if a.kind == "trigger" && body.answers.contains(&a.id) {
                    continue;
                }
                let abox = a.boxed();
                if (0..3).all(|i| sbox[i].overlaps(abox[i])) {
                    return Err(seal_collision_error(body.kind, &body.anchor, cell, a));
                }
            }
        }
    }
    Ok(())
}

/// Prove that no two interaction affordances stand on one cell (`DW0878`).
///
/// Build tier (exit 3), pure cell arithmetic over [`affordances`] — the same
/// single authority `DW0359` measures bodies against and `DW0422` measures seals
/// against, so an affordance class added to the engine enters this proof by
/// existing rather than by being remembered a fourth time.
///
/// Every unordered pair, in the authority's own order, so the first report is
/// deterministic (ADR-0006). Empty — and byte-identical — for every campaign
/// whose affordances stand on distinct cells, which is every campaign that
/// already compiled and could be walked.
pub fn check_affordance_contests(plan: &Plan) -> Result<(), Failure> {
    let affordances = affordances(plan);
    // The campaign's own order model, built only when a pair of objective
    // boxes on one cell needs it — every other campaign never pays for it.
    let flow = std::cell::OnceCell::new();
    let order = || flow.get_or_init(|| crate::compiler::flow::Flow::new(plan.campaign));
    for (i, a) in affordances.iter().enumerate() {
        for b in affordances.iter().skip(i + 1) {
            // Two standard press bodies contest when their cells coincide (the
            // exact tie, see `DW_AFFORDANCE_CONTEST`). A sized hitbox — an
            // assembly's (spec-0082) — contests whatever box it overlaps: the
            // ray meets the larger box first from every stance outside it, so
            // an affordance inside it is never reached.
            let contest = if a.is_standard() && b.is_standard() {
                a.pos == b.pos
            } else {
                let (x, y) = (a.boxed(), b.boxed());
                (0..3).all(|i| x[i].overlaps(y[i]))
            };
            let one_body = a.own_block.is_some() && a.own_block == b.own_block && a.pos == b.pos;
            // Two tiles of one area are the one press.
            let one_box = match (a.press, b.press) {
                (Some(i), Some(j)) => {
                    i == j || plan.presses()[i].shares_box_with(&plan.presses()[j])
                }
                _ => false,
            };
            if contest && !one_body && !one_box && can_share_a_moment(a, b, order) {
                return Err(affordance_contest_error(a, b));
            }
        }
    }
    Ok(())
}

/// Whether two affordances' boxes can be in the world at the same time.
///
/// **Sharing a cell is not yet a contest, and the first cut of this rule said it
/// was.** It refused a released campaign whose two branch ENDINGS each hang an
/// `interact` objective on the galley's deck — `obj/board-flee` in
/// `quest/take-the-cheese` and `obj/board-nobody` in `quest/the-sail`, one cell,
/// two quests a player reaches down different arms of the story. Those two boxes
/// have never existed at the same moment and never will. The check was asserting
/// co-presence it had not established, which is the defect a diagnostic's
/// quantifier is there to prevent, and the content gate is what caught it.
///
/// The arming windows are read off the emitter, never modelled:
///
/// * an [`Arming::Persistent`] box is placed at setup or by a beat that never
///   retires it, so its lifetime has no end the compiler can name and it shares a
///   moment with anything — every pair with one of these on either side is judged;
/// * an [`Arming::Objective`] box is summoned under `emit::quest::pending_guard`
///   (its quest active, its `after` set complete, its own gate open, itself not
///   done), once, behind the `#act_<obj>` latch, and killed by
///   `emit::objective::completion_cleanup` inside the same `complete_<obj>`
///   function that sets the objective's score — the only write of that score, and
///   one nothing ever clears.
///
/// So two objective boxes are only known to coexist when they are declared in
/// **one quest** — one quest is active as a whole — and then only if neither is
/// armed strictly after the other completes, and no flag proves them exclusive.
///
/// * **Ordered by `after`.** When one is in the other's transitive `after`
///   closure ([`crate::compiler::flow::Flow::completes_before_armed`], the same
///   relation the state-path replay orders writes by), the later box's guard
///   cannot open until the earlier objective's score is set, and the function
///   that sets it has already killed the earlier box. The two lifetimes are
///   disjoint in every play order: a hearthstone lifted by one `interact` and
///   what lies under it taken by a second on the same cell is a sequence, not a
///   contest.
/// * **Exclusive by flag.** One's `requires_flags` meets the other's
///   `forbids_flags` — the test [`crate::compiler::crosshair`] applies to two NPCs
///   the cast ledger puts in one scene.
///
/// Across quests, co-presence is **unestablished**, and the compiler withholds
/// rather than guesses. That is a named blind spot, in the same family as
/// `DW0359`'s parked-body rule and `DW0489`'s silence about actors: two objectives
/// in different quests that a player really can hold open at once, on one cell,
/// are not caught. Closing it needs a quest-co-activation model this compiler does
/// not have — asserting it without one is what refused correct content, and the
/// direction that withholds a diagnostic is the one that cannot invent a defect.
fn can_share_a_moment<'f>(
    a: &Affordance,
    b: &Affordance,
    order: impl Fn() -> &'f crate::compiler::flow::Flow<'f>,
) -> bool {
    match (&a.arming, &b.arming) {
        (Arming::Persistent, _) | (_, Arming::Persistent) => true,
        (Arming::Objective, Arming::Objective) => order().can_be_open_together(&a.id, &b.id),
    }
}

/// The binding ledger `DW0878` examined, as `(what declares it, its id, its
/// cell)`.
///
/// CLAUDE.md: *a green gate that binds to nothing is vacuous, not a pass*. A
/// campaign with one affordance has no pair to test and passes this proof for
/// free, which from outside is the same silence as a campaign with forty that
/// all stand clear. Stating the set is what separates them; it is
/// [`affordance_cells`] under the name of the proof that reads it, so the two
/// can never come to describe different sets.
pub fn affordance_contest_binding(plan: &Plan) -> Vec<(&'static str, String, [i32; 3])> {
    affordance_cells(plan)
}

/// The `DW0878` error: two interaction affordances on one cell.
fn affordance_contest_error(a: &Affordance, b: &Affordance) -> Failure {
    Failure {
        code: DW_AFFORDANCE_CONTEST,
        message: format!(
            "the {} `{}` at anchor `{}` and the {} `{}` at anchor `{}` both stand at {:?}. Each \
             summons its own `minecraft:interaction` box on that cell's column, the same size, so \
             the two boxes are COINCIDENT: a player's entity-pick ray enters both at exactly the \
             same distance and the client resolves the tie by entity iteration order. Which of \
             the two answers a click is therefore not decidable from the campaign at all — one of \
             them silently stops working, the build stays green, and the beat riding on it never \
             fires. **A left-click and a right-click do not divide the cell**: the pick happens \
             before the button is read, so a `strike` trigger sharing a cell with a rest point \
             loses its swings to that rest point's entity exactly as two right-clicks would. \
             Prescription: give one of the two its own anchor, at least one cell clear of the \
             other; or, where one is a left-click (`strike`) and the other a right-click (`use`, \
             `interact`), give both the same `prop` block on this cell, one the game reports no \
             press of (stone, a carved pumpkin): they then ride ONE box, whose `attack` and \
             `interaction` records keep the two clicks apart, each reaching its own press. No \
             other merge is available: two presses on one button would both answer one click; a \
             box armed by a quest beat, or killed when an objective completes or a block's window \
             opens, would hand its rider a lifetime its own declaration never asked for, silent \
             at both ends; and a block pressed on its own is reached past no box. Do NOT make \
             either box non-pickable to break the tie: an affordance the party cannot click is a \
             beat they cannot reach.",
            a.kind, a.id, a.anchor, b.kind, b.id, b.anchor, a.pos,
        ),
    }
}

/// A compiler-owned set of press hitboxes: what owns it, where it hangs, and the
/// cells it occupies.
struct PressableBody {
    /// What owns the set (`close-gate seal` / `shortcut door`).
    kind: &'static str,
    /// The anchor it hangs on, for the diagnostic.
    anchor: String,
    /// The cells its boxes stand in.
    cells: Vec<[i32; 3]>,
    /// The triggers whose boxes these are: the gate's own answers, the
    /// affordances that are the body rather than a contest with it.
    answers: Vec<String>,
}

/// **Every compiler-owned press hitbox set in the campaign**, seals then shortcut
/// doors, each in its planner's order.
///
/// `DW0422` was written over `plan.seal_hints` alone, because a `close-gate` seal
/// was the only thing in the engine that had press hitboxes. A sealed
/// `shortcut` door later gained its own set (`ws_arm_<safe>`, standing in the open air
/// on the sealed side — precisely where a lever or an objective marker plausibly
/// stands) and nothing widened the proof, so the collision that made the island's
/// boulder unshippable was unchecked on the newer of the two bodies. On the
/// `souls-shortcut` fixture the check bound to **zero** objects: a green that
/// meant nothing.
///
/// The fix is not a second check. A ray-pick contest is a property of *having
/// hitboxes*, so the proof is stated once over the class that has them, and a
/// third pressable object class enters it by being listed here.
/// The binding ledger `DW0422` examined, as `(what owns it, its anchor, how many
/// cells)`.
///
/// CLAUDE.md: *a green gate that binds to nothing is vacuous, not a pass*. This
/// proof was silently unbound on every campaign that seals nothing, and — until
/// v0.11 — was structurally unbindable on a shortcut door however many the
/// campaign had. Stating the count is what makes that visible from outside.
pub fn pressable_body_binding(plan: &Plan) -> Vec<(&'static str, String, usize)> {
    pressable_bodies(plan)
        .into_iter()
        .map(|b| (b.kind, b.anchor, b.cells.len()))
        .collect()
}

fn pressable_bodies(plan: &Plan) -> Vec<PressableBody> {
    // spec-0117: a sealed gate's body is its own answer's click box, fitted
    // over the gate's block at each answer's cell, one set per gate.
    let mut out: Vec<PressableBody> = Vec::new();
    for p in plan.presses() {
        let crate::compiler::pressable::Owner::GateAnswer { gate, .. } = &p.owner else {
            continue;
        };
        let kind = if plan.shortcuts.iter().any(|s| &s.gate_anchor == gate) {
            "shortcut door"
        } else {
            "close-gate seal"
        };
        let crate::compiler::pressable::Owner::GateAnswer { id, .. } = &p.owner else {
            continue;
        };
        match out.iter_mut().find(|b| &b.anchor == gate) {
            Some(b) => {
                if !b.cells.contains(&p.cell) {
                    b.cells.push(p.cell);
                }
                b.answers.push(id.clone());
            }
            None => out.push(PressableBody {
                kind,
                anchor: gate.clone(),
                cells: vec![p.cell],
                answers: vec![id.clone()],
            }),
        }
    }
    out
}

/// The `DW0422` error: another affordance stands inside a sealed region.
fn seal_collision_error(
    kind: &'static str,
    anchor: &str,
    cell: [i32; 3],
    a: &Affordance,
) -> Failure {
    Failure {
        code: DW_SEAL_HITBOX_COLLISION,
        message: format!(
            "the {} `{}` at `{}` {:?} shares space with the {kind} at anchor `{anchor}`, which \
             arms a press hitbox at {cell:?}. Both are `minecraft:interaction` boxes in the same \
             cell, so the client's entity ray-pick is an exact tie and resolves by iteration \
             order — one of the two silently stops receiving clicks, and which one is not \
             decidable from the campaign. Prescription: move the affordance out of the pressable \
             body's cells, or — when the thing being clicked really IS that body — anchor the \
             trigger on `{anchor}` itself, which makes it ride the body's own hitboxes instead of \
             summoning a second one.",
            a.kind, a.id, a.anchor, a.pos,
        ),
    }
}

/// How a body is described in a message: ``npc `npc/polyphemus`
/// (minecraft:warden, 0.9 × 2.9 blocks)``.
fn describe(b: &Body, w: f64, h: f64) -> String {
    format!("{} `{}` ({}, {w} × {h} blocks)", b.kind, b.id, b.entity)
}

/// The `DW0359` error: the body sits on the affordance.
fn eclipse_error(b: &Body, a: &Affordance, w: f64, h: f64) -> Failure {
    Failure {
        code: DW_BODY_ECLIPSE,
        message: format!(
            "{} stands at `{}` {:?} and ECLIPSES the {} `{}`'s affordance at `{}` {:?}: the body's \
             hitbox overlaps the interaction entity's own column, so a player's crosshair \
             ray-picks the invulnerable body and the affordance can never be clicked — the \
             interaction is unreachable and, if it is required, the delve soft-locks there. \
             Prescription: move the {}'s anchor, or move the interaction's anchor, so the two are \
             at least 2 blocks apart. Do NOT make the body intangible or non-pickable to let \
             clicks through: a body the party cannot click is a character they cannot talk to, \
             which trades a dead objective for a dead NPC.",
            describe(b, w, h),
            b.anchor,
            b.pos,
            a.kind,
            a.id,
            a.anchor,
            a.pos,
            b.kind,
        ),
    }
}

/// The `DW1181` warning: the body is beside the affordance, close enough to
/// shadow it from some approach angles.
fn crowding_warning(b: &Body, a: &Affordance, w: f64, h: f64, gap: f64) -> Diagnostic {
    Diagnostic::warning(
        DW_BODY_CROWDING,
        stage_of(b),
        b.path.clone(),
        format!(
            "{} stands at `{}` {:?}, only {gap:.2} blocks clear of the {} `{}`'s affordance at \
             `{}` {:?}, and their hitboxes share a vertical band. From an approach angle that puts \
             the body between the player and the affordance, the crosshair picks the body and the \
             click is lost. Advisory, not an error: which angles a player actually takes is not \
             something the compiler can know. Prescription: move the {}'s anchor or the \
             interaction's anchor 2+ blocks apart, or confirm the approach in playtest — never by \
             making the body intangible.",
            describe(b, w, h),
            b.anchor,
            b.pos,
            a.kind,
            a.id,
            a.anchor,
            a.pos,
            b.kind,
        ),
    )
}

/// The DSL stage a body is declared in — `npcs` for stage-2 NPCs, `quests` for
/// stage-5 actors.
fn stage_of(b: &Body) -> &'static str {
    match b.kind {
        "actor" => "quests",
        _ => "npcs",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The island's shape: a 0.9 × 2.9 warden and an affordance in one cell.
    #[test]
    fn warden_on_the_affordance_cell_is_eclipsed() {
        let b = body_box([10, 64, 10], 0.9, 2.9);
        assert!(matches!(
            verdict(b, affordance_box([10, 64, 10])),
            Verdict::Eclipsed
        ));
    }

    #[test]
    fn warden_one_cell_over_is_crowding_not_eclipse() {
        let b = body_box([10, 64, 10], 0.9, 2.9);
        let Verdict::Crowded(gap) = verdict(b, affordance_box([11, 64, 10])) else {
            panic!("adjacent cell must be the warning tier");
        };
        // 0.9-wide body: 0.05 of the cell on each side is empty.
        assert!((gap - 0.05).abs() < 1e-9, "measured gap {gap}");
    }

    #[test]
    fn two_blocks_of_clearance_is_silent() {
        let b = body_box([10, 64, 10], 0.9, 2.9);
        assert!(matches!(
            verdict(b, affordance_box([12, 64, 10])),
            Verdict::Clear
        ));
    }

    /// A 1.95-wide ravager reaches into the next cell — the case the symbolic
    /// same-anchor check (`DW0350`) can never see.
    #[test]
    fn a_ravager_eclipses_the_neighbouring_cell() {
        let (w, h) = entity_dims("minecraft:ravager");
        let b = body_box([10, 64, 10], w, h);
        assert!(matches!(
            verdict(b, affordance_box([11, 64, 10])),
            Verdict::Eclipsed
        ));
    }

    /// A body on a different floor shares no vertical band and is not in front
    /// of anything — but a 2.9-tall warden one storey down still reaches up.
    #[test]
    fn vertical_bands_decide_whether_a_body_is_in_front() {
        let b = body_box([10, 64, 10], 0.6, 1.95);
        assert!(matches!(
            verdict(b, affordance_box([10, 60, 10])),
            Verdict::Clear
        ));
        let tall = body_box([10, 62, 10], 0.9, 2.9);
        assert!(matches!(
            verdict(tall, affordance_box([10, 64, 10])),
            Verdict::Eclipsed
        ));
    }

    /// The codes are the ones the reference documents: the refusing shape
    /// keeps `DW0359`, and the crowding advisory is `DW1181`.
    #[test]
    fn code_is_dw0359() {
        assert_eq!(DW_BODY_ECLIPSE, "DW0359");
        assert_eq!(DW_BODY_CROWDING, "DW1181");
    }

    /// The advisory shape raises `DW1181` as a warning, and the refusing shape
    /// `DW0359`.
    #[test]
    fn the_two_shapes_raise_their_own_codes() {
        let (w, h) = (0.9, 2.9);
        let body = Body {
            kind: "npc",
            id: "npc/warden".into(),
            entity: "minecraft:warden".into(),
            dims: (w, h),
            anchor: "anchor/a".into(),
            pos: [10, 64, 10],
            path: "/content/npcs/0".into(),
        };
        let aff = Affordance {
            size: AFFORDANCE_SIZE,
            kind: "trigger",
            id: "trigger/t".into(),
            anchor: "anchor/b".into(),
            pos: [11, 64, 10],
            arming: Arming::Persistent,
            own_block: None,
            press: None,
            span: None,
        };
        let d = crowding_warning(&body, &aff, w, h, 0.05);
        assert_eq!(d.code, "DW1181");
        assert_eq!(d.severity, delvewright_dsl::Severity::Warning);
        assert_eq!(eclipse_error(&body, &aff, w, h).code, DW_BODY_ECLIPSE);
    }
}

#[cfg(test)]
mod press_hitbox_tests {
    use super::*;

    /// **The cell-not-box correction, as geometry.** A press body and an
    /// affordance in the SAME cell are an exact ray-pick tie — that is `DW0422`.
    /// Two in *adjoining* cells are not, and must not be reported: the shipped
    /// entity is one `CLICK_MARGIN` larger on every face, and that centimetre
    /// exists to beat the block it stands in, never to claim the neighbour's
    /// space (`clickbox::CLICK_MARGIN`'s own contract).
    ///
    /// Both directions are asserted, because a check that can only fail in the
    /// direction that never happens is the fourth way to be vacuous.
    #[test]
    fn a_press_cell_contests_its_own_cell_and_not_the_next_one() {
        let cell = [4, 65, 5];
        let same = affordance_box(cell);
        assert!(
            (0..3).all(|i| seal_box(cell)[i].overlaps(same[i])),
            "an affordance in the body's own cell IS the tie DW0422 is about"
        );
        // `npc/keeper` on the `souls-shortcut` fixture: edge-adjacent on two axes,
        // which the protruded box read as a collision and a player never could.
        let next = affordance_box([5, 65, 4]);
        assert!(
            !(0..3).all(|i| seal_box(cell)[i].overlaps(next[i])),
            "an affordance in an adjoining cell is at a different ray distance"
        );
    }
}
