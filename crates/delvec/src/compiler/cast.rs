//! The NPC scene ledger (spec-0020, `DW0460`–`DW0467`).
//!
//! ## Why the ledger exists
//!
//! An NPC used to carry **one dialogue tree for the whole campaign**. Owner
//! playtest, island round 12: after the climactic escape, `npc/perimedes` still
//! offered "Tell me what he is." and "Is there another way out?" — premise
//! questions absurd once the story has moved on. Per-node retirement was
//! *possible* (option-level flag gates) but authors did not reliably reach for
//! it, because nothing ever asked them to.
//!
//! The related defect (island round 8) is the same shape one layer down: two crew
//! NPCs stood forgotten in the stealth alcoves while the player escaped the cave.
//! The compiler held a provable effect history — spawn/move/despawn per NPC, beat
//! by beat — that nobody compared against the story's intent, because the intent
//! was never written down.
//!
//! The `cast` block writes the intent down. Every quest declares, for every live
//! NPC, **where** it is, **what it is doing**, and **what its right-click
//! offers**; this module compares the declaration against the effect history and
//! resolves it into the scenes the emitter swaps between.
//!
//! ## The four proofs (spec-0020 §2)
//!
//! 1. **Completeness** (`DW0460`) — every live NPC appears in every quest's
//!    `cast`. A missing entry names the NPC and the quest.
//! 2. **Placement consistency** (`DW0461`) — the declared `at` must equal the
//!    position [`crate::compiler::continuity`]'s replay actually produces when the quest
//!    opens. Declaring an anchor does not teleport anybody.
//! 3. **Dialogue gating** — the declaration *is* the gate. Enforced by
//!    construction rather than by a diagnostic: [`npc_casts`] resolves each
//!    quest's declaration into a scene and the emitter dispatches on it, so the
//!    sleeping giant's awake tree becomes unreachable *because the cast says his
//!    right-click is a sleep-murmur bark*.
//! 4. **Branch honesty** (`DW0462`) — where the history is branch-dependent, a
//!    single flat declaration cannot hold on every reachable branch; the quest
//!    must declare per-branch casts. No optimistic merging: this module inherits
//!    [`crate::compiler::continuity`]'s stance that an indeterminate history is reported,
//!    never guessed at.
//!
//! Supporting rules: `DW0463` (the forcing function — an on-stage placement must
//! say what the character is doing and what right-click offers), `DW0464`
//! (dangling refs), `DW0466`
//! (`"unchanged"` with nothing to carry forward) and `DW0467` (the staleness
//! lint: an NPC whose dialogue never changes across the whole story).

use std::collections::{BTreeMap, BTreeSet};

use delvewright_dsl::{
    Campaign, CastAbsence, CastDialogue, CastDialogueKeyword, CastEntry, CastPlacement, Diagnostic,
};

use crate::compiler::continuity::{self, NpcWhere};
use delvewright_dsl::{DwCode, ExitTier};

delvewright_dsl::dw_code! {
    /// A live NPC is unaccounted for in a quest's `cast` ledger (proof 1).
    pub const DW_CAST_UNACCOUNTED: DwCode = DwCode::new("DW0460", ExitTier::Build, Kind::Report(Intent::CastAccounted));
}
delvewright_dsl::dw_code! {
    /// A declared `at` contradicts the position the effect history produces (proof 2).
    pub const DW_CAST_PLACEMENT: DwCode = DwCode::new("DW0461", ExitTier::Build, Kind::Claim(Claim::Present));
}
delvewright_dsl::dw_code! {
    /// A branch-divergent NPC carries a single flat declaration (proof 4).
    pub const DW_CAST_BRANCH: DwCode = DwCode::new("DW0462", ExitTier::Build, Kind::Claim(Claim::Present));
}
delvewright_dsl::dw_code! {
    /// A cast placement omits the forcing-function fields, or declares them for a
    /// body that is not in the world.
    pub const DW_CAST_INCOMPLETE: DwCode = DwCode::new("DW0463", ExitTier::Build, Kind::Report(Intent::CastAccounted));
}
delvewright_dsl::dw_code! {
    /// A cast entry names something that does not exist (unknown NPC, a dialogue root
    /// that is not a node of that NPC's tree, an empty bark pool).
    pub const DW_CAST_DANGLING: DwCode = DwCode::new("DW0464", ExitTier::Build, Kind::Validity);
}
delvewright_dsl::dw_code! {
    /// `"unchanged"` at an NPC's first appearance: nothing to carry forward.
    pub const DW_CAST_UNCHANGED_FIRST: DwCode = DwCode::new("DW0466", ExitTier::Build, Kind::Validity);
}
delvewright_dsl::dw_code! {
    /// An NPC's dialogue never changes across the whole story (warning).
    pub const DW_CAST_STALE: DwCode = DwCode::new("DW0467", ExitTier::Build, Kind::Report(Intent::DialogueMovesOn));
}
delvewright_dsl::dw_code! {
    /// A `talk-to` objective whose NPC opens nothing that can complete it, at any
    /// scene the ledger can present while that objective is live (see
    /// [`check_talk_answerable`]).
    pub const DW_CAST_UNANSWERABLE: DwCode = DwCode::new("DW0858", ExitTier::Build, Kind::Claim(Claim::Completable));
}
delvewright_dsl::dw_code! {
    /// A cast row names an anchor that BOTH the beat's area and the NPC's own area
    /// answer to, so the name alone does not say which building the body is in.
    pub const DW_CAST_ANCHOR_SHARED: DwCode = DwCode::new("DW0884", ExitTier::Build, Kind::Validity);
}
delvewright_dsl::dw_code! {
    /// A cast clause no runtime state can select: at every state satisfying its own
    /// gate, a later clause of the same quest also passes and overrides it, so its
    /// scene is unreachable by construction (see [`check_clause_liveness`]).
    pub const DW_CAST_DEAD_CLAUSE: DwCode = DwCode::new("DW0846", ExitTier::Build, Kind::Claim(Claim::Declared));
}

/// What an NPC's right-click does during one scene.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SceneAction {
    /// Open this node of the NPC's stage-6 tree (a dialogue root id).
    Root(String),
    /// Speak one line from this pool, cycling deterministically.
    Barks(Vec<String>),
    /// Nothing opens. The interaction is still recorded and consumed.
    Silent,
}

/// One resolved scene in an NPC's ledger.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CastScene {
    /// The 1-based selector value the emitted dispatch uses.
    pub index: u32,
    /// What right-click does.
    pub action: SceneAction,
    /// The quest whose ledger first declared this scene (for artifact naming).
    pub declared_by: String,
}

/// One selector clause: "while this quest has begun (and this branch's flags
/// hold), that scene governs".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CastClause {
    /// The quest whose ledger declared it.
    pub quest: String,
    /// The scene index this clause selects, or `None` for an `"unchanged"`
    /// placement: the clause **makes no claim**. While its gate holds it puts
    /// back whatever governed before its quest's clauses ran, so the NPC answers
    /// as if this quest had not declared it at all. A sibling quest that only
    /// carries an NPC forward therefore never overrides the quest that needs it.
    pub scene: Option<u32>,
    /// Branch gate: every listed flag must be set (per-branch casts). The
    /// placement's gate read to act ([`crate::compiler::plan::ActTerms`]), so
    /// the flags of every condition it leans on are here with its own.
    pub requires_flags: Vec<String>,
    /// Branch gate: no listed flag may be set.
    pub forbids_flags: Vec<String>,
    /// Numeric gate terms (DSL v0.10, spec-0031): the clause selects its scene
    /// only while every comparison holds.
    pub requires_state: Vec<delvewright_dsl::StateCompare>,
    /// Conditions the placement requires and does not lean on (spec-0145
    /// §5.1), by id: each one more `if score … matches 1` on the condition's
    /// holder in the selector, and a term no template drives.
    pub unleaned: Vec<String>,
    /// Index of the declaring placement within its quest's entry for this NPC
    /// (`entry.placements()` order) — what a diagnostic's JSON path needs.
    pub placement: usize,
}

/// One NPC's whole ledger, resolved into the scenes the emitter swaps between.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NpcCast {
    /// The distinct scenes, in declaration order; `scenes[i].index == i + 1`.
    pub scenes: Vec<CastScene>,
    /// The selector clauses in quest-DAG order, then declaration order within a
    /// quest. **Later clauses override earlier ones**, exactly as a later quest
    /// overrides an earlier one — so a per-branch entry lists its fallback first
    /// and its specific branches after. A quest that declares `"unchanged"`
    /// yields a clause with no scene ([`CastClause::scene`]): it emits no new
    /// artifact and claims nothing, so what governs is decided by the other
    /// quests that have begun. [`governing_scene`] is the one evaluation.
    pub by_quest: Vec<CastClause>,
}

/// Resolve every NPC's cast ledger into scenes, in quest-DAG order.
///
/// The single source of truth shared by the proofs below and the emitter: the
/// scene the compiler *checks* and the scene the datapack *shows* are computed
/// once, here. NPCs with no declaration anywhere are absent from the map, and
/// their emission is byte-identical to pre-0.7.
pub fn npc_casts(c: &Campaign) -> BTreeMap<String, NpcCast> {
    let mut out: BTreeMap<String, NpcCast> = BTreeMap::new();
    for qid in quest_dag_order(c) {
        let Some(q) = quest(c, &qid) else { continue };
        for (npc, entry) in &q.cast {
            // Every placement gets its own selector clause, so a per-branch entry
            // really does dispatch per branch. A declared absence
            // (`"offstage"`/`"dead"`) carries no dialogue and so yields no clause:
            // an NPC who is not in the world has no body to right-click.
            for (pi, p) in entry.placements().into_iter().enumerate() {
                let Some(dialogue) = &p.dialogue else {
                    continue;
                };
                let cast = out.entry(npc.as_str().to_string()).or_default();
                let idx = match dialogue {
                    // `"unchanged"`: this quest makes no claim on the
                    // right-click. Resolved at run time, never to a scene
                    // picked here: the clause ranked before it may belong to a
                    // sibling quest, another branch, or this quest's own other
                    // placement, and none of those is what governs.
                    CastDialogue::Keyword(CastDialogueKeyword::Unchanged) => None,
                    _ => {
                        let action = match dialogue {
                            CastDialogue::Keyword(CastDialogueKeyword::None) => SceneAction::Silent,
                            CastDialogue::Barks(b) => SceneAction::Barks(b.barks.clone()),
                            CastDialogue::Root(r) => SceneAction::Root(r.as_str().to_string()),
                            CastDialogue::Keyword(CastDialogueKeyword::Unchanged) => unreachable!(),
                        };
                        // Re-declaring the same scene reuses its index, so a
                        // repeated root id costs no extra artifact (it is still
                        // flagged as staleness by `DW0467`).
                        match cast.scenes.iter().find(|s| s.action == action) {
                            Some(s) => Some(s.index),
                            None => {
                                let index = cast.scenes.len() as u32 + 1;
                                cast.scenes.push(CastScene {
                                    index,
                                    action,
                                    declared_by: qid.clone(),
                                });
                                Some(index)
                            }
                        }
                    }
                };
                let act = crate::compiler::plan::ActTerms::of(c, p.gate());
                cast.by_quest.push(CastClause {
                    quest: qid.clone(),
                    scene: idx,
                    requires_flags: act.requires_flags,
                    forbids_flags: act.forbids_flags,
                    requires_state: act.requires_state,
                    unleaned: act.unleaned,
                    placement: pi,
                });
            }
        }
    }
    out
}

/// Whether a placement's branch gate holds under `flags`.
///
/// This is the emitted `cast_<npc>` selector's own gate, spelled once: the
/// clause it writes is `if <quest active> [if/unless each flag] run set <scene>`.
/// [`crate::compiler::branch`]'s `DW0483` and [`station`] both read it, so "which
/// placement governs this branch" has exactly one answer in the compiler.
pub fn selects(
    p: &CastPlacement,
    flags: &BTreeSet<String>,
    conditions: &delvewright_dsl::Conditions,
) -> bool {
    p.gate()
        .to_act(conditions)
        .requires_flags()
        .iter()
        .all(|f| flags.contains(f.as_str()))
        && !p
            .gate()
            .to_act(conditions)
            .forbids_flags()
            .iter()
            .any(|f| flags.contains(f.as_str()))
}

/// Where the ledger stations one NPC at one beat, once a branch's flags are
/// known.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum Station<'a> {
    /// On stage at this mark: the anchor and the offset from it (spec-0066).
    At(&'a str, [i32; 3]),
    /// Declared out of the world (`"offstage"` / `"dead"`).
    Absent(CastAbsence),
}

/// The cast row that governs `npc` while the party plays `upto_quest`, under the
/// flags held at that moment — the ledger's answer to "where is this body?".
///
/// Resolution mirrors the emitted selector exactly (`cast_selector_fn`), because
/// a second model is how the static anchor and the ledger came to disagree in
/// the first place:
///
/// * clauses accumulate in [`quest_dag_order`] and **later declarations win** —
///   `dw.qa_<quest>` is set when a quest starts and never cleared, so an earlier
///   quest's row keeps governing until a later one replaces it;
/// * only quests that `begun` on this playthrough contribute (a branch never
///   activates the sibling branch's quests, so their clauses never fire);
/// * within one quest, the LAST placement whose gate holds wins — which is what
///   the emitted clause ladder does, and what `DW0483`'s message says it does.
///
/// `None` when no begun quest up to `upto_quest` declares this NPC at all: a
/// pre-0.7 campaign with no ledger, whose callers keep their old behavior.
pub fn station<'a>(
    c: &'a Campaign,
    npc: &str,
    upto_quest: &str,
    begun: &BTreeSet<String>,
    flags: &BTreeSet<String>,
) -> Option<Station<'a>> {
    let mut out = None;
    for qid in quest_dag_order(c) {
        if begun.contains(&qid)
            && let Some(q) = quest(c, &qid)
            && let Some((_, entry)) = q.cast.iter().find(|(k, _)| k.as_str() == npc)
        {
            if let Some(absence) = entry.absence() {
                out = Some(Station::Absent(absence));
            } else if let Some(p) = entry
                .placements()
                .into_iter()
                .rfind(|p| selects(p, flags, delvewright_dsl::Conditions::of(c)))
            {
                out = Some(match (p.at.anchor(), p.at.absence()) {
                    (Some(a), _) => Station::At(
                        a.as_str(),
                        p.at.mark().map(|m| m.offset).unwrap_or([0, 0, 0]),
                    ),
                    (None, Some(absence)) => Station::Absent(absence),
                    // `CastPlace` is a mark or an absence; nothing else exists.
                    (None, None) => unreachable!("a cast place is a mark or an absence"),
                });
            }
        }
        if qid == upto_quest {
            break;
        }
    }
    out
}

/// The placement that carries a quest's declaration for the whole-story lints
/// (`DW0466`/`DW0467`): the flat form, or the first per-branch placement. Those
/// lints ask "did this NPC's dialogue advance between beats?", which is a
/// question about the story, not about one branch — so they read one
/// representative placement rather than the cross-product of branches.
fn governing_placement(entry: &CastEntry) -> Option<&CastPlacement> {
    entry.placements().into_iter().next()
}

/// Run every cast-ledger proof over the campaign.
pub fn check_cast(c: &Campaign) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    let timeline = continuity::replay(c);
    let order = quest_dag_order(c);
    let npc_ids: BTreeSet<String> = c
        .npcs
        .content
        .npcs
        .iter()
        .map(|n| n.id.as_str().to_string())
        .collect();

    for qid in &order {
        let Some(q) = quest(c, qid) else { continue };
        let qi = quest_index(c, qid);
        let here = timeline.at_quest_start.get(qid);

        // --- proof 1: completeness -------------------------------------------
        for npc in &npc_ids {
            if q.cast.iter().any(|(k, _)| k.as_str() == npc.as_str()) {
                continue;
            }
            let live = match here.and_then(|m| m.get(npc)) {
                Some(NpcWhere::At(_)) | Some(NpcWhere::Indeterminate(_)) => true,
                Some(NpcWhere::Offstage) | None => false,
            };
            if !live {
                continue;
            }
            diags.push(Diagnostic::new(
                DW_CAST_UNACCOUNTED,
                "quests",
                format!("/content/quests/{qi}/cast"),
                format!(
                    "npc `{npc}` is live during quest `{qid}` but is unaccounted for in its \
                     `cast` — say where they are and what they are doing, or remove them from \
                     the world (`despawn-npc`) and declare them `\"offstage\"`/`\"dead\"`. An \
                     NPC nobody placed is how two crew members ended up standing forgotten in \
                     the alcoves while the player escaped"
                ),
            ));
        }

        for (npc, entry) in &q.cast {
            let npc_s = npc.as_str();
            let path = format!("/content/quests/{qi}/cast/{npc_s}");

            // --- dangling: the NPC itself ------------------------------------
            if !npc_ids.contains(npc_s) {
                diags.push(Diagnostic::new(
                    DW_CAST_DANGLING,
                    "quests",
                    path.clone(),
                    format!(
                        "quest `{qid}` casts `{npc_s}`, which is not a stage-2 npc — declare it in \
                         stage 2 or drop the entry"
                    ),
                ));
                continue;
            }

            let placements = entry.placements();

            // --- proof 4: branch honesty -------------------------------------
            let indeterminate = match here.and_then(|m| m.get(npc_s)) {
                Some(NpcWhere::Indeterminate(reason)) => Some(*reason),
                _ => None,
            };
            if let Some(reason) = indeterminate
                && placements.len() < 2
            {
                diags.push(Diagnostic::new(
                    DW_CAST_BRANCH,
                    "quests",
                    path.clone(),
                    format!(
                        "quest `{qid}` gives npc `{npc_s}` a single flat cast entry, but its \
                         position when this quest opens is branch-dependent: {reason}. One \
                         declaration cannot be true on every reachable branch, and merging them \
                         optimistically is how a ledger starts lying. Declare per-branch casts — a \
                         list of placements, each gated by the `requires_flags`/`forbids_flags` \
                         that select its branch"
                    ),
                ));
            }

            // --- per-placement checks ----------------------------------------
            for (i, p) in placements.iter().enumerate() {
                let ppath = if placements.len() > 1 {
                    format!("{path}/{i}")
                } else {
                    path.clone()
                };
                check_placement_shape(p, &ppath, npc_s, qid, &mut diags);
                check_placement_refs(c, p, &ppath, npc_s, &mut diags);
                if indeterminate.is_none() {
                    check_placement_position(p, &ppath, npc_s, qid, here, &mut diags);
                }
            }

            // The bare `"dead"`/`"offstage"` keyword form: still a position claim.
            if let Some(absence) = entry.absence()
                && indeterminate.is_none()
            {
                check_absence_position(absence, &path, npc_s, qid, here, &mut diags);
            }
        }
    }

    diags.extend(check_unchanged_and_staleness(c, &order));
    diags.extend(check_clause_liveness(c));
    diags.extend(check_talk_answerable(c).0);
    diags
}

// ---------------------------------------------------------------------------
// An objective that cannot be completed is refused (DW0858)
// ---------------------------------------------------------------------------

/// What a proof knows of one clause's gate at a state.
#[derive(Clone, Copy, PartialEq, Eq)]
enum GateAt {
    /// It holds.
    Holds,
    /// It does not hold.
    Fails,
    /// It may hold: it reads a datum or a condition the state does not fix.
    Open,
}

/// A clause's gate at a state whose flags are exactly `flags`: the flag terms
/// are decided, and a datum term or a condition the proof cannot lean on
/// leaves a gate whose flag terms pass open.
fn gate_at(cl: &CastClause, flags: &BTreeSet<String>) -> GateAt {
    let by_flags = cl.requires_flags.iter().all(|f| flags.contains(f))
        && !cl.forbids_flags.iter().any(|f| flags.contains(f));
    if !by_flags {
        GateAt::Fails
    } else if cl.requires_state.is_empty() && cl.unleaned.is_empty() {
        GateAt::Holds
    } else {
        GateAt::Open
    }
}

/// The scenes that can govern `cast`'s NPC once exactly the quests in `begun`
/// have begun and the flags in `flags` are set.
///
/// It is [`governing_scene`] read with every open gate both ways: walk the
/// begun quests from the last-ranked down and each quest's clauses from its
/// last, collecting every scene whose gate does not fail. A clause whose gate
/// holds decides its quest: a scene stops the walk — unless an `"unchanged"`
/// clause after it may pass, which puts back what lies below — and an
/// `"unchanged"` passes the walk to the quest below. `0` (the stage-6 root) is
/// in the answer when the walk reaches the bottom.
fn scenes_that_can_govern(
    cast: &NpcCast,
    begun: &BTreeSet<String>,
    flags: &BTreeSet<String>,
) -> BTreeSet<u32> {
    let mut scenes = BTreeSet::new();
    for block in quest_blocks(cast).into_iter().rev() {
        if !begun.contains(&block[0].quest) {
            continue;
        }
        let mut passes_back = false;
        for cl in block.iter().rev() {
            let gate = gate_at(cl, flags);
            if gate == GateAt::Fails {
                continue;
            }
            match cl.scene {
                Some(i) => {
                    scenes.insert(i);
                    if gate == GateAt::Holds {
                        if !passes_back {
                            return scenes;
                        }
                        break;
                    }
                }
                None if gate == GateAt::Holds => break,
                None => passes_back = true,
            }
        }
    }
    scenes.insert(0);
    scenes
}

/// `cast`'s clauses cut into one run per quest, in ladder order.
fn quest_blocks(cast: &NpcCast) -> Vec<&[CastClause]> {
    let mut blocks: Vec<&[CastClause]> = Vec::new();
    let mut rest = cast.by_quest.as_slice();
    while let Some(first) = rest.first() {
        let n = rest.iter().take_while(|cl| cl.quest == first.quest).count();
        blocks.push(&rest[..n]);
        rest = &rest[n..];
    }
    blocks
}

/// **An objective that cannot be completed is refused** (`DW0858`).
///
/// A `talk-to` objective is finished by pressing a dialogue button. The cast
/// ledger decides what an NPC's right-click opens beat by beat, and `"none"`
/// opens nothing at all — the emitted `dw.cast` dispatch writes no clause for a
/// silent scene, so the interaction is consumed and the tree never appears. A
/// quest that declares its own NPC silent and then asks the player to talk to
/// them has written a beat the player walks up to, presses, and cannot pass.
/// So has a quest whose NPC is overridden: quests that open together all begin
/// at once, and the last-ranked of them that declares a scene for the NPC
/// decides what right-click opens for as long as they are all open.
///
/// Why the checks next door do not see it, and why this is not one of them:
///
/// * `DW0123` measures reachability **from the dialogue tree's entry points** —
///   the stage-6 `root` plus every ledger root, all of them at once. It answers
///   "does a completing option exist anywhere in this tree", never "is that
///   option on screen during the beat that needs it". A campaign can be green
///   there and unwalkable here, which is exactly the shape this catches.
/// * `DW0467` notices an NPC that offers the same thing in **every** quest. That
///   is a staleness lint about a whole story, it is a warning because a static
///   background character is legal, and it says nothing about whether any
///   objective depends on the conversation. Silence in the one quest that needs
///   it does not trip it at all.
/// * The deep fixpoint's `DW0203` is cast-blind by construction: it is monotone
///   and has no notion of *when*, whereas the ledger is entirely about when.
///
/// Every state the objective can be pending in is judged, by the states it
/// cannot leave: a begun quest's `dw.qa_*` is never cleared, so a later-ranked
/// quest whose scene overrides the NPC holds that override until the
/// objective's quest completes. Where some branch world's own fixpoint
/// completes the objective, a world that begins its quest and never completes
/// it — no entry point of the NPC reaches a completing option there — is a
/// fork the story declared away from the objective and is left out (whether
/// that world reaches its ending is `DW0201`'s); where no world completes it,
/// every world that begins the quest is judged. In each judged world, every
/// pending state can
/// still reach the **settled** state — every quest that world's fixpoint
/// begins, and every flag it sets, with this objective held never completed
/// ([`crate::compiler::flow::Flow::settled_while_pending`]), so a quest whose
/// opening waits on this quest's completion, or on a flag only that completion
/// sets, is not in it. **The objective's own `requires_flags` and
/// `forbids_flags` bound the states**: a flag it forbids closes it for good, so
/// the settled state is the one reached with no such flag set, and a state
/// lacking a flag it requires never asks it and is left out — a row that shows
/// another line only where the objective is closed hides nothing, and a row
/// that shows the completing line only there answers nothing. No pending state strands the party exactly when every
/// settled state answers: if one does, every pending state of its world can
/// still reach an answer; if one does not, a party that does what it can
/// before this beat stands in a state it never leaves. At a settled state the
/// scenes that can govern are [`scenes_that_can_govern`], the selector's own
/// order with each clause's flag terms decided by the settled flags (a datum
/// term or a condition the proof cannot lean on is left open), and the state
/// answers when one of them opens a tree from which an option completing the
/// objective is reachable. An objective a later opening
/// answers is legal; one a later opening silences is refused.
/// A silent scene on its own stays legal — an NPC with nothing to say during a
/// quest they are not part of is ordinary and common.
///
/// Inert on a campaign with no ledger (pre-0.7): with no clause to consult there
/// is no scene to be wrong about, and `DW0123` keeps its old verdict unchanged.
fn check_talk_answerable(c: &Campaign) -> (Vec<Diagnostic>, String) {
    use delvewright_dsl::Objective;

    let mut diags = Vec::new();
    let (mut talk_to, mut no_ledger, mut undeclared, mut no_tree, mut never) = (0usize, 0, 0, 0, 0);
    let (mut judged, mut states_judged) = (0usize, 0usize);
    // Settled states of branch worlds that never complete the objective while
    // another world does: forks declared away from it, left out.
    let mut left_out = 0usize;
    let mut sizes: Vec<usize> = Vec::new();
    let casts = npc_casts(c);
    let mut flow: Option<crate::compiler::flow::Flow> = None;

    for (qi, q) in c.quests.content.quests.iter().enumerate() {
        let qid = q.id.as_str();
        for (oi, obj) in q.objectives.iter().enumerate() {
            let Objective::TalkTo { id, npc, .. } = obj else {
                continue;
            };
            talk_to += 1;
            let Some(cast) = casts.get(npc.as_str()) else {
                no_ledger += 1;
                continue; // no ledger for this npc: DW0123 owns the question
            };
            // Only judge a quest that declares this NPC itself. Where it does
            // not, the body is absent or the campaign is pre-ledger, and another
            // proof owns that.
            if !cast.by_quest.iter().any(|cl| cl.quest == qid) {
                undeclared += 1;
                continue;
            }
            let Some(tree) = c.dialogue.content.tree_for(npc.as_str()) else {
                no_tree += 1;
                continue; // DW0122: the npc has no tree at all
            };
            // The states the objective cannot leave while it is pending: one
            // per branch world that asks it, every quest that world can begin
            // before it completes begun (`dw.qa_*` is never cleared). A world
            // whose own fixpoint never completes the objective does not ask it.
            let flow = flow.get_or_insert_with(|| crate::compiler::flow::Flow::new(c));
            let (settled, out) = flow.settled_while_pending(qid, obj);
            left_out += out;
            if settled.is_empty() {
                never += 1;
                continue; // DW0202: the quest never begins; DW0203: its gate never opens
            }

            let roots_of = |scenes: &BTreeSet<u32>| -> Vec<&str> {
                scenes
                    .iter()
                    .filter_map(|i| {
                        if *i == 0 {
                            return Some(tree.root.as_str());
                        }
                        match cast
                            .scenes
                            .iter()
                            .find(|s| s.index == *i)
                            .map(|s| &s.action)
                        {
                            Some(SceneAction::Root(r)) => Some(r.as_str()),
                            _ => None,
                        }
                    })
                    .collect()
            };
            judged += 1;
            states_judged += settled.len();
            sizes.extend(settled.iter().map(|(begun, _)| begun.len()));
            let Some((scenes, (begun, flags))) = settled
                .iter()
                .map(|(begun, flags)| (scenes_that_can_govern(cast, begun, flags), (begun, flags)))
                .find(|(scenes, _)| !tree.completes_from(&roots_of(scenes)).contains(id.as_str()))
            else {
                continue;
            };
            // Every begun quest ranked after this one that can set a scene for
            // the NPC at the stranding state: each is a clause to carry forward.
            let blocks = quest_blocks(cast);
            let own_rank = blocks.iter().position(|b| b[0].quest == qid);
            let others: Vec<String> = blocks
                .iter()
                .enumerate()
                .filter(|(i, b)| {
                    own_rank.is_some_and(|r| *i > r)
                        && begun.contains(&b[0].quest)
                        && b.iter()
                            .any(|cl| cl.scene.is_some() && gate_at(cl, flags) != GateAt::Fails)
                })
                .map(|(_, b)| format!("`{}`", b[0].quest))
                .collect();

            let roots = roots_of(&scenes);
            let mut silent = 0usize;
            let mut barks = 0usize;
            for i in &scenes {
                match cast
                    .scenes
                    .iter()
                    .find(|s| s.index == *i)
                    .map(|s| &s.action)
                {
                    Some(SceneAction::Silent) => silent += 1,
                    Some(SceneAction::Barks(_)) => barks += 1,
                    _ => {}
                }
            }
            let offered = if roots.is_empty() {
                let mut what = Vec::new();
                if silent > 0 {
                    what.push(format!("{silent} silent scene(s) (`\"none\"`)"));
                }
                if barks > 0 {
                    what.push(format!("{barks} bark pool(s)"));
                }
                if what.is_empty() {
                    "no scene at all".to_string()
                } else {
                    format!("only {}", what.join(" and "))
                }
            } else {
                format!(
                    "only scene(s) rooted at {} — none of which reaches an option completing it",
                    roots
                        .iter()
                        .map(|r| format!("`{r}`"))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            };
            let overridden = if others.is_empty() {
                String::new()
            } else {
                format!(
                    " Quest `{qid}`'s own clause does not govern once {} {} begun: {} can begin \
                     while `{id}` is still pending, {} after `{qid}` in the quest order, and a \
                     begun quest is never un-begun, so from that moment {} cast clause overrides \
                     `{qid}`'s until `{qid}` completes, which it now cannot. Where {} no claim on \
                     `{npc}` during this beat, declare `\"unchanged\"` there — an \
                     `\"unchanged\"` clause claims nothing, so `{qid}`'s own declaration governs.",
                    others.join(", "),
                    if others.len() == 1 { "has" } else { "have" },
                    if others.len() == 1 { "it" } else { "they" },
                    if others.len() == 1 { "ranks" } else { "rank" },
                    if others.len() == 1 { "its" } else { "their" },
                    if others.len() == 1 {
                        "it has"
                    } else {
                        "they have"
                    },
                )
            };

            // spec-0145 §7: a cast placement of this NPC, or an option of
            // its tree, a condition the proof cannot lean on shuts.
            let tree_at = c
                .dialogue
                .content
                .dialogues
                .iter()
                .position(|t| t.npc == *npc)
                .map(|di| format!("/content/dialogues/{di}/"));
            let cast_at = format!("/content/quests/{qi}/cast/{}/", npc.as_str());
            let shut = crate::compiler::condition::shut_sentence(
                &crate::compiler::condition::shut_sites(c, &|site| {
                    site.path.starts_with(cast_at.as_str())
                        || tree_at.as_deref().is_some_and(|t| site.path.starts_with(t))
                }),
            );
            diags.push(Diagnostic::new(
                DW_CAST_UNANSWERABLE,
                "quests",
                format!("/content/quests/{qi}/objectives/{oi}"),
                format!(
                    "`talk-to` objective `{id}` cannot be completed: while it is live, npc \
                     `{npc}`'s `cast` ledger offers {offered}. A silent scene consumes \
                     the right-click and opens nothing, and a bark pool never claims to advance \
                     anything — so the player walks up, presses, and the beat does not pass.{overridden} \
                     Give `{npc}` a `dialogue` root in quest `{qid}`'s `cast` whose tree reaches \
                     an option with a `complete-objective` effect for `{id}`, or drop the \
                     objective. (`DW0123` is green here on purpose: the completing option exists \
                     in the tree, it is just not what right-click opens during this beat.){shut}"
                ),
            ));
        }
    }
    let refused = diags.len();
    let binding = format!(
        "talk-to binding (DW0858): {judged} of {talk_to} `talk-to` objective(s) judged, at \
         {states_judged} settled state(s) they cannot leave while pending (the distinct ones over the \
         branch worlds that begin the quest), of {min}–{max} begun quest(s); {refused} refused; \
         {left_out} settled state(s) left out, of branch worlds that never complete the objective \
         while another world does, or whose flags leave the objective's own gate shut; not judged: {no_ledger} whose npc has no `cast` ledger, \
         {undeclared} whose own quest does not declare its npc, {no_tree} whose npc has no \
         dialogue tree, {never} whose quest never begins with its own gate open.",
        min = sizes.iter().min().copied().unwrap_or(0),
        max = sizes.iter().max().copied().unwrap_or(0),
    );
    (diags, binding)
}

/// The binding line of [`check_talk_answerable`]: how many `talk-to` objectives
/// `DW0858` judged, over how many begun quests, and why each other one was not.
pub fn talk_answerable_binding(c: &Campaign) -> String {
    check_talk_answerable(c).1
}

/// How a diagnostic or a generated comment names what a clause selects.
pub fn scene_label(scene: Option<u32>) -> String {
    match scene {
        Some(i) => format!("scene {i}"),
        None => "`\"unchanged\"`".to_string(),
    }
}

// ---------------------------------------------------------------------------
// Which runtime state selects one clause: the ladder solver (DW0846)
// ---------------------------------------------------------------------------

/// The concrete scoreboard state under which exactly ONE clause of an NPC's
/// ladder governs — what a runtime proof drives before asserting `dw.cast`.
///
/// The three maps cover **everything the ladder reads**, not merely the target
/// clause's own terms: the generated suite runs as one batch on one shared
/// server, so any term left undriven is decided by whichever sibling template
/// ran last (island r15 — the flee clause overrode the expected scene purely by
/// batch order). Pinning at the consumer is the generator-side defense.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClauseDrive {
    /// Quests whose `dw.qa_*` the proof sets to 1 — the story progressed to the
    /// clause's own quest, every earlier declaring quest included (`dw.qa_*` is
    /// never cleared at runtime, so this is the honest shape of "this beat has
    /// begun"). Every other quest in the ladder is set 0.
    pub begun: BTreeSet<String>,
    /// Every flag the ladder reads → the value the proof pins it to.
    pub flags: BTreeMap<String, i32>,
    /// Every datum the ladder reads → the value the proof pins it to.
    pub datums: BTreeMap<String, i32>,
}

/// Every flag any clause of this ladder reads, either polarity.
pub fn ladder_flag_reads(cast: &NpcCast) -> BTreeSet<String> {
    cast.by_quest
        .iter()
        .flat_map(|cl| cl.requires_flags.iter().chain(cl.forbids_flags.iter()))
        .cloned()
        .collect()
}

/// Every datum any clause of this ladder reads.
pub fn ladder_datum_reads(cast: &NpcCast) -> BTreeSet<String> {
    cast.by_quest
        .iter()
        .flat_map(|cl| cl.requires_state.iter())
        .map(|t| t.state.as_str().to_string())
        .collect()
}

/// Whether one clause's own gate (flags + numeric terms, quest activation NOT
/// included) holds under a concrete assignment. Missing keys read as 0, the
/// scoreboard's own "never set" answer under `matches 1` reads.
pub fn clause_gate_holds(
    cl: &CastClause,
    flags: &BTreeMap<String, i32>,
    datums: &BTreeMap<String, i32>,
) -> bool {
    use delvewright_dsl::CompareOp;
    cl.requires_flags
        .iter()
        .all(|f| flags.get(f).copied().unwrap_or(0) == 1)
        && !cl
            .forbids_flags
            .iter()
            .any(|f| flags.get(f).copied().unwrap_or(0) == 1)
        && cl.requires_state.iter().all(|t| {
            let x = datums.get(t.state.as_str()).copied().unwrap_or(0);
            match t.op {
                CompareOp::Equals => x == t.value,
                CompareOp::NotEquals => x != t.value,
                CompareOp::AtLeast => x >= t.value,
                CompareOp::AtMost => x <= t.value,
            }
        })
}

/// The scene the ladder selects under a concrete assignment — the compiler-side
/// model of the emitted `cast_<npc>` selector, evaluated at one point. A
/// condition a clause requires and does not lean on is read as not holding:
/// its score, which only the condition tick writes, is the seed's 0 in a
/// template's world.
///
/// Same semantics, separate walk: the emitted body starts at 0 and lets every
/// clause whose quest has begun and whose gate holds overwrite the selection in
/// ladder order, so the last passing clause wins. A runtime proof asserts THIS
/// function's answer against the emitted body running on the pinned server;
/// the authored ledger is the one authority both walks read, so a selector that
/// lost a clause, an axis or its ordering disagrees with the model on a live
/// server rather than with itself.
pub fn eval_ladder(
    cast: &NpcCast,
    begun: &BTreeSet<String>,
    flags: &BTreeMap<String, i32>,
    datums: &BTreeMap<String, i32>,
) -> u32 {
    governing_scene(
        cast,
        |q| begun.contains(q),
        |cl| cl.unleaned.is_empty() && clause_gate_holds(cl, flags, datums),
    )
}

/// **The scene that governs**, given which quests have begun and which clause
/// gates hold — the one walk every model of the `cast_<npc>` selector reads
/// ([`eval_ladder`], the flow replay's right-click, [`check_talk_answerable`]).
///
/// Clauses run in ladder order and the last passing one wins. A clause with a
/// scene sets it; an `"unchanged"` clause (no scene) puts back the selection
/// that held before its own quest's first clause, so a quest that carries an
/// NPC forward never decides what that NPC opens. `0` is the stage-6 root.
pub fn governing_scene(
    cast: &NpcCast,
    begun: impl Fn(&str) -> bool,
    gate: impl Fn(&CastClause) -> bool,
) -> u32 {
    let mut sel = 0;
    let mut before_quest = 0;
    let mut quest: Option<&str> = None;
    for cl in &cast.by_quest {
        if quest != Some(cl.quest.as_str()) {
            quest = Some(cl.quest.as_str());
            before_quest = sel;
        }
        if begun(&cl.quest) && gate(cl) {
            sel = cl.scene.unwrap_or(before_quest);
        }
    }
    sel
}

/// **The dialogue node a right-click opens**, given which quests have begun
/// and which flags hold: the node of the scene [`governing_scene`] selects
/// (the emitted `dw.cast` dispatch), the stage-6 `root` when no clause
/// governs or the NPC has no ledger, and `None` when the governing scene is a
/// bark pool or silence — a body with no dialog to show. A clause gate is read
/// on its flags; a numeric or condition term is not known at this granularity.
pub fn scene_node(
    cast: Option<&NpcCast>,
    root: &str,
    begun: impl Fn(&str) -> bool,
    flags: &BTreeSet<String>,
) -> Option<String> {
    let Some(cast) = cast else {
        return Some(root.to_string());
    };
    let scene = governing_scene(cast, begun, |cl| {
        cl.requires_flags.iter().all(|f| flags.contains(f))
            && !cl.forbids_flags.iter().any(|f| flags.contains(f))
    });
    match scene {
        0 => Some(root.to_string()),
        i => match cast.scenes.iter().find(|s| s.index == i).map(|s| &s.action) {
            Some(SceneAction::Root(r)) => Some(r.clone()),
            _ => None,
        },
    }
}

/// One same-quest-later clause's violable terms, in deterministic order.
enum Violation<'a> {
    /// Violate a `requires_flags` term: force the flag to 0.
    FlagOff(&'a str),
    /// Violate a `forbids_flags` term: force the flag to 1.
    FlagOn(&'a str),
    /// Violate one numeric term: constrain its datum away from it.
    State(&'a delvewright_dsl::StateCompare),
    /// Violate a condition the clause requires and does not lean on, and the
    /// target does not require: the condition is false, which nothing forces.
    Unleaned,
}

/// A concrete state under which clause `n` of this ladder governs — its own
/// gate satisfied, every later same-quest clause's gate violated — or `None`
/// when no such state exists.
///
/// `None` is a structural fact about the ladder, not a search giving up: the
/// search is complete. Per later same-quest clause the only choice is WHICH of
/// its terms to violate (violating one is violating the clause — a gate is a
/// conjunction), so the whole space is the cartesian product of term choices,
/// walked depth-first in declaration order; flag forcings conflict only on
/// equality, and datum constraints intersect through
/// [`delvewright_dsl::gate::DatumSet`], whose emptiness test is exact. A clause
/// whose own gate is self-contradictory also answers `None`, but that defect is
/// the gate's own (`DW0847`) and [`check_clause_liveness`] reports it there.
///
/// Later clauses of LATER quests need no violating: a clause's governing window
/// is "its quest is the latest begun", and the drive's `begun` set excludes
/// them. They cannot help the clause either — they could only override it — so
/// unsatisfiability against the same-quest tail alone already proves the clause
/// governs at no reachable runtime state.
pub fn distinguishing_drive(cast: &NpcCast, n: usize) -> Option<ClauseDrive> {
    use delvewright_dsl::gate::DatumSet;
    let k = &cast.by_quest[n];

    // The target's own gate, as forcings and datum sets.
    let mut flags: BTreeMap<&str, i32> = BTreeMap::new();
    for f in &k.requires_flags {
        flags.insert(f.as_str(), 1);
    }
    for f in &k.forbids_flags {
        if flags.insert(f.as_str(), 0) == Some(1) {
            return None; // self-contradictory — DW0847's finding
        }
    }
    let mut datums: BTreeMap<&str, DatumSet> = BTreeMap::new();
    for t in &k.requires_state {
        datums
            .entry(t.state.as_str())
            .or_insert_with(DatumSet::all)
            .require(t.op, t.value);
    }
    if datums.values().any(|s| s.pick().is_none()) {
        return None; // self-contradictory — DW0847's finding
    }

    let laters: Vec<&CastClause> = cast.by_quest[n + 1..]
        .iter()
        .filter(|j| j.quest == k.quest)
        .collect();
    let options: Vec<Vec<Violation<'_>>> = laters
        .iter()
        .map(|j| {
            let mut v: Vec<Violation<'_>> = Vec::new();
            v.extend(j.requires_flags.iter().map(|f| Violation::FlagOff(f)));
            v.extend(j.forbids_flags.iter().map(|f| Violation::FlagOn(f)));
            v.extend(j.requires_state.iter().map(Violation::State));
            if j.unleaned.iter().any(|c| !k.unleaned.contains(c)) {
                v.push(Violation::Unleaned);
            }
            v
        })
        .collect();

    // Depth-first over one violated term per later clause. An ungated later
    // clause has no options, the product is empty, and the answer is `None` —
    // which is exactly right: nothing can stop an unconditional later clause
    // from overriding.
    fn solve<'a>(
        options: &[Vec<Violation<'a>>],
        flags: &mut BTreeMap<&'a str, i32>,
        datums: &mut BTreeMap<&'a str, DatumSet>,
    ) -> bool {
        let Some((first, rest)) = options.split_first() else {
            return true;
        };
        for choice in first {
            match choice {
                Violation::Unleaned => {
                    if solve(rest, flags, datums) {
                        return true;
                    }
                }
                Violation::FlagOff(f) | Violation::FlagOn(f) => {
                    let want = if matches!(choice, Violation::FlagOn(_)) {
                        1
                    } else {
                        0
                    };
                    match flags.get(f) {
                        Some(v) if *v != want => continue,
                        Some(_) => {
                            if solve(rest, flags, datums) {
                                return true;
                            }
                        }
                        None => {
                            flags.insert(f, want);
                            if solve(rest, flags, datums) {
                                return true;
                            }
                            flags.remove(f);
                        }
                    }
                }
                Violation::State(t) => {
                    let prev = datums.get(t.state.as_str()).cloned();
                    let set = datums.entry(t.state.as_str()).or_insert_with(DatumSet::all);
                    set.forbid(t.op, t.value);
                    if set.pick().is_some() && solve(rest, flags, datums) {
                        return true;
                    }
                    match prev {
                        Some(p) => {
                            datums.insert(t.state.as_str(), p);
                        }
                        None => {
                            datums.remove(t.state.as_str());
                        }
                    }
                }
            }
        }
        false
    }
    if !solve(&options, &mut flags, &mut datums) {
        return None;
    }

    // Concretize over everything the ladder reads: unforced flags to 0,
    // unconstrained datums to 0 — deterministic, and safe because every later
    // same-quest clause is already dead through its chosen violated term.
    let drive_flags: BTreeMap<String, i32> = ladder_flag_reads(cast)
        .into_iter()
        .map(|f| {
            let v = flags.get(f.as_str()).copied().unwrap_or(0);
            (f, v)
        })
        .collect();
    let drive_datums: BTreeMap<String, i32> = ladder_datum_reads(cast)
        .into_iter()
        .map(|s| {
            let v = datums
                .get(s.as_str())
                .map(|set| set.pick().expect("checked nonempty at every step"))
                .unwrap_or(0);
            (s, v)
        })
        .collect();
    let begun: BTreeSet<String> = cast.by_quest[..=n]
        .iter()
        .map(|cl| cl.quest.clone())
        .collect();

    // The guarantee the caller's assert rests on, verified in the model rather
    // than assumed from the construction above.
    // An `"unchanged"` clause selects what governed before its quest, so only a
    // clause with a scene of its own has a selection to confirm.
    // The state is the one in which every condition the target requires and
    // does not lean on holds, and every other such condition does not.
    if let Some(scene) = k.scene {
        let selected = governing_scene(
            cast,
            |q| begun.contains(q),
            |cl| {
                cl.unleaned.iter().all(|c| k.unleaned.contains(c))
                    && clause_gate_holds(cl, &drive_flags, &drive_datums)
            },
        );
        debug_assert_eq!(
            selected, scene,
            "a distinguishing drive selects its own clause by construction"
        );
        if selected != scene {
            return None;
        }
    }
    Some(ClauseDrive {
        begun,
        flags: drive_flags,
        datums: drive_datums,
    })
}

/// `DW0846`: a clause no runtime state can select — its own gate is
/// satisfiable, yet at every state that satisfies it some LATER clause of the
/// SAME quest also passes and overrides it. The scene it declares is
/// unreachable **by construction**: the ladder that would show it is the ladder
/// that always overrides it, at every point of its governing window (later
/// quests can only override further, never help).
///
/// The worked shape is ordering: a per-branch entry lists its fallback first
/// and its specific branches after (`NpcCast::by_quest`); written the other way
/// round, the unconditional fallback sits last and overrides every branch. The
/// declaration IS the gate (spec-0020 proof 3), so a declaration that provably
/// never governs is a broken gate, not a stylistic nit — the same standing as a
/// contradictory `at` (`DW0461`).
///
/// A clause whose own gate is self-contradictory is skipped here: that is the
/// gate's own defect and `DW0847` already names it at its site.
fn check_clause_liveness(c: &Campaign) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    for (npc, cast) in npc_casts(c) {
        for (n, k) in cast.by_quest.iter().enumerate() {
            let own_contra = k.requires_flags.iter().any(|f| k.forbids_flags.contains(f)) || {
                let mut per: BTreeMap<&str, delvewright_dsl::gate::DatumSet> = BTreeMap::new();
                for t in &k.requires_state {
                    per.entry(t.state.as_str())
                        .or_default()
                        .require(t.op, t.value);
                }
                per.values().any(|s| s.pick().is_none())
            };
            if own_contra || distinguishing_drive(&cast, n).is_some() {
                continue;
            }
            let shadowers: Vec<String> = cast.by_quest[n + 1..]
                .iter()
                .filter(|j| j.quest == k.quest)
                .map(|j| format!("placement {} ({})", j.placement, scene_label(j.scene)))
                .collect();
            let qi = quest_index(c, &k.quest);
            diags.push(Diagnostic::new(
                DW_CAST_DEAD_CLAUSE,
                "quests",
                format!("/content/quests/{qi}/cast/{npc}/{}", k.placement),
                format!(
                    "npc `{npc}`'s placement {} in quest `{}`'s cast can never govern: at every \
                     state that satisfies its gate, a later placement of the same entry also \
                     passes and overrides it ({}). Later clauses win — that is the retirement \
                     mechanism — so a per-branch entry lists its fallback FIRST and its gated \
                     branches after. Reorder the placements, or tighten the later gate so this \
                     branch has a state of its own",
                    k.placement,
                    k.quest,
                    shadowers.join(", ")
                ),
            ));
        }
    }
    diags
}

/// `DW0463` — the forcing function. An on-stage placement must say what the
/// character is doing and what right-click offers; an off-stage one must not.
fn check_placement_shape(
    p: &CastPlacement,
    path: &str,
    npc: &str,
    qid: &str,
    diags: &mut Vec<Diagnostic>,
) {
    if p.at.anchor().is_some() {
        if p.doing.is_none() {
            diags.push(Diagnostic::new(
                DW_CAST_INCOMPLETE,
                "quests",
                path.to_string(),
                format!(
                    "npc `{npc}` stands on stage during quest `{qid}` but the cast entry says \
                     nothing about what they are `doing`. The field is prose the compiler never \
                     checks — it is required because you cannot fill it in without deciding the \
                     character's business in this beat, and stage 6 writes their lines against it"
                ),
            ));
        }
        if p.dialogue.is_none() {
            diags.push(Diagnostic::new(
                DW_CAST_INCOMPLETE,
                "quests",
                path.to_string(),
                format!(
                    "npc `{npc}` is clickable during quest `{qid}` but the cast entry does not say \
                     what their right-click offers. Declare `dialogue`: a root id (the branching \
                     tree), `{{\"barks\": [...]}}` (one inconsequential line, no consequences), \
                     `\"unchanged\"` (deliberately carry the previous scene forward), or \
                     `\"none\"` (genuinely no reaction — a last resort; if a body is clickable, \
                     the world should answer)"
                ),
            ));
        }
    } else if p.doing.is_some() || p.dialogue.is_some() {
        diags.push(Diagnostic::new(
            DW_CAST_INCOMPLETE,
            "quests",
            path.to_string(),
            format!(
                "npc `{npc}` is declared `\"{}\"` during quest `{qid}` — not in the world — yet \
                 the entry gives them `doing`/`dialogue`. A body that is not there has no business \
                 and answers no right-click: drop those fields, or put the character back on stage",
                p.at.token()
            ),
        ));
    }
}

/// `DW0464` — the refs a cast entry makes must exist.
fn check_placement_refs(
    c: &Campaign,
    p: &CastPlacement,
    path: &str,
    npc: &str,
    diags: &mut Vec<Diagnostic>,
) {
    match &p.dialogue {
        Some(CastDialogue::Root(root)) => {
            let known = c
                .dialogue
                .content
                .tree_for(npc)
                .is_some_and(|t| t.nodes.iter().any(|n| n.id.as_str() == root.as_str()));
            if !known {
                diags.push(Diagnostic::new(
                    DW_CAST_DANGLING,
                    "quests",
                    path.to_string(),
                    format!(
                        "cast dialogue root `{}` is not a node of npc `{npc}`'s stage-6 tree — the \
                         right-click would open nothing. Name a node this npc actually has",
                        root.as_str()
                    ),
                ));
            }
        }
        Some(CastDialogue::Barks(b)) if b.barks.is_empty() => {
            diags.push(Diagnostic::new(
                DW_CAST_DANGLING,
                "quests",
                path.to_string(),
                format!(
                    "npc `{npc}`'s bark pool is empty, so right-click would answer with silence — \
                     which is what a bark pool exists to prevent. Write at least one line, or \
                     declare `\"none\"` if the silence is the point"
                ),
            ));
        }
        _ => {}
    }
}

/// `DW0461` — a declared mark must equal where the effect history leaves the
/// NPC when the quest opens: the anchor and the offset both (spec-0066), so a
/// row naming the bare anchor for a body that stands at an offset from it is
/// the mismatch this refuses.
fn check_placement_position(
    p: &CastPlacement,
    path: &str,
    npc: &str,
    qid: &str,
    here: Option<&BTreeMap<String, NpcWhere>>,
    diags: &mut Vec<Diagnostic>,
) {
    let Some(actual) = here.and_then(|m| m.get(npc)) else {
        return;
    };
    match (p.at.mark(), actual) {
        (Some(declared), NpcWhere::At(real)) if declared != real.mark() => {
            diags.push(Diagnostic::new(
                DW_CAST_PLACEMENT,
                "quests",
                path.to_string(),
                placement_contradiction(qid, npc, &declared.display(), &real.mark().display()),
            ));
        }
        (Some(declared), NpcWhere::Offstage) => {
            diags.push(Diagnostic::new(
                DW_CAST_PLACEMENT,
                "quests",
                path.to_string(),
                format!(
                    "quest `{qid}` declares npc `{npc}` at `{}`, but they are not in the world \
                     when this quest opens (never spawned, or despawned earlier). Bring them back \
                     with `spawn-npc`, or declare them `\"offstage\"`",
                    declared.display()
                ),
            ));
        }
        _ => {}
    }
}

/// **The place two authorities must agree on, in the words `DW0461` prints.**
///
/// One writer for both arms of the proof — the document arm below, which asks
/// whether the ledger names the anchor the history set, and the place arm
/// ([`check_stations`]), which asks whether the two names denote the same cell
/// of the same building. A second copy of this sentence is how one code starts
/// saying two things.
pub fn placement_contradiction(qid: &str, npc: &str, declared: &str, actual: &str) -> String {
    format!(
        "quest `{qid}` declares npc `{npc}` at `{declared}`, but the effect history leaves them \
         at `{actual}` when this quest opens — nothing walks them across. Declaring an anchor \
         does not teleport anybody: add a `move-npc` to `{declared}` before this quest, or \
         declare them where they actually stand (`{actual}`)"
    )
}

/// **`DW0884`: a cast row whose anchor name two buildings answer to.**
///
/// A cast row says *in this quest, this body stands here*. "Here" is resolved in
/// the beat's own area first and the NPC's own area second — and where BOTH
/// declare the name, those are two different buildings and the row picked one of
/// them by a rule its author cannot see. That is the constitution's own case: a
/// resolve-by-name over a scope where names are not unique yields a candidate,
/// not a match.
///
/// It is refused rather than resolved, and the reason is `DW0461`: the beat's
/// area may win the NAME, but a declaration does not teleport anybody, so it may
/// not win a BODY. Where the row's answer and the effect history's answer are
/// two places, one of them is where the datapack summons the body and the other
/// is where the critical path sends the party — measured at 256 blocks apart on
/// a two-area perturbation of `talkto-cast-pos`, compiling clean. `DW0461`'s
/// place arm catches that at the build tier, from the seated pieces; this is the
/// same finding refused **where it is entered**, at the row, before a cell is
/// ever computed.
///
/// **Scope.** Only areas that CERTAINLY answer to the name
/// ([`crate::compiler::gates::certain_anchor_providers`]) — a bare `prefab` that declares
/// it, or a `prefab_pool` every member of which does. A pool the solver may seat
/// either way is left to the build tier rather than refused on a coin-flip, and
/// that is deliberate: this gate must not be the reason a campaign's validity
/// depends on a seed.
///
/// **The remedy is one the author owns.** The name belongs to the piece, not to
/// this campaign, so renaming it is a prefab-library change these documents
/// cannot make — [`crate::compiler::gates::anchor_ambiguity_remedy`] is the one writer for
/// that sentence, and it leads with the binding in `world.areas[]`, which is the
/// line the author can actually edit.
pub fn check_shared_cast_anchor(
    c: &Campaign,
    prefabs: &crate::compiler::registry::PrefabRegistry,
) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    let home: BTreeMap<&str, &str> = c
        .npcs
        .content
        .npcs
        .iter()
        .map(|n| (n.id.as_str(), n.area.as_str()))
        .collect();
    let quest_area: BTreeMap<&str, &str> = c
        .quest_plan
        .content
        .quests
        .iter()
        .map(|q| (q.id.as_str(), q.area.as_str()))
        .collect();

    for (qi, q) in c.quests.content.quests.iter().enumerate() {
        let qid = q.id.as_str();
        let Some(beat) = quest_area.get(qid).copied() else {
            continue;
        };
        for (npc, entry) in &q.cast {
            let npc_s = npc.as_str();
            let Some(home_area) = home.get(npc_s).copied() else {
                continue;
            };
            // One area cannot disagree with itself.
            if beat == home_area {
                continue;
            }
            let placements = entry.placements();
            for (i, p) in placements.iter().enumerate() {
                let Some(anchor) = p.at.anchor() else {
                    continue;
                };
                let providers =
                    crate::compiler::gates::certain_anchor_providers(c, prefabs, anchor.as_str());
                if !(providers.contains_key(beat) && providers.contains_key(home_area)) {
                    continue;
                }
                let ppath = if placements.len() > 1 {
                    format!("/content/quests/{qi}/cast/{npc_s}/{i}/at")
                } else {
                    format!("/content/quests/{qi}/cast/{npc_s}/at")
                };
                // The two candidates, and only the two: a third area answering
                // to the name settles nothing here and is `DW0859`'s finding.
                let named: BTreeMap<String, BTreeSet<String>> = [beat, home_area]
                    .iter()
                    .filter_map(|a| providers.get_key_value(*a))
                    .map(|(a, p)| (a.clone(), p.clone()))
                    .collect();
                diags.push(Diagnostic::new(
                    DW_CAST_ANCHOR_SHARED,
                    "quests",
                    ppath,
                    format!(
                        "quest `{qid}` casts npc `{npc_s}` at `{anchor}`, and BOTH the area this \
                         beat plays in (`{beat}`) and the npc's own area (`{home_area}`) answer \
                         to that name — two buildings, and nothing an author can see says which \
                         one this body is standing in. The compiler resolves a cast row in the \
                         beat's area first, so this row means `{beat}`; the npc is declared in \
                         `{home_area}` and, unless something walks them across, that is where \
                         the datapack summons the body. Those are not the same place, and a \
                         delve that ships both is one where the party is sent to an empty cell. \
                         Say which you meant: to station this body in `{beat}`, walk it there \
                         (`move-npc` to `{anchor}` in a beat before this quest) — declaring an \
                         anchor does not teleport anybody (`DW0461`); to leave it at its post in \
                         `{home_area}`, the name has to stop meaning two things. {remedy}",
                        remedy = crate::compiler::gates::anchor_ambiguity_remedy(&named),
                    ),
                ));
            }
        }
    }
    diags
}

/// **`DW0461`, the place arm: the body the party is sent to and the body the
/// datapack summons must be the same body.**
///
/// The words, from the one writer; the comparison is made at the single site
/// that consumes a cast station — the `talk-to` step in
/// [`crate::compiler::plan::build_critical_path`], which is the only thing in the compiler
/// that reads a ledger row's POSITION. Binding it there rather than sweeping
/// every ledger row is deliberate: a row whose station no beat consumes states
/// nothing the world can contradict, and refusing one would be a refusal about
/// a place nobody stands.
///
/// The document arm above cannot see this defect, and the reason is the
/// constitution's rule about resolving by name: **an anchor name is an identity
/// within an area and nowhere wider.** Where two areas both declare
/// `anchor/keeper-stand` the ledger's `at` and the effect history's anchor are
/// the same *string* and name two buildings 256 blocks apart, so the document
/// arm compares them, finds them equal, and reports nothing.
///
/// Measured on a two-area perturbation of the `talkto-cast-pos` fixture whose
/// only difference is which prefab the second area binds: the datapack summoned
/// the body and its interaction hitbox at `5.5 65.0 4.5` in `area/keep` while
/// the critical path sent the party to `[261, 65, 4]` in `area/annex`. The
/// campaign compiled clean and the bot would have walked to an empty cell in
/// another building with nobody to click.
pub fn station_split(
    qid: &str,
    npc: &str,
    declared: &str,
    actual: &str,
    ledger: (&str, [i32; 3]),
    history: (&str, [i32; 3]),
) -> String {
    format!(
        "{}. The two names are equal and the two places are not: the ledger row resolves to \
         {lp:?} in area `{la}` and the effect history to {hp:?} in area `{ha}`. An anchor name is \
         an identity within an AREA and nowhere wider, so a name both buildings declare is not \
         one place — the datapack summons the body at one of these cells and the critical path \
         sends the party to the other, and nothing the bot does can reach it. {}",
        placement_contradiction(qid, npc, declared, actual),
        crate::compiler::gates::anchor_ambiguity_remedy(
            &[ledger.0, history.0]
                .iter()
                .map(|a| ((*a).to_string(), BTreeSet::new()))
                .collect()
        ),
        la = ledger.0,
        lp = ledger.1,
        ha = history.0,
        hp = history.1,
    )
}

/// `DW0461` for the absence forms: `"offstage"`/`"dead"` must match a despawn.
fn check_absence_position(
    absence: CastAbsence,
    path: &str,
    npc: &str,
    qid: &str,
    here: Option<&BTreeMap<String, NpcWhere>>,
    diags: &mut Vec<Diagnostic>,
) {
    if let Some(NpcWhere::At(real)) = here.and_then(|m| m.get(npc)) {
        diags.push(Diagnostic::new(
            DW_CAST_PLACEMENT,
            "quests",
            path.to_string(),
            format!(
                "quest `{qid}` declares npc `{npc}` `\"{}\"`, but their body is still standing at \
                 `{real}` when this quest opens — players can walk up and right-click a character \
                 the story has written out. Remove them with `despawn-npc` first, or declare where \
                 they actually stand",
                absence.token()
            ),
        ));
    }
}

/// `DW0466` (`"unchanged"` with nothing to carry) and `DW0467` (the staleness
/// lint: an NPC that appears in 2+ ledgers and never changes its dialogue).
fn check_unchanged_and_staleness(c: &Campaign, order: &[String]) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    // npc -> the dialogue declarations it makes, in quest-DAG order.
    let mut seen: BTreeMap<&str, Vec<(&str, &CastDialogue)>> = BTreeMap::new();
    for qid in order {
        let Some(q) = quest(c, qid) else { continue };
        let qi = quest_index(c, qid);
        for (npc, entry) in &q.cast {
            let Some(p) = governing_placement(entry) else {
                continue;
            };
            let Some(d) = &p.dialogue else { continue };
            let log = seen.entry(npc.as_str()).or_default();
            if matches!(d, CastDialogue::Keyword(CastDialogueKeyword::Unchanged)) && log.is_empty()
            {
                diags.push(Diagnostic::new(
                    DW_CAST_UNCHANGED_FIRST,
                    "quests",
                    format!("/content/quests/{qi}/cast/{}", npc.as_str()),
                    format!(
                        "npc `{}` declares `\"unchanged\"` at its first appearance in quest \
                         `{qid}` — there is no previous scene to carry forward. `\"unchanged\"` \
                         states that keeping the current dialogue is a deliberate choice, so it \
                         needs something to keep: declare a real root id, a `barks` pool, or \
                         `\"none\"` here",
                        npc.as_str()
                    ),
                ));
            }
            log.push((qid.as_str(), d));
        }
    }

    // Staleness: 2+ appearances, and the *resolved* dialogue never changes.
    for (npc, log) in &seen {
        if log.len() < 2 {
            continue;
        }
        let mut resolved: Vec<&CastDialogue> = Vec::new();
        for (_, d) in log {
            match d {
                CastDialogue::Keyword(CastDialogueKeyword::Unchanged) => {
                    if let Some(prev) = resolved.last() {
                        resolved.push(prev);
                    }
                }
                other => resolved.push(other),
            }
        }
        let Some(first) = resolved.first() else {
            continue;
        };
        // A bark pool is background business by construction — the whole point is
        // that it does not advance — so only trees and silence can go stale.
        if matches!(first, CastDialogue::Barks(_)) {
            continue;
        }
        if resolved.len() < 2 || !resolved.iter().all(|d| d == first) {
            continue;
        }
        let what = match first {
            CastDialogue::Root(r) => format!("the same root `{}`", r.as_str()),
            _ => "no reaction at all".to_string(),
        };
        diags.push(Diagnostic::new(
            DW_CAST_STALE,
            "quests",
            format!("/content/quests/{}/cast/{npc}", quest_index(c, log[0].0)),
            format!(
                "npc `{npc}` appears in {} quests' cast ledgers and offers {what} in every one — \
                 its right-click never learns that the story moved. That is the shape that left a \
                 crew member asking premise questions after the finale. Give it a scene that \
                 changes (a later root, retired options), or — if this really is a background \
                 character — a `barks` pool, which is allowed to stay the same because it never \
                 claims to advance anything",
                log.len()
            ),
        ));
    }
    diags
}

/// The stage-5 quest with this id.
fn quest<'a>(c: &'a Campaign, qid: &str) -> Option<&'a delvewright_dsl::Quest> {
    c.quests
        .content
        .quests
        .iter()
        .find(|q| q.id.as_str() == qid)
}

/// The stage-5 declaration index of a quest (for diagnostic pointers).
fn quest_index(c: &Campaign, qid: &str) -> usize {
    c.quests
        .content
        .quests
        .iter()
        .position(|q| q.id.as_str() == qid)
        .unwrap_or(0)
}

/// Stage-5 quest ids in the same DAG linearization [`crate::compiler::continuity`] replays,
/// so "the previous appearance" means the same thing to the ledger, the proofs
/// and the emitter.
pub fn quest_dag_order(c: &Campaign) -> Vec<String> {
    let plan = &c.quest_plan.content.quests;
    let ids: Vec<&str> = plan.iter().map(|q| q.id.as_str()).collect();
    let index: BTreeMap<&str, usize> = ids.iter().enumerate().map(|(i, id)| (*id, i)).collect();
    let mut indegree: Vec<usize> = vec![0; plan.len()];
    let mut dependents: Vec<Vec<usize>> = vec![Vec::new(); plan.len()];
    for (i, q) in plan.iter().enumerate() {
        for dep in &q.depends_on {
            if let Some(&d) = index.get(dep.as_str()) {
                indegree[i] += 1;
                dependents[d].push(i);
            }
        }
    }
    let mut order: Vec<usize> = Vec::with_capacity(plan.len());
    let mut ready: Vec<usize> = (0..plan.len()).filter(|&i| indegree[i] == 0).collect();
    while let Some(&i) = ready.first() {
        ready.remove(0);
        order.push(i);
        for &dep in &dependents[i] {
            indegree[dep] -= 1;
            if indegree[dep] == 0 {
                let pos = ready.partition_point(|&r| r < dep);
                ready.insert(pos, dep);
            }
        }
    }
    let mut out: Vec<String> = Vec::new();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for i in order {
        let id = ids[i];
        if c.quests.content.quests.iter().any(|q| q.id.as_str() == id) {
            out.push(id.to_string());
            seen.insert(id);
        }
    }
    for q in &c.quests.content.quests {
        if !seen.contains(q.id.as_str()) {
            out.push(q.id.as_str().to_string());
        }
    }
    out
}
