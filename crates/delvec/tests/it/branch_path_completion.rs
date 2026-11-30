//! Every exported branch path ends where the delve ends (`DW0204` over branch
//! paths).
//!
//! A branch's world path (`validation/world-path-<k>.json`) is walked by the world
//! runs exactly as the critical path is walked by the bot ladder, and the
//! harness fails a walk whose `campaign-complete` arrives while objective steps
//! remain. The gallery is the case: its optional `quest/the-reliquary` and its
//! finale `quest/far-hall` are both ready once `quest/near-hall` completes, and
//! the branch ordering broke that tie by id, so the reliquary's three objectives
//! were exported after `obj/reach-the-end` — three steps past the end of the
//! delve. Both halves are pinned here, on the gallery itself:
//!
//! * the ordering: a quest that can end the delve is walked last, so every
//!   reachable branch path of the gallery replays with `campaign-complete` at its
//!   final step;
//! * the gate: `DW0204` replays every exported branch path, so an ordering that
//!   puts objective steps past the ending is refused at build time, named by
//!   branch and by the file the harness would have walked.

use crate::common;

use std::path::{Path, PathBuf};

use delvec::compiler::analyze::analyze_campaign;
use delvec::compiler::branch::realize;
use delvec::compiler::flow::{Flow, Playthrough};
use delvec::compiler::load::load_campaign_dir;
use delvec::compiler::registry::PrefabRegistry;
use delvewright_dsl::Campaign;

/// The gallery's primary point, materialised the way `tools/ci/gallery_domain.py`
/// materialises it (the top-level documents and `l10n/`), with `quest_plan`
/// optionally rewritten.
fn gallery_primary(name: &str, quest_plan: impl FnOnce(&mut serde_json::Value)) -> PathBuf {
    let src = common::repo_root().join("gallery");
    let dst = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("branch-path-{name}"));
    let _ = std::fs::remove_dir_all(&dst);
    std::fs::create_dir_all(&dst).unwrap();
    for entry in std::fs::read_dir(&src).unwrap() {
        let path = entry.unwrap().path();
        let file = path.file_name().unwrap().to_string_lossy().to_string();
        if path.is_dir() {
            if file == "l10n" {
                common::copy_dir_all(&path, &dst.join("l10n"));
            }
            continue;
        }
        if file.ends_with(".json") {
            std::fs::copy(&path, dst.join(&file)).unwrap();
        }
    }
    common::patch_file(&dst.join("quest-plan.json"), quest_plan);
    dst
}

fn parse(dir: &Path) -> Campaign {
    let loaded = load_campaign_dir(dir).expect("gallery loads");
    // The compiler's one door, which reads the campaign's conditions.
    delvec::compiler::load::parse_loaded(&loaded).expect("gallery parses")
}

fn dw0204(c: &Campaign) -> Vec<String> {
    let prefabs = PrefabRegistry::load_dir(&common::prefabs_dir()).unwrap();
    analyze_campaign(c, &prefabs)
        .into_iter()
        .filter(|d| d.code == "DW0204")
        .map(|d| d.message)
        .collect()
}

/// Every reachable branch's exported path, as the export builds it.
fn branch_paths(c: &Campaign) -> Vec<(String, Playthrough)> {
    let flow = Flow::new(c);
    realize(c)
        .into_iter()
        .filter_map(|r| {
            r.world
                .map(|w| (r.branch.id.clone(), flow.story_playthrough(w)))
        })
        .collect()
}

fn objectives(p: &Playthrough) -> Vec<&str> {
    p.steps.iter().map(|s| s.objective.as_str()).collect()
}

#[test]
fn every_gallery_branch_path_ends_where_the_delve_ends() {
    let c = parse(&gallery_primary("as-committed", |_| {}));
    let flow = Flow::new(&c);
    let paths = branch_paths(&c);
    // Binding: the gallery declares two branch points of two branches each
    // (the label read or skipped; the count kept or not, spec-0147 §13) and
    // all four combinations are reachable. The count is kept only in the
    // reliquary's east bay, so the two `branch/counted` paths walk the
    // optional strand and the two `branch/uncounted` ones do not; a strand
    // on no path would make the order question vacuous.
    assert_eq!(paths.len(), 4, "branch paths walked: {paths:?}");
    assert_eq!(
        paths
            .iter()
            .filter(|(id, _)| id.starts_with("branch/counted+"))
            .count(),
        2,
        "branch paths walked: {paths:?}"
    );
    for (id, p) in &paths {
        let objs = objectives(p);
        assert_eq!(
            objs.last().copied(),
            Some("obj/reach-the-end"),
            "branch `{id}` must end on the finale's last objective: {objs:?}"
        );
        let strand = objs.iter().filter(|o| o.starts_with("obj/look-in")).count();
        let walks = id.starts_with("branch/counted+");
        assert_eq!(
            strand,
            if walks { 3 } else { 0 },
            "branch `{id}` walks the optional strand only where the count is kept: {objs:?}"
        );
        flow.replay(p)
            .unwrap_or_else(|f| panic!("branch `{id}`'s path must replay: {}", f.message()));
    }
    assert!(dw0204(&c).is_empty(), "{:?}", dw0204(&c));
}

/// The pre-fix order, rebuilt by hand: the reliquary's objectives moved behind
/// the finale's. The replay refuses it at the step the harness failed on.
#[test]
fn a_branch_path_that_runs_past_the_ending_does_not_replay() {
    let c = parse(&gallery_primary("pre-fix-order", |_| {}));
    let flow = Flow::new(&c);
    let (id, mut p) = branch_paths(&c).into_iter().next().unwrap();
    let (strand, rest): (Vec<_>, Vec<_>) = p
        .steps
        .drain(..)
        .partition(|s| s.quest == "quest/the-reliquary");
    // The reliquary's three looks, its bay door, the one lookout its lid's
    // quorum walks (the other lapses, spec-0134 §7), its chest (spec-0117
    // §7) and the axolotl it scoops (spec-0147 §13).
    assert_eq!(strand.len(), 7, "branch `{id}`");
    assert!(
        strand
            .iter()
            .any(|s| s.objective == "obj/stand-at-the-arrival")
            && !strand
                .iter()
                .any(|s| s.objective == "obj/stand-at-the-vantage"),
        "the default world walks the first lookout by id and lapses the other: {strand:?}"
    );
    p.steps = rest.into_iter().chain(strand).collect();
    let err = flow
        .replay(&p)
        .expect_err("a path with objective steps past `campaign-complete` must not replay");
    assert_eq!(err.objective, "obj/reach-the-end");
    assert!(
        err.reason.contains("7 step(s) before the end of the path"),
        "{}",
        err.reason
    );
}

/// The perturbation only the branch half of `DW0204` can catch: the reliquary
/// made to depend on the finale. The critical path never carries an optional
/// quest, so it replays clean; only the branch paths walk the strand, and they
/// can walk it only after the delve has ended.
#[test]
fn dw0204_refuses_a_branch_path_with_steps_past_the_ending() {
    let c = parse(&gallery_primary("strand-after-finale", |plan| {
        let quests = plan["content"]["quests"].as_array_mut().unwrap();
        let reliquary = quests
            .iter_mut()
            .find(|q| q["id"] == "quest/the-reliquary")
            .expect("the gallery's optional strand");
        reliquary["depends_on"] = serde_json::json!(["quest/far-hall"]);
    }));
    let flow = Flow::new(&c);
    flow.replay(&flow.playthrough())
        .expect("the critical path carries no optional quest and still replays");
    let msgs = dw0204(&c);
    // Only the branches that walk the strand walk it past the ending: the two
    // where the count is kept (`every_gallery_branch_path_ends_where_the_delve_ends`).
    let ids: Vec<String> = branch_paths(&c)
        .into_iter()
        .map(|(id, _)| id)
        .filter(|id| id.starts_with("branch/counted+"))
        .collect();
    assert_eq!(ids.len(), 2, "the branches that walk the strand: {ids:?}");
    assert_eq!(
        msgs.len(),
        ids.len(),
        "one refusal per branch that walks the strand: {msgs:?}"
    );
    for (msg, id) in msgs.iter().zip(&ids) {
        assert!(
            msg.contains(&format!(
                "branch `{id}`'s exported path (`validation/world-path-"
            )),
            "the refusal names the branch and the world file the harness walks: {msg}"
        );
        assert!(
            msg.contains("before the end of the path"),
            "the refusal says the delve ends early: {msg}"
        );
    }
}

/// The gallery's case lock asks for an item that sits only in a `loot` fill:
/// `obj/press-the-case` presents `minecraft:map`, which the reliquary-side
/// loot holds and no step of any path hands over. DW0849 is satisfied (a
/// class-blind source exists), and every path the plan walks is refused at
/// the step, with the item and the step named — the town's forge anvil asked
/// for a carved pumpkin in exactly this shape and reached the bot as a
/// timeout. The as-committed gallery, whose case key is handed over by the
/// curator's bundle, is green (`every_gallery_branch_path_ends_where_the_delve_ends`).
#[test]
fn dw0204_refuses_a_presented_item_no_step_on_the_path_hands_over() {
    let dir = gallery_primary("item-only-in-loot", |_| {});
    common::patch_file(&dir.join("quests.json"), |q| {
        let o = &mut q["content"]["quests"][0]["objectives"][1];
        assert_eq!(o["id"], "obj/press-the-case");
        o["requires_item"] = serde_json::json!("minecraft:map");
    });
    let c = parse(&dir);
    let msgs = dw0204(&c);
    let on_item: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("presents `minecraft:map` (its `requires_item`)"))
        .collect();
    assert!(
        on_item
            .iter()
            .any(|m| m.starts_with("the exported critical path is not a playthrough")),
        "the critical path is refused: {msgs:?}"
    );
    let worlds = Flow::new(&c).story_count();
    assert!(worlds > 0, "the gallery has story worlds to walk");
    assert_eq!(
        on_item.len(),
        worlds + 1,
        "one refusal on the critical path and one per story world: {msgs:?}"
    );
    for m in &on_item {
        assert!(
            m.contains("(`obj/press-the-case`)"),
            "the step is named: {m}"
        );
        assert!(m.contains("a `loot` fill is no supply"), "{m}");
    }
}
