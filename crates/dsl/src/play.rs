//! Stage 5 — plays (spec-0147): a sequence in the player's own inputs, from a
//! gate the engine attains to a condition the engine keeps, stated by the
//! author as what a campaign's own content does.
//!
//! This module holds the declaration ([`Play`], [`PlayStep`]) and the checks
//! that need no world: a play declared wrongly (`DW1159`), a step that is not
//! one input as written (`DW1160`), the references a play makes to a
//! condition and a vehicle (`DW0112`), the items its steps name
//! (`DW0143`), and a `then` over a condition the engine derives (`DW1163`). A place and a body a step names are resolved by the compiler's
//! one name resolver (`delvec::compiler::play`), the function a name in
//! authored content is resolved by. The `given` is a gate site
//! ([`crate::GateConsumer::Play`]), so the gate's own checks (`DW0112` for a
//! condition, `DW0503`, `DW0847`) reach it through [`crate::for_each_gate`];
//! a `yields` is a stack site ([`crate::StackSiteKind::Yield`]), so every
//! check of a stack reaches it through [`crate::for_each_stack`].
//!
//! A play is a description and nothing else: it emits no command, no
//! function and no entity.
//!
//! Determinism (ADR-0006): every collection is a `Vec` in declaration order or
//! a `BTreeMap`.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{Campaign, ConditionId, DwCode, ExitTier, Guard, PlayId, Stack, VehicleId};

crate::dw_code! {
    /// `DW1159` (spec-0147 §11): a play declared wrongly — an id malformed or
    /// repeated, no step, `within` below 1.
    pub const PLAY_DECL: DwCode = DwCode::new("DW1159", ExitTier::Build, Kind::Validity);
}

crate::dw_code! {
    /// `DW1160` (spec-0147 §11): a step that is not one input as written — a
    /// field its kind does not take (or lacks), `granted` where no result can
    /// be applied, `yields` on a kind that is no act, a ride out of order, a
    /// sneak released that was not held.
    pub const PLAY_STEP: DwCode = DwCode::new("DW1160", ExitTier::Build, Kind::Validity);
}

crate::dw_code! {
    /// `DW1163` (spec-0147 §11): a `then` over a condition the engine derives
    /// — story-only or derived — which needs no play: a premise never stands
    /// where a derivation exists.
    pub const PLAY_THEN_DERIVED: DwCode = DwCode::new("DW1163", ExitTier::Build, Kind::Validity);
}

/// One declared play (spec-0147 §1).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Play {
    /// Unique play id (`play/<kebab>`).
    pub id: PlayId,
    /// **The gate the play is performed from**, as an effect's `when`
    /// declares it: flags required and forbidden, comparisons, conditions.
    /// Read against the party. Absent, the play may be performed from the
    /// first state of the story.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub given: Option<Guard>,
    /// The sequence, one input of a player each, at least one.
    pub steps: Vec<PlayStep>,
    /// What the play leaves true.
    pub then: PlayThen,
    /// The game ticks, at least 1, after the last step by which `then` holds,
    /// and after any step by which that step's `yields` is held. The build
    /// proves nothing about it: whether a window is long enough is the
    /// designer's.
    pub within: u32,
    /// Free prose for the author's own record. No check reads it and no
    /// player sees it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// What a play leaves true (spec-0147 §3.1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PlayThen {
    /// A declared condition of either subject.
    pub condition: ConditionId,
}

/// **The fourteen inputs a step may be** (spec-0147 §2.1): each an input a
/// player's client sends; none says what the input is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StepKind {
    /// Move to a place.
    Go,
    /// Look at a place or a body.
    Look,
    /// Select the slot that holds an item.
    Hold,
    /// Use the held item in the air.
    UseItem,
    /// Use a block.
    UseBlock,
    /// Use a body.
    UseBody,
    /// Strike a body.
    StrikeBody,
    /// Ride a vehicle.
    Mount,
    /// Leave the seat.
    Dismount,
    /// Sneak, or stop.
    Sneak,
    /// Jump where the body stands.
    Jump,
    /// Drop the held stack, or one of it.
    Drop,
    /// Let the game run.
    Wait,
    /// Answer the question that is open (spec-0156).
    Answer,
}

/// One field a step kind takes, and whether it must be written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepField {
    /// The field's key.
    pub key: &'static str,
    /// Whether the kind needs it.
    pub required: bool,
    /// What it holds, for the schema: `place`, `aim` (a place or a body),
    /// `body`, `item`, `vehicle`, `ticks`, `bool`, `confirm`, `says`.
    pub holds: &'static str,
}

const fn req(key: &'static str, holds: &'static str) -> StepField {
    StepField {
        key,
        required: true,
        holds,
    }
}

const fn opt(key: &'static str, holds: &'static str) -> StepField {
    StepField {
        key,
        required: false,
        holds,
    }
}

/// **The alphabet** (spec-0147 §2.1): every kind, its tag and the fields it
/// takes beside `granted`, `yields` and `note`. The one table the schema
/// export and `DW1160` both read, in the order the spec lists the kinds.
pub const STEP_KINDS: [(StepKind, &str, &[StepField]); 14] = [
    (StepKind::Go, "go", &[req("to", "place")]),
    (StepKind::Look, "look", &[req("at", "aim")]),
    (StepKind::Hold, "hold", &[req("item", "item")]),
    (
        StepKind::UseItem,
        "use-item",
        &[req("item", "item"), opt("for", "ticks")],
    ),
    (
        StepKind::UseBlock,
        "use-block",
        &[req("at", "place"), opt("with", "item")],
    ),
    (
        StepKind::UseBody,
        "use-body",
        &[req("body", "body"), opt("with", "item")],
    ),
    (
        StepKind::StrikeBody,
        "strike-body",
        &[req("body", "body"), opt("with", "item")],
    ),
    (StepKind::Mount, "mount", &[req("vehicle", "vehicle")]),
    (StepKind::Dismount, "dismount", &[]),
    (StepKind::Sneak, "sneak", &[req("held", "bool")]),
    (StepKind::Jump, "jump", &[]),
    (
        StepKind::Drop,
        "drop",
        &[req("item", "item"), opt("all", "bool")],
    ),
    (StepKind::Wait, "wait", &[req("ticks", "ticks")]),
    (
        StepKind::Answer,
        "answer",
        &[req("confirm", "confirm"), req("says", "says")],
    ),
];

/// Every field a step of some kind takes: the union of [`STEP_KINDS`]'s.
const KIND_FIELDS: [&str; 12] = [
    "to", "at", "item", "for", "with", "body", "vehicle", "held", "all", "ticks", "confirm", "says",
];

impl StepKind {
    /// Every kind, in the order of [`STEP_KINDS`].
    pub const ALL: [StepKind; 14] = [
        StepKind::Go,
        StepKind::Look,
        StepKind::Hold,
        StepKind::UseItem,
        StepKind::UseBlock,
        StepKind::UseBody,
        StepKind::StrikeBody,
        StepKind::Mount,
        StepKind::Dismount,
        StepKind::Sneak,
        StepKind::Jump,
        StepKind::Drop,
        StepKind::Wait,
        StepKind::Answer,
    ];

    fn row(self) -> &'static (StepKind, &'static str, &'static [StepField]) {
        STEP_KINDS
            .iter()
            .find(|(k, _, _)| *k == self)
            .expect("every kind has its row in STEP_KINDS")
    }

    /// The tag a step of this kind is written with (`do`).
    pub fn tag(self) -> &'static str {
        self.row().1
    }

    /// The fields this kind takes beside `granted`, `yields` and `note`.
    pub fn fields(self) -> &'static [StepField] {
        self.row().2
    }

    /// **Whether this kind is an act** (spec-0147 §3.2): an input whose
    /// answer may leave a stack in the party's hands, so it may state
    /// `yields`.
    pub fn is_act(self) -> bool {
        matches!(
            self,
            StepKind::UseItem | StepKind::UseBlock | StepKind::UseBody | StepKind::StrikeBody
        )
    }

    /// **Whether a step of this kind may be granted** (spec-0147 §2.4): a `go`
    /// always, its result being the body at its stance; an act only with a
    /// `yields`, which is the result applied.
    pub fn may_be_granted(self) -> bool {
        self == StepKind::Go || self.is_act()
    }

    /// Whether the step is made from a stance the build finds, with a leg of
    /// its own (spec-0147 §2.1): the acts on a target, `mount` and `look`.
    pub fn carries_a_leg(self) -> bool {
        matches!(
            self,
            StepKind::UseBlock
                | StepKind::UseBody
                | StepKind::StrikeBody
                | StepKind::Mount
                | StepKind::Look
        )
    }
}

/// **Whether the pinned game's use of an item in the air places a block**
/// (spec-0147 §2.2): the vendored table
/// `tools/maintenance/extract-item-use-places-block.py` writes from the jar
/// (the items of `PlaceOnWaterBlockItem`, whose `use` places its block on the
/// water it is aimed at with no ability read).
pub fn item_use_places_block(item: &str) -> bool {
    static T: std::sync::OnceLock<std::collections::BTreeSet<String>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        serde_json::from_str(include_str!("../data/item-use-places-block-1.21.11.json"))
            .expect("the vendored place-on-use table parses")
    })
    .contains(item)
}

/// **One step of a play** (spec-0147 §2): one input of a player, tagged
/// `do`, with the fields of its kind ([`STEP_KINDS`]), and beside them
/// `granted` and `yields` where §2.4 and §3.2 admit them, and a `note`.
///
/// The document is read with every field any kind takes, so a field the
/// kind does not take reaches `DW1160` — which names the kind and the field
/// — rather than the parser; the exported schema states each kind with
/// exactly its own fields.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayStep {
    /// The input.
    #[serde(rename = "do")]
    pub kind: StepKind,
    /// `go`: the place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// `look`: a place or a body; `use-block`: a place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    /// `hold`, `use-item`, `drop`: the item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<String>,
    /// `use-item`: the ticks the use is held before it is released.
    #[serde(default, rename = "for", skip_serializing_if = "Option::is_none")]
    pub hold_for: Option<u32>,
    /// An act on a target: what the main hand holds; absent, it is empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with: Option<String>,
    /// `use-body`, `strike-body`: the body.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// `mount`: the vehicle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vehicle: Option<VehicleId>,
    /// `sneak`: `true` to sneak, `false` to stop.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<bool>,
    /// `drop`: the whole stack rather than one of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub all: Option<bool>,
    /// `wait`: the ticks the game runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticks: Option<u32>,
    /// `answer`: the confirmation whose question is answered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirm: Option<crate::ConfirmId>,
    /// `answer`: which of its two answers is given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub says: Option<Says>,
    /// A step whose result is applied by command rather than performed
    /// (spec-0147 §2.4): a `go`, or an act that states `yields`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub granted: bool,
    /// An act's yield (spec-0147 §3.2): the stack the act leaves in the
    /// party's hands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub yields: Option<Stack>,
    /// Free prose for the author's own record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// One of the two answers a question takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Says {
    /// The act happens, once everybody present has said so.
    Yes,
    /// The question closes and nothing happens.
    No,
}

impl Says {
    /// The answer as the document writes it.
    pub fn word(self) -> &'static str {
        match self {
            Says::Yes => "yes",
            Says::No => "no",
        }
    }
}

/// What a step aims at: a place or a body, told by the id's prefix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aim<'a> {
    /// `anchor/<id>`, `area/<id>` or `node/<id>`.
    Place(&'a str),
    /// `npc/<id>`, `actor/<id>` or `wave/<id>`.
    Body(&'a str),
}

impl<'a> Aim<'a> {
    /// The id's aim, by its prefix, or `None` for an id of neither.
    pub fn of(id: &'a str) -> Option<Aim<'a>> {
        let prefix = id.split('/').next().unwrap_or_default();
        match prefix {
            "anchor" | "area" | "node" if id.contains('/') => Some(Aim::Place(id)),
            "npc" | "actor" | "wave" if id.contains('/') => Some(Aim::Body(id)),
            _ => None,
        }
    }

    /// The id.
    pub fn id(self) -> &'a str {
        match self {
            Aim::Place(s) | Aim::Body(s) => s,
        }
    }
}

impl PlayStep {
    /// Whether the field `key` (one of [`STEP_KINDS`]'s) is written.
    pub fn has(&self, key: &str) -> bool {
        match key {
            "to" => self.to.is_some(),
            "at" => self.at.is_some(),
            "item" => self.item.is_some(),
            "for" => self.hold_for.is_some(),
            "with" => self.with.is_some(),
            "body" => self.body.is_some(),
            "vehicle" => self.vehicle.is_some(),
            "held" => self.held.is_some(),
            "all" => self.all.is_some(),
            "ticks" => self.ticks.is_some(),
            "confirm" => self.confirm.is_some(),
            "says" => self.says.is_some(),
            _ => false,
        }
    }

    /// **The place or body the step stands at or acts on**: `to` of a `go`,
    /// `at` of a `look` or an act on a block, `body` of an act on a body —
    /// with the field it is written in.
    pub fn aim(&self) -> Option<(&'static str, &str)> {
        match self.kind {
            StepKind::Go => self.to.as_deref().map(|s| ("to", s)),
            StepKind::Look | StepKind::UseBlock => self.at.as_deref().map(|s| ("at", s)),
            StepKind::UseBody | StepKind::StrikeBody => self.body.as_deref().map(|s| ("body", s)),
            _ => None,
        }
    }

    /// **The stack a use is made holding**, with the field it is written in:
    /// the `item` of a `use-item`, the `with` of a `use-block` and a
    /// `use-body`. The client sends a use in the air after a use on a block or
    /// a body that passes, so a `with` is used in the air too.
    pub fn used_item(&self) -> Option<(&'static str, &str)> {
        match self.kind {
            StepKind::UseItem => self.item.as_deref().map(|i| ("item", i)),
            StepKind::UseBlock | StepKind::UseBody => self.with.as_deref().map(|i| ("with", i)),
            _ => None,
        }
    }

    /// Every item the step names that the party must hold in front of it
    /// (spec-0147 §5.4), with the field it is written in: `with`, and
    /// `item` of a `hold`, a `use-item` and a `drop`.
    pub fn items(&self) -> Vec<(&'static str, &str)> {
        let mut out = Vec::new();
        if let Some(i) = &self.item {
            out.push(("item", i.as_str()));
        }
        if let Some(w) = &self.with {
            out.push(("with", w.as_str()));
        }
        out
    }
}

impl JsonSchema for StepKind {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "StepKind".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let tags: Vec<&str> = STEP_KINDS.iter().map(|(_, t, _)| *t).collect();
        schemars::json_schema!({
            "description": "The input a step is: one of the fourteen a player's client sends.",
            "type": "string",
            "enum": tags
        })
    }
}

impl JsonSchema for PlayStep {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "PlayStep".into()
    }

    /// One object per kind, each with exactly the fields of its kind
    /// ([`STEP_KINDS`]), `granted` on a kind whose result can be applied and
    /// `yields` on an act.
    fn json_schema(g: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let stack = g.subschema_for::<Stack>();
        let vehicle = g.subschema_for::<VehicleId>();
        let confirm = g.subschema_for::<crate::ConfirmId>();
        let says = g.subschema_for::<Says>();
        let field = |holds: &str| -> serde_json::Value {
            match holds {
                "place" => serde_json::json!({
                    "type": "string",
                    "description": "A place: `anchor/<id>`, `area/<id>` or `node/<id>`."
                }),
                "aim" => serde_json::json!({
                    "type": "string",
                    "description": "A place (`anchor/<id>`, `area/<id>`, `node/<id>`) or a body \
                                    (`npc/<id>`, `actor/<id>`, `wave/<id>`)."
                }),
                "body" => serde_json::json!({
                    "type": "string",
                    "description": "A body: `npc/<id>`, `actor/<id>` or `wave/<id>`."
                }),
                "item" => serde_json::json!({
                    "type": "string",
                    "description": "An item id of the pinned registry."
                }),
                "vehicle" => serde_json::to_value(&vehicle).expect("a schema is JSON"),
                "ticks" => serde_json::json!({
                    "type": "integer", "format": "uint32", "minimum": 0
                }),
                "bool" => serde_json::json!({ "type": "boolean" }),
                "confirm" => serde_json::to_value(&confirm).expect("a schema is JSON"),
                "says" => serde_json::to_value(&says).expect("a schema is JSON"),
                other => unreachable!("a field holds one of the named shapes, not `{other}`"),
            }
        };
        let arms: Vec<serde_json::Value> = STEP_KINDS
            .iter()
            .map(|(kind, tag, fields)| {
                let mut props = serde_json::Map::new();
                props.insert("do".into(), serde_json::json!({ "const": tag }));
                let mut required = vec!["do".to_string()];
                for f in *fields {
                    props.insert(f.key.into(), field(f.holds));
                    if f.required {
                        required.push(f.key.to_string());
                    }
                }
                if kind.may_be_granted() {
                    props.insert(
                        "granted".into(),
                        serde_json::json!({
                            "type": "boolean",
                            "description": "The step's result is applied by command and the input \
                                            is not made: a `go`, or an act that states `yields`."
                        }),
                    );
                }
                if kind.is_act() {
                    props.insert(
                        "yields".into(),
                        serde_json::to_value(&stack).expect("a schema is JSON"),
                    );
                }
                props.insert("note".into(), serde_json::json!({ "type": "string" }));
                serde_json::json!({
                    "type": "object",
                    "properties": props,
                    "required": required,
                    "additionalProperties": false
                })
            })
            .collect();
        schemars::json_schema!({
            "description": "One input of a player (spec-0147 §2), tagged `do`.",
            "oneOf": arms
        })
    }
}

/// **The declarations and the steps** (spec-0147 §1, §2): `DW1159` for a play
/// declared wrongly, `DW1160` for a step that is not one input as written,
/// `DW0112` for a `then` naming no declared condition and a `mount` naming no
/// declared vehicle or a place or body field holding an id of neither kind,
/// `DW0143` for an item a step names that the pinned registry does not hold,
/// `DW1163` for a `then` over a condition the engine derives.
pub(crate) fn play_checks(
    c: &Campaign,
    items: &dyn crate::registry::ItemRegistry,
    d: &mut Vec<crate::Diagnostic>,
) {
    use crate::Diagnostic;
    use crate::diagnostic::codes;
    let q = &c.quests.content;
    let mut declared: BTreeMap<&str, usize> = BTreeMap::new();
    for (i, p) in q.plays.iter().enumerate() {
        let at = format!("/content/plays/{i}");
        if !p.id.is_valid_syntax() {
            d.push(Diagnostic::new(
                PLAY_DECL,
                "quests",
                format!("{at}/id"),
                format!(
                    "play id `{}` is malformed — this field takes {}: `play/`, then one lowercase \
                     kebab-case segment",
                    p.id,
                    p.id.syntax_form()
                ),
            ));
        } else if let Some(first) = declared.insert(p.id.as_str(), i) {
            declared.insert(p.id.as_str(), first);
            d.push(Diagnostic::new(
                PLAY_DECL,
                "quests",
                format!("{at}/id"),
                format!(
                    "play `{}` is declared more than once (first at `/content/plays/{first}`) — \
                     one play, one declaration: rename one, or keep the one that states what \
                     the content does",
                    p.id
                ),
            ));
        }
        if p.steps.is_empty() {
            d.push(Diagnostic::new(
                PLAY_DECL,
                "quests",
                format!("{at}/steps"),
                format!(
                    "play `{}` has no step, and a play is a sequence of a player's inputs. Write \
                     at least one (`{{\"do\": \"go\", \"to\": \"area/<id>\"}}`), or take the play \
                     out",
                    p.id
                ),
            ));
        }
        if p.within < 1 {
            d.push(Diagnostic::new(
                PLAY_DECL,
                "quests",
                format!("{at}/within"),
                format!(
                    "play `{}` gives its condition {} tick(s) to come true, and a game answers an \
                     input on a tick after it. State at least 1: the ticks after the last step by \
                     which `{}` holds",
                    p.id, p.within, p.then.condition
                ),
            ));
        }
        if !q.conditions.iter().any(|cd| cd.id == p.then.condition) {
            d.push(Diagnostic::new(
                codes::DANGLING_REF,
                "quests",
                format!("{at}/then/condition"),
                format!(
                    "play `{}` leaves `{}` true, which the stage-5 `conditions` list never \
                     declares. Declare the condition the content keeps, or fix the id",
                    p.id, p.then.condition
                ),
            ));
        } else if let Some(r) = crate::Conditions::of(c).get(&p.then.condition)
            && let Some(how) = derived_how(r)
        {
            d.push(Diagnostic::new(
                PLAY_THEN_DERIVED,
                "quests",
                format!("{at}/then/condition"),
                format!(
                    "play `{}` leaves `{}` true, which the engine derives with no play: {how}. A \
                     premise never stands where a derivation exists — wait on the condition \
                     with a `when` objective or a `when` trigger as it is, and take the play \
                     out; a play states only a condition with a clause the engine cannot read",
                    p.id, p.then.condition
                ),
            ));
        }
        step_checks(c, p, &at, items, d);
    }
}

/// **How the engine attains condition `r` with no play** (spec-0147 §3.1),
/// in words, or `None` when it is opaque.
fn derived_how(r: &crate::ConditionRead) -> Option<String> {
    let list = |xs: Vec<&str>| {
        xs.iter()
            .map(|x| format!("`{x}`"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    match r.standing() {
        crate::Standing::StoryOnly => Some(
            "it is story-only — every clause reads a flag or a datum by its score, which the \
             story sets"
                .to_string(),
        ),
        crate::Standing::Derived => {
            let mut parts = vec!["it is derived — no clause is opaque".to_string()];
            let places = r.places();
            if !places.is_empty() {
                parts.push(format!(
                    "a member standing in {} is a leg the path proves",
                    list(places)
                ));
            }
            let items = r.items();
            if !items.is_empty() {
                parts.push(format!(
                    "a member holding {} is a supply the path proves",
                    list(items)
                ));
            }
            Some(parts.join("; "))
        }
        crate::Standing::Opaque | crate::Standing::Stated => None,
    }
}

/// `DW1160` and the references of each step of one play.
fn step_checks(
    c: &Campaign,
    p: &Play,
    at: &str,
    items: &dyn crate::registry::ItemRegistry,
    d: &mut Vec<crate::Diagnostic>,
) {
    use crate::Diagnostic;
    use crate::diagnostic::codes;
    let mut riding: Option<(usize, &VehicleId)> = None;
    let mut sneaking = false;
    for (j, s) in p.steps.iter().enumerate() {
        let path = format!("{at}/steps/{j}");
        let tag = s.kind.tag();
        let mut refuse = |why: String| {
            d.push(Diagnostic::new(
                PLAY_STEP,
                "quests",
                path.clone(),
                format!("step {j} of play `{}` (`{tag}`) {why}", p.id),
            ));
        };
        // Arm 1: the kind's own fields, exactly.
        let own = s.kind.fields();
        for key in KIND_FIELDS {
            let takes = own.iter().find(|f| f.key == key);
            match takes {
                None if s.has(key) => refuse(format!(
                    "carries `{key}`, which a `{tag}` does not take: a `{tag}` takes {}. Take \
                     `{key}` out, or make the step the input it belongs to",
                    takes_words(own)
                )),
                Some(f) if f.required && !s.has(key) => refuse(format!(
                    "has no `{key}`, which a `{tag}` needs: a `{tag}` takes {}",
                    takes_words(own)
                )),
                _ => {}
            }
        }
        // Arms 2 and 3: a grant applies a result.
        if s.granted && !s.kind.may_be_granted() {
            refuse(format!(
                "is `granted`, and a `{tag}` has no result the engine can apply by command: only \
                 a `go` (the body at its stance) and an act that states `yields` (the stack in \
                 the party's hands) may be granted. Make the step performed"
            ));
        } else if s.granted && s.kind.is_act() && s.yields.is_none() {
            refuse(format!(
                "is `granted` and yields nothing, so the grant would apply nothing: state the \
                 stack the `{tag}` leaves in the party's hands under `yields`, or make the step \
                 performed"
            ));
        }
        // Arm 4: a yield is an act's.
        if s.yields.is_some() && !s.kind.is_act() {
            refuse(format!(
                "states `yields`, and a `{tag}` is no act whose answer leaves a stack: only \
                 `use-item`, `use-block`, `use-body` and `strike-body` yield. Move `yields` to \
                 the act that leaves the stack"
            ));
        }
        // Arms 5, 6 and 7: a ride, in order.
        match s.kind {
            StepKind::Mount => {
                if let Some((m, v)) = riding {
                    refuse(format!(
                        "mounts while the body still rides `{v}` from step {m}: dismount first"
                    ));
                }
                if let Some(v) = &s.vehicle {
                    riding = Some((j, v));
                }
            }
            StepKind::Dismount => {
                if riding.take().is_none() {
                    refuse(
                        "dismounts, and no `mount` before it in the play put the body in a seat"
                            .to_string(),
                    );
                }
            }
            // Arm 8: a sneak is released only after it is held.
            StepKind::Sneak => match s.held {
                Some(true) => sneaking = true,
                Some(false) if !sneaking => refuse(
                    "releases a sneak (`held: false`) that no step before it held. Hold it first \
                     (`held: true`), or take the step out"
                        .to_string(),
                ),
                Some(false) => sneaking = false,
                None => {}
            },
            _ => {}
        }
        // Arm 9: a use made holding a stack whose use in the air places a block
        // is a player's write of Space (spec-0147 §2.2).
        if let Some((field, item)) = s.used_item()
            && item_use_places_block(item)
        {
            refuse(format!(
                "makes a use holding `{item}` (`{field}`), whose use in the air places its block \
                 on the water it is aimed at: an adventure-mode player breaks and places no \
                 block by hand, and this use is one that does. Hold something whose use places \
                 nothing, or take the step out"
            ));
        }
        // References.
        if let Some((field, id)) = s.aim() {
            let want_body_ok = s.kind == StepKind::Look;
            let fits = match (Aim::of(id), field) {
                (Some(Aim::Place(_)), "to" | "at") => true,
                (Some(Aim::Body(_)), "body") => true,
                (Some(Aim::Body(_)), "at") => want_body_ok,
                _ => false,
            };
            if !fits {
                let wants = match (field, want_body_ok) {
                    ("body", _) => "a body: `npc/<id>`, `actor/<id>` or `wave/<id>`",
                    ("at", true) => {
                        "a place (`anchor/<id>`, `area/<id>`, `node/<id>`) or a body (`npc/<id>`, \
                         `actor/<id>`, `wave/<id>`)"
                    }
                    _ => "a place: `anchor/<id>`, `area/<id>` or `node/<id>`",
                };
                d.push(Diagnostic::new(
                    codes::DANGLING_REF,
                    "quests",
                    format!("{path}/{field}"),
                    format!(
                        "step {j} of play `{}` names `{id}` in `{field}`, which takes {wants}",
                        p.id
                    ),
                ));
            }
        }
        if let Some(v) = &s.vehicle
            && !c.quests.content.vehicles.iter().any(|x| x.id == *v)
        {
            d.push(Diagnostic::new(
                codes::DANGLING_REF,
                "quests",
                format!("{path}/vehicle"),
                format!(
                    "step {j} of play `{}` mounts `{v}`, which the stage-5 `vehicles` list never \
                     declares. Declare the vehicle, or fix the id",
                    p.id
                ),
            ));
        }
        if let Some(x) = &s.confirm
            && c.quests.content.confirm(x.as_str()).is_none()
        {
            d.push(Diagnostic::new(
                codes::DANGLING_REF,
                "quests",
                format!("{path}/confirm"),
                format!(
                    "step {j} of play `{}` answers `{x}`, which the stage-5 `confirms` list never \
                     declares. Declare the confirmation, or fix the id",
                    p.id
                ),
            ));
        }
        for (field, item) in s.items() {
            if !items.contains(item) {
                d.push(Diagnostic::new(
                    codes::ITEM_UNKNOWN,
                    "quests",
                    format!("{path}/{field}"),
                    format!(
                        "step {j} of play `{}` names `{item}` in `{field}`, which is not in the \
                         pinned 1.21.11 item registry — use a valid namespaced item id (e.g. \
                         `minecraft:iron_sword`)",
                        p.id
                    ),
                ));
            }
        }
    }
    if let Some((m, v)) = riding {
        d.push(Diagnostic::new(
            PLAY_STEP,
            "quests",
            format!("{at}/steps/{m}"),
            format!(
                "step {m} of play `{}` (`mount`) puts the body on `{v}`, and the play ends with it \
                 still in the seat: a play ends on foot. Add a `dismount` before the play ends",
                p.id
            ),
        ));
    }
}

/// The fields a kind takes, in words.
fn takes_words(fields: &[StepField]) -> String {
    if fields.is_empty() {
        return "no field of its own".to_string();
    }
    fields
        .iter()
        .map(|f| {
            if f.required {
                format!("`{}`", f.key)
            } else {
                format!("`{}` (optional)", f.key)
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table is the alphabet: fourteen kinds, each once, each tag the
    /// kind's own serde spelling.
    #[test]
    fn the_table_holds_each_kind_once_under_its_own_tag() {
        assert_eq!(STEP_KINDS.len(), 14);
        for (i, k) in StepKind::ALL.iter().enumerate() {
            assert_eq!(STEP_KINDS[i].0, *k);
            let spelled = serde_json::to_value(k).unwrap();
            assert_eq!(spelled, serde_json::json!(k.tag()));
        }
        let mut union: Vec<&str> = STEP_KINDS
            .iter()
            .flat_map(|(_, _, f)| f.iter().map(|f| f.key))
            .collect();
        union.sort_unstable();
        union.dedup();
        let mut fields = KIND_FIELDS.to_vec();
        fields.sort_unstable();
        assert_eq!(
            union, fields,
            "KIND_FIELDS is the union of the kinds' fields"
        );
    }

    #[test]
    fn an_aim_is_told_by_its_prefix() {
        assert_eq!(Aim::of("area/pond"), Some(Aim::Place("area/pond")));
        assert_eq!(Aim::of("wave/eels"), Some(Aim::Body("wave/eels")));
        assert_eq!(Aim::of("vehicle/raft"), None);
        assert_eq!(Aim::of("area"), None);
    }
}
