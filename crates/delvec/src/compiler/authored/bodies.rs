//! **Bodies written by authored content** (spec-0148 §8): the judgement of
//! a write clause whose class is `bodies`, given its reading
//! ([`super::reading::WriteReading`]).
//!
//! Each fact's judgement lives in a file of its own, so the round that enters
//! its forms changes only this file. In this step every clause of the fact is
//! refused as spec-0144 left it (`DW1149`): round 6 of spec-0148 ("Bodies, holdings and harm are read")
//! reads the forms of §8.3 (`make`, `put-body`, `put-party`, `strike-here`, `change-own`, `affect-party`, `turn-party`).

use super::WriteClass;
use super::function::{Finding, Said, reaches_proofs};
use super::reading::WriteReading;

/// What a clause of this fact writes, in words.
pub const WRITES: &str = "moves, makes or changes a body (Bodies)";

/// **Judge one write clause of the fact**: the refusal it meets, or `None`
/// where it is read or bounded.
pub(super) fn judge(_reading: &WriteReading<'_>, said: &Said<'_>) -> Option<Finding> {
    Some(reaches_proofs(WriteClass::Bodies, WRITES, said))
}
