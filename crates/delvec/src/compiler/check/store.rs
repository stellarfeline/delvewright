//! **The store of proofs** (spec-0151 §10.4, §10.9): for each check that
//! passed, its trace — the facts it read with their fingerprints, in the
//! order read — and its yield, kept under `<campaign>/.out/proofs/`, one file
//! a check, named for the engine first.
//!
//! A file holds the traces of one check, one for each time the build ran it
//! (an edit batch's check runs once a batch), and one more file a demanded
//! fact holds every trace of that fact this engine computed. A file that does
//! not decode is read as absent. The first write of a run removes every file
//! another engine wrote, which no run of this engine can read (the reach
//! bank's rule, `nav::world::reach::persist`).
//!
//! A stored derivation (spec-0152 §4) keeps its traces in one more file of
//! its own: what it read, and its value's encoding, which a build whose reads
//! verify decodes in place of deriving it. That value is a derivation's, and
//! emission may read it; it is what deriving it again would give, held by
//! the round trip [`crate::compiler::check::Checks::derive`] asserts as it
//! keeps one and by `tests/it/proof_store.rs`.
//!
//! The store never enters the build tree, and a build's bytes depend on its
//! inputs alone.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use delvewright_dsl::Diagnostic;
use sha2::{Digest, Sha256};

use super::fingerprint::{self, Print};

const MAGIC: &[u8; 8] = b"DWPROOF3";

/// One fact a check read, and its fingerprint when it was read: `None` for a
/// kept value no earlier check kept.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Read {
    /// The fact's id.
    pub id: String,
    /// Its fingerprint.
    pub print: Option<Print>,
}

/// A change a check made to the proving tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileOp {
    /// The file at a path, written.
    Put(String, Vec<u8>),
    /// The file at a path, removed.
    Remove(String),
}

/// A value a check kept for a later one: its fingerprint and its encoding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptRecord {
    /// The fact's id.
    pub id: String,
    /// Its fingerprint.
    pub print: Print,
    /// Its encoding, which a later check that runs decodes.
    pub encoded: String,
}

/// **What a check gave its sink** (spec-0151 §10.1): binding lines, findings,
/// proving files and kept values, in the order given. A passing verdict is
/// implied: only a pass is kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Yield {
    /// The binding lines it said.
    pub lines: Vec<String>,
    /// The findings it raised.
    pub findings: Vec<Diagnostic>,
    /// The findings it raised to be reported last.
    pub late: Vec<Diagnostic>,
    /// Its changes to the proving tree.
    pub files: Vec<FileOp>,
    /// The values it kept.
    pub kept: Vec<KeptRecord>,
    /// How many objects it stated each report code judged (spec-0151 §9).
    pub judged: Vec<(String, usize)>,
    /// The lines it stated it examined, held back until the build's own
    /// findings are out.
    pub examined: Vec<String>,
}

/// **One check's trace** (spec-0151 §10.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trace {
    /// What it read, in order.
    pub reads: Vec<Read>,
    /// What it yielded.
    pub yields: Yield,
}

/// One trace of a demanded fact: what it read and the fingerprint of what it
/// derived.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DemandTrace {
    /// What it read, in order.
    pub reads: Vec<Read>,
    /// The fingerprint of its value.
    pub print: Print,
}

/// **One trace of a stored derivation** (spec-0152 §4): what it read, and
/// its value's encoding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredTrace {
    /// What it read, in order.
    pub reads: Vec<Read>,
    /// Its value, encoded.
    pub encoded: String,
}

/// What a build did with one stored derivation, for the ledger.
#[derive(Clone, Debug)]
pub struct StoredRow {
    /// The derivation's id.
    pub id: &'static str,
    /// Whether its value was decoded from a trace (`true`) or derived.
    pub kept: bool,
    /// Whether a kept value was derived again and found equal
    /// (`DELVEC_STORED_VERIFY`).
    pub verified: bool,
    /// The fingerprint of the value handed on.
    pub print: Print,
    /// The bytes of its encoding.
    pub bytes: usize,
}

/// The key of a check's trace: the SHA-256 of its id, the engine and what it
/// read, in canonical form.
pub fn key(check: &str, engine: &Print, reads: &[Read]) -> Print {
    fingerprint::of(&(check, engine, reads))
}

/// Whether a check ran or was kept, for the ledger.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// It ran: the first fact that had moved, or `no trace`.
    Ran(String),
    /// Its trace verified, and its yield was replayed.
    Kept,
}

/// One row of the proof ledger.
#[derive(Clone, Debug)]
pub struct Row {
    /// The check's id.
    pub check: &'static str,
    /// Which run of it this build made, from zero.
    pub ordinal: usize,
    /// Its key, when it passed.
    pub key: Option<Print>,
    /// Ran or kept.
    pub outcome: Outcome,
    /// Whether it read the whole plan.
    pub whole_plan: bool,
    /// Whether it read a section of the world ([`crate::compiler::check::Checks::world_facts`]).
    pub world: bool,
}

/// **The store of one campaign's proofs**: where it lives, which engine reads
/// it, whether this build reads it at all, and what this build did.
pub struct Store {
    dir: PathBuf,
    engine: Print,
    cold: bool,
    loaded: Mutex<BTreeMap<String, Vec<Trace>>>,
    demands_loaded: Mutex<BTreeMap<String, Vec<DemandTrace>>>,
    stored_loaded: Mutex<BTreeMap<String, Vec<StoredTrace>>>,
    rows: Mutex<Vec<Row>>,
    stored_rows: Mutex<Vec<StoredRow>>,
    batches: Mutex<(usize, usize)>,
    reclaimed: Mutex<bool>,
}

/// The SHA-256 of the running executable's own bytes (the reach bank's rule).
pub fn engine() -> Print {
    std::env::current_exe()
        .ok()
        .and_then(|p| std::fs::read(p).ok())
        .map(|b| Sha256::digest(&b).into())
        .unwrap_or([0; 32])
}

impl Store {
    /// The store at `dir`, read by `engine`; a cold store reads no trace and
    /// overwrites every one.
    pub fn new(dir: PathBuf, engine: Print, cold: bool) -> Self {
        Store {
            dir,
            engine,
            cold,
            loaded: Mutex::new(BTreeMap::new()),
            demands_loaded: Mutex::new(BTreeMap::new()),
            stored_loaded: Mutex::new(BTreeMap::new()),
            rows: Mutex::new(Vec::new()),
            stored_rows: Mutex::new(Vec::new()),
            batches: Mutex::new((0, 0)),
            reclaimed: Mutex::new(false),
        }
    }

    /// The store of the campaign at `campaign`: `<campaign>/.out/proofs/`.
    pub fn of_campaign(campaign: &Path, cold: bool) -> Self {
        Store::new(campaign.join(".out").join("proofs"), engine(), cold)
    }

    /// The engine this store is read by.
    pub fn engine(&self) -> &Print {
        &self.engine
    }

    /// Whether this build reads no trace.
    pub fn cold(&self) -> bool {
        self.cold
    }

    fn prefix(&self) -> String {
        fingerprint::hex(&self.engine)[..16].to_string()
    }

    fn file(&self, kind: &str, id: &str) -> PathBuf {
        let name = fingerprint::hex(&fingerprint::of(&(kind, id)));
        self.dir
            .join(format!("{}-{kind}-{}.proof", self.prefix(), &name[..32]))
    }

    /// The trace of the `ordinal`th run of `check`, when the store holds one.
    pub fn trace(&self, check: &str, ordinal: usize) -> Option<Trace> {
        if self.cold {
            return None;
        }
        let mut loaded = self
            .loaded
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let traces = loaded.entry(check.to_string()).or_insert_with(|| {
            std::fs::read(self.file("check", check))
                .ok()
                .and_then(|b| decode_traces(&b, check))
                .unwrap_or_default()
        });
        traces.get(ordinal).cloned()
    }

    /// Every trace the store holds of the demanded fact `id`.
    pub fn demand_traces(&self, id: &str) -> Vec<DemandTrace> {
        if self.cold {
            return Vec::new();
        }
        let mut loaded = self
            .demands_loaded
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        loaded
            .entry(id.to_string())
            .or_insert_with(|| {
                std::fs::read(self.file("demand", id))
                    .ok()
                    .and_then(|b| decode_demands(&b, id))
                    .unwrap_or_default()
            })
            .clone()
    }

    /// Every trace the store holds of the stored derivation `id`, newest
    /// first; none in a cold build.
    pub fn stored_traces(&self, id: &str) -> Vec<StoredTrace> {
        if self.cold {
            return Vec::new();
        }
        self.stored_all(id)
    }

    fn stored_all(&self, id: &str) -> Vec<StoredTrace> {
        let mut loaded = self
            .stored_loaded
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        loaded
            .entry(id.to_string())
            .or_insert_with(|| {
                if self.cold {
                    return Vec::new();
                }
                std::fs::read(self.file("stored", id))
                    .ok()
                    .and_then(|b| decode_stored(&b, id))
                    .unwrap_or_default()
            })
            .clone()
    }

    /// Keep a trace of the stored derivation `id`, before the others the
    /// store holds of it (the eight newest).
    pub fn put_stored(&self, id: &str, trace: StoredTrace) {
        let mut all = self.stored_all(id);
        all.retain(|t| t != &trace);
        all.insert(0, trace);
        all.truncate(8);
        let bytes = encode_stored(id, &all);
        self.stored_loaded
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(id.to_string(), all);
        self.write(&self.file("stored", id), &bytes);
    }

    /// Record what this build did with a stored derivation.
    pub fn stored_row(&self, row: StoredRow) {
        self.stored_rows
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(row);
    }

    /// Record one edit batch laid, and whether `build/edit-batch` judges the
    /// world it leaves (spec-0152 §6).
    pub fn batch_laid(&self, world_judged: bool) {
        let mut b = self
            .batches
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        b.0 += 1;
        b.1 += usize::from(world_judged);
    }

    /// What this build did with its stored derivations.
    pub fn stored_rows(&self) -> Vec<StoredRow> {
        self.stored_rows
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    fn reclaim_others(&self) {
        if std::mem::replace(
            &mut *self
                .reclaimed
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
            true,
        ) {
            return;
        }
        let _ = std::fs::create_dir_all(&self.dir);
        let mine = format!("{}-", self.prefix());
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            return;
        };
        for e in entries.filter_map(Result::ok) {
            let name = e.file_name();
            let name = name.to_string_lossy();
            if name.ends_with(".proof") && !name.starts_with(&mine) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }

    fn write(&self, path: &Path, bytes: &[u8]) {
        self.reclaim_others();
        let tmp = path.with_extension(format!("proof.{}", std::process::id()));
        if std::fs::write(&tmp, bytes).is_err() || std::fs::rename(&tmp, path).is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
    }

    /// Keep the trace of the `ordinal`th run of `check`, which passed.
    pub fn put(&self, check: &str, ordinal: usize, trace: Trace) {
        let bytes = {
            let mut loaded = self
                .loaded
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let traces = loaded.entry(check.to_string()).or_insert_with(|| {
                if self.cold {
                    Vec::new()
                } else {
                    std::fs::read(self.file("check", check))
                        .ok()
                        .and_then(|b| decode_traces(&b, check))
                        .unwrap_or_default()
                }
            });
            // The trace of this run replaces the one at its ordinal and no
            // other: a later run of the same check keeps its own trace, which
            // its own reads verify.
            if ordinal < traces.len() {
                traces[ordinal] = trace;
            } else {
                traces.resize(
                    ordinal,
                    Trace {
                        reads: vec![Read {
                            id: "absent".to_string(),
                            print: None,
                        }],
                        yields: Yield::default(),
                    },
                );
                traces.push(trace);
            }
            encode_traces(check, traces)
        };
        self.write(&self.file("check", check), &bytes);
    }

    /// Keep a trace of the demanded fact `id`, beside the others the store
    /// holds of it (the eight newest).
    pub fn put_demand(&self, id: &str, trace: DemandTrace) {
        let mut all = self.demand_traces(id);
        all.retain(|t| t != &trace);
        all.insert(0, trace);
        all.truncate(8);
        let bytes = encode_demands(id, &all);
        self.demands_loaded
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(id.to_string(), all);
        self.write(&self.file("demand", id), &bytes);
    }

    /// Record one row of the ledger.
    pub fn row(&self, row: Row) {
        self.rows
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(row);
    }

    /// The rows this build recorded.
    pub fn rows(&self) -> Vec<Row> {
        self.rows
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// How many bytes the store's files take.
    pub fn bytes(&self) -> u64 {
        std::fs::read_dir(&self.dir)
            .map(|es| {
                es.filter_map(Result::ok)
                    .filter_map(|e| e.metadata().ok())
                    .filter(std::fs::Metadata::is_file)
                    .map(|m| m.len())
                    .sum()
            })
            .unwrap_or(0)
    }

    /// The line a build prints about its proofs (spec-0151 §10.9). It counts
    /// **runs**, one a row of the ledger: a check that judges each object of
    /// its kind (an edit batch's) runs once an object, so the runs outnumber
    /// the distinct checks the line also states.
    pub fn line(&self) -> String {
        let rows = self
            .rows
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let ran = rows
            .iter()
            .filter(|r| matches!(r.outcome, Outcome::Ran(_)))
            .count();
        let kept = rows.len() - ran;
        let whole = rows.iter().filter(|r| r.whole_plan).count();
        let world = rows.iter().filter(|r| r.world).count();
        let world_ran = rows
            .iter()
            .filter(|r| r.world && matches!(r.outcome, Outcome::Ran(_)))
            .count();
        let checks = rows
            .iter()
            .map(|r| r.check)
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        let stored = self
            .stored_rows
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let stored_kept = stored.iter().filter(|r| r.kept).count();
        let (laid, judged) = *self
            .batches
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        format!(
            "proofs: {} run(s) of {checks} check(s) — {ran} ran, {kept} kept; {whole} read the \
             whole plan; {world} read a world section, {world_ran} of them ran; {} stored \
             derivation(s), {stored_kept} kept; {laid} edit batch(es) laid, the world judged \
             after {judged}; store {} bytes",
            rows.len(),
            stored.len(),
            self.bytes()
        )
    }

    /// The proof ledger (spec-0151 §10.9): the manifest's SHA-256, the counts,
    /// and a row a check.
    pub fn ledger(&self, manifest_sha256: Option<&str>) -> serde_json::Value {
        let rows = self
            .rows
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let ran = rows
            .iter()
            .filter(|r| matches!(r.outcome, Outcome::Ran(_)))
            .count();
        serde_json::json!({
            "format": "delvewright-proof-ledger/1",
            "manifest_sha256": manifest_sha256,
            "engine": fingerprint::hex(&self.engine),
            "cold": self.cold,
            "checks": rows.len(),
            "ran": ran,
            "kept": rows.len() - ran,
            "whole_plan": rows.iter().filter(|r| r.whole_plan).count(),
            "world": rows.iter().filter(|r| r.world).count(),
            "stored": self.stored_rows.lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter().map(|r| serde_json::json!({
                "id": r.id,
                "outcome": if r.kept { "kept" } else { "derived" },
                "verified": r.verified,
                "print": fingerprint::hex(&r.print),
                "bytes": r.bytes,
            })).collect::<Vec<_>>(),
            "rows": rows.iter().map(|r| {
                let mut o = serde_json::json!({
                    "check": r.check,
                    "ordinal": r.ordinal,
                    "key": r.key.as_ref().map(fingerprint::hex),
                    "world": r.world,
                });
                match &r.outcome {
                    Outcome::Kept => { o["outcome"] = "kept".into(); }
                    Outcome::Ran(moved) => {
                        o["outcome"] = "ran".into();
                        o["moved"] = moved.as_str().into();
                    }
                }
                o
            }).collect::<Vec<_>>(),
        })
    }
}

// --------------------------------------------------------------- the format

#[derive(Default)]
struct Enc(Vec<u8>);

impl Enc {
    fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    fn len(&mut self, n: usize) {
        self.0.extend_from_slice(&(n as u64).to_le_bytes());
    }
    fn bytes(&mut self, b: &[u8]) {
        self.len(b.len());
        self.0.extend_from_slice(b);
    }
    fn text(&mut self, s: &str) {
        self.bytes(s.as_bytes());
    }
    fn print(&mut self, p: &Print) {
        self.0.extend_from_slice(p);
    }
    fn reads(&mut self, reads: &[Read]) {
        self.len(reads.len());
        for r in reads {
            self.text(&r.id);
            match &r.print {
                None => self.u8(0),
                Some(p) => {
                    self.u8(1);
                    self.print(p);
                }
            }
        }
    }
    fn diags(&mut self, ds: &[Diagnostic]) {
        let json = serde_json::to_string(ds).expect("a diagnostic serializes");
        self.text(&json);
    }
}

struct Dec<'a> {
    b: &'a [u8],
    at: usize,
}

impl Dec<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let s = self.b.get(self.at..self.at.checked_add(n)?)?;
        self.at += n;
        Some(s)
    }
    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }
    fn len(&mut self) -> Option<usize> {
        let n = self.count()?;
        (n <= self.b.len() - self.at).then_some(n)
    }
    /// A number that is not a length: nothing bounds it by what is left.
    fn count(&mut self) -> Option<usize> {
        usize::try_from(u64::from_le_bytes(self.take(8)?.try_into().ok()?)).ok()
    }
    fn bytes(&mut self) -> Option<Vec<u8>> {
        let n = self.len()?;
        Some(self.take(n)?.to_vec())
    }
    fn text(&mut self) -> Option<String> {
        String::from_utf8(self.bytes()?).ok()
    }
    fn print(&mut self) -> Option<Print> {
        self.take(32)?.try_into().ok()
    }
    fn reads(&mut self) -> Option<Vec<Read>> {
        let n = self.len()?;
        let mut out = Vec::with_capacity(n.min(1024));
        for _ in 0..n {
            let id = self.text()?;
            let print = match self.u8()? {
                0 => None,
                1 => Some(self.print()?),
                _ => return None,
            };
            out.push(Read { id, print });
        }
        Some(out)
    }
    fn diags(&mut self) -> Option<Vec<Diagnostic>> {
        serde_json::from_str(&self.text()?).ok()
    }
}

fn encode_traces(check: &str, traces: &[Trace]) -> Vec<u8> {
    let mut e = Enc::default();
    e.0.extend_from_slice(MAGIC);
    e.text("check");
    e.text(check);
    e.len(traces.len());
    for t in traces {
        e.reads(&t.reads);
        let y = &t.yields;
        e.len(y.lines.len());
        for l in &y.lines {
            e.text(l);
        }
        e.diags(&y.findings);
        e.diags(&y.late);
        e.len(y.files.len());
        for f in &y.files {
            match f {
                FileOp::Put(p, b) => {
                    e.u8(1);
                    e.text(p);
                    e.bytes(b);
                }
                FileOp::Remove(p) => {
                    e.u8(0);
                    e.text(p);
                }
            }
        }
        e.len(y.kept.len());
        for k in &y.kept {
            e.text(&k.id);
            e.print(&k.print);
            e.text(&k.encoded);
        }
        e.len(y.judged.len());
        for (code, n) in &y.judged {
            e.text(code);
            e.len(*n);
        }
        e.len(y.examined.len());
        for l in &y.examined {
            e.text(l);
        }
    }
    e.0
}

fn decode_traces(b: &[u8], check: &str) -> Option<Vec<Trace>> {
    let mut d = Dec { b, at: 0 };
    if d.take(8)? != MAGIC || d.text()? != "check" || d.text()? != check {
        return None;
    }
    let n = d.len()?;
    let mut out = Vec::new();
    for _ in 0..n {
        let reads = d.reads()?;
        let lines = (0..d.len()?)
            .map(|_| d.text())
            .collect::<Option<Vec<_>>>()?;
        let findings = d.diags()?;
        let late = d.diags()?;
        let files = (0..d.len()?)
            .map(|_| match d.u8()? {
                1 => Some(FileOp::Put(d.text()?, d.bytes()?)),
                0 => Some(FileOp::Remove(d.text()?)),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()?;
        let kept = (0..d.len()?)
            .map(|_| {
                Some(KeptRecord {
                    id: d.text()?,
                    print: d.print()?,
                    encoded: d.text()?,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let judged = (0..d.len()?)
            .map(|_| Some((d.text()?, d.count()?)))
            .collect::<Option<Vec<_>>>()?;
        let examined = (0..d.len()?)
            .map(|_| d.text())
            .collect::<Option<Vec<_>>>()?;
        out.push(Trace {
            reads,
            yields: Yield {
                lines,
                findings,
                late,
                files,
                kept,
                judged,
                examined,
            },
        });
    }
    (d.at == b.len()).then_some(out)
}

fn encode_demands(id: &str, traces: &[DemandTrace]) -> Vec<u8> {
    let mut e = Enc::default();
    e.0.extend_from_slice(MAGIC);
    e.text("demand");
    e.text(id);
    e.len(traces.len());
    for t in traces {
        e.reads(&t.reads);
        e.print(&t.print);
    }
    e.0
}

fn decode_demands(b: &[u8], id: &str) -> Option<Vec<DemandTrace>> {
    let mut d = Dec { b, at: 0 };
    if d.take(8)? != MAGIC || d.text()? != "demand" || d.text()? != id {
        return None;
    }
    let n = d.len()?;
    let mut out = Vec::new();
    for _ in 0..n {
        out.push(DemandTrace {
            reads: d.reads()?,
            print: d.print()?,
        });
    }
    (d.at == b.len()).then_some(out)
}

fn encode_stored(id: &str, traces: &[StoredTrace]) -> Vec<u8> {
    let mut e = Enc::default();
    e.0.extend_from_slice(MAGIC);
    e.text("stored");
    e.text(id);
    e.len(traces.len());
    for t in traces {
        e.reads(&t.reads);
        e.text(&t.encoded);
    }
    e.0
}

fn decode_stored(b: &[u8], id: &str) -> Option<Vec<StoredTrace>> {
    let mut d = Dec { b, at: 0 };
    if d.take(8)? != MAGIC || d.text()? != "stored" || d.text()? != id {
        return None;
    }
    let n = d.len()?;
    let mut out = Vec::new();
    for _ in 0..n {
        out.push(StoredTrace {
            reads: d.reads()?,
            encoded: d.text()?,
        });
    }
    (d.at == b.len()).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trace() -> Trace {
        Trace {
            reads: vec![
                Read {
                    id: "plan".into(),
                    print: Some([1; 32]),
                },
                Read {
                    id: "kept:x".into(),
                    print: None,
                },
            ],
            yields: Yield {
                lines: vec!["a line".into()],
                findings: vec![Diagnostic::new(
                    crate::compiler::light::DW_DARK_UNMITIGATED,
                    "world",
                    "/a",
                    "m",
                )],
                late: Vec::new(),
                files: vec![
                    FileOp::Put("validation/a.json".into(), b"{}\n".to_vec()),
                    FileOp::Remove("validation/b.json".into()),
                ],
                kept: vec![KeptRecord {
                    id: "kept:y".into(),
                    print: [2; 32],
                    encoded: "(1)".into(),
                }],
                judged: vec![("DW0210".into(), 7)],
                examined: vec!["examined 3 thing(s)".into()],
            },
        }
    }

    #[test]
    fn a_trace_reads_back_as_written_and_a_damaged_one_as_absent() {
        let ts = vec![trace(), trace()];
        let b = encode_traces("c", &ts);
        assert_eq!(decode_traces(&b, "c"), Some(ts));
        assert_eq!(decode_traces(&b, "other"), None);
        assert_eq!(decode_traces(&b[..b.len() - 1], "c"), None);
        let mut longer = b.clone();
        longer.push(0);
        assert_eq!(decode_traces(&longer, "c"), None);
        let ds = vec![DemandTrace {
            reads: trace().reads,
            print: [3; 32],
        }];
        assert_eq!(decode_demands(&encode_demands("d", &ds), "d"), Some(ds));
        let ss = vec![StoredTrace {
            reads: trace().reads,
            encoded: "{\"a\":1}".into(),
        }];
        let b = encode_stored("s", &ss);
        assert_eq!(decode_stored(&b, "s"), Some(ss));
        assert_eq!(decode_stored(&b, "t"), None);
        assert_eq!(decode_stored(&b[..b.len() - 1], "s"), None);
    }

    #[test]
    fn a_store_keeps_what_it_is_handed_and_a_cold_one_reads_none() {
        let dir = std::env::temp_dir().join(format!("dw-proof-store-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let s = Store::new(dir.clone(), [9; 32], false);
        s.put("c", 0, trace());
        s.put("c", 1, trace());
        let again = Store::new(dir.clone(), [9; 32], false);
        assert_eq!(again.trace("c", 1), Some(trace()));
        assert_eq!(again.trace("c", 2), None);
        assert_eq!(Store::new(dir.clone(), [9; 32], true).trace("c", 0), None);
        // Another engine reads none of it, and its first write reclaims it.
        let other = Store::new(dir.clone(), [8; 32], false);
        assert_eq!(other.trace("c", 0), None);
        other.put("d", 0, trace());
        assert_eq!(Store::new(dir.clone(), [9; 32], false).trace("c", 0), None);
        // A stored derivation (spec-0152 §4): kept, read back; a cold store
        // reads none, and what it keeps overwrites what was there.
        let stored = |encoded: &str| StoredTrace {
            reads: trace().reads,
            encoded: encoded.to_string(),
        };
        let s = Store::new(dir.clone(), [9; 32], false);
        s.put_stored("v", stored("1"));
        s.put_stored("v", stored("2"));
        let warm = Store::new(dir.clone(), [9; 32], false);
        assert_eq!(warm.stored_traces("v"), vec![stored("2"), stored("1")]);
        let cold = Store::new(dir.clone(), [9; 32], true);
        assert_eq!(cold.stored_traces("v"), vec![]);
        cold.put_stored("v", stored("3"));
        assert_eq!(
            Store::new(dir.clone(), [9; 32], false).stored_traces("v"),
            vec![stored("3")]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
