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

use std::collections::BTreeSet;

use crate::compiler::blockstate::BlockMap;
use crate::compiler::plan::Plan;

/// One runtime write a cell may receive: the inclusive box, the block it lays,
/// and what to call it in a message.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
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
    each_write(plan, &mut |region, block, label| {
        if let Some(block) = block {
            out.insert(Write {
                region,
                block: block.to_string(),
                label: label(),
            });
        }
    });
    out.into_iter().collect()
}

/// **Every runtime write that may reach `c`, a clear included** (spec-0148
/// §7.1): each in words, sorted and deduplicated. What an entry atom asks of
/// the account: a cell anything may write is no cell a condition can read a
/// member's act off.
pub fn writers_of(plan: &Plan, c: [i32; 3]) -> Vec<String> {
    let mut out: BTreeSet<String> = BTreeSet::new();
    each_write(plan, &mut |region, block, label| {
        let (a, b) = region;
        if (0..3).all(|i| a[i].min(b[i]) <= c[i] && c[i] <= a[i].max(b[i])) {
            let words = label();
            out.insert(match block {
                Some(b) if !words.contains("laying `") => format!("{words} (laying `{b}`)"),
                Some(_) => words,
                None => format!("{words} (clearing it)"),
            });
        }
    });
    out.into_iter().collect()
}

/// What [`each_write`] calls for each write: its box, the block it lays
/// (`None` for a clear) and its words, made only when asked.
type Visit<'a> = dyn FnMut(([i32; 3], [i32; 3]), Option<&str>, &dyn Fn() -> String) + 'a;

/// The one enumeration of the account's sources: every runtime write, with
/// its box, the block it lays (`None` for a clear) and its words, made only
/// when asked.
fn each_write(plan: &Plan, f: &mut Visit<'_>) {
    crate::compiler::plan::for_each_gate_effect(plan.campaign, &mut |site, e| {
        for (region, _, block) in crate::compiler::plan::effect_writes(e, &plan.anchors, &plan.ways)
        {
            f(region, block.as_deref(), &|| {
                format!("`{}` at `{}`", e.verb.tag(), site.path)
            });
        }
    });
    for ev in plan.region_events.iter() {
        f(ev.region, ev.block(), &|| match ev.block() {
            Some(b) => format!(
                "a runtime write laying `{b}` at critical-path step {}",
                ev.fire_step
            ),
            None => format!("a runtime write at critical-path step {}", ev.fire_step),
        });
    }
    // spec-0148 §4.2: every block a campaign's own line may lay, read or
    // bounded, whatever its certainty — a write that may never fire may still
    // have fired.
    for w in &plan.authored.writes {
        for (region, _, block) in &w.writes {
            f(*region, block.as_deref(), &|| {
                format!("the content line {}", w.words())
            });
        }
    }
    // spec-0148 §5: every block a frame may lay, in every cell of it; a frame
    // that lays none may still clear.
    for fr in &plan.region_events.frames {
        if fr.blocks.is_empty() {
            f(fr.region, None, &|| fr.label.clone());
        }
        for block in &fr.blocks {
            f(fr.region, Some(block), &|| fr.label.clone());
        }
    }
    for g in &plan.timed_gates {
        f(g.gate_region, Some(&g.gate_block), &|| {
            format!("timed gate `{}` closed", g.id)
        });
    }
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
}
