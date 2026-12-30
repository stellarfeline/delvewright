//! The confirmation checks (spec-0156 §8): what an act that asks first does
//! with one player, a party that all agrees, one no, one who never answers
//! and one who leaves — and the answer every other template's drive owes a
//! question it opened.

use super::super::confirm::{self as cf, Act};
use super::*;

use delvewright_dsl::ActRef;

/// The other two players of a party of three.
const MEMBERS: [&str; 2] = ["dwcf_b", "dwcf_c"];

/// The suite function that answers whatever question a drive opened: yes, by
/// everybody.
const YES_FN: &str = "pt_cf_yes";

fn member(name: &str) -> String {
    format!("@a[name={name},limit=1]")
}

/// **Four templates per act that asks**, `confirm_<n>_one`, `_all`, `_stop` and
/// `_left`, driven through the shipped question and nothing else: `cf_ask_<n>`
/// as whoever makes the act, a `/trigger` and `cf_answer` as each who answers,
/// `cf_tick` for the tick that judges. What each reads is the question open or
/// closed and the act the question let happen.
///
/// The act's own condition is brought about first, term by term, as the
/// templates of an option, a trigger and an objective bring theirs about; an
/// act whose gate requires a condition no template brings about is skipped by
/// name ([`Skip`]).
///
/// Batch model: every template counts the party, so each is solo
/// (`crate::compiler::solo`): the question is asked of everybody on the server.
pub(super) fn emit_confirm_packtests(plan: &Plan, out: &mut BuildOutput, skips: &mut Skips) {
    let ns = &plan.namespace;
    let title = artifact_title(plan.campaign);
    for a in cf::acts(plan) {
        let n = a.n;
        let id = a.confirm.id.as_str();
        for (case, what) in [
            (
                "one",
                "a player alone is asked once more, and the act happens once",
            ),
            ("all", "the act waits until the last of three has said yes"),
            (
                "stop",
                "a no closes the question, and so does an answer that never comes",
            ),
            ("left", "a player who leaves is not waited for"),
        ] {
            let name = format!("confirm_{n}_{case}");
            let (pin, sel) = pin_dummy("dw_t_cf");
            let hold = match condition_lines(plan, &a, &sel) {
                Ok(l) => l,
                Err(unleaned) => {
                    skip(skips, name, unleaned);
                    continue;
                }
            };
            let mut b = packtest_header(&format!("{title}: `{id}` — {what} (spec-0156)"));
            b.push(format!("function {ns}:setup"));
            b.push(pin);
            // Everybody present is asked, so the template owns everybody.
            b.push("execute store result score #cf_pt dw.sys if entity @a".to_string());
            b.push("assert score #cf_pt dw.sys matches 1".to_string());
            let party: Vec<String> = match case {
                "one" => vec![sel.clone()],
                _ => [sel.clone()]
                    .into_iter()
                    .chain(MEMBERS.iter().map(|m| member(m)))
                    .collect(),
            };
            for m in &MEMBERS[..party.len() - 1] {
                b.push(format!("dummy {m} spawn"));
                // A member of the same name stood in an earlier template, and
                // the suite takes the questions' serial back between two.
                b.push(format!("scoreboard players reset @a[name={m},limit=1]"));
            }
            if !plan.classes.is_empty() {
                b.extend(
                    party
                        .iter()
                        .map(|p| format!("scoreboard players set {p} dw.classed 1")),
                );
            }
            b.extend(cf::confirm_enable(plan));
            let d = Drive { ns, a: &a };
            match case {
                "one" => {
                    b.extend(hold);
                    b.extend(d.ask(&sel));
                    b.extend(d.says(&sel, true));
                    b.extend(d.judged(true));
                    b.push("# The same answer again: the question is over.".to_string());
                    b.push(format!("scoreboard players set {} dw.sys 0", cf::CF_GO));
                    b.extend(d.says(&sel, true));
                    b.push(format!(
                        "execute if score {} dw.sys matches 1.. run function {ns}:cf_tick",
                        cf::CF_OPEN
                    ));
                    b.push(format!("assert score {} dw.sys matches 0", cf::CF_GO));
                }
                "all" => {
                    b.extend(hold);
                    b.extend(d.ask(&sel));
                    for p in &party[..2] {
                        b.extend(d.says(p, true));
                        b.extend(d.waits());
                    }
                    b.extend(d.says(&party[2], true));
                    b.extend(d.judged(true));
                }
                "stop" => {
                    b.extend(hold.iter().cloned());
                    b.extend(d.ask(&sel));
                    b.extend(d.says(&sel, true));
                    b.extend(d.says(&party[1], false));
                    b.extend(d.closed(false));
                    b.push("# It can be asked again, and one of the three says nothing.".into());
                    b.extend(d.ask(&sel));
                    b.extend(d.says(&sel, true));
                    b.extend(d.says(&party[1], true));
                    b.push(format!("scoreboard players set {} dw.sys 1", cf::CF_T));
                    b.extend(d.judged(false));
                }
                _ => {
                    if a.named {
                        b.push("# Whoever began it leaves: nobody is left to do it.".to_string());
                        b.extend(condition_lines(plan, &a, &party[1]).unwrap_or_default());
                        b.extend(d.ask(&party[1]));
                        b.extend(d.says(&sel, true));
                        b.push(format!("dummy {} leave", MEMBERS[0]));
                        b.extend(d.judged(false));
                    }
                    b.push("# One who has not answered leaves: the rest have.".to_string());
                    b.extend(hold);
                    b.extend(d.ask(&sel));
                    b.extend(d.says(&sel, true));
                    if !a.named {
                        b.extend(d.says(&party[1], true));
                    }
                    b.extend(d.waits());
                    b.push(format!("dummy {} leave", MEMBERS[1]));
                    b.extend(d.judged(true));
                }
            }
            for m in &MEMBERS[..party.len() - 1] {
                b.push(format!("execute as {} run dummy @s leave", member(m)));
            }
            out.insert(
                format!("packtest-datapack/data/{ns}/test/{name}.mcfunction"),
                lines(&b).into_bytes(),
            );
        }
    }
}

/// The shipped question of one act, driven.
struct Drive<'a> {
    ns: &'a str,
    a: &'a Act<'a>,
}

impl Drive<'_> {
    /// `who` makes the act: its question is open, and nothing has happened.
    fn ask(&self, who: &str) -> Vec<String> {
        let mut b = vec![
            format!("scoreboard players set {} dw.sys 0", cf::CF_OPEN),
            format!("scoreboard players set {} dw.sys 0", cf::CF_GO),
            format!(
                "execute as {who} at @s run function {}:{}",
                self.ns,
                cf::ask_fn(self.a.n)
            ),
        ];
        b.extend(self.waits());
        b
    }

    /// `who` clicks an answer.
    fn says(&self, who: &str, yes: bool) -> Vec<String> {
        let v = if yes {
            cf::yes_value(self.a.n)
        } else {
            cf::no_value(self.a.n)
        };
        vec![
            format!("execute as {who} run trigger {} set {v}", cf::CF_TRIGGER),
            format!("execute as {who} run function {}:cf_answer", self.ns),
        ]
    }

    /// A tick judges the question and it stays open.
    fn waits(&self) -> Vec<String> {
        vec![
            format!("function {}:cf_tick", self.ns),
            format!("assert score {} dw.sys matches {}", cf::CF_OPEN, self.a.n),
            format!("assert score {} dw.sys matches 0", cf::CF_GO),
        ]
    }

    /// A tick judges the question and it is over.
    fn judged(&self, done: bool) -> Vec<String> {
        let mut b = vec![format!("function {}:cf_tick", self.ns)];
        b.extend(self.closed(done));
        b
    }

    /// The question is over, with the act done or not.
    fn closed(&self, done: bool) -> Vec<String> {
        vec![
            format!("assert score {} dw.sys matches 0", cf::CF_OPEN),
            format!(
                "assert score {} dw.sys matches {}",
                cf::CF_GO,
                if done { self.a.n } else { 0 }
            ),
        ]
    }
}

/// The lines under which act `a` may happen, for the player `sel` who makes
/// it; the conditions no template brings about, where its gate requires one.
fn condition_lines(plan: &Plan, a: &Act, sel: &str) -> Result<Vec<String>, Vec<String>> {
    let c = plan.campaign;
    let q = &c.quests.content;
    let mut b = Vec::new();
    let mut waits_on = None;
    match &a.act {
        ActRef::Option { npc, node, option } => {
            let opt = plan
                .npcs
                .iter()
                .find(|p| p.npc_id == *npc)
                .and_then(|p| p.options.iter().filter(|o| o.node_id == *node).nth(*option))
                .ok_or_else(Vec::new)?;
            if !opt.unleaned.is_empty() {
                return Err(opt.unleaned.clone());
            }
            for (flags, v) in [(&opt.requires_flags, 1), (&opt.forbids_flags, 0)] {
                b.extend(flags.iter().map(|f| {
                    format!(
                        "scoreboard players set {} {} {v}",
                        plan::PARTY,
                        plan::flag_score(f)
                    )
                }));
            }
            b.extend(opt.requires_state.iter().map(|t| {
                format!(
                    "scoreboard players set {} {} {}",
                    dummy_state_holder(plan, sel, &t.state),
                    plan::state_score(t.state.as_str()),
                    super::super::state::state_drive_value(t, true)
                )
            }));
            for id in &opt.completes {
                if let Some((quest, o)) = objective_quest(c, id) {
                    b.extend(objective_state_clear(plan, o));
                    b.extend(packtest_guards(plan, quest, o, true));
                }
            }
        }
        ActRef::Offer { shop, offer } => {
            let off = q
                .shops
                .iter()
                .find(|s| s.id.as_str() == shop)
                .and_then(|s| s.offers.get(*offer))
                .ok_or_else(Vec::new)?;
            b.extend(packtest_gate_drive(plan, off.gate(), true)?);
        }
        ActRef::Trigger { id } => {
            let t = q
                .triggers
                .iter()
                .find(|t| t.id.as_str() == id)
                .ok_or_else(Vec::new)?;
            b.push(format!(
                "scoreboard players set #trig_{} dw.sys 0",
                plan::safe_local(id)
            ));
            b.extend(super::trigger::serves_drive(plan, t, sel));
            b.extend(packtest_gate_drive(plan, t.gate(), true)?);
            waits_on = t.on.when_condition();
            if matches!(
                t.on,
                delvewright_dsl::TriggerOn::Approach { .. } | delvewright_dsl::TriggerOn::Step
            ) && let Some(p) = t.at_anchor().and_then(|at| anchor_point_any(plan, at))
            {
                b.push(stand_at(sel, p));
            }
        }
        ActRef::Objective { quest, id } => {
            let (_, o) = objective_quest(c, id).ok_or_else(Vec::new)?;
            b.extend(objective_state_clear(plan, o));
            b.extend(packtest_preamble(plan, quest, o, true, sel));
            waits_on = o.when_condition();
            if let Objective::ReachAnchor { anchor, .. } = o
                && let Some(p) = anchor_point_any(plan, anchor.as_str())
            {
                b.push(stand_at(sel, p));
            }
        }
    }
    if let Some(id) = waits_on {
        let table = delvewright_dsl::Conditions::of(c);
        let unleaned = || vec![id.as_str().to_string()];
        let cond = table.get(id).ok_or_else(unleaned)?;
        let terms = cond.story_terms().ok_or_else(unleaned)?;
        let place = super::objective::condition_place(plan, cond).ok_or_else(unleaned)?;
        let at = match &a.act {
            ActRef::Trigger { id } | ActRef::Objective { id, .. } => plan
                .act_stances
                .as_ref()
                .and_then(|m| m.get(id.as_str()))
                .copied(),
            _ => None,
        };
        let stand = at.or_else(|| place.map(super::objective::place_stand));
        b.extend(super::objective::condition_drive(
            plan, sel, cond, &terms, stand, place, true,
        ));
        b.push(format!(
            "function {}:{}",
            plan.namespace,
            super::super::CONDITION_TICK_FN
        ));
    }
    Ok(b)
}

/// Put `sel` in the middle of the cell `p`.
fn stand_at(sel: &str, p: [i32; 3]) -> String {
    format!(
        "tp {sel} {} {} {}",
        center(p[0]),
        corner(p[1]),
        center(p[2])
    )
}

/// **A template that makes a confirmed act answers its question.** Every
/// other template proves what an act does, by driving the shipped function
/// that makes it and reading the result on the next line; an act that asks
/// first gives that result when everybody has said yes. So behind every line
/// of the suite that reaches a `cf_ask_<n>`, the suite's one [`YES_FN`] says
/// yes for everybody and lets the question pass as the shipped tick would.
/// Nothing for a campaign that declares no confirmation.
pub(super) fn answer_drives(plan: &Plan, out: &mut BuildOutput) {
    let ns = &plan.namespace;
    if cf::acts(plan).is_empty() {
        return;
    }
    let target = |l: &str| crate::compiler::batchstate::dispatch_target(ns, l);
    let ship = format!("datapack/data/{ns}/function/");
    let suite = format!("packtest-datapack/data/{ns}/");
    // What each function dispatches, and the closure of those that ask.
    let mut calls: Vec<(String, BTreeSet<String>)> = Vec::new();
    for prefix in [ship.as_str(), &format!("{suite}function/")] {
        for (p, body) in out.iter() {
            if let Some(name) = p
                .strip_prefix(prefix)
                .and_then(|n| n.strip_suffix(".mcfunction"))
                && let Ok(body) = std::str::from_utf8(body)
            {
                calls.push((name.to_string(), body.lines().filter_map(target).collect()));
            }
        }
    }
    let mut asks: BTreeSet<String> = (1..=cf::acts(plan).len()).map(cf::ask_fn).collect();
    while let Some(more) = calls
        .iter()
        .find(|(n, to)| !asks.contains(n) && !to.is_disjoint(&asks))
    {
        asks.insert(more.0.clone());
    }
    let answer = format!("function {ns}:{YES_FN}");
    let own = format!("{suite}test/confirm_");
    let bodies: Vec<String> = out
        .keys()
        .filter(|p| p.starts_with(&suite) && p.ends_with(".mcfunction") && !p.starts_with(&own))
        .cloned()
        .collect();
    for p in bodies {
        let Ok(body) = std::str::from_utf8(&out[&p]) else {
            continue;
        };
        let mut new = Vec::new();
        for l in body.lines() {
            new.push(l.to_string());
            // A dispatch of the suite's own function is answered inside it.
            if target(l).is_some_and(|f| {
                asks.contains(&f) && !out.contains_key(&format!("{suite}function/{f}.mcfunction"))
            }) {
                new.push(answer.clone());
            }
        }
        if new.len() != body.lines().count() {
            out.insert(p, lines(&new).into_bytes());
        }
    }
    out.insert(
        format!("{suite}function/{YES_FN}.mcfunction"),
        lines(&[
            format!(
                "execute as @a run scoreboard players operation @s {} = {} dw.sys",
                cf::CF_YES,
                cf::CF_N
            ),
            format!(
                "execute if score {} dw.sys matches 1.. run function {ns}:cf_pass",
                cf::CF_OPEN
            ),
        ])
        .into_bytes(),
    );
}
