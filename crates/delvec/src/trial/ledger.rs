//! **The campaign's trial ledger** (spec-0149 §8): `<campaign>/.out/trial-
//! ledger.json`, one row a play — the verdict of its last judged run — each
//! row carrying the key it is a verdict of, what the run observed and the
//! SHA-256 of its own canonical form. It is not a build output, it is never
//! committed, and no byte of a build tree depends on it.
//!
//! A row whose own hash does not hold is no row: it is not read, and the
//! next write drops it. A ledger that cannot be read is read as empty, and
//! says so.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::{LEDGER, canonical_sha, self_hash_holds};

/// The ledger as read.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Ledger {
    /// Every row whose own hash holds, by play.
    rows: BTreeMap<String, Value>,
    /// Rows read whose own hash does not hold, or that name no play.
    dropped: usize,
    /// Why the file could not be read, when it could not.
    unreadable: Option<String>,
    /// The SHA-256 of the file's bytes, when there was a file.
    sha256: Option<String>,
}

impl Ledger {
    /// The ledger path of a campaign.
    pub fn path(campaign_dir: &Path) -> PathBuf {
        campaign_dir.join(LEDGER)
    }

    /// Read a campaign's ledger. An absent file is an empty ledger; an
    /// unreadable one is read as empty and says why ([`Ledger::unreadable`]).
    pub fn read(campaign_dir: &Path) -> Ledger {
        let path = Self::path(campaign_dir);
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ledger::default(),
            Err(e) => {
                return Ledger {
                    unreadable: Some(format!("{}: {e}", path.display())),
                    ..Ledger::default()
                };
            }
        };
        Self::parse(&bytes)
    }

    /// Read a ledger from its bytes.
    pub fn parse(bytes: &[u8]) -> Ledger {
        let sha256 = Some(super::sha256(bytes));
        let doc: Value = match serde_json::from_slice(bytes) {
            Ok(v) => v,
            Err(e) => {
                return Ledger {
                    unreadable: Some(format!("not JSON ({e})")),
                    sha256,
                    ..Ledger::default()
                };
            }
        };
        let Some(list) = doc["rows"].as_array() else {
            return Ledger {
                unreadable: Some("no `rows` list".to_string()),
                sha256,
                ..Ledger::default()
            };
        };
        let mut rows = BTreeMap::new();
        let mut dropped = 0;
        for r in list {
            match r["play"].as_str() {
                Some(play) if self_hash_holds(r) && !rows.contains_key(play) => {
                    rows.insert(play.to_string(), r.clone());
                }
                _ => dropped += 1,
            }
        }
        Ledger {
            rows,
            dropped,
            unreadable: None,
            sha256,
        }
    }

    /// The row for `play` whose own hash holds.
    pub fn row(&self, play: &str) -> Option<&Value> {
        self.rows.get(play)
    }

    /// Rows read and not kept: their own hash does not hold, they name no
    /// play, or a play twice.
    pub fn dropped(&self) -> usize {
        self.dropped
    }

    /// Why the ledger could not be read, when it could not.
    pub fn unreadable(&self) -> Option<&str> {
        self.unreadable.as_deref()
    }

    /// The SHA-256 of the file read, `None` when there was none.
    pub fn sha256(&self) -> Option<&str> {
        self.sha256.as_deref()
    }

    /// **Write the ledger after a run**: every row kept whose key is the
    /// plan's for its play (`current`), with `new` rows replacing a play's
    /// row; every other row is stale and dropped. Written whole to a new file
    /// and moved into place.
    ///
    /// # Errors
    ///
    /// The file could not be written.
    pub fn write(
        &self,
        campaign_dir: &Path,
        current: &BTreeMap<String, String>,
        new: Vec<Value>,
    ) -> std::io::Result<usize> {
        let mut rows: BTreeMap<String, Value> = self
            .rows
            .iter()
            .filter(|(play, r)| current.get(*play).map(String::as_str) == r["key"].as_str())
            .map(|(p, r)| (p.clone(), r.clone()))
            .collect();
        for r in new {
            if let Some(play) = r["play"].as_str() {
                rows.insert(play.to_string(), r);
            }
        }
        let n = rows.len();
        let doc = json!({ "rows": rows.into_values().collect::<Vec<_>>() });
        let text =
            delvewright_dsl::canonical::to_canonical_string(&doc).expect("a JSON value serializes");
        let path = Self::path(campaign_dir);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension(format!("json.new-{}", std::process::id()));
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, &path)?;
        Ok(n)
    }
}

/// **One row**, sealed with the SHA-256 of its own canonical form. `fields`
/// holds every member but `sha256`.
pub fn seal(mut fields: Value) -> Value {
    if let Some(o) = fields.as_object_mut() {
        o.remove("sha256");
    }
    let sha = canonical_sha(&fields);
    fields["sha256"] = json!(sha);
    fields
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_whose_hash_does_not_hold_is_no_row() {
        let good = seal(json!({"play": "play/a", "key": "k", "verdict": "green"}));
        let mut bad = seal(json!({"play": "play/b", "key": "k", "verdict": "green"}));
        bad["verdict"] = json!("red");
        let doc = json!({"rows": [good, bad]});
        let l = Ledger::parse(serde_json::to_string(&doc).unwrap().as_bytes());
        assert!(l.row("play/a").is_some());
        assert!(l.row("play/b").is_none());
        assert_eq!(l.dropped(), 1);
        assert!(l.unreadable().is_none());
    }

    #[test]
    fn an_unreadable_ledger_is_read_as_empty_and_says_so() {
        let l = Ledger::parse(b"{ not json");
        assert!(l.unreadable().is_some());
        assert!(l.row("play/a").is_none());
        let l = Ledger::parse(b"{\"rows\": 3}");
        assert_eq!(l.unreadable(), Some("no `rows` list"));
    }
}
