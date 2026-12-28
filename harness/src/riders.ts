// Where a mounted body is.
//
// The server sends no position for a body that rides another: a client places a
// passenger from its vehicle, every tick. mineflayer does not. It leaves the
// passenger at the point it was last told, which for a body summoned at a mark
// and then seated is the mark, however far the vehicle has carried it since. A
// pick cast in that world meets a body nobody sees, and misses the one that is
// there.
//
// The offset a rider sits at is the game's (its kind, its scale, the vehicle's
// attachment), so it is asked of the server and never computed here.

import type { BracketedReply } from "./command-reply.ts";
import type { Vec3Like } from "./crosshair.ts";
import { parseNbtList } from "./input.ts";

/** What the reading needs of a mineflayer entity. */
export interface RiddenEntity {
  readonly id: number;
  readonly uuid?: string;
  readonly position?: Vec3Like & { set?(x: number, y: number, z: number): unknown };
  readonly vehicle?: RiddenEntity | null;
}

/** The vehicle at the bottom of a stack of riders: the one body of it the server sends a position for. */
function carrier(e: RiddenEntity): RiddenEntity {
  let at = e;
  for (const seen = new Set([e]); at.vehicle && !seen.has(at.vehicle); at = at.vehicle) seen.add(at.vehicle);
  return at;
}

/** Every mounted body, but `self`, that the client holds within `radius` of `at`, or whose carrier is. */
export function mountedNear(entities: Iterable<RiddenEntity>, self: number | undefined, at: Vec3Like, radius: number): RiddenEntity[] {
  const near = (e: RiddenEntity): boolean =>
    e.position !== undefined && Math.hypot(e.position.x - at.x, e.position.y - at.y, e.position.z - at.z) <= radius;
  return [...entities].filter((e) => e.vehicle && e.uuid !== undefined && e.id !== self && (near(e) || near(carrier(e))));
}

/** The question of where one body is, asked by UUID and spoken to the bot alone. */
export function riderQuestion(serial: number, i: number, uuid: string, bot: string): string {
  return (
    `/execute as ${uuid} run tellraw ${bot} ` +
    JSON.stringify([`[dw:perform ${serial} rider${i} `, { nbt: "Pos", entity: "@s" }, "]"])
  );
}

/**
 * **Put every mounted body near `at` where the server holds it**, in the
 * client's own world, so whatever reads that world next reads the truth. A body
 * the server does not name is left where it was. Returns how many were placed.
 */
export async function placeRiders(
  entities: Iterable<RiddenEntity>,
  self: number | undefined,
  at: Vec3Like,
  radius: number,
  ask: { readonly bot: string; readonly serial: number; bracketed(commands: readonly string[]): Promise<BracketedReply> },
): Promise<number> {
  const riders = mountedNear(entities, self, at, radius);
  if (riders.length === 0) return 0;
  const reply = await ask.bracketed(riders.map((e, i) => riderQuestion(ask.serial, i, e.uuid!, ask.bot)));
  let placed = 0;
  riders.forEach((e, i) => {
    const pos = parseNbtList(ask.serial, `rider${i}`, reply.lines);
    if (pos?.length !== 3) return;
    e.position?.set?.(pos[0]!, pos[1]!, pos[2]!);
    placed += 1;
  });
  return placed;
}
