//! **The checks over the finished tree, and what each reads** (spec-0144 §2).
//!
//! After [`crate::compiler::authored::content::ship`] the finished tree holds
//! two kinds of file: the ones the emitter wrote, and the ones a campaign's
//! `content/` shipped. Every check that reads the finished tree is a row of
//! [`CHECKS`], and its [`Kind`] says what it proves and so what it reads:
//!
//! - [`Kind::Emission`]: an invariant of the engine's own emission (a selector
//!   shape the emitter promises, an observer contract, a naming convention of
//!   emitted files). It reads emitted files only: [`over`] withholds every
//!   authored file from the tree while it runs.
//! - [`Kind::Game`]: a property any function can have that the running game or
//!   a proof rests on. It reads every file, and a refusal of an authored file
//!   is the author's, at the authored `file:line` ([`Authored::file`]).
//! - [`Kind::Answered`]: as [`Kind::Game`], but a code of spec-0144 judges the
//!   property on authored lines before the tree is finished. Authored files are
//!   part of the tree it resolves against and never its subjects
//!   ([`Check::judges`]).
//!
//! Which files are authored is read off the content ledger `ship` writes
//! ([`crate::compiler::authored::content::LEDGER`], `rows[].ships_at`): the one
//! record of the fact, so no check keeps a test of its own.

use std::collections::BTreeMap;

use crate::compiler::authored::content::LEDGER;
use crate::compiler::emit::BuildOutput;

/// What a check over the finished tree proves, which decides what it reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Kind {
    /// An invariant of the engine's own emission: emitted files only.
    Emission,
    /// A property of any function the game or a proof rests on: every file,
    /// an authored refusal worded as the author's.
    Game,
    /// A property of any function that the named spec-0144 code judges on
    /// authored lines first: authored files are resolved against, never judged.
    Answered(&'static str),
}

impl Kind {
    /// The word the reference table and the binding line use.
    pub fn word(self) -> &'static str {
        match self {
            Kind::Emission => "emission",
            Kind::Game => "game",
            Kind::Answered(_) => "game, answered",
        }
    }
}

/// A check that reads the finished tree.
#[derive(Debug)]
pub struct Check {
    /// What it is called in the reference table.
    pub name: &'static str,
    /// The codes it refuses with, or the word for a check with none.
    pub codes: &'static str,
    /// What it proves.
    pub kind: Kind,
    /// Why it is of its kind, in one line.
    pub why: &'static str,
}

impl Check {
    /// Whether this check judges the file at `path`: an emission check never
    /// reads an authored file, and an answered check reads one only to
    /// resolve against it.
    pub fn judges(&self, authored: &Authored, path: &str) -> bool {
        match self.kind {
            Kind::Game => true,
            Kind::Emission | Kind::Answered(_) => authored.file(path).is_none(),
        }
    }
}

/// Every shipped command line parses in the pinned command tree.
pub const COMMAND_TREE: Check = Check {
    name: "command tree",
    codes: "a command error",
    kind: Kind::Answered("DW1147"),
    why: "a line that does not parse stops a function; `DW1147` refuses an authored line through the same walk before the tree is finished",
};

/// One tick's command chain stays under the game's limit.
pub const CHAIN: Check = Check {
    name: "command chain",
    codes: "DW0984",
    kind: Kind::Game,
    why: "a chain past the limit, or a call cycle, stops any function part-way, whoever wrote it, and no spec-0144 code measures a chain",
};

/// No box-narrowed entity selector reaches an engine fixture.
pub const FIXTURES: Check = Check {
    name: "fixture class",
    codes: "DW0545",
    kind: Kind::Emission,
    why: "the class tags are the emitter's vocabulary for what it summons; an authored line summons only bodies the content makes and writes only those (`DW1150` otherwise), so its box selectors reach no fixture",
};

/// A click box wins the pick.
pub const CLICK_BOXES: Check = Check {
    name: "click box",
    codes: "DW1013",
    kind: Kind::Emission,
    why: "it judges the click boxes the emitter places at a pressable's cell; a body an authored `make` puts in front of a click is not asked by this check (a recorded gap of spec-0148 round 6: the body table states no column for a hitbox that takes a click)",
};

/// The party is seen in its own cutscenes.
pub const STAND_INS: Check = Check {
    name: "stand-in",
    codes: "DW0971",
    kind: Kind::Emission,
    why: "it holds the emitted cutscene bracket to the cutscene's declaration",
};

/// A watcher is out of play everywhere.
pub const OBSERVER: Check = Check {
    name: "observer census",
    codes: "DW0926",
    kind: Kind::Emission,
    why: "the observation tag is the engine's contract with its own machinery; whether an authored rule reads a watcher is the author's design",
};

/// The party is every member, present or not.
pub const ABSENT: Check = Check {
    name: "absent census",
    codes: "DW1126, DW1127",
    kind: Kind::Emission,
    why: "it names the emitter's sites that serve an absent member or pick one player; what an authored function writes onto the players present, or whom it picks, is the author's design",
};

/// Every call names a function the tree ships.
pub const INTEGRITY: Check = Check {
    name: "call graph",
    codes: "DW0497",
    kind: Kind::Answered("DW1148"),
    why: "a call to nothing never happens, whoever wrote it; `DW1148` refuses an authored call to a function the campaign does not ship, and an emitted call may name an authored function",
};

/// A PackTest template owns every gate it drives through.
pub const BATCH_STATE: Check = Check {
    name: "batch-state ownership",
    codes: "DW0807",
    kind: Kind::Emission,
    why: "it judges the emitted PackTest templates; `content/` ships into the delve's datapack only",
};

/// Every per-object body is watched, and every claim discharged.
pub const WATCH: Check = Check {
    name: "watch ledger and claims",
    codes: "DW0810, DW0811",
    kind: Kind::Emission,
    why: "it judges the emitted PackTest suite against the emitters' claims",
};

/// No comparison reads a score entry the pack never creates.
pub const SEEDING: Check = Check {
    name: "score seeding",
    codes: "DW0495",
    kind: Kind::Game,
    why: "a read of an entry nothing creates is false to every question, whoever wrote it, and no spec-0144 code judges it",
};

/// A mock runs the engine's own bundle function.
pub const MOCK_TARGET: Check = Check {
    name: "branch mock target",
    codes: "an internal invariant",
    kind: Kind::Emission,
    why: "a mock stands for the act bundle the emitter writes; an authored function of the same name is not that bundle",
};

/// No authored player-visible string ships outside a text component.
pub const UNTRANSLATED: Check = Check {
    name: "untranslated literal",
    codes: "DW0185",
    kind: Kind::Emission,
    why: "the translation tag marks a string the emitter owes a text component; authored content is written as the game writes it",
};

/// The quota the delve's own sources need.
pub const QUOTA: Check = Check {
    name: "declared quota",
    codes: "none (a writer)",
    kind: Kind::Game,
    why: "an authored source runs under the quota the delve's `load` declares, so its chain is measured with the rest",
};

/// **Every check that reads the finished tree**, in the order the build runs
/// them. A check over the finished tree that is not a row here does not run
/// through [`over`].
pub const CHECKS: &[&Check] = &[
    &QUOTA,
    &COMMAND_TREE,
    &CHAIN,
    &FIXTURES,
    &CLICK_BOXES,
    &STAND_INS,
    &OBSERVER,
    &ABSENT,
    &INTEGRITY,
    &BATCH_STATE,
    &WATCH,
    &SEEDING,
    &MOCK_TARGET,
    &UNTRANSLATED,
];

/// **The files of the finished tree a campaign's `content/` shipped**: path
/// in the tree to the campaign-relative file it was read at.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Authored {
    files: BTreeMap<String, String>,
}

impl Authored {
    /// Read off the content ledger in `out`; a tree with none holds no
    /// authored file.
    pub fn of(out: &BuildOutput) -> Authored {
        let rows = out
            .get(LEDGER)
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(b).ok())
            .and_then(|v| v["rows"].as_array().cloned())
            .unwrap_or_default();
        Authored {
            files: rows
                .iter()
                .filter_map(|r| Some((r["ships_at"].as_str()?, r["file"].as_str()?)))
                .map(|(a, f)| (a.to_string(), f.to_string()))
                .collect(),
        }
    }

    /// The campaign-relative file the tree's `path` was shipped from, or
    /// `None` for an emitted file.
    pub fn file(&self, path: &str) -> Option<&str> {
        self.files.get(path).map(String::as_str)
    }

    /// The function `ns:name` a campaign's `content/` shipped, as its path in
    /// the tree and its authored file, or `None` for an emitted one.
    pub fn function(&self, id: &str) -> Option<(&str, &str)> {
        let (ns, name) = id.split_once(':')?;
        self.files
            .get_key_value(&format!("datapack/data/{ns}/function/{name}.mcfunction"))
            .map(|(p, f)| (p.as_str(), f.as_str()))
    }

    /// How many authored files the tree holds.
    pub fn len(&self) -> usize {
        self.files.len()
    }

    /// Whether the tree holds no authored file.
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }
}

/// **Run `f`, one check, over the tree its kind reads**: an emission check
/// runs with every authored file withheld and put back after, whatever it
/// returns; any other check runs over the whole tree.
pub fn over<T>(
    check: &Check,
    out: &mut BuildOutput,
    authored: &Authored,
    f: impl FnOnce(&BuildOutput) -> T,
) -> T {
    if check.kind != Kind::Emission || authored.is_empty() {
        return f(out);
    }
    let withheld: Vec<(String, Vec<u8>)> = authored
        .files
        .keys()
        .filter_map(|p| out.remove_entry(p))
        .collect();
    let r = f(out);
    out.extend(withheld);
    r
}

/// The binding line the build prints: how many authored files the tree holds
/// and what each kind of check read of them.
pub fn binding(authored: &Authored) -> String {
    let of = |want: fn(Kind) -> bool| {
        CHECKS
            .iter()
            .filter(|c| want(c.kind))
            .map(|c| c.name)
            .collect::<Vec<_>>()
            .join(", ")
    };
    format!(
        "finished-tree binding: {} authored file(s); withheld from the emission checks ({}); \
         read by the game checks ({}); resolved against, not judged, by the answered checks ({})",
        authored.len(),
        of(|k| k == Kind::Emission),
        of(|k| k == Kind::Game),
        CHECKS
            .iter()
            .filter_map(|c| match c.kind {
                Kind::Answered(by) => Some(format!("{}, judged by {by}", c.name)),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("; ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree_with_ledger(authored: &[(&str, &str)]) -> BuildOutput {
        let rows: Vec<serde_json::Value> = authored
            .iter()
            .map(|(at, file)| serde_json::json!({ "file": file, "ships_at": at }))
            .collect();
        let mut out = BuildOutput::new();
        out.insert(
            LEDGER.to_string(),
            serde_json::to_vec(&serde_json::json!({ "rows": rows })).unwrap(),
        );
        out
    }

    #[test]
    fn the_ledger_is_the_record_of_what_is_authored() {
        let out = tree_with_ledger(&[(
            "datapack/data/ns/function/mine.mcfunction",
            "content/function/mine.mcfunction",
        )]);
        let a = Authored::of(&out);
        assert_eq!(a.len(), 1);
        assert_eq!(
            a.function("ns:mine"),
            Some((
                "datapack/data/ns/function/mine.mcfunction",
                "content/function/mine.mcfunction"
            ))
        );
        assert_eq!(a.function("ns:tick"), None);
        assert!(Authored::of(&BuildOutput::new()).is_empty());
    }

    /// An emission check never sees an authored file, the tree is whole again
    /// after it, and a game check sees every file.
    #[test]
    fn an_emission_check_runs_with_the_authored_files_withheld() {
        let mine = "datapack/data/ns/function/mine.mcfunction";
        let tick = "datapack/data/ns/function/tick.mcfunction";
        let mut out = tree_with_ledger(&[(mine, "content/function/mine.mcfunction")]);
        out.insert(mine.to_string(), b"say mine\n".to_vec());
        out.insert(tick.to_string(), b"say tick\n".to_vec());
        let before = out.clone();
        let a = Authored::of(&out);
        let seen = over(&OBSERVER, &mut out, &a, |t| {
            (t.contains_key(mine), t.contains_key(tick))
        });
        assert_eq!(seen, (false, true));
        assert_eq!(out, before, "the tree is whole after the check");
        let seen = over(&CHAIN, &mut out, &a, |t| t.contains_key(mine));
        assert!(seen);
        assert!(!INTEGRITY.judges(&a, mine) && INTEGRITY.judges(&a, tick));
        assert!(CHAIN.judges(&a, mine));
    }

    /// Every check over the finished tree is a row of the reference table
    /// with its codes and its kind, and no row names a check that is not one.
    #[test]
    fn the_reference_table_states_every_check_and_its_kind() {
        let doc = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../docs/reference/compiler.md"),
        )
        .unwrap();
        let start = doc
            .find("<!-- finished-tree checks -->")
            .expect("compiler.md marks the finished-tree table");
        let rows: Vec<&str> = doc[start..]
            .lines()
            .skip_while(|l| !l.starts_with("| Check"))
            .skip(2)
            .take_while(|l| l.starts_with('|'))
            .collect();
        assert_eq!(rows.len(), CHECKS.len(), "{rows:#?}");
        for (row, c) in rows.iter().zip(CHECKS) {
            let cells: Vec<&str> = row.split('|').map(str::trim).collect();
            assert_eq!(cells[1], c.name, "{row}");
            assert_eq!(cells[2], c.codes, "{row}");
            let kind = match c.kind {
                Kind::Answered(by) => format!("{}: {by}", c.kind.word()),
                k => k.word().to_string(),
            };
            assert_eq!(cells[3], kind, "{row}");
            assert_eq!(cells[4], c.why, "{row}");
        }
    }
}
