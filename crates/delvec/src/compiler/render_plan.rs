//! `render-plan.json` emission (spec-0003 visual tier / spec-0007 rendering infra).
//!
//! The compiler knows every world coordinate, so the visual-tier camera plan is
//! **computed, not guessed**: one deterministic shot list derived from the layout,
//! each shot carrying a camera (pos + orientation) and a machine-generated
//! `expect` checklist derived from the DSL. `delvec frames` draws one frame per
//! shot; the generation-time vision agent reviews each frame against its
//! `expect` strings (findings are DSL-addressable, same shape as playtest notes).
//!
//! ## Camera convention: Minecraft's own
//!
//! `pos`/`look_at` are world coordinates (block-centre floats). `yaw`/`pitch` are
//! **Minecraft degrees**, aimed from `pos` at `look_at` — the numbers `/tp` and
//! the debug screen speak, the cutscene aim and the showcase record use:
//! - `yaw = atan2(-dx, dz)`: `0` faces +Z (south), `90` faces −X (west), `180`
//!   north, `-90` east.
//! - `pitch = atan2(-dy, hypot(dx, dz))`: positive looks **down**, `0` is level.
//! - `fov` is the vertical field of view, degrees; every shot states it.
//!
//! ## The state a frame is of (spec-0112 §3)
//!
//! Every shot states the world its frame stands in (`world`: `at-load`, or
//! `after-<step>` — a key of `validation/worlds/`), the clock it is of (`sky`:
//! `{time, daytime_ticks, weather, set_by}`) and the mode it is drawn in
//! (`mode`: `quick` for every review kind). A frame stands in the
//! configuration in which the player meets what it shows: a POV shot in its
//! leg's, an `interact` shot in the arrival at its objective's step (at load
//! when no critical-path step does the objective), every other kind at load
//! ([`crate::compiler::view::review::frame_worlds`]).
//!
//! ## Determinism
//!
//! Shots are emitted in a fixed order (spawn → per-area interiors+seams → NPCs →
//! interacts → gates → **player-POV** → cutscenes → **threshold**), every list is plan-ordered or sorted, and
//! there is no RNG or wall-clock input — so `render-plan.json` rides the ADR-0006
//! double-build byte-identity gate like every other output.
//!
//! ## Every camera's eye cell is proven clear (`DW0724`)
//!
//! A camera whose eye cell holds a block renders the inside of that block, and a
//! picture of the inside of a block is indistinguishable from a picture of a
//! featureless room. That is a fact about **a camera**, so it holds for every kind
//! here and not just for the one that needed it first — `Shots::push` is the
//! single door a shot enters through, and [`render_plan`] is the only constructor
//! of a plan document, so it takes the world and proves every eye before there
//! is a document at all — each **in the world its frame stands in** (spec-0112
//! §7.4): the configuration of the critical-path arrival the shot stands at,
//! so an eye in a region shut on its leg is refused, naming the world.
//!
//! Six of the seven kinds place their camera at a fixed stand-off from the thing
//! they frame, and a fixed offset into authored geometry lands inside a block
//! about a quarter of the time. Measured over every campaign and fixture that
//! builds: **204 of 752 cameras** — 144 seam, 38 gate, 16 NPC, 6 interact — stood
//! inside a block, and every one of the 27 campaigns had at least one. So the
//! stand-off is a *preference*, not a position: a camera whose own cell holds a
//! block stands instead at the furthest clear point on its own sight line
//! ([`crate::compiler::camera::stand_in_open_air`], the walk `delvec frames
//! --campaign --at` takes too), and says so (`camera.requested_pos` +
//! `camera.standoff`), because a displaced camera is invisible in its own frame.
//! It yields to that one fact and nothing else — an interior shot's eye is
//! deliberately outside the room and is not pulled through the roof it is
//! looking past.
//!
//! `pov` is the exception, and the object decides it rather than the author: that
//! eye IS the player's, 1.62 over a DW0314-proven-standable waypoint, so moving
//! it would stop it being the player's view. It is never moved, and a violation
//! there stays a hard `DW0724` against the derivation.
//!
//! ## Player-POV shots (the player's own eye)
//!
//! The other kinds are overhead/orbit cameras — useful for assembly review but not
//! for judging what the *player* sees, the owner's standing concern. The `pov` kind
//! closes that gap: a first-person camera at eye height ([`EYE_HEIGHT`] = 1.62) on
//! every corner-thinned critical-path waypoint (the same [`crate::compiler::waypoints::thin`]
//! list the harness replays), looking along the walk toward the next waypoint and,
//! at each leg's final waypoint, toward the objective anchor it arrives at. Each
//! shot carries its leg index, the objective it serves, and a one-sentence machine
//! `expect` line composed from campaign data (area name + objective/anchor names +
//! hint) — the (image ↔ expect) pair a vision model reviews. Every POV eye sits at
//! the eye-height of a DW0314-proven-standable waypoint, so the camera is provably
//! in open air; the DW0724 self-check ([`crate::compiler::nav::verify_camera_eyes`]) enforces
//! it structurally, for this kind and every other.
//!
//! ## Threshold shots (spec-0123 §3.4)
//!
//! A building is judged from its door: one `threshold` shot per portal seam on
//! a vertical face of every box, the eye on the opening's sill at
//! [`EYE_HEIGHT`] in its middle column, looking along the face's inward normal
//! at the play space's centre; and one per open side, the eye in the outside
//! approach cell at the side's middle. Like a `pov` eye it is the body's own,
//! so a block on its sight line never moves it; a block in its cell (a shut
//! way's bar) stands it one cell further out. The review reads each frame
//! blind — the trade, the front, the thing — before it opens the `expect`.
//! The plan states the count as `threshold_shots` and the build prints
//! `threshold shots: T over P place(s), D door(s), O open side(s)`, zeroes
//! included.
//!
//! ## `horizon` (the render layer is told, never guesses)
//!
//! The plan states the generator fact ([`horizon_fact`]: `{"kind": "ocean",
//! "sea_level": 62}`, or a valley's extent) as a fact of the campaign. The
//! review worlds carry the generator's own ground in every chunk they write
//! (spec-0112 §5.3), and a valley's extent widens the box a frame loads
//! ([`loaded_extent`]). A `void` base (the default) emits no key.
//!
//! ## `sky` (the declared hour reaches the renderer)
//!
//! `world.json` states the hour the delve is played at, and `DW0890` holds the
//! approved design's rows equal to the skies this world reaches. The plan's
//! top-level `sky` states the declared initial hour as a fact of the campaign:
//! `{"time": "dusk", "daytime_ticks": 12000, "weather": "rain"}` — the keyword
//! an author wrote, the vanilla `daytime` tick it sets (the number the sun's
//! position is a function of), and the declared initial weather; the panorama
//! is taken under it. Every shot states its own `sky` besides
//! (`{time, daytime_ticks, weather, set_by}`): the clock of the configuration
//! its frame stands in, the latest forced `set-time` and `set-weather` before
//! it, else the world's ([`crate::compiler::view::review::Clock`]). `delvec
//! frames` draws each frame under its shot's sky, and refuses a shot that
//! states none. A showcase camera takes its sky from the picture it answers
//! instead (spec-0079 §5).
//!
//! ## `lighting` stamp (declared-dark areas stay reviewable)
//!
//! POV and interior shots carry a `lighting` stamp derived **purely from the
//! shot's area's stage-1 declarations** ([`area_lighting_stamp`]): `lighting`
//! declared (the relight pass guarantees `min_light`) → `{"profile": "lit"}`;
//! only `mitigation: "night-vision"` declared → `{"profile": "dark",
//! "mitigation": "night-vision"}`; both → lit profile plus the mitigation;
//! neither → **no stamp key at all**, so campaigns without lighting declarations
//! stay byte-identical. The stamp is metadata for the review: a frame of a
//! declared-dark, night-vision room is drawn at the lightmap without the
//! effect, and its index entry says to judge it in game under night vision
//! (spec-0112 §11 item 5).

use delvewright_dsl::{
    AreaMitigation, Campaign, Diagnostic, HorizonBase, LightingProfile, Objective,
};
use serde_json::{Value, json};

use crate::compiler::failure::Failure;
use crate::compiler::nav::{CameraEye, LegRoute, World};
use crate::compiler::plan::{Plan, ResolvedAnchor, Step};
use crate::compiler::registry::PrefabRegistry;
use crate::compiler::view::review::FrameWorlds;

/// Player eye height above the standing cell's floor (vanilla: 1.62 blocks). The
/// first-person camera sits here so a render frames exactly what the player sees.
///
/// The metrics table (spec-0049 §2) is the one definition. A camera that framed
/// a different eye from the one the navigation model proves standability for
/// would be photographing a body that is not the player's, and before the table
/// there was nothing that could have gone red about it.
pub use delvewright_dsl::metrics::PLAYER_EYE_HEIGHT as EYE_HEIGHT;

/// First-person field of view, degrees (vanilla default ~70°).
pub const POV_FOV_DEG: f64 = 70.0;

/// Unit facing vector for a Minecraft facing keyword (north = −Z).
fn facing_vec(facing: Option<&str>) -> [f64; 3] {
    match facing {
        Some("north") => [0.0, 0.0, -1.0],
        Some("south") => [0.0, 0.0, 1.0],
        Some("east") => [1.0, 0.0, 0.0],
        Some("west") => [-1.0, 0.0, 0.0],
        _ => [0.0, 0.0, 1.0], // default south, matching the summon yaw default
    }
}

/// Aim a camera at `look_at` from `pos`; returns `(yaw_deg, pitch_deg)` in
/// Minecraft's convention.
fn aim(pos: [f64; 3], look_at: [f64; 3]) -> (f64, f64) {
    let dx = look_at[0] - pos[0];
    let dy = look_at[1] - pos[1];
    let dz = look_at[2] - pos[2];
    let yaw = (-dx).atan2(dz).to_degrees();
    let horiz = (dx * dx + dz * dz).sqrt();
    let pitch = (-dy).atan2(horiz).to_degrees();
    (round3(yaw), round3(pitch))
}

/// Round to 3 decimals so float formatting is stable across platforms (the
/// determinism gate compares bytes; a repeatable rounding avoids libm ulp drift).
fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

fn centre(pos: [i32; 3]) -> [f64; 3] {
    [pos[0] as f64 + 0.5, pos[1] as f64, pos[2] as f64 + 0.5]
}

fn camera(pos: [f64; 3], look_at: [f64; 3], fov: f64) -> Value {
    let (yaw, pitch) = aim(pos, look_at);
    json!({
        "pos": [round3(pos[0]), round3(pos[1]), round3(pos[2])],
        "yaw": yaw,
        "pitch": pitch,
        "look_at": [round3(look_at[0]), round3(look_at[1]), round3(look_at[2])],
        "fov": round3(fov),
    })
}

/// The vertical field of view a shot states when its kind declares none.
pub const DEFAULT_FOV_DEG: f64 = 70.0;

/// The thin (wall-normal) axis of an inclusive `[from,to]` region, or `None` when
/// it is not planar (no axis with `from == to`); prefers the first such axis.
fn thin_axis(from: [i32; 3], to: [i32; 3]) -> Option<usize> {
    (0..3).find(|&a| from[a] == to[a])
}

fn region_centre(from: [i32; 3], to: [i32; 3]) -> [f64; 3] {
    [
        (from[0] + to[0]) as f64 / 2.0 + 0.5,
        (from[1] + to[1]) as f64 / 2.0 + 1.0,
        (from[2] + to[2]) as f64 / 2.0 + 0.5,
    ]
}

/// Resolve the campaign spawn as `(area, pos, facing)` — the first area to
/// resolve an entry anchor, through the compiler's own resolver
/// (`Plan::entry_point_facing`) rather than a literal name. What an entry
/// anchor is called is not this planner's question, and framing the cell the
/// party arrives at is the whole job here.
fn spawn_of(plan: &Plan) -> Option<(String, [i32; 3], Option<String>)> {
    for area in &plan.areas {
        if let Some((pos, facing)) = plan.entry_point_facing(&area.area_id) {
            return Some((area.area_id.clone(), pos, facing));
        }
    }
    None
}

// ---- player-POV shots (spec-0003 visual tier: the player's own eye) ----------

/// One planned first-person player-POV shot: a camera at eye height standing on a
/// proven critical-path waypoint, looking the way the player walks. This is the
/// tier that lets a vision review judge the scene as the player actually sees it —
/// not from the overhead/orbit cameras of the other shot kinds.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PovShot {
    /// Stable shot id (`pov/leg{L}/wp{W}`).
    pub(crate) id: String,
    /// Destination area id of the leg.
    pub(crate) area: String,
    /// Critical-path leg index (order the player walks the legs).
    pub(crate) leg: usize,
    /// Waypoint index within the leg (0 = leg start).
    pub(crate) wp: usize,
    /// The `critical_path` step the leg arrives at (spec-0089 §8).
    pub(crate) step: usize,
    /// The `critical_path` step the leg walks from: with [`PovShot::step`], the
    /// walked leg whose configuration the frame stands in (spec-0112 §5 item 1).
    pub(crate) from_step: usize,
    /// Objective id this leg walks toward, if resolvable.
    pub(crate) objective: Option<String>,
    /// The standing (feet) cell — a DW0314-proven-standable waypoint.
    pub(crate) standing_cell: [i32; 3],
    /// Camera eye world position (feet + [`EYE_HEIGHT`], block-centred).
    pub(crate) eye: [f64; 3],
    /// World point the camera looks at (next waypoint's eye, or — at the leg's
    /// final waypoint — the objective anchor it arrives at).
    pub(crate) look_at: [f64; 3],
    /// One-sentence machine description of what this frame should show, composed
    /// from campaign data (area name + objective/anchor names + hint).
    pub(crate) expect_line: String,
    /// Structural expect checks appended after the description.
    pub(crate) extra_expect: Vec<String>,
    /// What the aim came out as: the third input of the description, beside
    /// the leg's context and the compass ([`word_pov_shots`]).
    pub(crate) arriving: Arrival,
}

impl PovShot {
    /// The integer block the eye sits in — the cell the DW0724 clear-eye self-check
    /// verifies is unoccupied.
    pub fn eye_cell(&self) -> [i32; 3] {
        eye_cell(self.eye)
    }
}

/// The integer block a camera eye sits in. One derivation, shared by every shot
/// kind, so "which cell is this camera in" cannot mean two things.
pub fn eye_cell(eye: [f64; 3]) -> [i32; 3] {
    [
        eye[0].floor() as i32,
        eye[1].floor() as i32,
        eye[2].floor() as i32,
    ]
}

/// Plan the deterministic first-person POV shot list from the DW0311-proven
/// critical-path routes: one camera at eye height on every corner-thinned waypoint
/// (the same thinning the harness replays — turns + endpoints, never every cell),
/// oriented along the walk toward the next waypoint, and — at each leg's final
/// waypoint — toward the objective anchor it arrives at. A walking frame whose
/// aim frames nothing the campaign declares looks farther along the leg
/// ([`walking_aim`]). Pure and deterministic (route order → waypoint order; no
/// RNG/clock), so it rides the ADR-0006 gate.
pub(crate) fn pov_shots(
    plan: &Plan,
    routes: &[LegRoute],
    world: &crate::compiler::nav::World,
) -> Vec<PovShot> {
    let targets = crate::compiler::framing::collect_targets(plan);
    let mut shots = Vec::new();
    for (leg, route) in routes.iter().enumerate() {
        // The cells a climb holds in between its ends are no stop (spec-0099):
        // the same rule the waypoint export takes.
        let wps: Vec<[i32; 3]> = crate::compiler::waypoints::thin(&route.cells, &route.use_gates)
            .into_iter()
            .filter(|c| !crate::compiler::waypoints::held_inside(route, c))
            .collect();
        if wps.is_empty() {
            continue;
        }
        let objective = objective_at_step(plan, route.to_step);
        let ctx = leg_context(plan, route, objective.as_deref());
        let last = wps.len() - 1;
        for (wp, &cell) in wps.iter().enumerate() {
            // A climb's take-hold cell is not a view (spec-0099): the hop from it
            // is the climb, and a body taking hold faces the wall the climbable
            // hangs on — the frame is that wall, a blank rectangle, measured on
            // the gallery's cabin ladder. The shot before it frames the climb
            // ahead. The id keeps its index, so the stops around it do not move.
            if wp < last
                && route
                    .climbs
                    .iter()
                    .any(|r| r.from == cell && r.to == wps[wp + 1])
            {
                continue;
            }
            let eye = [
                cell[0] as f64 + 0.5,
                cell[1] as f64 + EYE_HEIGHT,
                cell[2] as f64 + 0.5,
            ];
            let (look_at, arriving) = if wp < last {
                // The shot before a climb's take-hold frames the climb: it looks
                // where the climb lands, not level at the wall the climbable
                // hangs on.
                let into_climb = wp + 2 <= last
                    && route
                        .climbs
                        .iter()
                        .any(|r| r.from == wps[wp + 1] && r.to == wps[wp + 2]);
                let ahead = if into_climb {
                    &wps[wp + 2..]
                } else {
                    &wps[wp + 1..]
                };
                (walking_aim(world, &targets, eye, ahead), Arrival::Walking)
            } else {
                // Leg's final waypoint: the frame is of the objective it arrives
                // at, and [`arrival_aim`] is what decides where to point. A press
                // made from a stance the click question found (spec-0150 §3)
                // ends its leg at that stance, not at what it presses: the
                // objective is the step's own place.
                let t = match plan.critical_path.get(route.to_step) {
                    Some(
                        s @ (Step::Interact { .. } | Step::Trigger { .. } | Step::Collect { .. }),
                    ) => s.pos().unwrap_or(route.to),
                    _ => route.to,
                };
                let anchor = [t[0] as f64 + 0.5, t[1] as f64 + 1.0, t[2] as f64 + 0.5];
                arrival_aim(&wps, eye, anchor)
            };
            let compass = compass_toward(eye, look_at);
            let expect_line = compose_pov_expect(&ctx, compass, arriving);
            shots.push(PovShot {
                id: format!("pov/leg{leg}/wp{wp}"),
                area: ctx.area_id.clone(),
                leg,
                wp,
                step: route.to_step,
                from_step: route.from_step,
                objective: objective.clone(),
                standing_cell: cell,
                eye,
                look_at,
                expect_line,
                extra_expect: vec![
                    "camera at standing eye height (1.62) — a first-person view, not overhead or \
                     orbit"
                        .to_string(),
                    "the way ahead is open — no wall or block clipping the near camera".to_string(),
                ],
                arriving,
            });
        }
    }
    shots
}

/// **The POV shots' descriptions, worded by `plan`** (spec-0151 §10.8): each
/// shot's `expect_line` composed again from its leg's context in `plan` —
/// over `routes`, the routes [`pov_shots`] was handed — its compass and its
/// arrival. Shots [`pov_shots`] made over the plan with its words erased,
/// worded by the plan of the same stage, are the shots it makes over that
/// plan.
pub(crate) fn word_pov_shots(plan: &Plan, routes: &[LegRoute], shots: &mut [PovShot]) {
    for shot in shots {
        let Some(route) = routes.get(shot.leg) else {
            continue;
        };
        let ctx = leg_context(plan, route, shot.objective.as_deref());
        shot.expect_line =
            compose_pov_expect(&ctx, compass_toward(shot.eye, shot.look_at), shot.arriving);
    }
}

/// Where a walking frame looks: the next waypoint's eye (past a climb's
/// take-hold, where the climb lands), the way the player walks, when that
/// frame holds a declared target in frame by
/// [`crate::compiler::framing::resolve_targets`] at the review frame's size —
/// the question `tools/ci/check-gallery-render.py` asks of every view. Whether
/// a target is in sight is the one sight rule over the build's nav world. When it holds none,
/// the eye of the first later waypoint of the leg whose frame holds a declared
/// target both in frame and in sight: the player looking farther along the
/// walk, to the next thing there is to see. A turned frame owes a clear line
/// as well, so a camera never turns to face a wall a target stands behind.
/// When no later waypoint answers, the nearest declared target ahead of the
/// walk (on the walked side of the eye, horizontally) whose frame holds it in
/// sight: the player glancing at the nearest thing ahead there is to see.
/// When nothing answers, the frame keeps the next waypoint, and the view gate
/// names it as framing nothing.
fn walking_aim(
    world: &crate::compiler::nav::World,
    targets: &[crate::compiler::framing::Target],
    eye: [f64; 3],
    ahead: &[[i32; 3]],
) -> [f64; 3] {
    let eye_of = |c: &[i32; 3]| {
        [
            c[0] as f64 + 0.5,
            c[1] as f64 + EYE_HEIGHT,
            c[2] as f64 + 0.5,
        ]
    };
    let frames = |look_at: [f64; 3], in_sight: bool| {
        let cam = crate::compiler::framing::Camera::looking_at(
            eye,
            look_at,
            crate::compiler::framing::DEFAULT_FOV,
        );
        let (inside, _) = crate::compiler::framing::resolve_targets(
            world,
            &cam,
            crate::compiler::view::frames::REVIEW_SIZE,
            crate::compiler::view::frames::REVIEW_SIZE,
            targets,
        );
        inside.iter().any(|r| !in_sight || !r.occluded())
    };
    let next = eye_of(&ahead[0]);
    if frames(next, false) {
        return next;
    }
    if let Some(a) = ahead[1..].iter().map(eye_of).find(|a| frames(*a, true)) {
        return a;
    }
    let heading = [next[0] - eye[0], next[2] - eye[2]];
    let mut glances: Vec<(f64, usize, [f64; 3])> = targets
        .iter()
        .enumerate()
        .filter_map(|(i, t)| {
            let c = t.centre();
            let d = [c[0] - eye[0], c[1] - eye[1], c[2] - eye[2]];
            (d[0] * heading[0] + d[2] * heading[1] > 0.0)
                .then(|| ((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(), i, c))
        })
        .collect();
    glances.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    glances
        .into_iter()
        .map(|(_, _, c)| c)
        .find(|c| frames(*c, true))
        .unwrap_or(next)
}

/// What a POV frame is a frame OF, which is also what its `expect` line may
/// claim. **A shot's `expect` is a claim the emitter has to be able to keep**,
/// so the two are decided together and there is no way to compose the sentence
/// without saying which of these the aim came out as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Arrival {
    /// Mid-leg: the camera looks along the walk at the next waypoint.
    Walking,
    /// The leg's last waypoint, with the objective anchor somewhere ahead of the
    /// eye — the camera is aimed at it and the frame contains it.
    AtObjectiveAhead,
    /// The leg's last waypoint, with the objective anchor in the eye's **own**
    /// horizontal cell: the player is standing on top of it. No horizontal aim
    /// puts it in frame, so the camera keeps the approach heading and the
    /// `expect` line stops claiming the objective is ahead.
    AtObjectiveUnderfoot,
}

/// How far ahead an arrival frame aims when the objective is closer than that:
/// a first-person view wants depth in front of the eye, not a wall of anchor.
const ARRIVAL_LOOK_DISTANCE: f64 = 4.0;

/// Below this horizontal separation (blocks) the objective anchor is treated as
/// being in the eye's own column: `[Arrival::AtObjectiveUnderfoot]`. Half a
/// block, because eye and anchor are both block-centred, so anything they do not
/// share a cell with is at least a whole block away.
const UNDERFOOT_RADIUS: f64 = 0.5;

/// Where an arrival frame looks, and what it is therefore allowed to claim.
///
/// **The aim is derived from the objective and from nothing else.** It used to
/// be derived from the walk: when the anchor was within two blocks horizontally
/// the camera extended the last leg's heading a fixed distance and the objective
/// was never consulted, while the `expect` line went on asserting *the objective
/// should be ahead in frame*. On a route that arrives by walking PAST an anchor
/// and turning — the ordinary shape of arriving at an NPC beside a bench — the
/// heading points 180° away from it: two frames of the drill campaign stood one
/// block from the counter's body, looked four blocks the other way, and returned
/// a wall and an empty floor under an `expect` line saying the counter was
/// there. Nothing about that is a convention question: `look_at` is a world
/// point, so the sign of `dot((look_at − eye)ₕ, (anchor − eye)ₕ)` settles it.
///
/// Three cases, and the objective decides which:
///
/// * far enough to frame directly (≥ [`ARRIVAL_LOOK_DISTANCE`]) — look straight
///   at the anchor;
/// * closer than that but in a different column — look **along the direction of
///   the anchor**, out to [`ARRIVAL_LOOK_DISTANCE`] at the anchor's height. The
///   objective is then centred and near, with the room behind it, rather than
///   filling the frame or dragging the pitch toward the floor;
/// * inside the eye's own column ([`UNDERFOOT_RADIUS`]) — the player is standing
///   on it. There is no aim that shows it, so the camera keeps the walked
///   heading and the sentence changes.
fn arrival_aim(wps: &[[i32; 3]], eye: [f64; 3], anchor: [f64; 3]) -> ([f64; 3], Arrival) {
    let (dx, dz) = (anchor[0] - eye[0], anchor[2] - eye[2]);
    let horiz = (dx * dx + dz * dz).sqrt();
    if horiz >= ARRIVAL_LOOK_DISTANCE {
        return (anchor, Arrival::AtObjectiveAhead);
    }
    if horiz > UNDERFOOT_RADIUS {
        let (ux, uz) = (dx / horiz, dz / horiz);
        return (
            [
                eye[0] + ux * ARRIVAL_LOOK_DISTANCE,
                anchor[1],
                eye[2] + uz * ARRIVAL_LOOK_DISTANCE,
            ],
            Arrival::AtObjectiveAhead,
        );
    }
    let dir = walked_heading(wps);
    (
        [
            eye[0] + dir[0] * ARRIVAL_LOOK_DISTANCE,
            anchor[1],
            eye[2] + dir[1] * ARRIVAL_LOOK_DISTANCE,
        ],
        Arrival::AtObjectiveUnderfoot,
    )
}

/// The horizontal unit heading `(dx, dz)` of the last walked segment (previous →
/// final waypoint), falling back to east — never a zero vector, so an arrival
/// camera with nothing to aim at still faces a definite way.
///
/// Only [`Arrival::AtObjectiveUnderfoot`] reads this. The anchor is deliberately
/// not a fallback here: a heading toward an anchor in the eye's own column is
/// the sub-block direction of a rounding error.
fn walked_heading(wps: &[[i32; 3]]) -> [f64; 2] {
    let last = wps.len() - 1;
    let seg = last
        .checked_sub(1)
        .map(|p| {
            let (a, b) = (wps[p], wps[last]);
            [(b[0] - a[0]) as f64, (b[2] - a[2]) as f64]
        })
        .unwrap_or([0.0, 0.0]);
    let len = (seg[0] * seg[0] + seg[1] * seg[1]).sqrt();
    if len > 1e-6 {
        [seg[0] / len, seg[1] / len]
    } else {
        [1.0, 0.0]
    }
}

/// The objective id whose critical-path step is `step` (inverse of
/// `plan.objective_steps`), or `None` for a non-objective step.
fn objective_at_step(plan: &Plan, step: usize) -> Option<String> {
    plan.objective_steps
        .iter()
        .find(|(_, v)| **v == step)
        .map(|(o, _)| o.clone())
}

/// Resolved leg-destination context for POV expect composition.
struct LegContext {
    area_id: String,
    area_name: String,
    /// Human phrase for what the player walks toward ("Perimedes", "the door").
    target: String,
    /// The objective's one-line hint, if any (trimmed to one clause).
    hint: Option<String>,
}

/// Resolve the destination area name, target phrase, and hint for a leg.
fn leg_context(plan: &Plan, route: &LegRoute, objective: Option<&str>) -> LegContext {
    let c = plan.campaign;
    let step = plan.critical_path.get(route.to_step);
    let (target, area_id) = match step {
        Some(Step::TalkTo { npc_id, .. }) => (npc_name(c, npc_id), plan.npc_area(npc_id)),
        Some(Step::Reach { anchor_id, .. }) => {
            (anchor_phrase(anchor_id), anchor_area(plan, anchor_id))
        }
        Some(Step::Interact { anchor_id, .. }) => {
            (anchor_phrase(anchor_id), anchor_area(plan, anchor_id))
        }
        Some(Step::Collect { .. }) => ("the cache".to_string(), None),
        Some(Step::Kill { .. }) => ("the fight".to_string(), None),
        _ => ("the objective".to_string(), None),
    };
    // Prefer the objective's quest area (authoritative) when known.
    let area_id = objective
        .and_then(|o| objective_area(plan, o))
        .or_else(|| area_id.map(str::to_string))
        .unwrap_or_default();
    let area_name = area_name_of(c, &area_id);
    let hint = objective
        .and_then(|o| find_objective(c, o))
        .and_then(|o| o.hint())
        .map(first_clause);
    LegContext {
        area_id,
        area_name,
        target,
        hint,
    }
}

/// Compose the one-sentence POV description — **the claim the aim keeps**, which
/// is why [`Arrival`] and not a bool decides it: the underfoot case cannot say
/// the objective is ahead, and a reviewer told to look for it there would record
/// a finding against a frame that is correct.
fn compose_pov_expect(ctx: &LegContext, compass: &str, arriving: Arrival) -> String {
    let place = if ctx.area_name.is_empty() {
        String::new()
    } else {
        format!(" in {}", ctx.area_name)
    };
    let hint = || {
        ctx.hint
            .as_ref()
            .map(|h| format!(" ({h})"))
            .unwrap_or_default()
    };
    match arriving {
        Arrival::AtObjectiveAhead => format!(
            "First-person view arriving at {}{place}{} — the objective should be ahead in frame.",
            ctx.target,
            hint()
        ),
        Arrival::AtObjectiveUnderfoot => format!(
            "First-person view arriving at {}{place}{} — the objective is in the cell the player \
             stands in, so it is under the frame and not in it; the view looks {compass} along the \
             way the player walked in.",
            ctx.target,
            hint()
        ),
        Arrival::Walking => format!(
            "First-person view walking {compass}{place} toward {} — the path ahead should be open.",
            ctx.target
        ),
    }
}

/// The dominant cardinal direction from `eye` toward `look_at` (Minecraft: −Z is
/// north). Ties break toward the X axis for determinism.
fn compass_toward(eye: [f64; 3], look_at: [f64; 3]) -> &'static str {
    let dx = look_at[0] - eye[0];
    let dz = look_at[2] - eye[2];
    if dx.abs() >= dz.abs() {
        if dx >= 0.0 { "east" } else { "west" }
    } else if dz >= 0.0 {
        "south"
    } else {
        "north"
    }
}

/// The display name of an NPC, or its id's local part. The render plan is a
/// reviewer artifact, never a text component and never rendered by a client, so
/// authored names appear here as their English source (`l10n::plain`) — a named
/// exclusion under spec-0029, listed in `docs/reference/compiler.md`.
fn npc_name(c: &Campaign, npc_id: &str) -> String {
    c.npcs
        .content
        .npcs
        .iter()
        .find(|n| n.id.as_str() == npc_id)
        .map(|n| delvewright_dsl::l10n::plain(&n.name).to_string())
        .unwrap_or_else(|| local_of(npc_id))
}

/// Humanize an anchor id into a phrase ("anchor/door" → "the door").
fn anchor_phrase(anchor_id: &str) -> String {
    let local = local_of(anchor_id).replace(['_', '-'], " ");
    format!("the {local}")
}

/// The area id of a point/gate anchor (first area declaring it), if any.
fn anchor_area<'p>(plan: &'p Plan, anchor_id: &str) -> Option<&'p str> {
    plan.anchors
        .keys()
        .find(|(_, name)| name == anchor_id)
        .map(|(area, _)| area.as_str())
}

/// The quest area id of an objective, via its quest.
fn objective_area(plan: &Plan, obj_id: &str) -> Option<String> {
    let quest_id = plan
        .campaign
        .quests
        .content
        .quests
        .iter()
        .find(|q| q.objectives.iter().any(|o| o.id().as_str() == obj_id))
        .map(|q| q.id.as_str())?;
    plan.quest_area(quest_id).map(str::to_string)
}

/// Look up an objective by id in the stage-5 quests.
fn find_objective<'a>(c: &'a Campaign, obj_id: &str) -> Option<&'a Objective> {
    c.quests
        .content
        .quests
        .iter()
        .flat_map(|q| &q.objectives)
        .find(|o| o.id().as_str() == obj_id)
}

/// The display name of an area, or empty. Reviewer artifact — English source, per
/// [`npc_name`].
fn area_name_of(c: &Campaign, area_id: &str) -> String {
    c.world
        .content
        .areas
        .iter()
        .find(|a| a.id.as_str() == area_id)
        .map(|a| delvewright_dsl::l10n::plain(&a.name).to_string())
        .unwrap_or_default()
}

/// The first clause of a hint (up to the first sentence end), trimmed — keeps the
/// expect line to one sentence. Reviewer artifact, so the hint is read as its
/// English source (`l10n::plain`) — a spec-0029 named exclusion.
fn first_clause(hint: &str) -> String {
    let hint = delvewright_dsl::l10n::plain(hint);
    let end = hint.find(['.', ';', '—']).unwrap_or(hint.len());
    hint[..end].trim().to_string()
}

/// The local (post-`/`) part of an id.
fn local_of(id: &str) -> String {
    id.rsplit('/').next().unwrap_or(id).to_string()
}

// ---- one door into the shot list ------------------------------------------

/// One shot on its way into the plan, as [`Shots::push`] takes it.
///
/// Every kind fills the same fields, so a kind cannot quietly acquire a camera
/// nobody else's rules apply to. In particular there is no way to state a camera
/// position here without the eye cell being recorded for the clear-eye proof:
/// both come from this one `eye`.
#[derive(serde::Serialize)]
struct Shot {
    /// Stable shot id (`spawn`, `seam/keep/0`, `pov/leg0/wp3`, …).
    id: String,
    /// The shot `kind` string, and the kind the diagnostic names.
    kind: &'static str,
    /// The area the shot belongs to (`""` when the plan cannot name one).
    area: String,
    /// The camera eye, in world coordinates.
    eye: [f64; 3],
    /// The point the camera is aimed at.
    look_at: [f64; 3],
    /// An explicit field of view, for the kinds that frame like a player.
    fov: Option<f64>,
    /// Top-level keys this kind carries beyond the common ones.
    extra: Vec<(&'static str, Value)>,
    /// The machine `expect` checklist a vision review reads against the frame.
    expect: Vec<Value>,
    /// Whether the area's stage-1 `lighting` declaration is stamped on
    /// ([`area_lighting_stamp`]).
    stamped: bool,
    /// The critical-path arrival the frame stands at: the world it stands in
    /// is that arrival's ([`FrameWorlds::per_arrival`]), and its eye is proven
    /// in that arrival's own configuration.
    world: usize,
    /// A stated rotation (Minecraft yaw, pitch), for a camera whose pose is
    /// given rather than aimed at a point: a cutscene keyframe.
    aim: Option<(f64, f64)>,
    /// A `threshold` eye's second stand: one cell further out along its
    /// normal, taken when the first holds a block (a shut way's bar).
    fallback: Option<[f64; 3]>,
}

/// The shot list under construction, the eye cells the clear-eye proof owes a
/// verdict on, and the worlds both are judged against.
///
/// [`Shots::push`] is the only way a shot enters the plan, and it does four
/// things no kind may skip: it stands the camera up in open air in the frame's
/// own world, it writes the resulting eye into the shot's `camera`, it records
/// that same eye for the `DW0724` proof in that world, and it states the
/// frame's world, clock and mode. A kind added later gets all four whether or
/// not its author thought about it.
struct Shots<'c> {
    campaign: &'c Campaign,
    plan: &'c Plan<'c>,
    frames: &'c FrameWorlds,
    /// The nav world every configuration is laid over.
    base: &'c World,
    /// Per arrival, its nav world once asked (`None` inside: the base).
    navs: Vec<Option<Option<World>>>,
    shots: Vec<Value>,
    eyes: Vec<(usize, CameraEye)>,
    /// How many cameras could not stand at their requested stand-off.
    pulled_in: usize,
}

impl<'c> Shots<'c> {
    fn new(plan: &'c Plan<'c>, frames: &'c FrameWorlds, base: &'c World) -> Self {
        Shots {
            campaign: plan.campaign,
            plan,
            frames,
            base,
            navs: (0..frames.stand_count()).map(|_| None).collect(),
            shots: Vec::new(),
            eyes: Vec::new(),
            pulled_in: 0,
        }
    }

    /// The nav world of arrival `i`.
    fn nav(&mut self, i: usize) -> &World {
        if self.navs[i].is_none() {
            self.navs[i] = Some(self.frames.stand_config(i).world(self.base));
        }
        match &self.navs[i] {
            Some(Some(w)) => w,
            _ => self.base,
        }
    }

    fn push(&mut self, shot: Shot) {
        // A `pov` camera is the PLAYER's eye: it is already 1.62 above a
        // DW0314-proven-standable waypoint, and moving it would stop it being the
        // player's view — the one thing that kind exists to show. Every other kind
        // states a stand-off from a subject it frames, which is a preference and
        // not a position. The distinction is a property of the kind, so it is read
        // off the kind here rather than chosen per shot.
        let requested = shot.eye;
        // A `cutscene` camera is a keyframe the datapack flies: never moved,
        // like a POV eye — a keyframe inside a block is `DW0724` against it.
        let pov = shot.kind == "pov" || shot.kind == "cutscene";
        // A `threshold` eye is the body's own view of a place from its door
        // or its open side: what stands between it and the room is what the
        // frame exists to show, so a block on its sight line never moves it.
        // Only a block in its own cell does — a shut way's bar — and then it
        // stands one cell further out, before the bar.
        let threshold = shot.kind == "threshold";
        let world = self.nav(shot.world);
        // A stand-off whose sight line to its subject crosses a block draws the
        // block, not the subject — a spawn camera outside the hall draws the
        // hall's wall. Past the subject's own cells, the first block on the line
        // from the subject outward is where the frame's view ends.
        // An `interior` overview is exempt: it stands over the whole stack it
        // looks down into by construction (above the ground, over every place
        // stacked over its column), and pulling it through a lid would put it
        // inside the place it is the overview of.
        let subject = eye_cell(shot.look_at);
        let mut past_subject = false;
        let sight_blocked = shot.kind != "interior"
            && crate::compiler::nav::walk_cells(shot.look_at, requested, |c| {
                let blocked = !world.is_clear(c);
                if !blocked {
                    past_subject = true;
                }
                past_subject && blocked && c != subject
            })
            .is_some();
        let fallback = shot.fallback.filter(|f| {
            threshold && !world.is_clear(eye_cell(requested)) && world.is_clear(eye_cell(*f))
        });
        let eye = if let Some(f) = fallback {
            f
        } else if pov
            || (threshold && world.is_clear(eye_cell(requested)))
            || (world.is_clear(eye_cell(requested)) && !sight_blocked)
        {
            // The requested stand-off is honoured wherever it sees its subject.
            // It yields to two facts of the world the frame stands in: the cell
            // it names holds a block, or a block stands between it and the
            // subject (an `interior` overview excepted, above) — a frame drawn
            // from real geometry shows that block.
            requested
        } else {
            // The subject may itself be a block in this world — a gate a frame
            // at load shows shut — so the camera stands before it, at the
            // farthest open point on its own sight line.
            crate::compiler::camera::stand_before(
                |cell| !world.is_clear(cell),
                shot.look_at,
                requested,
            )
            .unwrap_or(requested)
        };
        let moved = eye != requested;
        if moved {
            self.pulled_in += 1;
        }
        let mut cam = camera(eye, shot.look_at, shot.fov.unwrap_or(DEFAULT_FOV_DEG));
        if let Some((yaw, pitch)) = shot.aim {
            cam["yaw"] = json!(round3(yaw));
            cam["pitch"] = json!(round3(pitch));
        }
        let cam_obj = cam.as_object_mut().expect("camera is a JSON object");
        if moved {
            // A displaced camera is invisible in its own frame, so the plan says
            // where it was asked to stand and why it does not.
            cam_obj.insert(
                "requested_pos".to_string(),
                json!([
                    round3(requested[0]),
                    round3(requested[1]),
                    round3(requested[2])
                ]),
            );
            cam_obj.insert(
                "standoff".to_string(),
                json!(
                    "pulled-in — the requested stand-off is inside geometry; the camera stands \
                       at the furthest clear point on its own sight line"
                ),
            );
        }
        let fw = &self.frames.worlds[self.frames.stand_world(shot.world)];
        let mut obj = serde_json::Map::new();
        obj.insert("id".to_string(), json!(shot.id));
        obj.insert("kind".to_string(), json!(shot.kind));
        obj.insert("area".to_string(), json!(shot.area));
        for (k, v) in shot.extra {
            obj.insert(k.to_string(), v);
        }
        obj.insert("camera".to_string(), cam);
        obj.insert("world".to_string(), json!(fw.key));
        obj.insert("sky".to_string(), fw.clock.to_json(self.plan));
        obj.insert("mode".to_string(), json!(review_mode(shot.kind)));
        obj.insert("expect".to_string(), Value::Array(shot.expect));
        if shot.stamped
            && let Some(stamp) = area_lighting_stamp(self.campaign, &shot.area)
        {
            obj.insert("lighting".to_string(), stamp);
        }
        self.eyes.push((
            shot.world,
            CameraEye {
                shot_id: shot.id,
                kind: shot.kind,
                cell: eye_cell(eye),
                world: fw.key.clone(),
            },
        ));
        self.shots.push(Value::Object(obj));
    }

    /// `DW0724` over every eye, each in its own arrival's configuration.
    /// Returns how many distinct world keys the eyes were proven in, and the
    /// first eye refused in each world: `DW0724` reports under `shots-read`
    /// (spec-0151 §7), so the proof goes on past one.
    fn prove_eyes(
        &mut self,
        picture: &crate::compiler::blockstate::BlockMap,
    ) -> (usize, Vec<Failure>) {
        let mut by_world: std::collections::BTreeMap<usize, Vec<CameraEye>> = Default::default();
        for (w, e) in std::mem::take(&mut self.eyes) {
            by_world.entry(w).or_default().push(e);
        }
        let worlds = by_world
            .keys()
            .map(|a| self.frames.stand_world(*a))
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        let mut refused = Vec::new();
        for (w, eyes) in &by_world {
            let config = self.frames.stand_config(*w);
            let block_at = |c: [i32; 3]| {
                config
                    .blocks(picture)
                    .get(&c)
                    .map(|b| b.as_str().to_string())
            };
            let nav = self.nav(*w);
            if let Err(f) = crate::compiler::nav::verify_camera_eyes(nav, eyes, &block_at) {
                refused.push(f);
            }
        }
        self.eyes = by_world
            .into_iter()
            .flat_map(|(w, v)| v.into_iter().map(move |e| (w, e)))
            .collect();
        (worlds, refused)
    }
}

/// The stand a POV shot's frame is in: its walked leg's configuration
/// (spec-0112 §5 item 1), or — for a leg the frame set was built without — its
/// arrival's.
fn pov_stand(frames: &FrameWorlds, shot: &PovShot) -> usize {
    frames
        .leg_stand(shot.from_step, shot.step)
        .unwrap_or_else(|| shot.step.min(frames.arrivals.len() - 1))
}

/// **The mode a frame is drawn in, from what it asks** (spec-0112 §6.1 item 4):
/// `quick` — the lightmap the client draws from the light the world carries —
/// for every review kind. The showcase cameras and the panorama are hq; they
/// are no shot of this plan.
pub fn review_mode(_kind: &str) -> &'static str {
    "quick"
}

/// Build the `render-plan.json` value for a compiled plan (spec-0003), proving
/// every camera's eye cell clear in `world` — the final assembled model the shots
/// will be rendered from — before there is a document at all.
///
/// There is no way to a render-plan value that skips the proof: this function is
/// the only constructor and it takes the world. Returns `DW0724` naming the first
/// camera that could not be stood up, and — alongside the document — any
/// advisory the proof owes, including the zero-binding one.
///
/// The document states its own binding counts (`camera_eye_proof`: how many
/// cameras were examined, how many had to be pulled in), because a proof that
/// examined nothing must not read like a proof that examined everything and found
/// nothing.
///
/// Pure and deterministic: shot order is spawn → per-area interiors + seams →
/// NPCs → interacts → gates → player-POV, every list plan-ordered or sorted, no
/// RNG and no clock, so the result rides the ADR-0006 double-build gate.
/// The world y a body stands on outside the pieces, for a horizon that BUILT
/// ground, or `None` for one that did not (`void`, `ocean` — nothing outside a
/// piece but air or the level generator's own sea).
/// The top of the ground a site plan declares at column `(x, z)`: the terrain's
/// surface on an `open` site, the region's top on a `solid` one, and nothing
/// for a campaign without a site plan.
fn declared_fill_top(plan: &Plan, x: i32, z: i32) -> f64 {
    let Some(b) = plan.blockout.as_ref() else {
        return f64::MIN;
    };
    if !b.ground.is_declared() {
        return f64::MIN;
    }
    if b.ground.is_open() {
        return b
            .ground
            .top(i64::from(x), i64::from(z))
            .map_or(f64::MIN, |t| t as f64 + 1.0);
    }
    b.ground.region().1[1] as f64 + 1.0
}

/// The top of everything placed over column `(x, z)`, or `f64::MIN` where
/// nothing is: every placed piece whose footprint covers it, and every place of
/// a site plan whose shell does — its ceiling course and the roof courses over
/// it, out to its eaves — since a place a stand-in masses is a place without a
/// piece.
fn stacked_top(plan: &Plan, x: i32, z: i32) -> f64 {
    let pieces = plan
        .areas
        .iter()
        .flat_map(|a| a.pieces.iter())
        .map(|p| p.bbox())
        .filter(|(lo, hi)| x >= lo[0] && x <= hi[0] && z >= lo[2] && z <= hi[2])
        .map(|(_, hi)| f64::from(hi[1]));
    let places = plan
        .blockout
        .iter()
        .flat_map(|b| b.boxes.iter())
        .filter_map(|b| {
            let reach = 1 + b.roof.as_ref().map_or(0, |r| i64::from(r.eaves));
            let (x, z) = (i64::from(x), i64::from(z));
            let covers = x >= b.foot[0] - reach
                && x <= b.foot[1] + reach
                && z >= b.foot[2] - reach
                && z <= b.foot[3] + reach;
            covers.then(|| {
                let lid = b.floor + i64::from(b.clearance);
                (lid + b.roof.as_ref().map_or(0, |r| i64::from(r.courses))) as f64
            })
        });
    pieces.chain(places).fold(f64::MIN, f64::max)
}

fn ground_plane(plan: &Plan) -> Option<f64> {
    plan.surround
        .as_ref()
        .map(|s| f64::from(s.valley.floor_top_y + 1))
}

///
/// `frames` is the build's frame worlds
/// ([`crate::compiler::view::review::frame_worlds`]): every shot states the
/// world it stands in, and its eye is proven clear there. `picture` is the
/// bytes a picture starts from ([`crate::compiler::view::beat::picture_base`]):
/// every POV shot states the configuration its leg is walked in (`after`,
/// spec-0089 §8), and the camera record's `after` rules are asked (`DW0721`).
pub fn render_plan(
    plan: &Plan,
    prefabs: &PrefabRegistry,
    pov: &[PovShot],
    cutscenes: &[crate::compiler::nav::CutsceneShotFrames],
    world: &World,
    frames: &FrameWorlds,
    picture: &crate::compiler::blockstate::BlockMap,
) -> Result<(Value, Vec<Diagnostic>), Failure> {
    let c = plan.campaign;
    // spec-0089 §8: the configuration each POV shot stands in — per leg, the
    // step whose configuration the leg arrives under and the cells its bytes
    // move from load.
    let load = frames.worlds[0].config.blocks(picture);
    let mut moved: std::collections::BTreeMap<usize, usize> = std::collections::BTreeMap::new();
    let pov_after: Vec<Value> = pov
        .iter()
        .map(|shot| {
            let wi = frames.stand_world(pov_stand(frames, shot));
            let cells = *moved
                .entry(wi)
                .or_insert_with(|| frames.worlds[wi].config.moved_from(&load));
            let after = plan.critical_path[..shot.step.min(plan.critical_path.len())]
                .iter()
                .rev()
                .find_map(crate::compiler::view::beat::step_id);
            json!({ "step": after, "cells_moved": cells })
        })
        .collect();
    let mut out = Shots::new(plan, frames, world);
    let at_load = 0usize;

    // --- spawn -------------------------------------------------------------
    if let Some((area, pos, facing)) = spawn_of(plan) {
        let f = facing_vec(facing.as_deref());
        let base = centre(pos);
        // Camera behind the player (opposite the spawn facing), raised, looking
        // the way the player faces.
        let eye = [base[0] - f[0] * 5.0, base[1] + 3.0, base[2] - f[2] * 5.0];
        let look = [base[0] + f[0] * 2.0, base[1] + 1.0, base[2] + f[2] * 2.0];
        out.push(Shot {
            id: "spawn".to_string(),
            kind: "spawn",
            area,
            eye,
            look_at: look,
            fov: None,
            extra: Vec::new(),
            expect: vec![
                Value::String(
                    "spawn point clear — player can stand, not suffocating or falling".into(),
                ),
                Value::String("area entry framed — no void gap at the floor".into()),
            ],
            stamped: false,
            aim: None,
            fallback: None,
            world: at_load,
        });
    }

    // --- per-area interiors + seams ---------------------------------------
    for area in &plan.areas {
        for (pi, piece) in area.pieces.iter().enumerate() {
            let (min, max) = piece.bbox();
            let cx = (min[0] + max[0]) as f64 / 2.0 + 0.5;
            let cy = min[1] as f64 + 1.0;
            let cz = (min[2] + max[2]) as f64 / 2.0 + 0.5;
            // Dollhouse overview: eye above a corner, aimed down at the interior
            // centre.
            //
            // **Above the GROUND, not merely above the piece.** The offset is
            // from the piece and always was, and what changed under it is that
            // the world outside a piece is no longer guaranteed to be nothing:
            // a horizon that builds a landform puts real ground at its own walk
            // plane, and a piece whose top is below that plane is a sunken
            // storey with terrain over it. At a piece-relative offset the eye
            // then sits INSIDE the ground and `DW0724` refuses the shot — which
            // it is right to do, and which no campaign could ever satisfy,
            // because the occupying block is the world rather than anything an
            // author placed. Clearing the walk plane is not nudging a camera to
            // make a picture come out; it is an overview standing over the
            // ground it is an overview of.
            let over = ground_plane(plan).map_or(max[1] as f64, |g| (max[1] as f64).max(g));
            // The same reasoning, for the ground a site plan DECLARES
            // (spec-0098 §2b): over an `open` site's terrain at the eye's own
            // column, and over the whole region of a `solid` one, whose every
            // unclaimed cell is rock.
            let over = over.max(declared_fill_top(plan, min[0] - 2, min[2] - 2));
            // And over every OTHER place stacked over the eye's column: a plan
            // may stand one place over another (two treehouses up one trunk,
            // a loft over a cellar), and an eye three courses over this piece
            // then sits inside the one above it. The overview stands over the
            // whole stack it looks down into.
            let over = over.max(stacked_top(plan, min[0] - 2, min[2] - 2));
            let eye = [min[0] as f64 - 1.5, over + 3.0, min[2] as f64 - 1.5];
            let look = [cx, cy, cz];
            let lit = piece_is_lit(prefabs, &piece.prefab_id);
            let mut expect = vec![
                Value::String("room interior assembled — walls, floor and ceiling intact".into()),
                Value::String("no floating or clipped blocks at piece bounds".into()),
            ];
            expect.push(Value::String(match lit {
                Some(true) => "room declared lit — no dark frame".into(),
                Some(false) => {
                    "room declared dark — mitigation expected (night-vision/placed light)".into()
                }
                None => "room lighting unmeasured — verify readability".into(),
            }));
            out.push(Shot {
                id: format!("interior/{}/{pi}", short(&area.area_id)),
                kind: "interior",
                area: area.area_id.clone(),
                eye,
                look_at: look,
                fov: None,
                extra: vec![("prefab", json!(piece.prefab_id))],
                expect,
                stamped: true,
                aim: None,
                fallback: None,
                world: at_load,
            });
        }
        // Seam (doorway) shots: air-clear seals are cut openings between mated
        // pieces; wall-fill seals seal dead-end sockets (skipped — nothing to see).
        for (si, seal) in area.seals.iter().enumerate() {
            if seal.block != "minecraft:air" {
                continue;
            }
            let ctr = region_centre(seal.from, seal.to);
            let axis = thin_axis(seal.from, seal.to).unwrap_or(2);
            let mut n = [0.0, 0.0, 0.0];
            n[axis] = 1.0;
            let eye = [ctr[0] + n[0] * 4.0, ctr[1] + 1.5, ctr[2] + n[2] * 4.0];
            out.push(Shot {
                id: format!("seam/{}/{si}", short(&area.area_id)),
                kind: "seam",
                area: area.area_id.clone(),
                eye,
                look_at: ctr,
                fov: None,
                extra: Vec::new(),
                expect: vec![
                    Value::String("seam between pieces shows no floating or clipped blocks".into()),
                    Value::String("doorway opening is clear — passage traversable".into()),
                ],
                stamped: false,
                aim: None,
                fallback: None,
                world: at_load,
            });
        }
    }

    // --- NPCs --------------------------------------------------------------
    for npc in &plan.npcs {
        let area = plan.npc_area(&npc.npc_id).unwrap_or("").to_string();
        let decl = c
            .npcs
            .content
            .npcs
            .iter()
            .find(|n| n.id.as_str() == npc.npc_id);
        let anchor = decl.map(|n| n.anchor.as_str()).unwrap_or("");
        let offset = decl.map(|n| n.offset).unwrap_or([0, 0, 0]);
        let name = c
            .npcs
            .content
            .npcs
            .iter()
            .find(|n| n.id.as_str() == npc.npc_id)
            .map(|n| delvewright_dsl::l10n::plain(&n.name))
            .unwrap_or(std::borrow::Cow::Borrowed("NPC"));
        let Some(ResolvedAnchor::Point { pos, facing }) =
            plan.anchors.get(&(area.clone(), anchor.to_string()))
        else {
            continue;
        };
        let f = facing_vec(facing.as_deref());
        let base = centre(delvewright_dsl::offset_cell(*pos, offset));
        // The player approaches from the direction the NPC faces (NPCs are summoned
        // facing the player), so the camera stands there and looks back at the NPC.
        let eye = [base[0] + f[0] * 4.0, base[1] + 1.6, base[2] + f[2] * 4.0];
        let look = [base[0], base[1] + 1.0, base[2]];
        out.push(Shot {
            id: format!("npc/{}", short(&npc.npc_id)),
            kind: "npc",
            area,
            eye,
            look_at: look,
            fov: None,
            extra: vec![("npc", json!(npc.npc_id))],
            expect: vec![
                Value::String(format!("NPC named \"{name}\" faces the camera")),
                Value::String(
                    "NPC name tag renders as readable text — not literal JSON/SNBT".into(),
                ),
                Value::String(
                    "NPC stands on the floor — not floating, sunk, or clipping a wall".into(),
                ),
            ],
            stamped: false,
            aim: None,
            fallback: None,
            world: at_load,
        });
    }

    // --- interact anchors --------------------------------------------------
    for (obj_id, anchor, area, hint) in interact_anchors(c) {
        let Some(pos) = plan.point(&area, &anchor) else {
            continue;
        };
        let base = centre(pos);
        let eye = [base[0] + 2.5, base[1] + 3.0, base[2] + 2.5];
        let look = [base[0], base[1] + 1.0, base[2]];
        // spec-0112 §3 item 3: the frame stands where the player meets the
        // thing — the arrival at the objective's own critical-path step, whose
        // configuration holds every placement its quest's activation made.
        let step = plan.objective_steps.get(&obj_id).copied();
        let world = step.map_or(at_load, |s| s.min(frames.arrivals.len() - 1));
        let mut expect = find_objective(c, &obj_id)
            .map(|o| interact_expect(o, step.is_some()))
            .unwrap_or_default();
        if let Some(h) = hint {
            expect.push(Value::String(format!(
                "matches objective hint: {}",
                delvewright_dsl::l10n::plain(&h)
            )));
        }
        out.push(Shot {
            id: format!("interact/{}", short(&obj_id)),
            kind: "interact",
            area,
            eye,
            look_at: look,
            fov: None,
            extra: vec![("objective", json!(obj_id))],
            expect,
            stamped: false,
            aim: None,
            fallback: None,
            world,
        });
    }

    // --- gates (both sides) -----------------------------------------------
    for ((area, anchor), resolved) in &*plan.anchors {
        let ResolvedAnchor::Gate { from, to, block } = resolved else {
            continue;
        };
        let ctr = region_centre(*from, *to);
        // A gate one cell thick on two axes (a single doorway) is passed along
        // the one whose two sides are open in the base world, where the gate
        // itself stands open; the first thin axis otherwise.
        let open_beside = |a: usize| {
            [1.0f64, -1.0].iter().all(|s| {
                let mut c = [ctr[0], ctr[1] - 0.5, ctr[2]];
                c[a] += s * 2.0;
                out.base.is_clear([
                    c[0].floor() as i32,
                    c[1].floor() as i32,
                    c[2].floor() as i32,
                ])
            })
        };
        let thin: Vec<usize> = (0..3).filter(|&a| from[a] == to[a]).collect();
        let axis = thin
            .iter()
            .copied()
            .find(|&a| a != 1 && open_beside(a))
            .or_else(|| thin.first().copied())
            .unwrap_or(2);
        for (side, sign) in [("a", 1.0f64), ("b", -1.0f64)] {
            let mut off = [0.0, 0.0, 0.0];
            off[axis] = sign * 4.0;
            let eye = [ctr[0] + off[0], ctr[1] + 1.0, ctr[2] + off[2]];
            out.push(Shot {
                id: format!("gate/{}/{}/{side}", short(area), short(anchor)),
                kind: "gate",
                area: area.clone(),
                eye,
                look_at: ctr,
                fov: None,
                extra: Vec::new(),
                expect: vec![
                    Value::String(format!(
                        "gate of {block} spans the opening — no gaps when closed"
                    )),
                    Value::String(
                        "gate approach clear from this side — passage blocked until opened".into(),
                    ),
                ],
                stamped: false,
                aim: None,
                fallback: None,
                world: at_load,
            });
        }
    }

    // --- player-POV shots (first-person, along the walked critical path) ---
    // Appended after the overhead/orbit kinds so the deterministic prefix (spawn
    // first, …) that existing consumers assert stays stable.
    for (si, shot) in pov.iter().enumerate() {
        let mut expect: Vec<Value> = vec![Value::String(shot.expect_line.clone())];
        expect.extend(shot.extra_expect.iter().cloned().map(Value::String));
        out.push(Shot {
            id: shot.id.clone(),
            kind: "pov",
            area: shot.area.clone(),
            eye: shot.eye,
            look_at: shot.look_at,
            fov: Some(POV_FOV_DEG),
            extra: {
                let mut e = vec![
                    ("leg", json!(shot.leg)),
                    ("waypoint", json!(shot.wp)),
                    ("objective", json!(shot.objective)),
                    ("standing_cell", json!(shot.standing_cell)),
                ];
                if let Some(a) = pov_after.get(si) {
                    e.push(("after", a.clone()));
                }
                e
            },
            expect,
            stamped: true,
            aim: None,
            fallback: None,
            world: pov_stand(frames, shot),
        });
    }

    // --- cutscene shots (spec-0112 §7.2): every cutscene a critical step
    // fires, a frame at each shot's first tick and, for a moving shot, its last.
    for cs in cutscenes {
        let arrival = (cs.step + 1).min(frames.arrivals.len() - 1);
        let step_id = plan
            .critical_path
            .get(cs.step)
            .and_then(crate::compiler::view::beat::step_id)
            .map(str::to_string);
        let step_key = step_id
            .clone()
            .unwrap_or_else(|| format!("step-{}", cs.step + 1))
            .replace('/', "-");
        let wi = frames.per_arrival[arrival];
        let cells = *moved
            .entry(wi)
            .or_insert_with(|| frames.worlds[wi].config.moved_from(&load));
        let last = cs.keyframes.len().saturating_sub(1);
        for (k, f) in cs.keyframes.iter().enumerate() {
            let (y, p) = (f.yaw.to_radians(), f.pitch.to_radians());
            let fwd = [-y.sin() * p.cos(), -p.sin(), y.cos() * p.cos()];
            let look = [
                f.pos[0] + fwd[0] * 8.0,
                f.pos[1] + fwd[1] * 8.0,
                f.pos[2] + fwd[2] * 8.0,
            ];
            let end = if k == 0 && last == 0 {
                "the whole of a still shot"
            } else if k == 0 {
                "where the shot starts"
            } else {
                "where the shot ends"
            };
            out.push(Shot {
                id: format!("cutscene/{step_key}/{}/shot{}/t{}", cs.n, cs.shot, f.tick),
                kind: "cutscene",
                area: String::new(),
                eye: f.pos,
                look_at: look,
                fov: Some(POV_FOV_DEG),
                extra: vec![
                    ("step", json!(step_id)),
                    ("cutscene", json!(cs.n)),
                    ("shot", json!(cs.shot)),
                    ("tick", json!(f.tick)),
                    ("seconds", json!(round3(cs.seconds))),
                    ("after", json!({ "step": step_id, "cells_moved": cells })),
                ],
                expect: vec![Value::String(format!(
                    "cutscene {} of `{}`, shot {} at tick {}: {end}, as the party watches it",
                    cs.n,
                    step_id.as_deref().unwrap_or("its step"),
                    cs.shot,
                    f.tick
                ))],
                stamped: false,
                world: arrival,
                aim: Some((f.yaw, f.pitch)),
                fallback: None,
            });
        }
    }

    // --- threshold shots (spec-0123 §3.4): the body's own view of a place
    // from its doors and its open sides, read blind for the trade.
    let thresholds = threshold_shots(plan, prefabs, frames);
    for shot in thresholds.shots {
        out.push(shot);
    }
    crate::note!("{}", thresholds.count.line());

    let (proven_in, refused_eyes) = out.prove_eyes(picture);
    let mut warnings: Vec<Diagnostic> = refused_eyes
        .into_iter()
        .map(|f| Diagnostic::new(f.code, "build", "render-plan", f.message))
        .collect();
    if out.eyes.is_empty() {
        warnings.push(Diagnostic::new(
            crate::compiler::nav::DW_CAMERA_EYE_OCCLUDED,
            "world",
            "/shots",
            "the visual tier's clear-eye proof examined ZERO cameras: this campaign's render plan \
             holds no shots at all, so nothing in it is proven and nothing in it can be reviewed. \
             A zero binding is a finding, not a pass.",
        ));
    }

    let (amin, amax) = layout_aabb(plan);
    let mut root = json!({
        "version": c.world.dsl_version,
        "campaign_id": plan.namespace,
        "layout_aabb": { "min": amin, "max": amax },
        "camera_convention": "minecraft degrees: yaw=atan2(-dx,dz) (0=south +Z, 90=west -X); pitch=atan2(-dy,horiz) (+down); fov vertical",
        "camera_eye_proof": {
            "cameras": out.eyes.len(),
            "pulled_in": out.pulled_in,
            "worlds": proven_in,
        },
        "sky": sky_fact(c),
        "threshold_shots": thresholds.count.to_json(),
        "shots": out.shots,
    });
    if let Some(h) = horizon_fact(c, plan) {
        root.as_object_mut()
            .expect("render plan root is a JSON object")
            .insert("horizon".to_string(), h);
    }
    // **Every showcase camera photographs the scene** (spec-0069): the cameras of
    // `design/cameras.json` are not plan shots — `delvec cameras` emits their
    // scenes from the record — but they owe the same clear eye, asked of the same
    // world, plus a frame that holds what the scene loads. Proven against the
    // document just built, read back through the reader the scenes are cut from,
    // so the box asked about is the box the chunk list is.
    if let Some(record) = &plan.design_files.cameras {
        use crate::compiler::view::camera::{ShowcaseRefusal, prove_showcase};
        let bytes = serde_json::to_vec(&root).expect("render plan serializes");
        let parsed = crate::compiler::view::scene::parse_plan(&bytes).map_err(|d| Failure {
            code: crate::compiler::view::camera::DW_RECORD_AT_BUILD,
            message: d.message,
        })?;
        match prove_showcase(record, &parsed, |cell| !world.is_clear(cell)) {
            Ok(showcase) => root["camera_eye_proof"]["showcase"] = json!(showcase),
            Err(ShowcaseRefusal::Record(d)) => {
                return Err(Failure {
                    code: crate::compiler::view::camera::record_code_at_build(&d),
                    message: d.message,
                });
            }
            // `DW0724` reports under `shots-read` (spec-0151 §7): a finding,
            // and the plan goes on without the showcase's proof.
            Err(ShowcaseRefusal::Camera(message)) => warnings.push(Diagnostic::new(
                crate::compiler::nav::DW_CAMERA_EYE_OCCLUDED,
                "build",
                "design/cameras.json",
                message,
            )),
        }
        // spec-0089: every camera's `after` stands somewhere — the record's own
        // rules, asked of the build's configurations by the reader `delvec
        // cameras` asks them through.
        let sheet = crate::compiler::view::camera::parse_sheet(record).map_err(|d| Failure {
            code: crate::compiler::view::camera::record_code_at_build(&d),
            message: d.message,
        })?;
        crate::compiler::view::beat::check_record(plan, world, picture, &sheet.cameras).map_err(
            |message| Failure {
                code: crate::compiler::view::camera::DW_RECORD_AT_BUILD,
                message,
            },
        )?;
    }
    Ok((root, warnings))
}

/// **What the threshold shots bind** (spec-0123 §3.4): `T` shots over `P`
/// places, `D` of them from a door and `O` from an open side.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ThresholdCount {
    /// Shots drawn.
    pub shots: usize,
    /// Places the plan allocates a box to.
    pub places: usize,
    /// Shots standing on a portal's sill.
    pub doors: usize,
    /// Shots standing outside an open side.
    pub open_sides: usize,
    /// Shots aimed at a plot's part from one of its crossings (spec-0125
    /// §6.2).
    pub parts: usize,
}

impl ThresholdCount {
    /// `threshold shots: T over P place(s), D door(s), O open side(s), Q
    /// part(s)`.
    #[must_use]
    pub fn line(&self) -> String {
        format!(
            "threshold shots: {} over {} place(s), {} door(s), {} open side(s), {} part(s)",
            self.shots, self.places, self.doors, self.open_sides, self.parts
        )
    }

    fn to_json(self) -> Value {
        json!({
            "shots": self.shots,
            "places": self.places,
            "doors": self.doors,
            "open_sides": self.open_sides,
            "parts": self.parts,
        })
    }
}

/// One cell further from `centre` than `eye`, along `axis`.
fn out_of(eye: [f64; 3], centre: [f64; 3], axis: usize) -> [f64; 3] {
    let mut e = eye;
    e[axis] += if eye[axis] < centre[axis] { -1.0 } else { 1.0 };
    e
}

struct Thresholds {
    shots: Vec<Shot>,
    count: ThresholdCount,
}

/// **The threshold shots** (spec-0123 §3.4): for every box, one shot per
/// portal seam on a vertical face — the eye at the opening's middle column on
/// its sill at eye height, looking along the face's inward normal at the play
/// space's centre at eye height — and one per open side, the eye in the
/// outside approach cell at the side's middle (a contact's neighbour's cell
/// where a contact covers the side). Each stands in the
/// configuration of the critical path's first arrival at a beat of the place,
/// else at load.
fn threshold_shots(plan: &Plan, prefabs: &PrefabRegistry, frames: &FrameWorlds) -> Thresholds {
    let mut out = Thresholds {
        shots: Vec::new(),
        count: ThresholdCount::default(),
    };
    let Some(blockout) = plan.blockout.as_ref() else {
        return out;
    };
    out.count.places = blockout.boxes.len();
    let part_aims = crate::compiler::plot::part_aims(plan, prefabs);
    let graph = plan.campaign.layout_graph.as_ref().map(|g| &g.content);
    let last = frames.arrivals.len().saturating_sub(1);
    let first_arrival = |node: &str| -> usize {
        graph
            .map(|g| {
                g.beats
                    .iter()
                    .filter(|b| b.node.0 == node)
                    .filter_map(|b| plan.objective_steps.get(b.objective.as_str()).copied())
                    .min()
                    .map_or(0, |s| s.min(last))
            })
            .unwrap_or(0)
    };
    let intent = |node: &str| -> String {
        graph
            .and_then(|g| g.nodes.iter().find(|n| n.id.0 == node))
            .map_or_else(|| short(node), |n| n.intent.clone())
    };
    let f = |v: i64| v as f64;
    for b in &blockout.boxes {
        let node = b.node.0.as_str();
        let world = first_arrival(node);
        let eye_y = f(b.floor) + EYE_HEIGHT;
        let centre = [
            (f(b.foot[0]) + f(b.foot[1])) / 2.0 + 0.5,
            eye_y,
            (f(b.foot[2]) + f(b.foot[3])) / 2.0 + 0.5,
        ];
        let expect = |from: String| {
            vec![
                Value::String(format!("the place reads as its intent: {}", intent(node))),
                Value::String(format!(
                    "read blind from {from}: name the trade, judge the front, name the thing"
                )),
            ]
        };
        for (si, s) in blockout.seams.iter().enumerate() {
            if s.crossing != delvewright_dsl::siteplan::Crossing::Portal
                || s.normal_axis == 1
                || (s.a != b.node && s.b != b.node)
            {
                continue;
            }
            let (lo, hi) = s.opening;
            let across = 2 - s.normal_axis;
            let mut eye = [0.0; 3];
            eye[s.normal_axis] = f(s.plane) + 0.5;
            eye[across] = f((lo[across] + hi[across]).div_euclid(2)) + 0.5;
            eye[1] = f(lo[1]) + EYE_HEIGHT;
            out.count.doors += 1;
            out.shots.push(Shot {
                id: format!("threshold/{}/door{si}", short(node)),
                kind: "threshold",
                area: node.to_string(),
                eye,
                look_at: centre,
                fov: Some(POV_FOV_DEG),
                extra: vec![("node", json!(node)), ("edge", json!(s.edge.0))],
                expect: expect(format!("the sill of `{}`", s.edge.0)),
                stamped: false,
                aim: None,
                fallback: Some(out_of(eye, centre, s.normal_axis)),
                world,
            });
        }
        // Every side declared open, a contact over it or none: a front onto a
        // street is crossed through the contact, and its approach cell is the
        // street's — the body's own view of the front all the same. An
        // undeclared side is seamless and has no front to shoot: its approach
        // may be a neighbour's ground at another height.
        for side in b.declared_open_sides() {
            let (lo, hi) = side.cells;
            let (n, a) = (side.normal_axis(), side.along_axis());
            let mut eye = [0.0; 3];
            eye[n] = f(lo[n] + side.outward()) + 0.5;
            eye[a] = f((lo[a] + hi[a]).div_euclid(2)) + 0.5;
            eye[1] = f(side.walk_y) + EYE_HEIGHT;
            out.count.open_sides += 1;
            out.shots.push(Shot {
                id: format!("threshold/{}/{}", short(node), side.face.as_str()),
                kind: "threshold",
                area: node.to_string(),
                eye,
                look_at: centre,
                fov: Some(POV_FOV_DEG),
                extra: vec![("node", json!(node)), ("side", json!(side.face.as_str()))],
                expect: expect(format!("outside its open {} side", side.face.as_str())),
                stamped: false,
                aim: None,
                fallback: Some(out_of(eye, centre, n)),
                world,
            });
        }
        // A plot's parts (spec-0125 §6.2): one frame per part from each of the
        // plot's crossings — a portal's sill or a contact's span, the eye on
        // the plot's side — aimed at the centre of the part's built columns.
        if let Some(aims) = part_aims.get(node) {
            let (slo, shi) = b.space();
            let mut crossings: Vec<(String, [f64; 3], usize)> = Vec::new();
            for s in &blockout.seams {
                if s.normal_axis == 1 || (s.a != b.node && s.b != b.node) {
                    continue;
                }
                let (lo, hi) = s.opening;
                let n = s.normal_axis;
                let across = 2 - n;
                let mut eye = [0.0; 3];
                eye[n] = f(s.plane.clamp(slo[n], shi[n])) + 0.5;
                eye[across] = f((lo[across] + hi[across]).div_euclid(2)) + 0.5;
                eye[1] = f(b.floor) + EYE_HEIGHT;
                crossings.push((s.edge.0.clone(), eye, n));
            }
            if crossings.is_empty() {
                // Entered by no seam: the eye stands at the middle of its
                // entry side — the south edge of its play space.
                crossings.push((
                    "entry side".to_string(),
                    [
                        (f(slo[0]) + f(shi[0])) / 2.0 + 0.5,
                        f(b.floor) + EYE_HEIGHT,
                        f(shi[2]) + 0.5,
                    ],
                    2,
                ));
            }
            for (edge, eye, n) in &crossings {
                for (part, use_, [x, z]) in aims {
                    let look_at = [*x, f(b.floor) + EYE_HEIGHT, *z];
                    out.count.parts += 1;
                    out.shots.push(Shot {
                        id: format!(
                            "threshold/{}/{}/{}",
                            short(node),
                            short(part),
                            edge.rsplit('/').next().unwrap_or(edge).replace(' ', "-")
                        ),
                        kind: "threshold",
                        area: node.to_string(),
                        eye: *eye,
                        look_at,
                        fov: Some(POV_FOV_DEG),
                        extra: vec![
                            ("node", json!(node)),
                            ("part", json!(part)),
                            ("crossing", json!(edge)),
                            ("shows", json!([part, node])),
                        ],
                        expect: vec![
                            Value::String(format!("the part reads as its use: {use_}")),
                            Value::String(format!(
                                "read blind from `{edge}`: name what the part is for, and whether \
                                 it belongs with what else is in frame"
                            )),
                        ],
                        stamped: false,
                        aim: None,
                        fallback: Some(out_of(*eye, look_at, *n)),
                        world,
                    });
                }
            }
        }
    }
    out.count.shots = out.shots.len();
    out
}

/// **The hour this delve is played at**, as the render layer needs it.
///
/// Two fields, and the second is the one that carries the meaning: `time` is the
/// author's spelling — the keyword, or the celestial object (spec-0081) — so a
/// creator reading the plan reads their own document's vocabulary, and `daytime_ticks` is the vanilla `daytime` value
/// that keyword sets — the number the sun's position in the sky is a function
/// of. The renderer derives its sun from the ticks and never from the keyword,
/// so a state vanilla does not name (`dusk` is `12000`, not a keyword) is worth
/// exactly as much as one it does.
///
/// Always present: `world.json`'s `time` is required and has no default, which
/// is the whole reason there is a single hour to state.
///
/// It is the **declared initial** hour, the one the panorama is taken under.
/// A campaign whose story moves the clock with `set-time` reaches other hours
/// at play; each shot states the clock of its own frame
/// ([`crate::compiler::view::review::Clock`]), and `DW0890` holds the approved
/// design's rows equal to the whole reachable set.
fn sky_fact(c: &Campaign) -> Value {
    let t = c.world.content.time;
    json!({
        "time": t,
        "daytime_ticks": t.daytime_ticks(),
        "weather": c.world.content.weather.keyword(),
    })
}

/// The world-generator horizon (spec-0013) as the render layer needs it, or
/// `None` for a `void` base.
///
/// The level generator is a *fact of the campaign*, so the compiler states it
/// (`{"kind": "ocean", "sea_level": 62}`) rather than leaving a reader to infer
/// it from blocks; a valley states the extent of the landform it built, which
/// widens the box a frame loads ([`loaded_extent`]).
///
/// A void horizon emits **no key at all** (not `null`), so every campaign that
/// declares nothing keeps a byte-identical `render-plan.json`.
fn horizon_fact(c: &Campaign, plan: &Plan) -> Option<Value> {
    let r = delvewright_dsl::resolved_horizon(&c.world.content.horizon);
    let extent = plan.surround.as_ref().map(|s| {
        let (p, d) = (s.piece.pos, s.piece.size);
        json!({
            "min": [p[0], p[1], p[2]],
            "max": [p[0] + d[0] - 1, p[1] + d[1] - 1, p[2] + d[2] - 1],
        })
    });
    match r.base {
        HorizonBase::Ocean => Some(json!({
            "kind": "ocean",
            "sea_level": crate::compiler::plan::SEA_LEVEL,
        })),
        // A valley's fact is its rim, because that is what a renderer has to
        // frame: the gap floor is ordinary ground, and the crest is the line
        // the sky starts above.
        HorizonBase::Valley => Some(json!({
            "kind": "valley",
            "gap_floor_y": crate::compiler::horizon::VALLEY_GAP_FLOOR_TOP_Y,
            "rim_height": r.rim_height,
            // The landform's own world AABB. Stated rather than left to be
            // inferred, for the same reason the ocean's sea level is: the
            // render layer cannot see the derivation, and every whole-map frame
            // has to know how big the ground is. A `valley` whose extent were
            // absent would frame the pieces and load the pieces' chunks, which
            // is a delve standing in a void it is surrounded by terrain in.
            "extent": extent,
        })),
        HorizonBase::Void => None,
    }
}

/// The last `/`-segment of an id, sanitized to `[a-z0-9_]`, for stable shot ids.
fn short(id: &str) -> String {
    let local = id.rsplit('/').next().unwrap_or(id);
    local.replace(['-', '.', ':'], "_")
}

/// The `lighting` stamp for a shot in `area_id`, derived **purely from the
/// area's stage-1 declarations** (never from measurement — the measured model
/// already gates via `DW0210`/`DW0211`; the stamp only tells the render layer
/// what the declaration *intends*):
///
/// - `lighting` declared → `{"profile": "lit"}` (the relight pass guarantees
///   `min_light` on every reachable walkable cell, so the assembled scene has
///   real fixtures for a path tracer to see);
/// - only `mitigation` declared → `{"profile": "dark", "mitigation":
///   "night-vision"}` (the area is *meant* to be dark and the players are
///   equipped — a frame of it is drawn at the lightmap without the effect, and
///   its index entry says to judge it in game under night vision);
/// - both declared → lit profile plus the mitigation (fixtures light the scene);
/// - neither → `None`: **no stamp key is emitted**, keeping campaigns without
///   lighting declarations byte-identical.
fn area_lighting_stamp(c: &Campaign, area_id: &str) -> Option<Value> {
    let area = c
        .world
        .content
        .areas
        .iter()
        .find(|a| a.id.as_str() == area_id)?;
    let profile = if area.lighting.is_some() {
        "lit"
    } else if area.mitigation.is_some() {
        "dark"
    } else {
        return None;
    };
    let mut stamp = serde_json::Map::new();
    stamp.insert("profile".to_string(), json!(profile));
    if let Some(m) = area.mitigation {
        // Exhaustive on purpose: a new mitigation variant must decide its
        // stamp spelling here (kept in lockstep with the DSL's kebab-case
        // serde name).
        let name = match m {
            AreaMitigation::NightVision => "night-vision",
        };
        stamp.insert("mitigation".to_string(), json!(name));
    }
    Some(Value::Object(stamp))
}

/// Whether a placed prefab's **measured** lighting profile is `lit`
/// (`Some(true)`), `dim`/`dark` (`Some(false)`), or unknown (`None`).
///
/// A profile of `unmeasured` — what a generated prefab declares until the live
/// probe runs — is unknown, not dark: the reviewer instruction that follows from
/// `Some(false)` is "mitigation expected", and asking a reviewer to look for a
/// mitigation that was never specified is worse than telling them the truth,
/// which is the `None` branch's "verify readability".
fn piece_is_lit(prefabs: &PrefabRegistry, prefab_id: &str) -> Option<bool> {
    prefabs.get(prefab_id).and_then(|m| {
        let profile = m.lighting.as_ref()?.profile;
        profile
            .is_measurement()
            .then_some(matches!(profile, LightingProfile::Lit))
    })
}

/// **What an `interact` frame is asked to show, from what the objective is**:
/// its `prop`'s block where it has one, the glowing lantern marker where it is
/// marked and has none, and nothing at the anchor otherwise; the hitbox, or the
/// prop a hand presses that stands in its place (spec-0093 §6.5). `on_path`
/// is whether a critical-path step does the objective: when none does, the
/// frame stands at load, before its quest has placed anything, and says so.
fn interact_expect(o: &Objective, on_path: bool) -> Vec<Value> {
    let mut out = Vec::new();
    if !on_path {
        out.push(Value::String(
            "no critical-path step does this objective: the frame stands at load, before its \
             quest places anything"
                .into(),
        ));
    }
    // spec-0117: the block stands from load, in every frame, whatever the step.
    let _ = on_path;
    if let Some(p) = o.prop() {
        out.push(Value::String(format!(
            "`{}` stands at the interact anchor — the thing the objective is done to",
            p.block
        )));
        out.push(Value::String(
            match delvewright_dsl::press_form(&p.block, false) {
                Some(delvewright_dsl::PressForm::Own) => format!(
                    "pressing the `{}` completes the objective — the block reports its own press",
                    p.block
                ),
                _ => format!(
                    "the `{}` is pressed through a click box fitted to it, so it does not act \
                     before its step",
                    p.block
                ),
            },
        ));
    }
    out
}

/// `(objective_id, anchor, area, hint)` for every `interact` objective, in
/// declared order.
fn interact_anchors(c: &Campaign) -> Vec<(String, String, String, Option<String>)> {
    let quest_area: std::collections::BTreeMap<&str, &str> = c
        .quest_plan
        .content
        .quests
        .iter()
        .map(|q| (q.id.as_str(), q.area.as_str()))
        .collect();
    let mut out = Vec::new();
    for q in &c.quests.content.quests {
        let area = quest_area.get(q.id.as_str()).copied().unwrap_or("");
        for o in &q.objectives {
            if let Objective::Interact {
                id, anchor, hint, ..
            } = o
            {
                out.push((
                    id.as_str().to_string(),
                    anchor.as_str().to_string(),
                    area.to_string(),
                    hint.clone(),
                ));
            }
        }
    }
    out
}

/// Union world AABB across every placed area: the plan's `layout_aabb`.
/// **The box a frame of this build loads, and the world writer fills whole**
/// (spec-0112 §5.3): the layout, and on a `valley` the landform the horizon
/// built around it — the plan's `layout_aabb` widened by its `horizon.extent`,
/// as [`crate::compiler::view::scene::loaded_extent`] reads them back.
pub fn loaded_extent(plan: &Plan) -> ([i32; 3], [i32; 3]) {
    let (mut min, mut max) = layout_aabb(plan);
    let base = delvewright_dsl::resolved_horizon(&plan.campaign.world.content.horizon).base;
    if base == HorizonBase::Valley
        && let Some(s) = plan.surround.as_ref()
    {
        let (p, d) = (s.piece.pos, s.piece.size);
        for a in 0..3 {
            min[a] = min[a].min(p[a]);
            max[a] = max[a].max(p[a] + d[a] - 1);
        }
    }
    // A site plan's fill is ground the whole lays over its entire region,
    // around the places as a valley's landform is: a frame that left it out
    // would show the delve on a slab cut from its own island.
    if let Some(sp) = plan.campaign.site_plan.as_ref() {
        let (rlo, rhi) = (sp.content.region.min, sp.content.region.max());
        for a in 0..3 {
            min[a] = min[a].min(i32::try_from(rlo[a]).unwrap_or(min[a]));
            max[a] = max[a].max(i32::try_from(rhi[a]).unwrap_or(max[a]));
        }
    }
    (min, max)
}

fn layout_aabb(plan: &Plan) -> ([i32; 3], [i32; 3]) {
    let mut min = [i32::MAX; 3];
    let mut max = [i32::MIN; 3];
    for area in &plan.areas {
        let (amin, amax) = area.bounds();
        for a in 0..3 {
            min[a] = min[a].min(amin[a]);
            max[a] = max[a].max(amax[a]);
        }
    }
    if min[0] == i32::MAX {
        // No pieces (should not happen for a valid campaign); degrade to origin.
        return ([0, 0, 0], [0, 0, 0]);
    }
    (min, max)
}

#[cfg(test)]
mod lighting_tests {
    use super::*;

    /// Every call gets its own directory, and the discriminator is a counter
    /// rather than anything derived from `lighting`.
    ///
    /// It used to be `lighting.len()`, which is not a discriminator at all when
    /// two callers pass the same string: `an_unmeasured_piece_is_unknown_not_dark`
    /// and `an_unknown_prefab_has_no_verdict` both pass a byte-identical
    /// `{ "profile": "unmeasured" }`, so under one process id they named ONE
    /// directory — and each begins by deleting it. Cargo runs a crate's tests on
    /// parallel threads, so the two collided by construction: whichever reached
    /// `remove_dir_all` second deleted the other's fixture out from under it,
    /// and the loser failed to load a prefab it had just written. That surfaced
    /// as a rare `--workspace` red (one in ~30) and read as flakiness, which is
    /// exactly the shape CLAUDE.md forbids re-running instead of root-causing.
    fn registry_with(lighting: &str) -> (std::path::PathBuf, PrefabRegistry) {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "dw-piece-is-lit-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("p.json"),
            format!(
                r#"{{ "prefab_id": "prefab/p",
                      "structure": {{ "file": "p.nbt", "id": "p", "size": [3,3,3],
                                      "data_version": 4671 }},
                      "anchors": {{}}, "lighting": {lighting} }}"#
            ),
        )
        .unwrap();
        let registry = PrefabRegistry::load_dir(&dir).unwrap();
        assert!(registry.load_diagnostics().is_empty(), "{lighting}");
        (dir, registry)
    }

    /// The interior shot's reviewer instruction is chosen by this verdict, so
    /// the three states must stay three: lit, measured-not-lit ("mitigation
    /// expected"), and unknown ("verify readability"). A never-probed piece
    /// belongs in the third, never the second — it was not *declared* dark, it
    /// was not declared at all.
    #[test]
    fn an_unmeasured_piece_is_unknown_not_dark() {
        for (lighting, expected) in [
            (
                r#"{ "profile": "lit", "measured_min_light": 9, "measured": "2026-07-30" }"#,
                Some(true),
            ),
            (
                r#"{ "profile": "dark", "measured_min_light": 1, "measured": "2026-07-30" }"#,
                Some(false),
            ),
            (r#"{ "profile": "unmeasured" }"#, None),
        ] {
            let (dir, registry) = registry_with(lighting);
            assert_eq!(piece_is_lit(&registry, "prefab/p"), expected, "{lighting}");
            std::fs::remove_dir_all(&dir).unwrap();
        }
    }

    /// The fixture helper's own invariant, and the reason the discriminator is a
    /// counter: two callers passing the SAME lighting string must still get two
    /// directories. Under the old `lighting.len()` naming this assertion fails
    /// outright — the two paths are equal — which is the deterministic form of
    /// the race that made `an_unmeasured_piece_is_unknown_not_dark` and
    /// `an_unknown_prefab_has_no_verdict` delete each other's fixture.
    #[test]
    fn two_registries_never_share_a_directory() {
        let same = r#"{ "profile": "unmeasured" }"#;
        let (a, _ra) = registry_with(same);
        let (b, _rb) = registry_with(same);
        assert_ne!(
            a, b,
            "two fixtures built from an identical lighting string shared one directory"
        );
        assert!(a.join("p.json").is_file() && b.join("p.json").is_file());
        std::fs::remove_dir_all(&a).unwrap();
        std::fs::remove_dir_all(&b).unwrap();
    }

    /// An unknown prefab stays unknown — the verdict never invents a piece.
    #[test]
    fn an_unknown_prefab_has_no_verdict() {
        let (dir, registry) = registry_with(r#"{ "profile": "unmeasured" }"#);
        assert_eq!(piece_is_lit(&registry, "prefab/nope"), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

#[cfg(test)]
mod pov_tests {
    use super::*;

    #[test]
    fn compass_is_dominant_horizontal_axis() {
        // Minecraft: −Z is north, +Z south, +X east, −X west.
        assert_eq!(compass_toward([0.0, 0.0, 0.0], [5.0, 0.0, 1.0]), "east");
        assert_eq!(compass_toward([0.0, 0.0, 0.0], [-5.0, 0.0, 1.0]), "west");
        assert_eq!(compass_toward([0.0, 0.0, 0.0], [1.0, 0.0, 5.0]), "south");
        assert_eq!(compass_toward([0.0, 0.0, 0.0], [1.0, 0.0, -5.0]), "north");
        // Ignores the vertical component (a staircase still reads by its heading).
        assert_eq!(compass_toward([0.0, 5.0, 0.0], [0.0, 0.0, -3.0]), "north");
    }

    #[test]
    fn first_clause_stops_at_the_first_sentence() {
        assert_eq!(
            first_clause("He is on the sand beside you, and he will not let go. More."),
            "He is on the sand beside you, and he will not let go"
        );
        assert_eq!(first_clause("no punctuation here"), "no punctuation here");
    }

    /// The horizontal sign test the withdrawn convention argument never needed:
    /// `look_at` is a world point, so `dot((look_at − eye)ₕ, (anchor − eye)ₕ)`
    /// settles whether the frame contains the objective, with no yaw mapping
    /// anywhere in it.
    fn objective_is_ahead(eye: [f64; 3], look_at: [f64; 3], anchor: [f64; 3]) -> bool {
        let (ax, az) = (look_at[0] - eye[0], look_at[2] - eye[2]);
        let (bx, bz) = (anchor[0] - eye[0], anchor[2] - eye[2]);
        ax * bx + az * bz > 0.0
    }

    /// **The defect this derivation exists to close.** A route that walks past
    /// the anchor and turns — the exact `pov/leg0/wp1` of the first full drill:
    /// eye `[18.5, 65.62, 17.5]`, approach heading −X, the counter's body one
    /// block along +X. The aim used to extend the heading four blocks and frame
    /// a wall while its `expect` line said the objective was there.
    #[test]
    fn an_arrival_frame_faces_the_objective_and_not_the_approach() {
        let wps = [[22, 64, 17], [18, 64, 17]];
        let eye = [18.5, 65.62, 17.5];
        let anchor = [19.5, 65.0, 17.5];
        let (look_at, arrival) = arrival_aim(&wps, eye, anchor);
        assert_eq!(arrival, Arrival::AtObjectiveAhead);
        assert!(
            objective_is_ahead(eye, look_at, anchor),
            "aimed away from the objective: {look_at:?}"
        );
        // The walked heading is −X and the objective is +X, so this is the case
        // the old rule got backwards rather than one it happened to agree on.
        assert!(look_at[0] > eye[0], "{look_at:?}");
        // The frame keeps its depth: it looks PAST the near anchor, not at it.
        assert!((look_at[0] - eye[0]).abs() > 1.0, "{look_at:?}");
        assert_eq!(look_at[1], anchor[1], "aimed at the anchor's own height");
    }

    /// The aim follows the objective when the objective moves — including
    /// through the far branch, where the anchor is framed directly.
    #[test]
    fn moving_the_objective_moves_the_aim() {
        let wps = [[22, 64, 17], [18, 64, 17]];
        let eye = [18.5, 65.62, 17.5];
        for anchor in [
            [19.5, 65.0, 17.5], // +X, one block: near branch
            [17.5, 65.0, 17.5], // −X, one block: near branch, other way
            [18.5, 65.0, 23.5], // +Z, six blocks: far branch
            [18.5, 65.0, 11.5], // −Z, six blocks: far branch
        ] {
            let (look_at, arrival) = arrival_aim(&wps, eye, anchor);
            assert_eq!(arrival, Arrival::AtObjectiveAhead, "{anchor:?}");
            assert!(
                objective_is_ahead(eye, look_at, anchor),
                "anchor {anchor:?} is not ahead of {look_at:?}"
            );
        }
    }

    /// The one case with no answer, and the case the old rule was written for:
    /// the standing waypoint snapped onto the anchor's own column. Nothing can
    /// be aimed at it, so the sentence stops claiming otherwise.
    #[test]
    fn an_objective_underfoot_is_not_claimed_to_be_in_frame() {
        // Last segment runs +X (east), and the anchor is in the eye's own cell.
        let wps = [[0, 65, 0], [3, 65, 0], [5, 65, 0]];
        let eye = [5.5, 66.62, 0.5];
        let anchor = [5.5, 66.0, 0.5];
        let (look_at, arrival) = arrival_aim(&wps, eye, anchor);
        assert_eq!(arrival, Arrival::AtObjectiveUnderfoot);
        assert!((look_at[0] - (eye[0] + 4.0)).abs() < 1e-9, "{look_at:?}");
        assert!((look_at[2] - eye[2]).abs() < 1e-9, "{look_at:?}");

        let ctx = LegContext {
            area_id: "area/keep".into(),
            area_name: "the keep".into(),
            target: "the well".into(),
            hint: None,
        };
        let line = compose_pov_expect(&ctx, "east", arrival);
        assert!(
            !line.contains("ahead in frame"),
            "the frame does not contain it: {line}"
        );
        assert!(line.contains("under the frame"), "{line}");
        // And the ordinary arrival still claims it, so this is not a blanket
        // retreat from the claim.
        let ahead = compose_pov_expect(&ctx, "east", Arrival::AtObjectiveAhead);
        assert!(
            ahead.contains("the objective should be ahead in frame"),
            "{ahead}"
        );
    }

    /// A single-waypoint leg has no walked segment; the underfoot fallback still
    /// faces a definite way rather than emitting a zero-length aim.
    #[test]
    fn a_single_waypoint_arrival_still_faces_somewhere() {
        let one = [[5, 65, 0]];
        let eye = [5.5, 66.62, 0.5];
        let (look_at, arrival) = arrival_aim(&one, eye, [5.5, 66.0, 0.5]);
        assert_eq!(arrival, Arrival::AtObjectiveUnderfoot);
        assert_ne!([look_at[0], look_at[2]], [eye[0], eye[2]]);
    }

    #[test]
    fn eye_cell_floors_the_eye_position() {
        let s = PovShot {
            id: "pov/leg0/wp0".into(),
            area: "area/keep".into(),
            leg: 0,
            wp: 0,
            step: 1,
            from_step: 0,
            objective: None,
            standing_cell: [5, 65, 4],
            eye: [5.5, 66.62, 4.5],
            look_at: [5.5, 66.62, 8.5],
            expect_line: "x".into(),
            extra_expect: vec![],
            arriving: Arrival::Walking,
        };
        // Eye at y=66.62 sits in block Y=66 — the head cell above the standing cell,
        // which standability already proves clear (so DW0724 cannot fire here).
        assert_eq!(s.eye_cell(), [5, 66, 4]);
    }
}
