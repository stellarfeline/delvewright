//! **A trial holds a play to its content** (spec-0149): the table of what
//! performs each step kind on the pinned game, the refusal of a step no
//! trial can perform (`DW1164`), the instrument a trial runs on, and the
//! generator of one trial pack per play with the build's
//! `validation/trial-plan.json` ([`pack`]).
//!
//! A trial is one run of one play by one PackTest test body on a server of
//! its own. `delvec build` writes the packs and the plan and starts no
//! process; running them is `delvec trial`'s. The verdict codes `DW1168`,
//! `DW1169`, `DW1170`, `DW1177` and `DW1178` are declared here because the
//! plan's line table maps each line of a generated test that can fail to one
//! of them; the reader that turns a run's log into a verdict reads that table
//! and no second copy of it.
//!
//! Determinism (ADR-0006): every walk is over declaration order, path order
//! or cell order; every map is a `BTreeMap`.

use delvewright_dsl::{Campaign, Diagnostic, DwCode, ExitTier, PlayStep, StepKind};

pub mod pack;

delvewright_dsl::dw_code! {
    /// `DW1164` (spec-0149 §4, §13): a performed step no trial can perform —
    /// a `use-item` held `for` ticks (no command releases a held use), or a
    /// `jump` between a `mount` and its `dismount` (the test body's jump is
    /// its own, never the vehicle's).
    pub const DW_TRIAL_UNPERFORMABLE: DwCode = DwCode::new("DW1164", ExitTier::Build, Kind::Validity);
}

delvewright_dsl::dw_code! {
    /// `DW1168` (spec-0149 §13): the play did not do on the pinned game what
    /// it states — `then` or a stated `yields` not held in its window, a
    /// stack in no slot, a `mount` that did not seat the body or a `dismount`
    /// that did not unseat it, or the body died.
    pub const DW_TRIAL_OUTCOME: DwCode = DwCode::new("DW1168", ExitTier::Analysis, Kind::Claim(Claim::Declared));
}

delvewright_dsl::dw_code! {
    /// `DW1169` (spec-0149 §13): a watched cell changed that no input sets
    /// and no write of the engine reaches.
    pub const DW_TRIAL_WATCH: DwCode = DwCode::new("DW1169", ExitTier::Analysis, Kind::Claim(Claim::Declared));
}

delvewright_dsl::dw_code! {
    /// `DW1170` (spec-0149 §13): the `then` condition held before the first
    /// step.
    pub const DW_TRIAL_ALREADY: DwCode = DwCode::new("DW1170", ExitTier::Analysis, Kind::Claim(Claim::Declared));
}

delvewright_dsl::dw_code! {
    /// `DW1177` (spec-0149 §13): the state the build proved was not
    /// established on the server — a `given` term, a `stands` cell, an item,
    /// the body's mode, an act's target, or a cell that changes with no input
    /// where the play stands.
    pub const DW_TRIAL_UNESTABLISHED: DwCode = DwCode::new("DW1177", ExitTier::Build, Kind::Engine);
}

delvewright_dsl::dw_code! {
    /// `DW1178` (spec-0149 §13): the trial did not run as planned — the
    /// delve did not load in the test's time, a pack's files do not hash to
    /// the plan, the plan and `validation/plays.json` disagree, the instrument
    /// observed is not the plan's, the server refused a resource, or the run
    /// ended with no verdict.
    pub const DW_TRIAL_UNRUN: DwCode = DwCode::new("DW1178", ExitTier::Build, Kind::Engine);
}

/// The stage a play lives in.
const STAGE: &str = "quests";

/// **The instrument a trial runs on** (spec-0149 §2, §8): the pinned game
/// and the pinned tooling, by content. Held to `versions.toml` by a test and
/// by `validation/check-versions.sh`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Instrument {
    /// `[minecraft] version`.
    pub minecraft: &'static str,
    /// `[minecraft] server_jar_sha256`.
    pub server_jar_sha256: &'static str,
    /// `[images.toolserver] digest`.
    pub toolserver_image: &'static str,
    /// `[packtest] version`.
    pub packtest: &'static str,
}

/// The one instrument table.
pub const INSTRUMENT: Instrument = Instrument {
    minecraft: "1.21.11",
    server_jar_sha256: "f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726",
    toolserver_image: "sha256:31ed5d5a5c50158470bfee8c7197a75e6f586a25c950bf25b69b533f88e0ba0b",
    packtest: "2.4.0",
};

impl Instrument {
    /// The plan's `instrument` object.
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "minecraft": self.minecraft,
            "server_jar_sha256": self.server_jar_sha256,
            "toolserver_image": self.toolserver_image,
            "packtest": self.packtest,
        })
    }
}

/// **How one step is made on the pinned server** (spec-0149 §4): a
/// performed step by the command form its kind takes, a granted one by the
/// result it applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
pub enum Form {
    /// `go` on foot: a teleport of the body to the stance.
    Teleport,
    /// `go` mounted: a teleport of the vehicle, which carries its rider.
    TeleportVehicle,
    /// `look`: the body turned to the target.
    Rotate,
    /// `hold`: the stack moved into the selected hotbar slot.
    Hold,
    /// `use-item`: `dummy … use item`.
    UseItem,
    /// `use-block`: `dummy … use block <point> <face>`.
    UseBlock,
    /// `use-body`: `dummy … use entity`.
    UseEntity,
    /// `strike-body`: `dummy … attack`.
    Attack,
    /// `mount`: `dummy … use entity` on the vehicle.
    Mount,
    /// `dismount`: `dummy … sneak true`, a tick, `sneak false`.
    Dismount,
    /// `sneak`: `dummy … sneak <held>`.
    Sneak,
    /// `jump` on foot: `dummy … jump`.
    Jump,
    /// `drop`: `dummy … drop [all]`.
    Drop,
    /// `wait`: `await delay`.
    Wait,
    /// `answer`: the `/trigger` a click on the answer runs, as the body, once
    /// the question is open.
    Answer,
    /// A granted `go`: the same teleport, no input judged.
    GrantedGo,
    /// A granted act: no input; its `yields` handed by `give`.
    GrantedAct,
}

impl Form {
    /// Whether the step is performed (an input the game is asked to take)
    /// rather than granted.
    pub fn performed(self) -> bool {
        !matches!(self, Form::GrantedGo | Form::GrantedAct)
    }

    /// The command form, as the plan's `by` names it.
    pub fn by(self) -> &'static str {
        match self {
            Form::Teleport | Form::GrantedGo => "tp",
            Form::TeleportVehicle => "execute on vehicle run tp",
            Form::Rotate => "rotate facing",
            Form::Hold => "item replace from",
            Form::UseItem => "dummy use item",
            Form::UseBlock => "dummy use block",
            Form::UseEntity => "dummy use entity",
            Form::Attack => "dummy attack",
            Form::Mount => "dummy use entity (mount)",
            Form::Dismount => "dummy sneak (dismount)",
            Form::Sneak => "dummy sneak",
            Form::Jump => "dummy jump",
            Form::Drop => "dummy drop",
            Form::Wait => "await delay",
            Form::Answer => "trigger",
            Form::GrantedAct => "give",
        }
    }

    /// Whether the form makes a `dummy` input whose take the test records.
    pub fn is_input(self) -> bool {
        matches!(
            self,
            Form::UseItem
                | Form::UseBlock
                | Form::UseEntity
                | Form::Attack
                | Form::Mount
                | Form::Dismount
                | Form::Sneak
                | Form::Jump
                | Form::Drop
                | Form::Answer
        )
    }
}

/// **Why no trial can perform a step** (spec-0149 §4): each an open
/// capability gap until an instrument can make the input.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unperformable {
    /// A performed `use-item` held `for` ticks: no command releases a held
    /// use (`DummyCommand` has no such subcommand).
    HeldUse,
    /// A `jump` between a `mount` and its `dismount`: `dummy … jump` is the
    /// body's own jump and refuses a body that is not on the ground.
    MountedJump,
}

impl Unperformable {
    /// The arm, as the diagnostic and the test name it.
    pub fn arm(self) -> &'static str {
        match self {
            Unperformable::HeldUse => "a `use-item` held `for` ticks",
            Unperformable::MountedJump => "a `jump` made in the saddle",
        }
    }

    /// Why, and what serves instead.
    fn why(self) -> &'static str {
        match self {
            Unperformable::HeldUse => {
                "a trial's test body has no command that releases a held use, so the input is \
                 one no trial can make. Grant the step (`\"granted\": true`, with the `yields` \
                 it leaves in the party's hands), have the content answer a use a trial can \
                 make (a use with no `for`), or rest the claim on a condition the engine derives"
            }
            Unperformable::MountedJump => {
                "a trial's test body jumps on its own legs and never makes the vehicle's jump, \
                 and a `jump` cannot be granted, so the input is one no trial can make. Have \
                 the content answer a jump on foot (a `dismount` first) or another input a \
                 trial can make, or rest the claim on a condition the engine derives"
            }
        }
    }
}

/// **The one answer to "how is this step made"** (spec-0149 §4): the step's
/// kind, whether it is made mounted, whether it states `for`, and whether it
/// is granted give exactly one of a form or the reason no trial can make it.
pub fn form(
    kind: StepKind,
    mounted: bool,
    held_for: bool,
    granted: bool,
) -> Result<Form, Unperformable> {
    if granted {
        return Ok(if kind == StepKind::Go {
            Form::GrantedGo
        } else {
            Form::GrantedAct
        });
    }
    Ok(match kind {
        StepKind::Go if mounted => Form::TeleportVehicle,
        StepKind::Go => Form::Teleport,
        StepKind::Look => Form::Rotate,
        StepKind::Hold => Form::Hold,
        StepKind::UseItem if held_for => return Err(Unperformable::HeldUse),
        StepKind::UseItem => Form::UseItem,
        StepKind::UseBlock => Form::UseBlock,
        StepKind::UseBody => Form::UseEntity,
        StepKind::StrikeBody => Form::Attack,
        StepKind::Mount => Form::Mount,
        StepKind::Dismount => Form::Dismount,
        StepKind::Sneak => Form::Sneak,
        StepKind::Jump if mounted => return Err(Unperformable::MountedJump),
        StepKind::Jump => Form::Jump,
        StepKind::Drop => Form::Drop,
        StepKind::Wait => Form::Wait,
        StepKind::Answer => Form::Answer,
    })
}

/// [`form`] of one step of a play, `mounted` the state the steps before it
/// leave the body in.
pub fn form_of(step: &PlayStep, mounted: bool) -> Result<Form, Unperformable> {
    form(step.kind, mounted, step.hold_for.is_some(), step.granted)
}

/// **Each step of a play with whether it is made mounted**: a step between
/// a `mount` and its `dismount` is made in the saddle; the `mount` itself is
/// made on foot and the `dismount` from the seat.
pub fn mounted_steps(steps: &[PlayStep]) -> Vec<bool> {
    let mut aboard = false;
    steps
        .iter()
        .map(|s| {
            let now = aboard;
            match s.kind {
                StepKind::Mount => aboard = true,
                StepKind::Dismount => aboard = false,
                _ => {}
            }
            now
        })
        .collect()
}

/// **A step no trial can perform is refused where it is written**
/// (`DW1164`, spec-0149 §4): at `/content/plays/<i>/steps/<j>`, at
/// `delvec validate`, for every performed step of every play.
pub fn check(c: &Campaign) -> Vec<Diagnostic> {
    let mut d = Vec::new();
    for (i, p) in c.quests.content.plays.iter().enumerate() {
        let mounted = mounted_steps(&p.steps);
        for (j, s) in p.steps.iter().enumerate() {
            let Err(why) = form_of(s, mounted[j]) else {
                continue;
            };
            d.push(Diagnostic::new(
                DW_TRIAL_UNPERFORMABLE,
                STAGE,
                format!("/content/plays/{i}/steps/{j}"),
                format!(
                    "step {j} of play `{}` is {}: {}. A premise no trial can hold is never \
                     staged",
                    p.id,
                    why.arm(),
                    why.why()
                ),
            ));
        }
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Criterion 2: every kind, on foot and mounted, and `use-item` with and
    /// without `for`, has exactly one answer — a form or `DW1164`.
    #[test]
    fn every_kind_has_one_answer() {
        let mut cases = 0;
        let mut performed = 0;
        let mut refused = Vec::new();
        for kind in StepKind::ALL {
            for mounted in [false, true] {
                let fors: &[bool] = if kind == StepKind::UseItem {
                    &[false, true]
                } else {
                    &[false]
                };
                for &held_for in fors {
                    cases += 1;
                    match form(kind, mounted, held_for, false) {
                        Ok(f) => {
                            assert!(f.performed(), "{kind:?} answers a granted form");
                            performed += 1;
                        }
                        Err(u) => refused.push((kind, mounted, held_for, u)),
                    }
                }
            }
        }
        println!(
            "trial forms: {cases} case(s) over {} kind(s) — {performed} performed, {} refused \
             (DW1164)",
            StepKind::ALL.len(),
            refused.len()
        );
        assert_eq!(StepKind::ALL.len(), 14);
        assert_eq!(cases, performed + refused.len());
        assert_eq!(
            refused,
            vec![
                (StepKind::UseItem, false, true, Unperformable::HeldUse),
                (StepKind::UseItem, true, true, Unperformable::HeldUse),
                (StepKind::Jump, true, false, Unperformable::MountedJump),
            ]
        );
    }

    /// The instrument table is `versions.toml`'s pins, value for value.
    #[test]
    fn the_instrument_is_the_pinned_one() {
        let toml = include_str!("../../../../../versions.toml");
        let pin = |section: &str, key: &str| -> String {
            let mut inside = false;
            for line in toml.lines() {
                let l = line.trim();
                if l.starts_with('[') {
                    inside = l == format!("[{section}]");
                    continue;
                }
                if inside
                    && let Some(v) = l.strip_prefix(key).map(str::trim_start)
                    && let Some(v) = v.strip_prefix('=')
                {
                    return v.trim().trim_matches('"').to_string();
                }
            }
            panic!("versions.toml has no [{section}] {key}");
        };
        assert_eq!(INSTRUMENT.minecraft, pin("minecraft", "version"));
        assert_eq!(
            INSTRUMENT.server_jar_sha256,
            pin("minecraft", "server_jar_sha256")
        );
        assert_eq!(
            INSTRUMENT.toolserver_image,
            pin("images.toolserver", "digest")
        );
        assert_eq!(INSTRUMENT.packtest, pin("packtest", "version"));
    }

    #[test]
    fn a_granted_step_is_applied_never_performed() {
        assert_eq!(form(StepKind::Go, false, false, true), Ok(Form::GrantedGo));
        assert_eq!(
            form(StepKind::UseItem, false, true, true),
            Ok(Form::GrantedAct)
        );
        assert!(!Form::GrantedAct.performed());
    }

    #[test]
    fn a_mount_is_made_on_foot_and_its_dismount_from_the_seat() {
        let step = |kind| PlayStep {
            kind,
            ..serde_json::from_value(serde_json::json!({"do": "wait", "ticks": 1})).unwrap()
        };
        let steps = [
            step(StepKind::Jump),
            step(StepKind::Mount),
            step(StepKind::Jump),
            step(StepKind::Dismount),
            step(StepKind::Jump),
        ];
        assert_eq!(mounted_steps(&steps), vec![false, false, true, true, false]);
    }
}
