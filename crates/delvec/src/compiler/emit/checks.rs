//! **The build's checks outside the world block** (spec-0151 §1, §5): each a
//! function item of the bench's one signature, reading the facts it is
//! handed and writing the proving tree. The world block's own are in
//! [`super::routes`]; the registry, in the order they run, is
//! [`super::bench::REGISTRY`].

use super::facts::*;
use super::*;
use crate::compiler::check::{Check, Reads, Sink, Verdict, refuse_shortfalls};
use crate::compiler::finished::{self, Authored};

macro_rules! check {
    ($name:ident, $id:literal, $run:path, [$($code:literal),* $(,)?]) => {
        pub(super) static $name: Check = Check {
            id: $id,
            codes: &[$($code),*],
            run: $run,
        };
    };
}

check!(
    D_VALIDATE,
    "document/validate",
    d_validate,
    [
        "DW0100", "DW0101", "DW0102", "DW0103", "DW0110", "DW0111", "DW0112", "DW0120", "DW0121",
        "DW0122", "DW0123", "DW0130", "DW0131", "DW0132", "DW0140", "DW0142", "DW0143", "DW0150",
        "DW0151", "DW0152", "DW0153", "DW0160", "DW0161", "DW0162", "DW0170", "DW0171", "DW0172",
        "DW0173", "DW0190", "DW0191", "DW0192", "DW0193", "DW0194", "DW0195", "DW0196", "DW0197",
        "DW0198", "DW0199", "DW0320", "DW0321", "DW0329", "DW0340", "DW0341", "DW0348", "DW0349",
        "DW0350", "DW0356", "DW0357", "DW0370", "DW0371", "DW0372", "DW0375", "DW0377", "DW0381",
        "DW0382", "DW0383", "DW0384", "DW0385", "DW0389", "DW0427", "DW0428", "DW0432", "DW0433",
        "DW0434", "DW0435", "DW0436", "DW0440", "DW0441", "DW0443", "DW0455", "DW0468", "DW0469",
        "DW0476", "DW0486", "DW0487", "DW0490", "DW0491", "DW0492", "DW0493", "DW0499", "DW0500",
        "DW0501", "DW0502", "DW0503", "DW0512", "DW0520", "DW0521", "DW0522", "DW0523", "DW0524",
        "DW0527", "DW0540", "DW0541", "DW0741", "DW0812", "DW0813", "DW0814", "DW0816", "DW0817",
        "DW0818", "DW0819", "DW0820", "DW0822", "DW0824", "DW0826", "DW0827", "DW0828", "DW0829",
        "DW0830", "DW0831", "DW0833", "DW0834", "DW0835", "DW0839", "DW0847", "DW0849", "DW0853",
        "DW0855", "DW0856", "DW0866", "DW0867", "DW0868", "DW0869", "DW0870", "DW0871", "DW0876",
        "DW0883", "DW0891", "DW0898", "DW0901", "DW0909", "DW0910", "DW0912", "DW0913", "DW0919",
        "DW0925", "DW0931", "DW0935", "DW0939", "DW0941", "DW0942", "DW0944", "DW0949", "DW0953",
        "DW0956", "DW0957", "DW0969", "DW0970", "DW0980", "DW0988", "DW0992", "DW0993", "DW0996",
        "DW0998", "DW0999", "DW1019", "DW1027", "DW1028", "DW1031", "DW1035", "DW1046", "DW1051",
        "DW1052", "DW1056", "DW1059", "DW1061", "DW1064", "DW1073", "DW1077", "DW1079", "DW1081",
        "DW1082", "DW1083", "DW1085", "DW1086", "DW1088", "DW1090", "DW1092", "DW1093", "DW1094",
        "DW1095", "DW1096", "DW1101", "DW1102", "DW1108", "DW1111", "DW1113", "DW1114", "DW1115",
        "DW1116", "DW1117", "DW1121", "DW1122", "DW1123", "DW1131", "DW1132", "DW1153", "DW1159",
        "DW1160", "DW1163", "DW1165", "DW1172", "DW1190", "DW1198", "DW1199"
    ]
);
check!(
    D_ANALYZE,
    "document/analyze",
    d_analyze,
    ["DW0201", "DW0202", "DW0203", "DW0204", "DW0358", "DW1161"]
);
/// The plan's own claim refusals, each a shortfall it derives past
/// (spec-0151 §3), in the order `Plan::derive` can meet them.
pub(super) static P_PLAN_SHORT: Check = Check {
    id: "plan/shortfalls",
    codes: &[
        "DW0306", "DW0932", "DW0850", "DW0204", "DW0985", "DW1080", "DW0461", "DW0548", "DW1082",
        "DW0311", "DW1107", "DW1119", "DW1124",
    ],
    run: refuse_shortfalls,
};

/// **The document checks `delvec validate` runs** (spec-0151 §5): every
/// finding of the DSL's validation over the parsed campaign and the pinned
/// registries, each written as a finding; whether one refuses is its
/// severity's, read by the verb.
fn d_validate(r: &Reads, s: &mut Sink) -> Verdict {
    let d = r.get(DOC_REGISTRIES);
    s.warn_all(delvewright_dsl::validate_campaign_with_enchantments(
        r.get(DOC_CAMPAIGN),
        &d.items,
        r.get(PREFABS),
        &d.entities,
        r.get(DOC_ENCHANTMENTS),
    ));
    Ok(())
}

/// **The analysis `delvec analyze` runs** (spec-0151 §5), after the document
/// checks: every finding of `compiler::analyze` over the validated campaign.
fn d_analyze(r: &Reads, s: &mut Sink) -> Verdict {
    s.warn_all(crate::compiler::analyze::analyze_campaign(
        r.get(DOC_CAMPAIGN),
        r.get(PREFABS),
    ));
    Ok(())
}
check!(
    E_PLAN_FINDINGS,
    "plan/placement-findings",
    e_plan_findings,
    ["DW0498", "DW0555", "DW0781", "DW0950"]
);
check!(
    E_BIOME_PAINTS,
    "build/biome-paints",
    e_biome_paints,
    ["DW0929"]
);
check!(
    E_TEMPLATE_EXTENTS,
    "build/template-extents",
    e_template_extents,
    ["DW0803", "DW1194"]
);
check!(E_GRAVITY, "build/gravity-despawn", e_gravity, ["DW0313"]);
check!(
    E_AUTHORED_ACCOUNT,
    "build/authored-writes",
    refuse_shortfalls,
    ["DW1150", "DW1176"]
);
check!(
    E_EDIT_BATCH,
    "build/edit-batch",
    e_edit_batch,
    [
        "DW0210", "DW0211", "DW0311", "DW0313", "DW0315", "DW0316", "DW0317", "DW0318", "DW0322",
        "DW0352", "DW0353", "DW0354", "DW0510", "DW0546", "DW0864", "DW0891", "DW0932", "DW0943",
        "DW0945", "DW0946", "DW0947", "DW0948", "DW0991", "DW1041", "DW1042", "DW1097", "DW1098",
        "DW1099", "DW1180", "DW1191"
    ]
);
check!(E_RESOURCE_COST, "build/resource-cost", e_resource_cost, []);
check!(
    E_CONTAINERS,
    "build/containers",
    e_containers,
    ["DW0431", "DW0438", "DW0917", "DW1035"]
);
check!(E_SIGNS, "build/signs", e_signs, ["DW1075"]);
check!(
    E_RELIGHT,
    "build/darkness",
    e_relight,
    ["DW0210", "DW0211", "DW1042"]
);
check!(
    E_DISPENSE,
    "build/dispense",
    e_dispense,
    ["DW0971", "DW1166", "DW1167"]
);
check!(
    E_HOLDER_CENSUS,
    "build/holder-census",
    e_holder_census,
    ["DW1018", "DW1024", "DW1037", "DW1038"]
);
check!(
    E_BODY_ANSWERS,
    "build/body-answers",
    e_body_answers,
    ["DW1055"]
);
check!(
    E_ATMOSPHERE_REACH,
    "build/atmosphere-reach",
    e_atmosphere_reach,
    []
);
check!(E_SOLID_BODIES, "build/solid-bodies", e_solid_bodies, []);
// The links the route proof takes (spec-0083 §3.4): a relinked plan's own
// shortfall (`P_PLAN_SHORT`'s codes) or the second walk over it
// (`nav::LINK_ROUTE_CODES`), every code of the two and no other
// (`the_links_taken_list_what_the_plan_and_the_walk_with_links_raise`).
check!(
    E_LINKS,
    "build/links-taken",
    refuse_shortfalls,
    [
        "DW0204", "DW0306", "DW0311", "DW0317", "DW0461", "DW0510", "DW0544", "DW0546", "DW0548",
        "DW0850", "DW0932", "DW0985", "DW0991", "DW1080", "DW1082", "DW1099", "DW1107", "DW1119",
        "DW1124"
    ]
);
check!(
    E_SEATS,
    "build/respawn-seats",
    refuse_shortfalls,
    ["DW0316"]
);
check!(
    E_BRANCH_TRANSPORT,
    "build/branch-transport",
    refuse_shortfalls,
    ["DW0494", "DW0850", "DW1080"]
);
check!(
    E_PARTY_SEATS,
    "build/party-seats",
    refuse_shortfalls,
    ["DW1141"]
);
check!(
    E_ASSEMBLIES,
    "build/assemblies",
    e_assemblies,
    ["DW0936", "DW0937", "DW0938", "DW0968"]
);
check!(
    E_BLOCKOUT,
    "build/blockout-battery",
    e_blockout,
    [
        "DW0821", "DW0822", "DW0833", "DW0836", "DW0837", "DW0838", "DW0877", "DW0986", "DW0990",
        "DW1189"
    ]
);
check!(
    E_DECLARATIONS,
    "build/declarations",
    e_declarations,
    [
        "DW0325", "DW0359", "DW0360", "DW0362", "DW0422", "DW0425", "DW0489", "DW0542", "DW0878",
        "DW0896", "DW0897", "DW1110", "DW1181", "DW1182"
    ]
);
check!(E_WATCHERS, "build/watchers", e_watchers, ["DW0997"]);
check!(E_FRAME_WORLDS, "build/frame-worlds", e_frame_worlds, []);
check!(E_LAYOUT, "build/exported-layout", e_layout, []);
check!(
    E_SIGNAL,
    "build/no-signal-changes-a-block",
    e_signal,
    ["DW1047"]
);
check!(
    E_HELD_FACING,
    "build/held-facing",
    e_held_facing,
    ["DW1025"]
);
check!(
    E_WAVE_SPAWNS,
    "build/wave-spawns",
    e_wave_spawns,
    ["DW0310"]
);
check!(E_SHOT_SUBJECTS, "build/shot-subjects", e_shot_subjects, []);
check!(
    E_ACTS_FOUND,
    "build/acts-found",
    e_acts_found,
    ["DW0863", "DW1137"]
);
check!(E_PRESS, "build/press-proof", e_press, ["DW0429", "DW1052"]);
check!(
    E_ATTACHED_LOAD,
    "build/attached-over-the-load",
    e_attached_load,
    ["DW1076"]
);
check!(
    E_TRAP_GATES,
    "build/trap-gates",
    refuse_shortfalls,
    ["DW0363"]
);
check!(
    E_PULSES_UNHEARD,
    "build/pulses-unheard",
    e_pulses_unheard,
    ["DW0994"]
);
check!(E_MUSIC, "build/music", e_music, ["DW0929", "DW1032"]);
check!(
    E_PLACEMENTS_LEDGER,
    "tree/placements-ledger",
    e_placements_ledger,
    []
);
check!(
    E_ATTACHED_WRITES,
    "tree/attached-writes",
    e_attached_writes,
    ["DW1002"]
);
check!(
    E_STEALTH_JUDGE,
    "tree/stealth-judge",
    e_stealth_judge,
    ["DW0852"]
);
check!(E_PACKTEST, "tree/packtest", e_packtest, []);
check!(
    E_COMPASS_TARGETS,
    "tree/compass-targets",
    e_compass_targets,
    []
);
check!(
    E_CLICK_AGREEMENT,
    "tree/click-agreement",
    e_click_agreement,
    []
);
check!(
    E_CRITICAL_PATH,
    "tree/critical-path",
    e_critical_path,
    ["DW1179"]
);
check!(
    E_RENDER_PLAN,
    "tree/render-plan",
    e_render_plan,
    ["DW0721", "DW0724", "DW1010", "DW1197"]
);
check!(E_SOLO, "tree/packtest-solo", e_solo, []);
check!(E_HANDBACK, "tree/packtest-handback", e_handback, []);
check!(E_OWN_CELLS, "tree/packtest-own-cells", e_own_cells, []);
check!(E_FRESH_BODIES, "tree/packtest-fresh", e_fresh_bodies, []);
check!(E_OWN_GATES, "tree/packtest-own-gates", e_own_gates, []);
check!(
    E_CONTENT,
    "tree/content",
    e_content,
    [
        "DW0929", "DW1145", "DW1146", "DW1147", "DW1148", "DW1150", "DW1168", "DW1169", "DW1170",
        "DW1174", "DW1175", "DW1177", "DW1178"
    ]
);
check!(E_CONDITIONS, "tree/conditions", e_conditions, []);
check!(E_POPULATIONS, "tree/tag-populations", e_populations, []);
check!(
    E_PACKTEST_QUOTA,
    "tree/packtest-quota",
    e_packtest_quota,
    []
);
check!(
    E_FINISHED_TREE,
    "tree/finished",
    e_finished_tree,
    [
        "DW0495", "DW0497", "DW0545", "DW0807", "DW0810", "DW0811", "DW0926", "DW0984", "DW1013",
        "DW1126", "DW1127", "DW1195"
    ]
);
check!(E_SHEETS, "tree/sheets", e_sheets, []);
check!(
    E_BRANCH_ARTIFACTS,
    "tree/branch-artifacts",
    e_branch_artifacts,
    ["DW0300"]
);
check!(
    E_BRANCH_PATHS,
    "tree/branch-paths",
    e_branch_paths,
    ["DW0300", "DW1084"]
);
check!(E_LEDGERS, "tree/ledgers", e_ledgers, []);
check!(
    E_SIGNAL_COVERAGE,
    "tree/signal-coverage",
    e_signal_coverage,
    []
);
check!(
    E_WORLD_WRITES,
    "tree/world-writes",
    e_world_writes,
    ["DW1089"]
);
check!(E_PLAY_RECORD, "tree/play-record", e_play_record, ["DW0300"]);
check!(E_PLAYS, "tree/plays", e_plays, ["DW0300", "DW0984"]);
check!(
    E_UNTRANSLATED,
    "tree/untranslated",
    e_untranslated,
    ["DW0185"]
);

/// The placement stage's advisories (`DW0498`), first of every finding.
fn e_plan_findings(r: &Reads, s: &mut Sink) -> Verdict {
    s.warn_all(r.plan().warnings.iter().cloned());
    Ok(())
}

/// spec-0080 §4: the biome map's refusals (`DW0929`) and its binding line.
fn e_biome_paints(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, map) = (r.plan(), r.get(BIOME_MAP));
    crate::compiler::horizon::check_paints(plan, map)?;
    s.line(atmosphere_binding(plan, map).line());
    Ok(())
}

/// The templates are the size their metadata says they are (`DW0803`), and a
/// check that examined none says so (`DW1194`).
fn e_template_extents(r: &Reads, s: &mut Sink) -> Verdict {
    let binding = check_template_extents(r.plan(), r.get(STRUCTURES))?;
    s.warn_all(binding.finding());
    Ok(())
}

/// Gravity-despawn gate (`DW0313`): a prefab whose gravity floor sits
/// unsupported over the void would despawn at placement.
fn e_gravity(r: &Reads, _s: &mut Sink) -> Verdict {
    if let Some(message) =
        crate::compiler::assembled::gravity_despawn_error_of(r.plan_erased(), r.get(PRISTINE))
    {
        return Err(BuildFailure::Diagnostic {
            code: crate::compiler::assembled::DW_GRAVITY_DESPAWN,
            message,
        });
    }
    Ok(())
}

/// One laid edit batch, judged (spec-0017): what it wrote, for every batch,
/// and the world it leaves where a body can stand in that world — after a
/// batch applied by an effect (spec-0152 §6). The world the batches applied
/// at build leave is the built world, which the checks of the final world
/// judge ([`EDIT_WORLD_CODES`]).
fn e_edit_batch(r: &Reads, s: &mut Sink) -> Verdict {
    let mut warnings = Vec::new();
    let (plan, world, laid) = (r.plan_erased(), r.get(EDIT_WORLD), r.get(EDIT_LAID));
    if judges_world(laid) {
        crate::compiler::edit::judge_batch(plan, r.get(EDIT_WAITING), world, laid, &mut warnings)?;
    } else {
        crate::compiler::edit::judge_written(plan, world, laid, &mut warnings)?;
    }
    s.warn_all(warnings);
    Ok(())
}

/// **The codes `build/edit-batch` raises over the world after a batch, each
/// with the check of the final world that lists it** (spec-0152 §6): the
/// built world is the world the last batch applied at build leaves, and the
/// check named judges it. A code with no such check (`None`) keeps its
/// judgement after every batch. Held to both `codes` lists by
/// `the_edit_batch_table_is_held_to_both_codes_lists`.
pub(super) static EDIT_WORLD_CODES: &[(&str, Option<&Check>)] = &[
    ("DW0210", Some(&E_RELIGHT)),
    ("DW0211", Some(&E_RELIGHT)),
    ("DW0311", Some(&super::routes::W_ROUTE)),
    ("DW0315", Some(&super::routes::W_CHECKPOINTS)),
    ("DW0316", Some(&super::routes::W_CHECKPOINTS)),
    ("DW0317", Some(&super::routes::W_ROUTE)),
    ("DW0318", Some(&super::routes::W_FLUID)),
    ("DW0322", Some(&super::routes::W_BOUNDARY)),
    ("DW0510", Some(&super::routes::W_ROUTE)),
    ("DW0546", Some(&super::routes::W_ROUTE)),
    ("DW0891", Some(&super::routes::W_DANGER)),
    ("DW0932", Some(&super::routes::W_ROUTE)),
    ("DW0943", Some(&super::routes::W_BLIND)),
    ("DW0945", Some(&super::routes::W_LOOP)),
    ("DW0946", Some(&super::routes::W_LOOP)),
    ("DW0947", Some(&super::routes::W_LOOP)),
    ("DW0948", Some(&super::routes::W_LOOP)),
    ("DW0991", Some(&super::routes::W_ROUTE)),
    ("DW1041", Some(&super::routes::W_JUMPS)),
    ("DW1042", Some(&E_RELIGHT)),
    ("DW1097", Some(&super::routes::W_ROUTE)),
    ("DW1098", Some(&super::routes::W_ROUTE)),
    ("DW1099", Some(&super::routes::W_ROUTE)),
];

/// **Whether `build/edit-batch` judges the world `laid` leaves** (spec-0152
/// §6): after a batch applied by an effect, which makes a world a body
/// stands in; after a batch applied at build only while a world code has no
/// check of the final world to judge it.
pub(crate) fn judges_world(laid: &crate::compiler::edit::Laid) -> bool {
    laid.applied == delvewright_dsl::EditApplied::ByEffect
        || EDIT_WORLD_CODES.iter().any(|(_, by)| by.is_none())
}

/// **Whether a refusal under `code` is one a batch applied at build may be
/// named for** (spec-0152 §6): a world code of `build/edit-batch` that a
/// check of the final world judges in its stead.
pub(crate) fn names_a_batch(code: delvewright_dsl::DwCode) -> bool {
    EDIT_WORLD_CODES
        .iter()
        .any(|(c, by)| *c == code.id() && by.is_some())
}

/// The build's cost, written as a ledger that holds nothing measured
/// (ADR-0037 §3).
fn e_resource_cost(r: &Reads, s: &mut Sink) -> Verdict {
    s.put_json("validation/resource-cost.json", &r.get(COST).to_json());
    Ok(())
}

/// spec-0021 container proof (`DW0431`), the `collect` adoption (`DW0438`) and
/// the trap and step triggers' hardware (`DW0917`), off the judged world.
fn e_containers(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, assembled, entity_holders) =
        (r.plan_erased(), r.get(ASSEMBLED), r.get(ENTITY_HOLDERS));
    let has_steps = plan
        .campaign
        .quests
        .content
        .triggers
        .iter()
        .any(|t| matches!(t.on, delvewright_dsl::TriggerOn::Step));
    let (judged_loot, judged_fills, containers) = crate::compiler::loot::split_owed_by_detail(
        &assembled.blocks,
        entity_holders,
        plan.blockout.as_ref(),
        &plan.loot,
        &plan.collect_fills,
    );
    s.line(containers.line());
    if !plan.loot.is_empty()
        || !plan.collect_fills.is_empty()
        || !plan.traps.is_empty()
        || has_steps
    {
        let blocks = &assembled.blocks;
        let available = crate::compiler::loot::container_anchors(
            blocks,
            entity_holders,
            &plan.anchors,
            &plan.loot,
            &plan.collect_fills,
        );
        crate::compiler::loot::check_loot_containers(
            blocks,
            entity_holders,
            &judged_loot,
            &available,
        )?;
        crate::compiler::loot::check_collect_containers(
            blocks,
            entity_holders,
            &judged_fills,
            &available,
        )?;
        crate::compiler::trap_trigger::check_trap_triggers(blocks, &plan.traps, &plan.anchors)?;
        let steps: Vec<crate::compiler::trap_trigger::StepCell<'_>> = plan
            .campaign
            .quests
            .content
            .triggers
            .iter()
            .filter(|t| matches!(t.on, delvewright_dsl::TriggerOn::Step))
            .filter_map(|t| {
                let anchor = t.at_anchor()?;
                Some(crate::compiler::trap_trigger::StepCell {
                    id: t.id.as_str(),
                    anchor,
                    cell: plan.point_any(anchor)?,
                })
            })
            .collect();
        crate::compiler::trap_trigger::check_step_triggers(blocks, &steps, &plan.anchors)?;
    }
    Ok(())
}

/// spec-0128 §8 (`DW1075`): every sign text names a sign the world has, and
/// every line fits its board in every language.
fn e_signs(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan();
    let (binding, proof) = crate::compiler::sign::check_signs(
        r.get(SIGN_BLOCKS),
        plan.blockout.as_ref(),
        &plan.signs,
        r.get(SIDECARS),
    );
    s.line(binding.line());
    proof?;
    Ok(())
}

/// The darkness check (`DW0210`, spec-0010) over the world the fixture pass
/// lit, its shortfalls (`DW0211`, `DW1042`) among the refusals.
fn e_relight(r: &Reads, s: &mut Sink) -> Verdict {
    let (binding, diagnostics) =
        crate::compiler::light::judge_final_darkness(r.plan_erased(), r.get(ASSEMBLED), r.get(LIT));
    s.line(binding.line());
    s.line(binding.cost.line());
    s.judged(crate::compiler::light::DW_DARK_UNMITIGATED, binding.judged);
    s.raise_all(&diagnostics);
    Ok(())
}

/// spec-0146 §7: the dispense binding, then a trap it could not resolve
/// (`DW1167`, `DW1166`).
fn e_dispense(r: &Reads, s: &mut Sink) -> Verdict {
    s.line(r.get(DISPENSE_BINDING).line());
    r.get(SHORTFALLS).refuse(s)
}

/// The holder census (spec-0105, spec-0111): `DW1018`, `DW1024`, a holder the
/// party cannot take from (`DW1037`, the stance pass's shortfall), and a
/// runtime edit that reaches a holder (`DW1038`). Keeps the census.
fn e_holder_census(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, assembled, entity_holders, owned) = (
        r.plan_erased(),
        r.get(ASSEMBLED),
        r.get(ENTITY_HOLDERS),
        r.get(HOLDERS),
    );
    let blocks = &assembled.blocks;
    let claims = crate::compiler::holders::claims_of(plan, blocks, entity_holders);
    let place = |cell: [i32; 3]| crate::compiler::holders::place_of(plan, cell);
    let census = crate::compiler::holders::census(
        blocks,
        entity_holders,
        &claims,
        &place,
        plan.campaign
            .quests
            .content
            .containers
            .as_ref()
            .and_then(|k| k.decoration_notice.as_ref()),
    )
    .deferring(plan.blockout.as_ref().map_or(&[][..], |b| &b.massed[..]));
    let (unsupported, unreachable) = *r.get(STANCE_COUNTS);
    let census = census.with_stance(unsupported, unreachable);
    s.line(census.line());
    census.check_declared(&crate::compiler::holders::anchors_by_cell(&plan.anchors))?;
    s.judged(
        crate::compiler::holders::DW_CONTAINERS_ARRANGED,
        census.rows.len(),
    );
    s.raise_err(census.check_arrangement());
    r.get(SHORTFALLS).refuse(s)?;
    let edits = crate::compiler::holders::check_runtime_edits(plan, owned)?;
    s.line(format!(
        "holder edits: {edits} runtime edit(s) examined against {} holder entit(y/ies), 0 \
         reaching a holder (DW1038).",
        owned.len()
    ));
    s.keep(CENSUS, census);
    Ok(())
}

/// spec-0119: a harmless body says what it is (`DW1055`).
fn e_body_answers(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan_erased();
    let (binding, verdict) = crate::compiler::bodies::check(plan, r.get(WORLD_UNSEATED));
    s.line(binding.line());
    s.line(crate::compiler::bodies::owed_use_line(plan.campaign));
    s.judged(crate::compiler::bodies::DW_BODY_SILENT, binding.bodies);
    s.raise_err(verdict);
    s.keep(BODY_ANSWERS, binding);
    Ok(())
}

/// spec-0080 §2.2: how much of each carried place's paint a standing eye
/// reads whole.
fn e_atmosphere_reach(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, world, biome_map) = (r.plan_erased(), r.get(WORLD_UNSEATED), r.get(BIOME_MAP));
    if biome_map.places().next().is_some() {
        let walk = world.body_region_rooted(&crate::compiler::edit::anchor_starts(plan));
        for p in biome_map.places() {
            let crate::compiler::horizon::PaintSource::Place { place, .. } = &p.source else {
                continue;
            };
            if let Some((whole, eyes, best, worst)) =
                crate::compiler::horizon::standing_reach(plan, biome_map, place, &p.biome, &walk)
            {
                s.line(format!(
                    "atmosphere reach: `{place}` — {whole} of {eyes} standing eye(s) read `{}` \
                     whole; the best reads {:.1}% of it, the worst {:.1}%",
                    p.biome,
                    best * 100.0,
                    worst * 100.0
                ));
            }
        }
    }
    Ok(())
}

/// spec-0148 §8.4: the frames of the solid bodies the content makes, as a
/// binding line. A body whose reach nothing bounds (`DW1149`) is underivable.
fn e_solid_bodies(r: &Reads, s: &mut Sink) -> Verdict {
    s.line(format!(
        "solid bodies made: {} frame cell(s) where a body the content makes may stand",
        r.get(FRAME_COUNT)
    ));
    Ok(())
}

/// spec-0082: the assemblies (`DW0936`–`DW0938`). Keeps the binding.
fn e_assemblies(r: &Reads, s: &mut Sink) -> Verdict {
    let binding = prove_assemblies(r.plan_erased(), r.get(WORLD), r.get(POPULATION))?;
    s.keep(ASSEMBLY_BINDING, binding);
    Ok(())
}

/// The stage-5 blockout battery (spec-0049 §5.3).
fn e_blockout(r: &Reads, s: &mut Sink) -> Verdict {
    let mut warnings = Vec::new();
    prove_blockout(r.plan_erased(), r.get(ASSEMBLED), &mut warnings)?;
    s.warn_all(warnings);
    Ok(())
}

/// The declaration proofs, `DW0360` first. Keeps the teleport gate's ledger.
fn e_declarations(r: &Reads, s: &mut Sink) -> Verdict {
    let mut warnings = Vec::new();
    let gate = prove_declarations(r.plan(), &mut warnings)?;
    s.warn_all(warnings);
    s.keep(TELEPORT_GATE, gate);
    Ok(())
}

/// spec-0101: the watchers (`DW0997`). Keeps the binding.
fn e_watchers(r: &Reads, s: &mut Sink) -> Verdict {
    let binding = prove_watchers(r.plan_erased(), r.get(POPULATION))?;
    s.keep(WATCH_BINDING, binding);
    Ok(())
}

/// The configurations the critical path arrives under (spec-0112 §3), kept
/// for the cutscene proof.
fn e_frame_worlds(r: &Reads, s: &mut Sink) -> Verdict {
    s.keep(
        FRAME_WORLDS,
        crate::compiler::view::review::frame_worlds(r.plan_erased(), r.get(WORLD)),
    );
    Ok(())
}

/// The exported path's layout (`Plan::exported_layout`), with each assembly's
/// witness steps: kept for every harness document that names a step.
fn e_layout(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan();
    let witnesses = crate::compiler::assembly::witness_steps(r.kept(ASSEMBLY_BINDING));
    let witness_counts: Vec<(String, usize)> = witnesses
        .iter()
        .map(|(id, ws)| (id.clone(), ws.len()))
        .collect();
    s.keep(
        LAYOUT,
        plan.exported_layout(&plan.critical_path, &witness_counts),
    );
    s.keep(WITNESSES, witnesses);
    Ok(())
}

/// `DW1047` (spec-0146): no signal changes a block; the ledger is written
/// beside the line.
fn e_signal(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, assembled) = (r.plan_erased(), r.get(ASSEMBLED));
    let extra = signal_writes(r.get(PAYLOADS), plan, assembled);
    if assembles_world(plan) {
        let (binding, refused) =
            crate::compiler::signal::check(plan, &assembled.blocks, r.get(PLACEMENTS), &extra);
        s.line(binding.line());
        let ledger = binding.to_json();
        s.put_json("validation/signal.json", &ledger);
        // Kept before the verdict: a refusal the bench turns into a report
        // goes on to the coverage, which reads this.
        s.keep(SIGNAL_LEDGER, Some(ledger));
        if let Some(f) = refused {
            return Err(f.into());
        }
    } else {
        s.keep(SIGNAL_LEDGER, None);
    }
    Ok(())
}

/// `DW1025`: a body that holds its facing faces every approach.
fn e_held_facing(r: &Reads, s: &mut Sink) -> Verdict {
    let (binding, findings) =
        crate::compiler::approach::check_held(r.plan_erased(), r.get(POPULATION), r.get(MOVES));
    s.line(binding.line());
    s.judged(
        crate::compiler::approach::DW_BACK_TO_THE_PARTY,
        binding.bodies,
    );
    s.raise_all(&findings);
    Ok(())
}

/// Every `spawn-wave` resolves a spawn position (`DW0310`).
fn e_wave_spawns(r: &Reads, _s: &mut Sink) -> Verdict {
    check_wave_spawns(r.plan())
}

/// spec-0110: what every cutscene shot frames, beside each assembly's
/// `view_range`.
fn e_shot_subjects(r: &Reads, s: &mut Sink) -> Verdict {
    if r.has_kept(SHOT_LEDGER) {
        s.put_json(
            "validation/shot-subjects.json",
            &r.kept(SHOT_LEDGER).to_json(r.get(ASSEMBLY_RANGES)),
        );
    }
    Ok(())
}

/// DW0863 (spec-0104 §4) and DW1137 (spec-0143): every act on a walked path
/// is announced or in sight, and each clue a main-line act states is
/// presented before the act.
fn e_acts_found(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, world) = (r.plan_erased(), r.get(WORLD));
    let none = BTreeMap::new();
    let takes = if r.has_kept(BRANCH_TAKES) {
        r.kept(BRANCH_TAKES)
    } else {
        &none
    };
    let walks = crate::compiler::acts::walks(plan, takes);
    let (acts, mut refusals) = crate::compiler::promise::check_acts_found(plan, world, &walks);
    s.line(acts.line());
    s.judged(crate::compiler::promise::DW_FIGHT_UNSIGNED, acts.acts);
    let (clues, clue_refusals) = crate::compiler::clue::check_presented(plan, world, &walks);
    s.line(clues.line());
    s.put_json("validation/clues.json", &clues.to_json());
    refusals.extend(clue_refusals);
    s.raise_all(&refusals);
    Ok(())
}

/// spec-0117 §6: the press proof the placed world decides.
fn e_press(r: &Reads, s: &mut Sink) -> Verdict {
    let assembled = r.get(ASSEMBLED);
    let (proof, verdict) = crate::compiler::pressable::check(
        r.plan_erased(),
        &assembled.blocks,
        &assembled.gate_seals,
    );
    s.line(proof.line());
    s.put_json("validation/press-proof.json", &proof.to_json());
    verdict?;
    Ok(())
}

/// `DW1002` over the load world, its refusal kept for the write arms; and
/// `DW1076`, every block of it reads as resting on what holds it, reported.
fn e_attached_load(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, world, assembled) = (r.plan_erased(), r.get(WORLD), r.get(ASSEMBLED));
    let picture = crate::compiler::view::beat::picture_base(plan, assembled, r.get(PLACEMENTS));
    let load = crate::compiler::view::beat::load_blocks(plan, world, &picture);
    let attached = crate::compiler::attached::judge_over(plan, &load);
    s.line(attached.line());
    s.keep(ATTACHED_REFUSAL, attached.refusal());
    let resting = crate::compiler::resting::judge(plan, &load);
    s.line(resting.line());
    s.warn_all(resting.warnings());
    Ok(())
}

/// spec-0102: a pulse declared in a campaign that assembles no world
/// (`DW1084`).
fn e_pulses_unheard(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan();
    s.line(r.get(PULSES).line());
    if let Some(p) = plan.campaign.quests.content.pulses.first() {
        return Err(BuildFailure::Diagnostic {
            code: crate::compiler::pulse::DW_PULSE_UNHEARD,
            message: format!(
                "pulse `{}` is declared in a campaign that assembles no world, so no \
                 cell of its box holds footing a body can stand in and its reach \
                 cannot be derived. Place the pieces its box covers, or delete the \
                 pulse.",
                p.id
            ),
        });
    }
    Ok(())
}

/// spec-0109 §5.1: what every biome a camera can stand in plays, what each
/// cutscene hears, what each `stop-sound` cuts.
fn e_music(r: &Reads, s: &mut Sink) -> Verdict {
    let empty = crate::compiler::nav::ProvenPaths::default();
    let path_legs = if r.has_kept(PATH_LEGS) {
        r.kept(PATH_LEGS)
    } else {
        &empty
    };
    let routes: &[crate::compiler::nav::LegRoute] = path_legs
        .iter()
        .find(|(slug, _, _)| slug == "critical-path")
        .map(|(_, _, r)| r.as_slice())
        .unwrap_or(&[]);
    let (music, verdict) =
        crate::compiler::music::measure(r.plan(), routes, r.get(MOVES), r.get(ACTOR_MOVES));
    s.line(music.line());
    verdict?;
    s.put_json("validation/music.json", &music.to_json());
    Ok(())
}

/// **The placements ledger** (spec-0112 §4), as emission wrote the lines back
/// from it.
fn e_placements_ledger(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, emitted) = (r.plan(), r.get(EMITTED));
    let ledger = &emitted.ledger;
    let unplaceable = ledger.unplaceable();
    s.line(format!(
        "placements ledger: {} row(s) over {} placing line(s) of the functions that \
         place outside the templates; {} body row(s) no frame's world can hold as written{}",
        ledger.rows.len(),
        emitted.placing_lines,
        unplaceable.len(),
        if unplaceable.is_empty() {
            String::new()
        } else {
            format!(
                " ({})",
                unplaceable
                    .iter()
                    .map(|r| format!("`{}` in `{}`", r.command(), r.function))
                    .collect::<Vec<_>>()
                    .join("; ")
            )
        }
    ));
    s.put_json("validation/placed.json", &ledger.to_json(plan));
    Ok(())
}

/// `DW1002`'s write arms over the final function list, refused with the load
/// world's arm in one refusal.
fn e_attached_writes(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan();
    let mut refusals: Vec<String> = r.kept(ATTACHED_REFUSAL).iter().cloned().collect();
    if assembles_world(plan) {
        let writes = crate::compiler::attached::judge_writes(
            plan,
            r.get(STRUCTURES),
            &r.get(EMITTED).functions,
            r.get(NAMED_OUTSIDE),
        );
        s.line(writes.sequence.line());
        s.line(writes.by_chunk.line());
        s.line(writes.runtime.line());
        refusals.extend(writes.sequence.refusal());
        refusals.extend(writes.runtime.refusal());
        s.keep(
            LAY_BACK,
            writes.lay_back(
                plan,
                &crate::compiler::handback::functions(&plan.namespace, r.player()),
            ),
        );
    }
    if !refusals.is_empty() {
        return Err(BuildFailure::Diagnostic {
            code: crate::compiler::attached::DW_BLOCK_DROPPED,
            message: refusals.join("\n"),
        });
    }
    Ok(())
}

/// `DW0852` over the final function list; the ledger is unconditional.
fn e_stealth_judge(r: &Reads, s: &mut Sink) -> Verdict {
    let audit = audit_stealth_judges(&r.get(EMITTED).functions, r.plan().stealth_beats.len());
    if let Some((code, message)) = audit.finding() {
        return Err(BuildFailure::Diagnostic { code, message });
    }
    s.put_json("validation/stealth-judge.json", &audit.ledger());
    Ok(())
}

/// spec-0154: every followed objective the compass has nothing to point at
/// for, listed and never refused.
fn e_compass_targets(r: &Reads, s: &mut Sink) -> Verdict {
    s.line(r.get(GUIDE).targets_line());
    Ok(())
}

/// The PackTest suite (spec-0003), the party-division binding (spec-0018)
/// and the absent-member templates (spec-0141 §5).
fn e_packtest(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan();
    let chrome = delvewright_dsl::Chrome::for_build(
        plan.campaign.world.campaign_id.as_str(),
        r.get(LANGUAGE_FACT).as_deref(),
    );
    let containers: BTreeMap<[i32; 3], String> = r
        .kept(CENSUS)
        .rows
        .iter()
        .filter(|row| row.is_container())
        .map(|row| (row.cell, row.block.clone()))
        .collect();
    let none = crate::compiler::nav::ProvenPaths::default();
    let paths: &[crate::compiler::nav::ProvenPath] = if r.has_kept(PATH_LEGS) {
        r.kept(PATH_LEGS)
    } else {
        &none
    };
    let skipped = s.whole(r.player(), |out| {
        packtest::emit_packtest(
            plan,
            out,
            r.get(MOVES),
            r.get(ACTOR_MOVES),
            &WaveGeometry {
                placements: r.get(WAVES),
                lanes: r.get(LANES),
                rings: r.get(RINGS),
            },
            r.get(PAYLOADS),
            &packtest::Proved {
                asm_locks: r.get(LOCKS),
                watch_binding: r.kept(WATCH_BINDING),
                containers: &containers,
                holders: r.get(HOLDERS),
                guide: r.get(GUIDE),
                chrome: &chrome,
                dispense: r.get(DISPENSE),
                paths,
            },
        )
    });
    s.keep(
        SKIPPED,
        skipped
            .into_iter()
            .map(|sk| (sk.template, sk.unleaned))
            .collect(),
    );
    let (party, absent) = s.whole(r.player(), |out| {
        (
            packtest::party_binding(plan, out),
            packtest::absent_binding(plan, out),
        )
    });
    s.line(party.line());
    s.put_json("validation/party-division.json", &party.to_json());
    s.line(absent.line());
    Ok(())
}

/// spec-0147 §5.3: what a click meets first, asked of every press a walked
/// path performs. A measurement; it refuses nothing.
fn e_click_agreement(r: &Reads, s: &mut Sink) -> Verdict {
    let empty = crate::compiler::nav::ProvenPaths::default();
    let path_legs = if r.has_kept(PATH_LEGS) {
        r.kept(PATH_LEGS)
    } else {
        &empty
    };
    s.line(crate::compiler::click::agreement(r.plan_erased(), r.get(WORLD), path_legs).line());
    Ok(())
}

/// The critical path (`critical-path.json`), the assemblies' and watchers'
/// records and the body answers.
fn e_critical_path(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, world, assembled) = (r.plan_erased(), r.get(WORLD), r.get(ASSEMBLED));
    let (m, am) = (r.get(MOVES), r.get(ACTOR_MOVES));
    let empty = crate::compiler::nav::ProvenPaths::default();
    let path_legs = if r.has_kept(PATH_LEGS) {
        r.kept(PATH_LEGS)
    } else {
        &empty
    };
    let exported_routes: &[crate::compiler::nav::LegRoute] = path_legs
        .iter()
        .find(|(slug, _, _)| slug == "critical-path")
        .map(|(_, _, r)| r.as_slice())
        .unwrap_or(&[]);
    let layout = r.kept(LAYOUT);
    let witnesses = r.kept(WITNESSES);
    let (mut cp, perform_binding) = emit_critical_path(
        plan,
        m,
        am,
        exported_routes,
        layout,
        witnesses,
        world,
        &assembled.blocks,
    )?;
    // spec-0111 §5.4: a collect that takes from a frame or a stand says how.
    let hints = holder_steps(r.get(HOLDERS), r.get(HOLDER_STANCES));
    annotate_holder_steps(&mut cp, &hints);
    let no_cells = BTreeMap::new();
    let census_cells = if r.has_kept(CENSUS_CELLS) {
        r.kept(CENSUS_CELLS)
    } else {
        &no_cells
    };
    census::annotate_census_cells(&mut cp, census_cells);
    let mut b = r.kept(ASSEMBLY_BINDING).clone();
    let laid = layout.witnessed();
    b.witnessed = witnesses
        .iter()
        .map(|(id, _)| id.clone())
        .filter(|id| laid.contains(id))
        .collect();
    if b.declared > 0 {
        s.put_json("validation/assembly.json", &b.to_json());
    }
    let mut watch_binding = r.kept(WATCH_BINDING).clone();
    watch_binding.attach_walks(m, am);
    if watch_binding.watchers() > 0 {
        if let Some(obj) = cp.as_object_mut() {
            obj.insert(
                "watchers".to_string(),
                Value::Array(watch_binding.watcher_rows()),
            );
        }
        s.put_json("validation/watchers.json", &watch_binding.to_json());
    }
    s.put_json("critical-path.json", &cp);
    let body_answers = r.kept(BODY_ANSWERS);
    if body_answers.bodies > 0 {
        s.put_json("validation/body-answers.json", &body_answers.to_json());
    }
    s.keep(HOLDER_STEP_HINTS, hints);
    s.keep(PERFORM_BINDING, perform_binding);
    s.keep(ATTACHED_WATCH, watch_binding);
    Ok(())
}

/// The visual tier's render plan (spec-0003 / spec-0007), every camera's eye
/// proven clear (`DW0724`) in a world of the critical path's own
/// configurations, and the review worlds (spec-0112 §5); the served view
/// distance line (spec-0091).
///
/// It reads the plan with its dialogue unspoken: the reviewer's words are the
/// campaign's names, hints and titles, never a line of dialogue; and of what
/// emission wrote, the placements ledger alone (spec-0151 §10.8).
fn e_render_plan(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, world, assembled, whole) = (
        r.plan_unspoken(),
        r.get(WORLD),
        r.get(ASSEMBLED),
        r.get(WHOLE),
    );
    let placements = r.get(PLACEMENTS);
    // The shots were made over the plan with its words erased; their
    // descriptions are worded here, over the critical path's routes.
    let mut pov_shots = if r.has_kept(POV_SHOTS) {
        r.kept(POV_SHOTS).clone()
    } else {
        Vec::new()
    };
    if !pov_shots.is_empty() {
        let routes = r
            .kept(PATH_LEGS)
            .iter()
            .find(|(slug, _, _)| slug == "critical-path")
            .map_or(&[][..], |(_, _, routes)| routes.as_slice());
        crate::compiler::render_plan::word_pov_shots(plan, routes, &mut pov_shots);
    }
    let pov_shots = &pov_shots;
    let no_proof = crate::compiler::nav::CutsceneProof::default();
    let cutscene_proof = if r.has_kept(CUTSCENE_PROOF) {
        r.kept(CUTSCENE_PROOF)
    } else {
        &no_proof
    };
    let ledger = r.get(PLACED);
    let pov_legs: Vec<(usize, usize)> = pov_shots.iter().map(|p| (p.from_step, p.step)).collect();
    let frame_worlds =
        crate::compiler::view::review::frame_worlds_with(plan, world, Some(ledger), &pov_legs);
    // The worlds a reviewer looks at hold the whole world, the ground past the
    // judged columns included.
    let picture = crate::compiler::view::beat::picture_base(
        plan,
        if std::ptr::eq(whole, assembled) {
            assembled
        } else {
            whole
        },
        placements,
    );
    crate::compiler::notes::mark("render plan: start");
    let (render_plan_doc, camera_warnings) = crate::compiler::render_plan::render_plan(
        plan,
        r.get(PREFABS),
        pov_shots,
        &cutscene_proof.frames,
        world,
        &frame_worlds,
        &picture,
    )?;
    s.warn_all(camera_warnings);
    s.put_json("render-plan.json", &render_plan_doc);
    crate::compiler::notes::mark("review worlds: start");
    if *r.get(REVIEW) == Review::Written {
        let maker = crate::compiler::view::review::WorldMaker::new(
            plan,
            whole,
            &picture,
            r.get(STRUCTURES),
        );
        let mut proving = BuildOutput::new();
        let review = crate::compiler::view::review::write_review(
            plan,
            &picture,
            &maker,
            crate::compiler::view::review::ReviewOf {
                frames: &frame_worlds,
                ledger,
                cutscenes: cutscene_proof,
            },
            &render_plan_doc,
            &mut proving,
        );
        for (k, v) in proving {
            s.put(k, v);
        }
        for line in &review.lines {
            s.line(line);
        }
    }
    s.line(
        crate::compiler::served::Binding {
            chunks: delvewright_dsl::viewdistance::chunks(plan.campaign),
            declared: plan.campaign.world.content.view_distance.is_some(),
            cutscene_shots: cutscene_proof.judged,
        }
        .line(),
    );
    Ok(())
}

/// A template that takes every body runs alone (`crate::compiler::solo`).
fn e_solo(r: &Reads, s: &mut Sink) -> Verdict {
    let ns = &r.plan().namespace;
    let solo = s.whole(r.player(), |out| crate::compiler::solo::isolate(ns, out));
    s.line(solo.line());
    s.put_json("validation/packtest-solo.json", &solo.to_json());
    Ok(())
}

/// A template hands back the world it found and leaves nothing of its drive
/// scheduled (`crate::compiler::handback`).
fn e_handback(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan();
    let props: Vec<_> = crate::compiler::pressable::props(plan)
        .into_iter()
        .map(|(_, p)| p)
        .collect();
    let none = BTreeMap::new();
    let lay_back = if r.has_kept(LAY_BACK) {
        r.kept(LAY_BACK)
    } else {
        &none
    };
    let handback = s.whole(r.player(), |out| {
        crate::compiler::handback::hand_back(&plan.namespace, &props, lay_back, out)
    });
    s.line(handback.line());
    s.put_json("validation/packtest-handback.json", &handback.to_json());
    Ok(())
}

/// A template lays the world containers it reads
/// (`crate::compiler::owncells`).
fn e_own_cells(r: &Reads, s: &mut Sink) -> Verdict {
    // The templates' own cells are read off the proving tree alone, and of
    // the world only its containers (spec-0151 §10.8).
    let (ns, containers) = (&r.plan_erased().namespace, r.get(CONTAINER_BLOCKS));
    let own_cells = s.whole(&BuildOutput::new(), |out| {
        crate::compiler::owncells::lay_containers(ns, containers, out)
    });
    s.line(own_cells.line());
    s.put_json("validation/packtest-own-cells.json", &own_cells.to_json());
    Ok(())
}

/// A template's dummy enters as a new player (`crate::compiler::freshbody`).
fn e_fresh_bodies(r: &Reads, s: &mut Sink) -> Verdict {
    let ns = &r.plan().namespace;
    let fresh = s.whole(r.player(), |out| {
        crate::compiler::freshbody::fresh_bodies(ns, out)
    });
    s.line(fresh.line());
    s.put_json("validation/packtest-fresh.json", &fresh.to_json());
    Ok(())
}

/// A template owns every gate it drives through
/// (`crate::compiler::batchstate::own_gates`).
fn e_own_gates(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan();
    let own = s.whole(r.player(), |out| {
        crate::compiler::batchstate::own_gates(&plan.namespace, out, &packtest::start_ledger(plan))
    });
    s.line(own.line());
    s.put_json("validation/packtest-own-gates.json", &own.to_json());
    Ok(())
}

/// **A campaign's own content** (spec-0144 §2), judged as shipped: every
/// refusal of the ship (`DW1150` among them), and `validation/content.json`.
/// The authored files emission wrote are taken back out and shipped again
/// over the tree as the emitter left it, so the judgement reads what the
/// ship always read.
fn e_content(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, inputs, emitted) = (r.plan(), r.get(INPUTS), r.get(EMITTED));
    let mut tree: BuildOutput = r.player().clone();
    for at in &emitted.authored_written {
        tree.remove(at);
    }
    tree.extend(s.proving().iter().map(|(k, v)| (k.clone(), v.clone())));
    crate::compiler::authored::content::ship(plan, inputs, &mut tree)?;
    for at in &emitted.authored_written {
        let shipped = tree.get(at);
        assert!(
            shipped == r.player().get(at),
            "the ship wrote `{at}` with bytes emission did not (ADR-0040 §1)"
        );
    }
    let authored = Authored::of(&tree);
    if let Some(ledger) = tree.remove(crate::compiler::authored::content::LEDGER) {
        s.put(
            crate::compiler::authored::content::LEDGER.to_string(),
            ledger,
        );
    }
    s.keep(AUTHORED, authored);
    Ok(())
}

/// spec-0145 §10: what the conditions bound, and `validation/conditions.json`.
fn e_conditions(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan();
    let entry_judged = r.get(ENTRY_JUDGED);
    let reads = crate::compiler::authored::content::score_reads(
        &crate::compiler::authored::content::from_inputs(r.get(INPUTS)),
    );
    let mut b =
        crate::compiler::condition::binding(plan.campaign, &reads).with_entries(entry_judged);
    b.skipped = Some(r.kept(SKIPPED).clone());
    s.line(b.line());
    s.put_json(
        crate::compiler::condition::LEDGER,
        &crate::compiler::condition::ledger(plan.campaign, &b, entry_judged),
    );
    Ok(())
}

/// The population each engine tag's fork is measured at, as the build
/// declares it.
fn e_populations(r: &Reads, s: &mut Sink) -> Verdict {
    s.put_json(
        crate::compiler::chain::POPULATION_LEDGER,
        &actor::tag_populations(r.plan()),
    );
    Ok(())
}

/// **The PackTest pack states its own quota** (spec-0151 §2): measured over
/// both packs, in a `load` of its own that runs after the delve's. The pack
/// is read here, once (spec-0152 §9), composed with the player tree's packs
/// as emission read them, and its read kept for every later measure.
fn e_packtest_quota(r: &Reads, s: &mut Sink) -> Verdict {
    use crate::compiler::chain::{self, ChainLedger, PACKTEST_PACK, PackRead};
    let ns = r.plan().namespace.clone();
    let player = r.get(PLAYER_CHAINS);
    let proving = s.proving();
    let declared = chain::ledger_declared(proving);
    let ships = proving.contains_key(&format!("{PACKTEST_PACK}pack.mcmeta"));
    let mut pack: BuildOutput = proving
        .range(PACKTEST_PACK.to_string()..)
        .take_while(|(k, _)| k.starts_with(PACKTEST_PACK))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let mut read = chain::roots(&pack)
        .contains(PACKTEST_PACK)
        .then(|| PackRead::of(&pack, PACKTEST_PACK, &declared));
    if ships {
        let before = pack.clone();
        chain::state_quota(
            &player.iter().collect::<Vec<_>>(),
            &mut read,
            &mut pack,
            PACKTEST_PACK,
            &ns,
            chain::PACKTEST_QUOTA_FN,
            &declared,
            ChainLedger::need,
        );
        for (k, v) in pack {
            if before.get(&k) != Some(&v) {
                s.put(k, v);
            }
        }
    }
    s.keep(PACKTEST_CHAINS, read);
    Ok(())
}

/// The checks read off the finished tree (`crate::compiler::finished`). The
/// chain measure (`DW0984`) is composed from the reads of the tree's packs
/// (spec-0152 §9), which are every pack the tree ships.
fn e_finished_tree(r: &Reads, s: &mut Sink) -> Verdict {
    use crate::compiler::chain;
    let (plan, tree, inputs, holders) = (r.plan(), r.get(TREE), r.get(INPUTS), r.get(HOLDERS));
    let authored = r.kept(AUTHORED);
    let reads: Vec<&chain::PackRead> = r
        .get(PLAYER_CHAINS)
        .iter()
        .chain(r.kept(PACKTEST_CHAINS).as_ref())
        .collect();
    let mut warnings = Vec::new();
    s.whole(r.player(), |out| {
        let read: BTreeSet<String> = reads.iter().map(|p| p.root.clone()).collect();
        assert_eq!(
            read,
            chain::roots(out),
            "the chain measure's reads are not of every pack the finished tree ships"
        );
        let chains = chain::measure_reads(&reads, &chain::ledger_declared(out));
        check_finished_tree(
            plan,
            tree,
            inputs,
            out,
            &mut warnings,
            holders,
            authored,
            chains,
        )
    })?;
    s.warn_all(warnings);
    Ok(())
}

/// spec-0097: the ledger of the sheets a model's boxes judged, over the bytes
/// the pack bakes. It judges nothing: the one judgement of a sheet is
/// `document/skins` and `document/textures`, which every build runs before
/// emission over the same bytes (`delvec build`'s validation stage), so a
/// refusal raised here as well would be the same finding twice — two rows of
/// the craft report for one sheet.
fn e_sheets(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan();
    let mut sheets = crate::compiler::skinparts::Binding::default();
    let _ = crate::compiler::skinparts::check_skins(plan.campaign, r.get(SKINS), &mut sheets);
    crate::compiler::skinparts::count_texture_rows(
        plan.campaign,
        &r.get(RESOURCE).textures,
        &[],
        &mut sheets,
    );
    s.judged(
        crate::compiler::skinparts::DW_SKIN_UNSAMPLED,
        sheets.skins_judged,
    );
    s.judged(
        crate::compiler::skinparts::DW_SKIN_UNSEEN,
        sheets.skins_judged,
    );
    s.put_json("validation/sheet-gate.json", &sheets.to_json());
    Ok(())
}

/// spec-0025 / spec-0108 §6.1: the branch plan and chronicles, the endings
/// ledger, and every ending a world reaches owing its template.
fn e_branch_artifacts(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan();
    for (k, v) in crate::compiler::branch::artifacts(plan.campaign) {
        s.put(k, v);
    }
    s.put("validation/endings.json".to_string(), endings_ledger(plan));
    let unproven = packtest::ending::unproven_endings(plan);
    if !unproven.is_empty() {
        return Err(BuildFailure::Diagnostic {
            code: plan::DW_BUILD,
            message: format!(
                "internal invariant violation: {} ending world(s) fire an observable aftermath \
                 and got no `ending_<slug>_<k>` PackTest: {}. The template generator does not \
                 drive this scene's root. This is a compiler bug; stop and escalate",
                unproven.len(),
                unproven.join("; ")
            ),
        });
    }
    Ok(())
}

/// Each reachable story world's executable path, every limit measured
/// against the walk the critical path proves (spec-0133 §6), and each
/// branch's waypoints.
fn e_branch_paths(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, world, assembled) = (r.plan_erased(), r.get(WORLD), r.get(ASSEMBLED));
    let (m, am) = (r.get(MOVES), r.get(ACTOR_MOVES));
    let empty = crate::compiler::nav::ProvenPaths::default();
    let path_legs = if r.has_kept(PATH_LEGS) {
        r.kept(PATH_LEGS)
    } else {
        &empty
    };
    let no_takes = BTreeMap::new();
    let branch_takes = if r.has_kept(BRANCH_TAKES) {
        r.kept(BRANCH_TAKES)
    } else {
        &no_takes
    };
    let exported_routes: &[crate::compiler::nav::LegRoute] = path_legs
        .iter()
        .find(|(slug, _, _)| slug == "critical-path")
        .map(|(_, _, r)| r.as_slice())
        .unwrap_or(&[]);
    let hints = r.kept(HOLDER_STEP_HINTS);
    let no_cells = BTreeMap::new();
    let census_cells = if r.has_kept(CENSUS_CELLS) {
        r.kept(CENSUS_CELLS)
    } else {
        &no_cells
    };
    let watch_binding = r.kept(ATTACHED_WATCH);
    let mut perform_binding = r.kept(PERFORM_BINDING).clone();
    let authored = r.kept(AUTHORED);
    let player_paths = r.get(PLAYER_PATHS);
    let (mut limit_binding, limit_verdict) =
        crate::compiler::nav::judge_limits(plan, exported_routes);
    let mut expired_in_paths: BTreeSet<String> = BTreeSet::new();
    for (slug, mut path, b) in branch_paths(
        plan,
        m,
        am,
        branch_takes,
        path_legs,
        world,
        &assembled.blocks,
    )? {
        perform_binding.add(&b);
        annotate_holder_steps(&mut path, hints);
        census::annotate_census_cells(&mut path, census_cells);
        for e in path["steps"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|st| st["action"] == "perform" && st["of"]["verb"] == "expire")
        {
            // Format 23: a lapse is a `perform` step whose oracle is the
            // objective's expiry within its window (spec-0150 §3.1).
            let lapse = &e["passes"][0];
            limit_binding.wait_ticks += lapse["within"].as_u64().unwrap_or(0);
            if let Some(o) = lapse["expired"].as_str() {
                expired_in_paths.insert(o.to_string());
            }
            limit_binding.expiry_worlds += 1;
        }
        // spec-0108 §6.5: a mock runs exactly the engine's own function for its
        // act's bundle — one this datapack ships, or the build is wrong.
        for mk in path["steps"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|st| st["action"] == "mock")
        {
            let f = mk["function"].as_str().unwrap_or("");
            let file = f
                .split_once(':')
                .map(|(ns, name)| format!("datapack/data/{ns}/function/{name}.mcfunction"));
            if !file.is_some_and(|k| {
                player_paths.contains(&k)
                    && crate::compiler::finished::MOCK_TARGET.judges(authored, &k)
            }) {
                return Err(BuildFailure::Diagnostic {
                    code: plan::DW_BUILD,
                    message: format!(
                        "internal invariant violation: {slug}'s mock of `{}` runs `{f}`, which \
                         this datapack does not ship — the act's bundle function and the mock \
                         disagree on its name. This is a compiler bug; stop and escalate",
                        mk["act"].as_str().unwrap_or("?")
                    ),
                });
            }
        }
        if watch_binding.watchers() > 0
            && let Some(obj) = path.as_object_mut()
        {
            obj.insert(
                "watchers".to_string(),
                Value::Array(watch_binding.watcher_rows()),
            );
        }
        s.put_json(
            &format!("validation/{}.json", world_file(&slug, "path")),
            &path,
        );
    }
    limit_binding.unproven = limit_binding
        .rows
        .iter()
        .map(|row| row.objective.clone())
        .filter(|o| !expired_in_paths.contains(o))
        .collect();
    s.line(limit_binding.line());
    if !limit_binding.rows.is_empty() {
        s.put_json("validation/limit.json", &limit_binding.to_json());
    }
    limit_verdict?;
    if r.has_kept(BRANCH_WAYPOINTS) {
        for (slug, wp) in r.kept(BRANCH_WAYPOINTS) {
            s.put_json(
                &format!("validation/{}.json", world_file(slug, "waypoints")),
                wp,
            );
        }
    }
    s.keep(PERFORM_BINDING_ALL, perform_binding);
    Ok(())
}

/// The binding ledgers every proof above judged with, written beside the
/// verdicts (playtest-methodology.md rule 1).
fn e_ledgers(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan();
    if let Some(er) = r.get(EDIT_REPLAY) {
        s.put_json(
            "validation/placement-gate.json",
            &crate::compiler::edit::placement_gate_json(&er.placements),
        );
    }
    s.put_json(
        "validation/piece-mating.json",
        &plan.face_binding.to_json(
            crate::compiler::faces::placed_pieces(&plan.areas),
            plan.campaign.site_plan.is_some(),
        ),
    );
    // The census was taken over the plan with its words erased; the words of
    // its notice are the campaign's.
    let mut census = r.kept(CENSUS).clone();
    census.notice = plan
        .campaign
        .quests
        .content
        .containers
        .as_ref()
        .and_then(|k| k.decoration_notice.clone());
    s.put_json("validation/holders.json", &census.to_json());
    if let Some(b) = &plan.blockout {
        s.put_json(
            "validation/blockout.json",
            &json!({
                "line": b.binding.line(),
                "boxes": b.binding.boxes,
                "detailed": b.binding.detailed,
                "massed": b.massed,
            }),
        );
    }
    if let Some(gate) = &plan.way_gate {
        s.put_json("validation/ways.json", &gate.to_json());
    }
    let teleport_gate = r.kept(TELEPORT_GATE);
    if teleport_gate.declared > 0 {
        let mut gate = teleport_gate.clone();
        gate.packtests = teleport_fns(plan).len();
        gate.legs_carried = if r.has_kept(LEGS_CARRIED) {
            *r.kept(LEGS_CARRIED)
        } else {
            0
        };
        gate.party_seats = *r.get(PARTY_SEAT_COUNT);
        s.put_json("validation/teleport-gate.json", &gate.to_json());
    }
    if r.has_kept(LETHAL_GATE) {
        let mut gate = r.kept(LETHAL_GATE).clone();
        gate.packtests = s.whole(r.player(), |out| {
            packtest::emitted_lethal_templates(plan, out)
        });
        s.put_json("validation/lethal-gate.json", &gate.to_json());
    }
    let pulses = r.get(PULSES);
    if pulses.declared > 0 {
        s.put_json("validation/pulses.json", &pulses.to_json());
    }
    let acts = plan
        .act_binding
        .clone()
        .unwrap_or_else(|| crate::compiler::telling::check_acts(plan.campaign).1);
    s.put_json("validation/act-gate.json", &acts.to_json());
    {
        let table = delvewright_dsl::metrics::Metrics::table();
        let mut reads = delvewright_dsl::metrics::Reads::new();
        let mut ledger = delvewright_dsl::ActivityCensus::of(plan.campaign, &table, &mut reads)
            .map(|c| c.to_json())
            .unwrap_or_else(|| json!({"examined": 0, "unbound": true, "reason": "the metrics table prices no act"}));
        ledger["declared"] = delvewright_dsl::quest::check::check_activity(plan.campaign)
            .1
            .to_json();
        s.put_json("validation/activity-census.json", &ledger);
    }
    s.put_json("validation/cues.json", &cue_ledger(plan));
    if let Some(j) = guidance::journal_ledger(plan, r.get(GUIDE)) {
        s.put_json("validation/journal-starts.json", &j);
    }
    if let Some(j) = guidance::journal_records_ledger(plan) {
        s.put_json("validation/journal-records.json", &j);
    }
    {
        let map = crate::compiler::horizon::biome_map(plan);
        let places: Vec<Value> = map
            .places()
            .filter_map(|p| match &p.source {
                crate::compiler::horizon::PaintSource::Place { place, atmosphere } => Some(json!({
                    "place": place,
                    "atmosphere": atmosphere,
                    "biome": p.biome,
                    "precipitates": p.precipitates,
                    "cells": [p.cells.0, p.cells.1],
                })),
                crate::compiler::horizon::PaintSource::Band => None,
            })
            .collect();
        if !places.is_empty() {
            s.put_json(
                "validation/biome-map.json",
                &json!({ "ground": map.ground.id, "places": places }),
            );
        }
    }
    {
        let (_, binding, findings) =
            crate::compiler::design::check(plan.campaign, &plan.design_files);
        s.put_json(
            "validation/design-record.json",
            &crate::compiler::design::record(&binding, &findings),
        );
    }
    Ok(())
}

/// **The signal model covers what the emitter lays** (spec-0146 §4).
///
/// It reads the ledger `build/signal` kept, the lines of the player tree that
/// lay a block ([`SPACE_LINES`]) and the files the campaign's `content/`
/// shipped, never the bytes of either tree: a word or a line that lays no
/// block moves none of them (spec-0151 §10.8).
fn e_signal_coverage(r: &Reads, s: &mut Sink) -> Verdict {
    let (plan, assembled) = (r.plan_erased(), r.get(ASSEMBLED));
    let mut coverage = None;
    if let Some(ledger) = r.kept(SIGNAL_LEDGER) {
        let mut ledger = ledger.clone();
        let extra = signal_writes(r.get(PAYLOADS), plan, assembled);
        let model = crate::compiler::signal::model_writes(
            plan,
            &assembled.blocks,
            r.get(PLACEMENTS),
            &extra,
        );
        let cov = crate::compiler::signal::coverage_of(
            r.get(SPACE_LINES),
            r.get(TREE),
            &assembled.blocks,
            &model,
            r.kept(AUTHORED),
        )
        .with_frames(&plan.authored.declared);
        s.line(cov.line());
        ledger["emitted"] = cov.to_json();
        s.put_json("validation/signal.json", &ledger);
        coverage = Some(cov);
    }
    s.keep(SIGNAL_COVERAGE, coverage);
    Ok(())
}

/// spec-0148 §13: what the campaign's own lines write, counted.
fn e_world_writes(r: &Reads, s: &mut Sink) -> Verdict {
    let plan = r.plan();
    let three = crate::compiler::authored::content::three_facts(
        plan.campaign,
        &crate::compiler::authored::content::from_inputs(r.get(INPUTS)),
    );
    let mut b = crate::compiler::authored::ledger::binding(
        plan,
        &plan.authored,
        r.kept(SIGNAL_COVERAGE).as_ref(),
        &three,
    );
    b.entries = crate::compiler::entry::counts(plan, r.get(ENTRY_JUDGED));
    s.line(b.line());
    s.put_json(crate::compiler::authored::ledger::LEDGER, &b.to_json());
    Ok(())
}

/// spec-0147 §6 to §9: the premises, named and counted, and each `play`
/// step written into its slot — the plays' record, which reads the exported
/// paths the proving tree holds and no world (spec-0152 §9). Each premise's
/// hash is kept for the trial packs.
fn e_play_record(r: &Reads, s: &mut Sink) -> Verdict {
    use crate::compiler::play::record;
    let plan = r.plan();
    let no_plays = Vec::new();
    let plays = if r.has_kept(PLAYS) {
        r.kept(PLAYS)
    } else {
        &no_plays
    };
    let no_supplies = Vec::new();
    let play_supplies = if r.has_kept(PLAY_SUPPLIES) {
        r.kept(PLAY_SUPPLIES)
    } else {
        &no_supplies
    };
    let mut perform_binding = r.kept(PERFORM_BINDING_ALL).clone();
    let content = s
        .proving()
        .get(crate::compiler::authored::content::LEDGER)
        .and_then(|b| serde_json::from_slice::<Value>(b).ok())
        .map(|v| record::content_member(&v))
        .unwrap_or_else(|| record::content_member(&Value::Null));
    let built = record::Built::of(plan.campaign, plays, play_supplies);
    let (doc, hashes) = record::ledger(plan.campaign, &built, plays, play_supplies, &content);
    s.put_json(record::LEDGER, &doc);
    let slugs: BTreeSet<&str> = plays.iter().map(|p| p.path.as_str()).collect();
    let file_of = |slug: &str| -> String {
        if slug == "critical-path" {
            "critical-path.json".to_string()
        } else {
            format!("validation/{}.json", world_file(slug, "path"))
        }
    };
    let mut files: BTreeMap<String, Option<&str>> = s
        .proving()
        .iter()
        .filter(|(k, b)| {
            k.ends_with(".json")
                && b.windows(record::SLOT.len())
                    .any(|w| w == record::SLOT.as_bytes())
        })
        .map(|(k, _)| (k.clone(), None))
        .collect();
    for slug in &slugs {
        files.insert(file_of(slug), Some(slug));
    }
    for (file, slug) in files {
        let Some(mut path) = s
            .proving()
            .get(&file)
            .and_then(|b| serde_json::from_slice::<Value>(b).ok())
        else {
            return Err(BuildFailure::Diagnostic {
                code: plan::DW_BUILD,
                message: format!(
                    "internal invariant violation: a play is performed on `{}`, and the \
                     build wrote no `{file}` for it. This is a compiler bug; stop and \
                     escalate",
                    slug.unwrap_or("?")
                ),
            });
        };
        let rows: BTreeMap<usize, Value> = plays
            .iter()
            .filter(|p| Some(p.path.as_str()) == slug)
            .map(|p| (p.at, record::step_json(plan, p, &hashes[&p.play])))
            .collect();
        for row in rows.values() {
            perform_binding.plays += 1;
            for st in row["steps"].as_array().into_iter().flatten() {
                if let Some((_, k, _)) = delvewright_dsl::play::STEP_KINDS
                    .iter()
                    .find(|(_, t, _)| Some(*t) == st["do"].as_str())
                {
                    *perform_binding.inputs.entry(k).or_default() += 1;
                }
            }
        }
        record::fill(&mut path, &rows).map_err(|why| BuildFailure::Diagnostic {
            code: plan::DW_BUILD,
            message: format!(
                "internal invariant violation in `{file}`: {why}. The exported layout and \
                 the play proof disagree on where a play is performed. This is a compiler \
                 bug; stop and escalate"
            ),
        })?;
        s.put_json(&file, &path);
    }
    s.line(perform_binding.line());
    s.line(perform_binding.whens.line());
    s.line(perform_binding.given.line());
    s.keep(PREMISES, hashes);
    Ok(())
}

/// spec-0149 §3, §8: a trial pack per play, and the plan; every helper's
/// chain measured over the tree with the packs beside it (`DW0984`). It reads
/// the plan with its dialogue unspoken, the world, the premises
/// `tree/play-record` kept and the chain measure's reads of the tree's packs,
/// and no byte of the player tree or the proving tree (spec-0152 §9): an edit
/// to a line of dialogue does not run it.
fn e_plays(r: &Reads, s: &mut Sink) -> Verdict {
    use crate::compiler::chain::{self, PackRead, Populations};
    use crate::compiler::play::record;
    use crate::compiler::trial::pack;
    let (plan, assembled, world) = (r.plan_unspoken(), r.get(ASSEMBLED), r.get(WORLD));
    let (m, am) = (r.get(MOVES), r.get(ACTOR_MOVES));
    let no_plays = Vec::new();
    let plays = if r.has_kept(PLAYS) {
        r.kept(PLAYS)
    } else {
        &no_plays
    };
    let no_supplies = Vec::new();
    let play_supplies = if r.has_kept(PLAY_SUPPLIES) {
        r.kept(PLAY_SUPPLIES)
    } else {
        &no_supplies
    };
    let empty = crate::compiler::nav::ProvenPaths::default();
    let path_legs = if r.has_kept(PATH_LEGS) {
        r.kept(PATH_LEGS)
    } else {
        &empty
    };
    let hashes = r.kept(PREMISES);
    let authored = r.kept(AUTHORED);
    let player = r.get(PLAYER_CHAINS);
    let packtest = r.kept(PACKTEST_CHAINS);
    let built = record::Built::of(plan.campaign, plays, play_supplies);
    let paths: Vec<(String, Vec<plan::Step>)> = path_legs
        .iter()
        .map(|(slug, steps, _)| (slug.clone(), steps.clone()))
        .collect();
    let block_at = |c: [i32; 3]| assembled.blocks.get(&c).map(|b| b.as_str().to_string());
    let extent = assembled
        .blocks
        .section_bounds()
        .unwrap_or(([0, 0, 0], [0, 0, 0]));
    // The gates a clock owns, as the world-load gate ledger states them
    // (`validation/gate-seal.json`, written from the same world).
    let clocked: Vec<([i32; 3], [i32; 3])> = if world.has_gate_anchors() {
        world.gate_seal_ledger()["gates"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|g| g["clocked"].as_bool() == Some(true))
            .filter_map(|g| {
                let cell =
                    |k: &str| -> Option<[i32; 3]> { serde_json::from_value(g[k].clone()).ok() };
                Some((cell("from")?, cell("to")?))
            })
            .collect()
    } else {
        Vec::new()
    };
    let settled = |b: &[delvewright_dsl::QuestEffect]| manifest::settled_tail(b, m, am);
    let load_ticks = u32::try_from(player.iter().map(|p| p.build_steps).sum::<usize>())
        .unwrap_or(u32::MAX)
        .saturating_add(pack::LOAD_MARGIN_TICKS);
    let meta = text::json_bytes(&player::datapack_meta(&plan.namespace));
    let granted_by_use = |body: &str| -> Vec<String> {
        plan.presses()
            .iter()
            .find(|p| plan::perform::engine_box_selector(&p.tag) == body)
            .map(|p| advancement::granted_by_use(plan, p))
            .unwrap_or_default()
    };
    let written = pack::write(&pack::Inputs {
        plan,
        granted_by_use: &granted_by_use,
        performances: plays,
        supplies: play_supplies,
        premises: hashes,
        paths: &paths,
        block_at: &block_at,
        extent,
        clocked: &clocked,
        settled: &settled,
        load_ticks,
        pack_meta: &meta,
    })
    .map_err(|why| BuildFailure::Diagnostic {
        code: plan::DW_BUILD,
        message: format!(
            "internal invariant violation writing the trial packs: {why}. This is a \
             compiler bug; stop and escalate"
        ),
    })?;
    // DW0984, widened (spec-0149 §13): each trial pack's helpers run in the
    // delve's own contexts, so their chains are measured over the tree with
    // the packs beside it. Each pack is read once (spec-0152 §9) and states
    // the quota its own functions need in its own `load`, as the PackTest
    // pack does, measured over the player tree and the trial packs with no
    // population declared; each function is judged against the quota of the
    // pack that ships it (spec-0151 §2), over every pack of the tree.
    let prefix = format!("{}/", pack::TRIALS);
    let mut files: BuildOutput = written
        .files
        .iter()
        .filter(|(k, _)| k.starts_with(&prefix))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let declared = player
        .first()
        .map(|p| p.declared.clone())
        .unwrap_or_default();
    let mut trials: Vec<PackRead> = chain::roots(&files)
        .iter()
        .filter(|root| root.starts_with(&prefix))
        .map(|root| PackRead::of(&files, root, &declared))
        .collect();
    let roots: BTreeSet<String> = files
        .keys()
        .filter_map(|k| {
            let rest = k.strip_prefix(&prefix)?;
            Some(format!("{prefix}{}/", rest.split('/').next()?))
        })
        .collect();
    for root in &roots {
        let k = root
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or_default();
        let mut read = trials
            .iter()
            .position(|t| &t.root == root)
            .map(|i| trials.remove(i));
        chain::state_quota(
            &player.iter().chain(trials.iter()).collect::<Vec<_>>(),
            &mut read,
            &mut files,
            root,
            pack::NS,
            &format!("{k}/{TRIAL_QUOTA_FN}"),
            &Populations::new(),
            |l| l.need_in(root),
        );
        trials.extend(read);
        trials.sort_by(|a, b| a.root.cmp(&b.root));
    }
    let reads: Vec<&PackRead> = player
        .iter()
        .chain(packtest.as_ref())
        .chain(trials.iter())
        .collect();
    let judged = chain::measure_reads(&reads, &declared);
    chain::judge_ledger(judged, authored, || {
        let mut view: BuildOutput = r.player().clone();
        view.extend(s.proving().iter().map(|(k, v)| (k.clone(), v.clone())));
        view.extend(files.iter().map(|(k, v)| (k.clone(), v.clone())));
        std::borrow::Cow::Owned(view)
    })
    .map_err(|e| BuildFailure::Diagnostic {
        code: e.code,
        message: e.message,
    })?;
    s.line(written.binding.line());
    for (k, v) in files {
        s.put(k, v);
    }
    s.put_json(pack::PLAN, &written.plan);
    s.line(built.line());
    s.line(record::leaves_line(plays));
    Ok(())
}

/// **The untranslated-literal scan** (`DW0185`, spec-0029): feature-blind and
/// last, over the finished tree.
fn e_untranslated(r: &Reads, s: &mut Sink) -> Verdict {
    let authored = r.kept(AUTHORED);
    let extra = &r.get(RESOURCE).extra_assets;
    s.whole(r.player(), |out| {
        crate::compiler::finished::over(&finished::UNTRANSLATED, out, authored, |t| {
            check_untranslated_literals(t, extra)
        })
    })
}

/// The function, under a trial pack's own `<kebab>/`, its `load` names first
/// to state the pack's quota ([`crate::compiler::chain::declare_trial_pack`]).
const TRIAL_QUOTA_FN: &str = "quota";
