//! spec-0148 §4, round 4 — **Space is read**: a campaign's own `setblock`,
//! `fill` and `clone` enter the one region model as the engine's own writes
//! do, dated through the `run` that reaches them.
//!
//! * each form agrees with the engine's verb that writes the same cells: the
//!   same region events and the same verdict;
//! * the vault: a gate the world holds shut is opened by one authored `fill`
//!   of air at a forced root, shut with the line deleted, and the same line
//!   behind a guard is refused naming the line and the remedy;
//! * a bridge only an uncertain line lays is refused naming the line and the
//!   remedy;
//! * `DW1171`, `DW1176` and the Space arm of `DW1150`;
//! * the loaded span and `validation/world-writes.json`.
//!
//! Every campaign is `hello-world`: one doorway (`anchor/door`, gate region
//! `[4,65,6]..[5,67,6]`) between the keeper and the exit.

use crate::common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use delvec::compiler::authored::content;
use delvec::compiler::authored::space::Account;
use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildOutput};
use delvec::compiler::plan::{Plan, RegionWrite};
use delvec::compiler::registry::PrefabRegistry;
use delvewright_dsl::{Campaign, DSL_VERSION, RawCampaign, parse_campaign};

pub(crate) fn hw(name: &str) -> String {
    std::fs::read_to_string(common::hello_world_dir().join(name)).unwrap()
}

/// A private copy of the prefab library with `anchors` added to `hello-room`
/// (each a local point), under the test's own target directory.
pub(crate) fn prefabs_with(name: &str, anchors: &[(&str, [i32; 3])]) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("content-space-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    common::copy_dir_all(&common::prefabs_dir(), &dir);
    let path = dir.join("hello-room.json");
    let mut meta: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    for (a, pos) in anchors {
        meta["anchors"][a] = serde_json::json!({ "pos": pos });
    }
    std::fs::write(&path, serde_json::to_string_pretty(&meta).unwrap()).unwrap();
    dir
}

/// `hello-world`'s `quests` doc: `obj/talk`'s bundle is `talk` (a JSON array
/// body), `obj/exit` stands at `exit`, and `extra` is spliced into `content`.
pub(crate) fn quests_doc(talk: &str, exit: &str, extra: &str) -> String {
    format!(
        r#"{{
  "dsl_version": "{DSL_VERSION}",
  "campaign_id": "hello-world",
  "stage": "quests",
  "content": {{
    "quests": [
      {{
        "id": "quest/open-the-door",
        "trigger": {{ "type": "campaign-start" }},
        "objectives": [
          {{ "type": "talk-to", "id": "obj/talk", "npc": "npc/keeper" }},
          {{ "type": "reach-anchor", "id": "obj/exit", "anchor": "{exit}",
             "radius": 2, "after": ["obj/talk"] }}
        ],
        "on_objective_complete": {{ "obj/talk": [ {talk} ] }},
        "on_complete": [ {{ "type": "campaign-complete" }} ]
      }}
    ]{extra}
  }}
}}"#
    )
}

pub(crate) const OPEN: &str = r#"{ "type": "open-gate", "anchor": "anchor/door" }"#;
pub(crate) const RUN: &str = r#"{ "type": "run", "function": "open" }"#;
pub(crate) const FILE: &str = "content/function/open.mcfunction";

pub(crate) fn parse_hw(quests: &str) -> Campaign {
    let raw = RawCampaign {
        world: hw("world.json"),
        npcs: hw("npcs.json"),
        classes: hw("classes.json"),
        quest_plan: hw("quest-plan.json"),
        quests: quests.to_string(),
        dialogue: hw("dialogue.json"),
        world_edits: None,
        geometry_brief: None,
        layout_graph: None,
        site_plan: None,
        detail_plan: None,
        design: None,
    };
    parse_campaign(&raw).expect("campaign parses")
}

/// The function `open`, holding `body`, as build inputs.
pub(crate) fn inputs(body: &str) -> BTreeMap<String, Vec<u8>> {
    BTreeMap::from([(FILE.to_string(), body.as_bytes().to_vec())])
}

pub(crate) fn try_build(
    c: &Campaign,
    prefab_dir: &Path,
    inputs: &BTreeMap<String, Vec<u8>>,
) -> Result<BuildOutput, emit::BuildFailure> {
    let prefabs = PrefabRegistry::load_dir(prefab_dir).unwrap();
    let plan = Plan::build(c, &prefabs).expect("plan builds");
    let mut structures: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for area in &plan.areas {
        for piece in &area.pieces {
            for t in &piece.templates {
                let bytes = std::fs::read(prefab_dir.join(&t.structure_file)).unwrap();
                structures.insert(t.structure_file.clone(), bytes);
            }
        }
    }
    common::build_and_look(
        &plan,
        inputs,
        &structures,
        &CommandTree::v1_21_11(),
        &prefabs,
        None,
        &BTreeMap::new(),
    )
}

/// The verdict of a build: `ok`, or the code it is refused with.
pub(crate) fn verdict(r: &Result<BuildOutput, emit::BuildFailure>) -> String {
    match r {
        Ok(_) => "ok".to_string(),
        Err(emit::BuildFailure::Diagnostic { code, .. }) => code.to_string(),
        Err(e) => format!("{e:?}"),
    }
}

pub(crate) fn message(r: Result<BuildOutput, emit::BuildFailure>) -> (String, String) {
    match r {
        Err(emit::BuildFailure::Diagnostic { code, message }) => (code.to_string(), message),
        other => panic!("expected a refusal, got {:?}", other.map(|_| "a tree")),
    }
}

/// The plan's region events, each as `(box (lo, hi), write, forced, step,
/// block)`, sorted: what every route proof reads.
type Ev = (([i32; 3], [i32; 3]), String, bool, usize, Option<String>);

fn events_of(plan: &Plan) -> Vec<Ev> {
    let mut v: Vec<Ev> = plan
        .region_events
        .iter()
        .map(|e| {
            let (a, b) = e.region;
            (
                (
                    [0, 1, 2].map(|i| a[i].min(b[i])),
                    [0, 1, 2].map(|i| a[i].max(b[i])),
                ),
                format!("{:?}", e.write),
                e.is_forced(),
                e.fire_step,
                e.block().map(str::to_string),
            )
        })
        .collect();
    v.sort();
    v
}

/// The plan as the build reads it: what the content writes joined to it.
fn authored_plan<'a>(
    plan: &Plan<'a>,
    inputs: &BTreeMap<String, Vec<u8>>,
) -> (Plan<'a>, std::sync::Arc<Account>) {
    let account = Account::read(plan, &content::from_inputs(inputs), &Default::default())
        .unwrap_or_else(|e| panic!("the account reads: {e:?}"));
    let account = std::sync::Arc::new(account);
    let p = plan
        .with_authored(account.clone())
        .unwrap_or_else(|| plan.clone());
    (p, account)
}

// --- agreement with the engine's own verbs ---------------------------------

/// **Each form agrees with the engine's verb that writes the same cells**
/// (spec-0148 §11, acceptance 5): for `set`, `fill` and a cleared `fill`, a
/// campaign whose write is the verb and one whose write is the authored line
/// under a `run` at the same place give the same region events and the same
/// verdict. A box that covers a gate's region whole is also written on the
/// gate's own key (the decomposition of §4.2); those events are compared
/// apart, and named.
#[test]
fn each_form_agrees_with_the_engines_verb() {
    let anchors = [
        ("anchor/feet-west", [4, 1, 6]),
        ("anchor/feet-east", [5, 1, 6]),
        ("anchor/head-west", [4, 2, 6]),
        ("anchor/head-east", [5, 2, 6]),
        ("anchor/doorway", [4, 2, 6]),
        ("anchor/shelf", [1, 4, 1]),
    ];
    let dir = prefabs_with("agree", &anchors);
    let prefabs = PrefabRegistry::load_dir(&dir).unwrap();
    let gate = ([4, 65, 6], [5, 67, 6]);
    let set_all = |block: &str| -> (String, String) {
        let verb: Vec<String> = anchors[..4]
            .iter()
            .map(|(a, _)| {
                format!(r#"{{ "type": "set-block", "anchor": "{a}", "block": "{block}" }}"#)
            })
            .collect();
        let lines: Vec<String> = anchors[..4]
            .iter()
            .map(|(a, _)| format!("setblock {{{{pos:{a}}}}} {block}"))
            .collect();
        (verb.join(", "), lines.join("\n") + "\n")
    };
    let (stone_verb, stone_lines) = set_all("minecraft:stone");
    let (light_verb, light_lines) = set_all("minecraft:light");
    let cases: Vec<(&str, String, String)> = vec![
        ("set, walling the doorway", stone_verb, stone_lines),
        ("set, passable", light_verb, light_lines),
        (
            "fill, walling the doorway",
            r#"{ "type": "fill-region", "region": { "anchor": "anchor/doorway", "extent": [1, 1, 0] }, "block": "minecraft:stone" }"#.to_string(),
            "execute positioned {{pos:anchor/doorway}} run fill ~-1 ~-1 ~ ~1 ~1 ~ minecraft:stone\n".to_string(),
        ),
        (
            "fill, half the doorway",
            r#"{ "type": "fill-region", "region": { "anchor": "anchor/doorway", "extent": [0, 1, 0] }, "block": "minecraft:stone" }"#.to_string(),
            "execute positioned {{pos:anchor/doorway}} run fill ~ ~-1 ~ ~ ~1 ~ minecraft:stone\n".to_string(),
        ),
        (
            "cleared fill",
            r#"{ "type": "clear-region", "region": { "anchor": "anchor/shelf", "extent": [1, 0, 1] } }"#.to_string(),
            "execute positioned {{pos:anchor/shelf}} run fill ~-1 ~ ~-1 ~1 ~ ~1 minecraft:air\n".to_string(),
        ),
    ];
    let mut compared = 0;
    for (what, verb, line) in &cases {
        let by_verb = parse_hw(&quests_doc(&format!("{OPEN}, {verb}"), "anchor/exit", ""));
        let by_line = parse_hw(&quests_doc(&format!("{OPEN}, {RUN}"), "anchor/exit", ""));
        let p_verb = Plan::build(&by_verb, &prefabs).unwrap();
        let p_line = Plan::build(&by_line, &prefabs).unwrap();
        let (p_line, account) = authored_plan(&p_line, &inputs(line));
        assert!(!account.is_empty(), "{what}: the line is read");
        let e_verb = events_of(&p_verb);
        let (on_gate, e_line): (Vec<Ev>, Vec<Ev>) = events_of(&p_line)
            .into_iter()
            .partition(|e| e.0 == gate && e.1 != "Unseal");
        let (verb_gate, e_verb): (Vec<Ev>, Vec<Ev>) = e_verb
            .into_iter()
            .partition(|e| e.0 == gate && e.1 != "Unseal");
        assert_eq!(e_verb, e_line, "{what}: the same region events");
        assert!(verb_gate.is_empty(), "{what}: the verb writes no gate key");
        eprintln!(
            "{what}: {} event(s) agree; {} written on the gate's own key by the decomposition",
            e_verb.len(),
            on_gate.len()
        );
        let v_verb = verdict(&try_build(&by_verb, &dir, &BTreeMap::new()));
        let v_line = verdict(&try_build(&by_line, &dir, &inputs(line)));
        assert_eq!(v_verb, v_line, "{what}: the same verdict");
        eprintln!("{what}: both `{v_verb}`");
        compared += 1;
    }
    assert_eq!(compared, cases.len());
    let _ = std::fs::remove_dir_all(&dir);
}

// --- the vault ---------------------------------------------------------------

/// **The vault** (spec-0148 §13, acceptance 6): the doorway the world holds
/// shut is opened by one authored `fill` of air over `{{box:anchor/door}}`, run
/// by the keeper's talk, with no `open-gate` anywhere: the build ships and the
/// clear is a forced event on the gate's own key at the talk's step. With the
/// line deleted the far objective is refused (`DW0317`); with the line behind
/// a guard it is refused the same way, and the message names the function, the
/// line and the remedy.
#[test]
fn the_vault_is_shut_before_its_line_and_open_after() {
    let dir = prefabs_with("vault", &[]);
    let prefabs = PrefabRegistry::load_dir(&dir).unwrap();
    let c = parse_hw(&quests_doc(RUN, "anchor/exit", ""));
    let line = "fill {{box:anchor/door}} minecraft:air\n";
    let plan = Plan::build(&c, &prefabs).unwrap();
    let talk = plan.objective_steps["obj/talk"];
    let (p, _) = authored_plan(&plan, &inputs(line));
    assert!(
        p.region_events
            .iter()
            .any(|e| e.region == ([4, 65, 6], [5, 67, 6])
                && e.write == RegionWrite::Clear
                && e.is_forced()
                && e.fire_step == talk),
        "the clear reaches the gate's own key, forced, at the talk's step: {:#?}",
        events_of(&p)
    );
    let out = try_build(&c, &dir, &inputs(line)).expect("the vault opens on its line");
    let ledger: serde_json::Value =
        serde_json::from_slice(&out["validation/world-writes.json"]).unwrap();
    eprintln!("{}", ledger["line"].as_str().unwrap());
    assert_eq!(ledger["read"]["space"], 1, "{ledger:#}");
    assert_eq!(ledger["rows"][0]["standing"], "read");
    assert_eq!(ledger["rows"][0]["dated"][0]["step"], talk);
    assert_eq!(ledger["dated"]["roots"], 1);

    let (code, msg) = message(try_build(&c, &dir, &inputs("say the door stays\n")));
    assert_eq!(code, "DW0317", "{msg}");

    let guarded = "execute if entity @a run fill {{box:anchor/door}} minecraft:air\n";
    let r = try_build(&c, &dir, &inputs(guarded));
    let (code, msg) = message(r);
    assert_eq!(code, "DW0317", "{msg}");
    assert!(msg.contains(FILE) && msg.contains("line 1"), "{msg}");
    assert!(msg.contains("Date the write"), "{msg}");
    assert!(
        msg.contains("make the line certain") && msg.contains("move its condition"),
        "both remedies: {msg}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// --- a bridge an uncertain line lays -------------------------------------------

/// The stage-7 edit that takes the doorway's floor out of the built world:
/// `[4,64,6]..[5,64,6]` becomes oak fence, which a body neither passes
/// through nor stands on, so the only route needs floor laid at run time.
fn fence_the_doorway() -> String {
    serde_json::json!({
        "dsl_version": DSL_VERSION,
        "campaign_id": "hello-world",
        "stage": "world-edits",
        "content": { "batches": [ {
            "id": "batch/fence-the-doorway",
            "area": "area/keep",
            "note": "the built world has no floor in the doorway, only a rail",
            "edits": [
                { "verb": "select", "name": "region/doorway-floor", "shape": {
                    "kind": "box",
                    "frame": { "kind": "anchor-relative", "anchor": "anchor/doorstep" },
                    "min": [0, 0, 0], "max": [1, 0, 0] } },
                { "verb": "fill", "region": "region/doorway-floor", "recipe": {
                    "blocks": [ { "block": "minecraft:oak_fence", "weight": 1.0 } ] } }
            ]
        } ] }
    })
    .to_string()
}

/// **A floor only an uncertain line lays is no footing** (spec-0148 §3.1):
/// the doorway's floor is fenced in the built world and laid as planks at the
/// keeper's talk. Laid by a plain line it builds, as the engine's
/// `fill-region` there does; laid by the same line behind a guard it is
/// refused, and the message names the line and the remedy.
#[test]
fn a_floor_only_an_uncertain_line_lays_is_refused_with_its_remedy() {
    let dir = prefabs_with("bridge", &[("anchor/doorstep", [4, 0, 6])]);
    let edited = |talk: &str| {
        let mut raw = RawCampaign {
            world: hw("world.json"),
            npcs: hw("npcs.json"),
            classes: hw("classes.json"),
            quest_plan: hw("quest-plan.json"),
            quests: quests_doc(talk, "anchor/exit", ""),
            dialogue: hw("dialogue.json"),
            world_edits: None,
            geometry_brief: None,
            layout_graph: None,
            site_plan: None,
            detail_plan: None,
            design: None,
        };
        raw.world_edits = Some(fence_the_doorway());
        parse_campaign(&raw).expect("campaign parses")
    };
    let verb = r#"{ "type": "fill-region", "region": { "anchor": "anchor/doorstep", "extent": [1, 0, 0] }, "block": "minecraft:oak_planks" }"#;
    let by_verb = edited(&format!("{OPEN}, {verb}"));
    assert_eq!(verdict(&try_build(&by_verb, &dir, &BTreeMap::new())), "ok");
    let c = edited(&format!("{OPEN}, {RUN}"));
    let plain =
        "execute positioned {{pos:anchor/doorstep}} run fill ~-1 ~ ~ ~1 ~ ~ minecraft:oak_planks\n";
    try_build(&c, &dir, &inputs(plain)).expect("a floor laid by a plain line is footing");
    // A `return` before it may end the function: the line is uncertain.
    let guarded = format!("execute unless entity @a run return 0\n{plain}");
    let (code, msg) = message(try_build(&c, &dir, &inputs(&guarded)));
    assert_eq!(code, "DW0546", "{msg}");
    assert!(msg.contains(FILE) && msg.contains("line 2"), "{msg}");
    assert!(msg.contains("Date the write"), "{msg}");
    eprintln!("{code}: {msg}");
    let _ = std::fs::remove_dir_all(&dir);
}

// --- the codes ---------------------------------------------------------------

/// **`DW1171`** at validate: a write at a coordinate written as numbers;
/// silent once the target is a name.
#[test]
fn a_setblock_at_a_number_is_dw1171() {
    let c = parse_hw(&quests_doc(&format!("{OPEN}, {RUN}"), "anchor/exit", ""));
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let codes = |body: &str| -> Vec<String> {
        content::check(&c, &prefabs, &content::from_inputs(&inputs(body)))
            .0
            .into_iter()
            .map(|d| d.code.to_string())
            .collect()
    };
    assert_eq!(codes("setblock 4 65 6 minecraft:stone\n"), ["DW1171"]);
    assert!(codes("setblock {{pos:anchor/exit}} minecraft:stone\n").is_empty());
}

/// **`DW1176`** at the build: a `fill` of more cells than one command may
/// write, naming the count and the limit; the same box cut to the limit
/// builds past it.
#[test]
fn a_fill_too_large_for_one_command_is_dw1176() {
    let dir = prefabs_with("too-large", &[("anchor/far", [40, 30, 40])]);
    let c = parse_hw(&quests_doc(&format!("{OPEN}, {RUN}"), "anchor/exit", ""));
    // 41 × 21 × 41 = 35,301 cells, far above the room.
    let big = "execute positioned {{pos:anchor/far}} run fill ~ ~ ~ ~40 ~20 ~40 minecraft:air\n";
    let (code, msg) = message(try_build(&c, &dir, &inputs(big)));
    assert_eq!(code, "DW1176", "{msg}");
    assert!(msg.contains("35301") && msg.contains("32768"), "{msg}");
    // 41 × 19 × 41 = 31,939 cells.
    let fits = "execute positioned {{pos:anchor/far}} run fill ~ ~ ~ ~40 ~18 ~40 minecraft:air\n";
    assert_ne!(verdict(&try_build(&c, &dir, &inputs(fits))), "DW1176");
    let _ = std::fs::remove_dir_all(&dir);
}

/// **The Space arm of `DW1150`**: a write over the region of a timed gate,
/// a block the engine places and keeps, is refused at the build.
#[test]
fn a_fill_over_a_timed_gate_is_dw1150() {
    let dir = prefabs_with("kept", &[]);
    let timed = r#",
    "timed_gates": [ { "id": "timed-gate/inner-door", "gate": "anchor/door",
                       "open_ticks": 60, "closed_ticks": 40 } ]"#;
    let c = parse_hw(&quests_doc(RUN, "anchor/exit", timed));
    let (code, msg) = message(try_build(
        &c,
        &dir,
        &inputs("fill {{box:anchor/door}} minecraft:air\n"),
    ));
    assert_eq!(code, "DW1150", "{msg}");
    assert!(msg.contains("timed gate `timed-gate/inner-door`"), "{msg}");
    let _ = std::fs::remove_dir_all(&dir);
}

// --- the loaded span, the ledger, and the bounded write ------------------------

/// **A write lands in a loaded chunk** (spec-0148 §4.1): the columns of a
/// read write join the span `setup` holds loaded. And a write behind a guard
/// is bounded in `validation/world-writes.json`, with its reason.
#[test]
fn a_write_is_held_loaded_and_counted() {
    let dir = prefabs_with("span", &[("anchor/shelf", [1, 4, 1])]);
    let c = parse_hw(&quests_doc(&format!("{OPEN}, {RUN}"), "anchor/exit", ""));
    let body = "setblock {{pos:anchor/shelf}} minecraft:glass\nexecute if entity @a run setblock {{pos:anchor/shelf}} minecraft:glass\n";
    let out = try_build(&c, &dir, &inputs(body)).expect("builds");
    let setup: String = out
        .iter()
        .filter(|(p, _)| p.ends_with("/function/setup.mcfunction"))
        .map(|(_, b)| String::from_utf8_lossy(b).into_owned())
        .collect();
    assert!(setup.contains("forceload add 1 1 1 1"), "{setup}");
    let ledger: serde_json::Value =
        serde_json::from_slice(&out["validation/world-writes.json"]).unwrap();
    eprintln!("{}", ledger["line"].as_str().unwrap());
    assert_eq!(ledger["clauses"], 2);
    assert_eq!(ledger["read"]["space"], 1);
    assert_eq!(ledger["bounded"]["uncertain"], 1);
    let bounded = &ledger["rows"][1];
    assert_eq!(bounded["standing"], "bounded");
    assert!(
        bounded["reason"].as_str().unwrap().contains("uncertain"),
        "{bounded}"
    );
    assert_eq!(bounded["sha256"].as_str().unwrap().len(), 64);
    // A campaign whose content writes nothing prints the line with zeroes.
    let none = try_build(&c, &dir, &inputs("say nothing\n")).expect("builds");
    let ledger: serde_json::Value =
        serde_json::from_slice(&none["validation/world-writes.json"]).unwrap();
    assert_eq!(ledger["clauses"], 0);
    assert!(
        ledger["line"]
            .as_str()
            .unwrap()
            .starts_with("world-write binding: 0 write clause(s)"),
        "{ledger:#}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// --- a derived frame dated by the write that causes it ------------------------

/// **Water the story lays floods the floor from the step its line fires,
/// not before** (spec-0148 §5.1): a source of water set beside the keeper
/// spreads over the room's floor. Laid when the quest completes — after the
/// party has crossed the floor to the exit — the build stands: the spread is
/// a frame dated by the line that causes it. Laid at the keeper's talk, the
/// party stands in the water after it, and the build is refused. Undated, the first case is refused too: the spread walled the floor
/// from world load on.
#[test]
fn water_laid_by_the_story_floods_the_floor_only_after_its_line() {
    let dir = prefabs_with("flood", &[("anchor/well", [5, 1, 3])]);
    let line = "setblock {{pos:anchor/well}} minecraft:water\n";
    let at_end = quests_doc(OPEN, "anchor/exit", "").replace(
        r#""on_complete": [ { "type": "campaign-complete" } ]"#,
        &format!(r#""on_complete": [ {RUN}, {{ "type": "campaign-complete" }} ]"#),
    );
    assert!(at_end.contains(RUN), "the run is spliced into on_complete");
    let c = parse_hw(&at_end);
    try_build(&c, &dir, &inputs(line))
        .expect("water laid once the party is through floods nothing it crosses");
    let c = parse_hw(&quests_doc(&format!("{OPEN}, {RUN}"), "anchor/exit", ""));
    let (code, msg) = message(try_build(&c, &dir, &inputs(line)));
    assert!(
        msg.contains(FILE) || msg.contains("FLUID"),
        "{code}: the refusal is the water's: {msg}"
    );
    eprintln!("{code}: {msg}");
    let _ = std::fs::remove_dir_all(&dir);
}

// --- a solid body the content makes ---------------------------------------------

/// **A solid body the content makes is admitted, bounded by where it may
/// stand** (spec-0148 §8.4): a boat — `solid` in the body table — made in
/// the doorway is a frame over every cell its free-body reach covers, the
/// only way to the exit among them, so the build is refused, naming the line
/// that makes it; the same
/// boat made on the roof, off every way the party walks, builds. Before this
/// reading the line was refused as `DW1149` wherever it stood.
#[test]
fn a_solid_body_the_content_makes_is_bounded_by_where_it_may_stand() {
    let dir = prefabs_with(
        "boat",
        &[("anchor/doorway", [4, 1, 6]), ("anchor/roof", [5, 5, 5])],
    );
    let base = parse_hw(&quests_doc(&format!("{OPEN}, {RUN}"), "anchor/exit", ""));
    // What the loader reads of the content: the bodies its lines make.
    let loaded = |body: &str| {
        let mut c = base.clone();
        content::install_reads(&mut c, &content::from_inputs(&inputs(body)));
        c
    };
    let in_room = "summon minecraft:oak_boat {{pos:anchor/doorway}}\n";
    let c = loaded(in_room);
    assert_eq!(c.made_bodies.len(), 1, "{:?}", c.made_bodies);
    let checked = content::check(
        &c,
        &PrefabRegistry::load_dir(&dir).unwrap(),
        &content::from_inputs(&inputs(in_room)),
    )
    .0;
    assert!(
        checked.iter().all(|d| d.code.as_str() != "DW1149"),
        "a solid body is admitted at its line: {checked:?}"
    );
    let (code, msg) = message(try_build(&c, &dir, &inputs(in_room)));
    assert!(
        msg.contains("the solid `minecraft:oak_boat`") && msg.contains(FILE),
        "{code}: the walk is refused naming the boat's line: {msg}"
    );
    eprintln!("{code}: {msg}");
    let on_roof = "summon minecraft:oak_boat {{pos:anchor/roof}}\n";
    let r = try_build(&loaded(on_roof), &dir, &inputs(on_roof));
    assert_eq!(verdict(&r), "ok", "{:?}", r.err());
    let _ = std::fs::remove_dir_all(&dir);
}

// --- an undated effect on the party, or strike ------------------------------------

/// **An undated `affect-party` or `strike-here` is admitted and bounded**
/// (spec-0148 §8.3): behind a guard, each line is no longer `DW1149`; the
/// loader carries each as a bounded effect, never as a read under its `run`;
/// and the proof a strike can only hurt takes it as striking at its place at
/// any time — beside the keeper's post it is `DW0958`, naming the line,
/// although nothing dates it.
#[test]
fn an_undated_effect_or_strike_is_bounded_and_judged_where_it_can_hurt() {
    let dir = prefabs_with("bolt", &[("anchor/well", [5, 1, 3])]);
    let base = parse_hw(&quests_doc(&format!("{OPEN}, {RUN}"), "anchor/exit", ""));
    let blind = "execute if entity @a run effect give @a minecraft:blindness 10 1\n";
    let bolt = "execute if entity @a run summon minecraft:lightning_bolt {{pos:anchor/well}}\n";
    for body in [blind, bolt] {
        let d = content::check(
            &base,
            &PrefabRegistry::load_dir(&dir).unwrap(),
            &content::from_inputs(&inputs(body)),
        )
        .0;
        assert!(d.is_empty(), "`{body}` is admitted: {d:?}");
        let mut c = base.clone();
        content::install_reads(&mut c, &content::from_inputs(&inputs(body)));
        assert_eq!(
            c.bounded_effects
                .iter()
                .map(|b| b.line.as_str())
                .collect::<Vec<_>>(),
            [format!("{FILE}:1")],
            "`{body}` is carried bounded"
        );
        let mut read = false;
        delvewright_dsl::for_each_effect_root(&c, &mut |_, list| {
            read |= list.iter().any(
                |e| matches!(&e.verb, delvewright_dsl::Verb::Run { read, .. } if !read.is_empty()),
            );
        });
        assert!(!read, "`{body}` is installed under no `run`");
    }
    let mut c = base.clone();
    content::install_reads(&mut c, &content::from_inputs(&inputs(bolt)));
    let (code, msg) = message(try_build(&c, &dir, &inputs(bolt)));
    assert_eq!(code, "DW0958", "{msg}");
    assert!(msg.contains(&format!("{FILE}:1")), "{msg}");
    let _ = std::fs::remove_dir_all(&dir);
}

// --- an uncertain hand -----------------------------------------------------------

/// **An uncertain `hand` reaches the blocks a member may place** (spec-0148
/// §5.1, §9): a lily pad the content may hand, behind a guard, is a block a
/// member may place on water — a derived frame — although no proof leans on
/// the stack being held. The same stack never handed is not.
#[test]
fn a_lily_pad_an_uncertain_hand_may_give_is_one_a_member_may_place() {
    let base = parse_hw(&quests_doc(&format!("{OPEN}, {RUN}"), "anchor/exit", ""));
    let placed = |body: &str| {
        let mut c = base.clone();
        content::install_reads(&mut c, &content::from_inputs(&inputs(body)));
        delvec::compiler::mayhold::member_placed_blocks(&c)
    };
    assert!(placed("say nothing\n").is_empty());
    assert_eq!(
        placed("execute if entity @a run give @a minecraft:lily_pad\n"),
        ["minecraft:lily_pad"]
    );
    assert_eq!(
        placed("give @a minecraft:frogspawn 2\n"),
        ["minecraft:frogspawn"]
    );
}

// --- a content that writes no block ---------------------------------------------

/// **A dated `summon` in a function that lays no block is read and counted**
/// (spec-0148 §13): the account of the content's functions is carried even
/// when no line writes Space, so the ledger dates the clause by the `run`
/// that reaches it and counts the function — it was `1 unreached` in
/// `0 function(s)` while the account was dropped with the region model's
/// writes.
#[test]
fn a_dated_summon_with_no_block_written_is_read_and_its_function_counted() {
    let dir = prefabs_with("summon-only", &[("anchor/well", [5, 1, 3])]);
    let mut c = parse_hw(&quests_doc(&format!("{OPEN}, {RUN}"), "anchor/exit", ""));
    let body = "summon minecraft:marker {{pos:anchor/well}} {Tags:[\"well_mark\"]}\n";
    content::install_reads(&mut c, &content::from_inputs(&inputs(body)));
    let out = try_build(&c, &dir, &inputs(body)).expect("builds");
    let ledger: serde_json::Value =
        serde_json::from_slice(&out["validation/world-writes.json"]).unwrap();
    eprintln!("{}", ledger["line"].as_str().unwrap());
    assert_eq!(ledger["functions"], 1, "{ledger:#}");
    assert_eq!(ledger["rows"][0]["standing"], "read", "{ledger:#}");
    let _ = std::fs::remove_dir_all(&dir);
}
