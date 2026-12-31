//! Shared test helpers: locate fixtures and materialize a campaign directory
//! from the DSL's patch-style invalid fixtures (base hello-world + overrides).
//!
//! Compiled once per integration-test binary; not every helper is used by each,
//! so unused-warnings here are expected.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

pub mod assembly_fixture;
pub mod built;
pub mod corridor;
pub mod ferry;
pub mod framing_fixture;
pub mod outcome;
pub mod pinned;
pub mod sculpt;
pub mod source_scan;
pub mod station4;
pub mod threshold;

/// The six stage filenames (matching `delvec::compiler::load::STAGE_FILES`).
pub const STAGE_FILES: [&str; 6] = [
    "world.json",
    "npcs.json",
    "classes.json",
    "quest-plan.json",
    "quests.json",
    "dialogue.json",
];

/// **The toolchain this test was built with, named exactly**, on `cmd`: `CARGO`
/// is the cargo that built the test and `RUSTC` the rustc installed beside it,
/// so a nested build — `cargo` run directly, or a script that runs `$CARGO` —
/// compiles every crate with this one compiler.
///
/// Without it the nested cargo runs `rustc` from `PATH`, which under rustup is
/// a proxy that resolves a toolchain per invocation from its environment and
/// working directory. `cargo test` hands its test executables rustup's
/// `RUSTUP_TOOLCHAIN`; any other launcher does not, and then cargo's rustc runs
/// for registry crates (working directory in the registry) resolve to the
/// machine's default toolchain while the workspace's path crates resolve to the
/// pin: one target directory holds crates of two compilers (E0514), and every
/// concurrent nested build may start installing the default toolchain at once.
/// Every nested toolchain process a test spawns takes its toolchain here.
#[allow(dead_code)]
pub fn build_toolchain(cmd: &mut std::process::Command) -> &mut std::process::Command {
    let cargo = Path::new(env!("CARGO"));
    let rustc = cargo.with_file_name(format!("rustc{}", std::env::consts::EXE_SUFFIX));
    assert!(
        rustc.is_file(),
        "no rustc beside the cargo that built this test ({}); the nested build \
         cannot name its compiler",
        cargo.display()
    );
    cmd.env("CARGO", cargo).env("RUSTC", rustc)
}

/// `cargo` — the one that built this test, with its rustc
/// ([`build_toolchain`]) — ready for arguments.
#[allow(dead_code)]
pub fn nested_cargo() -> std::process::Command {
    let mut cmd = std::process::Command::new(env!("CARGO"));
    build_toolchain(&mut cmd);
    cmd
}

/// The Python every repository tool is run with (`DELVEWRIGHT_PYTHON`, else
/// `python3`), with the cargo that built this test for any nested build.
#[allow(dead_code)]
pub fn python() -> std::process::Command {
    let mut cmd = std::process::Command::new(
        std::env::var("DELVEWRIGHT_PYTHON").unwrap_or_else(|_| "python3".to_string()),
    );
    build_toolchain(&mut cmd);
    cmd
}

/// The `delvec` this test was built with, installed as a fresh file for
/// `tools/ci/gallery-prefabs.py`, and the path it was installed at; `tag`
/// names the installing test.
///
/// The tool refuses an instrument whose mtime is older than the newest
/// compiler source in the checkout (`tools/lib/delvec_bin.py`). The binary
/// cargo hands a test (`CARGO_BIN_EXE_delvec`) is current with the tree by
/// cargo's own build graph — it is built in the same build as this test — but
/// its mtime is not: a test run from a nextest archive, as every CI partition
/// runs, extracts the binary with the build job's timestamp into a checkout
/// made later, and the tool refuses it as stale. So the binary is installed
/// as a fresh copy after the checkout, exactly as `.github/actions/delvec-binary`
/// installs the run's binary for the jobs that take it; the copy is the same
/// bytes, and cargo's build is what makes them current.
#[allow(dead_code)]
pub fn installed_delvec(tag: &str) -> PathBuf {
    let to =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{tag}-delvec-{}", std::process::id()));
    let _ = std::fs::remove_file(&to);
    std::fs::copy(env!("CARGO_BIN_EXE_delvec"), &to)
        .unwrap_or_else(|e| panic!("installing the test's delvec at {}: {e}", to.display()));
    // A copy may carry the source's timestamps (a clone does, on macOS), so
    // the installed file's mtime is written here, as `install` writes it.
    std::fs::File::options()
        .write(true)
        .open(&to)
        .and_then(|f| f.set_modified(std::time::SystemTime::now()))
        .unwrap_or_else(|e| panic!("stamping {}: {e}", to.display()));
    assert_eq!(
        std::fs::read(&to).unwrap(),
        std::fs::read(env!("CARGO_BIN_EXE_delvec")).unwrap(),
        "the installed delvec is not the bytes cargo built"
    );
    to
}

/// A generated template without the lines `compiler::handback` ends it by: what
/// its own emitter wrote.
#[allow(dead_code)]
pub fn before_hand_back(template: &str) -> &str {
    delvec::compiler::handback::REMARKS
        .iter()
        .filter_map(|l| template.find(l))
        .min()
        .map_or(template, |at| &template[..at])
}

/// Every placement step's body in run order, one after another, through `read`
/// (a function's name to its body): the `place template` lines the build ships.
pub fn placement(read: impl Fn(&str) -> Option<String>) -> String {
    (0..)
        .map(delvec::compiler::chain::place_step_fn)
        .map_while(|f| read(&f))
        .collect()
}

/// [`placement`] of the build in memory.
pub fn placement_in(out: &delvec::compiler::emit::BuildOutput, ns: &str) -> String {
    placement(|f| {
        out.get(&format!("datapack/data/{ns}/function/{f}.mcfunction"))
            .map(|b| String::from_utf8(b.clone()).unwrap())
    })
}

/// [`placement`] of the build on disk.
pub fn placement_at(out: &Path, ns: &str) -> String {
    placement(|f| {
        std::fs::read_to_string(out.join(format!("datapack/data/{ns}/function/{f}.mcfunction")))
            .ok()
    })
}

/// Repo root (two levels up from `crates/delvec/src/compiler`).
pub fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .unwrap()
        .to_path_buf()
}

/// The canonical valid hello-world campaign directory.
pub fn hello_world_dir() -> PathBuf {
    repo_root().join("crates/dsl/fixtures/valid/hello-world")
}

/// The multi-area / multi-piece keep-crawl campaign directory.
pub fn keep_crawl_dir() -> PathBuf {
    repo_root().join("crates/dsl/fixtures/valid/keep-crawl")
}

/// The v0.3 branching keep-trial campaign directory (all gameplay verbs).
pub fn keep_trial_dir() -> PathBuf {
    repo_root().join("crates/dsl/fixtures/valid/keep-trial")
}

/// The v0.6 cutscene fixture (`cutscene-shots`): hello-world's world and cast
/// with a two-shot `cutscene` on its exit beat. The campaign the spec-0019
/// live flow (`validation/rehearsal-flow.sh`) plays, kept here so tier 1
/// fails first if the fixture ever stops producing the proposal that flow
/// asserts against.
pub fn cutscene_shots_dir() -> PathBuf {
    repo_root().join("crates/dsl/fixtures/valid/cutscene-shots")
}

/// The v0.3 vertical keep-vertical campaign directory (3D stair layout).
pub fn keep_vertical_dir() -> PathBuf {
    repo_root().join("crates/dsl/fixtures/valid/keep-vertical")
}

/// Materialize a full campaign directory at `dst` = the campaign in `base` with
/// each stage in `patch["documents"]` overwritten by its replacement envelope. Any
/// `l10n/` sidecar directory in `base` is copied verbatim (i18n coverage must hold
/// for a materialized campaign that declares languages).
pub fn materialize_from(base: &Path, patch: &serde_json::Value, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for f in STAGE_FILES {
        std::fs::copy(base.join(f), dst.join(f)).unwrap();
    }
    copy_l10n_dir(base, dst);
    if let Some(docs) = patch.get("documents").and_then(|d| d.as_object()) {
        for (stage, doc) in docs {
            let file = dst.join(format!("{stage}.json"));
            let text = serde_json::to_string_pretty(&stamped(doc)).unwrap();
            std::fs::write(file, text).unwrap();
        }
    }
    redeclare_plan(dst);
}

/// Strip any i18n from a materialized campaign at `dir`: drop `world.languages`
/// and remove the `l10n/` directory. Used by build/solver fixtures derived from a
/// language-declaring campaign (e.g. keep-trial) that alter player-visible strings
/// and so would otherwise fail l10n coverage — they test build behavior, not i18n.
pub fn make_english_only(dir: &Path) {
    let world_path = dir.join("world.json");
    let mut world: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&world_path).unwrap()).unwrap();
    if let Some(content) = world.get_mut("content").and_then(|c| c.as_object_mut()) {
        content.remove("languages");
    }
    std::fs::write(&world_path, serde_json::to_string_pretty(&world).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(dir.join("l10n"));
}

/// Copy `base/l10n/*.json` into `dst/l10n/` if the source directory exists.
pub fn copy_l10n_dir(base: &Path, dst: &Path) {
    let src = base.join("l10n");
    if !src.is_dir() {
        return;
    }
    let dst_l10n = dst.join("l10n");
    std::fs::create_dir_all(&dst_l10n).unwrap();
    for entry in std::fs::read_dir(&src).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) == Some("json") {
            std::fs::copy(&path, dst_l10n.join(path.file_name().unwrap())).unwrap();
        }
    }
}

/// The engine's test library: the prefab library at the pinned content commit
/// (`versions.toml` `[content].sha`), read out of the content repository's
/// object store by [`pinned`] — never the `campaigns/` working tree, so a local
/// run judges the same bytes CI does whatever revision the developer's content
/// checkout sits on — with the engine's own pool declarations
/// (`tests/fixtures/test-pools/pools.json`) laid over it
/// ([`pinned::test_library`]). No pool is read from the content repository. A
/// fixture may only bind prefabs that exist at the pin; one that binds a newer
/// prefab reds here exactly as it reds in CI. Bumping the pin to make a fixture
/// build is a content-repo decision, never a fix for a test.
///
/// # This asserts the library PARSES, and that is not decoration
///
/// A library file this `delvec` cannot parse fails in a shape that does not
/// look like what it is. `PrefabRegistry::load_dir` reports a metadata file
/// this `delvec` cannot parse as `DW0346` in `load_diagnostics()`, and **the
/// CLI drains that list** (`cli::campaign::validate_loaded`) so `delvec` users get the
/// real message. Integration tests build a `Plan` directly and never drain it,
/// so the prefab is simply absent from the registry and the first thing anyone
/// sees is `DW0300` "no matching prefab metadata" — a message that then states,
/// confidently and wrongly, "this is a prefab-library/naming issue".
///
/// A key newer than this engine is no longer one of those cases — the document
/// has one definition, it keeps what it does not model, and the report is a
/// `DW0543` warning. What remains is a genuinely malformed file: a wrong-typed
/// value, an absent required block, a tile-set manifest this delvec cannot
/// place.
///
/// So this checks it once and says what actually happened. Docs are the weakest
/// form a lesson can take (CLAUDE.md debug doctrine); a tooling default that
/// makes the pitfall impossible is stronger, and this is the one place every
/// call site already goes through.
pub fn prefabs_dir() -> PathBuf {
    static CHECKED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    let dir = pinned::test_library();
    CHECKED.get_or_init(|| {
        let Ok(reg) = delvec::compiler::registry::PrefabRegistry::load_dir(&dir) else {
            // An unreadable directory is the caller's own problem and every call
            // site already fails clearly on it; only the PARSE case impersonates
            // something else.
            return;
        };
        // Errors only, and the distinction is the point: an ERROR means the
        // file did not parse and the prefab is absent from the registry, which
        // is the state that impersonates a naming problem. A warning (`DW0543`,
        // a key newer than this engine) leaves the prefab loaded and usable, so
        // it cannot produce that impersonation — and it has its own test, which
        // states its binding count, in `tests/it/registry_load.rs`.
        let diags: Vec<_> = reg
            .load_diagnostics()
            .iter()
            .filter(|d| d.severity() == delvewright_dsl::Severity::Error)
            .collect();
        assert!(
            diags.is_empty(),
            "the prefab library at {} has {} file(s) this delvec cannot parse, so those \
             prefabs are ABSENT from the registry and every fixture binding one will fail \
             as DW0300 \"no matching prefab metadata\" — which is not what went wrong.\n\n\
             This is the library at the pinned content commit, so the pin carries a file \
             this engine cannot read: a wrong-typed value or an absent required block \
             drops the whole file.\n\n{}",
            dir.display(),
            diags.len(),
            diags
                .iter()
                .map(|d| format!("  {} {}", d.code, d.message))
                .collect::<Vec<_>>()
                .join("\n")
        );
    });
    dir
}

/// The DSL invalid-fixture directory (patch files).
pub fn dsl_invalid_dir() -> PathBuf {
    repo_root().join("crates/dsl/fixtures/invalid")
}

/// This crate's own test fixtures.
pub fn compiler_fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

/// Copy a campaign's sources from `src` into `dst`, every file and directory of
/// it but `.out/`: what a build keeps beside the campaign it built — the store
/// of proofs, the proof ledger and the reach bank (spec-0151 §10.9) — is the
/// engine's cache, not the campaign, and a committed fixture that another test
/// built in place carries one.
pub fn copy_campaign(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for entry in std::fs::read_dir(src).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap();
        if name == ".out" {
            continue;
        }
        let to = dst.join(name);
        if path.is_dir() {
            copy_dir_all(&path, &to);
        } else {
            std::fs::copy(&path, &to).unwrap();
        }
    }
}

/// Recursively copy a directory tree (used to make a private, mutable copy of
/// `prefabs_dir()` for tests that corrupt prefab metadata/structures — the
/// pinned library is one materialised copy shared by every test, and
/// [`pinned`] reds when a test has written into it).
pub fn copy_dir_all(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for entry in std::fs::read_dir(src).unwrap() {
        let path = entry.unwrap().path();
        let to = dst.join(path.file_name().unwrap());
        if path.is_dir() {
            copy_dir_all(&path, &to);
        } else {
            std::fs::copy(&path, &to).unwrap();
        }
    }
}

/// Lay the gallery's site-plan overlay over a materialised copy of the primary
/// at `dir`, the way `tools/ci/gallery_domain.py` materialises the point, and
/// write every generated byte the point reads into it from the generator that
/// owns them, with the same destinations `tools/ci/gallery-prefabs.py` hands it.
///
/// The skins, the design record's pictures, the textures and the heightmap are
/// generated bytes and are never committed (spec-0039 §6), so a checkout holds
/// them only after `tools/ci/gallery-prefabs.py` has run. Whatever the checkout
/// holds is deleted from the copy and the generator writes the set afresh, so a
/// test reading the point reads the same bytes every gallery build reads, on a
/// fresh clone as on a used one; a generator failure is this test's failure.
///
/// `dir` and `dir.generator-out` are deleted and rewritten: two callers that
/// share a `dir` delete each other's output mid-write.
#[allow(dead_code)]
pub fn gallery_site_plan_at(dir: &Path) {
    let pieces = gallery_point_at(dir, Some("site-plan"));
    let _ = std::fs::remove_dir_all(&pieces);
}

/// One gallery point at `dir` (the primary, or it with `overlay` laid over),
/// its generated bytes written by the generator; returns the directory the
/// generator wrote the pieces to (`dir.generator-out`).
#[allow(dead_code)]
fn gallery_point_at(dir: &Path, overlay: Option<&str>) -> PathBuf {
    let gallery = repo_root().join("gallery");
    let _ = std::fs::remove_dir_all(dir);
    // What the point is not is never copied: `prefab-generator/target` is
    // written by every concurrent generator run (below), so a copy of it
    // races the cargo that writes it.
    const NOT_THE_POINT: [&str; 8] = [
        "baseline",
        "forms",
        "overlays",
        "prefab-generator",
        "probes",
        "skins",
        "terrain",
        "textures",
    ];
    std::fs::create_dir_all(dir).unwrap();
    for entry in std::fs::read_dir(&gallery).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap();
        if NOT_THE_POINT
            .iter()
            .any(|n| std::ffi::OsStr::new(n) == name)
        {
            continue;
        }
        let to = dir.join(name);
        if path.is_dir() {
            copy_dir_all(&path, &to);
        } else {
            std::fs::copy(&path, &to).unwrap();
        }
    }
    // `gallery/design/*` is generated except the authored camera record
    // (`.gitignore`), so everything else under it goes.
    for entry in std::fs::read_dir(dir.join("design")).unwrap() {
        let path = entry.unwrap().path();
        if path.file_name() == Some(std::ffi::OsStr::new("cameras.json")) {
            continue;
        }
        if path.is_dir() {
            std::fs::remove_dir_all(&path).unwrap();
        } else {
            std::fs::remove_file(&path).unwrap();
        }
    }
    if let Some(name) = overlay {
        copy_dir_all(&gallery.join("overlays").join(name), dir);
        // The primary's `content/` the overlay names in `content_drops` is
        // not its campaign's (`tools/ci/gallery_domain.py`, the one reading).
        let manifest: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join("overlay.json")).unwrap()).unwrap();
        for d in manifest["content_drops"].as_array().into_iter().flatten() {
            let at = dir.join("content").join(d.as_str().unwrap());
            if at.is_dir() {
                std::fs::remove_dir_all(&at).unwrap();
            } else {
                std::fs::remove_file(&at).unwrap();
            }
        }
        let _ = std::fs::remove_file(dir.join("overlay.json"));
    }
    let pieces = dir.with_extension("generator-out");
    let _ = std::fs::remove_dir_all(&pieces);
    for d in [
        pieces.clone(),
        dir.join("skins"),
        dir.join("textures"),
        dir.join("terrain"),
    ] {
        std::fs::create_dir_all(d).unwrap();
    }
    let out = nested_cargo()
        .args(["run", "-q", "--locked", "--release", "--manifest-path"])
        .arg(repo_root().join("gallery/prefab-generator/Cargo.toml"))
        .arg("--")
        .arg(&pieces)
        .arg("--skins")
        .arg(dir.join("skins"))
        .arg("--design")
        .arg(dir.join("design"))
        .arg("--textures")
        .arg(dir.join("textures"))
        .arg("--terrain")
        .arg(dir.join("terrain"))
        .output()
        .expect("the gallery generator runs");
    assert!(
        out.status.success(),
        "the gallery generator exited {:?}: {}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        dir.join("terrain/site.png").is_file(),
        "the generator wrote no heightmap"
    );
    pieces
}

/// **The gallery's primary, materialised and generated**, at `dir`: the
/// committed documents copied with every generated byte (skins, the design
/// record's pictures, textures, the heightmap) deleted and written afresh by
/// `gallery/prefab-generator` ([`gallery_point_at`]), whose pieces are the only
/// pieces the primary places. Returns `(campaign, prefabs)`.
#[allow(dead_code)]
pub fn gallery_primary_at(dir: &Path) -> (PathBuf, PathBuf) {
    let pieces = gallery_point_at(dir, None);
    (dir.to_path_buf(), pieces)
}

/// **The gallery's prefab directory, as the coverage gate builds the probes
/// against it**: the directory `tools/ci/gallery-prefabs.py` produces (the
/// generator, `delvec detail`, `delvec sculpt`), built once per run in
/// whichever process asks first ([`built`]); the `rust fixtures` job fills it
/// before the partitions run.
#[allow(dead_code)]
pub fn gallery_prefabs_full() -> PathBuf {
    let root = repo_root();
    built::built(
        "gallery-prefabs-full",
        built::Inputs::new()
            .text("the gallery's prefab directory, as tools/ci/gallery-prefabs.py writes it")
            .tracked(&root, "gallery")
            .tracked(&root, "tools/ci/gallery-prefabs.py"),
        |dir| {
            let delvec = installed_delvec("gallery-prefabs-full");
            let o = python()
                .arg(root.join("tools/ci/gallery-prefabs.py"))
                .arg("--delvec")
                .arg(&delvec)
                .arg("--out")
                .arg(dir.join("prefabs"))
                .output()
                .expect("gallery-prefabs.py runs");
            let _ = std::fs::remove_file(&delvec);
            assert!(
                o.status.success(),
                "gallery-prefabs.py exited {:?}\n{}{}",
                o.status,
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            );
        },
    )
    .join("prefabs")
}

/// **The gallery's primary, built**, once per run in whichever process asks
/// first ([`built`]): the output directory of `delvec build` over
/// [`gallery_primary_at`].
#[allow(dead_code)]
pub fn gallery_primary_built() -> &'static Path {
    static OUT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    OUT.get_or_init(|| {
        let root = repo_root();
        built::built(
            "press-agreement-gallery",
            built::Inputs::new()
                .text("the gallery primary, built")
                .tracked(&root, "gallery"),
            |dir| {
                let (campaign, prefabs) = gallery_primary_at(&dir.join("gallery"));
                let r = std::process::Command::new(env!("CARGO_BIN_EXE_delvec"))
                    .arg("build")
                    .arg(&campaign)
                    .arg("-o")
                    .arg(dir.join("build"))
                    .arg("--prefabs")
                    .arg(&prefabs)
                    .output()
                    .unwrap();
                assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
            },
        )
        .join("build")
    })
}

/// Materialize a full campaign directory at `dst` = the valid hello-world base
/// with each stage in `patch["documents"]` overwritten by its replacement
/// envelope. Returns nothing; panics on IO error (tests).
pub fn materialize(patch: &serde_json::Value, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    let base = hello_world_dir();
    for f in STAGE_FILES {
        std::fs::copy(base.join(f), dst.join(f)).unwrap();
    }
    if let Some(docs) = patch.get("documents").and_then(|d| d.as_object()) {
        for (stage, doc) in docs {
            let file = dst.join(format!("{stage}.json"));
            let text = serde_json::to_string_pretty(&stamped(doc)).unwrap();
            std::fs::write(file, text).unwrap();
        }
    }
    redeclare_plan(dst);
}

/// Give an override document the envelope key it deliberately does not carry.
///
/// The patch fixtures state no `dsl_version`: a fixture for `DW0100` is about a
/// persona missing a field, and a number written into that file would be this
/// engine's restated where nothing is about versions. A document that DOES
/// state one keeps it — that is the fixture whose subject IS the version
/// (`crates/dsl/fixtures/invalid/DW0102-bad-dsl-version.json`, `9.9.9`).
fn stamped(doc: &serde_json::Value) -> serde_json::Value {
    let mut out = doc.clone();
    if let Some(obj) = out.as_object_mut()
        && !obj.contains_key("dsl_version")
    {
        obj.insert(
            "dsl_version".to_string(),
            serde_json::Value::String(delvewright_dsl::DSL_VERSION.to_string()),
        );
    }
    out
}

/// The build-input map for a campaign directory: the stage documents and, under
/// i18n v2 (spec-0029), every `l10n/<code>.json` sidecar — the resource pack now
/// carries a lang file per declared language, so a build of a multilingual
/// campaign that is handed no sidecars fails (`DW0180`) rather than silently
/// shipping one language. A test that builds a campaign declaring `languages`
/// must pass this instead of an empty map.
pub fn campaign_inputs(dir: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    delvec::compiler::load::load_campaign_dir(dir)
        .expect("campaign dir loads")
        .inputs
}

/// The placeholder a test document writes where the envelope's `dsl_version`
/// goes. Deliberately not version-shaped: a document that reaches the parser
/// still carrying it is refused by name (`DW0102` quotes it), never mistaken
/// for a stale number.
pub const VERSION_TOKEN: &str = "%dsl_version%";

/// A test document at the one `dsl_version` this engine accepts.
///
/// The number is [`delvewright_dsl::DSL_VERSION`] and appears in no test file:
/// a bump moves the constant and reaches every document through here. Panics
/// when the token is absent, for the same reason [`patch_doc`] parses rather
/// than splices — a `str::replace` that matches nothing returns its input
/// unchanged, and the test then asserts against a document it never stamped.
pub fn at_dsl_version(doc: &str) -> String {
    assert!(
        doc.contains(VERSION_TOKEN),
        "document carries no `{VERSION_TOKEN}` placeholder, so stamping it did \
         nothing; write the envelope key as \"dsl_version\": \"{VERSION_TOKEN}\""
    );
    doc.replace(VERSION_TOKEN, delvewright_dsl::DSL_VERSION)
}

/// Patch a JSON document **structurally**: parse the text, hand the closure the
/// parsed value, and return it re-rendered in canonical form.
///
/// Tests used to splice fixtures with `str::replace` over exact indented text.
/// That coupling is invisible when it breaks: `str::replace` matching nothing
/// returns the input unchanged, so the test goes on to assert against an
/// **unpatched** campaign and passes for the wrong reason. Reformatting every
/// fixture into canonical form exposed four such silent no-ops at
/// once — including the `DW0307` unroutable-move test, which had been asserting
/// against a campaign with no `move-npc` in it. A structural patch cannot miss:
/// an absent key is a panic, not a quiet pass.
pub fn patch_doc(text: &str, f: impl FnOnce(&mut serde_json::Value)) -> String {
    let mut v: serde_json::Value = serde_json::from_str(text).expect("fixture is valid JSON");
    f(&mut v);
    delvewright_dsl::to_canonical_string(&v).expect("patched fixture serializes")
}

/// [`patch_doc`] against a file, in place.
pub fn patch_file(path: &Path, f: impl FnOnce(&mut serde_json::Value)) {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read {path:?}: {e}"));
    std::fs::write(path, patch_doc(&text, f)).unwrap();
    // A patched body re-declares its plan (spec-0131); a patch to any other
    // document leaves the plan as the test wrote it.
    if path.file_name().is_some_and(|n| n == "quests.json")
        && let Some(dir) = path.parent()
    {
        redeclare_plan(dir);
    }
}

/// The effect list a quest runs when one of its objectives completes —
/// `content.quests[<quest>].on_objective_complete[<objective>]`. Panics if the
/// path is absent, which is the whole point (see [`patch_doc`]).
pub fn objective_effects<'a>(
    doc: &'a mut serde_json::Value,
    quest: usize,
    objective: &str,
) -> &'a mut Vec<serde_json::Value> {
    doc["content"]["quests"][quest]["on_objective_complete"][objective]
        .as_array_mut()
        .unwrap_or_else(|| panic!("quests[{quest}].on_objective_complete[{objective}] is an array"))
}

/// Every validation diagnostic `validate_campaign_with` raises — the list `delvec`
/// prints and derives its exit code from (`compiler::main`).
pub fn validation_diagnostics(
    c: &delvewright_dsl::Campaign,
    items: &delvec::compiler::registry::FullItemRegistry,
    prefabs: &delvec::compiler::registry::PrefabRegistry,
    entities: &delvec::compiler::registry::FullEntityRegistry,
) -> Vec<delvewright_dsl::Diagnostic> {
    delvewright_dsl::validate_campaign_with(c, items, prefabs, entities)
}

// ---------------------------------------------------------------------------
// The declarations every campaign owes
// ---------------------------------------------------------------------------

/// The eleven story-node effect verbs `DW0481` demands a `happening` on, with the
/// verb their placeholder beat states.
const STORY_VERBS: [(&str, &str); 11] = [
    ("open-gate", "opens"),
    ("close-gate", "seals"),
    ("campaign-complete", "survives"),
    ("spawn-wave", "arrives"),
    ("despawn-npc", "departs"),
    ("move-npc", "arrives"),
    ("spawn-npc", "arrives"),
    ("spawn-actor", "arrives"),
    ("despawn-actor", "departs"),
    ("move-actor", "arrives"),
    ("unleash-actor", "arrives"),
];

fn happening(verb: &str, text: String) -> serde_json::Value {
    serde_json::json!({ "verb": verb, "text": text })
}

fn declare_effects(node: &mut serde_json::Value) {
    match node {
        serde_json::Value::Object(map) => {
            let verb = map
                .get("type")
                .and_then(|t| t.as_str())
                .and_then(|t| STORY_VERBS.iter().find(|(v, _)| *v == t).map(|(_, h)| *h));
            if let Some(h) = verb
                && !map.contains_key("happening")
            {
                let t = map["type"].as_str().unwrap().to_string();
                map.insert(
                    "happening".into(),
                    happening(h, format!("the `{t}` beat plays")),
                );
            }
            for v in map.values_mut() {
                declare_effects(v);
            }
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(declare_effects),
        _ => {}
    }
}

/// Fill in the declarations the engine demands of every campaign and that a
/// fixture about something else has no opinion on: a `happening` on every quest,
/// objective, ambush and story-node effect (`DW0481`); a `cast` entry per quest
/// for every stage-2 NPC, standing at its own anchor and offering its tree's root
/// (`DW0460`); a `title` and `hint` on every `kill`, and a `title` and
/// `item_name` on a `collect` that adopts a container (`DW0860`–`DW0863`).
///
/// A field the fixture states is left alone, so a test about one of these
/// declarations writes its own and this never contradicts it. What it never
/// supplies is a wording: a sealed gate's answer is a content decision
/// (`DW0429`), and a fixture that seals something says what the seal answers
/// ([`door_answer`]).
pub fn declare_story(
    quests: &mut serde_json::Value,
    npcs: &serde_json::Value,
    dialogue: &serde_json::Value,
) {
    let roots: std::collections::BTreeMap<String, String> = dialogue["content"]["dialogues"]
        .as_array()
        .map(|trees| {
            trees
                .iter()
                .filter_map(|t| {
                    Some((
                        t["npc"].as_str()?.to_string(),
                        t["root"].as_str()?.to_string(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    let bodies: Vec<(String, String)> = npcs["content"]["npcs"]
        .as_array()
        .map(|ns| {
            ns.iter()
                .filter_map(|n| {
                    Some((
                        n["id"].as_str()?.to_string(),
                        n["anchor"].as_str()?.to_string(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    let content = &mut quests["content"];
    if let Some(list) = content["quests"].as_array_mut() {
        for q in list {
            let id = q["id"].as_str().unwrap_or("").to_string();
            if q.get("happening").is_none() {
                q["happening"] = happening("learns", format!("the party takes on {id}"));
            }
            if let Some(objs) = q["objectives"].as_array_mut() {
                for o in objs {
                    let oid = o["id"].as_str().unwrap_or("").to_string();
                    let kind = o["type"].as_str().unwrap_or("").to_string();
                    if o.get("happening").is_none() {
                        let verb = match kind.as_str() {
                            "reach-anchor" => "arrives",
                            "kill" => "survives",
                            "collect" => "gains",
                            "interact" => "opens",
                            _ => "learns",
                        };
                        o["happening"] = happening(verb, format!("the party completes {oid}"));
                    }
                    if kind == "kill" {
                        if o.get("title").is_none() {
                            o["title"] = serde_json::json!(format!("Fight: {oid}"));
                        }
                        if o.get("hint").is_none() {
                            o["hint"] = serde_json::json!("The wave comes to you here.");
                        }
                    }
                    if kind == "collect" && o.get("holder").is_some() {
                        if o.get("title").is_none() {
                            o["title"] = serde_json::json!(format!("Collect: {oid}"));
                        }
                        if o.get("item_name").is_none() {
                            o["item_name"] = serde_json::json!("the token");
                        }
                    }
                }
            }
            if !bodies.is_empty() {
                if q.get("cast").is_none() {
                    q["cast"] = serde_json::json!({});
                }
                for (npc, anchor) in &bodies {
                    if q["cast"].get(npc).is_none() {
                        q["cast"][npc] = serde_json::json!({
                            "at": anchor,
                            "doing": format!("keeping to {anchor}"),
                            "dialogue": roots.get(npc).cloned().unwrap_or_else(|| "none".to_string()),
                        });
                    }
                }
            }
        }
    }
    if let Some(list) = content.get_mut("ambushes").and_then(|a| a.as_array_mut()) {
        for a in list {
            if a.get("happening").is_none() {
                let id = a["id"].as_str().unwrap_or("").to_string();
                a["happening"] = happening("arrives", format!("ambush {id} springs"));
            }
        }
    }
    declare_effects(content);
}

/// The dialogue half of [`declare_story`]: a `happening` on every option that
/// sets a flag (the story-weight options `DW0481` reads), and on every
/// story-node effect an option runs.
pub fn declare_dialogue_story(dialogue: &mut serde_json::Value) {
    if let Some(trees) = dialogue["content"]["dialogues"].as_array_mut() {
        for t in trees {
            if let Some(nodes) = t["nodes"].as_array_mut() {
                for n in nodes {
                    if let Some(opts) = n["options"].as_array_mut() {
                        for o in opts {
                            let sets_flag = o["effects"]
                                .as_array()
                                .map(|es| es.iter().any(|e| e["type"] == "set-flag"))
                                .unwrap_or(false);
                            if sets_flag && o.get("happening").is_none() {
                                let label = o["label"].as_str().unwrap_or("").to_string();
                                o["happening"] =
                                    happening("believes", format!("the party answers: {label}"));
                            }
                        }
                    }
                }
            }
        }
    }
    declare_effects(&mut dialogue["content"]);
}

/// [`declare_story`] over a campaign directory, in place: `quests.json` against
/// the directory's own `npcs.json` and `dialogue.json`, then the dialogue.
pub fn declare_story_dir(dir: &Path) {
    let read = |name: &str| -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(dir.join(name)).unwrap()).unwrap()
    };
    let npcs = read("npcs.json");
    let dialogue = read("dialogue.json");
    patch_file(&dir.join("quests.json"), |q| {
        declare_story(q, &npcs, &dialogue)
    });
    patch_file(&dir.join("dialogue.json"), declare_dialogue_story);
}

/// [`declare_story`] over a quests document written in a test, against the
/// `npcs.json` and `dialogue.json` of `base` — the campaign directory the
/// document stands in for.
pub fn declared_quests_doc(quests: &str, base: &Path) -> String {
    let read = |name: &str| -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(base.join(name)).unwrap()).unwrap()
    };
    let npcs = read("npcs.json");
    let dialogue = read("dialogue.json");
    patch_doc(quests, |q| declare_story(q, &npcs, &dialogue))
}

/// The hello-room door's own answer (spec-0117 §3a): a `use` trigger at
/// `anchor/door-leaf`, a cell of the door's bars, serving the gate
/// `anchor/door`, answering the presser with `text`. A fixture that seals the
/// door states this, with its own words, as `DW0429` owes.
pub fn door_answer(text: &str) -> String {
    format!(
        r#"{{ "id": "trigger/door-answers", "at": "anchor/door-leaf", "on": {{ "on": "use" }},
   "serves": {{ "gate": "anchor/door" }}, "audience": "presser",
   "effects": [ {{ "type": "narrate", "style": "actionbar", "text": "{text}" }} ] }}"#
    )
}

/// [`door_answer`] as a JSON value, for a test that patches a document.
pub fn door_answer_value(text: &str) -> serde_json::Value {
    serde_json::from_str(&door_answer(text)).expect("the door's answer is JSON")
}

/// [`declare_dialogue_story`] over a dialogue document written in a test.
pub fn declared_dialogue_doc(dialogue: &str) -> String {
    patch_doc(dialogue, declare_dialogue_story)
}

// ---------------------------------------------------------------------------
// A tiled zone, synthesised
// ---------------------------------------------------------------------------

/// Gzip-framed vanilla structure NBT: `size`, a palette and the given non-air
/// cells.
///
/// It writes the `size` tag, which the hand-rolled builders scattered through
/// the emit tests do not — and `size` is the template's own claim about how big
/// it is, which is exactly what `DW0803` compares the metadata against. A
/// generator that omits it produces bytes no extent check can bind to.
pub fn structure_nbt(size: [i32; 3], cells: &[([i32; 3], &str)]) -> Vec<u8> {
    use fastnbt::Value;
    use std::collections::HashMap;
    use std::io::Write;

    let mut names: Vec<String> = Vec::new();
    let mut blocks: Vec<Value> = Vec::new();
    for (p, n) in cells {
        let state = names.iter().position(|x| x == n).unwrap_or_else(|| {
            names.push((*n).to_string());
            names.len() - 1
        });
        let mut b = HashMap::new();
        b.insert(
            "pos".to_string(),
            Value::List(p.iter().map(|v| Value::Int(*v)).collect()),
        );
        b.insert("state".to_string(), Value::Int(state as i32));
        blocks.push(Value::Compound(b));
    }
    let palette = Value::List(
        names
            .iter()
            .map(|n| {
                let mut c = HashMap::new();
                c.insert("Name".to_string(), Value::String(n.clone()));
                Value::Compound(c)
            })
            .collect(),
    );
    let mut root = HashMap::new();
    root.insert(
        "size".to_string(),
        Value::List(size.iter().map(|v| Value::Int(*v)).collect()),
    );
    root.insert("DataVersion".to_string(), Value::Int(4671));
    root.insert("palette".to_string(), palette);
    root.insert("blocks".to_string(), Value::List(blocks));
    let raw = fastnbt::to_bytes(&Value::Compound(root)).unwrap();
    let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    enc.write_all(&raw).unwrap();
    enc.finish().unwrap()
}

/// The zone the tiled-placement tests are built on: a sealed stone corridor
/// `9 x 5 x 60`, which is past the vanilla 48-per-axis cap on `z` and therefore
/// ships as two tiles (`z` 0..47 and 48..59).
pub const TILED_ZONE_SIZE: [i32; 3] = [9, 5, 60];

/// The `z` at which [`TILED_ZONE_SIZE`] is cut, which is the vanilla cap.
pub const TILED_ZONE_CUT: i32 = 48;

/// Every non-air cell of the sealed corridor, in whole-zone coordinates.
///
/// Sealed on all six sides so the world it makes is one a body cannot fall out
/// of: boundary safety is about a campaign's content and must not be the thing
/// a tiling test ends up measuring.
fn tiled_zone_cells() -> Vec<([i32; 3], &'static str)> {
    let [sx, sy, sz] = TILED_ZONE_SIZE;
    let mut cells = Vec::new();
    for z in 0..sz {
        for y in 0..sy {
            for x in 0..sx {
                if x == 0 || x == sx - 1 || y == 0 || y == sy - 1 || z == 0 || z == sz - 1 {
                    cells.push(([x, y, z], "minecraft:stone"));
                } else if y == sy - 2 && z % 6 == 3 && x == sx / 2 {
                    // A light line, so the corridor is a lit interior rather
                    // than a declared-lit claim about a dark box.
                    cells.push(([x, y, z], "minecraft:glowstone"));
                }
            }
        }
    }
    cells
}

/// Write the tiled corridor into `dir` as a prefab library entry: two `.nbt`
/// tiles plus the one metadata document naming them.
///
/// `anchors` is written verbatim into the document, in WHOLE-ZONE coordinates —
/// which is the property tiling must not disturb: an anchor is a fact about the
/// building, and a cut never moves one.
///
/// `extra` is added to the corridor's own cells, also in whole-zone
/// coordinates, and is how a caller puts something in the zone that the cut
/// then has to survive — a pool of water past the cut, say. It is an argument
/// rather than a second writer because what a caller varies is what is IN the
/// zone; a `write_tiled_zone_with_water` would leave whoever wants lava, or a
/// chest, with nowhere to go.
pub fn write_tiled_zone(
    dir: &Path,
    id: &str,
    anchors: serde_json::Value,
    extra: &[([i32; 3], &str)],
) {
    std::fs::create_dir_all(dir).unwrap();
    let [sx, sy, sz] = TILED_ZONE_SIZE;
    let cut = TILED_ZONE_CUT;
    let cells = tiled_zone_cells();
    // Later wins, so `extra` may carve as well as add: a cell it names replaces
    // the shell cell underneath it rather than fighting with it.
    let mut by_pos: std::collections::BTreeMap<[i32; 3], &str> = cells.into_iter().collect();
    for (pos, name) in extra {
        by_pos.insert(*pos, *name);
    }
    let cells: Vec<([i32; 3], &str)> = by_pos.into_iter().collect();
    let mut parts = Vec::new();
    for (i, (z0, depth)) in [(0, cut), (cut, sz - cut)].into_iter().enumerate() {
        let tile: Vec<([i32; 3], &str)> = cells
            .iter()
            .filter(|(p, _)| p[2] >= z0 && p[2] < z0 + depth)
            .map(|(p, n)| ([p[0], p[1], p[2] - z0], *n))
            .collect();
        let file = format!("{id}.x0y0z{i}.nbt");
        std::fs::write(dir.join(&file), structure_nbt([sx, sy, depth], &tile)).unwrap();
        parts.push(serde_json::json!({
            "file": file,
            "id": format!("{id}.x0y0z{i}"),
            "grid_index": [0, 0, i as i32],
            "offset": [0, 0, z0],
            "size": [sx, sy, depth],
        }));
    }
    let meta = serde_json::json!({
        "prefab_id": format!("prefab/{id}"),
        "structure_set": {
            "base": id,
            "size": TILED_ZONE_SIZE,
            "part_max": cut,
            "grid": [1, 1, 2],
            "data_version": 4671,
            "generator": "crates/delvec/tests/common",
            "parts": parts,
        },
        "anchors": anchors,
        "connectors": [],
        "lighting": { "profile": "lit", "measured_min_light": 8, "measured": "2026-08-15" },
        "license": {
            "source": "original",
            "spdx": "GPL-3.0-or-later",
            "note": "Test fixture.",
            "provenance": "Synthesised by crates/delvec/tests/common::write_tiled_zone."
        }
    });
    std::fs::write(
        dir.join(format!("{id}.json")),
        serde_json::to_string_pretty(&meta).unwrap() + "\n",
    )
    .unwrap();
    // The walk plane the zone's own bytes stand a body on. A piece that
    // declares none is `DW0886` on EVERY base (spec-0060 §4), so a synthetic
    // piece without it refuses the campaign around it for a reason no test here
    // is about — the same move [`ocean_prefabs_dir`] makes for a different
    // check. It is measured through the engine's own reader, never typed, so
    // the number a fixture gets and the number the seating derivation expects
    // cannot be two rules that agree.
    declare_walk_y_at(&dir.join(format!("{id}.json")));
}

/// Which ocean-legitimate `hello-room` a fixture wants.
pub enum OceanRoom {
    /// The shore: two courses of solid plinth with a tide pool cut into the
    /// floor course, so the walk plane stands at local y=3 — one block clear of
    /// the sea, which is the island convention. Nothing the sea does reaches it.
    Shore,
    /// The cellar: the same declared waterline, and a room whose floor is the
    /// piece's own local y=0, so its walk plane is a block UNDER the surface.
    /// A legal piece — `DW0344` is satisfied, the waterline really is where the
    /// declaration says — and the shape `DW0851` exists for: open a face and the
    /// sea is on the walk plane.
    Cellar,
}

/// A copy of the prefab library in which `hello-room` is a piece that can stand
/// on an ocean, for every fixture that declares an `ocean` base.
///
/// The shipped `hello-room` cannot. An `ocean` base puts an area origin at
/// y=60 under a sea at 62, and a piece with its floor at local y=0 then stands
/// its walk plane at y=61 — a block under the surface — while declaring nothing
/// about where it meets the sea. That is not a modelling nicety: the room
/// carries four iron bars at local y=1 and 2, `/place template` hands each of
/// them the water already in the cell, and the delivered room floods from its
/// own gate. `DW0344` refuses the placement and `DW0851` refuses the flood, both
/// correctly.
///
/// So an ocean fixture gets a piece built for an ocean: the same room and the
/// same anchor names, with a tide pool whose surface is the sea's own plane, so
/// `waterline_y: 2` is a measurement rather than a fiction. [`OceanRoom`]
/// chooses whether its walk plane stands above that plane or below it.
///
/// Returns the directory, which is a temp copy: nothing here touches the library.
pub fn ocean_prefabs_dir(tag: &str, room: OceanRoom) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    copy_dir_all(&prefabs_dir(), &dir);
    let plinth = match room {
        OceanRoom::Shore => 3,  // solid to local y=2; the walk plane is y=3
        OceanRoom::Cellar => 1, // solid to local y=0; the walk plane is y=1
    };
    let size = [11, plinth + 6, 11];
    let floor = plinth; // the first air course: where a body's feet go
    let mut cells: Vec<([i32; 3], &str)> = Vec::new();
    for x in 0..size[0] {
        for z in 0..size[2] {
            for y in 0..plinth {
                // The shore's tide pool is a cell of the floor course; the
                // cellar has no floor course above the sea, so its water is a
                // sealed well in the corner buttress below.
                let pool = matches!(room, OceanRoom::Shore) && [x, y, z] == [1, 2, 1];
                cells.push((
                    [x, y, z],
                    if pool {
                        "minecraft:water"
                    } else {
                        "minecraft:stone"
                    },
                ));
            }
            // Walls and roof around the room the anchors stand in. Four
            // glowstones in the roof: a dark room is `DW0210`, and a fixture
            // that trips a check it is not about proves nothing about the one
            // it is.
            let lamp = matches!((x, z), (3, 3) | (3, 7) | (7, 3) | (7, 7));
            for y in floor..size[1] {
                if x == 0 || x == size[0] - 1 || z == 0 || z == size[2] - 1 || y == size[1] - 1 {
                    let roof = y == size[1] - 1;
                    cells.push((
                        [x, y, z],
                        if roof && lamp {
                            "minecraft:glowstone"
                        } else {
                            "minecraft:stone"
                        },
                    ));
                }
            }
        }
    }
    if let OceanRoom::Cellar = room {
        // The well: one water cell at local y=2 — the sea's plane, which is what
        // `waterline_y` declares — sealed on every face by the corner buttress,
        // so it is the piece's own water and not a leak (`DW0318`).
        for c in [[1, 1, 1], [1, 3, 1], [2, 2, 1], [1, 2, 2]] {
            cells.push((c, "minecraft:stone"));
        }
        cells.push(([1, 2, 1], "minecraft:water"));
    }
    std::fs::write(dir.join("hello-room.nbt"), structure_nbt(size, &cells)).unwrap();
    let meta = serde_json::json!({
        "prefab_id": "prefab/hello-room",
        "structure": {
            "file": "hello-room.nbt",
            "id": "hello-room",
            "size": size,
            "data_version": 4671,
            "generator": "crates/delvec/tests/common::ocean_prefabs_dir",
        },
        // The piece's own walk plane (spec-0060 §4), which is exactly the
        // number this fixture already computes as `floor`: the first air
        // course, where a body's feet go. An ocean area seating it is placed at
        // `63 - walk_y`, so the shore lands at 60 and the cellar at 62 — and
        // the second is what makes `OceanRoom::Cellar` a piece whose declared
        // waterline cannot meet the sea, which is what it is for.
        "walk_y": floor,
        "waterline_y": 2,
        "anchors": {
            "spawn": { "pos": [5, floor, 2], "facing": "south", "role": "entry" },
            "anchor/keeper-stand": { "pos": [5, floor, 4], "facing": "north" },
            "anchor/exit": { "pos": [5, floor, 8] },
            "anchor/door": {
                "region": { "from": [4, floor, 6], "to": [5, floor + 2, 6] },
                "block": "minecraft:iron_bars"
            },
        },
        "connectors": [],
        "lighting": { "profile": "lit", "measured_min_light": 8, "measured": "2026-08-15" },
        "license": {
            "source": "original",
            "spdx": "GPL-3.0-or-later",
            "note": "Test fixture.",
            "provenance": "Synthesised by crates/delvec/tests/common::ocean_prefabs_dir."
        }
    });
    std::fs::write(
        dir.join("hello-room.json"),
        serde_json::to_string_pretty(&meta).unwrap() + "\n",
    )
    .unwrap();
    dir
}

/// Write a single-template prefab into `dir`: one `.nbt` plus its metadata.
///
/// The companion of [`write_tiled_zone`] on the other packaging, so a test that
/// is about something else — where a piece ends, where its water goes — can
/// compose a piece without caring which packaging it got.
pub fn write_single_prefab(
    dir: &Path,
    id: &str,
    size: [i32; 3],
    cells: &[([i32; 3], &str)],
    anchors: serde_json::Value,
) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join(format!("{id}.nbt")), structure_nbt(size, cells)).unwrap();
    let meta = serde_json::json!({
        "prefab_id": format!("prefab/{id}"),
        "structure": {
            "file": format!("{id}.nbt"),
            "id": id,
            "size": size,
            "data_version": 4671,
            "generator": "crates/delvec/tests/common",
        },
        "anchors": anchors,
        "connectors": [],
        "lighting": { "profile": "lit", "measured_min_light": 8, "measured": "2026-08-15" },
        "license": {
            "source": "original",
            "spdx": "GPL-3.0-or-later",
            "note": "Test fixture.",
            "provenance": "Synthesised by crates/delvec/tests/common::write_single_prefab."
        }
    });
    std::fs::write(
        dir.join(format!("{id}.json")),
        serde_json::to_string_pretty(&meta).unwrap() + "\n",
    )
    .unwrap();
    // The walk plane, measured — see [`write_tiled_zone`]. A piece with no
    // standable cell gets no key and is refused wherever a campaign seats it,
    // which is the honest verdict about such a piece.
    declare_walk_y_at(&dir.join(format!("{id}.json")));
}

/// The hello-world campaign materialised at `dst`, with its one area rebound to
/// `prefab/<id>`. Shared by every test that needs a real campaign around a
/// synthetic piece.
pub fn campaign_bound_to(dst: &Path, id: &str) -> PathBuf {
    std::fs::create_dir_all(dst).unwrap();
    for f in STAGE_FILES {
        std::fs::copy(hello_world_dir().join(f), dst.join(f)).unwrap();
    }
    patch_file(&dst.join("world.json"), |v| {
        v["content"]["areas"][0]["prefab"] = serde_json::json!(format!("prefab/{id}"));
    });
    dst.to_path_buf()
}

/// The parsed campaign at `dir`.
pub fn campaign_at(dir: &Path) -> delvewright_dsl::Campaign {
    let loaded = delvec::compiler::load::load_campaign_dir(dir).expect("the campaign is readable");
    delvec::compiler::load::parse_loaded(&loaded).expect("the campaign parses")
}

/// **The prefab library, with every piece declaring its own outside** — a copy,
/// for the fixtures that put the party outdoors.
///
/// `DW0885` asks a placed piece whether its outward solid boundary is buried or
/// declared, and it asks only where the party's own air reaches: a fixture whose
/// campaign is one sealed room never meets it. A fixture that opens a doorway
/// onto the void, or stands a shore piece under an open sky, does — and the
/// shipped library declares `shown_faces` on some of its pieces and not on
/// others, because which of a piece's sides are finished exterior surface is a
/// claim about the ASSET and is the content repository's to make. Which pieces
/// carry it is a fact about a library this repository does not own, so no
/// fixture may depend on it either way.
///
/// So a fixture about daylight, or teleports, or a boundary drop, gets a library
/// in which every piece says its sides are its own. It is the same move
/// [`ocean_prefabs_dir`] makes for a different check, and for the reason stated
/// there: *a fixture that trips a check it is not about proves nothing about the
/// one it is.* The declaration is honest in these worlds — a free-standing box in
/// a void is a box whose every side is what the player would see.
///
/// It is the whole library rather than a named piece so that a fixture drawing
/// from a POOL, which cannot know which prefab the solver will seat, is covered
/// by the same call.
///
/// Returns the directory, which is a temp copy: nothing here touches the library.
pub fn shown_prefabs_dir(tag: &str) -> PathBuf {
    // A fresh directory per CALL, not per tag. Tests in one binary run on
    // several threads, and a helper that deletes and rewrites one shared path
    // is two tests reading a library while a third is halfway through copying
    // it — an intermittent red, which is an under-specified test rather than
    // something to re-run. The process id is in the name too: the counter is
    // per process, and two test processes over one target directory (two
    // binaries, or two runs) share `CARGO_TARGET_TMPDIR`.
    static NTH: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let nth = NTH.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("shown-{tag}-{}-{nth}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    copy_dir_all(&prefabs_dir(), &dir);
    let mut patched = 0usize;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        if path.file_name().and_then(|f| f.to_str()) == Some("pools.json") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let mut doc: serde_json::Value = serde_json::from_str(&text).unwrap();
        let Some(obj) = doc.as_object_mut() else {
            continue;
        };
        if !obj.contains_key("prefab_id") {
            continue;
        }
        // Exactly the sides that have something on them. `DW0885`'s second arm
        // refuses a `shown_faces` naming a face of pure air — a side that is all
        // doorway is not a side a piece can finish — so a blanket six would be
        // the fixture tripping the very check it is here to step out of the way
        // of. The sides are read off the piece's own bytes, the same way the
        // compiler reads them.
        declare_shown_faces_at(&path);
        // And its own walk plane, measured the same way — off the piece's own
        // bytes, by the engine's own standable rule. `walk_y` is what an ocean
        // area's origin is derived from (spec-0060 §3.2) and it has no default,
        // so a fixture seating a piece that declares none meets `DW0886`
        // instead of the check it is about. Whether the library declares one is
        // the content repository's own business (spec-0060 §8): at the pinned
        // revision every piece does and this write puts back the number that is
        // already there, at the previous pin none did and it supplied all of
        // them. The fixture depends on neither, which is why the measurement is
        // taken here rather than read.
        declare_walk_y_at(&path);
        patched += 1;
    }
    // The binding count of the helper itself: a copy that patched nothing is a
    // library the fixtures below are not actually using, and it would look
    // exactly like one that worked.
    assert!(
        patched > 0,
        "shown_prefabs_dir patched no prefab document in {} — the copy is not the library",
        dir.display()
    );
    dir
}

/// **Declare, on the prefab document at `dir/<id>.json`, the walk plane its own
/// bytes stand a body on** (spec-0060 §4) — the measurement the generator that
/// built the piece writes, taken here for a fixture's private copy of a library
/// that predates the field.
///
/// It is a MEASUREMENT and not a per-tileset constant, and it is taken through
/// the engine's own reader, so the number a fixture gets and the number the
/// seating derivation expects cannot be two rules that agree. A piece with no
/// standable cell gets no key: that piece has no walk plane, and `DW0886` is
/// where a campaign that seats it on a sea learns so.
pub fn declare_walk_y(dir: &Path, id: &str) {
    declare_walk_y_at(&dir.join(format!("{id}.json")));
}

fn declare_walk_y_at(path: &Path) {
    let dir = path.parent().expect("a prefab document has a directory");
    let text = std::fs::read_to_string(path).unwrap();
    let meta = delvewright_dsl::prefab::PrefabMeta::from_json(&text)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let facts = delvec::compiler::seating::PieceFacts::read(&meta, dir)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let Some(walk) = facts.lowest_standable else {
        return;
    };
    let mut doc: serde_json::Value = serde_json::from_str(&text).unwrap();
    doc["walk_y"] = serde_json::json!(walk);
    std::fs::write(path, serde_json::to_string_pretty(&doc).unwrap() + "\n").unwrap();
}

/// **Declare, on the prefab document at `dir/<id>.json`, exactly the sides its
/// own bytes put a block on** (`DW0885`).
///
/// The companion of [`shown_prefabs_dir`] for a fixture that WRITES its own
/// piece rather than copying the library's: same rule, same reading of the same
/// bytes, one implementation.
pub fn declare_shown_faces(dir: &Path, id: &str) {
    declare_shown_faces_at(&dir.join(format!("{id}.json")));
}

fn declare_shown_faces_at(path: &Path) {
    let mut doc: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let dir = path.parent().unwrap().to_path_buf();
    let obj = doc.as_object_mut().unwrap();
    let sides = solid_sides(&dir, obj);
    assert!(
        !sides.is_empty(),
        "{} has no solid cell on any of its six sides",
        path.display()
    );
    obj.insert("shown_faces".to_string(), serde_json::json!(sides));
    std::fs::write(path, serde_json::to_string_pretty(&doc).unwrap() + "\n").unwrap();
}

/// Which of a prefab's six sides carry at least one block, read off the piece's
/// own `.nbt` bytes exactly as the compiler reads them — including a tiled piece,
/// whose tiles are composed back into the one box they were cut out of.
fn solid_sides(dir: &Path, meta: &serde_json::Map<String, serde_json::Value>) -> Vec<String> {
    let mut files: Vec<(String, [i64; 3])> = Vec::new();
    let mut size = [0i64; 3];
    if let Some(st) = meta.get("structure") {
        size = read3(&st["size"]);
        files.push((st["file"].as_str().unwrap().to_string(), [0, 0, 0]));
    } else if let Some(set) = meta.get("structure_set") {
        size = read3(&set["size"]);
        for part in set["parts"].as_array().unwrap() {
            files.push((
                part["file"].as_str().unwrap().to_string(),
                read3(&part["offset"]),
            ));
        }
    }
    let mut present = [[false; 2]; 3];
    for (file, offset) in files {
        let bytes = std::fs::read(dir.join(&file)).unwrap();
        for (cell, name) in delvec::compiler::assembled::structure_named_cells(&bytes) {
            if name == "minecraft:air" {
                continue;
            }
            for axis in 0..3 {
                let c = i64::from(cell[axis]) + offset[axis];
                if c == 0 {
                    present[axis][0] = true;
                }
                if c == size[axis] - 1 {
                    present[axis][1] = true;
                }
            }
        }
    }
    // The six words, in the order the compiler's own vocabulary spells them.
    let names = [["west", "east"], ["down", "up"], ["north", "south"]];
    let mut out: Vec<String> = Vec::new();
    for axis in 0..3 {
        for lo in 0..2 {
            if present[axis][lo] {
                out.push(names[axis][lo].to_string());
            }
        }
    }
    out.sort();
    out
}

fn read3(v: &serde_json::Value) -> [i64; 3] {
    let a = v.as_array().unwrap();
    [
        a[0].as_i64().unwrap(),
        a[1].as_i64().unwrap(),
        a[2].as_i64().unwrap(),
    ]
}

/// **A synthetic stone box as gzipped structure-template bytes**, lit from
/// inside so the darkness gate never pre-empts whatever the caller is proving.
///
/// `open_x0` drops the whole `x == 0` slab — floor, wall and ceiling together.
/// That one flag is the variable two different proofs turn: it makes the column
/// beside the interior floor bottomless, so a body standing there is one step
/// from leaving the world (`DW0322`), and it is also what lets the party's air
/// out of the room, so the piece's own outside becomes something a body can be
/// in front of (`DW0885`).
///
/// Shared rather than copied. It lived in `tests/it/boundary_assembled.rs` and was
/// copied verbatim into a second file, which
/// `tools/ci/check-structure-emitters.py` caught in the only way it can: the copy
/// was a new site naming `fastnbt::to_bytes` that judged no palette, and the
/// repair the tool offers first is an exemption. Two fixtures framing the same
/// box would have been two entries on an exclusion list, which is exactly the
/// growth that check exists to refuse — so the function moved here, both call
/// sites lost the ingredient, and the list got shorter instead.
///
/// The palette is three literal ids in this one function — air, stone,
/// glowstone — and the bytes never leave the test that asks for them: they are
/// handed to `emit::build` in memory and written into no prefab library, which
/// is why this is a fixture and not an emitter.
pub fn box_nbt(size: [i32; 3], open_x0: bool) -> Vec<u8> {
    use fastnbt::Value;
    let [sx, sy, sz] = size;
    let mut blocks: Vec<Value> = Vec::new();
    let mut push = |x: i32, y: i32, z: i32, state: i32| {
        let mut c = std::collections::HashMap::new();
        c.insert(
            "pos".to_string(),
            Value::List(vec![Value::Int(x), Value::Int(y), Value::Int(z)]),
        );
        c.insert("state".to_string(), Value::Int(state));
        blocks.push(Value::Compound(c));
    };
    for x in 0..sx {
        if open_x0 && x == 0 {
            continue;
        }
        for y in 0..sy {
            for z in 0..sz {
                if y == 0 || y == sy - 1 || x == 0 || x == sx - 1 || z == 0 || z == sz - 1 {
                    push(x, y, z, 1); // stone
                }
            }
        }
    }
    // Interior glowstone: the lighting gate is not what these tests are about.
    for x in [2, sx / 2, sx - 3] {
        for z in [2, sz / 2, sz - 3] {
            push(x, sy - 2, z, 2);
        }
    }
    let palette = Value::List(vec![
        box_pal_entry("minecraft:air"),
        box_pal_entry("minecraft:stone"),
        box_pal_entry("minecraft:glowstone"),
    ]);
    let mut root = std::collections::HashMap::new();
    root.insert("DataVersion".to_string(), Value::Int(4671));
    root.insert(
        "size".to_string(),
        Value::List(vec![Value::Int(sx), Value::Int(sy), Value::Int(sz)]),
    );
    root.insert("palette".to_string(), palette);
    root.insert("blocks".to_string(), Value::List(blocks));
    root.insert("entities".to_string(), Value::List(vec![]));
    let raw = fastnbt::to_bytes(&Value::Compound(root)).unwrap();
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    std::io::Write::write_all(&mut gz, &raw).unwrap();
    gz.finish().unwrap()
}

fn box_pal_entry(name: &str) -> fastnbt::Value {
    let mut c = std::collections::HashMap::new();
    c.insert("Name".to_string(), fastnbt::Value::String(name.to_string()));
    fastnbt::Value::Compound(c)
}

/// The block a trap of `trigger` kind is built from, as a test piece places it.
pub fn trap_trigger_block(trigger: delvewright_dsl::TrapTrigger) -> &'static str {
    match trigger {
        delvewright_dsl::TrapTrigger::PressurePlate => "minecraft:stone_pressure_plate",
        delvewright_dsl::TrapTrigger::Tripwire => "minecraft:tripwire",
        delvewright_dsl::TrapTrigger::TrappedChest => "minecraft:trapped_chest",
    }
}

/// Every structure `plan` places, read from `dir`, with each trap's trigger
/// block written into its trigger cell, and a dispenser into each trap's
/// `dispenser` socket, facing the first horizontal neighbour the piece leaves
/// open.
///
/// A trap's trigger and its dispenser are hardware the piece places (`DW0917`,
/// `DW1167`), and the shared test library's pieces carry none: a fixture that
/// hangs a trap on an existing anchor is a piece that places them there, and
/// this is that piece. The fixtures put the socket in a wall, so the dispenser
/// is no step a body can climb, with open air beside it for its mouth (`DW1166`).
/// Only identity-rotated templates are written; a trap cell no such template
/// covers is left alone, so the build says `DW0917` rather than this helper
/// guessing.
pub fn plan_structures_with_trap_triggers(
    plan: &delvec::compiler::plan::Plan,
    dir: &Path,
) -> std::collections::BTreeMap<String, Vec<u8>> {
    use delvec::admit::structure::{PaletteEntry, Structure};
    let mut out = std::collections::BTreeMap::new();
    for area in &plan.areas {
        for piece in &area.pieces {
            for t in &piece.templates {
                let mut bytes = std::fs::read(dir.join(&t.structure_file)).unwrap();
                if piece.rotation == delvec::compiler::solver::Rotation::None {
                    let mut s = Structure::read(&bytes).unwrap();
                    let mut placed = false;
                    for trap in &plan.traps {
                        let c = trap.trigger_cell;
                        let local = [c[0] - t.pos[0], c[1] - t.pos[1], c[2] - t.pos[2]];
                        if s.in_bounds(local) {
                            s.set_cell(
                                local,
                                PaletteEntry::simple(trap_trigger_block(trap.trigger)),
                                None,
                            );
                            placed = true;
                        }
                        if let Some(c) = trap.dispenser {
                            let local = [c[0] - t.pos[0], c[1] - t.pos[1], c[2] - t.pos[2]];
                            // Faced at the first horizontal neighbour the piece
                            // leaves open: the mouth the engine shoots into.
                            let open = [
                                ("north", [0, 0, -1]),
                                ("south", [0, 0, 1]),
                                ("west", [-1, 0, 0]),
                                ("east", [1, 0, 0]),
                            ]
                            .into_iter()
                            .find(|(_, d)| {
                                let n = [local[0] + d[0], local[1] + d[1], local[2] + d[2]];
                                s.in_bounds(n)
                                    && s.entry_at(n).is_none_or(|e| e.name == "minecraft:air")
                            });
                            if let (true, Some((facing, _))) = (s.in_bounds(local), open) {
                                s.set_cell(
                                    local,
                                    PaletteEntry::with_props(
                                        "minecraft:dispenser",
                                        &[("facing", facing), ("triggered", "false")],
                                    ),
                                    Some(delvec::schem::nbt::Nbt::Compound(
                                        [(
                                            "id".to_string(),
                                            delvec::schem::nbt::Nbt::String(
                                                "minecraft:dispenser".to_string(),
                                            ),
                                        )]
                                        .into_iter()
                                        .collect(),
                                    )),
                                );
                                placed = true;
                            }
                        }
                    }
                    if placed {
                        bytes = s.write();
                    }
                }
                out.insert(t.structure_file.clone(), bytes);
            }
        }
    }
    out
}

/// **A hello-world campaign furnished with containers** (spec-0105), written to
/// `dst`: `blocks` are container blocks a stage-7 batch sets at offsets from
/// `anchor/keeper-stand` (each one cell), `collect` replaces the reach
/// objective with a `collect` whose own chest the compiler places at that
/// anchor, and `notice` declares `containers.decoration_notice`. The one
/// fixture every container-census test and remedy row builds from.
pub fn container_campaign(
    dst: &Path,
    blocks: &[([i32; 3], &str)],
    collect: Option<&str>,
    notice: bool,
) -> PathBuf {
    let _ = std::fs::remove_dir_all(dst);
    copy_dir_all(&hello_world_dir(), dst);
    patch_file(&dst.join("quests.json"), |q| {
        let c = &mut q["content"];
        if let Some(anchor) = collect {
            c["quests"][0]["objectives"][1] = serde_json::json!({
                "type": "collect", "id": "obj/exit", "item": "minecraft:bread", "count": 1,
                "anchor": anchor, "after": ["obj/talk"],
                "happening": {"text": "the party takes the bread", "verb": "gains"}
            });
        }
        if notice {
            c["containers"] = serde_json::json!({
                "decoration_notice": {"text": "The keep was stripped bare before you came.", "sound": "minecraft:block.barrel.close"}
            });
        }
    });
    if !blocks.is_empty() {
        let mut edits = Vec::new();
        for (i, (off, block)) in blocks.iter().enumerate() {
            edits.push(serde_json::json!({
                "verb": "select", "name": format!("region/c{i}"),
                "shape": {"frame": {"kind": "anchor-relative", "anchor": "anchor/keeper-stand"},
                          "kind": "box", "min": off, "max": off}
            }));
            edits.push(serde_json::json!({
                "verb": "fill", "region": format!("region/c{i}"),
                "recipe": {"blocks": [{"block": block, "weight": 1.0}]}
            }));
        }
        let doc = serde_json::json!({
            "dsl_version": delvewright_dsl::DSL_VERSION,
            "campaign_id": "hello-world",
            "stage": "world-edits",
            "content": {"batches": [{"area": "area/keep", "id": "batch/containers", "edits": edits}]}
        });
        std::fs::write(
            dst.join("world-edits.json"),
            serde_json::to_string_pretty(&doc).unwrap(),
        )
        .unwrap();
    }
    dst.to_path_buf()
}

// ---------------------------------------------------------------------------
// spec-0111: hello-room carrying item holders
// ---------------------------------------------------------------------------

/// One template entity: `id` at local `cell`, with `extra` keys in its `nbt`.
pub fn holder_entity(
    id: &str,
    cell: [i32; 3],
    frame: bool,
    extra: &[(&str, delvec::admit::Nbt)],
) -> delvec::admit::Nbt {
    let mut nbt = std::collections::BTreeMap::new();
    nbt.insert("id".to_string(), delvec::admit::Nbt::String(id.to_string()));
    for (k, v) in extra {
        nbt.insert((*k).to_string(), v.clone());
    }
    let mut c = std::collections::BTreeMap::new();
    let y = f64::from(cell[1]) + if frame { 0.5 } else { 0.0 };
    c.insert(
        "pos".to_string(),
        delvec::admit::Nbt::List(vec![
            delvec::admit::Nbt::Double(f64::from(cell[0]) + 0.5),
            delvec::admit::Nbt::Double(y),
            delvec::admit::Nbt::Double(f64::from(cell[2]) + 0.5),
        ]),
    );
    c.insert(
        "blockPos".to_string(),
        delvec::admit::Nbt::List(cell.iter().map(|v| delvec::admit::Nbt::Int(*v)).collect()),
    );
    c.insert("nbt".to_string(), delvec::admit::Nbt::Compound(nbt));
    delvec::admit::Nbt::Compound(c)
}

/// The west-wall frame (facing east, hung on the wall at x = 0) and the stand
/// on the floor of hello-room, as local cells.
pub const FRAME: [i32; 3] = [1, 2, 2];
pub const STAND: [i32; 3] = [8, 1, 2];

/// A private copy of the pinned library whose hello-room carries `entities`,
/// with `anchor/frame` and `anchor/rack` declared at the frame's and the
/// stand's cells.
pub fn holder_prefabs(dst: &Path, entities: Vec<delvec::admit::Nbt>) -> PathBuf {
    let _ = std::fs::remove_dir_all(dst);
    copy_dir_all(&prefabs_dir(), dst);
    let nbt = dst.join("hello-room.nbt");
    let mut s = delvec::admit::structure::Structure::read(&std::fs::read(&nbt).unwrap()).unwrap();
    s.entities = entities;
    std::fs::write(&nbt, s.write()).unwrap();
    patch_file(&dst.join("hello-room.json"), |m| {
        m["anchors"]["anchor/frame"] = serde_json::json!({"pos": FRAME, "facing": "east"});
        m["anchors"]["anchor/rack"] = serde_json::json!({"pos": STAND, "facing": "south"});
    });
    dst.to_path_buf()
}

pub fn frame_entity() -> delvec::admit::Nbt {
    holder_entity(
        "minecraft:glow_item_frame",
        FRAME,
        true,
        &[("Facing", delvec::admit::Nbt::Byte(5))],
    )
}

pub fn stand_entity() -> delvec::admit::Nbt {
    holder_entity(
        "minecraft:armor_stand",
        STAND,
        false,
        &[("ShowArms", delvec::admit::Nbt::Byte(0))],
    )
}

/// The story world whose plan row realizes declared branch `id` (spec-0108
/// §4.3: `validation/branch-plan.json`'s rows are worlds, each naming the
/// branches its flags realize) — its index `k`, for `world-path-<k>.json`,
/// `world-waypoints-<k>.json` and `world-chronicle-<k>.md`.
pub fn world_of_branch(plan: &serde_json::Value, id: &str) -> usize {
    plan["branches"]
        .as_array()
        .expect("the plan has rows")
        .iter()
        .find(|w| {
            w["branches"]
                .as_array()
                .is_some_and(|bs| bs.iter().any(|b| b == id))
        })
        .and_then(|w| w["id"].as_str())
        .and_then(|s| s.strip_prefix("world/"))
        .and_then(|k| k.parse().ok())
        .unwrap_or_else(|| panic!("no world realizes {id}: {plan:#}"))
}

/// [`world_of_branch`] over a build's output map: the `validation/` file of the
/// world realizing `id`, `what` being `path` or `waypoints`.
pub fn world_file_of(out: &delvec::compiler::emit::BuildOutput, id: &str, what: &str) -> String {
    let plan: serde_json::Value = serde_json::from_slice(
        out.get("validation/branch-plan.json")
            .expect("the build exports a branch plan"),
    )
    .expect("the plan is JSON");
    format!(
        "validation/world-{what}-{}.json",
        world_of_branch(&plan, id)
    )
}
/// A `horizon` of `base` in the object form, its ground a declared silence
/// that lets a playing track run out (spec-0109: every ground states its
/// music). For a case about something other than music.
#[allow(dead_code)]
pub fn horizon(base: &str) -> serde_json::Value {
    serde_json::json!({ "base": base, "attributes": { "audio/background_music": {} } })
}

/// **The gallery's site-plan point, every program place committed** (spec-0122
/// §6): the overlay materialised at `<root>/site-plan` as
/// [`gallery_site_plan_at`] makes it, the generator's pieces at
/// `<root>/prefabs` (the pieces the point's non-program rows name), and every
/// program place detailed into that library by one `delvec detail --all` — the
/// state `tools/ci/gallery-prefabs.py` leaves, with the program rows stripped
/// first so no place is judged against a piece not yet made. Returns
/// `(campaign, prefabs)`.
#[allow(dead_code)]
pub fn gallery_site_plan_detailed(root: &Path) -> (PathBuf, PathBuf) {
    // One `detail --all` per machine and engine (spec-0126 §4.2): the detailed
    // point is built once into the cache, keyed by the gallery's tracked files
    // and the `delvec` that details it, and every caller gets its own copy to
    // patch and commit into.
    let cached = built::built(
        "gallery-site-plan-detailed",
        built::Inputs::new()
            .text("the gallery's site-plan point, every place detailed by `detail --all`")
            .tracked(&repo_root(), "gallery"),
        gallery_site_plan_detailed_into,
    );
    let prefabs = root.join("prefabs");
    let campaign = root.join("site-plan");
    let _ = std::fs::remove_dir_all(&prefabs);
    let _ = std::fs::remove_dir_all(&campaign);
    copy_dir_all(&cached.join("prefabs"), &prefabs);
    copy_dir_all(&cached.join("site-plan"), &campaign);
    (campaign, prefabs)
}

/// The gallery's solid site-plan point, every place detailed, with the
/// library its `detail --all` committed its pieces into: built once per
/// machine and engine (spec-0126 §4.2) and copied to `root`.
pub fn gallery_site_plan_solid_detailed(root: &Path) -> (PathBuf, PathBuf) {
    let cached = built::built(
        "gallery-site-plan-solid-detailed",
        built::Inputs::new()
            .text("the gallery's solid site-plan point, every place detailed by `detail --all`")
            .tracked(&repo_root(), "gallery")
            .tracked(&repo_root(), "tools/ci/gallery_domain.py"),
        gallery_site_plan_solid_detailed_into,
    );
    let campaign = root.join("site-plan-solid");
    let prefabs = root.join("prefabs-solid");
    let _ = std::fs::remove_dir_all(&campaign);
    let _ = std::fs::remove_dir_all(&prefabs);
    copy_dir_all(&cached.join("site-plan-solid"), &campaign);
    copy_dir_all(&cached.join("prefabs"), &prefabs);
    (campaign, prefabs)
}

fn gallery_site_plan_solid_detailed_into(dir: &Path) {
    let (_, pieces) = gallery_primary_at(&dir.join("primary"));
    let prefabs = dir.join("prefabs");
    copy_dir_all(&pieces, &prefabs);
    let campaign = dir.join("site-plan-solid");
    let python = std::env::var("DELVEWRIGHT_PYTHON").unwrap_or_else(|_| "python3".to_string());
    // The domain tool runs the gallery generator through `$CARGO`.
    let out = build_toolchain(&mut std::process::Command::new(python))
        .arg(repo_root().join("tools/ci/gallery_domain.py"))
        .args(["materialise", "--point", "site-plan-solid"])
        .arg(&campaign)
        .output()
        .expect("run gallery_domain.py");
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let stems: Vec<String> = std::fs::read_dir(campaign.join("programs"))
        .unwrap()
        .filter_map(|e| {
            let p = e.unwrap().path();
            (p.extension().and_then(|x| x.to_str()) == Some("json"))
                .then(|| p.file_stem().unwrap().to_string_lossy().to_string())
        })
        .collect();
    patch_file(&campaign.join("detail-plan.json"), |v| {
        v["content"]["details"].as_array_mut().unwrap().retain(|r| {
            let place = r["place"].as_str().unwrap();
            !stems.iter().any(|s| place == format!("node/{s}"))
        });
    });
    let all = std::process::Command::new(env!("CARGO_BIN_EXE_delvec"))
        .arg("--prefabs")
        .arg(&prefabs)
        .arg("detail")
        .arg(&campaign)
        .arg("--all")
        .output()
        .expect("run delvec");
    assert!(
        all.status.success(),
        "`detail --all` over the gallery's solid site-plan point exited {:?}: {}",
        all.status,
        String::from_utf8_lossy(&all.stderr)
    );
}

/// The build behind `gallery_site_plan_detailed`: the gallery primary's
/// pieces as the library, the site-plan point with its committed programs'
/// detail rows removed, and `detail --all` over it.
fn gallery_site_plan_detailed_into(root: &Path) {
    let (_, pieces) = gallery_primary_at(&root.join("primary"));
    let prefabs = root.join("prefabs");
    let _ = std::fs::remove_dir_all(&prefabs);
    copy_dir_all(&pieces, &prefabs);
    let campaign = root.join("site-plan");
    gallery_site_plan_at(&campaign);
    let stems: Vec<String> = std::fs::read_dir(campaign.join("programs"))
        .unwrap()
        .filter_map(|e| {
            let p = e.unwrap().path();
            (p.extension().and_then(|x| x.to_str()) == Some("json"))
                .then(|| p.file_stem().unwrap().to_string_lossy().to_string())
        })
        .collect();
    patch_file(&campaign.join("detail-plan.json"), |v| {
        let rows = v["content"]["details"].as_array_mut().unwrap();
        rows.retain(|r| {
            let place = r["place"].as_str().unwrap();
            !stems.iter().any(|s| place == format!("node/{s}"))
        });
    });
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_delvec"))
        .arg("--prefabs")
        .arg(&prefabs)
        .arg("detail")
        .arg(&campaign)
        .arg("--all")
        .output()
        .expect("run delvec");
    assert!(
        out.status.success(),
        "`detail --all` over the gallery's site-plan point exited {:?}: {}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
}

/// The plan at `dir` re-declared from the expansion a test wrote (spec-0131):
/// every planned quest's `activity` becomes the acts its stage-5 objectives
/// perform (`Quest::objective_acts`, the one derivation), so a fixture whose
/// body a test replaced keeps its plan true by construction. Called by
/// [`materialize_from`] and by [`patch_file`] whenever `quests.json` is the file
/// patched. A campaign that does not parse is left as it is — that is the
/// test's own finding. `DW1079` itself is exercised by `it/line_activity.rs`,
/// never through this.
pub fn redeclare_plan(dir: &Path) {
    let read = |n: &str| std::fs::read_to_string(dir.join(n)).ok();
    let (Some(world), Some(npcs), Some(classes), Some(quest_plan), Some(quests), Some(dialogue)) = (
        read("world.json"),
        read("npcs.json"),
        read("classes.json"),
        read("quest-plan.json"),
        read("quests.json"),
        read("dialogue.json"),
    ) else {
        return;
    };
    let raw = delvewright_dsl::RawCampaign {
        world,
        npcs,
        classes,
        quest_plan,
        quests,
        dialogue,
        world_edits: read("world-edits.json"),
        geometry_brief: read("geometry-brief.json"),
        layout_graph: read("layout-graph.json"),
        site_plan: read("site-plan.json"),
        detail_plan: read("detail-plan.json"),
        design: read("design.json"),
    };
    let Ok(c) = parse_raw(&raw) else {
        return;
    };
    let by_id: std::collections::BTreeMap<&str, &delvewright_dsl::Quest> = c
        .quests
        .content
        .quests
        .iter()
        .map(|q| (q.id.as_str(), q))
        .collect();
    let plan_path = dir.join("quest-plan.json");
    let text = std::fs::read_to_string(&plan_path).unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&text).expect("the plan is JSON");
    for (i, planned) in c.quest_plan.content.quests.iter().enumerate() {
        let Some(q) = by_id.get(planned.id.as_str()) else {
            continue;
        };
        let acts: std::collections::BTreeSet<delvewright_dsl::Act> = q
            .objectives
            .iter()
            .flat_map(|o| q.objective_acts(&c, o))
            .collect();
        v["content"]["quests"][i]["activity"] =
            serde_json::json!(acts.iter().map(|a| a.as_str()).collect::<Vec<_>>());
    }
    std::fs::write(&plan_path, patch_doc(&text, |p| *p = v)).unwrap();
}

/// **The one door a helper here parses a campaign by**: the compiler's
/// [`delvec::compiler::load::parse_raw`], which reads the campaign's
/// conditions, so no helper can hand a proof a campaign whose conditions
/// nobody read.
pub fn parse_raw(
    raw: &delvewright_dsl::RawCampaign,
) -> Result<delvewright_dsl::Campaign, Vec<delvewright_dsl::Diagnostic>> {
    delvec::compiler::load::parse_raw(raw)
}

/// **A trigger that fires when a body enters a counted box** (spec-0145
/// §5.3): the `on` of a `when` over the census `state`, its condition — one
/// `party` clause, `if score {{score:<state>}} matches 1..` — declared in the
/// stage-5 `content` where it is not yet. The condition's id is
/// `condition/<the datum's local id>`.
pub fn census_when(content: &mut serde_json::Value, state: &str) -> serde_json::Value {
    let local = state.strip_prefix("state/").unwrap_or(state);
    let id = format!("condition/{local}");
    if !content["conditions"].is_array() {
        content["conditions"] = serde_json::json!([]);
    }
    let list = content["conditions"].as_array_mut().unwrap();
    if !list.iter().any(|c| c["id"] == id.as_str()) {
        list.push(serde_json::json!({
            "id": id,
            "subject": "party",
            "test": [format!("if score {{{{score:{state}}}}} matches 1..")],
        }));
    }
    serde_json::json!({ "on": "when", "condition": id })
}

/// [`redeclare_plan`] for a campaign held in memory: the plan of `raw`
/// re-declared from the expansion it carries. A campaign that does not parse
/// is returned unchanged.
pub fn declared(mut raw: delvewright_dsl::RawCampaign) -> delvewright_dsl::RawCampaign {
    let Ok(c) = parse_raw(&raw) else {
        return raw;
    };
    let by_id: std::collections::BTreeMap<&str, &delvewright_dsl::Quest> = c
        .quests
        .content
        .quests
        .iter()
        .map(|q| (q.id.as_str(), q))
        .collect();
    let plan = &c.quest_plan.content.quests;
    raw.quest_plan = patch_doc(&raw.quest_plan, |v| {
        for (i, planned) in plan.iter().enumerate() {
            let Some(q) = by_id.get(planned.id.as_str()) else {
                continue;
            };
            let acts: std::collections::BTreeSet<delvewright_dsl::Act> = q
                .objectives
                .iter()
                .flat_map(|o| q.objective_acts(&c, o))
                .collect();
            v["content"]["quests"][i]["activity"] =
                serde_json::json!(acts.iter().map(|a| a.as_str()).collect::<Vec<_>>());
        }
    });
    raw
}

/// **The kind a step of an exported path is** (spec-0150 §3): a `perform`
/// step's verb (`of.verb`, format 23) or `play` for a play's, else the step's
/// own `action`. A test that asked a format-22 step for its `action` asks
/// this, and asks `action == "perform"` where the verb collapses.
pub fn kind_of(step: &serde_json::Value) -> &str {
    if step["action"] == "perform" {
        if step["of"]["play"].is_string() {
            return "play";
        }
        return step["of"]["verb"].as_str().unwrap_or("perform");
    }
    step["action"].as_str().unwrap_or("")
}

/// **The `perform` step's inputs of kind `kind`** (spec-0150 §3), in order.
pub fn inputs_of<'v>(step: &'v serde_json::Value, kind: &str) -> Vec<&'v serde_json::Value> {
    step["steps"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|i| i["do"] == kind)
        .collect()
}

/// **The cell a `perform` step's last input with a `stand` stands in**, the
/// place a format-22 step named as its `stand` (or its `pos` for a walk).
pub fn stand_of(step: &serde_json::Value) -> Option<[i64; 3]> {
    step["steps"]
        .as_array()?
        .iter()
        .rev()
        .find_map(|i| serde_json::from_value(i.get("stand")?.clone()).ok())
}

/// **What a step of an exported path is of** (spec-0150 §3): a `perform`
/// step's `of.id` (`of.play` for a play's), else the step's `objective`,
/// `trigger` or `vehicle`.
pub fn id_of(step: &serde_json::Value) -> Option<&str> {
    if step["action"] == "perform" {
        return step["of"]["id"].as_str().or(step["of"]["play"].as_str());
    }
    ["objective", "trigger", "vehicle"]
        .iter()
        .find_map(|k| step[*k].as_str())
}

/// **The cell a `perform` step's act is aimed at** (spec-0150 §3): a block
/// target's `cell`, or the cell a body target's feet stand in — the place a
/// format-22 press step named as its `pos`.
pub fn act_cell(step: &serde_json::Value) -> Option<[i64; 3]> {
    step["steps"].as_array()?.iter().rev().find_map(|i| {
        let t = i.get("target")?;
        if let Some(c) = t.get("cell") {
            return serde_json::from_value(c.clone()).ok();
        }
        let at: [f64; 3] = serde_json::from_value(t.get("at")?.clone()).ok()?;
        Some(at.map(|v| v.floor() as i64))
    })
}

/// Whether a `perform` step is walked crouched (spec-0150 §5: a `sneak`
/// held in front of its `go`) — the format-22 step's `sneak: true`.
pub fn crouched(step: &serde_json::Value) -> bool {
    step["steps"]
        .as_array()
        .is_some_and(|i| i.iter().any(|x| x["do"] == "sneak" && x["held"] == true))
}

/// **Every line a build speaks for the harness is told to the harness's tag
/// alone**, and nothing the build emits puts that tag on a player: a play with
/// no harness attached prints none. Asked of every build [`build_and_look`]
/// proves; answers how many lines of each marker it read.
#[allow(dead_code)]
pub fn harness_lines(
    out: &delvec::compiler::emit::BuildOutput,
) -> std::collections::BTreeMap<String, usize> {
    let mut read = std::collections::BTreeMap::new();
    for (path, bytes) in out {
        if !path.ends_with(".mcfunction") {
            continue;
        }
        let body = std::str::from_utf8(bytes).expect("a function is text");
        for line in body.lines().filter(|l| !l.starts_with('#')) {
            assert!(
                !line.contains("add dw_harness"),
                "{path}: the build enrols a player: {line}"
            );
            let Some(at) = line.find("[dw:") else {
                continue;
            };
            assert!(
                line.contains("tellraw @a[tag=dw_harness] {"),
                "{path}: a line of the harness's channel is told to a player: {line}"
            );
            let token = line[at + 4..].split(' ').next().unwrap_or_default();
            *read.entry(token.to_string()).or_insert(0) += 1;
        }
    }
    read
}

/// **A shortfall is refused where it was** (spec-0151 criterion 5): the
/// proven build of the inputs, and — when it is refused — the look build of
/// the same inputs, which no check refuses. A refusal of a code a derivation
/// records as a shortfall leaves the look build written, `look_only`, and
/// saying it left at least one shortfall unrefused; a refusal of a check's
/// code leaves it written too. Only an underivable input (a validity code
/// raised before any check) stops both. Returns the proven build's result.
#[allow(dead_code, clippy::too_many_arguments)]
pub fn build_and_look(
    plan: &delvec::compiler::plan::Plan,
    inputs: &std::collections::BTreeMap<String, Vec<u8>>,
    structures: &std::collections::BTreeMap<String, Vec<u8>>,
    tree: &delvec::compiler::commands::CommandTree,
    prefabs: &delvec::compiler::registry::PrefabRegistry,
    language: Option<&str>,
    skins: &std::collections::BTreeMap<String, Vec<u8>>,
) -> Result<delvec::compiler::emit::BuildOutput, delvec::compiler::emit::BuildFailure> {
    use delvec::compiler::emit::{self, BuildFailure};
    let proven = emit::build(plan, inputs, structures, tree, prefabs, language, skins);
    if let Ok(out) = &proven {
        harness_lines(out);
    }
    let Err(BuildFailure::Diagnostic { code, .. }) = &proven else {
        return proven;
    };
    let look = emit::build_look(plan, inputs, structures, tree, prefabs, language, skins);
    let code = code.to_string();
    match look {
        Ok((out, line)) => {
            let manifest: serde_json::Value =
                serde_json::from_slice(&out["manifest.json"]).unwrap();
            assert_eq!(manifest["look_only"], true, "{code}: the look build's mark");
            let short: usize = line
                .split("; ")
                .nth(1)
                .and_then(|t| t.split(' ').next())
                .and_then(|n| n.parse().ok())
                .unwrap_or_else(|| panic!("{code}: the look line `{line}`"));
            if SHORTFALL_CODES.contains(&code.as_str()) {
                assert!(
                    short > 0,
                    "{code}: the proven build refused a shortfall and the look build counted \
                     none: `{line}`"
                );
            }
            eprintln!("look binding: {code} refused by the proven build; the look build: {line}");
        }
        Err(BuildFailure::Diagnostic {
            code: look_code, ..
        }) => {
            assert!(
                !SHORTFALL_CODES.contains(&code.as_str()),
                "{code}: a shortfall stopped the look build (`{look_code}`)"
            );
            assert!(
                delvewright_dsl::diagnostic::declared()
                    .iter()
                    .any(|d| look_code == d.code
                        && matches!(d.kind, delvewright_dsl::diagnostic::Kind::Validity)),
                "{code}: the look build was stopped by `{look_code}`, which is not an \
                 underivable input's validity code"
            );
        }
        Err(other) => panic!("{code}: the look build failed: {other:?}"),
    }
    proven
}

/// The codes a derivation records as a shortfall (spec-0151 §3), which a
/// check refuses in a proven build and a look build counts.
#[allow(dead_code)]
pub const SHORTFALL_CODES: &[&str] = &[
    "DW0211", "DW0307", "DW0312", "DW0316", "DW0325", "DW0363", "DW0386", "DW0387", "DW0442",
    "DW0445", "DW0447", "DW0494", "DW0525", "DW0526", "DW1037", "DW1042", "DW1084", "DW1141",
    "DW1166", "DW1167",
];

/// [`build_and_look`] through the command line: `delvec build --look` of a
/// campaign the proven build refused with the shortfall `code` writes its
/// tree and counts at least one shortfall left unrefused.
#[allow(dead_code)]
pub fn cli_look_counts_a_shortfall(campaign: &Path, prefabs: &Path, code: &str) {
    let out = campaign.with_extension("look-out");
    let _ = std::fs::remove_dir_all(&out);
    let o = std::process::Command::new(env!("CARGO_BIN_EXE_delvec"))
        .arg("build")
        .arg(campaign)
        .arg("-o")
        .arg(&out)
        .arg("--prefabs")
        .arg(prefabs)
        .arg("--look")
        .output()
        .unwrap();
    let log = String::from_utf8_lossy(&o.stderr);
    assert!(o.status.success(), "{code}: the look build failed:\n{log}");
    let line = log
        .lines()
        .find(|l| l.starts_with("look: unproven — "))
        .unwrap_or_else(|| panic!("{code}: the look build says nothing of itself:\n{log}"));
    let short: usize = line
        .split("; ")
        .nth(1)
        .and_then(|t| t.split(' ').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    assert!(
        short > 0,
        "{code}: the look build counted no shortfall: `{line}`"
    );
    eprintln!("look binding: {code} refused by the proven build; the look build: {line}");
    let _ = std::fs::remove_dir_all(&out);
}
