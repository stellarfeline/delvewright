//! A generated PackTest template whose drive takes every player's body runs
//! alone: in its own test environment, so its own batch, with no other test's
//! dummy on the server.
//!
//! PackTest batches the suite by test environment, up to fifty tests a batch,
//! every `# @dummy` test with its own dummy, all on one server. A campaign
//! function that moves or re-modes `@a` — a cutscene's start (`gamemode
//! spectator @a`) and its return (`tp @a <mark>`) — acts on every dummy in the
//! batch. A delve's party is one to four players; a batch is up to fifty. The
//! return stacks every live dummy on one cell, and vanilla's entity cramming
//! (`max_entity_cramming`, 24) kills them: measured on the gallery, 26 and 28
//! dummies stacked on the final cutscene's mark, 12–19 "was squished too much"
//! deaths per run; and a sibling (`creator_camera_in_a_block`) whose dummy,
//! taken into the scene and left at another test's position, no longer moved
//! on its own `tp @s`, so its stamp read that place.
//!
//! A function that **counts** the party — a scaling wave's spawn storing
//! `if entity @a[tag=!dw_cutscene]` as the party size (spec-0134 §4) — counts
//! every dummy in the batch, and how many stand at that tick depends on which
//! siblings have started and finished: the same template seated 3 bodies in
//! one run and 6 in another, and its counts failed by turns.
//!
//! A function that kills every entity of a kind the world holds (`kill
//! @e[type=minecraft:item]`, the campaign template's world baseline) kills
//! what a sibling spawned and is about to assert on.
//!
//! A template that **lets the server tick** (it `await`s) is acted on by those
//! ticks: whatever any drive put on the schedule runs in them, its own and a
//! sibling's, and what it ends by taking off the schedule
//! (`crate::compiler::handback`) would be a sibling's too.
//!
//! A batch of its own is not yet a server of its own. PackTest dismisses a
//! finished test's dummy only when it stands inside that test's own box; a
//! dummy a campaign function moved out of it (a party teleport, a cutscene's
//! return) or killed stays on the server for the rest of the suite, at the
//! place it was taken to. Each later `@a` reaches it: measured on the town
//! campaign, the dead dummies left at its gathering points by earlier batches
//! were each handed every party grant its drive issued, and their full
//! inventories dropped the stacks as item entities — 51–65 items with one
//! body on the server, ~1.7 thousand with 31, 2.7 thousand and rising with
//! 91, the tick rate falling with them. So a solo template's first command
//! dismisses every player on the server but its own dummy (`dummy @s leave`,
//! PackTest's own removal), and its `@a` is its party of one whatever ran
//! before it.
//!
//! The rule is read off the finished tree, so it reaches templates not yet
//! written: a template is **solo** when its body, or any function it dispatches
//! (transitively, `tick` and `schedule` included), holds a line that teleports,
//! re-modes or makes spectate a party-wide `@a`, stores a count of one, or
//! kills a world-wide `@e`, or when its own body `await`s. Each solo template gains
//! `# @environment <ns>:solo/<template>`, the environment
//! `test_environment/solo/<template>.json` (an empty `all_of`, the world as it
//! is), and [`dismissal`] as its first command. Every other template stays in
//! `minecraft:default`.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use crate::compiler::emit::CS_LIVE;

/// The binding: how many templates were examined and which were made solo,
/// each with the line that took the bodies.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SoloBinding {
    /// Generated PackTest templates examined.
    pub templates: usize,
    /// `(template, "<function>: <line>")` per solo template, in template order.
    pub solo: Vec<(String, String)>,
}

impl SoloBinding {
    /// The record written to `validation/packtest-solo.json`.
    pub fn to_json(&self) -> Value {
        json!({
            "templates": self.templates,
            "solo_count": self.solo.len(),
            "solo": self.solo.iter().map(|(t, w)| json!({"template": t, "takes": w})).collect::<Vec<_>>(),
        })
    }

    /// The build line.
    pub fn line(&self) -> String {
        format!(
            "packtest solo binding: {} of {} template(s) take every body or let the server tick, run in their own test environment and dismiss every other body at entry",
            self.solo.len(),
            self.templates
        )
    }
}

/// Whether an `@a` selector reaches every player: bare, or filtered by nothing
/// that narrows it to a named, counted, placed or tagged few.
fn party_wide(sel: &str) -> bool {
    unnarrowed("@a", sel)
}

/// Whether an `@e` selector reaches every entity of the kinds it names, in the
/// whole world: filtered by nothing that narrows it to a named, counted,
/// placed or tagged few (`type=` names a kind, not a few).
fn world_wide(sel: &str) -> bool {
    unnarrowed("@e", sel)
}

/// Whether selector `sel`, of variable `head`, is narrowed by no name, count,
/// place or tag.
fn unnarrowed(head: &str, sel: &str) -> bool {
    if sel == head {
        return true;
    }
    let Some(inner) = sel
        .strip_prefix(head)
        .and_then(|s| s.strip_prefix('['))
        .and_then(|s| s.strip_suffix(']'))
    else {
        return false;
    };
    !inner.split(',').any(|term| {
        let term = term.trim();
        ["limit=", "distance=", "dx=", "dy=", "dz=", "name="]
            .iter()
            .any(|k| term.starts_with(k))
            || (term.starts_with("tag=") && !term.starts_with("tag=!"))
    })
}

/// Whether a line teleports, re-modes or makes spectate every player.
pub(crate) fn takes_every_body(line: &str) -> bool {
    let line = line.trim();
    if line.starts_with('#') {
        return false;
    }
    let payload = match line.rfind(" run ") {
        Some(i) if line.starts_with("execute ") => &line[i + " run ".len()..],
        _ => line,
    };
    let toks: Vec<&str> = payload.split_whitespace().collect();
    let target = match toks.first().copied() {
        Some("tp" | "teleport") => toks.get(1),
        Some("gamemode" | "spectate") => toks.get(2),
        _ => None,
    };
    target.is_some_and(|t| party_wide(t))
}

/// Whether a line stores a count (or the presence) of every player:
/// `execute … store … if|unless entity <party-wide @a> …`.
pub(crate) fn counts_every_body(line: &str) -> bool {
    let line = line.trim();
    if !line.starts_with("execute ") {
        return false;
    }
    let toks: Vec<&str> = line.split_whitespace().collect();
    toks.contains(&"store")
        && toks
            .windows(3)
            .any(|w| matches!(w[0], "if" | "unless") && w[1] == "entity" && party_wide(w[2]))
}

/// Whether a line kills every entity of a kind the world holds:
/// `[execute … run] kill <world-wide @e>`.
pub(crate) fn kills_world_wide(line: &str) -> bool {
    let line = line.trim();
    if line.starts_with('#') {
        return false;
    }
    let payload = match line.rfind(" run ") {
        Some(i) if line.starts_with("execute ") => &line[i + " run ".len()..],
        _ => line,
    };
    let toks: Vec<&str> = payload.split_whitespace().collect();
    toks.first() == Some(&"kill") && toks.get(1).is_some_and(|t| world_wide(t))
}

/// The first line in a function that takes, counts or kills every body, if any.
fn own_take(body: &str) -> Option<&str> {
    body.lines()
        .find(|l| takes_every_body(l) || counts_every_body(l) || kills_world_wide(l))
        .map(str::trim)
}

/// The line by which a template lets the server tick: its first `await`. In
/// those ticks whatever any drive put on the schedule runs, its own and a
/// sibling's, and the root `tick` acts on every other body.
fn lets_ticks_pass(template: &str) -> Option<&str> {
    template
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("await "))
}

/// The tag a solo template's own dummy wears while every other body is
/// dismissed.
pub const ALONE_TAG: &str = "dw_pt_alone";

/// **A solo template's first commands**: every player on the server but the
/// template's own dummy leaves (PackTest's `dummy <player> leave`). A
/// `# @dummy` template's dummy is `@s` at entry, so it is tagged around the
/// dismissal; a template with no dummy of its own dismisses every player.
///
/// Where the pack `plays_scenes`, no scene is running either: a dummy an
/// earlier batch left beside a scene's trigger sets the scene off again between
/// two batches, and its count holds the conditions, the questions and the
/// respawn clocks of whoever comes next.
pub fn dismissal(has_dummy: bool, plays_scenes: bool) -> Vec<String> {
    let mut out = if has_dummy {
        vec![
            format!("tag @s add {ALONE_TAG}"),
            format!("execute as @a[tag=!{ALONE_TAG}] run dummy @s leave"),
            format!("tag @s remove {ALONE_TAG}"),
        ]
    } else {
        vec!["execute as @a run dummy @s leave".to_string()]
    };
    if plays_scenes {
        out.push(format!("scoreboard players reset {CS_LIVE} dw.sys"));
    }
    out
}

/// Make every body-taking template solo, in place, and return the binding.
pub fn isolate(ns: &str, out: &mut BTreeMap<String, Vec<u8>>) -> SoloBinding {
    let collect = |out: &BTreeMap<String, Vec<u8>>, prefix: &str| -> BTreeMap<String, String> {
        out.iter()
            .filter_map(|(p, b)| {
                let name = p.strip_prefix(prefix)?.strip_suffix(".mcfunction")?;
                Some((name.to_string(), std::str::from_utf8(b).ok()?.to_string()))
            })
            .collect()
    };
    let mut fns: BTreeMap<String, String> = BTreeMap::new();
    for pack in ["datapack", "creator-datapack", "packtest-datapack"] {
        fns.extend(collect(out, &format!("{pack}/data/{ns}/function/")));
    }
    let test_prefix = format!("packtest-datapack/data/{ns}/test/");
    let templates = collect(out, &test_prefix);

    let begins = format!("scoreboard players add {CS_LIVE} dw.sys 1");
    let plays_scenes = fns.values().any(|b| b.lines().any(|l| l == begins));

    let mut binding = SoloBinding {
        templates: templates.len(),
        solo: Vec::new(),
    };
    for (name, body) in &templates {
        // A template that already runs in an environment of its own (a limit's,
        // spec-0133 §8) is alone already.
        if body.lines().any(|l| l.starts_with("# @environment ")) {
            continue;
        }
        let mut witness = own_take(body).map(|l| format!("{name}: {l}"));
        if witness.is_none() {
            let mut seen: BTreeSet<String> = BTreeSet::new();
            let mut stack: Vec<String> = body
                .lines()
                .filter_map(|l| crate::compiler::batchstate::dispatch_target(ns, l))
                .collect();
            while let Some(f) = stack.pop() {
                if !seen.insert(f.clone()) {
                    continue;
                }
                if let Some(b) = fns.get(&f) {
                    stack.extend(
                        b.lines()
                            .filter_map(|l| crate::compiler::batchstate::dispatch_target(ns, l)),
                    );
                }
            }
            witness = seen
                .iter()
                .find_map(|f| own_take(fns.get(f)?).map(|l| format!("{f}: {l}")))
                .or_else(|| lets_ticks_pass(body).map(|l| format!("{name}: {l}")));
        }
        let Some(witness) = witness else {
            continue;
        };
        let mut lines: Vec<&str> = body.lines().collect();
        // The directives are the comment lines above the first command; the
        // dismissal goes before that command (or at the end of an empty body).
        let first = lines
            .iter()
            .position(|l| !l.trim().is_empty() && !l.starts_with('#'))
            .unwrap_or(lines.len());
        let has_dummy = lines[..first].iter().any(|l| l.trim() == "# @dummy");
        let dismiss = dismissal(has_dummy, plays_scenes);
        for (k, l) in dismiss.iter().enumerate() {
            lines.insert(first + k, l);
        }
        let at = usize::from(lines.first().is_some_and(|l| l.starts_with("#>")));
        let directive = format!("# @environment {ns}:solo/{name}");
        lines.insert(at, &directive);
        let mut text = lines.join("\n");
        if body.ends_with('\n') {
            text.push('\n');
        }
        out.insert(format!("{test_prefix}{name}.mcfunction"), text.into_bytes());
        let mut env = serde_json::to_vec_pretty(&json!({
            "type": "minecraft:all_of",
            "definitions": [],
        }))
        .expect("json serializes");
        env.push(b'\n');
        out.insert(
            format!("packtest-datapack/data/{ns}/test_environment/solo/{name}.json"),
            env,
        );
        binding.solo.push((name.clone(), witness));
    }
    binding
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_party_wide_take_is_told_from_a_narrowed_one() {
        assert!(takes_every_body("tp @a @e[tag=dw_csmark_x,limit=1]"));
        assert!(takes_every_body("gamemode spectator @a"));
        assert!(takes_every_body(
            "execute if score #p dw.sys matches 1 run gamemode adventure @a[tag=!dw_free]"
        ));
        assert!(!takes_every_body("tp @a[tag=dw_t_x,limit=1] 0 0 0"));
        assert!(counts_every_body(
            "execute store result score #pn_w dw.sys if entity @a[tag=!dw_cutscene]"
        ));
        assert!(!counts_every_body(
            "execute store result score #x dw.sys if entity @a[tag=dw_t_x]"
        ));
        assert!(!counts_every_body(
            "execute if entity @a[tag=!dw_cutscene] run say hi"
        ));
        assert!(!takes_every_body("tp @s 0 0 0"));
        assert!(!takes_every_body("spawnpoint @a 1 2 3"));
        assert!(!takes_every_body("tellraw @a \"x\""));
        assert!(!takes_every_body(
            "execute as @a[predicate=!g:sneak] run spectate @n[tag=cam] @s"
        ));
    }

    fn tree(entries: &[(&str, &str)]) -> BTreeMap<String, Vec<u8>> {
        entries
            .iter()
            .map(|(p, b)| (p.to_string(), b.as_bytes().to_vec()))
            .collect()
    }

    /// A template that lets the server tick runs alone: a sibling's scheduled
    /// write would land in its ticks, and its own hand-back would take a
    /// sibling's off the schedule.
    #[test]
    fn a_template_that_lets_the_server_tick_runs_alone() {
        let mut out = tree(&[
            (
                "packtest-datapack/data/n/test/waits.mcfunction",
                "#> waits\n# @dummy\nfunction n:setup\nawait delay 2t\n",
            ),
            (
                "packtest-datapack/data/n/test/reads.mcfunction",
                "#> reads\n# @dummy\nfunction n:setup\n",
            ),
        ]);
        let b = isolate("n", &mut out);
        assert_eq!(
            b.solo,
            vec![("waits".to_string(), "waits: await delay 2t".to_string())]
        );
    }

    /// A template whose drive reaches a party count (a scaling wave's spawn,
    /// through `tick`) runs alone, so it counts its own dummy only; one that
    /// seats the wave for a stated party never counts and stays.
    #[test]
    fn a_template_reaching_a_party_count_runs_alone() {
        let mut out = tree(&[
            (
                "datapack/data/n/function/spawn_w.mcfunction",
                "execute store result score #pn_w dw.sys if entity @a[tag=!dw_cutscene]\nfunction n:spawn_w_party\n",
            ),
            (
                "datapack/data/n/function/spawn_w_party.mcfunction",
                "say seat\n",
            ),
            (
                "datapack/data/n/function/tick.mcfunction",
                "function n:spawn_w\n",
            ),
            (
                "packtest-datapack/data/n/test/ticks.mcfunction",
                "#> ticks\n# @dummy\nfunction n:tick\n",
            ),
            (
                "packtest-datapack/data/n/test/states.mcfunction",
                "#> states\n# @dummy\nscoreboard players set #pn_w dw.sys 1\nfunction n:spawn_w_party\n",
            ),
        ]);
        let b = isolate("n", &mut out);
        assert_eq!(
            b.solo,
            vec![(
                "ticks".to_string(),
                "spawn_w: execute store result score #pn_w dw.sys if entity @a[tag=!dw_cutscene]"
                    .to_string()
            )]
        );
    }

    #[test]
    fn a_template_reaching_a_take_runs_alone_and_no_other_does() {
        let mut out = tree(&[
            (
                "datapack/data/n/function/cs_end.mcfunction",
                "tp @a @e[tag=m,limit=1]\n",
            ),
            (
                "datapack/data/n/function/complete.mcfunction",
                "schedule function n:cs_end 40t\n",
            ),
            ("datapack/data/n/function/quiet.mcfunction", "say hi\n"),
            (
                "packtest-datapack/data/n/test/drives.mcfunction",
                "#> drives\n# @dummy\nfunction n:complete\n",
            ),
            (
                "packtest-datapack/data/n/test/stays.mcfunction",
                "#> stays\n# @dummy\nfunction n:quiet\n",
            ),
        ]);
        let b = isolate("n", &mut out);
        assert_eq!(b.templates, 2);
        assert_eq!(
            b.solo,
            vec![(
                "drives".to_string(),
                "cs_end: tp @a @e[tag=m,limit=1]".to_string()
            )]
        );
        assert_eq!(
            std::str::from_utf8(&out["packtest-datapack/data/n/test/drives.mcfunction"]).unwrap(),
            "#> drives\n# @environment n:solo/drives\n# @dummy\ntag @s add dw_pt_alone\nexecute as @a[tag=!dw_pt_alone] run dummy @s leave\ntag @s remove dw_pt_alone\nfunction n:complete\n"
        );
        assert!(out.contains_key("packtest-datapack/data/n/test_environment/solo/drives.json"));
        assert_eq!(
            std::str::from_utf8(&out["packtest-datapack/data/n/test/stays.mcfunction"]).unwrap(),
            "#> stays\n# @dummy\nfunction n:quiet\n"
        );
        assert!(!out.contains_key("packtest-datapack/data/n/test_environment/solo/stays.json"));
    }

    #[test]
    fn a_world_wide_kill_is_told_from_a_narrowed_one() {
        assert!(kills_world_wide("kill @e[type=minecraft:item]"));
        assert!(kills_world_wide("kill @e"));
        assert!(kills_world_wide("kill @e[tag=!dw_npc]"));
        assert!(kills_world_wide(
            "execute if score #x dw.sys matches 1 run kill @e[type=minecraft:experience_orb]"
        ));
        assert!(!kills_world_wide("kill @e[tag=dw_wave_x]"));
        assert!(!kills_world_wide(
            "kill @e[type=minecraft:item,distance=..4]"
        ));
        assert!(!kills_world_wide("kill @e[type=minecraft:item,limit=1]"));
        assert!(!kills_world_wide("kill @s"));
        assert!(!kills_world_wide("# kill @e"));
        assert!(!kills_world_wide("tp @e[type=minecraft:item] 0 0 0"));
    }

    /// A template whose drive kills a world-wide kind runs alone, and its
    /// first commands dismiss every other body; a template with no dummy of
    /// its own dismisses every player.
    #[test]
    fn a_template_reaching_a_world_kill_runs_alone_and_dismisses_the_rest() {
        let mut out = tree(&[
            (
                "packtest-datapack/data/n/function/pt_camp_run_0.mcfunction",
                "kill @e[tag=dw_wave_w]\nkill @e[type=minecraft:item]\n",
            ),
            (
                "packtest-datapack/data/n/test/campaign.mcfunction",
                "#> campaign\n# @dummy\n# @timeout 100\n\nfunction n:setup\nfunction n:pt_camp_run_0\n",
            ),
            (
                "packtest-datapack/data/n/test/sweep.mcfunction",
                "#> sweep\nkill @e[type=minecraft:item]\n",
            ),
            (
                "packtest-datapack/data/n/test/narrow.mcfunction",
                "#> narrow\n# @dummy\nkill @e[tag=dw_wave_w]\n",
            ),
        ]);
        let b = isolate("n", &mut out);
        assert_eq!(
            b.solo,
            vec![
                (
                    "campaign".to_string(),
                    "pt_camp_run_0: kill @e[type=minecraft:item]".to_string()
                ),
                (
                    "sweep".to_string(),
                    "sweep: kill @e[type=minecraft:item]".to_string()
                ),
            ]
        );
        assert_eq!(
            std::str::from_utf8(&out["packtest-datapack/data/n/test/campaign.mcfunction"]).unwrap(),
            "#> campaign\n# @environment n:solo/campaign\n# @dummy\n# @timeout 100\n\n\
             tag @s add dw_pt_alone\nexecute as @a[tag=!dw_pt_alone] run dummy @s leave\n\
             tag @s remove dw_pt_alone\nfunction n:setup\nfunction n:pt_camp_run_0\n"
        );
        assert_eq!(
            std::str::from_utf8(&out["packtest-datapack/data/n/test/sweep.mcfunction"]).unwrap(),
            "#> sweep\n# @environment n:solo/sweep\nexecute as @a run dummy @s leave\n\
             kill @e[type=minecraft:item]\n"
        );
        assert_eq!(
            std::str::from_utf8(&out["packtest-datapack/data/n/test/narrow.mcfunction"]).unwrap(),
            "#> narrow\n# @dummy\nkill @e[tag=dw_wave_w]\n"
        );
    }
}
