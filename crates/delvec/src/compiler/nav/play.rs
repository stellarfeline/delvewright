//! **A play's legs and clicks, proven where it is performed** (spec-0147
//! §5.2, §5.3).
//!
//! A play is performed in front of the `when` step it is for, on a walked
//! path. Its steps are a source of legs and clicks for the proofs that already
//! exist:
//!
//! - **Each leg** — the leg into each step that stands somewhere, from where
//!   the step before left the body, and the leg out to the `when` step's own
//!   position — is judged by the route proof's one leg judge
//!   ([`super::route::leg::judge_leg`], `DW0311` and its family), in the world
//!   the path walks that leg in. A leg made mounted is ridden through the
//!   vehicle's medium ([`World::medium_tree_from`]); boarding walks to a
//!   boarding cell round the vehicle's body; leaving steps to a leaving cell.
//! - **Each act on a target** — `use-block`, `use-body`,
//!   `strike-body`, `mount`, `look` — is asked of [`crate::compiler::click`]:
//!   from the stance [`click::stance`] finds over the cells the body walks to,
//!   or from the rider's eye, the click meets its target first among
//!   everything the engine stands ([`click::standing`]). An answer box steps
//!   aside only for a `use-body` whose `with` is the tool a gathered
//!   `collect` open at the performance is owed ([`bodies::windows_for`]).
//!   A `use-block` on the block a press boxes in every state is a click on
//!   that press's own box ([`click::own_box`]); any other box in front of it
//!   is in the way.
//!   Otherwise `DW1162`, naming the play, the step, the stance tried and what
//!   the click meets.
//!
//! Determinism (ADR-0006): every walk is over declaration order, cell order or
//! a `BTreeMap`.

use std::collections::{BTreeMap, BTreeSet};

use delvewright_dsl::{Campaign, Play, PlayStep, StepKind, ns_item};

use crate::compiler::bodies;
use crate::compiler::click::{self, Eye, Input, Scene, Target, Thing, Verdict};
use crate::compiler::failure::Failure;
use crate::compiler::flow::{Owed, PlayDebt};
use crate::compiler::nav::route::LegRoute;
use crate::compiler::nav::route::VisitedPos;
use crate::compiler::nav::route::leg::{judge_leg, route_walked_legs};
use crate::compiler::nav::route::start::{LegStart, stands_since};
use crate::compiler::nav::vehicle::VehiclePlan;
use crate::compiler::nav::{BodyBox, DW_CRITICAL_UNROUTABLE, World};
use crate::compiler::plan::perform::{ENGINE_BOX, engine_box_selector};
use crate::compiler::plan::{Plan, RegionEvents, Step};
use crate::compiler::play::{Aimed, DW_PLAY_CLICK, Performance, Resolved};

/// **One walked path, as a play's proof reads it**: its slug, its steps and
/// their transports, its gate model in its own step space, and per step the
/// objectives armed while the party walks to it.
pub struct PlayPath<'a> {
    /// `critical-path` or `world-<k>`.
    pub slug: &'a str,
    /// The path's walked steps.
    pub steps: &'a [Step],
    /// Per step, where its completion puts the party down.
    pub transports: &'a [Option<[i32; 3]>],
    /// The path's region events.
    pub region_events: &'a RegionEvents,
    /// The path's "has step `g` fired before arrival `s`".
    pub ancestor: &'a dyn Fn(usize, usize) -> bool,
    /// Per step, the objectives armed while the party walks to it.
    pub armed: &'a [BTreeSet<String>],
    /// Where the story has moved or removed a body, by step
    /// ([`crate::compiler::plan::perform::story_moves`]): an act on a body is
    /// proven where the story stands it when the play is made (spec-0150 §3).
    pub story: &'a [(usize, String, Option<[i32; 3]>)],
}

/// **Whether wave `id` stands when a play is made in front of walked step
/// `at`**: not when a step before it fights the wave to its end, unless the
/// wave is re-seated at a rest (spec-0150 §3: a body the story has not stood
/// there is `DW1162`).
fn wave_stands(steps: &[Step], at: usize, id: &str, respawns_on_rest: bool) -> bool {
    respawns_on_rest
        || !steps[..at.min(steps.len())]
            .iter()
            .any(|s| matches!(s, Step::Kill { wave_id, .. } if wave_id == id))
}

/// **Prove every play `path` performs** (spec-0147 §5): `debts` are the
/// paid debts of the path, each with the walked step it is performed in
/// front of ([`crate::compiler::play::slots`]). `base` is the assembled
/// world's block map, read for the block state under each stance.
///
/// # Errors
///
/// The first leg the route proof refuses (`DW0311` and its family) or the
/// first act whose click does not meet its target (`DW1162`), each naming
/// the path, the play and the step.
pub fn prove_plays(
    plan: &Plan,
    world: &World,
    base: &crate::compiler::blockstate::BlockMap,
    path: &PlayPath<'_>,
    debts: &[(usize, PlayDebt)],
) -> Result<(Vec<Performance>, Vec<PlayLegs>), Failure> {
    if debts.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let st = crate::compiler::nav::shot::fix_stances(plan, world);
    let positions = super::route::walked_positions_of(
        plan.campaign_start().map(|(_, pos)| pos),
        path.steps,
        path.transports,
        Some(&st),
    );
    let standing = click::standing(plan);
    let mut out = Vec::new();
    let mut walked = Vec::new();
    for (at, d) in debts {
        let Some(play) = plan
            .campaign
            .quests
            .content
            .plays
            .iter()
            .find(|p| p.id.as_str() == d.play)
        else {
            continue;
        };
        let start = positions
            .iter()
            .take_while(|p| p.src_step < *at)
            .last()
            .copied()
            .unwrap_or(VisitedPos {
                pos: plan.campaign_start().map_or([0, 0, 0], |(_, p)| p),
                transport_before: false,
                talk_to: false,
                src_step: 0,
                by_link: false,
                by_loop: false,
                held: false,
            });
        // Where the party goes on to from the play: the step it is for, or,
        // where that step stands nowhere (a `when` with no place), the next
        // step that stands somewhere.
        let into = positions.iter().find(|p| p.src_step >= *at).copied();
        let here = crate::compiler::plan::perform::standing_at(plan, &standing, path.story, *at);
        let mut prover = Prover {
            plan,
            world,
            base,
            path,
            standing: &here,
            play,
            at: *at,
            owed: &d.owed,
            legs: std::cell::RefCell::new(Vec::new()),
            crouched: std::cell::Cell::new(false),
        };
        out.push(prover.perform(start, into)?);
        walked.push(PlayLegs {
            from_step: start.src_step,
            from: start.pos,
            legs: prover.legs.into_inner(),
        });
    }
    Ok((out, walked))
}

/// **The legs one performance walks, as the route proof routed them**
/// (spec-0150 §3): the leg into each stance and the leg out, in order, each
/// with whether the body walks it crouched (a `go` between a `sneak` held and
/// its release). The waypoint export puts them in place of the path's leg
/// from where the play starts (`from`, walked from step `from_step`) to the
/// step the leg out ends at; a leg ridden aboard is no walked leg and is not
/// among them.
#[derive(Clone, Debug)]
pub struct PlayLegs {
    /// The step the path's leg the play replaces is walked from.
    pub from_step: usize,
    /// Where that leg starts.
    pub from: [i32; 3],
    /// The legs, and whether each is walked crouched.
    pub legs: Vec<(LegRoute, bool)>,
}

/// One performance's proof.
struct Prover<'a> {
    plan: &'a Plan<'a>,
    world: &'a World,
    base: &'a crate::compiler::blockstate::BlockMap,
    path: &'a PlayPath<'a>,
    standing: &'a [Target],
    play: &'a Play,
    at: usize,
    owed: &'a Owed,
    /// The legs judged so far, routed, each with the crouch it is walked in.
    legs: std::cell::RefCell<Vec<(LegRoute, bool)>>,
    /// Whether the play holds a sneak at this point of its steps.
    crouched: std::cell::Cell<bool>,
}

/// Where the body is between two steps of a play.
#[derive(Clone, Copy, serde::Serialize)]
struct Body {
    /// The cell it stands in, or the medium cell it sits at.
    cell: [i32; 3],
    /// The step its last leg was walked from, for the leg's world.
    from_step: usize,
    /// The vehicle it sits in, by index into the plan's vehicles.
    aboard: Option<usize>,
}

impl Prover<'_> {
    fn campaign(&self) -> &Campaign {
        self.plan.campaign
    }

    /// How a message names where the play is performed.
    fn where_words(&self, j: usize, s: &PlayStep) -> String {
        format!(
            "step {j} (`{}`) of play `{}`, performed on `{}` in front of {}",
            s.kind.tag(),
            self.play.id,
            self.path.slug,
            self.owed.words()
        )
    }

    /// The world a leg from step `from` to the performing step is walked in.
    fn leg_world(&self, from: usize) -> Option<World> {
        let st = self.world.walked_leg_region_state(
            self.path.region_events,
            self.path.ancestor,
            from,
            self.at,
        );
        (!st.is_empty()).then(|| self.world.with_region_state(&st))
    }

    /// **Every cell the body on foot at `from` walks to in `leg`** on its way
    /// to the performing step, from where the leg starts ([`LegStart`]).
    fn set_off(&self, leg: &World, from: Body) -> std::collections::BTreeSet<[i32; 3]> {
        let at = VisitedPos {
            pos: from.cell,
            transport_before: false,
            talk_to: false,
            src_step: from.from_step,
            by_link: false,
            by_loop: false,
            held: false,
        };
        LegStart::of(
            self.world,
            leg,
            self.path.region_events,
            self.path.ancestor,
            &at,
            self.at,
            false,
        )
        .region(leg, from.cell)
    }

    /// Judge the walked leg `from → to` by the route proof's own judge.
    fn walk(&self, over: &World, from: Body, to: [i32; 3], words: &str) -> Result<(), Failure> {
        self.walk_into(over, from, to, self.at, words)
    }

    /// **Judge the walk to an act's stance** (anything but a `go`): the
    /// walked leg `from → to`, exported only when the stance is another cell
    /// than the one the body stands in. The bot walks to an act's stance only
    /// when it is not there yet (`harness/src/executor/perform.ts`,
    /// `reachStance`), and consumes the waypoint legs in path order; a leg of
    /// nothing exported for an act it does not walk would be the leg it
    /// matches the next walk against, and every walk after it would go
    /// unproven. A `go` always walks its leg ([`Self::walk`]).
    fn walk_act(&self, over: &World, from: Body, to: [i32; 3], words: &str) -> Result<(), Failure> {
        if to == from.cell {
            return Ok(());
        }
        self.walk(over, from, to, words)
    }

    /// **Judge a granted step's leg and export none** (spec-0147 §2.4: what is
    /// proven of a granted step is its place and its means, its route among
    /// them; spec-0150 §3: the bot puts the body there by command, or applies
    /// the act where it stands, and walks no leg, so the waypoint export holds
    /// none).
    fn judge_granted(
        &self,
        over: &World,
        from: Body,
        to: [i32; 3],
        words: &str,
    ) -> Result<(), Failure> {
        let a = VisitedPos {
            pos: from.cell,
            transport_before: false,
            talk_to: false,
            src_step: from.from_step,
            by_link: false,
            by_loop: false,
            held: false,
        };
        let b = VisitedPos {
            pos: to,
            src_step: self.at,
            ..a
        };
        judge_leg(over, &[a, b], self.path.region_events, self.path.ancestor).map_err(|f| {
            Failure {
                code: f.code,
                message: format!("{words}: the leg to its stance at {to:?} — {}", f.message),
            }
        })?;
        Ok(())
    }

    /// Judge the walked leg `from → to`, `to` the position of step `to_step`.
    fn walk_into(
        &self,
        over: &World,
        from: Body,
        to: [i32; 3],
        to_step: usize,
        words: &str,
    ) -> Result<(), Failure> {
        let a = VisitedPos {
            pos: from.cell,
            transport_before: false,
            talk_to: false,
            src_step: from.from_step,
            by_link: false,
            by_loop: false,
            held: false,
        };
        let b = VisitedPos {
            pos: to,
            src_step: to_step,
            ..a
        };
        judge_leg(over, &[a, b], self.path.region_events, self.path.ancestor).map_err(|f| {
            Failure {
                code: f.code,
                message: format!("{words}: the leg to its stance at {to:?} — {}", f.message),
            }
        })?;
        // The same leg as the route proof routes it, for the waypoint export
        // (spec-0150 §3): a leg the judge passes has a route.
        if !b.transport_before {
            let routed =
                route_walked_legs(over, &[a, b], self.path.region_events, self.path.ancestor);
            let Some((leg, _)) = routed.into_iter().next() else {
                return Err(Failure {
                    code: DW_CRITICAL_UNROUTABLE,
                    message: format!(
                        "{words}: the leg to its stance at {to:?} is judged walkable and routes \
                         nowhere. This is a compiler bug; stop and escalate"
                    ),
                });
            };
            self.legs.borrow_mut().push((leg, self.crouched.get()));
        }
        Ok(())
    }

    fn perform(
        &mut self,
        start: VisitedPos,
        into: Option<VisitedPos>,
    ) -> Result<Performance, Failure> {
        // Where the party stands when it performs the play: the cell the
        // path's last leg ends on — beside a body it talked to, never in the
        // body's own cell, as the route proof snaps that leg's end. What a
        // write has done to that cell since is asked of each leg out of it
        // ([`Self::set_off`]).
        let mut body = Body {
            cell: stands_since(
                self.world,
                self.path.region_events,
                self.path.ancestor,
                &start,
            )
            .unwrap_or(start.pos),
            from_step: start.src_step,
            aboard: None,
        };
        let mut perf = Performance {
            path: self.path.slug.to_string(),
            at: self.at,
            play: self.play.id.as_str().to_string(),
            owed: self.owed.clone(),
            steps: Vec::new(),
            transport: body.cell,
            legs: 0,
            clicks: 0,
            windows: 0,
        };
        // The block every cell of the step's world holds: the assembled
        // bytes, under every write the path has laid by the performance.
        let laid = super::route::leg_configuration(
            self.world,
            self.path.region_events,
            self.path.ancestor,
            start.src_step,
            self.at,
        )
        .laid();
        let block_at = |c: [i32; 3]| -> String {
            match laid.get(&c) {
                Some(Some(b)) => b.clone(),
                Some(None) => "minecraft:air".to_string(),
                None => self
                    .base
                    .get(&c)
                    .map_or_else(|| "minecraft:air".to_string(), |b| b.as_str().to_string()),
            }
        };
        for (j, s) in self.play.steps.iter().enumerate() {
            let words = self.where_words(j, s);
            let owned = self.leg_world(body.from_step);
            let leg: &World = owned.as_ref().unwrap_or(self.world);
            let mut r = Resolved {
                aboard: body.aboard.map(|v| self.plan.vehicles[v].id.clone()),
                ..Resolved::default()
            };
            if s.kind == StepKind::Sneak {
                self.crouched.set(s.held.unwrap_or(false));
            }
            match s.kind {
                StepKind::Go => {
                    let to = s.to.as_deref().unwrap_or_default();
                    let cell = match body.aboard {
                        // A granted `go` puts the body there by command: its
                        // route is proven (spec-0147 §2.4) and, a carry, it
                        // exports no walked leg (spec-0150 §3).
                        None if s.granted => {
                            let cell = self.go_stance(leg, body, to, &words)?;
                            self.judge_granted(self.world, body, cell, &words)?;
                            cell
                        }
                        None => {
                            let cell = self.go_stance(leg, body, to, &words)?;
                            self.walk(self.world, body, cell, &words)?;
                            cell
                        }
                        Some(vi) => {
                            let (cell, medium) = self.ride_to(leg, vi, body.cell, to, &words)?;
                            r.medium = medium;
                            cell
                        }
                    };
                    perf.legs += 1;
                    r.stand = Some(cell);
                    body.cell = cell;
                    body.from_step = self.at;
                }
                StepKind::Mount => {
                    let vid = s.vehicle.as_ref().map(|v| v.as_str()).unwrap_or_default();
                    let Some(vi) = self
                        .plan
                        .vehicles
                        .iter()
                        .position(|v| v.id == vid && v.body == 0)
                    else {
                        return Err(Failure {
                            code: DW_CRITICAL_UNROUTABLE,
                            message: format!(
                                "{words} boards `{vid}`, which stands no body in the built world"
                            ),
                        });
                    };
                    let v = &self.plan.vehicles[vi];
                    let board = self.boarding(leg, v, body, &words)?;
                    self.walk_act(
                        &self.world.with_sealed(&v.body_cells()),
                        body,
                        board,
                        &words,
                    )?;
                    perf.legs += 1;
                    perf.clicks += 1;
                    // spec-0150 §3: the click on the vehicle's body at its
                    // mark, from the boarding cell.
                    let bx = v.body_box(leg, v.seat);
                    let target = Target {
                        thing: Thing::Body(v.id.clone()),
                        bx,
                        pressed: None,
                    };
                    let verdict =
                        click::meets(&Scene::new(leg), Eye::Foot(board), &target, Input::Use);
                    let Verdict::Meets { aim } = verdict else {
                        return Err(self.refuse(&words, &target, Some((board, verdict))));
                    };
                    r.lands = click::lands(leg, Eye::Foot(board), &bx, aim)
                        .map(|(p, f)| (thousandths(p), f));
                    r.body = Some((v.entity.clone(), thousandths(bx.lo), thousandths(bx.hi)));
                    r.stand = Some(board);
                    r.target = Some(Aimed::Body(format!("@e[tag={},limit=1]", v.tag())));
                    r.target_cells = v.body_cells().into_iter().collect();
                    r.aboard = Some(v.id.clone());
                    r.cells.extend(self.occupied(board, &block_at));
                    body = Body {
                        cell: v.seat,
                        from_step: self.at,
                        aboard: Some(vi),
                    };
                }
                StepKind::Dismount => {
                    let Some(vi) = body.aboard else {
                        continue;
                    };
                    let v = &self.plan.vehicles[vi];
                    let Some(off) = leg
                        .leaving_cells_of(v, body.cell)
                        .into_iter()
                        .min_by_key(|c| (dist2(*c, body.cell), *c))
                    else {
                        return Err(Failure {
                            code: DW_CRITICAL_UNROUTABLE,
                            message: format!(
                                "{words} leaves `{}` at {:?}, where no cell beside the vehicle \
                                 stands a body: ride on to where one does before the `dismount`",
                                v.id, body.cell
                            ),
                        });
                    };
                    body = Body {
                        cell: off,
                        from_step: self.at,
                        aboard: None,
                    };
                }
                k if k.carries_a_leg() => {
                    let (target, aimed) = self.target(leg, s, &words, &block_at)?;
                    let input = match k {
                        StepKind::StrikeBody => Input::Strike,
                        _ => Input::Use,
                    };
                    let (scene, window) = if k == StepKind::Look {
                        (Scene::new(leg), None)
                    } else {
                        self.scene(leg, s)
                    };
                    let mut aim: Option<[f64; 3]> = None;
                    let mut eye: Option<Eye> = None;
                    let stance = match body.aboard {
                        None => {
                            // The bot's own route: the stance the performer is walked to on cue.
                            let walk = self.set_off(leg, body);
                            let c = click::stance(&scene, &target, input, &walk, body.cell)
                                .map_err(|no| self.refuse(&words, &target, no.tried))?;
                            // A granted act's stance and route are proven
                            // (spec-0147 §2.4), and it is applied where the
                            // body stands (its `yields` given): the body is
                            // walked to no stance for it, and no leg is
                            // exported (spec-0150 §3).
                            if s.granted {
                                self.judge_granted(self.world, body, c.stance, &words)?;
                            } else {
                                self.walk_act(self.world, body, c.stance, &words)?;
                                body.cell = c.stance;
                                body.from_step = self.at;
                            }
                            perf.legs += 1;
                            aim = Some(c.aim);
                            eye = Some(Eye::Foot(c.stance));
                            c.stance
                        }
                        Some(vi) => {
                            let v = &self.plan.vehicles[vi];
                            let eye_at = v.rider_eye(leg, body.cell).ok_or_else(|| Failure {
                                code: DW_PLAY_CLICK,
                                message: format!(
                                    "{words} is made from the seat of `{}`, whose rider's eye \
                                     the engine places nowhere: a kind no act is proven from. \
                                     `dismount` before the act",
                                    v.id
                                ),
                            })?;
                            let v = click::meets(&scene, Eye::At(eye_at), &target, input);
                            if !v.meets() {
                                return Err(self.refuse(&words, &target, Some((body.cell, v))));
                            }
                            if let Verdict::Meets { aim: a } = v {
                                aim = Some(a);
                                eye = Some(Eye::At(eye_at));
                            }
                            body.cell
                        }
                    };
                    if k != StepKind::Look {
                        perf.clicks += 1;
                    }
                    if window.is_some() {
                        perf.windows += 1;
                    }
                    r.stand = Some(stance);
                    r.cells.extend(self.occupied(stance, &block_at));
                    for c in target.bx.cells() {
                        if !matches!(aimed, Aimed::Body(_)) {
                            r.cells.insert(c, block_at(c));
                        }
                    }
                    r.target = Some(aimed);
                    r.window = window;
                    r.aim = aim.map(|a| a.map(|v| (v * 1000.0).round() as i64));
                    r.target_cells = target.bx.cells().into_iter().collect();
                    if let (Some(a), Some(e)) = (aim, eye) {
                        r.lands =
                            click::lands_on(leg, e, &target, a).map(|(p, f)| (thousandths(p), f));
                    }
                    if let Some(p) = &target.pressed {
                        r.outline = p
                            .boxes
                            .iter()
                            .map(|b| (thousandths(b.lo), thousandths(b.hi)))
                            .collect();
                    }
                    let kind = match &target.thing {
                        Thing::Body(id) => Some(self.body_kind(id)),
                        Thing::Box { .. } => Some(ENGINE_BOX.to_string()),
                        Thing::Block(_) | Thing::Area(..) => None,
                    };
                    if let Some(kind) = kind {
                        r.body = Some((kind, thousandths(target.bx.lo), thousandths(target.bx.hi)));
                    }
                }
                _ => {}
            }
            if let Some(c) = r.stand
                && matches!(s.kind, StepKind::Go)
            {
                r.cells.extend(self.occupied(c, &block_at));
            }
            perf.steps.push(r);
        }
        // The party ends the play on foot (`DW1160`), where it goes on from;
        // the leg on to the step the play is for is walked from there.
        perf.transport = body.cell;
        if let Some(next) = into.filter(|p| !p.transport_before)
            && body.aboard.is_none()
        {
            self.walk_into(
                self.world,
                body,
                next.pos,
                next.src_step,
                &format!(
                    "the leg out of play `{}`, performed on `{}`, to {}{}",
                    self.play.id,
                    self.path.slug,
                    self.owed.words(),
                    if next.src_step == self.at {
                        ""
                    } else {
                        ", which stands nowhere, and on to the next step that stands somewhere"
                    }
                ),
            )?;
            perf.legs += 1;
        }
        Ok(perf)
    }

    /// The stance cell and the cells over and under it, each with its block.
    fn occupied(
        &self,
        stance: [i32; 3],
        block_at: &dyn Fn([i32; 3]) -> String,
    ) -> BTreeMap<[i32; 3], String> {
        [-1, 0, 1]
            .into_iter()
            .map(|dy| {
                let c = [stance[0], stance[1] + dy, stance[2]];
                (c, block_at(c))
            })
            .collect()
    }

    /// **A `go`'s stance** (spec-0147 §5.2): a point anchor's own cell; for a
    /// box, the standable cell of it the walk from `from` reaches in the
    /// leg's world, nearest the box's centre column at its floor (ties by
    /// cell) — as a `when` step's.
    fn go_stance(
        &self,
        leg: &World,
        from: Body,
        to: &str,
        words: &str,
    ) -> Result<[i32; 3], Failure> {
        if let Some(p) = self.point(to) {
            return Ok(p);
        }
        let (lo, hi) = self.place(to, words)?;
        // The bot's own route: the cell of the box the performer is walked to on cue.
        let reached = self.set_off(leg, from);
        let centre = [
            (lo[0] + hi[0]).div_euclid(2),
            lo[1],
            (lo[2] + hi[2]).div_euclid(2),
        ];
        cells_of(lo, hi)
            .filter(|c| {
                leg.rest_kind(*c) == Some(crate::compiler::nav::RestKind::Standing)
                    && reached.contains(c)
            })
            .min_by_key(|c| (dist2(*c, centre), *c))
            .ok_or_else(|| Failure {
                code: DW_CRITICAL_UNROUTABLE,
                message: format!(
                    "{words} goes to `{to}`, and no standable cell of its box \
                     {lo:?}..{hi:?} is walked to from {:?} in the world as the path holds \
                     it there: open a way into the box, or name a place the party reaches",
                    from.cell
                ),
            })
    }

    /// **A mounted `go`** (spec-0147 §5.2, spec-0135 §4): a medium cell of
    /// the vehicle in the place, reached through its medium from where the
    /// rider sits.
    fn ride_to(
        &self,
        leg: &World,
        vi: usize,
        from: [i32; 3],
        to: &str,
        words: &str,
    ) -> Result<([i32; 3], Vec<[i32; 3]>), Failure> {
        let v = &self.plan.vehicles[vi];
        let tree = leg.medium_tree_from(v, from, &|_| false, true);
        let (lo, hi) = match self.point(to) {
            Some(p) => (p, p),
            None => self.place(to, words)?,
        };
        let centre = [
            (lo[0] + hi[0]).div_euclid(2),
            lo[1],
            (lo[2] + hi[2]).div_euclid(2),
        ];
        let end = tree
            .keys()
            .filter(|c| (0..3).all(|i| lo[i] <= c[i] && c[i] <= hi[i]))
            .min_by_key(|c| (dist2(**c, centre), **c))
            .copied();
        // The medium cells ridden, the start first: the tree's parents from
        // the end back to the root.
        let medium = |end: [i32; 3]| {
            let mut out = vec![end];
            let mut at = end;
            while let Some(Some(p)) = tree.get(&at) {
                out.push(*p);
                at = *p;
            }
            out.reverse();
            out
        };
        end.map(|e| (e, medium(e))).ok_or_else(|| Failure {
            code: DW_CRITICAL_UNROUTABLE,
            message: format!(
                "{words} rides `{}` to `{to}`, and its medium inside its `bounds` reaches no \
                     cell of {lo:?}..{hi:?} from {from:?}, where the rider sits: build the \
                     medium into the place, or `dismount` and walk",
                v.id
            ),
        })
    }

    /// **The boarding cell a `mount` is made from** (spec-0135 §4): the
    /// nearest boarding cell of the vehicle the walk from `from` reaches.
    fn boarding(
        &self,
        leg: &World,
        v: &VehiclePlan,
        from: Body,
        words: &str,
    ) -> Result<[i32; 3], Failure> {
        let round = leg.with_sealed(&v.body_cells());
        // The bot's own route: the boarding cell the performer is walked to on cue.
        let reached = self.set_off(&round, from);
        leg.boarding_cells(v)
            .into_iter()
            .find(|c| reached.contains(c))
            .ok_or_else(|| Failure {
                code: DW_PLAY_CLICK,
                message: format!(
                    "{words} boards `{}` at its mark {:?}, and the party walks from {:?} to \
                     no cell its click reaches the vehicle from",
                    v.id, v.seat, from.cell
                ),
            })
    }

    /// A point anchor's cell.
    fn point(&self, id: &str) -> Option<[i32; 3]> {
        if !id.starts_with("anchor/") {
            return None;
        }
        self.plan.anchors.iter().find_map(|((_, n), a)| match a {
            crate::compiler::plan::ResolvedAnchor::Point { pos, .. } if n == id => Some(*pos),
            _ => None,
        })
    }

    /// A place's box in the built world.
    fn place(&self, id: &str, words: &str) -> Result<([i32; 3], [i32; 3]), Failure> {
        crate::compiler::authored::names::place_box(
            self.campaign(),
            &self.plan.areas,
            &self.plan.anchors,
            id,
        )
        .map_err(|why| Failure {
            code: crate::compiler::authored::DW_NAME_UNRESOLVED,
            message: format!("{words} names `{id}`, which has no place in the built world: {why}"),
        })
    }

    /// **What an act aims at**, as the click question takes it and as the
    /// export names it: a point anchor's block; for a box, the solid cell of
    /// it nearest the body (a use or a blow lands on a block) or, for a
    /// `look`, the whole box; a body's box where it stands.
    fn target(
        &self,
        leg: &World,
        s: &PlayStep,
        words: &str,
        block_at: &dyn Fn([i32; 3]) -> String,
    ) -> Result<(Target, Aimed), Failure> {
        // A use on a block is aimed at a face it takes effect on
        // ([`Target::pressed`]); a look at a block, at its cell.
        let block = |c: [i32; 3]| {
            if s.kind == StepKind::UseBlock {
                Target::pressed(c, &block_at(c))
            } else {
                Target::block(c)
            }
        };
        // A press that boxes its block is what a hand put to that block meets.
        let boxed = |c: [i32; 3]| -> Option<(Target, Aimed)> {
            if s.kind != StepKind::UseBlock {
                return None;
            }
            let t = click::own_box(self.plan, self.standing, c)?;
            let Thing::Box { tag, .. } = &t.thing else {
                return None;
            };
            let sel = engine_box_selector(tag);
            Some((t, Aimed::Body(sel)))
        };
        let (_, id) = s.aim().unwrap_or(("", ""));
        if let Some(delvewright_dsl::Aim::Body(b)) = delvewright_dsl::Aim::of(id) {
            let bx = self.body_box(b).ok_or_else(|| Failure {
                code: DW_PLAY_CLICK,
                message: format!(
                    "{words} acts on `{b}`, which the story stands nowhere when the play is \
                     made: nothing places it in the built world, a line the path fires \
                     before it takes it away, or the path fights it to its end before \
                     it. Act on a body the story has standing there"
                ),
            })?;
            let selector = crate::compiler::authored::names::expand(
                self.plan,
                crate::compiler::authored::names::NameKind::Body,
                b,
            )
            .unwrap_or_default();
            return Ok((
                Target {
                    thing: Thing::Body(b.to_string()),
                    bx,
                    pressed: None,
                },
                Aimed::Body(selector),
            ));
        }
        if let Some(p) = self.point(id) {
            return Ok(boxed(p).unwrap_or_else(|| (block(p), Aimed::Cell(p))));
        }
        let (lo, hi) = self.place(id, words)?;
        if s.kind == StepKind::Look {
            return Ok((Target::area(lo, hi), Aimed::Area { lo, hi, tile: lo }));
        }
        let solid: Vec<[i32; 3]> = cells_of(lo, hi).filter(|c| leg.solid_at(*c)).collect();
        // A use or a blow lands on a block of the box: the one nearest the
        // box's centre column at its floor (ties by cell).
        let centre = [
            (lo[0] + hi[0]).div_euclid(2),
            lo[1],
            (lo[2] + hi[2]).div_euclid(2),
        ];
        match solid.into_iter().min_by_key(|c| (dist2(*c, centre), *c)) {
            Some(tile) => {
                Ok(boxed(tile).unwrap_or_else(|| (block(tile), Aimed::Area { lo, hi, tile })))
            }
            None => Err(Failure {
                code: DW_PLAY_CLICK,
                message: format!(
                    "{words} acts on a block of `{id}`, whose box {lo:?}..{hi:?} holds no block \
                     in the world as the path holds it there: a use or a blow on a block lands \
                     on a block"
                ),
            }),
        }
    }

    /// A body's box where it stands: an NPC's and an actor's at its mark
    /// ([`click::standing`]), a wave's at its anchor with its first mob's
    /// size.
    fn body_box(&self, id: &str) -> Option<BodyBox> {
        if let Some(t) = self
            .standing
            .iter()
            .find(|t| t.thing == Thing::Body(id.to_string()))
        {
            return Some(t.bx);
        }
        let w = self
            .campaign()
            .quests
            .content
            .waves
            .iter()
            .find(|w| w.id.as_str() == id)?;
        // A wave the path has fought to its end before the play stands
        // nowhere (spec-0150 §3: a body the story has not stood there is
        // `DW1162`), unless it is re-seated at a rest.
        if !wave_stands(self.path.steps, self.at, id, w.respawns_on_rest) {
            return None;
        }
        let cell = self.plan.point_any(w.anchor.as_str())?;
        let (wd, h) = w
            .mobs
            .first()
            .map(crate::compiler::nav::mob_body_dims)
            .unwrap_or((0.6, 1.8));
        let [x, y, z] = cell.map(f64::from);
        Some(BodyBox {
            lo: [x + 0.5 - wd / 2.0, y, z + 0.5 - wd / 2.0],
            hi: [x + 0.5 + wd / 2.0, y + h, z + 0.5 + wd / 2.0],
        })
    }

    /// A body's entity type: an actor's, an NPC's, a wave's first mob's.
    fn body_kind(&self, id: &str) -> String {
        let c = self.campaign();
        if let Some(a) = c.quests.content.actors.iter().find(|a| a.id.as_str() == id) {
            return crate::compiler::nav::actor_body_entity(a);
        }
        if let Some(n) = c.npcs.content.npcs.iter().find(|n| n.id.as_str() == id) {
            return crate::compiler::nav::npc_body_entity(n);
        }
        c.quests
            .content
            .waves
            .iter()
            .find(|w| w.id.as_str() == id)
            .and_then(|w| w.mobs.first())
            .map(|m| delvewright_dsl::namespaced_entity(&m.entity))
            .unwrap_or_default()
    }

    /// **The scene an act is made in** (spec-0147 §5.3): everything the
    /// engine stands, but an actor's answer box a `use-body` with the window's
    /// tool passes, where a gathered `collect` that opens the window is armed
    /// at the performance — and that collect.
    fn scene<'w>(&self, leg: &'w World, s: &PlayStep) -> (Scene<'w>, Option<String>) {
        let window = match (s.kind, s.body.as_deref(), s.with.as_deref()) {
            (StepKind::UseBody, Some(actor), Some(tool)) if actor.starts_with("actor/") => {
                let armed = self.path.armed.get(self.at);
                bodies::windows_for(self.campaign(), actor, &ns_item(tool))
                    .into_iter()
                    .find(|o| armed.is_some_and(|a| a.contains(*o)))
                    .map(|o| (o.to_string(), bodies::answer_box_tag(actor)))
            }
            _ => None,
        };
        let mut scene = Scene::new(leg);
        for t in self.standing {
            let aside =
                matches!((&t.thing, &window), (Thing::Box { tag, .. }, Some((_, a))) if tag == a);
            if !aside {
                scene.stand(t.thing.clone(), t.bx);
            }
        }
        (scene, window.map(|(o, _)| o))
    }

    /// `DW1162`, naming the play, the step, the stance tried and what the
    /// click meets.
    fn refuse(&self, words: &str, target: &Target, tried: Option<([i32; 3], Verdict)>) -> Failure {
        let what = target.thing.describe();
        let message = match tried {
            Some((cell, v)) => format!(
                "{words} acts on {what}, and from {cell:?}, the nearest stance tried, its click \
                 meets {} first. Move what stands in the way, or the target, so a stance the \
                 party walks to clicks it",
                v.describe(target)
            ),
            None => format!(
                "{words} acts on {what}, and no cell the party walks to there is within reach \
                 of it: bring the target within reach of the floor the party stands on"
            ),
        };
        Failure {
            code: DW_PLAY_CLICK,
            message,
        }
    }
}

/// A point in thousandths of a block.
fn thousandths(p: [f64; 3]) -> [i64; 3] {
    p.map(|v| (v * 1000.0).round() as i64)
}

/// The cells of the inclusive box `lo..=hi`, in cell order.
fn cells_of(lo: [i32; 3], hi: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    (lo[0]..=hi[0]).flat_map(move |x| {
        (lo[1]..=hi[1]).flat_map(move |y| (lo[2]..=hi[2]).map(move |z| [x, y, z]))
    })
}

/// The squared distance between two cells.
fn dist2(a: [i32; 3], b: [i32; 3]) -> i64 {
    (0..3).map(|i| i64::from(a[i] - b[i]).pow(2)).sum()
}

#[cfg(test)]
mod wave_tests {
    use super::*;

    fn kill(wave: &str) -> Step {
        Step::Kill {
            objective_id: "obj/catch".into(),
            wave_id: wave.into(),
            pos: [0, 64, 0],
            tag: "dw_wave_x".into(),
            count: 1,
        }
    }

    /// The live gallery walk: `play/land-the-spark` strikes `wave/yard-hen`,
    /// which `obj/catch-the-hen` fought to its end fourteen steps before; the
    /// play's proof stood the hen at its anchor, and the bot found no chicken
    /// there (direction: a proof passed that no player can make — it could
    /// let something ship). Fought before the play, a wave stands nowhere;
    /// fought after it, or re-seated at a rest, it stands.
    #[test]
    fn a_wave_fought_before_the_play_stands_nowhere() {
        let steps = vec![kill("wave/yard-hen")];
        assert!(!wave_stands(&steps, 1, "wave/yard-hen", false));
        assert!(wave_stands(&steps, 0, "wave/yard-hen", false));
        assert!(wave_stands(&steps, 1, "wave/other", false));
        assert!(wave_stands(&steps, 1, "wave/yard-hen", true));
    }
}
