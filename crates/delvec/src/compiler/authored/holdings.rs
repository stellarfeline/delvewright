//! **Holdings written by authored content** (spec-0148 §9): the judgement of
//! a write clause whose class is `holdings`, given its reading
//! ([`super::reading::WriteReading`]).
//!
//! Each fact's judgement lives in a file of its own, so the round that enters
//! its forms changes only this file. In this step every clause of the fact is
//! refused as spec-0144 left it (`DW1149`): round 6 of spec-0148 ("Bodies, holdings and harm are read")
//! reads the forms of §9 (`hand`, `take`).

use super::WriteClass;
use super::function::{Finding, Said, reaches_proofs};
use super::reading::WriteReading;

/// What a clause of this fact writes, in words.
pub const WRITES: &str = "changes what a player holds (Holdings)";

/// **Judge one write clause of the fact**: the refusal it meets, or `None`
/// where it is read or bounded.
pub(super) fn judge(_reading: &WriteReading<'_>, said: &Said<'_>) -> Option<Finding> {
    Some(reaches_proofs(WriteClass::Holdings, WRITES, said))
}
