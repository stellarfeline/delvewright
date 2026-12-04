//! Validation metadata: the compiler-proven critical-path waypoint polyline
//! (`<out>/validation/critical-path-waypoints.json`).
//!
//! DW0311 ([`crate::compiler::nav::check_critical_path`]) already proves an A* route connects
//! every walked critical-path leg over the assembled geometry. This module exports
//! those proven routes, thinned to sparse waypoints, so the runtime harness can
//! drive the bot leg-by-leg — feeding successive nearby pathfinder goals instead of
//! one distant goal that explodes mineflayer's A* search budget on a large open
//! winding cave (the "No path to the goal!" strand on geometry that is provably
//! connected).
//!
//! This is VALIDATION metadata, not shipped gameplay content: it lives under
//! `validation/` (excluded from the delve image by `Dockerfile.delve`, like
//! `packtest-datapack/`) and the datapack never references it.
//!
//! Determinism (ADR-0006): the thinning is a pure function of the (deterministic)
//! A* cell route, so same DSL + seed → byte-identical waypoints.

use serde_json::{Value, json};

use crate::compiler::nav::LegRoute;
use crate::compiler::plan::{Plan, TimedGatePlan};

/// The player's standing occupancy in blocks: the feet cell and the cell above it.
/// A `timed-gate` fill that intersects either one intersects the player's body.
const PLAYER_OCCUPANCY: i32 = 2;

/// Build the waypoints validation artifact for the campaign's proven walked legs.
/// Keys/coordinates mirror `critical-path.json` so the harness can match a leg by
/// its destination anchor.
///
/// `listening` is the world's sculk sensors and shriekers and `sneak` the
/// crouch of each leg, one per leg of `routes` (a leg walked to a crouched
/// step, or a play's leg between a `sneak` held and its release, spec-0150 §3;
/// [`crate::compiler::nav::exported_legs`]): a leg that sets
/// a sensor off carries `vibrations` (spec-0100 §4.6).
/// How much farther than its `range` from an approach trigger's point the
/// bot's body may stand off a proven route cell and still spring it: the body
/// keeps within a block of the route, and the cell's centre is half a block
/// from its corner. Authored over the harness's leg-following tolerance.
const SPRING_MARGIN: f64 = 2.0;

/// **The step whose walk first springs each `approach` trigger**, dated by a
/// path's routes: the first leg (by the step it walks to) with a route cell
/// within the trigger's range of its point, widened by [`SPRING_MARGIN`]. An
/// approach no route comes near is absent.
fn sprung_steps(plan: &Plan, routes: &[LegRoute]) -> std::collections::BTreeMap<String, usize> {
    let mut sprung: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for t in plan.campaign.quests.content.all_triggers() {
        let delvewright_dsl::TriggerOn::Approach { range } = t.on else {
            continue;
        };
        let Some(p) = t.at_anchor().and_then(|a| plan.point_any(a)) else {
            continue;
        };
        let reach = f64::from(range) + SPRING_MARGIN;
        let first = routes
            .iter()
            .filter(|leg| {
                leg.cells.iter().any(|c| {
                    let d = [
                        f64::from(c[0]) + 0.5 - f64::from(p[0]),
                        f64::from(c[1]) - f64::from(p[1]),
                        f64::from(c[2]) + 0.5 - f64::from(p[2]),
                    ];
                    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() <= reach
                })
            })
            .map(|leg| leg.to_step)
            .min();
        if let Some(s) = first {
            sprung.insert(t.id.as_str().to_string(), s);
        }
    }
    sprung
}

/// **The free bodies loose on each step of a path** ([`plan::free_bodies_by_step`]),
/// an `approach` trigger the path does not perform dated by its routes
/// ([`sprung_steps`]). An approach no route comes near, and every other
/// trigger the path does not perform, may fire from the path's first step.
pub(crate) fn free_bodies(
    plan: &Plan,
    steps: &[crate::compiler::plan::Step],
    firing: &crate::compiler::plan::PathFiring,
    routes: &[LegRoute],
) -> Vec<(crate::compiler::plan::FreeBodyKey, Vec<bool>)> {
    let sprung = sprung_steps(plan, routes);
    crate::compiler::plan::free_bodies_by_step(plan.campaign, steps, firing, &|t| {
        sprung.get(t).copied()
    })
}

/// **`DW1140` over one path** ([`plan::check_despawns_follow_arrivals`]): every
/// `despawn-actor` the path certainly fires can follow an arrival of its actor,
/// an `approach` trigger the path does not perform dated by its routes as
/// [`free_bodies`] dates it.
pub(crate) fn check_despawns(
    plan: &Plan,
    steps: &[crate::compiler::plan::Step],
    firing: &crate::compiler::plan::PathFiring,
    routes: &[LegRoute],
) -> (
    crate::compiler::plan::DespawnBinding,
    Result<(), crate::compiler::failure::Failure>,
) {
    let sprung = sprung_steps(plan, routes);
    crate::compiler::plan::check_despawns_follow_arrivals(plan.campaign, steps, firing, &|t| {
        sprung.get(t).copied()
    })
}

#[allow(clippy::too_many_arguments)]
pub fn waypoints_json(
    plan: &Plan,
    world: &crate::compiler::nav::World,
    steps: &[crate::compiler::plan::Step],
    routes: &[LegRoute],
    listening: &crate::compiler::sculk::Listening,
    free: &[(crate::compiler::plan::FreeBodyKey, Vec<bool>)],
    sneak: &[bool],
    jumps: &[crate::compiler::nav::ProvenJump],
) -> Value {
    debug_assert_eq!(sneak.len(), routes.len(), "one crouch per leg");
    let gates: Vec<([i32; 3], [i32; 3])> = plan
        .timed_gates
        .iter()
        .map(|g| normalized_region(g.gate_region))
        .collect();
    // What the path's presses are aimed at: whether a cell finishes a press
    // step is the click question's answer, in the leg's own world.
    let presses = crate::compiler::click::PressTargets::new(plan, steps);
    let legs: Vec<Value> = routes
        .iter()
        .enumerate()
        .map(|(k, leg)| {
            // Force-keep the gate mouth cells alongside the use-gate cells, so the
            // hop that actually crosses a clocked span is SHORT (see
            // [`gate_mouth_cells`]).
            // A climb's two ends are interaction points like a use-gate: the
            // harness takes hold at `from` and lets go at `to` (spec-0099).
            let mut keep = leg.use_gates.clone();
            for run in &leg.climbs {
                keep.push(run.from);
                keep.push(run.to);
            }
            // spec-0113 §6: the declared jumps the route takes — each pair of
            // consecutive route cells a proven jump joins. Both ends are kept
            // waypoints, so the hop between them is the jump.
            // And the hops it takes (spec-0113 §4.5): a jump no declaration
            // names, driven the same way. One list, in route order, as
            // `(from, to, sprint, run_up)`.
            let taken: Vec<([i32; 3], [i32; 3], bool, u32)> = leg
                .cells
                .windows(2)
                .filter_map(|w| {
                    jumps
                        .iter()
                        .find(|j| j.from == w[0] && j.to == w[1])
                        .map(|j| (j.from, j.to, j.sprint, j.run_up))
                        .or_else(|| {
                            leg.hops
                                .iter()
                                .find(|h| h.0 == w[0] && h.1 == w[1])
                                .map(|h| (h.0, h.1, h.2, h.3))
                        })
                })
                .collect();
            for j in &taken {
                keep.push(j.0);
                keep.push(j.1);
            }
            // spec-0134 §10: every water cell is a kept waypoint, so the leg's
            // water stretch is walked cell by cell as it was proven.
            keep.extend(leg.water.iter().copied());
            // spec-0132 §5.2: on a sneak leg, the moves a crouched body cannot
            // make — both ends kept, so the hop between them is the move.
            let sneaking = sneak.get(k).copied().unwrap_or(false);
            let ups = if sneaking {
                stand_ups(&leg.cells, &leg.climbs, &taken)
            } else {
                Vec::new()
            };
            for u in &ups {
                keep.push(u.from);
                keep.push(u.to);
            }
            let wps: Vec<Value> = leg_waypoints(&leg.cells, &keep, &gates)
                .into_iter()
                .filter(|c| !held_inside(leg, c))
                .map(|c| json!(c))
                .collect();
            let mut leg_json = json!({
                "from": leg.from,
                "to": leg.to,
                "waypoints": wps,
            });
            // Use-gate edges: the closed fence-gate cells this leg walks
            // through with an adventure-legal right-click. Emitted only when present,
            // so gate-free campaigns stay byte-identical. The harness pathfinder's
            // `canOpenDoors` performs the click; this names the
            // cells first-class instead of leaving them workaround folklore.
            if !leg.use_gates.is_empty() {
                leg_json["use_gates"] = json!(leg.use_gates);
            }
            // spec-0134 §10: the cells this leg swims (`medium: water`), in
            // route order. Emitted only when present, so a dry leg is
            // byte-identical; the harness admits liquid on this leg alone.
            if !leg.water.is_empty() {
                leg_json["water"] = json!(leg.water);
            }
            // spec-0099: the climbs the proven route takes, in route order. Each
            // names where the body takes hold (`from`) and lets go (`to`) — both
            // kept waypoints — the lowest and highest cell it holds in, the block,
            // and a ladder's facing (a body climbing it faces the other way).
            // Emitted only when present, so a campaign with no climb stays
            // byte-identical.
            if !leg.climbs.is_empty() {
                leg_json["climbs"] =
                    json!(leg.climbs.iter().map(climb_json).collect::<Vec<Value>>());
            }
            // spec-0132 §5.2: the hops of a sneak leg the body makes standing,
            // in route order. Emitted only when present, so a leg that is not
            // walked sneaking, or makes every move crouched, stays byte-identical.
            if !ups.is_empty() {
                leg_json["stand_ups"] = json!(
                    ups.iter()
                        .map(|u| json!({"from": u.from, "to": u.to, "why": u.why}))
                        .collect::<Vec<Value>>()
                );
            }
            // Emitted only when present, so a campaign with no declared jump
            // stays byte-identical.
            if !taken.is_empty() {
                leg_json["jumps"] = json!(
                    taken
                        .iter()
                        .map(|j| json!({"from": j.0, "to": j.1, "sprint": j.2, "run_up": j.3}))
                        .collect::<Vec<Value>>()
                );
            }
            // spec-0016 §4 timed gates: the gates whose clock can
            // physically interrupt THIS leg, in declared order. See
            // [`leg_crosses_gate`] for the crossing definition.
            let crossed: Vec<&str> = plan
                .timed_gates
                .iter()
                .zip(&gates)
                .filter(|(_, region)| leg_crosses_gate(&leg.cells, **region))
                .map(|(g, _)| g.id.as_str())
                .collect();
            if !crossed.is_empty() {
                leg_json["timed_gates"] = json!(crossed);
            }
            // spec-0100 §4.6: the sculk sensors this leg's proven route sets
            // off and the shriekers that answer each, predicted by the
            // compiler for the bot to assert. Emitted only when present, so a
            // campaign with no sensor stays byte-identical.
            // Only the cells the party must walk carry a prediction: a cell it
            // may stop in, having finished the step the leg starts from or able
            // to finish the one it walks to, is one the walk may never step on.
            let leg_world = leg.proven_world(world);
            let reach = presses.reach(leg_world.as_ref().unwrap_or(world));
            let step_done = |i: usize, c: [i32; 3]| reach.completes_from(steps, i, c);
            let walked = crate::compiler::sculk::must_walk(
                &leg.cells,
                |c| step_done(leg.from_step, c),
                |c| step_done(leg.to_step, c),
            );
            // A sneak leg's crouched cells make no vibration; the cells of the
            // moves it makes standing do, the one answer the bot is handed.
            let crouched: Vec<bool> = if sneaking {
                standing_cells(&leg.cells, &ups)
                    .into_iter()
                    .map(|standing| !standing)
                    .collect()
            } else {
                vec![false; leg.cells.len()]
            };
            // spec-0100 §2.4: a free body loose while this leg is walked that
            // can stand within a sensor's reach takes its click, and a
            // shrieker answers only a player's — that shrieker is withheld.
            let loose = |k: &crate::compiler::plan::FreeBodyKey| {
                free.iter().any(|(key, by_step)| {
                    key == k && by_step.get(leg.to_step).copied().unwrap_or(false)
                })
            };
            let heard = listening.leg_vibrations_beside(&leg.cells, &walked, &crouched, &loose);
            if !heard.is_empty() {
                leg_json["vibrations"] = json!(
                    heard
                        .iter()
                        .map(|v| {
                            let mut e = json!({"sensor": v.sensor, "shriekers": v.shriekers});
                            // Emitted only when present, so a leg no free body
                            // contests is byte-identical.
                            if !v.withheld.is_empty() {
                                e["withheld"] = json!({
                                    "shriekers": v.withheld,
                                    "by": v.contested_by,
                                });
                            }
                            e
                        })
                        .collect::<Vec<Value>>()
                );
            }
            leg_json
        })
        .collect();
    let mut root = json!({
        // Campaign-derived, matching `critical-path.json` (a v0.2 campaign emits a
        // v0.2 artifact, etc.).
        "version": plan.campaign.world.dsl_version,
        "campaign_id": plan.namespace,
        "legs": legs,
    });
    // The gate table the per-leg `timed_gates` ids index into: everything the runtime
    // harness needs to WAIT for a window instead of failing the leg — where the fill
    // lands and how long each half of the clock runs. Omitted entirely when the
    // campaign declares no timed gate, so such campaigns stay byte-identical.
    if !plan.timed_gates.is_empty() {
        root["timed_gates"] = json!(
            plan.timed_gates
                .iter()
                .zip(&gates)
                .map(|(g, region)| timed_gate_json(g, *region))
                .collect::<Vec<Value>>()
        );
    }
    root
}

/// The build's line about the walk's vibrations (spec-0100 §4.6): how many of
/// the world's sensors and shriekers some leg of `doc` predicts, over how many
/// legs, and how many devices a runtime write covers and so are never
/// predicted. A device no leg predicts is stated, never refused: a sensor off
/// the walk is a legitimate declaration.
pub fn vibration_line(doc: &Value, listening: &crate::compiler::sculk::Listening) -> String {
    let mut sensors = std::collections::BTreeSet::new();
    let mut shriekers = std::collections::BTreeSet::new();
    let mut withheld = 0usize;
    let mut legs = 0usize;
    for leg in doc["legs"].as_array().into_iter().flatten() {
        let Some(vs) = leg["vibrations"].as_array() else {
            continue;
        };
        legs += 1;
        for v in vs {
            sensors.insert(v["sensor"].to_string());
            for k in v["shriekers"].as_array().into_iter().flatten() {
                shriekers.insert(k.to_string());
            }
            withheld += v["withheld"]["shriekers"].as_array().map_or(0, Vec::len);
        }
    }
    format!(
        "sculk walk: {} of {} sensor(s) predicted on {legs} leg(s), {} of {} shrieker(s); {} \
         unpredicted sensor(s), {} unpredicted shrieker(s), {} device(s) a runtime write covers; \
         {withheld} shrieker answer(s) withheld on a leg a free body can take its sensor's click \
         on",
        sensors.len(),
        listening.sensors(),
        shriekers.len(),
        listening.shriekers(),
        listening.sensors() - sensors.len().min(listening.sensors()),
        listening.shriekers() - shriekers.len().min(listening.shriekers()),
        listening.rewritten().len(),
    ) + &listening
        .rewritten()
        .iter()
        .map(|(c, w)| format!(" — {c:?} by {w}"))
        .collect::<String>()
}

/// Whether `c` is a cell a climb on `leg` holds in strictly between where the
/// body takes hold and where it lets go (spec-0099). Such a cell is never a
/// stop: a waypoint is a place to stand, and a body halfway up a ladder stands
/// on nothing — the climb is one hop. The one rule both readers of the thinned
/// route take, the waypoint export and the POV planner
/// ([`crate::compiler::render_plan::pov_shots`]), so a camera is never stood
/// where the bot is never sent.
/// One move of a sneak leg a crouched body cannot make, so a player stands up
/// for it: the route cell it starts from, the one it ends in, and which move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StandUp {
    /// The route cell the move starts from.
    pub from: [i32; 3],
    /// The route cell it ends in.
    pub to: [i32; 3],
    /// `climb-down`, `step-down` or `jump`.
    pub why: &'static str,
}

/// **The moves of a leg a crouched body cannot make** (spec-0132 §5.2), in
/// route order: a climb that goes down (a crouching body holds on the
/// climbable and will not walk off the brink it starts from), a step from a
/// route cell to a lower one outside any climb (vanilla backs a crouching body
/// off every edge), and a jump the route takes, declared or a hop (`taken`). The one
/// answer to "which moves of a sneak leg are made standing": the exported leg
/// carries it to the bot as `stand_ups`, and the sculk model hears exactly
/// those moves ([`standing_cells`]).
pub fn stand_ups(
    cells: &[[i32; 3]],
    climbs: &[crate::compiler::nav::ClimbRun],
    taken: &[([i32; 3], [i32; 3], bool, u32)],
) -> Vec<StandUp> {
    let index =
        |c: [i32; 3], from: usize| cells[from..].iter().position(|x| *x == c).map(|i| i + from);
    // (start index, end index, move) per move found.
    let mut found: Vec<(usize, usize, StandUp)> = Vec::new();
    let mut covered = vec![false; cells.len()];
    let mut at = 0usize;
    for run in climbs {
        let (Some(a), Some(b)) = (index(run.from, at), index(run.to, at)) else {
            continue;
        };
        if b <= a {
            continue;
        }
        for c in covered.iter_mut().take(b).skip(a) {
            *c = true;
        }
        at = b;
        if run.to[1] < run.from[1] {
            found.push((
                a,
                b,
                StandUp {
                    from: run.from,
                    to: run.to,
                    why: "climb-down",
                },
            ));
        }
    }
    for j in taken {
        let Some(a) = index(j.0, 0) else { continue };
        if cells.get(a + 1) != Some(&j.1) {
            continue;
        }
        covered[a] = true;
        found.push((
            a,
            a + 1,
            StandUp {
                from: j.0,
                to: j.1,
                why: "jump",
            },
        ));
    }
    for (k, w) in cells.windows(2).enumerate() {
        if !covered[k] && w[1][1] < w[0][1] {
            found.push((
                k,
                k + 1,
                StandUp {
                    from: w[0],
                    to: w[1],
                    why: "step-down",
                },
            ));
        }
    }
    found.sort_by_key(|(a, b, _)| (*a, *b));
    found.into_iter().map(|(_, _, u)| u).collect()
}

/// Per route cell, whether the body is standing in it on a sneak leg: every
/// cell a [`StandUp`] moves the body into, after its start up to its end.
pub fn standing_cells(cells: &[[i32; 3]], ups: &[StandUp]) -> Vec<bool> {
    let mut out = vec![false; cells.len()];
    let mut at = 0usize;
    for u in ups {
        let Some(a) = cells[at..]
            .iter()
            .position(|c| *c == u.from)
            .map(|i| i + at)
        else {
            continue;
        };
        let Some(b) = cells[a..].iter().position(|c| *c == u.to).map(|i| i + a) else {
            continue;
        };
        for s in out.iter_mut().take(b + 1).skip(a + 1) {
            *s = true;
        }
        at = b;
    }
    out
}

pub(crate) fn held_inside(leg: &LegRoute, c: &[i32; 3]) -> bool {
    leg.climbs
        .iter()
        .any(|r| r.cells.contains(c) && *c != r.from && *c != r.to)
}

/// One exported climb (spec-0099): where the body takes hold and lets go, the
/// column it holds in, the block, and a ladder's facing.
fn climb_json(run: &crate::compiler::nav::ClimbRun) -> Value {
    let bottom = run
        .cells
        .iter()
        .min_by_key(|c| c[1])
        .copied()
        .unwrap_or(run.from);
    let top = run
        .cells
        .iter()
        .max_by_key(|c| c[1])
        .copied()
        .unwrap_or(run.to);
    let mut v = json!({
        "from": run.from,
        "to": run.to,
        "bottom": bottom,
        "top": top,
        "block": run.block,
    });
    if let Some(f) = run.facing {
        v["facing"] = json!(f.name());
    }
    v
}

/// One exported `timed-gate` (spec-0016 §4): the region its clock fills/clears in
/// absolute world coordinates, plus the clock itself. `phase` is the ticks after
/// world init before the first open, so a harness can reason about the schedule
/// without re-deriving it from the emitted functions. `crush` (spec-0016 §4
/// addendum) is whether the closing edge kills players caught inside the region —
/// the runtime bot must stage such a crossing at the gate mouth and enter only on
/// an observed fresh window, never blind; withholding the fact would
/// force the harness to guess at a lethal mechanic the compiler emitted.
fn timed_gate_json(g: &TimedGatePlan, (min, max): ([i32; 3], [i32; 3])) -> Value {
    json!({
        "id": g.id,
        "region": { "min": min, "max": max },
        "block": g.gate_block,
        "open_ticks": g.open_ticks,
        "closed_ticks": g.closed_ticks,
        "phase": g.phase,
        "crush": g.crush,
    })
}

/// Normalize a gate region's inclusive corners to `(min, max)` componentwise, so the
/// exported contract is a canonical bounding box regardless of which corner the
/// anchor declared first.
pub(crate) fn normalized_region((a, b): ([i32; 3], [i32; 3])) -> ([i32; 3], [i32; 3]) {
    let mut min = [0; 3];
    let mut max = [0; 3];
    for i in 0..3 {
        min[i] = a[i].min(b[i]);
        max[i] = a[i].max(b[i]);
    }
    (min, max)
}

/// Whether a leg's proven A* route **crosses** a timed gate.
///
/// The definition is exact, not proximity-based: the leg crosses the gate iff, at
/// some cell of the proven route, closing the gate would intersect the PLAYER'S OWN
/// body — the feet cell or the cell above it ([`PLAYER_OCCUPANCY`]) lies inside the
/// gate region. That is precisely the physical event the harness must survive (the
/// fill landing on top of the walk), and it is stated over the full A* cell route
/// rather than the thinned waypoint polyline, so a straight run that thins to its
/// endpoints still reports the gate it passes through.
///
/// A leg that merely walks *past* a gate is deliberately NOT marked. The mark is
/// what licenses the harness to retry a failed leg, and a blanket retry on legs the
/// gate cannot block would mask real navigation regressions — the mark must mean
/// "this gate can stop this walk", nothing looser.
pub(crate) fn leg_crosses_gate(cells: &[[i32; 3]], region: ([i32; 3], [i32; 3])) -> bool {
    cells.iter().any(|c| occupies_gate(*c, region))
}

/// Whether standing at feet cell `c` puts the player's body inside `region`.
fn occupies_gate(c: [i32; 3], (min, max): ([i32; 3], [i32; 3])) -> bool {
    c[0] >= min[0]
        && c[0] <= max[0]
        && c[2] >= min[2]
        && c[2] <= max[2]
        && c[1] <= max[1]
        && c[1] + (PLAYER_OCCUPANCY - 1) >= min[1]
}

/// A leg's exported waypoints: its proven cells thinned to corners, with every
/// use-gate cell and every timed gate's two mouths force-kept, and **no kept cell
/// inside a timed gate**. The waypoint contract is "stand here" (see
/// [`gate_mouth_cells`]), and thinning's cell-after-a-corner rule keeps the first
/// cell of a run that turns AT a gate's mouth into the gate — on the gallery,
/// `[19, 67, 15]` inside the crush gate `timed-gate/inner-door`, where the harness
/// aimed its crossing and the closing edge killed the bot. The flanking mouths
/// stay pinned, so the crossing is still one short hop.
fn leg_waypoints(
    cells: &[[i32; 3]],
    use_gates: &[[i32; 3]],
    gates: &[([i32; 3], [i32; 3])],
) -> Vec<[i32; 3]> {
    let mut force_keep = use_gates.to_vec();
    for region in gates {
        force_keep.extend(gate_mouth_cells(cells, *region));
    }
    thin(cells, &force_keep)
        .into_iter()
        .filter(|c| !gates.iter().any(|r| occupies_gate(*c, *r)))
        .collect()
}

/// The route cells at a timed gate's **mouth**: for each maximal run of cells whose
/// occupancy is inside the region, the route cell immediately BEFORE the run and the
/// one immediately AFTER it — the two cells flanking the crossing, on either side of
/// the gate. Cells *inside* the region are deliberately NOT returned.
///
/// These are force-kept as waypoints for the same reason a use-gate cell is
/// — an interaction point must never be thinned away — but the payoff here is
/// timing, not interaction. Corner-thinning collapses a straight corridor through a
/// gate to its two endpoints, which asks the runtime bot to walk the WHOLE straight
/// run inside one open window; on the-drowned-bell that is an 18-block hop through a
/// 5-second window, and it loses the race. Pinning the mouth splits it into a long
/// approach hop that no clock can interrupt plus a short crossing that any readable
/// window admits — matching what `DW0378` actually proves, which is that the window
/// admits crossing the SPAN, not an arbitrary run-up to it.
///
/// **Why the in-region cells must not be pinned**: the harness treats
/// every waypoint as an *arrive-at* goal, so a waypoint inside the region parks the
/// bot under the gate — and a `crush: true` gate then fills that cell with the bot in
/// it. The waypoint contract is "stand here", and standing inside a timed gate is
/// never a thing to ask for. The flanking pair says the same thing about the route
/// (approach, then cross) without ever naming a lethal cell as a destination; the
/// crossing span itself is what `DW0378` charges, not a rest stop.
///
/// Purely additive and deterministic: every kept cell is a proven route cell, and
/// consecutive kept cells stay a straight constant-delta run, so the polyline can
/// never leave the proven path.
fn gate_mouth_cells(cells: &[[i32; 3]], region: ([i32; 3], [i32; 3])) -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < cells.len() {
        if !occupies_gate(cells[i], region) {
            i += 1;
            continue;
        }
        // `i..end` is a maximal run of cells inside the region.
        let mut end = i;
        while end + 1 < cells.len() && occupies_gate(cells[end + 1], region) {
            end += 1;
        }
        if i > 0 {
            out.push(cells[i - 1]);
        }
        if let Some(after) = cells.get(end + 1) {
            out.push(*after);
        }
        i = end + 1;
    }
    out
}

/// Thin an A* cell polyline to its **corners**: keep the two endpoints and every
/// cell where the direction of travel changes (a turn, or a floor-height step). The
/// cells are adjacent cardinal steps, so between two kept corners the path is a
/// single straight constant-delta run — a straight corridor or a straight staircase
/// the runtime pathfinder can always walk directly. Dropping only the interior of a
/// straight run keeps the polyline sparse WITHOUT ever leaving the proven route:
/// the straight line the bot walks between consecutive waypoints IS the proven path
/// there (distance-based thinning could cut a corner and send the bot into a wall).
/// Deterministic and order-preserving.
///
/// Shared with the visual-tier POV shot planner (`crate::compiler::render_plan`): the same
/// corner-thinned waypoint list the harness replays is where each first-person
/// camera stands, so a POV shot is taken at every turn/endpoint (not every cell).
///
/// `force_keep` cells (a leg's use-gate cells) are always kept even
/// mid-straight-run: a gate the player must right-click open is an interaction
/// point the harness needs as an explicit waypoint, never thinned away. Purely
/// additive — every force-kept cell is a proven route cell.
pub(crate) fn thin(cells: &[[i32; 3]], force_keep: &[[i32; 3]]) -> Vec<[i32; 3]> {
    if cells.len() <= 2 {
        return cells.to_vec();
    }
    // Keep the endpoints, every corner (direction change / floor-height step), and —
    // for the dead-end-pocket fix — the **cell immediately after each
    // corner**: the first cell of the outgoing segment. A corner where a wide room
    // narrows into a corridor is range-1-satisfiable from an off-route "pocket" cell
    // beside it (e.g. wp9 `[261,65,-3]` from `[260,65,-3]`, walled to the north), and
    // the runtime bot can stall there. Keeping the post-corner cell gives the harness
    // a proven **corridor commit cell** one step into the new direction: a close,
    // corridor-axis target for its stall-recovery to re-centre and unstick toward,
    // instead of a distant diagonal to the next corner. Purely additive — every kept
    // cell is a proven route cell and consecutive kept cells stay a straight
    // constant-delta run — so it can never send the bot off the proven path.
    let mut keep = vec![false; cells.len()];
    keep[0] = true;
    keep[cells.len() - 1] = true;
    for i in 1..cells.len() - 1 {
        if delta(cells[i - 1], cells[i]) != delta(cells[i], cells[i + 1]) {
            keep[i] = true; // the corner
            keep[i + 1] = true; // the corridor commit cell just past the corner
        }
        if force_keep.contains(&cells[i]) {
            keep[i] = true; // a use-gate cell is always an explicit waypoint
        }
    }
    (0..cells.len())
        .filter(|&i| keep[i])
        .map(|i| cells[i])
        .collect()
}

/// The step vector from `a` to `b`.
fn delta(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [b[0] - a[0], b[1] - a[1], b[2] - a[2]]
}

/// **The water ledger** (spec-0134 §10): every walked leg, the water cells
/// its route swims and its longest run of submerged cells — the breath debt
/// the route proof does not judge, stated so it can be read. One row per leg,
/// a dry leg included (a run of zero), so the ledger's count is the legs it
/// examined. Written as `validation/water.json` on every build that exports a
/// route; [`water_line`] is its binding line.
pub fn water_json(
    world: &crate::compiler::nav::World,
    routes: &[crate::compiler::nav::LegRoute],
) -> Value {
    let legs: Vec<Value> = routes
        .iter()
        .map(|leg| {
            let (mut run, mut longest) = (0usize, 0usize);
            for c in &leg.cells {
                if leg.water.contains(c) && world.submerged(*c) {
                    run += 1;
                    longest = longest.max(run);
                } else {
                    run = 0;
                }
            }
            json!({
                "from": leg.from,
                "to": leg.to,
                "water": leg.water.len(),
                "longest_submerged": longest,
            })
        })
        .collect();
    json!({
        "breath": "not judged (spec-0134 debt)",
        "legs": legs,
    })
}

/// **The water binding** (spec-0134 §10): how many legs swim, over how many
/// water cells, and each swimming leg's longest run of submerged cells, read
/// off [`water_json`].
pub fn water_line(doc: &Value) -> String {
    let all = doc["legs"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let mut legs = Vec::new();
    let mut cells = 0u64;
    for leg in all.iter().filter(|l| l["water"].as_u64().unwrap_or(0) > 0) {
        let n = leg["water"].as_u64().unwrap_or(0);
        cells += n;
        legs.push(format!(
            "{}->{} {n} cell(s), longest submerged run {}",
            leg["from"], leg["to"], leg["longest_submerged"]
        ));
    }
    format!(
        "water binding: {} of {} leg(s) swim, {cells} water cell(s); breath not judged (spec-0134 debt){}{}",
        legs.len(),
        all.len(),
        if legs.is_empty() { "" } else { ": " },
        legs.join("; ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The moves a sneak leg makes standing: the down climb, a step off a
    /// dais and a jump — never the up climb or a level step.
    #[test]
    fn a_sneak_leg_stands_for_a_climb_down_a_step_down_and_a_jump() {
        let run =
            |from: [i32; 3], to: [i32; 3], cells: Vec<[i32; 3]>| crate::compiler::nav::ClimbRun {
                from,
                to,
                cells,
                block: "minecraft:ladder[facing=north,waterlogged=false]".to_string(),
                facing: None,
            };
        // Up a ladder at x=0 from y=1 to y=4, along the top, down a ladder at
        // x=3, off a one-block dais, across a declared jump.
        let mut cells = vec![[0, 1, 1], [0, 2, 0], [0, 3, 0], [1, 4, 0], [2, 4, 0]];
        cells.extend([
            [3, 3, 0],
            [3, 2, 0],
            [4, 1, 0],
            [5, 1, 0],
            [6, 0, 0],
            [8, 0, 0],
        ]);
        let up = run([0, 1, 1], [1, 4, 0], vec![[0, 1, 0], [0, 2, 0], [0, 3, 0]]);
        let down = run([2, 4, 0], [4, 1, 0], vec![[3, 3, 0], [3, 2, 0], [3, 1, 0]]);
        let jump = crate::compiler::nav::ProvenJump {
            id: "jump/gap".to_string(),
            from: [6, 0, 0],
            to: [8, 0, 0],
            sprint: false,
            run_up: 1,
        };
        let ups = stand_ups(
            &cells,
            &[up, down],
            &[(jump.from, jump.to, jump.sprint, jump.run_up)],
        );
        let got: Vec<([i32; 3], [i32; 3], &str)> =
            ups.iter().map(|u| (u.from, u.to, u.why)).collect();
        assert_eq!(
            got,
            vec![
                ([2, 4, 0], [4, 1, 0], "climb-down"),
                ([5, 1, 0], [6, 0, 0], "step-down"),
                ([6, 0, 0], [8, 0, 0], "jump"),
            ]
        );
        // The cells the body stands in: the down climb's after its start, the
        // step's landing, the jump's landing.
        let standing = standing_cells(&cells, &ups);
        let at: Vec<usize> = standing
            .iter()
            .enumerate()
            .filter(|(_, s)| **s)
            .map(|(i, _)| i)
            .collect();
        assert_eq!(at, vec![5, 6, 7, 9, 10]);
    }

    #[test]
    fn no_waypoint_stands_inside_a_timed_gate_even_after_a_corner_at_its_mouth() {
        // The gallery's marshal leg: south to the inner door's mouth, a turn east,
        // a turn south through the one-cell crush gate, and on west.
        let mut cells = Vec::new();
        for z in 2..=14 {
            cells.push([15, 67, z]);
        }
        for x in 16..=19 {
            cells.push([x, 67, 14]);
        }
        cells.push([19, 67, 15]);
        cells.push([19, 67, 16]);
        for x in (15..=18).rev() {
            cells.push([x, 67, 16]);
        }
        let gate = ([19, 67, 15], [20, 69, 15]);
        // Thinning alone keeps the cell after the corner at the mouth: inside.
        assert!(thin(&cells, &[]).contains(&[19, 67, 15]));
        let wps = leg_waypoints(&cells, &[], &[gate]);
        assert!(!wps.contains(&[19, 67, 15]), "{wps:?}");
        assert!(
            wps.contains(&[19, 67, 14]) && wps.contains(&[19, 67, 16]),
            "both mouths stay pinned: {wps:?}"
        );
        let mouth = wps.iter().position(|c| *c == [19, 67, 14]).unwrap();
        assert_eq!(
            wps[mouth + 1],
            [19, 67, 16],
            "the crossing is one hop, mouth to mouth"
        );
    }

    #[test]
    fn short_route_is_kept_verbatim() {
        assert_eq!(thin(&[[0, 65, 0]], &[]), vec![[0, 65, 0]]);
        assert_eq!(
            thin(&[[0, 65, 0], [1, 65, 0]], &[]),
            vec![[0, 65, 0], [1, 65, 0]]
        );
    }

    #[test]
    fn a_straight_run_collapses_to_its_endpoints() {
        // A 24-block straight flat run has no turns → just the two endpoints (the
        // bot walks the straight corridor between them directly).
        let cells: Vec<[i32; 3]> = (0..=24).map(|x| [x, 65, 0]).collect();
        assert_eq!(thin(&cells, &[]), vec![[0, 65, 0], [24, 65, 0]]);
        // A constant-delta staircase is also one straight run → endpoints only.
        let stair: Vec<[i32; 3]> = (0..6).map(|i| [i, 65 + i, 0]).collect();
        assert_eq!(thin(&stair, &[]), vec![[0, 65, 0], [5, 70, 0]]);
    }

    #[test]
    fn corners_are_kept_so_hops_never_cut_across_the_bend() {
        // An L: east along z=0, then a turn to north at [5,65,0]. The corner is kept
        // (otherwise the straight line from start to end cuts across the bend), plus
        // the corridor commit cell one step into the turn ([5,65,1]).
        let mut cells: Vec<[i32; 3]> = (0..=5).map(|x| [x, 65, 0]).collect();
        cells.extend((1..=4).map(|z| [5, 65, z]));
        let wps = thin(&cells, &[]);
        assert_eq!(wps, vec![[0, 65, 0], [5, 65, 0], [5, 65, 1], [5, 65, 4]]);
        // A floor-height step is a direction change too, so it is kept.
        let ramp = [[0, 65, 0], [1, 65, 0], [2, 66, 0], [3, 66, 0]];
        assert_eq!(
            thin(&ramp, &[]),
            vec![[0, 65, 0], [1, 65, 0], [2, 66, 0], [3, 66, 0]]
        );
    }

    #[test]
    fn dead_end_pocket_corner_keeps_a_corridor_commit_cell() {
        // The nobodys-cave wp9 pocket geometry: the route runs east along
        // z=-3 through a WIDE room (so the cell just south-west of the corner is
        // standable and range-1-satisfiable), then turns north into a corridor at the
        // corner [261,65,-3]. The runtime bot can satisfy the corner's range-1 goal at
        // the off-route pocket [260,65,-3] (walled north) and stall. Thinning must keep
        // the corridor commit cell [261,65,-2] — one step into the turn — so the
        // harness recovery has a close corridor-axis target to unstick toward.
        let mut cells: Vec<[i32; 3]> = (247..=261).map(|x| [x, 65, -3]).collect(); // east run
        cells.extend((-2..=0).map(|z| [261, 65, z])); // turn north into the corridor
        let wps = thin(&cells, &[]);
        // The corner and the commit cell one step into the +z corridor are both kept.
        let corner_idx = wps
            .iter()
            .position(|&c| c == [261, 65, -3])
            .expect("corner kept");
        assert_eq!(
            wps[corner_idx + 1],
            [261, 65, -2],
            "the corridor commit cell just past the corner must follow it: {wps:?}"
        );
        // The pocket cell itself is never a waypoint (it is off-route).
        assert!(
            !wps.contains(&[260, 65, -3]),
            "off-route pocket is not a waypoint"
        );
        // Endpoints preserved.
        assert_eq!(wps.first(), Some(&[247, 65, -3]));
        assert_eq!(wps.last(), Some(&[261, 65, 0]));
    }

    #[test]
    fn a_use_gate_cell_is_never_thinned_away() {
        // A straight run through a closed fence gate at [3,65,0]: plain
        // corner-thinning would collapse it to the endpoints; the force-keep set
        // pins the gate cell so the harness gets the interaction point explicitly.
        let cells: Vec<[i32; 3]> = (0..=8).map(|x| [x, 65, 0]).collect();
        assert_eq!(thin(&cells, &[]), vec![[0, 65, 0], [8, 65, 0]]);
        assert_eq!(
            thin(&cells, &[[3, 65, 0]]),
            vec![[0, 65, 0], [3, 65, 0], [8, 65, 0]]
        );
    }

    #[test]
    fn a_region_is_normalized_to_a_canonical_min_max_box() {
        assert_eq!(
            normalized_region(([4, 66, -2], [1, 63, 5])),
            ([1, 63, -2], [4, 66, 5])
        );
        // Already canonical → unchanged.
        assert_eq!(
            normalized_region(([1, 63, -2], [4, 66, 5])),
            ([1, 63, -2], [4, 66, 5])
        );
    }

    #[test]
    fn a_leg_crosses_a_gate_its_route_walks_through() {
        // A straight west-to-east run at feet y=63 through a 1-wide portcullis
        // column filling y=63..64 at x=5.
        let region = ([5, 63, 0], [5, 64, 0]);
        let cells: Vec<[i32; 3]> = (0..=10).map(|x| [x, 63, 0]).collect();
        assert!(leg_crosses_gate(&cells, region));
        // The same run one block to the side never enters the column.
        let beside: Vec<[i32; 3]> = (0..=10).map(|x| [x, 63, 1]).collect();
        assert!(
            !leg_crosses_gate(&beside, region),
            "walking PAST a gate is not crossing it — the mark must mean the gate \
             can stop this walk"
        );
    }

    #[test]
    fn the_gate_mouth_is_pinned_so_the_crossing_hop_is_short() {
        // The-drowned-bell shape: a long straight corridor through a portcullis. Plain
        // corner-thinning collapses it to its endpoints, asking the bot to walk the
        // whole run inside one 5-second window. Pinning the mouth splits it.
        let region = ([22, 63, -10], [26, 65, -10]);
        let cells: Vec<[i32; 3]> = (-14..=4).rev().map(|z| [24, 63, z]).collect();
        assert_eq!(cells.first(), Some(&[24, 63, 4]));
        assert_eq!(thin(&cells, &[]), vec![[24, 63, 4], [24, 63, -14]]);
        let keep = gate_mouth_cells(&cells, region);
        // The two cells FLANKING the gate — never the cell under it.
        assert_eq!(keep, vec![[24, 63, -9], [24, 63, -11]]);
        assert_eq!(
            thin(&cells, &keep),
            vec![[24, 63, 4], [24, 63, -9], [24, 63, -11], [24, 63, -14]],
            "a long approach, then a two-block crossing any readable window admits"
        );
    }

    #[test]
    fn no_waypoint_ever_stands_inside_a_timed_gate_region() {
        // The harness treats every waypoint as an ARRIVE-AT goal, so a waypoint
        // inside the region parks the bot under the portcullis — and a `crush: true`
        // gate then fills that cell with the bot in it — a death seen in play on
        // the-drowned-bell. The mouth pins must flank the crossing, never name it.
        //
        // A 3-deep region, so the crossing run is several cells long: the whole run
        // must be absent from the pins.
        let region = ([22, 63, -11], [26, 65, -9]);
        let cells: Vec<[i32; 3]> = (-14..=4).rev().map(|z| [24, 63, z]).collect();
        let keep = gate_mouth_cells(&cells, region);
        assert_eq!(keep, vec![[24, 63, -8], [24, 63, -12]]);
        for c in thin(&cells, &keep) {
            assert!(
                !occupies_gate(c, region),
                "waypoint {c:?} stands inside the gate region"
            );
        }
    }

    #[test]
    fn a_route_that_re_enters_a_gate_pins_both_crossings() {
        // Two separate crossings of the same region (a there-and-back leg): each
        // maximal in-region run contributes its own flanking pair, and no more.
        let region = ([5, 63, 0], [5, 64, 0]);
        let mut cells: Vec<[i32; 3]> = (0..=8).map(|x| [x, 63, 0]).collect();
        cells.extend((0..=7).rev().map(|x| [x, 63, 0]));
        assert_eq!(
            gate_mouth_cells(&cells, region),
            vec![[4, 63, 0], [6, 63, 0], [6, 63, 0], [4, 63, 0]]
        );
    }

    #[test]
    fn a_gate_at_the_very_start_of_a_leg_pins_only_the_far_mouth() {
        // No cell precedes the run, so there is only one flank to pin — and the
        // in-region start cell still never becomes a waypoint of its own accord.
        let region = ([0, 63, 0], [0, 64, 0]);
        let cells: Vec<[i32; 3]> = (0..=6).map(|x| [x, 63, 0]).collect();
        assert_eq!(gate_mouth_cells(&cells, region), vec![[1, 63, 0]]);
    }

    #[test]
    fn a_gate_the_leg_never_enters_pins_nothing() {
        let region = ([5, 63, 0], [5, 64, 0]);
        let beside: Vec<[i32; 3]> = (0..=10).map(|x| [x, 63, 1]).collect();
        assert!(gate_mouth_cells(&beside, region).is_empty());
        assert_eq!(thin(&beside, &[]), vec![[0, 63, 1], [10, 63, 1]]);
    }

    #[test]
    fn a_gate_that_fills_only_head_height_still_crosses() {
        // A portcullis whose fill covers y=64..65 only: the walker's FEET at y=63 are
        // never inside the region, but the block at head height is — the fill lands on
        // the player. Feet-only containment would miss it.
        let region = ([5, 64, 0], [5, 65, 0]);
        let cells: Vec<[i32; 3]> = (0..=10).map(|x| [x, 63, 0]).collect();
        assert!(leg_crosses_gate(&cells, region));
        // Two blocks of clearance under the fill → the player walks under it untouched.
        let low: Vec<[i32; 3]> = (0..=10).map(|x| [x, 62, 0]).collect();
        assert!(!leg_crosses_gate(&low, region));
    }

    #[test]
    fn a_gate_the_route_never_reaches_is_not_crossed() {
        let region = ([5, 63, 0], [5, 64, 0]);
        let cells: Vec<[i32; 3]> = (0..=3).map(|x| [x, 63, 0]).collect();
        assert!(!leg_crosses_gate(&cells, region));
    }

    #[test]
    fn thinning_is_deterministic() {
        let mut cells: Vec<[i32; 3]> = (0..30).map(|x| [x, 65, 0]).collect();
        cells.extend((1..10).map(|z| [29, 65, z]));
        assert_eq!(thin(&cells, &[]), thin(&cells, &[]));
    }
}
