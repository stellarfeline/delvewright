// A leg that ends in a door's own cell, walked over the real pathfinder and
// client physics by a body that does not start where the leg was proven from.

import { test } from "node:test";
import assert from "node:assert/strict";

import type { Bot } from "mineflayer";
import { MineflayerExecutor } from "../src/executor.ts";
import { cellAfter } from "../src/executor/walk.ts";
import { nextLegWaypoints, parseWaypoints, type GoalSpec } from "../src/waypoints.ts";
import type { Vec3Tuple } from "../src/critical-path.ts";
import { cellKey, fmtPos, simBot, simWalk, SIM_TICK_MS, type Cells, type SimBot } from "./sim-bot.ts";

const DOOR: Vec3Tuple = [4, 64, 6];
const half = (which: string, open: boolean): string =>
  `minecraft:oak_door[facing=north,half=${which},hinge=left,open=${open},powered=false]`;

/** Two rooms, a wall across z 6 between them, and a shut door in it. */
function rooms(): Cells {
  const c: Cells = new Map();
  for (let x = 0; x <= 8; x++) {
    for (let z = 0; z <= 14; z++) c.set(cellKey(x, 63, z), "minecraft:stone");
    for (let y = 64; y <= 66; y++) c.set(cellKey(x, y, 6), "minecraft:stone");
  }
  c.set(cellKey(4, 64, 6), half("lower", false));
  c.set(cellKey(4, 65, 6), half("upper", false));
  return c;
}

const LEGS = parseWaypoints({
  version: "0.4",
  campaign_id: "rooms",
  legs: [
    // Proven from a place the body does not start at.
    { from: [80, 64, 12], to: DOOR, waypoints: [[4, 64, 12], [4, 64, 7], DOOR], use_gates: [DOOR] },
    { from: DOOR, to: [4, 64, 5], waypoints: [DOOR, [4, 64, 5]], use_gates: [DOOR] },
    { from: [4, 64, 5], to: [4, 64, 12], waypoints: [[4, 64, 5], DOOR, [4, 64, 7], [4, 64, 12]], use_gates: [DOOR] },
  ],
});

/** An executor on the sim bot, its waits on a server's answers stubbed. */
function rig(start: readonly [number, number, number]): { executor: MineflayerExecutor; sim: SimBot; stop: () => void } {
  const sim = simBot(rooms(), start);
  const executor = new MineflayerExecutor({
    host: "127.0.0.1",
    port: 25565,
    username: "delve-bot",
    version: "1.21.11",
    auth: "offline",
  });
  const x = executor as unknown as Record<string, unknown>;
  x["bot"] = sim as unknown as Bot;
  for (const m of ["holdFullHealth", "holdFed", "refreshStagedExclusion", "awaitDeathScene", "maybeEat", "judgeWatchers"]) {
    x[m] = async () => {};
  }
  (executor.nav as unknown as { goto: (g: { x: number; y: number; z: number; rangeSq: number }) => Promise<void> }).goto =
    async (g) => {
      const r = simWalk(sim, [g.x, g.y, g.z], Math.sqrt(g.rangeSq), 400);
      if (!r.reached) throw new Error(`No path to the goal! (${fmtPos(r.at)})`);
    };
  (sim as unknown as { activateBlock: unknown }).activateBlock = async () => {
    const open = !(sim.cells.get(cellKey(...DOOR)) ?? "").includes("open=true");
    sim.cells.set(cellKey(4, 64, 6), half("lower", open));
    sim.cells.set(cellKey(4, 65, 6), half("upper", open));
  };
  executor.useWaypoints(LEGS);
  // The library emits a move with each tick that moved the body.
  sim.on("physicsTick", () => sim.emit("move"));
  const timer = setInterval(() => sim.tick(), SIM_TICK_MS);
  return { executor, sim, stop: () => clearInterval(timer) };
}

const feet = (sim: SimBot): number[] =>
  [sim.entity.position.x, sim.entity.position.y, sim.entity.position.z].map(Math.floor);

test("a walk that starts off its leg opens the door on it, ends in the door's cell, and goes out on the proven side", async () => {
  const { executor, sim, stop } = rig([1.5, 64, 9.5]);
  try {
    await executor.walkTo(DOOR, 0, "to the door");
    assert.deepEqual(feet(sim), DOOR, "the leg ends in the door's own cell");
    assert.equal(executor.legCursor, 1);
    await executor.walkTo([4, 64, 5], 0, "out of it");
    assert.deepEqual(feet(sim), [4, 64, 5]);
    await executor.walkTo([4, 64, 12], 0, "back through it");
    assert.deepEqual(feet(sim), [4, 64, 12]);
    assert.equal(executor.legCursor, 3);
  } finally {
    stop();
  }
});

test("the cell a walk goes on to from a door's is the next one that is not the door's", () => {
  const g = (x: number, y: number, z: number): GoalSpec => ({ x, y, z, range: 1 });
  const list = [g(4, 64, 7), g(...DOOR), g(...DOOR), g(4, 64, 5)];
  assert.deepEqual(cellAfter(list, list[1]!, DOOR), [4, 64, 5]);
  assert.deepEqual(cellAfter(list, g(...DOOR), DOOR), [4, 64, 5], "a recovery's goal is read by its cell");
  assert.equal(cellAfter(list.slice(0, 3), list[1]!, DOOR), undefined, "the walk ends in the door's cell");
});

test("a play's go to a place consumes the leg to it, whose route ends beside the place", () => {
  const wp = parseWaypoints({
    version: "0.4",
    campaign_id: "bench",
    legs: [
      { from: [0, 64, 0], to: [6, 64, 2], waypoints: [[0, 64, 0], [5, 64, 2]] },
      { from: [6, 64, 2], to: [6, 65, 2], waypoints: [[5, 64, 2], [6, 65, 2]] },
    ],
  });
  assert.equal(nextLegWaypoints(wp.legs, 0, [6, 64, 2], undefined, "end").matched, true);
  assert.equal(nextLegWaypoints(wp.legs, 0, [5, 64, 2], undefined, "end").matched, true);
  assert.equal(nextLegWaypoints(wp.legs, 0, [5, 64, 2]).matched, false, "a `to` walk names the anchor alone");

  const executor = new MineflayerExecutor({
    host: "127.0.0.1",
    port: 25565,
    username: "delve-bot",
    version: "1.21.11",
    auth: "offline",
  });
  executor.useWaypoints(wp);
  (executor as unknown as { feetCell: () => Vec3Tuple }).feetCell = () => [6, 64, 2];
  executor.legCursor = 1;
  executor.passLeg([9, 64, 9], "an act elsewhere");
  assert.equal(executor.legCursor, 1, "only the leg into the stand is passed");
  executor.passLeg([6, 65, 2], "the act on the bench");
  assert.equal(executor.legCursor, 2, "the leg between the two names of the bench is walked");
});
