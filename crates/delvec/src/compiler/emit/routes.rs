//! The world block: the derivations over the assembled world emission reads —
//! the waves' seats, the walks, the lanes, the payloads, the stake table, the
//! pulses' rows, the framed assemblies' reach — and, on the bench beside them,
//! every check `build_with_warnings` takes over that world (spec-0151 §1).

use super::facts::*;
use super::*;
use crate::compiler::check::{
    Check, Checks, Derived, Reads, Sink, Verdict, refuse_shortfalls, refuse_shortfalls_listing,
};

/// What the world block derives for emission: the routes and placements every
/// emitter reads. Nothing a check yields is among them.
#[derive(Default)]
pub(super) struct WorldDerived {
    pub(super) moves: Vec<crate::compiler::nav::MovePlan>,
    pub(super) actor_moves: Vec<crate::compiler::nav::ActorMovePlan>,
    pub(super) wave_placements: WavePlacements,
    pub(super) wave_rings: WaveRings,
    pub(super) lane_routes: crate::compiler::nav::LaneRoutes,
    pub(super) payload_plans: PayloadPlans,
    pub(super) stake_table: Option<crate::compiler::stake::StakeTable>,
    /// The pulses' rows; `None` for a campaign that assembles no world.
    pub(super) pulse_gate: Option<crate::compiler::pulse::PulseGate>,
    /// spec-0110 §5.8: how far a cutscene's camera stands from each assembly
    /// it frames.
    pub(super) assembly_reach: BTreeMap<String, f64>,
}

/// The world the block reads, as one value handed to each check.
pub(super) struct WorldInputs<'a> {
    pub(super) world: &'a crate::compiler::nav::World,
    pub(super) assembled: &'a crate::compiler::assembled::Assembled,
    pub(super) prefabs: &'a crate::compiler::registry::PrefabRegistry,
    pub(super) structures: &'a BTreeMap<String, Vec<u8>>,
    pub(super) placements: &'a Vec<crate::compiler::light::Placement>,
    pub(super) entry_judged: &'a Vec<crate::compiler::entry::Judged>,
}

/// The facts every world check is handed.
fn base<'f, 'c>(
    plan: &'f Plan<'c>,
    erased: Option<&'f Plan<'c>>,
    w: &WorldInputs<'f>,
) -> Reads<'f, 'c> {
    Reads::of(plan)
        .with_erased(erased)
        .with(WORLD, w.world)
        .with(ASSEMBLED, w.assembled)
        .with(PREFABS, w.prefabs)
        .with(STRUCTURES, w.structures)
        .with(PLACEMENTS, w.placements)
        .with(ENTRY_JUDGED, w.entry_judged)
}

/// A derivation that derives all of its value or none of it, its refusal a
/// shortfall.
pub(super) fn derived<T>(r: Result<T, BuildFailure>, fallback: impl FnOnce() -> T) -> Derived<T> {
    Derived::or(
        r.map_err(|e| match e {
            BuildFailure::Diagnostic { code, message } => {
                crate::compiler::failure::Failure { code, message }
            }
            BuildFailure::Validation(errors) => panic!(
                "a derivation failed the command tree ({} error(s)): a compiler defect",
                errors.len()
            ),
        }),
        fallback,
    )
}

/// Refuse the first of `refusals`, printing the rest before it.
fn refuse_listing(refusals: &[crate::compiler::failure::Failure]) -> Verdict {
    if let Some((first, rest)) = refusals.split_first() {
        for extra in rest {
            crate::compiler::notes::err(format!("{} [error] build: {}", extra.code, extra.message));
        }
        return Err(BuildFailure::Diagnostic {
            code: first.code,
            message: first.message.clone(),
        });
    }
    Ok(())
}

/// The world block (spec-0151 §1): the derivations emission reads, each where
/// the build has always taken it, and the checks over the world beside them
/// on `bench`, in the order the build has always taken them. A campaign that
/// assembles no world takes none of them and gets empty routes.
pub(super) fn prove_world<'f, 'c>(
    bench: &mut Checks,
    plan: &'f Plan<'c>,
    erased: Option<&'f Plan<'c>>,
    w: &WorldInputs<'f>,
) -> Result<WorldDerived, BuildFailure> {
    let mut d = WorldDerived::default();
    if !assembles_world(plan) {
        return Ok(d);
    }
    let world = w.world;
    // The groups below are the runs of checks handed one set of facts, cut
    // where a check reads what one before it keeps (spec-0152 §7).
    bench.run_group(&[&W_GATE_SEAL, &W_FLUID, &W_SEEPAGE], || {
        base(plan, erased, w)
    })?;
    // Each reads the party's walk `world/sea-seepage` keeps.
    bench.run_group(
        &[
            &W_OCEAN_WALK,
            &W_BURIAL,
            &W_VALLEY,
            &W_BOUNDARY,
            &W_BOUND,
            &W_LINK_GATHER,
        ],
        || base(plan, erased, w),
    )?;

    // Seat each wave mob on a validated standable cell near its anchor, in
    // room only (DW0312 if the room lacks the footing) — or, for a
    // `summon: aggro-edge` wave, on its perception ring (DW0387).
    //
    // **Before the proofs, because a wave's seats are posted places.** A
    // seated mob is put where it is by declaration and not by walking,
    // exactly like an NPC's anchor, so `lethal::check_respawn_seats` has to
    // be able to see it — and the cells are a measurement of the assembled
    // world (the footing the room really offers), which no reading of the
    // plan alone can produce. Everything below is a consumer of this answer.
    let (waves, rings) = {
        let (v, short) = plan_wave_spawns(plan, world).split();
        bench.refuse_short(&W_WAVES_SHORT, Reads::of(plan), &short)?;
        v
    };
    let wr = || base(plan, erased, w).with(WAVES, &waves);
    bench.run_group(
        &[
            &W_FIREWORK,
            &W_HOP,
            &W_RACE,
            &W_MODE,
            &W_LIGHTNING,
            &W_SCULK,
            &W_DOORS,
            &W_GRADE,
            &W_WIDTH,
        ],
        wr,
    )?;

    if crate::compiler::nav::needs_world(plan) {
        crate::compiler::notes::mark("moves: start");
        let (m, m_short) = derived(
            crate::compiler::nav::plan_moves(plan, world).map_err(BuildFailure::from),
            Vec::new,
        )
        .split();
        // move-actor (spec-0014): A* over the actor's footprint; DW0325 if
        // unroutable. Planned alongside move-npc from the same occupancy model.
        crate::compiler::notes::mark("actor moves: start");
        let (am, am_short) = derived(
            crate::compiler::nav::plan_actor_moves(plan, world).map_err(BuildFailure::from),
            Vec::new,
        )
        .split();
        bench.refuse_short(&W_MOVES_SHORT, Reads::of(plan), &m_short)?;
        bench.refuse_short(&W_ACTOR_MOVES_SHORT, Reads::of(plan), &am_short)?;
        // spec-0110 §5.8: how far each assembly a cutscene frames stands
        // from its camera — the floor its `view_range` is derived to.
        d.assembly_reach = crate::compiler::framing::assembly_reach(plan, &m, &am);
        let mr = || wr().with(MOVES, &m).with(ACTOR_MOVES, &am);
        crate::compiler::notes::mark("cutscenes: start");
        bench.run_group(
            &[
                &W_CUTSCENES,
                &W_FRAMING,
                &W_LETHAL_SEATS,
                &W_DANGER,
                &W_BLIND,
                &W_LOOP,
                &W_JUMPS,
                &W_ROUTE,
                &W_THRESHOLD,
                &W_CHECKPOINTS,
                &W_LEAVE,
                &W_SEPARATE,
                &W_SHUT_WAYS,
                &W_STRAND,
            ],
            mr,
        )?;
        // It reads the seats, the danger and the blind cells kept above.
        bench.run(&W_LETHAL_GATE, mr())?;
        // spec-0032: the recovery stake's placement table (`DW0525` no route
        // back, `DW0526` no safe footing). Placed after the lethal-volume seat
        // proof because it CONSUMES the volumes as death regions — a volume
        // that strands the party is a worse finding, and it should be reported
        // first.
        let (stake, stake_short) = derived(
            crate::compiler::stake::build(plan, world, campaign_spawn(plan))
                .map_err(BuildFailure::from),
            || None,
        )
        .split();
        bench.refuse_short(
            &W_STAKE_SHORT,
            Reads::of(plan).with(STAKE, &stake),
            &stake_short,
        )?;
        let sr = || mr().with(STAKE, &stake);
        bench.run_group(
            &[
                &W_STEALTH_ZONES,
                &W_STEALTH_ONSET,
                &W_TRAPS,
                &W_PRESS_BODIES,
                &W_SHORTCUTS,
                &W_AMBUSHES,
                &W_TIMED_GATES,
                &W_DISARMS,
                &W_HAZARD_OBSERVABILITY,
            ],
            sr,
        )?;
        // It reads the hazards `world/hazard-observability` keeps.
        bench.run(&W_PACING, sr())?;
        // The critical path's proven routes: a derivation here only where the
        // pulses' stations are read off them for emission; otherwise the
        // checks below derive them for themselves.
        let pulses_declared = !plan.campaign.quests.content.pulses.is_empty();
        let routes_derived: Vec<crate::compiler::nav::LegRoute> = if pulses_declared {
            crate::compiler::notes::mark("critical path routes: start");
            crate::compiler::nav::critical_path_routes(plan, world)
        } else {
            Vec::new()
        };
        let rr = || sr().with(ROUTES_DERIVED, &routes_derived);
        bench.run(&W_ROUTES, rr())?;
        // Each reads the routes or the death plan `world/routes` keeps.
        bench.run_group(
            &[
                &W_DEATH_PLAN,
                &W_DOOR_LEAVES,
                &W_REACH_COMPLETION,
                &W_REACH_FOOTPRINT,
                &W_STAIRS,
            ],
            rr,
        )?;
        // spec-0102: every pulse's derived range over the standable cells of
        // its place, and its listening stations on the critical path's legs.
        // A box nobody can stand in is a shortfall (`DW1084`).
        let (pulse, pulse_short) = if pulses_declared {
            let (gate, verdict) = crate::compiler::pulse::measure(plan, world, &routes_derived);
            Derived::with_short(gate, verdict.err().into_iter().collect()).split()
        } else {
            Derived::whole(crate::compiler::pulse::PulseGate {
                declared: 0,
                rows: Vec::new(),
            })
            .split()
        };
        bench.refuse_short(
            &W_PULSES,
            Reads::of(plan).with(PULSES, &pulse),
            &pulse_short,
        )?;
        bench.run(&W_EXPORT, rr())?;
        bench.run(&W_APPROACH, rr())?;
        d.moves = m;
        d.actor_moves = am;
        d.stake_table = stake;
        d.pulse_gate = Some(pulse);
    }
    let (m, am) = (&d.moves, &d.actor_moves);
    let lr = || wr().with(MOVES, m).with(ACTOR_MOVES, am);
    bench.run_group(
        &[
            &W_CLEARANCE,
            &W_TRAVERSAL,
            &W_DAYLIGHT,
            &W_ENGAGE,
            &W_WINNABILITY,
        ],
        lr,
    )?;
    // spec-0016 §6: resolve and prove each TD lane polyline (DW0386). The
    // proven cells are what `patrol_target` carries, so the squad is only
    // ever sent somewhere it can stand and walk to.
    crate::compiler::notes::mark("lanes + combat: start");
    let (lanes, lanes_short) = derived(
        crate::compiler::nav::plan_lanes(plan, world).map_err(BuildFailure::from),
        BTreeMap::new,
    )
    .split();
    bench.refuse_short(&W_LANES_SHORT, Reads::of(plan), &lanes_short)?;
    bench.run_group(&[&W_COMBAT_PLAN, &W_RESPAWN_SAFETY], || {
        lr().with(LANES, &lanes)
    })?;
    // spec-0022: resolve every `volley` / `collapse`. Volley coverage by
    // construction (one shot per standable kill-zone cell, or DW0442 naming
    // the cell it cannot reach), and a collapse must leave the critical path
    // completable in its SPRUNG state (DW0445) — each a shortfall.
    let (payloads, payloads_short) = derived(
        plan_payload_verbs(plan, world, &w.assembled.blocks),
        PayloadPlans::default,
    )
    .split();
    bench.refuse_short(&W_PAYLOADS_SHORT, Reads::of(plan), &payloads_short)?;
    d.wave_placements = waves;
    d.wave_rings = rings;
    d.lane_routes = lanes;
    d.payload_plans = payloads;
    Ok(d)
}

macro_rules! world_check {
    ($name:ident, $id:literal, $run:ident, [$($code:literal),* $(,)?]) => {
        pub(super) static $name: Check = Check {
            id: $id,
            codes: &[$($code),*],
            run: $run,
        };
    };
}

world_check!(W_GATE_SEAL, "world/gate-seal-ledger", w_gate_seal, []);
world_check!(W_FLUID, "world/fluid-escape", w_fluid, ["DW0318"]);
world_check!(W_SEEPAGE, "world/sea-seepage", w_seepage, ["DW0851"]);
world_check!(
    W_OCEAN_WALK,
    "world/ocean-walk-plane",
    w_ocean_walk,
    ["DW0344"]
);
world_check!(W_BURIAL, "world/piece-exposure", w_burial, ["DW0885"]);
world_check!(W_VALLEY, "world/valley-unclimbable", w_valley, ["DW0854"]);
world_check!(W_BOUNDARY, "world/boundary-safety", w_boundary, ["DW0322"]);
world_check!(W_BOUND, "world/bound", w_bound, ["DW0960"]);
world_check!(
    W_LINK_GATHER,
    "world/link-gathering",
    w_link_gather,
    ["DW0932"]
);
world_check!(
    W_WAVES_SHORT,
    "world/wave-seats",
    refuse_shortfalls_listing,
    ["DW0312", "DW0387"]
);
world_check!(W_FIREWORK, "world/firework", w_firework, ["DW0899"]);
world_check!(W_HOP, "world/hop", w_hop, ["DW1103"]);
world_check!(W_RACE, "world/race", w_race, ["DW1118"]);
world_check!(W_MODE, "world/mode", w_mode, []);
world_check!(
    W_LIGHTNING,
    "world/lightning",
    w_lightning,
    ["DW0958", "DW0959"]
);
world_check!(W_SCULK, "world/sculk", w_sculk, ["DW0999", "DW1001"]);
world_check!(W_DOORS, "world/doors-by-hand", w_doors, []);
world_check!(W_GRADE, "world/grade-ledger", w_grade, []);
world_check!(
    W_WIDTH,
    "world/clear-width",
    w_width,
    ["DW1057", "DW1065", "DW1074"]
);
world_check!(
    W_MOVES_SHORT,
    "world/npc-walks",
    refuse_shortfalls,
    ["DW0307", "DW0410", "DW0488"]
);
world_check!(
    W_ACTOR_MOVES_SHORT,
    "world/actor-walks",
    refuse_shortfalls,
    ["DW0325", "DW0410"]
);
world_check!(
    W_CUTSCENES,
    "world/cutscenes",
    w_cutscenes,
    ["DW0308", "DW0347", "DW0956"]
);
world_check!(W_FRAMING, "world/framing", w_framing, ["DW1033", "DW1034"]);
world_check!(
    W_LETHAL_SEATS,
    "world/lethal-seats",
    w_lethal_seats,
    ["DW0511"]
);
world_check!(
    W_DANGER,
    "world/danger-visible",
    w_danger,
    ["DW0891", "DW0922", "DW0923", "DW0954", "DW1196"]
);
world_check!(W_BLIND, "world/blinding", w_blind, ["DW0943"]);
world_check!(
    W_LOOP,
    "world/loops",
    w_loop,
    ["DW0945", "DW0946", "DW0947", "DW0948"]
);
world_check!(W_JUMPS, "world/declared-jumps", w_jumps, ["DW1041"]);
world_check!(
    W_ROUTE,
    "world/critical-path",
    w_route,
    [
        "DW0311", "DW0317", "DW0426", "DW0510", "DW0544", "DW0546", "DW0850", "DW0932", "DW0991",
        "DW1089", "DW1090", "DW1091", "DW1096", "DW1097", "DW1098", "DW1099", "DW1157"
    ]
);
world_check!(
    W_THRESHOLD,
    "world/threshold-triggers",
    w_threshold,
    ["DW1044"]
);
world_check!(
    W_CHECKPOINTS,
    "world/checkpoints",
    w_checkpoints,
    ["DW0315", "DW0316"]
);
world_check!(
    W_LEAVE,
    "world/bodies-can-leave",
    w_leave,
    ["DW0921", "DW1042", "DW1043", "DW1066"]
);
world_check!(
    W_SEPARATE,
    "world/gates-separate",
    w_separate,
    ["DW1011", "DW1042"]
);
world_check!(
    W_SHUT_WAYS,
    "world/shut-ways-learned",
    w_shut_ways,
    ["DW1042", "DW1053", "DW1054", "DW1193"]
);
world_check!(W_STRAND, "world/strand", w_strand, ["DW0924"]);
world_check!(W_LETHAL_GATE, "world/lethal-gate", w_lethal_gate, []);
world_check!(W_STAKE_SHORT, "world/stake", w_stake, ["DW0525", "DW0526"]);
world_check!(
    W_STEALTH_ZONES,
    "world/stealth-zones",
    w_stealth_zones,
    ["DW0327"]
);
world_check!(
    W_STEALTH_ONSET,
    "world/stealth-onset",
    w_stealth_onset,
    ["DW0355"]
);
world_check!(W_TRAPS, "world/traps", w_traps, ["DW0342"]);
world_check!(
    W_PRESS_BODIES,
    "world/press-bodies",
    w_press_bodies,
    ["DW0426", "DW1059"]
);
world_check!(
    W_SHORTCUTS,
    "world/shortcuts",
    w_shortcuts,
    ["DW0373", "DW0374"]
);
world_check!(W_AMBUSHES, "world/ambushes", w_ambushes, ["DW0376"]);
world_check!(
    W_TIMED_GATES,
    "world/timed-gates",
    w_timed_gates,
    ["DW0378"]
);
world_check!(W_DISARMS, "world/timed-gate-disarms", w_disarms, ["DW0393"]);
world_check!(
    W_HAZARD_OBSERVABILITY,
    "world/hazard-observability",
    w_hazard_observability,
    ["DW0388"]
);
world_check!(
    W_PACING,
    "world/pacing",
    w_pacing,
    ["DW0379", "DW0380", "DW0388"]
);
world_check!(W_ROUTES, "world/critical-path-routes", w_routes, ["DW0314"]);
world_check!(W_DEATH_PLAN, "world/death-plan", w_death_plan, []);
world_check!(
    W_DOOR_LEAVES,
    "world/door-leaves",
    w_door_leaves,
    ["DW1068"]
);
world_check!(
    W_REACH_COMPLETION,
    "world/reach-completion",
    w_reach_completion,
    ["DW0850"]
);
world_check!(
    W_REACH_FOOTPRINT,
    "world/reach-footprint",
    w_reach_footprint,
    ["DW0881"]
);
world_check!(W_STAIRS, "world/stair-orientation", w_stairs, ["DW0430"]);
world_check!(W_PULSES, "world/pulses", w_pulses, ["DW0994", "DW0995"]);
world_check!(
    W_EXPORT,
    "world/exported-paths",
    w_export,
    [
        "DW0300", "DW0311", "DW0314", "DW0317", "DW0426", "DW0461", "DW0510", "DW0544", "DW0546",
        "DW0813", "DW0850", "DW0859", "DW0872", "DW0873", "DW0932", "DW0985", "DW0991", "DW1080",
        "DW1089", "DW1090", "DW1091", "DW1099", "DW1140", "DW1142", "DW1143", "DW1146", "DW1162"
    ]
);
world_check!(W_APPROACH, "world/approach", w_approach, ["DW1025"]);
world_check!(
    W_CLEARANCE,
    "world/body-clearance",
    w_clearance,
    ["DW0450", "DW0451"]
);
world_check!(
    W_TRAVERSAL,
    "world/traversal",
    w_traversal,
    ["DW0452", "DW0453", "DW0454"]
);
world_check!(W_DAYLIGHT, "world/daylight", w_daylight, ["DW0496"]);
world_check!(W_ENGAGE, "world/engagement", w_engage, ["DW0920"]);
world_check!(
    W_WINNABILITY,
    "world/winnability",
    w_winnability,
    ["DW0470", "DW0471", "DW0472", "DW0473", "DW0475"]
);
world_check!(W_LANES_SHORT, "world/lanes", refuse_shortfalls, ["DW0386"]);
world_check!(W_COMBAT_PLAN, "world/combat-plan", w_combat_plan, []);
world_check!(
    W_RESPAWN_SAFETY,
    "world/respawn-safety",
    w_respawn_safety,
    ["DW0478"]
);
world_check!(
    W_PAYLOADS_SHORT,
    "world/payloads",
    refuse_shortfalls,
    ["DW0442", "DW0444", "DW0445", "DW0446", "DW0447"]
);

/// The world-load gate ledger (`compiler::assembled`): what the completability
/// model measured about every gate the layout resolved. Absent for a campaign
/// whose layout resolves no gate anchor, so a file reporting zero sealed gates
/// is a finding rather than an absence.
fn w_gate_seal(r: &Reads, s: &mut Sink) -> Verdict {
    let world = r.get(WORLD);
    if world.has_gate_anchors() {
        s.put_json("validation/gate-seal.json", &world.gate_seal_ledger());
    }
    Ok(())
}

/// `DW0318` over the finished world: fluid that ran out of the built volume.
/// Before the boundary proof, which a flooded column would make lie. The
/// ledger is written whichever way it goes, a bone-dry world included.
fn w_fluid(r: &Reads, s: &mut Sink) -> Verdict {
    crate::compiler::notes::mark("fluid escape: start");
    let fluid_escape = crate::compiler::nav::measure_fluid_escape(r.get(WORLD));
    s.put_json("validation/fluid-escape.json", &fluid_escape.ledger());
    if let Some(e) = fluid_escape.finding() {
        return Err(e.into());
    }
    Ok(())
}

/// The sea-seepage ledger (`DW0851`), measured for the ledger only: the
/// refusal lives inside `verify_boundary_safety`. Keeps the party's walk
/// region for the ocean walk plane.
fn w_seepage(r: &Reads, s: &mut Sink) -> Verdict {
    let world = r.get(WORLD);
    crate::compiler::notes::mark("party walk for seepage: start");
    let party_walk = (*r.demand(&PARTY_REACH)).clone();
    let seepage = crate::compiler::nav::measure_sea_seepage(world, &party_walk);
    s.line(seepage.line());
    s.put_json("validation/sea-seepage.json", &seepage.ledger());
    s.keep(PARTY_WALK, party_walk);
    Ok(())
}

/// **`DW0344`, second arm: no walk cell of a placed piece stands at or below
/// the sea plane** — the backstop for a floor a stage-7 edit carved after
/// placement. The binding prints before the refusal.
fn w_ocean_walk(r: &Reads, s: &mut Sink) -> Verdict {
    crate::compiler::notes::mark("ocean walk plane: start");
    let (sea_walk, findings) = crate::compiler::plan::check_ocean_walk_plane(
        r.plan_erased(),
        r.get(PREFABS),
        r.kept(PARTY_WALK),
    );
    s.line(sea_walk.line());
    if let Some((first, rest)) = findings.split_first() {
        for extra in rest {
            crate::compiler::notes::err(format!("{} [error] build: {}", extra.code, extra.message));
        }
        return Err(BuildFailure::Diagnostic {
            code: crate::compiler::plan::DW_OCEAN_WATERLINE,
            message: first.message.clone(),
        });
    }
    Ok(())
}

/// **`DW0885`: a piece's outside answers for itself, or the world buries it.**
/// The binding prints before the refusal, and every unanswered piece is named.
fn w_burial(r: &Reads, s: &mut Sink) -> Verdict {
    crate::compiler::notes::mark("burial: start");
    let (exposure, findings) = crate::compiler::burial::check(
        r.plan_erased(),
        r.get(PREFABS),
        &r.get(ASSEMBLED).blocks,
        r.get(STRUCTURES),
        r.get(WORLD),
        r.kept(PARTY_WALK),
        None,
    );
    s.line(exposure.line());
    s.put_json("validation/piece-exposure.json", &exposure.to_json());
    s.judged(crate::compiler::burial::DW_PIECE_EXPOSED, exposure.examined);
    for f in findings.iter() {
        s.raise(crate::compiler::failure::Failure::new(
            crate::compiler::burial::DW_PIECE_EXPOSED,
            f.message.clone(),
        ));
    }
    Ok(())
}

/// **The surround bounds the map, proven rather than promised** (`DW0854`): a
/// flood of the same nav model from the surround's own gap-floor cells reaches
/// nothing outward of the crest line.
fn w_valley(r: &Reads, _s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    if let Some(surround) = &plan.surround
        && let Err(cell) = surround.valley.verify_unclimbable(r.get(WORLD))
    {
        return Err(BuildFailure::Diagnostic {
            code: crate::compiler::surround::DW_VALLEY_CLIMB,
            message: format!(
                "the surround's inner slope has grown a standable staircase: a walk \
                 starting on the gap floor stands at [{}, {}, {}], outward of the \
                 crest line, so the landform no longer bounds the map. The generator \
                 leaves nothing standing one block over the gap floor and keeps trees \
                 off the inner wall, so a step up from the floor was put back by \
                 something later — an edit batch, a gravity settle, or a palette \
                 whose blocks are a different height. It flooded from {} standable \
                 gap-floor cells",
                cell[0], cell[1], cell[2], surround.binding.floor_cells,
            ),
        });
    }
    Ok(())
}

/// `DW0322` over the finished world, flooding from where a body can start a
/// walk; the line states what it left out.
fn w_boundary(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, world) = (r.plan_erased(), r.get(WORLD));
    crate::compiler::notes::mark("body starts + boundary safety: start");
    let body_starts = crate::compiler::edit::body_starts(plan, world);
    s.line(format!(
        "boundary-safety binding: {} of {} anchor(s) root the walk region, {} \
         excluded as a station of a scenery place (`reached: false`) no body is put in{}",
        body_starts.roots.len(),
        body_starts.anchors,
        body_starts.excluded.len(),
        if body_starts.excluded.is_empty() {
            String::new()
        } else {
            format!(" ({})", body_starts.excluded.join(", "))
        },
    ));
    crate::compiler::nav::verify_boundary_safety_of(plan, world, &body_starts.roots)?;
    Ok(())
}

/// spec-0092 §10: the boundary and the world agree (`DW0960`).
fn w_bound(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, world) = (r.plan_erased(), r.get(WORLD));
    let region = playable_region_box(plan);
    let returns = boundary_returns(plan);
    let starts = crate::compiler::edit::anchor_starts(plan);
    let (reachable, sea_entry) = if region.is_some() && !returns {
        (
            (*r.demand(&PARTY_REACH)).clone(),
            crate::compiler::nav::open_sea_entry(world, &starts),
        )
    } else {
        (BTreeSet::new(), None)
    };
    let (gate, findings) = crate::compiler::bound::judge(
        &crate::compiler::bound::places(plan),
        region,
        returns,
        &reachable,
        sea_entry,
    );
    s.line(gate.line());
    if let Some(first) = findings.first() {
        return Err(BuildFailure::Diagnostic {
            code: first.code,
            message: first.message.clone(),
        });
    }
    Ok(())
}

/// spec-0092 §10: a link whose root plays a cutscene before the carry takes
/// everyone or no one (`DW0932`): every cell a press reaches from stands in
/// its volume.
fn w_link_gather(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, world) = (r.plan_erased(), r.get(WORLD));
    let gathered: Vec<&crate::compiler::link::LinkPlan> = plan
        .links
        .iter()
        .filter(|l| l.gathered_by.is_some())
        .collect();
    let reachable = if gathered.is_empty() {
        BTreeSet::new()
    } else {
        (*r.demand(&PARTY_REACH)).clone()
    };
    let mut outside_cells = 0usize;
    let presses = crate::compiler::click::PressTargets::new(plan, &plan.critical_path);
    for l in &gathered {
        let cells = crate::compiler::nav::press_cells_outside(world, l, &reachable, &presses);
        outside_cells += cells.len();
        if let Some(first) = cells.first() {
            let listed = cells
                .iter()
                .take(6)
                .map(|c| format!("{c:?}"))
                .collect::<Vec<_>>()
                .join(", ");
            return Err(BuildFailure::Diagnostic {
                code: crate::compiler::plan::DW_TELEPORT_LINK,
                message: format!(
                    "the link `{t}` (`{p}`) carries {b} after the cutscene at `{cs}` \
                     ends, and `cs_end` puts every player on the cell the presser \
                     stood on — so the carry takes everyone or no one. {n} cell(s) a \
                     body can walk to perform the trigger from outside its volume: \
                     {listed}{more}. Pressed from {first:?}, the whole party is put \
                     down there and nobody is carried. Fault: pressed from outside its \
                     volume. Remedy: widen the volume over every cell the press \
                     reaches from, or move the trigger's body where it can be reached \
                     only from inside the volume — its own cell included, which the \
                     volume may not cover (`DW0542`), so the body stands where no \
                     body can stand: over a rail, a post or open water.",
                    t = l.trigger_id,
                    p = l.path,
                    b = l.box_words(),
                    cs = l.gathered_by.as_deref().unwrap_or(""),
                    n = cells.len(),
                    more = if cells.len() > 6 { ", …" } else { "" },
                ),
            });
        }
    }
    s.line(format!(
        "link gathering binding: {} link(s) carried after their root's cutscene, {} \
         press cell(s) outside their volumes over {} walk cell(s)",
        gathered.len(),
        outside_cells,
        reachable.len()
    ));
    Ok(())
}

/// **spec-0068: a firework bursts in open air, clear of every posted body**
/// (`DW0899`), after the seating pass. The line prints before the verdict.
fn w_firework(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    let (binding, findings) = crate::compiler::firework::check(
        plan,
        r.get(WORLD),
        &r.get(ASSEMBLED).blocks,
        campaign_spawn(plan),
        r.get(WAVES),
    );
    s.line(binding.line());
    if binding.declared > 0 {
        s.put_json("validation/firework-gate.json", &binding.to_json());
    }
    refuse_listing(&findings)
}

/// **spec-0136: a hop passes through no block** (`DW1103`).
fn w_hop(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    if !crate::compiler::hop::declares_one(plan) {
        return Ok(());
    }
    let (binding, findings) =
        crate::compiler::hop::check(plan, r.get(WORLD), &r.get(ASSEMBLED).blocks);
    s.line(binding.line());
    s.raise_all(&findings);
    Ok(())
}

/// **spec-0139: every checkpoint of a race can be passed, one at a time**
/// (`DW1118`).
fn w_race(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    if !crate::compiler::nav::race::declares_one(plan) {
        return Ok(());
    }
    let (binding, findings) = crate::compiler::nav::race::check(plan, r.get(WORLD));
    s.line(binding.line());
    refuse_listing(&findings)
}

/// **spec-0140: the modes the build read.** A campaign with no mode prints no
/// line.
fn w_mode(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    if crate::compiler::mode::declares_one(plan) {
        s.line(crate::compiler::mode::gate(plan).line());
    }
    Ok(())
}

/// **spec-0092: a lightning bolt strikes clear of every posted body and every
/// block it would rewrite** (`DW0958`, `DW0959`).
fn w_lightning(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    let (binding, findings) = crate::compiler::lightning::check(
        plan,
        r.get(WORLD),
        &r.get(ASSEMBLED).blocks,
        campaign_spawn(plan),
        r.get(WAVES),
    );
    s.line(binding.line());
    if binding.declared > 0 {
        s.put_json("validation/lightning-gate.json", &binding.to_json());
    }
    refuse_listing(&findings)
}

/// **spec-0100: the sculk family works** (`DW0998`/`DW0999`, `DW1001`).
fn w_sculk(r: &Reads, _s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    crate::compiler::sculk::check(
        plan,
        r.get(WORLD),
        &r.get(ASSEMBLED).blocks,
        campaign_spawn(plan),
        r.get(WAVES),
    )?;
    Ok(())
}

/// spec-0123 §3.1: the set of doors the walk opens by hand, stated.
fn w_doors(_r: &Reads, s: &mut Sink) -> Verdict {
    s.line(delvewright_dsl::blockshape::doors_by_hand().line());
    Ok(())
}

/// spec-0138 §8: the grade's ledger.
fn w_grade(r: &Reads, s: &mut Sink) -> Verdict {
    if let Some(grade) =
        delvewright_dsl::siteplan::grade::GradeBinding::of(r.plan_erased().campaign)
    {
        let sha = super::text::sha256_hex(grade.grade.terrain_rows().as_bytes());
        s.put_json("validation/grade.json", &grade.to_json(&sha));
    }
    Ok(())
}

/// DW1057 (spec-0120): every way's declared clear width is clear; beside it the
/// piece census (spec-0123 §3.5) and the plot program (spec-0125 §5.4,
/// `DW1093`).
fn w_width(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, prefabs, assembled, structures) = (
        r.plan_erased(),
        r.get(PREFABS),
        r.get(ASSEMBLED),
        r.get(STRUCTURES),
    );
    let (binding, refused) =
        crate::compiler::nav::width::check(plan, prefabs, assembled, r.get(PLACEMENTS));
    s.line(binding.line());
    s.put_json("validation/clear-width.json", &binding.to_json());
    s.judged(
        crate::compiler::nav::width::DW_WAY_NARROWED,
        binding.records.len(),
    );
    let census = crate::compiler::nav::census::census(plan, prefabs, &assembled.blocks, structures);
    s.line(census.line());
    s.put_json("validation/piece-census.json", &census.to_json());
    let (plots, unwalked) = crate::compiler::plot::ledger(plan, prefabs, structures);
    s.line(plots.line());
    s.put_json("validation/plot-program.json", &plots.to_json());
    if let Some((first, rest)) = unwalked.split_first() {
        for extra in rest {
            crate::compiler::notes::err(format!("{} [error] build: {}", extra.code, extra.message));
        }
        return Err(BuildFailure::Diagnostic {
            code: crate::compiler::plot::DW_PART_NOT_BUILT,
            message: first.message.clone(),
        });
    }
    s.raise_all(&refused);
    Ok(())
}

/// The cutscene proofs (`DW0308` and its siblings), over the configurations
/// the critical path arrives under. Keeps what they judged for the render
/// plan and the served-distance line.
fn w_cutscenes(r: &Reads, s: &mut Sink) -> Verdict {
    let proof = crate::compiler::nav::check_cutscenes(
        r.plan_erased(),
        r.get(WORLD),
        r.get(MOVES),
        r.get(ACTOR_MOVES),
        r.kept(FRAME_WORLDS),
    )?;
    s.judged(crate::compiler::nav::DW_CUTSCENE_CLIP, proof.judged);
    s.judged(crate::compiler::nav::DW_CAMERA_SPIN, proof.judged);
    s.raise_all(&proof.refused);
    s.keep(CUTSCENE_PROOF, proof);
    Ok(())
}

/// spec-0110: a shot frames its subject (`DW1033`) and a body subject is
/// there to be seen (`DW1034`). Keeps the ledger for `shot-subjects.json`.
fn w_framing(r: &Reads, s: &mut Sink) -> Verdict {
    crate::compiler::notes::mark("framing: start");
    let (ledger, verdict) = crate::compiler::framing::judge(
        r.plan_erased(),
        r.get(WORLD),
        r.get(MOVES),
        r.get(ACTOR_MOVES),
    );
    if !ledger.cutscenes.is_empty() {
        s.line(ledger.line());
        s.keep(SHOT_LEDGER, ledger);
    }
    refuse_listing(&verdict)
}

/// spec-0031: a respawn SEAT inside a lethal volume (`DW0511`), the wave
/// seating with it — before the route proofs, whose refusal would be its
/// symptom.
fn w_lethal_seats(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    let seats = crate::compiler::lethal::check_respawn_seats(
        plan,
        r.get(WORLD),
        campaign_spawn(plan),
        r.get(WAVES),
    )?;
    s.keep(LETHAL_SEATS, seats);
    Ok(())
}

/// spec-0062: **danger is visible, or the engine refuses it** (`DW0891`),
/// and where each seated wave's members can get to (`DW0922`/`DW0923`).
fn w_danger(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    let danger = if plan.lethal_volumes.is_empty() {
        crate::compiler::lethal::DangerVisibility::default()
    } else {
        let (world, blocks) = (r.get(WORLD), &r.get(ASSEMBLED).blocks);
        let wave_lethal = crate::compiler::lethal::wave_reach(plan, world, blocks, r.get(WAVES));
        let (mut binding, verdict) = crate::compiler::lethal::check_danger_is_visible(
            plan,
            world,
            blocks,
            campaign_spawn(plan),
        );
        binding.credit_waves(&wave_lethal);
        s.line(binding.line());
        s.line(wave_lethal.line());
        verdict?;
        s.warn_all(binding.findings());
        s.judged(
            crate::compiler::lethal::DW_WAVE_REACHES_LETHAL,
            wave_lethal.waves,
        );
        s.judged(
            crate::compiler::lethal::DW_WAVE_REACHES_LETHAL_OPENED,
            wave_lethal.waves,
        );
        s.raise_err(wave_lethal.verdict());
        s.put_json("validation/wave-lethal.json", &wave_lethal.to_json());
        binding
    };
    s.keep(DANGER, danger);
    Ok(())
}

/// spec-0085: `DW0943`, **a blinding beside a drop**.
fn w_blind(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    let (blind, verdict) = crate::compiler::blind::check(plan, r.get(WORLD), campaign_spawn(plan));
    s.line(blind.line());
    verdict?;
    s.keep(BLIND, blind);
    Ok(())
}

/// spec-0086 §4: a loop's slab, its closed view, the bodies in its span and
/// its tiling, before the route proofs.
fn w_loop(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    if plan.loops.is_empty() {
        return Ok(());
    }
    let assembled = r.get(ASSEMBLED);
    let (binding, refusal) = crate::compiler::r#loop::check(&crate::compiler::r#loop::Inputs {
        plan,
        world: r.get(WORLD),
        blocks: &assembled.blocks,
        placements: r.get(PLACEMENTS),
        seals: &assembled.gate_seals,
        wave_seats: r.get(WAVES),
    });
    s.line(binding.line());
    s.put_json("validation/loop-gate.json", &binding.to_json());
    if let Some(f) = refusal {
        return Err(f.into());
    }
    Ok(())
}

/// DW1041 (spec-0113 §5.2): every declared jump flown and proven makeable
/// before any route takes one as a move.
fn w_jumps(r: &Reads, s: &mut Sink) -> Verdict {
    let (binding, proven, verdict) =
        crate::compiler::nav::check_declared_jumps(r.plan_erased(), r.get(WORLD));
    s.line(binding.line());
    verdict?;
    s.keep(PROVEN_JUMPS, proven);
    Ok(())
}

/// DW0311 with its binding, and before its verdict the `when` places
/// (`DW0850`), the entry atoms (spec-0148 §7) and the vehicle class
/// (spec-0135 §4). Keeps the legs a link carries.
fn w_route(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, world) = (r.plan_erased(), r.get(WORLD));
    let (route_binding, route_verdict) =
        crate::compiler::nav::check_critical_path_bound(plan, world);
    s.line(route_binding.line());
    let wb = crate::compiler::reach::check_when_places(plan, world)?;
    s.line(wb.line());
    let judged = r.get(ENTRY_JUDGED);
    let eb = crate::compiler::entry::check(plan, world, judged)?;
    s.line(eb.line());
    let (vb, vehicle_verdict) =
        crate::compiler::nav::vehicle::judge_plan_vehicles(plan, world, route_binding.ridden);
    s.line(vb.line());
    for (k, st) in plan.critical_path.iter().enumerate() {
        let crate::compiler::plan::Step::Ride {
            vehicle_id,
            steering_item: Some(item),
            ..
        } = st
        else {
            continue;
        };
        let held = plan.movement.first_held(&[item.as_str()]);
        if held.is_none_or(|h| h > k) {
            return Err(BuildFailure::Diagnostic {
                code: delvewright_dsl::vehicle::VEHICLE_CARRIES_NO_RIDER,
                message: format!(
                    "the critical path rides `{vehicle_id}` at step {k}, and a \
                     rider steers it only holding `{item}` — which {}. A mount \
                     with an empty hand walks where its own AI takes it. Put \
                     `{item}` in every class's kit, or give it by a `give-item` \
                     before the ride.",
                    match held {
                        None => "nothing in the campaign gives".to_string(),
                        Some(h) => format!("the party first holds at step {h}"),
                    }
                ),
            });
        }
    }
    vehicle_verdict?;
    route_verdict?;
    s.keep(LEGS_CARRIED, route_binding.carried);
    Ok(())
}

/// DW1044: a trigger the path performs to pay a flag a later step reads is one
/// every walk to that step enters.
fn w_threshold(r: &Reads, s: &mut Sink) -> Verdict {
    let (binding, verdict) =
        crate::compiler::nav::check_threshold_triggers(r.plan_erased(), r.get(WORLD));
    s.line(binding.line());
    verdict?;
    s.put_json("validation/threshold-gate.json", &binding.to_json());
    Ok(())
}

/// v0.6 checkpoint no-stranding and placement proofs (spec-0012,
/// DW0315/DW0316) and the stealth zones' standable/reachable proofs.
fn w_checkpoints(r: &Reads, _s: &mut Sink) -> Verdict {
    crate::compiler::nav::check_checkpoints(r.plan_erased(), r.get(WORLD))?;
    Ok(())
}

/// DW0921: no place a body can reach from the route is one it cannot leave;
/// spec-0113 §5.4 (`DW1043`): what the campaign gives a player, read for how
/// it moves a body.
fn w_leave(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    crate::compiler::notes::mark("bodies can leave (DW0921): start");
    let (leave_binding, leave_verdict) = crate::compiler::nav::check_bodies_can_leave(
        plan,
        r.get(WORLD),
        playable_region(plan).map(|r| (r.min, r.max)),
    );
    s.line(leave_binding.line());
    s.line(leave_binding.reach.line());
    s.line(
        plan.movement
            .line(leave_binding.configurations, leave_binding.unbounded),
    );
    s.warn_all(plan.movement.findings(leave_binding.unbounded));
    s.line(leave_binding.hatch_line());
    s.line(leave_binding.falls_line());
    leave_verdict?;
    s.put_json("validation/leave-proof.json", &leave_binding.to_json());
    s.put_json(
        "validation/reach-graph.json",
        &leave_binding.reach.to_json(),
    );
    Ok(())
}

/// DW1011: a shut gate separates its two sides.
fn w_separate(r: &Reads, s: &mut Sink) -> Verdict {
    crate::compiler::notes::mark("gates separate: start");
    let (separation, verdict) =
        crate::compiler::nav::check_gates_separate(r.plan_erased(), r.get(WORLD));
    s.line(separation.line());
    verdict?;
    s.put_json("validation/separation-proof.json", &separation.to_json());
    Ok(())
}

/// DW1053/DW1054 (spec-0118): every shut way the party meets says how the
/// player learns it is shut, and the world confirms the word.
fn w_shut_ways(r: &Reads, s: &mut Sink) -> Verdict {
    crate::compiler::notes::mark("shut ways learned: start");
    let (shut_ways, verdict) = crate::compiler::nav::check_shut_ways_learned(
        r.plan_erased(),
        r.get(WORLD),
        r.get(PREFABS),
    );
    s.line(shut_ways.line());
    s.put_json("validation/shut-ways.json", &shut_ways.to_json());
    verdict?;
    s.warn_all(shut_ways.findings());
    Ok(())
}

/// DW0924: a body a `kill` objective waits on cannot get to a place it
/// survives and the party cannot strike it from.
fn w_strand(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, world) = (r.plan_erased(), r.get(WORLD));
    let strand = crate::compiler::strand::check(
        plan,
        world,
        r.get(WAVES),
        &crate::compiler::lethal::stands_at_roots(plan, world, campaign_spawn(plan)),
        playable_region(plan).map(|r| (r.min, r.max)),
    );
    if strand.waves > 0 {
        s.line(strand.line());
    }
    strand.verdict()?;
    if strand.waves > 0 {
        s.put_json("validation/strand.json", &strand.to_json());
    }
    Ok(())
}

/// The lethal volumes' ledger, kept to be counted against the PackTest
/// templates once they are written.
fn w_lethal_gate(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    if plan.lethal_volumes.is_empty() {
        return Ok(());
    }
    let mut g = crate::compiler::lethal::gate(
        plan.campaign,
        &plan.lethal_volumes,
        r.get(WORLD).lethal_cells(),
        *r.kept(LETHAL_SEATS),
        crate::compiler::nav::critical_leg_count(plan),
        r.kept(DANGER).clone(),
    );
    g.blind = r.kept(BLIND).clone();
    s.keep(LETHAL_GATE, g);
    Ok(())
}

/// The recovery stake's shortfall (`DW0525`/`DW0526`) and its ledger.
fn w_stake(r: &Reads, s: &mut Sink) -> Verdict {
    r.get(crate::compiler::check::SHORTFALLS).refuse(s)?;
    if let Some(t) = r.get(STAKE) {
        s.put_json("validation/stake-gate.json", &t.gate.to_json());
    }
    Ok(())
}

/// spec-0014: the stealth zones are standable and reachable (`DW0327`).
fn w_stealth_zones(r: &Reads, _s: &mut Sink) -> Verdict {
    crate::compiler::nav::check_stealth_zones(r.plan_erased(), r.get(WORLD))?;
    Ok(())
}

/// The onset-survivability proof (DW0355): a punishing beat is escapable in
/// `grace_ticks`.
fn w_stealth_onset(r: &Reads, _s: &mut Sink) -> Verdict {
    crate::compiler::nav::check_stealth_onset(r.plan_erased(), r.get(WORLD))?;
    Ok(())
}

/// v0.6 trap completability (spec-0011, DW0342).
fn w_traps(r: &Reads, _s: &mut Sink) -> Verdict {
    crate::compiler::nav::check_traps(r.plan_erased(), r.get(WORLD), r.get(MOVES))?;
    Ok(())
}

/// Every click trigger lands on something (DW0426); its ledger.
fn w_press_bodies(r: &Reads, s: &mut Sink) -> Verdict {
    s.put_json(
        "validation/press-bodies.json",
        &check_trigger_bodies(r.plan_erased())?.to_json(),
    );
    Ok(())
}

/// spec-0016 §2 shortcut doors (DW0373/DW0374).
fn w_shortcuts(r: &Reads, _s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    crate::compiler::nav::check_shortcuts(plan, r.get(WORLD), campaign_spawn(plan))?;
    Ok(())
}

/// spec-0016 §3 ambush counterplay (DW0376).
fn w_ambushes(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    s.raise_err(crate::compiler::nav::check_ambushes(
        plan,
        r.get(WORLD),
        campaign_spawn(plan),
    ));
    Ok(())
}

/// spec-0016 §4 timed gates (DW0378).
fn w_timed_gates(r: &Reads, s: &mut Sink) -> Verdict {
    s.raise_err(crate::compiler::nav::check_timed_gates(
        r.plan_erased(),
        r.get(WORLD),
    ));
    Ok(())
}

/// A timed gate's `disarm` lever is reachable while the gate is shut
/// (DW0393).
fn w_disarms(r: &Reads, _s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    crate::compiler::nav::check_timed_gate_disarms(plan, r.get(WORLD), campaign_spawn(plan))?;
    Ok(())
}

/// The bot's death contract, worded: the plan [`w_routes`] built over the
/// plan with its words erased, its words written from the plan
/// ([`crate::compiler::deathplan::word`]). Reads no world.
fn w_death_plan(r: &Reads, s: &mut Sink) -> Verdict {
    if let Some(dp) = r.kept(DEATH_PLAN) {
        let mut dp = dp.clone();
        crate::compiler::deathplan::word(&mut dp, r.plan());
        s.put_json("validation/death-plan.json", &dp);
    }
    Ok(())
}

/// spec-0016 §4 addendum — hazard observability (DW0388).
fn w_hazard_observability(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    let unobserved =
        crate::compiler::nav::check_hazard_observability(plan, r.get(WORLD), campaign_spawn(plan))?;
    s.keep(UNOBSERVED, unobserved);
    Ok(())
}

/// spec-0016 §7 pacing lints (DW0379, DW0380), reported last.
fn w_pacing(r: &Reads, s: &mut Sink) -> Verdict {
    let mut pacing = crate::compiler::nav::pacing_lints(r.plan_erased(), r.get(WORLD));
    pacing.extend(r.kept(UNOBSERVED).iter().cloned());
    s.warn_late(pacing);
    Ok(())
}

/// The critical path's proven routes, checked standable in the final world
/// (DW0314); the bot's death contract built from them and the stake table;
/// what the furniture exclusion bound. Keeps the routes.
fn w_routes(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, world) = (r.plan_erased(), r.get(WORLD));
    let derived = r.get(ROUTES_DERIVED);
    let routes = if plan.campaign.quests.content.pulses.is_empty() {
        crate::compiler::notes::mark("critical path routes: start");
        crate::compiler::nav::critical_path_routes(plan, world)
    } else {
        derived.clone()
    };
    crate::compiler::nav::verify_exported_routes(world, &routes)?;
    if let Some(dp) = crate::compiler::deathplan::build(
        plan,
        world,
        campaign_spawn(plan),
        r.get(STAKE).as_ref(),
        &routes,
        r.kept(LAYOUT),
    ) {
        s.keep(DEATH_PLAN, Some(dp));
    } else {
        s.keep(DEATH_PLAN, None);
    }
    let furniture = crate::compiler::nav::furniture_binding(
        plan,
        world,
        &routes,
        r.get(MOVES),
        r.get(ACTOR_MOVES),
    );
    s.line(furniture.line());
    s.put_json("validation/furniture-gate.json", &furniture.to_json());
    s.keep(ROUTES, routes);
    Ok(())
}

/// `DW1068`: a walked way that exists only across a leaf its mover cannot
/// set.
fn w_door_leaves(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, world) = (r.plan_erased(), r.get(WORLD));
    let (m, am) = (r.get(MOVES), r.get(ACTOR_MOVES));
    let routes = r.kept(ROUTES);
    let scripted = crate::compiler::traversal::legs(plan, m, am);
    let mut walked: Vec<crate::compiler::nav::WalkedLeg<'_>> = routes
        .iter()
        .map(|r| crate::compiler::nav::WalkedLeg {
            label: format!("the critical path's leg to step {} ({:?})", r.to_step, r.to),
            cells: &r.cells,
            fp: crate::compiler::nav::Footprint::player(),
            may_use: true,
            body: "the party sets it before it moves".to_string(),
        })
        .collect();
    walked.extend(scripted.iter().map(|l| {
        crate::compiler::nav::WalkedLeg {
            label: format!("`{}` `{}` → `{}`", l.verb, l.id, l.to_anchor),
            cells: l.cells,
            fp: plan
                .campaign
                .quests
                .content
                .actors
                .iter()
                .find(|a| l.verb == "move-actor" && a.id.as_str() == l.id)
                .map_or_else(crate::compiler::nav::Footprint::player, |a| {
                    crate::compiler::nav::actor_footprint(plan.campaign, a)
                }),
            may_use: false,
            body: format!("a `{}` body opens no door or trapdoor", l.entity),
        }
    }));
    let (leaves, refusals) = crate::compiler::nav::check_leaves(world, &walked);
    s.line(leaves.line());
    s.put_json("validation/door-leaves.json", &leaves.to_json());
    if let Some((first, rest)) = refusals.split_first() {
        let mut message = first.clone();
        if !rest.is_empty() {
            message.push_str(&format!(
                " {} further way(s) across a leaf in this build:",
                rest.len()
            ));
            for r in rest {
                message.push_str(&format!(" {r};"));
            }
        }
        return Err(BuildFailure::Diagnostic {
            code: crate::compiler::nav::DW_WAY_ACROSS_A_LEAF,
            message,
        });
    }
    Ok(())
}

/// `DW0850`: the volume that completes a `reach` and the footing a body can
/// reach it from are the same place.
fn w_reach_completion(r: &Reads, _s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    crate::compiler::reach::check_reach_completion(
        plan,
        r.get(WORLD),
        r.kept(ROUTES),
        campaign_spawn(plan),
    )?;
    Ok(())
}

/// `DW0881`: nobody completes a `reach` without arriving.
fn w_reach_footprint(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    let (reach_footprint, off_floor) =
        crate::compiler::reach::check_reach_footprint(plan, r.get(WORLD), campaign_spawn(plan));
    s.line(reach_footprint.line());
    off_floor?;
    Ok(())
}

/// Stair orientation (DW0430) over the proven routes.
fn w_stairs(r: &Reads, s: &mut Sink) -> Verdict {
    let routes = r.kept(ROUTES);
    if !routes.is_empty() {
        let route_cells: Vec<Vec<[i32; 3]>> = routes.iter().map(|r| r.cells.clone()).collect();
        s.raise_err(crate::compiler::stairs::check_stair_orientation(
            &r.get(ASSEMBLED).blocks,
            Some(r.plan_erased()),
            &route_cells,
        ));
    }
    Ok(())
}

/// spec-0102: the pulses' binding, a box nobody can stand in refused
/// (`DW1084`), and their findings.
fn w_pulses(r: &Reads, s: &mut Sink) -> Verdict {
    let gate = r.get(PULSES);
    s.line(gate.line());
    r.get(crate::compiler::check::SHORTFALLS).refuse(s)?;
    s.warn_all(gate.findings());
    Ok(())
}

/// The exported paths: the shots (`DW1090`/`DW1091`), the areas (`DW1143`),
/// the censuses (`DW1089`), what each leg swims, every play the critical path
/// performs, the despawns (`DW1140`), the critical path's waypoints, the POV
/// shots, and every story world walked in a world of its own (spec-0108 §4.3).
fn w_export(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, world, assembled) = (r.plan_erased(), r.get(WORLD), r.get(ASSEMBLED));
    let (m, am) = (r.get(MOVES), r.get(ACTOR_MOVES));
    let routes = r.kept(ROUTES);
    let proven_jumps = r.kept(PROVEN_JUMPS);
    // spec-0100 §4.6: the sensors the proven walk sets off, read off the
    // world as placed, carried on the legs that set them off.
    let listening = crate::compiler::sculk::Listening::of(
        &assembled.blocks,
        &crate::compiler::mayhold::account(plan),
    )
    .with_free_bodies(crate::compiler::sculk::free_body_reach(
        plan,
        world,
        &assembled.blocks,
        r.get(WAVES),
    ));
    let shots = crate::compiler::nav::check_shots(plan, world)?;
    s.line(shots.line());
    let areas = crate::compiler::nav::check_areas(plan, world)?;
    s.line(areas.line());
    // A `collect` got by a use on a body owes a stance the use meets the body
    // from (`DW0426`).
    let gathered = crate::compiler::nav::check_gathered(plan, world)?;
    s.line(gathered.line());
    let census = crate::compiler::nav::check_censuses(plan, world)?;
    s.line(census.binding.line());
    let census_cells = census.cells;
    let water = crate::compiler::waypoints::water_json(world, routes);
    s.line(crate::compiler::waypoints::water_line(&water));
    if !routes.is_empty() {
        s.put_json("validation/water.json", &water);
    }
    // A leg that swims was priced at the swim entry, which the gym has not
    // walked: `DW0813` names it (spec-0134 §10).
    if routes.iter().any(|l| !l.water.is_empty()) {
        let table = delvewright_dsl::metrics::Metrics::table();
        let mut reads = delvewright_dsl::metrics::Reads::new();
        let _ = table.swim_ticks_per_block(&mut reads);
        s.warn_all(table.notice(&reads, "build"));
    }
    let mut plays: Vec<crate::compiler::play::Performance> = Vec::new();
    let mut play_supplies: Vec<(String, crate::compiler::flow::PlaySupply)> = Vec::new();
    let mut path_legs: Vec<crate::compiler::nav::ProvenPath> = Vec::new();
    let mut branch_takes: BTreeMap<String, plan::LinkTakes> = BTreeMap::new();
    let mut branch_waypoints: Vec<(String, Value)> = Vec::new();
    // spec-0147 §5.2, §5.3: every play the critical path performs, its legs
    // judged as the path's are and each act's click asked.
    let critical_play_legs = {
        let flow = crate::compiler::flow::Flow::new(plan.campaign);
        let ancestor = |g: usize, s: usize| plan.gate_fired_before(g, s);
        let (perfs, supplies, legs) = prove_path_plays(
            plan,
            world,
            &assembled.blocks,
            &flow,
            &flow.playthrough(),
            &crate::compiler::nav::play::PlayPath {
                slug: "critical-path",
                steps: &plan.critical_path,
                transports: &plan.critical_path_transport,
                region_events: &plan.region_events,
                ancestor: &ancestor,
                armed: &plan.path_firing.armed,
                story: &plan::perform::story_moves(plan, &plan.path_firing, m, am),
            },
        )?;
        plays.extend(perfs);
        play_supplies.extend(supplies);
        legs
    };
    if !routes.is_empty() {
        // DW1140: a despawn the path fires before its actor can stand.
        let (despawns, verdict) = crate::compiler::waypoints::check_despawns(
            plan,
            &plan.critical_path,
            &plan.path_firing,
            routes,
        );
        s.line(despawns.line());
        verdict?;
        let free = crate::compiler::waypoints::free_bodies(
            plan,
            &plan.critical_path,
            &plan.path_firing,
            routes,
        );
        // spec-0150 §3: the legs the bot walks — the path's, with each
        // play's own legs and each `when` row's stance spliced in, in path
        // order.
        let ancestor = |g: usize, s: usize| plan.gate_fired_before(g, s);
        let legs = crate::compiler::nav::exported_legs(
            world,
            routes,
            &plan.critical_path_sneak,
            &crate::compiler::nav::LegSplices {
                plays: &critical_play_legs,
                moved: &moved_stances(
                    plan,
                    world,
                    "critical-path",
                    &plan.critical_path,
                    routes,
                    &plan.path_firing,
                    (m, am),
                )?,
                vias: &when_row_stances(plan, &plan.critical_path),
            },
            &plan.region_events,
            &ancestor,
        )?;
        let (legs, crouched): (Vec<_>, Vec<bool>) = legs.into_iter().unzip();
        crate::compiler::nav::verify_exported_routes(world, &legs)?;
        let doc = crate::compiler::waypoints::waypoints_json(
            plan,
            world,
            &plan.critical_path,
            &legs,
            &listening,
            &free,
            &crouched,
            proven_jumps,
        );
        s.line(crate::compiler::waypoints::vibration_line(&doc, &listening));
        s.put_json("validation/critical-path-waypoints.json", &doc);
    }
    path_legs.push((
        "critical-path".to_string(),
        plan.critical_path.to_vec(),
        routes.clone(),
    ));
    // Visual-tier POV cameras (spec-0003): one first-person shot per
    // corner-thinned waypoint.
    let pov_shots = crate::compiler::render_plan::pov_shots(plan, routes, world);
    // spec-0025 / spec-0108 §4.3: every story world that exports a path gets
    // its own proof and waypoints, keyed by its slug, proven in parallel and
    // folded in row order (ADR-0006).
    crate::compiler::notes::mark("branch worlds: start");
    let rows: Vec<crate::compiler::branch::WorldRow> =
        if crate::compiler::branch::plans_worlds(plan.campaign) {
            crate::compiler::branch::world_rows(plan.campaign)
        } else {
            Vec::new()
        };
    if !rows.is_empty() {
        let flow = crate::compiler::flow::Flow::new(plan.campaign);
        let walked: Vec<&crate::compiler::branch::WorldRow> =
            rows.iter().filter(|w| w.no_path.is_none()).collect();
        let proven = crate::par::map(&walked, |row| {
            prove_branch_world(
                plan,
                world,
                &assembled.blocks,
                &flow,
                row,
                &listening,
                proven_jumps,
                (m, am),
            )
        });
        for row in proven {
            let row = row?;
            for line in row.lines {
                s.line(line);
            }
            plays.extend(row.plays);
            play_supplies.extend(row.play_supplies);
            branch_takes.insert(row.slug.clone(), row.takes);
            if let Some(w) = row.waypoints {
                branch_waypoints.push((row.slug.clone(), w));
            }
            path_legs.push((row.slug, row.steps, row.routes));
        }
    }
    s.keep(PLAYS, plays);
    s.keep(PLAY_SUPPLIES, play_supplies);
    s.keep(PATH_LEGS, crate::compiler::nav::ProvenPaths::new(path_legs));
    s.keep(BRANCH_TAKES, branch_takes);
    s.keep(BRANCH_WAYPOINTS, branch_waypoints);
    s.keep(POV_SHOTS, pov_shots);
    s.keep(CENSUS_CELLS, census_cells);
    Ok(())
}

/// `DW1025`: a body the party talks to faces the party as they walk up, or
/// watches them — over every configuration's walked legs.
fn w_approach(r: &Reads, s: &mut Sink) -> Verdict {
    crate::compiler::notes::mark("approach check: start");
    let (binding, findings) =
        crate::compiler::approach::check(r.plan_erased(), r.kept(PATH_LEGS), r.get(MOVES));
    s.line(binding.line());
    s.judged(
        crate::compiler::approach::DW_BACK_TO_THE_PARTY,
        binding.talks,
    );
    s.raise_all(&findings);
    Ok(())
}

/// Body clearance (DW0450/DW0451): no NPC or actor body occupies block
/// geometry, at its anchor or along a walked leg.
fn w_clearance(r: &Reads, s: &mut Sink) -> Verdict {
    crate::compiler::notes::mark("body clearance: start");
    match crate::compiler::clearance::check_body_clearance(
        r.plan_erased(),
        r.get(WORLD),
        r.get(MOVES),
        r.get(ACTOR_MOVES),
    ) {
        Ok(findings) => s.warn_all(findings),
        Err(f) => s.raise(f),
    }
    Ok(())
}

/// The move that got a body there is one the body can make (DW0452/DW0453);
/// the traversal ledger.
fn w_traversal(r: &Reads, s: &mut Sink) -> Verdict {
    crate::compiler::notes::mark("traversal: start");
    let (warnings, gate) = crate::compiler::traversal::check_traversal(
        r.plan_erased(),
        r.get(WORLD),
        r.get(MOVES),
        r.get(ACTOR_MOVES),
    )?;
    s.warn_all(warnings);
    s.put_json("validation/traversal-gate.json", &gate.to_json());
    Ok(())
}

/// The sun does not fight the party's battle for it (DW0496).
fn w_daylight(r: &Reads, s: &mut Sink) -> Verdict {
    s.raise_err(crate::compiler::daylight::check_daylight_staging(
        r.plan_erased(),
        r.get(WORLD),
        &r.get(ASSEMBLED).blocks,
        r.get(WAVES),
    ));
    Ok(())
}

/// The body will fight at all (DW0920).
fn w_engage(r: &Reads, s: &mut Sink) -> Verdict {
    let (engage, refused) = crate::compiler::engage::check_engagement(
        r.plan_erased(),
        r.get(WORLD),
        &r.get(ASSEMBLED).blocks,
        r.get(WAVES),
    );
    s.line(engage.line());
    if let Some(e) = refused {
        return Err(e.into());
    }
    Ok(())
}

/// spec-0023 §2: the winnability arithmetic, over every mandatory fight.
fn w_winnability(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    if crate::compiler::combat::mandatory_fights(plan).any() {
        s.warn_all(crate::compiler::combat::check_winnability(
            plan,
            r.get(WORLD),
            r.get(WAVES),
        )?);
    }
    Ok(())
}

/// The bot ladder's combat plan (spec-0023 §1), with the run-backs measured
/// over every exported path.
fn w_combat_plan(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, world) = (r.plan_erased(), r.get(WORLD));
    if crate::compiler::combat::has_encounters(plan)
        || crate::compiler::combat::mandatory_fights(plan).any()
    {
        let mandatory = crate::compiler::combat::encounters(plan);
        let sources = crate::compiler::nav::aggro_sources(plan, world, r.get(WAVES), r.get(LANES));
        let empty = crate::compiler::nav::ProvenPaths::default();
        let path_legs = if r.has_kept(PATH_LEGS) {
            r.kept(PATH_LEGS)
        } else {
            &empty
        };
        let legs: Vec<crate::compiler::combat::PathLegs<'_>> = path_legs
            .iter()
            .map(|(label, steps, routes)| crate::compiler::combat::PathLegs {
                label: label.clone(),
                steps,
                routes,
            })
            .collect();
        let run_backs = crate::compiler::combat::run_backs(plan, world, &legs, &sources);
        s.put_json(
            "validation/combat-plan.json",
            &crate::compiler::combat::combat_plan_json(
                plan,
                &mandatory,
                &run_backs,
                r.kept(LAYOUT),
            ),
        );
    }
    Ok(())
}

/// spec-0016 §1: the RESPAWN-POINT safe zone (DW0478).
fn w_respawn_safety(r: &Reads, s: &mut Sink) -> Verdict {
    let respawn_safety = crate::compiler::nav::check_respawn_safe_zone(
        r.plan_erased(),
        r.get(WORLD),
        r.get(WAVES),
        r.get(LANES),
    )?;
    s.put_json("validation/respawn-safety.json", &respawn_safety.to_json());
    Ok(())
}

/// **The steps a path's stance moves off the end of the leg into it**
/// (spec-0150 §3), in path order: a press the click question makes from
/// another cell ([`plan::perform::Ctx::relocated`]) and a lapse waited on a
/// cell short of where its leg ends ([`super::manifest::lapse_stand`]) —
/// the stances the exported steps name, read from the one place each is
/// decided.
fn moved_stances(
    plan: &Plan,
    world: &crate::compiler::nav::World,
    slug: &str,
    steps: &[plan::Step],
    routes: &[crate::compiler::nav::LegRoute],
    firing: &plan::PathFiring,
    (moves, actor_moves): BodyMoves<'_>,
) -> Result<Vec<(usize, [i32; 3])>, crate::compiler::failure::Failure> {
    let mut out = plan::perform::Ctx::new(plan, world, slug, steps, routes)
        .with_story(plan::perform::story_moves(plan, firing, moves, actor_moves))
        .relocated()?;
    for (i, s) in steps.iter().enumerate() {
        let plan::Step::Expire { aboard: None, .. } = s else {
            continue;
        };
        let end = routes
            .iter()
            .rev()
            .find(|l| l.to_step == i)
            .and_then(|l| l.cells.last().copied());
        if let (Some(stand), Some(end)) = (
            super::manifest::lapse_stand(i, steps, &firing.keep_out, routes),
            end,
        ) && stand != end
        {
            out.push((i, stand));
        }
    }
    out.sort_by_key(|(i, _)| *i);
    Ok(out)
}

/// The story's planned walks of its NPCs and of its actors.
type BodyMoves<'a> = (
    &'a [crate::compiler::nav::MovePlan],
    &'a [crate::compiler::nav::ActorMovePlan],
);

/// **The stances a `when` step's rows are made from** (spec-0150 §3, spec-0148
/// §7.2), per step of `steps`: each row the step owes an act
/// ([`crate::compiler::entry::owed`]) with a stance of its own fixed by the
/// build, in row order — the stances the exported step walks to before its
/// own place.
fn when_row_stances(plan: &Plan, steps: &[plan::Step]) -> Vec<(usize, Vec<[i32; 3]>)> {
    let owes = crate::compiler::entry::owed(steps, plan.entry_assembled.as_ref());
    let Some(stances) = plan.act_stances.as_ref() else {
        return Vec::new();
    };
    steps
        .iter()
        .enumerate()
        .filter_map(|(i, s)| {
            let plan::Step::When { of, sets, .. } = s else {
                return None;
            };
            let vias: Vec<[i32; 3]> = sets
                .iter()
                .enumerate()
                .filter(|(k, e)| {
                    owes[i][*k] && e.input != delvewright_dsl::blockshape::PlayerInput::Touch
                })
                .filter_map(|(k, _)| stances.get(&plan::EntrySet::stance_key(of, k)).copied())
                .collect();
            (!vias.is_empty()).then_some((i, vias))
        })
        .collect()
}

/// What [`prove_path_plays`] answers: the performances proven, and per
/// performance the supply of each item, by path slug.
type PathPlays = (
    Vec<crate::compiler::play::Performance>,
    Vec<(String, crate::compiler::flow::PlaySupply)>,
    Vec<crate::compiler::nav::play::PlayLegs>,
);

/// **Every play `path` performs, proven** (spec-0147 §5): the debts the flow
/// model's walk of `walk` pays, each at the `when` step it is for, with the
/// legs and clicks [`crate::compiler::nav::play::prove_plays`] judges and the
/// supply of each item [`crate::compiler::flow::Flow::supply`] answers.
fn prove_path_plays(
    plan: &Plan,
    world: &crate::compiler::nav::World,
    blocks: &crate::compiler::blockstate::BlockMap,
    flow: &crate::compiler::flow::Flow,
    walk: &crate::compiler::flow::Playthrough,
    path: &crate::compiler::nav::play::PlayPath<'_>,
) -> Result<PathPlays, BuildFailure> {
    if plan.campaign.quests.content.plays.is_empty() {
        return Ok((Vec::new(), Vec::new(), Vec::new()));
    }
    let debts = flow.play_debts(walk);
    let slots = crate::compiler::play::slots(path.steps, &debts).map_err(|why| {
        BuildFailure::Diagnostic {
            code: plan::DW_BUILD,
            message: format!(
                "internal invariant violation on `{}`: {why}. The path builder and the flow \
                 model disagree on where a play is performed. This is a compiler bug; stop and \
                 escalate",
                path.slug
            ),
        }
    })?;
    let (perfs, legs) = crate::compiler::nav::play::prove_plays(plan, world, blocks, path, &slots)
        .map_err(|f| BuildFailure::Diagnostic {
            code: f.code,
            message: f.message,
        })?;
    let supplies = flow
        .supply(walk)
        .plays
        .into_iter()
        .map(|s| (path.slug.to_string(), s))
        .collect();
    Ok((perfs, supplies, legs))
}

/// One story world's proven walk (spec-0108 §4.3): what [`prove_world`]'s
/// branch rows fold, in row order.
struct BranchWorld {
    slug: String,
    takes: plan::LinkTakes,
    waypoints: Option<Value>,
    steps: Vec<plan::Step>,
    routes: Vec<crate::compiler::nav::LegRoute>,
    plays: Vec<crate::compiler::play::Performance>,
    play_supplies: Vec<(String, crate::compiler::flow::PlaySupply)>,
    /// The binding lines it says, said by the fold in row order: a line said
    /// from a parallel row would print in the order the rows happened to
    /// finish.
    lines: Vec<String>,
}

/// **One story world, walked in a world of its own** (spec-0108 §4.3,
/// spec-0083 §6, spec-0025): its path built, its own links taken and spliced
/// in, every walked leg proven routable under its own gate seals (`DW0311`),
/// its routes planned and checked standable (`DW0314`), and its waypoint
/// artifact written. It reads nothing another row computes, which is what lets
/// [`prove_world`] prove the rows in parallel and fold them in row order.
#[allow(clippy::too_many_arguments)]
fn prove_branch_world(
    plan: &Plan,
    world: &crate::compiler::nav::World,
    blocks: &crate::compiler::blockstate::BlockMap,
    flow: &crate::compiler::flow::Flow,
    row: &crate::compiler::branch::WorldRow,
    listening: &crate::compiler::sculk::Listening,
    proven_jumps: &[crate::compiler::nav::ProvenJump],
    bodies: BodyMoves<'_>,
) -> Result<BranchWorld, BuildFailure> {
    let r = &row.realized;
    let widx = row.k;
    let who = row.label();
    crate::compiler::notes::mark(&format!("branch world {who}: start"));
    let label = |e: Failure| Failure {
        code: e.code,
        message: format!("{who}: {}", e.message),
    };
    let branch_fail = |e: plan::PlanError| BuildFailure::Diagnostic {
        code: e.failure.code,
        message: format!("{who}: {}", e.failure.message),
    };
    let unlinked = plan
        .branch_critical_path(flow, &flow.story_playthrough(widx))
        .map_err(branch_fail)?;
    // The branch's own links (spec-0083 §6): taken over its own steps and gate
    // model, then spliced into its path.
    let (unlinked_events, unlinked_ancestors) = plan.branch_gate_model(&unlinked);
    let takes = if plan.links.is_empty()
        && !unlinked_events.has_keep_out()
        && plan.vehicles.is_empty()
        && !crate::compiler::nav::presses_again(&unlinked.steps)
    {
        plan::LinkTakes::default()
    } else {
        let (region_events, ancestors) = (unlinked_events, unlinked_ancestors);
        let ancestor =
            |g: usize, s: usize| g == 0 || ancestors.get(&s).is_some_and(|a| a.contains(&g));
        crate::compiler::nav::take_branch_links(
            plan,
            world,
            campaign_spawn(plan),
            &unlinked,
            &region_events,
            &ancestor,
        )
        .map_err(label)?
    };
    let cp = if takes.is_empty() {
        unlinked
    } else {
        plan.branch_critical_path_linked(flow, &flow.story_playthrough(widx), &takes)
            .map_err(branch_fail)?
    };
    crate::compiler::notes::mark("branch world: path built and links taken");
    let (region_events, ancestors) = plan.branch_gate_model(&cp);
    let ancestor = |g: usize, s: usize| g == 0 || ancestors.get(&s).is_some_and(|a| a.contains(&g));
    crate::compiler::nav::check_branch_path(
        plan,
        world,
        campaign_spawn(plan),
        &cp,
        &region_events,
        &ancestor,
    )
    .map_err(label)?;
    crate::compiler::notes::mark("branch world: path checked");
    let mut lines = Vec::new();
    if !plan.vehicles.is_empty() {
        lines.push(format!(
            "vehicle binding, {who}: {} ride leg(s) on its path",
            cp.steps
                .iter()
                .filter(|s| matches!(s, plan::Step::Ride { .. }))
                .count()
        ));
    }
    let routes = crate::compiler::nav::branch_path_routes(
        world,
        campaign_spawn(plan),
        &cp.steps,
        &cp.transport_by_step,
        plan.act_stances.as_ref(),
        &region_events,
        &ancestor,
    );
    crate::compiler::nav::verify_exported_routes(world, &routes).map_err(label)?;
    crate::compiler::notes::mark("branch world: routes planned and verified");
    if !routes.is_empty() {
        crate::compiler::waypoints::check_despawns(plan, &cp.steps, &cp.firing, &routes)
            .1
            .map_err(label)?;
    }
    // spec-0147 §5.2, §5.3: every play this world's path performs.
    let (plays, play_supplies, play_legs) = prove_path_plays(
        plan,
        world,
        blocks,
        flow,
        &flow.story_playthrough(widx),
        &crate::compiler::nav::play::PlayPath {
            slug: &r.branch.slug,
            steps: &cp.steps,
            transports: &cp.transport_by_step,
            region_events: &region_events,
            ancestor: &ancestor,
            armed: &cp.firing.armed,
            story: &plan::perform::story_moves(plan, &cp.firing, bodies.0, bodies.1),
        },
    )
    .map_err(|e| match e {
        BuildFailure::Diagnostic { code, message } => BuildFailure::Diagnostic {
            code,
            message: format!("{who}: {message}"),
        },
        other => other,
    })?;
    // spec-0150 §3: the legs the bot walks, each play's and each `when`
    // row's stance spliced in.
    let waypoints = if routes.is_empty() {
        None
    } else {
        let legs = crate::compiler::nav::exported_legs(
            world,
            &routes,
            &cp.sneak_by_step,
            &crate::compiler::nav::LegSplices {
                plays: &play_legs,
                moved: &moved_stances(
                    plan,
                    world,
                    &r.branch.slug,
                    &cp.steps,
                    &routes,
                    &cp.firing,
                    bodies,
                )
                .map_err(label)?,
                vias: &when_row_stances(plan, &cp.steps),
            },
            &region_events,
            &ancestor,
        )
        .map_err(label)?;
        let (legs, crouched): (Vec<_>, Vec<bool>) = legs.into_iter().unzip();
        crate::compiler::nav::verify_exported_routes(world, &legs).map_err(label)?;
        let free = crate::compiler::waypoints::free_bodies(plan, &cp.steps, &cp.firing, &routes);
        Some(crate::compiler::waypoints::waypoints_json(
            plan,
            world,
            &cp.steps,
            &legs,
            listening,
            &free,
            &crouched,
            proven_jumps,
        ))
    };
    Ok(BranchWorld {
        slug: r.branch.slug.clone(),
        takes,
        waypoints,
        steps: cp.steps,
        routes,
        plays,
        play_supplies,
        lines,
    })
}
