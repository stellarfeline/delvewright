//! **Where a `when` objective happens, for guidance alone** (spec-0154).
//!
//! A `when` objective completes on a condition and stands nowhere, so nothing
//! in it says where the party is to go. [`Where`] says it, in the words the
//! other objective kinds name their own target in: an `anchor` as a
//! `reach-anchor`, an `npc` as a `talk-to`, a `wave` as a `kill`. The compass
//! and the highlight read it and nothing else does: it completes nothing, it
//! moves no step of the critical path and no proof leans on it.
//!
//! One step can be about another place in another state of the story, so a
//! `where` is one place, or an ordered list of them, each under an optional
//! gate: the first whose gate holds is where the needle points.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Deserializer, Serialize};

use crate::Guard;
use crate::gate::Gate;
use crate::ids::{AnchorId, NpcId, WaveId};

/// A `when` objective's `where`: one place, or an ordered list of them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(
    untagged,
    expecting = "a `where` is one of {\"anchor\": \"anchor/<id>\"}, {\"npc\": \"npc/<id>\"}, \
                 {\"wave\": \"wave/<id>\", \"anchor\"?: \"anchor/<id>\"} and \
                 {\"waves\": [\"wave/<id>\", …], \"anchor\": \"anchor/<id>\"}, its list not empty, \
                 each with an optional `when` gate; or a list of one or more of them"
)]
pub enum Where {
    /// One place.
    One(GuidedPlace),
    /// Places in order: the needle points at the first whose gate holds, and
    /// at nothing while none does.
    List(
        #[serde(deserialize_with = "some_places")]
        #[schemars(length(min = 1))]
        Vec<GuidedPlace>,
    ),
}

fn some_places<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<GuidedPlace>, D::Error> {
    let places = Vec::<GuidedPlace>::deserialize(d)?;
    if places.is_empty() {
        return Err(serde::de::Error::custom("`where` lists no place"));
    }
    Ok(places)
}

/// One place of a [`Where`], and the gate it is under.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "PlaceWire", into = "PlaceWire")]
pub struct GuidedPlace {
    /// When this place is the one. Absent = always, so no place after it in a
    /// list is ever reached.
    pub when: Option<Guard>,
    /// The place.
    pub place: Whereabouts,
}

/// What one place of a [`Where`] names, in one of four forms.
#[derive(Clone, Debug, PartialEq)]
pub enum Whereabouts {
    /// `{anchor}` — a place: the needle points at the anchor's cell.
    Anchor(AnchorId),
    /// `{npc}` — a person: the needle follows the NPC's body.
    Npc(NpcId),
    /// `{wave, anchor?}` — a wave: the needle follows its living member
    /// nearest the player, and while none lives points at the anchor, or at
    /// the wave's own when none is stated.
    Wave(WaveId, Option<AnchorId>),
    /// `{waves, anchor}` — several waves, one or more: the needle follows the
    /// living member of any of them nearest the player, and points at the
    /// anchor while none lives. Several waves have no one anchor of their own.
    Waves(Vec<WaveId>, AnchorId),
}

/// A [`GuidedPlace`] as the document writes it: every key of every form, of
/// which one form's are admitted together.
#[derive(Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct PlaceWire {
    /// When this place is the one: the first of the list whose gate holds.
    /// Absent = always.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    when: Option<Guard>,
    /// The anchor, in the quest's area: the place itself, or where the needle
    /// rests while no member of the waves beside it lives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    anchor: Option<AnchorId>,
    /// The NPC (stage-2 ref) the needle follows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    npc: Option<NpcId>,
    /// The wave (stage-5 `waves` ref) whose nearest living member the needle
    /// follows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    wave: Option<WaveId>,
    /// Waves, one or more, followed as one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1))]
    waves: Option<Vec<WaveId>>,
}

impl TryFrom<PlaceWire> for GuidedPlace {
    type Error = &'static str;

    fn try_from(w: PlaceWire) -> Result<Self, Self::Error> {
        let place = match (w.npc, w.wave, w.waves, w.anchor) {
            (None, None, None, Some(anchor)) => Whereabouts::Anchor(anchor),
            (Some(npc), None, None, None) => Whereabouts::Npc(npc),
            (None, Some(wave), None, anchor) => Whereabouts::Wave(wave, anchor),
            (None, None, Some(waves), Some(anchor)) if !waves.is_empty() => {
                Whereabouts::Waves(waves, anchor)
            }
            _ => return Err("no one form of a `where`"),
        };
        Ok(GuidedPlace {
            when: w.when,
            place,
        })
    }
}

impl From<GuidedPlace> for PlaceWire {
    fn from(p: GuidedPlace) -> Self {
        let (mut npc, mut wave, mut waves, mut anchor) = (None, None, None, None);
        match p.place {
            Whereabouts::Anchor(a) => anchor = Some(a),
            Whereabouts::Npc(n) => npc = Some(n),
            Whereabouts::Wave(w, a) => (wave, anchor) = (Some(w), a),
            Whereabouts::Waves(w, a) => (waves, anchor) = (Some(w), Some(a)),
        }
        PlaceWire {
            when: p.when,
            anchor,
            npc,
            wave,
            waves,
        }
    }
}

impl JsonSchema for GuidedPlace {
    fn schema_name() -> Cow<'static, str> {
        "GuidedPlace".into()
    }

    fn json_schema(g: &mut SchemaGenerator) -> Schema {
        // The four forms as closed objects over the wire's own properties, so
        // the schema admits exactly what [`PlaceWire`]'s conversion does.
        let wire = PlaceWire::json_schema(g).to_value();
        let props = &wire["properties"];
        // An absent key is how a form does without it; a written `null` is not.
        let stated = |k: &str| {
            let mut p = props[k].clone();
            if let Some(o) = p.as_object_mut()
                && let Some(any) = o.get("anyOf").and_then(|a| a.as_array())
                && let Some(one) = any.iter().find(|b| b.get("$ref").is_some())
            {
                let one = one["$ref"].clone();
                o.remove("anyOf");
                o.insert("$ref".into(), one);
            } else if let Some(o) = p.as_object_mut()
                && o.get("type").is_some_and(|t| t.is_array())
            {
                let t = o["type"]
                    .as_array()
                    .and_then(|t| t.iter().find(|t| *t != "null").cloned())
                    .expect("an optional key has a type beside null");
                o.insert("type".into(), t);
            }
            p
        };
        let form = |required: &[&str], optional: &[&str]| {
            let of: serde_json::Map<String, serde_json::Value> = ["when"]
                .iter()
                .chain(required)
                .chain(optional)
                .map(|k| (k.to_string(), stated(k)))
                .collect();
            serde_json::json!({
                "type": "object",
                "properties": of,
                "required": required,
                "additionalProperties": false
            })
        };
        let arms = [
            form(&["anchor"], &[]),
            form(&["npc"], &[]),
            form(&["wave"], &["anchor"]),
            form(&["waves", "anchor"], &[]),
        ];
        let all: serde_json::Map<String, serde_json::Value> =
            ["when", "anchor", "npc", "wave", "waves"]
                .iter()
                .map(|k| (k.to_string(), stated(k)))
                .collect();
        schemars::json_schema!({
            "description": "One place of a `where`, in one of four forms, and the gate it is \
                            under (spec-0154).",
            "type": "object",
            "properties": all,
            "anyOf": arms
        })
    }
}

impl Where {
    /// Every place in order: its key under `where` (empty for the one place,
    /// `/<i>` in a list), and the place.
    pub fn places(&self) -> impl Iterator<Item = (String, &GuidedPlace)> {
        let (list, keyed) = match self {
            Where::One(p) => (std::slice::from_ref(p), false),
            Where::List(l) => (l.as_slice(), true),
        };
        list.iter().enumerate().map(move |(i, p)| {
            let key = if keyed {
                format!("/{i}")
            } else {
                String::new()
            };
            (key, p)
        })
    }

    /// What it names in every state of the story: its first place, when that
    /// one is under no gate.
    pub fn always(&self) -> Option<&Whereabouts> {
        self.places()
            .next()
            .filter(|(_, p)| p.gate().written().is_empty())
            .map(|(_, p)| &p.place)
    }
}

impl GuidedPlace {
    /// This place's whole gate, or the always-open one.
    pub fn gate(&self) -> Gate<'_> {
        self.when.as_ref().map_or(Gate::OPEN, Guard::gate)
    }
}

impl Whereabouts {
    /// The anchor it names: the place itself, or where the needle rests while
    /// no member of its waves lives.
    pub fn anchor(&self) -> Option<&AnchorId> {
        match self {
            Whereabouts::Anchor(a) | Whereabouts::Waves(_, a) => Some(a),
            Whereabouts::Npc(_) => None,
            Whereabouts::Wave(_, a) => a.as_ref(),
        }
    }

    /// The NPC it follows.
    pub fn npc(&self) -> Option<&NpcId> {
        match self {
            Whereabouts::Npc(n) => Some(n),
            _ => None,
        }
    }

    /// The waves it follows, each with the key that names it.
    pub fn waves(&self) -> Vec<(String, &WaveId)> {
        match self {
            Whereabouts::Wave(w, _) => vec![("wave".to_string(), w)],
            Whereabouts::Waves(ws, _) => ws
                .iter()
                .enumerate()
                .map(|(i, w)| (format!("waves/{i}"), w))
                .collect(),
            _ => Vec::new(),
        }
    }
}
