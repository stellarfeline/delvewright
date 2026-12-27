//! **Where a target block is shot from** (spec-0134 §2).
//!
//! A `shot` trigger fires when a projectile the player launched lands on the
//! `minecraft:target` its prop places. The static proof follows the arrow: a
//! reachable standing cell from whose eye (`metrics::PLAYER_EYE_HEIGHT` over
//! its feet) a full-drawn arrow's **flight** — the low arc through the
//! block's centre, tick by tick, as the pinned jar flies it
//! ([`delvewright_dsl::metrics::arrow::flight`], the solver the bot aims by)
//! — meets nothing before the target. The compiler finds, among the cells a
//! body stands in, one between [`SHOT_REACH_MIN`] and [`SHOT_REACH_MAX`]
//! blocks of the target with a [`clear_arc`], nearest the target first; none
//! is `DW1091`. The cell is exported on the trigger's step as `stand`, where
//! the bot draws, and it is where the route proof's leg to the step ends
//! ([`fix_stances`]): the cells it is chosen among are the walk region from
//! where the party begins ([`World::walk_region`]), every one of which a
//! leg's walk reaches, never a ledge only a jump of the launch set lands on.
//!
//! A straight line is not the flight: an arrow rises over its chord and
//! falls onto it, so a lintel on the line can sit under the arc and a ceiling
//! over the line can sit across it. The arc is the one an unscattered arrow
//! flies; the server's spread is the bot's to loose again for.
//!
//! "Meets nothing" is stricter than the sight rule a reader's eye takes
//! (`sight-through-blocks.md`): an arrow is stopped by anything a body is
//! stopped by, glass and bars included, and slowed by water, so every
//! occupied cell the flight's segments pass strictly before the target
//! blocks it.

use std::collections::BTreeSet;

use super::World;
use crate::compiler::failure::Failure;
use crate::compiler::nav::route::start::LegStart;
use crate::compiler::plan::Plan;

use super::DW_SHOT_UNSEEN;

/// The nearest a stance may stand to the target, in blocks: closer, a drawn
/// bow's arrow leaves the player's own hitbox at the target.
pub const SHOT_REACH_MIN: i32 = 4;

/// The farthest a stance may stand from the target, in blocks: well inside a
/// full-drawn arrow's reach in every direction
/// (`vehicles-animals-and-targets.md` §14).
pub const SHOT_REACH_MAX: i32 = 40;

/// A stance: the feet cell, and its eye's distance to the target's centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShotStance {
    /// The feet cell the bot stands in.
    pub cell: [i32; 3],
    /// From the eye to the target block's centre, in blocks.
    pub distance: f64,
}

/// The eye of a body standing in `cell`.
pub fn eye_of(cell: [i32; 3]) -> [f64; 3] {
    [
        f64::from(cell[0]) + 0.5,
        f64::from(cell[1]) + delvewright_dsl::metrics::PLAYER_EYE_HEIGHT,
        f64::from(cell[2]) + 0.5,
    ]
}

/// Whether a full-drawn arrow loosed from `eye` on the low arc through
/// `target`'s centre meets nothing before `target`'s cell: every cell each
/// tick's segment of its [`flight`](delvewright_dsl::metrics::arrow::flight)
/// passes, up to the target, is one a body is not stopped by. No arc reaching
/// the centre is no clear arc.
pub fn clear_arc(world: &World, eye: [f64; 3], target: [i32; 3]) -> bool {
    clear_arc_through(world, eye, target, Aim::Centre.point(eye, target))
}

/// **Where in its block a shot is aimed**: through the block's centre, for an
/// act that needs only a hit (a `shot` trigger), or through the centre of the
/// face it lands on, for a block whose value is read from where the hit lands
/// (a `shot` row of a `when` step, spec-0148 §7.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aim {
    /// The block's centre.
    Centre,
    /// The centre of the face toward the shooter
    /// ([`delvewright_dsl::metrics::arrow::face_point`]).
    Face,
}

impl Aim {
    /// The point an arrow loosed from `eye` at block `target` flies through.
    #[must_use]
    pub fn point(self, eye: [f64; 3], target: [i32; 3]) -> [f64; 3] {
        match self {
            Aim::Centre => target.map(|c| f64::from(c) + 0.5),
            Aim::Face => delvewright_dsl::metrics::arrow::face_point(eye, target),
        }
    }
}

/// [`clear_arc`] on the low arc through `point`, a point of `target`'s cell.
pub fn clear_arc_through(world: &World, eye: [f64; 3], target: [i32; 3], point: [f64; 3]) -> bool {
    let Some(path) = delvewright_dsl::metrics::arrow::flight(eye, point) else {
        return false;
    };
    for seg in path.windows(2) {
        match super::walk_cells(seg[0], seg[1], |c| c == target || !world.is_clear(c)) {
            Some(c) => return c == target,
            None => continue,
        }
    }
    false
}

/// **The stance**: among `walk` (the cells a body stands in on the way), the
/// cell between [`SHOT_REACH_MIN`] and [`SHOT_REACH_MAX`] blocks of `target`
/// whose eye has a [`clear_arc`] to it, nearest first, ties by cell order
/// (ADR-0006). `None` is `DW1091`'s.
pub fn shot_stance(
    world: &World,
    walk: &BTreeSet<[i32; 3]>,
    target: [i32; 3],
) -> Option<ShotStance> {
    shot_stance_aimed(world, walk, target, Aim::Centre)
}

/// [`shot_stance`] with each arc loosed through `aim`'s point of the block.
pub fn shot_stance_aimed(
    world: &World,
    walk: &BTreeSet<[i32; 3]>,
    target: [i32; 3],
    aim: Aim,
) -> Option<ShotStance> {
    let (lo, hi) = (f64::from(SHOT_REACH_MIN), f64::from(SHOT_REACH_MAX));
    let centre = [
        f64::from(target[0]) + 0.5,
        f64::from(target[1]) + 0.5,
        f64::from(target[2]) + 0.5,
    ];
    // Every cell in reach, nearest first (distances in thousandths, so the
    // order is exact, ADR-0006), ties by cell order; the first whose arc is
    // clear is the stance, and no farther cell's flight is solved.
    let mut near: Vec<(u64, [i32; 3], f64)> = walk
        .iter()
        .filter_map(|&cell| {
            let eye = eye_of(cell);
            let d = ((eye[0] - centre[0]).powi(2)
                + (eye[1] - centre[1]).powi(2)
                + (eye[2] - centre[2]).powi(2))
            .sqrt();
            (lo..=hi)
                .contains(&d)
                .then(|| ((d * 1000.0).round() as u64, cell, d))
        })
        .collect();
    near.sort_by_key(|&(key, cell, _)| (key, cell));
    near.into_iter()
        .find(|&(_, cell, _)| {
            let eye = eye_of(cell);
            clear_arc_through(world, eye, target, aim.point(eye, target))
        })
        .map(|(_, cell, distance)| ShotStance { cell, distance })
}

/// The stance of `shot` trigger `id` at `cell`, or its `DW1091`.
pub fn stance_or_unseen(
    world: &World,
    walk: &BTreeSet<[i32; 3]>,
    id: &str,
    cell: [i32; 3],
) -> Result<ShotStance, Failure> {
    shot_stance(world, walk, cell).ok_or_else(|| Failure {
        code: DW_SHOT_UNSEEN,
        message: format!(
            "`shot` trigger `{id}`'s target at {cell:?} is reached by no full-drawn arrow's \
             arc from a cell a body stands in between {SHOT_REACH_MIN} and {SHOT_REACH_MAX} \
             blocks of it ({} walk cell(s) examined): every flight through its centre meets a \
             block first. Clear the arc from the walk — an arrow rises over the straight line \
             and falls onto it — or move the target where one reaches it",
            walk.len()
        ),
    })
}

/// What the shot proof examined, zeroes included.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShotBinding {
    /// `shot` triggers judged, each with its stance and distance.
    pub stances: Vec<(String, ShotStance)>,
}

impl ShotBinding {
    /// The binding line.
    pub fn line(&self) -> String {
        let rows: Vec<String> = self
            .stances
            .iter()
            .map(|(t, s)| format!("`{t}` from {:?} at {:.1} blocks", s.cell, s.distance))
            .collect();
        format!(
            "shot binding (DW1090/DW1091): {} shot trigger(s) judged{}{}",
            self.stances.len(),
            if rows.is_empty() { "" } else { ": " },
            rows.join("; ")
        )
    }
}

/// The bows and crossbows a shot is loosed from.
pub(crate) const LAUNCHERS: &[&str] = &["bow", "crossbow"];
/// The arrows they loose.
pub(crate) const ARROWS: &[&str] = &["arrow", "spectral_arrow", "tipped_arrow"];

/// **The shot proof** over the build's final world (spec-0134 §2): every
/// `shot` trigger owes a bow or a crossbow and arrows a body holds by the
/// critical-path step that performs it (the last step when the path does not)
/// — read off `plan.movement`, the walk `DW1043` makes over every item the
/// campaign puts in a hand — else `DW1090`; and a [`shot_stance`] in the walk
/// region (the reach graph's standing cells), else `DW1091`. The stances are fixed on the plan for the emitter.
pub fn check_shots(plan: &Plan, world: &World) -> Result<ShotBinding, Failure> {
    let mut b = ShotBinding::default();
    let targets = plan.shot_targets();
    let walk = stance_walk(plan, world, &targets);
    let fixed = fix_stances(plan, world);
    for (id, cell, _) in &targets {
        let step = plan
            .critical_path
            .iter()
            .position(|s| s.trigger() == Some(id.as_str()))
            .unwrap_or(plan.critical_path.len());
        let held = |items: &[&str]| plan.movement.first_held(items).is_some_and(|s| s <= step);
        if !(held(LAUNCHERS) && held(ARROWS)) {
            return Err(Failure {
                code: delvewright_dsl::SHOT_UNTARGETED,
                message: format!(
                    "`shot` trigger `{id}` is performed at critical-path step {step}, and no \
                     source the campaign gives puts {} in a hand by then — a target nobody can \
                     shoot. Give a bow (or a crossbow) and arrows before it: a class kit, a \
                     `give-item` on an earlier beat, a container on the way",
                    if held(LAUNCHERS) {
                        "arrows"
                    } else if held(ARROWS) {
                        "a bow or a crossbow"
                    } else {
                        "a bow or a crossbow and arrows"
                    }
                ),
            });
        }
        // The stance the route proof's leg ended at, fixed the first time a
        // proof asked; a target with none is `DW1091`'s.
        let stance = match fixed.get(id) {
            Some(&c) => ShotStance {
                cell: c,
                distance: distance(c, *cell),
            },
            None => stance_or_unseen(world, &walk, id, *cell)?,
        };
        b.stances.push((id.clone(), stance));
    }
    Ok(b)
}

/// The cells a stance is chosen among: the walk region from where the party
/// begins ([`Plan::campaign_start`], [`World::walk_region`]), every cell of
/// which a leg's walk reaches from the party's own ground — never a floor only
/// an anchor of its own seats (a belfry's, beside its target), and never a
/// ledge only a jump of the launch set lands on. A campaign with no start
/// takes the walk region from its anchors. Empty for a campaign with no shot.
fn stance_walk(
    plan: &Plan,
    world: &World,
    targets: &[(String, [i32; 3], String)],
) -> BTreeSet<[i32; 3]> {
    if targets.is_empty() {
        return BTreeSet::new();
    }
    start_walk(plan, world)
}

/// **The walk region from where the party begins** ([`Plan::campaign_start`],
/// [`World::walk_region`]); from the anchors for a campaign with no start.
/// The one domain every act stance chosen with no leg of its own is chosen
/// among: a shot's, a `when` step's where its leg gives none, and a block a
/// `when` step sets (spec-0148 §7.2).
fn start_walk(plan: &Plan, world: &World) -> BTreeSet<[i32; 3]> {
    match plan.campaign_start() {
        Some((_, pos)) => world.walk_region(&[pos]),
        None => world.walk_region_rooted(&crate::compiler::edit::anchor_starts(plan)),
    }
}

/// From a body's eye in `cell` to `target`'s centre, in blocks.
fn distance(cell: [i32; 3], target: [i32; 3]) -> f64 {
    let eye = eye_of(cell);
    (0..3)
        .map(|i| (eye[i] - (f64::from(target[i]) + 0.5)).powi(2))
        .sum::<f64>()
        .sqrt()
}

/// **Every shot's stance, and every area `interact`'s click** (spec-0134 §2),
/// derived over `world` (spec-0151 §2: a derivation's result, carried by the
/// plan it makes, [`Plan::with_stances`]): each `shot` trigger's
/// [`shot_stance`] over that world's [`stance_walk`], and every later reader
/// (the legs, the export's `stand`, the binding) reads the same cells. A
/// target with no stance is left out, for `DW1091` to name.
pub fn stances(
    plan: &Plan,
    world: &World,
) -> (
    std::collections::BTreeMap<String, [i32; 3]>,
    std::collections::BTreeMap<String, super::AreaClick>,
) {
    let clicks = super::area::clicks(plan, world);
    // An area `interact` is used from its own stance (`nav::area`).
    let mut m: std::collections::BTreeMap<String, [i32; 3]> = clicks
        .iter()
        .map(|(id, c)| (id.clone(), c.stance))
        .collect();
    // A `shot` trigger is loosed from a stance chosen by the one rule an
    // act at a block is placed by ([`act_stance`]), in path order, each
    // leg starting where the one before it ended.
    let shots = shot_trigger_stances(plan, world, &m);
    m.extend(shots);
    // A `when` with a place is waited on from a standable cell of the box
    // its places share (spec-0145 §5.2), chosen in the world the leg to
    // it is walked in.
    let whens = when_stances(plan, world, &m);
    m.extend(whens);
    // spec-0148 §7.2: each block a `when` step sets by a use or a shot
    // is set from a stance of its own, except a value that lapses where
    // the step has a stand: that one is pressed from the stand.
    let entries = entry_stances(plan, world, &m);
    m.extend(entries);
    // A `collect` got by a use on a body is made from the stance the click
    // question finds for that use ([`gathered_stances`]).
    let gathers = gathered_stances(plan, world, &m);
    m.extend(gathers);
    (m, clicks)
}

/// **The stances a reader of `plan` over `world` reads**: the plan's own, once
/// the build derived them ([`stances`]); derived over `world` otherwise, for a
/// reader handed a plan the build never derived them for (a view, an edit
/// batch's re-check).
pub fn fix_stances<'p>(
    plan: &'p Plan,
    world: &World,
) -> std::borrow::Cow<'p, std::collections::BTreeMap<String, [i32; 3]>> {
    match &plan.act_stances {
        Some(m) => std::borrow::Cow::Borrowed(m),
        None => std::borrow::Cow::Owned(stances(plan, world).0),
    }
}

/// **Where each `collect` got by a use on a body is made from**, keyed by
/// its objective id: the stance [`crate::compiler::click::stance`] finds for
/// a use on the body ([`crate::compiler::click::gathered_target`]) with
/// nothing else standing — the one question the export asks of the press
/// (`plan::perform`) — nearest the collect's anchor, among the cells of the
/// leg the route proof walks into the step, else of the walk from every cell
/// the path stands the party in ([`ActDomain::stance`]), else of the walk a
/// holder's stance is chosen in, rooted at every placed anchor
/// ([`crate::compiler::holders::stance_walk`]): a collect the critical path
/// does not walk is made where a branch's walk reaches it. A collect with
/// none is left out, for [`check_gathered`] to name (`DW0426`).
pub fn gathered_stances(
    plan: &Plan,
    world: &World,
    stances: &std::collections::BTreeMap<String, [i32; 3]>,
) -> std::collections::BTreeMap<String, [i32; 3]> {
    let mut out = std::collections::BTreeMap::new();
    let rows = gathered_uses(plan);
    if rows.is_empty() {
        return out;
    }
    let domain = ActDomain::new(plan, world, stances, &|_| true);
    let mut anchored: Option<BTreeSet<[i32; 3]>> = None;
    for g in rows {
        let pick =
            |w: &World, walk: &BTreeSet<[i32; 3]>| gathered_stance(w, walk, &g.target, g.near);
        let found = domain.stance(plan, world, g.step, pick).or_else(|| {
            let walk =
                anchored.get_or_insert_with(|| crate::compiler::holders::stance_walk(plan, world));
            pick(world, walk)
        });
        if let Some(c) = found {
            out.insert(g.objective, c);
        }
    }
    out
}

/// **The stance a use on `target` is made from**, among `walk`, nearest
/// `near`: [`crate::compiler::click::stance`] for a use with nothing else
/// standing — the one question, asked as the export asks it of the press.
/// `None` when no cell of `walk` makes it.
pub fn gathered_stance(
    world: &World,
    walk: &BTreeSet<[i32; 3]>,
    target: &crate::compiler::click::Target,
    near: [i32; 3],
) -> Option<[i32; 3]> {
    crate::compiler::click::stance(
        &crate::compiler::click::Scene::new(world),
        target,
        crate::compiler::click::Input::Use,
        walk,
        near,
    )
    .ok()
    .map(|c| c.stance)
}

/// One `collect` got by a use on a body: its objective, the critical-path
/// step that walks it, the cell its stance is chosen nearest, and the body.
#[derive(Clone, Debug)]
pub struct GatheredUse {
    /// The objective id.
    pub objective: String,
    /// The actor the use is made on.
    pub actor: String,
    /// The item the use takes, in the hand.
    pub tool: &'static str,
    /// Its step on the critical path, where that path walks it.
    pub step: Option<usize>,
    /// The collect's own cell: its critical-path step's, else its anchor's,
    /// else the body's feet cell.
    pub near: [i32; 3],
    /// The body the use is made on, as the click question aims at it.
    pub target: crate::compiler::click::Target,
}

/// **Every `collect` got by a use on a body**, in the order the uses are
/// owed ([`crate::compiler::bodies::owed_uses`]), each objective once, aimed
/// at the body [`crate::compiler::click::gathered_target`] names.
pub fn gathered_uses(plan: &Plan) -> Vec<GatheredUse> {
    use crate::compiler::plan::Step;
    let standing = crate::compiler::click::standing(plan);
    let mut out: Vec<GatheredUse> = Vec::new();
    for u in crate::compiler::bodies::owed_uses(plan.campaign) {
        if out.iter().any(|g| g.objective == u.objective) {
            continue;
        }
        let Some((target, _)) =
            crate::compiler::click::gathered_target(plan, &standing, u.objective)
        else {
            continue;
        };
        let step = plan.critical_path.iter().position(|s| {
            matches!(s, Step::Collect { objective_id, gathered: true, dropped: None, .. }
                if objective_id == u.objective)
        });
        // The collect's own cell: its step's on the critical path, else its
        // anchor's, else (an anchor nothing resolves) the body's feet cell.
        let anchored = crate::compiler::plan::objective_quest(plan.campaign, u.objective).and_then(
            |(_, o)| match o {
                delvewright_dsl::Objective::Collect { anchor, .. } => {
                    plan.point_any(anchor.as_str())
                }
                _ => None,
            },
        );
        let near = step
            .and_then(|i| plan.critical_path[i].pos())
            .or(anchored)
            .unwrap_or_else(|| target.bx.lo.map(|v| v.floor() as i32));
        out.push(GatheredUse {
            objective: u.objective.to_string(),
            actor: u.actor.id.as_str().to_string(),
            tool: u.tool,
            step,
            near,
            target,
        });
    }
    out
}

/// What the gathered-use proof judged: every `collect` got by a use on a
/// body, and the stance each is made from.
#[derive(Clone, Debug, Default)]
pub struct GatheredBinding {
    /// `(objective, actor, stance, eye-to-box distance)` per collect judged.
    pub rows: Vec<(String, String, [i32; 3], f64)>,
}

impl GatheredBinding {
    /// The binding line, zeroes included.
    pub fn line(&self) -> String {
        let rows: Vec<String> = self
            .rows
            .iter()
            .map(|(o, a, s, d)| format!("`{o}` on `{a}` from {s:?} ({d:.2} block(s))"))
            .collect();
        format!(
            "gathered uses (DW0426): {} collect(s) got by a use on a body, each made from a \
             stance the click question meets{}{}",
            self.rows.len(),
            if rows.is_empty() { "" } else { ": " },
            rows.join("; ")
        )
    }
}

/// **The gathered-use proof** over the build's final world: every `collect`
/// got by a use on a body has a stance a use on the body meets from
/// ([`gathered_stances`]), else `DW0426` naming the collect, the body, the
/// reach and the walkable cell whose eye comes nearest it.
pub fn check_gathered(plan: &Plan, world: &World) -> Result<GatheredBinding, Failure> {
    use crate::compiler::click::{Eye, eye_gap};
    let fixed = fix_stances(plan, world);
    let mut b = GatheredBinding::default();
    let mut walk: Option<BTreeSet<[i32; 3]>> = None;
    for g in gathered_uses(plan) {
        let reach = g.target.reach();
        let Some(stance) = fixed.get(&g.objective).copied() else {
            let walk = walk.get_or_insert_with(|| {
                let mut w = crate::compiler::holders::stance_walk(plan, world);
                w.extend(start_walk(plan, world));
                w
            });
            let nearest = walk
                .iter()
                .filter(|c| world.rest_kind(**c) == Some(crate::compiler::nav::RestKind::Standing))
                .map(|c| (eye_gap(world, Eye::Foot(*c), &g.target.bx), *c))
                .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let nearest = nearest.map_or_else(
                || "no cell the party walks to".to_string(),
                |(d, c)| format!("the cell whose eye comes nearest it, by distance alone, is {c:?}, {d:.2} blocks off"),
            );
            return Err(Failure {
                code: crate::compiler::pressable::DW_TRIGGER_UNPRESSABLE,
                message: format!(
                    "`collect` objective `{}` is got by a use with `{}` on the body of `{}`, and \
                     no cell the party walks to makes that use: none has its eye within {reach} \
                     blocks (the entity reach) of the body's box {:?}..{:?} along a line no \
                     block stops; {nearest}. A player cannot make this press. Prescription: \
                     move the body's mark within reach of a cell the party stands on — beside \
                     the rim of its pond, at the edge of its pen — or give the party footing \
                     within reach of where it stands",
                    g.objective,
                    g.tool,
                    g.actor,
                    round3(g.target.bx.lo),
                    round3(g.target.bx.hi),
                ),
            });
        };
        b.rows.push((
            g.objective,
            g.actor,
            stance,
            eye_gap(world, Eye::Foot(stance), &g.target.bx),
        ));
    }
    Ok(b)
}

/// A point to a thousandth, for a message.
fn round3(p: [f64; 3]) -> [f64; 3] {
    p.map(|v| (v * 1000.0).round() / 1000.0)
}

/// **Where each block a `when` step sets is set from** (spec-0148 §7.2),
/// keyed by [`crate::compiler::plan::EntrySet::stance_key`]: for a `use`, the
/// cell whose eye reaches the block within a block's interaction reach and
/// sees it ([`super::stance_cells`], the one question a press is judged by),
/// nearest the block, ties by cell; for a `shot`, the [`shot_stance`]. The
/// cells are the ones the party walks to on the leg the route proof walks
/// into the step, in that leg's world, as a `when`'s place is waited on
/// ([`when_stances`]): a block in an area the party is carried to is set from
/// where it stands there. Where the step has no such leg, the walk region
/// from every cell the path stands the party in decides. A row with no such
/// cell has none, for `compiler::entry::check` to name.
pub fn entry_stances(
    plan: &Plan,
    world: &World,
    stances: &std::collections::BTreeMap<String, [i32; 3]>,
) -> std::collections::BTreeMap<String, [i32; 3]> {
    use crate::compiler::plan::{EntrySet, Step};
    use delvewright_dsl::blockshape::PlayerInput;
    let mut out = std::collections::BTreeMap::new();
    let rows: Vec<(usize, String, &EntrySet)> = plan
        .critical_path
        .iter()
        .enumerate()
        .filter_map(|(i, s)| match s {
            Step::When {
                of, place, sets, ..
            } => Some((i, of, place, sets)),
            _ => None,
        })
        .flat_map(|(i, of, place, sets)| {
            sets.iter().enumerate().filter_map(move |(k, e)| {
                let own = match e.input {
                    PlayerInput::Use | PlayerInput::Shot => !(e.lapses() && place.is_some()),
                    _ => false,
                };
                own.then(|| (i, EntrySet::stance_key(of, k), e))
            })
        })
        .collect();
    if rows.is_empty() {
        return out;
    }
    let domain = ActDomain::new(plan, world, stances, &|_| true);
    for (step, key, e) in rows {
        let at = |w: &World, walk: &BTreeSet<[i32; 3]>| match e.input {
            PlayerInput::Shot => shot_stance_aimed(w, walk, e.cell, Aim::Face).map(|s| s.cell),
            _ => entry_use_stance(w, walk, e.cell, &e.block),
        };
        if let Some(c) = domain.stance(plan, world, Some(step), at) {
            out.insert(key, c);
        }
    }
    out
}

/// **Where a party act at a block is made from** (spec-0148 §7.2): the one
/// rule a `shot` trigger's stance and each block a `when` step sets by a use
/// or a shot are chosen by. The cells are the ones the party walks to on the
/// leg the route proof walks into the step, in that leg's world — every gate
/// held shut on that leg shut ([`World::walked_leg_region_state`]) — so a
/// block in an area the party is carried to is set from where it stands
/// there. Where the step has no such leg, or the leg gives none, the walk
/// region from every cell the path stands the party in — where it begins,
/// and every place a step walks or carries it to — in the final world
/// decides; it holds the walk from where the party begins, so a stance that
/// rule found is never lost.
struct ActDomain {
    /// The path's positions, as the route proof walks them.
    positions: Vec<super::route::VisitedPos>,
    /// The walk region from every position the path stands the party in.
    everywhere: BTreeSet<[i32; 3]>,
}

impl ActDomain {
    /// The domain over the path's positions with the act stances fixed so
    /// far; `root` says which positions may root the walk from everywhere (a
    /// shot step whose stance is not fixed yet stands at its target, which
    /// is no place a body stands).
    fn new(
        plan: &Plan,
        world: &World,
        stances: &std::collections::BTreeMap<String, [i32; 3]>,
        root: &dyn Fn(usize) -> bool,
    ) -> Self {
        let positions = super::route::walked_positions_of(
            plan.campaign_start().map(|(_, pos)| pos),
            &plan.critical_path,
            &plan.critical_path_transport,
            Some(stances),
        );
        let mut roots: Vec<[i32; 3]> = positions
            .iter()
            .filter(|p| root(p.src_step))
            .map(|p| p.pos)
            .collect();
        roots.sort_unstable();
        roots.dedup();
        let everywhere = if roots.is_empty() {
            start_walk(plan, world)
        } else {
            let mut w = world.walk_region(&roots);
            w.extend(start_walk(plan, world));
            w
        };
        ActDomain {
            positions,
            everywhere,
        }
    }

    /// The stance `pick` chooses for an act of walked step `step`: on the
    /// leg into it first, else from everywhere. `None` for a step not on the
    /// path is chosen from everywhere.
    fn stance(
        &self,
        plan: &Plan,
        world: &World,
        step: Option<usize>,
        pick: impl Fn(&World, &BTreeSet<[i32; 3]>) -> Option<[i32; 3]>,
    ) -> Option<[i32; 3]> {
        let leg = step.and_then(|step| {
            self.positions
                .windows(2)
                .find(|p| p[1].src_step == step && !p[1].transport_before)
                .map(|p| {
                    let st = world.walked_leg_region_state(
                        &plan.region_events,
                        &|g, s| plan.gate_fired_before(g, s),
                        p[0].src_step,
                        step,
                    );
                    let leg_world = (!st.is_empty()).then(|| world.with_region_state(&st));
                    let walk = {
                        let leg = leg_world.as_ref().unwrap_or(world);
                        LegStart::of(
                            world,
                            leg,
                            &plan.region_events,
                            &|g, s| plan.gate_fired_before(g, s),
                            &p[0],
                            step,
                            false,
                        )
                        .region(leg, p[0].pos)
                    };
                    (leg_world, walk)
                })
        });
        leg.and_then(|(lw, walk)| pick(lw.as_ref().unwrap_or(world), &walk))
            .or_else(|| pick(world, &self.everywhere))
    }
}

/// **Every `shot` trigger's stance** (spec-0134 §2, chosen as spec-0148 §7.2
/// chooses an entry's): by [`ActDomain::stance`], in the order the path
/// performs the triggers, each one's leg starting from the stance fixed for
/// the act before it. A trigger the path does not perform is chosen from
/// everywhere; one with no stance is left out, for `DW1091` to name.
fn shot_trigger_stances(
    plan: &Plan,
    world: &World,
    fixed: &std::collections::BTreeMap<String, [i32; 3]>,
) -> std::collections::BTreeMap<String, [i32; 3]> {
    let mut targets: Vec<(Option<usize>, String, [i32; 3])> = plan
        .shot_targets()
        .into_iter()
        .map(|(id, cell, _)| {
            let step = plan
                .critical_path
                .iter()
                .position(|s| s.trigger() == Some(id.as_str()));
            (step, id, cell)
        })
        .collect();
    targets.sort_by(|a, b| (a.0.is_none(), a.0, &a.1).cmp(&(b.0.is_none(), b.0, &b.1)));
    let mut m = fixed.clone();
    let mut out = std::collections::BTreeMap::new();
    for (step, id, cell) in targets {
        let unfixed: BTreeSet<usize> = plan
            .critical_path
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                matches!(s, crate::compiler::plan::Step::Trigger { on: "shot", trigger_id, .. }
                    if !m.contains_key(trigger_id.as_str()))
            })
            .map(|(i, _)| i)
            .collect();
        let domain = ActDomain::new(plan, world, &m, &|i| !unfixed.contains(&i));
        if let Some(c) = domain.stance(plan, world, step, |w, walk| {
            shot_stance(w, walk, cell).map(|s| s.cell)
        }) {
            m.insert(id.clone(), c);
            out.insert(id, c);
        }
    }
    out
}

/// The stance a block at `cell` holding `block` is used from: among `walk`,
/// the stance [`crate::compiler::click::stance`] finds for a use on it
/// ([`crate::compiler::click::Target::pressed`], its outline and the faces
/// the use takes effect on — the target the export's `when` row is aimed
/// at), nearest the block, ties by cell (ADR-0006).
pub fn entry_use_stance(
    world: &World,
    walk: &BTreeSet<[i32; 3]>,
    cell: [i32; 3],
    block: &str,
) -> Option<[i32; 3]> {
    crate::compiler::click::stance(
        &crate::compiler::click::Scene::new(world),
        &crate::compiler::click::Target::pressed(cell, block),
        crate::compiler::click::Input::Use,
        walk,
        cell,
    )
    .ok()
    .map(|c| c.stance)
}

/// **Where each `when` step with a place is waited on** (spec-0145 §5.2,
/// §5.3), keyed by the objective or the trigger it waits for: a standable
/// cell of the box its `place` atoms share, nearest the box's centre column
/// at its floor, ties by cell (ADR-0006).
///
/// The cell is chosen in the world **as the story stands on the leg the
/// route proof walks to the step** — every gate held shut on that leg shut
/// ([`World::walked_leg_region_state`]) — among the cells that leg's start
/// walks to there: it is the cell the leg ends at and the cell the export
/// hands the party to wait on. A cell of the box only a later beat opens (a
/// door in the box's footprint) is no stance: the walk stops short of it, and
/// a body sent to it waits against the door. Where that leg's world gives
/// none (the step is carried to, or the box is shut off on that leg), the
/// walk region from where the party begins in `world` decides, and `DW0850`
/// refuses any stance the proven walk does not deliver the party to
/// ([`crate::compiler::reach::judge_reach_completion`]). A box with no
/// standable cell has no stance: `DW0850` names it
/// ([`crate::compiler::reach::check_when_places`]). `stances` holds every
/// act stance fixed before these, from which the legs into the steps start.
pub fn when_stances(
    plan: &Plan,
    world: &World,
    stances: &std::collections::BTreeMap<String, [i32; 3]>,
) -> std::collections::BTreeMap<String, [i32; 3]> {
    let whens: Vec<(usize, &str, [i32; 3], [i32; 3])> = plan
        .critical_path
        .iter()
        .enumerate()
        .filter_map(|(i, s)| match s {
            crate::compiler::plan::Step::When {
                of,
                place: Some((lo, hi)),
                ..
            } => Some((i, of.id(), *lo, *hi)),
            _ => None,
        })
        .collect();
    if whens.is_empty() {
        return std::collections::BTreeMap::new();
    }
    let walk = start_walk(plan, world);
    let positions = super::route::walked_positions_of(
        plan.campaign_start().map(|(_, pos)| pos),
        &plan.critical_path,
        &plan.critical_path_transport,
        Some(stances),
    );
    let mut out = std::collections::BTreeMap::new();
    for (step, id, lo, hi) in whens {
        let centre = [
            (lo[0] + hi[0]).div_euclid(2),
            lo[1],
            (lo[2] + hi[2]).div_euclid(2),
        ];
        let d2 = |c: &[i32; 3]| -> i64 { (0..3).map(|i| i64::from(c[i] - centre[i]).pow(2)).sum() };
        let standable_in = |w: &World| -> Vec<[i32; 3]> {
            let mut cells = Vec::new();
            for x in lo[0]..=hi[0] {
                for y in lo[1]..=hi[1] {
                    for z in lo[2]..=hi[2] {
                        if w.walk_stands([x, y, z]) {
                            cells.push([x, y, z]);
                        }
                    }
                }
            }
            cells
        };
        // The leg the route proof walks into this step, in that leg's world.
        let on_leg = positions
            .windows(2)
            .find(|p| p[1].src_step == step && !p[1].transport_before)
            .and_then(|p| {
                let st = world.walked_leg_region_state(
                    &plan.region_events,
                    &|g, s| plan.gate_fired_before(g, s),
                    p[0].src_step,
                    step,
                );
                let owned;
                let leg_world: &World = if st.is_empty() {
                    world
                } else {
                    owned = world.with_region_state(&st);
                    &owned
                };
                // The bot's own route: the leg it is walked along on cue to
                // the cell it waits on, so the walk relation, as the route
                // proof walks it.
                let reached = LegStart::of(
                    world,
                    leg_world,
                    &plan.region_events,
                    &|g, s| plan.gate_fired_before(g, s),
                    &p[0],
                    step,
                    false,
                )
                .region(leg_world, p[0].pos);
                standable_in(leg_world)
                    .into_iter()
                    .filter(|c| reached.contains(c))
                    .min_by_key(|c| (d2(c), *c))
            });
        let best = on_leg.or_else(|| {
            let cells = standable_in(world);
            cells
                .iter()
                .filter(|c| walk.contains(*c))
                .min_by_key(|c| (d2(c), **c))
                .or_else(|| cells.iter().min_by_key(|c| (d2(c), **c)))
                .copied()
        });
        if let Some(c) = best {
            out.insert(id.to_string(), c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::nav::testkit::floored;

    /// A hall 50 long on x, a target block in the far wall at `[49, 66, 1]`.
    fn hall(walls: &[[i32; 3]]) -> (World, BTreeSet<[i32; 3]>) {
        let w = floored(50, 3, 65, walls);
        let walk = (0..48)
            .flat_map(|x| (0..3).map(move |z| [x, 65, z]))
            .filter(|c| w.rest_kind(*c) == Some(crate::compiler::nav::RestKind::Standing))
            .collect();
        (w, walk)
    }

    #[test]
    fn the_nearest_clear_cell_past_the_minimum_is_the_stance() {
        let (w, walk) = hall(&[[49, 65, 1], [49, 66, 1]]);
        let s = shot_stance(&w, &walk, [49, 66, 1]).expect("a clear hall has a stance");
        assert!(s.distance >= f64::from(SHOT_REACH_MIN));
        assert!(clear_arc(&w, eye_of(s.cell), [49, 66, 1]));
        // Nearest: the cell one closer stands under the minimum.
        assert!(s.distance < f64::from(SHOT_REACH_MIN) + 1.0, "{s:?}");
    }

    #[test]
    fn a_hall_walled_across_has_no_stance() {
        let wall: Vec<[i32; 3]> = (0..3).flat_map(|z| [[44, 65, z], [44, 66, z]]).collect();
        let (w, walk) = hall(&wall);
        let walk: BTreeSet<[i32; 3]> = walk.into_iter().filter(|c| c[0] < 44).collect();
        assert!(shot_stance(&w, &walk, [49, 66, 1]).is_none());
        let f = stance_or_unseen(&w, &walk, "trigger/t", [49, 66, 1]).unwrap_err();
        assert_eq!(f.code, "DW1091");
    }

    /// An open field 46 long on x, floored at `y` 64, a target block at
    /// `[40, 66, 1]`, and `extra` solid; the walk is the cells 32 to 40
    /// blocks off, whose arcs climb over a block above the straight line.
    fn field(extra: &[[i32; 3]]) -> (World, BTreeSet<[i32; 3]>) {
        let mut solid: BTreeSet<[i32; 3]> = (0..46)
            .flat_map(|x| (0..3).map(move |z| [x, 64, z]))
            .collect();
        solid.insert([40, 66, 1]);
        solid.extend(extra.iter().copied());
        let w = World::from_solid_cells(solid);
        let walk = (0..=8).map(|x| [x, 65, 1]).collect();
        (w, walk)
    }

    #[test]
    fn a_ceiling_over_the_line_that_the_arc_meets_has_no_stance() {
        // A roof one block over the head of every body, from x 18 to 24: the
        // straight line from each eye to the centre passes under it; every arc
        // rises into it.
        let roof: Vec<[i32; 3]> = (18..=24)
            .flat_map(|x| (0..3).map(move |z| [x, 67, z]))
            .collect();
        let (w, walk) = field(&roof);
        let target = [40, 66, 1];
        for c in &walk {
            let eye = eye_of(*c);
            let centre = [40.5, 66.5, 1.5];
            let line =
                crate::compiler::nav::walk_cells(eye, centre, |q| q != target && !w.is_clear(q));
            assert_eq!(line, None, "{c:?}: the straight line is clear");
        }
        assert!(shot_stance(&w, &walk, target).is_none());
        assert_eq!(
            stance_or_unseen(&w, &walk, "trigger/t", target)
                .unwrap_err()
                .code,
            "DW1091"
        );
    }

    #[test]
    fn a_block_on_the_line_under_the_arc_leaves_a_stance() {
        // One block on the straight line at x 20, which every arc from the
        // walk passes over.
        let (w, walk) = field(&[[20, 66, 1]]);
        let target = [40, 66, 1];
        for c in &walk {
            let line = crate::compiler::nav::walk_cells(eye_of(*c), [40.5, 66.5, 1.5], |q| {
                q != target && !w.is_clear(q)
            });
            assert_eq!(
                line,
                Some([20, 66, 1]),
                "{c:?}: the straight line is blocked"
            );
        }
        let s = shot_stance(&w, &walk, target).expect("the arc clears the block");
        assert_eq!(s.cell, [8, 65, 1], "nearest first");
    }

    #[test]
    fn a_target_past_the_maximum_has_no_stance() {
        let (w, walk) = hall(&[]);
        let walk: BTreeSet<[i32; 3]> = walk.into_iter().filter(|c| c[0] < 5).collect();
        assert!(shot_stance(&w, &walk, [49, 66, 1]).is_none());
    }
}
