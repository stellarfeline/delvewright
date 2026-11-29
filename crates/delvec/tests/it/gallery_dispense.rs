//! **A plate fires a dispenser with nothing between them** (spec-0146 §10,
//! acceptance criterion 11), accepted on the gallery's primary by the three
//! perturbations §10 names: the declared `count` moves the line that loads
//! the dispenser, the dispenser's facing in the piece's bytes moves the
//! shot's `Motion` and position, and the effect taken away takes
//! `trap_dispense_plate` with it. Each perturbation is the primary with one
//! declared edit, built beside the primary's own build.

use crate::common;
use std::path::{Path, PathBuf};

/// The emitted function `name` of a built tree, by its file name.
fn function(out: &Path, name: &str) -> Option<String> {
    let dir = out.join("datapack/data");
    for ns in std::fs::read_dir(&dir).unwrap() {
        let path = ns
            .unwrap()
            .path()
            .join("function")
            .join(format!("{name}.mcfunction"));
        if path.is_file() {
            return Some(std::fs::read_to_string(path).unwrap());
        }
    }
    None
}

/// Every vanilla function line of a built tree that satisfies `keep`.
fn lines(out: &Path, keep: impl Fn(&str) -> bool) -> Vec<String> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "mcfunction") {
                out.push(p);
            }
        }
    }
    let mut files = Vec::new();
    walk(&out.join("datapack"), &mut files);
    files.sort();
    files
        .iter()
        .flat_map(|f| {
            std::fs::read_to_string(f)
                .unwrap()
                .lines()
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .filter(|l| keep(l))
        .collect()
}

/// The line that loads the march's dispenser.
fn loads(out: &Path) -> Vec<String> {
    lines(out, |l| {
        l.starts_with("item replace block ") && l.contains(" container.0 with minecraft:arrow")
    })
}

/// The shot of `trap_dispense_plate`: its `summon` line.
fn shot(out: &Path) -> String {
    let body = function(out, "trap_dispense_plate").expect("the primary fires the plate's act");
    body.lines()
        .find(|l| l.starts_with("summon "))
        .unwrap_or_else(|| panic!("no summon in trap_dispense_plate:\n{body}"))
        .to_string()
}

/// A fresh scratch directory for one perturbation.
fn scratch(name: &str) -> PathBuf {
    let p = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("gallery-dispense-{name}"));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

/// The primary, materialised at `dir`, with `edit` applied to its documents
/// and `bytes` to its generated pieces, built; returns the build's tree.
fn perturbed(name: &str, edit: impl FnOnce(&Path), bytes: impl FnOnce(&Path)) -> PathBuf {
    let dir = scratch(name);
    let (campaign, prefabs) = common::gallery_primary_at(&dir.join("gallery"));
    edit(&campaign);
    bytes(&prefabs);
    let out = dir.join("build");
    let r = std::process::Command::new(env!("CARGO_BIN_EXE_delvec"))
        .arg("build")
        .arg(&campaign)
        .arg("-o")
        .arg(&out)
        .arg("--prefabs")
        .arg(&prefabs)
        .output()
        .unwrap();
    let said = format!(
        "{}\n{}",
        String::from_utf8_lossy(&r.stdout),
        String::from_utf8_lossy(&r.stderr)
    );
    let lines: Vec<&str> = said.lines().collect();
    let refused: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|l| l.contains("[error]") || l.starts_with("error"))
        .collect();
    assert!(
        r.status.success(),
        "`{name}` exited {:?}, refused: {refused:#?}; its last lines: {:#?}",
        r.status,
        &lines[lines.len().saturating_sub(8)..]
    );
    out
}

/// `quests.json`'s `trap/plate`, edited by `f`.
fn edit_plate(campaign: &Path, f: impl FnOnce(&mut serde_json::Value)) {
    let path = campaign.join("quests.json");
    let mut q: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let plate = q["content"]["traps"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|t| t["id"] == "trap/plate")
        .expect("the gallery declares trap/plate");
    f(plate);
    std::fs::write(&path, serde_json::to_vec_pretty(&q).unwrap()).unwrap();
}

#[test]
fn the_plates_act_moves_with_its_count_its_facing_and_its_effect() {
    let base = common::gallery_primary_built();
    let loaded = loads(base);
    assert_eq!(
        loaded.len(),
        1,
        "one line loads the march's dispenser: {loaded:?}"
    );
    assert!(loaded[0].ends_with(" minecraft:arrow 1"), "{loaded:?}");
    let aimed = shot(base);
    let fired = function(base, "trap_fire_plate").expect("the plate's fire function");
    // `trap_fire_plate` holds the two guarded lines: a click when the slot
    // is empty, the act when it holds a round.
    let guarded: Vec<&str> = fired
        .lines()
        .filter(|l| l.contains(" items block 15 67 30 container.0 minecraft:arrow "))
        .collect();
    assert_eq!(guarded.len(), 2, "{fired}");
    assert!(
        guarded[0].starts_with("execute unless items block ")
            && guarded[0].contains("run playsound minecraft:block.dispenser.fail block @a "),
        "{fired}"
    );
    assert!(
        guarded[1].starts_with("execute if items block ")
            && guarded[1].ends_with("run function gallery:trap_dispense_plate"),
        "{fired}"
    );
    // The act's three lines, and the modifier that spends the round.
    let act = function(base, "trap_dispense_plate").unwrap();
    let act: Vec<&str> = act.lines().collect();
    assert_eq!(act.len(), 3, "{act:#?}");
    assert_eq!(
        act[0],
        "item modify block 15 67 30 container.0 gallery:trap_spend"
    );
    assert_eq!(act[1], aimed);
    assert!(
        act[2].starts_with("playsound minecraft:block.dispenser.launch block @a "),
        "{act:#?}"
    );
    let spend =
        std::fs::read_to_string(base.join("datapack/data/gallery/item_modifier/trap_spend.json"))
            .expect("the spend modifier ships");
    assert!(spend.contains("minecraft:set_count"), "{spend}");
    eprintln!("primary: `{}`; `{aimed}`", loaded[0]);

    let (counted, turned, removed) = std::thread::scope(|s| {
        let counted = s.spawn(|| {
            perturbed(
                "count",
                |c| edit_plate(c, |t| t["effect"]["dispense"]["count"] = 2.into()),
                |_| {},
            )
        });
        let turned = s.spawn(|| {
            perturbed(
                "facing",
                |_| {},
                |prefabs| {
                    // The dispenser in the far hall's south wall turned to face
                    // up, and the wall course over it replaced by a torch
                    // standing on the dispenser's top: a cell a body passes
                    // through (`DW1166`) that still holds a block, so the
                    // hall's air does not reach its box boundary there
                    // (`DW0886`).
                    use delvec::admit::structure::{PaletteEntry, Structure};
                    let mut hits = 0;
                    for e in std::fs::read_dir(prefabs).unwrap() {
                        let path = e.unwrap().path();
                        if path.extension().is_none_or(|x| x != "nbt") {
                            continue;
                        }
                        let mut st = Structure::read(&std::fs::read(&path).unwrap()).unwrap();
                        let Some(b) = st
                            .blocks
                            .iter()
                            .find(|b| st.palette[b.state as usize].name == "minecraft:dispenser")
                            .cloned()
                        else {
                            continue;
                        };
                        hits += 1;
                        st.set_cell(
                            b.pos,
                            PaletteEntry::with_props(
                                "minecraft:dispenser",
                                &[("facing", "up"), ("triggered", "false")],
                            ),
                            b.nbt.clone(),
                        );
                        st.set_cell(
                            [b.pos[0], b.pos[1] + 1, b.pos[2]],
                            PaletteEntry::simple("minecraft:torch"),
                            None,
                        );
                        std::fs::write(&path, st.write()).unwrap();
                    }
                    assert_eq!(hits, 1, "one generated piece holds a dispenser");
                },
            )
        });
        let removed = s.spawn(|| {
            perturbed(
                "effect",
                |c| {
                    edit_plate(c, |t| {
                        t.as_object_mut().unwrap().remove("effect");
                    })
                },
                |_| {},
            )
        });
        (
            counted.join().unwrap(),
            turned.join().unwrap(),
            removed.join().unwrap(),
        )
    });

    // `count` moves the line that loads the dispenser, and only its count.
    let reloaded = loads(&counted);
    eprintln!("count 2: `{reloaded:?}`");
    assert_eq!(reloaded.len(), 1);
    assert_eq!(
        reloaded[0],
        loaded[0].replace(" minecraft:arrow 1", " minecraft:arrow 2")
    );
    assert_eq!(shot(&counted), aimed, "the count moves no shot");

    // The facing moves the shot: its motion is 1.1 up, and its position is
    // 0.7 above the dispenser's centre and 0.1 more, where it was 0.7 north.
    let reaimed = shot(&turned);
    eprintln!("facing up: `{reaimed}`");
    assert_ne!(reaimed, aimed);
    let num = |l: &str| -> Vec<f64> {
        l.split_whitespace()
            .skip(2)
            .take(3)
            .map(|t| t.parse().unwrap())
            .collect()
    };
    let (a, b) = (num(&aimed), num(&reaimed));
    assert!((a[0] - b[0]).abs() < 1e-9, "{a:?} {b:?}");
    assert!((b[1] - a[1] - 0.7).abs() < 1e-9, "{a:?} {b:?}");
    assert!((b[2] - a[2] - 0.7).abs() < 1e-9, "{a:?} {b:?}");
    assert!(
        aimed.contains("Motion:[0.000000d,0.000000d,-1.100000d]"),
        "{aimed}"
    );
    assert!(
        reaimed.contains("Motion:[0.000000d,1.100000d,0.000000d]"),
        "{reaimed}"
    );

    // The effect taken away takes the act with it.
    assert!(function(&removed, "trap_dispense_plate").is_none());
    assert!(loads(&removed).is_empty());
    let unfired = function(&removed, "trap_fire_plate").expect("the plate still fires");
    assert!(!unfired.contains("trap_dispense_plate"), "{unfired}");
}
