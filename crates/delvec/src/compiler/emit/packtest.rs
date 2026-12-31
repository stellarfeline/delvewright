//! The compiler-generated PackTest suite (spec-0003): the batch model every
//! template is written against — the header, the pinned dummy, the gate drive,
//! the guards, the preamble — the ordered list of object emitters the suite is
//! assembled from, and the ordered list of per-object watch claims (`DW0811`).
//! Each object's own templates live in the module named for it.

use super::*;

mod actor;
mod assembly;
mod atmosphere;
mod board;
mod boundary;
mod cast;
mod checkpoint;
mod class;
mod confirm;
mod creator;
mod cutscene;
mod dialogue;
mod economy;
pub(super) mod ending;
mod engage;
mod guidance;
mod healthbar;
mod holders;
mod lane;
mod lethal;
mod race;
pub(super) use lethal::emitted_lethal_templates;
mod lightning;
mod limit;
mod r#loop;
mod loot;
mod mode;
mod moves;
mod music;
mod npc;
mod objective;
mod onkill;
mod party;
mod pulse;
mod quest;
mod seal;
mod sequence;
mod shortcut;
mod standin;
mod standing;
mod teleport;
mod timed_gate;
mod trap;
mod trigger;
mod variant;
mod vehicle;
mod watching;
mod wave;
mod world;

/// The party ledger at the campaign's start, objective → value: the lines of
/// [`quest::fresh_ledger`], the one authority on it, read back (a later line
/// for one objective wins, as it does on the server).
pub(super) fn start_ledger(plan: &Plan) -> BTreeMap<String, i32> {
    let mut start = BTreeMap::new();
    for line in quest::fresh_ledger(plan) {
        let t: Vec<&str> = line.split_whitespace().collect();
        if let ["scoreboard", "players", "set", h, obj, v] = t.as_slice()
            && *h == plan::PARTY
            && let Ok(v) = v.parse::<i32>()
        {
            start.insert((*obj).to_string(), v);
        }
    }
    start
}

/// What the build's proofs established that the suite stands its templates on:
/// each locked strike's plan (spec-0094) and each watcher's drawable cell
/// (spec-0101). They travel from the proof to the template, never re-derived.
#[derive(Clone, Copy)]
pub(super) struct Proved<'a> {
    /// The locked strikes' plans, as `assembly::check` proved them.
    pub(super) asm_locks: &'a crate::compiler::assembly::Locks,
    /// The watchers, as `watching::prove` judged them.
    pub(super) watch_binding: &'a crate::compiler::watching::WatchBinding,
    /// Every container cell of the built world and its block, as the container
    /// census read them.
    pub(super) containers: &'a BTreeMap<[i32; 3], String>,
    /// Every holder entity with what the engine owns about it (spec-0111).
    pub(super) holders: &'a [crate::compiler::holders::OwnedHolder],
    /// The campaign's guidance (spec-0104 §6–§8).
    pub(super) guide: &'a super::guidance::Guide,
    /// The build's chrome, for the keys the journal's pages carry.
    pub(super) chrome: &'a delvewright_dsl::Chrome,
    /// Every trap's dispense act, as `dispense::resolve` resolved it.
    pub(super) dispense: &'a crate::compiler::dispense::Acts,
    /// Every path the build proved: the critical path and each story world's.
    pub(super) paths: &'a [crate::compiler::nav::ProvenPath],
}

/// Emit the compiler-generated PackTest suite (spec-0003). PackTest (misode,
/// 2.4.0 for MC 1.21.11) auto-discovers `*.mcfunction` files under
/// `data/<ns>/test/`; each is one game test driven by `# @…` directive comments,
/// with `assert`/`await`/`succeed`/`fail` commands the mod adds. Run headlessly
/// with `-Dpacktest.auto` (exit code = failed tests). These functions use
/// PackTest-only commands and run on the modded validation server, so they are
/// exempt from the vanilla command-tree validator (see `is_vanilla_function`).
pub(super) fn emit_packtest(
    plan: &Plan,
    out: &mut BuildOutput,
    moves: &[crate::compiler::nav::MovePlan],
    actor_moves: &[crate::compiler::nav::ActorMovePlan],
    waves: &WaveGeometry<'_>,
    payloads: &PayloadPlans,
    proved: &Proved<'_>,
) -> Skips {
    let mut skips = Skips::new();
    let Proved {
        asm_locks,
        watch_binding,
        containers,
        holders,
        guide,
        chrome,
        dispense,
        paths,
    } = *proved;
    let ns = &plan.namespace;
    put_json(
        out,
        "packtest-datapack/pack.mcmeta",
        &json!({
            "pack": {
                "description": format!("Delvewright PackTest suite: {ns}"),
                "min_format": PACK_FORMAT,
                "max_format": PACK_FORMAT,
            }
        }),
    );

    quest::emit_campaign_packtest(plan, out, moves, actor_moves, paths);
    world::emit_sealed_state_packtest(plan, out);
    world::emit_world_rules_packtest(plan, out);
    world::emit_declared_difficulty_packtest(plan, out);

    // spec-0082: per assembly, the body it spawns, every hit counter that rides
    // its hitbox, and its landing. Emits nothing for a campaign with none.
    assembly::emit_assembly_packtests(plan, asm_locks, out, &mut skips);

    // v0.3: one focused mechanism test per gameplay verb present in the campaign,
    // plus a flag-gate test. Each drives the compiler-generated mechanic functions
    // on a dummy player (no real combat / advancement events needed) and asserts
    // the objective scoreboard. Emits nothing for a v0.2 campaign.
    objective::emit_verb_packtests(plan, out, holders);
    // spec-0080 §5.2: the server holds the biome each carried place declares,
    // and every repaint moves it — inside the volume and not outside.
    atmosphere::emit_atmosphere_packtests(plan, out);
    // spec-0109 §5.3: a cutscene's own music — its paint, restore, interrupt
    // and restart functions leave every painted cell at its base.
    music::emit_music_packtests(plan, out, moves, actor_moves);

    creator::emit_creator_packtests(plan, out);

    // The dialogue trigger must survive a second use with NO tick in between —
    // the singleplayer pause-freeze contract. Emits nothing for a campaign with no
    // terminal dialogue option.
    dialogue::emit_dialogue_trigger_packtest(plan, out);
    cast::emit_cast_packtests(plan, out, &mut skips);

    // v0.4: prop-on-activation, despawn removes body+hitbox, move arrives at
    // target. Emits nothing when the campaign uses none of them.
    npc::emit_v04_packtests(plan, out, moves, &mut skips);

    // round-8: two flag-gated click triggers on one NPC hitbox must both be
    // reachable. Emits nothing without such a pair.
    trigger::emit_shared_hitbox_packtest(plan, out, &mut skips);

    // The class trigger is one-shot per player. Emitted for every campaign
    // that declares a class, i.e. every campaign.
    class::emit_class_seal_packtest(plan, out);

    // A sealed gate carries the hitboxes its right-click answer rides.
    // Emits nothing for a campaign that seals no gate.
    seal::emit_seal_packtest(plan, out);

    // v0.6: boundary return / never-move-inside (spec-0013). Emits nothing without
    // a boundary.
    boundary::emit_boundary_packtest(plan, out);
    boundary::emit_night_vision_packtest(plan, out);
    lightning::emit_lightning_packtests(plan, out);
    // spec-0136: every declared hop moves its body and returns it. Emits
    // nothing for a campaign that declares no hop.
    moves::emit_hop_packtests(plan, out);
    standin::emit_standin_packtest(plan, out);
    cutscene::emit_cutscene_return_packtests(plan, out);

    // v0.6: checkpoint respawn contract + stealth kill/spare judge (spec-0012 /
    // spec-0014). Emits nothing when the campaign uses neither.
    checkpoint::emit_v06_packtests(plan, out, &mut skips);

    // spec-0031 lethal volumes: the runtime half — per volume its kill and
    // wording templates, and a staged volume's shut half.
    lethal::emit_lethal_packtests(plan, out, &mut skips);
    r#loop::emit_loop_packtests(plan, out, &mut skips);
    // spec-0102: a pulse's open edge, its cut and its re-arm. Emits nothing for
    // a campaign that declares no pulse.
    pulse::emit_pulse_packtests(plan, out, &mut skips);
    // spec-0135: a vehicle's seat and re-seat. Emits nothing for a campaign
    // that declares no vehicle.
    vehicle::emit_vehicle_packtests(plan, out);
    // spec-0135 §13: a board's places. Emits nothing without a board that
    // places a named body.
    board::emit_board_packtests(plan, out);
    // spec-0139: a race's credit in order and its refusal of a skip. Emits
    // nothing for a campaign that declares no race.
    race::emit_race_packtests(plan, out);
    // spec-0140: what a mode holds, gives back, and that it is left. Emits
    // nothing for a campaign that declares no mode.
    mode::emit_mode_packtests(plan, out);
    economy::emit_economy_packtests(plan, out, &mut skips);
    // spec-0076: a standing party datum's line follows the party value. Emits
    // nothing for a campaign whose standing datum, if any, is per-player.
    standing::emit_standing_packtests(plan, out);

    // spec-0108 §6.2: per (ending, witness world), the world after the final
    // scene holds every change its aftermath declares. Emits nothing for an
    // ending no world reaches or whose scene changes nothing.
    ending::emit_ending_packtests(plan, out);

    // spec-0031 teleport: the runtime half of TOTALITY, one template per teleport.
    teleport::emit_teleport_packtests(plan, out);
    // …and the runtime half of the fixture class (`DW0545`), one template per
    // (teleport × stake) pair — the one defect in this family that has no
    // compile-time form at all.
    teleport::emit_fixture_packtests(plan, out);

    // v0.6 (spec-0014): actor spawn/despawn (kill vs vanish), move-actor arrival,
    // unleash swap. Emits nothing for a campaign with no actors.
    actor::emit_v06_actor_packtests(plan, out, actor_moves);
    // spec-0101 §5.3: per watching body, the turn, the hold and (for a class
    // watch) the filter; per watching body with a walk, the yield. Emits nothing
    // for a campaign that declares no watcher.
    watching::emit_watch_packtests(plan, out, moves, actor_moves, watch_binding);
    // v0.6: trap payload loads into the dispenser; a disarm empties it (spec-0011).
    // Emits nothing when the campaign declares no traps.
    trap::emit_trap_packtests(plan, out);
    // spec-0146 §7: the dispenser fires by command, one round per call, and
    // an empty one fires nothing. Emits nothing when no trap dispenses.
    trap::emit_trap_fire_packtest(plan, out, dispense);
    // The gate's own template, independent of the dispenser one: a campaign
    // whose gated trap carries a command payload and no dispenser still owes it.
    trap::emit_trap_gate_packtest(plan, out, &mut skips);
    trap::emit_payload_packtests(plan, out, payloads);
    // spec-0016 §1: resting at a bonfire moves the party respawn point and
    // re-seats its `respawns_on_rest` waves. Emits nothing without a bonfire.
    // The tag census really counts the wave, and only the wave.
    wave::emit_wave_census_packtest(plan, out, waves.placements);
    checkpoint::emit_bonfire_packtests(plan, out);
    // spec-0016 §1: a re-seated wave comes back
    // STATIONED — at its lane start / anchor, in its routed state, with no trace
    // of the previous life's feral release. Emits nothing without a bonfire and
    // a `respawns_on_rest` wave.
    checkpoint::emit_reseat_stationed_packtest(plan, out, waves.placements, waves.lanes);
    // spec-0016 §1: the UNDEFEATED re-seat — an elite
    // the party is still fighting is deleted and stood up fresh on its origin;
    // one they finished stays finished. Emits nothing without a bonfire and a
    // hostile actor / billed wave.
    checkpoint::emit_reseat_undefeated_packtests(plan, out);
    // A removal the compiler performs yields nothing: the unleash and every
    // re-seat, on a body that declares a drop. Emits nothing without a bonfire
    // and a re-seated body that declares one.
    checkpoint::emit_reseat_yields_nothing_packtest(plan, out, waves.placements);
    // spec-0073: every declared health bar, driven through its real refresh.
    // Emits nothing for a campaign that declares no bar.
    healthbar::emit_health_bar_packtests(plan, out, waves.placements);
    // spec-0016 §1: rest and save-only really differ.
    checkpoint::emit_bonfire_option_packtest(plan, out);
    checkpoint::emit_bonfire_mend_packtest(plan, out);
    // spec-0016 §2: the shortcut really opens, and opens exactly once.
    shortcut::emit_shortcut_packtest(plan, out);
    // spec-0016 §4: the clock really alternates the gate region.
    timed_gate::emit_timed_gate_packtest(plan, out);
    // spec-0133 §8: every limit expires at its tick and never after a done.
    limit::emit_limit_packtests(plan, out);
    // Per-object bodies whose family the suite claims whole (DW0811): every
    // declared wave's own kill reward, every declared objective's own activation,
    // every declared class's own apply. Each emits nothing for a campaign that
    // declares none of its mechanic.
    wave::emit_kill_reward_packtests(plan, out, waves.placements);
    // spec-0074: every fight that declares an `on_kill` — a credited kill pays,
    // an uncredited death and a compiler removal do not, and a rest tells the
    // two `fires` values apart. Emits nothing for a campaign with no bundle.
    onkill::emit_kill_pays_packtests(plan, out, waves.placements);
    objective::emit_objective_activation_packtests(plan, out, proved.holders);
    // spec-0104 §6–§8: the compass, the journal and every highlight, driven on
    // the dummy. Each emits nothing for a campaign without its surface.
    guidance::emit_compass_packtests(plan, out, guide);
    guidance::emit_compass_wave_packtest(plan, out, guide);
    guidance::emit_journal_packtests(plan, out, guide, chrome);
    guidance::emit_highlight_packtests(plan, out, guide, &mut skips);
    guidance::emit_highlight_spent_packtests(plan, out, guide, &mut skips);
    class::emit_class_apply_packtests(plan, out);
    npc::emit_npc_talk_packtests(plan, out);
    // Every environment trigger's own bundle, plus a presser's dispatch and
    // re-arm. Before this the presser bodies were the only per-object bodies in
    // the gallery the suite never executed at ANY depth — not driven, not even
    // reached transitively. Emits nothing for a campaign with no trigger.
    trigger::emit_env_trigger_packtests(plan, out, &mut skips);
    // spec-0145 §5.3: each `when` trigger the engine derives fires on its
    // condition turning true, and not before.
    trigger::emit_when_trigger_packtests(plan, out, &mut skips);
    // spec-0153 §2: each `wipe` trigger fires once every fallen member is back.
    trigger::emit_wipe_trigger_packtests(plan, out, &mut skips);
    objective::emit_condition_packtests(plan, out);
    trigger::emit_answer_heard_packtests(plan, out);
    // A left-click and a right-click on one block, one box: each reaches its
    // own press. Emits nothing for a campaign with no shared box.
    trigger::emit_shared_box_packtests(plan, out, &mut skips);
    loot::emit_loot_packtests(plan, out, containers);
    // spec-0111 §5.3: every filled holder entity's own body, driven.
    holders::emit_holder_packtests(plan, out, holders);
    actor::emit_actor_equipment_packtest(plan, out);
    // DSL v0.83: a body's declared variant reads back as declared. Emits
    // nothing for a campaign that declares none; the binding is printed either way.
    {
        let b = variant::emit_variant_packtests(plan, out);
        crate::note!("{}", b.line());
    }
    // spec-0016 §6: the patrol NBT survives 1.21.11's strict codec, the lane
    // advances in march order, the squad is released to native AI at aggro range,
    // and an aggro-edge wave really materializes on its perception ring. Emits
    // nothing for a campaign with no lane and no aggro-edge wave.
    lane::emit_td_lane_packtests(plan, out, waves.lanes, waves.rings);
    // Every hostile wave's bodies, once in the fight, carry the follow range
    // the proofs read as their reach (`nav::follow`). Emits nothing for a campaign with
    // no hostile wave; the binding is printed either way.
    {
        let b = engage::emit_engagement_packtests(plan, out, waves.placements);
        crate::note!("{}", b.line());
    }

    // The scheduled-executor contract (AUDIT-P0): a function reached through
    // `schedule` still lands per-player state on real players.
    sequence::emit_scheduled_executor_packtests(plan, out, moves);

    // spec-0018: one n-dummy division-of-labour test per AND-join.
    objective::emit_party_join_packtests(plan, out);
    // spec-0018: one two-player test per objective that hands a `carrier: one`
    // item, asserting exactly one member holds it.
    party::emit_carrier_one_packtests(plan, out);
    // A completion that seats a wave seats it once with three players present.
    // The binding is printed either way.
    {
        let b = party::emit_seat_once_packtests(plan, out, waves.placements);
        crate::note!("{}", b.line());
    }
    // spec-0141: the absent member — a count held between two members, a
    // grant owed to a member who arrives late, a class taken at a checkpoint.
    party::emit_party_collect_packtest(plan, out);
    party::emit_party_grant_packtests(plan, out);
    party::emit_party_class_packtest(plan, out);
    // DSL v0.88: a teleport of the party carries two members far apart.
    party::emit_party_teleport_packtests(plan, out);
    // A crossing carries every member, and owes the one who was away.
    party::emit_party_crossing_packtests(plan, out);

    // spec-0156 §8: each act that asks, by one player, by three, refused, left
    // unanswered and left behind; and every other drive's question answered.
    // Emits nothing for a campaign that declares no confirmation.
    confirm::emit_confirm_packtests(plan, out, &mut skips);
    confirm::answer_drives(plan, out);

    // Last, over every template the emitters above wrote: a template that
    // re-runs `setup` and then the load takes the settled setup.
    settle_loads(ns, out);
    hold_the_world(ns, out);
    skips
}

pub use party::{AbsentBinding, PartyBinding, absent_binding, party_binding};

// ------------------------------------------- per-object watch claims (DW0811) --
//
// Every emitter that registers a claim walks a DECLARED list and writes one template per member,
// and each registers a `crate::compiler::watch::Claim` over that same authored list. The
// two halves of a claim are read from different places on purpose (see
// `crate::compiler::watch`): `declared` comes from the plan's own authored list, so a walk
// that stops at `first()` still declares every member; the driven set is read
// off the shipped suite bytes, so an emitter cannot report coverage it did not
// write. Neither half is forgeable by the defect the claim catches.
//
// What decided WHICH families get one. A family is claimable when its members'
// bodies can differ in a way a sibling's proof cannot cover — a different entity
// type, a different kit, a different dispatch arity, a different fixture at a
// different cell. Every family claimed is of that kind, established by reading the
// emitted bodies rather than by asserting it: `spawn_actor_hall_moth` summons a
// bat and `spawn_actor_rafter_spider` a spider; `class_apply_wanderer` carries a
// party-unique latch `class_apply_warder` does not; `talk_warden` dispatches one
// cast clause and `talk_marshal` four. The rule is deliberately NOT "the bodies
// differ today" — a family whose members happen to be identical modulo their id
// is one authored field away from not being, and a claim narrowed to what the
// emitter currently does is the defect this machinery exists to prevent arriving
// from inside.

/// Every per-object watch claim the suite registers, in the order the build
/// judges them.
pub(super) fn watch_claims(
    plan: &Plan,
    holders: &[crate::compiler::holders::OwnedHolder],
) -> Vec<crate::compiler::watch::Claim> {
    let mut watch_claims = vec![
        timed_gate::timed_gate_watch_claim(plan),
        actor::actor_watch_claim(plan),
        wave::wave_census_watch_claim(plan),
        wave::kill_reward_watch_claim(plan),
        onkill::kill_pays_watch_claim(plan),
        objective::objective_activation_watch_claim(plan),
        class::class_apply_watch_claim(plan),
        npc::npc_talk_watch_claim(plan),
        cast::cast_ladder_watch_claim(plan),
        pulse::pulse_watch_claim(plan),
        holders::holder_watch_claim(holders),
        music::cutscene_music_watch_claim(plan),
    ];
    watch_claims.extend(trigger::env_trigger_watch_claims(plan));
    watch_claims.extend(dialogue::dialogue_mask_watch_claims(plan));
    watch_claims.extend(cast::cast_bark_watch_claims(plan));
    watch_claims
}

/// One real `tick` pass with every player on the batch server shielded from harm.
///
/// A trigger template that asserts *which* trigger fired has to run the real `tick`,
/// which runs the trigger's real effects — and a delve's effects include
/// `damage` (the island's `his-house` deals 40, twice a dummy's health).
/// PackTest runs every generated template as one batch against one shared server, so
/// an unshielded pass would kill sibling templates' dummies for reasons that have
/// nothing to do with what they test.
///
/// Resistance V is total immunity to the `minecraft:generic` damage the effect
/// emits, and it is scaffolding around the pass, not part of any assertion: the
/// claims are all reads of `#trig_<id>`. The damage effect itself is pinned by its
/// own test.
fn shielded_tick(ns: &str) -> Vec<String> {
    vec![
        "effect give @a minecraft:resistance 1 4 true".to_string(),
        format!("function {ns}:tick"),
        "effect clear @a minecraft:resistance".to_string(),
    ]
}

/// `setup`, re-run by a template, with the world's load latched closed after it.
///
/// `setup` re-arms the load: it sets `#placed` to 0 (or 3, for a campaign with
/// ground), and the next `tick` resumes the placement loop. For a campaign whose
/// world needs no build step, `place_verify` calls `setup_finish` directly, so
/// that one `tick` runs the whole load: it re-summons every body and refills
/// every holder and container, in the same tick as the template's own lines. A
/// template that runs `tick` would then judge the load, not the effect it drove.
/// The world the batch server holds is already built, so the template latches
/// `#placed` at 1, the value `setup_finish` leaves.
fn settled_setup(ns: &str) -> [String; 2] {
    [
        format!("function {ns}:setup"),
        "scoreboard players set #placed dw.sys 1".to_string(),
    ]
}

/// **The one rule that settles a template's load**, applied to every template
/// the suite ships: every `setup` a template runs is followed by the latch line
/// of [`settled_setup`], unless the template states that it exercises the
/// placement chain. The world the batch server holds is already built, and a
/// template left re-armed hands the load to whatever ticks next: its own `tick`
/// or `setup_finish` (directly, or through one of the suite's own helper
/// functions), its own `await` (real ticks run while it waits), or, once it
/// ends, the server's next real tick, which re-runs `place_all`, the build and
/// `setup_finish` (every unguarded NPC summon, every holder and container
/// refill) on the shared server, in front of whichever template runs next.
///
/// The statement is the template's own handling of `#placed` after its
/// `setup`: a write of `#placed` of its own (the latch itself included), or an
/// `await score #placed dw.sys matches 1` that lets the real chain run and
/// waits for it to settle before anything else ticks. A template that states
/// it is left as it declared, and is judged on where it leaves the load all the
/// same.
///
/// Decided here, over the finished templates, so that no emitter decides it,
/// and a template written tomorrow is settled without its author knowing the
/// rule. `tests/it/packtest_batch.rs` (`no_template_ticks_with_the_load_re_armed`)
/// judges the shipped bytes: no template ticks, awaits or ends re-armed.
fn settle_loads(ns: &str, out: &mut BuildOutput) {
    let [setup, latch] = settled_setup(ns);
    let awaits_settle = "await score #placed dw.sys matches 1";
    let helper_prefix = format!("packtest-datapack/data/{ns}/function/");
    let test_prefix = format!("packtest-datapack/data/{ns}/test/");
    let call = format!("function {ns}:");
    // Every `<ns>:` function a line calls in its own tick (`schedule` runs a
    // later tick, and is not followed).
    let callees = |line: &str| -> Vec<String> {
        if line.starts_with('#') || line.starts_with("schedule ") {
            return Vec::new();
        }
        line.match_indices(&call)
            .map(|(i, _)| {
                line[i + call.len()..]
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .to_string()
            })
            .collect()
    };
    // The suite's helpers that run the load in the caller's tick, transitively.
    let helpers: BTreeMap<String, String> = out
        .iter()
        .filter_map(|(p, b)| {
            let name = p
                .strip_prefix(&helper_prefix)?
                .strip_suffix(".mcfunction")?;
            Some((name.to_string(), String::from_utf8_lossy(b).into_owned()))
        })
        .collect();
    fn loads(
        name: &str,
        helpers: &BTreeMap<String, String>,
        callees: &dyn Fn(&str) -> Vec<String>,
        seen: &mut BTreeSet<String>,
    ) -> bool {
        if name == "tick" || name == "setup_finish" {
            return true;
        }
        let Some(body) = helpers.get(name) else {
            return false;
        };
        if !seen.insert(name.to_string()) {
            return false;
        }
        body.lines()
            .flat_map(|l| callees(l.trim()))
            .any(|c| loads(&c, helpers, callees, seen))
    }
    let runs_load = |line: &str| {
        callees(line)
            .iter()
            .any(|c| loads(c, &helpers, &callees, &mut BTreeSet::new()))
    };
    let templates: Vec<String> = out
        .keys()
        .filter(|p| p.starts_with(&test_prefix) && p.ends_with(".mcfunction"))
        .cloned()
        .collect();
    for path in templates {
        let text = String::from_utf8_lossy(&out[&path]).into_owned();
        let mut body: Vec<&str> = text.split('\n').collect();
        let mut armed: Option<usize> = None;
        let mut settle: Vec<usize> = Vec::new();
        for (i, line) in body.iter().enumerate() {
            if *line == setup {
                if let Some(at) = armed {
                    settle.push(at);
                }
                armed = Some(i);
            } else if line.starts_with("scoreboard players set #placed dw.sys ")
                || *line == awaits_settle
            {
                armed = None;
            } else if let Some(at) = armed
                && (line.starts_with("await ") || runs_load(line))
            {
                settle.push(at);
                armed = None;
            }
        }
        // The template's end: the next real tick is the server's.
        if let Some(at) = armed {
            settle.push(at);
        }
        if settle.is_empty() {
            continue;
        }
        for at in settle.into_iter().rev() {
            body.insert(at + 1, latch.as_str());
        }
        out.insert(path, body.join("\n").into_bytes());
    }
}

/// The suite's function that holds every chunk of the world the delve's own
/// chunk-holding steps hold, in one tick.
pub(super) const HOLD_FN: &str = "pt_hold";

/// **A template that runs `setup` stands on a held world.** `setup` holds the
/// first of the world's chunks and leaves the rest to steps of later ticks
/// (`chain::HOLD_STEP_CHUNKS`); a template reads its bodies in the tick it runs
/// `setup` in, and a body summoned into a chunk not yet loaded answers no
/// selector. So every `setup` a template runs comes after [`HOLD_FN`]: the
/// `forceload` lines of every later step, at once, which a player's server
/// never runs. A world `setup` holds whole needs none.
fn hold_the_world(ns: &str, out: &mut BuildOutput) {
    let held: Vec<String> = (1..)
        .map_while(|k| {
            let step = crate::compiler::chain::hold_step_fn(k);
            out.get(&format!("datapack/data/{ns}/function/{step}.mcfunction"))
        })
        .flat_map(|b| {
            String::from_utf8_lossy(b)
                .lines()
                .filter(|l| l.starts_with("forceload add "))
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .collect();
    if held.is_empty() {
        return;
    }
    out.insert(
        format!("packtest-datapack/data/{ns}/function/{HOLD_FN}.mcfunction"),
        lines(&held).into_bytes(),
    );
    let setup = format!("function {ns}:setup");
    let hold = format!("function {ns}:{HOLD_FN}");
    let test_prefix = format!("packtest-datapack/data/{ns}/test/");
    for (path, bytes) in out.iter_mut() {
        if !path.starts_with(&test_prefix) {
            continue;
        }
        let text = String::from_utf8_lossy(bytes).into_owned();
        if !text.lines().any(|l| l == setup) {
            continue;
        }
        let body: Vec<&str> = text
            .split('\n')
            .flat_map(|l| (l == setup).then_some(hold.as_str()).into_iter().chain([l]))
            .collect();
        *bytes = body.join("\n").into_bytes();
    }
}

/// Where [`fast_forward_walk`] left a walk.
#[derive(serde::Serialize)]
pub(super) enum Reached {
    /// The driver ran its arrival tick: the last teleport, the watch hand-back
    /// and the `on_arrive` bundle.
    Arrival,
    /// The walk's own arrival takes its body away, so the driver ran the tick
    /// before it and stopped: the body stands on this waypoint, the arrival
    /// never ran, and nothing of the walk is left scheduled or latched.
    BeforeArrival([f64; 3]),
}

/// **The one way a generated PackTest fast-forwards a walk's driver.** Every
/// template that jumps a `move-npc` / `move-actor` driver to a tick and reads
/// the body afterwards drives it here.
///
/// The arrival tick runs the last teleport and then, in the same driver call,
/// the walk's `on_arrive` ([`walk_on_arrive`]). When that bundle takes the
/// walker out of the world ([`arrival_takes_the_body`]), no body of the walk
/// stands anywhere after the arrival tick, so a read of it after that tick
/// reads nothing by construction. Such a walk is driven to the tick before
/// arrival instead, then its queued reschedule and its run latch are cleared,
/// so the arrival bundle never runs into a sibling template. Every other walk
/// is driven to its arrival tick, as the lines it always had.
pub(super) fn fast_forward_walk(
    plan: &Plan,
    walker: Walker,
    body: &str,
    mark: &delvewright_dsl::Mark,
    bare: &str,
    waypoints: &[[f64; 3]],
) -> (Vec<String>, Reached) {
    let ns = &plan.namespace;
    let total = waypoints.len().saturating_sub(1);
    let (counter, latch, tick) = match walker {
        Walker::Npc => (
            format!("#mt_{bare}"),
            format!("#mrun_{bare}"),
            format!("mv_tick_{bare}"),
        ),
        Walker::Actor => (
            format!("#at_{bare}"),
            format!("#arun_{bare}"),
            format!("ma_tick_{bare}"),
        ),
    };
    let on_arrive = walk_on_arrive(plan.campaign, walker, body, mark);
    if total > 0 && arrival_takes_the_body(on_arrive, walker, body) {
        let b = vec![
            format!("scoreboard players set {counter} dw.sys {}", total - 1),
            format!("function {ns}:{tick}"),
            format!("schedule clear {ns}:{tick}"),
            format!("scoreboard players set {latch} dw.sys 0"),
        ];
        (b, Reached::BeforeArrival(waypoints[total - 1]))
    } else {
        let b = vec![
            format!("scoreboard players set {counter} dw.sys {total}"),
            format!("function {ns}:{tick}"),
        ];
        (b, Reached::Arrival)
    }
}

/// The header lines shared by every generated PackTest (`# @dummy` + timeout).
fn packtest_header(title: &str) -> Vec<String> {
    vec![
        format!("#> {title}"),
        "# @dummy".to_string(),
        "# @timeout 100".to_string(),
        String::new(),
    ]
}

/// Pin a PackTest template's own dummy player: the pin line (`tag @p add …`)
/// plus the selector that addresses that dummy — and only it — thereafter.
///
/// PackTest runs the generated suite on one shared server, fifty tests a batch
/// (a solo template, `crate::compiler::solo`, alone in its own): each
/// `# @dummy` test spawns its OWN dummy, all dummies of a batch coexist, and every
/// test function executes over the same server tick(s), in an order the
/// compiler does not control. Consequences for template authorship — the hard
/// rule is **every generated test is interleaving-independent: own dummy, own
/// scores, own init**:
///
/// 1. `@p` re-resolves from the test structure origin on every command — the
///    moment a template teleports its dummy to absolute campaign coordinates,
///    `@p` retargets to a NEIGHBOR test's dummy and all later writes/asserts
///    land on the wrong player (round-5 island red: `v06_stealth` read a
///    foreign dummy's grace). A template that drives per-player state must tag
///    its dummy on the first post-setup line — while its own dummy, inside its
///    own structure, is still the nearest player — and address it exclusively
///    through the tag (which, unlike `@p`, also keeps matching a dummy that
///    content effects have killed). A template PackTest executes AS its dummy
///    may use `@s` instead — the binding survives teleports.
/// 2. An `@a` write hits every test's dummy, so a sibling template can pre-set
///    state this test believes it controls (round-5 island red:
///    `verb_flag_gate`'s "withheld" flag arrived via `verb_interact`'s `@a`).
///    Templates never write `@a`-wide (but for breaking a condition before asserting that what waits on it has not happened, `objective::EVERY_MEMBER`), and every score a template asserts on
///    is actively initialized by that template ("never set" is not 0 here).
/// 3. Fake-player scratch holders on `dw.sys` are batch-global: every template
///    suffixes its own (`#n_sidm`, `#bx_bret`, …) so no two templates share a
///    holder. Real runtime scores (`#stealth`, `#placed`, `#trig_<id>`, move
///    drivers) are deliberately shared — tests drive them and must initialize
///    them explicitly.
/// 4. Entity state is batch-global too: a sibling's residue can defeat a
///    guarded summon (round-6 island red: `v06_unleash`'s leftover twin
///    carried `dw_actor_<id>` with no puppet marker, so
///    `v06_spawn_idempotent`'s guarded spawns no-op'd and it counted 0
///    puppets), and re-running the unguarded `setup_finish` over live NPCs
///    duplicates them. A template clears every entity tag it counts on at
///    entry and leaves none of its own residue behind; each template is a
///    single atomic function, so within it nothing can be interleaved.
fn pin_dummy(tag: &str) -> (String, String) {
    (
        format!("tag @p add {tag}"),
        format!("@a[tag={tag},limit=1]"),
    )
}

/// **Who holds datum `id` in a template whose acting player is the pinned
/// dummy `dummy`**: the dummy for a `player`-scoped datum, the party fake
/// player for a `party` one — the holder the emitted functions read it at
/// ([`super::state::state_holder`]), with `@s` named as the dummy, because a
/// template's own lines run where there is no acting player to be `@s`.
fn dummy_state_holder(plan: &Plan, dummy: &str, id: &StateId) -> String {
    match super::state::state_holder(plan, id).as_str() {
        "@s" => dummy.to_string(),
        h => h.to_string(),
    }
}

/// **The one way a generated PackTest wounds a body.** Sets the first body
/// `selector` names to half of ITS OWN maximum health, read from the server's
/// `max_health` attribute at the moment of the wound. A literal health would be
/// full health for any body whose maximum is at or below it (a small slime has 1),
/// and a "damaged" assertion written against it would red on a census that is
/// right. `selector` must name one body (`limit=1`).
fn wound_to_half(selector: &str) -> String {
    format!(
        "execute as {selector} store result entity @s Health float 0.005 run attribute @s \
         minecraft:max_health get 100"
    )
}

/// **The one way a generated PackTest establishes a gate.** Takes a whole
/// [`Gate`] and drives every term it reads to the value that opens (`satisfy`)
/// or shuts it, across all three axes at once.
///
/// It takes the gate as ONE value on purpose. `Gate` exists because a proof that
/// reasons about gating must be written against the gate rather than against two
/// of its three fields (`crates/dsl/src/gate.rs`), and three templates had each
/// hand-rolled their own partial copy of this — `v04_strike_npc` drove none of
/// the three axes, `collect_preheld` one, `v06_shared_hitbox` two. Each worked
/// perfectly on the campaign it was written for and was a coin toss on any
/// campaign that used an axis its author had not needed.
///
/// **Why a template must do this at all**: the suite runs as ONE batch on one
/// shared server, and a gate's terms are `#party` state — batch-global. Siblings
/// write them, and the campaign-playthrough template holds them ACROSS ticks, so
/// a template that pins some terms and leaves the rest to whatever ran last is a
/// coin toss dressed as a proof. That is not hypothetical: `trigger/skip-the-label`
/// forbids `flag/hall-sealed`, the campaign template's phase-0 run completes
/// `q_far_hall` (which SETS that flag) and never clears it, and `v04_strike_npc`
/// then failed or passed purely on whether it ran before or after that — the same
/// bytes producing both verdicts. `DW0807` is the standing check.
///
/// **The terms it drives are the gate read to act** ([`plan::ActTerms`],
/// spec-0145 §5.1): its own, with the lowered terms of every condition it
/// leans on, which are what the guard writes for that condition. A condition
/// the gate does not lean on is read by its score, which only the condition
/// tick writes from the world, and nothing at a gate names the body or the
/// script that would bring it about: no template can open such a gate or know
/// it shut, so the drive is refused with the conditions' ids (`Err`), and
/// the caller skips its template by name ([`Skip`]).
fn packtest_gate_drive(
    plan: &Plan,
    gate: Gate<'_>,
    satisfy: bool,
) -> Result<Vec<String>, Vec<String>> {
    let terms = plan::ActTerms::of(plan.campaign, gate);
    if !terms.drivable() {
        return Err(terms.unleaned);
    }
    Ok(act_terms_drive(plan, &terms, satisfy))
}

/// [`packtest_gate_drive`] over terms already read to act — the one body of
/// the drive, for a gate a plan object keeps as copies
/// ([`plan::ActTerms::of_copy`]). The caller has checked
/// [`plan::ActTerms::drivable`].
fn act_terms_drive(plan: &Plan, terms: &plan::ActTerms, satisfy: bool) -> Vec<String> {
    let party = plan::PARTY;
    let mut p: Vec<String> = Vec::new();
    for f in &terms.requires_flags {
        p.push(format!(
            "scoreboard players set {party} {} {}",
            plan::flag_score(f),
            if satisfy { 1 } else { 0 }
        ));
    }
    // The v0.6 negative axis: actively CLEAR every forbidden flag rather than
    // trusting it to be unset. `unless … matches 1` is unset-safe at read time,
    // but a sibling that set it is not, and on a shared batch server one did.
    //
    // Cleared in BOTH directions, deliberately. With `satisfy: false` the caller
    // wants the gate shut, and shutting it through the positive axis alone keeps
    // the template varying exactly one thing — a red then names its own cause
    // instead of leaving two candidate reasons the gate was closed.
    for f in &terms.forbids_flags {
        p.push(format!(
            "scoreboard players set {party} {} 0",
            plan::flag_score(f)
        ));
    }
    // The v0.10 numeric axis (spec-0031): the datum is DRIVEN to a value that
    // opens or shuts the gate, for the same reason the flags are.
    p.extend(state_drive_lines(plan, &terms.requires_state, satisfy));
    p
}

/// **A template the suite does not write** (spec-0145 §5.1), by name: the
/// gate it would open requires a condition the gate does not lean on, which
/// no template can bring about ([`packtest_gate_drive`]). The build counts
/// every one on the `condition binding:` line and lists each in
/// `validation/conditions.json`.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub(crate) struct Skip {
    /// The template's name (its file under `test/`, without the extension),
    /// or the template and the part of it left out (`dlg_mask_x: option 2`).
    pub(crate) template: String,
    /// The conditions the gate requires and does not lean on.
    pub(crate) unleaned: Vec<String>,
}

/// [`packtest_gate_drive`] over an objective's gate. An objective whose gate
/// requires a condition it does not lean on is `DW1157`, so a validated build
/// never meets one; a tree that bypassed validation gets a line saying what
/// is missing rather than a silent half drive.
fn objective_gate_drive(plan: &Plan, o: &Objective, satisfy: bool) -> Vec<String> {
    match packtest_gate_drive(plan, o.gate(), satisfy) {
        Ok(lines) => lines,
        Err(unleaned) => vec![format!(
            "# objective `{}`: its gate requires {} which it does not lean on (DW1157)",
            o.id().as_str(),
            unleaned.join(", ")
        )],
    }
}

/// The skips of one suite, in the order the emitters met them.
pub(crate) type Skips = Vec<Skip>;

/// Record `template` as skipped for `unleaned`, and say so in a comment line
/// for a template that is written without the part it skips.
fn skip(skips: &mut Skips, template: impl Into<String>, unleaned: Vec<String>) -> String {
    let template = template.into();
    let line = format!(
        "# skipped: {template} — its gate requires {}, which the gate does not lean on; no \
         template brings it about (spec-0145 §5.1)",
        unleaned
            .iter()
            .map(|c| format!("`{c}`"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    skips.push(Skip { template, unleaned });
    line
}

/// The guard half of [`packtest_preamble`]: every progression term an
/// objective's activation gate READS, pinned to the value that opens (or, with
/// `with_flags: false`, withholds) it — quest active, `after` prerequisites, and
/// the objective's whole [`Gate`] via [`packtest_gate_drive`].
///
/// Split out because a template that must prove something about **how the item
/// reaches the player** (the v0.8 named-stack collect) cannot use the preamble's
/// own `give`: handing the plain item over first completes the objective and
/// makes the named stack's assertion vacuous.
///
/// The gate half is delegated rather than written here, because an objective is
/// not the only thing a template opens a gate on — a trigger's dispatch gate is
/// the same question about a different object class, and a copy of this loop
/// living beside each caller is what shipped the `v04_strike_npc` flake.
fn packtest_guards(plan: &Plan, quest_id: &str, o: &Objective, with_flags: bool) -> Vec<String> {
    let party = plan::PARTY;
    let mut p = vec![format!(
        "scoreboard players set {party} {} 1",
        quest_active_score(quest_id)
    )];
    // spec-0140: a quest a mode holds reads the map's mode in every guard, so
    // the template owns it too — no mode, in both directions.
    p.extend(super::mode::mode_drive(plan.campaign, quest_id));
    p.extend(super::quorum::after_drive(plan.campaign, o));
    p.extend(objective_gate_drive(plan, o, with_flags));
    // spec-0139 §4: an objective that declares a course reads its race's
    // finish latch, so the template owns it too — held, in both directions,
    // so a shut gate is shut by the one axis the caller varies.
    if let Some(r) = o.course() {
        p.push(format!(
            "scoreboard players set {} dw.sys 1",
            super::race_over(r.as_str())
        ));
    }
    // spec-0133 §3: a limited objective's every guard also reads its expired
    // score ([`expired_term`]), so the template owns it too — clear, as the
    // objective is pending while the template drives it — in both directions,
    // so a shut gate is shut by the one axis the caller varies.
    if o.limit().is_some() {
        p.push(format!(
            "scoreboard players set {party} {} 0",
            expired_score(o.id().as_str())
        ));
    } else if super::quorum::is_member(plan.campaign, o.id().as_str()) {
        // spec-0134 §7: a quorum member's every guard reads its settled score
        // (it is refused once lapsed), so the template owns it too.
        p.push(format!(
            "scoreboard players set {party} {} 0",
            settled_score(o.id().as_str())
        ));
    }
    // A failable objective's every guard reads its failed score.
    p.extend(super::limit::failure_clear_lines(
        plan.campaign,
        o.id().as_str(),
    ));
    p
}

/// **Every per-objective state a guard reads, written to its fresh-delve value**:
/// the done score, plus the expired and settled scores the objective owns (a
/// limited one owns both, a quorum member its settled score). A template that
/// zeroes an objective's done score zeroes these through here, so a sibling
/// template's leftover settlement never decides its assertion.
fn objective_state_clear(plan: &Plan, o: &Objective) -> Vec<String> {
    let party = plan::PARTY;
    let oid = o.id().as_str();
    let mut p = vec![format!(
        "scoreboard players set {party} {} 0",
        obj_score(oid)
    )];
    if o.limit().is_some() {
        p.push(format!(
            "scoreboard players set {party} {} 0",
            expired_score(oid)
        ));
        p.push(format!(
            "scoreboard players set {party} {} 0",
            settled_score(oid)
        ));
    } else if super::quorum::is_member(plan.campaign, oid) {
        p.push(format!(
            "scoreboard players set {party} {} 0",
            settled_score(oid)
        ));
    }
    p.extend(super::limit::failure_clear_lines(plan.campaign, oid));
    p
}

/// Lines that satisfy an objective's activation guard (quest active, all `after`
/// prerequisites set, all `requires_flags` set, and any required item given to
/// `sel`). With `with_flags: false` the flags are not merely omitted but actively
/// cleared: PackTest runs the whole suite as one batch on one shared server, so
/// "never set" does not mean 0.
///
/// spec-0018: every progression term is written on the **party holder**, which is
/// the state the generated guards actually read. The holder is batch-global —
/// but each template is a single atomic mcfunction, so its baseline, its drive
/// and its assert all land inside one tick with no sibling in between (the one
/// place that stops being true is a template that `await`s, which
/// `tests/it/packtest_batch.rs` polices separately). Only the ITEM still goes to the
/// test's own pinned dummy.
fn packtest_preamble(
    plan: &Plan,
    quest_id: &str,
    o: &Objective,
    with_flags: bool,
    sel: &str,
) -> Vec<String> {
    let mut p = packtest_guards(plan, quest_id, o, with_flags);
    match o {
        Objective::Collect { .. } => {
            // The stack its holder places (spec-0111 §4.2): a holder's collect
            // is completed by nothing else.
            p.push(format!(
                "give {sel} {}",
                collect_stack(o).expect("a collect has a stack")
            ));
        }
        Objective::Interact {
            requires_item: Some(it),
            ..
        } => {
            // HELD, not merely carried: the gate reads
            // `weapon.mainhand`, so the preamble must put the item THERE. `give`
            // only happened to satisfy the old inventory-wide gate because a fresh
            // dummy's first free slot is also its selected one — an accident, not a
            // guarantee, and exactly the kind of coincidence a test must not rest on.
            p.push(format!(
                "item replace entity {sel} weapon.mainhand with {it}"
            ));
        }
        _ => {}
    }
    p
}
