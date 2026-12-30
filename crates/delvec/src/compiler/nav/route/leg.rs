//! One leg's judgement and the link-aware routing of a whole path: the walk
//! proof that refuses a leg by its cause, and the links that carry a leg no
//! walk crosses ([`RouteBinding`]).

use crate::compiler::failure::Failure;
use crate::compiler::nav::route::region::{
    HeldStates, RegionState, doubtful_water_over, frame_blame_over, gate_blame, held_blame_over,
    unforced_blame_over,
};
use crate::compiler::nav::route::start::LegStart;
use crate::compiler::nav::route::{LegRoute, VisitedPos};
use crate::compiler::nav::world::World;
use crate::compiler::nav::world::body::SNAP_RADIUS;
use crate::compiler::nav::{
    DW_CLIMB_UNHELD, DW_CRITICAL_UNROUTABLE, DW_FLUID_FILL_ON_CRITICAL_PATH, DW_GATE_NEVER_OPENED,
    DW_LETHAL_ON_CRITICAL_PATH, DW_UNFORCED_FOOTING,
};
use crate::compiler::plan::{Plan, RegionEvents, Step};
use std::cell::LazyCell;
use std::collections::{BTreeMap, BTreeSet};

/// Route every walked leg between consecutive visited positions over its
/// causally-sealed world ([`World::walked_leg_region_state`]), returning the proven cell routes. The
/// shared core of [`World::walked_legs`] and [`critical_path_routes`]; a leg whose
/// endpoints do not snap or that does not route is omitted (that is exactly the
/// [`route_visited`] failure, reported there as `DW0311`).
pub(in crate::compiler::nav) fn route_walked_legs(
    world: &World,
    positions: &[VisitedPos],
    region_events: &RegionEvents,
    ancestor: &(dyn Fn(usize, usize) -> bool + Sync),
) -> Vec<(LegRoute, BTreeSet<[i32; 3]>)> {
    // Each leg is its own question over the same world.
    let pairs: Vec<&[VisitedPos]> = positions
        .windows(2)
        // An inter-area teleport hop: the player is moved, not walking.
        .filter(|pair| !pair[1].transport_before)
        .collect();
    let states = HeldStates::default();
    let routed = crate::par::map(&pairs, |pair| {
        let st = world.walked_leg_region_state(
            region_events,
            ancestor,
            pair[0].src_step,
            pair[1].src_step,
        );
        let leg_world_owned;
        let leg_world: &World = if st.is_empty() {
            world
        } else {
            leg_world_owned = world.with_region_state(&st);
            &leg_world_owned
        };
        if pair[1].held {
            return Some(LegRoute {
                from: pair[0].pos,
                to: pair[1].pos,
                from_step: pair[0].src_step,
                to_step: pair[1].src_step,
                cells: vec![pair[1].pos],
                use_gates: Vec::new(),
                climbs: Vec::new(),
                water: Vec::new(),
                hops: Vec::new(),
                held: true,
                region_state: states.share(st),
            });
        }
        let start = LegStart::of(
            world,
            leg_world,
            region_events,
            ancestor,
            &pair[0],
            pair[1].src_step,
            false,
        );
        let goal = leg_world.snap_endpoint(pair[1].pos, pair[1].talk_to)?;
        let cells = start.route(leg_world, goal)?;
        let water = cells
            .iter()
            .copied()
            .filter(|&c| leg_world.swims_in(c))
            .collect();
        let use_gates = cells
            .iter()
            .copied()
            .filter(|&c| leg_world.is_use_gate(c))
            .collect();
        let climbs = leg_world.climb_runs(&cells);
        // A pair of consecutive cells more than a step apart that no
        // declared jump joins is a hop the route took.
        let hops = cells
            .windows(2)
            .filter(|w| {
                (w[1][0] - w[0][0]).abs() + (w[1][2] - w[0][2]).abs() > 1
                    && !leg_world.declared_jumps.contains(&(w[0], w[1]))
            })
            .map(|w| {
                (
                    w[0],
                    w[1],
                    leg_world.hop_sprint(w[0], w[1]).unwrap_or(true),
                    leg_world.run_up(w[0], w[1]),
                )
            })
            .collect();
        Some(LegRoute {
            from: pair[0].pos,
            to: pair[1].pos,
            from_step: pair[0].src_step,
            to_step: pair[1].src_step,
            cells,
            use_gates,
            climbs,
            water,
            hops,
            held: false,
            // The leg carries the world it was PROVEN over, not just the
            // route. Anything that re-judges these cells has to ask this
            // value for the world to judge them in — see
            // [`LegRoute::proven_world`].
            region_state: states.share(st),
        })
    });
    routed
        .into_iter()
        .flatten()
        .map(|leg| {
            let sealed = leg.region_state.solid.clone();
            (leg, sealed)
        })
        .collect()
}

/// Route every walked leg between consecutive visited positions (the pure core of
/// [`check_critical_path`], split out so it is unit-testable without a full
/// [`Plan`]). A `transport_before` leg is a teleport ride and is skipped. Each leg
/// is routed over the world with any gate sealed by an earlier `close-gate`
/// ([`World::walked_leg_region_state`]) forced solid, so a forced path that must re-cross a sealed gate
/// fails [`DW_CRITICAL_UNROUTABLE`].
/// Render a blamed-volume list for a `DW0510` message: backticked ids joined by
/// `, `, or the honest `(none — the volume set is empty)` when the counterfactual
/// found a route that touches no declared volume, which would itself be a bug in
/// this proof rather than in the campaign.
/// What the keep-out volumes named by `ids` are, as a refusal says it: an
/// armed objective's completion volume (due later; a body there completes it
/// out of turn), and a walk-fired trigger's firing volume (its gate open and
/// never performed by this world; a body there fires it). Each id once, in the
/// order given; a trigger is told by its kind's `trigger/` prefix.
fn keep_out_what(ids: &[&str]) -> String {
    let mut seen = BTreeSet::new();
    let ids: Vec<&str> = ids.iter().copied().filter(|i| seen.insert(*i)).collect();
    let (triggers, objectives): (Vec<&str>, Vec<&str>) =
        ids.iter().partition(|i| i.starts_with("trigger/"));
    let mut parts = Vec::new();
    if !objectives.is_empty() || triggers.is_empty() {
        parts.push(format!(
            "the completion volume of {}, armed while the party walks this leg and due only \
             later on the path — a body there completes it out of turn",
            names_of(&objectives)
        ));
    }
    if !triggers.is_empty() {
        parts.push(format!(
            "the firing volume of {}, whose gate holds while the party walks this leg and which \
             this path never performs — a body there fires it, and the world played is \
             not the one planned",
            names_of(&triggers)
        ));
    }
    parts.join("; and ")
}

fn names_of(ids: &[&str]) -> String {
    if ids.is_empty() {
        return "(none — the counterfactual route touches no declared volume; this is a \
                compiler defect, escalate it)"
            .to_string();
    }
    ids.iter()
        .map(|i| format!("`{i}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// `DW0510`'s **furniture shape** (spec-0065 §4.3): a walked route exists only
/// when the declared furniture is lifted, so the only way from `from` to `to`
/// climbs over it. One code with the lethal shape, because it is one rule — a
/// route may not depend on a cell a body may not be proven to stand in — and
/// the message names the kind.
pub(in crate::compiler::nav) fn furniture_route_failure(
    walker: &str,
    from: &str,
    to: &str,
    tables: &[&str],
) -> Failure {
    Failure {
        code: DW_LETHAL_ON_CRITICAL_PATH,
        message: format!(
            "{walker}: the only route from {from} to {to} runs OVER furniture {names} — the \
             piece that built it declares it a place a body stands beside and never on, and a \
             route that climbs a table is one nobody reads as a way. The geometry is walkable; \
             the declaration is what closes it. Move the mark so the walk has somewhere else to \
             go, open a way round the furniture, or move the furniture in the piece; do NOT \
             delete the declaration to silence the proof.",
            names = names_of(tables),
        ),
    }
}

/// Render a blamed-region list for a `DW0544` message. A runtime region write has
/// no author-given id — `fill-region` names a box, not itself — so the box IS the
/// name, and it identifies the effect uniquely. The empty case is the same honest
/// admission [`names_of`] makes: the counterfactual found a route that touches no
/// fluid box, which would be a defect in this proof rather than in the campaign.
fn boxes_of(regions: &[([i32; 3], [i32; 3])]) -> String {
    if regions.is_empty() {
        return "(none — the counterfactual route touches no fluid-filled box; this is a \
                compiler defect, escalate it)"
            .to_string();
    }
    regions
        .iter()
        .map(|(lo, hi)| {
            format!(
                "[{}, {}, {}]..[{}, {}, {}]",
                lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// **What the route proof may be carried by** (spec-0083): the plan's links and
/// gathers, the links live at each step of the path being judged, and that
/// path's steps — so a performed trigger can be recognised as a link.
pub(crate) struct Carries<'p> {
    pub(in crate::compiler::nav) links: &'p [crate::compiler::link::LinkPlan],
    pub(in crate::compiler::nav) gathers: &'p [crate::compiler::link::GatherPlan],
    pub(in crate::compiler::nav) live: &'p [Vec<usize>],
    pub(in crate::compiler::nav) steps: &'p [Step],
    /// The plan's vehicles (spec-0135 §4): a ride carries a leg no walk and no
    /// link crosses.
    pub(in crate::compiler::nav) vehicles: &'p [crate::compiler::nav::vehicle::VehiclePlan],
    /// The legs the campaign declares ridden: objective id → vehicle index.
    pub(in crate::compiler::nav) declared: &'p BTreeMap<String, usize>,
    /// The ridden objectives that wait for their own rider
    /// ([`crate::compiler::plan::Plan::rides_aboard`]).
    pub(in crate::compiler::nav) aboard: &'p BTreeSet<String>,
    /// The legs the campaign declares run as a race's course (spec-0139 §4):
    /// objective id → the checkpoints' boxes, in the order passed.
    pub(in crate::compiler::nav) courses:
        &'p BTreeMap<String, Vec<crate::compiler::nav::race::CellBox>>,
    /// What the path's presses and the links' triggers are aimed at
    /// ([`crate::compiler::click::PressTargets`], over `steps`): the one
    /// click question every stance this proof chooses for a press asks.
    pub(in crate::compiler::nav) presses: &'p crate::compiler::click::PressTargets,
}

/// The declared courses of a proof that carries none.
#[cfg(test)]
static NO_COURSES: BTreeMap<String, Vec<crate::compiler::nav::race::CellBox>> = BTreeMap::new();

/// The declared rides of a proof that carries none.
#[cfg(test)]
static NO_RIDES: BTreeMap<String, usize> = BTreeMap::new();

/// The riders-gated objectives of a proof that carries none.
#[cfg(test)]
static NO_ABOARD: BTreeSet<String> = BTreeSet::new();

/// The presses of a proof that carries none.
#[cfg(test)]
static NO_PRESSES: crate::compiler::click::PressTargets =
    crate::compiler::click::PressTargets::empty();

impl<'p> Carries<'p> {
    /// Nothing to be carried by: the walk proof alone.
    #[cfg(test)]
    fn none() -> Carries<'static> {
        Carries {
            links: &[],
            gathers: &[],
            live: &[],
            steps: &[],
            vehicles: &[],
            declared: &NO_RIDES,
            aboard: &NO_ABOARD,
            courses: &NO_COURSES,
            presses: &NO_PRESSES,
        }
    }

    /// The default path's carry record, its presses aimed by `presses`
    /// (built over `plan.critical_path`).
    pub(in crate::compiler::nav) fn of_plan(
        plan: &'p Plan,
        presses: &'p crate::compiler::click::PressTargets,
    ) -> Self {
        Carries {
            links: &plan.links,
            gathers: &plan.gathers,
            live: &plan.critical_path_live_links,
            steps: &plan.critical_path,
            vehicles: &plan.vehicles,
            declared: &plan.declared_rides,
            aboard: &plan.rides_aboard,
            courses: &plan.declared_courses,
            presses,
        }
    }

    /// The links live at path step `k`.
    fn live_at(&self, k: usize) -> &[usize] {
        self.live.get(k).map(Vec::as_slice).unwrap_or(&[])
    }
}

/// **What the walk proof judged** (`DW0311`, spec-0083 §5): every leg of the
/// path partitioned by how the party crosses it, and the links and gathers the
/// campaign declares. Printed on every build, whichever way the proof goes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RouteBinding {
    /// Consecutive pairs of visited positions — visited positions minus one.
    pub legs: usize,
    /// Of those, legs the party walks.
    pub walked: usize,
    /// Of those, legs the compiler's own crossing carries.
    pub crossings: usize,
    /// Of those, legs a link carries.
    pub carried: usize,
    /// Of those, legs a loop's exercise move carries (spec-0086 §5.2).
    pub looped: usize,
    /// Of those, legs a vehicle carries (spec-0135 §4). Read by the vehicle
    /// binding, not by this line.
    pub ridden: usize,
    /// Links the campaign declares.
    pub links: usize,
    /// Of those, links live at the end of some leg.
    pub live: usize,
    /// Of those, links the path takes.
    pub taken: usize,
    /// Of those, legs nobody walks: a press made again from where the path
    /// left the party ([`crate::compiler::plan::LinkTakes::held`]).
    pub held: usize,
    /// Gathers the campaign declares.
    pub gathers: usize,
}

impl RouteBinding {
    /// The one line a build prints about this proof.
    pub fn line(&self) -> String {
        format!(
            "DW0311 binding: {} leg(s); {} walked, {} carried by a crossing, {} carried by a link, \
             {} carried by a loop, {} pressed again from where the party lay; {} link(s) declared, {} live on some leg, {} taken; {} gather(s) \
             declared",
            self.legs,
            self.walked,
            self.crossings,
            self.carried,
            self.looped,
            self.held,
            self.links,
            self.live,
            self.taken,
            self.gathers
        )
    }
}

/// The cells of `l`'s volume a body can stand in and perform its trigger from
/// (spec-0083 §3.2), in cell order: standable on `w`, and — for a click — a
/// cell from which the press of the link's trigger is made, the one click
/// question ([`crate::compiler::click::PressReach::makes_link`], over
/// `presses`; a click whose trigger the question aims at nothing is made
/// from no cell), or — for `approach` — within the trigger's range of its
/// anchor.
pub(in crate::compiler::nav) fn stand_cells(
    w: &World,
    l: &crate::compiler::link::LinkPlan,
    presses: &crate::compiler::click::PressTargets,
) -> Vec<[i32; 3]> {
    let (lo, hi) = l.from;
    let reach = presses.reach(w);
    let mut out = Vec::new();
    for x in lo[0]..=hi[0] {
        for y in lo[1]..=hi[1] {
            for z in lo[2]..=hi[2] {
                let c = [x, y, z];
                if !w.walk_stands(c) {
                    continue;
                }
                let reaches = match l.range {
                    Some(r) => l.body.iter().any(|b| {
                        let dx = f64::from(c[0]) + 0.5 - f64::from(b[0]);
                        let dy = w.feet_y(c) - f64::from(b[1]);
                        let dz = f64::from(c[2]) + 0.5 - f64::from(b[2]);
                        (dx * dx + dy * dy + dz * dz).sqrt() <= f64::from(r)
                    }),
                    None => reach.makes_link(&l.trigger_id, c).unwrap_or(false),
                };
                if reaches {
                    out.push(c);
                }
            }
        }
    }
    out
}

/// **A body's box**, in world coordinates: what an eye must see and reach to
/// act on the body (spec-0111 §5.2).
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct BodyBox {
    /// The box's low corner.
    pub lo: [f64; 3],
    /// The box's high corner.
    pub hi: [f64; 3],
}

impl BodyBox {
    /// The `1 x 2` interaction body standing on cell `m` — what a click
    /// trigger's hitbox is.
    #[must_use]
    pub fn interaction(m: [i32; 3]) -> BodyBox {
        let [x, y, z] = m.map(f64::from);
        BodyBox {
            lo: [x, y, z],
            hi: [x + 1.0, y + 2.0, z + 1.0],
        }
    }

    /// The `1 x 1 x 1` box of the block in cell `m` — what a used block is
    /// sighted as ([`sees_body`] over it is the one sight rule for a block and
    /// a body alike).
    #[must_use]
    pub fn block(m: [i32; 3]) -> BodyBox {
        let [x, y, z] = m.map(f64::from);
        BodyBox {
            lo: [x, y, z],
            hi: [x + 1.0, y + 1.0, z + 1.0],
        }
    }

    /// The cells the box overlaps — a ray may pass through them, since the
    /// body stands in them.
    #[must_use]
    pub fn cells(&self) -> Vec<[i32; 3]> {
        let lo = self.lo.map(|v| v.floor() as i32);
        let hi = self.hi.map(|v| (v - 1e-9).floor() as i32);
        let mut out = Vec::new();
        for x in lo[0]..=hi[0] {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    out.push([x, y, z]);
                }
            }
        }
        out
    }
}

/// **The cells outside `l`'s volume a body can perform its trigger from**
/// (spec-0092 §10): standable, in the walk region `reachable`, outside `from`,
/// and making the trigger by the same rule [`stand_cells`] reads — the click
/// question on the link's trigger for a click
/// ([`crate::compiler::click::PressReach::makes_link`]), the trigger's range
/// for an `approach` — in cell order. Searched within five cells of each body
/// cell, which holds every cell a click or an approach of five reaches from.
pub fn press_cells_outside(
    w: &World,
    l: &crate::compiler::link::LinkPlan,
    reachable: &BTreeSet<[i32; 3]>,
    presses: &crate::compiler::click::PressTargets,
) -> Vec<[i32; 3]> {
    let span = 5 + l.range.map_or(0, |r| r as i32);
    let reach = presses.reach(w);
    let mut out: BTreeSet<[i32; 3]> = BTreeSet::new();
    for b in &l.body {
        for x in b[0] - span..=b[0] + span {
            for y in b[1] - span..=b[1] + span {
                for z in b[2] - span..=b[2] + span {
                    let c = [x, y, z];
                    if l.contains(c) || !reachable.contains(&c) || !w.walk_stands(c) {
                        continue;
                    }
                    let presses = match l.range {
                        Some(r) => {
                            let dx = f64::from(c[0]) + 0.5 - f64::from(b[0]);
                            let dy = w.feet_y(c) - f64::from(b[1]);
                            let dz = f64::from(c[2]) + 0.5 - f64::from(b[2]);
                            (dx * dx + dy * dy + dz * dz).sqrt() <= f64::from(r)
                        }
                        None => reach.makes_link(&l.trigger_id, c).unwrap_or(false),
                    };
                    if presses {
                        out.insert(c);
                    }
                }
            }
        }
    }
    out.into_iter().collect()
}

/// **Where a body can stand to act on `body`** (spec-0111 §5.2): standable,
/// walk-reachable cells (`reachable`) whose eye is within `reach` of the box
/// and sees it ([`sees_body`]), in cell order. Searched within `reach + 2`
/// cells of the box, which holds every cell an eye of that reach can stand in.
#[must_use]
pub fn stance_cells(
    w: &World,
    body: &BodyBox,
    reach: f64,
    reachable: &BTreeSet<[i32; 3]>,
) -> Vec<[i32; 3]> {
    let span = reach.ceil() as i32 + 2;
    let lo = body.lo.map(|v| v.floor() as i32);
    let hi = body.hi.map(|v| v.floor() as i32);
    let mut out = Vec::new();
    for x in lo[0] - span..=hi[0] + span {
        for y in lo[1] - span..=hi[1] + span {
            for z in lo[2] - span..=hi[2] + span {
                let c = [x, y, z];
                if !reachable.contains(&c) || !w.walk_stands(c) {
                    continue;
                }
                if eye_within(w, c, body, reach) {
                    out.push(c);
                }
            }
        }
    }
    out
}

/// **Where a player can stand to act on `body` with a hand** — a click, a
/// blow, a take: [`stance_cells`] at
/// [`crate::compiler::crosshair::INTERACTION_REACH`], the entity reach vanilla
/// bounds both the attack and the use by. The one entry point for that
/// question: the holder stance pass (`DW1037`) and the body-answer reach
/// (`DW1055`) both ask it here.
#[must_use]
pub fn interaction_stances(
    w: &World,
    body: &BodyBox,
    reachable: &BTreeSet<[i32; 3]>,
) -> Vec<[i32; 3]> {
    stance_cells(
        w,
        body,
        crate::compiler::crosshair::INTERACTION_REACH,
        reachable,
    )
}

/// Whether an eye standing in `p` is within `reach` of the nearest point of
/// `body` and sees it — [`crate::compiler::click::reaches`], the one click
/// question, asked with nothing standing in the way.
fn eye_within(w: &World, p: [i32; 3], body: &BodyBox, reach: f64) -> bool {
    crate::compiler::click::reaches(w, crate::compiler::click::Eye::Foot(p), body, reach)
}

/// Whether an eye standing in `p` sees some point of `body` past every solid
/// cell, at any distance — [`crate::compiler::click::reaches`] with no bound on
/// the reach. A press through a wall is no press: the client's pick stops at
/// the first block it meets.
fn sees_body(w: &World, p: [i32; 3], body: &BodyBox) -> bool {
    crate::compiler::click::reaches(w, crate::compiler::click::Eye::Foot(p), body, f64::INFINITY)
}

/// Whether `l`'s `to` is a cell a body stands on in the world as the link's own
/// root leaves it at the teleport's tick (spec-0083 §3.6): `st` (the leg's
/// region state), with the root's writes at an earlier tick applied — forced,
/// since they fire with it — and its fills at the teleport's tick or later not
/// yet laid.
pub(in crate::compiler::nav) fn to_standable(
    w: &World,
    st: &RegionState,
    l: &crate::compiler::link::LinkPlan,
) -> bool {
    let mut st = st.clone();
    for wr in &l.writes {
        let cells: Vec<[i32; 3]> =
            crate::compiler::assembled::region_cells(wr.region.0, wr.region.1).collect();
        if wr.tick >= l.tick {
            if wr.write.fills() {
                for c in &cells {
                    st.solid.remove(c);
                    st.unforced.remove(c);
                }
            }
            continue;
        }
        for c in cells {
            st.solid.remove(&c);
            st.cleared.remove(&c);
            st.flooded.remove(&c);
            st.unforced.remove(&c);
            st.fill_footprints.remove(&c);
            st.fill_shapes.remove(&c);
            st.fill_hides.remove(&c);
            match wr.write {
                crate::compiler::plan::RegionWrite::Flood => {
                    st.flooded.insert(c);
                }
                crate::compiler::plan::RegionWrite::Fill => {
                    st.solid.insert(c);
                }
                crate::compiler::plan::RegionWrite::Clear
                | crate::compiler::plan::RegionWrite::Unseal
                | crate::compiler::plan::RegionWrite::Pass => {
                    st.cleared.insert(c);
                }
            }
        }
    }
    let owned;
    let at: &World = if st.is_empty() {
        w
    } else {
        owned = w.with_region_state(&st);
        &owned
    };
    at.walk_stands(l.to)
}

/// Why one link did not carry a leg, for `DW0311`'s message.
enum LinkMiss {
    /// Its volume holds a stand cell, and the leg's start cannot walk to any.
    Unreachable,
    /// The party lands at `to` and cannot walk on to the leg's end.
    NoOnward,
}

/// The nearest stand cell of `cands` to the leg's `start` by proven route length, ties
/// broken by cell order (ADR-0006) — `None` when none is reachable.
fn nearest_stand(w: &World, start: &LegStart, cands: &[[i32; 3]]) -> Option<[i32; 3]> {
    cands
        .iter()
        .filter_map(|c| start.route(w, *c).map(|p| (p.len(), *c)))
        .min()
        .map(|(_, c)| c)
}

/// Retry the leg `from → end` through the links live at `end` (spec-0083 §3.4):
/// walk to a stand cell, be carried, and walk on — the last segment itself
/// retried through the links not yet used on this leg. The first decomposition
/// that routes is the leg's route, pushed onto `used` in the order taken.
#[allow(clippy::too_many_arguments)]
fn decompose(
    world: &World,
    from: &VisitedPos,
    end: &VisitedPos,
    origin_step: usize,
    region_events: &RegionEvents,
    ancestor: &(dyn Fn(usize, usize) -> bool + Sync),
    carries: &Carries<'_>,
    used: &mut Vec<(usize, [i32; 3])>,
    misses: &mut BTreeMap<usize, LinkMiss>,
    faults: &mut Vec<(usize, String)>,
) -> bool {
    let st = world.walked_leg_region_state(region_events, ancestor, origin_step, end.src_step);
    let owned;
    let leg: &World = if st.is_empty() {
        world
    } else {
        owned = world.with_region_state(&st);
        &owned
    };
    let start = LegStart::of(
        world,
        leg,
        region_events,
        ancestor,
        from,
        end.src_step,
        false,
    );
    for &li in carries.live_at(end.src_step) {
        if used.iter().any(|(u, _)| *u == li) {
            continue;
        }
        let Some(l) = carries.links.get(li) else {
            continue;
        };
        let cands = stand_cells(leg, l, carries.presses);
        if cands.is_empty() {
            faults.push((
                li,
                format!(
                    "no standable cell inside its volume {} performs the trigger — the body it \
                     presses stands outside its own volume, so whoever presses it is not carried. \
                     Fault: no stand cell. Remedy: move the body or widen the volume so a cell \
                     inside it reaches the body",
                    l.box_words()
                ),
            ));
            continue;
        }
        if !to_standable(world, &st, l) {
            faults.push((
                li,
                format!(
                    "its `to` {:?} is not a cell a body stands on at the teleport's tick {} — a \
                     route position is a cell a body stands on, and a link onto air is a drop. \
                     Fault: `to` not standable. Remedy: move `to` off the volume and onto footing, \
                     or lay the floor at an earlier tick of the same root",
                    l.to, l.tick
                ),
            ));
            continue;
        }
        let Some(stand) = nearest_stand(leg, &start, &cands) else {
            misses.entry(li).or_insert(LinkMiss::Unreachable);
            continue;
        };
        let stand_vp = VisitedPos {
            pos: stand,
            transport_before: false,
            talk_to: false,
            src_step: end.src_step,
            by_link: false,
            by_loop: false,
            held: false,
        };
        if judge_leg(world, &[*from, stand_vp], region_events, ancestor).is_err() {
            misses.entry(li).or_insert(LinkMiss::Unreachable);
            continue;
        }
        let to_vp = VisitedPos {
            pos: l.to,
            transport_before: false,
            talk_to: false,
            src_step: origin_step,
            by_link: true,
            by_loop: false,
            held: false,
        };
        used.push((li, stand));
        if judge_leg(world, &[to_vp, *end], region_events, ancestor).is_ok() {
            return true;
        }
        if decompose(
            world,
            &to_vp,
            end,
            origin_step,
            region_events,
            ancestor,
            carries,
            used,
            misses,
            faults,
        ) {
            return true;
        }
        used.pop();
        misses.insert(li, LinkMiss::NoOnward);
    }
    false
}

impl Carries<'_> {
    /// **Whether the party arrives at step `k`'s position carried by a vehicle**
    /// (spec-0135 §4, §5): `k` is a `ride` step, or an act done from the
    /// seat of the `stays` ride directly in front of it.
    fn ridden_into(&self, k: usize) -> bool {
        matches!(self.steps.get(k), Some(Step::Ride { .. }))
            || (k > 0 && matches!(self.steps.get(k - 1), Some(Step::Ride { stays: true, .. })))
    }

    /// **The vehicle the leg ending at step `k` is declared ridden on**
    /// (spec-0135 §4): the `ride` of the objective the step performs. `None`
    /// for a step that performs no objective, one that lets its objective
    /// lapse, and one whose ride is already in the path — a `ride` step stands
    /// directly in front of it.
    fn declared_ride(&self, k: usize) -> Option<usize> {
        let step = self.steps.get(k)?;
        if matches!(step, Step::Expire { .. }) {
            return None;
        }
        if k > 0 && matches!(self.steps.get(k - 1), Some(Step::Ride { .. })) {
            return None;
        }
        self.declared.get(step.objective()?).copied()
    }
}

/// **The ride that carries `from → end`** (spec-0135 §4), over the leg's own
/// world, on vehicle `vi` — the one the leg is declared ridden on: the party
/// walks from `from` to a boarding cell of it, rides, and leaves at a cell it
/// walks to `end` from. Beside it, the seats of every vehicle that carries
/// the leg.
#[allow(clippy::too_many_arguments)]
fn ride_leg(
    world: &World,
    from: &VisitedPos,
    end: &VisitedPos,
    region_events: &RegionEvents,
    ancestor: &(dyn Fn(usize, usize) -> bool + Sync),
    carries: &Carries<'_>,
    vi: usize,
    on: RideOn<'_>,
) -> Result<(crate::compiler::nav::vehicle::RideTake, u32), crate::compiler::nav::vehicle::RideMiss>
{
    let mut st =
        world.walked_leg_region_state(region_events, ancestor, from.src_step, end.src_step);
    // The ride is its own step in front of the one that performs the
    // objective, so the objective's completion volume is armed and not yet due
    // while the party rides: the ride keeps out of it as of every other armed
    // volume, and the walk that follows is the one that enters it.
    if let Some(Step::Reach {
        objective_id,
        completion,
        ..
    }) = carries.steps.get(end.src_step)
        // …unless the objective waits for its own rider (a `riders` census of
        // this vehicle in its gate): it completes under the rider and nowhere
        // else, so the ride goes into its volume.
        && !carries.aboard.contains(objective_id)
    {
        st.keep_out.push((
            objective_id.clone(),
            crate::compiler::reach::KeepOut::objective(objective_id.clone(), *completion).bounds(),
        ));
    }
    let owned;
    let leg: &World = if st.is_empty() {
        world
    } else {
        owned = world.with_region_state(&st);
        &owned
    };
    let at = |pos: [i32; 3], src: &VisitedPos| VisitedPos {
        pos,
        transport_before: false,
        talk_to: false,
        by_link: false,
        by_loop: false,
        ..*src
    };
    // The walk to the boarding cell goes round the vehicle's body, never
    // through it: the world model holds no entity, so the cells it stands in
    // are sealed for that walk (and named on the step, for the bot's).
    let round_the_body = world.with_sealed(&carries.vehicles[vi].body_cells());
    let walks = |a: [i32; 3], b: [i32; 3]| {
        let (pa, pb) = if a == from.pos {
            (*from, at(b, end))
        } else if b == end.pos {
            (at(a, end), *end)
        } else {
            (at(a, end), at(b, end))
        };
        let over = if a == from.pos {
            &round_the_body
        } else {
            world
        };
        judge_leg(over, &[pa, pb], region_events, ancestor).is_ok()
    };
    use crate::compiler::nav::vehicle::{RideFrom, eye_acts_on};
    let v = &carries.vehicles[vi];
    // The act the leg ends in, where a rider can do it from the seat: asked
    // of a medium cell by the rider's eye there (spec-0135 §5). A ride that
    // only carries the party off its vehicle (`RideOn::Leave`) acts nowhere.
    // A press (an `interact`, a click trigger, a `collect` got by a use on a
    // body) is made from the seat where the one click question meets its
    // target from the rider's eye; any other act by its own box and reach.
    let press = carries.presses.reach(leg);
    let pressed = !matches!(on, RideOn::Leave(_)) && carries.presses.step(end.src_step).is_some();
    let target = match on {
        RideOn::Leave(_) => None,
        _ if pressed => None,
        RideOn::Foot(_) | RideOn::Aboard(_) => carries
            .steps
            .get(end.src_step)
            .and_then(|s| seat_target(leg, s)),
    };
    let has_act = pressed || target.is_some();
    let acts_on = |w: &crate::compiler::nav::vehicle::VehiclePlan, m: [i32; 3]| {
        let Some(eye) = w.rider_eye(leg, m) else {
            return false;
        };
        if pressed {
            return press.makes_from(end.src_step, crate::compiler::click::Eye::At(eye))
                == Some(true);
        }
        target.is_some_and(|(body, reach)| eye_acts_on(leg, eye, &body, reach))
    };
    let acts = |m: [i32; 3]| acts_on(v, m);
    let seat_act: Option<&dyn Fn([i32; 3]) -> bool> = has_act.then_some(&acts as _);
    let start = match on {
        RideOn::Foot(_) => RideFrom::Foot(from.pos),
        RideOn::Aboard(_) | RideOn::Leave(_) => RideFrom::Aboard(from.pos),
    };
    let onward = |a: [i32; 3], b: [i32; 3]| match on {
        RideOn::Leave(onward) if b == end.pos => onward(a),
        _ => walks(a, b),
    };
    // spec-0139 §6: a leg that runs a race's course is ridden through its
    // checkpoints first. A ride that only carries the party off a vehicle it
    // sat in for another leg's act runs none.
    let course: &[crate::compiler::nav::race::CellBox] = match on {
        RideOn::Leave(_) => &[],
        RideOn::Foot(_) | RideOn::Aboard(_) => carries
            .steps
            .get(end.src_step)
            .and_then(Step::objective)
            .and_then(|o| carries.courses.get(o))
            .map_or(&[], Vec::as_slice),
    };
    let ride = crate::compiler::nav::vehicle::ride_of(
        leg, vi, v, start, &onward, end.pos, seat_act, course,
    )?;
    let seats = match on {
        // Aboard, the party is the one the boarding seated.
        RideOn::Aboard(seats) => seats,
        RideOn::Leave(_) => crate::compiler::nav::vehicle::PARTY_SEATS,
        RideOn::Foot(false) => crate::compiler::nav::vehicle::PARTY_SEATS,
        RideOn::Foot(true) => crate::compiler::nav::vehicle::boardable_seats(
            leg,
            carries.vehicles,
            vi,
            from.pos,
            &walks,
            end.pos,
            has_act.then_some(&acts_on as _),
        ),
    };
    Ok((ride, seats))
}

/// How a ride leg starts and what it ends in (spec-0135 §4, §5).
#[derive(Clone, Copy)]
enum RideOn<'a> {
    /// On foot: board the vehicle at its mark — counting the seats every
    /// vehicle boardable there carries (`DW1099`) when asked.
    Foot(bool),
    /// Aboard at the leg's start, the party the boarding seated (its seats).
    Aboard(u32),
    /// Aboard at the leg's start, and the leg is not the vehicle's: ride on
    /// to a leaving cell from which the rest of the leg goes on (`onward`).
    Leave(&'a dyn Fn([i32; 3]) -> bool),
}

/// **What a leg's act is done on, where a rider can do it from the seat**
/// (spec-0135 §5): the box the act is aimed at and the reach it is judged at.
/// A container a `collect` opens is a block used at the block reach; a
/// `talk-to`'s NPC is a body clicked at the entity reach. A press — an
/// `interact`, a click trigger, a `collect` got by a use on a body — is no
/// box of this table: the one click question answers it from the rider's
/// eye ([`crate::compiler::click::PressReach::makes_from`]). Every other act
/// is done on foot: a fight takes the body where the fight goes, a drop is
/// picked up off the floor, a gathered item (DSL v0.81) is got standing at
/// its anchor, a frame or a stand is taken from the stance its
/// own pass proved (`DW1037`), and a `reach-anchor` is entered, not reached
/// for.
fn seat_target(world: &World, step: &Step) -> Option<(BodyBox, f64)> {
    use crate::compiler::crosshair::{BLOCK_INTERACTION_REACH, INTERACTION_REACH};
    match step {
        Step::Collect {
            pos,
            dropped: None,
            gathered: false,
            ..
        } if !world.holder_stances.contains_key(pos) => {
            Some((BodyBox::block(*pos), BLOCK_INTERACTION_REACH))
        }
        Step::TalkTo { pos, .. } => Some((BodyBox::interaction(*pos), INTERACTION_REACH)),
        _ => None,
    }
}

/// `DW0311` for a leg declared ridden that its vehicle does not carry
/// (spec-0135 §4) — `aboard` when the party sat in it at the leg's start.
fn unridden(
    cur: &VisitedPos,
    next: &VisitedPos,
    v: &crate::compiler::nav::vehicle::VehiclePlan,
    miss: crate::compiler::nav::vehicle::RideMiss,
    aboard: bool,
    walks: bool,
) -> Failure {
    Failure {
        code: DW_CRITICAL_UNROUTABLE,
        message: if aboard {
            format!(
                "critical path: the party sits in `{}` (a {}) at {:?} after an act done from \
                 its seat, and that vehicle carries it no further toward {:?}: {}. Move the \
                 vehicle's `bounds` or build its medium through, so the ride goes on to a \
                 cell the next act is done from or a shore the party walks on from.",
                v.id,
                v.kind.token(),
                cur.pos,
                next.pos,
                miss.words(),
            )
        } else {
            format!(
                "critical path: the leg from {:?} to {:?} is declared ridden on `{}` \
                 (a {}, seated at {:?}), and that ride does not carry it: {}. {} Move \
                 the vehicle's mark or its `bounds`, build its medium through to the \
                 leg's end, or drop the objective's `ride` so the leg is walked.",
                cur.pos,
                next.pos,
                v.id,
                v.kind.token(),
                v.seat,
                miss.words(),
                if walks {
                    "The party can walk this leg; it is the ride that has no route."
                } else {
                    "The party cannot walk this leg either."
                },
            )
        },
    }
}

/// `DW1099`'s last arm: a ride the party has no walk around seats too few.
fn too_few_seats(
    from: &VisitedPos,
    end: &VisitedPos,
    v: &crate::compiler::nav::vehicle::VehiclePlan,
    seats: u32,
) -> Failure {
    Failure {
        code: crate::compiler::nav::vehicle::DW_VEHICLE_UNBOARDABLE,
        message: format!(
            "critical path: the party cannot walk from {:?} to {:?}, and the ride that carries \
             the leg — `{}`, a {} — and every other vehicle boardable there seat {seats} of the \
             party's {}: a required ride carries the whole party, and the engine never proves a \
             party split. Seat more vehicles there (a boat seats {}), or give the leg a walk.",
            from.pos,
            end.pos,
            v.id,
            v.kind.token(),
            crate::compiler::nav::vehicle::PARTY_SEATS,
            v.seats
        ),
    }
}

/// The link a performed `trigger` step stands for, and the cell the party
/// stands on to perform it from `from` — `None` when the step's trigger is no
/// link, or no stand cell of its volume is reachable from `from` (the press
/// then happens outside the box and carries nobody).
fn performed_link(
    world: &World,
    from: &VisitedPos,
    step: usize,
    region_events: &RegionEvents,
    ancestor: &(dyn Fn(usize, usize) -> bool + Sync),
    carries: &Carries<'_>,
) -> Result<Option<(usize, [i32; 3])>, Failure> {
    let Some(Step::Trigger {
        trigger_id,
        stand: None,
        ..
    }) = carries.steps.get(step)
    else {
        return Ok(None);
    };
    if carries.links.iter().all(|l| &l.trigger_id != trigger_id) {
        return Ok(None);
    }
    let st = world.walked_leg_region_state(region_events, ancestor, from.src_step, step);
    let owned;
    let leg: &World = if st.is_empty() {
        world
    } else {
        owned = world.with_region_state(&st);
        &owned
    };
    let start = LegStart::of(world, leg, region_events, ancestor, from, step, false);
    for (li, l) in carries.links.iter().enumerate() {
        if &l.trigger_id != trigger_id {
            continue;
        }
        let cands = stand_cells(leg, l, carries.presses);
        let Some(stand) = nearest_stand(leg, &start, &cands) else {
            continue;
        };
        if !to_standable(world, &st, l) {
            return Err(Failure {
                code: crate::compiler::plan::DW_TELEPORT_LINK,
                message: format!(
                    "link `{}` (the `teleport` at `{}`) is performed by the path from {stand:?}, \
                     inside its volume {}, and puts the party on {:?}, which is not a cell a body \
                     stands on at the teleport's tick {} — a route position is a cell a body \
                     stands on, and a link onto air is a drop. Fault: `to` not standable. \
                     Remedy: move `to` off the volume and onto footing, or lay the floor at an \
                     earlier tick of the same root.",
                    l.trigger_id,
                    l.path,
                    l.box_words(),
                    l.to,
                    l.tick
                ),
            });
        }
        return Ok(Some((li, stand)));
    }
    Ok(None)
}

/// **Whether trigger step `step`, a press the path made before, is made again
/// from where the path left the party**: the one click question
/// ([`crate::compiler::click::PressReach::makes`]) asked from `from` itself, in
/// the world the leg would be walked in.
fn held_press(
    world: &World,
    from: &VisitedPos,
    step: usize,
    region_events: &RegionEvents,
    ancestor: &(dyn Fn(usize, usize) -> bool + Sync),
    carries: &Carries<'_>,
) -> bool {
    let Some(Step::Trigger {
        trigger_id,
        stand: None,
        ..
    }) = carries.steps.get(step)
    else {
        return false;
    };
    let again = carries.steps[..step]
        .iter()
        .any(|s| s.trigger() == Some(trigger_id.as_str()));
    if !again {
        return false;
    }
    let st = world.walked_leg_region_state(region_events, ancestor, from.src_step, step);
    let owned;
    let leg: &World = if st.is_empty() {
        world
    } else {
        owned = world.with_region_state(&st);
        &owned
    };
    carries.presses.reach(leg).makes(step, from.pos) == Some(true)
}

/// **Where the party stands to perform trigger step `step` without completing
/// anything out of turn** (`DW0311`): `Some(cell)` when the step keeps out of a
/// completion volume within a reach of its target, `None` when it keeps out of
/// none there (the walk then ends where it always has), and a refusal when no
/// cell outside every such volume performs it.
///
/// A candidate is a cell a body stands in on this leg's world — which already
/// keeps it outside every volume by the selector's hitbox rule
/// ([`World::standable_fp`]) — from which the step completes: a click by the
/// one click question ([`crate::compiler::click::PressReach`], which holds the
/// sight), anything else by [`Step::completes_from`] with the target in sight
/// ([`sees_body`]) — that no body on the path stands in (an NPC's
/// station, the target itself), and that the leg's start walks to. The one
/// nearest the target wins, then the shorter walk, then cell order (ADR-0006).
/// A trigger that already has its stand (a link, or a stance this proof chose
/// on an earlier pass) is left as it is.
fn keep_out_stance(
    world: &World,
    from: &VisitedPos,
    step: usize,
    region_events: &RegionEvents,
    ancestor: &(dyn Fn(usize, usize) -> bool + Sync),
    carries: &Carries<'_>,
) -> Result<Option<[i32; 3]>, Failure> {
    use crate::compiler::crosshair::{BLOCK_INTERACTION_REACH, INTERACTION_REACH};
    let Some(
        s @ Step::Trigger {
            trigger_id,
            on,
            pos,
            range,
            block,
            stand: None,
            ..
        },
    ) = carries.steps.get(step)
    else {
        return Ok(None);
    };
    if s.pos().is_none() {
        return Ok(None);
    }
    let keep = region_events.keep_out_at(step);
    let reach = match (*on, range) {
        ("approach", Some(r)) => f64::from(*r),
        ("step", _) => crate::compiler::plan::STEP_REACH,
        _ if block.is_some() => BLOCK_INTERACTION_REACH,
        _ => INTERACTION_REACH,
    };
    let r = reach.ceil() as i32 + 1;
    let near: Vec<&crate::compiler::reach::KeepOut> = keep
        .iter()
        .filter(|k| {
            let (lo, hi) = k.bounds();
            (0..3).all(|i| lo[i] - r <= pos[i] && pos[i] <= hi[i] + r)
        })
        .collect();
    if near.is_empty() {
        return Ok(None);
    }
    let st = world.walked_leg_region_state(region_events, ancestor, from.src_step, step);
    let owned;
    let leg: &World = if st.is_empty() {
        world
    } else {
        owned = world.with_region_state(&st);
        &owned
    };
    let start = LegStart::of(world, leg, region_events, ancestor, from, step, false);
    if start.floor().is_none() {
        // The leg's own start does not stand: the walk proof refuses that leg in
        // its own words.
        return Ok(None);
    }
    let presses = carries.presses.reach(leg);
    // The cells a body stands in on this path — every NPC's station a
    // `talk-to` walks to, and the trigger's own target. The world model holds
    // no entity, and a stance on one is a cell the party cannot get into.
    let bodies: BTreeSet<[i32; 3]> = carries
        .steps
        .iter()
        .filter_map(|x| match x {
            Step::TalkTo { pos, .. } => Some(*pos),
            _ => None,
        })
        .chain(std::iter::once(*pos))
        .collect();
    let mut best: Option<(i64, usize, [i32; 3])> = None;
    for x in pos[0] - r..=pos[0] + r {
        for y in pos[1] - r..=pos[1] + r {
            for z in pos[2] - r..=pos[2] + r {
                let c = [x, y, z];
                if !leg.walk_stands(c)
                    || !presses.completes_from(carries.steps, step, c)
                    || bodies.contains(&c)
                {
                    continue;
                }
                // A click's sight is the click question's own; a shot keeps
                // the line its own proof reads.
                let seen = match *on {
                    "approach" | "step" => true,
                    _ if presses.makes(step, c).is_some() => true,
                    _ if block.is_some() => sees_body(leg, c, &BodyBox::block(*pos)),
                    _ => sees_body(leg, c, &BodyBox::interaction(*pos)),
                };
                if !seen {
                    continue;
                }
                let d2: i64 = (0..3).map(|i| i64::from(c[i] - pos[i]).pow(2)).sum();
                if best.is_some_and(|(bd, _, _)| bd < d2) {
                    continue;
                }
                let Some(route) = start.route(leg, c) else {
                    continue;
                };
                let key = (d2, route.len(), c);
                if best.is_none_or(|b| key < b) {
                    best = Some(key);
                }
            }
        }
    }
    match best {
        Some((_, _, c)) => Ok(Some(c)),
        None => Err(Failure {
            code: DW_CRITICAL_UNROUTABLE,
            message: format!(
                "critical path: trigger `{trigger_id}` at {pos:?} is performed beside {what}, \
                 and no cell the party can walk to performs it from outside that volume, so \
                 the path the proof walks is not the path the party plays. Move the trigger or \
                 the other act's anchor apart, shrink the objective's `radius` or the trigger's \
                 `range`, or arm it after the trigger is performed; do NOT reorder the path to \
                 dodge the proof.",
                what = keep_out_what(&near.iter().map(|k| k.act.as_str()).collect::<Vec<_>>()),
            ),
        }),
    }
}

/// The message for a leg no walk and no link carries (spec-0083 §3.1, §3.4):
/// under `DW0311` a gather over the leg's start is named with the remedy that
/// makes it a link; under any code of the leg family, every link considered on
/// the leg is named with why it did not carry.
fn widen_unroutable(
    e: Failure,
    from: &VisitedPos,
    end: &VisitedPos,
    carries: &Carries<'_>,
    misses: &BTreeMap<usize, LinkMiss>,
) -> Failure {
    let considered: Vec<String> = carries
        .links
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let why = if !carries.live_at(end.src_step).contains(&i) {
                "shut at this step — its trigger's gate or the teleport's `when` does not hold \
                 under what the path holds here"
            } else {
                match misses.get(&i) {
                    Some(LinkMiss::Unreachable) => {
                        "its volume holds a stand cell and the leg's start cannot walk to one"
                    }
                    Some(LinkMiss::NoOnward) => "the party lands at its `to` and cannot walk on",
                    None => "not tried",
                }
            };
            format!("`{}` (`{}`): {why}", l.trigger_id, l.path)
        })
        .collect();
    if e.code == DW_CRITICAL_UNROUTABLE
        && let Some(g) = carries.gathers.iter().find(|g| g.contains(from.pos))
    {
        return Failure {
            code: DW_CRITICAL_UNROUTABLE,
            message: format!(
                "critical path: the party cannot walk from {:?} to {:?}, and the way the campaign \
                 means is the `teleport` at `{}` — its volume holds the leg's start, and it \
                 carries whoever is inside to {:?}. It fires from {}, a root the party cannot \
                 fire again: the first body through it travels and the rest of the party is left \
                 behind, so the proof does not lean on it. Host the same `teleport` in a \
                 `triggers[]` entry of kind `use`, `strike` or `approach` declared \
                 `\"once\": false`, whose volume holds a cell a body presses it from — a link a \
                 straggler can take again.{}",
                from.pos,
                end.pos,
                g.path,
                g.to,
                g.root,
                if considered.is_empty() {
                    String::new()
                } else {
                    format!(" Links considered on this leg: {}.", considered.join("; "))
                }
            ),
        };
    }
    if considered.is_empty() {
        return e;
    }
    Failure {
        code: e.code,
        message: format!(
            "{} Links considered on this leg, none of which carries it: {}.",
            e.message,
            considered.join("; ")
        ),
    }
}

/// **The walk proof, with links** (spec-0083 §3.4): every leg of `positions`
/// is walked; a leg whose walk fails is retried through the links live at its
/// end; a performed `trigger` step whose trigger is a link the party stands in
/// carries it. Returns the binding (always), and the links taken beside the
/// verdict — keyed by the step indices of the path judged — so the build can
/// splice them into the one path every consumer reads.
pub(in crate::compiler::nav) fn route_with_links(
    world: &World,
    positions: &[VisitedPos],
    region_events: &RegionEvents,
    ancestor: &(dyn Fn(usize, usize) -> bool + Sync),
    carries: &Carries<'_>,
) -> (
    RouteBinding,
    Result<crate::compiler::plan::LinkTakes, Failure>,
) {
    // The leg count is the population, stated before any leg is judged — the
    // visited positions minus one, plus the legs a taken link adds — so a
    // refusal prints the same denominator a pass does.
    let mut b = RouteBinding {
        legs: positions.len().saturating_sub(1),
        links: carries.links.len(),
        gathers: carries.gathers.len(),
        ..RouteBinding::default()
    };
    let mut takes = crate::compiler::plan::LinkTakes::default();
    let mut live: BTreeSet<usize> = BTreeSet::new();
    let mut taken: BTreeSet<String> = BTreeSet::new();
    let Some(first) = positions.first() else {
        return (b, Ok(takes));
    };
    // Each leg from one position of the path to the next, walked: what the
    // loop below asks wherever the path left the party where it says. Judged
    // side by side, over the same world; a leg the party comes to from
    // elsewhere, or whose end the proof moves, is judged where it is met.
    let direct: Vec<Option<Result<(), Failure>>> = {
        let pairs: Vec<&[VisitedPos]> = positions.windows(2).collect();
        crate::par::map(&pairs, |pair| {
            let carried = matches!(
                carries.steps.get(pair[1].src_step),
                Some(Step::Trigger { trigger_id, .. })
                    if carries.links.iter().any(|l| &l.trigger_id == trigger_id)
            );
            (!pair[1].transport_before && !pair[1].held && !carried)
                .then(|| judge_leg(world, pair, region_events, ancestor))
        })
    };
    let mut cur = *first;
    let mut result = Ok(());
    // The vehicle the party sits in at `cur`, and the seats its boarding
    // counted, after a ride that stayed aboard for its act (spec-0135 §5).
    let mut aboard: Option<(usize, u32)> = None;
    for (at, next) in positions[1..].iter().enumerate() {
        live.extend(carries.live_at(next.src_step).iter().copied());
        if next.transport_before {
            // A teleport unseats a rider (the record §5); a ride already in
            // the path says where it leaves the party.
            aboard = None;
            if next.by_link {
                b.carried += 1;
                if let Some(Step::Trigger { trigger_id, .. }) = carries.steps.get(next.src_step) {
                    taken.insert(format!("{trigger_id}{:?}", next.pos));
                }
            } else if next.by_loop && carries.ridden_into(next.src_step) {
                b.ridden += 1;
            } else if next.by_loop {
                b.looped += 1;
            } else {
                b.crossings += 1;
            }
            cur = *next;
            continue;
        }
        // Aboard after an act done from the seat (spec-0135 §5): a leg ridden
        // on the same vehicle goes on from where the party sits; any other
        // leg starts with a ride on to a leaving cell, from which the rest of
        // it is judged as every leg is.
        if let Some((vi, seated)) = aboard.take() {
            // A lapse walks nowhere (spec-0133 §8): the party waits where it
            // sits, aboard, and the step's wait is that seat — not the cell
            // the act before it named, which a rider acting from the seat
            // never stood in.
            if matches!(carries.steps.get(next.src_step), Some(Step::Expire { .. })) {
                aboard = Some((vi, seated));
                b.legs += 1;
                b.ridden += 1;
                takes.aboard.insert(next.src_step, vi);
                if cur.pos != next.pos {
                    takes.stood.insert(next.src_step, cur.pos);
                }
                cur = VisitedPos {
                    pos: cur.pos,
                    ..*next
                };
                continue;
            }
            if carries.declared_ride(next.src_step) == Some(vi) {
                match ride_leg(
                    world,
                    &cur,
                    next,
                    region_events,
                    ancestor,
                    carries,
                    vi,
                    RideOn::Aboard(seated),
                ) {
                    Ok((ride, seats)) => {
                        b.legs += 1;
                        b.ridden += 1;
                        if ride.stays {
                            aboard = Some((vi, seats));
                            cur = VisitedPos {
                                pos: ride.leave,
                                ..*next
                            };
                        } else {
                            b.legs += 1;
                            b.walked += 1;
                            cur = *next;
                        }
                        takes.rides.insert(next.src_step, ride);
                        continue;
                    }
                    Err(miss) => {
                        result = Err(unridden(
                            &cur,
                            next,
                            &carries.vehicles[vi],
                            miss,
                            true,
                            false,
                        ));
                        break;
                    }
                }
            }
            // Off the vehicle, toward whatever the leg needs next: the walk
            // to its end, or the boarding of the vehicle it is declared
            // ridden on.
            let onward = |l: [i32; 3]| {
                let at = VisitedPos {
                    pos: l,
                    transport_before: false,
                    talk_to: false,
                    by_link: false,
                    by_loop: false,
                    ..*next
                };
                match carries.declared_ride(next.src_step) {
                    Some(w) => ride_leg(
                        world,
                        &at,
                        next,
                        region_events,
                        ancestor,
                        carries,
                        w,
                        RideOn::Foot(false),
                    )
                    .is_ok(),
                    None => judge_leg(world, &[at, *next], region_events, ancestor).is_ok(),
                }
            };
            let off = ride_leg(
                world,
                &cur,
                next,
                region_events,
                ancestor,
                carries,
                vi,
                RideOn::Leave(&onward),
            )
            // No leaving cell goes on by a walk alone: leave nearest the
            // leg's end, and let the leg's own proof judge the rest — links
            // and all — and name what it lacks.
            .or_else(|_| {
                ride_leg(
                    world,
                    &cur,
                    next,
                    region_events,
                    ancestor,
                    carries,
                    vi,
                    RideOn::Leave(&|_| true),
                )
            });
            match off {
                Ok((ride, _)) => {
                    b.legs += 1;
                    b.ridden += 1;
                    cur = VisitedPos {
                        pos: ride.leave,
                        transport_before: false,
                        talk_to: false,
                        by_link: false,
                        by_loop: false,
                        ..*next
                    };
                    takes.leaves.insert(next.src_step, ride);
                }
                Err(miss) => {
                    result = Err(unridden(
                        &cur,
                        next,
                        &carries.vehicles[vi],
                        miss,
                        true,
                        false,
                    ));
                    break;
                }
            }
        }
        // A press made from where the path left the party, as this proof found
        // on an earlier pass: nobody walks to it.
        if next.held {
            b.held += 1;
            cur = *next;
            continue;
        }
        // A trigger the path performs that is a link the party can stand in:
        // the leg into it ends at the stand cell, and the party goes on from
        // `to` (spec-0083 §3.4, last sentence).
        match performed_link(world, &cur, next.src_step, region_events, ancestor, carries) {
            Err(e) => {
                result = Err(e);
                break;
            }
            Ok(Some((li, stand))) => {
                let l = &carries.links[li];
                let stand_vp = VisitedPos {
                    pos: stand,
                    ..*next
                };
                if let Err(e) = judge_leg(world, &[cur, stand_vp], region_events, ancestor) {
                    result = Err(e);
                    break;
                }
                // `cur → trigger` became `cur → stand`, `stand → to`.
                b.legs += 1;
                b.walked += 1;
                b.carried += 1;
                taken.insert(format!("{}{:?}", l.trigger_id, l.to));
                takes.performed.insert(next.src_step, (li, stand));
                // The next leg starts here; whether a leg is a ride is read off
                // its END, so this start marks nothing.
                cur = VisitedPos {
                    pos: l.to,
                    transport_before: false,
                    talk_to: false,
                    src_step: next.src_step,
                    by_link: true,
                    by_loop: false,
                    held: false,
                };
                continue;
            }
            Ok(None) => {}
        }
        // A trigger performed beside the completion volume of an objective that
        // is armed and not yet due: the party performs it from a cell outside
        // every such volume, chosen here and handed to the bot as its stand.
        match keep_out_stance(world, &cur, next.src_step, region_events, ancestor, carries) {
            Err(e) => {
                result = Err(e);
                break;
            }
            Ok(Some(cell)) => {
                let stood = VisitedPos { pos: cell, ..*next };
                if let Err(e) = judge_leg(world, &[cur, stood], region_events, ancestor) {
                    result = Err(e);
                    break;
                }
                b.walked += 1;
                takes.stood.insert(next.src_step, cell);
                cur = stood;
                continue;
            }
            Ok(None) => {}
        }
        let walked = match &direct[at] {
            Some(walked) if cur == positions[at] => walked.clone(),
            _ => judge_leg(world, &[cur, *next], region_events, ancestor),
        };
        // A leg the campaign declares ridden (spec-0135 §4): the proof routes
        // it through the vehicle's medium whether or not a walk crosses, and
        // refuses it when the vehicle does not carry it.
        if let Some(vi) = carries.declared_ride(next.src_step) {
            let v = &carries.vehicles[vi];
            match ride_leg(
                world,
                &cur,
                next,
                region_events,
                ancestor,
                carries,
                vi,
                // The seats a party boards here are asked only of a leg no
                // walk crosses (`DW1099`).
                RideOn::Foot(walked.is_err()),
            ) {
                Ok((_, seats))
                    if walked.is_err() && seats < crate::compiler::nav::vehicle::PARTY_SEATS =>
                {
                    result = Err(too_few_seats(&cur, next, v, seats));
                    break;
                }
                Ok((ride, seats)) => {
                    b.ridden += 1;
                    if ride.stays {
                        // Board, ride, and the act from the seat.
                        b.legs += 1;
                        b.walked += 1;
                        aboard = Some((vi, seats));
                        cur = VisitedPos {
                            pos: ride.leave,
                            ..*next
                        };
                    } else {
                        b.legs += 2;
                        b.walked += 2;
                        cur = *next;
                    }
                    takes.rides.insert(next.src_step, ride);
                    continue;
                }
                // A vehicle out of its medium or its bounds is refused as that
                // (`DW1097`, `DW1099`) by the proofs over the class, which run
                // on every build; the leg is judged here as the walk it is.
                Err(crate::compiler::nav::vehicle::RideMiss::Unseated) => {}
                Err(miss) => {
                    result = Err(unridden(&cur, next, v, miss, false, walked.is_ok()));
                    break;
                }
            }
        }
        let Err(e) = walked else {
            b.walked += 1;
            cur = *next;
            continue;
        };
        let mut used = Vec::new();
        let mut misses = BTreeMap::new();
        let mut faults = Vec::new();
        if decompose(
            world,
            &cur,
            next,
            cur.src_step,
            region_events,
            ancestor,
            carries,
            &mut used,
            &mut misses,
            &mut faults,
        ) {
            b.legs += 2 * used.len();
            b.walked += 1 + used.len();
            b.carried += used.len();
            for (li, _) in &used {
                let l = &carries.links[*li];
                taken.insert(format!("{}{:?}", l.trigger_id, l.to));
            }
            takes.spliced.insert(next.src_step, used);
            cur = *next;
            continue;
        }
        // A press made again that no walk leads to, and that the party reaches
        // from where the path left it — lying where a floor opened round it.
        if held_press(world, &cur, next.src_step, region_events, ancestor, carries) {
            b.held += 1;
            takes.stood.insert(next.src_step, cur.pos);
            takes.held.insert(next.src_step);
            cur = VisitedPos {
                pos: cur.pos,
                ..*next
            };
            continue;
        }
        // The climb counterfactual, through the links (spec-0099): a leg whose
        // walk the unheld-climb credit alone cannot mend (`judge_leg` asked that)
        // may still be one the credit mends once the party is carried part of the
        // way — out of a sealed cabin, then up a ladder that is not there.
        if world.has_unheld_climbs() && e.code != DW_CLIMB_UNHELD {
            let credited = world.with_unheld_climbs();
            let (mut used2, mut misses2, mut faults2) = (Vec::new(), BTreeMap::new(), Vec::new());
            if decompose(
                &credited,
                &cur,
                next,
                cur.src_step,
                region_events,
                ancestor,
                carries,
                &mut used2,
                &mut misses2,
                &mut faults2,
            ) {
                let mut cells: Vec<[i32; 3]> = Vec::new();
                let mut at = cur.pos;
                let mut talk = false;
                let ends: Vec<([i32; 3], [i32; 3])> = used2
                    .iter()
                    .map(|(li, stand)| (*stand, carries.links[*li].to))
                    .collect();
                for (stand, to) in ends
                    .iter()
                    .copied()
                    .chain(std::iter::once((next.pos, next.pos)))
                {
                    if stand == next.pos {
                        talk = next.talk_to;
                    }
                    if let (Some(a), Some(b)) = (
                        credited.snap_endpoint(at, false),
                        credited.snap_endpoint(stand, talk),
                    ) && let Some(path) = credited.find_route(a, b)
                    {
                        cells.extend(path);
                    }
                    at = to;
                }
                result = Err(Failure {
                    code: DW_CLIMB_UNHELD,
                    message: format!(
                        "critical path: the party cannot get from {:?} to {:?}, walking or \
                         carried, and the way it would take climbs a climbable the world does \
                         not keep — {}. The game removes a ladder or a vine whose hold fails at \
                         the first shape update that reaches it, so the climb the piece shows is \
                         not there to take. Give it its hold — a full face on the block it hangs \
                         on — or route the forced path another way; do NOT move the objective \
                         to dodge the climb.",
                        cur.pos,
                        next.pos,
                        world.unheld_climbs_words(&cells),
                    ),
                });
                break;
            }
        }
        if let Some((li, why)) = faults.first() {
            let l = &carries.links[*li];
            result = Err(Failure {
                code: crate::compiler::plan::DW_TELEPORT_LINK,
                message: format!(
                    "critical path: the party cannot walk from {:?} to {:?}, and the only carry \
                     on that leg is link `{}` (the `teleport` at `{}`, volume {}, `to` {:?}), \
                     whose geometry does not hold: {why}.",
                    cur.pos,
                    next.pos,
                    l.trigger_id,
                    l.path,
                    l.box_words(),
                    l.to
                ),
            });
            break;
        }
        result = Err(widen_unroutable(e, &cur, next, carries, &misses));
        break;
    }
    b.live = live.len().min(b.links);
    b.taken = taken.len();
    if let Err(e) = &result {
        debug_assert!(
            super::LINK_ROUTE_CODES.contains(&e.code.id()),
            "the walk proof with links refused under `{}`, which `LINK_ROUTE_CODES` does not \
             list: the links the route proof takes (`build/links-taken`) list what it raises",
            e.code
        );
    }
    (b, result.map(|()| takes))
}

/// Route every walked leg between consecutive visited positions with no link to
/// lean on — [`route_with_links`] over an empty carry record. The pure core the
/// unit tests drive over synthetic worlds.
#[cfg(test)]
pub(in crate::compiler::nav) fn route_visited(
    world: &World,
    positions: &[VisitedPos],
    region_events: &RegionEvents,
    ancestor: &(dyn Fn(usize, usize) -> bool + Sync),
) -> Result<(), Failure> {
    route_with_links(world, positions, region_events, ancestor, &Carries::none())
        .1
        .map(|_| ())
}

/// Judge ONE walked leg, `pair[0] → pair[1]`, over its causally-sealed world —
/// every refusal `DW0311` and its family give for a leg that does not route. A
/// `transport_before` leg is a ride and is not judged.
///
/// A refusal of a leg whose start a write has changed since the party came
/// there says so, and where the proof starts the body ([`LegStart::words`]).
pub(in crate::compiler::nav) fn judge_leg(
    world: &World,
    pair: &[VisitedPos],
    region_events: &RegionEvents,
    ancestor: &(dyn Fn(usize, usize) -> bool + Sync),
) -> Result<(), Failure> {
    let mut said = String::new();
    judge_leg_from(world, pair, region_events, ancestor, &mut said).map_err(|mut f| {
        f.message.push_str(&said);
        f
    })
}

/// [`judge_leg`], leaving in `said` what a refusal says of the leg's start.
fn judge_leg_from(
    world: &World,
    pair: &[VisitedPos],
    region_events: &RegionEvents,
    ancestor: &(dyn Fn(usize, usize) -> bool + Sync),
    said: &mut String,
) -> Result<(), Failure> {
    {
        let from = pair[0].pos;
        let to = pair[1].pos;
        if pair[1].transport_before {
            return Ok(()); // a carry: the player is moved, not walking
        }
        let st = world.walked_leg_region_state(
            region_events,
            ancestor,
            pair[0].src_step,
            pair[1].src_step,
        );
        let leg_world_owned;
        let leg_world: &World = if st.is_empty() {
            world
        } else {
            leg_world_owned = world.with_region_state(&st);
            &leg_world_owned
        };
        // Every counterfactual below is built when a refusal first asks it: a leg
        // that routes asks none. The unforced one: the
        // world as it would be if every fill laid by a skippable beat were credited
        // as ordinary floor, which is precisely the model this compiler ran before
        // forcedness reached the geometry. Built only for a leg that has such a fill
        // at all — every other campaign routes over the identical single world and
        // pays nothing. Its blame ledger is taken by value for the same reason.
        let unforced_regions = st.unforced_regions.clone();
        let has_unforced = !st.unforced.is_empty();
        // The loop counterfactual (spec-0086 §5.1): this leg with every holding
        // slab released. Built only for a leg that has one, so every campaign
        // without a loop routes over the identical single world.
        let held_regions = st.held_regions.clone();
        let released = LazyCell::new(|| {
            (!st.held.is_empty()).then(|| world.with_region_state(&st.released()))
        });
        let credited = LazyCell::new(|| {
            (!st.unforced.is_empty()).then(|| world.with_region_state(&st.as_if_forced()))
        });
        // The frame counterfactual (spec-0148 §5.3): this leg with every frame
        // lifted. Built only for a leg that has one, so every campaign without
        // a frame routes over the identical single world.
        let framed_regions = st.framed_regions.clone();
        let framed_fluid = st.framed_fluid.clone();
        let unframed = LazyCell::new(|| {
            (!st.framed.is_empty()).then(|| world.with_region_state(&st.without_frames()))
        });
        let sealed = &st.solid;
        let flooded = &st.flooded;
        // The lethal-free view of this same leg, built once and only when the
        // campaign declares a volume at all. Every failure below asks it first:
        // a leg that routes here and nowhere else failed *because of* lethality,
        // and saying which volume is a different fix from every other answer
        // this function gives.
        let open = LazyCell::new(|| {
            (leg_world.has_lethal() || leg_world.has_furniture())
                .then(|| leg_world.without_exclusions())
        });
        // The same leg as this compiler saw it before the world-load gate seals
        // were measured: every gate assumed open. Built once, and only for a
        // campaign whose world actually authors a gate shut — everyone else routes
        // over the identical single world and pays nothing.
        let ungated = LazyCell::new(|| {
            world.has_world_load_seals().then(|| {
                let st = world.leg_region_state_without_world_load(
                    region_events,
                    ancestor,
                    pair[0].src_step,
                    pair[1].src_step,
                );
                if st.is_empty() {
                    world.with_region_state(&RegionState::default())
                } else {
                    world.with_region_state(&st)
                }
            })
        });
        let lethal_snap_err = |at: [i32; 3], talk_to: bool| -> Option<Failure> {
            let open = open.as_ref()?;
            let cell = open.snap_endpoint(at, talk_to)?;
            let volumes = leg_world.lethal_volumes_over(&[cell]);
            let tables = leg_world.furniture_over(&[cell]);
            if volumes.is_empty() && !tables.is_empty() {
                return Some(Failure {
                    code: DW_LETHAL_ON_CRITICAL_PATH,
                    message: format!(
                        "critical path: the only footing within {SNAP_RADIUS} blocks of visited \
                         anchor {at:?} is ON furniture {names} — the piece that built it \
                         declares it a place a body stands beside and never on, so the party \
                         cannot be proven to stand where this objective is. Move the objective \
                         to the floor beside it, or move the furniture in the piece; do NOT \
                         delete the declaration to silence the proof.",
                        names = names_of(&tables),
                    ),
                });
            }
            let names = names_of(&volumes);
            let staged = world.staged_words(&volumes, region_events, pair[1].src_step, ancestor);
            Some(Failure {
                code: DW_LETHAL_ON_CRITICAL_PATH,
                message: format!(
                    "critical path: the only footing within {SNAP_RADIUS} blocks of visited \
                     anchor {at:?} lies INSIDE lethal volume(s) {names} — a player who reaches \
                     this objective is killed by standing where the objective is.{staged} Move \
                     the volume off the anchor, shrink its `extent`, or move the objective; do \
                     NOT delete the volume to silence the proof."
                ),
            })
        };
        // The gate counterfactual, in the same shape and for the same reason as the
        // lethal one: an anchor whose only footing is inside a gate region the world
        // authors shut needs to be told WHICH door, not sent to look for a wedged
        // prefab that is fine.
        let gate_snap_err = |at: [i32; 3], talk_to: bool| -> Option<Failure> {
            let ungated = ungated.as_ref()?;
            let cell = ungated.snap_endpoint(at, talk_to)?;
            let blamed = gate_blame(
                &world.gate_seals_over(&[cell]),
                region_events,
                ancestor,
                pair[1].src_step,
                leg_world,
            );
            Some(Failure {
                code: DW_GATE_NEVER_OPENED,
                message: format!(
                    "critical path: the only footing within {SNAP_RADIUS} blocks of visited \
                     anchor {at:?} is inside a gate region the placed world authors SHUT at \
                     world-load — {blamed}. The party can never stand where this objective is. \
                     Fire `open-gate` on that anchor from an objective the party is forced to \
                     complete before this one, or move the objective off the gate; do NOT delete \
                     the gate, and do NOT remove the anchor's fill block from the prefab to \
                     silence the proof."
                ),
            })
        };

        // The same move for the other premise that closes a leg while the geometry
        // reads open: a runtime fill of water or lava. Built once, and only for a
        // campaign that fills a region with a fluid at all — every other campaign
        // pays nothing and routes byte-identically.
        let dry = LazyCell::new(|| {
            leg_world
                .has_runtime_flood()
                .then(|| leg_world.without_runtime_flood())
        });
        let fluid_snap_err = |at: [i32; 3], talk_to: bool| -> Option<Failure> {
            let dry = dry.as_ref()?;
            let cell = dry.snap_endpoint(at, talk_to)?;
            let boxes = boxes_of(&leg_world.flood_regions_over(&[cell]));
            Some(Failure {
                code: DW_FLUID_FILL_ON_CRITICAL_PATH,
                message: format!(
                    "critical path: the only footing within {SNAP_RADIUS} blocks of visited \
                     anchor {at:?} is a cell a runtime region write fills with FLUID {boxes} — \
                     a body does not stand on water or lava, so the party arrives at this \
                     objective and sinks. Fill the box with a block that is floor, put the \
                     floor one cell below the fluid, or move the objective; do NOT silence \
                     this by filling with a solid you do not want in the world."
                ),
            })
        };
        // And the same blame move for the premise this family was missing: a solid
        // laid by a beat nobody has to play.
        let unforced_snap_err = |at: [i32; 3], talk_to: bool| -> Option<Failure> {
            let credited = credited.as_ref()?;
            let cell = credited.snap_endpoint(at, talk_to)?;
            let boxes = unforced_blame_over(&unforced_regions, &[cell]).join("; ");
            Some(Failure {
                code: DW_UNFORCED_FOOTING,
                message: format!(
                    "critical path: the only footing within {SNAP_RADIUS} blocks of visited \
                     anchor {at:?} is laid at runtime by a beat the party is NOT forced to play \
                     — {boxes}. A party that never plays that beat arrives at this objective \
                     and finds no ground to stand on. Fire the fill from an objective the party \
                     is FORCED to complete before this one, put the floor in the prefab, or move \
                     the objective; do NOT keep the beat optional and hope."
                ),
            })
        };
        // The keep-out counterfactual: this leg with the completion volumes of
        // the objectives armed on it lifted. A leg that routes there and nowhere
        // else can be walked only by completing one of them out of turn, and the
        // answer names which. Built only for a leg that keeps out of any.
        let unkept = LazyCell::new(|| {
            leg_world
                .has_keep_out()
                .then(|| leg_world.without_keep_out())
        });
        let keep_out_failure = |cells: &[[i32; 3]], what: &str| -> Failure {
            let inside = keep_out_what(
                &leg_world
                    .keep_out_over(cells)
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>(),
            );
            Failure {
                code: DW_CRITICAL_UNROUTABLE,
                message: format!(
                    "critical path: {what} lies inside {inside}, so the path the proof walks is \
                     not the path the party plays. Move the anchor of this step or of the other \
                     act so a body can get to this step without entering that volume, arm the \
                     objective later, shrink its `radius` or the trigger's `range`, or make the \
                     act that opens the trigger's gate perform the trigger's effects itself; do \
                     NOT reorder the path to dodge the proof."
                ),
            }
        };
        let keep_out_snap_err = |at: [i32; 3], talk_to: bool| -> Option<Failure> {
            let cell = unkept.as_ref()?.snap_endpoint(at, talk_to)?;
            Some(keep_out_failure(
                &[cell],
                &format!("the only footing within {SNAP_RADIUS} blocks of visited anchor {at:?}"),
            ))
        };
        let starts = LegStart::of(
            world,
            leg_world,
            region_events,
            ancestor,
            &pair[0],
            pair[1].src_step,
            false,
        );
        *said = starts.words();
        let start = match starts.floor() {
            Some(c) => c,
            None => {
                if let Some(e) = keep_out_snap_err(from, false) {
                    return Err(e);
                }
                if let Some(e) = lethal_snap_err(from, false) {
                    return Err(e);
                }
                if let Some(stood) = starts.stood() {
                    return Err(Failure {
                        code: DW_CRITICAL_UNROUTABLE,
                        message: format!(
                            "critical path: the party cannot set off from {stood:?} to {to:?}. \
                             Leave the body a way out of what the write lays there, make the \
                             write after the party has left the cell, or carry the party off it \
                             in the same act."
                        ),
                    });
                }
                if let Some(e) = fluid_snap_err(from, false) {
                    return Err(e);
                }
                if let Some(e) = unforced_snap_err(from, false) {
                    return Err(e);
                }
                if let Some(e) = gate_snap_err(from, false) {
                    return Err(e);
                }
                if starts.in_doubt() {
                    return Err(Failure {
                        code: DW_CRITICAL_UNROUTABLE,
                        message: format!(
                            "critical path: no floor within {SNAP_RADIUS} blocks of visited \
                             anchor {from:?} is certain on the leg to {to:?}."
                        ),
                    });
                }
                return Err(Failure {
                    code: DW_CRITICAL_UNROUTABLE,
                    message: format!(
                        "critical path: no standable floor within {SNAP_RADIUS} blocks of visited \
                         anchor {from:?} — a player-visited anchor sits walled in or over void. \
                         Fix the prefab so this anchor sits on/next to reachable floor; if the \
                         prefab looks correct, this is an assembly/toolchain defect — escalate \
                         rather than move the anchor into a wall"
                    ),
                });
            }
        };
        let goal = match leg_world.snap_endpoint(to, pair[1].talk_to) {
            Some(c) => c,
            None => {
                if let Some(e) = keep_out_snap_err(to, pair[1].talk_to) {
                    return Err(e);
                }
                if let Some(e) = lethal_snap_err(to, pair[1].talk_to) {
                    return Err(e);
                }
                if let Some(e) = fluid_snap_err(to, pair[1].talk_to) {
                    return Err(e);
                }
                if let Some(e) = unforced_snap_err(to, pair[1].talk_to) {
                    return Err(e);
                }
                if let Some(e) = gate_snap_err(to, pair[1].talk_to) {
                    return Err(e);
                }
                return Err(Failure {
                    code: DW_CRITICAL_UNROUTABLE,
                    message: format!(
                        "critical path: no standable floor within {SNAP_RADIUS} blocks of visited \
                         anchor {to:?} — a player-visited anchor sits walled in or over void (a \
                         talk-to NPC needs a dry standable cell beside it, within interaction \
                         range and clear of water). Fix the prefab so this anchor sits on/next to \
                         reachable floor; if the prefab looks correct, this is an \
                         assembly/toolchain defect — escalate rather than move it into a wall"
                    ),
                });
            }
        };
        if starts.route(leg_world, goal).is_none() {
            // An armed objective first: the most specific answer there is — the
            // geometry and every premise carry the party, and only the order
            // the path walks its objectives in does not.
            if let Some(free) = unkept.as_ref()
                && let Some(cells) = starts.route(free, goal)
            {
                return Err(keep_out_failure(
                    &cells,
                    &format!(
                        "the only route from {from:?} (floor {start:?}) to {to:?} (floor {goal:?})"
                    ),
                ));
            }
            // A holding loop first (spec-0086 §5.1): when the leg routes with the
            // slab released and not with it held, the corridor is endless for
            // this party here, and the remedy is a release, never a walk.
            if let Some(free) = released.as_ref()
                && let (Some(s2), Some(g2)) = (
                    free.snap_endpoint(from, false),
                    free.snap_endpoint(to, pair[1].talk_to),
                )
                && let Some(cells) = free.find_route(s2, g2)
            {
                let held = held_blame_over(&held_regions, &cells).join("; ");
                return Err(Failure {
                    code: DW_CRITICAL_UNROUTABLE,
                    message: format!(
                        "critical path: the only route from {from:?} (floor {start:?}) to \
                         {to:?} (floor {goal:?}) crosses {held}. A body that enters a holding \
                         slab is returned to the approach on every crossing, so the party never \
                         reaches the far side while the loop holds, and nothing the forced path \
                         performs before this leg releases it. Release the loop before this leg \
                         — set the flag its gate forbids, or raise the count it reads — from an \
                         objective the party is forced to complete first, or route the forced \
                         path so it does not cross the slab while the loop holds."
                    ),
                });
            }
            // A frame (spec-0148 §5.3): when the leg routes with the frames
            // lifted and not with them, the way needs cells a write may wall or
            // take the floor from at any time, and no proof walks a frame.
            if let Some(free) = unframed.as_ref()
                && let (Some(s2), Some(g2)) = (
                    free.snap_endpoint(from, false),
                    free.snap_endpoint(to, pair[1].talk_to),
                )
                && let Some(cells) = free.find_route(s2, g2)
            {
                let frames = frame_blame_over(&framed_regions, &cells).join("; ");
                if frames.is_empty()
                    && let Some((wet, source)) = doubtful_water_over(
                        leg_world,
                        free,
                        &cells,
                        &framed_fluid,
                        &region_events.frames,
                        &framed_regions,
                    )
                {
                    return Err(Failure {
                        code: DW_CRITICAL_UNROUTABLE,
                        message: format!(
                            "critical path: the only route from {from:?} (floor {start:?}) to \
                             {to:?} (floor {goal:?}) passes {wet:?}, which may be under water \
                             again: {source}, and a cell that may hold water or not is neither \
                             floor nor water to swim. Clear the water at that block too, lay a dry \
                             block that stays there in its place before this leg, or give it a \
                             support nothing takes away."
                        ),
                    });
                }
                return Err(Failure {
                    code: DW_CRITICAL_UNROUTABLE,
                    message: format!(
                        "critical path: the only route from {from:?} (floor {start:?}) to \
                         {to:?} (floor {goal:?}) crosses {frames}. A frame is never a way: a \
                         write inside it may wall a cell or take its floor at any time, so no \
                         proof walks through it or stands on it. Route the forced path around \
                         the frame, shrink the frame off the way, or name the write's place \
                         (`{{{{pos:…}}}}`, `{{{{box:…}}}}`) so the line is read exactly and \
                         dated by a `run` the party cannot skip."
                    ),
                });
            }
            // Lethality first: it is the strictly more specific answer, and the
            // generic one below would send the author to fix open geometry.
            if let Some(open) = open.as_ref()
                && let (Some(s2), Some(g2)) = (
                    open.snap_endpoint(from, false),
                    open.snap_endpoint(to, pair[1].talk_to),
                )
                && let Some(cells) = open.find_route(s2, g2)
            {
                let volumes = leg_world.lethal_volumes_over(&cells);
                let tables = leg_world.furniture_over(&cells);
                if volumes.is_empty() && !tables.is_empty() {
                    return Err(furniture_route_failure(
                        "critical path",
                        &format!("{from:?} (floor {start:?})"),
                        &format!("{to:?} (floor {goal:?})"),
                        &tables,
                    ));
                }
                let names = names_of(&volumes);
                let staged =
                    world.staged_words(&volumes, region_events, pair[1].src_step, ancestor);
                return Err(Failure {
                    code: DW_LETHAL_ON_CRITICAL_PATH,
                    message: format!(
                        "critical path: the only route from {from:?} (floor {start:?}) to \
                         {to:?} (floor {goal:?}) runs THROUGH lethal volume(s) {names} — the \
                         party cannot reach this objective without dying on the way. The \
                         geometry is walkable; the volume is what closes it.{staged} Move or \
                         shrink the volume, give the party a route around it, or — for a volume \
                         live from a story stage — move the beat that arms it after this leg; \
                         do NOT delete the volume to silence the proof."
                    ),
                });
            }
            // Then the fluid fill, for the same reason and with the same shape: the
            // route the author believes in exists, and what closed it is a box they
            // filled with water or lava. Asked after lethality only because a
            // campaign that has both wants the answer that kills the party told
            // first; the two are otherwise independent.
            if let Some(dry) = dry.as_ref()
                && let (Some(s2), Some(g2)) = (
                    dry.snap_endpoint(from, false),
                    dry.snap_endpoint(to, pair[1].talk_to),
                )
                && let Some(cells) = dry.find_route(s2, g2)
            {
                let boxes = boxes_of(&leg_world.flood_regions_over(&cells));
                return Err(Failure {
                    code: DW_FLUID_FILL_ON_CRITICAL_PATH,
                    message: format!(
                        "critical path: the only route from {from:?} (floor {start:?}) to \
                         {to:?} (floor {goal:?}) needs footing inside FLUID-filled region(s) \
                         {boxes} — a runtime write fills that box with water or lava, and a \
                         body walks on neither. The geometry would carry the party if the box \
                         held a block; the fluid is what closes it. Fill with a block that is \
                         floor, drop the walkable surface to the cell below the fluid, or route \
                         the forced path around the box; do NOT swap in a solid you do not want \
                         in the world just to get green."
                    ),
                });
            }
            // Then the unforced fill, for the same reason and in the same shape: the
            // route the author believes in exists, and what closed it is that its
            // floor is laid by a beat the party can walk past. Asked before the gate
            // counterfactual because it is the more specific answer — a gate the
            // campaign never opens is about a door, this is about who has to press
            // it — and because an unforced fill over a gate region would otherwise
            // be reported as a missing `open-gate` the author has already written.
            if let Some(credited) = credited.as_ref()
                && let (Some(s2), Some(g2)) = (
                    credited.snap_endpoint(from, false),
                    credited.snap_endpoint(to, pair[1].talk_to),
                )
                && let Some(cells) = credited.find_route(s2, g2)
            {
                let boxes = unforced_blame_over(&unforced_regions, &cells).join("; ");
                return Err(Failure {
                    code: DW_UNFORCED_FOOTING,
                    message: format!(
                        "critical path: the only route from {from:?} (floor {start:?}) to \
                         {to:?} (floor {goal:?}) needs footing laid at runtime by a beat the \
                         party is NOT forced to play — {boxes}. The geometry would carry the \
                         party if that beat always fired; it does not, so a party that skips it \
                         is stranded here. The fill still SEALS for the proof — an unforced \
                         write may make a region impassable — it just may not be stood on. \
                         Move the fill onto an objective the party is FORCED to complete before \
                         this leg, build the floor into the prefab, or route the forced path \
                         around the box; do NOT leave the path depending on a beat that can be \
                         skipped."
                    ),
                });
            }
            // Then the gate counterfactual: the identical world as it would be if
            // every gate the placed prefabs author shut had been born open — which
            // is precisely the model this compiler used to ship. A leg that routes
            // there and nowhere else failed *because of a door*, and the repair is
            // a missing `open-gate` on a name, not a hunt through the geometry.
            if let Some(ungated) = ungated.as_ref()
                && let (Some(s2), Some(g2)) = (
                    ungated.snap_endpoint(from, false),
                    ungated.snap_endpoint(to, pair[1].talk_to),
                )
                && let Some(cells) = ungated.find_route(s2, g2)
            {
                let blamed = gate_blame(
                    &world.gate_seals_over(&cells),
                    region_events,
                    ancestor,
                    pair[1].src_step,
                    leg_world,
                );
                return Err(Failure {
                    code: DW_GATE_NEVER_OPENED,
                    message: format!(
                        "critical path: the only route from {from:?} (floor {start:?}) to \
                         {to:?} (floor {goal:?}) runs THROUGH a gate the placed world authors \
                         SHUT at world-load — {blamed}. The geometry is walkable and the prefab \
                         is right; the door is what closes it, and the party has no way to open \
                         it before they must be on the far side. Fire `open-gate` on that anchor \
                         from an objective the party is FORCED to complete before this leg, or \
                         route the forced path so it does not cross the gate. Do NOT delete the \
                         gate, and do NOT strip the anchor's fill block out of the prefab to \
                         silence the proof."
                    ),
                });
            }
            // Then the climb counterfactual (spec-0099): the same leg with every
            // climbable the world does NOT keep credited as if it hung there. A leg
            // that routes there and nowhere else is closed by a ladder or a vine
            // with nothing to hang on — the author can see it in the piece, and
            // the game removes it at the first shape update. The repair is its
            // hold, never the route.
            if leg_world.has_unheld_climbs() {
                let credited = leg_world.with_unheld_climbs();
                if let (Some(s2), Some(g2)) = (
                    credited.snap_endpoint(from, false),
                    credited.snap_endpoint(to, pair[1].talk_to),
                ) && let Some(cells) = credited.find_route(s2, g2)
                {
                    let named = leg_world.unheld_climbs_words(&cells);
                    return Err(Failure {
                        code: DW_CLIMB_UNHELD,
                        message: format!(
                            "critical path: the only route from {from:?} (floor {start:?}) to \
                             {to:?} (floor {goal:?}) climbs a climbable the world does not keep \
                             — {named}. The game removes a ladder or a vine whose hold fails at \
                             the first shape update that reaches it, so the climb the piece shows \
                             is not there to take. Give it its hold — a full face on the block \
                             it hangs on — or route the forced path another way; do NOT move the \
                             objective to dodge the climb."
                        ),
                    });
                }
            }
            // A leg the fluid did not *uniquely* close is still a leg a fluid may
            // have walled: `DW0544` fires only when the box supplied FOOTING, and a
            // flood laid across a corridor blocks it whether or not it is wet. That
            // is an unroutable leg the campaign built on purpose, so it may not be
            // reported as a wedged doorway — the "go and fix a prefab that was never
            // wrong" answer this whole family exists to avoid.
            // An UNFORCED fill still walls the leg, and the author still has to be
            // told which write did it. It is asked before the generic seam answer
            // for exactly the reason every code in this family exists: `sealed` is
            // empty here only because the seal came from a beat nobody has to play,
            // and "wedged doorway seam" would send someone to fix a prefab that is
            // perfectly correct. The blocking half of an unforced write is credited
            // in full — it is only the footing half that is withheld.
            let gate_hint = if sealed.is_empty() && has_unforced {
                "a runtime fill fired from a beat the party is NOT forced to play — a `close-gate` \
                 or `fill-region` in a trap payload, a shop offer, a death bundle or a shortcut's \
                 far side — has walled a region on/before this leg. An unforced write still SEALS \
                 for the proof (the delve must survive it) even though the footing it would lay is \
                 not credited (`DW0546`), so this wall is real. Move the fill off the forced path, \
                 fire it later, or clear it before this leg — do NOT delete the proof."
            } else if !flooded.is_empty() && sealed.is_empty() {
                "a runtime region write has filled a box with FLUID on/before this leg, and it \
                 blocks the forced path. Water and lava are impassable to a walker, so a filled \
                 box is a wall whatever its block. Move the box off the forced path, fire the \
                 fill later, or clear it before this leg — do NOT delete the proof."
            } else if sealed.is_empty() {
                "this is a wedged doorway seam, a void gap in the assembled layout, or an \
                 unbroken 1.5-tall barrier (fence/wall) ring — a walking player can neither pass \
                 through nor stand on top of a fence, so a pen needs a fence-gate opening (or, if \
                 the jump is intended, a missing inter-area transport)."
            } else {
                "a `close-gate` has sealed a gate region on/before this leg (a point of no \
                 return), and the forced path must re-cross it. Reopen it with `open-gate` \
                 before this leg, route the forced path so it does not re-cross the sealed gate, \
                 or fire the `close-gate` later — do NOT delete the proof."
            };
            return Err(Failure {
                code: DW_CRITICAL_UNROUTABLE,
                message: format!(
                    "critical path: the player cannot walk from {from:?} (floor {start:?}) to \
                     {to:?} (floor {goal:?}) over the assembled geometry — no collision-free \
                     path. A same-area leg must be walkable end to end; {gate_hint}"
                ),
            });
        }
    }
    Ok(())
}
