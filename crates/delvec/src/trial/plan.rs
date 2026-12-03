//! **The build's side of a trial, read and checked before anything runs**
//! (spec-0149 §8, `DW1178`'s tree arms): `validation/trial-plan.json`, every
//! trial pack it names, and `validation/plays.json`. A tree whose packs do not
//! hash to the plan, whose plan and record disagree, or whose plan names an
//! instrument that is not this engine's is refused before a server starts.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use crate::compiler::trial::{INSTRUMENT, Instrument, pack};

/// One trial of the plan, with the members the command reads.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Trial {
    /// `play/<kebab>`.
    pub play: String,
    /// `<kebab>`: the pack's directory under `trials/`.
    pub kebab: String,
    /// The premise's hash.
    pub premise: String,
    /// The key a verdict of it is kept against.
    pub key: String,
    /// The pack's `trial_sha256`.
    pub trial_sha256: String,
    /// The test's id.
    pub test: String,
    /// The plan's row, whole.
    pub row: Value,
}

impl Trial {
    /// The line table.
    pub fn lines(&self) -> &[Value] {
        self.row["lines"].as_array().map_or(&[], Vec::as_slice)
    }

    /// Step `j` as the document writes it, `steps/<j>: <says>`.
    pub fn step_says(&self, j: usize) -> String {
        let says = self.row["steps"][j]["says"]
            .as_str()
            .or_else(|| self.row["steps"][j]["do"].as_str())
            .unwrap_or("?");
        format!("steps/{j}: {says}")
    }
}

/// The build's records, read and checked.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Tree {
    /// `validation/plays.json`.
    pub plays: Value,
    /// `validation/trial-plan.json`.
    pub plan: Value,
    /// Every trial, in the plan's order.
    pub trials: Vec<Trial>,
    /// The SHA-256 of `manifest.json`.
    pub manifest_sha256: String,
}

impl Tree {
    /// The plan's key of every play, for the ledger's write.
    pub fn keys(&self) -> BTreeMap<String, String> {
        self.trials
            .iter()
            .map(|t| (t.play.clone(), t.key.clone()))
            .collect()
    }

    /// The trial of `play`.
    pub fn trial(&self, play: &str) -> Option<&Trial> {
        self.trials.iter().find(|t| t.play == play)
    }
}

fn read_json(build: &Path, rel: &str) -> Result<(Vec<u8>, Value), String> {
    let p = build.join(rel);
    let bytes = std::fs::read(&p).map_err(|e| format!("{rel} cannot be read ({e})"))?;
    let v = serde_json::from_slice(&bytes).map_err(|e| format!("{rel} is not JSON ({e})"))?;
    Ok((bytes, v))
}

/// Every file of the pack under `<build>/trials/<kebab>/`, by its path in the
/// build tree.
fn pack_files(build: &Path, kebab: &str) -> std::io::Result<BTreeMap<String, Vec<u8>>> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) -> std::io::Result<()> {
        for e in std::fs::read_dir(dir)? {
            let p = e?.path();
            if p.is_dir() {
                walk(base, &p, out)?;
            } else {
                let rel = p
                    .strip_prefix(base)
                    .expect("a walked path is under its base")
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, std::fs::read(&p)?);
            }
        }
        Ok(())
    }
    let mut out = BTreeMap::new();
    walk(build, &build.join(pack::TRIALS).join(kebab), &mut out)?;
    Ok(out)
}

/// **Read and check a build's trials** (`DW1178`, the tree's arms): every
/// reason the tree is refused, or the tree.
///
/// # Errors
///
/// Each reason, in words, naming the file and the play.
pub fn read(build: &Path) -> Result<Tree, Vec<String>> {
    let mut why = Vec::new();
    let (manifest, _) = read_json(build, "manifest.json").map_err(|e| vec![e])?;
    let (_, plays) =
        read_json(build, crate::compiler::play::record::LEDGER).map_err(|e| vec![e])?;
    let (_, plan) = read_json(build, pack::PLAN).map_err(|e| {
        vec![format!(
            "{e}: the build holds no trial plan, so it was written by an engine that writes no \
             trial; rebuild with this one"
        )]
    })?;
    if plan["instrument"] != INSTRUMENT.to_json() {
        why.push(format!(
            "{} names the instrument {}, and this engine's is {}: the build was written by \
             another engine, so its keys are not this engine's; rebuild with this one",
            pack::PLAN,
            plan["instrument"],
            INSTRUMENT.to_json()
        ));
    }
    let instrument: Option<Instrument> =
        (plan["instrument"] == INSTRUMENT.to_json()).then_some(INSTRUMENT);
    let rows = plan["trials"].as_array().cloned().unwrap_or_default();
    if plan["stated"] != plays["stated"] {
        why.push(format!(
            "{} states {} play(s) and {} states {}",
            pack::PLAN,
            plan["stated"],
            crate::compiler::play::record::LEDGER,
            plays["stated"]
        ));
    }
    let record: BTreeMap<&str, &str> = plays["plays"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| Some((r["id"].as_str()?, r["premise"].as_str()?)))
        .collect();
    let mut trials = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        let s = |k: &str| r[k].as_str().map(str::to_string);
        let (Some(play), Some(premise), Some(key), Some(tsha), Some(test), Some(packdir)) = (
            s("play"),
            s("premise"),
            s("key"),
            s("trial_sha256"),
            s("test"),
            s("pack"),
        ) else {
            why.push(format!("row {i} of {} is not a trial's row", pack::PLAN));
            continue;
        };
        if !super::self_hash_holds(r) {
            why.push(format!(
                "the row of `{play}` in {} does not hash to its own `sha256`",
                pack::PLAN
            ));
        }
        let kebab = pack::kebab(&play).to_string();
        if packdir != format!("{}/{kebab}", pack::TRIALS) {
            why.push(format!("the row of `{play}` names the pack `{packdir}`"));
            continue;
        }
        match record.get(play.as_str()) {
            Some(p) if *p == premise => {}
            Some(p) => why.push(format!(
                "`{play}`: {} names the premise {premise} and {} names {p}",
                pack::PLAN,
                crate::compiler::play::record::LEDGER
            )),
            None => why.push(format!(
                "`{play}` has a trial in {} and no row in {}",
                pack::PLAN,
                crate::compiler::play::record::LEDGER
            )),
        }
        match pack_files(build, &kebab) {
            Ok(files) => {
                let got = pack::trial_sha256(&files);
                if got != tsha {
                    why.push(format!(
                        "the files of {packdir} hash to {got}, and the plan's `trial_sha256` for \
                         `{play}` is {tsha}: the pack is not the one the build wrote"
                    ));
                } else if let Some(ins) = &instrument {
                    let k = pack::key(&premise, &got, ins);
                    if k != key {
                        why.push(format!(
                            "the plan's key for `{play}` is {key}, and its premise, its pack and \
                             the instrument key to {k}"
                        ));
                    }
                }
            }
            Err(e) => why.push(format!(
                "the pack {packdir} of `{play}` cannot be read ({e})"
            )),
        }
        trials.push(Trial {
            play,
            kebab,
            premise,
            key,
            trial_sha256: tsha,
            test,
            row: r.clone(),
        });
    }
    for play in record.keys() {
        if !trials.iter().any(|t| t.play == *play) {
            why.push(format!(
                "`{play}` is stated in {} and has no trial in {}",
                crate::compiler::play::record::LEDGER,
                pack::PLAN
            ));
        }
    }
    if !why.is_empty() {
        return Err(why);
    }
    Ok(Tree {
        plays,
        plan,
        trials,
        manifest_sha256: super::sha256(&manifest),
    })
}
