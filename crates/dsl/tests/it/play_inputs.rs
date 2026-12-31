//! **The inputs are the game's** (spec-0147 §2.2, acceptance 4): every packet
//! a 1.21.11 client sends in the play state is classed once by the table in
//! `docs/reference/authored-content.md`, the table is held to the pinned list
//! (`crates/dsl/data/serverbound-play-packets-1.21.11.json`, written from
//! `minecraft-data`'s `protocol.json` by
//! `tools/maintenance/extract-serverbound-play-packets.py`) in both
//! directions, and the alphabet's kinds (`STEP_KINDS`) are held to the table's
//! "in the alphabet as" column in both directions: a kind the table names
//! nowhere is red, and so is a kind the table names that the alphabet has not.
//! `wait` is the one kind with no packet.

use std::collections::{BTreeMap, BTreeSet};

use delvewright_dsl::STEP_KINDS;

const PACKETS: &str = include_str!("../../data/serverbound-play-packets-1.21.11.json");
const HEADING: &str = "## Record: the inputs of the pinned game, each packet classed";

/// The document the table lives in, read from the repository as a reader does.
fn doc() -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/reference/authored-content.md");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The kind that is no packet: the game runs.
const NO_PACKET: &str = "wait";
/// The classes whose packets may carry a kind of the alphabet.
const CLASSES_WITH_KINDS: [&str; 3] = ["moving", "acting", "words"];

/// One row of the packet table.
struct Row {
    class: String,
    kinds: BTreeSet<String>,
}

/// The table the document holds: its classes, and each packet's row.
struct Table {
    classes: BTreeSet<String>,
    packets: BTreeMap<String, Row>,
}

fn cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|c| c.trim().to_string())
        .collect()
}

fn ticked(cell: &str) -> Vec<String> {
    cell.split('`')
        .enumerate()
        .filter(|(i, _)| i % 2 == 1)
        .map(|(_, s)| s.to_string())
        .collect()
}

/// Read the section the way a reader does: the class table first, then the
/// packet table that follows its `| Packet |` header, up to the next heading.
fn parse(doc: &str) -> Result<Table, String> {
    let start = doc
        .find(HEADING)
        .ok_or("the packet record's heading is missing")?;
    let body = &doc[start + HEADING.len()..];
    let end = body.find("\n## ").unwrap_or(body.len());
    let mut classes = BTreeSet::new();
    let mut packets = BTreeMap::new();
    let mut in_packets = false;
    for line in body[..end].lines() {
        if !line.starts_with('|') {
            continue;
        }
        let cells = cells(line);
        if cells[0] == "Packet" {
            in_packets = true;
            continue;
        }
        if cells.len() < 3 || cells[0].starts_with("---") || cells[0] == "Class" {
            continue;
        }
        let name = ticked(&cells[0]);
        if name.len() != 1 {
            return Err(format!("a row's first cell names no one thing: {line}"));
        }
        if !in_packets {
            classes.insert(name[0].clone());
            continue;
        }
        let row = Row {
            class: cells[1].clone(),
            kinds: ticked(&cells[2]).into_iter().collect(),
        };
        if packets.insert(name[0].clone(), row).is_some() {
            return Err(format!("`{}` is classed twice", name[0]));
        }
    }
    Ok(Table { classes, packets })
}

/// The pinned packets, read the way the vendored file is written.
fn pinned() -> BTreeSet<String> {
    let v: serde_json::Value = serde_json::from_str(PACKETS).expect("the packet list parses");
    let list = v["packets"].as_array().expect("`packets` is a list");
    let set: BTreeSet<String> = list
        .iter()
        .map(|p| p.as_str().expect("a packet is a name").to_string())
        .collect();
    assert_eq!(set.len(), list.len(), "a packet is listed twice");
    set
}

/// Hold the table to the pinned packets and to the alphabet's tags; the
/// measurement it returns is the packets classed.
fn judge(
    table: &Table,
    pinned: &BTreeSet<String>,
    tags: &BTreeSet<String>,
) -> Result<usize, String> {
    let classed: BTreeSet<String> = table.packets.keys().cloned().collect();
    let unclassed: Vec<_> = pinned.difference(&classed).collect();
    if !unclassed.is_empty() {
        return Err(format!(
            "the pinned game sends {unclassed:?}, which the table never classes"
        ));
    }
    let invented: Vec<_> = classed.difference(pinned).collect();
    if !invented.is_empty() {
        return Err(format!(
            "the table classes {invented:?}, which the pinned game never sends"
        ));
    }
    let mut named: BTreeSet<&String> = BTreeSet::new();
    for (packet, row) in &table.packets {
        if !table.classes.contains(&row.class) {
            return Err(format!(
                "`{packet}` is in class `{}`, which the class table never defines",
                row.class
            ));
        }
        if !row.kinds.is_empty() && !CLASSES_WITH_KINDS.contains(&row.class.as_str()) {
            return Err(format!(
                "`{packet}` is in class `{}` and carries {:?}: only {CLASSES_WITH_KINDS:?} carry a kind",
                row.class, row.kinds
            ));
        }
        for k in &row.kinds {
            if !tags.contains(k) {
                return Err(format!(
                    "`{packet}` names the kind `{k}`, which the alphabet does not have"
                ));
            }
            named.insert(k);
        }
    }
    for tag in tags {
        let in_table = named.contains(tag);
        if tag == NO_PACKET && in_table {
            return Err(format!("`{NO_PACKET}` is no packet, and a row names it"));
        }
        if tag != NO_PACKET && !in_table {
            return Err(format!("the kind `{tag}` appears in no row of the table"));
        }
    }
    Ok(classed.len())
}

fn tags() -> BTreeSet<String> {
    STEP_KINDS.iter().map(|(_, t, _)| t.to_string()).collect()
}

#[test]
fn every_packet_the_pinned_game_takes_is_classed_once_and_every_kind_has_its_input() {
    let table = parse(&doc()).expect("the packet record parses");
    let pinned = pinned();
    let classed = judge(&table, &pinned, &tags()).unwrap_or_else(|e| panic!("{e}"));
    let mut per_class: BTreeMap<&str, usize> = BTreeMap::new();
    for row in table.packets.values() {
        *per_class.entry(row.class.as_str()).or_default() += 1;
    }
    println!(
        "packets classed: {classed} of {} enumerated from the pinned protocol; by class \
         {per_class:?}; kinds in the alphabet: {}, each but `{NO_PACKET}` carried by a packet",
        pinned.len(),
        STEP_KINDS.len()
    );
    assert_eq!(classed, pinned.len());
    assert!(classed > 0, "a zero binding is a finding");
}

#[test]
fn a_packet_removed_from_the_table_is_red() {
    let mut table = parse(&doc()).expect("parses");
    table.packets.remove("use_entity").expect("a real packet");
    let err = judge(&table, &pinned(), &tags()).expect_err("an unclassed packet is red");
    assert!(err.contains("use_entity"), "{err}");
}

#[test]
fn a_packet_the_game_does_not_send_is_red() {
    let mut table = parse(&doc()).expect("parses");
    table.packets.insert(
        "wiggle".to_string(),
        Row {
            class: "session".into(),
            kinds: BTreeSet::new(),
        },
    );
    let err = judge(&table, &pinned(), &tags()).expect_err("an invented packet is red");
    assert!(err.contains("wiggle"), "{err}");
}

#[test]
fn a_kind_the_table_names_nowhere_is_red() {
    let table = parse(&doc()).expect("parses");
    let mut more = tags();
    more.insert("teleport".to_string());
    let err = judge(&table, &pinned(), &more).expect_err("a kind with no packet is red");
    assert!(err.contains("teleport"), "{err}");
    // And the alphabet loses one of the table's kinds: the row that names it
    // now names a kind the alphabet does not have.
    let mut fewer = tags();
    fewer.remove("hold");
    let err = judge(&table, &pinned(), &fewer).expect_err("a kind the alphabet lost is red");
    assert!(err.contains("hold"), "{err}");
}

#[test]
fn a_class_that_takes_no_kind_cannot_carry_one() {
    let mut table = parse(&doc()).expect("parses");
    table
        .packets
        .get_mut("keep_alive")
        .expect("a real packet")
        .kinds = ["jump".to_string()].into_iter().collect();
    judge(&table, &pinned(), &tags()).expect_err("a session packet carrying a kind is red");
}

#[test]
fn the_document_parses_the_way_the_test_reads_it() {
    let table = parse(&doc()).expect("parses");
    assert_eq!(
        table.classes,
        ["acting", "moving", "screen", "session", "tool", "words"]
            .into_iter()
            .map(String::from)
            .collect::<BTreeSet<_>>()
    );
    assert!(parse("# nothing here").is_err());
}
