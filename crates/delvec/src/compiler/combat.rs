//! Compile-time combat winnability (spec-0023 §2) — the arithmetic half of the
//! three combat proofs.
//!
//! The founding invariant is that a delve is machine-verified before the owner
//! sees it; spec-0023 changes **what** the machine asserts about a fight. It no
//! longer pretends "the average player can win" was ever provable. What it does
//! prove, per mandatory encounter, is that the fight is *structurally* winnable:
//!
//! - every hostile is **damageable** ([`DW_UNDAMAGEABLE`]);
//! - every hostile's body is **reachable** — a player has somewhere to stand and
//!   swing from ([`DW_UNREACHABLE`]);
//! - **time-to-kill is bounded** by the best kit the party can field
//!   ([`DW_TTK_OVER_BUDGET`]), or the compiler says out loud that it could not
//!   compute the bound ([`DW_TTK_UNPROVEN`]);
//! - no **unavoidable single hit** on the critical path exceeds player max HP
//!   ([`DW_UNAVOIDABLE_LETHAL`]).
//!
//! Whether a fight can be won, and how hard it is, is not among them: that is
//! judged on a human playtest.
//!
//! # Every number comes from Mojang, or is refused
//!
//! Weapon damage and armour points are read from the vendored
//! `minecraft:attribute_modifiers` default components
//! (`registry::ItemCombatRegistry`); whether a damage type is reduced by armour
//! or scaled by difficulty comes from the vendored damage-type registry
//! (`registry::DamageTypeRegistry`). Mojang publishes **no** per-entity default
//! attributes, so a mob's base health is not in any vendored table — and
//! rather than invent a health table (the "invented precision" this codebase
//! refuses for `clearance::MODEL_MARGIN`), the
//! numeric TTK bound runs only where the campaign declares
//! `attributes.max_health`, and [`DW_TTK_UNPROVEN`] names every stack that opted
//! out. That is the whole reason "the bound failed" and "the bound could not be
//! computed" are two different diagnostics.
//!
//! # The Easy-halving trap
//!
//! `WorldDifficulty`'s doc comment states the Easy formula `min(dmg/2+1, dmg)`,
//! and reading only that would make this module wrong by 2× in the *lenient*
//! direction. Difficulty scaling is a property of the DAMAGE TYPE: a type scales
//! only when its `scaling` field says so for the attacker at hand, and
//! `damage` emits a bare `/damage <target> <amount> <type>` with **no
//! attacker at all**. Eight of the nine types the DSL exposes are
//! `when_caused_by_living_non_player` — i.e. unscaled here. Only
//! `minecraft:explosion` (`always`) is scaled. The arithmetic states which rule
//! it applied, every time.
//!
//! # Deliberately coarse
//!
//! spec-0023 puts human dodge/aim skill explicitly out of scope, and forbids the
//! compiler from scaling content. Every bound here is a sanity bound, sized so
//! that only a genuinely broken encounter trips it; taste stays with the author
//! and the owner's playtest. Where a fact is unknown the answer is "unproven",
//! never a guess in either direction — an encounter is never failed on an
//! assumption.

use crate::compiler::failure::Failure;
use delvewright_dsl::Verb;
use std::collections::{BTreeMap, BTreeSet};

use delvewright_dsl::{
    Actor, Campaign, Diagnostic, EncounterTier, EquipSlot, QuestEffect, Wave, WaveMob,
    WorldDifficulty,
};
use serde_json::{Value, json};

use crate::compiler::nav::World;
use crate::compiler::plan::{self, Plan, Step};
use crate::compiler::registry::{DamageTypeRegistry, ItemCombatRegistry};
use delvewright_dsl::{DwCode, ExitTier};

delvewright_dsl::dw_code! {
    /// `DW0470`: a hostile the party is *required* to kill can never be damaged.
    pub const DW_UNDAMAGEABLE: DwCode = DwCode::new("DW0470", ExitTier::Build, Kind::Claim(Claim::Completable));
}

delvewright_dsl::dw_code! {
    /// `DW0471`: a hostile the party is required to kill has no cell to be fought
    /// from — its body is walled in.
    pub const DW_UNREACHABLE: DwCode = DwCode::new("DW0471", ExitTier::Build, Kind::Claim(Claim::Completable));
}

delvewright_dsl::dw_code! {
    /// `DW0472`: a mandatory encounter's declared health outlasts the best kit the
    /// party can field, by the [`TTK_BUDGET_HITS`] sanity bound.
    pub const DW_TTK_OVER_BUDGET: DwCode = DwCode::new("DW0472", ExitTier::Build, Kind::Claim(Claim::Completable));
}

delvewright_dsl::dw_code! {
    /// `DW0473`: an unavoidable scripted hit on the critical path kills a
    /// full-health player outright.
    pub const DW_UNAVOIDABLE_LETHAL: DwCode = DwCode::new("DW0473", ExitTier::Build, Kind::Protection);
}

delvewright_dsl::dw_code! {
    /// `DW0475`: (warning) the numeric time-to-kill bound could not be computed.
    pub const DW_TTK_UNPROVEN: DwCode = DwCode::new("DW0475", ExitTier::Build, Kind::Report(Intent::None));
}

/// The vanilla player's `minecraft:max_health` base value. The DSL exposes no
/// player-attribute surface at all, so this is not a default — it is the only
/// value a delve can ship.
///
/// One definition, in the metrics table (spec-0049 §2), which is also where the
/// survivable-fall figure derives from it.
pub use delvewright_dsl::metrics::PLAYER_MAX_HEALTH;

/// The vanilla player's `minecraft:attack_damage` base value: the fist. A held
/// weapon's `attack_damage` modifier ADDS to it ([`ItemCombat::attack_damage`]
/// is the modifier, not the total), so a blow with an iron sword is 1 + 5 = 6.
///
/// Read from the pinned 1.21.11 server's `Player.createAttributes`
/// (`ATTACK_DAMAGE, 1.0`), and measured on that server by a second instrument
/// that shares nothing with the first: a player holding an iron sword reads
/// `attack_damage` 6.0 (`docs/notes/shield-and-guard-fight.md` §2). No DSL
/// surface can change it.
///
/// [`ItemCombat::attack_damage`]: crate::compiler::registry::ItemCombat::attack_damage
pub const PLAYER_BASE_ATTACK_DAMAGE: f64 = 1.0;

/// The vanilla player's `minecraft:attack_speed` base value, which a held
/// weapon's (negative) `attack_speed` modifier subtracts from. Used only to put
/// an indicative *duration* next to the hit count in a diagnostic — never in the
/// gate itself, which counts swings and therefore needs no timing model.
pub const PLAYER_BASE_ATTACK_SPEED: f64 = 4.0;

/// How many swings one player may need to clear a single mandatory encounter
/// before the compiler calls its numbers wrong.
///
/// A swing is the ordinary blow: fully charged, not a critical hit, not a
/// sweep — the one blow whose damage is a function of the kit alone (see
/// [`landed_blow`]). Deliberately enormous. An iron sword's 6-point blow
/// clearing eight bare 20-HP zombies is 4 swings each, 32 in all; this bound is
/// reached only around 2400 HP of unarmoured health against that sword — a
/// stack that is not a hard fight but a wrong number. spec-0023 asks for "a
/// sanity bound, not a balance opinion", and whether a fight can be won is
/// judged on a human playtest, never here.
pub const TTK_BUDGET_HITS: u32 = 400;

/// The `minecraft:resistance` amplifier at which incoming damage reduction
/// reaches 100%. Vanilla resistance reduces by 20% per level, so amplifier 4
/// (level V) is total immunity to everything outside
/// `#minecraft:bypasses_resistance` — a fact the emitter already relies on for
/// its PackTest scaffolding, and the only way a wave mob can be spelled
/// unkillable.
pub const RESISTANCE_IMMUNE_AMPLIFIER: u32 = 4;

/// One mandatory encounter: a wave a `kill` objective on the compiled critical
/// path requires the party to clear.
#[derive(Debug, Clone)]
pub struct Encounter {
    /// The wave id (`wave/<kebab>`).
    pub wave_id: String,
    /// The `kill` objective the wave completes.
    pub objective_id: String,
    /// Index into `plan.critical_path` of the `kill` step — the compiler's OWN
    /// coordinate system, the one every `fire_step` and nav proof indexes.
    ///
    /// This is **not** the index the harness sees: the exported
    /// `critical-path.json` also carries the `rest` and `witness-strike` steps.
    /// The emitted combat plan states exported coordinates, read from the main
    /// path's [`crate::compiler::plan::Plan::exported_layout`].
    pub step: usize,
    /// What the content bills the fight as (`ordinary` unless declared).
    pub tier: EncounterTier,
    /// The wave anchor cell.
    pub pos: [i32; 3],
    /// Total mob count.
    pub count: i32,
    /// Does resting re-seat this wave (spec-0016 §1)?
    pub respawns_on_rest: bool,
    /// The checkpoint the party respawns at while this encounter is live, if the
    /// campaign has set one by then, as its [`crate::compiler::plan::CheckpointPlan::index`];
    /// the combat plan writes its seat ([`Plan::seat`]).
    pub checkpoint: Option<usize>,
}

/// Cheap gate: does this campaign have any mandatory **wave** fight? Used where
/// the question is genuinely about a `kill` step — the die-retry stage, the
/// checkpoint a death at a wave returns to.
///
/// **Not the test for "does this campaign have combat".** That is
/// [`mandatory_fights`]; see its doc comment for why the distinction cost the
/// island its whole spec-0023 pass.
pub fn has_encounters(plan: &Plan) -> bool {
    plan.critical_path
        .iter()
        .any(|s| matches!(s, Step::Kill { .. }))
}

/// Every fight the party cannot walk away from, of either shape.
///
/// ## The defect this replaces
///
/// The spec-0023 winnability pass — `DW0470` (a required hostile that cannot be
/// damaged), `DW0471` (nowhere to fight it from), `DW0472`/`DW0475` (time to
/// kill), `DW0473` (an unavoidable scripted one-shot) — was gated on
/// [`has_encounters`], which is
/// **`kill`-a-wave, the verb**. A campaign whose combat is *actors* therefore ran
/// none of it: `nobodys-cave-island` turns five bodies loose on the party, bills
/// one of them `elite`, ships zero `kill` objectives — and every one of those six
/// diagnostics was structurally unreachable on it for twenty-two owner rounds,
/// with `combat-plan.json` reporting `encounters: 0` and nothing anywhere saying
/// that was a coverage fact rather than a content fact (the staging gate's
/// `UNBOUND` verdict, row `bell-05`).
///
/// Hostility is [`hostile_actors`]'s predicate, not a second opinion: an
/// `unleash-actor` beat is the campaign's own statement that the party fights
/// this body, and nothing short of it can swing back.
#[derive(Clone, Debug, Default)]
pub struct Fights {
    /// Mandatory wave fights — one per critical-path `kill` step.
    pub waves: Vec<String>,
    /// Actors the campaign turns loose on the party.
    pub actors: Vec<String>,
}

impl Fights {
    /// The binding count: how many fights any combat proof has to reason about.
    pub fn total(&self) -> usize {
        self.waves.len() + self.actors.len()
    }

    /// Whether this campaign has combat at all.
    pub fn any(&self) -> bool {
        self.total() > 0
    }

    /// Why the count is zero, when it is — so a combat pass that examined nothing
    /// says so instead of returning a silent green.
    pub fn reason(&self) -> Option<&'static str> {
        (!self.any()).then_some(
            "this campaign declares no mandatory combat of either shape: no critical-path `kill` \
             objective names a wave, and no `unleash-actor` beat turns an actor loose on the \
             party. Every spec-0023 winnability proof is therefore inapplicable here rather than \
             passed — a delve with no fights is a legitimate state, and this is the line that \
             keeps it from reading as one that was checked",
        )
    }

    /// The `fights` block of `combat-plan.json`.
    pub fn to_json(&self) -> Value {
        let mut o = json!({
            "waves": self.waves,
            "actors": self.actors,
            "total": self.total(),
            "unbound": !self.any(),
        });
        if let Some(why) = self.reason() {
            o["reason"] = json!(why);
        }
        o
    }
}

/// Collect [`Fights`] for a compiled plan, in deterministic content order.
pub fn mandatory_fights(plan: &Plan) -> Fights {
    Fights {
        waves: encounters(plan).into_iter().map(|e| e.wave_id).collect(),
        actors: hostile_actors(plan.campaign)
            .into_iter()
            .map(|a| a.id.as_str().to_string())
            .collect(),
    }
}

/// The effective world difficulty: what the campaign declared, else the
/// engine's derivation — the one rule ([`delvewright_dsl::effective_difficulty`])
/// the emitter ships to `server.properties`.
pub fn effective_difficulty(c: &Campaign) -> WorldDifficulty {
    delvewright_dsl::effective_difficulty(c)
}

/// Apply the world difficulty's player-damage multiplier.
///
/// This is only ever correct **together with** the damage type's `scaling`
/// field; call it through [`incoming_damage`], never directly, or you reproduce
/// the Easy-halving trap this module's header describes.
fn difficulty_scaled(amount: f64, difficulty: WorldDifficulty) -> f64 {
    match difficulty {
        // `min(dmg / 2 + 1, dmg)`.
        WorldDifficulty::Easy => (amount / 2.0 + 1.0).min(amount),
        WorldDifficulty::Normal => amount,
        WorldDifficulty::Hard => amount * 3.0 / 2.0,
        // Rejected by `DW0468` long before any build reaches here; the arm
        // exists so this match needs no catch-all that could hide a new variant.
        WorldDifficulty::Peaceful => amount,
    }
}

/// What a declared `damage` amount actually lands as, and the one-line
/// statement of how that number was reached.
///
/// Returns `None` when the compiler declines to adjudicate: an armour-respecting
/// damage type's landed amount depends on what the player is wearing at that
/// beat, and a kit is a flat item list with no slots, so the compiler does not
/// know. Declining is the false-positive-free choice — the DSL's default type,
/// `generic`, bypasses armour, which is where scripted consequence lives.
pub fn incoming_damage(
    amount: u32,
    damage_type: &str,
    difficulty: WorldDifficulty,
    types: &DamageTypeRegistry,
) -> Option<(f64, String)> {
    let facts = types.get(damage_type)?;
    if !facts.bypasses_armor {
        return None;
    }
    let raw = f64::from(amount);
    if facts.scales_without_attacker() {
        let scaled = difficulty_scaled(raw, difficulty);
        Some((
            scaled,
            format!(
                "{raw} x difficulty({}) = {scaled} (damage type {damage_type} has \
                 scaling=\"always\", so the difficulty multiplier applies)",
                difficulty.token()
            ),
        ))
    } else {
        Some((
            raw,
            format!(
                "{raw}, UNSCALED: damage type {damage_type} has scaling=\"{}\", and \
                 `damage` emits `/damage` with no attacker — so difficulty \
                 ({}) does not touch it",
                facts.scaling,
                difficulty.token()
            ),
        ))
    }
}

/// The best ordinary blow any one class can land — [`PLAYER_BASE_ATTACK_DAMAGE`]
/// plus the largest weapon `attack_damage` modifier in its kit — and the
/// class/item it came from. `None` when no kit carries an item with an
/// `attack_damage` attribute — which means *unknown*, not zero: a bow deals real
/// damage and has no such attribute (its damage is projectile code, in no
/// vanilla data at all).
///
/// A kit item carries no enchantments (the `classes` schema has no such field),
/// so no Sharpness term exists here. A weapon the party may find, be given or
/// buy later is not the kit the party fields.
fn best_melee_hit(c: &Campaign, items: &ItemCombatRegistry) -> Option<(f64, String, String)> {
    let mut best: Option<(f64, String, String)> = None;
    for class in &c.classes.content.classes {
        for kit in &class.kit {
            let Some(stats) = items.get(&kit.item) else {
                continue;
            };
            if stats.attack_damage <= 0.0 {
                continue;
            }
            if best
                .as_ref()
                .is_none_or(|(d, _, _)| stats.attack_damage > *d)
            {
                best = Some((
                    stats.attack_damage,
                    class.id.as_str().to_string(),
                    kit.item.clone(),
                ));
            }
        }
    }
    best.map(|(modifier, class, item)| (PLAYER_BASE_ATTACK_DAMAGE + modifier, class, item))
}

/// A vanilla constant of `CombatRules` at 1.21.11: the armour value past which
/// armour stops helping, and the divisor that turns armour points into a
/// fraction of the blow (`MAX_ARMOR`, `ARMOR_PROTECTION_DIVIDER`).
const ARMOR_CAP: f32 = 20.0;
const ARMOR_DIVIDER: f32 = 25.0;

/// The `minecraft:armor` / `minecraft:armor_toughness` attribute ceilings at
/// 1.21.11 (`Attributes.ARMOR` 0..30, `Attributes.ARMOR_TOUGHNESS` 0..20). A
/// sum of worn pieces past these is clamped by the attribute itself.
const ARMOR_ATTRIBUTE_MAX: f64 = 30.0;
const TOUGHNESS_ATTRIBUTE_MAX: f64 = 20.0;

/// The enchantment the pinned game applies to a player's melee blow on a worn
/// piece: `minecraft:protection`, whose `damage_protection` effect adds its level
/// (`linear`, base 1, +1 per level above the first) for every damage type not in
/// `#minecraft:bypasses_invulnerability`. The other protections carry a
/// damage-type requirement `minecraft:player_attack` does not meet.
const PROTECTION: &str = "minecraft:protection";

/// What a mob's declared gear does to a blow landing on it: the armour,
/// toughness and protection its worn pieces contribute.
///
/// **A floor, never an equality.** A species' own base armour — a zombie's 2 —
/// is in no published data, so it is not counted, and a `body`-slot piece is
/// not counted either (whether a body keeps it depends on the species). Every
/// omission makes a blow land harder, so the swings computed from this are the
/// fewest the fight can take and a refusal never rests on an assumption.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct WornDefence {
    /// Armour points of the pieces worn in their own slot, before the attribute
    /// ceiling.
    pub armor: f64,
    /// Armour toughness of the same pieces.
    pub toughness: f64,
    /// Summed `minecraft:protection` levels on pieces in the four humanoid armour
    /// slots.
    pub protection: u32,
}

/// Does a piece in `slot` contribute its armour to the body wearing it?
///
/// Only in a humanoid armour slot, and only when that slot is the one the item's
/// own `equippable` component names: an armour item's attribute modifiers are
/// scoped to that slot, so an iron chestplate on a head gives the head nothing.
/// The one rule for "what armour does this body wear" — the muster's armour
/// floor and [`worn_defence`] both read it.
pub(crate) fn worn_as_armour(slot: EquipSlot, item: &str) -> bool {
    static EQUIPPABLE: std::sync::LazyLock<BTreeMap<String, delvewright_dsl::Equippable>> =
        std::sync::LazyLock::new(|| {
            crate::compiler::registry::ItemEquippableTable::v1_21_11().items
        });
    if !matches!(
        slot,
        EquipSlot::Head | EquipSlot::Chest | EquipSlot::Legs | EquipSlot::Feet
    ) {
        return false;
    }
    let id = if item.contains(':') {
        item.to_string()
    } else {
        format!("minecraft:{item}")
    };
    EQUIPPABLE
        .get(&id)
        .and_then(delvewright_dsl::Equippable::declared_slot)
        == Some(slot)
}

/// The [`WornDefence`] of one wave stack, over the equipment the `summon`
/// actually writes (`emit::wave_equipment_slots`, the one resolution of what a
/// stack wears).
pub fn worn_defence(mob: &WaveMob, items: &ItemCombatRegistry) -> WornDefence {
    let mut d = WornDefence::default();
    for (slot, item, piece) in
        crate::compiler::emit::wave_equipment_slots(&mob.entity, mob.equipment.as_ref())
    {
        if worn_as_armour(slot, item)
            && let Some(stats) = items.get(item)
        {
            d.armor += stats.armor;
            d.toughness += stats.armor_toughness;
        }
        // Vanilla applies an armour-slot enchantment to whatever stands in an
        // armour slot, whatever the item is (`EnchantmentHelper`'s per-slot
        // iteration checks the enchantment's slot group, never the item).
        if matches!(
            slot,
            EquipSlot::Head | EquipSlot::Chest | EquipSlot::Legs | EquipSlot::Feet
        ) && let Some(piece) = piece
        {
            for (id, level) in piece.enchantments() {
                let full = if id.contains(':') {
                    id.clone()
                } else {
                    format!("minecraft:{id}")
                };
                if full == PROTECTION {
                    d.protection += *level;
                }
            }
        }
    }
    d
}

/// What one ordinary blow of `hit` points lands as on a body with `defence` and
/// the incoming-damage `resistance` multiplier — the pinned game's own
/// arithmetic, in its own `f32`, in its own order (`LivingEntity.actuallyHurt`
/// at 1.21.11):
///
/// 1. armour (`CombatRules.getDamageAfterAbsorb`): with `a` the floored armour
///    value and `t` the toughness, the blow keeps
///    `1 − clamp(a − hit / (2 + t/4), a/5, 20) / 25` of itself;
/// 2. resistance (`getDamageAfterMagicAbsorb`): 20% per level;
/// 3. protection (`CombatRules.getDamageAfterMagicAbsorb`): the blow keeps
///    `1 − min(protection, 20) / 25` of itself.
///
/// Difficulty is not a term: the pinned game scales damage by difficulty only
/// in `Player.hurtServer`, i.e. only damage a PLAYER takes. A player's blow on a
/// mob lands the same on every difficulty.
pub fn landed_blow(hit: f64, defence: WornDefence, resistance: f64) -> f64 {
    let hit = hit as f32;
    let armor = defence.armor.min(ARMOR_ATTRIBUTE_MAX).floor() as f32;
    let toughness = defence.toughness.min(TOUGHNESS_ATTRIBUTE_MAX) as f32;
    let per = (armor - hit / (2.0 + toughness / 4.0)).clamp(armor * 0.2, ARMOR_CAP);
    let mut landed = hit * (1.0 - per / ARMOR_DIVIDER);
    landed = (landed * resistance as f32).max(0.0);
    let protection = (defence.protection as f32).min(ARMOR_CAP);
    if protection > 0.0 {
        landed *= 1.0 - protection / ARMOR_DIVIDER;
    }
    f64::from(landed)
}

/// Swings per second for a weapon: the player's base attack speed plus the
/// item's (negative) modifier. Context only — never part of a gate.
fn swings_per_second(item: &str, items: &ItemCombatRegistry) -> f64 {
    let modifier = items.get(item).map(|s| s.attack_speed).unwrap_or(0.0);
    (PLAYER_BASE_ATTACK_SPEED + modifier).max(0.1)
}

/// The incoming-damage multiplier a mob's declared `effects` give it, and the
/// effect that set it. 0.0 means total immunity.
fn mob_damage_multiplier(mob: &WaveMob) -> (f64, Option<(String, u32)>) {
    let mut worst: Option<(String, u32)> = None;
    let mut multiplier = 1.0_f64;
    for e in &mob.effects {
        if e.effect != "minecraft:resistance" && e.effect != "resistance" {
            continue;
        }
        let reduction = f64::from(e.amplifier + 1) * 0.2;
        let m = (1.0 - reduction).max(0.0);
        if m < multiplier {
            multiplier = m;
            worst = Some((e.effect.clone(), e.amplifier));
        }
    }
    (multiplier, worst)
}

/// Collect the mandatory encounters of a compiled plan, in critical-path order.
pub fn encounters(plan: &Plan) -> Vec<Encounter> {
    let mut out = Vec::new();
    for (i, step) in plan.critical_path.iter().enumerate() {
        let Step::Kill {
            objective_id,
            wave_id,
            pos,
            count,
            ..
        } = step
        else {
            continue;
        };
        let wave = plan::wave_of(plan.campaign, wave_id);
        // The checkpoint governing a death at this encounter is the last one the
        // campaign fires STRICTLY BEFORE the step (spec-0012 checkpoints are
        // party-wide and monotonic by quest order).
        //
        // `< i`, not `<= i`, and the difference is a real defect. A checkpoint's
        // `fire_step` is the step whose COMPLETION arms it — for a bonfire, the
        // beat after which a rest first becomes possible. A death *during* step
        // i happens while step i is unfinished, so a checkpoint armed by step i
        // does not exist yet at that death. `<= i` handed the encounter a
        // respawn point one beat in its own future: souls-bonfire arms bonfire 0
        // from `obj/slay`'s completion — the very kill this encounter IS — and
        // the plan claimed a death mid-fight would return the party to that
        // fire, when in truth it returns them to world spawn.
        //
        // Fixing it toward the STRICTER answer is deliberate: the die-retry
        // stage asserts the party respawns at the governing checkpoint, so an
        // over-generous claim here is a proof that measures the delve against a
        // rest point the player never had. An encounter with no governing
        // checkpoint reports none, and the ladder judges it for what it is.
        //
        // "Last" is by the step that fires it, never by where the document
        // writes it: `plan.checkpoints` is content-ordered, and a campaign
        // whose quests are written in another order than the path walks them
        // has an earlier checkpoint later in that list.
        let checkpoint = governing_checkpoint(
            plan.checkpoints.iter().map(|cp| (cp.fire_step, cp.index)),
            i,
        );
        out.push(Encounter {
            wave_id: wave_id.clone(),
            objective_id: objective_id.clone(),
            step: i,
            tier: wave.and_then(|w| w.tier).unwrap_or_default(),
            pos: *pos,
            count: *count,
            respawns_on_rest: wave.is_some_and(|w| w.respawns_on_rest),
            checkpoint,
        });
    }
    out
}

/// **A run-back** (spec-0016 §1, spec-0023 §3): a `respawns_on_rest` wave the
/// path has already cleared, re-seated by a rest the path performs, standing
/// within its own aggro radius of a leg the path walks afterwards.
///
/// For a player this is the souls run-back — the fight comes back and the way
/// on goes past it. The bonfire does not retire the wave, so the leg is not
/// empty: it is an encounter the party passes again, and a machine plan that
/// exports it as a plain walk is claiming a leg that does not exist. spec-0023
/// §3 says what the ladder does at an encounter — it runs it under a labelled
/// assist, and runs everything BETWEEN fights clean — so a run-back is exported
/// as an encounter of its own, and the ladder fights it before walking the leg.
#[derive(Debug, Clone, PartialEq)]
pub struct RunBack {
    /// The re-seated wave.
    pub wave_id: String,
    /// The `kill` objective that cleared it the first time.
    pub objective_id: String,
    /// The bonfire (`CheckpointPlan::index`) whose rest re-seats it.
    pub bonfire: usize,
    /// The step the re-crossing leg walks TO, by its own token — an objective
    /// id or a trigger id. A token rather than an index because the same beat
    /// has a different index on every per-branch path, and every one of those
    /// paths reads this one plan.
    pub before: String,
    /// The wave anchor cell — where the fight is fought.
    pub pos: [i32; 3],
    /// Total mob count, as re-seated (a re-seat is full count, full health).
    pub count: i32,
    /// What the content bills the fight as.
    pub tier: EncounterTier,
    /// The perception radius the crossing was measured at.
    pub radius: f64,
    /// The routed cell nearest the wave, and its distance: what makes the leg
    /// a crossing.
    pub crossing: [i32; 3],
    /// How far `crossing` is from the nearest occupied cell of the wave.
    pub distance: f64,
    /// Which exported paths carry it (`critical-path`, or a branch slug).
    pub paths: BTreeSet<String>,
}

/// One exported path as the run-back finder reads it: a label, its step list,
/// and the proven routes of its walked legs (each leg's `to_step` indexes
/// `steps`).
pub struct PathLegs<'a> {
    /// `critical-path` or a branch slug.
    pub label: String,
    /// The path's steps (the compiler's own coordinates, no rest splices).
    pub steps: &'a [Step],
    /// The routes DW0311 proved over those steps.
    pub routes: &'a [crate::compiler::nav::LegRoute],
}

/// Every [`RunBack`] on every exported path, deduplicated by
/// `(wave, bonfire, before)` with the paths that carry it unioned.
///
/// Per path: for each `respawns_on_rest` wave cleared by a `kill` step `k`,
/// for each bonfire whose rest the path performs at or after `k` (the rest is
/// performed where [`crate::compiler::plan::Plan::rest_after`] places it), the FIRST
/// walked leg after that rest whose routed cells come within the wave's aggro
/// radius (plus its reach margin) of any cell the wave occupies, in sight of it,
/// is a run-back. Only the first: once fought, the wave stays down until the
/// next rest. The first leg after the rest is routed from the fire
/// ([`crate::compiler::nav::LegRoute::rerouted_from`]), where the party actually
/// sets off from.
///
/// The aggro model is [`crate::compiler::nav::aggro_sources`], the one the
/// respawn safe zone (`DW0478`) measures with — seated spawn cells and a lane's
/// marched corridor, radius the declared `follow_range` or the documented
/// default — plus the sight gate the aggro-edge ring already uses
/// ([`World::has_line_of_sight`]): vanilla's nearest-attackable-target goal
/// acquires only a target it can see, so a leg on the far side of a wall from
/// the seat is not a meeting. The sight test runs over the assembled world with
/// no runtime region state, the same world the ring is placed in.
pub fn run_backs(
    plan: &Plan,
    world: &World,
    paths: &[PathLegs<'_>],
    sources: &[crate::compiler::nav::AggroSource],
) -> Vec<RunBack> {
    let mut out: Vec<RunBack> = Vec::new();
    for path in paths {
        for (k, step) in path.steps.iter().enumerate() {
            let Step::Kill {
                objective_id,
                wave_id,
                pos,
                count,
                ..
            } = step
            else {
                continue;
            };
            let Some(wave) = plan::wave_of(plan.campaign, wave_id) else {
                continue;
            };
            if !wave.respawns_on_rest {
                continue;
            }
            let Some(src) = sources.iter().find(|s| s.id == *wave_id) else {
                continue;
            };
            for b in plan.bonfires() {
                // Where this path performs the rest (`Plan::rest_after`).
                let Some(r) = plan.rest_after(path.steps, b) else {
                    continue;
                };
                if r < k {
                    continue;
                }
                let mut legs: Vec<&crate::compiler::nav::LegRoute> =
                    path.routes.iter().filter(|l| l.to_step > r).collect();
                legs.sort_by_key(|l| l.to_step);
                // The first leg after the rest sets off from the fire, not from the
                // step before it: the party walked to the fire to rest.
                let first = legs.first().map(|l| l.to_step);
                let hit =
                    legs.into_iter().find_map(|leg| {
                        // The leg that walks to this wave's own kill again fights it
                        // there; that is not a run-back.
                        if path.steps.get(leg.to_step).is_some_and(
                            |s| matches!(s, Step::Kill { wave_id: w, .. } if w == wave_id),
                        ) {
                            return None;
                        }
                        let from_fire;
                        let cells: &[[i32; 3]] = if Some(leg.to_step) == first {
                            // From the fire's seat: the party stands beside the
                            // rest object, never in it.
                            from_fire = world
                                .rest_seat_of(b)
                                .and_then(|seat| leg.rerouted_from(world, seat));
                            from_fire.as_deref().unwrap_or(&leg.cells)
                        } else {
                            &leg.cells
                        };
                        let mut best: Option<([i32; 3], f64)> = None;
                        for c in cells {
                            for (_, cell, margin) in &src.cells {
                                let d = (0..3)
                                    .map(|i| f64::from(c[i] - cell[i]).powi(2))
                                    .sum::<f64>()
                                    .sqrt();
                                if d <= src.radius + margin
                                    && best.is_none_or(|(_, b)| d < b)
                                    && world.has_line_of_sight(*cell, *c)
                                {
                                    best = Some((*c, d));
                                }
                            }
                        }
                        best.map(|(c, d)| (leg.to_step, c, d))
                    });
                let Some((to, crossing, distance)) = hit else {
                    continue;
                };
                let Some(before) = path
                    .steps
                    .get(to)
                    .and_then(|s| s.objective().or(s.trigger()))
                else {
                    continue;
                };
                if let Some(rb) = out
                    .iter_mut()
                    .find(|x| x.wave_id == *wave_id && x.bonfire == b.index && x.before == before)
                {
                    rb.paths.insert(path.label.clone());
                    continue;
                }
                out.push(RunBack {
                    wave_id: wave_id.clone(),
                    objective_id: objective_id.clone(),
                    bonfire: b.index,
                    before: before.to_string(),
                    pos: *pos,
                    count: *count,
                    tier: wave.tier.unwrap_or_default(),
                    radius: src.radius,
                    crossing,
                    distance,
                    paths: BTreeSet::from([path.label.clone()]),
                });
            }
        }
    }
    out
}

/// The `run_backs` block of `combat-plan.json`.
fn run_backs_json(run_backs: &[RunBack]) -> Value {
    json!(
        run_backs
            .iter()
            .map(|r| json!({
                "wave": r.wave_id,
                "objective": r.objective_id,
                "bonfire": r.bonfire,
                "before": r.before,
                "tier": r.tier.token(),
                "pos": [r.pos[0], r.pos[1], r.pos[2]],
                "count": r.count,
                "radius": r.radius,
                "crossing": [r.crossing[0], r.crossing[1], r.crossing[2]],
                "distance": (r.distance * 100.0).round() / 100.0,
                "paths": r.paths,
            }))
            .collect::<Vec<_>>()
    )
}

/// The mandatory-encounter wave ids, for the checks that walk waves directly.
fn mandatory_waves(plan: &Plan) -> BTreeSet<String> {
    encounters(plan).into_iter().map(|e| e.wave_id).collect()
}

/// Every actor the campaign turns loose on the party, in declaration order —
/// the campaign's own answer to "which actors are *fights*".
///
/// Hostility is read off the campaign's own declarations, by the SAME rule the
/// die-retry / assist machinery uses to decide an actor is a fight at all
/// ([`actor_coverage`]'s "unleash or nothing"): an `unleash-actor` beat replaces
/// the puppet with a real-AI twin that swings back, and nothing short of it can
/// damage a player — a staged puppet is `NoAI` and knockback-immune (and
/// `Invulnerable` unless `vulnerable`), so it never attacks. Never inferred from
/// the species: the pinned entity registry is a membership set with no
/// mob-category data (`DW0469`'s rule), so the compiler cannot and does not ask
/// whether `minecraft:sheep` is a monster.
///
/// One predicate, two consumers: the floor-gate ledger below, and the bonfire's
/// undefeated re-seat (spec-0016 §1) — which must refresh exactly the bodies the
/// party can be fighting when they rest, and nothing that is scenery.
pub fn hostile_actors(c: &Campaign) -> Vec<&Actor> {
    let unleashed = delvewright_dsl::unleashed_actors(c);
    c.quests
        .content
        .actors
        .iter()
        .filter(|a| unleashed.contains(a.id.as_str()))
        .collect()
}

/// Is there a cell a player could stand on and swing from, adjacent to this
/// body?
///
/// Deliberately **local**: a Chebyshev-1 ring around each column the body
/// occupies, over the elevations the body spans. It says nothing about global
/// connectivity, which is what makes it free of the false positives a
/// reachability flood would produce — a room legitimately opened later by a gate
/// or a shortcut is not disconnected, it is merely shut for now, and
/// `check_critical_path` already owns that question. What this catches is the
/// thing no other proof does: a body with no fighting cell beside it at all,
/// walled in on every side.
fn has_fighting_cell(world: &World, cell: [i32; 3], (width, height): (f64, f64)) -> bool {
    // How many cells the body's footprint spans on each horizontal axis, and how
    // many its height spans vertically — both rounded up, so a wide body's
    // shoulders are included.
    let span = (width.ceil() as i32 - 1).max(0);
    let rise = (height.ceil() as i32 - 1).max(0);
    for dx in -1 - span..=1 + span {
        for dz in -1 - span..=1 + span {
            for dy in -1..=rise {
                let c = [cell[0] + dx, cell[1] + dy, cell[2] + dz];
                if c == cell {
                    continue;
                }
                if world.rest_kind(c) == Some(crate::compiler::nav::RestKind::Standing) {
                    return true;
                }
            }
        }
    }
    false
}

/// One seated hostile: the wave that owns it, the entity, its body's size and the
/// exact cell the datapack will summon it on.
type SeatedHostile = (String, String, (f64, f64), [i32; 3]);

/// Pair each mandatory wave's mobs with the standable cells `plan_wave_spawns`
/// seated them on, in declaration order (each stack takes `count` seats).
fn seated_hostiles(
    waves: &[Wave],
    mandatory: &BTreeSet<String>,
    placements: &BTreeMap<String, Vec<[i32; 3]>>,
) -> Vec<SeatedHostile> {
    let mut out = Vec::new();
    for wave in waves {
        if !mandatory.contains(wave.id.as_str()) {
            continue;
        }
        let Some(cells) = placements.get(wave.id.as_str()) else {
            continue;
        };
        for (mob, cell) in crate::compiler::plan::wave_seats(wave, cells) {
            out.push((
                wave.id.as_str().to_string(),
                mob.entity.clone(),
                crate::compiler::nav::mob_body_dims(mob),
                cell,
            ));
        }
    }
    out
}

/// The `DW0470` finding list: mandatory hostiles nothing in a kit can hurt.
fn undamageable_hostiles(waves: &[Wave], mandatory: &BTreeSet<String>) -> Vec<String> {
    let mut out = Vec::new();
    for wave in waves {
        if !mandatory.contains(wave.id.as_str()) {
            continue;
        }
        for mob in &wave.mobs {
            let (multiplier, source) = mob_damage_multiplier(mob);
            if multiplier > 0.0 {
                continue;
            }
            let (effect, amplifier) = source.expect("a zero multiplier always names its effect");
            out.push(format!(
                "  {} x{} in {} carries `{effect}` amplifier {amplifier} (level {}): \
                 100% damage reduction, i.e. total immunity",
                mob.entity,
                mob.count.max(),
                wave.id.as_str(),
                amplifier + 1,
            ));
        }
    }
    out
}

/// The `DW0471` finding list: seated hostiles with no cell to be fought from.
fn unreachable_hostiles(world: &World, seated: &[SeatedHostile]) -> Vec<String> {
    seated
        .iter()
        .filter(|(_, _, dims, cell)| !has_fighting_cell(world, *cell, *dims))
        .map(|(wave, entity, _, cell)| {
            format!(
                "  {entity} of {wave} is seated at [{}, {}, {}] with no standable cell \
                 anywhere around it",
                cell[0], cell[1], cell[2]
            )
        })
        .collect()
}

/// One stack's share of an encounter's time to kill.
#[derive(Debug, Clone, PartialEq)]
pub struct StackTtk {
    /// The stack's entity.
    pub entity: String,
    /// How many bodies.
    pub count: u32,
    /// Declared `attributes.max_health`.
    pub max_health: f64,
    /// What the gear counted for it.
    pub defence: WornDefence,
    /// The incoming-damage multiplier its `minecraft:resistance` gives.
    pub resistance: f64,
    /// What one ordinary blow lands as ([`landed_blow`]).
    pub landed: f64,
    /// `ceil(max_health / landed)`: swings for one body.
    pub per_body: u64,
}

/// The `DW0472` arithmetic for one encounter against one blow, over the stacks
/// that declare `attributes.max_health` (the rest are `DW0475`'s).
#[derive(Debug, Clone, PartialEq)]
pub struct EncounterTtk {
    /// Every counted stack.
    pub stacks: Vec<StackTtk>,
    /// `Σ count × per_body` — the fewest ordinary swings that clear the
    /// declared stacks.
    pub swings: u64,
}

impl EncounterTtk {
    /// One line per stack, showing the arithmetic.
    pub fn lines(&self) -> Vec<String> {
        self.stacks
            .iter()
            .map(|s| {
                let resisted = if s.resistance < 1.0 {
                    format!(" x resistance {}", s.resistance)
                } else {
                    String::new()
                };
                let protection = if s.defence.protection > 0 {
                    format!(" x protection(1 - {}/25)", s.defence.protection.min(20))
                } else {
                    String::new()
                };
                format!(
                    "  {} x{}: max_health {}, armour {} toughness {} (worn pieces; species \
                     base not counted){resisted}{protection} -> each blow lands {:.4} -> \
                     ceil({} / {:.4}) = {} swings a body, {} for the stack",
                    s.entity,
                    s.count,
                    s.max_health,
                    s.defence.armor.min(ARMOR_ATTRIBUTE_MAX).floor(),
                    s.defence.toughness.min(TOUGHNESS_ATTRIBUTE_MAX),
                    s.landed,
                    s.max_health,
                    s.landed,
                    s.per_body,
                    u64::from(s.count) * s.per_body,
                )
            })
            .collect()
    }
}

/// How many ordinary blows of `hit` clear the declared stacks of `wave`. Per
/// body, not per pooled health: a blow that kills spends its excess on nobody,
/// so pooling the stack's health first undercounts.
pub fn time_to_kill(wave: &Wave, hit: f64, items: &ItemCombatRegistry) -> EncounterTtk {
    let mut stacks = Vec::new();
    let mut swings = 0u64;
    for mob in &wave.mobs {
        let Some(max_health) = mob.attributes.and_then(|a| a.max_health) else {
            continue;
        };
        let defence = worn_defence(mob, items);
        // Multiplier 0 was already refused as DW0470.
        let (resistance, _) = mob_damage_multiplier(mob);
        let landed = landed_blow(hit, defence, resistance);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let per_body = if landed > 0.0 {
            (max_health / landed).ceil() as u64
        } else {
            u64::MAX
        };
        swings = swings.saturating_add(u64::from(mob.count.base()).saturating_mul(per_body));
        stacks.push(StackTtk {
            entity: mob.entity.clone(),
            count: mob.count.base(),
            max_health,
            defence,
            resistance,
            landed,
            per_body,
        });
    }
    EncounterTtk { stacks, swings }
}

/// The full winnability pass. Errors abort the build (exit 3); warnings ride
/// along on a successful one.
///
/// `placements` is the per-wave seated spawn cells `plan_wave_spawns` already
/// proved standable (`DW0312`) — the exact cells the datapack will summon on.
pub fn check_winnability(
    plan: &Plan,
    world: &World,
    placements: &BTreeMap<String, Vec<[i32; 3]>>,
) -> Result<Vec<Diagnostic>, Failure> {
    let c = plan.campaign;
    let items = ItemCombatRegistry::v1_21_11();
    let types = DamageTypeRegistry::v1_21_11();
    let difficulty = effective_difficulty(c);
    let mandatory = mandatory_waves(plan);
    let mut warnings = Vec::new();

    // ---- DW0470: every required hostile can be hurt at all -----------------
    let undamageable = undamageable_hostiles(&c.quests.content.waves, &mandatory);
    if !undamageable.is_empty() {
        return Err(Failure {
            code: DW_UNDAMAGEABLE,
            message: format!(
                "a hostile the party is REQUIRED to kill can never be damaged, so its `kill` \
                 objective can never complete and the delve soft-locks:\n{}\n\nResistance \
                 reduces incoming damage by 20% per level, so amplifier {RESISTANCE_IMMUNE_AMPLIFIER} \
                 (level {}) is total immunity to everything outside \
                 `#minecraft:bypasses_resistance` — nothing in a player's kit can reach it. Fix: \
                 lower the amplifier to at most {} (level {}), which is 80% reduction and still an \
                 extremely tanky elite, or drop the effect and put the durability in \
                 `attributes.max_health` instead, where it is a number the winnability arithmetic \
                 can bound. Do NOT delete the `kill` objective to silence this — an unkillable mob \
                 standing in the room is still an unkillable mob.",
                undamageable.join("\n"),
                RESISTANCE_IMMUNE_AMPLIFIER + 1,
                RESISTANCE_IMMUNE_AMPLIFIER - 1,
                RESISTANCE_IMMUNE_AMPLIFIER
            ),
        });
    }

    // ---- DW0471: every required hostile can be reached ---------------------
    let seated = seated_hostiles(&c.quests.content.waves, &mandatory, placements);
    let unreachable = unreachable_hostiles(world, &seated);
    if !unreachable.is_empty() {
        return Err(Failure {
            code: DW_UNREACHABLE,
            message: format!(
                "a hostile the party is REQUIRED to kill has nowhere to be fought from — its \
                 body is walled in, so no player can stand within reach of it and the `kill` \
                 objective can never complete:\n{}\n\nThe check is deliberately local: it asks \
                 only whether ANY cell adjacent to the body's own footprint is standable, so a \
                 room merely shut behind a gate or a shortcut is untouched (that is \
                 `check_critical_path`'s question, not this one). Fix: move the wave `anchor` \
                 into open floor, or carve the pocket the mobs are seated in. Do NOT widen the \
                 wave's spawn search to hide it — the mobs would simply be seated somewhere the \
                 author never staged.",
                unreachable.join("\n")
            ),
        });
    }

    // ---- DW0472 / DW0475: time to kill -------------------------------------
    let best = best_melee_hit(c, &items);
    let mut unproven: Vec<String> = Vec::new();
    let encounters = encounters(plan);
    for enc in &encounters {
        let Some(wave) = plan::wave_of(c, &enc.wave_id) else {
            continue;
        };
        let undeclared: Vec<&WaveMob> = wave
            .mobs
            .iter()
            .filter(|m| m.attributes.and_then(|a| a.max_health).is_none())
            .collect();
        match &best {
            Some((hit, class, item)) => {
                let t = time_to_kill(wave, *hit, &items);
                if t.swings > u64::from(TTK_BUDGET_HITS) {
                    let sps = swings_per_second(item, &items);
                    #[allow(clippy::cast_precision_loss)]
                    let seconds = t.swings as f64 / sps;
                    return Err(Failure {
                        code: DW_TTK_OVER_BUDGET,
                        message: format!(
                            "encounter {} ({}) outlasts the best kit the party can field:\n\n  \
                             best ordinary blow     {hit} = {PLAYER_BASE_ATTACK_DAMAGE} (the \
                             player's base attack damage) + {} ({item}'s `attack_damage`, \
                             from {class})\n{}\n  swings needed          {} in all\n  \
                             budget                 {TTK_BUDGET_HITS} swings\n  \
                             indicative duration    {} / {sps:.2} swings-per-second \
                             = {seconds:.0}s of uninterrupted attacking, by ONE player\n\n\
                             A swing is the ordinary blow — fully charged, not critical, not a \
                             sweep — landed through the pinned game's own arithmetic: armour \
                             first (`1 - clamp(a - hit/(2 + t/4), a/5, 20)/25` of the blow is \
                             kept), then resistance (20% per level), then `minecraft:protection` \
                             on worn pieces (`1 - min(p, 20)/25`); each body takes \
                             ceil(max_health / landed) swings. Difficulty does not enter: the \
                             game scales only damage a player takes. The armour counted is the \
                             declared pieces' alone — a species' base armour is in no published \
                             data — so the real fight takes at least this many swings. The gate \
                             counts SWINGS, not seconds, because the blow is Mojang's own data \
                             while timing depends on charge discipline the compiler cannot \
                             model; the duration line is context only. Fix: lower \
                             `attributes.max_health`, cut the stack `count`, lighten the armour, \
                             or put a stronger weapon in a kit. Do NOT raise the budget: \
                             {TTK_BUDGET_HITS} swings is already far past any fight a human \
                             would sit through, so crossing it means the numbers are wrong, not \
                             that the fight is hard.",
                            enc.wave_id,
                            enc.objective_id,
                            hit - PLAYER_BASE_ATTACK_DAMAGE,
                            t.lines().join("\n"),
                            t.swings,
                            t.swings,
                        ),
                    });
                }
            }
            None => unproven.push(format!(
                "  {}: no class kit carries an item with an `attack_damage` attribute, so the \
                 party's damage output is unknown (a bow's damage is projectile code and \
                 appears in no vanilla data — absence is not zero)",
                enc.wave_id
            )),
        }
        if !undeclared.is_empty() && best.is_some() {
            let names: Vec<String> = undeclared
                .iter()
                .map(|m| format!("{} x{}", m.entity, m.count.base()))
                .collect();
            unproven.push(format!(
                "  {}: {} declare no `attributes.max_health`",
                enc.wave_id,
                names.join(", ")
            ));
        }
    }
    if !unproven.is_empty() {
        warnings.push(Diagnostic::new(
            DW_TTK_UNPROVEN,
            "quests",
            "/content/waves",
            format!(
                "the time-to-kill bound could not be computed for every mandatory encounter, so \
                 those fights ship with the structural proofs only (damageable, reachable, \
                 wired) and no arithmetic:\n{}\n\nThis is a statement about vanilla data, not \
                 about the content: Mojang publishes no per-entity default attributes, so a \
                 mob's base health is genuinely unknown at build time and the compiler refuses \
                 to invent a health table. Declare `attributes.max_health` on the stack to opt \
                 the encounter into the numeric bound (`DW0472`). Warning tier on purpose — an \
                 encounter left on vanilla stats is legitimate, the author just has to see that \
                 nothing arithmetic was proven about it.",
                unproven.join("\n")
            ),
        ));
    }

    // ---- DW0473: no unavoidable one-shot on the critical path --------------
    let mut lethal: Vec<String> = Vec::new();
    for (quest_index, quest) in c.quests.content.quests.iter().enumerate() {
        let mut bundles: Vec<(String, &Vec<QuestEffect>)> = vec![(
            format!("/content/quests/{quest_index}/on_complete"),
            &quest.on_complete,
        )];
        for (objective, effects) in &quest.on_objective_complete {
            bundles.push((
                format!(
                    "/content/quests/{quest_index}/on_objective_complete/{}",
                    objective.as_str()
                ),
                effects,
            ));
        }
        for (path, effects) in bundles {
            let mut found = Vec::new();
            collect_unconditional_damage(effects, &path, &mut found);
            for (where_, amount, damage_type) in found {
                let Some((landed, arithmetic)) =
                    incoming_damage(amount, &damage_type, difficulty, &types)
                else {
                    continue;
                };
                if landed < PLAYER_MAX_HEALTH {
                    continue;
                }
                lethal.push(format!(
                    "  {where_}: {arithmetic} >= {PLAYER_MAX_HEALTH} max HP"
                ));
            }
        }
    }
    if !lethal.is_empty() {
        return Err(Failure {
            code: DW_UNAVOIDABLE_LETHAL,
            message: format!(
                "an UNAVOIDABLE scripted hit on the critical path kills a full-health player \
                 outright:\n{}\n\nThese fire from a quest's own effect bundle — the party \
                 completes an objective and the damage lands, with nothing to dodge and no \
                 decision to make — so a one-shot here is not difficulty, it is a scripted \
                 death. spec-0023 allows one-shots that a player can AVOID; the telegraph and \
                 saturation rules of spec-0016/0022 govern those, and trap payloads, stealth \
                 `on_caught` bundles and dialogue-option effects are all deliberately outside \
                 this check for exactly that reason. Fix: lower the `amount` below \
                 {PLAYER_MAX_HEALTH}, or move the consequence onto a beat the party can play \
                 around (a trap with a telegraph, a caught-in-stealth reaction). Note the \
                 arithmetic above states the damage type's own scaling rule — do NOT assume the \
                 Easy halving applies: `damage` emits `/damage` with no attacker, so \
                 only a `scaling=\"always\"` type is ever scaled.",
                lethal.join("\n")
            ),
        });
    }

    Ok(warnings)
}

/// Walk an effect bundle for `damage` hits the party cannot dodge.
///
/// Descends `sequence` steps (a timeline is still the same unconditional
/// bundle), and deliberately stops at every reaction list — `on_respawn`,
/// `on_caught`, `on_arrive` — because those fire in response to something a
/// player did or failed to do, which is precisely the avoidable case spec-0023
/// leaves to the telegraph rules. A `within` zone likewise makes the hit
/// positional, so it is skipped: standing elsewhere is the counterplay.
fn collect_unconditional_damage(
    effects: &[QuestEffect],
    path: &str,
    out: &mut Vec<(String, u32, String)>,
) {
    for (i, e) in effects.iter().enumerate() {
        match &e.verb {
            Verb::Damage {
                amount,
                damage_type,
                ..
            } => {
                if e.within.is_some() {
                    continue;
                }
                let id = damage_type
                    .map(|k| k.id().to_string())
                    .unwrap_or_else(|| "minecraft:generic".to_string());
                out.push((format!("{path}/{i}"), *amount, id));
            }
            Verb::Sequence { steps } => {
                for (j, step) in steps.iter().enumerate() {
                    collect_unconditional_damage(
                        &step.effects,
                        &format!("{path}/{i}/steps/{j}/effects"),
                        out,
                    );
                }
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------
// When to stop swinging at one body (the per-encounter half)
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Who is not a fight (the cast half of the targeting policy)
// ---------------------------------------------------------------------------

/// Strip the namespace off an entity id, giving the name a client reports.
///
/// The validation bot classifies a body by `entity.name` — `"villager"`,
/// `"mannequin"` — because that is the only identity mineflayer exposes on
/// 1.21.11 (entity `Tags` are not readable from the client). So every entity id
/// this module hands the harness is stated in that vocabulary, once, here.
fn client_name(entity: &str) -> &str {
    entity.rsplit(':').next().unwrap_or(entity)
}

/// The delve's cast statement: which entity kinds are never a combat target.
///
/// # Why the compiler owns this
///
/// The bot cannot read entity tags, so it decides what to swing at by SHAPE, and
/// a shape test cannot tell a quest-giver from a zombie when the quest-giver *is*
/// a zombie. The harness used to carry the answer as a literal set containing
/// `mannequin` and `villager` — which is not a fact about Minecraft, it is a fact
/// about what THIS compiler summons an NPC as, written down in the one place that
/// cannot know it. An author who gives an NPC `base_entity: minecraft:zombie` gets
/// a quest-giver the bot beats to death, and nothing anywhere would have said so.
///
/// Every NPC body the compiler emits is `Invulnerable:1b` — both the skinned
/// `minecraft:mannequin` branch and the plain `base_entity` branch — so an NPC is
/// never a fight, whatever it is wearing. That is the whole rule.
///
/// # The collision, and why it is stated rather than resolved
///
/// A kind can be an NPC body *and* a body the party fights: an NPC villager in a
/// campaign whose wave is villagers. Excluding the kind would make the wave
/// unkillable; not excluding it leaves the NPC attackable. The compiler resolves
/// it in the only direction that cannot soft-lock a delve — the fightable kind
/// wins — and says so in [`NonCombatants::ambiguous`], so the run report names
/// the NPCs the bot may swing at instead of the harness silently deciding.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NonCombatants {
    /// Entity kinds (client vocabulary) no body of which is ever a fight.
    pub kinds: Vec<String>,
    /// Kinds that are an NPC body *and* a fightable body — excluded from
    /// [`Self::kinds`] with the reason.
    pub ambiguous: Vec<(String, String)>,
    /// How many NPC bodies were examined — the binding count.
    pub examined: usize,
}

/// `non_combatants`'s reason when `examined == 0`: the campaign has no NPCs at
/// all, so there is no body the bot must be told to leave alone.
const NON_COMBATANTS_UNBOUND_REASON: &str = "this campaign stages no NPC, so no body in it is \
    exempt from combat by cast. Stated explicitly so an empty `kinds` list is never read as \
    \"the compiler forgot\": every mob-shaped body in this delve is either a wave mob, an \
    actor, or vanilla furniture the bot classifies by shape.";

/// Census the cast: what the bot must never swing at, and what it may.
///
/// Deterministic: both lists are built through a `BTreeSet`, never insertion
/// order.
pub fn non_combatants(c: &Campaign) -> NonCombatants {
    // Every kind the party is meant to be able to fight. An actor's `entity` is
    // here whether or not the puppet is currently `Invulnerable`: unleashing
    // replaces the puppet with a real-AI twin summoned as that same entity and
    // carrying no `Invulnerable` flag, so the kind is fightable and only the
    // moment differs.
    let mut fightable: BTreeSet<&str> = BTreeSet::new();
    for w in &c.quests.content.waves {
        for m in &w.mobs {
            fightable.insert(client_name(&m.entity));
        }
    }
    for a in &c.quests.content.actors {
        fightable.insert(client_name(&a.entity));
    }

    let mut kinds: BTreeSet<&str> = BTreeSet::new();
    let mut ambiguous: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut examined = 0usize;
    for npc in &c.npcs.content.npcs {
        examined += 1;
        // The skinned branch re-dresses the NPC as a `minecraft:mannequin`; the
        // plain branch summons `base_entity`. One rule, both branches, and it is
        // the emitter's rule (`emit::npc_body_commands`), not a second opinion.
        let body = if npc.skin.is_some() {
            "mannequin"
        } else {
            client_name(&npc.base_entity)
        };
        if fightable.contains(body) {
            ambiguous.entry(body).or_default().insert(npc.id.as_str());
        } else {
            kinds.insert(body);
        }
    }

    NonCombatants {
        kinds: kinds.into_iter().map(str::to_string).collect(),
        ambiguous: ambiguous
            .into_iter()
            .map(|(kind, npcs)| {
                let who = npcs.iter().copied().collect::<Vec<_>>().join(", ");
                (
                    kind.to_string(),
                    format!(
                        "{kind} is also a wave mob or an actor in this campaign, so it cannot be \
                         excluded from targeting without making that fight unwinnable. The bot \
                         may therefore swing at {who} — {}",
                        ambiguity_remedy(kind, fightable.contains("mannequin"))
                    ),
                )
            })
            .collect(),
        examined,
    }
}

/// The moves actually open to an author whose NPC body collides with `kind` —
/// the second half of the remedy sentence in [`non_combatants`].
///
/// **A gate that names a remedy owes a check that the remedy is reachable**
/// (CLAUDE.md, *Pairs*). Both NPC-side moves are inert once the colliding kind is
/// `mannequin`: an NPC whose body is a mannequin got there by declaring a `skin`,
/// so "give it a `skin`" is advice it has already taken, and its `base_entity` is
/// not the body it wears, so moving that changes nothing either. The only move
/// left is on the other side of the collision — and saying so is the difference
/// between a report an author can act on and one that sends them in a circle.
/// This is the shape the owner's standing rule walks straight into: move every
/// character onto `minecraft:mannequin` and every skinned NPC falls out of the
/// do-not-attack list at once.
///
/// The narrower question this does **not** answer is how the harness should
/// identify its targets when every body in a delve is one kind. `client_name` is
/// the whole channel the bot has (entity tags are not readable from the client),
/// so a census by kind cannot separate two mannequins however it is quantified.
/// That belongs to the body-classification channel, not to this census.
fn ambiguity_remedy(kind: &str, mannequin_is_fightable: bool) -> String {
    if kind == "mannequin" {
        return "every NPC listed already wears a `skin`, which is what embodies it as a \
                `minecraft:mannequin`, so no change to the NPC can move it off this kind — \
                the move is on the other side of the collision: take the wave mob or actor \
                that declares `minecraft:mannequin` onto an entity the cast does not wear."
            .to_string();
    }
    if mannequin_is_fightable {
        // The skin move would carry the body from one collision straight into
        // another, so it is not offered: this campaign fights mannequins too.
        return format!(
            "move the NPC onto a `base_entity` nothing fights. A `skin` is NOT a way out \
             here — this campaign also fights `minecraft:mannequin`, so embodying the NPC \
             as one would trade the collision on `{kind}` for the same collision on \
             `mannequin`."
        );
    }
    format!(
        "move the NPC onto a `base_entity` nothing fights, or give it a `skin` (which \
         embodies it as a `minecraft:mannequin`, a kind nothing in this campaign fights). \
         Either move takes its body off `{kind}`."
    )
}

/// The `non_combatants` block of `critical-path.json`.
pub fn non_combatants_json(c: &Campaign) -> Value {
    let nc = non_combatants(c);
    let mut o = json!({
        "kinds": nc.kinds,
        "ambiguous": nc.ambiguous.iter()
            .map(|(kind, why)| json!({ "kind": kind, "why": why }))
            .collect::<Vec<_>>(),
        // playtest-methodology.md rule 1: the binding count, stated in the
        // artifact, so a reader never has to notice an empty list to learn this
        // census matched nothing.
        "examined": nc.examined,
        "unbound": nc.examined == 0,
    });
    if nc.examined == 0 {
        o["reason"] = json!(NON_COMBATANTS_UNBOUND_REASON);
    }
    o
}

/// **The bodies whose death the campaign reads as story** — the
/// `story_bodies` block of `critical-path.json` (format 14).
///
/// A body is one when its death writes something the story reads: a wave's
/// or an actor's `on_kill`, a census that counts it (by its tag or by its
/// kind: a body killed is a body that never walks into the box), and every
/// actor, the cast the campaign places by name — except an actor some line
/// unleashes that does not declare `outrun`: that body is a fight the player
/// wins (spec-0132 §5.1), story only through its `on_kill` or a census. No
/// act of the harness — a staged removal, a staged clear outside the path's
/// own `kill` of the wave, a defence while a step waits — may kill or harm
/// one: the harness
/// would be choosing a story outcome the path does not perform. The path's
/// own `kill` step of a wave is its act, and the harness performs it.
///
/// Each row is a selector the harness asks the server about a body with
/// (`select`, the terms the census itself counts by,
/// `emit::census::census_terms`), what it stands for (`of`), every read
/// that makes it story (`reads`), and the waves whose bodies it can match
/// (`waves`, so a re-seated wave is judged by the same statement). Rows are
/// keyed by selector, in selector order (ADR-0006). `examined` is the
/// binding count: the waves, actors and censuses the statement was asked of.
pub fn story_bodies_json(plan: &Plan) -> Value {
    use delvewright_dsl::CensusOf;
    let c = plan.campaign;
    let content = &c.quests.content;
    // select -> (of, reads, waves)
    let mut rows: BTreeMap<String, (String, Vec<String>, BTreeSet<String>)> = BTreeMap::new();
    let mut add = |select: String, of: &str, read: String, waves: &[&str]| {
        let row = rows
            .entry(select)
            .or_insert_with(|| (of.to_string(), Vec::new(), BTreeSet::new()));
        if !row.1.contains(&read) {
            row.1.push(read);
        }
        row.2.extend(waves.iter().map(|w| w.to_string()));
    };
    for w in &content.waves {
        if w.on_kill.is_some() {
            add(
                format!("tag={}", plan::wave_tag(w.id.as_str())),
                w.id.as_str(),
                "its `on_kill`".to_string(),
                &[w.id.as_str()],
            );
        }
    }
    // spec-0132 §5.1: an actor the campaign looses with a mind of its own and
    // does not declare `outrun` is a fight the player wins, and the ladder
    // removes it when it lands a blow. Its death is story only through what
    // reads it — its `on_kill`, a census — never through being cast: left
    // standing, it hunts the bot for the rest of the run, and every leg after
    // its arrival is walked beside a body the path never fights.
    let unleashed = delvewright_dsl::unleashed_actors(c);
    for a in &content.actors {
        let of = CensusOf::Actor(a.id.clone());
        let Some(select) = crate::compiler::emit::census::census_terms(plan, &of) else {
            continue;
        };
        if a.outrun || !unleashed.contains(a.id.as_str()) {
            add(
                select.clone(),
                a.id.as_str(),
                "an actor: a member of the cast the campaign places by name".to_string(),
                &[],
            );
        }
        if a.on_kill.is_some() {
            add(select, a.id.as_str(), "its `on_kill`".to_string(), &[]);
        }
    }
    let mut censuses = 0usize;
    for s in &content.state {
        let Some(k) = &s.counts else { continue };
        censuses += 1;
        if k.of.counts_the_party() {
            continue;
        }
        let Some(select) = crate::compiler::emit::census::census_terms(plan, &k.of) else {
            continue;
        };
        let of = match &k.of {
            CensusOf::Wave(w) => w.as_str().to_string(),
            CensusOf::Actor(a) => a.as_str().to_string(),
            CensusOf::Npc(n) => n.as_str().to_string(),
            CensusOf::Kind(kind) => kind.clone(),
            CensusOf::Riders(v) => v.as_str().to_string(),
        };
        let waves: Vec<&str> = content
            .waves
            .iter()
            .filter(|w| k.of.may_count_wave(w))
            .map(|w| w.id.as_str())
            .collect();
        add(
            select,
            &of,
            format!("`{}` counts it", s.id.as_str()),
            &waves,
        );
    }
    let bodies: Vec<Value> = rows
        .into_iter()
        .map(|(select, (of, reads, waves))| {
            json!({ "select": select, "of": of, "reads": reads, "waves": waves })
        })
        .collect();
    json!({
        "bodies": bodies,
        "examined": content.waves.len() + content.actors.len() + censuses,
    })
}

/// The validation-only combat plan the bot ladder reads (spec-0023 §1/§3/§4).
///
/// Lives under `validation/` like the waypoint export — excluded from the
/// shipped delve image, so declaring an encounter tier or running the die-retry
/// stage can never change a shipped byte. Emitted when the campaign has a
/// mandatory encounter, a tier-declaring actor **or** an untiered hostile actor,
/// so a combat-free delve's output is unchanged entirely — and a delve whose
/// only fight is an unbilled actor still ships the ledger that says so.
///
/// Three arrays, deliberately separate:
///
/// * `encounters` — the mandatory wave fights, unchanged in shape. These are the
///   ones the die-retry stage runs; nothing else may be poured into this array,
///   because "there is a checkpoint a death here returns to" is a property only
///   a critical-path `kill` step has.
/// * `actors` — the tier-declaring stage-5 actors, with the anchor to walk to,
///   the tag the body wears, the beats that stage and unleash them, and the
///   attributes of the body that fights.
/// * `floor_gate` — the ledger: every encounter billed `elite`/`boss` **plus
///   every untiered hostile actor**, split into what the gate covers
///   and what it cannot, each uncovered entry naming its reason. An untiered
///   hostile carries `tier: null` and lands in `not_covered`, because a fight
///   nothing bills is a fight nothing assessed. This exists so an empty findings
///   list can never be read as a pass over encounters that were never fought.
///
/// # Binding counts (playtest-methodology.md rule 1)
///
/// A ledger that MATCHED zero objects and a ledger that matched several and
/// found them all fine are indistinguishable to a reader who is not counting —
/// the island shipped exactly that silence for nineteen rounds, on
/// `floor_gate.covered`/`not_covered` **and** `actors[]` all empty at once,
/// before round 20 declared the campaign's first actor `tier`. This is
/// reporting, not diagnosis: an empty ledger is often the honest answer (an
/// all-`ordinary` delve binds nothing, on purpose), so nothing here fails the
/// build or mints a new DW code. What it does is say the binding count OUT
/// LOUD, additively, on both surfaces that can go quietly empty:
///
/// * `floor_gate.examined` / `.unbound` / `.reason` — `examined` is
///   `covered.len() + not_covered.len()`; `unbound` is `examined == 0`, with a
///   `reason` present exactly then. Note this can be `unbound` even when
///   `actors[]` is not: an actor declared `tier: "ordinary"` populates
///   `actors[]` (any declared tier does) but never the floor ledger (only
///   `elite`/`boss` carries a floor expectation), so an all-`ordinary` campaign
///   is `actors[].examined > 0` and `floor_gate.unbound` at once — two
///   different questions, two different counts.
/// * a sibling `actors_gate` (`examined`/`unbound`/`reason`) states the same
///   for `actors[]` itself: how many actors this build's tier machinery even
///   tracked. `actors[]` holds every TIER-DECLARING actor, whether the floor
///   gate covers it or not — an untiered hostile actor never appears here (it
///   is `floor_gate.not_covered` only), so `actors_gate.unbound`
///   does not by itself mean "no hostile actor in this campaign"; the reason
///   text says so and points at `floor_gate.not_covered`.
pub fn combat_plan_json(
    plan: &Plan,
    encounters: &[Encounter],
    run_backs: &[RunBack],
    layout: &crate::compiler::plan::ExportedLayout,
) -> Value {
    let difficulty = effective_difficulty(plan.campaign);
    let items = ItemCombatRegistry::v1_21_11();
    let entries: Vec<Value> = encounters
        .iter()
        .map(|e| {
            let mut o = json!({
                "wave": e.wave_id,
                "objective": e.objective_id,
                // EXPORTED coordinates — the index this encounter's `kill` step
                // has in `critical-path.json`, rest splices included. The plan
                // is a harness document, and every harness document speaks one
                // coordinate system.
                "step": layout.step(e.step),
                "tier": e.tier.token(),
                "pos": [e.pos[0], e.pos[1], e.pos[2]],
                "count": e.count,
                "respawns_on_rest": e.respawns_on_rest,
                // The tag-census probe surface for this wave. The
                // harness calls what the plan NAMES — `safe_local` is a compiler
                // naming rule, and a harness that re-derived it would be exactly
                // the downstream folklore CLAUDE.md forbids.
                "census": {
                    "census": format!("{ns}:wave_census_{safe}", ns = plan.namespace,
                                      safe = crate::compiler::plan::safe_local(&e.wave_id)),
                    "brand": format!("{ns}:wave_brand_{safe}", ns = plan.namespace,
                                     safe = crate::compiler::plan::safe_local(&e.wave_id)),
                    "unbrand": format!("{ns}:wave_unbrand_{safe}", ns = plan.namespace,
                                       safe = crate::compiler::plan::safe_local(&e.wave_id)),
                },
            });
            // What the wave DECLARES, phrased as questions the live bodies can be
            // asked, plus the staged removal that follows the reading. Absent
            // only when the wave itself cannot be resolved, which the harness
            // reports rather than skipping.
            if let Some(w) = plan::wave_of(plan.campaign, &e.wave_id) {
                let m = crate::compiler::muster::muster(
                    w,
                    &|mob| {
                        crate::compiler::emit::wave_equipment_slots(
                            &mob.entity,
                            mob.equipment.as_ref(),
                        )
                        .into_iter()
                        .map(|(slot, item, _)| (slot, item.to_string()))
                        .collect()
                    },
                    &items,
                    &crate::compiler::emit::snbt_component,
                );
                o["muster"] = crate::compiler::muster::to_json(&plan.namespace, &m);
            }
            // The seat the respawn puts the party on — what the die-retry
            // stage asserts it lands at — not the rest object.
            if let Some(cp) = e.checkpoint.and_then(|i| plan.checkpoints.get(i)) {
                let seat = plan.seat(cp);
                o["checkpoint"] = json!([seat[0], seat[1], seat[2]]);
            }
            o
        })
        .collect();
    json!({
        "version": plan.campaign.world.dsl_version,
        "campaign_id": plan.namespace,
        "difficulty": difficulty.token(),
        // The binding count for the whole spec-0023 pass: how many fights the
        // winnability proofs had to reason about, of BOTH shapes. `encounters`
        // below is the wave half only, and reading it as "how much combat is in
        // this delve" is what let a five-hostile campaign look combat-free.
        "fights": mandatory_fights(plan).to_json(),
        "encounters": entries,
        // Re-seated fights the path walks past again after a rest (spec-0016
        // §1): each is an encounter the ladder reads and clears again before the
        // leg it names. Always present — an empty list is a measurement.
        "run_backs": run_backs_json(run_backs),
    })
}

/// Per step of `steps`, for a `kill`: the latest tick, counted from the
/// completion of a step before it, at which a bundle that completion fires
/// seats the step's wave (`spawn-wave`, dated along its own timeline as
/// [`crate::compiler::hold`] dates a cutscene: a `sequence` step's effects
/// play `at_ticks` after it, at any depth). `None` for every other step, and
/// for a kill whose wave no earlier completion seats later than at once —
/// one seated at the world's load, by an approach trigger the walk passes,
/// or in the same tick as the completion that fires it.
///
/// The bound is read from the completion, and a step opens at or after the
/// completion before it, so the wave stands at the latest this many ticks
/// after the kill step opens. Gates (`when`, `requires_flags`) are not read:
/// an over-statement is a longer ceiling on a wait the harness ends as soon
/// as the wave stands, never a reading taken before it does. A spawn inside a
/// list that fires on an arrival, a rest, a death or a capture is dated by no
/// tick count and contributes nothing. Aligned 1:1 with `steps`.
pub fn seat_ticks(c: &Campaign, steps: &[Step]) -> Vec<Option<u32>> {
    fn dates(list: &[QuestEffect], wave: &str, t0: u32, best: &mut u32) {
        for e in list {
            if let Verb::SpawnWave { wave: w } = &e.verb
                && w.as_str() == wave
            {
                *best = (*best).max(t0);
            }
            for (n, inner) in crate::compiler::hold::nested(e) {
                if let crate::compiler::hold::Nesting::Timeline(at) = n {
                    dates(inner, wave, t0.saturating_add(at), best);
                }
            }
        }
    }
    steps
        .iter()
        .enumerate()
        .map(|(k, s)| {
            let Step::Kill { wave_id, .. } = s else {
                return None;
            };
            let mut best = 0u32;
            for before in &steps[..k] {
                for b in crate::compiler::hold::completion_bundles(c, before) {
                    dates(b, wave_id, 0, &mut best);
                }
            }
            (best > 0).then_some(best)
        })
        .collect()
}

/// **What a fight's own bodies may fire while the party is away from it**:
/// of `unattended` ([`crate::compiler::plan::PathFiring::unattended`] at the
/// fight's step), the triggers whose census may count a body `wave` seats
/// ([`delvewright_dsl::CensusOf::may_count_wave`]), in `unattended`'s order. A
/// death takes the party off the fight and leaves those bodies free; where
/// this is not empty, the die-retry trial holds still every body of the
/// [`story_bodies_json`] rows whose `waves` name `wave` — every census of these
/// triggers among them.
pub fn fight_may_fire(c: &Campaign, wave: &str, unattended: &BTreeSet<String>) -> Vec<String> {
    let content = &c.quests.content;
    let Some(w) = content.waves.iter().find(|w| w.id.as_str() == wave) else {
        return Vec::new();
    };
    unattended
        .iter()
        .filter(|id| {
            content
                .triggers
                .iter()
                .find(|t| t.id.as_str() == id.as_str())
                .is_some_and(|t| {
                    crate::compiler::condition::trigger_censuses(c, t)
                        .iter()
                        .any(|(_, k)| k.of.may_count_wave(w))
                })
        })
        .cloned()
        .collect()
}

/// The checkpoint that governs a death at step `i`: of `(fire_step, index)`
/// rows in any order, the one fired latest strictly before `i` (the later row
/// of two fired at one step).
fn governing_checkpoint(rows: impl Iterator<Item = (usize, usize)>, i: usize) -> Option<usize> {
    rows.filter(|(fire, _)| *fire < i)
        .max_by_key(|(fire, _)| *fire)
        .map(|(_, index)| index)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The governing checkpoint is the latest fired before the step, wherever
    /// the document writes it: the fire steps a campaign whose last-written
    /// quest is walked second lists (the gallery's: 12, 26, 28, 39, 13, 1, 1).
    #[test]
    fn the_governing_checkpoint_is_the_latest_fired_not_the_last_written() {
        let rows = [12, 26, 28, 39, 13, 1, 1];
        let at = |i| governing_checkpoint(rows.iter().copied().zip(0..), i);
        assert_eq!(at(19), Some(4), "the checkpoint fired at 13");
        assert_eq!(
            at(13),
            Some(0),
            "a checkpoint fired by the step itself does not govern"
        );
        assert_eq!(at(30), Some(2));
        assert_eq!(at(2), Some(6), "of two fired at one step, the later row");
        assert_eq!(at(1), None);
    }

    #[test]
    fn easy_does_not_halve_a_scripted_generic_hit() {
        // The trap this module exists to avoid: `minecraft:generic` is
        // `when_caused_by_living_non_player`, and `/damage` has no attacker.
        let types = DamageTypeRegistry::v1_21_11();
        let (landed, why) =
            incoming_damage(40, "minecraft:generic", WorldDifficulty::Easy, &types).unwrap();
        assert_eq!(landed, 40.0);
        assert!(why.contains("UNSCALED"), "{why}");
    }

    #[test]
    fn the_difficulty_formula_is_the_documented_one() {
        // min(20/2 + 1, 20) = 11 on easy; 20 * 3/2 = 30 on hard.
        assert_eq!(difficulty_scaled(20.0, WorldDifficulty::Easy), 11.0);
        assert_eq!(difficulty_scaled(20.0, WorldDifficulty::Normal), 20.0);
        assert_eq!(difficulty_scaled(20.0, WorldDifficulty::Hard), 30.0);
    }

    #[test]
    fn no_damage_players_type_is_both_scaled_and_adjudicated() {
        // A finding worth pinning: of the nine types the DSL exposes, the ONE
        // whose `scaling` is "always" (`explosion`) is also the one armour
        // reduces — so difficulty never moves a number this check adjudicates.
        // Whichever way that pair changes at a future MC pin, this test says so.
        let types = DamageTypeRegistry::v1_21_11();
        for kind in [
            "minecraft:generic",
            "minecraft:magic",
            "minecraft:wither",
            "minecraft:on_fire",
            "minecraft:drown",
            "minecraft:freeze",
            "minecraft:fall",
            "minecraft:lightning_bolt",
            "minecraft:explosion",
        ] {
            let facts = types
                .get(kind)
                .expect("the DSL's curated types are vanilla");
            assert!(
                !(facts.bypasses_armor && facts.scales_without_attacker()),
                "{kind} is now both adjudicated and difficulty-scaled — DW0473's \
                 arithmetic must start applying the multiplier"
            );
        }
        assert!(
            incoming_damage(20, "minecraft:explosion", WorldDifficulty::Easy, &types).is_none()
        );
    }

    #[test]
    fn an_armour_respecting_type_is_not_adjudicated() {
        let types = DamageTypeRegistry::v1_21_11();
        // `lightning_bolt` respects armour; what lands depends on the worn kit,
        // which a slotless kit list does not state.
        assert!(
            incoming_damage(
                100,
                "minecraft:lightning_bolt",
                WorldDifficulty::Normal,
                &types
            )
            .is_none()
        );
    }

    #[test]
    fn resistance_five_is_total_immunity() {
        let mob = WaveMob {
            entity: "minecraft:zombie".to_string(),
            count: 1.into(),
            name: None,
            attributes: None,
            effects: vec![delvewright_dsl::MobEffect {
                effect: "minecraft:resistance".to_string(),
                amplifier: RESISTANCE_IMMUNE_AMPLIFIER,
            }],
            equipment: None,
            drops: Vec::new(),
            mount: None,
            variant: None,
        };
        let (multiplier, source) = mob_damage_multiplier(&mob);
        assert_eq!(multiplier, 0.0);
        assert_eq!(source.unwrap().1, RESISTANCE_IMMUNE_AMPLIFIER);
    }

    #[test]
    fn resistance_four_still_lets_damage_through() {
        let mob = WaveMob {
            entity: "minecraft:zombie".to_string(),
            count: 1.into(),
            name: None,
            attributes: None,
            effects: vec![delvewright_dsl::MobEffect {
                effect: "minecraft:resistance".to_string(),
                amplifier: RESISTANCE_IMMUNE_AMPLIFIER - 1,
            }],
            equipment: None,
            drops: Vec::new(),
            mount: None,
            variant: None,
        };
        let (multiplier, _) = mob_damage_multiplier(&mob);
        assert!((multiplier - 0.2).abs() < 1e-9, "{multiplier}");
    }

    /// An occupancy view holding nothing but the given solid cells.
    fn occ(solid: BTreeSet<[i32; 3]>) -> crate::compiler::assembled::Occupancy {
        crate::compiler::assembled::Occupancy {
            standing: Default::default(),
            solid: solid.into(),
            tall: (BTreeSet::new()).into(),
            use_gates: (BTreeSet::new()).into(),
            flooded: (BTreeSet::new()).into(),
            partial: (BTreeMap::new()).into(),
            waterloggable: (BTreeSet::new()).into(),
            lava: (BTreeSet::new()).into(),
            climb: BTreeMap::new(),
            unheld_climb: BTreeMap::new(),
            material: Default::default(),
            footprints: Default::default(),
            tipping: Default::default(),
            leaves: Default::default(),
            hiding: Default::default(),
            hurting: Default::default(),
            rails: Default::default(),
        }
    }

    /// A wave with one mob of `entity`, for the pure-rule tests.
    fn wave(
        id: &str,
        entity: &str,
        effects: Vec<delvewright_dsl::MobEffect>,
    ) -> delvewright_dsl::Wave {
        delvewright_dsl::Wave {
            on_kill: None,
            id: delvewright_dsl::WaveId(id.to_string()),
            anchor: delvewright_dsl::AnchorId("anchor/pit".to_string()),
            mobs: vec![WaveMob {
                entity: entity.to_string(),
                count: 1.into(),
                name: None,
                attributes: None,
                effects,
                equipment: None,
                drops: Vec::new(),
                mount: None,
                variant: None,
            }],
            respawns_on_rest: false,
            lane: None,
            summon: None,
            tier: None,
            health_bar: None,
        }
    }

    #[test]
    fn a_walled_in_hostile_is_dw0471() {
        // A 1x1 pocket: the mob's own cell has a floor, so `plan_wave_spawns`
        // (DW0312) is happy — and there is nowhere at all for a player to stand
        // and swing from, which is the gap this code closes.
        let mut solid = BTreeSet::new();
        for dx in -1..=1 {
            for dz in -1..=1 {
                for dy in -1..=3 {
                    solid.insert([dx, dy, dz]);
                }
            }
        }
        // Carve the pocket itself (the mob stands on [0,-1,0]).
        solid.remove(&[0, 0, 0]);
        solid.remove(&[0, 1, 0]);
        let world =
            World::from_occupancy(occ(solid), crate::compiler::nav::Premises::geometry_only());
        let seated = vec![(
            "wave/pit".to_string(),
            "minecraft:zombie".to_string(),
            crate::compiler::nav::entity_dims("minecraft:zombie", None),
            [0, 0, 0],
        )];
        let found = unreachable_hostiles(&world, &seated);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(DW_UNREACHABLE, "DW0471");

        // …and the same mob with one open cell beside it is fine.
        let mut solid2 = BTreeSet::new();
        for dx in -2..=2 {
            for dz in -2..=2 {
                solid2.insert([dx, -1, dz]);
            }
        }
        let open =
            World::from_occupancy(occ(solid2), crate::compiler::nav::Premises::geometry_only());
        assert!(unreachable_hostiles(&open, &seated).is_empty());
    }

    #[test]
    fn only_a_mandatory_wave_is_held_to_dw0470() {
        let waves = vec![
            wave(
                "wave/required",
                "minecraft:zombie",
                vec![delvewright_dsl::MobEffect {
                    effect: "minecraft:resistance".to_string(),
                    amplifier: RESISTANCE_IMMUNE_AMPLIFIER,
                }],
            ),
            wave(
                "wave/optional",
                "minecraft:zombie",
                vec![delvewright_dsl::MobEffect {
                    effect: "minecraft:resistance".to_string(),
                    amplifier: RESISTANCE_IMMUNE_AMPLIFIER,
                }],
            ),
        ];
        let mandatory: BTreeSet<String> = ["wave/required".to_string()].into_iter().collect();
        let found = undamageable_hostiles(&waves, &mandatory);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("wave/required"), "{found:?}");
        assert_eq!(DW_UNDAMAGEABLE, "DW0470");
    }

    /// The pinned server, measured: an iron-sword blow (attack_damage 6.0) on a
    /// body whose `armor` attribute reads 10.0 with toughness 0 lands
    /// `6 × (1 − 7/25)` = 4.32, confirmed by `damage_dealt` and by the wave's
    /// summed health (`docs/notes/shield-and-guard-fight.md` §2).
    #[test]
    fn the_blow_reproduces_the_measured_guard_swing() {
        let d = WornDefence {
            armor: 10.0,
            toughness: 0.0,
            protection: 0,
        };
        let landed = landed_blow(6.0, d, 1.0);
        assert!((landed - 4.32).abs() < 1e-5, "{landed}");
        // Unarmoured, the blow lands whole.
        assert_eq!(landed_blow(6.0, WornDefence::default(), 1.0), 6.0);
    }

    #[test]
    fn toughness_resistance_and_protection_each_take_their_share() {
        // Toughness 8 widens the divisor to 4: 20 - 6/4 = 18.5 → keeps 6.5/25.
        let d = WornDefence {
            armor: 20.0,
            toughness: 8.0,
            protection: 0,
        };
        assert!((landed_blow(6.0, d, 1.0) - 6.0 * (1.0 - 18.5 / 25.0)).abs() < 1e-5);
        // Light armour: 4 - 6/2 = 1, above the armour/5 floor of 0.8.
        let light = WornDefence {
            armor: 4.0,
            toughness: 0.0,
            protection: 0,
        };
        assert!((landed_blow(6.0, light, 1.0) - 6.0 * (1.0 - 1.0 / 25.0)).abs() < 1e-5);
        // A heavy blow is floored at armour/5: 4 - 20/2 < 0.8 → keeps 1 - 0.8/25.
        assert!((landed_blow(20.0, light, 1.0) - 20.0 * (1.0 - 0.8 / 25.0)).abs() < 1e-4);
        // Resistance II keeps 60%, Protection IV on top keeps 84% of that.
        let p = WornDefence {
            armor: 0.0,
            toughness: 0.0,
            protection: 4,
        };
        assert!((landed_blow(6.0, p, 0.6) - 6.0 * 0.6 * 0.84).abs() < 1e-5);
        // Protection past 20 is clamped to 20: 80% reduction, never more.
        let capped = WornDefence {
            protection: 32,
            ..p
        };
        assert!((landed_blow(6.0, capped, 1.0) - 6.0 * 0.2).abs() < 1e-5);
        // Armour past the attribute ceiling of 30 counts as 30, and the per-blow
        // reduction still stops at 20 points.
        let piled = WornDefence {
            armor: 45.0,
            toughness: 0.0,
            protection: 0,
        };
        assert!((landed_blow(6.0, piled, 1.0) - 6.0 * (1.0 - 20.0 / 25.0)).abs() < 1e-5);
    }

    #[test]
    fn armour_counts_only_in_the_slot_the_item_names() {
        assert!(worn_as_armour(EquipSlot::Head, "minecraft:iron_helmet"));
        assert!(worn_as_armour(EquipSlot::Chest, "iron_chestplate"));
        assert!(!worn_as_armour(
            EquipSlot::Head,
            "minecraft:iron_chestplate"
        ));
        assert!(!worn_as_armour(
            EquipSlot::MainHand,
            "minecraft:iron_helmet"
        ));
        // A body-slot piece is left out of the floor on purpose.
        assert!(!worn_as_armour(EquipSlot::Body, "minecraft:wolf_armor"));
    }

    #[test]
    fn protection_on_a_worn_piece_is_counted_and_the_species_base_is_not() {
        let mob: WaveMob = serde_json::from_value(serde_json::json!({
            "entity": "minecraft:zombie",
            "count": 1,
            "equipment": {
                "head": {"item": "minecraft:iron_helmet",
                         "enchantments": {"minecraft:protection": 4}},
                "chest": "minecraft:iron_chestplate",
                "main_hand": {"item": "minecraft:iron_sword",
                              "enchantments": {"minecraft:protection": 3}}
            }
        }))
        .unwrap();
        let d = worn_defence(&mob, &ItemCombatRegistry::v1_21_11());
        // 2 + 6 from the pieces; a zombie's own base armour 2 is not in any
        // published data, so the floor leaves it out.
        assert_eq!(d.armor, 8.0);
        assert_eq!(d.toughness, 0.0);
        // Protection in a hand slot matches no armour slot group.
        assert_eq!(d.protection, 4);
    }

    #[test]
    fn a_kit_blow_is_the_fist_plus_the_weapon() {
        let items = ItemCombatRegistry::v1_21_11();
        let blow =
            PLAYER_BASE_ATTACK_DAMAGE + items.get("minecraft:iron_sword").unwrap().attack_damage;
        assert_eq!(blow, 6.0);
    }

    #[test]
    fn a_bow_has_no_attack_damage_attribute_in_vanilla_data() {
        // Pins the reason `best_melee_hit` returning None means "unknown", not
        // "the party deals no damage" — the distinction DW0472 vs DW0475 rests on.
        let items = ItemCombatRegistry::v1_21_11();
        assert!(items.get("minecraft:bow").is_none());
        assert_eq!(
            items.get("minecraft:iron_sword").unwrap().attack_damage,
            5.0
        );
        assert_eq!(items.get("minecraft:cooked_beef").unwrap().nutrition, 8.0);
    }
}
