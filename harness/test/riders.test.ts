// Where a mounted body is (`src/riders.ts`): asked of the server, put in the client's world.

import { test } from "node:test";
import assert from "node:assert/strict";

import { mountedNear, placeRiders, type RiddenEntity } from "../src/riders.ts";

class At {
  x: number;
  y: number;
  z: number;
  constructor(x: number, y: number, z: number) {
    this.x = x;
    this.y = y;
    this.z = z;
  }
  set(x: number, y: number, z: number): void {
    this.x = x;
    this.y = y;
    this.z = z;
  }
}

const body = (id: number, x: number, vehicle?: RiddenEntity): RiddenEntity & { position: At } => ({ id, uuid: `u-${id}`, position: new At(x, 64, 0), vehicle });

test("the mounted bodies near a point are the ones held there and the ones whose carrier is there", () => {
  const here = body(1, 0);
  const far = body(2, 50);
  const seatedHere = body(3, 50, here); // the client's place is stale: the carrier says it is here
  const gone = body(4, 0, far); // held here, carried away
  const top = body(5, 50, seatedHere); // a rider on a rider
  const elsewhere = body(6, 50, far);
  const self = body(7, 0, here);
  const all = [here, far, seatedHere, gone, top, elsewhere, self];
  assert.deepEqual(mountedNear(all, 7, { x: 0, y: 64, z: 0 }, 6).map((e) => e.id), [3, 4, 5]);
});

test("each is put where the server says, and one the server does not name stays", async () => {
  const far = body(2, 50);
  const gone = body(4, 0, far);
  const lost = body(8, 1, far);
  const asked: string[] = [];
  const reply = { answered: true, lines: ["[dw:perform 3 rider0 [50.0d, 63.4d, 0.0d]]", "No entity was found"] };
  const ask = { bot: "b", serial: 3, bracketed: async (c: readonly string[]) => (asked.push(...c), reply) };
  assert.equal(await placeRiders([far, gone, lost], undefined, { x: 0, y: 64, z: 0 }, 6, ask), 1);
  assert.deepEqual({ ...gone.position }, { x: 50, y: 63.4, z: 0 });
  assert.deepEqual({ ...lost.position }, { x: 1, y: 64, z: 0 });
  assert.equal(asked.length, 2);
  assert.match(asked[0]!, /^\/execute as u-4 run tellraw b /);
  // Nothing mounted near: nothing is asked.
  asked.length = 0;
  assert.equal(await placeRiders([body(1, 0)], undefined, { x: 0, y: 64, z: 0 }, 6, ask), 0);
  assert.equal(asked.length, 0);
});
