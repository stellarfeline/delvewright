//! **A premise, named and counted** (spec-0147 §6 to §9): each play's hash,
//! `validation/plays.json`, the build's half of the `play binding:` line, the
//! `premises:` line, and the `play` step of every exported path.
//!
//! The record is written after the campaign's `content/` has shipped, because
//! the premise's `content` member is the SHA-256 of what shipped
//! (`validation/content.json`'s pairs). The exported paths were laid out with
//! a slot in front of each `when` step a play is performed for
//! ([`crate::compiler::plan::Exported::Play`]); [`fill`] writes the step into
//! it.
//!
//! Determinism (ADR-0006): every collection is a `Vec` in declaration or path
//! order or a `BTreeMap`; the hash is over the canonical form
//! ([`delvewright_dsl::canonical`]).

use std::collections::{BTreeMap, BTreeSet};

use delvewright_dsl::{Campaign, Play};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{Binding, Performance, YieldStanding, yield_standing};
use crate::compiler::flow::{Owed, PlaySupply};
use crate::compiler::plan::{self, Plan};

/// Where the record is written.
pub const LEDGER: &str = "validation/plays.json";

/// The key a slot left in an exported path carries until [`fill`] writes it.
pub const SLOT: &str = "play_slot";

/// The key of a play's step that names what the steps in front of it start
/// and may still run: `[{step, ticks}]`, `step` an exported index, `ticks`
/// counted from its end ([`crate::compiler::plan::run_out`]).
pub const RUNS_OUT: &str = "runs_out";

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

/// **The `content` member of a premise** (spec-0147 §7): the SHA-256 of the
/// list, in path order, of every file under `content/` with the SHA-256 of
/// its shipped bytes — the pairs `validation/content.json` holds.
pub fn content_member(content_ledger: &Value) -> String {
    let pairs: Vec<Value> = content_ledger["rows"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|r| json!([r["file"], r["shipped_sha256"]]))
        .collect();
    canonical_sha(&Value::Array(pairs))
}

/// The `stands` member: per step of the performance, its stance, its target
/// and the block of every cell the two occupy.
fn stands(p: &Performance) -> Value {
    Value::Array(
        p.steps
            .iter()
            .map(|r| {
                json!({
                    "stand": r.stand,
                    "target": r.target.as_ref().map(super::Aimed::to_json),
                    "cells": r.cells.iter().map(|(c, b)| json!([c, b])).collect::<Vec<_>>(),
                })
            })
            .collect(),
    )
}

/// **A premise's hash** (spec-0147 §7): the SHA-256 of the canonical form of
/// `{play, conditions, content, stands}` — the play as the document holds
/// it, the declaration of every condition its `given` and its `then` name,
/// the shipped content's hash, and the `stands` of `first` (the first
/// performance on the critical path, else on the first story world's path
/// that performs it; none when no path does).
pub fn premise(c: &Campaign, p: &Play, content: &str, first: Option<&Performance>) -> String {
    let mut ids: BTreeSet<&str> = BTreeSet::new();
    ids.insert(p.then.condition.as_str());
    if let Some(g) = &p.given {
        ids.extend(
            g.gate()
                .written()
                .requires_conditions
                .iter()
                .map(|i| i.as_str()),
        );
    }
    let conditions: BTreeMap<&str, Value> = ids
        .into_iter()
        .filter_map(|id| {
            c.quests
                .content
                .conditions
                .iter()
                .find(|d| d.id.as_str() == id)
                .map(|d| (id, serde_json::to_value(d).expect("a condition serializes")))
        })
        .collect();
    canonical_sha(&json!({
        "play": serde_json::to_value(p).expect("a play serializes"),
        "conditions": conditions,
        "content": content,
        "stands": first.map_or(Value::Null, stands),
    }))
}

/// The first performance of play `id` the hash reads: on the critical path,
/// else on the first story world's path that performs it.
fn first_of<'p>(perfs: &'p [Performance], id: &str) -> Option<&'p Performance> {
    perfs
        .iter()
        .filter(|p| p.play == id)
        .min_by_key(|p| (p.path != "critical-path", world_index(&p.path), p.at))
}

/// A story world's index from its slug (`world-<k>`); the critical path's 0.
fn world_index(slug: &str) -> usize {
    slug.strip_prefix("world-")
        .and_then(|k| k.parse().ok())
        .unwrap_or(0)
}

/// What rests on play `p`: every objective and trigger that reads the
/// condition it leaves true, by id.
fn rests_on(c: &Campaign, p: &Play) -> Vec<String> {
    let cond = &p.then.condition;
    let q = &c.quests.content;
    q.quests
        .iter()
        .flat_map(|q| &q.objectives)
        .filter(|o| o.when_condition() == Some(cond))
        .map(|o| o.id().as_str().to_string())
        .chain(
            q.triggers
                .iter()
                .filter(|t| t.on.when_condition() == Some(cond))
                .map(|t| t.id.as_str().to_string()),
        )
        .collect()
}

/// **What the build proved of the plays** (spec-0147 §8), the counts that
/// need the world, beside [`Binding`]'s.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Built {
    /// The counts that need no world.
    pub binding: Binding,
    /// Performances proven.
    pub performances: usize,
    /// Paths that perform a play.
    pub paths: usize,
    /// Legs proven.
    pub legs: usize,
    /// Clicks proven.
    pub clicks: usize,
    /// Items in supply, by source.
    pub items: BTreeMap<&'static str, usize>,
    /// Windows opened.
    pub windows: usize,
}

impl Built {
    /// The counts of `perfs` and `supplies` over `c`.
    pub fn of(c: &Campaign, perfs: &[Performance], supplies: &[(String, PlaySupply)]) -> Built {
        let mut items: BTreeMap<&'static str, usize> =
            ["kit", "collect", "drop", "give-item", "yields"]
                .into_iter()
                .map(|k| (k, 0))
                .collect();
        for (_, s) in supplies {
            for i in &s.items {
                *items.entry(i.source).or_default() += 1;
            }
        }
        Built {
            binding: Binding::of(c),
            performances: perfs.len(),
            paths: perfs
                .iter()
                .map(|p| p.path.as_str())
                .collect::<BTreeSet<_>>()
                .len(),
            legs: perfs.iter().map(|p| p.legs).sum(),
            clicks: perfs.iter().map(|p| p.clicks).sum(),
            items,
            windows: perfs.iter().map(|p| p.windows).sum(),
        }
    }

    /// **The `play binding:` line `delvec build` prints**, zeroes included.
    pub fn line(&self) -> String {
        let b = &self.binding;
        let n = |k: YieldStanding| b.yields.get(&k).copied().unwrap_or(0);
        let kinds: Vec<String> = b
            .steps
            .iter()
            .map(|(k, v)| format!("{} {v}", k.tag()))
            .collect();
        let sources: Vec<String> = self.items.iter().map(|(k, v)| format!("{k} {v}")).collect();
        format!(
            "play binding: {} play(s) — {} step(s) ({}), {} granted; performed at {} site(s) on \
             {} path(s); {} leg(s) proven, {} click(s) proven, {} item(s) in supply ({}), {} \
             window(s) opened; yields: {} read, {} stated, {} applied; {} condition(s) stated",
            b.plays,
            b.steps.values().sum::<usize>(),
            kinds.join(", "),
            b.granted,
            self.performances,
            self.paths,
            self.legs,
            self.clicks,
            self.items.values().sum::<usize>(),
            sources.join(", "),
            self.windows,
            n(YieldStanding::Read),
            n(YieldStanding::Stated),
            n(YieldStanding::Applied),
            b.stated,
        )
    }
}

/// **The `play leaves:` line `delvec build` prints**: the presses the plays
/// make on a door, a trapdoor or a fence gate a hand opens, and every walk of a
/// play that goes through a leaf the play itself presses, because no way round
/// it reaches the step — each such walk opens the leaf once more than the play
/// states. Zeroes included.
pub fn leaves_line(perfs: &[Performance]) -> String {
    let presses = perfs
        .iter()
        .flat_map(|p| &p.steps)
        .filter(|r| r.leaf.is_some())
        .count();
    let pressing = perfs
        .iter()
        .filter(|p| p.steps.iter().any(|r| r.leaf.is_some()))
        .count();
    let through: Vec<String> = perfs
        .iter()
        .flat_map(|p| {
            p.steps.iter().enumerate().flat_map(move |(j, r)| {
                r.opens.iter().map(move |c| {
                    format!(
                        "step {j} of `{}` on `{}` is reached only through the leaf at {c:?}, \
                         which the walk opens",
                        p.play, p.path
                    )
                })
            })
        })
        .collect();
    format!(
        "play leaves: {presses} press(es) on a door, trapdoor or fence gate a hand opens, in \
         {pressing} of {} performance(s); {} walk(s) of a play open a leaf the play presses{}",
        perfs.len(),
        through.len(),
        if through.is_empty() {
            String::new()
        } else {
            format!(" — {}", through.join("; "))
        }
    )
}

/// One performance's row in the record.
fn performance_json(c: &Campaign, p: &Performance, supply: Option<&PlaySupply>) -> Value {
    let play = c
        .quests
        .content
        .plays
        .iter()
        .find(|x| x.id.as_str() == p.play);
    json!({
        "path": p.path,
        "position": p.at,
        "for": owed_json(&p.owed),
        "transport": p.transport,
        "steps": p.steps.iter().enumerate().map(|(j, r)| {
            let mut v = json!({
                "do": play.and_then(|x| x.steps.get(j)).map(|s| s.kind.tag()),
                "stand": r.stand,
                "target": r.target.as_ref().map(super::Aimed::to_json),
            });
            if let (Some(w), Some(o)) = (&r.window, v.as_object_mut()) {
                o.insert("window".to_string(), json!(w));
            }
            if let (Some(open), Some(o)) = (r.leaf, v.as_object_mut()) {
                o.insert("open".to_string(), json!(open));
            }
            if let (false, Some(o)) = (r.opens.is_empty(), v.as_object_mut()) {
                o.insert("opens".to_string(), json!(r.opens));
            }
            v
        }).collect::<Vec<_>>(),
        "items": supply.map(|s| s.items.iter().map(|i| json!({
            "step": i.step,
            "field": i.field,
            "item": i.item,
            "source": i.source,
            "from": i.from,
        })).collect::<Vec<_>>()).unwrap_or_default(),
        "legs": p.legs,
        "clicks": p.clicks,
        "windows": p.windows,
    })
}

/// What a play is for, as the export and the record name it.
fn owed_json(o: &Owed) -> Value {
    match o {
        Owed::Objective(id) => json!({ "objective": id }),
        Owed::Trigger(id) => json!({ "trigger": id }),
    }
}

/// **`validation/plays.json`** (spec-0147 §8) and each play's premise hash,
/// by id. `supplies` pairs each path's slug with a play's supply there, in
/// the order of `perfs` on that path.
pub fn ledger(
    c: &Campaign,
    built: &Built,
    perfs: &[Performance],
    supplies: &[(String, PlaySupply)],
    content: &str,
) -> (Value, BTreeMap<String, String>) {
    let mut hashes = BTreeMap::new();
    let mut rows = Vec::new();
    for p in &c.quests.content.plays {
        let id = p.id.as_str();
        let hash = premise(c, p, content, first_of(perfs, id));
        hashes.insert(id.to_string(), hash.clone());
        let mut used: BTreeSet<usize> = BTreeSet::new();
        let performances: Vec<Value> = perfs
            .iter()
            .filter(|x| x.play == id)
            .map(|x| {
                let s = supplies
                    .iter()
                    .enumerate()
                    .find(|(k, (slug, s))| *slug == x.path && s.play == id && !used.contains(k))
                    .map(|(k, (_, s))| {
                        used.insert(k);
                        s
                    });
                performance_json(c, x, s)
            })
            .collect();
        let steps: Vec<Value> = p
            .steps
            .iter()
            .map(|s| {
                let mut v = json!({ "do": s.kind.tag(), "granted": s.granted });
                if let (Some(st), Some(o)) = (yield_standing(c, s), v.as_object_mut()) {
                    o.insert("yields".to_string(), json!(st.word()));
                }
                v
            })
            .collect();
        let mut row = json!({
            "id": id,
            "premise": hash,
            "rests_on": rests_on(c, p),
            "performances": performances,
            "steps": steps,
        });
        let sha = canonical_sha(&row);
        row["sha256"] = json!(sha);
        rows.push(row);
    }
    let stated = rows.len();
    let doc = json!({
        "stated": stated,
        "counts": {
            "performances": built.performances,
            "paths": built.paths,
            "legs": built.legs,
            "clicks": built.clicks,
            "items": built.items,
            "windows": built.windows,
            "granted": built.binding.granted,
        },
        "plays": rows,
    });
    (doc, hashes)
}

/// **The `perform` step of an exported path for one performance of a play**
/// (spec-0150 §3, §4): the play, its hash and what it is for; its `given` as
/// scoreboard terms; each step as the input the performer makes, every
/// stance, target, point and stack resolved; and the `then` as the one
/// oracle the play passes on — the term the engine keeps the condition by,
/// within `within` ticks. Nothing grants the play: it has no `grant` and no
/// `transport`.
pub fn step_json(plan: &Plan, p: &Performance, hash: &str) -> Value {
    use crate::compiler::plan::perform::{BodyAt, Input, Of, Perform, term_json};
    let c = plan.campaign;
    let play = c
        .quests
        .content
        .plays
        .iter()
        .find(|x| x.id.as_str() == p.play)
        .expect("a performed play is declared");
    let given: Vec<Value> = play
        .given
        .as_ref()
        .map(|g| plan::gate_terms_of(c, g.gate()))
        .unwrap_or_default()
        .iter()
        .map(term_json)
        .collect();
    let thousandth = |v: [i64; 3]| v.map(|x| x as f64 / 1000.0);
    let steps: Vec<Input> = play
        .steps
        .iter()
        .zip(&p.steps)
        .map(|(s, r)| {
            let mut i = Input::of(r.made_as(s.kind).tag());
            i.granted = s.granted;
            i.stand = r.stand;
            i.target = r.target.as_ref().map(|t| match (t, &r.body) {
                (super::Aimed::Body(sel), Some((kind, lo, hi))) => BodyAt {
                    selector: sel.clone(),
                    kind: kind.clone(),
                    bx: crate::compiler::nav::BodyBox {
                        lo: thousandth(*lo),
                        hi: thousandth(*hi),
                    },
                }
                .to_json(),
                _ => {
                    let mut v = t.to_json();
                    if !r.outline.is_empty() {
                        v["outline"] = Value::Array(
                            r.outline
                                .iter()
                                .map(|(lo, hi)| json!({ "lo": thousandth(*lo), "hi": thousandth(*hi) }))
                                .collect(),
                        );
                    }
                    if let Some(open) = r.leaf {
                        v["open"] = json!(open);
                    }
                    v
                }
            });
            i.opens = r.opens.clone();
            if let Some(item) = s.item.as_deref().or(s.with.as_deref()) {
                i = i.with_item(item);
            }
            i.ticks = s.hold_for.or(s.ticks);
            i.aboard = r.aboard.clone();
            i.held = s.held;
            i.answer = s.confirm.as_ref().zip(s.says).map(|(x, says)| {
                let commands = crate::compiler::emit::confirm_answers(plan, x.as_str(), says)
                    .into_iter()
                    .map(|(_, command)| format!("/{command}"))
                    .collect();
                (x.as_str().to_string(), says.word(), commands)
            });
            i.all = s.all;
            i.yields = s.yields.as_ref().map(|y| {
                json!({
                    "item": delvewright_dsl::ns_item(&y.item),
                    "count": y.count,
                    "give": crate::compiler::trial::pack::give_arg(y),
                })
            });
            // An eye inside a body's box picks it where it aims: the proven
            // aim is the point.
            if r.lands.is_none() {
                i.aim = r.aim.map(thousandth);
            }
            if let Some((point, face)) = r.lands {
                i.aim = Some(thousandth(point));
                if matches!(
                    r.target,
                    Some(super::Aimed::Cell(_) | super::Aimed::Area { .. })
                ) && s.kind != delvewright_dsl::StepKind::Look
                {
                    i.face = Some(face);
                }
            }
            if !r.medium.is_empty() {
                i.medium = Some(r.medium.clone());
                i.rate = plan
                    .vehicles
                    .iter()
                    .find(|v| Some(&v.id) == r.aboard.as_ref())
                    .map(|v| v.rate());
            }
            if s.kind == delvewright_dsl::StepKind::Mount {
                let v = plan
                    .vehicles
                    .iter()
                    .find(|v| Some(&v.id) == r.aboard.as_ref() && v.body == 0);
                i.vehicle_kind = v.map(|v| v.kind.token());
                i.body = v.map(|v| v.body_cells().into_iter().collect());
            }
            i
        })
        .collect();
    let then = plan::condition_term(c, play.then.condition.as_str());
    let mut perform = Perform {
        of: Of::Play {
            play: p.play.clone(),
            premise: hash.to_string(),
            owed: owed_json(&p.owed),
        },
        given,
        steps,
        passes: vec![json!({ "holds": [term_json(&then)], "within": play.within })],
        tries: 1,
    };
    perform.fill_facing_only();
    perform.to_json()
}

/// **Fill every play slot of an exported path** (`path`, the parsed file):
/// the slot at walked step `at` gets `rows[at]`, keeping the `pursuers` and
/// the [`RUNS_OUT`] the layout gave it. `Err` names a slot no performance fills, or a performance
/// no slot takes — either is the path builder's fault.
pub fn fill(path: &mut Value, rows: &BTreeMap<usize, Value>) -> Result<usize, String> {
    let mut filled = 0;
    let mut seen: BTreeSet<usize> = BTreeSet::new();
    for step in path["steps"].as_array_mut().into_iter().flatten() {
        let Some(at) = step.get(SLOT).and_then(Value::as_u64) else {
            continue;
        };
        let at = usize::try_from(at).unwrap_or(usize::MAX);
        let Some(row) = rows.get(&at) else {
            return Err(format!(
                "the path lays a `play` step in front of walked step {at}, and no play is \
                 performed there"
            ));
        };
        let pursuers = step.get("pursuers").cloned().unwrap_or_else(|| json!([]));
        let mut v = row.clone();
        v["pursuers"] = pursuers;
        if let Some(started) = step.get(RUNS_OUT) {
            v[RUNS_OUT] = started.clone();
        }
        *step = v;
        seen.insert(at);
        filled += 1;
    }
    if let Some(at) = rows.keys().find(|k| !seen.contains(k)) {
        return Err(format!(
            "a play is performed in front of walked step {at}, and the path lays no `play` step \
             there"
        ));
    }
    Ok(filled)
}
