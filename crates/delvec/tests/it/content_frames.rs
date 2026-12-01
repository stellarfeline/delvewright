//! spec-0148 §5.2, §5.3, round 8 — **declared frames**: a box the author
//! declares for one function, inside which a write of blocks the engine
//! cannot read exactly is admitted and every proof assumes the worst.
//!
//! * a computed `setblock` is `DW1149` with no frame; with one it builds, its
//!   row says bounded and unproven, and the frame's box is held loaded;
//! * a forced leg through a frame is refused, naming the frame;
//! * a shut way whose cells lie in a frame is refused by the shut model;
//! * a frame that lays a lever beside a reader is `DW1047`;
//! * `DW1172`'s three arms, `DW1173` and the `DW1148` arm, each raised at its
//!   pointer and silent on the repaired document.
//!
//! Every campaign is `hello-world`: the keeper's room (spawn `[5,65,2]`, the
//! keeper at `[5,65,4]`), one doorway (`anchor/door`, gate region
//! `[4,65,6]..[5,67,6]`), and the exit beyond it at `[5,65,8]`.

use crate::common;
use crate::content_space::{message, parse_hw, prefabs_with, quests_doc, try_build, verdict};

use std::collections::BTreeMap;

use delvec::compiler::authored::content;
use delvec::compiler::registry::PrefabRegistry;

/// The function every case runs, and its file.
const F: &str = "content/function/f.mcfunction";

/// A computed line: a block laid at the feet of every member, wherever they
/// stand.
const COMPUTED: &str = "execute as @a at @s run setblock ~ ~3 ~ minecraft:glass\n";

/// `obj/talk` opens the door and runs `f`.
const TALK: &str =
    r#"{ "type": "open-gate", "anchor": "anchor/door" }, { "type": "run", "function": "f" }"#;

/// The function `f`, holding `body`, as build inputs.
fn f_inputs(body: &str) -> BTreeMap<String, Vec<u8>> {
    BTreeMap::from([(F.to_string(), body.as_bytes().to_vec())])
}

/// The `frames` key, one frame of `f` over a region centred on `anchor`.
fn frame(anchor: &str, extent: [u32; 3], lays: &str) -> String {
    format!(
        r#",
    "frames": [ {{ "function": "f",
        "within": [ {{ "region": {{ "anchor": "{anchor}", "extent": [{}, {}, {}] }} }} ]{lays} }} ]"#,
        extent[0], extent[1], extent[2]
    )
}

/// The codes `content::check` raises over `body` in campaign `c`.
fn content_codes(c: &delvewright_dsl::Campaign, body: &str) -> Vec<String> {
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    content::check(c, &prefabs, &content::from_inputs(&f_inputs(body)))
        .0
        .into_iter()
        .map(|d| d.code.to_string())
        .collect()
}

/// **A computed write is refused with no frame and bounded in one**
/// (acceptance 8): the same line is `DW1149` at validate with no frame, and
/// with a frame over a box of the room it validates, builds, and its row of
/// `validation/world-writes.json` says bounded in the frame and unproven; the
/// frame's row names its box and its blocks; the binding line counts it; and
/// the frame's columns join the span `setup` holds loaded.
#[test]
fn a_computed_write_is_refused_unframed_and_bounded_in_a_frame() {
    let dir = prefabs_with("frames-bounded", &[("anchor/shelf", [1, 4, 1])]);
    let unframed = parse_hw(&quests_doc(TALK, "anchor/exit", ""));
    assert_eq!(content_codes(&unframed, COMPUTED), ["DW1149"]);
    let framed = parse_hw(&quests_doc(
        TALK,
        "anchor/exit",
        &frame("anchor/shelf", [1, 0, 1], ""),
    ));
    assert!(content_codes(&framed, COMPUTED).is_empty());
    let out = try_build(&framed, &dir, &f_inputs(COMPUTED)).expect("a framed write builds");
    // The coverage of what ships lists the bounded line with its frame.
    let signal: serde_json::Value = serde_json::from_slice(&out["validation/signal.json"]).unwrap();
    let bounded = &signal["emitted"]["bounded"];
    assert_eq!(bounded.as_array().map(Vec::len), Some(1), "{signal:#}");
    assert_eq!(bounded[0]["file"], F);
    assert!(
        bounded[0]["frame"]
            .as_str()
            .unwrap_or("")
            .contains("`frames[0]`"),
        "{bounded:#}"
    );
    let ledger: serde_json::Value =
        serde_json::from_slice(&out["validation/world-writes.json"]).unwrap();
    let line = ledger["line"].as_str().unwrap();
    eprintln!("{line}");
    assert!(
        line.contains("1 bounded (0 uncertain, 1 in 1 declared frame(s), all unproven)"),
        "{line}"
    );
    assert_eq!(ledger["bounded"]["in_frames"], 1);
    assert_eq!(ledger["bounded"]["frames"], 1);
    let row = &ledger["rows"][0];
    assert_eq!(row["standing"], "bounded", "{row}");
    assert_eq!(row["target"], "computed", "{row}");
    assert_eq!(row["reason"], "in the frame `frames[0]`, unproven", "{row}");
    let fr = &ledger["frames"][0];
    assert_eq!(fr["standing"], "unproven", "{fr}");
    assert_eq!(fr["blocks"], serde_json::json!(["minecraft:glass"]), "{fr}");
    assert_eq!(
        fr["boxes"],
        serde_json::json!([[[0, 68, 0], [2, 68, 2]]]),
        "{fr}"
    );
    assert_eq!(fr["lines"], serde_json::json!([1]), "{fr}");
    assert_eq!(fr["sha256"].as_str().unwrap().len(), 64);
    let setup: String = out
        .iter()
        .filter(|(p, _)| p.ends_with("/function/setup.mcfunction"))
        .map(|(_, b)| String::from_utf8_lossy(b).into_owned())
        .collect();
    assert!(setup.contains("forceload add 0 0 2 2"), "{setup}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// **A forced leg through a frame is refused, naming the frame** (§5.3,
/// acceptance 8): a frame across the corridor between the door and the exit
/// takes the way: to a walk every cell of it is impassable and no floor, so
/// the leg to the exit is `DW0311`, and the message names the frame, its
/// function and its line. The same frame over a box off the way builds.
#[test]
fn a_forced_leg_through_a_frame_is_refused_naming_the_frame() {
    let dir = prefabs_with(
        "frames-leg",
        &[("anchor/past", [4, 2, 7]), ("anchor/shelf", [1, 4, 1])],
    );
    let across = parse_hw(&quests_doc(
        TALK,
        "anchor/exit",
        &frame("anchor/past", [6, 2, 0], ""),
    ));
    let (code, msg) = message(try_build(&across, &dir, &f_inputs(COMPUTED)));
    eprintln!("{code}: {msg}");
    assert_eq!(code, "DW0311", "{msg}");
    assert!(
        msg.contains("the frame declared for `content/function/f.mcfunction` (`frames[0]`)")
            && msg.contains("line(s) 1")
            && msg.contains("A frame is never a way"),
        "{msg}"
    );
    let off = parse_hw(&quests_doc(
        TALK,
        "anchor/exit",
        &frame("anchor/shelf", [1, 0, 1], ""),
    ));
    assert_eq!(verdict(&try_build(&off, &dir, &f_inputs(COMPUTED))), "ok");
    let _ = std::fs::remove_dir_all(&dir);
}

/// **A shut way whose cells lie in a frame is refused by the shut model**
/// (§5.3, acceptance 8): the doorway is shut until the keeper's talk opens it,
/// and the story keeps everything beyond it on this side; a frame over the
/// doorway may clear its bars at any time, so the gate keeps nothing shut and
/// the build is `DW1011`, naming the gate and the frame. The same frame off
/// the doorway builds.
#[test]
fn a_shut_way_in_a_frame_is_refused_by_the_shut_model() {
    let dir = prefabs_with(
        "frames-shut",
        &[
            ("anchor/near", [5, 1, 3]),
            ("anchor/doorway", [4, 2, 6]),
            ("anchor/shelf", [1, 4, 1]),
        ],
    );
    let over = parse_hw(&quests_doc(
        TALK,
        "anchor/near",
        &frame("anchor/doorway", [1, 1, 0], ""),
    ));
    let (code, msg) = message(try_build(&over, &dir, &f_inputs(COMPUTED)));
    eprintln!("{code}: {msg}");
    assert_eq!(code, "DW1011", "{msg}");
    assert!(
        msg.contains("may be opened by a write inside a frame")
            && msg.contains("`frames[0]`")
            && msg.contains("anchor/door"),
        "{msg}"
    );
    let off = parse_hw(&quests_doc(
        TALK,
        "anchor/near",
        &frame("anchor/shelf", [1, 0, 1], ""),
    ));
    assert_eq!(verdict(&try_build(&off, &dir, &f_inputs(COMPUTED))), "ok");
    let _ = std::fs::remove_dir_all(&dir);
}

/// **A frame that lays a lever beside a reader is `DW1047`** (§5.3,
/// acceptance 8): a read line lays a redstone lamp at the keeper's talk, and
/// the frame of the function's computed lever stands beside it; every block a
/// frame lays may stand in every cell of it, so the lever is in the lamp's
/// reach. The same frame three cells off builds.
#[test]
fn a_frame_that_lays_a_lever_beside_a_reader_is_dw1047() {
    let dir = prefabs_with(
        "frames-signal",
        &[
            ("anchor/lamp", [1, 4, 1]),
            ("anchor/beside", [2, 4, 1]),
            ("anchor/apart", [1, 4, 5]),
        ],
    );
    let body = "setblock {{pos:anchor/lamp}} minecraft:redstone_lamp\n\
                execute as @a at @s run setblock ~ ~3 ~ minecraft:lever[face=floor]\n";
    let beside = parse_hw(&quests_doc(
        TALK,
        "anchor/exit",
        &frame("anchor/beside", [0, 0, 0], ""),
    ));
    let (code, msg) = message(try_build(&beside, &dir, &f_inputs(body)));
    eprintln!("{code}: {msg}");
    assert_eq!(code, "DW1047", "{msg}");
    assert!(msg.contains("frames[0]"), "{msg}");
    let apart = parse_hw(&quests_doc(
        TALK,
        "anchor/exit",
        &frame("anchor/apart", [0, 0, 0], ""),
    ));
    assert_eq!(verdict(&try_build(&apart, &dir, &f_inputs(body))), "ok");
    let _ = std::fs::remove_dir_all(&dir);
}

/// **A macro block needs `lays`** (§5.2): a framed line whose block a macro
/// argument decides is `DW1149` while the frame names no block, and builds
/// once it does; the frame's row lists every block `lays` names.
#[test]
fn a_macro_block_in_a_frame_needs_lays() {
    let dir = prefabs_with("frames-lays", &[("anchor/shelf", [1, 4, 1])]);
    let prefabs = PrefabRegistry::load_dir(&dir).unwrap();
    let content_codes = |c: &delvewright_dsl::Campaign, body: &str| -> Vec<String> {
        content::check(c, &prefabs, &content::from_inputs(&f_inputs(body)))
            .0
            .into_iter()
            .map(|d| d.code.to_string())
            .collect()
    };
    let body = "$setblock {{pos:anchor/shelf}} $(block)\n";
    let bare = parse_hw(&quests_doc(
        TALK,
        "anchor/exit",
        &frame("anchor/shelf", [0, 0, 0], ""),
    ));
    assert_eq!(content_codes(&bare, body), ["DW1149"]);
    let laid = parse_hw(&quests_doc(
        TALK,
        "anchor/exit",
        &frame(
            "anchor/shelf",
            [0, 0, 0],
            r#", "lays": ["minecraft:glass", "minecraft:white_wool"]"#,
        ),
    ));
    assert!(content_codes(&laid, body).is_empty());
    let out = try_build(&laid, &dir, &f_inputs(body)).expect("builds");
    let ledger: serde_json::Value =
        serde_json::from_slice(&out["validation/world-writes.json"]).unwrap();
    assert_eq!(
        ledger["frames"][0]["blocks"],
        serde_json::json!(["minecraft:glass", "minecraft:white_wool"]),
        "{ledger:#}"
    );
    assert_eq!(ledger["rows"][0]["target"], "named");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Every diagnostic `code` the DSL's validation raises over `c`, with its
/// pointer.
fn dsl_codes(c: &delvewright_dsl::Campaign, code: &str) -> Vec<String> {
    use delvec::compiler::registry::{FullEntityRegistry, FullItemRegistry};
    let items = FullItemRegistry::v1_21_11();
    let entities = FullEntityRegistry::v1_21_11();
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    delvewright_dsl::validate_campaign_with(c, &items, &prefabs, &entities)
        .into_iter()
        .filter(|d| d.code == code)
        .map(|d| d.path)
        .collect()
}

/// **`DW1172`'s three arms** (§5.2, acceptance 8): a second frame for one
/// function, an empty `within`, a `lays` entry that is no block — each at its
/// pointer, and silent on the repaired document.
#[test]
fn a_frame_declared_wrongly_is_dw1172_at_its_pointer() {
    let one = r#"{ "function": "f", "within": [ { "place": "area/keep" } ] }"#;
    let doc = |frames: &str| {
        parse_hw(&quests_doc(
            TALK,
            "anchor/exit",
            &format!(r#", "frames": [ {frames} ]"#),
        ))
    };
    assert!(
        dsl_codes(&doc(one), "DW1172").is_empty(),
        "the repaired frame"
    );
    assert_eq!(
        dsl_codes(&doc(&format!("{one}, {one}")), "DW1172"),
        ["/content/frames/1/function"]
    );
    assert_eq!(
        dsl_codes(&doc(r#"{ "function": "f", "within": [] }"#), "DW1172"),
        ["/content/frames/0/within"]
    );
    assert_eq!(
        dsl_codes(
            &doc(
                r#"{ "function": "f", "within": [ { "place": "area/keep" } ], "lays": ["minecraft:glass", "minecraft:no_such_block"] }"#
            ),
            "DW1172"
        ),
        ["/content/frames/0/lays/1"]
    );
}

/// **`DW1173` and the `DW1148` arm** (§5.2, acceptance 8): a frame on a
/// function whose every write is read covers nothing, and a frame on a
/// function the campaign does not ship names nothing; each is raised at the
/// frame's `function`, and silent once the function holds a computed line.
#[test]
fn a_frame_that_covers_nothing_is_dw1173_and_one_of_no_function_dw1148() {
    let c = parse_hw(&quests_doc(
        TALK,
        "anchor/exit",
        r#", "frames": [ { "function": "f", "within": [ { "place": "area/keep" } ] } ]"#,
    ));
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let at = |body: &str| -> Vec<(String, String)> {
        content::check(&c, &prefabs, &content::from_inputs(&f_inputs(body)))
            .0
            .into_iter()
            .map(|d| (d.code.to_string(), d.path))
            .collect()
    };
    assert_eq!(
        at("setblock {{pos:anchor/exit}} minecraft:stone\n"),
        [(
            "DW1173".to_string(),
            "/content/frames/0/function".to_string()
        )]
    );
    assert!(at(COMPUTED).is_empty(), "the repaired function");
    let none = content::check(
        &c,
        &prefabs,
        &content::from_inputs(&BTreeMap::from([(
            "content/function/g.mcfunction".to_string(),
            COMPUTED.as_bytes().to_vec(),
        )])),
    )
    .0;
    let codes: Vec<(String, String)> = none
        .into_iter()
        .map(|d| (d.code.to_string(), d.path))
        .collect();
    assert!(
        codes.contains(&(
            "DW1148".to_string(),
            "/content/frames/0/function".to_string()
        )),
        "{codes:?}"
    );
}

/// The `lethal-volume` fixture — one volume `lethal/the-burn` of one cell at
/// `anchor/exit`, here dealt by the content — with `f` run at its quest's
/// completion, holding `body` after the line that hurts in the volume, and
/// a frame of `f` over a region of `extent` around `anchor/exit` where one
/// is given.
fn burn(
    body: &str,
    extent: Option<[u32; 3]>,
) -> (delvewright_dsl::Campaign, BTreeMap<String, Vec<u8>>) {
    let dir = common::compiler_fixtures_dir().join("lethal-volume");
    let loaded = delvec::compiler::load::load_campaign_dir(&dir).unwrap();
    let mut c = delvewright_dsl::parse_campaign(&loaded.raw).expect("fixture parses");
    c.quests.content.lethal_volumes[0].dealt_by = delvewright_dsl::DealtBy::Content;
    c.quests.content.quests[0]
        .on_complete
        .push(serde_json::from_value(serde_json::json!({"type": "run", "function": "f"})).unwrap());
    if let Some(e) = extent {
        c.quests.content.frames.push(
            serde_json::from_value(serde_json::json!({
                "function": "f",
                "within": [ { "region": { "anchor": "anchor/exit", "extent": e } } ]
            }))
            .unwrap(),
        );
    }
    let mut inputs = loaded.inputs;
    inputs.insert(
        F.to_string(),
        format!(
            "execute as {{{{caught:lethal/the-burn}}}} run damage @s 4 minecraft:on_fire\n{body}"
        )
        .into_bytes(),
    );
    (c, inputs)
}

/// **A body made at a computed place is bounded by its function's frame**
/// (§5.2, the frame extended to the facts that have a place): a `summon` at
/// a place computed when the line runs is `DW1149` for a pig and `DW1174`
/// for an arrow with no frame; inside a frame both validate and the build
/// ships, the pig among the free bodies from every cell of the frame; and an
/// arrow whose frame reaches outside the one volume the content deals is
/// `DW1174` at the build.
#[test]
fn a_body_made_at_a_computed_place_is_bounded_by_its_frame() {
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    let codes = |c: &delvewright_dsl::Campaign, i: &BTreeMap<String, Vec<u8>>| -> Vec<String> {
        content::check(c, &prefabs, &content::from_inputs(i))
            .0
            .into_iter()
            .filter(|d| d.path.starts_with(F))
            .map(|d| format!("{} {}", d.path, d.code))
            .collect()
    };
    let pig = "execute as @a at @s run summon minecraft:pig ~ ~ ~\n";
    let arrow = "execute as @a at @s run summon minecraft:arrow ~ ~ ~\n";
    let (c, i) = burn(&format!("{pig}{arrow}"), None);
    assert_eq!(
        codes(&c, &i),
        [format!("{F}:2 DW1149"), format!("{F}:3 DW1174")]
    );
    let (c, i) = burn(&format!("{pig}{arrow}"), Some([0, 0, 0]));
    assert!(codes(&c, &i).is_empty(), "{:?}", codes(&c, &i));
    let out = try_build(&c, &common::prefabs_dir(), &i).expect("a framed body builds");
    let ledger: serde_json::Value =
        serde_json::from_slice(&out["validation/world-writes.json"]).unwrap();
    eprintln!("{}", ledger["line"].as_str().unwrap());
    let (c, i) = burn(arrow, Some([1, 0, 1]));
    let (code, msg) = message(try_build(&c, &common::prefabs_dir(), &i));
    eprintln!("{code}: {msg}");
    assert_eq!(code, "DW1174", "{msg}");
    assert!(
        msg.contains("no one volume the content deals holds the whole frame"),
        "{msg}"
    );
}

/// **A frame over a block the engine keeps is `DW1150`** (spec-0148 §5.3,
/// the Performable arm): the doorway is a timed gate, whose block the engine
/// sets and the story's proofs read as it left it; a frame over it may take
/// that block away, and is refused naming the frame and the cell. The same
/// frame on the shelf builds past it.
#[test]
fn a_frame_over_a_block_the_engine_keeps_is_dw1150() {
    let dir = prefabs_with(
        "frames-kept",
        &[("anchor/doorway", [4, 2, 6]), ("anchor/shelf", [1, 4, 1])],
    );
    let timed = r#",
    "timed_gates": [ { "id": "timed-gate/inner-door", "gate": "anchor/door",
                       "open_ticks": 60, "closed_ticks": 40 } ]"#;
    let run = r#"{ "type": "run", "function": "f" }"#;
    let over = parse_hw(&quests_doc(
        run,
        "anchor/exit",
        &format!("{timed}{}", frame("anchor/doorway", [1, 1, 0], "")),
    ));
    let (code, msg) = message(try_build(&over, &dir, &f_inputs(COMPUTED)));
    assert_eq!(code, "DW1150", "{msg}");
    assert!(
        msg.contains("`frames[0]`") && msg.contains("timed gate `timed-gate/inner-door`"),
        "{msg}"
    );
    let off = parse_hw(&quests_doc(
        run,
        "anchor/exit",
        &format!("{timed}{}", frame("anchor/shelf", [1, 0, 1], "")),
    ));
    assert_ne!(
        verdict(&try_build(&off, &dir, &f_inputs(COMPUTED))),
        "DW1150"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// **`DW1176` binds a computed box of known size** (spec-0148 §4.1): a
/// framed `fill` whose corners are offsets from where the line runs writes
/// a box the build can count; past one command's reach it is refused, naming
/// the count; cut to the reach it builds past it.
#[test]
fn a_computed_fill_too_large_for_one_command_is_dw1176() {
    let dir = prefabs_with("frames-large", &[("anchor/shelf", [1, 4, 1])]);
    let c = parse_hw(&quests_doc(
        TALK,
        "anchor/exit",
        &frame("anchor/shelf", [1, 0, 1], ""),
    ));
    // 41 × 21 × 41 = 35,301 cells.
    let big = "execute as @a at @s run fill ~ ~ ~ ~40 ~20 ~40 minecraft:air\n";
    let (code, msg) = message(try_build(&c, &dir, &f_inputs(big)));
    assert_eq!(code, "DW1176", "{msg}");
    assert!(msg.contains("35301") && msg.contains("32768"), "{msg}");
    let fits = "execute as @a at @s run fill ~ ~ ~ ~40 ~18 ~40 minecraft:air\n";
    assert_ne!(verdict(&try_build(&c, &dir, &f_inputs(fits))), "DW1176");
    let _ = std::fs::remove_dir_all(&dir);
}
