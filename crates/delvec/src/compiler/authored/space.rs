//! **Space written by authored content** (spec-0148 §4): the judgement of a
//! write clause whose class is `space`, given its reading
//! ([`super::reading::WriteReading`]), and the account of every block the
//! campaign's functions lay ([`Account`]).
//!
//! A clause is read in the form its row names (`set`, `set-kept`, `fill`,
//! `fill-shell`, `fill-filtered`, `clone`) when its target is named or offset,
//! its block is a literal block state with no data, and it holds no `$(`. A
//! target written as numbers is `DW1171`; every other clause of the fact that
//! is not read — a computed target, a block with data or a macro, `destroy`, a
//! clone across dimensions, `place`, `fillbiome` — is `DW1149`.
//!
//! At the build the account resolves each read clause to the boxes it writes
//! and the block it lays there ([`Account::read`]), by the one function the
//! engine's own writes use ([`RegionWrite::of_block`]), with the certainty of
//! its line ([`super::certainty`]): the region model dates each one through the
//! `run` that reaches it (`plan::authored_events`), and what a cell may hold
//! (`compiler::mayhold`) holds every block it may lay. A `fill` or a `clone`
//! whose box holds more cells than one command may write is `DW1176`; a write
//! over a cell the engine placed and keeps is `DW1150`; a clone whose source
//! may hold a block entity is `DW1149`.

use std::collections::{BTreeMap, BTreeSet};

use delvewright_dsl::{DwCode, ExitTier};

use super::certainty::{Certainty, Way, When};
use super::forms::{Form, FormTable};
use super::function::{Cx, Finding, Said, location, reaches_proofs};
use super::reading::{Line, TargetKind, WriteReading, read_parse};
use super::{DW_AUTHORED_ENGINE_STATE, DW_AUTHORED_WRITE_REACHES_PROOFS, WriteClass};
use crate::compiler::blockstate::BlockMap;
use crate::compiler::commands::CommandTree;
use crate::compiler::emit::BuildFailure;
use crate::compiler::plan::{Plan, RegionWrite, ResolvedAnchor, ResolvedWrite};

delvewright_dsl::dw_code! {
    /// `DW1171` (spec-0148 §2.1, §12): a write clause of the four facts whose
    /// target is a coordinate written as numbers. A coordinate is the
    /// compiler's: the built world places every piece, so the repair is a
    /// name (`{{pos:…}}`, `{{box:…}}`) from `delvec names`.
    pub const DW_WRITE_AT_A_NUMBER: DwCode = DwCode::new("DW1171", ExitTier::Build, Kind::Validity);
}

delvewright_dsl::dw_code! {
    /// `DW1176` (spec-0148 §4.1, §12): a read `fill` or `clone` whose box
    /// holds more cells than one command may write
    /// ([`MAX_BLOCK_MODIFICATIONS`]).
    pub const DW_WRITE_TOO_LARGE: DwCode = DwCode::new("DW1176", ExitTier::Build, Kind::Claim(Claim::Declared));
}

/// What a clause of this fact writes, in words.
pub const WRITES: &str = "writes the world's blocks (Space)";

/// The cells one `fill` or `clone` may write: the `max_block_modifications`
/// gamerule, which a delve leaves at its default (the value
/// [`crate::compiler::atmosphere::FILLBIOME_CAP`] holds for the same rule).
pub const MAX_BLOCK_MODIFICATIONS: i64 = crate::compiler::atmosphere::FILLBIOME_CAP;

/// The forms of Space a row may name.
const FORMS: [Form; 6] = [
    Form::Set,
    Form::SetKept,
    Form::Fill,
    Form::FillShell,
    Form::FillFiltered,
    Form::Clone,
];

/// The forms that are read, in words, for a message.
const READ_FORMS: &str = "`setblock` (bare, `replace`, `strict` or `keep`), `fill` (bare, \
                          `replace`, `strict`, `hollow`, `outline`, `keep` or `replace <filter>`) \
                          and `clone` in one dimension";

/// **Judge one write clause of the fact**: the refusal it meets, or `None`
/// where it is read.
pub(super) fn judge(reading: &WriteReading<'_>, said: &Said<'_>, cx: &Cx<'_>) -> Option<Finding> {
    let Said { line, path, row } = said;
    // spec-0148 §5.2: a clause a declared frame covers is bounded by it.
    let framed = if super::frames::covers(reading) {
        cx.scope.frame_of(cx.at).map(|f| !f.lays.is_empty())
    } else {
        None
    };
    let Some(form_row) = reading.row else {
        return Some(Finding {
            code: DW_AUTHORED_WRITE_REACHES_PROOFS,
            message: format!(
                "`{line}`: the clause `{path}` ({row}) writes the world's blocks in a form the \
                 engine does not read. The forms read are {READ_FORMS}; `destroy` drops what it \
                 breaks as items a member can pick up, a `clone` across dimensions and `place` \
                 draw on what a delve does not hold, and a biome is the engine's \
                 (`set-atmosphere`). Write the line in a form that is read, or let the story's \
                 own surface do it: a piece stamped at run time is a `by-effect` batch \
                 (`apply-edits`)"
            ),
        });
    };
    if !form_row.forms.iter().any(|f| FORMS.contains(f)) {
        return Some(reaches_proofs(WriteClass::Space, WRITES, said));
    }
    match reading.target_kind() {
        Some(TargetKind::Literal) => {
            return Some(Finding {
                code: DW_WRITE_AT_A_NUMBER,
                message: format!(
                    "`{line}`: the clause `{path}` writes at a coordinate written as numbers. \
                     Where a piece stands is decided by the build, so a number names a cell the \
                     world may not hold there. Name the target: `{{{{pos:<anchor>}}}}` for a \
                     point, `{{{{box:<place>}}}}` for a box, or `~x ~y ~z` under `execute \
                     positioned {{{{pos:<anchor>}}}} run`; `delvec names` lists every name the \
                     campaign offers"
                ),
            });
        }
        Some(TargetKind::Computed | TargetKind::Selected)
            if framed.is_some() && reading.row.is_some_and(|r| r.forms.contains(&Form::Clone)) =>
        {
            return Some(Finding {
                code: DW_AUTHORED_WRITE_REACHES_PROOFS,
                message: format!(
                    "`{line}`: the clause `{path}` clones from a place computed when it runs, so \
                     what it copies is whatever stands there — a block carrying a block \
                     entity's data among it — and a frame bounds where blocks land, never what \
                     a copy carries. Name the source box (`{{{{box:<place>}}}}`), or lay the \
                     blocks with `fill` and `setblock`"
                ),
            });
        }
        Some(TargetKind::Computed | TargetKind::Selected) if framed.is_some() => {}
        Some(TargetKind::Computed | TargetKind::Selected) => {
            return Some(Finding {
                code: DW_AUTHORED_WRITE_REACHES_PROOFS,
                message: format!(
                    "`{line}`: the clause `{path}` writes the world's blocks at a place computed \
                     when it runs (`~` or `^` with no named point before it, or a macro \
                     argument), so no proof can say which cells it writes. Name the target — \
                     `{{{{pos:<anchor>}}}}`, `{{{{box:<place>}}}}`, or `~x ~y ~z` with whole \
                     numbers under `execute positioned {{{{pos:<anchor>}}}} run` — from \
                     `delvec names`; or declare the places its writes reach as a frame of the \
                     function (`frames[]`), inside which every proof assumes the worst"
                ),
            });
        }
        _ => {}
    }
    if !reading.value_literal() {
        match framed {
            Some(true) => return None,
            Some(false) => {
                return Some(Finding {
                    code: DW_AUTHORED_WRITE_REACHES_PROOFS,
                    message: format!(
                        "`{line}`: the clause `{path}` writes a block a macro argument decides, \
                         and the frame of its function states no blocks it may lay. Name them \
                         in the frame's `lays`, or write the block as a literal block \
                         state"
                    ),
                });
            }
            None => {
                return Some(Finding {
                    code: DW_AUTHORED_WRITE_REACHES_PROOFS,
                    message: format!(
                        "`{line}`: the clause `{path}` writes a block a macro argument decides, \
                         so no proof can say what it lays. Write the block as a literal block \
                         state, or declare a frame of the function (`frames[]`) whose \
                         `lays` names every block it may lay"
                    ),
                });
            }
        }
    }
    if let Some(block) = block_of(reading) {
        if block.contains('{') {
            return Some(Finding {
                code: DW_AUTHORED_WRITE_REACHES_PROOFS,
                message: format!(
                    "`{line}`: the clause `{path}` lays `{block}`, a block carrying data. A \
                     block entity's data is whatever the block holds — stacks, a sign's text, a \
                     spawner's bodies, a command — and the engine does not read it. Lay the \
                     block bare (`{}`): a container's contents are a `loot[]` fill, a sign's \
                     text a `signs[]` entry",
                    block.split('{').next().unwrap_or(&block)
                ),
            });
        }
        if crate::admit::audit::hard_forbidden_block(&block) {
            // spec-0148 §4.3: the admission audit's refusal, in an authored
            // write as in a piece (`DW0731`, its one declaration).
            return Some(Finding {
                code: super::bodies::DW_AUTHORED_FORBIDDEN,
                message: format!(
                    "`{line}`: the clause `{path}` lays `{block}`, a block that runs commands \
                     or stamps structures of its own, which no piece and no line of a delve may \
                     carry. Remove the line"
                ),
            });
        }
    }
    None
}

/// The block a reading's clause lays, namespaced: its `block` argument.
fn block_of(reading: &WriteReading<'_>) -> Option<String> {
    reading
        .values
        .iter()
        .find(|v| v.arg == "block")
        .map(|v| location(&v.tokens.concat()))
}

// ---------------------------------------------------------------------------
// The account, at the build
// ---------------------------------------------------------------------------

/// **One read write of Space**: a clause of an authored function in a form
/// of §4.1, resolved to the boxes it writes in the built world.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SpaceWrite {
    /// The campaign-relative file (`content/function/open.mcfunction`).
    pub file: String,
    /// The function's path under `content/function/`, with no extension.
    pub function: String,
    /// The 1-based line.
    pub line: usize,
    /// The line as written.
    pub text: String,
    /// The form.
    pub form: Form,
    /// The target's kind: named or offset.
    pub target: TargetKind,
    /// The boxes it writes, each with what it leaves and the block it lays.
    pub writes: Vec<ResolvedWrite>,
    /// Whether what it leaves is exact once it runs: `false` for a form that
    /// may keep what a cell held (`set-kept`, `fill-filtered`, a masked or
    /// filtered `clone`, a `clone` from cells some runtime write reaches).
    pub sure: bool,
    /// Whether it writes with no neighbour update (`strict`): water beside its
    /// cells neither flows in nor drains until something else updates it.
    pub quiet: bool,
}

impl SpaceWrite {
    /// The write as a message names it.
    pub fn words(&self) -> String {
        format!(
            "`{}` line {} (`{}`)",
            self.file,
            self.line,
            self.text.trim()
        )
    }

    /// Every cell it writes, laid or cleared.
    pub fn cells(&self) -> BTreeSet<[i32; 3]> {
        let mut out = BTreeSet::new();
        for ((a, b), _, _) in &self.writes {
            let lo = [0, 1, 2].map(|i| a[i].min(b[i]));
            let hi = [0, 1, 2].map(|i| a[i].max(b[i]));
            out.extend(crate::compiler::assembled::region_cells(lo, hi));
        }
        out
    }
}

/// **When a read write happens, under one `run`** (spec-0148 §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dated {
    /// Read and dated at the root's step: a certain line, reached certainly
    /// from this `run`, in a form whose outcome is exact.
    Certain,
    /// The same line where the outcome or the `run` is not exact: bounded by
    /// what it writes, at the root's step.
    AtRoot,
    /// An uncertain line: taken to fire or not, at any time from world load
    /// on.
    Uncertain,
}

/// **Every read write of Space the campaign's functions hold** (spec-0148
/// §4.2), with the certainty of each line and the call graph that carries a
/// `run` to it.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Account {
    /// Every read write, in file and line order.
    pub writes: Vec<SpaceWrite>,
    /// The certainty of every function.
    pub certainty: Certainty,
    /// Every function, by path, to every function a call of any kind leads
    /// to from it (itself included).
    reach: BTreeMap<String, BTreeSet<String>>,
    /// The functions some `run` reaches.
    from_runs: BTreeSet<String>,
    /// Functions read.
    pub functions: usize,
    /// Every frame the campaign declares that covers a clause, resolved
    /// (spec-0148 §5.2), in declaration order.
    pub declared: Vec<DeclaredFrame>,
}

/// **A frame the campaign declares, resolved at the build** (spec-0148 §5.2):
/// the boxes its places resolve to, every block it may lay, and the lines it
/// covers.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct DeclaredFrame {
    /// Its index in `frames[]`.
    pub index: usize,
    /// The function it bounds, under `content/function/`.
    pub function: String,
    /// The campaign-relative file.
    pub file: String,
    /// Each place, resolved to its inclusive box.
    pub boxes: Vec<([i32; 3], [i32; 3])>,
    /// Every block its covered lines and its `lays` may lay, namespaced,
    /// sorted, air excluded.
    pub blocks: Vec<String>,
    /// The clauses it covers: each line, 1-based, as written, with the
    /// clause's form and its target's kind.
    pub lines: Vec<(usize, String, Form, TargetKind)>,
}

impl DeclaredFrame {
    /// The frame in words, for a message: its function, its entry and the
    /// lines it covers.
    pub fn words(&self) -> String {
        let mut lines: Vec<String> = self.lines.iter().map(|(n, ..)| n.to_string()).collect();
        lines.dedup();
        format!(
            "the frame declared for `{}` (`frames[{}]`), whose computed writes on line(s) {} \
             may wall or clear any of its cells at any time",
            self.file,
            self.index,
            lines.join(", ")
        )
    }
}

impl Account {
    /// Whether the campaign's functions write no block the engine reads and
    /// declare no frame.
    pub fn is_empty(&self) -> bool {
        self.writes.is_empty() && self.declared.is_empty()
    }

    /// **The region model's frames** (spec-0148 §5): one per box of every
    /// declared frame, laying every block the frame may lay.
    pub fn frames(&self) -> Vec<crate::compiler::plan::Frame> {
        let mut out = Vec::new();
        for f in &self.declared {
            for b in &f.boxes {
                out.push(crate::compiler::plan::Frame {
                    region: *b,
                    blocks: f.blocks.clone(),
                    label: f.words(),
                    origin: crate::compiler::plan::FrameOrigin::Declared,
                    causes: None,
                });
            }
        }
        out
    }

    /// Every read write a `run` of `function` reaches, by any call, with when
    /// it happens under the `run` at pointer `at` whose effect is `certain`
    /// (addressed so that it runs exactly once).
    pub fn under_run<'s>(
        &'s self,
        function: &str,
        at: &str,
        certain: bool,
    ) -> Vec<(&'s SpaceWrite, Dated)> {
        let Some(reached) = self.reach.get(function) else {
            return Vec::new();
        };
        self.writes
            .iter()
            .filter(|w| reached.contains(&w.function))
            .map(|w| {
                // The one answer to whether the line is dated under this
                // `run` ([`Certainty::dated_under`]); whether the `run` and
                // the form are exact is this fact's own.
                let dated = if !self.certainty.dated_under(&w.function, w.line, at) {
                    Dated::Uncertain
                } else if certain && w.sure {
                    Dated::Certain
                } else {
                    Dated::AtRoot
                };
                (w, dated)
            })
            .collect()
    }

    /// **Every box a `run` of `function` can lay a block in**, whatever its
    /// date: the boxes of every read write it reaches by any call, and of
    /// every frame declared for a function it reaches. The `run` is a
    /// write's sixth spelling (spec-0148 §4.2), so a reader that asks what a
    /// bundle can lay asks this beside [`crate::compiler::plan::effect_writes`].
    pub fn boxes_under_run(&self, function: &str) -> Vec<([i32; 3], [i32; 3])> {
        let Some(reached) = self.reach.get(function) else {
            return Vec::new();
        };
        let mut out: Vec<([i32; 3], [i32; 3])> = self
            .writes
            .iter()
            .filter(|w| reached.contains(&w.function))
            .flat_map(|w| w.writes.iter().map(|(r, _, _)| *r))
            .collect();
        out.extend(
            self.declared
                .iter()
                .filter(|f| reached.contains(&f.function))
                .flat_map(|f| f.boxes.iter().copied()),
        );
        out
    }

    /// Every read write no `run` reaches, in a function something else
    /// enters (an advancement's reward, an enchantment's `run_function`):
    /// taken to fire or not from world load on.
    pub fn loose(&self) -> impl Iterator<Item = &SpaceWrite> {
        self.writes.iter().filter(|w| {
            !self.from_runs.contains(&w.function)
                && !matches!(self.certainty.when(&w.function, w.line), When::Unreached)
        })
    }

    /// Whether a write's function is reached by nothing.
    pub fn unreached(&self, w: &SpaceWrite) -> bool {
        matches!(self.certainty.when(&w.function, w.line), When::Unreached)
    }

    /// The inclusive world box of every read write, for the span the session
    /// holds loaded.
    pub fn bounds(&self) -> Vec<([i32; 3], [i32; 3])> {
        let mut out: BTreeSet<([i32; 3], [i32; 3])> = BTreeSet::new();
        let boxes = self
            .writes
            .iter()
            .flat_map(|w| w.writes.iter().map(|(r, _, _)| *r))
            .chain(self.declared.iter().flat_map(|f| f.boxes.iter().copied()));
        for (a, b) in boxes {
            out.insert((
                [0, 1, 2].map(|i| a[i].min(b[i])),
                [0, 1, 2].map(|i| a[i].max(b[i])),
            ));
        }
        out.into_iter().collect()
    }

    /// **Read the account of a campaign's `content/`** at the build: every
    /// clause of Space in a read form, resolved over `plan`'s anchors, with
    /// `blocks` (the world as placed, before the edit replay) as what a
    /// `clone` copies.
    ///
    /// # Errors
    ///
    /// `DW1176` for a box past one command's reach, `DW1150` for a write over
    /// a cell the engine placed and keeps, `DW1149` for a clone whose source
    /// may hold a block entity.
    pub fn read(
        plan: &Plan,
        content: &super::content::Content,
        blocks: &BlockMap,
    ) -> Result<Account, BuildFailure> {
        let files = super::content::expanded_functions(plan, content);
        let tree = CommandTree::pinned();
        let forms = FormTable::pinned();
        let mut acc = Account {
            functions: files.functions.len(),
            ..Account::default()
        };
        let program = files.program(plan.campaign, &plan.namespace);
        acc.certainty = super::certainty::certainty(&program, tree);
        // The call graph, read off the ways each function is entered by.
        let mut succ: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (to, st) in &acc.certainty.functions {
            for e in &st.entries {
                if let Way::Call { from, .. } | Way::Tag { from, .. } | Way::Schedule { from, .. } =
                    &e.way
                {
                    succ.entry(from.clone()).or_default().insert(to.clone());
                }
            }
        }
        for f in acc.certainty.functions.keys() {
            let mut seen = BTreeSet::from([f.clone()]);
            let mut stack = vec![f.clone()];
            while let Some(g) = stack.pop() {
                for n in succ.get(&g).into_iter().flatten() {
                    if seen.insert(n.clone()) {
                        stack.push(n.clone());
                    }
                }
            }
            acc.reach.insert(f.clone(), seen);
        }
        for r in &program.runs {
            if let Some(reached) = acc.reach.get(&r.function) {
                acc.from_runs.extend(reached.iter().cloned());
            }
        }
        // What the engine's own runtime writes may lay, for a clone's source.
        let engine_writes = crate::compiler::mayhold::runtime_writes(plan);
        let kept = crate::compiler::edit::engine_kept(plan);
        // spec-0148 §5.2: the frames the campaign declares, and what each
        // covers, gathered over the same readings.
        let declared = super::frames::declared(plan.campaign);
        type Covered = (Vec<(usize, String, Form, TargetKind)>, BTreeSet<String>);
        let mut covered: BTreeMap<&str, Covered> = BTreeMap::new();
        for f in &files.functions {
            for (n, text, names) in &f.lines {
                let line = Line { text, names };
                let Ok(parses) = tree.parse_line(text) else {
                    continue;
                };
                let Some(parse) = parses.first() else {
                    continue;
                };
                for r in read_parse(parse, &line, forms) {
                    if r.class != WriteClass::Space {
                        continue;
                    }
                    let raw = f.raw_lines.get(n - 1).cloned().unwrap_or_default();
                    if super::frames::covers(&r) && declared.contains_key(f.path.as_str()) {
                        // spec-0148 §4.1: a computed box written as offsets
                        // from where the line runs has a size the build
                        // knows, wherever it lands.
                        relative_too_large(&r, &raw)?;
                        let (lines, blocks) = covered.entry(f.path.as_str()).or_default();
                        let form = r
                            .row
                            .and_then(|row| row.forms.iter().copied().find(|f| FORMS.contains(f)))
                            .unwrap_or(Form::Set);
                        let kind = r.target_kind().unwrap_or(TargetKind::Computed);
                        lines.push((*n, raw.clone(), form, kind));
                        if r.value_literal()
                            && let Some(b) = block_of(&r)
                        {
                            blocks.insert(b);
                        }
                        continue;
                    }
                    let Some((form, writes, sure)) =
                        resolve(plan, blocks, &engine_writes, &r, &raw)?
                    else {
                        continue;
                    };
                    let sw = SpaceWrite {
                        file: f.rel.clone(),
                        function: f.path.clone(),
                        line: *n,
                        text: raw,
                        form,
                        target: r.target_kind().unwrap_or(TargetKind::Named),
                        writes,
                        sure,
                        quiet: r
                            .row
                            .is_some_and(|row| row.path.iter().any(|n| n == "strict")),
                    };
                    if let Some(cell) = sw.cells().into_iter().find(|c| kept.contains_key(c)) {
                        return Err(BuildFailure::Diagnostic {
                            code: DW_AUTHORED_ENGINE_STATE,
                            message: format!(
                                "{} writes [{}, {}, {}], which holds {}: a block the engine \
                                 placed and keeps, and every proof of it reads the block as the \
                                 engine left it. Move the write off the cell",
                                sw.words(),
                                cell[0],
                                cell[1],
                                cell[2],
                                kept[&cell]
                            ),
                        });
                    }
                    acc.writes.push(sw);
                }
            }
        }
        for (path, (lines, mut blocks)) in covered {
            let Some((index, decl)) = declared.get(path) else {
                continue;
            };
            let Some(file) = files.functions.iter().find(|f| f.path == path) else {
                continue;
            };
            blocks.extend(decl.lays.iter().map(|b| location(b)));
            // Air lays nothing a cell may hold: a clear is the frame's open
            // side, read by every proof whatever the frame lays.
            blocks.retain(|b| RegionWrite::of_block(b) != RegionWrite::Clear);
            let boxes: Vec<([i32; 3], [i32; 3])> = decl
                .within
                .iter()
                .filter_map(|p| super::frames::place_ref_box(plan, p))
                .collect();
            // spec-0148 §5.3, the Performable arm: a block the story acts on
            // inside a frame may be gone, and every block the engine placed
            // and keeps is one the story's proofs read as it left it.
            for (a, b) in &boxes {
                let lo = [0, 1, 2].map(|i| a[i].min(b[i]));
                let hi = [0, 1, 2].map(|i| a[i].max(b[i]));
                if let Some(cell) = kept
                    .keys()
                    .find(|c| (0..3).all(|i| lo[i] <= c[i] && c[i] <= hi[i]))
                {
                    return Err(BuildFailure::Diagnostic {
                        code: DW_AUTHORED_ENGINE_STATE,
                        message: format!(
                            "the frame declared for `{}` (`frames[{index}]`) holds [{}, {}, {}], \
                             which holds {}: a block the engine placed and keeps, which the \
                             story acts on as the engine left it, and a computed write inside \
                             the frame may take it away. Move the frame's places off the cell",
                            file.rel, cell[0], cell[1], cell[2], kept[cell]
                        ),
                    });
                }
            }
            acc.declared.push(DeclaredFrame {
                index: *index,
                function: path.to_string(),
                file: file.rel.clone(),
                boxes,
                blocks: blocks.into_iter().collect(),
                lines,
            });
        }
        acc.declared.sort_by_key(|f| f.index);
        Ok(acc)
    }
}

pub use super::certainty::{run_audience, run_is_certain};

/// A position target's world point: the three integers its tokens hold once
/// its name expanded, or the named point moved by its offset.
fn point(plan: &Plan, r: &WriteReading<'_>, i: usize) -> Option<[i32; 3]> {
    let t = r.targets.get(i)?;
    match t.kind {
        TargetKind::Named => {
            let v: Vec<i32> = t.tokens.iter().filter_map(|s| s.parse().ok()).collect();
            <[i32; 3]>::try_from(v).ok()
        }
        TargetKind::Offset => {
            let anchor = r.positioned.as_deref()?;
            let base = plan.anchors.iter().find_map(|((_, n), a)| match a {
                ResolvedAnchor::Point { pos, .. } if n == anchor => Some(*pos),
                _ => None,
            })?;
            let o = t.offset?;
            Some([base[0] + o[0], base[1] + o[1], base[2] + o[2]])
        }
        _ => None,
    }
}

/// The cells of an inclusive box.
/// **`DW1176` for a computed box of known size** (spec-0148 §4.1): a `fill`
/// or `clone` whose two corners are each written `~x ~y ~z` of whole numbers
/// (offsets from wherever the line runs, `^` excluded, since a rotation turns
/// the box) writes a box of the size the offsets state; past one command's
/// reach it is refused as a named box is.
fn relative_too_large(r: &WriteReading<'_>, text: &str) -> Result<(), BuildFailure> {
    let Some(row) = r.row else { return Ok(()) };
    if !row.forms.iter().any(|f| {
        matches!(
            f,
            Form::Fill | Form::FillShell | Form::FillFiltered | Form::Clone
        )
    }) {
        return Ok(());
    }
    let rel = |tokens: &[String]| -> Option<[i32; 3]> {
        let [x, y, z] = tokens else { return None };
        let one = |t: &String| -> Option<i32> {
            let rest = t.strip_prefix('~')?;
            if rest.is_empty() {
                Some(0)
            } else {
                rest.parse().ok()
            }
        };
        Some([one(x)?, one(y)?, one(z)?])
    };
    let (Some(a), Some(b)) = (
        r.targets.first().and_then(|t| rel(&t.tokens)),
        r.targets.get(1).and_then(|t| rel(&t.tokens)),
    ) else {
        return Ok(());
    };
    let n = volume(a, b);
    if n > MAX_BLOCK_MODIFICATIONS {
        return Err(BuildFailure::Diagnostic {
            code: DW_WRITE_TOO_LARGE,
            message: format!(
                "the content line `{}` writes a box of {n} cell(s) wherever it runs — its \
                 corners are offsets from where the line runs — and one command may write at \
                 most {MAX_BLOCK_MODIFICATIONS} (`max_block_modifications`): the game refuses \
                 the whole command and the line writes nothing. Split the box into parts of at \
                 most {MAX_BLOCK_MODIFICATIONS} cells, one line each",
                text.trim()
            ),
        });
    }
    Ok(())
}

fn volume(a: [i32; 3], b: [i32; 3]) -> i64 {
    (0..3).map(|i| i64::from((a[i] - b[i]).abs()) + 1).product()
}

/// What a block leaves, and the block a write lays (`None` for air).
///
/// A door, trapdoor or fence gate a hand opens is a block a body passes
/// through in either state (spec-0148 §4.1, `blockshape::Collision::OpensByHand`):
/// a line of the content's own that lays one closed leaves a way, since no
/// machinery of the engine's bars it as it bars a prop the story releases.
fn laid(block: &str) -> (RegionWrite, Option<String>) {
    use delvewright_dsl::blockshape::{Collision, collision_class};
    let w = match RegionWrite::of_block(block) {
        RegionWrite::Fill if collision_class(block) == Collision::OpensByHand => RegionWrite::Pass,
        w => w,
    };
    (w, (w != RegionWrite::Clear).then(|| block.to_string()))
}

/// The faces of a box, each a box, with no cell twice: the bottom and the
/// top, then the walls between them.
pub(crate) fn faces(a: [i32; 3], b: [i32; 3]) -> Vec<([i32; 3], [i32; 3])> {
    let lo = [0, 1, 2].map(|i| a[i].min(b[i]));
    let hi = [0, 1, 2].map(|i| a[i].max(b[i]));
    let mut out = vec![(lo, [hi[0], lo[1], hi[2]])];
    if hi[1] > lo[1] {
        out.push(([lo[0], hi[1], lo[2]], hi));
    }
    let (y0, y1) = (lo[1] + 1, hi[1] - 1);
    if y0 <= y1 {
        out.push(([lo[0], y0, lo[2]], [hi[0], y1, lo[2]]));
        if hi[2] > lo[2] {
            out.push(([lo[0], y0, hi[2]], [hi[0], y1, hi[2]]));
        }
        let (z0, z1) = (lo[2] + 1, hi[2] - 1);
        if z0 <= z1 {
            out.push(([lo[0], y0, z0], [lo[0], y1, z1]));
            if hi[0] > lo[0] {
                out.push(([hi[0], y0, z0], [hi[0], y1, z1]));
            }
        }
    }
    out
}

/// The box inside a box's faces, where it has one.
fn inside(a: [i32; 3], b: [i32; 3]) -> Option<([i32; 3], [i32; 3])> {
    let lo = [0, 1, 2].map(|i| a[i].min(b[i]) + 1);
    let hi = [0, 1, 2].map(|i| a[i].max(b[i]) - 1);
    (0..3).all(|i| lo[i] <= hi[i]).then_some((lo, hi))
}

/// What one read clause resolves to: its form, the boxes it writes, and
/// whether its outcome is exact.
type Resolved = (Form, Vec<ResolvedWrite>, bool);

/// **Resolve one read clause of Space** to its form, the boxes it writes and
/// whether its outcome is exact; `None` for a clause that is not read (its
/// refusal is the judgement's, raised at validate and again when the content
/// ships).
fn resolve(
    plan: &Plan,
    blocks: &BlockMap,
    engine_writes: &[crate::compiler::mayhold::Write],
    r: &WriteReading<'_>,
    text: &str,
) -> Result<Option<Resolved>, BuildFailure> {
    let Some(row) = r.row else { return Ok(None) };
    let Some(form) = row.forms.iter().copied().find(|f| FORMS.contains(f)) else {
        return Ok(None);
    };
    if !matches!(
        r.target_kind(),
        Some(TargetKind::Named | TargetKind::Offset)
    ) || !r.value_literal()
    {
        return Ok(None);
    }
    let block = block_of(r);
    if block
        .as_deref()
        .is_some_and(|b| b.contains('{') || crate::admit::audit::hard_forbidden_block(b))
    {
        return Ok(None);
    }
    let text = text.trim();
    let too_large = |a: [i32; 3], b: [i32; 3]| -> Result<(), BuildFailure> {
        let n = volume(a, b);
        if n > MAX_BLOCK_MODIFICATIONS {
            return Err(BuildFailure::Diagnostic {
                code: DW_WRITE_TOO_LARGE,
                message: format!(
                    "the content line `{text}` writes a box of {n} cell(s), [{}, {}, {}]..[{}, \
                     {}, {}], and one command may write at most {MAX_BLOCK_MODIFICATIONS} \
                     (`max_block_modifications`): the game refuses the whole command and the \
                     line writes nothing. Split the box into parts of at most \
                     {MAX_BLOCK_MODIFICATIONS} cells, one line each",
                    a[0], a[1], a[2], b[0], b[1], b[2]
                ),
            });
        }
        Ok(())
    };
    let mode = |w: &str| r.path.iter().any(|p| p == w);
    Ok(Some(match form {
        Form::Set | Form::SetKept => {
            let (Some(p), Some(b)) = (point(plan, r, 0), block) else {
                return Ok(None);
            };
            let (w, l) = laid(&b);
            (form, vec![((p, p), w, l)], form == Form::Set)
        }
        Form::Fill | Form::FillShell | Form::FillFiltered => {
            let (Some(a), Some(z), Some(b)) = (point(plan, r, 0), point(plan, r, 1), block) else {
                return Ok(None);
            };
            too_large(a, z)?;
            let (w, l) = laid(&b);
            let writes = if form == Form::FillShell {
                let mut v: Vec<ResolvedWrite> =
                    faces(a, z).into_iter().map(|f| (f, w, l.clone())).collect();
                if mode("hollow")
                    && let Some(i) = inside(a, z)
                {
                    v.push((i, RegionWrite::Clear, None));
                }
                v
            } else {
                vec![((a, z), w, l)]
            };
            (form, writes, form != Form::FillFiltered)
        }
        Form::Clone => {
            let (Some(a), Some(z), Some(d)) =
                (point(plan, r, 0), point(plan, r, 1), point(plan, r, 2))
            else {
                return Ok(None);
            };
            too_large(a, z)?;
            let lo = [0, 1, 2].map(|i| a[i].min(z[i]));
            let hi = [0, 1, 2].map(|i| a[i].max(z[i]));
            let mut writes = Vec::new();
            // The world as placed is read before the edit replay: a batch
            // may change a source cell, so under an edit script the copy is
            // not exact.
            let mut sure = !(mode("masked")
                || mode("filtered")
                || crate::compiler::edit::has_edits(plan.campaign));
            for c in crate::compiler::assembled::region_cells(lo, hi) {
                let held = blocks.get(&c).map_or("minecraft:air", |s| s.as_str());
                let alternatives: Vec<&str> = engine_writes
                    .iter()
                    .filter(|w| w.contains(c))
                    .map(|w| w.block.as_str())
                    .collect();
                for b in std::iter::once(held).chain(alternatives.iter().copied()) {
                    let bid = b.split('[').next().unwrap_or(b);
                    if crate::compiler::registry::block_entity_type(bid).is_some() {
                        return Err(BuildFailure::Diagnostic {
                            code: DW_AUTHORED_WRITE_REACHES_PROOFS,
                            message: format!(
                                "the content line `{text}` clones [{}, {}, {}], which may hold \
                                 `{b}`, a block that carries a block entity: the copy carries \
                                 its data — stacks, a sign's text, a spawner's bodies — which \
                                 the engine does not read. Clone a box that holds no such \
                                 block, or lay the blocks with `fill` and `setblock`",
                                c[0], c[1], c[2]
                            ),
                        });
                    }
                }
                let to = [
                    d[0] + c[0] - lo[0],
                    d[1] + c[1] - lo[1],
                    d[2] + c[2] - lo[2],
                ];
                if !alternatives.is_empty() {
                    // The source cell may hold more than one block at the
                    // write's date: every one of them may be copied.
                    sure = false;
                    for b in &alternatives {
                        let (w, l) = laid(b);
                        writes.push(((to, to), w, l));
                    }
                }
                let (w, l) = laid(held);
                writes.push(((to, to), w, l));
                if mode("move") {
                    writes.push(((c, c), RegionWrite::Clear, None));
                }
            }
            (form, writes, sure)
        }
        _ => return Ok(None),
    }))
}

/// **The regions an authored write is decomposed onto** (spec-0148 §4.2):
/// every gate's region, every staged way's box and every shortcut's gate, so
/// that a write covering one meets the world-load seal and the engine's own
/// writes on the one key the region model's latest write wins by.
pub(crate) fn known_regions(plan: &Plan) -> Vec<([i32; 3], [i32; 3])> {
    let mut out: BTreeSet<([i32; 3], [i32; 3])> = BTreeSet::new();
    for a in plan.anchors.values() {
        if let ResolvedAnchor::Gate { from, to, .. } = a {
            out.insert((*from, *to));
        }
    }
    for w in &plan.ways.ways {
        out.extend(w.boxes.iter().copied());
    }
    for s in &plan.shortcuts {
        out.insert(s.gate_region);
    }
    out.into_iter().collect()
}

/// `writes` with, after each box, the same write over every known region it
/// covers whole and is not.
pub(crate) fn decompose(
    writes: &[ResolvedWrite],
    regions: &[([i32; 3], [i32; 3])],
) -> Vec<ResolvedWrite> {
    let mut out = Vec::new();
    for (b, w, l) in writes {
        out.push((*b, *w, l.clone()));
        let lo = [0, 1, 2].map(|i| b.0[i].min(b.1[i]));
        let hi = [0, 1, 2].map(|i| b.0[i].max(b.1[i]));
        for r in regions {
            if r == b {
                continue;
            }
            let covered =
                (0..3).all(|i| lo[i] <= r.0[i].min(r.1[i]) && r.0[i].max(r.1[i]) <= hi[i]);
            if covered {
                out.push((*r, *w, l.clone()));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {

    /// A door a hand opens, laid closed by a line, is a way; an iron door,
    /// which no hand opens, is a wall.
    #[test]
    fn a_door_a_hand_opens_laid_closed_is_a_way() {
        let oak = "minecraft:oak_door[facing=north,half=lower,hinge=left,open=false,powered=false]";
        assert_eq!(laid(oak).0, RegionWrite::Pass);
        let gate = "minecraft:oak_fence_gate[facing=south,in_wall=false,open=false,powered=false]";
        assert_eq!(laid(gate).0, RegionWrite::Pass);
        let iron =
            "minecraft:iron_door[facing=north,half=lower,hinge=left,open=false,powered=false]";
        assert_eq!(laid(iron).0, RegionWrite::Fill);
        assert_eq!(laid("minecraft:stone").0, RegionWrite::Fill);
    }
    use super::*;
    use crate::compiler::authored::reading::test_expand;

    fn judged(line: &str) -> Vec<&'static str> {
        judged_in(line, None)
    }

    /// `line` judged as line 1 of the function `f`, framed where `frame` says
    /// (`Some(lays)`: whether the frame states blocks).
    fn judged_in(line: &str, frame: Option<bool>) -> Vec<&'static str> {
        let mut scope = crate::compiler::authored::scope::Scope::default();
        if let Some(lays) = frame {
            scope.frames.insert(
                "f".to_string(),
                delvewright_dsl::frame::Frame {
                    function: "f".to_string(),
                    within: Vec::new(),
                    lays: if lays {
                        vec!["minecraft:glass".to_string()]
                    } else {
                        Vec::new()
                    },
                    note: None,
                },
            );
        }
        let (text, names) = test_expand(line);
        let l = Line {
            text: &text,
            names: &names,
        };
        let parse = &CommandTree::pinned()
            .parse_line(&text)
            .unwrap_or_else(|e| panic!("{line}: {}", e.reason))[0];
        let cx = Cx {
            scope: &scope,
            at: Some(("f", 1)),
            parse,
            line: &l,
        };
        read_parse(parse, &l, FormTable::pinned())
            .iter()
            .filter(|r| r.class == WriteClass::Space)
            .filter_map(|r| {
                judge(
                    r,
                    &Said {
                        line,
                        path: &r.path.join(" "),
                        row: "the row",
                    },
                    &cx,
                )
            })
            .map(|f| f.code.id())
            .collect()
    }

    /// **Each form of §4.1 is read**, named and offset; a literal target is
    /// `DW1171`; a computed one, a macro block, a block with data, a block that
    /// runs commands and every clause no row names are `DW1149`.
    #[test]
    fn the_forms_of_space_are_read_and_the_rest_refused() {
        let read = [
            "setblock {{pos:anchor/a}} minecraft:stone",
            "setblock {{pos:anchor/a}} stone replace",
            "setblock {{pos:anchor/a}} minecraft:stone strict",
            "setblock {{pos:anchor/a}} minecraft:stone keep",
            "fill {{box:anchor/door}} minecraft:air",
            "fill {{box:anchor/door}} minecraft:air replace",
            "fill {{box:anchor/door}} minecraft:air strict",
            "fill {{box:anchor/door}} minecraft:stone hollow",
            "fill {{box:anchor/door}} minecraft:stone outline",
            "fill {{box:anchor/door}} minecraft:stone keep",
            "fill {{box:anchor/door}} minecraft:stone replace minecraft:air",
            "fill {{pos:anchor/a}} {{pos:anchor/b}} minecraft:oak_planks",
            "clone {{box:anchor/src}} {{pos:anchor/dst}}",
            "clone {{box:anchor/src}} {{pos:anchor/dst}} masked move",
            "execute positioned {{pos:anchor/a}} run setblock ~ ~1 ~ minecraft:oak_door[open=true]",
            "execute positioned {{pos:anchor/a}} run fill ~ ~ ~ ~2 ~ ~2 minecraft:oak_planks",
        ];
        for l in read {
            assert!(judged(l).is_empty(), "{l}: {:?}", judged(l));
        }
        assert_eq!(judged("setblock 1 64 2 minecraft:stone"), ["DW1171"]);
        assert_eq!(
            judged("fill {{pos:anchor/a}} 4 70 -9 minecraft:stone"),
            ["DW1171"]
        );
        for refused in [
            "setblock ~ ~ ~ minecraft:stone",
            "$setblock {{pos:anchor/a}} $(block)",
            "setblock {{pos:anchor/a}} minecraft:chest{Items:[]}",
            "setblock {{pos:anchor/a}} minecraft:stone destroy",
            "fill {{box:anchor/door}} minecraft:air destroy",
            "fillbiome {{box:anchor/door}} minecraft:plains",
        ] {
            assert_eq!(judged(refused), ["DW1149"], "{refused}");
        }
        for forbidden in [
            "setblock {{pos:anchor/a}} minecraft:command_block",
            "fill {{box:anchor/door}} minecraft:structure_block",
        ] {
            assert_eq!(judged(forbidden), ["DW0731"], "{forbidden}");
        }
    }

    /// **A frame bounds what it covers** (spec-0148 §5.2): a computed target
    /// and a macro block are admitted in a framed function — the macro block
    /// only where the frame states `lays` — and refused (`DW1149`) outside
    /// one; a computed `clone` stays refused inside one; a target written as
    /// numbers is `DW1171` and a block with data or one that runs commands
    /// keeps its refusal, framed or not.
    #[test]
    fn a_frame_admits_what_it_covers_and_nothing_else() {
        let computed = [
            "setblock ~ ~ ~ minecraft:stone",
            "fill ~ ~ ~ ~2 ~1 ~2 minecraft:air",
            "execute as @a at @s run setblock ~ ~-1 ~ minecraft:oak_planks",
            "$setblock $(x) $(y) $(z) minecraft:glass",
        ];
        for l in computed {
            assert_eq!(judged_in(l, None), ["DW1149"], "{l} unframed");
            assert!(judged_in(l, Some(false)).is_empty(), "{l} framed");
        }
        let macro_block = "$setblock {{pos:anchor/a}} $(block)";
        assert_eq!(judged_in(macro_block, None), ["DW1149"]);
        assert_eq!(judged_in(macro_block, Some(false)), ["DW1149"], "no lays");
        assert!(judged_in(macro_block, Some(true)).is_empty(), "with lays");
        assert_eq!(
            judged_in("clone ~ ~ ~ ~1 ~1 ~1 {{pos:anchor/dst}}", Some(true)),
            ["DW1149"],
            "a computed clone"
        );
        assert_eq!(
            judged_in("setblock 1 64 2 minecraft:stone", Some(true)),
            ["DW1171"]
        );
        assert_eq!(
            judged_in("setblock ~ ~ ~ minecraft:chest{Items:[]}", Some(true)),
            ["DW1149"]
        );
        assert_eq!(
            judged_in("setblock ~ ~ ~ minecraft:command_block", Some(true)),
            ["DW0731"]
        );
        assert!(
            judged_in("setblock {{pos:anchor/a}} minecraft:stone", Some(true)).is_empty(),
            "a read line is read, framed or not"
        );
    }

    /// The faces of a box cover its shell once and its inside never.
    #[test]
    fn the_faces_of_a_box_are_its_shell() {
        for (a, b) in [
            ([0, 0, 0], [4, 3, 5]),
            ([0, 0, 0], [0, 0, 0]),
            ([0, 0, 0], [3, 0, 3]),
            ([2, 5, 1], [0, 0, 0]),
            ([0, 0, 0], [1, 1, 1]),
            ([0, 0, 0], [0, 4, 0]),
        ] {
            let mut seen: BTreeMap<[i32; 3], usize> = BTreeMap::new();
            for (x, y) in faces(a, b) {
                let lo = [0, 1, 2].map(|i| x[i].min(y[i]));
                let hi = [0, 1, 2].map(|i| x[i].max(y[i]));
                for c in crate::compiler::assembled::region_cells(lo, hi) {
                    *seen.entry(c).or_default() += 1;
                }
            }
            let lo = [0, 1, 2].map(|i| a[i].min(b[i]));
            let hi = [0, 1, 2].map(|i| a[i].max(b[i]));
            for c in crate::compiler::assembled::region_cells(lo, hi) {
                let shell = (0..3).any(|i| c[i] == lo[i] || c[i] == hi[i]);
                assert_eq!(
                    seen.get(&c).copied().unwrap_or(0),
                    usize::from(shell),
                    "{a:?}..{b:?} at {c:?}"
                );
            }
            assert_eq!(seen.values().filter(|n| **n != 1).count(), 0);
        }
    }

    /// A write that covers a region whole is written on the region's own key
    /// too; one that covers part of it is not.
    #[test]
    fn a_write_is_decomposed_onto_the_regions_it_covers() {
        let gate = ([5, 64, 6], [4, 66, 6]);
        let w = vec![(([3, 64, 6], [6, 66, 6]), RegionWrite::Clear, None)];
        let d = decompose(&w, &[gate]);
        assert_eq!(d.len(), 2);
        assert_eq!(d[1].0, gate);
        let part = vec![(([5, 64, 6], [6, 66, 6]), RegionWrite::Clear, None)];
        assert_eq!(decompose(&part, &[gate]).len(), 1);
    }
}
