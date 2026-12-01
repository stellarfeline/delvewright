//! spec-0148 §11, round 6 — **the story effects an authored line is read as**:
//! a `run` carries, for every proof that walks nested effects, the `give-item`
//! a `hand` of the whole party is read as, the `give-effect` an
//! `affect-party` is, and the `lightning` a `strike-here` is; emission never
//! walks them (the authored line is what ships); and a campaign whose story
//! writes the verb and one whose content writes the line get the same
//! verdict from every proof.
//!
//! Every campaign here is the `lethal-volume` fixture, its volume dealt by
//! the engine, with one more effect on its quest's `on_complete`.

use crate::common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use delvec::compiler::authored::content;
use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit;
use delvec::compiler::load::load_campaign_dir;
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::PrefabRegistry;
use delvewright_dsl::{Campaign, QuestEffect, Verb, parse_campaign};

const BIN: &str = env!("CARGO_BIN_EXE_delvec");

/// The authored lines, each a form §11 reads as a story effect.
const LINES: &str = "give @a minecraft:bread 2\n\
                     effect give @a minecraft:speed 10 1\n\
                     summon minecraft:lightning_bolt {{pos:anchor/exit}}\n";

/// The story's own verbs the lines are read as.
fn verbs() -> Vec<serde_json::Value> {
    vec![
        serde_json::json!({"type": "give-item", "item": "minecraft:bread", "count": 2}),
        serde_json::json!({"type": "give-effect", "effect": "minecraft:speed", "seconds": 10, "amplifier": 1}),
        serde_json::json!({"type": "lightning", "at": {"anchor": "anchor/exit"}}),
    ]
}

fn fixture() -> PathBuf {
    common::compiler_fixtures_dir().join("lethal-volume")
}

fn run_effect() -> QuestEffect {
    serde_json::from_value(serde_json::json!({"type": "run", "function": "dated"})).unwrap()
}

/// The fixture with a `run` of `dated` (holding `lines`) on completion, its
/// reads installed as the loader installs them.
fn with_run(lines: &str) -> (Campaign, BTreeMap<String, Vec<u8>>) {
    let loaded = load_campaign_dir(&fixture()).unwrap();
    let mut c = parse_campaign(&loaded.raw).expect("fixture parses");
    c.quests.content.quests[0].on_complete.push(run_effect());
    let mut inputs = loaded.inputs;
    inputs.insert(
        "content/function/dated.mcfunction".to_string(),
        lines.as_bytes().to_vec(),
    );
    content::install_reads(&mut c, &content::from_inputs(&inputs));
    (c, inputs)
}

/// The run's reads, as their documents.
fn reads_of(c: &Campaign) -> Vec<serde_json::Value> {
    let run = c.quests.content.quests[0].on_complete.last().unwrap();
    let Verb::Run { read, .. } = &run.verb else {
        panic!("the last effect is the run");
    };
    read.iter()
        .map(|e| serde_json::to_value(e).unwrap())
        .collect()
}

/// **A dated `run` carries what its lines are read as** (spec-0148 §11), in
/// line order; the same lines behind a guard, or in a run addressed to the
/// party's bodies one by one, carry nothing.
#[test]
fn a_run_carries_what_its_lines_are_read_as() {
    let (c, inputs) = with_run(LINES);
    let got = reads_of(&c);
    let counts = content::three_facts(&c, &content::from_inputs(&inputs));
    assert_eq!(
        (
            counts.bodies,
            counts.holdings,
            counts.harm,
            counts.dated,
            counts.carried
        ),
        (2, 1, 0, 3, 3),
        "{counts:?}"
    );
    println!("three facts counted: {}", counts.to_json());
    let want: Vec<serde_json::Value> = verbs()
        .into_iter()
        .map(|v| serde_json::to_value(serde_json::from_value::<QuestEffect>(v).unwrap()).unwrap())
        .collect();
    assert_eq!(got, want, "the reads of a dated run");
    let guarded: String = LINES
        .lines()
        .map(|l| format!("execute if entity @a run {l}\n"))
        .collect();
    let (c, _) = with_run(&guarded);
    assert!(reads_of(&c).is_empty(), "a guarded line is not dated");
    println!(
        "a run's reads: {} of {} authored line(s) read as the story's verb",
        got.len(),
        LINES.lines().count()
    );
}

fn build_tree(c: &Campaign, inputs: &BTreeMap<String, Vec<u8>>) -> BTreeMap<String, Vec<u8>> {
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let plan = Plan::build(c, &prefabs).expect("plan builds");
    let mut structures: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for area in &plan.areas {
        for piece in &area.pieces {
            for t in &piece.templates {
                let bytes = std::fs::read(common::prefabs_dir().join(&t.structure_file)).unwrap();
                structures.insert(t.structure_file.clone(), bytes);
            }
        }
    }
    let mut skins: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for npc in &c.npcs.content.npcs {
        if let Some(skin) = &npc.skin {
            let png = std::fs::read(
                fixture()
                    .join("skins")
                    .join(format!("{}.png", skin.texture_id)),
            )
            .expect("skin png present");
            skins.insert(skin.texture_id.clone(), png);
        }
    }
    emit::build(
        &plan,
        inputs,
        &structures,
        &CommandTree::v1_21_11(),
        &prefabs,
        None,
        &skins,
    )
    .expect("emission succeeds")
    .into_iter()
    .collect()
}

/// **Emission does not walk the reads** (spec-0148 §11): the same campaign
/// built with its run's reads and with them cleared ships the same player
/// datapack, but for the one line the strike owes to setup — its chunk held
/// loaded, the line every strike gets — and the records that read the reads
/// as the proofs do: the PackTests of the strike and of the ending's
/// aftermath (which run the shipped functions, the authored line among
/// them), the exported path and the manifest that hashes them.
#[test]
fn emission_does_not_walk_the_reads() {
    let (with, inputs) = with_run(LINES);
    assert_eq!(reads_of(&with).len(), 3);
    let mut without = with.clone();
    if let Verb::Run { read, .. } = &mut without.quests.content.quests[0]
        .on_complete
        .last_mut()
        .unwrap()
        .verb
    {
        read.clear();
    }
    let a = build_tree(&with, &inputs);
    let b = build_tree(&without, &inputs);
    let differ: std::collections::BTreeSet<&String> = a
        .keys()
        .chain(b.keys())
        .filter(|p| !p.starts_with("validation/") && a.get(*p) != b.get(*p))
        .collect();
    let records = |p: &str| {
        p.starts_with("packtest-datapack/") || p == "critical-path.json" || p == "manifest.json"
    };
    let player: Vec<&&String> = differ.iter().filter(|p| !records(p)).collect();
    let setup = "datapack/data/lethal-volume/function/setup.mcfunction";
    assert!(
        player.iter().all(|p| p.as_str() == setup),
        "player paths that differ: {player:?}"
    );
    let lines = |t: &BTreeMap<String, Vec<u8>>| -> Vec<String> {
        String::from_utf8_lossy(t.get(setup).map_or(&[][..], |v| v.as_slice()))
            .lines()
            .map(str::to_string)
            .collect()
    };
    let (la, lb) = (lines(&a), lines(&b));
    let added: Vec<&String> = la.iter().filter(|l| !lb.contains(l)).collect();
    let removed: Vec<&String> = lb.iter().filter(|l| !la.contains(l)).collect();
    assert!(removed.is_empty(), "{removed:?}");
    assert!(
        added.iter().all(|l| l.starts_with("forceload add")),
        "setup gains only the strike's chunk: {added:?}"
    );
    println!(
        "emission over the reads: {} path(s) built; differing: {:?}; setup gains {:?}",
        a.len(),
        differ,
        added
    );
}

/// A scratch copy of the fixture with `effect` on its quest's `on_complete`
/// and `files` beside it.
fn dir_with(name: &str, effect: serde_json::Value, files: &[(&str, &str)]) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("content-reads")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    common::copy_dir_all(&fixture(), &dir);
    let q = dir.join("quests.json");
    let mut doc: serde_json::Value = serde_json::from_slice(&std::fs::read(&q).unwrap()).unwrap();
    doc["content"]["quests"][0]["on_complete"]
        .as_array_mut()
        .expect("the quest has an on_complete")
        .push(effect);
    std::fs::write(&q, serde_json::to_vec_pretty(&doc).unwrap()).unwrap();
    for (rel, text) in files {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    dir
}

/// The exit status and the codes a `build` of `dir` raises.
fn verdict(dir: &Path) -> (bool, Vec<String>) {
    let out = dir.join("out");
    let o = Command::new(BIN)
        .arg("build")
        .arg(dir)
        .arg("-o")
        .arg(&out)
        .arg("--prefabs")
        .arg(common::prefabs_dir())
        .arg("--json")
        .output()
        .expect("run delvec");
    let mut codes: Vec<String> = String::from_utf8_lossy(&o.stdout)
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter_map(|v| v.get("code").and_then(|c| c.as_str()).map(str::to_string))
        .collect();
    codes.sort();
    codes.dedup();
    (o.status.success(), codes)
}

/// **The verb and the line agree** (spec-0148 §11, acceptance 14): for each
/// form entered — `hand`, `affect-party`, `strike-here` — a campaign whose
/// story writes the verb and one whose content writes the line under a `run`
/// at the same place build to the same verdict, with the same codes; and a
/// blinding beside the fixture's drop, written either way, is judged the same.
#[test]
fn the_verb_and_the_line_agree() {
    let lines: Vec<&str> = LINES.lines().collect();
    let mut cases: Vec<(String, serde_json::Value, String)> = verbs()
        .into_iter()
        .zip(&lines)
        .map(|(v, l)| (v["type"].as_str().unwrap().to_string(), v, l.to_string()))
        .collect();
    cases.push((
        "blinding".to_string(),
        serde_json::json!({"type": "give-effect", "effect": "minecraft:blindness", "seconds": 30}),
        "effect give @a minecraft:blindness 30".to_string(),
    ));
    for (name, verb, line) in &cases {
        let a = verdict(&dir_with(&format!("{name}-verb"), verb.clone(), &[]));
        let b = verdict(&dir_with(
            &format!("{name}-line"),
            serde_json::json!({"type": "run", "function": "dated"}),
            &[("content/function/dated.mcfunction", &format!("{line}\n"))],
        ));
        assert_eq!(a, b, "`{name}`: the verb and the line `{line}`");
        let rows = if a.0 {
            ledgers_agree(&format!("{name}-verb"), &format!("{name}-line"))
        } else {
            0
        };
        println!(
            "{name}: verb and line agree, success {} with codes {:?}; {rows} ledger(s) equal",
            a.0, a.1
        );
    }
}

/// The ledgers a build writes that are the content's own, and so differ
/// between the verb and the line by what the line is: `content.json` (the
/// files shipped), `world-writes.json` (a row per authored clause).
const CONTENT_OWN: [&str; 2] = ["validation/content.json", "validation/world-writes.json"];

/// The ledgers that census the shipped function tree, line by line, rather
/// than judge a claim: the line ships one more function and a `function`
/// call where the verb ships its own command (a grant's call, a `summon`, an
/// `effect give`), so each counts a different tree by what shipped. Each is
/// named with the tree it reads: the absent-member census, the observer
/// census and the watch ledger (every positional selector and lasting write
/// of the shipped functions), the chain length (every shipped function's
/// chain), the PackTest templates' bindings (the templates the emitter
/// writes), the party division (the `give-item` grants emission issues), the
/// placements ledger (every placing line of the shipped functions, a strike's
/// `summon` among them), and the signal coverage of the shipped `space` lines.
const SHIPPED_TREE: [&str; 12] = [
    "validation/absent-census.json",
    "validation/chain-length.json",
    "validation/observer-census.json",
    "validation/packtest-fresh.json",
    "validation/packtest-handback.json",
    "validation/packtest-own-cells.json",
    "validation/packtest-own-gates.json",
    "validation/packtest-solo.json",
    "validation/party-division.json",
    "validation/placed.json",
    "validation/signal.json",
    "validation/watch-ledger.json",
];

/// **Every ledger but the content's own is equal** (spec-0148 §11) between
/// the build of the verb and the build of the line, a pointer at the run's
/// read (`…/<i>/read/0`) read as the verb's own (`…/<i>`), since the read
/// stands where the verb would. Returns the ledgers compared.
fn ledgers_agree(verb: &str, line: &str) -> usize {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("content-reads");
    let read = |name: &str| -> BTreeMap<String, String> {
        let out = root.join(name).join("out").join("validation");
        let mut m = BTreeMap::new();
        for e in std::fs::read_dir(&out).unwrap() {
            let p = e.unwrap().path();
            if p.extension().is_some_and(|x| x == "json") {
                let rel = format!("validation/{}", p.file_name().unwrap().to_string_lossy());
                if CONTENT_OWN.contains(&rel.as_str()) || SHIPPED_TREE.contains(&rel.as_str()) {
                    continue;
                }
                let text = std::fs::read_to_string(&p).unwrap().replace("/read/0", "");
                m.insert(rel, text);
            }
        }
        m
    };
    let (a, b) = (read(verb), read(line));
    assert_eq!(
        a.keys().collect::<Vec<_>>(),
        b.keys().collect::<Vec<_>>(),
        "the same ledgers"
    );
    let differ: Vec<&String> = a.keys().filter(|k| a[*k] != b[*k]).collect();
    assert!(
        differ.is_empty(),
        "`{verb}` and `{line}`: ledgers that differ: {differ:?}"
    );
    a.len()
}

/// **Space and the three facts date a line by one answer** (spec-0148 §3):
/// round 4 dates a Space write through the path's `run` firings and the
/// account, round 6 carries a story effect on the `run`; both ask
/// `Certainty::dated_under`. In one function, a `setblock` and a `give` on
/// lines of each shape — plain, behind a guard, after a `return` — stand alike
/// in `validation/world-writes.json`: read on the plain line, bounded on the
/// others.
#[test]
fn space_and_the_three_facts_date_a_line_alike() {
    let text = "setblock {{pos:anchor/exit}} minecraft:air\n\
                give @a minecraft:dead_bush\n\
                execute if entity @a run setblock {{pos:anchor/exit}} minecraft:air\n\
                execute if entity @a run give @a minecraft:dead_bush\n\
                return 0\n\
                setblock {{pos:anchor/exit}} minecraft:air\n\
                give @a minecraft:dead_bush\n";
    let dir = dir_with(
        "dated-alike",
        serde_json::json!({"type": "run", "function": "dated"}),
        &[("content/function/dated.mcfunction", text)],
    );
    let (ok, codes) = verdict(&dir);
    assert!(ok, "{codes:?}");
    let ledger: serde_json::Value = serde_json::from_slice(
        &std::fs::read(dir.join("out/validation/world-writes.json")).unwrap(),
    )
    .unwrap();
    let rows = ledger["rows"].as_array().unwrap();
    let standing = |line: u64| -> String {
        rows.iter()
            .find(|r| r["line"] == line)
            .unwrap_or_else(|| panic!("no row for line {line}: {rows:#?}"))["standing"]
            .as_str()
            .unwrap()
            .to_string()
    };
    for (space, held, want) in [(1, 2, "read"), (3, 4, "bounded"), (6, 7, "bounded")] {
        assert_eq!(standing(space), want, "the setblock on line {space}");
        assert_eq!(standing(held), want, "the give on line {held}");
    }
    println!(
        "dated alike: {} row(s) — lines 1/2 read, 3/4 and 6/7 bounded, Space and holdings each",
        rows.len()
    );
}
