//! **The one resident budget** every structure the compiler pages is held to
//! (ADR-0037 §1): the closures' edge lists by chunk ([`super::chunks`]), the
//! window snapshot's pages ([`super::pages`]), the section store's index
//! arrays (`crate::compiler::sections`) and whatever pages next.
//!
//! Each paged structure **states the working set its walk needs** as a
//! [`Need`], in bytes, measured from what it has had to hold — never set by a
//! host — and the budget is the sum of the needs stated. Every structure
//! counts the bytes it holds in memory against one process-wide total
//! ([`resident`]); past the budget, the structure that just grew gives up its
//! least recently used holdings first, then every other registered structure
//! is asked ([`relieve`]), until the total stands at three quarters of the
//! budget. What a structure answers never depends on what is resident: a
//! holding given up is read back from its scratch file when next asked.
//!
//! A test may put a budget of its own in force on its thread
//! ([`with_budget`]): it then binds each structure that thread (and the
//! workers the graph spawns from it, [`super::World`]'s parallel maps carry
//! it) grows, **each alone**, to that many bytes, so one test paging its
//! graph to nothing moves no other test's holdings. A structure every graph
//! in the process shares (the snapshot's store) still gives up the pages
//! others hold under it; they are read back when next asked.

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock, Weak};

/// **A paged structure's stated working set**, in bytes: what its walk needs
/// resident, with a floor below which no measurement takes it.
pub(crate) struct Need {
    bytes: AtomicUsize,
    floor: usize,
    name: &'static str,
    listed: AtomicBool,
}

impl Need {
    pub(crate) const fn new(name: &'static str, floor: usize) -> Need {
        Need {
            bytes: AtomicUsize::new(0),
            floor,
            name,
            listed: AtomicBool::new(false),
        }
    }

    /// State the need as `bytes` when that is more than stated so far.
    pub(crate) fn raise(&'static self, bytes: usize) {
        self.list();
        if self.bytes.fetch_max(bytes, Ordering::Relaxed) < bytes {
            let total = needs()
                .lock()
                .expect("needs")
                .iter()
                .map(|n| n.bytes())
                .sum();
            TOTAL.store(total, Ordering::Relaxed);
        }
    }

    /// The need as stated, at least its floor.
    pub(crate) fn bytes(&self) -> usize {
        self.bytes.load(Ordering::Relaxed).max(self.floor)
    }

    fn list(&'static self) {
        if !self.listed.swap(true, Ordering::Relaxed) {
            let mut n = needs().lock().expect("needs");
            n.push(self);
            TOTAL.store(n.iter().map(|n| n.bytes()).sum(), Ordering::Relaxed);
        }
    }
}

/// The sum of the needs stated, kept as they are raised so the budget is one
/// load on the paths that push and read.
static TOTAL: AtomicUsize = AtomicUsize::new(0);

fn needs() -> &'static Mutex<Vec<&'static Need>> {
    static N: OnceLock<Mutex<Vec<&'static Need>>> = OnceLock::new();
    N.get_or_init(|| Mutex::new(Vec::new()))
}

/// Every need stated so far, by name, in the order first stated.
pub(crate) fn needs_stated() -> Vec<(&'static str, usize)> {
    needs()
        .lock()
        .expect("needs")
        .iter()
        .map(|n| (n.name, n.bytes()))
        .collect()
}

/// **The resident budget in force on this thread**, in bytes: the sum of the
/// needs stated, or what a test put in force.
pub(crate) fn budget() -> usize {
    match override_here() {
        0 => TOTAL.load(Ordering::Relaxed),
        b => b,
    }
}

thread_local! {
    static OVERRIDE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The budget a test put in force on this thread; `0` for none.
pub(crate) fn override_here() -> usize {
    OVERRIDE.with(std::cell::Cell::get)
}

/// Run `f` with the resident budget at `bytes` on this thread (`0`: none),
/// binding each structure this thread grows, alone, to it.
pub(crate) fn with_budget<R>(bytes: usize, f: impl FnOnce() -> R) -> R {
    let was = OVERRIDE.with(|b| b.replace(bytes));
    TICK_HERE.with(|t| t.set(t.get().max(TICK.load(Ordering::Relaxed))));
    let out = f();
    OVERRIDE.with(|b| b.set(was));
    out
}

/// Bytes every registered structure holds in memory now.
static RESIDENT: AtomicUsize = AtomicUsize::new(0);
/// The use clock every structure orders its holdings by.
static TICK: AtomicU64 = AtomicU64::new(0);

thread_local! {
    /// The use clock under a test's budget: the thread's own, from where the
    /// process's stood when the budget came in force. Uses between two ticks
    /// stand level, so a tick of another thread's would part them.
    static TICK_HERE: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// The bytes every registered structure holds in memory now.
pub(crate) fn resident() -> usize {
    RESIDENT.load(Ordering::Relaxed)
}

/// Count `bytes` as held.
pub(crate) fn hold(bytes: usize) {
    RESIDENT.fetch_add(bytes, Ordering::Relaxed);
}

/// Count `bytes` as given up.
pub(crate) fn release(bytes: usize) {
    RESIDENT.fetch_sub(bytes, Ordering::Relaxed);
}

/// The next tick of the use clock in force on this thread.
pub(crate) fn tick() -> u64 {
    match override_here() {
        0 => TICK.fetch_add(1, Ordering::Relaxed),
        _ => TICK_HERE.with(|t| {
            t.set(t.get() + 1);
            t.get()
        }),
    }
}

/// The use clock as it stands, advanced by no one: what a use that brings
/// nothing in is stamped with. The clock is one word every thread shares, so
/// a use that advanced it would make each read of each cell on every thread
/// wait for the others'.
pub(crate) fn now() -> u64 {
    match override_here() {
        0 => TICK.load(Ordering::Relaxed),
        _ => TICK_HERE.with(std::cell::Cell::get),
    }
}

/// **A structure that can give memory up**: asked for `want` bytes, it gives
/// up its least recently used holdings until that many are freed or none is
/// left to give, without waiting on a lock another thread holds, and answers
/// the bytes freed.
pub(crate) trait Pageable: Send + Sync {
    fn give_up(&self, want: usize) -> usize;
}

/// **What a structure may be asked to give up**: what it holds over three
/// quarters of its stated need. A structure brought under the budget gives up
/// its own excess first and only that; what another structure's growth pushed
/// the total over is asked of that structure in its turn, so no structure is
/// emptied for another's growth, and a paged walk within its need keeps its
/// working set.
pub(crate) fn spare(held: usize, need: usize) -> usize {
    held.saturating_sub(need / 4 * 3)
}

/// What the structure that just grew is asked for: the total's excess over
/// the target, and no more than its own spare.
fn asked(over: usize, held: usize, need: usize) -> usize {
    over.min(spare(held, need))
}

/// **What a structure holding `held` bytes over a need of `need` gives up as
/// the total and the budget now stand**: nothing while the total is within
/// the budget, else its part of what brings the total to three quarters of
/// it. A relief that waited for its turn, or that raised a need, asks this
/// again before it gives anything up: what it was asked for before belongs to
/// a total another relief has since brought down, or to a budget since raised.
pub(crate) fn wanted(held: usize, need: usize) -> usize {
    wanted_of(resident(), budget(), held, need)
}

fn wanted_of(total: usize, budget: usize, held: usize, need: usize) -> usize {
    if total <= budget {
        return 0;
    }
    asked(total - budget / 4 * 3, held, need)
}

/// A registered structure: its identity, which [`relieve`] skips when asking
/// the others.
pub(crate) type Id = usize;

type Registry = Mutex<Vec<(Id, Weak<dyn Pageable>)>>;

fn registry() -> &'static Registry {
    static R: OnceLock<Registry> = OnceLock::new();
    R.get_or_init(|| Mutex::new(Vec::new()))
}

/// Register a structure under `id` (its address, [`id_of`]); the registry
/// forgets a structure once it is dropped.
pub(crate) fn join(id: Id, w: Weak<dyn Pageable>) {
    let mut r = registry().lock().expect("registry");
    r.retain(|(_, w)| w.strong_count() > 0);
    r.push((id, w));
}

/// The identity a structure registers under: its address.
pub(crate) fn id_of<T: ?Sized>(t: &T) -> Id {
    t as *const T as *const () as usize
}

/// **Bring the resident bytes under the budget**, after structure `me`,
/// holding `held` bytes, grew: `own(want)` gives up `me`'s own holdings (the
/// caller holds `me`'s lock, so it is asked directly), then every other
/// registered structure is asked, until the total stands at three quarters
/// of the budget. Under a test's budget, `me` alone is held to it.
pub(crate) fn relieve(me: Id, held: usize, need: usize, mut own: impl FnMut(usize) -> usize) {
    let b = override_here();
    if b != 0 {
        if held > b {
            own(held - b);
        }
        return;
    }
    if resident() <= budget() {
        return;
    }
    let want = wanted(held, need);
    if want > 0 {
        own(want);
    }
    // Read again: a relief of its own may have raised the need, and the
    // budget with it.
    let over = || resident().saturating_sub(budget() / 4 * 3);
    if over() == 0 {
        return;
    }
    let others: Vec<std::sync::Arc<dyn Pageable>> = registry()
        .lock()
        .expect("registry")
        .iter()
        .filter(|(id, _)| *id != me)
        .filter_map(|(_, w)| w.upgrade())
        .collect();
    for o in others {
        let want = over();
        if want == 0 {
            break;
        }
        o.give_up(want);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A structure is asked for its own excess and no more** (ADR-0037 §1):
    /// what it holds over three quarters of its need, capped by the total's
    /// excess; one within three quarters of its need is asked for nothing,
    /// however far over the total stands.
    #[test]
    fn a_structure_gives_up_its_own_excess_and_no_more() {
        assert_eq!(spare(100, 80), 40);
        assert_eq!(spare(60, 80), 0);
        assert_eq!(spare(0, 0), 0);
        assert_eq!(asked(1_000_000, 100, 80), 40);
        assert_eq!(asked(10, 100, 80), 10);
        assert_eq!(asked(1_000_000, 60, 80), 0);
        assert_eq!(asked(1_000_000, 100, 0), 100);
    }

    /// **A relief asks for what is over now**: nothing once the total is
    /// within the budget — another relief brought it there, or a raised need
    /// raised the budget — and its own part of the excess while it is not.
    #[test]
    fn a_relief_asks_for_nothing_once_the_total_is_within_the_budget() {
        // 100 held against a need of 80 and a budget of 80: down to 60.
        assert_eq!(wanted_of(100, 80, 100, 80), 40);
        // The need doubled, and the budget with it.
        assert_eq!(wanted_of(100, 160, 100, 160), 0);
        // Another relief brought the total down first.
        assert_eq!(wanted_of(60, 80, 60, 80), 0);
        assert_eq!(wanted_of(75, 80, 75, 80), 0);
    }
}
