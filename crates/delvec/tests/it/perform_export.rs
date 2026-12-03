//! spec-0150 round 3 — **the export the performer reads**: a fixture campaign
//! that holds every collapsed verb form it can, built by the binary, its
//! exported paths and waypoints committed under `harness/test/fixtures/`
//! byte for byte (rebuilt with `DELVEC_BLESS=1`), and held to what §3 says
//! of them: each form of §5's table counted, every stance of every `perform`
//! step the destination of a waypoint leg in path order, and two builds one
//! set of bytes.
//!
//! The room is one stone box written here (`perform-yard`): the vehicle
//! bay's wide pool with two crates taken from a boat, the keeper west of it,
//! and an east yard past the far shore holding a torch and a lever pressed
//! as objectives, a sign used, a plate stepped on, a spyglass raised, an
//! axolotl scooped, two levers, a plate and a target a `when` reads.

use crate::common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use delvewright_dsl::DSL_VERSION;
use serde_json::{Value, json};

const ROOM: &str = "perform-yard";
const SIZE: [i32; 3] = [33, 9, 9];

/// The blocks of the room: a shell of stone, the floor the course `y = 3`,
/// the pool `x = 4..=16` three deep, and the yard's blocks.
fn cells() -> Vec<([i32; 3], &'static str)> {
    let [sx, sy, sz] = SIZE;
    let mut by: BTreeMap<[i32; 3], &'static str> = BTreeMap::new();
    for x in 0..sx {
        for z in 0..sz {
            for y in 0..sy {
                let shell = x == 0 || x == sx - 1 || z == 0 || z == sz - 1;
                let pool = (4..=16).contains(&x) && !shell && (1..=3).contains(&y);
                if pool {
                    by.insert([x, y, z], "minecraft:water[level=0]");
                } else if y < 4 || y == sy - 1 || shell {
                    by.insert([x, y, z], "minecraft:stone");
                }
            }
        }
    }
    // The two crates out on the water.
    by.insert([11, 4, 4], "minecraft:barrel[facing=up,open=false]");
    by.insert([11, 4, 6], "minecraft:barrel[facing=up,open=false]");
    // The plate a step trigger watches.
    by.insert([27, 4, 2], "minecraft:stone_pressure_plate[powered=false]");
    // The `when`'s blocks: a lever to throw, a lever to leave, a plate to
    // stand on, a target to hit.
    by.insert(
        [21, 4, 6],
        "minecraft:lever[face=floor,facing=north,powered=false]",
    );
    by.insert(
        [22, 4, 7],
        "minecraft:lever[face=floor,facing=north,powered=false]",
    );
    by.insert([25, 4, 6], "minecraft:stone_pressure_plate[powered=false]");
    by.insert([31, 4, 1], "minecraft:stone");
    by.insert([31, 5, 1], "minecraft:target[power=0]");
    for x in [3, 7, 11, 15, 19, 23, 27, 30] {
        for z in [2, 6] {
            by.insert([x, sy - 1, z], "minecraft:glowstone");
        }
    }
    by.into_iter().collect()
}

fn anchors() -> Value {
    json!({
        "spawn": { "pos": [2, 4, 4], "facing": "east", "role": "entry" },
        "anchor/keeper-stand": { "pos": [3, 4, 6], "facing": "east" },
        "anchor/near-dock": { "pos": [5, 3, 3] },
        "anchor/near-dock-two": { "pos": [5, 3, 6] },
        "anchor/bay": { "pos": [9, 3, 4] },
        "anchor/crate": { "pos": [11, 4, 4] },
        "anchor/crate-alongside": { "pos": [10, 3, 4] },
        "anchor/crate-two": { "pos": [11, 4, 6] },
        "anchor/crate-two-alongside": { "pos": [12, 3, 6] },
        "anchor/far-shore": { "pos": [19, 4, 4] },
        "anchor/torch": { "pos": [21, 4, 2] },
        "anchor/lever-press": { "pos": [23, 4, 2] },
        "anchor/sign": { "pos": [25, 4, 2] },
        "anchor/plate-step": { "pos": [27, 4, 2] },
        "anchor/spy": { "pos": [29, 4, 3] },
        "anchor/axo": { "pos": [28, 4, 6] },
        "lever-a": { "pos": [21, 4, 6] },
        "lever-b": { "pos": [22, 4, 7] },
        "plate-a": { "pos": [25, 4, 6] },
        "target-a": { "pos": [31, 5, 1] },
        "anchor/exit": { "pos": [30, 4, 4] }
    })
}

/// The quests document: one quest whose objectives, in order, each make a
/// form of §5's table, chained by `after` and by flags the triggers set.
fn quests() -> String {
    format!(
        r#"{{
  "dsl_version": "{DSL_VERSION}",
  "campaign_id": "hello-world",
  "stage": "quests",
  "content": {{
    "actors": [
      {{ "id": "actor/axo", "entity": "minecraft:axolotl", "anchor": "anchor/axo",
         "facing": "south",
         "answers": {{ "touched": "The axolotl blinks.", "struck": "The axolotl curls away." }} }}
    ],
    "conditions": [
      {{ "id": "condition/thrown", "subject": "party",
         "test": ["if block {{{{pos:lever-a}}}} minecraft:lever[powered=true]"] }},
      {{ "id": "condition/hit", "subject": "party",
         "test": ["if block {{{{pos:target-a}}}} minecraft:target[power=15]"] }},
      {{ "id": "condition/stood", "subject": "party",
         "test": ["if block {{{{pos:plate-a}}}} minecraft:stone_pressure_plate[powered=true]"] }},
      {{ "id": "condition/left", "subject": "party",
         "test": ["unless block {{{{pos:lever-b}}}} minecraft:lever[powered=true]"] }}
    ],
    "quests": [
      {{
        "id": "quest/open-the-door",
        "trigger": {{ "type": "campaign-start" }},
        "objectives": [
          {{ "type": "talk-to", "id": "obj/talk", "npc": "npc/keeper" }},
          {{ "type": "collect", "id": "obj/crate", "item": "minecraft:cod", "count": 1,
             "anchor": "anchor/crate-alongside", "holder": "anchor/crate",
             "after": ["obj/talk"], "requires_flags": ["flag/struck"], "ride": "vehicle/gull" }},
          {{ "type": "collect", "id": "obj/crate-two", "item": "minecraft:salmon", "count": 1,
             "anchor": "anchor/crate-two-alongside", "holder": "anchor/crate-two",
             "after": ["obj/crate"], "ride": "vehicle/gull", "limit": {{ "ticks": 2400 }} }},
          {{ "type": "reach-anchor", "id": "obj/shore", "anchor": "anchor/far-shore",
             "radius": 1, "after": ["obj/crate-two"] }},
          {{ "type": "interact", "id": "obj/torch", "anchor": "anchor/torch",
             "prop": {{ "block": "minecraft:torch" }}, "after": ["obj/shore"],
             "title": "Touch the torch",
             "answers": {{ "not_yet": "The torch is cold.", "done": "The torch is lit." }} }},
          {{ "type": "interact", "id": "obj/lever", "anchor": "anchor/lever-press",
             "prop": {{ "block": "minecraft:lever[face=floor,facing=north]" }},
             "after": ["obj/torch"], "title": "Pull the lever",
             "answers": {{ "not_yet": "The lever is stuck.", "done": "The lever is down." }} }},
          {{ "type": "reach-anchor", "id": "obj/signed", "anchor": "anchor/sign", "radius": 2,
             "after": ["obj/lever"], "requires_flags": ["flag/signed", "flag/stepped", "flag/spied"] }},
          {{ "type": "collect", "id": "obj/scoop", "item": "minecraft:axolotl_bucket", "count": 1,
             "anchor": "anchor/exit", "gathered": true, "after": ["obj/signed"],
             "title": "Scoop the axolotl", "hint": "Into a bucket." }},
          {{ "type": "when", "id": "obj/thrown", "condition": "condition/thrown",
             "after": ["obj/scoop"],
             "happening": {{ "text": "the lever is thrown", "verb": "learns" }} }},
          {{ "type": "when", "id": "obj/hit", "condition": "condition/hit",
             "after": ["obj/thrown"],
             "happening": {{ "text": "an arrow strikes the target", "verb": "learns" }} }},
          {{ "type": "when", "id": "obj/stood", "condition": "condition/stood",
             "after": ["obj/hit"],
             "happening": {{ "text": "the party stands on the plate", "verb": "learns" }} }},
          {{ "type": "when", "id": "obj/left", "condition": "condition/left",
             "after": ["obj/stood"],
             "happening": {{ "text": "the other lever stays down", "verb": "learns" }} }},
          {{ "type": "reach-anchor", "id": "obj/exit", "anchor": "anchor/exit", "radius": 1,
             "after": ["obj/left"] }}
        ],
        "on_objective_complete": {{
          "obj/talk": [
            {{ "type": "set-flag", "flag": "flag/talked" }},
            {{ "type": "give-item", "item": "minecraft:water_bucket", "count": 1, "carrier": "one" }},
            {{ "type": "spawn-actor", "actor": "actor/axo",
               "happening": {{ "verb": "arrives", "text": "the axolotl is set out" }} }}
          ]
        }},
        "on_complete": [ {{ "type": "campaign-complete" }} ]
      }}
    ],
    "triggers": [
      {{ "id": "trigger/strike-keeper", "on": {{ "on": "strike-npc", "npc": "npc/keeper" }},
         "requires_flags": ["flag/talked"],
         "answers": {{ "not_yet": "The keeper steps back.", "done": "The keeper nods." }},
         "effects": [ {{ "type": "set-flag", "flag": "flag/struck" }} ] }},
      {{ "id": "trigger/sign", "at": "anchor/sign", "on": {{ "on": "use" }},
         "prop": {{ "block": "minecraft:oak_sign[rotation=0]" }},
         "answers": {{ "done": "Already read." }},
         "effects": [ {{ "type": "set-flag", "flag": "flag/signed" }} ] }},
      {{ "id": "trigger/step", "at": "anchor/plate-step", "on": {{ "on": "step" }},
         "effects": [ {{ "type": "set-flag", "flag": "flag/stepped" }} ] }},
      {{ "id": "trigger/spy", "at": "anchor/spy",
         "on": {{ "on": "use-item", "item": "minecraft:spyglass", "range": 2 }},
         "effects": [ {{ "type": "set-flag", "flag": "flag/spied" }} ] }}
    ],
    "vehicles": [
      {{ "id": "vehicle/gull", "entity": "minecraft:oak_boat",
         "at": {{ "anchor": "anchor/near-dock" }},
         "bounds": {{ "anchor": "anchor/bay", "extent": [8, 3, 4] }} }},
      {{ "id": "vehicle/tern", "entity": "minecraft:oak_boat",
         "at": {{ "anchor": "anchor/near-dock-two" }},
         "bounds": {{ "anchor": "anchor/bay", "extent": [8, 3, 4] }} }}
    ]
  }}
}}"#
    )
}

/// Write the campaign and its library under `root`.
fn write(root: &Path) -> (PathBuf, PathBuf) {
    let _ = std::fs::remove_dir_all(root);
    let lib = root.join("prefabs");
    common::write_single_prefab(&lib, ROOM, SIZE, &cells(), anchors());
    let dir = common::campaign_bound_to(&root.join("campaign"), ROOM);
    common::patch_file(&dir.join("world.json"), |v| {
        v["content"]["areas"][0]["mitigation"] = json!("night-vision");
    });
    common::patch_file(&dir.join("classes.json"), |v| {
        for c in v["content"]["classes"].as_array_mut().unwrap() {
            c["kit"].as_array_mut().unwrap().extend([
                json!({ "item": "minecraft:bow", "count": 1 }),
                json!({ "item": "minecraft:arrow", "count": 32 }),
                json!({ "item": "minecraft:spyglass", "count": 1 }),
            ]);
        }
    });
    std::fs::write(dir.join("quests.json"), quests()).unwrap();
    common::declare_story_dir(&dir);
    (dir, lib)
}

/// The fixture written once, its campaign and its library.
fn written() -> (PathBuf, PathBuf) {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("perform-export")
        .join(format!("fixture-{}", std::process::id()));
    write(&root)
}

/// One build of the written fixture by the binary into `out-<tag>`: its
/// output tree and its stdout.
fn build((dir, lib): &(PathBuf, PathBuf), tag: &str) -> (PathBuf, String) {
    let out = dir.parent().unwrap().join(format!("out-{tag}"));
    let _ = std::fs::remove_dir_all(&out);
    let r = std::process::Command::new(env!("CARGO_BIN_EXE_delvec"))
        .arg("build")
        .arg(dir)
        .arg("-o")
        .arg(&out)
        .arg("--prefabs")
        .arg(lib)
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    assert!(r.status.success(), "the fixture does not build:\n{text}");
    (out, text)
}

fn read(p: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(p).unwrap_or_else(|e| panic!("{p:?}: {e}"))).unwrap()
}

/// The exported paths of a build: the critical path and every world path, by
/// file name, with its waypoints where it has them.
fn paths(out: &Path) -> Vec<(String, Value, Option<Value>)> {
    let mut v = vec![(
        "critical-path.json".to_string(),
        read(&out.join("critical-path.json")),
        out.join("validation/critical-path-waypoints.json")
            .is_file()
            .then(|| read(&out.join("validation/critical-path-waypoints.json"))),
    )];
    let mut worlds: Vec<PathBuf> = std::fs::read_dir(out.join("validation"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("world-path-") && n.ends_with(".json"))
        })
        .collect();
    worlds.sort();
    for p in worlds {
        let name = p.file_name().unwrap().to_str().unwrap().to_string();
        let slug = name
            .trim_start_matches("world-path-")
            .trim_end_matches(".json")
            .to_string();
        let wp = out.join(format!("validation/world-waypoints-{slug}.json"));
        v.push((name, read(&p), wp.is_file().then(|| read(&wp))));
    }
    v
}

/// **Every stance is a waypoint leg's destination, in path order** (spec-0150
/// §3): walking the path's `perform` steps, each input's `stand` that is not
/// where the body already is, and is not made aboard, granted or reached by a
/// carry,
/// is the last waypoint of the next leg of `waypoints` not yet consumed. The
/// count of stances held and of stances a carry reaches, returned.
pub fn stances_are_leg_ends(path: &Value, waypoints: &Value) -> Result<(usize, usize), String> {
    let legs: Vec<[i64; 3]> = waypoints["legs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|l| l["waypoints"].as_array()?.last().cloned())
        .filter_map(|c| serde_json::from_value(c).ok())
        .collect();
    let mut cursor = 0usize;
    let (mut held, mut carried) = (0usize, 0usize);
    let mut here: Option<[i64; 3]> = None;
    let mut aboard = false;
    for (i, s) in path["steps"].as_array().into_iter().flatten().enumerate() {
        if s["action"] != "perform" {
            // A step the performer does not make: its own position, if any,
            // is the end of a leg the cursor passes.
            if let Some(p) = s
                .get("pos")
                .and_then(|p| serde_json::from_value::<[i64; 3]>(p.clone()).ok())
            {
                if let Some(k) = legs[cursor..].iter().position(|c| *c == p) {
                    cursor += k + 1;
                }
                here = Some(p);
            }
            continue;
        }
        for (j, input) in s["steps"].as_array().into_iter().flatten().enumerate() {
            match input["do"].as_str() {
                Some("mount") => aboard = true,
                Some("dismount") => aboard = false,
                _ => {}
            }
            let Some(stand) = input
                .get("stand")
                .and_then(|c| serde_json::from_value::<[i64; 3]>(c.clone()).ok())
            else {
                continue;
            };
            if input.get("aboard").is_some() && input["do"] != "mount" {
                here = Some(stand);
                continue;
            }
            // A granted `go` puts the body at its stance by command, a carry
            // with no walked leg into it; a granted act is applied where the
            // body stands and moves it nowhere.
            if input["granted"] == true {
                if input["do"] == "go" && here != Some(stand) {
                    carried += 1;
                    here = Some(stand);
                }
                continue;
            }
            if here == Some(stand) || aboard {
                continue;
            }
            match legs[cursor..].iter().position(|c| *c == stand) {
                Some(k) => {
                    cursor += k + 1;
                    held += 1;
                }
                None if s["transport"].is_array()
                    || j > 0 && s["steps"][j - 1]["do"] == "dismount" =>
                {
                    carried += 1;
                }
                None => {
                    return Err(format!(
                        "step {i} input {j} stands at {stand:?}, which no leg from waypoint leg \
                         {cursor} on ends at"
                    ));
                }
            }
            here = Some(stand);
        }
    }
    Ok((held, carried))
}

/// **The perform fixture**: built, every form of §5 it holds counted against
/// the table, every stance a leg's destination, two builds one set of bytes,
/// and the paths and waypoints the harness's parser is held to committed byte
/// for byte (`DELVEC_BLESS=1` rewrites them).
#[test]
fn the_perform_fixture_holds_the_collapsed_forms() {
    let fixture = written();
    let (a, text) = build(&fixture, "a");
    let line = text
        .lines()
        .find(|l| l.contains("perform binding"))
        .unwrap_or_else(|| panic!("no perform binding line:\n{text}"));
    println!("{line}");
    let forms = delvec::compiler::plan::perform::FORMS;
    let present: Vec<&str> = forms
        .iter()
        .copied()
        .filter(|f| !line.contains(&format!("{f} 0,")) && !line.contains(&format!("{f} 0)")))
        .collect();
    println!(
        "fixture forms: {} of {} present: {present:?}",
        present.len(),
        forms.len()
    );
    // The six forms the gallery came to hold last: this fixture holds each
    // too, so the export is proven on them without the gallery.
    for f in [
        "interact:box",
        "trigger:use-box",
        "trigger:step",
        "trigger:strike-npc",
        "trigger:use-item",
        "expire:seat",
    ] {
        assert!(present.contains(&f), "the fixture holds no `{f}`: {line}");
    }
    // Every stance a leg's destination, on every path.
    let exported = paths(&a);
    let (mut held, mut carried) = (0, 0);
    for (name, path, wp) in &exported {
        let Some(wp) = wp else {
            continue;
        };
        let (h, c) = stances_are_leg_ends(path, wp).unwrap_or_else(|e| panic!("{name}: {e}"));
        held += h;
        carried += c;
    }
    println!(
        "stances: {held} the destination of a waypoint leg, {carried} reached by a carry, over {} path(s)",
        exported.len()
    );
    assert!(held > 0, "no stance bound");
    // Two builds, one set of bytes.
    let (b, _) = build(&fixture, "b");
    let mut files = 0;
    for e in walk(&a) {
        let rel = e.strip_prefix(&a).unwrap();
        assert_eq!(
            std::fs::read(&e).unwrap(),
            std::fs::read(b.join(rel)).unwrap_or_default(),
            "{rel:?} differs between two builds"
        );
        files += 1;
    }
    assert_eq!(files, walk(&b).len());
    println!("two builds: {files} file(s), byte-identical");
    // The fixtures the harness's parser is held to: the critical path with
    // its waypoints, and each world path that holds a form the critical path
    // does not, each the build's own bytes but for the `dsl_version` the
    // path and the waypoints echo (held by name, `tools/lib/version_sites.py`).
    let harness = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../harness/test/fixtures");
    let mut want: Vec<(String, String)> = Vec::new();
    let echo = |v: &Value| -> String {
        let mut v = v.clone();
        assert_eq!(v["version"], json!(DSL_VERSION));
        v["version"] = json!("dsl_version");
        serde_json::to_string_pretty(&v).unwrap() + "\n"
    };
    want.push((
        "critical-path-format-23-built.json".to_string(),
        echo(&exported[0].1),
    ));
    want.push((
        "critical-path-format-23-built-waypoints.json".to_string(),
        echo(
            &serde_json::from_slice(
                &std::fs::read(a.join("validation/critical-path-waypoints.json")).unwrap(),
            )
            .unwrap(),
        ),
    ));
    for (name, path, _) in &exported[1..] {
        if path.to_string().contains("\"expire\"") {
            want.push((
                format!("{}-format-23-built.json", name.trim_end_matches(".json")),
                echo(path),
            ));
        }
    }
    for (name, body) in &want {
        let fixture = harness.join(name);
        if std::env::var_os("DELVEC_BLESS").is_some() {
            std::fs::write(&fixture, body).unwrap();
        }
        let have = std::fs::read_to_string(&fixture).unwrap_or_default();
        assert!(
            &have == body,
            "harness/test/fixtures/{name} is not this build's; rebuild it with DELVEC_BLESS=1"
        );
    }
    println!(
        "fixtures: {:?}",
        want.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>()
    );
}

/// Every file under `dir`, in path order.
fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}
