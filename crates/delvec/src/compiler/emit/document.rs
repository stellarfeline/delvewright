//! **The document checks** (spec-0151 §5): every judgement `delvec validate`
//! makes outside `delvewright_dsl::validate_campaign_with_enchantments`, each
//! a check of the registry's first group, so the finding it raises and the
//! count it states are the bench's. They read the parsed campaign, the prefab
//! library, the files the campaign directory holds and what an earlier check
//! of the group kept, and judge nothing a derivation or emission reads.
//!
//! The findings print in the registry's order; the lines a check states it
//! examined are held back by the bench until the findings are out.

use std::collections::BTreeMap;

use super::facts::*;
use crate::compiler::check::{Check, Reads, Sink, Verdict};
use delvewright_dsl::Campaign;

macro_rules! check {
    ($name:ident, $id:literal, $run:path, [$($code:literal),* $(,)?]) => {
        pub(super) static $name: Check = Check {
            id: $id,
            codes: &[$($code),*],
            run: $run,
        };
    };
}

check!(D_BINDINGS, "document/bindings", d_bindings, []);
check!(
    D_PREFAB_LIBRARY,
    "document/prefab-library",
    d_prefab_library,
    ["DW0346", "DW0543"]
);
check!(D_L10N, "document/l10n", d_l10n, ["DW0180", "DW0181"]);
check!(
    D_MARKER_CHANNEL,
    "document/marker-channel",
    d_marker_channel,
    ["DW0182"]
);
check!(D_TR_SIGIL, "document/tr-sigil", d_tr_sigil, ["DW0183"]);
check!(
    D_INLINE_STYLES,
    "document/inline-styles",
    d_inline_styles,
    ["DW0975", "DW0976"]
);
check!(
    D_COMPASS_WORDS,
    "document/compass-words",
    d_compass_words,
    ["DW1049"]
);
check!(
    D_CHROME_NAMESPACE,
    "document/chrome-namespace",
    d_chrome_namespace,
    ["DW0186"]
);
check!(
    D_L10N_PROVENANCE,
    "document/l10n-provenance",
    d_l10n_provenance,
    ["DW0187", "DW0188"]
);
check!(
    D_LANGUAGE_CODES,
    "document/language-codes",
    d_language_codes,
    ["DW0184"]
);
check!(
    D_TEXTURES,
    "document/textures",
    d_textures,
    ["DW0309", "DW0939", "DW0940", "DW0978", "DW0979"]
);
check!(D_SKINS, "document/skins", d_skins, ["DW0978", "DW0979"]);
check!(D_SOUNDS, "document/sounds", d_sounds, ["DW0326"]);
check!(D_ART, "document/art", d_art, ["DW0328"]);
check!(
    D_ATMOSPHERES,
    "document/atmospheres",
    d_atmospheres,
    ["DW0928", "DW0929", "DW0930"]
);
check!(
    D_COMPONENTS,
    "document/components",
    d_components,
    ["DW1149", "DW1150", "DW1152"]
);
check!(
    D_CONTENT,
    "document/content",
    d_content,
    [
        "DW0731", "DW1145", "DW1146", "DW1147", "DW1148", "DW1149", "DW1150", "DW1151", "DW1171",
        "DW1173", "DW1174"
    ]
);
check!(
    D_CONDITIONS,
    "document/conditions",
    d_conditions,
    [
        "DW0112", "DW1146", "DW1147", "DW1148", "DW1154", "DW1155", "DW1156", "DW1157", "DW1158",
        "DW1164"
    ]
);
check!(D_TEXT_FITS, "document/text-fits", d_text_fits, ["DW0330"]);
check!(
    D_OPTION_LABELS,
    "document/option-labels",
    d_option_labels,
    ["DW0331"]
);
check!(
    D_BOOK_PAGES,
    "document/book-pages",
    d_book_pages,
    ["DW0330"]
);
check!(D_QUESTIONS, "document/questions", d_questions, ["DW0981"]);
check!(D_NAME_TAGS, "document/name-tags", d_name_tags, ["DW0983"]);
check!(
    D_OBJECTIVE_ACTS,
    "document/objective-acts",
    d_objective_acts,
    ["DW1045"]
);
check!(D_ACTIVITY, "document/activity", d_activity, []);
check!(
    D_CLOSE_GATES,
    "document/close-gates",
    d_close_gates,
    ["DW0343", "DW0857"]
);
check!(
    D_TELEPORT_UNDER_CUTSCENE,
    "document/teleport-under-cutscene",
    d_teleport_under_cutscene,
    ["DW0933"]
);
check!(
    D_CARRY_REALISED,
    "document/carry-realised",
    d_carry_realised,
    ["DW0934"]
);
check!(
    D_HEALTH_BAR_WORDS,
    "document/health-bar-words",
    d_health_bar_words,
    ["DW0911"]
);
check!(
    D_ON_KILL_FIRES,
    "document/on-kill-fires",
    d_on_kill_fires,
    ["DW0914", "DW0915"]
);
check!(
    D_NPC_CONTINUITY,
    "document/npc-continuity",
    d_npc_continuity,
    ["DW0351"]
);
check!(
    D_CAST,
    "document/cast",
    d_cast,
    [
        "DW0460", "DW0461", "DW0462", "DW0463", "DW0464", "DW0466", "DW0467", "DW0846", "DW0858"
    ]
);
check!(
    D_SHARED_CAST_ANCHOR,
    "document/shared-cast-anchor",
    d_shared_cast_anchor,
    ["DW0884"]
);
check!(
    D_SEATING,
    "document/seating",
    d_seating,
    ["DW0344", "DW0885", "DW0886", "DW0887", "DW0888"]
);
check!(
    D_GUARANTEE,
    "document/anchor-guarantee",
    d_guarantee,
    ["DW0889"]
);
check!(
    D_PROMISES,
    "document/promises",
    d_promises,
    [
        "DW0860", "DW0861", "DW0862", "DW0961", "DW0964", "DW1016", "DW1017", "DW1136"
    ]
);
check!(
    D_DETAIL_PLAN,
    "document/detail-plan",
    d_detail_plan,
    [
        "DW0842", "DW0843", "DW0844", "DW0845", "DW0987", "DW0990", "DW1063", "DW1074"
    ]
);
check!(
    D_BRANCHES,
    "document/branches",
    d_branches,
    [
        "DW0480", "DW0481", "DW0482", "DW0483", "DW0484", "DW0485", "DW0927"
    ]
);
check!(
    D_ENDINGS,
    "document/endings",
    d_endings,
    ["DW1029", "DW1030"]
);
check!(D_RECORDING, "document/recording", d_recording, ["DW1104"]);
check!(D_LOSS, "document/loss", d_loss, ["DW1112"]);
check!(
    D_STATE_PATH,
    "document/state-path",
    d_state_path,
    ["DW0879"]
);
check!(
    D_NAMES_TOLD,
    "document/names-told",
    d_names_told,
    ["DW0982"]
);
check!(D_SECRETS, "document/secrets", d_secrets, ["DW1060"]);
check!(D_PRESENCE, "document/presence", d_presence, ["DW1026"]);
check!(D_DESIGN, "document/design", d_design, ["DW0890", "DW0900"]);
check!(D_CENSUS, "document/census", d_census, []);

/// The document checks that walk the story worlds, by id: each asks which
/// participations the story admits, which has no answer while an objective
/// waits on a condition nothing can derive.
pub(super) const WALKS_THE_STORY: [&str; 8] = [
    D_BRANCHES.id,
    D_ENDINGS.id,
    D_RECORDING.id,
    D_LOSS.id,
    D_STATE_PATH.id,
    D_NAMES_TOLD.id,
    D_SECRETS.id,
    D_PRESENCE.id,
];

/// The parsed l10n sidecars (a malformed one is `document/l10n`'s finding and
/// is dropped here).
pub(super) fn sidecars(r: &Reads<'_, '_>) -> BTreeMap<String, delvewright_dsl::L10nDoc> {
    parse_sidecars(r.get(DOC_L10N), &mut Vec::new())
}

fn campaign<'f>(r: &Reads<'f, '_>) -> &'f Campaign {
    r.get(DOC_CAMPAIGN)
}

/// An `l10n/<code>.json` sidecar map parsed into typed documents. A malformed
/// sidecar yields a `DW0180` finding and is dropped, so coverage then reports
/// it as a missing sidecar for its declared language.
fn parse_sidecars(
    raw: &BTreeMap<String, Vec<u8>>,
    findings: &mut Vec<delvewright_dsl::Diagnostic>,
) -> BTreeMap<String, delvewright_dsl::L10nDoc> {
    let mut out = BTreeMap::new();
    for (code, bytes) in raw {
        match serde_json::from_slice::<delvewright_dsl::L10nDoc>(bytes) {
            Ok(doc) => {
                out.insert(code.clone(), doc);
            }
            Err(e) => findings.push(delvewright_dsl::Diagnostic::new(
                delvewright_dsl::codes::L10N_MISSING,
                "l10n",
                format!("l10n/{code}.json"),
                format!("malformed l10n sidecar: {e}"),
            )),
        }
    }
    out
}

/// What the rules `document/validate` runs examined, zeroes included: a check
/// that reports no binding is one nobody can tell apart from a check that
/// never ran.
fn d_bindings(r: &Reads, s: &mut Sink) -> Verdict {
    let campaign = campaign(r);
    // spec-0067: what the equipment fit rule (`DW0898`) examined.
    s.examined(
        delvewright_dsl::EquipmentBinding::of(campaign, &r.get(DOC_REGISTRIES).items).line(),
    );
    // spec-0071 §2: the charges the purchase rule (`DW0901`) counts, the
    // `(list, datum)` pairs they bind, and the effect lists walked.
    s.examined(delvewright_dsl::PurchaseBinding::of(campaign).line());
    // `DW0527`: bundles and effects the read-after-write rule walked.
    s.examined(delvewright_dsl::ReadAfterWriteBinding::of(campaign).line());
    // spec-0073: fights carrying a bar over fights declared.
    s.examined(delvewright_dsl::HealthBarBinding::of(campaign).line());
    // spec-0074: fights carrying a bundle over fights declared.
    s.examined(crate::compiler::onkill::OnKillBinding::of(campaign).line());
    Ok(())
}

/// Prefab-library load failures (`DW0346`): a metadata file that did not parse
/// is a validation finding, never a silent skip that resurfaces later as a
/// baffling `DW0300`.
fn d_prefab_library(r: &Reads, s: &mut Sink) -> Verdict {
    s.warn_all(r.get(PREFABS).load_diagnostics().iter().cloned());
    Ok(())
}

/// i18n l10n sidecar parse and coverage (`DW0180`/`DW0181`): language
/// independent, no-op for English-only campaigns. Keeps the parsed sidecars.
fn d_l10n(r: &Reads, s: &mut Sink) -> Verdict {
    let mut findings = Vec::new();
    let sidecars = parse_sidecars(r.get(DOC_L10N), &mut findings);
    findings.extend(delvewright_dsl::validate_l10n(campaign(r), &sidecars));
    s.warn_all(findings);
    Ok(())
}

/// The machine completion-marker channel is reserved (`DW0182`): no authored
/// or translated player-visible line may carry `[dw:complete`.
fn d_marker_channel(r: &Reads, s: &mut Sink) -> Verdict {
    s.warn_all(delvewright_dsl::validate_marker_channel(
        campaign(r),
        &sidecars(r),
    ));
    Ok(())
}

/// The private-use block the i18n v2 translation tag is built from is
/// reserved too (`DW0183`, spec-0029).
fn d_tr_sigil(r: &Reads, s: &mut Sink) -> Verdict {
    s.warn_all(delvewright_dsl::validate_tr_sigil(
        campaign(r),
        &sidecars(r),
    ));
    Ok(())
}

/// spec-0096: inline style markup in every player-facing line — the English
/// and every sidecar parse (`DW0975`), and a translation carries exactly the
/// English's styled spans (`DW0976`).
fn d_inline_styles(r: &Reads, s: &mut Sink) -> Verdict {
    let (campaign, sidecars) = (campaign(r), sidecars(r));
    s.warn_all(delvewright_dsl::textstyle::validate_inline_styles(
        campaign, &sidecars,
    ));
    s.examined(delvewright_dsl::textstyle::InlineStyleBinding::of(campaign, &sidecars).line());
    Ok(())
}

/// `DW1049`: a direction in a player-facing English line names what the
/// player sees, never a compass point.
fn d_compass_words(r: &Reads, s: &mut Sink) -> Verdict {
    let campaign = campaign(r);
    s.warn_all(delvewright_dsl::compass::validate_compass_directions(
        campaign,
    ));
    s.examined(delvewright_dsl::compass::CompassBinding::of(campaign).line());
    Ok(())
}

/// The compiler's own chrome namespace is reserved (`DW0186`): a sidecar row
/// under `delvewright.*` would replace product chrome.
fn d_chrome_namespace(r: &Reads, s: &mut Sink) -> Verdict {
    s.warn_all(delvewright_dsl::validate_chrome_namespace(&sidecars(r)));
    Ok(())
}

/// Translation provenance (`DW0187`/`DW0188`): `source` records what each row
/// was translated from, so a rewritten line is detected rather than audited.
fn d_l10n_provenance(r: &Reads, s: &mut Sink) -> Verdict {
    s.warn_all(delvewright_dsl::validate_l10n_provenance(
        campaign(r),
        &sidecars(r),
    ));
    Ok(())
}

/// i18n v2: every declared language maps to a Minecraft language-file code
/// (`DW0184`), or its language file has no name a client would ask for.
fn d_language_codes(r: &Reads, s: &mut Sink) -> Verdict {
    if let Err(d) = delvewright_dsl::declared_mc_codes(campaign(r)) {
        s.warn(d);
    }
    Ok(())
}

/// spec-0084: every `world.textures[]` row against the pinned client's census
/// (`DW0939`) and its own file (`DW0309`, `DW0940`) — the resolution the build
/// bakes the pack from. Keeps the rows for the skin check.
fn d_textures(r: &Reads, s: &mut Sink) -> Verdict {
    let campaign = campaign(r);
    let textures = r.get(DOC_TEXTURES);
    let (rows, findings) =
        crate::compiler::textures::resolve(campaign, |p| textures.get(p).map(Vec::as_slice));
    s.warn_all(findings.iter().map(|f| f.diagnostic()));
    s.examined(format!(
        "textures: {} row(s) resolved of {} declared, against a census of {} vanilla texture(s)",
        rows.len(),
        campaign.world.content.textures.len(),
        crate::compiler::textures::census().textures.len()
    ));
    Ok(())
}

/// spec-0097: every sheet a model's boxes can judge — the mannequin skins the
/// bodies wear, and the texture rows an entity model is drawn with.
fn d_skins(r: &Reads, s: &mut Sink) -> Verdict {
    let campaign = campaign(r);
    let textures = r.get(DOC_TEXTURES);
    let (rows, findings) =
        crate::compiler::textures::resolve(campaign, |p| textures.get(p).map(Vec::as_slice));
    let mut sheets = crate::compiler::skinparts::Binding::default();
    s.warn_all(crate::compiler::skinparts::check_skins(
        campaign,
        r.get(DOC_SKINS),
        &mut sheets,
    ));
    crate::compiler::skinparts::count_texture_rows(campaign, &rows, &findings, &mut sheets);
    s.examined(sheets.line());
    Ok(())
}

/// v0.6 sound surface (spec-0014): sound-event ids (`DW0326`).
fn d_sounds(r: &Reads, s: &mut Sink) -> Verdict {
    s.warn_all(crate::compiler::atmos::check_sounds(campaign(r)));
    Ok(())
}

/// v0.6 art-title glyph coverage against the `delve:art` font over the source
/// text and every declared-language sidecar (`DW0328`).
fn d_art(r: &Reads, s: &mut Sink) -> Verdict {
    s.warn_all(crate::compiler::atmos::check_art(campaign(r), &sidecars(r)));
    Ok(())
}

/// spec-0080: a campaign's atmospheres and its repaints, refused at the
/// document they are written in (`DW0928` to `DW0930`).
fn d_atmospheres(r: &Reads, s: &mut Sink) -> Verdict {
    s.warn_all(crate::compiler::atmosphere::check(campaign(r)));
    Ok(())
}

/// spec-0144 §7: every stack's authored `components`, judged by key — the
/// pinned registry (`DW1148`), a typed field's fact (`DW1152`) and the
/// component table's class (`DW1149`).
fn d_components(r: &Reads, s: &mut Sink) -> Verdict {
    let (findings, binding) = crate::compiler::authored::components::check(campaign(r));
    s.examined(binding.line());
    s.warn_all(findings);
    Ok(())
}

/// spec-0144 §2–§5: the campaign's `content/` — every file ships or is
/// refused (`DW1145`), every name resolves (`DW1146`), every function line is
/// judged by the one walk (`DW1147` to `DW1151`).
fn d_content(r: &Reads, s: &mut Sink) -> Verdict {
    let (findings, binding) =
        crate::compiler::authored::content::check(campaign(r), r.get(PREFABS), r.get(DOC_CONTENT));
    s.examined(binding.line());
    s.warn_all(findings);
    Ok(())
}

/// spec-0145 §2, §8: every condition's clauses (`DW1146` to `DW1158`); and
/// the plays and trials that name the same offers (`DW0112`, `DW1164`).
fn d_conditions(r: &Reads, s: &mut Sink) -> Verdict {
    let (campaign, content) = (campaign(r), r.get(DOC_CONTENT));
    let offers = crate::compiler::authored::content::offers(campaign, r.get(PREFABS), content);
    let (findings, binding) = crate::compiler::condition::check(campaign, &offers, content);
    s.examined(binding.line());
    s.warn_all(findings);
    // spec-0147 §2.1, §8: every place and body a play's steps name resolves
    // (`DW0112`), and the half of the play binding that needs no world.
    s.warn_all(crate::compiler::play::check(campaign, &offers));
    // spec-0149 §4: a performed step no trial can perform (`DW1164`).
    s.warn_all(crate::compiler::trial::check(campaign));
    s.examined(crate::compiler::play::Binding::of(campaign).line());
    Ok(())
}

/// On-screen narrate text that overruns the title/subtitle/art width budget
/// (`DW0330`, advisory), over the English source and every sidecar.
fn d_text_fits(r: &Reads, s: &mut Sink) -> Verdict {
    s.warn_all(crate::compiler::textfit::check_text_fits(
        campaign(r),
        &sidecars(r),
    ));
    Ok(())
}

/// Dialogue option labels that overrun their dialog button (`DW0331`): the
/// 150-GUI-px button is the geometry of the dialog this compiler emits.
fn d_option_labels(r: &Reads, s: &mut Sink) -> Verdict {
    s.warn_all(crate::compiler::textfit::check_option_labels(
        campaign(r),
        &sidecars(r),
    ));
    Ok(())
}

/// spec-0104 §8.8: every journal page the engine writes fits a book page
/// (`DW0330`, advisory), in the English and every declared sidecar.
fn d_book_pages(r: &Reads, s: &mut Sink) -> Verdict {
    let (findings, measured) =
        crate::compiler::textfit::check_book_pages(campaign(r), &sidecars(r));
    let widest = measured.iter().map(|m| m.2).max().unwrap_or(0);
    s.examined(format!(
        "journal pages: {} page(s) measured over the source and every declared language, the \
         fullest {widest} of {} line(s); {} over",
        measured.len(),
        crate::compiler::textfit::BOOK_LINES,
        findings.len()
    ));
    s.warn_all(findings);
    Ok(())
}

/// A dialogue option that asks a question leads to a line that can answer it
/// (`DW0981`), in the English source and every declared sidecar.
fn d_questions(r: &Reads, s: &mut Sink) -> Verdict {
    s.warn_all(crate::compiler::telling::check_questions(
        campaign(r),
        &sidecars(r),
    ));
    Ok(())
}

/// A name tag marks a person: a name a crowd wears is refused on every body
/// that wears it (`DW0983`).
fn d_name_tags(r: &Reads, s: &mut Sink) -> Verdict {
    let (findings, binding) = crate::compiler::telling::check_name_tags(campaign(r));
    s.examined(binding.line());
    s.warn_all(findings);
    Ok(())
}

/// An objective's title says the act that completes it (`DW1045`, spec-0114),
/// and a hint that names an act names this objective's (spec-0104 §5).
fn d_objective_acts(r: &Reads, s: &mut Sink) -> Verdict {
    let campaign = campaign(r);
    let (findings, binding) = crate::compiler::telling::check_acts(campaign);
    s.examined(binding.line());
    s.warn_all(findings);
    let (findings, binding) = crate::compiler::telling::check_hint_acts(campaign);
    s.examined(binding.line());
    s.warn_all(findings);
    Ok(())
}

/// spec-0131: what the player does on every line of the plan — the activity
/// census, stated with its denominator whatever it counts — and what the
/// activity check (`DW1079`) examined.
fn d_activity(r: &Reads, s: &mut Sink) -> Verdict {
    let campaign = campaign(r);
    let table = delvewright_dsl::metrics::Metrics::table();
    let mut reads = delvewright_dsl::metrics::Reads::new();
    if let Some(census) = delvewright_dsl::ActivityCensus::of(campaign, &table, &mut reads) {
        for line in census.lines() {
            s.examined(line);
        }
    }
    s.examined(
        delvewright_dsl::quest::check::check_activity(campaign)
            .1
            .line(),
    );
    Ok(())
}

/// v0.6 `close-gate` gate-block declaration (`DW0343`): the fill block is
/// prefab metadata.
fn d_close_gates(r: &Reads, s: &mut Sink) -> Verdict {
    s.warn_all(crate::compiler::gates::check_close_gates(
        campaign(r),
        r.get(PREFABS),
    ));
    Ok(())
}

/// spec-0083 §3.5: a `teleport` that fires while its root's cutscene is still
/// playing is undone by `cs_end` (`DW0933`).
fn d_teleport_under_cutscene(r: &Reads, s: &mut Sink) -> Verdict {
    s.warn_all(crate::compiler::link::check_teleport_under_cutscene(
        campaign(r),
    ));
    Ok(())
}

/// spec-0083 §7: the layout graph's `carry` edges and the campaign's links
/// agree (`DW0934`).
fn d_carry_realised(r: &Reads, s: &mut Sink) -> Verdict {
    s.warn_all(crate::compiler::link::check_carry_realised(campaign(r)));
    Ok(())
}

/// spec-0073 §8.3 (`DW0911`): a health bar's colour and style are the
/// literals the pinned command tree lists.
fn d_health_bar_words(r: &Reads, s: &mut Sink) -> Verdict {
    s.warn_all(crate::compiler::healthbar::check_vocabulary(
        campaign(r),
        &crate::compiler::commands::CommandTree::v1_21_11(),
    ));
    Ok(())
}

/// spec-0074 §8.2/§8.3: `on_kill.fires` is owed where a fight comes back
/// (`DW0915`) and inert where it does not (`DW0914`).
fn d_on_kill_fires(r: &Reads, s: &mut Sink) -> Verdict {
    s.warn_all(crate::compiler::onkill::check_on_kill_fires(campaign(r)));
    Ok(())
}

/// NPC location-continuity lint (`DW0351`, advisory): a staging discontinuity
/// is named, never refused.
fn d_npc_continuity(r: &Reads, s: &mut Sink) -> Verdict {
    s.warn_all(crate::compiler::continuity::check_npc_continuity(campaign(
        r,
    )));
    Ok(())
}

/// The NPC scene ledger (`DW0460` to `DW0467`, spec-0020): every quest says
/// where each live NPC is, what they are doing, and what their right-click
/// offers.
fn d_cast(r: &Reads, s: &mut Sink) -> Verdict {
    s.examined(crate::compiler::cast::talk_answerable_binding(campaign(r)));
    s.warn_all(crate::compiler::cast::check_cast(campaign(r)));
    Ok(())
}

/// `DW0884`: a cast row whose anchor name both the beat's area and the npc's
/// own area answer to, refused where the row is entered.
fn d_shared_cast_anchor(r: &Reads, s: &mut Sink) -> Verdict {
    s.warn_all(crate::compiler::cast::check_shared_cast_anchor(
        campaign(r),
        r.get(PREFABS),
    ));
    Ok(())
}

/// `DW0886` / `DW0887`: a horizon and a piece set are a pair (spec-0060). The
/// check opens the `.nbt`, because a verdict from declarations alone reports a
/// library of fictions as seatable.
fn d_seating(r: &Reads, s: &mut Sink) -> Verdict {
    let (binding, findings) =
        crate::compiler::seating::check(campaign(r), r.get(PREFABS), r.get(DOC_PREFABS_DIR));
    s.examined(binding.line());
    s.warn_all(findings);
    Ok(())
}

/// `DW0889`: which anchors an area guarantees. Advisory: the filler draw may
/// well seat the piece, and `DW0302`/`DW0360` still refuse at the build.
fn d_guarantee(r: &Reads, s: &mut Sink) -> Verdict {
    let (binding, findings) = crate::compiler::guarantee::check(campaign(r), r.get(PREFABS));
    s.examined(binding.line());
    s.warn_all(findings);
    Ok(())
}

/// An objective keeps the promise its prompt makes (`DW0860` to `DW0863`), a
/// stated clue names a text that exists (`DW1136`), the compass follows only
/// an announced objective (`DW1017`), a highlight lights a block or a body
/// (`DW1016`), and the press bodies and their answers (`DW1059`, `DW1051`,
/// `DW1052`) state what they bound.
fn d_promises(r: &Reads, s: &mut Sink) -> Verdict {
    let campaign = campaign(r);
    let (findings, binding) = crate::compiler::promise::check(campaign);
    s.examined(binding.line());
    s.warn_all(findings);
    let (findings, binding) = crate::compiler::clue::check(campaign);
    s.examined(binding.line());
    s.warn_all(findings);
    let (findings, binding) = crate::compiler::promise::check_compass(campaign);
    s.examined(binding.line());
    s.warn_all(findings);
    let (findings, binding) = crate::compiler::promise::check_highlights(campaign);
    s.examined(binding.line());
    s.warn_all(findings);
    let (_, press) = delvewright_dsl::press_checks(campaign);
    s.examined(press.bodies_line());
    s.examined(press.answers_line());
    Ok(())
}

/// spec-0050: the detail plan (`DW0842` to `DW0845`), what a bound piece
/// writes (`DW0987`, `DW0990`) and an aloft place's claim (`DW0990`). A
/// campaign with no plan states a zero rather than going quiet.
fn d_detail_plan(r: &Reads, s: &mut Sink) -> Verdict {
    let (campaign, prefabs) = (campaign(r), r.get(PREFABS));
    let (findings, binding) = crate::compiler::detail::check(campaign, prefabs);
    if campaign.detail_plan.is_some() || campaign.site_plan.is_some() {
        s.examined(binding.line());
    }
    s.warn_all(findings);
    let (findings, binding) =
        crate::compiler::detail::check_voids(campaign, prefabs, r.get(DOC_PREFABS_DIR));
    if campaign.detail_plan.is_some() {
        s.examined(binding.line());
    }
    s.warn_all(findings);
    if campaign.site_plan.is_some() {
        let (findings, binding) = crate::compiler::detail::check_aloft(campaign);
        s.examined(binding.line());
        s.warn_all(findings);
    }
    Ok(())
}

/// spec-0025: branch-complete narrative verification. Every declared branch
/// is enumerated and every static proof re-run under its flag assignment.
fn d_branches(r: &Reads, s: &mut Sink) -> Verdict {
    let (findings, binding) = crate::compiler::branch::check_branches_bound(campaign(r));
    s.examined(binding.line());
    s.examined(binding.search.line());
    s.examined(binding.deed_gates.line());
    s.warn_all(findings);
    Ok(())
}

/// spec-0108: an ending reads the run (`DW1029`, `DW1030`).
fn d_endings(r: &Reads, s: &mut Sink) -> Verdict {
    let (findings, binding) = crate::compiler::ending::check_bound(campaign(r));
    for line in binding.lines() {
        s.examined(line);
    }
    s.warn_all(findings);
    Ok(())
}

/// spec-0137: every line the journal can keep is shown in some story world
/// (`DW1104`).
fn d_recording(r: &Reads, s: &mut Sink) -> Verdict {
    let (findings, binding) = crate::compiler::recording::check(campaign(r));
    if binding.objectives > 0 {
        s.examined(binding.line());
    }
    s.warn_all(findings);
    Ok(())
}

/// A task the story loses is lost where a story world dates it (`DW1112`).
fn d_loss(r: &Reads, s: &mut Sink) -> Verdict {
    let (findings, binding) = crate::compiler::loss::check(campaign(r));
    if binding.sites > 0 {
        s.examined(binding.line());
    }
    s.warn_all(findings);
    Ok(())
}

/// spec-0031: a numeric gate is judged against the writes the path performs
/// before it (`DW0879`).
fn d_state_path(r: &Reads, s: &mut Sink) -> Verdict {
    let (findings, binding) = crate::compiler::statepath::check(campaign(r));
    s.examined(binding.line());
    s.warn_all(findings);
    Ok(())
}

/// `DW0982`: a declared name reaches a dialogue line or option only after the
/// play order has told the player what it is.
fn d_names_told(r: &Reads, s: &mut Sink) -> Verdict {
    let (findings, binding) = crate::compiler::telling::check_names_told_bound(campaign(r));
    s.examined(binding.line());
    s.warn_all(findings);
    Ok(())
}

/// `DW1060` (spec-0118 §6.4): a hidden way's secret is told by the shot that
/// shows it and by no string before it, in English and every sidecar.
fn d_secrets(r: &Reads, s: &mut Sink) -> Verdict {
    let (findings, binding) = crate::compiler::telling::check_secrets(campaign(r), &sidecars(r));
    s.examined(binding.line());
    s.warn_all(findings);
    Ok(())
}

/// `DW1026`: one named character is one body — no story state of any
/// configuration leaves two declarations that carry one name in the world at
/// once.
fn d_presence(r: &Reads, s: &mut Sink) -> Verdict {
    let (findings, binding) = crate::compiler::presence::check(campaign(r));
    s.examined(binding.line());
    s.warn_all(findings);
    Ok(())
}

/// `DW0890`: the approved hour is the built hour (spec-0061) — the rows of
/// `design.json`, the files under `design/`, and the skies the campaign's own
/// effects can reach.
fn d_design(r: &Reads, s: &mut Sink) -> Verdict {
    let (findings, binding, _) =
        crate::compiler::design::check(campaign(r), r.get(DOC_DESIGN_FILES));
    s.examined(binding.line());
    s.warn_all(findings);
    Ok(())
}

/// The censuses that raise nothing: every time value the campaign states as
/// the clock it resolves to (spec-0081 §5.5), the served view distance and
/// the site-plan lines judged against it (spec-0091), and what the grade did
/// (spec-0138 §8), each printed on every run, zeroes included.
fn d_census(r: &Reads, s: &mut Sink) -> Verdict {
    let campaign = campaign(r);
    for line in crate::compiler::clock::binding_lines(campaign) {
        s.examined(line);
    }
    s.examined(delvewright_dsl::viewdistance::checks(campaign, &mut Vec::new()).line());
    if let Some(grade) = delvewright_dsl::siteplan::grade::GradeBinding::of(campaign) {
        s.examined(grade.line());
    }
    Ok(())
}
