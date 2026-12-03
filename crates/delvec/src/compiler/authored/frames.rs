//! **Declared frames** (spec-0148 §5.2, §5.3): a box of the world the author
//! declares for one function, inside which a write of blocks the engine
//! cannot read exactly is admitted, and every proof assumes the worst.
//!
//! A frame covers the function's own Space clauses that are not read for want
//! of an exact place or block — a target computed when the line runs, or a
//! block a macro argument decides ([`covers`], the one answer every reader
//! asks) — and no other: a clause that can be read is read, and a function
//! it calls has its own frame. The blocks the frame lays are every literal
//! block of the lines it covers and every block of its `lays`; a covered line
//! whose block is not literal needs `lays`.
//!
//! What the frame does to the proofs is the region model's
//! ([`crate::compiler::plan::Frame`]): to a proof that needs passage or
//! footing every cell of it is impassable and no floor; to one that needs
//! closure every cell of it may be open (the shut model) and may hold every
//! block it lays (`compiler::mayhold`, read by the signal rule).
//!
//! Judged here, at validate and again when the content ships: a frame whose
//! function the campaign does not ship (`DW1148`), a frame that covers no
//! clause (`DW1173`), a place that names neither or both of `region` and
//! `place` (`DW0929`). Its shape — one per function, a `within` that names a
//! place, a `lays` of pinned blocks — is `DW1172`, the DSL's.

use std::collections::BTreeMap;

use delvewright_dsl::frame::Frame;
use delvewright_dsl::{Campaign, Diagnostic, DwCode, ExitTier};

use super::WriteClass;
use super::content::Expanded;
use super::forms::{Form, FormTable};
use super::function::OwnResources;
use super::reading::{Line, TargetKind, WriteReading, read_parse};
use crate::compiler::commands::CommandTree;

delvewright_dsl::dw_code! {
    /// `DW1173` (spec-0148 §5.2, §12): a frame that covers no clause — its
    /// function holds no Space clause whose place is computed when it runs or
    /// whose block a macro argument decides. A declared thing that binds
    /// nothing. Validation tier, over every `frames[]` entry, and at the
    /// build over the shipped content.
    pub const DW_FRAME_BINDS_NOTHING: DwCode = DwCode::new("DW1173", ExitTier::Build, Kind::Claim(Claim::Declared));
}

/// The stage a frame is declared in.
const STAGE: &str = "quests";

/// The forms of Space a row may name.
const SPACE_FORMS: [Form; 6] = [
    Form::Set,
    Form::SetKept,
    Form::Fill,
    Form::FillShell,
    Form::FillFiltered,
    Form::Clone,
];

/// **Whether a frame covers a clause** (spec-0148 §5.2): a Space clause in a
/// read form whose target is computed when the line runs (or selected), or
/// whose block is not literal; or a `make` (a striking body's included) at a
/// position computed when the line runs. Never a target written as numbers
/// (`DW1171`'s). The one answer the judgement of a line, the account of the
/// build and `DW1173` take.
pub fn covers(r: &WriteReading<'_>) -> bool {
    let Some(row) = r.row else { return false };
    if r.class == WriteClass::Bodies && row.forms.contains(&Form::Make) {
        return r
            .targets
            .first()
            .is_some_and(|t| t.kind == TargetKind::Computed);
    }
    if r.class != WriteClass::Space {
        return false;
    }
    if !row.forms.iter().any(|f| SPACE_FORMS.contains(f)) {
        return false;
    }
    match r.target_kind() {
        Some(TargetKind::Literal) | None => false,
        Some(TargetKind::Computed | TargetKind::Selected) => true,
        Some(TargetKind::Named | TargetKind::Offset) => !r.value_literal(),
    }
}

/// **The box a frame's place resolves to in the built world**: an
/// anchor-centred `region` through `Plan::zone_box`, a whole `place` through
/// `horizon::place_bounds`, as a pulse's; `None` for one that names neither
/// or both, or does not resolve.
pub fn place_ref_box(
    plan: &crate::compiler::plan::Plan,
    p: &delvewright_dsl::PlaceRef,
) -> Option<([i32; 3], [i32; 3])> {
    match (&p.region, &p.place) {
        (Some(zone), None) => plan.zone_box(zone),
        (None, Some(place)) => crate::compiler::horizon::place_bounds(plan, place),
        _ => None,
    }
}

/// Every cell of every place of a frame, resolved at the build, sorted.
pub fn frame_cells(
    plan: &crate::compiler::plan::Plan,
    within: &[delvewright_dsl::PlaceRef],
) -> Vec<[i32; 3]> {
    let mut out: std::collections::BTreeSet<[i32; 3]> = std::collections::BTreeSet::new();
    for (a, b) in within.iter().filter_map(|p| place_ref_box(plan, p)) {
        let lo = [0, 1, 2].map(|i| a[i].min(b[i]));
        let hi = [0, 1, 2].map(|i| a[i].max(b[i]));
        out.extend(crate::compiler::assembled::region_cells(lo, hi));
    }
    out.into_iter().collect()
}

/// Every frame `c` declares, by the function it bounds (the first, where a
/// second is `DW1172`'s).
pub fn declared(c: &Campaign) -> BTreeMap<&str, (usize, &Frame)> {
    let mut out = BTreeMap::new();
    for (i, f) in c.quests.content.frames.iter().enumerate() {
        out.entry(f.function.as_str()).or_insert((i, f));
    }
    out
}

/// The clauses of `lines` a frame covers, as their 1-based line numbers.
pub fn covered_lines<'l>(
    lines: impl IntoIterator<Item = (usize, Line<'l>)>,
    tree: &CommandTree,
) -> Vec<usize> {
    let mut out = Vec::new();
    for (n, line) in lines {
        let Ok(parses) = tree.parse_line(line.text) else {
            continue;
        };
        let hit = parses
            .iter()
            .any(|p| read_parse(p, &line, FormTable::pinned()).iter().any(covers));
        if hit {
            out.push(n);
        }
    }
    out
}

/// **Judge the frames of `c`** against its functions (`expanded`): each names
/// a function the campaign ships (`DW1148`), covers at least one clause
/// (`DW1173`), and names each place by exactly one of `region` and `place`
/// (`DW0929`).
pub fn check(c: &Campaign, own: &dyn OwnResources, expanded: &Expanded) -> Vec<Diagnostic> {
    let tree = CommandTree::pinned();
    let mut out = Vec::new();
    for (i, f) in c.quests.content.frames.iter().enumerate() {
        let at = |tail: &str| format!("/content/frames/{i}{tail}");
        for (j, p) in f.within.iter().enumerate() {
            if let Some(msg) = p.ambiguity() {
                out.push(Diagnostic::error(
                    crate::compiler::atmosphere::DW_ATMOSPHERE_PAINT,
                    STAGE,
                    at(&format!("/within/{j}")),
                    format!(
                        "a place of the frame of `{}` {msg}. A place is exactly one volume: a \
                         `region` (an anchor-centred box) or a `place` (an `area/…` or a \
                         site-plan box's `node/…`). Keep exactly one",
                        f.function
                    ),
                ));
            }
        }
        if !own.holds("function", &f.function) {
            out.push(Diagnostic::error(
                super::DW_AUTHORED_ID_UNKNOWN,
                STAGE,
                at("/function"),
                format!(
                    "the frame names the function `{}`, and the campaign ships no \
                     `content/function/{}.mcfunction`. `function` is the path of a file under \
                     `content/function/` with no extension and no namespace, as a `run` names \
                     one. Run `delvec names` for the paths the campaign offers",
                    f.function, f.function
                ),
            ));
            continue;
        }
        let Some(func) = expanded.functions.iter().find(|g| g.path == f.function) else {
            continue;
        };
        let lines = func.lines.iter().map(|(n, t, names)| {
            (
                *n,
                Line {
                    text: t,
                    names: names.as_slice(),
                },
            )
        });
        if covered_lines(lines, tree).is_empty() {
            out.push(Diagnostic::error(
                DW_FRAME_BINDS_NOTHING,
                STAGE,
                at("/function"),
                format!(
                    "the frame of `{}` covers nothing: the function holds no `setblock`, \
                     `fill`, `clone` or `summon` whose place is computed when it runs (`~` or \
                     `^` with no named point before it, or a macro argument), and no block a \
                     macro argument decides; a line whose place and block are named is read \
                     exactly with no frame. Remove the frame, or name the function whose \
                     writes it bounds",
                    f.function
                ),
            ));
        }
    }
    out
}
