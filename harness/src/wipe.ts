// The party's fall (spec-0153 §2): the `wipe` step, performed on every bot of
// the run. Pure of mineflayer's types, so the whole step is unit-tested on fakes.
//
// The bots are killed by command, held on the death screen until every one of
// them is down — a party that falls one by one has not fallen together — and
// respawned as a player respawns. The step passes when the trigger's own marker
// arrives after that, once, and each bot heard it standing on the seat the build
// proved the party comes back on.

import type { BracketedReply } from "./command-reply.ts";
import type { Vec3Tuple, WipeStep } from "./critical-path.ts";
import { parseCompletionMarker } from "./markers.ts";
import { isRejection } from "./rejection.ts";

/** How far from the seat's own point a body may be put down (blocks). */
export const SEAT_TOLERANCE = 0.75;
/** How long the server is given to put every bot down after the commands. */
export const FALL_TIMEOUT_MS = 15_000;
/** How long the whole party lies down together before the first one gets up: one
 * human beat, many server ticks. */
export const DOWN_TOGETHER_MS = 1_000;
/**
 * How long the return may take, by the wall: the longest respawn wait a
 * campaign may declare (120 s, spec-0077) and the respawn itself.
 */
export const RETURN_TIMEOUT_MS = 150_000;
/** How long the marker may take once every bot is back in play. */
export const MARKER_GRACE_MS = 10_000;
/** How long a second firing of the same wipe is listened for. */
export const ONCE_SETTLE_MS = 1_000;
const POLL_MS = 50;

/** One bot of the run, as the `wipe` step reads and drives it. */
export interface WipeBody {
  readonly name: string;
  /** Hold the bot on the death screen until {@link getUp}. */
  hold(): void;
  /** Whether it has died since {@link hold}. */
  down(): boolean;
  /** Take the respawn. */
  getUp(): void;
  /** Whether it is alive and in play again. */
  back(): boolean;
  /** How many times it has heard the trigger's marker since {@link hold}. */
  heard(): number;
  /** Where the server had last put it when it first heard the marker. */
  stoodAt(): Vec3Tuple | undefined;
  /** Milliseconds from the respawn to the marker, as this client was told both. */
  rose(): number | undefined;
  /** Drop every listener the watch installed. */
  done(): void;
}

export interface WipeIo {
  /** Send commands on the opped channel and return their bracketed reply. */
  ask(commands: readonly string[]): Promise<BracketedReply>;
  sleep(ms: number): Promise<void>;
  now(): number;
  log(line: string): void;
}

/** The slice of a mineflayer bot {@link watchBody} reads and writes. */
export interface WatchedBot {
  on(event: string, listener: (...args: never[]) => void): unknown;
  removeListener(event: string, listener: (...args: never[]) => void): unknown;
  readonly entity?: { readonly position?: { x: number; y: number; z: number } } | undefined;
  readonly health?: number;
  readonly game?: { readonly gameMode?: string } | undefined;
}

/**
 * The live half of a {@link WipeBody}: what the bot's own client is told.
 * `latch` holds its respawn: the owner of the bot's death handling waits on it.
 */
export function watchBody(
  name: string,
  bot: WatchedBot,
  campaignId: string,
  trigger: string,
  latch: RespawnLatch,
): WipeBody {
  let fallen = false;
  let heard = 0;
  let forced: Vec3Tuple | undefined;
  let stood: Vec3Tuple | undefined;
  let upAt: number | undefined;
  let took: number | undefined;
  const onDeath = (): void => {
    fallen = true;
    forced = undefined;
  };
  const onForced = (): void => {
    const p = bot.entity?.position;
    if (p) forced = [p.x, p.y, p.z];
    if (fallen) upAt ??= Date.now();
  };
  // The marker and the seat reach the client on one ordered stream, so what the
  // server had last said of the body when the marker arrives is where the
  // bundle found it — before anything the bundle itself then does to it.
  const onLine = (line: string): void => {
    const m = parseCompletionMarker(line);
    if (!m || m.campaignId !== campaignId || m.token !== trigger) return;
    heard += 1;
    if (heard > 1) return;
    stood = forced;
    if (upAt !== undefined) took = Date.now() - upAt;
  };
  const listeners = [
    ["death", onDeath],
    ["forcedMove", onForced],
    ["messagestr", onLine],
  ] as const;
  for (const [e, f] of listeners) bot.on(e, f as (...args: never[]) => void);
  return {
    name,
    hold: () => latch.hold(),
    down: () => fallen,
    getUp: () => latch.release(),
    back: () => fallen && (bot.health ?? 0) > 0 && bot.game?.gameMode !== "spectator",
    heard: () => heard,
    stoodAt: () => stood,
    rose: () => took,
    done: () => {
      latch.release();
      for (const [e, f] of listeners) bot.removeListener(e, f as (...args: never[]) => void);
    },
  };
}

/** Holds a bot's respawn while a `wipe` step has the party down. */
export class RespawnLatch {
  private pending: (() => void)[] = [];
  private held = false;
  hold(): void {
    this.held = true;
  }
  /** Run `respawn` now, or when the latch is released. */
  when(respawn: () => void): void {
    if (this.held) this.pending.push(respawn);
    else respawn();
  }
  release(): void {
    this.held = false;
    const due = this.pending;
    this.pending = [];
    for (const f of due) f();
  }
}

/** The `client_command` a player's Respawn button sends. */
export function pressRespawn(bot: {
  supportFeature(name: string): unknown;
  readonly _client: { write(name: string, params: object): void };
}): void {
  const payload = bot.supportFeature("respawnIsPayload") ? { payload: 0 } : { actionId: 0 };
  bot._client.write("client_command", payload);
}

/** The commands that put every bot down, one each, sent together. */
export function killCommands(names: readonly string[]): string[] {
  return names.map((n) => `/kill ${n}`);
}

/** Why `at` is not the seat, or `undefined`. */
export function judgeSeat(name: string, seat: Vec3Tuple, at: Vec3Tuple | undefined): string | undefined {
  if (at === undefined) return `${name} heard the wipe and the server never said where it stood`;
  const d = Math.hypot(at[0] - (seat[0] + 0.5), at[1] - seat[1], at[2] - (seat[2] + 0.5));
  return d <= SEAT_TOLERANCE
    ? undefined
    : `${name} came back at [${at.map((v) => v.toFixed(2)).join(", ")}], ${d.toFixed(2)} from the ` +
        `seat [${seat.join(", ")}] the build proves the party comes back on`;
}

/** Perform `step` on `bodies`, throwing on the first thing that does not hold. */
export async function performWipe(step: WipeStep, bodies: readonly WipeBody[], io: WipeIo): Promise<void> {
  if (bodies.length === 0) throw new Error(`wipe ${step.trigger}: the run has no bot to fall`);
  const until = async (done: () => boolean, ms: number): Promise<boolean> => {
    const deadline = io.now() + ms;
    while (!done()) {
      if (io.now() >= deadline) return false;
      await io.sleep(POLL_MS);
    }
    return true;
  };
  const names = (pick: (b: WipeBody) => boolean): string => bodies.filter(pick).map((b) => b.name).join(", ");
  try {
    for (const b of bodies) b.hold();
    const commands = killCommands(bodies.map((b) => b.name));
    const reply = await io.ask(commands);
    if (!reply.answered) throw new Error(`wipe ${step.trigger}: ${commands.join(" ; ")} was never answered`);
    const refused = reply.lines.find((l) => isRejection(l));
    if (refused !== undefined) throw new Error(`wipe ${step.trigger}: the server refused the fall: ${refused}`);
    // A body the server holds unhurtable answers the command and stands, so the
    // fall is read off each client, never off the reply.
    if (!(await until(() => bodies.every((b) => b.down()), FALL_TIMEOUT_MS))) {
      throw new Error(`wipe ${step.trigger}: ${names((b) => !b.down())} did not fall within ${FALL_TIMEOUT_MS}ms`);
    }
    await io.sleep(DOWN_TOGETHER_MS);
    if (bodies.some((b) => b.heard() > 0)) {
      throw new Error(`wipe ${step.trigger}: it fired with the whole party still down`);
    }
    for (const b of bodies) b.getUp();
    const deadline = io.now() + RETURN_TIMEOUT_MS;
    let backAt: number | undefined;
    while (!bodies.every((b) => b.heard() > 0)) {
      const now = io.now();
      if (backAt === undefined && bodies.every((b) => b.back())) backAt = now;
      if (now >= deadline || (backAt !== undefined && now >= backAt + MARKER_GRACE_MS)) {
        throw new Error(
          backAt === undefined
            ? `wipe ${step.trigger}: ${names((b) => !b.back())} never came back into play within ${RETURN_TIMEOUT_MS}ms`
            : `wipe ${step.trigger}: every bot of ${bodies.length} is back and ` +
              `${names((b) => b.heard() === 0)} never heard [dw:complete … ${step.trigger}]`,
        );
      }
      await io.sleep(POLL_MS);
    }
    await io.sleep(ONCE_SETTLE_MS);
    const failures = bodies.flatMap((b) => {
      const off = judgeSeat(b.name, step.seat, b.stoodAt());
      const again = b.heard() === 1 ? undefined : `${b.name} heard one wipe fire ${b.heard()} times`;
      return [off, again].filter((f) => f !== undefined);
    });
    if (failures.length > 0) throw new Error(`wipe ${step.trigger}: ${failures.join("; ")}`);
    io.log(
      `[wipe] ${step.trigger}: ${bodies.length} bot(s) fell together, came back on ` +
        `[${step.seat.join(", ")}] and heard it fire once; respawn to marker, ` +
        `each on its own client: ${bodies.map((b) => `${b.name} ${b.rose() ?? "?"}ms`).join(", ")}\n`,
    );
  } finally {
    for (const b of bodies) b.done();
  }
}
