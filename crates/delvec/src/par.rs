//! Ordered parallel map: the one way `delvec` spreads work over cores.
//!
//! [`map`] runs a function over a slice on several threads and returns the
//! results **in the slice's order**, whatever order the threads finished in.
//! Each result is computed from its own item alone; nothing a worker computes
//! reaches another worker or depends on which thread ran it. A caller then
//! folds the results sequentially, in that fixed order, so its output is the
//! output of the sequential loop it replaced (ADR-0006), at any thread count.
//!
//! **Thread count.** [`threads`]: the `DELVEC_THREADS` environment variable
//! when it is a positive integer, otherwise the host's available parallelism
//! (`std::thread::available_parallelism`), otherwise 1. `DELVEC_THREADS=1`
//! runs every map on the calling thread. The count changes how long a build
//! takes and never what it emits.
//!
//! **One budget** (spec-0152 §7). The count is the process's, not a map's:
//! at most [`threads`] workers run over every map in flight, a map nested in
//! another's item included. The thread that calls a map is one of them; a map
//! takes a helper from the budget only while one is free, and every worker of
//! a map takes another, item by item, as one comes free — so a map nested in
//! a slow item gets the helpers its siblings give back.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

/// The number of threads [`map`] uses; see the module docs.
pub fn threads() -> usize {
    #[cfg(test)]
    if let Some(n) = HERE.with(std::cell::Cell::get) {
        return n;
    }
    static THREADS: OnceLock<usize> = OnceLock::new();
    *THREADS.get_or_init(|| {
        std::env::var("DELVEC_THREADS")
            .ok()
            .and_then(|v| v.trim().parse::<usize>().ok())
            .filter(|&n| n > 0)
            .or_else(|| std::thread::available_parallelism().ok().map(|n| n.get()))
            .unwrap_or(1)
    })
}

/// **The workers a process may run at once**: `total` of them, the thread
/// that holds the budget first among them, and `free` the helpers not taken.
pub(crate) struct Budget {
    total: usize,
    free: AtomicUsize,
    /// The most workers that stood at once, for a test.
    most: AtomicUsize,
}

impl Budget {
    fn new(total: usize) -> Self {
        let total = total.max(1);
        Budget {
            total,
            free: AtomicUsize::new(total - 1),
            most: AtomicUsize::new(1),
        }
    }

    /// Take one helper, when one is free.
    fn take(&self) -> bool {
        let took = self
            .free
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |f| f.checked_sub(1))
            .is_ok();
        if took {
            let now = self.total - self.free.load(Ordering::Acquire);
            self.most.fetch_max(now, Ordering::AcqRel);
        }
        took
    }

    fn give(&self) {
        self.free.fetch_add(1, Ordering::AcqRel);
    }

    /// The most workers that stood at once under this budget.
    #[cfg(test)]
    pub(crate) fn most(&self) -> usize {
        self.most.load(Ordering::Acquire)
    }
}

/// The process's budget: [`threads`] workers.
fn process_budget() -> &'static Budget {
    static B: OnceLock<Budget> = OnceLock::new();
    B.get_or_init(|| Budget::new(threads()))
}

thread_local! {
    /// The budget this thread's maps draw on: the one its map's caller drew
    /// on, for a helper; the process's otherwise.
    static MINE: std::cell::Cell<Option<&'static Budget>> = const { std::cell::Cell::new(None) };
}

/// The budget a map called on this thread draws on.
fn budget() -> &'static Budget {
    MINE.with(std::cell::Cell::get)
        .unwrap_or_else(process_budget)
}

#[cfg(test)]
thread_local! {
    static HERE: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// Run `f` with [`threads`] answering `n` on this thread, and every map it
/// calls — nested ones included — under a budget of `n` workers of its own:
/// a unit test whose binding needs the engine at more than one thread sets
/// its own count, as the suite runs at `DELVEC_THREADS=1` (spec-0126 §5.4).
#[cfg(test)]
pub(crate) fn with_threads<R>(n: usize, f: impl FnOnce() -> R) -> R {
    assert!(n > 0, "a thread count is positive");
    let b: &'static Budget = Box::leak(Box::new(Budget::new(n)));
    let was = HERE.with(|h| h.replace(Some(n)));
    let was_b = MINE.with(|m| m.replace(Some(b)));
    let r = f();
    HERE.with(|h| h.set(was));
    MINE.with(|m| m.set(was_b));
    r
}

/// The budget [`with_threads`] set on this thread, for a test that counts
/// the workers under it.
#[cfg(test)]
pub(crate) fn this_budget() -> &'static Budget {
    budget()
}

/// `items.iter().map(f).collect()`, computed on up to [`threads`] threads.
///
/// Items are handed out one at a time from a shared counter, so a slow item
/// does not hold up a fixed share of the rest. A panic in `f` propagates to
/// the caller once every thread has stopped.
pub fn map<T, R, F>(items: &[T], f: F) -> Vec<R>
where
    T: Sync,
    R: Send,
    F: Fn(&T) -> R + Sync,
{
    map_in(budget(), items, f)
}

/// [`map`] under `budget`: the one implementation.
fn map_in<T, R, F>(budget: &'static Budget, items: &[T], f: F) -> Vec<R>
where
    T: Sync,
    R: Send,
    F: Fn(&T) -> R + Sync,
{
    if items.len() <= 1 || budget.total <= 1 {
        return items.iter().map(f).collect();
    }
    let next = AtomicUsize::new(0);
    let slots: Vec<Mutex<Option<R>>> = (0..items.len()).map(|_| Mutex::new(None)).collect();
    let panicked: Mutex<Option<Box<dyn std::any::Any + Send>>> = Mutex::new(None);
    let said = crate::compiler::notes::inherited();
    std::thread::scope(|scope| {
        let ctx = Ctx {
            budget,
            items,
            f: &f,
            next: &next,
            slots: &slots,
            panicked: &panicked,
            said: &said,
        };
        ctx.work(scope);
    });
    if let Some(p) = panicked
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
    {
        std::panic::resume_unwind(p);
    }
    slots
        .into_iter()
        .map(|s| {
            s.into_inner()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .expect("every item is computed exactly once")
        })
        .collect()
}

/// What every worker of one map shares.
struct Ctx<'a, T, R, F> {
    budget: &'static Budget,
    items: &'a [T],
    f: &'a F,
    next: &'a AtomicUsize,
    slots: &'a [Mutex<Option<R>>],
    panicked: &'a Mutex<Option<Box<dyn std::any::Any + Send>>>,
    said: &'a Option<crate::compiler::notes::Said>,
}

impl<T, R, F> Clone for Ctx<'_, T, R, F> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T, R, F> Copy for Ctx<'_, T, R, F> {}

impl<'a, T, R, F> Ctx<'a, T, R, F>
where
    T: Sync,
    R: Send,
    F: Fn(&T) -> R + Sync,
{
    /// Take items until none is left, taking a helper for this map whenever
    /// one is free and an item is left untaken.
    fn work<'s>(self, scope: &'s std::thread::Scope<'s, 'a>)
    where
        'a: 's,
    {
        loop {
            let i = self.next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = self.items.get(i) else {
                break;
            };
            if i + 1 < self.items.len() {
                self.recruit(scope);
            }
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (self.f)(item)));
            match r {
                Ok(r) => {
                    *self.slots[i]
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(r);
                }
                Err(p) => {
                    let mut first = self
                        .panicked
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    if first.is_none() {
                        *first = Some(p);
                    }
                    // No item after a panic is taken.
                    self.next.store(self.items.len(), Ordering::Relaxed);
                    break;
                }
            }
        }
    }

    fn recruit<'s>(self, scope: &'s std::thread::Scope<'s, 'a>)
    where
        'a: 's,
    {
        if !self.budget.take() {
            return;
        }
        scope.spawn(move || {
            MINE.with(|m| m.set(Some(self.budget)));
            crate::compiler::notes::inherit(self.said.clone());
            self.work(scope);
            self.budget.give();
        });
    }
}

/// Compute `f` over `items` on up to [`threads`] threads and hand each result
/// to `sink` on the calling thread, **in item order**, stopping at the first
/// `Err` the sink returns.
///
/// Unlike [`map`], at most a few results per thread are held at once: the
/// items are taken in windows, each window computed in parallel and drained
/// into `sink` before the next starts. This is the form for results that are
/// large, such as a decoded template's cells.
pub fn try_for_each_ordered<T, R, E, F, S>(items: &[T], f: F, mut sink: S) -> Result<(), E>
where
    T: Sync,
    R: Send,
    F: Fn(&T) -> R + Sync,
    S: FnMut(R) -> Result<(), E>,
{
    let budget = budget();
    let window = (budget.total * 2).max(1);
    for chunk in items.chunks(window) {
        for r in map_in(budget, chunk, &f) {
            sink(r)?;
        }
    }
    Ok(())
}

/// `items.iter().map(f).collect()`, computed on up to [`threads`] threads,
/// **holding at most `cap` of `weight` at once**: the items are taken in
/// order in waves, each wave the longest run whose weights sum to at most
/// `cap` (an item heavier than `cap` is a wave of its own), each wave computed
/// with [`map`] and its results moved out before the next starts. For work
/// whose transient — a decoded template's tree — is many times its item and
/// would otherwise stand once per thread at the same moment (ADR-0037 §5
/// item 3). The results are those of [`map`], in item order, at any `cap` and
/// any thread count.
pub fn map_within<T, R, F, W>(items: &[T], weight: W, cap: usize, f: F) -> Vec<R>
where
    T: Sync,
    R: Send,
    F: Fn(&T) -> R + Sync,
    W: Fn(&T) -> usize,
{
    let budget = budget();
    let mut out = Vec::with_capacity(items.len());
    let mut start = 0;
    while start < items.len() {
        let mut end = start + 1;
        let mut held = weight(&items[start]);
        while end < items.len() {
            let w = weight(&items[end]);
            if held.saturating_add(w) > cap {
                break;
            }
            held += w;
            end += 1;
        }
        out.extend(map_in(budget, &items[start..end], &f));
        start = end;
    }
    out
}

/// **Give the allocator's freed memory back to the system** (spec-0152 §7,
/// §11): the bench calls it after each check and each group it folds.
///
/// Workers come and go with every map, and on glibc each allocates from an
/// arena of its own; what a worker freed stays in its arena, where no other
/// thread's allocation reuses it, so the checks a group runs side by side
/// leave their transient memory resident after them. This returns the free pages of every arena to the system. It moves
/// no value and no byte of output; what it costs is counted
/// ([`given_back`]). Elsewhere the system allocator returns freed memory
/// itself, and this does nothing.
pub fn give_back() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        let at = std::time::Instant::now();
        let was = resident_pages();
        // SAFETY: `malloc_trim` takes no pointer and only releases free
        // memory the allocator holds; it is safe to call from any thread.
        unsafe {
            libc::malloc_trim(0);
        }
        let now = resident_pages();
        GIVEN.0.fetch_add(1, Ordering::Relaxed);
        GIVEN.1.fetch_add(
            u64::try_from(at.elapsed().as_nanos()).unwrap_or(u64::MAX),
            Ordering::Relaxed,
        );
        GIVEN
            .2
            .fetch_add(was.saturating_sub(now), Ordering::Relaxed);
    }
}

/// How often [`give_back`] ran, the nanoseconds it took, and the resident
/// pages it gave back, over the process.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
static GIVEN: (
    std::sync::atomic::AtomicU64,
    std::sync::atomic::AtomicU64,
    std::sync::atomic::AtomicU64,
) = (
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
);

/// This process's resident pages, as the system counts them.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn resident_pages() -> u64 {
    std::fs::read_to_string("/proc/self/statm")
        .ok()
        .and_then(|s| s.split_whitespace().nth(1)?.parse().ok())
        .unwrap_or(0)
}

/// What [`give_back`] did over the process, as one line.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
pub fn given_back() -> Option<String> {
    // SAFETY: `sysconf` reads a constant of the system.
    let page = u64::try_from(unsafe { libc::sysconf(libc::_SC_PAGESIZE) }).unwrap_or(4096);
    Some(format!(
        "allocator: freed memory given back {} time(s) in {} ms, {} MB",
        GIVEN.0.load(Ordering::Relaxed),
        GIVEN.1.load(Ordering::Relaxed) / 1_000_000,
        GIVEN.2.load(Ordering::Relaxed) * page / 1_000_000
    ))
}

/// What [`give_back`] did over the process: nothing, here.
#[cfg(not(all(target_os = "linux", target_env = "gnu")))]
pub fn given_back() -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    /// The thread count these tests run the maps at, set here rather than
    /// read from `DELVEC_THREADS`: CI runs the suite at `DELVEC_THREADS=1`
    /// (spec-0126 §5.4), where [`super::map`] never leaves the calling thread.
    const THREADS: usize = 4;

    /// The waves of [`super::map_within`] hold at most the cap, an item over
    /// the cap stands alone, and the results are [`super::map`]'s in order.
    #[test]
    fn a_map_within_a_cap_holds_no_more_at_once_and_answers_as_map_does() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let items: Vec<usize> = vec![3, 5, 9, 1, 1, 1, 1, 20, 2, 2, 7, 7, 7, 1];
        let held = AtomicUsize::new(0);
        let most = AtomicUsize::new(0);
        let got = super::with_threads(THREADS, || {
            super::map_within(
                &items,
                |&w| w,
                8,
                |&w| {
                    let now = held.fetch_add(w, Ordering::SeqCst) + w;
                    most.fetch_max(now, Ordering::SeqCst);
                    std::thread::sleep(std::time::Duration::from_millis(5));
                    held.fetch_sub(w, Ordering::SeqCst);
                    w * 10
                },
            )
        });
        assert_eq!(got, super::map(&items, |&w| w * 10));
        // At most the cap stands at once, except the one item heavier than it.
        assert!(
            most.load(Ordering::SeqCst) <= 20,
            "{}",
            most.load(Ordering::SeqCst)
        );
        // The waves, derived as the function derives them, by weight alone.
        let mut seen = Vec::new();
        let mut start = 0;
        while start < items.len() {
            let mut end = start + 1;
            let mut h = items[start];
            while end < items.len() && h + items[end] <= 8 {
                h += items[end];
                end += 1;
            }
            seen.push(items[start..end].to_vec());
            start = end;
        }
        assert_eq!(
            seen,
            vec![
                vec![3, 5],
                vec![9],
                vec![1, 1, 1, 1],
                vec![20],
                vec![2, 2],
                vec![7],
                vec![7],
                vec![7, 1]
            ]
        );
    }

    /// The results come back in item order however the work was scheduled:
    /// items finish out of order on purpose (later items are cheaper).
    #[test]
    fn results_come_back_in_item_order() {
        let items: Vec<u64> = (0..200).collect();
        let got = super::with_threads(THREADS, || {
            super::map(&items, |&i| {
                let mut acc = i;
                for k in 0..(200 - i) * 500 {
                    acc = acc.wrapping_mul(6364136223846793005).wrapping_add(k);
                }
                (i, acc)
            })
        });
        let want: Vec<(u64, u64)> = items
            .iter()
            .map(|&i| {
                let mut acc = i;
                for k in 0..(200 - i) * 500 {
                    acc = acc.wrapping_mul(6364136223846793005).wrapping_add(k);
                }
                (i, acc)
            })
            .collect();
        assert_eq!(got, want);
    }

    /// The sink sees every result in item order and nothing after its first
    /// refusal.
    #[test]
    fn the_sink_sees_results_in_order_and_stops_at_its_refusal() {
        let items: Vec<usize> = (0..97).collect();
        let mut seen = Vec::new();
        let r = super::with_threads(THREADS, || {
            super::try_for_each_ordered(
                &items,
                |&i| i * 3,
                |v| {
                    if v == 150 {
                        return Err(v);
                    }
                    seen.push(v);
                    Ok(())
                },
            )
        });
        assert_eq!(r, Err(150));
        assert_eq!(seen, (0..50).map(|i| i * 3).collect::<Vec<_>>());
    }

    /// **One budget over every map in flight** (spec-0152 §7): maps nested
    /// three deep, each item of the innermost counting the threads inside
    /// it at once, never stand more than the budget's workers — counted
    /// from outside the budget, by the items themselves — and do stand more
    /// than one, so the count binds to a map that ran in parallel.
    #[test]
    fn nested_maps_never_run_more_workers_than_the_budget() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        for n in [1usize, 2, 3, 8] {
            let inside = AtomicUsize::new(0);
            let most = AtomicUsize::new(0);
            let outer: Vec<usize> = (0..7).collect();
            let (got, budget_most) = super::with_threads(n, || {
                let got = super::map(&outer, |&a| {
                    let mid: Vec<usize> = (0..5).collect();
                    super::map(&mid, |&b| {
                        let inner: Vec<usize> = (0..9).collect();
                        super::map(&inner, |&c| {
                            let now = inside.fetch_add(1, Ordering::SeqCst) + 1;
                            most.fetch_max(now, Ordering::SeqCst);
                            std::thread::sleep(std::time::Duration::from_micros(300));
                            inside.fetch_sub(1, Ordering::SeqCst);
                            a * 100 + b * 10 + c
                        })
                        .into_iter()
                        .sum::<usize>()
                    })
                    .into_iter()
                    .sum::<usize>()
                });
                (got, super::this_budget().most())
            });
            let want: Vec<usize> = outer
                .iter()
                .map(|&a| {
                    (0..5)
                        .map(|b| (0..9).map(|c| a * 100 + b * 10 + c).sum::<usize>())
                        .sum()
                })
                .collect();
            assert_eq!(got, want, "the nested maps answer as the loops do at {n}");
            let most = most.load(Ordering::SeqCst);
            eprintln!(
                "nested-map binding: {} innermost item(s) at {n} thread(s); at most {most} at \
                 once, the budget's most {budget_most}",
                7 * 5 * 9
            );
            assert!(most <= n, "{most} items ran at once under a budget of {n}");
            assert!(
                budget_most <= n,
                "{budget_most} workers stood under a budget of {n}"
            );
            if n > 1 {
                assert!(most > 1, "a budget of {n} ran the items one at a time");
            }
        }
    }
}
