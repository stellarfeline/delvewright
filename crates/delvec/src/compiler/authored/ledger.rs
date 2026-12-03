//! **What the campaign's own lines write, counted** (spec-0148 §13): the
//! `world-write binding:` line `delvec build` prints and the ledger
//! `validation/world-writes.json`, zeroes included.
//!
//! A row per write clause of the four facts that ships — its file and line,
//! its fact and form, its target's kind, its standing (`read`, `bounded` or
//! `unreached`), the reason where it is not read, and the root and step where
//! it is dated — and a row per declared frame, each with the SHA-256 of its
//! canonical form. The counts are derived from the rows; a fact whose forms no
//! round has entered yet stands at zero with its keys present, so the round
//! that enters it adds rows and never reshapes the record.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::WriteClass;
use super::forms::FormTable;
use super::space::{Account, Dated};
use crate::compiler::commands::CommandTree;
use crate::compiler::plan::Plan;
use crate::compiler::signal::EmittedCoverage;

/// The ledger's path in the build tree.
pub const LEDGER: &str = "validation/world-writes.json";

/// How a write clause stands (spec-0148 §1, §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Standing {
    /// The engine says exactly what it writes and when.
    Read,
    /// The engine says how far it reaches and not whether it fires.
    Bounded,
    /// Nothing reaches its function.
    Unreached,
}

impl Standing {
    /// The word the ledger spells it with.
    pub fn word(self) -> &'static str {
        match self {
            Standing::Read => "read",
            Standing::Bounded => "bounded",
            Standing::Unreached => "unreached",
        }
    }
}

/// One write clause that ships.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Row {
    /// The campaign-relative file.
    pub file: String,
    /// The 1-based line.
    pub line: usize,
    /// Its fact.
    pub fact: WriteClass,
    /// Its form, as the form table spells it.
    pub form: String,
    /// Its target's kind.
    pub target: String,
    /// How it stands.
    pub standing: Standing,
    /// Why it is not read, where it is not.
    pub reason: Option<String>,
    /// Every forced root it is dated at, by pointer, with the step.
    pub dated: Vec<(String, usize)>,
    /// Whether it is bounded because its line is uncertain (rather than in a
    /// declared frame).
    pub uncertain: bool,
}

impl Row {
    /// The row as the ledger writes it, with the SHA-256 of its canonical
    /// form (its keys sorted, no whitespace).
    pub fn to_json(&self) -> Value {
        let body = json!({
            "file": self.file,
            "line": self.line,
            "fact": self.fact.word(),
            "form": self.form,
            "target": self.target,
            "standing": self.standing.word(),
            "reason": self.reason,
            "dated": self.dated.iter().map(|(at, step)| json!({"root": at, "step": step})).collect::<Vec<_>>(),
        });
        let mut v = body.clone();
        v["sha256"] = json!(canonical_sha256(&body));
        v
    }
}

/// The SHA-256 of a value's canonical form: `serde_json`'s, whose objects
/// keep their keys sorted, with no whitespace.
fn canonical_sha256(v: &Value) -> String {
    let bytes = serde_json::to_vec(v).expect("a ledger row serializes");
    Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// **What the build's binding counts** (spec-0148 §13).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Binding {
    /// Every write clause of the four facts that ships, in file and line
    /// order.
    pub rows: Vec<Row>,
    /// Functions the content ships.
    pub functions: usize,
    /// Declared frames that cover a clause (spec-0148 §5.2).
    pub frames: usize,
    /// A row per declared frame, as the ledger writes it.
    pub frame_rows: Vec<Value>,
    /// Region events the authored writes enter on the exported path.
    pub space_events: usize,
    /// Distinct cells an authored write may lay a block in.
    pub space_cells: usize,
    /// Authored `space` lines the signal model covers, those it excludes for
    /// a stated reason (a block no signal rule reads, a cell relative to the
    /// executor), and those shipped.
    pub space_lines: (usize, usize, usize),
    /// Lethal volumes the content deals.
    pub hazards: usize,
    /// Cells the closure derives (spec-0148 §6.2, §5.1): a fluid's flow, a
    /// block's fall, a block's break, a block a member places.
    pub derived: [usize; 4],
    /// What the three facts' bodies made count (spec-0148 §8.4), from
    /// [`super::content::three_facts`].
    pub made: super::content::ThreeFacts,
    /// What the entry atoms bound (spec-0148 §7), from
    /// [`crate::compiler::entry::counts`].
    pub entries: crate::compiler::entry::Counts,
}

impl Binding {
    fn count(&self, f: impl Fn(&Row) -> bool) -> usize {
        self.rows.iter().filter(|r| f(r)).count()
    }

    fn read_of(&self, fact: WriteClass) -> usize {
        self.count(|r| r.standing == Standing::Read && r.fact == fact)
    }

    /// The distinct forced roots the read rows are dated at.
    fn roots(&self) -> usize {
        self.rows
            .iter()
            .flat_map(|r| r.dated.iter().map(|(at, _)| at.as_str()))
            .collect::<BTreeSet<_>>()
            .len()
    }

    /// **The binding line** (spec-0148 §13), zeroes included.
    pub fn line(&self) -> String {
        let t = tables();
        let read = self.count(|r| r.standing == Standing::Read);
        let bounded = self.count(|r| r.standing == Standing::Bounded);
        let uncertain = self.count(|r| r.standing == Standing::Bounded && r.uncertain);
        let in_frames = self.count(|r| r.standing == Standing::Bounded && !r.uncertain);
        format!(
            "world-write binding: {} write clause(s) in {} function(s) — {read} read ({} space, \
             {} bodies, {} holdings, {} harm), {bounded} bounded ({uncertain} uncertain, \
             {in_frames} in {} declared frame(s), all unproven), {} unreached; dated: {} at {} \
             forced root(s); space: {} event(s) entered, {} cell(s) laid, {} of {} shipped space \
             line(s) covered ({} excluded by reason); frames derived: {} fluid, {} fall, {} break, {} \
             placed by a member cell(s); entries: {} atom(s) ({} use, {} touch, {} shot), {} block \
             clause(s) opaque; \
             bodies made: {} ({} still, {} falls, {} self; {} solid, {} fights, {} strikes); \
             hazards dealt by content: {}; tables: forms {}/{} clause ends read, behaviour sets {}/{}, \
             self {}/{}, kept {}/{}, bodies {}/{}",
            self.rows.len(),
            self.functions,
            self.read_of(WriteClass::Space),
            self.read_of(WriteClass::Bodies),
            self.read_of(WriteClass::Holdings),
            self.read_of(WriteClass::Harm),
            self.frames,
            self.count(|r| r.standing == Standing::Unreached),
            self.count(|r| !r.dated.is_empty()),
            self.roots(),
            self.space_events,
            self.space_cells,
            self.space_lines.0,
            self.space_lines.2,
            self.space_lines.1,
            self.derived[0],
            self.derived[1],
            self.derived[2],
            self.derived[3],
            self.entries.atoms,
            self.entries.by_use,
            self.entries.by_touch,
            self.entries.by_shot,
            self.entries.opaque,
            self.made.made_still + self.made.made_falls + self.made.made_self,
            self.made.made_still,
            self.made.made_falls,
            self.made.made_self,
            self.made.made_solid,
            self.made.made_fights,
            self.made.made_strikes,
            self.hazards,
            t.forms.0,
            t.forms.1,
            t.sets.0,
            t.sets.1,
            t.selfs.0,
            t.selfs.1,
            t.kept.0,
            t.kept.1,
            t.bodies.0,
            t.bodies.1,
        )
    }

    /// **`validation/world-writes.json`**: the line, every count, every row
    /// and every frame.
    pub fn to_json(&self) -> Value {
        let t = tables();
        let by_fact = |s: Standing| -> Value {
            let m: BTreeMap<&str, usize> = [
                WriteClass::Space,
                WriteClass::Bodies,
                WriteClass::Holdings,
                WriteClass::Harm,
            ]
            .iter()
            .map(|f| (f.word(), self.count(|r| r.standing == s && r.fact == *f)))
            .collect();
            json!(m)
        };
        let uncertain = self.count(|r| r.standing == Standing::Bounded && r.uncertain);
        json!({
            "line": self.line(),
            "clauses": self.rows.len(),
            "functions": self.functions,
            "read": by_fact(Standing::Read),
            "bounded": {
                "by_fact": by_fact(Standing::Bounded),
                "uncertain": uncertain,
                "in_frames": self.count(|r| r.standing == Standing::Bounded && !r.uncertain),
                "frames": self.frames,
            },
            "unreached": self.count(|r| r.standing == Standing::Unreached),
            "dated": { "clauses": self.count(|r| !r.dated.is_empty()), "roots": self.roots() },
            "space": {
                "events": self.space_events,
                "cells": self.space_cells,
                "lines_covered": self.space_lines.0,
                "lines_excluded": self.space_lines.1,
                "lines_shipped": self.space_lines.2,
            },
            "frames_derived": {
                "fluid": self.derived[0],
                "fall": self.derived[1],
                "break": self.derived[2],
                "placed": self.derived[3],
            },
            "entries": {
                "atoms": self.entries.atoms,
                "use": self.entries.by_use,
                "touch": self.entries.by_touch,
                "shot": self.entries.by_shot,
                "opaque": self.entries.opaque,
            },
            "bodies_made": {
                "made": self.made.made_still + self.made.made_falls + self.made.made_self,
                "still": self.made.made_still,
                "falls": self.made.made_falls,
                "self": self.made.made_self,
                "solid": self.made.made_solid,
                "fights": self.made.made_fights,
                "strikes": self.made.made_strikes,
            },
            "hazards_dealt_by_content": self.hazards,
            "tables": {
                "forms": { "read": t.forms.0, "clause_ends": t.forms.1 },
                "behaviour": {
                    "sets": { "read": t.sets.0, "found": t.sets.1 },
                    "self": { "read": t.selfs.0, "found": t.selfs.1 },
                    "kept": { "read": t.kept.0, "readers": t.kept.1 },
                },
                "bodies": { "read": t.bodies.0, "types": t.bodies.1 },
            },
            "rows": self.rows.iter().map(Row::to_json).collect::<Vec<_>>(),
            "frames": self.frame_rows,
        })
    }
}

/// **One declared frame's row** (spec-0148 §13): its entry, function, boxes,
/// blocks and covered lines, standing `unproven`, with the SHA-256 of its
/// canonical form.
fn frame_json(f: &super::space::DeclaredFrame) -> Value {
    let body = json!({
        "index": f.index,
        "function": f.function,
        "file": f.file,
        "boxes": f.boxes.iter().map(|(a, b)| json!([a, b])).collect::<Vec<_>>(),
        "blocks": f.blocks,
        "lines": f.lines.iter().map(|(n, ..)| *n).collect::<Vec<_>>(),
        "standing": "unproven",
    });
    let mut v = body.clone();
    v["sha256"] = json!(canonical_sha256(&body));
    v
}

/// The counts of the tables the reading rests on, each read over found.
struct Tables {
    forms: (usize, usize),
    sets: (usize, usize),
    selfs: (usize, usize),
    kept: (usize, usize),
    bodies: (usize, usize),
}

fn tables() -> Tables {
    use delvewright_dsl::blockshape::{
        InputSets, Kept, block_kept, block_self, block_set_by, block_sets, redstone_reader,
    };
    let census = FormTable::pinned().census(
        CommandTree::pinned(),
        crate::compiler::writes::WriteTable::pinned(),
    );
    let (mut sets, mut selfs, mut kept) = ((0, 0), (0, 0), (0, 0));
    for id in delvewright_dsl::blocks::BlockRegistry::v1_21_11().ids() {
        let set_by = block_set_by(id);
        let inputs: Vec<_> = set_by.inputs().collect();
        if !inputs.is_empty() {
            sets.1 += 1;
            if inputs
                .iter()
                .all(|i| block_sets(id, *i) != InputSets::Unread)
            {
                sets.0 += 1;
            }
        }
        let me = block_self(id);
        if !me.rests() {
            selfs.1 += 1;
            if !me.unread {
                selfs.0 += 1;
            }
        }
        if redstone_reader(id) {
            kept.1 += 1;
            if block_kept(id) != Kept::Unread {
                kept.0 += 1;
            }
        }
    }
    let bodies = crate::compiler::bodyclass::body_class_ids()
        .filter(|id| crate::compiler::bodyclass::body_class(id).is_read())
        .count();
    Tables {
        forms: (census.read_count(), census.clause_ends.len()),
        sets,
        selfs,
        kept,
        bodies: (bodies, crate::compiler::bodyclass::body_class_row_count()),
    }
}

/// **The binding of a build** (spec-0148 §13): a row per read write of Space
/// the account holds, dated by the `run` firings of `plan`'s exported path,
/// and the counts `coverage` measured of the authored `space` lines.
pub fn binding(
    plan: &Plan,
    account: &Account,
    coverage: Option<&EmittedCoverage>,
    three: &super::content::ThreeFacts,
) -> Binding {
    let mut rows = Vec::new();
    for w in &account.writes {
        let mut dated = Vec::new();
        let mut why: Option<String> = None;
        for f in &plan.run_firings {
            for (hit, d) in account.under_run(&f.function, &f.at, f.certain) {
                if !std::ptr::eq(hit, w) {
                    continue;
                }
                if d == Dated::Certain && f.forced {
                    dated.push((f.at.clone(), f.fire_step));
                } else if why.is_none() {
                    why = Some(match d {
                        Dated::Uncertain => format!(
                            "uncertain: {}",
                            account
                                .certainty
                                .why_uncertain(&w.function, w.line)
                                .unwrap_or_default()
                        ),
                        _ if !w.sure => format!("a `{}` may keep what a cell held", w.form.word()),
                        _ if !f.certain => format!(
                            "the `run` at `{}` runs once for each one it addresses",
                            f.at
                        ),
                        _ => format!("{}, which the party may skip", f.blame),
                    });
                }
            }
        }
        let standing = if account.unreached(w) {
            Standing::Unreached
        } else if !dated.is_empty() {
            Standing::Read
        } else {
            Standing::Bounded
        };
        let uncertain = standing == Standing::Bounded;
        rows.push(Row {
            file: w.file.clone(),
            line: w.line,
            fact: WriteClass::Space,
            form: w.form.word().to_string(),
            target: w.target.word().to_string(),
            standing,
            reason: match standing {
                Standing::Read => None,
                Standing::Unreached => Some("nothing reaches its function".to_string()),
                Standing::Bounded => Some(why.unwrap_or_else(|| {
                    "in a function no `run` reaches, entered by an advancement or an enchantment"
                        .to_string()
                })),
            },
            dated,
            uncertain,
        });
    }
    // spec-0148 §8–§10: a row per clause of bodies, holdings or harm, dated
    // by the same `run` firings and the one certainty reading
    // ([`super::certainty::Certainty::dated_under`]).
    for c in &three.clauses {
        let cert = &account.certainty;
        let unreached = matches!(
            cert.when(&c.function, c.line),
            super::certainty::When::Unreached
        );
        let mut dated = Vec::new();
        let mut why: Option<String> = None;
        for f in &plan.run_firings {
            if !cert.dated_under(&c.function, c.line, &f.at) {
                continue;
            }
            if f.certain && f.forced {
                dated.push((f.at.clone(), f.fire_step));
            } else if why.is_none() {
                why = Some(if f.certain {
                    format!("{}, which the party may skip", f.blame)
                } else {
                    format!(
                        "the `run` at `{}` runs once for each one it addresses",
                        f.at
                    )
                });
            }
        }
        let standing = if unreached {
            Standing::Unreached
        } else if !dated.is_empty() {
            Standing::Read
        } else {
            Standing::Bounded
        };
        rows.push(Row {
            file: c.file.clone(),
            line: c.line,
            fact: c.fact,
            form: c.form.to_string(),
            target: c.target.to_string(),
            standing,
            reason: match standing {
                Standing::Read => None,
                Standing::Unreached => Some("nothing reaches its function".to_string()),
                Standing::Bounded => Some(why.unwrap_or_else(|| {
                    format!(
                        "uncertain: {}",
                        cert.why_uncertain(&c.function, c.line).unwrap_or_default()
                    )
                })),
            },
            dated,
            uncertain: standing == Standing::Bounded,
        });
    }
    // spec-0148 §5.2: a row per clause a declared frame covers, bounded in
    // it and unproven.
    for f in &account.declared {
        for (n, _, form, kind) in &f.lines {
            let unreached = matches!(
                account.certainty.when(&f.function, *n),
                super::certainty::When::Unreached
            );
            rows.push(Row {
                file: f.file.clone(),
                line: *n,
                fact: WriteClass::Space,
                form: form.word().to_string(),
                target: kind.word().to_string(),
                standing: if unreached {
                    Standing::Unreached
                } else {
                    Standing::Bounded
                },
                reason: Some(if unreached {
                    "nothing reaches its function".to_string()
                } else {
                    format!("in the frame `frames[{}]`, unproven", f.index)
                }),
                dated: Vec::new(),
                uncertain: false,
            });
        }
    }
    rows.sort_by(|a, b| (a.file.as_str(), a.line).cmp(&(b.file.as_str(), b.line)));
    let (events, _) = crate::compiler::plan::authored_events(
        &plan.run_firings,
        account,
        &super::space::known_regions(plan),
    );
    let cells: BTreeSet<[i32; 3]> = account
        .writes
        .iter()
        .flat_map(|w| {
            w.writes
                .iter()
                .filter(|(_, _, b)| b.is_some())
                .flat_map(|((a, b), _, _)| {
                    let lo = [0, 1, 2].map(|i| a[i].min(b[i]));
                    let hi = [0, 1, 2].map(|i| a[i].max(b[i]));
                    crate::compiler::assembled::region_cells(lo, hi).collect::<Vec<_>>()
                })
        })
        .collect();
    Binding {
        rows,
        functions: account.functions,
        frames: account.declared.len(),
        frame_rows: account.declared.iter().map(frame_json).collect(),
        space_events: events.len(),
        space_cells: cells.len(),
        space_lines: coverage.map_or((0, 0, 0), |c| {
            (
                c.authored_covered,
                c.authored_excluded,
                c.authored_space_lines,
            )
        }),
        hazards: plan
            .campaign
            .quests
            .content
            .lethal_volumes
            .iter()
            .filter(|v| v.dealt_by == delvewright_dsl::DealtBy::Content)
            .count(),
        derived: {
            use crate::compiler::mayhold::Behaviour;
            [
                Behaviour::Flows,
                Behaviour::Falls,
                Behaviour::Breaks,
                Behaviour::Placed,
            ]
            .map(|b| plan.frames.cells(b))
        },
        made: three.clone(),
        entries: crate::compiler::entry::Counts::default(),
    }
}
