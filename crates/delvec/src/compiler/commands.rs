//! Vendored 1.21.11 Brigadier command-tree validator (ADR-0011).
//!
//! Every emitted `.mcfunction` line is checked against the command tree that
//! Mojang's data generator produces (vendored under `data/commands-1.21.11.json`,
//! see `data/PROVENANCE.md`). mecha re-validates the same lines in CI as an
//! independent cross-check; disagreement fails CI.
//!
//! ## Validation depth (documented honestly)
//!
//! The validator checks command **structure**, not argument **values**:
//!
//! - The first token must be a known command root (`scoreboard`, `execute`, …).
//! - `literal` nodes are matched exactly; the walk descends the tree.
//! - `argument` nodes accept their tokens without parsing the value's internal
//!   syntax. Multi-token parsers are given their fixed arity — `vec3`/`block_pos`
//!   consume 3 tokens, `vec2`/`column_pos`/`rotation` 2, `minecraft:message` and
//!   greedy `brigadier:string` consume the rest of the line; everything else
//!   consumes exactly one (brace/bracket/quote-balanced) token.
//! - `redirect`s are followed (e.g. `if score … matches N` → back to `execute`),
//!   and the `execute … run <cmd>` tail is re-validated from the tree root.
//! - The separator between two tokens is exactly one space outside a greedy
//!   tail, as the server reads it; a doubled space or a tab is a refusal
//!   (see [`tokenize`]).
//! - A line is valid iff all tokens are consumed and the final node is
//!   `executable`.
//!
//! What it deliberately does NOT do: verify a `vec3` token is numeric, that an
//! NBT/JSON token is well-formed, or that an item/block id exists (item ids are
//! covered by the DSL registry; the rest is mecha's job). This is enough to catch
//! misspelled commands, wrong argument arity, and bogus subcommand paths.
//!
//! ## Value-level exceptions: bounds the HANDLER keeps, not the parser
//!
//! There is a class of refusal this tree can never express. Brigadier describes
//! how a command **parses**; a bound the command's own handler checks *after* the
//! parse has succeeded appears nowhere in it. So a line can be structurally
//! perfect, pass this validator, and be refused by the running server — and
//! because a refused command inside a function is not a parse failure, the rest of
//! the function still runs and nothing anywhere reads the reply. Each such bound
//! that has cost something is written down here, one function apiece:
//!
//! - **An SNBT integer literal whose suffix cannot hold it.** `text_opacity:255b`
//!   is structurally perfect and unparseable — NBT bytes are signed, so the server
//!   answers "Failed to parse number: Value out of range" and drops the entire
//!   function. The check is cheap, needs no NBT grammar, and cannot mistake a
//!   string for a number because quoted spans are skipped; see
//!   [`snbt_range_error`].
//! - **A `forceload` area over [`FORCELOAD_MAX_CHUNKS`].** `forceload add -76 -76
//!   176 176` is a perfectly good `forceload add <column_pos> <column_pos>`, and
//!   the pinned server answers `Too many chunks in the specified area (maximum
//!   256, but specified 289)` and marks **nothing**. The world then boots with the
//!   placement's chunks unloaded, `place template` no-ops for every piece outside
//!   the chunks something else happens to load, and the delve never finishes
//!   setting itself up. See [`forceload_area_error`] for the refusal and
//!   [`forceload_add_lines`] for the emission side that cannot produce one.
//!
//! ## One parser bound the tree does carry by name: a chat message's length
//!
//! A `minecraft:message` argument (`say`, `me`, `msg`, `teammsg`) is parsed by
//! `MessageArgument`, which refuses a message over [`MESSAGE_MAX_CHARS`]
//! characters — and a parse failure drops the WHOLE function at load: `Failed to
//! load function …: Chat message was too long (707 > maximum 256 characters)`.
//! The tree names the parser and not the bound, so the walk applies it: a
//! message argument whose text is longer does not match, and the line is refused
//! naming the length. A macro line is judged on its literal text with every
//! `$(name)` counted as nothing — a floor, since the substituted values only add
//! to it; a line over the floor fails on every server, and a line under it can
//! still grow past the bound at run time.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::Deserialize;

/// A node in the Brigadier command tree.
#[derive(Debug, Deserialize, serde::Serialize)]
struct Node {
    #[serde(default, rename = "type")]
    node_type: String,
    #[serde(default)]
    children: BTreeMap<String, Node>,
    #[serde(default)]
    executable: bool,
    #[serde(default)]
    parser: Option<String>,
    #[serde(default)]
    properties: Option<serde_json::Value>,
    #[serde(default)]
    redirect: Option<Vec<String>>,
    /// The requirement a source must meet to pass this node, as the tree
    /// states it (`{"type": "minecraft:require", "permission": {"type":
    /// "minecraft:command_level", "level": "gamemasters"}}`); `None` for a node
    /// every source passes.
    #[serde(default)]
    permissions: Option<serde_json::Value>,
}

/// The command levels the pinned tree spells, lowest first [read:
/// `commands-1.21.11.json` holds `gamemasters`, `admins` and `owners`; the
/// two below them are the game's own names for levels 0 and 1].
const COMMAND_LEVELS: [&str; 5] = ["all", "moderators", "gamemasters", "admins", "owners"];

/// The level a delve's functions run at: `function-permission-level=2`, the
/// world setting `docs/reference/compiler.md` records, which the tree spells
/// `gamemasters`.
pub const FUNCTION_PERMISSION_LEVEL: &str = "gamemasters";

impl Node {
    /// Whether a function, running at [`FUNCTION_PERMISSION_LEVEL`], may pass
    /// this node. A requirement of a shape the tree does not otherwise use is
    /// not one the walk can show is met, so it is not passed.
    fn permitted(&self) -> bool {
        let Some(req) = &self.permissions else {
            return true;
        };
        let level = (req.get("type").and_then(|t| t.as_str()) == Some("minecraft:require"))
            .then(|| req.get("permission"))
            .flatten()
            .filter(|p| p.get("type").and_then(|t| t.as_str()) == Some("minecraft:command_level"))
            .and_then(|p| p.get("level"))
            .and_then(|l| l.as_str());
        let rank = |l: &str| COMMAND_LEVELS.iter().position(|x| *x == l);
        match (level.and_then(rank), rank(FUNCTION_PERMISSION_LEVEL)) {
            (Some(need), Some(have)) => need <= have,
            _ => false,
        }
    }
}

/// The loaded command tree.
#[derive(Debug, serde::Serialize)]
pub struct CommandTree {
    root: Node,
}

/// Why a command line failed validation.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct CommandError {
    /// The offending line.
    pub line: String,
    /// Human-readable reason.
    pub reason: String,
}

/// What one node of a clause is.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub enum StepKind {
    /// A literal node: the token is the node's own name.
    Literal,
    /// An argument node, with the parser the tree names for it.
    Argument {
        /// The parser (`minecraft:entity`, `brigadier:string`, …).
        parser: String,
        /// The registry the parser's `registry` property names
        /// (`minecraft:resource` of `minecraft:mob_effect`), when it has one.
        registry: Option<String>,
    },
}

/// One node a clause passed, with the tokens it took.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Step {
    /// The node's name as the tree keys it: a literal's text, an argument's
    /// declared name.
    pub name: String,
    /// Literal or argument.
    pub kind: StepKind,
    /// The tokens the node took: one, or a fixed arity's (`vec3` takes three),
    /// or the rest of the line for a greedy argument.
    pub tokens: Vec<String>,
}

impl Step {
    /// The argument's parser, `None` for a literal.
    pub fn parser(&self) -> Option<&str> {
        match &self.kind {
            StepKind::Literal => None,
            StepKind::Argument { parser, .. } => Some(parser),
        }
    }

    /// The registry the argument's parser names in its `registry` property,
    /// `None` for a literal or a parser with none.
    pub fn registry(&self) -> Option<&str> {
        match &self.kind {
            StepKind::Literal => None,
            StepKind::Argument { registry, .. } => registry.as_deref(),
        }
    }

    /// The node's single token (the first of a multi-token argument).
    pub fn token(&self) -> &str {
        self.tokens.first().map(String::as_str).unwrap_or("")
    }
}

/// Where a clause stops.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum ClauseEnd {
    /// The line ends at an executable node.
    Line,
    /// The last node redirects: the next clause starts at the redirect's
    /// target (`execute as <targets>` → `execute`, `tp` → `teleport`).
    Redirect,
    /// The last node runs another command (`execute … run`, `return run`):
    /// the next clause starts at the root.
    Run,
}

/// One clause of a parse: the path of tree nodes from the root, or from a
/// redirect's target, to the node where the line ends, redirects, or runs
/// another command.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Clause {
    /// The path of the node the clause starts at: empty for the root,
    /// `["execute"]` after an `execute` sub-command's redirect.
    pub start: Vec<String>,
    /// The nodes the clause passed, in order.
    pub steps: Vec<Step>,
    /// Where it stops.
    pub end: ClauseEnd,
}

impl Clause {
    /// The clause's whole path of node names: its start, then its steps.
    pub fn path(&self) -> Vec<&str> {
        self.start
            .iter()
            .map(String::as_str)
            .chain(self.steps.iter().map(|s| s.name.as_str()))
            .collect()
    }

    /// Whether the clause's path begins with `prefix`.
    pub fn starts_with(&self, prefix: &[&str]) -> bool {
        let path = self.path();
        path.len() >= prefix.len() && path[..prefix.len()] == *prefix
    }

    /// Whether the clause's path is exactly `path`.
    pub fn is(&self, path: &[&str]) -> bool {
        self.path() == path
    }

    /// The step named `name`, if the clause passed one.
    pub fn step(&self, name: &str) -> Option<&Step> {
        self.steps.iter().find(|s| s.name == name)
    }

    /// The single token the step named `name` took.
    pub fn arg(&self, name: &str) -> Option<&str> {
        self.step(name).map(Step::token)
    }

    /// Whether this clause is an `execute` sub-command (its path begins at
    /// `execute`).
    pub fn is_execute(&self) -> bool {
        self.path().first() == Some(&"execute")
    }
}

/// One way the pinned tree parses a line: its clauses, in order.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Parse {
    /// The clauses, left to right.
    pub clauses: Vec<Clause>,
}

impl Parse {
    /// Every step of every clause, left to right, with its clause.
    pub fn steps(&self) -> impl Iterator<Item = (&Clause, &Step)> {
        self.clauses
            .iter()
            .flat_map(|c| c.steps.iter().map(move |s| (c, s)))
    }

    /// Every token the parse took, left to right.
    pub fn tokens(&self) -> impl Iterator<Item = &str> {
        self.steps()
            .flat_map(|(_, s)| s.tokens.iter().map(String::as_str))
    }

    /// The clause the line ends in.
    pub fn last(&self) -> &Clause {
        self.clauses
            .last()
            .expect("a parse has at least one clause")
    }

    /// Every entity selector the line holds (`@a[…]`, `@s`, …): the tokens of
    /// its entity and score-holder arguments, and of a chat message, which the
    /// game reads selectors out of. A player name or a UUID is not a selector.
    pub fn selectors(&self) -> impl Iterator<Item = Selector<'_>> {
        self.steps()
            .filter(|(_, s)| {
                matches!(
                    s.parser(),
                    Some("minecraft:entity" | "minecraft:score_holder" | "minecraft:message")
                )
            })
            .flat_map(|(_, s)| s.tokens.iter().filter_map(|t| Selector::read(t)))
    }

    /// The function every `minecraft:function` argument of the line names, as
    /// written (`ns:path`, or `#ns:path` for a tag), left to right: `function`,
    /// `schedule function`, `execute if|unless function`, at any depth of
    /// `execute … run` and `return run`.
    pub fn functions_named(&self) -> impl Iterator<Item = &str> {
        self.steps()
            .filter(|(_, s)| s.parser() == Some("minecraft:function"))
            .map(|(_, s)| s.token())
    }
}

/// An entity selector, read the one way every consumer reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selector<'a> {
    /// The whole token, `@a[tag=x]`.
    pub token: &'a str,
    /// The variable, `@a`, `@e`, `@s`, `@p`, `@r`, `@n`.
    pub kind: &'a str,
    /// The text between the brackets, empty when there are none.
    pub args: &'a str,
}

impl<'a> Selector<'a> {
    /// The selector a token spells, or `None` when it is not one.
    pub fn read(token: &'a str) -> Option<Selector<'a>> {
        let kind = token.get(..2).filter(|k| k.starts_with('@'))?;
        let args = token[2..]
            .strip_prefix('[')
            .and_then(|a| a.strip_suffix(']'))
            .unwrap_or("");
        Some(Selector { token, kind, args })
    }

    /// The selector's top-level `key=value` terms, nested blocks whole.
    pub fn terms(&self) -> impl Iterator<Item = &'a str> {
        crate::compiler::affordance::selector_terms(self.args)
    }

    /// The selector's stated `limit`.
    pub fn limit(&self) -> Option<u64> {
        self.terms()
            .find_map(|t| t.strip_prefix("limit="))
            .and_then(|n| n.parse::<u64>().ok())
    }

    /// Whether the selector states `type=player`.
    pub fn is_player_type(&self) -> bool {
        self.terms()
            .any(|t| t == "type=player" || t == "type=minecraft:player")
    }

    /// Every `scores={…}` block, as its `(objective, range)` clauses.
    pub fn score_blocks(&self) -> Vec<Vec<(String, String)>> {
        self.terms()
            .filter_map(|t| t.strip_prefix("scores="))
            .filter_map(|b| b.strip_prefix('{').and_then(|b| b.strip_suffix('}')))
            .map(|block| {
                block
                    .split(',')
                    .filter_map(|pair| pair.split_once('='))
                    .map(|(o, spec)| (o.trim().to_string(), spec.trim().to_string()))
                    .collect::<Vec<_>>()
            })
            .filter(|b| !b.is_empty())
            .collect()
    }

    /// The tags the selector requires or forbids (`tag=x`, `tag=!x`), by name.
    pub fn tags(&self) -> impl Iterator<Item = &'a str> {
        self.terms()
            .filter_map(|t| t.strip_prefix("tag="))
            .map(|t| t.strip_prefix('!').unwrap_or(t))
            .filter(|t| !t.is_empty())
    }

    /// The tags the selector requires (`tag=x`), by name; a forbidden tag
    /// (`tag=!x`) and the bare `tag=` are not among them.
    pub fn required_tags(&self) -> impl Iterator<Item = &'a str> {
        self.terms()
            .filter_map(|t| t.strip_prefix("tag="))
            .filter(|t| !t.is_empty() && !t.starts_with('!'))
    }

    /// The teams the selector names (`team=x`, `team=!x`).
    pub fn teams(&self) -> impl Iterator<Item = &'a str> {
        self.terms()
            .filter_map(|t| t.strip_prefix("team="))
            .map(|t| t.strip_prefix('!').unwrap_or(t))
            .filter(|t| !t.is_empty())
    }
}

/// The pinned command tree, loaded once.
static PINNED: LazyLock<CommandTree> = LazyLock::new(CommandTree::v1_21_11);

/// What the walk ignores, for the second pass that says why a line failed.
#[derive(Clone, Copy, serde::Serialize)]
struct Leniency {
    /// Treat every separator as one space.
    loose: bool,
    /// Pass every node whatever its permission.
    permissions: bool,
}

/// The walk's state across one line.
#[derive(serde::Serialize)]
struct Walk<'t> {
    tokens: &'t [String],
    loose: &'t [bool],
    lenient: Leniency,
    /// The longest chat message a failed branch met, for the reason.
    too_long: Option<usize>,
    /// Every complete parse, in the order the walk found them.
    out: Vec<Parse>,
}

impl CommandTree {
    /// Load the vendored 1.21.11 command tree (embedded at compile time).
    pub fn v1_21_11() -> Self {
        let raw = include_str!("../../data/commands-1.21.11.json");
        let root: Node = serde_json::from_str(raw).expect("vendored command tree is valid JSON");
        Self { root }
    }

    /// The vendored 1.21.11 tree, loaded once for the process.
    pub fn pinned() -> &'static CommandTree {
        &PINNED
    }

    /// The **literal** children of the node a path of node names reaches, in
    /// the tree's own (sorted) order — `None` when the path leaves the tree.
    ///
    /// A path segment names a child exactly as the tree does: a literal by its
    /// text, an argument by its declared name. `["bossbar", "set", "id",
    /// "color"]` answers the seven colours the pinned game draws. This is how a
    /// rule that needs a vocabulary the game fixes reads it from the one
    /// authority every emitted line is already held to, instead of keeping a
    /// second copy that could drift from it.
    pub fn literals_under(&self, path: &[&str]) -> Option<Vec<&str>> {
        let mut node = &self.root;
        for seg in path {
            node = node.children.get(*seg)?;
        }
        Some(
            node.children
                .iter()
                .filter(|(_, n)| n.node_type == "literal")
                .map(|(k, _)| k.as_str())
                .collect(),
        )
    }

    /// Whether a path of node names, from the root, is one the tree holds.
    pub fn holds_path(&self, path: &[&str]) -> bool {
        let mut node = &self.root;
        for seg in path {
            match node.children.get(*seg) {
                Some(child) => node = child,
                None => return false,
            }
        }
        true
    }

    /// The parser of the argument node a path of node names reaches: `None`
    /// for a literal, or when the path leaves the tree.
    pub fn parser_at(&self, path: &[&str]) -> Option<&str> {
        let mut node = &self.root;
        for seg in path {
            node = node.children.get(*seg)?;
        }
        node.parser.as_deref()
    }

    /// Every clause end the tree holds — each node that is executable,
    /// redirects, or is a `run` leaf — as its path of node names from the
    /// root, in the tree's own order.
    pub fn clause_ends(&self) -> Vec<Vec<String>> {
        fn walk(node: &Node, path: &mut Vec<String>, out: &mut Vec<Vec<String>>) {
            for (name, child) in &node.children {
                path.push(name.clone());
                let run_leaf =
                    child.children.is_empty() && !child.executable && child.redirect.is_none();
                if child.executable || child.redirect.is_some() || run_leaf {
                    out.push(path.clone());
                }
                walk(child, path, out);
                path.pop();
            }
        }
        let mut out = Vec::new();
        walk(&self.root, &mut Vec::new(), &mut out);
        out
    }

    /// Every way the pinned tree parses a line, at the level a function runs
    /// at ([`FUNCTION_PERMISSION_LEVEL`]): empty for a blank line or a `#`
    /// comment, an [`CommandError`] when there is none. This is the one walk:
    /// [`CommandTree::validate_line`] is it with the parse discarded, and every
    /// reading of a line — its calls, its score reads, its forks, its writes —
    /// is taken from what it returns.
    ///
    /// Where a line has more than one parse (`test runfailed 1` is both
    /// `<numberOfTimes>` and `<onlyRequiredTests>`, since the walk reads
    /// structure and not values), each is returned, in the order the walk
    /// finds them: a literal before an argument, arguments in the tree's
    /// order. `teleport @s 5 65 2` has one: the reading that takes `@s 5 65`
    /// as a place leaves a token nothing takes.
    pub fn parse_line(&self, line: &str) -> Result<Vec<Parse>, CommandError> {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            return Ok(Vec::new());
        }
        // A leading `$` marks a macro line (`$say [DelveNote] pos=$(x) …`). The
        // structural skeleton must still match the command tree after expansion;
        // strip the `$` and validate the remainder. `$(name)` placeholders sit
        // inside single balanced tokens, so they do not perturb arity.
        let trimmed = trimmed.strip_prefix('$').unwrap_or(trimmed);
        // mcfunction lines carry no leading slash; tolerate one anyway.
        let body = trimmed.strip_prefix('/').unwrap_or(trimmed);
        let fail = |reason: String| CommandError {
            line: line.to_string(),
            reason,
        };
        let (tokens, loose) = tokenize(body).map_err(fail)?;
        if tokens.is_empty() {
            return Err(fail("a macro marker with no command".to_string()));
        }
        if let Some(reason) = snbt_range_error(body) {
            return Err(fail(reason));
        }
        if let Some(reason) = forceload_area_error(&tokens) {
            return Err(fail(reason));
        }
        if let Some(reason) = sound_position_error(&tokens) {
            return Err(fail(reason));
        }
        let strict = Leniency {
            loose: false,
            permissions: false,
        };
        let walk = self.walk(&tokens, &loose, strict);
        if !walk.out.is_empty() {
            return Ok(walk.out);
        }
        let passes = |lenient: Leniency| !self.walk(&tokens, &loose, lenient).out.is_empty();
        let reason = if let Some(k) = loose.iter().position(|&l| l)
            && passes(Leniency {
                loose: true,
                ..strict
            }) {
            format!(
                "the separator before `{}` is not exactly one space: 1.21.11 parses one \
                 ' ' between arguments, and any other separator (a second space, a tab) \
                 refuses the whole function (\"Incorrect argument for command\")",
                tokens[k]
            )
        } else if let Some(chars) = walk.too_long {
            format!(
                "a chat message of {chars} characters: the 1.21.11 message argument takes at \
                 most {MESSAGE_MAX_CHARS}, and the server refuses to load the whole function \
                 (\"Chat message was too long ({chars} > maximum {MESSAGE_MAX_CHARS} \
                 characters)\"). Stamp one message per entry"
            )
        } else if passes(Leniency {
            loose: false,
            permissions: true,
        }) {
            format!(
                "passes a node above the level a function runs at: a delve's functions run at \
                 `function-permission-level=2`, which the 1.21.11 tree spells \
                 `{FUNCTION_PERMISSION_LEVEL}`, and this line needs `{}` or higher (root `{}`)",
                self.level_needed(&tokens).unwrap_or("admins"),
                tokens.first().map(String::as_str).unwrap_or("")
            )
        } else {
            format!(
                "does not match the 1.21.11 command tree (root `{}`)",
                tokens.first().map(String::as_str).unwrap_or("")
            )
        };
        Err(fail(reason))
    }

    /// Validate a single command line. `Ok(())` if the pinned tree parses it
    /// at the level a function runs at, an [`CommandError`] otherwise. Blank
    /// lines and `#` comments are accepted. It is [`CommandTree::parse_line`]
    /// with the parse discarded.
    pub fn validate_line(&self, line: &str) -> Result<(), CommandError> {
        self.parse_line(line).map(|_| ())
    }

    /// Validate every line of an mcfunction body, returning all failures.
    pub fn validate_function(&self, body: &str) -> Vec<CommandError> {
        body.lines()
            .filter_map(|l| self.validate_line(l).err())
            .collect()
    }

    /// The highest level a node on the leading literal path of `tokens` asks,
    /// for the reason a line above a function's level is refused.
    fn level_needed(&self, tokens: &[String]) -> Option<&str> {
        let mut node = &self.root;
        let mut need: Option<&str> = None;
        for tok in tokens {
            let Some(child) = node.children.get(tok) else {
                break;
            };
            if !child.permitted() {
                need = child
                    .permissions
                    .as_ref()
                    .and_then(|p| p.get("permission"))
                    .and_then(|p| p.get("level"))
                    .and_then(|l| l.as_str());
            }
            node = child;
        }
        need
    }

    /// Walk a line's tokens through the tree, collecting every complete parse.
    fn walk<'t>(&self, tokens: &'t [String], loose: &'t [bool], lenient: Leniency) -> Walk<'t> {
        let mut w = Walk {
            tokens,
            loose,
            lenient,
            too_long: None,
            out: Vec::new(),
        };
        self.descend(
            &self.root.children,
            &[],
            &mut Vec::new(),
            &mut Vec::new(),
            0,
            &mut w,
        );
        w
    }

    /// Match `tokens[i..]` against `kids`, the children of the node the
    /// current clause stands at. `done` holds the clauses already closed,
    /// `steps` the open clause's nodes so far, `start` the path it began at.
    ///
    /// Brigadier tries the literal first, then each argument branch
    /// (order-independent), and the walk keeps every branch that completes —
    /// so an ambiguous line like `test runfailed 1` yields both parses.
    ///
    /// `loose[k]` says the separator before `tokens[k]` was not exactly one
    /// space (see [`tokenize`]). Brigadier skips one `' '` between nodes and
    /// nothing else, so a loose separator may stand before no literal and
    /// inside no fixed-arity argument — only within a greedy tail, which reads
    /// the rest of the line verbatim.
    fn descend(
        &self,
        kids: &BTreeMap<String, Node>,
        start: &[String],
        done: &mut Vec<Clause>,
        steps: &mut Vec<Step>,
        i: usize,
        w: &mut Walk<'_>,
    ) {
        let tok = &w.tokens[i];
        let loose_ok = |w: &Walk<'_>, k: usize| w.lenient.loose || !w.loose[k];
        // 1) exact literal.
        if let Some(child) = kids.get(tok)
            && child.node_type == "literal"
            && loose_ok(w, i)
            && (w.lenient.permissions || child.permitted())
        {
            steps.push(Step {
                name: tok.clone(),
                kind: StepKind::Literal,
                tokens: vec![tok.clone()],
            });
            self.after(child, start, done, steps, i + 1, w);
            steps.pop();
        }
        // 2) every argument branch.
        for (name, child) in kids.iter().filter(|(_, n)| n.node_type == "argument") {
            if !(w.lenient.permissions || child.permitted()) {
                continue;
            }
            // Single-entity arity (round-7, live-server proven): a
            // `minecraft:entity` argument whose tree properties say
            // `amount: "single"` REJECTS a multi-entity selector. `/damage @a[…]
            // 40 minecraft:generic` is structurally well-formed but the server
            // refuses to load the whole function ("Only one entity is allowed,
            // but the provided selector allows more than one") — silently
            // deleting every beat in it. The tree carries the fact, so the
            // compiler enforces it rather than leaving it to folklore.
            if single_entity_violation(child, tok) {
                continue;
            }
            let parser = child.parser.clone().unwrap_or_default();
            let registry = child
                .properties
                .as_ref()
                .and_then(|p| p.get("registry"))
                .and_then(|r| r.as_str())
                .map(str::to_string);
            match arity(child) {
                Arity::Greedy => {
                    // A chat message longer than the parser takes is a parse
                    // failure (see the module docs).
                    if child.parser.as_deref() == Some("minecraft:message") {
                        let chars = message_chars(&w.tokens[i..]);
                        if chars > MESSAGE_MAX_CHARS {
                            w.too_long = Some(chars);
                            continue;
                        }
                    }
                    // Consumes the rest of the line.
                    if child.executable {
                        steps.push(Step {
                            name: name.clone(),
                            kind: StepKind::Argument {
                                parser: parser.clone(),
                                registry: registry.clone(),
                            },
                            tokens: w.tokens[i..].to_vec(),
                        });
                        let mut clauses = done.clone();
                        clauses.push(Clause {
                            start: start.to_vec(),
                            steps: steps.clone(),
                            end: ClauseEnd::Line,
                        });
                        w.out.push(Parse { clauses });
                        steps.pop();
                    }
                }
                Arity::Fixed(n) => {
                    if i + n <= w.tokens.len() && (i..i + n).all(|k| loose_ok(w, k)) {
                        steps.push(Step {
                            name: name.clone(),
                            kind: StepKind::Argument {
                                parser: parser.clone(),
                                registry: registry.clone(),
                            },
                            tokens: w.tokens[i..i + n].to_vec(),
                        });
                        self.after(child, start, done, steps, i + n, w);
                        steps.pop();
                    }
                }
            }
        }
    }

    /// The walk has just passed `node`, with `tokens[i..]` left: close the
    /// parse, close the clause and follow a redirect or a `run`, or go on
    /// into the node's children.
    fn after(
        &self,
        node: &Node,
        start: &[String],
        done: &mut Vec<Clause>,
        steps: &mut Vec<Step>,
        i: usize,
        w: &mut Walk<'_>,
    ) {
        if i >= w.tokens.len() {
            if node.executable {
                let mut clauses = done.clone();
                clauses.push(Clause {
                    start: start.to_vec(),
                    steps: steps.clone(),
                    end: ClauseEnd::Line,
                });
                w.out.push(Parse { clauses });
            }
            return;
        }
        if !node.children.is_empty() {
            self.descend(&node.children, start, done, steps, i, w);
            return;
        }
        // The node ends the clause: a redirect to its target, or — for a
        // non-executable leaf with no children, `execute … run` — the root.
        let (end, next_start, target): (ClauseEnd, Vec<String>, &Node) = match &node.redirect {
            Some(path) => (ClauseEnd::Redirect, path.clone(), self.resolve(path)),
            None if !node.executable => (ClauseEnd::Run, Vec::new(), &self.root),
            None => return,
        };
        done.push(Clause {
            start: start.to_vec(),
            steps: std::mem::take(steps),
            end,
        });
        self.descend(&target.children, &next_start, done, &mut Vec::new(), i, w);
        let closed = done.pop().expect("the clause pushed above");
        *steps = closed.steps;
    }

    /// Resolve a redirect path (e.g. `["execute"]`) from the root.
    fn resolve(&self, path: &[String]) -> &Node {
        let mut node = &self.root;
        for seg in path {
            match node.children.get(seg) {
                Some(child) => node = child,
                None => return &self.root,
            }
        }
        node
    }
}

/// Does `tok` violate a `minecraft:entity` argument's declared single-entity
/// arity? `@p`/`@r`/`@s` and a bare player name select one by definition; `@a`
/// and `@e` select many unless the selector body pins `limit=1`.
fn single_entity_violation(node: &Node, tok: &str) -> bool {
    if node.parser.as_deref() != Some("minecraft:entity") {
        return false;
    }
    let single = node
        .properties
        .as_ref()
        .and_then(|p| p.get("amount"))
        .and_then(|a| a.as_str())
        == Some("single");
    if !single {
        return false;
    }
    let multi = tok.starts_with("@a") || tok.starts_with("@e");
    multi && !tok.contains("limit=1")
}

/// An SNBT integer literal whose suffix cannot hold its value, e.g. the
/// `text_opacity:255b` that makes 1.21.11 refuse a whole function.
/// NBT bytes and shorts are **signed**: `b` is -128..=127 and `s` is
/// -32768..=32767, so "fully opaque" is `-1b`, never `255b`.
///
/// Deliberately narrow, so it cannot mistake text for a number:
/// - quoted spans (`"…"`, `'…'`) are skipped entirely — a literal `255b` inside
///   a `text:'{"text":"…"}'` component is prose, not a value;
/// - the number must sit in an SNBT **value position**: the first non-space
///   character before it is one of `:,[{;=`;
/// - and it must END there: the character after the suffix may not continue an
///   identifier (so `minecraft:music_disc_11`, `room2b`, `dw.o_5b` are not
///   numbers and are never examined).
///
/// Everything outside that shape is left to mecha and the server, exactly as the
/// rest of this validator's value-blindness is — including a bare
/// `… set value 200b`, where the number stands alone as its own token and is
/// therefore indistinguishable from a word in a `/say`. Narrow and sound beats
/// wide and guessing: the shape that actually ships NBT is `key:value`.
fn snbt_range_error(s: &str) -> Option<String> {
    let b: Vec<char> = s.chars().collect();
    let mut i = 0;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    while i < b.len() {
        let ch = b[i];
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        if ch == '"' || ch == '\'' {
            quote = Some(ch);
            i += 1;
            continue;
        }
        if !ch.is_ascii_digit() && ch != '-' {
            i += 1;
            continue;
        }
        // Candidate number start: must sit in an SNBT value position.
        let mut before = i;
        while before > 0 && b[before - 1].is_whitespace() {
            before -= 1;
        }
        let opens = before > 0 && matches!(b[before - 1], ':' | ',' | '[' | '{' | ';' | '=');
        let mut j = i;
        if b[j] == '-' {
            j += 1;
        }
        let digits_start = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j == digits_start || !opens {
            // Not a number here, or not a value position: skip the whole run so a
            // digit inside an identifier is never re-examined as a fresh start.
            i = j.max(i + 1);
            continue;
        }
        let suffix = b.get(j).copied();
        let ends = b
            .get(j + 1)
            .is_none_or(|c| !c.is_ascii_alphanumeric() && *c != '_' && *c != '.');
        if ends && let Some(sfx) = suffix {
            let range = match sfx {
                'b' | 'B' => Some((-128i64, 127i64, "byte")),
                's' | 'S' => Some((-32768i64, 32767i64, "short")),
                _ => None,
            };
            if let Some((lo, hi, name)) = range {
                let text: String = b[i..j].iter().collect();
                let value: i64 = text.parse().unwrap_or(i64::MAX);
                if value < lo || value > hi {
                    return Some(format!(
                        "SNBT `{text}{sfx}` is out of range for an NBT {name} ({lo}..={hi}) — \
                         1.21.11 answers \"Failed to parse number: Value out of range\" and \
                         refuses to load the whole function"
                    ));
                }
            }
        }
        i = j + usize::from(suffix.is_some());
    }
    None
}

/// The most chunks one `forceload` command may name, on the pinned server.
///
/// Read off the server itself rather than a wiki: `forceload add 992 992 1247
/// 1247` (16 × 16) is answered `Marked 256 chunks …`, and one chunk more on
/// either axis — including the 1 × 257 strip, so the bound is on the **area**
/// and not on a side — is answered `Too many chunks in the specified area
/// (maximum 256, but specified N)`. `forceload remove` over a rectangle is
/// judged by the same handler and refuses identically; `forceload remove <x>
/// <z>` names one chunk and can never reach it.
pub const FORCELOAD_MAX_CHUNKS: i64 = 256;

/// The longest text the 1.21.11 `minecraft:message` argument parses, in UTF-16
/// code units (Java's `String.length()`), from its own refusal: "Chat message was
/// too long (707 > maximum 256 characters)".
pub const MESSAGE_MAX_CHARS: usize = 256;

/// A message argument's length as the server counts it: the tokens rejoined by
/// the single spaces the emitter writes, in UTF-16 code units, with every macro
/// placeholder `$(name)` counted as nothing.
fn message_chars(tokens: &[String]) -> usize {
    let text = tokens.join(" ");
    let mut literal = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some(start) = rest.find("$(") {
        literal.push_str(&rest[..start]);
        match rest[start..].find(')') {
            Some(end) => rest = &rest[start + end + 1..],
            None => {
                rest = &rest[start..];
                break;
            }
        }
    }
    literal.push_str(rest);
    literal.encode_utf16().count()
}

/// The longest side a split tile may have. 16 × 16 is exactly
/// [`FORCELOAD_MAX_CHUNKS`], so a tile capped on both axes is always inside the
/// ceiling however the two sides fall out.
const FORCELOAD_TILE_CHUNKS: i64 = 16;

/// The `forceload add` line(s) that mark every chunk touched by the world-block
/// rectangle `(x1, z1)..(x2, z2)` — **the only way this compiler emits one.**
///
/// A single command cannot name more than [`FORCELOAD_MAX_CHUNKS`] chunks, and
/// the span is not something a creator writes: it is derived, from a piece's own
/// bounding box or from the ring a horizon grows around one. A 101 × 101 piece
/// under a `valley` horizon derives `-76 -76 176 176` — 17 × 17 = 289 chunks —
/// which the server refuses whole. Refusing at compile time instead would hand
/// the creator a legal piece under a legal horizon and no act that clears it, so
/// the span is **split** rather than refused, and the creator never has to know:
/// vanilla caps what one command may name, never how many chunks a world may
/// hold.
///
/// A rectangle already inside the ceiling emits exactly the line it always did,
/// coordinates and all, so every campaign and every baseline that never reached
/// the ceiling is byte-identical. Only what the server refuses changes shape.
///
/// The split is a grid: each axis is cut into `ceil(len / 16)` runs of as near
/// equal length as they divide, so no tile exceeds 16 chunks on a side and none
/// is a one-chunk sliver beside a full one. Tiles are emitted x-major, each
/// named by the block coordinates of its own chunk range — the same chunk set the
/// caller asked for, in `ceil(w/16) * ceil(h/16)` commands.
pub fn forceload_add_lines(x1: i32, z1: i32, x2: i32, z2: i32) -> Vec<String> {
    let (cx0, cx1) = chunk_bounds(x1, x2);
    let (cz0, cz1) = chunk_bounds(z1, z2);
    let w = i64::from(cx1 - cx0) + 1;
    let h = i64::from(cz1 - cz0) + 1;
    if w * h <= FORCELOAD_MAX_CHUNKS {
        return vec![format!("forceload add {x1} {z1} {x2} {z2}")];
    }
    let mut out = Vec::new();
    for (ax0, ax1) in chunk_runs(cx0, cx1, FORCELOAD_TILE_CHUNKS) {
        for (az0, az1) in chunk_runs(cz0, cz1, FORCELOAD_TILE_CHUNKS) {
            out.push(format!(
                "forceload add {} {} {} {}",
                ax0 * 16,
                az0 * 16,
                ax1 * 16 + 15,
                az1 * 16 + 15
            ));
        }
    }
    out
}

/// [`forceload_add_lines`], cut finer: each line names at most `chunks` chunks
/// (a square of whole chunks on a side), and is returned with the chunks it
/// names, so a caller that spreads them over ticks can count them.
pub fn forceload_add_within(
    x1: i32,
    z1: i32,
    x2: i32,
    z2: i32,
    chunks: u64,
) -> Vec<(String, Vec<(i32, i32)>)> {
    let side = (1i64..=FORCELOAD_TILE_CHUNKS)
        .rev()
        .find(|s| (s * s) as u64 <= chunks)
        .unwrap_or(1);
    let (cx0, cx1) = chunk_bounds(x1, x2);
    let (cz0, cz1) = chunk_bounds(z1, z2);
    let named = |ax0: i32, az0: i32, ax1: i32, az1: i32| -> Vec<(i32, i32)> {
        (ax0..=ax1)
            .flat_map(|x| (az0..=az1).map(move |z| (x, z)))
            .collect()
    };
    let all = (i64::from(cx1 - cx0) + 1) * (i64::from(cz1 - cz0) + 1);
    if all as u64 <= chunks {
        return forceload_add_lines(x1, z1, x2, z2)
            .into_iter()
            .map(|l| (l, named(cx0, cz0, cx1, cz1)))
            .collect();
    }
    let mut out = Vec::new();
    for (ax0, ax1) in chunk_runs(cx0, cx1, side) {
        for (az0, az1) in chunk_runs(cz0, cz1, side) {
            for l in forceload_add_lines(ax0 * 16, az0 * 16, ax1 * 16 + 15, az1 * 16 + 15) {
                out.push((l, named(ax0, az0, ax1, az1)));
            }
        }
    }
    out
}

/// The inclusive chunk range two world-block coordinates cover, either order.
fn chunk_bounds(a: i32, b: i32) -> (i32, i32) {
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    (lo.div_euclid(16), hi.div_euclid(16))
}

/// Cut the inclusive chunk range `lo..=hi` into the fewest runs of at most
/// `most` chunks, as near equal in length as they divide. The
/// remainder is spread over the leading runs, so the longest and the shortest run
/// differ by at most one chunk and the result is a pure function of the range.
fn chunk_runs(lo: i32, hi: i32, most: i64) -> Vec<(i32, i32)> {
    let len = i64::from(hi - lo) + 1;
    // `len` is a chunk count and therefore >= 1, so this is a plain ceiling
    // divide (signed `div_ceil` is not stable on the pinned toolchain).
    let n = (len + most - 1) / most;
    let base = len / n;
    let extra = len % n;
    let mut runs = Vec::with_capacity(n as usize);
    let mut start = i64::from(lo);
    for k in 0..n {
        let this = base + i64::from(k < extra);
        runs.push((start as i32, (start + this - 1) as i32));
        start += this;
    }
    runs
}

/// A `forceload` whose rectangle covers more chunks than one command may name.
///
/// The tree cannot say this: `<column_pos>` accepts any pair of numbers, and the
/// bound lives in the command's handler. So it is asked here, of every emitted
/// line, from every emission site — the campaign compiler and the gallery
/// admission pack alike. [`forceload_add_lines`] is what keeps the answer `None`;
/// this is what makes a second emitter that forgets it impossible to ship.
///
/// Judged only when all four coordinates are plain integers. A relative or local
/// coordinate (`~`, `^`) resolves against an execution position this compiler
/// does not know, so it is left to the server exactly as the rest of this
/// validator's value-blindness is; the compiler emits none.
fn forceload_area_error(tokens: &[String]) -> Option<String> {
    for i in 0..tokens.len() {
        if tokens[i] != "forceload" {
            continue;
        }
        if !matches!(
            tokens.get(i + 1).map(String::as_str),
            Some("add" | "remove")
        ) {
            continue;
        }
        // Four coordinates is `<from> <to>`, a rectangle. Two is `<from>` alone,
        // one chunk, which can never reach the ceiling.
        let Some(slots) = tokens.get(i + 2..i + 6) else {
            continue;
        };
        let coords: Vec<i32> = slots.iter().filter_map(|t| t.parse::<i32>().ok()).collect();
        if coords.len() != 4 {
            continue;
        }
        let (cx0, cx1) = chunk_bounds(coords[0], coords[2]);
        let (cz0, cz1) = chunk_bounds(coords[1], coords[3]);
        let chunks = (i64::from(cx1 - cx0) + 1) * (i64::from(cz1 - cz0) + 1);
        if chunks > FORCELOAD_MAX_CHUNKS {
            let verb = &tokens[i + 1];
            return Some(format!(
                "`forceload {verb}` names {chunks} chunks ([{cx0}, {cz0}]..[{cx1}, {cz1}]) and one \
                 command may name at most {FORCELOAD_MAX_CHUNKS} — 1.21.11 answers \"Too many \
                 chunks in the specified area (maximum {FORCELOAD_MAX_CHUNKS}, but specified \
                 {chunks})\", marks nothing at all, and runs the rest of the function anyway. \
                 Emit the span through `commands::forceload_add_lines`, which splits it."
            ));
        }
    }
    None
}

/// A `playsound` whose position the line does not state: no position, or a
/// relative or local one (`~`, `^`), with no `execute … at` / `positioned`
/// before it on the line.
///
/// Not a bound the server keeps: the line runs, and plays the sound at the
/// command source. Every function the compiler emits runs from the server's
/// source (the tick, setup, a schedule) or `as` a player without `at`, and that
/// source stands at the world spawn — so the sound reaches a player within its
/// range of the spawn there, and a player beyond it not at all. The emitter owes
/// a sound that plays where its listener is, on the line itself: `execute as
/// <who> at @s run playsound … @s`, or an explicit position for a sound that
/// stands at a mark. A `$(name)` macro coordinate counts as stated.
///
/// The `at` / `positioned` test reads the tokens before `playsound` on the
/// line: a token that is exactly one of the two words. An argument spelled
/// that way would satisfy it; the compiler emits no such argument.
fn sound_position_error(tokens: &[String]) -> Option<String> {
    for (k, tok) in tokens.iter().enumerate() {
        if tok != "playsound" || !(k == 0 || tokens[k - 1] == "run") {
            continue;
        }
        let positioned = tokens[..k].iter().any(|t| t == "at" || t == "positioned");
        let stated = tokens
            .get(k + 4..k + 7)
            .is_some_and(|p| p.iter().all(|t| !t.starts_with('~') && !t.starts_with('^')));
        if !positioned && !stated {
            return Some(
                "a `playsound` with no stated position and no `execute … at`/`positioned` \
                 before it plays at the command source, which for every function the \
                 compiler emits is the world spawn: a player beyond the sound's range of \
                 the spawn never hears it. Emit `execute as <who> at @s run playsound … @s`, \
                 or name the position"
                    .to_string(),
            );
        }
    }
    None
}

/// Token arity of an argument parser.
enum Arity {
    Fixed(usize),
    Greedy,
}

fn arity(node: &Node) -> Arity {
    match node.parser.as_deref() {
        Some("minecraft:vec3") | Some("minecraft:block_pos") => Arity::Fixed(3),
        Some("minecraft:vec2") | Some("minecraft:column_pos") | Some("minecraft:rotation") => {
            Arity::Fixed(2)
        }
        Some("minecraft:message") => Arity::Greedy,
        Some("brigadier:string") => {
            let greedy = node
                .properties
                .as_ref()
                .and_then(|p| p.get("type"))
                .and_then(|t| t.as_str())
                == Some("greedy");
            if greedy {
                Arity::Greedy
            } else {
                Arity::Fixed(1)
            }
        }
        _ => Arity::Fixed(1),
    }
}

/// Split a command line into tokens, keeping brace/bracket-balanced and quoted
/// spans together (so `{…}`, `[…]`, and `"…"`/`'…'` count as single tokens).
///
/// Returns the tokens and, per token, whether the separator before it was
/// anything other than exactly one `' '` — a second space or a tab. The server
/// trims the line and then skips ONE space between nodes, so a loose separator
/// outside a greedy tail is a refused function (live on the pinned 1.21.11:
/// `execute  if …`, `… matches 1 run  say …`, `tp @s 0  64 0` and a tab after
/// `execute` each fail to load, while `say  hello` and `say hello  world` load).
/// Whitespace inside a balanced or quoted span is the span's own business.
pub(crate) fn tokenize(s: &str) -> Result<(Vec<String>, Vec<bool>), String> {
    tokenize_at(s).map(|(tokens, loose, _)| (tokens, loose))
}

/// **The byte range of every token of a line**, in the line as written, as the
/// walk ([`CommandTree::parse_line`]) splits it: the same trimming, the same
/// macro marker and slash, the same [`tokenize`]. A parse takes the tokens in
/// order, every step its own run of them ([`Parse::tokens`]), so the `k`-th
/// token of a parse lies at the `k`-th range. `None` when the line does not
/// tokenize.
pub fn token_spans(line: &str) -> Option<Vec<std::ops::Range<usize>>> {
    let lead = line.len() - line.trim_start().len();
    let trimmed = line.trim();
    let after_macro = trimmed.strip_prefix('$').unwrap_or(trimmed);
    let body = after_macro.strip_prefix('/').unwrap_or(after_macro);
    let at = lead + (trimmed.len() - body.len());
    let (tokens, _, starts) = tokenize_at(body).ok()?;
    Some(
        tokens
            .iter()
            .zip(starts)
            .map(|(t, s)| at + s..at + s + t.len())
            .collect(),
    )
}

/// A line's tokens, whether the separator before each was loose, and the
/// byte offset each starts at.
type Tokens = (Vec<String>, Vec<bool>, Vec<usize>);

/// [`tokenize`], with the byte offset in `s` each token starts at.
fn tokenize_at(s: &str) -> Result<Tokens, String> {
    let mut tokens = Vec::new();
    let mut loose = Vec::new();
    let mut starts = Vec::new();
    // The whitespace run since the last token ended (`None` before the first).
    let mut sep: Option<String> = None;
    let mut cur = String::new();
    let mut depth: i32 = 0;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (at, ch) in s.char_indices() {
        if cur.is_empty() {
            // Where the next token starts, if this character starts one.
            starts.truncate(tokens.len());
            starts.push(at);
        }
        if let Some(q) = quote {
            cur.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => {
                quote = Some(ch);
                cur.push(ch);
            }
            '{' | '[' | '(' => {
                depth += 1;
                cur.push(ch);
            }
            '}' | ']' | ')' => {
                depth -= 1;
                if depth < 0 {
                    return Err(format!("unbalanced closing `{ch}`"));
                }
                cur.push(ch);
            }
            c if c.is_whitespace() && depth == 0 => {
                if !cur.is_empty() {
                    tokens.push(std::mem::take(&mut cur));
                    sep = Some(String::new());
                }
                if let Some(run) = sep.as_mut() {
                    run.push(c);
                }
                continue;
            }
            c => cur.push(c),
        }
        // A character joined a token: if it started one, record the separator
        // that stood before it.
        if cur.chars().count() == 1 {
            loose.push(sep.as_deref().is_some_and(|run| run != " "));
        }
    }
    if quote.is_some() {
        return Err("unterminated quote".to_string());
    }
    if depth != 0 {
        return Err("unbalanced brackets".to_string());
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    starts.truncate(tokens.len());
    debug_assert_eq!(tokens.len(), loose.len());
    debug_assert_eq!(tokens.len(), starts.len());
    Ok((tokens, loose, starts))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> CommandTree {
        CommandTree::v1_21_11()
    }

    /// A sound plays where its listener is, stated on the line: under
    /// `execute … at`/`positioned`, or at an explicit position. A positionless
    /// or relative one plays at the command source, the world spawn.
    #[test]
    fn a_playsound_states_where_it_plays() {
        let t = tree();
        for ok in [
            "execute as @a at @s run playsound minecraft:block.note_block.pling player @s",
            "execute as @s at @s run playsound minecraft:block.barrel.close master @s ~ ~ ~ 0.5",
            "execute at @s run playsound minecraft:block.chain.hit player @s ~ ~ ~ 0.6 1",
            "execute as @a at @s rotated ~ 0 positioned ^0 ^0 ^-3 run playsound minecraft:entity.warden.nearby_closest master @s ~ ~ ~",
            "playsound minecraft:entity.warden.heartbeat master @a[x=0,y=60,z=0,dx=9,dy=9,dz=9] 5.5 66.5 9.5 2 1",
            "execute if score #party dw.f_x matches 1 run playsound minecraft:block.bell.use master @a 12 64 -3",
            "$playsound minecraft:block.bell.use master @a $(x) $(y) $(z)",
        ] {
            assert_eq!(t.validate_line(ok), Ok(()), "{ok}");
        }
        for bad in [
            "playsound minecraft:block.note_block.pling player @a",
            "playsound minecraft:block.chain.hit player @s ~ ~ ~ 0.6 1",
            "execute as @a run playsound minecraft:entity.experience_orb.pickup player @s",
            "execute if score #party dw.f_x matches 1 run playsound minecraft:block.bell.use master @a ~ ~1 ~",
            "execute as @a run playsound minecraft:block.bell.use master @s ^ ^ ^1",
        ] {
            let err = t.validate_line(bad).unwrap_err();
            assert!(
                err.reason.contains("plays at the command source"),
                "{bad}: {}",
                err.reason
            );
        }
    }

    /// A parse is its clauses: each a path of tree nodes, from the root or a
    /// redirect's target, to where the line ends, redirects or runs.
    #[test]
    fn a_parse_is_its_clauses() {
        let t = tree();
        let p = t
            .parse_line("execute as @a at @s if score @s dw.x matches 1.. run function g:f")
            .unwrap();
        assert_eq!(p.len(), 1);
        let shape: Vec<(Vec<&str>, ClauseEnd)> =
            p[0].clauses.iter().map(|c| (c.path(), c.end)).collect();
        assert_eq!(
            shape,
            vec![
                (vec!["execute", "as", "targets"], ClauseEnd::Redirect),
                (vec!["execute", "at", "targets"], ClauseEnd::Redirect),
                (
                    vec![
                        "execute",
                        "if",
                        "score",
                        "target",
                        "targetObjective",
                        "matches",
                        "range"
                    ],
                    ClauseEnd::Redirect
                ),
                (vec!["execute", "run"], ClauseEnd::Run),
                (vec!["function", "name"], ClauseEnd::Line),
            ]
        );
        assert_eq!(p[0].clauses[2].arg("targetObjective"), Some("dw.x"));
        assert_eq!(p[0].functions_named().collect::<Vec<_>>(), vec!["g:f"]);
        // An alias redirects to the root it names.
        let tp = t.parse_line("tp @s 0 64 0").unwrap();
        assert!(tp.iter().all(|p| p.clauses[0].is(&["tp"])
            && p.clauses[0].end == ClauseEnd::Redirect
            && p.clauses[1].start == ["teleport"]));
        // A blank line and a comment have no parse, and are not refused.
        assert_eq!(t.parse_line("   ").unwrap(), Vec::<Parse>::new());
        assert_eq!(t.parse_line("# function g:f").unwrap(), Vec::<Parse>::new());
    }

    /// Where the tree parses a line two ways, the walk returns both. The walk
    /// reads structure, not values, so `test runfailed 1` is both
    /// `<numberOfTimes>` and `<onlyRequiredTests>`; `teleport @s 5 65 2` has one
    /// complete parse (`<targets> <location>`), since `<location>` over `@s 5 65`
    /// leaves `2` that nothing under it takes.
    #[test]
    fn an_ambiguous_line_yields_every_parse() {
        let t = tree();
        let p = t.parse_line("test runfailed 1").unwrap();
        let paths: Vec<Vec<&str>> = p.iter().map(|p| p.last().path()).collect();
        assert_eq!(
            paths,
            vec![
                vec!["test", "runfailed", "numberOfTimes"],
                vec!["test", "runfailed", "onlyRequiredTests"]
            ]
        );
        let p = t.parse_line("teleport @s 5 65 2").unwrap();
        let paths: Vec<Vec<&str>> = p.iter().map(|p| p.last().path()).collect();
        assert_eq!(paths, vec![vec!["teleport", "targets", "location"]]);
    }

    /// A node the tree asks `admins` or `owners` for is not one a function,
    /// at `gamemasters`, passes: the line does not parse, and the reason says
    /// so. Every requirement the pinned tree states is one the walk reads.
    #[test]
    fn a_line_above_a_functions_level_does_not_parse() {
        let t = tree();
        for line in [
            "stop",
            "op Steve",
            "save-all",
            "debug function g:f",
            "datapack create g \"pack\"",
            "tick freeze",
        ] {
            let err = t.parse_line(line).unwrap_err();
            assert!(
                err.reason.contains("above the level a function runs at"),
                "{line}: {}",
                err.reason
            );
        }
        for line in [
            "random reset * 1",
            "random value 1..6 g:dice",
            "datapack list",
            "say hi",
        ] {
            assert!(t.parse_line(line).is_ok(), "a function may run: {line}");
        }
        // Every requirement the tree holds names a level the walk ranks.
        fn walk(n: &Node, levels: &mut BTreeMap<String, usize>) {
            for child in n.children.values() {
                if let Some(p) = &child.permissions {
                    let level = p["permission"]["level"].as_str().unwrap_or("?").to_string();
                    assert!(COMMAND_LEVELS.contains(&level.as_str()), "{p}");
                    *levels.entry(level).or_default() += 1;
                }
                walk(child, levels);
            }
        }
        let mut levels = BTreeMap::new();
        walk(&t.root, &mut levels);
        println!("permission requirements in the pinned tree: {levels:?}");
        assert_eq!(
            levels.values().sum::<usize>(),
            85,
            "80 roots and 5 inner nodes"
        );
    }

    /// A word inside a quoted string or a chat payload is not a call.
    #[test]
    fn a_function_in_text_is_not_named() {
        let t = tree();
        for line in [
            "tellraw @a {\"text\":\"run function g:x\"}",
            "say function g:x",
        ] {
            let p = t.parse_line(line).unwrap();
            assert!(
                p.iter().all(|p| p.functions_named().next().is_none()),
                "{line}"
            );
        }
        let p = t
            .parse_line("execute if function g:a run schedule function g:b 1t")
            .unwrap();
        assert_eq!(
            p[0].functions_named().collect::<Vec<_>>(),
            vec!["g:a", "g:b"]
        );
    }

    /// A selector is read one way: its kind, its limit, its tags and its
    /// `scores={…}` blocks.
    #[test]
    fn a_selector_is_read_once() {
        let s =
            Selector::read("@e[type=player,tag=dw_a,tag=!dw_b,limit=3,scores={dw.x=1..,dw.y=0}]")
                .unwrap();
        assert_eq!(s.kind, "@e");
        assert_eq!(s.limit(), Some(3));
        assert!(s.is_player_type());
        assert_eq!(s.tags().collect::<Vec<_>>(), vec!["dw_a", "dw_b"]);
        assert_eq!(
            s.score_blocks(),
            vec![vec![
                ("dw.x".to_string(), "1..".to_string()),
                ("dw.y".to_string(), "0".to_string())
            ]]
        );
        assert!(Selector::read("Steve").is_none());
    }

    #[test]
    fn accepts_known_commands() {
        let t = tree();
        for line in [
            "scoreboard objectives add dw.sys dummy",
            "scoreboard objectives setdisplay sidebar dw.campaign",
            "scoreboard players enable @a dw.class",
            "scoreboard players set @s dw.o_talk 1",
            "scoreboard players reset @s dw.dlg_keeper",
            "function hello-world:setup",
            "place template hello-world:hello-room 0 64 0",
            "teleport @s 5 65 2",
            "dialog show @s hello-world:class_select",
            "advancement grant @s only hello-world:campaign_complete",
            "advancement revoke @s only hello-world:keeper_interact",
            "fill 4 65 6 5 67 6 minecraft:air replace minecraft:iron_bars",
            "tellraw @s [{\"text\":\"hi\"}]",
            "give @s minecraft:bread 3",
            "execute unless score #init dw.sys matches 1 run function hello-world:setup",
            "execute as @a[scores={dw.class=1}] run function hello-world:apply",
            "execute as @a if score @s dw.o_talk matches 1 unless score @s dw.o_exit matches 1 if entity @s[x=5,y=65,z=8,distance=..2] run function hello-world:done",
            "# a comment",
            "",
        ] {
            assert!(t.validate_line(line).is_ok(), "should accept: {line}");
        }
    }

    /// The separator between two nodes is exactly one space, and the walk reads
    /// it the way the server does. Every line here was loaded by the pinned
    /// 1.21.11 server from one probe datapack: the refused ones are its
    /// `Failed to load function` lines (`execute  if …` answered "Incorrect
    /// argument for command at position 8"), the accepted ones answered
    /// `Running function`. The first refused line is the one a gated press
    /// answer shipped.
    #[test]
    fn a_separator_is_exactly_one_space_outside_a_greedy_tail() {
        let t = tree();
        for line in [
            "execute  if score #party dw.f_x matches 1 run function g:trig_x",
            "execute if score #x dw.sys  matches 1 run say ok",
            "execute if score #x dw.sys matches 1 run  say ok",
            "execute\tif score #x dw.sys matches 1 run say ok",
            "tp @s 0  64 0",
            "execute if score #x dw.sys matches 1run say ok",
        ] {
            assert!(
                t.validate_line(line).is_err(),
                "the server refuses: {line:?}"
            );
        }
        let e = t
            .validate_line("execute  if score #party dw.f_x matches 1 run function g:trig_x")
            .unwrap_err();
        assert!(
            e.reason.contains("not exactly one space") && e.reason.contains("`if`"),
            "the refusal names the separator: {}",
            e.reason
        );
        for line in [
            "execute if score #x dw.sys matches 1 run say ok",
            "say  hello",
            "say hello  world",
            "tellraw @a {\"text\":\"a  b\"}",
            "execute as @a[tag=a,  tag=!b] run say ok",
        ] {
            assert!(t.validate_line(line).is_ok(), "the server loads: {line:?}");
        }
    }

    #[test]
    fn rejects_bad_commands() {
        let t = tree();
        for line in [
            "scoreboard objectives addd dw.sys dummy", // misspelled literal
            "notacommand foo bar",                     // unknown root
            "place template hello-world:hello-room 0 64", // block_pos short a token
        ] {
            assert!(t.validate_line(line).is_err(), "should reject: {line}");
        }
    }

    /// A `minecraft:entity` argument declared `amount: "single"` rejects a
    /// multi-entity selector (round-7, spec-0018 live-server finding).
    ///
    /// `/damage @a[…] 40 minecraft:generic` parses as a perfectly ordinary
    /// command shape, and the pre-check compiler emitted it happily — but
    /// 1.21.11 refuses to LOAD any function containing it ("Only one entity is
    /// allowed, but the provided selector allows more than one"), which silently
    /// kills every other beat in that function too. The vendored tree carries
    /// the arity, so the compiler enforces it instead of leaving it to folklore.
    #[test]
    fn rejects_a_multi_entity_selector_where_the_tree_demands_one() {
        let t = tree();
        for line in [
            "damage @a[tag=!dw_cutscene] 40 minecraft:generic",
            "damage @e[type=zombie] 4 minecraft:generic",
            "damage @a 6 minecraft:generic",
        ] {
            assert!(
                t.validate_line(line).is_err(),
                "`/damage` takes ONE entity; should reject: {line}"
            );
        }
        // The legal spellings: rebind to a single player, or pin the selector.
        for line in [
            "execute as @a[tag=!dw_cutscene] run damage @s 40 minecraft:generic",
            "damage @s[tag=!dw_cutscene] 40 minecraft:generic",
            "damage @a[tag=dw_t_dmg,limit=1] 6 minecraft:generic",
            "damage @p 6 minecraft:generic",
        ] {
            assert!(t.validate_line(line).is_ok(), "should accept: {line}");
        }
        // Multi-entity arguments elsewhere are untouched.
        for line in [
            "kill @e[tag=dw_actor_giant]",
            "effect give @a[tag=x] minecraft:night_vision 12 0 true",
            "tag @e[tag=dw_tmp] remove dw_tmp",
        ] {
            assert!(t.validate_line(line).is_ok(), "should accept: {line}");
        }
    }

    /// An SNBT byte/short literal that overflows its suffix.
    ///
    /// `delvec prefab`'s gallery summoned its labels with `text_opacity:255b`. The
    /// command is structurally flawless, so every structural check passed — and
    /// 1.21.11 dropped `admit:finish` in its entirety ("Failed to parse number:
    /// Value out of range. Value:\"255\""), taking the spawn platform, the
    /// worldspawn and every label with it. Nothing read the server's answer, so
    /// nothing failed until someone looked at an empty world.
    #[test]
    fn rejects_an_snbt_integer_its_suffix_cannot_hold() {
        let t = tree();
        for line in [
            "summon minecraft:text_display 0 64 0 {text:'{\"text\":\"x\"}',text_opacity:255b}",
            "summon minecraft:armor_stand 0 64 0 {Invisible:200b}",
            "summon minecraft:zombie 0 64 0 {Health:40000s}",
            "data modify entity @s Tags set value [{a:-129b}]",
        ] {
            assert!(t.validate_line(line).is_err(), "should reject: {line}");
        }
        // In range, and the shapes that merely LOOK like numbers: a suffixed
        // digit run inside an identifier, and one inside a quoted string.
        for line in [
            "summon minecraft:text_display 0 64 0 {text:'{\"text\":\"x\"}',text_opacity:-1b}",
            "summon minecraft:armor_stand 0 64 0 {Invisible:1b,NoGravity:1b}",
            "summon minecraft:zombie 0 64 0 {Health:20000s}",
            "give @s minecraft:music_disc_11 1",
            "scoreboard players set #t admit.sys 0",
            "say the wall is 255b thick",
            "tellraw @s [{\"text\":\"255b\"}]",
            "execute if entity @s[x=0,dx=255,y=64,dy=5,z=0,dz=255] run say in",
        ] {
            assert!(t.validate_line(line).is_ok(), "should accept: {line}");
        }
    }

    /// A chat message over the parser's bound is refused, naming its length; one
    /// at the bound, and a macro line whose placeholders would take it past the
    /// bound only once substituted, are accepted.
    #[test]
    fn a_chat_message_over_256_characters_is_refused() {
        let tree = CommandTree::v1_21_11();
        let at = format!("say {}", "x".repeat(MESSAGE_MAX_CHARS));
        assert!(tree.validate_line(&at).is_ok());
        let over = format!("say {}", "x".repeat(MESSAGE_MAX_CHARS + 1));
        let err = tree.validate_line(&over).unwrap_err();
        assert!(err.reason.contains("257 characters"), "{err:?}");
        let nested = format!("execute as @a run say {}", "y ".repeat(200));
        assert!(tree.validate_line(&nested).is_err());
        let wide = format!("say {}", "é".repeat(MESSAGE_MAX_CHARS));
        assert!(
            tree.validate_line(&wide).is_ok(),
            "counted in characters, not bytes"
        );
        let mac = format!("$say [Stamp] {}", "v=$(value) ".repeat(40));
        assert!(
            tree.validate_line(&mac).is_ok(),
            "{}",
            message_chars(std::slice::from_ref(&mac))
        );
        let mac_over = format!("$say {} $(tail)", "z".repeat(MESSAGE_MAX_CHARS + 1));
        assert!(tree.validate_line(&mac_over).is_err());
    }

    #[test]
    fn token_spans_are_the_tokens_in_the_line_as_written() {
        for line in [
            "setblock 1 2 3 minecraft:stone",
            "  $fill 1 2 3 $(x) 5 6 minecraft:chest{Items:[{id:\"a b\"}]}",
            "/give @s minecraft:stick[custom_name='A B'] 1",
        ] {
            let spans = token_spans(line).unwrap();
            let body = line.trim().trim_start_matches('$').trim_start_matches('/');
            let (tokens, _) = tokenize(body).unwrap();
            let got: Vec<&str> = spans.iter().map(|r| &line[r.clone()]).collect();
            assert_eq!(got, tokens, "{line}");
        }
        assert!(token_spans("say \"unclosed").is_none());
    }

    #[test]
    fn tokenize_keeps_braces_and_quotes() {
        let toks = tokenize("give @s minecraft:iron_sword[custom_name={\"text\":\"A B\"}] 1")
            .unwrap()
            .0;
        assert_eq!(toks.len(), 4);
        assert_eq!(toks[3], "1");
    }

    /// Chunks a `forceload` rectangle covers, the way the server counts them.
    fn chunk_count(x1: i32, z1: i32, x2: i32, z2: i32) -> i64 {
        let (cx0, cx1) = chunk_bounds(x1, x2);
        let (cz0, cz1) = chunk_bounds(z1, z2);
        (i64::from(cx1 - cx0) + 1) * (i64::from(cz1 - cz0) + 1)
    }

    /// Read the four coordinates back out of an emitted line.
    fn coords_of(line: &str) -> (i32, i32, i32, i32) {
        let t: Vec<i32> = line
            .split_whitespace()
            .skip(2)
            .map(|s| s.parse().expect("emitted coordinate is an integer"))
            .collect();
        assert_eq!(t.len(), 4, "emitted a rectangle: {line}");
        (t[0], t[1], t[2], t[3])
    }

    /// The bound the pinned server keeps, read off the server itself: `forceload
    /// add 992 992 1247 1247` is answered `Marked 256 chunks …` and `forceload
    /// add 4000 4000 4015 8111` — a 1 × 257 strip — is answered `Too many chunks
    /// in the specified area (maximum 256, but specified 257)`. So the ceiling is
    /// on the area, both verbs are judged by it, and 256 itself is legal.
    #[test]
    fn refuses_a_forceload_naming_more_chunks_than_one_command_may() {
        let t = tree();
        // 16 x 16, chunk-aligned: exactly the ceiling, and the server marks it.
        assert_eq!(chunk_count(992, 992, 1247, 1247), FORCELOAD_MAX_CHUNKS);
        assert!(t.validate_line("forceload add 992 992 1247 1247").is_ok());
        for line in [
            // The castle's own span, under a `valley` horizon: 17 x 17 = 289.
            "forceload add -76 -76 176 176",
            // 1 x 257 — the ceiling is on the AREA, so a strip reaches it too.
            "forceload add 4000 4000 4015 8111",
            // `remove` over a rectangle goes to the same handler.
            "forceload remove -76 -76 176 176",
            // …and reached through an `execute … run` tail, which the validator
            // re-enters from the tree root.
            "execute if score #init dw.sys matches 1 run forceload add -76 -76 176 176",
        ] {
            let err = t
                .validate_line(line)
                .expect_err("the server refuses this and marks nothing: {line}");
            assert!(
                err.reason.contains("Too many chunks in the specified area"),
                "the refusal quotes what the server says: {}",
                err.reason
            );
        }
        // One chunk named by `<from>` alone, and a relative coordinate this
        // compiler cannot resolve: neither is judged.
        for line in ["forceload remove 58 58", "forceload add ~ ~ ~100 ~100"] {
            assert!(t.validate_line(line).is_ok(), "should accept: {line}");
        }
    }

    /// A span inside the ceiling emits the one line it always did, coordinates
    /// untouched — so nothing that never reached the ceiling moves a byte.
    #[test]
    fn a_span_inside_the_ceiling_is_emitted_whole() {
        assert_eq!(
            forceload_add_lines(0, 0, 100, 100),
            vec!["forceload add 0 0 100 100".to_string()]
        );
        assert_eq!(
            forceload_add_lines(-2, -2, 2, 2),
            vec!["forceload add -2 -2 2 2".to_string()]
        );
    }

    /// The castle's span, split. Every tile is inside the ceiling, and together
    /// they mark exactly the chunks the one refused command asked for.
    #[test]
    fn a_span_over_the_ceiling_is_split_into_lines_the_server_accepts() {
        let t = tree();
        let lines = forceload_add_lines(-76, -76, 176, 176);
        assert_eq!(
            lines,
            vec![
                "forceload add -80 -80 63 63".to_string(),
                "forceload add -80 64 63 191".to_string(),
                "forceload add 64 -80 191 63".to_string(),
                "forceload add 64 64 191 191".to_string(),
            ],
            "17 x 17 chunks cut into 9|8 by 9|8 — no sliver beside a full tile"
        );
        let mut marked: std::collections::BTreeSet<(i32, i32)> = Default::default();
        for line in &lines {
            assert!(
                t.validate_line(line).is_ok(),
                "each tile is emittable: {line}"
            );
            let (x1, z1, x2, z2) = coords_of(line);
            assert!(
                chunk_count(x1, z1, x2, z2) <= FORCELOAD_MAX_CHUNKS,
                "each tile is inside the ceiling: {line}"
            );
            let (cx0, cx1) = chunk_bounds(x1, x2);
            let (cz0, cz1) = chunk_bounds(z1, z2);
            for cx in cx0..=cx1 {
                for cz in cz0..=cz1 {
                    assert!(marked.insert((cx, cz)), "tiles do not overlap: {line}");
                }
            }
        }
        // The chunk set is the one the single command named: [-5,-5]..[11,11].
        let want: std::collections::BTreeSet<(i32, i32)> = (-5..=11)
            .flat_map(|cx| (-5..=11).map(move |cz| (cx, cz)))
            .collect();
        assert_eq!(marked, want, "289 chunks, exactly the span asked for");
    }

    /// Whatever the shape of the rectangle, the split covers it exactly and no
    /// tile can be refused. Swept over sides that straddle every interesting
    /// boundary — under the ceiling, on it, a strip, and far past it.
    #[test]
    fn every_split_covers_its_span_and_stays_inside_the_ceiling() {
        let t = tree();
        let sides = [1i32, 15, 16, 17, 255, 256, 257, 1000, 4095, 4096, 9999];
        let mut swept = 0usize;
        let mut split = 0usize;
        for w in sides {
            for h in sides {
                // Anchored off a chunk boundary on purpose: a span that starts
                // mid-chunk covers one more chunk than its width suggests, which
                // is exactly how `1000 1000 1255 1255` reaches 289.
                let (x1, z1) = (-7, 3);
                let (x2, z2) = (x1 + w - 1, z1 + h - 1);
                let lines = forceload_add_lines(x1, z1, x2, z2);
                swept += 1;
                if lines.len() > 1 {
                    split += 1;
                }
                let mut marked: std::collections::BTreeSet<(i32, i32)> = Default::default();
                for line in &lines {
                    assert!(t.validate_line(line).is_ok(), "emittable: {line}");
                    let (a, b, c, d) = coords_of(line);
                    assert!(
                        chunk_count(a, b, c, d) <= FORCELOAD_MAX_CHUNKS,
                        "inside the ceiling: {line}"
                    );
                    let (cx0, cx1) = chunk_bounds(a, c);
                    let (cz0, cz1) = chunk_bounds(b, d);
                    for cx in cx0..=cx1 {
                        for cz in cz0..=cz1 {
                            marked.insert((cx, cz));
                        }
                    }
                }
                let (cx0, cx1) = chunk_bounds(x1, x2);
                let (cz0, cz1) = chunk_bounds(z1, z2);
                let want: std::collections::BTreeSet<(i32, i32)> = (cx0..=cx1)
                    .flat_map(|cx| (cz0..=cz1).map(move |cz| (cx, cz)))
                    .collect();
                assert_eq!(
                    marked, want,
                    "{w} x {h} blocks: the span is covered exactly"
                );
            }
        }
        assert_eq!(swept, 121, "every pair of sides was swept");
        assert!(
            split > 0 && split < swept,
            "the sweep reaches both sides of the ceiling ({split} split of {swept})"
        );
    }
}
