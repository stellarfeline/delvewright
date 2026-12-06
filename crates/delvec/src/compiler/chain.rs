//! A tick's command chain stays under the game's limit (`DW0984`).
//!
//! The pinned game runs a function, and everything it calls in the same tick,
//! in one execution context with a command quota of the
//! `max_command_sequence_length` gamerule, default [`MAX_COMMAND_SEQUENCE_LENGTH`]
//! [cited — `GameRules.MAX_COMMAND_SEQUENCE_LENGTH`, read from the pinned server
//! jar's bytes]. When the quota runs out the server logs `Command execution
//! stopped due to limit` and drops the rest of the queue: the function stops
//! part-way, with no error any proof reads. Every root has its own context —
//! each `#minecraft:tick` / `#minecraft:load` entry, each scheduled function,
//! each advancement reward — and a `function` call runs its callee inside the
//! caller's.
//!
//! What costs a unit of quota [cited — `ExecutionContext.incrementCost`'s three
//! callers in the pinned bytes]: each `execute` sub-command stage that carries a
//! redirect modifier (`BuildContexts.execute`, once per stage), each command the
//! chain ends in (`ExecuteCommand.execute`, once per executing source), and each
//! function call (`CallFunction.execute`, once per executing source) — whose
//! body's commands then cost their own.
//!
//! [`measure`] reads the shipped tree and states, for every function, its
//! **chain**: one for the call, plus every line's cost, where a line costs its
//! `execute` stages once (every `execute` sub-command clause of the line's
//! parse that ends in a redirect, as [`CommandTree::parse_line`] walks it), and
//! its final command, or a called
//! function's chain, once per source its forks leave. The chain is measured at
//! a full party ([`PARTY`]): a fork over the players (`execute as @a …`) runs
//! its tail once per player, a fork over other entities once per entity its
//! selector's `limit` admits, and a fork whose selector states no bound (`@e`
//! with no `limit`, `on passengers`) once per source the game's fork limit
//! lets a stage leave ([`MOST_SOURCES`]) — unless the selector requires one of
//! the engine's own body tags whose population the build declares and the tree
//! confirms ([`populations`]), when the fork is that population. A function whose chain exceeds the
//! limit — or that reaches a call cycle no count bounds — refuses the build
//! ([`check`]); since a caller's chain contains its callee's, refusing every
//! function refuses every root.
//!
//! One cycle has a bound the bytes state: a **counted loop**, a function that
//! calls itself only under `if score <h> <o> matches ..<n>`, adds one to that
//! score unconditionally before the call and writes it nowhere else, and is
//! entered only from lines whose body last wrote the score with an
//! unconditional `scoreboard players set <h> <o> <k>`. It runs at most
//! `n - k + 1` times per entry ([`counted_loops`]), and its chain is that many
//! of its passes.
//!
//! The one-shot work that grows with the campaign — the world's block writes —
//! is the case this exists for. [`steps`] packs such a sequence into functions
//! each at most [`SETUP_STEP_BUDGET`], chained across ticks with `schedule
//! function`, so no tick runs more than one of them.
//!
//! The work every tick repeats cannot move to a later tick, and it grows with
//! the campaign too (its waves, actors, triggers, objectives). The quota is
//! read from the gamerule when a context is created
//! (`Commands.executeCommandInContext`), so the build states what its own
//! sources need: [`declare`] measures the delve's datapack and, when a source
//! outside `load` needs more than the default, writes `gamerule
//! max_command_sequence_length <its longest chain>` as the first line of the
//! delve's `load`. Every context the game creates after that line — each tick
//! entry, each scheduled function, each reward, each command — then has that
//! quota; the `load` context that runs the line, and everything it calls, does
//! not, and is held to the default. [`check`] reads the declaration back off
//! the shipped `load` and judges every function against the limit of the
//! context it runs in.

use std::collections::{BTreeMap, BTreeSet};

use delvewright_dsl::wave::MAX_PARTY;
use delvewright_dsl::{DwCode, ExitTier};

use crate::compiler::commands::{Clause, ClauseEnd, CommandTree, Parse, Selector};
use crate::compiler::emit::BuildOutput;

delvewright_dsl::dw_code! {
    /// `DW0984`: a shipped function's command chain — its own commands and
    /// every function it calls in the same tick — could exceed the
    /// `max_command_sequence_length` of the context it runs in (the default
    /// inside a `load`, the quota the build declares elsewhere), so the server
    /// would stop it part-way. An **engine self-check** where only emitted
    /// functions are in the chain, whose bound the emitter owes; the author's
    /// where the chain holds a function the campaign's `content/` shipped,
    /// named by its file.
    pub const DW_CHAIN_OVER_LIMIT: DwCode = DwCode::new("DW0984", ExitTier::Build, Kind::Validity);
}

/// The pinned game's default `max_command_sequence_length`: the command quota
/// of one execution context [cited — `GameRules.MAX_COMMAND_SEQUENCE_LENGTH`,
/// `ldc 65536`, in the pinned 1.21.11 server jar].
pub const MAX_COMMAND_SEQUENCE_LENGTH: u64 = 65_536;

/// The most quota one step of a split one-shot sequence may cost: a quarter of
/// the limit. The first step runs inside the tick that starts it, beside the
/// tick function's own commands; the rest is theirs, and [`check`] proves the
/// sum on every build.
pub const SETUP_STEP_BUDGET: u64 = MAX_COMMAND_SEQUENCE_LENGTH / 4;

/// The gamerule that sets one execution context's command quota.
pub const SEQUENCE_RULE: &str = "max_command_sequence_length";

/// The most a build may declare: the gamerule is an `int`.
const RULE_MAX: u64 = i32::MAX as u64;

/// The delve's own datapack, whose `load` carries the declaration.
const DELVE_PACK: &str = "datapack/";

/// The PackTest pack's root in the tree: it states the quota its own
/// functions need in a `load` of its own (spec-0151 §2).
const PACKTEST_PACK: &str = "packtest-datapack/";

/// The function the PackTest pack's `load` names to state its quota.
pub const PACKTEST_QUOTA_FN: &str = "packtest_load/quota";

/// The first world-build step's function name; step `k` (from 2) is
/// `world_build_<k>` ([`build_step_fn`]).
pub const BUILD_STEP_FN: &str = "world_build";

/// The function name of world-build step `k`, counted from 0.
pub fn build_step_fn(k: usize) -> String {
    if k == 0 {
        BUILD_STEP_FN.to_string()
    } else {
        format!("{BUILD_STEP_FN}_{}", k + 1)
    }
}

/// The first ground step's function name: the areas' own mass, written before
/// any template is placed; step `k` (from 2) is `world_ground_<k>`
/// ([`ground_step_fn`]).
pub const GROUND_STEP_FN: &str = "world_ground";

/// The ground's chunk gate: counts the chunks the areas' mass reaches, and
/// starts the first ground step once every one is loaded.
pub const GROUND_VERIFY_FN: &str = "ground_verify";

/// The function name of ground step `k`, counted from 0.
pub fn ground_step_fn(k: usize) -> String {
    if k == 0 {
        GROUND_STEP_FN.to_string()
    } else {
        format!("{GROUND_STEP_FN}_{}", k + 1)
    }
}

/// Is `name` (a function path) a step of the world's one-shot build — a
/// ground step or a world-build step?
/// Whether a function's path in a tree is one of the build's placement
/// steps (a `build_step` or `ground_step`, numbered or not): each runs on a
/// tick of its own on a fresh server, so their count bounds the ticks the
/// placement chain takes (spec-0149 §3, a trial's load allowance).
pub(crate) fn is_build_step_path(path: &str) -> bool {
    function_id(path).is_some_and(|id| id.split_once(':').is_some_and(|(_, n)| is_build_step(n)))
}

fn is_build_step(name: &str) -> bool {
    [BUILD_STEP_FN, GROUND_STEP_FN].iter().any(|stem| {
        name == *stem
            || name
                .strip_prefix(stem)
                .and_then(|r| r.strip_prefix('_'))
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    })
}

/// The party every chain is measured at: the most players a delve is made
/// for ([`MAX_PARTY`]), so a quota measured here holds for every party.
pub const PARTY: u64 = MAX_PARTY as u64;

/// The pinned game's default `max_command_forks`: a stage that would leave
/// this many sources or more stops the line with `command.forkLimit` instead
/// [cited — `BuildContexts.execute` compares the sources gathered so far plus
/// the next source's against `ExecutionContext.forkLimit` before it adds them;
/// `GameRules.MAX_COMMAND_FORKS`, `ldc 65536`].
pub const MAX_COMMAND_FORKS: u64 = 65_536;

/// The most sources any `execute` stage leaves: one fewer than the fork
/// limit, whatever the selectors answer with.
pub const MOST_SOURCES: u64 = MAX_COMMAND_FORKS - 1;

/// The most entities that carry each of the engine's own tags at once, by
/// tag: what a fork over a selector that requires the tag leaves.
pub type Populations = BTreeMap<String, u64>;

/// Where the build declares its tags' populations: a ledger of the tree,
/// `{"tags": {"<tag>": <n>, …}}`, written by the emitter from the bodies it
/// declares (`emit::actor::tag_populations`) before anything measures a
/// chain.
pub const POPULATION_LEDGER: &str = "validation/tag-population.json";

/// The populations the tree declares ([`POPULATION_LEDGER`]), each held to
/// the tree before a fork is bounded by it: a declared tag is **confirmed**
/// when every line of every shipped function that can give an entity the tag
/// is a `summon` of one entity that carries it, in one of the three shapes
/// that keep the declared count — guarded by `unless entity` on a tag the
/// summoned entity itself carries, so it stands only when no other does;
/// after an unconditional removal of every entity carrying the tag earlier in
/// the same function; or at one entity of a tag a later line of the same
/// function removes, which replaces that entity — and no line adds the tag
/// with `tag … add`, carries it in any other command, or names it in a macro
/// line. A tag that is not confirmed is returned with why, and a fork over it
/// stays at the game's fork limit. Only a tag under the engine's prefix is
/// read: no authored line may write one (`DW1150`).
pub fn populations(out: &BuildOutput) -> (Populations, Vec<(String, String)>) {
    let declared: Populations = out
        .get(POPULATION_LEDGER)
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(b).ok())
        .and_then(|v| v["tags"].as_object().cloned())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(t, n)| Some((t, n.as_u64()?)))
        .collect();
    populations_of(out, &declared)
}

/// [`populations`] over the populations `declared` states, as the build
/// derives them (`emit::actor::tag_populations`), each held to `out`.
pub fn populations_of(
    out: &BuildOutput,
    declared: &Populations,
) -> (Populations, Vec<(String, String)>) {
    let declared: Populations = declared
        .iter()
        .filter(|(t, _)| t.starts_with(crate::compiler::reserved::TAG_PREFIX))
        .map(|(t, n)| (t.clone(), *n))
        .collect();
    let bodies: Vec<Vec<&str>> = out
        .iter()
        .filter(|(p, _)| function_id(p).is_some())
        .filter_map(|(_, b)| std::str::from_utf8(b).ok())
        .map(|b| b.lines().map(str::trim).collect())
        .collect();
    let mut confirmed = Populations::new();
    let mut refused = Vec::new();
    for (tag, n) in declared {
        match bodies.iter().find_map(|body| unkept(&tag, body)) {
            None => {
                confirmed.insert(tag, n);
            }
            Some(why) => refused.push((tag, why)),
        }
    }
    (confirmed, refused)
}

/// Does `line` remove, unconditionally, every entity that carries `tag`: a
/// `kill` of them, or the merge that strips their tags (`emit::removal`)?
fn removes(line: &str, tag: &str) -> bool {
    line == format!("kill @e[tag={tag}]")
        || line.starts_with(&format!(
            "execute as @e[tag={tag}] run data merge entity @s {{Tags:["
        )) && !line.contains(&format!("\"{tag}\""))
}

/// Why `body` does not keep `tag`'s population, or `None` when every line of
/// it that can give an entity the tag is one of [`populations`]' shapes.
fn unkept(tag: &str, body: &[&str]) -> Option<String> {
    let quoted = format!("\"{tag}\"");
    for (i, line) in body.iter().enumerate() {
        // Every reason below needs the line to name the tag: a token is the
        // line's own text, so a line without it is passed unparsed.
        if !line.contains(tag) {
            continue;
        }
        if line.starts_with('$') {
            return Some(format!("the macro line `{line}` names it"));
        }
        let parses = CommandTree::pinned().parse_line(line).unwrap_or_default();
        let adds = parses.iter().any(|p| {
            p.clauses.iter().any(|c| {
                c.path().first() == Some(&"tag")
                    && c.path().contains(&"add")
                    && c.arg("name") == Some(tag)
            })
        });
        if adds {
            return Some(format!("`{line}` adds it to whatever it selects"));
        }
        if !line.contains(&quoted) {
            continue;
        }
        let Some(parse) = parses.first().filter(|_| parses.len() == 1) else {
            return Some(format!("`{line}` carries it, and is not one parse"));
        };
        if parse.last().path().first() != Some(&"summon") {
            return Some(format!("`{line}` carries it, and is no `summon`"));
        }
        if cost_of(parse, &Populations::new()).sources(PARTY) != 1 {
            return Some(format!("`{line}` summons it from more than one source"));
        }
        let selectors = |path: &[&str], arg: &str| -> Vec<Selector<'_>> {
            parse
                .clauses
                .iter()
                .filter(|c| c.is(path))
                .filter_map(|c| c.arg(arg))
                .filter_map(Selector::read)
                .collect()
        };
        let guarded = selectors(&["execute", "unless", "entity", "entities"], "entities")
            .iter()
            .any(|s| {
                s.required_tags()
                    .any(|g| line.contains(&format!("\"{g}\"")))
            });
        let reset = body[..i].iter().any(|l| removes(l, tag));
        let replaces = selectors(&["execute", "at", "targets"], "targets")
            .iter()
            .filter(|s| s.limit() == Some(1))
            .any(|s| {
                s.required_tags()
                    .any(|p| body[i + 1..].iter().any(|l| removes(l, p)))
            });
        if !(guarded || reset || replaces) {
            return Some(format!(
                "`{line}` summons it with no guard, no removal before it and no replacement"
            ));
        }
    }
    None
}

/// How many executing sources a forking `execute` stage leaves for the rest
/// of the line.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub enum Fork {
    /// Over the players: never more than the party, and never more than the
    /// selector's `limit` when it states one.
    Players {
        /// The selector's `limit` (`@p` and `@r` default to one).
        limit: Option<u64>,
    },
    /// Over at most this many entities, whatever the party: a selector's
    /// stated `limit`.
    AtMost(u64),
    /// Over the bodies that carry one of the engine's own tags: never more
    /// than the population the build declares for the tag and the tree
    /// confirms ([`populations`]).
    Bodies {
        /// The tag the selector requires.
        tag: String,
        /// The most entities that carry it at once.
        bound: u64,
    },
    /// Over a count no reading of the bytes bounds, with why: the game's
    /// fork limit bounds it ([`MOST_SOURCES`]).
    AtTheForkLimit(String),
}

impl Fork {
    /// The sources the fork makes of one source at a party of `party`.
    pub fn at(&self, party: u64) -> u64 {
        match self {
            Fork::Players { limit } => limit.map_or(party, |l| l.min(party)),
            Fork::AtMost(n) => *n,
            Fork::Bodies { bound, .. } => *bound,
            Fork::AtTheForkLimit(_) => MOST_SOURCES,
        }
    }
}

/// The fork an entity argument makes: a name or a UUID is one entity, `@s`
/// the source itself, a player selector at most the party, any other
/// selector its stated `limit` or the population of an engine tag it requires
/// (`pops`, the confirmed [`populations`]), whichever is less, and a selector
/// that states neither the game's fork limit.
pub fn selector_fork(token: &str, pops: &Populations) -> Option<Fork> {
    if token.contains("$(") {
        return Some(Fork::AtTheForkLimit(format!(
            "`{token}` is a macro argument, which names its entities at run time"
        )));
    }
    // A player name or a UUID: one entity.
    let sel = Selector::read(token)?;
    let limit = sel.limit();
    let fork = match sel.kind {
        "@s" => return None,
        "@p" | "@r" => Fork::Players {
            limit: Some(limit.unwrap_or(1)),
        },
        "@a" => Fork::Players { limit },
        "@n" => Fork::AtMost(limit.unwrap_or(1)),
        "@e" if sel.is_player_type() => Fork::Players { limit },
        "@e" => match (limit, populated(&sel, pops)) {
            (limit, Some((tag, bound))) if limit.is_none_or(|n| bound < n) => {
                Fork::Bodies { tag, bound }
            }
            (Some(n), _) => Fork::AtMost(n),
            (None, _) => Fork::AtTheForkLimit(format!(
                "`{token}` states no `limit` and no player `type`, so any number of entities may \
                 answer it"
            )),
        },
        _ => Fork::AtTheForkLimit(format!("`{token}` is no selector the pinned game knows")),
    };
    (fork != Fork::AtMost(1) && !matches!(fork, Fork::Bodies { bound: 1, .. })).then_some(fork)
}

/// The least population among the engine tags `sel` requires, with its tag.
fn populated(sel: &Selector<'_>, pops: &Populations) -> Option<(String, u64)> {
    sel.required_tags()
        .filter_map(|t| pops.get(t).map(|n| (t.to_string(), *n)))
        .min_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)))
}

/// The fork one `execute` sub-command clause makes: `as`, `at`, `positioned
/// as`, `rotated as` and `facing entity` fork over their entity argument, `on
/// passengers` over every passenger; every other stage keeps one source per
/// source.
fn fork_of(clause: &Clause, pops: &Populations) -> Option<Fork> {
    let path = clause.path();
    match path.as_slice() {
        ["execute", "as" | "at", "targets"]
        | ["execute", "positioned" | "rotated", "as", "targets"]
        | ["execute", "facing", "entity", "targets", ..] => {
            clause.arg("targets").and_then(|t| selector_fork(t, pops))
        }
        ["execute", "on", "passengers"] => Some(Fork::AtTheForkLimit(
            "`on passengers` forks over every passenger, which no reading bounds".to_string(),
        )),
        _ => None,
    }
}

/// One command line's cost: the quota its `execute` stages take, the forks
/// they make, and the function the line calls, if it ends in a call.
///
/// The stages are charged once whatever they fork into
/// (`BuildContexts.execute`); the command the line ends in, or the call, is
/// charged once per source the forks leave (`ExecuteCommand.execute`,
/// `CallFunction.execute`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct LineCost {
    /// Quota the line's `execute` stages take, once.
    pub stages: u64,
    /// The forks its stages make, in order.
    pub forks: Vec<Fork>,
    /// The function the line calls — `ns:path`, or `#ns:path` for a tag.
    pub calls: Option<String>,
}

impl LineCost {
    /// The sources the line's tail runs for at a party of `party`: the
    /// forks multiplied, and never more than the game's fork limit leaves
    /// after any stage.
    pub fn sources(&self, party: u64) -> u64 {
        self.forks
            .iter()
            .fold(1u64, |n, f| n.saturating_mul(f.at(party)).min(MOST_SOURCES))
    }

    /// The quota the line spends itself at a party of `party` — its stages,
    /// and its final command once per source — a call's callee excepted.
    pub fn own(&self, party: u64) -> u64 {
        self.stages.saturating_add(self.sources(party))
    }

    /// Why the line's count is bounded by the game's fork limit alone, when
    /// it is.
    pub fn at_the_fork_limit(&self) -> Option<&str> {
        self.forks.iter().find_map(|f| match f {
            Fork::AtTheForkLimit(why) => Some(why.as_str()),
            _ => None,
        })
    }
}

/// The cost of one parse of a line.
///
/// Each `execute` sub-command clause that ends in a redirect is one stage
/// (`BuildContexts.execute` charges a stage once, whatever it forks into), and
/// so is a `return run`; a terminal `execute if …` clause is the command the
/// line ends in. The line calls a function when its last clause is `function`.
fn cost_of(parse: &Parse, pops: &Populations) -> LineCost {
    let mut stages = 0u64;
    let mut forks = Vec::new();
    for clause in &parse.clauses {
        match clause.end {
            ClauseEnd::Redirect if clause.is_execute() => {
                stages += 1;
                forks.extend(fork_of(clause, pops));
            }
            ClauseEnd::Run if clause.is(&["return", "run"]) => stages += 1,
            _ => {}
        }
    }
    let last = parse.last();
    let calls = (last.path().first() == Some(&"function"))
        .then(|| last.arg("name").map(str::to_string))
        .flatten();
    LineCost {
        stages,
        forks,
        calls,
    }
}

/// One line read through the walk: its cost, and the parse it was taken
/// from — the most adverse of the line's parses, the one whose tail runs for
/// the most sources at a full party, then the one with the most stages. A
/// line the pinned tree does not parse (a PackTest-only command in the
/// validation overlay) is one command, with no fork and no call. `None` for a
/// blank line or a comment.
fn read_line(line: &str, pops: &Populations) -> Option<Line> {
    let parses = match CommandTree::pinned().parse_line(line) {
        Ok(p) if p.is_empty() => return None,
        Ok(p) => p,
        Err(_) => {
            return Some(Line {
                cost: LineCost {
                    stages: 0,
                    forks: Vec::new(),
                    calls: None,
                },
                parse: None,
            });
        }
    };
    let mut best: Option<(LineCost, Parse)> = None;
    for parse in parses {
        let cost = cost_of(&parse, pops);
        let worse = best
            .as_ref()
            .is_none_or(|(b, _)| (cost.sources(PARTY), cost.stages) > (b.sources(PARTY), b.stages));
        if worse {
            best = Some((cost, parse));
        }
    }
    best.map(|(cost, parse)| Line {
        cost,
        parse: Some(parse),
    })
}

/// The cost of one line, with no population declared; `None` for a blank
/// line or a comment.
pub fn line_cost(line: &str) -> Option<LineCost> {
    read_line(line, &Populations::new()).map(|l| l.cost)
}

/// Pack a one-shot sequence of lines that call no function into steps, each
/// costing at most `budget`, in order. An empty sequence is no steps.
pub fn steps(lines: &[String], budget: u64) -> Vec<Vec<String>> {
    let mut out: Vec<Vec<String>> = Vec::new();
    let mut cur: Vec<String> = Vec::new();
    let mut spent = 0u64;
    for line in lines {
        let cost = line_cost(line).map_or(0, |c| {
            debug_assert!(c.calls.is_none(), "a packed line calls nothing: {line}");
            c.own(PARTY)
        });
        if !cur.is_empty() && spent + cost > budget {
            out.push(std::mem::take(&mut cur));
            spent = 0;
        }
        cur.push(line.clone());
        spent += cost;
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// A function's measured chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Chain {
    /// The quota one call spends, from one executing source, at the party
    /// measured.
    Bounded(u64),
    /// The function reaches itself through calls in the same tick.
    Recursive,
}

impl Chain {
    fn bounded(&self) -> Option<u64> {
        match self {
            Chain::Bounded(n) => Some(*n),
            _ => None,
        }
    }
}

/// What [`measure`] read and found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChainLedger {
    /// Shipped functions measured.
    pub functions: usize,
    /// Of those, the counted loops: self-calls the bytes bound.
    pub counted_loops: usize,
    /// Of those, the world-build steps the delve's own datapack ships.
    pub build_steps: usize,
    /// The party every chain is measured at ([`PARTY`]).
    pub party: u64,
    /// Every function's chain at that party, by `ns:path`.
    pub chains: BTreeMap<String, Chain>,
    /// The longest bounded chain at one player, for the binding to set
    /// beside the party's.
    pub solo_longest: Option<(String, u64)>,
    /// The lines whose fork only the game's fork limit bounds, as
    /// `(function, why)`, in the functions' order.
    pub fork_limited: Vec<(String, String)>,
    /// The lines whose fork the population of an engine tag bounds.
    pub population_bound: usize,
    /// The populations the tree declares and confirms ([`populations`]).
    pub populations: Populations,
    /// The tags the tree declares a population for and does not confirm,
    /// with why: a fork over one stays at the game's fork limit.
    pub unconfirmed: Vec<(String, String)>,
    /// The quota the delve's `load` declares for every later context
    /// (`gamerule max_command_sequence_length <n>`), if it declares one.
    pub declared: Option<u64>,
    /// The quota each pack other than the delve's own declares in its own
    /// `load` (the PackTest pack, a trial pack), by the pack's root: it runs
    /// after the delve's, so a function that pack ships runs under it.
    pub pack_declared: BTreeMap<String, u64>,
    /// The pack each measured function is shipped by, `ns:path` → root.
    pub packs: BTreeMap<String, String>,
    /// The functions a `#minecraft:load` entry runs in its own context, with
    /// everything they call in it: held to the limit that stands before the
    /// declaration runs.
    pub load_rooted: BTreeSet<String>,
}

impl ChainLedger {
    /// The longest bounded chain: `(function, chain)`.
    pub fn longest(&self) -> Option<(&str, u64)> {
        longest(&self.chains)
    }

    /// The quota of every context created after the delve's `load` ran.
    pub fn limit(&self) -> u64 {
        self.declared.unwrap_or(MAX_COMMAND_SEQUENCE_LENGTH)
    }

    /// The quota of the context `f` runs in: a `load` context's stands before
    /// the declaration runs, so it is the default (or a lower declaration);
    /// every other context is created after it.
    pub fn limit_of(&self, f: &str) -> u64 {
        if self.load_rooted.contains(f) {
            self.limit().min(MAX_COMMAND_SEQUENCE_LENGTH)
        } else if let Some(n) = self.packs.get(f).and_then(|p| self.pack_declared.get(p)) {
            // A function of a pack beside the delve's (the PackTest pack, a
            // trial pack) runs on the server its own pack is loaded on, after
            // that pack's `load` stated the quota it needs.
            *n
        } else {
            self.limit()
        }
    }

    /// The quota the tree's sources need: the longest bounded chain of a
    /// function any of its datapacks ships that no `load` runs — the
    /// creator overlay and the PackTest pack run beside the delve's, under
    /// the quota the delve's `load` declares — or the default when that is
    /// more.
    pub fn need(&self) -> u64 {
        self.chains
            .iter()
            .filter(|(f, _)| !self.load_rooted.contains(*f))
            .filter_map(|(_, c)| c.bounded())
            .fold(MAX_COMMAND_SEQUENCE_LENGTH, u64::max)
    }

    /// [`Self::need`] of the functions the pack rooted at `pack` ships alone:
    /// the quota that pack's own `load` states.
    pub fn need_in(&self, pack: &str) -> u64 {
        self.chains
            .iter()
            .filter(|(f, _)| !self.load_rooted.contains(*f))
            .filter(|(f, _)| self.packs.get(*f).map(String::as_str) == Some(pack))
            .filter_map(|(_, c)| c.bounded())
            .fold(MAX_COMMAND_SEQUENCE_LENGTH, u64::max)
    }

    /// The functions that refuse: over the limit of the context they run in,
    /// recursive, or forking over a count nothing bounds.
    pub fn refused(&self) -> Vec<(&str, &Chain)> {
        self.chains
            .iter()
            .filter(|(f, c)| match c {
                Chain::Bounded(n) => *n > self.limit_of(f),
                Chain::Recursive => true,
            })
            .map(|(f, c)| (f.as_str(), c))
            .collect()
    }

    /// The ledger written to `validation/chain-length.json`.
    pub fn to_json(&self) -> serde_json::Value {
        let longest = self.longest();
        serde_json::json!({
            "limit": MAX_COMMAND_SEQUENCE_LENGTH,
            "declared_limit": self.declared,
            "load_rooted": self.load_rooted.len(),
            "step_budget": SETUP_STEP_BUDGET,
            "examined": self.functions,
            "counted_loops": self.counted_loops,
            "steps": self.build_steps,
            "party": self.party,
            "longest": longest.map(|(f, n)| serde_json::json!({ "function": f, "chain": n })),
            "longest_solo": self.solo_longest.as_ref().map(|(f, n)| serde_json::json!({ "function": f, "chain": n })),
            "refused": self.refused().iter().map(|(f, c)| serde_json::json!({
                "function": f,
                "chain": match c {
                    Chain::Bounded(n) => serde_json::json!(n),
                    Chain::Recursive => serde_json::json!("recursive"),
                },
            })).collect::<Vec<_>>(),
            "at_the_fork_limit": self.fork_limited.len(),
            "population_bound": self.population_bound,
            "populations": self.populations,
            "unconfirmed": self.unconfirmed.iter().map(|(t, why)| serde_json::json!({ "tag": t, "why": why })).collect::<Vec<_>>(),
            "fork_limit": MAX_COMMAND_FORKS,
            "quantifier": "per root, at a full party: a fork over the players multiplies its tail by the party, a fork over other entities by its selector's limit, or by the game's fork limit when it states none",
        })
    }

    /// The one-line binding statement a build prints.
    pub fn binding(&self) -> String {
        let (f, n) = self.longest().unwrap_or(("none", 0));
        let (sf, sn) = self
            .solo_longest
            .as_ref()
            .map_or(("none", 0), |(f, n)| (f.as_str(), *n));
        let limit = match self.declared {
            Some(d) => format!(
                "a limit of {d} the delve's `load` declares (`gamerule {SEQUENCE_RULE}`; \
                 {MAX_COMMAND_SEQUENCE_LENGTH} by default)"
            ),
            None => format!("the game's default limit of {MAX_COMMAND_SEQUENCE_LENGTH}"),
        };
        format!(
            "chain binding: {} shipped function(s) measured, {} counted loop(s), {} world-build \
             step(s); longest chain {n} (`{f}`) at a party of {} ({sn} (`{sf}`) at one player), \
             against {limit}, and {} function(s) a `load` runs against {}; {} line(s) fork over \
             entities only the game's fork limit of {MAX_COMMAND_FORKS} bounds, {} over the \
             bodies of an engine tag whose population the build declares ({} tag(s) confirmed, \
             {} not); {} refused (DW0984).",
            self.functions,
            self.counted_loops,
            self.build_steps,
            self.party,
            self.load_rooted.len(),
            self.limit().min(MAX_COMMAND_SEQUENCE_LENGTH),
            self.fork_limited.len(),
            self.population_bound,
            self.populations.len(),
            self.unconfirmed.len(),
            self.refused().len()
        )
    }
}

/// The longest bounded chain of `chains`: `(function, chain)`.
fn longest(chains: &BTreeMap<String, Chain>) -> Option<(&str, u64)> {
    chains
        .iter()
        .filter_map(|(f, c)| c.bounded().map(|n| (f.as_str(), n)))
        .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(a.0)))
}

/// `<root>/data/<ns>/function/<path>.mcfunction` → `ns:path`.
fn function_id(path: &str) -> Option<String> {
    let (_, rest) = path.split_once("/data/")?;
    let (ns, rest) = rest.split_once("/function/")?;
    let name = rest.strip_suffix(".mcfunction")?;
    (!ns.contains('/')).then(|| format!("{ns}:{name}"))
}

/// `<root>/data/<ns>/tags/function/<path>.json` → `#ns:path`.
fn tag_id(path: &str) -> Option<String> {
    let (_, rest) = path.split_once("/data/")?;
    let (ns, rest) = rest.split_once("/tags/function/")?;
    let name = rest.strip_suffix(".json")?;
    (!ns.contains('/')).then(|| format!("#{ns}:{name}"))
}

/// One measured line: its cost and the parse it was read from.
#[derive(serde::Serialize)]
struct Line {
    cost: LineCost,
    parse: Option<Parse>,
}

impl Line {
    /// The tokens the parse took, empty for a line the tree does not parse.
    fn tokens(&self) -> Vec<&str> {
        self.parse
            .as_ref()
            .map(|p| p.tokens().collect())
            .unwrap_or_default()
    }

    /// The line as one clause at `path`, with the tokens of its arguments
    /// `args` — `None` for any other line.
    fn only<'a>(&'a self, path: &[&str], args: &[&str]) -> Option<Vec<&'a str>> {
        let parse = self.parse.as_ref()?;
        let [clause] = parse.clauses.as_slice() else {
            return None;
        };
        if !clause.is(path) {
            return None;
        }
        args.iter().map(|a| clause.arg(a)).collect()
    }

    /// The `if score <h> <o> matches <range>` stage before the line's first
    /// `run`, as `(h, o, range)`.
    fn score_guard(&self) -> Option<(&str, &str, &str)> {
        let parse = self.parse.as_ref()?;
        parse
            .clauses
            .iter()
            .take_while(|c| c.end != ClauseEnd::Run)
            .find(|c| {
                c.end == ClauseEnd::Redirect
                    && c.is(&[
                        "execute",
                        "if",
                        "score",
                        "target",
                        "targetObjective",
                        "matches",
                        "range",
                    ])
            })
            .and_then(|c| Some((c.arg("target")?, c.arg("targetObjective")?, c.arg("range")?)))
    }
}

/// Does the line name the score `h o` anywhere?
fn touches(tokens: &[&str], h: &str, o: &str) -> bool {
    tokens.windows(2).any(|w| w[0] == h && w[1] == o)
}

/// The counted loops of a tree, each with the most passes one entry runs: see
/// the module docs. A self-calling function that does not have every part of
/// the shape is not one, and stays a cycle no count bounds.
fn counted_loops(bodies: &BTreeMap<String, Vec<Line>>) -> BTreeMap<String, u64> {
    let mut loops = BTreeMap::new();
    for (id, body) in bodies {
        let self_calls: Vec<usize> = (0..body.len())
            .filter(|&i| body[i].cost.calls.as_deref() == Some(id.as_str()))
            .collect();
        let Some(&first_call) = self_calls.first() else {
            continue;
        };
        // The guard: `if score <h> <o> matches ..<n>`, the same on every self call.
        let guard = |l: &Line| -> Option<(String, String, i64)> {
            let (h, o, range) = l.score_guard()?;
            let n = range.strip_prefix("..")?.parse::<i64>().ok()?;
            Some((h.to_string(), o.to_string(), n))
        };
        let Some((h, o, n)) = guard(&body[first_call]) else {
            continue;
        };
        if self_calls
            .iter()
            .any(|&i| guard(&body[i]) != Some((h.clone(), o.clone(), n)))
        {
            continue;
        }
        // The count: one unconditional `add <h> <o> 1` before the first call,
        // and no other line of the body writes the score.
        const ADD: [&str; 6] = [
            "scoreboard",
            "players",
            "add",
            "targets",
            "objective",
            "score",
        ];
        const SET: [&str; 6] = [
            "scoreboard",
            "players",
            "set",
            "targets",
            "objective",
            "score",
        ];
        let is_add = |l: &Line| {
            l.only(&ADD, &["targets", "objective", "score"])
                .is_some_and(|a| a == [h.as_str(), o.as_str(), "1"])
        };
        let adds: Vec<usize> = (0..body.len()).filter(|&i| is_add(&body[i])).collect();
        if adds.len() != 1 || adds[0] > first_call {
            continue;
        }
        if (0..body.len()).any(|i| {
            touches(&body[i].tokens(), &h, &o) && !is_add(&body[i]) && !self_calls.contains(&i)
        }) {
            continue;
        }
        // Every entry from outside sets the score first, to a number.
        let mut start: Option<i64> = None;
        let mut entered_bounded = true;
        for (caller, cbody) in bodies {
            if caller == id {
                continue;
            }
            for (i, line) in cbody.iter().enumerate() {
                if line.cost.calls.as_deref() != Some(id.as_str()) {
                    continue;
                }
                let last = cbody[..i]
                    .iter()
                    .rev()
                    .find(|l| touches(&l.tokens(), &h, &o));
                let k = last.and_then(|l| {
                    l.only(&SET, &["targets", "objective", "score"])
                        .filter(|a| a[0] == h && a[1] == o)
                        .and_then(|a| a[2].parse::<i64>().ok())
                });
                match k {
                    Some(k) => start = Some(start.map_or(k, |s| s.min(k))),
                    None => entered_bounded = false,
                }
            }
        }
        if let (true, Some(k)) = (entered_bounded, start) {
            loops.insert(id.clone(), u64::try_from((n - k).max(0)).unwrap_or(0) + 1);
        }
    }
    loops
}

/// Measure every function every datapack of the tree ships — the delve's
/// own, the creator overlay, the PackTest pack — against one name space, as
/// the server loads them side by side, at a full party ([`PARTY`]).
pub fn measure(out: &BuildOutput) -> ChainLedger {
    let mut l = measure_at(out, PARTY);
    l.solo_longest = longest(&measure_at(out, 1).chains).map(|(f, n)| (f.to_string(), n));
    l
}

/// [`measure`] at a party of `party` players.
pub fn measure_at(out: &BuildOutput, party: u64) -> ChainLedger {
    measured(out, party, populations(out))
}

/// [`measure`] over the populations `declared` states, rather than the ledger
/// a tree carries: the measure of the player tree, which carries none.
pub fn measure_with(out: &BuildOutput, declared: &Populations) -> ChainLedger {
    let pops = populations_of(out, declared);
    let mut l = measured(out, PARTY, pops.clone());
    l.solo_longest = longest(&measured(out, 1, pops).chains).map(|(f, n)| (f.to_string(), n));
    l
}

fn measured(
    out: &BuildOutput,
    party: u64,
    (pops, unconfirmed): (Populations, Vec<(String, String)>),
) -> ChainLedger {
    let mut bodies: BTreeMap<String, Vec<Line>> = BTreeMap::new();
    let mut tags: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut packs: BTreeMap<String, String> = BTreeMap::new();
    for (path, bytes) in out {
        if let Some(id) = function_id(path)
            && let Ok(body) = std::str::from_utf8(bytes)
        {
            packs
                .entry(id.clone())
                .or_insert_with(|| pack_of(path).to_string());
            bodies
                .entry(id)
                .or_default()
                .extend(body.lines().filter_map(|l| read_line(l, &pops)));
        } else if let Some(id) = tag_id(path)
            && let Ok(v) = serde_json::from_slice::<serde_json::Value>(bytes)
        {
            let values = v["values"].as_array().cloned().unwrap_or_default();
            tags.entry(id).or_default().extend(
                values
                    .iter()
                    .filter_map(|e| e.as_str().or_else(|| e["id"].as_str()))
                    .map(str::to_string),
            );
        }
    }
    let build_steps = out
        .keys()
        .filter(|p| p.starts_with("datapack/"))
        .filter_map(|p| function_id(p))
        .filter(|id| id.split_once(':').is_some_and(|(_, n)| is_build_step(n)))
        .count();
    let loops = counted_loops(&bodies);
    let mut m = Measurer {
        bodies: &bodies,
        tags: &tags,
        loops: &loops,
        party,
        chains: BTreeMap::new(),
        on_stack: BTreeSet::new(),
    };
    for id in bodies.keys() {
        m.chain_of(id);
    }
    ChainLedger {
        functions: bodies.len(),
        counted_loops: loops.len(),
        build_steps,
        party,
        chains: m.chains,
        solo_longest: None,
        fork_limited: bodies
            .iter()
            .flat_map(|(f, body)| {
                body.iter().filter_map(move |l| {
                    l.cost
                        .at_the_fork_limit()
                        .map(|why| (f.clone(), why.to_string()))
                })
            })
            .collect(),
        population_bound: bodies
            .values()
            .flatten()
            .filter(|l| {
                l.cost
                    .forks
                    .iter()
                    .any(|f| matches!(f, Fork::Bodies { .. }))
            })
            .count(),
        populations: pops,
        unconfirmed,
        declared: declared(out, &bodies),
        pack_declared: packs
            .values()
            .filter(|p| p.as_str() != DELVE_PACK)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .filter_map(|p| Some((p.clone(), declared_in(out, &bodies, p)?)))
            .collect(),
        packs,
        load_rooted: load_rooted(&bodies, &tags),
    }
}

/// The pack a path of the tree belongs to: everything before its `data/`.
fn pack_of(path: &str) -> &str {
    path.find("/data/").map_or("", |i| &path[..=i])
}

/// The functions the delve's own `#minecraft:load` tag runs, in order.
fn delve_load(out: &BuildOutput) -> Vec<String> {
    pack_load(out, DELVE_PACK)
}

/// The functions `pack`'s own `#minecraft:load` tag runs, in order.
fn pack_load(out: &BuildOutput, pack: &str) -> Vec<String> {
    out.get(&format!("{pack}data/minecraft/tags/function/load.json"))
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(b).ok())
        .and_then(|v| v["values"].as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|e| e.as_str().or_else(|| e["id"].as_str()))
        .map(str::to_string)
        .collect()
}

/// The quota the delve's `load` declares: the last unconditional `gamerule
/// max_command_sequence_length <n>` line of a function its `#minecraft:load`
/// tag names directly, as the game runs them in order.
fn declared(out: &BuildOutput, bodies: &BTreeMap<String, Vec<Line>>) -> Option<u64> {
    declared_in(out, bodies, DELVE_PACK)
}

/// The quota `pack`'s own `load` declares, read as [`declared`] reads the
/// delve's.
fn declared_in(out: &BuildOutput, bodies: &BTreeMap<String, Vec<Line>>, pack: &str) -> Option<u64> {
    pack_load(out, pack)
        .iter()
        .filter_map(|f| bodies.get(f))
        .flatten()
        .filter_map(|l| {
            l.only(&["gamerule", SEQUENCE_RULE, "value"], &["value"])
                .and_then(|v| v[0].parse::<u64>().ok())
        })
        .rfind(|n| *n <= RULE_MAX)
}

/// Every function a `#minecraft:load` entry (of any datapack) runs in its own
/// context: the entries, and everything they call in the same tick.
fn load_rooted(
    bodies: &BTreeMap<String, Vec<Line>>,
    tags: &BTreeMap<String, Vec<String>>,
) -> BTreeSet<String> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut stack: Vec<String> = tags.get("#minecraft:load").cloned().unwrap_or_default();
    while let Some(f) = stack.pop() {
        if let Some(members) = tags.get(&f) {
            stack.extend(members.iter().cloned());
            continue;
        }
        if !seen.insert(f.clone()) {
            continue;
        }
        if let Some(body) = bodies.get(&f) {
            stack.extend(body.iter().filter_map(|l| l.cost.calls.clone()));
        }
    }
    seen
}

/// State the quota the tree's sources need: when a function any of its
/// datapacks ships, outside `load`, measures past the default, write `gamerule
/// max_command_sequence_length <its chain>` as the first line of the first
/// function the delve's `#minecraft:load` tag names. Returns the declared
/// quota; `None` when the default holds — the tree is left byte-identical — or
/// when no declaration can state the need (past the gamerule's `int`, or no
/// `load` to carry it), which [`check`] then refuses.
pub fn declare(out: &mut BuildOutput) -> Option<u64> {
    let pops = populations(out).0;
    declare_over(out, &pops)
}

/// [`declare`] over the player tree `out`, its forks bounded by the
/// populations `declared` states (spec-0151 §2: the delve's quota is
/// measured over what the player is served, and read off no proving file).
pub fn declare_over(out: &mut BuildOutput, declared: &Populations) -> Option<u64> {
    let mut need = measure_with(out, declared).need();
    if need <= MAX_COMMAND_SEQUENCE_LENGTH || need > RULE_MAX {
        return None;
    }
    let (ns, name) = delve_load(out)
        .first()?
        .split_once(':')
        .map(|(a, b)| (a.to_string(), b.to_string()))?;
    let path = format!("{DELVE_PACK}data/{ns}/function/{name}.mcfunction");
    let original = String::from_utf8(out.get(&path)?.clone()).ok()?;
    // The line costs one unit wherever it stands, whatever it states, so a
    // second measure settles a `load` that some other source also calls.
    loop {
        out.insert(
            path.clone(),
            format!("gamerule {SEQUENCE_RULE} {need}\n{original}").into_bytes(),
        );
        let settled = measure_with(out, declared).need();
        if settled <= need {
            return Some(need);
        }
        need = settled;
    }
}

/// **The PackTest pack states the quota its functions need** (spec-0151 §2):
/// measured over the whole tree — both packs — and written, when it passes
/// what the delve's own `load` declares (or the default), as `gamerule
/// max_command_sequence_length <n>` in a function
/// of the PackTest pack its own `#minecraft:load` names, which the server
/// runs after the delve's. Returns the declared quota; `None` when the
/// default holds and the tree is left as it was.
pub fn declare_packtest(out: &mut BuildOutput, ns: &str) -> Option<u64> {
    if !out.contains_key(&format!("{PACKTEST_PACK}pack.mcmeta")) {
        return None;
    }
    state_pack_quota(out, PACKTEST_PACK, ns, PACKTEST_QUOTA_FN, ChainLedger::need)
}

/// **A trial pack states the quota its functions need** (spec-0151 §2), as
/// the PackTest pack does: measured over `out` — the player tree with the
/// trial packs beside it — over the functions the pack rooted at `root`
/// (`trials/<kebab>/`) ships, and written, when that passes what the delve's
/// own `load` declares (or the default), as `gamerule
/// max_command_sequence_length <n>` in the function `ns:quota_fn` its own
/// `#minecraft:load` names first. Returns the declared quota; `None` when the
/// default holds and the pack is left as it was.
pub fn declare_trial_pack(
    out: &mut BuildOutput,
    root: &str,
    ns: &str,
    quota_fn: &str,
) -> Option<u64> {
    state_pack_quota(out, root, ns, quota_fn, |l: &ChainLedger| l.need_in(root))
}

/// The one way a pack beside the delve's states its own quota: `need` of the
/// tree's ledger, settled, in `ns:quota_fn` named first by `pack`'s own
/// `#minecraft:load`.
fn state_pack_quota(
    out: &mut BuildOutput,
    pack: &str,
    ns: &str,
    quota_fn: &str,
    need_of: impl Fn(&ChainLedger) -> u64,
) -> Option<u64> {
    let ledger = measure(out);
    let mut need = need_of(&ledger);
    // The delve's own declaration, or the default, covers it: nothing to state.
    if need <= ledger.limit() || need > RULE_MAX {
        return None;
    }
    let tag = format!("{pack}data/minecraft/tags/function/load.json");
    let path = format!("{pack}data/{ns}/function/{quota_fn}.mcfunction");
    let mut values: Vec<serde_json::Value> = out
        .get(&tag)
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(b).ok())
        .and_then(|v| v["values"].as_array().cloned())
        .unwrap_or_default();
    let id = format!("{ns}:{quota_fn}");
    if !values.iter().any(|v| v.as_str() == Some(id.as_str())) {
        values.insert(0, serde_json::Value::String(id));
    }
    let mut tag_bytes =
        serde_json::to_vec_pretty(&serde_json::json!({ "values": values })).expect("json");
    tag_bytes.push(b'\n');
    out.insert(tag, tag_bytes);
    loop {
        out.insert(
            path.clone(),
            format!("gamerule {SEQUENCE_RULE} {need}\n").into_bytes(),
        );
        let settled = need_of(&measure(out));
        if settled <= need {
            return Some(need);
        }
        need = settled;
    }
}

struct Measurer<'a> {
    bodies: &'a BTreeMap<String, Vec<Line>>,
    tags: &'a BTreeMap<String, Vec<String>>,
    loops: &'a BTreeMap<String, u64>,
    party: u64,
    chains: BTreeMap<String, Chain>,
    on_stack: BTreeSet<String>,
}

impl Measurer<'_> {
    /// The quota a call to `id` spends (one for the call itself, then its
    /// body). A call to a name the tree does not ship costs its call alone.
    fn chain_of(&mut self, id: &str) -> Chain {
        if let Some(c) = self.chains.get(id) {
            return c.clone();
        }
        if self.on_stack.contains(id) {
            return Chain::Recursive;
        }
        // A tag runs each of its functions in turn, at no cost of its own.
        if let Some(members) = self.tags.get(id) {
            self.on_stack.insert(id.to_string());
            let mut sum = Chain::Bounded(0);
            for m in members {
                sum = match (sum, self.chain_of(m)) {
                    (Chain::Bounded(s), Chain::Bounded(n)) => Chain::Bounded(s.saturating_add(n)),
                    (Chain::Bounded(_), other) => other,
                    (first, _) => first,
                };
            }
            self.on_stack.remove(id);
            return sum;
        }
        let bodies = self.bodies;
        let Some(body) = bodies.get(id) else {
            return Chain::Bounded(1);
        };
        let passes = self.loops.get(id).copied();
        self.on_stack.insert(id.to_string());
        // One pass: the call, and every line's cost — a counted loop's own
        // re-entry excepted, which the pass count stands for.
        let mut pass = Chain::Bounded(1);
        for line in body {
            let Chain::Bounded(p) = pass else {
                break;
            };
            let sources = line.cost.sources(self.party);
            // The stages once; the tail once per source: the command the
            // line ends in, or the call, whose own unit the callee's chain
            // holds.
            let tail = match &line.cost.calls {
                Some(callee) if passes.is_some() && callee == id => Chain::Bounded(1),
                Some(callee) => self.chain_of(callee),
                None => Chain::Bounded(1),
            };
            pass = match tail {
                Chain::Bounded(n) => {
                    Chain::Bounded(p.saturating_add(units(&line.cost, sources, n)))
                }
                other => other,
            };
        }
        self.on_stack.remove(id);
        let c = match pass {
            Chain::Bounded(p) => Chain::Bounded(p.saturating_mul(passes.unwrap_or(1))),
            other => other,
        };
        self.chains.insert(id.to_string(), c.clone());
        c
    }
}

/// The quota one line spends: its stages once, then its tail — the command it
/// ends in, or the chain of the function it calls — once per source.
fn units(cost: &LineCost, sources: u64, tail: u64) -> u64 {
    cost.stages.saturating_add(sources.saturating_mul(tail))
}

/// The line of `body` a refusal of its function is at, 1-based: the first
/// that calls a function whose chain refuses, else the one that spends the
/// most.
fn refused_line(ledger: &ChainLedger, body: &str) -> usize {
    let refused: BTreeSet<&str> = ledger.refused().into_iter().map(|(f, _)| f).collect();
    let mut costliest = (0u64, 1usize);
    for (i, raw) in body.lines().enumerate() {
        let Some(line) = read_line(raw, &ledger.populations) else {
            continue;
        };
        if let Some(callee) = &line.cost.calls
            && refused.contains(callee.as_str())
        {
            return i + 1;
        }
        let tail = line
            .cost
            .calls
            .as_ref()
            .and_then(|c| ledger.chains.get(c))
            .and_then(Chain::bounded)
            .unwrap_or(1);
        let u = units(&line.cost, line.cost.sources(ledger.party), tail);
        if u > costliest.0 {
            costliest = (u, i + 1);
        }
    }
    costliest.1
}

/// The first function the campaign's `content/` shipped that `f` calls in
/// the same tick, directly or through emitted functions, as `(id, file)`.
fn calls_authored(
    out: &BuildOutput,
    ledger: &ChainLedger,
    authored: &crate::compiler::finished::Authored,
    f: &str,
) -> Option<(String, String)> {
    let mut seen = BTreeSet::new();
    let mut stack = vec![f.to_string()];
    while let Some(id) = stack.pop() {
        if !seen.insert(id.clone()) {
            continue;
        }
        if id != f
            && let Some((_, file)) = authored.function(&id)
        {
            return Some((id, file.to_string()));
        }
        if id.starts_with('#') {
            let members: Vec<String> = out
                .iter()
                .filter(|(p, _)| tag_id(p).as_deref() == Some(id.as_str()))
                .filter_map(|(_, b)| serde_json::from_slice::<serde_json::Value>(b).ok())
                .flat_map(|v| v["values"].as_array().cloned().unwrap_or_default())
                .filter_map(|e| e.as_str().or_else(|| e["id"].as_str()).map(str::to_string))
                .collect();
            stack.extend(members.into_iter().rev());
            continue;
        }
        let Some(body) = out
            .iter()
            .find(|(p, _)| function_id(p).as_deref() == Some(id.as_str()))
            .and_then(|(_, b)| std::str::from_utf8(b).ok())
        else {
            continue;
        };
        let mut callees: Vec<String> = body
            .lines()
            .filter_map(|l| read_line(l, &ledger.populations))
            .filter_map(|l| l.cost.calls)
            .collect();
        callees.reverse();
        stack.extend(callees);
    }
    None
}

/// A coded refusal of [`check`].
#[derive(Debug, Clone)]
pub struct ChainRefusal {
    /// Always [`DW_CHAIN_OVER_LIMIT`].
    pub code: DwCode,
    /// What was found, and that it is the engine's to fix.
    pub message: String,
}

/// [`measure`], refusing a tree with a function over the limit (`DW0984`).
///
/// Every file is measured ([`crate::compiler::finished::CHAIN`]): a refused
/// function a campaign's `content/` shipped is the author's to bound, and is
/// refused first, in the author's words at its file and line.
pub fn check(
    out: &BuildOutput,
    authored: &crate::compiler::finished::Authored,
) -> Result<ChainLedger, ChainRefusal> {
    let ledger = measure(out);
    let refused = ledger.refused();
    let what = |f: &str, c: &Chain| {
        let limit = ledger.limit_of(f);
        match c {
            Chain::Bounded(n) if ledger.load_rooted.contains(f) => format!(
                "costs {n} units of command quota inside a `load` context, which runs before \
                 any declared limit and holds {limit}"
            ),
            Chain::Bounded(n) => format!(
                "costs {n} units of command quota at a party of {} against the {limit} its \
                 context holds \
                 (the delve's `load` declares {})",
                ledger.party,
                ledger
                    .declared
                    .map_or("no limit of its own".to_string(), |d| format!(
                        "`gamerule {SEQUENCE_RULE} {d}`"
                    ))
            ),
            Chain::Recursive => {
                "reaches a call cycle in the same tick, so no bound on its chain exists".to_string()
            }
        }
    };
    let mine: Vec<((&str, &str), &str, &Chain)> = refused
        .iter()
        .filter_map(|(f, c)| Some((authored.function(f)?, *f, *c)))
        .collect();
    if let Some(((at, file), f, c)) = mine.first() {
        let body = out
            .get(*at)
            .and_then(|b| std::str::from_utf8(b).ok())
            .unwrap_or("");
        let line = refused_line(&ledger, body);
        return Err(ChainRefusal {
            code: DW_CHAIN_OVER_LIMIT,
            message: format!(
                "`{file}` line {line}: the function `{f}`, with every function it calls in the \
                 same tick, {}. Past the limit of the context it runs in \
                 (`{SEQUENCE_RULE}`, {MAX_COMMAND_SEQUENCE_LENGTH} by default on the pinned \
                 server) the server stops the function part-way and logs `Command execution \
                 stopped due to limit`. Bound it: give a loop a count it ends at, or split the \
                 work across ticks (`schedule function`). {} authored function(s) refused in \
                 all (at {file}:{line})",
                what(f, c),
                mine.len()
            ),
        });
    }
    if let Some((f, c, (g, file))) = refused
        .iter()
        .find_map(|(f, c)| Some((*f, *c, calls_authored(out, &ledger, authored, f)?)))
    {
        return Err(ChainRefusal {
            code: DW_CHAIN_OVER_LIMIT,
            message: format!(
                "the function `{f}`, with every function it calls in the same tick, {}, and it \
                 runs the campaign's own `{g}` (`{file}`) inside that chain. Past the limit of \
                 the context it runs in (`{SEQUENCE_RULE}`, {MAX_COMMAND_SEQUENCE_LENGTH} by \
                 default on the pinned server) the server stops the function part-way and logs \
                 `Command execution stopped due to limit`. Bound it: make `{file}` cheaper, give \
                 a loop a count it ends at, split the work across ticks (`schedule function`), \
                 or run it for fewer bodies. {} shipped function(s) refused in all",
                what(f, c),
                refused.len()
            ),
        });
    }
    if let Some((f, c)) = refused.first() {
        let what = what(f, c);
        return Err(ChainRefusal {
            code: DW_CHAIN_OVER_LIMIT,
            message: format!(
                "ENGINE SELF-CHECK FAILED — this is a defect in delvec, not in the campaign; \
                 report it. {} shipped function(s) could run past the command chain limit of \
                 the context they run in (`{SEQUENCE_RULE}`, {MAX_COMMAND_SEQUENCE_LENGTH} by \
                 default on the pinned server), where the server stops the function part-way \
                 and logs `Command execution stopped due to limit`. The first is `{f}`: one \
                 call, with every function it calls in the same tick, {what}. The emitter that \
                 wrote it owes the bound: one-shot work splits across ticks (`chain::steps`, \
                 `schedule function`), and a source outside `load` is covered by the limit the \
                 build declares (`chain::declare`).",
                refused.len()
            ),
        });
    }
    Ok(ledger)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::finished::Authored;

    fn tree(fns: &[(&str, String)]) -> BuildOutput {
        fns.iter()
            .map(|(n, b)| {
                (
                    format!("datapack/data/dw/function/{n}.mcfunction"),
                    b.clone().into_bytes(),
                )
            })
            .collect()
    }

    #[test]
    fn a_line_costs_its_stages_its_command_and_its_callee() {
        let plain = line_cost("setblock 1 2 3 minecraft:stone").unwrap();
        assert_eq!(
            plain,
            LineCost {
                stages: 0,
                forks: vec![],
                calls: None
            }
        );
        assert_eq!(plain.own(PARTY), 1);
        let forked =
            line_cost("execute if score #a dw.sys matches 1 as @a at @s run function dw:f")
                .unwrap();
        assert_eq!(
            forked,
            LineCost {
                stages: 3,
                forks: vec![Fork::Players { limit: None }],
                calls: Some("dw:f".to_string())
            }
        );
        assert_eq!(forked.own(1), 4, "one player: the stages and one call");
        assert_eq!(
            forked.own(PARTY),
            3 + PARTY,
            "the stages once, the call per player"
        );
        assert_eq!(
            line_cost("execute if block 1 2 3 minecraft:stone")
                .unwrap()
                .own(PARTY),
            1,
            "a terminal condition is the command itself"
        );
        assert_eq!(
            line_cost("execute as @a if entity @s[tag=x]")
                .unwrap()
                .own(PARTY),
            1 + PARTY,
            "a terminal condition runs once per source"
        );
        assert_eq!(
            line_cost("schedule function dw:f 1t").unwrap(),
            LineCost {
                stages: 0,
                forks: vec![],
                calls: None
            },
            "a schedule runs nothing this tick"
        );
        assert!(line_cost("# a comment").is_none());
        assert!(line_cost("").is_none());
    }

    /// What each entity argument forks into: the party bounds a player
    /// selector, a stated `limit` any other, and nothing bounds the rest.
    #[test]
    fn a_fork_is_bounded_by_the_party_or_the_selectors_limit() {
        let sources = |l: &str, party: u64| line_cost(l).unwrap().sources(party);
        for (line, solo, full) in [
            ("execute as @a run say hi", 1, PARTY),
            ("execute as @a[tag=x,limit=2] run say hi", 1, 2),
            ("execute at @p run say hi", 1, 1),
            ("execute as @r[limit=3] run say hi", 1, 3),
            (
                "execute as @e[type=minecraft:player,tag=x] run say hi",
                1,
                PARTY,
            ),
            ("execute as @e[type=player] run say hi", 1, PARTY),
            ("execute as @e[tag=x,limit=3] run say hi", 3, 3),
            ("execute as @n[type=minecraft:zombie] run say hi", 1, 1),
            ("execute as @s at @s run say hi", 1, 1),
            ("execute as Alex run say hi", 1, 1),
            ("execute as @a at @a run say hi", 1, PARTY * PARTY),
            (
                "execute positioned as @a rotated as @a run say hi",
                1,
                PARTY * PARTY,
            ),
            (
                "execute as @e[tag=x,limit=1] facing entity @a feet run say hi",
                1,
                PARTY,
            ),
            ("execute if entity @e[tag=x] run say hi", 1, 1),
            ("execute on vehicle run say hi", 1, 1),
            ("execute summon minecraft:marker run say hi", 1, 1),
            ("return run execute as @a run say hi", 1, PARTY),
            (
                "execute as @e[tag=x] as @e[tag=y] run say hi",
                MOST_SOURCES,
                MOST_SOURCES,
            ),
        ] {
            assert_eq!(sources(line, 1), solo, "{line} at one player");
            assert_eq!(sources(line, PARTY), full, "{line} at a full party");
        }
        for line in [
            "execute as @e[tag=x] run say hi",
            "execute at @e[type=!minecraft:player] run say hi",
            "execute on passengers run say hi",
            "$execute as $(who) run say hi",
        ] {
            let l = line_cost(line).unwrap();
            assert_eq!(
                l.sources(1),
                MOST_SOURCES,
                "{line}: the fork limit bounds it"
            );
            assert!(l.at_the_fork_limit().is_some(), "{line} names why");
        }
    }

    /// A tick that forks over the players: its chain at a full party is the
    /// stages once and the callee per player, and the build declares that.
    #[test]
    fn a_fork_over_the_players_is_measured_at_a_full_party() {
        let callee = "setblock 0 0 0 minecraft:stone\n".repeat(20_000);
        let mut out = delve(0, "function dw:setup");
        out.insert(
            "datapack/data/dw/function/tick.mcfunction".to_string(),
            b"execute as @a at @s run function dw:each".to_vec(),
        );
        out.insert(
            "datapack/data/dw/function/each.mcfunction".to_string(),
            callee.into_bytes(),
        );
        let solo = measure_at(&out, 1);
        let each = 20_001u64;
        assert_eq!(solo.chains["dw:tick"], Chain::Bounded(1 + 2 + each));
        let l = measure(&out);
        assert_eq!(l.party, PARTY);
        assert_eq!(l.chains["dw:tick"], Chain::Bounded(1 + 2 + PARTY * each));
        assert_eq!(l.solo_longest, Some(("dw:tick".to_string(), 1 + 2 + each)));
        // Within the default for one player, past it for a full party: the
        // build declares the party's chain and the check holds it there.
        assert!(1 + 2 + each <= MAX_COMMAND_SEQUENCE_LENGTH);
        let bare = out.clone();
        assert_eq!(
            check(&bare, &Authored::default()).unwrap_err().code.id(),
            "DW0984"
        );
        let need = declare(&mut out).expect("a declaration");
        assert_eq!(need, 1 + 2 + PARTY * each);
        assert!(check(&out, &Authored::default()).is_ok());
    }

    /// A fork whose selector states no bound is held to the game's fork
    /// limit: the build declares that worst case, the ledger names the line,
    /// and a need past the gamerule's `int` refuses.
    #[test]
    fn a_fork_no_selector_bounds_is_held_to_the_fork_limit() {
        let mut out = delve(0, "function dw:setup");
        out.insert(
            "datapack/data/dw/function/tick.mcfunction".to_string(),
            b"execute as @e[tag=dw_thing] run say hi".to_vec(),
        );
        let l = measure(&out);
        assert_eq!(l.chains["dw:tick"], Chain::Bounded(1 + 1 + MOST_SOURCES));
        assert_eq!(l.fork_limited.len(), 1);
        assert_eq!(l.fork_limited[0].0, "dw:tick");
        assert!(
            l.fork_limited[0].1.contains("states no `limit`"),
            "{:?}",
            l.fork_limited
        );
        assert_eq!(
            check(&out, &Authored::default()).unwrap_err().code.id(),
            "DW0984"
        );
        assert_eq!(declare(&mut out), Some(1 + 1 + MOST_SOURCES));
        assert!(check(&out, &Authored::default()).is_ok());

        let limited = tree(&[(
            "each",
            "execute as @e[tag=dw_thing,limit=8] run say hi".to_string(),
        )]);
        assert_eq!(
            measure(&limited).chains["dw:each"],
            Chain::Bounded(1 + 1 + 8)
        );
        assert!(measure(&limited).fork_limited.is_empty());

        // Every source a fork leaves runs a callee of 40 000: past the `int`
        // the gamerule holds, so no declaration states it, and it refuses.
        let mut past = delve(0, "function dw:setup");
        past.insert(
            "datapack/data/dw/function/tick.mcfunction".to_string(),
            b"execute as @e[tag=dw_thing] run function dw:each".to_vec(),
        );
        past.insert(
            "datapack/data/dw/function/each.mcfunction".to_string(),
            "say hi\n".repeat(40_000).into_bytes(),
        );
        const { assert!(MOST_SOURCES * 40_000 > RULE_MAX) };
        assert_eq!(declare(&mut past), None);
        assert_eq!(
            check(&past, &Authored::default()).unwrap_err().code.id(),
            "DW0984"
        );
    }

    #[test]
    fn a_chain_counts_what_it_calls() {
        let out = tree(&[
            ("a", "say a\nfunction dw:b\nfunction dw:b".to_string()),
            ("b", "say b\nsay c".to_string()),
        ]);
        let l = measure(&out);
        assert_eq!(l.chains["dw:b"], Chain::Bounded(3));
        // 1 (call) + 1 (say) + 2 × chain(b).
        assert_eq!(l.chains["dw:a"], Chain::Bounded(8));
        assert_eq!(l.functions, 2);
    }

    /// An emitted function over the limit only because it runs an authored
    /// one is refused in the author's terms, naming the authored file, and
    /// never as an engine defect.
    #[test]
    fn an_emitted_chain_past_the_limit_through_authored_content_names_the_file() {
        let mut out = tree(&[
            (
                "bundle",
                "execute as @e[tag=dw_thing] at @s run function dw:count/bow".to_string(),
            ),
            ("count/bow", "say a\nsay b".to_string()),
        ]);
        out.insert(
            "datapack/data/minecraft/tags/function/load.json".to_string(),
            br#"{"values": ["dw:bundle"]}"#.to_vec(),
        );
        out.insert(
            crate::compiler::authored::content::LEDGER.to_string(),
            serde_json::to_vec(&serde_json::json!({
                "rows": [{
                    "file": "content/function/count/bow.mcfunction",
                    "ships_at": "datapack/data/dw/function/count/bow.mcfunction",
                }]
            }))
            .unwrap(),
        );
        let err = check(&out, &Authored::of(&out)).unwrap_err();
        assert_eq!(err.code, DW_CHAIN_OVER_LIMIT);
        assert!(
            err.message.contains("`dw:bundle`")
                && err
                    .message
                    .contains("`dw:count/bow` (`content/function/count/bow.mcfunction`)")
                && !err.message.contains("ENGINE"),
            "{}",
            err.message
        );
        // The same tree with no authored file is the engine's.
        let engine = check(&out, &Authored::default()).unwrap_err();
        assert!(engine.message.starts_with("ENGINE SELF-CHECK FAILED"));
    }

    /// A tree with the population ledger declaring `dw_actor_x` at `n`.
    fn declaring(mut out: BuildOutput, n: u64) -> BuildOutput {
        out.insert(
            POPULATION_LEDGER.to_string(),
            serde_json::to_vec(&serde_json::json!({ "tags": { "dw_actor_x": n, "x_free": 1 } }))
                .unwrap(),
        );
        out
    }

    /// The summons of an actor's bodies, in the three shapes that keep a
    /// declared population: guarded on a tag the body carries, after a
    /// removal of every carrier, and in place of a carrier a later line
    /// removes.
    fn kept_summons() -> Vec<(&'static str, String)> {
        vec![
            (
                "stand",
                "execute unless entity @e[tag=dw_actor_x] run summon minecraft:zombie 0 64 0 {Tags:[\"dw_actor_x\",\"dw_pup_x\"]}".to_string(),
            ),
            (
                "unleash",
                "execute at @e[tag=dw_pup_x,limit=1] run summon minecraft:zombie ~ ~ ~ {Tags:[\"dw_actor_x\"]}\n\
                 execute as @e[tag=dw_pup_x] run data merge entity @s {Tags:[\"dw_unseen\"],NoAI:1b}".to_string(),
            ),
            (
                "restand",
                "kill @e[tag=dw_actor_x]\nsummon minecraft:zombie 0 64 0 {Tags:[\"dw_actor_x\"]}".to_string(),
            ),
            (
                "box",
                "execute at @e[tag=dw_pup_x,limit=1] unless entity @e[tag=dw_abody_x] run summon minecraft:interaction ~ ~ ~ {Tags:[\"dw_actor_x\",\"dw_abody_x\"]}".to_string(),
            ),
        ]
    }

    /// **A fork over an engine tag the build declares** is its population,
    /// once every summon of the tag keeps it; a tag outside the engine's
    /// prefix is never read, and a tree that declares nothing is held to the
    /// fork limit as before.
    #[test]
    fn a_fork_over_a_declared_body_tag_is_its_population() {
        let mut fns = kept_summons();
        fns.push((
            "each",
            "execute as @e[tag=dw_actor_x] at @s run function dw:bow\n\
             execute as @e[tag=x_free] run say free"
                .to_string(),
        ));
        fns.push(("bow", "say a\nsay b".to_string()));
        let bare = tree(&fns);
        assert_eq!(
            measure(&bare).chains["dw:each"],
            Chain::Bounded(1 + 2 + MOST_SOURCES * 3 + 1 + MOST_SOURCES),
            "nothing declared: both forks at the fork limit"
        );
        let l = measure(&declaring(bare, 3));
        assert_eq!(l.populations.get("dw_actor_x"), Some(&3));
        assert!(!l.populations.contains_key("x_free"), "not the engine's");
        assert!(l.unconfirmed.is_empty(), "{:?}", l.unconfirmed);
        assert_eq!(
            l.chains["dw:each"],
            Chain::Bounded(1 + 2 + 3 * 3 + 1 + MOST_SOURCES)
        );
        assert_eq!(l.population_bound, 1);
        assert!(l.binding().contains("1 over the bodies of an engine tag"));
        // A stated limit below the population stands.
        let limited = declaring(
            tree(&[(
                "each",
                "execute as @e[tag=dw_actor_x,limit=2] run say hi".to_string(),
            )]),
            3,
        );
        assert_eq!(
            measure(&limited).chains["dw:each"],
            Chain::Bounded(1 + 1 + 2)
        );
    }

    /// A declaration the tree does not keep bounds nothing: each line that
    /// could give the tag to more entities than the count leaves the fork at
    /// the game's limit, and the ledger says why.
    #[test]
    fn a_population_the_tree_does_not_keep_bounds_nothing() {
        for (breaker, why) in [
            (
                "summon minecraft:zombie 0 64 0 {Tags:[\"dw_actor_x\"]}",
                "no guard",
            ),
            ("tag @e[type=minecraft:zombie] add dw_actor_x", "adds it"),
            (
                "execute as @e[tag=dw_pup_x] run data merge entity @s {Tags:[\"dw_actor_x\"]}",
                "no `summon`",
            ),
            (
                "execute as @e[tag=dw_pup_x] run summon minecraft:zombie ~ ~ ~ {Tags:[\"dw_actor_x\"]}",
                "more than one source",
            ),
            (
                "execute at @e[tag=dw_pup_x,limit=1] run summon minecraft:zombie ~ ~ ~ {Tags:[\"dw_actor_x\"]}",
                "no guard",
            ),
            ("$tag @s add $(t) dw_actor_x", "macro"),
        ] {
            let mut fns = kept_summons();
            fns.push((
                "each",
                "execute as @e[tag=dw_actor_x] run say hi".to_string(),
            ));
            fns.push(("broken", breaker.to_string()));
            let l = measure(&declaring(tree(&fns), 3));
            assert!(l.populations.is_empty(), "{breaker}");
            assert_eq!(l.unconfirmed.len(), 1, "{breaker}");
            assert!(
                l.unconfirmed[0].1.contains(why),
                "{breaker}: {:?}",
                l.unconfirmed
            );
            assert_eq!(
                l.chains["dw:each"],
                Chain::Bounded(1 + 1 + MOST_SOURCES),
                "{breaker}"
            );
        }
    }

    /// `DW0984` on a crafted chain: no single function is near the limit, but
    /// one tick's chain through them is past it.
    #[test]
    fn dw0984_refuses_a_chain_over_the_limit() {
        let half = (MAX_COMMAND_SEQUENCE_LENGTH / 2) as usize;
        let body = "setblock 0 0 0 minecraft:stone\n".repeat(half);
        let out = tree(&[
            ("root", "function dw:left\nfunction dw:right".to_string()),
            ("left", body.clone()),
            ("right", body),
        ]);
        let err = check(&out, &Authored::default()).unwrap_err();
        assert_eq!(err.code, DW_CHAIN_OVER_LIMIT);
        assert_eq!(err.code.id(), "DW0984");
        assert!(err.message.contains("`dw:root`"), "{}", err.message);
        // Each half alone is under the limit.
        let l = measure(&out);
        assert_eq!(l.refused().len(), 1);
    }

    #[test]
    fn dw0984_refuses_a_function_that_calls_itself() {
        let out = tree(&[(
            "loop",
            "execute if entity @s run function dw:loop".to_string(),
        )]);
        let err = check(&out, &Authored::default()).unwrap_err();
        assert_eq!(err.code.id(), "DW0984");
        assert!(err.message.contains("call cycle"), "{}", err.message);
    }

    /// The creator overlay's ray, in the shape it ships: a counted loop of at
    /// most 256 passes per entry.
    #[test]
    fn a_counted_loop_is_bounded_by_its_count() {
        let ray = "scoreboard players add #ray dw.rh 1\n\
                   execute unless block ~ ~ ~ minecraft:air run summon minecraft:marker ~ ~ ~\n\
                   execute unless entity @e[tag=p] if score #ray dw.rh matches ..255 positioned ^ ^ ^0.25 run function dw:ray"
            .to_string();
        let cast = "scoreboard players set #ray dw.rh 0\nexecute anchored eyes positioned ^ ^ ^ run function dw:ray".to_string();
        let out = tree(&[("ray", ray.clone()), ("cast", cast.clone())]);
        let l = measure(&out);
        assert_eq!(l.counted_loops, 1);
        // A pass: the call (1), the add (1), the summon (`unless` + the
        // command, 2), the guard line (`unless`, `if`, `positioned` + the
        // call's line, 4) — 8; 256 passes.
        assert_eq!(l.chains["dw:ray"], Chain::Bounded(8 * 256));
        assert!(check(&out, &Authored::default()).is_ok());

        // Entered without setting the count first: no bound.
        let unset = tree(&[
            ("ray", ray.clone()),
            ("cast", "function dw:ray".to_string()),
        ]);
        assert_eq!(measure(&unset).counted_loops, 0);
        assert_eq!(
            check(&unset, &Authored::default()).unwrap_err().code.id(),
            "DW0984"
        );

        // A body that writes the count a second time is not one.
        let rewound = tree(&[
            ("ray", format!("{ray}\nscoreboard players set #ray dw.rh 0")),
            ("cast", cast),
        ]);
        assert_eq!(measure(&rewound).counted_loops, 0);
        assert_eq!(
            check(&rewound, &Authored::default()).unwrap_err().code.id(),
            "DW0984"
        );
    }

    /// A delve whose tick runs `n` lines, each a separate source of `setblock`,
    /// with a `load` the tag names.
    fn delve(tick_lines: usize, load: &str) -> BuildOutput {
        let mut out = tree(&[
            ("load", load.to_string()),
            ("setup", "say setup".to_string()),
            (
                "tick",
                "setblock 0 0 0 minecraft:stone\n".repeat(tick_lines),
            ),
        ]);
        out.insert(
            "datapack/data/minecraft/tags/function/load.json".to_string(),
            br#"{"values": ["dw:load"]}"#.to_vec(),
        );
        out.insert(
            "datapack/data/minecraft/tags/function/tick.json".to_string(),
            br#"{"values": ["dw:tick"]}"#.to_vec(),
        );
        out
    }

    /// A tick past the default: the build declares what it measures, the
    /// declaration is the first line of `load`, and the check holds every
    /// source to it — and refuses the same tree without it.
    #[test]
    fn a_tick_past_the_default_is_held_to_the_quota_the_build_declares() {
        let over = (MAX_COMMAND_SEQUENCE_LENGTH as usize) + 1979;
        let mut out = delve(over, "function dw:setup");
        let bare = out.clone();
        assert_eq!(
            check(&bare, &Authored::default()).unwrap_err().code.id(),
            "DW0984"
        );

        let need = declare(&mut out).expect("a declaration");
        assert_eq!(need, over as u64 + 1, "the call and every line");
        let load =
            String::from_utf8(out["datapack/data/dw/function/load.mcfunction"].clone()).unwrap();
        assert_eq!(
            load.lines().next(),
            Some(format!("gamerule max_command_sequence_length {need}").as_str())
        );
        let l = check(&out, &Authored::default()).expect("every source within its context's limit");
        assert_eq!(l.declared, Some(need));
        assert_eq!(l.longest(), Some(("dw:tick", need)));
        assert!(l.load_rooted.contains("dw:load") && l.load_rooted.contains("dw:setup"));
        assert!(!l.load_rooted.contains("dw:tick"));

        // One more line than declared reds.
        let mut grown = out.clone();
        let tick = "datapack/data/dw/function/tick.mcfunction".to_string();
        let mut body = grown[&tick].clone();
        body.extend_from_slice(b"say one more\n");
        grown.insert(tick, body);
        assert_eq!(
            check(&grown, &Authored::default()).unwrap_err().code.id(),
            "DW0984"
        );
    }

    /// **Each pack is judged against the quota of the pack that ships it**
    /// (spec-0151 §2): a trial pack whose helper runs past the delve's quota
    /// states its own in its own `load`, the check holds its functions to it,
    /// and the delve's quota and the other pack's files do not move. Without
    /// the statement — every function held to the delve's quota — the same
    /// tree refuses.
    #[test]
    fn a_trial_pack_is_held_to_the_quota_its_own_load_states() {
        let mut out = delve(1000, "function dw:setup");
        let over = (MAX_COMMAND_SEQUENCE_LENGTH as usize) + 500;
        for (k, lines) in [("a", over), ("b", 10)] {
            let root = format!("trials/{k}/");
            out.insert(
                format!("{root}data/dwt/function/{k}/load.mcfunction"),
                b"say load\n".to_vec(),
            );
            out.insert(
                format!("{root}data/dwt/function/{k}/tick.mcfunction"),
                "setblock 0 0 0 minecraft:stone\n"
                    .repeat(lines)
                    .into_bytes(),
            );
            out.insert(
                format!("{root}data/minecraft/tags/function/load.json"),
                format!(r#"{{"values": ["dwt:{k}/load"]}}"#).into_bytes(),
            );
        }
        let bare = out.clone();
        assert_eq!(
            check(&bare, &Authored::default()).unwrap_err().code.id(),
            "DW0984",
            "a trial helper past the delve's quota refuses until its pack states its own"
        );
        let need = declare_trial_pack(&mut out, "trials/a/", "dwt", "a/quota").expect("stated");
        assert_eq!(need, over as u64 + 1);
        assert_eq!(
            declare_trial_pack(&mut out, "trials/b/", "dwt", "b/quota"),
            None,
            "a pack within the default states nothing"
        );
        let changed: Vec<&String> = out
            .iter()
            .filter(|(k, v)| bare.get(*k) != Some(*v))
            .map(|(k, _)| k)
            .collect();
        assert_eq!(
            changed,
            [
                "trials/a/data/dwt/function/a/quota.mcfunction",
                "trials/a/data/minecraft/tags/function/load.json"
            ],
            "only the stating pack's own files move"
        );
        let l = check(&out, &Authored::default()).expect("each pack within its own quota");
        assert_eq!(l.declared, None, "the delve's own quota is untouched");
        assert_eq!(l.pack_declared.get("trials/a/"), Some(&need));
        assert_eq!(l.limit_of("dwt:a/tick"), need);
        assert_eq!(l.limit_of("dwt:b/tick"), MAX_COMMAND_SEQUENCE_LENGTH);
        // A function of the other pack is not held to the stating pack's.
        let mut grown = out.clone();
        grown.insert(
            "trials/b/data/dwt/function/b/tick.mcfunction".to_string(),
            "setblock 0 0 0 minecraft:stone\n".repeat(over).into_bytes(),
        );
        assert_eq!(
            check(&grown, &Authored::default()).unwrap_err().code.id(),
            "DW0984",
            "a pack is judged against its own quota, never another pack's"
        );
    }

    /// The default holds: nothing is declared and the tree is untouched.
    #[test]
    fn a_tree_within_the_default_declares_nothing() {
        let mut out = delve(1000, "function dw:setup");
        let before = out.clone();
        assert_eq!(declare(&mut out), None);
        assert_eq!(out, before);
        assert_eq!(check(&out, &Authored::default()).unwrap().declared, None);
    }

    /// The declaration does not reach the context that runs it: a `load` past
    /// the default refuses whatever the build declares.
    #[test]
    fn a_load_past_the_default_refuses_whatever_is_declared() {
        let over = (MAX_COMMAND_SEQUENCE_LENGTH as usize) + 10;
        let mut out = delve(over, "function dw:setup");
        declare(&mut out).unwrap();
        let setup = "datapack/data/dw/function/setup.mcfunction".to_string();
        out.insert(
            setup,
            "setblock 0 0 0 minecraft:stone\n".repeat(over).into_bytes(),
        );
        let err = check(&out, &Authored::default()).unwrap_err();
        assert!(err.message.contains("`load` context"), "{}", err.message);
        // Nor does a declaration outside a `load` entry count.
        let mut moved = delve(over, "function dw:setup");
        let tick = "datapack/data/dw/function/tick.mcfunction".to_string();
        let mut body = b"gamerule max_command_sequence_length 2000000\n".to_vec();
        body.extend_from_slice(&moved[&tick]);
        moved.insert(tick, body);
        assert_eq!(measure(&moved).declared, None);
        assert_eq!(
            check(&moved, &Authored::default()).unwrap_err().code.id(),
            "DW0984"
        );
    }

    /// A tick that also calls `load` settles on the measure with the
    /// declaration standing.
    #[test]
    fn a_declaration_settles_when_a_source_also_calls_load() {
        let over = (MAX_COMMAND_SEQUENCE_LENGTH as usize) + 5;
        let mut out = delve(over, "say load");
        let tick = "datapack/data/dw/function/tick.mcfunction".to_string();
        let mut body = b"function dw:load\n".to_vec();
        body.extend_from_slice(&out[&tick]);
        out.insert(tick, body);
        let need = declare(&mut out).unwrap();
        assert!(check(&out, &Authored::default()).is_ok());
        assert_eq!(measure(&out).longest().unwrap().1, need);
    }

    #[test]
    fn steps_stay_under_their_budget_in_order() {
        let lines: Vec<String> = (0..10).map(|i| format!("setblock {i} 0 0 stone")).collect();
        let s = steps(&lines, 4);
        assert_eq!(s.iter().map(Vec::len).collect::<Vec<_>>(), vec![4, 4, 2]);
        assert_eq!(s.concat(), lines);
        assert!(steps(&[], 4).is_empty());
    }

    /// **A refused function a campaign shipped is the author's** (spec-0144
    /// §2): a self-call with no count is refused in the author's words at the
    /// line that recurses, and the same function in an emitted file is still
    /// the engine's defect.
    #[test]
    fn an_authored_cycle_is_the_authors_and_an_emitted_one_the_engines() {
        let at = "datapack/data/dw/function/again.mcfunction";
        let mut out = tree(&[("again", "say once\nfunction dw:again\n".to_string())]);
        let engine = check(&out, &Authored::default()).unwrap_err();
        assert!(
            engine.message.starts_with("ENGINE SELF-CHECK FAILED"),
            "{}",
            engine.message
        );
        out.insert(
            crate::compiler::authored::content::LEDGER.to_string(),
            serde_json::to_vec(&serde_json::json!({
                "rows": [{ "file": "content/function/again.mcfunction", "ships_at": at }]
            }))
            .unwrap(),
        );
        let mine = check(&out, &Authored::of(&out)).unwrap_err();
        assert_eq!(mine.code, DW_CHAIN_OVER_LIMIT);
        assert!(
            mine.message
                .starts_with("`content/function/again.mcfunction` line 2:")
                && mine.message.contains("call cycle")
                && mine
                    .message
                    .contains("(at content/function/again.mcfunction:2)")
                && !mine.message.contains("ENGINE"),
            "{}",
            mine.message
        );
    }
}
