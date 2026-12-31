//! The order the templates go down in, one step of them a tick.
//!
//! The plan's order decides who wins a cell two templates write, and nothing
//! else. The placement runs over ticks (`chain::SETUP_STEP_BLOCKS`), so a
//! falling block is judged by the game before a later step lands: sand whose
//! support another template brings has to come after that template, not before.

use super::*;

/// What one placed template writes, over its own world box: a bit per cell.
struct Writes {
    min: [i32; 3],
    max: [i32; 3],
    /// The cells it writes, air included.
    laid: Vec<u64>,
    /// The cells it writes a block into that a falling block comes to rest on.
    holds: Vec<u64>,
    /// The cells its falling blocks need held, that it does not hold itself.
    needs: Vec<[i32; 3]>,
}

impl Writes {
    /// Where `c` is in the bit sets, or `None` outside the box.
    fn at(&self, c: [i32; 3]) -> Option<usize> {
        if (0..3).any(|i| c[i] < self.min[i] || c[i] > self.max[i]) {
            return None;
        }
        let d = |i: usize| (c[i] - self.min[i]) as usize;
        let span = |i: usize| (self.max[i] - self.min[i] + 1) as usize;
        Some((d(1) * span(2) + d(2)) * span(0) + d(0))
    }

    fn has(&self, set: &[u64], c: [i32; 3]) -> bool {
        self.at(c)
            .is_some_and(|i| set[i / 64] & (1 << (i % 64)) != 0)
    }

    /// The writes of a template over the box `(min, max)`, read off its shipped
    /// `bytes`, whose cells `world` seats. Bytes the typed decoding refuses are
    /// taken to write their whole box, so nothing moves across them.
    fn read(
        bytes: &[u8],
        (min, max): ([i32; 3], [i32; 3]),
        world: impl Fn([i32; 3]) -> [i32; 3],
    ) -> Writes {
        use std::io::Read;
        let cells: usize = (0..3).map(|i| (max[i] - min[i] + 1) as usize).product();
        let words = cells.div_ceil(64);
        let mut w = Writes {
            min,
            max,
            laid: vec![0; words],
            holds: vec![0; words],
            needs: Vec::new(),
        };
        let mut raw = Vec::new();
        let root = flate2::read::GzDecoder::new(bytes)
            .read_to_end(&mut raw)
            .ok()
            .and_then(|_| crate::compiler::nbtread::root(&raw));
        let Some((palette, blocks)) = root.and_then(|r| r.palette.zip(r.blocks)) else {
            w.laid.fill(u64::MAX);
            return w;
        };
        // Per palette entry: does a falling block rest on it, does it fall.
        let kinds: Vec<(bool, bool)> = palette
            .iter()
            .map(|e| {
                e.name.as_deref().map_or((false, false), |n| {
                    (
                        delvewright_dsl::support::falls_into(n) == Some(false),
                        crate::compiler::assembled::is_falling_block(n),
                    )
                })
            })
            .collect();
        for b in &blocks {
            let (Some(pos), Some(state)) = (b.pos3(), &b.state) else {
                continue;
            };
            let c = world(pos);
            let Some(i) = w.at(c) else { continue };
            let (holds, falls) = kinds.get(state.0 as usize).copied().unwrap_or_default();
            w.laid[i / 64] |= 1 << (i % 64);
            if holds {
                w.holds[i / 64] |= 1 << (i % 64);
            }
            if falls {
                w.needs.push([c[0], c[1] - 1, c[2]]);
            }
        }
        let mut needs = std::mem::take(&mut w.needs);
        needs.retain(|c| !w.has(&w.holds, *c));
        w.needs = needs;
        w
    }

    /// Do the two write a cell in common?
    fn meets(&self, other: &Writes) -> bool {
        let lo: [i32; 3] = std::array::from_fn(|i| self.min[i].max(other.min[i]));
        let hi: [i32; 3] = std::array::from_fn(|i| self.max[i].min(other.max[i]));
        (0..3).all(|i| lo[i] <= hi[i])
            && crate::compiler::assembled::region_cells(lo, hi)
                .any(|c| self.has(&self.laid, c) && other.has(&other.laid, c))
    }
}

/// The plan's placed templates, by their place in `Plan::placed_pieces`' order,
/// in the order they go down: the plan's own, but a template that brings the
/// support of an earlier one's falling block goes down before it. Two templates
/// that write a cell in common are never swapped, so the finished world is the
/// plan's; where that leaves a falling block before its support, `DW1002` says
/// so of the emitted sequence.
pub(super) fn order(plan: &Plan, shipped: &BTreeMap<String, Vec<u8>>) -> Vec<usize> {
    let placed: Vec<_> = plan
        .placed_pieces()
        .flat_map(|p| p.templates.iter().map(move |t| (p, t)))
        .collect();
    let writes = crate::par::map_within(
        &placed,
        |(_, t)| {
            shipped
                .get(&t.structure_file)
                .map_or(0, |b| crate::admit::structure::decompressed_len(b))
        },
        TEMPLATE_DECODE_BYTES,
        |(p, t)| {
            let bytes = shipped.get(&t.structure_file).map_or(&[][..], |b| &b[..]);
            Writes::read(bytes, p.rotation.bbox(t.pos, t.size), |c| {
                let r = p.rotation.transform(c);
                std::array::from_fn(|i| t.pos[i] + r[i])
            })
        },
    );
    arrange(&writes)
}

/// [`order`] over what each template writes.
fn arrange(writes: &[Writes]) -> Vec<usize> {
    let n = writes.len();
    // `(a, b)`: `b`, later in the plan, holds up a falling block of `a`.
    let mut held_by: BTreeSet<(usize, usize)> = BTreeSet::new();
    for (a, w) in writes.iter().enumerate() {
        for c in &w.needs {
            for (b, later) in writes.iter().enumerate().skip(a + 1) {
                if later.has(&later.holds, *c) {
                    held_by.insert((a, b));
                }
            }
        }
    }
    if held_by.is_empty() {
        return (0..n).collect();
    }
    // What goes down before each: the earlier templates it writes over, then
    // the supports, each unless it would have to wait for what waits for it.
    let mut before: Vec<BTreeSet<usize>> = (0..n)
        .map(|j| (0..j).filter(|i| writes[*i].meets(&writes[j])).collect())
        .collect();
    let waits_for = |before: &[BTreeSet<usize>], from: usize, on: usize| {
        let mut seen = BTreeSet::from([from]);
        let mut open = vec![from];
        while let Some(k) = open.pop() {
            if k == on {
                return true;
            }
            open.extend(before[k].iter().copied().filter(|p| seen.insert(*p)));
        }
        false
    };
    for (a, b) in held_by {
        if !waits_for(&before, b, a) {
            before[a].insert(b);
        }
    }
    // The plan's order, each template preceded by what it waits for.
    let mut out: Vec<usize> = Vec::with_capacity(n);
    let mut done = vec![false; n];
    for start in 0..n {
        let mut open = vec![start];
        while let Some(&k) = open.last() {
            match before[k].iter().find(|p| !done[**p]) {
                Some(p) if !done[k] => open.push(*p),
                _ => {
                    if !std::mem::replace(&mut done[k], true) {
                        out.push(k);
                    }
                    open.pop();
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A template over the box, laid whole: `fall` is its falling blocks' cells,
    /// each of which needs the cell under it.
    fn laid(min: [i32; 3], max: [i32; 3], fall: &[[i32; 3]]) -> Writes {
        let cells: usize = (0..3).map(|i| (max[i] - min[i] + 1) as usize).product();
        Writes {
            min,
            max,
            laid: vec![u64::MAX; cells.div_ceil(64)],
            holds: vec![u64::MAX; cells.div_ceil(64)],
            needs: fall.iter().map(|c| [c[0], c[1] - 1, c[2]]).collect(),
        }
    }

    #[test]
    fn a_support_goes_down_before_the_sand_it_holds() {
        let far = |x| laid([x, 0, 0], [x + 3, 3, 3], &[]);
        let quay = laid([0, 4, 0], [3, 7, 3], &[[1, 4, 1]]);
        let bay = laid([0, 0, 0], [3, 3, 3], &[]);
        let w = [far(100), quay, far(200), bay, far(300)];
        assert_eq!(arrange(&w), [0, 3, 1, 2, 4]);
        // Nothing hangs over a later one: the plan's order, untouched.
        assert_eq!(arrange(&w[2..]), [0, 1, 2]);
    }

    #[test]
    fn two_that_write_one_cell_keep_the_plans_order() {
        // The support writes over the sand's own template, so it stays after it.
        let quay = laid([0, 4, 0], [3, 7, 3], &[[1, 4, 1]]);
        let over = laid([0, 0, 0], [3, 4, 3], &[]);
        assert_eq!(arrange(&[quay, over]), [0, 1]);
        // And what the support itself writes over comes before it does.
        let quay = laid([0, 4, 0], [3, 7, 3], &[[1, 4, 1]]);
        let under = laid([0, 0, 0], [9, 1, 3], &[]);
        let bay = laid([0, 0, 0], [3, 3, 3], &[]);
        assert_eq!(arrange(&[quay, under, bay]), [1, 2, 0]);
    }
}
