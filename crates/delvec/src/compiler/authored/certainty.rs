//! **When an authored line runs, and as whom** (spec-0148 §2.2): the certainty
//! of a line, of a call and of a function, and the executor a line's `@s` is.
//!
//! Reading stays shallow (ADR-0041 §4.3): no guard, loop or computed value is
//! followed. Every reading is of the walk's parse of each line
//! ([`CommandTree::parse_line`]) and of the doors a function is entered by —
//! a `run` effect, a call, a `schedule`, a function tag, an advancement's
//! reward, an enchantment's `run_function` ([`Program`]).
//!
//! - **A line is certain** when its parse is the write alone, or the write
//!   after the single clause `execute positioned {{pos:…}}`; no line before it
//!   in its function is a `return` in any form; and it is no macro line. What
//!   the game does that makes this so is recorded in
//!   `docs/reference/authored-content.md` (spec-0148 U5).
//! - **A call is certain** when it is a certain line `function <own>`, with no
//!   arguments, of a function and not a tag, in a function that does not
//!   schedule itself.
//! - **A function is reached certainly from a `run`** when a chain of certain
//!   calls leads to it from the function a certain `run` names: one with no
//!   `audience` and no `in`, or addressed to the party.
//! - **A function that schedules itself**, directly or through others, has
//!   every line uncertain.
//! - **The executor** of a function is the join over every way it is entered
//!   (U6). `@s` is read only where the join is one reading.
//!
//! Pure: nothing is raised and no document is read.

use std::collections::{BTreeMap, BTreeSet};

use super::names::NameKind;
use super::reading::{Line, alone};
use crate::compiler::commands::{CommandTree, Parse};

/// Who a `run` effect addresses.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RunAudience {
    /// No `audience` and no `in`: the function runs once, with the bundle's
    /// own source.
    Bundle,
    /// `audience: party`: once as each member, at the member.
    Party,
    /// Addressed to players otherwise (`actor`, or an `in`): once as each
    /// member addressed.
    Players,
    /// Addressed to bodies: once as each body named, by its `body` id.
    Bodies(Vec<String>),
}

/// A `run` effect of the campaign's documents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunDoor {
    /// The effect's pointer.
    pub at: String,
    /// The function it names: a path under `content/function/`.
    pub function: String,
    /// Whom it addresses.
    pub audience: RunAudience,
}

/// One authored function: its path and its lines, each with its 1-based line
/// number in the file.
#[derive(Debug, Clone)]
pub struct Function<'a> {
    /// The path under `content/function/`, with no extension.
    pub path: String,
    /// Every line, with its 1-based number.
    pub lines: Vec<(usize, Line<'a>)>,
}

/// **Everything a campaign's functions are entered by**: the functions, the
/// function tags, and the doors from outside them.
#[derive(Debug, Clone, Default)]
pub struct Program<'a> {
    /// The campaign's namespace.
    pub ns: String,
    /// Every authored function.
    pub functions: Vec<Function<'a>>,
    /// Every authored function tag, by its path, with its values as written
    /// (`ns:path`, `#ns:path`).
    pub tags: BTreeMap<String, Vec<String>>,
    /// Every `run` effect.
    pub runs: Vec<RunDoor>,
    /// Every advancement's reward function, as `(file, function id)`.
    pub rewards: Vec<(String, String)>,
    /// Every enchantment's `run_function`, as `(file, function id)`.
    pub enchantments: Vec<(String, String)>,
}

/// **Who a line runs as** (spec-0148 §2.2, U6).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum Who {
    /// No entity: the server's own source.
    Nobody,
    /// A member of the party.
    Member,
    /// The bodies a `body` name or a `run` addressed to bodies names, by id.
    Body(String),
    /// Whom an `execute as` selector selects, by its token.
    Selected(String),
    /// The bundle's own source, which the emitter enters as a member for a
    /// party's or one player's bundle and as the server for a scheduled one.
    Bundle,
    /// Anything: a body the game hands over (`execute on`, `execute summon`,
    /// an enchantment's affected entity).
    Anything,
}

/// The executor a set of ways joins to, where it is one reading: `None` where
/// the ways disagree, none reaches, or the answer is the bundle's or anything.
pub fn read_executor(join: &BTreeSet<Who>) -> Option<&Who> {
    match join.iter().collect::<Vec<_>>()[..] {
        [w] if !matches!(w, Who::Bundle | Who::Anything) => Some(w),
        _ => None,
    }
}

/// How a function is entered.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum Way {
    /// A `run` effect, by its pointer.
    Run(String),
    /// A `function` clause of another function's line.
    Call {
        /// The caller.
        from: String,
        /// The line.
        line: usize,
    },
    /// A `function #tag` clause, through the tag.
    Tag {
        /// The caller.
        from: String,
        /// The line.
        line: usize,
    },
    /// A `schedule function` clause.
    Schedule {
        /// The caller.
        from: String,
        /// The line.
        line: usize,
    },
    /// An advancement's reward, by its file.
    Advancement(String),
    /// An enchantment's `run_function`, by its file.
    Enchantment(String),
}

/// One way into a function.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct Entry {
    /// The way.
    pub way: Way,
    /// Whether it is certain: a certain `run`, or a certain call.
    pub certain: bool,
    /// Who the function runs as through it: a reading, or the caller's own.
    pub executor: Caller,
}

/// Who a way runs its function as: a fixed reading, or the caller's.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum Caller {
    /// This one.
    Is(Who),
    /// Whoever the calling function runs as.
    Inherit(String),
}

/// Why a line is uncertain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum Why {
    /// A macro line.
    Macro,
    /// A clause before the write other than `execute positioned {{pos:…}}`.
    Guarded,
    /// A `return` on an earlier line, by its number.
    AfterReturn(usize),
    /// The function schedules itself.
    Loops,
}

impl Why {
    /// The reason, in words.
    pub fn words(self) -> String {
        match self {
            Why::Macro => "a macro line".to_string(),
            Why::Guarded => {
                "a clause stands before the write other than `execute positioned {{pos:…}}`"
                    .to_string()
            }
            Why::AfterReturn(n) => format!("line {n} is a `return`, which may end the function"),
            Why::Loops => "the function schedules itself".to_string(),
        }
    }
}

/// What is known of one function.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Standing {
    /// Every way into it, sorted.
    pub entries: BTreeSet<Entry>,
    /// Whether any way from outside the functions reaches it.
    pub reached: bool,
    /// The `run` effects that reach it certainly, by pointer.
    pub certain_from: BTreeSet<String>,
    /// Whether it may also run otherwise: some way into it, or into a caller
    /// on the way, is uncertain.
    pub possibly: bool,
    /// Whether it schedules itself, directly or through others.
    pub loops: bool,
    /// Who it runs as: the join over its ways.
    pub executor: BTreeSet<Who>,
    /// Each line's own certainty, by number: `None` for a certain line.
    pub lines: BTreeMap<usize, Option<Why>>,
}

/// **When a write on a line happens** (spec-0148 §3), before the root's date.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum When {
    /// A certain line in a function reached certainly from these `run`s; it
    /// may also run otherwise where `possibly`.
    Certain {
        /// The `run` effects, by pointer.
        runs: BTreeSet<String>,
        /// Whether it may also run at another time.
        possibly: bool,
    },
    /// Taken to fire or not, at any time from world load on.
    Uncertain(Option<Why>),
    /// Nothing reaches its function.
    Unreached,
}

/// **The certainty of every function of a program** (spec-0148 §2.2).
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Certainty {
    /// Each function's standing, by path.
    pub functions: BTreeMap<String, Standing>,
    /// Each line's `execute as` executor where it has one, by (function,
    /// line).
    line_executor: BTreeMap<(String, usize), Who>,
}

impl Certainty {
    /// **When a write on line `line` of `function` happens.**
    pub fn when(&self, function: &str, line: usize) -> When {
        let Some(f) = self.functions.get(function) else {
            return When::Unreached;
        };
        if !f.reached {
            return When::Unreached;
        }
        if f.loops {
            return When::Uncertain(Some(Why::Loops));
        }
        match f.lines.get(&line) {
            Some(None) if !f.certain_from.is_empty() => When::Certain {
                runs: f.certain_from.clone(),
                possibly: f.possibly,
            },
            Some(why) => When::Uncertain(*why),
            None => When::Uncertain(None),
        }
    }

    /// **Why a write on line `line` of `function` is not read as certain**, in
    /// words; `None` where nothing reaches its function.
    pub fn why_uncertain(&self, function: &str, line: usize) -> Option<String> {
        match self.when(function, line) {
            When::Uncertain(Some(why)) => Some(why.words()),
            When::Uncertain(None) => Some(
                "its function is entered only by a call that is not certain — under a guard, \
                 with arguments, scheduled, through a tag, or by an advancement or an \
                 enchantment"
                    .to_string(),
            ),
            When::Certain { .. } => {
                Some("its function is reached certainly only from another `run`".to_string())
            }
            When::Unreached => None,
        }
    }

    /// **Whether a write on line `line` of `function` is dated under the `run`
    /// at pointer `at`** (spec-0148 §3): a certain line in a function that
    /// `run` reaches certainly, and that nothing else may run. The one answer
    /// the Space account (`super::space::Account::under_run`) and the three
    /// facts (`super::bodies::dated`, the reads a `run` carries) both take; a
    /// line that may also run at another time is not dated, since it may fire
    /// at any time from world load on.
    pub fn dated_under(&self, function: &str, line: usize, at: &str) -> bool {
        matches!(
            self.when(function, line),
            When::Certain { runs, possibly: false } if runs.contains(at)
        )
    }

    /// Whether line `line` of `function` is dated under some `run`
    /// ([`Certainty::dated_under`] for any of the `run`s that reach it).
    pub fn dated(&self, function: &str, line: usize) -> bool {
        matches!(
            self.when(function, line),
            When::Certain {
                possibly: false,
                ..
            }
        )
    }

    /// **Who `@s` is on a line**: the selector of the line's own `execute as`
    /// clause where it has one, else the function's executor.
    pub fn executor(&self, function: &str, line: usize) -> BTreeSet<Who> {
        if let Some(w) = self.line_executor.get(&(function.to_string(), line)) {
            return BTreeSet::from([w.clone()]);
        }
        self.functions
            .get(function)
            .map(|f| f.executor.clone())
            .unwrap_or_default()
    }
}

/// **Every `run` effect of a campaign, by its pointer, with whom it
/// addresses** (spec-0148 §2.2): every effect `plan::for_each_gate_effect`
/// walks, at the pointer the path's firing of it is keyed by
/// (`plan::RunFiring::at`). The one list of `run` doors every reading of
/// when a line runs takes.
pub fn run_doors(c: &delvewright_dsl::Campaign) -> Vec<RunDoor> {
    let mut out = Vec::new();
    crate::compiler::plan::for_each_gate_effect(c, &mut |site, e| {
        let delvewright_dsl::Verb::Run { function, .. } = &e.verb else {
            return;
        };
        out.push(RunDoor {
            at: site.path.clone(),
            function: function.clone(),
            audience: run_audience(e),
        });
    });
    out
}

/// **Whom a `run` effect addresses** (spec-0144 §9, spec-0148 §2.2): no
/// `audience` and no `in` runs once with the bundle's own source; the party
/// with no `in`, once as each member; an `in`, an `actor` audience, once as
/// each player addressed; a body audience, once as each body named, by its
/// `body` id.
pub fn run_audience(e: &delvewright_dsl::QuestEffect) -> RunAudience {
    use delvewright_dsl::EffectAudience as A;
    match (&e.audience, &e.within) {
        (None, None) => RunAudience::Bundle,
        (Some(A::Party), None) => RunAudience::Party,
        (None | Some(A::Party | A::Actor), _) => RunAudience::Players,
        (Some(A::Wave(w)), _) => RunAudience::Bodies(vec![w.as_str().to_string()]),
        (Some(A::Body(a)), _) => RunAudience::Bodies(vec![a.as_str().to_string()]),
        (Some(A::Npc(n)), _) => RunAudience::Bodies(vec![n.as_str().to_string()]),
        (Some(A::Bodies(keys)), _) => RunAudience::Bodies(
            keys.iter()
                .map(|k| match k {
                    delvewright_dsl::BodyKey::Npc(n) => n.npc.as_str().to_string(),
                    delvewright_dsl::BodyKey::Actor(a) => a.actor.as_str().to_string(),
                })
                .collect(),
        ),
    }
}

/// Whether a `run` is itself certain (spec-0148 §2.2): no `audience` and no
/// `in`, or addressed to the party. A `run` addressed to players or bodies
/// runs once for each one there, and may run for none.
pub fn run_is_certain(e: &delvewright_dsl::QuestEffect) -> bool {
    matches!(run_audience(e), RunAudience::Bundle | RunAudience::Party)
}

/// The function path an id names in the program's namespace.
fn own<'s>(ns: &str, id: &'s str) -> Option<&'s str> {
    let (n, p) = id.split_once(':')?;
    (n == ns).then_some(p)
}

/// Who a clause runs as by the clauses before it: the last `execute as`,
/// `execute on` or `execute summon` before `upto`.
fn as_clause(parse: &Parse, upto: usize, line: &Line<'_>) -> Option<Who> {
    let mut who = None;
    for c in &parse.clauses[..upto] {
        if c.starts_with(&["execute", "as"]) {
            let tok = c.arg("targets").unwrap_or("").to_string();
            let body = line
                .names
                .iter()
                .find(|p| {
                    p.name.kind == NameKind::Body && line.text.get(p.at.clone()) == Some(&tok)
                })
                .map(|p| p.name.id.clone());
            who = Some(match body {
                Some(id) => Who::Body(id),
                None => Who::Selected(tok),
            });
        } else if c.starts_with(&["execute", "on"]) || c.starts_with(&["execute", "summon"]) {
            who = Some(Who::Anything);
        }
    }
    who
}

/// The functions a tag value list reaches, nested tags followed.
fn tag_members(p: &Program<'_>, tag: &str, seen: &mut BTreeSet<String>) -> Vec<String> {
    if !seen.insert(tag.to_string()) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for v in p.tags.get(tag).into_iter().flatten() {
        match v.strip_prefix('#') {
            Some(t) => {
                if let Some(t) = own(&p.ns, t) {
                    out.extend(tag_members(p, t, seen));
                }
            }
            None => out.extend(own(&p.ns, v).map(str::to_string)),
        }
    }
    out
}

/// An edge of the call graph.
#[derive(serde::Serialize, serde::Deserialize)]
struct Edge {
    from: String,
    to: String,
    line: usize,
    kind: EdgeKind,
    executor: Caller,
}

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum EdgeKind {
    /// `function f`, bare, on a certain line.
    CertainCall,
    /// Any other call: under a guard, with arguments, `execute if function`.
    Call,
    /// Through a function tag.
    Tag,
    /// `schedule function`.
    Schedule,
}

/// **Read the certainty of every function of `p`** (spec-0148 §2.2).
pub fn certainty(p: &Program<'_>, tree: &CommandTree) -> Certainty {
    let mut out = Certainty::default();
    let mut edges: Vec<Edge> = Vec::new();
    for f in &p.functions {
        let mut st = Standing::default();
        let mut returned: Option<usize> = None;
        for (n, line) in &f.lines {
            let parses = tree.parse_line(line.text).unwrap_or_default();
            if parses.is_empty() {
                continue;
            }
            let shape = parses.iter().all(|q| alone(q, line));
            let why = if line.is_macro() {
                Some(Why::Macro)
            } else if let Some(r) = returned {
                Some(Why::AfterReturn(r))
            } else if !shape {
                Some(Why::Guarded)
            } else {
                None
            };
            st.lines.insert(*n, why);
            for q in &parses {
                if let Some(w) = as_clause(q, q.clauses.len(), line) {
                    out.line_executor.insert((f.path.clone(), *n), w);
                }
                for (i, c) in q.clauses.iter().enumerate() {
                    let who = match as_clause(q, i, line) {
                        Some(w) => Caller::Is(w),
                        None => Caller::Inherit(f.path.clone()),
                    };
                    let mut edge = |to: String, kind: EdgeKind, executor: Caller| {
                        edges.push(Edge {
                            from: f.path.clone(),
                            to,
                            line: *n,
                            kind,
                            executor,
                        })
                    };
                    let (callee, kind) = if c.starts_with(&["function", "name"]) {
                        let bare = c.is(&["function", "name"]);
                        let k = if bare && why.is_none() {
                            EdgeKind::CertainCall
                        } else {
                            EdgeKind::Call
                        };
                        (c.arg("name"), k)
                    } else if c.starts_with(&["execute", "if", "function", "name"])
                        || c.starts_with(&["execute", "unless", "function", "name"])
                    {
                        (c.arg("name"), EdgeKind::Call)
                    } else if c.starts_with(&["schedule", "function", "function"]) {
                        let Some(id) = c
                            .steps
                            .iter()
                            .find(|s| s.parser() == Some("minecraft:function"))
                            .map(|s| s.token())
                        else {
                            continue;
                        };
                        let targets = match id.strip_prefix('#') {
                            Some(t) => own(&p.ns, t)
                                .map(|t| tag_members(p, t, &mut BTreeSet::new()))
                                .unwrap_or_default(),
                            None => own(&p.ns, id).map(str::to_string).into_iter().collect(),
                        };
                        for to in targets {
                            edge(to, EdgeKind::Schedule, Caller::Is(Who::Nobody));
                        }
                        continue;
                    } else {
                        continue;
                    };
                    let Some(id) = callee else {
                        continue;
                    };
                    match id.strip_prefix('#') {
                        Some(t) => {
                            if let Some(t) = own(&p.ns, t) {
                                for to in tag_members(p, t, &mut BTreeSet::new()) {
                                    edge(to, EdgeKind::Tag, who.clone());
                                }
                            }
                        }
                        None => {
                            if let Some(to) = own(&p.ns, id) {
                                edge(to.to_string(), kind, who.clone());
                            }
                        }
                    }
                }
                if q.clauses.iter().any(|c| c.starts_with(&["return"])) && returned.is_none() {
                    returned = Some(*n);
                }
            }
        }
        out.functions.insert(f.path.clone(), st);
    }
    // Entries from outside the functions.
    let mut roots: BTreeSet<String> = BTreeSet::new();
    let entry = |out: &mut Certainty, to: &str, e: Entry| {
        if let Some(st) = out.functions.get_mut(to) {
            st.entries.insert(e);
        }
    };
    for r in &p.runs {
        let certain = matches!(r.audience, RunAudience::Bundle | RunAudience::Party);
        let whos: Vec<Who> = match &r.audience {
            RunAudience::Bundle => vec![Who::Bundle],
            RunAudience::Party | RunAudience::Players => vec![Who::Member],
            RunAudience::Bodies(ids) => ids.iter().map(|i| Who::Body(i.clone())).collect(),
        };
        roots.insert(r.function.clone());
        for w in whos {
            entry(
                &mut out,
                &r.function,
                Entry {
                    way: Way::Run(r.at.clone()),
                    certain,
                    executor: Caller::Is(w),
                },
            );
        }
    }
    for (file, id) in &p.rewards {
        if let Some(to) = own(&p.ns, id) {
            roots.insert(to.to_string());
            entry(
                &mut out,
                to,
                Entry {
                    way: Way::Advancement(file.clone()),
                    certain: false,
                    executor: Caller::Is(Who::Member),
                },
            );
        }
    }
    for (file, id) in &p.enchantments {
        if let Some(to) = own(&p.ns, id) {
            roots.insert(to.to_string());
            entry(
                &mut out,
                to,
                Entry {
                    way: Way::Enchantment(file.clone()),
                    certain: false,
                    executor: Caller::Is(Who::Anything),
                },
            );
        }
    }
    // Reachability over every edge, for the self-scheduling loops.
    let mut succ: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for e in &edges {
        succ.entry(&e.from).or_default().insert(&e.to);
    }
    let reach_from = |start: &str| -> BTreeSet<String> {
        let mut seen: BTreeSet<String> = BTreeSet::from([start.to_string()]);
        let mut stack = vec![start.to_string()];
        while let Some(f) = stack.pop() {
            for n in succ.get(f.as_str()).into_iter().flatten() {
                if seen.insert(n.to_string()) {
                    stack.push(n.to_string());
                }
            }
        }
        seen
    };
    let mut loops: BTreeSet<String> = BTreeSet::new();
    for e in edges.iter().filter(|e| e.kind == EdgeKind::Schedule) {
        // Every function on a cycle through this schedule edge.
        let after = reach_from(&e.to);
        if !after.contains(&e.from) {
            continue;
        }
        for f in after {
            if reach_from(&f).contains(&e.from) {
                loops.insert(f);
            }
        }
    }
    for e in &edges {
        let certain = e.kind == EdgeKind::CertainCall && !loops.contains(&e.from);
        let way = match e.kind {
            EdgeKind::CertainCall | EdgeKind::Call => Way::Call {
                from: e.from.clone(),
                line: e.line,
            },
            EdgeKind::Tag => Way::Tag {
                from: e.from.clone(),
                line: e.line,
            },
            EdgeKind::Schedule => Way::Schedule {
                from: e.from.clone(),
                line: e.line,
            },
        };
        entry(
            &mut out,
            &e.to,
            Entry {
                way,
                certain,
                executor: e.executor.clone(),
            },
        );
    }
    for f in &loops {
        if let Some(st) = out.functions.get_mut(f) {
            st.loops = true;
        }
    }
    // Reached: from the roots along every edge.
    let mut reached: BTreeSet<String> = BTreeSet::new();
    for r in &roots {
        reached.extend(reach_from(r));
    }
    for (path, st) in out.functions.iter_mut() {
        st.reached = reached.contains(path);
    }
    // The three joins, to their fixed point: certain `run`s, whether it may run
    // otherwise, and who it runs as.
    let keys: Vec<String> = out.functions.keys().cloned().collect();
    loop {
        let mut changed = false;
        for k in &keys {
            let st = &out.functions[k];
            let mut certain_from = st.certain_from.clone();
            let mut possibly = st.possibly;
            let mut executor = st.executor.clone();
            for e in &st.entries {
                let caller = match &e.way {
                    Way::Call { from, .. } | Way::Tag { from, .. } | Way::Schedule { from, .. } => {
                        match out.functions.get(from) {
                            Some(c) if c.reached => Some(c),
                            _ => continue,
                        }
                    }
                    _ => None,
                };
                match (&e.way, caller) {
                    (Way::Run(at), _) if e.certain => {
                        certain_from.insert(at.clone());
                    }
                    (_, Some(c)) if e.certain => {
                        certain_from.extend(c.certain_from.iter().cloned());
                        possibly |= c.possibly;
                    }
                    _ => possibly = true,
                }
                match &e.executor {
                    Caller::Is(w) => {
                        executor.insert(w.clone());
                    }
                    Caller::Inherit(from) => {
                        if let Some(c) = out.functions.get(from) {
                            executor.extend(c.executor.iter().cloned());
                        }
                    }
                }
            }
            let st = out.functions.get_mut(k).expect("a key of the map");
            if st.certain_from != certain_from || st.possibly != possibly || st.executor != executor
            {
                st.certain_from = certain_from;
                st.possibly = possibly;
                st.executor = executor;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    for st in out.functions.values_mut() {
        if st.loops {
            st.certain_from.clear();
            st.possibly = true;
        }
    }
    out
}

#[cfg(test)]
pub(crate) mod tests {
    use super::super::names::Placed;
    use super::super::reading::test_expand;
    use super::*;

    /// A test program's functions, expanded: `(path, [(number, text, names)])`.
    pub(crate) type Store = Vec<(String, Vec<(usize, String, Vec<Placed>)>)>;

    /// Expand every function's lines as the build does.
    pub(crate) fn store(fns: &[(&str, &str)]) -> Store {
        fns.iter()
            .map(|(path, body)| {
                let lines = body
                    .lines()
                    .enumerate()
                    .map(|(i, l)| {
                        let (t, n) = test_expand(l);
                        (i + 1, t, n)
                    })
                    .collect();
                (path.to_string(), lines)
            })
            .collect()
    }

    /// A program over a store.
    pub(crate) fn program<'a>(s: &'a Store, runs: &[(&str, &str, RunAudience)]) -> Program<'a> {
        Program {
            ns: "isle".to_string(),
            functions: s
                .iter()
                .map(|(path, lines)| Function {
                    path: path.clone(),
                    lines: lines
                        .iter()
                        .map(|(n, t, names)| (*n, Line { text: t, names }))
                        .collect(),
                })
                .collect(),
            runs: runs
                .iter()
                .map(|(at, f, a)| RunDoor {
                    at: at.to_string(),
                    function: f.to_string(),
                    audience: a.clone(),
                })
                .collect(),
            ..Program::default()
        }
    }

    const WRITE: &str = "setblock {{pos:anchor/a}} minecraft:stone";

    /// **Certainty, one function per row of spec-0148 §3** (acceptance 4): a
    /// bare write line is certain; the same after `execute if`, after `execute
    /// as`, after a `return`, as a macro line, in a function called under
    /// `execute if`, scheduled, or named by a function tag is not; `execute
    /// positioned {{pos:…}} run` keeps it certain; a chain of certain calls
    /// carries it; a function that schedules itself is uncertain throughout; a
    /// function nothing reaches is unreached.
    #[test]
    fn each_row_of_the_dating_table_reads_as_it_says() {
        let w = WRITE;
        let s = store(&[
            (
                "root",
                "function {{own:bare}}\nfunction {{own:positioned}}\nfunction {{own:guarded_if}}\nfunction {{own:guarded_as}}\nfunction {{own:returns}}\nfunction {{own:macro}}\nexecute if score #x isle.s matches 1 run function {{own:called_if}}\nschedule function {{own:scheduled}} 1t\nfunction #isle:all\nfunction {{own:mid}}\nfunction {{own:loops}}",
            ),
            ("bare", w),
            (
                "positioned",
                "execute positioned {{pos:anchor/a}} run setblock ~ ~1 ~ minecraft:stone",
            ),
            (
                "guarded_if",
                &format!("execute if score #x isle.s matches 1 run {w}"),
            ),
            ("guarded_as", &format!("execute as @a run {w}")),
            (
                "returns",
                &format!("execute if score #x isle.s matches 1 run return 0\n{w}"),
            ),
            ("macro", "$setblock {{pos:anchor/a}} $(block)"),
            ("called_if", w),
            ("scheduled", w),
            ("tagged", w),
            ("mid", "function {{own:leaf}}"),
            ("leaf", w),
            (
                "loops",
                &format!("{w}\nschedule function {{{{own:loops}}}} 20t"),
            ),
            ("unreached", w),
        ]);
        let mut p = program(
            &s,
            &[("/quests/0/on_complete/0", "root", RunAudience::Bundle)],
        );
        p.tags
            .insert("all".to_string(), vec!["isle:tagged".to_string()]);
        let c = certainty(&p, CommandTree::pinned());
        let runs = BTreeSet::from(["/quests/0/on_complete/0".to_string()]);
        let certain = When::Certain {
            runs: runs.clone(),
            possibly: false,
        };
        let rows: Vec<(&str, usize, When)> = vec![
            ("bare", 1, certain.clone()),
            ("positioned", 1, certain.clone()),
            ("leaf", 1, certain.clone()),
            ("guarded_if", 1, When::Uncertain(Some(Why::Guarded))),
            ("guarded_as", 1, When::Uncertain(Some(Why::Guarded))),
            ("returns", 2, When::Uncertain(Some(Why::AfterReturn(1)))),
            ("macro", 1, When::Uncertain(Some(Why::Macro))),
            ("called_if", 1, When::Uncertain(None)),
            ("scheduled", 1, When::Uncertain(None)),
            ("tagged", 1, When::Uncertain(None)),
            ("loops", 1, When::Uncertain(Some(Why::Loops))),
            ("unreached", 1, When::Unreached),
        ];
        for (f, n, want) in &rows {
            assert_eq!(&c.when(f, *n), want, "{f}:{n}");
        }
        println!(
            "certainty: {} function(s), one per row of spec-0148 §3, read as the table says",
            rows.len()
        );
        assert!(c.functions["called_if"].possibly && c.functions["called_if"].reached);
        assert!(c.functions["scheduled"].executor.contains(&Who::Nobody));
        assert!(!c.functions["unreached"].reached);
        // The same root under an `execute if` of its own `run`'s line is not the
        // root's: a `run` addressed to players is not certain.
        let s2 = store(&[("f", w)]);
        let p2 = program(&s2, &[("/x", "f", RunAudience::Players)]);
        assert_eq!(
            certainty(&p2, CommandTree::pinned()).when("f", 1),
            When::Uncertain(None)
        );
        let p3 = program(&s2, &[("/x", "f", RunAudience::Party)]);
        assert!(matches!(
            certainty(&p3, CommandTree::pinned()).when("f", 1),
            When::Certain { .. }
        ));
    }

    /// **The executor** (spec-0148 §2.2, U6): the join over every way in, read
    /// where it is one reading.
    #[test]
    fn the_executor_is_the_join_over_every_way_in() {
        let s = store(&[
            ("party", "kill @s"),
            ("bodies", "kill @s"),
            ("bundle", "kill @s"),
            ("both", "kill @s"),
            ("sched", "kill @s"),
            (
                "caller",
                "function {{own:callee}}\nexecute as {{body:actor/guard}} run function {{own:asbody}}",
            ),
            ("callee", "kill @s"),
            ("asbody", "kill @s"),
            ("line_as", "execute as @e[tag=isle_crab] run kill @s"),
            ("starter", "schedule function {{own:sched}} 1t"),
        ]);
        let mut p = program(
            &s,
            &[
                ("/a", "party", RunAudience::Party),
                (
                    "/b",
                    "bodies",
                    RunAudience::Bodies(vec!["wave/w".to_string()]),
                ),
                ("/c", "bundle", RunAudience::Bundle),
                ("/d", "both", RunAudience::Party),
                (
                    "/e",
                    "both",
                    RunAudience::Bodies(vec!["wave/w".to_string()]),
                ),
                ("/f", "caller", RunAudience::Players),
                ("/g", "line_as", RunAudience::Bundle),
                ("/h", "starter", RunAudience::Bundle),
            ],
        );
        p.rewards
            .push(("advancement/x.json".to_string(), "isle:party".to_string()));
        let c = certainty(&p, CommandTree::pinned());
        let read = |f: &str, n: usize| read_executor(&c.executor(f, n)).cloned();
        assert_eq!(
            read("party", 1),
            Some(Who::Member),
            "a run to the party and a reward"
        );
        assert_eq!(read("bodies", 1), Some(Who::Body("wave/w".to_string())));
        assert_eq!(read("bundle", 1), None, "the bundle's source is not read");
        assert_eq!(read("both", 1), None, "two ways that disagree");
        assert_eq!(read("sched", 1), Some(Who::Nobody));
        assert_eq!(read("callee", 1), Some(Who::Member), "the caller's own");
        assert_eq!(
            read("asbody", 1),
            Some(Who::Body("actor/guard".to_string()))
        );
        assert_eq!(
            read("line_as", 1),
            Some(Who::Selected("@e[tag=isle_crab]".to_string())),
            "the line's own `execute as`"
        );
        let mut q = program(&s, &[]);
        q.enchantments
            .push(("enchantment/x.json".to_string(), "isle:party".to_string()));
        let c = certainty(&q, CommandTree::pinned());
        assert_eq!(read_executor(&c.executor("party", 1)), None, "anything");
        assert!(c.functions["party"].executor.contains(&Who::Anything));
    }
}
