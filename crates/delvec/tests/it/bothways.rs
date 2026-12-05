//! **The outcome is the kind's, both ways** (spec-0151 §7, §8, criterion 10)
//! for the loosened codes whose own test module holds no campaign a build
//! can carry: each fixture here is a committed campaign with one declared
//! edit that raises the code, built through `delvec build` by
//! [`common::outcome::outcome_by_kind`] — refused naming the code with its
//! intent declared; with none declared, exit 0 and the code's row in
//! `validation/craft-report.json`; and the two player trees equal.

use crate::common;

use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// The scratch root of one proof.
fn scratch(tag: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bothways-{tag}"))
}

/// The campaign at `base`, copied, with `edit` applied to its directory and
/// its plan re-declared from what it expands to; then criterion 10 for `code`
/// under `intent`. Returns the player files compared.
fn proven(base: &Path, tag: &str, intent: &str, code: &str, edit: impl FnOnce(&Path)) -> usize {
    let root = scratch(tag);
    let _ = std::fs::remove_dir_all(&root);
    let dir = root.join("campaign");
    common::copy_campaign(base, &dir);
    edit(&dir);
    common::redeclare_plan(&dir);
    let n = common::outcome::outcome_by_kind(
        &dir,
        &common::prefabs_dir(),
        intent,
        code,
        &root.join("builds"),
    );
    println!("{code} outcome ({intent}): {n} player file(s) compared");
    n
}

/// Edit one stage document of the campaign at `dir` as JSON.
fn edit(dir: &Path, doc: &str, f: impl FnOnce(&mut Value)) {
    common::patch_file(&dir.join(doc), f);
}

fn hello() -> PathBuf {
    common::hello_world_dir()
}

fn fixture(name: &str) -> PathBuf {
    common::compiler_fixtures_dir().join(name)
}

/// hello-world's one quest.
fn quest(q: &mut Value) -> &mut Value {
    &mut q["content"]["quests"][0]
}

// --- validation-stage codes ---------------------------------------------------

/// `DW0132` (`quests-converge`): a mandatory quest the finale does not lead
/// from. hello-world gains a second mandatory quest, opened at the start,
/// that nothing after it depends on.
#[test]
fn dw0132_a_quest_off_the_finale_both_ways() {
    proven(&hello(), "dw0132", "quests-converge", "DW0132", |d| {
        edit(d, "quest-plan.json", |p| {
            let first = p["content"]["quests"][0].clone();
            let mut stray = first.clone();
            stray["id"] = json!("quest/stray");
            stray["goal"] = json!("Look about the hall.");
            stray["depends_on"] = json!([]);
            p["content"]["quests"].as_array_mut().unwrap().push(stray);
        });
        edit(d, "quests.json", |q| {
            let mut stray = q["content"]["quests"][0].clone();
            stray["id"] = json!("quest/stray");
            stray["happening"]["text"] = json!("the party takes on quest/stray");
            stray["objectives"] = json!([{
                "type": "reach-anchor", "id": "obj/look", "anchor": "anchor/keeper-stand",
                "radius": 2, "title": "Look about the hall", "hint": "By the keeper.",
                "happening": { "text": "the party looks about", "verb": "learns" }
            }]);
            stray["on_complete"] = json!([]);
            stray
                .as_object_mut()
                .unwrap()
                .remove("on_objective_complete");
            q["content"]["quests"].as_array_mut().unwrap().push(stray);
        });
    });
}

/// `DW0957` (`tasks-findable`): an `interact` whose prop is a pressure plate,
/// a block a player steps on and is never asked to press.
#[test]
fn dw0957_a_stepped_prop_both_ways() {
    proven(&hello(), "dw0957", "tasks-findable", "DW0957", |d| {
        edit(d, "quests.json", |q| {
            quest(q)["objectives"][1] = json!({
                "type": "interact", "id": "obj/exit", "anchor": "anchor/exit",
                "after": ["obj/talk"], "title": "Press the plate", "hint": "By the door.",
                "prop": { "block": "minecraft:stone_pressure_plate" },
                "answers": { "not_yet": "Not yet.", "done": "Done." },
                "happening": { "text": "the party presses the plate", "verb": "learns" }
            });
        });
    });
}

/// `DW1051` (`presses-answer`): an `interact` with no `answers` — a press
/// that says nothing back.
#[test]
fn dw1051_a_silent_press_both_ways() {
    proven(&hello(), "dw1051", "presses-answer", "DW1051", |d| {
        edit(d, "quests.json", |q| {
            quest(q)["objectives"][1] = json!({
                "type": "interact", "id": "obj/exit", "anchor": "anchor/exit",
                "after": ["obj/talk"], "title": "Ring the bell", "hint": "By the door.",
                "prop": { "block": "minecraft:bell[attachment=floor,facing=south]" },
                "happening": { "text": "the party rings the bell", "verb": "learns" }
            });
        });
    });
}

/// `DW1085` (`rules-explained`): a clock on an objective whose announcement
/// is hidden — a limit the player is never told about.
#[test]
fn dw1085_a_limit_unannounced_both_ways() {
    proven(&hello(), "dw1085", "rules-explained", "DW1085", |d| {
        edit(d, "quests.json", |q| {
            let o = &mut quest(q)["objectives"][1];
            o["announcement"] = json!("hidden");
            o["limit"] = json!({ "ticks": 6000 });
        });
    });
}

/// `DW1049` (`no-compass-words`): a hint that gives a compass point.
#[test]
fn dw1049_a_compass_word_both_ways() {
    proven(&hello(), "dw1049", "no-compass-words", "DW1049", |d| {
        edit(d, "quests.json", |q| {
            quest(q)["objectives"][1]["hint"] = json!("Go west, past the keeper.");
        });
    });
}

/// A boss wave with a declared drop and the collect that takes it, on
/// hello-world (the shape of `dsl`'s `v09_drops` fixture).
fn drops(q: &mut Value, tier: Option<&str>, collect_after: &str) {
    let mut wave = json!({
        "id": "wave/gate-boss", "anchor": "anchor/keeper-stand",
        "health_bar": { "title": "The Gate Warden", "range": 12 },
        "mobs": [ { "entity": "minecraft:zombie", "count": 1,
            "equipment": { "main_hand": "minecraft:iron_sword" },
            "drops": [ { "item": "minecraft:bread", "name": "Gate Key" } ] } ]
    });
    if let Some(t) = tier {
        wave["tier"] = json!(t);
    }
    q["content"]["waves"] = json!([wave]);
    let qu = quest(q);
    qu["objectives"] = json!([
        qu["objectives"][0].clone(),
        { "type": "kill", "id": "obj/boss", "wave": "wave/gate-boss", "after": ["obj/talk"],
          "title": "Fell the warden", "hint": "He wakes by the keeper.",
          "happening": { "text": "the warden falls", "verb": "learns" } },
        { "type": "collect", "id": "obj/key", "item": "minecraft:bread", "count": 1,
          "anchor": "anchor/keeper-stand", "dropped_by": "wave/gate-boss",
          "item_name": "Gate Key", "after": [collect_after],
          "title": "Take the key", "hint": "The warden carried it.",
          "happening": { "text": "the party takes the key", "verb": "gains" } },
        { "type": "reach-anchor", "id": "obj/exit", "anchor": "anchor/exit", "radius": 2,
          "after": ["obj/key"], "title": "Go through the door", "hint": "It stands open.",
          "happening": { "text": "the party completes obj/exit", "verb": "arrives" } }
    ]);
    qu["on_objective_complete"] = json!({
        "obj/talk": [ { "type": "spawn-wave", "wave": "wave/gate-boss",
            "happening": { "text": "the warden wakes", "verb": "learns" } } ],
        "obj/key": [ { "type": "open-gate", "anchor": "anchor/door",
            "happening": { "text": "the gate at anchor/door opens", "verb": "opens" } } ]
    });
}

/// `DW0491` (`no-grind`): drops on a wave no tier names.
#[test]
fn dw0491_drops_on_an_untiered_wave_both_ways() {
    proven(&hello(), "dw0491", "no-grind", "DW0491", |d| {
        edit(d, "quests.json", |q| drops(q, None, "obj/boss"));
    });
}

/// `DW0493` (`prizes-after-fights`): the collect of a dropped prize is not
/// ordered after the fight that drops it.
#[test]
fn dw0493_a_prize_asked_before_its_fight_both_ways() {
    proven(&hello(), "dw0493", "prizes-after-fights", "DW0493", |d| {
        edit(d, "quests.json", |q| drops(q, Some("boss"), "obj/talk"));
    });
}

/// `DW0499` (`bosses-stay-dead`): the bonfire fixture's re-seating wave
/// billed `boss`.
#[test]
fn dw0499_a_boss_that_respawns_on_rest_both_ways() {
    proven(
        &fixture("souls-bonfire"),
        "dw0499",
        "bosses-stay-dead",
        "DW0499",
        |d| {
            edit(d, "quests.json", |q| {
                q["content"]["waves"][0]["tier"] = json!("boss");
            });
        },
    );
}

/// `DW0476` (`flask-with-bonfire`): the bonfire fixture with every class's
/// flask taken out of its kit.
#[test]
fn dw0476_a_bonfire_with_no_flask_both_ways() {
    proven(
        &fixture("souls-bonfire"),
        "dw0476",
        "flask-with-bonfire",
        "DW0476",
        |d| {
            edit(d, "classes.json", |c| {
                for class in c["content"]["classes"].as_array_mut().unwrap() {
                    class["kit"]
                        .as_array_mut()
                        .unwrap()
                        .retain(|k| k["flask"] != json!(true));
                }
            });
        },
    );
}

/// `DW0378` (`timing-not-luck`): the timed-gate fixture's door opened for ten
/// ticks of a two-hundred-tick cycle — a crossing no timing can make.
#[test]
fn dw0378_a_timed_gate_by_luck_both_ways() {
    proven(
        &fixture("souls-timed-gate"),
        "dw0378",
        "timing-not-luck",
        "DW0378",
        |d| {
            edit(d, "quests.json", |q| {
                let g = &mut q["content"]["timed_gates"][0];
                g["open_ticks"] = json!(10);
                g["closed_ticks"] = json!(190);
            });
        },
    );
}

/// `DW1045` (`tasks-findable`): the talk's title names an act the talk does
/// not perform.
#[test]
fn dw1045_a_title_that_names_another_act_both_ways() {
    proven(&hello(), "dw1045", "tasks-findable", "DW1045", |d| {
        edit(d, "quests.json", |q| {
            quest(q)["objectives"][0]["title"] = json!("Climb up to the Keeper");
        });
    });
}

// --- the cast ledger, the story, the promises ---------------------------------

/// `DW0460` (`cast-accounted`): a second NPC stands in the keep, and the
/// quest's cast says nothing of him.
#[test]
fn dw0460_an_npc_the_cast_omits_both_ways() {
    proven(&hello(), "dw0460", "cast-accounted", "DW0460", |d| {
        edit(d, "npcs.json", |n| {
            let mut scout = n["content"]["npcs"][0].clone();
            scout["id"] = json!("npc/scout");
            scout["name"] = json!("The Scout");
            scout["role"] = json!("flavor");
            scout["anchor"] = json!("anchor/exit");
            n["content"]["npcs"].as_array_mut().unwrap().push(scout);
        });
        edit(d, "dialogue.json", |g| {
            g["content"]["dialogues"]
                .as_array_mut()
                .unwrap()
                .push(json!({
                    "npc": "npc/scout", "root": "dlg/scout",
                    "nodes": [ { "id": "dlg/scout", "text": "Quiet, now.", "options": [] } ]
                }));
        });
    });
}

/// `DW0463` (`cast-accounted`): the keeper's cast entry says where he stands
/// and not what he is doing.
#[test]
fn dw0463_a_cast_entry_without_its_business_both_ways() {
    proven(&hello(), "dw0463", "cast-accounted", "DW0463", |d| {
        edit(d, "quests.json", |q| {
            quest(q)["cast"]["npc/keeper"]
                .as_object_mut()
                .unwrap()
                .remove("doing");
        });
    });
}

/// `DW0481` (`happenings-written`): the quest says nothing of what happens
/// in it.
#[test]
fn dw0481_a_quest_without_its_happening_both_ways() {
    proven(&hello(), "dw0481", "happenings-written", "DW0481", |d| {
        edit(d, "quests.json", |q| {
            quest(q).as_object_mut().unwrap().remove("happening");
        });
    });
}

/// A quest of a quests document, by id.
fn quest_id<'a>(q: &'a mut Value, id: &str) -> &'a mut Value {
    q["content"]["quests"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|x| x["id"] == id)
        .unwrap_or_else(|| panic!("no quest {id}"))
}

/// `DW0480` (`branches-declared`): the two-ending fixture with its branch
/// point taken out — the story still forks on its flags.
#[test]
fn dw0480_an_undeclared_fork_both_ways() {
    proven(
        &fixture("branch-two-endings"),
        "dw0480",
        "branches-declared",
        "DW0480",
        |d| {
            edit(d, "quest-plan.json", |p| {
                p["content"]
                    .as_object_mut()
                    .unwrap()
                    .remove("branch_points");
            });
        },
    );
}

/// `DW0485` (`story-consistent`): the keeper dies at the fork and keeps the
/// watch on the branch that holds.
#[test]
fn dw0485_a_character_acting_after_death_both_ways() {
    proven(
        &fixture("branch-two-endings"),
        "dw0485",
        "story-consistent",
        "DW0485",
        |d| {
            edit(d, "quests.json", |q| {
                quest_id(q, "quest/decide")["objectives"][0]["happening"] = json!({
                    "verb": "dies",
                    "text": "The Keeper is dragged into the moor before the party can speak.",
                    "subject": "npc/keeper"
                });
            });
        },
    );
}

/// `DW0860` (`rules-explained`): a stealth clock starts when the keeper is
/// spoken to, and no line before it says so.
#[test]
fn dw0860_a_clock_nothing_explained_both_ways() {
    proven(&hello(), "dw0860", "rules-explained", "DW0860", |d| {
        edit(d, "quests.json", |q| {
            quest(q)["on_objective_complete"]["obj/talk"]
                .as_array_mut()
                .unwrap()
                .push(json!({
                    "type": "begin-stealth", "grace_ticks": 40,
                    "zones": [ { "anchor": "anchor/exit", "extent": [4, 3, 4] } ],
                    "on_caught": [ { "type": "narrate", "text": "Seen." } ],
                    "happening": { "text": "the watch begins", "verb": "learns" }
                }));
        });
    });
}

/// `DW0861` (`tasks-findable`): a `collect` that adopts a barrel a stage-7
/// batch stands at the exit, with neither a title nor an item name to tell
/// it apart.
#[test]
fn dw0861_an_adopted_container_unmarked_both_ways() {
    proven(&hello(), "dw0861", "tasks-findable", "DW0861", |d| {
        edit(d, "quests.json", |q| {
            quest(q)["objectives"][1] = json!({
                "type": "collect", "id": "obj/exit", "item": "minecraft:bread", "count": 1,
                "anchor": "anchor/exit", "holder": "anchor/exit", "after": ["obj/talk"],
                "happening": { "text": "the party takes the bread", "verb": "gains" }
            });
        });
        let edits = json!({
            "dsl_version": delvewright_dsl::DSL_VERSION,
            "campaign_id": "hello-world",
            "stage": "world-edits",
            "content": { "batches": [ {
                "id": "batch/barrel", "area": "area/keep",
                "note": "a barrel at the exit for the collect to adopt",
                "edits": [
                    { "verb": "select", "name": "region/barrel",
                      "shape": { "kind": "box", "min": [0, 0, 0], "max": [0, 0, 0],
                                 "frame": { "kind": "anchor-relative", "anchor": "anchor/exit" } } },
                    { "verb": "fill", "region": "region/barrel",
                      "recipe": { "blocks": [ { "block": "minecraft:barrel", "weight": 1.0 } ] } }
                ]
            } ] }
        });
        std::fs::write(
            d.join("world-edits.json"),
            serde_json::to_string_pretty(&edits).unwrap(),
        )
        .unwrap();
    });
}

/// Push `effect` onto the bonfire fixture's `obj/talk` bundle.
fn on_talk(d: &Path, effect: Value) {
    edit(d, "quests.json", |q| {
        quest(q)["on_objective_complete"]["obj/talk"]
            .as_array_mut()
            .unwrap()
            .push(effect);
    });
}

/// `DW1113` (`bodies-true`): a herald walked to the gate at 1.3 blocks a
/// tick, faster than twice a sprint.
#[test]
fn dw1113_a_body_walked_too_fast_both_ways() {
    proven(
        &fixture("souls-bonfire"),
        "dw1113",
        "bodies-true",
        "DW1113",
        |d| {
            edit(d, "quests.json", |q| {
                let anchor = q["content"]["waves"][0]["anchor"].clone();
                q["content"]["actors"] = json!([{
                    "id": "actor/herald", "entity": "minecraft:villager",
                    "anchor": anchor, "offset": [1, 0, 0]
                }]);
            });
            on_talk(
                d,
                json!({"type": "move-actor", "actor": "actor/herald",
                       "to": {"anchor": "anchor/gate"}, "speed": 1.3}),
            );
        },
    );
}

/// `DW1103` (`bodies-true`): the keeper's jump in a hall three blocks high
/// carries his head into the ceiling.
#[test]
fn dw1103_a_hop_through_the_ceiling_both_ways() {
    proven(
        &fixture("souls-bonfire"),
        "dw1103",
        "bodies-true",
        "DW1103",
        |d| {
            on_talk(d, json!({"type": "hop", "audience": {"npc": "npc/keeper"}}));
        },
    );
}

/// The rows of `code` in the reporting build's craft report of the proof
/// tagged `tag`.
fn report_rows(tag: &str, code: &str) -> usize {
    let path = scratch(tag).join("builds/out-reporting/validation/craft-report.json");
    let report: Value =
        serde_json::from_slice(&std::fs::read(&path).expect("the craft report")).unwrap();
    report["reports"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["code"] == code)
        .count()
}

/// Rewrite the bonfire fixture's keeper skin with `paint` applied to it.
fn repaint(d: &Path, paint: impl FnOnce(&mut image::RgbaImage)) {
    let path = d.join("skins/keeper.png");
    let mut img = image::open(&path).expect("the keeper's skin").to_rgba8();
    paint(&mut img);
    img.save(&path).expect("the skin is written");
}

/// `DW0978` (`skins-show`): one opaque pixel in the head's unwrap corner, on
/// no face the wide model samples.
#[test]
fn dw0978_paint_on_no_face_both_ways() {
    proven(
        &fixture("souls-bonfire"),
        "dw0978",
        "skins-show",
        "DW0978",
        |d| {
            repaint(d, |img| img.put_pixel(0, 0, image::Rgba([1, 2, 3, 255])));
        },
    );
    // One sheet, one finding: the sheet is judged once in a build, by the
    // document check, and the tree's sheet ledger raises nothing again.
    assert_eq!(report_rows("dw0978", "DW0978"), 1);
}

/// `DW0979` (`skins-show`): a sheet whose only paint is the top of the head,
/// a face no body standing level with the keeper sees.
#[test]
fn dw0979_paint_nobody_sees_both_ways() {
    proven(
        &fixture("souls-bonfire"),
        "dw0979",
        "skins-show",
        "DW0979",
        |d| {
            repaint(d, |img| {
                for p in img.pixels_mut() {
                    *p = image::Rgba([0, 0, 0, 0]);
                }
                for x in 8..16 {
                    for y in 0..8 {
                        img.put_pixel(x, y, image::Rgba([90, 60, 40, 255]));
                    }
                }
            });
        },
    );
    assert_eq!(report_rows("dw0979", "DW0979"), 1);
}

/// hello-world with `wave/crowd` — three zombies, every one tagged `The
/// Watch` — seated at the exit, spawned when the keeper is spoken to if
/// `spawned`.
fn crowd(d: &Path, spawned: bool) {
    edit(d, "quests.json", |q| {
        q["content"]["waves"] = json!([{
            "id": "wave/crowd", "anchor": "anchor/exit",
            "mobs": [ { "entity": "minecraft:zombie", "count": 3, "name": "The Watch" } ]
        }]);
        if spawned {
            quest(q)["on_objective_complete"]["obj/talk"]
                .as_array_mut()
                .unwrap()
                .push(json!({
                    "type": "spawn-wave", "wave": "wave/crowd",
                    "happening": { "text": "the watch arrives", "verb": "arrives" }
                }));
        }
    });
}

/// `DW0983` (`names-introduced`): one name tag on a crowd of three.
#[test]
fn dw0983_a_name_tag_on_a_crowd_both_ways() {
    proven(&hello(), "dw0983", "names-introduced", "DW0983", |d| {
        crowd(d, true)
    });
}

/// **A wave nothing seats is given no engagement template.** hello-world
/// with the crowd declared and spawned by nothing builds: the datapack holds
/// no `spawn_<wave>` for it, so the PackTest pack holds no `engage_<wave>`
/// calling one (which `DW0497` would refuse), and the binding line counts it.
#[test]
fn a_wave_nothing_seats_is_given_no_engagement_template() {
    let root = scratch("unseated");
    let _ = std::fs::remove_dir_all(&root);
    let dir = root.join("campaign");
    common::copy_campaign(&hello(), &dir);
    crowd(&dir, false);
    common::redeclare_plan(&dir);
    let out = root.join("out");
    let (status, log) = common::outcome::build(&dir, &common::prefabs_dir(), &out, false);
    assert_eq!(status, 0, "{log}");
    assert!(
        !log.contains("DW0497"),
        "a template calls a function nothing emits:\n{log}"
    );
    let tests = out.join("packtest-datapack/data");
    let names = walk_names(&tests);
    assert!(!names.is_empty(), "the PackTest pack holds no file");
    let engaged: Vec<&String> = names.iter().filter(|n| n.starts_with("engage_")).collect();
    assert!(engaged.is_empty(), "{engaged:?}");
    assert!(
        log.contains("0 hostile wave(s) of 1 declared")
            && log.contains("1 hostile wave(s) nothing seats, given no template"),
        "the engagement binding counts the unseated wave:\n{log}"
    );
}

/// The file names under `dir`, recursively.
fn walk_names(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd {
            let p = e.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else {
                out.push(p.file_name().unwrap().to_string_lossy().into_owned());
            }
        }
    }
    out
}

/// A stage-7 batch of `edits` (each `(name, min, max, block)` in the
/// keep's piece-local frame), written to the campaign at `d`.
fn batch(d: &Path, id: &str, note: &str, edits: &[(&str, [i32; 3], [i32; 3], &str)]) {
    let mut list = Vec::new();
    for (name, min, max, block) in edits {
        list.push(json!({ "verb": "select", "name": name,
            "shape": { "kind": "box", "min": min, "max": max,
                       "frame": { "kind": "piece-local", "piece": 0,
                                  "prefab": "prefab/hello-room" } } }));
        list.push(json!({ "verb": "fill", "region": name,
            "recipe": { "blocks": [ { "block": block, "weight": 1.0 } ] } }));
    }
    let doc = json!({
        "dsl_version": delvewright_dsl::DSL_VERSION,
        "campaign_id": "hello-world",
        "stage": "world-edits",
        "content": { "batches": [ { "id": id, "area": "area/keep", "note": note,
                                    "edits": list } ] }
    });
    std::fs::write(
        d.join("world-edits.json"),
        serde_json::to_string_pretty(&doc).unwrap(),
    )
    .unwrap();
}

/// `DW0376` (`fights-have-retreat`): the exit's chamber walled down to a
/// two-wide, two-high passage behind the door, and an ambush at the exit
/// whose two husks stand in that passage — the only way back to the spawn,
/// with no headroom to climb over them.
#[test]
fn dw0376_an_ambush_that_corks_the_passage_both_ways() {
    proven(&hello(), "dw0376", "fights-have-retreat", "DW0376", |d| {
        edit(d, "world.json", |w| {
            w["content"]["difficulty"] = json!("normal");
        });
        edit(d, "quests.json", |q| {
            q["content"]["actors"] = json!([
                { "id": "actor/lurker-west", "entity": "minecraft:husk",
                  "anchor": "anchor/far-knock", "offset": [-1, 0, 0] },
                { "id": "actor/lurker-east", "entity": "minecraft:husk",
                  "anchor": "anchor/far-knock" }
            ]);
            q["content"]["ambushes"] = json!([{
                "id": "ambush/door-turn", "at": "anchor/exit",
                "actors": ["actor/lurker-west", "actor/lurker-east"],
                "trigger": { "on": "approach", "range": 1 },
                "happening": { "text": "two husks close the passage", "verb": "arrives" }
            }]);
        });
        batch(
            d,
            "batch/the-passage",
            "the exit's chamber walled down to a low passage behind the door",
            &[
                ("region/west-wall", [1, 1, 7], [3, 3, 7], "minecraft:stone"),
                ("region/east-wall", [6, 1, 7], [9, 3, 7], "minecraft:stone"),
                ("region/lintel", [4, 3, 7], [5, 3, 7], "minecraft:stone"),
            ],
        );
    });
}

/// `DW0430` (`stairs-climb`): a row of stairs laid across the keep between
/// the spawn and the keeper, every tread facing back toward the spawn — the
/// climb the route makes meets each tread's flat face.
#[test]
fn dw0430_a_stair_facing_away_from_its_climb_both_ways() {
    proven(&hello(), "dw0430", "stairs-climb", "DW0430", |d| {
        let edits = json!({
            "dsl_version": delvewright_dsl::DSL_VERSION,
            "campaign_id": "hello-world",
            "stage": "world-edits",
            "content": { "batches": [ {
                "id": "batch/the-step", "area": "area/keep",
                "note": "a step across the keep, its treads laid facing the spawn",
                "edits": [
                    { "verb": "select", "name": "region/step",
                      "shape": { "kind": "box", "min": [1, 1, 3], "max": [9, 1, 3],
                                 "frame": { "kind": "piece-local", "piece": 0,
                                            "prefab": "prefab/hello-room" } } },
                    { "verb": "fill", "region": "region/step",
                      "recipe": { "blocks": [ { "block":
                          "minecraft:stone_stairs[facing=north,half=bottom,shape=straight]",
                          "weight": 1.0 } ] } }
                ]
            } ] }
        });
        std::fs::write(
            d.join("world-edits.json"),
            serde_json::to_string_pretty(&edits).unwrap(),
        )
        .unwrap();
    });
}
