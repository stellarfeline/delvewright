//! **A condition and the signal rule meet in one world** (spec-0145 ×
//! spec-0146). Two places the two features touch:
//!
//! - what a `when` trigger writes is a write of the world the build writes,
//!   so the signal rule (`DW1047`) judges it as it judges every other
//!   runtime write: an origin it lays in reach of a reader is refused;
//! - a trap held by a condition the engine does not lean on is fired by the
//!   engine's own command, behind the trap's gate, and the gate reads the
//!   condition's score: the shot leaves only while the condition holds.

use crate::common;
use crate::conditions::cond_campaign;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use delvec::compiler::blockstate::interned;
use delvec::compiler::plan::{Plan, condition_score};
use delvec::compiler::registry::PrefabRegistry;
use delvec::compiler::signal;
use serde_json::json;

/// The block the `when` trigger lays: an origin in every state.
const ORIGIN: &str = "minecraft:redstone_block";

/// **A `when` trigger's write is judged by the signal rule**: the hello-world
/// campaign with one `when` trigger over a story-only condition, whose effect
/// fills the exit's cell with a block of redstone. The rule's writes carry
/// that block, named by the trigger that lays it; a lamp standing beside the
/// cell is refused with `DW1047` naming the write, and the same lamp out of
/// reach passes.
#[test]
fn what_a_when_trigger_writes_is_a_world_the_signal_rule_judges() {
    let dir = cond_campaign(
        "signal-when",
        json!([{"id": "condition/c", "subject": "party",
                "test": ["if score {{score:flag/talked}} matches 1"]}]),
        |q| {
            q["content"]["triggers"] = json!([{
                "id": "trigger/w",
                "on": {"on": "when", "condition": "condition/c"},
                "effects": [{
                    "type": "fill-region",
                    "region": {"anchor": "anchor/exit", "extent": [0, 0, 0]},
                    "block": ORIGIN
                }]
            }]);
        },
    );
    let c = common::campaign_at(&dir);
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let plan = Plan::build(&c, &prefabs).expect("plan builds");
    let writes = signal::model_writes(&plan, &interned(BTreeMap::new()), &[], &[]);
    // The trigger's own write, by its pointer; the region model may date the
    // same block to a step of the path as well, which is a second write of it.
    let w = writes
        .iter()
        .find(|w| {
            w.block == ORIGIN && w.label == "`fill-region` at `/content/triggers/0/effects/0`"
        })
        .unwrap_or_else(|| panic!("the trigger's write reaches the rule: {writes:#?}"));
    let cell = w.region.0;
    let lamp = |at: [i32; 3]| {
        let mut m = BTreeMap::new();
        m.insert(at, "minecraft:redstone_lamp".to_string());
        interned(m)
    };
    let (b, refused) = signal::prove(&lamp([cell[0] + 1, cell[1], cell[2]]), &writes);
    let refused = refused.unwrap_or_else(|| panic!("a lamp beside the laid block passes: {b:?}"));
    assert_eq!(refused.code.to_string(), "DW1047", "{}", refused.message);
    assert!(refused.message.contains(ORIGIN), "{}", refused.message);
    let (b, passed) = signal::prove(&lamp([cell[0] + 40, cell[1], cell[2]]), &writes);
    assert!(
        passed.is_none(),
        "a lamp out of reach is refused: {passed:?}"
    );
    eprintln!("the `when` trigger's write at {cell:?} judged; binding out of reach: {b:?}");
}

/// The emitted function `name` of a built tree, by its file name.
fn function(out: &Path, name: &str) -> String {
    let path = out.join(format!("datapack/data/gallery/function/{name}.mcfunction"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Every function line of a built tree that runs `trap_fire_plate`.
fn fires(out: &Path) -> Vec<String> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "mcfunction") {
                out.push(p);
            }
        }
    }
    let mut files = Vec::new();
    walk(&out.join("datapack"), &mut files);
    files.sort();
    files
        .iter()
        .flat_map(|f| {
            std::fs::read_to_string(f)
                .unwrap()
                .lines()
                .filter(|l| l.ends_with("run function gallery:trap_fire_plate"))
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// **A trap held by an opaque condition fires by command only while it
/// holds**: the gallery's primary with `trap/plate` (the march's dispenser)
/// held by `condition/count-kept`, a score the campaign's own function keeps
/// and the engine does not lean on. The plate's detector carries the gate's
/// guard, which the primary's ungated plate does not; the gate's tick shuts
/// the trap when the condition's score fails; and the fire still performs
/// the dispenser's act by command.
#[test]
fn a_trap_held_by_an_opaque_condition_fires_by_command_behind_its_gate() {
    let base = common::gallery_primary_built();
    let guard = "if score #trapgate_plate dw.sys matches 1 ";
    let open = fires(base);
    assert_eq!(open.len(), 1, "one detector fires the plate: {open:#?}");
    assert!(
        !open[0].contains(guard),
        "the primary's plate is ungated: {}",
        open[0]
    );

    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("condition-signal-trap");
    let _ = std::fs::remove_dir_all(&dir);
    let (campaign, prefabs) = common::gallery_primary_at(&dir.join("gallery"));
    common::patch_file(&campaign.join("quests.json"), |q| {
        let plate = q["content"]["traps"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|t| t["id"] == "trap/plate")
            .expect("the gallery declares trap/plate");
        plate["requires_conditions"] = json!(["condition/count-kept"]);
    });
    let out = dir.join("build");
    let r = std::process::Command::new(env!("CARGO_BIN_EXE_delvec"))
        .arg("build")
        .arg(&campaign)
        .arg("-o")
        .arg(&out)
        .arg("--prefabs")
        .arg(&prefabs)
        .output()
        .unwrap();
    assert!(
        r.status.success(),
        "the held plate builds:\n{}",
        String::from_utf8_lossy(&r.stderr)
    );
    let held = fires(&out);
    assert_eq!(held.len(), 1, "one detector fires the plate: {held:#?}");
    assert!(
        held[0].contains(guard),
        "the detector reads the gate: {}",
        held[0]
    );
    let score = condition_score("condition/count-kept");
    let gate = function(&out, "trap_gate_tick");
    assert!(
        gate.lines().any(|l| l.contains(&score)
            && l.contains("unless score")
            && l.ends_with("run function gallery:trap_gate_off_plate")),
        "the gate shuts the plate when `{score}` fails:\n{gate}"
    );
    let fired = function(&out, "trap_fire_plate");
    assert!(
        fired
            .lines()
            .any(|l| l.ends_with("run function gallery:trap_dispense_plate")),
        "the fire performs the dispenser's act:\n{fired}"
    );
    eprintln!("held: `{}`", held[0]);
}
