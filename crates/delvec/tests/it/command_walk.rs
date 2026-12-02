//! One walk of the pinned command tree, over the gallery's emitted tree
//! (spec-0144 §5.1, §5.3).
//!
//! * **The agreement.** Every line of every vanilla function the gallery's
//!   primary ships is asked of the emitter's check (the finished tree's
//!   validation, `emit::validate_emitted`) and of the walk
//!   (`CommandTree::parse_line`) and of the authored check
//!   (`authored::function::Judge::line`, whose `DW1147` is its validity); a line
//!   any two answer differently is red. The corpus is the gallery's whole
//!   emitted tree and the gallery's authored functions (`gallery/content/
//!   function/`, as shipped, each name expanded) together. The counts are
//!   printed, and the authored side binds to more than zero functions.
//! * **The two kinds of finished-tree check.** On the gallery's build every
//!   authored file the content ledger names is withheld from each emission
//!   check and read by each game check, and a self-call planted in an
//!   authored function is refused by the command chain's check (`DW0984`).
//! * **The prefixes.** Every objective, tag and team an emitted line of the
//!   gallery names carries the prefix the emitter writes it under
//!   (`compiler::reserved`), so the prefix half of the engine's names and the
//!   emitted half agree; and every top-level `custom_data` key an emitted stack
//!   carries carries the engine's prefix (`reserved::CUSTOM_DATA_PREFIX`).

use crate::common;

use std::collections::BTreeMap;
use std::path::Path;

use delvec::compiler::authored::function::{Judge, OwnResources};
use delvec::compiler::chain;
use delvec::compiler::commands::CommandTree;
use delvec::compiler::emit::{BuildOutput, validate_emitted};
use delvec::compiler::finished::{self, Authored, Kind};
use delvec::compiler::reserved::{Reserved, reserved};

/// Holds nothing: validity reads no resource.
struct NoOwn;
impl OwnResources for NoOwn {
    fn holds(&self, _: &str, _: &str) -> bool {
        false
    }
}

/// Whether the authored check finds the line valid: it raises no `DW1147`.
fn authored_valid(tree: &CommandTree, line: &str) -> bool {
    let reserved = Reserved::default();
    let judge = Judge {
        ns: "gallery",
        own: &NoOwn,
        reserved: &reserved,
        scope: None,
    };
    !judge
        .line(tree, line)
        .0
        .iter()
        .any(|f| f.code.id() == "DW1147")
}

/// The functions under `gallery/content/function/`, by campaign-relative path.
fn content_functions() -> Vec<String> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for e in rd {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(base, &p, out);
            } else if p.extension().is_some_and(|x| x == "mcfunction") {
                out.push(
                    p.strip_prefix(base)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/"),
                );
            }
        }
    }
    let gallery = common::repo_root().join("gallery");
    let mut out = Vec::new();
    walk(&gallery, &gallery.join("content/function"), &mut out);
    out.sort();
    out
}

/// The gallery's authored functions as the build shipped them (each name
/// replaced by its expansion), by their authored file, read off the content
/// ledger; every file under `gallery/content/function/` is one of them.
fn authored_functions(out: &BuildOutput) -> BTreeMap<String, String> {
    let authored = Authored::of(out);
    let shipped: BTreeMap<String, String> = out
        .iter()
        .filter(|(p, _)| p.ends_with(".mcfunction"))
        .filter_map(|(p, b)| {
            let file = authored.file(p)?;
            Some((file.to_string(), String::from_utf8(b.clone()).unwrap()))
        })
        .collect();
    assert_eq!(
        shipped.keys().cloned().collect::<Vec<_>>(),
        content_functions(),
        "the ledger names every function the gallery's content holds as shipped"
    );
    shipped
}

/// The gallery's primary, built once per run.
fn gallery() -> &'static Path {
    common::gallery_primary_built()
}

/// Every file of the built tree, by its path inside it.
fn tree_of(dir: &Path) -> BuildOutput {
    fn walk(base: &Path, dir: &Path, out: &mut BuildOutput) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                let rel = path
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, std::fs::read(&path).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

#[test]
fn the_emitters_check_and_the_walk_agree_on_every_gallery_line() {
    let out = tree_of(gallery());
    let tree = CommandTree::pinned();
    let refused_by_emitter: Vec<String> = validate_emitted(&out, tree)
        .into_iter()
        .map(|e| e.line)
        .collect();
    let (mut lines, mut parsed, mut ambiguous, mut functions) = (0usize, 0usize, 0usize, 0usize);
    let mut disagree = Vec::new();
    for (path, bytes) in &out {
        // The PackTest suite and the trial packs are not vanilla functions:
        // the emitter's check exempts both, and a trial pack is walked by its
        // own stand-ins (`trial::pack::walk`, `trial_pack.rs`).
        if !path.ends_with(".mcfunction")
            || path.starts_with("packtest-datapack/")
            || path.starts_with(&format!("{}/", delvec::compiler::trial::pack::TRIALS))
        {
            continue;
        }
        functions += 1;
        for line in std::str::from_utf8(bytes).unwrap().lines() {
            lines += 1;
            let walk = tree.parse_line(line);
            let emitter_ok = !refused_by_emitter.iter().any(|l| l == line);
            if walk.is_ok() != emitter_ok || authored_valid(tree, line) != emitter_ok {
                disagree.push(format!("{path}: {line}"));
            }
            if let Ok(p) = walk {
                parsed += usize::from(!p.is_empty());
                ambiguous += usize::from(p.len() > 1);
            }
        }
    }
    // The authored side: each line of the gallery's own functions, asked of
    // the emitter's check (`validate_line`, what `validate_emitted` runs) and
    // of the authored check.
    let (mut authored_lines, mut authored_fns) = (0usize, 0usize);
    for (path, body) in authored_functions(&out) {
        authored_fns += 1;
        for line in body.lines() {
            authored_lines += 1;
            let emitter_ok = tree.validate_line(line).is_ok();
            if authored_valid(tree, line) != emitter_ok
                || tree.parse_line(line).is_ok() != emitter_ok
            {
                disagree.push(format!("gallery/{path}: {line}"));
            }
        }
    }
    println!(
        "command walk agreement: {lines} line(s) of {functions} emitted function(s) asked of \
         the emitter's check, of the walk and of the authored check, {parsed} with a parse \
         ({ambiguous} with more than one), {} refused by both, {} answered differently; \
         authored lines: {authored_lines} of {authored_fns} gallery function(s)",
        refused_by_emitter.len(),
        disagree.len()
    );
    assert!(
        functions > 0 && lines > 0,
        "the corpus binds to the gallery"
    );
    assert!(
        authored_fns > 0 && authored_lines > 0,
        "the authored side binds to the gallery's own functions"
    );
    assert!(disagree.is_empty(), "{disagree:#?}");
    assert!(refused_by_emitter.is_empty(), "{refused_by_emitter:#?}");
}

/// spec-0144 §2: on the gallery's build, each authored file the content ledger
/// names is withheld from every emission check and read by every game check;
/// an answered check reads it to resolve against and judges it not. A self-call
/// planted in a shipped authored function is refused by the command chain's
/// check (`DW0984`), a game check.
#[test]
fn an_authored_gallery_function_is_withheld_from_emission_checks_and_judged_by_game_checks() {
    let mut out = tree_of(gallery());
    let authored = Authored::of(&out);
    let functions = authored_functions(&out).len();
    let paths: Vec<String> = out
        .keys()
        .filter(|p| authored.file(p).is_some())
        .cloned()
        .collect();
    assert_eq!(paths.len(), authored.len(), "every ledger row ships");
    assert!(functions > 0, "the gallery ships an authored function");
    let (mut withheld, mut read) = (0usize, 0usize);
    for check in finished::CHECKS {
        let seen: Vec<bool> = finished::over(check, &mut out, &authored, |t| {
            paths.iter().map(|p| t.contains_key(p)).collect()
        });
        for (p, present) in paths.iter().zip(&seen) {
            assert_eq!(
                *present,
                check.kind != Kind::Emission,
                "`{}` ({}) sees `{p}`",
                check.name,
                check.kind.word()
            );
            assert_eq!(
                check.judges(&authored, p),
                check.kind == Kind::Game,
                "`{}` ({}) judges `{p}`",
                check.name,
                check.kind.word()
            );
        }
        if check.kind == Kind::Emission {
            withheld += 1;
        } else if check.kind == Kind::Game {
            read += 1;
        }
    }
    assert!(withheld > 0 && read > 0, "both kinds of check run");
    // The command tree's check is answered by `DW1147` and does not judge an
    // authored line; the command chain (`DW0984`) is a game check and does.
    assert!(
        !finished::COMMAND_TREE.judges(&authored, &paths[0])
            && finished::CHAIN.judges(&authored, &paths[0]),
        "the command tree is answered, the chain is a game check"
    );
    assert!(
        chain::check(&out, &authored).is_ok(),
        "the gallery's build is under the chain limit"
    );
    let planted = "datapack/data/gallery/function/count/bow.mcfunction".to_string();
    assert!(authored.file(&planted).is_some(), "`count/bow` is authored");
    out.get_mut(&planted)
        .unwrap()
        .extend_from_slice(b"function gallery:count/bow\n");
    let err = chain::check(&out, &authored)
        .expect_err("a self-call planted in an authored function is a chain past the limit");
    assert_eq!(err.code, "DW0984", "{}", err.message);
    println!(
        "finished-tree kinds on the gallery: {} authored file(s), {functions} function(s); \
         withheld from {withheld} emission check(s), read by {read} game check(s), of {} \
         check(s); a self-call planted in `{planted}` refused by the command chain's check",
        paths.len(),
        finished::CHECKS.len()
    );
}

#[test]
fn every_objective_tag_and_team_the_gallery_emits_carries_its_prefix() {
    let out = tree_of(gallery());
    let r = reserved(&out);
    let counts: Vec<String> = r
        .emitted()
        .iter()
        .map(|(k, names)| format!("{} {}", k.name(), names.len()))
        .collect();
    println!(
        "engine names the gallery's emitted lines name: {}",
        counts.join(", ")
    );
    for kind in ["objective", "tag", "team"] {
        assert!(
            r.emitted().keys().any(|k| k.name() == kind),
            "the gallery names at least one {kind}"
        );
    }
    let unprefixed = r.unprefixed();
    assert!(unprefixed.is_empty(), "{unprefixed:?}");
}

/// The top-level keys of every `custom_data` compound in `text`: the command
/// and NBT spelling (`custom_data={k:…}`, `"minecraft:custom_data":{…}`) and
/// the loot-table spelling (`"minecraft:custom_data": {…}`).
fn custom_data_keys(text: &str) -> Vec<String> {
    let mut keys = Vec::new();
    for (at, _) in text.match_indices("custom_data") {
        let rest = &text[at + "custom_data".len()..];
        let rest = rest.trim_start_matches('"').trim_start();
        let Some(rest) = rest.strip_prefix(['=', ':']) else {
            continue;
        };
        let Some(body) = rest.trim_start().strip_prefix('{') else {
            continue;
        };
        let (mut depth, mut quote, mut key, mut in_key) = (0i32, None::<char>, String::new(), true);
        for ch in body.chars() {
            if let Some(q) = quote {
                if ch == q {
                    quote = None;
                } else if in_key && depth == 0 {
                    key.push(ch);
                }
                continue;
            }
            match ch {
                '"' | '\'' => quote = Some(ch),
                '{' | '[' => depth += 1,
                '}' | ']' if depth == 0 => break,
                '}' | ']' => depth -= 1,
                ':' if depth == 0 && in_key => {
                    keys.push(key.trim().to_string());
                    key.clear();
                    in_key = false;
                }
                ',' if depth == 0 => in_key = true,
                c if in_key && depth == 0 => key.push(c),
                _ => {}
            }
        }
    }
    keys
}

#[test]
fn every_custom_data_key_the_gallery_emits_carries_the_engines_prefix() {
    let out = tree_of(gallery());
    let mut keys: BTreeMap<String, usize> = BTreeMap::new();
    for (path, bytes) in &out {
        if !(path.ends_with(".mcfunction") || path.ends_with(".json"))
            || !path.starts_with("datapack/")
        {
            continue;
        }
        let Ok(text) = std::str::from_utf8(bytes) else {
            continue;
        };
        for k in custom_data_keys(text) {
            *keys.entry(k).or_default() += 1;
        }
    }
    // The keys the gallery's own documents write in a stack's `components`
    // are the author's, merged into the same compound; every other key the
    // player tree carries is the engine's mark.
    let mut authored: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for entry in std::fs::read_dir(common::repo_root().join("gallery")).unwrap() {
        let p = entry.unwrap().path();
        if p.extension().is_some_and(|x| x == "json") {
            authored.extend(custom_data_keys(&std::fs::read_to_string(&p).unwrap()));
        }
    }
    let engines: Vec<&String> = keys.keys().filter(|k| !authored.contains(*k)).collect();
    println!(
        "custom_data keys the gallery's player tree writes: {} distinct, {} site(s); the \
         engine's: {engines:?}; the author's: {authored:?}",
        keys.len(),
        keys.values().sum::<usize>(),
    );
    assert!(
        !engines.is_empty(),
        "the gallery's stacks carry the engine's mark"
    );
    let stray: Vec<&&String> = engines
        .iter()
        .filter(|k| !delvec::compiler::reserved::custom_data_key_is_engines(k))
        .collect();
    assert!(stray.is_empty(), "{stray:?}");
    let shadowing: Vec<&String> = authored
        .iter()
        .filter(|k| delvec::compiler::reserved::custom_data_key_is_engines(k))
        .collect();
    assert!(
        shadowing.is_empty(),
        "an authored key under the prefix: {shadowing:?}"
    );
}

#[test]
fn the_custom_data_reader_reads_each_spelling() {
    assert_eq!(
        custom_data_keys("give @s minecraft:paper[custom_data={dw_collect:\"q/a\",\"page\":3}]"),
        ["dw_collect", "page"]
    );
    assert_eq!(
        custom_data_keys("{\"minecraft:custom_data\": {\"dw_mark\": {\"a\": 1}, \"b\": 2}}"),
        ["dw_mark", "b"]
    );
}

/// **U2** (spec-0144 §12): the two characters `{{` stand in no file of the
/// gallery's emitted tree, so no grammar the engine writes for the pinned game
/// needs them, and a name opening there is never something the game would
/// have read. Counted over every text file of the build the game reads, by
/// datapack. `validation/` is the engine's own record for its readers and no
/// game's: `validation/conditions.json` quotes each authored clause as the
/// author wrote it, names and all (spec-0145 §10), and its count is printed.
#[test]
fn the_gallerys_emitted_tree_holds_no_double_brace() {
    let out = tree_of(gallery());
    let (mut files, mut holding) = (0usize, BTreeMap::<String, usize>::new());
    let mut recorded = BTreeMap::<String, usize>::new();
    for (path, bytes) in &out {
        let Ok(text) = std::str::from_utf8(bytes) else {
            continue;
        };
        if path.starts_with("validation/") {
            let n = text.matches("{{").count();
            if n > 0 {
                recorded.insert(path.clone(), n);
            }
            continue;
        }
        files += 1;
        let n = text.matches("{{").count();
        if n > 0 {
            *holding
                .entry(path.split('/').next().unwrap_or("").to_string())
                .or_default() += n;
            println!("`{{{{` in {path}: {n}");
        }
    }
    println!(
        "U2: {files} text file(s) of the gallery's build searched for `{{{{`; occurrences by \
         top-level directory: {holding:?}"
    );
    println!("`{{{{` quoted in the engine's records, not searched: {recorded:?}");
    assert!(files > 0, "the search binds to the gallery's build");
    assert!(holding.is_empty(), "{holding:?}");
}
