//! spec-0153 §3 — a body states its size and its footing. `scale` and
//! `knockback_resistance` ride every body a creator arms (a wave's mob, its
//! re-seat, a mount, an actor's puppet and its free twin), and a declared
//! `scale` is the size every geometric proof judges the body at.
//!
//! Three things are held here: the two entries on the emitted summons; the
//! refusals a larger body earns where the kind's own size builds (`DW0312`,
//! `DW1089`); and that one function answers a body's size, every consumer
//! asked over the same generated bodies and every call site named.

use crate::common;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildFailure, BuildOutput};
use delvec::compiler::load::load_campaign_dir;
use delvec::compiler::nav;
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::{FullEntityRegistry, FullItemRegistry, PrefabRegistry};
use delvewright_dsl::{Campaign, DSL_VERSION, MobAttributes, parse_campaign};
use serde_json::{Value, json};

// ---------------------------------------------------------------------------
// Criterion 8 — the two attributes ride every body the type rides
// ---------------------------------------------------------------------------

/// The souls-bonfire fixture (its `wave/guards` re-seats on a rest) with a
/// mount under the wave's mob and two actors, one struck and one inert, the
/// struck one loosed by a beat. `attributes` is what each of the four bodies
/// declares.
fn armed(attributes: Option<Value>) -> BuildOutput {
    let dir = common::compiler_fixtures_dir().join("souls-bonfire");
    let loaded = load_campaign_dir(&dir).unwrap();
    let mut c = parse_campaign(&loaded.raw).expect("fixture parses");
    let with = |mut v: Value| {
        if let Some(a) = &attributes {
            v["attributes"] = a.clone();
        }
        v
    };
    let q = &mut c.quests.content;
    let anchor = q.waves[1].anchor.as_str().to_string();
    q.waves[0].mobs[0] = serde_json::from_value(with(json!({
        "entity": "minecraft:zombie", "count": 1,
        "mount": with(json!({"entity": "minecraft:zombie_horse"}))
    })))
    .unwrap();
    for (id, vulnerable) in [("actor/struck", true), ("actor/inert", false)] {
        q.actors.push(
            serde_json::from_value(with(json!({"id": id, "entity": "minecraft:zombie",
                "anchor": anchor, "vulnerable": vulnerable})))
            .unwrap(),
        );
    }
    let bundle = q.quests[0]
        .on_objective_complete
        .get_mut(&delvewright_dsl::ObjectiveId("obj/talk".to_string()))
        .unwrap();
    for e in [
        json!({"type": "spawn-actor", "actor": "actor/struck"}),
        json!({"type": "spawn-actor", "actor": "actor/inert"}),
        json!({"type": "unleash-actor", "actor": "actor/struck",
               "happening": {"verb": "arrives", "text": "it turns on the party"}}),
    ] {
        bundle.push(serde_json::from_value(e).expect("the effect parses"));
    }
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    build(&c, &prefabs, &common::prefabs_dir(), &loaded.inputs)
        .unwrap_or_else(|e| panic!("the build succeeds: {e:?}"))
}

fn build(
    c: &Campaign,
    prefabs: &PrefabRegistry,
    lib: &Path,
    inputs: &BTreeMap<String, Vec<u8>>,
) -> Result<BuildOutput, BuildFailure> {
    let plan = Plan::build(c, prefabs).expect("plan builds");
    let mut structures: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for area in &plan.areas {
        for piece in &area.pieces {
            for t in &piece.templates {
                let bytes = std::fs::read(lib.join(&t.structure_file)).unwrap();
                structures.insert(t.structure_file.clone(), bytes);
            }
        }
    }
    emit::build(
        &plan,
        inputs,
        &structures,
        &CommandTree::v1_21_11(),
        prefabs,
        None,
        &BTreeMap::new(),
    )
}

/// Every datapack line that summons, with the function it is in.
fn summons(out: &BuildOutput) -> Vec<(String, String)> {
    out.iter()
        .filter(|(p, _)| p.starts_with("datapack/") && p.ends_with(".mcfunction"))
        .flat_map(|(p, b)| {
            let name = p.rsplit('/').next().unwrap().to_string();
            String::from_utf8_lossy(b)
                .lines()
                .filter(|l| l.contains("summon minecraft:zombie"))
                .map(|l| (name.clone(), l.to_string()))
                .collect::<Vec<_>>()
        })
        .collect()
}

const SCALE: &str = r#"{id:"minecraft:scale",base:0.5}"#;
const FOOTING: &str = r#"{id:"minecraft:knockback_resistance",base:0.4}"#;
const PLANTED: &str = r#"{id:"minecraft:knockback_resistance",base:1"#;

#[test]
fn the_two_attributes_ride_every_body_the_type_rides() {
    let out = armed(Some(json!({"scale": 0.5, "knockback_resistance": 0.4})));
    let all = summons(&out);
    let of = |tag: &str| -> Vec<&(String, String)> {
        let found: Vec<_> = all.iter().filter(|(_, l)| l.contains(tag)).collect();
        assert!(!found.is_empty(), "no summon wears `{tag}`: {all:#?}");
        found
    };
    let count = |l: &str, needle: &str| l.matches(needle).count();

    // The wave's body and its mount: one summon holds both, so each entry is
    // there twice. The re-seat a rest makes runs that same summon.
    let wave = of("dw_wave_guards");
    let reseat = out
        .iter()
        .find(|(p, _)| p.ends_with("/wave_reseat_guards.mcfunction"))
        .map(|(_, b)| String::from_utf8_lossy(b).to_string())
        .expect("the wave re-seats on a rest");
    assert!(
        reseat.lines().any(|l| l.ends_with(":spawn_guards")),
        "the re-seat runs the spawn: {reseat}"
    );
    assert!(
        wave.iter().any(|(f, _)| f == "spawn_guards.mcfunction"),
        "{wave:#?}"
    );
    for (f, l) in &wave {
        assert_eq!(count(l, SCALE), 2, "{f}: {l}");
        assert_eq!(count(l, FOOTING), 2, "{f}: {l}");
    }

    // The struck actor: the compiler's 1 on the puppet that must not be
    // knocked off its mark, the declared value on the twin that fights.
    let puppets = of("dw_pup_struck\"");
    for (f, l) in puppets
        .iter()
        .filter(|(_, l)| !l.contains("at @e[tag=dw_pup_struck"))
    {
        assert_eq!(count(l, SCALE), 1, "{f}: {l}");
        assert_eq!(count(l, PLANTED), 1, "{f}: {l}");
        assert_eq!(count(l, "minecraft:knockback_resistance"), 1, "{f}: {l}");
    }
    let twins: Vec<_> = all
        .iter()
        .filter(|(f, _)| f == "unleash_struck.mcfunction")
        .collect();
    assert!(!twins.is_empty(), "{all:#?}");
    for (f, l) in twins {
        assert_eq!(count(l, SCALE), 1, "{f}: {l}");
        assert_eq!(count(l, FOOTING), 1, "{f}: {l}");
        assert_eq!(count(l, "minecraft:knockback_resistance"), 1, "{f}: {l}");
    }

    // The inert actor's puppet carries both as declared.
    for (f, l) in of("dw_pup_inert\"") {
        assert_eq!(count(l, SCALE), 1, "{f}: {l}");
        assert_eq!(count(l, FOOTING), 1, "{f}: {l}");
    }
}

/// Absent, neither entry is written, and a document that spells the other
/// four alone emits what it always did: the summons hold exactly the entries
/// declared.
#[test]
fn an_absent_size_or_footing_writes_nothing() {
    for attributes in [None, Some(json!({"max_health": 12.0}))] {
        let out = armed(attributes.clone());
        for (f, l) in summons(&out) {
            assert!(!l.contains("minecraft:scale"), "{f}: {l}");
            if !l.contains("dw_pup_struck\"") {
                assert!(!l.contains("minecraft:knockback_resistance"), "{f}: {l}");
            }
        }
        let path = String::from_utf8_lossy(&out["critical-path.json"]);
        assert!(!path.contains("\"scale\""), "{attributes:?}");
    }
}

/// Each number is bounded by the pinned game's own range (`DW0100`), on every
/// body that declares it.
#[test]
fn dw0100_a_size_or_a_footing_outside_the_games_range() {
    let dir = common::compiler_fixtures_dir().join("souls-bonfire");
    let loaded = load_campaign_dir(&dir).unwrap();
    let codes = |attributes: Value| -> Vec<String> {
        let mut c = parse_campaign(&loaded.raw).unwrap();
        c.quests.content.waves[0].mobs[0].attributes =
            Some(serde_json::from_value(attributes).unwrap());
        diagnostics(
            &c,
            &PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap(),
        )
        .into_iter()
        .filter(|(code, _)| code == "DW0100")
        .map(|(_, path)| path)
        .collect()
    };
    for (field, bad, good) in [
        ("scale", [0.06, 16.5], [0.0625, 16.0]),
        ("knockback_resistance", [-0.1, 1.1], [0.0, 1.0]),
    ] {
        for v in bad {
            let at = codes(json!({ field: v }));
            assert_eq!(
                at,
                [format!("/content/waves/0/mobs/0/attributes/{field}")],
                "{field} {v}"
            );
        }
        for v in good {
            assert!(codes(json!({ field: v })).is_empty(), "{field} {v}");
        }
    }
}

fn diagnostics(c: &Campaign, prefabs: &PrefabRegistry) -> Vec<(String, String)> {
    delvewright_dsl::validate_campaign_with(
        c,
        &FullItemRegistry::v1_21_11(),
        prefabs,
        &FullEntityRegistry::v1_21_11(),
    )
    .into_iter()
    .filter(|d| d.severity() == delvewright_dsl::Severity::Error)
    .map(|d| (d.code.to_string(), d.path.clone()))
    .collect()
}

// ---------------------------------------------------------------------------
// Criterion 9 — a scaled body is judged at its scale
// ---------------------------------------------------------------------------

/// A lit stone hall, floor course `y = 3`, six cells high over a floor nine
/// wide, and behind a doorway one column wide and two high (`x = 12`,
/// `z = 5`) the pen the census counts in. `low` closes the hall two cells
/// over its floor.
const ROOM: &str = "size-hall";
const SIZE: [i32; 3] = [21, 11, 11];

fn hall(low: bool) -> Vec<([i32; 3], &'static str)> {
    let [sx, sy, sz] = SIZE;
    let roof = if low { 6 } else { sy - 1 };
    let mut by: BTreeMap<[i32; 3], &'static str> = BTreeMap::new();
    for x in 0..sx {
        for y in 0..sy {
            for z in 0..sz {
                let shell = x == 0 || x == sx - 1 || z == 0 || z == sz - 1;
                let wall = x == 12 && !(z == 5 && (4..=5).contains(&y));
                if y < 4 || y >= roof || shell || wall {
                    by.insert([x, y, z], "minecraft:stone");
                }
            }
        }
    }
    for x in [3, 7, 10, 15, 18] {
        for z in [2, 5, 8] {
            by.insert([x, 3, z], "minecraft:glowstone");
        }
    }
    by.into_iter().collect()
}

/// The hall as a campaign whose first beat summons one zombie at `scale`, and
/// a census of the wave in the pen.
fn write_hall(tag: &str, low: bool, scale: f64) -> (PathBuf, PathBuf) {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("body-size")
        .join(format!("{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let lib = root.join("prefabs");
    common::write_single_prefab(
        &lib,
        ROOM,
        SIZE,
        &hall(low),
        json!({
            "spawn": { "pos": [2, 4, 5], "facing": "east", "role": "entry" },
            "anchor/keeper-stand": { "pos": [3, 4, 2], "facing": "east" },
            "anchor/exit": { "pos": [18, 4, 2] },
            "anchor/hall": { "pos": [8, 4, 5] },
            "anchor/pen": { "pos": [17, 4, 5] }
        }),
    );
    let dir = common::campaign_bound_to(&root.join("campaign"), ROOM);
    let mut quests = json!({
        "dsl_version": DSL_VERSION, "campaign_id": "hello-world", "stage": "quests",
        "content": {
            "quests": [{
                "id": "quest/open-the-door",
                "trigger": { "type": "campaign-start" },
                "objectives": [
                    { "type": "talk-to", "id": "obj/talk", "npc": "npc/keeper" },
                    { "type": "reach-anchor", "id": "obj/exit", "anchor": "anchor/exit",
                      "radius": 1, "after": ["obj/talk"] }
                ],
                "on_objective_complete": {
                    "obj/talk": [{ "type": "spawn-wave", "wave": "wave/hall" }]
                },
                "on_complete": [{ "type": "campaign-complete" }]
            }],
            "waves": [{ "id": "wave/hall", "anchor": "anchor/hall", "mobs": [
                { "entity": "minecraft:zombie", "count": 1, "attributes": { "scale": scale } }
            ]}],
            "state": [{ "id": "state/penned", "scope": "party",
                "counts": { "region": { "anchor": "anchor/pen", "extent": [2, 1, 2] },
                            "of": { "wave": "wave/hall" } } }]
        }
    });
    // A census is read: something is told the first time a body is counted.
    let on = common::census_when(&mut quests["content"], "state/penned");
    quests["content"]["triggers"] = json!([{ "id": "trigger/penned", "on": on, "effects": [
        { "type": "narrate", "text": "Something stands in the pen.", "style": "chat" }
    ]}]);
    std::fs::write(
        dir.join("quests.json"),
        serde_json::to_string_pretty(&quests).unwrap(),
    )
    .unwrap();
    common::declare_story_dir(&dir);
    (dir, lib)
}

fn build_hall(tag: &str, low: bool, scale: f64) -> Result<BuildOutput, (String, String)> {
    let (dir, lib) = write_hall(tag, low, scale);
    let loaded = load_campaign_dir(&dir).unwrap();
    let mut c = common::parse_raw(&loaded.raw).expect("the case parses");
    delvewright_dsl::tag_translatables(&mut c);
    let prefabs = PrefabRegistry::load_dir(&lib).unwrap();
    let refused = diagnostics(&c, &prefabs);
    assert!(refused.is_empty(), "the case validates: {refused:#?}");
    build(&c, &prefabs, &lib, &BTreeMap::new()).map_err(|e| match e {
        BuildFailure::Diagnostic { code, message } => (code.to_string(), message),
        e => panic!("expected a diagnostic, got {e:?}"),
    })
}

#[test]
fn a_scaled_body_is_judged_at_its_scale() {
    let fp = nav::entity_footprint("minecraft:zombie", Some(&scaled(3.0)));
    assert_eq!(fp.cells(), (9, 6), "a zombie of scale 3 is 1.8 by 5.85");
    assert_eq!(
        nav::entity_footprint("minecraft:zombie", None).cells(),
        (1, 2)
    );

    // Under a ceiling two cells over the floor: the kind's own size stands,
    // three times it does not.
    build_hall("low-1", true, 1.0).unwrap_or_else(|e| panic!("scale 1 builds: {e:?}"));
    let (code, message) = build_hall("low-3", true, 3.0).expect_err("refused");
    assert_eq!(code, "DW0312", "{message}");
    assert!(
        message.contains("`scale` 3") && message.contains("9 column(s) by 6 cell(s) high"),
        "the refusal says which size did not fit: {message}"
    );

    // In the tall hall it is seated, clear of every wall by its whole width…
    build_hall("tall-1", false, 1.0).unwrap_or_else(|e| panic!("scale 1 builds: {e:?}"));
    // …and the pen behind a doorway one column wide is out of its reach.
    let (code, message) = build_hall("tall-3", false, 3.0).expect_err("refused");
    assert_eq!(code, "DW1089", "{message}");
    assert!(message.contains("`scale` 3"), "{message}");
}

/// The heights the pinned server holds a scaled rider at over a scaled
/// carrier (`docs/reference/npc-moves.md` §5), the camel's own override among
/// them.
#[test]
fn a_scaled_rider_sits_where_the_server_holds_it() {
    for (carrier, rider, carried, feet) in [
        ("minecraft:zombie_horse", 1.0, 1.0, 0.618_75),
        ("minecraft:zombie_horse", 3.0, 1.0, -0.781_25),
        ("minecraft:zombie_horse", 1.0, 2.0, 1.937_5),
        ("minecraft:zombie_horse", 0.5, 3.0, 3.606_25),
        ("minecraft:pig", 3.0, 1.0, -1.231_25),
        ("minecraft:pig", 1.0, 2.0, 1.037_5),
        ("minecraft:camel", 1.0, 2.0, 3.3),
        ("minecraft:camel", 0.5, 3.0, 5.65),
        ("minecraft:spider", 1.0, 2.0, 0.83),
        ("minecraft:spider", 0.5, 3.0, 1.945),
    ] {
        let got = nav::rider_feet_over(
            ("minecraft:zombie", Some(&scaled(rider))),
            (carrier, Some(&scaled(carried))),
        );
        assert!(
            (got - feet).abs() < 1e-4,
            "a zombie of {rider} on a {carrier} of {carried}: {got}, measured {feet}"
        );
    }
}

// ---------------------------------------------------------------------------
// One function answers a body's size
// ---------------------------------------------------------------------------

fn scaled(s: f64) -> MobAttributes {
    MobAttributes {
        scale: Some(s),
        ..Default::default()
    }
}

/// The generated bodies: every kind class the size rule tells apart (narrow,
/// wide, tall, flat, a skinned body's stand-in) by scales either side of every
/// column and cell boundary.
fn bodies() -> Vec<(&'static str, Option<MobAttributes>)> {
    let mut out = Vec::new();
    for kind in [
        "minecraft:zombie",
        "minecraft:enderman",
        "minecraft:ravager",
        "minecraft:cat",
        "minecraft:spider",
        "minecraft:iron_golem",
        "minecraft:bat",
    ] {
        out.push((kind, None));
        for s in [0.0625, 0.5, 1.0, 1.2, 1.7, 2.0, 3.0, 7.5, 16.0] {
            out.push((kind, Some(scaled(s))));
        }
    }
    out
}

/// Every footprint consumer, asked over the same generated bodies: the size
/// each answers is the kind's own at scale 1 times the scale declared.
#[test]
fn one_function_answers_a_bodys_size() {
    let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9;
    let base = armed_campaign();
    let mut asked = 0usize;
    for (kind, attributes) in bodies() {
        let (w1, h1) = nav::entity_dims(kind, None);
        let s = attributes.and_then(|a| a.scale).unwrap_or(1.0);
        let want = (w1 * s, h1 * s);
        let cells = nav::Footprint::for_dims(want.0, want.1).cells();
        let att = attributes.as_ref();
        let say = |who: &str, got: String| {
            format!("{who} answers {got} for `{kind}` at {s}, where the body is {want:?}")
        };

        let mut c = base.clone();
        let q = &mut c.quests.content;
        q.actors[0].entity = kind.to_string();
        q.actors[0].attributes = attributes;
        q.waves[0].mobs[0].entity = kind.to_string();
        q.waves[0].mobs[0].attributes = attributes;
        let (actor, mob) = (
            &c.quests.content.actors[0],
            &c.quests.content.waves[0].mobs[0],
        );

        // Asked as a size.
        for (who, got) in [
            ("nav::entity_dims", nav::entity_dims(kind, att)),
            ("nav::actor_body_dims", nav::actor_body_dims(&c, actor)),
            ("nav::mob_body_dims", nav::mob_body_dims(mob)),
        ] {
            assert!(near(got, want), "{}", say(who, format!("{got:?}")));
            asked += 1;
        }
        // Asked as the cells it fills.
        for (who, got) in [
            ("nav::entity_footprint", nav::entity_footprint(kind, att)),
            ("nav::actor_footprint", nav::actor_footprint(&c, actor)),
            ("nav::mob_footprint", nav::mob_footprint(mob)),
        ] {
            assert_eq!(
                got.cells(),
                cells,
                "{}",
                say(who, format!("{:?}", got.cells()))
            );
            asked += 1;
        }
        // Asked as a box standing at a cell: what a click meets, and what a
        // posted place holds clear of a lethal volume.
        let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
        let plan = Plan::build(&c, &prefabs).expect("plan builds");
        let bx = delvec::compiler::bodies::body_box(kind, att, [0, 0, 0]);
        let got = (bx.hi[0] - bx.lo[0], bx.hi[1] - bx.lo[1]);
        assert!(
            near(got, want),
            "{}",
            say("bodies::body_box", format!("{got:?}"))
        );
        let standing = delvec::compiler::click::standing(&plan);
        let target = standing
            .iter()
            .find(|t| {
                matches!(&t.thing, delvec::compiler::click::Thing::Body(id) if id == "actor/struck")
            })
            .expect("the actor stands");
        let got = (
            target.bx.hi[0] - target.bx.lo[0],
            target.bx.hi[1] - target.bx.lo[1],
        );
        assert!(
            near(got, want),
            "{}",
            say("click::standing", format!("{got:?}"))
        );
        // The answer box encloses it.
        let (aw, ah) = delvec::compiler::bodies::answer_box_dims(kind, att);
        assert!(
            aw + 0.005 >= want.0 && ah + 0.005 >= want.1,
            "{}",
            say("bodies::answer_box_dims", format!("{:?}", (aw, ah)))
        );
        asked += 3;
    }
    eprintln!(
        "a body's size: {asked} answer(s) over {} generated bodies, one size each",
        bodies().len()
    );
}

/// The campaign the generated bodies are laid into: a summoned actor and a wave
/// stack.
fn armed_campaign() -> Campaign {
    let dir = common::compiler_fixtures_dir().join("souls-bonfire");
    let loaded = load_campaign_dir(&dir).unwrap();
    let mut c = parse_campaign(&loaded.raw).expect("fixture parses");
    let q = &mut c.quests.content;
    let anchor = q.waves[1].anchor.as_str().to_string();
    q.actors.push(
        serde_json::from_value(json!({"id": "actor/struck", "entity": "minecraft:zombie",
            "anchor": anchor}))
        .unwrap(),
    );
    q.triggers[0].effects.push(
        serde_json::from_value(json!({"type": "spawn-actor", "actor": "actor/struck"})).unwrap(),
    );
    c
}

/// **Every site that asks the size of a kind says whose `attributes` it
/// asks with.** A site that passes `None` sizes the body at its kind's own
/// scale, which is right only for a body that declares none; each is named
/// here with the reason, and red on a site the table lacks and on a row no
/// site has. A `scale` read anywhere but the size function itself is red.
#[test]
fn every_site_that_sizes_a_kind_alone_is_named() {
    const NO_ATTRIBUTES: &[(&str, &str, &str)] = &[
        ("compiler/bodies.rs", "npc_hitbox_dims", "an NPC"),
        (
            "compiler/clearance.rs",
            "volumes",
            "an NPC; an actor the document lacks",
        ),
        ("compiler/click.rs", "standing", "an NPC"),
        ("compiler/crosshair.rs", "scene", "an NPC"),
        ("compiler/eclipse.rs", "bodies", "an NPC"),
        ("compiler/lethal.rs", "npc_body", "an NPC"),
        (
            "compiler/sculk.rs",
            "made_reach",
            "a body authored content makes",
        ),
        ("compiler/emit/npc.rs", "npc_summon_rows", "an NPC"),
        (
            "compiler/nav/counted.rs",
            "check_censuses",
            "an NPC; every body of a kind",
        ),
        ("compiler/nav/npc.rs", "npc_render_width", "an NPC"),
    ];
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    walk(&src, &mut files);
    let mut alone: BTreeSet<(String, String)> = BTreeSet::new();
    let mut sites = 0usize;
    let mut readers: BTreeSet<String> = BTreeSet::new();
    for p in &files {
        let rel = p
            .strip_prefix(&src)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if rel.ends_with("/tests.rs") {
            continue;
        }
        let (text, _) = common::source_scan::production(&std::fs::read_to_string(p).unwrap());
        let code: String = text
            .lines()
            .map(|l| l.split("//").next().unwrap_or("").to_string() + "\n")
            .collect();
        for token in [
            "entity_dims(",
            "entity_footprint(",
            "answer_box_dims(",
            "body_box(",
        ] {
            for (i, _) in code.match_indices(token) {
                let before = &code[..i];
                let prev = before.chars().next_back().unwrap_or(' ');
                if prev.is_alphanumeric() || prev == '_' || prev == '.' || before.ends_with("fn ") {
                    continue;
                }
                let args = call_args(&code[i + token.len()..]);
                if token == "body_box(" && args.len() != 3 {
                    continue; // another module's box, of another signature
                }
                sites += 1;
                if args.get(1).map(String::as_str) == Some("None") {
                    alone.insert((rel.clone(), enclosing_fn(before)));
                }
            }
        }
        if code.contains("a.scale)") {
            readers.insert(rel);
        }
    }
    let table: BTreeSet<(String, String)> = NO_ATTRIBUTES
        .iter()
        .map(|(f, n, _)| (f.to_string(), n.to_string()))
        .collect();
    let missing: Vec<_> = alone.difference(&table).collect();
    let stale: Vec<_> = table.difference(&alone).collect();
    assert!(
        missing.is_empty() && stale.is_empty(),
        "sites sizing a body with no `attributes`, unnamed: {missing:?}; rows no site has: {stale:?}"
    );
    assert!(sites > alone.len(), "{sites} site(s) examined");
    // The size function multiplies. The others carry the number as declared:
    // the summon's own entry, the muster's figure, the words of two refusals.
    let known: BTreeSet<String> = [
        "compiler/emit/equipment.rs",
        "compiler/emit/wave.rs",
        "compiler/muster.rs",
        "compiler/nav/counted.rs",
        "compiler/nav/world/body.rs",
    ]
    .map(str::to_string)
    .into();
    assert!(
        readers.is_subset(&known) && readers.contains("compiler/nav/world/body.rs"),
        "a declared scale is read at {readers:?}"
    );
    eprintln!(
        "sites that size a kind: {sites} call(s), {} function(s) with no attributes, each named",
        alone.len()
    );
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// The top-level arguments of the call whose text starts just past its `(`.
fn call_args(rest: &str) -> Vec<String> {
    let mut depth = 0i32;
    let mut args = vec![String::new()];
    for ch in rest.chars() {
        match ch {
            ')' | ']' | '}' if depth == 0 => break,
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                args.push(String::new());
                continue;
            }
            _ => {}
        }
        args.last_mut().unwrap().push(ch);
    }
    args.iter()
        .map(|a| a.trim().to_string())
        .filter(|a| !a.is_empty())
        .collect()
}

/// The function a position in a file is in: the last `fn` declared before it.
fn enclosing_fn(before: &str) -> String {
    before
        .lines()
        .rev()
        .find_map(common::source_scan::fn_name)
        .unwrap_or("")
        .to_string()
}
