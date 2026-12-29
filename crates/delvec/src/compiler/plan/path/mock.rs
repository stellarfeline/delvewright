//! The acts a path performs by mock (spec-0108 §6.5): an entry deed no harness
//! step kind drives, run as the engine's own bundle function and asserted by
//! the scoreboard terms it changes.

use super::*;

/// The function the vanilla interaction calls for elective act `act` of kind
/// `kind` — the one its bundle is lowered into, bare (no namespace) — or `None`
/// for a kind the bot drives, or an act whose root the campaign does not hold.
///
/// The names are the emitters' own: `emit::economy` (`shop_pick_<i>_<j>`),
/// `emit::trap` (`trap_fire_<id>`, `trap_disarm_<id>`), `emit::shortcut`
/// (`shortcut_open_<id>`), `emit::onkill` (`on_kill_w_<wave>`,
/// `on_kill_a_<actor>`) and `emit::timed_gate` (`tgate_disarm_<id>`). The build
/// refuses a mock whose function the datapack does not ship
/// (`emit::branch::branch_paths`), so a rename on either side is a red build.
pub fn mock_function(campaign: &Campaign, kind: &str, act: &str) -> Option<String> {
    let content = &campaign.quests.content;
    match kind {
        "shop-offer" => {
            let (shop, offer) = act.rsplit_once("/offer-")?;
            let j: usize = offer.parse().ok()?;
            let i = content.shops.iter().position(|s| s.id.as_str() == shop)?;
            Some(format!("shop_pick_{i}_{j}"))
        }
        "trap" => content
            .traps
            .iter()
            .find(|t| t.id.as_str() == act)
            .map(|t| format!("trap_fire_{}", safe_local(t.id.as_str()))),
        "shortcut" => content
            .shortcuts
            .iter()
            .find(|s| s.id.as_str() == act)
            .map(|s| format!("shortcut_open_{}", safe_local(s.id.as_str()))),
        "on-kill" => {
            if content.waves.iter().any(|w| w.id.as_str() == act) {
                Some(format!("on_kill_w_{}", safe_local(act)))
            } else if content.actors.iter().any(|a| a.id.as_str() == act) {
                Some(format!("on_kill_a_{}", safe_local(act)))
            } else {
                None
            }
        }
        "trap-disarm" => {
            let id = act.strip_suffix("/disarm")?;
            content
                .traps
                .iter()
                .any(|t| t.id.as_str() == id && t.disarm.is_some())
                .then(|| format!("trap_disarm_{}", safe_local(id)))
        }
        "timed-gate-disarm" => {
            let id = act.strip_suffix("/disarm")?;
            content
                .timed_gates
                .iter()
                .any(|g| g.id.as_str() == id && g.disarm.is_some())
                .then(|| format!("tgate_disarm_{}", safe_local(id)))
        }
        _ => None,
    }
}

/// The authored bundle the function [`mock_function`] names fires for act
/// `act` of kind `kind`: an offer's `effects`, a trap's `payload`, a
/// shortcut's `on_unlock`, a wave's or an actor's `on_kill` effects. Empty for
/// a disarm, which carries no bundle, and for an act whose root the campaign
/// does not hold.
pub fn mock_bundle<'c>(campaign: &'c Campaign, kind: &str, act: &str) -> &'c [QuestEffect] {
    let content = &campaign.quests.content;
    let found: Option<&'c [QuestEffect]> = match kind {
        "shop-offer" => act.rsplit_once("/offer-").and_then(|(shop, offer)| {
            let j: usize = offer.parse().ok()?;
            let s = content.shops.iter().find(|s| s.id.as_str() == shop)?;
            s.offers.get(j).map(|o| o.effects.as_slice())
        }),
        "trap" => content
            .traps
            .iter()
            .find(|t| t.id.as_str() == act)
            .map(|t| t.payload.as_slice()),
        "shortcut" => content
            .shortcuts
            .iter()
            .find(|s| s.id.as_str() == act)
            .map(|s| s.on_unlock.as_slice()),
        "on-kill" => content
            .waves
            .iter()
            .find(|w| w.id.as_str() == act)
            .and_then(|w| w.on_kill.as_ref())
            .or_else(|| {
                content
                    .actors
                    .iter()
                    .find(|a| a.id.as_str() == act)
                    .and_then(|a| a.on_kill.as_ref())
            })
            .map(|k| k.effects.as_slice()),
        _ => None,
    };
    found.unwrap_or(&[])
}

/// The scoreboard terms that tell walk state `a` from walk state `b`: one term
/// per flag or datum whose value differs, read in `a` (`(terms of a, terms of
/// b)`), flags first then data, each in id order. A datum either state cannot
/// date is not a term — the bot is never handed a value the replay cannot name.
pub(super) fn change_terms(
    campaign: &Campaign,
    a: &crate::compiler::flow::Walk<'_, '_>,
    b: &crate::compiler::flow::Walk<'_, '_>,
) -> (Vec<GateTerm>, Vec<GateTerm>) {
    let flag = |f: &str, held: bool| GateTerm {
        objective: flag_score(f),
        party: true,
        min: Some(1),
        max: Some(1),
        negate: !held,
    };
    let (mut before, mut after) = (Vec::new(), Vec::new());
    let fa = a.flags();
    let fb = b.flags();
    for f in fa.symmetric_difference(fb) {
        before.push(flag(f, fa.contains(f)));
        after.push(flag(f, fb.contains(f)));
    }
    let da: BTreeMap<&str, Option<i64>> = a.data().into_iter().collect();
    for (id, vb) in b.data() {
        let (Some(Some(va)), Some(vb)) = (da.get(id).copied(), vb) else {
            continue;
        };
        if va == vb {
            continue;
        }
        let party = !matches!(
            campaign.quests.content.state_decl(id).map(|s| s.scope),
            Some(delvewright_dsl::StateScope::Player)
        );
        let term = |v: i64| GateTerm {
            objective: state_score(id),
            party,
            min: i32::try_from(v).ok(),
            max: i32::try_from(v).ok(),
            negate: false,
        };
        before.push(term(va));
        after.push(term(vb));
    }
    (before, after)
}

/// The scores of `bundle` whose value before it nothing of it answers to:
/// data it sets outright and neither adds to nor reads in a `when`.
fn overwritten(bundle: &[QuestEffect]) -> BTreeSet<String> {
    use delvewright_dsl::StateWrite;
    let all = crate::compiler::deathplan::deep_effects(bundle);
    let mut set = BTreeSet::new();
    let mut answered = BTreeSet::new();
    for e in &all {
        match e.writes_state() {
            Some((s, StateWrite::Add(_))) => {
                answered.insert(state_score(s.as_str()));
            }
            Some((s, _)) => {
                set.insert(state_score(s.as_str()));
            }
            None => {}
        }
        for c in e.gate().written().requires_state {
            answered.insert(state_score(c.state.as_str()));
        }
    }
    &set - &answered
}

/// The mock steps a story world's path performs in front of path step `si`:
/// every entry deed due there whose act no step kind drives and whose bundle has
/// a function, in the order its world performs them, each with the terms it
/// changes. A deed the bot drives is performed first, as its `trigger` step is.
///
/// The terms are read off the world WITHOUT the act — its participation and its
/// deed removed, walked up to `si` — against that state once the act's own
/// bundle has fired there ([`crate::compiler::flow::Walk::performed_alone`]):
/// the change the act alone makes, whatever the world credits around it.
/// `before` also names, of what the deeds performed in front of it at the same
/// step give, every flag and datum its own gate reads, so an act whose gate a
/// deed's scene opens is made once the scene has. A datum the bundle sets
/// outright ([`overwritten`]) and the gate does not read is asked only to hold
/// something else than the act gives it: what the party did beside the path,
/// a death among it, may have written it since, and the act does the same.
pub(super) fn mocks_before(
    campaign: &Campaign,
    flow: &crate::compiler::flow::Flow<'_>,
    path: &crate::compiler::flow::Playthrough,
    si: usize,
) -> Vec<Step> {
    let Some(ctx) = &path.story else {
        return Vec::new();
    };
    let due: Vec<&str> = ctx
        .deeds
        .iter()
        .filter(|(i, _)| *i == si)
        .map(|(_, a)| a.as_str())
        .collect();
    if due.is_empty() {
        return Vec::new();
    }
    let story = flow.story();
    let undrivable = |act: &str| {
        story
            .electives
            .iter()
            .find(|e| e.id == act && e.undrivable.is_some())
            .map(|e| e.kind)
    };
    let driven: Vec<&str> = due
        .iter()
        .copied()
        .filter(|a| undrivable(a).is_none())
        .collect();
    let mocked: Vec<(&str, &'static str)> = due
        .iter()
        .filter_map(|a| undrivable(a).map(|k| (*a, k)))
        .collect();
    let mut out = Vec::new();
    for (n, (act, kind)) in mocked.iter().enumerate() {
        let Some(function) = mock_function(campaign, kind, act) else {
            continue;
        };
        // The world without this act: its participation and its deed gone.
        let mut without = path.clone();
        without.story = Some(std::sync::Arc::new(crate::compiler::flow::StoryCtx {
            performs: ctx.performs.iter().filter(|a| a != act).cloned().collect(),
            deeds: ctx
                .deeds
                .iter()
                .filter(|(_, a)| a != act)
                .cloned()
                .collect(),
            choices: ctx.choices.clone(),
            triggers: ctx.triggers.clone(),
            slots: ctx.slots.clone(),
            owed: ctx.owed.clone(),
            held: ctx.held.clone(),
        }));
        let mut walk = flow.walk_for(&without);
        for st in &path.steps[..si] {
            walk.take(st);
        }
        walk = walk.with_due_presses(&path.steps[si]);
        // What is performed in front of it here first: the driven deeds, then
        // the mocks before it.
        let mut given: Vec<GateTerm> = Vec::new();
        for a in driven
            .iter()
            .copied()
            .chain(mocked[..n].iter().map(|(a, _)| *a))
        {
            for t in change_terms(campaign, &walk, &walk.performed_alone(a)).1 {
                given.retain(|x| x.objective != t.objective);
                given.push(t);
            }
            walk = walk.performing(a);
        }
        let alone = walk.performed_alone(act);
        let (mut before, mut after) = change_terms(campaign, &walk, &alone);
        // What the deeds in front of it give its gate is there before it is
        // made: a deed's scene writes as it plays, and the act waits for it.
        let (requires, forbids, data) = flow.act_gate(act);
        let gate: BTreeSet<String> = requires
            .iter()
            .chain(&forbids)
            .map(|f| flag_score(f))
            .chain(data.iter().map(|d| state_score(d)))
            .collect();
        let free = overwritten(mock_bundle(campaign, kind, act));
        for b in &mut before {
            if free.contains(&b.objective)
                && !gate.contains(&b.objective)
                && let Some(a) = after.iter().find(|a| a.objective == b.objective)
            {
                *b = GateTerm {
                    negate: !a.negate,
                    ..a.clone()
                };
            }
        }
        for t in given {
            if gate.contains(&t.objective) && !before.iter().any(|x| x.objective == t.objective) {
                before.push(t);
            }
        }
        // An objective the act fails is asserted settled failed after it, and
        // not before.
        for o in campaign
            .quests
            .content
            .quests
            .iter()
            .flat_map(|q| &q.objectives)
            .map(|o| o.id().as_str())
            .filter(|o| alone.failed(o) && !walk.failed(o))
        {
            let term = |negate: bool| GateTerm {
                objective: crate::compiler::plan::failed_score(o),
                party: true,
                min: Some(1),
                max: Some(1),
                negate,
            };
            before.push(term(true));
            after.push(term(false));
        }
        out.push(Step::Mock {
            act: act.to_string(),
            kind: kind.to_string(),
            function,
            before,
            after,
        });
    }
    out
}

/// Every mock step story-world playthrough `path` performs, with the index of
/// the path step it is performed in front of. Empty outside a story world.
pub(crate) fn path_mocks(
    campaign: &Campaign,
    flow: &crate::compiler::flow::Flow<'_>,
    path: &crate::compiler::flow::Playthrough,
) -> Vec<(usize, Step)> {
    if path.story.is_none() {
        return Vec::new();
    }
    (0..path.steps.len())
        .flat_map(|si| {
            mocks_before(campaign, flow, path, si)
                .into_iter()
                .map(move |m| (si, m))
        })
        .collect()
}
