// spec-0150 §2: the three inputs made aboard — `mount`, `go` aboard and
// `dismount` — as functions of an input.
//
// Lifted from the ride step (`executor/ride.ts`, spec-0135 §6), which calls them
// and keeps its step, its records, its census and its walks until the path is
// performed (spec-0150 §15 round 4). The performer reaches them through its
// aboard seam (`executor/perform.ts`, `AboardSeam`), which `aboardSeam` fills.
//
// Each is a function of a bot, a channel that says whether the server seats the
// body on a vehicle and where it holds it, and an `Input` (`../input.ts`). None
// knows a step kind of the path, an objective or a census.
//
// - **mount**: the vehicle's body found beside the column `body` names, the body
//   turned to it with a forced look, the click, and the server read until it
//   seats the body on `aboard`. The stance is reached before it, by the leg the
//   step in front of it walks.
// - **go aboard**: a boat or a mount driven by the rider's reported moves
//   (`vehicle_move`, one a server tick) along `medium` at `rate`, a stretch at a
//   time, each stretch read back on the server and a held one reported on from
//   where the server holds it; a minecart waited for on its rails. The drive
//   writes no `player_input`, so it neither sets nor releases a sneak. Read
//   after: the server seats the body on the vehicle at the last medium cell.
// - **dismount**: `player_input {shift: true}`, eight game ticks,
//   `player_input {shift: false}`; read after: the server seats the body on
//   nothing, and a position packet of the server's has placed it.

import type { Entity } from "prismarine-entity";
import { TRANSPORT_NEAR, TRANSPORT_NEAR_Y, VEHICLE_KINDS, type Vec3Tuple, type VehicleKind } from "../critical-path.ts";
import type { FindingClass, Input, PerformerState, StepResult } from "../input.ts";
import { NON_COLLIDING_ENTITY_TYPES } from "../movement.ts";
import { delay } from "./connection.ts";
import { DISMOUNT_TICKS, type AboardSeam } from "./perform.ts";

/** Minecraft server ticks per second. */
export const TICKS_PER_SECOND = 20;

/** How long (ms) the server may take to seat the bot after the click. */
export const MOUNT_GRACE_MS = 3000;

/** How long (ms) between two readings of a seat the server has not yet given. */
export const MOUNT_POLL_MS = 250;

/** How far (blocks) a vehicle's body may stand from the seat and still be the one boarded. */
export const VEHICLE_NEAR = 3;

/**
 * How many blocks a driven ride reports before it asks the server where it
 * holds the rider. Under ten: the server refuses whole a reported move more
 * than ten blocks from where the vehicle stood when the tick began (the
 * vanilla record §5, T16), so a drive that ran on unread past a refusal could
 * never be taken again.
 */
export const DRIVE_STRETCH_BLOCKS = 4;

/** How far (blocks, horizontally) the rider may stand from the end of a stretch the server took. */
export const DRIVE_TAKEN_NEAR = 1;

/** How long (ms) a held drive waits before it reports on from where the server holds it. */
export const DRIVE_HELD_BACKOFF_MS = 500;

/**
 * How long (ms) a driven ride may stand held, summed over the ride, before it
 * fails by name: a body in the water ahead holds a boat (T16), and the body is
 * one that moves — a drowned of a wave — so the drive waits it out, then names
 * it.
 */
export const DRIVE_HELD_BUDGET_MS = 20000;

/** How long (ms) the last stretch of a drive settles before the server is read. */
export const DRIVE_ARRIVE_SETTLE_MS = 700;

/** How often (ms) a cart's rider is read while the rails carry it. */
export const CART_POLL_MS = 500;

/** How long (ms) past its travel time a cart may take to arrive. */
export const CART_SLACK_MS = 2000;

/** How long (ms) after the release of the sneak a dismount is read. */
export const DISMOUNT_SETTLE_MS = 600;

/** How far (blocks) from the held rider a body is named as what holds it. */
const HOLDER_NEAR = 3;

/** What the server says of the bot and a vehicle. */
export interface RideReading {
  /** The bot's root vehicle is the vehicle. */
  readonly riding: boolean;
  /** The bot's server `Pos`. */
  readonly pos: Vec3Tuple;
}

/** The vehicle the body sits in, as the inputs made aboard carry it from one to the next. */
export interface Seat {
  readonly vehicle: string;
  readonly kind: VehicleKind;
  /** The height a drive before this one reported the vehicle at — a boat's, fixed at its float. */
  readonly y?: number;
}

/** The subset of a mineflayer `Bot` the inputs made aboard drive. */
export interface AboardBot {
  readonly entity: { readonly position: { x: number; y: number; z: number; set(x: number, y: number, z: number): unknown } };
  readonly entities?: Readonly<Record<string, Entity>>;
  readonly vehicle?: { readonly position?: { readonly y: number } } | null;
  lookAt(point: Entity["position"], force?: boolean): Promise<void>;
  /** The click on the vehicle's body: `use_entity`, interact (`docs/reference/player-inputs.md` §1). */
  mount(entity: Entity): void;
  readonly _client: { write(name: string, params: Record<string, unknown>): void };
}

/** The server's clock as the inputs made aboard count it. */
export interface AboardClock<D = unknown> {
  /** A deadline `ms` from now, on the wall and on the server's clock. */
  deadline(ms: number): D;
  over(deadline: D): boolean;
  spent(deadline: D): string;
  /** Resolve once `ticks` game ticks have passed. */
  waitTicks(ticks: number): Promise<void>;
}

export interface AboardContext {
  readonly bot: AboardBot;
  /** Whether the server seats the body on `vehicle`, and where it holds the body. A refused answer throws. */
  readSeat(vehicle: string): Promise<RideReading>;
  /** Have the server position the body where it stands; whether its position packet came. */
  resync(): Promise<boolean>;
  readonly clock: AboardClock;
  /** How long (ms) a drive may stand held, summed, before it fails. */
  readonly heldBudgetMs: number;
}

/** A body the boarding click may be aimed at: what a body of a vehicle could be. */
interface Boardable {
  readonly name?: string;
  readonly type?: string;
  readonly position: { readonly x: number; readonly y: number; readonly z: number };
}

/**
 * The body a boarding click is aimed at: of the bodies within
 * {@link VEHICLE_NEAR} of the seat's centre on every axis, the one nearest
 * that centre. A player, a dropped item and a body nothing can sit on — a
 * click box, a display, a marker ({@link NON_COLLIDING_ENTITY_TYPES}) — is
 * never a vehicle, whatever stands nearest the bot: an `interact` over an
 * area stands its click boxes over a rim the boarding cell lies beside, and a
 * click on one of them seats nobody.
 */
export function boardedBody<E extends Boardable>(bodies: Iterable<E>, centre: Vec3Tuple): E | null {
  let best: E | null = null;
  let bestD = Infinity;
  for (const e of bodies) {
    if (e.type === "player" || e.name === "item") continue;
    if (e.name !== undefined && NON_COLLIDING_ENTITY_TYPES.includes(e.name)) continue;
    const dx = e.position.x - centre[0];
    const dy = e.position.y - centre[1];
    const dz = e.position.z - centre[2];
    if (Math.abs(dx) > VEHICLE_NEAR || Math.abs(dy) > VEHICLE_NEAR || Math.abs(dz) > VEHICLE_NEAR) continue;
    const d = Math.hypot(dx, dy, dz);
    if (d < bestD) {
      best = e;
      bestD = d;
    }
  }
  return best;
}

/** The centre of a medium cell, as a ridden body's reported position. */
export function cellCentre(c: Vec3Tuple, y: number): Vec3Tuple {
  return [c[0] + 0.5, y, c[2] + 0.5];
}

/**
 * The seat a mount's `body` names: the lowest cell of the column the vehicle's
 * body stands in at its mark (`VehiclePlan::body_cells`, the seat and the cell
 * above it), at its floor.
 */
export function seatOfBody(body: readonly Vec3Tuple[]): Vec3Tuple | undefined {
  let seat: Vec3Tuple | undefined;
  for (const c of body) if (seat === undefined || c[1] < seat[1]) seat = c;
  return seat;
}

/**
 * The reported positions along `medium` at `rate` blocks a second, one per
 * server tick: the medium's cell centres joined by straight runs, the y of
 * each point from `yOf`. Pure, for its unit test.
 */
export function drivePoints(
  medium: readonly Vec3Tuple[],
  rate: number,
  yOf: (cell: Vec3Tuple) => number,
): { readonly at: Vec3Tuple; readonly yaw: number }[] {
  const per = rate / TICKS_PER_SECOND;
  const out: { at: Vec3Tuple; yaw: number }[] = [];
  for (let i = 1; i < medium.length; i++) {
    const a = cellCentre(medium[i - 1]!, yOf(medium[i - 1]!));
    const b = cellCentre(medium[i]!, yOf(medium[i]!));
    const dx = b[0] - a[0];
    const dz = b[2] - a[2];
    const len = Math.hypot(dx, dz, b[1] - a[1]);
    const yaw = (Math.atan2(-dx, dz) * 180) / Math.PI;
    const n = Math.max(1, Math.ceil(len / per));
    for (let k = 1; k <= n; k++) {
      const t = k / n;
      out.push({ at: [a[0] + dx * t, a[1] + (b[1] - a[1]) * t, a[2] + dz * t], yaw });
    }
  }
  return out;
}

/**
 * Where a held drive goes on from: the index of the drive point, among
 * `points[from..=to]` — the stretch just reported — nearest (horizontally) to
 * where the server holds the rider. The next point reported is the one after
 * it. Pure, for its unit test.
 */
export function resumeIndex(
  points: readonly { readonly at: Vec3Tuple }[],
  held: Vec3Tuple,
  from: number,
  to: number,
): number {
  let best = from;
  let bestD = Infinity;
  for (let k = Math.max(0, from); k <= Math.min(to, points.length - 1); k++) {
    const p = points[k]!.at;
    const d = Math.hypot(p[0] - held[0], p[2] - held[2]);
    if (d < bestD) {
      bestD = d;
      best = k;
    }
  }
  return best;
}

/** Whether the server took a stretch: the rider stands within reach of its last point. */
export function stretchTaken(held: Vec3Tuple, end: Vec3Tuple): boolean {
  return Math.hypot(held[0] - end[0], held[2] - end[2]) <= DRIVE_TAKEN_NEAR;
}

/** Whether a server position is at `cell` within the landing tolerance. */
export function arrivedAt(pos: Vec3Tuple, cell: Vec3Tuple): boolean {
  return (
    Math.abs(pos[0] - (cell[0] + 0.5)) <= TRANSPORT_NEAR &&
    Math.abs(pos[2] - (cell[2] + 0.5)) <= TRANSPORT_NEAR &&
    Math.abs(pos[1] - cell[1]) <= TRANSPORT_NEAR_Y
  );
}

/** Horizontal-and-vertical distance between two positions. */
function dist(a: Vec3Tuple, b: Vec3Tuple): number {
  return Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
}

const fmt = (p: readonly number[], places = 2): string => JSON.stringify(p.map((v) => Number(v.toFixed(places))));

function vehicleKindOf(input: Input): VehicleKind | undefined {
  const k = input.vehicle_kind;
  return k !== undefined && (VEHICLE_KINDS as readonly string[]).includes(k) ? (k as VehicleKind) : undefined;
}

// ---------------------------------------------------------------------------
// mount

/** What a mount came to. */
export type Boarded =
  | { readonly ok: true; readonly reading: RideReading; readonly clicked: Entity; readonly seat: Seat }
  | { readonly ok: false; readonly cls: FindingClass; readonly why: string; readonly clicked?: Entity };

/**
 * **Mount** (`do: "mount"`): find the vehicle's body beside the seat `body`
 * names, turn to it with a forced look, click it, and read the server until it
 * seats the body on `aboard` or {@link MOUNT_GRACE_MS} runs out. Nothing is read
 * of the server before the click.
 *
 * `seatCell` is the seat as a ride step names it, its medium's first cell; the
 * ride step hands it until it is performed (spec-0150 §15 round 4). Every path
 * the compiler writes has the two equal (`VehiclePlan::body_cells` is the seat's
 * column, and a boarding ride's medium starts at the seat).
 */
export async function mountVehicle(ctx: AboardContext, input: Input, seatCell?: Vec3Tuple): Promise<Boarded> {
  const vehicle = input.aboard;
  const kind = vehicleKindOf(input);
  const seat = seatCell ?? (input.body === undefined ? undefined : seatOfBody(input.body));
  if (input.do !== "mount" || vehicle === undefined || kind === undefined || seat === undefined) {
    return {
      ok: false,
      cls: "refused",
      why: `a mount needs its \`aboard\`, a \`vehicle_kind\` of ${VEHICLE_KINDS.join(", ")} and its \`body\`, and the step states ${JSON.stringify({ do: input.do, aboard: vehicle, vehicle_kind: input.vehicle_kind, body: input.body })}`,
    };
  }
  const bot = ctx.bot;
  const centre = cellCentre(seat, seat[1]);
  const body = boardedBody(Object.values(bot.entities ?? {}), centre);
  if (body === null) {
    return { ok: false, cls: "target", why: `no body stands within ${VEHICLE_NEAR} blocks of the seat ${JSON.stringify(seat)}` };
  }
  await bot.lookAt(body.position.offset(0, (body.height ?? 0.5) / 2, 0), true);
  process.stderr.write(
    `[ride] ${vehicle}: clicking ${body.name ?? body.type} at ` +
      `[${[body.position.x, body.position.y, body.position.z].map((v) => v.toFixed(2)).join(", ")}]\n`,
  );
  bot.mount(body);
  const by = ctx.clock.deadline(MOUNT_GRACE_MS);
  let reading = await ctx.readSeat(vehicle);
  while (!reading.riding && !ctx.clock.over(by)) {
    await delay(MOUNT_POLL_MS);
    reading = await ctx.readSeat(vehicle);
  }
  if (!reading.riding) {
    const at = [body.position.x, body.position.y, body.position.z].map((v) => v.toFixed(2)).join(", ");
    return {
      ok: false,
      cls: "input",
      why:
        `the server did not seat the bot on the vehicle after the click — the body clicked was ` +
        `${body.name ?? body.type} at [${at}], the seat's centre at ${JSON.stringify(centre)}`,
      clicked: body,
    };
  }
  return { ok: true, reading, clicked: body, seat: { vehicle, kind } };
}

// ---------------------------------------------------------------------------
// go aboard

/** What a drive came to, and the readings a caller records it by. */
export interface Driven {
  /**
   * `arrived`: seated at the last medium cell. `ended`: unseated during the
   * drive after `ended` said so. `unseated`: unseated before the end. `short`:
   * seated, not at the last cell. `held`: held past the budget. `not-seated`:
   * the server did not seat the body when the drive began.
   */
  readonly verdict: "arrived" | "ended" | "unseated" | "short" | "held" | "not-seated";
  /** Why, for every verdict but `arrived`. */
  readonly why?: string;
  readonly start?: Vec3Tuple;
  /** The last reading taken. */
  readonly reading?: RideReading;
  /** The last position the server held the body at while it seated it. */
  readonly lastSeated?: Vec3Tuple;
  /** Blocks the harness reported the vehicle moved (0 for a cart). */
  readonly reported: number;
  /** Blocks the server saw the rider moved: to the last seat for `ended`, to the last reading otherwise. */
  readonly serverSeen?: number;
  /** The height the vehicle was reported at. */
  readonly ridY?: number;
  /** Where a waited-for rider was held, reading by reading. */
  readonly trace: readonly string[];
}

export interface DriveOptions {
  /** The reading a mount just took, which the drive begins from; read afresh when absent. */
  readonly start?: RideReading;
  /** Whether something the caller awaits has ended the ride: an unseat then is that ending. */
  readonly ended?: () => boolean;
}

/**
 * **Go aboard** (`do: "go"` with `aboard`): drive a boat or a mount along
 * `medium` at `rate`, or wait for a cart's rails to carry it, and read where
 * the server holds the rider. Writes `vehicle_move` and nothing else: no
 * `player_input`, so the sneak the server holds is the one it held before.
 */
export async function driveAboard(ctx: AboardContext, input: Input, seat: Seat, opts: DriveOptions = {}): Promise<Driven> {
  const medium = input.medium;
  const rate = input.rate;
  if (input.do !== "go" || medium === undefined || medium.length === 0 || rate === undefined) {
    return {
      verdict: "not-seated",
      why: `a \`go\` aboard needs its \`medium\` and its \`rate\`, and the step states ${JSON.stringify({ do: input.do, medium, rate })}`,
      reported: 0,
      trace: [],
    };
  }
  const bot = ctx.bot;
  const seatCell = medium[0]!;
  const last = medium[medium.length - 1]!;
  let reading: RideReading;
  if (opts.start === undefined) {
    reading = await ctx.readSeat(seat.vehicle);
    if (!reading.riding) {
      return {
        verdict: "not-seated",
        why: "the ride goes on from aboard, and the server does not seat the bot on the vehicle",
        reading,
        reported: 0,
        trace: [],
      };
    }
  } else {
    reading = opts.start;
  }
  const start = reading.pos;
  const ended = (): boolean => opts.ended?.() === true;
  let lastSeated = start;
  let reported = 0;
  let ridY = start[1];
  const trace: string[] = [];
  if (seat.kind === "minecart") {
    const travel = medium.length / rate;
    // The cart's travel is a span of the server's ticks: counted on its clock too.
    const by = ctx.clock.deadline(travel * 1000 + MOUNT_GRACE_MS + CART_SLACK_MS);
    const t0 = Date.now();
    while (!arrivedAt(reading.pos, last) && !ctx.clock.over(by)) {
      await delay(CART_POLL_MS);
      reading = await ctx.readSeat(seat.vehicle);
      if (reading.riding) lastSeated = reading.pos;
      trace.push(`${((Date.now() - t0) / 1000).toFixed(1)}s ${fmt(reading.pos)}` + (reading.riding ? "" : " unseated"));
      if (!reading.riding && ended()) break;
    }
  } else {
    const vehicleY = bot.vehicle?.position?.y;
    const y0 = seat.y ?? vehicleY ?? start[1];
    ridY = y0;
    process.stderr.write(
      `[ride] ${seat.vehicle}: seated, the server holds the rider at ${fmt(start)}; the ${seat.kind} is reported at y ` +
        `${y0.toFixed(2)}, from ${seat.y !== undefined ? "the ride before it" : vehicleY === undefined ? "the rider's seat" : "the client's vehicle"}\n`,
    );
    const yOf = seat.kind === "boat" ? (): number => y0 : (c: Vec3Tuple): number => c[1];
    // The drive is closed on the server: a stretch reported, then the server
    // asked where it holds the rider. A stretch it did not take — a body in
    // the water ahead holds a boat (the vanilla record §5, T16) — is reported
    // again from where it holds it, after a pause, until it is taken or the
    // held time runs past the budget.
    const points = drivePoints(medium, rate, yOf);
    const perStretch = Math.max(1, Math.ceil((DRIVE_STRETCH_BLOCKS * TICKS_PER_SECOND) / rate));
    let prev = cellCentre(seatCell, yOf(seatCell));
    let heldMs = 0;
    let holds = 0;
    let i = 0;
    while (i < points.length) {
      const end = Math.min(points.length, i + perStretch);
      for (let k = i; k < end; k++) {
        const p = points[k]!;
        bot._client.write("vehicle_move", { x: p.at[0], y: p.at[1], z: p.at[2], yaw: p.yaw, pitch: 0, onGround: true });
        // The client does not move a rider it steers itself: keep its own
        // position with the seat, so what is read of where the bot stands
        // during the ride (a cue that plays at the rider) is where it is.
        bot.entity.position.set(p.at[0], p.at[1], p.at[2]);
        reported += dist(prev, p.at);
        prev = p.at;
        await delay(1000 / TICKS_PER_SECOND);
      }
      if (end === points.length) await delay(DRIVE_ARRIVE_SETTLE_MS);
      reading = await ctx.readSeat(seat.vehicle);
      if (!reading.riding) break;
      lastSeated = reading.pos;
      const stretchEnd = points[end - 1]!.at;
      if (stretchTaken(reading.pos, stretchEnd)) {
        i = end;
        continue;
      }
      holds += 1;
      if (heldMs >= ctx.heldBudgetMs) {
        const at = reading.pos;
        const bodies = Object.values(bot.entities ?? {})
          .filter((e) => e !== (bot.entity as unknown) && e.type !== "player" && e.name !== seat.kind && !String(e.name ?? "").endsWith("boat"))
          .filter((e) => Math.hypot(e.position.x - at[0], e.position.z - at[2]) <= HOLDER_NEAR)
          .map((e) => `${e.name ?? e.type} at [${[e.position.x, e.position.y, e.position.z].map((v) => v.toFixed(1)).join(", ")}]`);
        return {
          verdict: "held",
          why:
            `the server held the rider at ${fmt(at)} for ${heldMs}ms over ${holds} stretch(es), short of ${fmt(stretchEnd)} — ` +
            `the server did not take the ride; ` +
            (bodies.length > 0 ? `within ${HOLDER_NEAR} blocks: ${bodies.join(", ")}` : `no body within ${HOLDER_NEAR} blocks of it`),
          start,
          reading,
          lastSeated,
          reported,
          serverSeen: dist(start, at),
          ridY,
          trace,
        };
      }
      process.stderr.write(
        `[ride] ${seat.vehicle}: held at ${fmt(reading.pos)}, short of ${fmt(stretchEnd)}; ` +
          `reporting on from there in ${DRIVE_HELD_BACKOFF_MS}ms\n`,
      );
      await delay(DRIVE_HELD_BACKOFF_MS);
      heldMs += DRIVE_HELD_BACKOFF_MS;
      i = resumeIndex(points, reading.pos, i === 0 ? 0 : i - 1, end - 1) + 1;
      prev = reading.pos;
      bot.entity.position.set(reading.pos[0], reading.pos[1], reading.pos[2]);
    }
    if (holds > 0) {
      process.stderr.write(`[ride] ${seat.vehicle}: held ${holds} time(s), ${heldMs}ms in all, and taken\n`);
    }
  }
  const base = { start, reading, lastSeated, reported, ridY, trace };
  if (!reading.riding && ended()) {
    return { ...base, verdict: "ended", serverSeen: dist(start, lastSeated) };
  }
  const serverSeen = dist(start, reading.pos);
  if (!reading.riding) {
    const held = trace.length > 0 ? `; the server's readings: ${trace.join(", ")}` : "";
    return { ...base, verdict: "unseated", serverSeen, why: `the server unseated the bot before the ride's end, last held at ${fmt(reading.pos)}${held}` };
  }
  if (!arrivedAt(reading.pos, last)) {
    return {
      ...base,
      verdict: "short",
      serverSeen,
      why:
        `the server holds the rider at ${fmt(reading.pos)}, not at the medium's last cell ${JSON.stringify(last)} — ` +
        `the server did not take the ride` +
        (trace.length > 0 ? `; the rider was held at ${trace.join(", ")}` : ""),
    };
  }
  process.stderr.write(`[ride] ${seat.vehicle}: arrived; the server holds the rider at ${fmt(reading.pos)}\n`);
  return { ...base, verdict: "arrived", serverSeen };
}

// ---------------------------------------------------------------------------
// dismount

/** What a dismount came to. */
export type Dismounted =
  | { readonly ok: true; readonly reading: RideReading }
  | { readonly ok: false; readonly why: string; readonly reading?: RideReading };

/**
 * **Dismount** (`do: "dismount"`): `player_input {shift: true}`, eight game
 * ticks ({@link DISMOUNT_TICKS}), `player_input {shift: false}`; then the
 * server must seat the body on nothing, and send the position packet that
 * places it (the library stops its physics at a mount and starts it again
 * only at that packet, `executor/ride.ts` `resyncBody`).
 */
export async function dismountVehicle(ctx: AboardContext, seat: Seat): Promise<Dismounted> {
  ctx.bot._client.write("player_input", { inputs: { shift: true } });
  await ctx.clock.waitTicks(DISMOUNT_TICKS);
  ctx.bot._client.write("player_input", { inputs: { shift: false } });
  await delay(DISMOUNT_SETTLE_MS);
  const reading = await ctx.readSeat(seat.vehicle);
  if (reading.riding) return { ok: false, why: "the sneak input did not unseat the bot", reading };
  if (!(await ctx.resync())) return { ok: false, why: "the server did not position the bot after it left the vehicle", reading };
  return { ok: true, reading };
}

// ---------------------------------------------------------------------------
// The performer's seam

const failed = (input: Input, cls: FindingClass, says: string): StepResult => ({ do: input.do, ends: "failed", finding: { class: cls, says } });

/** The class a drive that did not arrive fails as (spec-0150 §6.1): a seat not held is `input`, a leg aboard not taken is `leg`. */
function driveClass(verdict: Driven["verdict"]): FindingClass {
  return verdict === "held" || verdict === "short" ? "leg" : "input";
}

/**
 * **The aboard seam the performer takes** (`executor/perform.ts`): the three
 * functions above, each ending in the word §2 gives it (`performed`) when its
 * reading holds and `failed` with the class of §6.1 when it does not. The seat
 * the body sits in is carried from a mount to the drives and the dismount after
 * it; `seated` is the seat a body already sits in when the seam is made (a ride
 * before it that stayed aboard). The performer's state names the vehicle while
 * the body sits in it. No input made here writes a sneak but the dismount's, so
 * the performer's sneak is the one it held before every call.
 */
export function aboardSeam(ctx: AboardContext, seated?: Seat): AboardSeam {
  let seat = seated;
  const guarded = async (input: Input, run: () => Promise<StepResult>): Promise<StepResult> => {
    try {
      return await run();
    } catch (e) {
      return failed(input, "refused", e instanceof Error ? e.message : String(e));
    }
  };
  return {
    mount: (input: Input, state: PerformerState) =>
      guarded(input, async () => {
        const b = await mountVehicle(ctx, input);
        if (!b.ok) return failed(input, b.cls, b.why);
        seat = b.seat;
        state.aboard = b.seat.vehicle;
        return { do: "mount", ends: "performed", reading: `the server seats the body on ${b.seat.vehicle}, at ${fmt(b.reading.pos)}` };
      }),
    go: (input: Input, state: PerformerState) =>
      guarded(input, async () => {
        const vehicle = input.aboard ?? state.aboard;
        if (seat === undefined || seat.vehicle !== vehicle) {
          return failed(input, "input", `the step goes on aboard ${vehicle ?? "nothing"}, and the body sits in ${seat?.vehicle ?? "nothing"}`);
        }
        const d = await driveAboard(ctx, input, seat);
        if (d.verdict !== "arrived") {
          if (d.reading !== undefined && !d.reading.riding) {
            seat = undefined;
            state.aboard = undefined;
          }
          return failed(input, driveClass(d.verdict), d.why ?? d.verdict);
        }
        seat = { ...seat, y: d.ridY };
        return {
          do: "go",
          ends: "performed",
          reading: `the server seats the body on ${seat.vehicle} at the last medium cell, at ${fmt(d.reading!.pos)}`,
        };
      }),
    dismount: (input: Input, state: PerformerState) =>
      guarded(input, async () => {
        const vehicle = input.aboard ?? state.aboard;
        if (seat === undefined || (vehicle !== undefined && seat.vehicle !== vehicle)) {
          return failed(input, "input", `the step leaves ${vehicle ?? "a vehicle"}, and the body sits in ${seat?.vehicle ?? "nothing"}`);
        }
        const d = await dismountVehicle(ctx, seat);
        if (!d.ok) return failed(input, "input", d.why);
        const left = seat.vehicle;
        seat = undefined;
        state.aboard = undefined;
        return { do: "dismount", ends: "performed", reading: `the server seats the body on nothing, and has placed it, left ${left} at ${fmt(d.reading.pos)}` };
      }),
  };
}
