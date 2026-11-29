//! spec-0144 §9, round 6 — the `run` effect: a verb of `QuestEffect` that calls
//! a function the campaign wrote under `content/function/`.
//!
//! * the emitted line, for no audience, a player audience, a body audience and
//!   an `in` box, in the order the document lists the effects;
//! * a path the campaign does not ship is `DW1148` at the effect's pointer, at
//!   every nesting depth, and silent once the file is written;
//! * `repeat` on it is `DW1102`;
//! * a function that calls itself with no count that bounds it is `DW0984`;
//! * the ledger counts the `run` effects and the functions they name.
//!
//! Every campaign here is the `souls-bonfire` fixture (which declares a wave)
//! with an actor added and `effects` on the talk objective's completion.

use crate::common;

use std::collections::BTreeMap;

use delvec::compiler::authored::content::{self, run_effects};
use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildOutput};
use delvec::compiler::load::load_campaign_dir;
use delvec::compiler::plan::{Plan, namespace_of};
use delvec::compiler::registry::{FullEntityRegistry, FullItemRegistry, PrefabRegistry};
use delvewright_dsl::{Campaign, Diagnostic, parse_campaign, validate_campaign_with};
use serde_json::{Value, json};

const PROBE: &[u8] = b"say a function the campaign wrote\n";

fn prefabs() -> PrefabRegistry {
    PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap()
}

/// The fixture, with an actor, `effects` on the talk objective's completion and
/// `files` (campaign-relative path, bytes) as inputs beside its documents.
fn campaign(effects: Vec<Value>, files: &[(&str, &[u8])]) -> (Campaign, BTreeMap<String, Vec<u8>>) {
    let dir = common::compiler_fixtures_dir().join("souls-bonfire");
    let loaded = load_campaign_dir(&dir).unwrap();
    let mut c = parse_campaign(&loaded.raw).expect("fixture parses");
    let q = &mut c.quests.content;
    let anchor = q.waves[0].anchor.as_str().to_string();
    q.actors.push(
        serde_json::from_value(json!({"id": "actor/moth", "entity": "minecraft:bat",
            "anchor": anchor, "vulnerable": true}))
        .unwrap(),
    );
    let bundle = q.quests[0]
        .on_objective_complete
        .get_mut(&delvewright_dsl::ObjectiveId("obj/talk".to_string()))
        .unwrap();
    for e in effects {
        bundle.push(serde_json::from_value(e).expect("the effect parses"));
    }
    let mut inputs = loaded.inputs;
    for (rel, bytes) in files {
        inputs.insert((*rel).to_string(), bytes.to_vec());
    }
    (c, inputs)
}

fn errors(c: &Campaign) -> Vec<Diagnostic> {
    validate_campaign_with(
        c,
        &FullItemRegistry::v1_21_11(),
        &prefabs(),
        &FullEntityRegistry::v1_21_11(),
    )
    .into_iter()
    .filter(|x| x.severity == delvewright_dsl::Severity::Error)
    .collect()
}

/// The build, or the refusal it ends on as the build prints it.
fn try_build(c: &Campaign, inputs: &BTreeMap<String, Vec<u8>>) -> Result<BuildOutput, String> {
    let prefabs = prefabs();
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
    emit::build(
        &plan,
        inputs,
        &structures,
        &CommandTree::v1_21_11(),
        &prefabs,
        None,
        &BTreeMap::new(),
    )
    .map_err(|e| format!("{e:?}"))
}

/// Every function of the pack, by its path under `function/`, as lines.
fn functions(out: &BuildOutput) -> BTreeMap<String, Vec<String>> {
    out.iter()
        .filter(|(p, _)| p.starts_with("datapack/") && p.ends_with(".mcfunction"))
        .map(|(p, b)| {
            let name = p
                .rsplit_once("/function/")
                .map_or(p.as_str(), |(_, n)| n)
                .trim_end_matches(".mcfunction")
                .to_string();
            (
                name,
                String::from_utf8_lossy(b)
                    .lines()
                    .map(str::to_string)
                    .collect(),
            )
        })
        .collect()
}

/// The `content/` diagnostics (`DW1148` among them) `validate` raises for `c`
/// over `inputs`.
fn content_diags(c: &Campaign, inputs: &BTreeMap<String, Vec<u8>>) -> Vec<Diagnostic> {
    let content = content::from_inputs(inputs);
    content::check(c, &prefabs(), &content).0
}

/// The selector the emitter aims a `clear-effect` at `audience` with: the one
/// the engine's own effect on that body names.
fn engine_selector(audience: &Value) -> String {
    let (c, inputs) = campaign(
        vec![json!({"type": "clear-effect", "effect": "minecraft:glowing", "audience": audience})],
        &[],
    );
    let out = try_build(&c, &inputs).expect("the reference builds");
    let sel = functions(&out)
        .into_values()
        .flatten()
        .find_map(|l| {
            l.strip_prefix("effect clear ")
                .and_then(|r| r.strip_suffix(" minecraft:glowing"))
                .map(str::to_string)
        })
        .expect("the reference emits `effect clear <selector> minecraft:glowing`");
    sel
}

/// **The emitted line, at each audience, at its place** (acceptance 9): no
/// audience calls the function once; `audience` or `in` runs it as each one
/// addressed, at its place; the lines keep the order the document lists the
/// effects in.
#[test]
fn a_run_is_emitted_at_its_place_for_each_audience() {
    let wave = json!({"wave": "wave/guards"});
    let actor = json!({"actor": "actor/moth"});
    let boxed = json!({"anchor": "anchor/exit", "extent": [1, 1, 1]});
    let run = |extra: Value| {
        let mut e = json!({"type": "run", "function": "probe"});
        for (k, v) in extra.as_object().unwrap() {
            e[k] = v.clone();
        }
        e
    };
    let (c, inputs) = campaign(
        vec![
            json!({"type": "play-sound", "sound": "minecraft:block.note_block.bell"}),
            run(json!({})),
            run(json!({"audience": "party"})),
            run(json!({"audience": wave})),
            run(json!({"audience": actor})),
            run(json!({"in": boxed})),
            json!({"type": "play-sound", "sound": "minecraft:block.note_block.harp"}),
        ],
        &[("content/function/probe.mcfunction", PROBE)],
    );
    let e = errors(&c);
    assert!(e.is_empty(), "{e:#?}");
    let cd = content_diags(&c, &inputs);
    assert!(cd.is_empty(), "{cd:#?}");
    let ns = namespace_of(&c);
    let out = try_build(&c, &inputs).expect("the campaign builds");

    let (wave_sel, actor_sel) = (engine_selector(&wave), engine_selector(&actor));
    let want_bare = format!("function {ns}:probe");
    let call = |who: &str| format!("execute as {who} at @s run function {ns}:probe");
    let fns = functions(&out);
    let (file, lines) = fns
        .iter()
        .find(|(_, ls)| ls.iter().any(|l| l.contains("block.note_block.bell")))
        .expect("the bundle is emitted");
    let at = |needle: &dyn Fn(&str) -> bool, what: &str| {
        lines
            .iter()
            .position(|l| needle(l))
            .unwrap_or_else(|| panic!("{file} holds no {what}: {lines:#?}"))
    };
    let before = at(&|l| l.contains("block.note_block.bell"), "first line");
    let bare = at(&|l| *l == want_bare, "bare call");
    let party = at(&|l| *l == call("@a"), "party call");
    let waves = at(&|l| *l == call(&wave_sel), "wave call");
    let actors = at(&|l| *l == call(&actor_sel), "actor call");
    let boxes = at(
        &|l| {
            l.starts_with("execute as @a[")
                && l.ends_with(&format!("at @s run function {ns}:probe"))
        },
        "boxed call",
    );
    let after = at(&|l| l.contains("block.note_block.harp"), "last line");
    assert!(
        before < bare
            && bare < party
            && party < waves
            && waves < actors
            && actors < boxes
            && boxes < after,
        "the calls keep the order the document lists them in: {lines:#?}"
    );
    // Each stands once: the bare call, and one per audience.
    for needle in [&want_bare, &call("@a"), &call(&wave_sel), &call(&actor_sel)] {
        assert_eq!(
            lines.iter().filter(|l| *l == needle).count(),
            1,
            "`{needle}` once in {file}"
        );
    }
    println!(
        "run binding: 6 run effect(s) emitted in {file}, from `{want_bare}` to `{}`",
        lines[boxes]
    );
}

/// **A path nothing holds is `DW1148` at the effect's pointer** (acceptance 9),
/// at the root and at depth, and silent once the file is written.
#[test]
fn a_path_nothing_holds_is_dw1148_at_the_effects_pointer() {
    let nested = json!({"type": "sequence", "steps": [
        {"at_ticks": 0, "effects": [{"type": "run", "function": "deep"}]}
    ]});
    for (label, function) in [
        ("an absent file", "nowhere"),
        ("a namespaced path", "hello-world:probe"),
        ("a function tag", "#probe"),
    ] {
        let (c, inputs) = campaign(
            vec![json!({"type": "run", "function": function}), nested.clone()],
            &[("content/function/probe.mcfunction", PROBE)],
        );
        let d: Vec<Diagnostic> = content_diags(&c, &inputs)
            .into_iter()
            .filter(|d| d.code == "DW1148")
            .collect();
        assert!(
            d.iter().any(|d| d.path.ends_with("/function")
                && d.path.starts_with("/content/")
                && d.message.contains(&format!("`{function}`"))),
            "{label}: {d:#?}"
        );
        // The nested one names `deep`, which nothing ships either.
        assert!(
            d.iter()
                .any(|d| d.path.contains("/steps/0/effects/0/")
                    || d.path.contains("/steps/0/effects/0")),
            "{label}: the nested run is judged: {d:#?}"
        );
        assert_eq!(d.len(), 2, "{label}: {d:#?}");
        assert_eq!(d[0].stage, "quests");
        // The build refuses it too, by the same code.
        let err = try_build(&c, &inputs).expect_err("the build refuses");
        assert!(err.contains("DW1148"), "{label}: {err}");
    }
    // The repair: write both files, and nothing is raised.
    let (c, inputs) = campaign(
        vec![
            json!({"type": "run", "function": "nowhere"}),
            nested.clone(),
        ],
        &[
            ("content/function/nowhere.mcfunction", PROBE),
            ("content/function/deep.mcfunction", PROBE),
        ],
    );
    let d = content_diags(&c, &inputs);
    assert!(d.is_empty(), "{d:#?}");
    assert!(try_build(&c, &inputs).is_ok());
    // The walk reaches the nested one, at its pointer.
    let sites = run_effects(&c);
    assert_eq!(sites.len(), 2, "{sites:?}");
    assert!(sites[1].1.ends_with("/steps/0/effects/0"), "{sites:?}");
}

/// **`repeat` on it is `DW1102`** (acceptance 9): a function that wants a
/// cadence schedules itself.
#[test]
fn a_repeat_on_a_run_is_dw1102() {
    let (c, _) = campaign(
        vec![json!({"type": "run", "function": "probe",
                    "repeat": {"times": 3, "every_ticks": 5}})],
        &[("content/function/probe.mcfunction", PROBE)],
    );
    let d: Vec<_> = errors(&c)
        .into_iter()
        .filter(|d| d.code == "DW1102")
        .collect();
    assert_eq!(d.len(), 1, "{d:#?}");
    assert!(d[0].path.ends_with("/repeat"), "{}", d[0].path);
    assert!(d[0].message.contains("`run`"), "{}", d[0].message);
    // The same effect with no cadence is clean.
    let (c, _) = campaign(
        vec![json!({"type": "run", "function": "probe"})],
        &[("content/function/probe.mcfunction", PROBE)],
    );
    assert!(errors(&c).is_empty());
}

/// **A function that calls itself is `DW0984`** (acceptance 9): the call and
/// everything it calls in the same tick are counted, and a cycle no count
/// bounds is refused.
#[test]
fn a_self_calling_function_is_dw0984() {
    let looping: &[u8] = b"say again\nfunction {{own:loop}}\n";
    let (c, inputs) = campaign(
        vec![json!({"type": "run", "function": "loop"})],
        &[("content/function/loop.mcfunction", looping)],
    );
    assert!(content_diags(&c, &inputs).is_empty());
    let err = try_build(&c, &inputs).expect_err("a cycle no count bounds is refused");
    assert!(err.contains("DW0984"), "{err}");
    // The red side's repair: the same effect over a function that does not call
    // itself builds.
    let (c, inputs) = campaign(
        vec![json!({"type": "run", "function": "loop"})],
        &[("content/function/loop.mcfunction", PROBE)],
    );
    assert!(try_build(&c, &inputs).is_ok());
}

/// **The ledger counts the `run` effects and the functions they name**
/// (spec-0144 §11): two effects naming one function are two effects and one
/// function; the binding line states both, zeroes included.
#[test]
fn the_ledger_counts_the_run_effects() {
    let (c, inputs) = campaign(
        vec![
            json!({"type": "run", "function": "probe"}),
            json!({"type": "run", "function": "probe", "audience": "party"}),
            json!({"type": "run", "function": "other"}),
        ],
        &[
            ("content/function/probe.mcfunction", PROBE),
            ("content/function/other.mcfunction", PROBE),
            ("content/function/spare.mcfunction", PROBE),
        ],
    );
    let out = try_build(&c, &inputs).expect("builds");
    let ledger: Value =
        serde_json::from_slice(out.get("validation/content.json").expect("the ledger")).unwrap();
    assert_eq!(ledger["run_effects"], 3, "{ledger}");
    assert_eq!(
        ledger["run_functions"],
        json!(["other", "probe"]),
        "{ledger}"
    );
    // Calls by a `run` are read off the finished tree: only `spare` is left.
    assert_eq!(ledger["uncalled"].as_array().unwrap().len(), 1, "{ledger}");
    // A campaign with no `run` states zero.
    let (c0, in0) = campaign(vec![], &[]);
    let out0 = try_build(&c0, &in0).expect("builds");
    let l0: Value = serde_json::from_slice(out0.get("validation/content.json").unwrap()).unwrap();
    assert_eq!(l0["run_effects"], 0);
    assert_eq!(l0["run_functions"], json!([]));
}
