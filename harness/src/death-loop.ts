// The death loop, as the bot tier proves it (spec-0031 lethal volumes,
// spec-0032 `on_death` + the recovery stake).
//
// ## Why this tier and no other
//
// A PackTest fake player is permanently undamageable — measured independently on
// 2026-08-03 and again on 2026-08-09 — so that tier CANNOT witness a player death.
// Everything the drowned-bell shape rests on (dying, forfeiting, respawning,
// walking back, recovering) therefore has exactly one place it can be proven at
// runtime: a mineflayer bot driving a real client that can really die.
//
// ## The rule this module is written to
//
// **Every assertion is derived from what the campaign PROMISED, never from what
// the emitter happened to write.** The promise arrives as
// `validation/death-plan.json`: the declared boxes, the declared wording, the
// declared forfeit rule, the declared collect policy, and the one thing the
// compiler computed and therefore owes a runtime check on — the recovery stake's
// placement table. The forfeit arithmetic below is spec-0032's rule re-derived
// from its text, not a reading of `stake_forfeit_lines`; an assertion written by
// reading the emitter cannot fail when the emitter is wrong.
//
// Everything here is pure (no mineflayer): types, parsing, arithmetic and
// verdicts. The executor supplies the bot, and it supplies only observations.

import { readFile } from "node:fs/promises";
import path from "node:path";
import type { Vec3Tuple } from "./critical-path.ts";
import type { StageResult } from "./report.ts";

/** Where the death plan sits relative to `critical-path.json`. */
const DEATH_PLAN_SUBPATH = ["validation", "death-plan.json"] as const;

/**
 * The `format_version` this harness understands. A build that declares a newer
 * one is REFUSED rather than half-read: a bot that silently ignores a field it
 * does not know reports a green over assertions it never made.
 */
export const SUPPORTED_DEATH_PLAN_FORMAT = 7;

/** An inclusive world-space box. */
export interface Box {
  readonly lo: Vec3Tuple;
  readonly hi: Vec3Tuple;
}

/** A declared lethal volume: a box that kills, and what it says while doing it. */
export interface LethalVolume {
  readonly id: string;
  readonly region: Box;
  /**
   * **The cells a player’s own body may not stand in.** The volume widened by
   * the player’s half-width, computed by the compiler and carried here.
   *
   * It is not `region`, and the difference is the whole reason this field
   * exists: a volume kills with a box selector, the server adjudicates a box
   * selector on hitbox INTERSECTION, and a player standing in the cell beside a
   * volume’s face reaches into it. So `region` is where the bot must WALK to
   * die on purpose, and this is where it must not walk by accident — and a
   * death anywhere in here is this volume’s kill, not a run fault.
   *
   * Read, never derived. Re-deriving it would put the engine’s
   * cell-versus-hitbox rule in a second language where no Rust test reaches it.
   */
  readonly keepOut: Box;
  /** The canonical English the volume promises the player who dies in it. */
  readonly message: string;
  readonly messageKey: string | undefined;
  readonly damageType: string;
  /**
   * **When this volume kills** (spec-0088): its gate as the compiler reduced it
   * — the same `GateTerm` rows a `drop-stake`'s gates carry, and the terms the
   * emitted tick guard is written from. Empty for a volume live from world-load.
   * A staged volume is impassable to the navigator only while its gate reads
   * open, and the death loop enters it only when it does.
   */
  readonly gate: StakeGate;
  /**
   * **Who deals the harm** (spec-0148 §10): `engine`, where the engine kills
   * whatever enters, or `content`, where the engine kills nobody and the
   * campaign's own line harms — which may or may not kill, the designer's
   * call. The navigator keeps out of both; the death loop walks into only an
   * `engine` volume to die.
   */
  readonly dealtBy: "engine" | "content";
}

/** The declared currency a stake wagers, and the ledger spec-0032 keeps it in. */
export interface Currency {
  readonly state: string;
  /** spec-0032: "Currency is a ledger, not an item" — the objective IS the declaration. */
  readonly objective: string;
  readonly initial: number | undefined;
  readonly scope: string | undefined;
  readonly name: string | undefined;
  readonly nameKey: string | undefined;
}

/**
 * **One term of a `drop-stake`'s gate**, as the scoreboard question the server
 * asks: does this holder's score in this ledger fall in this range, or not?
 *
 * The compiler reduces all three authored gate axes — required flags, forbidden
 * flags, numeric comparisons — to these, once
 * (`compiler::plan::Plan::gate_terms`), and hands them here. A flag is
 * `dw.f_<id>` on the party, matched against `1`; a datum is `dw.s_<id>` on its
 * declared scope. Re-deriving them from the campaign would put the engine's gate
 * rule in a second language where no Rust test reaches it — the same reason
 * {@link LethalVolume.keepOut} is read and never computed.
 *
 * The range is a closed interval with open ends: an absent `min` or `max` is that
 * side left open. {@link GateTerm.negate} is the `unless` half — a term the gate
 * requires to be FALSE.
 */
export interface GateTerm {
  readonly objective: string;
  /**
   * **Who holds the value**, as the selector the server answers to — the party
   * fake player for a `party` datum, `@s` for a `player` one.
   *
   * Read, never derived. A bot that mapped a declared scope onto the engine's own
   * party holder would be holding a piece of the compiler's knowledge in a second
   * language, which is exactly what {@link LethalVolume.keepOut} exists not to do.
   */
  readonly holder: string;
  readonly min: number | undefined;
  readonly max: number | undefined;
  readonly negate: boolean;
}

/** One alternative gate: every term must hold for it to be open. */
export interface StakeGate {
  readonly terms: readonly GateTerm[];
}

/**
 * **One stake this campaign's `on_death` can drop, and what decides whether it
 * does.**
 *
 * A `drop-stake` carries a `when` like every other effect, so "this death
 * forfeits this stake" is a CONDITIONAL promise. `gates` holds every alternative
 * the bundle reaches this stake under — two effects dropping one stake means
 * either firing forfeits it — and each alternative is the conjunction of its own
 * effect's gate with every enclosing effect's. An unconditional drop is one
 * alternative with no terms.
 */
export interface StakeDrop {
  readonly stake: string;
  readonly gates: readonly StakeGate[];
}

/** The key a term's answer is filed under — the whole question, not the ledger. */
export function termKey(t: GateTerm): string {
  return termClause(t);
}

/** The `matches` range, as vanilla spells it. */
export function termRange(t: GateTerm): string {
  if (t.min !== undefined && t.max !== undefined) {
    return t.min === t.max ? `${t.min}` : `${t.min}..${t.max}`;
  }
  if (t.min !== undefined) return `${t.min}..`;
  if (t.max !== undefined) return `..${t.max}`;
  return "";
}

/**
 * **The term as an `execute` sub-clause — the question the SERVER is asked.**
 *
 * The bot does not read the ledger's value and re-apply the rule to it. It asks
 * the server the very clause the compiler wrote into the guard and reads which
 * way it answered, because that is the rule's own consumer: vanilla's `matches`
 * is FALSE for a holder with no score, and an unset flag closing a
 * `forbids_flags` gate is that fact and not a convention the harness could get
 * right by agreement. `compiler::plan::GateTerm::clause` is the other rendering
 * of these same fields, and `death_plan_gate.rs` holds the two together against
 * the emitted guard.
 */
export function termClause(t: GateTerm): string {
  return `${t.negate ? "unless" : "if"} score ${t.holder} ${t.objective} matches ${termRange(t)}`;
}

/** This term as the sentence a failure prints. */
export function termText(t: GateTerm): string {
  return `\`${t.objective}\` for ${t.holder} ${t.negate ? "NOT " : ""}in ${termRange(t) || "anything"}`;
}

/** Whether this death promises to forfeit a stake, and — when it does not — why. */
export type GateVerdict =
  | { readonly kind: "open" }
  | { readonly kind: "shut"; readonly why: string }
  | { readonly kind: "unread"; readonly why: string };

/**
 * **Does this death promise this stake's forfeit, under the state that was read?**
 *
 * A disjunction over the alternatives, each a conjunction of its terms — the same
 * reading the server makes of the `execute` guard the compiler wrote from these
 * very terms.
 *
 * An alternative that holds settles it open, whatever the others read; that is
 * what makes an unreadable term harmless when some other gate is plainly open.
 * Otherwise an unread term leaves the whole question unestablished, and THAT is a
 * finding: a bot that treated it as shut would skip a forfeit assertion and
 * report the run as green over an assertion it never made.
 */
export function gateVerdict(
  drop: StakeDrop,
  held: (t: GateTerm) => boolean | undefined,
): GateVerdict {
  let unread: string | undefined;
  let shut: string | undefined;
  for (const gate of drop.gates) {
    let open = true;
    for (const t of gate.terms) {
      const answer = held(t);
      if (answer === undefined) {
        unread ??=
          `the campaign gates it on ${termText(t)}, and the server did not answer that question`;
        open = false;
        break;
      }
      if (!answer) {
        shut ??= `the campaign gates it on ${termText(t)}, which does not hold`;
        open = false;
        break;
      }
    }
    if (open) return { kind: "open" };
  }
  if (unread !== undefined) return { kind: "unread", why: unread };
  return { kind: "shut", why: shut ?? "the campaign's `on_death` does not drop it" };
}

/** How much of the currency a death takes (spec-0032 `Forfeit`). */
export type ForfeitRule =
  | { readonly kind: "all" }
  | { readonly kind: "none" }
  | { readonly kind: "proportion"; readonly percent: number }
  | { readonly kind: "fixed"; readonly amount: number };

/** A declared recovery stake. */
export interface StakeRule {
  readonly id: string;
  readonly currency: Currency;
  readonly forfeit: ForfeitRule;
  readonly maxLive: number;
  readonly onFull: string;
  readonly collectBy: string;
  readonly collectedMessage: string;
  readonly markerItem: string;
}

/** One respawn seat the placement table is keyed on. */
export interface Seat {
  /** `-1` for the campaign's entry spawn, otherwise the checkpoint index. */
  readonly cp: number;
  readonly label: string;
  readonly cell: Vec3Tuple;
  /**
   * The exported critical-path step after which this seat is where a death
   * returns the party (`-1` for the entry spawn); `null` for a checkpoint a
   * trigger sets, which moves on the party's own act at no step the path names.
   */
  readonly inForceAfter: number | null;
}

/** Whether two cells are the same cell. */
export function sameCell(a: Vec3Tuple, b: Vec3Tuple): boolean {
  return a[0] === b[0] && a[1] === b[1] && a[2] === b[2];
}

/** One side a body can be caught from: wait at `mouth`, stand in `stand`. */
export interface GateApproach {
  readonly mouth: Vec3Tuple;
  readonly stand: Vec3Tuple;
}

/**
 * **A `crush: true` timed gate**: a place whose closing edge kills a
 * body standing in it. The region is the one the closing tick's selector judges.
 */
export interface CrushGate {
  readonly id: string;
  readonly region: Box;
  readonly openTicks: number;
  readonly closedTicks: number;
  readonly phase: number;
  /** The sides a body can step in from, in the compiler's order. */
  readonly approaches: readonly GateApproach[];
  /** The exported step whose proven leg first crosses the gate, if one does. */
  readonly crossedAt: number | undefined;
  /**
   * The exported step after which the gate's death is walked, and the mouth
   * walked to: the compiler's answer, never this run's pathfinder's. Undefined
   * when no proven leg's start reaches a mouth; the death is then walked after
   * the path.
   */
  readonly caseAt: number | undefined;
  readonly caseMouth: Vec3Tuple | undefined;
  /** What keeps the closing edge live (a disarm's flag, unset); empty = always. */
  readonly gate: StakeGate;
}

/** One death region of the placement table. */
export interface DeathRegion {
  readonly label: string;
  readonly lethal: boolean;
  /** The lethal volume's id when this region IS one — the harness matches by
   * NAME rather than by reproducing the compiler's region ordering. */
  readonly volume: string | undefined;
  readonly region: Box;
}

/** One row: *a death in this region, with this seat in force, leaves its stake here.* */
export interface PlacementRow {
  readonly seat: number;
  readonly region: number;
  readonly anchor: Vec3Tuple;
}

/** What the plan lets this tier examine at all (playtest-methodology rule 1). */
export interface DeathPlanBinding {
  readonly volumes: number;
  readonly onDeathEffects: number;
  readonly stakes: number;
  readonly seats: number;
  readonly rows: number;
  readonly crushGates: number;
  readonly unbound: boolean;
  readonly reason: string | undefined;
}

/** The parsed death plan. */
export interface DeathPlan {
  readonly version: string;
  readonly formatVersion: number;
  readonly campaignId: string;
  readonly volumes: readonly LethalVolume[];
  readonly onDeathEffects: number;
  readonly dropsStake: readonly StakeDrop[];
  readonly stakes: readonly StakeRule[];
  readonly seats: readonly Seat[];
  readonly regions: readonly DeathRegion[];
  readonly rows: readonly PlacementRow[];
  readonly crushGates: readonly CrushGate[];
  readonly binding: DeathPlanBinding;
}

export class DeathPlanParseError extends Error {
  override readonly name = "DeathPlanParseError";
  readonly pointer: string;
  constructor(pointer: string, detail: string) {
    super(`death plan invalid at ${pointer || "/"}: ${detail}`);
    this.pointer = pointer;
  }
}

function isRecord(v: unknown): v is Record<string, unknown> {
  return typeof v === "object" && v !== null && !Array.isArray(v);
}

function requireCell(v: unknown, pointer: string): Vec3Tuple {
  if (!Array.isArray(v) || v.length !== 3) {
    throw new DeathPlanParseError(pointer, "expected a 3-element position array");
  }
  const out = v.map((n, i) => {
    if (typeof n !== "number" || !Number.isFinite(n)) {
      throw new DeathPlanParseError(`${pointer}/${i}`, "expected a finite number");
    }
    return n;
  });
  return [out[0]!, out[1]!, out[2]!];
}

function requireBox(v: unknown, pointer: string): Box {
  if (!isRecord(v)) throw new DeathPlanParseError(pointer, "expected an object");
  return {
    lo: requireCell(v["lo"], `${pointer}/lo`),
    hi: requireCell(v["hi"], `${pointer}/hi`),
  };
}

function requireString(v: unknown, pointer: string): string {
  if (typeof v !== "string" || v.length === 0) {
    throw new DeathPlanParseError(pointer, "expected a non-empty string");
  }
  return v;
}

function requireDealtBy(v: unknown, pointer: string): "engine" | "content" {
  if (v === "engine" || v === "content") return v;
  throw new DeathPlanParseError(pointer, "must be `engine` or `content`");
}

function optionalString(v: unknown, pointer: string): string | undefined {
  if (v === undefined || v === null) return undefined;
  if (typeof v !== "string") throw new DeathPlanParseError(pointer, "expected a string or null");
  return v;
}

function optionalInteger(v: unknown, pointer: string): number | undefined {
  if (v === undefined || v === null) return undefined;
  if (!Number.isInteger(v)) throw new DeathPlanParseError(pointer, "expected an integer or null");
  return v as number;
}

function requireInteger(v: unknown, pointer: string): number {
  if (!Number.isInteger(v)) throw new DeathPlanParseError(pointer, "expected an integer");
  return v as number;
}

function parseForfeit(v: unknown, pointer: string): ForfeitRule {
  if (!isRecord(v)) throw new DeathPlanParseError(pointer, "expected an object");
  const kind = requireString(v["kind"], `${pointer}/kind`);
  switch (kind) {
    case "all":
      return { kind: "all" };
    case "none":
      return { kind: "none" };
    case "proportion": {
      const percent = requireInteger(v["percent"], `${pointer}/percent`);
      if (percent < 0 || percent > 100) {
        throw new DeathPlanParseError(`${pointer}/percent`, "expected 0..=100");
      }
      return { kind: "proportion", percent };
    }
    case "fixed":
      return { kind: "fixed", amount: requireInteger(v["amount"], `${pointer}/amount`) };
    default:
      throw new DeathPlanParseError(
        `${pointer}/kind`,
        `unknown forfeit rule ${JSON.stringify(kind)} — this harness cannot compute what ` +
          `this death is supposed to take, so it must not claim to have checked it`,
      );
  }
}

function parseGateTerm(v: unknown, pointer: string): GateTerm {
  if (!isRecord(v)) throw new DeathPlanParseError(pointer, "expected an object");
  const holder = requireString(v["holder"], `${pointer}/holder`);
  const negate = v["negate"];
  if (typeof negate !== "boolean") {
    throw new DeathPlanParseError(`${pointer}/negate`, "expected a boolean");
  }
  const min = optionalInteger(v["min"], `${pointer}/min`);
  const max = optionalInteger(v["max"], `${pointer}/max`);
  if (min === undefined && max === undefined) {
    throw new DeathPlanParseError(
      pointer,
      "a term with both ends open matches every value and gates nothing — the compiler does not " +
        "write one, so reading it would mean the two tiers disagree about what a gate is",
    );
  }
  return {
    objective: requireString(v["objective"], `${pointer}/objective`),
    holder,
    min,
    max,
    negate,
  };
}

function parseCurrency(v: unknown, pointer: string): Currency {
  if (!isRecord(v)) throw new DeathPlanParseError(pointer, "expected an object");
  return {
    state: requireString(v["state"], `${pointer}/state`),
    objective: requireString(v["objective"], `${pointer}/objective`),
    initial: optionalInteger(v["initial"], `${pointer}/initial`),
    scope: optionalString(v["scope"], `${pointer}/scope`),
    name: optionalString(v["name"], `${pointer}/name`),
    nameKey: optionalString(v["name_key"], `${pointer}/name_key`),
  };
}

function parseBinding(v: unknown, pointer: string): DeathPlanBinding {
  if (!isRecord(v)) throw new DeathPlanParseError(pointer, "expected an object");
  const n = (key: string): number => {
    const raw = v[key];
    if (!Number.isInteger(raw) || (raw as number) < 0) {
      throw new DeathPlanParseError(`${pointer}/${key}`, "expected a non-negative integer");
    }
    return raw as number;
  };
  const unbound = v["unbound"];
  if (typeof unbound !== "boolean") {
    throw new DeathPlanParseError(`${pointer}/unbound`, "expected a boolean");
  }
  const binding: DeathPlanBinding = {
    volumes: n("lethal_volumes"),
    onDeathEffects: n("on_death_effects"),
    stakes: n("stakes"),
    seats: n("respawn_seats"),
    rows: n("placement_rows"),
    crushGates: n("crush_gates"),
    unbound,
    reason: optionalString(v["reason"], `${pointer}/reason`),
  };
  // The compiler's own definition, re-asserted here: a contract that says it
  // binds while carrying no volume or no promised consequence is a contract that
  // would report a vacuous green, and the harness refuses to walk it.
  const derived = binding.volumes === 0 || binding.onDeathEffects === 0;
  if (derived !== unbound) {
    throw new DeathPlanParseError(
      pointer,
      "`unbound` must be exactly `lethal_volumes === 0 || on_death_effects === 0`",
    );
  }
  if (unbound && binding.reason === undefined) {
    throw new DeathPlanParseError(`${pointer}/reason`, "an unbound plan must state why");
  }
  return binding;
}

/**
 * A volume row's `gate` (format 4, spec-0088). Required on EVERY row: a staged
 * volume is told from one live from world-load only by its terms, so a row
 * without the key is a volume the bot could not tell was staged — and would
 * either avoid a pit the proof crossed before the beat, or enter one that was
 * not yet live.
 */
function parseVolumeGate(g: unknown, pointer: string): StakeGate {
  if (!isRecord(g)) {
    throw new DeathPlanParseError(
      pointer,
      "every lethal volume row carries `gate` (`{\"terms\": []}` for a volume live from " +
        "world-load); without it a staged volume reads as one that always kills",
    );
  }
  const termsRaw = g["terms"];
  if (!Array.isArray(termsRaw)) {
    throw new DeathPlanParseError(`${pointer}/terms`, "expected an array");
  }
  return { terms: termsRaw.map((t, k) => parseGateTerm(t, `${pointer}/terms/${k}`)) };
}

/** Whether a volume is live from a story stage rather than from world-load. */
export function volumeIsStaged(v: LethalVolume): boolean {
  return v.gate.terms.length > 0;
}

/**
 * **Is this volume live, under the state that was read?** (spec-0088 §8)
 *
 * The conjunction of its gate's terms — {@link gateVerdict}'s own reading, over
 * the one alternative a volume has. A volume live from world-load is open. A term
 * the server answered neither way leaves the question `unread`, which the
 * navigator treats as live (the conservative direction) and the death loop as a
 * case that established nothing.
 */
export function volumeGateVerdict(
  v: LethalVolume,
  held: (t: GateTerm) => boolean | undefined,
): GateVerdict {
  if (!volumeIsStaged(v)) return { kind: "open" };
  const verdict = gateVerdict({ stake: v.id, gates: [v.gate] }, held);
  if (verdict.kind === "shut") {
    return { kind: "shut", why: verdict.why.replace("the campaign gates it on", "its gate reads") };
  }
  return verdict;
}

/** Parse a death plan document (pure — the file read is the caller's). */
export function parseDeathPlan(raw: unknown): DeathPlan {
  if (!isRecord(raw)) throw new DeathPlanParseError("", "expected an object");
  const formatVersion = requireInteger(raw["format_version"], "/format_version");
  if (formatVersion !== SUPPORTED_DEATH_PLAN_FORMAT) {
    throw new DeathPlanParseError(
      "/format_version",
      `this build declares death-plan format ${formatVersion}; this harness understands ` +
        `${SUPPORTED_DEATH_PLAN_FORMAT}. Refusing rather than reading the fields it recognises: ` +
        `a bot that skips a field it does not know reports a pass over assertions it never made`,
    );
  }
  const version = raw["version"];
  if (typeof version !== "string" || version.length === 0) {
    throw new DeathPlanParseError("/version", "must name the dsl_version the campaign was built at");
  }
  const volumesRaw = raw["lethal_volumes"];
  if (!Array.isArray(volumesRaw)) {
    throw new DeathPlanParseError("/lethal_volumes", "expected an array");
  }
  const volumes = volumesRaw.map((v, i): LethalVolume => {
    const p = `/lethal_volumes/${i}`;
    if (!isRecord(v)) throw new DeathPlanParseError(p, "expected an object");
    return {
      id: requireString(v["id"], `${p}/id`),
      region: requireBox(v["region"], `${p}/region`),
      keepOut: requireBox(v["keep_out"], `${p}/keep_out`),
      message: requireString(v["message"], `${p}/message`),
      messageKey: optionalString(v["message_key"], `${p}/message_key`),
      damageType: requireString(v["damage_type"], `${p}/damage_type`),
      gate: parseVolumeGate(v["gate"], `${p}/gate`),
      dealtBy: requireDealtBy(v["dealt_by"], `${p}/dealt_by`),
    };
  });

  const onDeath = raw["on_death"];
  if (!isRecord(onDeath)) throw new DeathPlanParseError("/on_death", "expected an object");
  const dropsRaw = onDeath["drops_stake"];
  if (!Array.isArray(dropsRaw)) {
    throw new DeathPlanParseError("/on_death/drops_stake", "expected an array");
  }
  const drops = dropsRaw.map((d, i): StakeDrop => {
    const p = `/on_death/drops_stake/${i}`;
    if (!isRecord(d)) throw new DeathPlanParseError(p, "expected an object");
    const gatesRaw = d["gates"];
    if (!Array.isArray(gatesRaw) || gatesRaw.length === 0) {
      throw new DeathPlanParseError(
        `${p}/gates`,
        "expected a non-empty array — a drop this bundle never reaches is not in the list at all, " +
          "and an unconditional one is exactly one alternative with no terms",
      );
    }
    return {
      stake: requireString(d["stake"], `${p}/stake`),
      gates: gatesRaw.map((g, j): StakeGate => {
        const gp = `${p}/gates/${j}`;
        if (!isRecord(g)) throw new DeathPlanParseError(gp, "expected an object");
        const termsRaw = g["terms"];
        if (!Array.isArray(termsRaw)) {
          throw new DeathPlanParseError(`${gp}/terms`, "expected an array");
        }
        return { terms: termsRaw.map((t, k) => parseGateTerm(t, `${gp}/terms/${k}`)) };
      }),
    };
  });

  const stakesRaw = raw["stakes"];
  if (!Array.isArray(stakesRaw)) throw new DeathPlanParseError("/stakes", "expected an array");
  const stakes = stakesRaw.map((s, i): StakeRule => {
    const p = `/stakes/${i}`;
    if (!isRecord(s)) throw new DeathPlanParseError(p, "expected an object");
    return {
      id: requireString(s["id"], `${p}/id`),
      currency: parseCurrency(s["currency"], `${p}/currency`),
      forfeit: parseForfeit(s["forfeit"], `${p}/forfeit`),
      maxLive: requireInteger(s["max_live"], `${p}/max_live`),
      onFull: requireString(s["on_full"], `${p}/on_full`),
      collectBy: requireString(s["collect_by"], `${p}/collect_by`),
      collectedMessage: requireString(s["collected_message"], `${p}/collected_message`),
      markerItem: requireString(s["marker_item"], `${p}/marker_item`),
    };
  });

  const placement = raw["placement"];
  if (!isRecord(placement)) throw new DeathPlanParseError("/placement", "expected an object");
  const seatsRaw = placement["seats"];
  const regionsRaw = placement["regions"];
  const rowsRaw = placement["rows"];
  if (!Array.isArray(seatsRaw)) {
    throw new DeathPlanParseError("/placement/seats", "expected an array");
  }
  if (!Array.isArray(regionsRaw)) {
    throw new DeathPlanParseError("/placement/regions", "expected an array");
  }
  if (!Array.isArray(rowsRaw)) throw new DeathPlanParseError("/placement/rows", "expected an array");
  const seats = seatsRaw.map((s, i): Seat => {
    const p = `/placement/seats/${i}`;
    if (!isRecord(s)) throw new DeathPlanParseError(p, "expected an object");
    const after = s["in_force_after"];
    if (after !== null && !Number.isInteger(after)) {
      throw new DeathPlanParseError(
        `${p}/in_force_after`,
        "expected an integer step index or null — a seat with no answer here is one the " +
          "bot cannot say governs a death",
      );
    }
    return {
      cp: requireInteger(s["cp"], `${p}/cp`),
      label: requireString(s["label"], `${p}/label`),
      cell: requireCell(s["cell"], `${p}/cell`),
      inForceAfter: after as number | null,
    };
  });
  const regions = regionsRaw.map((r, i): DeathRegion => {
    const p = `/placement/regions/${i}`;
    if (!isRecord(r)) throw new DeathPlanParseError(p, "expected an object");
    const lethal = r["lethal"];
    if (typeof lethal !== "boolean") {
      throw new DeathPlanParseError(`${p}/lethal`, "expected a boolean");
    }
    return {
      label: requireString(r["label"], `${p}/label`),
      lethal,
      volume: optionalString(r["volume"], `${p}/volume`),
      region: requireBox(r["region"], `${p}/region`),
    };
  });
  const rows = rowsRaw.map((r, i): PlacementRow => {
    const p = `/placement/rows/${i}`;
    if (!isRecord(r)) throw new DeathPlanParseError(p, "expected an object");
    return {
      seat: requireInteger(r["seat"], `${p}/seat`),
      region: requireInteger(r["region"], `${p}/region`),
      anchor: requireCell(r["anchor"], `${p}/anchor`),
    };
  });

  const crushRaw = raw["crush_gates"];
  if (!Array.isArray(crushRaw)) throw new DeathPlanParseError("/crush_gates", "expected an array");
  const crushGates = crushRaw.map((g, i): CrushGate => {
    const p = `/crush_gates/${i}`;
    if (!isRecord(g)) throw new DeathPlanParseError(p, "expected an object");
    const approachesRaw = g["approaches"];
    if (!Array.isArray(approachesRaw)) {
      throw new DeathPlanParseError(`${p}/approaches`, "expected an array");
    }
    const crossed = g["crossed_at"];
    if (crossed !== null && !Number.isInteger(crossed)) {
      throw new DeathPlanParseError(`${p}/crossed_at`, "expected an integer step index or null");
    }
    const caseAt = g["trial_at"];
    if (caseAt !== null && !Number.isInteger(caseAt)) {
      throw new DeathPlanParseError(`${p}/trial_at`, "expected an integer step index or null");
    }
    const caseMouth =
      g["trial_mouth"] === null ? undefined : requireCell(g["trial_mouth"], `${p}/trial_mouth`);
    if ((caseAt === null) !== (caseMouth === undefined)) {
      throw new DeathPlanParseError(
        `${p}/trial_mouth`,
        "a case boundary and its mouth are given together or not at all",
      );
    }
    const approaches = approachesRaw.map((a, k): GateApproach => {
      const ap = `${p}/approaches/${k}`;
      if (!isRecord(a)) throw new DeathPlanParseError(ap, "expected an object");
      return {
        mouth: requireCell(a["mouth"], `${ap}/mouth`),
        stand: requireCell(a["stand"], `${ap}/stand`),
      };
    });
    if (caseMouth !== undefined && !approaches.some((a) => sameCell(a.mouth, caseMouth))) {
      throw new DeathPlanParseError(`${p}/trial_mouth`, "names no mouth of the gate's approaches");
    }
    return {
      id: requireString(g["id"], `${p}/id`),
      region: requireBox(g["region"], `${p}/region`),
      openTicks: requireInteger(g["open_ticks"], `${p}/open_ticks`),
      closedTicks: requireInteger(g["closed_ticks"], `${p}/closed_ticks`),
      phase: requireInteger(g["phase"], `${p}/phase`),
      approaches,
      crossedAt: crossed === null ? undefined : (crossed as number),
      caseAt: caseAt === null ? undefined : (caseAt as number),
      caseMouth,
      gate: parseVolumeGate(g["gate"], `${p}/gate`),
    };
  });
  const binding = parseBinding(raw["binding"], "/binding");
  if (binding.crushGates !== crushGates.length) {
    throw new DeathPlanParseError(
      "/binding/crush_gates",
      `states ${binding.crushGates} crush gate(s) and the plan lists ${crushGates.length}`,
    );
  }

  return {
    version,
    formatVersion,
    campaignId: requireString(raw["campaign_id"], "/campaign_id"),
    volumes,
    onDeathEffects: requireInteger(onDeath["effects"], "/on_death/effects"),
    dropsStake: drops,
    stakes,
    seats,
    regions,
    rows,
    crushGates,
    binding,
  };
}

/** Load the death plan that accompanies `criticalPathFile`, if the build ships one. */
export async function loadDeathPlanForCriticalPath(
  criticalPathFile: string,
): Promise<DeathPlan | undefined> {
  const file = path.join(path.dirname(criticalPathFile), ...DEATH_PLAN_SUBPATH);
  let text: string;
  try {
    text = await readFile(file, "utf8");
  } catch {
    // A campaign that declares no lethal volume, no `on_death` and no stake emits
    // no file at all. Absence is a legitimate "this campaign has no death loop",
    // and it is reported as SKIPPED with that reason — never as a pass.
    return undefined;
  }
  return parseDeathPlan(JSON.parse(text) as unknown);
}

/**
 * **spec-0032's forfeit rule, re-derived from its text.**
 *
 * Deliberately not a reading of the emitted `stk_drop_*` commands: this is the
 * number the campaign PROMISED, so it can disagree with the engine — which is the
 * only way an assertion about the engine can ever fail.
 *
 * The spec's two stated properties are both here: a proportion is *rounded toward
 * zero* (integer arithmetic, ADR-0006), and a fixed forfeit is *capped at the
 * balance so a purse can never go negative*. A negative balance forfeits nothing —
 * a death must never HAND the player money.
 */
export function expectedForfeit(rule: ForfeitRule, balance: number): number {
  const purse = Math.max(balance, 0);
  switch (rule.kind) {
    case "none":
      return 0;
    case "all":
      return purse;
    case "proportion":
      return Math.trunc((purse * rule.percent) / 100);
    case "fixed":
      return Math.min(purse, Math.max(rule.amount, 0));
  }
}

/**
 * **The balance the stage gives a datum before its death**, so that the declared
 * forfeit takes something a reader can see.
 *
 * The death loop runs after the critical path, and whatever the path left in the
 * purse is what it wagers: on vesperhold that was 0 on every branch — the
 * die-retry stage's eighteen deaths had each forfeited the lot — so the forfeit,
 * the stake and the collection were all asserted at `0 → 0 → 0`, which a working
 * forfeit and a missing one produce alike. The value is chosen per rule so the
 * forfeit is non-zero and distinguishable from "all": a fixed forfeit gets twice
 * its amount (a cap that took everything would show), a proportion gets 100 (the
 * forfeit is the percentage itself), and `all` and `none` get 10. `none` is
 * staged too: "nothing is taken" is only an assertion over a purse holding
 * something.
 */
export function stagedBalance(rule: ForfeitRule): number {
  switch (rule.kind) {
    case "fixed":
      return rule.amount > 0 ? rule.amount * 2 : 10;
    case "proportion":
      return 100;
    case "all":
    case "none":
      return 10;
  }
}

/**
 * **What this death takes from this datum: the declared rule when its `on_death`
 * gate read open, nothing when it read shut.**
 *
 * The one place the gate verdict meets the forfeit rule. A shut gate is a promise
 * too — the campaign said this death KEEPS the purse — so a kept datum is asserted
 * against a forfeit of zero, never left out of the assertion.
 */
export function promisedForfeit(w: CaseWager, balance: number): number {
  return w.forfeits ? expectedForfeit(w.forfeit, balance) : 0;
}

/**
 * Whether this wager's outcome could be observed at all: the purse held something
 * when the death was taken, and — for a datum the death forfeits — the rule,
 * applied to it, takes something, or is `none`, whose whole promise is that a
 * non-empty purse is left alone. A datum the death KEEPS is the same promise as
 * `none`: it is observable over any non-empty purse. Any other wager is UNBOUND:
 * an outcome asserted at zero cannot tell a working engine from a broken one.
 */
export function forfeitObservable(w: CaseWager): boolean {
  if (w.balanceBefore === undefined || w.balanceBefore <= 0) return false;
  if (!w.forfeits) return true;
  return w.forfeit.kind === "none" || expectedForfeit(w.forfeit, w.balanceBefore) > 0;
}

/** Whether `cell` lies inside `box` (inclusive). */
export function inBox(cell: Vec3Tuple, box: Box): boolean {
  return [0, 1, 2].every((i) => box.lo[i]! <= cell[i]! && cell[i]! <= box.hi[i]!);
}

/**
 * A player's collision box in blocks: `0.6` wide and deep, `1.8` tall, centred on
 * the body's own `x`/`z` and standing on its `y`. Vanilla's `minecraft:player`
 * dimensions — the numbers the server intersects a volume selector against.
 */
export const PLAYER_WIDTH = 0.6;
export const PLAYER_HEIGHT = 1.8;

/**
 * **Would this volume's selector have matched a body standing at `pos`?**
 *
 * This is the server's own rule, and it is not {@link inBox}. A lethal volume is
 * emitted as `@a[x=<lo.x>,dx=<hi.x - lo.x>,…]`; `dx` is a SPAN, so a one-cell
 * region is `dx=0` and still selects the whole block — the region in continuous
 * coordinates is `[lo, hi + 1]` on each axis. And vanilla tests **hitbox
 * intersection**, not cell containment (`compiler::reach::reach_completion` says
 * the same thing about the completion cube, from the other side of the same
 * fact). A player is 0.6 wide, so a body whose feet cell is one outside the box
 * is matched — and killed — whenever it stands within 0.3 of the face.
 *
 * The gallery's west pit measured it: the volume `[1, 63, 2]..[3, 67, 4]` killed
 * the bot and its own promised line reached that player, while the position read
 * back sat one cell past the `+z` face. Asked with `inBox` the stage answered
 * that a real kill by that volume had happened outside it, refused to credit it,
 * and reported the west pit as unexercised. A checker reads a document the way
 * its CONSUMER reads it: the consumer here is a vanilla selector.
 *
 * Membership is the certain case in both directions — the same intersection the
 * server computes — so this neither invents a kill nor disowns one.
 */
export function bodyInVolume(
  pos: Vec3Tuple,
  box: Box,
  width = PLAYER_WIDTH,
  height = PLAYER_HEIGHT,
): boolean {
  const half = width / 2;
  const spans: readonly (readonly [number, number])[] = [
    [pos[0] - half, pos[0] + half],
    [pos[1], pos[1] + height],
    [pos[2] - half, pos[2] + half],
  ];
  return spans.every(([min, max], i) => min <= box.hi[i]! + 1 && max >= box.lo[i]!);
}

/**
 * **Whether a body at `pos` stands over the volume's footprint**: its centre is
 * inside the box's horizontal extent (`[lo, hi + 1]` on `x` and `z`, the same
 * continuous region the selector matches), at any height.
 *
 * This is the moment a player who walks into a hazard stops choosing where to go.
 * Over the footprint with nothing underfoot — falling into a pit, or afloat in
 * the water that fills a well — a body that is left alone is carried into the
 * volume by the game's own physics, and that is how a player meets a submerged
 * hazard. Driving on from there is not, and it is not neutral: in water, a
 * horizontal collision is the climb-out-of-water impulse (it sets `vel.y` to
 * `outOfLiquidImpulse`, 0.3, in the client physics the bot runs), so a body
 * pressed against the far wall of a flooded shaft is lifted, not lowered.
 */
export function overFootprint(pos: Vec3Tuple, box: Box): boolean {
  return [0, 2].every((i) => box.lo[i]! <= pos[i]! && pos[i]! <= box.hi[i]! + 1);
}

/**
 * **The cells a body could reach that are nearer the volume than `feet`**:
 * within four columns and one down to four up, outside what the volume can reach
 * ({@link volumeReachesCell}), where a body can stand (`canStand`, the caller's
 * reading of the world), ordered by the smallest climb first (a drop is no
 * climb), then nearest the volume's footprint, then lexicographically
 * (ADR-0006).
 *
 * What the walk in asks the pathfinder for when driving straight at the volume
 * is blocked — vesperhold's well is entered over a dry cut, onto a sill a
 * block and a half above the cut's floor, which is where the placement table's
 * lip lies. Four up, because the cell is walked to by the pathfinder's own
 * route, not jumped to: the gallery's lidded pit is nearest the hall floor beside
 * the terrace annex, and its way in is the annex's top, three courses up, where
 * the hole the beat opened is.
 *
 * Climb first, because a climb is what a body may fail to make: standing on the
 * cut's floor at y 66, vesperhold's curb top at y 69 is nearer the well than the
 * sill at y 68, and the pathfinder reaches none of the curb-top cells — an order
 * nearest first puts them ahead of the sill, which is the way in. Every
 * candidate is tried in this order ({@link firstWayIn}); the order decides
 * which is tried first, never which is tried at all.
 */
export function wayInCandidates(
  feet: Vec3Tuple,
  box: Box,
  canStand: (cell: Vec3Tuple) => boolean,
): Vec3Tuple[] {
  const toFootprint = (c: Vec3Tuple): number =>
    Math.hypot(
      Math.max(box.lo[0] - c[0], 0, c[0] - box.hi[0]),
      Math.max(box.lo[2] - c[2], 0, c[2] - box.hi[2]),
    );
  const here = toFootprint(feet);
  const out: Vec3Tuple[] = [];
  for (let dx = -4; dx <= 4; dx++) {
    for (let dz = -4; dz <= 4; dz++) {
      for (let dy = -1; dy <= 4; dy++) {
        const c: Vec3Tuple = [feet[0] + dx, feet[1] + dy, feet[2] + dz];
        if (toFootprint(c) >= here) continue;
        if (volumeReachesCell(c, box)) continue;
        if (!canStand(c)) continue;
        out.push(c);
      }
    }
  }
  const climb = (c: Vec3Tuple): number => Math.max(c[1] - feet[1], 0);
  return out.sort(
    (a, b) =>
      climb(a) - climb(b) ||
      toFootprint(a) - toFootprint(b) ||
      a[0] - b[0] ||
      a[1] - b[1] ||
      a[2] - b[2],
  );
}

/**
 * **Try every way in, in order, until a walk in from one is not blocked.**
 *
 * `reach` walks the body to a candidate and says whether it got there; `walkIn`
 * drives at the volume again from wherever the body stands. A candidate the
 * body reaches but whose walk in is blocked too is passed over like one it
 * cannot reach: a cell is a way in only if the walk in from it goes in. The
 * first result that is not `"blocked"` is returned with the cell it came from;
 * `"blocked"` with no cell when every candidate was tried. No candidate is
 * dropped for its rank: a fixed number of tries lets as many unreachable cells
 * ranked ahead hide the one that works.
 */
export async function firstWayIn<R extends string>(
  candidates: readonly Vec3Tuple[],
  reach: (cell: Vec3Tuple) => Promise<boolean>,
  walkIn: (cell: Vec3Tuple) => Promise<R | "blocked">,
): Promise<{ result: R | "blocked"; from?: Vec3Tuple; tried: number; reached: number }> {
  let tried = 0;
  let reached = 0;
  for (const c of candidates) {
    tried += 1;
    if (!(await reach(c))) continue;
    reached += 1;
    const result = await walkIn(c);
    if (result !== "blocked") return { result, from: c, tried, reached };
  }
  return { result: "blocked", tried, reached };
}

/**
 * **How fast an idle player body sinks in still water, in blocks per tick.**
 *
 * Measured, not derived: a bot placed with its feet in the top block of
 * vesperhold's well (`lethal/undertide`, a still column y=58..67) with every
 * control released descended at 0.0250 blocks/tick on the client in every one of
 * six cases over two runs, and at 0.493–0.502 blocks/s by the server's own
 * `Pos[1]` read back over the same descents (`harness/probe/water-sink.ts`, pinned server 1.21.11,
 * mineflayer 4.37.1 / prismarine-physics 1.11.1). It is also what the fluid
 * branch of vanilla's movement gives from its constants — `0.8` drag per tick and
 * `gravity / 16 = 0.005` per tick, terminal at `0.005 / (1 - 0.8)` — so the
 * client, the server's record and the rule it copies agree. It is the SLOWEST
 * way a released body enters a volume below it; a fall through air is faster.
 */
export const SINK_BLOCKS_PER_TICK = 0.025;

/** Milliseconds per game tick. */
const TICK_MS = 50;

/**
 * **How long a released body may take to reach a volume `depth` blocks below
 * its feet**, bounded by {@link SINK_BLOCKS_PER_TICK}.
 *
 * The measured descent at the measured rate, with half again for a server or a
 * client physics loop running behind wall time on a loaded host, plus one second
 * for the body to reach terminal speed from rest and for the kill tick and the
 * death packet that reports it. The six measured descents of 6.0 blocks took
 * 12.13–12.27 s from release to death; this allows 19.0 s for them.
 */
export function sinkBudgetMs(depth: number): number {
  const ticks = Math.max(0, depth) / SINK_BLOCKS_PER_TICK;
  return Math.ceil(ticks * TICK_MS * 1.5) + 1_000;
}

/**
 * **Could this volume's selector reach a body standing anywhere in `cell`?**
 *
 * The cell-shaped question, asked of the SERVER's rule — not a second reading of
 * it. {@link bodyInVolume} answers about one exact body position; a pathfinder
 * deals in cells, and a body standing in a cell may be anywhere in it, so the
 * position this asks about is the one inside `cell` that comes nearest the
 * volume on each axis. The volume is an interval on every axis and
 * `bodyInVolume` is monotone in the position, so the nearest point is the whole
 * of the question: if it is not matched, nothing in the cell is.
 *
 * This exists because the navigator and the server disagreed by exactly one cell
 * of shell. The exclusion the pathfinder took kept the bot out of the cells
 * INSIDE a lethal volume, while the volume's own selector kills a 0.6-wide body
 * a third of a block past its face. On the gallery, `lethal/west-pit`
 * `[1,63,2]..[3,67,4]` therefore killed the bot at `[3.85, 65.00, 5.14]` — cell
 * `[3,65,5]`, one outside the box and inside the reach — on a walk that had
 * nothing to do with the west pit, and the case that was open at the time (the
 * EAST pit's) had to report a death outside its own volume.
 *
 * Kept out is the safe direction to be generous in: a cell this reports is one
 * some body in it can be killed from, and routing around it costs a detour.
 * `compiler::stake::DeathRegion::holds_no_anchor` is the same rule on the other
 * side, and it is what makes the anchor this bot walks back to a cell the walk
 * is allowed to reach.
 */
export function volumeReachesCell(
  cell: Vec3Tuple,
  box: Box,
  width = PLAYER_WIDTH,
  height = PLAYER_HEIGHT,
): boolean {
  const nearest = (axis: number): number => {
    const mid = (box.lo[axis]! + box.hi[axis]! + 1) / 2;
    return Math.min(Math.max(mid, cell[axis]!), cell[axis]! + 1);
  };
  // `y` is the feet, and feet stand on the cell floor — there is no interval to
  // clamp there, which is why only the horizontal axes are swept.
  return bodyInVolume([nearest(0), cell[1]!, nearest(2)], box, width, height);
}

/**
 * The pathfinder cost that makes a cell impassable. The library treats a step
 * whose total cost exceeds 100 as no move at all (`movements.js`: `if (cost > 100)
 * return`), so anything above it is a refusal rather than a preference.
 */
export const LETHAL_STEP_COST = 1_000;

/**
 * What mineflayer-pathfinder hands an `exclusionAreasStep` callback. For a loaded
 * cell it is a prismarine block with a `position`; for a cell the client has not
 * loaded, `Movements.getBlock` returns a stub with NO `position` (`bot.blockAt`
 * answered null) and `safe: false` — the library's own rule for an unknown cell,
 * under which `safeOrBreak` already costs the step 100, i.e. no move. A diagonal
 * move probes the cells beside its path, so the stub reaches the callback
 * whenever a path grazes the edge of what the client has loaded.
 */
export interface PathfinderCell {
  readonly position?: { readonly x: number; readonly y: number; readonly z: number } | null;
}

/**
 * The exclusion cost of stepping on `block`: {@link LETHAL_STEP_COST} when a
 * declared lethal volume can kill a body standing there
 * ({@link volumeReachesCell}), else 0.
 *
 * A block with no position names no cell, so it is in no volume and costs 0 here;
 * the pathfinder has already walled it as unknown (above). Reading its `x` threw a
 * `TypeError` out of the path search and ended the run.
 */
export function lethalStepCost(
  block: PathfinderCell | null | undefined,
  boxes: readonly Box[],
): number {
  const p = block?.position;
  if (p === undefined || p === null) return 0;
  const cell: Vec3Tuple = [p.x, p.y, p.z];
  return boxes.some((b) => volumeReachesCell(cell, b)) ? LETHAL_STEP_COST : 0;
}

/** Whether two boxes are the same box. */
export function sameBox(a: Box, b: Box): boolean {
  return [0, 1, 2].every((i) => a.lo[i] === b.lo[i] && a.hi[i] === b.hi[i]);
}

/**
 * The exclusion cost of stepping on `block` when `box`'s own cells are a wall:
 * {@link LETHAL_STEP_COST} inside it, 0 elsewhere — the span itself, never
 * widened by a body's reach (that is {@link lethalStepCost}).
 */
export function spanStepCost(block: PathfinderCell | null | undefined, box: Box): number {
  const p = block?.position;
  if (p === undefined || p === null) return 0;
  return inBox([p.x, p.y, p.z], box) ? LETHAL_STEP_COST : 0;
}

/** Every cell of an inclusive box, in a fixed order. */
export function boxCells(box: Box): Vec3Tuple[] {
  const out: Vec3Tuple[] = [];
  for (let x = box.lo[0]; x <= box.hi[0]; x++) {
    for (let y = box.lo[1]; y <= box.hi[1]; y++) {
      for (let z = box.lo[2]; z <= box.hi[2]; z++) {
        out.push([x, y, z]);
      }
    }
  }
  return out;
}

/**
 * The cell of `box` the bot should walk into to die in it: the one nearest `from`
 * **that a body can be in**, ties broken lexicographically so the choice is stable
 * across runs. `undefined` when no cell of the box can hold a body at all.
 *
 * Navigation, not game logic — which cell of a declared box a client approaches is
 * exactly the kind of decision the harness is allowed to make.
 *
 * `canOccupy` is the caller's reading of the world; it defaults to "every cell",
 * which is the pre-existing behaviour and is right for a plan examined with no
 * server in front of it. A declared volume is a BOX, and a box drawn round a
 * hazard routinely swallows part of the wall beside it: the gallery's east pit
 * declares `[21,63,20]..[23,67,24]` and a 4x4x2 structure stands in the corner
 * cell `[21,65,20]`, which is therefore the cell nearest every approach and the
 * one cell of the seventy-five no player can ever stand in. Picked, the walk in
 * drives at a solid block, gives up, and the case reports that the bot stood in
 * the volume and did not die — a sentence about a place a body cannot be.
 */
export function entryCellOf(
  box: Box,
  from: Vec3Tuple,
  canOccupy: (cell: Vec3Tuple) => boolean = () => true,
): Vec3Tuple | undefined {
  const key = (c: Vec3Tuple): readonly number[] => [
    (c[0] - from[0]) ** 2 + (c[1] - from[1]) ** 2 + (c[2] - from[2]) ** 2,
    c[0],
    c[1],
    c[2],
  ];
  return boxCells(box)
    .filter(canOccupy)
    .sort((a, b) => {
      const ka = key(a);
      const kb = key(b);
      for (let i = 0; i < ka.length; i++) {
        if (ka[i]! !== kb[i]!) return ka[i]! - kb[i]!;
      }
      return 0;
    })[0];
}

/** One body the client can see, as the marker rule reads it. */
export interface MarkerCandidate {
  readonly name: string;
  readonly position: { readonly x: number; readonly y: number; readonly z: number };
}

/**
 * The recovery stake's own hardware standing at `anchor`: the `interaction` box a
 * player right-clicks, **paired with the glowing display that says there is
 * something here**.
 *
 * Three properties, and each of them is a defect this replaced.
 *
 * *Nearest, not first.* A client cannot read the entity tag the compiler wrote, so
 * a stake is acquired by proximity — and proximity means the NEAREST candidate,
 * the rule every other interaction step in the harness already uses. Taking
 * whichever body the entity map happened to yield first makes the measured
 * distance a fact about map iteration order: any interaction inside the search
 * radius could be reported as "the stake", 3.6 blocks from the anchor the
 * placement table proved, while the stake itself stood on the anchor exactly.
 *
 * *Paired, not merely accompanied.* The display must stand WITH the interaction,
 * not merely somewhere in the same search radius: the two are summoned at one
 * position by one function, so anything else is a different object vouching for
 * this one.
 *
 * *A rule, not a lookup.* It is here, pure, rather than inside the executor,
 * because what counts as the stake is a reading of the campaign's promise and is
 * exactly the kind of claim that has to be testable without a server.
 */
export function markersAt<T extends MarkerCandidate>(
  bodies: readonly T[],
  displays: readonly MarkerCandidate[],
  anchor: Vec3Tuple,
  searchRadius: number,
  pairRadius: number,
): T[] {
  const at = (c: MarkerCandidate): number =>
    Math.hypot(
      c.position.x - (anchor[0] + 0.5),
      c.position.y - anchor[1],
      c.position.z - (anchor[2] + 0.5),
    );
  return bodies
    .filter((c) => c.name === "interaction" && at(c) <= searchRadius)
    .filter((c) =>
      displays.some(
        (d) =>
          Math.hypot(
            d.position.x - c.position.x,
            d.position.y - c.position.y,
            d.position.z - c.position.z,
          ) <= pairRadius,
      ),
    )
    .sort((a, b) => at(a) - at(b));
}

/**
 * The nearest of {@link markersAt} — the one a player's crosshair would acquire
 * if the pick were decidable at all.
 */
export function markerAt<T extends MarkerCandidate>(
  bodies: readonly T[],
  displays: readonly MarkerCandidate[],
  anchor: Vec3Tuple,
  searchRadius: number,
  pairRadius: number,
): T | undefined {
  return markersAt(bodies, displays, anchor, searchRadius, pairRadius)[0];
}

/**
 * The seat whose cell the player actually respawned on.
 *
 * This is how the harness learns which row of the placement table applies WITHOUT
 * reading the engine's `#cp` bookkeeping: the promise is *"respawn puts the player
 * where the checkpoint in force says"*, so the observed respawn position is both
 * the assertion and the key. `undefined` means the player came back somewhere the
 * campaign never declared — itself a finding.
 *
 * `tolerance` absorbs vanilla's own respawn offset (a spawnpoint lands the player
 * at `cell + (0.5, 0.1, 0.5)`), never a whole block of drift.
 */
export function seatAtRespawn(
  seats: readonly Seat[],
  pos: Vec3Tuple,
  tolerance = 1.5,
): number | undefined {
  let best: number | undefined;
  let bestD = Number.POSITIVE_INFINITY;
  for (const [i, s] of seats.entries()) {
    const d = Math.hypot(pos[0] - (s.cell[0] + 0.5), pos[1] - s.cell[1], pos[2] - (s.cell[2] + 0.5));
    if (d <= tolerance && d < bestD) {
      best = i;
      bestD = d;
    }
  }
  return best;
}

/** The placement table's answer for a death in `volumeId` with `seat` in force. */
export function tableAnchor(
  plan: DeathPlan,
  seat: number,
  volumeId: string,
): Vec3Tuple | undefined {
  const region = plan.regions.findIndex((r) => r.lethal && r.volume === volumeId);
  if (region < 0) return undefined;
  return plan.rows.find((r) => r.seat === seat && r.region === region)?.anchor;
}

/**
 * **One datum this death names**, and the ledger read across the whole loop.
 *
 * There is one of these per stake the campaign's own `on_death` drops, not one
 * per case: a death that forfeits four datums promises four things, and asserting
 * the first stake declared is asserting a quarter of the promise while reporting
 * on all of it. Which quarter is not even decidable from the campaign — it is
 * whichever the plan happens to list first.
 *
 * A stake whose `drop-stake` gate read SHUT is a wager too, with
 * {@link CaseWager.forfeits} false: the campaign promised this death keeps it,
 * and that promise is asserted (the ledger is unchanged across the death) exactly
 * as a forfeit is. Neither half of a conditional promise is a skip.
 */
export interface CaseWager {
  /** The stake id, as the campaign declares it. */
  readonly stake: string;
  /** The currency objective this datum's ledger is kept in. */
  readonly objective: string;
  /** The forfeit rule the campaign declared for it. */
  readonly forfeit: ForfeitRule;
  /**
   * Whether this death forfeits it: its `on_death` gate read OPEN on the server
   * before the death. `false` means the gate read shut and the death keeps it.
   */
  readonly forfeits: boolean;
  /** For a kept datum, the gate term that shut it (from {@link gateVerdict}). */
  readonly keptBecause: string | undefined;
  balanceBefore: number | undefined;
  balanceAfterDeath: number | undefined;
  expectedForfeit: number | undefined;
  balanceAfterCollect: number | undefined;
}

/**
 * A fresh wager record for one stake the death names. `keptBecause` is the shut
 * gate's reason when the death keeps it; absent, the death forfeits it.
 */
export function openWager(stake: StakeRule, keptBecause?: string): CaseWager {
  return {
    stake: stake.id,
    objective: stake.currency.objective,
    forfeit: stake.forfeit,
    forfeits: keptBecause === undefined,
    keptBecause,
    balanceBefore: undefined,
    balanceAfterDeath: undefined,
    expectedForfeit: undefined,
    balanceAfterCollect: undefined,
  };
}

/** One walk into one lethal volume, and everything that was observed of it. */
export interface LethalCase {
  readonly volume: string;
  /** The cell the bot walked into. */
  readonly entryCell: Vec3Tuple;
  /**
   * Every datum this death names — one per stake the campaign's `on_death`
   * drops whose gate could be read, in the plan's own order, each forfeited or
   * kept as its gate read. Empty for a death that names no stake.
   */
  readonly wagers: CaseWager[];
  /**
   * Whether the body was ever OBSERVED with its feet inside the declared volume.
   *
   * Nothing recorded this before, and the surviving verdict said "the bot stood
   * inside the declared lethal volume and did NOT die" whether or not it had.
   * "The volume did not kill what was in it" and "nothing was ever in it" are
   * different findings with different owners, and only one of them is about the
   * delve.
   */
  enteredVolume: boolean;
  died: boolean;
  deathPos: Vec3Tuple | undefined;
  /** Whether the volume's own promised line reached this player. */
  wordingSeen: boolean;
  respawnPos: Vec3Tuple | undefined;
  respawnSeat: string | undefined;
  expectedAnchor: Vec3Tuple | undefined;
  markerPos: Vec3Tuple | undefined;
  /**
   * **How many recovery-stake markers stood at the anchor**, not whether one did.
   *
   * A marker is a PLACE, so a death that forfeits four datums leaves ONE
   * `minecraft:interaction` there and counts its four wagers in the ledger. Two
   * boxes at one cell are `1.0 x 2.0` and coincident: every pick ray enters them
   * at the same distance, the client resolves the tie by entity iteration order,
   * and which one answers a right-click is not decidable from the campaign at all.
   * A bot that took "the nearest interaction" could never see that — it acquires
   * by proximity and a tie has no nearest — so the count is what has to be
   * recorded.
   */
  markersFound: number;
  walkedBack: boolean;
  collectClicks: number;
  markerRetired: boolean;
  /**
   * Stakes whose gate could not be READ. Each is a failure: nothing was
   * established about whether the forfeit was promised, so nothing may be
   * asserted about whether it happened.
   */
  readonly gateUnread: { stake: string; why: string }[];
  /** A step that could not be attempted at all, with the reason. */
  abandoned: string | undefined;
  /**
   * **Why the walk TO the volume ended the case before the volume was judged** —
   * a death on the way, or a wave met on the way that could not be staged away.
   *
   * Its own field because it is its own finding: a death on the approach is a
   * verdict on the walk, and reported as a death "outside the volume's reach" it
   * read as a sentence about the volume.
   */
  approachFailure: string | undefined;
  /**
   * **Why the walk BACK to the stake ended before it arrived because of what it
   * met** — a death on the way, or a re-seated wave that could not be staged away.
   * Not a verdict on where the stake was placed, which is what a walk back that
   * simply could not be made is.
   */
  walkBackFailure: string | undefined;
  /**
   * **Why a staged volume was not entered** (spec-0088 §8): its gate read shut
   * when the case opened, with the term that shut it. Not a failure and never a
   * pass — the volume was not exercised, and the binding says so.
   */
  notLiveAtCase: string | undefined;
  /**
   * **Why a volume the content deals was not walked into** (spec-0148 §10):
   * the engine kills nobody there, and whether the campaign's own line kills
   * a body is the content's. Not a failure and never a pass — the volume was
   * not exercised, and the binding counts it apart.
   */
  dealtByContent: string | undefined;
  /**
   * **Where in the run the case ran**: after which critical-path step, or
   * after the whole path. A volume is tried at the earliest step boundary from
   * which it is live and its near lip can be walked to, so a volume the story
   * later closes off is still exercised where the party can reach it.
   */
  at: string | undefined;
}

/** A fresh case record for a walk into `volume`. */
export function openLethalCase(
  volume: LethalVolume,
  entryCell: Vec3Tuple,
  stakes: readonly StakeRule[],
): LethalCase {
  return {
    volume: volume.id,
    entryCell,
    wagers: stakes.map((s) => openWager(s)),
    enteredVolume: false,
    died: false,
    deathPos: undefined,
    wordingSeen: false,
    respawnPos: undefined,
    respawnSeat: undefined,
    expectedAnchor: undefined,
    markerPos: undefined,
    markersFound: 0,
    walkedBack: false,
    collectClicks: 0,
    markerRetired: false,
    gateUnread: [],
    abandoned: undefined,
    approachFailure: undefined,
    walkBackFailure: undefined,
    notLiveAtCase: undefined,
    dealtByContent: undefined,
    at: undefined,
  };
}

/**
 * Every stake this death drops, in the plan's own order.
 *
 * `on_death`'s own declaration decides — never "the first one declared" — so a
 * campaign whose death drops three of its five stakes is asserted against exactly
 * those three.
 */
export function stakesDropped(plan: DeathPlan): StakeRule[] {
  const dropped = new Set(plan.dropsStake.map((d) => d.stake));
  return plan.stakes.filter((s) => dropped.has(s.id));
}

/**
 * **The near lip of a volume: the reachable cell the placement table proved
 * nearest it**, over every row the table holds for it.
 *
 * The table is keyed on (death region, respawn seat), so one volume has a row per
 * seat and those rows do not agree: vesperhold's `lethal/undertide` is anchored at
 * `[31, 68, 78]` from three of its six seats, at `[35, 80, 79]` from another and at
 * `[9, 66, 79]` from the entry spawn — twenty-six blocks across the map. Taking
 * "the first row for this volume" therefore took the ENTRY seat's anchor whatever
 * seat was in force, and the approach became a cross-map walk through live
 * encounters to a place that is not this volume's lip at all. On the gallery every
 * seat agrees on one anchor, so nothing there could ever have shown it.
 *
 * Nearest is measured to the volume's own box, which is the question the phrase
 * "near lip" asks; ties break lexicographically so the choice is stable across runs
 * (ADR-0006). This is navigation, not adjudication — where the stake must LAND is
 * still {@link tableAnchor}, keyed on the seat the bot actually respawned at.
 */
export function nearLip(plan: DeathPlan, volume: string): Vec3Tuple | undefined {
  const box = plan.volumes.find((v) => v.id === volume)?.region;
  if (box === undefined) return undefined;
  const key = (c: Vec3Tuple): readonly number[] => [
    [0, 1, 2].reduce((n, i) => {
      const d = Math.max(box.lo[i]! - c[i]!, 0, c[i]! - box.hi[i]!);
      return n + d * d;
    }, 0),
    c[0],
    c[1],
    c[2],
  ];
  return plan.rows
    .filter((r) => plan.regions[r.region]?.volume === volume)
    .map((r) => r.anchor)
    .sort((a, b) => {
      const ka = key(a);
      const kb = key(b);
      for (let i = 0; i < ka.length; i++) {
        if (ka[i]! !== kb[i]!) return ka[i]! - kb[i]!;
      }
      return 0;
    })[0];
}

/**
 * The gate the campaign's `on_death` reaches `stake` under, or `undefined` when
 * the bundle never drops it at all.
 */
export function dropOf(plan: DeathPlan, stake: string): StakeDrop | undefined {
  return plan.dropsStake.find((d) => d.stake === stake);
}

/** Distance from a float position to a block cell's centre-of-floor. */
function distToCell(pos: Vec3Tuple, cell: Vec3Tuple): number {
  return Math.hypot(pos[0] - (cell[0] + 0.5), pos[1] - cell[1], pos[2] - (cell[2] + 0.5));
}

/**
 * Turn one case's observations into the failures they represent.
 *
 * Every clause is a promise the DSL made, stated as the reader will have to act on
 * it. Nothing here consults the emitter, and nothing is conditional on a feature
 * being "wired": a case that was abandoned says so and is a failure, because a
 * stage that cannot run is not a stage that passed.
 */
export function lethalCaseFailures(t: LethalCase, markerTolerance = 0.75): string[] {
  const out: string[] = [];
  // A staged volume whose gate read shut was not entered: nothing was observed,
  // so nothing is asserted. The binding counts it apart, and the stage states it.
  if (t.notLiveAtCase !== undefined || t.dealtByContent !== undefined) return out;
  const where = `[${t.entryCell.join(", ")}]`;
  // Before anything about the death: a gate nobody could read leaves the whole
  // question of what this death promised unestablished, and an unestablished
  // promise is never a promise kept.
  for (const g of t.gateUnread) {
    out.push(
      `${t.volume}: whether this death forfeits \`${g.stake}\` could not be established — ${g.why}. ` +
        `Nothing may be asserted about a forfeit whose own promise was never read`,
    );
  }
  if (t.approachFailure !== undefined) {
    out.push(
      `${t.volume}: the APPROACH to the volume failed, so the volume was never judged — ` +
        `${t.approachFailure}. This is a verdict on the walk to the volume, never on the volume`,
    );
    return out;
  }
  if (t.abandoned !== undefined) {
    out.push(`${t.volume}: the death loop could not be exercised — ${t.abandoned}`);
    return out;
  }
  if (!t.died) {
    out.push(
      t.enteredVolume
        ? `${t.volume}: the bot stood inside the declared lethal volume at ${where} and did NOT die. ` +
          `A lethal volume is the one thing in the engine whose entire contract is that entering ` +
          `it kills; nothing downstream of the death edge can be true if this is false`
        : `${t.volume}: the bot was never OBSERVED inside the declared lethal volume — it was ` +
          `driving at ${where} and its feet never got there, so this volume was not exercised ` +
          `and nothing has been established about whether it kills. A stage that could not ` +
          `enter is not a stage that passed, and the fault is the walk in, not the volume`,
    );
    return out;
  }
  if (!t.wordingSeen) {
    out.push(
      `${t.volume}: the player died in the volume and the line it PROMISES never reached them. ` +
        `A volume with no words is a player who dies with no idea why — the wording is a ` +
        `required field precisely because there is no default that could be right`,
    );
  }
  // EVERY datum this death names, not the first one declared. A death that
  // takes four things promises four things, and a death whose gate keeps a datum
  // promises that too.
  for (const w of t.wagers) {
    if (w.balanceBefore !== undefined && !forfeitObservable(w)) {
      out.push(
        `${t.volume}: the forfeit of \`${w.stake}\` was UNBOUND — \`${w.objective}\` held ` +
          `${w.balanceBefore} when the death was taken, so the promised forfeit ` +
          `(${w.forfeits ? w.forfeit.kind : "kept"}) could only be observed as ${promisedForfeit(w, w.balanceBefore)}. ` +
          `A forfeit, a stake and a collection asserted over an empty purse read the same ` +
          `whether the engine took anything or not; the stage stages a known balance before ` +
          `the death, and a case where that did not hold is not a pass`,
      );
    }
    if (w.balanceBefore === undefined || w.balanceAfterDeath === undefined) {
      out.push(
        `${t.volume}: the currency ledger \`${w.objective}\` (stake \`${w.stake}\`) could not be ` +
          `read across the death, so the declared forfeit was never checked — an unread ledger ` +
          `is not a matched one`,
      );
      continue;
    }
    const expected = w.balanceBefore - (w.expectedForfeit ?? 0);
    if (w.balanceAfterDeath !== expected) {
      out.push(
        w.forfeits
          ? `${t.volume}: the death took the wrong amount for \`${w.stake}\`. \`${w.objective}\` was ` +
              `${w.balanceBefore} before and ${w.balanceAfterDeath} after; the campaign's declared ` +
              `forfeit rule says it should be ${expected} (a forfeit of ${w.expectedForfeit ?? 0})`
          : `${t.volume}: the death took from \`${w.stake}\`, which its \`on_death\` gate keeps — ` +
              `${w.keptBecause ?? "the gate read shut"}. \`${w.objective}\` was ${w.balanceBefore} ` +
              `before and ${w.balanceAfterDeath} after; a death whose \`drop-stake\` gate is shut ` +
              `promises to leave the purse at ${expected}`,
      );
    }
  }
  if (t.respawnSeat === undefined) {
    out.push(
      `${t.volume}: the player respawned at ` +
        `${t.respawnPos ? `[${t.respawnPos.map((n) => n.toFixed(2)).join(", ")}]` : "an unknown position"} ` +
        `— not at any respawn seat this campaign declares. \`/spawnpoint\` is only a hint and ` +
        `vanilla silently falls back to world spawn, so a wrong seat here is the softlock the ` +
        `re-seat exists to prevent`,
    );
  }
  // The place half of the loop belongs to the datums this death FORFEITS: a
  // death that keeps every datum leaves nothing anywhere.
  const forfeited = t.wagers.filter((w) => w.forfeits);
  if (forfeited.length === 0) return out;
  if (t.expectedAnchor === undefined) {
    out.push(
      `${t.volume}: the placement table has NO row for this (death region, respawn seat) pair, ` +
        `so the build never said where the stake should land — the runtime lookup has nothing ` +
        `to be right about`,
    );
    return out;
  }
  const anchor = `[${t.expectedAnchor.join(", ")}]`;
  if (t.markerPos === undefined) {
    out.push(
      `${t.volume}: no recovery stake stands at ${anchor}, the anchor the compile-time ` +
        `placement table chose for this death. The purse was taken and left nowhere`,
    );
    return out;
  }
  // **One place, one box.** A death leaves its wagers at ONE position — the
  // placement table is keyed on (respawn seat, death region) and never on the
  // stake, and a death on ordinary ground leaves the stake where the player fell
  // — so the hardware there is one `minecraft:interaction` however many datums
  // were forfeited. Two of them at one cell are coincident `1.0 x 2.0` boxes: any
  // pick ray enters both at the same distance and the client resolves the tie by
  // entity iteration order, so which one answers a right-click is not decidable
  // from the campaign at all. A player then presses a purse and gets part of it,
  // or none, depending on which box the client happened to pick.
  if (t.markersFound > 1) {
    out.push(
      `${t.volume}: ${t.markersFound} recovery-stake markers stand at ${anchor}, and one death ` +
        `leaves ONE place. Their \`minecraft:interaction\` boxes are 1.0 x 2.0 at the same cell ` +
        `centre and therefore coincident: every pick ray enters them at the same distance, the ` +
        `client resolves the tie by entity iteration order, and which of them answers a ` +
        `right-click is not decidable from the campaign at all. The player presses their purse ` +
        `and gets whichever wager the tie fell to. The ${forfeited.length} datum(s) this death ` +
        `forfeited belong in the per-player ledger at one marker, not in a marker each`,
    );
  }
  // Under three quarters of a block, because a stake placed at the anchor the
  // table chose stands at its exact centre (`stk_put_<n>` positions at
  // `cell + 0.5`, measured drift 0.00) — while the failure this catches is the
  // marker landing on the NEXT cell, one block away. A tolerance of a whole block
  // would let the degenerate "leave it where you fell" branch pass as the
  // projected one, which is the entire difference the placement rule exists for.
  const drift = distToCell(t.markerPos, t.expectedAnchor);
  if (drift > markerTolerance) {
    out.push(
      `${t.volume}: the recovery stake stands at ` +
        `[${t.markerPos.map((n) => n.toFixed(2)).join(", ")}], ${drift.toFixed(2)} blocks from ` +
        `${anchor} — the anchor the compile-time placement table proved reachable and safe. ` +
        `Every proof about where a stake may stand is about that cell, not this one`,
    );
  }
  if (!t.walkedBack && t.walkBackFailure !== undefined) {
    out.push(
      `${t.volume}: the WALK BACK to the stake at ${anchor} failed on what it met, so the ` +
        `collection was never judged — ${t.walkBackFailure}. This is a verdict on the walk ` +
        `back, never on where the stake was placed`,
    );
    return out;
  }
  if (!t.walkedBack) {
    out.push(
      `${t.volume}: the walk back from the respawn seat to the stake at ${anchor} could not be ` +
        `made. The placement rule's whole premise is that the anchor is on the route the player ` +
        `must come back along`,
    );
    return out;
  }
  // EVERY datum comes back, from ONE press. The place is offered to every stake
  // the death left a wager at, so a collection that restores one datum and leaves
  // the others short is a collection that lost the rest of the purse.
  for (const w of t.wagers) {
    if (w.balanceAfterCollect === undefined) {
      out.push(
        `${t.volume}: the ledger \`${w.objective}\` (stake \`${w.stake}\`) could not be read ` +
          `after collecting the stake`,
      );
      continue;
    }
    if (w.balanceBefore !== undefined && w.balanceAfterCollect !== w.balanceBefore) {
      out.push(
        `${t.volume}: collecting the stake did not return exactly what the death took from ` +
          `\`${w.stake}\`. \`${w.objective}\` was ${w.balanceBefore} before the death and ` +
          `${w.balanceAfterCollect} after ${t.collectClicks} right-click(s) in one tick; it must ` +
          `be ${w.balanceBefore} — more means the collection is not idempotent, less means the ` +
          `stake short-changed the player. One press at one place gives back every datum that ` +
          `death forfeited there`,
      );
    }
  }
  if (!t.markerRetired) {
    out.push(
      `${t.volume}: every wager at ${anchor} was collected and the hardware is still standing ` +
        `there. A collected stake that does not vanish is an affordance that answers a click ` +
        `with nothing, forever — and a place nobody holds a wager at is a place the engine ` +
        `retires`,
    );
  }
  return out;
}

/** What the whole stage examined — printed even when it examined nothing. */
export interface DeathLoopBinding {
  /** Lethal volumes the campaign declares. */
  readonly declaredVolumes: number;
  /** Volumes this run actually walked into. */
  readonly volumesEntered: number;
  /** Player deaths this run OBSERVED. */
  readonly deathsObserved: number;
  /**
   * **Datums the campaign promised across these cases** — one per stake every
   * declared volume's death can drop, before any gate is read. The denominator
   * {@link DeathLoopBinding.datumsExamined} and
   * {@link DeathLoopBinding.datumsKept} are read against.
   */
  readonly datumsPromised: number;
  /** Recovery stakes this run examined at a table anchor. */
  readonly stakesExamined: number;
  /**
   * **Datums this run read across a whole death loop** — a forfeited datum whose
   * ledger was read both after the death and after the collection, or a kept one
   * whose ledger was read after the death.
   *
   * Distinct from {@link stakesExamined}, which counts PLACES. A death that
   * forfeits four datums leaves one place, so a run reporting one examined stake
   * and one examined datum has asserted a quarter of what that death promised
   * while looking exactly as green as a run that asserted all of it.
   */
  readonly datumsExamined: number;
  /**
   * **Datums the campaign's own `on_death` gate KEPT** across these cases — a
   * conditional `drop-stake` whose gate read shut. Each is asserted unchanged
   * across its death; counted apart so a reader can tell "four forfeits proved"
   * from "two forfeits and two keeps proved".
   */
  readonly datumsKept: number;
  /**
   * **Forfeited datums read across the whole loop** — death, walk back and
   * collection. The recovery half's own count: a run that only ever saw kept
   * datums has proved no forfeit, no placement and no collection.
   */
  readonly forfeitsExamined: number;
  /** Respawns matched to a declared seat. */
  readonly seatsMatched: number;
  /** Walk-back legs completed. */
  readonly walksBack: number;
  /** Declared volumes live from a story stage (spec-0088). */
  readonly stagedVolumes: number;
  /** Of those, the ones whose gate read open when their case opened. */
  readonly stagedLiveAtCase: number;
}

/**
 * Whether a wager's promise was read through: a forfeited datum across the death
 * AND the collection, a kept one across the death (nothing was left to collect).
 */
export function wagerExamined(w: CaseWager): boolean {
  if (w.balanceAfterDeath === undefined) return false;
  return !w.forfeits || w.balanceAfterCollect !== undefined;
}

/** Count what a set of cases examined. */
export function deathLoopBinding(
  plan: DeathPlan,
  cases: readonly LethalCase[],
): DeathLoopBinding {
  const staged = new Set(plan.volumes.filter(volumeIsStaged).map((v) => v.id));
  return {
    declaredVolumes: plan.volumes.length,
    volumesEntered: cases.filter((t) => t.notLiveAtCase === undefined && t.dealtByContent === undefined)
      .length,
    deathsObserved: cases.filter((t) => t.died).length,
    datumsPromised: datumsPromised(plan),
    stakesExamined: cases.filter((t) => t.markerPos !== undefined).length,
    datumsExamined: cases.flatMap((t) => t.wagers).filter(wagerExamined).length,
    datumsKept: cases.flatMap((t) => t.wagers).filter((w) => !w.forfeits).length,
    forfeitsExamined: cases
      .flatMap((t) => t.wagers)
      .filter((w) => w.forfeits && wagerExamined(w)).length,
    seatsMatched: cases.filter((t) => t.respawnSeat !== undefined).length,
    walksBack: cases.filter((t) => t.walkedBack).length,
    stagedVolumes: staged.size,
    stagedLiveAtCase: cases.filter((t) => staged.has(t.volume) && t.notLiveAtCase === undefined)
      .length,
  };
}

/**
 * The findings a binding count is, on its own.
 *
 * playtest-methodology rule 1: **a zero binding is a finding, not a pass.** The
 * island's combat floor gate examined zero enemies for nineteen rounds and was
 * green every time; this is the clause that stops the same thing happening to the
 * one mechanic a souls-shaped delve is entirely made of.
 */
export function deathLoopBindingFailures(b: DeathLoopBinding): string[] {
  const out: string[] = [];
  if (b.volumesEntered === 0) {
    out.push(
      `the death-loop stage entered ZERO of ${b.declaredVolumes} declared lethal volume(s): it ` +
        `examined nothing, and an empty examination is a finding, never a pass`,
    );
    return out;
  }
  if (b.deathsObserved === 0) {
    out.push(
      `the death-loop stage entered ${b.volumesEntered} lethal volume(s) and observed ZERO ` +
        `player deaths — every assertion downstream of the death edge is therefore unbound`,
    );
  }
  // The stake half, on its own denominator. A campaign whose every `drop-stake`
  // is gated shut by the time this stage runs declares a recovery loop the bot
  // tier never exercises — the unrun vacuity mode, and it is a finding about the
  // campaign, never a quiet pass. The gate that withheld each one is named in the
  // cases, so the reader is not left to guess which.
  if (b.datumsPromised > 0 && b.forfeitsExamined === 0) {
    out.push(
      `the death-loop stage examined ZERO of the ${b.datumsPromised} datum(s) this campaign's ` +
        `deaths can forfeit as a forfeit (${b.datumsKept} kept by their own \`on_death\` gate): the ` +
        `whole recovery-stake half of the loop — forfeit, placement, walk back, collection — was ` +
        `never exercised, and an empty examination is a finding, never a pass`,
    );
  }
  return out;
}

/**
 * The datums a run PROMISED to examine — every stake every declared volume's
 * death drops.
 *
 * Reported beside {@link DeathLoopBinding.datumsExamined} so a run that asserted
 * one of four is legible as such from outside. A count that equals its own
 * population is a measurement; one that does not is a finding.
 */
export function datumsPromised(plan: DeathPlan): number {
  return plan.volumes.length * stakesDropped(plan).length;
}

/**
 * **How many of the declared lethal volumes the stage exercised** — a case
 * that saw the bot die inside the volume — over how many the build declares,
 * with where each case ran and why each other volume was not exercised. A
 * declared volume with no case at all is named in `untried`: the stage never
 * skips a volume silently.
 */
export interface DeathLoopCoverage {
  readonly exercised: number;
  readonly declared: number;
  readonly untried: readonly string[];
  readonly line: string;
}

/** {@link DeathLoopCoverage} of `cases` against the volumes `volumes` names. */
export function deathLoopCoverage(
  volumes: readonly string[],
  cases: readonly LethalCase[],
): DeathLoopCoverage {
  const byVolume = new Map<string, LethalCase>();
  for (const t of cases) if (!byVolume.has(t.volume)) byVolume.set(t.volume, t);
  const exercisedIds = volumes.filter((v) => byVolume.get(v)?.died === true);
  const untried = volumes.filter((v) => !byVolume.has(v));
  const why = (t: LethalCase): string =>
    t.notLiveAtCase !== undefined
      ? `not live (${t.notLiveAtCase})`
      : t.dealtByContent !== undefined
        ? `dealt by content (${t.dealtByContent})`
        : (t.abandoned ?? t.approachFailure ?? (t.enteredVolume ? "entered and survived" : "never entered"));
  const notExercised = volumes
    .filter((v) => byVolume.has(v) && !exercisedIds.includes(v))
    .map((v) => {
      const t = byVolume.get(v)!;
      return `${v}${t.at === undefined ? "" : ` ${t.at}`}: ${why(t)}`;
    });
  const parts = [
    `exercised ${exercisedIds.length} of ${volumes.length} declared lethal volume(s)` +
      (exercisedIds.length > 0
        ? `: ${exercisedIds
            .map((v) => {
              const at = byVolume.get(v)!.at;
              return at === undefined ? v : `${v} ${at}`;
            })
            .join(", ")}`
        : ""),
    ...(notExercised.length > 0 ? [`not exercised: ${notExercised.join("; ")}`] : []),
    ...(untried.length > 0 ? [`never tried: ${untried.join(", ")}`] : []),
  ];
  return {
    exercised: exercisedIds.length,
    declared: volumes.length,
    untried,
    line: `[death-loop] ${parts.join("; ")}`,
  };
}

/** What the run knows about the death-loop stage when it writes the report. */
export interface DeathLoopStageInput {
  /** Whether this run meant to run the stage at all. */
  readonly enabled: boolean;
  /** Why not, when it did not mean to. */
  readonly disabledReason: string;
  /** Whether the critical path completed, which is what the stage runs after. */
  readonly pathProven: boolean;
  /** What ended the run once the path was proven, if anything did. */
  readonly interruption: string | undefined;
  /** {@link Executor.deathLoopSkipReason}: why the stage entered nothing. */
  readonly skipReason: string | undefined;
  readonly binding: DeathLoopBinding | undefined;
  readonly cases: readonly LethalCase[];
  /** How many of {@link cases} ran to their own end. */
  readonly casesFinished: number;
  /** The declared lethal volumes, by id, in the plan's order. */
  readonly volumes: readonly string[];
}

/**
 * **The death-loop stage's row of the run report**, which says what happened.
 *
 * Three different runs, and a row for each that is true of it:
 *
 *   * the critical path did not complete — the stage runs after it, so it was
 *     never reached, and nothing about dying is proven either way;
 *   * the path completed and something ended the run DURING the stage — the
 *     wall-clock budget, a crash. The stage was entered, so it ran, and it did
 *     not finish: that is its failure, stated with how far it had got. The cases
 *     it finished are judged; the one the interruption cut off is not, because a
 *     verdict about a case that was stopped halfway (the bot "never got in", the
 *     stake "was never walked back to") is a verdict about the interruption.
 *     Reporting this run as "the critical path failed" put a sentence in the
 *     report its own `death_loop` block contradicted;
 *   * the path completed and the stage ran to its end — judged whole.
 */
export function deathLoopStage(i: DeathLoopStageInput): StageResult {
  if (!i.enabled) {
    return { stage: "death-loop", ran: false, passed: false, findings: [i.disabledReason], failures: [] };
  }
  if (!i.pathProven) {
    return {
      stage: "death-loop",
      ran: false,
      passed: false,
      findings: [
        i.cases.length === 0
          ? "the critical path failed, so the death loop was never reached — nothing " +
            "about dying is proven or disproven by this run"
          : `the critical path failed, so the death loop was never finished — ` +
            `${i.cases.length} case(s) ran at step boundaries before it did and are not ` +
            `judged; nothing about dying is proven or disproven by this run`,
      ],
      failures: [],
    };
  }
  const finished = i.interruption === undefined ? i.cases : i.cases.slice(0, i.casesFinished);
  const coverage = deathLoopCoverage(i.volumes, i.cases);
  const failures = [
    // Every declared volume is tried once, at a step boundary or after the
    // path; one with no case was skipped, and a skip is never silent.
    ...(i.interruption === undefined
      ? coverage.untried.map(
          (v) => `${v} is a declared lethal volume and the stage never tried it`,
        )
      : []),
    ...(i.interruption === undefined
      ? i.binding
        ? deathLoopBindingFailures(i.binding)
        : []
      : [
          `the death-loop stage was entered and did not finish: ${i.interruption}. It had ` +
            `entered ${i.binding?.volumesEntered ?? i.cases.length} of ` +
            `${i.binding?.declaredVolumes ?? "?"} declared lethal volume(s) and finished ` +
            `${finished.length} case(s) when it stopped; nothing about a case it did not ` +
            `finish is asserted either way`,
        ]),
    ...finished.flatMap((t) => lethalCaseFailures(t)),
  ];
  // A staged volume shut at its case was not exercised. Stated per volume —
  // a `forbids_flags` volume is the common case, its flag set by the time the
  // path completes — and never counted as a pass.
  const notLive = i.cases
    .filter((t) => t.notLiveAtCase !== undefined)
    .map(
      (t) =>
        `${t.volume} is live from a story stage and was not live at its case — ` +
        `${t.notLiveAtCase}; it was not entered, so this run exercised none of it`,
    );
  // A volume the content deals was not walked into: the engine kills nobody
  // there. Stated per volume, and never counted as a pass.
  const byContent = i.cases
    .filter((t) => t.dealtByContent !== undefined)
    .map((t) => `${t.volume} is dealt by content and was not walked into — ${t.dealtByContent}`);
  return {
    stage: "death-loop",
    ran: true,
    passed: failures.length === 0,
    findings: [
      coverage.line,
      ...(i.skipReason === undefined
        ? []
        : [`the stage stopped before entering any volume — ${i.skipReason}`]),
      ...notLive,
      ...byContent,
    ],
    failures,
  };
}
