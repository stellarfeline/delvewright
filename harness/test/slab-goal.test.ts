// A walk to a place whose floor is a slab, over the real pathfinder: the body's
// feet are in the slab's own cell, and the library's paths end one cell above.

import { test } from "node:test";
import assert from "node:assert/strict";

import type { Bot } from "mineflayer";
import { MineflayerExecutor } from "../src/executor.ts";
import { pathNodeY, type BlockReader } from "../src/movement.ts";
import { cellKey, fmtPos, simBot, simWalk, type Cells, type SimBot } from "./sim-bot.ts";

const BENCH = [6, 64, 2] as const;

/** A stone floor at y 63 with `block` standing on it at the bench. */
function yard(block: string): Cells {
  const c: Cells = new Map();
  for (let x = 0; x <= 8; x++) for (let z = 0; z <= 4; z++) c.set(cellKey(x, 63, z), "minecraft:stone");
  c.set(cellKey(...BENCH), block);
  return c;
}

const movementsOf = (bot: SimBot): BlockReader =>
  (bot.pathfinder as unknown as { movements: BlockReader }).movements;

const cell = { x: BENCH[0], y: BENCH[1], z: BENCH[2] };

test("a goal on a bench's own cell is one the library's paths never end at (the defect, reproduced)", () => {
  const r = simWalk(simBot(yard("minecraft:spruce_slab[type=bottom]"), [1.5, 64, 2.5]), BENCH, 0, 400);
  assert.equal(r.reached, false);
  assert.notDeepEqual([Math.floor(r.at[0]), Math.floor(r.at[2])], [BENCH[0], BENCH[2]], fmtPos(r.at));
});

test("the goal put at the library's node stands the body on the bench", () => {
  const bot = simBot(yard("minecraft:spruce_slab[type=bottom]"), [1.5, 64, 2.5]);
  const y = pathNodeY(movementsOf(bot), cell);
  const r = simWalk(bot, [BENCH[0], y, BENCH[2]], 0, 400);
  assert.ok(r.reached, fmtPos(r.at));
  assert.deepEqual(r.at.map(Math.floor), [...BENCH]);
});

test("only a block that fills the lower part of its cell and bears a body lifts the goal", () => {
  for (const [block, y] of [
    ["minecraft:spruce_slab[type=bottom]", 65],
    ["minecraft:air", 64],
    ["minecraft:white_carpet", 64],
    ["minecraft:ladder[facing=west]", 64],
    ["minecraft:stone", 64],
    ["minecraft:spruce_slab[type=top]", 64],
    ["minecraft:oak_fence", 64],
    ["minecraft:oak_door[facing=west,half=lower,open=false]", 64],
  ] as const) {
    const bot = simBot(yard(block), [1.5, 64, 2.5]);
    assert.equal(pathNodeY(movementsOf(bot), cell), y, block);
  }
});

test("the executor's walk to the bench's own cell arrives on it", async () => {
  const sim = simBot(yard("minecraft:spruce_slab[type=bottom]"), [1.5, 64, 2.5]);
  const executor = new MineflayerExecutor({
    host: "127.0.0.1",
    port: 25565,
    username: "delve-bot",
    version: "1.21.11",
    auth: "offline",
  });
  (executor as unknown as { bot: Bot }).bot = sim as unknown as Bot;
  // As the library's `goto`: an empty path resolves too, wherever the body is.
  (executor.nav as unknown as { goto: (g: { x: number; y: number; z: number }) => Promise<void> }).goto = async (g) => {
    simWalk(sim, [g.x, g.y, g.z], 0, 400);
  };
  await executor.runGoto({ ...cell, range: 0 }, "the bench");
  const p = sim.entity.position;
  assert.deepEqual([p.x, p.y, p.z].map(Math.floor), [...BENCH]);
});
