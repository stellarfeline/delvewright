import { test } from "node:test";
import assert from "node:assert/strict";

import type { CensusRow, PerformStep } from "../src/critical-path.ts";
import { parseCensus } from "../src/critical-path.ts";
import { censusCommands, censusHoldCommands, censusReleaseCommands, censusTerm, censusVerdict } from "../src/census.ts";
import { methods as censusMethods } from "../src/executor/census.ts";
import { runPerform, type PerformHost } from "../src/performance.ts";
import { runSequence } from "../src/sequencer.ts";

const row: CensusRow = {
  state: "state/goats-home",
  objective: "dw.s_goats_home",
  select: "tag=dw_wave_goats",
  region: [
    [10, 64, 20],
    [12, 65, 22],
  ],
  count: 3,
  cells: [
    [11, 64, 21],
    [10, 64, 21],
    [12, 64, 21],
  ],
};

test("a census puts each needed body of the set on a cell of its own, nearest first, and holds them", () => {
  const cmds = censusCommands(row);
  const tps = cmds.filter((c) => c.startsWith("/tp "));
  assert.deepEqual(tps, [
    "/tp @e[tag=dw_census_placed] 11.5 64 21.5",
    "/tp @e[tag=dw_census_placed] 10.5 64 21.5",
    "/tp @e[tag=dw_census_placed] 12.5 64 21.5",
  ]);
  assert.equal(new Set(tps).size, row.count, "no two bodies share a cell");
  assert.deepEqual(cmds.slice(0, 5), [
    "/tag @e[tag=dw_wave_goats,tag=!dw_census_taken,limit=1,sort=nearest] add dw_census_placed",
    "/tp @e[tag=dw_census_placed] 11.5 64 21.5",
    "/execute as @e[tag=dw_census_placed,nbt=!{NoAI:1b}] run tag @s add dw_census_held",
    "/tag @e[tag=dw_census_placed] add dw_census_taken",
    "/tag @e[tag=dw_census_placed] remove dw_census_placed",
  ]);
  assert.equal(cmds.at(-1), "/execute as @e[tag=dw_census_held] run data merge entity @s {NoAI:1b}");
  assert.deepEqual(censusCommands({ ...row, count: 0 }), []);
  // Only the bodies the census stilled are woken: a puppet placed already
  // without its AI never carried the held tag.
  assert.deepEqual(censusReleaseCommands(), [
    "/execute as @e[tag=dw_census_held] run data merge entity @s {NoAI:0b}",
    "/execute as @e[tag=dw_census_held] run tag @s remove dw_census_held",
    "/execute as @e[tag=dw_census_standin] run kill @s",
    "/execute as @e[tag=dw_census_taken] run tag @s remove dw_census_taken",
  ]);
});

test("a box that holds fewer standable cells than the bodies it places is refused by name", () => {
  assert.throws(() => censusCommands({ ...row, cells: row.cells!.slice(0, 2) }), /holds 2 cell\(s\).*places 3/);
});

test("a census of a kind summons its own bodies and takes none some fight owns", () => {
  const kind: CensusRow = { ...row, select: "type=minecraft:pillager", standIn: "minecraft:pillager", count: 1 };
  const cmds = censusCommands(kind);
  assert.deepEqual(cmds.slice(0, 5), [
    "/scoreboard players set #dw_census_need dw.sys 1",
    "/scoreboard players operation #dw_census_need dw.sys -= #party dw.s_goats_home",
    "/execute if score #dw_census_need dw.sys matches 1.. unless entity @e[x=11,y=64,z=21,dx=0,dy=0,dz=0] " +
      'run summon minecraft:pillager 11.5 64 21.5 {Tags:["dw_census_standin","dw_census_taken","dw_census_fresh"],NoAI:1b,PersistenceRequired:1b}',
    "/execute as @e[tag=dw_census_fresh] run scoreboard players remove #dw_census_need dw.sys 1",
    "/execute as @e[tag=dw_census_fresh] run tag @s remove dw_census_fresh",
  ]);
  assert.ok(!cmds.some((c) => c.includes("@e[type=minecraft:pillager")), "no existing pillager is taken");
  assert.ok(!cmds.some((c) => c.startsWith("/tp ")), "no body is moved");
});

test("a census of a kind summons only the shortfall the game's own count leaves, onto cells no body stands in", () => {
  // Three goats penned by the story already stand in the box; the census of
  // the kind asks for three. Red before: three stand-ins were summoned
  // whatever the box held, the game read six, and the step failed — or, with
  // a goat on a handed cell, a stand-in was summoned onto it.
  const kind: CensusRow = { ...row, select: "type=minecraft:goat", standIn: "minecraft:goat", count: 3 };
  const holds = censusHoldCommands(kind);
  assert.deepEqual(holds, [
    "/execute as @e[type=minecraft:goat,x=10,y=64,z=20,dx=2,dy=1,dz=2,tag=!dw_census_taken,nbt=!{NoAI:1b}] run tag @s add dw_census_held",
    "/execute as @e[tag=dw_census_held] run data merge entity @s {NoAI:1b}",
  ]);
  assert.ok(!holds.some((c) => c.startsWith("/tp ")), "a body already in the box is held, never moved");
  const cmds = censusCommands(kind);
  const summons = cmds.filter((c) => c.includes(" run summon "));
  assert.equal(summons.length, kind.cells!.length, "every handed cell is offered, in order");
  for (const s of summons) {
    assert.match(s, /^\/execute if score #dw_census_need dw\.sys matches 1\.\. unless entity @e\[x=\d+,y=64,z=21,dx=0,dy=0,dz=0\] run summon /);
  }
  // The shortfall is the asked count less what the game already counts.
  assert.equal(cmds[1], "/scoreboard players operation #dw_census_need dw.sys -= #party dw.s_goats_home");
  // Only a census of a kind holds before it places.
  assert.deepEqual(censusHoldCommands(row), []);
  assert.deepEqual(censusHoldCommands({ ...kind, count: 0 }), []);
});

test("the count read back is the party's, and exactly the bodies placed", () => {
  assert.deepEqual(censusTerm(row), {
    objective: "dw.s_goats_home",
    holder: "#party",
    min: 3,
    max: 3,
    negate: false,
  });
});

test("a count that disagrees with the bodies placed refuses the step by name", () => {
  assert.equal(censusVerdict(row, true).passed, true);
  const no = censusVerdict(row, false);
  assert.equal(no.passed, false);
  assert.match(no.detail, /state\/goats-home.*disagrees with the 3 body/);
  const unread = censusVerdict(row, undefined);
  assert.equal(unread.passed, false);
  assert.match(unread.detail, /never said/);
});

test("a step's census parses whole and refuses an unknown key", () => {
  const wire = [{ ...row, region: [[10, 64, 20], [12, 65, 22]] }];
  assert.deepEqual(parseCensus(wire, "/steps/1/census"), [row]);
  assert.deepEqual(parseCensus(undefined, "/steps/1/census"), []);
  assert.throws(() => parseCensus([{ ...wire[0], extra: 1 }], "/steps/1/census"), /extra/);
});

test("a step gated on a census against an executor that cannot perform one fails by name", async () => {
  const reach: PerformStep = {
    action: "perform",
    of: { verb: "reach", id: "obj/pen" },
    given: [],
    steps: [{ do: "go", granted: false, stand: [11, 64, 21] }],
    passes: [{ complete: "obj/pen" }],
    tries: 1,
    census: [row],
  };
  const calls: string[] = [];
  const executor = new Proxy(
    {},
    {
      get: (_t, prop) => {
        if (prop === "performCensus" || prop === "pursue" || prop === "then") return undefined;
        return async () => {
          calls.push(String(prop));
        };
      },
    },
  );
  await assert.rejects(
    runSequence(
      {
        version: "0.0.0",
        formatVersion: 8,
        campaignId: "c",
        nonCombatants: { kinds: [], examined: 0, ambiguous: [], unbound: false },
        steps: [
          { action: "select-class", class: "class/a", command: "/trigger dw.class set 1" },
          reach,
          { action: "assert-complete", scoreboard: { objective: "dw.campaign", value: 1 } },
        ],
      } as never,
      executor as never,
    ),
    (e: unknown) => /cannot perform a census/.test(String((e as { cause?: unknown }).cause ?? e)),
  );
  assert.ok(!calls.includes("performStep"), "the step is not performed without its census");
});

/** A path of one census-gated reach between the frame steps. */
function pathOf(step: unknown) {
  return {
    version: "0.0.0",
    formatVersion: 8,
    campaignId: "c",
    nonCombatants: { kinds: [], examined: 0, ambiguous: [], unbound: false },
    steps: [
      { action: "select-class", class: "class/a", command: "/trigger dw.class set 1" },
      step,
      { action: "assert-complete", scoreboard: { objective: "dw.campaign", value: 1 } },
    ],
  } as never;
}

const penReach = {
  action: "perform",
  of: { verb: "reach", id: "obj/pen" },
  given: [],
  steps: [{ do: "go", granted: false, stand: [11, 64, 21] }],
  passes: [{ complete: "obj/pen" }],
  tries: 1,
  // Five bodies on five cells, five lines each, and each row's hold: 27 lines.
  census: [row, { ...row, state: "state/hens-home", objective: "dw.s_hens_home", select: "tag=dw_wave_hens", count: 2 }],
};

/**
 * An executor whose census is the real one, over a server that answers every
 * command and counts what was placed; `reach` walks, reaches its stance, and
 * acts. Every event lands in `log` in the order it happened.
 */
function censusExecutor(reach: (self: { atStance?: () => Promise<void> }, log: string[]) => Promise<void>) {
  const log: string[] = [];
  const self = {
    ...censusMethods,
    stanceDue: undefined as (() => Promise<void>) | undefined,
    censusResults: [] as unknown[],
    async bracketed(commands: readonly string[]) {
      log.push(commands.some((c) => c.includes("{NoAI:0b}")) ? "release" : `place ${commands.length}`);
      return { answered: true, lines: [] as string[] };
    },
    async askTerm() {
      log.push("read");
      return true;
    },
    async selectClass() {},
    async assertComplete() {},
    async performStep(this: { atStance?: () => Promise<void> }) {
      await reach(this, log);
    },
  };
  return { self, log };
}

test("a census is placed at the act's stance — after the walk, every body at once — and let go after the act", async () => {
  const { self, log } = censusExecutor(async (me, log) => {
    log.push("walk");
    await me.atStance?.();
    log.push("act");
  });
  await runSequence(pathOf(penReach), self as never);
  // Before the fix the census ran before the step was dispatched, so the
  // bodies were placed while the bot still stood a walk away: place, read,
  // place, read, walk, act.
  assert.deepEqual(log, ["walk", "place 27", "read", "read", "act", "release"]);
});

test("a census-gated act that ends without reaching its stance is refused by name", async () => {
  const { self, log } = censusExecutor(async (_me, log) => {
    log.push("act");
  });
  await assert.rejects(
    runSequence(pathOf(penReach), self as never),
    (e: unknown) => /never placed — the step's act ended without reaching its stance/.test(String((e as { cause?: unknown }).cause ?? e)),
  );
  assert.deepEqual(log, ["act"], "nothing was placed, so nothing is let go");
});

test("the held bodies are let go when the act fails after its stance", async () => {
  const { self, log } = censusExecutor(async (me, log) => {
    await me.atStance?.();
    log.push("act");
    throw new Error("the latch never answered");
  });
  await assert.rejects(runSequence(pathOf(penReach), self as never), /latch never answered/);
  assert.deepEqual(log, ["place 27", "read", "read", "act", "release"]);
});

test("a perform step places its census after its walk and before its completion is read", async () => {
  const log: string[] = [];
  const host = {
    async make(input: { do: string }) {
      log.push(input.do === "go" ? "walk" : input.do);
      return { do: input.do, ends: "performed" };
    },
    async atStance() {
      log.push("stance");
    },
    async afterInputs() {},
    async waitFor(pred: () => boolean) {
      log.push("read completion");
      return pred();
    },
    askTerm: async () => true,
    arrivals: () => 0,
    completedAt: () => 3,
    expiredAt: () => undefined,
    gameTick: async () => 0,
    owed: new Map(),
    timing: { oracleMs: 1, flightMs: 1, expireMs: () => 1 },
    log() {},
  } as unknown as PerformHost;
  const r = await runPerform(host, penReach as never, 1);
  assert.equal(r.verdict, "performed");
  assert.deepEqual(log, ["walk", "stance", "read completion"]);
  // An act after the walk: the census is placed in front of the act, not after it.
  log.length = 0;
  const act = { ...penReach, steps: [...penReach.steps, { do: "use-item", granted: false, item: "minecraft:stick", match: "minecraft:stick" }] };
  await runPerform(host, act as never, 1);
  assert.deepEqual(log, ["walk", "stance", "use-item", "read completion"]);
});
