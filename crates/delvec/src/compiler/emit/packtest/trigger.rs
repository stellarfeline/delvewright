use super::*;

/// One PackTest per environment trigger: **every** trigger's own bundle really
/// runs, and a presser's right-click answer also dispatches and re-arms.
///
/// **What this closes.** A presser trigger's two bodies — `press_<id>`, the
/// advancement's reward, and `trig_<id>`, the bundle it dispatches to — were the
/// only per-object bodies in the whole gallery that the generated suite did not
/// execute at any depth: not driven by a template, and not reached transitively
/// from one either. Every other unwatched family at least *ran*. These were
/// emitted, shipped, and never once executed by anything before a player's
/// right-click in production.
///
/// **Why every trigger and not only the pressers.** Covering the pressers alone
/// would have driven two of the `trig_` family's six bodies and left four — which
/// is precisely the `DW0810` shape, arriving from inside the repair: a family the
/// suite now claims to watch, watched in part. The rule is *the suite claims to
/// watch this mechanic, so it must watch all of it*, and a fix that converts an
/// unwatched family into a partly watched one has moved the defect rather than
/// closed it.
///
/// **Why the whole declared list and not an exemplar.** Each trigger carries its
/// own gate and its own bundle: the gallery's are a label that reads itself back,
/// a door that says it is barred from the other side, a vantage that narrates, a
/// hearth that crackles, and a bay that summons something into the rafters.
/// Proving any one proves nothing about the next. Walking the list is also what
/// lets this register a [`crate::compiler::watch::Claim`], so the coverage cannot quietly
/// stop being per-object later — the failure `DW0811` exists for.
///
/// **Each body is driven the way its own dispatch route drives it.** A party
/// bundle is polled on the tick with no executor, so it is called with none; a
/// presser bundle is dispatched by an advancement that runs AS the clicker, so it
/// is called `as` the test's dummy. Driving a party bundle as a player would be a
/// stronger context than it ever really gets, which is how a template comes to
/// pass on something production would not.
///
/// For a presser, both bodies are driven, separately, because they fail
/// differently: first the bundle direct, then — after clearing the marker again,
/// or the second assert would read what the first wrote — `press_<id>` through
/// its granted advancement. Driving only the dispatch would leave the bundle
/// proven merely transitively, which is not what "watched" means here and rightly
/// does not discharge the claim.
///
/// **This reaches a body `DW0810` structurally cannot see.** The byte-read check
/// discovers objects by matching emitted function names against ids collected
/// from the *authored* stage documents, so a press answer the compiler
/// SYNTHESIZES — `close-gate`'s sealed hint, whose id is `dw_press_seal_<gate>`
/// and appears in no authored document — is not a family member as far as that
/// reading is concerned, and its two bodies were invisible to it. The claim tier
/// keys off the emitter's own authority instead, which is exactly the case the
/// two tiers are split for.
///
/// A trigger whose gate requires a condition it does not lean on keeps its
/// bundle half, whose assertion reads the bundle's own ungated marker, and
/// is written without its dispatch half, which no template can open: that
/// half is skipped by name ([`Skip`]).
pub(super) fn emit_env_trigger_packtests(plan: &Plan, out: &mut BuildOutput, skips: &mut Skips) {
    let ns = &plan.namespace;
    let title = artifact_title(plan.campaign);
    // The unlocalized list is the right authority here and its doc says so: this
    // asks which triggers exist and of what kind, and never reads what they say.
    for t in plan.emitted_triggers_unlocalized() {
        let id = plan::safe_local(t.id.as_str());
        // A block-bound trigger (spec-0093 §6.5) is dispatched through its
        // `press_<id>` advancement exactly as a presser is, so its dispatch half
        // is driven the same way; the bundle half keeps its own audience.
        // A `when` is dispatched by its tick poll, never by a press: its own
        // edge is `when_trigger_<id>`'s (spec-0145 §5.3).
        let presser = !matches!(t.on, delvewright_dsl::TriggerOn::When { .. })
            && (t.addresses_presser() || trigger_is_block_bound(plan, &t));
        let step = matches!(t.on, delvewright_dsl::TriggerOn::Step);
        let (pin, sel) = pin_dummy(&format!("dw_t_trg_{id}"));
        let mut b = packtest_header(&format!(
            "{title}: environment trigger `{}` fires its own bundle{}",
            t.id,
            match (presser, step) {
                (true, false) => ", and its press answer dispatches and re-arms",
                (true, true) => ", and its step dispatches as the player who stepped",
                (false, _) => "",
            }
        ));
        b.push(format!("function {ns}:setup"));
        b.push(pin);
        // `#trig_<id>` is a REAL runtime score and batch-global, and an authored
        // `once` puts it in the dispatch's own guard — so it is initialized here
        // rather than assumed (`pin_dummy` rule 3: "never set" is not 0).
        b.push(format!("scoreboard players set #trig_{id} dw.sys 0"));
        if presser {
            b.push(format!("scoreboard players set #prs_{id} dw.sys 0"));
        }
        // The gate is the trigger's own, driven through the one gate helper
        // rather than a partial copy of it beside this caller.
        let drive = packtest_gate_drive(plan, t.gate(), true);
        if let Ok(d) = &drive {
            b.extend(d.iter().cloned());
        }
        // spec-0117: a trigger that `serves` a thing is open while that thing
        // is (its objective pending, its gate sealed), and a shortcut door's own
        // answer hears a presser on the sealed side only.
        b.extend(serves_drive(plan, &t, &sel));
        // 1. The BUNDLE's own body. This is the object's own code — its own
        //    effects, its own gate — and nothing else in the suite runs it.
        b.push(if t.addresses_presser() {
            format!("execute as {sel} run function {ns}:trig_{id}")
        } else {
            format!("function {ns}:trig_{id}")
        });
        b.push(format!("assert score #trig_{id} dw.sys matches 1"));
        // A gate no template can open leaves the dispatch half unwritten: the
        // step's, or the press's.
        let drive = match drive {
            Ok(d) => Some(d),
            Err(unleaned) if step || presser => {
                b.push(skip(
                    skips,
                    format!(
                        "env_trigger_{id}: the {} dispatch",
                        if step { "step" } else { "press" }
                    ),
                    unleaned,
                ));
                // The dispatch's body is still run, so the suite reaches every
                // body it writes (`DW0811`); nothing is asserted of it.
                b.push(format!(
                    "execute as {sel} run function {ns}:{}_{id}",
                    if step { "step" } else { "press" }
                ));
                None
            }
            // No dispatch half is written for this trigger: the bundle half
            // reads the bundle's own ungated marker and needs no gate.
            Err(_) => None,
        };
        if step && drive.is_some() {
            // 2. The step's DISPATCH reaches the bundle and latches the step, so
            //    standing on does not dispatch again: a party step on
            //    `#stp_<id>`, a presser step on the player in the cell, whom it
            //    runs as.
            b.push(format!("scoreboard players set #trig_{id} dw.sys 0"));
            if presser {
                b.push(format!("execute as {sel} run function {ns}:step_{id}"));
                b.push(format!("assert score #trig_{id} dw.sys matches 1"));
                b.push(format!(
                    "execute as {sel} if entity @s[tag={STEP_TAG}{id}] run scoreboard players \
                     set #prs_{id} dw.sys 1"
                ));
                b.push(format!("assert score #prs_{id} dw.sys matches 1"));
                b.push(format!("tag {sel} remove {STEP_TAG}{id}"));
            } else {
                b.push(format!("scoreboard players set #stp_{id} dw.sys 0"));
                b.push(format!("function {ns}:step_{id}"));
                b.push(format!("assert score #trig_{id} dw.sys matches 1"));
                b.push(format!("assert score #stp_{id} dw.sys matches 1"));
            }
        }
        let Some(drive) = drive.filter(|_| presser && !step) else {
            out.insert(
                format!("packtest-datapack/data/{ns}/test/env_trigger_{id}.mcfunction"),
                lines(&b).into_bytes(),
            );
            continue;
        };
        // Cleared again before the dispatch half, or that half's identical
        // assert would read the value THIS half just wrote and prove nothing.
        b.push(format!("scoreboard players set #trig_{id} dw.sys 0"));
        // The bundle half ran the trigger's own effects, and those may write
        // the very terms its gate reads (a ride that marks itself in progress
        // shuts its own call): the dispatch half re-drives the open window
        // the press is made in, through the same helpers, rather than inherit
        // whatever the first half left.
        b.extend(drive);
        b.extend(serves_drive(plan, &t, &sel));
        b.push("# Grant the interaction advancement, exactly as a right-click".to_string());
        b.push("# on the trigger's hitbox does: the record is written.".to_string());
        // spec-0117 §5.2: an answer dispatches only in the state it answers,
        // so the owner is driven into that state first, every term its state
        // function reads written here.
        let answer = crate::compiler::pressable::answer_of(plan, t.id.as_str()).cloned();
        if let Some(a) = &answer {
            match answer_drive(plan, a, &sel) {
                Ok(d) => b.extend(d),
                // An owner no template can put in its state: the dispatch is
                // not written.
                Err(unleaned) => {
                    b.push(skip(
                        skips,
                        format!("env_trigger_{id}: the press dispatch"),
                        unleaned,
                    ));
                    // Reached, as above, and asserted of nothing.
                    b.push(format!("execute as {sel} run function {ns}:press_{id}"));
                    out.insert(
                        format!("packtest-datapack/data/{ns}/test/env_trigger_{id}.mcfunction"),
                        lines(&b).into_bytes(),
                    );
                    continue;
                }
            }
        }
        b.push(format!(
            "execute as {sel} run advancement grant @s only {ns}:press_{id}"
        ));
        b.push(format!("execute as {sel} run function {ns}:press_{id}"));
        // The owner's trace (`#ans_<owner>`) is one holder its every answer
        // writes, so templates that run side by side in one batch cannot each
        // assert it; the answer's own `#trig_<id>` below is the per-template
        // proof that it dispatched in the state it was driven into.
        // 2. The DISPATCH reached the bundle. `trig_<id>`'s first line is its own
        //    ungated marker, so this separates "the reward function loaded" from
        //    "the reward function dispatched" — a `press_` whose
        //    `function <ns>:trig_<id>` line went missing would still revoke and
        //    would still pass claim 3 below.
        b.push(format!("assert score #trig_{id} dw.sys matches 1"));
        // 3. The grant is consumed, so the object answers every press — a wall is
        //    not consumed by being asked. Vanilla has no `execute if
        //    advancement`; the selector argument is the primitive for reading it.
        b.push(format!(
            "execute as {sel} if entity @s[advancements={{{ns}:press_{id}=false}}] run \
             scoreboard players set #prs_{id} dw.sys 1"
        ));
        b.push(format!("assert score #prs_{id} dw.sys matches 1"));
        out.insert(
            format!("packtest-datapack/data/{ns}/test/env_trigger_{id}.mcfunction"),
            lines(&b).into_bytes(),
        );
    }
}

/// **One PackTest per `when` trigger the engine derives** (spec-0145 §5.3):
/// its own gate held open, its condition broken — every `story` term driven
/// to break it, the dummy out of every place and without its items — a tick
/// leaves the trigger unfired; its condition brought about, a tick fires it.
/// The tick opens with the condition tick and polls the trigger's edge, so
/// what the template proves is the shipped poll, latch and dispatch, driven
/// through the world and the story and never through the condition's score
/// ([`super::objective::condition_drive`], the `when` objective's template's
/// own drive). A free trigger's condition is opaque and nothing drives it; a
/// trigger whose places share no box the build resolves is not templated.
///
/// A free trigger's template, and that of a trigger whose own gate requires a
/// condition it does not lean on, is skipped by name ([`Skip`]).
pub(super) fn emit_when_trigger_packtests(plan: &Plan, out: &mut BuildOutput, skips: &mut Skips) {
    let ns = &plan.namespace;
    let title = artifact_title(plan.campaign);
    let table = delvewright_dsl::Conditions::of(plan.campaign);
    for t in plan.emitted_triggers_unlocalized() {
        let Some(cond_id) = t.on.when_condition() else {
            continue;
        };
        let Some(cond) = table.get(cond_id) else {
            continue;
        };
        let id = plan::safe_local(t.id.as_str());
        let Some(terms) = cond.story_terms() else {
            skip(
                skips,
                format!("when_trigger_{id}"),
                vec![cond_id.as_str().to_string()],
            );
            continue;
        };
        let gate_drive = match packtest_gate_drive(plan, t.gate(), true) {
            Ok(d) => d,
            Err(unleaned) => {
                skip(skips, format!("when_trigger_{id}"), unleaned);
                continue;
            }
        };
        let Some(place) = super::objective::condition_place(plan, cond) else {
            continue;
        };
        let stand = plan
            .act_stances
            .as_ref()
            .and_then(|m| m.get(t.id.as_str()))
            .copied()
            .or_else(|| place.map(super::objective::place_stand));
        let (pin, sel) = pin_dummy(&format!("dw_t_wh_{id}"));
        let mut b = packtest_header(&format!(
            "{title}: `when` trigger `{}` fires when `{}` turns true, and not before",
            t.id, cond.id
        ));
        b.push(format!("function {ns}:setup"));
        b.push(pin);
        b.push(format!("scoreboard players set #trig_{id} dw.sys 0"));
        b.extend(gate_drive);
        b.extend(serves_drive(plan, &t, &sel));
        b.extend(super::objective::condition_drive(
            plan,
            super::objective::EVERY_MEMBER,
            cond,
            &terms,
            stand,
            place,
            false,
        ));
        b.push(format!("function {ns}:tick"));
        b.push(format!("assert score #trig_{id} dw.sys matches 0"));
        b.extend(super::objective::condition_drive(
            plan, &sel, cond, &terms, stand, place, true,
        ));
        b.push(format!("function {ns}:tick"));
        b.push(format!("assert score #trig_{id} dw.sys matches 1"));
        out.insert(
            format!("packtest-datapack/data/{ns}/test/when_trigger_{id}.mcfunction"),
            lines(&b).into_bytes(),
        );
    }
}

/// **One PackTest per `wipe` trigger** (spec-0153 §2), `wipe_<trigger>`: the
/// party's fall driven through the shipped tick, on the death edge's own
/// scores, as the checkpoint suite drives a death. In order: while the fallen
/// dummy is not back, a tick fires nothing; on the tick after its return the
/// trigger fires, its first observable effect holds and the latch is spent; a
/// second tick fires nothing; and with the trigger's gate broken, a wipe fires
/// nothing and leaves no latch. The same four with no bonfire, whose edge is
/// the same edge. A trigger with no gate has no fourth to break.
///
/// A trigger whose gate requires a condition it does not lean on is skipped by
/// name ([`Skip`]).
pub(super) fn emit_wipe_trigger_packtests(plan: &Plan, out: &mut BuildOutput, skips: &mut Skips) {
    let ns = &plan.namespace;
    let title = artifact_title(plan.campaign);
    for t in plan.emitted_triggers_unlocalized() {
        if t.on != delvewright_dsl::TriggerOn::Wipe {
            continue;
        }
        let id = plan::safe_local(t.id.as_str());
        let open = match packtest_gate_drive(plan, t.gate(), true) {
            Ok(d) => d,
            Err(unleaned) => {
                skip(skips, format!("wipe_{id}"), unleaned);
                continue;
            }
        };
        let (pin, sel) = pin_dummy(&format!("dw_t_wp_{id}"));
        let fired = format!("#trig_{id} dw.sys");
        // The party is down: this body counted in the wipe, its death edge not
        // yet run. The dummy is alive all along — what holds the trigger back is
        // the claim the edge has not spent.
        let fall = |b: &mut Vec<String>| {
            b.push(format!("scoreboard players set {fired} 0"));
            b.push(format!("scoreboard players set {sel} dw.deaths 0"));
            b.push(format!("scoreboard players set {sel} dw.death_ack 0"));
            b.push(format!("scoreboard players set {WIPE_BACK} dw.sys 1"));
            b.push(format!("tag {sel} add {WIPED}"));
        };
        let back = |b: &mut Vec<String>| {
            b.push(format!("scoreboard players set {sel} dw.deaths 1"));
            b.push(format!("function {ns}:tick"));
            // A player alone may owe the respawn wait first (spec-0077): it is
            // released here, and the next tick finds them back.
            if respawn_wait(plan).is_some() {
                b.push(format!(
                    "execute as {sel} if score @s {RW_CLOCK} matches 1.. run function {ns}:rw_release"
                ));
                b.push(format!("function {ns}:tick"));
            }
        };
        let mut b = packtest_header(&format!(
            "{title}: `wipe` trigger `{}` fires once every fallen member is back, and not before",
            t.id
        ));
        b.push(format!("function {ns}:setup"));
        b.push(pin);
        b.extend(open.iter().cloned());
        b.extend(serves_drive(plan, &t, &sel));
        let seen = wipe_observable(plan, &t, &open, &sel);
        if let Some(o) = &seen {
            b.extend(o.pre.iter().cloned());
        }
        b.push("# 1. down: nothing fires".to_string());
        fall(&mut b);
        b.push(format!("function {ns}:tick"));
        b.push(format!("assert score {fired} matches 0"));
        b.push("# 2. back: the trigger fires and the latch is spent".to_string());
        back(&mut b);
        b.push(format!("assert score {fired} matches 1"));
        b.push(format!("assert score {WIPE_BACK} dw.sys matches 0"));
        if let Some(o) = seen {
            b.extend(o.asserts);
            b.extend(o.cleanup);
            if o.restore_time {
                let world_time = plan.campaign.world.content.time;
                b.push(format!(
                    "time set {}",
                    world_time.token(world_time.world_clock())
                ));
            }
            if o.restore_weather {
                b.push(format!(
                    "weather {}",
                    plan.campaign.world.content.weather.token()
                ));
            }
        }
        b.push("# 3. the next tick fires nothing".to_string());
        b.push(format!("scoreboard players set {fired} 0"));
        b.extend(open.iter().cloned());
        b.push(format!("function {ns}:tick"));
        b.push(format!("assert score {fired} matches 0"));
        // The gate broken on whichever axis it has: a required term unmet, or
        // else a forbidden flag held.
        let terms = plan::ActTerms::of(plan.campaign, t.gate());
        let mut broken = act_terms_drive(plan, &terms, false);
        let mut mend = Vec::new();
        let positive = !terms.requires_flags.is_empty() || !terms.requires_state.is_empty();
        if let Some(f) = terms.forbids_flags.first().filter(|_| !positive) {
            let score = format!("{} {}", plan::PARTY, plan::flag_score(f));
            broken.push(format!("scoreboard players set {score} 1"));
            mend.push(format!("scoreboard players set {score} 0"));
        }
        if !broken.is_empty() {
            b.push("# 4. the gate broken: a wipe fires nothing and leaves no latch".to_string());
            b.extend(broken);
            fall(&mut b);
            back(&mut b);
            b.push(format!("assert score {fired} matches 0"));
            b.push(format!("assert score {WIPE_BACK} dw.sys matches 0"));
            b.extend(mend);
        }
        out.insert(
            format!("packtest-datapack/data/{ns}/test/wipe_{id}.mcfunction"),
            lines(&b).into_bytes(),
        );
    }
}

/// The first effect of a `wipe` trigger's own bundle whose observable a
/// template can prove, with the lines that prove it, read as the endings'
/// templates read one ([`super::ending::observe`]). `None` where the bundle has
/// none. An effect behind its own `when`, and one in a nested
/// list, is no candidate: it may not fire on that tick. `open` is the gate's
/// own drive, whose terms hold when the bundle runs.
fn wipe_observable(
    plan: &Plan,
    t: &delvewright_dsl::EnvTrigger,
    open: &[String],
    me: &str,
) -> Option<super::ending::Observed> {
    let id = plan::safe_local(t.id.as_str());
    // What the gate's drive leaves on a score, by holder and objective.
    let driven = |score: &str| -> Option<i64> {
        open.iter().rev().find_map(|l| {
            l.strip_prefix(&format!("scoreboard players set {score} "))?
                .parse()
                .ok()
        })
    };
    // A score the bundle writes `after` on, made something else first where the
    // gate's drive leaves it free; `None` where the drive holds it there.
    let score = |score: String, after: i64| -> Option<super::ending::Observed> {
        let mut o = super::ending::Observed::default();
        match driven(&score) {
            Some(v) if v == after => return None,
            Some(_) => {}
            None => o.pre.push(format!(
                "scoreboard players set {score} {}",
                i64::from(after == 0)
            )),
        }
        o.asserts
            .push(format!("assert score {score} matches {after}"));
        Some(o)
    };
    t.effects.iter().find_map(|e| {
        if !e.when.is_none() {
            return None;
        }
        let obs = crate::compiler::emit::ending::observation(plan, e)?;
        if let (Some(holder), Some(obj)) = (obs["holder"].as_str(), obs["objective"].as_str()) {
            let holder = if holder == "@s" { me } else { holder };
            let at = format!("{holder} {obj}");
            return match (obs["value"].as_i64(), obs["added"].as_i64()) {
                (Some(v), _) => score(at, v),
                (None, Some(add)) => {
                    let base = driven(&at);
                    let mut o = super::ending::Observed::default();
                    if base.is_none() {
                        o.pre.push(format!("scoreboard players set {at} 0"));
                    }
                    o.asserts.push(format!(
                        "assert score {at} matches {}",
                        base.unwrap_or(0) + add
                    ));
                    Some(o)
                }
                _ => None,
            };
        }
        super::ending::observe(
            &obs,
            &format!("#wpo_{id}"),
            &format!("dw_wpbody_{id}"),
            me,
            &|_| None,
        )
    })
}

/// The environment-trigger claims (`DW0811`): `trig_` over **every** declared
/// trigger, `press_` over the presser subset that owns one.
///
/// Two claims rather than one, because the two families have different declared
/// sets and a single claim would have had to name the wider one — which would
/// then demand a `press_<id>` for every party trigger, bodies that do not exist
/// and should not. `check_claims` judges only bodies that were written, so a
/// single claim would in fact have been silent about it; the reason to split is
/// that a claim should say what it means rather than rely on a later filter.
///
/// `declared` is taken from the **authored** trigger list, through the same
/// `addresses_presser()` authority `emit_advancements` and `press_dispatch_fn`
/// key off, and never from the emitted bodies. That is the half that makes a
/// claim unfakeable by the defect it guards: a template loop that stopped at
/// `first()` would still declare every trigger, whereas a claim read off `trig_*`
/// would shrink in the same stroke as the coverage.
pub(super) fn env_trigger_watch_claims(plan: &Plan) -> Vec<crate::compiler::watch::Claim> {
    let triggers = plan.emitted_triggers_unlocalized();
    vec![
        crate::compiler::watch::Claim {
            mechanic: "env-trigger",
            kind: crate::compiler::watch::ClaimKind::Body,
            families: vec!["trig_".to_string()],
            declared: triggers
                .iter()
                .map(|t| plan::safe_local(t.id.as_str()))
                .collect(),
        },
        crate::compiler::watch::Claim {
            mechanic: "press-answer",
            kind: crate::compiler::watch::ClaimKind::Body,
            families: vec!["press_".to_string()],
            declared: triggers
                .iter()
                .filter(|t| t.addresses_presser() && t.on.is_click())
                .map(|t| plan::safe_local(t.id.as_str()))
                .collect(),
        },
        crate::compiler::watch::Claim {
            mechanic: "step-trigger",
            kind: crate::compiler::watch::ClaimKind::Body,
            families: vec!["step_".to_string()],
            declared: triggers
                .iter()
                .filter(|t| matches!(t.on, delvewright_dsl::TriggerOn::Step))
                .map(|t| plan::safe_local(t.id.as_str()))
                .collect(),
        },
    ]
}

/// The first ordered pair of click triggers that ride ONE NPC's interaction hitbox
/// and can be told apart by flags: `(npc id, npc body tag, earlier, later)`, where
/// the *later* trigger's open-assignment provably shuts the *earlier* one.
///
/// Direction matters. The starvation bug was order-dependent — the earlier-declared
/// trigger's inline `data remove` ate the click record — so the pair worth pinning
/// is exactly "the later one must still fire while the earlier one is gated off".
/// `None` when the campaign has no such pair (nothing to test, nothing emitted).
fn first_shared_hitbox_pair<'a>(
    plan: &'a Plan,
) -> Option<(
    String,
    String,
    &'a delvewright_dsl::EnvTrigger,
    &'a delvewright_dsl::EnvTrigger,
)> {
    let c = plan.campaign;
    for n in &plan.npcs {
        let anchor = c
            .npcs
            .content
            .npcs
            .iter()
            .find(|d| d.id.as_str() == n.npc_id)
            .map(|d| d.anchor.as_str())
            .unwrap_or("");
        let riders: Vec<&delvewright_dsl::EnvTrigger> = c
            .quests
            .content
            .triggers
            .iter()
            .filter(|t| trigger_rides_npc(t, anchor, &n.npc_id))
            .collect();
        for (i, a) in riders.iter().enumerate() {
            for b in &riders[i + 1..] {
                if trigger_shut_under_open(c, a, b) {
                    return Some((n.npc_id.clone(), n.tag.clone(), a, b));
                }
            }
        }
    }
    None
}

/// Whether `a`'s gate is shut under the flag assignment that opens `b` — every flag
/// `b` requires set, every other flag (including everything `b` forbids) unset.
/// Both gates are read to act ([`plan::ActTerms`]): a leaned condition's terms
/// are the gate's terms.
fn trigger_shut_under_open(
    c: &delvewright_dsl::Campaign,
    a: &delvewright_dsl::EnvTrigger,
    b: &delvewright_dsl::EnvTrigger,
) -> bool {
    let (a, b) = (
        plan::ActTerms::of(c, a.gate()),
        plan::ActTerms::of(c, b.gate()),
    );
    // Shut if a required flag is not among the flags this assignment sets, or a
    // forbidden flag is.
    a.requires_flags
        .iter()
        .any(|f| !b.requires_flags.contains(f))
        || a.forbids_flags.iter().any(|f| b.requires_flags.contains(f))
}

/// Generated PackTest for the round-8 island defect: **two flag-gated click triggers
/// on ONE NPC hitbox, both reachable, neither starving the other**.
///
/// The island's giant carried `wake-the-giant` (requires `flag/asleep`) and
/// `his-house` (requires `flag/sealed`, forbids `flag/asleep`) on a single
/// interaction entity. The old emission cleared the `attack` record inline, per
/// trigger, immediately after that trigger's own fire clause — so the
/// earlier-declared `wake-the-giant` consumed the click even with its gate shut and
/// `his-house` could never fire. Declaration order silently decided which of two
/// legal triggers worked.
///
/// The template drives the real hardware: it writes the `attack` compound vanilla
/// writes on a left-click, runs the real `tick`, and reads the per-trigger fire
/// sentinel `#trig_<id>` (see [`env_trigger_fns`]) to see which one actually ran.
/// Both directions are asserted — the gated-off trigger must stay silent AND its
/// sibling must fire — so the test fails both on the original starvation and on any
/// future change that lets a shut gate fire.
///
/// Emitted only for a campaign that has such a pair, so every other campaign is
/// byte-identical.
pub(super) fn emit_shared_hitbox_packtest(plan: &Plan, out: &mut BuildOutput, skips: &mut Skips) {
    let ns = &plan.namespace;
    let c = plan.campaign;
    let Some((npc_id, npc_tag, early, late)) = first_shared_hitbox_pair(plan) else {
        return;
    };
    let (early_terms, late_terms) = (
        plan::ActTerms::of(c, early.gate()),
        plan::ActTerms::of(c, late.gate()),
    );
    if !early_terms.drivable() || !late_terms.drivable() {
        let mut unleaned = early_terms.unleaned.clone();
        unleaned.extend(late_terms.unleaned.iter().cloned());
        skip(skips, "v06_shared_hitbox", unleaned);
        return;
    }
    let a = plan::safe_local(early.id.as_str());
    let b = plan::safe_local(late.id.as_str());
    let hitbox = format!("@e[type=minecraft:interaction,tag={npc_tag},limit=1]");
    let rec_late = trigger_record(late);
    let rec_early = trigger_record(early);

    // Every flag either trigger names, deduplicated in declaration order — the set
    // the template writes and must hand back untouched (flags are party state, and
    // the batch server is shared).
    let mut flags: Vec<&str> = Vec::new();
    for t in [&early_terms, &late_terms] {
        for f in t.requires_flags.iter().chain(t.forbids_flags.iter()) {
            if !flags.contains(&f.as_str()) {
                flags.push(f.as_str());
            }
        }
    }
    // `open` writes the assignment that opens `t`: every required flag set, every
    // other named flag cleared — and then the rest of `t`'s gate, which the flag
    // pass cannot express. The union above is what makes the SIBLING's flags
    // explicit (the point of this template is that the other trigger is shut), so
    // it stays; `packtest_gate_drive` then owns `t`'s own terms, including the
    // v0.10 numeric axis this site used to drop on the floor.
    let open = |t: &plan::ActTerms| -> Vec<String> {
        let mut v: Vec<String> = flags
            .iter()
            .map(|f| {
                let want = usize::from(t.requires_flags.iter().any(|r| r == f));
                format!(
                    "scoreboard players set {} {} {want}",
                    plan::PARTY,
                    plan::flag_score(f)
                )
            })
            .collect();
        v.extend(state_drive_lines(plan, &t.requires_state, true));
        v
    };

    let mut t = packtest_header(&format!(
        "{}: `{}` and `{}` share NPC `{npc_id}`'s hitbox — each fires on its own flags",
        artifact_title(c),
        early.id.as_str(),
        late.id.as_str()
    ));
    t.extend(settled_setup(ns));
    // Own init (batch contract): rebuild every NPC so exactly one hitbox exists.
    for n in &plan.npcs {
        t.push(format!("kill @e[tag={}]", n.tag));
    }
    t.push(format!("function {ns}:setup_finish"));
    if npc_is_deferred(c, &npc_id) {
        t.push(format!("function {ns}:{}", spawn_npc_fn(&npc_id)));
    }
    // Precondition: ONE interaction entity wears BOTH trigger tags. Without this the
    // rest of the template would pass vacuously on two separate hitboxes.
    t.push(format!(
        "execute store result score #shr_one dw.sys if entity @e[type=minecraft:interaction,tag=dw_trig_{a},tag=dw_trig_{b}]"
    ));
    t.push("assert score #shr_one dw.sys matches 1".to_string());

    // --- The regression. Later trigger open, earlier trigger gated shut. ---
    t.extend(open(&late_terms));
    t.push(format!("scoreboard players set #trig_{a} dw.sys 0"));
    t.push(format!("scoreboard players set #trig_{b} dw.sys 0"));
    t.push(format!(
        "data modify entity {hitbox} {rec_late} set value {{player:[I;0,0,0,0],timestamp:1L}}"
    ));
    t.extend(shielded_tick(ns));
    // The starved trigger: 0 before the fix, 1 after.
    t.push(format!("assert score #trig_{b} dw.sys matches 1"));
    // …and the gated-off one stayed silent, which is what made its consumption a bug.
    t.push(format!("assert score #trig_{a} dw.sys matches 0"));
    // Consumption is unchanged: the record is gone by the end of the same pass.
    t.push(format!(
        "execute store result score #shr_rec dw.sys if data entity {hitbox} {rec_late}"
    ));
    t.push("assert score #shr_rec dw.sys matches 0".to_string());

    // --- The mirror. Earlier trigger open: it fires, so both are reachable. ---
    // Rebuild the hitbox first — the earlier trigger's own effects may have removed
    // the NPC (the island's `wake-the-giant` despawns the giant it wakes).
    for n in &plan.npcs {
        t.push(format!("kill @e[tag={}]", n.tag));
    }
    t.push(format!("function {ns}:setup_finish"));
    if npc_is_deferred(c, &npc_id) {
        t.push(format!("function {ns}:{}", spawn_npc_fn(&npc_id)));
    }
    t.extend(open(&early_terms));
    t.push(format!("scoreboard players set #trig_{a} dw.sys 0"));
    t.push(format!("scoreboard players set #trig_{b} dw.sys 0"));
    t.push(format!(
        "data modify entity {hitbox} {rec_early} set value {{player:[I;0,0,0,0],timestamp:1L}}"
    ));
    t.extend(shielded_tick(ns));
    t.push(format!("assert score #trig_{a} dw.sys matches 1"));

    // Leave no poison: clear every flag written, drop any actor the fired triggers
    // staged, and put the NPCs back the way `setup_finish` makes them.
    for f in &flags {
        t.push(format!(
            "scoreboard players set {} {} 0",
            plan::PARTY,
            plan::flag_score(f)
        ));
    }
    for act in &c.quests.content.actors {
        t.push(format!(
            "kill @e[tag=dw_actor_{}]",
            plan::safe_local(act.id.as_str())
        ));
    }
    for n in &plan.npcs {
        t.push(format!("kill @e[tag={}]", n.tag));
    }
    t.push(format!("function {ns}:setup_finish"));
    out.insert(
        format!("packtest-datapack/data/{ns}/test/v06_shared_hitbox.mcfunction"),
        lines(&t).into_bytes(),
    );
}

/// The lines that open a trigger's `serves` terms for its own dispatch
/// (spec-0117 §5.3): a served objective pending (its quest active, every
/// `after` complete, itself not), a served gate sealed — and, for a shortcut
/// door's own answer, the dummy stood on the door's sealed side.
pub(super) fn serves_drive(plan: &Plan, t: &delvewright_dsl::EnvTrigger, sel: &str) -> Vec<String> {
    let party = plan::PARTY;
    let mut v = Vec::new();
    match &t.serves {
        Some(delvewright_dsl::Serves::Objective(o)) => {
            v.extend(objective_drive(plan, o.as_str(), Some(false)));
        }
        Some(delvewright_dsl::Serves::Gate(g)) => {
            v.extend(gate_drive(plan, g.as_str(), true));
            if t.addresses_presser()
                && let Some(side) = plan
                    .shortcuts
                    .iter()
                    .find(|s| s.gate_anchor == g.as_str())
                    .and_then(|s| s.sealed_side.as_ref())
                && let Some(c) = side.approach_cells().first()
            {
                v.push(format!(
                    "tp {sel} {} {} {}",
                    center(c[0]),
                    corner(c[1]),
                    center(c[2])
                ));
            }
        }
        None => {}
    }
    let _ = party;
    v
}

/// The terms of objective `oid`'s pending state: its quest active, every
/// `after` complete, and itself complete (`Some(true)`), not (`Some(false)`),
/// or its quest not active (`None`).
fn objective_drive(plan: &Plan, oid: &str, complete: Option<bool>) -> Vec<String> {
    let party = plan::PARTY;
    let Some((q, o)) = plan.campaign.quests.content.quests.iter().find_map(|q| {
        q.objectives
            .iter()
            .find(|o| o.id().as_str() == oid)
            .map(|o| (q, o))
    }) else {
        return Vec::new();
    };
    let mut v = vec![format!(
        "scoreboard players set {party} {} {}",
        quest_active_score(q.id.as_str()),
        if complete.is_some() { 1 } else { 0 }
    )];
    // spec-0140: the map in no mode, so nothing holds the objective.
    v.extend(super::super::mode::mode_drive(plan.campaign, q.id.as_str()));
    v.extend(super::super::quorum::after_drive(plan.campaign, o));
    v.push(format!(
        "scoreboard players set {party} {} {}",
        obj_score(oid),
        if complete == Some(true) { 1 } else { 0 }
    ));
    // Every settlement score the objective's guard reads — expired (spec-0133
    // §3), lapsed, failed — the drive owns, or a sibling that left it settled
    // decides whether the window is open.
    v.extend(super::super::quest::settlement_drive(plan.campaign, o));
    v
}

/// The terms of gate `gate`'s seal: sealed (`true`) or opened after a seal
/// (`false`).
fn gate_drive(plan: &Plan, gate: &str, sealed: bool) -> Vec<String> {
    if let Some(sc) = plan.shortcuts.iter().find(|s| s.gate_anchor == gate) {
        return vec![format!(
            "scoreboard players set #sc_{} dw.sys {}",
            sc.safe,
            if sealed { 0 } else { 1 }
        )];
    }
    let safe = plan::safe_local(gate);
    vec![
        format!(
            "scoreboard players set #gseal_{safe} dw.sys {}",
            if sealed { 1 } else { 0 }
        ),
        format!("scoreboard players set #gsealed_{safe} dw.sys 1"),
    ]
}

/// **The owner of answer `a`, driven into the state `a` answers** (spec-0117
/// §5.2): every term the owner's state function reads written to the value
/// that puts it there, the dummy's hand emptied for a `missing_item`, its acted
/// tag cleared, and a shortcut's far-side line heard from the unlock's side.
///
/// `Err` names the conditions an owning trigger's gate requires and does not
/// lean on ([`packtest_gate_drive`]): no template puts that owner in a state.
fn answer_drive(
    plan: &Plan,
    a: &crate::compiler::pressable::AnswerPlan,
    sel: &str,
) -> Result<Vec<String>, Vec<String>> {
    use crate::compiler::pressable::Owner;
    use delvewright_dsl::AnswerState;
    let party = plan::PARTY;
    let mut v = vec![format!(
        "tag {sel} remove {}",
        super::super::press::acted_tag(&a.owner_safe)
    )];
    let c = plan.campaign;
    match (&a.owner, a.state) {
        (
            Owner::Interact {
                id,
                quest,
                objective,
            },
            state,
        ) => {
            let o = &c.quests.content.quests[*quest].objectives[*objective];
            v.extend(objective_gate_drive(plan, o, true));
            v.extend(objective_drive(
                plan,
                id,
                match state {
                    AnswerState::NotYet => None,
                    AnswerState::MissingItem => Some(false),
                    AnswerState::Done => Some(true),
                },
            ));
            if state == AnswerState::MissingItem {
                v.push(format!(
                    "item replace entity {sel} weapon.mainhand with minecraft:air"
                ));
            }
        }
        (Owner::Trigger { id } | Owner::GateAnswer { id, .. }, state) => {
            let Some(t) = c
                .quests
                .content
                .triggers
                .iter()
                .find(|t| t.id.as_str() == id)
            else {
                return Ok(v);
            };
            let safe = plan::safe_local(id);
            let shut = state == AnswerState::NotYet;
            // The trigger's own gate, read to act: open for `done`, shut on its
            // first term for `not_yet` where it has one; its serves referent
            // likewise.
            let terms = plan::ActTerms::of(c, t.gate());
            if !terms.drivable() {
                return Err(terms.unleaned);
            }
            v.extend(act_terms_drive(plan, &terms, true));
            v.push(format!(
                "scoreboard players set #trig_{safe} dw.sys {}",
                if !shut && t.once { 1 } else { 0 }
            ));
            let ungated = terms.requires_flags.is_empty()
                && terms.forbids_flags.is_empty()
                && terms.requires_state.is_empty();
            if shut {
                if let Some(f) = terms.requires_flags.first() {
                    v.push(format!(
                        "scoreboard players set {party} {} 0",
                        plan::flag_score(f)
                    ));
                } else if let Some(f) = terms.forbids_flags.first() {
                    v.push(format!(
                        "scoreboard players set {party} {} 1",
                        plan::flag_score(f)
                    ));
                } else if !terms.requires_state.is_empty() {
                    v.extend(state_drive_lines(plan, &terms.requires_state, false));
                }
            }
            match &t.serves {
                Some(delvewright_dsl::Serves::Objective(o)) => v.extend(objective_drive(
                    plan,
                    o.as_str(),
                    if shut {
                        if ungated { None } else { Some(false) }
                    } else {
                        Some(true)
                    },
                )),
                Some(delvewright_dsl::Serves::Gate(g)) => {
                    if shut {
                        let gs = plan::safe_local(g.as_str());
                        if !plan.shortcuts.iter().any(|s| s.gate_anchor == g.as_str()) && ungated {
                            v.push(format!("scoreboard players set #gseal_{gs} dw.sys 0"));
                            v.push(format!("scoreboard players set #gsealed_{gs} dw.sys 0"));
                        } else {
                            v.extend(gate_drive(plan, g.as_str(), true));
                        }
                    } else {
                        v.extend(gate_drive(plan, g.as_str(), false));
                    }
                }
                None => {}
            }
        }
        (Owner::Shortcut { id }, AnswerState::NotYet) => {
            if let Some(sc) = plan.shortcuts.iter().find(|s| &s.id == id) {
                v.push(format!("scoreboard players set #sc_{} dw.sys 0", sc.safe));
                v.push(format!(
                    "tp {sel} {} {} {}",
                    center(sc.unlock[0]),
                    corner(sc.unlock[1]),
                    center(sc.unlock[2])
                ));
            }
        }
        (Owner::Shortcut { id }, _) => {
            if let Some(sc) = plan.shortcuts.iter().find(|s| &s.id == id) {
                v.push(format!("scoreboard players set #sc_{} dw.sys 1", sc.safe));
            }
        }
        (Owner::Bonfire { index }, _) => {
            v.push(format!("scoreboard players set #bf_{index} dw.sys 0"));
        }
        (Owner::Shop { .. }, _) => {}
        (Owner::TrapDisarm { id }, _) => {
            v.push(format!(
                "scoreboard players set #trapdis_{} dw.sys 1",
                plan::safe_local(id)
            ));
        }
        (Owner::TimedGateDisarm { id }, _) => {
            v.push(format!(
                "scoreboard players set #tgdis_{} dw.sys 1",
                plan::safe_local(id)
            ));
        }
    }
    Ok(v)
}

/// **A refusal is heard by everyone near the thing pressed** (spec-0117 §5.2, as
/// the pinned game plays its own refused use). One template `answer_heard_<id>`
/// per press answer: the presser and a second player stand a block either side
/// of where the cue plays — the pressed body's cell, or the presser for a body
/// with no cell — the answer's real bundle runs as the presser, and the cue's
/// own count (`#heard_<answer>`, what `playsound` reports it reached) must be at
/// least two. A cue addressed to the presser alone reaches one.
pub(super) fn emit_answer_heard_packtests(plan: &Plan, out: &mut BuildOutput) {
    // The answer's bundle runs whatever its owner's state is: no gate is
    // driven, so no condition stops one.
    let ns = &plan.namespace;
    let title = artifact_title(plan.campaign);
    for (k, a) in plan.answers().iter().enumerate() {
        let heard = super::super::press::cue_heard_holder(a);
        let id = plan::safe_local(&a.id());
        let (pin, sel) = pin_dummy(&format!("dw_t_ah_{k}"));
        let other = format!("dwah{k}");
        let them = format!("@a[name={other},limit=1]");
        let mut b = packtest_header(&format!(
            "{title}: answer `{}` is heard by every player near what was pressed, not by \
             the presser alone",
            a.id()
        ));
        b.push(format!("function {ns}:setup"));
        b.push(pin);
        b.push(format!("dummy {other} spawn"));
        match a.press.and_then(|i| plan.presses().get(i)) {
            Some(p) => {
                let [x, y, z] = p.cell;
                b.push(format!("tp {sel} {} {} {}", center(x + 1), y, center(z)));
                b.push(format!("tp {them} {} {} {}", center(x - 1), y, center(z)));
            }
            None => b.push(format!("execute at {sel} run tp {them} ~1 ~ ~")),
        }
        b.push(format!("scoreboard players set {heard} dw.sys 0"));
        b.push(format!("execute as {sel} run function {ns}:trig_{id}"));
        b.push(format!("assert score {heard} dw.sys matches 2.."));
        b.push(format!("dummy {other} leave"));
        out.insert(
            format!("packtest-datapack/data/{ns}/test/answer_heard_{k}.mcfunction"),
            lines(&b).into_bytes(),
        );
    }
}

/// **One click box, two clicks** — one PackTest per click box two presses
/// share ([`crate::compiler::pressable::shared_boxes`]): a left-click and a
/// right-click of one block, each boxed in every state, ride one
/// `minecraft:interaction`.
///
/// The template rebuilds the box from the press that summons it, then asserts
/// it is ONE entity wearing every rider's tag — without that, the rest would
/// pass vacuously on two boxes. Then, for each click a rider answers, it
/// writes the record vanilla writes for that click (`attack` for a
/// left-click, `interaction` for a right-click) on the one box, runs every
/// polled rider's own poll clause and then every clear — the clauses `tick`
/// carries, never the whole `tick` — and asserts every polled rider of that
/// click fired and every polled rider of the other click did not. A rider dispatched
/// by its advancement (a `presser`) is reached by the criterion keyed on its
/// tag, which the count proves the one box wears; its own dispatch is driven
/// by its `env_trigger_` template.
///
/// Emits nothing for a campaign with no shared box.
pub(super) fn emit_shared_box_packtests(plan: &Plan, out: &mut BuildOutput, skips: &mut Skips) {
    use crate::compiler::pressable::{Owner, box_tags, shared_boxes};
    let ns = &plan.namespace;
    let title = artifact_title(plan.campaign);
    let triggers = &plan.campaign.quests.content.triggers;
    for group in shared_boxes(plan) {
        let holder = group[0];
        let [x, y, z] = holder.cell;
        let key = format!("{x}_{y}_{z}").replace('-', "m");
        let tags = box_tags(plan, holder);
        // The riders the template drives: every authored trigger on the box,
        // with whether the tick polls it.
        let riders: Vec<(&delvewright_dsl::EnvTrigger, bool)> = group
            .iter()
            .filter_map(|p| match &p.owner {
                Owner::Trigger { id } => triggers.iter().find(|t| t.id.as_str() == id),
                _ => None,
            })
            .map(|t| {
                (
                    t,
                    !t.addresses_presser() && !trigger_is_block_bound(plan, t),
                )
            })
            .collect();
        // Every polled rider's gate, driven open; a rider whose gate requires
        // a condition it does not lean on skips the box's template by name.
        let mut drives: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        let mut unleaned: Vec<String> = Vec::new();
        for (r, polled) in &riders {
            if *polled {
                match packtest_gate_drive(plan, r.gate(), true) {
                    Ok(d) => {
                        drives.insert(r.id.as_str(), d);
                    }
                    Err(u) => unleaned.extend(u),
                }
            }
        }
        if !unleaned.is_empty() {
            skip(skips, format!("shared_box_{key}"), unleaned);
            continue;
        }
        let mut b = packtest_header(&format!(
            "{title}: one click box at {:?} carries {} press(es), and each click reaches its own",
            holder.cell,
            group.len()
        ));
        b.push(format!("function {ns}:setup"));
        // Own init (batch contract): exactly the one box this template counts.
        for t in &tags {
            b.push(format!("kill @e[type=minecraft:interaction,tag={t}]"));
        }
        if let Some(s) = super::super::press::box_summon(plan, holder) {
            b.push(s);
        }
        let all = tags
            .iter()
            .map(|t| format!("tag={t}"))
            .collect::<Vec<_>>()
            .join(",");
        b.push(format!(
            "execute store result score #sbx_{key} dw.sys if entity @e[type=minecraft:interaction,{all}]"
        ));
        b.push(format!("assert score #sbx_{key} dw.sys matches 1"));
        for t in &tags {
            b.push(format!(
                "execute store result score #sbx_{key} dw.sys if entity @e[type=minecraft:interaction,tag={t}]"
            ));
            b.push(format!("assert score #sbx_{key} dw.sys matches 1"));
        }
        let the_box = format!("@e[type=minecraft:interaction,tag={},limit=1]", holder.tag);
        // One pass per click the box answers: the record that click writes,
        // every polled rider of it fires, and no polled rider of the other
        // click does — a left-click on the box never reaches a `use`, nor a
        // right-click a `strike`.
        for rec in ["attack", "interaction"] {
            if !riders.iter().any(|(t, _)| trigger_record(t) == rec) {
                continue;
            }
            for (r, _) in &riders {
                b.push(format!(
                    "scoreboard players set #trig_{} dw.sys 0",
                    plan::safe_local(r.id.as_str())
                ));
            }
            for (r, polled) in &riders {
                if *polled && trigger_record(r) == rec {
                    b.extend(drives[r.id.as_str()].iter().cloned());
                }
            }
            b.push(format!(
                "data modify entity {the_box} {rec} set value {{player:[I;0,0,0,1],timestamp:1L}}"
            ));
            let mut clears: Vec<String> = Vec::new();
            for (r, polled) in &riders {
                if !polled {
                    continue;
                }
                let (poll, clear) = click_trigger_poll(plan, r);
                b.push(poll);
                if !clears.contains(&clear) {
                    clears.push(clear);
                }
            }
            b.extend(clears);
            // A record no polled rider reads is cleared here, so the next
            // pass starts from a box that holds no click.
            b.push(format!(
                "execute as {the_box} run data remove entity @s {rec}"
            ));
            for (r, polled) in &riders {
                if !polled {
                    continue;
                }
                let want = usize::from(trigger_record(r) == rec);
                b.push(format!(
                    "assert score #trig_{} dw.sys matches {want}",
                    plan::safe_local(r.id.as_str())
                ));
            }
        }
        out.insert(
            format!("packtest-datapack/data/{ns}/test/shared_box_{key}.mcfunction"),
            lines(&b).into_bytes(),
        );
    }
}
