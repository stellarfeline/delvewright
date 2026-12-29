use super::*;

use crate::compiler::creator::FREE_TAG;
use crate::compiler::watching::{
    WATCH_FN, WATCH_TAG, WatchBinding, Watcher, pitch, x_rotation_range, y_rotation_range,
};
use delvewright_dsl::metrics::PLAYER_EYE_HEIGHT;

/// The tolerance, in degrees, a generated PackTest reads a body's yaw within.
const YAW_TOLERANCE: f64 = 1.0;

/// The tolerance, in degrees, a generated PackTest reads a body's pitch within.
const PITCH_TOLERANCE: f64 = 1.0;

/// The pitch steps' horizontal offset and rise, in blocks: two out and one up,
/// halved into a short watch's reach (`within / 2`).
fn pitch_geometry(within: u32) -> (f64, f64) {
    let half = f64::from(within) / 2.0;
    (half.min(2.0), half.min(1.0))
}

/// The height the wiring check lifts the body's feet to, up its own column:
/// above the overworld's build limit (320), where no campaign's content stands.
const WIRING_Y: i32 = 400;

/// spec-0101 §5.3: per watching body, `watch_<class>_<id>` — the body is
/// summoned through its own entrance, the template's dummy stands on the
/// drawable cell whose bearing differs most from the body's home facing, and
/// `watch_tick` turns the body to face it (`y_rotation` within ±1° of the game's
/// bearing); with the dummy moved beyond `within`, a second `watch_tick` leaves
/// the yaw where it was. A class watch first shows the dummy drawing nothing
/// until it wears the class. Per watching body with a walk,
/// `watch_yield_<class>_<id>`: each walk's start removes the live-watch tag and
/// its arrival tick restores it.
///
/// **The root `tick` reaches the watch.** The turn at the recorded cell is taken
/// by `watch_tick` itself, because one real `tick` with a player standing on a
/// content cell runs the content: on the gallery the bearer's cell is inside
/// `trigger/glimpse-the-marshal`'s approach, which starts a cutscene — every
/// player `dw_cutscene`, so the watch rightly draws nobody, and a one-shot
/// trigger and a cutscene fired into the shared batch. So the wiring is read
/// apart from the content: the body, put back at its home facing, and the
/// dummy are moved up their own columns until the body stands at y =
/// [`WIRING_Y`], above the build limit where no campaign's content stands,
/// keeping the recorded geometry, and one real `tick` must turn the body to the
/// same bearing. Dropping the `tick` line that
/// calls `watch_tick` reds that assertion and nothing else.
///
/// **Every other player is out of the watch for the template's length.** `@p`
/// is the nearest player, and the suite runs as one batch: a sibling's dummy
/// left standing nearer the body would be the one it turns to. Each template
/// tags every other player `dw_cutscene` — the exclusion the watch line carries —
/// and clears exactly the tags it added before its assertions. `#cs_live` is
/// held at 1 across the same lines, so the real `tick` does not repair the
/// players it hid as stranded cutscene viewers, and is put back after; the dummy
/// wears `dw_joined` (the real tick does not first-join it) and, for the real
/// tick only, the free camera's `dw_free` (the boundary does not return it from
/// above the map). Each template is one atomic function, so no sibling observes
/// any of it.
///
/// **The gaze is eye to eye.** Two pitch steps place the dummy by the body's
/// own eye point (`anchored eyes positioned ^ ^ ^`, the game's
/// `Entity.getEyeHeight()` for that body, whatever its species, pose or
/// scale): `h` blocks out with its eyes level with the body's (its feet
/// [`PLAYER_EYE_HEIGHT`] below), where `watch_tick` must leave a pitch of 0
/// (±1°); then one rise higher, where it must be the game's `-atan2(rise, h)`.
/// A look from the body's feet reads `-atan2(eye height, h)` instead — about
/// -39° for a human-scale body two blocks out.
///
/// A watcher the drawability proof found no observable cell for (`unobservable`
/// in the binding line) gets no turn template: a turn smaller than the
/// observable margin is not a turn a test could tell from none.
pub(super) fn emit_watch_packtests(
    plan: &Plan,
    out: &mut BuildOutput,
    moves: &[crate::compiler::nav::MovePlan],
    actor_moves: &[crate::compiler::nav::ActorMovePlan],
    binding: &WatchBinding,
) {
    let ns = &plan.namespace;
    for (k, r) in binding.records.iter().enumerate() {
        let w = &r.watcher;
        let name = template_stem(w);
        if let Some((cell, yaw)) = r.test {
            let b = turn_template(plan, w, k, cell, yaw);
            out.insert(
                format!("packtest-datapack/data/{ns}/test/watch_{name}.mcfunction"),
                lines(&b).into_bytes(),
            );
        }
        if let Some(b) = yield_template(plan, w, k, moves, actor_moves) {
            out.insert(
                format!("packtest-datapack/data/{ns}/test/watch_yield_{name}.mcfunction"),
                lines(&b).into_bytes(),
            );
        }
    }
}

/// `npc_<safe>` / `actor_<safe>`: the body's class and local id, so an npc and
/// an actor that share a local name never share a template.
fn template_stem(w: &Watcher) -> String {
    format!("{}_{}", w.class, plan::safe_local(&w.id))
}

/// The lines that summon the body fresh, through its own entrance: an npc by
/// the world-init summon (or its `spawn_npc_<id>` when `deferred`), a puppet by
/// its `spawn_actor_<id>`.
fn summon_body(plan: &Plan, w: &Watcher) -> Vec<String> {
    let ns = &plan.namespace;
    let mut b = Vec::new();
    match w.class {
        "npc" => {
            b.extend(settled_setup(ns));
            // Clear every planned NPC tag before re-running the unguarded
            // `setup_finish`, or a duplicated body would stand beside this one.
            for n in &plan.npcs {
                b.push(format!("kill @e[tag={}]", n.tag));
            }
            b.push(format!("function {ns}:setup_finish"));
            if npc_is_deferred(plan.campaign, &w.id) {
                b.push(format!("function {ns}:{}", spawn_npc_fn(&w.id)));
            }
        }
        _ => {
            let safe = plan::safe_local(&w.id);
            b.push(format!("kill @e[tag=dw_actor_{safe}]"));
            b.push(format!("function {ns}:spawn_actor_{safe}"));
        }
    }
    b
}

/// The lines that put the body back as its entrance leaves it, so a template
/// leaves no residue of its own behind.
fn restore_body(plan: &Plan, w: &Watcher) -> Vec<String> {
    let ns = &plan.namespace;
    match w.class {
        "npc" => {
            let mut b: Vec<String> = plan
                .npcs
                .iter()
                .map(|n| format!("kill @e[tag={}]", n.tag))
                .collect();
            b.push(format!("function {ns}:setup_finish"));
            b
        }
        _ => vec![format!("kill @e[tag=dw_actor_{}]", plan::safe_local(&w.id))],
    }
}

/// The lines that stand the body fresh at its home facing again, without
/// re-running `setup`: [`restore_body`], then the entrance a deferred NPC or a
/// puppet owes.
fn resummon_body(plan: &Plan, w: &Watcher) -> Vec<String> {
    let ns = &plan.namespace;
    let mut b = restore_body(plan, w);
    match w.class {
        "npc" => {
            if npc_is_deferred(plan.campaign, &w.id) {
                b.push(format!("function {ns}:{}", spawn_npc_fn(&w.id)));
            }
        }
        _ => b.push(format!(
            "function {ns}:spawn_actor_{}",
            plan::safe_local(&w.id)
        )),
    }
    b
}

/// Count the bodies the watcher's selector matches facing `yaw` ± the
/// template tolerance into `holder`.
fn facing_count(w: &Watcher, yaw: f64, holder: &str) -> String {
    format!(
        "execute store result score {holder} dw.sys if entity @e[{},y_rotation={}]",
        w.selector,
        y_rotation_range(yaw, YAW_TOLERANCE)
    )
}

fn turn_template(plan: &Plan, w: &Watcher, k: usize, cell: [i32; 3], yaw: f64) -> Vec<String> {
    let ns = &plan.namespace;
    let me = format!("dw_wt_{k}");
    let hid = format!("dw_wh_{k}");
    let stand = crate::compiler::nav::cell_center(cell);
    let classed = w
        .class_tag
        .as_ref()
        .map(|t| format!(" wearing `{t}`"))
        .unwrap_or_default();
    let mut b = packtest_header(&format!(
        "{}: `{}` watches — it turns to face a player{classed} within {} block(s) at [{}, {}, {}] \
         (yaw {:.2}, home {:.2}), holds that facing once the player is out of reach, and the \
         root tick reaches the watch",
        artifact_title(plan.campaign),
        w.id,
        w.within,
        cell[0],
        cell[1],
        cell[2],
        yaw,
        w.home_yaw
    ));
    b.push(format!("tag @s add {me}"));
    b.extend(summon_body(plan, w));
    // Every other player out of the watch, and the cutscene repair held off them.
    b.push(format!("tag @a[tag=!{me},tag=!dw_cutscene] add {hid}"));
    b.push(format!("tag @a[tag={hid}] add dw_cutscene"));
    b.push("tag @s remove dw_cutscene".to_string());
    // The dummy is placed, never first-joined: the real tick must not move it.
    b.push("tag @s add dw_joined".to_string());
    if let Some(t) = &w.class_tag {
        b.push(format!("tag @s remove {t}"));
    }
    b.push(format!(
        "tp @s {} {} {}",
        fmt_f64(stand[0]),
        fmt_f64(stand[1]),
        fmt_f64(stand[2])
    ));
    // 1. the body stands at its home facing before any watch runs
    b.push(facing_count(w, w.home_yaw, &format!("#wh_{k}")));
    // 2. a class watch draws nothing from a player without the class
    if let Some(t) = &w.class_tag {
        b.push(format!("function {ns}:{WATCH_FN}"));
        b.push(facing_count(w, w.home_yaw, &format!("#wc_{k}")));
        b.push(format!("tag @s add {t}"));
    }
    // 3. the watch turns the body to face the dummy on the recorded cell
    b.push(format!("function {ns}:{WATCH_FN}"));
    b.push(facing_count(w, yaw, &format!("#wt_{k}")));
    // 4. out of reach, the body keeps its last facing
    b.push(format!(
        "tp @s {} {} {}",
        fmt_f64(stand[0]),
        fmt_f64(stand[1] + f64::from(w.within) + 3.0),
        fmt_f64(stand[2])
    ));
    b.push(format!("function {ns}:{WATCH_FN}"));
    b.push(facing_count(w, yaw, &format!("#wk_{k}")));
    // 4b. the gaze is eye to eye: level eyes read 0, one rise higher reads
    //     the game's -atan2(rise, h)
    let (h, rise) = pitch_geometry(w.within);
    for (step, dy) in [("wpl", 0.0), ("wpu", rise)] {
        b.push(format!(
            "execute as @e[{},limit=1] at @s anchored eyes positioned ^ ^ ^ run tp @a[tag={me},limit=1] ~{} ~{} ~",
            w.selector,
            fmt_f64(h),
            fmt_f64(dy - PLAYER_EYE_HEIGHT)
        ));
        b.push(format!("function {ns}:{WATCH_FN}"));
        b.push(format!(
            "execute store result score #{step}_{k} dw.sys if entity @e[{},x_rotation={}]",
            w.selector,
            x_rotation_range(pitch(dy, h), PITCH_TOLERANCE)
        ));
    }
    // 5. the root `tick` reaches the watch: the body put back home and lifted
    //    with the dummy to WIRING_Y in the same geometry, one real tick
    b.extend(resummon_body(plan, w));
    let lift = f64::from(WIRING_Y - w.cell[1]);
    b.push(format!(
        "tp @e[{}] {} {} {}",
        w.selector,
        fmt_f64(w.feet[0]),
        fmt_f64(w.feet[1] + lift),
        fmt_f64(w.feet[2])
    ));
    b.push(format!(
        "tp @s {} {} {}",
        fmt_f64(stand[0]),
        fmt_f64(stand[1] + lift),
        fmt_f64(stand[2])
    ));
    b.push(format!(
        "execute store result score #wcl_{k} dw.sys run scoreboard players get #cs_live dw.sys"
    ));
    b.push("scoreboard players set #cs_live dw.sys 1".to_string());
    b.push(format!("tag @s add {FREE_TAG}"));
    // The shield covers this template's own dummy alone: every other player
    // wears `dw_cutscene` for the template's length (above), which every
    // harmful content line already excludes, and a write to a sibling's dummy
    // is what makes a template depend on the batch's interleaving.
    b.push("effect give @s minecraft:resistance 1 4 true".to_string());
    b.push(format!("function {ns}:tick"));
    b.push("effect clear @s minecraft:resistance".to_string());
    b.push(format!("tag @s remove {FREE_TAG}"));
    b.push(format!(
        "scoreboard players operation #cs_live dw.sys = #wcl_{k} dw.sys"
    ));
    b.push(facing_count(w, yaw, &format!("#wr_{k}")));
    // Put back everything this template changed before anything is asserted.
    b.push(format!("tag @a[tag={hid}] remove dw_cutscene"));
    b.push(format!("tag @a[tag={hid}] remove {hid}"));
    if let Some(t) = &w.class_tag {
        b.push(format!("tag @s remove {t}"));
    }
    b.extend(restore_body(plan, w));
    b.push(format!("assert score #wh_{k} dw.sys matches 1"));
    if w.class_tag.is_some() {
        b.push(format!("assert score #wc_{k} dw.sys matches 1"));
    }
    b.push(format!("assert score #wt_{k} dw.sys matches 1"));
    b.push(format!("assert score #wk_{k} dw.sys matches 1"));
    b.push(format!("assert score #wpl_{k} dw.sys matches 1"));
    b.push(format!("assert score #wpu_{k} dw.sys matches 1"));
    b.push(format!("assert score #wr_{k} dw.sys matches 1"));
    b
}

/// Whether a walk's arrival bundle leaves `body` watching in the tick it fires:
/// `true` where nothing in it touches the watch, else its last word (a turn, or
/// a facing that is no watch, ends it; a facing that is a watch gives it back;
/// a walk of its own yields it), and `None` where a word stands behind a gate
/// and none after it settles the matter.
fn arrival_watch(on_arrive: &[QuestEffect], body: &str) -> Option<bool> {
    let mut words = Vec::new();
    watch_words(on_arrive, body, false, &mut words);
    // Past the last ungated word, a gated one that says the same changes nothing.
    let from = words.iter().rposition(|(gated, _)| !gated);
    let settled = from.is_none_or(|i| words[i].1);
    words[from.map_or(0, |i| i + 1)..]
        .iter()
        .all(|(_, w)| *w == settled)
        .then_some(settled)
}

/// Every word `effs` says of `body`'s watch in the tick they fire, in order, as
/// `(behind a gate, still watching)`. A sequence's steps at tick 0 run in the
/// same tick, a `run`'s reading is what its function does there; every other
/// bundle an effect holds runs later.
fn watch_words(effs: &[QuestEffect], body: &str, gated: bool, out: &mut Vec<(bool, bool)>) {
    for e in effs {
        let gated = gated || e.when.is_some();
        let addressed = || e.bodies().iter().any(|k| k.id() == body);
        match &e.verb {
            Verb::Face { to } if addressed() => {
                out.push((gated, matches!(to, delvewright_dsl::FaceTo::Watch(_))));
            }
            Verb::Turn { .. } if addressed() => out.push((gated, false)),
            Verb::MoveNpc { npc, .. } if npc.as_str() == body => out.push((gated, false)),
            Verb::MoveActor { actor, .. } if actor.as_str() == body => out.push((gated, false)),
            Verb::Sequence { steps } => {
                for st in steps.iter().filter(|st| st.at_ticks == 0) {
                    watch_words(&st.effects, body, gated, out);
                }
            }
            Verb::Run { read, .. } => watch_words(read, body, gated, out),
            _ => {}
        }
    }
}

fn yield_template(
    plan: &Plan,
    w: &Watcher,
    k: usize,
    moves: &[crate::compiler::nav::MovePlan],
    actor_moves: &[crate::compiler::nav::ActorMovePlan],
) -> Option<Vec<String>> {
    let ns = &plan.namespace;
    let safe = plan::safe_local(&w.id);
    // (start function, latch, walker, mark, bare, waypoints, claim)
    #[allow(clippy::type_complexity)]
    let mut legs: Vec<(
        String,
        String,
        Walker,
        &delvewright_dsl::Mark,
        String,
        &[[f64; 3]],
        Vec<String>,
    )> = Vec::new();
    match w.class {
        "npc" => {
            let guarded = supersedable_walkers(moves.iter().map(|m| m.npc.as_str()));
            for m in moves.iter().filter(|m| m.npc == w.id) {
                let bare = movenpc_bare(&m.npc, &m.to, &m.gate_key);
                let claim = walk_claim(Walker::Npc, &bare, &safe, guarded.contains(m.npc.as_str()));
                legs.push((
                    movenpc_fn(&m.npc, &m.to, &m.gate_key),
                    format!("#mrun_{bare}"),
                    Walker::Npc,
                    &m.to,
                    bare,
                    &m.waypoints,
                    claim,
                ));
            }
        }
        _ => {
            let guarded = supersedable_walkers(actor_moves.iter().map(|m| m.actor.as_str()));
            for m in actor_moves.iter().filter(|m| m.actor == w.id) {
                let bare = moveactor_bare(&m.actor, &m.to, &m.gate_key);
                let claim = walk_claim(
                    Walker::Actor,
                    &bare,
                    &safe,
                    guarded.contains(m.actor.as_str()),
                );
                legs.push((
                    moveactor_fn(&m.actor, &m.to, &m.gate_key),
                    format!("#arun_{bare}"),
                    Walker::Actor,
                    &m.to,
                    bare,
                    &m.waypoints,
                    claim,
                ));
            }
        }
    }
    if legs.is_empty() {
        return None;
    }
    let mut body = summon_body(plan, w);
    let mut asserts = Vec::new();
    // The legs whose own arrival takes the body away: read the tick before
    // arrival, where the walk still holds the watch ([`fast_forward_walk`]).
    let mut taken = Vec::new();
    // The legs whose arrival bundle turns the body from its watch, and those
    // whose bundle does so only behind a gate.
    let mut turned = Vec::new();
    let mut gated = Vec::new();
    let n = legs.len();
    for (i, (start, latch, walker, mark, bare, waypoints, claim)) in legs.into_iter().enumerate() {
        // A latch a sibling left armed would refuse the start.
        body.push(format!("scoreboard players set {latch} dw.sys 0"));
        body.extend(claim);
        body.push(format!("function {ns}:{start}"));
        body.push(format!(
            "execute store result score #wya_{k}_{i} dw.sys if entity @e[{},tag={WATCH_TAG}]",
            w.selector
        ));
        let (drive, reached) = fast_forward_walk(plan, walker, &w.id, mark, &bare, waypoints);
        body.extend(drive);
        asserts.push(format!("assert score #wya_{k}_{i} dw.sys matches 0"));
        match reached {
            Reached::Arrival => {
                // The arrival bundle runs in the arrival tick, after the
                // restore, and may itself say what the body does next.
                let on_arrive = walk_on_arrive(plan.campaign, walker, &w.id, mark);
                let left = arrival_watch(on_arrive, &w.id);
                match left {
                    Some(true) => {}
                    Some(false) => turned.push(i.to_string()),
                    None => gated.push(i.to_string()),
                }
                if let Some(watches) = left {
                    body.push(format!(
                        "execute store result score #wyp_{k}_{i} dw.sys if entity @e[{},tag={WATCH_TAG}]",
                        w.selector
                    ));
                    asserts.push(format!(
                        "assert score #wyp_{k}_{i} dw.sys matches {}",
                        i32::from(watches)
                    ));
                }
            }
            Reached::BeforeArrival(_) => {
                taken.push(i.to_string());
                body.push(format!(
                    "execute store result score #wyl_{k}_{i} dw.sys if entity @e[{}]",
                    w.selector
                ));
                body.push(format!(
                    "execute store result score #wyh_{k}_{i} dw.sys if entity @e[{},tag={WATCH_TAG}]",
                    w.selector
                ));
                asserts.push(format!("assert score #wyl_{k}_{i} dw.sys matches 1"));
                asserts.push(format!("assert score #wyh_{k}_{i} dw.sys matches 0"));
            }
        }
    }
    let mut title = format!(
        "{}: `{}` yields its watch to each of its {n} walk(s) — the start removes `{WATCH_TAG}`, \
         the arrival tick restores it",
        artifact_title(plan.campaign),
        w.id,
    );
    if !taken.is_empty() {
        title.push_str(&format!(
            "; walk(s) {} take the body away on arrival, so each is read on the tick before, \
             still yielded",
            taken.join(", ")
        ));
    }
    if !turned.is_empty() {
        title.push_str(&format!(
            "; walk(s) {} turn the body from its watch on arrival, so none is read after it",
            turned.join(", ")
        ));
    }
    if !gated.is_empty() {
        title.push_str(&format!(
            "; walk(s) {} may turn it on arrival, behind a gate, so what the arrival leaves is \
             not judged",
            gated.join(", ")
        ));
    }
    let mut b = packtest_header(&title);
    b.append(&mut body);
    b.extend(restore_body(plan, w));
    b.extend(asserts);
    Some(b)
}
