//! **A check only reads** (ADR-0040; spec-0151 §1 to §5): the bench a build's
//! checks run on, the two trees a build writes, and the types that keep what a
//! check yields away from what emission writes.
//!
//! A build does three kinds of work. A *derivation* computes a fact. *Emission*
//! writes the player tree from the campaign and the derivations. A *check*
//! judges what was declared against the derivations and the emitted bytes, and
//! writes the proving tree. Nothing a check yields is read by a derivation or
//! by emission, and these types are what hold that:
//!
//! - [`Derived`] is a derivation's result: the value emission writes from, and
//!   the [`Shortfalls`] — what it could not derive — which only a check can
//!   refuse ([`Shortfalls::refuse`] takes a [`Sink`]).
//! - [`Underivable`] is a derivation whose input gives it nothing to derive
//!   from. Its code is of the validity kind, and it stops the build in every
//!   mode.
//! - [`Check`] is `{ id, codes, run }`, `run` a function item of the one
//!   signature `fn(&Reads, &mut Sink) -> Verdict`. It captures nothing, so
//!   whatever it judges it asks of [`Reads`].
//! - [`Reads`] hands a check the facts it was given, by [`FactId`], and records
//!   each id it hands, in the order asked. It hands nothing else.
//! - [`Sink`] is where a check writes: a finding, a binding line, a file of the
//!   proving tree, and a value kept for a later check, which that check reads
//!   as a fact. [`Sink::put`] refuses a path of the player tree.
//! - [`Checks`] is the bench. Checks are registered in one fixed order
//!   ([`Checks::new`] takes the registry), which is the order their findings
//!   print in; the bench refuses to run one out of that order. In a look build
//!   ([`Mode::Look`]) it runs nothing.
//! - [`PlayerTree`] is what emission is handed. [`PlayerTree::put`] refuses a
//!   path of the proving tree.
//!
//! [`tree_of`] is the one place a path is classed.

pub mod cost;
pub mod fingerprint;
pub mod store;

use std::any::Any;
use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::marker::PhantomData;
use std::sync::{Arc, Mutex, OnceLock};

use delvewright_dsl::{Diagnostic, DwCode, Intents, Kind, Severity};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

pub use fingerprint::Print;
pub use store::Store;
use store::{FileOp, KeptRecord, Outcome, Read, Row, Trace, Yield};

use crate::compiler::emit::{BuildFailure, BuildOutput};
use crate::compiler::failure::Failure;
use crate::compiler::plan::Plan;

// ------------------------------------------------------------------ the trees

/// Which tree a path of a build belongs to (spec-0151 §1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tree {
    /// What a player's server runs and a player's client loads. Written by
    /// emission alone.
    Player,
    /// Everything a build writes to be judged by. Written by checks alone.
    Proving,
    /// `manifest.json`, which indexes both and is written last.
    Index,
}

/// The paths of the player tree: a directory (ending `/`) or a file.
pub const PLAYER_PATHS: &[&str] = &[
    "datapack/",
    "server/",
    "creator-datapack/",
    "resourcepack.zip",
    "SKINS.md",
];

/// The paths of the proving tree: a directory (ending `/`) or a file.
pub const PROVING_PATHS: &[&str] = &[
    "validation/",
    "packtest-datapack/",
    "trials/",
    "critical-path.json",
    "render-plan.json",
];

/// The index both trees are listed in.
pub const INDEX_PATH: &str = "manifest.json";

/// **The one table a path of a build is classed by** (spec-0151 §1): the
/// player tree, the proving tree, or the index. `None` for a path neither row
/// holds — which no build writes: [`PlayerTree::put`] and [`Sink::put`] refuse
/// one, and the table's test reds on one.
pub fn tree_of(path: &str) -> Option<Tree> {
    let holds = |rows: &[&str]| {
        rows.iter().any(|r| {
            if r.ends_with('/') {
                path.starts_with(r) && path.len() > r.len()
            } else {
                path == *r
            }
        })
    };
    if path == INDEX_PATH {
        Some(Tree::Index)
    } else if holds(PLAYER_PATHS) {
        Some(Tree::Player)
    } else if holds(PROVING_PATHS) {
        Some(Tree::Proving)
    } else {
        None
    }
}

/// Whether `path` is a file of the player tree.
pub fn is_player_path(path: &str) -> bool {
    tree_of(path) == Some(Tree::Player)
}

/// Which build this is (spec-0151 §4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Every check runs; the tree is the one a delve ships from.
    Proven,
    /// No check runs: the player tree alone, its manifest marked `look_only`,
    /// for a person to walk through.
    Look,
}

/// **The player tree, as emission is handed it**: a map no path of the
/// proving tree can enter.
#[derive(Debug, Default)]
pub struct PlayerTree {
    files: BuildOutput,
}

impl PlayerTree {
    /// An empty player tree.
    pub fn new() -> Self {
        PlayerTree::default()
    }

    /// Write one file.
    ///
    /// # Panics
    /// When `path` is not a path of the player tree: emission writes no byte
    /// of the proving tree (ADR-0040 §2).
    pub fn put(&mut self, path: String, bytes: Vec<u8>) {
        assert!(
            is_player_path(&path),
            "emission wrote `{path}`, which is not a path of the player tree (ADR-0040 §2)"
        );
        self.files.insert(path, bytes);
    }

    /// Write one file as canonical JSON.
    pub fn put_json(&mut self, path: &str, value: &Value) {
        self.put(path.to_string(), json_bytes(value));
    }

    /// The file at `path`, if emission wrote one.
    pub fn get(&self, path: &str) -> Option<&Vec<u8>> {
        self.files.get(path)
    }

    /// Whether emission wrote `path`.
    pub fn contains(&self, path: &str) -> bool {
        self.files.contains_key(path)
    }

    /// The files written so far.
    pub fn files(&self) -> &BuildOutput {
        &self.files
    }

    /// Run a writer that takes the tree as a map, and hold it to the player
    /// tree: every path the writer added is a player path.
    ///
    /// # Panics
    /// When the writer added a path outside the player tree.
    pub fn write_with<R>(&mut self, writer: impl FnOnce(&mut BuildOutput) -> R) -> R {
        let r = writer(&mut self.files);
        if let Some(stray) = self.files.keys().find(|k| !is_player_path(k)) {
            panic!(
                "emission wrote `{stray}`, which is not a path of the player tree (ADR-0040 §2)"
            );
        }
        r
    }

    /// The finished tree.
    pub fn into_files(self) -> BuildOutput {
        self.files
    }
}

fn json_bytes(value: &Value) -> Vec<u8> {
    let mut bytes = serde_json::to_vec_pretty(value).expect("json serializes");
    bytes.push(b'\n');
    bytes
}

// ------------------------------------------------------------- derivations

/// **What a derivation could not derive** (spec-0151 §3): the refusals in
/// waiting, in the order the derivation met them. Only a check takes them out
/// ([`Shortfalls::refuse`] asks for a [`Sink`]); anyone may count them.
#[derive(Debug, Default, Clone, Serialize)]
pub struct Shortfalls(Vec<Failure>);

impl Shortfalls {
    /// None.
    pub fn none() -> Self {
        Shortfalls(Vec::new())
    }

    /// How many.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Each, for a derivation that gathers those of its parts.
    pub fn into_failures(self) -> Vec<Failure> {
        self.0
    }

    /// The words of the first `n`, for the line a look build prints about
    /// itself. Counting and naming is not judging.
    pub fn first_words(&self, n: usize) -> Vec<String> {
        self.0
            .iter()
            .take(n)
            .map(|f| format!("{}: {}", f.code, one_line(&f.message)))
            .collect()
    }

    /// Refuse the first, with the code and the words it has at the ground.
    ///
    /// # Errors
    /// The first shortfall, as the build's refusal.
    pub fn refuse(&self, _sink: &mut Sink<'_>) -> Verdict {
        match self.0.first() {
            Some(f) => Err(BuildFailure::Diagnostic {
                code: f.code,
                message: f.message.clone(),
            }),
            None => Ok(()),
        }
    }

    /// Refuse the first, printing every further one as an error before it —
    /// the shape a rule that returns every refusal it found reports in.
    ///
    /// # Errors
    /// The first shortfall, as the build's refusal.
    pub fn refuse_listing(&self, _sink: &mut Sink<'_>) -> Verdict {
        if let Some((first, rest)) = self.0.split_first() {
            for extra in rest {
                eprintln!("{} [error] build: {}", extra.code, extra.message);
            }
            return Err(BuildFailure::Diagnostic {
                code: first.code,
                message: first.message.clone(),
            });
        }
        Ok(())
    }

    /// Join another derivation's shortfalls after these.
    pub fn extend(&mut self, other: Shortfalls) {
        self.0.extend(other.0);
    }

    /// Record one.
    ///
    /// # Panics
    /// In a build with debug assertions, when its code is of the validity kind: an input that gives nothing to
    /// derive from is [`Underivable`], never a shortfall (spec-0151 §3).
    pub fn push(&mut self, f: Failure) {
        debug_assert!(
            !matches!(f.code.kind(), Kind::Validity),
            "`{}` is of the validity kind, and a derivation records no shortfall under one: \
             it is underivable (spec-0151 §3)",
            f.code
        );
        self.0.push(f);
    }
}

fn one_line(s: &str) -> String {
    let first = s.split(['\n', '.']).next().unwrap_or(s).trim();
    if first.chars().count() > 120 {
        let cut: String = first.chars().take(117).collect();
        format!("{cut}…")
    } else {
        first.to_string()
    }
}

/// **A derivation's result** (spec-0151 §2, §3): the value emission writes
/// from, and its [`Shortfalls`].
///
/// The value is whole wherever the shortfalls are none. Where they are not,
/// it holds what could be derived — fewer seats than a wave has mobs, no route
/// for a walk — and emission writes that.
#[derive(Debug)]
pub struct Derived<T> {
    value: T,
    short: Shortfalls,
}

impl<T> Derived<T> {
    /// A derivation that derived everything.
    pub fn whole(value: T) -> Self {
        Derived {
            value,
            short: Shortfalls::none(),
        }
    }

    /// A derivation and what it could not derive.
    pub fn with_short(value: T, short: Vec<Failure>) -> Self {
        let mut shortfalls = Shortfalls::none();
        for f in short {
            shortfalls.push(f);
        }
        Derived {
            value,
            short: shortfalls,
        }
    }

    /// A derivation that derives all of its value or none of it: `fallback` is
    /// what emission writes from when it derived none.
    pub fn or(derived: Result<T, Failure>, fallback: impl FnOnce() -> T) -> Self {
        match derived {
            Ok(value) => Derived::whole(value),
            Err(f) => Derived::with_short(fallback(), vec![f]),
        }
    }

    /// The value, for emission and for the derivations after this one.
    pub fn value(&self) -> &T {
        &self.value
    }

    /// The shortfalls, for the check that refuses them.
    pub fn shortfalls(&self) -> &Shortfalls {
        &self.short
    }

    /// The value and the shortfalls, apart.
    pub fn split(self) -> (T, Shortfalls) {
        (self.value, self.short)
    }

    /// The same shortfalls over a value made from this one.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Derived<U> {
        Derived {
            value: f(self.value),
            short: self.short,
        }
    }
}

/// **The codes a derivation stops a build at** (spec-0151 §3, §5): every
/// validity code [`Underivable::new`] accepts. A test holds every declared code
/// to a check that lists it or to this list, and the constructor refuses a
/// code outside it.
pub const UNDERIVABLE: &[&str] = &[
    "DW0300", "DW0301", "DW0302", "DW0303", "DW0304", "DW0305", "DW0323", "DW0324", "DW0345",
    "DW0547", "DW0549", "DW0780", "DW0804", "DW0853", "DW0855", "DW0859", "DW0872", "DW0873",
    "DW1142", "DW1144", "DW1146", "DW1149",
];

/// **A derivation whose input gives it nothing to derive from** (spec-0151
/// §3): an anchor that resolves nowhere, a layout with no solution, a document
/// that does not parse. It stops the build in every mode, a look build
/// included, with a code whose kind is validity.
#[derive(Debug, Clone)]
pub struct Underivable(Failure);

impl Underivable {
    /// The input gives nothing to derive from, under `code`.
    ///
    /// # Panics
    /// When `code` is not of the validity kind: a derivation raises no
    /// diagnostic of any other kind (ADR-0040 §1); or, in a build with debug
    /// assertions, when it is not in [`UNDERIVABLE`], the list a derivation's
    /// stops are held to.
    pub fn new(code: DwCode, message: impl Into<String>) -> Self {
        Underivable::held_to(UNDERIVABLE, code, message)
    }

    /// [`Underivable::new`] against the list `listed` instead of
    /// [`UNDERIVABLE`], for the test that perturbs it.
    fn held_to(listed: &[&str], code: DwCode, message: impl Into<String>) -> Self {
        assert!(
            matches!(code.kind(), Kind::Validity),
            "`{code}` is not of the validity kind, and only a validity code stops a \
             derivation (spec-0151 §3)"
        );
        debug_assert!(
            listed.contains(&code.id()),
            "`{code}` stops a derivation and is not in `check::UNDERIVABLE` (spec-0151 §5)"
        );
        Underivable(Failure::new(code, message))
    }

    /// The failure it carries.
    pub fn failure(&self) -> &Failure {
        &self.0
    }
}

impl From<Underivable> for BuildFailure {
    fn from(u: Underivable) -> Self {
        BuildFailure::Diagnostic {
            code: u.0.code,
            message: u.0.message,
        }
    }
}

// ------------------------------------------------------------------- facts

/// **The name of a fact a check may read** and the type its value has.
pub struct FactId<T: ?Sized> {
    id: &'static str,
    varies: bool,
    _of: PhantomData<fn() -> *const T>,
}

impl<T: ?Sized> FactId<T> {
    /// A fact named `id`, whose value at one place in memory stays what it is
    /// for the whole build.
    pub const fn new(id: &'static str) -> Self {
        FactId {
            id,
            varies: false,
            _of: PhantomData,
        }
    }

    /// A fact named `id` whose value is handed anew for each run of the check
    /// that reads it (an edit batch's world, a derivation's shortfalls): its
    /// fingerprint is taken each time it is read, never from the build's
    /// memory of an earlier one.
    pub const fn varying(id: &'static str) -> Self {
        FactId {
            id,
            varies: true,
            _of: PhantomData,
        }
    }

    /// Its name.
    pub const fn id(&self) -> &'static str {
        self.id
    }
}

impl<T: ?Sized> Clone for FactId<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: ?Sized> Copy for FactId<T> {}

/// A fact's name and the type of its value, the key [`Reads`] hands a value
/// by. The value's type is the key's, never inferred from where the value is
/// used, and it has a fingerprint (spec-0151 §10.2).
pub trait Fact: Copy {
    /// The type of the fact's value.
    type Value: Any + Serialize;
    /// The fact's name.
    fn name(self) -> &'static str;
    /// Whether its value is handed anew for each run ([`FactId::varying`]).
    fn varies(self) -> bool;
}

impl<T: Any + Serialize> Fact for FactId<T> {
    type Value = T;
    fn name(self) -> &'static str {
        self.id
    }
    fn varies(self) -> bool {
        self.varies
    }
}

/// **A value a check can read**: any value with a fingerprint.
pub trait FactValue: Any {
    /// Its fingerprint (spec-0151 §10.2).
    fn print(&self) -> Print;
    /// The value, to be handed back as its own type.
    fn as_any(&self) -> &dyn Any;
}

impl<T: Any + Serialize> FactValue for T {
    fn print(&self) -> Print {
        fingerprint::of(self)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// **A derivation only checks read** (spec-0151 §10.7): run when a check
/// that runs asks for its value, with its reads recorded as a check's are,
/// and shown to stand by its own trace without being computed.
pub struct Demand<T> {
    /// Its id, unique among demanded facts.
    pub id: &'static str,
    /// The derivation. A function item: it captures nothing, so whatever it
    /// derives from it asks of [`Reads`].
    pub derive: for<'r, 'f, 'c> fn(&'r Reads<'f, 'c>) -> T,
}

/// **A small derivation, kept** (spec-0152 §4): a derivation whose reads
/// are recorded as a check's are, whose trace keeps them and its value's
/// encoding, and whose value is decoded from the store where its trace
/// verifies ([`Checks::derive`]). It is a derivation: emission may read its
/// value.
pub struct Stored<T> {
    /// Its id, unique among stored derivations.
    pub id: &'static str,
    /// The derivation. A function item: it captures nothing, so whatever it
    /// derives from it asks of [`Reads`].
    pub derive: for<'r, 'f, 'c> fn(&'r Reads<'f, 'c>) -> T,
}

/// The plan, a fact every check may read.
pub const PLAN: &str = "plan";
/// **The plan with its words erased** (spec-0151 §10.8): the plan of the
/// build's current stage over the campaign with every string of the l10n
/// inventory erased, the prefix of its id (`erased-plan@<stage>`). A check
/// that judges no word reads it, and an edit to a line of dialogue does not
/// move it.
pub const ERASED_PLAN: &str = "erased-plan";
/// **The plan with its dialogue unspoken** (spec-0151 §10.8): the plan of the
/// build's current stage over the campaign with every string of its dialogue
/// erased — each node's line, each option's label, tooltip and outcome
/// ([`erase_dialogue`]) — and the plan's own copies of them, the prefix of
/// its id (`unspoken-plan@<stage>`). A check that words what it writes from
/// the campaign's other strings (a name, a hint) and judges no line of
/// dialogue reads it, and an edit to a line of dialogue does not move it.
pub const UNSPOKEN_PLAN: &str = "unspoken-plan";
/// The player tree, a fact a check that reads the emitted bytes reads.
pub const PLAYER: &str = "player-tree";
/// The proving tree as the checks before this one wrote it, a fact a check
/// that reads the whole tree reads.
pub const PROVING: &str = "proving-tree";
/// The prefix of a demanded fact's id among a check's reads.
pub const DEMANDED: &str = "demand:";

/// One value a check kept for a later one: its fingerprint, its encoding
/// where the bench keeps proofs and no trace has taken it, and its value,
/// decoded on first ask where an earlier build's yield was replayed.
struct KeptValue {
    print: Print,
    encoded: Option<String>,
    value: OnceLock<Box<dyn Any + Send + Sync>>,
}

type Kept = BTreeMap<&'static str, KeptValue>;

/// One demanded fact this build derived: what it read, its fingerprint and
/// its value.
struct Memo {
    id: &'static str,
    reads: Vec<Read>,
    print: Print,
    value: Arc<dyn Any + Send + Sync>,
}

/// What the bench lends every [`Reads`] it hands a check: the build's memory
/// of fingerprints, the values kept and the facts demanded.
struct Lent<'b> {
    printing: bool,
    prints: &'b Prints,
    plan_id: &'static str,
    plan_basis: Option<Print>,
    erased_basis: Option<Print>,
    unspoken_basis: Option<Print>,
    kept: &'b Kept,
    memos: &'b Memos,
    store: Option<&'b Store>,
    bases: &'b BTreeMap<&'static str, Print>,
}

/// The build's memory of fingerprints: one cell a fact, taken once however
/// many checks beside each other ask for it.
type Prints = Mutex<HashMap<&'static str, Arc<OnceLock<Print>>>>;

/// The demanded facts this build derived, and one lock a demanded fact's id,
/// held while it is derived: a check beside another that asks for the same
/// fact waits for it and reads it from the memory.
#[derive(Default)]
struct Memos {
    memos: Mutex<Vec<Memo>>,
    deriving: Mutex<BTreeMap<&'static str, Arc<Mutex<()>>>>,
}

impl Memos {
    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<Memo>> {
        self.memos
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn deriving(&self, id: &'static str) -> Arc<Mutex<()>> {
        self.deriving
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .entry(id)
            .or_default()
            .clone()
    }
}

/// **What a check reads** (spec-0151 §2): the facts the bench was handed for
/// it, and the values earlier checks kept. Each fact handed is recorded, by
/// id and, where the bench keeps proofs, with its fingerprint, in the order
/// asked ([`Reads::asked`]).
pub struct Reads<'f, 'c> {
    plan: Option<&'f Plan<'c>>,
    erased: Option<&'f Plan<'c>>,
    unspoken: Option<&'f Plan<'c>>,
    facts: Vec<(&'static str, bool, &'f dyn FactValue)>,
    player: Option<&'f BuildOutput>,
    lent: Option<Lent<'f>>,
    asked: RefCell<Vec<Read>>,
}

impl<'f, 'c> Reads<'f, 'c> {
    /// The facts of a check that reads the plan.
    pub fn of(plan: &'f Plan<'c>) -> Self {
        Reads {
            plan: Some(plan),
            ..Reads::new()
        }
    }

    /// The facts of a check that reads no plan.
    pub fn new() -> Self {
        Reads {
            plan: None,
            erased: None,
            unspoken: None,
            facts: Vec::new(),
            player: None,
            lent: None,
            asked: RefCell::new(Vec::new()),
        }
    }

    /// Hand the check one more fact.
    #[must_use]
    pub fn with<I: Fact>(mut self, id: I, value: &'f I::Value) -> Self {
        self.facts.push((id.name(), id.varies(), value));
        self
    }

    /// Hand the check the plan with its words erased ([`ERASED_PLAN`]): the
    /// plan of the same stage over the campaign [`erase_words`] made.
    #[must_use]
    pub fn with_erased(mut self, erased: Option<&'f Plan<'c>>) -> Self {
        self.erased = erased;
        self
    }

    /// Hand the check the plan with its dialogue unspoken ([`UNSPOKEN_PLAN`]):
    /// the plan of the same stage over the campaign [`erase_dialogue`] made.
    #[must_use]
    pub fn with_unspoken(mut self, unspoken: Option<&'f Plan<'c>>) -> Self {
        self.unspoken = unspoken;
        self
    }

    /// Hand the check the player tree.
    #[must_use]
    pub fn with_player(mut self, tree: &'f BuildOutput) -> Self {
        self.player = Some(tree);
        self
    }

    /// The same facts, with nothing asked yet: what a demanded fact reads.
    fn fresh(&self) -> Reads<'f, 'c> {
        Reads {
            plan: self.plan,
            erased: self.erased,
            unspoken: self.unspoken,
            facts: self.facts.clone(),
            player: self.player,
            lent: self.lent.as_ref().map(|l| Lent {
                printing: l.printing,
                prints: l.prints,
                plan_id: l.plan_id,
                plan_basis: l.plan_basis,
                erased_basis: l.erased_basis,
                unspoken_basis: l.unspoken_basis,
                kept: l.kept,
                memos: l.memos,
                store: l.store,
                bases: l.bases,
            }),
            asked: RefCell::new(Vec::new()),
        }
    }

    fn printing(&self) -> bool {
        self.lent.as_ref().is_some_and(|l| l.printing)
    }

    /// The fingerprint of a handed value, from the build's memory where the
    /// same fact at the same place was printed before.
    fn print_of(&self, name: &'static str, varies: bool, v: &dyn FactValue) -> Print {
        match self.lent.as_ref().and_then(|l| l.bases.get(name)) {
            Some(basis) => self.print_by(name, varies, || fingerprint::of(&(basis, v.print()))),
            None => self.print_by(name, varies, || v.print()),
        }
    }

    /// The fingerprint of the fact `name`, `print` taking it: taken once a
    /// build. A fact is a derivation's result, which does not change once it
    /// is handed to the bench, so its id names one value for the whole build;
    /// a value that changes during the build is handed under an id of its own
    /// (the plan of each stage, the world before its seats) or as a
    /// [`FactId::varying`] fact, printed each time it is read.
    fn print_by(&self, name: &'static str, varies: bool, print: impl Fn() -> Print) -> Print {
        let Some(lent) = &self.lent else {
            return print();
        };
        if varies {
            return timed_print(name, print);
        }
        let cell = lent
            .prints
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .entry(name)
            .or_default()
            .clone();
        *cell.get_or_init(|| timed_print(name, print))
    }

    /// The id the plan is read under: the plan of the build's current stage.
    fn plan_id(&self) -> &'static str {
        self.lent.as_ref().map_or(PLAN, |l| l.plan_id)
    }

    fn plan_print(&self, plan: &Plan<'c>) -> Print {
        let basis = self.lent.as_ref().and_then(|l| l.plan_basis);
        self.print_by(self.plan_id(), false, || fingerprint::of(&(basis, plan)))
    }

    /// The id the erased plan is read under: `erased-plan@<stage>`.
    fn erased_id(&self) -> &'static str {
        let stage = self.plan_id().strip_prefix(PLAN).unwrap_or_default();
        leak_id(&format!("{ERASED_PLAN}{stage}"))
    }

    fn erased_print(&self, erased: &Plan<'c>) -> Print {
        let basis = self.lent.as_ref().and_then(|l| l.erased_basis);
        self.print_by(self.erased_id(), false, || {
            fingerprint::of(&(basis, erased))
        })
    }

    /// The id the unspoken plan is read under: `unspoken-plan@<stage>`.
    fn unspoken_id(&self) -> &'static str {
        let stage = self.plan_id().strip_prefix(PLAN).unwrap_or_default();
        leak_id(&format!("{UNSPOKEN_PLAN}{stage}"))
    }

    fn unspoken_print(&self, unspoken: &Plan<'c>) -> Print {
        let basis = self.lent.as_ref().and_then(|l| l.unspoken_basis);
        self.print_by(self.unspoken_id(), false, || {
            fingerprint::of(&(basis, unspoken))
        })
    }

    fn note(&self, id: &str, print: impl FnOnce() -> Option<Print>) {
        let mut asked = self.asked.borrow_mut();
        if asked.iter().any(|r| r.id == id) {
            return;
        }
        let print = if self.printing() { print() } else { None };
        asked.push(Read {
            id: id.to_string(),
            print,
        });
    }

    /// The plan.
    ///
    /// # Panics
    /// When the bench was not handed it.
    pub fn plan(&self) -> &'f Plan<'c> {
        let plan = self
            .plan
            .expect("a check asked for the plan, which the bench was not handed");
        self.note(self.plan_id(), || Some(self.plan_print(plan)));
        plan
    }

    /// **The plan with its words erased** ([`ERASED_PLAN`]): every field the
    /// plan has, over the campaign with every string of the l10n inventory
    /// erased. A check that judges no word reads this, and is kept across an
    /// edit to one.
    ///
    /// # Panics
    /// When the bench was not handed it.
    pub fn plan_erased(&self) -> &'f Plan<'c> {
        let erased = self
            .erased
            .expect("a check asked for the erased plan, which the bench was not handed");
        self.note(self.erased_id(), || Some(self.erased_print(erased)));
        erased
    }

    /// **The plan with its dialogue unspoken** ([`UNSPOKEN_PLAN`]): every field
    /// the plan has, every word but the dialogue's. A check that judges no
    /// line of dialogue reads this, and is kept across an edit to one.
    ///
    /// # Panics
    /// When the bench was not handed it.
    pub fn plan_unspoken(&self) -> &'f Plan<'c> {
        let unspoken = self
            .unspoken
            .expect("a check asked for the unspoken plan, which the bench was not handed");
        self.note(self.unspoken_id(), || Some(self.unspoken_print(unspoken)));
        unspoken
    }

    /// The fact `id`.
    ///
    /// # Panics
    /// When the bench was not handed it — an engine defect a test of the
    /// check meets the first time it runs.
    pub fn get<I: Fact>(&self, id: I) -> &'f I::Value {
        let name = id.name();
        let (_, varies, v) = *self
            .facts
            .iter()
            .find(|(k, _, _)| *k == name)
            .unwrap_or_else(|| panic!("a check asked for the fact `{name}`, not handed"));
        self.note(name, || Some(self.print_of(name, varies, v)));
        v.as_any()
            .downcast_ref::<I::Value>()
            .unwrap_or_else(|| panic!("the fact `{name}` was handed as another type"))
    }

    /// The player tree.
    ///
    /// # Panics
    /// When the bench was not handed it.
    pub fn player(&self) -> &'f BuildOutput {
        let player = self
            .player
            .expect("a check asked for the player tree, which the bench was not handed");
        self.note(PLAYER, || Some(self.print_of(PLAYER, false, player)));
        player
    }

    /// What an earlier check kept under `id`.
    ///
    /// # Panics
    /// When no earlier check kept it — a running check never meets that: the
    /// check that keeps it ran before this one or refused the build.
    pub fn kept<I: Fact>(&self, id: I) -> &'f I::Value
    where
        I::Value: DeserializeOwned + Send + Sync,
    {
        let name = id.name();
        let entry = self.lent.as_ref().and_then(|l| l.kept.get(name));
        // Recorded before it is found absent: a check beside the one that
        // keeps it asked for it (spec-0152 §7), which the fold names.
        self.note(name, || entry.map(|e| e.print));
        let entry = entry
            .unwrap_or_else(|| panic!("a check asked for `{name}`, which no earlier check kept"));
        let v = entry.value.get_or_init(|| {
            let encoded = entry
                .encoded
                .as_ref()
                .expect("a kept value with no value has its encoding");
            Box::new(
                serde_json::from_str::<I::Value>(encoded)
                    .unwrap_or_else(|e| panic!("the kept value `{name}` does not decode: {e}")),
            )
        });
        v.downcast_ref::<I::Value>()
            .unwrap_or_else(|| panic!("a check asked for `{name}` as another type"))
    }

    /// Whether an earlier check kept `id`.
    pub fn has_kept<I: Fact>(&self, id: I) -> bool {
        let entry = self.lent.as_ref().and_then(|l| l.kept.get(id.name()));
        self.note(id.name(), || entry.map(|e| e.print));
        entry.is_some()
    }

    /// **A demanded fact** (spec-0151 §10.7): its value, derived from these
    /// facts, or taken from this build's memory of it where every fact it read
    /// is what it was.
    pub fn demand<T: Any + Serialize + Send + Sync>(&self, d: &'static Demand<T>) -> Arc<T> {
        let key = format!("{DEMANDED}{}", d.id);
        // One derivation of it at a time: a check beside this one that asks
        // for it waits, then finds it in the memory.
        let deriving = self.lent.as_ref().map(|l| l.memos.deriving(d.id));
        let _deriving = deriving
            .as_ref()
            .map(|m| m.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
        if let Some(lent) = self.lent.as_ref().filter(|l| l.printing) {
            let memos: Vec<(Vec<Read>, Print, Arc<dyn Any + Send + Sync>)> = lent
                .memos
                .lock()
                .iter()
                .filter(|m| m.id == d.id)
                .map(|m| (m.reads.clone(), m.print, m.value.clone()))
                .collect();
            let found = memos
                .into_iter()
                .find(|(reads, _, _)| reads.iter().all(|r| self.current(&r.id) == Some(r.print)))
                .map(|(_, print, value)| (print, value));
            if let Some((print, value)) = found {
                self.note(&key, || Some(print));
                return value
                    .downcast::<T>()
                    .unwrap_or_else(|_| panic!("the demanded fact `{}` as another type", d.id));
            }
        }
        let sub = self.fresh();
        let value = Arc::new((d.derive)(&sub));
        let reads = sub.asked.into_inner();
        let print = fingerprint::of(&*value);
        if let Some(lent) = &self.lent {
            if let Some(store) = lent.store {
                store.put_demand(
                    d.id,
                    store::DemandTrace {
                        reads: reads.clone(),
                        print,
                    },
                );
            }
            lent.memos.lock().push(Memo {
                id: d.id,
                reads,
                print,
                value: value.clone(),
            });
        }
        self.note(&key, || Some(print));
        value
    }

    /// The fingerprint `id` has now, among these facts: `Some(None)` for a
    /// kept value no check kept, `None` where it cannot be told without
    /// computing it.
    fn current(&self, id: &str) -> Option<Option<Print>> {
        if id == self.plan_id() {
            return self.plan.map(|p| Some(self.plan_print(p)));
        }
        if id.starts_with(ERASED_PLAN) && id == self.erased_id() {
            return self.erased.map(|p| Some(self.erased_print(p)));
        }
        if id.starts_with(UNSPOKEN_PLAN) && id == self.unspoken_id() {
            return self.unspoken.map(|p| Some(self.unspoken_print(p)));
        }
        if id == PLAYER {
            return self.player.map(|p| Some(self.print_of(PLAYER, false, p)));
        }
        if let Some((name, varies, v)) = self.facts.iter().find(|(k, _, _)| *k == id) {
            return Some(Some(self.print_of(name, *varies, *v)));
        }
        if let Some(d) = id.strip_prefix(DEMANDED) {
            let lent = self.lent.as_ref()?;
            let memos: Vec<(Vec<Read>, Print)> = lent
                .memos
                .lock()
                .iter()
                .filter(|m| m.id == d)
                .map(|m| (m.reads.clone(), m.print))
                .collect();
            let memo = memos
                .into_iter()
                .find(|(reads, _)| reads.iter().all(|r| self.current(&r.id) == Some(r.print)))
                .map(|(_, print)| print);
            if memo.is_some() {
                return Some(memo);
            }
            let stood = lent
                .store?
                .demand_traces(d)
                .into_iter()
                .find(|t| t.reads.iter().all(|r| self.current(&r.id) == Some(r.print)))?;
            return Some(Some(stood.print));
        }
        let lent = self.lent.as_ref()?;
        Some(lent.kept.get(id).map(|e| e.print))
    }

    /// The ids of the facts handed, in the order asked.
    pub fn asked(&self) -> Vec<String> {
        self.asked.borrow().iter().map(|r| r.id.clone()).collect()
    }
}

/// **A fact's fingerprint, timed** (spec-0152 §3): the phase log gains one
/// line a fingerprint that takes over 100 ms, `fact <id> fingerprinted in N
/// ms`.
fn timed_print(name: &str, print: impl Fn() -> Print) -> Print {
    let started = std::time::Instant::now();
    let p = print();
    let took = started.elapsed();
    cost::fingerprinted(u64::try_from(took.as_nanos()).unwrap_or(u64::MAX));
    let ms = took.as_millis();
    if ms > 100 {
        crate::compiler::notes::mark(&format!("fact {name} fingerprinted in {ms} ms"));
    }
    p
}

impl Default for Reads<'_, '_> {
    fn default() -> Self {
        Reads::new()
    }
}

// -------------------------------------------------------------------- sink

/// **Where a check writes** (spec-0151 §2): findings, binding lines, files of
/// the proving tree, and values kept for a later check. A check's sink is its
/// own: it holds what the check yields until the bench folds it (spec-0152
/// §7), and reads the proving tree as it stood before the check, with the
/// check's own writes over it.
pub struct Sink<'s> {
    /// The proving tree as it stood before this check.
    base: &'s BuildOutput,
    /// This check's changes to it: the write in `ops` that holds a file's
    /// bytes now, or `None`, removed.
    over: BTreeMap<String, Option<usize>>,
    /// The tree as this check reads it, made when it is read after a write.
    view: OnceCell<BuildOutput>,
    /// Its changes to the proving tree, in the order made.
    ops: Vec<FileOp>,
    findings: Vec<Diagnostic>,
    late: Vec<Diagnostic>,
    examined: Vec<String>,
    kept: Vec<(&'static str, KeptValue)>,
    judged: Vec<(DwCode, usize)>,
    /// Where the bench keeps proofs: the reads this check made, which a read
    /// of the proving tree joins.
    record: Option<&'s RefCell<Vec<Read>>>,
    /// Where the bench keeps proofs: each proving file's fingerprint, as the
    /// tree stood before this check — what a read of the tree reads.
    file_prints: Option<&'s BTreeMap<String, Print>>,
    /// Whether the check read the proving tree.
    read_proving: std::cell::Cell<bool>,
}

/// The fingerprint of a proving tree, from its files' fingerprints.
fn tree_print(files: &BTreeMap<String, Print>) -> Print {
    fingerprint::of(files)
}

impl<'s> Sink<'s> {
    /// A sink over the proving tree `base`.
    fn over(
        base: &'s BuildOutput,
        record: Option<&'s RefCell<Vec<Read>>>,
        file_prints: Option<&'s BTreeMap<String, Print>>,
    ) -> Self {
        Sink {
            base,
            over: BTreeMap::new(),
            view: OnceCell::new(),
            ops: Vec::new(),
            findings: Vec::new(),
            late: Vec::new(),
            examined: Vec::new(),
            kept: Vec::new(),
            judged: Vec::new(),
            record,
            file_prints,
            read_proving: std::cell::Cell::new(false),
        }
    }
}

impl Sink<'_> {
    /// Write one file of the proving tree.
    ///
    /// # Panics
    /// When `path` is not a path of the proving tree: a check writes no byte a
    /// player is served (ADR-0040 §2).
    pub fn put(&mut self, path: String, bytes: Vec<u8>) {
        assert!(
            tree_of(&path) == Some(Tree::Proving),
            "a check wrote `{path}`, which is not a path of the proving tree (ADR-0040 §2)"
        );
        self.over.insert(path.clone(), Some(self.ops.len()));
        self.ops.push(FileOp::Put(path, bytes));
        self.view = OnceCell::new();
    }

    /// The bytes this check wrote at `path`: `Some(None)` where it removed
    /// the file, `None` where it did not touch it.
    fn written(&self, path: &str) -> Option<Option<&Vec<u8>>> {
        self.over.get(path).map(|at| {
            at.map(|i| match &self.ops[i] {
                FileOp::Put(_, b) => b,
                FileOp::Remove(_) => unreachable!("a file written is a write"),
            })
        })
    }

    /// Write one file of the proving tree as canonical JSON.
    pub fn put_json(&mut self, path: &str, value: &Value) {
        self.put(path.to_string(), json_bytes(value));
    }

    fn note_proving(&self) {
        self.read_proving.set(true);
        if let (Some(asked), Some(fp)) = (self.record, self.file_prints) {
            let mut asked = asked.borrow_mut();
            if !asked.iter().any(|r| r.id == PROVING) {
                asked.push(Read {
                    id: PROVING.to_string(),
                    print: Some(tree_print(fp)),
                });
            }
        }
    }

    /// The proving tree as this check reads it: the tree before it, with its
    /// own writes over it.
    fn merged(&self) -> BuildOutput {
        let mut tree = self.base.clone();
        for k in self.over.keys() {
            match self.written(k).flatten() {
                Some(b) => {
                    tree.insert(k.clone(), b.clone());
                }
                None => {
                    tree.remove(k);
                }
            }
        }
        tree
    }

    /// The proving tree written so far: a read, recorded as one.
    pub fn proving(&self) -> &BuildOutput {
        self.note_proving();
        if self.over.is_empty() {
            return self.base;
        }
        self.view.get_or_init(|| self.merged())
    }

    /// Print a binding line.
    pub fn line(&mut self, line: impl std::fmt::Display) {
        crate::compiler::notes::say(line.to_string());
    }

    /// State that the checks of `code` judged `n` objects (spec-0151 §9): the
    /// count the craft report gives its intent, a zero included.
    pub fn judged(&mut self, code: DwCode, n: usize) {
        self.judged.push((code, n));
    }

    /// State what the check examined, held back until the build's own
    /// findings are out: a count, zeroes included.
    pub fn examined(&mut self, line: impl Into<String>) {
        self.examined.push(line.into());
    }

    /// Raise a finding. Whether it stops the build is its code's kind's
    /// (spec-0151 §7), computed by the bench.
    pub fn warn(&mut self, d: Diagnostic) {
        self.findings.push(d);
    }

    /// **Raise a judgement's refusal as a finding**, and go on: whether it
    /// stops the build is its code's kind's, computed by the bench after the
    /// check returns (spec-0151 §7). A check that keeps a value raises
    /// through here, so a refusal that only reports keeps what it judged.
    pub fn raise(&mut self, f: Failure) {
        self.findings
            .push(Diagnostic::new(f.code, "build", "", f.message));
    }

    /// [`Sink::raise`] for every refusal of `fs`, in order.
    pub fn raise_all<'a>(&mut self, fs: impl IntoIterator<Item = &'a Failure>) {
        for f in fs {
            self.raise(f.clone());
        }
    }

    /// [`Sink::raise`] for a judgement that passed or refused.
    pub fn raise_err(&mut self, v: Result<(), Failure>) {
        if let Err(f) = v {
            self.raise(f);
        }
    }

    /// Raise findings. Whether each stops the build is its code's kind's.
    pub fn warn_all(&mut self, ds: impl IntoIterator<Item = Diagnostic>) {
        self.findings.extend(ds);
    }

    /// Raise findings reported after every other one.
    pub fn warn_late(&mut self, ds: impl IntoIterator<Item = Diagnostic>) {
        self.late.extend(ds);
    }

    /// Keep a value for a later check, which reads it through
    /// [`Reads::kept`].
    ///
    /// # Panics
    /// Where the bench keeps proofs, when the value does not read back from
    /// its encoding as itself: a later build would hand a later check another
    /// value than this build does.
    pub fn keep<I: Fact>(&mut self, id: I, value: I::Value)
    where
        I::Value: DeserializeOwned + Send + Sync,
    {
        let print = fingerprint::of(&value);
        let encoded = self.record.is_some().then(|| {
            let s = serde_json::to_string(&value)
                .unwrap_or_else(|e| panic!("the kept value `{}` does not encode: {e}", id.name()));
            let back: I::Value = serde_json::from_str(&s).unwrap_or_else(|e| {
                panic!("the kept value `{}` does not read back: {e}", id.name())
            });
            if fingerprint::of(&back) != print {
                let again = serde_json::to_string(&back).unwrap_or_default();
                let at = s
                    .bytes()
                    .zip(again.bytes())
                    .position(|(a, b)| a != b)
                    .unwrap_or(s.len().min(again.len()));
                let window = |t: &str| {
                    t.get(at.saturating_sub(80)..(at + 80).min(t.len()))
                        .unwrap_or_default()
                        .to_string()
                };
                panic!(
                    "the kept value `{}` reads back as another value: kept `…{}…`, read back `…{}…`",
                    id.name(),
                    window(&s),
                    window(&again)
                );
            }
            s
        });
        let cell = OnceLock::new();
        let _ = cell.set(Box::new(value) as Box<dyn Any + Send + Sync>);
        self.kept.push((
            id.name(),
            KeptValue {
                print,
                encoded,
                value: cell,
            },
        ));
    }

    /// Run a pass that reads the whole tree as one map — the player tree and
    /// beside it the proving tree — and writes files of the proving tree into
    /// it. The player tree is handed as a copy and compared after the pass.
    ///
    /// # Panics
    /// When the pass changed, added or removed a file of the player tree.
    pub fn whole<R>(
        &mut self,
        player: &BuildOutput,
        pass: impl FnOnce(&mut BuildOutput) -> R,
    ) -> R {
        self.note_proving();
        let mut tree: BuildOutput = player.clone();
        tree.extend(self.merged());
        let r = pass(&mut tree);
        let (seen, proving): (BuildOutput, BuildOutput) =
            tree.into_iter().partition(|(k, _)| is_player_path(k));
        assert!(
            &seen == player,
            "a pass over the finished tree changed a file of the player tree (ADR-0040 §2)"
        );
        if let Some(stray) = proving.keys().find(|k| tree_of(k) != Some(Tree::Proving)) {
            panic!(
                "a pass over the finished tree wrote `{stray}`, which is not a path of the \
                 proving tree (ADR-0040 §2)"
            );
        }
        let was = |k: &str| -> Option<&Vec<u8>> {
            match self.written(k) {
                Some(v) => v,
                None => self.base.get(k),
            }
        };
        let gone: Vec<String> = self
            .base
            .keys()
            .chain(
                self.over
                    .iter()
                    .filter(|(_, v)| v.is_some())
                    .map(|(k, _)| k),
            )
            .filter(|k| !proving.contains_key(*k) && was(k).is_some())
            .cloned()
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        let changed: Vec<(String, Vec<u8>)> = proving
            .into_iter()
            .filter(|(k, v)| was(k) != Some(v))
            .collect();
        for k in gone {
            self.ops.push(FileOp::Remove(k.clone()));
            self.over.insert(k, None);
        }
        for (k, v) in changed {
            self.over.insert(k.clone(), Some(self.ops.len()));
            self.ops.push(FileOp::Put(k, v));
        }
        self.view = OnceCell::new();
        r
    }
}

// ------------------------------------------------------------------- bench

/// A check's verdict: pass, or the refusal that stops the build.
pub type Verdict = Result<(), BuildFailure>;

/// **A check** (spec-0151 §2): its id, the codes it can raise, and the
/// function that judges. `run` is a function item: it captures nothing, so
/// whatever it judges it asks of [`Reads`].
pub struct Check {
    /// The check's id, unique on the bench.
    pub id: &'static str,
    /// The codes it can raise.
    pub codes: &'static [&'static str],
    /// The judgement.
    pub run: for<'r, 'f, 'c, 's> fn(&'r Reads<'f, 'c>, &mut Sink<'s>) -> Verdict,
}

/// One check placed on the bench: the check, and which run of it this is.
#[derive(Clone, Copy)]
struct Member {
    check: &'static Check,
    ordinal: usize,
}

/// What one member did, before the bench folds it.
enum Exec {
    /// Its trace verified: the yield to replay.
    Kept {
        read: Vec<String>,
        yields: Box<Yield>,
        key: Print,
        whole_plan: bool,
        world: bool,
        ns: u64,
        printed: u64,
    },
    /// It ran.
    Ran(Box<Ran>),
}

/// What a member that ran yielded.
struct Ran {
    moved: String,
    verdict: std::thread::Result<Verdict>,
    said: Vec<crate::compiler::notes::Line>,
    findings: Vec<Diagnostic>,
    late: Vec<Diagnostic>,
    examined: Vec<String>,
    kept: Vec<(&'static str, KeptValue)>,
    judged: Vec<(DwCode, usize)>,
    ops: Vec<FileOp>,
    asked: Vec<Read>,
    /// Every id it read, the proving tree among them where it read it.
    read: Vec<String>,
    ran_ms: u128,
    ns: u64,
    printed: u64,
}

impl Exec {
    /// The ids it read: its trace's, or what it asked for as it ran.
    fn read(&self) -> &[String] {
        match self {
            Exec::Kept { read, .. } => read,
            Exec::Ran(r) => &r.read,
        }
    }

    /// The ids of the values it keeps.
    fn kept_ids(&self) -> Vec<&str> {
        match self {
            Exec::Kept { yields, .. } => yields.kept.iter().map(|k| k.id.as_str()).collect(),
            Exec::Ran(r) => r.kept.iter().map(|(id, _)| *id).collect(),
        }
    }

    /// Whether it writes the proving tree.
    fn wrote(&self) -> bool {
        match self {
            Exec::Kept { yields, .. } => !yields.files.is_empty(),
            Exec::Ran(r) => !r.ops.is_empty(),
        }
    }

    fn ns(&self) -> u64 {
        match self {
            Exec::Kept { ns, .. } => *ns,
            Exec::Ran(r) => r.ns,
        }
    }

    fn printed(&self) -> u64 {
        match self {
            Exec::Kept { printed, .. } => *printed,
            Exec::Ran(r) => r.printed,
        }
    }
}

/// Nanoseconds since `t`.
fn elapsed_ns(t: std::time::Instant) -> u64 {
    u64::try_from(t.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

/// **The bench** (spec-0151 §2): the registry in its one fixed order, and
/// what the checks of one build have written. Where it is handed a
/// [`Store`], a check whose trace verifies is kept — its yield replayed — and
/// a check that runs and passes leaves its trace (spec-0151 §10).
pub struct Checks<'s> {
    mode: Mode,
    registry: &'static [&'static Check],
    at: Option<usize>,
    proving: BuildOutput,
    findings: Vec<Diagnostic>,
    late: Vec<Diagnostic>,
    examined: Vec<String>,
    kept: Kept,
    intents: Intents,
    returning: bool,
    craft: crate::compiler::craft::Craft,
    ran: usize,
    passed_over: usize,
    short_unrefused: usize,
    short_named: Vec<String>,
    store: Option<&'s Store>,
    runs: BTreeMap<&'static str, usize>,
    prints: Prints,
    plan_id: &'static str,
    plan_basis: Option<Print>,
    erased_basis: Option<Print>,
    unspoken_basis: Option<Print>,
    world_ids: &'static [&'static str],
    memos: Memos,
    file_prints: BTreeMap<String, Print>,
    derivations: Option<&'s Store>,
    bases: BTreeMap<&'static str, Print>,
    /// The groups run side by side (spec-0152 §7): how many, their members,
    /// and the widest.
    groups: (usize, usize, usize),
}

impl Checks<'static> {
    /// A bench for one build, its checks registered in `registry`'s order.
    ///
    /// # Panics
    /// When two checks of the registry share an id.
    pub fn new(mode: Mode, registry: &'static [&'static Check]) -> Self {
        let mut ids: Vec<&str> = registry.iter().map(|c| c.id).collect();
        ids.sort_unstable();
        if let Some(w) = ids.windows(2).find(|w| w[0] == w[1]) {
            panic!("two checks are registered as `{}`", w[0]);
        }
        Checks {
            mode,
            registry,
            at: None,
            proving: BTreeMap::new(),
            findings: Vec::new(),
            late: Vec::new(),
            examined: Vec::new(),
            kept: BTreeMap::new(),
            intents: Intents::none(),
            returning: false,
            craft: crate::compiler::craft::Craft::new(),
            ran: 0,
            passed_over: 0,
            short_unrefused: 0,
            short_named: Vec::new(),
            store: None,
            runs: BTreeMap::new(),
            prints: Mutex::new(HashMap::new()),
            plan_id: PLAN,
            plan_basis: None,
            erased_basis: None,
            unspoken_basis: None,
            world_ids: &[],
            memos: Memos::default(),
            file_prints: BTreeMap::new(),
            derivations: None,
            bases: BTreeMap::new(),
            groups: (0, 0, 0),
        }
    }
}

impl<'s> Checks<'s> {
    /// The same bench, keeping proofs in `store`. A check's proof is a
    /// proven build's alone: a look runs no check and reads no check's trace.
    /// A stored derivation ([`Checks::derive`]) reads and keeps its traces in
    /// every mode, a look included (spec-0152 §4).
    pub fn with_store<'t>(self, store: Option<&'t Store>) -> Checks<'t>
    where
        's: 't,
    {
        Checks {
            store: if self.mode == Mode::Proven {
                store
            } else {
                None
            },
            derivations: store,
            ..self
        }
    }

    /// **What a fact is read with, beside itself** (spec-0151 §15.2): its
    /// fingerprint is taken over `basis` and its value together. A fact whose
    /// value's own `Serialize` leaves out a field a check may read (the
    /// campaign the document checks judge), or that names what a check reads
    /// elsewhere (the directory the prefab library's templates are opened
    /// from), is handed with the fingerprint of what it leaves out.
    pub fn fact_basis(&mut self, name: &'static str, basis: Print) {
        self.bases.insert(name, basis);
    }

    fn lent(&self, printing: bool) -> Lent<'_> {
        Lent {
            printing,
            prints: &self.prints,
            plan_id: self.plan_id,
            plan_basis: self.plan_basis,
            erased_basis: self.erased_basis,
            unspoken_basis: self.unspoken_basis,
            kept: &self.kept,
            memos: &self.memos,
            store: self.store,
            bases: &self.bases,
        }
    }

    /// **A stored derivation's value** (spec-0152 §4): decoded from the
    /// store where a trace of it verifies — every fact it read is what it
    /// was — and derived otherwise, its reads recorded as a check's are and
    /// its trace kept with its value's encoding. In every mode, a look
    /// included; a cold build reads none and overwrites them. With no store
    /// it is derived.
    ///
    /// # Panics
    /// When the value does not read back from its encoding as itself: a later
    /// build would hand emission another value than deriving it gives
    /// (spec-0152 §14.2).
    pub fn derive<T: Any + Serialize + DeserializeOwned + PartialEq>(
        &self,
        stored: &'static Stored<T>,
        reads: Reads<'_, '_>,
    ) -> T {
        let Some(store) = self.derivations else {
            return (stored.derive)(&reads);
        };
        let started = std::time::Instant::now();
        let reads = Reads {
            lent: Some(Lent {
                store: Some(store),
                ..self.lent(true)
            }),
            ..reads
        };
        for t in store.stored_traces(stored.id) {
            if t.reads
                .iter()
                .all(|r| reads.current(&r.id) == Some(r.print))
                && let Ok(value) = serde_json::from_str::<T>(&t.encoded)
            {
                let print = fingerprint::of(&value);
                // `DELVEC_STORED_VERIFY` set: the kept value is derived too,
                // and a difference stops the build (spec-0152 §4: the value
                // decoded equals the value derived). The proof store's test
                // sets it; a build otherwise derives nothing it keeps.
                let verified = std::env::var_os("DELVEC_STORED_VERIFY").is_some();
                if verified {
                    let fresh = (stored.derive)(&reads);
                    assert!(
                        fresh == value,
                        "the stored derivation `{}` kept a value its derivation does not give \
                         (spec-0152 §4): a read the trace does not hold, or a value that is not \
                         the derivation's alone",
                        stored.id
                    );
                }
                store.stored_row(store::StoredRow {
                    id: stored.id,
                    kept: true,
                    verified,
                    print,
                    bytes: t.encoded.len(),
                });
                crate::compiler::notes::mark(&format!(
                    "derivation {} kept in {} ms, value {} bytes",
                    stored.id,
                    started.elapsed().as_millis(),
                    t.encoded.len()
                ));
                cost::kept_derivation();
                return value;
            }
        }
        let value = (stored.derive)(&reads);
        let asked = reads.asked.take();
        let print = fingerprint::of(&value);
        let encoded = serde_json::to_string(&value).unwrap_or_else(|e| {
            panic!("the stored derivation `{}` does not encode: {e}", stored.id)
        });
        let back: T = serde_json::from_str(&encoded).unwrap_or_else(|e| {
            panic!(
                "the stored derivation `{}` does not read back: {e}",
                stored.id
            )
        });
        assert!(
            back == value && fingerprint::of(&back) == print,
            "the stored derivation `{}` reads back as another value (spec-0152 §14.2)",
            stored.id
        );
        store.stored_row(store::StoredRow {
            id: stored.id,
            kept: false,
            verified: false,
            print,
            bytes: encoded.len(),
        });
        crate::compiler::notes::mark(&format!(
            "derivation {} derived in {} ms, value {} bytes",
            stored.id,
            started.elapsed().as_millis(),
            encoded.len()
        ));
        store.put_stored(
            stored.id,
            store::StoredTrace {
                reads: asked,
                encoded,
            },
        );
        value
    }

    /// **What the plan is derived from, beside itself**: the fingerprint
    /// [`campaign_basis`] takes of the campaign the plan holds — the fields
    /// of it the campaign's own `Serialize` leaves out (a field written by
    /// the compiler, an authored list kept only for attribution) and the
    /// build language (spec-0151 §15.2).
    pub fn plan_basis(&mut self, basis: Print) {
        self.plan_basis = Some(basis);
    }

    /// **What the erased plan is derived from, beside itself**: the
    /// fingerprint [`campaign_basis`] takes of the erased campaign.
    pub fn erased_basis(&mut self, basis: Print) {
        self.erased_basis = Some(basis);
    }

    /// **What the unspoken plan is derived from, beside itself**: the
    /// fingerprint [`campaign_basis`] takes of the campaign with its dialogue
    /// erased.
    pub fn unspoken_basis(&mut self, basis: Print) {
        self.unspoken_basis = Some(basis);
    }

    /// **The plan of a new stage**: from here on the checks read the plan
    /// under `id` (`plan@<stage>`), a fact of its own. Each stage's plan is a
    /// value the build derives once (the campaign's own writes joined, the
    /// frames joined, the seats fixed) and never changes after.
    ///
    /// # Panics
    /// When `id` does not start `plan`, or names a stage the build has
    /// already left.
    pub fn plan_stage(&mut self, id: &'static str) {
        assert!(id.starts_with(PLAN), "a plan stage's id starts `{PLAN}`");
        assert!(
            !self
                .prints
                .get_mut()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .contains_key(id)
                || id == self.plan_id,
            "the plan stage `{id}` was left before"
        );
        self.plan_id = id;
    }

    /// The bench under the intents the campaign declares (spec-0151 §8): a
    /// finding of a `Report` code whose intent is declared refuses.
    #[must_use]
    pub fn under(mut self, intents: Intents) -> Self {
        self.intents = intents;
        self
    }

    /// A bench whose caller reads the findings back and prints them itself
    /// (`delvec validate`, `analyze`): a further refusal is not printed here.
    #[must_use]
    pub fn returning(mut self) -> Self {
        self.returning = true;
        self
    }

    /// Which build this bench serves.
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// The registry, in its order.
    pub fn registry(&self) -> &'static [&'static Check] {
        self.registry
    }

    /// Run `check` over `reads`, or keep it where its trace verifies. In a
    /// look build it is neither.
    ///
    /// # Errors
    /// The check's refusal.
    ///
    /// # Panics
    /// When `check` is not registered, or is run after a check registered
    /// after it: the order of the registry is the order of the findings. A
    /// check runs again only for the next object of its kind (an edit
    /// batch), before any check after it.
    pub fn run(&mut self, check: &'static Check, reads: Reads<'_, '_>) -> Verdict {
        let Some(member) = self.prepare(check) else {
            return Ok(());
        };
        let on_bench = std::time::Instant::now();
        let exec = self.execute(member, reads);
        let wall = elapsed_ns(on_bench);
        let verdict = self.fold_members(&[member], vec![exec], wall);
        crate::par::give_back();
        verdict
    }

    /// **Run checks handed the same facts side by side** (spec-0152 §7):
    /// each member of `checks`, in registry order, over the facts `reads`
    /// hands it. Each has its own recorder and its own sink, and sees the
    /// kept values and the proving tree as they stood before the group; the
    /// members' yields are folded in registry order, so the lines, the
    /// findings, the proving tree and the store are what running them one
    /// after another writes. At one thread they run one after another under
    /// the same rule.
    ///
    /// # Errors
    /// The first refusal, in registry order: what running them in order
    /// returns.
    ///
    /// # Panics
    /// As [`Checks::run`]; and, in every build, when a member read a kept
    /// value or the proving tree that a member before it in the group
    /// yields — a member that needs another's yield is not of its group.
    pub fn run_group<'f, 'c: 'f>(
        &mut self,
        checks: &[&'static Check],
        reads: impl Fn() -> Reads<'f, 'c> + Sync,
    ) -> Verdict {
        self.run_members(checks, |_| reads())
    }

    /// [`Checks::run_group`] with each member handed its own facts: the
    /// `i`th member of `checks` is handed `reads(i)` — one check run once an
    /// object (an edit batch) over objects laid before any is judged.
    ///
    /// # Errors
    /// As [`Checks::run_group`].
    pub fn run_members<'f, 'c: 'f>(
        &mut self,
        checks: &[&'static Check],
        reads: impl Fn(usize) -> Reads<'f, 'c> + Sync,
    ) -> Verdict {
        let members: Vec<(usize, Member)> = checks
            .iter()
            .enumerate()
            .filter_map(|(i, c)| self.prepare(c).map(|m| (i, m)))
            .collect();
        if members.is_empty() {
            return Ok(());
        }
        self.groups.0 += 1;
        self.groups.1 += members.len();
        self.groups.2 = self.groups.2.max(members.len());
        let on_bench = std::time::Instant::now();
        let this: &Checks<'s> = self;
        let execs = crate::par::map(&members, |(i, m)| this.execute(*m, reads(*i)));
        let wall = elapsed_ns(on_bench);
        let members: Vec<Member> = members.into_iter().map(|(_, m)| m).collect();
        let sum: u64 = execs.iter().map(Exec::ns).sum();
        crate::compiler::notes::mark(&format!(
            "group of {} check(s) ran in {} ms, its members {} ms",
            members.len(),
            wall / 1_000_000,
            sum / 1_000_000
        ));
        let verdict = self.fold_members(&members, execs, wall);
        crate::par::give_back();
        verdict
    }

    /// The groups this bench ran side by side, as the build states them.
    pub fn groups_line(&self) -> String {
        let (groups, members, widest) = self.groups;
        format!(
            "groups: {groups} run(s) of checks side by side, {members} member(s), the widest \
             {widest} (spec-0152 §7)"
        )
    }

    /// Place `check` on the bench in registry order and give it its ordinal;
    /// `None` in a look build, which passes over it.
    fn prepare(&mut self, check: &'static Check) -> Option<Member> {
        let i = self
            .registry
            .iter()
            .position(|c| std::ptr::eq(*c, check))
            .unwrap_or_else(|| panic!("the check `{}` is not registered", check.id));
        if let Some(at) = self.at {
            assert!(
                i >= at,
                "the check `{}` ran after `{}`, which is registered after it",
                check.id,
                self.registry[at].id
            );
        }
        self.at = Some(i);
        if self.mode == Mode::Look {
            self.passed_over += 1;
            return None;
        }
        let n = self.runs.entry(check.id).or_insert(0);
        *n += 1;
        Some(Member {
            check,
            ordinal: *n - 1,
        })
    }

    /// **Run one member, or verify its trace**, over the bench as it stood
    /// before its group: nothing here writes the bench. What it said, wrote
    /// and kept is its yield, folded by [`Checks::fold_members`].
    fn execute(&self, m: Member, reads: Reads<'_, '_>) -> Exec {
        let Member { check, ordinal } = m;
        let on_bench = std::time::Instant::now();
        let printed_before = cost::fingerprints_here();
        let store = self.store;
        let reads = Reads {
            lent: Some(self.lent(store.is_some())),
            ..reads
        };
        // Verify the trace, in the order it was recorded (spec-0151 §10.5).
        let mut moved = "no trace".to_string();
        if let Some(store) = store
            && let Some(trace) = store.trace(check.id, ordinal)
        {
            // A trace whose findings refuse under the intents this build
            // declares is not replayed: a refusal is raised by a check that
            // runs (spec-0151 §10.6), and the intents are the bench's.
            let refuses_now = trace
                .yields
                .findings
                .iter()
                .chain(trace.yields.late.iter())
                .any(|d| d.clone().under(&self.intents).refuses());
            match self.first_moved(&trace.reads, &reads) {
                None if refuses_now => moved = "the declared intents".to_string(),
                None => {
                    let whole_plan = trace.reads.iter().any(|r| r.id.starts_with(PLAN));
                    let world = self.reads_world(&trace.reads);
                    let key = store::key(check.id, store.engine(), &trace.reads);
                    return Exec::Kept {
                        read: trace.reads.iter().map(|r| r.id.clone()).collect(),
                        yields: Box::new(trace.yields),
                        key,
                        whole_plan,
                        world,
                        ns: elapsed_ns(on_bench),
                        printed: cost::fingerprints_here().saturating_sub(printed_before),
                    };
                }
                Some(id) => moved = id,
            }
        }
        let started = std::time::Instant::now();
        let mut sink = Sink::over(
            &self.proving,
            store.map(|_| &reads.asked),
            store.map(|_| &self.file_prints),
        );
        let (verdict, said) = crate::compiler::notes::capture(|| {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                (check.run)(&reads, &mut sink)
            }))
        });
        let ran_ms = started.elapsed().as_millis();
        let Sink {
            ops,
            findings,
            late,
            examined,
            kept,
            judged,
            read_proving,
            ..
        } = sink;
        let asked = reads.asked.take();
        let mut read: Vec<String> = asked.iter().map(|r| r.id.clone()).collect();
        if read_proving.get() && !read.iter().any(|r| r == PROVING) {
            read.push(PROVING.to_string());
        }
        Exec::Ran(Box::new(Ran {
            moved,
            verdict,
            said,
            findings,
            late,
            examined,
            kept,
            judged,
            ops,
            asked,
            read,
            ran_ms,
            ns: elapsed_ns(on_bench),
            printed: cost::fingerprints_here().saturating_sub(printed_before),
        }))
    }

    /// **Fold the members' yields into the bench, in registry order**: what
    /// running them one after another writes. A member that read what a
    /// member before it yields is stopped here, naming both; a refusal stops
    /// the fold, and nothing a later member yielded is folded.
    fn fold_members(&mut self, members: &[Member], execs: Vec<Exec>, wall: u64) -> Verdict {
        let (sum, printed) = execs
            .iter()
            .fold((0, 0), |(s, p), e| (s + e.ns(), p + e.printed()));
        let mut before: Vec<(&'static str, Vec<&str>, bool)> = Vec::new();
        for (m, exec) in members.iter().zip(&execs) {
            for (mate, kept, wrote) in &before {
                let needs = exec
                    .read()
                    .iter()
                    .find(|r| kept.contains(&r.as_str()) || (*wrote && r.as_str() == PROVING));
                if let Some(r) = needs {
                    panic!(
                        "the check `{}` read `{r}`, which its group-mate `{mate}` yields \
                         (spec-0152 §7): a member that needs another's yield is not of its \
                         group",
                        m.check.id
                    );
                }
            }
            before.push((m.check.id, exec.kept_ids(), exec.wrote()));
        }
        drop(before);
        let mut verdict = Ok(());
        for (m, exec) in members.iter().zip(execs) {
            verdict = self.fold(*m, exec);
            if verdict.is_err() {
                break;
            }
        }
        cost::overlapped(sum, printed, wall);
        verdict
    }

    /// Fold one member's yield into the bench.
    fn fold(&mut self, m: Member, exec: Exec) -> Verdict {
        let Member { check, ordinal } = m;
        let ran = match exec {
            Exec::Kept {
                yields,
                key,
                whole_plan,
                world,
                ns,
                printed,
                ..
            } => {
                self.replay(*yields);
                crate::compiler::notes::mark(&format!("check {} kept", check.id));
                cost::checked(false, ns, printed);
                if let Some(store) = self.store {
                    store.row(Row {
                        check: check.id,
                        ordinal,
                        key: Some(key),
                        outcome: Outcome::Kept,
                        whole_plan,
                        world,
                    });
                }
                return Ok(());
            }
            Exec::Ran(ran) => *ran,
        };
        let Ran {
            moved,
            verdict,
            said,
            findings,
            late,
            examined,
            mut kept,
            judged,
            ops,
            asked,
            ran_ms,
            ns,
            printed,
            ..
        } = ran;
        let store = self.store;
        self.ran += 1;
        let lines: Vec<String> = said
            .iter()
            .filter_map(|l| match l {
                crate::compiler::notes::Line::Note(l) => Some(l.clone()),
                crate::compiler::notes::Line::Err(_) => None,
            })
            .collect();
        crate::compiler::notes::replay(said);
        let verdict = verdict.unwrap_or_else(|p| std::panic::resume_unwind(p));
        let (findings_at, late_at) = (self.findings.len(), self.late.len());
        let examined_at = self.examined.len();
        self.findings.extend(findings);
        self.late.extend(late);
        self.examined.extend(examined);
        // The files are moved into the tree where no trace keeps them.
        let ops = if store.is_some() {
            self.apply(&ops);
            ops
        } else {
            self.apply_owned(ops);
            Vec::new()
        };
        for (code, n) in &judged {
            self.craft.judged(*code, *n);
        }
        let verdict = self.outcome(check, verdict, findings_at, late_at);
        if let Some(store) = store {
            let whole_plan = asked.iter().any(|r| r.id.starts_with(PLAN));
            let world = self.reads_world(&asked);
            let key = verdict
                .is_ok()
                .then(|| store::key(check.id, store.engine(), &asked));
            if verdict.is_ok() {
                // Only a pass is kept (spec-0151 §10.6).
                let yields = Yield {
                    lines,
                    findings: self.findings[findings_at..].to_vec(),
                    late: self.late[late_at..].to_vec(),
                    files: ops,
                    kept: kept
                        .iter_mut()
                        .map(|(id, v)| KeptRecord {
                            id: (*id).to_string(),
                            print: v.print,
                            // The trace takes the encoding: this build reads
                            // the value itself.
                            encoded: v.encoded.take().expect("a kept value is encoded"),
                        })
                        .collect(),
                    judged: judged
                        .iter()
                        .map(|(c, n)| (c.id().to_string(), *n))
                        .collect(),
                    examined: self.examined[examined_at..].to_vec(),
                };
                store.put(
                    check.id,
                    ordinal,
                    Trace {
                        reads: asked,
                        yields,
                    },
                );
            }
            store.row(Row {
                check: check.id,
                ordinal,
                key,
                outcome: Outcome::Ran(moved),
                whole_plan,
                world,
            });
        }
        for (id, v) in kept {
            self.kept.insert(id, v);
        }
        let mut raised: Vec<&str> = self.findings[findings_at..]
            .iter()
            .chain(self.late[late_at..].iter())
            .map(|d| d.code.as_str())
            .collect();
        if let Err(BuildFailure::Diagnostic { code, .. }) = &verdict {
            raised.push(code.id());
        }
        for code in raised {
            hold_to_listed(check, code);
        }
        cost::checked(true, ns, printed);
        // The phase log's per-check time (`DELVEC_PHASE_TIMING`); nothing
        // otherwise.
        crate::compiler::notes::mark(&format!("check {} ran in {ran_ms} ms", check.id));
        verdict
    }

    /// [`Checks::apply`], the bytes moved into the tree.
    fn apply_owned(&mut self, ops: Vec<FileOp>) {
        for op in ops {
            match op {
                FileOp::Put(path, bytes) => {
                    if self.store.is_some() {
                        self.file_prints
                            .insert(path.clone(), fingerprint::of_bytes(&bytes));
                    }
                    self.proving.insert(path, bytes);
                }
                FileOp::Remove(path) => {
                    self.file_prints.remove(&path);
                    self.proving.remove(&path);
                }
            }
        }
    }

    /// Apply a check's changes to the proving tree, in order.
    fn apply(&mut self, ops: &[FileOp]) {
        for op in ops {
            match op {
                FileOp::Put(path, bytes) => {
                    if self.store.is_some() {
                        self.file_prints
                            .insert(path.clone(), fingerprint::of_bytes(bytes));
                    }
                    self.proving.insert(path.clone(), bytes.clone());
                }
                FileOp::Remove(path) => {
                    self.file_prints.remove(path);
                    self.proving.remove(path);
                }
            }
        }
    }

    /// **The outcome of one check, computed from the kinds of what it raised**
    /// (spec-0151 §7): a refusal under a `Report` code whose intent the
    /// campaign does not declare is a row of the report, and the build goes
    /// on; a finding that refuses under the declared intents is the build's
    /// refusal. Nothing else decides whether a check stops the build.
    fn outcome(&mut self, check: &Check, verdict: Verdict, was: usize, was_late: usize) -> Verdict {
        let verdict = match verdict {
            Err(BuildFailure::Diagnostic { code, message })
                if self.intents.severity(code.kind()) == Severity::Warning =>
            {
                self.findings
                    .push(Diagnostic::new(code, "build", check.id, message));
                Ok(())
            }
            v => v,
        };
        let intents = &self.intents;
        for d in self.findings[was..]
            .iter_mut()
            .chain(self.late[was_late..].iter_mut())
        {
            *d = d.clone().under(intents);
        }
        verdict?;
        let refused: Vec<&Diagnostic> = self.findings[was..]
            .iter()
            .chain(self.late[was_late..].iter())
            .filter(|d| d.refuses())
            .collect();
        for extra in refused.iter().skip(1).filter(|_| !self.returning) {
            eprintln!("{} [error] build: {}", extra.code, extra.message);
        }
        match refused.first() {
            Some(d) => {
                let code = delvewright_dsl::diagnostic::code_on_bench(&d.code)
                    .unwrap_or_else(|| panic!("`{}` is not a declared code", d.code));
                Err(BuildFailure::Diagnostic {
                    code,
                    message: d.message.clone(),
                })
            }
            None => Ok(()),
        }
    }

    /// The counts the checks stated (spec-0151 §9).
    pub fn craft(&self) -> &crate::compiler::craft::Craft {
        &self.craft
    }

    /// The intents the bench judges under.
    pub fn intents(&self) -> &Intents {
        &self.intents
    }

    /// **The facts that are sections of the world** (spec-0151 §13): a check
    /// that reads one of them reads a world section, and the proof ledger
    /// says so of it. Each id names a fact or, `demand:`-prefixed, a demanded
    /// fact.
    pub fn world_facts(&mut self, ids: &'static [&'static str]) {
        self.world_ids = ids;
    }

    fn reads_world(&self, reads: &[Read]) -> bool {
        reads
            .iter()
            .any(|r| self.world_ids.contains(&r.id.as_str()))
    }

    /// Whether a check that has run raised `code`.
    pub fn raised(&self, code: DwCode) -> bool {
        self.findings.iter().any(|d| d.code == code.id())
    }

    /// The lines the checks stated they examined, in the order stated.
    pub fn take_examined(&mut self) -> Vec<String> {
        std::mem::take(&mut self.examined)
    }

    /// The first fact of a trace whose fingerprint is not what it was, in the
    /// order the trace recorded them; `None` when every one is.
    fn first_moved(&self, recorded: &[Read], reads: &Reads<'_, '_>) -> Option<String> {
        for r in recorded {
            let now = if r.id == PROVING {
                Some(Some(tree_print(&self.file_prints)))
            } else {
                reads.current(&r.id)
            };
            if now != Some(r.print) {
                return Some(r.id.clone());
            }
        }
        None
    }

    /// Replay a kept check's yield into the bench, line for line and file for
    /// file.
    fn replay(&mut self, y: Yield) {
        for line in y.lines {
            crate::compiler::notes::say(line);
        }
        for (code, n) in y.judged {
            let code = delvewright_dsl::diagnostic::code_on_bench(&code)
                .unwrap_or_else(|| panic!("a kept count names `{code}`, no declared code"));
            self.craft.judged(code, n);
        }
        self.findings.extend(y.findings);
        self.late.extend(y.late);
        self.examined.extend(y.examined);
        self.apply_owned(y.files);
        for k in y.kept {
            self.kept.insert(
                leak_id(&k.id),
                KeptValue {
                    print: k.print,
                    encoded: Some(k.encoded),
                    value: OnceLock::new(),
                },
            );
        }
    }

    /// Run the check that refuses a derivation's shortfalls; in a look build,
    /// name each in a warning of its own and count them instead.
    ///
    /// # Errors
    /// The first shortfall.
    pub fn refuse_short<'f>(
        &mut self,
        check: &'static Check,
        reads: Reads<'f, '_>,
        short: &'f Shortfalls,
    ) -> Verdict {
        for f in &short.0 {
            hold_to_listed(check, f.code.id());
        }
        if self.mode == Mode::Look {
            for f in &short.0 {
                crate::compiler::notes::err(format!(
                    "{} [warning] look: left out of this build: {}",
                    f.code, f.message
                ));
            }
            self.short_unrefused += short.len();
            let room = 3usize.saturating_sub(self.short_named.len());
            self.short_named.extend(short.first_words(room));
        }
        self.run(check, reads.with(SHORTFALLS, short))
    }

    /// How many checks ran, and how many a look build passed over.
    pub fn counts(&self) -> (usize, usize) {
        (self.ran, self.passed_over)
    }

    /// The line a look build prints about itself (spec-0151 §4).
    pub fn look_line(&self) -> String {
        let mut line = format!(
            "look: unproven — {} check(s) not run; {} shortfall(s) left unrefused",
            self.registry.len(),
            self.short_unrefused
        );
        if !self.short_named.is_empty() {
            line.push_str(&format!(" ({})", self.short_named.join("; ")));
        }
        line
    }

    /// Close the bench: the proving tree and the findings, in the order they
    /// were raised, the late ones last.
    pub fn close(self) -> (BuildOutput, Vec<Diagnostic>) {
        let Checks {
            proving,
            mut findings,
            late,
            ..
        } = self;
        findings.extend(late);
        (proving, findings)
    }
}

/// **A check raises only the codes it lists** (spec-0151 §5): a code raised by
/// a check that does not list it is an engine defect, stopped where it is
/// raised, naming both. The stop is the tests' and the gates' (a build of the
/// debug profile); a creator's build never turns the book-keeping into an
/// internal error.
///
/// # Panics
/// In a build with debug assertions, when `check` does not list `code`.
fn hold_to_listed(check: &Check, code: &str) {
    debug_assert!(
        check.codes.contains(&code),
        "the check `{}` raised `{code}`, which it does not list in `codes` (spec-0151 §5)",
        check.id
    );
}

/// A kept value's id as the bench keys it: the `'static` name of the fact it
/// was kept under, interned once per name for the life of the process.
fn leak_id(id: &str) -> &'static str {
    static NAMES: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
    let mut names = NAMES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(n) = names.iter().find(|n| **n == id) {
        return n;
    }
    let n: &'static str = Box::leak(id.to_string().into_boxed_str());
    names.push(n);
    n
}

/// **Reading back a kept value's names** (spec-0151 §10.5): a kept value whose
/// type names a thing by a `&'static str` — a kind, a form, a field of the
/// engine's own vocabulary — reads its names back interned once a process,
/// so the value a later check is handed is the one the check that kept it
/// held. Used as `#[serde(deserialize_with = "…")]` on such a field; the
/// field serializes, and so fingerprints, as the text it holds.
pub mod statics {
    use serde::{Deserialize, Deserializer};
    use std::collections::BTreeMap;

    /// A name of the engine's own vocabulary, as a kept value's field holds
    /// it. Spelled through this alias so serde's derive does not read the
    /// field as text borrowed from the input it is read from.
    pub type Name = &'static str;

    /// A name.
    pub fn str<'de, D: Deserializer<'de>>(d: D) -> Result<Name, D::Error> {
        Ok(super::leak_id(&String::deserialize(d)?))
    }

    /// A list of names.
    pub fn vec<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Name>, D::Error> {
        Ok(Vec::<String>::deserialize(d)?
            .iter()
            .map(|s| super::leak_id(s))
            .collect())
    }

    /// A map keyed by names.
    pub fn map<'de, D: Deserializer<'de>, V: Deserialize<'de>>(
        d: D,
    ) -> Result<BTreeMap<Name, V>, D::Error> {
        Ok(BTreeMap::<String, V>::deserialize(d)?
            .into_iter()
            .map(|(k, v)| (super::leak_id(&k), v))
            .collect())
    }

    /// A map whose keys are not text — a cell, a pair — kept as the list of
    /// its entries in key order, which every format writes: `#[serde(with =
    /// "…::statics::pairs")]`. Every key and every value is written.
    pub mod pairs {
        use serde::{Deserialize, Deserializer, Serialize, Serializer};
        use std::collections::BTreeMap;

        /// The entries, in key order.
        pub fn serialize<K: Serialize, V: Serialize, S: Serializer>(
            m: &BTreeMap<K, V>,
            s: S,
        ) -> Result<S::Ok, S::Error> {
            s.collect_seq(m.iter())
        }

        /// The map the entries make.
        pub fn deserialize<
            'de,
            K: Ord + Deserialize<'de>,
            V: Deserialize<'de>,
            D: Deserializer<'de>,
        >(
            d: D,
        ) -> Result<BTreeMap<K, V>, D::Error> {
            Ok(Vec::<(K, V)>::deserialize(d)?.into_iter().collect())
        }
    }

    /// A cell and a name, or none.
    #[allow(clippy::type_complexity)]
    pub fn opt_cell_str<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<Option<([i64; 3], Name)>, D::Error> {
        Ok(Option::<([i64; 3], String)>::deserialize(d)?.map(|(c, s)| (c, super::leak_id(&s))))
    }
}

/// **The campaign with its words erased** (spec-0151 §10.8): a copy of `c`
/// with every string of the l10n inventory ([`delvewright_dsl::each_string`])
/// erased — a translation tag keeps its key and loses its English, any other
/// string becomes empty. What the plan a check reads through
/// [`Reads::plan_erased`] holds, so a check that reads it cannot see a word.
pub fn erase_words(c: &delvewright_dsl::Campaign) -> delvewright_dsl::Campaign {
    let mut e = c.clone();
    delvewright_dsl::each_string(&mut e, &mut |_, s| erase_one(s));
    e
}

fn erase_one(s: &mut String) {
    *s = match delvewright_dsl::untag(s) {
        Some((key, _)) => delvewright_dsl::tag(key, ""),
        None => String::new(),
    };
}

/// The prefix of every inventory key of the dialogue's strings
/// ([`delvewright_dsl::each_string`]): each node's line, each option's label,
/// tooltip and outcome.
const DIALOGUE_KEYS: &str = "dlg.";

/// **The campaign with its dialogue erased** (spec-0151 §10.8): a copy of
/// `c` with every string of the l10n inventory under a dialogue key erased as
/// [`erase_words`] erases it, every other string kept. What the plan a check
/// reads through [`Reads::plan_unspoken`] holds.
pub fn erase_dialogue(c: &delvewright_dsl::Campaign) -> delvewright_dsl::Campaign {
    let mut e = c.clone();
    delvewright_dsl::each_string(&mut e, &mut |key, s| {
        if key.starts_with(DIALOGUE_KEYS) {
            erase_one(s);
        }
    });
    e
}

/// **A plan's own copies of its dialogue, erased**: each dialogue option's
/// label and tooltip, which the plan copies out of the campaign, erased as
/// [`erase_dialogue`] erases the campaign's. A copy left here is not a hole:
/// the unspoken plan's fingerprint carries it, and an edit to it moves the
/// plan.
pub fn erase_plan_dialogue(plan: &mut Plan<'_>) {
    for n in &mut plan.npcs {
        for o in &mut n.options {
            erase_one(&mut o.label);
            if let Some(t) = &mut o.tooltip {
                erase_one(t);
            }
        }
    }
}

/// **A plan's own copies of the campaign's words, erased**: the bundles the
/// plan holds beside the campaign — a checkpoint's `on_respawn`, a dialogue
/// option's checkpoint bundles, a shortcut's `on_unlock`, a trap's payload
/// effects, a stealth beat's `on_caught` — and the words it copies out of it
/// — a dialogue option's label and tooltip, a lethal volume's message, a
/// sign's lines, a fill's item names, a press answer's text — erased as
/// [`erase_words`] erases the campaign's, so a plan with its words erased
/// matches its bundles to its campaign's as the plan does, and an edit to
/// one of these words does not move it. A copy left here is not a hole: the
/// erased plan's fingerprint carries it, and an edit to it moves the plan.
pub fn erase_plan_words(plan: &mut Plan<'_>) {
    let erase = |list: &mut Vec<delvewright_dsl::QuestEffect>| {
        for e in list.iter_mut() {
            delvewright_dsl::each_effect_string(e, &mut |_, s| erase_one(s));
        }
    };
    for c in &mut plan.checkpoints {
        erase(&mut c.on_respawn);
    }
    for n in &mut plan.npcs {
        for o in &mut n.options {
            erase_one(&mut o.label);
            if let Some(t) = &mut o.tooltip {
                erase_one(t);
            }
            for (_, list) in &mut o.sets_checkpoints {
                erase(list);
            }
        }
    }
    for s in &mut plan.shortcuts {
        erase(&mut s.on_unlock);
    }
    for t in &mut plan.traps {
        erase(&mut t.payload_effects);
    }
    for b in &mut plan.stealth_beats {
        erase(&mut b.on_caught);
    }
    for v in &mut plan.lethal_volumes {
        erase_one(&mut v.message);
    }
    for sign in &mut plan.signs {
        sign.front
            .iter_mut()
            .chain(sign.back.iter_mut())
            .for_each(erase_one);
    }
    for loot in &mut plan.loot {
        for item in &mut loot.items {
            if let Some(n) = &mut item.stack.name {
                erase_one(n);
            }
        }
    }
    for a in &mut plan.answer_plans {
        erase_one(&mut a.text);
    }
}

/// **What a plan's fingerprint carries beside the plan** (spec-0151 §15.2):
/// the fields of the campaign it holds that the campaign's own `Serialize`
/// leaves out — the authored ambushes, whether they were expanded, and the
/// story effects each `run` is read as — and the build language. The plan
/// holds every other field of its campaign, so the plan and this are what it
/// is derived from; the input bytes are not, and an edit to a byte no field
/// of the campaign reads (a line of a function that writes nothing the
/// campaign reads it as) moves neither.
pub fn campaign_basis(c: &delvewright_dsl::Campaign, language: Option<&str>) -> Print {
    let mut runs: Vec<(&str, &[delvewright_dsl::QuestEffect])> = Vec::new();
    delvewright_dsl::for_each_effect_root(c, &mut |_, list| {
        for e in list {
            e.visit_deep(&mut |e| {
                if let delvewright_dsl::Verb::Run { function, .. } = &e.verb {
                    let read = e.nested_effect_lists();
                    runs.push((function.as_str(), read.first().copied().unwrap_or(&[])));
                }
            });
        }
    });
    let q = &c.quests.content;
    fingerprint::of(&(&q.ambushes, q.ambushes_expanded, runs, language))
}

/// **What a directory holds**: the fingerprint of every file under `dir`,
/// by its path relative to `dir`, in path order. A fact that names a
/// directory a check opens files in (the prefab library's) is read with this
/// beside it ([`Checks::fact_basis`]), so a check kept on the store is kept
/// across no change to a file it may open. An unreadable entry is read as
/// its path alone.
pub fn files_basis(dir: &std::path::Path) -> Print {
    fn walk(root: &std::path::Path, dir: &std::path::Path, out: &mut BTreeMap<String, Print>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for e in entries.filter_map(Result::ok) {
            let p = e.path();
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                let rel = p
                    .strip_prefix(root)
                    .unwrap_or(&p)
                    .to_string_lossy()
                    .replace('\\', "/");
                let print = std::fs::read(&p)
                    .map(|b| fingerprint::of_bytes(&b))
                    .unwrap_or([0; 32]);
                out.insert(rel, print);
            }
        }
    }
    let mut files = BTreeMap::new();
    walk(dir, dir, &mut files);
    fingerprint::of(&files)
}

/// The shortfalls of one derivation, the fact [`refuse_shortfalls`] reads.
pub const SHORTFALLS: FactId<Shortfalls> = FactId::varying("shortfalls");

/// **The check every derivation's shortfalls are refused by**: the first, with
/// the code and the words it has at the ground.
pub fn refuse_shortfalls(r: &Reads<'_, '_>, s: &mut Sink<'_>) -> Verdict {
    r.get(SHORTFALLS).refuse(s)
}

/// [`refuse_shortfalls`], printing every further one before the first.
pub fn refuse_shortfalls_listing(r: &Reads<'_, '_>, s: &mut Sink<'_>) -> Verdict {
    r.get(SHORTFALLS).refuse_listing(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_classes_each_row_and_refuses_a_path_neither_holds() {
        for p in [
            "datapack/pack.mcmeta",
            "server/server.properties",
            "creator-datapack/data/x/function/f.mcfunction",
            "resourcepack.zip",
            "SKINS.md",
        ] {
            assert_eq!(tree_of(p), Some(Tree::Player), "{p}");
        }
        for p in [
            "validation/x.json",
            "packtest-datapack/pack.mcmeta",
            "trials/a/pack.mcmeta",
            "critical-path.json",
            "render-plan.json",
        ] {
            assert_eq!(tree_of(p), Some(Tree::Proving), "{p}");
        }
        assert_eq!(tree_of("manifest.json"), Some(Tree::Index));
        for p in [
            "datapack",
            "SKINS.md.bak",
            "other.json",
            "validationx/a",
            "",
        ] {
            assert_eq!(tree_of(p), None, "{p}");
        }
    }

    #[test]
    #[should_panic(expected = "not a path of the player tree")]
    fn emission_cannot_write_a_proving_path() {
        PlayerTree::new().put("validation/a.json".to_string(), Vec::new());
    }

    fn raises_an_unlisted_refusal(_: &Reads<'_, '_>, _: &mut Sink<'_>) -> Verdict {
        Err(BuildFailure::Diagnostic {
            code: crate::compiler::plan::DW_BUILD,
            message: "x".to_string(),
        })
    }
    fn raises_an_unlisted_finding(_: &Reads<'_, '_>, s: &mut Sink<'_>) -> Verdict {
        s.warn(Diagnostic::new(
            crate::compiler::plan::DW_BUILD,
            "x",
            "",
            "x",
        ));
        Ok(())
    }
    static UNLISTED_REFUSAL: Check = Check {
        id: "unlisted-refusal",
        codes: &[],
        run: raises_an_unlisted_refusal,
    };
    static UNLISTED_FINDING: Check = Check {
        id: "unlisted-finding",
        codes: &[],
        run: raises_an_unlisted_finding,
    };
    static UNLISTED: &[&Check] = &[&UNLISTED_REFUSAL, &UNLISTED_FINDING];

    /// A check raises only the codes it lists (spec-0151 §5): a refusal …
    ///
    /// The stop is a debug assertion: in a build without debug assertions the
    /// same call returns, so the test holds each profile to its own behaviour
    /// (`hold_to_listed`), and the four below it likewise.
    #[test]
    #[cfg_attr(debug_assertions, should_panic(expected = "which it does not list"))]
    fn a_refusal_a_check_does_not_list_is_stopped() {
        let mut bench = Checks::new(Mode::Proven, UNLISTED);
        let _ = bench.run(&UNLISTED_REFUSAL, Reads::new());
    }

    /// … and a finding.
    #[test]
    #[cfg_attr(debug_assertions, should_panic(expected = "which it does not list"))]
    fn a_finding_a_check_does_not_list_is_stopped() {
        let mut bench = Checks::new(Mode::Proven, UNLISTED);
        let _ = bench.run(&UNLISTED_FINDING, Reads::new());
    }

    /// A shortfall is refused by a check that lists its code.
    #[test]
    #[cfg_attr(debug_assertions, should_panic(expected = "which it does not list"))]
    fn a_shortfall_a_check_does_not_list_is_stopped() {
        let mut bench = Checks::new(Mode::Look, UNLISTED);
        let mut short = Shortfalls::none();
        short.push(Failure::new(
            crate::compiler::nav::DW_CHECKPOINT_UNSTANDABLE,
            "x",
        ));
        let _ = bench.refuse_short(&UNLISTED_REFUSAL, Reads::new(), &short);
    }

    /// A shortfall is never of the validity kind: that is underivable.
    #[test]
    #[cfg_attr(
        debug_assertions,
        should_panic(expected = "records no shortfall under one")
    )]
    fn a_shortfall_under_a_validity_code_is_stopped() {
        Shortfalls::none().push(Failure::new(crate::compiler::plan::DW_BUILD, "x"));
    }

    /// Only a code of `UNDERIVABLE` stops a derivation.
    #[test]
    #[cfg_attr(
        debug_assertions,
        should_panic(expected = "not in `check::UNDERIVABLE`")
    )]
    fn an_underivable_outside_the_list_is_stopped() {
        let _ = Underivable::held_to(&[], crate::compiler::plan::DW_NO_ENTRY_ANCHOR, "x");
    }

    #[test]
    #[should_panic(expected = "not of the validity kind")]
    fn an_underivable_takes_a_validity_code_alone() {
        let _ = Underivable::new(crate::compiler::emit::DW_NAME_COLLISION, "x");
    }

    /// spec-0151 §3: the plan stops at a validity code alone — a claim it
    /// cannot derive is a shortfall it derives past.
    #[test]
    #[should_panic(expected = "not of the validity kind")]
    fn the_plan_stops_at_a_validity_code_alone() {
        let _ = crate::compiler::plan::PlanError::new(crate::compiler::plan::DW_GATE_DEADLOCK, "x");
    }

    #[test]
    #[should_panic(expected = "the plan stops at one")]
    fn a_plan_shortfall_is_never_a_validity_code() {
        let _ = crate::compiler::plan::PlanShort::new(crate::compiler::plan::DW_BUILD, "x");
    }

    /// A shortfall of the plan is raised under a code the check that refuses
    /// it lists, and under no other.
    #[test]
    #[should_panic(expected = "does not list it")]
    fn a_plan_shortfall_is_under_a_code_its_check_lists() {
        let _ = crate::compiler::plan::PlanShort::new(
            crate::compiler::nav::DW_CHECKPOINT_UNSTANDABLE,
            "x",
        );
    }

    /// The plan's shortfalls refused where the plan is built: the first, with
    /// its words and the advisories raised before it.
    #[test]
    fn the_plan_refuses_its_first_shortfall_with_its_words() {
        use crate::compiler::plan::{DW_GATE_DEADLOCK, DW_TELEPORT_LINK, PlanShort};
        assert!(crate::compiler::emit::refuse_plan_shortfalls(&[]).is_ok());
        let first = PlanShort::new(DW_GATE_DEADLOCK, "a gate nobody opens");
        let e = crate::compiler::emit::refuse_plan_shortfalls(&[
            first,
            PlanShort::new(DW_TELEPORT_LINK, "a link"),
        ])
        .unwrap_err();
        assert_eq!(e.failure.code, DW_GATE_DEADLOCK);
        assert_eq!(e.failure.message, "a gate nobody opens");
    }

    fn judge_one(r: &Reads<'_, '_>, s: &mut Sink<'_>) -> Verdict {
        let n = *r.get(N);
        s.put_json("validation/n.json", &serde_json::json!({ "n": n }));
        s.keep(DOUBLED, n * 2);
        Ok(())
    }
    fn judge_two(r: &Reads<'_, '_>, s: &mut Sink<'_>) -> Verdict {
        let d = *r.kept(DOUBLED);
        if d > 10 {
            return Err(BuildFailure::Diagnostic {
                code: crate::compiler::plan::DW_BUILD,
                message: format!("{d} is too many"),
            });
        }
        s.put_json("validation/d.json", &serde_json::json!({ "d": d }));
        Ok(())
    }
    fn writes_a_player_path(_: &Reads<'_, '_>, s: &mut Sink<'_>) -> Verdict {
        s.put("datapack/x.mcfunction".to_string(), Vec::new());
        Ok(())
    }
    const N: FactId<u32> = FactId::new("n");
    const DOUBLED: FactId<u32> = FactId::new("doubled");
    static ONE: Check = Check {
        id: "one",
        codes: &[],
        run: judge_one,
    };
    static TWO: Check = Check {
        id: "two",
        codes: &["DW0300"],
        run: judge_two,
    };
    static STRAY: Check = Check {
        id: "stray",
        codes: &[],
        run: writes_a_player_path,
    };
    static REGISTRY: &[&Check] = &[&ONE, &TWO, &STRAY, &SHORT];
    static SHORT: Check = Check {
        id: "short",
        codes: &["DW0300"],
        run: refuse_shortfalls,
    };
    static REFUSING: &[&Check] = &[&SHORT];

    #[test]
    fn a_proven_bench_runs_in_order_and_hands_on_what_one_keeps() {
        let mut bench = Checks::new(Mode::Proven, REGISTRY);
        bench.run(&ONE, Reads::new().with(N, &4)).unwrap();
        bench.run(&TWO, Reads::new()).unwrap();
        assert_eq!(bench.counts(), (2, 0));
        let (tree, _) = bench.close();
        assert_eq!(
            tree.keys().map(String::as_str).collect::<Vec<_>>(),
            ["validation/d.json", "validation/n.json"]
        );
        let mut refusing = Checks::new(Mode::Proven, REGISTRY);
        refusing.run(&ONE, Reads::new().with(N, &6)).unwrap();
        assert!(refusing.run(&TWO, Reads::new()).is_err());
    }

    #[test]
    fn a_look_bench_runs_nothing_and_counts_the_shortfalls() {
        let mut bench = Checks::new(Mode::Look, REGISTRY);
        bench.run(&ONE, Reads::new()).unwrap();
        bench.run(&TWO, Reads::new()).unwrap();
        let short = Shortfalls(vec![Failure::new(
            crate::compiler::plan::DW_BUILD,
            "one seat short. More words",
        )]);
        bench
            .refuse_short(&SHORT, Reads::new(), &short)
            .expect("a look build refuses no shortfall");
        assert_eq!(bench.counts(), (0, 3));
        assert!(bench.look_line().contains("1 shortfall(s) left unrefused"));
        assert!(bench.look_line().contains("one seat short"));
        let (tree, findings) = bench.close();
        assert!(tree.is_empty() && findings.is_empty());
        let mut proven = Checks::new(Mode::Proven, REFUSING);
        assert!(proven.refuse_short(&SHORT, Reads::new(), &short).is_err());
    }

    #[test]
    #[should_panic(expected = "registered after it")]
    fn a_check_run_out_of_order_is_stopped() {
        let mut bench = Checks::new(Mode::Look, REGISTRY);
        bench.run(&TWO, Reads::new()).unwrap();
        bench.run(&ONE, Reads::new()).unwrap();
    }

    #[test]
    #[should_panic(expected = "not a path of the proving tree")]
    fn a_check_cannot_write_a_player_path() {
        let mut bench = Checks::new(Mode::Proven, REGISTRY);
        let _ = bench.run(&STRAY, Reads::new());
    }

    #[test]
    fn reads_records_what_it_hands_in_order() {
        let r = Reads::new().with(N, &1).with(DOUBLED, &2);
        let _ = r.get(DOUBLED);
        let _ = r.get(N);
        assert_eq!(r.asked(), ["doubled", "n"]);
    }

    #[test]
    #[should_panic(expected = "changed a file of the player tree")]
    fn a_whole_pass_that_changes_a_player_file_is_stopped() {
        let proving = BuildOutput::new();
        let mut sink = Sink::over(&proving, None, None);
        let mut player = BuildOutput::new();
        player.insert("datapack/f.mcfunction".to_string(), b"say a\n".to_vec());
        sink.whole(&player, |t| {
            t.insert("datapack/f.mcfunction".to_string(), b"say b\n".to_vec());
        });
    }

    // ---- groups (spec-0152 §7) ----

    fn has_doubled(r: &Reads<'_, '_>, s: &mut Sink<'_>) -> Verdict {
        let had = r.has_kept(DOUBLED);
        s.put_json("validation/had.json", &serde_json::json!({ "had": had }));
        Ok(())
    }
    fn reads_the_tree(r: &Reads<'_, '_>, s: &mut Sink<'_>) -> Verdict {
        let n = s.proving().len() + usize::try_from(*r.get(N)).unwrap_or(0);
        s.line(format!("group-test tree {n}"));
        Ok(())
    }
    fn alone(r: &Reads<'_, '_>, s: &mut Sink<'_>) -> Verdict {
        let n = *r.get(N);
        s.line(format!("group-test alone {n}"));
        s.put_json("validation/alone.json", &serde_json::json!({ "n": n }));
        s.keep(ALONE, n + 1);
        Ok(())
    }
    const ALONE: FactId<u32> = FactId::new("alone");
    static HAS: Check = Check {
        id: "has",
        codes: &[],
        run: has_doubled,
    };
    static TREE: Check = Check {
        id: "tree",
        codes: &[],
        run: reads_the_tree,
    };
    static ALONE_CHECK: Check = Check {
        id: "alone",
        codes: &[],
        run: alone,
    };
    static GROUPED: &[&Check] = &[&TREE, &ONE, &ALONE_CHECK, &TWO, &HAS, &STRAY];

    /// The message a stopped run panicked with.
    fn stopped(f: impl FnOnce() + std::panic::UnwindSafe) -> String {
        let p = std::panic::catch_unwind(f).expect_err("the group is stopped");
        p.downcast_ref::<String>()
            .cloned()
            .or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_string()))
            .unwrap_or_default()
    }

    /// **A member that reads its group-mate's yield is stopped**, naming
    /// both, at one thread and at eight: a kept value read through
    /// [`Reads::kept`], a kept value asked after through [`Reads::has_kept`],
    /// and the proving tree a mate before it writes.
    #[test]
    fn a_member_that_reads_a_group_mates_yield_is_stopped_at_every_thread_count() {
        let planted: [(&[&'static Check], &str); 3] = [
            (
                &[&ONE, &TWO],
                "the check `two` read `doubled`, which its group-mate `one` yields",
            ),
            (
                &[&ONE, &HAS],
                "the check `has` read `doubled`, which its group-mate `one` yields",
            ),
            (&[&ALONE_CHECK, &HAS], ""),
        ];
        let mut stops = 0;
        for n in [1usize, 8] {
            for (members, want) in planted {
                let run = || {
                    crate::par::with_threads(n, || {
                        let mut bench = Checks::new(Mode::Proven, GROUPED);
                        bench.run_group(members, || Reads::new().with(N, &4))
                    })
                };
                if want.is_empty() {
                    // `alone` keeps no value `has` asks for, and writes a file
                    // `has` does not read: the group stands.
                    run().expect("a group whose members read nothing of each other");
                    continue;
                }
                let msg = stopped(|| {
                    let _ = run();
                });
                assert!(msg.contains(want), "at {n} thread(s): {msg}");
                stops += 1;
            }
            // The proving tree a mate before it writes.
            let msg = stopped(|| {
                let _ = crate::par::with_threads(n, || {
                    let mut bench = Checks::new(Mode::Proven, AFTER);
                    bench.run_group(&[&ALONE_CHECK, &TREE_AFTER], || Reads::new().with(N, &4))
                });
            });
            assert!(
                msg.contains("the check `tree-after` read `proving-tree`, which its group-mate `alone` yields"),
                "at {n} thread(s): {msg}"
            );
            stops += 1;
        }
        eprintln!("group-mate binding: {stops} planted read(s) stopped over 2 thread count(s)");
        assert_eq!(stops, 6);
    }
    static AFTER: &[&Check] = &[&ALONE_CHECK, &TREE_AFTER];
    static TREE_AFTER: Check = Check {
        id: "tree-after",
        codes: &[],
        run: reads_the_tree,
    };

    /// **A group writes what its order writes** (spec-0152 §7): a group run
    /// at one thread and at eight leaves the proving tree, the findings, the
    /// kept values and the lines that running its members one after another
    /// leaves; a member reading the tree as it stood before the group is
    /// first, so it reads what it would in order.
    #[test]
    fn a_group_writes_what_its_order_writes() {
        let reads = || Reads::new().with(N, &41);
        let in_order = || {
            let ((tree, findings, kept), said) = crate::compiler::notes::capture(|| {
                let mut bench = Checks::new(Mode::Proven, GROUPED);
                bench.run(&TREE, reads()).unwrap();
                bench.run(&ONE, reads()).unwrap();
                bench.run(&ALONE_CHECK, reads()).unwrap();
                let kept = bench.kept.keys().copied().collect::<Vec<_>>();
                let (tree, findings) = bench.close();
                (tree, findings.len(), kept)
            });
            (tree, findings, kept, said)
        };
        let want = in_order();
        let mut bound = 0;
        for n in [1usize, 8] {
            let got = crate::par::with_threads(n, || {
                let ((tree, findings, kept), said) = crate::compiler::notes::capture(|| {
                    let mut bench = Checks::new(Mode::Proven, GROUPED);
                    bench
                        .run_group(&[&TREE, &ONE, &ALONE_CHECK], reads)
                        .unwrap();
                    let kept = bench.kept.keys().copied().collect::<Vec<_>>();
                    assert_eq!(bench.groups, (1, 3, 3));
                    let (tree, findings) = bench.close();
                    (tree, findings.len(), kept)
                });
                (tree, findings, kept, said)
            });
            let mine = |l: &Vec<crate::compiler::notes::Line>| -> Vec<String> {
                l.iter()
                    .filter_map(|l| match l {
                        crate::compiler::notes::Line::Note(l) => Some(l.clone()),
                        crate::compiler::notes::Line::Err(_) => None,
                    })
                    .collect()
            };
            assert_eq!(got.0, want.0, "the proving tree at {n} thread(s)");
            assert_eq!(got.1, want.1);
            assert_eq!(got.2, want.2, "the kept values at {n} thread(s)");
            assert_eq!(mine(&got.3), mine(&want.3), "the lines at {n} thread(s)");
            assert_eq!(mine(&got.3).len(), 2, "{:?}", got.3);
            bound += got.0.len();
        }
        eprintln!("group-order binding: {bound} proving file(s) compared over 2 thread count(s)");
        assert!(bound > 0);
    }
}
