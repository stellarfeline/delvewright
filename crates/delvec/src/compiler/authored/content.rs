//! **A campaign's `content/` directory** (spec-0144 §1–§4, §11): the game's own
//! resources a campaign writes, read, judged and shipped.
//!
//! - A file sits at `content/<kind>/<path>.<ext>` and ships at
//!   `datapack/data/<ns>/<kind>/<path>.<ext>`, `<ns>` the campaign's namespace
//!   ([`crate::compiler::plan::namespace_of`]); the namespace is not a
//!   directory of `content/`, so no file overrides one of the game's or another
//!   pack's.
//! - **Every file under `content/` is shipped or refused** (`DW1145`): there is
//!   no ignore list. The loader ([`read_dir`]) holds every file as its
//!   campaign-relative path to its bytes, and every file is a manifest input
//!   under that path; a symbolic link, a non-file and a name that is not UTF-8
//!   are held as refusals for validation to raise.
//! - A path is the game's: each segment of `<kind>/<path>` drawn from `a-z`,
//!   `0-9`, `_`, `-`, `.` ([`path_char`]); a file is UTF-8 with no byte-order
//!   mark and no carriage return; nothing is normalised. Files are processed in
//!   ascending order of their path bytes.
//! - The kinds this step admits are [`KINDS`]: `function`, `advancement`,
//!   `predicate`, `enchantment`, and the tags of functions, items, blocks,
//!   entity types and enchantments; a JSON kind is judged by
//!   [`super::resources`].
//! - A function ships as its bytes with each name replaced by its expansion
//!   ([`super::names`]); a JSON resource ships as its bytes with each `own`
//!   name replaced, never re-serialised.
//!
//! [`check`] is the validation half; [`ship`] runs after emission and before
//! the checks over the finished tree, writes the files, refuses a path the
//! emitter also writes and a store an emitted line names (`DW1150`), and writes
//! the ledger `validation/content.json` with the binding line.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use delvewright_dsl::{Campaign, Diagnostic, DwCode, QuestEffect, Verb, for_each_effect_root};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::function::{Counts, Judge, OwnResources};
use super::names::{self, NameKind, Offers};
use super::{
    DW_AUTHORED_ENGINE_STATE, DW_AUTHORED_ID_UNKNOWN, DW_CONTENT_FILE_UNSHIPPABLE,
    DW_NAME_UNRESOLVED,
};
use crate::compiler::commands::CommandTree;
use crate::compiler::emit::BuildOutput;
use crate::compiler::plan::Plan;
use crate::compiler::registry::PrefabRegistry;
use crate::compiler::reserved::Reserved;

/// The directory under a campaign that holds its content.
pub const DIR: &str = "content";

/// The stage a content diagnostic names.
pub const STAGE: &str = "content";

/// The ledger's path in the build tree.
pub const LEDGER: &str = "validation/content.json";

/// A kind of resource `content/` holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct Kind {
    /// The directory under `content/` (and under `data/<ns>/`).
    pub dir: &'static str,
    /// The file extension, without the dot.
    pub ext: &'static str,
    /// Whether the kind is JSON (only `own` names resolve in it).
    pub json: bool,
}

/// **The kinds this step admits** (spec-0144 §3): the kinds something
/// admitted can invoke. Every other directory is `DW1145`.
pub const KINDS: &[Kind] = &[
    Kind {
        dir: "advancement",
        ext: "json",
        json: true,
    },
    Kind {
        dir: "enchantment",
        ext: "json",
        json: true,
    },
    Kind {
        dir: "function",
        ext: "mcfunction",
        json: false,
    },
    Kind {
        dir: "predicate",
        ext: "json",
        json: true,
    },
    Kind {
        dir: "tags/block",
        ext: "json",
        json: true,
    },
    Kind {
        dir: "tags/enchantment",
        ext: "json",
        json: true,
    },
    Kind {
        dir: "tags/entity_type",
        ext: "json",
        json: true,
    },
    Kind {
        dir: "tags/function",
        ext: "json",
        json: true,
    },
    Kind {
        dir: "tags/item",
        ext: "json",
        json: true,
    },
];

/// A file the copy cannot hold, held by the loader for validation to refuse.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Unheld {
    /// A symbolic link.
    Link,
    /// Neither a file nor a directory.
    NotAFile,
    /// A name that is not UTF-8.
    NotUtf8Name,
}

/// One entry a directory listing yields, for [`collect`].
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Entry {
    /// A file and its bytes.
    File(Vec<u8>),
    /// Something the copy cannot hold.
    Unheld(Unheld),
}

/// **A campaign's `content/`, as the loader read it**: campaign-relative path
/// (`content/function/tick.mcfunction`) to bytes, and what it could not hold.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Content {
    /// Every file, by campaign-relative path.
    pub files: BTreeMap<String, Vec<u8>>,
    /// Every entry it could not hold, by campaign-relative path.
    pub unheld: BTreeMap<String, Unheld>,
}

/// Collect a listing into a [`Content`]: the order the entries come in is not
/// read, so two listings of the same files give the same content.
pub fn collect(entries: impl IntoIterator<Item = (String, Entry)>) -> Content {
    let mut c = Content::default();
    for (rel, e) in entries {
        match e {
            Entry::File(b) => {
                c.files.insert(rel, b);
            }
            Entry::Unheld(u) => {
                c.unheld.insert(rel, u);
            }
        }
    }
    c
}

/// **Read a campaign's `content/`** recursively, refusing nothing (validation
/// does), following no symbolic link. An absent directory is no content.
pub fn read_dir(campaign: &Path) -> std::io::Result<Content> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, Entry)>) -> std::io::Result<()> {
        for e in std::fs::read_dir(dir)? {
            let e = e?;
            let path = e.path();
            let rel_os = path.strip_prefix(base).unwrap_or(&path);
            let Some(rel) = rel_os.to_str() else {
                out.push((
                    rel_os.to_string_lossy().replace('\\', "/"),
                    Entry::Unheld(Unheld::NotUtf8Name),
                ));
                continue;
            };
            let rel = rel.replace('\\', "/");
            let meta = std::fs::symlink_metadata(&path)?;
            if meta.file_type().is_symlink() {
                out.push((rel, Entry::Unheld(Unheld::Link)));
            } else if meta.is_dir() {
                walk(base, &path, out)?;
            } else if meta.is_file() {
                out.push((rel, Entry::File(std::fs::read(&path)?)));
            } else {
                out.push((rel, Entry::Unheld(Unheld::NotAFile)));
            }
        }
        Ok(())
    }
    let root = campaign.join(DIR);
    match std::fs::symlink_metadata(&root) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Content::default()),
        Err(e) => return Err(e),
        Ok(m) if m.file_type().is_symlink() => {
            return Ok(collect([(DIR.to_string(), Entry::Unheld(Unheld::Link))]));
        }
        Ok(m) if !m.is_dir() => {
            return Ok(collect([(
                DIR.to_string(),
                Entry::Unheld(Unheld::NotAFile),
            )]));
        }
        Ok(_) => {}
    }
    let mut out = Vec::new();
    walk(campaign, &root, &mut out)?;
    Ok(collect(out))
}

/// Whether a byte may stand in a path segment: the game's
/// `Identifier.validPathChar`, less the `/` that separates segments.
pub fn path_char(b: u8) -> bool {
    matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-' | b'.')
}

/// A file the copy ships: its kind, its `<path>` and its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shipped {
    /// The campaign-relative path it was read at.
    pub rel: String,
    /// Its kind.
    pub kind: Kind,
    /// Its `<path>`, under the kind's directory, with no extension.
    pub path: String,
    /// Its text.
    pub text: String,
}

impl Shipped {
    /// Where it ships in the build tree.
    pub fn ships_at(&self, ns: &str) -> String {
        format!(
            "datapack/data/{ns}/{}/{}.{}",
            self.kind.dir, self.path, self.kind.ext
        )
    }
}

/// Why a file under `content/` cannot ship, or what it ships as.
pub fn read_file(rel: &str, bytes: &[u8]) -> Result<Shipped, String> {
    let Some(under) = rel.strip_prefix(&format!("{DIR}/")) else {
        return Err(format!("`{rel}` is not under `{DIR}/`"));
    };
    let (dir, rest) = if let Some(r) = under.strip_prefix("tags/") {
        match r.split_once('/') {
            Some((t, rest)) => (format!("tags/{t}"), rest),
            None => (under.to_string(), ""),
        }
    } else {
        match under.split_once('/') {
            Some((k, rest)) => (k.to_string(), rest),
            None => (under.to_string(), ""),
        }
    };
    if rest.is_empty() {
        return Err(format!(
            "`{rel}` is not at `{DIR}/<kind>/<path>.<ext>`: a file sits under the directory of \
             its kind, one of {}",
            kinds_words()
        ));
    }
    if let Some(seg) = under
        .split('/')
        .find(|s| s.is_empty() || !s.bytes().all(path_char))
    {
        return Err(format!(
            "`{rel}` has the path segment `{seg}`, and a resource path takes only `a-z`, `0-9`, \
             `_`, `-` and `.` in each segment (the game's resource-location grammar). Rename \
             it in those characters"
        ));
    }
    let Some(kind) = KINDS.iter().find(|k| k.dir == dir) else {
        return Err(format!(
            "`{rel}` is of the kind `{dir}`, which this step does not admit yet: the kinds a \
             campaign's content holds are {}",
            kinds_words()
        ));
    };
    let Some(path) = rest.strip_suffix(&format!(".{}", kind.ext)) else {
        return Err(format!(
            "`{rel}` is under `{DIR}/{}/` and does not end in `.{}`, the extension of its kind",
            kind.dir, kind.ext
        ));
    };
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Err(format!(
            "`{rel}` begins with a byte-order mark; a content file is UTF-8 with none. Save it \
             without one"
        ));
    }
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Err(format!("`{rel}` is not UTF-8; a content file is UTF-8"));
    };
    if text.contains('\r') {
        return Err(format!(
            "`{rel}` holds a carriage return; a content file ends its lines with `\\n` alone. \
             Save it with Unix line endings"
        ));
    }
    if kind.json
        && let Err(e) = serde_json::from_str::<Value>(text)
    {
        return Err(format!("`{rel}` is not JSON: {e}"));
    }
    Ok(Shipped {
        rel: rel.to_string(),
        kind: *kind,
        path: path.to_string(),
        text: text.to_string(),
    })
}

fn kinds_words() -> String {
    KINDS
        .iter()
        .map(|k| format!("`{}` (`.{}`)", k.dir, k.ext))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The files that ship, by kind directory to their `<path>`s.
#[derive(serde::Serialize, serde::Deserialize)]
struct Own(BTreeMap<&'static str, BTreeSet<String>>);

impl OwnResources for Own {
    fn holds(&self, kind: &str, path: &str) -> bool {
        self.0.get(kind).is_some_and(|p| p.contains(path))
    }
}

/// Every file of `content` that can ship, in path order, and the `DW1145` of
/// every one that cannot.
fn readable(content: &Content) -> (Vec<Shipped>, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    for (rel, u) in &content.unheld {
        let why = match u {
            Unheld::Link => {
                "is a symbolic link, and the copy follows none: put the file itself \
                             there"
            }
            Unheld::NotAFile => "is neither a file nor a directory",
            Unheld::NotUtf8Name => "has a name that is not UTF-8",
        };
        diags.push(Diagnostic::error(
            DW_CONTENT_FILE_UNSHIPPABLE,
            STAGE,
            rel,
            format!("`{rel}` {why}. Every file under `{DIR}/` ships or is refused"),
        ));
    }
    let mut ok = Vec::new();
    for (rel, bytes) in &content.files {
        match read_file(rel, bytes) {
            Ok(s) => ok.push(s),
            Err(why) => diags.push(Diagnostic::error(
                DW_CONTENT_FILE_UNSHIPPABLE,
                STAGE,
                rel,
                format!("{why}. Every file under `{DIR}/` ships or is refused"),
            )),
        }
    }
    (ok, diags)
}

fn own_of(files: &[Shipped]) -> Own {
    let mut m: BTreeMap<&'static str, BTreeSet<String>> = BTreeMap::new();
    for f in files {
        m.entry(f.kind.dir).or_default().insert(f.path.clone());
    }
    Own(m)
}

/// The content of a loaded campaign's build inputs: every input under
/// `content/`.
pub fn from_inputs(inputs: &BTreeMap<String, Vec<u8>>) -> Content {
    collect(
        inputs
            .range(format!("{DIR}/")..)
            .take_while(|(k, _)| k.starts_with(&format!("{DIR}/")))
            .map(|(k, v)| (k.clone(), Entry::File(v.clone()))),
    )
}

/// **The names `c` offers**, with the content's own files as `own` rows.
pub fn offers(c: &Campaign, prefabs: &PrefabRegistry, content: &Content) -> Offers {
    let (files, _) = readable(content);
    let own: Vec<(String, String)> = files
        .iter()
        .map(|f| (f.path.clone(), format!("{} ({})", f.rel, f.kind.dir)))
        .collect();
    Offers::of(
        c,
        prefabs,
        own.iter().map(|(p, d)| (p.as_str(), d.as_str())),
    )
}

/// **The enchantments a stack's `enchantments` may name** (spec-0144 §6,
/// `DW0433`): the pinned registry's, and `<ns>:<path>` of every file under the
/// campaign's `content/enchantment/` that can ship.
#[derive(serde::Serialize)]
pub struct Enchantments {
    own: BTreeSet<String>,
}

impl Enchantments {
    /// The enchantments of `c` with its content.
    pub fn of(c: &Campaign, content: &Content) -> Self {
        let ns = crate::compiler::plan::namespace_of(c);
        let (files, _) = readable(content);
        Enchantments {
            own: files
                .iter()
                .filter(|f| f.kind.dir == "enchantment")
                .map(|f| format!("{ns}:{}", f.path))
                .collect(),
        }
    }
}

impl delvewright_dsl::EnchantmentRegistry for Enchantments {
    fn contains(&self, id: &str) -> bool {
        delvewright_dsl::VendoredEnchantmentRegistry::v1_21_11().contains(id)
            || self.own.contains(&super::function::location(id))
    }
}

/// What the judgement of `content/` counted, zeroes included.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Binding {
    /// Files under `content/`.
    pub files: usize,
    /// Of them, by kind directory.
    pub kinds: BTreeMap<String, usize>,
    /// Functions.
    pub functions: usize,
    /// Command lines judged (not blank, not a comment).
    pub lines: usize,
    /// Names resolved, by kind.
    pub names: BTreeMap<NameKind, usize>,
    /// Store writes to the content's own.
    pub stores: usize,
    /// Calls of the campaign's own functions.
    pub calls: usize,
    /// Effect entries of the campaign's enchantments judged against the
    /// enchantment-effect table.
    pub effects: usize,
    /// `run` effects, at every effect root and nesting depth.
    pub runs: usize,
    /// The distinct authored functions the `run` effects name.
    pub run_functions: BTreeSet<String>,
    /// Authored functions nothing in the finished tree calls (build only).
    pub uncalled: Vec<String>,
}

impl Binding {
    /// The examined line `delvec validate` prints.
    pub fn line(&self) -> String {
        format!(
            "content: {} file(s) of {} kind(s); {} line(s) in {} function(s) judged, {} name(s) \
             resolved ({}), {} store write(s) to the content's own, {} call(s), {} enchantment \
             effect(s) judged; {} run effect(s) naming {} function(s)",
            self.files,
            self.kinds.len(),
            self.lines,
            self.functions,
            self.names.values().sum::<usize>(),
            self.names_words(),
            self.stores,
            self.calls,
            self.effects,
            self.runs,
            self.run_functions.len()
        )
    }

    fn names_words(&self) -> String {
        NameKind::ALL
            .iter()
            .map(|k| format!("{} {}", k.word(), self.names.get(k).copied().unwrap_or(0)))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// One text, judged: each name resolved (or refused), the text with each
/// replaced by `expand`, the lines whose name was refused, and where each
/// replacement lies in the text.
fn named_text(
    f: &Shipped,
    mut resolve: impl FnMut(NameKind, &str) -> Result<String, String>,
    names_seen: &mut BTreeMap<NameKind, usize>,
    diags: &mut Vec<Diagnostic>,
    code_at: impl Fn(usize, usize) -> String,
) -> (String, BTreeSet<usize>, Vec<names::Placed>) {
    let mut refused: BTreeSet<usize> = BTreeSet::new();
    for m in names::scan(&f.text).into_iter().filter_map(Result::err) {
        refused.insert(m.line);
        diags.push(Diagnostic::error(
            DW_NAME_UNRESOLVED,
            STAGE,
            code_at(m.line, m.col),
            format!(
                "{}: {}. `{{{{` opens a name everywhere in an authored file, quoted strings \
                 included; prose that wants the two characters writes them apart",
                f.rel, m.why
            ),
        ));
    }
    let (text, placed) = names::replace_placed(&f.text, |n| {
        if f.kind.json && n.kind != NameKind::Own {
            refused.insert(n.line);
            diags.push(Diagnostic::error(
                DW_NAME_UNRESOLVED,
                STAGE,
                code_at(n.line, n.col),
                format!(
                    "{}: `{}` is a `{}` name in a JSON resource, and a JSON resource takes only \
                     `own` names in this step: a coordinate or a selector is not something its \
                     strings hold",
                    f.rel,
                    n.text(),
                    n.kind.word()
                ),
            ));
            return n.text();
        }
        match resolve(n.kind, &n.id) {
            Ok(s) => {
                *names_seen.entry(n.kind).or_default() += 1;
                s
            }
            Err(why) => {
                refused.insert(n.line);
                diags.push(Diagnostic::error(
                    DW_NAME_UNRESOLVED,
                    STAGE,
                    code_at(n.line, n.col),
                    format!("{}: `{}` does not resolve: {why}", f.rel, n.text()),
                ));
                n.text()
            }
        }
    });
    (text, refused, placed)
}

/// Each line of a replaced text with its 1-based number and the names whose
/// replacements lie in it, their ranges taken from the line's start, as
/// [`str::lines`] splits it.
fn placed_lines<'t>(
    text: &'t str,
    placed: &[names::Placed],
) -> Vec<(usize, &'t str, Vec<names::Placed>)> {
    let mut out = Vec::new();
    let mut start = 0;
    for (i, raw) in text.split_inclusive('\n').enumerate() {
        let line = raw.strip_suffix('\n').unwrap_or(raw);
        let line = line.strip_suffix('\r').unwrap_or(line);
        let end = start + line.len();
        let names = placed
            .iter()
            .filter(|p| p.at.start >= start && p.at.end <= end)
            .map(|p| names::Placed {
                name: p.name.clone(),
                at: p.at.start - start..p.at.end - start,
            })
            .collect();
        out.push((i + 1, line, names));
        start += raw.len();
    }
    out
}

/// Judge every line of a function, and the values of a function tag. A line
/// whose name was refused (`refused`, 1-based) is counted and not walked: its
/// refusal is the name's.
fn judge_file(
    f: &Shipped,
    (text, refused, placed): (&str, &BTreeSet<usize>, &[names::Placed]),
    judge: &Judge<'_>,
    tree: &CommandTree,
    (b, dealt): (&mut Binding, &mut super::harm::Dealt),
    diags: &mut Vec<Diagnostic>,
) {
    if f.kind.dir == "function" {
        b.functions += 1;
        for (n, line, names) in placed_lines(text, placed) {
            let i = n - 1;
            let t = line.trim();
            if t.is_empty() || t.starts_with('#') {
                continue;
            }
            b.lines += 1;
            if refused.contains(&(i + 1)) {
                continue;
            }
            let written = super::reading::Line {
                text: line,
                names: &names,
            };
            let at = Some((f.path.as_str(), n));
            let (findings, Counts { stores, calls }) = judge.written_at(tree, &written, at);
            if let Ok(parses) = tree.parse_line(line) {
                let empty = super::scope::Scope::default();
                let scope = judge.scope.unwrap_or(&empty);
                for parse in &parses {
                    let readings = super::reading::read_parse(
                        parse,
                        &written,
                        super::forms::FormTable::pinned(),
                    );
                    let cx = super::function::Cx {
                        scope,
                        at,
                        parse,
                        line: &written,
                    };
                    dealt.add(parse, &readings, &written, Some(&cx));
                }
            }
            b.stores += stores;
            b.calls += calls;
            for fd in findings {
                diags.push(Diagnostic::error(
                    fd.code,
                    STAGE,
                    format!("{}:{}", f.rel, i + 1),
                    format!("{} line {}: {}", f.rel, i + 1, fd.message),
                ));
            }
        }
    } else if f.kind.json && refused.is_empty() {
        let Ok(v) = serde_json::from_str::<Value>(text) else {
            return;
        };
        let (found, counts) = super::resources::judge(f.kind.dir, &v, judge);
        b.calls += counts.calls;
        b.effects += counts.effects;
        for r in found {
            let at = if r.pointer.is_empty() {
                f.rel.clone()
            } else {
                format!("{}#{}", f.rel, r.pointer)
            };
            let message = if r.pointer.is_empty() {
                format!("`{}` {}", f.rel, r.message)
            } else {
                format!("`{}` {} {}", f.rel, r.pointer, r.message)
            };
            diags.push(Diagnostic::error(r.code, STAGE, at, message));
        }
    }
}

/// **Every `run` effect of a campaign** (spec-0144 §9): at every effect root
/// [`for_each_effect_root`] enumerates and at any nesting depth, with the
/// stage and the JSON pointer of the effect and the function it names.
pub fn run_effects(c: &Campaign) -> Vec<(&'static str, String, &str)> {
    fn descend<'a>(
        stage: &'static str,
        path: String,
        eff: &'a QuestEffect,
        out: &mut Vec<(&'static str, String, &'a str)>,
    ) {
        if let Verb::Run { function, .. } = &eff.verb {
            out.push((stage, path.clone(), function.as_str()));
        }
        for (pseg, _key, list) in eff.nested_effect_lists_labeled() {
            for (j, inner) in list.iter().enumerate() {
                descend(stage, format!("{path}/{pseg}/{j}"), inner, out);
            }
        }
    }
    let mut out = Vec::new();
    for_each_effect_root(c, &mut |site, effs| {
        for (i, eff) in effs.iter().enumerate() {
            descend(site.stage, format!("{}/{i}", site.path), eff, &mut out);
        }
    });
    out
}

/// **Judge the `run` effects** (spec-0144 §9): each names a function the
/// campaign ships under `content/function/` (`DW1148`, at the effect's
/// pointer), counted into the binding.
fn judge_runs(c: &Campaign, own: &dyn OwnResources, b: &mut Binding, diags: &mut Vec<Diagnostic>) {
    for (stage, at, function) in run_effects(c) {
        b.runs += 1;
        if own.holds("function", function) {
            b.run_functions.insert(function.to_string());
            continue;
        }
        diags.push(Diagnostic::error(
            DW_AUTHORED_ID_UNKNOWN,
            stage,
            format!("{at}/function"),
            format!(
                "`run` names the function `{function}`, and the campaign ships no \
                 `{DIR}/function/{function}.mcfunction`. `function` is the path of a file \
                 under `{DIR}/function/` with no extension and no namespace; a `run` calls \
                 only the campaign's own functions, never a function tag, an engine function \
                 or another namespace's. Run `delvec names` for the paths the campaign \
                 offers, or write the file"
            ),
        ));
    }
}

/// **Judge a campaign's `content/` at validate** (spec-0144 §2–§5): every file
/// ships or is `DW1145`; every name resolves (`DW1146`) against the names the
/// campaign offers; every function line, its names replaced by stand-ins of
/// their shapes, is judged by the walk with the engine's prefixes as its
/// reserved names (`DW1147`–`DW1151`); every function tag names the
/// campaign's own (`DW1148`).
pub fn check(
    c: &Campaign,
    prefabs: &PrefabRegistry,
    content: &Content,
) -> (Vec<Diagnostic>, Binding) {
    let (files, mut diags) = readable(content);
    let offers = offers(c, prefabs, content);
    let own = own_of(&files);
    let ns = crate::compiler::plan::namespace_of(c);
    let reserved = Reserved::default();
    let tree = CommandTree::pinned();
    let mut b = Binding {
        files: content.files.len() + content.unheld.len(),
        ..Binding::default()
    };
    let mut named = Vec::new();
    for f in &files {
        *b.kinds.entry(f.kind.dir.to_string()).or_default() += 1;
        named.push(named_text(
            f,
            |k, id| offers.resolves(k, id).map(|()| offers.stand_in(k, id)),
            &mut b.names,
            &mut diags,
            |l, col| format!("{}:{l}:{col}", f.rel),
        ));
    }
    let expanded = Expanded::of(&files, &named);
    let program = expanded.program(c, &ns);
    let scope = super::scope::Scope::of(c, &program, None);
    let judge = Judge {
        ns: &ns,
        own: &own,
        reserved: &reserved,
        scope: Some(&scope),
    };
    let mut dealt = super::harm::Dealt::default();
    for (f, (text, refused, placed)) in files.iter().zip(&named) {
        judge_file(
            f,
            (text, refused, placed),
            &judge,
            tree,
            (&mut b, &mut dealt),
            &mut diags,
        );
    }
    judge_runs(c, &own, &mut b, &mut diags);
    diags.extend(super::frames::check(c, &own, &expanded));
    diags.extend(super::harm::nothing_harms(c, &dealt, false));
    (diags, b)
}

/// One authored function as the build reads it (spec-0148 §2): every line
/// with its names expanded in the built world and where each expansion lies.
#[derive(Clone, Debug)]
pub struct ExpandedFunction {
    /// The campaign-relative file.
    pub rel: String,
    /// The path under `content/function/`, with no extension.
    pub path: String,
    /// Every line, 1-based, expanded, with its names.
    pub lines: Vec<(usize, String, Vec<names::Placed>)>,
    /// Every line as written, in order.
    pub raw_lines: Vec<String>,
}

/// **Everything a campaign's functions are entered by, expanded** in the
/// built world: the functions, the function tags' values, and the
/// advancements' and enchantments' calls ([`super::resources::calls`]). What
/// the account of authored writes reads (`super::space::Account::read`).
#[derive(Clone, Debug, Default)]
pub struct Expanded {
    /// Every function, in path order.
    pub functions: Vec<ExpandedFunction>,
    /// Every function tag, by its path, with its values as written.
    pub tags: BTreeMap<String, Vec<String>>,
    /// Every advancement's reward, as `(file, function id)`.
    pub rewards: Vec<(String, String)>,
    /// Every enchantment's `run_function`, as `(file, function id)`.
    pub enchantments: Vec<(String, String)>,
}

/// **Every file of a campaign's `content/` as it ships** (spec-0144 §2;
/// spec-0151 §2): `(path in the tree, bytes)`, each name replaced by its
/// expansion in `plan`'s world — the bytes [`ship`] writes. A derivation: a
/// file that cannot ship, a name that does not resolve and a path the emitter
/// also writes are [`ship`]'s to refuse, never this one's to judge.
pub fn expansions(plan: &Plan, inputs: &BTreeMap<String, Vec<u8>>) -> Vec<(String, Vec<u8>)> {
    let content = from_inputs(inputs);
    let (files, _) = readable(&content);
    let ns = plan.namespace.clone();
    files
        .iter()
        .map(|f| {
            let (text, _, _) = named_text(
                f,
                |k, id| names::expand(plan, k, id),
                &mut BTreeMap::new(),
                &mut Vec::new(),
                |_, _| String::new(),
            );
            (f.ships_at(&ns), text.into_bytes())
        })
        .collect()
}

/// **Read `content`'s functions and their doors at the build**, each name
/// replaced by its expansion in `plan`'s world. A name that does not resolve
/// is left as written: its refusal is the judgement's.
pub fn expanded_functions(plan: &Plan, content: &Content) -> Expanded {
    let (files, _) = readable(content);
    let named: Vec<_> = files
        .iter()
        .map(|f| {
            named_text(
                f,
                |k, id| names::expand(plan, k, id),
                &mut BTreeMap::new(),
                &mut Vec::new(),
                |_, _| String::new(),
            )
        })
        .collect();
    Expanded::of(&files, &named)
}

impl Expanded {
    /// **The functions and their doors of `files`**, each read from its text
    /// with its names replaced (`named`, in the same order): the one reading
    /// every consumer of a campaign's functions takes, at validate (names as
    /// stand-ins of their shapes) and at the build (names expanded).
    fn of(files: &[Shipped], named: &[(String, BTreeSet<usize>, Vec<names::Placed>)]) -> Expanded {
        let mut out = Expanded::default();
        for (f, (text, _, placed)) in files.iter().zip(named) {
            match f.kind.dir {
                "function" => out.functions.push(ExpandedFunction {
                    rel: f.rel.clone(),
                    path: f.path.clone(),
                    lines: placed_lines(text, placed)
                        .into_iter()
                        .map(|(n, l, p)| (n, l.to_string(), p))
                        .collect(),
                    raw_lines: f.text.lines().map(str::to_string).collect(),
                }),
                kind @ ("tags/function" | "advancement" | "enchantment") => {
                    let Ok(v) = serde_json::from_str::<Value>(text) else {
                        continue;
                    };
                    let calls = super::resources::calls(kind, &v);
                    match kind {
                        "tags/function" => {
                            out.tags.insert(f.path.clone(), calls);
                        }
                        "advancement" => out
                            .rewards
                            .extend(calls.into_iter().map(|c| (f.rel.clone(), c))),
                        _ => out
                            .enchantments
                            .extend(calls.into_iter().map(|c| (f.rel.clone(), c))),
                    }
                }
                _ => {}
            }
        }
        out
    }

    /// **Everything the campaign's functions are entered by** (spec-0148
    /// §2.2): the one [`super::certainty::Program`] every reading of when a
    /// line runs is taken over — the Space account's (`super::space`) and
    /// the three facts' scope (`super::scope`) alike — its `run` doors from
    /// [`super::certainty::run_doors`].
    pub fn program(&self, c: &Campaign, ns: &str) -> super::certainty::Program<'_> {
        use super::certainty::{Function, Program};
        Program {
            ns: ns.to_string(),
            functions: self
                .functions
                .iter()
                .map(|f| Function {
                    path: f.path.clone(),
                    lines: f
                        .lines
                        .iter()
                        .map(|(n, t, names)| {
                            (
                                *n,
                                super::reading::Line {
                                    text: t,
                                    names: names.as_slice(),
                                },
                            )
                        })
                        .collect(),
                })
                .collect(),
            tags: self.tags.clone(),
            runs: super::certainty::run_doors(c),
            rewards: self.rewards.clone(),
            enchantments: self.enchantments.clone(),
        }
    }
}

/// **One line judged as a function line of `c`'s content** (spec-0144 §5),
/// the engine's prefixes as its reserved names: what a condition's clause is
/// judged by (spec-0145 §2), so one rule keeps one code whichever door raised
/// it.
pub fn judge_line(c: &Campaign, content: &Content, line: &str) -> Vec<super::function::Finding> {
    let (files, _) = readable(content);
    let own = own_of(&files);
    let ns = crate::compiler::plan::namespace_of(c);
    let reserved = Reserved::default();
    let judge = Judge {
        ns: &ns,
        own: &own,
        reserved: &reserved,
        scope: None,
    };
    judge
        .line(CommandTree::pinned(), line)
        .0
        .into_iter()
        .collect()
}

/// **The story effects each `run` is read as** (spec-0148 §11), by the
/// function it names: every dated line of every function the `run` reaches
/// certainly, judged clean, read in the form the judgement admitted — a
/// `hand` addressed to the whole party as a `give-item`, an `affect-party` as
/// a `give-effect`, a `strike-here` as a `lightning` — in line order down the
/// chain of calls. Names stand as their shapes, from the campaign alone
/// ([`names::stand_in_of`]), as a line read before any coordinate exists.
pub fn reads(c: &Campaign, content: &Content) -> BTreeMap<String, Vec<QuestEffect>> {
    read_all(c, content).0
}

/// [`reads`], and every body a clean `make` of a line something runs brings
/// into the world (spec-0148 §8.4): a `make` taken to fire wherever that is
/// worse, so its date is not asked.
/// What [`read_all`] reads: each certain `run`'s story effects by function,
/// the bodies made, the three facts' counts, the bounded effects, and the
/// functions whose certain `run` reaches a line that writes blocks.
type AllReads = (
    BTreeMap<String, Vec<QuestEffect>>,
    Vec<delvewright_dsl::MadeBody>,
    ThreeFacts,
    Vec<delvewright_dsl::BoundedEffect>,
    BTreeSet<String>,
);

fn read_all(c: &Campaign, content: &Content) -> AllReads {
    let mut counts = ThreeFacts::default();
    let (files, _) = readable(content);
    let own = own_of(&files);
    let ns = crate::compiler::plan::namespace_of(c);
    let reserved = Reserved::default();
    let tree = CommandTree::pinned();
    let mut seen = BTreeMap::new();
    let mut sink = Vec::new();
    let named: Vec<_> = files
        .iter()
        .map(|f| {
            named_text(
                f,
                |k, id| names::stand_in_of(c, k, id).ok_or_else(String::new),
                &mut seen,
                &mut sink,
                |_, _| String::new(),
            )
        })
        .collect();
    let expanded = Expanded::of(&files, &named);
    let program = expanded.program(c, &ns);
    let scope = super::scope::Scope::of(c, &program, None);
    let judge = Judge {
        ns: &ns,
        own: &own,
        reserved: &reserved,
        scope: Some(&scope),
    };
    // Each function's read effects, in line order.
    let mut own_reads: BTreeMap<&str, Vec<(usize, QuestEffect)>> = BTreeMap::new();
    // Each function's lines that write the world's blocks (spec-0148 §4.2).
    let mut own_space: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    let mut made = Vec::new();
    let mut bounded = Vec::new();
    for f in &program.functions {
        for (n, line) in &f.lines {
            let at = Some((f.path.as_str(), *n));
            if !judge.written_at(tree, line, at).0.is_empty() {
                continue;
            }
            let Ok(parses) = tree.parse_line(line.text) else {
                continue;
            };
            let Some(parse) = parses.first().filter(|_| parses.len() == 1) else {
                continue;
            };
            let cx = super::function::Cx {
                scope: &scope,
                at,
                parse,
                line,
            };
            for r in super::reading::read_parse(parse, line, super::forms::FormTable::pinned()) {
                if r.class == super::WriteClass::Space && r.row.is_some() {
                    own_space.entry(f.path.as_str()).or_default().push(*n);
                }
                let fact = match r.class {
                    super::WriteClass::Bodies => Some(&mut counts.bodies),
                    super::WriteClass::Holdings => Some(&mut counts.holdings),
                    super::WriteClass::Harm => Some(&mut counts.harm),
                    _ => None,
                };
                let redirect = r
                    .row
                    .is_some_and(|row| row.forms == [super::forms::Form::Redirect]);
                if let Some(count) = fact
                    && !redirect
                {
                    *count += 1;
                    counts.clauses.push(FactClause {
                        file: format!("{DIR}/function/{}.mcfunction", f.path),
                        function: f.path.clone(),
                        line: *n,
                        fact: r.class,
                        form: super::bodies::form_of(&r, &cx),
                        target: r.target_kind().map_or("-", |k| k.word()),
                    });
                    if super::bodies::dated(&cx) {
                        counts.dated += 1;
                    } else {
                        counts.bounded += 1;
                    }
                }
                // Where a body the line makes may be: its mark, or — at a
                // place computed when it runs — any cell of its function's
                // frame (spec-0148 §5.2).
                let place = super::bodies::made(&r)
                    .map(|(entity, mark)| (entity, Some(mark), Vec::new()))
                    .or_else(|| {
                        let entity = super::bodies::made_in_frame(&r)?;
                        let frame = scope.frame_of(at)?;
                        Some((entity, None, frame.within.clone()))
                    });
                if !matches!(scope.when(at), super::certainty::When::Unreached)
                    && let Some((entity, mark, within)) = place
                {
                    for (ty, _) in super::bodies::bodies_made(
                        &entity,
                        r.values
                            .iter()
                            .find(|v| v.arg == "nbt")
                            .map(|v| v.tokens.join(" "))
                            .as_deref(),
                    ) {
                        made.push(delvewright_dsl::MadeBody {
                            entity: ty,
                            at: mark.clone(),
                            within: within.clone(),
                            line: format!("{DIR}/function/{}.mcfunction:{n}", f.path),
                        });
                    }
                }
                if let Some(e) = super::bodies::read_as(&r, &cx) {
                    counts.carried += 1;
                    own_reads.entry(f.path.as_str()).or_default().push((*n, e));
                } else if !matches!(scope.when(at), super::certainty::When::Unreached)
                    && let Some(e) = super::bodies::read_effect(&r, &cx)
                    && matches!(e.verb, Verb::GiveEffect { .. } | Verb::Lightning { .. })
                {
                    // spec-0148 §8.3: an undated `affect-party` or
                    // `strike-here`, bounded — taken as fired anywhere and at
                    // any time by the proofs it can only hurt.
                    bounded.push(delvewright_dsl::BoundedEffect {
                        effect: e,
                        line: format!("{DIR}/function/{}.mcfunction:{n}", f.path),
                    });
                } else if !matches!(scope.when(at), super::certainty::When::Unreached)
                    && let Some(e) = super::bodies::possibly_handed(&r)
                {
                    // spec-0148 §9: a `hand` no proof leans on — the stack is
                    // possibly held, which is the worst to a proof that needs
                    // closure (a lily pad a member may place, §5.1).
                    bounded.push(delvewright_dsl::BoundedEffect {
                        effect: e,
                        line: format!("{DIR}/function/{}.mcfunction:{n}", f.path),
                    });
                }
            }
        }
    }
    // A run's function and every function reached certainly from it, in the
    // order the calls are written.
    let mut out = BTreeMap::new();
    let mut space_runs = BTreeSet::new();
    for door in &program.runs {
        if !matches!(
            door.audience,
            super::certainty::RunAudience::Bundle | super::certainty::RunAudience::Party
        ) {
            continue;
        }
        let reached: Vec<&str> = program
            .functions
            .iter()
            .filter(|f| {
                scope
                    .certainty
                    .functions
                    .get(&f.path)
                    .is_some_and(|st| st.certain_from.contains(&door.at))
            })
            .map(|f| f.path.as_str())
            .collect();
        let mut effects = Vec::new();
        for path in order_of_calls(&program, &door.function, &reached) {
            if own_space
                .get(path)
                .into_iter()
                .flatten()
                .any(|n| scope.certainty.dated_under(path, *n, &door.at))
            {
                space_runs.insert(door.function.clone());
            }
            effects.extend(
                own_reads
                    .get(path)
                    .into_iter()
                    .flatten()
                    .filter(|(n, _)| scope.certainty.dated_under(path, *n, &door.at))
                    .map(|(_, e)| e.clone()),
            );
        }
        if !effects.is_empty() {
            out.entry(door.function.clone()).or_insert(effects);
        }
    }
    for m in &made {
        let class = crate::compiler::bodyclass::body_class(&m.entity);
        use crate::compiler::bodyclass::{Harms, Moves};
        match class.moves {
            Moves::Still => counts.made_still += 1,
            Moves::Falls => counts.made_falls += 1,
            Moves::Itself => counts.made_self += 1,
        }
        if class.harms == Harms::Fights {
            counts.made_fights += 1;
        }
        if class.harms == Harms::Strikes {
            counts.made_strikes += 1;
        }
        if class.solid {
            counts.made_solid += 1;
        }
    }
    counts.hazards = c
        .quests
        .content
        .lethal_volumes
        .iter()
        .filter(|v| v.dealt_by == delvewright_dsl::DealtBy::Content)
        .count();
    (out, made, counts, bounded, space_runs)
}

/// **What the content writes of bodies, holdings and harm, counted**
/// (spec-0148 §13): the parts of the `world-write binding` line and of
/// `validation/world-writes.json` this round answers, zeroes included. Every
/// count is of a clause judged clean; a refused clause is a diagnostic, not a
/// row.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ThreeFacts {
    /// Every clause of the three facts judged clean, in file and line order:
    /// a row of `validation/world-writes.json` each (`super::ledger`).
    pub clauses: Vec<FactClause>,
    /// Clauses of bodies read or bounded.
    pub bodies: usize,
    /// Clauses of holdings read or bounded.
    pub holdings: usize,
    /// Clauses of harm read or bounded.
    pub harm: usize,
    /// Of those, on a dated line.
    pub dated: usize,
    /// Of those, on a line taken to fire or not.
    pub bounded: usize,
    /// Story effects carried on a `run` (`give-item`, `give-effect`,
    /// `lightning`).
    pub carried: usize,
    /// Bodies made, by `moves`.
    pub made_still: usize,
    /// Bodies made that fall.
    pub made_falls: usize,
    /// Bodies made that move by themselves.
    pub made_self: usize,
    /// Bodies made whose row `fights`.
    pub made_fights: usize,
    /// Bodies made whose row `strikes`.
    pub made_strikes: usize,
    /// Bodies made whose row is solid (none in this step: a solid `make` is
    /// refused until its frame enters the account).
    pub made_solid: usize,
    /// Lethal volumes the content deals.
    pub hazards: usize,
}

impl ThreeFacts {
    /// The counts as a JSON object, for a ledger.
    pub fn to_json(&self) -> Value {
        json!({
            "read": {"bodies": self.bodies, "holdings": self.holdings, "harm": self.harm},
            "dated": self.dated,
            "bounded": self.bounded,
            "carried": self.carried,
            "bodies_made": {
                "still": self.made_still,
                "falls": self.made_falls,
                "self": self.made_self,
                "fights": self.made_fights,
                "strikes": self.made_strikes,
                "solid": self.made_solid,
            },
            "hazards_dealt_by_content": self.hazards,
        })
    }
}

/// One clause of bodies, holdings or harm a campaign's function holds that
/// is read or bounded (judged clean).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FactClause {
    /// The campaign-relative file.
    pub file: String,
    /// The function, its path under `content/function/`.
    pub function: String,
    /// The 1-based line.
    pub line: usize,
    /// Its fact.
    pub fact: super::WriteClass,
    /// The form it is read in ([`super::bodies::form_of`]).
    pub form: &'static str,
    /// Its target's kind.
    pub target: &'static str,
}

/// **The counts of the three facts a campaign's content writes** ([`ThreeFacts`]),
/// for the binding line and the ledger of spec-0148 §13.
pub fn three_facts(c: &Campaign, content: &Content) -> ThreeFacts {
    read_all(c, content).2
}

/// `reached`, in the order a walk of bare calls from `root` meets them.
fn order_of_calls<'p>(
    p: &'p super::certainty::Program<'_>,
    root: &str,
    reached: &[&'p str],
) -> Vec<&'p str> {
    let mut out: Vec<&'p str> = Vec::new();
    let mut stack = vec![root.to_string()];
    while let Some(f) = stack.pop() {
        let Some(func) = p.functions.iter().find(|x| x.path == f) else {
            continue;
        };
        if !reached.contains(&func.path.as_str()) || out.contains(&func.path.as_str()) {
            continue;
        }
        out.push(func.path.as_str());
        let mut calls = Vec::new();
        for (_, line) in &func.lines {
            if let Ok(parses) = CommandTree::pinned().parse_line(line.text) {
                for q in &parses {
                    for id in q.functions_named() {
                        if let Some(path) = id.strip_prefix(&format!("{}:", p.ns)) {
                            calls.push(path.to_string());
                        }
                    }
                }
            }
        }
        stack.extend(calls.into_iter().rev());
    }
    out
}

/// **Install the reads on the campaign** (spec-0148 §11): every `run` whose
/// audience makes it certain carries the story effects its function is read
/// as ([`reads`]), so every proof that walks nested effects reads them at
/// the run's own place; and the campaign learns which functions such a
/// `run` reaches a line of that writes blocks (`Campaign::space_runs`), the
/// path's reason to perform a trigger that runs one. The loader calls it.
pub fn install_reads(c: &mut Campaign, content: &Content) {
    let (reads, made, _, bounded, space_runs) = read_all(c, content);
    c.made_bodies = made;
    c.bounded_effects = bounded;
    c.space_runs = space_runs;
    if reads.is_empty() {
        return;
    }
    fn descend(eff: &mut QuestEffect, reads: &BTreeMap<String, Vec<QuestEffect>>) {
        let certain = matches!(
            super::certainty::run_audience(eff),
            super::certainty::RunAudience::Bundle | super::certainty::RunAudience::Party
        );
        if let Verb::Run { function, read } = &mut eff.verb {
            if certain && let Some(r) = reads.get(function.as_str()) {
                *read = r.clone();
            }
            return;
        }
        for (_, list) in eff.nested_effect_lists_keyed_mut() {
            for inner in list.iter_mut() {
                descend(inner, reads);
            }
        }
    }
    delvewright_dsl::for_each_effect_root_mut(c, &mut |_, _, _, list| {
        for eff in list.iter_mut() {
            descend(eff, &reads);
        }
    });
}

/// **Every id a `{{score:…}}` name in a shipped function reads** (spec-0145
/// §6): a read by name, which a condition counts as being read (`DW1156`).
pub fn score_reads(content: &Content) -> BTreeSet<String> {
    let (files, _) = readable(content);
    files
        .iter()
        .filter(|f| f.kind.dir == "function")
        .flat_map(|f| names::scan(&f.text))
        .filter_map(Result::ok)
        .filter(|n| n.kind == NameKind::Score)
        .map(|n| n.id)
        .collect()
}

/// The SHA-256 of `bytes`, as hex.
fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A refusal at the build, as the build reports it.
fn refusal(code: DwCode, message: String) -> crate::compiler::emit::BuildFailure {
    crate::compiler::emit::BuildFailure::Diagnostic { code, message }
}

/// **Ship a campaign's `content/` into the finished tree** (spec-0144 §2): after
/// emission and before the checks over the finished tree. Each name is replaced
/// by its expansion in the built world; a shipped path the emitter also writes
/// is `DW1150`, naming both; each shipped function line is walked again with
/// the engine's names taken from the emitted tree, so a store an emitted line
/// names is `DW1150`. Writes `validation/content.json` and returns the binding.
///
/// # Errors
///
/// The first refusal, as a build diagnostic.
pub fn ship(
    plan: &Plan,
    inputs: &BTreeMap<String, Vec<u8>>,
    out: &mut BuildOutput,
) -> Result<Binding, crate::compiler::emit::BuildFailure> {
    let content = from_inputs(inputs);
    let (files, unshippable) = readable(&content);
    if let Some(d) = unshippable.into_iter().next() {
        return Err(refusal(DW_CONTENT_FILE_UNSHIPPABLE, d.message));
    }
    let ns = plan.namespace.clone();
    let own = own_of(&files);
    let reserved = crate::compiler::reserved::reserved(out);
    let tree = CommandTree::pinned();
    let mut b = Binding {
        files: content.files.len(),
        ..Binding::default()
    };
    let mut named = Vec::new();
    let mut name_diags = Vec::new();
    for f in &files {
        *b.kinds.entry(f.kind.dir.to_string()).or_default() += 1;
        let mut diags = Vec::new();
        named.push(named_text(
            f,
            |k, id| names::expand(plan, k, id),
            &mut b.names,
            &mut diags,
            |l, col| format!("{}:{l}:{col}", f.rel),
        ));
        name_diags.push(diags);
    }
    let expanded = Expanded::of(&files, &named);
    let program = expanded.program(plan.campaign, &ns);
    let scope = super::scope::Scope::of(plan.campaign, &program, Some(plan));
    let judge = Judge {
        ns: &ns,
        own: &own,
        reserved: &reserved,
        scope: Some(&scope),
    };
    let mut dealt = super::harm::Dealt::default();
    let mut shipped: Vec<(String, &Shipped, Vec<u8>)> = Vec::new();
    for ((f, (text, refused, placed)), mut diags) in files.iter().zip(named).zip(name_diags) {
        judge_file(
            f,
            (&text, &refused, &placed),
            &judge,
            tree,
            (&mut b, &mut dealt),
            &mut diags,
        );
        if let Some(d) = diags.into_iter().next() {
            let code = super::code_of(&d.code).unwrap_or(DW_NAME_UNRESOLVED);
            return Err(refusal(code, format!("{} (at {})", d.message, d.path)));
        }
        let at = f.ships_at(&ns);
        if out.contains_key(&at) {
            return Err(refusal(
                DW_AUTHORED_ENGINE_STATE,
                format!(
                    "`{}` ships at `{at}`, and the emitter writes `{at}` too: the engine's \
                     resource names are its own, so the collision is learned here. Rename the \
                     file",
                    f.rel
                ),
            ));
        }
        shipped.push((at, f, text.into_bytes()));
    }
    if let Some(d) = super::harm::nothing_harms(plan.campaign, &dealt, true)
        .into_iter()
        .next()
    {
        return Err(refusal(
            super::harm::DW_HAZARD_NOTHING_HARMS,
            format!("{} (at {})", d.message, d.path),
        ));
    }
    let mut run_diags = Vec::new();
    judge_runs(plan.campaign, &own, &mut b, &mut run_diags);
    if let Some(d) = run_diags.into_iter().next() {
        return Err(refusal(
            DW_AUTHORED_ID_UNKNOWN,
            format!("{} (at {})", d.message, d.path),
        ));
    }
    if let Some(d) = super::frames::check(plan.campaign, &own, &expanded)
        .into_iter()
        .next()
    {
        let code =
            super::code_of(&d.code).unwrap_or(crate::compiler::atmosphere::DW_ATMOSPHERE_PAINT);
        return Err(refusal(code, format!("{} (at {})", d.message, d.path)));
    }
    for (at, _, bytes) in &shipped {
        out.insert(at.clone(), bytes.clone());
    }
    // A function nothing in the finished tree calls is counted, not refused.
    let mut called: BTreeSet<String> = BTreeSet::new();
    for (path, bytes) in out.iter() {
        if !path.starts_with("datapack/") {
            continue;
        }
        let Ok(body) = std::str::from_utf8(bytes) else {
            continue;
        };
        if path.ends_with(".mcfunction") {
            for line in body.lines() {
                if let Ok(parses) = tree.parse_line(line) {
                    for p in &parses {
                        called.extend(p.functions_named().map(str::to_string));
                    }
                }
            }
        } else if let Some(kind) = super::resources::kind_of_shipped(path)
            && let Ok(v) = serde_json::from_str::<Value>(body)
        {
            called.extend(super::resources::calls(kind, &v));
        }
    }
    b.uncalled = files
        .iter()
        .filter(|f| f.kind.dir == "function")
        .map(|f| format!("{ns}:{}", f.path))
        .filter(|id| !called.contains(id))
        .collect();
    let ledger = ledger(plan, &b, &shipped, &content);
    let mut bytes = serde_json::to_vec_pretty(&ledger).expect("the ledger serializes");
    bytes.push(b'\n');
    out.insert(LEDGER.to_string(), bytes);
    crate::note!("{}", binding_line(plan, &b));
    Ok(b)
}

/// The key under which the `content` schema export names the document its
/// units are bound from: `{"file": <a build's ledger>, "pointer": <the binding
/// document in it>}`.
pub const SCHEMA_LEDGER_KEY: &str = "x-delvewright-ledger";

/// Where in [`LEDGER`] the binding document of the `content` stage sits.
pub const BINDS_POINTER: &str = "/binds";

/// **The `content` stage of `delvec schema --stage all`** (spec-0144 §11): the
/// two enumerations a campaign's `content/` writes, the admitted kinds
/// ([`KINDS`]) and the name kinds ([`NameKind::ALL`]), so the gallery's
/// coverage gate enumerates them as units from the compiler's own export. The
/// document they are bound from is not a stage document: it is the `binds`
/// object of the build's ledger ([`LEDGER`] at [`BINDS_POINTER`], named under
/// [`SCHEMA_LEDGER_KEY`]): the kinds that shipped a file and the name kinds
/// resolved at least once.
pub fn schema() -> Value {
    let kinds: Vec<Value> = KINDS
        .iter()
        .map(|k| {
            json!({
                "type": "string",
                "const": k.dir,
                "description": format!(
                    "`content/{}/<path>.{}`, shipped at `data/<ns>/{}/<path>.{}`.",
                    k.dir, k.ext, k.dir, k.ext
                ),
            })
        })
        .collect();
    let name_kinds: Vec<Value> = NameKind::ALL
        .iter()
        .map(|k| {
            json!({
                "type": "string",
                "const": k.word(),
                "description": format!("`{}`: {}.", names::written(*k, "<id>"), k.shape()),
            })
        })
        .collect();
    let readings: Vec<Value> = READINGS
        .iter()
        .map(|(w, what)| {
            json!({
                "type": "string",
                "const": w,
                "description": format!("`{w}`: {what}."),
            })
        })
        .collect();
    let forms: Vec<Value> = FORMS
        .iter()
        .map(|f| {
            json!({
                "type": "string",
                "const": f.word(),
                "description": format!(
                    "`{}`: a write clause of {} read in this form (spec-0148 §4, §8–§10).",
                    f.word(),
                    f.fact().map_or("no fact", |w| w.word())
                ),
            })
        })
        .collect();
    json!({
        "title": "Content",
        "description": "A campaign's `content/` directory (spec-0144): the kinds of resource it \
                        ships, the kinds of name its files write, the readings of a condition's \
                        clause and the forms a write clause is read in. Bound from a build's \
                        `validation/content.json`, not from a stage document.",
        SCHEMA_LEDGER_KEY: { "file": LEDGER, "pointer": BINDS_POINTER },
        "type": "object",
        "properties": {
            "kinds": {
                "description": "The kinds of resource `content/` holds a file of.",
                "type": "array",
                "items": { "oneOf": kinds },
            },
            "names": {
                "description": "The kinds of name a file under `content/` writes.",
                "type": "array",
                "items": { "oneOf": name_kinds },
            },
            "readings": {
                "description": "The readings the engine takes of a condition's clause \
                                (spec-0145 §4.1): one per row kind of the atom table, and \
                                `opaque` for a clause no row reads.",
                "type": "array",
                "items": { "oneOf": readings },
            },
            "forms": {
                "description": "The forms a write clause of a campaign's function is read in \
                                (spec-0148 §2.1, the write-form table): a clause of Space, \
                                bodies, holdings or harm, read or bounded.",
                "type": "array",
                "items": { "oneOf": forms },
            },
        },
    })
}

/// **The forms the `content` export enumerates** (spec-0148 §13): every form
/// a write clause is read in — every [`Form`](super::forms::Form) but the
/// redirect, which writes nothing itself (`tp` is read as the `teleport` it
/// redirects to).
pub const FORMS: [super::forms::Form; 17] = {
    use super::forms::Form;
    [
        Form::Set,
        Form::SetKept,
        Form::Fill,
        Form::FillShell,
        Form::FillFiltered,
        Form::Clone,
        Form::Make,
        Form::PutBody,
        Form::PutParty,
        Form::StrikeHere,
        Form::ChangeOwn,
        Form::AffectParty,
        Form::TurnParty,
        Form::Hand,
        Form::Take,
        Form::Hurt,
        Form::Strike,
    ]
};

/// Every form ([`FORMS`]) at least one clause of the campaign's content is
/// read in, read or bounded — the account's writes of Space and the clauses
/// of the other three facts — in [`FORMS`]'s order.
fn forms_bound(plan: &Plan, content: &Content) -> Vec<&'static str> {
    let mut taken: BTreeSet<&str> = plan.authored.writes.iter().map(|w| w.form.word()).collect();
    taken.extend(
        three_facts(plan.campaign, content)
            .clauses
            .iter()
            .map(|c| c.form),
    );
    FORMS
        .iter()
        .map(|f| f.word())
        .filter(|w| taken.contains(w))
        .collect()
}

/// **The readings a condition's clause takes** (spec-0145 §4.1), as the
/// ledger and the `content` export spell them: each reading a row of the atom
/// table names ([`crate::compiler::condition::Reading::ALL`]), then `opaque`.
/// A test holds the first three to the table's own words.
pub const READINGS: [(&str, &str); 5] = [
    ("story", "a flag or a datum of the story, read by its score"),
    ("place", "a member standing in a named box"),
    ("holding", "an item a member holds"),
    (
        crate::compiler::condition::Reading::Entry.word(),
        "the state of a block a member acts on: a lever thrown, a plate stood on, a target hit",
    ),
    (
        "opaque",
        "a clause no row of the atom table reads, which no proof leans on",
    ),
];

/// The counts of the three tables this step reads: the command table's clause
/// ends classed by a row over those the tree holds, the component table's
/// classed components over the registry, and the enchantment-effect table's
/// classed entries over its four registries.
type Tables = ((usize, usize), (usize, usize), (usize, usize));

fn tables() -> Tables {
    let cov = crate::compiler::writes::WriteTable::pinned().coverage(CommandTree::pinned());
    let reg = crate::compiler::registry::pinned(super::components::REGISTRY)
        .expect("the component registry is vendored");
    let classed = reg
        .iter()
        .filter(|id| super::components::table().contains_key(*id))
        .count();
    (
        (cov.classed, cov.clause_ends),
        (classed, reg.len()),
        super::enchantment::coverage(),
    )
}

/// **The binding line** `delvec build` prints (spec-0144 §11), zeroes included.
pub fn binding_line(plan: &Plan, b: &Binding) -> String {
    let (_, comps) = super::components::check(plan.campaign);
    let ((a, cb), (cc, cd), (e, ef)) = tables();
    format!(
        "content binding: {} file(s) of {} kind(s) — {} line(s) in {} function(s), {} name(s) \
         resolved ({}), {} store write(s) to the content's own, {} call(s), {} enchantment \
         effect(s); {} run effect(s) naming {} function(s), {} function(s) nothing calls; {} \
         stack(s) carrying {} component(s); tables: commands {a}/{cb} clause ends classed, \
         components {cc}/{cd}, enchantment effects {e}/{ef}",
        b.files,
        b.kinds.len(),
        b.lines,
        b.functions,
        b.names.values().sum::<usize>(),
        b.names_words(),
        b.stores,
        b.calls,
        b.effects,
        b.runs,
        b.run_functions.len(),
        b.uncalled.len(),
        comps.carrying,
        comps.components,
    )
}

/// Every reading ([`READINGS`]) at least one clause of the campaign's
/// conditions takes, in [`READINGS`]'s order.
fn readings_bound(c: &delvewright_dsl::Campaign) -> Vec<&'static str> {
    let taken: std::collections::BTreeSet<&str> = delvewright_dsl::Conditions::of(c)
        .iter()
        .flat_map(|r| r.clauses.iter().map(|(_, a)| a.word()))
        .collect();
    READINGS
        .iter()
        .map(|(w, _)| *w)
        .filter(|w| taken.contains(w))
        .collect()
}

/// `validation/content.json`: the binding's counts, the SHA-256 of each input
/// and a row per file.
fn ledger(
    plan: &Plan,
    b: &Binding,
    shipped: &[(String, &Shipped, Vec<u8>)],
    content: &Content,
) -> Value {
    let (_, comps) = super::components::check(plan.campaign);
    let ((a, cb), (cc, cd), (e, ef)) = tables();
    let names: serde_json::Map<String, Value> = NameKind::ALL
        .iter()
        .map(|k| {
            (
                k.word().to_string(),
                json!(b.names.get(k).copied().unwrap_or(0)),
            )
        })
        .collect();
    // The document the `content` stage's units are bound from ([`schema`]):
    // each kind that shipped a file and each name kind resolved at least once.
    let binds = json!({
        "kinds": b.kinds.iter().filter(|(_, n)| **n > 0).map(|(k, _)| k.clone()).collect::<Vec<_>>(),
        "names": NameKind::ALL
            .iter()
            .filter(|k| b.names.get(k).copied().unwrap_or(0) > 0)
            .map(|k| k.word())
            .collect::<Vec<_>>(),
        "readings": readings_bound(plan.campaign),
        "forms": forms_bound(plan, content),
    });
    json!({
        "binds": binds,
        "files": b.files,
        "kinds": b.kinds,
        "functions": b.functions,
        "lines": b.lines,
        "names": names,
        "stores": b.stores,
        "calls": b.calls,
        "enchantment_effects": b.effects,
        "run_effects": b.runs,
        "run_functions": b.run_functions,
        "uncalled": b.uncalled,
        "stacks_carrying_components": comps.carrying,
        "components": comps.components,
        "tables": {
            "commands": { "classed": a, "clause_ends": cb },
            "components": { "classed": cc, "registry": cd },
            "enchantment_effects": { "classed": e, "registries": ef },
        },
        "rows": shipped.iter().map(|(at, f, bytes)| json!({
            "file": f.rel,
            "kind": f.kind.dir,
            "input_sha256": sha256(content.files.get(&f.rel).map_or(&[][..], Vec::as_slice)),
            "ships_at": at,
            "shipped_sha256": sha256(bytes),
        })).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The `content` export's readings are the atom table's reading words,
    /// in its order, then the word an unread clause takes — so a reading the
    /// table gains is a unit the gallery owes.
    #[test]
    fn the_readings_are_the_tables_and_opaque() {
        let words: Vec<&str> = READINGS.iter().map(|(w, _)| *w).collect();
        let mut want: Vec<&str> = crate::compiler::condition::Reading::ALL
            .iter()
            .map(|r| r.word())
            .collect();
        want.push(delvewright_dsl::ClauseAtom::Opaque { why: String::new() }.word());
        assert_eq!(words, want);
        let export = schema();
        let consts: Vec<&str> = export["properties"]["readings"]["items"]["oneOf"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["const"].as_str().unwrap())
            .collect();
        assert_eq!(consts, want);
    }

    /// The `content` export's forms are every form of the write-form table
    /// but the redirect, which writes nothing: a form the table gains is a
    /// unit the gallery owes.
    #[test]
    fn the_forms_are_the_tables_but_the_redirect() {
        let want: Vec<&str> = super::super::forms::Form::ALL
            .iter()
            .filter(|f| f.fact().is_some())
            .map(|f| f.word())
            .collect();
        let export = schema();
        let consts: Vec<&str> = export["properties"]["forms"]["items"]["oneOf"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["const"].as_str().unwrap())
            .collect();
        assert_eq!(consts, want);
        assert_eq!(FORMS.iter().map(|f| f.word()).collect::<Vec<_>>(), want);
    }

    #[test]
    fn a_path_is_the_games_and_a_kind_is_admitted() {
        assert!(read_file("content/function/a/b_c-1.d.mcfunction", b"say hi\n").is_ok());
        assert!(read_file("content/tags/function/all.json", b"{\"values\":[]}").is_ok());
        for (rel, bytes, says) in [
            (
                "content/function/Tick.mcfunction",
                &b"say\n"[..],
                "path segment `Tick.mcfunction`",
            ),
            ("content/loot_table/x.json", b"{}", "does not admit yet"),
            (
                "content/function/x.txt",
                b"say",
                "does not end in `.mcfunction`",
            ),
            ("content/x.mcfunction", b"say", "is not at"),
            (
                "content/function/x.mcfunction",
                b"\xEF\xBB\xBFsay",
                "byte-order mark",
            ),
            (
                "content/function/x.mcfunction",
                b"say\r\n",
                "carriage return",
            ),
            ("content/function/x.mcfunction", b"\xff", "not UTF-8"),
            ("content/tags/function/x.json", b"{", "is not JSON"),
        ] {
            let e = read_file(rel, bytes).unwrap_err();
            assert!(e.contains(says), "{rel}: {e}");
        }
    }

    #[test]
    fn a_listing_in_any_order_is_the_same_content() {
        let a = vec![
            (
                "content/function/b.mcfunction".to_string(),
                Entry::File(b"say b".to_vec()),
            ),
            (
                "content/function/a.mcfunction".to_string(),
                Entry::File(b"say a".to_vec()),
            ),
            ("content/link".to_string(), Entry::Unheld(Unheld::Link)),
        ];
        let mut b = a.clone();
        b.reverse();
        assert_eq!(collect(a), collect(b));
    }
}
