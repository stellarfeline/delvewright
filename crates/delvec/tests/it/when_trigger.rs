//! **The `when` trigger** (spec-0145 §5.3, round 6): a trigger that fires
//! when a declared condition turns true. What it is to the proofs follows from
//! its condition's standing: a story-only one over data the walk dates makes
//! it a consequence, credited in every world and performed by nobody; a
//! derived one with a place makes it an act the path performs with a `when`
//! step; an opaque one makes it free, credited nowhere. The fields it does not
//! take are refused by the rules that already refuse them where they bind to
//! nothing.
//!
//! Every campaign is the hello-world fixture with one `when` trigger added,
//! validated, analysed and built by the binary over the pinned test library.

use crate::conditions::{built, cond_campaign, text};
use crate::content_copy::{diags, run};

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// One condition `condition/c` of `subject` over `test`.
fn cond(subject: &str, test: &[&str]) -> Value {
    json!([{"id": "condition/c", "subject": subject, "test": test}])
}

/// The keeper's beat has set this flag: a story-only clause the walk dates.
const TALKED: &str = "if score {{score:flag/talked}} matches 1";

/// A member stands in the keep: a place.
const IN_KEEP: &str = "if entity @a[{{within:area/keep}}]";

/// A clause the engine does not read: the dimension the test runs in.
const OPAQUE: &str = "if dimension minecraft:overworld";

/// The hello-world campaign with `conditions` and one `when` trigger
/// `trigger/w` on `condition/c` that sets `flag/w`, `edit` applied to it
/// after, and `doc` applied to the whole quests document last.
fn when_trigger(
    name: &str,
    conditions: Value,
    edit: impl FnOnce(&mut Value),
    doc: impl FnOnce(&mut Value),
) -> PathBuf {
    cond_campaign(&format!("wt-{name}"), conditions, |q| {
        let mut t = json!({
            "id": "trigger/w",
            "on": {"on": "when", "condition": "condition/c"},
            "effects": [
                {"type": "set-flag", "flag": "flag/w"},
                {"type": "narrate", "style": "chat", "text": "Something answers."}
            ]
        });
        edit(&mut t);
        q["content"]["triggers"] = json!([t]);
        doc(q);
    })
}

/// Every diagnostic `verb` raises over `dir` whose code is one of `codes`.
fn raised(verb: &str, dir: &Path, codes: &[&str]) -> Vec<(String, String, String)> {
    diags(&run(verb, dir, &[]))
        .into_iter()
        .filter(|(c, _, _)| codes.contains(&c.as_str()))
        .collect()
}

/// The refusal codes of spec-0145 §5.3 and the reference check.
const FIELD_CODES: [&str; 6] = ["DW0194", "DW0964", "DW1016", "DW1052", "DW0427", "DW0112"];

/// **The fields a `when` trigger does not take** (acceptance 10, spec-0145
/// §5.3): each one edit of the primary, refused by the rule that refuses the
/// field where it binds to nothing, at its pointer; the primary itself, a
/// `party` trigger over a story-only condition, raises none of them; a
/// `player` condition names its member, so `audience: presser` on it passes
/// and an `answers` on it has no press to follow.
#[test]
fn the_fields_a_when_trigger_does_not_take_are_refused_by_their_rules() {
    let primary = when_trigger("primary", cond("party", &[TALKED]), |_| {}, |_| {});
    let got = raised("validate", &primary, &FIELD_CODES);
    assert!(got.is_empty(), "the primary: {got:#?}");
    let arms: [(&str, &str, Value, &str, &str); 8] = [
        ("at", "party", json!({"at": "anchor/exit"}), "DW0194", "/at"),
        (
            "prop",
            "party",
            json!({"prop": {"block": "minecraft:stone_button"}}),
            "DW0964",
            "/prop",
        ),
        (
            "highlight",
            "party",
            json!({"highlight": {"within": 4}}),
            "DW1016",
            "/highlight",
        ),
        (
            "release",
            "party",
            json!({"release": true}),
            "DW1052",
            "/release",
        ),
        (
            "presser",
            "party",
            json!({"audience": "presser"}),
            "DW0427",
            "/audience",
        ),
        (
            "answers",
            "party",
            json!({"answers": {"not_yet": "Not yet."}}),
            "DW0427",
            "/answers",
        ),
        (
            "member-answers",
            "player",
            json!({"answers": {"not_yet": "Not yet."}}),
            "DW1052",
            "/answers",
        ),
        (
            "undeclared",
            "party",
            json!({"on": {"on": "when", "condition": "condition/nobody"}}),
            "DW0112",
            "/on/condition",
        ),
    ];
    for (name, subject, fields, code, at) in arms {
        let dir = when_trigger(
            name,
            cond(subject, &[TALKED]),
            |t| {
                for (k, v) in fields.as_object().unwrap() {
                    t[k] = v.clone();
                }
            },
            |_| {},
        );
        let got = raised("validate", &dir, &FIELD_CODES);
        let want = format!("/content/triggers/0{at}");
        assert!(
            got.iter().any(|(c, p, _)| c == code && *p == want),
            "{name}: no {code} at {want}: {got:#?}"
        );
        assert!(
            got.iter().all(|(c, p, _)| c == code && *p == want),
            "{name}: more than {code} at {want}: {got:#?}"
        );
        println!("{name}: {code} at {want}");
    }
    // A member's condition names its member: the presser it fires as.
    let member = when_trigger(
        "member-presser",
        cond("player", &[TALKED]),
        |t| t["audience"] = json!("presser"),
        |_| {},
    );
    let got = raised("validate", &member, &FIELD_CODES);
    assert!(got.is_empty(), "a member's presser: {got:#?}");
}

/// **`answers` on an event no hand presses that names its actor**
/// (spec-0145 §5.3, `DW1052` by its own quantifier): a shot and an item
/// raised each name their shooter or holder, so `DW0427` has nobody to ask
/// for, and neither is a press, so no line could follow one. Each is refused
/// at `/answers`; the same trigger with no `answers` raises no `DW1052`.
#[test]
fn answers_on_a_shot_or_an_item_raised_is_dw1052() {
    let kinds: [(&str, Value); 2] = [
        (
            "shot",
            json!({"on": {"on": "shot"}, "at": "anchor/exit",
                   "prop": {"block": "minecraft:target"}}),
        ),
        (
            "use-item",
            json!({"on": {"on": "use-item", "item": "minecraft:spyglass", "range": 3},
                   "at": "anchor/exit"}),
        ),
    ];
    for (name, fields) in kinds {
        for with_answers in [true, false] {
            let dir = when_trigger(
                &format!("answers-{name}-{with_answers}"),
                cond("party", &[TALKED]),
                |t| {
                    for (k, v) in fields.as_object().unwrap() {
                        t[k] = v.clone();
                    }
                    if with_answers {
                        t["answers"] = json!({"not_yet": "Not yet."});
                    }
                },
                |_| {},
            );
            let got = raised("validate", &dir, &["DW1052", "DW0427"]);
            if with_answers {
                assert!(
                    got.iter()
                        .any(|(c, p, _)| c == "DW1052" && p == "/content/triggers/0/answers"),
                    "{name}: no DW1052 at /answers: {got:#?}"
                );
                assert!(
                    !got.iter().any(|(c, _, _)| c == "DW0427"),
                    "{name}: names its actor: {got:#?}"
                );
                println!("{name}: DW1052 at /content/triggers/0/answers");
            } else {
                assert!(got.is_empty(), "{name} with no answers: {got:#?}");
            }
        }
    }
}

/// The binding line `verb` prints over `dir`.
fn binding(verb: &str, dir: &Path) -> String {
    let o = run(verb, dir, &[]);
    let all = String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr);
    all.lines()
        .find(|l| l.contains("condition binding:"))
        .unwrap_or_else(|| panic!("no binding line: {all}"))
        .to_string()
}

/// The `obj/exit` reach waits on `flag/w`, which only the trigger sets.
fn exit_waits_on_w(q: &mut Value) {
    q["content"]["quests"][0]["objectives"][1]["requires_flags"] = json!(["flag/w"]);
}

/// **Credited in every world, or in none** (acceptance 10): the exit is gated
/// on the flag only `trigger/w` sets. Over a story-only condition the trigger
/// is a consequence — counted so on the binding line, read by no step, and the
/// campaign builds with no step performing it; over an opaque one it is free,
/// the flag is credited nowhere and the build is `DW0203`, whose message names
/// the condition and its opaque clause. A trigger read nowhere else keeps its
/// condition read (`DW1156` silent).
#[test]
fn a_consequence_is_credited_in_every_world_and_a_free_trigger_in_none() {
    let consequence = when_trigger(
        "consequence",
        cond("party", &[TALKED]),
        |_| {},
        exit_waits_on_w,
    );
    let line = binding("validate", &consequence);
    println!("{line}");
    assert!(
        line.contains("1 when trigger(s) (1 consequence, 0 act, 0 free)"),
        "{line}"
    );
    let got = raised("analyze", &consequence, &["DW0203", "DW0204", "DW1156"]);
    assert!(got.is_empty(), "the consequence: {got:#?}");
    let t = built(&consequence);
    let path: Value = serde_json::from_slice(&t["critical-path.json"]).unwrap();
    let performing: Vec<&Value> = path["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| crate::common::id_of(s) == Some("trigger/w"))
        .collect();
    assert!(
        performing.is_empty(),
        "a consequence is performed by nobody: {performing:?}"
    );
    let ledger: Value = serde_json::from_str(&text(&t, "validation/conditions.json")).unwrap();
    assert_eq!(ledger["when_triggers"]["consequence"], 1, "{ledger:#}");
    let reader = &ledger["rows"][0]["read_by"];
    assert!(
        reader
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["site"] == "/content/triggers/0/on/condition"),
        "{ledger:#}"
    );

    // Every world the flow model enumerates holds the consequence's flag.
    let held = worlds_holding(&consequence, "flag/w");
    assert!(held.0 > 0 && held.0 == held.1, "{held:?}");

    let free = when_trigger("free", cond("party", &[OPAQUE]), |_| {}, exit_waits_on_w);
    let line = binding("validate", &free);
    println!("{line}");
    assert!(
        line.contains("1 when trigger(s) (0 consequence, 0 act, 1 free)"),
        "{line}"
    );
    let got = raised("analyze", &free, &["DW0203"]);
    println!("{got:#?}");
    assert!(
        got.iter()
            .any(|(_, _, m)| m.contains("condition/c") && m.contains(OPAQUE)),
        "the free trigger: {got:#?}"
    );
    let held = worlds_holding(&free, "flag/w");
    assert!(held.1 > 0 && held.0 == 0, "{held:?}");
}

/// How many of the flow model's worlds over `dir` hold `flag`, and how many
/// worlds it enumerates.
fn worlds_holding(dir: &Path, flag: &str) -> (usize, usize) {
    let loaded = delvec::compiler::load::load_campaign_dir(dir).expect("loads");
    let c = delvec::compiler::load::parse_loaded(&loaded).expect("parses");
    let flow = delvec::compiler::flow::Flow::new(&c);
    let n = flow.world_count();
    let held = (0..n)
        .filter(|&i| flow.world_flags(i).contains(flag))
        .count();
    (held, n)
}

/// **The guaranteed stance credits a consequence** (spec-0145 §5.3): the
/// walk a path's readers take (`Flow::walk_for_performing`, an ambient
/// producer credited only once the path performs its trigger) credits a
/// consequence's flag with no step performing it, as soon as its terms hold —
/// after the keeper's beat sets `flag/talked`, never before it. The arm of
/// `Walk::credits` that reads `Flow::is_consequence` is the only line that
/// credits it there: a free trigger over the same campaign is credited by no
/// walk of either stance.
#[test]
fn the_guaranteed_stance_credits_a_consequence_once_its_terms_hold() {
    let held_by_stance = |dir: &Path| -> Vec<(String, bool, bool)> {
        let loaded = delvec::compiler::load::load_campaign_dir(dir).expect("loads");
        let c = delvec::compiler::load::parse_loaded(&loaded).expect("parses");
        let flow = delvec::compiler::flow::Flow::new(&c);
        let p = flow.playthrough();
        let mut g = flow.walk_for_performing(&p);
        let mut out = Vec::new();
        for step in &p.steps {
            let before = g.flags().contains("flag/w");
            g.take(step);
            out.push((step.objective.clone(), before, g.flags().contains("flag/w")));
        }
        out
    };
    let consequence = when_trigger(
        "guaranteed-consequence",
        cond("party", &[TALKED]),
        |_| {},
        exit_waits_on_w,
    );
    let steps = held_by_stance(&consequence);
    println!("consequence, guaranteed stance: {steps:?}");
    let talk = steps
        .iter()
        .find(|(o, _, _)| o == "obj/talk")
        .expect("the keeper's step");
    assert!(!talk.1, "credited before its terms hold: {steps:?}");
    assert!(talk.2, "not credited once its terms hold: {steps:?}");
    let free = when_trigger("guaranteed-free", cond("party", &[OPAQUE]), |_| {}, |_| {});
    let steps = held_by_stance(&free);
    println!("free, guaranteed stance: {steps:?}");
    assert!(steps.iter().all(|(_, b, a)| !b && !a), "{steps:?}");
}

/// **A path that needs an act performs it with a `when` step** (acceptance
/// 10): the exit is gated on the flag a trigger sets when a member stands in
/// the keep. The trigger is an act; the exported path performs it with a
/// `when` step that names the trigger, stands in the keep and waits on the
/// trigger's marker, in front of the exit; its PackTest fires it by putting
/// the dummy in the keep, and not before.
#[test]
fn a_path_that_needs_an_act_performs_it_with_a_when_step() {
    let act = when_trigger("act", cond("party", &[IN_KEEP]), |_| {}, exit_waits_on_w);
    let line = binding("validate", &act);
    println!("{line}");
    assert!(
        line.contains("1 when trigger(s) (0 consequence, 1 act, 0 free)"),
        "{line}"
    );
    let t = built(&act);
    let path: Value = serde_json::from_slice(&t["critical-path.json"]).unwrap();
    let steps = path["steps"].as_array().unwrap();
    let at = steps
        .iter()
        .position(|s| {
            crate::common::kind_of(s) == "when" && crate::common::id_of(s) == Some("trigger/w")
        })
        .unwrap_or_else(|| panic!("no when step performs the trigger: {path:#}"));
    let exit = steps
        .iter()
        .position(|s| crate::common::id_of(s) == Some("obj/exit"))
        .expect("the exit step");
    assert!(
        at < exit,
        "the act comes before the step that reads its flag"
    );
    let step = &steps[at];
    println!("{step}");
    assert!(step.get("objective").is_none(), "{step}");
    // Format 23 (spec-0150 §5): a `perform` step of the verb passing on the
    // trigger's firing, walked into its place — the keep, the whole of
    // hello-world's one room, so a cell of its floor.
    assert_eq!(
        step["passes"],
        serde_json::json!([{"fired": "trigger/w", "once": true}]),
        "{step}"
    );
    let stand = crate::common::stand_of(step).expect("walked into its place");
    assert_eq!(stand[1], 65, "the stand is inside the keep: {step}");
    let tpl = text(
        &t,
        "packtest-datapack/data/hello-world/test/when_trigger_w.mcfunction",
    );
    println!("{tpl}");
    let ticks: Vec<usize> = tpl
        .lines()
        .enumerate()
        .filter(|(_, l)| *l == "function hello-world:tick")
        .map(|(i, _)| i)
        .collect();
    assert_eq!(ticks.len(), 2, "{tpl}");
    let lines: Vec<&str> = tpl.lines().collect();
    assert_eq!(lines[ticks[0] + 1], "assert score #trig_w dw.sys matches 0");
    assert_eq!(lines[ticks[1] + 1], "assert score #trig_w dw.sys matches 1");
    assert!(
        lines[ticks[0]..ticks[1]]
            .iter()
            .any(|l| l.starts_with("tp ")),
        "the dummy is put in the keep between the two ticks: {tpl}"
    );

    // The tick polls the edge as the party, after the condition tick.
    let tick = text(&t, "datapack/data/hello-world/function/tick.mcfunction");
    let first = tick.lines().next().unwrap_or("");
    assert_eq!(first, "function hello-world:condition_tick", "{tick}");
    assert!(
        tick.contains(
            "execute if score #party dw.c_c matches 1 run scoreboard players set #whn_w dw.sys 1"
        ),
        "a derived condition is read by its score: {tick}"
    );
}

/// **A member's `when` fires as the member** (spec-0145 §5.3): over a
/// `player` condition the poll marks each member it holds for, unlatches each
/// it does not, and dispatches as each marked, unlatched member, whose
/// dispatch latches them.
#[test]
fn a_members_when_fires_as_each_member_on_their_own_turn() {
    let member = when_trigger(
        "member",
        cond("player", &["if entity @s[{{within:area/keep}}]"]),
        |t| t["audience"] = json!("presser"),
        |_| {},
    );
    let t = built(&member);
    let tick = text(&t, "datapack/data/hello-world/function/tick.mcfunction");
    for l in [
        "tag @a remove dw_whn_w",
        "execute as @a if score @s dw.c_c matches 1 run tag @s add dw_whn_w",
        "tag @a[tag=!dw_whn_w] remove dw_wh_w",
        "execute as @a[tag=dw_whn_w,tag=!dw_wh_w] unless score #trig_w dw.sys matches 1 run \
         function hello-world:when_w",
    ] {
        assert!(tick.lines().any(|x| x == l), "no `{l}`: {tick}");
    }
    let dispatch = text(&t, "datapack/data/hello-world/function/when_w.mcfunction");
    assert_eq!(
        dispatch.lines().collect::<Vec<_>>(),
        vec!["tag @s add dw_wh_w", "function hello-world:trig_w"]
    );
}

/// **One main hand holds one stack** (round 5's finding): a condition whose
/// clauses read two different items in the main hand never holds, and is
/// `DW0847` at its `test`; the same two read in `container.*` validate.
#[test]
fn a_condition_reading_two_items_in_the_main_hand_is_dw0847() {
    let two = when_trigger(
        "two-hands",
        cond(
            "party",
            &[
                "if items entity @a weapon.mainhand minecraft:stick",
                "if items entity @a weapon.mainhand minecraft:torch",
            ],
        ),
        |_| {},
        |_| {},
    );
    let got = raised("validate", &two, &["DW0847"]);
    assert!(
        got.iter()
            .any(|(_, p, m)| p == "/content/conditions/0/test" && m.contains("main hand")),
        "{got:#?}"
    );
    let apart = when_trigger(
        "two-slots",
        cond(
            "party",
            &[
                "if items entity @a weapon.mainhand minecraft:stick",
                "if items entity @a container.* minecraft:torch",
            ],
        ),
        |_| {},
        |_| {},
    );
    let got = raised("validate", &apart, &["DW0847"]);
    assert!(got.is_empty(), "{got:#?}");
}

/// **What a consequence writes is dated by the story that causes it**
/// (spec-0145 §5.3): its fill and its clear are forced writes at the step
/// whose completion sets the flag it waits on, and neither is in the world
/// before it. Where an act nobody orders may set that flag as well, the
/// consequence may fire at any time: its fill walls from load and floors
/// nothing, and its clear is credited nowhere, as any trigger's the path does
/// not perform.
#[test]
fn a_consequences_writes_are_dated_where_the_story_opens_its_gate() {
    let writes = |t: &mut Value| {
        let region = |x: u32| json!({"anchor": "anchor/exit", "extent": [x, 0, 0]});
        t["effects"] = json!([
            {"type": "fill-region", "region": region(0), "block": "minecraft:stone"},
            {"type": "clear-region", "region": region(1)}
        ]);
    };
    let events = |dir: &Path| {
        let loaded = delvec::compiler::load::load_campaign_dir(dir).expect("loads");
        let c = delvec::compiler::load::parse_loaded(&loaded).expect("parses");
        let prefabs =
            delvec::compiler::registry::PrefabRegistry::load_dir(&crate::common::prefabs_dir())
                .unwrap();
        let plan = delvec::compiler::plan::Plan::build(&c, &prefabs).expect("plan builds");
        let talk = plan.objective_steps["obj/talk"];
        let of: Vec<(bool, usize, bool)> = plan
            .region_events
            .iter()
            // The keeper's own beat opens the keep's gate.
            .filter(|e| e.write != delvec::compiler::plan::RegionWrite::Unseal)
            .map(|e| (e.fills(), e.fire_step, e.is_forced()))
            .collect();
        (talk, of)
    };
    let dated = when_trigger("dated", cond("party", &[TALKED]), writes, |_| {});
    let (talk, of) = events(&dated);
    assert!(talk > 0, "the keeper's step is not the first");
    assert_eq!(of, [(true, talk, true), (false, talk, true)]);

    let early =
        when_trigger("dated-early", cond("party", &[TALKED]), writes, |q| {
            q["content"]["triggers"].as_array_mut().unwrap().push(json!({
            "id": "trigger/early", "at": "anchor/exit", "on": {"on": "approach", "range": 2},
            "effects": [{"type": "set-flag", "flag": "flag/talked"}]
        }));
        });
    let (_, of) = events(&early);
    assert_eq!(
        of,
        [(true, 0, false)],
        "a flag an approach may set dates nothing"
    );
}
