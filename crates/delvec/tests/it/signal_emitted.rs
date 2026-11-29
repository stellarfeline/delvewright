//! **The signal model covers what the emitter lays** (spec-0146 §4,
//! acceptance criteria 5 and 7), on the gallery's primary: every block the
//! finished tree's `space` lines lay that the rule reads is one `DW1047`'s model
//! holds possible in that cell, and every reader of the world is judged. The
//! measure is `signal::emitted_coverage`, taken by the build where the tree,
//! the world and the writes stand together and written to
//! `validation/signal.json`; a lever planted in an emitted line with no write
//! behind it reds it (`compiler::signal::tests`).

use crate::common;

#[test]
fn the_gallerys_emitted_space_lines_are_covered_and_every_reader_judged() {
    let out = common::gallery_primary_built();
    let ledger: serde_json::Value = serde_json::from_slice(
        &std::fs::read(out.join("validation/signal.json")).expect("the build writes signal.json"),
    )
    .unwrap();
    assert!(
        !out.join("validation/gate-signal.json").exists(),
        "the retired ledger is no longer written"
    );
    eprintln!("{}", ledger["line"].as_str().unwrap());
    let emitted = &ledger["emitted"];
    eprintln!("{}", emitted["line"].as_str().unwrap());
    assert_eq!(ledger["pair_count"], 0);
    assert_eq!(ledger["readers_judged"], ledger["readers"]);
    assert!(ledger["readers"].as_u64().unwrap() > 0);
    assert!(emitted["space_lines"].as_u64().unwrap() > 0, "{emitted}");
    assert!(emitted["covered"].as_u64().unwrap() > 0, "{emitted}");
    assert_eq!(
        emitted["uncovered"].as_array().unwrap().len(),
        0,
        "{:#}",
        emitted["uncovered"]
    );
}
