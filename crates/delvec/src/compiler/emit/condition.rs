//! **The condition tick** (spec-0145 §3): the engine keeps each condition as a
//! score of its own (`dw.c_<id>`), on the party's holder for a `party`
//! condition and on each member for a `player` one — 1 while it holds and 0
//! while it does not.
//!
//! One function runs every tick, called first by `tick`, before every other
//! reader of the tick, and writes two lines per condition in declaration
//! order: the score set to 0, then `execute <clauses> run` the score set to 1
//! — the two-line form the census of riders writes, because a `store` is
//! written only when the chain reaches its end. A member the engine holds in
//! a cutscene (`dw_cutscene`) is skipped by a `player` condition, and every
//! `party` condition is skipped while any member is so held: the value stays
//! what it was. `setup` adds each objective and seeds each `party` condition
//! to 0. A campaign that declares no condition emits none of it.

use super::*;

/// The tick function's name.
pub(crate) const CONDITION_TICK_FN: &str = "condition_tick";

/// The tag a member the engine holds in a cutscene carries.
pub(crate) const HELD: &str = "dw_cutscene";

/// **Each condition's clauses, every name expanded in the built world**, in
/// declaration order — or the first name the built world cannot expand, as
/// the build refuses it (`DW1146`).
pub(crate) fn expanded<'p>(
    plan: &'p Plan,
) -> Result<Vec<(&'p delvewright_dsl::ConditionDecl, Vec<String>)>, BuildFailure> {
    use crate::compiler::authored::names;
    let mut out = Vec::new();
    for (i, d) in plan.campaign.quests.content.conditions.iter().enumerate() {
        let mut clauses = Vec::new();
        for (j, clause) in d.test.iter().enumerate() {
            let mut err: Option<String> = None;
            let (text, _) = names::replace(clause, |n| match names::expand(plan, n.kind, &n.id) {
                Ok(s) => s,
                Err(why) => {
                    err.get_or_insert(format!("`{}` does not resolve: {why}", n.text()));
                    n.text()
                }
            });
            if let Some(why) = err {
                return Err(BuildFailure::Diagnostic {
                    code: crate::compiler::authored::DW_NAME_UNRESOLVED,
                    message: format!(
                        "condition `{}`, clause `{clause}` (quests.json \
                         /content/conditions/{i}/test/{j}): {why}",
                        d.id
                    ),
                });
            }
            clauses.push(text);
        }
        out.push((d, clauses));
    }
    Ok(out)
}

/// `setup`'s lines: each condition's objective, and each `party` condition
/// seeded to 0.
pub(super) fn condition_setup(plan: &Plan) -> Vec<String> {
    let mut out = Vec::new();
    for d in &plan.campaign.quests.content.conditions {
        out.push(format!(
            "scoreboard objectives add {} dummy",
            plan::condition_score(d.id.as_str())
        ));
    }
    for d in &plan.campaign.quests.content.conditions {
        if d.subject == delvewright_dsl::StateScope::Party {
            out.push(format!(
                "scoreboard players set {} {} 0",
                plan::PARTY,
                plan::condition_score(d.id.as_str())
            ));
        }
    }
    out
}

/// The lines of one condition in the tick.
fn tick_lines_of(d: &delvewright_dsl::ConditionDecl, clauses: &[String]) -> [String; 2] {
    let obj = plan::condition_score(d.id.as_str());
    let test = clauses.join(" ");
    match d.subject {
        delvewright_dsl::StateScope::Party => [
            format!(
                "execute unless entity @a[tag={HELD}] run scoreboard players set {} {obj} 0",
                plan::PARTY
            ),
            format!(
                "execute unless entity @a[tag={HELD}] {test} run scoreboard players set {} {obj} 1",
                plan::PARTY
            ),
        ],
        delvewright_dsl::StateScope::Player => [
            format!("execute as @a[tag=!{HELD}] at @s run scoreboard players set @s {obj} 0"),
            format!(
                "execute as @a[tag=!{HELD}] at @s {test} run scoreboard players set @s {obj} 1"
            ),
        ],
    }
}

/// The condition tick, or nothing when the campaign declares no condition (or
/// a name the built world cannot expand, which the build has already
/// refused).
pub(super) fn condition_fns(plan: &Plan) -> Vec<(String, String)> {
    let Ok(all) = expanded(plan) else {
        return Vec::new();
    };
    if all.is_empty() {
        return Vec::new();
    }
    let body: Vec<String> = all
        .iter()
        .flat_map(|(d, clauses)| tick_lines_of(d, clauses))
        .collect();
    vec![(CONDITION_TICK_FN.to_string(), lines(&body))]
}

/// The line `tick` opens with, or nothing.
pub(super) fn condition_tick_call(plan: &Plan) -> Vec<String> {
    if plan.campaign.quests.content.conditions.is_empty() {
        return Vec::new();
    }
    vec![format!("function {}:{CONDITION_TICK_FN}", plan.namespace)]
}
