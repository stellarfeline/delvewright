// MineflayerExecutor: a ride step — a body carried by another (spec-0135 §6).
//
// The three inputs a ride makes aboard — the mount, the drive and the dismount —
// are functions of an input in `executor/aboard.ts` (spec-0150 §2), which this
// step calls; it keeps the walks to and from the vehicle, the steering item, the
// records, the census and the seat a ride that stays leaves.

import type { Entity } from "prismarine-entity";
import type { RideStep, Vec3Tuple } from "../critical-path.ts";
import { censusOf } from "../critical-path.ts";
import type { Input } from "../input.ts";
import { CENSUS_SETTLE_MS } from "./census.ts";
import { isRejection } from "../rejection.ts";
import { delay } from "./connection.ts";
import { LEDGER_POLL_MS, SCORE_TRACK_TIMEOUT_MS } from "./score.ts";
import { nextLegWaypoints } from "../waypoints.ts";
import type { MineflayerExecutor } from "../executor.ts";
import {
  DRIVE_HELD_BUDGET_MS,
  TICKS_PER_SECOND,
  dismountVehicle,
  driveAboard,
  mountVehicle,
  type AboardBot,
  type AboardContext,
  type RideReading,
  type Seat,
} from "./aboard.ts";

export {
  DRIVE_HELD_BACKOFF_MS,
  DRIVE_HELD_BUDGET_MS,
  DRIVE_STRETCH_BLOCKS,
  DRIVE_TAKEN_NEAR,
  MOUNT_GRACE_MS,
  VEHICLE_NEAR,
  arrivedAt,
  boardedBody,
  cellCentre,
  drivePoints,
  resumeIndex,
  stretchTaken,
  type RideReading,
} from "./aboard.ts";

/** Where {@link MineflayerExecutor.readRide} parks its answer (harness-owned). */
const RIDE_READ_STORAGE = "dw_harness:ride_read";

/** How long (ms) the server may take to position the bot after a ride. */
export const RESYNC_GRACE_MS = 3000;

/** One ride, for the run report (spec-0135 §6). */
export interface RideRecord {
  readonly vehicle: string;
  readonly kind: string;
  readonly mediumCells: number;
  /** Blocks the harness reported the vehicle moved (0 for a cart). */
  readonly reported: number;
  /** Blocks the server saw the rider moved, seat to arrival. */
  readonly serverSeen: number | null;
  /** The rider's server position on arrival. */
  readonly seat: Vec3Tuple | null;
  /** The cell left at, and whether the body stood there. */
  readonly leave: Vec3Tuple;
  readonly left: boolean;
  readonly passed: boolean;
  readonly why?: string;
}

/** The vehicle the bot sits in after a ride that stayed aboard (spec-0135 §5). */
export interface Aboard {
  readonly vehicle: string;
  /** The height the ride reported the vehicle at — a boat's, fixed at its float. */
  readonly y: number;
  /** The rider's server position where the ride ended. */
  readonly at: Vec3Tuple;
}

/**
 * Make every look the bot takes a forced one, until the returned release is
 * called. mineflayer stops its physics at a mount, and an unforced `lookAt`
 * waits for the physics tick that sends the look — so `activateBlock` and
 * `openContainer`, which look before they use, never return for a rider. A
 * forced look turns the body at once; the use packet carries its own cursor,
 * and the server judges the use from the rider's eye (the vanilla record §15).
 */
export function holdLooksForced(bot: { lookAt: (point: never, force?: boolean) => Promise<void> }): () => void {
  const original = bot.lookAt;
  bot.lookAt = (point: never) => original.call(bot, point, true);
  return () => {
    bot.lookAt = original;
  };
}

/** The tag every body of `vehicle` carries — the compiler's `dw_vehicle_<safe>`. */
export function vehicleTag(vehicle: string): string {
  const local = vehicle.includes("/") ? vehicle.slice(vehicle.indexOf("/") + 1) : vehicle;
  return `dw_vehicle_${local.replace(/[-/.]/g, "_")}`;
}

/** The three inputs a ride step makes aboard, as `executor/aboard.ts` takes them (spec-0150 §3). */
export function rideInputs(step: RideStep): { readonly mount: Input; readonly go: Input; readonly dismount: Input } {
  return {
    mount: { do: "mount", granted: false, stand: step.board, aboard: step.vehicle, vehicle_kind: step.kind, body: step.body },
    go: {
      do: "go",
      granted: false,
      stand: step.medium[step.medium.length - 1]!,
      aboard: step.vehicle,
      medium: step.medium,
      rate: step.rate,
    },
    dismount: { do: "dismount", granted: false, aboard: step.vehicle },
  };
}

/** The executor's methods this file holds; `executor.ts` installs them on its prototype. */
export const methods = {
  /**
   * Whether the server seats the bot on `tag`'s body, and the bot's server
   * `Pos`, read through `tellraw` because the delve seals command feedback
   * off. A refused or missing answer is an error, never a guess.
   */
  async readRide(this: MineflayerExecutor, tag: string): Promise<RideReading> {
    const bot = this.requireBot();
    const serial = ++this.posReads;
    const marker = `[dw:ride ${serial} `;
    const from = this.chatMark();
    bot.chat(`/data modify storage ${RIDE_READ_STORAGE} on set value 0`);
    bot.chat(
      `/execute store success storage ${RIDE_READ_STORAGE} on int 1 on vehicle if entity @s[tag=${tag}]`,
    );
    bot.chat(
      `/tellraw @s ${JSON.stringify([
        { text: marker },
        { nbt: "on", storage: RIDE_READ_STORAGE },
        { text: " " },
        { nbt: "Pos", entity: "@s" },
        { text: "]" },
      ])}`,
    );
    // Counted on the server's clock as well as the wall's: a server whose tick
    // stands still answers in the first tick after it (`server-deadline.ts`).
    const deadline = this.serverDeadline(SCORE_TRACK_TIMEOUT_MS);
    for (;;) {
      const lines = this.chatSince(from).lines;
      const refused = lines.find((l) => isRejection(l));
      if (refused !== undefined) throw new Error(`ride read refused: ${refused}`);
      for (const l of lines) {
        const m = /\[dw:ride \d+ (\d)b? \[(-?[\d.E-]+)d,\s*(-?[\d.E-]+)d,\s*(-?[\d.E-]+)d\]\]/.exec(l);
        if (m && l.includes(marker)) {
          return { riding: m[1] === "1", pos: [Number(m[2]), Number(m[3]), Number(m[4])] };
        }
      }
      if (this.deadlineOver(deadline)) {
        this.requireBot();
        throw new Error(`ride read: no answer in ${this.deadlineSpent(deadline)}`);
      }
      await delay(LEDGER_POLL_MS);
    }
  },

  /**
   * Have the server position the bot where it stands. mineflayer stops its
   * physics at a mount and starts it again only at the server's next position
   * packet, and a dismount by the sneak input sends none (the client's vehicle
   * stays stale, the vanilla record §4): until one comes the bot cannot walk.
   * A teleport to its own position is that packet and moves nothing. Returns
   * whether it came.
   */
  async resyncBody(this: MineflayerExecutor): Promise<boolean> {
    const bot = this.requireBot();
    const moved = new Promise<boolean>((resolve) => {
      const timer = setTimeout(() => {
        bot.removeListener("forcedMove", on);
        resolve(false);
      }, RESYNC_GRACE_MS);
      const on = (): void => {
        clearTimeout(timer);
        resolve(true);
      };
      bot.once("forcedMove", on);
    });
    bot.chat("/tp @s ~ ~ ~");
    return moved;
  },

  /**
   * Ride: walk to `board`, look at the vehicle's body and mount it, assert the
   * server seats the bot; drive a boat or a mount by reporting its position
   * along `medium` at `rate` (the steering item in hand for a mount that needs
   * one), or wait for the rails to carry a cart; assert the server's rider is
   * at the last medium cell; leave by the sneak input, assert the server
   * unseats the bot, and walk to `leave`.
   *
   * `leadsTo` is the objective of the step the ride carries the party to.
   * Its completion may come while the bot is still aboard — a reach that runs
   * a course is reached when the race is over, at the finish the ride crosses
   * (spec-0139 §4) — and what it does then (a crossing, a teleport) may unseat
   * the rider. The bot knows it by the completion marker: a ride the server
   * stops seating after that objective's marker arrived during the ride ends
   * there, by the completion, and is not "unseated before the ride's end".
   *
   * A ride that does not board goes on from aboard (spec-0135 §5): the server
   * must already seat the bot on the vehicle. A ride that stays ends aboard:
   * the bot is not unseated, and the next step's act is done from the seat.
   */
  /** Clear the seat a ride that stayed left the bot in, and its forced looks. */
  leaveSeat(this: MineflayerExecutor): void {
    this.aboard = undefined;
    this.releaseSeatLooks?.();
    this.releaseSeatLooks = undefined;
  },

  async ride(this: MineflayerExecutor, step: RideStep, leadsTo?: string): Promise<void> {
    const bot = this.requireBot();
    const record = (r: Omit<RideRecord, "vehicle" | "kind" | "mediumCells" | "leave">): void => {
      this.rides.push({
        vehicle: step.vehicle,
        kind: step.kind,
        mediumCells: step.medium.length,
        leave: step.leave,
        ...r,
      });
    };
    const failRide = (why: string, partial: Partial<RideRecord> = {}): never => {
      record({ reported: 0, serverSeen: null, seat: null, left: false, passed: false, why, ...partial });
      throw new Error(`ride ${step.vehicle} (${step.kind}): ${why}`);
    };
    const ctx: AboardContext = {
      bot: bot as unknown as AboardBot,
      readSeat: (vehicle) => this.readRide(vehicleTag(vehicle)),
      resync: () => this.resyncBody(),
      clock: {
        deadline: (ms) => this.serverDeadline(ms),
        over: (d) => this.deadlineOver(d as ReturnType<MineflayerExecutor["serverDeadline"]>),
        spent: (d) => this.deadlineSpent(d as ReturnType<MineflayerExecutor["serverDeadline"]>),
        // The ride's own wait, on the wall's clock, until the path is
        // performed and the performer's channel counts it on the server's.
        waitTicks: (ticks) => delay((ticks * 1000) / TICKS_PER_SECOND),
      },
      heldBudgetMs: this.driveHeldBudgetMs ?? DRIVE_HELD_BUDGET_MS,
    };
    const inputs = rideInputs(step);
    const wasAboard = this.aboard;
    this.leaveSeat();
    let start: RideReading | undefined;
    let clicked: Entity | undefined;
    let seat: Seat;
    if (!step.boards) {
      if (wasAboard?.vehicle !== step.vehicle) {
        failRide(
          `the ride goes on from aboard, and the bot sits in ${wasAboard?.vehicle ?? "nothing"} — ` +
            "the ride before it did not stay in this vehicle",
        );
      }
      seat = { vehicle: step.vehicle, kind: step.kind, y: wasAboard!.y };
    } else {
      this.rideBody = step.body;
      try {
        await this.walkTo(step.board, 0, `the boarding of ${step.vehicle}`, step.sneak);
      } finally {
        this.rideBody = [];
      }
      if (step.steeringItem !== undefined) {
        const want = step.steeringItem.replace(/^minecraft:/, "");
        const item = bot.inventory.items().find((i) => i.name === want);
        if (item === undefined) failRide(`the bot holds no ${step.steeringItem} to steer by`);
        await bot.equip(item!, "hand");
      }
      const boarded = await mountVehicle(ctx, inputs.mount, step.medium[0]!);
      if (!boarded.ok) failRide(boarded.why);
      const b = boarded as Extract<typeof boarded, { ok: true }>;
      clicked = b.clicked;
      start = b.reading;
      seat = wasAboard === undefined ? b.seat : { ...b.seat, y: wasAboard.y };
    }
    // The objective this ride carries the party to, completed during this
    // step: the ride ended by that completion wherever the rider then is.
    const endedByCompletion = (): boolean =>
      leadsTo !== undefined && this.completedObjectives.get(leadsTo) === this.currentStep;
    const d = await driveAboard(ctx, inputs.go, seat, start === undefined ? { ended: endedByCompletion } : { start, ended: endedByCompletion });
    const at = d.reading?.pos ?? null;
    const partial = { reported: d.reported, serverSeen: d.serverSeen ?? null, seat: at };
    switch (d.verdict) {
      case "not-seated":
        return failRide(d.why!);
      case "held":
      case "short":
        return failRide(d.why!, partial);
      case "ended": {
        const lastSeated = d.lastSeated!;
        const why =
          `ended by ${leadsTo}'s completion during the ride: last seated at ` +
          `${JSON.stringify(lastSeated.map((v) => Number(v.toFixed(2))))}, the server then holds the bot at ` +
          `${JSON.stringify(at!.map((v) => Number(v.toFixed(2))))}`;
        record({ reported: d.reported, serverSeen: d.serverSeen!, seat: lastSeated, left: true, passed: true, why });
        process.stderr.write(`[ride] ${step.vehicle} (${step.kind}): ${why}\n`);
        // The leaving walk is not walked: its proven leg is consumed, so the
        // next walk takes its own.
        if (this.waypoints) {
          this.legCursor = nextLegWaypoints(this.waypoints.legs, this.legCursor, step.leave).cursor;
        }
        return;
      }
      case "unseated": {
        const body =
          clicked === undefined
            ? ""
            : `; the client sees the body it boarded (${clicked.name ?? clicked.type}) at ` +
              `[${[clicked.position.x, clicked.position.y, clicked.position.z].map((v) => v.toFixed(2)).join(", ")}]` +
              (clicked.isValid === false ? ", removed" : "");
        return failRide(`${d.why!}${body}`, partial);
      }
      case "arrived":
        break;
    }
    const arrived = at!;
    const serverSeen = d.serverSeen!;
    const reported = d.reported;
    // spec-0135 §5: a ride whose objective waits for its own rider carries
    // that census. The bot, aboard, is the one body it counts: one census
    // period, then the datum is read on the server, and a count that
    // disagrees fails the ride by name.
    const tag = vehicleTag(step.vehicle);
    for (const row of censusOf(step)) {
      if (row.riders === undefined) continue;
      if (row.riders !== tag) {
        failRide(`its census \`${row.state}\` counts the riders of ${row.riders}, not of the vehicle ridden`, { reported, serverSeen, seat: arrived });
      }
      await delay(CENSUS_SETTLE_MS);
      const read = await this.askTerm({ objective: row.objective, holder: "#party", min: 1, max: 1, negate: false });
      const passed = read === true && row.count === 1;
      const detail =
        read === undefined
          ? `the server never said what \`${row.objective}\` holds`
          : read === false
            ? `the game's census of \`${row.state}\` does not read 1 with the bot aboard`
            : row.count === 1
              ? `\`${row.state}\` reads 1, the bot aboard`
              : `\`${row.state}\` reads 1 with the bot aboard, and the step needs ${row.count}: one bot is one rider`;
      this.censusResults.push({ state: row.state, placed: 1, passed, detail });
      process.stderr.write(`[census] ${row.state}: ${passed ? "counted" : "FAILED"} — ${detail}\n`);
      if (!passed) failRide(`census ${row.state}: ${detail}`, { reported, serverSeen, seat: arrived });
    }
    if (step.stays) {
      // spec-0135 §5: the act after this ride is done from the seat. The
      // client's own body stands where the server holds the rider, so the act
      // aims from the eye the server judges it by.
      this.aboard = { vehicle: step.vehicle, y: d.ridY!, at: arrived };
      this.releaseSeatLooks = holdLooksForced(bot as never);
      bot.entity.position.set(arrived[0], arrived[1], arrived[2]);
      record({ reported, serverSeen, seat: arrived, left: false, passed: true });
      process.stderr.write(
        `[ride] ${step.vehicle} (${step.kind}): ${step.medium.length} cell(s), reported ` +
          `${reported.toFixed(2)} block(s), server saw ${serverSeen.toFixed(2)}, aboard at ` +
          `${JSON.stringify(arrived.map((v) => Number(v.toFixed(2))))} for the act from the seat\n`,
      );
      return;
    }
    const left = await dismountVehicle(ctx, seat);
    if (!left.ok) failRide(left.why, { reported, serverSeen, seat: arrived });
    const off = (left as Extract<typeof left, { ok: true }>).reading;
    this.landingSwims = step.kind === "boat";
    try {
      const p = bot.entity.position;
      process.stderr.write(
        `[ride] ${step.vehicle}: left; the bot stands at [${p.x.toFixed(2)}, ${p.y.toFixed(2)}, ` +
          `${p.z.toFixed(2)}], the server holds it at ${JSON.stringify(off.pos.map((v) => Number(v.toFixed(2))))}\n`,
      );
      await this.walkTo(step.leave, 0, `the shore after ${step.vehicle}`, step.sneak);
    } finally {
      this.landingSwims = false;
    }
    record({ reported, serverSeen, seat: arrived, left: true, passed: true });
    process.stderr.write(
      `[ride] ${step.vehicle} (${step.kind}): ${step.medium.length} cell(s), reported ` +
        `${reported.toFixed(2)} block(s), server saw ${serverSeen.toFixed(2)}, left at ` +
        `${JSON.stringify(step.leave)}\n`,
    );
  },
};
