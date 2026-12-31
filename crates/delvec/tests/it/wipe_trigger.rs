//! **The `wipe` trigger** (spec-0153 §2): the party's fall, fired once every
//! fallen member is back.
//!
//! Every campaign is the hello-world fixture, or the checkpoint one, with a
//! `wipe` trigger added, validated, analysed and built by the binary over the
//! pinned test library.

use crate::common::{self, id_of, kind_of};
use crate::conditions::{built, text};
use crate::content_copy::{build, diags, run, tree};

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const NS: &str = "hello-world";

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dw-wipe-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// The trigger every fixture declares: it writes that the party has fallen.
fn fell() -> Value {
    json!({
        "id": "trigger/fell",
        "on": {"on": "wipe"},
        "effects": [
            {"type": "set-flag", "flag": "flag/fell",
             "happening": {"text": "the party falls", "verb": "learns"}},
            {"type": "narrate", "style": "chat", "text": "You wake where you began."}
        ]
    })
}

fn ending(id: &str, when: Value) -> Value {
    json!({"type": "campaign-complete", "ending": id, "when": when,
           "happening": {"text": format!("{id}."), "verb": "survives"}})
}

/// hello-world with [`fell`], `edit` applied to it, and `doc` to the quests
/// document last.
fn plain(tag: &str, edit: impl FnOnce(&mut Value), doc: impl FnOnce(&mut Value)) -> PathBuf {
    let dir = scratch(tag);
    common::copy_dir_all(&common::hello_world_dir(), &dir);
    common::patch_file(&dir.join("quests.json"), |v| {
        let mut t = fell();
        edit(&mut t);
        v["content"]["triggers"] = json!([t]);
        doc(v);
    });
    dir
}

/// [`plain`] with two endings on the flag the fall writes, the fork declared.
fn forked(tag: &str, edit: impl FnOnce(&mut Value), doc: impl FnOnce(&mut Value)) -> PathBuf {
    let dir = plain(tag, edit, |v| {
        v["content"]["quests"][0]["on_complete"] = json!([
            ending("ending/fallen", json!({"requires_flags": ["flag/fell"]})),
            ending("ending/unbroken", json!({"forbids_flags": ["flag/fell"]}))
        ]);
        doc(v);
    });
    common::patch_file(&dir.join("quest-plan.json"), |v| {
        v["content"]["branch_points"] = json!([{
            "id": "branch-point/fell", "forks_on": ["flag/fell"],
            "opens_at": "quest/open-the-door",
            "branches": [
                {"id": "branch/fell", "flags": ["flag/fell"], "leads_to": "quest/open-the-door"},
                {"id": "branch/unbroken", "flags": [], "leads_to": "quest/open-the-door"}
            ]
        }]);
    });
    dir
}

fn function(t: &BTreeMap<String, Vec<u8>>, name: &str) -> Vec<String> {
    text(t, &format!("datapack/data/{NS}/function/{name}.mcfunction"))
        .lines()
        .map(str::to_string)
        .collect()
}

fn read(t: &BTreeMap<String, Vec<u8>>, path: &str) -> Value {
    serde_json::from_str(&text(t, path)).unwrap()
}

/// The one line of `body` holding every one of `parts`.
fn line_with(body: &[String], parts: &[&str]) -> usize {
    let hits: Vec<usize> = (0..body.len())
        .filter(|&i| parts.iter().all(|p| body[i].contains(p)))
        .collect();
    assert_eq!(hits.len(), 1, "{parts:?}: {hits:?} of\n{}", body.join("\n"));
    hits[0]
}

/// The rows of the branch plan whose entry deeds name `act`.
fn witnesses(plan: &Value, act: &str) -> Vec<Value> {
    plan["branches"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|b| b["entry_deeds"].to_string().contains(act))
        .cloned()
        .collect()
}

/// The path of the one world of `t` that performs `act`, by its steps.
fn witness_steps(t: &BTreeMap<String, Vec<u8>>, act: &str) -> Vec<Value> {
    let plan = read(t, "validation/branch-plan.json");
    let w = witnesses(&plan, act);
    assert_eq!(w.len(), 1, "one witness of `{act}`: {plan:#}");
    let k = w[0]["id"].as_str().unwrap().trim_start_matches("world/");
    read(t, &format!("validation/world-path-{k}.json"))["steps"]
        .as_array()
        .unwrap()
        .clone()
}

/// The wipe steps of `steps`: each with its place on the path.
fn wipes(steps: &[Value]) -> Vec<(usize, Value)> {
    steps
        .iter()
        .enumerate()
        .filter(|(_, s)| kind_of(s) == "wipe")
        .map(|(i, s)| (i, s.clone()))
        .collect()
}

/// **The wipe fires on the return** (acceptance 2): with no bonfire and no
/// checkpoint in the campaign the detector is emitted; the returning latch is
/// set beside `#wipe`, on its terms, and no respawn clears it; the tick calls
/// the trigger after the respawn edge while the latch holds, a player is
/// present and none present is still down, and spends the latch on the next line.
#[test]
fn a_wipe_trigger_fires_once_every_fallen_member_is_back() {
    let t = built(&plain("fires", |_| {}, |_| {}));
    let tick = function(&t, "tick");
    let down = "execute if score #alive dw.sys matches 0 if entity @a run scoreboard players set";
    let wipe = line_with(&tick, &[&format!("{down} #wipe dw.sys 1")]);
    let back = line_with(&tick, &[&format!("{down} #wipe_back dw.sys 1")]);
    assert_eq!(back, wipe + 1, "{}", tick.join("\n"));
    let edge = line_with(&tick, &["run function hello-world:cp_respawn_check"]);
    let held = "execute if score #wipe_back dw.sys matches 1 if entity @a unless entity \
                @a[tag=dw_wiped] ";
    let fires = line_with(&tick, &[held, "run function hello-world:trig_fell"]);
    let spent = line_with(
        &tick,
        &[held, "run scoreboard players set #wipe_back dw.sys 0"],
    );
    assert!(back < edge && edge < fires, "{}", tick.join("\n"));
    assert_eq!(spent, fires + 1, "{}", tick.join("\n"));

    let fire = function(&t, "cp_respawn_fire");
    assert_eq!(
        fire,
        [
            "scoreboard players set #wipe dw.sys 0",
            "tag @s remove dw_wiped"
        ],
        "the respawn spends its own claim and never the returning latch"
    );
    let setup = function(&t, "setup");
    for line in [
        "scoreboard objectives add dw.deaths deathCount",
        "scoreboard objectives add dw.death_ack dummy",
        "scoreboard players set #wipe dw.sys 0",
        "scoreboard players set #wipe_back dw.sys 0",
    ] {
        line_with(&setup, &[line]);
    }
    assert!(
        function(&t, "trig_fell")
            .iter()
            .any(|l| l.contains("[dw:complete hello-world trigger/fell]")),
        "the bundle states it fired"
    );
}

/// The sha256 of a tree's `datapack/` files, each by path and content.
fn datapack_hash(t: &BTreeMap<String, Vec<u8>>) -> (usize, String) {
    let mut h = Sha256::new();
    let mut n = 0;
    for (p, b) in t.iter().filter(|(p, _)| p.starts_with("datapack/")) {
        h.update(p.as_bytes());
        h.update([0]);
        h.update((b.len() as u64).to_le_bytes());
        h.update(b);
        n += 1;
    }
    let hex = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    (n, hex)
}

/// The checkpoint fixture's datapack, whose campaign declares no `wipe`
/// trigger. A change to what the fixture's own surfaces emit re-measures it,
/// against a build of the revision before the change.
const CHECKPOINTS_WITHOUT_A_WIPE: &str =
    "d30ef5f1d1e1ba889ea0ad9a20f2e4558a9e8b26029f4602fa27b47c363951da";

/// **Absence costs nothing** (acceptance 2): the checkpoint fixture, whose
/// campaign runs the very death edge a wipe trigger reads, builds the datapack
/// it built before the trigger existed; the same campaign with a wipe trigger
/// moves it.
#[test]
fn a_campaign_without_a_wipe_trigger_is_byte_identical() {
    let at = |tag: &str| {
        let dir = scratch(tag);
        common::copy_dir_all(
            &common::compiler_fixtures_dir().join("v06-checkpoints"),
            &dir,
        );
        dir
    };
    let (n, hash) = datapack_hash(&built(&at("absent")));
    println!("{n} datapack file(s): {hash}");
    assert!(n > 0);
    assert_eq!(hash, CHECKPOINTS_WITHOUT_A_WIPE);
    let with = at("present");
    common::patch_file(&with.join("quests.json"), |v| {
        let ts = &mut v["content"]["triggers"];
        if !ts.is_array() {
            *ts = json!([]);
        }
        ts.as_array_mut().unwrap().push(fell());
    });
    assert_ne!(datapack_hash(&built(&with)).1, hash);
}

/// **A wipe is a world** (acceptance 3): the critical path and the all world
/// perform no wipe; the branch plan holds one witness per wipe trigger, whose
/// entry deeds name it, whether or not an ending reads what it writes; the
/// ending only the fall reaches is listed with that world. Without the trigger
/// that ending is `DW1030`.
#[test]
fn a_wipe_is_a_world_and_never_the_critical_path() {
    let unread = json!({
        "id": "trigger/unread", "on": {"on": "wipe"},
        "effects": [{"type": "narrate", "style": "chat", "text": "Again."}]
    });
    let two = |v: &mut Value| {
        v["content"]["triggers"]
            .as_array_mut()
            .unwrap()
            .push(unread.clone());
    };
    let t = built(&forked("world", |_| {}, two));
    let main = read(&t, "critical-path.json");
    assert_eq!(
        main["format_version"],
        delvec::compiler::plan::CRITICAL_PATH_FORMAT_VERSION,
        "{main:#}"
    );
    assert!(wipes(main["steps"].as_array().unwrap()).is_empty());
    let all = read(&t, "validation/world-path-0.json");
    assert!(wipes(all["steps"].as_array().unwrap()).is_empty());
    let plan = read(&t, "validation/branch-plan.json");
    for act in ["trigger/fell", "trigger/unread"] {
        let steps = witness_steps(&t, act);
        let w = wipes(&steps);
        assert_eq!(w.len(), 1, "{steps:#?}");
        assert_eq!(w[0].1["trigger"], act);
        println!("{act}: {}", witnesses(&plan, act)[0]["id"]);
    }
    let fell = witnesses(&plan, "trigger/fell")[0]["id"].clone();
    let endings = read(&t, "validation/endings.json");
    let of = |id: &str| {
        endings["endings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["id"] == id)
            .unwrap_or_else(|| panic!("no {id}: {endings:#}"))["worlds"]
            .clone()
    };
    assert_eq!(of("ending/fallen"), json!([fell]));
    assert!(!of("ending/unbroken").as_array().unwrap().contains(&fell));

    let without = forked(
        "no-writer",
        |_| {},
        |v| v["content"]["triggers"] = json!([]),
    );
    let got: Vec<_> = ["validate", "analyze"]
        .iter()
        .flat_map(|verb| diags(&run(verb, &without, &[])))
        .collect();
    assert!(
        got.iter()
            .any(|(c, _, m)| c == "DW1030" && m.contains("ending/fallen")),
        "{got:#?}"
    );
}

/// A third objective beyond the exit, on the exit's side of the door, and the
/// fall held until the exit is reached; `at_exit` fires as the party reaches it.
fn beyond(at_exit: Vec<Value>) -> impl FnOnce(&mut Value) {
    move |v| {
        let q = &mut v["content"]["quests"][0];
        q["objectives"].as_array_mut().unwrap().push(json!({
            "id": "obj/beyond", "type": "reach-anchor", "after": ["obj/exit"],
            "anchor": "anchor/far-knock", "radius": 0,
            "title": "Come back to the door", "hint": "The door's far side.",
            "happening": {"text": "the party completes obj/beyond", "verb": "arrives"}
        }));
        let mut bundle = vec![json!({"type": "set-flag", "flag": "flag/out",
            "happening": {"text": "the party is out", "verb": "learns"}})];
        bundle.extend(at_exit);
        q["on_objective_complete"]["obj/exit"] = json!(bundle);
    }
}

fn checkpoint(anchor: &str) -> Value {
    json!({"type": "set-checkpoint", "anchor": anchor,
           "happening": {"text": "a place to come back to", "verb": "learns"}})
}

fn once_out(t: &mut Value) {
    t["requires_flags"] = json!(["flag/out"]);
}

/// The world cell of hello-room's `anchor`.
fn cell(t: &BTreeMap<String, Vec<u8>>, dir: &Path, anchor: &str) -> Value {
    let _ = t;
    let loaded = delvec::compiler::load::load_campaign_dir(dir).unwrap();
    let c = delvec::compiler::load::parse_loaded(&loaded).unwrap();
    let prefabs =
        delvec::compiler::registry::PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let plan = delvec::compiler::plan::Plan::build(&c, &prefabs).unwrap();
    let p = plan
        .anchors
        .iter()
        .find(|((_, a), _)| a == anchor)
        .and_then(|(_, r)| match r {
            delvec::compiler::plan::ResolvedAnchor::Point { pos, .. } => Some(*pos),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no point {anchor}"));
    json!(p)
}

/// The leg of world `act`'s exported walk that ends its walk to `objective`:
/// the cell it starts on.
fn leg_after_wipe(t: &BTreeMap<String, Vec<u8>>, act: &str) -> Value {
    let plan = read(t, "validation/branch-plan.json");
    let id = witnesses(&plan, act)[0]["id"].clone();
    let k = id
        .as_str()
        .unwrap()
        .trim_start_matches("world/")
        .to_string();
    let legs = read(t, &format!("validation/world-waypoints-{k}.json"))["legs"].clone();
    legs.as_array().unwrap().last().unwrap()["from"].clone()
}

/// **The party comes back on the seat** (acceptance 4): the witness's `wipe`
/// step carries the seat of the last checkpoint its path performed, and the
/// entry cell where it performed none, and stands in front of the first step at
/// which its gate holds; the next leg starts on that seat; with the way from
/// that seat to the next step sealed, the build is `DW0311`.
#[test]
fn a_performed_wipe_stands_the_party_on_the_active_checkpoint() {
    let act = "trigger/fell";
    // Two checkpoints: the last one performed reigns.
    let two = || vec![checkpoint("anchor/exit"), checkpoint("anchor/latch")];
    for (tag, set, seat) in [
        ("seat-last", two(), "anchor/latch"),
        ("seat-one", vec![checkpoint("anchor/exit")], "anchor/exit"),
        ("seat-none", vec![], "spawn"),
    ] {
        let dir = forked(tag, once_out, beyond(set));
        let t = built(&dir);
        let steps = witness_steps(&t, act);
        let w = wipes(&steps);
        assert_eq!(w.len(), 1, "{steps:#?}");
        let (at, step) = &w[0];
        let want = cell(&t, &dir, seat);
        println!("{tag}: step {at}: {step}");
        assert_eq!(step["seat"], want, "{tag}: {step}");
        assert!(step.get("transport").is_none(), "{tag}: {step}");
        assert_eq!(id_of(&steps[at - 1]), Some("obj/exit"), "{steps:#?}");
        assert_eq!(id_of(&steps[at + 1]), Some("obj/beyond"), "{steps:#?}");
        // The next leg starts on the seat. The exit's seat stands inside
        // `obj/beyond` already: the return completes it, and nobody walks.
        let walk = steps[at + 1]["steps"].as_array().unwrap();
        if seat == "anchor/exit" {
            assert!(walk.is_empty(), "{tag}: {}", steps[at + 1]);
        } else {
            assert_eq!(walk[0]["do"], "go", "{tag}: {}", steps[at + 1]);
            assert_eq!(leg_after_wipe(&t, act), want, "{tag}: the next leg");
        }
    }
    // Ungated, the fall comes in front of the very first act.
    let t = built(&forked("seat-first", |_| {}, beyond(two())));
    let steps = witness_steps(&t, act);
    let w = wipes(&steps);
    assert_eq!(id_of(&steps[w[0].0 + 1]), Some("obj/talk"), "{steps:#?}");

    // The door shut behind the party: the one checkpoint, set before it, is on
    // its far side. The step after that checkpoint is still reached from it, so
    // nothing but the leg out of the fall is unwalkable.
    let shut = json!({"type": "close-gate", "anchor": "anchor/door",
        "happening": {"text": "the door shuts", "verb": "seals"}});
    let dir = forked("seat-walled", once_out, |v| {
        beyond(vec![shut])(v);
        v["content"]["quests"][0]["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap()
            .push(checkpoint("anchor/latch"));
    });
    let out = dir.join("out");
    let r = build(&dir, &out);
    assert!(!r.status.success(), "built: {:?}", tree(&out).keys());
    let got = diags(&r);
    println!("{got:#?}");
    assert!(got.iter().any(|(c, _, _)| c == "DW0311"), "{got:#?}");
    assert!(!got.iter().any(|(c, _, _)| c == "DW0315"), "{got:#?}");
}

/// **A world's walk goes on from a landing**: where an objective's bundle puts
/// the party down away from the next step, every world path's exported legs hold
/// the walk from that landing, as the critical path's do, and the step names the
/// stance it ends on.
#[test]
fn a_world_path_walks_on_from_a_landing() {
    let carry = json!({"type": "teleport", "from": "party", "to": {"anchor": "anchor/latch"},
        "happening": {"text": "the party is set down at the latch", "verb": "arrives"}});
    let dir = forked("landing", |_| {}, beyond(vec![carry]));
    let t = built(&dir);
    let landing = cell(&t, &dir, "anchor/latch");
    let worlds = read(&t, "validation/branch-plan.json")["branches"]
        .as_array()
        .unwrap()
        .len();
    let mut paths = vec![(
        "critical-path.json".to_string(),
        "validation/critical-path-waypoints.json".to_string(),
    )];
    paths.extend((0..worlds).map(|k| {
        (
            format!("validation/world-path-{k}.json"),
            format!("validation/world-waypoints-{k}.json"),
        )
    }));
    assert!(paths.len() > 1, "no world path");
    for (path, legs) in &paths {
        let steps = read(&t, path)["steps"].as_array().unwrap().clone();
        let exit = steps
            .iter()
            .position(|s| id_of(s) == Some("obj/exit"))
            .unwrap();
        assert_eq!(steps[exit]["transport"], landing, "{path}: {steps:#?}");
        assert_eq!(id_of(&steps[exit + 1]), Some("obj/beyond"), "{path}");
        assert!(
            steps[exit + 1]["steps"][0]["stand"].is_array(),
            "{path}: the walk from the landing has no stance: {}",
            steps[exit + 1]
        );
        let last = read(&t, legs)["legs"].as_array().unwrap().last().unwrap()["from"].clone();
        assert_eq!(last, landing, "{legs}");
    }
}

/// **Every wipe trigger has its witness** (acceptance 6): one `wipe_<trigger>`
/// per trigger, with no bonfire and with a gate on either axis, asserting in
/// order that the fallen party fires nothing, that the return fires it, leaves
/// its first effect behind and spends the latch, that the next tick fires
/// nothing, and that a broken gate fires nothing and leaves no latch.
#[test]
fn every_declared_wipe_trigger_has_its_running_server_witness() {
    let more = |v: &mut Value| {
        let ts = v["content"]["triggers"].as_array_mut().unwrap();
        for (id, gate, flag) in [
            ("trigger/needs", "requires_flags", "flag/fell"),
            ("trigger/until", "forbids_flags", "flag/needs"),
        ] {
            ts.push(json!({"id": id, "on": {"on": "wipe"}, gate: [flag],
                "effects": [{"type": "set-flag",
                    "flag": format!("flag/{}", id.trim_start_matches("trigger/")),
                    "happening": {"text": id, "verb": "learns"}}]}));
        }
    };
    let t = built(&plain("witness", |_| {}, more));
    let made: Vec<&String> = t.keys().filter(|p| p.contains("/test/wipe_")).collect();
    assert_eq!(made.len(), 3, "{made:?}");
    for (id, gated) in [("fell", false), ("needs", true), ("until", true)] {
        let body: Vec<String> = text(
            &t,
            &format!("packtest-datapack/data/{NS}/test/wipe_{id}.mcfunction"),
        )
        .lines()
        .map(str::to_string)
        .collect();
        println!("{}\n", body.join("\n"));
        let marks: Vec<&str> = body
            .iter()
            .map(String::as_str)
            .filter(|l| *l == "function hello-world:tick" || l.starts_with("assert "))
            .collect();
        let tick = "function hello-world:tick";
        let not = format!("assert score #trig_{id} dw.sys matches 0");
        let yes = format!("assert score #trig_{id} dw.sys matches 1");
        let spent = "assert score #wipe_back dw.sys matches 0";
        let effect = format!("assert score #party dw.f_{id} matches 1");
        let mut want: Vec<&str> = vec![tick, &not, tick, &yes, spent, &effect, tick, &not];
        if gated {
            want.extend([tick, not.as_str(), spent]);
        }
        assert_eq!(marks, want, "wipe_{id}");
        let latch = "scoreboard players set #wipe_back dw.sys 1";
        assert_eq!(
            body.iter().filter(|l| *l == latch).count(),
            if gated { 2 } else { 1 }
        );
    }
}

/// `fields` on the wipe trigger is refused with `code` at `at`, in the wipe's
/// own words, and the same trigger without them raises none of `code`.
fn refused(tag: &str, code: &str, at: &str, words: &str, edit: impl FnOnce(&mut Value)) {
    let has = |dir: &Path| -> Vec<(String, String, String)> {
        diags(&run("validate", dir, &[]))
            .into_iter()
            .filter(|(c, _, _)| c == code)
            .collect()
    };
    let clean = has(&plain(&format!("{tag}-clean"), |_| {}, |_| {}));
    assert!(clean.is_empty(), "{tag}: the primary: {clean:#?}");
    let got = has(&plain(tag, edit, |_| {}));
    let want = format!("/content/triggers/0{at}");
    assert!(
        got.iter().any(|(_, p, m)| *p == want && m.contains(words)),
        "{tag}: no {code} at {want} saying {words:?}: {got:#?}"
    );
    println!("{tag}: {got:#?}");
}

#[test]
fn dw0427_a_wipe_names_nobody() {
    refused("presser", "DW0427", "/audience", "wipe", |t| {
        t["audience"] = json!("presser");
    });
}

#[test]
fn dw0194_a_wipe_watches_no_cell() {
    refused("at", "DW0194", "/at", "wipe", |t| {
        t["at"] = json!("anchor/exit");
    });
}

#[test]
fn dw1052_a_wipe_is_no_press() {
    for (field, value) in [
        ("prop", json!({"block": "minecraft:stone_button"})),
        ("highlight", json!({"within": 4})),
        ("release", json!(true)),
        ("answers", json!({"not_yet": "Not yet."})),
    ] {
        refused(field, "DW1052", &format!("/{field}"), "wipe", |t| {
            t[field] = value;
        });
    }
}

#[test]
fn dw0503_no_actor_in_a_wipe_bundle() {
    refused("actor", "DW0503", "/effects", "wipe", |t| {
        t["effects"][1]["audience"] = json!("actor");
    });
}
