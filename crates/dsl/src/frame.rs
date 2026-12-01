//! Stage 5 — frames (spec-0148 §5.2): how far a campaign function's writes
//! reach where the engine cannot read them exactly.
//!
//! A frame belongs to one function under `content/function/` and states, per
//! fact, the places its computed writes land in and what they may lay there.
//! Inside it every proof assumes the worst for the claim in hand, on both
//! sides: a way through it may be shut, a wall of it may be open, and every
//! block it lays may stand in every cell of it. A frame is the author's word;
//! the build prints every one as unproven.
//!
//! This crate holds the declaration and its structural checks (`DW1172`, and
//! the anchors and places its `within` names). Whether the function exists
//! (`DW1148`) and whether the frame covers any clause (`DW1173`) are the
//! compiler's, which reads the campaign's functions.

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::PlaceRef;
use crate::diagnostic::{Diagnostic, DwCode, ExitTier, codes};
use crate::envelope::Campaign;
use crate::registry::AnchorRegistry;
use crate::validate::{AnchorProviders, station_kind_diag};

crate::dw_code! {
    /// `DW1172` (spec-0148 §5.2, §12): a frame declared wrongly — a second
    /// frame for one function, a fact with an empty `within`, a `lays` entry
    /// that is no block of the pinned registry. Validation tier, over every
    /// `frames[]` entry. Prescription: one frame per function, at least one
    /// place, every block one the game registers, written as a block state.
    pub const FRAME_DECL: DwCode = DwCode::new("DW1172", ExitTier::Build);
}

/// **A frame** (spec-0148 §5.2): the places a function's computed writes
/// reach, keyed by the fact they write.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    /// The function whose writes the frame bounds: the path of a file under
    /// `content/function/` with no extension, as a `run` names one.
    pub function: String,
    /// What the function's computed writes of blocks reach (Space).
    pub space: SpaceFrame,
    /// Free prose for the author's own record. No check reads it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// **The Space key of a frame**: the places the function's computed block
/// writes land in, and the blocks they may lay there beside every literal
/// block those lines write.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SpaceFrame {
    /// One or more places, each an anchor-centred `region` or a whole
    /// `place`, as a pulse's.
    pub within: Vec<PlaceRef>,
    /// The blocks a line whose block is not literal may lay, each a block
    /// state of the pinned registry. Needed only where such a line exists.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lays: Vec<String>,
}

/// Whether `block` is a block state of the pinned registry: a `minecraft:`
/// id the registry holds, with properties it allows and no data.
pub fn is_pinned_block(block: &str) -> bool {
    if block.contains('{') || block.contains("$(") {
        return false;
    }
    let id = block.split('[').next().unwrap_or(block);
    let namespaced = if id.contains(':') {
        id.to_string()
    } else {
        format!("minecraft:{id}")
    };
    namespaced.starts_with("minecraft:")
        && crate::blocks::BlockRegistry::v1_21_11()
            .validate_state_string(block)
            .is_ok()
}

/// Stage-5 frame checks (spec-0148 §5.2): `DW1172`'s three arms, and the
/// anchors and places each `within` names, as a pulse's are judged. The
/// neither/both of `region` / `place` is `DW0929`, raised by the compiler
/// where every place reference is read.
pub(crate) fn frame_checks(c: &Campaign, anchors: &dyn AnchorRegistry, d: &mut Vec<Diagnostic>) {
    let frames = &c.quests.content.frames;
    if frames.is_empty() {
        return;
    }
    let providers = AnchorProviders::build(c, anchors);
    let places = crate::world::place_ids(c);
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for (i, f) in frames.iter().enumerate() {
        let at = |tail: &str| format!("/content/frames/{i}{tail}");
        if !seen.insert(f.function.as_str()) {
            d.push(Diagnostic::error(
                FRAME_DECL,
                "quests",
                at("/function"),
                format!(
                    "a second frame names the function `{}`. A function has one frame, which \
                     states every place its computed writes reach: join the two `within` lists \
                     into one entry",
                    f.function
                ),
            ));
        }
        if f.space.within.is_empty() {
            d.push(Diagnostic::error(
                FRAME_DECL,
                "quests",
                at("/space/within"),
                format!(
                    "the frame of `{}` names no place in `space.within`, so it bounds nothing. \
                     Name each place the function's computed writes land in: a `region` (an \
                     anchor-centred box) or a `place` (an `area/…` or a site-plan box's \
                     `node/…`)",
                    f.function
                ),
            ));
        }
        for (j, b) in f.space.lays.iter().enumerate() {
            if !is_pinned_block(b) {
                d.push(Diagnostic::error(
                    FRAME_DECL,
                    "quests",
                    at(&format!("/space/lays/{j}")),
                    format!(
                        "the frame of `{}` lays `{b}`, which is no block state of the pinned \
                         1.21.11 registry. Write a block the game registers, as a block state \
                         with no data (`minecraft:oak_planks`, `minecraft:lever[face=wall]`)",
                        f.function
                    ),
                ));
            }
        }
        for (j, p) in f.space.within.iter().enumerate() {
            let here = |tail: &str| at(&format!("/space/within/{j}{tail}"));
            if let Some(r) = &p.region {
                let anchor = r.anchor.as_str();
                if let Some(diag) = station_kind_diag(
                    &providers,
                    anchor,
                    crate::layout::StationKind::Point,
                    "a frame's region centre",
                    "quests",
                    here("/region/anchor"),
                ) {
                    d.push(diag);
                }
                if !providers.resolvable(anchor) {
                    d.push(Diagnostic::error(
                        codes::ANCHOR_UNRESOLVED,
                        "quests",
                        here("/region/anchor"),
                        format!(
                            "the frame of `{}` names anchor `{anchor}` (a region centre), which \
                             no prefab bound in this campaign provides — {}",
                            f.function,
                            providers.anchor_remedy(
                                "use an anchor the prefab exposes (anchor names come from prefab \
                                 metadata; do NOT invent one)"
                            ),
                        ),
                    ));
                }
            }
            if let Some(place) = &p.place {
                crate::ids::dangling(
                    d,
                    places.contains(place.as_str()),
                    "quests",
                    here("/place"),
                    format!(
                        "the frame of `{}` names unknown place `{place}` — name an `area/…` \
                         from `world.areas[]` or a site-plan box's `node/…`",
                        f.function
                    ),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lays_entry_is_a_pinned_block_state() {
        for ok in [
            "minecraft:stone",
            "oak_planks",
            "minecraft:lever[face=wall,facing=north]",
        ] {
            assert!(is_pinned_block(ok), "{ok}");
        }
        for bad in [
            "minecraft:no_such_block",
            "minecraft:chest{Items:[]}",
            "isle:own_block",
            "minecraft:lever[colour=red]",
            "$(block)",
        ] {
            assert!(!is_pinned_block(bad), "{bad}");
        }
    }
}
