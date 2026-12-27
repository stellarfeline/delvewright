// The MUSTER: what the delve declared a wave to be, checked against the bodies
// the server actually seated.
//
// ## What a combat step is for
//
// The ladder does not fight. At a combat encounter it verifies MECHANISM — the
// wave spawned as declared, the kill wiring fired, the re-seat re-seated, dying
// is safe — and nothing about whether the fight can be won. Whether a delve is
// too hard or too easy is the owner's playtest hour, not a number a bot can
// produce.
//
// Of those, "the wave spawned as declared" is the one nothing looked at. A wave
// mob's `max_health`, `attack_damage`, `equipment` and `name` go into a single
// `summon` line and were never read back. The pinned server silently drops NBT it
// does not recognise — it has done so twice here, on `HandItems` and on the
// legacy `PatrolTarget` compound — so a declaration that never reaches the body
// produces a delve that boots, plays, and is not the document.
//
// The compiler emits the probe (`crates/delvec/src/compiler/muster.rs`) and this
// module reads it. Every number crosses the anchored chat channel as a
// fixed-point integer, exactly like the census; every identity fact (a name, an
// item in a slot) is a bit the server itself set by answering `execute if data`,
// so no player-visible text is ever parsed.
//
// Pure: parsing, comparison and verdicts. The executor supplies the bot.

import type { MusterPlan, MusterProfile, MusterType } from "./combat.ts";

/** A signed integer field as it appears on the wire. */
const INT = "(-?[0-9]+)";
const WAVE = "(wave\\/[a-z0-9]+(?:-[a-z0-9]+)*)";
const CAMPAIGN = "([a-z0-9]+(?:-[a-z0-9]+)*)";

const SUMMARY_RE = new RegExp(`^\\[dw:muster ${CAMPAIGN} ${WAVE} ${INT} ${INT} ${INT}\\]$`);
const BODY_RE = new RegExp(
  `^\\[dw:musterbody ${CAMPAIGN} ${WAVE} ${INT} ${INT} ${INT} ${INT} ${INT} ${INT} ${INT} ${INT} ${INT} ${INT} ${INT} ${INT}\\]$`,
);

/** The line that closes one muster of one wave. */
export interface MusterSummary {
  readonly campaignId: string;
  readonly wave: string;
  /** Server-side counter; strictly increasing per muster. */
  readonly seq: number;
  /** Bodies of a DECLARED entity kind that the probe read. */
  readonly counted: number;
  /** Bodies carrying the wave's tag at all. Above `counted` means the wave
   * seated something of a kind it never declared. */
  readonly tagged: number;
}

/** One live body's reading. Attributes are raw fixed-point, at the plan's scale. */
export interface MusterBody {
  readonly campaignId: string;
  readonly wave: string;
  readonly seq: number;
  /** Index into the plan's `types`. */
  readonly typeIndex: number;
  /** Which of that kind's declared identity facts hold on this body. */
  readonly mask: number;
  readonly maxHealth: number;
  readonly armor: number;
  readonly armorToughness: number;
  readonly movementSpeed: number;
  /** The plan's `unread` sentinel where the probe did not ask. */
  readonly attackDamage: number;
  readonly followRange: number;
  readonly scale: number;
  readonly knockbackResistance: number;
  /**
   * What the body actually swings with, weapon modifiers included — telemetry,
   * compared against nothing. A Guard declared `attack_damage: 6.0` hits for 11.0
   * with its iron sword, and until this reading no artifact said so.
   */
  readonly attackDamageEffective: number;
}

/** Parse one chat line as a muster summary, or `undefined`. Whole-line, strict. */
export function parseMusterSummary(line: string): MusterSummary | undefined {
  const m = SUMMARY_RE.exec(line);
  if (!m) return undefined;
  return {
    campaignId: m[1]!,
    wave: m[2]!,
    seq: Number(m[3]),
    counted: Number(m[4]),
    tagged: Number(m[5]),
  };
}

/** Parse one chat line as a muster body reading, or `undefined`. */
export function parseMusterBody(line: string): MusterBody | undefined {
  const m = BODY_RE.exec(line);
  if (!m) return undefined;
  return {
    campaignId: m[1]!,
    wave: m[2]!,
    seq: Number(m[3]),
    typeIndex: Number(m[4]),
    mask: Number(m[5]),
    maxHealth: Number(m[6]),
    armor: Number(m[7]),
    armorToughness: Number(m[8]),
    movementSpeed: Number(m[9]),
    attackDamage: Number(m[10]),
    followRange: Number(m[11]),
    scale: Number(m[12]),
    knockbackResistance: Number(m[13]),
    attackDamageEffective: Number(m[14]),
  };
}

/** What one muster established, and what it could not. */
export interface MusterVerdict {
  readonly wave: string;
  /** Declared facts this probe put a question to — the binding count. Zero is a
   * finding in its own right unless the wave declares nothing. */
  readonly checked: number;
  /** Bodies the probe read. */
  readonly read: number;
  /** Bodies the plan says the wave seats. */
  readonly declared: number;
  /** Bodies that matched a declared stack in every checked respect. */
  readonly matched: number;
  /**
   * Declarations the live bodies CONTRADICT — a shipped delve that is not the
   * document. These red the run: a number nobody can see is wrong is the exact
   * defect this probe exists for.
   */
  readonly failures: readonly string[];
  /**
   * What the probe could not establish, which is a different fact: a probe that
   * never answered. Nothing of the wave standing is a failure, not this.
   */
  readonly findings: readonly string[];
}

/** One declared body slot awaiting an observation. */
interface Slot {
  readonly profile: MusterProfile;
  readonly type: MusterType;
  taken: boolean;
}

/**
 * The party size a scaling wave's seating was measured at, as the muster reads
 * it beside its probe. `size` is the holder's value, or `undefined` when the
 * server did not state it; `cap` is how many players the run itself puts in the
 * world (1 alone, the walker and its members in a party run).
 */
export interface SeatedParty {
  readonly size: number | undefined;
  readonly cap: number;
}

/** Bodies of `profile` a seating for `n` players meets (spec-0134 §4). */
export function stackCount(profile: MusterProfile, n: number): number {
  return profile.count + (profile.perPlayer ?? 0) * (n - 1);
}

/**
 * Compare what the server seated against what the campaign declared.
 *
 * Matching is by MULTISET, never by position: a live body carries no memory of
 * which declared stack it came from, and a wave may seat two stacks of one kind
 * that differ only in name (`wave/drowned-choir`). So each observation claims an
 * unclaimed declared slot it satisfies exactly; what is left over on either side
 * is the finding, diagnosed against the nearest slot of the same kind so the
 * reader is told WHICH declared fact is missing rather than that something is.
 *
 * `credited` is the census's count of this seating's bodies the PARTY has felled
 * (`#wcred_<wave>`, zeroed by `spawn_<wave>`), read beside the muster. A body the
 * muster cannot read because the party already took it is a different fact from a
 * body the server never seated — the first is the run removing a body it owed a
 * reading, the second is the delve — and a short count is reported as whichever
 * it is. It is never subtracted from the shortfall: a body nobody read is a
 * declaration nobody checked, whoever removed it. `undefined` when the census did
 * not answer; the seating line then says it cannot tell.
 */
export function verifyMuster(
  plan: MusterPlan,
  summary: MusterSummary,
  bodies: readonly MusterBody[],
  credited?: number,
  party: SeatedParty = { size: 1, cap: 1 },
): MusterVerdict {
  const findings: string[] = [];
  // A wave that scales with the party (spec-0134 §4) seats `base + per_player ×
  // (n − 1)` per stack for the `n` players its spawn counted, which the spawn
  // wrote to the plan's holder. The count is judged at that `n`, and `n` itself
  // is judged: at least one, and no more players than the run put in the world.
  let n = 1;
  if (plan.partySize !== undefined) {
    if (party.size === undefined) {
      findings.push(
        `${plan.probe}: the party size this seating was measured at (\`${plan.partySize}\`) was ` +
          `not read, so how many bodies a party meets cannot be judged — judged as one player's`,
      );
    } else if (!Number.isInteger(party.size) || party.size < 1 || party.size > party.cap) {
      findings.push(
        `${plan.probe}: the seating states it was measured for ${party.size} player(s) ` +
          `(\`${plan.partySize}\`), and this run puts 1 to ${party.cap} in the world — ` +
          `judged as one player's`,
      );
    } else {
      n = party.size;
    }
  }
  const declared = plan.profiles.reduce((t, p) => t + stackCount(p, n), 0);
  const slots: Slot[] = [];
  for (const profile of plan.profiles) {
    const type = plan.types[profile.typeIndex];
    if (!type) continue;
    for (let i = 0; i < stackCount(profile, n); i += 1) slots.push({ profile, type, taken: false });
  }

  // Nothing standing is one fact, not N missing stacks, and it is a red: a
  // declared wave whose bodies nobody read ships with every declared fact
  // unchecked. The executor reads a wave that may not be seated yet (an approach
  // trigger seats it when the party walks in) again from its anchor before a zero
  // reading stands.
  if (summary.tagged === 0) {
    return {
      wave: summary.wave,
      checked: plan.checked,
      read: 0,
      declared,
      matched: 0,
      failures: [
        `nothing of this wave was standing when the muster ran, so none of its ` +
          `${plan.checked} declared fact(s) could be checked against a body ` +
          `(${declared} declared: ${plan.profiles.map((p) => p.label).join("; ")}) — ` +
          `a zero binding is not a pass`,
      ],
      findings: [],
    };
  }
  if (summary.tagged !== summary.counted) {
    findings.push(
      `${plan.probe}: ${summary.tagged} body/bodies carry the wave's tag but only ` +
        `${summary.counted} are of a kind the wave declares — ${summary.tagged - summary.counted} ` +
        `body/bodies of an undeclared entity kind are standing in this encounter`,
    );
  }
  if (bodies.length !== summary.counted) {
    findings.push(
      `${plan.probe}: the muster summary counted ${summary.counted} body/bodies but ` +
        `${bodies.length} reading(s) reached the harness — the probe's own lines and its total ` +
        `disagree, so neither is evidence`,
    );
  }
  if (bodies.length !== slots.length) {
    findings.push(seatingFinding(plan, slots.length, bodies.length, credited, plan.partySize === undefined ? undefined : n));
  }

  let matched = 0;
  const unmatched: MusterBody[] = [];
  for (const body of bodies) {
    const slot = slots.find((s) => !s.taken && satisfies(plan, s, body).length === 0);
    if (slot) {
      slot.taken = true;
      matched += 1;
    } else {
      unmatched.push(body);
    }
  }
  for (const body of unmatched) {
    const candidates = slots.filter((s) => !s.taken && s.profile.typeIndex === body.typeIndex);
    const best = candidates
      .map((s) => ({ slot: s, gaps: satisfies(plan, s, body) }))
      .sort((a, b) => a.gaps.length - b.gaps.length)[0];
    if (!best) {
      const kind = plan.types[body.typeIndex]?.entity ?? `type ${body.typeIndex}`;
      findings.push(
        `a live ${kind} stands in ${plan.probe.split(":").pop()} that no declared stack accounts ` +
          `for (identity mask ${body.mask})`,
      );
      continue;
    }
    findings.push(
      `${best.slot.profile.label}: the body the server seated is not what the campaign ` +
        `declared — ${best.gaps.join("; ")}`,
    );
    best.slot.taken = true;
  }
  const missing = slots.filter((s) => !s.taken);
  for (const s of missing) {
    findings.push(`${s.profile.label}: declared but no body answering to it was read`);
  }

  return {
    wave: summary.wave,
    checked: plan.checked,
    read: bodies.length,
    declared,
    matched,
    failures: findings,
    findings: [],
  };
}

/**
 * The seating line for a muster that read a different number of bodies than the
 * wave declares — saying, of a short read, how much of the gap the party's own
 * kills account for and how much nothing the run can see does.
 */
function seatingFinding(
  plan: MusterPlan,
  declared: number,
  read: number,
  credited: number | undefined,
  players?: number,
): string {
  const head =
    `wave seating: the campaign declares ${declared} body/bodies ` +
    (players === undefined ? "" : `for the ${players} player(s) its seating was measured at `) +
    `(${plan.profiles.map((p) => p.label).join("; ")}) and the muster read ${read}`;
  if (read > declared) return `${head} — more than the wave declares`;
  const short = declared - read;
  if (credited === undefined) {
    return (
      `${head}; the census did not answer beside the muster, so whether the missing ` +
      `${short} were never seated or were felled before the reading is unknown`
    );
  }
  const byParty = Math.min(credited, short);
  const unaccounted = short - byParty;
  const parts: string[] = [];
  if (byParty > 0) {
    parts.push(
      `${byParty} of the missing ${short} were felled by the party since this seating, ` +
        `before the muster read them — the run removed ${byParty === 1 ? "a body" : "bodies"} ` +
        `it owed a reading, and ${byParty === 1 ? "that body's" : "their"} declared facts are unchecked`,
    );
  }
  if (unaccounted > 0) {
    parts.push(
      `${unaccounted} ${unaccounted === 1 ? "is" : "are"} accounted for by nothing the census ` +
        `counts: never seated, or felled by something other than the party (the census ` +
        `credits the party's kills only, so it cannot say which)`,
    );
  }
  return `${head}: ${parts.join("; ")}`;
}

/** Every way `body` fails to be what `slot` declares; empty when it is. */
function satisfies(plan: MusterPlan, slot: Slot, body: MusterBody): string[] {
  const gaps: string[] = [];
  if (slot.profile.typeIndex !== body.typeIndex) {
    gaps.push(
      `it is a ${plan.types[body.typeIndex]?.entity ?? `type ${body.typeIndex}`}, not a ` +
        `${slot.type.entity}`,
    );
    return gaps;
  }
  for (let bit = 0; bit < slot.type.facts.length; bit += 1) {
    const wanted = (slot.profile.mask & (1 << bit)) !== 0;
    const held = (body.mask & (1 << bit)) !== 0;
    if (wanted && !held) gaps.push(`the body does not carry \`${slot.type.facts[bit]}\``);
    if (!wanted && held) gaps.push(`the body carries \`${slot.type.facts[bit]}\`, undeclared here`);
  }
  const at = (declared: number | undefined, read: number, name: string): void => {
    if (declared === undefined) return;
    if (read === plan.unread) {
      gaps.push(`\`${name}\` is declared ${declared} but the probe did not read it`);
      return;
    }
    // `attribute … base get <scale>` answers `(int) (value * scale)`: the same
    // two doubles multiplied and truncated, never rounded.
    const want = Math.trunc(declared * plan.scale);
    if (read !== want) {
      gaps.push(
        `\`${name}\` is declared ${declared} and the body's own attribute reads ` +
          `${read / plan.scale}`,
      );
    }
  };
  at(slot.profile.maxHealth, body.maxHealth, "max_health");
  at(slot.profile.attackDamage, body.attackDamage, "attack_damage");
  at(slot.profile.movementSpeed, body.movementSpeed, "movement_speed");
  at(slot.profile.followRange, body.followRange, "follow_range");
  at(slot.profile.scale, body.scale, "scale");
  at(slot.profile.knockbackResistance, body.knockbackResistance, "knockback_resistance");
  const floor = (least: number, read: number, name: string, what: string): void => {
    if (least <= 0) return;
    if (read < Math.round(least * plan.scale)) {
      gaps.push(
        `the declared ${what} is worth ${least} \`${name}\` and the body's own attribute reads ` +
          `${read / plan.scale} — the gear did not reach it`,
      );
    }
  };
  floor(slot.profile.armorAtLeast, body.armor, "armor", "equipment");
  floor(slot.profile.armorToughnessAtLeast, body.armorToughness, "armor_toughness", "equipment");
  return gaps;
}
