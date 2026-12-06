//! `DW0359` — an NPC body may not eclipse an interaction affordance.
//!
//! The owner's island round-7 finding, in its exact shape: `npc/polyphemus` (a
//! `minecraft:warden` mannequin, 0.9 × 2.9 blocks) stands on `anchor/fire-pit`,
//! and so do the `obj/harden` and `obj/blind` interact affordances. The giant's
//! body ray-picks first, the interaction entities behind it are never reached,
//! and `obj/harden` — a required objective — is unreachable: a campaign
//! soft-lock that every other proof passed.
//!
//! `DW0350` only ever saw `use` **triggers** on an NPC's anchor, symbolically
//! (same anchor name). These fixtures pin the geometric statement: bodies and
//! affordances are boxes with real sizes, and the boxes may not overlap.

use crate::common;

use std::collections::BTreeMap;

use delvec::compiler::commands::CommandTree;
use delvec::compiler::eclipse::{DW_AFFORDANCE_CONTEST, DW_BODY_ECLIPSE};
use delvec::compiler::emit::{self, BuildFailure};
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::PrefabRegistry;
use delvewright_dsl::{DSL_VERSION, Diagnostic, RawCampaign, Severity, parse_campaign};

/// The hello-room prefab's anchors: `anchor/keeper-stand` at local `[5, 1, 4]`,
/// `spawn` at `[5, 1, 2]` (two cells north) and `anchor/exit` at `[5, 1, 8]`
/// (four cells south). Everything below is built out of those three.
fn read_hw(name: &str) -> String {
    std::fs::read_to_string(common::hello_world_dir().join(name)).unwrap()
}

/// The hello-world NPC document with `npc/keeper`'s body and standing anchor
/// swapped for the fixture's.
fn npcs_doc(base_entity: &str, anchor: &str) -> String {
    // A body the game calls a monster, standing where the party walks, owes the
    // line a blow on it answers with (`DW1055`, spec-0119).
    common::patch_doc(
        &read_hw("npcs.json")
            .replace("\"minecraft:villager\"", &format!("\"{base_entity}\""))
            .replace("\"anchor/keeper-stand\"", &format!("\"{anchor}\"")),
        |d| {
            d["content"]["npcs"][0]["answers"] =
                serde_json::json!({ "struck": "It does not stir." })
        },
    )
}

/// A quests document whose quest carries one **prop-less** `interact` objective
/// at `interact_anchor` — a bare `minecraft:interaction` affordance, no block, so
/// the fixture changes nothing about the world's geometry except which cell the
/// party must click.
fn quests_doc(interact_anchor: &str) -> String {
    format!(
        r#"{{
  "dsl_version": "{DSL_VERSION}",
  "campaign_id": "hello-world",
  "stage": "quests",
  "content": {{
    "quests": [
      {{
        "id": "quest/open-the-door",
        "trigger": {{ "type": "campaign-start" }},
        "objectives": [
          {{ "type": "talk-to", "id": "obj/talk", "npc": "npc/keeper" }},
          {{ "type": "interact", "id": "obj/pull-the-lever", "anchor": "{interact_anchor}", "prop": {{ "block": "minecraft:torch" }},
             "after": ["obj/talk"], "title": "Pull the Lever",
             "hint": "The lever the Keeper never touches." }},
          {{ "type": "reach-anchor", "id": "obj/exit", "anchor": "anchor/exit",
             "radius": 2, "after": ["obj/pull-the-lever"] }}
        ],
        "on_objective_complete": {{
          "obj/talk": [ {{ "type": "open-gate", "anchor": "anchor/door" }} ]
        }},
        "on_complete": [ {{ "type": "campaign-complete" }} ]
      }}
    ]
  }}
}}"#
    )
}

/// Build the fixture campaign; `Ok` carries the advisory diagnostics.
fn build(
    base_entity: &str,
    npc_anchor: &str,
    interact_anchor: &str,
) -> Result<Vec<Diagnostic>, BuildFailure> {
    build_quests(base_entity, npc_anchor, &quests_doc(interact_anchor))
}

/// The same, with the quests document supplied whole.
fn build_quests(
    base_entity: &str,
    npc_anchor: &str,
    quests: &str,
) -> Result<Vec<Diagnostic>, BuildFailure> {
    build_quests_out(base_entity, npc_anchor, quests).map(|(_, warnings)| warnings)
}

/// The same, keeping the emitted datapack beside the advisories.
fn build_quests_out(
    base_entity: &str,
    npc_anchor: &str,
    quests: &str,
) -> Result<(emit::BuildOutput, Vec<Diagnostic>), BuildFailure> {
    let raw = RawCampaign {
        world: read_hw("world.json"),
        npcs: npcs_doc(base_entity, npc_anchor),
        classes: read_hw("classes.json"),
        quest_plan: read_hw("quest-plan.json"),
        quests: quests.to_string(),
        dialogue: read_hw("dialogue.json"),
        world_edits: None,
        geometry_brief: None,
        layout_graph: None,
        site_plan: None,
        detail_plan: None,
        design: None,
    };
    let campaign = parse_campaign(&raw).expect("campaign parses");
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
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
    let tree = CommandTree::v1_21_11();
    emit::build_with_warnings(
        &plan,
        &BTreeMap::new(),
        &structures,
        &tree,
        &prefabs,
        None,
        &BTreeMap::new(),
    )
}

/// The red fixture — the island's exact shape: the NPC stands on the very anchor
/// the interact objective's affordance occupies. The build must stop.
#[test]
fn npc_on_the_interact_anchor_is_dw0359() {
    let err = build(
        "minecraft:warden",
        "anchor/keeper-stand",
        "anchor/keeper-stand",
    )
    .expect_err("an NPC standing on an interact affordance must fail the build");
    let BuildFailure::Diagnostic { code, message } = err else {
        panic!("expected a coded build diagnostic, got {err:?}");
    };
    assert_eq!(code, "DW0359", "{message}");
    assert!(
        message.contains("npc/keeper") && message.contains("obj/pull-the-lever"),
        "the message must name both entities: {message}"
    );
    assert!(
        message.contains("intangible"),
        "the message must forbid the intangible-NPC 'fix': {message}"
    );
}

/// A plain villager body is just as fatal — the rule is about the affordance
/// being unreachable, not about the body being large.
#[test]
fn even_a_villager_body_eclipses_its_own_cell() {
    let err = build(
        "minecraft:villager",
        "anchor/keeper-stand",
        "anchor/keeper-stand",
    )
    .expect_err("a co-located affordance is unreachable whatever the body");
    let BuildFailure::Diagnostic { code, .. } = err else {
        panic!("expected a coded build diagnostic");
    };
    assert_eq!(code, DW_BODY_ECLIPSE);
}

/// The green fixture: the affordance sits at `anchor/exit`, four cells from the
/// NPC — clear of both tiers, and the build produces no `DW0359` at all.
#[test]
fn an_npc_two_or_more_blocks_away_is_clean() {
    let warnings = build("minecraft:warden", "anchor/keeper-stand", "anchor/exit")
        .expect("a body four cells from the affordance must build");
    assert!(
        !warnings
            .iter()
            .any(|d| d.code == "DW0359" || d.code == "DW1181"),
        "clear separation must not even warn: {warnings:#?}"
    );
}

/// The warning tier: a 1.95-wide ravager on `spawn` reaches to within 0.525
/// blocks of the `anchor/keeper-stand` affordance two cells away — not
/// overlapping, but close enough to shadow the crosshair from some approach
/// angles. Advisory, so the build still succeeds.
#[test]
fn a_body_within_a_block_of_the_affordance_warns() {
    let warnings = build("minecraft:ravager", "spawn", "anchor/keeper-stand")
        .expect("crowding is advisory — the build must still succeed");
    let w = warnings
        .iter()
        .find(|d| d.code == "DW1181")
        .unwrap_or_else(|| panic!("expected a DW1181 warning, got {warnings:#?}"));
    assert_eq!(w.severity(), Severity::Warning);
    assert!(
        // The torch's box is fitted to its outline (spec-0117 §3a): 0.27 wide at
        // the cell centre, so the ravager's 1.95-wide body ends 0.89 short of it.
        w.message.contains("0.89 blocks clear"),
        "the warning must report the measured gap: {}",
        w.message
    );
}

/// The parked-body scope: an NPC who **walks away** on the very beat that arms
/// the affordance shares its cell for a few ticks and blocks nothing. A declared
/// anchor is only a starting mark for a body the campaign moves, and the
/// compiler will not invent a timeline to decide otherwise — so a moved body is
/// out of scope, silently.
#[test]
fn a_body_the_campaign_moves_is_out_of_scope() {
    let quests = quests_doc("anchor/keeper-stand").replace(
        r#""obj/talk": [ { "type": "open-gate", "anchor": "anchor/door" } ]"#,
        r#""obj/talk": [
            { "type": "open-gate", "anchor": "anchor/door" },
            { "type": "move-npc", "npc": "npc/keeper", "to": { "anchor": "anchor/exit" } }
          ]"#,
    );
    assert!(quests.contains("move-npc"), "fixture patch applied");
    let warnings = build_quests("minecraft:warden", "anchor/keeper-stand", &quests)
        .expect("a walker's starting mark is not a parked body");
    assert!(
        !warnings
            .iter()
            .any(|d| d.code == "DW0359" || d.code == "DW1181"),
        "a moved body must raise neither tier: {warnings:#?}"
    );
}

// ---------------------------------------------------------------------------
// `DW0878` — two AFFORDANCES on one cell
// ---------------------------------------------------------------------------
//
// The pairing none of `DW0359`, `DW0422` or `DW0489` reaches, because each of
// those needs one side of its pair to be something else. The gallery shipped it:
// an `interact` objective and a `use` trigger on `anchor/pedestal`, two
// `minecraft:interaction` boxes at one cell, and `validation/bot-run.sh` failed
// at step 2 saying the crosshair could acquire neither.

/// The fixture's quests document with a `use` trigger added at `trigger_anchor`.
fn quests_with_trigger(interact_anchor: &str, trigger_anchor: &str) -> String {
    let doc = quests_doc(interact_anchor);
    let trigger = format!(
        r#"    "triggers": [
      {{ "id": "trigger/read-the-plaque", "at": "{trigger_anchor}",
         "on": {{ "on": "use" }}, "audience": "presser",
         "prop": {{ "block": "minecraft:oak_sign[rotation=0]" }},
         "effects": [ {{ "type": "narrate", "style": "chat",
                        "text": "The plaque is worn smooth." }} ] }}
    ],
    "quests": ["#
    );
    let patched = doc.replace("    \"quests\": [", &trigger);
    assert_ne!(patched, doc, "the trigger patch must apply");
    patched
}

/// The red fixture, in the gallery's exact shape: an `interact` objective's
/// affordance and a click trigger's body on one anchor. The build must stop, and
/// it must name both owners — the pair IS the whole content of the bug.
#[test]
fn two_affordances_on_one_cell_is_dw0878() {
    let quests = quests_with_trigger("anchor/exit", "anchor/exit");
    let err = build_quests("minecraft:villager", "anchor/keeper-stand", &quests)
        .expect_err("two interaction boxes on one cell must fail the build");
    let BuildFailure::Diagnostic { code, message } = err else {
        panic!("expected a coded build diagnostic, got {err:?}");
    };
    assert_eq!(code, "DW0878", "{message}");
    assert!(
        message.contains("obj/pull-the-lever") && message.contains("trigger/read-the-plaque"),
        "the message must name both owners: {message}"
    );
    assert!(
        message.contains("anchor/exit") && message.contains("COINCIDENT"),
        "the message must name the anchor and the geometry: {message}"
    );
    assert!(
        message.contains("non-pickable"),
        "the message must forbid the non-pickable 'fix': {message}"
    );
}

/// The constant, and the tier it declares. `DW0878` is `ExitTier::Build` for the
/// same reason its two neighbours are: the compiler will not stand behind a tree
/// whose geometry is undecidable.
#[test]
fn the_affordance_contest_code_is_dw0878_at_build_tier() {
    assert_eq!(DW_AFFORDANCE_CONTEST, "DW0878");
    assert_eq!(
        DW_AFFORDANCE_CONTEST.exit_tier(),
        delvewright_dsl::ExitTier::Build
    );
}

/// The green fixture. One cell of separation is enough, because the predicate is
/// exact coincidence and nothing wider: two boxes a cell apart are entered by
/// any ray at different distances, so a player aims at whichever they meant.
/// Refusing those would be a false certainty.
#[test]
fn one_cell_of_separation_clears_the_contest() {
    let quests = quests_with_trigger("anchor/exit", "anchor/keeper-stand");
    let warnings = build_quests("minecraft:villager", "spawn", &quests)
        .expect("affordances on distinct cells must build");
    assert!(
        !warnings.iter().any(|d| d.code == "DW0878"),
        "separated affordances must not even warn: {warnings:#?}"
    );
}

/// **`DW0878`'s binding, stated and moved.** A campaign with one affordance has
/// no pair to test and passes for free, which from outside is the same silence
/// as a campaign whose affordances all stand clear — so the proof states the set
/// it examined. Asserting it is not enough: the count has to MOVE with the
/// objects, or a constant would satisfy it.
#[test]
fn the_affordance_contest_states_what_it_examined() {
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let binding_of = |quests: &str| {
        let campaign = parse_campaign(&RawCampaign {
            world: read_hw("world.json"),
            npcs: npcs_doc("minecraft:villager", "spawn"),
            classes: read_hw("classes.json"),
            quest_plan: read_hw("quest-plan.json"),
            quests: quests.to_string(),
            dialogue: read_hw("dialogue.json"),
            world_edits: None,
            geometry_brief: None,
            layout_graph: None,
            site_plan: None,
            detail_plan: None,
            design: None,
        })
        .expect("campaign parses");
        let plan = Plan::build(&campaign, &prefabs).expect("plan builds");
        delvec::compiler::eclipse::affordance_contest_binding(&plan)
            .into_iter()
            .map(|(kind, label, _cell)| format!("{kind} {label}"))
            .collect::<Vec<_>>()
    };
    let just_the_objective = binding_of(&quests_doc("anchor/exit"));
    let plus_the_trigger = binding_of(&quests_with_trigger("anchor/exit", "anchor/keeper-stand"));
    assert_eq!(
        just_the_objective.len(),
        1,
        "the objective's affordance alone: {just_the_objective:?}"
    );
    assert_eq!(
        plus_the_trigger.len(),
        2,
        "the trigger's body enters the same set: {plus_the_trigger:?}"
    );
    assert!(
        plus_the_trigger
            .iter()
            .any(|s| s.contains("trigger/read-the-plaque")),
        "the set names what it examined: {plus_the_trigger:?}"
    );
}

/// The hello-world quest plan with a second quest in the same area, so a
/// two-quest fixture's objectives both resolve to a cell.
///
/// **Without this the cross-quest test was vacuous.** `eclipse::affordances`
/// resolves an `interact` objective within `plan.quest_area(...)`, which reads
/// the quest-PLAN; a quest the plan does not name resolves to no area, its
/// anchor to no cell, and its affordance never enters the set at all. The test
/// then passes whatever the rule says. It was caught by perturbing
/// `can_share_a_moment` to judge every pair and finding the test still green.
fn plan_with_second_quest() -> String {
    read_hw("quest-plan.json")
        .replace(
            r#""finale": "quest/open-the-door","#,
            r#""finale": "quest/the-sail","#,
        )
        .replace(
            r#"        "npcs": [
          "npc/keeper"
        ]
      }"#,
            r#"        "npcs": [
          "npc/keeper"
        ]
      },
      {
        "act": 1,
        "area": "area/keep",
        "depends_on": ["quest/open-the-door"],
        "goal": "Board the ship.",
        "activity": ["talk"],
        "id": "quest/the-sail",
        "mandatory": true,
        "npcs": []
      }"#,
        )
}

/// [`build_quests`] with the quest-plan supplied too.
fn build_quests_plan(
    base_entity: &str,
    npc_anchor: &str,
    quests: &str,
    quest_plan: &str,
) -> Result<Vec<Diagnostic>, BuildFailure> {
    let raw = RawCampaign {
        world: read_hw("world.json"),
        npcs: npcs_doc(base_entity, npc_anchor),
        classes: read_hw("classes.json"),
        quest_plan: quest_plan.to_string(),
        quests: quests.to_string(),
        dialogue: read_hw("dialogue.json"),
        world_edits: None,
        geometry_brief: None,
        layout_graph: None,
        site_plan: None,
        detail_plan: None,
        design: None,
    };
    let campaign = parse_campaign(&raw).expect("campaign parses");
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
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
    let tree = CommandTree::v1_21_11();
    emit::build_with_warnings(
        &plan,
        &BTreeMap::new(),
        &structures,
        &tree,
        &prefabs,
        None,
        &BTreeMap::new(),
    )
    .map(|(_, warnings)| warnings)
}

/// The binding this fixture family owes: BOTH objectives resolved to the same
/// cell, so the pair the rule judges actually exists. A constant would satisfy
/// an assertion here; this one is computed from the plan.
fn contest_binding(quests: &str, quest_plan: &str) -> Vec<(&'static str, String, [i32; 3])> {
    let raw = RawCampaign {
        world: read_hw("world.json"),
        npcs: npcs_doc("minecraft:villager", "spawn"),
        classes: read_hw("classes.json"),
        quest_plan: quest_plan.to_string(),
        quests: quests.to_string(),
        dialogue: read_hw("dialogue.json"),
        world_edits: None,
        geometry_brief: None,
        layout_graph: None,
        site_plan: None,
        detail_plan: None,
        design: None,
    };
    let campaign = parse_campaign(&raw).expect("campaign parses");
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let plan = Plan::build(&campaign, &prefabs).expect("plan builds");
    delvec::compiler::eclipse::affordance_contest_binding(&plan)
}

/// A quests document with TWO quests, each carrying one `interact` objective on
/// `anchor/exit` — the second reached only by finishing the first. This is the
/// shape `nobodys-cave-island` ships: two boxes on one cell that no player ever
/// sees at the same moment.
fn two_quests_one_anchor(second_gate: &str) -> String {
    format!(
        r#"{{
  "dsl_version": "{DSL_VERSION}",
  "campaign_id": "hello-world",
  "stage": "quests",
  "content": {{
    "quests": [
      {{
        "id": "quest/open-the-door",
        "trigger": {{ "type": "campaign-start" }},
        "objectives": [
          {{ "type": "talk-to", "id": "obj/talk", "npc": "npc/keeper" }},
          {{ "type": "interact", "id": "obj/board-first", "anchor": "anchor/exit", "prop": {{ "block": "minecraft:torch" }},
             "after": ["obj/talk"], "title": "Board", "hint": "The first way out." }}
        ],
        "on_objective_complete": {{
          "obj/talk": [ {{ "type": "open-gate", "anchor": "anchor/door" }} ]
        }},
        "on_complete": []
      }},
      {{
        "id": "quest/the-sail",
        "trigger": {{ "type": "quest-complete", "quest": "quest/open-the-door" }},
        "objectives": [
          {{ "type": "interact", "id": "obj/board-second", "anchor": "anchor/exit", "prop": {{ "block": "minecraft:torch" }},
             "title": "Board again", "hint": "The other way out."{second_gate} }}
        ],
        "on_complete": [ {{ "type": "campaign-complete" }} ]
      }}
    ]
  }}
}}"#
    )
}

/// A quests document with BOTH `interact` objectives in ONE quest on one anchor —
/// one quest is active as a whole, so both guards can be open together and the
/// two boxes really do coexist.
fn one_quest_two_objectives(second_gate: &str) -> String {
    format!(
        r#"{{
  "dsl_version": "{DSL_VERSION}",
  "campaign_id": "hello-world",
  "stage": "quests",
  "content": {{
    "quests": [
      {{
        "id": "quest/open-the-door",
        "trigger": {{ "type": "campaign-start" }},
        "objectives": [
          {{ "type": "talk-to", "id": "obj/talk", "npc": "npc/keeper" }},
          {{ "type": "interact", "id": "obj/board-first", "anchor": "anchor/exit", "prop": {{ "block": "minecraft:torch" }},
             "after": ["obj/talk"], "title": "Board", "hint": "The first way out." }},
          {{ "type": "interact", "id": "obj/board-second", "anchor": "anchor/exit", "prop": {{ "block": "minecraft:torch" }},
             "after": ["obj/talk"], "title": "Board again",
             "hint": "The other way out."{second_gate} }}
        ],
        "on_objective_complete": {{
          "obj/talk": [ {{ "type": "open-gate", "anchor": "anchor/door" }} ]
        }},
        "on_complete": [ {{ "type": "campaign-complete" }} ]
      }}
    ]
  }}
}}"#
    )
}

/// **The quantifier, and the campaign that proved it was wrong.** The first cut
/// of `DW0878` refused any two affordances on one cell, and reddened the released
/// `nobodys-cave-island`: `obj/board-flee` in `quest/take-the-cheese` and
/// `obj/board-nobody` in `quest/the-sail` both hang on the galley's deck, two
/// arms of one story that no player walks together. An objective's box is
/// summoned under its quest's guard and killed when it completes, so across
/// quests co-presence is unestablished — and asserting it is how a check that
/// refuses correct content gets weakened later by somebody who needs it green.
#[test]
fn two_objectives_in_different_quests_are_not_a_contest() {
    // One block pressed on its own: the two presses are one body (spec-0117).
    let quests = two_quests_one_anchor("").replace("minecraft:torch", ONE_BUTTON);
    let plan = plan_with_second_quest();
    let binding = contest_binding(&quests, &plan);
    let cells: Vec<[i32; 3]> = binding.iter().map(|(_, _, c)| *c).collect();
    assert_eq!(
        cells.len(),
        2,
        "both objectives must resolve to a cell, or this test judges nothing: {binding:?}"
    );
    assert_eq!(
        cells[0], cells[1],
        "and to the SAME cell, or there is no pair to withhold: {binding:?}"
    );
    let warnings = build_quests_plan("minecraft:villager", "spawn", &quests, &plan)
        .expect("two branch endings on one anchor must build");
    assert!(
        !warnings.iter().any(|d| d.code == "DW0878"),
        "an unestablished co-presence must not be reported: {warnings:#?}"
    );
}

/// …and the other half, which is what keeps the narrowing from being a hole: two
/// `interact` objectives in ONE quest really can be armed together, so they are
/// judged exactly as before.
#[test]
fn two_objectives_in_one_quest_are_a_contest() {
    let err = build_quests("minecraft:villager", "spawn", &one_quest_two_objectives(""))
        .expect_err("two boxes a single quest arms together must fail the build");
    // (one quest, so hello-world's own plan already names it)
    let BuildFailure::Diagnostic { code, message } = err else {
        panic!("expected a coded build diagnostic, got {err:?}");
    };
    assert_eq!(code, DW_AFFORDANCE_CONTEST, "{message}");
    assert!(
        message.contains("obj/board-first") && message.contains("obj/board-second"),
        "the message must name both owners: {message}"
    );
}

/// …and within that one quest, a flag that proves the two exclusive withholds it
/// again — the same test `crate::crosshair` applies to two NPCs the cast ledger
/// puts in one scene.
#[test]
fn opposed_flags_inside_one_quest_are_not_a_contest() {
    let doc = one_quest_two_objectives(", \"forbids_flags\": [\"flag/one-way\"]")
        .replace("minecraft:torch", ONE_BUTTON)
        .replace(
            r#""after": ["obj/talk"], "title": "Board", "hint": "The first way out." }"#,
            r#""after": ["obj/talk"], "title": "Board", "hint": "The first way out.",
             "requires_flags": ["flag/one-way"] }"#,
        );
    assert!(doc.contains("requires_flags"), "fixture patch applied");
    let warnings = build_quests("minecraft:villager", "spawn", &doc)
        .expect("two objectives one flag proves exclusive must build");
    assert!(
        !warnings.iter().any(|d| d.code == "DW0878"),
        "opposed flag gates are not co-presence: {warnings:#?}"
    );
}

// ---------------------------------------------------------------------------
// `DW0878` — two presses on one cell whose order an `after` fixes
// ---------------------------------------------------------------------------

/// One block pressed on its own (spec-0117 §3a): two presses of it on one
/// cell are one body a press reaches, so they contest nothing.
const ONE_BUTTON: &str = "minecraft:stone_button[face=floor,facing=north]";
//
// A content demo lifted a hearthstone with one `interact` on `anchor/hearth` and
// wanted the party to take what lay under it with a second `interact` on the
// same anchor, `after` the first. The build refused the pair as coincident,
// although the second box is summoned only once the first objective has
// completed — and the function that completes it kills the first box. The
// author had to rewrite the beat as a `collect` to get past a contest that
// cannot happen.

/// `one_quest_two_objectives`, with the second box armed `after` the first
/// objective instead of beside it.
fn one_quest_second_after_first() -> String {
    let doc = one_quest_two_objectives("").replace("minecraft:torch", ONE_BUTTON);
    let patched = doc.replace(
        r#""after": ["obj/talk"], "title": "Board again","#,
        r#""after": ["obj/board-first"], "title": "Board again","#,
    );
    assert_ne!(patched, doc, "the `after` patch must apply");
    patched
}

/// **(a)** Two `interact` objectives on one anchor, the second armed only after
/// the first completes, both on one button: one body, so the build is green and
/// `DW0878` does not speak. The emitted advancements are read for the fact the
/// verdict rests on — one block's own use at one cell.
#[test]
fn a_second_box_armed_after_the_first_completes_is_not_a_contest() {
    let (out, warnings) = build_quests_out(
        "minecraft:villager",
        "spawn",
        &one_quest_second_after_first(),
    )
    .expect("two boxes whose lifetimes are disjoint must build");
    assert!(
        !warnings.iter().any(|d| d.code == "DW0878"),
        "a sequence on one cell is not a contest: {warnings:#?}"
    );
    // The two presses are one button at one cell: each objective's advancement
    // is that block's own use at that cell, and no box stands over it.
    let adv = |name: &str| -> String {
        let key = out
            .keys()
            .find(|k| k.ends_with(&format!("/advancement/{name}.json")))
            .unwrap_or_else(|| panic!("no advancement `{name}`"));
        String::from_utf8(out[key].clone()).unwrap()
    };
    let (first, second) = (adv("i_board_first"), adv("i_board_second"));
    assert!(first.contains("minecraft:default_block_use"), "{first}");
    let pos = |a: &str| {
        let v: serde_json::Value = serde_json::from_str(a).unwrap();
        v["criteria"]["interact"]["conditions"]["location"][0]["predicate"]["position"].clone()
    };
    assert!(!pos(&first).is_null(), "{first}");
    assert_eq!(pos(&first), pos(&second), "one cell, one block");
    assert!(
        !out.iter().any(|(k, v)| k.ends_with(".mcfunction")
            && String::from_utf8_lossy(v).contains("\"dw_i_board_first\"")),
        "no box stands over a button"
    );
}

/// …and the order may run through an intermediate beat: `after` is read
/// transitively, because a completed objective's score is never cleared.
#[test]
fn a_transitive_after_is_an_order_too() {
    let doc = one_quest_two_objectives("")
        .replace("minecraft:torch", ONE_BUTTON)
        .replace(
        r#"          { "type": "interact", "id": "obj/board-second""#,
        r#"          { "type": "reach-anchor", "id": "obj/step-back", "anchor": "anchor/keeper-stand",
             "radius": 2, "after": ["obj/board-first"] },
          { "type": "interact", "id": "obj/board-second""#,
    );
    let doc = doc.replace(
        r#""after": ["obj/talk"], "title": "Board again","#,
        r#""after": ["obj/step-back"], "title": "Board again","#,
    );
    assert!(
        doc.contains("obj/step-back") && doc.contains(r#""after": ["obj/step-back"]"#),
        "fixture patches applied: {doc}"
    );
    let warnings = build_quests("minecraft:villager", "spawn", &doc)
        .expect("a box armed after an objective that follows the first must build");
    assert!(
        !warnings.iter().any(|d| d.code == "DW0878"),
        "a transitive sequence on one cell is not a contest: {warnings:#?}"
    );
}

/// **(b)**, the half that keeps the loosening from being a hole: an `after`
/// that orders the second box behind some OTHER beat than the first leaves
/// both boxes live together once that beat is done, and `DW0878` refuses the
/// pair with its message unchanged.
#[test]
fn an_after_that_does_not_reach_the_first_box_is_still_a_contest() {
    let doc = one_quest_two_objectives("").replace(
        r#""after": ["obj/talk"], "title": "Board again","#,
        r#""after": ["obj/talk", "obj/exit-look"], "title": "Board again","#,
    );
    let doc = doc.replace(
        r#"          { "type": "interact", "id": "obj/board-second""#,
        r#"          { "type": "reach-anchor", "id": "obj/exit-look", "anchor": "anchor/keeper-stand",
             "radius": 2, "after": ["obj/talk"] },
          { "type": "interact", "id": "obj/board-second""#,
    );
    assert!(
        doc.contains(r#""id": "obj/exit-look""#),
        "fixture patch applied: {doc}"
    );
    let err = build_quests("minecraft:villager", "spawn", &doc)
        .expect_err("two boxes one quest can hold live together must fail the build");
    let BuildFailure::Diagnostic { code, message } = err else {
        panic!("expected a coded build diagnostic, got {err:?}");
    };
    assert_eq!(code, DW_AFFORDANCE_CONTEST, "{message}");
    assert!(
        message.contains("obj/board-first")
            && message.contains("obj/board-second")
            && message.contains("COINCIDENT")
            && message.contains("non-pickable"),
        "the message is unchanged in substance: {message}"
    );
}

// ---------------------------------------------------------------------------
// One box, two clicks: a `use` and a `strike` on one block
// ---------------------------------------------------------------------------
//
// A left-click and a right-click on one block are two presses of one thing.
// Where the block's click box stands in every state, the compiler summons ONE
// `minecraft:interaction` wearing both riders' tags; the entity keeps the
// left-click in `attack` and the right-click in `interaction`
// (`docs/reference/click-attribution.md`), so each trigger reads its own.

/// The fixture's quests document with a `use` and a `strike` trigger at
/// `anchor/keeper-stand`, on `use_block` and `strike_block`.
fn quests_with_two_clicks(use_block: &str, strike_block: &str) -> String {
    let doc = quests_doc("anchor/exit");
    let triggers = format!(
        r#"    "triggers": [
      {{ "id": "trigger/ask-the-head", "at": "anchor/keeper-stand",
         "on": {{ "on": "use" }}, "once": false,
         "prop": {{ "block": "{use_block}" }},
         "effects": [ {{ "type": "narrate", "style": "chat",
                        "text": "The head says: look under the porch." }} ] }},
      {{ "id": "trigger/knock-the-head", "at": "anchor/keeper-stand",
         "on": {{ "on": "strike" }}, "once": false,
         "prop": {{ "block": "{strike_block}" }},
         "effects": [ {{ "type": "narrate", "style": "chat",
                        "text": "The head rocks and says: look under the porch." }} ] }}
    ],
    "quests": ["#
    );
    let patched = doc.replace("    \"quests\": [", &triggers);
    assert_ne!(patched, doc, "the trigger patch must apply");
    patched
}

const PUMPKIN: &str = "minecraft:carved_pumpkin[facing=north]";

/// The emitted function `name`, as text.
fn function(out: &emit::BuildOutput, name: &str) -> String {
    let key = out
        .keys()
        .find(|k| k.ends_with(&format!("/function/{name}.mcfunction")))
        .unwrap_or_else(|| panic!("no function `{name}`"));
    String::from_utf8(out[key].clone()).unwrap()
}

/// **Green.** A `use` and a `strike` on one carved pumpkin build, and ship as
/// ONE interaction box carrying both triggers' tags, read by two polls that
/// each read their own record off it.
#[test]
fn a_use_and_a_strike_on_one_block_ride_one_box() {
    let (out, warnings) = build_quests_out(
        "minecraft:villager",
        "spawn",
        &quests_with_two_clicks(PUMPKIN, PUMPKIN),
    )
    .expect("a left-click and a right-click on one block must build");
    assert!(
        !warnings.iter().any(|d| d.code == "DW0878"),
        "{warnings:#?}"
    );
    let setup = function(&out, "setup_finish");
    let summons: Vec<&str> = setup
        .lines()
        .filter(|l| {
            l.contains("summon minecraft:interaction") && l.contains("dw_trig_ask_the_head")
        })
        .collect();
    assert_eq!(summons.len(), 1, "one box for the pumpkin: {setup}");
    assert!(
        summons[0].contains("\"dw_trig_knock_the_head\""),
        "the one box wears the strike's tag too: {}",
        summons[0]
    );
    assert!(
        !setup
            .lines()
            .any(|l| l.contains("summon minecraft:interaction")
                && l.contains("dw_trig_knock_the_head")
                && !l.contains("dw_trig_ask_the_head")),
        "the strike summons no box of its own: {setup}"
    );
    let tick = function(&out, "tick");
    assert!(
        tick.contains("if entity @e[tag=dw_trig_ask_the_head,nbt={interaction:{}}]"),
        "the use reads the right-click record: {tick}"
    );
    assert!(
        tick.contains("if entity @e[tag=dw_trig_knock_the_head,nbt={attack:{}}]"),
        "the strike reads the left-click record: {tick}"
    );
}

/// **Red, kept.** A bell is pressed on its own, so the strike's box stands
/// over a block the right-click must reach bare: two bodies, still `DW0878`.
#[test]
fn a_strike_box_over_a_bell_pressed_on_its_own_is_still_a_contest() {
    let bell = "minecraft:bell[attachment=floor,facing=north]";
    let err = build_quests(
        "minecraft:villager",
        "spawn",
        &quests_with_two_clicks(bell, bell),
    )
    .expect_err("a box over a block pressed on its own must fail the build");
    let BuildFailure::Diagnostic { code, message } = err else {
        panic!("expected a coded build diagnostic, got {err:?}");
    };
    assert_eq!(code, DW_AFFORDANCE_CONTEST, "{message}");
    assert!(
        message.contains("trigger/ask-the-head") && message.contains("trigger/knock-the-head"),
        "{message}"
    );
}

/// **Red, kept.** A door's box comes and goes with its window; the strike's
/// stands always. Two boxes, still `DW0878`.
#[test]
fn a_strike_box_over_a_door_whose_box_comes_and_goes_is_still_a_contest() {
    let door = "minecraft:oak_door[facing=north,half=lower,hinge=left,open=false]";
    let err = build_quests(
        "minecraft:villager",
        "spawn",
        &quests_with_two_clicks(door, door),
    )
    .expect_err("a box with a window beside an always box must fail the build");
    let BuildFailure::Diagnostic { code, message } = err else {
        panic!("expected a coded build diagnostic, got {err:?}");
    };
    assert_eq!(code, DW_AFFORDANCE_CONTEST, "{message}");
}

/// **Red, kept.** Two blocks on one cell are two bodies whatever the clicks.
#[test]
fn a_use_and_a_strike_on_two_blocks_on_one_cell_are_refused() {
    let err = build_quests(
        "minecraft:villager",
        "spawn",
        &quests_with_two_clicks(PUMPKIN, "minecraft:stone"),
    )
    .expect_err("two blocks on one cell must fail the build");
    let BuildFailure::Diagnostic { code, message } = err else {
        panic!("expected a coded build diagnostic, got {err:?}");
    };
    assert_eq!(code, DW_AFFORDANCE_CONTEST, "{message}");
}

/// **Red, kept.** Two right-clicks on one pumpkin would both hear one click:
/// two presses of one button are not shared, and stay `DW0878`.
#[test]
fn two_uses_on_one_block_are_still_a_contest() {
    let doc = quests_with_two_clicks(PUMPKIN, PUMPKIN);
    let two_uses = doc.replace(r#"{ "on": "strike" }"#, r#"{ "on": "use" }"#);
    assert_ne!(two_uses, doc, "the click patch must apply");
    let err = build_quests("minecraft:villager", "spawn", &two_uses)
        .expect_err("two right-clicks on one box must fail the build");
    let BuildFailure::Diagnostic { code, message } = err else {
        panic!("expected a coded build diagnostic, got {err:?}");
    };
    assert_eq!(code, DW_AFFORDANCE_CONTEST, "{message}");
}
