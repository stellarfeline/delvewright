//! The leave relation: a place a body can get into and not out of (`DW0921`),
//! judged over a campaign's route and over a sculpted piece.

use super::*;
use crate::compiler::failure::Failure;
use crate::compiler::plan::Plan;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// How many pockets a `DW0921` report names before summarising the rest.
const POCKET_LIST_LIMIT: usize = 6;

/// **What `DW1066` tells the author to do** — the remedy the record gives
/// (`docs/reference/doors-by-hand.md`, *A trapdoor over a stair*), one text
/// for both arms that raise it (the leave relation here, the blockout battery
/// in `crate::compiler::blockout`).
pub const HATCH_REMEDY: &str = "A trapdoor's open panel stands against one face of its cell — the \
face opposite its `facing` — the whole cell high; closed, a top-half trapdoor is a plate across the \
top of its cell. A hatch turned across a stair stops the climb both ways: open, its panel stands on \
the face the climb crosses; closed, its plate is over the top tread. Turn each named trapdoor so its \
open panel stands ALONG the way, on a face the way does not cross — for a way that climbs along z, \
`facing=east` or `facing=west`, its hinge on a long side of the hole; along x, `facing=north` or \
`facing=south` — and leave the floor beside the top tread one block up on the side the panel does \
not stand on. Do not mark the ground under it unwalkable";

/// What [`check_bodies_can_leave`] measured, whether or not it refused: the
/// population it judged, stated so a pass that judged nothing reads as that.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeaveBinding {
    /// Distinct quest configurations judged.
    pub configurations: usize,
    /// Route cells the judgement was rooted at, summed over configurations.
    pub route_cells: usize,
    /// Cells a body can reach from them, summed over configurations.
    pub reached: usize,
    /// Of those, the cells where the body is afloat at the top of water — the
    /// population the water half of the proof judges.
    pub afloat: usize,
    /// Of those, the cells where the body stands on a fence, wall or gate top
    /// (spec-0113 §4.1) — places the walk never stands a body.
    pub perched: usize,
    /// Of those, cells a body cannot leave.
    pub trapped: usize,
    /// Reached cells that are stand cells of a link live in their
    /// configuration — the third way out of a pocket (spec-0083 §3.9), counted
    /// over configurations.
    pub link_exits: usize,
    /// The reach graph the judgement was taken over (spec-0113 §5.5).
    pub reach: ReachBinding,
    /// Quest configurations left unjudged because a body in them may hold a
    /// movement the reach graph does not fly (spec-0113 §5.4, `DW1043`).
    pub unbounded: usize,
    /// Trapdoor cells in the world judged ([`World::hatch_count`]), the most
    /// over the configurations — the population `DW1066` can bind to.
    pub hatches: usize,
    /// Places a body cannot leave, counted over configurations.
    pub pockets: usize,
    /// Of `pockets`, those a body leaves once the trapdoors' shapes are
    /// lifted: the trapdoors' doing (`DW1066`).
    pub hatch_pockets: usize,
    /// The falls out of the reached cells that end in no rest state, by what
    /// they end in, summed over configurations.
    pub falls: Unrested,
    /// Places among bars a body falls into ([`World::held_places`]), counted
    /// over configurations; of them, those it does not get out of are among
    /// `pockets`.
    pub held: usize,
}

impl LeaveBinding {
    /// The one line a build prints about this proof.
    pub fn line(&self) -> String {
        format!(
            "DW0921 binding: {} quest configuration(s), {} route cell(s), {} cell(s) a body can reach \
             by walking, falling, jumping, swimming or climbing ({} of them afloat, {} on a fence or \
             wall top), {} it cannot leave; {} link stand cell(s) served as a way out; {} \
             configuration(s) unjudged, a body in them holding a movement the reach graph does not \
             fly (DW1043)",
            self.configurations,
            self.route_cells,
            self.reached,
            self.afloat,
            self.perched,
            self.trapped,
            self.link_exits,
            self.unbounded
        )
    }

    /// The line that says what became of every fall the graph has no edge for.
    pub fn falls_line(&self) -> String {
        let f = &self.falls;
        format!(
            "DW0921 falls: {} fall(s) into a column beside a reached cell; ending in no place to \
             stand, float or hold on: {} in lava or a killing volume, {} deeper than a body \
             survives, {} in water under a roof, {} on furniture or in a kept-out box, {} on a \
             barrier's top or a leaf that tips (the launches fly those), {} in a cell \
             a write still to come empties (judged once it has), {} among bars — {} place(s) among \
             bars flown at their posts and judged",
            f.falls,
            f.killed,
            f.deep,
            f.capped,
            f.withheld,
            f.passing,
            f.unwritten,
            f.held,
            self.held
        )
    }

    /// The `DW1066` line: the trapdoors the leave relation crossed, and the
    /// pockets they shut.
    pub fn hatch_line(&self) -> String {
        format!(
            "DW1066 binding: {} trapdoor cell(s) whose shape every movement past them was asked; \
             {} of {} place(s) a body cannot leave shut by a trapdoor",
            self.hatches, self.hatch_pockets, self.pockets,
        )
    }

    /// The ledger `validation/leave-proof.json` carries: the same counts, so a
    /// reader (and the staging gate) can see what the proof judged.
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "code": DW_BODY_CANNOT_LEAVE.id(),
            "configurations": self.configurations,
            "route_cells": self.route_cells,
            "reached": self.reached,
            "afloat": self.afloat,
            "perched": self.perched,
            "trapped": self.trapped,
            "unbounded": self.unbounded,
            "hatches": self.hatches,
            "hatch_pockets": self.hatch_pockets,
            "falls": {
                "of": self.falls.falls,
                "killed": self.falls.killed,
                "deep": self.falls.deep,
                "capped": self.falls.capped,
                "withheld": self.falls.withheld,
                "passing": self.falls.passing,
                "unwritten": self.falls.unwritten,
                "among_bars": self.falls.held,
            },
            "held": self.held,
        })
    }
}

/// The compass point a facing points to: `yaw` is the game's degrees (`0`
/// south, `-90` east).
fn compass(yaw: i16) -> &'static str {
    const POINTS: [&str; 8] = [
        "south",
        "south-west",
        "west",
        "north-west",
        "north",
        "north-east",
        "east",
        "south-east",
    ];
    let k = ((f64::from(yaw) / 45.0).round() as i32).rem_euclid(8);
    POINTS[k as usize]
}

/// How a body got from `from` to `to` by one edge of the reach graph, in words
/// a report can use: the edge's kind, its direction and how far it rose, fell
/// or drifted (spec-0113 §5.1).
pub(in crate::compiler::nav) fn movement_words(
    world: &World,
    from: [i32; 3],
    edge: &Edge,
) -> String {
    let to = edge.to;
    let rise = to[1] - from[1];
    let drift = (to[0] - from[0]).abs().max((to[2] - from[2]).abs());
    let height = match rise.cmp(&0) {
        std::cmp::Ordering::Greater => format!(" up {rise}"),
        std::cmp::Ordering::Less => format!(" down {}", -rise),
        std::cmp::Ordering::Equal => String::new(),
    };
    let into_water = if world
        .rest_kind(to)
        .is_some_and(|k| matches!(k, RestKind::Afloat | RestKind::Submerged))
    {
        " into water"
    } else {
        ""
    };
    let dir = edge
        .yaw
        .map(|y| format!(" {}", compass(y)))
        .unwrap_or_default();
    match edge.kind {
        EdgeKind::Walk => format!("a walk{into_water}"),
        EdgeKind::Jump => format!(
            "a {} jump{dir}{height}{into_water}",
            if edge.sprint { "sprint" } else { "walking" }
        ),
        EdgeKind::Fall => format!(
            "a fall of {} block(s), drifting {drift}{into_water}",
            -rise.min(0)
        ),
        EdgeKind::Dive => "swimming".to_string(),
        EdgeKind::Climb => {
            if world
                .rest_kind(from)
                .is_some_and(|k| matches!(k, RestKind::Afloat | RestKind::Submerged))
            {
                "climbing out of the water".to_string()
            } else {
                "climbing".to_string()
            }
        }
        EdgeKind::Exit => "leaving the world".to_string(),
    }
}

/// [`DW_BODY_CANNOT_LEAVE`] over a campaign's critical path. Returns the binding
/// beside the verdict so the caller can print it whichever way the verdict went.
///
/// `returned` is the campaign's playable region (`boundary`, spec-0013) as its
/// inclusive `(min, max)` corners, or `None` when it declares none. A body
/// standing outside it is carried back to the last checkpoint by the boundary
/// clock, so a cell outside it is a way out like a route cell is.
pub fn check_bodies_can_leave(
    plan: &Plan,
    world: &World,
    returned: Option<([i32; 3], [i32; 3])>,
) -> (LeaveBinding, Result<(), Failure>) {
    let ancestor = |g: usize, s: usize| plan.gate_fired_before(g, s);
    // One configuration per distinct region state, carrying the route cells of
    // every leg that arrives under it and the first step that does.
    // Each configuration also carries the links live at any step that arrives
    // under it: a link's stand cell is a way out of a pocket there (spec-0083
    // §3.9), because a body standing in it performs the trigger and is put down
    // on a route cell — and the link is repeatable by construction.
    let mut configs: Vec<LeaveConfigSeed> = Vec::new();
    for (step, cells) in critical_route_cells(plan, world) {
        let st = world.region_state_at(&plan.region_events, step, &ancestor);
        let live: BTreeSet<usize> = plan
            .critical_path_live_links
            .get(step)
            .into_iter()
            .flatten()
            .copied()
            .collect();
        match configs.iter_mut().find(|(s, _, _, _)| *s == st) {
            Some((_, first, seeds, links)) => {
                *first = (*first).min(step);
                seeds.extend(cells);
                links.extend(live);
            }
            None => configs.push((st, step, cells.into_iter().collect(), live)),
        }
    }
    // spec-0113 §5.4: from the first step a body may hold a movement the
    // graph does not fly, a configuration is not judged — reported, never
    // refused (`DW1043`).
    let from = plan.movement.unbounded_from().map(|m| m.stage);
    let total = configs.len();
    configs.retain(|(_, first, _, _)| from.is_none_or(|n| *first < n));
    let unbounded = total - configs.len();
    let owned: Vec<Option<World>> = configs
        .iter()
        .map(|(st, _, _, _)| (!st.is_empty()).then(|| world.with_region_state(st)))
        .collect();
    let presses = crate::compiler::click::PressTargets::new(plan, &plan.critical_path);
    let worlds: Vec<LeaveConfig<'_>> = configs
        .into_iter()
        .zip(&owned)
        .map(|((st, first, seeds, live), w)| {
            let w = w.as_ref().unwrap_or(world);
            let exits: BTreeSet<[i32; 3]> = live
                .iter()
                .filter_map(|li| plan.links.get(*li))
                .flat_map(|l| stand_cells(w, l, &presses))
                .collect();
            let mut when = plan
                .critical_path
                .get(first)
                .and_then(|s| s.objective())
                .map(|o| format!("while `{o}` is next"))
                .unwrap_or_else(|| format!("from critical step {first}"));
            // spec-0086 §5.3: the configuration names every loop's slab as it
            // has it — a holding slab is a wall a body is returned from.
            for l in &plan.loops {
                let held = st.held_regions.iter().any(|(r, _)| *r == l.slab);
                when.push_str(&format!(
                    ", with the slab of loop `{}` {}",
                    l.id,
                    if held { "holding" } else { "clear" }
                ));
            }
            // spec-0088: a pocket that exists only while a staged volume is dead
            // (or only while it is live) is named with the volume's state.
            let staged: Vec<String> = world
                .staged_volumes()
                .iter()
                .zip(world.staged_liveness(&plan.region_events, first, &ancestor))
                .map(|(v, l)| {
                    let state = if l.may { "may be live" } else { "dead" };
                    format!("lethal volume `{}` {state}", v.id)
                })
                .collect();
            let when = if staged.is_empty() {
                when
            } else {
                format!("{when}, {}", staged.join(", "))
            };
            (w, when, seeds.into_iter().collect(), exits)
        })
        .collect();
    let (mut binding, verdict) = verify_bodies_can_leave(&worlds, returned, &plan.shortcuts);
    binding.unbounded = unbounded;
    (binding, verdict)
}

/// One configuration as it is gathered: its region state, the first step that
/// arrives under it, its route cells, and the links live at those steps.
type LeaveConfigSeed = (RegionState, usize, BTreeSet<[i32; 3]>, BTreeSet<usize>);

/// One quest configuration `DW0921` judges: its world, the configuration in
/// words, its route cells, and the stand cells of the links live in it.
type LeaveConfig<'w> = (&'w World, String, Vec<[i32; 3]>, BTreeSet<[i32; 3]>);

/// The pure core of [`check_bodies_can_leave`]: one `(world, when, route cells)`
/// per quest configuration, where `when` names the configuration in words. Split
/// out so it is unit-testable over a synthetic [`World`] without a [`Plan`].
fn verify_bodies_can_leave(
    worlds: &[LeaveConfig<'_>],
    returned: Option<([i32; 3], [i32; 3])>,
    shortcuts: &[crate::compiler::plan::ShortcutPlan],
) -> (LeaveBinding, Result<(), Failure>) {
    let mut binding = LeaveBinding {
        configurations: worlds.len(),
        ..LeaveBinding::default()
    };
    // Each configuration is judged over its own world alone, in configuration
    // order: the reach graph spreads each over the cores itself, and a
    // configuration judged after another re-flies only the nodes its own
    // cells change (spec-0113 §7).
    let judged: Vec<_> = worlds
        .iter()
        .map(|(w, when, seeds, exits)| {
            let seeds: Vec<[i32; 3]> = seeds
                .iter()
                .copied()
                .filter(|c| w.rest_kind(*c) == Some(crate::compiler::nav::RestKind::Standing))
                .collect();
            let seed_set: BTreeSet<[i32; 3]> = seeds.iter().copied().collect();
            // The ways out: the route itself and every reached stand cell of a live
            // link (spec-0083 §3.9), through the one leave relation (spec-0087).
            let ways_out: BTreeSet<[i32; 3]> = seed_set.union(exits).copied().collect();
            // The one leave relation, asked of this configuration's world and of
            // the same world with trapdoor shapes lifted (`DW1066`).
            let judge_in = |world: &World, ways: &BTreeSet<[i32; 3]>| {
                world.trapped_places(&seeds, ways, returned)
            };
            let judge = |ways: &BTreeSet<[i32; 3]>| judge_in(w, ways);
            let judged = judge(&ways_out);
            // A stand cell SERVES as a way out where, without the links, a body
            // standing in it could not get back — counted against the same closure
            // judged with no link at all, and only when this configuration has one.
            let link_exits = if exits.is_empty() {
                0
            } else {
                let without = judge(&seed_set);
                without
                    .pockets
                    .iter()
                    .flatten()
                    .filter(|c| exits.contains(*c))
                    .count()
            };
            let afloat = judged
                .reached
                .iter()
                .filter(|c| w.rest_kind(**c) == Some(RestKind::Afloat))
                .count();
            let perched = judged.reached.iter().filter(|c| w.is_perched(**c)).count();
            // A shortcut is opened from its far side by whoever stands at its lever,
            // and the completability model holds it shut. A pocket whose own reach
            // takes a body to a lever, and through the door that lever opens back to
            // the route, is not a pocket.
            let kept: Vec<Vec<[i32; 3]>> = judged
                .pockets
                .iter()
                .filter(|p| !w.leaves_by_a_shortcut(p, &seed_set, returned, shortcuts))
                .cloned()
                .collect();
            let trapped: BTreeSet<[i32; 3]> = kept.iter().flatten().copied().collect();
            // DW1066: a pocket a body leaves in the same world with the trapdoors'
            // shapes lifted is the trapdoors' doing, and is named as theirs.
            let blind_trapped: BTreeSet<[i32; 3]> = if kept.is_empty() || !w.has_leaves() {
                BTreeSet::new()
            } else {
                let blind = w.without_leaves();
                judge_in(&blind, &ways_out)
                    .pockets
                    .into_iter()
                    .flatten()
                    .collect()
            };
            let mut hatch_described: Vec<String> = Vec::new();
            let kept: Vec<Vec<[i32; 3]>> = if w.has_leaves() && !kept.is_empty() {
                let mut rest = Vec::new();
                for pocket in kept {
                    if pocket.iter().any(|c| blind_trapped.contains(c)) {
                        rest.push(pocket);
                        continue;
                    }
                    let how = w.way_in_words(&pocket, &trapped, &judged.reach);
                    hatch_described.push(format!(
                        "{} cell(s) around {:?} ({when}): {how}, and {}",
                        pocket.len(),
                        pocket[0],
                        w.hatches_shutting(&pocket)
                    ));
                }
                rest
            } else {
                kept
            };
            let reached = &judged.reached;
            let described: Vec<String> = kept
                .iter()
                .map(|pocket| {
                    let how = w.way_in_words(pocket, &trapped, &judged.reach);
                    format!(
                        "{} cell(s) around {:?} ({when}): {how}, and no walk, fall, jump or swim \
                     leads from any of them back to the route",
                        pocket.len(),
                        pocket[0]
                    )
                })
                .collect();
            // A fall that ends among bars ends in no state of the graph: each
            // such place is flown on its own, and is a pocket where nothing it
            // gets out to leads back.
            let held = w.held_places(reached);
            let kept_in: BTreeMap<[i32; 3], [i32; 3]> = held
                .iter()
                .filter(|h| {
                    let leaves = h.exits.iter().any(|e| {
                        // A pocket it gets out to is named already.
                        reached.contains(e)
                            || w.trapped_places(&[*e], &ways_out, returned)
                                .pockets
                                .is_empty()
                            || w.leaves_by_a_shortcut(&[*e], &seed_set, returned, shortcuts)
                    });
                    !leaves && !returned_from(returned, h.feet)
                })
                .map(|h| (h.feet, h.from))
                .collect();
            let mut described = described;
            for place in pockets_of(&kept_in.keys().copied().collect()) {
                let from = kept_in[&place[0]];
                described.push(format!(
                    "{} cell(s) around {:?} ({when}): a body gets over the bars there from {from:?} \
                     and falls between them, onto a floor so close under them that they stand \
                     round its body, and no walk or jump takes it from between them",
                    place.len(),
                    place[0]
                ));
            }
            let falls = w.unrested_falls(reached);
            let mut rb = ReachBinding::default();
            rb.add(w, &judged.reach);
            (
                seeds.len(),
                reached.len(),
                (afloat, perched),
                trapped.len() + kept_in.len(),
                described,
                link_exits,
                rb,
                judged.reach.over_budget,
                (w.hatch_count(), hatch_described),
                (falls, held.len()),
            )
        })
        .collect();
    let mut pockets: Vec<String> = Vec::new();
    let mut pocket_count = 0usize;
    let mut hatch_pockets: Vec<String> = Vec::new();
    let mut over_budget: Option<u64> = None;
    for (
        route_cells,
        reached,
        (afloat, perched),
        trapped,
        described,
        link_exits,
        rb,
        over,
        (hatches, shut),
        (falls, held),
    ) in judged
    {
        binding.falls = binding.falls.and(falls);
        binding.held += held;
        over_budget = over_budget.or(over);
        binding.hatches = binding.hatches.max(hatches);
        binding.hatch_pockets += shut.len();
        hatch_pockets.extend(shut);
        binding.reach.merge(rb);
        binding.route_cells += route_cells;
        binding.link_exits += link_exits;
        binding.reached += reached;
        binding.afloat += afloat;
        binding.perched += perched;
        binding.trapped += trapped;
        for pocket in described {
            pocket_count += 1;
            if pockets.len() < POCKET_LIST_LIMIT {
                pockets.push(pocket);
            }
        }
    }
    binding.pockets = pocket_count + binding.hatch_pockets;
    // `DW1042`: a configuration whose graph passed its budget is partial, and
    // no verdict is taken over it.
    if let Some(budget) = over_budget {
        let failure = reach_budget_failure(&binding.reach, budget);
        return (binding, Err(failure));
    }
    if !hatch_pockets.is_empty() {
        let shown: Vec<String> = hatch_pockets
            .iter()
            .take(POCKET_LIST_LIMIT)
            .cloned()
            .collect();
        let more = hatch_pockets.len() - shown.len();
        let tail = if more > 0 {
            format!("; and {more} more")
        } else {
            String::new()
        };
        let others = if pocket_count > 0 {
            format!(
                " ({pocket_count} other place(s) a body cannot leave are not a trapdoor's doing; \
                 `DW0921` names them once these are mended)"
            )
        } else {
            String::new()
        };
        return (
            binding,
            Err(Failure {
                code: DW_HATCH_SHUTS_IN,
                message: format!(
                    "{} place(s) a trapdoor shuts a body into — the player is soft-locked there: \
                     {}{tail}{others}. {HATCH_REMEDY}",
                    hatch_pockets.len(),
                    shown.join("; ")
                ),
            }),
        );
    }
    if pockets.is_empty() {
        return (binding, Ok(()));
    }
    let more = pocket_count.saturating_sub(pockets.len());
    let tail = if more > 0 {
        format!("; and {more} more")
    } else {
        String::new()
    };
    let verdict = Err(Failure {
        code: DW_BODY_CANNOT_LEAVE,
        message: format!(
            "{pocket_count} place(s) a body can get into and not out of — the player is \
             soft-locked there: {}{tail}. Reshape the place so whoever gets in can walk, fall, \
             jump or climb out of the water (lower the wall they are ringed by, give them a step, \
             or take away what they jumped in from); do not fence walkable-looking ground with an \
             invisible barrier. Every movement the pinned game's physics gives a body is counted, \
             flown tick by tick: walking, sprinting and jumping at any facing, falling, swimming, \
             diving and climbing out, and a climb on a ladder or vine the world keeps. A room the \
             story is meant to shut the party into holds the objective the story waits on, and is \
             not this.",
            pockets.join("; ")
        ),
    });
    (binding, verdict)
}

/// Whether the boundary clock carries a body standing in `c` back to the last
/// checkpoint: the body can stand clear of the region's box when the cell lies
/// wholly outside it horizontally, or far enough under its floor that the head
/// is below it.
pub(crate) fn returned_from(returned: Option<([i32; 3], [i32; 3])>, c: [i32; 3]) -> bool {
    returned.is_some_and(|(lo, hi)| {
        c[0] < lo[0] || c[0] > hi[0] || c[2] < lo[2] || c[2] > hi[2] || c[1] + 2 < lo[1]
    })
}

/// The cells of `trapped`, split into pockets that touch (26-neighbourhood),
/// each sorted, in the order of their least cell.
fn pockets_of(trapped: &BTreeSet<[i32; 3]>) -> Vec<Vec<[i32; 3]>> {
    let mut left = trapped.clone();
    let mut out = Vec::new();
    while let Some(start) = left.pop_first() {
        let mut pocket = vec![start];
        let mut queue = vec![start];
        while let Some(c) = queue.pop() {
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        let n = [c[0] + dx, c[1] + dy, c[2] + dz];
                        if left.remove(&n) {
                            pocket.push(n);
                            queue.push(n);
                        }
                    }
                }
            }
        }
        pocket.sort_unstable();
        out.push(pocket);
    }
    out
}

/// **What a body can get into and not out of** over one world — the closure a
/// body reaches from `roots` over the reach graph ([`World::body_reach`]), and within it the places
/// from which no movement sequence reaches a way out. The one leave relation:
/// `DW0921` judges a campaign's route with it ([`check_bodies_can_leave`]) and
/// `delvec sculpt` judges a sculpted piece with it (spec-0087 §3.4), so the two
/// cannot disagree about what a pocket is.
#[derive(Debug, Clone, Default)]
pub struct TrappedPlaces {
    /// Every cell a body can stand or float in from the roots, roots included.
    pub reached: BTreeSet<[i32; 3]>,
    /// The cells of `reached` it cannot leave, split into touching places
    /// (26-neighbourhood), each sorted, in the order of their least cell.
    pub pockets: Vec<Vec<[i32; 3]>>,
    /// The reach graph's closure the judgement was taken over; its `preds`
    /// say how a body got in.
    pub reach: Arc<Reach>,
}

impl World {
    /// [`TrappedPlaces`] from `roots`, where reaching any cell of `ways_out` —
    /// or a cell the boundary clock carries a body back from (`returned`, the
    /// inclusive corners of the playable box) — counts as having left.
    pub fn trapped_places(
        &self,
        roots: &[[i32; 3]],
        ways_out: &BTreeSet<[i32; 3]>,
        returned: Option<([i32; 3], [i32; 3])>,
    ) -> TrappedPlaces {
        let (reached, trapped, reach) = self.cells_a_body_cannot_leave(roots, ways_out, returned);
        TrappedPlaces {
            reached,
            pockets: pockets_of(&trapped),
            reach,
        }
    }

    /// How a body first gets into `pocket` from outside `trapped`, in words for
    /// a report: `a body gets in from [..] to [..] by a fall of 3 block(s)`.
    pub fn way_in_words(
        &self,
        pocket: &[[i32; 3]],
        trapped: &BTreeSet<[i32; 3]>,
        reach: &Reach,
    ) -> String {
        let entry = pocket.iter().find_map(|c| {
            reach
                .first_pred(*c, |p| !trapped.contains(p))
                .map(|(p, e)| (p, *c, e))
        });
        match entry {
            Some((from, to, edge)) => format!(
                "a body gets in from {from:?} to {to:?} by {}",
                movement_words(self, from, &edge)
            ),
            None => "a body gets in".to_string(),
        }
    }

    /// The trapdoors that stop every way out of `pocket` (`DW1066`), in words.
    pub(in crate::compiler::nav) fn hatches_shutting(&self, pocket: &[[i32; 3]]) -> String {
        let stops = self.hatch_stops(pocket.iter().copied());
        if stops.is_empty() {
            return "no way out of it crosses a face no trapdoor stops".to_string();
        }
        format!(
            "every way out of it is stopped by a trapdoor: {}",
            self.hatch_stops_words(&stops)
        )
    }

    /// **Which trapdoor stops which movement**, over the body cells `cells`:
    /// each movement a body makes from one of them once trapdoor shapes are
    /// lifted ([`World::without_leaves`]) and does not make with them, by the
    /// trapdoor that stops it ([`World::leaf_stopping`]) and the face of its
    /// cell it stops. The one attribution both `DW1066` arms report through.
    pub fn hatch_stops(
        &self,
        cells: impl IntoIterator<Item = [i32; 3]>,
    ) -> BTreeMap<[i32; 3], BTreeSet<delvewright_dsl::blockshape::Face>> {
        use delvewright_dsl::blockshape::Face;
        let mut stops: BTreeMap<[i32; 3], BTreeSet<Face>> = BTreeMap::new();
        if !self.has_leaves() {
            return stops;
        }
        let fp = Footprint::player();
        let blind = self.without_leaves();
        for p in cells {
            let with: BTreeSet<[i32; 3]> = self.body_edge_cells(p).into_iter().collect();
            for n in blind.body_edge_cells(p) {
                if with.contains(&n) {
                    continue;
                }
                let step = [
                    p[0] + (n[0] - p[0]).signum(),
                    p[1],
                    p[2] + (n[2] - p[2]).signum(),
                ];
                if (step[0] - p[0]).abs() + (step[2] - p[2]).abs() != 1 {
                    continue;
                }
                let here = self.feet_16_fp(p, &fp);
                let there = i64::from(n[1]) * delvewright_dsl::metrics::FULL_16;
                // A step is swept from one height to the other; a fall or a
                // jump leaves this column at the body's own height.
                let step_move =
                    (n[0] - p[0]).abs() + (n[2] - p[2]).abs() == 1 && (n[1] - p[1]).abs() <= 1;
                let lo = if step_move { here.min(there) } else { here };
                let Some(cell) = self.leaf_stopping(p, step, lo, here.max(there), &fp) else {
                    continue;
                };
                let toward = [step[0] - p[0], step[2] - p[2]];
                let own = cell[0] == p[0] && cell[2] == p[2];
                let face = match (toward, own) {
                    ([1, 0], true) | ([-1, 0], false) => Face::East,
                    ([-1, 0], true) | ([1, 0], false) => Face::West,
                    ([0, 1], true) | ([0, -1], false) => Face::South,
                    _ => Face::North,
                };
                stops.entry(cell).or_default().insert(face);
            }
        }
        stops
    }

    /// [`World::hatch_stops`] in words: each trapdoor, the faces it stops,
    /// in which state, and the `facing` that stands its panel along the way.
    pub fn hatch_stops_words(
        &self,
        stops: &BTreeMap<[i32; 3], BTreeSet<delvewright_dsl::blockshape::Face>>,
    ) -> String {
        use delvewright_dsl::blockshape::Face;
        stops
            .iter()
            .map(|(cell, faces)| {
                let names: Vec<&str> = faces.iter().map(|f| f.name()).collect();
                let state = match self.floors.leaves.get(cell) {
                    Some(h) if h.by_hand && self.floors.leaf_use => {
                        "in both states a hand sets it to"
                    }
                    Some(h) if h.open => "standing open",
                    _ => "standing shut",
                };
                let along_z = faces.iter().all(|f| matches!(f, Face::North | Face::South));
                let along_x = faces.iter().all(|f| matches!(f, Face::East | Face::West));
                let turn = if along_z {
                    "turn it to `facing=east` or `facing=west`"
                } else if along_x {
                    "turn it to `facing=north` or `facing=south`"
                } else {
                    "the ways past it cross two axes: move it off one of them"
                };
                format!(
                    "the trapdoor at {cell:?} stops the way across its {} face {state} ({turn})",
                    names.join(" and ")
                )
            })
            .collect::<Vec<_>>()
            .join("; ")
    }
}

impl World {
    /// Whether a body in `pocket` gets back to `seeds` once it opens every shortcut
    /// whose lever its own reach stands it at — opened in rounds, since a door
    /// one lever opens can lead to the next lever.
    fn leaves_by_a_shortcut(
        &self,
        pocket: &[[i32; 3]],
        seeds: &BTreeSet<[i32; 3]>,
        returned: Option<([i32; 3], [i32; 3])>,
        shortcuts: &[crate::compiler::plan::ShortcutPlan],
    ) -> bool {
        self.in_shortcut_rounds(
            shortcuts,
            |c| self.with_cleared(c),
            |w| {
                let seen: BTreeSet<[i32; 3]> = w.body_reach(pocket).cells();
                if seen
                    .iter()
                    .any(|c| seeds.contains(c) || returned_from(returned, *c))
                {
                    return std::ops::ControlFlow::Break(());
                }
                std::ops::ControlFlow::Continue(seen)
            },
        )
        .is_break()
    }

    /// The reach-graph closure of `roots` ([`World::body_reach`], spec-0113)
    /// and, within it, the cells from which no movement sequence reaches a way
    /// out. Returns the closure, the trapped cells, and every closure cell's
    /// predecessors with the edge that joins them (so a report can say how a
    /// body got in).
    ///
    /// Exact over the closure: whatever a closure cell reaches is itself in the
    /// closure, so walking the predecessor edges backwards from the ways out
    /// inside it answers "can this cell get back" for every cell without leaving
    /// it. The open sea is one place (spec-0113 §4.7): a body that reaches any of
    /// it reaches all of it.
    #[allow(clippy::type_complexity)]
    fn cells_a_body_cannot_leave(
        &self,
        roots: &[[i32; 3]],
        ways_out: &BTreeSet<[i32; 3]>,
        returned: Option<([i32; 3], [i32; 3])>,
    ) -> (BTreeSet<[i32; 3]>, BTreeSet<[i32; 3]>, Arc<Reach>) {
        let mut reach = self.body_reach(roots);
        // A node the closure did not fly has only the edges its envelope asked
        // for (spec-0113 §4.3: the envelope proves what a node reaches, never
        // what it can leave by). A node that reads as trapped is flown, and
        // the judgement taken again: first one direction at a time toward a
        // cell that gets back, so a node one launch takes back costs that
        // direction's launches; once no trapped node has such a direction
        // left, every launch not yet flown toward a cell that is not trapped
        // (one that gets back, or one the closure never reached). When none
        // is left, every launch of a trapped node lands, if anywhere, on a
        // trapped cell: no edge it has or could have leads back, and the
        // trapped cells are the ones flying every launch of every trapped
        // node finds.
        loop {
            let back = self.back_to(&reach, ways_out, returned);
            let seen = reach.cells();
            let trapped: BTreeSet<[i32; 3]> = seen.difference(&back).copied().collect();
            let unflown: Vec<[i32; 3]> = trapped
                .iter()
                .copied()
                .filter(|c| reach.unflown(*c))
                .collect();
            if unflown.is_empty() {
                return (seen, trapped, reach);
            }
            if self.fly_toward(&mut reach, &unflown, &|c| !back.contains(&c), true) {
                continue;
            }
            if !self.fly_toward(&mut reach, &unflown, &|c| trapped.contains(&c), false) {
                return (seen, trapped, reach);
            }
        }
    }

    /// The states of `reach` from which a movement sequence reaches a way out.
    fn back_to(
        &self,
        reach: &Reach,
        ways_out: &BTreeSet<[i32; 3]>,
        returned: Option<([i32; 3], [i32; 3])>,
    ) -> BTreeSet<[i32; 3]> {
        // The ways out: the cells that count as having left (the route itself,
        // for `DW0921`) that the closure reaches, and every reached cell the
        // boundary clock carries a body back from — walked back from over the
        // predecessor edges, reach chunk by reach chunk ([`Reach::reaching`]).
        reach.reaching(
            reach
                .states
                .keys()
                .filter(|c| ways_out.contains(c) || returned_from(returned, *c)),
            |_| true,
            true,
        )
    }
}

/// `DW1042`'s refusal (spec-0113 §5.3): the configuration count, the work, the
/// ceiling and what it is computed from ([`Ceiling`]).
pub fn reach_budget_failure(reach: &ReachBinding, budget: u64) -> Failure {
    Failure {
        code: DW_REACH_BUDGET,
        message: format!(
            "the reach graph's work passed its ceiling: {} launch state(s) simulated and {} \
             template arc(s) credited over {} configuration(s), one closure past a ceiling of \
             {budget}. A configuration's ceiling is its own world's size — the cells of its \
             window a body could rest in ({} over the configurations), each charged at most {} \
             launch(es) — and a closure flies each node's launches once, so a closure past it \
             charged some launch twice. The graph is refused rather than truncated — a proof \
             over a partial graph proves nothing — and this is a defect of the engine; it is \
             not something the campaign wrote wrong",
            reach.simulated,
            reach.credited,
            reach.configurations,
            reach.ceiling.rest_cells,
            reach.ceiling.per_node,
        ),
    }
}

/// `DW0921` and the reach graph it reads ([`World::body_reach`]).
#[cfg(test)]
mod leave_tests {
    use super::*;
    use delvewright_dsl::metrics::unarmoured_survivable_fall_blocks;

    /// A flat yard, feet at y=1 over a stone floor at y=0, `w` × `d` cells.
    fn yard(w: i32, d: i32) -> BTreeSet<[i32; 3]> {
        let mut solid = BTreeSet::new();
        for x in 0..w {
            for z in 0..d {
                solid.insert([x, 0, z]);
            }
        }
        solid
    }

    /// A bed ringed by a hedge two high — the vesperhold round-2 garden — with
    /// a boulder one high two cells north of it. `open_north` leaves the ring's
    /// north row out, the repair the campaign took.
    fn hedged_bed(open_north: bool) -> World {
        let mut solid = yard(14, 14);
        for x in 4..=8 {
            for z in 4..=8 {
                let ring = x == 4 || x == 8 || z == 4 || z == 8;
                if ring && !(open_north && z == 4) {
                    solid.insert([x, 1, z]);
                    solid.insert([x, 2, z]);
                }
            }
        }
        solid.insert([6, 1, 2]); // the boulder
        World::from_solid_cells(solid)
    }

    fn judge(w: &World, seeds: &[[i32; 3]]) -> (LeaveBinding, Result<(), Failure>) {
        verify_bodies_can_leave(
            &[(
                w,
                "from critical step 0".to_string(),
                seeds.to_vec(),
                BTreeSet::new(),
            )],
            None,
            &[],
        )
    }

    #[test]
    fn a_body_jumps_the_boulder_onto_the_hedge_and_drops_into_a_bed_it_cannot_leave_dw0921() {
        let w = hedged_bed(false);
        // Only a jump reaches the hedge's top: a gap of one column (z=3) at a
        // rise of one, off the boulder. The walk step never does.
        assert!(w.body_edge_cells([6, 2, 2]).contains(&[6, 3, 4]));
        assert!(!w.neighbors([6, 2, 2]).contains(&[6, 3, 4]));
        let (binding, verdict) = judge(&w, &[[1, 1, 1]]);
        let err = verdict.expect_err("the bed is a trap");
        assert_eq!(err.code.id(), "DW0921");
        assert!(err.message.contains("[5, 1, 5]"), "{}", err.message);
        assert!(
            err.message.contains("a fall of 2 block(s)"),
            "{}",
            err.message
        );
        assert_eq!(binding.trapped, 9, "the bed's 3x3 floor, and nothing else");
    }

    /// A yard with a 2x2 hatch over a pit whose floor is `depth` blocks under
    /// the hatch's cells, `hatch` laid in them.
    fn barred_pit(hatch: Option<&str>, depth: i32) -> World {
        let mut cells: Vec<([i32; 3], &str)> = Vec::new();
        for x in 0..8 {
            for z in 0..8 {
                let mouth = (3..=4).contains(&x) && (3..=4).contains(&z);
                for y in -depth..=0 {
                    if !mouth || y == -depth {
                        cells.push(([x, y, z], "minecraft:stone"));
                    } else if y == 0
                        && let Some(b) = hatch
                    {
                        cells.push(([x, y, z], b));
                    }
                }
            }
        }
        crate::compiler::nav::testkit::blocks_world(&cells)
    }

    /// **A pit so close under its bars that they stand round a body's head
    /// holds that body** (`DW0921`). The floor four under the bars is a floor
    /// the cell relation lands on, and is refused; two under, the body stands
    /// with its head in the bars' own cell, where no rest state is, and the
    /// fall was no edge of the graph. Bars set on the floor one under are a step,
    /// as the same mouth with nothing in it is.
    #[test]
    fn a_fall_between_bars_onto_a_floor_close_under_them_is_judged_dw0921() {
        let bars = Some("minecraft:iron_bars");
        for depth in [2, 3, 4] {
            let (b, verdict) = judge(&barred_pit(bars, depth), &[[1, 1, 1]]);
            let err = verdict.expect_err("a pit under bars");
            assert_eq!(err.code.id(), "DW0921", "{depth}");
            assert_eq!(b.pockets, 1, "{depth}: {}", err.message);
            assert!(b.trapped > 0, "{depth}: {}", b.line());
            if depth == 2 {
                assert!(b.held > 0 && b.falls.held > 0, "{}", b.falls_line());
                assert!(
                    err.message.contains("gets over the bars"),
                    "{}",
                    err.message
                );
            } else {
                assert_eq!(b.held, 0, "{depth}: the cell relation lands it");
            }
        }
        // Bars two courses high on the pit's floor hold it as well.
        let mut cells: Vec<([i32; 3], &str)> = Vec::new();
        for (x, z) in (0..8).flat_map(|x| (0..8).map(move |z| (x, z))) {
            let mouth = (3..=4).contains(&x) && (3..=4).contains(&z);
            cells.push(([x, -2, z], "minecraft:stone"));
            for y in [-1, 0] {
                let b = if mouth {
                    "minecraft:iron_bars"
                } else {
                    "minecraft:stone"
                };
                cells.push(([x, y, z], b));
            }
        }
        let (b, verdict) = judge(
            &crate::compiler::nav::testkit::blocks_world(&cells),
            &[[1, 1, 1]],
        );
        assert!(verdict.is_err() && b.held > 0, "{}", b.falls_line());
        // Bars over one side of a pit with a step up out of the other: a body
        // comes down among them, walks from under them and climbs out.
        for (step, holds) in [(true, false), (false, true)] {
            let mut cells: Vec<([i32; 3], &str)> = Vec::new();
            for (x, z) in (0..8).flat_map(|x| (0..8).map(move |z| (x, z))) {
                let pit = (3..=5).contains(&x) && (3..=4).contains(&z);
                cells.push(([x, -2, z], "minecraft:stone"));
                if !pit || (step && x == 5) {
                    cells.push(([x, -1, z], "minecraft:stone"));
                }
                if !pit {
                    cells.push(([x, 0, z], "minecraft:stone"));
                } else if x == 3 {
                    cells.push(([x, 0, z], "minecraft:iron_bars"));
                }
            }
            let (b, verdict) = judge(
                &crate::compiler::nav::testkit::blocks_world(&cells),
                &[[1, 1, 1]],
            );
            assert!(b.falls.held > 0, "{step}: {}", b.falls_line());
            assert_eq!(verdict.is_err(), holds, "{step}: {verdict:?}");
        }
        // A chain across a hearth under a low lintel, two over the hearth's
        // floor, is walked under and never rested on.
        let mut cells: Vec<([i32; 3], &str)> = Vec::new();
        for (x, z) in (0..9).flat_map(|x| (0..8).map(move |z| (x, z))) {
            cells.push(([x, 0, z], "minecraft:stone"));
            let back = z == 1 || (z == 2 && (x == 1 || x == 7));
            for y in 1..=6 {
                if back || ((2..=3).contains(&z) && (1..=7).contains(&x) && y >= 5) {
                    cells.push(([x, y, z], "minecraft:stone"));
                } else if z == 2 && (2..=6).contains(&x) && y == 3 {
                    cells.push(([x, y, z], "minecraft:iron_chain[axis=x]"));
                }
            }
        }
        for x in 3..=5 {
            cells.push(([x, 1, 2], "minecraft:campfire[lit=false]"));
        }
        cells.push(([4, 2, 2], "minecraft:cauldron"));
        // Steps in front of it, for a body to jump at the chain from.
        for x in 2..=6 {
            cells.push(([x, 1, 5], "minecraft:stone"));
            cells.push(([x, 1, 6], "minecraft:stone"));
            cells.push(([x, 2, 6], "minecraft:stone"));
        }
        let (b, verdict) = judge(
            &crate::compiler::nav::testkit::blocks_world(&cells),
            &[[1, 1, 4]],
        );
        assert!(verdict.is_ok(), "{verdict:?}");
        assert_eq!(b.pockets, 0, "{}", b.falls_line());
        for (hatch, depth, holds) in [
            (bars, 1, false),
            (None, 2, true),
            (None, 1, false),
            (
                Some("minecraft:iron_trapdoor[facing=north,half=top,open=false]"),
                2,
                false,
            ),
        ] {
            let (b, verdict) = judge(&barred_pit(hatch, depth), &[[1, 1, 1]]);
            assert_eq!(verdict.is_err(), holds, "{hatch:?} {depth}: {verdict:?}");
            assert_eq!((b.held, b.falls.held), (0, 0), "{hatch:?} {depth}");
        }
    }

    #[test]
    fn a_bed_open_on_one_side_is_walked_out_of() {
        let (binding, verdict) = judge(&hedged_bed(true), &[[1, 1, 1]]);
        assert!(verdict.is_ok(), "{verdict:?}");
        assert!(
            binding.reached > 14 * 14 - 30,
            "the proof judged the yard: {binding:?}"
        );
        assert_eq!(binding.trapped, 0);
    }

    /// A pool of water two deep inside a curb: the water's top cell is y=1 (the
    /// yard's feet level), the curb's standing cell y=3. `curb` is its height in
    /// blocks over the yard; `gap` leaves one curb cell out.
    fn curbed_pool(curb: i32, gap: bool) -> World {
        let mut solid = yard(14, 14);
        let mut water = BTreeSet::new();
        for x in 4..=8 {
            for z in 4..=8 {
                let ring = x == 4 || x == 8 || z == 4 || z == 8;
                if ring {
                    if gap && x == 4 && z == 6 {
                        continue;
                    }
                    for y in 1..=curb {
                        solid.insert([x, y, z]);
                    }
                } else {
                    solid.remove(&[x, 0, z]);
                    solid.insert([x, -1, z]);
                    water.insert([x, 0, z]);
                    water.insert([x, 1, z]);
                }
            }
        }
        World::from_solid_and_flooded(solid, water)
    }

    #[test]
    fn a_body_that_goes_over_the_curb_into_the_water_cannot_climb_back_out_dw0921() {
        // The curb stands one over the yard, so a body steps onto it and drops
        // into the water; afloat at y=1, the curb's top (standing cell y=2) is
        // one cell up — climbable. Two over: the standing cell is y=3, and the
        // body is held.
        let (_, low) = judge(&curbed_pool(1, false), &[[1, 1, 1]]);
        assert!(low.is_ok(), "{low:?}");
        let w = curbed_pool(2, false);
        // Nothing reaches the water here: the curb is two over the yard.
        let (b, walled) = judge(&w, &[[1, 1, 1]]);
        assert!(walled.is_ok());
        assert_eq!(b.afloat, 0, "no body gets over a two-high curb");
        // Give the body a way up — a step one over the yard beside the curb —
        // and it goes in and cannot come out.
        let mut solid: BTreeSet<[i32; 3]> = (0..14)
            .flat_map(|x| (0..14).map(move |z| [x, 0, z]))
            .filter(|c| w.solid_at(*c))
            .collect();
        solid.extend(
            (0..14)
                .flat_map(|x| (0..14).flat_map(move |z| [[x, 1, z], [x, 2, z]]))
                .filter(|c| w.solid_at(*c)),
        );
        solid.insert([6, 1, 3]);
        let water: BTreeSet<[i32; 3]> = (5..=7)
            .flat_map(|x| (5..=7).flat_map(move |z| [[x, 0, z], [x, 1, z]]))
            .collect();
        for c in &water {
            solid.remove(c);
        }
        for x in 5..=7 {
            for z in 5..=7 {
                solid.insert([x, -1, z]);
            }
        }
        let stepped = World::from_solid_and_flooded(solid, water);
        let (b, verdict) = judge(&stepped, &[[1, 1, 1]]);
        let err = verdict.expect_err("the pool holds a swimmer");
        assert_eq!(err.code.id(), "DW0921");
        assert!(err.message.contains("into water"), "{}", err.message);
        assert_eq!(b.afloat, 9, "the pool's nine surface cells, all afloat");
        assert_eq!(
            b.trapped, 18,
            "the pool's two courses: nine afloat, nine under them"
        );
    }

    #[test]
    fn a_gap_in_the_curb_is_a_way_out_of_the_water() {
        // The curb two high with one cell left out: a body wades in through the
        // gap and climbs back out through it (standing cell y=1, level with the
        // water's top, which is inside the climb-out reach).
        let (b, verdict) = judge(&curbed_pool(2, true), &[[1, 1, 1]]);
        assert!(verdict.is_ok(), "{verdict:?}");
        assert_eq!(b.afloat, 9);
    }

    /// **A ladder out of a pit is a way out of it** (spec-0099). Ground five
    /// courses deep with a one-cell shaft four deep in it: a body walks off the
    /// brink and survives the fall, and with nothing to climb it cannot leave
    /// (`DW0921`). Hang a ladder on the shaft's wall and the same body climbs
    /// out — and the fall in is caught by the ladder on the way down.
    #[test]
    fn a_ladder_is_a_way_out_of_a_pit() {
        let pit = |ladder: bool| {
            let mut cells: Vec<([i32; 3], &str)> = Vec::new();
            for x in 0..7 {
                for z in 0..7 {
                    for y in -4..=0 {
                        if (x, z) == (3, 3) && y > -4 {
                            if ladder {
                                cells.push(([x, y, z], "minecraft:ladder[facing=east]"));
                            }
                            continue;
                        }
                        cells.push(([x, y, z], "minecraft:stone"));
                    }
                }
            }
            crate::compiler::nav::testkit::blocks_world(&cells)
        };
        let (_, verdict) = judge(&pit(false), &[[1, 1, 1]]);
        assert_eq!(
            verdict.expect_err("the shaft holds a body").code.id(),
            "DW0921"
        );
        let laddered = pit(true);
        assert!(
            laddered.body_edge_cells([2, 1, 3]).contains(&[3, 0, 3]),
            "caught at the top rung"
        );
        let (b, verdict) = judge(&laddered, &[[1, 1, 1]]);
        assert!(verdict.is_ok(), "{verdict:?}");
        assert!(b.reached > 0 && b.trapped == 0, "{b:?}");
    }

    #[test]
    fn lava_is_never_a_place_a_body_floats() {
        let mut solid = yard(6, 6);
        solid.remove(&[3, 0, 3]);
        solid.insert([3, -1, 3]);
        let occ = crate::compiler::assembled::Occupancy {
            standing: Default::default(),
            solid: solid.into(),
            tall: (BTreeSet::new()).into(),
            use_gates: (BTreeSet::new()).into(),
            flooded: [[3, 0, 3]].into_iter().collect(),
            partial: (BTreeMap::new()).into(),
            waterloggable: (BTreeSet::new()).into(),
            lava: [[3, 0, 3]].into_iter().collect(),
            climb: Default::default(),
            unheld_climb: Default::default(),
            material: Default::default(),
            footprints: Default::default(),
            tipping: Default::default(),
            leaves: Default::default(),
            hiding: Default::default(),
            hurting: Default::default(),
            rails: Default::default(),
        };
        let w = World::from_occupancy(occ, Premises::geometry_only());
        assert!(!w.body_edge_cells([2, 1, 3]).contains(&[3, 0, 3]));
        assert!(!w.is_water_surface([3, 0, 3]));
    }

    /// A launch into lava is fatal (spec-0085 §6.2, over the reach graph): a
    /// pool let into a yard's floor kills a body that jumps or steps into it
    /// from beside it, and a cell six columns from it and from the yard's rim
    /// has no fatal launch at all.
    #[test]
    fn a_launch_into_a_lava_pool_is_fatal_and_one_from_far_off_is_not() {
        let mut solid = yard(24, 24);
        solid.remove(&[12, 0, 12]);
        solid.insert([12, -1, 12]);
        let occ = crate::compiler::assembled::Occupancy {
            standing: Default::default(),
            solid: solid.into(),
            tall: (BTreeSet::new()).into(),
            use_gates: (BTreeSet::new()).into(),
            flooded: [[12, 0, 12]].into_iter().collect(),
            partial: (BTreeMap::new()).into(),
            waterloggable: (BTreeSet::new()).into(),
            lava: [[12, 0, 12]].into_iter().collect(),
            climb: Default::default(),
            unheld_climb: Default::default(),
            material: Default::default(),
            footprints: Default::default(),
            tipping: Default::default(),
            leaves: Default::default(),
            hiding: Default::default(),
            hurting: Default::default(),
            rails: Default::default(),
        };
        let w = World::from_occupancy(occ, Premises::geometry_only());
        assert_eq!(w.fatal_launch([11, 1, 12]), Some(Death::Lava));
        assert_eq!(
            w.fatal_launch([6, 1, 6]),
            None,
            "far from the pool and the rim"
        );
    }

    /// A drop deeper than an unarmoured body survives is fatal; one a jump off
    /// it survives too is not.
    #[test]
    fn a_drop_past_the_survivable_fall_is_fatal_and_one_inside_it_is_not() {
        let deepest = unarmoured_survivable_fall_blocks() as i32;
        let ledge_over = |depth: i32| {
            // A one-cell ledge walled on three sides, open to the east, over
            // ground `depth` down that catches every arc off it.
            let mut solid = BTreeSet::new();
            solid.insert([0, 0, 0]);
            for wall in [[-1, 0], [0, -1], [0, 1]] {
                for y in 1..=2 {
                    solid.insert([wall[0], y, wall[1]]);
                }
            }
            for x in 1..=24 {
                for z in -12..=12 {
                    solid.insert([x, -depth, z]);
                }
            }
            World::from_solid_cells(solid)
        };
        // Feet at y=1; a landing whose top is at y=1-depth is a fall of
        // `depth` blocks, and a jump off adds its rise to it.
        assert_eq!(ledge_over(deepest - 2).fatal_launch([0, 1, 0]), None);
        assert_eq!(
            ledge_over(deepest + 1).fatal_launch([0, 1, 0]),
            Some(Death::Fall)
        );
    }

    #[test]
    fn a_cell_the_boundary_carries_a_body_out_of_is_a_way_out() {
        let w = hedged_bed(false);
        // A region whose box ends at x=5: the bed's floor at x=5..7 has cells
        // outside it, and the clock carries a body there back.
        let (_, verdict) = verify_bodies_can_leave(
            &[(
                &w,
                "from critical step 0".to_string(),
                vec![[1, 1, 1]],
                BTreeSet::new(),
            )],
            Some(([0, -8, 0], [5, 64, 13])),
            &[],
        );
        assert!(verdict.is_ok(), "{verdict:?}");
    }

    #[test]
    fn the_jump_reaches_as_far_as_the_simulated_envelope_and_no_further() {
        // Two platforms at feet y=1, a gap of `g` air columns between them.
        let platforms = |g: i32| {
            let mut solid = BTreeSet::new();
            for x in 0..3 {
                solid.insert([x, 0, 0]);
            }
            for x in (3 + g)..(6 + g) {
                solid.insert([x, 0, 0]);
            }
            World::from_solid_cells(solid)
        };
        // The record's sprint jump clears four columns of air on the flat
        // (`docs/reference/body-movement.md` §5); five it does not.
        let flat = 4;
        assert!(
            platforms(flat)
                .body_edge_cells([2, 1, 0])
                .contains(&[3 + flat, 1, 0])
        );
        assert!(
            !platforms(flat + 1)
                .body_edge_cells([2, 1, 0])
                .contains(&[4 + flat, 1, 0])
        );
    }

    /// The Latch's cellar, planted: a stair climbing north (-z) under a row of
    /// three top-half trapdoors set in the floor of the room over it. The top
    /// tread's feet are in the north trapdoor's own cell; the room's floor is
    /// one block over that, beside the hole. `facing` is the trapdoors'.
    fn hatched_stair(facing: &str) -> World {
        let mut blocks: BTreeMap<[i32; 3], String> = BTreeMap::new();
        let stone = "minecraft:stone".to_string();
        for x in -1..=5 {
            for z in 0..=7 {
                blocks.insert([x, -1, z], stone.clone()); // the cellar floor
                blocks.insert([x, 3, z], stone.clone()); // the room's floor
                if x == -1 || x == 5 || z == 0 || z == 7 {
                    for y in 0..=2 {
                        blocks.insert([x, y, z], stone.clone()); // the cellar's walls
                    }
                }
            }
        }
        // The stair, climbing north: treads whose tops are at y 2, 1 and 0.
        for (z, top) in [(1, 2), (2, 1), (3, 0)] {
            for y in 0..=top {
                blocks.insert([2, y, z], stone.clone());
            }
        }
        for z in 1..=3 {
            blocks.insert(
                [2, 3, z],
                format!("minecraft:oak_trapdoor[facing={facing},half=top,open=false,powered=false,waterlogged=false]"),
            );
        }
        World::from_occupancy(
            crate::compiler::assembled::occupancy_of(blocks, &BTreeSet::new()),
            Premises::geometry_only(),
        )
    }

    /// **DW1066: a hatch turned across the stair shuts a body in, and turned
    /// along it does not** — the plant, red, and the remedy, green. Across
    /// (`facing=north`), the north trapdoor's open panel stands on its south
    /// face, the face the climb onto the top tread crosses, and its closed
    /// plate is over that tread: a body that drops into the cellar cannot climb
    /// out, and the refusal names that trapdoor. Along (`facing=east`), the
    /// panel stands on the west face, and the body climbs onto the top tread and
    /// steps off east onto the floor.
    #[test]
    fn a_hatch_across_a_stair_shuts_a_body_in_and_one_along_it_does_not_dw1066() {
        let across = hatched_stair("north");
        // The climb onto the top tread, and the way off it to the floor beside.
        assert!(!across.neighbors([2, 2, 2]).contains(&[2, 3, 1]));
        assert_eq!(
            across.leaf_stopping([2, 2, 2], [2, 3, 1], 32, 48, &Footprint::player()),
            Some([2, 3, 1])
        );
        // Under the middle trapdoor shut, the body climbs: its head clears the
        // plate by the 1/80 the shapes leave.
        assert!(across.neighbors([2, 1, 3]).contains(&[2, 2, 2]));
        let (binding, verdict) = judge(&across, &[[0, 4, 5]]);
        let err = verdict.expect_err("the cellar is shut by the hatch");
        assert_eq!(err.code.id(), "DW1066");
        assert!(
            err.message
                .contains("the trapdoor at [2, 3, 1] stops the way across its south face"),
            "{}",
            err.message
        );
        assert!(
            err.message.contains("`facing=east` or `facing=west`"),
            "{}",
            err.message
        );
        assert_eq!(binding.hatches, 3);
        assert_eq!((binding.hatch_pockets, binding.pockets), (1, 1));
        assert!(
            binding.hatch_line().contains("1 of 1 place(s)"),
            "{}",
            binding.hatch_line()
        );

        let along = hatched_stair("east");
        assert!(along.neighbors([2, 2, 2]).contains(&[2, 3, 1]));
        assert!(along.neighbors([2, 3, 1]).contains(&[3, 4, 1]));
        let (binding, verdict) = judge(&along, &[[0, 4, 5]]);
        verdict.expect("turned along the climb, the hatch lets the body out");
        assert_eq!(
            (binding.hatches, binding.hatch_pockets, binding.pockets),
            (3, 0, 0)
        );
        // And the same world with the trapdoors' shapes lifted is the world
        // DW1066 compares against: there the planted cellar is no pocket.
        let (_, lifted) = judge(&across.without_leaves(), &[[0, 4, 5]]);
        lifted.expect("with no trapdoor shapes the stair is a stair");
    }

    /// **One authority for crossing a leaf: the reach graph meets the panel
    /// the walk meets** (spec-0113 with spec-0123). A corridor one wide and two
    /// high, an open top-half oak trapdoor in it whose panel stands on the
    /// west face of its cell (`facing=east`): a body crossing that face meets
    /// the panel open and the plate shut, so it is stopped whatever it sets
    /// the trapdoor to ([`World::leaf_stopping`]). The reach graph's every
    /// launch, flown, must not carry a body across it either — the simulator
    /// holds the open panel as the jar's footprint (`Dense::of`). The
    /// perturbation only the leaf answers: the same world with every leaf's
    /// shape lifted ([`World::without_leaves`]) reaches the far end, and a
    /// world whose leaves differ is a different graph ([`World::fingerprint`]).
    #[test]
    fn the_reach_graph_crosses_a_leaf_only_where_the_walk_does() {
        let stone = "minecraft:stone".to_string();
        let mut blocks: BTreeMap<[i32; 3], String> = BTreeMap::new();
        for x in -1..=11 {
            blocks.insert([x, -1, 0], stone.clone()); // the floor
            blocks.insert([x, 2, 0], stone.clone()); // the ceiling
            for y in -1..=2 {
                blocks.insert([x, y, -1], stone.clone());
                blocks.insert([x, y, 1], stone.clone());
            }
        }
        for y in 0..=1 {
            blocks.insert([-1, y, 0], stone.clone());
            blocks.insert([11, y, 0], stone.clone());
        }
        let hatch = [5, 0, 0];
        blocks.insert(
            hatch,
            "minecraft:oak_trapdoor[facing=east,half=top,open=true,powered=false,waterlogged=false]"
                .to_string(),
        );
        let open: BTreeSet<[i32; 3]> = [hatch].into_iter().collect();
        let w = World::from_occupancy(
            crate::compiler::assembled::occupancy_of(blocks, &open),
            Premises::geometry_only(),
        );
        assert!(w.has_leaves(), "the trapdoor is read as a leaf");
        let fp = Footprint::player();
        let feet = w.feet_16_fp([4, 0, 0], &fp);
        assert_eq!(
            w.leaf_stopping([4, 0, 0], hatch, feet, feet, &fp),
            Some(hatch),
            "the walk is stopped at the panel"
        );
        let far = [8, 0, 0];
        let reached = w.body_reach(&[[1, 0, 0]]).standing();
        assert!(reached.contains(&[4, 0, 0]), "the near side is reached");
        assert!(
            !reached.contains(&far),
            "no launch carries a body across the panel the walk is stopped by"
        );
        let lifted = w.without_leaves();
        assert_ne!(w.fingerprint(), lifted.fingerprint());
        assert!(
            lifted.body_reach(&[[1, 0, 0]]).standing().contains(&far),
            "with the leaf lifted the far end is reached: the leaf is what stops it"
        );
        // From the far side a body walks into the hatch's cell (its east face is
        // clear) and is stopped at the panel there, as the walk is.
        let back = w.body_reach(&[far]).standing();
        assert!(back.contains(&hatch));
        assert!(!back.contains(&[4, 0, 0]));
    }
}
