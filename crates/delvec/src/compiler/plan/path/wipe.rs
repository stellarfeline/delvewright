//! Where a party that fell comes back on a path (spec-0153 §2): the seat of a
//! `wipe` step.

use super::*;

/// Every `wipe` step of `steps` with the cell the party comes back on: the seat
/// of the checkpoint that reigns there, or the delve's entry where the path has
/// set none.
///
/// The checkpoint that reigns is the last one the path performed before the
/// fall, in the order the running delve sets them: each step's option, bundle
/// or performed trigger sets its `set-checkpoint`, and each bonfire is rested at
/// where the exported path rests at it ([`Plan::rest_after`]). Which effect
/// lines fire is the replay's answer — the world's own journal for an
/// objective's bundle and an entry deed's, `fired` for a trigger the path
/// performs as no deed — so a checkpoint behind a gate the path never opens
/// reigns nowhere.
pub(super) fn wipe_seats(
    plan: &Plan<'_>,
    flow: &crate::compiler::flow::Flow<'_>,
    path: &crate::compiler::flow::Playthrough,
    steps: &[Step],
    fired: &BTreeSet<String>,
) -> Vec<(usize, [i32; 3])> {
    // The `set-checkpoint` lines by pointer, and each trigger's own, in
    // document order.
    let mut line_sets: BTreeMap<String, usize> = BTreeMap::new();
    let mut trigger_sets: BTreeMap<&str, Vec<(String, usize)>> = BTreeMap::new();
    for_each_gate_effect(plan.campaign, &mut |site, e| {
        if let Some((anchor, on_respawn)) = e.set_checkpoint()
            && let Some(c) = plan.checkpoint_for(anchor.as_str(), on_respawn)
        {
            line_sets.insert(site.path.clone(), c.index);
            if let EffectRoot::Trigger(t) = site.root {
                trigger_sets
                    .entry(t.id.as_str())
                    .or_default()
                    .push((site.path.clone(), c.index));
            }
        }
    });
    let journal = flow.journal(path);
    let deed_fired: BTreeMap<&str, &Vec<String>> = journal
        .iter()
        .flat_map(|j| j.deeds.iter())
        .map(|(act, f)| (act.as_str(), f))
        .collect();
    let of_objective: BTreeMap<&str, &Vec<String>> = journal
        .iter()
        .map(|j| (j.objective.as_str(), &j.fired_in_order))
        .collect();
    let rests: Vec<(usize, usize)> = plan
        .bonfires()
        .filter_map(|b| Some((plan.rest_after(steps, b)?, b.index)))
        .collect();
    let last_set = |lines: &[String]| lines.iter().rev().find_map(|l| line_sets.get(l)).copied();
    let entry = plan.campaign_start().map(|(_, p)| p).unwrap_or([0; 3]);
    let mut reigns: Option<usize> = None;
    let mut out = Vec::new();
    for (k, step) in steps.iter().enumerate() {
        if matches!(step, Step::Wipe { .. }) {
            let seat = reigns
                .and_then(|i| plan.checkpoints.iter().find(|c| c.index == i))
                .map_or(entry, |c| match plan.seats {
                    Some(_) => plan.seat(c),
                    // Read before the world is assembled (the document arms):
                    // no seat is derived yet, and none is exported from there.
                    None => c.at,
                });
            out.push((k, seat));
        }
        if let Step::TalkTo {
            npc_id, command, ..
        } = step
            && let Some(o) = plan
                .npcs
                .iter()
                .find(|n| n.npc_id == *npc_id)
                .and_then(|n| {
                    n.options
                        .iter()
                        .find(|o| command.ends_with(&format!(" set {}", o.n)))
                })
            && let Some((anchor, on_respawn)) = o.sets_checkpoints.last()
            && let Some(c) = plan.checkpoint_for(anchor, on_respawn)
        {
            reigns = Some(c.index);
        }
        let act = match step {
            Step::Mock { act, .. } => Some(act.as_str()),
            s => s.trigger(),
        };
        if let Some(act) = act {
            let set = match deed_fired.get(act) {
                Some(lines) => last_set(lines),
                None => trigger_sets.get(act).and_then(|own| {
                    own.iter()
                        .rev()
                        .find(|(p, _)| fired.contains(p))
                        .map(|(_, i)| *i)
                }),
            };
            reigns = set.or(reigns);
        }
        if let Some(lines) = step.objective().and_then(|o| of_objective.get(o)) {
            reigns = last_set(lines).or(reigns);
        }
        if let Some((_, b)) = rests.iter().rev().find(|(at, _)| *at == k) {
            reigns = Some(*b);
        }
    }
    out
}
