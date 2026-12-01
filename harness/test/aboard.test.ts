// spec-0150 §2, §15 round 2: the three inputs made aboard, as functions of an
// input, over a scripted client — and through the performer's aboard seam.

import { test } from "node:test";
import assert from "node:assert/strict";
import type { Entity } from "prismarine-entity";
import type { Vec3Tuple } from "../src/critical-path.ts";
import { freshState, type Input, type PerformerState } from "../src/input.ts";
import {
  aboardSeam,
  dismountVehicle,
  driveAboard,
  drivePoints,
  mountVehicle,
  seatOfBody,
  type AboardBot,
  type AboardContext,
  type RideReading,
  type Seat,
} from "../src/executor/aboard.ts";
import { DISMOUNT_TICKS, perform, type PerformContext } from "../src/executor/perform.ts";

interface Written {
  readonly name: string;
  readonly data: Record<string, unknown>;
}

/** A tracked body as the client holds it. */
function body(id: number, name: string, type: string, x: number, y: number, z: number, height = 0.56): Entity {
  return {
    id,
    name,
    type,
    height,
    position: { x, y, z, offset: (dx: number, dy: number, dz: number) => ({ x: x + dx, y: y + dy, z: z + dz }) },
  } as unknown as Entity;
}

/**
 * A scripted client and server: every packet written, every look, every click,
 * every reading of the seat and every wait, in order; the server's readings of
 * the seat scripted in turn (the last one repeats).
 */
function scripted(
  reads: RideReading[],
  opts: { entities?: Record<string, Entity>; resync?: boolean; overAfter?: number; heldBudgetMs?: number } = {},
) {
  const written: Written[] = [];
  const events: string[] = [];
  const looks: { point: { x: number; y: number; z: number }; force: boolean | undefined }[] = [];
  const clicked: Entity[] = [];
  const queue = [...reads];
  const position = {
    x: 0,
    y: 0,
    z: 0,
    set(x: number, y: number, z: number) {
      Object.assign(this, { x, y, z });
    },
  };
  const bot = {
    entity: { position },
    entities: opts.entities ?? {},
    vehicle: null,
    lookAt: async (point: { x: number; y: number; z: number }, force?: boolean) => {
      looks.push({ point, force });
      events.push("look");
    },
    mount: (e: Entity) => {
      clicked.push(e);
      events.push(`click #${e.id}`);
    },
    _client: {
      write: (name: string, data: Record<string, unknown>) => {
        written.push({ name, data });
        events.push(name === "player_input" ? `player_input shift=${String((data["inputs"] as { shift?: boolean }).shift)}` : name);
      },
    },
  };
  const ctx: AboardContext = {
    bot: bot as unknown as AboardBot,
    readSeat: async (vehicle) => {
      events.push(`read ${vehicle}`);
      return queue.length > 1 ? queue.shift()! : queue[0]!;
    },
    resync: async () => {
      events.push("resync");
      return opts.resync ?? true;
    },
    clock: {
      deadline: () => ({ asked: 0 }),
      over: (d) => (d as { asked: number }).asked++ >= (opts.overAfter ?? 2),
      spent: () => "the scripted deadline",
      waitTicks: async (ticks) => {
        events.push(`wait ${ticks} game ticks`);
      },
    },
    heldBudgetMs: opts.heldBudgetMs ?? 1000,
  };
  const of = (name: string) => written.filter((w) => w.name === name);
  return { ctx, written, events, looks, clicked, of };
}

const boat = body(9, "oak_boat", "other", 4.5, 3, 3.5);
const mountBoat: Input = {
  do: "mount",
  granted: false,
  stand: [3, 4, 3],
  aboard: "vehicle/gull",
  vehicle_kind: "boat",
  body: [[4, 4, 3], [4, 3, 3]],
};
const medium: Vec3Tuple[] = [[4, 3, 3], [5, 3, 3], [6, 3, 3]];
const goBoat: Input = { do: "go", granted: false, stand: [6, 3, 3], aboard: "vehicle/gull", medium, rate: 5 };
const leave: Input = { do: "dismount", granted: false, aboard: "vehicle/gull" };
const gull: Seat = { vehicle: "vehicle/gull", kind: "boat" };

test("the seat a mount names is the lowest cell of its body's column", () => {
  assert.deepEqual(seatOfBody([[4, 4, 3], [4, 3, 3]]), [4, 3, 3]);
  assert.equal(seatOfBody([]), undefined);
});

test("mount: the vehicle's body is clicked, never a click box nearer the bot, and the server is read only after the click", async () => {
  const s = scripted(
    [
      { riding: false, pos: [3.5, 4, 3.5] },
      { riding: true, pos: [4.5, 3.11, 3.5] },
    ],
    {
      entities: {
        1: body(1, "player", "player", 3.5, 4, 3.5),
        2: body(2, "interaction", "other", 4.5, 4.9, 2.5),
        3: body(3, "item", "other", 4.5, 3, 3.4),
        9: boat,
      },
    },
  );
  const b = await mountVehicle(s.ctx, mountBoat);
  assert.ok(b.ok, JSON.stringify(b));
  assert.equal(s.clicked.length, 1);
  assert.equal(s.clicked[0]!.id, 9, "the boat, not the click box, the item or the bot");
  assert.equal(s.looks.length, 1);
  assert.equal(s.looks[0]!.force, true, "a forced look");
  assert.deepEqual([s.looks[0]!.point.x, s.looks[0]!.point.z], [4.5, 3.5]);
  assert.ok(Math.abs(s.looks[0]!.point.y - 3.28) < 1e-9, "at the body's middle");
  assert.deepEqual(s.events, ["look", "click #9", "read vehicle/gull", "read vehicle/gull"], "read after the click, until seated");
  assert.equal(s.written.length, 0, "a mount writes no packet of its own beside the click");
  assert.deepEqual(b.ok && b.seat, { vehicle: "vehicle/gull", kind: "boat" });
});

test("mount fails by name: no body (target), a click the server does not seat (input), a step without its keys (refused)", async () => {
  const none = await mountVehicle(scripted([{ riding: false, pos: [0, 0, 0] }]).ctx, mountBoat);
  assert.ok(!none.ok && none.cls === "target" && /no body stands within 3 blocks of the seat \[4,3,3\]/.test(none.why), JSON.stringify(none));
  const s = scripted([{ riding: false, pos: [3.5, 4, 3.5] }], { entities: { 9: boat }, overAfter: 3 });
  const unseated = await mountVehicle(s.ctx, mountBoat);
  assert.ok(!unseated.ok && unseated.cls === "input" && /did not seat the bot on the vehicle after the click/.test(unseated.why));
  assert.equal(s.events.filter((e) => e.startsWith("read")).length, 4, "read once, then once a poll until the grace is over");
  const keyless = await mountVehicle(scripted([]).ctx, { do: "mount", granted: false, aboard: "vehicle/gull" });
  assert.ok(!keyless.ok && keyless.cls === "refused");
});

test("go aboard: a boat is driven by reported moves at its float, one a tick, and no player_input is written", async () => {
  const s = scripted([{ riding: true, pos: [6.5, 3.11, 3.5] }]);
  const d = await driveAboard(s.ctx, goBoat, { ...gull, y: 3.52 }, { start: { riding: true, pos: [4.5, 3.11, 3.5] } });
  assert.equal(d.verdict, "arrived", d.why);
  const moves = s.of("vehicle_move").map((w) => w.data as { x: number; y: number; z: number });
  const want = drivePoints(medium, 5, () => 3.52);
  assert.equal(moves.length, want.length);
  assert.ok(moves.length > 0, "the drive binds to its moves");
  assert.ok(moves.every((m) => m.y === 3.52), "driven at the height the ride before it reported");
  assert.deepEqual([moves.at(-1)!.x, moves.at(-1)!.z], [6.5, 3.5]);
  assert.equal(s.of("player_input").length, 0, "the drive neither sets nor releases a sneak");
  assert.equal(d.serverSeen, 2);
  process.stdout.write(`go aboard: ${moves.length} vehicle_move, ${s.of("player_input").length} player_input\n`);
});

test("go aboard fails by name: not seated when it begins, unseated on the way, held past the budget, short of the last cell", async () => {
  const notSeated = await driveAboard(scripted([{ riding: false, pos: [4.5, 4, 3.5] }]).ctx, goBoat, gull);
  assert.equal(notSeated.verdict, "not-seated");
  const unseated = await driveAboard(scripted([{ riding: false, pos: [5.5, 4, 3.5] }]).ctx, goBoat, gull, {
    start: { riding: true, pos: [4.5, 3.11, 3.5] },
  });
  assert.equal(unseated.verdict, "unseated");
  assert.match(unseated.why!, /unseated the bot before the ride's end/);
  const long: Input = { ...goBoat, medium: Array.from({ length: 9 }, (_, i) => [i, 3, 0] as Vec3Tuple), stand: [8, 3, 0] };
  const held = scripted([{ riding: true, pos: [0.5, 3.11, 0.5] }], {
    heldBudgetMs: 0,
    entities: { 7: body(7, "drowned", "hostile", 1.4, 2, 0.5) },
  });
  const h = await driveAboard(held.ctx, long, gull, { start: { riding: true, pos: [0.5, 3.11, 0.5] } });
  assert.equal(h.verdict, "held");
  assert.match(h.why!, /did not take the ride; within 3 blocks: drowned at \[1\.4, 2\.0, 0\.5\]/);
  // Taken at the stretch's end within a block across, and held far above the last cell.
  const short = await driveAboard(scripted([{ riding: true, pos: [6.5, 12, 3.5] }]).ctx, goBoat, gull, {
    start: { riding: true, pos: [4.5, 3.11, 3.5] },
  });
  assert.equal(short.verdict, "short");
  assert.match(short.why!, /not at the medium's last cell \[6,3,3\]/);
});

test("go aboard: a cart is waited for on its rails, never driven", async () => {
  const s = scripted([
    { riding: true, pos: [6.5, 3, 3.5] },
    { riding: true, pos: [10.5, 3, 3.5] },
  ]);
  const cart: Input = { ...goBoat, medium: Array.from({ length: 7 }, (_, i) => [4 + i, 3, 3] as Vec3Tuple), rate: 10.4, stand: [10, 3, 3] };
  const d = await driveAboard(s.ctx, cart, { vehicle: "vehicle/gull", kind: "minecart" }, { start: { riding: true, pos: [4.5, 3, 3.5] } });
  assert.equal(d.verdict, "arrived", d.why);
  assert.equal(s.written.length, 0, "no packet: the rails carry it");
});

test("dismount: shift set, eight game ticks, shift released, then the server seats the body on nothing and places it", async () => {
  const s = scripted([{ riding: false, pos: [6.5, 4, 3.5] }]);
  const d = await dismountVehicle(s.ctx, gull);
  assert.ok(d.ok);
  assert.equal(DISMOUNT_TICKS, 8);
  assert.deepEqual(s.events, [
    "player_input shift=true",
    "wait 8 game ticks",
    "player_input shift=false",
    "read vehicle/gull",
    "resync",
  ]);
  assert.deepEqual(
    s.of("player_input").map((w) => w.data),
    [{ inputs: { shift: true } }, { inputs: { shift: false } }],
  );
  const stays = await dismountVehicle(scripted([{ riding: true, pos: [6.5, 3.11, 3.5] }]).ctx, gull);
  assert.ok(!stays.ok && /did not unseat the bot/.test(stays.why));
  const unplaced = await dismountVehicle(scripted([{ riding: false, pos: [6.5, 4, 3.5] }], { resync: false }).ctx, gull);
  assert.ok(!unplaced.ok && /did not position the bot/.test(unplaced.why));
});

test("through the performer's seam: mount, go aboard and dismount, each performed, the sneak the performer held kept", async () => {
  const s = scripted(
    [
      { riding: true, pos: [4.5, 3.11, 3.5] },
      { riding: true, pos: [6.5, 3.11, 3.5] },
      { riding: true, pos: [6.5, 3.11, 3.5] },
      { riding: false, pos: [6.5, 4, 3.5] },
    ],
    { entities: { 9: boat } },
  );
  const ctx = { aboard: aboardSeam(s.ctx) } as unknown as PerformContext;
  const state: PerformerState = freshState();
  const kinds: string[] = [];
  const sneaks: boolean[] = [state.sneaking];
  for (const input of [mountBoat, goBoat, leave]) {
    const r = await perform(ctx, input, state);
    assert.equal(r.ends, "performed", JSON.stringify(r));
    kinds.push(r.do);
    sneaks.push(state.sneaking);
    if (input.do !== "dismount") assert.equal(state.aboard, "vehicle/gull", `${input.do} leaves the body seated`);
  }
  assert.deepEqual(kinds, ["mount", "go", "dismount"]);
  assert.equal(state.aboard, undefined, "the dismount leaves it on foot");
  assert.ok(sneaks.every((x) => x === false), "no call aboard changes the performer's sneak");
  const inputs = s.of("player_input").map((w) => (w.data["inputs"] as { shift: boolean }).shift);
  assert.deepEqual(inputs, [true, false], "the only player_input of the three is the dismount's, and the last releases the sneak");
  const firstShift = s.events.indexOf("player_input shift=true");
  const lastMove = s.events.lastIndexOf("vehicle_move");
  assert.ok(lastMove >= 0 && lastMove < firstShift, "every move of the drive is written before the dismount's shift");
  process.stdout.write(
    `aboard seam: 3 of 3 inputs performed; ${s.of("vehicle_move").length} vehicle_move, ` +
      `${inputs.length} player_input (dismount only), sneak held aboard 0 time(s)\n`,
  );
});

test("through the seam: a drive with no seat, a seat the server does not hold, and a held leg fail by name", async () => {
  const state: PerformerState = { ...freshState(), aboard: "vehicle/gull" };
  const noSeat = await aboardSeam(scripted([]).ctx).go(goBoat, state);
  assert.equal(noSeat.ends, "failed");
  assert.equal(noSeat.finding?.class, "input");
  const s = scripted([{ riding: false, pos: [5.5, 4, 3.5] }]);
  const off = await aboardSeam(s.ctx, gull).go(goBoat, state);
  assert.equal(off.finding?.class, "input");
  assert.equal(state.aboard, undefined, "a body the server unseated sits in nothing");
  const stuck = scripted([{ riding: true, pos: [0.5, 3.11, 0.5] }], { heldBudgetMs: 0 });
  const held = await aboardSeam(stuck.ctx, gull).go({ ...goBoat, medium: Array.from({ length: 9 }, (_, i) => [i, 3, 0] as Vec3Tuple) }, {
    ...freshState(),
    aboard: "vehicle/gull",
  });
  assert.equal(held.finding?.class, "leg", "a leg aboard the server does not take");
});
