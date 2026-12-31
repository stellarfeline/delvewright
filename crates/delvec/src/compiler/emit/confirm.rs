//! Confirmations (spec-0156): an act that names one asks everybody present
//! before it takes hold.
//!
//! One question is open at a time, on `dw.sys`: [`CF_OPEN`] holds the number of
//! the act that asked ([`acts`]' order, from one), [`CF_N`] the serial of the
//! asking. Everything a player holds about a question is that serial on a score
//! of their own — asked, said yes, began it — so nothing is wiped when a
//! question closes, and what a player who left still carries belongs to a
//! question that is over.

use super::*;

use delvewright_dsl::{ActRef, Confirm};

/// The answer channel: a `/trigger` a click on an answer runs. Act `i` is
/// answered `2i` for yes and `2i + 1` for no.
pub(super) const CF_TRIGGER: &str = "dw.cf";
/// The serial of the last question this player said yes to.
pub(super) const CF_YES: &str = "dw.cf_y";
/// The serial of the last question this player was asked.
pub(super) const CF_ASKED: &str = "dw.cf_q";
/// The serial of the last question this player began.
pub(super) const CF_BY: &str = "dw.cf_by";
/// What the clock read when a player was last told, or last made the act again.
const CF_AT: &str = "dw.cf_at";
/// How long an act has to rest before making it again shows its question
/// again, in ticks: an item held in use makes its act on every tick.
const AGAIN_AFTER: u32 = 40;
/// How often this player has left the delve since they were last put right
/// ([`BACK_FN`]): their chat is empty when they come back, and what the engine
/// kept on them stands as it was when they left.
pub(super) const CF_LEFT: &str = "dw.cf_left";
/// The function a player who came back runs on their first tick.
const BACK_FN: &str = "cf_back";
/// The number of the act whose question is open, 0 for none.
pub(crate) const CF_OPEN: &str = "#cf_open";
/// The serial of the last question asked.
pub(super) const CF_N: &str = "#cf_n";
/// The ticks the open question has left.
pub(super) const CF_T: &str = "#cf_t";
/// Who may carry the act out: 0 when the player who began it is not present, 1
/// when they are on a death screen or only watching, 2 when they are in play or
/// the act names nobody.
const CF_ACTOR: &str = "#cf_by";
/// Whether the act of the open question may still happen.
const CF_OK: &str = "#cf_ok";
/// The tag of a player whose answer the open question waits for.
pub(super) const CF_WAIT: &str = "dw_cf_wait";
/// The tag of a member a polled act's place or condition holds for, this tick.
const CF_NOW: &str = "dw_cf_now";
/// The tag of a member a polled act does not ask again until its place or
/// condition has stopped holding for them, suffixed with the act's number.
const CF_LATCH: &str = "dw_cf_l";
/// The sound a player hears when they are asked.
pub(super) const CUE_ASKED: &str = "minecraft:block.note_block.chime";
/// How often the line above the hotbar is written again, in ticks: vanilla
/// draws it for 60 and fades it over the last 20.
const LINE_EVERY: u32 = 20;

/// One act that asks, with everything the question reads of it.
pub(super) struct Act<'a> {
    /// Its number, from one.
    pub n: usize,
    /// The act.
    pub act: ActRef,
    /// The question it asks.
    pub confirm: &'a Confirm,
    /// Whether the act names the player who began it. An approach, a step and
    /// a `when` that are the party's name nobody.
    pub named: bool,
    /// Whether it was begun from a screen, which the question then takes the
    /// place of.
    pub screen: Option<&'a str>,
    /// The act's own condition, space-prefixed, read as whoever began it.
    still: String,
    /// What lets a polled act ask again. Empty for an act that is one press.
    unlatch: Vec<String>,
    /// What keeps everybody its place or condition holds for from asking the
    /// question again after a no: laid while it is open. Empty for a party's
    /// act, whose latch is one.
    relatch: Vec<String>,
    /// The tag that latch is, where it is one a player carries.
    tag: Option<String>,
    /// What the act is. Empty for an option and an offer, whose handlers write
    /// `cf_do_<n>` themselves.
    run: Vec<String>,
}

/// The number the act `act` asks under, when it names a confirmation.
pub(super) fn number(plan: &Plan, act: &ActRef) -> Option<usize> {
    delvewright_dsl::confirmed_acts(plan.campaign)
        .iter()
        .position(|a| a.act == *act)
        .map(|i| i + 1)
}

/// The number trigger `t` asks under.
pub(super) fn trigger_number(plan: &Plan, t: &delvewright_dsl::EnvTrigger) -> Option<usize> {
    t.confirm.as_ref()?;
    number(
        plan,
        &ActRef::Trigger {
            id: t.id.as_str().to_string(),
        },
    )
}

/// The number objective `o` of `quest` asks under.
pub(super) fn objective_number(plan: &Plan, quest: &str, o: &Objective) -> Option<usize> {
    o.confirm()?;
    number(
        plan,
        &ActRef::Objective {
            quest: quest.to_string(),
            id: o.id().as_str().to_string(),
        },
    )
}

/// The number of option `opt` of `npc`.
pub(super) fn option_number(
    plan: &Plan,
    npc: &plan::NpcPlan,
    opt: &plan::OptionPlan,
) -> Option<usize> {
    let option = npc
        .options
        .iter()
        .filter(|o| o.node_id == opt.node_id)
        .position(|o| o.n == opt.n)?;
    number(
        plan,
        &ActRef::Option {
            npc: npc.npc_id.clone(),
            node: opt.node_id.clone(),
            option,
        },
    )
}

/// The function that asks on behalf of act `n`.
pub(super) fn ask_fn(n: usize) -> String {
    format!("cf_ask_{n}")
}

/// The function that is act `n` itself.
pub(super) fn do_fn(n: usize) -> String {
    format!("cf_do_{n}")
}

/// What a dispatch of trigger `t` calls: its bundle, or the question asked
/// before it.
pub(super) fn trigger_call(plan: &Plan, t: &delvewright_dsl::EnvTrigger) -> String {
    let ns = &plan.namespace;
    match trigger_number(plan, t) {
        Some(n) => format!("function {ns}:{}", ask_fn(n)),
        None => format!("function {ns}:trig_{}", plan::safe_local(t.id.as_str())),
    }
}

/// What the tick calls when objective `o` is performed: its completion, or the
/// question asked before it.
pub(super) fn objective_call(plan: &Plan, quest: &str, o: &Objective) -> String {
    let ns = &plan.namespace;
    match objective_number(plan, quest, o) {
        Some(n) => format!("function {ns}:{}", ask_fn(n)),
        None => format!("function {ns}:complete_{}", safe_obj_fn(o.id().as_str())),
    }
}

/// The guard a polled dispatch of a confirmed trigger carries besides its own:
/// it is not offered while a question is open, so its latch stays down and it
/// asks when the question closes. Space-terminated; empty without a confirm.
pub(super) fn free_guard(plan: &Plan, t: &delvewright_dsl::EnvTrigger) -> String {
    match trigger_number(plan, t) {
        Some(_) => format!("unless score {CF_OPEN} dw.sys matches 1.. "),
        None => String::new(),
    }
}

/// The holder of an approach's latch, up from the moment it asks until nobody
/// is in range.
pub(super) fn approach_latch(n: usize) -> String {
    format!("#cf_l{n} dw.sys")
}

/// Whether the player who fired trigger `t` is known: `press_<id>` runs as
/// them, and the record on a click box names them.
fn trigger_names(t: &delvewright_dsl::EnvTrigger, plan: &Plan) -> bool {
    use delvewright_dsl::TriggerOn;
    match &t.on {
        TriggerOn::Approach { .. } => false,
        TriggerOn::Step => t.addresses_presser(),
        TriggerOn::When { condition } => {
            !plan::condition_is_party(plan.campaign, condition.as_str())
        }
        _ => true,
    }
}

/// Every act that asks, in [`delvewright_dsl::confirmed_acts`]' order.
pub(super) fn acts<'a>(plan: &'a Plan) -> Vec<Act<'a>> {
    let c = plan.campaign;
    let ns = &plan.namespace;
    let q = &c.quests.content;
    let mut out = Vec::new();
    for (i, a) in delvewright_dsl::confirmed_acts(c).into_iter().enumerate() {
        let n = i + 1;
        let Some(confirm) = q.confirm(a.confirm.as_str()) else {
            continue;
        };
        let mut named = true;
        let mut screen = None;
        let mut unlatch = Vec::new();
        let mut relatch = Vec::new();
        let mut tag = None;
        let mut run = Vec::new();
        let still = match &a.act {
            ActRef::Option { npc, node, option } => {
                let found = plan
                    .npcs
                    .iter()
                    .find(|p| p.npc_id == *npc)
                    .and_then(|p| p.options.iter().filter(|o| o.node_id == *node).nth(*option));
                let Some(opt) = found else { continue };
                screen = Some(opt.label.as_str());
                option_display_conditions(plan, c, opt)
            }
            ActRef::Offer { shop, offer } => {
                let found = q
                    .shops
                    .iter()
                    .find(|s| s.id.as_str() == shop)
                    .and_then(|s| s.offers.get(*offer));
                let Some(off) = found else { continue };
                screen = Some(off.label.as_str());
                gate_cond(plan, off.gate())
            }
            ActRef::Trigger { id } => {
                let Some(t) = q.triggers.iter().find(|t| t.id.as_str() == id) else {
                    continue;
                };
                let safe = plan::safe_local(id);
                named = trigger_names(t, plan);
                if trigger_captures(t) {
                    run.push(format!(
                        "data modify storage {STRIKER_STORAGE} {STRIKER_PATH} set from entity @s \
                         UUID"
                    ));
                }
                run.push(format!("function {ns}:trig_{safe}"));
                let (once, forbid, flags) = trigger_poll_guards(plan, t);
                let gate = format!("{once}{forbid}{flags}");
                let (holds, latch) = trigger_level(plan, t, n);
                unlatch = latch;
                (relatch, tag) = trigger_relatch(plan, t);
                let gate = gate.trim_end();
                if gate.is_empty() {
                    holds
                } else {
                    format!(" {gate}{holds}")
                }
            }
            ActRef::Objective { quest, id } => {
                let Some((_, o)) = objective_quest(c, id) else {
                    continue;
                };
                run.push(format!("function {ns}:complete_{}", safe_obj_fn(id)));
                let pending = pending_guard(plan, o, &quest_active_score(quest));
                match o {
                    // The item was in the hand when the act was made; what the
                    // last yes needs is that it has not been given away.
                    Objective::Interact { requires_item, .. } => match requires_item {
                        Some(it) => format!("{pending} if items entity @s container.* {it}"),
                        None => pending,
                    },
                    _ => {
                        if let Objective::When { condition, .. } = o {
                            named = !plan::condition_is_party(c, condition.as_str());
                        }
                        unlatch.push(format!("tag @a remove {CF_LATCH}{n}"));
                        tag = Some(format!("{CF_LATCH}{n}"));
                        format!("{pending}{}", objective_level(plan, quest, o))
                    }
                }
            }
        };
        out.push(Act {
            n,
            act: a.act,
            confirm,
            named,
            screen,
            still,
            unlatch,
            relatch,
            tag,
            run,
        });
    }
    out
}

/// What a polled trigger's place or condition reads now, space-prefixed, and
/// the lines that take its latch down. Both empty for a press, which is over
/// when it is made.
fn trigger_level(plan: &Plan, t: &delvewright_dsl::EnvTrigger, n: usize) -> (String, Vec<String>) {
    use delvewright_dsl::TriggerOn;
    let id = plan::safe_local(t.id.as_str());
    let at = t.at_anchor().and_then(|at| anchor_point_any(plan, at));
    match (&t.on, at) {
        (TriggerOn::Approach { range }, Some(p)) => (
            format!(
                " positioned {} {} {} if entity @a[distance=..{range}{}]",
                p[0],
                p[1],
                p[2],
                observer_guard(plan)
            ),
            vec![format!("scoreboard players set {} 0", approach_latch(n))],
        ),
        (TriggerOn::Step, Some(p)) => {
            let sel = step_cell_terms(p);
            if t.addresses_presser() {
                (
                    format!(" if entity @s[{sel}]"),
                    vec![format!("tag @a remove {STEP_TAG}{id}")],
                )
            } else {
                (
                    format!(" if entity @a[{sel}]"),
                    vec![format!("scoreboard players set #stp_{id} dw.sys 0")],
                )
            }
        }
        (TriggerOn::When { condition }, _) => (
            condition_cond(plan, &[condition.as_str().to_string()]),
            vec![
                if plan::condition_is_party(plan.campaign, condition.as_str()) {
                    format!("scoreboard players set #wh_{id} dw.sys 0")
                } else {
                    format!("tag @a remove {}{id}", plan::WHEN_TAG)
                },
            ],
        ),
        _ => (String::new(), Vec::new()),
    }
}

/// The lines that latch every player a confirmed trigger of a member's own
/// holds for, and the tag they lay. Empty for one that is the party's.
fn trigger_relatch(plan: &Plan, t: &delvewright_dsl::EnvTrigger) -> (Vec<String>, Option<String>) {
    use delvewright_dsl::TriggerOn;
    let id = plan::safe_local(t.id.as_str());
    match &t.on {
        TriggerOn::Step if t.addresses_presser() => {
            let Some(p) = t.at_anchor().and_then(|at| anchor_point_any(plan, at)) else {
                return (Vec::new(), None);
            };
            let tag = format!("{STEP_TAG}{id}");
            (
                vec![format!("tag @a[{}] add {tag}", step_cell_terms(p))],
                Some(tag),
            )
        }
        TriggerOn::When { condition }
            if !plan::condition_is_party(plan.campaign, condition.as_str()) =>
        {
            let tag = format!("{}{id}", plan::WHEN_TAG);
            let holds = condition_cond(plan, &[condition.as_str().to_string()]);
            (
                vec![format!("execute as @a{holds} run tag @s add {tag}")],
                Some(tag),
            )
        }
        _ => (Vec::new(), None),
    }
}

/// What a `reach-anchor`'s volume or a `when`'s condition reads now,
/// space-prefixed, as a member: the terms the tick completes it on.
pub(super) fn objective_level(plan: &Plan, quest: &str, o: &Objective) -> String {
    match o {
        Objective::ReachAnchor { anchor, radius, .. } => {
            if o.course().is_some() {
                return String::new();
            }
            let area = plan.quest_area(quest).unwrap_or("").to_string();
            let pos = match plan.anchors.get(&(area, anchor.as_str().to_string())) {
                Some(ResolvedAnchor::Point { pos, .. }) => *pos,
                Some(ResolvedAnchor::Gate { from, .. }) => *from,
                None => return String::new(),
            };
            format!(
                " if entity @s[{}]",
                crate::compiler::reach::reach_completion(pos, *radius).selector_args()
            )
        }
        Objective::When { condition, .. } => {
            condition_cond(plan, &[condition.as_str().to_string()])
        }
        _ => String::new(),
    }
}

/// The tick lines of an objective that is completed by a place or a condition
/// and asks first: `conds` is the whole clause its completion is polled under.
/// A member it holds for asks once; while the question is open every member it
/// holds for is latched, and one it stops holding for is let go.
pub(super) fn objective_poll(plan: &Plan, n: usize, conds: &str) -> Vec<String> {
    let ns = &plan.namespace;
    vec![
        format!("tag @a remove {CF_NOW}"),
        format!("execute as @a{conds} run tag @s add {CF_NOW}"),
        format!("tag @a[tag=!{CF_NOW}] remove {CF_LATCH}{n}"),
        format!(
            "execute if score {CF_OPEN} dw.sys matches {n} run tag @a[tag={CF_NOW}] add \
             {CF_LATCH}{n}"
        ),
        format!(
            "execute unless score {CF_OPEN} dw.sys matches 1.. as \
             @a[tag={CF_NOW},tag=!{CF_LATCH}{n},limit=1] run function {ns}:{}",
            ask_fn(n)
        ),
    ]
}

/// The players a question is asked of (every player who has taken a class,
/// where the campaign has classes), narrowed by `terms`.
fn asked(plan: &Plan, terms: &str) -> String {
    match grant::owed_players(plan).strip_suffix(']') {
        Some(open) => format!("{open},{terms}]"),
        None => format!("@a[{terms}]"),
    }
}

/// The holder of the pause a polled act keeps after a no: its place or
/// condition still holds, so nothing else would let it ask again.
fn rest(n: usize) -> String {
    format!("#cf_r{n} dw.sys")
}

/// `setup` lines. Empty for a campaign that declares no confirmation.
pub(super) fn confirm_setup(plan: &Plan) -> Vec<String> {
    let acts = acts(plan);
    if acts.is_empty() {
        return Vec::new();
    }
    let mut out = vec![
        format!("scoreboard objectives add {CF_TRIGGER} trigger"),
        format!("scoreboard objectives add {CF_YES} dummy"),
        format!("scoreboard objectives add {CF_ASKED} dummy"),
        format!("scoreboard objectives add {CF_BY} dummy"),
        format!("scoreboard objectives add {CF_AT} dummy"),
        format!("scoreboard objectives add {CF_LEFT} minecraft.custom:minecraft.leave_game"),
        format!("scoreboard players set {CF_OPEN} dw.sys 0"),
        // Never taken back: what a player holds of an earlier question is its
        // serial, and a serial given twice would be an answer nobody gave.
        format!("scoreboard players add {CF_N} dw.sys 0"),
        format!("scoreboard players set {CF_T} dw.sys 0"),
    ];
    for a in &acts {
        if a.unlatch.is_empty() {
            continue;
        }
        out.push(format!("scoreboard players set {} 0", rest(a.n)));
        if is_approach(plan, a) {
            out.push(format!("scoreboard players set {} 0", approach_latch(a.n)));
        }
    }
    out
}

/// Whether act `a` is an approach, whose latch the engine keeps here.
fn is_approach(plan: &Plan, a: &Act) -> bool {
    let ActRef::Trigger { id } = &a.act else {
        return false;
    };
    plan.campaign
        .quests
        .content
        .triggers
        .iter()
        .any(|t| t.id.as_str() == id && matches!(t.on, delvewright_dsl::TriggerOn::Approach { .. }))
}

/// The per-tick `enable` of the answer channel, beside every other, and the
/// scores the question compares. Everybody
/// who has taken a class may answer; a waiting player's channel is shut again
/// by the respawn wait later in the tick.
pub(super) fn confirm_enable(plan: &Plan) -> Vec<String> {
    if acts(plan).is_empty() {
        return Vec::new();
    }
    let party = grant::owed_players(plan);
    vec![
        // A score nobody has written is not zero: every comparison against it
        // is false. Written here, a player who joins has all three from their
        // first tick.
        format!("scoreboard players add {party} {CF_YES} 0"),
        format!("scoreboard players add {party} {CF_ASKED} 0"),
        format!("scoreboard players add {party} {CF_BY} 0"),
        format!("scoreboard players enable {party} {CF_TRIGGER}"),
    ]
}

/// The question's tick, after the respawn edge and the respawn wait: the
/// answers, then the open question. A cutscene holds the question whole.
pub(super) fn confirm_tick(plan: &Plan) -> Vec<String> {
    let acts = acts(plan);
    if acts.is_empty() {
        return Vec::new();
    }
    let ns = &plan.namespace;
    let mut out = vec![
        format!("execute as @a[scores={{{CF_LEFT}=1..}}] run function {ns}:{BACK_FN}"),
        format!("execute as @a[scores={{{CF_TRIGGER}=1..}}] run function {ns}:cf_answer"),
    ];
    for a in acts.iter().filter(|a| !a.unlatch.is_empty()) {
        out.push(format!(
            "execute if score {0} matches 1.. unless score {CF_OPEN} dw.sys matches 1.. if entity \
             {2} run function {ns}:cf_rest_{1}",
            rest(a.n),
            a.n,
            grant::owed_players(plan)
        ));
    }
    let held = if campaign_has_cutscene(plan.campaign) {
        format!("unless score {CS_LIVE} dw.sys matches 1.. ")
    } else {
        String::new()
    };
    out.push(format!(
        "execute if score {CF_OPEN} dw.sys matches 1.. {held}run function {ns}:cf_tick"
    ));
    out
}

/// The dialogs of the acts begun from a screen: the act's own words over the
/// question, with its two answers.
pub(super) fn confirm_dialogs(plan: &Plan) -> Vec<(String, Value)> {
    acts(plan)
        .iter()
        .filter_map(|a| {
            let title = a.screen?;
            let button = |text: &str, v: usize| {
                dialog_button(tr(text), None, &format!("/trigger {CF_TRIGGER} set {v}"))
            };
            Some((
                format!("confirm_{}", a.n),
                json!({
                    "type": "minecraft:confirmation",
                    "title": tr(title),
                    "body": [{ "type": "minecraft:plain_message", "contents": tr(&a.confirm.question) }],
                    "can_close_with_escape": true,
                    "after_action": "close",
                    "yes": button(&a.confirm.yes, yes_value(a.n)),
                    "no": button(&a.confirm.no, no_value(a.n)),
                }),
            ))
        })
        .collect()
}

/// The value of [`CF_TRIGGER`] that says yes to act `n`.
pub(super) fn yes_value(n: usize) -> usize {
    2 * n
}

/// The value of [`CF_TRIGGER`] that says no to act `n`.
pub(super) fn no_value(n: usize) -> usize {
    2 * n + 1
}

/// **The questions of one exported path** (`critical-path.json` format 26):
/// every act that asks, with its two answers, the steps that make it, and
/// whether this path's story carries it out. `steps` is the path as it is
/// exported, `fired` the pointers its replay fires. `None` for a campaign that
/// declares no confirmation.
pub(super) fn path_confirms(
    plan: &Plan,
    steps: &[Value],
    fired: &BTreeSet<String>,
) -> Option<Value> {
    let acts = acts(plan);
    if acts.is_empty() {
        return None;
    }
    let names = |s: &Value, key: &str, id: &str| {
        s["passes"]
            .as_array()
            .is_some_and(|ps| ps.iter().any(|o| o[key] == id))
    };
    let rows: Vec<Value> = acts
        .iter()
        .map(|a| {
            let (label, mut done) = match &a.act {
                ActRef::Objective { id, .. } => (id.clone(), false),
                ActRef::Trigger { id } => {
                    let at = plan
                        .campaign
                        .quests
                        .content
                        .triggers
                        .iter()
                        .position(|t| t.id.as_str() == id)
                        .map(|i| format!("/content/triggers/{i}/"));
                    (
                        id.clone(),
                        at.is_some_and(|at| fired.iter().any(|f| f.starts_with(&at))),
                    )
                }
                ActRef::Option { npc, node, option } => (format!("{npc} {node} {option}"), false),
                ActRef::Offer { shop, offer } => (format!("{shop} {offer}"), false),
            };
            let command = match &a.act {
                ActRef::Option { npc, .. } => {
                    plan.npcs.iter().find(|p| p.npc_id == *npc).and_then(|p| {
                        let opt = p
                            .options
                            .iter()
                            .find(|o| option_number(plan, p, o) == Some(a.n))?;
                        Some(format!("/trigger {} set {}", p.trigger_objective, opt.n))
                    })
                }
                _ => None,
            };
            let at: Vec<usize> = steps
                .iter()
                .enumerate()
                .filter(|(_, s)| match &a.act {
                    ActRef::Objective { id, .. } => {
                        s["objective"] == id.as_str() || names(s, "complete", id)
                    }
                    ActRef::Trigger { id } => names(s, "fired", id),
                    ActRef::Option { .. } => command.as_deref().is_some_and(|c| s["command"] == c),
                    // No step kind drives an offer: a path that takes one runs its
                    // function in a `mock` step, under the story's name for it.
                    ActRef::Offer { shop, offer } => {
                        s["action"] == "mock"
                            && s["act"] == delvewright_dsl::producers::offer_act(shop, *offer)
                    }
                })
                .map(|(i, _)| i)
                .collect();
            done |= !at.is_empty();
            json!({
                "id": a.confirm.id.as_str(),
                "act": label,
                "yes": format!("/trigger {CF_TRIGGER} set {}", yes_value(a.n)),
                "no": format!("/trigger {CF_TRIGGER} set {}", no_value(a.n)),
                "says": if done { "yes" } else { "no" },
                "steps": at,
                "ticks": u32::from(a.confirm.seconds()) * 20,
            })
        })
        .collect();
    Some(Value::Array(rows))
}

/// **How the question of the confirmation `id` is answered `says`**: for each
/// act that asks it, the act's number, which [`CF_OPEN`] holds while it asks,
/// and the command a click on that answer runs.
pub(crate) fn confirm_answers(
    plan: &Plan,
    id: &str,
    says: delvewright_dsl::Says,
) -> Vec<(usize, String)> {
    acts(plan)
        .iter()
        .filter(|a| a.confirm.id.as_str() == id)
        .map(|a| {
            let v = match says {
                delvewright_dsl::Says::Yes => yes_value(a.n),
                delvewright_dsl::Says::No => no_value(a.n),
            };
            (a.n, format!("trigger {CF_TRIGGER} set {v}"))
        })
        .collect()
}

/// One answer as a word in chat that runs its `/trigger` when it is clicked.
fn chat_answer(text: &str, color: &str, value: usize) -> Value {
    json!({
        "text": "[",
        "color": color,
        "click_event": {
            "action": "run_command",
            "command": format!("/trigger {CF_TRIGGER} set {value}"),
        },
        "extra": [tr(text), { "text": "]" }],
    })
}

/// Every function a confirmation needs. Empty for a campaign that declares
/// none.
///
/// * `cf_ask_<n>` (as whoever began act `n`) opens its question, or says that
///   another one is open.
/// * `cf_do_<n>` is act `n` itself, run as whoever began it.
/// * `cf_answer` (as a player who answered) reads the answer; a value that is
///   not an answer to the open question is told so.
/// * `cf_tick` judges the open question: whether the act may still happen,
///   whether anybody present has not said yes, whether its time is up; and
///   tells each of them once.
/// * `cf_pass` closes the question and lets the act happen.
/// * `cf_back` (as a player who has come back) has them asked again, and takes
///   off what kept them from asking.
pub(super) fn confirm_fns(plan: &Plan, chrome: &delvewright_dsl::Chrome) -> Vec<(String, String)> {
    let acts = acts(plan);
    if acts.is_empty() {
        return Vec::new();
    }
    use delvewright_dsl::chrome as ch;
    let ns = &plan.namespace;
    let mut fns: Vec<(String, String)> = Vec::new();
    let by = format!("if score @s {CF_BY} = {CF_N} dw.sys");
    let said_yes = format!("if score @s {CF_YES} = {CF_N} dw.sys");
    let party = grant::owed_players(plan);
    let in_play = format!("tag=!{CUTSCENE_TAG},nbt=!{{Health:0.0f}}");
    let gray = |s: delvewright_dsl::ChromeString| {
        tr_with(&chrome.get(s), &[("color", json!("gray"))]).to_string()
    };

    for a in &acts {
        let n = a.n;
        let mut ask = Vec::new();
        if a.named {
            ask.push(format!(
                "execute if score {CF_OPEN} dw.sys matches {n} run return run function {ns}:cf_again"
            ));
            ask.push(format!(
                "execute if score {CF_OPEN} dw.sys matches 1.. run return run tellraw @s {}",
                gray(ch::CONFIRM_BUSY)
            ));
        } else {
            ask.push(format!(
                "execute if score {CF_OPEN} dw.sys matches 1.. run return fail"
            ));
        }
        ask.push(format!("scoreboard players add {CF_N} dw.sys 1"));
        ask.push(format!("scoreboard players set {CF_OPEN} dw.sys {n}"));
        ask.push(format!(
            "scoreboard players set {CF_T} dw.sys {}",
            u32::from(a.confirm.seconds()) * 20
        ));
        if a.named {
            ask.push(format!(
                "scoreboard players operation @s {CF_BY} = {CF_N} dw.sys"
            ));
        }
        match &a.act {
            _ if is_approach(plan, a) => {
                ask.push(format!("scoreboard players set {} 1", approach_latch(n)));
            }
            _ => {}
        }
        if a.screen.is_some() {
            ask.push(format!("dialog show @s {ns}:confirm_{n}"));
        }
        fns.push((ask_fn(n), lines(&ask)));
        if !a.run.is_empty() {
            fns.push((do_fn(n), lines(&a.run)));
        }
        if !a.unlatch.is_empty() {
            let mut body = vec![
                format!("scoreboard players remove {} 1", rest(n)),
                format!("execute if score {} matches 1.. run return 0", rest(n)),
            ];
            body.extend(a.unlatch.iter().cloned());
            fns.push((format!("cf_rest_{n}"), lines(&body)));
        }
    }

    // --- cf_back: a player's first tick back ---
    let mut back = vec![
        format!("scoreboard players reset @s {CF_LEFT}"),
        format!("scoreboard players set @s {CF_ASKED} 0"),
    ];
    for a in &acts {
        if let Some(tag) = &a.tag {
            back.push(format!(
                "execute unless score {CF_OPEN} dw.sys matches {} run tag @s remove {tag}",
                a.n
            ));
        }
    }
    fns.push((BACK_FN.to_string(), lines(&back)));

    // --- cf_again: the act is made again while its own question is open ---
    let mut again = vec![format!(
        "execute {said_yes} run return run function {ns}:cf_line"
    )];
    for a in acts.iter().filter(|a| a.screen.is_some()) {
        again.push(format!(
            "execute if score {CF_OPEN} dw.sys matches {0} {by} run return run dialog show @s \
             {ns}:confirm_{0}",
            a.n
        ));
    }
    again.extend([
        format!("scoreboard players operation {CF_VALUE} dw.sys = @s {CF_AT}"),
        format!("scoreboard players operation {CF_VALUE} dw.sys -= {CF_T} dw.sys"),
        format!("scoreboard players operation @s {CF_AT} = {CF_T} dw.sys"),
        format!(
            "execute if score {CF_VALUE} dw.sys matches {AGAIN_AFTER}.. run scoreboard players set \
             @s {CF_ASKED} 0"
        ),
    ]);
    fns.push(("cf_again".to_string(), lines(&again)));

    // --- cf_told: one player is asked ---
    // The one coming back from a wait had every answer channel locked earlier
    // in this same tick, and may answer as soon as the question is there.
    let mut told = vec![
        format!("scoreboard players enable @s {CF_TRIGGER}"),
        format!("scoreboard players operation @s {CF_ASKED} = {CF_N} dw.sys"),
        format!("scoreboard players operation @s {CF_AT} = {CF_T} dw.sys"),
    ];
    for a in &acts {
        let mut line: Vec<Value> = vec![json!("")];
        if a.named {
            line.push(json!({
                "selector": format!("@a[tag={CF_ACTOR_TAG},limit=1]"),
                "color": "gray"
            }));
            line.push(json!({ "text": ": ", "color": "gray" }));
        }
        line.push(tr_with(&a.confirm.question, &[("color", json!("gold"))]));
        line.push(json!("  "));
        line.push(chat_answer(&a.confirm.yes, "green", yes_value(a.n)));
        line.push(json!("  "));
        line.push(chat_answer(&a.confirm.no, "red", no_value(a.n)));
        told.push(format!(
            "execute if score {CF_OPEN} dw.sys matches {} run tellraw @s {}",
            a.n,
            Value::Array(line)
        ));
    }
    told.push(format!("execute at @s run playsound {CUE_ASKED} player @s"));
    fns.push(("cf_told".to_string(), lines(&told)));

    // --- cf_line: the line above the hotbar ---
    let how = tr_with(
        &chrome.get(ch::CONFIRM_HOW),
        &[
            ("color", json!("gold")),
            ("with", json!([{ "keybind": "key.chat" }])),
        ],
    );
    let waiting = tr_with(
        &chrome.get(ch::CONFIRM_WAITING),
        &[
            ("color", json!("gray")),
            (
                "with",
                json!([{ "selector": format!("@a[tag={CF_WAIT}]"), "color": "white" }]),
            ),
        ],
    );
    fns.push((
        "cf_line".to_string(),
        lines(&[
            format!("title @a[tag={CF_WAIT},{in_play}] actionbar {how}"),
            format!(
                "execute if entity @a[tag={CF_WAIT}] run title {} actionbar {waiting}",
                asked(plan, &format!("tag=!{CF_WAIT},{in_play}"))
            ),
        ]),
    ));

    // --- cf_answer: one player's answer ---
    fns.push((
        "cf_answer".to_string(),
        lines(&[
            format!("scoreboard players operation {CF_VALUE} dw.sys = {CF_OPEN} dw.sys"),
            format!("scoreboard players operation {CF_VALUE} dw.sys += {CF_OPEN} dw.sys"),
            format!("scoreboard players operation {CF_VALUE} dw.sys -= @s {CF_TRIGGER}"),
            format!("scoreboard players reset @s {CF_TRIGGER}"),
            // Re-armed here as well as on the tick, as a dialogue handler is:
            // the integrated server stops ticking while a screen is open.
            format!("scoreboard players enable @s {CF_TRIGGER}"),
            format!(
                "execute if score {CF_OPEN} dw.sys matches 1.. if score {CF_VALUE} dw.sys matches \
                 0 run return run function {ns}:cf_yes"
            ),
            format!(
                "execute if score {CF_OPEN} dw.sys matches 1.. if score {CF_VALUE} dw.sys matches \
                 -1 run return run function {ns}:cf_no"
            ),
            format!("tellraw @s {}", gray(ch::CONFIRM_CLOSED)),
        ]),
    ));
    fns.push((
        "cf_yes".to_string(),
        lines(&[
            format!("scoreboard players operation @s {CF_YES} = {CF_N} dw.sys"),
            format!("tag @s remove {CF_WAIT}"),
            format!("function {ns}:cf_line"),
        ]),
    ));
    let refused = tr_with(
        &chrome.get(ch::CONFIRM_REFUSED),
        &[
            ("color", json!("gray")),
            ("with", json!([{ "selector": "@s", "color": "white" }])),
        ],
    );
    fns.push((
        "cf_no".to_string(),
        lines(&[
            format!("tellraw {party} {refused}"),
            format!("function {ns}:cf_leave"),
        ]),
    ));
    // --- cf_leave: closed with nothing done, by a no or by the clock: a
    // polled act rests before it asks the same people in the same place ---
    let mut leave: Vec<String> = acts
        .iter()
        .filter(|a| !a.unlatch.is_empty())
        .map(|a| {
            format!(
                "execute if score {CF_OPEN} dw.sys matches {} run scoreboard players set {} {}",
                a.n,
                rest(a.n),
                u32::from(a.confirm.seconds()) * 20
            )
        })
        .collect();
    leave.push(format!("function {ns}:cf_close"));
    fns.push(("cf_leave".to_string(), lines(&leave)));

    // --- cf_withdraw: the act can no longer happen ---
    let mut withdraw = vec![format!("tellraw {party} {}", gray(ch::CONFIRM_CLOSED))];
    for a in &acts {
        for l in &a.unlatch {
            withdraw.push(format!(
                "execute if score {CF_OPEN} dw.sys matches {} run {l}",
                a.n
            ));
        }
    }
    withdraw.push(format!("function {ns}:cf_close"));
    fns.push(("cf_withdraw".to_string(), lines(&withdraw)));

    // --- cf_close: no question is open ---
    let mut close = Vec::new();
    for a in acts.iter().filter(|a| a.screen.is_some()) {
        // The screen the question took the place of, still up for whoever began
        // it and has not answered.
        close.push(format!(
            "execute if score {CF_OPEN} dw.sys matches {} as @a {by} unless score @s {CF_YES} = \
             {CF_N} dw.sys run dialog clear @s",
            a.n
        ));
    }
    close.push(format!("title {} actionbar \"\"", asked(plan, &in_play)));
    close.push(format!("tag @a remove {CF_WAIT}"));
    close.push(format!("scoreboard players set {CF_OPEN} dw.sys 0"));
    fns.push(("cf_close".to_string(), lines(&close)));

    // --- cf_pass: everybody has said yes ---
    let mut pass = vec![
        format!("scoreboard players operation {CF_GO} dw.sys = {CF_OPEN} dw.sys"),
        format!("function {ns}:cf_close"),
    ];
    for a in &acts {
        let who = if a.named {
            vec![format!("as @a {by} ")]
        } else if matches!(a.act, ActRef::Objective { .. }) {
            // A completion runs as the first member it completes for, as it
            // does when it asks nobody; one who has yet to take a class comes
            // after every one who has.
            let mut who = vec![format!("as {party} ")];
            if party != "@a" {
                who.push("as @a ".to_string());
            }
            who
        } else {
            vec![String::new()]
        };
        for who in who {
            pass.push(format!(
                "execute if score {CF_GO} dw.sys matches {0} {who}run return run function {ns}:{1}",
                a.n,
                do_fn(a.n)
            ));
        }
    }
    fns.push(("cf_pass".to_string(), lines(&pass)));

    // --- cf_tick ---
    let mut tick = vec![
        // With nobody there to answer the question stands still.
        format!("execute unless entity {party} run return 0"),
        format!("tag @a remove {CF_ACTOR_TAG}"),
        format!("execute as @a {by} run tag @s add {CF_ACTOR_TAG}"),
        format!("scoreboard players set {CF_ACTOR} dw.sys 0"),
        format!(
            "execute if entity @a[tag={CF_ACTOR_TAG}] run scoreboard players set {CF_ACTOR} dw.sys 1"
        ),
        format!(
            "execute if entity @a[tag={CF_ACTOR_TAG},{in_play}] run scoreboard players set \
             {CF_ACTOR} dw.sys 2"
        ),
    ];
    for a in acts.iter().filter(|a| !a.named) {
        tick.push(format!(
            "execute if score {CF_OPEN} dw.sys matches {} run scoreboard players set {CF_ACTOR} \
             dw.sys 2",
            a.n
        ));
    }
    // Whether the act may still happen, read as whoever began it.
    tick.push(format!("scoreboard players set {CF_OK} dw.sys 0"));
    for a in &acts {
        let who = if a.named {
            format!(" as @a[tag={CF_ACTOR_TAG}]")
        } else {
            String::new()
        };
        tick.push(format!(
            "execute if score {CF_OPEN} dw.sys matches {}{who}{} run scoreboard players set \
             {CF_OK} dw.sys 1",
            a.n, a.still
        ));
    }
    tick.push(format!(
        "execute if score {CF_OK} dw.sys matches 0 run return run function {ns}:cf_withdraw"
    ));
    for a in &acts {
        for l in &a.relatch {
            tick.push(format!(
                "execute if score {CF_OPEN} dw.sys matches {} run {l}",
                a.n
            ));
        }
    }
    // Who has not said yes; with them the one who began it, while they are down.
    tick.push(format!("tag @a remove {CF_WAIT}"));
    tick.push(format!(
        "execute as {party} unless score @s {CF_YES} = {CF_N} dw.sys run tag @s add {CF_WAIT}"
    ));
    tick.push(format!(
        "execute if score {CF_ACTOR} dw.sys matches 1 run tag @a[tag={CF_ACTOR_TAG}] add {CF_WAIT}"
    ));
    tick.push(format!(
        "execute unless entity @a[tag={CF_WAIT}] run return run function {ns}:cf_pass"
    ));
    tick.push(format!("scoreboard players remove {CF_T} dw.sys 1"));
    tick.push(format!(
        "execute if score {CF_T} dw.sys matches ..0 run return run function {ns}:cf_expire"
    ));
    tick.push(format!(
        "execute as @a[tag={CF_WAIT},{in_play}] unless score @s {CF_ASKED} = {CF_N} dw.sys run \
         function {ns}:cf_told"
    ));
    tick.push(format!(
        "scoreboard players set {CF_EVERY} dw.sys {LINE_EVERY}"
    ));
    tick.push(format!(
        "scoreboard players operation {CF_PHASE} dw.sys = {CF_T} dw.sys"
    ));
    // The clock's first reading is one short of whole seconds, so the line is
    // there on the tick the question is.
    tick.push(format!("scoreboard players add {CF_PHASE} dw.sys 1"));
    tick.push(format!(
        "scoreboard players operation {CF_PHASE} dw.sys %= {CF_EVERY} dw.sys"
    ));
    tick.push(format!(
        "execute if score {CF_PHASE} dw.sys matches 0 run function {ns}:cf_line"
    ));
    fns.push(("cf_tick".to_string(), lines(&tick)));
    fns.push((
        "cf_expire".to_string(),
        lines(&[
            format!("tellraw {party} {}", gray(ch::CONFIRM_EXPIRED)),
            format!("function {ns}:cf_leave"),
        ]),
    ));
    fns
}

/// The tag of the player who began the open question.
const CF_ACTOR_TAG: &str = "dw_cf_by";
/// The scratch an answer is compared in.
const CF_VALUE: &str = "#cf_v";
/// The act a question that passed lets happen.
pub(super) const CF_GO: &str = "#cf_go";
/// The constant [`LINE_EVERY`] is divided by.
const CF_EVERY: &str = "#cf_e";
/// The scratch holding where in [`LINE_EVERY`] the clock stands.
const CF_PHASE: &str = "#cf_p";
