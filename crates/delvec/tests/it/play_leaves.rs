//! **A leaf a play presses is opened by its presses alone** (spec-0147
//! §5.2): a door, a trapdoor and a fence gate each stand in the one way into a
//! passage, and a play that presses one is walked to its near side and left
//! there, every press aimed at the leaf as the presses before it leave it.
//! Where the play is reached only through the leaf, the path, the record and
//! the build's line say so, and the trial begins the step as the walk leaves
//! it.
//!
//! Every campaign is the hello-world fixture of `play_proof`, its latch cell
//! walled on both sides and the leaf in it, over a niche or a way through.

use crate::content_copy::{build, tree};
use crate::play_proof::{CLAUSE, campaign, the_play};

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// Each kind of leaf: its name, and the block or blocks the latch cell and the
/// one over it hold.
const LEAVES: [(&str, &str, Option<&str>); 3] = [
    (
        "door",
        "minecraft:oak_door[facing=north,half=lower,hinge=left,open=false,powered=false]",
        Some("minecraft:oak_door[facing=north,half=upper,hinge=left,open=false,powered=false]"),
    ),
    (
        "trapdoor",
        "minecraft:oak_trapdoor[facing=north,half=bottom,open=false,powered=false,waterlogged=false]",
        None,
    ),
    (
        "fence-gate",
        "minecraft:oak_fence_gate[facing=north,in_wall=false,open=false,powered=false]",
        None,
    ),
];

struct Built {
    text: String,
    files: BTreeMap<String, Vec<u8>>,
}

impl Built {
    fn json(&self, rel: &str) -> Value {
        self.files
            .get(rel)
            .and_then(|b| serde_json::from_slice(b).ok())
            .unwrap_or_else(|| panic!("no `{rel}`"))
    }

    /// The exported steps of the play.
    fn steps(&self) -> Vec<Value> {
        self.json("critical-path.json")["steps"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["of"]["play"].is_string())
            .expect("the path performs the play")["steps"]
            .as_array()
            .unwrap()
            .clone()
    }

    /// The `play leaves:` line.
    fn line(&self) -> String {
        self.text
            .lines()
            .find(|l| l.contains("play leaves:"))
            .unwrap_or_else(|| panic!("no leaves line:\n{}", self.text))
            .to_string()
    }

    /// The trial's test.
    fn trial(&self) -> String {
        String::from_utf8(
            self.files["trials/run-the-laps/data/dw_trial/test/run-the-laps.mcfunction"].clone(),
        )
        .unwrap()
    }

    /// Every walked leg that crosses `cell`, with the leaves it opens.
    fn legs_over(&self, cell: &Value) -> Vec<Value> {
        self.json("validation/critical-path-waypoints.json")["legs"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|l| l["use_gates"].as_array().is_some_and(|g| g.contains(cell)))
            .cloned()
            .collect()
    }
}

/// The campaign with `leaf` in its latch cell and `steps` as its play; `bars`
/// keeps the gate between the rooms and carves the wall behind the leaf, so
/// the leaf stands in the one way between them. Without it the leaf shuts a
/// niche.
fn with_leaf(
    name: &str,
    (kind, lower, upper): (&str, &str, Option<&str>),
    steps: Value,
    bars: bool,
) -> Built {
    let mut p = the_play();
    p["steps"] = steps;
    let dir = campaign(&format!("leaf-{name}-{kind}"), p, CLAUSE, |q| {
        if bars {
            q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
                .as_array_mut()
                .unwrap()
                .retain(|e| e["type"] != "open-gate");
        }
    });
    let frame = json!({"kind": "piece-local", "piece": 0, "prefab": "prefab/hello-room"});
    let mut edits = Vec::new();
    let mut lay = |id: &str, min: [i32; 3], max: [i32; 3], block: Option<&str>| {
        let region = format!("region/{id}");
        edits.push(json!({"verb": "select", "name": region, "shape": {
            "kind": "box", "frame": frame, "min": min, "max": max}}));
        edits.push(match block {
            Some(b) => json!({"verb": "fill", "region": region,
                "recipe": {"blocks": [{"block": b, "weight": 1.0}]}}),
            None => json!({"verb": "carve", "region": region}),
        });
    };
    lay("west-jamb", [1, 1, 5], [1, 2, 5], Some("minecraft:stone"));
    lay("east-jamb", [3, 1, 5], [3, 2, 5], Some("minecraft:stone"));
    lay("lintel", [1, 3, 5], [3, 3, 5], Some("minecraft:stone"));
    if bars {
        lay("passage", [2, 1, 6], [2, 2, 6], None);
    }
    lay("leaf", [2, 1, 5], [2, 1, 5], Some(lower));
    if let Some(b) = upper {
        lay("leaf-top", [2, 2, 5], [2, 2, 5], Some(b));
    }
    let doc = json!({
        "dsl_version": delvewright_dsl::DSL_VERSION, "campaign_id": "hello-world",
        "stage": "world-edits",
        "content": {"batches": [{"id": "batch/the-leaf", "area": "area/keep", "edits": edits}]}
    });
    std::fs::write(
        dir.join("world-edits.json"),
        serde_json::to_vec_pretty(&doc).unwrap(),
    )
    .unwrap();
    let out = dir.with_extension("out");
    let _ = std::fs::remove_dir_all(&out);
    let o = build(&dir, &out);
    let text = String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr);
    assert!(o.status.success(), "{name} {kind} refused:\n{text}");
    Built {
        text,
        files: tree(&out),
    }
}

/// The play that opens, shuts and opens the leaf again.
fn thrice() -> Value {
    json!([
        {"do": "go", "to": "anchor/latch"},
        {"do": "use-block", "at": "anchor/latch"},
        {"do": "wait", "ticks": 5},
        {"do": "use-block", "at": "anchor/latch"},
        {"do": "wait", "ticks": 5},
        {"do": "use-block", "at": "anchor/latch"},
    ])
}

/// **The walk stops before the leaf, and each press is aimed at it as it
/// stands**: the `go` to the leaf's own cell and every press stand on the near
/// side, no leg opens the leaf, the path states shut, open, shut, and a leaf
/// whose outline turns with it is aimed at where it then is. The trial stands
/// its body in the same cell.
#[test]
fn a_play_opens_the_leaf_it_presses_by_its_presses_alone() {
    for leaf in LEAVES {
        let b = with_leaf("near", leaf, thrice(), false);
        let steps = b.steps();
        let presses: Vec<&Value> = steps.iter().filter(|s| s["do"] == "use-block").collect();
        assert_eq!(presses.len(), 3, "{steps:#?}");
        let cell = presses[0]["target"]["cell"].clone();
        let at: [i64; 3] = serde_json::from_value(cell.clone()).unwrap();
        let near = json!([at[0], at[1], at[2] - 1]);
        assert_eq!(steps[0]["do"], "go");
        assert_eq!(steps[0]["stand"], near, "{}: {:#}", leaf.0, steps[0]);
        for (k, (p, open)) in presses.iter().zip([false, true, false]).enumerate() {
            assert_eq!(p["stand"], near, "{} press {k}: {p:#}", leaf.0);
            assert_eq!(
                p["target"]["open"],
                json!(open),
                "{} press {k}: {p:#}",
                leaf.0
            );
            assert!(p.get("opens").is_none(), "{p:#}");
        }
        // A gate's outline is one box either way; a door's and a trapdoor's
        // turns, and the press with it.
        let turns = leaf.0 != "fence-gate";
        assert_eq!(
            presses[0]["target"]["outline"] != presses[1]["target"]["outline"],
            turns,
            "{}: {presses:#?}",
            leaf.0
        );
        assert_eq!(
            presses[0]["target"]["outline"], presses[2]["target"]["outline"],
            "{}",
            leaf.0
        );
        assert!(
            b.legs_over(&cell).is_empty(),
            "{}: a leg opens the leaf: {:#?}",
            leaf.0,
            b.legs_over(&cell)
        );
        let line = b.line();
        assert!(
            line.contains("3 press(es)")
                && line.contains("in 1 of 1 performance(s); 0 walk(s)")
                && !line.contains("only through"),
            "{line}"
        );
        let foot = format!("tp @s {}.5 {} {}.5", at[0], at[1], at[2] - 1);
        let trial = b.trial();
        assert!(trial.contains(&foot), "{}: no `{foot}`:\n{trial}", leaf.0);
        assert!(!trial.contains("setblock"), "{}:\n{trial}", leaf.0);
    }
}

/// **A play reached only through the leaf it presses says so**: the walk
/// opens it, the step names it in the path and the record, the press after is
/// aimed at it open, the build's line names play, path and leaf, and the trial
/// opens it before that step.
#[test]
fn a_play_reached_only_through_its_leaf_names_it() {
    for leaf in LEAVES {
        let steps = json!([
            {"do": "go", "to": "anchor/far-knock"},
            {"do": "use-block", "at": "anchor/latch"},
            {"do": "wait", "ticks": 5},
        ]);
        let b = with_leaf("far", leaf, steps, true);
        let steps = b.steps();
        let cell = steps[1]["target"]["cell"].clone();
        assert_eq!(steps[0]["opens"], json!([cell]), "{}: {steps:#?}", leaf.0);
        assert_eq!(steps[1]["target"]["open"], true, "{}: {steps:#?}", leaf.0);
        assert!(steps[1].get("opens").is_none(), "{}: {steps:#?}", leaf.0);
        assert!(
            !b.legs_over(&cell).is_empty(),
            "{}: no leg opens it",
            leaf.0
        );
        let row = b.json("validation/plays.json")["plays"][0]["performances"][0]["steps"].clone();
        assert_eq!(row[0]["opens"], json!([cell]), "{row:#}");
        assert_eq!(row[1]["open"], true, "{row:#}");
        let line = b.line();
        assert!(
            line.contains(
                "1 walk(s) of a play open a leaf the play presses — step 0 of \
                           `play/run-the-laps` on `critical-path` is reached only through"
            ),
            "{line}"
        );
        let trial = b.trial();
        let set = trial
            .find("setblock")
            .unwrap_or_else(|| panic!("{}:\n{trial}", leaf.0));
        assert!(
            trial[set..].lines().next().unwrap().contains("open=true"),
            "{trial}"
        );
        assert!(trial.find("use block").unwrap() > set, "{trial}");
    }
}

/// **A leaf the play has shut is opened by the walk through it, whatever the
/// built world holds there**: the door stands open in the build, the first
/// press shuts it, and the walk past it names it and has the bot open it.
#[test]
fn a_walk_through_a_leaf_the_play_shut_opens_it() {
    let (kind, lower, upper) = LEAVES[0];
    let open = |b: &str| b.replace("open=false", "open=true");
    let (lower, upper) = (open(lower), open(upper.unwrap()));
    let steps = json!([
        {"do": "use-block", "at": "anchor/latch"},
        {"do": "wait", "ticks": 5},
        {"do": "go", "to": "anchor/far-knock"},
        {"do": "use-block", "at": "anchor/latch"},
        {"do": "wait", "ticks": 5},
    ]);
    let b = with_leaf("shut-behind", (kind, &lower, Some(&upper)), steps, true);
    let steps = b.steps();
    let cell = steps[0]["target"]["cell"].clone();
    assert_eq!(steps[0]["target"]["open"], true, "{steps:#?}");
    assert!(steps[0].get("opens").is_none(), "{steps:#?}");
    assert_eq!(steps[2]["opens"], json!([cell]), "{steps:#?}");
    assert_eq!(steps[3]["target"]["open"], true, "{steps:#?}");
    assert!(!b.legs_over(&cell).is_empty(), "no leg opens the door");
}
