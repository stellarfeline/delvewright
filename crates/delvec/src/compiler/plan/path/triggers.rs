//! The triggers the forced walk performs, and the steps at which beats fire.

use super::*;

/// **The environment triggers a path performs, and where** — keyed by the index
/// (into `path.steps`) of the objective step each is performed in front of.
///
/// A trigger is a party action nothing on the quest DAG orders, and the proofs
/// credit two things it does: the way it opens (the region-write model) and the
/// flags it sets (the flow replay). A path that is credited with either owes the
/// act that produces it, or the bot walks up to a wall the proof called open. So
/// a path performs:
///
/// * every trigger whose bundle **opens a way** — an `open-gate` or an
///   `open-way`, the two verbs whose one meaning is that a threshold stands open
///   ([`opens_a_way`]) — at the first step where its flag gate holds
///   (`requires_flags` held, no `forbids_flags` set) and the party is in the area
///   its target stands in; and
/// * every trigger that pays a **flag debt** ([`crate::compiler::flow::Flow::act_debts`]),
///   at that same first point if it comes no later than the step that reads the
///   flag and the press gives it there, otherwise at the first point where the
///   press does, or immediately in front of the reader — and, for a repeatable
///   trigger, **again** in front of each later reader of a flag no press before
///   it gave: what a press does is judged at the state it is made in; and
/// * every other act that pays a flag debt, by a `mock` step ([`acts_owed`]).
///
/// A `clear-region` is a general region write (a lift's car, a collapsing floor),
/// not a threshold, so it does not make a trigger performed by itself: pressing
/// every lever in a room is not what a player does. It is credited when the path
/// performs its trigger for one of the two reasons above, and otherwise not at
/// all.
///
/// A trigger performed for the way it opens alone is performed only where
/// performing it opens that way: the guaranteed replay fires its opening line
/// there ([`opening_performed`]). One whose opening waits on what this path
/// does not do — a count other presses make, a value the replay cannot name —
/// opens nothing the proofs credit, so nothing on the path needs it, and it is
/// not performed at all.
///
/// A trigger whose gate never holds on this path, or whose target never shares
/// an area with a step of it, is not performed — and then nothing it opens is
/// credited ([`collect_region_events`]), which is the direction that can only
/// turn a proof red. Numeric gates (`requires_state`) are not evaluated here: a
/// trigger performed while one does not hold never broadcasts its marker, and
/// the step fails where it stands rather than further on.
#[allow(clippy::too_many_arguments)]
pub(super) fn path_triggers(
    campaign: &Campaign,
    areas: &[AreaPlacement],
    anchors: &AnchorTable,
    flow: &crate::compiler::flow::Flow<'_>,
    path: &crate::compiler::flow::Playthrough,
    flags_at: &[BTreeSet<String>],
    begun: &BTreeSet<String>,
    short: &mut ShortSink,
) -> Result<BTreeMap<usize, Vec<Step>>, PlanError> {
    let mut out: BTreeMap<usize, Vec<Step>> = BTreeMap::new();
    if path.steps.is_empty() {
        return Ok(out);
    }
    // The triggers scheduled for the way they open and nothing else: once
    // each, no flag debt, no entry deed.
    let mut for_the_way: BTreeSet<String> = BTreeSet::new();
    // Which triggers open a way: the SAME walk the region-write model credits
    // them from, so the two cannot disagree about what a trigger's bundle holds.
    let mut opens: BTreeSet<&str> = BTreeSet::new();
    for_each_gate_effect(campaign, &mut |site, e| {
        if let EffectRoot::Trigger(t) = site.root
            && opens_a_way(campaign, e)
        {
            opens.insert(t.id.as_str());
        }
    });
    let debts = flow.act_debts(path);
    let area_of = |si: usize| -> &str {
        let qid = path.steps[si].quest.as_str();
        campaign
            .quest_plan
            .content
            .quests
            .iter()
            .find(|q| q.id.as_str() == qid)
            .map(|q| q.area.as_str())
            .unwrap_or("")
    };
    // A story world's entry deeds (spec-0108 §4.3): each elective trigger the
    // world performs, in front of the step its run performed it at.
    let deed_at: BTreeMap<&str, usize> = path
        .story
        .iter()
        .flat_map(|ctx| ctx.deeds.iter())
        .map(|(i, act)| (act.as_str(), *i))
        .collect();
    for t in &campaign.quests.content.triggers {
        // spec-0145 §5.3: a consequence fires by itself; nobody performs it.
        if flow.is_consequence(t.id.as_str()) {
            continue;
        }
        let deed = deed_at.get(t.id.as_str()).copied();
        // spec-0153 §2: a wipe is performed where its world's run performed it
        // and nowhere else — never for the way its bundle opens — wherever the
        // party stands. Its seat is the path's own to derive
        // ([`super::wipe::wipe_seats`]).
        if t.on == delvewright_dsl::TriggerOn::Wipe {
            if let Some(si) = deed {
                out.entry(si).or_default().push(Step::Wipe {
                    trigger_id: t.id.as_str().to_string(),
                    seat: [0; 3],
                });
            }
            continue;
        }
        let owed: Vec<&crate::compiler::flow::ActDebt> =
            debts.iter().filter(|d| d.act == t.id.as_str()).collect();
        let reader = owed.first().map(|d| d.step).or(deed);
        if reader.is_none() && !opens.contains(t.id.as_str()) {
            continue;
        }
        // The flags this trigger's own bundle sets. The journal credits a
        // trigger-paid flag as held from the step it is owed at, so a trigger
        // that stands itself down with the flag it pays — a hit count that
        // forbids its own completion flag (spec-0082 §3.3) — would read as
        // forbidden before it was ever performed. Its own flags are not yet
        // held when the path decides to perform it.
        let mut own: BTreeSet<&str> = BTreeSet::new();
        for e in &t.effects {
            e.visit_deep(&mut |x| {
                if let delvewright_dsl::Verb::SetFlag { flag, .. } = &x.verb {
                    own.insert(flag.as_str());
                }
            });
        }
        // spec-0117 §5.3: a trigger that `serves` an objective is performable
        // only while that objective is pending on this walk — at or before the
        // step that completes it; on a walk that never completes it, never.
        let served_until: Option<Option<usize>> = match &t.serves {
            Some(delvewright_dsl::Serves::Objective(o)) => Some(
                path.steps
                    .iter()
                    .position(|st| st.objective.as_str() == o.as_str()),
            ),
            _ => None,
        };
        let enabled = |si: usize| {
            let held = &flags_at[si];
            let serving = match served_until {
                None => true,
                Some(Some(done)) => si <= done,
                Some(None) => false,
            };
            serving
                && t.gate()
                    .to_act(delvewright_dsl::Conditions::of(campaign))
                    .requires_flags()
                    .iter()
                    .all(|f| held.contains(f.as_str()))
                && !t
                    .gate()
                    .to_act(delvewright_dsl::Conditions::of(campaign))
                    .forbids_flags()
                    .iter()
                    .any(|f| held.contains(f.as_str()) && !own.contains(f.as_str()))
        };
        // Where the target stands when the party is at step `si`: the area the
        // emitter summoned its body in, the NPC's body at this beat, or the
        // struck assembly's mark (spec-0082).
        // An assembly stands only from the path step whose completion bundle
        // spawns it: struck before then, there is nothing there to strike.
        let spawned_at: Option<usize> = t.on.assembly_target().and_then(|a| {
            path.steps.iter().position(|st| {
                let Some(q) = campaign
                    .quests
                    .content
                    .quests
                    .iter()
                    .find(|q| q.id.as_str() == st.quest)
                else {
                    return false;
                };
                let mut spawns = false;
                let mut look = |effs: &[QuestEffect]| {
                    for e in effs {
                        e.visit_deep(&mut |x| {
                            spawns |= matches!(&x.verb,
                                delvewright_dsl::Verb::SpawnAssembly { assembly } if assembly == a);
                        });
                    }
                };
                if let Some((_, effs)) = q
                    .on_objective_complete
                    .iter()
                    .find(|(k, _)| k.as_str() == st.objective.as_str())
                {
                    look(effs);
                }
                let last =
                    q.objectives.last().map(|o| o.id().as_str()) == Some(st.objective.as_str());
                if last {
                    look(&q.on_complete);
                }
                spawns
            })
        });
        let target = |si: usize| -> Option<(String, [i32; 3])> {
            if let Some(a) = t.on.assembly_target() {
                if !spawned_at.is_some_and(|s| s < si) {
                    return None;
                }
                let decl = campaign.quests.content.assembly_decl(a.as_str())?;
                let (area, cell) = anchors
                    .iter()
                    .find(|((_, n), _)| n == decl.at.anchor.as_str())
                    .map(|((a, _), r)| {
                        (
                            a.clone(),
                            match r {
                                ResolvedAnchor::Point { pos, .. } => *pos,
                                ResolvedAnchor::Gate { from, .. } => *from,
                            },
                        )
                    })?;
                // The mark: where the thing stands, the cell a party walks up to.
                // Whether its hitbox is within a strike of anywhere the party
                // can stand is `DW0937`'s question, asked of the box itself.
                return Some((area, decl.at.cell(cell)));
            }
            match t.on.npc_target() {
                Some(npc) => npc_beat_cell(
                    campaign,
                    anchors,
                    npc.as_str(),
                    path.steps[si].quest.as_str(),
                    area_of(si),
                    begun,
                    &flags_at[si],
                ),
                // spec-0145 §5.3: a `when` act is performed where its
                // condition puts a body — the box a census counts (a vehicle's
                // riders are placed by boarding, which no step performs), the
                // area of its first place — and anywhere where it names
                // neither: its step stands nowhere.
                None if t.on.when_condition().is_some() => when_target(campaign, areas, anchors, t),
                None => {
                    let at = t.at_anchor()?;
                    anchors
                        .iter()
                        .find(|((_, n), _)| n == at)
                        .map(|((a, _), r)| {
                            (
                                a.clone(),
                                match r {
                                    ResolvedAnchor::Point { pos, .. } => *pos,
                                    ResolvedAnchor::Gate { from, .. } => *from,
                                },
                            )
                        })
                }
            }
        };
        let last = reader.unwrap_or(path.steps.len() - 1);
        // A `when` act whose condition names no place, no census and no
        // block a member sets is done wherever the party stands.
        let anywhere = t.on.when_condition().is_some()
            && crate::compiler::condition::trigger_censuses(campaign, t).is_empty()
            && crate::compiler::condition::places_of(campaign, t.on.when_condition()).is_empty()
            && entry_anchor(campaign, t).is_none();
        let in_area = |si: usize| {
            enabled(si) && (anywhere || target(si).is_some_and(|(a, _)| a == area_of(si)))
        };
        // An entry deed is performed as late as its run performed it (spec-0108
        // §4.1): the latest step at or before it where the party shares the
        // target's area — never earlier, where a door the mainline opens later
        // may still stand between them.
        let gives = |si: usize, flag: &str| flow.press_gives(t.id.as_str(), flag, &flags_at[si]);
        let first = match deed {
            Some(_) => (0..=last).rev().find(|&si| in_area(si)),
            None => (0..=last).find(|&si| in_area(si)),
        };
        // A press made for a flag alone waits for the state it gives it in.
        let first = match owed.first() {
            Some(d) if deed.is_none() && !opens.contains(t.id.as_str()) => (0..=last)
                .find(|&si| in_area(si) && gives(si, &d.flag))
                .or(first),
            _ => first,
        };
        let Some(first) = first.or_else(|| reader.filter(|&r| enabled(r))) else {
            continue;
        };
        // What no press before it gave, a repeatable trigger's next press
        // gives, in front of the step that reads it.
        let mut presses: Vec<usize> = vec![first];
        if !t.once {
            for d in &owed {
                let paid = presses.iter().any(|&p| p <= d.step && gives(p, &d.flag));
                if !paid && !presses.contains(&d.step) && enabled(d.step) && gives(d.step, &d.flag)
                {
                    presses.push(d.step);
                }
            }
        }
        for (k, si) in presses.into_iter().enumerate() {
            // spec-0145 §5.3: a `when` act is performed by the step a `when`
            // objective exports — walk, hold and wait for the trigger's marker.
            if let Some(condition) = t.on.when_condition() {
                if !anywhere && target(si).is_none() {
                    continue;
                }
                // spec-0148 §7.2: the step the path performs is refused as a
                // `when` objective's is — two plates for one body, two values
                // that lapse — never skipped for a refusal nobody reads.
                let step = super::when_step(
                    campaign,
                    areas,
                    anchors,
                    super::WhenOf::Trigger(t.id.as_str().to_string()),
                    condition,
                    short,
                )?;
                let times = if deed.is_some() || k > 0 {
                    1
                } else {
                    fires_needed(campaign, t)
                };
                if reader.is_none() && times == 1 {
                    for_the_way.insert(t.id.as_str().to_string());
                }
                for _ in 0..times {
                    out.entry(si).or_default().push(step.clone());
                }
                continue;
            }
            let Some((_, pos)) = target(si) else { continue };
            // A count is N performances (spec-0082 §10): a repeatable trigger whose
            // way-opening or flag-paying effect waits on a datum the trigger itself
            // counts up is performed as often as the count needs. An entry deed is
            // performed once: one firing is the path a story world walks.
            let times = if deed.is_some() || k > 0 {
                1
            } else {
                fires_needed(campaign, t)
            };
            if reader.is_none() && times == 1 {
                for_the_way.insert(t.id.as_str().to_string());
            }
            for _ in 0..times {
                out.entry(si).or_default().push(Step::Trigger {
                    trigger_id: t.id.as_str().to_string(),
                    on: t.on.kind(),
                    anchor_id: t.at_anchor().map(str::to_string),
                    npc_id: t.on.npc_target().map(|n| n.as_str().to_string()),
                    assembly_id: t.on.assembly_target().map(|a| a.as_str().to_string()),
                    pos,
                    range: match t.on {
                        delvewright_dsl::TriggerOn::Approach { range }
                        | delvewright_dsl::TriggerOn::UseItem { range, .. } => Some(range),
                        _ => None,
                    },
                    stand: None,
                    held: false,
                    block: pressed_block(campaign, t.id.as_str()),
                    item: super::drive::use_item(t),
                });
            }
        }
    }
    let due = opening_performed(campaign, flow, path, out, &for_the_way);
    Ok(acts_owed(campaign, flow, path, due, &debts))
}

/// **The acts other than triggers a path performs to pay a flag**: `due` with
/// a `mock` step (spec-0108 §6.5) for every debt of `debts`
/// ([`crate::compiler::flow::Flow::act_debts`]) whose act is a purchase, a
/// trap's payload, a disarm or a shortcut's unlock — an act no step kind
/// drives, performed by running its own bundle function.
///
/// Each is performed once, at the first step at or before its reader where
/// its own gate holds in the guaranteed walk ([`Flow::walk_performing`]: what
/// the party holds, every trigger due there and every act already placed
/// performed) — in front of the triggers due at that step when its gate holds
/// before them, after them when only they open it — and at the reader where
/// it holds nowhere earlier, where the step then fails as the bot finds it
/// shut. It is asserted by the terms its own bundle changes there
/// ([`super::mock::change_terms`]); an act that changes nothing there is
/// exported as no step, and the reader's step fails where it stands. A story
/// world's path carries no such debt: its debt walk performs every other act
/// as an entry deed ([`super::mock::mocks_before`]).
///
/// [`Flow::walk_performing`]: crate::compiler::flow::Flow::walk_performing
fn acts_owed(
    campaign: &Campaign,
    flow: &crate::compiler::flow::Flow<'_>,
    path: &crate::compiler::flow::Playthrough,
    mut due: BTreeMap<usize, Vec<Step>>,
    debts: &[crate::compiler::flow::ActDebt],
) -> BTreeMap<usize, Vec<Step>> {
    let triggers: BTreeSet<&str> = campaign
        .quests
        .content
        .triggers
        .iter()
        .map(|t| t.id.as_str())
        .collect();
    // Each act owed, once, with its first reader, its kind and its function.
    let mut owed: Vec<(usize, &str, &'static str, String)> = Vec::new();
    for d in debts {
        if triggers.contains(d.act.as_str()) || owed.iter().any(|(_, a, _, _)| *a == d.act) {
            continue;
        }
        let Some(kind) = flow
            .electives()
            .iter()
            .find(|e| e.id == d.act)
            .map(|e| e.kind)
        else {
            continue;
        };
        let Some(function) = super::mock::mock_function(campaign, kind, &d.act) else {
            continue;
        };
        owed.push((d.step, d.act.as_str(), kind, function));
    }
    if owed.is_empty() {
        return due;
    }
    let mut placed: BTreeSet<&str> = BTreeSet::new();
    let mut walk = flow.walk_performing();
    for (si, step) in path.steps.iter().enumerate() {
        let here: Vec<Step> = due.remove(&si).unwrap_or_default();
        let mut front: Vec<Step> = Vec::new();
        let mut back: Vec<Step> = Vec::new();
        for ahead in [true, false] {
            if !ahead {
                for t in here.iter().filter_map(Step::trigger) {
                    walk.perform(t);
                }
            }
            for (reader, act, kind, function) in &owed {
                if placed.contains(act) || si > *reader {
                    continue;
                }
                let performing = walk.performing(act);
                let open = performing.performed_deed(act);
                if !open && !(si == *reader && !ahead) {
                    continue;
                }
                placed.insert(*act);
                let alone = walk.performed_alone(act);
                let (before, after) = super::mock::change_terms(campaign, &walk, &alone);
                if after.is_empty() {
                    continue;
                }
                if open {
                    walk = performing;
                }
                let mock = Step::Mock {
                    act: (*act).to_string(),
                    kind: (*kind).to_string(),
                    function: function.clone(),
                    before,
                    after,
                };
                if ahead {
                    front.push(mock);
                } else {
                    back.push(mock);
                }
            }
        }
        let all: Vec<Step> = front.into_iter().chain(here).chain(back).collect();
        if !all.is_empty() {
            due.insert(si, all);
        }
        walk.take(step);
    }
    due
}

/// **A trigger performed for its way opens it where it is performed**: `due`
/// with every trigger in `for_the_way` dropped whose opening line the
/// guaranteed replay does not fire at the step it is due in front of.
///
/// The replay is [`path_fired_lines`]'s, taken forward over the path: each due
/// trigger probed at the state the walk holds in front of its step, the kept
/// ones then performed, so a later trigger is judged against what the kept
/// ones did and never against a dropped one. A line the replay fires is the
/// only opening the region model credits ([`firing_of`]); a trigger whose
/// opening it does not fire is performed for a way the proofs keep shut, which
/// is a walk the path does not need. Dropping it credits less, never more —
/// its other lines become unforced, as for any trigger the path does not
/// perform.
fn opening_performed(
    campaign: &Campaign,
    flow: &crate::compiler::flow::Flow<'_>,
    path: &crate::compiler::flow::Playthrough,
    due: BTreeMap<usize, Vec<Step>>,
    for_the_way: &BTreeSet<String>,
) -> BTreeMap<usize, Vec<Step>> {
    if for_the_way.is_empty() {
        return due;
    }
    // Each trigger's effect list under its root pointer, and the pointers of
    // its opening lines — from the same two walks the replay and the region
    // model read, so the pointers agree.
    let mut roots: BTreeMap<&str, (String, &[QuestEffect])> = BTreeMap::new();
    for_each_effect_root(campaign, &mut |site, list| {
        if let EffectRoot::Trigger(t) = site.root {
            roots.insert(t.id.as_str(), (site.path.clone(), list));
        }
    });
    let mut openings: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for_each_gate_effect(campaign, &mut |site, e| {
        if let EffectRoot::Trigger(t) = site.root
            && opens_a_way(campaign, e)
        {
            openings
                .entry(t.id.as_str())
                .or_default()
                .push(site.path.clone());
        }
    });
    let mut out: BTreeMap<usize, Vec<Step>> = BTreeMap::new();
    let mut walk = flow.walk_performing();
    for (si, step) in path.steps.iter().enumerate() {
        for performed in due.get(&si).into_iter().flatten() {
            let Some(trigger_id) = performed.trigger() else {
                out.entry(si).or_default().push(performed.clone());
                continue;
            };
            if for_the_way.contains(trigger_id)
                && let Some((base, effs)) = roots.get(trigger_id)
            {
                let (fired, undecided) = walk.probe(trigger_id, effs, base);
                let opens = openings.get(trigger_id).is_some_and(|lines| {
                    lines
                        .iter()
                        .any(|l| fired.contains(l) && !undecided.contains(l))
                });
                if !opens {
                    continue;
                }
            }
            walk.perform(trigger_id);
            out.entry(si).or_default().push(performed.clone());
        }
        walk.take(step);
    }
    out
}

/// How many times a path performs `t` before the effect it is performed for
/// happens: 1, unless `t` is repeatable and an effect that opens a way or sets
/// a flag is gated on a datum `t`'s own bundle counts up ahead of it — a hit
/// count (spec-0082 §3.3). Then it is the largest [`count_needed`] over those
/// effects. A gate the count cannot open within 64 performances, or one that
/// reads anything the bundle does not count, is left at 1 — the path performs
/// the trigger and the step fails where it stands, the direction that can only
/// turn a proof red. A flag-paying effect whose gate a count does not open is
/// `super::drive`'s to schedule or refuse (`DW1080`).
fn fires_needed(campaign: &Campaign, t: &delvewright_dsl::EnvTrigger) -> usize {
    (0..t.effects.len())
        .filter(|&i| {
            let e = &t.effects[i];
            opens_a_way(campaign, e) || matches!(e.verb, delvewright_dsl::Verb::SetFlag { .. })
        })
        .filter_map(|i| count_needed(campaign, t, i))
        .fold(1, usize::max)
}

/// **The hit count that opens effect `i` of `t`** (spec-0082 §3.3): the least
/// `n` for which the declared initial of every datum `t.effects[i]`'s numeric
/// gate reads, plus `n` times the ungated `add-state` amounts `t`'s own bundle
/// writes to it ahead of the effect, satisfies every term of that gate. `None`
/// when `t` is `once`, the effect carries no numeric term, a term reads a datum
/// the bundle does not count ahead of it, or no `n` up to 64 opens it.
pub(super) fn count_needed(
    campaign: &Campaign,
    t: &delvewright_dsl::EnvTrigger,
    i: usize,
) -> Option<usize> {
    if t.once {
        return None;
    }
    let lowered = t
        .effects
        .get(i)?
        .gate()
        .to_act(delvewright_dsl::Conditions::of(campaign));
    let terms = lowered.requires_state();
    if terms.is_empty() {
        return None;
    }
    let mut counted: BTreeMap<&str, i64> = BTreeMap::new();
    for e in &t.effects[..i] {
        if let delvewright_dsl::Verb::AddState { state, amount } = &e.verb
            && e.when.is_none()
        {
            *counted.entry(state.as_str()).or_insert(0) += i64::from(*amount);
        }
    }
    let holds = |n: i64| {
        terms.iter().all(|c| {
            let Some(step) = counted.get(c.state.as_str()).copied() else {
                return false;
            };
            let Some(decl) = campaign.quests.content.state_decl(c.state.as_str()) else {
                return false;
            };
            let v = i64::from(decl.initial) + n * step;
            i32::try_from(v).is_ok_and(|v| c.holds(v))
        })
    };
    (1..=64).find(|n| holds(*n)).map(|n| n as usize)
}

/// Whether a critical path could ever perform this trigger — its bundle opens a
/// way or sets a flag, the only two things [`path_triggers`] performs a trigger
/// for; it is a `wipe`, which a story world performs whatever it does; it
/// hosts a **link** (a repeatable trigger carrying a `teleport`,
/// spec-0083 §3.1), which the route proof performs where a walk fails; or it is
/// pressed by hand and writes a datum, which a numeric gate may owe
/// (`super::drive`). The
/// emitter broadcasts a fired marker from exactly these, so every `trigger`
/// step has a line to pass on and no other trigger prints one.
pub(crate) fn trigger_may_be_performed(
    campaign: &Campaign,
    t: &delvewright_dsl::EnvTrigger,
) -> bool {
    fn carries(effs: &[QuestEffect]) -> bool {
        effs.iter().any(|e| {
            e.teleport().is_some()
                || matches!(&e.verb, delvewright_dsl::Verb::Sequence { steps }
                    if steps.iter().any(|s| carries(&s.effects)))
        })
    }
    if !t.once && carries(&t.effects) {
        return true;
    }
    // A wipe is a world whatever its bundle does (spec-0153 §2).
    if t.on == delvewright_dsl::TriggerOn::Wipe {
        return true;
    }
    // A press that moves a datum: a numeric gate may owe it (`DW0985`).
    if super::drive::pressable(t) && super::drive::writes_state_at_top(t) {
        return true;
    }
    fn deep(campaign: &Campaign, effs: &[QuestEffect]) -> bool {
        effs.iter().any(|e| {
            opens_a_way(campaign, e)
                || matches!(e.verb, delvewright_dsl::Verb::SetFlag { .. })
                || e.nested_effect_lists_labeled()
                    .into_iter()
                    .any(|(_, _, list)| deep(campaign, list))
        })
    }
    deep(campaign, &t.effects)
}

/// **Whether an effect may open a way on**: an `open-gate` or an `open-way`,
/// or a `run` whose function, run exactly once from its bundle, reaches a
/// line of the campaign's own functions that writes the world's blocks
/// (spec-0148 §4.2, [`Campaign::space_runs`]). Which cells such a line writes,
/// and whether it opens them, is read at the build: the region model credits
/// what it reads at the step the path performs the bundle, and nothing where
/// the path does not.
pub(crate) fn opens_a_way(campaign: &Campaign, e: &QuestEffect) -> bool {
    matches!(e.gate_region_write(), Some((_, false)))
        || e.way_write().is_some()
        || matches!(&e.verb, delvewright_dsl::Verb::Run { function, .. }
            if campaign.space_runs.contains(function.as_str()))
}

/// Where an NPC's body stands for the beat of quest `qid` — the cast ledger's
/// station for this beat when it has one, otherwise the stage-2 declaration —
/// as `(area, cell)`. The position half of the `talk-to` step's resolution,
/// without its refusals: those belong to the `talk-to` that owns the beat, and a
/// `strike-npc` trigger aimed at a body the ledger cannot place simply has no
/// target, so the path does not perform it.
pub(super) fn npc_beat_cell(
    campaign: &Campaign,
    anchors: &AnchorTable,
    npc: &str,
    qid: &str,
    area: &str,
    begun: &BTreeSet<String>,
    flags: &BTreeSet<String>,
) -> Option<(String, [i32; 3])> {
    let decl = campaign
        .npcs
        .content
        .npcs
        .iter()
        .find(|n| n.id.as_str() == npc)?;
    let home = decl.area.as_str();
    match crate::compiler::cast::station(campaign, npc, qid, begun, flags) {
        Some(crate::compiler::cast::Station::At(anchor, offset)) => {
            body_station(anchors, BodyScope::Beat { beat: area, home }, anchor)
                .place()
                .map(|(a, p)| (a.to_string(), delvewright_dsl::offset_cell(p, offset)))
        }
        Some(crate::compiler::cast::Station::Absent(_)) => None,
        None => anchors
            .get(&(home.to_string(), decl.anchor.as_str().to_string()))
            .map(|r| {
                let p = match r {
                    ResolvedAnchor::Point { pos, .. } => *pos,
                    ResolvedAnchor::Gate { from, .. } => *from,
                };
                (
                    home.to_string(),
                    delvewright_dsl::offset_cell(p, decl.offset),
                )
            }),
    }
}

/// The `critical_path` step index at which a quest's `on_complete` fires: its
/// last objective's step (max over the quest's objectives). `0` if the quest has
/// no positioned objective (degenerate; conservative — proves the whole path).
pub(crate) fn quest_complete_step(quest: &Quest, obj_step: &BTreeMap<String, usize>) -> usize {
    quest
        .objectives
        .iter()
        .filter_map(|o| obj_step.get(o.id().as_str()).copied())
        .max()
        .unwrap_or(0)
}

/// The block a trigger's act lands on inside its window, when no click box
/// stands over it then (spec-0117 §3a) — what a `trigger` step hands the
/// harness to right-click. `None` where the press lands on a box.
pub(super) fn pressed_block(campaign: &Campaign, trigger_id: &str) -> Option<String> {
    delvewright_dsl::press_site(campaign, trigger_id)
        .filter(|s| s.open_unboxed())
        .and_then(|s| s.prop.map(|p| p.block.clone()))
}

/// The `critical_path` step index of the `talk-to` objective that a dialogue tree
/// belongs to (its NPC's completing beat), rooting a dialogue-hosted
/// `set-checkpoint`. `0` if none is found (degenerate).
pub(in crate::compiler::plan) fn dialogue_fire_step(
    campaign: &Campaign,
    npc_id: &str,
    obj_step: &BTreeMap<String, usize>,
) -> usize {
    campaign
        .quests
        .content
        .quests
        .iter()
        .flat_map(|q| q.objectives.iter())
        .filter_map(|o| match o {
            Objective::TalkTo { id, npc, .. } if npc.as_str() == npc_id => {
                obj_step.get(id.as_str()).copied()
            }
            _ => None,
        })
        .min()
        .unwrap_or(0)
}

/// **Where a `when` trigger is performed** (spec-0145 §5.3): the area and
/// cell of the box its condition's first census counts — a vehicle's riders
/// excepted, whom only boarding places — or else of its first place, or else
/// of the first block a member sets (spec-0148 §7.2); `None` for a condition
/// that names none of them, which is performed wherever the party stands.
fn when_target(
    campaign: &Campaign,
    areas: &[AreaPlacement],
    anchors: &AnchorTable,
    t: &delvewright_dsl::EnvTrigger,
) -> Option<(String, [i32; 3])> {
    let centre = |(lo, hi): ([i32; 3], [i32; 3])| {
        [
            lo[0] + (hi[0] - lo[0]) / 2,
            lo[1],
            lo[2] + (hi[2] - lo[2]) / 2,
        ]
    };
    let area_of_anchor = |a: &str| {
        anchors
            .iter()
            .find(|((_, n), _)| n == a)
            .map(|((area, _), _)| area.clone())
    };
    if let Some((_, k)) = crate::compiler::condition::trigger_censuses(campaign, t).first() {
        if matches!(k.of, delvewright_dsl::CensusOf::Riders(_)) {
            return None;
        }
        let area = area_of_anchor(k.region.anchor.as_str())?;
        let b = crate::compiler::plan::zone_box_in(anchors, &k.region)?;
        return Some((area, centre(b)));
    }
    let Some(place) = crate::compiler::condition::places_of(campaign, t.on.when_condition())
        .into_iter()
        .next()
    else {
        // spec-0148 §7.2: a block a member sets puts a body at the block —
        // the area of its first entry atom, at its cell.
        let a = entry_anchor(campaign, t)?;
        return anchors.iter().find_map(|((area, n), r)| match r {
            ResolvedAnchor::Point { pos, .. } if *n == a => Some((area.clone(), *pos)),
            _ => None,
        });
    };
    let b = crate::compiler::authored::names::place_box(campaign, areas, anchors, &place).ok()?;
    let area = if place.starts_with("anchor/") {
        area_of_anchor(&place)?
    } else {
        place
    };
    Some((area, centre(b)))
}

/// The anchor of the first block a `when` trigger's condition waits on a
/// member to set (spec-0148 §7.2): an entry atom an act attains, in clause
/// order. `None` for a trigger of another kind, or a condition with none.
fn entry_anchor(campaign: &Campaign, t: &delvewright_dsl::EnvTrigger) -> Option<String> {
    let condition = t.on.when_condition()?;
    delvewright_dsl::Conditions::of(campaign)
        .get(condition)?
        .entries()
        .into_iter()
        .find(|e| e.act().is_some())
        .map(|e| e.anchor.clone())
}
