//! **Where content writes the world meets a trial** (spec-0148 beside
//! spec-0149): the pairs the two features make, each held on a campaign that
//! carries both.
//!
//! * A trial starts from the world as the dated writes leave it: the
//!   establishment completes each step in front of the play by the engine's
//!   own completion function, and that function calls the campaign's own
//!   function a `run` names, so a dated authored write is laid on the trial's
//!   server exactly as on a player's. The premise covers the shipped
//!   `content/`, so a moved line moves the premise and the key.
//! * A write of the bundle that answers the play is the engine's own to the
//!   watch whether the engine's verb lays it or a campaign line a `run`
//!   reaches does (spec-0148 §4.2: a `run` is a write's sixth spelling).
//! * A `when` step's `sets` beside a play's establishment: the establishment
//!   lays the state each `stays` row leaves, by the line a condition drive
//!   lays it with, in front of the step's completion function, and lays no
//!   `while` or `lapses` row, whose state has passed by the next step.
//!
//! Every campaign is the hello-world fixture of `play_proof` with its play.

use crate::content_copy::{build, tree};
use crate::play_proof::{CLAUSE, campaign, the_play};

use std::collections::BTreeMap;

use delvec::compiler::trial::pack;
use serde_json::{Value, json};

/// One build's tree.
struct Built {
    files: BTreeMap<String, Vec<u8>>,
}

impl Built {
    fn json(&self, rel: &str) -> Value {
        self.files
            .get(rel)
            .and_then(|b| serde_json::from_slice(b).ok())
            .unwrap_or(Value::Null)
    }

    fn text_of(&self, rel: &str) -> String {
        String::from_utf8(self.files.get(rel).cloned().unwrap_or_default()).unwrap()
    }

    /// The trial plan's one row.
    fn row(&self) -> Value {
        self.json(pack::PLAN)["trials"][0].clone()
    }

    /// The datapack's function file whose resource location is `rl`.
    fn function(&self, rl: &str) -> Option<String> {
        let (ns, path) = rl.split_once(':')?;
        let key = format!("datapack/data/{ns}/function/{path}.mcfunction");
        self.files.contains_key(&key).then(|| self.text_of(&key))
    }
}

/// The play campaign with `function` holding `body` under `content/`, a `run`
/// of it in the bundle `at` (an objective's completion), built.
fn built(name: &str, at: &str, function: &str, body: &str) -> Built {
    let run = json!({"type": "run", "function": function});
    let at = at.to_string();
    let dir = campaign(&format!("wwt-{name}"), the_play(), CLAUSE, move |q| {
        let bundles = &mut q["content"]["quests"][0]["on_objective_complete"];
        match bundles.get_mut(&at).and_then(Value::as_array_mut) {
            Some(b) => b.push(run),
            None => bundles[&at] = json!([run]),
        }
    });
    let f = dir.join(format!("content/function/{function}.mcfunction"));
    std::fs::create_dir_all(f.parent().unwrap()).unwrap();
    std::fs::write(&f, body).unwrap();
    let out = dir.with_extension("out");
    let _ = std::fs::remove_dir_all(&out);
    let o = build(&dir, &out);
    let text = String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr);
    assert!(o.status.success(), "the build refused:\n{text}");
    let files = tree(&out);
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&out);
    Built { files }
}

/// Every function a line of `body` calls, as `ns:path`.
fn calls(body: &str) -> Vec<String> {
    body.lines()
        .filter_map(|l| l.split(" function ").nth(1).or(l.strip_prefix("function ")))
        .map(|r| r.split_whitespace().next().unwrap_or("").to_string())
        .collect()
}

/// Whether `from` reaches a function whose text holds `needle`, by any chain
/// of calls in the datapack.
fn reaches(b: &Built, from: &str, needle: &str) -> bool {
    let mut seen = std::collections::BTreeSet::new();
    let mut todo = vec![from.to_string()];
    while let Some(f) = todo.pop() {
        if !seen.insert(f.clone()) {
            continue;
        }
        let Some(body) = b.function(&f) else { continue };
        if body.contains(needle) {
            return true;
        }
        todo.extend(calls(&body));
    }
    false
}

/// The line a dated authored write lays at the talk: the door's own box
/// cleared, which the keeper's word clears in the same beat.
const CLEAR_DOOR: &str = "fill {{box:anchor/door}} minecraft:air\n";

/// **A trial starts from the world the dated writes leave.** The authored
/// `fill` at the talk is read and dated at the talk's step; the trial's
/// establishment completes the talk by its completion function, which calls
/// the campaign's own function, whose shipped line is the `fill` with its
/// name expanded. A moved line moves the premise and the key and not the
/// test's bytes.
#[test]
fn a_trial_starts_from_the_world_the_dated_writes_leave() {
    let b = built("establish", "obj/talk", "mark", CLEAR_DOOR);
    let ledger = b.json("validation/world-writes.json");
    eprintln!("{}", ledger["line"].as_str().unwrap_or("no ledger line"));
    assert_eq!(ledger["read"]["space"], 1, "{ledger:#}");
    assert_eq!(ledger["rows"][0]["standing"], "read", "{ledger:#}");
    let row = b.row();
    let kebab = row["pack"].as_str().unwrap().trim_start_matches("trials/");
    let establish = b.text_of(&format!(
        "trials/{kebab}/data/dw_trial/function/{kebab}/establish_0.mcfunction"
    ));
    let talk = establish
        .lines()
        .find(|l| l.contains("complete_o_talk"))
        .unwrap_or_else(|| panic!("the establishment completes no talk:\n{establish}"));
    eprintln!("the establishment's talk: {talk}");
    let complete = calls(talk).pop().expect("the talk's line calls a function");
    assert!(
        reaches(&b, &complete, "fill "),
        "the talk's completion `{complete}` reaches no authored `fill`"
    );
    // The premise covers the shipped `content/`: a moved line moves it.
    let moved = built(
        "establish-moved",
        "obj/talk",
        "mark",
        "fill {{box:anchor/door}} minecraft:cave_air\n",
    );
    let m = moved.row();
    eprintln!(
        "a moved line: premise {} trial {} key {}",
        m["premise"] != row["premise"],
        m["trial_sha256"] != row["trial_sha256"],
        m["key"] != row["key"]
    );
    assert_ne!(m["premise"], row["premise"]);
    assert_ne!(m["key"], row["key"]);
    assert_eq!(m["trial_sha256"], row["trial_sha256"]);
}

/// **A write that answers the play is the engine's own to the watch**,
/// spelled as the engine's verb or as a campaign line a `run` reaches: a
/// `set-block` of air at the latch in the exit's completion bundle and the
/// same cell cleared by an authored `setblock` under a `run` there exclude
/// the same cells from the comparison.
#[test]
fn a_write_that_answers_the_play_is_the_engines_own_either_way() {
    let base = built("watch-base", "obj/exit", "land", "say nothing is laid\n").row();
    let line = built(
        "watch-line",
        "obj/exit",
        "land",
        "setblock {{pos:anchor/latch}} minecraft:air\n",
    )
    .row();
    let verb = {
        let dir = campaign("wwt-watch-verb", the_play(), CLAUSE, |q| {
            q["content"]["quests"][0]["on_objective_complete"]["obj/exit"] = json!([
                {"type": "set-block", "anchor": "anchor/latch", "block": "minecraft:air"}
            ]);
        });
        let out = dir.with_extension("out");
        let _ = std::fs::remove_dir_all(&out);
        let o = build(&dir, &out);
        assert!(
            o.status.success(),
            "{}",
            String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr)
        );
        let b = Built { files: tree(&out) };
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&out);
        b.row()
    };
    for (what, r) in [("nothing", &base), ("the line", &line), ("the verb", &verb)] {
        eprintln!("{what}: watch {}", r["watch"]);
    }
    let engine = |r: &Value| r["watch"]["engine"].as_u64().unwrap();
    assert!(
        engine(&verb) > engine(&base),
        "the verb's cell is not in the watch's boxes, so this pair binds nothing"
    );
    assert_eq!(
        line["watch"], verb["watch"],
        "a write the answering bundle lays is the engine's own whichever spelling lays it"
    );
}

/// **A `when` step's `sets` beside a play's establishment**: a trial of a
/// play performed after a `when` step starts from the world the party leaves
/// it in. The establishment lays the state each `stays` row leaves — the
/// lever thrown — by the one line a condition drive lays an entry with
/// (`entry::state_line`, spec-0148 §7.2), in front of the step's completion
/// function; a `while` row — a plate stood on — is not laid, its state gone
/// once the body steps off. The binding: the step carries two rows, one of
/// each hold.
#[test]
fn the_establishment_lays_what_a_when_steps_stays_rows_leave() {
    use delvec::compiler::plan::{Drive, EntrySet, Plan, Step, WhenOf, drives_of_path, establish};
    use delvec::compiler::registry::PrefabRegistry;
    use delvewright_dsl::blockshape::{Hold, PlayerInput};
    let c = crate::content_space::parse_hw(&crate::content_space::quests_doc(
        crate::content_space::OPEN,
        "anchor/exit",
        "",
    ));
    let prefabs = PrefabRegistry::load_dir(&crate::common::prefabs_dir()).unwrap();
    let plan = Plan::build(&c, &prefabs).unwrap();
    let lever = EntrySet {
        anchor: "anchor/lever".to_string(),
        cell: [3, 65, 3],
        block: "minecraft:lever".to_string(),
        input: PlayerInput::Use,
        property: "powered".to_string(),
        value: "true".to_string(),
        hold: Hold::Stays,
    };
    let plate = EntrySet {
        anchor: "anchor/plate".to_string(),
        cell: [5, 65, 3],
        block: "minecraft:stone_pressure_plate".to_string(),
        input: PlayerInput::Touch,
        property: "powered".to_string(),
        value: "true".to_string(),
        hold: Hold::While,
    };
    let step = Step::When {
        of: WhenOf::Objective("obj/pulled".to_string()),
        place: None,
        pos: Some([3, 65, 4]),
        items: Vec::new(),
        hand: None,
        sets: vec![lever.clone(), plate],
    };
    let Step::When { sets, .. } = &step else {
        unreachable!()
    };
    eprintln!("the step sets {} block(s)", sets.len());
    assert_eq!(sets.len(), 2);
    let drives = drives_of_path(&plan, std::slice::from_ref(&step), 1, &BTreeMap::new());
    assert_eq!(
        drives,
        vec![
            Drive::Set(lever),
            Drive::Objective {
                id: "obj/pulled".to_string(),
                flags: Vec::new()
            }
        ]
    );
    let lines = establish("hello_world", "@s", &drives);
    eprintln!("{lines:?}");
    assert_eq!(
        lines,
        vec![
            "setblock 3 65 3 minecraft:lever[powered=true] strict".to_string(),
            "execute as @s run function hello_world:complete_o_pulled".to_string(),
        ],
        "the lever is left thrown in front of the completion, and the plate is not laid"
    );
}

/// **The path's format beside the trial's reader of the path.** The trial
/// reads the walked steps the build exports, not the exported file: its
/// row's `at.position` is the walked step the play is performed in front
/// of. At format 23 (spec-0150 §3) the play's `perform` step stands in front
/// of the `when` step it is for, itself a `perform` step of the verb; the
/// row's position is the play step's own index in the exported file less the
/// plays exported before it — every collapsed step keeps its own index.
#[test]
fn the_trials_position_is_the_exported_paths_at_format_23() {
    let b = built("format", "obj/talk", "mark", CLEAR_DOOR);
    let path = b.json("critical-path.json");
    eprintln!("format {}", path["format_version"]);
    assert_eq!(
        path["format_version"],
        delvec::compiler::plan::CRITICAL_PATH_FORMAT_VERSION
    );
    let steps = path["steps"].as_array().unwrap();
    for (i, s) in steps.iter().enumerate() {
        eprintln!("{i}: {}", s["action"]);
    }
    let row = b.row();
    eprintln!("at {}", row["at"]);
    let plays: Vec<usize> = steps
        .iter()
        .enumerate()
        .filter(|(_, s)| s["action"] == "perform" && s["of"]["play"].is_string())
        .map(|(i, _)| i)
        .collect();
    assert_eq!(plays.len(), 1, "{path:#}");
    assert_eq!(row["at"]["position"], json!(plays[0]), "{}", row["at"]);
    assert_eq!(steps[plays[0] + 1]["of"]["verb"], "when", "{path:#}");
    assert_eq!(steps[plays[0]]["of"]["play"], "play/run-the-laps");
}
