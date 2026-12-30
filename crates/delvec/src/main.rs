//! `delvec` — the delve creator: the one binary the engine ships (ADR-0023
//! §3). Everything a creator runs is a subcommand of it. The compiler's own
//! surface (spec-0002) is declared here; the CPU render arms are flattened in
//! from the compiler library; the grammar, prefab-admission, schematic,
//! playtest-harvest and GPU-render surfaces are mounted from their crates'
//! `cli` modules, each named for the object it acts on.
//!
//! Exit codes of the compiler's surface: `0` ok · `1` validation failure · `2`
//! analysis failure · `3` build failure · `≥10` internal error. A mounted
//! surface keeps its own exit-code table, documented on its `cli` module.

use std::path::PathBuf;
use std::process::ExitCode;

mod cli;
mod detail;

use clap::{Parser, Subcommand};
use delvec::compiler::blockout::Knob;
use delvec::compiler::{DELVEC_VERSION, DSL_VERSION, MC_VERSION};

use crate::cli::campaign::{run_analyze, run_build, run_names, run_textures, run_validate};
use crate::cli::document::{run_allocation, run_codes, run_fmt, run_schema, schema_stage_help};
use crate::cli::edit::{EditAction, run_edit};
use crate::cli::l10n::{run_l10n_apply, run_l10n_inventory};
use crate::cli::metrics::{RigAction, run_calibrate, run_metrics, run_rig_describe};
use crate::cli::view::{
    FramesCampaignArgs, camera_stands, run_blocking_chart, run_frames_campaign,
};

/// Internal-error exit code (spec-0002: ≥10).
pub(crate) const EXIT_INTERNAL: u8 = 10;

#[derive(Parser)]
#[command(
    name = "delvec",
    version = DELVEC_VERSION,
    about = "The delve creator: campaign documents in, a provably completable Minecraft adventure map out — and every tool that authors, admits and renders its rooms",
    long_version = None,
    disable_version_flag = true
)]
struct Cli {
    /// Print `delvec x.y.z, dsl a.b.c, mc x.y.z` and exit.
    #[arg(long, global = true)]
    version: bool,
    /// Emit diagnostics as one JSON object per line (spec-0002 `--json`).
    #[arg(long, global = true)]
    json: bool,
    /// Directory holding prefab metadata (`*.json`) and `.nbt` files. Defaults to
    /// `campaigns/prefabs` — the content repo (`delvewright-campaigns`) symlinked
    /// at `campaigns/` for local dev (spec-0007 Step 0). CI passes an explicit
    /// path to a checkout pinned by `versions.toml` `[content].sha`.
    #[arg(long, global = true, default_value = "campaigns/prefabs")]
    prefabs: PathBuf,
    /// Build language (i18n): `en` (default, canonical English) or a code declared
    /// in `world.json` `languages`. Only affects `build`; `validate`/`analyze` are
    /// language-independent apart from sidecar coverage checks.
    #[arg(long, global = true, default_value = "en")]
    lang: String,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Stages 1–7 schema + referential validation.
    Validate {
        /// Campaign directory.
        campaign_dir: PathBuf,
    },
    /// Every name a campaign offers its authored `content/` (spec-0144 §4),
    /// one row per name in ascending order: the name as it is written, the
    /// shape it expands to, and where the thing it names is declared. Prints
    /// no coordinate; reads the documents and the prefab library and runs no
    /// placement. Take every name from its output.
    Names {
        /// Campaign directory.
        campaign_dir: PathBuf,
    },
    /// Quest-graph reachability analysis (implies validate).
    Analyze {
        /// Campaign directory.
        campaign_dir: PathBuf,
    },
    /// Full deterministic build (implies validate + analyze).
    Build {
        /// Campaign directory.
        campaign_dir: PathBuf,
        /// Output tree directory. Required for an ordinary build, and refused
        /// beside `--perturb`: a perturbed build has nowhere to write.
        #[arg(
            short,
            long,
            required_unless_present = "perturb",
            conflicts_with = "perturb"
        )]
        out: Option<PathBuf>,
        /// Ask the derivation for a named defect and watch the observer.
        ///
        /// The stage-5 blockout battery claims to observe the built bytes
        /// rather than replay the arithmetic that laid them, and the only way
        /// to see that claim tested is to make the derivation build the map
        /// wrong in a named way. One knob per run. The run writes NO output —
        /// `--out` is refused beside it — so a perturbed tree does not exist to
        /// be shipped, walked or admitted, and the exit is always non-zero.
        #[arg(long, value_name = "KNOB", value_enum)]
        perturb: Vec<Knob>,
        /// Which place `--perturb sink|brick-up|low-ceiling` damages. Required
        /// for those three and refused for the others, and it must name a box
        /// the site plan declares.
        ///
        /// Not declared `requires = "perturb"`. That attribute was written and
        /// measured: with it in place, `--perturb-place X` with no `--perturb`
        /// parsed cleanly and reached the program, so it bound nothing here.
        /// `resolve_build_kind` refuses the combination instead, and says what
        /// the flag would have decided.
        #[arg(long, value_name = "PLACE")]
        perturb_place: Option<String>,
        /// Build a look (spec-0151 §4): the derivations and emission, and no
        /// check. The player tree alone is written, its manifest marked
        /// `look_only`, and the build says it is unproven — how many checks it
        /// did not run and how many shortfalls its derivations left
        /// unrefused. It reads and keeps the store's stored derivations
        /// (spec-0152 §4), and no check's proof. Refused beside `--perturb`,
        /// whose whole point is a check.
        #[arg(long, conflicts_with = "perturb")]
        look: bool,
        /// Build from nothing (spec-0151 §10.10): read no proof the store
        /// under `<campaign>/.out/proofs/` keeps and no node the reach bank
        /// under `<campaign>/.out/reach-bank/` keeps, and no stored
        /// derivation; run every check and derivation, and overwrite them. The build a release is made from. Refused beside
        /// `--look`, which runs no check, and beside `--perturb`.
        #[arg(long, conflicts_with_all = ["look", "perturb"])]
        cold: bool,
    },
    /// Emit the l10n key inventory (key → canonical English) as JSON, each row
    /// with its kind of text, speaker, situation and the existing `--lang`
    /// translation (and whether it is stale), plus NPC persona context — the
    /// machine-readable input for transcreation (`tools/creator/i18n-translate.py`,
    /// docs/reference/i18n.md).
    L10nInventory {
        /// Campaign directory.
        campaign_dir: PathBuf,
    },
    /// Write the `--lang` l10n sidecar from a table of canonical English →
    /// translation (spec-0071 §4) — the verb a translating agent has instead of
    /// addressing positional keys it cannot derive.
    ///
    /// The keys are the tool's: every inventory row whose English the table
    /// carries is written with its `source`, rows already translated from
    /// unchanged English are kept, and the run ends by stating how many of the
    /// inventory's rows are translated, which English strings are still missing,
    /// and which table entries matched no row.
    L10nApply {
        /// Campaign directory.
        campaign_dir: PathBuf,
        /// A JSON object mapping canonical English to its translation. `-`
        /// reads it from stdin.
        #[arg(long, value_name = "FILE")]
        table: PathBuf,
    },
    /// Rewrite authored Delvewright JSON in canonical form — object keys
    /// sorted, two-space indent, non-ASCII raw, one trailing newline — so an
    /// insertion is a one-line diff instead of a whole-file rewrite. **Array
    /// order is semantic and is never touched** (`quests[]`, `objectives[]`,
    /// `effects[]`); the formatter proves that on every file it writes.
    ///
    /// `--check` is the `cargo fmt --check` half: it writes nothing and exits 1
    /// listing the files that are not canonical.
    Fmt {
        /// Files or directories. A directory is walked recursively for `*.json`,
        /// skipping dot-directories and any `delvec build` output tree (a
        /// directory holding `manifest.json`).
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Report instead of rewriting; exit 1 if anything is not canonical.
        #[arg(long)]
        check: bool,
    },
    /// Export a campaign document's JSON Schema (LLM authoring aid).
    Schema {
        // Names come from `Stage::ALL`, so a stage added later is listed the day it exists.
        #[arg(long, help = schema_stage_help())]
        stage: String,
    },
    /// Export the metrics standard as JSON (spec-0049 §2) — the player half
    /// (facts of the pinned game) and the building half (this project's
    /// standards, each with its calibration state), on stdout; the table's
    /// self-consistency verdict and its binding counts on stderr.
    Metrics {
        /// Generate the metrics gym (spec-0049 §2.3) into this directory: a
        /// site-plan campaign built FROM the table, a spine of bays
        /// joined by one seam per standard opening, both stair pitches and a designed fall of one low storey. Walking
        /// it is what retires `DW0813`. Nothing in it is authored geometry — it
        /// compiles through the ordinary derivation.
        #[arg(long, value_name = "DIR")]
        gym: Option<PathBuf>,
    },
    /// Every DW code this binary declares, one JSON object per line on stdout —
    /// `code`, `tier` (`Analysis`, `Build`, or null for a code of a verb with
    /// its own exit table), `kind` (`validity`, `danger`, `engine`,
    /// `protection`, `claim` or `report`; every kind refuses but `report`),
    /// the `claim` a claim code proves or the `intent` a report code reports
    /// under (a report refuses only where `world.intents` declares it), the
    /// constant's `name` and `module` — sorted by code; the count and the
    /// census by kind on stderr. The list is the registry every `dw_code!` declaration
    /// writes itself into, so it is what this binary can print.
    Codes,
    /// Per-elevation cutaway floor plans of every area (spec-0015 pillar 3):
    /// one orthographic top-down PNG per detected walkable band, plus an index.
    /// Like `frames --campaign`, it stops after placement + assembly.
    BlockingChart {
        /// Campaign directory.
        campaign_dir: PathBuf,
        /// Output directory (created if absent).
        #[arg(short, long, default_value = "blocking-chart")]
        out: PathBuf,
        /// Print the render wall-clock time to stderr.
        #[arg(long)]
        timing: bool,
    },
    /// The map editor (spec-0017): replay the stage-7 `world-edits.json` edit
    /// script, judging what each batch wrote and the world each
    /// effect-applied batch leaves, and draw one frame per batch — the
    /// edit → replay → frame loop.
    Edit {
        #[command(subcommand)]
        action: EditAction,
    },
    /// The handed allocation for a site-plan place (spec-0050 §4): the frame's
    /// extents, the datum in piece-local coordinates, every seam of the box with
    /// the answering face it requires, the owed anchor names, and the detail
    /// plan's palette. With `--all` it also prints, on stderr, the wave bound
    /// place authors run up to: `concurrency: N = min(P, max(1, C / 2))`.
    ///
    /// Derived from the site plan on every invocation and an input to nothing:
    /// no gate, no build step and no check ever reads what this prints, so a
    /// file made of it is a copy with no consumer and its staleness has no
    /// vector into the build.
    Allocation {
        /// Campaign directory.
        campaign_dir: PathBuf,
        /// The place — a layout-graph node id (`node/<kebab>`).
        place: Option<String>,
        /// Every place of the plan, in document order.
        #[arg(long)]
        all: bool,
    },
    /// Detail a place inside the allocation the whole handed it (spec-0058):
    /// read the allocation, bind it into the place's program
    /// (`programs/<place stem>.json` in the campaign, under the `handed/`
    /// parameter prefix), expand at the frame, run the place's own gates and
    /// the bindings check — the grammar's contract gates, `DW0843`–`DW0845`,
    /// the admission audit, the light probe — before any file is written,
    /// then freeze the piece into the prefab directory (`--prefabs`) with its
    /// gate report beside it and write the `details[]` row. The run ends by
    /// building the whole in memory over what it wrote, so traversal
    /// equivalence against the blockout is proved by the same observers
    /// `build` runs; a red there leaves the written piece standing.
    ///
    /// `--check` runs the same preparation and bindings check against the
    /// whole as committed on disk and writes nothing — no piece, no row, no
    /// battery: the place author's question, while the commit stays the
    /// orchestrator's.
    ///
    /// Every input but the place is derived: the frame, the datum, the seams,
    /// the owed names, the palette, the piece id, the seed and the row are the
    /// tool's.
    Detail {
        /// Campaign directory.
        campaign_dir: PathBuf,
        /// The place — a layout-graph node id (`node/<kebab>`).
        place: Option<String>,
        /// Every place that has a program, in site-plan order, stopping at the
        /// first refusal with the place named.
        #[arg(long)]
        all: bool,
        /// Judge the place against the whole as it stands and write nothing.
        /// Refused beside `--all`, which is a commit by nature.
        #[arg(long)]
        check: bool,
    },
    /// One comparison sheet per `world.textures[]` row (spec-0084 §5.2):
    /// vanilla's texture on the left and the campaign's on the right, scaled to
    /// the same width on a chequered ground that shows alpha. The review medium
    /// for a texture no frame this engine renders can show — a mob's skin, the
    /// moon. Reads the pinned client jar, which a build never does, so it is a
    /// verb of its own rather than a build output.
    Textures {
        /// Campaign directory.
        campaign_dir: PathBuf,
        /// Output directory; one `<id>.png` per row.
        #[arg(short, long, default_value = "review/textures")]
        out: PathBuf,
        /// The 1.21.11 client jar. Overrides `$DELVEWRIGHT_CLIENT_JAR` and the
        /// location Init I5 writes it to.
        #[arg(long)]
        textures: Option<String>,
    },
    /// Convert a harvested `rehearsal-report.json` (spec-0019) into per-shot
    /// `anchor + offset` DSL patches. Reads only the report and the creator
    /// overlay's `layout.json` — no campaign, no build, no world assembly.
    Calibrate {
        /// The harvested rehearsal report (`delvec harvest --rehearsal-out`).
        report: PathBuf,
        /// The creator overlay's layout manifest, which carries the
        /// resolved-anchor vocabulary to snap onto.
        #[arg(long)]
        layout: PathBuf,
        /// Where to write the patch document (`-` for stdout).
        #[arg(short, long, default_value = "shot-patch.json")]
        out: String,
    },
    /// Write the world the engine models at load — the configuration arriving
    /// at the critical path's first step, every world-load seal in place, the
    /// datapack's setup placements laid, no beat fired — as an Anvil save
    /// (`level.dat`, `region/`, `entities/`) under `-o`, from the campaign and
    /// `--prefabs` alone: the build runs in memory and no server boots. It is
    /// the world `delvec build` writes as `validation/worlds/at-load`, byte for
    /// byte, and the written half of `DW0955` (`tools/ci/check-written-world.py`).
    WrittenWorld {
        /// Campaign directory.
        campaign_dir: PathBuf,
        /// The world directory to write (its previous region files are
        /// removed first).
        #[arg(short, long)]
        out: PathBuf,
    },
    /// The render arms (ADR-0021 §1): `frames`, `cameras`, `place-camera`,
    /// `panorama`, `viewer`, `contact-sheet` and `palette`. Flattened in rather
    /// than nested under a group, because these are ordinary subcommands of the
    /// one binary — `delvec frames …`, with no `render` group above it. The
    /// prefab-piece arms are `delvec render …` below.
    #[command(flatten)]
    View(delvec::compiler::view::cli::ViewCommand),
    /// Grammar programs: list the corpus, show or check one, expand it into a
    /// prefab, measure demonstration coverage, audit every program.
    Grammar(delvec::grammar::cli::GrammarArgs),
    /// A prefab piece under admission: audit, socket, anchor, lighting, catalog
    /// card, gallery world, curation.
    Prefab(delvec::admit::cli::PrefabArgs),
    /// Sculpt a prefab from a form document: a body stated as implicit solids
    /// over its own ground (spec-0087). `delvec schema --stage sculpt-form`
    /// prints the form's shape.
    Sculpt(delvec::sculpt::cli::SculptArgs),
    /// An outside schematic: convert a Sponge `.schem` into a structure `.nbt`.
    Schem(delvec::schem::cli::SchemArgs),
    /// A playtest log: pair `[DelveNote]` stamps with the creator's notes into
    /// `playtest-report.json` (and `[DelveShot]` stamps into a rehearsal report).
    Harvest(delvec::orchestrator::cli::HarvestArgs),
    /// GPU renders through Nucleation/wgpu: one piece's shot set, a whole
    /// library, or the missing-texture fidelity gate.
    Render(delvec::render::cli::RenderArgs),
    /// Run the trials of a build that are due (spec-0149): each play's trial
    /// pack on a server of its own, through `validation/packtest-run.sh
    /// --trial`; each verdict read from the server's log and kept in the
    /// campaign's ledger (`<campaign>/.out/trial-ledger.json`), keyed by the
    /// premise, the test's bytes and the instrument. Exit: `0` every premise
    /// tried; `2` a premise red; `3` none red and a trial not judged; `4` a
    /// premise untried; `1` refused before anything ran.
    Trial(delvec::trial::cli::TrialArgs),
    /// An assembly's rig (spec-0082): the parts and clips a generator wrote
    /// beside the prefab library, at `<prefabs>/rigs/<name>/rig.json`.
    Rig {
        #[command(subcommand)]
        action: RigAction,
    },
}

fn main() -> ExitCode {
    delvec::compiler::notes::start_clock();
    let cli = Cli::parse();

    if cli.version {
        println!("delvec {DELVEC_VERSION}, dsl {DSL_VERSION}, mc {MC_VERSION}");
        return ExitCode::SUCCESS;
    }

    let Some(command) = &cli.command else {
        eprintln!("no subcommand (try `delvec --help` or `delvec --version`)");
        return ExitCode::from(EXIT_INTERNAL);
    };

    delvec::par::arenas(delvec::par::threads());
    let status = match command {
        Command::Validate { campaign_dir } => run_validate(campaign_dir, &cli.prefabs, cli.json),
        Command::Analyze { campaign_dir } => run_analyze(campaign_dir, &cli.prefabs, cli.json),
        Command::Names { campaign_dir } => run_names(campaign_dir, &cli.prefabs, cli.json),
        Command::Build {
            campaign_dir,
            out,
            perturb,
            perturb_place,
            look,
            cold,
        } => run_build(
            campaign_dir,
            out.as_deref(),
            perturb,
            perturb_place.as_deref(),
            *look,
            *cold,
            &cli.prefabs,
            &cli.lang,
            cli.json,
        ),
        Command::L10nInventory { campaign_dir } => {
            run_l10n_inventory(campaign_dir, &cli.lang, cli.json)
        }
        Command::L10nApply {
            campaign_dir,
            table,
        } => run_l10n_apply(campaign_dir, &cli.lang, table, cli.json),
        Command::Fmt { paths, check } => run_fmt(paths, *check, cli.json),
        Command::Schema { stage } => run_schema(stage),
        Command::Allocation {
            campaign_dir,
            place,
            all,
        } => run_allocation(campaign_dir, place.as_deref(), *all, cli.json),
        Command::Detail {
            campaign_dir,
            place,
            all,
            check,
        } => detail::run_detail(
            campaign_dir,
            place.as_deref(),
            *all,
            *check,
            &cli.prefabs,
            &cli.lang,
            cli.json,
        ),
        Command::Metrics { gym } => run_metrics(cli.json, gym.as_deref()),
        Command::Codes => run_codes(),
        Command::BlockingChart {
            campaign_dir,
            out,
            timing,
        } => run_blocking_chart(campaign_dir, &cli.prefabs, out, *timing, cli.json),
        Command::Edit { action } => match action {
            EditAction::Apply {
                campaign_dir,
                batch,
                out,
            } => run_edit(
                campaign_dir,
                &cli.prefabs,
                batch.as_deref(),
                out,
                true,
                cli.json,
            ),
            EditAction::Preview {
                campaign_dir,
                batch,
                out,
            } => run_edit(
                campaign_dir,
                &cli.prefabs,
                batch.as_deref(),
                out,
                false,
                cli.json,
            ),
        },
        Command::Calibrate {
            report,
            layout,
            out,
        } => run_calibrate(report, layout, out, cli.json),
        Command::Textures {
            campaign_dir,
            out,
            textures,
        } => run_textures(campaign_dir, out, textures.as_deref(), cli.json),
        Command::WrittenWorld { campaign_dir, out } => {
            crate::cli::campaign::run_written_world(campaign_dir, out, &cli.prefabs, cli.json)
        }
        Command::View(delvec::compiler::view::cli::ViewCommand::Cameras {
            build_dir,
            campaign,
            out,
            only,
            bracket,
            draft,
            hq,
            draw,
        }) => delvec::compiler::view::cli::run_cameras(
            build_dir,
            campaign,
            out,
            cli.json,
            delvec::compiler::view::camera::EmitOptions {
                only: only.clone(),
                bracket: *bracket,
                draft: delvec::compiler::view::cli::Pass::of(*hq, *draft)
                    == delvec::compiler::view::cli::Pass::Draft,
            },
            delvec::compiler::view::cli::Pass::of(*hq, *draft),
            draw,
            &mut |cams, ledger| camera_stands(campaign, &cli.prefabs, cli.json, cams, ledger),
        ),
        Command::View(delvec::compiler::view::cli::ViewCommand::Frames {
            campaign: Some(campaign),
            out,
            labels,
            size,
            draw,
            camera,
            at,
            orbit,
            dist,
            served,
            program,
            frame,
            ..
        }) => run_frames_campaign(
            campaign,
            &cli.prefabs,
            FramesCampaignArgs {
                camera: camera.as_deref(),
                at: at.as_deref(),
                orbit: *orbit,
                dist: *dist,
                out: out.as_deref(),
                labels: *labels,
                size: *size,
                served: *served,
                program: program.as_deref(),
                frame: frame.as_deref(),
                draw,
            },
            cli.json,
        ),
        Command::View(delvec::compiler::view::cli::ViewCommand::PlaceCamera {
            campaign,
            name,
            answers,
            report,
            slot,
            fov,
            candidates,
            pick,
            sky,
            after,
            delete,
        }) => delvec::compiler::view::cli::run_place_camera(
            campaign,
            name,
            answers.as_deref(),
            sky.as_deref(),
            after.as_deref(),
            delvec::compiler::view::cli::PlaceFrom {
                report: report.as_deref().zip(*slot).zip(*fov),
                candidates: candidates.as_deref().zip(pick.as_deref()),
                delete: *delete,
            },
            cli.json,
            &mut |cams, ledger| camera_stands(campaign, &cli.prefabs, cli.json, cams, ledger),
        ),
        Command::View(cmd) => cmd.run(cli.json),
        Command::Grammar(args) => delvec::grammar::cli::run(args.clone()),
        Command::Prefab(args) => delvec::admit::cli::run(args.clone(), &cli.prefabs, cli.json),
        Command::Sculpt(args) => delvec::sculpt::cli::run(args.clone()),
        Command::Schem(args) => delvec::schem::cli::run(args.clone(), cli.json),
        Command::Harvest(args) => delvec::orchestrator::cli::run(args.clone()),
        Command::Render(args) => delvec::render::cli::run(args.clone(), cli.json),
        Command::Trial(args) => delvec::trial::cli::run(args, cli.json),
        Command::Rig {
            action: RigAction::Describe { rig, facing },
        } => run_rig_describe(rig, facing.facing(), &cli.prefabs, cli.json),
    };
    // A run that grew a node bank leaves it for the next (`DELVEC_REACH_CACHE`).
    delvec::compiler::nav::persist_reach_cache();
    delvec::compiler::notes::mark("exit");
    // What the section stores held, gave up and read back (ADR-0037 §1).
    if let Some(line) = delvec::compiler::sections::report() {
        eprintln!("{line}");
    }
    // What a build spent, its last line (spec-0152 §11).
    if matches!(command, Command::Build { .. }) {
        delvec::compiler::check::cost::finish();
    }
    status
}

#[cfg(test)]
mod tests {
    use clap::{Command, CommandFactory};

    use super::Cli;

    /// The whole mounted tree is one clap `Command`, and clap's own debug
    /// assertions are the authority on what it holds well-formed. They do NOT
    /// hold an id unique between a global flag and a subcommand's own argument
    /// — that mismatch is raised only when the derived `FromArgMatches` reads
    /// the subcommand's field, i.e. at the first parse that reaches the arm —
    /// so the test below asserts that property itself.
    #[test]
    fn the_whole_command_tree_is_well_formed() {
        Cli::command().debug_assert();
    }

    /// Every command of the command line that is no door `DW1047` judges a
    /// piece at (spec-0146 §4), with the reason it writes and admits no
    /// prefab's `.nbt`.
    const NOT_DOORS: &[(&str, &str)] = &[
        (
            "allocation",
            "prints a place's allocation and writes nothing",
        ),
        ("analyze", "reads documents and writes nothing"),
        (
            "build",
            "the gate itself: `signal::check` judges the assembled world, every seated piece in it",
        ),
        ("blocking-chart", "writes pictures of a built world"),
        ("calibrate", "writes a patch of anchor offsets"),
        ("cameras", "writes pictures"),
        ("codes", "prints the code registry"),
        ("contact-sheet", "writes pictures"),
        (
            "edit apply",
            "rewrites the edit script; the build judges what it lays",
        ),
        (
            "edit preview",
            "writes pictures of the edit script's batches",
        ),
        ("fmt", "rewrites JSON documents"),
        ("frames", "writes pictures"),
        ("grammar audit", "judges every program and writes no prefab"),
        ("grammar blocks", "prints the block vocabulary"),
        ("grammar check", "judges one program and writes no prefab"),
        ("grammar coverage", "measures demonstration coverage"),
        ("grammar list", "lists the corpus"),
        ("grammar show", "prints one program"),
        ("grammar survey", "measures a program's survey"),
        ("harvest", "pairs a playtest log's stamps into a report"),
        ("l10n-apply", "writes a language sidecar"),
        ("l10n-inventory", "prints the l10n keys"),
        (
            "metrics",
            "prints the metrics table, or writes the gym's documents and no prefab",
        ),
        ("names", "prints the names a campaign offers"),
        ("palette", "writes pictures"),
        ("panorama", "writes pictures"),
        ("place-camera", "writes a camera row"),
        (
            "prefab anchor",
            "writes a piece's metadata, never its `.nbt`",
        ),
        ("prefab anchors", "prints the anchors of a pool"),
        ("prefab catalog validate", "judges catalog cards"),
        ("prefab curate", "writes a curation report"),
        ("prefab curate-merge", "writes catalog cards"),
        (
            "prefab gallery",
            "lays candidate pieces in a world to look at, broken ones included; admits nothing to \
             a library",
        ),
        (
            "prefab lighting",
            "writes a piece's metadata, never its `.nbt`",
        ),
        (
            "prefab planes",
            "writes a piece's metadata, never its `.nbt`",
        ),
        ("prefab seating", "judges a library against a base"),
        ("render batch", "writes pictures"),
        ("render fidelity-gate", "judges textures"),
        ("render piece", "writes pictures"),
        ("rig describe", "prints a rig"),
        ("schema", "prints a schema"),
        ("textures", "writes pictures"),
        (
            "trial",
            "runs a build's trial packs on servers of their own and writes the campaign's ledger",
        ),
        ("validate", "reads documents and writes nothing"),
        ("viewer", "writes a viewer page"),
        (
            "written-world",
            "builds in memory, so the build's own `signal::check` judges every seated piece",
        ),
    ];

    /// **Every command that writes or admits a prefab's `.nbt` is a door**
    /// (spec-0146 acceptance criterion 6): the leaves of the command-line type
    /// are exactly `signal::DOORS` and [`NOT_DOORS`], each named once, so a
    /// command added later is classed the day it exists.
    #[test]
    fn every_command_that_writes_a_prefab_is_a_door() {
        fn leaves(cmd: &Command, path: &str, out: &mut Vec<String>) {
            for sub in cmd.get_subcommands() {
                let here = if path.is_empty() {
                    sub.get_name().to_string()
                } else {
                    format!("{path} {}", sub.get_name())
                };
                if sub.get_subcommands().next().is_none() {
                    out.push(here);
                } else {
                    leaves(sub, &here, out);
                }
            }
        }
        let mut tree = Vec::new();
        leaves(&Cli::command(), "", &mut tree);
        tree.sort();
        let doors = delvec::compiler::signal::DOORS;
        let mut classed: Vec<String> = doors
            .iter()
            .map(|d| d.to_string())
            .chain(NOT_DOORS.iter().map(|(c, _)| c.to_string()))
            .collect();
        classed.sort();
        eprintln!(
            "DW1047 doors: {} of {} command(s) write or admit a prefab's `.nbt`: {}",
            doors.len(),
            tree.len(),
            doors.join(", ")
        );
        assert_eq!(classed, tree, "every command is a door or names its reason");
    }

    /// **One id per meaning across the whole mounted tree.** A global argument
    /// (`--json`, `--prefabs`, `--lang`, `--version`) is propagated into every
    /// subcommand's matches under its id; a subcommand that declares an
    /// argument of its own under the same id then reads one definition through
    /// the other's accessor, and clap panics with "Mismatch between definition
    /// and access" — at run time, in whichever CI step first runs that arm. The
    /// mounted crates declared their command lines before the global existed,
    /// so this is the shape a merge produces silently. Walked over every
    /// descendant, with the population printed so a zero cannot pass.
    #[test]
    fn no_subcommand_redeclares_a_global_argument_id() {
        let root = Cli::command();
        let globals: Vec<String> = root
            .get_arguments()
            .filter(|a| a.is_global_set())
            .map(|a| a.get_id().to_string())
            .collect();
        assert!(
            !globals.is_empty(),
            "the root declares no global argument — the walk would examine nothing"
        );

        fn walk(
            cmd: &Command,
            path: &str,
            globals: &[String],
            seen: &mut usize,
            hits: &mut Vec<String>,
        ) {
            for sub in cmd.get_subcommands() {
                let here = format!("{path} {}", sub.get_name());
                *seen += 1;
                for arg in sub.get_arguments() {
                    let id = arg.get_id().to_string();
                    if globals.contains(&id) && !arg.is_global_set() {
                        hits.push(format!(
                            "`delvec{here}` declares `{id}`, which is a global flag's id"
                        ));
                    }
                }
                walk(sub, &here, globals, seen, hits);
            }
        }
        let (mut seen, mut hits) = (0usize, Vec::new());
        walk(&root, "", &globals, &mut seen, &mut hits);
        assert!(
            seen >= 40,
            "only {seen} subcommand(s) walked — the tree is larger than that"
        );
        assert!(
            hits.is_empty(),
            "{} argument id(s) shadow a global over {seen} subcommand(s):\n  {}",
            hits.len(),
            hits.join("\n  ")
        );
    }
}
