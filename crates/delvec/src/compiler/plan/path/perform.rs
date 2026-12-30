//! **The `perform` step** (spec-0150 §3, §5): a step of the exported path
//! written as the inputs a player's client makes, for a play and for a verb
//! the engine already knows.
//!
//! The walked path keeps its step kinds ([`Step`]): every proof reads them.
//! What changes is the export. A play's step, and every step of a kind §5
//! collapses, is written here as one `perform` step — what it performs
//! (`of`), the terms that hold in front of it (`given`), its inputs
//! (`steps`), what it passes on (`passes`) and how many makings of a shot
//! it takes (`tries`) — at the index the walked step has, so no exported
//! index moves. One writer: [`Perform::to_json`] and [`Input::to_json`] are
//! the only places the record is spelled.
//!
//! Determinism (ADR-0006): every point is rounded to a thousandth of a block
//! ([`round3`]); every collection is in path or step order.

use serde_json::{Map, Value, json};

use super::*;

/// **How many makings of a shot a step takes** (spec-0150 §5): the arrows
/// the harness loosed for one hit from spec-0134 until format 23, written
/// here once.
pub const SHOT_TRIES: u32 = 20;

/// **The game ticks a bow is drawn for a full charge**
/// (`BowItem.getPowerForTime`: power `(f² + 2f) / 3` of `f = ticks / 20`,
/// capped at 1).
pub const BOW_FULL_DRAW_TICKS: u32 = 20;

/// **The ticks a shot's `use-item` is held**: one past a full charge.
pub const SHOT_DRAW_TICKS: u32 = BOW_FULL_DRAW_TICKS + 1;

/// **The ticks a `use-item` trigger's item is held in use** (spec-0134 §3):
/// the second the harness has held it for, in game ticks.
pub const USE_ITEM_HOLD_TICKS: u32 = 20;

/// The bow a shot is loosed with.
pub const BOW: &str = "minecraft:bow";

/// A point rounded to a thousandth of a block, so the export is the same
/// bytes on every machine.
pub fn round3(p: [f64; 3]) -> [f64; 3] {
    p.map(|v| (v * 1000.0).round() / 1000.0)
}

/// **A body an input acts on** (spec-0150 §3): its selector, its entity
/// type, its feet where the story stands it and its box there.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyAt {
    /// The selector the server is asked of each candidate by.
    pub selector: String,
    /// The entity type, namespaced.
    pub kind: String,
    /// Its box, world coordinates.
    pub bx: crate::compiler::nav::BodyBox,
}

impl BodyAt {
    /// The export's `target` object.
    pub fn to_json(&self) -> Value {
        let at = [
            (self.bx.lo[0] + self.bx.hi[0]) / 2.0,
            self.bx.lo[1],
            (self.bx.lo[2] + self.bx.hi[2]) / 2.0,
        ];
        json!({
            "body": self.selector,
            "kind": self.kind,
            "at": round3(at),
            "box": { "lo": round3(self.bx.lo), "hi": round3(self.bx.hi) },
        })
    }
}

/// **One input** (spec-0150 §3; the alphabet of spec-0147 §2.1): the kind
/// and every key its kind takes that the build resolved. `None` is a key
/// left out.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct Input {
    /// The kind (`go`, `use-block`, …).
    pub kind: &'static str,
    /// Its result is applied by command.
    pub granted: bool,
    /// The stance.
    pub stand: Option<[i32; 3]>,
    /// What it acts on, as the export writes it.
    pub target: Option<Value>,
    /// The leaves the play presses that the walk to this step opens on its
    /// way, one cell each ([`crate::compiler::play::Resolved::opens`]).
    pub opens: Vec<[i32; 3]>,
    /// The item it names.
    pub item: Option<String>,
    /// The predicate that picks the stack.
    pub matches: Option<String>,
    /// Ticks: a held use's, a wait's.
    pub ticks: Option<u32>,
    /// The vehicle it is made on, or the one a `mount` boards.
    pub aboard: Option<String>,
    /// A `sneak`'s state.
    pub held: Option<bool>,
    /// A `drop` of the whole stack.
    pub all: Option<bool>,
    /// The stack it yields: `{item, count, give}`.
    pub yields: Option<Value>,
    /// The point the click meets.
    pub aim: Option<[f64; 3]>,
    /// The face of the target cell the click meets.
    pub face: Option<&'static str>,
    /// The aim of the nearest earlier input of the same perform that has
    /// one ([`fill_facing`]).
    pub facing: Option<[f64; 3]>,
    /// A `go` aboard: the medium cells, the start first.
    pub medium: Option<Vec<[i32; 3]>>,
    /// A `go` aboard: blocks a second.
    pub rate: Option<f64>,
    /// A `mount`: the vehicle's kind token.
    pub vehicle_kind: Option<&'static str>,
    /// A `mount`: the cells the vehicle's body stands in.
    pub body: Option<Vec<[i32; 3]>>,
    /// An act: the blocks its ray crosses whose outline is not their cell
    /// ([`Ctx::crosses`]).
    pub crosses: Option<Value>,
    /// An `answer`: the confirmation, the answer, and the commands a click on
    /// that answer runs, one for each act that asks it.
    pub answer: Option<(String, &'static str, Vec<String>)>,
    /// A `go` that is a carry's landing: a position of the path with no
    /// walked leg into it (spec-0150 §3, §5's `ride` row).
    pub landing: bool,
}

impl Input {
    /// An input of `kind`, nothing else resolved.
    pub fn of(kind: &'static str) -> Self {
        Input {
            kind,
            ..Input::default()
        }
    }

    /// A `go` to `stand`.
    pub fn go(stand: [i32; 3]) -> Self {
        Input {
            stand: Some(stand),
            ..Input::of("go")
        }
    }

    /// A `hold` of `item`.
    pub fn hold(item: &str) -> Self {
        let item = delvewright_dsl::ns_item(item);
        Input {
            matches: Some(item.clone()),
            item: Some(item),
            ..Input::of("hold")
        }
    }

    /// A `sneak` set to `held`.
    pub fn sneak(held: bool) -> Self {
        Input {
            held: Some(held),
            ..Input::of("sneak")
        }
    }

    /// The same input, the item `item` named on it with its predicate.
    #[must_use]
    pub fn with_item(mut self, item: &str) -> Self {
        let item = delvewright_dsl::ns_item(item);
        self.matches = Some(item.clone());
        self.item = Some(item);
        self
    }

    /// **The input as the export writes it.**
    pub fn to_json(&self) -> Value {
        let mut m = Map::new();
        m.insert("do".into(), json!(self.kind));
        m.insert("granted".into(), json!(self.granted));
        let mut put = |k: &str, v: Option<Value>| {
            if let Some(v) = v {
                m.insert(k.into(), v);
            }
        };
        put("stand", self.stand.map(|c| json!(c)));
        put("target", self.target.clone());
        put("opens", (!self.opens.is_empty()).then(|| json!(self.opens)));
        put("item", self.item.as_ref().map(|i| json!(i)));
        put("match", self.matches.as_ref().map(|i| json!(i)));
        put("for", self.ticks.map(|t| json!(t)));
        put("aboard", self.aboard.as_ref().map(|a| json!(a)));
        put("held", self.held.map(|h| json!(h)));
        put("all", self.all.map(|a| json!(a)));
        put("yields", self.yields.clone());
        put("aim", self.aim.map(|a| json!(round3(a))));
        put("face", self.face.map(|f| json!(f)));
        put("facing", self.facing.map(|a| json!(round3(a))));
        put("medium", self.medium.as_ref().map(|c| json!(c)));
        put("rate", self.rate.map(|r| json!(r)));
        put("vehicle_kind", self.vehicle_kind.map(|k| json!(k)));
        put("body", self.body.as_ref().map(|c| json!(c)));
        put("crosses", self.crosses.clone());
        if let Some((confirm, says, commands)) = &self.answer {
            put("confirm", Some(json!(confirm)));
            put("says", Some(json!(says)));
            put("commands", Some(json!(commands)));
        }
        put("landing", self.landing.then_some(json!(true)));
        Value::Object(m)
    }
}

/// **`facing`** (spec-0150 §3): every `use-item` and `drop` takes the `aim`
/// of the nearest earlier input of the same perform that has one.
pub fn fill_facing(steps: &mut [Input]) {
    let mut last: Option<[f64; 3]> = None;
    for s in steps.iter_mut() {
        if matches!(s.kind, "use-item" | "drop") && s.facing.is_none() {
            s.facing = last;
        }
        if s.aim.is_some() {
            last = s.aim;
        }
    }
}

/// **A step-level `sneak`** (spec-0150 §5): a collapsed step walked crouched
/// carries `sneak` held in front of each `go` and released after it.
pub fn crouch_legs(steps: Vec<Input>) -> Vec<Input> {
    let mut out = Vec::with_capacity(steps.len() + 2);
    for s in steps {
        if s.kind == "go" && s.aboard.is_none() {
            out.push(Input::sneak(true));
            out.push(s);
            out.push(Input::sneak(false));
        } else {
            out.push(s);
        }
    }
    out
}

/// A scoreboard term as the export writes it.
pub fn term_json(t: &GateTerm) -> Value {
    json!({
        "objective": t.objective, "holder": t.holder(),
        "min": t.min, "max": t.max, "negate": t.negate,
    })
}

/// **What a `perform` step performs** (spec-0150 §3).
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub enum Of {
    /// A play: its id, its premise hash, and what it is for.
    Play {
        /// `play/<id>`.
        play: String,
        /// The premise's SHA-256.
        premise: String,
        /// `{objective}` or `{trigger}`.
        owed: Value,
    },
    /// A verb the engine knows, and the id it performs.
    Verb {
        /// `reach`, `interact`, `trigger`, `expire`, `when`, `ride` or
        /// `collect`.
        verb: &'static str,
        /// What it performs: an objective, a trigger or a vehicle.
        id: String,
    },
}

/// **One `perform` step** (spec-0150 §3).
#[derive(Clone, Debug, PartialEq)]
pub struct Perform {
    /// What it performs.
    pub of: Of,
    /// The terms that hold in front of it: a play's own `given`, and for a
    /// verb what a timeline an earlier step starts still has to give
    /// ([`super::given::Late::given`]).
    pub given: Vec<Value>,
    /// Its inputs, in order.
    pub steps: Vec<Input>,
    /// What it passes on.
    pub passes: Vec<Value>,
    /// The makings of its last shot: 1 but for a shot.
    pub tries: u32,
}

impl Perform {
    /// A verb's step: no `given` yet, one making.
    pub fn verb(verb: &'static str, id: &str, steps: Vec<Input>, passes: Vec<Value>) -> Self {
        let mut p = Perform {
            of: Of::Verb {
                verb,
                id: id.to_string(),
            },
            given: Vec::new(),
            steps,
            passes,
            tries: 1,
        };
        p.settle();
        p
    }

    /// Fill `facing` and nothing else: a play's step takes one making.
    pub fn fill_facing_only(&mut self) {
        fill_facing(&mut self.steps);
    }

    /// Fill `facing`, and take [`SHOT_TRIES`] makings when the last input is
    /// a shot's held `use-item` of the bow.
    pub fn settle(&mut self) {
        fill_facing(&mut self.steps);
        if self
            .steps
            .last()
            .is_some_and(|s| s.kind == "use-item" && s.item.as_deref() == Some(BOW))
        {
            self.tries = SHOT_TRIES;
        }
    }

    /// **The step as the export writes it.**
    pub fn to_json(&self) -> Value {
        let of = match &self.of {
            Of::Play {
                play,
                premise,
                owed,
            } => json!({ "play": play, "premise": premise, "for": owed }),
            Of::Verb { verb, id } => json!({ "verb": verb, "id": id }),
        };
        json!({
            "action": "perform",
            "of": of,
            "given": self.given,
            "steps": self.steps.iter().map(Input::to_json).collect::<Vec<_>>(),
            "passes": self.passes,
            "tries": self.tries,
        })
    }
}

/// **The oracle an objective's completion is** (spec-0150 §3.1).
pub fn complete(objective: &str) -> Value {
    json!({ "complete": objective })
}

/// **The oracle a trigger's firing is.**
pub fn fired(trigger: &str) -> Value {
    json!({ "fired": trigger })
}

/// **The oracle a `when` trigger's firing is.** Its condition may come true
/// anywhere on the path, so one that fires once in a world may have fired
/// before the step that waits on it, and never fires again: `once` lets the
/// marker the run has already heard pass the step. One that re-fires is owed a
/// firing of its own.
pub fn fired_when(trigger: &str, once: bool) -> Value {
    let mut v = fired(trigger);
    if once {
        v["once"] = json!(true);
    }
    v
}

/// Whether the campaign's trigger `id` fires at most once in a world.
fn fires_once(plan: &Plan, id: &str) -> bool {
    let triggers = &plan.campaign.quests.content.triggers;
    triggers.iter().any(|t| t.id.as_str() == id && t.once)
}

/// **The oracle an objective's lapse is.**
pub fn expired(objective: &str, within: u32) -> Value {
    json!({ "expired": objective, "within": within })
}

/// **The point a full-drawn arrow is aimed at from `eye`** so that its low
/// arc passes through `through` (spec-0150 §5: the arc `compiler::nav::shot`
/// proves): one block out along the launch direction. `None` when no arc
/// reaches the point, or it stands straight over or under the eye.
pub fn shot_look(eye: [f64; 3], through: [f64; 3]) -> Option<[f64; 3]> {
    use delvewright_dsl::metrics::arrow::{LAUNCH_DROP, low_arc_pitch};
    let (dx, dz) = (through[0] - eye[0], through[2] - eye[2]);
    let d = dx.hypot(dz);
    if d == 0.0 {
        return None;
    }
    let pitch = low_arc_pitch(d, through[1] - (eye[1] - LAUNCH_DROP))?;
    Some([eye[0] + dx / d, eye[1] + pitch.tan(), eye[2] + dz / d])
}

/// **The inputs of one shot** (spec-0150 §5): hold the bow, look along the
/// arc through `through` from the stance's eye, and hold the bow drawn for a
/// full charge. `None` when no arc reaches the point.
pub fn shot_inputs(stand: [i32; 3], target: [i32; 3], through: [f64; 3]) -> Option<Vec<Input>> {
    let eye = crate::compiler::nav::eye_of(stand);
    let look = shot_look(eye, through)?;
    Some(vec![
        Input::hold(BOW),
        Input {
            stand: Some(stand),
            target: Some(json!({ "cell": target })),
            aim: Some(look),
            ..Input::of("look")
        },
        Input {
            ticks: Some(SHOT_DRAW_TICKS),
            ..Input::of("use-item").with_item(BOW)
        },
    ])
}

/// **The forms of the verbs §5 collapses** (spec-0150 §9): every form a
/// row of the table names, the key the `perform binding:` line counts it
/// under. A form the exported paths do not hold is counted zero.
pub const FORMS: &[&str] = &[
    "reach:walk",
    "reach:landing",
    "interact:block",
    "interact:box",
    "interact:area",
    "trigger:strike",
    "trigger:use-box",
    "trigger:use-block",
    "trigger:approach",
    "trigger:step",
    "trigger:strike-npc",
    "trigger:strike-assembly",
    "trigger:shot",
    "trigger:use-item",
    "expire:walk",
    "expire:seat",
    "when:wait",
    "when:place",
    "when:hand",
    "when:use",
    "when:shot",
    "when:touch",
    "ride:board",
    "ride:aboard",
    "ride:leave",
    "ride:stay",
    "collect:use-body",
];

/// **What the export wrote** (spec-0150 §9): per collapsed form, the steps
/// that are that form; the plays performed; the inputs by kind; the presses
/// asked of the click question (`DW1179`'s denominator).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Binding {
    /// Paths written.
    pub paths: usize,
    /// Steps, per form of [`FORMS`].
    #[serde(deserialize_with = "crate::compiler::check::statics::map")]
    pub forms: BTreeMap<crate::compiler::check::statics::Name, usize>,
    /// `perform` steps of a play.
    pub plays: usize,
    /// Inputs written, by kind.
    #[serde(deserialize_with = "crate::compiler::check::statics::map")]
    pub inputs: BTreeMap<crate::compiler::check::statics::Name, usize>,
    /// Presses of a collapsed verb asked of the click question.
    pub presses: usize,
    /// What the `when` steps give the bot to do.
    pub whens: Whens,
    /// What the steps wait for of a timeline's writes.
    pub given: super::given::Binding,
}

/// **What the `when` steps of the paths give the bot to do** (spec-0145
/// §5.2), each step counted once, by the first of these that it has.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Whens {
    /// Every `when` step.
    pub steps: usize,
    /// Those the bot strikes a wave's bodies at.
    pub fought: usize,
    /// The waves they name.
    pub waves: std::collections::BTreeSet<String>,
    /// Those with an input of the bot's.
    pub inputs: usize,
    /// Those bodies are placed for.
    pub placed: usize,
    /// Those with none of the three, that the story may meet on its own.
    pub waited: usize,
    /// Those with none of the three that waiting never meets, each with its
    /// path and why.
    pub unmet: Vec<String>,
}

impl Whens {
    fn add(&mut self, o: &Whens) {
        self.steps += o.steps;
        self.fought += o.fought;
        self.waves.extend(o.waves.iter().cloned());
        self.inputs += o.inputs;
        self.placed += o.placed;
        self.waited += o.waited;
        self.unmet.extend(o.unmet.iter().cloned());
    }

    /// **The `when binding:` line** `delvec build` prints, zeroes included.
    pub fn line(&self) -> String {
        format!(
            "when binding (spec-0145 §5.2): {} `when` step(s): {} fought ({} wave(s)), {} with an \
             input, {} with bodies placed, {} waited on; {} of {} give the bot nothing to do and \
             are never met by waiting{}",
            self.steps,
            self.fought,
            self.waves.len(),
            self.inputs,
            self.placed,
            self.waited,
            self.unmet.len(),
            self.steps,
            if self.unmet.is_empty() {
                String::new()
            } else {
                format!(": {}", self.unmet.join("; "))
            },
        )
    }
}

impl Binding {
    /// Count one form.
    pub fn form(&mut self, f: &'static str) {
        debug_assert!(FORMS.contains(&f), "{f} is a form of the table");
        *self.forms.entry(f).or_default() += 1;
    }

    /// Count a perform's inputs.
    pub fn inputs_of(&mut self, p: &Perform) {
        for s in &p.steps {
            *self.inputs.entry(s.kind).or_default() += 1;
        }
    }

    /// Fold another path's counts in.
    pub fn add(&mut self, o: &Binding) {
        self.paths += o.paths;
        self.plays += o.plays;
        self.presses += o.presses;
        self.whens.add(&o.whens);
        self.given.add(&o.given);
        for (k, v) in &o.forms {
            *self.forms.entry(k).or_default() += v;
        }
        for (k, v) in &o.inputs {
            *self.inputs.entry(k).or_default() += v;
        }
    }

    /// **The `perform binding:` line** `delvec build` prints, every form of
    /// the table named, zeroes included.
    pub fn line(&self) -> String {
        let forms: Vec<String> = FORMS
            .iter()
            .map(|f| format!("{f} {}", self.forms.get(f).copied().unwrap_or(0)))
            .collect();
        let present = FORMS
            .iter()
            .filter(|f| self.forms.get(*f).copied().unwrap_or(0) > 0)
            .count();
        let inputs: Vec<String> = self
            .inputs
            .iter()
            .map(|(k, v)| format!("{k} {v}"))
            .collect();
        format!(
            "perform binding (spec-0150 §9): {} verb step(s) and {} play step(s) written as \
             inputs on {} path(s); {present} of {} collapsed form(s) present ({}); {} input(s) \
             ({}); {} press(es) asked of the click question (DW1179)",
            self.forms.values().sum::<usize>(),
            self.plays,
            self.paths,
            FORMS.len(),
            forms.join(", "),
            self.inputs.values().sum::<usize>(),
            if inputs.is_empty() {
                "none".to_string()
            } else {
                inputs.join(", ")
            },
            self.presses,
        )
    }
}

delvewright_dsl::dw_code! {
    /// `DW1179` (spec-0150 §11): a press the engine answers two ways — a
    /// collapsed verb's own proof passes, and the click question finds, from
    /// the stance the route proof's leg ends at, a click that meets something
    /// else first, or no point of its target in reach.
    pub const DW_PRESS_DISAGREES: DwCode = DwCode::new("DW1179", ExitTier::Build, Kind::Engine);
}

/// **Where the story has moved or removed a body, step by step** (spec-0150
/// §3, *a body is where the story has it*): each `move-npc`, `move-actor`,
/// `despawn-npc` and `despawn-actor` line the path fires in a bundle it can
/// date — an objective's completion (at that objective's step) or a trigger
/// the path performs (at its step), nested lists after their parent — as
/// `(step, body, where)`, `where` the cell the walk ends on (`None`: the
/// body is gone), in step order. A line the path does not fire, or fires
/// where no step dates it, moves nothing here: the body stays at its mark.
/// A move is taken as arrived by the next step.
pub(crate) fn story_moves(
    plan: &Plan,
    firing: &PathFiring,
    moves: &[crate::compiler::nav::MovePlan],
    actor_moves: &[crate::compiler::nav::ActorMovePlan],
) -> Vec<(usize, String, Option<[i32; 3]>)> {
    use delvewright_dsl::{EffectRootOwner, QuestEffect, Verb};
    fn walk<'e>(list: &'e [QuestEffect], base: &str, out: &mut Vec<(String, &'e QuestEffect)>) {
        for (i, e) in list.iter().enumerate() {
            let path = format!("{base}/{i}");
            out.push((path.clone(), e));
            for (seg, _, nested) in e.nested_effect_lists_labeled() {
                if !matches!(seg.as_str(), "on_respawn" | "on_rest" | "on_caught") {
                    walk(nested, &format!("{path}/{seg}"), out);
                }
            }
        }
    }
    let mut out: Vec<(usize, String, Option<[i32; 3]>)> = Vec::new();
    delvewright_dsl::for_each_effect_root(plan.campaign, &mut |site, list| {
        let step = match &site.owner {
            EffectRootOwner::ObjectiveComplete { objective, .. } => {
                firing.obj_step.get(*objective).copied()
            }
            EffectRootOwner::Trigger(t) => firing.trigger_step.get(t.id.as_str()).copied(),
            _ => None,
        };
        let Some(step) = step else {
            return;
        };
        let mut lines = Vec::new();
        walk(list, &site.path, &mut lines);
        for (pointer, e) in lines {
            if !firing.fired.contains(&pointer) {
                continue;
            }
            let row = match &e.verb {
                Verb::MoveNpc { npc, to, .. } => moves
                    .iter()
                    .find(|m| m.npc == npc.as_str() && m.to == *to)
                    .map(|m| (npc.as_str().to_string(), Some(m.target))),
                Verb::MoveActor { actor, to, .. } => actor_moves
                    .iter()
                    .find(|m| m.actor == actor.as_str() && m.to == *to)
                    .map(|m| (actor.as_str().to_string(), Some(m.target))),
                Verb::DespawnNpc { npc } => Some((npc.as_str().to_string(), None)),
                Verb::DespawnActor { actor, .. } => Some((actor.as_str().to_string(), None)),
                _ => None,
            };
            if let Some((body, at)) = row {
                let again = firing.pressed_again(&pointer);
                let first = match &site.owner {
                    EffectRootOwner::Trigger(t) => {
                        firing.press_step(t.id.as_str(), &pointer).unwrap_or(step)
                    }
                    _ => step,
                };
                for s in std::iter::once(first).chain(again.iter().copied()) {
                    out.push((s, body.clone(), at));
                }
            }
        }
    });
    // Stable: lines of one step keep the order they fire in.
    out.sort_by_key(|(step, _, _)| *step);
    out
}

/// **What the engine stands when step `i` is made**: `standing`
/// with every body the story has moved by then — its body, its dialogue
/// box, its answer box — stood where the move left it, and every body it
/// has removed taken out.
pub fn standing_at(
    plan: &Plan,
    standing: &[crate::compiler::click::Target],
    story: &[(usize, String, Option<[i32; 3]>)],
    i: usize,
) -> Vec<crate::compiler::click::Target> {
    use crate::compiler::click::{BoxOwner, Thing};
    use delvewright_dsl::BodyRef;
    let mut now: BTreeMap<&str, Option<[i32; 3]>> = BTreeMap::new();
    for (step, body, at) in story {
        if *step < i {
            now.insert(body.as_str(), *at);
        }
    }
    if now.is_empty() {
        return standing.to_vec();
    }
    let c = plan.campaign;
    let mark = |id: &str| -> Option<[i32; 3]> {
        c.npcs
            .content
            .npcs
            .iter()
            .find(|n| n.id.as_str() == id)
            .and_then(|n| plan.body_point(BodyRef::Npc(n)))
            .or_else(|| {
                c.quests
                    .content
                    .actors
                    .iter()
                    .find(|a| a.id.as_str() == id)
                    .and_then(|a| plan.body_point(BodyRef::Actor(a)))
            })
    };
    let owner_of = |t: &Thing| -> Option<String> {
        match t {
            Thing::Body(id) => Some(id.clone()),
            Thing::Box {
                tag,
                owner: BoxOwner::Dialogue,
            } => c
                .npcs
                .content
                .npcs
                .iter()
                .find(|n| {
                    *tag == format!(
                        "dw_npc_{}",
                        crate::compiler::plan::safe_local(n.id.as_str())
                    )
                })
                .map(|n| n.id.as_str().to_string()),
            Thing::Box {
                tag,
                owner: BoxOwner::Answer,
            } => c
                .quests
                .content
                .actors
                .iter()
                .find(|a| *tag == crate::compiler::bodies::answer_box_tag(a.id.as_str()))
                .map(|a| a.id.as_str().to_string()),
            _ => None,
        }
    };
    standing
        .iter()
        .filter_map(|t| {
            let Some(id) = owner_of(&t.thing) else {
                return Some(t.clone());
            };
            match (now.get(id.as_str()), mark(&id)) {
                (None, _) => Some(t.clone()),
                (Some(None), _) => None,
                (Some(Some(to)), Some(from)) => {
                    let d = [0, 1, 2].map(|k| f64::from(to[k] - from[k]));
                    let mut moved = t.clone();
                    moved.bx.lo = [0, 1, 2].map(|k| t.bx.lo[k] + d[k]);
                    moved.bx.hi = [0, 1, 2].map(|k| t.bx.hi[k] + d[k]);
                    Some(moved)
                }
                (Some(Some(_)), None) => Some(t.clone()),
            }
        })
        .collect()
}

/// **What the export of one path reads** (spec-0150 §5): the world, the
/// path's walked steps and the legs the route proof walked into them, and
/// everything the engine stands at its mark.
pub struct Ctx<'a> {
    /// The plan.
    pub plan: &'a Plan<'a>,
    /// The assembled world.
    pub world: &'a crate::compiler::nav::World,
    /// The path's slug, for a message.
    pub slug: &'a str,
    /// The walked steps.
    pub walked: &'a [Step],
    /// The legs the route proof walked on this path.
    pub routes: &'a [crate::compiler::nav::LegRoute],
    /// What the engine stands ([`crate::compiler::click::standing`]).
    pub standing: Vec<crate::compiler::click::Target>,
    /// Where the story has moved or removed a body ([`story_moves`]).
    pub story: Vec<(usize, String, Option<[i32; 3]>)>,
    /// The assembled blocks, where the caller has them: what a click's ray
    /// crosses ([`Ctx::crosses`]).
    pub blocks: Option<&'a crate::compiler::blockstate::BlockMap>,
}

impl<'a> Ctx<'a> {
    /// The context of one path.
    pub fn new(
        plan: &'a Plan<'a>,
        world: &'a crate::compiler::nav::World,
        slug: &'a str,
        walked: &'a [Step],
        routes: &'a [crate::compiler::nav::LegRoute],
    ) -> Self {
        Ctx {
            plan,
            world,
            slug,
            walked,
            routes,
            standing: crate::compiler::click::standing(plan),
            story: Vec::new(),
            blocks: None,
        }
    }

    /// The same context, the assembled blocks read ([`Ctx::crosses`]).
    #[must_use]
    pub fn with_blocks(mut self, blocks: &'a crate::compiler::blockstate::BlockMap) -> Self {
        self.blocks = Some(blocks);
        self
    }

    /// **The blocks a click's ray crosses whose outline is not their cell**
    /// (spec-0150 §3, `crosses`): each cell the line from `eye` to `aim`
    /// passes, or passes within a tenth of a block of, but the target's own,
    /// holding a block other than air whose outline is not the whole cell,
    /// with that outline in world points — what the client's pick meets
    /// there, which the bot library's collision shapes are not. `None` when
    /// there is none, or the blocks are not read.
    pub fn crosses(
        &self,
        w: &crate::compiler::nav::World,
        eye: crate::compiler::click::Eye,
        aim: [f64; 3],
        target: &crate::compiler::click::Target,
    ) -> Option<Value> {
        let blocks = self.blocks?;
        let e = eye.point(w);
        // A block target's own cell is stated by its `outline`; a body's
        // cells are crossed like any other.
        let own = match target.thing {
            crate::compiler::click::Thing::Block(c) => vec![c],
            _ => Vec::new(),
        };
        let d = [aim[0] - e[0], aim[1] - e[1], aim[2] - e[2]];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        let steps = (len / 0.05).ceil().max(1.0) as i32;
        let mut cells: std::collections::BTreeSet<[i32; 3]> = std::collections::BTreeSet::new();
        for k in 0..=steps {
            let f = f64::from(k) / f64::from(steps);
            let p = [0, 1, 2].map(|i| e[i] + d[i] * f);
            for dx in [-0.1, 0.0, 0.1] {
                for dy in [-0.1, 0.0, 0.1] {
                    for dz in [-0.1, 0.0, 0.1] {
                        cells.insert([
                            (p[0] + dx).floor() as i32,
                            (p[1] + dy).floor() as i32,
                            (p[2] + dz).floor() as i32,
                        ]);
                    }
                }
            }
        }
        let rows: Vec<Value> = cells
            .into_iter()
            .filter(|c| !own.contains(c))
            .filter_map(|c| {
                let state = blocks.get(&c)?.as_str();
                if state == "minecraft:air" || state.starts_with("minecraft:air[") {
                    return None;
                }
                let t = crate::compiler::click::Target::pressed(c, state);
                let boxes = &t.pressed.as_ref()?.boxes;
                let whole = boxes.len() == 1 && boxes[0] == crate::compiler::nav::BodyBox::block(c);
                (!whole).then(|| json!({ "cell": c, "outline": outline_json(boxes) }))
            })
            .collect();
        (!rows.is_empty()).then_some(Value::Array(rows))
    }

    /// The same context, the story's moves of its bodies read ([`story_moves`]).
    #[must_use]
    pub fn with_story(mut self, story: Vec<(usize, String, Option<[i32; 3]>)>) -> Self {
        self.story = story;
        self
    }

    /// **What the engine stands when step `i` is made** ([`standing_at`]).
    fn standing_at(&self, i: usize) -> Vec<crate::compiler::click::Target> {
        standing_at(self.plan, &self.standing, &self.story, i)
    }

    /// The leg the route proof walked into step `i`.
    fn leg(&self, i: usize) -> Option<&crate::compiler::nav::LegRoute> {
        self.routes.iter().rev().find(|l| l.to_step == i)
    }

    /// The stance the leg into step `i` ends at: a walked position.
    pub fn stance(&self, i: usize) -> Option<[i32; 3]> {
        self.leg(i).and_then(|l| l.cells.last().copied())
    }

    /// The world step `i`'s leg was proven in.
    fn leg_world(&self, i: usize) -> Option<crate::compiler::nav::World> {
        self.leg(i).and_then(|l| l.proven_world(self.world))
    }

    /// The vehicle the party sits in at step `i`, and the medium cell it
    /// sits at: the last positioned step before `i` is a ride that stays.
    pub fn seat(
        &self,
        i: usize,
    ) -> Option<(&'a crate::compiler::nav::vehicle::VehiclePlan, [i32; 3])> {
        let prev = self.walked[..i].iter().rev().find(|s| s.pos().is_some())?;
        let Step::Ride {
            vehicle_id,
            stays: true,
            transport,
            ..
        } = prev
        else {
            return None;
        };
        let v = self
            .plan
            .vehicles
            .iter()
            .find(|v| v.id == *vehicle_id && v.body == 0)?;
        Some((v, *transport))
    }

    /// How a message names step `i`.
    fn words(&self, i: usize, what: &str) -> String {
        format!("step {i} of `{}` ({what})", self.slug)
    }

    /// The scene a press of step `i` is made in: everything standing, but
    /// the box set aside while it is made.
    fn scene<'w>(
        &self,
        w: &'w crate::compiler::nav::World,
        standing: &[crate::compiler::click::Target],
        aside: Option<&str>,
    ) -> crate::compiler::click::Scene<'w> {
        crate::compiler::click::scene_at(w, standing, aside)
    }

    /// **Where a press of step `i` is made from, and what its click meets
    /// there** — the one answer the export and the waypoint export read.
    ///
    /// On foot the eye is the stance the route proof's leg into the step
    /// ends at; where a click from it does not meet the target first, it is
    /// the stance the click question finds for it ([`click::stance`]) over
    /// the cells that leg's world walks to from there, nearest that end — the
    /// one rule a play's act is placed by (spec-0147 §5.3). From a seat it is
    /// the rider's eye. `None` for a step that is no press, or is carried to
    /// with no walked leg and no seat.
    fn resolve(&self, i: usize, step: &Step) -> Option<Resolved> {
        use crate::compiler::click::{self, Eye, Input as Click};
        let standing = self.standing_at(i);
        let (kind, target, aside) = click::press_target(self.plan, &standing, step)?;
        let world = self.leg_world(i);
        let w = world.as_ref().unwrap_or(self.world);
        let strike = matches!(
            kind,
            "strike" | "strike-npc" | "strike-assembly" | "strike-actor"
        );
        let input = if strike { Click::Strike } else { Click::Use };
        let scene = self.scene(w, &standing, aside.as_deref());
        let (eye, stand, aboard, verdict) = match (self.stance(i), self.seat(i)) {
            (Some(c), _) => {
                let v = click::meets(&scene, Eye::Foot(c), &target, input);
                if v.meets() {
                    (Eye::Foot(c), Some(c), None, v)
                } else {
                    match click::stance(&scene, &target, input, &w.walk_region(&[c]), c) {
                        Ok(found) => (
                            Eye::Foot(found.stance),
                            Some(found.stance),
                            None,
                            click::Verdict::Meets { aim: found.aim },
                        ),
                        Err(_) => (Eye::Foot(c), Some(c), None, v),
                    }
                }
            }
            (None, Some((v, m))) => {
                let e = v.rider_eye(w, m)?;
                let verdict = click::meets(&scene, Eye::At(e), &target, input);
                (Eye::At(e), None, Some(v.id.clone()), verdict)
            }
            // Carried to it, with no walked leg and no seat: nothing the
            // export can stand the click on.
            (None, None) => return None,
        };
        Some(Resolved {
            kind,
            target,
            world,
            eye,
            stand,
            aboard,
            verdict,
            strike,
        })
    }

    /// **The press steps made from a stance other than the end of the leg
    /// into them** ([`Self::resolve`]), as `(step, stance)` in path order:
    /// the positions the waypoint export walks to in place of those ends
    /// ([`crate::compiler::nav::exported_legs`]).
    ///
    /// **The press proof of the path** (`DW0426`): every press step a walked
    /// leg or a seat makes — an `interact`, a click trigger, a `collect` got
    /// by a use on a body — is made from a stance whose click meets its
    /// target first, the one question the export asks of it; a press from
    /// whose stance nothing reaches the target, or something else standing
    /// takes the click first, is one no player can make.
    pub fn relocated(&self) -> Result<Vec<(usize, [i32; 3])>, Failure> {
        let mut out = Vec::new();
        for (i, s) in self.walked.iter().enumerate() {
            let Some(r) = self.resolve(i, s) else {
                continue;
            };
            if !r.verdict.meets() {
                return Err(unmade(&self.words(i, r.kind), &r, self.world));
            }
            if let Some(stand) = r.stand
                && Some(stand) != self.stance(i)
            {
                out.push((i, stand));
            }
        }
        Ok(out)
    }

    /// **A bonfire's press, where its block reports its own** (spec-0117, a
    /// rest that stays a step kind of its own, spec-0150 §5): a use on the
    /// block in `at` holding `block`, made from the stance the click question
    /// finds over the cells walked to from where step `after` is made,
    /// nearest the block — aimed at a face the use takes effect on. A rest is
    /// laid between walked steps with no leg of its own; the bot walks to the
    /// stance from the rest's place. `DW1179` when no stance meets a face the
    /// use takes effect on.
    pub fn rest_press(
        &self,
        after: Option<usize>,
        index: usize,
        at: [i32; 3],
        block: &str,
        b: &mut Binding,
    ) -> Result<Input, Failure> {
        use crate::compiler::click::{self, Eye, Input as Click, Target, Verdict};
        let target = Target::pressed(at, block);
        let words = format!("the rest at bonfire {index} of `{}`", self.slug);
        b.presses += 1;
        let seed = after.and_then(|i| self.stance(i).or_else(|| self.walked[i].pos()));
        let walk = seed.map_or_else(Default::default, |c| self.world.walk_region(&[c]));
        let scene = self.scene(self.world, &self.standing, None);
        let (eye, stand, verdict) = match click::stance(&scene, &target, Click::Use, &walk, at) {
            Ok(c) => (
                Eye::Foot(c.stance),
                Some(c.stance),
                Verdict::Meets { aim: c.aim },
            ),
            Err(no) => match no.tried {
                Some((c, v)) => (Eye::Foot(c), Some(c), v),
                None => (Eye::Foot(at), None, Verdict::OutOfReach),
            },
        };
        let mut act = press_of(
            self.plan, self.world, eye, stand, None, &target, verdict, false, &words,
        )?
        .act;
        act.crosses = act
            .aim
            .and_then(|a| self.crosses(self.world, eye, a, &target));
        Ok(act)
    }

    /// **The click of a press step**, asked of the one click question from
    /// where the body is when it is made ([`Self::resolve`]). `Ok(None)` for
    /// a step that is no press.
    pub fn press(&self, i: usize, step: &Step, b: &mut Binding) -> Result<Option<Press>, Failure> {
        let Some(r) = self.resolve(i, step) else {
            return Ok(None);
        };
        b.presses += 1;
        let w = r.world.as_ref().unwrap_or(self.world);
        let words = self.words(i, r.kind);
        let mut p = press_of(
            self.plan, w, r.eye, r.stand, r.aboard, &r.target, r.verdict, r.strike, &words,
        )?;
        p.act.crosses = p.act.aim.and_then(|a| self.crosses(w, r.eye, a, &r.target));
        Ok(Some(p))
    }
}

/// What [`Ctx::resolve`] answers of one press step.
#[derive(serde::Serialize)]
struct Resolved {
    kind: &'static str,
    target: crate::compiler::click::Target,
    world: Option<crate::compiler::nav::World>,
    eye: crate::compiler::click::Eye,
    stand: Option<[i32; 3]>,
    aboard: Option<String>,
    verdict: crate::compiler::click::Verdict,
    strike: bool,
}

/// **A press, as the export makes it**: the act, with its stance, target,
/// point and face; the stance it is walked to, where it is walked to.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Press {
    /// The act.
    pub act: Input,
    /// The stance, when the act is made on foot.
    pub stand: Option<[i32; 3]>,
}

/// **The act a press is, from the click question's verdict** — `DW1179`
/// when the verdict is anything but a click that meets its target first:
/// the verb's own proof passed, so the engine disagrees with itself.
#[allow(clippy::too_many_arguments)]
pub fn press_of(
    plan: &Plan,
    w: &crate::compiler::nav::World,
    eye: crate::compiler::click::Eye,
    stand: Option<[i32; 3]>,
    aboard: Option<String>,
    target: &crate::compiler::click::Target,
    verdict: crate::compiler::click::Verdict,
    strike: bool,
    words: &str,
) -> Result<Press, Failure> {
    use crate::compiler::click::{Thing, lands_on};
    let disagree = |why: String| disagreement(words, &why);
    let aim = met(&verdict, target, stand, words).map_err(|mut f| {
        let e = round3(eye.point(w));
        f.message = format!(
            "{} (the eye at {e:?}; the target's box {:?}..{:?})",
            f.message,
            round3(target.bx.lo),
            round3(target.bx.hi)
        );
        f
    })?;
    // An eye inside a body's box picks it at once (the pick keeps an entity
    // whose box holds the eye): the point is the one aimed at. A block is
    // never clicked from inside its own cell.
    let (point, face) = match lands_on(w, eye, target, aim) {
        Some(l) => l,
        None if !matches!(target.thing, Thing::Block(_)) => (aim, "up"),
        None => {
            return Err(disagree(format!(
                "aims at {} from inside its cell",
                target.thing.describe()
            )));
        }
    };
    let mut act = Input {
        stand,
        aim: Some(point),
        aboard,
        ..Input::default()
    };
    match &target.thing {
        Thing::Block(cell) => {
            if strike {
                return Err(disagree(format!(
                    "aims a blow at the block at {cell:?}, and a blow on a block is no input \
                     of the alphabet"
                )));
            }
            act.kind = "use-block";
            act.target = Some(match &target.pressed {
                Some(p) => {
                    let mut v = json!({ "cell": cell, "outline": outline_json(&p.boxes) });
                    if let Some(open) = delvewright_dsl::blockshape::hand_leaf_open(&p.state) {
                        v["open"] = json!(open);
                    }
                    v
                }
                None => json!({ "cell": cell }),
            });
            act.face = Some(face);
        }
        thing => {
            act.kind = if strike { "strike-body" } else { "use-body" };
            act.target = Some(body_of(plan, thing, target, point)?.to_json());
        }
    }
    Ok(Press { act, stand })
}

/// **A block's outline as the export states it** (spec-0150 §2.1): its
/// boxes in world points, each `{lo, hi}` — what the client's pick meets,
/// which the bot's library does not hold for a block with no collision.
pub fn outline_json(boxes: &[crate::compiler::nav::BodyBox]) -> Value {
    Value::Array(
        boxes
            .iter()
            .map(|b| json!({ "lo": round3(b.lo), "hi": round3(b.hi) }))
            .collect(),
    )
}

/// `DW0426` for a press no player can make: no stance of the walk clicks
/// its target first — naming the press, the stance tried and what its click
/// meets.
fn unmade(words: &str, r: &Resolved, world: &crate::compiler::nav::World) -> Failure {
    let w = r.world.as_ref().unwrap_or(world);
    Failure {
        code: crate::compiler::pressable::DW_TRIGGER_UNPRESSABLE,
        message: format!(
            "{words}: no cell the party walks to makes this press on {}. From {} (the eye at \
             {:?}) the click meets {}, and no other cell the party walks to from there clicks \
             it first. A player cannot make this press. Prescription: put {} within reach and \
             sight of a cell the party stands on, or move what stands in front of it",
            r.target.thing.describe(),
            r.stand
                .map_or_else(|| "the seat".to_string(), |c| format!("{c:?}")),
            round3(r.eye.point(w)),
            r.verdict.describe(&r.target),
            r.target.thing.describe(),
        ),
    }
}

/// `DW1179`, naming the press and what the click question answered.
fn disagreement(words: &str, why: &str) -> Failure {
    Failure {
        code: DW_PRESS_DISAGREES,
        message: format!(
            "{words}: the verb's own proof passes, and the click question {why}. The engine \
             answers one press two ways. This is a compiler bug; stop and escalate"
        ),
    }
}

/// **The point a press is aimed at, when the click question agrees with the
/// verb's own proof**: a click that meets its target first. Anything else —
/// something met first, nothing in reach, nothing in sight — is `DW1179`.
pub fn met(
    verdict: &crate::compiler::click::Verdict,
    target: &crate::compiler::click::Target,
    stand: Option<[i32; 3]>,
    words: &str,
) -> Result<[f64; 3], Failure> {
    match verdict {
        crate::compiler::click::Verdict::Meets { aim } => Ok(*aim),
        other => Err(disagreement(
            words,
            &format!(
                "finds that a click on {} from {} meets {}",
                target.thing.describe(),
                stand.map_or_else(|| "the seat".to_string(), |c| format!("{c:?}")),
                other.describe(target)
            ),
        )),
    }
}

/// The entity every click box the engine stands is.
pub const ENGINE_BOX: &str = "minecraft:interaction";

/// The selector of the engine's click box that wears `tag`.
pub fn engine_box_selector(tag: &str) -> String {
    format!("@e[type={ENGINE_BOX},tag={tag}]")
}

/// **The body an entity press acts on** (spec-0150 §3): a box the engine
/// stands is an `interaction` entity by its tag; an area's tile, the one the
/// click lands in; an actor's or an NPC's body, by the selector the engine
/// writes it with.
fn body_of(
    plan: &Plan,
    thing: &crate::compiler::click::Thing,
    target: &crate::compiler::click::Target,
    point: [f64; 3],
) -> Result<BodyAt, Failure> {
    use crate::compiler::click::Thing;
    use crate::compiler::nav::BodyBox;
    Ok(match thing {
        Thing::Box { tag, .. } => BodyAt {
            selector: engine_box_selector(tag),
            kind: ENGINE_BOX.to_string(),
            bx: target.bx,
        },
        Thing::Area(lo, hi) => {
            let p = plan
                .presses()
                .iter()
                .find(|p| p.area.as_ref().is_some_and(|a| a.region == (*lo, *hi)));
            let tiles: Vec<BodyBox> = p
                .and_then(|p| p.area.as_ref())
                .map(|a| {
                    a.tiles
                        .iter()
                        .map(|t| {
                            let (lo, hi) = t.aabb();
                            BodyBox { lo, hi }
                        })
                        .collect()
                })
                .unwrap_or_default();
            let gap = |b: &BodyBox| -> f64 {
                (0..3)
                    .map(|i| {
                        (b.lo[i] - point[i])
                            .max(point[i] - b.hi[i])
                            .max(0.0)
                            .powi(2)
                    })
                    .sum()
            };
            let tile = tiles
                .iter()
                .min_by(|a, b| gap(a).total_cmp(&gap(b)))
                .copied()
                .unwrap_or(target.bx);
            BodyAt {
                selector: engine_box_selector(p.map_or("dw_area", |p| p.tag.as_str())),
                kind: ENGINE_BOX.to_string(),
                bx: tile,
            }
        }
        Thing::Body(id) => {
            let c = plan.campaign;
            let kind = c
                .quests
                .content
                .actors
                .iter()
                .find(|a| a.id.as_str() == id)
                .map(crate::compiler::nav::actor_body_entity)
                .or_else(|| {
                    c.npcs
                        .content
                        .npcs
                        .iter()
                        .find(|n| n.id.as_str() == id)
                        .map(crate::compiler::nav::npc_body_entity)
                })
                .unwrap_or_default();
            let selector = crate::compiler::authored::names::expand(
                plan,
                crate::compiler::authored::names::NameKind::Body,
                id,
            )
            .map_err(|why| Failure {
                code: DW_PRESS_DISAGREES,
                message: format!(
                    "the body `{id}` a press acts on has no selector the engine writes: {why}. \
                     This is a compiler bug; stop and escalate"
                ),
            })?;
            BodyAt {
                selector,
                kind,
                bx: target.bx,
            }
        }
        Thing::Block(_) => unreachable!("a block is acted on by its cell"),
    })
}

/// **The keys a `perform` step keeps from the step it re-states** (spec-0150
/// §3): those every positioned step carries where they apply.
pub const KEPT: &[&str] = &[
    "census",
    "cutscene_seconds",
    "en_route_cutscene_seconds",
    "race_wait_ticks",
    "keep_out",
    "transport",
    "pursuers",
    "fights",
    "unmet",
];

/// A string member of a step's export.
fn str_of<'v>(v: &'v Value, k: &str) -> Option<&'v str> {
    v.get(k).and_then(Value::as_str)
}

/// A cell member of a step's export.
fn cell_of(v: &Value, k: &str) -> Option<[i32; 3]> {
    serde_json::from_value(v.get(k)?.clone()).ok()
}

/// A point member of a step's export.
fn point_of(v: &Value, k: &str) -> Option<[f64; 3]> {
    serde_json::from_value(v.get(k)?.clone()).ok()
}

/// **Re-state step `i` of the path as a `perform` step** (spec-0150 §5),
/// when its kind collapses: `old` is the step as the format before wrote it,
/// whose resolved members (a stance a proof fixed, a row's point) are read
/// back rather than resolved twice. `Ok(None)` for a kind that stays.
pub fn restate(
    ctx: &Ctx<'_>,
    i: usize,
    step: &Step,
    old: &Value,
    crouched: bool,
    b: &mut Binding,
) -> Result<Option<Perform>, Failure> {
    let mut forms: Vec<&'static str> = Vec::new();
    let go_to = |c: Option<[i32; 3]>| -> Vec<Input> { c.map(Input::go).into_iter().collect() };
    let p = match step {
        Step::Reach { objective_id, .. } => {
            let landing = old
                .get("completed_on_landing")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let steps = if landing {
                Vec::new()
            } else {
                go_to(ctx.stance(i))
            };
            forms.push(if steps.is_empty() {
                "reach:landing"
            } else {
                "reach:walk"
            });
            Perform::verb("reach", objective_id, steps, vec![complete(objective_id)])
        }
        Step::Interact {
            objective_id,
            requires_item,
            area,
            ..
        } => {
            let Some(press) = ctx.press(i, step, b)? else {
                return Ok(None);
            };
            forms.push(match (&press.act.kind, area) {
                (_, Some(_)) => "interact:area",
                (&"use-block", None) => "interact:block",
                _ => "interact:box",
            });
            let mut steps = go_to(press.stand);
            let mut act = press.act;
            if let Some(item) = requires_item {
                act = act.with_item(item);
            }
            steps.push(act);
            Perform::verb(
                "interact",
                objective_id,
                steps,
                vec![complete(objective_id)],
            )
        }
        Step::Trigger {
            trigger_id,
            on,
            pos,
            item,
            held,
            ..
        } => {
            let stand = cell_of(old, "stand").or_else(|| ctx.stance(i));
            let steps = match *on {
                "approach" | "step" => {
                    forms.push(if *on == "step" {
                        "trigger:step"
                    } else {
                        "trigger:approach"
                    });
                    go_to(stand)
                }
                "use-item" => {
                    forms.push("trigger:use-item");
                    let mut s = go_to(stand);
                    s.push(Input {
                        ticks: Some(USE_ITEM_HOLD_TICKS),
                        ..Input::of("use-item").with_item(item.as_deref().unwrap_or_default())
                    });
                    s
                }
                "shot" => {
                    forms.push("trigger:shot");
                    let Some(at) = stand else {
                        return Err(Failure {
                            code: DW_PRESS_DISAGREES,
                            message: format!(
                                "{}: the shot's proof fixed no stance to loose it from. This is \
                                 a compiler bug; stop and escalate",
                                ctx.words(i, "shot")
                            ),
                        });
                    };
                    let centre = pos.map(|c| f64::from(c) + 0.5);
                    let shot = shot_inputs(at, *pos, centre).ok_or_else(|| Failure {
                        code: DW_PRESS_DISAGREES,
                        message: format!(
                            "{}: the shot's proof passes from {at:?}, and no low arc of a \
                             full-drawn arrow reaches the target's centre {centre:?} from its \
                             eye. This is a compiler bug; stop and escalate",
                            ctx.words(i, "shot")
                        ),
                    })?;
                    let mut s = go_to(Some(at));
                    s.extend(shot);
                    s
                }
                _ => {
                    let Some(press) = ctx.press(i, step, b)? else {
                        return Ok(None);
                    };
                    forms.push(match (*on, press.act.kind) {
                        ("strike-npc", _) => "trigger:strike-npc",
                        ("strike-assembly", _) => "trigger:strike-assembly",
                        (_, "use-block") => "trigger:use-block",
                        (_, "use-body") => "trigger:use-box",
                        _ => "trigger:strike",
                    });
                    let mut s = if *held {
                        Vec::new()
                    } else {
                        go_to(press.stand.or(stand))
                    };
                    s.push(press.act);
                    s
                }
            };
            Perform::verb("trigger", trigger_id, steps, vec![fired(trigger_id)])
        }
        Step::Expire {
            objective_id,
            wait_ticks,
            aboard,
            ..
        } => {
            let steps = match aboard {
                Some(_) => Vec::new(),
                None => go_to(cell_of(old, "stand")),
            };
            forms.push(if aboard.is_some() {
                "expire:seat"
            } else {
                "expire:walk"
            });
            Perform::verb(
                "expire",
                objective_id,
                steps,
                vec![expired(objective_id, *wait_ticks)],
            )
        }
        Step::When { of, hand, .. } => {
            let mut before: Vec<Input> = Vec::new();
            let mut last: Vec<Input> = Vec::new();
            let own = cell_of(old, "stand");
            for row in old
                .get("sets")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let Some(cell) = cell_of(row, "cell") else {
                    continue;
                };
                let lapses = str_of(row, "hold").is_some_and(|h| h.starts_with("lapses="));
                let at = cell_of(row, "stand");
                let from = at.or(own);
                let made: Vec<Input> = match str_of(row, "input") {
                    Some("touch") => {
                        forms.push("when:touch");
                        continue;
                    }
                    Some("shot") => {
                        forms.push("when:shot");
                        let (Some(s), Some(through)) = (from, point_of(row, "aim")) else {
                            continue;
                        };
                        let mut v = go_to(at);
                        v.extend(shot_inputs(s, cell, through).ok_or_else(|| Failure {
                            code: DW_PRESS_DISAGREES,
                            message: format!(
                                "{}: the shot's proof passes from {s:?}, and no low arc of a \
                                 full-drawn arrow reaches {through:?} from its eye. This is a \
                                 compiler bug; stop and escalate",
                                ctx.words(i, "a `when` row's shot")
                            ),
                        })?);
                        v
                    }
                    _ => {
                        forms.push("when:use");
                        let Some(s) = from else {
                            continue;
                        };
                        let target = crate::compiler::click::Target::pressed(
                            cell,
                            str_of(row, "block").unwrap_or_default(),
                        );
                        let w = ctx.world;
                        b.presses += 1;
                        let eye = crate::compiler::click::Eye::Foot(s);
                        let verdict = crate::compiler::click::meets(
                            &ctx.scene(w, &ctx.standing_at(i), None),
                            eye,
                            &target,
                            crate::compiler::click::Input::Use,
                        );
                        let mut press = press_of(
                            ctx.plan,
                            w,
                            eye,
                            Some(s),
                            None,
                            &target,
                            verdict,
                            false,
                            &ctx.words(i, "a `when` row's use"),
                        )?;
                        press.act.crosses =
                            press.act.aim.and_then(|a| ctx.crosses(w, eye, a, &target));
                        let mut v = go_to(at);
                        v.push(press.act);
                        v
                    }
                };
                if lapses && at.is_none() {
                    last.extend(made);
                } else {
                    before.extend(made);
                }
            }
            let mut steps = before;
            if let Some(s) = own {
                forms.push("when:place");
                steps.push(Input::go(s));
            }
            if let Some(h) = hand {
                forms.push("when:hand");
                steps.push(Input::hold(h));
            }
            if steps.is_empty() && last.is_empty() {
                forms.push("when:wait");
            }
            steps.extend(last);
            let pass = match of {
                WhenOf::Objective(id) => complete(id),
                WhenOf::Trigger(id) => fired_when(id, fires_once(ctx.plan, id)),
            };
            Perform::verb("when", of.id(), steps, vec![pass])
        }
        Step::Ride {
            vehicle_id,
            kind,
            pos,
            medium,
            rate,
            transport,
            steering_item,
            body,
            boards,
            stays,
        } => {
            let mut steps = Vec::new();
            if *boards {
                forms.push("ride:board");
                steps.push(Input::go(*pos));
                if let Some(item) = steering_item {
                    steps.push(Input::hold(item));
                }
                steps.push(mount(ctx, i, vehicle_id, kind, *pos, body)?);
            } else {
                forms.push("ride:aboard");
            }
            steps.push(Input {
                stand: medium.last().copied(),
                medium: Some(medium.clone()),
                rate: Some(*rate),
                aboard: Some(vehicle_id.clone()),
                ..Input::of("go")
            });
            if *stays {
                forms.push("ride:stay");
            } else {
                forms.push("ride:leave");
                steps.push(Input {
                    aboard: Some(vehicle_id.clone()),
                    ..Input::of("dismount")
                });
                steps.push(Input {
                    landing: true,
                    ..Input::go(*transport)
                });
            }
            Perform::verb("ride", vehicle_id, steps, Vec::new())
        }
        Step::Collect {
            objective_id,
            item,
            gathered: true,
            dropped: None,
            ..
        } => {
            let Some((tool, _)) = crate::compiler::bodies::use_yielding(item) else {
                return Ok(None);
            };
            let Some(press) = ctx.press(i, step, b)? else {
                return Ok(None);
            };
            forms.push("collect:use-body");
            let mut steps = go_to(press.stand);
            let mut act = press.act.with_item(tool);
            let it = delvewright_dsl::ns_item(item);
            act.yields = Some(json!({ "item": it, "count": 1, "give": format!("{it} 1") }));
            steps.push(act);
            Perform::verb("collect", objective_id, steps, vec![complete(objective_id)])
        }
        _ => return Ok(None),
    };
    let mut p = p;
    if crouched {
        p.steps = crouch_legs(p.steps);
    }
    forms.sort_unstable();
    forms.dedup();
    for f in forms {
        b.form(f);
    }
    b.inputs_of(&p);
    Ok(Some(p))
}

/// **A ride's `mount`** (spec-0150 §2): from the boarding cell, a use on the
/// vehicle's body at its mark, asked of the click question.
fn mount(
    ctx: &Ctx<'_>,
    i: usize,
    vehicle_id: &str,
    kind: &'static str,
    board: [i32; 3],
    body: &[[i32; 3]],
) -> Result<Input, Failure> {
    use crate::compiler::click::{Eye, Input as Click, Target, Thing, meets};
    let v = ctx
        .plan
        .vehicles
        .iter()
        .find(|v| v.id == vehicle_id && v.body == 0)
        .ok_or_else(|| Failure {
            code: DW_PRESS_DISAGREES,
            message: format!(
                "{}: the ride boards `{vehicle_id}`, which stands no body. This is a compiler \
                 bug; stop and escalate",
                ctx.words(i, "ride")
            ),
        })?;
    let owned = ctx.leg_world(i);
    let w = owned.as_ref().unwrap_or(ctx.world);
    let bx = v.body_box(w, v.seat);
    let target = Target {
        thing: Thing::Body(vehicle_id.to_string()),
        bx,
        pressed: None,
    };
    let eye = Eye::Foot(board);
    let verdict = meets(
        &ctx.scene(w, &ctx.standing_at(i), None),
        eye,
        &target,
        Click::Use,
    );
    let words = ctx.words(i, "ride's mount");
    let Press { mut act, .. } = press_of(
        ctx.plan,
        w,
        eye,
        Some(board),
        None,
        &crate::compiler::click::Target {
            thing: Thing::Box {
                tag: v.tag(),
                owner: crate::compiler::click::BoxOwner::Press,
            },
            bx,
            pressed: None,
        },
        verdict,
        false,
        &words,
    )?;
    act.crosses = act.aim.and_then(|a| ctx.crosses(w, eye, a, &target));
    act.kind = "mount";
    act.target = Some(
        BodyAt {
            selector: format!("@e[tag={}]", v.tag()),
            kind: v.entity.clone(),
            bx,
        }
        .to_json(),
    );
    act.aboard = Some(vehicle_id.to_string());
    act.vehicle_kind = Some(kind);
    act.body = Some(body.to_vec());
    Ok(act)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_use_item_faces_the_aim_before_it() {
        let mut steps = vec![
            Input {
                aim: Some([1.0, 2.0, 3.0]),
                ..Input::of("look")
            },
            Input::of("use-item").with_item("bow"),
            Input::of("drop").with_item("stick"),
        ];
        fill_facing(&mut steps);
        assert_eq!(steps[1].facing, Some([1.0, 2.0, 3.0]));
        assert_eq!(steps[2].facing, Some([1.0, 2.0, 3.0]));
        let mut none = vec![Input::of("use-item").with_item("bow")];
        fill_facing(&mut none);
        assert_eq!(none[0].facing, None);
    }

    #[test]
    fn a_shot_takes_its_tries_and_nothing_else_does() {
        let shot = shot_inputs([0, 65, 0], [10, 65, 0], [10.0, 65.5, 0.5]).unwrap();
        let p = Perform::verb("trigger", "trigger/t", shot, vec![fired("trigger/t")]);
        assert_eq!(p.tries, SHOT_TRIES);
        let v = p.to_json();
        assert_eq!(v["steps"][2]["for"], json!(SHOT_DRAW_TICKS));
        assert_eq!(v["steps"][2]["facing"], v["steps"][1]["aim"]);
        let walk = Perform::verb("reach", "obj/r", vec![Input::go([1, 65, 1])], vec![]);
        assert_eq!(walk.tries, 1);
    }

    #[test]
    fn a_crouched_leg_is_sneak_go_release() {
        let s = crouch_legs(vec![Input::go([1, 65, 1]), Input::hold("stick")]);
        let kinds: Vec<&str> = s.iter().map(|i| i.kind).collect();
        assert_eq!(kinds, ["sneak", "go", "sneak", "hold"]);
        assert_eq!(s[0].held, Some(true));
        assert_eq!(s[2].held, Some(false));
    }

    /// `DW1179` on a planted disagreement: the press's own proof passed (it
    /// is being exported), and the click question answers that a box stands
    /// in front of the block — or that nothing of it is in reach. The click
    /// that meets its target is the one answer that passes.
    #[test]
    fn a_press_the_click_question_answers_otherwise_is_dw1179() {
        use crate::compiler::click::{BoxOwner, Target, Thing, Verdict};
        let target = Target::block([5, 65, 4]);
        let planted = Verdict::Taken {
            aim: [5.5, 65.5, 4.5],
            by: Some(Thing::Box {
                tag: "dw_npc_b".into(),
                owner: BoxOwner::Dialogue,
            }),
        };
        let f = met(
            &planted,
            &target,
            Some([3, 65, 4]),
            "step 4 of `critical-path` (interact)",
        )
        .unwrap_err();
        assert_eq!(f.code, DW_PRESS_DISAGREES);
        assert!(f.message.contains("dw_npc_b"), "{}", f.message);
        assert!(f.message.contains("[3, 65, 4]"), "{}", f.message);
        let far = met(&Verdict::OutOfReach, &target, None, "w").unwrap_err();
        assert_eq!(far.code, DW_PRESS_DISAGREES);
        assert!(far.message.contains("the seat"), "{}", far.message);
        let ok = met(
            &Verdict::Meets {
                aim: [5.0, 65.5, 4.5],
            },
            &target,
            Some([3, 65, 4]),
            "w",
        );
        assert_eq!(ok.unwrap(), [5.0, 65.5, 4.5]);
    }

    /// `DW0426` for a press no stance of the walk makes (the press proof of
    /// a path, [`Ctx::relocated`]): another body takes the click first, or
    /// nothing of the target is in reach — the message names the press, the
    /// stance tried and what its click meets.
    #[test]
    fn a_press_no_stance_makes_is_dw0426() {
        use crate::compiler::click::{BoxOwner, Eye, Target, Thing, Verdict};
        let world =
            crate::compiler::nav::World::from_solid_cells((0..9).map(|x| [x, 64, 4]).collect());
        let taken = Resolved {
            kind: "interact",
            target: Target::block([5, 65, 4]),
            world: None,
            eye: Eye::Foot([3, 65, 4]),
            stand: Some([3, 65, 4]),
            aboard: None,
            verdict: Verdict::Taken {
                aim: [5.5, 65.5, 4.5],
                by: Some(Thing::Box {
                    tag: "dw_npc_b".into(),
                    owner: BoxOwner::Dialogue,
                }),
            },
            strike: false,
        };
        let f = unmade("step 4 of `critical-path` (interact)", &taken, &world);
        assert_eq!(f.code, crate::compiler::pressable::DW_TRIGGER_UNPRESSABLE);
        for want in ["step 4", "[3, 65, 4]", "dw_npc_b", "cannot make this press"] {
            assert!(f.message.contains(want), "{want}: {}", f.message);
        }
        let far = Resolved {
            verdict: Verdict::OutOfReach,
            ..taken
        };
        let f = unmade("step 4 of `critical-path` (interact)", &far, &world);
        assert_eq!(f.code, crate::compiler::pressable::DW_TRIGGER_UNPRESSABLE);
        assert!(f.message.contains("within 4.5 blocks"), "{}", f.message);
    }

    /// `DW1179`'s arm of the face rule (spec-0150 §2.1): the press's own proof
    /// passed, and from its stance no face of the block a use takes effect on
    /// is met — a floor bell clicked from beside its axis. The message names
    /// the faces the game takes it on and the height.
    #[test]
    fn a_press_on_no_face_its_use_takes_is_dw1179() {
        use crate::compiler::click::{Target, Verdict};
        let target = Target::pressed([5, 65, 4], "minecraft:bell[attachment=floor,facing=south]");
        let f = met(
            &Verdict::NoFace,
            &target,
            Some([4, 65, 4]),
            "step 7 of `critical-path` (use)",
        )
        .unwrap_err();
        assert_eq!(f.code, DW_PRESS_DISAGREES);
        assert!(
            f.message.contains("no face the use takes effect on"),
            "{}",
            f.message
        );
        assert!(f.message.contains("north, south"), "{}", f.message);
        assert!(f.message.contains("0.8124"), "{}", f.message);
    }

    #[test]
    fn the_line_names_every_form() {
        let mut b = Binding::default();
        b.form("reach:walk");
        let line = b.line();
        for f in FORMS {
            assert!(line.contains(f), "{f}: {line}");
        }
        assert!(
            line.contains(&format!("1 of {} collapsed form(s)", FORMS.len())),
            "{line}"
        );
    }
}
