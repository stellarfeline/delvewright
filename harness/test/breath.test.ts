// A body whose floor the sea came in over while a step waited.
//
// The real client physics and the real mineflayer-pathfinder (`sim-bot.ts`).
// The harbour in miniature: a bed at y 57, five of water over it, and a quay
// flush with the surface. The route proof starts the leg out of there afloat
// over the cell the body stood in (`compiler/nav/route/start.rs`).

import { test } from "node:test";
import assert from "node:assert/strict";
import { keepBreath, SURFACE_AFTER_TICKS, type BreathingBot } from "../src/breath.ts";
import { configureLeg, installSwimMoves, swimFor, type SwimMovements } from "../src/movement.ts";
import { cellKey, fmtPos, simBot, simWalk, type Cells, type SimBot } from "./sim-bot.ts";

const WATER = "minecraft:water[level=0]";
/** Where the body stood on the bare bed. */
const BED: readonly [number, number, number] = [0.5, 58, 0.5];
const SURFACE_CELL: readonly [number, number, number] = [0, 62, 0];
const QUAY: readonly [number, number, number] = [0, 63, 4];
/** `Entity.getMaxAirSupply`, in ticks. */
const AIR = 300;

function harbour(): Cells {
  const c: Cells = new Map();
  for (let x = -4; x <= 4; x++) {
    for (let z = -4; z <= 7; z++) {
      c.set(cellKey(x, 57, z), "minecraft:stone");
      for (let y = 58; y <= 62; y++) c.set(cellKey(x, y, z), z >= 4 ? "minecraft:stone" : WATER);
    }
  }
  return c;
}

const eyesUnder = (bot: SimBot): boolean =>
  (bot.blockAt(bot.entity.position.offset(0, 1.62, 0)) as { name: string }).name === "water";

/** Wait `ticks` with nobody steering; the longest run with the eyes under. */
function wait(bot: SimBot, ticks: number): number {
  let run = 0;
  let longest = 0;
  for (let t = 0; t < ticks; t++) {
    bot.tick();
    run = eyesUnder(bot) ? run + 1 : 0;
    longest = Math.max(longest, run);
  }
  return longest;
}

function breathing(letGo: () => boolean = () => false): { bot: SimBot; lines: string[] } {
  const lines: string[] = [];
  const bot = simBot(harbour(), BED, (b) => {
    keepBreath(b as unknown as BreathingBot, letGo, (l) => lines.push(l));
  });
  return { bot, lines };
}

/** The leg's own walk, its liquid admitted as `walkLeg` admits it. */
function walkOut(bot: SimBot): void {
  const m = (bot.pathfinder as unknown as { movements: SwimMovements & Record<string, unknown> }).movements;
  configureLeg(bot as never, m as never, false);
  installSwimMoves(m);
  swimFor(m as never, true);
  bot.pathfinder.setMovements(m);
  for (const [goal, range] of [
    [SURFACE_CELL, 1],
    [QUAY, 0],
  ] as const) {
    const r = simWalk(bot, goal, range, 400);
    assert.ok(r.reached, `to ${fmtPos(goal)}: stopped at ${fmtPos(r.at)}`);
  }
}

test("with nobody steering it, a body on a flooded floor stays under until its air is gone (the defect, reproduced)", () => {
  assert.equal(wait(simBot(harbour(), BED), AIR + 60), AIR + 60);
});

test("a body nobody steers swims up before its air is gone, and stays up", () => {
  const { bot, lines } = breathing();
  const longest = wait(bot, 4 * AIR);
  assert.ok(longest >= SURFACE_AFTER_TICKS && longest < AIR, `its eyes were under for ${longest} ticks running`);
  assert.ok(bot.entity.position.y > 61, `floating at ${fmtPos([bot.entity.position.y])}`);
  assert.equal(lines.length, 1);
});

test("the leg is walked out from the bed and from the surface alike", () => {
  for (const ticks of [5, 2 * AIR]) {
    const { bot } = breathing();
    wait(bot, ticks);
    walkOut(bot);
  }
});

test("a body a stage has let go is left to sink", () => {
  const { bot, lines } = breathing(() => true);
  assert.equal(wait(bot, AIR), AIR);
  assert.equal(lines.length, 0);
});

test("a body built over walks out on an open side", () => {
  const c: Cells = new Map();
  for (let x = -3; x <= 3; x++) for (let z = -3; z <= 3; z++) c.set(cellKey(x, 57, z), "minecraft:stone");
  c.set(cellKey(0, 58, 0), "minecraft:stone");
  c.set(cellKey(0, 59, 0), "minecraft:stone");
  for (const side of [
    [1, 58, 0],
    [0, 58, 1],
  ] as const) {
    const r = simWalk(simBot(c, BED), side, 0, 300);
    assert.ok(r.reached, `to ${fmtPos(side)}: stopped at ${fmtPos(r.at)}`);
  }
});
