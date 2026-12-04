//! **Every code a check can raise, it lists** (spec-0151 §5), computed from
//! the source for every registered check at once, so a check that raises a
//! code it does not list is red here whether or not a build has ever reached
//! the raise.
//!
//! The bench stops an unlisted raise where it happens, in a build of the test
//! profile; that stop sees only the raises some build reaches. This test reads
//! the two crates' production sources (`common::source_scan`), and for each
//! check of `bench::REGISTRY` walks the calls from its `run` function and
//! collects every code constant written where a code is raised: as a `code:`
//! field, or as the first argument of a call that is not a comparison. What it
//! collects must be among the codes the check lists, or be cut by a row of
//! [`CUT`]: a call through which a callee's codes do not reach the check's
//! sink, stated with why.
//!
//! **What it follows, and what it does not.** A call is followed when its
//! name resolves to exactly one function of the two crates: a free call
//! (`name(…)`) to a free function, a method call (`.name(…)`) to a method,
//! and a path call (`a::name(…)`) to either, when the path's first segment is
//! one of the crates' own modules or types. A name defined twice is not
//! followed, nor a call through a trait object or a function value; the
//! binding line counts the calls it could not resolve. So the walk can miss a
//! raise and never invents one: a row it computes is a call chain that
//! exists in the source.

use crate::common::source_scan;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use delvec::compiler::check::Check;
use delvec::compiler::emit::bench::REGISTRY;

/// **Calls through which a callee's codes do not reach the caller's sink**,
/// `(caller, callee, why)`. Each row is a call the walk resolves, and cutting
/// it removes a code from some check's computed set; the test holds both.
const CUT: &[(&str, &str, &str)] = &[
    (
        "derive_walks",
        "branch_critical_path_linked",
        "`acts::derive_walks` passes over a story world whose path it cannot derive \
         (`let Ok(..) else continue`); `world/exported-paths` derives that path and refuses it",
    ),
    (
        "fixture_keep_out",
        "plan_moves",
        "the relight keeps its fixtures off the NPC walks it can plan \
         (`unwrap_or_default()`); `world/npc-walks` refuses a walk that cannot be planned",
    ),
    (
        "sidecars",
        "parse_sidecars",
        "a document check reads the sidecars `document/l10n` parsed; that check raises \
         their parse refusals",
    ),
    (
        "d_activity",
        "check_activity",
        "`document/activity` prints the binding line alone; `document/validate` raises the \
         activity findings",
    ),
    (
        "e_ledgers",
        "check_activity",
        "the ledger writes the activity binding alone; `document/validate` raises its findings",
    ),
    (
        "e_ledgers",
        "check_acts",
        "the act gate's ledger writes the binding alone; `document/objective-acts` raises \
         its findings",
    ),
    (
        "d_census",
        "checks",
        "`document/census` prints the view-distance binding into a scratch list; \
         `document/validate` raises its findings",
    ),
    (
        "d_promises",
        "press_checks",
        "`document/promises` prints the press binding lines alone; `document/validate` \
         raises the press findings",
    ),
    (
        "offers",
        "readable",
        "the offers are read from the files `readable` admits, its findings dropped; \
         `document/content` raises them",
    ),
    (
        "score_reads",
        "readable",
        "the score reads are read from the files `readable` admits, its findings dropped; \
         `document/content` raises them",
    ),
    (
        "three_facts",
        "read_all",
        "the three facts are the counts of `read_all`, its findings dropped; \
         `document/content` raises them",
    ),
    (
        "to_canonical_string",
        "format_text",
        "`format_text` over serde_json's own output cannot fail, and the call `expect`s it",
    ),
    (
        "emit_music_packtests",
        "scores",
        "the PackTest takes the scores and drops their findings; `build/music` raises them \
         (`music::measure`)",
    ),
    (
        "render_plan",
        "parse_plan",
        "the render plan's own parse refusal is raised under `DW0721`",
    ),
    (
        "prove_showcase",
        "parse_sheet",
        "the showcase's record refusal reaches the build as `ShowcaseRefusal::Record`, which \
         `render_plan` raises under `record_code_at_build`: `DW1010` as itself, every other \
         under `DW0721`",
    ),
    (
        "prove_showcase",
        "selected",
        "as its `parse_sheet`: a camera the record selects wrongly is a \
         `ShowcaseRefusal::Record`, raised under `record_code_at_build`",
    ),
    (
        "render_plan",
        "parse_sheet",
        "the camera sheet's refusal is raised under `record_code_at_build`: `DW1010` as \
         itself, every other under `DW0721`",
    ),
];

/// Calls whose first argument is a code that is compared or counted, never
/// raised.
const NOT_A_RAISE: &[&str] = &[
    "judged", "contains", "eq", "ne", "position", "find", "any", "all", "filter", "insert",
    "remove", "get", "entry",
];

/// One function of the sources.
struct Func {
    name: String,
    method: bool,
    /// The signature, from the name to the body.
    sig: String,
    body: String,
}

/// What the walk reads out of the sources.
struct Source {
    funcs: Vec<Func>,
    by_name: BTreeMap<String, Vec<usize>>,
    /// Code constant name → the codes declared under it.
    consts: BTreeMap<String, BTreeSet<String>>,
    /// The crates' own module and type names: a path call is followed only
    /// through one of them.
    own_roots: BTreeSet<String>,
    /// Check id → its `run` function's name, read from the check declarations.
    runs: BTreeMap<String, String>,
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The identifier ending just before byte `end` of `s` (skipping blanks).
fn ident_before(s: &str, end: usize) -> Option<(usize, &str)> {
    let t = s[..end].trim_end();
    let stop = t.len();
    let start = t
        .char_indices()
        .rev()
        .take_while(|(_, c)| is_ident(*c))
        .last()
        .map(|(i, _)| i)?;
    Some((start, &t[start..stop]))
}

/// The byte offset of the `}` closing the `{` at `open`.
fn close_of(s: &[u8], open: usize) -> usize {
    let mut depth = 0i32;
    for (i, &c) in s.iter().enumerate().skip(open) {
        match c {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return i;
                }
            }
            _ => {}
        }
    }
    s.len() - 1
}

fn read_source(root: &Path) -> Source {
    let mut funcs = Vec::new();
    let mut consts: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut own_roots: BTreeSet<String> = ["crate", "self", "super", "Self", "delvewright_dsl"]
        .into_iter()
        .map(String::from)
        .collect();
    let mut runs = BTreeMap::new();
    for krate in ["crates/delvec/src", "crates/dsl/src"] {
        for (rel, text) in source_scan::production_sources(&root.join(krate)) {
            for seg in rel.trim_end_matches(".rs").split('/') {
                own_roots.insert(seg.to_string());
            }
            read_consts(&text, &mut consts);
            read_checks(&text, &mut runs);
            let code = source_scan::code_only(&text);
            read_types(&code, &mut own_roots);
            read_funcs(&code, &mut funcs);
        }
    }
    let mut by_name: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, f) in funcs.iter().enumerate() {
        by_name.entry(f.name.clone()).or_default().push(i);
    }
    Source {
        funcs,
        by_name,
        consts,
        own_roots,
        runs,
    }
}

/// `const NAME: … = DwCode::new("DWnnnn", …)` and `const NAME: &str =
/// bare("DWnnnn", …)`, read from the text with its strings.
fn read_consts(text: &str, consts: &mut BTreeMap<String, BTreeSet<String>>) {
    let mut rest = text;
    while let Some(at) = rest.find("const ") {
        let after = &rest[at + 6..];
        rest = after;
        let name: String = after.chars().take_while(|c| is_ident(*c)).collect();
        if name.is_empty()
            || !name
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        {
            continue;
        }
        let Some(end) = after.find(';') else { continue };
        let decl = &after[..end];
        if !(decl.contains("DwCode::new(") || decl.contains("bare(")) {
            continue;
        }
        if let Some(q) = decl.find("\"DW") {
            let code = &decl[q + 1..q + 7];
            if code[2..].chars().all(|c| c.is_ascii_digit()) {
                consts.entry(name).or_default().insert(code.to_string());
            }
        }
    }
}

/// Each `…check!(NAME, "id", run, [...])` and `static NAME: Check = Check {
/// id: "id", …, run: run }`: the check's id and its run function's name.
fn read_checks(text: &str, runs: &mut BTreeMap<String, String>) {
    let mut rest = text;
    while let Some(at) = rest.find("check!(") {
        let args = &rest[at + 7..];
        rest = args;
        let parts: Vec<&str> = args.splitn(4, ',').map(str::trim).collect();
        if parts.len() < 3 || !parts[1].starts_with('"') {
            continue;
        }
        let id = parts[1].trim_matches('"').to_string();
        let run = parts[2].rsplit("::").next().unwrap_or("").to_string();
        runs.insert(id, run);
    }
    let mut rest = text;
    while let Some(at) = rest.find(": Check = Check {") {
        let body = &rest[at..];
        rest = &body[1..];
        let end = body.find("};").unwrap_or(body.len());
        let body = &body[..end];
        let field = |f: &str| {
            body.find(&format!("{f}:")).map(|i| {
                body[i + f.len() + 1..]
                    .trim_start()
                    .split([',', '\n'])
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_string()
            })
        };
        if let (Some(id), Some(run)) = (field("id"), field("run"))
            && id.starts_with('"')
        {
            runs.insert(
                id.trim_matches('"').to_string(),
                run.rsplit("::").next().unwrap_or("").to_string(),
            );
        }
    }
}

/// The names of the types the crates define.
fn read_types(code: &str, own: &mut BTreeSet<String>) {
    for kw in ["struct ", "enum ", "trait ", "type ", "union "] {
        let mut rest = code;
        while let Some(at) = rest.find(kw) {
            let before_ok = at == 0 || !is_ident(rest[..at].chars().next_back().unwrap());
            let after = &rest[at + kw.len()..];
            rest = after;
            if before_ok {
                let name: String = after.chars().take_while(|c| is_ident(*c)).collect();
                if name.starts_with(|c: char| c.is_ascii_uppercase()) {
                    own.insert(name);
                }
            }
        }
    }
}

/// Every `fn` with a body: its name, whether it takes `self`, its body.
fn read_funcs(code: &str, funcs: &mut Vec<Func>) {
    let bytes = code.as_bytes();
    let mut from = 0;
    while let Some(off) = code[from..].find("fn ") {
        let at = from + off;
        from = at + 3;
        if at > 0 && is_ident(code[..at].chars().next_back().unwrap()) {
            continue;
        }
        let name: String = code[at + 3..]
            .chars()
            .take_while(|c| is_ident(*c))
            .collect();
        if name.is_empty() {
            continue;
        }
        let Some(p) = code[at..].find('(').map(|i| at + i) else {
            continue;
        };
        let params = code[p + 1..].trim_start();
        let method = takes_self(params);
        // The body: the first `{` before a `;` that ends a declaration.
        let mut depth = 0i32;
        let mut open = None;
        for (i, &c) in bytes.iter().enumerate().skip(p) {
            match c {
                b'(' | b'[' | b'<' => depth += 1,
                b')' | b']' | b'>' => depth -= 1,
                b';' if depth <= 0 => break,
                b'{' if depth <= 0 => {
                    open = Some(i);
                    break;
                }
                _ => {}
            }
        }
        let Some(open) = open else { continue };
        let close = close_of(bytes, open);
        funcs.push(Func {
            name,
            method,
            sig: code[at..open].to_string(),
            body: code[open..=close].to_string(),
        });
    }
}

/// Whether a parameter list (after its `(`) opens with a receiver: `self`,
/// `mut self`, `&self`, `&mut self`, `&'a self`, `&'a mut self`.
fn takes_self(params: &str) -> bool {
    let mut p = params.trim_start();
    if let Some(r) = p.strip_prefix('&') {
        p = r.trim_start();
        if let Some(r) = p.strip_prefix('\'') {
            p = r.trim_start_matches(is_ident).trim_start();
        }
    }
    if let Some(r) = p.strip_prefix("mut ") {
        p = r.trim_start();
    }
    p.strip_prefix("self")
        .is_some_and(|r| !r.starts_with(is_ident))
}

/// A call in a body.
enum Call<'a> {
    Free(&'a str),
    Method(&'a str),
    /// The path's first segment, and the name called.
    Path(&'a str, &'a str),
}

fn calls(body: &str) -> Vec<Call<'_>> {
    let b = body.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if !(is_ident(b[i] as char)) || (i > 0 && is_ident(b[i - 1] as char)) {
            i += 1;
            continue;
        }
        let start = i;
        while i < b.len() && is_ident(b[i] as char) {
            i += 1;
        }
        let name = &body[start..i];
        let mut j = i;
        if body[j..].starts_with("::<") {
            let mut d = 0;
            while j < b.len() {
                match b[j] {
                    b'<' => d += 1,
                    b'>' => {
                        d -= 1;
                        if d == 0 {
                            j += 1;
                            break;
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
        }
        while j < b.len() && (b[j] == b' ' || b[j] == b'\n') {
            j += 1;
        }
        if j >= b.len() || b[j] != b'(' || name.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        let before = body[..start].trim_end();
        if before.ends_with("fn") && before[..before.len() - 2].ends_with(|c: char| !is_ident(c)) {
            continue;
        }
        if before.ends_with('.') {
            out.push(Call::Method(name));
        } else if before.ends_with("::") {
            // Walk the path back to its first segment.
            let mut end = before.len() - 2;
            let mut first = "";
            while let Some((s, seg)) = ident_before(body, end) {
                first = seg;
                let pre = body[..s].trim_end();
                if pre.ends_with("::") {
                    end = pre.len() - 2;
                } else {
                    break;
                }
            }
            out.push(Call::Path(first, name));
        } else {
            out.push(Call::Free(name));
        }
    }
    out
}

/// The codes raised in `body`: a code constant as a `code:` field or as the
/// first argument of a call that is not a comparison.
fn raised(body: &str, consts: &BTreeMap<String, BTreeSet<String>>) -> BTreeSet<String> {
    let b = body.as_bytes();
    let mut out = BTreeSet::new();
    let mut i = 0;
    while i < b.len() {
        if !(is_ident(b[i] as char)) || (i > 0 && is_ident(b[i - 1] as char)) {
            i += 1;
            continue;
        }
        let start = i;
        while i < b.len() && is_ident(b[i] as char) {
            i += 1;
        }
        let name = &body[start..i];
        let Some(codes) = consts.get(name) else {
            continue;
        };
        // Strip the path the constant is named through, and a borrow.
        let mut s = start;
        loop {
            let pre = body[..s].trim_end();
            if let Some(p) = pre.strip_suffix("::") {
                match ident_before(body, p.len()) {
                    Some((q, _)) => s = q,
                    None => break,
                }
            } else {
                break;
            }
        }
        let pre = body[..s].trim_end().trim_end_matches('&').trim_end();
        let raise = if pre.ends_with("code:") || pre.ends_with("code :") {
            true
        } else if let Some(p) = pre.strip_suffix('(') {
            let p = p.trim_end();
            if p.ends_with('!') {
                false
            } else {
                match ident_before(body, p.len()) {
                    Some((_, f)) => !NOT_A_RAISE.contains(&f),
                    None => true,
                }
            }
        } else {
            false
        };
        if raise {
            out.extend(codes.iter().cloned());
        }
    }
    out
}

/// The walk's graph: each function's raised codes and resolved callees.
struct Graph {
    raised: Vec<BTreeSet<String>>,
    callees: Vec<BTreeSet<usize>>,
    resolved: usize,
    unresolved: usize,
}

fn graph(src: &Source) -> Graph {
    let mut g = Graph {
        raised: Vec::new(),
        callees: Vec::new(),
        resolved: 0,
        unresolved: 0,
    };
    for f in &src.funcs {
        g.raised.push(raised(&f.body, &src.consts));
        let mut to = BTreeSet::new();
        for c in calls(&f.body) {
            let (name, want): (&str, Option<bool>) = match c {
                Call::Free(n) => {
                    // A local binding or a parameter of the same name is a
                    // closure or a function value, not the function.
                    if binds(&f.body, n) || binds(&f.sig, n) {
                        continue;
                    }
                    (n, Some(false))
                }
                Call::Method(n) => (n, Some(true)),
                Call::Path(root, n) => {
                    if !src.own_roots.contains(root) {
                        continue;
                    }
                    (n, None)
                }
            };
            let Some(defs) = src.by_name.get(name) else {
                continue;
            };
            let matching: Vec<usize> = defs
                .iter()
                .copied()
                .filter(|&d| want.is_none_or(|m| src.funcs[d].method == m))
                .collect();
            if matching.len() == 1 && defs.len() == 1 {
                to.insert(matching[0]);
                g.resolved += 1;
            } else if !matching.is_empty() {
                g.unresolved += 1;
            }
        }
        g.callees.push(to);
    }
    g
}

/// The shortest chain of calls from `run` to a function that raises `code`,
/// by name, with the cuts in `cut` not taken.
fn chain(src: &Source, g: &Graph, run: usize, code: &str, cut: &[(&str, &str, &str)]) -> String {
    let mut prev: BTreeMap<usize, Option<usize>> = BTreeMap::from([(run, None)]);
    let mut queue = std::collections::VecDeque::from([run]);
    while let Some(f) = queue.pop_front() {
        if g.raised[f].contains(code) {
            let mut names = vec![src.funcs[f].name.clone()];
            let mut at = prev[&f];
            while let Some(p) = at {
                names.push(src.funcs[p].name.clone());
                at = prev[&p];
            }
            names.reverse();
            return names.join(" > ");
        }
        for &t in &g.callees[f] {
            let cut_here = cut
                .iter()
                .any(|(a, b, _)| *a == src.funcs[f].name && *b == src.funcs[t].name);
            if !cut_here && !prev.contains_key(&t) {
                prev.insert(t, Some(f));
                queue.push_back(t);
            }
        }
    }
    String::new()
}

/// Whether `text` binds `name` itself: `let name`, `let mut name`, a
/// parameter `name:`, or a closure parameter `|name|` / `|name,`.
fn binds(text: &str, name: &str) -> bool {
    let mut from = 0;
    while let Some(off) = text[from..].find(name) {
        let at = from + off;
        from = at + name.len();
        let before_ok = at == 0 || !is_ident(text[..at].chars().next_back().unwrap());
        let after = &text[at + name.len()..];
        if !before_ok || after.starts_with(is_ident) {
            continue;
        }
        let pre = text[..at].trim_end();
        let post = after.trim_start();
        if pre.ends_with("let") || pre.ends_with("let mut") {
            return true;
        }
        if post.starts_with(':') && !post.starts_with("::") {
            return true;
        }
        if (pre.ends_with('|') || pre.ends_with(','))
            && (post.starts_with('|') || post.starts_with(','))
        {
            return true;
        }
    }
    false
}

/// The codes the walk from `run` reaches, with the cuts in `cut` not taken.
fn reached(src: &Source, g: &Graph, run: usize, cut: &[(&str, &str, &str)]) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut stack = vec![run];
    let mut codes = BTreeSet::new();
    while let Some(f) = stack.pop() {
        if !seen.insert(f) {
            continue;
        }
        codes.extend(g.raised[f].iter().cloned());
        for &t in &g.callees[f] {
            let cut_here = cut
                .iter()
                .any(|(a, b, _)| *a == src.funcs[f].name && *b == src.funcs[t].name);
            if !cut_here {
                stack.push(t);
            }
        }
    }
    codes
}

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn run_of(src: &Source, c: &Check) -> usize {
    let name = src
        .runs
        .get(c.id)
        .unwrap_or_else(|| panic!("no declaration of the check `{}` is read", c.id));
    let defs = src.by_name.get(name).cloned().unwrap_or_default();
    assert_eq!(
        defs.len(),
        1,
        "the check `{}` runs `{name}`, defined {} time(s) in the sources",
        c.id,
        defs.len()
    );
    defs[0]
}

/// For every registered check, the codes it can raise and does not list.
fn unlisted(
    src: &Source,
    g: &Graph,
    cut: &[(&str, &str, &str)],
) -> BTreeMap<&'static str, BTreeSet<String>> {
    let mut out = BTreeMap::new();
    for c in REGISTRY {
        let listed: BTreeSet<String> = c.codes.iter().map(|s| s.to_string()).collect();
        let extra: BTreeSet<String> = reached(src, g, run_of(src, c), cut)
            .difference(&listed)
            .cloned()
            .collect();
        if !extra.is_empty() {
            out.insert(c.id, extra);
        }
    }
    out
}

#[test]
fn every_code_a_check_can_raise_it_lists() {
    let src = read_source(&root());
    let g = graph(&src);
    // The checks read out of the sources are the bench's, both ways.
    let declared: BTreeSet<&str> = src.runs.keys().map(String::as_str).collect();
    let registered: BTreeSet<&str> = REGISTRY.iter().map(|c| c.id).collect();
    assert_eq!(
        declared, registered,
        "the check declarations read from the sources (left) are not the bench's registry (right)"
    );
    let found = unlisted(&src, &g, CUT);
    let reached_total: usize = REGISTRY
        .iter()
        .map(|c| reached(&src, &g, run_of(&src, c), CUT).len())
        .sum();
    eprintln!(
        "raise binding: {} check(s) of {} registered walked; {} function(s) read, {} code \
         constant name(s); {} call(s) resolved, {} not (a name defined more than once); {} \
         code(s) reached over all checks; {} cut(s); {} check(s) raise a code they do not list",
        REGISTRY.len(),
        registered.len(),
        src.funcs.len(),
        src.consts.len(),
        g.resolved,
        g.unresolved,
        reached_total,
        CUT.len(),
        found.len()
    );
    assert!(!src.funcs.is_empty() && !src.consts.is_empty() && reached_total > 0);
    let report: Vec<String> = found
        .iter()
        .flat_map(|(id, codes)| {
            let check = REGISTRY
                .iter()
                .find(|c| c.id == *id)
                .expect("a registered check");
            let run = run_of(&src, check);
            codes
                .iter()
                .map(|code| format!("{id} {code}: {}", chain(&src, &g, run, code, CUT)))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        found.is_empty(),
        "{} check(s) can raise a code they do not list (list it, or cut the call that does not \
         carry it, with why):\n{}",
        found.len(),
        report.join("\n")
    );
    // Every cut is a call the walk takes, and cutting it is what keeps some
    // check's set to its list.
    for (i, row) in CUT.iter().enumerate() {
        let (a, b, why) = row;
        assert!(!why.trim().is_empty(), "the cut `{a}` > `{b}` says no why");
        let resolved = src
            .by_name
            .get(*a)
            .into_iter()
            .flatten()
            .any(|&f| g.callees[f].iter().any(|&t| src.funcs[t].name == *b));
        assert!(
            resolved,
            "the cut `{a}` > `{b}` is no call the walk resolves"
        );
        let without: Vec<(&str, &str, &str)> = CUT
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, r)| *r)
            .collect();
        assert!(
            !unlisted(&src, &g, &without).is_empty(),
            "the cut `{a}` > `{b}` keeps no code from any check: it is stale"
        );
    }
}

/// The walk is not vacuous: a check's list with one computed code taken out
/// is red, naming that check and that code.
#[test]
fn a_code_taken_off_a_list_is_found() {
    let src = read_source(&root());
    let g = graph(&src);
    let (check, code) = REGISTRY
        .iter()
        .find_map(|c| {
            let codes = reached(&src, &g, run_of(&src, c), CUT);
            codes
                .into_iter()
                .find(|k| c.codes.contains(&k.as_str()))
                .map(|k| (*c, k))
        })
        .expect("a check whose computed set meets its list");
    let listed: BTreeSet<String> = check
        .codes
        .iter()
        .filter(|k| **k != code)
        .map(|s| s.to_string())
        .collect();
    let extra: BTreeSet<String> = reached(&src, &g, run_of(&src, check), CUT)
        .difference(&listed)
        .cloned()
        .collect();
    assert!(
        extra.contains(&code),
        "`{}` without `{code}`: {extra:?}",
        check.id
    );
}
