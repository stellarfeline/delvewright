//! **Criterion 5 for the respawn seats** (spec-0151 §3; `DW0316`): a
//! checkpoint whose rest object has no safe standing cell within the seat
//! rule's radius is a shortfall of the seats' derivation (`nav::seats`),
//! refused by the proven build's `build/respawn-seats` with the code and the
//! words it has at the ground, and counted by a look build, which writes the
//! tree.
//!
//! The subject is hello-world with one `set-checkpoint` at `anchor/exit`,
//! built over a synthetic structure for its one piece (engine test data, as
//! the relight tests feed one): a stone floor at `walk_y - 1` with a pit
//! under the exit wide enough that no cell within the seat radius has floor.
//! The keeper's stand and the spawn keep their floor, so no check the bench
//! runs before the seats meets the pit first.

use crate::common;

use std::collections::BTreeMap;

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildFailure};
use delvec::compiler::load::load_campaign_dir;
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::PrefabRegistry;
use delvewright_dsl::parse_campaign;

/// The seat rule's radius (`nav::world::body::SNAP_RADIUS`): a pit this wide
/// round the rest object leaves no candidate seat with floor.
const RADIUS: i32 = 3;

/// The hello room's size and the exit's cell, from its metadata.
const SIZE: [i32; 3] = [11, 6, 11];
const EXIT: [i32; 3] = [5, 1, 8];

/// A gzipped structure: a stone floor over the room's footprint at `y = 0`,
/// open above, with no floor wherever `x` and `z` lie within [`RADIUS`] of
/// the exit.
fn floor_with_a_pit() -> Vec<u8> {
    use fastnbt::Value;
    let [sx, sy, sz] = SIZE;
    let mut blocks: Vec<Value> = Vec::new();
    for x in 0..sx {
        for z in 0..sz {
            if (x - EXIT[0]).abs() <= RADIUS && (z - EXIT[2]).abs() <= RADIUS {
                continue;
            }
            let mut c = std::collections::HashMap::new();
            c.insert(
                "pos".to_string(),
                Value::List(vec![Value::Int(x), Value::Int(0), Value::Int(z)]),
            );
            c.insert("state".to_string(), Value::Int(1));
            blocks.push(Value::Compound(c));
        }
    }
    let entry = |name: &str| {
        let registry = delvewright_dsl::blocks::BlockRegistry::v1_21_11();
        let verdict = registry.validate(name, &std::collections::BTreeMap::new());
        assert!(
            verdict.is_ok(),
            "the floor's `{name}` is not a block: {verdict:?}"
        );
        let mut c = std::collections::HashMap::new();
        c.insert("Name".to_string(), Value::String(name.to_string()));
        Value::Compound(c)
    };
    let mut root = std::collections::HashMap::new();
    root.insert("DataVersion".to_string(), Value::Int(4671));
    root.insert(
        "size".to_string(),
        Value::List(vec![Value::Int(sx), Value::Int(sy), Value::Int(sz)]),
    );
    root.insert(
        "palette".to_string(),
        Value::List(vec![entry("minecraft:air"), entry("minecraft:stone")]),
    );
    root.insert("blocks".to_string(), Value::List(blocks));
    root.insert("entities".to_string(), Value::List(vec![]));
    let raw = fastnbt::to_bytes(&Value::Compound(root)).unwrap();
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    std::io::Write::write_all(&mut gz, &raw).unwrap();
    gz.finish().unwrap()
}

#[test]
fn a_checkpoint_with_no_floor_beside_it_is_refused_by_the_seats_and_counted_by_a_look() {
    let loaded = load_campaign_dir(&common::hello_world_dir()).unwrap();
    let mut raw = loaded.raw.clone();
    let mut quests: serde_json::Value = serde_json::from_str(&raw.quests).unwrap();
    let talk = quests["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
        .as_array_mut()
        .expect("hello-world opens its door when the keeper is heard");
    talk.push(serde_json::json!({
        "type": "set-checkpoint",
        "anchor": "anchor/exit",
        "happening": { "verb": "learns", "text": "the party rests at the exit" }
    }));
    raw.quests = serde_json::to_string(&quests).unwrap();
    let campaign = parse_campaign(&raw).expect("hello-world with a checkpoint parses");
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let plan = Plan::build(&campaign, &prefabs).expect("plan builds");
    assert_eq!(
        plan.checkpoints.len(),
        1,
        "the subject declares one checkpoint"
    );
    let nbt = floor_with_a_pit();
    let structures: BTreeMap<String, Vec<u8>> = plan
        .areas
        .iter()
        .flat_map(|a| &a.pieces)
        .flat_map(|p| &p.templates)
        .map(|t| (t.structure_file.clone(), nbt.clone()))
        .collect();
    assert!(!structures.is_empty(), "the subject places a piece");
    let tree = CommandTree::v1_21_11();
    let proven = common::build_and_look(
        &plan,
        &loaded.inputs,
        &structures,
        &tree,
        &prefabs,
        None,
        &BTreeMap::new(),
    );
    let Err(BuildFailure::Diagnostic { code, message }) = proven else {
        panic!("the proven build did not refuse: {proven:?}");
    };
    assert_eq!(code, "DW0316", "{message}");
    assert!(
        message.contains("checkpoint `anchor/exit`")
            && message.contains("has no safe standing cell to seat a respawn on")
            && message.contains("no such cell lies within 3 blocks of it"),
        "the refusal is not the seat shortfall's words: {message}"
    );
    // The look build of the same inputs writes the tree and counts it.
    let (out, line) = emit::build_look(
        &plan,
        &loaded.inputs,
        &structures,
        &tree,
        &prefabs,
        None,
        &BTreeMap::new(),
    )
    .expect("a look build refuses no shortfall");
    assert!(out.contains_key("manifest.json"));
    assert!(
        line.contains("1 shortfall(s) left unrefused") && line.contains("DW0316: checkpoint"),
        "the look build did not count the seat shortfall: `{line}`"
    );
    eprintln!("respawn-seat binding: DW0316 refused by the proven build; the look build: {line}");
}
