//! **Every body the engine makes has a read row** (spec-0148 §8.1): each entity
//! type a `summon` in the gallery primary's shipped functions makes — its
//! waves, its NPCs, its props — has every column of the body table answered by
//! a measure or a reading, none at its unread value.

use crate::common;

use delvec::compiler::bodyclass::body_class;
use std::collections::BTreeSet;
use std::path::Path;

fn summoned(dir: &Path, out: &mut BTreeSet<String>, files: &mut usize) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            summoned(&p, out, files);
        } else if p.extension().is_some_and(|x| x == "mcfunction") {
            *files += 1;
            let text = std::fs::read_to_string(&p).unwrap();
            for (i, _) in text.match_indices("summon ") {
                let id: String = text[i + "summon ".len()..]
                    .chars()
                    .take_while(|c| c.is_ascii_lowercase() || *c == '_' || *c == ':')
                    .collect();
                if id.starts_with("minecraft:") {
                    out.insert(id);
                }
            }
        }
    }
}

#[test]
fn every_body_the_gallery_makes_has_a_read_row() {
    let out = common::gallery_primary_built();
    let mut types = BTreeSet::new();
    let mut files = 0;
    summoned(&out.join("datapack"), &mut types, &mut files);
    eprintln!(
        "bodies the gallery makes: {} type(s) over {files} function file(s): {types:?}",
        types.len()
    );
    assert!(
        types.len() > 5,
        "the gallery summons its waves, NPCs and props"
    );
    let unread: Vec<String> = types
        .iter()
        .filter_map(|t| {
            let row = body_class(t);
            (!row.is_read()).then(|| format!("{t} ({})", row.unread.join(",")))
        })
        .collect();
    assert!(unread.is_empty(), "types with an unread column: {unread:?}");
}
