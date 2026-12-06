//! **The trace and the bench** (spec-0151 criteria 2 and 4): every argument
//! emission reads is traced to the derivation that produces it, and none to a
//! check; every check on the bench is a function item of the one signature;
//! the plan holds no cell filled after it is built.

use crate::common;
use delvec::compiler::emit::{TRACE, bench::REGISTRY};

/// The fields of `struct <name>` in `text`, as `(name, type)`, read off the
/// source rustc compiled.
fn fields(text: &str, header: &str) -> Vec<(String, String)> {
    let start = text
        .find(header)
        .unwrap_or_else(|| panic!("`{header}` is not in the source"));
    let body = &text[start + header.len()..];
    let body = &body[..body.find("\n}").expect("the struct closes")];
    let mut out = Vec::new();
    let mut pending = String::new();
    for line in body.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with("//") || l.starts_with("#[") {
            continue;
        }
        pending.push_str(l);
        pending.push(' ');
        if !l.ends_with(',') {
            continue;
        }
        let decl = pending.trim().trim_end_matches(',').to_string();
        pending.clear();
        let decl = decl
            .trim_start_matches("pub(super) ")
            .trim_start_matches("pub(crate) ")
            .trim_start_matches("pub ");
        let (name, ty) = decl.split_once(':').expect("a field is `name: type`");
        out.push((name.trim().to_string(), ty.trim().to_string()));
    }
    out
}

/// **Criterion 2: the trace.** Emission's one writer reads `ForEmission` and
/// the tree alone; every field of `ForEmission` is a row of `TRACE` with the
/// same type, in the same order, and its producer names no check of the
/// bench. Red when the writer's signature and the table differ.
#[test]
fn every_argument_of_the_player_trees_writer_is_traced_to_a_derivation() {
    let src = common::repo_root().join("crates/delvec/src");
    let player = std::fs::read_to_string(src.join("compiler/emit/player.rs")).unwrap();
    let declared = fields(&player, "pub(super) struct ForEmission<'a, 'c> {");
    let traced: Vec<(String, String)> = TRACE
        .iter()
        .map(|(n, t, _)| (n.to_string(), t.to_string()))
        .collect();
    assert_eq!(
        declared, traced,
        "`ForEmission` and `emit::TRACE` differ: a field emission reads is untraced, or a row \
         names a field emission does not read"
    );
    for (field, _, producer) in TRACE {
        assert!(!producer.is_empty(), "`{field}` names no producer");
        for c in REGISTRY {
            assert!(
                !producer.contains(c.id),
                "`{field}` is traced to the check `{}`: emission reads no check (ADR-0040 §1)",
                c.id
            );
        }
    }
    // The writer: the one function of the crate handed the player tree to
    // write, its arguments the tree and `ForEmission`.
    let mut writers = Vec::new();
    for (path, text) in common::source_scan::production_sources(&src) {
        for (i, line) in text.lines().enumerate() {
            if line.contains("&mut PlayerTree") && !path.ends_with("compiler/check.rs") {
                writers.push(format!("{path}:{}: {}", i + 1, line.trim()));
            }
        }
    }
    assert_eq!(
        writers.len(),
        1,
        "the player tree has one writer, `emit::player::emit_player`; found: {writers:#?}"
    );
    assert!(writers[0].contains("compiler/emit/player.rs"));
    let mut producers: Vec<&str> = TRACE.iter().map(|(_, _, p)| *p).collect();
    producers.sort_unstable();
    producers.dedup();
    eprintln!(
        "trace binding: 1 writer of the player tree, {} argument(s) traced to {} distinct \
         producer(s), 0 naming a check of the {} on the bench",
        TRACE.len(),
        producers.len(),
        REGISTRY.len()
    );
}

/// **Criterion 4: a check captures nothing.** Every entry of the bench is a
/// `Check`, whose `run` is a function pointer of the one signature and names
/// no player tree (the type holds that, and this counts them); ids are
/// unique; and no field of `Plan` is a cell filled after the plan is built.
#[test]
fn every_check_is_a_function_item_and_the_plan_holds_no_cell() {
    let mut ids: Vec<&str> = REGISTRY.iter().map(|c| c.id).collect();
    let n = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), n, "two checks share an id");
    let run_type = std::any::type_name_of_val(&REGISTRY[0].run);
    assert!(
        !run_type.contains("PlayerTree"),
        "a check's signature names the player tree: {run_type}"
    );
    let src = common::repo_root().join("crates/delvec/src/compiler/plan/mod.rs");
    let text = std::fs::read_to_string(src).unwrap();
    let plan = fields(&text, "pub struct Plan<'a> {");
    let cells: Vec<&(String, String)> = plan
        .iter()
        .filter(|(_, ty)| {
            [
                "OnceLock", "OnceCell", "Cell<", "RefCell", "Mutex", "RwLock", "LazyLock",
            ]
            .iter()
            .any(|c| ty.contains(c))
        })
        .collect();
    assert!(
        cells.is_empty(),
        "`Plan` holds a cell filled after it is built: {cells:?}"
    );
    assert!(plan.len() > 50, "read {} field(s) of `Plan`", plan.len());
    eprintln!(
        "bench binding: {n} check(s) registered, each a function item of the one signature; \
         {} field(s) of `Plan`, 0 a cell",
        plan.len()
    );
}
