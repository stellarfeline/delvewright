//! **One trial pack per play, and the plan** (spec-0149 §3, §5, §8).
//!
//! For every play the build performs, a datapack under `trials/<kebab>/`
//! holds one PackTest test (`dw_trial:<kebab>`) and its helper functions,
//! generated from the play, its first performance (the one its premise is
//! hashed at, spec-0147 §7), the path in front of that performance, and the
//! world the build holds there. `validation/trial-plan.json` states, per
//! trial, the pack's hash, the key a verdict is kept against, the timeout,
//! how each step is made, the watch's counts and the line table that maps
//! each line of the test that can fail to a code, an arm and a step.
//!
//! Nothing here starts a process: the packs are bytes of the build tree.

use std::collections::{BTreeMap, BTreeSet};

use delvewright_dsl::blockshape::{
    PlayerInput, base_id, block_set_by, state_kept_under, state_value,
};
use delvewright_dsl::{Campaign, Play, PlayStep, StateScope, StepKind};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{
    DW_TRIAL_ALREADY, DW_TRIAL_OUTCOME, DW_TRIAL_UNESTABLISHED, DW_TRIAL_UNRUN, DW_TRIAL_WATCH,
    Form, INSTRUMENT, Instrument, form, mounted_steps,
};
use crate::compiler::commands::CommandTree;
use crate::compiler::flow::{ItemSupply, Owed, PlaySupply};
use crate::compiler::plan::{self, Granted, Plan, Step};
use crate::compiler::play::{Aimed, Performance, Resolved, YieldStanding, yield_standing};

/// Where the plan is written.
pub const PLAN: &str = "validation/trial-plan.json";

/// The directory every trial pack is written under.
pub const TRIALS: &str = "trials";

/// The namespace a trial pack's functions and test live in: the engine's,
/// so nothing of a trial pack can shadow the delve
/// ([`crate::compiler::reserved::TRIAL_NAMESPACE`]).
pub use crate::compiler::reserved::TRIAL_NAMESPACE as NS;

/// The objective a trial keeps its own scores on.
pub const SCORE: &str = "dw.trial";

/// The objective that counts the body's deaths.
pub const DEATHS: &str = "dw.trial_deaths";

/// The tag the test body carries, for the latches that read it.
pub const BODY_TAG: &str = "dw_trial_body";

/// The ticks a test allows past the placement steps for the delve's load
/// to finish (`#placed` read 1 three ticks after load on the gallery,
/// spec-0149 U7).
pub const LOAD_MARGIN_TICKS: u32 = 100;

/// The ticks a trial gives a leaf it opens before the step it opens it for:
/// the one a poll of the leaf reads it in, and the one its write is answered
/// in.
const OPENED_TICKS: u32 = 2;

/// Ticks of the control interval (spec-0149 §5).
pub const CONTROL_TICKS: u32 = 20;

/// The body stands in no cutscene.
const OUT_OF_SCENE: &str = "entity @s[tag=!dw_cutscene]";

/// The margin a test's timeout carries over the sum its phases declare.
pub const MARGIN_TICKS: u32 = 100;

/// **The cover's amplifier**: `minecraft:resistance` past level V takes the
/// whole of every damage the game lets an effect lessen, and no campaign gives
/// it this high, so what stands of the cover is told from an effect the
/// campaign itself gave.
const COVER_AMPLIFIER: u8 = 100;

/// The body while the cover stands on it.
const COVERED: &str = "@s[nbt={active_effects:[{id:\"minecraft:resistance\",amplifier:100b}]}]";

/// The cover, given for a second at a time: the pack's tick gives it again
/// while the stage is being set, so it stands through an `effect clear` of the
/// campaign's and is gone a second after the last. An effect the campaign gave
/// under it is kept by the game and stands again after it.
fn cover() -> String {
    format!("effect give @s minecraft:resistance 1 {COVER_AMPLIFIER} true")
}

/// **Whether the body rides `on`**, read into `#ride_<j>`: 1 when its
/// vehicle is `on` (`@s` there is the vehicle), 0 when it is on foot or on
/// another. The score is set to 0 first and raised under the fork: an
/// `execute store` across `on vehicle` stores nothing when the body has no
/// vehicle (read on the pinned server: a dismount that unseated the body
/// left `#ride_<j>` with no score), so a store alone cannot say "on foot".
fn riding(j: usize, on: &str) -> [String; 2] {
    [
        format!("scoreboard players set #ride_{j} {SCORE} 0"),
        format!("execute on vehicle if entity {on} run scoreboard players set #ride_{j} {SCORE} 1"),
    ]
}

/// How far the watched box is grown round a step's stance and target.
pub const WATCH_GROW: i32 = 2;

/// How far past the built world's extent the scratch volume stands.
pub const SCRATCH_GAP: i32 = 64;

/// The most cells one `clone` copies on the pinned game (its default
/// `max_block_modifications` limit).
pub const CLONE_LIMIT: i64 = 32_768;

/// The SHA-256 of `bytes`, as hex.
fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The SHA-256 of `value`'s canonical form.
fn canonical_sha(value: &Value) -> String {
    sha256(
        delvewright_dsl::canonical::to_canonical_string(value)
            .expect("a JSON value serializes")
            .as_bytes(),
    )
}

/// **`trial_sha256`** (spec-0149 §8): the SHA-256 of the canonical list, in
/// path order, of every file of the pack with the SHA-256 of its bytes.
pub fn trial_sha256(files: &BTreeMap<String, Vec<u8>>) -> String {
    let pairs: Vec<Value> = files.iter().map(|(p, b)| json!([p, sha256(b)])).collect();
    canonical_sha(&Value::Array(pairs))
}

/// **The key a verdict is kept against** (spec-0149 §8): the SHA-256 of the
/// canonical form of the premise, the test's bytes and the instrument.
pub fn key(premise: &str, trial_sha: &str, instrument: &Instrument) -> String {
    canonical_sha(&json!({
        "premise": premise,
        "trial_sha256": trial_sha,
        "instrument": instrument.to_json(),
    }))
}

/// **Everything the generator reads, handed by the build.**
pub struct Inputs<'a> {
    /// The plan.
    pub plan: &'a Plan<'a>,
    /// The advancements of the delve a use on an engine click box grants, by
    /// the box's selector: the game grants them on the client's packet, which
    /// a `dummy … use entity` does not send.
    pub granted_by_use: &'a dyn Fn(&str) -> Vec<String>,
    /// Every performance the exported paths make, critical path first.
    pub performances: &'a [Performance],
    /// Per performance, by path slug, the supply of each item.
    pub supplies: &'a [(String, PlaySupply)],
    /// Each play's premise hash, by id.
    pub premises: &'a BTreeMap<String, String>,
    /// Each exported path's walked steps, by slug.
    pub paths: &'a [(String, Vec<Step>)],
    /// The block the assembled model holds at a cell, `None` for air.
    pub block_at: &'a dyn Fn([i32; 3]) -> Option<String>,
    /// The built world's extent, inclusive.
    pub extent: ([i32; 3], [i32; 3]),
    /// The gate regions a clock owns (`clocked` in `validation/gate-seal.json`).
    pub clocked: &'a [([i32; 3], [i32; 3])],
    /// The ticks, from firing a bundle, by which everything it schedules has
    /// run out — every effect on its timeline, a cutscene to its `cs_end`, a
    /// planned walk to its arrival (`emit::manifest::settled_tail`).
    pub settled: &'a dyn Fn(&[delvewright_dsl::QuestEffect]) -> u32,
    /// Ticks the delve's placement chain takes to finish on a fresh server.
    pub load_ticks: u32,
    /// The delve's `pack.mcmeta`, whose format a trial pack shares.
    pub pack_meta: &'a [u8],
}

/// **What the generator writes**: every file of every pack, the plan, and
/// the binding counts.
#[derive(Debug, Default, serde::Serialize)]
pub struct Written {
    /// Every file, by its path in the build tree.
    pub files: BTreeMap<String, Vec<u8>>,
    /// `validation/trial-plan.json`.
    pub plan: Value,
    /// The binding counts.
    pub binding: Binding,
}

/// **What the packs bind to** (spec-0149 §7's `trial binding:` counts that
/// need no run).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct Binding {
    /// Plays stated.
    pub stated: usize,
    /// Trial packs written.
    pub packs: usize,
    /// Steps performed, by kind and whether made mounted.
    pub performed: BTreeMap<(&'static str, bool), usize>,
    /// Steps granted.
    pub granted: usize,
    /// Ticks waited while the stages in front of the plays are set.
    pub staged: u64,
    /// Cells in the watched boxes.
    pub cells: usize,
    /// Cells compared.
    pub compared: usize,
    /// Cells excluded as an entry's own.
    pub entry: usize,
    /// Cells excluded as the engine's own.
    pub engine: usize,
    /// Cells excluded as a block entity's.
    pub block_entity: usize,
    /// Generated lines walked through the command tree.
    pub lines: usize,
}

impl Binding {
    /// The line `delvec build` prints.
    pub fn line(&self) -> String {
        format!(
            "trial packs: {} of {} play(s) — steps: {} performed ({}), {} granted; stages: \
             {} tick(s) waited; cells: {} compared of {} in the \
             boxes ({} an entry's own, {} the engine's own, {} a block entity's); {} generated line(s) walked",
            self.packs,
            self.stated,
            self.performed.values().sum::<usize>(),
            kinds_words(&self.performed),
            self.granted,
            self.staged,
            self.compared,
            self.cells,
            self.entry,
            self.engine,
            self.block_entity,
            self.lines,
        )
    }
}

/// One line of the test that can fail, and what its failure means.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineMeaning {
    /// The line, from 1, as PackTest numbers it.
    pub line: usize,
    /// The phase it belongs to.
    pub phase: &'static str,
    /// The code its failure is.
    pub code: &'static str,
    /// The arm, in words.
    pub arm: String,
    /// The play's step, from 0, where the arm names one.
    pub step: Option<usize>,
    /// The cell, where the arm names one.
    pub cell: Option<[i32; 3]>,
}

impl LineMeaning {
    fn to_json(&self) -> Value {
        let mut v = json!({
            "line": self.line, "phase": self.phase, "code": self.code, "arm": self.arm,
        });
        if let Some(s) = self.step {
            v["step"] = json!(s);
        }
        if let Some(c) = self.cell {
            v["cell"] = json!(c);
        }
        v
    }
}

/// **The test's text, built line by line**, with the stop score that makes
/// its first failure final (spec-0149 §3) and the line table beside it.
struct Test {
    lines: Vec<String>,
    table: Vec<LineMeaning>,
    stops: u32,
}

impl Test {
    fn guarded(&mut self, cmd: &str) {
        self.lines.push(format!(
            "execute if score #stop {SCORE} matches 0 run {cmd}"
        ));
    }

    fn raw(&mut self, line: String) {
        self.lines.push(line);
    }

    /// A check: `test` (an `execute` sub-command chain that holds when all is
    /// well, written with `if`/`unless`) negated into the stop score, then the
    /// failing line under its own number.
    fn check(
        &mut self,
        unless: &str,
        fail: &str,
        (phase, code, arm): (&'static str, &'static str, String),
        step: Option<usize>,
        cell: Option<[i32; 3]>,
    ) {
        self.stops += 1;
        let n = self.stops;
        self.lines.push(format!(
            "execute if score #stop {SCORE} matches 0 {unless} run scoreboard players set #stop \
             {SCORE} {n}"
        ));
        self.lines.push(format!(
            "execute if score #stop {SCORE} matches {n} run {fail}"
        ));
        self.table.push(LineMeaning {
            line: self.lines.len(),
            phase,
            code,
            arm,
            step,
            cell,
        });
    }

    /// An `await` whose timeout is the failure.
    fn await_(&mut self, cond: &str, (phase, code, arm): (&'static str, &'static str, String)) {
        self.lines.push(format!("await {cond}"));
        self.table.push(LineMeaning {
            line: self.lines.len(),
            phase,
            code,
            arm,
            step: None,
            cell: None,
        });
    }
}

/// A coordinate in thousandths, as a command writes it.
fn milli(v: i64) -> String {
    let neg = v < 0;
    let a = v.unsigned_abs();
    let (int, frac) = (a / 1000, a % 1000);
    let s = if frac == 0 {
        format!("{int}")
    } else {
        format!("{int}.{}", format!("{frac:03}").trim_end_matches('0'))
    };
    if neg && a != 0 { format!("-{s}") } else { s }
}

/// A cell's centre at its floor, as `tp` takes it.
fn foot(c: [i32; 3]) -> String {
    format!(
        "{} {} {}",
        milli(i64::from(c[0]) * 1000 + 500),
        c[1],
        milli(i64::from(c[2]) * 1000 + 500)
    )
}

/// A cell's centre, as `rotate … facing` takes it.
fn centre(c: [i32; 3]) -> String {
    format!(
        "{} {} {}",
        milli(i64::from(c[0]) * 1000 + 500),
        milli(i64::from(c[1]) * 1000 + 500),
        milli(i64::from(c[2]) * 1000 + 500)
    )
}

/// The eye of a body standing on `stance`, in thousandths: the cell's
/// centre, 1.62 above its floor.
pub fn eye_of(stance: [i32; 3]) -> [i64; 3] {
    [
        i64::from(stance[0]) * 1000 + 500,
        i64::from(stance[1]) * 1000 + 1620,
        i64::from(stance[2]) * 1000 + 500,
    ]
}

/// **The point and the face a `use block` is made at** (spec-0149 §4): the
/// ray from `eye` through the point the proven click is aimed at enters the
/// target cell through one face; the point is where it enters, moved into
/// the cell by a thousandth of a block on every axis (the least that makes
/// `BlockPos.containing` answer that cell), and the face is that face. With
/// no aim, the ray is aimed at the cell's centre; with no eye outside the
/// cell, the centre of the cell's top face.
pub fn use_block_at(
    cell: [i32; 3],
    eye: Option<[i64; 3]>,
    aim: Option<[i64; 3]>,
) -> (String, &'static str) {
    let lo = cell.map(|v| i64::from(v) * 1000);
    let fallback = ([lo[0] + 500, lo[1] + 999, lo[2] + 500], "up");
    let aim = aim.unwrap_or([lo[0] + 500, lo[1] + 500, lo[2] + 500]);
    let (p, face) = match eye {
        Some(e) if (0..3).any(|i| e[i] < lo[i] || e[i] > lo[i] + 1000) => {
            // The slab method: the face entered is the axis whose entry is
            // latest along the ray.
            let names = [("west", "east"), ("down", "up"), ("north", "south")];
            let mut best: Option<(f64, usize, bool)> = None;
            for i in 0..3 {
                let d = (aim[i] - e[i]) as f64;
                if e[i] < lo[i] && d > 0.0 {
                    let t = (lo[i] - e[i]) as f64 / d;
                    if best.is_none_or(|(b, _, _)| t > b) {
                        best = Some((t, i, false));
                    }
                } else if e[i] > lo[i] + 1000 && d < 0.0 {
                    let t = (lo[i] + 1000 - e[i]) as f64 / d;
                    if best.is_none_or(|(b, _, _)| t > b) {
                        best = Some((t, i, true));
                    }
                }
            }
            match best {
                Some((t, i, high)) => {
                    let at = [0, 1, 2].map(|k| {
                        let v = e[k] as f64 + (aim[k] - e[k]) as f64 * t;
                        (v.round() as i64).clamp(lo[k] + 1, lo[k] + 999)
                    });
                    (at, if high { names[i].1 } else { names[i].0 })
                }
                None => fallback,
            }
        }
        _ => fallback,
    };
    (
        format!("{} {} {}", milli(p[0]), milli(p[1]), milli(p[2])),
        face,
    )
}

/// A body's selector narrowed to the one nearest where it is read from.
pub fn nearest(sel: &str) -> String {
    let Some(inner) = sel.strip_suffix(']').and_then(|s| s.split_once('[')) else {
        return format!("{sel}[limit=1,sort=nearest]");
    };
    let (head, args) = inner;
    let mut parts: Vec<&str> = args
        .split(',')
        .filter(|a| !a.is_empty() && !a.starts_with("limit=") && !a.starts_with("sort="))
        .collect();
    parts.push("limit=1");
    parts.push("sort=nearest");
    format!("{head}[{}]", parts.join(","))
}

/// The same selector's filters on `@s` (the entity a fork stands on).
fn as_self(sel: &str) -> String {
    let Some((_, args)) = sel.strip_suffix(']').and_then(|s| s.split_once('[')) else {
        return "@s".to_string();
    };
    let parts: Vec<&str> = args
        .split(',')
        .filter(|a| !a.is_empty() && !a.starts_with("limit=") && !a.starts_with("sort="))
        .collect();
    if parts.is_empty() {
        "@s".to_string()
    } else {
        format!("@s[{}]", parts.join(","))
    }
}

/// The give argument of a stack, every component included: the one writer
/// a trial's hand-over and the exported `yields.give` (spec-0150 §3) share.
pub(crate) fn give_arg(s: &delvewright_dsl::Stack) -> String {
    format!(
        "{}{} {}",
        delvewright_dsl::ns_item(&s.item),
        crate::compiler::emit::stack_command_suffix(s),
        s.count
    )
}

/// The `give` argument for an item a `collect` supplies: the item and the
/// count the `collect` the campaign declares for it asks; one when none does.
fn supplied_give(c: &Campaign, item: &str) -> String {
    let count = c
        .quests
        .content
        .quests
        .iter()
        .flat_map(|q| &q.objectives)
        .find_map(|o| match o {
            delvewright_dsl::Objective::Collect { item: i, count, .. }
                if delvewright_dsl::ns_item(i) == item =>
            {
                Some(*count)
            }
            _ => None,
        })
        .unwrap_or(1);
    format!("{item} {count}")
}

/// The face neighbours of a cell.
fn neighbours(c: [i32; 3]) -> [[i32; 3]; 6] {
    [
        [c[0] + 1, c[1], c[2]],
        [c[0] - 1, c[1], c[2]],
        [c[0], c[1] + 1, c[2]],
        [c[0], c[1] - 1, c[2]],
        [c[0], c[1], c[2] + 1],
        [c[0], c[1], c[2] - 1],
    ]
}

/// **Why a watched cell is not compared** (spec-0149 §5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
pub enum Excluded {
    /// The input sets it.
    Entry,
    /// A write of the engine that answers the play can lay it.
    Engine,
    /// It carries a block entity.
    BlockEntity,
}

/// **The watched cells of one performance**: per box (one a step), its
/// corners; and every cell of their union, with the box that first holds it
/// and why it is not compared, where it is not.
#[derive(serde::Serialize)]
pub struct Watch {
    /// Each step's box, inclusive corners.
    pub boxes: Vec<([i32; 3], [i32; 3])>,
    /// Each cell, the index of the first box that holds it, and its exclusion.
    pub cells: BTreeMap<[i32; 3], (usize, Option<Excluded>)>,
}

impl Watch {
    /// Count of cells excluded as `e`.
    pub fn count(&self, e: Excluded) -> usize {
        self.cells.values().filter(|(_, x)| *x == Some(e)).count()
    }

    /// Count of cells compared.
    pub fn compared(&self) -> usize {
        self.cells.values().filter(|(_, x)| x.is_none()).count()
    }
}

/// The block the trial's model holds at `c`: the one the premise hashed there,
/// and elsewhere the assembled world's.
fn model(inp: &Inputs<'_>, perf: &Performance, c: [i32; 3]) -> String {
    perf.steps
        .iter()
        .find_map(|r| r.cells.get(&c).cloned())
        .or_else(|| (inp.block_at)(c))
        .unwrap_or_else(|| "minecraft:air".to_string())
}

/// **The inputs one step makes on blocks**, each with its cell: a performed
/// `use-block` a use of its target, a performed `go` on foot a touch of the
/// cells it stands in and on, and any step a use of each leaf the walk to it
/// opens ([`Resolved::opens`]). A granted step makes none.
fn inputs_on(s: &PlayStep, r: &Resolved, mounted: bool) -> Vec<([i32; 3], PlayerInput)> {
    let opened = r.opens.iter().map(|c| (*c, PlayerInput::Use));
    let made: Vec<([i32; 3], PlayerInput)> = match s.kind {
        _ if s.granted => Vec::new(),
        StepKind::UseBlock => r
            .target
            .as_ref()
            .and_then(Aimed::cell)
            .map(|c| (c, PlayerInput::Use))
            .into_iter()
            .collect(),
        StepKind::Go if !mounted => r
            .stand
            .into_iter()
            .flat_map(|st| [-1, 0, 1].map(|dy| ([st[0], st[1] + dy, st[2]], PlayerInput::Touch)))
            .collect(),
        _ => Vec::new(),
    };
    opened.chain(made).collect()
}

/// Whether `a` and `b` are the two halves of one two-high block.
fn halves_of_one((ca, a): ([i32; 3], &str), (cb, b): ([i32; 3], &str)) -> bool {
    let half = |s: &str| state_value(s, "half").map(str::to_string);
    let (lo, hi) = if ca[1] < cb[1] { (a, b) } else { (b, a) };
    ca[0] == cb[0]
        && ca[2] == cb[2]
        && (ca[1] - cb[1]).abs() == 1
        && base_id(a) == base_id(b)
        && half(lo).as_deref() == Some("lower")
        && half(hi).as_deref() == Some("upper")
}

/// **What a step finds at its target**, the premise holding `target` there
/// and the earlier steps of the play having made the inputs `made`, each on
/// its cell and the block the premise holds in it: the premise's state whole
/// until one of them was made on the target or on its other half, and from
/// then on what those inputs leave alone ([`state_kept_under`]) — the id, and
/// every property none of them sets.
fn found_after(made: &[([i32; 3], String, PlayerInput)], target: ([i32; 3], &str)) -> String {
    state_kept_under(
        target.1,
        made.iter()
            .filter(|(c, b, _)| *c == target.0 || halves_of_one((*c, b), target))
            .map(|(_, _, i)| *i),
    )
}

/// **The watch of one performance** (spec-0149 §5).
pub fn watch(inp: &Inputs<'_>, play: &Play, perf: &Performance) -> Watch {
    let plan = inp.plan;
    let mounted = mounted_steps(&play.steps);
    let mut boxes = Vec::new();
    let mut body: Option<[i32; 3]> = perf.steps.iter().find_map(|r| r.stand);
    for r in &perf.steps {
        if let Some(s) = r.stand {
            body = Some(s);
        }
        let mut pts: Vec<[i32; 3]> = Vec::new();
        if let Some(b) = body {
            pts.push(b);
            pts.push([b[0], b[1] + 1, b[2]]);
        }
        pts.extend(r.target_cells.iter().copied());
        if let Some(c) = r.target.as_ref().and_then(Aimed::cell) {
            pts.push(c);
        }
        if pts.is_empty() {
            continue;
        }
        let lo = [0, 1, 2].map(|i| pts.iter().map(|p| p[i]).min().unwrap_or(0) - WATCH_GROW);
        let hi = [0, 1, 2].map(|i| pts.iter().map(|p| p[i]).max().unwrap_or(0) + WATCH_GROW);
        boxes.push((lo, hi));
    }
    let model = |c: [i32; 3]| model(inp, perf, c);
    // An entry's own: the target of a performed use-block, and the cells a
    // performed go stands in or on, where the input sets the block there,
    // with any face neighbour holding the same block id.
    let mut entry: BTreeSet<[i32; 3]> = BTreeSet::new();
    let add_entry = |c: [i32; 3], input: PlayerInput, entry: &mut BTreeSet<[i32; 3]>| {
        let b = model(c);
        if !block_set_by(&b).contains(input) {
            return;
        }
        entry.insert(c);
        let id = delvewright_dsl::blockshape::base_id(&b).to_string();
        for n in neighbours(c) {
            if delvewright_dsl::blockshape::base_id(&model(n)) == id {
                entry.insert(n);
            }
        }
    };
    for ((s, r), m) in play.steps.iter().zip(&perf.steps).zip(&mounted) {
        for (c, input) in inputs_on(s, r, *m) {
            add_entry(c, input, &mut entry);
        }
    }
    // The engine's own: every cell a write of the bundle that answers the
    // play can lay, and every cell of a gate region a clock owns.
    let mut engine: Vec<([i32; 3], [i32; 3])> = inp.clocked.to_vec();
    let c = plan.campaign;
    let bundle: Vec<&delvewright_dsl::QuestEffect> = match &perf.owed {
        Owed::Objective(o) => c
            .quests
            .content
            .quests
            .iter()
            .filter_map(|q| {
                q.on_objective_complete
                    .iter()
                    .find(|(k, _)| k.as_str() == o)
                    .map(|(_, v)| v)
            })
            .flatten()
            .collect(),
        Owed::Trigger(t) => c
            .quests
            .content
            .triggers
            .iter()
            .filter(|x| x.id.as_str() == t)
            .flat_map(|x| &x.effects)
            .collect(),
    };
    for e in bundle {
        for (region, _, _) in plan::effect_writes(e, &plan.anchors, &plan.ways) {
            engine.push(region);
        }
        // A `run` is a write's sixth spelling (spec-0148 §4.2): what the
        // campaign's own lines it reaches can lay is the engine's own here
        // as the verb's is.
        if let delvewright_dsl::Verb::Run { function, .. } = &e.verb {
            engine.extend(plan.authored.boxes_under_run(function));
        }
    }
    let in_engine = |c: [i32; 3]| {
        engine
            .iter()
            .any(|(lo, hi)| (0..3).all(|i| c[i] >= lo[i].min(hi[i]) && c[i] <= lo[i].max(hi[i])))
    };
    let mut cells = BTreeMap::new();
    for (k, (lo, hi)) in boxes.iter().enumerate() {
        for x in lo[0]..=hi[0] {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    let c = [x, y, z];
                    if cells.contains_key(&c) {
                        continue;
                    }
                    let why = if entry.contains(&c) {
                        Some(Excluded::Entry)
                    } else if in_engine(c) {
                        Some(Excluded::Engine)
                    } else if crate::compiler::registry::block_entity_type(
                        delvewright_dsl::blockshape::base_id(&model(c)),
                    )
                    .is_some()
                    {
                        Some(Excluded::BlockEntity)
                    } else {
                        None
                    };
                    cells.insert(c, (k, why));
                }
            }
        }
    }
    Watch { boxes, cells }
}

/// **The scratch volume** (spec-0149 §5): one slot per watched box, laid
/// side by side past the built world's extent, and the cell of the barrel
/// the hand is set through.
struct Scratch {
    slots: Vec<[i32; 3]>,
    barrel: [i32; 3],
    lo: [i32; 3],
    hi: [i32; 3],
}

fn scratch(extent: ([i32; 3], [i32; 3]), boxes: &[([i32; 3], [i32; 3])]) -> Scratch {
    let x0 = (extent.1[0] + SCRATCH_GAP).div_euclid(16) * 16 + 16;
    let mut z = extent.0[2];
    let mut slots = Vec::new();
    let mut hi = [x0, extent.0[1], z];
    let y_low = boxes
        .iter()
        .map(|(lo, _)| lo[1])
        .min()
        .unwrap_or(extent.0[1]);
    for (lo, h) in boxes {
        slots.push([x0, lo[1], z]);
        hi[0] = hi[0].max(x0 + (h[0] - lo[0]));
        hi[1] = hi[1].max(h[1]);
        z += h[2] - lo[2] + 1 + 2;
    }
    hi[2] = z.max(extent.0[2]);
    let barrel = [x0 - 4, y_low, extent.0[2]];
    Scratch {
        slots,
        barrel,
        lo: [x0 - 4, y_low, extent.0[2]],
        hi,
    }
}

/// The phases, as the line table names them.
const LOAD: &str = "1 load";
const BIND: &str = "5 bind";
const NOT_YET: &str = "6 not yet true";
const CONTROL: &str = "7 control";
const STEPS: &str = "8 steps";
const OUTCOME: &str = "9 outcome";
const WATCH: &str = "10 watch";

/// The holder the `then` condition's score is kept on.
fn condition_holder(c: &Campaign, id: &str) -> &'static str {
    match c
        .quests
        .content
        .conditions
        .iter()
        .find(|d| d.id.as_str() == id)
        .map(|d| d.subject)
    {
        Some(StateScope::Player) => "@s",
        _ => plan::PARTY,
    }
}

/// One play's pack: its files, its plan row (without the hashes), the
/// binding it adds.
struct OnePack {
    files: BTreeMap<String, Vec<u8>>,
    row: Value,
}

/// **Every trial pack and the plan** (spec-0149 §3, §8).
///
/// # Errors
///
/// A performance whose path the build did not hand over, or a watched box
/// past what one `clone` copies: the build's own defect, in words.
pub fn write(inp: &Inputs<'_>) -> Result<Written, String> {
    let c = inp.plan.campaign;
    let mut out = Written::default();
    out.binding.stated = c.quests.content.plays.len();
    let mut rows = Vec::new();
    for p in &c.quests.content.plays {
        let id = p.id.as_str();
        let Some(first) = inp
            .performances
            .iter()
            .filter(|x| x.play == id)
            .min_by_key(|x| (x.path != "critical-path", world_index(&x.path), x.at))
        else {
            continue;
        };
        let premise = inp.premises.get(id).cloned().unwrap_or_default();
        let one = pack(inp, p, first, &premise, &mut out.binding)?;
        out.binding.packs += 1;
        rows.push(one.row);
        out.files.extend(one.files);
    }
    out.plan = json!({
        "instrument": INSTRUMENT.to_json(),
        "stated": out.binding.stated,
        "trials": rows,
    });
    Ok(out)
}

/// A story world's index from its slug; the critical path's 0.
fn world_index(slug: &str) -> usize {
    slug.strip_prefix("world-")
        .and_then(|k| k.parse().ok())
        .unwrap_or(0)
}

/// The kebab of a play's id.
pub fn kebab(id: &str) -> &str {
    id.strip_prefix("play/").unwrap_or(id)
}

#[allow(clippy::too_many_lines)]
fn pack(
    inp: &Inputs<'_>,
    play: &Play,
    perf: &Performance,
    premise: &str,
    binding: &mut Binding,
) -> Result<OnePack, String> {
    let plan = inp.plan;
    let c = plan.campaign;
    let ns = &plan.namespace;
    let k = kebab(play.id.as_str()).to_string();
    let root = format!("{TRIALS}/{k}");
    let fns = format!("{root}/data/{NS}/function/{k}");
    let f = |name: &str| format!("{NS}:{k}/{name}");
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let put = |files: &mut BTreeMap<String, Vec<u8>>, path: String, lines: &[String]| {
        let mut s = lines.join("\n");
        s.push('\n');
        files.insert(path, s.into_bytes());
    };

    // ---- the path in front of the play ----
    let steps = inp
        .paths
        .iter()
        .find(|(s, _)| *s == perf.path)
        .map(|(_, s)| s.as_slice())
        .ok_or_else(|| {
            format!(
                "play `{}` is first performed on `{}`, and the build handed the trial generator \
                 no steps for that path",
                play.id, perf.path
            )
        })?;
    let mut granted: BTreeMap<usize, Granted> = BTreeMap::new();
    for e in inp
        .performances
        .iter()
        .filter(|x| x.path == perf.path && x.at < perf.at)
    {
        let Some(ep) = c
            .quests
            .content
            .plays
            .iter()
            .find(|x| x.id.as_str() == e.play)
        else {
            continue;
        };
        let drive = match &e.owed {
            Owed::Objective(o) => {
                plan::Drive::Function(format!("complete_o_{}", plan::safe_local(o)))
            }
            Owed::Trigger(t) => plan::trigger_drive(c, t, true),
        };
        granted.insert(
            e.at,
            Granted {
                drive,
                gives: ep
                    .steps
                    .iter()
                    .filter_map(|s| s.yields.as_ref())
                    .map(give_arg)
                    .collect(),
            },
        );
    }
    let stages = plan::stages(plan, steps, perf.at, &granted, inp.settled);
    let staged: u32 = stages.iter().map(|s| s.wait).sum();
    binding.staged += u64::from(staged);

    // ---- the load and the establishment ----
    put(
        &mut files,
        format!("{fns}/load.mcfunction"),
        &[
            format!("scoreboard objectives add {SCORE} dummy"),
            format!("scoreboard objectives add {DEATHS} deathCount"),
        ],
    );
    for (n, stage) in stages.iter().enumerate() {
        let mut est = Vec::new();
        if n == 0 {
            est.extend([
                format!("tag @s add {BODY_TAG}"),
                format!("scoreboard players set @s {DEATHS} 0"),
                format!("scoreboard players set #setting {SCORE} 1"),
                cover(),
            ]);
        }
        est.extend(plan::establish(ns, "@s", &stage.drives));
        put(&mut files, format!("{fns}/establish_{n}.mcfunction"), &est);
    }

    // ---- the watch and the scratch volume ----
    let w = watch(inp, play, perf);
    let sc = scratch(inp.extent, &w.boxes);
    let mut copy = vec![format!(
        "forceload add {} {} {} {}",
        sc.lo[0], sc.lo[2], sc.hi[0], sc.hi[2]
    )];
    copy.push(format!(
        "setblock {} {} {} minecraft:barrel",
        sc.barrel[0], sc.barrel[1], sc.barrel[2]
    ));
    for ((lo, hi), at) in w.boxes.iter().zip(&sc.slots) {
        let vol: i64 = (0..3).map(|i| i64::from(hi[i] - lo[i] + 1)).product();
        if vol > CLONE_LIMIT {
            return Err(format!(
                "play `{}`: a watched box of {vol} cells is more than one `clone` copies \
                 ({CLONE_LIMIT})",
                play.id
            ));
        }
        copy.push(format!(
            "clone {} {} {} {} {} {} {} {} {} strict",
            lo[0], lo[1], lo[2], hi[0], hi[1], hi[2], at[0], at[1], at[2]
        ));
    }
    put(&mut files, format!("{fns}/copy.mcfunction"), &copy);
    let copy_of = |cell: [i32; 3], bx: usize| -> [i32; 3] {
        let (lo, _) = w.boxes[bx];
        let at = sc.slots[bx];
        [0, 1, 2].map(|i| at[i] + cell[i] - lo[i])
    };
    binding.cells += w.cells.len();
    binding.compared += w.compared();
    binding.entry += w.count(Excluded::Entry);
    binding.engine += w.count(Excluded::Engine);
    binding.block_entity += w.count(Excluded::BlockEntity);

    // ---- the hand: one helper per item a step holds, one swap per slot ----
    let held: Vec<String> = play
        .steps
        .iter()
        .filter(|s| !s.granted)
        .filter_map(|s| match s.kind {
            StepKind::Hold | StepKind::UseItem | StepKind::Drop => s.item.clone(),
            StepKind::UseBlock | StepKind::UseBody | StepKind::StrikeBody => s.with.clone(),
            _ => None,
        })
        .map(|i| delvewright_dsl::ns_item(&i))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let b = sc.barrel;
    for slot in 0..36 {
        put(
            &mut files,
            format!("{fns}/swap_{slot}.mcfunction"),
            &[
                format!(
                    "item replace block {} {} {} container.0 from entity @s weapon.mainhand",
                    b[0], b[1], b[2]
                ),
                format!("item replace entity @s weapon.mainhand from entity @s container.{slot}"),
                format!(
                    "item replace entity @s container.{slot} from block {} {} {} container.0",
                    b[0], b[1], b[2]
                ),
            ],
        );
    }
    for (n, item) in held.iter().enumerate() {
        let mut h = vec![format!(
            "execute if items entity @s weapon.mainhand {item} run return 1"
        )];
        for slot in 0..36 {
            h.push(format!(
                "execute if items entity @s container.{slot} {item} run return run function {}",
                f(&format!("swap_{slot}"))
            ));
        }
        put(&mut files, format!("{fns}/hold_{n}.mcfunction"), &h);
    }
    let mut empty =
        vec!["execute unless items entity @s weapon.mainhand * run return 1".to_string()];
    for slot in 0..9 {
        empty.push(format!(
            "execute unless items entity @s hotbar.{slot} * run return run dummy @s selectslot {}",
            slot + 1
        ));
    }
    for slot in 0..27 {
        empty.push(format!(
            "execute unless items entity @s inventory.{slot} * run return run function {}",
            f(&format!("stow_{slot}"))
        ));
        put(
            &mut files,
            format!("{fns}/stow_{slot}.mcfunction"),
            &[
                format!("item replace entity @s inventory.{slot} from entity @s weapon.mainhand"),
                "item replace entity @s weapon.mainhand with minecraft:air".to_string(),
            ],
        );
    }
    put(&mut files, format!("{fns}/empty_hand.mcfunction"), &empty);
    let hold_fn = |item: &str| -> String {
        let n = held.iter().position(|x| x == item).unwrap_or(0);
        f(&format!("hold_{n}"))
    };

    // ---- the test ----
    let mounted = mounted_steps(&play.steps);
    let forms: Vec<Form> = play
        .steps
        .iter()
        .zip(&mounted)
        .zip(&perf.steps)
        .map(|((s, m), r)| {
            form(r.made_as(s.kind), *m, s.hold_for.is_some(), s.granted)
                .map_err(|u| u.arm().to_string())
        })
        .collect::<Result<_, _>>()
        .map_err(|why| {
            format!(
                "play `{}` reached the trial generator holding {why}, which `DW1164` refuses at \
                 validate",
                play.id
            )
        })?;
    let then_id = play.then.condition.as_str();
    let then_holder = condition_holder(c, then_id);
    let then_score = plan::condition_score(then_id);
    let stated: Vec<(usize, &delvewright_dsl::Stack)> = play
        .steps
        .iter()
        .enumerate()
        .filter(|(_, s)| !s.granted && yield_standing(c, s) == Some(YieldStanding::Stated))
        .filter_map(|(j, s)| s.yields.as_ref().map(|y| (j, y)))
        .collect();
    let waits: u32 = play
        .steps
        .iter()
        .filter(|s| s.kind == StepKind::Wait)
        .filter_map(|s| s.ticks)
        .sum();
    let opened = u32::try_from(perf.steps.iter().filter(|r| !r.opens.is_empty()).count())
        .unwrap_or(u32::MAX);
    // Each scene the delve's own tick may start while the stage is set.
    let scenes: u32 = crate::compiler::camera::cutscene_units(c)
        .iter()
        .filter_map(|(e, _)| crate::compiler::link::cutscene_end_offset(e))
        .sum();
    let timeout = inp.load_ticks
        + staged
        + scenes
        // A wait is counted from the tick after the line in front of it.
        + u32::try_from(stages.len()).unwrap_or(u32::MAX)
        + CONTROL_TICKS
        + waits
        + OPENED_TICKS * opened
        + 3 * u32::try_from(play.steps.len()).unwrap_or(u32::MAX)
        + (play.within + 1) * (1 + u32::try_from(stated.len()).unwrap_or(0))
        + MARGIN_TICKS;

    let mut t = Test {
        lines: vec![
            format!(
                "#> trial of {} (generated by delvec, spec-0149): {} step(s), then {} within {} \
                 tick(s)",
                play.id,
                play.steps.len(),
                then_id,
                play.within
            ),
            "# @dummy".to_string(),
            "# @skyaccess true".to_string(),
            format!("# @timeout {timeout}"),
            String::new(),
        ],
        table: Vec::new(),
        stops: 0,
    };
    t.raw(format!("scoreboard players set #stop {SCORE} 0"));
    // 1. Load.
    t.await_(
        "score #placed dw.sys matches 1",
        (
            LOAD,
            DW_TRIAL_UNRUN.id(),
            "the delve did not load in the test's time".to_string(),
        ),
    );
    t.guarded("gamerule minecraft:random_tick_speed 0");
    // 2, 3. Establish and settle, step after step: what a step starts has run
    // out before the next is made. A scene the delve's own tick starts from
    // what the steps wrote is in no step's schedule, so the body is waited out
    // of it, as a player acts on only after the camera returns. Nothing hurts the body meanwhile; from here
    // on the cover is given no more, and it is gone before the first step.
    for (n, stage) in stages.iter().enumerate() {
        t.guarded(&format!("function {}", f(&format!("establish_{n}"))));
        t.raw(format!("await delay {}t", stage.wait));
        t.await_(
            OUT_OF_SCENE,
            (
                BIND,
                DW_TRIAL_UNESTABLISHED.id(),
                "the body is in a cutscene that does not end".to_string(),
            ),
        );
    }
    t.guarded(&format!("scoreboard players set #setting {SCORE} 0"));
    t.guarded("gamemode adventure @s");
    // 4. Hand over.
    t.guarded("item replace entity @s weapon.offhand with minecraft:air");
    let supplies: Vec<&ItemSupply> = inp
        .supplies
        .iter()
        .filter(|(slug, s)| *slug == perf.path && s.play == play.id.as_str())
        .flat_map(|(_, s)| &s.items)
        .collect();
    // A stack a step of the play yields is never handed: the game gives it,
    // or the grant does.
    let yielded_here: BTreeSet<String> = play
        .steps
        .iter()
        .filter_map(|s| s.yields.as_ref())
        .map(|y| delvewright_dsl::ns_item(&y.item))
        .collect();
    let handed: BTreeSet<&str> = supplies
        .iter()
        .filter(|i| matches!(i.source, "collect" | "drop"))
        .filter(|i| !yielded_here.contains(&i.item))
        .map(|i| i.item.as_str())
        .collect();
    for item in &handed {
        t.guarded(&format!("give @s {}", supplied_give(c, item)));
    }
    // 5. Bind.
    let dw1177 = DW_TRIAL_UNESTABLISHED.id();
    t.check(
        &format!("unless score @s {DEATHS} matches ..0"),
        &format!("assert score @s {DEATHS} matches ..0"),
        (BIND, dw1177, "the body is not alive".to_string()),
        None,
        None,
    );
    t.check(
        "unless entity @s[gamemode=adventure]",
        "assert entity @s[gamemode=adventure]",
        (BIND, dw1177, "the body is not in adventure".to_string()),
        None,
        None,
    );
    t.check(
        "unless entity @s[tag=!dw_cutscene]",
        "assert entity @s[tag=!dw_cutscene]",
        (BIND, dw1177, "the body is in a cutscene".to_string()),
        None,
        None,
    );
    if let Some(g) = &play.given {
        for term in plan::gate_terms_of(c, g.gate()) {
            let range = term.range();
            let (want, unwant) = if term.negate {
                ("unless", "if")
            } else {
                ("if", "unless")
            };
            let cond = format!("score {} {} matches {range}", term.holder(), term.objective);
            t.check(
                &format!("{unwant} {cond}"),
                &if term.negate {
                    "fail \"bind: a given term does not hold\"".to_string()
                } else {
                    format!("assert {cond}")
                },
                (
                    BIND,
                    dw1177,
                    format!("a given term does not hold ({want} {cond})"),
                ),
                None,
                None,
            );
        }
    }
    let yielded: BTreeSet<String> = play
        .steps
        .iter()
        .filter_map(|s| s.yields.as_ref())
        .map(|y| delvewright_dsl::ns_item(&y.item))
        .collect();
    let named: BTreeSet<String> = play
        .steps
        .iter()
        .flat_map(|s| s.items())
        .map(|(_, i)| delvewright_dsl::ns_item(i))
        .filter(|i| !yielded.contains(i))
        .collect();
    for item in &named {
        t.check(
            &format!("unless items entity @s container.* {item}"),
            &format!("assert items entity @s container.* {item}"),
            (
                BIND,
                dw1177,
                format!("{item}, which a step names, is not in the inventory"),
            ),
            None,
            None,
        );
    }
    let stands: BTreeMap<[i32; 3], &String> = perf
        .steps
        .iter()
        .flat_map(|r| r.cells.iter().map(|(c, b)| (*c, b)))
        .collect();
    for (cell, block) in &stands {
        let pos = format!("{} {} {}", cell[0], cell[1], cell[2]);
        t.check(
            &format!("unless block {pos} {block}"),
            &format!("assert block {pos} {block}"),
            (
                BIND,
                dw1177,
                "a stands cell is not the block the build hashed".to_string(),
            ),
            None,
            Some(*cell),
        );
    }
    // 6. Not yet true.
    let as_body = format!("as @a[tag={BODY_TAG},limit=1]");
    t.check(
        &format!("unless score {then_holder} {then_score} matches 0"),
        &format!("assert score {then_holder} {then_score} matches 0"),
        (
            NOT_YET,
            DW_TRIAL_ALREADY.id(),
            format!("{then_id} holds before the first step"),
        ),
        None,
        None,
    );
    // 7. Watch, and control.
    t.guarded(&format!("function {}", f("copy")));
    t.raw(format!("await delay {CONTROL_TICKS}t"));
    t.check(
        &format!("if entity {COVERED}"),
        "fail \"control: the body is still covered\"",
        (
            CONTROL,
            dw1177,
            "the body is still under the cover it had while the stage was set".to_string(),
        ),
        None,
        None,
    );
    let compared: Vec<([i32; 3], usize)> = w
        .cells
        .iter()
        .filter(|(_, (_, x))| x.is_none())
        .map(|(c, (bx, _))| (*c, *bx))
        .collect();
    for (cell, bx) in &compared {
        let cp = copy_of(*cell, *bx);
        let pos = format!("{} {} {}", cell[0], cell[1], cell[2]);
        t.check(
            &format!(
                "unless blocks {pos} {pos} {} {} {} all",
                cp[0], cp[1], cp[2]
            ),
            &format!("fail \"control: the cell {pos} changed with no input\""),
            (
                CONTROL,
                dw1177,
                "a watched cell changed with no input".to_string(),
            ),
            Some(*bx),
            Some(*cell),
        );
    }
    // 8. The steps. The body is stood where the play starts: the first
    // stance a step of it stands on.
    let dw1168 = DW_TRIAL_OUTCOME.id();
    let mut inputs: Vec<usize> = Vec::new();
    // A question is asked of the players who have taken a class (spec-0156).
    if play.steps.iter().any(|s| s.kind == StepKind::Answer) {
        t.guarded("scoreboard players set @s dw.classed 1");
    }
    if let Some(first) = perf.steps.iter().find_map(|r| r.stand) {
        t.guarded(&format!("tp @s {}", foot(first)));
    }
    for (j, ((s, r), form)) in play.steps.iter().zip(&perf.steps).zip(&forms).enumerate() {
        t.raw("await delay 1t".to_string());
        // The walk to the step goes through these leaves the play presses:
        // the body finds them open, as the walk leaves them. A door's other
        // half follows the half set.
        for c in &r.opens {
            let open = delvewright_dsl::blockshape::with_open(&model(inp, perf, *c), true);
            t.guarded(&format!("setblock {} {} {} {open}", c[0], c[1], c[2]));
        }
        if !r.opens.is_empty() {
            t.raw(format!("await delay {OPENED_TICKS}t"));
        }
        let stance = r.stand;
        let tgt_sel = match &r.target {
            Some(Aimed::Body(sel)) => Some(nearest(sel)),
            _ => None,
        };
        let at_stance =
            |st: Option<[i32; 3]>| st.map_or(String::new(), |c| format!("positioned {} ", foot(c)));
        // An act carries its own leg (spec-0147 §2.1): on foot, the body is
        // stood on the act's stance before it, as the route proof walked it
        // there. From the seat it acts where the vehicle carried it.
        if form.performed()
            && s.kind.carries_a_leg()
            && !mounted[j]
            && let Some(st) = stance
        {
            t.guarded(&format!("tp @s {}", foot(st)));
        }
        // The target, present.
        if form.performed() || *form == Form::Rotate {
            match (&r.target, &tgt_sel) {
                (Some(Aimed::Body(_)), Some(sel)) => {
                    let pos = at_stance(stance);
                    t.check(
                        &format!("{pos}unless entity {sel}"),
                        &format!("execute {pos}run assert entity {sel}"),
                        (STEPS, dw1177, "an act's target is not present".to_string()),
                        Some(j),
                        None,
                    );
                }
                (Some(a), _) => {
                    if let Some(cell) = a.cell()
                        && let Some(block) = r.cells.get(&cell)
                    {
                        let mut made: Vec<_> = play.steps[..j]
                            .iter()
                            .zip(&perf.steps)
                            .zip(&mounted)
                            .flat_map(|((s, r), m)| inputs_on(s, r, *m))
                            .map(|(c, i)| (c, model(inp, perf, c), i))
                            .collect();
                        made.extend(
                            r.opens
                                .iter()
                                .map(|c| (*c, model(inp, perf, *c), PlayerInput::Use)),
                        );
                        let block = found_after(&made, (cell, block));
                        let pos = format!("{} {} {}", cell[0], cell[1], cell[2]);
                        t.check(
                            &format!("unless block {pos} {block}"),
                            &format!("assert block {pos} {block}"),
                            (STEPS, dw1177, "an act's target is not present".to_string()),
                            Some(j),
                            Some(cell),
                        );
                    }
                }
                _ => {}
            }
        }
        // The hand.
        let hand_item: Option<String> = match s.kind {
            StepKind::Hold | StepKind::UseItem | StepKind::Drop => s.item.clone(),
            StepKind::UseBlock | StepKind::UseBody | StepKind::StrikeBody => s.with.clone(),
            _ => None,
        }
        .map(|i| delvewright_dsl::ns_item(&i));
        if form.performed() {
            match (&hand_item, s.kind) {
                (Some(item), _) => {
                    t.guarded(&format!("function {}", hold_fn(item)));
                    t.check(
                        &format!("unless items entity @s weapon.mainhand {item}"),
                        &format!("fail \"step {j}: {item} is in no slot\""),
                        (
                            STEPS,
                            dw1168,
                            "a stack a step names is in no slot".to_string(),
                        ),
                        Some(j),
                        None,
                    );
                }
                (None, StepKind::UseBlock | StepKind::UseBody | StepKind::StrikeBody) => {
                    t.guarded(&format!("function {}", f("empty_hand")));
                }
                _ => {}
            }
        }
        // Record a stated yield's count before its step.
        if let Some((_, y)) = stated.iter().find(|(x, _)| *x == j) {
            t.guarded(&format!(
                "execute store result score #ybase_{j} {SCORE} run clear @s {} 0",
                delvewright_dsl::ns_item(&y.item)
            ));
        }
        let input = |t: &mut Test, cmd: String| {
            t.guarded(&format!(
                "execute store success score #in_{j} {SCORE} run {cmd}"
            ));
        };
        match form {
            Form::Teleport | Form::GrantedGo if !mounted[j] => {
                if let Some(st) = stance {
                    t.guarded(&format!("tp @s {}", foot(st)));
                }
            }
            Form::TeleportVehicle | Form::GrantedGo => {
                if let Some(st) = stance {
                    t.guarded(&format!("execute on vehicle run tp @s {}", foot(st)));
                }
            }
            Form::Teleport => {}
            Form::Rotate => match (&r.target, &tgt_sel) {
                (Some(Aimed::Body(_)), Some(sel)) => {
                    t.guarded(&format!("rotate @s facing entity {sel} eyes"));
                }
                (Some(Aimed::Area { lo, hi, .. }), _) => {
                    let p = [0, 1, 2].map(|i| (i64::from(lo[i]) + i64::from(hi[i]) + 1) * 500);
                    t.guarded(&format!(
                        "rotate @s facing {} {} {}",
                        milli(p[0]),
                        milli(p[1]),
                        milli(p[2])
                    ));
                }
                (Some(a), _) => {
                    if let Some(cell) = a.cell() {
                        t.guarded(&format!("rotate @s facing {}", centre(cell)));
                    }
                }
                _ => {}
            },
            Form::Hold => {}
            Form::UseItem => {
                input(&mut t, "dummy @s use item".to_string());
                inputs.push(j);
            }
            Form::UseBlock => {
                let cell = r.target.as_ref().and_then(Aimed::cell).unwrap_or_default();
                let (point, face) = use_block_at(cell, stance.map(eye_of), r.aim);
                t.guarded(&format!("rotate @s facing {point}"));
                input(&mut t, format!("dummy @s use block {point} {face}"));
                inputs.push(j);
            }
            Form::UseEntity | Form::Attack | Form::Mount => {
                let sel = tgt_sel
                    .clone()
                    .unwrap_or_else(|| "@e[limit=1,sort=nearest]".into());
                let pos = at_stance(stance);
                t.guarded(&format!("rotate @s facing entity {sel} eyes"));
                let verb = if *form == Form::Attack {
                    "attack"
                } else {
                    "use entity"
                };
                input(&mut t, format!("execute {pos}run dummy @s {verb} {sel}"));
                inputs.push(j);
                if *form == Form::UseEntity
                    && let Some(Aimed::Body(body)) = &r.target
                {
                    for name in (inp.granted_by_use)(body) {
                        t.guarded(&format!(
                            "execute if score #in_{j} {SCORE} matches 1 run advancement grant @s \
                             only {}:{name}",
                            plan.namespace
                        ));
                    }
                }
                if *form == Form::Mount {
                    t.raw("await delay 1t".to_string());
                    let on = r
                        .target
                        .as_ref()
                        .and_then(|a| match a {
                            Aimed::Body(s) => Some(as_self(s)),
                            _ => None,
                        })
                        .unwrap_or_else(|| "@s".to_string());
                    for line in riding(j, &on) {
                        t.guarded(&line);
                    }
                    t.check(
                        &format!("unless score #ride_{j} {SCORE} matches 1"),
                        &format!("assert score #ride_{j} {SCORE} matches 1"),
                        (STEPS, dw1168, "a mount did not seat the body".to_string()),
                        Some(j),
                        None,
                    );
                }
            }
            Form::Dismount => {
                input(&mut t, "dummy @s sneak true".to_string());
                inputs.push(j);
                t.raw("await delay 1t".to_string());
                t.guarded("dummy @s sneak false");
                for line in riding(j, "@s") {
                    t.guarded(&line);
                }
                t.check(
                    &format!("unless score #ride_{j} {SCORE} matches 0"),
                    &format!("assert score #ride_{j} {SCORE} matches 0"),
                    (
                        STEPS,
                        dw1168,
                        "a dismount did not unseat the body".to_string(),
                    ),
                    Some(j),
                    None,
                );
            }
            Form::Sneak => {
                input(
                    &mut t,
                    format!("dummy @s sneak {}", s.held.unwrap_or(false)),
                );
                inputs.push(j);
            }
            Form::Jump => {
                input(&mut t, "dummy @s jump".to_string());
                inputs.push(j);
            }
            Form::Drop => {
                let all = if s.all == Some(true) { " all" } else { "" };
                input(&mut t, format!("dummy @s drop{all}"));
                inputs.push(j);
            }
            Form::Wait => {
                if let Some(n) = s.ticks.filter(|n| *n > 0) {
                    t.raw(format!("await delay {n}t"));
                }
            }
            Form::Answer => {
                if let Some((x, says)) = s.confirm.as_ref().zip(s.says) {
                    let ways = crate::compiler::emit::confirm_answers(inp.plan, x.as_str(), says);
                    let open = crate::compiler::emit::CF_OPEN;
                    let asked = format!("#asked_{j} {SCORE}");
                    // The tick that asks runs after the act: one tick, then the
                    // question must be there to answer.
                    t.raw("await delay 2t".to_string());
                    t.guarded(&format!("scoreboard players set {asked} 0"));
                    for (n, _) in &ways {
                        t.guarded(&format!(
                            "execute if score {open} dw.sys matches {n} run scoreboard players \
                             set {asked} {n}"
                        ));
                    }
                    t.check(
                        &format!("unless score {asked} matches 1.."),
                        &format!("assert score {asked} matches 1.."),
                        (
                            STEPS,
                            dw1168,
                            "a step answers a question that is not open".to_string(),
                        ),
                        Some(j),
                        None,
                    );
                    t.guarded(&format!("scoreboard players set #in_{j} {SCORE} 0"));
                    for (n, command) in &ways {
                        t.guarded(&format!(
                            "execute if score {asked} matches {n} store success score #in_{j} \
                             {SCORE} run {command}"
                        ));
                    }
                    inputs.push(j);
                }
            }
            Form::GrantedAct => {
                if let Some(y) = &s.yields {
                    t.guarded(&format!("give @s {}", give_arg(y)));
                }
            }
        }
        // A stated yield's latch opens at its step.
        if stated.iter().any(|(x, _)| *x == j) {
            t.guarded(&format!("scoreboard players set #yopen_{j} {SCORE} 1"));
        }
        t.check(
            &format!("unless score @s {DEATHS} matches ..0"),
            &format!("assert score @s {DEATHS} matches ..0"),
            (STEPS, dw1168, "the body died".to_string()),
            Some(j),
            None,
        );
        if form.performed() {
            *binding
                .performed
                .entry((s.kind.tag(), mounted[j]))
                .or_default() += 1;
        } else {
            binding.granted += 1;
        }
    }
    // 9. The outcome.
    t.guarded(&format!("scoreboard players set #open {SCORE} 1"));
    t.raw(format!("await score #latch {SCORE} matches 1..2"));
    for (j, _) in &stated {
        t.raw(format!("await score #ylatch_{j} {SCORE} matches 1..2"));
    }
    // What the trial observed when the outcome did not follow: `then` not
    // held in the window that opens after the play's last step, which is the
    // step the row names. Whether the game took each input is recorded beside
    // it, the first input not taken by its step in PackTest's sentence, and
    // never named as the cause: an input the game did not consume may be one
    // the outcome never rested on (spec-0149 §4, §11).
    let last = play.steps.len().saturating_sub(1);
    for j in &inputs {
        t.check(
            &format!("if score #latch {SCORE} matches 2 unless score #in_{j} {SCORE} matches 1"),
            &format!(
                "fail \"{then_id} did not hold within {} tick(s) of step {last}; the first input \
                 the game did not take was step {j}'s\"",
                play.within
            ),
            (
                OUTCOME,
                dw1168,
                "then did not hold in its window after this step; the game did not take every \
                 input"
                    .to_string(),
            ),
            Some(last),
            None,
        );
    }
    t.check(
        &format!("unless score #latch {SCORE} matches 1"),
        &format!("assert score #latch {SCORE} matches 1"),
        (
            OUTCOME,
            dw1168,
            "then did not hold in its window after this step; the game took every input"
                .to_string(),
        ),
        Some(last),
        None,
    );
    for (j, _) in &stated {
        t.check(
            &format!("unless score #ylatch_{j} {SCORE} matches 1"),
            &format!("assert score #ylatch_{j} {SCORE} matches 1"),
            (
                OUTCOME,
                dw1168,
                "a stated yields was not held in its window".to_string(),
            ),
            Some(*j),
            None,
        );
    }
    // 10. Watch again.
    for (cell, bx) in &compared {
        let cp = copy_of(*cell, *bx);
        let pos = format!("{} {} {}", cell[0], cell[1], cell[2]);
        t.check(
            &format!(
                "unless blocks {pos} {pos} {} {} {} all",
                cp[0], cp[1], cp[2]
            ),
            &format!("fail \"watch: the cell {pos} changed\""),
            (
                WATCH,
                DW_TRIAL_WATCH.id(),
                "a watched cell changed that no input sets".to_string(),
            ),
            Some(*bx),
            Some(*cell),
        );
    }

    // ---- the latches, on the game's tick ----
    let window = play.within + 1;
    let mut tick = vec![
        format!(
            "execute if score #setting {SCORE} matches 1 {as_body} run {}",
            cover()
        ),
        format!(
            "execute if score #open {SCORE} matches 1 run function {}",
            f("latch")
        ),
    ];
    put(
        &mut files,
        format!("{fns}/latch.mcfunction"),
        &[
            format!(
                "execute if score #latch {SCORE} matches 0 {as_body} if score {then_holder} \
                 {then_score} matches 1 run scoreboard players set #latch {SCORE} 1"
            ),
            format!("scoreboard players add #ticks {SCORE} 1"),
            format!(
                "execute if score #latch {SCORE} matches 0 if score #ticks {SCORE} matches \
                 {window}.. run scoreboard players set #latch {SCORE} 2"
            ),
        ],
    );
    for (j, y) in &stated {
        tick.push(format!(
            "execute if score #yopen_{j} {SCORE} matches 1 run function {}",
            f(&format!("ylatch_{j}"))
        ));
        put(
            &mut files,
            format!("{fns}/ylatch_{j}.mcfunction"),
            &[
                format!(
                    "execute {as_body} store result score #ynow_{j} {SCORE} run clear @s {} 0",
                    delvewright_dsl::ns_item(&y.item)
                ),
                format!("scoreboard players operation #ynow_{j} {SCORE} -= #ybase_{j} {SCORE}"),
                format!(
                    "execute if score #ylatch_{j} {SCORE} matches 0 if score #ynow_{j} {SCORE} \
                     matches {}.. run scoreboard players set #ylatch_{j} {SCORE} 1",
                    y.count
                ),
                format!("scoreboard players add #yticks_{j} {SCORE} 1"),
                format!(
                    "execute if score #ylatch_{j} {SCORE} matches 0 if score #yticks_{j} {SCORE} \
                     matches {window}.. run scoreboard players set #ylatch_{j} {SCORE} 2"
                ),
            ],
        );
    }
    put(&mut files, format!("{fns}/tick.mcfunction"), &tick);
    // The latches' scores start clear on the fresh server, in the load.
    let mut load_extra = vec![
        format!("scoreboard players set #setting {SCORE} 0"),
        format!("scoreboard players set #open {SCORE} 0"),
        format!("scoreboard players set #latch {SCORE} 0"),
        format!("scoreboard players set #ticks {SCORE} 0"),
    ];
    for (j, _) in &stated {
        for s in ["yopen", "ylatch", "yticks", "ybase"] {
            load_extra.push(format!("scoreboard players set #{s}_{j} {SCORE} 0"));
        }
    }
    let load_path = format!("{fns}/load.mcfunction");
    let mut load =
        String::from_utf8(files.remove(&load_path).unwrap_or_default()).unwrap_or_default();
    for l in &load_extra {
        load.push_str(l);
        load.push('\n');
    }
    files.insert(load_path, load.into_bytes());
    let tag = |name: &str| {
        let v = json!({ "values": [f(name)] });
        let mut s = serde_json::to_string_pretty(&v).expect("a tag serializes");
        s.push('\n');
        s.into_bytes()
    };
    files.insert(
        format!("{root}/data/minecraft/tags/function/load.json"),
        tag("load"),
    );
    files.insert(
        format!("{root}/data/minecraft/tags/function/tick.json"),
        tag("tick"),
    );
    files.insert(format!("{root}/pack.mcmeta"), pack_meta(inp.pack_meta, &k));
    put(
        &mut files,
        format!("{root}/data/{NS}/test/{k}.mcfunction"),
        &t.lines,
    );

    // ---- every generated line, through the one walk ----
    binding.lines += walk(&files)?;

    // ---- the plan's row ----
    let tsha = trial_sha256(&files);
    let key = key(premise, &tsha, &INSTRUMENT);
    let steps_json: Vec<Value> = play
        .steps
        .iter()
        .zip(forms.iter().zip(&mounted))
        .map(|(s, (form, aboard))| {
            json!({
                "do": s.kind.tag(),
                "mounted": aboard,
                "how": if form.performed() { "performed" } else if s.kind == StepKind::Go { "granted" } else { "applied" },
                "by": form.by(),
                "says": says(s),
            })
        })
        .collect();
    let mut row = json!({
        "play": play.id.as_str(),
        "premise": premise,
        "pack": root,
        "test": format!("{NS}:{k}"),
        "trial_sha256": tsha,
        "key": key,
        "timeout_ticks": timeout,
        "stage": { "waits": stages.len(), "ticks": staged },
        "at": { "path": perf.path, "position": perf.at },
        "then": then_id,
        "within": play.within,
        "steps": steps_json,
        "watch": {
            "boxes": w.boxes.iter().map(|(lo, hi)| json!({"lo": lo, "hi": hi})).collect::<Vec<_>>(),
            "cells": w.cells.len(),
            "compared": w.compared(),
            "entry": w.count(Excluded::Entry),
            "engine": w.count(Excluded::Engine),
            "block_entity": w.count(Excluded::BlockEntity),
        },
        "lines": t.table.iter().map(LineMeaning::to_json).collect::<Vec<_>>(),
    });
    let sha = canonical_sha(&row);
    row["sha256"] = json!(sha);
    Ok(OnePack { files, row })
}

/// **A step as the document writes it**, in one line (spec-0149 §11): its
/// kind, then what it names, in the field order the format declares —
/// `use-item minecraft:axolotl_bucket`, `use-block anchor/lever with
/// minecraft:stick`, `wait 20`. The plan carries it so `delvec trial` names a
/// step in the author's own words without reading a stage document.
pub fn says(s: &PlayStep) -> String {
    let mut out = s.kind.tag().to_string();
    for v in [&s.to, &s.at, &s.item, &s.body].into_iter().flatten() {
        out.push(' ');
        out.push_str(v);
    }
    if let Some(v) = &s.vehicle {
        out.push(' ');
        out.push_str(v.as_str());
    }
    if let Some(w) = &s.with {
        out.push_str(" with ");
        out.push_str(w);
    }
    if let Some((x, says)) = s.confirm.as_ref().zip(s.says) {
        out.push_str(&format!(" {x} {}", says.word()));
    }
    if let Some(h) = s.held {
        out.push_str(if h { " true" } else { " false" });
    }
    if s.all == Some(true) {
        out.push_str(" all");
    }
    if let Some(t) = s.ticks {
        out.push_str(&format!(" {t}"));
    }
    if let Some(t) = s.hold_for {
        out.push_str(&format!(" for {t}"));
    }
    if s.granted {
        out.push_str(" (granted)");
    }
    out
}

/// The pack's `pack.mcmeta`: the delve's, with its own description.
fn pack_meta(delve: &[u8], kebab: &str) -> Vec<u8> {
    let mut v: Value = serde_json::from_slice(delve).unwrap_or_else(|_| json!({ "pack": {} }));
    v["pack"]["description"] = json!(format!(
        "Delvewright trial of play/{kebab} (validation only)"
    ));
    let mut s = serde_json::to_string_pretty(&v).expect("a pack.mcmeta serializes");
    s.push('\n');
    s.into_bytes()
}

/// The roots PackTest adds to the game's command tree.
pub const PACKTEST_ROOTS: [&str; 4] = ["assert", "await", "dummy", "fail"];

/// **A PackTest line as the vanilla tree reads its arguments** (spec-0149
/// §3): `assert <cond>` and `await <cond>` as `execute if <cond>`, `await
/// delay <n>t` as a delay, `fail "<words>"` as a quoted message, and each
/// `dummy` subcommand as the `execute` chain that reads the same selectors
/// and positions. A line whose tail after its last ` run ` is a PackTest
/// root is read with that tail stood in. `Ok(None)` for a line no stand-in
/// is owed (a comment, a blank, a vanilla line).
///
/// # Errors
///
/// A PackTest line whose shape is not one of the forms a trial writes.
pub fn stand_in(line: &str) -> Result<Option<String>, String> {
    let t = line.trim();
    if t.is_empty() || t.starts_with('#') {
        return Ok(None);
    }
    let root_of = |s: &str| s.split_whitespace().next().unwrap_or("").to_string();
    if PACKTEST_ROOTS.contains(&root_of(t).as_str()) {
        return tail(t).map(Some);
    }
    // The last ` run ` whose tail is a PackTest root.
    let mut at = None;
    for (i, _) in t.match_indices(" run ") {
        let rest = &t[i + 5..];
        if PACKTEST_ROOTS.contains(&root_of(rest).as_str()) {
            at = Some(i);
            break;
        }
    }
    let Some(i) = at else {
        return Ok(None);
    };
    let head = &t[..i];
    let rest = &t[i + 5..];
    // A nested `run` before the PackTest root (`execute … run execute …
    // run dummy …`) is read by the same rule.
    let stood = match stand_in(rest)? {
        Some(s) => s,
        None => rest.to_string(),
    };
    Ok(Some(format!("{head} run {stood}")))
}

fn tail(t: &str) -> Result<String, String> {
    let words: Vec<&str> = t.split_whitespace().collect();
    let bad = || format!("`{t}` is not a PackTest line a trial writes");
    match words.first().copied() {
        Some("assert") => Ok(format!("execute if {}", words[1..].join(" "))),
        Some("await") if words.get(1) == Some(&"delay") => {
            let n = words
                .get(2)
                .and_then(|w| w.strip_suffix('t'))
                .ok_or_else(bad)?;
            if words.len() == 3 && n.parse::<u32>().is_ok_and(|n| n > 0) {
                Ok(format!("schedule function {NS}:stand_in {n}t"))
            } else {
                Err(bad())
            }
        }
        Some("await") => Ok(format!("execute if {}", words[1..].join(" "))),
        Some("fail") => {
            let msg = t["fail".len()..].trim();
            if msg.len() >= 2
                && msg.starts_with('"')
                && msg.ends_with('"')
                && !msg[1..msg.len() - 1].contains(['"', '\\'])
            {
                Ok("execute if entity @s".to_string())
            } else {
                Err(bad())
            }
        }
        Some("dummy") => {
            let sel = words.get(1).ok_or_else(bad)?;
            let rest = &words[2..];
            match rest {
                ["use", "item"] | ["jump"] | ["drop"] | ["drop", "all"] => {
                    Ok(format!("execute as {sel} if entity @s"))
                }
                ["sneak", "true" | "false"] => Ok(format!("execute as {sel} if entity @s")),
                ["selectslot", n] if n.parse::<u8>().is_ok_and(|n| (1..=9).contains(&n)) => {
                    Ok(format!("execute as {sel} if entity @s"))
                }
                ["use", "block", x, y, z, face]
                    if ["up", "down", "north", "south", "east", "west"].contains(face) =>
                {
                    Ok(format!(
                        "execute as {sel} positioned {x} {y} {z} if entity @s"
                    ))
                }
                ["use", "entity", target] | ["attack", target] => {
                    Ok(format!("execute as {sel} as {target} if entity @s"))
                }
                _ => Err(bad()),
            }
        }
        _ => Err(bad()),
    }
}

/// **Every line of a pack's functions and test, through the one walk**
/// (`CommandTree::validate_function`), its PackTest lines read through
/// [`stand_in`]. Returns the count of lines walked.
///
/// # Errors
///
/// The first line the tree refuses, or a PackTest line of a shape no trial
/// writes, naming the file.
pub fn walk(files: &BTreeMap<String, Vec<u8>>) -> Result<usize, String> {
    let tree = CommandTree::v1_21_11();
    let mut n = 0;
    for (path, bytes) in files {
        if !path.ends_with(".mcfunction") {
            continue;
        }
        let body = std::str::from_utf8(bytes).map_err(|_| format!("{path} is not UTF-8"))?;
        let mut stood = String::new();
        for line in body.lines() {
            let l = match stand_in(line).map_err(|e| format!("{path}: {e}"))? {
                Some(s) => s,
                None => line.to_string(),
            };
            if !l.trim().is_empty() && !l.trim_start().starts_with('#') {
                n += 1;
            }
            stood.push_str(&l);
            stood.push('\n');
        }
        if let Some(e) = tree.validate_function(&stood).into_iter().next() {
            return Err(format!("{path}: {e:?}"));
        }
    }
    Ok(n)
}

/// **The performed steps, by kind, in words** — the one wording both binding
/// lines (`trial packs:` at the build, `trial binding:` at the command) use:
/// `<kind> <n>`, and ` (<m> mounted)` where any of them was made in the saddle.
pub fn kinds_words<K: AsRef<str> + Ord>(performed: &BTreeMap<(K, bool), usize>) -> String {
    let mut by: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for ((k, aboard), n) in performed {
        let e = by.entry(k.as_ref()).or_default();
        e.0 += n;
        if *aboard {
            e.1 += n;
        }
    }
    by.iter()
        .map(|(k, (n, m))| {
            if *m > 0 {
                format!("{k} {n} ({m} mounted)")
            } else {
                format!("{k} {n}")
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A body on foot reads 0, not "no score": the read is set before the
    /// fork that may run nowhere, and nothing is stored across that fork.
    #[test]
    fn the_ride_read_says_on_foot_when_there_is_no_vehicle() {
        let lines = riding(4, "@s");
        assert_eq!(
            lines[0],
            format!("scoreboard players set #ride_4 {SCORE} 0")
        );
        assert!(
            lines[1].starts_with("execute on vehicle ")
                && lines[1].ends_with(&format!("run scoreboard players set #ride_4 {SCORE} 1")),
            "{}",
            lines[1]
        );
        assert!(
            lines.iter().all(|l| !l.contains("execute store")),
            "a store across `on vehicle` leaves the score unset on foot: {lines:?}"
        );
    }

    /// A used door is found by its id and what a use leaves alone, whichever
    /// half was used and whichever is found; a door nobody used, the door
    /// standing on it and a use of another cell leave the state whole.
    #[test]
    fn a_used_block_is_found_by_what_its_use_leaves_alone() {
        let door = |half: &str| {
            format!(
                "minecraft:oak_door[facing=north,half={half},hinge=left,open=false,powered=false]"
            )
        };
        let kept = |half: &str| {
            format!("minecraft:oak_door[facing=north,half={half},hinge=left,powered=false]")
        };
        let used = |y: i32, half: &str| vec![([0, y, 0], door(half), PlayerInput::Use)];
        let (lo, hi) = (door("lower"), door("upper"));
        assert_eq!(found_after(&[], ([0, 1, 0], &lo)), lo);
        assert_eq!(
            found_after(&used(1, "lower"), ([0, 1, 0], &lo)),
            kept("lower")
        );
        assert_eq!(
            found_after(&used(1, "lower"), ([0, 2, 0], &hi)),
            kept("upper")
        );
        assert_eq!(
            found_after(&used(2, "upper"), ([0, 1, 0], &lo)),
            kept("lower")
        );
        // The lower half of the door on top of the used one, and one beside it.
        assert_eq!(found_after(&used(2, "upper"), ([0, 3, 0], &lo)), lo);
        assert_eq!(found_after(&used(1, "lower"), ([1, 1, 0], &lo)), lo);
        assert_eq!(found_after(&used(1, "lower"), ([1, 2, 0], &hi)), hi);
    }

    /// Both binding lines count a kind once, with how many of its steps
    /// were made mounted.
    #[test]
    fn the_performed_kinds_say_which_were_mounted() {
        let mut m: BTreeMap<(&str, bool), usize> = BTreeMap::new();
        m.insert(("drop", false), 1);
        m.insert(("drop", true), 1);
        m.insert(("jump", false), 1);
        m.insert(("dismount", true), 1);
        assert_eq!(
            kinds_words(&m),
            "dismount 1 (1 mounted), drop 2 (1 mounted), jump 1"
        );
    }

    #[test]
    fn a_use_block_is_made_inside_the_cell_on_the_face_it_was_aimed_at() {
        // Aimed at the top face of cell (10, 64, -3): the point is pulled a
        // thousandth inside the cell, and the face is `up`.
        // From above, aimed at the middle of the top face: the ray enters
        // through `up`, a thousandth inside the cell.
        let (p, face) = use_block_at(
            [10, 64, -3],
            Some([10_500, 66_620, -2_500]),
            Some([10_500, 65_000, -2_500]),
        );
        assert_eq!(p, "10.5 64.999 -2.5");
        assert_eq!(face, "up");
        // From the west at eye height, aimed at the cell's centre.
        let (p, face) = use_block_at([10, 64, -3], Some([8_500, 64_500, -2_500]), None);
        assert_eq!(p, "10.001 64.5 -2.5");
        assert_eq!(face, "west");
        // From below, a canopy over the head.
        let (_, face) = use_block_at([0, 70, 0], Some(eye_of([0, 67, 0])), None);
        assert_eq!(face, "down");
        let (_, face) = use_block_at([0, 0, 0], None, None);
        assert_eq!(face, "up");
    }

    #[test]
    fn a_body_is_narrowed_to_the_one_nearest() {
        assert_eq!(
            nearest("@e[tag=dw_actor_x,limit=1]"),
            "@e[tag=dw_actor_x,limit=1,sort=nearest]"
        );
        assert_eq!(
            as_self("@e[tag=dw_vehicle_y,limit=1]"),
            "@s[tag=dw_vehicle_y]"
        );
    }

    #[test]
    fn every_packtest_form_a_trial_writes_has_a_stand_in_the_tree_reads() {
        let tree = CommandTree::v1_21_11();
        let lines = [
            "await score #placed dw.sys matches 1",
            "await delay 20t",
            "execute if score #stop dw.trial matches 3 run assert score @s dw.trial_deaths matches ..0",
            "execute if score #stop dw.trial matches 3 run assert items entity @s container.* minecraft:stick",
            "execute if score #stop dw.trial matches 3 run assert block 1 2 3 minecraft:stone",
            "execute if score #stop dw.trial matches 3 run fail \"watch: the cell 1 2 3 changed\"",
            "execute if score #stop dw.trial matches 0 run execute store success score #in_2 dw.trial run dummy @s use block 1.5 64.999 -2.5 up",
            "execute if score #stop dw.trial matches 0 run execute store success score #in_2 dw.trial run execute positioned 1.5 64 2.5 run dummy @s use entity @e[tag=dw_actor_x,limit=1,sort=nearest]",
            "execute if score #stop dw.trial matches 0 run dummy @s sneak false",
            "execute unless items entity @s hotbar.0 * run return run dummy @s selectslot 1",
        ];
        for l in lines {
            let s = stand_in(l).unwrap().unwrap_or_else(|| l.to_string());
            assert!(tree.validate_line(&s).is_ok(), "{l} -> {s}");
        }
        assert!(stand_in("dummy @s fly").is_err());
        assert!(stand_in("fail unquoted").is_err());
        assert!(stand_in("await delay 0t").is_err());
    }

    #[test]
    fn the_key_moves_with_each_of_its_three_members() {
        let k = key("a", "b", &INSTRUMENT);
        assert_ne!(k, key("a2", "b", &INSTRUMENT));
        assert_ne!(k, key("a", "b2", &INSTRUMENT));
        let moved = Instrument {
            toolserver_image: "sha256:0",
            ..INSTRUMENT
        };
        assert_ne!(k, key("a", "b", &moved));
        assert_eq!(k, key("a", "b", &INSTRUMENT));
    }

    /// A use on one half of a door moves both, so the other half is found by
    /// what a use leaves alone too; a block one over is another block's own.
    #[test]
    fn a_use_on_one_half_of_a_door_is_a_use_of_the_other() {
        let door = |half: &str| format!("minecraft:oak_door[facing=north,half={half},open=false]");
        let used = [([4, 65, 4], door("lower"), PlayerInput::Use)];
        let found = |c: [i32; 3], b: &str| found_after(&used, (c, b));
        assert_eq!(
            found([4, 66, 4], &door("upper")),
            "minecraft:oak_door[facing=north,half=upper]"
        );
        // The upper half of the door stacked under it, and the door beside it.
        for (c, half) in [([4, 64, 4], "upper"), ([5, 66, 4], "upper")] {
            assert_eq!(found(c, &door(half)), door(half));
        }
    }
}
