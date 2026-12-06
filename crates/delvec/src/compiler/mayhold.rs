//! **What a cell may hold** (spec-0146 §4, spec-0148 §4.2): every block a
//! runtime write may lay, in every cell it may lay it, beside the block the
//! world holds as placed. The one account of the cell: the signal rule
//! (`compiler::signal`), the sculk proofs (`compiler::sculk`), the dispenser's
//! mouth (`compiler::dispense`) and the light fixtures read it, and every
//! source of a write enters it here.
//!
//! A cell a runtime write may lay a block in — a `fill-region`, a `set-block`,
//! a `close-gate`, a timed gate, a laid way, a shortcut seal, a line of the
//! campaign's own content (spec-0148 §4.2), a frame (§5) — can hold its
//! as-placed block or any block any write lays there ([`possible`]). A proof
//! that reads it judges every one of them at once: that is every configuration
//! the derived-world sequence passes through and every order of its unforced
//! writes besides, so it can only refuse more.

use std::collections::{BTreeMap, BTreeSet};

use crate::compiler::blockstate::BlockMap;
use crate::compiler::check::{FactId, Reads, Stored};
use crate::compiler::plan::Plan;

/// One runtime write a cell may receive: the inclusive box, the block it lays,
/// and what to call it in a message.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct Write {
    /// The inclusive world box (any corner order).
    pub region: ([i32; 3], [i32; 3]),
    /// The block the write lays.
    pub block: String,
    /// The write, in words: the verb and its document path.
    pub label: String,
}

impl Write {
    pub(crate) fn contains(&self, c: [i32; 3]) -> bool {
        let (a, b) = self.region;
        (0..3).all(|i| a[i].min(b[i]) <= c[i] && c[i] <= a[i].max(b[i]))
    }

    pub(crate) fn cells(&self) -> impl Iterator<Item = [i32; 3]> {
        let (a, b) = self.region;
        let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
        let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
        crate::compiler::assembled::region_cells(lo, hi)
    }
}

/// **Every block a runtime write may lay, and where** — every effect that lays
/// a block, at every root and depth, read through the one resolution the
/// region model takes ([`crate::compiler::plan::effect_writes`]: a
/// `fill-region`, a `set-block`, a `close-gate`, a laid way), every laid write
/// the region model carries (a shortcut seal, a prop), and both phases of every
/// timed gate. Sorted and deduplicated (ADR-0006). Clears lay air, which no
/// rule here reads, so they are not carried.
pub fn runtime_writes(plan: &Plan) -> Vec<Write> {
    let mut out: BTreeSet<Write> = BTreeSet::new();
    each_write(plan, &mut |w| {
        if let Some(block) = w.block {
            out.insert(Write {
                region: w.region,
                block: block.to_string(),
                label: (w.label)(),
            });
        }
    });
    out.into_iter().collect()
}

/// **Every runtime write that may reach `c`, a clear and a derived frame
/// included** (spec-0148 §7.1): each in words, sorted and deduplicated. What
/// an entry atom asks of the account: a cell anything may write — the engine,
/// the content, a declared frame, a fluid that may flow into it, a block that
/// may fall onto it — is no cell a condition can read a member's act off.
pub fn writers_of(plan: &Plan, c: [i32; 3]) -> Vec<String> {
    let mut out: BTreeSet<String> = BTreeSet::new();
    each_write(plan, &mut |w| {
        let (a, b) = w.region;
        if (0..3).all(|i| a[i].min(b[i]) <= c[i] && c[i] <= a[i].max(b[i])) {
            let words = (w.label)();
            out.insert(match w.block {
                Some(b) if !words.contains("laying `") => format!("{words} (laying `{b}`)"),
                Some(_) => words,
                None => format!("{words} (clearing it)"),
            });
        }
    });
    out.into_iter().collect()
}

/// **Every cell a runtime write may empty**, as a write of air: every
/// effect that clears or unseals a box, every clear the region model
/// carries, and every line of the campaign's own content that lays air —
/// what the closure ([`close`]) reads a cell's block may be gone by.
pub fn runtime_clears(plan: &Plan) -> Vec<Write> {
    let mut out: BTreeSet<Write> = BTreeSet::new();
    each_write(plan, &mut |w| {
        if w.clears {
            out.insert(Write {
                region: w.region,
                block: AIR.to_string(),
                label: (w.label)(),
            });
        }
    });
    out.into_iter().collect()
}

/// One runtime write as [`each_write`] hands it: its box, the block it lays
/// (`None` where it lays none), whether it empties its box, and its words,
/// made only when asked.
struct Seen<'a> {
    region: ([i32; 3], [i32; 3]),
    block: Option<&'a str>,
    clears: bool,
    label: &'a dyn Fn() -> String,
}

/// **The one enumeration of the account's sources**: every effect that
/// writes a box, every write the region model carries (a frame among them,
/// declared or derived), every line of the content's own, and both phases of
/// every timed gate. [`runtime_writes`], [`runtime_clears`] and
/// [`writers_of`] are each a reading of it.
fn each_write(plan: &Plan, f: &mut dyn FnMut(Seen<'_>)) {
    crate::compiler::plan::for_each_gate_effect(plan.campaign, &mut |site, e| {
        for (region, _, block) in crate::compiler::plan::effect_writes(e, &plan.anchors, &plan.ways)
        {
            f(Seen {
                region,
                block: block.as_deref(),
                clears: block.is_none(),
                label: &|| format!("`{}` at `{}`", e.verb.tag(), site.path),
            });
        }
    });
    for ev in plan.region_events.iter() {
        use crate::compiler::plan::RegionWrite;
        f(Seen {
            region: ev.region,
            block: ev.block(),
            clears: matches!(ev.write, RegionWrite::Clear | RegionWrite::Unseal),
            label: &|| match ev.block() {
                Some(b) => format!(
                    "a runtime write laying `{b}` at critical-path step {}",
                    ev.fire_step
                ),
                None => format!(
                    "a runtime write clearing its box at critical-path step {}",
                    ev.fire_step
                ),
            },
        });
    }
    // spec-0148 §4.2: every block a campaign's own line may lay, read or
    // bounded, whatever its certainty — a write that may never fire may still
    // have fired.
    for w in &plan.authored.writes {
        for (region, _, block) in &w.writes {
            f(Seen {
                region: *region,
                block: block.as_deref(),
                clears: block.is_none(),
                label: &|| format!("the content line {}", w.words()),
            });
        }
    }
    // spec-0148 §5: every block a frame may lay, in every cell of it; a frame
    // that names none still reaches its cells.
    for fr in &plan.region_events.frames {
        if fr.blocks.is_empty() {
            f(Seen {
                region: fr.region,
                block: None,
                clears: false,
                label: &|| fr.label.clone(),
            });
        }
        for block in &fr.blocks {
            f(Seen {
                region: fr.region,
                block: Some(block),
                clears: false,
                label: &|| fr.label.clone(),
            });
        }
    }
    for g in &plan.timed_gates {
        f(Seen {
            region: g.gate_region,
            block: Some(&g.gate_block),
            clears: false,
            label: &|| format!("timed gate `{}` closed", g.id),
        });
    }
}

/// **What the world's blocks do by themselves under every runtime write**
/// (spec-0148 §6.2): [`close`] over the world as placed, every runtime write
/// and clear ([`runtime_writes`], [`runtime_clears`]), and the blocks a
/// member may place ([`member_placed_blocks`]). The build derives it once and
/// hands it to the plan ([`Plan::with_frames`]), as the stored derivation
/// [`CLOSURE`]; this is the same derivation with no store.
pub fn closure_of(plan: &Plan, blocks: &BlockMap) -> Closure {
    let inputs = ClosureInputs::of(plan);
    (CLOSURE.derive)(&inputs.reads(blocks))
}

/// The world the closure is taken over: the judged world's blocks.
pub const JUDGED_WORLD: FactId<BlockMap> = FactId::new("judged-world");
/// Every runtime write ([`runtime_writes`]), a projection of the plan.
pub const RUNTIME_WRITES: FactId<Vec<Write>> = FactId::new("runtime-writes");
/// Every runtime clear ([`runtime_clears`]), a projection of the plan.
pub const RUNTIME_CLEARS: FactId<Vec<Write>> = FactId::new("runtime-clears");
/// The blocks a member may place ([`member_placed_blocks`]), a projection of
/// the campaign.
pub const MEMBER_PLACED: FactId<Vec<String>> = FactId::new("member-placed");
/// The writes the region model dates past world load ([`dated_causes`]), a
/// projection of the plan.
pub const DATED_CAUSES: FactId<BTreeMap<Cause, usize>> = FactId::new("dated-causes");

/// **The frames closure, a stored derivation** (spec-0152 §5): it reads the
/// judged world and four projections of the plan, each a fact of its own —
/// the runtime writes, the runtime clears, the blocks a member may place and
/// the dated causes — and a line of dialogue moves none of them.
pub static CLOSURE: Stored<Closure> = Stored {
    id: "frames-closure",
    derive: derive_closure,
};

fn derive_closure(r: &Reads<'_, '_>) -> Closure {
    let mut writes = r.get(RUNTIME_WRITES).clone();
    writes.extend(r.get(RUNTIME_CLEARS).iter().cloned());
    close_dated(
        r.get(JUDGED_WORLD),
        &writes,
        r.get(MEMBER_PLACED),
        r.get(DATED_CAUSES),
    )
}

/// **The four projections of the plan the closure reads**, each its own
/// fact ([`CLOSURE`]).
pub struct ClosureInputs {
    writes: Vec<Write>,
    clears: Vec<Write>,
    placed: Vec<String>,
    dated: BTreeMap<Cause, usize>,
}

impl ClosureInputs {
    /// The projections of `plan`.
    pub fn of(plan: &Plan) -> Self {
        ClosureInputs {
            writes: runtime_writes(plan),
            clears: runtime_clears(plan),
            placed: member_placed_blocks(plan.campaign),
            dated: dated_causes(plan),
        }
    }

    /// The facts [`CLOSURE`] reads, over the judged world `blocks`.
    pub fn reads<'f>(&'f self, blocks: &'f BlockMap) -> Reads<'f, 'f> {
        Reads::new()
            .with(JUDGED_WORLD, blocks)
            .with(RUNTIME_WRITES, &self.writes)
            .with(RUNTIME_CLEARS, &self.clears)
            .with(MEMBER_PLACED, &self.placed)
            .with(DATED_CAUSES, &self.dated)
    }
}

/// **The writes the region model dates past world load** (spec-0148 §5.1):
/// each box and block a runtime write that closes a region lays, with the
/// earliest step it fires at, where no write of the same box and block
/// stands from world load (fired at step 0, a timed gate's phase, a declared
/// frame). Only a write that closes: an opening no proof leans on is dropped
/// from the region model, so nothing there dates it.
pub fn dated_causes(plan: &Plan) -> BTreeMap<Cause, usize> {
    let mut at_load: BTreeSet<Cause> = BTreeSet::new();
    let mut later: BTreeMap<Cause, usize> = BTreeMap::new();
    for ev in plan.region_events.iter() {
        let Some(b) = ev.block() else { continue };
        if !ev.write.closes() {
            continue;
        }
        let k = (ev.region, b.to_string());
        if ev.fire_step == 0 {
            at_load.insert(k);
        } else {
            let e = later.entry(k).or_insert(ev.fire_step);
            *e = (*e).min(ev.fire_step);
        }
    }
    for g in &plan.timed_gates {
        at_load.insert((g.gate_region, g.gate_block.clone()));
    }
    for f in &plan.region_events.frames {
        for b in &f.blocks {
            at_load.insert((f.region, b.clone()));
        }
    }
    later.retain(|k, _| !at_load.contains(k));
    later
}

/// **[`close`], each derived write dated by the writes that cause it**
/// (spec-0148 §5.1): `dated` names the writes of `writes` the region model
/// dates past world load, with their step. A derived write the undated writes
/// alone derive stands from world load (`causes: None`). Any other is caused,
/// first, by each cause (a box and the block laid there) that with the
/// undated writes derives it alone, where the dated writes of every other
/// cause together do not: a flow by its own source, never by a source
/// elsewhere its step also lays. Failing that, it is caused by the dated
/// writes of each step that, with the undated ones, derives it alone, where
/// the dated writes of every other step together do not. The closure is
/// monotone in its writes, so either way it is present on a path only once
/// one of its causes has fired. A write only several steps derive together
/// stands from world load.
///
/// **The passes** (spec-0152 §5): the placed world is indexed once
/// ([`Placed::of`]) and every pass reads that index. The passes are
/// independent of one another and run side by side ([`crate::par::map`]) in
/// three waves, each wave asking only what the one before it decided: the
/// whole closure, the undated writes alone, each cause and each step with
/// them; then each set of causes' complement a derived write asks for; then
/// each set of steps' complement. The results are folded in the order of
/// their keys, so the closure is the one the sequential loop derives, at any
/// thread count.
pub(crate) fn close_dated(
    blocks: &BlockMap,
    writes: &[Write],
    items: &[String],
    dated: &BTreeMap<Cause, usize>,
) -> Closure {
    let placed = Placed::of(blocks);
    let key = |w: &Write| (w.region, w.block.clone());
    let (dated_w, undated): (Vec<Write>, Vec<Write>) = writes
        .iter()
        .cloned()
        .partition(|w| dated.contains_key(&key(w)));
    if dated_w.is_empty() {
        crate::compiler::notes::mark("closure: 1 pass");
        return close_over(blocks, &placed, writes, items, &[]);
    }
    type Id = (Behaviour, ([i32; 3], [i32; 3]), String, Option<String>);
    let id = |d: &Derived| -> Id {
        (
            d.behaviour,
            d.write.region,
            d.write.block.clone(),
            d.leaves.clone(),
        )
    };
    // The `kept` reading derives no frame, and depends on no date.
    let ids = |ws: &[Write]| -> BTreeSet<Id> {
        close_over(blocks, &placed, ws, items, &[Behaviour::Kept])
            .derived
            .iter()
            .map(id)
            .collect()
    };
    let with_undated = |ws: &mut dyn Iterator<Item = &Write>| -> Vec<Write> {
        let mut all = undated.clone();
        all.extend(ws.cloned());
        all
    };
    let mut by_cause: BTreeMap<Cause, Vec<Write>> = BTreeMap::new();
    for w in &dated_w {
        by_cause.entry(key(w)).or_default().push(w.clone());
    }
    let mut groups: BTreeMap<usize, Vec<Write>> = BTreeMap::new();
    for w in dated_w {
        groups.entry(dated[&key(&w)]).or_default().push(w);
    }

    // The first wave: the whole closure, the undated writes alone, each cause
    // alone (the writes of one box and block) and each step alone, each with
    // the undated ones.
    enum First<'a> {
        Full,
        Base,
        Cause(&'a [Write]),
        Step(&'a [Write]),
    }
    enum Got {
        Full(Closure),
        Ids(BTreeSet<Id>),
    }
    let mut first: Vec<First<'_>> = vec![First::Full, First::Base];
    first.extend(by_cause.values().map(|ws| First::Cause(ws)));
    first.extend(groups.values().map(|ws| First::Step(ws)));
    let mut got = crate::par::map(&first, |p| match p {
        First::Full => Got::Full(close_over(blocks, &placed, writes, items, &[])),
        First::Base => Got::Ids(ids(&undated)),
        First::Cause(ws) | First::Step(ws) => Got::Ids(ids(&with_undated(&mut ws.iter()))),
    })
    .into_iter();
    let ids_of = |g: Option<Got>| match g {
        Some(Got::Ids(s)) => s,
        _ => unreachable!("the first wave answers in its order"),
    };
    let Some(Got::Full(mut full)) = got.next() else {
        unreachable!("the first wave answers in its order")
    };
    let base = ids_of(got.next());
    let solo: BTreeMap<&Cause, BTreeSet<Id>> =
        by_cause.keys().map(|k| (k, ids_of(got.next()))).collect();
    let alone: BTreeMap<usize, BTreeSet<Id>> = groups
        .keys()
        .map(|step| (*step, ids_of(got.next())))
        .collect();
    let mut passes = first.len();

    // What each derived write asks, in the closure's order: the causes whose
    // writes derive it alone, and the steps whose writes do.
    let asked: Vec<(Id, Vec<Cause>, Vec<usize>)> = full
        .derived
        .iter()
        .filter(|d| d.behaviour != Behaviour::Kept)
        .map(id)
        .filter(|me| !base.contains(me))
        .map(|me| {
            let own: Vec<Cause> = solo
                .iter()
                .filter(|(_, s)| s.contains(&me))
                .map(|(k, _)| (*k).clone())
                .collect();
            let steps: Vec<usize> = alone
                .iter()
                .filter(|(_, s)| s.contains(&me))
                .map(|(step, _)| *step)
                .collect();
            (me, own, steps)
        })
        .collect();

    // The second wave: the complement of every set of causes a derived write
    // is derived by alone — the undated writes and every other cause's.
    let own_sets: Vec<Vec<Cause>> = asked
        .iter()
        .filter(|(_, own, _)| !own.is_empty())
        .map(|(_, own, _)| own.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let without_causes: BTreeMap<Vec<Cause>, BTreeSet<Id>> = own_sets
        .iter()
        .cloned()
        .zip(crate::par::map(&own_sets, |own| {
            ids(&with_undated(
                &mut by_cause
                    .iter()
                    .filter(|(k, _)| !own.contains(k))
                    .flat_map(|(_, ws)| ws),
            ))
        }))
        .collect();
    passes += own_sets.len();
    let by_own = |me: &Id, own: &[Cause]| !own.is_empty() && !without_causes[own].contains(me);

    // The third wave: the complement of every set of steps a derived write
    // the second wave leaves undated is derived by alone.
    let step_sets: Vec<Vec<usize>> = asked
        .iter()
        .filter(|(me, own, steps)| !by_own(me, own) && !steps.is_empty())
        .map(|(_, _, steps)| steps.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let without: BTreeMap<Vec<usize>, BTreeSet<Id>> = step_sets
        .iter()
        .cloned()
        .zip(crate::par::map(&step_sets, |steps| {
            ids(&with_undated(
                &mut groups
                    .iter()
                    .filter(|(step, _)| !steps.contains(step))
                    .flat_map(|(_, ws)| ws),
            ))
        }))
        .collect();
    passes += step_sets.len();
    crate::compiler::notes::mark(&format!(
        "closure: {passes} passes ({} cause(s), {} step(s), {} cause complement(s), {} step \
         complement(s))",
        by_cause.len(),
        groups.len(),
        own_sets.len(),
        step_sets.len()
    ));

    // The fold, in the closure's order.
    let mut asked = asked.into_iter();
    for d in &mut full.derived {
        if d.behaviour == Behaviour::Kept || base.contains(&id(d)) {
            continue;
        }
        let (me, own, steps) = asked.next().expect("every derived write was asked");
        debug_assert_eq!(me, id(d));
        if by_own(&me, &own) {
            let mut labels: Vec<&str> = own
                .iter()
                .flat_map(|k| &by_cause[k])
                .map(|w| w.label.as_str())
                .collect();
            labels.sort();
            labels.dedup();
            d.write.label = format!("{}, once {} has fired", d.write.label, labels.join(" or "));
            d.causes = Some(own);
            continue;
        }
        if steps.is_empty() || without[&steps].contains(&me) {
            continue;
        }
        let by: Vec<&Write> = steps.iter().flat_map(|s| &groups[s]).collect();
        let mut causes: Vec<Cause> = by.iter().map(|w| key(w)).collect();
        causes.sort();
        causes.dedup();
        let mut labels: Vec<&str> = by.iter().map(|w| w.label.as_str()).collect();
        labels.sort();
        labels.dedup();
        d.write.label = format!("{}, once {} has fired", d.write.label, labels.join(" or "));
        d.causes = Some(causes);
    }
    full
}

/// **The account of what a cell may hold**: every runtime write
/// ([`runtime_writes`]) and every block the plan's closure derives
/// ([`Plan::frames`]). What the sculk proofs, the dispenser's mouth and the
/// sensors' listening read.
pub fn account(plan: &Plan) -> Vec<Write> {
    let mut out = runtime_writes(plan);
    out.extend(plan.frames.writes().cloned());
    out
}

/// Every block a cell may hold: the as-placed one (air when the map holds
/// none), then every block a runtime write may lay there.
pub(crate) fn possible<'a>(
    blocks: &'a BlockMap,
    writes: &'a [Write],
    c: [i32; 3],
) -> Vec<(&'a str, String)> {
    possible_among(blocks, writes.iter(), c)
}

/// [`possible`] over `writes`, which hold every write whose region holds `c`
/// in their order (a [`MayHold`] hands it the writes of `c`'s section).
fn possible_among<'a>(
    blocks: &'a BlockMap,
    writes: impl Iterator<Item = &'a Write>,
    c: [i32; 3],
) -> Vec<(&'a str, String)> {
    let mut out = vec![(
        blocks.get(&c).map_or("minecraft:air", |s| s.as_str()),
        "in the world as placed".to_string(),
    )];
    for w in writes.filter(|w| w.contains(c)) {
        out.push((w.block.as_str(), format!("laid by {}", w.label)));
    }
    out
}

/// **[`possible`], asked of many cells**: the writes indexed once by the
/// sections their regions reach, so a cell is asked only of the writes of its
/// own section, in their order — the answer [`possible`] gives, at a cost
/// that does not grow with every write the world is built through.
pub(crate) struct MayHold<'a> {
    blocks: &'a BlockMap,
    writes: &'a [Write],
    by_section: std::collections::HashMap<[i32; 3], Vec<usize>>,
}

impl<'a> MayHold<'a> {
    pub(crate) fn new(blocks: &'a BlockMap, writes: &'a [Write]) -> Self {
        let side = crate::compiler::sections::SIDE;
        let mut by_section: std::collections::HashMap<[i32; 3], Vec<usize>> =
            std::collections::HashMap::new();
        for (i, w) in writes.iter().enumerate() {
            let (a, b) = w.region;
            let lo = [0, 1, 2].map(|k| a[k].min(b[k]).div_euclid(side));
            let hi = [0, 1, 2].map(|k| a[k].max(b[k]).div_euclid(side));
            for s in crate::compiler::assembled::region_cells(lo, hi) {
                by_section.entry(s).or_default().push(i);
            }
        }
        MayHold {
            blocks,
            writes,
            by_section,
        }
    }

    /// Every block `c` may hold, as [`possible`] answers.
    pub(crate) fn at(&self, c: [i32; 3]) -> Vec<(&'a str, String)> {
        let s = c.map(|v| v.div_euclid(crate::compiler::sections::SIDE));
        let writes = self.writes;
        let near = self.by_section.get(&s).map_or(&[][..], |v| v.as_slice());
        possible_among(self.blocks, near.iter().map(|&i| &writes[i]), c)
    }
}

/// **What a block does by itself** (spec-0148 §6.2, §5.1): the behaviour a
/// derived write of the closure stands for.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum Behaviour {
    /// A fluid flows into the cell.
    Flows,
    /// A falling block may come to rest in the cell, or leave it empty.
    Falls,
    /// A block whose every support may be gone may leave the cell empty.
    Breaks,
    /// A member may place a block there from an item it holds
    /// (`PlaceOnWaterBlockItem`, spec-0148 §3.2).
    Placed,
    /// A reader laid in a state no signal holds may hold another state of its
    /// block (the `kept` column).
    Kept,
}

impl Behaviour {
    /// The behaviour in words, as the binding names it.
    pub fn word(self) -> &'static str {
        match self {
            Behaviour::Flows => "fluid",
            Behaviour::Falls => "fall",
            Behaviour::Breaks => "break",
            Behaviour::Placed => "placed by a member",
            Behaviour::Kept => "kept",
        }
    }
}

/// One derived write: the behaviour behind it, and — for a cell a falling or
/// breaking block may leave — the block it may leave.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct Derived {
    /// What lays it.
    pub behaviour: Behaviour,
    /// The write itself, one cell.
    pub write: Write,
    /// For a cell left empty (`write.block` air), the block that leaves it.
    pub leaves: Option<String>,
    /// For a cell left empty, whether a write the world receives empties it
    /// too: the block that leaves it is then not always there to stand on.
    pub emptied: bool,
    /// **When it takes effect** (spec-0148 §5.1): the dated writes that
    /// cause it — it is absent until one of them has fired, and present once
    /// any has. `None`: no dated write causes it alone, so it stands from
    /// world load on ([`close_dated`]).
    pub causes: Option<Vec<Cause>>,
}

/// **A dated cause of a derived write**: the box and block of a runtime
/// write that closes a region, which every path's region model dates at the
/// step that fires it (`RegionEvents`), past world load. A path's region
/// model resolves it to its own events (`nav::route::region`).
pub type Cause = (([i32; 3], [i32; 3]), String);

/// **What the world's blocks do by themselves, closed over** (spec-0148
/// §6.2, §5.1): every block a cell may come to hold with no command between,
/// given every write `writes` may make — a fluid's flow, a block's fall, a
/// block's break when its supports go, a block a member places from an item
/// it holds, and a reader's state no signal holds. Sorted and deduplicated
/// (ADR-0006).
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Closure {
    /// Every derived write, in order.
    pub derived: Vec<Derived>,
    /// Cells holding a block whose `self` row is `unread`, as placed or as
    /// written: counted and printed, not entered (`docs/reference/compiler.md`,
    /// *What a block does by itself*).
    pub unread_self: usize,
}

impl Closure {
    /// The derived writes, as writes the account carries.
    pub fn writes(&self) -> impl Iterator<Item = &Write> {
        self.derived.iter().map(|d| &d.write)
    }

    /// The distinct cells a behaviour derives.
    pub fn cells(&self, b: Behaviour) -> usize {
        self.derived
            .iter()
            .filter(|d| d.behaviour == b)
            .map(|d| d.write.region.0)
            .collect::<BTreeSet<_>>()
            .len()
    }

    /// **The closure's binding** (spec-0148 §13), zeroes included.
    pub fn line(&self) -> String {
        format!(
            "what a block does by itself: {} fluid, {} fall, {} break, {} placed by a member \
             cell(s) derived; {} reader cell(s) may hold another state of their block; {} \
             cell(s) hold a block whose `self` row is unread (not entered)",
            self.cells(Behaviour::Flows),
            self.cells(Behaviour::Falls),
            self.cells(Behaviour::Breaks),
            self.cells(Behaviour::Placed),
            self.cells(Behaviour::Kept),
            self.unread_self,
        )
    }
}

const AIR: &str = "minecraft:air";

/// The six face neighbours of `c`, in a fixed order (ADR-0006).
fn faces(c: [i32; 3]) -> [[i32; 3]; 6] {
    [
        [c[0], c[1] - 1, c[2]],
        [c[0], c[1] + 1, c[2]],
        [c[0], c[1], c[2] - 1],
        [c[0], c[1], c[2] + 1],
        [c[0] - 1, c[1], c[2]],
        [c[0] + 1, c[1], c[2]],
    ]
}

fn one(c: [i32; 3], block: &str, label: String) -> Write {
    Write {
        region: (c, c),
        block: block.to_string(),
        label,
    }
}

fn at(c: [i32; 3]) -> String {
    format!("[{}, {}, {}]", c[0], c[1], c[2])
}

/// **[`Closure`] of `blocks` under `writes`** (spec-0148 §6.2): `writes`
/// carries every write the world may receive, clears included (a write of
/// air), and `items` the blocks a member may place from an item it holds
/// (`PlaceOnWaterBlockItem`'s, [`member_placed_blocks`]).
///
/// The fluid, fall and break closures are taken together to their fixed
/// point, each over the account the others leave: a written fluid floods
/// what a broken block opened, and a block whose support fell breaks. The
/// member's placing and the `kept` reading are taken once over the closed
/// account. None models the game's timing; the fluid's reach is the one flow
/// model the assembled world is flooded by (`assembled::flood`).
pub fn close(blocks: &BlockMap, writes: &[Write], items: &[String]) -> Closure {
    close_without(blocks, writes, items, &[])
}

/// [`close`] with the behaviours of `off` forced empty: the perturbation a
/// test of each closure makes to show it binds (spec-0148 §16 round 7).
/// Every caller outside a test passes none, through [`close`].
pub(crate) fn close_without(
    blocks: &BlockMap,
    writes: &[Write],
    items: &[String],
    off: &[Behaviour],
) -> Closure {
    close_over(blocks, &Placed::of(blocks), writes, items, off)
}

/// [`close_without`] over the placed world's index already built: what every
/// pass of [`close_dated`] reads, so the index is built once for all of them.
fn close_over(
    blocks: &BlockMap,
    placed: &Placed,
    writes: &[Write],
    items: &[String],
    off: &[Behaviour],
) -> Closure {
    let on = |b: Behaviour| !off.contains(&b);
    let mut all: Vec<Write> = writes.to_vec();
    let mut derived: BTreeSet<Derived> = BTreeSet::new();
    let floor_y = blocks.section_bounds().map_or(0, |(lo, _)| lo[1]);
    // Bounded by the cells the world and its writes can name; each pass adds
    // at least one derived write or stops.
    loop {
        let may = MayHold::new(blocks, &all);
        let mut new: Vec<Derived> = Vec::new();
        if on(Behaviour::Flows) {
            // A cell the flow reaches is no source of its own: the flow model
            // already carries it from the source it came from.
            let seeds: Vec<Write> = writes
                .iter()
                .cloned()
                .chain(
                    derived
                        .iter()
                        .filter(|d| d.behaviour != Behaviour::Flows)
                        .map(|d| d.write.clone()),
                )
                .collect();
            flows(placed, &seeds, &mut new);
        }
        if on(Behaviour::Falls) {
            falls(blocks, &may, &all, floor_y, &mut new);
        }
        if on(Behaviour::Breaks) {
            breaks(&may, &all, &mut new);
        }
        new.retain(|d| derived.insert(d.clone()));
        if new.is_empty() {
            break;
        }
        all.extend(new.into_iter().map(|d| d.write));
    }
    let may = MayHold::new(blocks, &all);
    let mut rest: Vec<Derived> = Vec::new();
    if on(Behaviour::Placed) {
        member_places(placed, &all, items, &may, &mut rest);
    }
    if on(Behaviour::Kept) {
        kept(blocks, &all, &mut rest);
    }
    derived.extend(rest);
    let derived: BTreeSet<Derived> = derived
        .into_iter()
        .map(|mut d| {
            if d.leaves.is_some() {
                let c = d.write.region.0;
                d.emptied = writes
                    .iter()
                    .any(|w| delvewright_dsl::blockshape::is_air(&w.block) && w.contains(c));
            }
            d
        })
        .collect();
    let mut unread: BTreeSet<[i32; 3]> = BTreeSet::new();
    let mut by_state: std::collections::HashMap<(usize, usize), bool> =
        std::collections::HashMap::new();
    for (c, s) in blocks.iter() {
        if *by_state
            .entry(s.key())
            .or_insert_with(|| delvewright_dsl::blockshape::block_self(s.as_str()).unread)
        {
            unread.insert(c);
        }
    }
    for w in writes {
        if delvewright_dsl::blockshape::block_self(&w.block).unread {
            unread.extend(w.cells());
        }
    }
    Closure {
        derived: derived.into_iter().collect(),
        unread_self: unread.len(),
    }
}

/// The placed world's flood inputs, read once ([`crate::compiler::assembled::flood_role`]).
#[derive(serde::Serialize)]
struct Placed {
    barriers: CellSet,
    sources: CellSet,
    lava: CellSet,
    bounds: ([i32; 3], [i32; 3]),
    /// The cells the placed world floods by itself (`assembled::flood` of
    /// its barriers and sources), taken once when a pass first asks.
    #[serde(skip)]
    flooded: std::sync::OnceLock<BTreeSet<[i32; 3]>>,
}

impl Placed {
    fn of(blocks: &BlockMap) -> Placed {
        let (lo, hi) = blocks.section_bounds().unwrap_or(([0; 3], [-1; 3]));
        let mut barriers = CellSet::builder(lo, hi);
        let mut sources = CellSet::builder(lo, hi);
        let mut lava = CellSet::builder(lo, hi);
        let mut by_state: std::collections::HashMap<(usize, usize), FloodRole> =
            std::collections::HashMap::new();
        for (c, s) in blocks.iter() {
            let r = *by_state
                .entry(s.key())
                .or_insert_with(|| crate::compiler::assembled::flood_role(s.as_str()));
            if r.dams {
                barriers.insert(c);
            }
            if let Some(l) = r.source {
                sources.insert(c);
                if l {
                    lava.insert(c);
                }
            }
        }
        Placed {
            barriers: barriers.finish(),
            sources: sources.finish(),
            lava: lava.finish(),
            bounds: (lo, hi),
            flooded: std::sync::OnceLock::new(),
        }
    }

    /// The cells the placed world floods by itself.
    fn flooded(&self) -> &BTreeSet<[i32; 3]> {
        self.flooded
            .get_or_init(|| crate::compiler::assembled::flood(&self.barriers, &self.sources))
    }
}

use crate::compiler::assembled::FloodRole;
use crate::compiler::cellset::CellSet;

/// **A fluid flows** (spec-0148 §6.2): every cell the one flow model
/// (`assembled::flood`) reaches once the writes are laid — a written fluid a
/// source, a cell a write may leave holding no block that dams it open — and
/// the placed world alone does not, may hold that fluid. A cell is read as
/// damming only when every block it may hold dams; a cell any write lays a
/// fluid in is a source. A cell the placed world already floods is the
/// assembled occupancy's, and a cell a write lays a fluid in is that write's.
fn flows(placed: &Placed, writes: &[Write], out: &mut Vec<Derived>) {
    let mut roles: BTreeMap<&str, FloodRole> = BTreeMap::new();
    let mut opened: BTreeSet<[i32; 3]> = BTreeSet::new();
    let mut written: BTreeMap<[i32; 3], bool> = BTreeMap::new();
    for w in writes {
        let r = *roles
            .entry(w.block.as_str())
            .or_insert_with(|| crate::compiler::assembled::flood_role(&w.block));
        if let Some(lava) = r.source {
            for c in w.cells() {
                let e = written.entry(c).or_insert(lava);
                *e = *e || lava;
            }
        }
        if !r.dams {
            for c in w.cells() {
                if placed.barriers.contains(&c) {
                    opened.insert(c);
                }
            }
        }
    }
    if opened.is_empty() && written.is_empty() {
        return;
    }
    let mut barriers = placed.barriers.clone();
    for c in &opened {
        barriers.remove(c);
    }
    let (lo, hi) = placed.bounds;
    let mut water = CellSet::builder(lo, hi);
    let mut lava = CellSet::builder(lo, hi);
    let mut any_lava = !placed.lava.is_empty();
    for c in placed.sources.iter() {
        if !placed.lava.contains(&c) {
            water.insert(c);
        }
    }
    for c in placed.lava.iter() {
        lava.insert(c);
    }
    for (c, l) in &written {
        if *l {
            lava.insert(*c);
            any_lava = true;
        } else {
            water.insert(*c);
        }
    }
    let (water, lava) = (water.finish(), lava.finish());
    let before = placed.flooded();
    let mut reached: Vec<([i32; 3], &str)> = Vec::new();
    for c in crate::compiler::assembled::flood(&barriers, &water) {
        reached.push((c, "minecraft:water"));
    }
    if any_lava {
        for c in crate::compiler::assembled::flood(&barriers, &lava) {
            reached.push((c, "minecraft:lava"));
        }
    }
    for (c, fluid) in reached {
        if before.contains(&c) || written.contains_key(&c) {
            continue;
        }
        out.push(Derived {
            behaviour: Behaviour::Flows,
            write: one(
                c,
                fluid,
                format!("`{fluid}` that may flow here once the world's writes are laid"),
            ),
            leaves: None,
            emptied: false,
            causes: None,
        });
    }
}

/// Whether a falling block may enter a cell that may hold any of `here`:
/// the game's `FallingBlock.isFree` of one of them (`support::falls_into`),
/// a block the table does not hold taken as free.
fn enterable(here: &[(&str, String)]) -> bool {
    here.iter()
        .any(|(n, _)| delvewright_dsl::support::falls_into(n) != Some(false))
}

/// **A block falls** (spec-0148 §6.2): a cell that may hold a `falls` block
/// over a cell a falling block may enter may be empty, and every cell below
/// it down to the first it cannot enter may hold the block. Asked of every
/// cell a write lays such a block in, and of every placed one standing on a
/// cell a write reaches.
fn falls(
    blocks: &BlockMap,
    may: &MayHold<'_>,
    writes: &[Write],
    floor_y: i32,
    out: &mut Vec<Derived>,
) {
    let mut asked: BTreeSet<([i32; 3], String)> = BTreeSet::new();
    // The one settling rule (`assembled::is_falling_block`): a `falls` block
    // a support holds falls only when the support goes, which the break
    // closure reads.
    let falls_block = crate::compiler::assembled::is_falling_block;
    for w in writes {
        if falls_block(&w.block) {
            for c in w.cells() {
                asked.insert((c, w.block.clone()));
            }
        }
        for c in w.cells() {
            let above = [c[0], c[1] + 1, c[2]];
            if let Some(s) = blocks.get(&above)
                && falls_block(s.as_str())
            {
                asked.insert((above, s.as_str().to_string()));
            }
        }
    }
    for (c, b) in asked {
        let mut y = c[1] - 1;
        if !enterable(&may.at([c[0], y, c[2]])) {
            continue;
        }
        while y >= floor_y && enterable(&may.at([c[0], y, c[2]])) {
            let to = [c[0], y, c[2]];
            out.push(Derived {
                behaviour: Behaviour::Falls,
                write: one(to, &b, format!("`{b}` that may fall here from {}", at(c))),
                leaves: None,
                emptied: false,
                causes: None,
            });
            y -= 1;
        }
        out.push(Derived {
            behaviour: Behaviour::Falls,
            write: one(c, AIR, format!("nothing: `{b}` may fall from here")),
            leaves: Some(b),
            emptied: false,
            causes: None,
        });
    }
}

/// Whether `b` at `c` may lose every support it has: each rule of its
/// support row (`support-1.21.11.tsv`) may meet a neighbour that does not
/// hold it; for a row the table leaves unjudged or does not hold, any
/// neighbour may change.
fn may_break(may: &MayHold<'_>, c: [i32; 3], b: &str) -> bool {
    use delvewright_dsl::support::{Needs, needs};
    match needs(b) {
        Some(Needs::Free) => false,
        Some(Needs::Support(rules)) => rules.iter().all(|r| {
            let o = r.cell.offset();
            let n = [c[0] + o[0], c[1] + o[1], c[2] + o[2]];
            may.at(n).iter().any(|(m, _)| !r.holds(m))
        }),
        Some(Needs::Unjudged(_)) | None => faces(c).iter().any(|n| may.at(*n).len() > 1),
    }
}

/// **A block breaks** (spec-0148 §6.2): a cell that may hold a `breaks`
/// block whose every support may be gone may be empty. Asked of every cell a
/// write lays such a block in, and of every cell beside a cell a write
/// reaches.
fn breaks(may: &MayHold<'_>, writes: &[Write], out: &mut Vec<Derived>) {
    let mut asked: BTreeSet<[i32; 3]> = BTreeSet::new();
    for w in writes {
        for c in w.cells() {
            asked.insert(c);
            asked.extend(faces(c));
        }
    }
    let mut breaking: BTreeMap<&str, bool> = BTreeMap::new();
    for c in asked {
        for (b, _) in may.at(c) {
            let brk = *breaking
                .entry(b)
                .or_insert_with(|| delvewright_dsl::blockshape::block_self(b).breaks);
            if brk && may_break(may, c, b) {
                out.push(Derived {
                    behaviour: Behaviour::Breaks,
                    write: one(
                        c,
                        AIR,
                        format!("nothing: `{b}` may break here when its support goes"),
                    ),
                    leaves: Some(b.to_string()),
                    emptied: false,
                    causes: None,
                });
            }
        }
    }
}

/// **The blocks a member may place from an item it holds** (spec-0148 §5.1,
/// §3.2): each block of `item-use-places-block-1.21.11.json` whose item some
/// stack the campaign can put in a member's hands names — a kit, a loot
/// table, a `give-item`, a fight's drop, a play's `yields`. The item places
/// its own id.
pub fn member_placed_blocks(c: &delvewright_dsl::Campaign) -> Vec<String> {
    use delvewright_dsl::stack::StackSiteKind;
    let mut out: BTreeSet<String> = BTreeSet::new();
    delvewright_dsl::stack::for_each_stack(c, &mut |at| {
        if matches!(at.kind, StackSiteKind::Equipment) {
            return;
        }
        let item = namespaced(&at.stack.item);
        if delvewright_dsl::play::item_use_places_block(&item) {
            out.insert(item);
        }
    });
    // spec-0148 §9: a stack a `hand` of the content's own may put in a
    // member's hands where no proof leans on it — possibly held.
    for b in &c.bounded_effects {
        if let Some(item) = b.effect.give_item() {
            let item = namespaced(item);
            if delvewright_dsl::play::item_use_places_block(&item) {
                out.insert(item);
            }
        }
    }
    out.into_iter().collect()
}

/// **A member places a block from an item it holds** (spec-0148 §5.1): the
/// cell above every cell that may hold water may hold the item's block,
/// wherever the cell above may be empty.
fn member_places(
    placed: &Placed,
    writes: &[Write],
    items: &[String],
    may: &MayHold<'_>,
    out: &mut Vec<Derived>,
) {
    if items.is_empty() {
        return;
    }
    let mut water: BTreeSet<[i32; 3]> = BTreeSet::new();
    water.extend(
        placed
            .flooded()
            .iter()
            .copied()
            .filter(|c| !placed.lava.contains(c)),
    );
    for w in writes {
        if crate::compiler::assembled::flood_role(&w.block).source == Some(false) {
            water.extend(w.cells());
        }
    }
    for c in water {
        let up = [c[0], c[1] + 1, c[2]];
        if !may
            .at(up)
            .iter()
            .any(|(n, _)| delvewright_dsl::blockshape::is_air(n))
        {
            continue;
        }
        for item in items {
            out.push(Derived {
                behaviour: Behaviour::Placed,
                write: one(
                    up,
                    item,
                    format!("`{item}` a member may place on the water below from a held `{item}`"),
                ),
                leaves: None,
                emptied: false,
                causes: None,
            });
        }
    }
}

/// The id of a block or item name, `minecraft:` where it names no namespace.
fn namespaced(name: &str) -> String {
    let id = delvewright_dsl::blockshape::base_id(name);
    if id.contains(':') {
        id.to_string()
    } else {
        format!("minecraft:{id}")
    }
}

/// The state's id and every property, the unwritten ones filled with the
/// block's defaults.
fn full_state(name: &str) -> (String, BTreeMap<String, String>) {
    let id = namespaced(name);
    let mut props: BTreeMap<String, String> = delvewright_dsl::blocks::BlockRegistry::v1_21_11()
        .default_state(&id)
        .cloned()
        .unwrap_or_default();
    if let Some(inner) = name.split_once('[').and_then(|(_, r)| r.strip_suffix(']')) {
        for kv in inner.split(',') {
            if let Some((k, v)) = kv.split_once('=') {
                props.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }
    (id, props)
}

fn state_text(id: &str, props: &BTreeMap<String, String>) -> String {
    if props.is_empty() {
        return id.to_string();
    }
    let inner: Vec<String> = props.iter().map(|(k, v)| format!("{k}={v}")).collect();
    format!("{id}[{}]", inner.join(","))
}

/// **Every other state a reader laid as `name` may come to hold** (spec-0148
/// §6.2, the `kept` column): none where the block reads no signal or keeps
/// the state as laid (its unwritten properties at their defaults); the state
/// it returns to with no signal where its row reads `reverts[p=v]`; else the
/// state with any one property at any other value its block takes — every
/// reading a proof makes of one property of the state, which is how the
/// signal rule and the light read a reader.
pub(crate) fn kept_variants(name: &str) -> Vec<String> {
    use delvewright_dsl::blockshape::{block_kept, redstone_reader};
    if !redstone_reader(name) {
        return Vec::new();
    }
    let (id, props) = full_state(name);
    let full = state_text(&id, &props);
    let kept = block_kept(&full);
    if kept.keeps(&full) {
        return Vec::new();
    }
    // A reader that returns to one state with no signal may come to hold
    // that state, and no other.
    if let delvewright_dsl::blockshape::Kept::RevertsTo(p, v) = kept {
        let mut to = props.clone();
        to.insert(p.to_string(), v.to_string());
        return vec![state_text(&id, &to)];
    }
    let Some(values) = delvewright_dsl::blocks::BlockRegistry::v1_21_11().properties(&id) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (k, vals) in values {
        for v in vals {
            if props.get(k) == Some(v) {
                continue;
            }
            let mut p = props.clone();
            p.insert(k.clone(), v.clone());
            out.push(state_text(&id, &p));
        }
    }
    out
}

/// **A reader may hold another state** (spec-0148 §6.2): every cell that may
/// hold a reader whose `kept` row does not keep the state it is laid in may
/// hold the states [`kept_variants`] gives — as placed or as written.
fn kept(blocks: &BlockMap, writes: &[Write], out: &mut Vec<Derived>) {
    let mut by_state: std::collections::HashMap<(usize, usize), Vec<String>> =
        std::collections::HashMap::new();
    let push = |c: [i32; 3], laid: &str, variants: &[String], out: &mut Vec<Derived>| {
        for v in variants {
            out.push(Derived {
                behaviour: Behaviour::Kept,
                write: one(
                    c,
                    v,
                    format!(
                        "`{v}`, which a reader laid as `{laid}` may come to hold with no signal"
                    ),
                ),
                leaves: None,
                emptied: false,
                causes: None,
            });
        }
    };
    for (c, s) in blocks.iter() {
        let v = by_state
            .entry(s.key())
            .or_insert_with(|| kept_variants(s.as_str()));
        if !v.is_empty() {
            let v = v.clone();
            push(c, s.as_str(), &v, out);
        }
    }
    let mut by_text: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for w in writes {
        let v = by_text
            .entry(w.block.as_str())
            .or_insert_with(|| kept_variants(&w.block));
        if !v.is_empty() {
            let v = v.clone();
            for c in w.cells() {
                push(c, &w.block, &v, out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::blockstate::BlockState;

    fn map(cells: &[([i32; 3], &str)]) -> BlockMap {
        cells
            .iter()
            .map(|(c, s)| (*c, BlockState::new(s)))
            .collect()
    }

    /// `MayHold::at` gives `possible`'s answer: every cell of a box around
    /// writes that cross section borders, overlap, and lie far apart, asked
    /// both ways; and a write planted across a border is read on both sides.
    #[test]
    fn may_hold_agrees_with_possible() {
        let blocks = map(&[
            ([0, 0, 0], "minecraft:stone"),
            ([15, 15, 15], "minecraft:lever"),
        ]);
        let w = |a: [i32; 3], b: [i32; 3], block: &str| Write {
            region: (a, b),
            block: block.to_string(),
            label: format!("{block} {a:?}"),
        };
        let writes = vec![
            w([14, 14, 14], [17, 17, 17], "minecraft:redstone_wire"),
            w([16, 0, 0], [-1, 0, 0], "minecraft:stone"),
            w([15, 15, 15], [15, 15, 15], "minecraft:oak_door"),
            w([40, -3, 40], [40, -3, 40], "minecraft:lever"),
            w([-17, 2, 3], [-15, 2, 3], "minecraft:dispenser"),
        ];
        let may = MayHold::new(&blocks, &writes);
        let mut asked = 0;
        let mut laid = 0;
        for c in crate::compiler::assembled::region_cells([-18, -4, -1], [41, 18, 41]) {
            let (a, b) = (may.at(c), possible(&blocks, &writes, c));
            assert_eq!(a, b, "{c:?}");
            asked += 1;
            laid += b.len() - 1;
        }
        eprintln!("{asked} cell(s) asked, {laid} write(s) found over them");
        assert_eq!(
            laid,
            64 + 18 + 1 + 1 + 3,
            "every write's every cell is found"
        );
    }

    fn wr(c: [i32; 3], block: &str) -> Write {
        Write {
            region: (c, c),
            block: block.to_string(),
            label: format!("a test write of `{block}`"),
        }
    }

    fn derived(c: &Closure, b: Behaviour) -> BTreeSet<([i32; 3], String)> {
        c.derived
            .iter()
            .filter(|d| d.behaviour == b)
            .map(|d| (d.write.region.0, d.write.block.clone()))
            .collect()
    }

    /// **The passes run side by side and fold to the sequential closure**
    /// (spec-0152 §5): a sand block over two stacked stones and a pit, each
    /// stone cleared by a write the story dates at step 1, and a third write
    /// at step 2 far off. The sand may fall into the upper stone's cell once
    /// that stone's own clear has fired (the second wave: a cause's
    /// complement); it may reach the lower cell only once both clears have,
    /// which no cause alone derives, so it is caused by step 1's writes (the
    /// third wave: a step's complement). The closure taken on one thread and
    /// on eight is the same, labels and all.
    #[test]
    fn the_passes_side_by_side_fold_to_the_sequential_closure() {
        let blocks = map(&[
            ([0, 60, 0], "minecraft:stone"),
            ([0, 68, 0], "minecraft:stone"),
            ([0, 69, 0], "minecraft:stone"),
            ([0, 70, 0], "minecraft:sand"),
            ([9, 64, 0], "minecraft:stone"),
        ]);
        let (upper, lower, far) = ([0, 69, 0], [0, 68, 0], [9, 65, 0]);
        let writes = vec![
            wr(upper, "minecraft:air"),
            wr(lower, "minecraft:air"),
            wr(far, "minecraft:sand"),
        ];
        let cause = |c: [i32; 3], b: &str| ((c, c), b.to_string());
        let dated: BTreeMap<Cause, usize> = [
            (cause(upper, "minecraft:air"), 1),
            (cause(lower, "minecraft:air"), 1),
            (cause(far, "minecraft:sand"), 2),
        ]
        .into();
        let one = crate::par::with_threads(1, || close_dated(&blocks, &writes, &[], &dated));
        let eight = crate::par::with_threads(8, || close_dated(&blocks, &writes, &[], &dated));
        assert_eq!(one.derived, eight.derived);
        assert_eq!(one.unread_self, eight.unread_self);
        let sand_at = |c: [i32; 3]| {
            one.derived
                .iter()
                .find(|d| d.write.region.0 == c && d.write.block == "minecraft:sand")
                .unwrap_or_else(|| panic!("the sand may reach {c:?}: {:?}", one.derived))
        };
        assert_eq!(
            sand_at(upper).causes,
            Some(vec![cause(upper, "minecraft:air")]),
            "the upper cell is the upper clear's alone"
        );
        assert_eq!(
            sand_at(lower).causes,
            Some(vec![
                cause(lower, "minecraft:air"),
                cause(upper, "minecraft:air")
            ]),
            "the lower cell is step 1's: both clears together"
        );
        eprintln!(
            "{} derived write(s), {} dated",
            one.derived.len(),
            one.derived.iter().filter(|d| d.causes.is_some()).count()
        );
    }

    /// The torch's floor goes: a `fill` of air under a torch leaves the
    /// torch's cell possibly empty (spec-0148 §6.2, acceptance criterion 10);
    /// with the break closure forced empty, nothing says so.
    #[test]
    fn a_torch_whose_floor_a_write_clears_may_be_gone() {
        let blocks = map(&[
            ([0, 64, 0], "minecraft:stone"),
            ([0, 65, 0], "minecraft:torch"),
            ([3, 64, 0], "minecraft:stone"),
            ([3, 65, 0], "minecraft:torch"),
        ]);
        let writes = vec![wr([0, 64, 0], "minecraft:air")];
        let c = close(&blocks, &writes, &[]);
        let gone = derived(&c, Behaviour::Breaks);
        assert!(
            gone.contains(&([0, 65, 0], "minecraft:air".to_string())),
            "the torch over the cleared floor may be gone: {gone:?}"
        );
        assert!(
            !gone.iter().any(|(at, _)| *at == [3, 65, 0]),
            "a torch whose floor stays stays: {gone:?}"
        );
        let off = close_without(&blocks, &writes, &[], &[Behaviour::Breaks]);
        assert!(
            derived(&off, Behaviour::Breaks).is_empty(),
            "with the break closure forced empty the torch is read as staying"
        );
        eprintln!("{}", c.line());
    }

    /// A lamp laid lit is read lit and unlit; a door laid open (its `powered`
    /// at the default `false`, which its `kept` row keeps) is read open, and
    /// the same door laid powered may close. With the `kept` reading forced
    /// empty the lamp is read lit only.
    #[test]
    fn a_lamp_laid_lit_may_be_unlit_and_a_door_laid_open_stays_open() {
        let blocks = map(&[]);
        let lamp = "minecraft:redstone_lamp[lit=true]";
        let door = "minecraft:oak_door[facing=north,half=lower,hinge=left,open=true]";
        let powered =
            "minecraft:oak_door[facing=north,half=lower,hinge=left,open=true,powered=true]";
        let writes = vec![
            wr([0, 65, 0], lamp),
            wr([4, 65, 0], door),
            wr([8, 65, 0], powered),
        ];
        let c = close(&blocks, &writes, &[]);
        let kept = derived(&c, Behaviour::Kept);
        assert!(
            kept.contains(&([0, 65, 0], "minecraft:redstone_lamp[lit=false]".to_string())),
            "a lamp laid lit may be unlit: {kept:?}"
        );
        assert!(
            !kept.iter().any(|(at, _)| *at == [4, 65, 0]),
            "a door laid open with no `powered` is kept as laid: {kept:?}"
        );
        assert!(
            kept.contains(&(
                [8, 65, 0],
                "minecraft:oak_door[facing=north,half=lower,hinge=left,open=false,powered=true]"
                    .to_string()
            )),
            "a door laid powered may close: {kept:?}"
        );
        let off = close_without(&blocks, &writes, &[], &[Behaviour::Kept]);
        assert!(derived(&off, Behaviour::Kept).is_empty());
    }

    /// Dust returns to `power=0` with no signal (`reverts[power=0]`): laid at
    /// rest it is read as laid, a line of dust at rest stays a marking; laid
    /// lit it may come to rest, and to no other state.
    #[test]
    fn dust_laid_at_rest_stays_at_rest_and_dust_laid_lit_may_come_to_rest() {
        let rest = "minecraft:redstone_wire[east=side,north=none,power=0,south=none,west=side]";
        let lit = "minecraft:redstone_wire[east=side,north=none,power=15,south=none,west=side]";
        assert!(kept_variants(rest).is_empty());
        assert_eq!(kept_variants(lit), vec![rest.to_string()]);
        assert_eq!(
            kept_variants("minecraft:repeater[delay=1,facing=north,locked=false,powered=true]"),
            vec!["minecraft:repeater[delay=1,facing=north,locked=false,powered=false]".to_string()]
        );
    }

    /// A written water source beside an open floor floods it: every cell the
    /// one flow model reaches from it may hold water, the written cell
    /// itself being the write's. With the closure forced empty, only the
    /// written cell is wet.
    #[test]
    fn a_written_water_source_floods_the_floor_beside_it() {
        let mut cells = Vec::new();
        for x in 0..21 {
            for z in 0..3 {
                cells.push(([x, 64, z], "minecraft:stone"));
            }
        }
        let blocks = map(&cells);
        let writes = vec![wr([10, 65, 0], "minecraft:water")];
        let c = close(&blocks, &writes, &[]);
        let wet = derived(&c, Behaviour::Flows);
        for x in [5, 10, 15] {
            assert!(
                wet.contains(&([x, 65, 1], "minecraft:water".to_string())),
                "[{x}, 65, 1] may be wet: {} cell(s)",
                wet.len()
            );
        }
        assert!(!wet.iter().any(|(at, _)| *at == [10, 65, 0]));
        assert!(
            !wet.iter()
                .any(|(at, _)| *at == [0, 65, 1] || *at == [20, 65, 1])
        );
        let off = close_without(&blocks, &writes, &[], &[Behaviour::Flows]);
        assert!(derived(&off, Behaviour::Flows).is_empty());
    }

    /// A written sand block over a pit may fill the pit's column down to its
    /// floor, and may leave its own cell empty.
    #[test]
    fn a_written_sand_block_may_fall_down_the_pit_beneath_it() {
        let blocks = map(&[([3, 61, 1], "minecraft:stone")]);
        let writes = vec![wr([3, 70, 1], "minecraft:sand")];
        let c = close(&blocks, &writes, &[]);
        let fall = derived(&c, Behaviour::Falls);
        for y in 62..70 {
            assert!(
                fall.contains(&([3, y, 1], "minecraft:sand".to_string())),
                "[3, {y}, 1] may hold the sand: {fall:?}"
            );
        }
        assert!(fall.contains(&([3, 70, 1], "minecraft:air".to_string())));
        assert!(!fall.iter().any(|(at, _)| at[1] <= 61));
        let off = close_without(&blocks, &writes, &[], &[Behaviour::Falls]);
        assert!(derived(&off, Behaviour::Falls).is_empty());
    }

    /// A lily pad a member may hold is read possibly laid on every cell over
    /// water, from world load on; a campaign that hands none lays none.
    #[test]
    fn a_lily_pad_a_member_holds_is_possibly_laid_over_open_water() {
        let mut cells = Vec::new();
        for x in 0..3 {
            cells.push(([x, 63, 0], "minecraft:stone"));
            cells.push(([x, 64, 0], "minecraft:water"));
        }
        cells.push(([5, 64, 0], "minecraft:stone"));
        let blocks = map(&cells);
        let pad = vec!["minecraft:lily_pad".to_string()];
        let c = close(&blocks, &[], &pad);
        let laid = derived(&c, Behaviour::Placed);
        for x in 0..3 {
            assert!(
                laid.contains(&([x, 65, 0], "minecraft:lily_pad".to_string())),
                "{laid:?}"
            );
        }
        assert!(!laid.iter().any(|(at, _)| *at == [5, 65, 0]));
        assert!(derived(&close(&blocks, &[], &[]), Behaviour::Placed).is_empty());
        let off = close_without(&blocks, &[], &pad, &[Behaviour::Placed]);
        assert!(derived(&off, Behaviour::Placed).is_empty());
    }
}
