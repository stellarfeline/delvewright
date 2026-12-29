//! **An objective keeps the promise its prompt makes** (`DW0860`–`DW0863`).
//!
//! Four playtest findings, on two campaigns, are one defect class: *what the
//! game tells the party and what the machine actually requires are not the same
//! thing*. The instances were fixed one at a time; the class was never built,
//! so every other instance of it stayed in the build waiting for the owner to
//! hit one.
//!
//! | Rule | The finding it generalises |
//! |---|---|
//! | [`DW_CLOCK_UNREAD`] | a beat that can fail the player armed before its own prompt could be read |
//! | [`DW_ADOPTED_CONTAINER_UNMARKED`] | only one of four identical barrels held the item the objective wanted, and nothing told the party which |
//! | [`DW_PROMPT_UNSHOWN`] | an on-screen prompt told the party to return to one place while the objective it described completed somewhere else |
//! | [`DW_FIGHT_UNSIGNED`] | a defence wave gave the party no guidance to where the attackers were, so the fight could not be found |
//! | [`DW_ANNOUNCEMENT_EMPTY`] | a declaration that asks for guidance nothing can give — the vacuous shape, refused rather than ignored (spec-0093 §7) |
//!
//! # Why these live together and not next to the verbs they judge
//!
//! Each of the four is about the SAME object class — a player-facing promise
//! attached to an objective — and none of them is about the verb that happens to
//! carry it. Split across `loot.rs`, `nav/`, `cast.rs` and `combat.rs` they
//! would be four private readings of "what did the party get told", which is
//! exactly the shape [`crate::compiler::cast`] already had to unpick once. One module,
//! one reading of the prompt surface.
//!
//! # What the prompt surface actually is
//!
//! An objective carries two player-facing strings — [`Objective::title`] and
//! [`Objective::hint`] — and its `announcement`, defaulted by the campaign's
//! `guidance` block (spec-0093). What the emitter does with them is the load-bearing fact under
//! three of these four rules: the activation announcement and the completion
//! line are emitted for an **announced** objective — one with a title whose
//! resolved `announcement` is `shown` ([`Objective::announced`]) — and the hint's
//! `tellraw` is nested inside that announcement. So:
//!
//! * an objective that is not announced prints no activation line and no cue;
//!   with a `title` its completion is still told, and with a `title` and a
//!   `hint` it is a hidden task whose hint is on its journal page once it has
//!   started (spec-0137 §3);
//! * an objective with a `hint` and no `title` shows **neither** — the hint is
//!   authored prose the emitter drops on the floor, with nothing anywhere
//!   saying so.
//!
//! # Three obligations and one contradiction
//!
//! [`DW_PROMPT_UNSHOWN`] judges what the document SAYS — a `hint` that asks to be
//! shown and an absent `title` that guarantees it will not be — *a contradiction
//! between two authored fields*. The other three **require the campaign to HAVE
//! something**: they are the forcing function `DW0481` applies to the story,
//! turned to face the player.
//!
//! # What these rules deliberately do NOT claim
//!
//! The ledger's general form for the prompt-vs-place finding is *"an objective's
//! prompt names the place and the act that actually complete it"*. That is
//! **not** what [`DW_PROMPT_UNSHOWN`] proves, and the gap is stated rather than
//! papered over. A machine cannot read prose for whether it names the right
//! place; what it can prove is the necessary condition — that the prompt reaches
//! a player at all. The stronger reading was attempted and measured: keying "the
//! place" to the objective's quest's declared `area` produces three findings on
//! a live campaign, and all three are legitimate — a quest booked in one area
//! whose objective is *travelling to* the next one names the destination on
//! purpose. The quest's area is where the beat is booked, not where each
//! objective completes, so it is not a sound proxy, and the sound one (resolving
//! each objective's anchor to its area) is a different subsystem's question.

use delvewright_dsl::Verb;
use delvewright_dsl::{Campaign, Diagnostic, DwCode, ExitTier, Objective, QuestEffect};

delvewright_dsl::dw_code! {
    /// `DW0860`: a **failure clock** — a `begin-stealth` that answers exposure with
    /// an `on_caught` bundle — armed with no prompt before it, or with too little
    /// time between that prompt and the earliest moment it can punish the party.
    ///
    /// Island round 12: the beat armed and the party was punished before the line
    /// telling them what the rules now were had been on screen long enough to read.
    /// The instance was repaired by widening that one beat's grace; the class is
    /// this.
    ///
    /// The arithmetic is stated rather than tuned. `available` is the whole interval
    /// between the last prompt firing and the clock's first bite —
    /// `(arming offset − prompt offset) + grace_ticks`, in ticks, on the arming's own
    /// timeline. `needed` is [`READ_LEAD_TICKS`] plus [`READ_TICKS_PER_CHAR`] per
    /// character of that prompt.
    pub const DW_CLOCK_UNREAD: DwCode = DwCode::new("DW0860", ExitTier::Build, Kind::Report(Intent::RulesExplained));
}

delvewright_dsl::dw_code! {
    /// `DW0861`: a `collect` that **adopts a prefab container** and does not identify
    /// its target to the party — no `title`, so nothing is announced, or no
    /// `item_name`, so the box that is opened holds an anonymous vanilla stack.
    ///
    /// Island round 16: four identical barrels, one of them the objective's, and
    /// nothing told the party which. Adoption is the act that creates the ambiguity:
    /// the compiler's own chest at `anchor` is a new object that appears the tick the
    /// objective activates, whereas an adopted container is — in
    /// [`Objective::Collect::container`]'s own words — *scenery the player has been
    /// walking past since minute one*.
    pub const DW_ADOPTED_CONTAINER_UNMARKED: DwCode = DwCode::new("DW0861", ExitTier::Build, Kind::Report(Intent::TasksFindable));
}

delvewright_dsl::dw_code! {
    /// `DW0862`: an objective authors a `hint` and has no `title`, so the
    /// emitter shows it nowhere and the prompt reaches no player.
    ///
    /// An announced objective's hint is the second line of its announcement;
    /// a hidden task's hint is shown on its journal page, under its title, once
    /// it has started (spec-0137 §3). An objective with no title has neither.
    pub const DW_PROMPT_UNSHOWN: DwCode = DwCode::new("DW0862", ExitTier::Build, Kind::Claim(Claim::Declared));
}

delvewright_dsl::dw_code! {
    /// `DW0863`: an act on a walked path the party cannot find — neither
    /// **announced with a hint** nor **in sight** from the cell the party stands
    /// on before it (and, for a `kill`, its wave within reach of that cell)
    /// (spec-0104 §4, widening spec-0093 §5). An **unannounced** objective — a
    /// hidden task — is owed nothing: nothing before it starts, and after it
    /// starts its hint, where one is authored, is on its journal page
    /// (spec-0137 §3); a walk toward one is owed nothing either.
    ///
    /// Bell round 6: a defence wave gave the party no guidance to where the
    /// attackers were. The Stranding round 1: steps with no hint went unseen, and
    /// a fight's bodies were seated out of sight. An act is every objective step
    /// and every `use`/`strike` trigger the path performs; what the party is owed
    /// for each is the same whatever the kind: it can see the act from where it
    /// stands, or the objective's own lines say where it is. A trigger has no
    /// lines, so sight is its only arm.
    ///
    /// An act that **states its clue** (`clues`, spec-0143) is not judged here:
    /// the clue rule (`DW1137`, [`crate::compiler::clue`]) judges it instead.
    ///
    /// Judged at the build, where places and blocks exist (`emit::build`).
    pub const DW_FIGHT_UNSIGNED: DwCode = DwCode::new("DW0863", ExitTier::Build, Kind::Report(Intent::TasksFindable));
}

delvewright_dsl::dw_code! {
    /// `DW0961`: an objective states `announcement: shown` and has no `title` — an
    /// announcement asked for with nothing to announce (spec-0093 §7).
    ///
    /// The announcement's first line is the title; without one there is nothing
    /// the emitter could print, so the declaration binds to nothing. It is refused
    /// rather than ignored because an inert opt-in is the vacuous shape: the author
    /// believes the party is told, and the party is not.
    pub const DW_ANNOUNCEMENT_EMPTY: DwCode = DwCode::new("DW0961", ExitTier::Build, Kind::Claim(Claim::Declared));
}

delvewright_dsl::dw_code! {
    /// `DW1016`: a `highlight` on an act with **nothing to light** (spec-0104
    /// §7.5) — a `collect` whose items fall from a wave (`dropped_by`, so no
    /// container stands), a `when` whose `where` names no one body (spec-0154),
    /// or an `approach`, `step`, `strike-assembly` or
    /// `when` trigger (a place, a plate's cell, an assembly the engine lights
    /// as no one body, or a condition). An inert declaration is refused, never
    /// ignored.
    pub const DW_HIGHLIGHT_INERT: DwCode = DwCode::new("DW1016", ExitTier::Build, Kind::Claim(Claim::Declared));
}

delvewright_dsl::dw_code! {
    /// `DW1017`: `compass: shown` on an objective that is **not announced** —
    /// no `title`, or a resolved `announcement` of `hidden` (spec-0104 §6.6).
    /// The compass would point at a thing the player has no name for, and the
    /// line that names what is followed would have nothing to say.
    pub const DW_COMPASS_UNTOLD: DwCode = DwCode::new("DW1017", ExitTier::Build, Kind::Claim(Claim::Declared));
}

/// Ticks allowed for a line to appear and the eye to reach it, before any of it
/// is read. One second at 20 tps.
pub const READ_LEAD_TICKS: u32 = 20;

/// Ticks allowed per character of prompt: 2 ticks/char is 10 characters per
/// second, which at the conventional five characters per word is 120 words per
/// minute — a conservative floor for adult silent reading, chosen so that the
/// rule fails a beat only when it is plainly unreadable rather than merely
/// brisk.
pub const READ_TICKS_PER_CHAR: u32 = 2;

/// How long `text` needs to be on screen before a clock may punish the party.
pub fn read_ticks(text: &str) -> u32 {
    READ_LEAD_TICKS + READ_TICKS_PER_CHAR * (text.chars().count() as u32)
}

/// What this module examined, so a green run states its binding rather than
/// leaving a reader to infer it (`CLAUDE.md`: a green gate that binds to nothing
/// is vacuous, not a pass).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PromiseBinding {
    /// Objectives examined, over every quest.
    pub objectives: usize,
    /// Of those, objectives that are announced — have a title and a resolved
    /// `announcement` of `shown` — the population whose hint reaches a screen.
    pub announced: usize,
    /// Of those, `collect` objectives adopting a prefab container —
    /// [`DW_ADOPTED_CONTAINER_UNMARKED`]'s population.
    pub adopted_containers: usize,
    /// Failure clocks examined — [`DW_CLOCK_UNREAD`]'s population.
    pub failure_clocks: usize,
    /// Effect roots enumerated by the clock walk, from the effect-root ledger.
    pub effect_roots: usize,
}

impl PromiseBinding {
    /// The one-line binding statement a run prints, zeroes included — a class
    /// that measured nothing says so rather than passing quietly.
    pub fn line(&self) -> String {
        format!(
            "promise: {} objective(s) examined — {} announced (DW0862/DW0961), {} adopted \
             container(s) (DW0861); {} failure clock(s) (DW0860) over {} effect root(s)",
            self.objectives,
            self.announced,
            self.adopted_containers,
            self.failure_clocks,
            self.effect_roots,
        )
    }
}

/// Run every rule in this module.
pub fn check(c: &Campaign) -> (Vec<Diagnostic>, PromiseBinding) {
    let mut d = Vec::new();
    let mut b = PromiseBinding::default();
    check_objective_prompts(c, &mut d, &mut b);
    check_trigger_props(c, &mut d);
    check_failure_clocks(c, &mut d, &mut b);
    (d, b)
}

/// `DW0964` — a `prop` on a trigger whose event has no cell of its own
/// ([`delvewright_dsl::TriggerOn::places_prop`]).
fn check_trigger_props(c: &Campaign, d: &mut Vec<Diagnostic>) {
    for (ti, t) in c.quests.content.triggers.iter().enumerate() {
        let Some(prop) = &t.prop else {
            continue;
        };
        // A wipe is no press and no place: its `prop` is `DW1052`'s, with its
        // other press fields.
        if t.on.places_prop() || t.on == delvewright_dsl::TriggerOn::Wipe {
            continue;
        }
        d.push(Diagnostic::new(
            DW_TRIGGER_PROP_INERT,
            "quests",
            format!("/content/triggers/{ti}/prop"),
            format!(
                "trigger `{}` is a `{}` and declares `prop` `{}`. A prop is the block an event \
                 at its own cell acts on — the block a `use` or a `strike` sits on, the target a \
                 `shot` lands on — and this event has no cell of its own to place a block in: \
                 an approach or a step is a body's position, a `strike-npc` is a character, \
                 a `strike-assembly` is an assembly and a `when` is a condition turning true. \
                 The block would be placed and nothing would read it. Remove `prop`, or make the trigger a `use`, a `strike` or a \
                 `shot`.",
                t.id.as_str(),
                t.on.kind(),
                prop.block
            ),
        ));
    }
}

// ---------------------------------------------------------------------------
// The three objective-prompt rules
// ---------------------------------------------------------------------------

/// `DW0861`, `DW0862`, `DW0961` — one walk of the objective surface, because
/// all three ask about the same two strings and the visibility beside them.
fn check_objective_prompts(c: &Campaign, d: &mut Vec<Diagnostic>, b: &mut PromiseBinding) {
    let guidance = &c.quests.content.guidance;
    for (qi, q) in c.quests.content.quests.iter().enumerate() {
        for (oi, o) in q.objectives.iter().enumerate() {
            b.objectives += 1;
            let path = format!("/content/quests/{qi}/objectives/{oi}");
            let id = o.id().as_str();
            let title = o.title().map(str::trim).filter(|s| !s.is_empty());
            let hint = o.hint().map(str::trim).filter(|s| !s.is_empty());
            let announced = o.announced(guidance);
            b.announced += usize::from(announced);

            // DW0862 — a hint the emitter will never show. A hidden task with
            // a title shows its hint on its journal page once it has started
            // (spec-0137 §3); with no title there is no page to put it on.
            if hint.is_some() && title.is_none() {
                d.push(Diagnostic::new(
                    DW_PROMPT_UNSHOWN,
                    "quests",
                    format!("{path}/hint"),
                    format!(
                        "objective `{id}` authors a `hint` and has no `title`, so the party is \
                         shown neither: an announced objective's hint is the second line of its \
                         announcement, and a hidden task's hint is shown on its journal page \
                         under its title once it has started — with no title there is neither, \
                         so this prose is inventoried for translation, rendered into every \
                         language sidecar, and never put on a screen. Give `{id}` a `title`. Do \
                         NOT delete the hint to clear this: the defect is the silence, and \
                         deleting the hint silences the beat instead of fixing it."
                    ),
                ));
            }

            // DW0961 — an announcement asked for with nothing to announce.
            if title.is_none() && o.announcement() == Some(delvewright_dsl::Visibility::Shown) {
                d.push(Diagnostic::new(
                    DW_ANNOUNCEMENT_EMPTY,
                    "quests",
                    format!("{path}/announcement"),
                    format!(
                        "objective `{id}` states `announcement: shown` and has no `title`, so \
                         there is nothing to announce: the `New objective` line is the title, \
                         and without one the emitter prints no line, plays no cue and marks \
                         nothing complete on screen. Give `{id}` a `title`, or remove the \
                         `announcement` field and let the objective be quiet."
                    ),
                ));
            }

            // DW0861 — an adopted container nothing distinguishes.
            if let Objective::Collect {
                holder: Some(container),
                item_name,
                item,
                ..
            } = o
            {
                b.adopted_containers += 1;
                let named = item_name
                    .as_deref()
                    .map(str::trim)
                    .is_some_and(|s| !s.is_empty());
                let missing = match (title.is_none(), !named) {
                    (true, true) => Some("neither a `title` nor an `item_name`"),
                    (true, false) => Some("no `title`"),
                    (false, true) => Some("no `item_name`"),
                    (false, false) => None,
                };
                if let Some(missing) = missing {
                    d.push(Diagnostic::new(
                        DW_ADOPTED_CONTAINER_UNMARKED,
                        "quests",
                        path.clone(),
                        format!(
                            "`collect` objective `{id}` adopts the prefab container at \
                             `{container}` and carries {missing}. An adopted container is scenery \
                             the party has been walking past since the beat began, identical to \
                             every other barrel or chest the piece placed, and the compiler adds \
                             nothing to it — so the two things that can tell one box from its \
                             neighbours are the objective's own announcement and the name on the \
                             stack inside. Give `{id}` a `title` and an `item_name` for its \
                             `{item}`. Do NOT reach for `fill_count` instead: padding makes the \
                             right box read full, it does not say which box is right.",
                        ),
                    ));
                }
            }
        }
    }
}

delvewright_dsl::dw_code! {
    /// `DW0964`: a `prop` on a trigger whose event has no cell of its own
    /// (spec-0093 §7; `TriggerOn::places_prop`): an approach, a step, a
    /// `strike-npc` and a `strike-assembly` have no cell to place a block in;
    /// a `use`, a `strike` and a `shot` do. The
    /// field would place a block nothing reads, which is refused rather than
    /// ignored.
    pub const DW_TRIGGER_PROP_INERT: DwCode = DwCode::new("DW0964", ExitTier::Build, Kind::Validity);
}

// ---------------------------------------------------------------------------
// DW0863 — an act the party cannot find (spec-0104 §4)
// ---------------------------------------------------------------------------

/// The one reach sight is given (spec-0104 §2.6): the farthest the pinned
/// client draws a body of a block or less at the default *Entity Distance*
/// (`64 × size × viewScale`, size clamped to at least 1), used for blocks as
/// well.
pub const SIGHT_BLOCKS: f64 = 64.0;

/// The eye of a body standing on a cell: [`crate::compiler::nav::cell_center`]
/// plus the standing eye height.
const EYE_HEIGHT: f64 = 1.62;

/// What [`check_acts_found`] examined, stated whichever way it went.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
pub struct ActBinding {
    /// Acts judged, counted once per walk they stand on.
    pub acts: usize,
    /// Walks taken: the critical path and every realised branch.
    pub walks: usize,
    /// Of the acts, announced with a `hint` — found by the objective's own lines.
    pub announced: usize,
    /// Of the acts, in sight from where the party stands.
    pub in_sight: usize,
    /// Of those, `kill`s whose wave is also within reach.
    pub kills_in_reach: usize,
    /// Of the acts, triggers — judged by sight alone, having no lines.
    pub triggers: usize,
    /// Of the acts and the `kill`s on no walk, unannounced objectives — hidden
    /// tasks, owed nothing (spec-0137 §3).
    pub hidden: usize,
    /// Of those, with a hint on their journal page once they have started.
    pub hidden_hinted: usize,
    /// `kill` objectives on no walk, judged from the acts that fire their wave.
    pub kills_off_walk: usize,
    /// Of the acts, announced with a hint but not yet armed when the party
    /// walks to them, and so judged by sight.
    pub announced_unarmed: usize,
    /// Places on a walk that are no act (an `approach` or `step` trigger the
    /// path walks through) with an act after them, counted once per walk.
    pub passes: usize,
    /// Of those, walked to while an announced objective with a hint is armed
    /// that the walk performs later.
    pub passes_announced: usize,
    /// Of those, walked to with the next act in sight.
    pub passes_in_sight: usize,
    /// Of those, walked to with an unannounced objective as the next act, and
    /// so owed nothing.
    pub passes_hidden: usize,
    /// Acts refused.
    pub refused: usize,
    /// Acts, walked-through places and off-walk `kill`s that state a clue
    /// (`clues`, spec-0143): judged by the clue rule (`DW1137`,
    /// [`crate::compiler::clue`]) instead of this one, and counted here.
    pub clued: usize,
}

impl ActBinding {
    /// The one line a build prints about this rule.
    pub fn line(&self) -> String {
        format!(
            "DW0863 binding: {} act(s) over {} walk(s) — {} announced with a hint, {} in sight \
             ({} kill(s) also in reach), {} trigger(s) judged by sight alone, {} announced but \
             not yet armed on the way and judged by sight, {} unannounced and owed nothing ({} \
             with a hint on their page once started); {} place(s) walked through — {} with an \
             announced objective armed, {} with the next act in sight, {} toward an \
             unannounced act; {} refused; {} kill(s) on no walk judged from the acts that fire \
             their wave; {} that state a clue and are judged by the clue rule (DW1137) instead",
            self.acts,
            self.walks,
            self.announced,
            self.in_sight,
            self.kills_in_reach,
            self.triggers,
            self.announced_unarmed,
            self.hidden,
            self.hidden_hinted,
            self.passes,
            self.passes_announced,
            self.passes_in_sight,
            self.passes_hidden,
            self.refused,
            self.kills_off_walk,
            self.clued
        )
    }
}

/// One site that fires a wave's `spawn-wave`, as the reach rule reads it.
struct FiringSite {
    /// Where the bundle hangs, for the message.
    path: String,
    /// The cells the party stands at when it fires; `None` when the root places
    /// the party nowhere this rule can name.
    places: Option<Vec<[i32; 3]>>,
}

/// **Why an act is not found from one vantage** (spec-0104 §4, arm 2): the
/// reasons its target is out of sight from a body standing on `from` — past
/// [`SIGHT_BLOCKS`], or behind the first cell that stops the line — and, when
/// `reach` is given (a `kill`'s wave reach and where it comes from), whether
/// the target is past it. Empty when the act is found.
pub fn act_unfound(
    world: &crate::compiler::nav::World,
    from: [i32; 3],
    target: [i32; 3],
    body: bool,
    reach: Option<(f64, &str)>,
) -> Vec<String> {
    let mut why = Vec::new();
    if let Some(u) = unseen(world, from, target, body) {
        why.push(format!("its target {target:?} is {u}"));
    }
    if let Some((r, src)) = reach {
        let d = dist(from, target);
        if d > r {
            why.push(format!(
                "its wave's anchor {target:?} is {d:.1} blocks away, past the wave's reach of \
                 {r} blocks ({src}), so the bodies the party sees do not come to it"
            ));
        }
    }
    why
}

/// Why a target is not in sight from a cell, or `None` when it is: past
/// [`SIGHT_BLOCKS`], or every one of the nine lines stopped, from the eye of a
/// body standing on `from`. Asked by this rule and by the clue rule
/// ([`crate::compiler::clue`]) of a `sight` clue.
pub fn unseen(
    world: &crate::compiler::nav::World,
    from: [i32; 3],
    target: [i32; 3],
    body: bool,
) -> Option<String> {
    use crate::compiler::framing::{CellBox, in_sight};
    let c = crate::compiler::nav::cell_center(from);
    let eye = [c[0], c[1] + EYE_HEIGHT, c[2]];
    // A body is its feet and head cells; a block is its cell. The centre line
    // ends at the box's centre: a body's torso, a block's middle.
    let sight_box = if body {
        CellBox::spanning(target, [target[0], target[1] + 1, target[2]])
    } else {
        CellBox::cell(target)
    };
    let at = sight_box.centre();
    let d = ((eye[0] - at[0]).powi(2) + (eye[1] - at[1]).powi(2) + (eye[2] - at[2]).powi(2)).sqrt();
    if d > SIGHT_BLOCKS {
        return Some(format!(
            "{d:.1} blocks away, past the {SIGHT_BLOCKS} blocks sight reaches"
        ));
    }
    // The vantage is no occluder: the cell a step names and the eye's own
    // cell never stop a line (spec-0104 §4); the target's cells are the box's.
    let eye_cell = [
        eye[0].floor() as i32,
        eye[1].floor() as i32,
        eye[2].floor() as i32,
    ];
    let lines = in_sight(world, eye, &sight_box, &[from, eye_cell]);
    (!lines.seen()).then(|| {
        let first = lines.centre_block.map_or_else(String::new, |cell| {
            format!(": the centre line is stopped first at {cell:?}")
        });
        format!("{d:.1} blocks away and hidden — all nine lines to it are stopped{first}")
    })
}

/// **An act the party can find** (`DW0863`, spec-0104 §4). On every walked
/// path, every act ([`crate::compiler::acts`]) but an unannounced objective's
/// (a hidden task, owed nothing: spec-0137 §3) is announced with a `hint` (an
/// objective only), or in sight from the cell the party stands on before it —
/// a clear line by the one sight rule ([`crate::compiler::framing`]'s
/// `in_sight`, stopped only by a cell that hides what is behind it), within
/// [`SIGHT_BLOCKS`] —
/// and, for a `kill`, its wave's anchor within the wave's reach of that cell
/// too. A kill fired by acts is judged from each firing act's cell, all of
/// which must see it; a kill on no walk is judged from those cells alone.
///
/// Every refusal is returned; the build reports the first as its verdict and
/// the rest as further errors.
pub fn check_acts_found(
    plan: &crate::compiler::plan::Plan,
    world: &crate::compiler::nav::World,
    walks: &crate::compiler::acts::ActWalks,
) -> (ActBinding, Vec<crate::compiler::failure::Failure>) {
    judge_acts(plan, world, walks)
}

/// [`check_acts_found`] over the walks it is handed — the plan's own, or a
/// test's — and, for every `kill` objective on none of them, the acts that
/// fire its wave.
pub fn judge_acts(
    plan: &crate::compiler::plan::Plan,
    world: &crate::compiler::nav::World,
    walks: &crate::compiler::acts::ActWalks,
) -> (ActBinding, Vec<crate::compiler::failure::Failure>) {
    use crate::compiler::acts::{Act, ActWhat};
    let c = plan.campaign;
    let guidance = &c.quests.content.guidance;
    let mut b = ActBinding::default();
    let mut refusals: Vec<crate::compiler::failure::Failure> = Vec::new();
    let mut refused_ids: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    b.walks = walks.walks.len();
    let mut on_a_walk: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    let objective = |qi: usize, oi: usize| &c.quests.content.quests[qi].objectives[oi];
    let trigger_states_a_clue = |id: &str| {
        c.quests
            .content
            .triggers
            .iter()
            .any(|t| t.id.as_str() == id && !t.clues.is_empty())
    };
    for w in &walks.walks {
        // Each act is judged in the world its walk stands in when the act is
        // next: on this walk every earlier step has happened, so the doors its
        // earlier steps opened are open and the ones a later beat opens are
        // shut — the walk's own order, not only the order every play is forced
        // into, because sight is a question about this walk.
        let steps: Vec<usize> = w
            .acts
            .iter()
            .map(|a| a.step)
            .chain(w.passes.iter().map(|p| p.step))
            .collect();
        let walked = |g: usize, s: usize| g == 0 || g < s;
        let events = match &w.gates {
            None => &plan.region_events,
            Some(gates) => &gates.0,
        };
        let (worlds, at) = crate::compiler::nav::worlds_at(world, events, &walked, &steps);
        // What the replay holds armed while the party walks to step `k`; a
        // path the model was handed without a replay arms everything.
        let armed_at = |k: usize, id: &str| {
            events.armed.is_empty() || events.armed.get(k).is_some_and(|s| s.contains(id))
        };
        let announced_with_hint = |o: &Objective| {
            o.announced(guidance) && o.hint().map(str::trim).is_some_and(|h| !h.is_empty())
        };
        for (ai, a) in w.acts.iter().enumerate() {
            let world: &crate::compiler::nav::World = worlds[at[ai]].as_ref().unwrap_or(world);
            b.acts += 1;
            on_a_walk.insert(a.id.as_str());
            // A step that states its clue is judged by the clue rule instead
            // (spec-0143): where it stands is the puzzle's, not a defect.
            let states_a_clue = match &a.what {
                ActWhat::Objective {
                    quest,
                    objective: oi,
                } => !objective(*quest, *oi).clues().is_empty(),
                ActWhat::Trigger(t) => trigger_states_a_clue(t),
            };
            if states_a_clue {
                b.clued += 1;
                continue;
            }
            let obj = match a.what {
                ActWhat::Objective {
                    quest,
                    objective: oi,
                } => Some(objective(quest, oi)),
                ActWhat::Trigger(_) => None,
            };
            if obj.is_none() {
                b.triggers += 1;
            }
            // A hidden task is owed nothing: nothing before it starts, and its
            // hint, where one is authored, on its page once it has.
            if let Some(o) = obj
                && !o.announced(guidance)
            {
                b.hidden += 1;
                if o.hint().map(str::trim).is_some_and(|h| !h.is_empty()) {
                    b.hidden_hinted += 1;
                }
                continue;
            }
            // An announcement guides the walk to its act only from the moment
            // the objective arms: one whose gate opens at its own place is
            // not on screen while the party walks there.
            if let Some(o) = obj
                && announced_with_hint(o)
            {
                if armed_at(a.step, a.id.as_str()) {
                    b.announced += 1;
                    continue;
                }
                b.announced_unarmed += 1;
            }
            // The cells the party judges from: for a kill, each act that fires
            // its wave (every one placed, as the reach rule always required);
            // for every other act, the cell the party stands on before it.
            let mut kill: Option<(f64, &'static str)> = None;
            let mut vantages: Vec<([i32; 3], String)> = Vec::new();
            let mut why: Vec<String> = Vec::new();
            if let Some(Objective::Kill { wave, .. }) = obj {
                let w = c
                    .quests
                    .content
                    .waves
                    .iter()
                    .find(|x| x.id.as_str() == wave.as_str());
                if let Some(wv) = w {
                    kill = Some(crate::compiler::nav::follow::wave_perception(wv));
                }
                let sites = firing_sites(plan, wave.as_str());
                if sites.is_empty() {
                    why.push(format!(
                        "nothing in the campaign fires `spawn-wave` for `{wave}`"
                    ));
                }
                for s in &sites {
                    match &s.places {
                        Some(ps) => {
                            for p in ps {
                                vantages
                                    .push((*p, format!("the act at `{}` that fires it", s.path)));
                            }
                        }
                        None => why.push(format!(
                            "`{}` fires its wave from a root that places the party nowhere this \
                             rule can name",
                            s.path
                        )),
                    }
                }
            } else {
                match a.from {
                    Some(f) => vantages.push((f, a.from_what.clone())),
                    None => continue, // no entry cell: the plan's own refusal
                }
            }
            for (v, what) in &vantages {
                let reasons = act_unfound(world, *v, a.target, a.body, kill);
                // A fight's refusal says whether its muster is in sight, so the
                // author knows which of the two halves failed.
                if kill.is_some()
                    && !reasons.is_empty()
                    && unseen(world, *v, a.target, a.body).is_none()
                {
                    why.push(format!(
                        "from {what} ({v:?}) the wave's anchor {:?} is in sight",
                        a.target
                    ));
                }
                for r in reasons {
                    why.push(format!("from {what} ({v:?}) {r}"));
                }
            }
            if why.is_empty() {
                b.in_sight += 1;
                if kill.is_some() {
                    b.kills_in_reach += 1;
                }
                continue;
            }
            b.refused += 1;
            if !refused_ids.insert(a.id.clone()) {
                continue;
            }
            let remedy = match obj {
                Some(o) if announced_with_hint(o) => format!(
                    "It is announced with a hint, but it is not yet armed while the party \
                     walks to it, and an announcement is shown when the objective arms: its \
                     gate opens only at or after its own place. Let `{}` activate before the \
                     party sets off (and gate its completion instead), or move the act or its \
                     target into sight of where the party stands.",
                    a.id
                ),
                Some(_) => {
                    format!(
                        "It is announced with no `hint`. Give `{}` a `hint` that says where it \
                         is, or move the act or its target into sight of where the party \
                         stands{}.",
                        a.id,
                        if kill.is_some() {
                            " and the wave within its reach. Do NOT widen `follow_range` to buy \
                             the distance: that retunes the fight to pass a proof"
                        } else {
                            ""
                        }
                    )
                }
                None => format!(
                    "A trigger has no lines to say where it is, so its only remedy is the \
                     world: move `{}` or what it acts on into sight of where the party stands, \
                     or make the act an `interact` objective with a `hint`.",
                    a.id
                ),
            };
            refusals.push(crate::compiler::failure::Failure {
                code: DW_FIGHT_UNSIGNED,
                message: format!(
                    "on {}, the `{}` act `{}` cannot be found by the party: {}. An act the \
                     party can see from where it stands needs no line; one it cannot see owes \
                     one. {remedy}",
                    w.label,
                    a.kind,
                    a.id,
                    why.join("; "),
                ),
            });
        }
        // Every place the walk passes through that is no act — an `approach`
        // or `step` trigger — ends a leg the party walks too. It is guided
        // when an announced objective with a hint is armed on the way to it
        // that this walk performs later, or when the next act is in sight
        // from where the leg starts. A place after the last act leads to
        // nothing left to find, and one the party already stands on is no
        // leg; neither is judged.
        for (pi, p) in w.passes.iter().enumerate() {
            let Some(next) = w.acts.iter().find(|a| a.step > p.step) else {
                continue;
            };
            // A place the party already stands on is passed, not walked to.
            if p.from == Some(p.target) {
                continue;
            }
            // A place whose trigger states its clue is the clue rule's.
            if p.trigger.as_deref().is_some_and(&trigger_states_a_clue) {
                b.clued += 1;
                continue;
            }
            b.passes += 1;
            // A walk toward a hidden task is owed nothing, as the task is.
            if let ActWhat::Objective {
                quest,
                objective: oi,
            } = next.what
                && !objective(quest, oi).announced(guidance)
            {
                b.passes_hidden += 1;
                continue;
            }
            let world: &crate::compiler::nav::World =
                worlds[at[w.acts.len() + pi]].as_ref().unwrap_or(world);
            let ahead: Vec<&Act> = w
                .acts
                .iter()
                .filter(|a| a.step > p.step)
                .filter(|a| match a.what {
                    ActWhat::Objective {
                        quest,
                        objective: oi,
                    } => announced_with_hint(objective(quest, oi)),
                    ActWhat::Trigger(_) => false,
                })
                .collect();
            if ahead.iter().any(|a| armed_at(p.step, a.id.as_str())) {
                b.passes_announced += 1;
                continue;
            }
            let Some(from) = p.from else {
                continue; // no entry cell: the plan's own refusal
            };
            let why = act_unfound(world, from, next.target, next.body, None);
            if why.is_empty() {
                b.passes_in_sight += 1;
                continue;
            }
            b.refused += 1;
            let waiting = if ahead.is_empty() {
                String::new()
            } else {
                format!(
                    " The announced objective(s) after it ({}) are not yet armed on the way: an \
                     objective's announcement is shown when it arms, so one whose gate opens \
                     only at or after this place says nothing while the party walks here.",
                    ahead
                        .iter()
                        .map(|a| format!("`{}`", a.id))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            };
            refusals.push(crate::compiler::failure::Failure {
                code: DW_FIGHT_UNSIGNED,
                message: format!(
                    "on {}, the party walks from {} ({from:?}) to {} ({:?}) with nothing to \
                     follow: no announced objective with a hint is armed on the way, and the \
                     next act, `{}`, cannot be seen from where the leg starts: {}.{waiting} Arm \
                     an announced objective with a `hint` for the walk (let the next objective \
                     activate before the party sets off, and gate its completion instead), or \
                     bring the next act into sight of where the party stands.",
                    w.label,
                    p.from_what,
                    p.name,
                    p.target,
                    next.id,
                    why.join("; "),
                ),
            });
        }
    }
    // A kill on no walk: judged from the acts that fire its wave, as before
    // this rule reached every act — so widening it to every act on a walk
    // loosens nothing it already judged.
    for (qi, q) in c.quests.content.quests.iter().enumerate() {
        for (oi, o) in q.objectives.iter().enumerate() {
            let Objective::Kill { id, wave, .. } = o else {
                continue;
            };
            if on_a_walk.contains(id.as_str()) {
                continue;
            }
            b.kills_off_walk += 1;
            if !o.clues().is_empty() {
                b.clued += 1;
                continue;
            }
            if !o.announced(guidance) {
                b.hidden += 1;
                if o.hint().map(str::trim).is_some_and(|h| !h.is_empty()) {
                    b.hidden_hinted += 1;
                }
                continue;
            }
            if o.hint().map(str::trim).is_some_and(|h| !h.is_empty()) {
                continue;
            }
            let Some(wv) = c
                .quests
                .content
                .waves
                .iter()
                .find(|w| w.id.as_str() == wave.as_str())
            else {
                continue; // an unknown wave is `DW0171`'s refusal
            };
            let (r, src) = crate::compiler::nav::follow::wave_perception(wv);
            let anchor = crate::compiler::plan::wave_area(c, wave.as_str())
                .and_then(|a| plan.point(a, wv.anchor.as_str()));
            let sites = firing_sites(plan, wave.as_str());
            let mut why: Vec<String> = Vec::new();
            if sites.is_empty() {
                why.push(format!(
                    "nothing in the campaign fires `spawn-wave` for `{wave}`"
                ));
            }
            match anchor {
                None => why.push(format!(
                    "`{wave}`'s anchor `{}` resolves to no cell",
                    wv.anchor.as_str()
                )),
                Some(at) => {
                    for s in &sites {
                        match &s.places {
                            None => why.push(format!(
                                "`{}` fires it from a root that places the party nowhere this \
                                 rule can name",
                                s.path
                            )),
                            Some(ps) => {
                                for p in ps {
                                    if let Some(u) = unseen(world, *p, at, true) {
                                        why.push(format!(
                                            "from `{}` ({p:?}) the wave's anchor is {u}",
                                            s.path
                                        ));
                                    }
                                    let d = dist(*p, at);
                                    if d > r {
                                        why.push(format!(
                                            "`{}` fires it from {p:?}, {d:.1} blocks from the \
                                             anchor, past its reach of {r} blocks ({src})",
                                            s.path
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if why.is_empty() {
                continue;
            }
            b.refused += 1;
            refusals.push(crate::compiler::failure::Failure {
                code: DW_FIGHT_UNSIGNED,
                message: format!(
                    "`kill` objective `{id}` (quest {qi}, objective {oi}) stands on no walk and \
                     the party has no way to find wave `{wave}`: it is announced with no \
                     `hint`, and {}. Give it a `hint` saying where the wave \
                     arrives, or have every act that fires the wave stand in sight of its \
                     anchor and within its reach. Do NOT widen `follow_range` to buy the \
                     distance: that retunes the fight to pass a proof.",
                    why.join("; ")
                ),
            });
        }
    }
    (b, refusals)
}

/// Euclidean distance between two cells' centres.
fn dist(a: [i32; 3], b: [i32; 3]) -> f64 {
    let dx = f64::from(a[0] - b[0]);
    let dy = f64::from(a[1] - b[1]);
    let dz = f64::from(a[2] - b[2]);
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// Every effect root whose bundle fires `spawn-wave` for `wave_id`, deep, with
/// the place the party stands at when it fires.
fn firing_sites(plan: &crate::compiler::plan::Plan, wave_id: &str) -> Vec<FiringSite> {
    let c = plan.campaign;
    let mut out = Vec::new();
    delvewright_dsl::for_each_effect_root(c, &mut |site, list| {
        let mut fires = false;
        for e in list {
            e.visit_deep(&mut |x| {
                if matches!(x.spawn_wave(), Some(w) if w.as_str() == wave_id) {
                    fires = true;
                }
            });
        }
        if fires {
            out.push(FiringSite {
                path: site.path.clone(),
                places: act_places(plan, &site.owner),
            });
        }
    });
    out
}

/// **Where the party stands when a root's bundle fires** (spec-0093 §5): the
/// placed acts, per root kind, and `None` for the roots that put the party
/// nowhere this rule can name.
fn act_places(
    plan: &crate::compiler::plan::Plan,
    owner: &delvewright_dsl::EffectRootOwner<'_>,
) -> Option<Vec<[i32; 3]>> {
    use delvewright_dsl::{EffectRootOwner, Fight, TriggerOn};
    let c = plan.campaign;
    match owner {
        EffectRootOwner::ObjectiveComplete { quest, objective } => {
            let o = quest
                .objectives
                .iter()
                .find(|o| o.id().as_str() == *objective)?;
            objective_place(plan, quest, o).map(|p| vec![p])
        }
        // A quest completes when its last objective does: every objective no
        // other objective of the quest declares `after` on. All of them must
        // place the party, because any of them can be the one that completes it.
        EffectRootOwner::QuestComplete { quest } => {
            let sinks: Vec<&Objective> = quest
                .objectives
                .iter()
                .filter(|o| {
                    !quest
                        .objectives
                        .iter()
                        .any(|x| x.after_edges().iter().any(|a| a.as_str() == o.id().as_str()))
                })
                .collect();
            if sinks.is_empty() {
                return None;
            }
            sinks
                .iter()
                .map(|o| objective_place(plan, quest, o))
                .collect::<Option<Vec<_>>>()
        }
        EffectRootOwner::Trigger(t) => match &t.on {
            TriggerOn::Strike | TriggerOn::Use | TriggerOn::Approach { .. } | TriggerOn::Step => t
                .at_anchor()
                .and_then(|a| plan.point_any(a))
                .map(|p| vec![p]),
            TriggerOn::StrikeNpc { npc } => c
                .npcs
                .content
                .npcs
                .iter()
                .find(|n| n.id.as_str() == npc.as_str())
                .and_then(|n| plan.body_point(delvewright_dsl::BodyRef::Npc(n)))
                .map(|p| vec![p]),
            TriggerOn::StrikeAssembly { assembly } => {
                assembly_place(plan, assembly.as_str()).map(|p| vec![p])
            }
            TriggerOn::Shot | TriggerOn::UseItem { .. } => t
                .at_anchor()
                .and_then(|a| plan.point_any(a))
                .map(|p| vec![p]),
            TriggerOn::StrikeActor { actor } | TriggerOn::UseActor { actor } => c
                .quests
                .content
                .actors
                .iter()
                .find(|a| a.id == *actor)
                .and_then(|a| plan.body_point(delvewright_dsl::BodyRef::Actor(a)))
                .map(|p| vec![p]),
            // spec-0145 §5.3: a `when` happens where its condition puts a
            // body — the box a census counts, or an anchor's place.
            TriggerOn::When { condition } => crate::compiler::condition::trigger_censuses(c, t)
                .first()
                .and_then(|(_, k)| plan.point_any(k.region.anchor.as_str()))
                .or_else(|| {
                    crate::compiler::condition::places_of(c, Some(condition))
                        .iter()
                        .find_map(|p| {
                            crate::compiler::authored::names::place_box(
                                c,
                                &plan.areas,
                                &plan.anchors,
                                p,
                            )
                            .ok()
                        })
                        .map(|(lo, hi)| {
                            [
                                (lo[0] + hi[0]).div_euclid(2),
                                lo[1],
                                (lo[2] + hi[2]).div_euclid(2),
                            ]
                        })
                })
                .map(|p| vec![p]),
            // A wipe leaves the party on the checkpoint that reigns, which no
            // declaration names.
            TriggerOn::Wipe => None,
        },
        EffectRootOwner::TrapPayload(t) => plan
            .traps
            .iter()
            .find(|tp| tp.id == t.id.as_str())
            .map(|tp| tp.trigger_cell)
            .or_else(|| plan.point_any(t.at.as_str()))
            .map(|p| vec![p]),
        EffectRootOwner::ShopOffer(h) => plan.point_any(h.anchor.as_str()).map(|p| vec![p]),
        EffectRootOwner::OnKill(Fight::Wave(w)) => wave_place(plan, w.id.as_str()).map(|p| vec![p]),
        EffectRootOwner::OnKill(Fight::Actor(a)) => plan
            .body_point(delvewright_dsl::BodyRef::Actor(a))
            .map(|p| vec![p]),
        EffectRootOwner::AssemblyLand(m) => assembly_place(plan, m.id.as_str()).map(|p| vec![p]),
        EffectRootOwner::DialogueRespawn
        | EffectRootOwner::ShortcutUnlock(_)
        | EffectRootOwner::OnDeath
        | EffectRootOwner::LoopCross(_)
        // spec-0133: the clock runs out wherever the party happens to be.
        | EffectRootOwner::ObjectiveExpire { .. } => None,
    }
}

/// Where an objective completes: the critical path's step for it when the path
/// performs it, else its own anchor resolved in its quest's area, else the body
/// or wave it is about.
pub(crate) fn objective_place(
    plan: &crate::compiler::plan::Plan,
    quest: &delvewright_dsl::Quest,
    o: &Objective,
) -> Option<[i32; 3]> {
    let c = plan.campaign;
    if let Some(p) = plan
        .objective_steps
        .get(o.id().as_str())
        .and_then(|s| plan.critical_path.get(*s))
        .and_then(|s| s.pos())
    {
        return Some(p);
    }
    let area = plan.quest_area(quest.id.as_str());
    let at = |anchor: &str| {
        area.and_then(|a| plan.point(a, anchor))
            .or_else(|| plan.point_any(anchor))
    };
    match o {
        Objective::Interact { anchor, .. } | Objective::ReachAnchor { anchor, .. } => {
            at(anchor.as_str())
        }
        Objective::Collect {
            id,
            anchor,
            holder: container,
            dropped_by,
            ..
        } => {
            if let Some(f) = plan
                .collect_fills
                .iter()
                .find(|f| f.objective_id == id.as_str())
            {
                return Some(f.cell);
            }
            if let Some(w) = dropped_by {
                return wave_place(plan, w.as_str());
            }
            container
                .as_ref()
                .and_then(|a| at(a.as_str()))
                .or_else(|| at(anchor.as_str()))
        }
        // A `when` stands where its leg ends, which the step above gave.
        Objective::When { .. } => None,
        Objective::TalkTo { npc, .. } => c
            .npcs
            .content
            .npcs
            .iter()
            .find(|n| n.id.as_str() == npc.as_str())
            .and_then(|n| plan.body_point(delvewright_dsl::BodyRef::Npc(n))),
        Objective::Kill { wave, .. } => wave_place(plan, wave.as_str()),
    }
}

/// Where guidance sends the party for an objective in every state of the story:
/// the one place a `when`'s own `where` names (spec-0154), else
/// [`objective_place`]. `None` for a `where` whose place turns on a gate, which
/// has no one answer. Read by the compass, the highlight and their templates
/// alone.
pub(crate) fn guided_place(
    plan: &crate::compiler::plan::Plan,
    quest: &delvewright_dsl::Quest,
    o: &Objective,
) -> Option<[i32; 3]> {
    match o.whereabouts() {
        Some(at) => at.always().and_then(|w| whereabouts_place(plan, quest, w)),
        None => objective_place(plan, quest, o),
    }
}

/// The cell one place of a `where` stands at: an anchor, an NPC's mark, or
/// where a wave's needle rests — the anchor stated, else the wave's own.
pub(crate) fn whereabouts_place(
    plan: &crate::compiler::plan::Plan,
    quest: &delvewright_dsl::Quest,
    w: &delvewright_dsl::Whereabouts,
) -> Option<[i32; 3]> {
    if let Some(a) = w.anchor() {
        return plan
            .quest_area(quest.id.as_str())
            .and_then(|area| plan.point(area, a.as_str()))
            .or_else(|| plan.point_any(a.as_str()));
    }
    if let Some(n) = w.npc() {
        return plan
            .campaign
            .npcs
            .content
            .npcs
            .iter()
            .find(|x| x.id == *n)
            .and_then(|x| plan.body_point(delvewright_dsl::BodyRef::Npc(x)));
    }
    w.waves()
        .first()
        .and_then(|(_, w)| wave_place(plan, w.as_str()))
}

/// A wave's spawn anchor, resolved in the area that spawns it.
fn wave_place(plan: &crate::compiler::plan::Plan, wave_id: &str) -> Option<[i32; 3]> {
    let c = plan.campaign;
    let w = c
        .quests
        .content
        .waves
        .iter()
        .find(|w| w.id.as_str() == wave_id)?;
    let area = crate::compiler::plan::wave_area(c, wave_id)?;
    plan.point(area, w.anchor.as_str())
}

/// An assembly's mark cell.
fn assembly_place(plan: &crate::compiler::plan::Plan, id: &str) -> Option<[i32; 3]> {
    let decl = plan.campaign.quests.content.assembly_decl(id)?;
    plan.point_any(decl.at.anchor.as_str())
        .map(|a| decl.at.cell(a))
}

// ---------------------------------------------------------------------------
// DW0860 — the failure clock
// ---------------------------------------------------------------------------

/// One prompt the party is asked to read, on the arming's own timeline.
#[derive(Debug, Clone)]
struct Prompt {
    /// Tick offset within the bundle at which it fires.
    at: u32,
    /// Position in the bundle's total firing order — the tiebreak when two
    /// prompts fire on the same tick, which is the common case.
    ord: usize,
    /// The text the party must read.
    text: String,
}

/// A failure clock found in a bundle.
#[derive(Debug, Clone, serde::Serialize)]
struct Clock {
    at: u32,
    ord: usize,
    grace: u32,
    path: String,
}

/// **A failure clock arms only after the prompt that explains it can have been
/// read** (`DW0860`).
///
/// The population is enumerated from the effect-root walk rather than from a
/// remembered list of places effects live — `for_each_effect_root` asserts it
/// reached every root, and its ledger is carried into [`PromiseBinding`].
///
/// Why the other clock surfaces are not judged here, stated so the absence is a
/// decision rather than an oversight:
///
/// * a `timed-gate` arms at **world load**, not at a beat — `timed_gate_setup`
///   runs it from `setup_finish` — so there is no bundle, no ordering, and no
///   prompt that could precede it. What the party is owed there is the ability
///   to *watch* it before committing, which is `DW0388`'s subject, and the ratio
///   of its window, which is `DW0378`'s. Neither is this rule and this rule
///   cannot reach them.
/// * a `volley` and a `collapse` are instantaneous consequences of arriving
///   somewhere, not clocks the party is racing; the souls doctrine
///   (`DW0376`) is explicit that an un-telegraphed ambush is legitimate
///   vocabulary. A clock is different precisely because it keeps punishing.
fn check_failure_clocks(c: &Campaign, d: &mut Vec<Diagnostic>, b: &mut PromiseBinding) {
    let ledger = delvewright_dsl::for_each_effect_root(c, &mut |site, list| {
        let mut prompts: Vec<Prompt> = Vec::new();
        let mut clocks: Vec<Clock> = Vec::new();
        let mut ord = 0usize;

        // The bundle's firing order, flattened: a flat member fires at offset 0,
        // a sequence step's members at that step's `at_ticks`. `ord` is the
        // declaration order across the whole bundle, which is the order the
        // emitter writes the commands in and therefore the order one tick's
        // worth of lines reaches the chat.
        for (i, eff) in list.iter().enumerate() {
            match &eff.verb {
                Verb::Sequence { steps } => {
                    for (si, step) in steps.iter().enumerate() {
                        for (ei, inner) in step.effects.iter().enumerate() {
                            note(
                                inner,
                                step.at_ticks,
                                &mut ord,
                                &format!("{}/{i}/steps/{si}/effects/{ei}", site.path),
                                &mut prompts,
                                &mut clocks,
                            );
                        }
                    }
                }
                _ => note(
                    eff,
                    0,
                    &mut ord,
                    &format!("{}/{i}", site.path),
                    &mut prompts,
                    &mut clocks,
                ),
            }
        }

        for clock in &clocks {
            b.failure_clocks += 1;
            // The prompt whose reading the clock actually races is the LAST one
            // to fire at or before the arming — not the longest, and not the sum
            // of the bundle. Summing would fail a beat for prose the party has
            // already read; taking the longest would fail one for a branch
            // variant only some playthroughs ever see (three mutually exclusive
            // retellings of one line is ordinary authoring). The last line before
            // the clock is the instruction, and it is the one still being read
            // when the clock starts.
            let last = prompts
                .iter()
                .filter(|p| p.at < clock.at || (p.at == clock.at && p.ord < clock.ord))
                .max_by_key(|p| (p.at, p.ord));
            let Some(prompt) = last else {
                d.push(Diagnostic::new(
                    DW_CLOCK_UNREAD,
                    site.stage,
                    clock.path.clone(),
                    format!(
                        "this `begin-stealth` arms a failure clock — a player outside every zone \
                         for {} ticks runs its `on_caught` bundle — and nothing in this beat \
                         tells the party the rules changed: no `narrate` fires before it. The \
                         party is punished for a game they were never told they were playing. \
                         Put a `narrate` before the arming in this bundle, saying what is now \
                         being asked of them. Do NOT put the explanation in `on_caught`: that \
                         line is read after the punishment, which is the defect rather than the \
                         fix.",
                        clock.grace,
                    ),
                ));
                continue;
            };
            let available = clock.at.saturating_sub(prompt.at) + clock.grace;
            let needed = read_ticks(&prompt.text);
            if available < needed {
                let chars = prompt.text.chars().count();
                d.push(Diagnostic::new(
                    DW_CLOCK_UNREAD,
                    site.stage,
                    clock.path.clone(),
                    format!(
                        "this `begin-stealth` can punish the party {available} ticks after the \
                         line that explains it, and that line takes {needed} ticks to read \
                         ({chars} characters at {READ_TICKS_PER_CHAR} ticks each, after \
                         {READ_LEAD_TICKS} ticks for it to appear). A clock that bites while its \
                         own instruction is still on screen fails the party for not having read \
                         fast enough. Raise `grace_ticks` above {needed}, or move the arming into \
                         a later `sequence` step so the reading happens before the clock starts. \
                         Do NOT shorten the line to fit the clock — the line is what makes the \
                         beat playable.",
                    ),
                ));
            }
        }
    });
    b.effect_roots = ledger.roots_enumerated;
}

/// Record one effect as a prompt, a clock, or neither.
fn note(
    eff: &QuestEffect,
    at: u32,
    ord: &mut usize,
    path: &str,
    prompts: &mut Vec<Prompt>,
    clocks: &mut Vec<Clock>,
) {
    let here = *ord;
    *ord += 1;
    match &eff.verb {
        // Every narrate channel is a prompt: chat, title, subtitle, actionbar and
        // art all put authored words in front of the party. The channel changes
        // where the words sit, never whether they have to be read.
        Verb::Narrate(delvewright_dsl::Narration { text, .. }) => {
            prompts.push(Prompt {
                at,
                ord: here,
                text: text.clone(),
            });
        }
        Verb::BeginStealth {
            on_caught,
            grace_ticks,
            ..
        } if !on_caught.is_empty() => clocks.push(Clock {
            at,
            ord: here,
            grace: *grace_ticks,
            path: path.to_string(),
        }),
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// DW1017 — the compass follows only what the party is told (spec-0104 §6.6)
// ---------------------------------------------------------------------------

/// What [`check_compass`] judged, stated whichever way it went.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CompassBinding {
    /// Objectives examined.
    pub objectives: usize,
    /// Of those, tracked — announced, with a resolved `compass` of `shown`.
    pub tracked: usize,
    /// Of the tracked, by their own `compass` field.
    pub by_field: usize,
    /// Of the tracked, by the campaign's `guidance.compass`.
    pub by_default: usize,
    /// `compass: shown` on an unannounced objective, refused.
    pub refused: usize,
}

impl CompassBinding {
    /// The one line a run prints about the compass.
    pub fn line(&self) -> String {
        format!(
            "compass binding: {} tracked objective(s) of {} — {} by their own field, {} by the \
             campaign default; {} refused",
            self.tracked, self.objectives, self.by_field, self.by_default, self.refused
        )
    }
}

/// **The compass follows announced objectives** (`DW1017`): an objective that
/// states `compass: shown` and is not announced is refused.
pub fn check_compass(c: &Campaign) -> (Vec<Diagnostic>, CompassBinding) {
    let guidance = &c.quests.content.guidance;
    let mut d = Vec::new();
    let mut b = CompassBinding::default();
    for (qi, q) in c.quests.content.quests.iter().enumerate() {
        for (oi, o) in q.objectives.iter().enumerate() {
            b.objectives += 1;
            if o.tracked(guidance) {
                b.tracked += 1;
                if o.compass().is_some() {
                    b.by_field += 1;
                } else {
                    b.by_default += 1;
                }
                continue;
            }
            if o.compass() != Some(delvewright_dsl::Visibility::Shown) || o.announced(guidance) {
                continue;
            }
            b.refused += 1;
            let id = o.id().as_str();
            let why = if o.title().is_none_or(|t| t.trim().is_empty()) {
                "has no `title`"
            } else if o.announcement().is_some() {
                "states `announcement: hidden`"
            } else {
                "falls under the campaign's `guidance.announcements: hidden`"
            };
            d.push(Diagnostic::new(
                DW_COMPASS_UNTOLD,
                "quests",
                format!("/content/quests/{qi}/objectives/{oi}/compass"),
                format!(
                    "objective `{id}` states `compass: shown` and is not announced — it {why}. \
                     The compass follows only an objective the party has been told about: it \
                     would point at a thing the player has no name for, and the line that says \
                     what is followed would have nothing to say. Announce `{id}` (give it a \
                     `title` and let its announcement show), or remove the `compass` field."
                ),
            ));
        }
    }
    (d, b)
}

// ---------------------------------------------------------------------------
// DW1016 — a highlight lights a thing (spec-0104 §7.5)
// ---------------------------------------------------------------------------

/// What [`check_highlights`] judged, stated whichever way it went.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HighlightBinding {
    /// Acts that admit a highlight: `interact`, `collect`, `talk-to` and
    /// `kill` objectives, and every trigger.
    pub acts: usize,
    /// Highlights declared.
    pub highlights: usize,
    /// Of those, on a block (an `interact`, a `collect`'s container, a `use` or
    /// `strike` trigger).
    pub on_block: usize,
    /// Of those, on a body (a `talk-to`'s NPC, a `kill`'s wave, a
    /// `strike-npc`'s NPC).
    pub on_body: usize,
    /// Refused: nothing to light.
    pub refused: usize,
}

impl HighlightBinding {
    /// The one line a run prints about highlights.
    pub fn line(&self) -> String {
        format!(
            "highlight binding: {} highlight(s) over {} act(s) — {} on a block, {} on a body; {} \
             refused",
            self.highlights, self.acts, self.on_block, self.on_body, self.refused
        )
    }
}

/// **A highlight lights a thing** (`DW1016`): a `highlight` on a `collect`
/// dropped by a wave, or on an `approach`, `step` or `strike-assembly`
/// trigger, is refused.
pub fn check_highlights(c: &Campaign) -> (Vec<Diagnostic>, HighlightBinding) {
    use delvewright_dsl::TriggerOn;
    let mut d = Vec::new();
    let mut b = HighlightBinding::default();
    for (qi, q) in c.quests.content.quests.iter().enumerate() {
        for (oi, o) in q.objectives.iter().enumerate() {
            if matches!(o, Objective::ReachAnchor { .. }) {
                continue;
            }
            b.acts += 1;
            if o.highlight().is_none() {
                continue;
            }
            b.highlights += 1;
            match o {
                Objective::Collect {
                    dropped_by: Some(wave),
                    ..
                } => {
                    b.refused += 1;
                    let id = o.id().as_str();
                    d.push(Diagnostic::new(
                        DW_HIGHLIGHT_INERT,
                        "quests",
                        format!("/content/quests/{qi}/objectives/{oi}/highlight"),
                        format!(
                            "`collect` objective `{id}` declares `highlight` and its items fall \
                             from wave `{}`: no container stands for the glow to light, so the \
                             declaration lights nothing. Remove `highlight`, or give the \
                             objective a thing to light (the wave's `kill` objective can carry \
                             the highlight on its bodies).",
                            wave.as_str()
                        ),
                    ));
                }
                Objective::Collect { gathered: true, .. } => {
                    b.refused += 1;
                    let id = o.id().as_str();
                    d.push(Diagnostic::new(
                        DW_HIGHLIGHT_INERT,
                        "quests",
                        format!("/content/quests/{qi}/objectives/{oi}/highlight"),
                        format!(
                            "`collect` objective `{id}` declares `highlight` and its item is \
                             `gathered`: the world supplies it and the engine places nothing, \
                             so no block or body stands for the glow to light. Remove \
                             `highlight`, or give the glow a thing to light (an `interact` on \
                             the place where the item is got can carry it)."
                        ),
                    ));
                }
                Objective::TalkTo { .. } | Objective::Kill { .. } => b.on_body += 1,
                Objective::When { whereabouts, .. } => {
                    use delvewright_dsl::{Where, Whereabouts};
                    let what = match whereabouts {
                        None => "it states no `where`, so it is about no body",
                        Some(Where::List(_)) => {
                            "its `where` is a list of places, and a highlight lights the one \
                             body an objective is about"
                        }
                        Some(Where::One(p)) if p.when.is_some() => {
                            "its `where` is under a gate, and a highlight lights the one body \
                             an objective is about in every state of the story"
                        }
                        Some(Where::One(p)) => match p.place {
                            Whereabouts::Npc(_) | Whereabouts::Wave(..) => {
                                b.on_body += 1;
                                continue;
                            }
                            Whereabouts::Waves(..) => {
                                "its `where` names several waves, and a highlight lights one"
                            }
                            Whereabouts::Anchor(_) => {
                                "its `where` names a place, where nothing of the objective's stands"
                            }
                        },
                    };
                    b.refused += 1;
                    d.push(Diagnostic::new(
                        DW_HIGHLIGHT_INERT,
                        "quests",
                        format!("/content/quests/{qi}/objectives/{oi}/highlight"),
                        format!(
                            "`when` objective `{}` declares `highlight`, and {what}: there is no \
                             body for the glow to light. Remove `highlight`, name the `npc` or \
                             the one `wave` in `where`, or put the highlight on the trigger or \
                             the press the player acts on.",
                            o.id().as_str()
                        ),
                    ));
                }
                _ => b.on_block += 1,
            }
        }
    }
    for (ti, t) in c.quests.content.triggers.iter().enumerate() {
        b.acts += 1;
        // A wipe is no press: its `highlight` is `DW1052`'s, with its other
        // press fields.
        if t.highlight.is_none() || t.on == TriggerOn::Wipe {
            continue;
        }
        b.highlights += 1;
        let what = match &t.on {
            TriggerOn::Use | TriggerOn::Strike | TriggerOn::Shot => {
                b.on_block += 1;
                continue;
            }
            TriggerOn::StrikeNpc { .. }
            | TriggerOn::StrikeActor { .. }
            | TriggerOn::UseActor { .. } => {
                b.on_body += 1;
                continue;
            }
            TriggerOn::UseItem { .. } => "a `use-item` watches a place a body stands in",
            TriggerOn::When { .. } => "a `when` watches a condition turn true",
            TriggerOn::Wipe => continue,
            TriggerOn::Approach { .. } => "an `approach` watches a place a body stands in",
            TriggerOn::Step => "a `step` watches the cell a body steps into",
            TriggerOn::StrikeAssembly { .. } => {
                "a `strike-assembly` strikes an assembly of display entities the engine lights \
                 as no one body"
            }
        };
        b.refused += 1;
        d.push(Diagnostic::new(
            DW_HIGHLIGHT_INERT,
            "quests",
            format!("/content/triggers/{ti}/highlight"),
            format!(
                "trigger `{}` declares `highlight`, and {what}: there is no block or body for the \
                 glow to light. Remove `highlight`, or make the act one with a thing to light (a \
                 `use` or `strike` on a block, a `strike-npc` on a person).",
                t.id.as_str()
            ),
        ));
    }
    // spec-0117 §3b: every other pressable, and a stake's place, lights a block.
    let q = &c.quests.content;
    let others = q
        .shortcuts
        .iter()
        .map(|s| s.highlight.is_some())
        .chain(q.shops.iter().map(|s| s.highlight.is_some()))
        .chain(q.stakes.iter().map(|s| s.highlight.is_some()))
        .chain(
            q.traps
                .iter()
                .filter_map(|t| t.disarm.as_ref())
                .map(|d| d.highlight.is_some()),
        )
        .chain(
            q.timed_gates
                .iter()
                .filter_map(|g| g.disarm.as_ref())
                .map(|d| d.highlight.is_some()),
        );
    let mut bonfires = Vec::new();
    delvewright_dsl::for_each_campaign_effect(c, &mut |_, _, eff| {
        if let delvewright_dsl::Verb::Bonfire { highlight, .. } = &eff.verb {
            bonfires.push(highlight.is_some());
        }
    });
    for lit in others.chain(bonfires) {
        b.acts += 1;
        if lit {
            b.highlights += 1;
            b.on_block += 1;
        }
    }
    (d, b)
}
