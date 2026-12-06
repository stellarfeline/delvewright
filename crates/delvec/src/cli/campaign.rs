//! `delvec validate`, `analyze`, `build` and `textures`: the subcommands that
//! act on a whole campaign, and the one loader and validation funnel every
//! subcommand that reads a campaign goes through.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use delvec::compiler::blockout::{Knob, Perturb};
use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit;
use delvec::compiler::load::{
    LoadedCampaign, load_campaign_dir, missing_stage_documents_diagnostic,
};
use delvec::compiler::plan::Plan;
use delvec::compiler::registry::PrefabRegistry;
use delvewright_dsl::{Diagnostic, DwCode};

use crate::EXIT_INTERNAL;
use crate::cli::report::{binding_notes, print_build_error, print_diags, report_binding_notes};

/// `DW0309`: a staged **body** — a stage-2 npc or a stage-5 actor alike —
/// declares a `skin.texture_id` for which the campaign ships no
/// `skins/<texture_id>.png`. Build-tier (exit 3). One rule with a
/// `world.textures[]` row's missing file (spec-0084 §6.4), so it is declared
/// once, beside that half.
const DW_SKIN_PNG_MISSING: DwCode = delvec::compiler::textures::DW_IMAGE_MISSING;

/// The parsed campaign plus everything the CLI commands share: prefab metadata,
/// the loaded campaign directory (stage bytes + l10n sidecars), the parsed l10n
/// sidecars, and the accumulated diagnostics (schema + referential + l10n).
pub(crate) struct Validated {
    pub(crate) campaign: delvewright_dsl::Campaign,
    pub(crate) prefabs: PrefabRegistry,
    pub(crate) loaded: delvec::compiler::load::LoadedCampaign,
    pub(crate) sidecars: BTreeMap<String, delvewright_dsl::L10nDoc>,
    /// The accumulated diagnostics — the list a verdict is read off.
    pub(crate) diags: Vec<Diagnostic>,
}

/// **Read a campaign directory, or say which of the two things went wrong.**
///
/// The four verbs that read a campaign directory (`validate` and everything
/// built on it, `l10n-inventory`, `edit`, `allocation`) each carried their own
/// copy of one error arm, and every copy said the same thing:
/// `internal error: cannot read campaign dir: <name>`, exit 10, no `DW` code.
/// That answer is right for exactly one of the two states it covered. A campaign
/// directory holding a document this process cannot open IS an internal
/// condition worth stopping hard on; a campaign directory that does not hold all
/// six stage documents yet is an author part-way through writing one, which is
/// the state the authoring skill puts them in on purpose.
///
/// So the two are told apart here, once, and the authoring state gets an ordinary
/// coded refusal ([`DW_STAGE_DOCUMENT_MISSING`]) at the validation tier. Nothing
/// else moves: an unreadable document, a bad encoding, a path that is not a
/// directory each print exactly what they printed, at exit 10.
///
/// The order matters and is deliberate. The missing-document question is asked
/// only **after** the load has failed, so a directory that loads is never
/// probed and no verb pays for a check on its success path.
pub(crate) fn load_or_refuse(campaign_dir: &Path, json: bool) -> Result<LoadedCampaign, u8> {
    match load_campaign_dir(campaign_dir) {
        Ok(l) => Ok(l),
        Err(e) => match missing_stage_documents_diagnostic(campaign_dir) {
            Some(d) => {
                print_diags(&[d], json);
                Err(1)
            }
            None => {
                eprintln!("internal error: cannot read campaign dir: {e}");
                Err(EXIT_INTERNAL)
            }
        },
    }
}

/// `delvec textures` (spec-0084 §5.2): one comparison sheet per declared texture.
pub(crate) fn run_textures(
    campaign_dir: &Path,
    out: &Path,
    textures: Option<&str>,
    json: bool,
) -> ExitCode {
    use delvec::compiler::textures;
    let loaded = match load_or_refuse(campaign_dir, json) {
        Ok(l) => l,
        Err(code) => return ExitCode::from(code),
    };
    let campaign = match delvec::compiler::load::parse_loaded(&loaded) {
        Ok(c) => c,
        Err(diags) => {
            print_diags(&diags, json);
            return ExitCode::from(1);
        }
    };
    let (rows, findings) =
        textures::resolve(&campaign, |p| loaded.textures.get(p).map(Vec::as_slice));
    if !findings.is_empty() {
        let diags: Vec<Diagnostic> = findings.iter().map(|f| f.diagnostic()).collect();
        print_diags(&diags, json);
        return ExitCode::from(1);
    }
    let jar = match delvec::compiler::view::cli::resolve_textures(textures) {
        Ok(j) => j,
        Err(d) => {
            d.print(json);
            return ExitCode::from(5);
        }
    };
    let assets = match delvec::compiler::view::assets::Assets::open(Path::new(&jar)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("textures: cannot open {jar}: {e}");
            return ExitCode::from(5);
        }
    };
    if let Err(e) = std::fs::create_dir_all(out) {
        eprintln!("textures: mkdir {}: {e}", out.display());
        return ExitCode::from(EXIT_INTERNAL);
    }
    for r in &rows {
        let vanilla_path = format!("assets/minecraft/textures/{}.png", r.path);
        let Some(vanilla) = assets.read(&vanilla_path) else {
            eprintln!(
                "textures: {jar} holds no `{vanilla_path}` — it is not the pinned client jar \
                 the census was derived from"
            );
            return ExitCode::from(5);
        };
        // The left half is vanilla's only if these are the bytes the census
        // measured — the same digest an override equal to vanilla is refused by.
        let got = {
            use sha2::{Digest, Sha256};
            Sha256::digest(&vanilla)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        };
        if got != r.vanilla.sha256 {
            eprintln!(
                "textures: `{vanilla_path}` in {jar} has sha256 {got}, and the census records \
                 {} — the jar is not the pinned {} client",
                r.vanilla.sha256,
                textures::census().minecraft
            );
            return ExitCode::from(5);
        }
        let Some(sheet) = textures::sheet(&vanilla, &r.png, r.vanilla.frame(), r.k) else {
            eprintln!("textures: `{}` did not decode for its sheet", r.id);
            return ExitCode::from(EXIT_INTERNAL);
        };
        let dest = out.join(format!("{}.png", r.id));
        if let Err(e) = std::fs::write(&dest, &sheet) {
            eprintln!("textures: write {}: {e}", dest.display());
            return ExitCode::from(EXIT_INTERNAL);
        }
        println!("{} — `{}` replaces `{}`", dest.display(), r.id, r.replaces);
    }
    eprintln!(
        "textures binding: {} sheet(s) written of {} row(s) declared, from {jar}",
        rows.len(),
        campaign.world.content.textures.len()
    );
    ExitCode::SUCCESS
}

/// The prefab library `--prefabs` names, read for a compiler verb. A path that
/// does not exist is refused at exit 1 as `DW1062` with the sentence
/// [`missing_library`](delvec::compiler::registry::missing_library) words; an
/// existing directory that cannot be read is an internal fault.
pub(crate) fn load_library(prefabs_dir: &Path, json: bool) -> Result<PrefabRegistry, u8> {
    if let Some(msg) = delvec::compiler::registry::missing_library(prefabs_dir) {
        let d = Diagnostic::new(
            delvec::compiler::registry::DW_NO_LIBRARY,
            "prefabs",
            prefabs_dir.display().to_string(),
            msg,
        );
        print_diags(std::slice::from_ref(&d), json);
        return Err(1);
    }
    PrefabRegistry::load_dir(prefabs_dir).map_err(|e| {
        eprintln!(
            "internal error: cannot read prefabs dir {}: {e}",
            prefabs_dir.display()
        );
        EXIT_INTERNAL
    })
}

/// Validate and return the parsed campaign + shared context (prefabs, loaded dir,
/// l10n sidecars) + diagnostics; prints diagnostics. Returns `Err(exit)` on
/// internal error.
pub(crate) fn validate_stage(
    campaign_dir: &Path,
    prefabs_dir: &Path,
    json: bool,
) -> Result<Validated, u8> {
    let loaded = load_or_refuse(campaign_dir, json)?;
    validate_loaded(loaded, prefabs_dir, json)
}

/// [`validate_stage`], its binding notes handed to the caller in `notes`
/// rather than printed: the same validation, the same diagnostics printed,
/// the same lines under "what this run examined". `delvec detail`'s battery
/// writes them to a file beside the campaign.
pub(crate) fn validate_stage_noting(
    campaign_dir: &Path,
    prefabs_dir: &Path,
    json: bool,
    notes: &mut Vec<String>,
) -> Result<Validated, u8> {
    let loaded = load_or_refuse(campaign_dir, json)?;
    validate_loaded_with(loaded, prefabs_dir, json, Some(notes), None)
}

/// [`validate_stage`], its document checks kept in `store` where their
/// traces verify (spec-0152 §10): `delvec build`'s.
fn validate_stage_stored(
    campaign_dir: &Path,
    prefabs_dir: &Path,
    json: bool,
    store: Option<&delvec::compiler::check::Store>,
) -> Result<Validated, u8> {
    let loaded = load_or_refuse(campaign_dir, json)?;
    validate_loaded_with(loaded, prefabs_dir, json, None, store)
}

/// [`validate_stage_noting`], its notes counted rather than printed: one
/// line states how many there are and the command that prints them for the
/// campaign `named` over the library `library`. What a verb that judges one place or draws one view prints in
/// place of the campaign's whole census, which is the same on every run over
/// it and about nothing that run changed.
pub(crate) fn validate_stage_counted(
    campaign_dir: &Path,
    prefabs_dir: &Path,
    json: bool,
    (named, library): (&Path, &Path),
) -> Result<Validated, u8> {
    let mut examined: Vec<String> = Vec::new();
    let v = validate_stage_noting(campaign_dir, prefabs_dir, json, &mut examined);
    if !examined.is_empty() {
        eprintln!(
            "-- what the validation examined: {} line(s), the campaign's census; `delvec \
             --prefabs {} validate {}` prints them",
            examined.len(),
            library.display(),
            named.display()
        );
    }
    v
}

/// [`validate_stage`] over an already-loaded (possibly augmented) campaign —
/// split out so `delvec edit` can validate a script with a candidate batch
/// appended before anything touches the campaign directory.
pub(super) fn validate_loaded(
    loaded: delvec::compiler::load::LoadedCampaign,
    prefabs_dir: &Path,
    json: bool,
) -> Result<Validated, u8> {
    validate_loaded_with(loaded, prefabs_dir, json, None, None)
}

fn validate_loaded_with(
    loaded: delvec::compiler::load::LoadedCampaign,
    prefabs_dir: &Path,
    json: bool,
    notes: Option<&mut Vec<String>>,
    store: Option<&delvec::compiler::check::Store>,
) -> Result<Validated, u8> {
    let prefabs = load_library(prefabs_dir, json)?;

    match delvec::compiler::load::parse_loaded(&loaded) {
        Ok(campaign) => {
            // spec-0144 §6: a stack's `enchantments` names a pinned
            // enchantment or one of the campaign's own (`DW0433`).
            let enchantments =
                delvec::compiler::authored::content::Enchantments::of(&campaign, &loaded.content);
            // The document checks are the first group of the bench's registry:
            // every finding, and every line stating what a check examined
            // (counts, zeroes included — `CLAUDE.md`'s vacuity rule), comes
            // from there. The examined lines are held back until the author's
            // findings are out, under a heading, unchanged.
            let emit::DocumentFindings {
                findings: mut diags,
                examined,
                sidecars,
            } = emit::validate_on_bench_stored(
                &campaign,
                &prefabs,
                &enchantments,
                &loaded,
                prefabs_dir,
                store,
            );
            // spec-0151 §8: every finding of the document checks under the
            // campaign's declared intents.
            delvewright_dsl::under_intents(&mut diags, &campaign.world.content.declared_intents());
            print_diags(&diags, json);
            match notes {
                Some(notes) => *notes = binding_notes(&campaign, &examined),
                None => report_binding_notes(&campaign, &examined),
            }
            Ok(Validated {
                campaign,
                prefabs,
                loaded,
                sidecars,
                diags,
            })
        }
        Err(diags) => {
            print_diags(&diags, json);
            Err(1)
        }
    }
}

/// Whether any diagnostic refuses: its code's kind is not `report`, or it is a
/// `report` whose intent the campaign declares (spec-0151 §7).
/// Whether `diags` holds an error of the validity kind: a document the build
/// has nothing to derive from (spec-0151 §3).
pub(crate) fn has_validity_error(diags: &[Diagnostic]) -> bool {
    let declared = delvewright_dsl::diagnostic::declared();
    diags.iter().any(|d| {
        d.severity() == delvewright_dsl::Severity::Error
            && declared.iter().any(|c| {
                c.code == d.code && matches!(c.kind, delvewright_dsl::diagnostic::Kind::Validity)
            })
    })
}

pub(crate) fn has_error(diags: &[Diagnostic]) -> bool {
    diags
        .iter()
        .any(|d| d.severity() == delvewright_dsl::Severity::Error)
}

pub(crate) fn run_validate(campaign_dir: &Path, prefabs_dir: &Path, json: bool) -> ExitCode {
    match validate_stage(campaign_dir, prefabs_dir, json) {
        Ok(v) if !has_error(&v.diags) => ExitCode::SUCCESS,
        Ok(_) => ExitCode::from(1),
        Err(code) => ExitCode::from(code),
    }
}

/// `delvec names` (spec-0144 §4): every name the campaign offers its authored
/// content, so a name is handed and never typed.
pub(crate) fn run_names(campaign_dir: &Path, prefabs_dir: &Path, json: bool) -> ExitCode {
    let loaded = match load_or_refuse(campaign_dir, json) {
        Ok(l) => l,
        Err(code) => return ExitCode::from(code),
    };
    let campaign = match delvec::compiler::load::parse_loaded(&loaded) {
        Ok(c) => c,
        Err(diags) => {
            print_diags(&diags, json);
            return ExitCode::from(1);
        }
    };
    let prefabs = match load_library(prefabs_dir, json) {
        Ok(p) => p,
        Err(code) => return ExitCode::from(code),
    };
    let offers = delvec::compiler::authored::content::offers(&campaign, &prefabs, &loaded.content);
    let rows: Vec<&delvec::compiler::authored::names::Offer> = offers.rows().collect();
    // spec-0148 §13: the block each piece places at each point anchor, read
    // from the piece's structure, for the entry clauses a `pos` row offers.
    let mut at_anchor: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for pid in delvec::compiler::authored::names::campaign_prefabs(&campaign, &prefabs) {
        let Some(meta) = prefabs.get(&pid) else {
            continue;
        };
        let Some(file) = meta.structure.as_ref().map(|s| s.file.clone()) else {
            continue;
        };
        let Ok(st) = delvec::compiler::view::nbt::parse_structure(&prefabs_dir.join(&file)) else {
            continue;
        };
        for (name, anchor) in &meta.anchors {
            let Some(pos) = anchor.pos else { continue };
            if let Some((_, i)) = st.blocks.iter().find(|(c, _)| *c == pos)
                && let Some(state) = st.palette.get(*i)
            {
                let v = at_anchor.entry(name.clone()).or_default();
                if !v.contains(state) {
                    v.push(state.clone());
                }
            }
        }
    }
    let entries = |o: &delvec::compiler::authored::names::Offer| -> Vec<(String, String)> {
        if o.kind != delvec::compiler::authored::names::NameKind::Pos {
            return Vec::new();
        }
        at_anchor
            .get(&o.id)
            .map(|b| delvec::compiler::authored::names::entry_rows(&o.id, b))
            .unwrap_or_default()
    };
    if json {
        let arr: Vec<serde_json::Value> = rows
            .iter()
            .map(|o| {
                let mut v = serde_json::json!({
                    "name": o.text(),
                    "kind": o.kind.word(),
                    "id": o.id,
                    "shape": o.kind.shape(),
                    "declared": o.declared,
                });
                let e = entries(o);
                if !e.is_empty() {
                    v["entries"] = serde_json::Value::Array(
                        e.into_iter()
                            .map(
                                |(clause, how)| serde_json::json!({ "clause": clause, "how": how }),
                            )
                            .collect(),
                    );
                }
                v
            })
            .collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::Value::Array(arr)).expect("serializes")
        );
    } else {
        for o in &rows {
            println!("{}\t{}\t{}", o.text(), o.kind.shape(), o.declared);
            for (clause, how) in entries(o) {
                println!("\t{clause}\t{how}");
            }
        }
    }
    eprintln!("names: {} name(s) offered", rows.len());
    ExitCode::SUCCESS
}

pub(crate) fn run_analyze(campaign_dir: &Path, prefabs_dir: &Path, json: bool) -> ExitCode {
    let v = match validate_stage(campaign_dir, prefabs_dir, json) {
        Ok(v) => v,
        Err(code) => return ExitCode::from(code),
    };
    if has_error(&v.diags) {
        return ExitCode::from(1);
    }
    let adiags = emit::analyze_on_bench(&v.campaign, &v.prefabs);
    print_diags(&adiags, json);
    // spec-0137 §9: the reviewer's table of what the journal keeps.
    if !json {
        for line in delvec::compiler::recording::review_table(&v.campaign) {
            eprintln!("{line}");
        }
    }
    if has_error(&adiags) {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    }
}

/// Read the `.nbt` bytes of every structure the plan places. Shared by `build`
/// and the spec-0015 view commands so all three see the same world.
pub(crate) fn read_structures(
    plan: &Plan,
    prefabs: &PrefabRegistry,
    prefabs_dir: &Path,
    json: bool,
) -> Result<BTreeMap<String, Vec<u8>>, u8> {
    read_structures_over(plan, prefabs, prefabs_dir, &BTreeMap::new(), json)
}

/// [`read_structures`] with `overlay`'s bytes standing in for the files it
/// names: the pieces a run holds in memory and has not written (`delvec
/// detail --check`), read in place of the library's copies.
pub(crate) fn read_structures_over(
    plan: &Plan,
    prefabs: &PrefabRegistry,
    prefabs_dir: &Path,
    overlay: &BTreeMap<String, Vec<u8>>,
    json: bool,
) -> Result<BTreeMap<String, Vec<u8>>, u8> {
    let mut structures: BTreeMap<String, Vec<u8>> = overlay.clone();
    // The horizon surround's tiles first: the compiler GENERATED those bytes, so
    // their `structure_file` keys name nothing on disk and the loop below would
    // fail to find every one of them. Inserted first so a prefab that somehow
    // shared a filename would still win — a file an author shipped is never
    // silently replaced by one the engine made up.
    if let Some(surround) = &plan.surround {
        for (file, bytes) in &surround.structures {
            structures
                .entry(file.clone())
                .or_insert_with(|| bytes.clone());
        }
    }
    // Placed pieces, plus any structure a stage-7 `fragment` verb stamps that
    // no piece placed (spec-0017) — the replay needs those bytes too.
    let mut files: Vec<String> = Vec::new();
    for area in &plan.areas {
        for template in area.pieces.iter().flat_map(|p| &p.templates) {
            files.push(template.structure_file.clone());
        }
    }
    files.extend(delvec::compiler::edit::fragment_structure_files(
        plan.campaign,
        prefabs,
    ));
    for file in files {
        {
            if structures.contains_key(&file) {
                continue;
            }
            let path = prefabs_dir.join(&file);
            match std::fs::read(&path) {
                Ok(bytes) => {
                    structures.insert(file.clone(), bytes);
                }
                Err(e) => {
                    print_build_error(
                        delvec::compiler::plan::DW_BUILD,
                        &format!(
                            "cannot read prefab structure file `{}`: {e} — the prefab metadata \
                             points at an `.nbt` that is missing or unreadable in the prefabs dir. \
                             Restore the file or fix the metadata path (prefab-library issue)",
                            path.display()
                        ),
                        json,
                    );
                    return Err(3);
                }
            }
        }
    }
    // The templates are the size their metadata says they are (`DW0803`).
    //
    // Bound here as well as inside `emit::build_with_warnings`, and the second
    // binding is the point: this function is the ONE place every CLI consumer
    // of prefab bytes passes through — `build`, `frames --campaign`, `viewer` and
    // `blocking-chart` — and a review artifact drawn from a stale tile is a
    // picture that lies, which is worse than a datapack that does not build.
    // The check is pure, so running it twice on the build path costs a walk and
    // reports the same verdict.
    if let Err(delvec::compiler::emit::BuildFailure::Diagnostic { code, message }) =
        delvec::compiler::emit::check_template_extents(plan, &structures)
    {
        print_build_error(code, &message, json);
        return Err(3);
    }
    Ok(structures)
}

/// **A perturbed build is structurally unable to produce a tree.**
///
/// `--out` and `--perturb` are declared as conflicting arguments, so this pair
/// has exactly two inhabited shapes and the parser refuses the other two: an
/// ordinary build carrying a directory, or a demonstration carrying a defect and
/// no directory at all. It is a type here rather than two `Option`s and a
/// comment because the guarantee is worth stating in a form a reader cannot
/// misread: the perturbed arm has nowhere to write, so it does not decline to
/// write a tree — it has no path to write one to. No tree means no
/// `manifest.json`, and `tools/creator/staging-gate.py` fingerprints a build by hashing
/// exactly that file: *a tree with no manifest has no identity and therefore
/// cannot be admitted at all*.
enum BuildKind<'a> {
    /// The build as it ships, or a look at it (spec-0151 §4).
    Ship(&'a Path, emit::Mode),
    /// The derivation asked for a named defect, so its observer can be watched.
    Demonstrate(Knob, Perturb),
    /// The build, of which only the load world (`validation/worlds/at-load`)
    /// is written, to the directory named (`delvec written-world`).
    LoadWorld(&'a Path),
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn run_build(
    campaign_dir: &Path,
    out: Option<&Path>,
    perturb: &[Knob],
    perturb_place: Option<&str>,
    look: bool,
    cold: bool,
    prefabs_dir: &Path,
    lang: &str,
    json: bool,
) -> ExitCode {
    let mode = if look {
        emit::Mode::Look
    } else {
        emit::Mode::Proven
    };
    let kind = match resolve_build_kind(out, perturb, perturb_place, mode) {
        Ok(k) => k,
        Err(msg) => {
            eprintln!("error: {msg}");
            return ExitCode::from(1);
        }
    };
    // A proven build keeps its proofs and the reach bank beside the campaign
    // (spec-0151 §10.9); `--cold` reads neither and overwrites both. A look
    // reads and keeps the stored derivations alone (spec-0152 §4), and no
    // check's trace and no reach bank. A perturbed build reads and writes no
    // store.
    let store = matches!(kind, BuildKind::Ship(..))
        .then(|| delvec::compiler::check::Store::of_campaign(campaign_dir, cold));
    if matches!(kind, BuildKind::Ship(_, emit::Mode::Proven)) {
        delvec::compiler::nav::default_reach_cache(campaign_dir.join(crate::detail::REACH_BANK));
        if cold {
            delvec::compiler::nav::reach_cache_cold();
        }
    }
    // What the build spent (spec-0152 §11), written beside the campaign
    // when it ends; its line is the build's last.
    if matches!(kind, BuildKind::Ship(..)) {
        delvec::compiler::check::cost::write_to(campaign_dir.join(".out").join("build-cost.json"));
    }
    build_with_store(campaign_dir, kind, prefabs_dir, lang, json, store.as_ref())
}

/// `delvec written-world <campaign> -o <dir>`: the build, in memory, of which
/// the load world is written under `dir` — the world `delvec build` writes as
/// `validation/worlds/at-load`, byte for byte, because it is that world.
pub(crate) fn run_written_world(
    campaign_dir: &Path,
    out: &Path,
    prefabs_dir: &Path,
    json: bool,
) -> ExitCode {
    build_with_store(
        campaign_dir,
        BuildKind::LoadWorld(out),
        prefabs_dir,
        delvewright_dsl::CANONICAL_LANG,
        json,
        None,
    )
}

fn build_with_store(
    campaign_dir: &Path,
    kind: BuildKind<'_>,
    prefabs_dir: &Path,
    lang: &str,
    json: bool,
    store: Option<&delvec::compiler::check::Store>,
) -> ExitCode {
    let look = matches!(kind, BuildKind::Ship(_, emit::Mode::Look));
    // The document checks are a proven build's: a look hands them no store.
    let v = match validate_stage_stored(campaign_dir, prefabs_dir, json, store.filter(|_| !look)) {
        Ok(v) => v,
        Err(code) => return ExitCode::from(code),
    };
    // A look stops at a document it has nothing to derive from — a finding
    // of the validity kind (spec-0151 §3) — and judges nothing else: every
    // other finding is a check's, and a look runs none.
    if (look && has_validity_error(&v.diags)) || (!look && has_error(&v.diags)) {
        return ExitCode::from(1);
    }
    // spec-0151 §9: what validation reported is the craft report's first rows.
    let mut reports = delvec::compiler::craft::Craft::new();
    reports.report(v.diags.iter().cloned());
    let Validated {
        campaign,
        prefabs,
        loaded,
        sidecars,
        ..
    } = v;
    if !look {
        let adiags = emit::analyze_on_bench_stored(&campaign, &prefabs, store);
        print_diags(&adiags, json);
        if has_error(&adiags) {
            if let Some(store) = store {
                write_proof_ledger(campaign_dir, store, None);
            }
            return ExitCode::from(2);
        }
        reports.report(adiags);
    }

    // **Every approved picture is answered** (`DW0900`, spec-0070), and the
    // record's own rule read by the run that consumes it (`DW0721`). Here —
    // after validation and analysis, before a piece is seated and before
    // anything is written under `-o` — because the two documents are already in
    // hand, and a refusal at this point leaves the creator's previous build tree
    // on disk, which is what `delvec cameras`' quick frames need to place the
    // camera the refusal asks for. Not at validation: every view command
    // validates first, so a validation-tier refusal would refuse the instrument.
    {
        let mut answered = delvec::compiler::design::answered(&campaign, &loaded.design_files);
        delvewright_dsl::under_intents(&mut answered, &campaign.world.content.declared_intents());
        print_diags(&answered, json);
        if has_error(&answered) {
            return ExitCode::from(3);
        }
        reports.report(answered);
    }

    // A perturbation naming a place no box declares would derive a perfectly
    // clean map, and the run would then report an observer that failed to
    // observe — a true sentence about the wrong thing. So the name is checked
    // against the site plan's own boxes, which is the one authority for what a
    // place is, before anything is derived.
    if let BuildKind::Demonstrate(knob, p) = &kind
        && let Some(place) = p.place()
    {
        let declared: Vec<&str> = campaign
            .site_plan
            .as_ref()
            .map(|sp| sp.content.boxes.iter().map(|b| b.node.0.as_str()).collect())
            .unwrap_or_default();
        if !declared.contains(&place) {
            eprintln!(
                "error: --perturb {} --perturb-place `{place}`: this campaign's site plan \
                 declares no such place. It declares {}: {}",
                knob.name(),
                declared.len(),
                if declared.is_empty() {
                    "(this campaign has no site plan, so there is no derivation to perturb)"
                        .to_string()
                } else {
                    declared.join(", ")
                }
            );
            return ExitCode::from(1);
        }
    }

    // i18n: resolve the requested build language. `en` is the implicit canonical
    // build; any other code must be declared in world.json (coverage already
    // validated above). An undeclared `--lang` is a validation-class rejection of
    // the requested build (exit 1, spec-0002).
    let is_english = lang == delvewright_dsl::CANONICAL_LANG;
    // The act check reads the English, which the localisation below replaces.
    let act_binding = delvec::compiler::telling::check_acts(&campaign).1;
    let mut campaign = campaign;
    if !is_english {
        if !campaign.world.content.languages.iter().any(|l| l == lang) {
            eprintln!(
                "error: --lang `{lang}` is not a declared language (world.json declares: {:?}); \
                 `en` is always available",
                campaign.world.content.languages
            );
            return ExitCode::from(1);
        }
        let Some(doc) = sidecars.get(lang) else {
            eprintln!("error: no l10n/{lang}.json sidecar for declared language `{lang}`");
            return ExitCode::from(1);
        };
        // Swap every player-visible string to the target language, then record the
        // sidecar as a build input (manifest provenance) for the non-en build.
        delvewright_dsl::localize(&mut campaign, &doc.content);
    }
    let build_lang = if is_english { None } else { Some(lang) };
    // i18n v2 (spec-0029): the DEFAULT build ships every declared language and lets
    // the client choose, so each authored string travels to emission carrying its
    // l10n key and becomes `{"translate": key, "fallback": english}`. A `--lang`
    // bake is the unchanged single-language artifact (spec-0029 §4): its strings
    // were already swapped above, so it is emitted as literals exactly as before.
    if is_english {
        delvewright_dsl::tag_translatables(&mut campaign);
    }
    // A baked skin lands in the client's texture space, which is shared exactly as
    // the language table is: every body's texture is rewritten to this delve's own
    // id here, once, so no emitter and no bake can ship a face under a name another
    // delve answers. Unconditional — a `--lang` build ships the same pack. The map
    // back to the authored id is what finds the PNG on disk below.
    let skin_sources = delvewright_dsl::namespace_skin_textures(&mut campaign);

    // The one caller of `Plan::build_with` outside a test, and the ordinary arm
    // is still `Plan::build` — the constructor that passes `Perturb::none()` as
    // a literal — so a build with no `--perturb` reaches the derivation through
    // exactly the code path it always did.
    let built = match &kind {
        // A look plans as derived (spec-0151 §3): what the plan could not
        // derive is counted by the look build, never refused.
        BuildKind::Ship(_, emit::Mode::Look) => Plan::derive(&campaign, &prefabs),
        BuildKind::Ship(..) | BuildKind::LoadWorld(_) => Plan::build(&campaign, &prefabs),
        BuildKind::Demonstrate(knob, p) => {
            eprintln!(
                "perturbed build: the derivation is asked for `{}` ({}{}); the observer this \
                 defect is documented to redden is {}. This run writes NO output tree.",
                knob.name(),
                knob.blurb(),
                p.place().map(|n| format!(" at `{n}`")).unwrap_or_default(),
                knob.documented_code(),
            );
            Plan::build_with(&campaign, &prefabs, p.clone())
        }
    };
    let plan = match built.map(|p| {
        p.with_design_files(loaded.design_files.clone())
            .with_act_binding(act_binding)
    }) {
        Ok(p) => p,
        Err(e) => {
            // Advisories raised before the failure and explaining it (`DW0498`:
            // the pool draw behind an ambiguous-anchor `DW0305`) print first —
            // the cause above the symptom.
            print_diags(&e.warnings, json);
            print_build_error(e.failure.code, &e.failure.message, json);
            return ExitCode::from(3);
        }
    };

    // read the structure .nbt bytes referenced by placements
    let structures = match read_structures(&plan, &prefabs, prefabs_dir, json) {
        Ok(s) => s,
        Err(code) => return ExitCode::from(code),
    };

    let skins = match read_skins(campaign_dir, &campaign, &skin_sources, json) {
        Ok(s) => s,
        Err(code) => return ExitCode::from(code),
    };

    let tree = CommandTree::v1_21_11();
    delvec::compiler::notes::mark("validated, analysed, planned: emit starts");
    let mode = match &kind {
        BuildKind::Ship(_, m) => *m,
        _ => emit::Mode::Proven,
    };
    let output = match emit::build_stored(
        &plan,
        &loaded.inputs,
        &structures,
        &tree,
        &prefabs,
        build_lang,
        &skins,
        mode,
        reports,
        store,
    ) {
        Ok((o, warnings)) => {
            delvec::compiler::notes::mark("emit returned");
            // Advisory build-tier findings (stage-7 edit replay: DW0353/DW0354).
            // Printed exactly like the validation-tier warnings, and like them
            // they never change the exit code.
            print_diags(&warnings, json);
            // The last binding line (spec-0149 §9): the state of each premise,
            // the one line of the build that reads the campaign's trial ledger.
            // No byte of the tree depends on it.
            delvec::compiler::notes::say(delvec::trial::build_line(&o, campaign_dir));
            o
        }
        Err(emit::BuildFailure::Validation(errors)) => {
            eprintln!(
                "build failure: {} emitted command(s) failed validation:",
                errors.len()
            );
            for e in errors.iter().take(20) {
                eprintln!("  {}: {}", e.reason, e.line);
            }
            if let Some(store) = store {
                write_proof_ledger(campaign_dir, store, None);
            }
            return ExitCode::from(3);
        }
        Err(emit::BuildFailure::Diagnostic { code, message }) => {
            // The tier is the code's own ([`ExitTier`]) — an analysis-tier
            // refusal (exit 2) says the CONTENT is the defect, a build-tier one
            // (exit 3) says the compiler could not produce a tree. It used to be
            // re-derived here from the code's spelling, in a copy of the same
            // expression this verb, `edit` and `edit --check` each kept.
            print_build_error(code, &message, json);
            if let Some(store) = store {
                write_proof_ledger(campaign_dir, store, None);
            }
            if let BuildKind::Demonstrate(knob, _) = &kind {
                let got = code.to_string();
                eprintln!(
                    "perturbed build: the observer REFUSED the derivation's `{}` defect. The \
                     build stops at the FIRST refusal, {got}{}. No output tree was written.",
                    knob.name(),
                    if got == knob.documented_code() {
                        ", which is the code this knob is documented to redden".to_string()
                    } else {
                        format!(
                            "; this knob is documented to redden {} — the battery's refusal \
                             line above names every rule that saw the defect, and one \
                             derivation defect is routinely seen by two of them",
                            knob.documented_code()
                        )
                    }
                );
            }
            return ExitCode::from(code.exit_tier().exit_status());
        }
    };

    // **The demonstration's own verdict, and the only place a perturbed run can
    // reach with a datapack in hand.** Getting here means the derivation built
    // the named defect and every observer passed it — which is the failure the
    // whole facility exists to be able to see, so it is a refusal rather than a
    // success, and the output is dropped unwritten. `BuildKind::Demonstrate`
    // carries no path, so this is a statement about what did not happen rather
    // than a decision not to do it.
    let out = match kind {
        BuildKind::Ship(out, _) => out,
        BuildKind::LoadWorld(dir) => return write_load_world(&output, dir, json),
        BuildKind::Demonstrate(knob, p) => {
            eprintln!(
                "perturbed build: the derivation was asked for `{}`{} and produced a datapack that \
                 NOTHING refused — {} did not fire, and neither did any other build-tier \
                 check. Either this campaign has nothing for that defect to damage, or an \
                 observer that claims to read the built bytes is reciting the arithmetic that \
                 laid them. The output was discarded; a perturbed run has no `--out` to write \
                 to.",
                knob.name(),
                p.place().map(|n| format!(" at `{n}`")).unwrap_or_default(),
                knob.documented_code(),
            );
            return ExitCode::from(3);
        }
    };

    // The directory holds exactly this build afterwards, or nothing in it moves
    // (`delvec::outdir`, `DW0967`).
    delvec::compiler::notes::mark("output: writing the tree");
    match delvec::outdir::replace(out, &output) {
        Ok(done) => {
            if let Some(line) = done.summary(out) {
                eprintln!("{line}");
            }
        }
        Err(delvec::outdir::OutError::NotOwned(why)) => {
            let code = delvec::outdir::DW_OUTPUT_NOT_OWNED;
            print_build_error(code, &why, json);
            return ExitCode::from(code.exit_tier().exit_status());
        }
        Err(delvec::outdir::OutError::Internal(why)) => {
            eprintln!("internal error: cannot write output: {why}");
            return ExitCode::from(EXIT_INTERNAL);
        }
        Err(delvec::outdir::OutError::Io(e)) => {
            eprintln!("internal error: cannot write output: {e}");
            return ExitCode::from(EXIT_INTERNAL);
        }
    }
    if let Some(store) = store {
        write_proof_ledger(campaign_dir, store, Some(&output));
    }
    ExitCode::SUCCESS
}

/// The proof ledger (spec-0151 §10.9), `<campaign>/.out/proof-ledger.json`,
/// and the build's `proofs:` line, its last — for a refused build too, which
/// has no manifest and whose last check is the one that refused. The line
/// ends with the chain measure's derivations (spec-0152 §9), which count
/// the packs this build read, as `ran` counts the checks it ran: a check
/// kept reads no pack.
fn write_proof_ledger(
    campaign_dir: &Path,
    store: &delvec::compiler::check::Store,
    output: Option<&emit::BuildOutput>,
) {
    use sha2::{Digest, Sha256};
    let manifest = output.and_then(|o| o.get("manifest.json")).map(|b| {
        Sha256::digest(b)
            .iter()
            .map(|x| format!("{x:02x}"))
            .collect::<String>()
    });
    let path = campaign_dir.join(".out").join("proof-ledger.json");
    let mut bytes =
        serde_json::to_vec_pretty(&store.ledger(manifest.as_deref())).expect("json serializes");
    bytes.push(b'\n');
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Err(e) = std::fs::write(&path, bytes) {
        eprintln!(
            "note: the proof ledger was not written to {}: {e}",
            path.display()
        );
    }
    eprintln!(
        "{}; {}",
        store.line(),
        delvec::compiler::chain::measure_line()
    );
}

/// Write the load world of a build's output under `dir`: every file under
/// `validation/worlds/at-load/`, the directory emptied of a previous world's
/// region and entity files first.
fn write_load_world(output: &emit::BuildOutput, dir: &Path, json: bool) -> ExitCode {
    const PREFIX: &str = "validation/worlds/at-load/";
    let files: Vec<(&str, &Vec<u8>)> = output
        .iter()
        .filter_map(|(k, v)| k.strip_prefix(PREFIX).map(|rel| (rel, v)))
        .collect();
    if files.is_empty() {
        eprintln!("internal error: the build wrote no load world under {PREFIX}");
        return ExitCode::from(EXIT_INTERNAL);
    }
    let write = || -> std::io::Result<()> {
        for sub in ["region", "entities"] {
            let d = dir.join(sub);
            if d.is_dir() {
                for e in std::fs::read_dir(&d)? {
                    let p = e?.path();
                    if p.extension().is_some_and(|x| x == "mca") {
                        std::fs::remove_file(p)?;
                    }
                }
            }
        }
        for (rel, bytes) in &files {
            let p = dir.join(rel);
            if let Some(parent) = p.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(p, bytes)?;
        }
        Ok(())
    };
    if let Err(e) = write() {
        eprintln!("internal error: cannot write {}: {e}", dir.display());
        return ExitCode::from(EXIT_INTERNAL);
    }
    let abs = std::path::absolute(dir).unwrap_or_else(|_| dir.to_path_buf());
    if json {
        println!(
            "{}",
            serde_json::json!({ "world": abs.display().to_string(), "key": "at-load", "files": files.len() })
        );
    }
    eprintln!(
        "written world: at-load, {} file(s) -> {}",
        files.len(),
        abs.display()
    );
    ExitCode::SUCCESS
}

/// Which of the two builds this invocation is, or why it is neither.
///
/// `clap` already refuses `--out` beside `--perturb` and refuses a knob it does
/// not know, so what is left here is the arity — `--perturb` is a `Vec` so that
/// a second one is an ERROR rather than the silent last-wins a `Option` would
/// give, which on a defect-injection flag is the shape that reports a
/// demonstration of the knob nobody asked about — and the place, which three of
/// the knobs need and the other three refuse.
fn resolve_build_kind<'a>(
    out: Option<&'a Path>,
    perturb: &[Knob],
    place: Option<&str>,
    mode: emit::Mode,
) -> Result<BuildKind<'a>, String> {
    if mode == emit::Mode::Look && !perturb.is_empty() {
        return Err(
            "`--look` runs no check, and `--perturb` exists to watch one refuse".to_string(),
        );
    }
    let knob = match perturb {
        [] => {
            let out = out.ok_or_else(|| {
                "`--out` is required for a build that is not perturbed".to_string()
            })?;
            if place.is_some() {
                return Err(
                    "`--perturb-place` names the place `--perturb` damages, and this \
                            run asks for no perturbation"
                        .to_string(),
                );
            }
            return Ok(BuildKind::Ship(out, mode));
        }
        [one] => *one,
        many => {
            return Err(format!(
                "`--perturb` takes exactly one knob and this run names {}: {}. One defect per \
                 run is what makes the refusal attributable — two at once and the code that \
                 fires says nothing about which defect it saw",
                many.len(),
                many.iter().map(|k| k.name()).collect::<Vec<_>>().join(", ")
            ));
        }
    };
    match (knob.takes_place(), place) {
        (true, None) => Err(format!(
            "`--perturb {}` damages ONE place and this run names none — add `--perturb-place \
             <place>`",
            knob.name()
        )),
        (false, Some(p)) => Err(format!(
            "`--perturb {}` damages the whole derivation, not one place, so `--perturb-place \
             {p}` would decide nothing. The knobs that take a place are: {}",
            knob.name(),
            Knob::ALL
                .iter()
                .filter(|k| k.takes_place())
                .map(|k| k.name())
                .collect::<Vec<_>>()
                .join(", ")
        )),
        (_, p) => Ok(BuildKind::Demonstrate(
            knob,
            knob.perturb(p)
                .expect("the arity was just checked against `takes_place`"),
        )),
    }
}

/// Read the skin PNGs every staged **body** references (spec-0009 bake). The PNG
/// lives in the campaign dir at `skins/<texture_id>.png`; a missing one is a
/// build error (`DW0309`), not a silent skip. Shared by `build` and by `edit`'s
/// build-tier proof run — the editor must prove exactly what `build` proves.
///
/// **Enumerated from [`delvewright_dsl::body_skin_sites`], never from one
/// stage's list.** This walked `campaign.npcs.content.npcs` by hand, so a
/// stage-5 actor's skin was read into its summon
/// (`profile:{texture:"delvewright:npc/<id>"}`), shipped in a resource pack that
/// carried no such texture, and refused by nothing: deleting an npc's PNG exited
/// 3 with `DW0309` while deleting an actor's built green. A skin is a property
/// of a body, so the walk is over bodies.
///
/// One texture is read once however many bodies name it — a character and the
/// puppet that plays it are one face.
///
/// **Keyed by the pack texture id, read from the authored one.** The campaign
/// reaching here has been through `dsl::namespace_skin_textures`, so every body's
/// `texture_id` is this delve's own id (`<campaign_id>/<authored>`) and `sources`
/// is the map back to what the creator wrote — which is what `skins/<id>.png` is
/// named after. The returned map is keyed the way the pack must write it, so the
/// archive path and the texture the summon points at are one id.
pub(crate) fn read_skins(
    campaign_dir: &Path,
    campaign: &delvewright_dsl::Campaign,
    sources: &BTreeMap<String, String>,
    json: bool,
) -> Result<BTreeMap<String, Vec<u8>>, u8> {
    let mut skins: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for site in delvewright_dsl::body_skin_sites(campaign) {
        if skins.contains_key(&site.skin.texture_id) {
            continue;
        }
        // Total by construction: both callers rewrite before they read. The
        // identity fallback is what an un-namespaced campaign would mean, not a
        // repair of one.
        let authored = sources
            .get(&site.skin.texture_id)
            .map(String::as_str)
            .unwrap_or(site.skin.texture_id.as_str());
        let path = campaign_dir.join("skins").join(format!("{authored}.png"));
        match std::fs::read(&path) {
            Ok(bytes) => {
                skins.insert(site.skin.texture_id.clone(), bytes);
            }
            Err(e) => {
                print_build_error(
                    DW_SKIN_PNG_MISSING,
                    &format!(
                        "cannot read skin PNG `{}`: {e} — `{}` declares `skin.texture_id` \
                         `{authored}` at `{}` `{}`, but the campaign has no matching \
                         `skins/<texture_id>.png`. A body that declares a skin ships as a \
                         mannequin pointing at `delvewright:npc/{}` — this delve's own texture \
                         id — and the resource pack is where that texture comes from. Add the \
                         PNG at that path, or remove the `skin`",
                        path.display(),
                        site.body.id(),
                        site.body.stage(),
                        site.path,
                        site.skin.texture_id,
                    ),
                    json,
                );
                return Err(3);
            }
        }
    }
    Ok(skins)
}
