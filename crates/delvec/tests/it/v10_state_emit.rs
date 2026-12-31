//! DSL v0.10 (spec-0031) end-to-end emission: a declared runtime datum becomes a
//! scoreboard objective on its declared holder, the three verbs write it, and the
//! numeric comparison reaches **every** gate consumer's emitted guard.
//!
//! The point of the file is the last clause. The comparison lives in the shared
//! gate rather than in the verb that first wanted it, and a surface that is
//! general in the type but reaches only one emitter is general on paper — so this
//! builds one campaign that gates on a datum at every consumer class the engine
//! has, and asserts the clause in each emitted guard. The binding count is
//! printed and asserted: `GateConsumer::COUNT` classes, all of them bound.
//!
//! One class cannot stand in that campaign: a loop (spec-0086) compiles only
//! over a corridor whose view closes inside identical bays, which `hello-room`
//! is not. Its numeric gate is bound by a second build, the `long-gallery`
//! fixture over the synthesised corridor ([`common::corridor`]), whose binding is
//! counted the same way and whose emitted guard is asserted beside the others —
//! so every class is still bound, by a campaign that can carry it.
//!
//! Built on the `cast-ledger` fixture (two quests, a cast ledger, a dialogue
//! tree) with the stages raised to 0.10.0, a `state` section added, and — via a
//! private prefab copy, exactly as `v06_traps` does — an `anchor/trap` so the
//! trap consumer can be bound too.

use crate::common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildOutput};
use delvec::compiler::load::{load_campaign_dir, parse_raw};
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::{FullEntityRegistry, FullItemRegistry, PrefabRegistry};
use delvewright_dsl::gate::{GateConsumer, for_each_gate};
use delvewright_dsl::validate_campaign_with;
use std::sync::LazyLock;

const NS: &str = "cast-ledger";

/// A private working directory per CALLER, not per file: the tests run in
/// parallel threads of one binary, and two of them sharing a scratch directory
/// is a race whose symptom is a missing file — an intermittent red, which is a
/// finding rather than something to re-run (CLAUDE.md).
fn tmp(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A private prefab copy whose `hello-room.json` gains an `anchor/trap` carrying
/// a restorable `trigger_block` — a gated trap's hardware obligation (`DW0363`)
/// holds for a numeric gate exactly as it does for a flag one.
/// The trap stands at `[5, 1, 7]`, one cell past the doorway: the door is a gate
/// region the compiler clears, so a trigger inside it is erased (`DW0917`), and
/// the trigger block is written by `common::plan_structures_with_trap_triggers`.
///
/// Materialized **once per process** behind a `OnceLock`, not once per test. The
/// library is 76 files, the four tests here are read-only over it, and copying it
/// four times in parallel is IO this binary does not need — IO that is enough, on
/// a CI disk, to widen a time-of-check/time-of-use window in a sibling test
/// binary doing the same thing (see `effect_root_walkers::prefabs_with_trap`).
/// One initializer, every other caller blocking on it, nothing destructive
/// running beside a read.
fn patched_prefabs() -> PathBuf {
    static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        // One copy per process: under a runner that runs each test as its own
        // process, a fixed name would be rebuilt under another reader.
        let dir = tmp(&format!("v10-state-prefabs-{}", std::process::id()));
        common::copy_dir_all(&common::prefabs_dir(), &dir);
        let path = dir.join("hello-room.json");
        let mut meta: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let anchors = meta
            .get_mut("anchors")
            .and_then(|a| a.as_object_mut())
            .unwrap();
        // A cell of air under the ceiling, out of every body's reach, for the
        // staged lethal volume (spec-0088) the eighth consumer class needs.
        anchors.insert(
            "anchor/rafter".to_string(),
            serde_json::json!({ "pos": [5, 4, 2] }),
        );
        anchors.insert(
            "anchor/trap".to_string(),
            serde_json::json!({
                "pos": [5, 1, 7],
                "dispenser": [4, 1, 10],
                "trigger_block": "minecraft:stone_pressure_plate"
            }),
        );
        std::fs::write(&path, serde_json::to_string_pretty(&meta).unwrap()).unwrap();
        dir
    })
    .clone()
}

static WORLD: LazyLock<String> = LazyLock::new(|| {
    common::at_dsl_version(
        r#"{
  "dsl_version": "%dsl_version%",
  "campaign_id": "cast-ledger",
  "stage": "world",
  "content": {
    "title": "The Keeper's Door",
    "theme": "A lonely keep at the edge of the moor.",
    "premise": "One locked door stands between you and the road home.",
    "seed": 20260729,
    "target_minutes": 5,
    "time": "noon",
    "horizon": { "base": "void", "attributes": { "audio/background_music": {} } },
    "weather": "clear",
    "difficulty": "normal",
    "respawn_wait": { "seconds": 10, "alone": false,
      "when": { "requires_state": [ { "state": "state/toll", "op": "at-least", "value": 2 } ] } },
    "areas": [ { "id": "area/keep", "name": "The Keep", "prefab": "prefab/hello-room" } ]
  }
}"#,
    )
});

/// Two data — one shared by the party, one held per player — read by a gate at
/// every consumer class the engine has, and written by all three verbs.
static QUESTS: LazyLock<String> = LazyLock::new(|| {
    common::at_dsl_version(
        r#"{
  "dsl_version": "%dsl_version%",
  "campaign_id": "cast-ledger",
  "stage": "quests",
  "content": {
    "state": [
      { "id": "state/toll", "scope": "party", "initial": 3,
        "note": "coins the keeper still wants before he stands aside" },
      { "id": "state/nerve", "scope": "player", "initial": 2,
        "note": "how much of your own nerve is left" }
    ],
    "guidance": { "compass": "shown", "announcements": "shown" },
    "conditions": [
      { "id": "condition/paid", "subject": "party",
        "test": ["if score {{score:state/toll}} matches ..0"] }
    ],
    "shops": [
      {
        "id": "shop/keeper-wares",
        "anchor": "spawn",
        "prop": { "block": "minecraft:stone_button[face=floor,facing=north]" },
        "title": "What the keeper will part with",
        "offers": [
          { "label": "A coin's worth of nerve",
            "tooltip": "Costs one coin.",
            "requires_state": [ { "state": "state/toll", "op": "at-least", "value": 1 } ],
            "effects": [
              { "type": "add-state", "state": "state/toll", "amount": -1 },
              { "type": "add-state", "state": "state/nerve", "amount": 1 }
            ] }
        ]
      }
    ],
    "pulses": [
      { "id": "pulse/the-hum", "sound": "block.bell.use", "at": { "anchor": "anchor/rafter" },
        "place": "area/keep", "every": 40, "floor": 0.5,
        "when": { "requires_state": [ { "state": "state/toll", "op": "at-least", "value": 2 } ] } }
    ],
    "lethal_volumes": [
      { "id": "lethal/the-draught", "region": { "anchor": "anchor/rafter", "extent": [0, 0, 0] },
        "message": "The draught under the rafters is colder than it should be.",
        "when": { "requires_state": [ { "state": "state/toll", "op": "at-least", "value": 2 } ] } }
    ],
    "traps": [
      {
        "id": "trap/step",
        "at": "anchor/trap",
        "trigger": "pressure-plate",
        "lethality": "nonlethal",
        "requires_state": [ { "state": "state/toll", "op": "at-least", "value": 1 } ],
        "payload": [ { "type": "narrate", "text": "The plate clicks under your boot." } ]
      }
    ],
    "triggers": [
      {
        "id": "trigger/coin-slot",
        "at": "anchor/latch",
        "on": { "on": "use" },
        "prop": { "block": "minecraft:stone_button[face=floor,facing=north]" },
        "answers": { "not_yet": "The slot wants a coin.", "done": "The slot has taken its coin." },
        "requires_state": [ { "state": "state/toll", "op": "at-least", "value": 1 } ],
        "effects": [ { "type": "add-state", "state": "state/toll", "amount": -1 } ]
      }
    ],
    "quests": [
      {
        "id": "quest/ask",
        "trigger": { "type": "campaign-start" },
        "objectives": [ { "type": "talk-to", "id": "obj/talk", "npc": "npc/keeper",
          "title": "Ask the keeper", "hint": "He bars the door." } ],
        "on_objective_complete": {
          "obj/talk": [
            { "type": "set-checkpoint", "anchor": "anchor/keeper-stand" },
            { "type": "set-state", "state": "state/toll", "value": 0 },
            { "type": "add-state", "state": "state/nerve", "amount": -1 },
            { "type": "open-gate",
              "when": { "requires_state": [ { "state": "state/toll", "op": "at-most", "value": 0 } ] }, "anchor": "anchor/door" }
          ]
        },
        "on_complete": [ { "type": "narrate", "text": "The bolt slides back." } ],
        "cast": {
          "npc/keeper": [
            { "at": "anchor/keeper-stand", "doing": "barring the door with his body",
              "dialogue": "dlg/greeting" },
            { "at": "anchor/keeper-stand", "doing": "counting the coins you handed over",
              "dialogue": "dlg/greeting",
              "requires_state": [ { "state": "state/nerve", "op": "at-most", "value": 0 } ] }
          ],
          "npc/sleeper": {
            "at": "anchor/exit", "doing": "wine-drowned sleep against the wall",
            "dialogue": "none"
          }
        }
      },
      {
        "id": "quest/leave",
        "trigger": { "type": "quest-complete", "quest": "quest/ask" },
        "objectives": [
          { "type": "when", "id": "obj/hush", "condition": "condition/paid",
            "title": "Hear the keep fall quiet", "hint": "The toll is paid.",
            "happening": { "text": "the keep falls quiet", "verb": "learns" },
            "where": [
              { "anchor": "anchor/exit",
                "when": { "requires_state": [ { "state": "state/toll", "op": "at-most", "value": 1 } ] } },
              { "anchor": "anchor/latch" }
            ] },
          { "type": "reach-anchor", "id": "obj/exit", "anchor": "anchor/exit", "radius": 2,
            "title": "Leave by the door", "hint": "The bolt is back.",
            "requires_state": [ { "state": "state/toll", "op": "at-most", "value": 0 } ] }
        ],
        "on_complete": [
          { "type": "clear-state", "state": "state/toll" },
          { "type": "campaign-complete" }
        ],
        "cast": {
          "npc/keeper": { "at": "anchor/keeper-stand", "doing": "standing aside, watching you go",
            "dialogue": "dlg/farewell" },
          "npc/sleeper": { "at": "anchor/exit", "doing": "dead asleep, past waking",
            "dialogue": "none" }
        }
      }
    ]
  }
}"#,
    )
});

static DIALOGUE: LazyLock<String> = LazyLock::new(|| {
    common::at_dsl_version(
        r#"{
  "dsl_version": "%dsl_version%",
  "campaign_id": "cast-ledger",
  "stage": "dialogue",
  "content": {
    "dialogues": [
      {
        "npc": "npc/keeper",
        "root": "dlg/greeting",
        "nodes": [
          {
            "id": "dlg/greeting",
            "text": "Halt. The door stays shut until the toll is paid.",
            "options": [
              { "label": "Stare him down.",
                "requires_state": [ { "state": "state/nerve", "op": "at-least", "value": 1 } ],
                "effects": [ { "type": "complete-objective", "objective": "obj/talk" } ] },
              { "label": "Pay what he asks.",
                "effects": [ { "type": "complete-objective", "objective": "obj/talk" } ] }
            ]
          },
          {
            "id": "dlg/farewell",
            "text": "Go on, then. The road is yours.",
            "options": [ { "label": "Farewell." } ]
          }
        ]
      },
      {
        "npc": "npc/sleeper",
        "root": "dlg/snore",
        "nodes": [ { "id": "dlg/snore", "text": "...mm. Not my watch.", "options": [] } ]
      }
    ]
  }
}"#,
    )
});

/// The consumer classes a gate in `campaign` carries a `requires_state` term at.
fn numeric_classes(campaign: &delvewright_dsl::Campaign) -> BTreeMap<&'static str, usize> {
    let mut per: BTreeMap<&'static str, usize> = BTreeMap::new();
    for_each_gate(campaign, &mut |site, gate| {
        if !gate.written().requires_state.is_empty() {
            *per.entry(site.consumer.label()).or_default() += 1;
        }
    });
    per
}

/// The second campaign: the `long-gallery` fixture, whose loop holds while
/// `state/crossings` is at most 1. Built once per process, read-only after.
static CORRIDOR: LazyLock<(BuildOutput, BTreeMap<&'static str, usize>)> = LazyLock::new(|| {
    let dir = common::compiler_fixtures_dir().join("long-gallery");
    let prefab_dir =
        common::corridor::gallery_prefabs("v10-state", &common::corridor::Cuts::default());
    let loaded = load_campaign_dir(&dir).unwrap();
    let campaign = parse_raw(&loaded.raw).expect("long-gallery parses");
    let prefabs = PrefabRegistry::load_dir(&prefab_dir).unwrap();
    let diags = validate_campaign_with(
        &campaign,
        &FullItemRegistry::v1_21_11(),
        &prefabs,
        &FullEntityRegistry::v1_21_11(),
    );
    assert!(
        diags.is_empty(),
        "long-gallery must validate clean: {diags:#?}"
    );
    let per = numeric_classes(&campaign);
    let plan = Plan::build(&campaign, &prefabs).expect("plan builds");
    let structures = common::plan_structures_with_trap_triggers(&plan, &prefab_dir);
    let out = emit::build(
        &plan,
        &loaded.inputs,
        &structures,
        &CommandTree::v1_21_11(),
        &prefabs,
        None,
        &BTreeMap::new(),
    )
    .expect("the corridor builds");
    (out, per)
});

/// Materialize the campaign and build it, returning `(output, binding ledger)`.
fn build(who: &str) -> (BuildOutput, delvewright_dsl::GateBinding) {
    build_from(who, QUESTS.as_str())
}

/// [`build`] with the quests document given.
fn build_from(who: &str, quests: &str) -> (BuildOutput, delvewright_dsl::GateBinding) {
    let dir = tmp(&format!("v10-state-campaign-{who}"));
    for f in common::STAGE_FILES {
        std::fs::copy(
            common::compiler_fixtures_dir().join("cast-ledger").join(f),
            dir.join(f),
        )
        .unwrap();
    }
    std::fs::write(dir.join("world.json"), WORLD.as_str()).unwrap();
    std::fs::write(dir.join("quests.json"), quests).unwrap();
    std::fs::write(dir.join("dialogue.json"), DIALOGUE.as_str()).unwrap();

    let prefab_dir = patched_prefabs();
    let loaded = load_campaign_dir(&dir).unwrap();
    let campaign = parse_raw(&loaded.raw).expect("v10-state parses");
    let prefabs = PrefabRegistry::load_dir(&prefab_dir).unwrap();
    let items = FullItemRegistry::v1_21_11();
    let entities = FullEntityRegistry::v1_21_11();
    let diags = validate_campaign_with(&campaign, &items, &prefabs, &entities);
    assert!(
        diags.is_empty(),
        "v10-state must validate clean: {diags:#?}"
    );

    // The binding ledger for the assertions below: how many gates this campaign
    // actually has, per consumer class. A class at zero would make every
    // assertion about it vacuous, which is why it is checked rather than assumed.
    let per = numeric_classes(&campaign);
    let binding = for_each_gate(&campaign, &mut |_, _| {});
    println!("gate binding: {}", binding.summary());
    // The loop class is bound by the corridor campaign and by no other: its
    // count is read off that campaign, never assumed.
    let corridor = &CORRIDOR.1;
    println!("corridor gate binding: {corridor:?}");
    // A play's gate is read by the proofs and emitted nowhere (spec-0147 §1):
    // it has no emitted guard for a comparison to reach, so it is outside this
    // file's quantifier, and the count left out is printed.
    let unemitted: Vec<&str> = GateConsumer::ALL
        .iter()
        .filter(|k| !k.emitted())
        .map(|k| k.label())
        .collect();
    println!(
        "gate classes with an emitted guard: {} of {}; left out, emitting none: {unemitted:?}",
        GateConsumer::COUNT - unemitted.len(),
        GateConsumer::COUNT
    );
    let unbound: Vec<&str> = GateConsumer::ALL
        .iter()
        .filter(|k| k.emitted())
        .filter(|k| {
            let bound_here = per.contains_key(k.label());
            let bound_there = **k == GateConsumer::Loop && corridor.contains_key(k.label());
            !(bound_here || bound_there)
        })
        .map(|k| k.label())
        .collect();
    assert!(
        unbound.is_empty(),
        "this fixture must carry a numeric gate at EVERY consumer class, or the assertions \
         below prove nothing about the classes it misses. Unbound: {unbound:?}"
    );

    let plan = Plan::build(&campaign, &prefabs).expect("plan builds");
    let structures = common::plan_structures_with_trap_triggers(&plan, &prefab_dir);
    let tree = CommandTree::v1_21_11();
    let out = emit::build(
        &plan,
        &loaded.inputs,
        &structures,
        &tree,
        &prefabs,
        None,
        &BTreeMap::new(),
    )
    .expect("every emitted command validates");
    (out, binding)
}

fn body<'a>(out: &'a BuildOutput, name: &str) -> &'a str {
    let path = format!("datapack/data/{NS}/function/{name}.mcfunction");
    std::str::from_utf8(
        out.get(&path)
            .unwrap_or_else(|| panic!("missing fn {name}")),
    )
    .unwrap()
}

/// Everything emitted, as one string — for the assertions that only care that a
/// clause reached the datapack somewhere.
fn all_functions(out: &BuildOutput) -> String {
    out.iter()
        .filter(|(p, _)| p.ends_with(".mcfunction"))
        .map(|(p, b)| format!("### {p}\n{}\n", String::from_utf8_lossy(b)))
        .collect()
}

/// A declared datum becomes one scoreboard objective; a `party` datum is seeded
/// at world init and a `player` datum on each player's first tick.
#[test]
fn a_declared_datum_gets_an_objective_and_its_initial() {
    let (out, _) = build("seed");
    let setup = body(&out, "setup");
    assert!(
        setup.contains("scoreboard objectives add dw.s_toll dummy"),
        "the party datum needs its objective:\n{setup}"
    );
    assert!(
        setup.contains("scoreboard objectives add dw.s_nerve dummy"),
        "the per-player datum needs its objective too:\n{setup}"
    );
    // Party scope: seeded once, at world init, on the party holder.
    assert!(
        setup.contains("scoreboard players set #party dw.s_toll 3"),
        "a party datum is seeded in setup:\n{setup}"
    );
    assert!(
        !setup.contains("dw.s_nerve 2"),
        "a per-player datum cannot be seeded at world init — no player exists yet:\n{setup}"
    );
    // Player scope: seeded per player, once, driven from the tick.
    let seed = body(&out, "state_seed");
    assert!(
        seed.contains("scoreboard players set @s dw.s_nerve 2")
            && seed.contains("tag @s add dw_state"),
        "the per-player seed writes the initial then tags the player:\n{seed}"
    );
    assert!(
        body(&out, "tick")
            .contains("execute as @a[tag=!dw_state] run function cast-ledger:state_seed"),
        "the seed runs for any player who has not had it"
    );
}

/// The three verbs lower to `scoreboard players set/add/remove` against the
/// datum's declared holder. `clear-state` writes the declared initial rather than
/// resetting the score — an absent score would satisfy a `not-equals` gate.
#[test]
fn the_three_verbs_write_the_declared_holder() {
    let (out, _) = build("verbs");
    let all = all_functions(&out);
    assert!(
        all.contains("scoreboard players set #party dw.s_toll 0"),
        "set-state writes an absolute value:\n{all}"
    );
    assert!(
        all.contains("scoreboard players remove #party dw.s_toll 1"),
        "a negative add-state lowers by `remove`:\n{all}"
    );
    assert!(
        all.contains("scoreboard players set #party dw.s_toll 3"),
        "clear-state returns the datum to its declared initial (3), not to an absent score"
    );
}

/// **The generality claim, at the emitter.** The comparison reaches the emitted
/// guard of every gate consumer — not only the one that first wanted it.
#[test]
fn the_comparison_reaches_every_consumers_guard() {
    let (out, binding) = build("guards");
    println!("emission binding: {}", binding.summary());

    // 1. objective — the activation guard on the tick, a party predicate.
    let all = all_functions(&out);
    assert!(
        all.contains("if score #party dw.s_toll matches ..0"),
        "an objective's activation guard must carry the comparison:\n{all}"
    );

    // 2. effect — the per-effect gate wrapping the `open-gate` fill.
    let talk = body(&out, "complete_o_talk");
    assert!(
        talk.contains("if score #party dw.s_toll matches ..0 run fill"),
        "a gated effect's command must be wrapped in the comparison:\n{talk}"
    );

    // 3. trigger — the arming gate on the press's dispatch (spec-0117).
    let press = body(&out, "press_coin_slot");
    assert!(
        press.contains(
            "if score #party dw.s_toll matches 1.. run function cast-ledger:trig_coin_slot"
        ),
        "a trigger's arming gate must carry the comparison:\n{press}"
    );

    // 4. trap — armed and disarmed on the numeric transition.
    assert!(
        all.contains("trap_gate_on_step") && all.contains("trap_gate_off_step"),
        "a numerically gated trap gets the same arming machinery a flag-gated one does"
    );
    assert!(
        all.contains(
            "unless score #party dw.s_toll matches 1.. run function cast-ledger:trap_gate_off_step"
        ),
        "the trap disarms the moment the comparison stops holding:\n{all}"
    );

    // 5. dialogue option — per-player availability, so a `player`-scoped datum
    //    is read from the acting player rather than from the party holder.
    let dmask = body(&out, "dmask_keeper_greeting");
    assert!(
        dmask.contains("if score @s dw.s_nerve matches 1.."),
        "a dialogue option's availability must carry the comparison, on `@s`:\n{dmask}"
    );
    let talk_fn = all_functions(&out);
    assert!(
        talk_fn.contains("unless score @s dw.s_nerve matches 1.. run return fail"),
        "the option's `/trigger` handler must be inert while the comparison fails"
    );

    // 6. cast placement — per-player scene selection.
    let cast = body(&out, "cast_keeper");
    assert!(
        cast.contains("if score @s dw.s_nerve matches ..0"),
        "a cast placement's branch gate must carry the comparison:\n{cast}"
    );

    // 8. loop — the poll's guard, on the corridor campaign (see the module doc).
    let poll = std::str::from_utf8(
        CORRIDOR
            .0
            .get("datapack/data/long-gallery/function/loop_gallery_poll.mcfunction")
            .expect("the loop's poll is emitted"),
    )
    .unwrap();
    assert!(
        poll.starts_with("execute if score #party dw.s_crossings matches ..1 as @e["),
        "a loop's poll must carry the comparison before it selects a body:\n{poll}"
    );

    // 7. lethal volume — the tick guard of a volume live from a story stage
    //    (spec-0088), a party predicate.
    let draught = body(&out, "lethal_the_draught_tick");
    assert_eq!(
        draught.trim_end(),
        "execute if score #party dw.s_toll matches 2.. run function cast-ledger:lethal_the_draught",
        "a staged volume's guard must carry the comparison"
    );

    // 10. pulse — the tick's open edge and the beat's own guard (spec-0102),
    //     party predicates.
    let tick = body(&out, "tick");
    assert!(
        tick.lines().any(|l| l
            == "execute if score #party dw.s_toll matches 2.. unless score #pulse_the_hum dw.sys \
                matches 1 run function cast-ledger:pulse_the_hum"),
        "a pulse's open edge must carry the comparison:\n{tick}"
    );
    let hum = body(&out, "pulse_the_hum");
    assert!(
        hum.contains("execute if score #party dw.s_toll matches 2.. run playsound ")
            && hum.contains(
                "execute unless score #party dw.s_toll matches 2.. run scoreboard players set \
                 #pulse_the_hum dw.sys 0"
            ),
        "a pulse's beat and its clearing line must carry the comparison:\n{hum}"
    );

    // 12. a place of a `where` list — which place the compass points at
    //     (spec-0154), a party predicate.
    let aim = body(&out, "compass_aim_first_hush");
    assert!(
        aim.starts_with(
            "execute if score #party dw.s_toll matches ..1 run return run function \
             cast-ledger:compass_aim {"
        ),
        "a guided place's gate must carry the comparison:\n{aim}"
    );

    // 13. respawn wait — read once, as the member comes back (spec-0157), a
    //     party predicate: shut, they are seated at once, before anything
    //     else is asked; open, the lines below it start the wait.
    let begin = body(&out, "rw_begin");
    let (shut, open) = begin
        .split_once('\n')
        .expect("rw_begin has a gate and a wait");
    assert_eq!(
        shut,
        "execute unless score #party dw.s_toll matches 2.. run return run function \
         cast-ledger:cp_respawn_fire",
        "a respawn wait's gate must carry the comparison"
    );
    assert!(
        !open.contains("dw.s_toll")
            && open.contains("run return run function cast-ledger:rw_start"),
        "the wait is started where the gate let the member through:\n{open}"
    );
}

/// The negation is the same range under the other keyword, so a gate and its
/// shut-condition can never disagree about what the number means.
#[test]
fn a_shut_condition_is_the_same_range_negated() {
    let (out, _) = build("negate");
    let all = all_functions(&out);
    assert!(
        all.contains("if score #party dw.s_toll matches 1..")
            && all.contains("unless score #party dw.s_toll matches 1.."),
        "both readings of `at-least 1` must be the same range:\n{all}"
    );
    // A pulse and a lethal volume are written open, the respawn wait only shut:
    // the same datum and the same comparison are the same range in all three.
    assert!(
        body(&out, "lethal_the_draught_tick").contains("if score #party dw.s_toll matches 2.. ")
            && body(&out, "rw_begin").contains("unless score #party dw.s_toll matches 2.. "),
        "the respawn wait's shut form must be the open range negated:\n{all}"
    );
}

/// A trap gated only by a numeric term whose declared initial FAILS the gate
/// starts disarmed: `trap_gate_init`, which `setup_finish` runs before the
/// first tick, reads the same terms the tick does. Seeding the sentinel from
/// `requires_flags` alone armed it, and the trap was live for the first tick.
#[test]
fn a_trap_whose_state_gate_fails_at_world_start_starts_disarmed() {
    let trap_gate = r#""requires_state": [ { "state": "state/toll", "op": "at-least", "value": 1 } ],
        "payload": [ { "type": "narrate", "text": "The plate clicks under your boot." } ]"#;
    assert_eq!(
        QUESTS.matches(trap_gate).count(),
        1,
        "the trap's gate is in the fixture"
    );
    // `state/toll` starts at 3; the trap now wants 5 or more.
    let quests = QUESTS.replace(
        trap_gate,
        &trap_gate.replace(r#""value": 1 }"#, r#""value": 5 }"#),
    );
    let (out, _) = build_from("trap-init-shut", &quests);
    assert!(
        body(&out, "setup_finish").contains("function cast-ledger:trap_gate_init"),
        "setup must seed the gate"
    );
    let init = body(&out, "trap_gate_init");
    assert!(
        init.lines().any(|l| l.trim()
            == "execute if score #trapgate_step dw.sys matches 1 unless score #party dw.s_toll matches 5.. run function cast-ledger:trap_gate_off_step"),
        "the world-start seed must shut a trap whose state term fails at the declared \
         initial:\n{init}"
    );
}
