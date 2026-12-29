// A leg proven dry is walked with water standing on it: swum to the same end,
// told as a finding, and red where the water leaves no way out.
//
// The real mineflayer-pathfinder over the real client physics (`sim-bot.ts`).

import { test } from "node:test";
import assert from "node:assert/strict";
import { replayLegWithRecovery } from "../src/executor.ts";
import {
  FLOODED_GRACE_MS,
  FloodedLeg,
  floodedLegFindings,
  floodedLegLine,
  type FloodedLegIo,
} from "../src/flooded-leg.ts";
import { configureLeg, installSwimMoves, swimFor, type SwimMovements } from "../src/movement.ts";
import type { Vec3Tuple } from "../src/critical-path.ts";
import { walkGoals, type GoalSpec } from "../src/waypoints.ts";
import { cellKey, fmtPos, simBot, simWalk, type Cells } from "./sim-bot.ts";

const WATER = "minecraft:water[level=0]";
const END: Vec3Tuple = [0, 63, 8];
/** The leg as proven over the bare bed: along the floor, up the steps, onto the quay. */
const LEG: readonly Vec3Tuple[] = [[0, 58, 0], [0, 58, 2], [0, 59, 3], [0, 62, 6], END];

/** A harbour bed with steps up to a quay; `steps` false stands a sheer wall in their place. */
function harbour(flooded: boolean, steps: boolean): Cells {
  const c: Cells = new Map();
  for (let x = -3; x <= 3; x++) {
    for (let z = -3; z <= 10; z++) {
      const top = z <= 2 ? 57 : steps ? Math.min(62, 55 + z) : 64;
      for (let y = 57; y <= top; y++) c.set(cellKey(x, y, z), "minecraft:stone");
      for (let y = top + 1; flooded && y <= 62; y++) c.set(cellKey(x, y, z), WATER);
    }
  }
  return c;
}

/** Walk the leg as `walkLeg` does; `guard` false walks it without the flooded leg. */
async function walk(cells: Cells, guard = true) {
  // A body the water lifted floats over the cell its leg starts from.
  const afloat = cells.get(cellKey(0, 58, 0)) === WATER;
  const bot = simBot(cells, [0.5, afloat ? 61.2 : 58, 0.5]);
  const m = (bot.pathfinder as unknown as { movements: SwimMovements & Record<string, unknown> }).movements;
  configureLeg(bot as never, m as never, false);
  installSwimMoves(m);
  swimFor(m as never, false);
  const lines: string[] = [];
  let admitted = 0;
  const goals = walkGoals(LEG, END, 1);
  const io: FloodedLegIo = {
    water: (c) => {
      const p = bot.entity.position;
      return (bot.blockAt(p.offset(c[0] - p.x, c[1] - p.y, c[2] - p.z)) as { name: string } | null)?.name === "water";
    },
    feet: () => {
      const p = bot.entity.position;
      return [Math.floor(p.x), Math.floor(p.y), Math.floor(p.z)];
    },
    admit: () => {
      admitted += 1;
      swimFor(m as never, true);
    },
    now: () => 0,
    log: (l) => lines.push(l),
  };
  const leg = new FloodedLeg(io, goals, LEG, "reach obj/quay", 81);
  let failure: Error | undefined;
  try {
    await replayLegWithRecovery(goals, "reach obj/quay", async (goal, label) => {
      const spec = guard ? leg.before(goal) : goal;
      if (spec === undefined) return;
      bot.pathfinder.setMovements(m);
      // `goto` rejects the moment its search finds no path; so does this hop.
      let noPath = false;
      const onPath = (r: { status: string }): void => {
        noPath ||= r.status === "noPath";
      };
      (bot as unknown as NodeJS.EventEmitter).on("path_update", onPath);
      const r = simWalk(bot, [spec.x, spec.y, spec.z], spec.range, 400);
      (bot as unknown as NodeJS.EventEmitter).off("path_update", onPath);
      if (noPath || !r.reached) throw new Error(`${label}: stopped at ${fmtPos(r.at)}`);
    });
    leg.end();
  } catch (err) {
    failure = err as Error;
  }
  return { failure, row: leg.row, lines, admitted, at: bot.entity.position };
}

test("a dry leg meets no water, admits none and is no finding", async () => {
  const r = await walk(harbour(false, true));
  assert.equal(r.failure, undefined);
  assert.equal(r.row, undefined);
  assert.equal(r.admitted, 0);
});

test("without the flooded leg, a body the water lifted cannot walk it (the defect, reproduced)", async () => {
  assert.ok((await walk(harbour(true, true), false)).failure);
});

test("a flooded leg is swum to its own end and told with its name, step and place", async () => {
  const r = await walk(harbour(true, true));
  assert.equal(r.failure, undefined, r.failure?.message);
  assert.ok(r.at.y >= 62.9 && r.at.z >= 7, `ended at ${fmtPos([r.at.x, r.at.y, r.at.z])}`);
  assert.equal(r.admitted, 1);
  assert.deepEqual(r.row?.place, [0, 58, 0]);
  assert.match(r.lines[0]!, /reach obj\/quay: water stands at \[0, 58, 0\], where the leg was proven dry/);
  const rows = [r.row!];
  assert.match(floodedLegFindings(rows)[0]!, /reach obj\/quay \(step 81\): water stood at \[0, 58, 0\]/);
  assert.equal(floodedLegLine(rows), "flooded legs: 1 leg(s) proven dry were met by water, 1 swum to their end");
  assert.equal(floodedLegLine([]), "flooded legs: 0 leg(s) proven dry were met by water, 0 swum to their end");
});

test("a flooded way with no way out of it fails the walk", async () => {
  const r = await walk(harbour(true, false));
  assert.ok(r.failure, "the walk passed with no way out of the water");
  assert.equal(r.row?.tookMs, undefined);
  assert.match(floodedLegFindings([r.row!])[0]!, /did not come to the leg's end/);
  assert.match(floodedLegLine([r.row!]), /1 leg\(s\) proven dry were met by water, 0 swum/);
});

/** A leg over a scripted world: which cells are wet, and what the clock reads. */
function scripted(goals: readonly GoalSpec[], wet: readonly Vec3Tuple[], proven: readonly Vec3Tuple[]) {
  const clock = { ms: 0 };
  const keys = new Set(wet.map((c) => c.join(",")));
  const io: FloodedLegIo = {
    water: (c) => keys.has(c.join(",")),
    feet: () => undefined,
    admit: () => {},
    now: () => clock.ms,
    log: () => {},
  };
  return { leg: new FloodedLeg(io, goals, proven, "leg", 1), clock };
}

const at = (x: number, y: number, z: number, range = 1): GoalSpec => ({ x, y, z, range });

test("a leg met by water fails past its bound", () => {
  const goals = [at(0, 58, 0), at(0, 58, 10)];
  const { leg, clock } = scripted(goals, [[0, 58, 0]], [[0, 58, 0], [0, 58, 10]]);
  assert.equal(leg.before(goals[0]!), goals[0]);
  assert.equal(leg.row?.boundMs, FLOODED_GRACE_MS + 10_000);
  clock.ms = leg.row!.boundMs;
  leg.end();
  clock.ms += 1;
  assert.throws(() => leg.end(), /did not come to the leg's end within 40 s/);
});

test("water at a goal the build never proved a stand in is no finding", () => {
  const goals = [at(0, 63, 0), at(0, 62, 2, 3)];
  const { leg } = scripted(goals, [[0, 62, 2]], [[0, 63, 0]]);
  for (const g of goals) assert.equal(leg.before(g), g);
  assert.equal(leg.row, undefined);
});

test("the leg's end is owed even under water, and a climb whose foot is under it is swum to", () => {
  const climb = { from: [0, 58, 1], to: [0, 62, 1], bottom: [0, 58, 1], top: [0, 61, 1], block: "ladder", facing: undefined } as const;
  const goals = [at(0, 58, 0), { ...at(0, 62, 1), climb }, at(0, 58, 4)];
  const wet: Vec3Tuple[] = [[0, 58, 0], [0, 59, 0], [0, 58, 1], [0, 58, 4], [0, 59, 4]];
  const { leg } = scripted(goals, wet, wet);
  assert.equal(leg.before(goals[0]!), undefined);
  assert.deepEqual(leg.before(goals[1]!), at(0, 62, 1));
  assert.equal(leg.before(goals[2]!), goals[2]);
});
