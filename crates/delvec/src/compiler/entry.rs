//! **The entry atom at the build** (spec-0148 §7): a condition's clause that
//! reads the state of a block a member acts on — a lever thrown, a plate
//! stood on, a target hit — judged against the world as assembled and the one
//! account of what a cell may hold, and its attainment proven.
//!
//! The clause's half of the reading is `compiler::condition`'s, at load: one
//! `{{pos:…}}` name, one bare id with one property, and an input of a member
//! the behaviour table says sets that property to the value asked
//! ([`delvewright_dsl::EntryAtom`]). The cell's half is here (§7.1): the named
//! cell holds a block of that id as assembled, and nothing in the account —
//! the engine's writes, the content's read and bounded writes, a declared
//! frame — may write it ([`crate::compiler::mayhold::writers_of`]). A clause
//! that fails either is opaque, and the ledger says which ([`judge`]).
//!
//! The attainment (§7.2) is the proof each input already has: a `use` is a
//! stance the party reaches from which the click lands on the block
//! ([`crate::compiler::nav::entry_use_stance`], the one click question a
//! press is judged by), else `DW0426`; a `shot` is a bow and arrows in supply
//! by the step (`DW1090`) and a stance an arrow's arc reaches the block from
//! (`DW1091`); a `touch` is the step's own place, the cell one body stands in
//! (`DW0850`, `compiler::reach::check_when_places`). A value that lapses is
//! pressed from the step's stand where it has one, else `DW0850`. A `when`
//! the path performs over a clause the build finds opaque is `DW1157`.

use delvewright_dsl::blockshape::{Hold, PlayerInput};
use delvewright_dsl::{ClauseAtom, Conditions, EntryAtom};

use crate::compiler::blockstate::BlockMap;
use crate::compiler::failure::Failure;
use crate::compiler::nav::World;
use crate::compiler::plan::{EntrySet, Plan, Step, WhenOf};

/// **The line that leaves a block in the state an input leaves it in**
/// (spec-0148 §7.2): `setblock <cell> <id>[<property>=<value>] strict`. No
/// command presses a block; one dispatch serves every input. The one writer
/// of it: a generated PackTest's condition drive and a trial's establishment
/// of a `when` step's `stays` rows both write it.
pub fn state_line(at: [i32; 3], block: &str, property: &str, value: &str) -> String {
    format!(
        "setblock {} {} {} {block}[{property}={value}] strict",
        at[0], at[1], at[2]
    )
}

/// How a value holds, as the behaviour table and the exported path spell it.
pub fn hold_word(h: Hold) -> String {
    match h {
        Hold::Stays => "stays".to_string(),
        Hold::While => "while".to_string(),
        Hold::Lapses(t) => format!("lapses={t}"),
    }
}

/// One entry atom of a declared condition, judged at the build.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Judged {
    /// The condition's id.
    pub condition: String,
    /// The clause's index in its `test`.
    pub clause: usize,
    /// The clause as written.
    pub text: String,
    /// The atom the load-time reading made of it.
    pub atom: EntryAtom,
    /// The named cell, where the anchor resolves to a point.
    pub cell: Option<[i32; 3]>,
    /// `None` when it is an entry; else why the clause is opaque.
    pub why: Option<String>,
}

/// The id of a block state string (`minecraft:lever[face=wall]` → `minecraft:lever`).
fn id_of(state: &str) -> &str {
    state.split_once('[').map_or(state, |(id, _)| id)
}

/// The value one property holds in a block state string.
fn property_of<'s>(state: &'s str, property: &str) -> Option<&'s str> {
    let (_, rest) = state.split_once('[')?;
    rest.trim_end_matches(']').split(',').find_map(|kv| {
        let (k, v) = kv.split_once('=')?;
        (k.trim() == property).then_some(v.trim())
    })
}

/// **Every entry atom of `plan`'s campaign, judged** (spec-0148 §7.1), in
/// condition and clause order: the named cell holds a block of the atom's id
/// as assembled in `blocks`; nothing in the account may write the cell; and,
/// where no act attains the value, the cell is assembled with it. Returned
/// beside the state each atom's cell is assembled with, by cell, which the
/// plan it makes carries ([`Plan::with_entry_assembled`]).
#[allow(clippy::type_complexity)]
pub fn judge(
    plan: &Plan,
    blocks: &BlockMap,
) -> (Vec<Judged>, std::collections::BTreeMap<[i32; 3], String>) {
    let mut out = Vec::new();
    let mut assembled = std::collections::BTreeMap::new();
    for r in Conditions::of(plan.campaign).iter() {
        for (k, (text, a)) in r.clauses.iter().enumerate() {
            let ClauseAtom::Entry(e) = a else { continue };
            let cell = crate::compiler::pressable::point_of(plan, &e.anchor);
            let why = match cell {
                None => Some(format!(
                    "`{}` resolves to no point in the built world",
                    e.anchor
                )),
                Some(c) => {
                    let state = blocks.get(&c).map_or("minecraft:air", |s| s.as_str());
                    assembled.insert(c, state.to_string());
                    let writers = crate::compiler::mayhold::writers_of(plan, c);
                    if id_of(state) != e.block {
                        Some(format!(
                            "the cell {c:?} at `{}` holds `{}` as assembled, not `{}`",
                            e.anchor,
                            id_of(state),
                            e.block
                        ))
                    } else if !writers.is_empty() {
                        Some(format!(
                            "the cell {c:?} at `{}` may be written by {}, so its state is not \
                             only a member's act",
                            e.anchor,
                            writers.join("; ")
                        ))
                    } else if e.attained_by.is_empty()
                        && property_of(state, &e.property) != Some(e.value.as_str())
                    {
                        Some(format!(
                            "no act of a member sets `{}={}` on `{}`, and the cell {c:?} is \
                             assembled with another value",
                            e.property, e.value, e.block
                        ))
                    } else {
                        None
                    }
                }
            };
            out.push(Judged {
                condition: r.id.as_str().to_string(),
                clause: k,
                text: text.clone(),
                atom: e.clone(),
                cell,
                why,
            });
        }
    }
    (out, assembled)
}

/// **Which rows of a path's `when` steps owe an act** (spec-0148 §7.1: an
/// atom that holds as the cell stands owes none), aligned with `steps` and
/// each step's `sets`. A row is owed unless its cell already holds the value
/// when the party reaches the step: as assembled (`assembled`, the build's
/// reading, [`Plan::entry_assembled`]), then as each earlier row the path
/// performs leaves it — a value that `stays` stands, one that holds only
/// while a body is there or for its ticks does not. Every input is asked the
/// same question; nothing but the party's acts writes such a cell
/// ([`judge`]). A cell the build has not read owes its act.
pub fn owed(
    steps: &[Step],
    assembled: Option<&std::collections::BTreeMap<[i32; 3], String>>,
) -> Vec<Vec<bool>> {
    let mut now: std::collections::BTreeMap<([i32; 3], String), String> =
        std::collections::BTreeMap::new();
    steps
        .iter()
        .map(|s| {
            let Step::When { sets, .. } = s else {
                return Vec::new();
            };
            sets.iter()
                .map(|e| {
                    let key = (e.cell, e.property.clone());
                    let holds = now.get(&key).map(String::as_str).or_else(|| {
                        assembled
                            .and_then(|a| a.get(&e.cell))
                            .and_then(|st| property_of(st, &e.property))
                    }) == Some(e.value.as_str());
                    if holds {
                        return false;
                    }
                    if matches!(e.hold, Hold::Stays) {
                        now.insert(key, e.value.clone());
                    }
                    true
                })
                .collect()
        })
        .collect()
}

/// What the entry atoms bound, zeroes included (spec-0148 §13, the binding
/// line's `entries` part).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct Counts {
    /// Entry atoms the build confirmed.
    pub atoms: usize,
    /// Of them, attained by a use, a touch, a shot.
    pub by_use: usize,
    /// Attained by a touch.
    pub by_touch: usize,
    /// Attained by a shot.
    pub by_shot: usize,
    /// `block` clauses opaque: at load or at the build.
    pub opaque: usize,
}

/// **The counts of `judged`**, with every `block` clause of the campaign's
/// conditions that the load-time reading left opaque.
pub fn counts(plan: &Plan, judged: &[Judged]) -> Counts {
    let mut c = Counts::default();
    for j in judged {
        if j.why.is_some() {
            c.opaque += 1;
            continue;
        }
        c.atoms += 1;
        match j.atom.act().map(|(i, _)| i) {
            Some(PlayerInput::Use) => c.by_use += 1,
            Some(PlayerInput::Touch) => c.by_touch += 1,
            Some(PlayerInput::Shot) => c.by_shot += 1,
            _ => {}
        }
    }
    for r in Conditions::of(plan.campaign).iter() {
        for (text, a) in &r.clauses {
            if matches!(a, ClauseAtom::Opaque { .. } | ClauseAtom::Refused) && is_block_clause(text)
            {
                c.opaque += 1;
            }
        }
    }
    c
}

/// Whether a clause as written tests a block (`if block …`, `unless block …`).
fn is_block_clause(text: &str) -> bool {
    let mut w = text.split_whitespace();
    matches!(w.next(), Some("if" | "unless")) && w.next() == Some("block")
}

/// The condition a `when` step waits on.
fn condition_of<'c>(plan: &'c Plan, of: &WhenOf) -> Option<&'c str> {
    let c = &plan.campaign.quests.content;
    match of {
        WhenOf::Objective(id) => c
            .quests
            .iter()
            .flat_map(|q| &q.objectives)
            .find(|o| o.id().as_str() == id)
            .and_then(|o| o.when_condition())
            .map(|c| c.as_str()),
        WhenOf::Trigger(id) => c
            .triggers
            .iter()
            .find(|t| t.id.as_str() == id)
            .and_then(|t| t.on.when_condition())
            .map(|c| c.as_str()),
    }
}

/// What the attainment proof examined (spec-0148 §7.2), zeroes included.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct Binding {
    /// `when` steps that set a block.
    pub steps: usize,
    /// Each row: the step, the input, the cell and the stance it is set from
    /// (a touch's is the step's own place).
    pub rows: Vec<Row>,
}

/// One block a step sets: the step, the input, the cell and the stance.
pub type Row = (String, &'static str, [i32; 3], Option<[i32; 3]>);

impl Binding {
    /// The binding line.
    pub fn line(&self) -> String {
        let rows: Vec<String> = self
            .rows
            .iter()
            .map(|(of, input, cell, at)| match at {
                Some(at) => format!("`{of}` {input} {cell:?} from {at:?}"),
                None => format!("`{of}` {input} {cell:?} in its place"),
            })
            .collect();
        format!(
            "entry binding (DW0426/DW0850/DW1090/DW1091/DW1157): {} when step(s) set {} block(s){}{}",
            self.steps,
            self.rows.len(),
            if rows.is_empty() { "" } else { ": " },
            rows.join("; ")
        )
    }
}

/// **The attainment proof** (spec-0148 §7.1, §7.2) over the build's final
/// world: every `when` step the path performs waits only on entry atoms the
/// build confirms (`DW1157`), and each block it sets is set from a stance the
/// party reaches — a use's click lands (`DW0426`), a shot owes a bow and
/// arrows by the step (`DW1090`) and an arc (`DW1091`), and a value that
/// lapses is set from the step's own stand — a use within the hand's reach of
/// it, a shot within a shot's own range and arc (`DW0850`).
pub fn check(plan: &Plan, world: &World, judged: &[Judged]) -> Result<Binding, Failure> {
    use crate::compiler::crosshair::BLOCK_INTERACTION_REACH;
    let stances = crate::compiler::nav::fix_stances(plan, world);
    let owes = owed(&plan.critical_path, plan.entry_assembled.as_ref());
    let mut b = Binding::default();
    for (step, s) in plan.critical_path.iter().enumerate() {
        let Step::When {
            of, place, sets, ..
        } = s
        else {
            continue;
        };
        let what = crate::compiler::plan::when_words(of);
        if let Some(cid) = condition_of(plan, of)
            && let Some(j) = judged
                .iter()
                .find(|j| j.condition == cid && j.why.is_some())
        {
            return Err(Failure::new(
                crate::compiler::condition::DW_OBJECTIVE_ON_UNLEANED_CONDITION,
                format!(
                    "{what} waits on `{cid}`, whose clause `{}` is no entry the engine can \
                     lean on: {}. A condition reads a member's act on a block only where the \
                     block is the piece's own and nothing else writes its cell. Name a cell \
                     whose piece holds the block and that no write reaches, or let the story \
                     set a flag and wait on that",
                    j.text,
                    j.why.as_deref().unwrap_or_default()
                ),
            ));
        }
        if !owes[step].iter().any(|o| *o) {
            continue;
        }
        b.steps += 1;
        let stand = place.and(stances.get(of.id()).copied());
        for (k, e) in sets.iter().enumerate() {
            if !owes[step][k] {
                continue;
            }
            let at = match e.input {
                PlayerInput::Touch => None,
                PlayerInput::Use if e.lapses() && stand.is_some() => {
                    let at = stand.expect("checked");
                    if !crate::compiler::click::meets(
                        &crate::compiler::click::Scene::new(world),
                        crate::compiler::click::Eye::Foot(at),
                        &crate::compiler::click::Target::pressed(e.cell, &e.block),
                        crate::compiler::click::Input::Use,
                    )
                    .meets()
                    {
                        return Err(Failure::new(
                            crate::compiler::reach::DW_REACH_UNCOMPLETABLE,
                            format!(
                                "{what} needs `{}` at `{}` set while a member stands in its \
                                 place, and the value lapses a few ticks after it is pressed: \
                                 the member at {at:?} cannot reach the block at {:?}, so one \
                                 body never holds both at once. Put the block within reach of \
                                 the place, or use a block that stays set",
                                e.block, e.anchor, e.cell
                            ),
                        ));
                    }
                    Some(at)
                }
                PlayerInput::Shot => {
                    let held =
                        |items: &[&str]| plan.movement.first_held(items).is_some_and(|s| s <= step);
                    if !(held(crate::compiler::nav::LAUNCHERS)
                        && held(crate::compiler::nav::ARROWS))
                    {
                        return Err(Failure::new(
                            delvewright_dsl::SHOT_UNTARGETED,
                            format!(
                                "{what} needs `{}` at `{}` hit by a member's arrow at \
                                 critical-path step {step}, and no source the campaign gives \
                                 puts a bow (or a crossbow) and arrows in a hand by then — a \
                                 target nobody can shoot. Give both before it: a class kit, a \
                                 `give-item` on an earlier beat, a container on the way",
                                e.block, e.anchor
                            ),
                        ));
                    }
                    // A value that lapses is hit from the step's own stand,
                    // judged by a shot's own range and arc from there.
                    if e.lapses()
                        && let Some(at) = stand
                    {
                        if crate::compiler::nav::shot_stance_aimed(
                            world,
                            &std::iter::once(at).collect(),
                            e.cell,
                            crate::compiler::nav::Aim::Face,
                        )
                        .is_none()
                        {
                            return Err(Failure::new(
                                crate::compiler::reach::DW_REACH_UNCOMPLETABLE,
                                format!(
                                    "{what} needs `{}` at `{}` hit by a member's arrow while a \
                                     member stands in its place, and the value lapses a few \
                                     ticks after the hit: no full-drawn arrow's arc reaches \
                                     {:?} from the member at {at:?} between {} and {} blocks \
                                     of it, so one body never holds both at once. Put the \
                                     block in a clear line between {} and {} blocks of the \
                                     place, or use a block that stays set",
                                    e.block,
                                    e.anchor,
                                    e.cell,
                                    crate::compiler::nav::SHOT_REACH_MIN,
                                    crate::compiler::nav::SHOT_REACH_MAX,
                                    crate::compiler::nav::SHOT_REACH_MIN,
                                    crate::compiler::nav::SHOT_REACH_MAX
                                ),
                            ));
                        }
                        Some(at)
                    } else {
                        match stances.get(&EntrySet::stance_key(of, k)) {
                            Some(c) => Some(*c),
                            None => {
                                return Err(Failure::new(
                                    crate::compiler::nav::DW_SHOT_UNSEEN,
                                    format!(
                                        "{what} needs `{}` at `{}` hit by a member's arrow, and no \
                                     full-drawn arrow's arc reaches {:?} from a cell the party \
                                     stands in between {} and {} blocks of it. Clear the arc, or \
                                     move the block where one reaches it",
                                        e.block,
                                        e.anchor,
                                        e.cell,
                                        crate::compiler::nav::SHOT_REACH_MIN,
                                        crate::compiler::nav::SHOT_REACH_MAX
                                    ),
                                ));
                            }
                        }
                    }
                }
                _ => match stances.get(&EntrySet::stance_key(of, k)) {
                    Some(c) => Some(*c),
                    None => {
                        return Err(Failure::new(
                            crate::compiler::pressable::DW_TRIGGER_UNPRESSABLE,
                            format!(
                                "{what} needs `{}` at `{}` set by a member's hand, and no cell \
                                 the party stands in sees the block at {:?} within {} blocks — \
                                 a block nobody can reach. Give it a stance in reach and in \
                                 sight, or move it beside the way",
                                e.block, e.anchor, e.cell, BLOCK_INTERACTION_REACH
                            ),
                        ));
                    }
                },
            };
            b.rows
                .push((of.id().to_string(), e.input.name(), e.cell, at));
        }
    }
    Ok(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_state_string_is_read_by_id_and_property() {
        let s = "minecraft:lever[face=wall,facing=north,powered=false]";
        assert_eq!(id_of(s), "minecraft:lever");
        assert_eq!(property_of(s, "powered"), Some("false"));
        assert_eq!(property_of(s, "open"), None);
        assert_eq!(id_of("minecraft:stone"), "minecraft:stone");
        assert_eq!(property_of("minecraft:stone", "powered"), None);
    }

    /// spec-0148 §7.1: a row owes its act unless the cell holds the value
    /// when the step comes — as assembled, or as an earlier row that stays
    /// left it; a value that lapses or holds only while a body is there
    /// never stands for a later step; a cell the build has not read owes.
    #[test]
    fn a_row_owes_its_act_unless_the_cell_holds_the_value_when_the_step_comes() {
        use crate::compiler::plan::{EntrySet, Step, WhenOf};
        let row = |cell: [i32; 3], input, value: &str, hold| EntrySet {
            anchor: "a".into(),
            cell,
            block: "minecraft:lever".into(),
            input,
            property: "powered".into(),
            value: value.into(),
            hold,
        };
        let when = |id: &str, sets| Step::When {
            of: WhenOf::Objective(id.into()),
            place: None,
            pos: None,
            items: Vec::new(),
            hand: None,
            sets,
        };
        let (a, b, t) = ([0, 0, 0], [1, 0, 0], [2, 0, 0]);
        let steps = vec![
            when(
                "one",
                vec![
                    row(a, PlayerInput::Use, "true", Hold::Stays),
                    row(b, PlayerInput::Use, "false", Hold::Stays),
                    row(t, PlayerInput::Shot, "true", Hold::Lapses(8)),
                ],
            ),
            when(
                "two",
                vec![
                    row(a, PlayerInput::Use, "true", Hold::Stays),
                    row(t, PlayerInput::Shot, "true", Hold::Lapses(8)),
                ],
            ),
        ];
        let assembled: std::collections::BTreeMap<[i32; 3], String> = [
            (a, "minecraft:lever[powered=false]".to_string()),
            (b, "minecraft:lever[powered=false]".to_string()),
            (t, "minecraft:lever[powered=false]".to_string()),
        ]
        .into();
        assert_eq!(
            owed(&steps, Some(&assembled)),
            vec![vec![true, false, true], vec![false, true]]
        );
        assert_eq!(
            owed(&steps, None),
            vec![vec![true, true, true], vec![false, true]],
            "unread cells owe their act; a stayed value still stands"
        );
    }

    #[test]
    fn a_block_clause_is_told_by_its_words() {
        assert!(is_block_clause(
            "if block {{pos:a}} minecraft:lever[powered=true]"
        ));
        assert!(is_block_clause(
            "unless block {{pos:a}} minecraft:lever[powered=true]"
        ));
        assert!(!is_block_clause("if blocks 0 0 0 1 1 1 2 2 2 all"));
        assert!(!is_block_clause("if score {{score:flag/a}} matches 1"));
    }
}
