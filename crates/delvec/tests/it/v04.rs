//! DSL v0.4 (spec-0008 + addendum, spec-0009) end-to-end emission tests, driven
//! by the `v04-showcase` fixture campaign which exercises every new verb: a
//! skinned (mannequin) NPC, props, narration, wave tuning, NPC move/despawn,
//! environment triggers, a cutscene, named given items, and flag-gated dialogue.

use crate::common;

use std::collections::BTreeMap;

use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{self, BuildOutput};
use delvec::compiler::load::load_campaign_dir;
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::{FullEntityRegistry, FullItemRegistry, PrefabRegistry};
use delvewright_dsl::{parse_campaign, validate_campaign_with};

fn fixture_dir() -> std::path::PathBuf {
    common::compiler_fixtures_dir().join("v04-showcase")
}

/// Build the v0.4 showcase, returning the build output.
fn build_showcase() -> BuildOutput {
    build_dir(&fixture_dir())
}

/// Build the campaign at `dir` (the showcase or a patched copy of it).
fn build_dir(dir: &std::path::Path) -> BuildOutput {
    let dir = dir.to_path_buf();
    let loaded = load_campaign_dir(&dir).unwrap();
    let campaign = parse_campaign(&loaded.raw).expect("v04-showcase parses");
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();

    // DSL validation with the full registries must be clean (no diagnostics).
    let items = FullItemRegistry::v1_21_11();
    let entities = FullEntityRegistry::v1_21_11();
    let diags = validate_campaign_with(&campaign, &items, &prefabs, &entities);
    assert!(
        diags.is_empty(),
        "v04-showcase must validate clean: {diags:#?}"
    );

    let plan = Plan::build(&campaign, &prefabs).expect("plan builds");
    let mut structures: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for area in &plan.areas {
        for piece in &area.pieces {
            for t in &piece.templates {
                let bytes = std::fs::read(common::prefabs_dir().join(&t.structure_file)).unwrap();
                structures.insert(t.structure_file.clone(), bytes);
            }
        }
    }
    let mut skins: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for npc in &campaign.npcs.content.npcs {
        if let Some(skin) = &npc.skin {
            let png = std::fs::read(dir.join("skins").join(format!("{}.png", skin.texture_id)))
                .expect("skin png present");
            skins.insert(skin.texture_id.clone(), png);
        }
    }
    let tree = CommandTree::v1_21_11();
    emit::build(
        &plan,
        &loaded.inputs,
        &structures,
        &tree,
        &prefabs,
        None,
        &skins,
    )
    .expect("every emitted command validates")
}

/// A dialogue option and the objective it completes can each read the same
/// datum (the gallery's `Read the label.` is `at-most 5`, its objective's guard
/// `at-most 9`). The mask PackTest must drive the datum to ONE value meeting
/// both: driving each term to its own boundary left `labels-read` at 9 — the
/// objective's line written after the option's — and the template asserted the
/// option displayed at a value its own `at-most 5` hides.
///
/// Judged by a model of the option's condition run over the template's own
/// writes, never by the expected lines: at every bit-0 assert the asserted bit
/// must equal "quest active, objective pending, datum <= 5 and <= 9".
#[test]
fn dialogue_mask_drives_one_datum_read_by_option_and_objective_jointly() {
    let dir = std::env::temp_dir().join(format!("dw-v04-mask-joint-datum-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    common::copy_dir_all(&fixture_dir(), &dir);
    common::patch_file(&dir.join("quests.json"), |q| {
        let c = &mut q["content"];
        c["state"] = serde_json::json!([{
            "id": "state/labels-read", "initial": 0, "name": "Labels read",
            "note": "A datum the option and its objective both read.", "scope": "party"
        }]);
        let mut found = 0;
        let mut found_quest = None;
        for (quest_idx, quest) in c["quests"].as_array_mut().unwrap().iter_mut().enumerate() {
            for obj in quest["objectives"].as_array_mut().unwrap() {
                if obj["id"] == "obj/talk" {
                    // A write, so the datum is live (`DW0501`).
                    found_quest = Some(quest_idx);
                    obj["requires_state"] = serde_json::json!([
                        {"state": "state/labels-read", "op": "at-most", "value": 9}
                    ]);
                    found += 1;
                }
            }
        }
        assert_eq!(found, 1, "obj/talk patched");
        let quest = &mut c["quests"][found_quest.unwrap()];
        if quest["on_objective_complete"].is_null() {
            quest["on_objective_complete"] = serde_json::json!({});
        }
        let on = quest["on_objective_complete"]
            .as_object_mut()
            .unwrap()
            .entry("obj/talk")
            .or_insert(serde_json::json!([]));
        on.as_array_mut().unwrap().push(serde_json::json!(
            {"type": "add-state", "state": "state/labels-read", "amount": 1}
        ));
    });
    common::patch_file(&dir.join("dialogue.json"), |d| {
        let mut found = 0;
        for tree in d["content"]["dialogues"].as_array_mut().unwrap() {
            for node in tree["nodes"].as_array_mut().unwrap() {
                if node["id"] != "dlg/greet" {
                    continue;
                }
                let opts = node["options"].as_array_mut().unwrap();
                let mut sibling = None;
                for opt in opts.iter_mut() {
                    if opt["label"] == "I'll clear the keep." {
                        // The ungated completing sibling `DW0191` demands, as the
                        // gallery's `Skip the label.` stands beside its gated one;
                        // appended, so it takes a later bit than the one judged.
                        let mut skip = opt.clone();
                        skip["label"] = serde_json::json!("Skip it.");
                        sibling = Some(skip);
                        opt["requires_state"] = serde_json::json!([
                            {"state": "state/labels-read", "op": "at-most", "value": 5}
                        ]);
                        found += 1;
                    }
                }
                opts.extend(sibling);
            }
        }
        assert_eq!(found, 1, "the completing option patched");
    });
    let out = build_dir(&dir);
    let pt = std::str::from_utf8(
        &out["packtest-datapack/data/v04-showcase/test/dlg_mask_keeper_greet.mcfunction"],
    )
    .unwrap();

    let mut score: BTreeMap<String, i64> = BTreeMap::new();
    let mut bit: Option<u32> = None;
    let mut judged = 0;
    for line in pt.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        if let ["scoreboard", "players", "set", holder, obj, v] = w[..] {
            let v: i64 = v.parse().unwrap();
            if holder == "#dmlo_keeper_greet" {
                bit = Some(v.trailing_zeros());
            } else {
                score.insert(format!("{holder} {obj}"), v);
            }
        }
        if let [
            "assert",
            "score",
            "#dm_keeper_greet",
            "dw.sys",
            "matches",
            b,
        ] = w[..]
        {
            if bit != Some(0) {
                continue;
            }
            let get = |k: &str| *score.get(k).unwrap_or(&0);
            let labels = get("#party dw.s_labels_read");
            let shown = get("#party dw.qa_greet") == 1
                && get("#party dw.o_talk") == 0
                && labels <= 5
                && labels <= 9;
            assert_eq!(
                b == "1",
                shown,
                "assert #{judged} expects bit {b} at labels-read={labels}: the template \
                 contradicts the option's condition\n{pt}"
            );
            judged += 1;
        }
    }
    // Displayed once, then one break per term: quest active, objective pending,
    // and the two comparisons on the one datum.
    assert_eq!(judged, 5, "bit-0 asserts judged:\n{pt}");
}

fn fn_body<'a>(out: &'a BuildOutput, name: &str) -> &'a str {
    let path = format!("datapack/data/v04-showcase/function/{name}.mcfunction");
    std::str::from_utf8(
        out.get(&path)
            .unwrap_or_else(|| panic!("missing fn {name}")),
    )
    .unwrap()
}

/// The mannequin summon carries a **component-form** `description` and never a
/// stringified-JSON text component (the `'{"text"` form renders as raw JSON above
/// the head on 1.21.11 — owner-verified). Tripwire over every emitted function.
#[test]
fn mannequin_description_is_component_form_no_stringified_json() {
    let out = build_showcase();
    let setup = fn_body(&out, "setup_finish");
    assert!(
        setup.contains("summon minecraft:mannequin")
            && setup.contains("description:{text:\"The Keeper\"}"),
        "mannequin summon with component-form description expected"
    );
    // The mannequin declares its pose explicitly; omitting it serializes as `DYING`
    // (a gametest save-teardown warning). An NPC stands.
    assert!(
        setup.contains("pose:\"standing\""),
        "mannequin summon must set pose:\"standing\", not default to DYING"
    );
    for (path, bytes) in &out {
        if path.ends_with(".mcfunction") {
            let body = std::str::from_utf8(bytes).unwrap();
            assert!(
                !body.contains("'{\"text"),
                "stringified-JSON text component leaked into {path}"
            );
        }
    }
}

/// A skinned campaign emits a resource pack + SKINS.md; the manifest records the
/// pack SHA-1 (spec-0009).
#[test]
fn resource_pack_and_sha1_emitted() {
    let out = build_showcase();
    assert!(out.contains_key("resourcepack.zip"), "resource pack zip");
    assert!(out.contains_key("SKINS.md"), "SKINS.md note");
    let manifest = std::str::from_utf8(&out["manifest.json"]).unwrap();
    assert!(
        manifest.contains("\"resource_pack_sha1\""),
        "manifest records resource_pack_sha1"
    );

    // The shipped pack must carry the 1.21.11 metadata shape. A bare
    // `pack_format` above the resource-pack threshold (64) is rejected by the
    // client with "missing mandatory fields min_format and max_format", and the
    // pack — every NPC skin in it — silently never loads. Client-side only: no
    // server ever parses a resource pack, so nothing in the validation ladder
    // (dedicated server + PackTest + bot) can observe it.
    let zip = String::from_utf8_lossy(&out["resourcepack.zip"]).to_string();
    assert!(
        zip.contains("\"min_format\"") && zip.contains("\"max_format\""),
        "pack.mcmeta must declare min_format/max_format"
    );
    assert!(
        !zip.contains("\"pack_format\""),
        "a bare `pack_format` must not be emitted alongside min/max"
    );
    assert!(
        zip.contains("75"),
        "the 1.21.11 resource-pack format is 75.0"
    );
}

/// The critical path carries the harness contract fields: version `0.4.0`,
/// `sneak: true` on the stealth leg, and `cutscene_seconds` on the completing
/// step.
#[test]
fn critical_path_has_sneak_and_cutscene_seconds() {
    let out = build_showcase();
    let cp = std::str::from_utf8(&out["critical-path.json"]).unwrap();
    assert!(
        cp.contains(&format!(
            "\"version\": \"{}\"",
            delvewright_dsl::DSL_VERSION
        )),
        "the critical path carries the one dsl_version"
    );
    // Format 23 (spec-0150 §5): the stealth leg is walked with a `sneak`
    // held in front of its `go`.
    let doc: serde_json::Value = serde_json::from_str(cp).unwrap();
    assert!(
        doc["steps"]
            .as_array()
            .unwrap()
            .iter()
            .any(crate::common::crouched),
        "sneak hint on stealth leg"
    );
    // A 2 s shot's `cs_end` runs at tick 41 (40 ticks + the closing tick), so
    // the hold the harness is handed covers 3 whole seconds (`compiler::hold`).
    assert!(
        cp.contains("\"cutscene_seconds\": 3"),
        "cutscene_seconds on step"
    );
}

/// Every v0.4 verb reaches emission: named give-item, narrate, prop, set-block,
/// wave attributes/effects, despawn, move, cutscene, and triggers.
#[test]
fn every_v04_verb_emitted() {
    let out = build_showcase();
    let talk = fn_body(&out, "complete_o_talk");
    // spec-0018: a quest beat arms the whole party (no `carrier: "one"` here).
    assert!(
        talk.lines().any(|l| l == "function v04-showcase:grant_0")
            && fn_body(&out, "grant_0").starts_with("give @a minecraft:paper[custom_name="),
        "named give-item, issued as a grant"
    );
    assert!(
        talk.contains("title @a subtitle {\"text\":\"The guard rises around you.\"}"),
        "narrate subtitle"
    );

    // prop lever + set-block torch land in the objective activation / completion.
    let all: String = out
        .iter()
        .filter(|(p, _)| p.ends_with(".mcfunction"))
        .map(|(_, b)| String::from_utf8_lossy(b).into_owned())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        all.contains("setblock") && all.contains("minecraft:lever"),
        "interact prop"
    );
    assert!(all.contains("minecraft:torch"), "set-block torch");
    assert!(all.contains("kill @e[tag=dw_npc_keeper]"), "despawn-npc");

    let spawn = fn_body(&out, "spawn_guards");
    assert!(
        spawn.contains("attributes:[{id:\"minecraft:max_health\",base:12.0}"),
        "wave attributes"
    );
    assert!(
        spawn.contains("effect give @e[tag=dw_tmp] minecraft:slowness infinite 1 true"),
        "wave effect"
    );

    // generated driver functions (move / cutscene / triggers).
    for name in [
        "mv_keeper_objective",
        "cs_objective_2_2",
        "cs_tick_objective_2_2",
        "cs_end_objective_2_2",
        "trig_gate_ward",
        "trig_shrine_hum",
    ] {
        assert!(
            out.contains_key(&format!(
                "datapack/data/v04-showcase/function/{name}.mcfunction"
            )),
            "missing generated fn {name}"
        );
    }
    // cutscene never emits the server-noop same-entity re-spectate: it alternates
    // between two distinct cameras.
    let cst = fn_body(&out, "cs_tick_objective_2_2");
    assert!(
        cst.contains("dw_cama_") && cst.contains("dw_camb_"),
        "two-camera bounce"
    );
}

/// Display gating combines two axes into one per-node availability mask
/// (`dw.dmask`), bit `i` = the node's i-th gated option is displayable.
/// `dlg/greet` has three options: an ungated one ("Who are you?"), a completing
/// option ("I'll clear the keep." → obj/talk, bit 0, objective-state axis), and a
/// flag-gated one ("What lies past the door?" → flag/summoned, bit 1, flag axis).
/// So variant `__m<mask>` shows the ungated option always, the completing option
/// iff bit 0, the flag option iff bit 1.
#[test]
fn dialogue_display_gating_variants() {
    let out = build_showcase();
    let variant = |mask: u32| -> String {
        std::str::from_utf8(
            &out[&format!("datapack/data/v04-showcase/dialog/keeper_greet__m{mask}.json")],
        )
        .unwrap()
        .to_string()
    };
    let ungated = "Who are you?";
    let completing = "I'll clear the keep.";
    let flag_gated = "What lies past the door?";

    // The ungated option is present in every variant.
    for mask in 0..4 {
        assert!(
            variant(mask).contains(ungated),
            "ungated option always shown"
        );
    }
    // m0: nothing displayable → only the ungated option.
    assert!(!variant(0).contains(completing) && !variant(0).contains(flag_gated));
    // m1 (bit 0): completing option visible, flag option still hidden.
    assert!(variant(1).contains(completing) && !variant(1).contains(flag_gated));
    // m2 (bit 1): flag option visible, completing option hidden.
    assert!(variant(2).contains(flag_gated) && !variant(2).contains(completing));
    // m3: both.
    assert!(variant(3).contains(completing) && variant(3).contains(flag_gated));

    // The mask function mirrors the click-handler guard: bit 0 (the completing
    // option) is set iff obj/talk's quest is active AND the objective is not yet
    // complete; bit 1 iff the flag is set.
    let dmask = fn_body(&out, "dmask_keeper_greet");
    // spec-0018: the CONDITIONS read party state (quest/objective/flag), while
    // the mask itself stays a per-player scratch score — the dialog screen is one
    // player's UI even when what it reflects belongs to the party.
    assert!(
        dmask.contains(
            "execute if score #party dw.qa_greet matches 1 unless score #party dw.o_talk \
             matches 1 run scoreboard players add @s dw.dmask 1"
        ),
        "completing option's availability bit mirrors the click guard: {dmask}"
    );
    assert!(
        dmask.contains(
            "execute if score #party dw.f_summoned matches 1 run scoreboard players add @s dw.dmask 2"
        ),
        "flag option's availability bit is the flag score: {dmask}"
    );
    // The chooser computes the mask, then shows the matching variant.
    let show = fn_body(&out, "show_keeper_greet");
    assert!(show.contains("function v04-showcase:dmask_keeper_greet"));
    assert!(show.contains("dialog show @s v04-showcase:keeper_greet__m3"));
}

/// The generated PackTest drives EVERY gated option of the node through its own
/// full display condition — satisfied, then each term of it broken on its own —
/// and asserts the option-under-test's *isolated* bit, never the whole mask:
/// sibling gated options in the same node can share a quest-active score, so a
/// whole-mask compare would read a sibling's bit as this option's and mis-assert.
///
/// One template per gated node, per NPC: `dmask_<npc>_<node>` is per-node code,
/// so a mask proved over one node says nothing about the next. The claim over
/// the family is `DW0811`'s.
#[test]
fn dialogue_visibility_packtest_covers_both_axes() {
    let out = build_showcase();
    let pt = std::str::from_utf8(
        &out["packtest-datapack/data/v04-showcase/test/dlg_mask_keeper_greet.mcfunction"],
    )
    .unwrap();
    // The test pins its own dummy (batch model) and reads the MASK off it; the
    // state it drives is party state (spec-0018), so those writes go to `#party`.
    const SEL: &str = "@a[tag=dw_t_dvis_keeper_greet,limit=1]";
    assert!(pt.contains("tag @p add dw_t_dvis_keeper_greet"));
    assert!(pt.contains(&format!(
        "execute as {SEL} run scoreboard players operation #dm_keeper_greet dw.sys = @s dw.dmask"
    )));
    // Objective axis, both directions: quest active + objective incomplete is the
    // satisfied state, and each of its two terms is broken on its own.
    assert!(pt.contains("scoreboard players set #party dw.qa_greet 1"));
    assert!(pt.contains("scoreboard players set #party dw.qa_greet 0"));
    assert!(pt.contains("scoreboard players set #party dw.o_talk 0"));
    assert!(pt.contains("scoreboard players set #party dw.o_talk 1"));
    // Flag axis, both directions — driven for the flag option itself, not merely
    // as a positive phase appended to the objective option's walk.
    assert!(pt.contains("scoreboard players set #party dw.f_summoned 1"));
    assert!(pt.contains("scoreboard players set #party dw.f_summoned 0"));
    // Every phase runs the emitted mask function (no re-implementation).
    assert!(pt.contains(&format!(
        "execute as {SEL} run function v04-showcase:dmask_keeper_greet"
    )));
    // Bit isolation `(dmask >> bit) & 1`: bit 0 via `%= 2` then `/= 1`; bit 1
    // (the flag option) via `%= 4` then `/= 2`. Both axes assert 0/1, never 2.
    assert!(pt.contains("scoreboard players set #dmhi_keeper_greet dw.sys 2"));
    assert!(pt.contains("scoreboard players set #dmlo_keeper_greet dw.sys 1"));
    assert!(pt.contains("scoreboard players set #dmhi_keeper_greet dw.sys 4"));
    assert!(pt.contains("scoreboard players set #dmlo_keeper_greet dw.sys 2"));
    assert!(pt.contains(
        "scoreboard players operation #dm_keeper_greet dw.sys %= #dmhi_keeper_greet dw.sys"
    ));
    assert!(pt.contains(
        "scoreboard players operation #dm_keeper_greet dw.sys /= #dmlo_keeper_greet dw.sys"
    ));
    // Isolated asserts are always 0 (hidden) or 1 (shown) — the whole-mask value
    // (e.g. 2 for a lit high bit) must never appear.
    assert!(
        !pt.contains("assert score #dm_keeper_greet dw.sys matches 2"),
        "isolated-bit asserts must be 0/1, never a raw mask value: {pt}"
    );
    // Two options, each asserted SHOWN once under its own satisfied condition…
    assert_eq!(
        pt.matches("assert score #dm_keeper_greet dw.sys matches 1")
            .count(),
        2,
        "each gated option is asserted shown while its own condition holds"
    );
    // …and asserted HIDDEN once per term of that condition: the completing
    // option has two (quest inactive, objective already done), the flag option
    // has one.
    assert_eq!(
        pt.matches("assert score #dm_keeper_greet dw.sys matches 0")
            .count(),
        3,
        "every term of every option's condition is broken on its own"
    );
    // The mask read must be single-entity: `scoreboard players get`/`operation`
    // reject a multi-entity selector, so a bare `@a` read is a load-time command
    // error (caught live by PackTest). Read via `as @a … = @s`.
    assert!(
        !pt.contains("get @a dw.dmask"),
        "the dmask read must not use a multi-entity `@a` selector: {pt}"
    );
}

/// Kill-less `spawn-wave` (spec-0008 §4 live threat): `wave/ambush` is spawned by a
/// `spawn-wave` on the `obj/door` interact step and is NEVER referenced by a `kill`
/// objective. It must still emit a `spawn_ambush` function that summons its mobs
/// (regression: `wave_spawn_pos` used to resolve a position only via a `kill`
/// objective, so the function was un-emitted and the effect's call dangled), and a
/// PackTest must assert the mobs exist.
#[test]
fn killless_spawn_wave_emits_function_and_packtest() {
    let out = build_showcase();

    // The spawn function exists and summons the wave's mobs at a resolved position.
    let spawn = fn_body(&out, "spawn_ambush");
    assert!(
        spawn.matches("summon minecraft:sheep").count() == 2,
        "kill-less wave spawns its two mobs: {spawn}"
    );

    // The `spawn-wave` effect's call is not dangling — the driver it lives in
    // references the emitted function.
    let door = fn_body(&out, "complete_o_door");
    assert!(
        door.contains("function v04-showcase:spawn_ambush"),
        "obj/door completion calls the emitted spawn function"
    );

    // A regression PackTest asserts the mobs exist after the wave fires.
    let pt = std::str::from_utf8(
        &out["packtest-datapack/data/v04-showcase/test/v04_killless_wave.mcfunction"],
    )
    .unwrap();
    assert!(
        pt.contains("function v04-showcase:spawn_ambush")
            && pt.contains("if entity @e[tag=dw_wave_ambush]")
            && pt.contains("assert score #kw_klwv dw.sys matches 2"),
        "kill-less wave PackTest spawns then asserts the mob count: {pt}"
    );
}

/// Objective-marker lifecycle. An interact's box stands where the block would act
/// or report nothing (spec-0117 §3a); a reach summons nothing. The prop BLOCK (the
/// lever) stands for the whole delve and is NOT removed.
#[test]
fn completed_objectives_despawn_their_summoned_markers() {
    let out = build_showcase();

    // interact obj/door: its lever needs the key in hand, so its box stands in
    // every state (spec-0117 §3a: the lever's own flip would skip the hand
    // check) — summoned at world init, never killed by the objective. The lever
    // itself stands for the whole delve.
    let setup = fn_body(&out, "setup_finish");
    assert!(
        setup.contains("\"dw_i_door\""),
        "the box stands from world init: {setup}"
    );
    let door = fn_body(&out, "complete_o_door");
    assert!(
        !door.contains("kill @e[tag=dw_i_door]"),
        "completion keeps the box for the door's `done` answer: {door}"
    );
    assert!(
        !door.contains("setblock") || !door.contains("minecraft:air"),
        "interact completion does not remove the prop block: {door}"
    );
    // reach obj/shrine summons nothing (spec-0104 §7.6), so its completion
    // kills nothing.
    let shrine = fn_body(&out, "complete_o_shrine");
    assert!(
        !shrine.contains("kill @e[tag=dw_r_shrine]"),
        "a reach summons no marker to despawn: {shrine}"
    );

    // talk-to obj/talk summons no per-objective entity → no cleanup kill.
    let talk = fn_body(&out, "complete_o_talk");
    assert!(
        !talk.contains("kill @e[tag=dw_i_") && !talk.contains("kill @e[tag=dw_r_"),
        "talk-to completion emits no marker cleanup: {talk}"
    );
}

/// Every wave mob is summoned onto a distinct, compiler-validated
/// standable cell inside its own wave's area — never inside a block, and never on
/// the blind `+x` line the old emitter used (which could string a flock across a
/// socket seam toward void). Rebuilds the assembled occupancy world the emitter
/// placed mobs over and checks every wave summon coordinate for both the kill-less
/// ambush and the killed-guards wave.
#[test]
fn wave_mobs_land_on_distinct_standable_in_room_cells() {
    let dir = fixture_dir();
    let loaded = load_campaign_dir(&dir).unwrap();
    let campaign = parse_campaign(&loaded.raw).unwrap();
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let plan = Plan::build(&campaign, &prefabs).unwrap();
    let mut structures: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for area in &plan.areas {
        for piece in &area.pieces {
            for t in &piece.templates {
                let bytes = std::fs::read(common::prefabs_dir().join(&t.structure_file)).unwrap();
                structures.insert(t.structure_file.clone(), bytes);
            }
        }
    }
    // The exact occupancy world the emitter seated mobs over: assembled geometry
    // with the relight fixtures standing in it (spec-0010), matching emit::build.
    let assembled = delvec::compiler::assembled::assemble(&plan, &structures);
    let geometry = delvec::compiler::light::geometry_world(&assembled);
    let relight = delvec::compiler::light::relight_with(&plan, &assembled, &geometry, None);
    let world = delvec::compiler::light::lit_world(
        &assembled,
        &relight,
        geometry,
        delvec::compiler::nav::Premises::of_plan(&plan, assembled.gate_seals.clone()),
    );

    let out = build_showcase();
    // Both showcase waves resolve to area/keep (wave_area_resolves_from_spawn_site).
    let area = plan
        .areas
        .iter()
        .find(|a| a.area_id == "area/keep")
        .expect("area/keep placed");
    let (lo, hi) = area.bounds();
    for fn_name in ["spawn_guards", "spawn_ambush"] {
        let cells = summon_cells(fn_body(&out, fn_name));
        assert!(
            cells.len() >= 2,
            "{fn_name}: expected the wave's mob summons"
        );
        let uniq: std::collections::BTreeSet<_> = cells.iter().copied().collect();
        assert_eq!(uniq.len(), cells.len(), "{fn_name}: two mobs share a cell");
        for c in &cells {
            assert!(
                world.rest_kind(*c) == Some(delvec::compiler::nav::RestKind::Standing),
                "{fn_name}: mob at {c:?} is not on standable footing"
            );
            assert!(
                (0..3).all(|i| lo[i] <= c[i] && c[i] <= hi[i]),
                "{fn_name}: mob at {c:?} spilled beyond area bounds {lo:?}..={hi:?}"
            );
        }
    }
}

/// The `[x, y, z]` **cell** of every `summon` line in a spawn-function body.
///
/// Entities are summoned at the horizontal centre of their cell (`x+0.5`/`z+0.5`,
/// `nav::cell_center`) — a body positioned on the bare integer coordinate would
/// straddle four columns — so the emitted position floors back to the cell.
fn summon_cells(body: &str) -> Vec<[i32; 3]> {
    let cell = |t: &str| t.parse::<f64>().ok().map(|v| v.floor() as i32);
    body.lines()
        .filter_map(|l| {
            let t: Vec<&str> = l.split_whitespace().collect();
            if t.first() == Some(&"summon") && t.len() >= 5 {
                Some([cell(t[2])?, cell(t[3])?, cell(t[4])?])
            } else {
                None
            }
        })
        .collect()
}

/// `wave_area` resolves a wave's spawn area from its `spawn-wave` site regardless
/// of objective type: `wave/ambush` (kill-less, spawned on the interact step) and
/// `wave/guards` (spawned then killed) both resolve to `area/keep`; an unspawned
/// wave id resolves to `None` (which the DW0309 build guard would reject).
#[test]
fn wave_area_resolves_from_spawn_site_not_kill() {
    let loaded = load_campaign_dir(&fixture_dir()).unwrap();
    let campaign = parse_campaign(&loaded.raw).expect("v04-showcase parses");
    use delvec::compiler::plan::wave_area;
    assert_eq!(wave_area(&campaign, "wave/ambush"), Some("area/keep"));
    assert_eq!(wave_area(&campaign, "wave/guards"), Some("area/keep"));
    assert_eq!(wave_area(&campaign, "wave/nope"), None);
}

/// The interact window template, and the block it reads after completion: a
/// completion that takes its own block away (a wedge the party pulls out)
/// leaves nothing to assert there, and one that does not keeps the claim.
#[test]
fn the_interact_window_template_reads_what_the_completion_leaves() {
    let template = |takes: bool| -> String {
        let dir =
            std::env::temp_dir().join(format!("dw-v04-window-{takes}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        common::copy_dir_all(&fixture_dir(), &dir);
        common::patch_file(&dir.join("quests.json"), |q| {
            for quest in q["content"]["quests"].as_array_mut().unwrap() {
                let Some(door) = quest["objectives"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|o| o["id"] == "obj/door")
                else {
                    continue;
                };
                // A press that takes no item stands its click box aside while
                // it is open, and that is the template's subject.
                door.as_object_mut().unwrap().remove("requires_item");
                door["answers"]
                    .as_object_mut()
                    .unwrap()
                    .remove("missing_item");
                let anchor = door["anchor"].clone();
                if takes {
                    quest["on_objective_complete"]["obj/door"]
                        .as_array_mut()
                        .expect("obj/door has a bundle")
                        .push(serde_json::json!({
                            "type": "set-block", "anchor": anchor, "block": "minecraft:air"
                        }));
                }
            }
        });
        let out = build_dir(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        let path = out
            .keys()
            .find(|k| k.ends_with("/test/v04_interact_window.mcfunction"))
            .expect("the template is emitted")
            .clone();
        String::from_utf8(out[&path].clone()).unwrap()
    };
    // The block is read before the activation, and once more after completion.
    let reads = |t: &str| t.lines().filter(|l| l.starts_with("assert block ")).count();
    let (stays, taken) = (template(false), template(true));
    assert_eq!(reads(&stays), 2, "{stays}");
    assert_eq!(reads(&taken), 1, "{taken}");
}

/// The pressables' template reads the world `setup_finish` lays, and lays it
/// itself first: the suite's world holds what an earlier template's drive
/// scheduled and the server wrote after that template ended.
#[test]
fn the_pressables_template_lays_the_load_before_it_reads_it() {
    let out = build_showcase();
    let (_, t) = out
        .iter()
        .find(|(k, _)| k.ends_with("/test/v04_prop.mcfunction"))
        .expect("the template is emitted");
    let t = std::str::from_utf8(t).unwrap();
    let lines: Vec<&str> = t.lines().collect();
    let lay = lines.iter().position(|l| l.ends_with(":setup_finish"));
    let read = lines.iter().position(|l| l.starts_with("assert block "));
    assert!(lay.is_some() && lay < read, "{t}");
}
