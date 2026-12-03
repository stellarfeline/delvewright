//! **The bench's registry** (spec-0151 §2): every check of a build, in the
//! one fixed order the build runs them in, which is the order their findings
//! print in. [`crate::compiler::check::Checks`] refuses to run one out of it.

use super::{checks, document, routes};
use crate::compiler::check::Check;

/// Every registered check, in order.
pub static REGISTRY: &[&Check] = &[
    &checks::D_VALIDATE,
    &document::D_BINDINGS,
    &document::D_PREFAB_LIBRARY,
    &document::D_L10N,
    &document::D_MARKER_CHANNEL,
    &document::D_TR_SIGIL,
    &document::D_INLINE_STYLES,
    &document::D_COMPASS_WORDS,
    &document::D_CHROME_NAMESPACE,
    &document::D_L10N_PROVENANCE,
    &document::D_LANGUAGE_CODES,
    &document::D_TEXTURES,
    &document::D_SKINS,
    &document::D_SOUNDS,
    &document::D_ART,
    &document::D_ATMOSPHERES,
    &document::D_COMPONENTS,
    &document::D_CONTENT,
    &document::D_CONDITIONS,
    &document::D_TEXT_FITS,
    &document::D_OPTION_LABELS,
    &document::D_BOOK_PAGES,
    &document::D_QUESTIONS,
    &document::D_NAME_TAGS,
    &document::D_OBJECTIVE_ACTS,
    &document::D_ACTIVITY,
    &document::D_CLOSE_GATES,
    &document::D_TELEPORT_UNDER_CUTSCENE,
    &document::D_CARRY_REALISED,
    &document::D_HEALTH_BAR_WORDS,
    &document::D_ON_KILL_FIRES,
    &document::D_NPC_CONTINUITY,
    &document::D_CAST,
    &document::D_SHARED_CAST_ANCHOR,
    &document::D_SEATING,
    &document::D_GUARANTEE,
    &document::D_PROMISES,
    &document::D_DETAIL_PLAN,
    &document::D_BRANCHES,
    &document::D_ENDINGS,
    &document::D_RECORDING,
    &document::D_LOSS,
    &document::D_STATE_PATH,
    &document::D_NAMES_TOLD,
    &document::D_SECRETS,
    &document::D_PRESENCE,
    &document::D_DESIGN,
    &document::D_CENSUS,
    &checks::D_ANALYZE,
    &checks::P_PLAN_SHORT,
    &checks::E_PLAN_FINDINGS,
    &checks::E_BIOME_PAINTS,
    &checks::E_TEMPLATE_EXTENTS,
    &checks::E_GRAVITY,
    &checks::E_AUTHORED_ACCOUNT,
    &checks::E_EDIT_BATCH,
    &checks::E_RESOURCE_COST,
    &checks::E_CONTAINERS,
    &checks::E_SIGNS,
    &checks::E_RELIGHT,
    &checks::E_DISPENSE,
    &checks::E_HOLDER_CENSUS,
    &checks::E_BODY_ANSWERS,
    &checks::E_ATMOSPHERE_REACH,
    &checks::E_SOLID_BODIES,
    &checks::E_LINKS,
    &checks::E_SEATS,
    &checks::E_BRANCH_TRANSPORT,
    &checks::E_PARTY_SEATS,
    &checks::E_ASSEMBLIES,
    &checks::E_BLOCKOUT,
    &checks::E_DECLARATIONS,
    &checks::E_WATCHERS,
    &checks::E_FRAME_WORLDS,
    &checks::E_LAYOUT,
    &routes::W_GATE_SEAL,
    &routes::W_FLUID,
    &routes::W_SEEPAGE,
    &routes::W_OCEAN_WALK,
    &routes::W_BURIAL,
    &routes::W_VALLEY,
    &routes::W_BOUNDARY,
    &routes::W_BOUND,
    &routes::W_LINK_GATHER,
    &routes::W_WAVES_SHORT,
    &routes::W_FIREWORK,
    &routes::W_HOP,
    &routes::W_RACE,
    &routes::W_MODE,
    &routes::W_LIGHTNING,
    &routes::W_SCULK,
    &routes::W_DOORS,
    &routes::W_GRADE,
    &routes::W_WIDTH,
    &routes::W_MOVES_SHORT,
    &routes::W_ACTOR_MOVES_SHORT,
    &routes::W_CUTSCENES,
    &routes::W_FRAMING,
    &routes::W_LETHAL_SEATS,
    &routes::W_DANGER,
    &routes::W_BLIND,
    &routes::W_LOOP,
    &routes::W_JUMPS,
    &routes::W_ROUTE,
    &routes::W_THRESHOLD,
    &routes::W_CHECKPOINTS,
    &routes::W_LEAVE,
    &routes::W_SEPARATE,
    &routes::W_SHUT_WAYS,
    &routes::W_STRAND,
    &routes::W_LETHAL_GATE,
    &routes::W_STAKE_SHORT,
    &routes::W_STEALTH_ZONES,
    &routes::W_STEALTH_ONSET,
    &routes::W_TRAPS,
    &routes::W_PRESS_BODIES,
    &routes::W_SHORTCUTS,
    &routes::W_AMBUSHES,
    &routes::W_TIMED_GATES,
    &routes::W_DISARMS,
    &routes::W_HAZARD_OBSERVABILITY,
    &routes::W_PACING,
    &routes::W_ROUTES,
    &routes::W_DOOR_LEAVES,
    &routes::W_REACH_COMPLETION,
    &routes::W_REACH_FOOTPRINT,
    &routes::W_STAIRS,
    &routes::W_PULSES,
    &routes::W_EXPORT,
    &routes::W_APPROACH,
    &routes::W_CLEARANCE,
    &routes::W_TRAVERSAL,
    &routes::W_DAYLIGHT,
    &routes::W_ENGAGE,
    &routes::W_WINNABILITY,
    &routes::W_LANES_SHORT,
    &routes::W_COMBAT_PLAN,
    &routes::W_RESPAWN_SAFETY,
    &routes::W_PAYLOADS_SHORT,
    &checks::E_SIGNAL,
    &checks::E_HELD_FACING,
    &checks::E_WAVE_SPAWNS,
    &checks::E_SHOT_SUBJECTS,
    &checks::E_ACTS_FOUND,
    &checks::E_PRESS,
    &checks::E_ATTACHED_LOAD,
    &checks::E_TRAP_GATES,
    &checks::E_PULSES_UNHEARD,
    &checks::E_MUSIC,
    &checks::E_PLACEMENTS_LEDGER,
    &checks::E_ATTACHED_WRITES,
    &checks::E_STEALTH_JUDGE,
    &checks::E_PACKTEST,
    &checks::E_CLICK_AGREEMENT,
    &checks::E_CRITICAL_PATH,
    &checks::E_RENDER_PLAN,
    &checks::E_SOLO,
    &checks::E_HANDBACK,
    &checks::E_OWN_CELLS,
    &checks::E_FRESH_BODIES,
    &checks::E_OWN_GATES,
    &checks::E_CONTENT,
    &checks::E_CONDITIONS,
    &checks::E_POPULATIONS,
    &checks::E_PACKTEST_QUOTA,
    &checks::E_FINISHED_TREE,
    &checks::E_SHEETS,
    &checks::E_BRANCH_ARTIFACTS,
    &checks::E_BRANCH_PATHS,
    &checks::E_LEDGERS,
    &checks::E_SIGNAL_COVERAGE,
    &checks::E_WORLD_WRITES,
    &checks::E_PLAYS,
    &checks::E_UNTRANSLATED,
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::check::UNDERIVABLE;
    use delvewright_dsl::diagnostic::{Declared, declared};
    use std::collections::BTreeSet;

    /// **Codes raised where no bench runs**, `(code, who raises it)`: a verb
    /// with no build (`delvec fmt`, `delvec metrics calibrate`, `delvec gym`,
    /// `delvec detail`, `delvec sculpt`, the view verbs) and the stages before
    /// the bench (loading a campaign directory, reading the prefab library,
    /// claiming an output directory). Each is a code of a verb's own exit
    /// table that no build's checks can raise.
    const NO_BENCH: &[(&str, &str)] = &[
        ("DW0390", "delvec metrics calibrate"),
        ("DW0391", "delvec metrics calibrate"),
        ("DW0392", "delvec metrics calibrate"),
        ("DW0770", "delvec fmt"),
        ("DW0771", "delvec fmt"),
        ("DW0772", "delvec fmt"),
        ("DW0773", "delvec fmt"),
        ("DW0774", "delvec fmt"),
        ("DW0840", "delvec gym"),
        ("DW0874", "loading a campaign directory"),
        ("DW0882", "delvec detail"),
        ("DW0951", "delvec sculpt"),
        ("DW0952", "delvec sculpt"),
        ("DW0955", "the view verbs"),
        ("DW0967", "claiming an output directory"),
        ("DW1010", "the view verbs"),
        ("DW1039", "the view verbs"),
        ("DW1040", "the view verbs"),
        ("DW1062", "reading the prefab library"),
        ("DW1100", "the view verbs"),
        ("DW1192", "the view verbs"),
    ];

    /// **Recorded debt**, `(code, what is owed)`: a code a check does not yet
    /// raise. Each is a finding about the tree, never a pass.
    const DEBT: &[(&str, &str)] = &[(
        "DW0361",
        "emission refuses two different files under one name (`insert_unique`); the refusal \
         is a check's once emission records the collision instead of judging it",
    )];

    /// The codes of the campaign pipeline `registry` and `underivable` leave
    /// unbound: declared with an exit tier — a bare `&str` code belongs to a
    /// verb with its own exit table (`prefab`, `schem`, `render`, the view
    /// arms), which runs no bench — and raised by no check that lists it and
    /// by no derivation that stops at it.
    fn unbound<'a>(registry: &[&Check], underivable: &[&str], all: &'a [Declared]) -> Vec<&'a str> {
        let held: BTreeSet<&str> = registry
            .iter()
            .flat_map(|c| c.codes.iter().copied())
            .chain(underivable.iter().copied())
            .collect();
        all.iter()
            .filter(|d| {
                d.tier.is_some()
                    && !held.contains(d.code)
                    && !NO_BENCH.iter().any(|(c, _)| *c == d.code)
                    && !DEBT.iter().any(|(c, _)| *c == d.code)
            })
            .map(|d| d.code)
            .collect()
    }

    /// **Every declared code is raised by a check that lists it, or by a
    /// derivation that cannot derive** (spec-0151 §5), and every code a check
    /// or the underivable list names is declared.
    #[test]
    fn every_declared_code_is_held_to_a_check_or_to_underivable() {
        let all = declared();
        let ids: BTreeSet<&str> = all.iter().map(|d| d.code).collect();
        let listed: usize = REGISTRY.iter().map(|c| c.codes.len()).sum();
        for c in REGISTRY {
            for code in c.codes {
                assert!(
                    ids.contains(code),
                    "`{}` lists `{code}`, which no declaration names",
                    c.id
                );
            }
        }
        for code in UNDERIVABLE {
            assert!(
                ids.contains(code),
                "`UNDERIVABLE` lists `{code}`, which no declaration names"
            );
        }
        let pipeline = all.iter().filter(|d| d.tier.is_some()).count();
        let unbound = unbound(REGISTRY, UNDERIVABLE, &all);
        for (code, who) in NO_BENCH {
            assert!(
                ids.contains(code),
                "`NO_BENCH` names `{code}`, which no declaration names"
            );
            assert!(
                !REGISTRY.iter().any(|c| c.codes.contains(code)) && !UNDERIVABLE.contains(code),
                "`{code}` is raised by {who} and a check lists it: the exemption is stale"
            );
        }
        eprintln!(
            "codes binding: {} check(s) listing {listed} code(s), {} code(s) bound to underivable; \
             {} of {pipeline} pipeline code(s) unbound, {} raised where no bench runs, {} recorded as \
             debt ({} bare verb code(s) outside the pipeline)",
            REGISTRY.len(),
            UNDERIVABLE.len(),
            unbound.len(),
            NO_BENCH.len(),
            DEBT.len(),
            all.len() - pipeline,
        );
        assert!(
            unbound.is_empty(),
            "{} declared code(s) are raised by no check and by no derivation: {unbound:?}",
            unbound.len()
        );
        assert!(!REGISTRY.is_empty() && listed > 0 && !UNDERIVABLE.is_empty());
    }

    /// The binding is not vacuous: take a check out of the registry and the
    /// codes only it lists are unbound, exactly those.
    #[test]
    fn a_check_left_out_leaves_its_codes_unbound() {
        let all = declared();
        let victim = REGISTRY
            .iter()
            .max_by_key(|c| c.codes.len())
            .expect("a registry");
        let rest: Vec<&Check> = REGISTRY
            .iter()
            .copied()
            .filter(|c| !std::ptr::eq(*c, *victim))
            .collect();
        let others: BTreeSet<&str> = rest
            .iter()
            .flat_map(|c| c.codes.iter().copied())
            .chain(UNDERIVABLE.iter().copied())
            .collect();
        let only: BTreeSet<&str> = victim
            .codes
            .iter()
            .copied()
            .filter(|c| !others.contains(c))
            .collect();
        let got: BTreeSet<&str> = unbound(&rest, UNDERIVABLE, &all).into_iter().collect();
        assert!(
            !only.is_empty(),
            "`{}` lists a code no other check lists",
            victim.id
        );
        assert_eq!(got, only, "leaving out `{}`", victim.id);
        let none: Vec<&Check> = Vec::new();
        assert_eq!(
            unbound(&none, &[], &all).len(),
            all.iter().filter(|d| d.tier.is_some()).count() - NO_BENCH.len() - DEBT.len(),
            "with no check and no stop, every pipeline code is unbound"
        );
    }

    /// What stops a derivation is a validity code (spec-0151 §3).
    #[test]
    fn every_underivable_code_is_of_the_validity_kind() {
        let all = declared();
        let validity: BTreeSet<&str> = all
            .iter()
            .filter(|d| matches!(d.kind, delvewright_dsl::diagnostic::Kind::Validity))
            .map(|d| d.code)
            .collect();
        for code in UNDERIVABLE {
            assert!(
                validity.contains(code),
                "`{code}` is underivable and not a validity code"
            );
        }
    }
}
