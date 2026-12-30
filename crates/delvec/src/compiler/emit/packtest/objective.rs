use super::*;

/// The AND-joins of a campaign: every objective with **two or more** `after`
/// prerequisites, with its quest and arms, in deterministic content order.
/// `after: [obj/a, obj/b]` is the DSL's AND primitive (spec-0018 adds no new
/// stage-5 syntax), and under party progression it is exactly the shape two
/// players split between two rooms.
pub(super) fn and_joins(c: &delvewright_dsl::Campaign) -> Vec<(&str, &Objective)> {
    let mut out = Vec::new();
    for q in &c.quests.content.quests {
        for o in &q.objectives {
            // Two or more prerequisites ALL done: a quorum is not an AND.
            if o.after_required().len() >= 2 {
                out.push((q.id.as_str(), o));
            }
        }
    }
    out
}

/// Generated **division-of-labour** PackTests (spec-0018), one per AND-join.
///
/// The claim under test is the whole point of party progression: `n` DIFFERENT
/// players each complete exactly one arm of an `after` AND-join, and the
/// successor opens **for the party**. A single-dummy test cannot make that claim
/// — it would prove only that one player can do everything in sequence, which was
/// already true before the party holder existed. So each template spawns the
/// extra members itself with PackTest's `/dummy <name> spawn` (the framework
/// `# @dummy` supplies member 1 as `@s`) and drives one arm per member.
///
/// Three assertions, in order, and the middle one is the load-bearing negative:
///
/// 1. with no arm done, the join's real emitted guard is **not** satisfied;
/// 2. after member 1's arm alone it is **still** not satisfied (the AND is a real
///    AND — the successor does not leak open on one arm);
/// 3. after every member's arm it **is** satisfied, and the LAST member — never
///    the one who cleared the first arm — completes the join, proving each member
///    sees and can consume the successor state.
///
/// Batch model: own members (spawned and removed by this template alone,
/// under names no other template uses), own scratch holder (`#pj_<obj>`), own
/// init (every party score it reads is actively baselined), and no `await` — the
/// whole body is one atomic tick, so no sibling can interleave inside it.
///
/// `n` is the arm count, raised to `world.min_players` when the campaign declares
/// a bigger mandatory party and capped at [`MAX_PARTY`](delvewright_dsl::wave::MAX_PARTY); arms are handed out
/// round-robin, so a join with more arms than members gives someone two.
pub(super) fn emit_party_join_packtests(plan: &Plan, out: &mut BuildOutput) {
    let ns = &plan.namespace;
    let c = plan.campaign;
    let party = plan::PARTY;
    let min_players = plan::min_players(c) as usize;

    for (ji, (qid, join)) in and_joins(c).into_iter().enumerate() {
        let jid = join.id().as_str();
        let jsafe = plan::safe_local(jid);
        let arms: Vec<&str> = join.after_required().iter().map(|a| a.as_str()).collect();
        let n = arms
            .len()
            .max(min_players)
            .min(delvewright_dsl::wave::MAX_PARTY as usize);
        // Member selectors. Member 1 is the framework dummy (`@s` — the binding
        // survives teleports and can never resolve to a neighbour's dummy);
        // members 2..n are spawned here under this template's own names.
        let name = |m: usize| format!("dwj{ji}p{m}");
        let member = |m: usize| {
            if m == 0 {
                "@s".to_string()
            } else {
                format!("@a[name={},limit=1]", name(m))
            }
        };
        let scratch = format!("#pj_{jsafe}");

        let mut b = packtest_header(&format!(
            "{}: AND-join `{jid}` divides across {n} players (spec-0018)",
            artifact_title(c)
        ));
        b.push(format!("function {ns}:setup"));
        for m in 1..n {
            b.push(format!("dummy {} spawn", name(m)));
        }

        // --- own init: baseline every party score this join's guard reads ------
        let mut baseline: Vec<String> = Vec::new();
        let push_obj_baseline = |baseline: &mut Vec<String>, quest: &str, o: &Objective| {
            baseline.push(format!(
                "scoreboard players set {party} {} 1",
                quest_active_score(quest)
            ));
            // spec-0140: the guard the probe reads carries the held term of
            // the quest, so the template owns the map's mode too.
            baseline.extend(super::super::mode::mode_drive(c, quest));
            let act = plan::ActTerms::of(c, o.gate());
            for f in &act.requires_flags {
                baseline.push(format!(
                    "scoreboard players set {party} {} 1",
                    plan::flag_score(f)
                ));
            }
            for f in &act.forbids_flags {
                baseline.push(format!(
                    "scoreboard players set {party} {} 0",
                    plan::flag_score(f)
                ));
            }
        };
        // The join itself: quest active + its flag gates, its own score cleared.
        // Its `after` arms are deliberately NOT set — they are what the party
        // is about to earn.
        push_obj_baseline(&mut baseline, qid, join);
        baseline.extend(objective_state_clear(plan, join));
        // Each arm: its own prerequisites satisfied, its own score cleared.
        for arm in &arms {
            let Some((aq, ao)) =
                objective_quest(c, arm).and_then(|(q, _)| find_objective(c, arm).map(|o| (q, o)))
            else {
                continue;
            };
            push_obj_baseline(&mut baseline, aq, ao);
            baseline.extend(super::super::quorum::after_drive(c, ao));
            baseline.extend(objective_state_clear(plan, ao));
        }
        // Order-preserving dedup: sibling arms share a quest, so their
        // quest-active baselines coincide.
        let mut seen: BTreeSet<String> = BTreeSet::new();
        b.extend(baseline.into_iter().filter(|l| seen.insert(l.clone())));

        // The join's REAL emitted activation guard, materialized as a score so a
        // PackTest can assert it. Not a restatement: `pending_guard` is the very
        // function the `tick` driver uses.
        let guard = pending_guard(plan, join, &quest_active_score(qid));
        let probe = |b: &mut Vec<String>, expect: u32| {
            b.push(format!("scoreboard players set {scratch} dw.sys 0"));
            b.push(format!(
                "execute{guard} run scoreboard players set {scratch} dw.sys 1"
            ));
            b.push(format!("assert score {scratch} dw.sys matches {expect}"));
        };

        // 1. no arm done -> the join is shut.
        probe(&mut b, 0);

        // 2/3. each member clears exactly one arm (round-robin), and the party
        // score advances on THEIR action.
        for (k, arm) in arms.iter().enumerate() {
            b.push(format!(
                "execute as {} run function {ns}:complete_{}",
                member(k % n),
                safe_obj_fn(arm)
            ));
            b.push(format!("assert score {party} {} matches 1", obj_score(arm)));
            // After the FIRST arm (and while others remain) the join must still
            // be shut — the negative half that makes this an AND, not an OR.
            if k == 0 && arms.len() > 1 {
                probe(&mut b, 0);
            }
        }
        probe(&mut b, 1);

        // The successor is the PARTY's: the LAST member completes it, never the
        // one who cleared the first arm.
        b.push(format!(
            "execute as {} run function {ns}:complete_{}",
            member((arms.len() - 1) % n),
            safe_obj_fn(jid)
        ));
        b.push(format!("assert score {party} {} matches 1", obj_score(jid)));

        // No residue: the members this template spawned leave with it.
        for m in 1..n {
            b.push(format!("dummy {} leave", name(m)));
        }
        out.insert(party_join_template_path(ns, jid), lines(&b).into_bytes());
    }
}

/// Where the division-of-labour template for the AND-join `jid` lives.
pub(super) fn party_join_template_path(ns: &str, jid: &str) -> String {
    format!(
        "packtest-datapack/data/{ns}/test/party_join_{}.mcfunction",
        plan::safe_local(jid)
    )
}

/// The stage-5 objective with this id, across every quest.
fn find_objective<'a>(c: &'a delvewright_dsl::Campaign, id: &str) -> Option<&'a Objective> {
    c.quests
        .content
        .quests
        .iter()
        .flat_map(|q| &q.objectives)
        .find(|o| o.id().as_str() == id)
}

/// What one objective's `activate_o_<id>` is supposed to MAKE EXIST, so a
/// template can assert it appeared.
///
/// Derived from [`activation_commands`] — the same function that writes the
/// body — rather than from a second hand-rolled table of objective kinds. A
/// table would be the very shape this check exists to catch: a walk over the
/// kinds someone remembered, silently missing the one added next.
enum ActivationFixture {
    /// N entities carrying the objective's own tag.
    Entities { tag: String, count: usize },
    /// The objective's stack in a container slot: the collect path summons
    /// nothing and fills a block instead.
    ContainerSlot {
        pos: [i32; 3],
        slot: String,
        item: String,
    },
    /// The objective's prop block alone (spec-0093 §6.5): a block vanilla
    /// reports the use of summons nothing — the block is the whole affordance.
    Block { pos: [i32; 3], block: String },
    /// The objective's click box removed (spec-0117 §5.1): an `interact` whose
    /// block acts on its own opens its window by taking its box away.
    Removal { tag: String },
    /// Answer boxes stepped aside (`bodies::owed_uses`): a gathered `collect`
    /// owed a use on boxed bodies takes each box away, so the use is the
    /// body's own. One `dw_abody_<actor>` tag per actor.
    BoxesAside { tags: Vec<String> },
    /// The objective's stack in a holder entity's slot (spec-0111 §3.4): the
    /// collect path fills the frame or stand the piece carries.
    EntitySlot {
        selector: String,
        slot: String,
        item: String,
    },
}

fn activation_fixture(cmds: &[String]) -> Option<ActivationFixture> {
    let killed: Vec<&str> = cmds
        .iter()
        .filter_map(|c| {
            c.strip_prefix("kill @e[tag=")
                .and_then(|r| r.strip_suffix(']'))
        })
        .collect();
    if !killed.is_empty()
        && killed.len() == cmds.len()
        && killed
            .iter()
            .all(|t| t.starts_with(crate::compiler::bodies::ANSWER_BOX_TAG))
    {
        return Some(ActivationFixture::BoxesAside {
            tags: killed.iter().map(|t| (*t).to_string()).collect(),
        });
    }
    if let [one] = cmds
        && let Some(tag) = one
            .strip_prefix("kill @e[tag=")
            .and_then(|r| r.strip_suffix(']'))
    {
        return Some(ActivationFixture::Removal {
            tag: tag.to_string(),
        });
    }
    let summons = cmds.iter().filter(|c| c.starts_with("summon ")).count();
    if summons > 0 {
        // Every entity `activation_commands` summons carries the objective's own
        // tag (`dw_i_<obj>`), which is what `completion_cleanup`
        // kills them by. Read it off the first summon rather than recomputing it
        // from the objective kind.
        let tag = cmds
            .iter()
            .find(|c| c.starts_with("summon "))
            .and_then(|c| c.split('"').find(|s| s.starts_with("dw_i_")))?
            .to_string();
        return Some(ActivationFixture::Entities {
            tag,
            count: summons,
        });
    }
    // `setblock <x> <y> <z> <block>` and nothing else: a block-bound interact.
    if let [one] = cmds
        && let Some(rest) = one.strip_prefix("setblock ")
    {
        let f: Vec<&str> = rest.splitn(4, ' ').collect();
        if let [x, y, z, block] = f.as_slice() {
            let pos = [x.parse().ok()?, y.parse().ok()?, z.parse().ok()?];
            return Some(ActivationFixture::Block {
                pos,
                block: crate::compiler::pressable::block_id(block).to_string(),
            });
        }
    }
    // `item replace entity <selector> <slot> with <item>[…] <count>` — a holder
    // entity the piece carries (spec-0111 §3.4).
    if let Some(fill) = cmds.iter().find(|c| c.starts_with("item replace entity ")) {
        let f: Vec<&str> = fill.split_whitespace().collect();
        let stack = f.iter().skip_while(|w| **w != "with").nth(1)?;
        return Some(ActivationFixture::EntitySlot {
            selector: (*f.get(3)?).to_string(),
            slot: (*f.get(4)?).to_string(),
            item: stack
                .split_once('[')
                .map(|(id, _)| id)
                .unwrap_or(stack)
                .to_string(),
        });
    }
    // `item replace block <x> <y> <z> <slot> with <item>[…] <count>` — the first
    // fill, the objective's own stack in the slot it lands in.
    let fill = cmds.iter().find(|c| c.starts_with("item replace block "))?;
    let f: Vec<&str> = fill.split_whitespace().collect();
    let pos = [
        f.get(3)?.parse().ok()?,
        f.get(4)?.parse().ok()?,
        f.get(5)?.parse().ok()?,
    ];
    // `item replace block <x> <y> <z> <slot> with <stack> [<count>]` — the stack
    // is the field AFTER the `with` keyword, which is read by name rather than
    // by a counted offset. The item id alone, without its component tail: `if
    // items block` takes an item predicate, and the id is the part of the stack
    // the activation is being judged on.
    let stack = f.iter().skip_while(|w| **w != "with").nth(1)?;
    let item = stack
        .split_once('[')
        .map(|(id, _)| id)
        .unwrap_or(stack)
        .to_string();
    let slot = (*f.get(6)?).to_string();
    Some(ActivationFixture::ContainerSlot { pos, slot, item })
}

/// Every objective's own activation body really materialises THAT objective's
/// affordance.
///
/// `activate_o_<id>` is per-objective code: it summons the objective's own
/// hitbox or marker at the objective's own cell, or fills the objective's own
/// container with the objective's own stack. The gallery drove two of five —
/// both interact-shaped — so all three `reach` markers shipped with no runtime
/// proof that the thing a player is told to walk to ever appears.
///
/// Residue-free by construction, which is what lets it run beside the templates
/// that already drive an activation: it never zeroes the `#act_<id>` latch (that
/// would tell the campaign tick an objective is live when it is not) and it
/// takes a BEFORE count, so it neither assumes a fresh world nor destroys a
/// sibling's fixtures — it removes exactly the entities it caused.
pub(super) fn emit_objective_activation_packtests(
    plan: &Plan,
    out: &mut BuildOutput,
    holders: &[crate::compiler::holders::OwnedHolder],
) {
    let ns = &plan.namespace;
    let title = artifact_title(plan.campaign);
    for q in &plan.campaign.quests.content.quests {
        let area = plan.quest_area(q.id.as_str()).unwrap_or("");
        for o in &q.objectives {
            let oid = o.id().as_str();
            let cmds = activation_commands(plan, holders, area, o);
            let Some(mut fixture) = activation_fixture(&cmds) else {
                continue;
            };
            // A collect's stack is read as its completion reads it — the
            // holder's mark included (spec-0111 §4.2) — so a fill that lost the
            // mark reads as no fill.
            if let (
                Some(p),
                ActivationFixture::ContainerSlot { item, .. }
                | ActivationFixture::EntitySlot { item, .. },
            ) = (collect_predicate(o), &mut fixture)
            {
                *item = p;
            }
            let safe = plan::safe_local(oid);
            let mut b = packtest_header(&format!(
                "{title}: activating objective `{oid}` places its own affordance"
            ));
            b.push(format!("function {ns}:setup"));
            match &fixture {
                ActivationFixture::Entities { tag, count } => {
                    b.push(format!(
                        "execute store result score #fx0_{safe} dw.sys if entity @e[tag={tag}]"
                    ));
                    b.push(format!("function {ns}:activate_o_{safe}"));
                    b.push(format!(
                        "execute store result score #fx1_{safe} dw.sys if entity @e[tag={tag}]"
                    ));
                    b.push(format!(
                        "scoreboard players operation #fx1_{safe} dw.sys -= #fx0_{safe} dw.sys"
                    ));
                    b.push(format!("assert score #fx1_{safe} dw.sys matches {count}"));
                    // Remove exactly what this template caused, and nothing else.
                    b.push(format!("kill @e[tag={tag},limit={count}]"));
                }
                ActivationFixture::Removal { tag } => {
                    // The window opens: the box goes. Restored from the press's
                    // own summon, so the template leaves the world as it found it.
                    b.push(format!("function {ns}:activate_o_{safe}"));
                    b.push(format!(
                        "execute store result score #fx1_{safe} dw.sys if entity @e[tag={tag}]"
                    ));
                    b.push(format!("assert score #fx1_{safe} dw.sys matches 0"));
                    if let Some(p) = crate::compiler::pressable::press_of_objective(plan, oid)
                        && let Some(summon) = super::super::press::box_summon_once(plan, p)
                    {
                        b.push(summon);
                    }
                }
                ActivationFixture::BoxesAside { tags } => {
                    // Each body stands with its box before the window opens —
                    // spawned here when it was not standing, and only then
                    // removed again; its box stood by its own unheld summon, so
                    // the read before is a fact whatever latch an earlier
                    // template left — and none wears one once it has.
                    let summons: Vec<Option<String>> = tags
                        .iter()
                        .map(|tag| {
                            let actor = &tag[crate::compiler::bodies::ANSWER_BOX_TAG.len()..];
                            plan.campaign
                                .quests
                                .content
                                .actors
                                .iter()
                                .find(|a| plan::safe_local(a.id.as_str()) == actor)
                                .and_then(|a| {
                                    super::super::actor::actor_answer_box_summon(plan.campaign, a)
                                })
                        })
                        .collect();
                    for (i, tag) in tags.iter().enumerate() {
                        let actor = &tag[crate::compiler::bodies::ANSWER_BOX_TAG.len()..];
                        b.push(format!(
                            "execute store result score #fx0_{safe}_{i} dw.sys if entity \
                             @e[tag=dw_pup_{actor}]"
                        ));
                        b.push(format!("function {ns}:spawn_actor_{actor}"));
                        b.extend(summons[i].clone());
                        b.push(format!(
                            "execute store result score #fx1_{safe} dw.sys if entity @e[tag={tag}]"
                        ));
                        b.push(format!("assert score #fx1_{safe} dw.sys matches 1"));
                    }
                    b.push(format!("function {ns}:activate_o_{safe}"));
                    for tag in tags {
                        b.push(format!(
                            "execute store result score #fx1_{safe} dw.sys if entity @e[tag={tag}]"
                        ));
                        b.push(format!("assert score #fx1_{safe} dw.sys matches 0"));
                    }
                    for (i, tag) in tags.iter().enumerate() {
                        let actor = &tag[crate::compiler::bodies::ANSWER_BOX_TAG.len()..];
                        b.push(format!(
                            "execute if score #fx0_{safe}_{i} dw.sys matches 0 run kill \
                             @e[tag=dw_actor_{actor}]"
                        ));
                        if let Some(rest) = summons[i]
                            .as_deref()
                            .and_then(|l| l.strip_prefix("execute "))
                        {
                            b.push(format!(
                                "execute if score #fx0_{safe}_{i} dw.sys matches 1.. {rest}"
                            ));
                        }
                    }
                }
                ActivationFixture::ContainerSlot { pos, slot, item } => {
                    let (x, y, z) = (pos[0], pos[1], pos[2]);
                    // Empty the objective's own slot first, so the after-read is a
                    // fact about this activation rather than about whatever stood
                    // in the container already. The activation refills it, which
                    // is also the cleanup.
                    b.push(format!(
                        "item replace block {x} {y} {z} {slot} with minecraft:air"
                    ));
                    b.push(format!(
                        "execute store success score #fx0_{safe} dw.sys if items block {x} {y} {z} \
                         {slot} {item}"
                    ));
                    b.push(format!("assert score #fx0_{safe} dw.sys matches 0"));
                    b.push(format!("function {ns}:activate_o_{safe}"));
                    b.push(format!(
                        "execute store success score #fx1_{safe} dw.sys if items block {x} {y} {z} \
                         {slot} {item}"
                    ));
                    b.push(format!("assert score #fx1_{safe} dw.sys matches 1"));
                }
                ActivationFixture::EntitySlot {
                    selector,
                    slot,
                    item,
                } => {
                    // Empty the holder's own slot first, so the after-read is a
                    // fact about this activation; the activation refills it,
                    // which is also the cleanup.
                    b.push(format!(
                        "item replace entity {selector} {slot} with minecraft:air"
                    ));
                    b.push(format!(
                        "execute store success score #fx0_{safe} dw.sys if items entity \
                         {selector} {slot} {item}"
                    ));
                    b.push(format!("assert score #fx0_{safe} dw.sys matches 0"));
                    b.push(format!("function {ns}:activate_o_{safe}"));
                    b.push(format!(
                        "execute store success score #fx1_{safe} dw.sys if items entity \
                         {selector} {slot} {item}"
                    ));
                    b.push(format!("assert score #fx1_{safe} dw.sys matches 1"));
                }
                ActivationFixture::Block { pos, block } => {
                    let (x, y, z) = (pos[0], pos[1], pos[2]);
                    // Clear the cell first, so the after-read is a fact about this
                    // activation; the activation puts the block back, which is
                    // also the cleanup.
                    b.push(format!("setblock {x} {y} {z} minecraft:air"));
                    b.push(format!(
                        "execute store success score #fx0_{safe} dw.sys if block {x} {y} {z} {block}"
                    ));
                    b.push(format!("assert score #fx0_{safe} dw.sys matches 0"));
                    b.push(format!("function {ns}:activate_o_{safe}"));
                    b.push(format!(
                        "execute store success score #fx1_{safe} dw.sys if block {x} {y} {z} {block}"
                    ));
                    b.push(format!("assert score #fx1_{safe} dw.sys matches 1"));
                }
            }
            out.insert(
                format!("packtest-datapack/data/{ns}/test/obj_activate_{safe}.mcfunction"),
                lines(&b).into_bytes(),
            );
        }
    }
}

pub(super) fn objective_activation_watch_claim(plan: &Plan) -> crate::compiler::watch::Claim {
    crate::compiler::watch::Claim {
        mechanic: "objective-activation",
        kind: crate::compiler::watch::ClaimKind::Body,
        families: vec!["activate_o_".to_string()],
        declared: plan
            .campaign
            .quests
            .content
            .quests
            .iter()
            .flat_map(|q| q.objectives.iter())
            .map(|o| plan::safe_local(o.id().as_str()))
            .collect(),
    }
}

/// Emit a per-verb mechanism PackTest for the first `kill` / `collect` /
/// `interact` objective, plus a flag-gate test for the first flag-gated
/// collect/interact objective and a forbid-gate test for the first
/// `forbids_flags`-gated one (v0.6 negative gate).
pub(super) fn emit_verb_packtests(
    plan: &Plan,
    out: &mut BuildOutput,
    holders: &[crate::compiler::holders::OwnedHolder],
) {
    let ns = &plan.namespace;
    let c = plan.campaign;
    // A `collect` that takes from a holder ENTITY (spec-0111) fills no block;
    // its own `obj_activate_<obj>` and `holder_<id>` templates prove it, and
    // the block-shaped verb templates below are not about it.
    let on_entity = |o: &Objective| {
        holders
            .iter()
            .any(|h| h.collect.as_deref() == Some(o.id().as_str()))
    };

    let mut write = |name: &str, body: Vec<String>| {
        out.insert(
            format!("packtest-datapack/data/{ns}/test/{name}.mcfunction"),
            lines(&body).into_bytes(),
        );
    };

    // Collect (quest, objective) pairs by verb, in declared order.
    let mut first_kill = None;
    // Prefer a kill whose wave contains an armed mob so the armed-equipment assert
    // (M2 round-2 fix 1) is actually exercised — the equipment bug hid for a whole
    // milestone precisely because nothing looked. Falls back to the first kill.
    let mut first_armed_kill = None;
    let mut first_collect = None;
    // The first `collect` that adopts a prefab container (DSL v0.8).
    let mut first_collect_adopted = None;
    let mut first_interact = None;
    // The first `interact` that actually gates on an item — the subject of the
    // held-vs-carried test below. Distinct from `first_interact`, which may be
    // ungated and would make that test vacuous.
    let mut first_interact_item = None;
    // The first `interact` whose presented item leaves the hand (spec-0114
    // §6.3) — the subject of the take's count assertion.
    let mut first_interact_takes = None;
    let mut first_flag_gated = None;
    let mut first_forbid_gated = None;
    for q in &c.quests.content.quests {
        for o in q.objectives.iter().filter(|o| !on_entity(o)) {
            let qid = q.id.as_str();
            match o {
                Objective::Kill { wave, .. } => {
                    if first_kill.is_none() {
                        first_kill = Some((qid, o));
                    }
                    if first_armed_kill.is_none()
                        && plan::wave_of(c, wave.as_str()).is_some_and(|w| {
                            w.mobs.iter().any(|m| {
                                effective_mainhand(&m.entity, m.equipment.as_ref()).is_some()
                            })
                        })
                    {
                        first_armed_kill = Some((qid, o));
                    }
                }
                Objective::Collect { .. } if first_collect.is_none() => {
                    first_collect = Some((qid, o))
                }
                Objective::Interact { .. } => {
                    if first_interact.is_none() {
                        first_interact = Some((qid, o));
                    }
                    if first_interact_takes.is_none() && o.taken_item().is_some() {
                        first_interact_takes = Some((qid, o));
                    }
                    if first_interact_item.is_none()
                        && matches!(
                            o,
                            Objective::Interact {
                                requires_item: Some(_),
                                ..
                            }
                        )
                    {
                        first_interact_item = Some((qid, o));
                    }
                }
                _ => {}
            }
            // v0.8: the first `collect` that ADOPTS a prefab container.
            // Distinct from `first_collect`, which may keep the compiler-placed
            // chest and would make the adoption assertions vacuous.
            if first_collect_adopted.is_none() && o.collect_holder().is_some() {
                first_collect_adopted = Some((qid, o));
            }
            if first_flag_gated.is_none()
                && !plan::ActTerms::of(c, o.gate()).requires_flags.is_empty()
                && matches!(o, Objective::Collect { .. } | Objective::Interact { .. })
            {
                first_flag_gated = Some((qid, o));
            }
            if first_forbid_gated.is_none()
                && !plan::ActTerms::of(c, o.gate()).forbids_flags.is_empty()
                && matches!(o, Objective::Collect { .. } | Objective::Interact { .. })
            {
                first_forbid_gated = Some((qid, o));
            }
        }
    }
    let first_kill = first_armed_kill.or(first_kill);

    // spec-0145 §5.2: every `when` whose condition the engine derives,
    // completed by bringing its condition about and by nothing else.
    for (id, b) in when_templates(plan) {
        write(&format!("verb_when_{}", plan::safe_local(id)), b);
    }

    // kill: spawn the wave, drain the countdown via the kill reward, tick,
    // assert the objective completed.
    if let Some((qid, o)) = first_kill
        && let Objective::Kill { id, wave, .. } = o
        && let Some(w) = plan::wave_of(c, wave.as_str())
    {
        let total = plan::wave_base_total(w);
        let ws = plan::safe_local(wave.as_str());
        let (pin, sel) = pin_dummy("dw_t_vkil");
        let mut b = packtest_header(&format!(
            "{}: kill wave `{wave}` -> countdown -> complete",
            artifact_title(c)
        ));
        b.push(format!("function {ns}:setup"));
        // Pin this test's own dummy (see `pin_dummy`) and drive the whole chain
        // on it alone; actively zero the asserted objective first.
        b.push(pin);
        b.push(format!(
            "scoreboard players set {} {} 0",
            plan::PARTY,
            obj_score(id.as_str())
        ));
        b.extend(packtest_preamble(plan, qid, o, true, &sel));
        // Clear the wave tag before the fresh spawn — a sibling test may have
        // already fired this spawn-wave (`spawn_<wave>` is unguarded).
        b.push(format!("kill @e[tag={}]", plan::wave_tag(wave.as_str())));
        b.extend(super::super::wave::packtest_spawn_lines(plan, &ws));
        b.push(format!(
            "assert score {} {} matches {total}",
            plan::wave_counter(wave.as_str()),
            plan::WAVE_OBJECTIVE
        ));
        // The armed mob really holds its weapon (M2 round-2 fix 1). `HandItems`
        // failed silently for a whole milestone because no test looked; this
        // exercises the vanilla `execute if items entity … weapon.mainhand …`
        // condition (1.21.11 `minecraft:item_slots` + `minecraft:item_predicate`)
        // and bridges the result to `assert score` — using only PackTest commands
        // known-good on the validation server, not a newer `assert items`.
        // The asserted item is the mob's *effective* main hand — an author's
        // `equipment.main_hand` override when present, the default table
        // otherwise — so the assertion always describes the summon this same
        // compiler emitted (see `effective_mainhand`). A wave may seat bodies of
        // one kind with that weapon and without it, so the claim is their
        // number: every body the declaration arms with it holds it, and no
        // other body of the kind does.
        if let Some((mob, item)) = w
            .mobs
            .iter()
            .find_map(|m| effective_mainhand(&m.entity, m.equipment.as_ref()).map(|it| (m, it)))
        {
            b.push("scoreboard players set #armed_vkil dw.sys 0".to_string());
            b.push(format!(
                "execute as @e[tag={},type={}] if items entity @s weapon.mainhand {item} \
                 run scoreboard players add #armed_vkil dw.sys 1",
                plan::wave_tag(wave.as_str()),
                mob.entity,
            ));
            let armed: u32 = w
                .mobs
                .iter()
                .filter(|m| {
                    m.entity == mob.entity
                        && effective_mainhand(&m.entity, m.equipment.as_ref()) == Some(item)
                })
                .map(|m| m.count.base())
                .sum();
            b.push(format!("assert score #armed_vkil dw.sys matches {armed}"));
        }
        b.push(format!("kill @e[tag={}]", plan::wave_tag(wave.as_str())));
        for _ in 0..total {
            b.push(format!("execute as {sel} run function {ns}:k_reward_{ws}"));
        }
        b.push(format!("function {ns}:tick"));
        b.push(format!(
            "assert score {} {} matches 1",
            plan::PARTY,
            obj_score(id.as_str())
        ));
        write("verb_kill", b);
    }

    // kill, with NOBODY credited for the deaths. The countdown used to be a tally
    // of `minecraft:player_killed_entity` grants, and vanilla has no trigger for
    // "this entity died" — so a wave mob that fell, burned, drowned, walked into a
    // lethal volume or was cut down by another mob left the countdown stuck above
    // zero and the objective open forever, along with everything gated behind it.
    // `/kill` is the cheapest death vanilla has that credits no player, and it is
    // the same shape as every one of those: health to zero, no advancement.
    //
    // Deliberately NOT written as a variant of `verb_kill`: that one drives
    // `k_reward_<wave>` by hand, so it can only ever prove the tally path. This
    // one never touches the reward, which is exactly what makes it able to fail.
    if let Some((qid, o)) = first_kill
        && let Objective::Kill { id, wave, .. } = o
        && let Some(w) = plan::wave_of(c, wave.as_str())
    {
        let total = plan::wave_base_total(w);
        let ws = plan::safe_local(wave.as_str());
        let tag = plan::wave_tag(wave.as_str());
        let counter = plan::wave_counter(wave.as_str());
        let wobj = plan::WAVE_OBJECTIVE;
        let (pin, sel) = pin_dummy("dw_t_vkun");
        let mut b = packtest_header(&format!(
            "{}: wave `{wave}` clears when its bodies die with no player credited",
            artifact_title(c)
        ));
        b.push(format!("function {ns}:setup"));
        b.push(pin);
        b.push(format!(
            "scoreboard players set {} {} 0",
            plan::PARTY,
            obj_score(id.as_str())
        ));
        b.extend(packtest_preamble(plan, qid, o, true, &sel));
        // Own init: `spawn_<wave>` is unguarded and a sibling may already have
        // fired it, so clear before spawning — the spawn is what writes the total.
        b.push(format!("kill @e[tag={tag}]"));
        b.extend(super::super::wave::packtest_spawn_lines(plan, &ws));
        b.push(format!("assert score {counter} {wobj} matches {total}"));
        // Every body dies, and no player is credited with any of it.
        b.push(format!("kill @e[tag={tag}]"));
        b.push(format!("function {ns}:tick"));
        // The outcome is the objective, and only the countdown reaching zero can
        // produce it — so this one assertion carries the whole mechanism,
        // including that corpses still in their death animation are not counted.
        // The countdown itself is deliberately NOT asserted here: after the drive
        // it is an outcome `spawn_<wave>` also writes, and `DW0807` would then
        // (correctly) make every gate on the quest that spawns this wave this
        // template's business.
        b.push(format!(
            "assert score {} {} matches 1",
            plan::PARTY,
            obj_score(id.as_str())
        ));
        write("verb_kill_uncredited", b);
    }

    // collect: satisfy guards + hold the item, run the collect reward, assert.
    if let Some((qid, o)) = first_collect
        && let Objective::Collect { id, .. } = o
    {
        let (pin, sel) = pin_dummy("dw_t_vcol");
        let mut b = packtest_header(&format!(
            "{}: collect -> reward completes objective",
            artifact_title(c)
        ));
        b.push(format!("function {ns}:setup"));
        // Pin this test's own dummy (see `pin_dummy`) and drive/assert on it
        // alone; actively zero the asserted objective first.
        b.push(pin);
        b.push(format!(
            "scoreboard players set {} {} 0",
            plan::PARTY,
            obj_score(id.as_str())
        ));
        b.extend(packtest_preamble(plan, qid, o, true, &sel));
        b.push(format!(
            "execute as {sel} run function {ns}:c_reward_{}",
            plan::safe_local(id.as_str())
        ));
        b.push(format!(
            "assert score {} {} matches 1",
            plan::PARTY,
            obj_score(id.as_str())
        ));
        write("verb_collect", b);
    }

    // interact: hold the required item, fire the trigger, tick, assert. When
    // the objective takes the item it is shown (spec-0114 §6.3), the test also
    // asserts the presenting player holds exactly one fewer of it after the
    // click — the perturbation only `takes_item` can move. The first interact
    // is `verb_interact`; a later one that takes, when the first does not, is
    // `verb_interact_takes`, so the take is proven wherever the campaign has one.
    let interact_test = |qid: &str, o: &Objective, tag: &str, title: &str| -> Option<Vec<String>> {
        let Objective::Interact { id, .. } = o else {
            return None;
        };
        let (pin, sel) = pin_dummy(tag);
        let mut b = packtest_header(&format!("{}: {title}", artifact_title(c)));
        b.push(format!("function {ns}:setup"));
        // Pin this test's own dummy (see `pin_dummy`) and drive/assert on it
        // alone — the old `@a`-wide preamble was the round-5 flag leak that
        // poisoned `verb_flag_gate`'s withheld phase.
        b.push(pin);
        b.push(format!(
            "scoreboard players set {} {} 0",
            plan::PARTY,
            obj_score(id.as_str())
        ));
        b.extend(packtest_preamble(plan, qid, o, true, &sel));
        // The take: a second stack of the item beside the one in the hand, so
        // "exactly one fewer" is distinguishable from "all of them" for an item
        // of any stack size. `clear … 0` counts without removing.
        let taken = o.taken_item();
        if let Some(it) = taken {
            b.push(format!("item replace entity {sel} inventory.0 with {it}"));
            b.push(format!(
                "execute store result score #take_before dw.sys run clear {sel} {it} 0"
            ));
            b.push("assert score #take_before dw.sys matches 2".to_string());
        }
        // spec-0093 §6.5: a block a hand presses has no hitbox and no chat
        // command; its press is the advancement, so the test GRANTS it — which
        // runs the reward as the dummy — and the reward is what sets the score.
        if crate::compiler::pressable::press_of_objective(plan, id.as_str())
            .is_some_and(|p| p.block_detects(crate::compiler::pressable::State::Open))
        {
            b.push(format!(
                "advancement grant {sel} only {ns}:i_{}",
                plan::safe_local(id.as_str())
            ));
        } else {
            b.push(format!(
                "scoreboard players set {sel} {} 1",
                plan::interact_trigger(id.as_str())
            ));
        }
        b.push(format!("function {ns}:tick"));
        b.push(format!(
            "assert score {} {} matches 1",
            plan::PARTY,
            obj_score(id.as_str())
        ));
        if let Some(it) = taken {
            b.push(format!(
                "execute store result score #take_after dw.sys run clear {sel} {it} 0"
            ));
            b.push("assert score #take_after dw.sys matches 1".to_string());
        }
        Some(b)
    };
    if let Some((qid, o)) = first_interact_takes
        && first_interact.is_some_and(|(_, f)| f.id() != o.id())
        && let Some(b) = interact_test(
            qid,
            o,
            "dw_t_vtake",
            "interact takes one of the item it is shown",
        )
    {
        write("verb_interact_takes", b);
    }
    if let Some((qid, o)) = first_interact
        && let Objective::Interact { id, .. } = o
        && let Some(b) = interact_test(qid, o, "dw_t_vint", "interact trigger + item -> complete")
    {
        write("verb_interact", b);

        // A click that lands before its quest is armed is DISCARDED, and a real
        // click afterwards still works.
        //
        // This is the runtime half of the arming invariant. The compile-time half
        // (`tests/it/tick_arming.rs`) pins that the arming quest's lines precede the
        // adjudication, so a pending click can never be lost to same-tick
        // ordering. What a live server has to show is the other half: the
        // unconditional reset really does SPEND a premature click rather than
        // bank it — because a banked click would auto-complete the objective the
        // instant the quest armed, with nobody having clicked anything.
        let (pin, sel) = pin_dummy("dw_t_varm");
        let trigger = plan::interact_trigger(id.as_str());
        let obj = obj_score(id.as_str());
        let qa = quest_active_score(qid);
        let party = plan::PARTY;
        let mut b = packtest_header(&format!(
            "{}: a click before the quest is armed is spent, not banked",
            artifact_title(c)
        ));
        b.push(format!("function {ns}:setup"));
        b.push(pin);
        // Baseline: objective open, quest NOT armed, and the preamble's other
        // guards satisfied so the arming flag is the only thing standing in the
        // way. The preamble sets the quest active, so it is cleared after it.
        b.push(format!("scoreboard players set {party} {obj} 0"));
        b.extend(packtest_preamble(plan, qid, o, true, &sel));
        b.push(format!("scoreboard players set {party} {qa} 0"));

        // --- the premature click: no completion, and no banked trigger ---
        b.push(format!("scoreboard players set {sel} {trigger} 1"));
        b.push(format!("function {ns}:tick"));
        b.push(format!("assert score {party} {obj} matches 0"));
        b.push(format!(
            "execute store result score #varm_bank dw.sys if score {sel} {trigger} matches 1.."
        ));
        b.push("assert score #varm_bank dw.sys matches 0".to_string());

        // --- arming alone must not complete it: the click is genuinely gone ---
        b.push(format!("scoreboard players set {party} {qa} 1"));
        b.push(format!("function {ns}:tick"));
        b.push(format!("assert score {party} {obj} matches 0",));

        // --- and a real click, now that the quest is armed, still completes ---
        b.push(format!("scoreboard players set {sel} {trigger} 1"));
        b.push(format!("function {ns}:tick"));
        b.push(format!("assert score {party} {obj} matches 1"));
        write("verb_interact_arming", b);
    }

    // interact + `requires_item`: HELD, not merely carried. Two phases on one
    // dummy, one tick each:
    //
    //   A. the item is in the pack, the hand is empty  -> must NOT complete
    //   B. the same item is in the main hand           -> completes
    //
    // Phase A first proves the item really is carried (`if items entity @s
    // container.*` bridged to a score) — without that, "did not complete" would be
    // indistinguishable from "had no item at all", i.e. a vacuous test that the old
    // inventory-wide gate would also have passed.
    //
    // What this template deliberately does NOT assert is the `missing_item_hint`
    // narration: PackTest can observe scores, blocks and entities, but a `tellraw`
    // leaves no game state to assert against — there is no chat-log primitive, and
    // inventing a "did it narrate" scoreboard side-channel inside the emitted tick
    // would be a hack the player pays for (no-hack doctrine). The hint's emission is
    // proven instead by an exact-line assertion in `crates/delvec/tests/v07_*.rs`,
    // and its in-game appearance by the live tier. The mechanism it rides on — the
    // main-hand gate itself — is what this template proves.
    if let Some((qid, o)) = first_interact_item
        && let Objective::Interact {
            id,
            requires_item: Some(it),
            ..
        } = o
    {
        let (pin, sel) = pin_dummy("dw_t_vheld");
        let trigger = plan::interact_trigger(id.as_str());
        let party = plan::PARTY;
        let carried = "#carried_vheld";
        let mut b = packtest_header(&format!(
            "{}: `requires_item` is HELD — carried is not enough",
            artifact_title(c)
        ));
        b.push(format!("function {ns}:setup"));
        b.push(pin);
        b.push(format!(
            "scoreboard players set {party} {} 0",
            obj_score(id.as_str())
        ));
        b.extend(packtest_preamble(plan, qid, o, true, &sel));
        // --- phase A: carried, not held ---
        b.push(format!(
            "item replace entity {sel} weapon.mainhand with minecraft:air"
        ));
        b.push(format!("item replace entity {sel} inventory.0 with {it}"));
        b.push(format!("scoreboard players set {carried} dw.sys 0"));
        b.push(format!(
            "execute as {sel} if items entity @s container.* {it} run scoreboard players set {carried} dw.sys 1"
        ));
        b.push(format!("assert score {carried} dw.sys matches 1"));
        b.push(format!("scoreboard players set {sel} {trigger} 1"));
        b.push(format!("function {ns}:tick"));
        b.push(format!(
            "assert score {party} {} matches 0",
            obj_score(id.as_str())
        ));
        // --- phase B: the same item, now presented ---
        b.push(format!(
            "item replace entity {sel} inventory.0 with minecraft:air"
        ));
        b.push(format!(
            "item replace entity {sel} weapon.mainhand with {it}"
        ));
        b.push(format!("scoreboard players set {sel} {trigger} 1"));
        b.push(format!("function {ns}:tick"));
        b.push(format!(
            "assert score {party} {} matches 1",
            obj_score(id.as_str())
        ));
        write("verb_interact_held", b);
    }

    // flag gate: without the flag the objective must NOT complete; with it, it
    // does. The dummy is pinned and the withheld flags actively cleared (see
    // `pin_dummy` / `packtest_preamble`): a sibling template that satisfies the
    // same gated objective (`verb_interact`) sets the flag on `@a` — every
    // dummy in the batch — so this test must establish "flag absent" itself,
    // on its own dummy, rather than assume a fresh player.
    if let Some((qid, o)) = first_flag_gated {
        let id = o.id().as_str();
        let (pin, sel) = pin_dummy("dw_flagtest");
        let driver = |b: &mut Vec<String>| match o {
            Objective::Collect { .. } => b.push(format!(
                "execute as {sel} run function {ns}:c_reward_{}",
                plan::safe_local(id)
            )),
            Objective::Interact { .. } => {
                b.push(format!(
                    "scoreboard players set {sel} {} 1",
                    plan::interact_trigger(id)
                ));
                b.push(format!("function {ns}:tick"));
            }
            _ => {}
        };
        let mut b = packtest_header(&format!(
            "{}: requires_flags gates objective `{id}`",
            artifact_title(c)
        ));
        b.push(format!("function {ns}:setup"));
        b.push(pin.clone());
        let party = plan::PARTY;
        b.push(format!(
            "scoreboard players set {party} {} 0",
            obj_score(id)
        ));
        b.extend(packtest_preamble(plan, qid, o, false, &sel)); // flags withheld (cleared)
        // `with_flags: false` shuts EVERY gate the objective has, the numeric one
        // included — which is right for a preamble and wrong for this test. This
        // template's subject is `requires_flags`, so the flag must be the only
        // variable: with the numeric gate also shut, the withheld assert passes
        // because TWO gates are closed (it would pass with the flag logic
        // deleted), and the released phase — which reopens only the flags — can
        // never pass at all. An objective carrying both gates therefore emitted a
        // test that could not go green, and nothing had ever written both on one
        // objective until the gallery did.
        // The gate read to act ([`plan::ActTerms`]): a leaned condition's
        // terms are the gate's own.
        let act = plan::ActTerms::of(c, o.gate());
        b.extend(state_drive_lines(plan, &act.requires_state, true));
        driver(&mut b);
        b.push(format!("assert score {party} {} matches 0", obj_score(id)));
        for f in &act.requires_flags {
            b.push(format!(
                "scoreboard players set {party} {} 1",
                plan::flag_score(f)
            ));
        }
        driver(&mut b);
        b.push(format!("assert score {party} {} matches 1", obj_score(id)));
        write("verb_flag_gate", b);
    }

    // forbid gate (v0.6 negative gate): with a forbidden flag SET the objective
    // must NOT complete; with it cleared, it does. The mirror image of
    // `verb_flag_gate`, phases reversed (suppress first, then release) so both
    // truth-table rows of the negative gate are exercised on one dummy.
    if let Some((qid, o)) = first_forbid_gated {
        let id = o.id().as_str();
        let (pin, sel) = pin_dummy("dw_fbdtest");
        let driver = |b: &mut Vec<String>| match o {
            Objective::Collect { .. } => b.push(format!(
                "execute as {sel} run function {ns}:c_reward_{}",
                plan::safe_local(id)
            )),
            Objective::Interact { .. } => {
                b.push(format!(
                    "scoreboard players set {sel} {} 1",
                    plan::interact_trigger(id)
                ));
                b.push(format!("function {ns}:tick"));
            }
            _ => {}
        };
        let mut b = packtest_header(&format!(
            "{}: forbids_flags suppresses objective `{id}`",
            artifact_title(c)
        ));
        b.push(format!("function {ns}:setup"));
        b.push(pin.clone());
        let party = plan::PARTY;
        b.push(format!(
            "scoreboard players set {party} {} 0",
            obj_score(id)
        ));
        // Preamble satisfies quest/after/requires and CLEARS forbids; then set
        // the forbidden flags to prove suppression.
        b.extend(packtest_preamble(plan, qid, o, true, &sel));
        let act = plan::ActTerms::of(c, o.gate());
        for f in &act.forbids_flags {
            b.push(format!(
                "scoreboard players set {party} {} 1",
                plan::flag_score(f)
            ));
        }
        driver(&mut b);
        b.push(format!("assert score {party} {} matches 0", obj_score(id)));
        for f in &act.forbids_flags {
            b.push(format!(
                "scoreboard players set {party} {} 0",
                plan::flag_score(f)
            ));
        }
        driver(&mut b);
        b.push(format!("assert score {party} {} matches 1", obj_score(id)));
        write("verb_forbid_gate", b);
    }

    // gap 9: every NPC body actually summoned. The bot drives talk-to via a
    // `/trigger` chat command, so a failed summon (e.g. an invalid `base_entity`)
    // would still pass the ladder with no NPC in the world — a false green. This
    // asserts each NPC's body resolves to EXACTLY one entity. It summons
    // deterministically, independent of the async placement/tick loop: disarm the
    // tick placer (`#placed`) and clear any body/hitbox a prior boot or test left
    // at the same absolute coords, then run `setup_finish` once (it summons at the
    // chunks `setup` force-loads; no templates needed). v0.3-gated so v0.2
    // campaigns (hello-world has an NPC) keep byte-identical packtest output.
    if !plan.npcs.is_empty() {
        let mut b = packtest_header(&format!(
            "{}: every NPC summon resolves to exactly one entity",
            artifact_title(c)
        ));
        b.extend(settled_setup(ns));
        for npc in &plan.npcs {
            b.push(format!("kill @e[tag={}]", npc.tag));
        }
        b.push(format!("function {ns}:setup_finish"));
        // A `deferred` NPC (DSL v0.6) is deliberately absent after `setup_finish` —
        // it enters via `spawn-npc`. Fire its entrance here, so this test proves the
        // deferred path summons exactly the same one body + one hitbox.
        for npc in &plan.npcs {
            if npc_is_deferred(c, &npc.npc_id) {
                b.push(format!("function {ns}:{}", spawn_npc_fn(&npc.npc_id)));
            }
        }
        for npc in &plan.npcs {
            // The NPC body carries BOTH `dw_npc` and its unique id tag; the separate
            // interaction hitbox carries only the id tag — so `dw_npc` + id tag
            // selects exactly the body. A failed body summon leaves zero.
            b.push(format!(
                "execute store result score #npc_{} dw.sys if entity @e[tag=dw_npc,tag={}]",
                npc.safe, npc.tag
            ));
            b.push(format!("assert score #npc_{} dw.sys matches 1", npc.safe));
        }
        write("npc_summons", b);
    }

    // gap 13: a collect item taken BEFORE the objective activates must still
    // complete it at activation, with no further inventory churn. Reproduces the
    // stall: pick the item up while the quest is inactive (arming and stranding the
    // re-arming `inventory_changed` advancement), THEN activate and tick once with
    // no further pickup — the per-tick held check must complete the objective.
    if let Some((qid, o)) = first_collect
        && let Objective::Collect { id, .. } = o
    {
        let (pin, sel) = pin_dummy("dw_t_cpre");
        let mut b = packtest_header(&format!(
            "{}: collect completes for an item held before activation",
            artifact_title(c)
        ));
        b.push(format!("function {ns}:setup"));
        // Pin this test's own dummy (see `pin_dummy`) and drive/assert on it alone.
        b.push(pin);
        b.extend(clear_from_others("dw_t_cpre", &[o]));
        let party = plan::PARTY;
        b.push(format!(
            "scoreboard players set {party} {} 0",
            obj_score(id.as_str())
        ));
        // Take the item while the objective is INACTIVE (the pre-activation pickup).
        b.push(format!(
            "give {sel} {}",
            collect_stack(o).expect("a collect has a stack")
        ));
        // Activate WITHOUT re-giving: `packtest_preamble` would re-give the item,
        // masking the bug by producing a fresh `inventory_changed`. Only the GIVE
        // is unwanted, so take the guard half whole (`packtest_guards`) rather
        // than re-deriving it — this site used to hand-roll quest-active, `after`
        // and `requires_flags` and stopped there, silently omitting the v0.6
        // negative axis and the v0.10 numeric one, both of which this objective's
        // own tick line reads.
        b.extend(packtest_guards(plan, qid, o, true));
        // One tick's held check completes it — no inventory_changed event occurs.
        b.push(format!("function {ns}:tick"));
        b.push(format!(
            "assert score {party} {} matches 1",
            obj_score(id.as_str())
        ));
        write("collect_preheld", b);
    }

    // v0.8 container adoption: the
    // objective fills the barrel the PREFAB placed, pads it so it reads full, and
    // still completes when what the player carries is the NAMED stack.
    //
    // Three things a compile-time test cannot reach, all of them silent failures
    // on a live server: `item replace block … container.<n>` against the adopted
    // cell has to actually land (it fails without output on a non-container —
    // `DW0438` proves one is there, not that the fill took); the padding has to
    // occupy the slots after it rather than overwrite slot 0; and the custom-name
    // component must not change what the adjudication sees, because the
    // completion advancement and the per-tick held check both match on ITEM ID
    // and a component that quietly excluded the stack would leave the objective
    // uncompletable with the item sitting in the player's hand.
    if let Some((qid, o)) = first_collect_adopted
        && let Objective::Collect {
            id,
            count,
            fill_count,
            ..
        } = o
        && let Some(fill) = plan
            .collect_fills
            .iter()
            .find(|f| f.objective_id == id.as_str())
    {
        let (pin, sel) = pin_dummy("dw_t_cadp");
        let cell = fill.cell;
        let party = plan::PARTY;
        let stack = collect_stack(o).expect("a collect has a stack");
        let item = collect_predicate(o).expect("a collect has a predicate");
        let mut b = packtest_header(&format!(
            "{}: collect `{id}` fills the adopted container and completes on the named stack",
            artifact_title(c)
        ));
        b.push(format!("function {ns}:setup"));
        b.push(pin);
        b.extend(clear_from_others("dw_t_cadp", &[o]));
        b.push(format!(
            "scoreboard players set {party} {} 0",
            obj_score(id.as_str())
        ));
        // Open the activation gate by hand and WITHOUT the preamble's `give`: the
        // point of this template is which stack completes the objective, and the
        // plain item handed over first would complete it before the named one is
        // ever presented.
        b.extend(packtest_guards(plan, qid, o, true));
        // Empty the adopted container first — `setup` may have run for a sibling
        // template, and this objective's own activation is guarded once per world
        // by `#act_<obj>`, so the fill is not re-run on a second call. Clearing
        // makes the count assertion below a statement about THIS activation.
        for slot in crate::compiler::holders::collect_slots(
            delvewright_dsl::holders::HolderFamily::Container,
            fill,
        ) {
            b.push(format!(
                "item replace block {} {} {} {slot} with minecraft:air",
                cell[0], cell[1], cell[2]
            ));
        }
        b.push(format!(
            "function {ns}:activate_{}",
            safe_obj_fn(id.as_str())
        ));
        // The fill landed, in the right number of slots: `if items block` counts
        // matching items across the whole container, so the total is the stack
        // repeated once per filled slot. A dropped fill reads 0; padding that
        // overwrote slot 0 instead of following it reads one stack short.
        let total = count * (fill_count + 1);
        b.push(format!(
            "execute store result score #cadp dw.sys if items block {} {} {} container.* {item}",
            cell[0], cell[1], cell[2]
        ));
        b.push(format!("assert score #cadp dw.sys matches {total}"));
        // The same item and name WITHOUT the holder's mark completes nothing
        // (spec-0111 §4.2): the predicate matches the stamped stack only.
        if let Some(plain) = unmarked_stack(o) {
            b.push(format!(
                "item replace entity {sel} inventory.0 with {plain}"
            ));
            b.push(format!("function {ns}:tick"));
            b.push(format!(
                "assert score {party} {} matches 0",
                obj_score(id.as_str())
            ));
        }
        // The player takes the stack the container actually holds — components and
        // all, the same text the fill emitted — and the objective completes.
        b.push(format!(
            "item replace entity {sel} inventory.0 with {stack}"
        ));
        b.push(format!("function {ns}:tick"));
        b.push(format!(
            "assert score {party} {} matches 1",
            obj_score(id.as_str())
        ));
        write("collect_container", b);
    }

    // spec-0111 §4.2: two collects of one item, each from its own holder, open
    // at once — one holder's stack completes its own collect and not the other.
    if let Some(((qa, a), (qb, b_o))) = first_marked_pair(plan) {
        let (pin, sel) = pin_dummy("dw_t_cown");
        let party = plan::PARTY;
        let (ia, ib) = (a.id().as_str(), b_o.id().as_str());
        let mut b = packtest_header(&format!(
            "{}: collect `{ia}` is completed by its own holder's stack and `{ib}`, of the same item, is not",
            artifact_title(c)
        ));
        b.push(format!("function {ns}:setup"));
        b.push(pin);
        b.extend(clear_from_others("dw_t_cown", &[a, b_o]));
        for id in [ia, ib] {
            b.push(format!(
                "scoreboard players set {party} {} 0",
                obj_score(id)
            ));
        }
        b.extend(packtest_guards(plan, qa, a, true));
        b.extend(packtest_guards(plan, qb, b_o, true));
        b.push(format!("clear {sel}"));
        b.push(format!(
            "give {sel} {}",
            collect_stack(a).expect("a collect has a stack")
        ));
        b.push(format!("function {ns}:tick"));
        b.push(format!("assert score {party} {} matches 1", obj_score(ia)));
        b.push(format!("assert score {party} {} matches 0", obj_score(ib)));
        write("collect_own_stack", b);
    }

    // v0.81: a gathered collect places nothing, and possession completes it
    // however the item arrived. The first one, in declared order: open its
    // gate and tick, so its activation has run, and assert no chest stands at
    // its anchor; then the item arrives by `give` — no holder, no drop, the
    // way a fish off a line arrives — and one tick completes the objective.
    let first_gathered = c.quests.content.quests.iter().find_map(|q| {
        q.objectives
            .iter()
            .find(|o| o.collect_gathered())
            .map(|o| (q.id.as_str(), o))
    });
    if let Some((qid, o)) = first_gathered
        && let Objective::Collect { id, anchor, .. } = o
    {
        let (pin, sel) = pin_dummy("dw_t_cgat");
        let party = plan::PARTY;
        let mut b = packtest_header(&format!(
            "{}: gathered collect `{id}` places nothing and completes on possession",
            artifact_title(c)
        ));
        b.push(format!("function {ns}:setup"));
        b.push(pin);
        b.extend(clear_from_others("dw_t_cgat", &[o]));
        b.push(format!("clear {sel}"));
        b.push(format!(
            "scoreboard players set {party} {} 0",
            obj_score(id.as_str())
        ));
        b.extend(packtest_guards(plan, qid, o, true));
        b.push(format!("function {ns}:tick"));
        let cell = plan
            .quest_area(qid)
            .and_then(|a| plan.point(a, anchor.as_str()))
            .or_else(|| plan.point_any(anchor.as_str()));
        if let Some(p) = cell {
            b.push(format!(
                "assert not block {} {} {} minecraft:chest",
                p[0], p[1], p[2]
            ));
        }
        b.push(format!(
            "assert score {party} {} matches 0",
            obj_score(id.as_str())
        ));
        b.push(format!(
            "give {sel} {}",
            collect_stack(o).expect("a collect has a stack")
        ));
        b.push(format!("function {ns}:tick"));
        b.push(format!(
            "assert score {party} {} matches 1",
            obj_score(id.as_str())
        ));
        write("collect_gathered", b);
    }
}

/// **No other player holds what this template's collect counts** (`pin_dummy`
/// rule 4): `clear @a[tag=!<tag>] <predicate>` for each collect, the template's
/// own dummy excepted. The collect's per-tick held check runs `as @a`, so a
/// stack any other player on the server carries completes the objective in this
/// template's `tick`, and a sibling's dummy can outlive its test: in the
/// gallery's suite `collect_preheld`'s dummy, given four marked emeralds, logs
/// no departure, and `collect_container`, run after it in its own environment,
/// read its collect complete on the tick that asserts the unmarked stack
/// completes nothing.
pub(super) fn clear_from_others(tag: &str, collects: &[&Objective]) -> Vec<String> {
    collects
        .iter()
        .filter_map(|o| collect_predicate(o))
        .map(|item| format!("clear @a[tag=!{tag}] {item}"))
        .collect()
}

/// The collect's stack with its item and name but not its holder's mark —
/// `None` for a collect that carries no mark.
fn unmarked_stack(o: &Objective) -> Option<String> {
    crate::compiler::holders::placement_mark(o)?;
    let Objective::Collect {
        item,
        count,
        item_name,
        ..
    } = o
    else {
        return None;
    };
    let mut s = delvewright_dsl::Stack::of(item);
    s.name = item_name.clone();
    Some(format!(
        "{item}{} {count}",
        super::super::stack::command_suffix(&s, vec![])
    ))
}

/// An objective with the id of the quest that declares it.
type Declared<'a> = (&'a str, &'a Objective);

/// The first two `collect`s, in declared order, that take one item from two
/// holders and can be open at once (`Flow::can_be_open_together`): the pair
/// `collect_own_stack` proves apart.
fn first_marked_pair<'a>(plan: &Plan<'a>) -> Option<(Declared<'a>, Declared<'a>)> {
    let marked: Vec<Declared<'a>> = plan
        .campaign
        .quests
        .content
        .quests
        .iter()
        .flat_map(|q| q.objectives.iter().map(move |o| (q.id.as_str(), o)))
        .filter(|(_, o)| crate::compiler::holders::placement_mark(o).is_some())
        .collect();
    if marked.len() < 2 {
        return None;
    }
    let item = |o: &Objective| match o {
        Objective::Collect { item, .. } => item.clone(),
        _ => String::new(),
    };
    let flow = crate::compiler::flow::Flow::new(plan.campaign);
    marked.iter().enumerate().find_map(|(i, a)| {
        marked[i + 1..]
            .iter()
            .find(|b| {
                item(a.1) == item(b.1)
                    && flow.can_be_open_together(a.1.id().as_str(), b.1.id().as_str())
            })
            .map(|b| (*a, *b))
    })
}

/// **The `when` template** (spec-0145 §5.2): the first `when` objective whose
/// condition is derived, its guards held open. With the condition's terms
/// broken — every `story` term driven to a value that breaks it, the dummy
/// far from every place, its items taken — a tick leaves the objective
/// pending; with them brought about — the terms driven to hold, the dummy put
/// on the cell the build waits on it from, its items given, the hand one in
/// the hand — a tick completes it. The condition tick the tick opens with is
/// what judges it: the template drives the world and the story, never the
/// condition's score. One per such objective, by id, in declaration order.
fn when_templates<'c>(plan: &Plan<'c>) -> Vec<(&'c str, Vec<String>)> {
    let c = plan.campaign;
    let table = delvewright_dsl::Conditions::of(c);
    let mut out = Vec::new();
    for q in &c.quests.content.quests {
        for o in &q.objectives {
            let Some(r) = o.when_condition().and_then(|id| table.get(id)) else {
                continue;
            };
            if r.standing() == delvewright_dsl::Standing::Opaque {
                continue;
            }
            if let Some(b) = when_template(plan, q.id.as_str(), o, r) {
                out.push((o.id().as_str(), b));
            }
        }
    }
    out
}

/// [`when_templates`]' template for objective `o` of quest `qid`, waiting on
/// `cond`; `None` where its places share no stand the build resolves.
fn when_template(
    plan: &Plan,
    qid: &str,
    o: &Objective,
    cond: &delvewright_dsl::ConditionRead,
) -> Option<Vec<String>> {
    let ns = &plan.namespace;
    let c = plan.campaign;
    let id = o.id().as_str();
    let terms = cond.story_terms()?;
    let (place, pos) = plan
        .critical_path
        .iter()
        .find_map(|s| match s {
            plan::Step::When {
                of: plan::WhenOf::Objective(o),
                place,
                pos,
                ..
            } if o == id => Some((*place, *pos)),
            _ => None,
        })
        .unwrap_or((None, None));
    let stand = plan
        .act_stances
        .as_ref()
        .and_then(|m| m.get(id))
        .copied()
        .or(pos);
    if !cond.places().is_empty() && (stand.is_none() || place.is_none()) {
        return None;
    }
    let (pin, sel) = pin_dummy(&format!("dw_t_vwh_{}", plan::safe_local(id)));
    let party = plan::PARTY;
    let mut b = packtest_header(&format!(
        "{}: `when` objective `{id}` completes when `{}` holds, and not before",
        artifact_title(c),
        cond.id
    ));
    b.push(format!("function {ns}:setup"));
    b.push(pin);
    b.extend(objective_state_clear(plan, o));
    b.extend(packtest_guards(plan, qid, o, true));
    b.extend(condition_drive(
        plan,
        EVERY_MEMBER,
        cond,
        &terms,
        stand,
        place,
        false,
    ));
    b.push(format!("function {ns}:tick"));
    b.push(format!("assert score {party} {} matches 0", obj_score(id)));
    b.extend(condition_drive(
        plan, &sel, cond, &terms, stand, place, true,
    ));
    b.push(format!("function {ns}:tick"));
    b.push(format!("assert score {party} {} matches 1", obj_score(id)));
    Some(b)
}

/// **The one way a generated PackTest brings a derived condition about, or
/// breaks it** (spec-0145 §5.2, §5.3), for the dummy `sel`: every `story`
/// term of `terms` driven to a value that holds (`satisfy`) or breaks it; the
/// items its `holding` atoms read given, the main-hand one put in the hand —
/// or taken; each block its entry atoms read set to the value the condition
/// needs — or to another (spec-0148 §7), written in place with no update, as
/// the input the table reads would leave it; the dummy put on `stand` — or
/// held east of `place`. The world
/// and the story are driven, never the condition's score: the condition tick
/// judges it, with no member held in a cutscene (which holds every value
/// still). Shared by the `when` objective's template, the `when` trigger's and
/// the condition's.
pub(super) fn condition_drive(
    plan: &Plan,
    sel: &str,
    cond: &delvewright_dsl::ConditionRead,
    terms: &delvewright_dsl::Terms,
    stand: Option<[i32; 3]>,
    place: Option<([i32; 3], [i32; 3])>,
    satisfy: bool,
) -> Vec<String> {
    let party = plan::PARTY;
    // The condition tick holds every value still while a member is held in a
    // cutscene (spec-0145 §3), and a sibling template's dummy, or a scene this
    // template's own tick began, can leave it so: nothing holds it while the
    // tick is asked to judge.
    let mut p = super::super::condition::let_go(plan);
    for f in &terms.requires_flags {
        p.push(format!(
            "scoreboard players set {party} {} {}",
            plan::flag_score(f.as_str()),
            u8::from(satisfy)
        ));
    }
    for f in &terms.forbids_flags {
        p.push(format!(
            "scoreboard players set {party} {} {}",
            plan::flag_score(f.as_str()),
            u8::from(!satisfy)
        ));
    }
    for cmp in &terms.requires_state {
        p.push(format!(
            "scoreboard players set {} {} {}",
            dummy_state_holder(plan, sel, &cmp.state),
            plan::state_score(cmp.state.as_str()),
            super::super::state::state_drive_value(cmp, satisfy)
        ));
    }
    for e in cond.entries() {
        let Some(at) = crate::compiler::pressable::point_of(plan, &e.anchor) else {
            continue;
        };
        let value = if satisfy {
            Some(e.value.clone())
        } else {
            delvewright_dsl::blocks::BlockRegistry::v1_21_11()
                .values(&e.block, &e.property)
                .iter()
                .find(|v| **v != e.value)
                .cloned()
        };
        if let Some(v) = value {
            p.push(crate::compiler::entry::state_line(
                at,
                &e.block,
                &e.property,
                &v,
            ));
        }
    }
    if satisfy {
        for item in cond.items() {
            p.push(format!("give {sel} {item}"));
        }
        if let Some(hand) = cond.hand_items().first() {
            p.push(format!(
                "item replace entity {sel} weapon.mainhand with {hand}"
            ));
        }
        if let Some(at) = stand {
            p.push(format!("tp {sel} {}.5 {} {}.5", at[0], at[1], at[2]));
        }
    } else {
        for item in cond.items() {
            p.push(format!("clear {sel} {item}"));
        }
        if let (Some(at), Some((_, hi))) = (stand, place) {
            p.push(format!(
                "tp {sel} {} {} {}",
                hi[0] + WHEN_AWAY,
                at[1],
                at[2]
            ));
        }
    }
    p
}

/// **The box a condition's places share** (spec-0145 §5.2), as a template
/// drives it: `Some(None)` for a condition with no `place` atom,
/// `Some(Some(box))` for the intersection of every place it names, `None`
/// where a place does not resolve or the places share no cell.
pub(super) fn condition_place(
    plan: &Plan,
    cond: &delvewright_dsl::ConditionRead,
) -> Option<Option<([i32; 3], [i32; 3])>> {
    let mut place: Option<([i32; 3], [i32; 3])> = None;
    for p in cond.places() {
        let (lo, hi) = crate::compiler::authored::names::place_box(
            plan.campaign,
            &plan.areas,
            &plan.anchors,
            p,
        )
        .ok()?;
        place = Some(match place {
            None => (lo, hi),
            Some((a, b)) => (
                std::array::from_fn(|i| a[i].max(lo[i])),
                std::array::from_fn(|i| b[i].min(hi[i])),
            ),
        });
    }
    if place.is_some_and(|(lo, hi)| (0..3).any(|i| lo[i] > hi[i])) {
        return None;
    }
    Some(place)
}

/// Where a template stands its dummy in `place` when no step of the path
/// names a cell: the middle of its floor course.
pub(super) fn place_stand((lo, hi): ([i32; 3], [i32; 3])) -> [i32; 3] {
    [
        (lo[0] + hi[0]).div_euclid(2),
        lo[1],
        (lo[2] + hi[2]).div_euclid(2),
    ]
}

/// **The value a condition keeps** (spec-0145 §3, acceptance 6): one
/// template per condition the engine derives — story-only or derived — that
/// breaks the condition through [`condition_drive`], runs the tick and asserts
/// the condition's score 0, then brings it about the same way, runs the tick
/// and asserts it 1. The tick opens with the condition tick, so what the
/// template proves is the shipped test and its two lines, driven through the
/// world and the story and never through the score itself. The stand is the
/// one a `when` step that waits on the condition names, else the middle of
/// its places' floor; a condition whose places share no box the build
/// resolves is not templated. An opaque condition has nothing the engine
/// derives to drive, and is not templated either.
pub(super) fn emit_condition_packtests(plan: &Plan, out: &mut BuildOutput) {
    let ns = &plan.namespace;
    let c = plan.campaign;
    let title = artifact_title(c);
    let table = delvewright_dsl::Conditions::of(c);
    for cond in table.iter() {
        if cond.standing() == delvewright_dsl::Standing::Opaque {
            continue;
        }
        let Some(terms) = cond.story_terms() else {
            continue;
        };
        let Some(place) = condition_place(plan, cond) else {
            continue;
        };
        // A stand a `when` step waiting on this condition names, where one does.
        let waits_here = |id: &str| -> bool {
            c.quests
                .content
                .quests
                .iter()
                .flat_map(|q| &q.objectives)
                .any(|o| o.id().as_str() == id && o.when_condition() == Some(&cond.id))
                || c.quests
                    .content
                    .triggers
                    .iter()
                    .any(|t| t.id.as_str() == id && t.on.when_condition() == Some(&cond.id))
        };
        let stand = plan
            .act_stances
            .as_ref()
            .and_then(|m| {
                m.iter()
                    .find(|(id, _)| waits_here(id.as_str()))
                    .map(|(_, at)| *at)
            })
            .or_else(|| place.map(place_stand));
        let local = plan::safe_local(cond.id.as_str());
        let (pin, sel) = pin_dummy(&format!("dw_t_cnd_{local}"));
        let holder = if cond.subject == delvewright_dsl::StateScope::Player {
            sel.clone()
        } else {
            plan::PARTY.to_string()
        };
        let score = plan::condition_score(cond.id.as_str());
        let mut b = packtest_header(&format!(
            "{title}: condition `{}` reads 0 while it does not hold, and 1 a tick after it does",
            cond.id
        ));
        b.push(format!("function {ns}:setup"));
        b.push(pin);
        b.extend(condition_drive(
            plan, &sel, cond, &terms, stand, place, false,
        ));
        b.push(format!("function {ns}:tick"));
        b.push(format!("assert score {holder} {score} matches 0"));
        b.extend(condition_drive(
            plan, &sel, cond, &terms, stand, place, true,
        ));
        b.push(format!("function {ns}:tick"));
        b.push(format!("assert score {holder} {score} matches 1"));
        out.insert(
            format!("packtest-datapack/data/{ns}/test/condition_{local}.mcfunction"),
            lines(&b).into_bytes(),
        );
    }
}

/// **Who a template breaks a condition for before it asserts that what waits
/// on it has not happened**: every member. A `when` objective completes, and
/// a `when` trigger fires, on the first member whose condition holds, and the
/// suite's other templates leave their own dummies where they stood — in a
/// place, with an item in hand — so a break that moved and emptied only this
/// template's dummy left the outcome to a sibling's leftovers (the gallery's
/// `verb_when_raise_the_seal` passed on one run and failed on the next, the
/// objective completed by another dummy holding paper in the hall). Each
/// template is one function, so every sibling re-pins its own dummy before it
/// reads it again; this is the one place a template writes every player.
pub(super) const EVERY_MEMBER: &str = "@a";

/// How far past the east face of the box a `when` waits in its template's
/// dummy is held while the condition is broken: outside the box the
/// condition's places share, so the condition does not hold for it.
const WHEN_AWAY: i32 = 16;
