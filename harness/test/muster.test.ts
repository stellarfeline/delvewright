import { test } from "node:test";
import assert from "node:assert/strict";
import {
  parseMusterBody,
  parseMusterSummary,
  verifyMuster,
  type MusterBody,
  type MusterSummary,
} from "../src/muster.ts";
import type { MusterPlan } from "../src/combat.ts";

/**
 * `wave/unremembered-guard` as vesperhold declares it: five iron-armoured
 * zombies, 34 health, `attack_damage` 6, `follow_range` 24, named.
 *
 * The identity facts are the compiler's, in the compiler's order — bit 0 is the
 * name, bits 1..3 the three equipment slots — so a body carrying all four reads
 * mask 15.
 */
const GUARD: MusterPlan = {
  probe: "vesperhold:wave_muster_unremembered_guard",
  strike: "vesperhold:wave_strike_unremembered_guard",
  chip: "vesperhold:wave_chip_unremembered_guard",
  scale: 1000,
  unread: -1,
  bodies: 5,
  checked: 11,
  types: [
    {
      entity: "minecraft:zombie",
      facts: [
        "name=#0",
        "equipment.mainhand=minecraft:iron_sword",
        "equipment.head=minecraft:iron_helmet",
        "equipment.chest=minecraft:iron_chestplate",
      ],
      droppedFacts: [],
      readsAttackDamage: true,
      readsFollowRange: true,
      readsScale: true,
      readsKnockbackResistance: true,
    },
  ],
  profiles: [
    {
      typeIndex: 0,
      count: 5,
      mask: 15,
      label: "5 × minecraft:zombie (stack 0)",
      maxHealth: 34,
      attackDamage: 6,
      followRange: 24,
      scale: 3,
      knockbackResistance: 0.75,
      armorAtLeast: 8,
      armorToughnessAtLeast: 0,
    },
  ],
};

/** One body exactly as the declaration says it should arrive. */
function guardBody(over: Partial<MusterBody> = {}): MusterBody {
  return {
    campaignId: "vesperhold",
    wave: "wave/unremembered-guard",
    seq: 1,
    typeIndex: 0,
    mask: 15,
    maxHealth: 34_000,
    armor: 10_000,
    armorToughness: 0,
    movementSpeed: 230,
    attackDamage: 6_000,
    followRange: 24_000,
    scale: 3_000,
    knockbackResistance: 750,
    attackDamageEffective: 11_000,
    ...over,
  };
}

function summary(over: Partial<MusterSummary> = {}): MusterSummary {
  return {
    campaignId: "vesperhold",
    wave: "wave/unremembered-guard",
    seq: 1,
    counted: 5,
    tagged: 5,
    ...over,
  };
}

// --- the wire ---------------------------------------------------------------

test("a muster line parses whole, or not at all", () => {
  const line = "[dw:musterbody vesperhold wave/unremembered-guard 3 0 15 34000 10000 0 230 6000 24000 3000 750 11000]";
  const body = parseMusterBody(line);
  assert.ok(body);
  assert.equal(body.seq, 3);
  assert.equal(body.mask, 15);
  assert.equal(body.maxHealth, 34_000);
  assert.equal(body.scale, 3_000);
  assert.equal(body.knockbackResistance, 750);
  assert.equal(body.attackDamageEffective, 11_000);
  // Prefixed, suffixed or short lines are not the channel.
  assert.equal(parseMusterBody(`<player> ${line}`), undefined);
  assert.equal(parseMusterBody(line.replace(" 11000]", "]")), undefined);
});

test("a muster summary carries both counts, so an undeclared kind cannot hide", () => {
  const s = parseMusterSummary("[dw:muster vesperhold wave/unremembered-guard 2 5 6]");
  assert.ok(s);
  assert.equal(s.counted, 5);
  assert.equal(s.tagged, 6);
});

// --- the comparison ---------------------------------------------------------

test("a wave that arrived as declared produces no finding", () => {
  const v = verifyMuster(GUARD, summary(), Array.from({ length: 5 }, () => guardBody()));
  assert.deepEqual(v.failures, []);
  assert.deepEqual(v.findings, []);
  assert.equal(v.matched, 5);
  assert.equal(v.checked, 11);
});

test("a declared health that never reached the body is named with both numbers", () => {
  // The perturbation this check exists for: the summon's `attributes` component
  // is dropped and the body arrives on vanilla zombie health.
  const bodies = [guardBody({ maxHealth: 20_000 }), ...Array.from({ length: 4 }, () => guardBody())];
  const v = verifyMuster(GUARD, summary(), bodies);
  assert.equal(v.matched, 4);
  assert.equal(v.failures.length, 1);
  assert.match(v.failures[0]!, /max_health` is declared 34 and the body's own attribute reads 20/);
});

test("a declared attack_damage that never reached the body is named", () => {
  const bodies = [guardBody({ attackDamage: 3_000 }), ...Array.from({ length: 4 }, () => guardBody())];
  const v = verifyMuster(GUARD, summary(), bodies);
  assert.match(v.failures[0]!, /attack_damage` is declared 6 and the body's own attribute reads 3/);
});

test("a declared size or footing that never reached the body is named", () => {
  const rest = Array.from({ length: 4 }, () => guardBody());
  const small = verifyMuster(GUARD, summary(), [guardBody({ scale: 1_000 }), ...rest]);
  assert.match(small.failures[0]!, /`scale` is declared 3 and the body's own attribute reads 1/);
  const light = verifyMuster(GUARD, summary(), [guardBody({ knockbackResistance: 0 }), ...rest]);
  assert.match(light.failures[0]!, /`knockback_resistance` is declared 0.75 and the body's own attribute reads 0/);
});

test("a declared value past three decimals is compared as the server states it", () => {
  // `attribute @s minecraft:scale base get 1000` on a body summoned at 0.0625
  // answers 62: the product, truncated.
  const plan: MusterPlan = { ...GUARD, profiles: [{ ...GUARD.profiles[0]!, scale: 0.0625 }] };
  const ok = verifyMuster(plan, summary(), Array.from({ length: 5 }, () => guardBody({ scale: 62 })));
  assert.deepEqual(ok.failures, []);
});

test("a missing piece of declared gear is named by slot and item", () => {
  // Bit 3 is the chestplate; the body arrives without it and its armour drops.
  const bodies = [
    guardBody({ mask: 0b0111, armor: 4_000 }),
    ...Array.from({ length: 4 }, () => guardBody()),
  ];
  const v = verifyMuster(GUARD, summary(), bodies);
  assert.equal(v.matched, 4);
  assert.match(v.failures[0]!, /equipment\.chest=minecraft:iron_chestplate/);
  assert.match(v.failures[0]!, /the gear did not reach it/);
});

test("a name that rendered as something else is a finding, not a silence", () => {
  const bodies = [guardBody({ mask: 0b1110 }), ...Array.from({ length: 4 }, () => guardBody())];
  const v = verifyMuster(GUARD, summary(), bodies);
  assert.match(v.failures[0]!, /name=#0/);
});

test("a body of an undeclared kind standing in the wave is a finding", () => {
  const v = verifyMuster(
    GUARD,
    summary({ counted: 5, tagged: 6 }),
    Array.from({ length: 5 }, () => guardBody()),
  );
  assert.match(v.failures[0]!, /1 body\/bodies of an undeclared entity kind/);
});

test("an empty anchor is one zero-binding red, not five missing stacks", () => {
  // A declared wave nobody read ships with its stats never checked: a red. It is
  // one fact — nothing stood to read — never five absent declarations.
  const v = verifyMuster(GUARD, summary({ counted: 0, tagged: 0 }), []);
  assert.deepEqual(v.findings, []);
  assert.equal(v.failures.length, 1);
  assert.match(v.failures[0]!, /nothing of this wave was standing/);
  assert.match(v.failures[0]!, /11 declared fact\(s\) could be checked/);
  assert.match(v.failures[0]!, /a zero binding is not a pass/);
});

test("the probe's own lines and its total must agree, or neither is evidence", () => {
  const v = verifyMuster(GUARD, summary({ counted: 5 }), [guardBody()]);
  assert.ok(v.failures.some((f) => /its total\s+disagree|and its total/.test(f)));
});

test("an attribute the probe did not read is a finding, never a silent pass", () => {
  // `unread` is the sentinel the compiler writes where it deliberately did not
  // ask. A declaration sitting over one is unverified, and says so.
  const bodies = [guardBody({ followRange: -1 }), ...Array.from({ length: 4 }, () => guardBody())];
  const v = verifyMuster(GUARD, summary(), bodies);
  assert.match(v.failures[0]!, /follow_range` is declared 24 but the probe did not read it/);
});

test("two stacks of one kind are matched as a multiset, not by position", () => {
  // `wave/drowned-choir`: three Choristers and one Precentor, identical but for
  // the name. Nothing on a live body says which stack it came from.
  const choir: MusterPlan = {
    ...GUARD,
    bodies: 4,
    checked: 8,
    types: [
      {
        entity: "minecraft:drowned",
        facts: ["name=#0", "name=#1"],
        droppedFacts: [],
        readsAttackDamage: false,
        readsFollowRange: false,
        readsScale: false,
        readsKnockbackResistance: false,
      },
    ],
    profiles: [
      {
        typeIndex: 0,
        count: 3,
        mask: 0b01,
        label: "3 × minecraft:drowned (stack 0)",
        maxHealth: 34,
        armorAtLeast: 0,
        armorToughnessAtLeast: 0,
      },
      {
        typeIndex: 0,
        count: 1,
        mask: 0b10,
        label: "1 × minecraft:drowned (stack 1)",
        maxHealth: 34,
        armorAtLeast: 0,
        armorToughnessAtLeast: 0,
      },
    ],
  };
  const body = (mask: number): MusterBody =>
    guardBody({ mask, armor: 0, attackDamage: -1, followRange: -1, attackDamageEffective: -1 });
  // Arrival order deliberately puts the Precentor first.
  const ok = verifyMuster(choir, summary({ counted: 4, tagged: 4 }), [
    body(0b10),
    body(0b01),
    body(0b01),
    body(0b01),
  ]);
  assert.deepEqual(ok.findings, []);
  // …and a cohort of four Choristers is short a Precentor, however it is ordered.
  const short = verifyMuster(choir, summary({ counted: 4, tagged: 4 }), [
    body(0b01),
    body(0b01),
    body(0b01),
    body(0b01),
  ]);
  assert.ok(short.failures.some((f) => /stack 1/.test(f)));
});

// --- a short read says what it knows about the missing bodies -----------------

test("a short read that the party's own kills account for says so — and is still red", () => {
  // vesperhold, measured: a re-seated Wall Archer hit the bot 33 blocks off its
  // anchor, was staged away before the run-back read the wave, and the muster then
  // reported "the server seated 2". The server had seated three; the run removed one.
  const plan: MusterPlan = { ...GUARD, bodies: 3, profiles: [{ ...GUARD.profiles[0]!, count: 3, label: "3 × minecraft:zombie (stack 0)" }] };
  const v = verifyMuster(plan, summary({ counted: 2, tagged: 2 }), [guardBody(), guardBody()], 1);
  const seating = v.failures.find((f) => f.startsWith("wave seating"));
  assert.ok(seating, `a short read is still a failure: ${v.failures.join(" | ")}`);
  assert.match(seating, /the muster read 2/);
  assert.match(seating, /1 of the missing 1 were felled by the party since this seating/);
  assert.doesNotMatch(seating, /never seated/);
});

test("a short read the party did not cause is said to be unaccountable, not a short seating", () => {
  const plan: MusterPlan = { ...GUARD, bodies: 3, profiles: [{ ...GUARD.profiles[0]!, count: 3, label: "3 × minecraft:zombie (stack 0)" }] };
  const none = verifyMuster(plan, summary({ counted: 2, tagged: 2 }), [guardBody(), guardBody()], 0);
  assert.match(
    none.failures.find((f) => f.startsWith("wave seating")) ?? "",
    /1 is accounted for by nothing the census counts: never seated, or felled by something other than the party/,
  );
  const silent = verifyMuster(plan, summary({ counted: 2, tagged: 2 }), [guardBody(), guardBody()]);
  assert.match(
    silent.failures.find((f) => f.startsWith("wave seating")) ?? "",
    /the census did not answer beside the muster/,
  );
});

// --- a wave for the party (spec-0134 §4) -------------------------------------

/** The gallery's muster: two zombies, one more per further player, and a vindicator. */
const PARTY_WAVE: MusterPlan = {
  probe: "gallery:wave_muster_muster",
  strike: "gallery:wave_strike_muster",
  chip: "gallery:wave_chip_muster",
  scale: 1000,
  unread: -1,
  bodies: 3,
  partySize: "#pn_muster",
  checked: 2,
  types: [
    { entity: "minecraft:zombie", facts: [], droppedFacts: [], readsAttackDamage: false, readsFollowRange: false, readsScale: false, readsKnockbackResistance: false },
    { entity: "minecraft:vindicator", facts: [], droppedFacts: [], readsAttackDamage: false, readsFollowRange: false, readsScale: false, readsKnockbackResistance: false },
  ],
  profiles: [
    { typeIndex: 0, count: 2, perPlayer: 1, mask: 0, label: "2 (+1 per further player) × minecraft:zombie (stack 0)", armorAtLeast: 0, armorToughnessAtLeast: 0 },
    { typeIndex: 1, count: 1, perPlayer: 0, mask: 0, label: "1 × minecraft:vindicator (stack 1)", armorAtLeast: 0, armorToughnessAtLeast: 0 },
  ],
};

function partyBodies(zombies: number): MusterBody[] {
  const b = (typeIndex: number): MusterBody =>
    guardBody({ campaignId: "gallery", wave: "wave/muster", typeIndex, mask: 0 });
  return [...Array.from({ length: zombies }, () => b(0)), b(1)];
}

function partySummary(read: number): MusterSummary {
  return summary({ campaignId: "gallery", wave: "wave/muster", counted: read, tagged: read });
}

test("a wave that scales is judged at the party size its seating was measured at", () => {
  // Three players at the spawn: 2 + 1 × 2 zombies and the vindicator.
  const v = verifyMuster(PARTY_WAVE, partySummary(5), partyBodies(4), undefined, { size: 3, cap: 4 });
  assert.deepEqual(v.failures, []);
  assert.equal(v.declared, 5);
  assert.equal(v.matched, 5);
  // One player meets the base, as a solo run reads it.
  const solo = verifyMuster(PARTY_WAVE, partySummary(3), partyBodies(2), undefined, { size: 1, cap: 1 });
  assert.deepEqual(solo.failures, []);
  assert.equal(solo.declared, 3);
});

test("a wave that scales still reds on a wrong count, an unread size, or a size the run never made", () => {
  // The run that motivated this: five read where three players meet five — but
  // seated as for four, the count is wrong.
  const over = verifyMuster(PARTY_WAVE, partySummary(5), partyBodies(4), undefined, { size: 4, cap: 4 });
  assert.ok(over.failures.some((f) => /declares 6 body\/bodies for the 4 player\(s\)/.test(f)), over.failures.join(" | "));
  const short = verifyMuster(PARTY_WAVE, partySummary(4), partyBodies(3), undefined, { size: 3, cap: 4 });
  assert.ok(short.failures.some((f) => /declares 5 body\/bodies/.test(f)), short.failures.join(" | "));
  const unread = verifyMuster(PARTY_WAVE, partySummary(5), partyBodies(4), undefined, { size: undefined, cap: 4 });
  assert.ok(unread.failures.some((f) => /was not read/.test(f)), unread.failures.join(" | "));
  const beyond = verifyMuster(PARTY_WAVE, partySummary(5), partyBodies(4), undefined, { size: 3, cap: 1 });
  assert.ok(beyond.failures.some((f) => /this run puts 1 to 1 in the world/.test(f)), beyond.failures.join(" | "));
});
