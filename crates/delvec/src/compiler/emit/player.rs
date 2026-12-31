//! **Emission** (spec-0151 §1): the one writer of the player tree. It reads
//! the campaign and the derivations [`ForEmission`] holds, and nothing a
//! check yields; [`trace`] states, for every field, the derivation that
//! produces it, and a test holds the two in agreement.

use super::*;
use crate::compiler::check::PlayerTree;

/// What emission reads: the plan, and every derivation the player tree is
/// written from. Each field's producer is [`TRACE`]'s row of the same name.
pub(super) struct ForEmission<'a, 'c> {
    pub(super) plan: &'a Plan<'c>,
    pub(super) language: Option<&'a str>,
    pub(super) skins: &'a BTreeMap<String, Vec<u8>>,
    pub(super) shipped: &'a BTreeMap<String, Vec<u8>>,
    pub(super) sentinels: &'a Sentinels,
    pub(super) moves: &'a [crate::compiler::nav::MovePlan],
    pub(super) actor_moves: &'a [crate::compiler::nav::ActorMovePlan],
    pub(super) placements: &'a [crate::compiler::light::Placement],
    pub(super) wave_placements: &'a WavePlacements,
    pub(super) lane_routes: &'a crate::compiler::nav::LaneRoutes,
    pub(super) edit_replay: Option<&'a crate::compiler::edit::EditReplay>,
    pub(super) trap_gates: &'a BTreeMap<String, String>,
    pub(super) dispense: &'a crate::compiler::dispense::Acts,
    pub(super) payloads: &'a PayloadPlans,
    pub(super) branch_transport: &'a BranchTransportOverlay,
    pub(super) stake_table: Option<&'a crate::compiler::stake::StakeTable>,
    pub(super) locks: &'a crate::compiler::assembly::Locks,
    pub(super) pulses: &'a [crate::compiler::pulse::PulseRow],
    pub(super) holders: &'a [crate::compiler::holders::OwnedHolder],
    pub(super) guide: &'a guidance::Guide,
    pub(super) assembly_ranges: &'a [crate::compiler::framing::AssemblyRange],
    pub(super) authored_files: &'a [(String, Vec<u8>)],
    pub(super) populations: &'a crate::compiler::chain::Populations,
    pub(super) resource: &'a Resource,
}

/// **Every field of [`ForEmission`] and the derivation that produces it**
/// (spec-0151 criterion 2): `(field, type, producer)`. No producer is a
/// check; `tests/it/look.rs` holds this table to the struct's own definition
/// and to the bench's registry.
pub const TRACE: &[(&str, &str, &str)] = &[
    (
        "plan",
        "&'a Plan<'c>",
        "Plan::build, then the plan derivations of emit_all (with_authored, with_edit_writes, with_frames, with_stances, with_body_frames, nav::with_links_taken, nav::seats, nav::party_seats, entry::judge)",
    ),
    ("language", "Option<&'a str>", "the build's --lang"),
    (
        "skins",
        "&'a BTreeMap<String, Vec<u8>>",
        "the loader (skin PNGs)",
    ),
    (
        "shipped",
        "&'a BTreeMap<String, Vec<u8>>",
        "emit::shipped_templates (admit::structure::as_placed)",
    ),
    (
        "sentinels",
        "&'a Sentinels",
        "emit::shipped_templates (structure_sentinel)",
    ),
    (
        "moves",
        "&'a [crate::compiler::nav::MovePlan]",
        "nav::plan_moves",
    ),
    (
        "actor_moves",
        "&'a [crate::compiler::nav::ActorMovePlan]",
        "nav::plan_actor_moves",
    ),
    (
        "placements",
        "&'a [crate::compiler::light::Placement]",
        "light::place_fixtures",
    ),
    (
        "wave_placements",
        "&'a WavePlacements",
        "emit::plan_wave_spawns",
    ),
    (
        "lane_routes",
        "&'a crate::compiler::nav::LaneRoutes",
        "nav::plan_lanes",
    ),
    (
        "edit_replay",
        "Option<&'a crate::compiler::edit::EditReplay>",
        "edit::Replay",
    ),
    (
        "trap_gates",
        "&'a BTreeMap<String, String>",
        "emit::trap_gate_hardware",
    ),
    (
        "dispense",
        "&'a crate::compiler::dispense::Acts",
        "dispense::resolve",
    ),
    ("payloads", "&'a PayloadPlans", "emit::plan_payload_verbs"),
    (
        "branch_transport",
        "&'a BranchTransportOverlay",
        "emit::branch_transport_overlay",
    ),
    (
        "stake_table",
        "Option<&'a crate::compiler::stake::StakeTable>",
        "stake::build",
    ),
    (
        "locks",
        "&'a crate::compiler::assembly::Locks",
        "assembly::locks",
    ),
    (
        "pulses",
        "&'a [crate::compiler::pulse::PulseRow]",
        "pulse::measure",
    ),
    (
        "holders",
        "&'a [crate::compiler::holders::OwnedHolder]",
        "holders::own_holders",
    ),
    ("guide", "&'a guidance::Guide", "emit::guidance::guide"),
    (
        "assembly_ranges",
        "&'a [crate::compiler::framing::AssemblyRange]",
        "framing::view_ranges over framing::assembly_reach and framing::place_reach",
    ),
    (
        "authored_files",
        "&'a [(String, Vec<u8>)]",
        "authored::content::expansions",
    ),
    (
        "populations",
        "&'a crate::compiler::chain::Populations",
        "emit::actor::tag_populations",
    ),
    ("resource", "&'a Resource", "emit::player::resource"),
];

/// The resource pack's derived contents (spec-0009, spec-0029, spec-0084):
/// the art font, the language files and the replaced vanilla textures.
#[derive(serde::Serialize)]
pub(super) struct Resource {
    pub(super) art: bool,
    pub(super) extra_assets: BTreeMap<String, Vec<u8>>,
    pub(super) textures: Vec<crate::compiler::textures::Resolved>,
}

/// **The resource pack's contents, derived** — the language files
/// (`LANG_CODE_UNMAPPED` is underivable), the replaced textures (a texture
/// `delvec validate` refuses is underivable).
pub(super) fn resource(
    plan: &Plan,
    inputs: &BTreeMap<String, Vec<u8>>,
    language: Option<&str>,
) -> Result<Resource, BuildFailure> {
    let art = crate::compiler::atmos::uses_art(plan.campaign);
    let mut extra_assets = if art {
        crate::compiler::atmos::art_font_assets()
    } else {
        BTreeMap::new()
    };
    extra_assets.extend(lang_assets(plan, inputs, language)?);
    let (textures, texture_diags) =
        crate::compiler::textures::resolve(plan.campaign, |p| inputs.get(p).map(Vec::as_slice));
    if let Some(d) = texture_diags.into_iter().next() {
        return Err(BuildFailure::Diagnostic {
            code: d.code,
            message: format!("world.json {}: {}", d.path, d.message),
        });
    }
    extra_assets.extend(crate::compiler::textures::pack_entries(&textures));
    Ok(Resource {
        art,
        extra_assets,
        textures,
    })
}

/// What emission tells the checks about what it wrote: the function list as
/// written, the placements ledger its lines were written back from, and the
/// resource pack's identity.
#[derive(serde::Serialize)]
pub(super) struct Emitted {
    /// Every function of the delve's datapack, `(name, body)`, in emission
    /// order.
    pub(super) functions: Vec<(String, String)>,
    /// The placements ledger the functions' placing lines were written back
    /// from (spec-0112 §4).
    pub(super) ledger: crate::compiler::placed::Ledger,
    /// How many placing lines the ledger read.
    pub(super) placing_lines: usize,
    /// The resource pack's SHA-1 and whether it overrides vanilla.
    pub(super) resource_pack: Option<(String, bool)>,
    /// The campaign's own files emission wrote into the tree.
    pub(super) authored_written: Vec<String>,
}

/// **Write the player tree** (spec-0151 §1): the datapack, the creator
/// overlay, the server's files, the resource pack and its note, from the
/// campaign and the derivations alone.
///
/// Returns what emission tells the checks, and the player tree's packs as
/// the chain measure read them when it declared the delve's quota
/// (spec-0152 §9).
///
/// # Errors
/// `DW0361`, when two emitters write one path with different bytes.
pub(super) fn emit_player(
    tree: &mut PlayerTree,
    d: &ForEmission<'_, '_>,
) -> Result<(Emitted, Vec<crate::compiler::chain::PackRead>), BuildFailure> {
    let plan = d.plan;
    let ns = &plan.namespace;
    tree.put_json("datapack/pack.mcmeta", &datapack_meta(ns));
    tree.put_json(
        "datapack/data/minecraft/tags/function/load.json",
        &json!({ "values": [format!("{ns}:load")] }),
    );
    tree.put_json(
        "datapack/data/minecraft/tags/function/tick.json",
        &json!({ "values": [format!("{ns}:tick")] }),
    );
    // spec-0111 §4.3: the two frame kinds the freeze line selects, written
    // only when a frame holder exists.
    if frame_freeze_line(ns, d.holders).is_some() {
        tree.put_json(
            &format!("datapack/data/{ns}/tags/entity_type/{FRAMES_TAG}.json"),
            &json!({ "values": frames_tag_values() }),
        );
    }
    // structures: one `.nbt` per distinct structure id, shipped as placed.
    for template in plan.placed_pieces().flat_map(|p| &p.templates) {
        if let Some(bytes) = d.shipped.get(template.structure_file.as_str()) {
            tree.put(
                format!("datapack/data/{ns}/structure/{}.nbt", template.structure_id),
                bytes.clone(),
            );
        }
    }
    // spec-0029 addendum: the compiler's own on-screen strings.
    let chrome =
        delvewright_dsl::Chrome::for_build(plan.campaign.world.campaign_id.as_str(), d.language);
    let mut functions = emit_functions(
        plan,
        &chrome,
        &crate::compiler::chrome::world_building(
            plan.campaign.world.campaign_id.as_str(),
            d.language,
        ),
        d.sentinels,
        &placement::order(plan, d.shipped),
        d.moves,
        d.actor_moves,
        d.placements,
        d.wave_placements,
        d.lane_routes,
        d.edit_replay.map_or(&[][..], |er| &er.commands),
        &d.edit_replay.map_or(Vec::new(), |er| {
            er.batches.iter().filter_map(|b| b.bounds).collect()
        }),
        d.trap_gates,
        d.dispense,
        d.payloads,
        d.branch_transport,
        d.stake_table,
        d.locks,
        d.pulses,
        d.holders,
        d.guide,
        d.assembly_ranges,
    );
    // spec-0134 §6: each batch that waits for its beat is its own function.
    if let Some(er) = d.edit_replay {
        for (bid, cmds) in &er.by_effect {
            functions.push((crate::compiler::edit::edit_fn(bid), lines(cmds)));
        }
    }
    // **The placements ledger** (spec-0112 §4): every placing line is written
    // back from its row, so a line and its record cannot disagree.
    let (ledger, placing_lines) =
        crate::compiler::placed::ledger_of_functions(plan, &mut functions);
    let out = tree;
    for (name, body) in &functions {
        insert_unique(
            out,
            format!("datapack/data/{ns}/function/{name}.mcfunction"),
            body.clone().into_bytes(),
            "function",
            name,
        )?;
    }
    for (name, value) in emit_dialogs(plan, &chrome) {
        insert_unique(
            out,
            format!("datapack/data/{ns}/dialog/{name}.json"),
            json_bytes(&value),
            "dialog",
            &name,
        )?;
    }
    for (name, value) in emit_advancements(plan, &chrome, d.wave_placements) {
        insert_unique(
            out,
            format!("datapack/data/{ns}/advancement/{name}.json"),
            json_bytes(&value),
            "advancement",
            &name,
        )?;
    }
    for (name, value) in emit_drop_loot_tables(plan) {
        insert_unique(
            out,
            format!("datapack/data/{ns}/loot_table/{name}.json"),
            json_bytes(&value),
            "loot table",
            &name,
        )?;
    }
    if plan.bonfires().next().is_some() {
        insert_unique(
            out,
            format!("datapack/data/{ns}/item_modifier/{BONFIRE_MEND}.json"),
            json_bytes(&bonfire_mend_modifier()),
            "item modifier",
            BONFIRE_MEND,
        )?;
    }
    if !d.dispense.is_empty() {
        insert_unique(
            out,
            format!("datapack/data/{ns}/item_modifier/{TRAP_SPEND}.json"),
            json_bytes(&trap_spend_modifier()),
            "item modifier",
            TRAP_SPEND,
        )?;
    }
    if cutscene_parties(plan)
        .iter()
        .any(|(_, p)| *p == delvewright_dsl::CutsceneParty::Present)
    {
        insert_unique(
            out,
            format!(
                "datapack/data/{ns}/loot_table/{}.json",
                crate::compiler::standin::STANDIN_LOOT
            ),
            json_bytes(&crate::compiler::standin::loot_table()),
            "loot table",
            crate::compiler::standin::STANDIN_LOOT,
        )?;
    }
    for (name, value) in guidance::item_modifiers(d.guide, plan, &chrome) {
        insert_unique(
            out,
            format!("datapack/data/{ns}/item_modifier/{name}.json"),
            json_bytes(&value),
            "item modifier",
            &name,
        )?;
    }
    if d.guide.compass {
        out.put_json(
            &format!(
                "datapack/data/{ns}/advancement/{}.json",
                guidance::COMPASS_USE_ADVANCEMENT
            ),
            &guidance::use_advancement(ns),
        );
    }
    if campaign_has_cutscene(plan.campaign) || respawn_wait(plan).is_some() {
        out.put_json(
            &format!("datapack/data/{ns}/predicate/{SNEAK_HELD_PREDICATE}.json"),
            &sneak_held_predicate(),
        );
    }
    // ---- creator overlay (playtest-only; spec-0006) ----
    out.write_with(|t| crate::compiler::creator::emit_creator(plan, t, d.moves, d.actor_moves));
    // ---- server ----
    {
        // spec-0109 §3.6: every variant a cutscene's own music derives ships
        // beside the biomes it is derived from.
        let (scores, _) = crate::compiler::music::scores(plan, d.moves, d.actor_moves);
        let variants: Vec<crate::compiler::music::Variant> =
            scores.into_iter().flat_map(|s| s.variants).collect();
        out.write_with(|t| emit_ground_biome(plan, t, &variants));
    }
    out.write_with(|t| emit_server(plan, t));
    // ---- a campaign's own content (spec-0144 §2) ----
    // Each file at the path it ships at; a path the emitter also writes keeps
    // the emitter's bytes, and the check refuses the collision (`DW1150`).
    let mut authored_written = Vec::new();
    for (at, bytes) in d.authored_files {
        if out.contains(at) {
            continue;
        }
        out.put(at.clone(), bytes.clone());
        authored_written.push(at.clone());
    }
    // ---- the quota the delve's own sources need ----
    // Last of the writers, over the player tree alone: when a source outside
    // `load` measures past the game's default quota, the delve's `load`
    // states the one it needs (`crate::compiler::chain`). The PackTest pack
    // states its own (spec-0151 §2).
    let chains = out.write_with(|t| crate::compiler::chain::declare_over(t, d.populations));
    // ---- NPC-skin resource pack (spec-0009) and its note ----
    let resource_pack = if d.skins.is_empty() && d.resource.extra_assets.is_empty() {
        None
    } else {
        let zip = crate::compiler::resourcepack::build_pack(d.skins, &d.resource.extra_assets);
        let sha1 = crate::compiler::resourcepack::sha1_hex(&zip);
        let overrides =
            crate::compiler::textures::overrides_vanilla(d.resource.extra_assets.keys());
        out.put("resourcepack.zip".to_string(), zip);
        out.put(
            "SKINS.md".to_string(),
            pack_note(
                &sha1,
                d.skins,
                plan.campaign.world.campaign_id.as_str(),
                d.resource.art,
                &plan.campaign.world.content.languages,
                &d.resource.textures,
                plan.campaign.world.content.require_resource_pack,
            )
            .into_bytes(),
        );
        Some((sha1, overrides))
    };
    crate::compiler::notes::mark("player tree written");
    Ok((
        Emitted {
            functions,
            ledger,
            placing_lines,
            resource_pack,
            authored_written,
        },
        chains,
    ))
}

/// The delve's datapack's `pack.mcmeta`, for the name space `ns`.
pub(super) fn datapack_meta(ns: &str) -> serde_json::Value {
    json!({
        "pack": {
            "description": format!("Delvewright delve: {ns}"),
            "min_format": PACK_FORMAT,
            "max_format": PACK_FORMAT,
        }
    })
}

/// **The shipped templates and their sentinels**, derived: each distinct
/// structure re-encoded as `/place template` must receive it, in waves of at
/// most [`TEMPLATE_DECODE_BYTES`] decompressed (ADR-0037 §5 item 3), and one
/// known block per structure read off the bytes that ship.
pub(super) fn shipped_templates(
    plan: &Plan,
    structures: &BTreeMap<String, Vec<u8>>,
) -> (BTreeMap<String, Vec<u8>>, Sentinels) {
    let placed: Vec<_> = plan.placed_pieces().flat_map(|p| &p.templates).collect();
    let shipped: BTreeMap<String, Vec<u8>> = {
        let files: BTreeSet<&str> = placed
            .iter()
            .map(|t| t.structure_file.as_str())
            .filter(|f| structures.contains_key(*f))
            .collect();
        let files: Vec<&str> = files.into_iter().collect();
        let bytes = crate::par::map_within(
            &files,
            |f| crate::admit::structure::decompressed_len(&structures[*f]),
            TEMPLATE_DECODE_BYTES,
            |f| {
                let raw = &structures[*f];
                crate::admit::structure::as_placed(raw).unwrap_or_else(|| raw.clone())
            },
        );
        let decompressed: usize = files
            .iter()
            .map(|f| crate::admit::structure::decompressed_len(&structures[*f]))
            .sum();
        crate::note!(
            "shipped templates: {} template(s) re-encoded as placed, {decompressed} byte(s) \
             decompressed in all, at most {TEMPLATE_DECODE_BYTES} byte(s) (or one template) \
             decoded at once (ADR-0037 §5 item 3)",
            files.len()
        );
        files.into_iter().map(str::to_string).zip(bytes).collect()
    };
    // Placement sentinels: one known block per distinct structure, read off
    // the bytes that ship, so the runtime can verify each `place template`
    // landed (see `setup` emission).
    let mut sentinels: Sentinels = BTreeMap::new();
    let picked = crate::par::map_within(
        &placed,
        |template| {
            shipped
                .get(template.structure_file.as_str())
                .map_or(0, |b| crate::admit::structure::decompressed_len(b))
        },
        TEMPLATE_DECODE_BYTES,
        |template| {
            shipped
                .get(template.structure_file.as_str())
                .and_then(|bytes| structure_sentinel(bytes))
        },
    );
    for (template, picked) in placed.into_iter().zip(picked) {
        if let Some(s) = picked {
            sentinels.insert(template.structure_file.clone(), s);
        }
    }
    (shipped, sentinels)
}
