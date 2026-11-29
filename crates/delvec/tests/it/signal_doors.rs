//! **One implementation, every door** (spec-0146 acceptance criterion 6): a
//! piece holding a lever beside a door is refused with `DW1047` by every
//! command that writes or admits a prefab's `.nbt` (`signal::DOORS`), each
//! writing no `.nbt`; the same piece with the lever moved passes each, each
//! printing its binding. `detail`'s door, and the build of a world that seats
//! the piece, are in `detail_verb.rs`, beside the fixture they need.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use delvec::admit::fixtures;
use delvec::admit::structure::{PaletteEntry, Structure};

const LEVER: &[(&str, &str)] = &[("face", "floor"), ("facing", "north"), ("powered", "false")];
const DOOR_LOWER: &[(&str, &str)] = &[
    ("facing", "north"),
    ("half", "lower"),
    ("hinge", "left"),
    ("open", "false"),
    ("powered", "false"),
];
const DOOR_UPPER: &[(&str, &str)] = &[
    ("facing", "north"),
    ("half", "upper"),
    ("hinge", "left"),
    ("open", "false"),
    ("powered", "false"),
];

fn scratch(tag: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("signal-doors-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn delvec(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_delvec"))
        .args(args)
        .output()
        .expect("delvec runs")
}

fn said(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

/// Refused with `DW1047`, its binding printed first.
fn assert_refused(o: &Output) {
    let t = said(o);
    assert!(!o.status.success(), "accepted: {t}");
    assert!(t.contains("DW1047 [error]"), "{t}");
    assert!(t.contains("can originate a redstone signal"), "{t}");
    let line = t.find("DW1047 binding:").expect("the binding is printed");
    assert!(
        line < t.find("DW1047 [error]").unwrap(),
        "binding before verdict: {t}"
    );
}

/// Passed by `DW1047`, its binding printed with zero pairs.
fn assert_passed(o: &Output) {
    let t = said(o);
    assert!(!t.contains("DW1047 [error]"), "{t}");
    let line = t
        .lines()
        .find(|l| l.starts_with("DW1047 binding:"))
        .unwrap_or_else(|| panic!("no binding line: {t}"));
    assert!(line.contains(" 0 pair(s) in reach"), "{line}");
    assert!(line.contains("1 a player's input sets"), "{line}");
}

/// The clean room (stone-brick shell, floor at y = 0) with a lever on its
/// floor and an oak door beside it, or — `moved` — the lever in one corner
/// and the door in the other, out of each other's reach.
fn planted(mut s: Structure, moved: bool) -> Structure {
    let (lever, door) = if moved {
        ([1, 1, 1], [5, 1, 5])
    } else {
        ([2, 1, 3], [3, 1, 3])
    };
    s.set_cell(
        lever,
        PaletteEntry::with_props("minecraft:lever", LEVER),
        None,
    );
    s.set_cell(
        door,
        PaletteEntry::with_props("minecraft:oak_door", DOOR_LOWER),
        None,
    );
    s.set_cell(
        [door[0], door[1] + 1, door[2]],
        PaletteEntry::with_props("minecraft:oak_door", DOOR_UPPER),
        None,
    );
    s
}

fn write_nbt(dir: &Path, name: &str, s: &Structure) -> PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, s.write()).unwrap();
    p
}

#[test]
fn prefab_audit_refuses_a_lever_beside_a_door_and_passes_it_moved() {
    let dir = scratch("audit");
    let red = write_nbt(&dir, "red.nbt", &planted(fixtures::clean_room(), false));
    assert_refused(&delvec(&["prefab", "audit", red.to_str().unwrap()]));
    let green = write_nbt(&dir, "green.nbt", &planted(fixtures::clean_room(), true));
    assert_passed(&delvec(&["prefab", "audit", green.to_str().unwrap()]));
}

#[test]
fn prefab_socket_refuses_and_writes_no_nbt() {
    let dir = scratch("socket");
    let red = write_nbt(&dir, "red.nbt", &planted(fixtures::clean_room(), false));
    let before = std::fs::read(&red).unwrap();
    let args = |p: &Path| {
        delvec(&[
            "prefab",
            "socket",
            p.to_str().unwrap(),
            "--pos",
            "3,1,0",
            "--facing",
            "north",
        ])
    };
    let o = args(&red);
    assert_refused(&o);
    assert_eq!(
        std::fs::read(&red).unwrap(),
        before,
        "the `.nbt` was rewritten"
    );
    assert!(!red.with_extension("json").exists(), "metadata was written");
    let green = write_nbt(&dir, "green.nbt", &planted(fixtures::clean_room(), true));
    let before = std::fs::read(&green).unwrap();
    let o = args(&green);
    assert!(o.status.success(), "{}", said(&o));
    assert_passed(&o);
    assert_ne!(
        std::fs::read(&green).unwrap(),
        before,
        "the socket was carved"
    );
}

#[test]
fn prefab_resolve_jigsaw_refuses_and_writes_no_nbt() {
    let dir = scratch("jigsaw");
    let red = write_nbt(
        &dir,
        "red.nbt",
        &planted(fixtures::foreign_jigsaw_piece(), false),
    );
    let before = std::fs::read(&red).unwrap();
    let o = delvec(&["prefab", "resolve-jigsaw", red.to_str().unwrap()]);
    assert_refused(&o);
    assert_eq!(
        std::fs::read(&red).unwrap(),
        before,
        "the `.nbt` was rewritten"
    );
    let green = write_nbt(
        &dir,
        "green.nbt",
        &planted(fixtures::foreign_jigsaw_piece(), true),
    );
    let o = delvec(&["prefab", "resolve-jigsaw", green.to_str().unwrap()]);
    assert!(o.status.success(), "{}", said(&o));
    assert_passed(&o);
}

#[test]
fn schem_convert_refuses_and_writes_no_nbt() {
    let palette = [
        "minecraft:air",
        "minecraft:stone",
        "minecraft:lever[face=floor,facing=north,powered=false]",
        "minecraft:oak_door[facing=north,half=lower,hinge=left,open=false,powered=false]",
        "minecraft:oak_door[facing=north,half=upper,hinge=left,open=false,powered=false]",
    ];
    let schematic = |lever: [i32; 3], door: [i32; 3]| {
        delvec::schem::fixtures::build_v2(
            [5, 3, 5],
            &palette,
            &move |x, y, z| {
                if y == 0 {
                    1
                } else if [x, y, z] == lever {
                    2
                } else if [x, y, z] == door {
                    3
                } else if [x, y - 1, z] == door {
                    4
                } else {
                    0
                }
            },
            &[],
        )
    };
    let dir = scratch("schem");
    let run = |name: &str, bytes: Vec<u8>| {
        let input = dir.join(format!("{name}.schem"));
        let out = dir.join(format!("{name}.nbt"));
        std::fs::write(&input, bytes).unwrap();
        let o = delvec(&[
            "schem",
            "convert",
            input.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ]);
        (o, out)
    };
    let (o, out) = run("red", schematic([1, 1, 2], [2, 1, 2]));
    assert_refused(&o);
    assert!(!out.exists(), "a `.nbt` was written");
    let (o, out) = run("green", schematic([0, 1, 0], [4, 1, 4]));
    assert!(o.status.success(), "{}", said(&o));
    assert_passed(&o);
    assert!(out.is_file());
}

#[test]
fn grammar_expand_refuses_and_writes_no_nbt() {
    use delvec::grammar::Program;
    use delvec::grammar::block::BlockState;
    use delvec::grammar::geom::Axis;
    use delvec::grammar::ir::{Material, Node, Reorient, Size, Split};
    let block = |s: &str| Node::Fill {
        material: Material::block(s.parse::<BlockState>().expect("a state")),
    };
    let split = |axis, sizes, children| {
        Node::Split(Split {
            axis,
            sizes,
            rounding: None,
            repeat: false,
            orient: Reorient::KEEP,
            children,
        })
    };
    let lever = "minecraft:lever[face=floor,facing=north,powered=false]";
    let trapdoor = "minecraft:oak_trapdoor[facing=north,half=bottom,open=false,powered=false,waterlogged=false]";
    let program = |row: Node| {
        Program::new("planted", "all").rule(
            "all",
            split(
                Axis::Y,
                vec![Size::abs(1), Size::rel(1)],
                vec![block("minecraft:stone"), row],
            ),
        )
    };
    let red = program(split(
        Axis::X,
        vec![Size::abs(1), Size::abs(1), Size::rel(1)],
        vec![block(lever), block(trapdoor), Node::Void],
    ));
    let green = program(split(
        Axis::X,
        vec![Size::abs(1), Size::rel(1), Size::abs(1)],
        vec![block(lever), Node::Void, block(trapdoor)],
    ));
    let dir = scratch("grammar");
    let run = |name: &str, p: &Program| {
        let file = dir.join(format!("{name}.json"));
        std::fs::write(&file, serde_json::to_vec_pretty(p).unwrap()).unwrap();
        let out = dir.join(format!("out-{name}"));
        let o = delvec(&[
            "grammar",
            "expand",
            "--file",
            file.to_str().unwrap(),
            "--region",
            "5x2x1",
            "--seed",
            "3",
            "-o",
            out.to_str().unwrap(),
        ]);
        (o, out.join(format!("{name}.nbt")))
    };
    let (o, nbt) = run("red", &red);
    assert_refused(&o);
    assert!(!nbt.exists(), "a `.nbt` was written");
    let (o, nbt) = run("green", &green);
    assert!(o.status.success(), "{}", said(&o));
    assert_passed(&o);
    assert!(nbt.is_file());
}

#[test]
fn sculpt_refuses_and_writes_no_nbt() {
    let torch = "minecraft:redstone_torch[lit=true]";
    let form = crate::common::sculpt::gallery_form();
    let at = form["lights"][0]["at"].clone();
    let beside = serde_json::json!([at[0].as_i64().unwrap() + 1, at[1], at[2]]);
    let one_torch = serde_json::json!({"op": "replace", "path": "/lights/0/block", "value": torch});
    let two = crate::common::sculpt::apply(
        form.clone(),
        &[
            one_torch.clone(),
            serde_json::json!({"op": "add", "path": "/lights/-", "value": {"at": beside, "block": torch}}),
        ],
    );
    let run = crate::common::sculpt::sculpt(&two, "signal-red", &[]);
    assert_ne!(run.code, 0, "{}", run.said);
    assert!(run.said.contains("DW1047 [error]"), "{}", run.said);
    assert!(
        !run.out.join("gallery-carcass.nbt").exists(),
        "a `.nbt` was written"
    );
    let one = crate::common::sculpt::apply(form, &[one_torch]);
    let run = crate::common::sculpt::sculpt(&one, "signal-green", &[]);
    assert_eq!(run.code, 0, "{}", run.said);
    let line = run
        .said
        .lines()
        .find(|l| l.starts_with("DW1047 binding:"))
        .unwrap_or_else(|| panic!("no binding line: {}", run.said));
    assert!(line.contains(" 0 pair(s) in reach"), "{line}");
}
