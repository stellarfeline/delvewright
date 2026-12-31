//! **A play proven and exported** (spec-0147 round 6): each performance of a
//! play is proven over the world where the path performs it — every leg by
//! the route proof (`DW0311` and its family), every act's stance and click
//! (`DW1162`), every item in supply (`DW0204`) — and the build names the
//! premise by its hash, writes `validation/plays.json`, prints the binding
//! and `premises:` lines, and writes the `play` step of the exported path at
//! the current format in front of the `when` step it is for.
//!
//! Every campaign is the hello-world fixture (via `cond_campaign`): the
//! keeper's room, its barred door the keeper's word opens, the exit past it.
//! The exit is a `when` objective on an opaque condition a play states. Each
//! proof is shown red on its own perturbation and green on the repair; the
//! premise hash is shown to move on each of its four members and on nothing
//! else.

use crate::conditions::cond_campaign;
use crate::content_copy::{build, diags, run};

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// The condition the play states: opaque, since the engine cannot read the
/// campaign's own score.
fn raced(clause: &str) -> Value {
    json!([{"id": "condition/raced", "subject": "party", "test": [clause]}])
}

/// The clause [`raced`] holds by default.
pub(crate) const CLAUSE: &str = "if score #laps own.race matches 3..";

/// The green play: walk to the latch, look at the keeper, take the blade,
/// use the floor of the keep with it, wait.
pub(crate) fn the_play() -> Value {
    json!({
        "id": "play/run-the-laps",
        "given": {"requires_flags": ["flag/talked"]},
        "steps": [
            {"do": "go", "to": "anchor/latch"},
            {"do": "look", "at": "npc/keeper"},
            {"do": "hold", "item": "minecraft:iron_sword"},
            {"do": "use-block", "at": "area/keep", "with": "minecraft:iron_sword"},
            {"do": "wait", "ticks": 10},
        ],
        "then": {"condition": "condition/raced"},
        "within": 20,
    })
}

/// The hello-world campaign whose exit waits on `condition/raced` (`clause`)
/// that `play` states, with `edit` applied to the quests document.
pub(crate) fn campaign(
    name: &str,
    play: Value,
    clause: &str,
    edit: impl FnOnce(&mut Value),
) -> PathBuf {
    let dir = cond_campaign(&format!("proof-{name}"), raced(clause), |q| {
        q["content"]["plays"] = json!([play]);
        q["content"]["quests"][0]["objectives"][1] = json!({
            "type": "when", "id": "obj/exit", "after": ["obj/talk"],
            "condition": "condition/raced",
            "title": "Go through the door",
            "hint": "Past the keeper, through the door he opens.",
            "happening": {"text": "the party completes obj/exit", "verb": "arrives"},
        });
        edit(q);
    });
    let path = dir.join("quest-plan.json");
    let mut p: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    p["content"]["quests"][0]["activity"] = json!(["talk"]);
    std::fs::write(&path, serde_json::to_vec_pretty(&p).unwrap()).unwrap();
    // The campaign's own score the condition reads, created by its own content.
    let f = dir.join(LAP);
    std::fs::create_dir_all(f.parent().unwrap()).unwrap();
    std::fs::write(&f, LAP_BYTES).unwrap();
    dir
}

/// The content function that creates the score the condition reads.
const LAP: &str = "content/function/lap.mcfunction";

/// Its bytes.
const LAP_BYTES: &[u8] = b"scoreboard objectives add own.race dummy\n";

/// What one build left: its exit status, its printed text, its diagnostics,
/// and the two records the round writes.
struct Built {
    ok: bool,
    text: String,
    diags: Vec<(String, String, String)>,
    plays: Value,
    path: Value,
    manifest: Value,
}

/// Build `dir` into a tree of its own.
fn built(dir: &Path) -> Built {
    let out = dir.with_extension("out");
    let _ = std::fs::remove_dir_all(&out);
    let o = build(dir, &out);
    let read = |rel: &str| -> Value {
        std::fs::read(out.join(rel))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or(Value::Null)
    };
    Built {
        ok: o.status.success(),
        text: String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr),
        diags: diags(&o),
        plays: read("validation/plays.json"),
        path: read("critical-path.json"),
        manifest: read("manifest.json"),
    }
}

/// The one diagnostic with `code`, or a panic naming everything printed.
fn the(b: &Built, code: &str) -> (String, String, String) {
    let hit: Vec<_> = b
        .diags
        .iter()
        .filter(|(c, _, _)| c == code)
        .cloned()
        .collect();
    assert_eq!(hit.len(), 1, "want one {code}: {:#?}\n{}", b.diags, b.text);
    hit[0].clone()
}

/// The premise hash of the campaign's one play.
fn premise(b: &Built) -> String {
    b.plays["plays"][0]["premise"]
        .as_str()
        .unwrap_or_else(|| panic!("no premise: {}\n{}", b.plays, b.text))
        .to_string()
}

/// A green build: the record, the lines and the exported step.
fn green(name: &str, play: Value, clause: &str, edit: impl FnOnce(&mut Value)) -> Built {
    let b = built(&campaign(name, play, clause, edit));
    assert!(b.ok, "the green build refused: {:#?}\n{}", b.diags, b.text);
    b
}

/// **The proofs hold on the green campaign** and the build writes what it
/// owes: one premise, one performance with a stance and a target per step
/// that stands, the binding line and the `premises:` line, and the `play`
/// step in front of the `when` step it is for, at the current format.
#[test]
fn a_play_is_proven_where_it_is_performed() {
    let b = green("green", the_play(), CLAUSE, |_| {});
    let line = b
        .text
        .lines()
        .find(|l| l.contains("play binding:") && l.contains("performed at"));
    let line = line.unwrap_or_else(|| panic!("no build binding line:\n{}", b.text));
    println!("{line}");
    assert!(
        line.contains("performed at 1 site(s) on 1 path(s)"),
        "{line}"
    );
    assert!(line.contains("0 window(s) opened"), "{line}");
    let premises = b
        .text
        .lines()
        .find(|l| l.starts_with("premises:") || l.contains(" premises: "));
    let premises = premises.unwrap_or_else(|| panic!("no premises line:\n{}", b.text));
    println!("{premises}");
    assert!(
        premises.contains(
            "premises: 1 stated — 0 tried, 0 red, 1 untried — staging refuses this build"
        ),
        "{premises}"
    );

    // The record (spec-0147 §8): the layout the staging gate reads.
    let p = &b.plays;
    assert_eq!(p["stated"], 1);
    // The record carries no tried and no untried count: the trial ledger,
    // outside the build tree, owns them.
    assert!(
        p.get("tried").is_none() && p.get("untried").is_none(),
        "{p}"
    );
    let row = &p["plays"][0];
    assert_eq!(row["id"], "play/run-the-laps");
    let hash = row["premise"].as_str().unwrap();
    assert!(hash.len() == 64 && hash.bytes().all(|c| c.is_ascii_hexdigit()));
    assert_eq!(row["rests_on"], json!(["obj/exit"]));
    let perfs = row["performances"].as_array().unwrap();
    assert_eq!(perfs.len(), 1, "{row:#}");
    let perf = &perfs[0];
    assert_eq!(perf["path"], "critical-path");
    let steps = perf["steps"].as_array().unwrap();
    for (j, s) in steps.iter().enumerate() {
        let stands = !matches!(s["do"].as_str(), Some("hold" | "wait"));
        assert_eq!(!s["stand"].is_null(), stands, "step {j}: {s}");
        if matches!(s["do"].as_str(), Some("look" | "use-block")) {
            assert!(!s["target"].is_null(), "step {j}: {s}");
        }
    }
    let items = perf["items"].as_array().unwrap();
    assert_eq!(items.len(), 2, "the hold and the with: {items:#?}");
    assert!(items.iter().all(|i| i["source"] == "kit"), "{items:#?}");
    println!("performance: {perf:#}");

    // The export (spec-0150 §3): the current format, the play's `perform`
    // step in front of the `when` step it is for — itself a `perform` step of
    // the verb — its premise the record's, with no grant and no transport.
    assert_eq!(
        b.path["format_version"],
        delvec::compiler::plan::CRITICAL_PATH_FORMAT_VERSION
    );
    let steps = b.path["steps"].as_array().unwrap();
    let at = steps
        .iter()
        .position(|s| s["action"] == "perform" && s["of"]["play"].is_string())
        .unwrap_or_else(|| panic!("no play step: {:#}", b.path));
    let s = &steps[at];
    assert_eq!(steps[at + 1]["action"], "perform");
    assert_eq!(
        steps[at + 1]["of"],
        json!({"verb": "when", "id": "obj/exit"})
    );
    assert_eq!(steps[at + 1]["passes"], json!([{"complete": "obj/exit"}]));
    assert_eq!(s["of"]["play"], "play/run-the-laps");
    assert_eq!(s["of"]["premise"], hash);
    assert_eq!(s["of"]["for"], json!({"objective": "obj/exit"}));
    assert!(
        s.get("grant").is_none() && s.get("transport").is_none(),
        "{s}"
    );
    assert_eq!(s["tries"], 1);
    assert_eq!(s["given"][0]["objective"], "dw.f_talked");
    assert_eq!(s["passes"][0]["within"], 20);
    assert_eq!(s["passes"][0]["holds"][0]["objective"], "dw.c_raced");
    assert!(s.get("play_slot").is_none(), "{s}");
    assert!(s["pursuers"].is_array(), "{s}");
    let kinds: Vec<&str> = s["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["do"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["go", "look", "hold", "use-block", "wait"]);
    // Every act with a target carries the point it lands on, an act on a
    // block the face, and the item its predicate.
    let use_block = &s["steps"][3];
    assert!(
        use_block["aim"].is_array() && use_block["face"].is_string(),
        "{use_block}"
    );
    assert_eq!(use_block["match"], "minecraft:iron_sword");
    assert!(s["steps"][1]["aim"].is_array(), "{s}");
    assert!(
        s["steps"][1]["target"]["kind"].is_string(),
        "the look's body: {s}"
    );
    println!("exported: {s:#}");

    // The manifest lists the five codes, so the gate owes the record.
    let codes = b.manifest.to_string();
    for c in ["DW1159", "DW1160", "DW1161", "DW1162", "DW1163"] {
        assert!(codes.contains(c), "the manifest lists {c}");
    }

    // The exported step is what the harness reads (round 3's parser): the
    // committed fixture is this build's, byte for byte, but for the
    // `dsl_version` the path echoes: a fixture that typed the number would be
    // a site every bump edits by hand (`tools/lib/version_sites.py`), so the
    // fixture holds the echo's name in its place and the echo is asserted here.
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../harness/test/fixtures/critical-path-format-26-play.json");
    let mut path = b.path.clone();
    assert_eq!(
        path["version"],
        json!(delvewright_dsl::DSL_VERSION),
        "the path echoes the dsl_version"
    );
    path["version"] = json!("dsl_version");
    let want = serde_json::to_string_pretty(&path).unwrap() + "\n";
    if std::env::var_os("DELVEC_BLESS").is_some() {
        std::fs::write(&fixture, &want).unwrap();
    }
    let have = std::fs::read_to_string(&fixture).unwrap_or_default();
    assert!(
        have == want,
        "harness/test/fixtures/critical-path-format-26-play.json is not this build's path; \
         rebuild it with DELVEC_BLESS=1"
    );
}

/// **The build is deterministic in the premise**: two builds of one campaign
/// write one record, byte for byte.
/// **A granted `go` is a carry** (spec-0147 §2.4, spec-0150 §3): the bot
/// puts the body at its stance by command and walks no leg into it, so the
/// waypoint export holds none. The live gallery walk of the closing round:
/// the spark's granted walk to the yard's lane was exported as a walked leg
/// the bot never walked, so every leg after it was out of step, and the walk
/// into the works found no proven leg and stuck at its fence gate (red
/// before: the bot's walk could only turn red). A granted act moves the body
/// nowhere and has no leg either.
#[test]
fn a_granted_go_has_no_walked_leg_into_it() {
    let mut play = the_play();
    play["steps"][0]["granted"] = json!(true);
    let dir = campaign("granted-go", play, CLAUSE, |_| {});
    let b = built(&dir);
    assert!(b.ok, "the build refused: {:#?}\n{}", b.diags, b.text);
    let wp: Value = serde_json::from_slice(
        &std::fs::read(
            dir.with_extension("out")
                .join("validation/critical-path-waypoints.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let step = b.path["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["of"]["play"].is_string())
        .unwrap_or_else(|| panic!("no play step: {}", b.path));
    let go = &step["steps"][0];
    assert_eq!(go["do"], "go");
    assert_eq!(go["granted"], true);
    // A leg into the stance from anywhere else is a walk the bot never makes.
    let into: Vec<&Value> = wp["legs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|l| l["to"] == go["stand"] && l["from"] != go["stand"])
        .collect();
    println!("granted go at {}; legs {}", go["stand"], wp["legs"]);
    assert!(
        into.is_empty(),
        "a walked leg ends at the granted go's stance {}: {into:?}",
        go["stand"]
    );
}

/// **A play performed where the water has come in is walked out of it**: the
/// keeper's word floods the floor round him inside a rim one high, the party
/// in it, before the play's first `go`. The proof starts the body where it floats, not on the
/// nearest dry floor, and the leg it exports says so.
#[test]
fn a_play_whose_floor_has_flooded_since_starts_afloat() {
    let flood = |q: &mut Value| {
        let talk = q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap();
        for (r, block) in [(2, "minecraft:stone"), (1, "minecraft:water")] {
            talk.push(json!({
                "type": "fill-region",
                "region": {"anchor": "anchor/keeper-stand", "extent": [r, 0, r]},
                "block": block,
                "happening": {"text": "the water comes in", "verb": "arrives"},
            }));
        }
    };
    let dir = campaign("flooded-go", the_play(), CLAUSE, flood);
    let b = built(&dir);
    assert!(b.ok, "the build refused: {:#?}\n{}", b.diags, b.text);
    let wp: Value = serde_json::from_slice(
        &std::fs::read(
            dir.with_extension("out")
                .join("validation/critical-path-waypoints.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let legs = wp["legs"].as_array().unwrap();
    println!("legs {legs:#?}");
    let talked = legs[0]["waypoints"].as_array().unwrap().last().unwrap();
    assert_eq!(
        &legs[1]["from"], talked,
        "the play starts where the talk was"
    );
    assert_eq!(&legs[1]["waypoints"][0], talked, "afloat in that cell");
    assert_eq!(&legs[1]["water"][0], talked);
}

/// **An act made where the body already stands exports no leg** (the gallery
/// bot's lockstep): the bot walks to an act's stance only when it is not
/// there yet, and matches each walk against the next waypoint leg in path
/// order, so a leg of nothing exported for an act it does not walk is the
/// leg the next walk is matched against — and every walk after it goes
/// unproven (measured: the gallery bot stuck at the works' door, its leg
/// never matched). The green play walks to the latch and makes its `look`
/// and its `use-block` from there: the latch is the end of one leg, the
/// `go`'s, and no leg runs from the latch to the latch.
#[test]
fn an_act_made_where_the_body_stands_exports_no_leg() {
    let dir = campaign("act-in-place", the_play(), CLAUSE, |_| {});
    let b = built(&dir);
    assert!(b.ok, "the build refused: {:#?}\n{}", b.diags, b.text);
    let wp: Value = serde_json::from_slice(
        &std::fs::read(
            dir.with_extension("out")
                .join("validation/critical-path-waypoints.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let step = b.path["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["of"]["play"].is_string())
        .unwrap_or_else(|| panic!("no play step: {}", b.path));
    let inputs = step["steps"].as_array().unwrap();
    let go = &inputs[0];
    assert_eq!(go["do"], "go");
    let at = go["stand"].clone();
    let in_place: Vec<&Value> = inputs[1..]
        .iter()
        .filter(|i| i["do"] != "go" && i["stand"] == at)
        .collect();
    assert!(
        !in_place.is_empty(),
        "the play makes an act at the go's stance {at}: {inputs:?}"
    );
    let legs = wp["legs"].as_array().unwrap();
    let into = legs.iter().filter(|l| l["to"] == at).count();
    let nothing: Vec<&Value> = legs
        .iter()
        .filter(|l| l["from"] == at && l["to"] == at)
        .collect();
    println!(
        "go at {at}; {} act(s) made there; {into} leg(s) into it; legs {}",
        in_place.len(),
        wp["legs"]
    );
    assert!(
        nothing.is_empty(),
        "a leg of nothing at {at} for an act the bot does not walk: {nothing:?}"
    );
    assert_eq!(into, 1, "the go's own leg, and no other, ends at {at}");
}

/// **Two plays with nothing between them that stands anywhere are one walk**:
/// the second play is walked to from where the first leaves the party, and
/// the one way on is walked from the end of the second. A bot matches each
/// walk against the next leg in path order, so a way on exported from the
/// first play too is a leg nobody walks, and every leg after it goes unread.
#[test]
fn two_plays_in_a_row_are_one_walk() {
    let mut first = the_play();
    first["steps"] = json!([
        {"do": "go", "to": "anchor/latch"},
        {"do": "use-block", "at": "area/keep"},
        {"do": "wait", "ticks": 10},
    ]);
    let dir = campaign("in-a-row", first, CLAUSE, |q| {
        let c = &mut q["content"];
        c["conditions"].as_array_mut().unwrap().push(json!({
            "id": "condition/raced-again", "subject": "party",
            "test": ["if score #laps own.race matches 6.."],
        }));
        c["plays"].as_array_mut().unwrap().push(json!({
            "id": "play/run-them-again",
            "given": {"requires_flags": ["flag/talked"]},
            "steps": [
                {"do": "go", "to": "anchor/far-knock"},
                {"do": "use-block", "at": "area/keep"},
                {"do": "wait", "ticks": 10},
            ],
            "then": {"condition": "condition/raced-again"},
            "within": 20,
        }));
        let objectives = c["quests"][0]["objectives"].as_array_mut().unwrap();
        objectives.push(json!({
            "type": "when", "id": "obj/again", "after": ["obj/exit"],
            "condition": "condition/raced-again",
            "title": "Go round again", "hint": "By the far wall.",
            "happening": {"text": "the party completes obj/again", "verb": "arrives"},
        }));
        objectives.push(json!({
            "type": "reach-anchor", "id": "obj/out", "after": ["obj/again"],
            "anchor": "anchor/exit", "radius": 1,
            "title": "Reach the door", "hint": "Past the keeper.",
            "happening": {"text": "the party completes obj/out", "verb": "arrives"},
        }));
    });
    let plan = dir.join("quest-plan.json");
    let mut p: Value = serde_json::from_slice(&std::fs::read(&plan).unwrap()).unwrap();
    p["content"]["quests"][0]["activity"] = json!(["reach", "talk"]);
    std::fs::write(&plan, serde_json::to_vec_pretty(&p).unwrap()).unwrap();
    let b = built(&dir);
    assert!(b.ok, "the build refused: {:#?}\n{}", b.diags, b.text);
    let plays: Vec<&Value> = b.path["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["of"]["play"].is_string())
        .collect();
    assert_eq!(plays.len(), 2, "{}", b.path);
    let wp: Value = serde_json::from_slice(
        &std::fs::read(
            dir.with_extension("out")
                .join("validation/critical-path-waypoints.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let legs = wp["legs"].as_array().unwrap();
    let ends: Vec<(&Value, &Value)> = legs
        .iter()
        .map(|l| {
            let cells = l["waypoints"].as_array().unwrap();
            (cells.first().unwrap(), cells.last().unwrap())
        })
        .collect();
    for w in ends.windows(2) {
        assert_eq!(
            w[0].1, w[1].0,
            "a leg starts where the last ended: {ends:?}"
        );
    }
    let stands: Vec<&Value> = plays.iter().map(|s| &s["steps"][0]["stand"]).collect();
    assert_ne!(stands[0], stands[1]);
    let at = |cell: &Value| ends.iter().filter(|(_, to)| *to == cell).count();
    assert_eq!((at(stands[0]), at(stands[1])), (1, 1), "{ends:?}");
    assert_eq!(ends.last().unwrap().0, stands[1], "the way on: {ends:?}");
}

#[test]
fn two_builds_name_one_premise() {
    let a = green("twice-a", the_play(), CLAUSE, |_| {});
    let b = green("twice-b", the_play(), CLAUSE, |_| {});
    assert_eq!(a.plays, b.plays);
    println!("premise: {}", premise(&a));
}

/// **A wall across a leg is the route family's code** naming the play and the
/// step: with the door the keeper's word opens left shut, a `go` past it is
/// `DW0311`; the same play going to the latch builds.
#[test]
fn a_wall_across_a_leg_is_refused() {
    let shut = |q: &mut Value| {
        q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap()
            .retain(|e| e["type"] != "open-gate");
    };
    let mut p = the_play();
    p["steps"][0] = json!({"do": "go", "to": "anchor/far-knock"});
    let red = built(&campaign("wall-red", p, CLAUSE, shut));
    assert!(!red.ok, "a leg through the bars built:\n{}", red.text);
    // The route family: here the door's own code, a gate shut at world-load
    // that no forced firing opens (`DW0317`, beside `DW0311`).
    assert_eq!(red.diags.len(), 1, "{:#?}", red.diags);
    let (code, _, m) = red.diags[0].clone();
    println!("red: {code} {m}");
    assert!(["DW0311", "DW0317"].contains(&code.as_str()), "{code}: {m}");
    assert!(
        m.contains("step 0 (`go`) of play `play/run-the-laps`"),
        "{m}"
    );
    green("wall-green", the_play(), CLAUSE, shut);
}

/// The function a bench press runs: the score the play's condition reads.
const BENCH: &str = "content/function/bench.mcfunction";

/// A bench by the latch, a `use` press whose block the game reports no press
/// of, so its box stands always; `lever` puts a press there whose block takes
/// the use itself once a flag has opened it, its box standing before that.
/// The play is one bare-handed use of it.
pub(crate) fn bench(name: &str, lever: bool) -> PathBuf {
    let mut p = the_play();
    p["steps"] = json!([
        {"do": "use-block", "at": "anchor/latch"},
        {"do": "wait", "ticks": 5},
    ]);
    let dir = campaign(name, p, CLAUSE, |q| {
        let mut t = json!({
            "id": "trigger/the-bench", "at": "anchor/latch", "on": {"on": "use"},
            "once": false, "audience": "presser",
            "prop": {"block": "minecraft:spruce_slab[type=bottom,waterlogged=false]"},
            "effects": [{"type": "run", "function": "bench"}],
        });
        if lever {
            t["prop"]["block"] = json!("minecraft:lever[face=floor,facing=north,powered=false]");
            t["requires_flags"] = json!(["flag/talked"]);
            t["answers"] = json!({"not_yet": "It is stiff."});
        }
        q["content"]["triggers"] = json!([t]);
    });
    std::fs::write(
        dir.join(BENCH),
        b"scoreboard objectives add own.race dummy\nscoreboard players set #laps own.race 3\n",
    )
    .unwrap();
    dir
}

/// **A use of the block a press boxes is a click on that press's own box**:
/// the export names the box and makes the use on it, and the trial does too.
/// A press whose box comes and goes with its state is refused, naming the box.
#[test]
fn a_use_of_a_boxed_press_lands_on_its_own_box() {
    let dir = bench("bench", false);
    let b = built(&dir);
    assert!(b.ok, "the build refused: {:#?}\n{}", b.diags, b.text);
    let step = b.path["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["of"]["play"].is_string())
        .unwrap_or_else(|| panic!("no play step: {}", b.path));
    let act = &step["steps"][0];
    println!("exported: {act}");
    assert_eq!(act["do"], "use-body");
    assert_eq!(
        act["target"]["body"],
        "@e[type=minecraft:interaction,tag=dw_trig_the_bench]"
    );
    assert_eq!(act["target"]["kind"], "minecraft:interaction");
    assert!(act.get("face").is_none(), "{act}");
    let row = &b.plays["plays"][0];
    assert_eq!(row["steps"][0]["do"], "use-block", "the step as written");
    let test = std::fs::read_to_string(
        dir.with_extension("out")
            .join("trials/run-the-laps/data/dw_trial/test/run-the-laps.mcfunction"),
    )
    .unwrap();
    assert!(
        test.contains("dummy @s use entity @e[type=minecraft:interaction,tag=dw_trig_the_bench,"),
        "{test}"
    );
    assert!(!test.contains("use block"), "{test}");
    // The press hears a use from the client's packet, which a PackTest body
    // sends none of: the trial grants what the packet would.
    assert!(
        test.contains("advancement grant @s only hello-world:press_the_bench"),
        "{test}"
    );

    let red = built(&bench("bench-lever", true));
    let (_, _, m) = the(&red, "DW1162");
    assert!(
        m.contains("the press's click box `dw_trig_the_bench`"),
        "{m}"
    );
}

/// **Somebody else's box in front of a block refuses**: a slab laid where the
/// keeper stands, the keeper two blocks wide, is inside the keeper's dialogue
/// box on every side, and that box is no press of it.
#[test]
fn a_use_of_a_block_in_somebody_elses_box_is_refused() {
    let mut p = the_play();
    p["steps"] = json!([{"do": "use-block", "at": "anchor/keeper-stand"}]);
    let dir = campaign("other-box", p, CLAUSE, |q| {
        q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "type": "fill-region",
                "region": {"anchor": "anchor/keeper-stand", "extent": [0, 0, 0]},
                "block": "minecraft:spruce_slab[type=bottom,waterlogged=false]",
                "happening": {"text": "a board is laid", "verb": "arrives"},
            }));
    });
    let path = dir.join("npcs.json");
    let mut n: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    n["content"]["npcs"][0]["base_entity"] = json!("minecraft:ravager");
    std::fs::write(&path, serde_json::to_vec_pretty(&n).unwrap()).unwrap();
    let red = built(&dir);
    let (_, _, m) = the(&red, "DW1162");
    println!("red: {m}");
    assert!(m.contains("acts on the block at"), "{m}");
    assert!(m.contains("`dw_npc_keeper` first"), "{m}");
}

/// **A box in front of the target is `DW1162`** naming the box: a blow on
/// the keeper's body meets the dialogue box that encloses it, from every
/// stance; the blow on the floor builds.
#[test]
fn a_box_in_front_of_the_target_is_refused() {
    let mut p = the_play();
    p["steps"][3] =
        json!({"do": "strike-body", "body": "npc/keeper", "with": "minecraft:iron_sword"});
    let red = built(&campaign("box-red", p, CLAUSE, |_| {}));
    assert!(
        !red.ok,
        "a blow the dialogue box takes built:\n{}",
        red.text
    );
    let (_, _, m) = the(&red, "DW1162");
    println!("red: {m}");
    assert!(
        m.contains("step 3 (`strike-body`) of play `play/run-the-laps`"),
        "{m}"
    );
    assert!(m.contains("dw_npc_keeper"), "the box is named: {m}");
    assert!(m.contains("nearest stance tried"), "{m}");
    green("box-green", the_play(), CLAUSE, |_| {});
}

/// **An item nothing supplies is `DW0204`** naming the step and the item, at
/// the analysis: a `hold` of a stack no kit, no collect and no give hands
/// the party; the blade every class carries is in supply.
#[test]
fn an_item_nothing_supplies_is_refused() {
    let mut p = the_play();
    p["steps"][2] = json!({"do": "hold", "item": "minecraft:diamond"});
    let dir = campaign("item-red", p, CLAUSE, |_| {});
    let d = diags(&run("analyze", &dir, &[]));
    // On the critical path and on the story world's path that walks it.
    assert!(
        !d.is_empty() && d.iter().all(|(c, _, _)| c == "DW0204"),
        "{d:#?}"
    );
    println!("red: {}", d[0].2);
    for (_, _, m) in &d {
        assert!(
            m.contains("step 2 (`hold`) names `minecraft:diamond` in `item`"),
            "{m}"
        );
    }
    let green_dir = campaign("item-green", the_play(), CLAUSE, |_| {});
    let d = diags(&run("analyze", &green_dir, &[]));
    assert!(d.is_empty(), "{d:#?}");
}

/// **A `given` the path satisfies only after the step is refused** naming
/// the play and the term: a flag only the exit's own completion sets, so the
/// exit can never come (`DW0203`, and the finale `DW0201`); the keeper's
/// word, set before it, holds.
#[test]
fn a_given_satisfied_only_after_the_step_is_refused() {
    let late = |q: &mut Value| {
        q["content"]["quests"][0]["on_objective_complete"]["obj/exit"] = json!([
            {"type": "set-flag", "flag": "flag/out",
             "happening": {"text": "the party is out", "verb": "learns"}}
        ]);
    };
    let mut p = the_play();
    p["given"] = json!({"requires_flags": ["flag/out"]});
    let dir = campaign("given-red", p, CLAUSE, late);
    let d = diags(&run("analyze", &dir, &[]));
    // The flag is set only by the step the play is performed for, so the step
    // can never come: the deadlock names the play and the term it waits on.
    assert!(!d.is_empty(), "{d:#?}");
    for (c, _, m) in &d {
        println!("red: {c} {m}");
        assert!(["DW0201", "DW0203", "DW0204"].contains(&c.as_str()), "{c}");
        assert!(
            m.contains("play `play/run-the-laps`") && m.contains("flag/out"),
            "{m}"
        );
    }
    let dir = campaign("given-green", the_play(), CLAUSE, late);
    let d = diags(&run("analyze", &dir, &[]));
    assert!(d.is_empty(), "{d:#?}");
}

/// **The premise hash moves on each of its four members and on nothing
/// else** (spec-0147 §7, acceptance 8): a word of the play, a clause of its
/// condition, a byte of a content file, a block in its first stance's cell
/// each move it; a flag no play reads moves none.
#[test]
fn the_premise_moves_on_its_members_only() {
    let base = premise(&green("hash-base", the_play(), CLAUSE, |_| {}));
    let mut members: Vec<(&str, String)> = Vec::new();

    let mut p = the_play();
    p["within"] = json!(21);
    members.push((
        "a word of the play (`within`)",
        premise(&green("hash-play", p, CLAUSE, |_| {})),
    ));

    members.push((
        "a clause of its condition",
        premise(&green(
            "hash-cond",
            the_play(),
            "if score #laps own.race matches 4..",
            |_| {},
        )),
    ));

    let dir = campaign("hash-content", the_play(), CLAUSE, |_| {});
    std::fs::write(
        dir.join(LAP),
        b"scoreboard objectives add own.race dummy \"Laps\"\n",
    )
    .unwrap();
    let changed = built(&dir);
    assert!(changed.ok, "{:#?}\n{}", changed.diags, changed.text);
    members.push(("a byte of a content file", premise(&changed)));

    let carpet = |q: &mut Value| {
        q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "type": "fill-region",
                "region": {"anchor": "anchor/latch", "extent": [0, 0, 0]},
                "block": "minecraft:white_carpet",
                "happening": {"text": "a rug is laid by the latch", "verb": "gains"}
            }));
    };
    members.push((
        "a block in its first stance's cell",
        premise(&green("hash-block", the_play(), CLAUSE, carpet)),
    ));

    for (what, h) in &members {
        println!("{what}: {base} -> {h}");
        assert_ne!(h, &base, "{what} moves the premise");
    }
    let unread = |q: &mut Value| {
        q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap()
            .push(json!({"type": "set-flag", "flag": "flag/unread",
                         "happening": {"text": "nobody reads this", "verb": "learns"}}));
    };
    let elsewhere = premise(&green("hash-unread", the_play(), CLAUSE, unread));
    println!("a flag no play reads: {base} -> {elsewhere}");
    assert_eq!(elsewhere, base, "a flag no play reads moves no premise");
}

/// **No play, no premise** (spec-0147 §6, §8): the hello-world campaign
/// prints both lines with zeroes and writes the record with no row; its
/// critical path is the current format with no `play` step.
#[test]
fn a_campaign_with_no_play_states_zero() {
    let dir = crate::content_copy::campaign("proof-none", &[]);
    let b = built(&dir);
    assert!(b.ok, "{:#?}\n{}", b.diags, b.text);
    assert_eq!(
        b.plays,
        json!({
            "stated": 0,
            "counts": {"performances": 0, "paths": 0, "legs": 0, "clicks": 0,
                       "items": {"collect": 0, "drop": 0, "give-item": 0, "kit": 0, "yields": 0},
                       "windows": 0, "granted": 0},
            "plays": []
        })
    );
    assert!(b.text.contains("premises: 0 stated"), "{}", b.text);
    let line = b
        .text
        .lines()
        .find(|l| l.contains("play binding:") && l.contains("performed at"))
        .unwrap();
    println!("{line}");
    assert!(line.contains("0 play(s)") && line.contains("performed at 0 site(s) on 0 path(s)"));
    assert_eq!(
        b.path["format_version"],
        delvec::compiler::plan::CRITICAL_PATH_FORMAT_VERSION
    );
    assert!(!b.path.to_string().contains("\"play\""));
}

/// The hello-world campaign of [`campaign`] with an axolotl that wears an
/// answer box set out at the keeper's word, a bucket of water handed over
/// there, and `obj/scoop`, a gathered collect of the axolotl's bucket, after
/// `after`.
fn axolotl_campaign(name: &str, play: Value, after: &str) -> PathBuf {
    let after = after.to_string();
    campaign(name, play, CLAUSE, move |q| {
        q["content"]["actors"] = json!([{
            "id": "actor/axo", "entity": "minecraft:axolotl", "anchor": "anchor/latch",
            "facing": "south",
            "answers": {"touched": "The axolotl blinks.", "struck": "The axolotl curls away."},
        }]);
        let talk = q["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap();
        talk.push(json!({"type": "spawn-actor", "actor": "actor/axo",
                         "happening": {"verb": "arrives", "text": "the axolotl is set out"}}));
        talk.push(
            json!({"type": "give-item", "item": "minecraft:water_bucket", "count": 1,
                         "carrier": "one"}),
        );
        q["content"]["quests"][0]["objectives"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "type": "collect", "id": "obj/scoop", "after": [after],
                "item": "minecraft:axolotl_bucket", "count": 1, "anchor": "spawn",
                "gathered": true, "title": "Scoop the axolotl", "hint": "Into a bucket.",
                "happening": {"verb": "gains", "text": "the party scoop the axolotl"},
            }));
    })
}

/// A play that scoops the axolotl, holding `with` (or an empty hand).
fn scoop_play(with: Option<&str>) -> Value {
    let mut use_body = json!({"do": "use-body", "body": "actor/axo",
                              "yields": {"item": "minecraft:axolotl_bucket", "count": 1}});
    if let Some(w) = with {
        use_body["with"] = json!(w);
    }
    json!({
        "id": "play/run-the-laps",
        "given": {"requires_flags": ["flag/talked"]},
        "steps": [use_body, {"do": "wait", "ticks": 5}],
        "then": {"condition": "condition/raced"},
        "within": 20,
    })
}

/// **The window belongs to the box** (spec-0147 §5.3, acceptance 7): a
/// play's `use-body` with the bucket the gathered collect is owed passes the
/// axolotl's answer box, performed in front of a `when` objective that stands
/// nowhere while the collect is open; the same use with an empty hand, and
/// the same use where no such collect is open, are each `DW1162` naming the
/// box.
#[test]
fn the_window_belongs_to_the_box() {
    let open = built(&axolotl_campaign(
        "window-open",
        scoop_play(Some("minecraft:water_bucket")),
        "obj/talk",
    ));
    assert!(
        open.ok,
        "the window refused: {:#?}\n{}",
        open.diags, open.text
    );
    // The collect is open where the play is performed: its step comes after
    // the `when` step the play is for.
    let steps = open.path["steps"].as_array().unwrap();
    let at = |pred: &dyn Fn(&Value) -> bool| steps.iter().position(pred);
    let play =
        at(&|s| s["action"] == "perform" && s["of"]["play"].is_string()).expect("a play step");
    let scoop =
        at(&|s| crate::common::id_of(s) == Some("obj/scoop") || s["of"]["id"] == "obj/scoop")
            .expect("the scoop's step");
    assert!(
        play < scoop,
        "the scoop is taken after the play: {:#}",
        open.path
    );
    let line = open
        .text
        .lines()
        .find(|l| l.contains("play binding:") && l.contains("performed at"))
        .unwrap();
    println!("{line}");
    assert!(line.contains("1 window(s) opened"), "{line}");
    // The `when` step the play is for stands nowhere, so the leg out is
    // walked on to the scoop's step: the stance's leg and that one.
    assert!(line.contains("2 leg(s) proven"), "{line}");
    let perf = &open.plays["plays"][0]["performances"][0];
    assert_eq!(perf["steps"][0]["window"], "obj/scoop", "{perf:#}");

    for (name, play, after) in [
        ("window-empty-hand", scoop_play(None), "obj/talk"),
        (
            "window-shut",
            scoop_play(Some("minecraft:water_bucket")),
            "obj/exit",
        ),
    ] {
        let red = built(&axolotl_campaign(name, play, after));
        assert!(!red.ok, "{name} built:\n{}", red.text);
        let (_, _, m) = the(&red, "DW1162");
        println!("{name}: {m}");
        assert!(m.contains("step 0 (`use-body`)"), "{m}");
        assert!(m.contains("dw_abody_axo"), "the box is named: {m}");
    }
}
