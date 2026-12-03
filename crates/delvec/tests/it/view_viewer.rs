//! `delvec viewer` — the interactive review page.
//!
//! These need neither a GPU nor the (never-committed, EULA-gated) client jar:
//! `--textures` accepts an unpacked resource directory as well as a jar, so the
//! tests build a small one whose blockstates, models and textures are exactly
//! the ones the fixture prefabs name. What the real jar produces is a picture,
//! and a picture is not what CI can judge; what CI can prove is that the page is
//! self-contained, deterministic, reassembles a tiled zone, and is honest about
//! every blockstate it cannot draw as the game draws it.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::common;

const BIN: &str = env!("CARGO_BIN_EXE_delvec");

fn tmp(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("delve-viewer-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A prefab from the library at the pinned content commit (`common::pinned`).
/// A piece the pin does not carry is a failure, never a skip.
fn prefab(name: &str) -> PathBuf {
    let p = common::pinned::prefabs().join(name);
    assert!(
        p.is_file(),
        "{} is not in the pinned prefab library",
        p.display()
    );
    p
}

/// The structure reader parses a real library piece: the size its metadata
/// declares, a namespaced palette, and every block indexing into it.
#[test]
fn parses_keep_gate_room() {
    let p = prefab("keep-gate-room.nbt");
    let st = delvec::compiler::view::nbt::parse_structure(&p).expect("parse");
    assert_eq!(st.size, [7, 5, 9], "keep-gate-room metadata size");
    assert!(!st.palette.is_empty());
    assert!(st.palette.iter().any(|s| s.starts_with("minecraft:")));
    assert!(!st.blocks.is_empty());
    assert!(st.blocks.iter().all(|(_, i)| *i < st.palette.len()));
}

/// One 16×16 opaque PNG, written once and shared by every fake texture. The
/// pixels do not matter to anything under test; that the file decodes does.
fn png_bytes() -> Vec<u8> {
    let img = image::RgbaImage::from_pixel(16, 16, image::Rgba([120, 120, 120, 255]));
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img)
        .write_to(&mut out, image::ImageOutputFormat::Png)
        .unwrap();
    out.into_inner()
}

/// Every block id a prefab's palette names.
fn blocks_in(nbt: &Path) -> BTreeSet<String> {
    let st = delvec::compiler::view::nbt::parse_structure(nbt).expect("parse prefab");
    st.palette
        .iter()
        .filter(|s| !delvec::compiler::view::blockcolor::is_air(s))
        .map(|s| {
            let (ns, id) = delvec::compiler::view::blockcolor::base_id(s);
            format!("{ns}:{id}")
        })
        .collect()
}

/// Blocks the fake pack gives a `multipart` definition to, keyed on the four
/// connection flags — the shape vanilla gives a bars/fence/wall block.
///
/// One block is enough and it has to be a real one: the whole point of the
/// under-specification finding is that a definition SELECTS a model with a
/// property the palette leaves out, and a pack whose every definition is a
/// single empty variant key selects nothing with anything.
const MULTIPART_BLOCKS: &[&str] = &["minecraft:iron_bars"];

/// An unpacked resource directory covering `blocks`, minus anything in `omit`.
///
/// Each block gets a one-variant definition pointing at one full-cube model with
/// one texture — except the blocks in [`MULTIPART_BLOCKS`], which get vanilla's
/// own shape: a post plus one arm per connected side. That is a resource pack,
/// as far as everything under test is concerned, and it needs no jar.
fn fake_pack(root: &Path, blocks: &BTreeSet<String>, omit: &[&str]) {
    let states = root.join("assets/minecraft/blockstates");
    let models = root.join("assets/minecraft/models/block");
    let textures = root.join("assets/minecraft/textures/block");
    for d in [&states, &models, &textures] {
        std::fs::create_dir_all(d).unwrap();
    }
    let png = png_bytes();
    for block in blocks {
        let id = block.split_once(':').map(|(_, i)| i).unwrap_or(block);
        if omit.contains(&block.as_str()) {
            continue;
        }
        let definition = if MULTIPART_BLOCKS.contains(&block.as_str()) {
            let arms: Vec<String> = ["north", "east", "south", "west"]
                .iter()
                .map(|side| {
                    format!(
                        r#"{{"when":{{"{side}":"true"}},"apply":{{"model":"minecraft:block/{id}"}}}}"#
                    )
                })
                .collect();
            format!(
                r#"{{"multipart":[{{"apply":{{"model":"minecraft:block/{id}"}}}},{}]}}"#,
                arms.join(",")
            )
        } else {
            format!(r#"{{"variants":{{"":{{"model":"minecraft:block/{id}"}}}}}}"#)
        };
        std::fs::write(states.join(format!("{id}.json")), definition).unwrap();
        let faces = ["down", "up", "north", "south", "west", "east"]
            .map(|f| format!(r##""{f}":{{"texture":"#all"}}"##))
            .join(",");
        std::fs::write(
            models.join(format!("{id}.json")),
            format!(
                r#"{{"textures":{{"all":"minecraft:block/{id}"}},"elements":[{{"from":[0,0,0],"to":[16,16,16],"faces":{{{faces}}}}}]}}"#
            ),
        )
        .unwrap();
        std::fs::write(textures.join(format!("{id}.png")), &png).unwrap();
    }
}

/// Build a pack for one prefab and return its path.
fn pack_for(dir: &Path, nbt: &Path, omit: &[&str]) -> PathBuf {
    let root = dir.join("pack");
    fake_pack(&root, &blocks_in(nbt), omit);
    root
}

/// A prefab document beside `nbt` declaring no anchors and nothing else.
///
/// It declares no anchors on purpose: "no anchors" and "no document" are two
/// different claims.
fn anchorless_sidecar(nbt: &Path) {
    std::fs::write(
        nbt.with_extension("json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "prefab_id": "prefab/fixture",
            "anchors": {},
        }))
        .unwrap(),
    )
    .unwrap();
}

fn viewer(nbt: &Path, out: &Path, pack: &Path) -> std::process::Output {
    Command::new(BIN)
        .arg("viewer")
        .arg("--textures")
        .arg(pack)
        .arg(nbt)
        .arg("-o")
        .arg(out)
        .output()
        .unwrap()
}

#[test]
fn a_page_is_self_contained_and_names_its_prefab() {
    let nbt = prefab("keep-gate-room.nbt");
    let dir = tmp("selfcontained");
    let pack = pack_for(&dir, &nbt, &[]);
    let out = dir.join("page.html");

    let r = viewer(&nbt, &out, &pack);
    assert_eq!(r.status.code(), Some(0), "{r:?}");

    let html = std::fs::read_to_string(&out).unwrap();
    // The Artifact CSP blocks every external host, so a page that FETCHES from
    // one is a page the reviewer opens to nothing. What matters is the fetch,
    // not the letters: the vendored renderer's bundled licence notices name
    // their projects' repositories, and a URL in a comment reaches nobody.
    for probe in [
        "src=\"http",
        "href=\"http",
        "<script src",
        "<link ",
        "@import",
        "url(http",
        "fetch(",
        "XMLHttpRequest",
        "importScripts",
    ] {
        assert!(
            !html.contains(probe),
            "page reaches outside itself via {probe}"
        );
    }
    assert!(html.contains("keep-gate-room"), "page names its prefab");
    assert!(html.contains("delvewright.prefab-viewer/2"));
    // The player point of view is the point of the tool; the constant must
    // reach the page rather than being reimplemented there.
    assert!(html.contains("1.62"), "player eye height reaches the page");
    // And the renderer rides inside it, patched.
    assert!(html.contains("entity/banner_base"));
    assert!(!html.contains("entity/banner/banner_base"));
}

/// ADR-0006 applies to everything the pipeline emits, this page included.
#[test]
fn the_same_prefab_produces_a_byte_identical_page() {
    let nbt = prefab("keep-gate-room.nbt");
    let dir = tmp("determinism");
    let pack = pack_for(&dir, &nbt, &[]);
    let mut pages = Vec::new();
    for i in 0..2 {
        let out = dir.join(format!("page-{i}.html"));
        let r = viewer(&nbt, &out, &pack);
        assert_eq!(r.status.code(), Some(0), "{r:?}");
        pages.push(std::fs::read(&out).unwrap());
    }
    assert_eq!(pages[0], pages[1], "two runs differ");
    assert!(!pages[0].is_empty());
}

/// The pieces of the pinned library in the order the tool promises, and the
/// templates its tile sets claim.
///
/// A piece is a template standing on its own, or a tile set, which is one
/// piece over many templates and is shown through its manifest: a tile is
/// never on the page as if it were a prefab (`collect_pieces`). Which `.json`
/// is a document is the library's one rule; which templates a manifest claims
/// is read here off the document's own `structure_set.parts`. The order is
/// sorted by PATH, which is not the same as sorted by id
/// (`island-greenfield-bend.nbt` precedes `island-greenfield.nbt`, because
/// `-` sorts before `.`). The property under test is that the order is fixed
/// and derived from the input, not that it reads alphabetically.
fn library_pieces(src: &Path) -> (Vec<PathBuf>, BTreeSet<PathBuf>) {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(src)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "nbt"))
        .collect();
    paths.sort();
    let mut claimed: BTreeSet<PathBuf> = BTreeSet::new();
    let mut pieces: Vec<PathBuf> = Vec::new();
    for entry in std::fs::read_dir(src).unwrap() {
        let doc_path = entry.unwrap().path();
        if !delvec::compiler::registry::is_prefab_document(&doc_path) {
            continue;
        }
        let doc: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&doc_path).unwrap()).unwrap();
        if let Some(parts) = doc["structure_set"]["parts"].as_array() {
            for part in parts {
                claimed.insert(src.join(part["file"].as_str().expect("a part names its file")));
            }
            pieces.push(doc_path);
        }
    }
    pieces.extend(paths.iter().filter(|p| !claimed.contains(*p)).cloned());
    pieces.sort();
    (pieces, claimed)
}

/// The pinned library's directory, its pieces in order, and the tiles its
/// sets claim.
fn pinned_library() -> (PathBuf, Vec<PathBuf>, BTreeSet<PathBuf>) {
    let one = prefab("keep-gate-room.nbt");
    let src = one.parent().unwrap().to_path_buf();
    let (every_piece, claimed_all) = library_pieces(&src);
    (src, every_piece, claimed_all)
}

/// Whether `piece` is a tile set's document (a piece whose tiles it claims).
fn is_tile_set(piece: &Path) -> bool {
    piece.extension().is_some_and(|e| e == "json")
}

/// A directory of prefabs is one page, and the order cannot depend on how the
/// filesystem happened to hand them back. The pinned library is paged so that
/// each page is its own process with its own time (spec-0126 §4.3, §5): its
/// single templates in `of` parts, template `i` on part `i % of`, and each tile
/// set on a page of its own (a set's tiles are paged together or not at all,
/// and the largest set alone is most of the library's cost). The parts and the
/// sets together page every piece of the library, and each page holds its
/// pieces in the promised order and none of its tile sets' tiles as prefabs.
fn a_part_of_the_library_is_one_page_in_a_stable_order(part: usize, of: usize) {
    let (src, every_piece, claimed_all) = pinned_library();
    let pieces: Vec<PathBuf> = every_piece
        .iter()
        .filter(|p| !is_tile_set(p))
        .enumerate()
        .filter(|(i, _)| i % of == part)
        .map(|(_, p)| p.clone())
        .collect();
    assert!(
        pieces.len() > 1,
        "part {part} of {of} of the library holds one piece or none"
    );
    library_page_holds(
        &src,
        &every_piece,
        &claimed_all,
        &pieces,
        &format!("{part}-of-{of}"),
    );
}

/// The tile set `id` of the pinned library, paged alone.
fn a_tile_set_is_one_page(id: &str) {
    let (src, every_piece, claimed_all) = pinned_library();
    let pieces: Vec<PathBuf> = every_piece
        .iter()
        .filter(|p| is_tile_set(p) && p.file_stem().is_some_and(|s| s == id))
        .cloned()
        .collect();
    assert_eq!(pieces.len(), 1, "the library holds no tile set {id}");
    library_page_holds(
        &src,
        &every_piece,
        &claimed_all,
        &pieces,
        &format!("set-{id}"),
    );
}

/// `pieces` of the library at `src`, paged as one library, hold the promised
/// order and none of their sets' tiles as prefabs.
fn library_page_holds(
    src: &Path,
    every_piece: &[PathBuf],
    claimed_all: &BTreeSet<PathBuf>,
    pieces: &[PathBuf],
    tag: &str,
) {
    // This part's library: each piece with its own files — a template with
    // its document, a tile set's document with the templates it claims.
    let dir = tmp(&format!("library-{tag}"));
    let lib = dir.join("library");
    std::fs::create_dir_all(&lib).unwrap();
    let mut claimed: BTreeSet<PathBuf> = BTreeSet::new();
    let mut templates: Vec<PathBuf> = Vec::new();
    for piece in pieces {
        std::fs::copy(piece, lib.join(piece.file_name().unwrap())).unwrap();
        if piece.extension().is_some_and(|e| e == "nbt") {
            templates.push(piece.clone());
            let doc = piece.with_extension("json");
            if doc.is_file() {
                std::fs::copy(&doc, lib.join(doc.file_name().unwrap())).unwrap();
            }
        } else {
            let doc: serde_json::Value =
                serde_json::from_str(&std::fs::read_to_string(piece).unwrap()).unwrap();
            for part in doc["structure_set"]["parts"].as_array().unwrap() {
                let tile = src.join(part["file"].as_str().unwrap());
                assert!(
                    claimed_all.contains(&tile),
                    "{} is claimed by no set",
                    tile.display()
                );
                std::fs::copy(&tile, lib.join(tile.file_name().unwrap())).unwrap();
                templates.push(tile.clone());
                claimed.insert(tile);
            }
        }
    }
    let mut all: BTreeSet<String> = BTreeSet::new();
    for t in &templates {
        all.extend(blocks_in(t));
    }
    let pack = dir.join("pack");
    fake_pack(&pack, &all, &[]);
    let out = dir.join("library.html");

    let r = Command::new(BIN)
        .arg("viewer")
        .arg("--textures")
        .arg(&pack)
        .arg(&lib)
        .arg("-o")
        .arg(&out)
        .output()
        .unwrap();
    // A blockstate the pack does not resolve is `DW0790`, of the validity
    // kind (spec-0151 §7): the page is written and the run exits with the
    // fidelity status.
    assert_eq!(r.status.code(), Some(fidelity_status(&r)), "{r:?}");
    let html = std::fs::read_to_string(&out).unwrap();

    println!(
        "  library page {tag}: {} piece(s) of the library's {} from {} template(s), {} of them claimed by a tile set",
        pieces.len(),
        every_piece.len(),
        templates.len(),
        claimed.len()
    );
    for tile in &claimed {
        let id = tile.file_stem().unwrap().to_string_lossy().to_string();
        assert!(
            !html.contains(&format!("\"id\":\"{id}\"")),
            "{id} is a tile of a set and is on the page as a prefab"
        );
    }
    let mut last: Option<usize> = None;
    for p in pieces {
        let id = p.file_stem().unwrap().to_string_lossy().to_string();
        let needle = format!("\"id\":\"{id}\"");
        let at = html
            .find(&needle)
            .unwrap_or_else(|| panic!("{id} missing from the page"));
        if let Some(prev) = last {
            assert!(at > prev, "{id} out of order");
        }
        last = Some(at);
    }
}

#[test]
fn a_directory_of_prefabs_is_one_page_in_a_stable_order_part_1_of_3() {
    a_part_of_the_library_is_one_page_in_a_stable_order(0, 3);
}

#[test]
fn a_directory_of_prefabs_is_one_page_in_a_stable_order_part_2_of_3() {
    a_part_of_the_library_is_one_page_in_a_stable_order(1, 3);
}

#[test]
fn a_directory_of_prefabs_is_one_page_in_a_stable_order_part_3_of_3() {
    a_part_of_the_library_is_one_page_in_a_stable_order(2, 3);
}

#[test]
fn a_tile_set_is_one_page_doune_castle() {
    a_tile_set_is_one_page("doune-castle");
}

#[test]
fn a_tile_set_is_one_page_vesperhold() {
    a_tile_set_is_one_page("vesperhold");
}

/// Every tile set of the pinned library has its page test above, and the parts
/// and the sets together page every piece: the binding of the paged tests.
#[test]
fn every_piece_of_the_library_is_on_one_page_test() {
    let (_, every_piece, _) = pinned_library();
    let sets: Vec<String> = every_piece
        .iter()
        .filter(|p| is_tile_set(p))
        .map(|p| p.file_stem().unwrap().to_string_lossy().to_string())
        .collect();
    assert_eq!(
        sets,
        vec!["doune-castle".to_string(), "vesperhold".to_string()],
        "the library's tile sets and the sets paged above differ"
    );
    let singles = every_piece.iter().filter(|p| !is_tile_set(p)).count();
    assert!(
        singles >= 6,
        "three parts of two or more singles each: {singles}"
    );
    eprintln!(
        "library pages: {} piece(s), {singles} single template(s) on 3 parts and {} tile set(s) on a page each",
        every_piece.len(),
        sets.len()
    );
}

/// A gate report beside a piece (`<id>.report.json`, written by `grammar
/// expand` and `delvec detail`) is not prefab metadata, by the library's one
/// naming rule — so a directory holding one is a page, not a `DW0721` on a file
/// the compiler itself skips. Planted here rather than found in the pinned
/// library, so the property holds at every pin.
#[test]
fn a_gate_report_beside_a_piece_is_not_read_as_a_prefab() {
    let nbt = prefab("keep-gate-room.nbt");
    let dir = tmp("gate-report");
    let lib = dir.join("library");
    std::fs::create_dir_all(&lib).unwrap();
    std::fs::copy(&nbt, lib.join("keep-gate-room.nbt")).unwrap();
    std::fs::copy(nbt.with_extension("json"), lib.join("keep-gate-room.json")).unwrap();
    // A body no prefab document parses as: a report's own shape.
    std::fs::write(
        lib.join("keep-gate-room.report.json"),
        "{\"verdict\": \"pass\", \"anchors\": [[1, 2, 3]]}\n",
    )
    .unwrap();
    let pack = pack_for(&dir, &nbt, &[]);
    let out = dir.join("library.html");
    let r = Command::new(BIN)
        .arg("viewer")
        .arg("--textures")
        .arg(&pack)
        .arg(&lib)
        .arg("-o")
        .arg(&out)
        .output()
        .unwrap();
    assert_eq!(r.status.code(), Some(0), "{r:?}");
    let html = std::fs::read_to_string(&out).unwrap();
    assert!(
        html.contains("\"id\":\"keep-gate-room\""),
        "the piece is on the page"
    );
    assert!(
        !html.contains("keep-gate-room.report"),
        "the report is not on the page as a piece"
    );
}

/// A blockstate the pinned version does not have is a finding, reported with a
/// cell count — never a block silently drawn as if it were fine. This is the
/// general form of the `minecraft:chain` case.
#[test]
fn an_unresolvable_blockstate_is_dw0790_with_its_cell_count() {
    let nbt = prefab("keep-gate-room.nbt");
    let dir = tmp("unresolved");
    let pack = pack_for(&dir, &nbt, &["minecraft:glowstone"]);
    let out = dir.join("page.html");

    let r = viewer(&nbt, &out, &pack);
    // An unresolved block refuses (`DW0790`, validity), and the page is still
    // written: the reviewer sees the rest of the building.
    assert_eq!(r.status.code(), Some(4), "{r:?}");
    assert!(out.is_file(), "the page is written beside the refusal");
    let stderr = String::from_utf8_lossy(&r.stderr);
    assert!(stderr.contains("DW0790"), "expected DW0790: {stderr}");
    assert!(
        stderr.contains("minecraft:glowstone"),
        "the finding names the block: {stderr}"
    );
    assert!(
        stderr.contains("6 cell(s)"),
        "with its cell count: {stderr}"
    );
    // And the page itself carries it, so the owner sees it without a terminal.
    let html = std::fs::read_to_string(&out).unwrap();
    assert!(html.contains("minecraft:glowstone"));
}

/// A prefab **this test owns**, carrying one deliberately under-specified state:
/// three cells of `minecraft:iron_bars` with no connection property written.
///
/// It is built here rather than read out of the library, and that is the whole
/// point. The proof used to point at `keep-gate-room.nbt`, whose portcullis
/// omitted exactly these properties — so its positive case was somebody else's
/// defect, and the day the library was repaired the check went red with nothing
/// wrong. A gate whose fixture is a live bug expires the moment the bug is
/// fixed; this one cannot.
///
/// The bytes come through `delvec::schem::convert`, the same path an
/// imported `.schem` takes, which carries a palette through unchanged — writing
/// the connection properties here would destroy the fixture.
fn under_specified_prefab(dir: &Path) -> PathBuf {
    let schem = delvec::schem::fixtures::build_v2(
        [3, 1, 1],
        &["minecraft:stone", "minecraft:iron_bars"],
        &|x, _, _| usize::from(x == 1),
        &[],
    );
    let converted = delvec::schem::convert(&schem, "under-specified", 48)
        .expect("the hand-built schematic parses");
    let delvec::schem::ConvertOutput::Single(bytes) = converted.output else {
        panic!("a 3x1x1 fixture is under the tiling cap");
    };
    let path = dir.join("under-specified.nbt");
    std::fs::write(&path, bytes).unwrap();
    anchorless_sidecar(&path);
    path
}

/// The finding the whole rewrite exists for.
///
/// A palette entry that leaves properties unwritten is legal, and a running
/// server places the right block — but the shape then comes from the version's
/// default state rather than from the file, and the previous page drew a solid
/// cube where a wall post stands while reporting nothing at all. The page may
/// not report a clean resolution over such a palette.
#[test]
fn an_under_specified_state_is_dw0791_and_names_what_gets_filled_in() {
    let dir = tmp("underspecified");
    let nbt = under_specified_prefab(&dir);
    let pack = pack_for(&dir, &nbt, &[]);
    let out = dir.join("page.html");

    let r = viewer(&nbt, &out, &pack);
    assert_eq!(r.status.code(), Some(0), "{r:?}");
    let stderr = String::from_utf8_lossy(&r.stderr);
    assert!(stderr.contains("DW0791"), "expected DW0791: {stderr}");
    assert!(
        stderr.contains("minecraft:iron_bars"),
        "the finding names the block: {stderr}"
    );
    // The properties, and what the pinned version fills them with — a message
    // that only said "incomplete" would leave the author guessing.
    for probe in ["north", "north=false", "multipart"] {
        assert!(stderr.contains(probe), "missing {probe}: {stderr}");
    }
    // The summary line cannot read as clean while this is outstanding.
    let stdout = String::from_utf8_lossy(&r.stdout);
    assert!(
        stdout.contains("1 under-specified"),
        "the summary states it: {stdout}"
    );
    let html = std::fs::read_to_string(&out).unwrap();
    assert!(html.contains("under_specified"));
}

/// Binding counts, on the summary line and in the payload. A page that examined
/// nothing must not read like a page that examined everything and found nothing.
#[test]
fn the_run_states_what_each_check_examined() {
    let nbt = prefab("keep-gate-room.nbt");
    let dir = tmp("binding");
    let pack = pack_for(&dir, &nbt, &[]);
    let out = dir.join("page.html");
    let r = Command::new(BIN)
        .arg("--json")
        .arg("viewer")
        .arg("--textures")
        .arg(&pack)
        .arg(&nbt)
        .arg("-o")
        .arg(&out)
        .output()
        .unwrap();
    assert_eq!(r.status.code(), Some(0), "{r:?}");
    let summary: serde_json::Value =
        serde_json::from_str(String::from_utf8_lossy(&r.stdout).trim()).unwrap();
    assert_eq!(summary["states"], 5, "keep-gate-room has 5 blockstates");
    assert!(
        summary["textures"].as_u64().unwrap() >= 3,
        "the fake pack gives one texture per block: {summary}"
    );
    assert!(summary["anchors"].as_u64().unwrap() > 0);
    // The page states the same numbers where the reviewer reads them.
    let html = std::fs::read_to_string(&out).unwrap();
    assert!(html.contains("special_bound"));
}

/// A prefab whose document declares no anchors has none. It must still produce
/// a page — and say that the binding was zero rather than pass quietly.
#[test]
fn a_prefab_with_no_anchors_still_renders_and_reports_zero_binding() {
    let src = prefab("keep-alcove.nbt");
    let dir = tmp("no-anchors");
    // Copy the `.nbt` and give it a document that declares no anchors. Copying
    // it with NO document at all is a different fixture, and the test below
    // that shows a piece with no light measurement owns it.
    let bare = dir.join("bare.nbt");
    std::fs::copy(&src, &bare).unwrap();
    anchorless_sidecar(&bare);
    let pack = pack_for(&dir, &bare, &[]);
    let out = dir.join("page.html");

    let r = viewer(&bare, &out, &pack);
    assert_eq!(r.status.code(), Some(0), "{r:?}");
    let stderr = String::from_utf8_lossy(&r.stderr);
    assert!(
        stderr.contains("DW1184"),
        "a zero binding is a finding, not silence: {stderr}"
    );
    let html = std::fs::read_to_string(&out).unwrap();
    assert!(html.contains("\"anchors\":[]"), "empty anchor list");
}

#[test]
fn a_missing_prefab_is_dw0721_exit2() {
    let dir = tmp("missing");
    let pack = dir.join("pack");
    fake_pack(&pack, &BTreeSet::new(), &[]);
    let r = Command::new(BIN)
        .arg("viewer")
        .arg("--textures")
        .arg(&pack)
        .arg(dir.join("nope.nbt"))
        .arg("-o")
        .arg(dir.join("page.html"))
        .output()
        .unwrap();
    assert_eq!(r.status.code(), Some(2), "{r:?}");
    let stderr = String::from_utf8_lossy(&r.stderr);
    assert!(stderr.contains("DW0721"), "expected DW0721: {stderr}");
}

/// The page must stay far below the 16 MB Artifact ceiling on real geometry —
/// that is what the run-length packing buys, and a regression in it would show
/// up here long before a reviewer hit a page that would not load.
#[test]
fn a_real_prefab_page_is_small() {
    let nbt = prefab("island-mountain.nbt");
    let dir = tmp("size");
    let pack = pack_for(&dir, &nbt, &[]);
    let out = dir.join("page.html");
    let r = viewer(&nbt, &out, &pack);
    assert_eq!(r.status.code(), Some(0), "{r:?}");
    let bytes = std::fs::metadata(&out).unwrap().len();
    // 36x28x42 = 42,336 cells. A JSON cube per cell would be megabytes. The
    // vendored renderer is ~290 KB of the total on its own, so the ceiling here
    // is the geometry's, not the page's.
    assert!(
        bytes < 2_000_000,
        "island-mountain page is {bytes} bytes; the packing has regressed"
    );
}

/* ------------------------------------------------------------- tiled zones -- */

/// The cross-feature interaction neither branch could test on its own.
///
/// A zone past the 48-per-axis structure-template cap ships as several `.nbt`
/// files and one manifest. `piece` and `batch` each learned to reassemble it and
/// to refuse a lone tile; this page is the third door into the same defect and
/// the one nobody would point at deliberately — a directory walk over `*.nbt`
/// would put every tile on the page as if it were a prefab, and a review of a
/// building sliced at a packaging boundary passes and means nothing.
#[test]
fn a_tiled_zone_is_one_building_on_the_page() {
    use delvec::schem::convert::{self, DATA_VERSION};
    use delvec::schem::schematic::{BlockState, ParsedSchematic};
    use delvec::schem::split::{TilePart, TileSet};

    let dir = tmp("tiled");
    let zone = dir.join("zone");
    std::fs::create_dir_all(&zone).unwrap();

    let size = [6, 3, 60];
    let parts = vec![
        TilePart {
            file: "zone.x0y0z0.nbt".to_string(),
            id: "zone.x0y0z0".to_string(),
            grid_index: [0, 0, 0],
            offset: [0, 0, 0],
            size: [6, 3, 48],
        },
        TilePart {
            file: "zone.x0y0z1.nbt".to_string(),
            id: "zone.x0y0z1".to_string(),
            grid_index: [0, 0, 1],
            offset: [0, 0, 48],
            size: [6, 3, 12],
        },
    ];
    for part in &parts {
        let cells = (part.size[0] * part.size[1] * part.size[2]) as usize;
        let schem = ParsedSchematic {
            version: 3,
            source_data_version: Some(DATA_VERSION),
            size: part.size,
            offset: [0, 0, 0],
            palette: vec![BlockState {
                name: "minecraft:stone".to_string(),
                properties: std::collections::BTreeMap::new(),
            }],
            blocks: vec![0; cells],
            block_entities: Vec::new(),
        };
        let mut diagnostics = Vec::new();
        let nbt = convert::build_region(&schem, [0, 0, 0], part.size, &mut diagnostics);
        assert!(diagnostics.is_empty());
        std::fs::write(zone.join(&part.file), nbt).unwrap();
    }
    let set = TileSet {
        base: "zone".to_string(),
        size,
        part_max: 48,
        grid: [1, 1, 2],
        data_version: DATA_VERSION,
        generator: "crates/delvec/src/grammar".to_string(),
        parts,
    };
    std::fs::write(
        zone.join("zone.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "prefab_id": "prefab/zone",
            "structure_set": set,
            "anchors": {},
            "lighting": {
                "profile": "lit",
                "measured_min_light": 15,
                "measured": "",
                "method": "test fixture: declared, not probed",
            },
        }))
        .unwrap(),
    )
    .unwrap();

    let mut blocks = BTreeSet::new();
    blocks.insert("minecraft:stone".to_string());
    let pack = dir.join("pack");
    fake_pack(&pack, &blocks, &[]);

    // Pointed at the DIRECTORY, which is the door: the tiles are dropped in
    // favour of their manifest, and the page holds one building of the zone's
    // full size rather than two of the tiles'.
    let out = dir.join("zone.html");
    let r = Command::new(BIN)
        .arg("--json")
        .arg("viewer")
        .arg("--textures")
        .arg(&pack)
        .arg(&zone)
        .arg("-o")
        .arg(&out)
        .output()
        .unwrap();
    assert_eq!(r.status.code(), Some(0), "{r:?}");
    let summary: serde_json::Value =
        serde_json::from_str(String::from_utf8_lossy(&r.stdout).trim()).unwrap();
    assert_eq!(
        summary["prefabs"], 1,
        "the zone is ONE piece, not two tiles"
    );

    let html = std::fs::read_to_string(&out).unwrap();
    assert!(
        html.contains(r#""size":[6,3,60]"#),
        "the page holds the whole zone, not a tile"
    );
    assert!(html.contains(r#""tiles":2"#), "and says what it came from");
    assert!(
        !html.contains(r#""id":"zone.x0y0z0""#),
        "a tile must not appear as a prefab of its own"
    );
    // Every cell of the zone survives reassembly, cut plane included: 6*3*60.
    assert!(
        html.contains(r#""filled":1080"#),
        "the far tile's cells are on the page"
    );

    // And pointing at one tile by name is refused rather than rendered.
    let r = Command::new(BIN)
        .arg("viewer")
        .arg("--textures")
        .arg(&pack)
        .arg(zone.join("zone.x0y0z0.nbt"))
        .arg("-o")
        .arg(dir.join("fragment.html"))
        .output()
        .unwrap();
    assert_eq!(
        r.status.code(),
        Some(2),
        "a lone tile must be refused: {r:?}"
    );
    let stderr = String::from_utf8_lossy(&r.stderr);
    assert!(
        stderr.contains("zone.json"),
        "and named the manifest: {stderr}"
    );
}

/// The block-entity texture table is a second copy of a table that lives,
/// private, inside the renderer — and a wrong entry in it is invisible, because
/// a texture that does not exist and a texture nobody asked for look the same in
/// a finished picture. So the ids are resolved against the asset source at build
/// time, and what an absence MEANS is decided by the source rather than chosen:
/// a jar that declares itself to be the pinned game is complete by definition,
/// so a texture it does not have means this table and that version disagree.
///
/// Both verdicts, over the same prefab and the same missing texture.
#[test]
fn a_block_entity_texture_the_pinned_version_lacks_is_dw0792() {
    let nbt = prefab("hero-galleon-oak.nbt");
    let dir = tmp("special");
    let pack = pack_for(&dir, &nbt, &[]);

    // A resource pack is entitled to be partial: the same absence is an ordinary
    // unresolved-resource warning and the page is still written.
    let out = dir.join("pack.html");
    let r = viewer(&nbt, &out, &pack);
    assert_eq!(
        r.status.code(),
        Some(4),
        "a partial pack's unresolved state refuses, the page written: {r:?}"
    );
    assert!(out.is_file());
    let stderr = String::from_utf8_lossy(&r.stderr);
    assert!(stderr.contains("DW0790"), "expected DW0790: {stderr}");
    assert!(
        stderr.contains("entity/chest/normal"),
        "the finding names the texture: {stderr}"
    );
    assert!(out.exists());

    // The SAME directory, now declaring itself to be the pinned game. Nothing
    // else changes, and the verdict does.
    std::fs::write(
        pack.join("version.json"),
        br#"{"id":"1.21.11","name":"1.21.11"}"#,
    )
    .unwrap();
    let out = dir.join("jar.html");
    let r = viewer(&nbt, &out, &pack);
    assert_eq!(r.status.code(), Some(10), "{r:?}");
    let stderr = String::from_utf8_lossy(&r.stderr);
    assert!(stderr.contains("DW0792"), "expected DW0792: {stderr}");
    assert!(
        stderr.contains("entity/chest/normal"),
        "the refusal names the id: {stderr}"
    );
    assert!(
        !out.exists(),
        "no page is written from resources that disagree"
    );
}

/* ----------------------------------------------------------------- controls -- */

/// The mapping the emitted page actually ships, checked at the seam Rust owns.
///
/// What each key DOES is proved by `tests/controls.test.mjs`, which executes the
/// module; what this proves is that the module reaches the page at all, ahead of
/// the code that calls it, and that no second copy of the mapping came with it.
/// Both halves are needed: an arithmetic proof of a file the page never loads is
/// the unemitted kind of vacuous.
#[test]
fn the_page_carries_the_shared_control_table_and_only_that_one() {
    let nbt = prefab("keep-gate-room.nbt");
    let dir = tmp("controls");
    let pack = pack_for(&dir, &nbt, &[]);
    let out = dir.join("page.html");

    let r = viewer(&nbt, &out, &pack);
    assert_eq!(r.status.code(), Some(0), "{r:?}");
    let html = std::fs::read_to_string(&out).unwrap();

    let table = html
        .find("globalThis.DelveControls")
        .expect("control table absent");
    let user = html
        .find("C.walkStep(")
        .expect("page never calls the shared walk");
    assert!(
        table < user,
        "the page calls the control table before defining it"
    );

    // The physical keys, in the page, as codes — not as characters. `.key` is
    // what a Chinese IME rewrites to "Process", which is how a WASD matched on
    // characters goes dead for exactly this project's reader.
    for code in [
        "KeyW",
        "KeyA",
        "KeyS",
        "KeyD",
        "Space",
        "ShiftLeft",
        "ArrowLeft",
    ] {
        assert!(
            html.contains(code),
            "physical key {code} missing from the page"
        );
    }
    assert!(
        !html.contains("\"wasdc \".indexOf"),
        "the hand-rolled key string is back in the page"
    );
    // The reset that keeps an `[hidden]` overlay from swallowing every gesture.
    assert!(
        html.contains("[hidden] { display: none !important; }"),
        "the [hidden] reset is gone; an overlay would eat the reviewer's pointer"
    );
}

/// A gate nothing invokes is not a gate (CLAUDE.md). The viewer's browser-side
/// tests are JavaScript, so `cargo test` cannot reach them — which is exactly
/// the shape that lets a check rot into a line in a document. This binds them
/// to a job that already has to pass, and fails if an invocation is removed.
///
/// The set is ENUMERATED FROM THE DIRECTORY, never listed here. Naming them
/// would gate the ones whoever wrote this happened to know about, and the next
/// `.test.mjs` file would land ungated and green — the same defect one layer
/// out from the one this file's neighbours exist to catch.
#[test]
fn ci_runs_every_javascript_test_beside_this_one() {
    // The page's node tests live beside this file.
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests");
    let ci = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/ci.yml");
    let Ok(text) = std::fs::read_to_string(&ci) else {
        panic!("cannot read {}", ci.display());
    };

    let mut found: Vec<String> = std::fs::read_dir(&here)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", here.display()))
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".test.mjs"))
        .collect();
    found.sort();

    assert!(
        !found.is_empty(),
        "no .test.mjs beside {} — the viewer's browser-side coverage has vanished",
        here.display()
    );
    for name in &found {
        let invocation = format!("node --test crates/delvec/tests/{name}");
        assert!(
            text.contains(&invocation),
            "ci.yml does not run {name}: expected a step invoking `{invocation}`"
        );
    }
    // Binding count, computed from the objects rather than written down.
    eprintln!(
        "bound {} javascript test file(s): {}",
        found.len(),
        found.join(", ")
    );
}

// ---------------------------------------------------------------------------
// `DW0895` — what is said about a piece before anybody looks at it
// ---------------------------------------------------------------------------

/// **A piece is drawn whatever its document says about light.** Light is
/// checked on the whole world and on each region, never on a prefab, so no arm
/// that shows a piece asks for a light measurement: a document declaring
/// `"profile": "unmeasured"`, a measured `dark` one and no document at all are
/// each drawn, exit 0, and no light line is printed.
#[test]
fn a_piece_is_shown_whatever_its_document_says_about_light() {
    let src = prefab("keep-alcove.nbt");
    let dir = tmp("no-light-gate");
    let pack = pack_for(&dir, &src, &[]);

    let declared = dir.join("declared.nbt");
    std::fs::copy(&src, &declared).unwrap();
    std::fs::write(
        declared.with_extension("json"),
        r#"{ "prefab_id": "prefab/declared", "anchors": {}, "lighting": { "profile": "unmeasured" } }"#,
    )
    .unwrap();

    let dark = dir.join("crypt.nbt");
    std::fs::copy(&src, &dark).unwrap();
    std::fs::write(
        dark.with_extension("json"),
        r#"{ "prefab_id": "prefab/crypt", "anchors": {},
             "lighting": { "profile": "dark", "measured_min_light": 0, "measured": "",
                           "method": "test fixture: declared, not probed" } }"#,
    )
    .unwrap();

    let undocumented = dir.join("undocumented.nbt");
    std::fs::copy(&src, &undocumented).unwrap();

    for nbt in [&declared, &dark, &undocumented] {
        let out = dir.join("page.html");
        let _ = std::fs::remove_file(&out);
        let r = viewer(nbt, &out, &pack);
        let stderr = String::from_utf8_lossy(&r.stderr);
        assert_eq!(r.status.code(), Some(0), "{}: {stderr}", nbt.display());
        assert!(out.exists(), "{}: the page is written", nbt.display());
        assert!(!stderr.contains("light measurement"), "{stderr}");
    }
}

/// The enclosure binding is stated on every run, a clean one included: a gate
/// whose binding is not written down cannot be told from one that matched
/// nothing.
#[test]
fn the_showing_gate_states_its_binding() {
    let nbt = prefab("keep-gate-room.nbt");
    let dir = tmp("showing-binding");
    let pack = pack_for(&dir, &nbt, &[]);
    let out = dir.join("page.html");
    let r = viewer(&nbt, &out, &pack);
    let stderr = String::from_utf8_lossy(&r.stderr);
    assert_eq!(r.status.code(), Some(0), "{stderr}");
    for probe in [
        "enclosure: `keep-gate-room`",
        "standable cell(s) reachable on foot from",
        "refused step(s) at the edge of the walk",
        "one course of headroom short",
    ] {
        assert!(stderr.contains(probe), "{probe} missing from: {stderr}");
    }
}

/// **A point of view pressed against a wall is said, and the room beside it is
/// offered** (`DW0893`, `compiler::view::sight`).
///
/// One real piece, one anchor, two facings and nothing else moved: facing the
/// piece's open side the keeper's point of view is not blind; turned to face the
/// side wall two and a half blocks off, it is — a report, exit 0 — and the page
/// carries the room camera for the same anchor either way.
#[test]
fn a_blind_point_of_view_is_reported_and_the_page_offers_the_room() {
    let src = prefab("keep-gate-room.nbt");
    let dir = tmp("blind-pov");
    let pack = pack_for(&dir, &src, &[]);
    let doc: serde_json::Value =
        serde_json::from_slice(&std::fs::read(src.with_extension("json")).unwrap()).unwrap();
    assert_eq!(
        doc["anchors"]["anchor/keeper-stand"]["facing"], "north",
        "the fixture this test perturbs moved"
    );
    for (facing, blind) in [("north", false), ("west", true)] {
        let nbt = dir.join(format!("keeper-{facing}.nbt"));
        std::fs::copy(&src, &nbt).unwrap();
        let mut d = doc.clone();
        d["anchors"]["anchor/keeper-stand"]["facing"] = serde_json::json!(facing);
        std::fs::write(
            nbt.with_extension("json"),
            serde_json::to_vec_pretty(&d).unwrap(),
        )
        .unwrap();
        let out = dir.join(format!("page-{facing}.html"));
        let r = viewer(&nbt, &out, &pack);
        let stderr = String::from_utf8_lossy(&r.stderr);
        assert_eq!(
            r.status.code(),
            Some(0),
            "a report, never a refusal: {stderr}"
        );
        assert_eq!(
            stderr.contains("DW0893"),
            blind,
            "facing {facing}: {stderr}"
        );
        let line = format!(
            "sight: `keeper-{facing}` — 1 of 2 anchor(s) declare a position and a horizontal \
             facing; blind (more than half the frame a surface within 4.5 blocks): {} of 1 \
             point-of-view frame(s)",
            u8::from(blind)
        );
        assert!(stderr.contains(&line), "facing {facing}: {stderr}");
        let html = std::fs::read_to_string(&out).unwrap();
        assert_eq!(html.contains("\"blind\":true"), blind, "facing {facing}");
        assert!(
            html.contains("\"room\":{\"eye\":"),
            "facing {facing}: no room camera"
        );
    }
}

/// **The GPU arms survey the piece before they look for a renderer.**
///
/// `delvec render piece` and `delvec render batch` resolve textures and
/// initialise a GPU before they draw; what is said about the piece is said
/// first, so on a machine with no client jar the enclosure line is still
/// printed, and a piece with no light measurement is not refused — the arms
/// exit 5 on the missing textures and nothing earlier.
///
/// Asserted by pointing both arms at a deliberately absent texture path. No GPU
/// and no client jar are needed to run this.
#[test]
fn the_render_arms_survey_a_piece_before_they_resolve_textures() {
    let src = prefab("keep-alcove.nbt");
    let dir = tmp("render-order");
    let nbt = dir.join("unmeasured.nbt");
    std::fs::copy(&src, &nbt).unwrap();
    // A whole document, because `batch` walks every `.json` in the directory to
    // find the tile-set manifests: one with neither `structure` nor
    // `structure_set` is refused as unreadable metadata.
    let size = delvec::compiler::view::nbt::parse_structure(&nbt)
        .expect("the fixture parses")
        .size;
    std::fs::write(
        nbt.with_extension("json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "prefab_id": "prefab/unmeasured",
            "anchors": {},
            "structure": {
                "file": "unmeasured.nbt",
                "id": "unmeasured",
                "size": size,
                "data_version": 4671,
            },
            "lighting": { "profile": "unmeasured" },
        }))
        .unwrap(),
    )
    .unwrap();
    let absent = dir.join("no-such-client-jar");

    for args in [
        vec!["piece", nbt.to_str().unwrap()],
        vec!["batch", dir.to_str().unwrap()],
    ] {
        let arm = args[0].to_string();
        // **Every fallback closed, or this test only discriminates on a machine
        // with no client jar.** `resolve_textures` tries `--textures`, then
        // `$DELVEWRIGHT_CLIENT_JAR`, then Init I5's `$HOME/.delvewright/client/` jar
        // — so on a developer's own machine it succeeds whatever `--textures`
        // says, the run reaches the gate either way, and the assertion below
        // passes for both orderings. Measured: with the gate deliberately moved
        // behind `resolve_textures`, this test stayed green here and would have
        // reddened only in CI. Pointing all three at the same absent path makes
        // the ordering the only thing that decides the exit code, on every
        // machine.
        let r = Command::new(BIN)
            .arg("render")
            .arg("--textures")
            .arg(&absent)
            .args(&args)
            .arg("-o")
            .arg(dir.join("shots"))
            .env("DELVEWRIGHT_CLIENT_JAR", &absent)
            .env("HOME", &dir)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&r.stderr);
        assert_eq!(
            r.status.code(),
            Some(5),
            "`render {arm}` reaches the missing textures (exit 5): {stderr}"
        );
        assert!(stderr.contains("DW0723"), "`render {arm}`: {stderr}");
        assert!(
            stderr.contains("enclosure: `unmeasured`"),
            "`render {arm}` surveyed the piece before looking for a renderer: {stderr}"
        );
        let survey = stderr.find("enclosure: `unmeasured`").unwrap();
        let textures = stderr.find("DW0723").unwrap();
        assert!(
            survey < textures,
            "`render {arm}`: the survey is said before the renderer is looked for: {stderr}"
        );
    }
}

/// `palette -o` creates the output's parent directory, as `grammar expand` and
/// `render` do for theirs.
#[test]
fn palette_creates_the_parent_of_its_output() {
    let nbt = prefab("keep-gate-room.nbt");
    let dir = tmp("palette-parent");
    let pack = pack_for(&dir, &nbt, &[]);
    let out = dir.join("not").join("yet").join("palette.json");
    let r = Command::new(BIN)
        .arg("palette")
        .arg("--textures")
        .arg(&pack)
        .arg(&nbt)
        .arg("-o")
        .arg(&out)
        .output()
        .unwrap();
    assert_eq!(r.status.code(), Some(0), "{r:?}");
    assert!(out.is_file(), "palette wrote nothing at {}", out.display());
}

/// The status a viewer run exits with: the fidelity status when it reported
/// an unresolved blockstate (`DW0790`, of the validity kind), 0 otherwise.
fn fidelity_status(r: &std::process::Output) -> i32 {
    if String::from_utf8_lossy(&r.stderr).contains("DW0790") {
        4
    } else {
        0
    }
}
