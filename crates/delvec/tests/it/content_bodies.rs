//! spec-0148 §8–§10, round 6 — **bodies, holdings and harm are read**: each
//! form of §8.3, §9 and §10 admitted where the rule reads it, and each code
//! red and green at its line (`DW1149`, `DW1150`, `DW1174`, `DW0731`).
//!
//! Every campaign here is the `lethal-volume` fixture — one NPC
//! (`npc/keeper`), a point `anchor/exit`, one volume `lethal/the-burn` dealt
//! by the content — with `content/function/dated.mcfunction`, which a `run`
//! effect on its quest's `on_complete` names (each line of it dated), and
//! `content/function/loose.mcfunction`, which nothing runs.

use crate::common;

use std::collections::BTreeMap;

use delvec::compiler::authored::content;
use delvec::compiler::load::load_campaign_dir;
use delvec::compiler::registry::PrefabRegistry;
use delvewright_dsl::{Campaign, DealtBy, Diagnostic, QuestEffect, parse_campaign};

fn prefabs() -> PrefabRegistry {
    PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap()
}

const DATED: &str = "content/function/dated.mcfunction";
const LOOSE: &str = "content/function/loose.mcfunction";
const HURT: &str = "execute as {{caught:lethal/the-burn}} run damage @s 4 minecraft:on_fire";
const MAKE_PET: &str = "summon minecraft:pig {{pos:anchor/exit}} {Tags:[\"own_pet\"]}";

/// The fixture with `dated` run on completion, `loose` run by nothing, and
/// the volume dealt by the content (its harm line in `dated`).
fn campaign(dated: &[&str], loose: &[&str]) -> (Campaign, BTreeMap<String, Vec<u8>>) {
    let dir = common::compiler_fixtures_dir().join("lethal-volume");
    let loaded = load_campaign_dir(&dir).unwrap();
    let mut c = parse_campaign(&loaded.raw).expect("fixture parses");
    c.quests.content.lethal_volumes[0].dealt_by = DealtBy::Content;
    let run: QuestEffect =
        serde_json::from_value(serde_json::json!({"type": "run", "function": "dated"})).unwrap();
    c.quests.content.quests[0].on_complete.push(run);
    let mut inputs = loaded.inputs;
    let mut d = vec![HURT];
    d.extend_from_slice(dated);
    // The born tag every case may select by, made on a line of its own after
    // the case's.
    d.push(MAKE_PET);
    inputs.insert(
        DATED.to_string(),
        format!("{}\n", d.join("\n")).into_bytes(),
    );
    inputs.insert(
        LOOSE.to_string(),
        format!("say loose\n{}\n", loose.join("\n")).into_bytes(),
    );
    (c, inputs)
}

/// The codes `validate` raises at each line of `file`, by line number.
fn at(d: &[Diagnostic], file: &str) -> BTreeMap<usize, Vec<String>> {
    let mut out: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for x in d {
        if let Some(n) = x
            .path
            .strip_prefix(&format!("{file}:"))
            .and_then(|n| n.parse().ok())
        {
            out.entry(n).or_default().push(x.code.as_str().to_string());
        }
    }
    out
}

fn diags(c: &Campaign, inputs: &BTreeMap<String, Vec<u8>>) -> Vec<Diagnostic> {
    content::check(c, &prefabs(), &content::from_inputs(inputs)).0
}

/// One line in the dated function, one in the loose: the codes each raises.
fn judged(line: &str) -> (Vec<String>, Vec<String>) {
    let (c, i) = campaign(&[line], &[line]);
    let d = diags(&c, &i);
    let dated = at(&d, DATED).remove(&2).unwrap_or_default();
    let loose = at(&d, LOOSE).remove(&2).unwrap_or_default();
    (dated, loose)
}

/// **Each form, red and green at its line** (spec-0148 acceptance 13, 14,
/// 15): a line in a function a `run` dates and the same line in one nothing
/// runs, each with the codes the rule gives.
#[test]
fn each_form_is_read_or_refused_at_its_line() {
    let story = {
        let (c, _) = campaign(&[], &[]);
        delvec::compiler::authored::scope::story_items(&c)
    };
    let story_item = story
        .iter()
        .next()
        .expect("the fixture's story names an item")
        .clone();
    let none: &[&str] = &[];
    let give_story = format!("give @a {story_item}");
    let cases: Vec<(&str, &[&str], &[&str])> = vec![
        // make, and change-own through a born tag.
        (
            "summon minecraft:pig {{pos:anchor/exit}} {Tags:[\"own_pet\"]}",
            none,
            none,
        ),
        ("kill @e[type=minecraft:pig,tag=own_pet]", none, none),
        ("kill @e[type=minecraft:zombie]", &["DW1150"], &["DW1150"]),
        ("kill @a", &["DW1149"], &["DW1149"]),
        ("summon minecraft:pig ~ ~ ~", &["DW1149"], &["DW1149"]),
        (
            "summon minecraft:command_block_minecart {{pos:anchor/exit}}",
            &["DW0731"],
            &["DW0731"],
        ),
        (
            "summon minecraft:falling_block {{pos:anchor/exit}} {BlockState:{Name:\"minecraft:command_block\"}}",
            &["DW0731"],
            &["DW0731"],
        ),
        // put-body, and the engine's bodies.
        (
            "tp {{body:npc/keeper}} {{pos:anchor/exit}}",
            &["DW1149"],
            &["DW1149"],
        ),
        (
            "execute positioned {{pos:anchor/exit}} run teleport {{body:npc/keeper}} ~ ~1 ~",
            &["DW1149"],
            &["DW1149"],
        ),
        ("tp {{body:npc/keeper}} ~ ~ ~", &["DW1149"], &["DW1149"]),
        (
            "ride {{body:npc/keeper}} dismount",
            &["DW1150"],
            &["DW1150"],
        ),
        // the party.
        ("teleport @a {{pos:anchor/exit}}", &["DW1149"], &["DW1149"]),
        ("tp @p {{pos:anchor/exit}}", &["DW1149"], &["DW1149"]),
        ("rotate @p 0 0", none, none),
        // Undated (in a function nothing runs), an `affect-party` and a
        // `strike-here` are bounded, no longer refused (spec-0148 §8.3).
        ("effect give @a minecraft:speed 10 1", none, none),
        ("effect give @a minecraft:speed", &["DW1149"], &["DW1149"]),
        ("effect clear @a", &["DW1149"], &["DW1149"]),
        (
            "summon minecraft:lightning_bolt {{pos:anchor/exit}}",
            none,
            none,
        ),
        // holdings.
        ("give @a minecraft:dead_bush", none, none),
        (give_story.as_str(), none, &["DW1149"]),
        (
            "give @a minecraft:dead_bush[custom_name='x']",
            &["DW1149"],
            &["DW1149"],
        ),
        (
            "give @a minecraft:dead_bush[custom_data={dw_mark:1b}]",
            &["DW1150"],
            &["DW1150"],
        ),
        ("clear @a minecraft:dead_bush", none, none),
        ("clear @a", &["DW1149"], &["DW1149"]),
        ("clear @a #minecraft:logs", &["DW1149"], &["DW1149"]),
        // harm.
        (HURT, none, none),
        ("execute as @a run damage @s 4", &["DW1174"], &["DW1174"]),
        (
            "execute as {{caught:lethal/the-burn}} run damage @s 4 minecraft:out_of_world",
            &["DW1174"],
            &["DW1174"],
        ),
        ("summon minecraft:arrow ~ ~ ~", &["DW1174"], &["DW1174"]),
    ];
    let mut n = 0;
    for (line, dated, loose) in &cases {
        let (d, l) = judged(line);
        assert_eq!(d, *dated, "`{line}` in a dated function");
        assert_eq!(l, *loose, "`{line}` in a function nothing runs");
        n += 1;
    }
    let story_line = format!("clear @a {story_item}");
    let (d, _) = judged(&story_line);
    assert_eq!(d, ["DW1149"], "a take of an item the story names");
    println!(
        "bodies, holdings and harm: {} line(s) judged dated and loose, each as the rule says",
        n + 1
    );
}
