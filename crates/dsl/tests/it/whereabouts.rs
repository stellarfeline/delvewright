//! The closed forms of a `when` objective's `where` (spec-0154): what parses,
//! and that the published schema admits exactly the same.

use delvewright_dsl::Where;
use serde_json::{Value, json};

/// Whether the published schema of a `where` admits `v`.
fn schema_admits(v: &Value) -> bool {
    let schema = schemars::SchemaGenerator::default().into_root_schema_for::<Where>();
    jsonschema::validator_for(&serde_json::to_value(schema).unwrap())
        .expect("the schema compiles")
        .is_valid(v)
}

/// Each form is closed: a key of another form, an empty list and a list with
/// no anchor are refused, never dropped.
#[test]
fn a_where_of_no_form_is_refused() {
    let read = |v: Value| serde_json::from_value::<Where>(v);
    let gate = json!({ "requires_flags": ["flag/a"] });
    for ok in [
        json!({ "anchor": "anchor/a" }),
        json!({ "npc": "npc/a" }),
        json!({ "wave": "wave/a" }),
        json!({ "wave": "wave/a", "anchor": "anchor/a" }),
        json!({ "waves": ["wave/a"], "anchor": "anchor/a" }),
        json!([{ "npc": "npc/a" }]),
        json!({ "when": gate, "anchor": "anchor/a" }),
        json!([{ "when": gate, "wave": "wave/a", "anchor": "anchor/a" }, { "anchor": "anchor/b" }]),
    ] {
        assert!(read(ok.clone()).is_ok(), "{ok}");
        assert!(schema_admits(&ok), "the schema refuses {ok}");
    }
    for bad in [
        json!({}),
        json!({ "npc": "npc/a", "anchor": "anchor/a" }),
        json!({ "npc": "npc/a", "wave": "wave/a" }),
        json!({ "waves": ["wave/a"] }),
        json!({ "waves": [], "anchor": "anchor/a" }),
        json!({ "wave": "wave/a", "waves": ["wave/a"], "anchor": "anchor/a" }),
        json!([]),
        json!([{ "when": gate }]),
        json!([{ "when": gate, "anchor": "anchor/a", "npc": "npc/a" }]),
        json!([{ "when": { "flags": ["flag/a"] }, "anchor": "anchor/a" }]),
        json!([[{ "anchor": "anchor/a" }]]),
    ] {
        assert!(!schema_admits(&bad), "the schema admits {bad}");
        let e = read(bad.clone()).expect_err(&bad.to_string());
        assert!(e.to_string().contains("a `where` is one of"), "{e}");
    }
}
