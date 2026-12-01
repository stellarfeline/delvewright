//! spec-0144 §11, round 7 — the gallery's own content, bound.
//!
//! * **The export.** `delvec schema --stage all` holds a `content` stage whose
//!   two enumerations are the compiler's own lists (`content::KINDS`,
//!   `NameKind::ALL`), and which names the ledger its document is in.
//! * **The binding.** The gallery's build ships a file of every admitted kind,
//!   resolves every name kind, runs `run` effects, and leaves no function
//!   uncalled; the ledger's `binds` is the document the coverage gate reads.
//! * **The names.** `delvec names` over the gallery lists every name its
//!   content writes, and each `body` name expands to the selector the emitter
//!   aims an effect at that body with, for every body the gallery's documents
//!   aim one at.

use crate::common;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use delvec::compiler::authored::content::{self, KINDS, LEDGER};
use delvec::compiler::authored::names::{self, NameKind};
use delvec::compiler::finished::Authored;
use delvec::compiler::load::{load_campaign_dir, parse_loaded};
use delvec::compiler::registry::PrefabRegistry;
use serde_json::{Value, json};

fn schema(stage: &str) -> Value {
    let o = Command::new(env!("CARGO_BIN_EXE_delvec"))
        .args(["schema", "--stage", stage])
        .output()
        .expect("delvec runs");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}

fn consts(v: &Value) -> Vec<String> {
    v["items"]["oneOf"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["const"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn the_schema_exports_the_content_stage_from_the_compilers_own_lists() {
    let all = schema("all");
    let c = &all[content::STAGE];
    assert_eq!(
        c,
        &schema("content"),
        "`--stage content` is `all`'s `content`"
    );
    assert_eq!(c, &content::schema());
    let kinds: Vec<String> = KINDS.iter().map(|k| k.dir.to_string()).collect();
    assert_eq!(consts(&c["properties"]["kinds"]), kinds);
    let words: Vec<String> = NameKind::ALL.iter().map(|k| k.word().to_string()).collect();
    assert_eq!(consts(&c["properties"]["names"]), words);
    assert_eq!(
        c[content::SCHEMA_LEDGER_KEY],
        json!({"file": LEDGER, "pointer": content::BINDS_POINTER})
    );
    println!(
        "content stage: {} kind(s), {} name kind(s), bound from `{LEDGER}#{}`",
        kinds.len(),
        words.len(),
        content::BINDS_POINTER
    );
}

/// Every file under `gallery/content/`, campaign-relative.
fn content_files() -> Vec<(String, PathBuf)> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(base, &p, out);
            } else {
                let rel = p
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((rel, p));
            }
        }
    }
    let gallery = common::repo_root().join("gallery");
    let mut out = Vec::new();
    walk(&gallery, &gallery.join("content"), &mut out);
    out.sort();
    out
}

#[test]
fn the_gallerys_content_binds_every_kind_and_every_name_kind() {
    let built = common::gallery_primary_built();
    let ledger: Value =
        serde_json::from_slice(&std::fs::read(built.join(LEDGER)).unwrap()).unwrap();
    let kinds: Vec<&str> = KINDS.iter().map(|k| k.dir).collect();
    let words: Vec<&str> = NameKind::ALL.iter().map(|k| k.word()).collect();
    assert_eq!(
        ledger["binds"]["kinds"],
        json!(kinds),
        "a file of every kind"
    );
    assert_eq!(ledger["binds"]["names"], json!(words), "every name kind");
    for w in &words {
        assert!(ledger["names"][w].as_u64().unwrap() > 0, "`{w}` resolved");
    }
    assert_eq!(
        ledger["files"].as_u64().unwrap() as usize,
        content_files().len(),
        "the ledger counts every file under `gallery/content/`"
    );
    assert!(
        ledger["run_effects"].as_u64().unwrap() > 0,
        "a `run` effect"
    );
    assert!(
        !ledger["run_functions"].as_array().unwrap().is_empty(),
        "a function a `run` names"
    );
    assert_eq!(
        ledger["uncalled"],
        json!([]),
        "who calls a function is read off the finished tree, a `run`'s line among them"
    );
    println!(
        "gallery content ledger: {} file(s), {} function(s), {} line(s); names {}; {} run \
         effect(s) naming {}; uncalled {}",
        ledger["files"],
        ledger["functions"],
        ledger["lines"],
        ledger["names"],
        ledger["run_effects"],
        ledger["run_functions"],
        ledger["uncalled"]
    );
}

/// The verbs whose body audience the emitter aims through the body selector
/// (`emit::effect::body_selector`); a body move is lowered by its own driver.
const BODY_VERBS: &[&str] = &["give-effect", "clear-effect", "damage", "run"];

/// The bodies the gallery's quests and dialogue aim a body verb at, by an
/// `audience` naming an actor's or a wave's bodies.
fn aimed_bodies(v: &Value, out: &mut BTreeSet<String>) {
    match v {
        Value::Object(m) => {
            let body_verb = m
                .get("type")
                .and_then(Value::as_str)
                .is_some_and(|t| BODY_VERBS.contains(&t));
            if let Some(a) = m.get("audience").filter(|_| body_verb) {
                for key in ["actor", "wave"] {
                    if let Some(id) = a.get(key).and_then(Value::as_str) {
                        out.insert(id.to_string());
                    }
                }
                for b in a
                    .get("bodies")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    if let Some(id) = b.get("actor").and_then(Value::as_str) {
                        out.insert(id.to_string());
                    }
                }
            }
            m.values().for_each(|x| aimed_bodies(x, out));
        }
        Value::Array(a) => a.iter().for_each(|x| aimed_bodies(x, out)),
        _ => {}
    }
}

#[test]
fn delvec_names_lists_every_name_the_gallery_writes_and_body_names_agree_with_the_emitter() {
    let built = common::gallery_primary_built();
    let cache = built.parent().unwrap();
    let campaign = cache.join("gallery");
    let prefabs = campaign.with_extension("generator-out");
    let o = Command::new(env!("CARGO_BIN_EXE_delvec"))
        .arg("names")
        .arg(&campaign)
        .arg("--prefabs")
        .arg(&prefabs)
        .arg("--json")
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let rows: Vec<Value> = serde_json::from_slice(&o.stdout).unwrap();
    let offered: BTreeSet<&str> = rows.iter().map(|r| r["name"].as_str().unwrap()).collect();
    let mut used: BTreeMap<String, usize> = BTreeMap::new();
    for (rel, path) in content_files() {
        for n in names::scan(&std::fs::read_to_string(path).unwrap()) {
            let n = n.unwrap_or_else(|m| panic!("{rel}: {m:?}"));
            *used.entry(n.text()).or_default() += 1;
        }
    }
    let missing: Vec<&String> = used
        .keys()
        .filter(|t| !offered.contains(t.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "names the gallery writes and `delvec names` does not list: {missing:?}"
    );
    assert!(!used.is_empty(), "the gallery's content writes names");

    // Each body the documents aim an effect at: its `body` name's expansion is
    // the selector an emitted line of the gallery aims at it.
    let loaded = load_campaign_dir(&campaign).unwrap();
    let c = parse_loaded(&loaded).unwrap();
    let registry = PrefabRegistry::load_dir(&prefabs).unwrap();
    let offers = content::offers(&c, &registry, &loaded.content);
    let mut aimed = BTreeSet::new();
    for doc in ["quests.json", "dialogue.json"] {
        let v: Value = serde_json::from_slice(&std::fs::read(campaign.join(doc)).unwrap()).unwrap();
        aimed_bodies(&v, &mut aimed);
    }
    let mut tree: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for (rel, path) in walk_files(built) {
        tree.insert(rel, std::fs::read(path).unwrap());
    }
    let authored = Authored::of(&tree);
    let emitted: Vec<&str> = tree
        .iter()
        .filter(|(p, _)| p.starts_with("datapack/") && p.ends_with(".mcfunction"))
        .filter(|(p, _)| authored.file(p).is_none())
        .flat_map(|(_, b)| std::str::from_utf8(b).unwrap().lines())
        .collect();
    let bodies: Vec<String> = offers
        .rows()
        .filter(|r| r.kind == NameKind::Body)
        .map(|r| r.id.clone())
        .collect();
    assert!(!aimed.is_empty(), "the gallery aims an effect at a body");
    for id in &aimed {
        assert!(bodies.contains(id), "`{{{{body:{id}}}}}` is offered");
        // A one-body name carries `limit=1` (spec-0148 §8.2); the emitter's
        // own lines aim the body by the selector without it.
        let sel = offers
            .stand_in(NameKind::Body, id)
            .replace(",limit=1]", "]");
        let hits = emitted.iter().filter(|l| l.contains(sel.as_str())).count();
        assert!(
            hits > 0,
            "no emitted line aims `{sel}` (`{{{{body:{id}}}}}`)"
        );
    }
    println!(
        "delvec names over the gallery: {} row(s), {} distinct name(s) written {} time(s), all \
         listed; {} body name(s) offered, {} aimed at by the documents, each expanding to a \
         selector an emitted line aims at it",
        rows.len(),
        used.len(),
        used.values().sum::<usize>(),
        bodies.len(),
        aimed.len()
    );
}

/// **A `score` name is the emitter's own read of its flag or datum** (spec-0145
/// §6, acceptance 11): for every flag and datum the gallery declares, the name's
/// expansion equals the holder and objective of the term the gate reduction
/// builds for it, and the flags and data the gates read appear in the emitted
/// tree under that same expansion.
#[test]
fn every_gallery_score_name_is_the_emitters_own_read() {
    use delvewright_dsl::{CompareOp, StateCompare};
    let built = common::gallery_primary_built();
    let campaign = built.parent().unwrap().join("gallery");
    let prefabs = campaign.with_extension("generator-out");
    let loaded = load_campaign_dir(&campaign).unwrap();
    let c = parse_loaded(&loaded).unwrap();
    let registry = PrefabRegistry::load_dir(&prefabs).unwrap();
    let offers = content::offers(&c, &registry, &loaded.content);
    let scores: Vec<&names::Offer> = offers
        .rows()
        .filter(|r| r.kind == NameKind::Score)
        .collect();
    let flags = delvewright_dsl::produced_flags(&c);
    let data: Vec<&str> = c
        .quests
        .content
        .state
        .iter()
        .map(|d| d.id.as_str())
        .collect();
    let conditions: Vec<&str> = c
        .quests
        .content
        .conditions
        .iter()
        .map(|d| d.id.as_str())
        .collect();
    assert!(!conditions.is_empty(), "the gallery declares conditions");
    assert_eq!(
        scores.len(),
        flags.len() + data.len() + conditions.len(),
        "one `score` row per flag, per datum and per condition (spec-0145 §6)"
    );
    for id in &conditions {
        let t = delvec::compiler::plan::condition_term(&c, id);
        assert_eq!(
            offers.stand_in(NameKind::Score, id),
            format!("{} {}", t.holder(), t.objective),
            "{id}"
        );
    }
    for f in &flags {
        let t = delvec::compiler::plan::flag_term(f, false);
        assert_eq!(
            offers.stand_in(NameKind::Score, f),
            format!("{} {}", t.holder(), t.objective),
            "{f}"
        );
    }
    for d in &data {
        let cmp = StateCompare {
            state: serde_json::from_value(json!(d)).unwrap(),
            op: CompareOp::AtLeast,
            value: 1,
        };
        let t = delvec::compiler::plan::state_terms_of(&c, &[cmp]);
        assert_eq!(
            offers.stand_in(NameKind::Score, d),
            format!("{} {}", t[0].holder(), t[0].objective),
            "{d}"
        );
    }
    let mut tree: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for (rel, path) in walk_files(built) {
        tree.insert(rel, std::fs::read(path).unwrap());
    }
    let authored = Authored::of(&tree);
    let emitted: Vec<&str> = tree
        .iter()
        .filter(|(p, _)| p.starts_with("datapack/") && p.ends_with(".mcfunction"))
        .filter(|(p, _)| authored.file(p).is_none())
        .flat_map(|(_, b)| std::str::from_utf8(b).unwrap().lines())
        .collect();
    let read_by_emitter = |id: &str| {
        let e = offers.stand_in(NameKind::Score, id);
        emitted
            .iter()
            .filter(|l| l.contains(&format!("score {e} ")))
            .count()
    };
    let gated = delvec::compiler::flow::gate_flags(&c);
    let unread: Vec<&String> = gated.iter().filter(|f| read_by_emitter(f) == 0).collect();
    assert!(
        unread.is_empty(),
        "flags the gates read that no emitted line reads by the name's expansion: {unread:?}"
    );
    let flag_hits: usize = flags.iter().map(|f| read_by_emitter(f)).sum();
    let data_hits: usize = data.iter().map(|d| read_by_emitter(d)).sum();
    println!(
        "score names held to the emitter: {} flag(s), {} datum/data, {flag_hits} emitted line(s)          read a flag by its expansion, {data_hits} a datum",
        flags.len(),
        data.len()
    );
    assert!(flag_hits > 0 && data_hits > 0, "binds to emitted reads");
    for (rel, bytes) in &tree {
        if rel.starts_with("datapack/") && rel.ends_with(".mcfunction") {
            assert!(
                !std::str::from_utf8(bytes).unwrap().contains("{{"),
                "{rel} holds a `{{{{`"
            );
        }
    }
}

fn walk_files(dir: &Path) -> Vec<(String, PathBuf)> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(base, &p, out);
            } else {
                let rel = p
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((rel, p));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out
}

/// **`run` at every root kind, for every audience** (spec-0144 acceptance
/// criterion 9): the gallery's documents hold a `run` with no audience, one
/// with a player audience and one with a body audience at each of the
/// twelve effect root kinds, at any nesting depth; and the build ships each
/// of the three lines §9 states, the body one through the selector the
/// emitter aims every body effect with.
#[test]
fn the_gallery_runs_at_every_root_kind_for_every_audience() {
    use delvewright_dsl::{EffectAudience, EffectRootKind, Verb};
    let campaign = common::repo_root().join("gallery");
    let c = parse_loaded(&load_campaign_dir(&campaign).unwrap()).unwrap();
    let mut held: BTreeMap<EffectRootKind, BTreeSet<&'static str>> = BTreeMap::new();
    let mut body_calls: BTreeSet<String> = BTreeSet::new();
    delvewright_dsl::for_each_effect_root(&c, &mut |site, list| {
        for e in list {
            e.visit_deep(&mut |e| {
                let Verb::Run { function, .. } = &e.verb else {
                    return;
                };
                let class = match &e.audience {
                    None => "none",
                    Some(EffectAudience::Party | EffectAudience::Actor) => "players",
                    Some(_) => "bodies",
                };
                if class == "bodies" {
                    body_calls.insert(function.clone());
                }
                held.entry(site.kind()).or_default().insert(class);
            });
        }
    });
    let want: BTreeSet<&str> = ["bodies", "none", "players"].into();
    let short: Vec<String> = EffectRootKind::ALL
        .iter()
        .filter(|k| held.get(k) != Some(&want))
        .map(|k| format!("{k:?}: {:?}", held.get(k)))
        .collect();
    assert!(
        short.is_empty(),
        "root kinds missing an audience: {short:?}"
    );

    let built = common::gallery_primary_built();
    let mut lines: Vec<String> = Vec::new();
    for (rel, path) in walk_files(built) {
        if rel.starts_with("datapack/") && rel.ends_with(".mcfunction") {
            lines.extend(
                std::fs::read_to_string(path)
                    .unwrap()
                    .lines()
                    .map(str::to_string),
            );
        }
    }
    for f in &body_calls {
        let tail = format!(":{f}");
        let n = lines
            .iter()
            .filter(|l| {
                l.starts_with("execute as @e[tag=dw_actor_")
                    && l.contains("] at @s run function ")
                    && l.ends_with(&tail)
            })
            .count();
        assert!(n > 0, "no body-audience line runs `{f}`");
        println!("gallery run: {n} body-audience line(s) run `{f}`");
    }
    println!(
        "gallery run: {} root kind(s), each with a `run` for no audience, players and bodies",
        held.len()
    );
}
