// spec-0150 §2: the performer — one input, made the way a player's client makes it.
//
// One function makes every input of the alphabet, for a play and for a verb alike.
// It knows the fourteen kinds and no step kind of the path, no objective and no
// trigger. It walks to the stance by the walker it is handed, turns to the aim,
// sets the hand, casts the client's own pick, sends the one packet the kind names
// with every field the step states, and takes the reading that says whether the
// game's state took it. What the input is for is never judged here: a play's
// outcome is judged once, after its last step, by whoever runs the perform.
//
// It is a function of a connected bot, a channel of questions to the server and a
// step, installed on no executor: the walker, the channel and the three inputs
// made aboard (`mount`, `go` aboard, `dismount`) are handed in.
//
// Five packets are written here with every field stated, because the library's
// call for each would make another input than the step states
// (`docs/reference/player-inputs.md` §1): `use_item` (its sequence is private to
// the library), `block_place` (sequence 0, the block's centre, a swing),
// `use_entity` for a use (`sneaking: false`, which stands a sneaking body up), and
// `block_dig` for a drop and for a release (no call writes either).

import type { PerformStep, Vec3Tuple } from "../critical-path.ts";
import type { BracketedReply } from "../command-reply.ts";
import { isRejection } from "../rejection.ts";
import { BotDeathError } from "../death.ts";
import {
  BLOCK_INTERACTION_REACH,
  boxOf,
  INTERACTION_REACH,
  pickEntity,
  rayBox,
  rayBlocks,
  type BlockNames,
  type BlockShapes,
  type Hitbox,
  type Vec3Like,
} from "../crosshair.ts";
import {
  clickedCell,
  countReading,
  cursorOf,
  directionOf,
  emptyHandQuestion,
  grantedActCommand,
  grantedGoCommand,
  handQuestion,
  HOTBAR_SLOTS,
  INVENTORY_SLOTS,
  inventoryEmptyQuestions,
  itemOnly,
  nbtReading,
  parseCount,
  parseNbtList,
  refusalOf,
  said,
  sameCell,
  cellOfPos,
  selectorAsSelf,
  slotFound,
  slotQuestions,
  sneakQuestion,
  turnHolds,
  windowSlotOf,
  wordOf,
  type FindingClass,
  type Input,
  type OutlineBox,
  type PerformerState,
  type StepResult,
} from "../input.ts";

/** The subset of a mineflayer `Bot` the performer drives. */
export interface PerformBot<I = unknown> {
  readonly username: string;
  readonly entity: {
    readonly position: Vec3Like;
    readonly yaw: number;
    readonly pitch: number;
    readonly onGround: boolean;
    readonly eyeHeight: number;
    /** The client's velocity, blocks a tick; a body still moving is let come to rest before it turns. */
    readonly velocity?: Vec3Like;
  };
  readonly inventory: { readonly slots: readonly (I | null | undefined)[] };
  setQuickBarSlot(slot: number): void;
  equip(item: I, destination: "hand"): Promise<void>;
  /** Clicks on the player's own inventory moving one window slot's stack to another. */
  moveSlotItem(source: number, dest: number): Promise<void>;
  lookAt(point: Vec3Like, force?: boolean): Promise<void>;
  setControlState(control: "sneak" | "jump", state: boolean): void;
  /** The client's physics loop, where the library writes a turn: present on a live client. */
  once?(event: "physicsTick", listener: () => void): unknown;
  readonly _client: {
    write(name: string, params: Record<string, unknown>): void;
    on(event: "acknowledge_player_digging", listener: (packet: { sequenceId: number }) => void): unknown;
    removeListener(event: "acknowledge_player_digging", listener: (packet: { sequenceId: number }) => void): unknown;
  };
}

/** The bot's op channel to the server: a bracketed reply, a body asked by UUID, the server's clock. */
export interface PerformChannel {
  bracketed(commands: readonly string[]): Promise<BracketedReply>;
  askBody(uuid: string, selects: readonly string[]): Promise<boolean[] | string>;
  /** Resolve once the server's game time has advanced `ticks` from now (`executor/clock.ts`). */
  waitForGameTicks(ticks: number, purpose: string): Promise<unknown>;
}

/** A tracked body, as the pick and the search for a target see it. */
export interface TrackedBody {
  readonly hitbox: Hitbox;
  readonly uuid: string | undefined;
  /** The entity type as the client names it (`pig`). */
  readonly type: string;
}

/** The world as the client holds it: block outlines, names, and the bodies it tracks. */
export interface PerformWorld {
  readonly shapes: BlockShapes;
  readonly names: BlockNames;
  /** Whether the door, trapdoor or fence gate in a cell stands open; `undefined` for any other block. */
  leafOpen(x: number, y: number, z: number): boolean | undefined;
  bodiesNear(at: Vec3Like, radius: number): readonly TrackedBody[];
}

/**
 * The walker over the leg the build proved, crouched when the sneak is held. A
 * string says where it stopped; `settled` says the step's own oracle passed
 * during the walk (a completion that carried the body away), so where the body
 * stands is not the stance's to judge.
 */
export interface Walker {
  walk(stand: Vec3Tuple, sneaking: boolean): Promise<string | undefined | { readonly settled: string }>;
  /** The body stands in `stand` already, and an act is made from there with no walk. */
  held(stand: Vec3Tuple): void;
}

/**
 * The three inputs made aboard, which the performer reaches through this seam.
 * `mount` is called after the performer's click on the vehicle's body (the
 * `use_entity` it writes, §2.1), and reads the seat.
 */
export interface AboardSeam {
  mount(input: Input, state: PerformerState): Promise<StepResult>;
  go(input: Input, state: PerformerState): Promise<StepResult>;
  dismount(input: Input, state: PerformerState): Promise<StepResult>;
}

export interface PerformContext<I = unknown> {
  readonly bot: PerformBot<I>;
  readonly channel: PerformChannel;
  /** Put every mounted body near a point where the server holds it (`riders.ts`), before the world is read for a pick. */
  riders(at: Vec3Like, radius: number): Promise<void>;
  world(): PerformWorld;
  readonly walker: Walker;
  readonly aboard: AboardSeam;
  /** Whether this perform's next question of `confirm` came and was answered `says` (`confirm.ts`), waited for. */
  answered(confirm: string, says: "yes" | "no"): Promise<boolean>;
}

/** How far around a body's exported feet a tracked body of its kind is looked for (§2.1). */
export const BODY_SEARCH_RADIUS = 4;

/** How long (ms) the acknowledgement of a written `sequence` may take before the step fails. */
export const ACK_TIMEOUT_MS = 5_000;

/** Game ticks between the two halves of a dismount's `player_input`: eight, as §2 states. */
export const DISMOUNT_TICKS = 8;

/** What a step failed of, in one value the caller records. */
class StepFailure extends Error {
  readonly cls: FindingClass;
  constructor(cls: FindingClass, says: string) {
    super(says);
    this.cls = cls;
  }
}

const fail = (cls: FindingClass, says: string): never => {
  throw new StepFailure(cls, says);
};

/** The direction the client's look points along (mineflayer's yaw and pitch, radians). */
export function clientLook(yaw: number, pitch: number): Vec3Like {
  return { x: -Math.sin(yaw) * Math.cos(pitch), y: Math.sin(pitch), z: -Math.cos(yaw) * Math.cos(pitch) };
}

/** A serial for the performer's readings, private to one process. */
let serials = 0;
const nextSerial = (): number => (serials += 1);

async function ask(ctx: PerformContext, commands: readonly string[], what: string): Promise<readonly string[]> {
  const reply = await ctx.channel.bracketed(commands);
  if (!reply.answered) fail("refused", `the server's answer to ${what} never closed`);
  const refused = reply.lines.find((l) => isRejection(l));
  if (refused !== undefined) fail("refused", `the server refused ${what}: ${refused}`);
  return reply.lines;
}

/** Ask the server where the body's feet are. */
async function serverPos(ctx: PerformContext): Promise<number[]> {
  const serial = nextSerial();
  const lines = await ask(ctx, [nbtReading(serial, "Pos")], "the body's position");
  const pos = parseNbtList(serial, "Pos", lines);
  if (pos === undefined || pos.length !== 3) return fail("refused", "the server spoke no position for the body");
  return pos;
}

/**
 * **Whether feet at `pos` stand in the cell `stand`**, by the build's rule
 * (`World::feet_16_fp`): the standing cell is the one above the block that bears
 * the body, whatever height that block's top has. On a slab, a mud flat or a
 * lying chain the feet are inside the block's own cell, one below the stance;
 * they count only when a block of that course, under the body, tops out at them.
 */
export function standsIn(pos: readonly number[], stand: Vec3Tuple, shapes: BlockShapes): boolean {
  const cell = cellOfPos(pos);
  if (sameCell(cell, stand)) return true;
  if (!sameCell([cell[0], cell[1] + 1, cell[2]], stand)) return false;
  const [x, y, z] = [pos[0]!, pos[1]!, pos[2]!];
  for (let cx = Math.floor(x - HALF_BODY); cx <= Math.floor(x + HALF_BODY); cx += 1) {
    for (let cz = Math.floor(z - HALF_BODY); cz <= Math.floor(z + HALF_BODY); cz += 1) {
      const bears = (shapes(cx, cell[1], cz) ?? []).some(
        (b) =>
          Math.abs(b.max.y - y) < STAND_SLACK &&
          b.min.x < x + HALF_BODY && b.max.x > x - HALF_BODY && b.min.z < z + HALF_BODY && b.max.z > z - HALF_BODY,
      );
      if (bears) return true;
    }
  }
  return false;
}

/** Half the width of a player's body. */
const HALF_BODY = 0.3;
/** How far the feet may read from the top that bears them: less than half a sixteenth. */
const STAND_SLACK = 0.03;

/** Walk to the stance, when the body is not in it, and read the server's cell of the body. */
async function reachStance(ctx: PerformContext, stand: Vec3Tuple, state: PerformerState, walk = false): Promise<string> {
  const p = ctx.bot.entity.position;
  // A `go` always walks its leg — a body already standing in the cell walks
  // the leg the build exported into it as a walk of nothing, and the leg is
  // consumed in path order; an act's stance is walked only when the body is
  // not there yet.
  if (walk || !standsIn([p.x, p.y, p.z], stand, ctx.world().shapes)) {
    const stopped = await ctx.walker.walk(stand, state.sneaking);
    if (typeof stopped === "object") return `the walk was settled before the stance: ${stopped.settled}`;
    if (stopped !== undefined) fail("leg", `the body could not get to ${JSON.stringify(stand)}: ${stopped}`);
    // The walk ends when the client's body is in the cell; the server holds
    // it there once the client's next physics tick has sent that position and
    // a game tick has applied it (as a turn is waited out, `lookSent`). A body
    // still sliding is let come to rest first.
    await settle(ctx);
    await lookSent(ctx);
    await ctx.channel.waitForGameTicks(1, "the walk's last position on the server");
  } else {
    ctx.walker.held(stand);
  }
  const pos = await serverPos(ctx);
  const cell = cellOfPos(pos);
  if (!standsIn(pos, stand, ctx.world().shapes)) {
    const c = ctx.bot.entity.position;
    fail(
      "leg",
      `the body could not get to ${JSON.stringify(stand)}: the server holds it in ${JSON.stringify(cell)}; the client stands at ${fmtPoint(c)}`,
    );
  }
  if (!sameCell(cell, stand)) {
    return `the server holds the body on the block at ${JSON.stringify(cell)}, at y ${pos[1]}, which is standing in ${JSON.stringify(stand)}`;
  }
  return `the server holds the body in ${JSON.stringify(cell)}`;
}

/** Turn to the aim, forced, and give the turn one game tick of the server's clock to be sent and taken. */
async function turn(ctx: PerformContext, aim: Vec3Like, aboard = false): Promise<void> {
  await settle(ctx);
  // From a seat the rider's eye is where the server holds the rider (§2: a
  // step made from a seat takes its pick from the rider's eye). The library
  // moves a rider's body with its vehicle's packets, not to the seat the
  // server holds it in, so the body is put there before the turn and the
  // pick are computed from it.
  if (aboard) {
    const pos = await serverPos(ctx);
    const at = ctx.bot.entity.position as Vec3Like & { set?(x: number, y: number, z: number): unknown };
    at.set?.(pos[0]!, pos[1]!, pos[2]!);
  }
  const p = ctx.bot.entity.position;
  lastTurnFrom = { x: p.x, y: p.y, z: p.z };
  await ctx.bot.lookAt(aim, true);
  if (aboard) {
    // The library sends a look only from its physics loop, which it stops
    // at a mount (`mineflayer/lib/plugins/physics.js`: `shouldUsePhysics`
    // false on `mount`): a rider's turn is written by the performer.
    writeLook(ctx.bot, ctx.bot.entity.yaw, ctx.bot.entity.pitch, ctx.bot.entity.onGround);
  } else {
    await lookSent(ctx);
  }
  await ctx.channel.waitForGameTicks(1, "the turn to the aim");
}

/**
 * Write a turn: `look {yaw, pitch, flags}` in the protocol's degrees, from the
 * library's radians (`mineflayer/lib/conversions.js`: `toNotchianYaw`,
 * `toNotchianPitch`), as the library's own `sendPacketLook` writes it.
 */
export function writeLook(bot: PerformBot, yaw: number, pitch: number, onGround: boolean): void {
  const deg = (r: number) => (r * 180) / Math.PI;
  bot._client.write("look", {
    yaw: Math.fround(deg(Math.PI - yaw)),
    pitch: Math.fround(deg(-pitch)),
    onGround,
    flags: { onGround, hasHorizontalCollision: undefined },
  });
}

/** How long (ms) the client's next physics tick, which sends a turn, is waited for. */
export const LOOK_SENT_MS = 1000;

/**
 * The library writes a turn in the client's next physics tick, after the
 * `physicsTick` event (`mineflayer/lib/plugins/physics.js`, `tickPhysics`:
 * the event, then `updatePosition`, which writes the look). A wait on the
 * server's clock alone can end before that tick, and the server then reads
 * the look the body had before; so the turn is waited out of the client
 * first, then given its game tick on the server. A client with no physics
 * loop (a scripted one) writes nothing later and is not waited for.
 */
async function lookSent(ctx: PerformContext): Promise<void> {
  const once = ctx.bot.once;
  if (once === undefined) return;
  await new Promise<void>((resolve) => {
    const timer = setTimeout(resolve, LOOK_SENT_MS);
    once.call(ctx.bot, "physicsTick", () => {
      clearTimeout(timer);
      // The listener runs before the tick writes the look: resolve after it.
      setImmediate(resolve);
    });
  });
}

/**
 * **How far from its stance's centre a body that makes an act aimed from it
 * may stand** (blocks, horizontally): a `look`, a use on a block, a use or a
 * blow on a body, and a mount. The build proves each from the eye at the
 * centre of its stance (`compiler::click`'s `Eye::Foot`). A shot's look is the
 * arc it proved: an eye a tenth of a block off moves the arrow's hit by as
 * much, and a target's full signal is a hit within a thirtieth of a block of
 * its face's centre (live: twenty arrows past the works' bullseye). A click's
 * ray is proved to enter its target within the reach from the centre: a body
 * 0.19 behind it entered the town's boat at 3.02 blocks, past the 3.0 the
 * client picks a body within, where the centre's ray entered at 2.93.
 */
export const CENTRE_TOLERANCE = 0.01;

/**
 * **Bring the body to its stance's centre** before an act aimed from it: a move inside the
 * cell it already stands in, written by the client as any step of a walk is,
 * and read back from the server, as a rider is put at its seat before a turn.
 * A server that does not hold it there fails the step as `leg`.
 */
async function centreOn(ctx: PerformContext, stand: Vec3Tuple): Promise<void> {
  const cx = stand[0] + 0.5;
  const cz = stand[2] + 0.5;
  const at = ctx.bot.entity.position as Vec3Like & { set?(x: number, y: number, z: number): unknown };
  if (Math.hypot(at.x - cx, at.z - cz) <= CENTRE_TOLERANCE) return;
  await settle(ctx);
  at.set?.(cx, at.y, cz);
  await lookSent(ctx);
  await ctx.channel.waitForGameTicks(1, "the body brought to its stance's centre");
  const pos = await serverPos(ctx);
  if (Math.hypot(pos[0]! - cx, pos[2]! - cz) > CENTRE_TOLERANCE) {
    fail("leg", `the body could not be brought to the centre of ${JSON.stringify(stand)}: the server holds it at ${fmtPoint({ x: pos[0]!, y: pos[1]!, z: pos[2]! })}`);
  }
}

/** Where the client's body stood when it last turned: named when the server's look disagrees. */
let lastTurnFrom: Vec3Like | undefined;

/** The most game ticks a body still moving after its walk is waited for before a turn. */
export const SETTLE_TICKS = 20;

/**
 * Let a body still sliding from its walk come to rest before it turns: a turn
 * computed from where the client stands is judged from where the server holds
 * the body a tick later, and an aim a block away is off by degrees for every
 * tenth of a block the body slid between.
 */
async function settle(ctx: PerformContext): Promise<void> {
  for (let k = 0; k < SETTLE_TICKS; k += 1) {
    const v = ctx.bot.entity.velocity;
    if (v === undefined || Math.hypot(v.x, v.z) < 1e-3) return;
    await ctx.channel.waitForGameTicks(1, "the body coming to rest before its turn");
  }
}

const fmtPoint = (p: Vec3Like): string => `[${[p.x, p.y, p.z].map((v) => Number(v.toFixed(3))).join(", ")}]`;

/** Read the server's rotation of the body against the aim: within one degree, or the step fails as `input`. */
async function readTurn(ctx: PerformContext, aim: Vec3Like): Promise<string> {
  const serial = nextSerial();
  const lines = await ask(ctx, [nbtReading(serial, "Pos"), nbtReading(serial, "Rotation")], "the body's look");
  const pos = parseNbtList(serial, "Pos", lines);
  const rot = parseNbtList(serial, "Rotation", lines);
  if (pos === undefined || rot === undefined) return fail("refused", "the server spoke no position or rotation for the body");
  const eye = { x: pos[0]!, y: pos[1]! + ctx.bot.entity.eyeHeight, z: pos[2]! };
  const { holds, off } = turnHolds(eye, rot[0]!, rot[1]!, aim);
  if (!holds) {
    const from = lastTurnFrom === undefined ? "" : `; the client turned from feet ${fmtPoint(lastTurnFrom)}`;
    fail("input", `the server's look of the body is ${off.toFixed(2)}° off the aim ${fmtPoint(aim)}, judged from the server's feet ${fmtPoint({ x: pos[0]!, y: pos[1]!, z: pos[2]! })}${from}`);
  }
  return `the server's look points at the aim within ${off.toFixed(2)}° from feet ${fmtPoint({ x: pos[0]!, y: pos[1]!, z: pos[2]! })}`;
}

/**
 * **Set the main hand** to the stack `match` picks, found by asking the server slot
 * by slot: a hotbar stack by `held_item_slot`, any other by the library's clicks on
 * the player's own inventory (recorded `by: inventory`). With no `match`, an empty
 * hotbar slot is selected; a body with none fails by name and is never emptied by
 * a drop. Read back on the server.
 */
async function setHand(ctx: PerformContext, match: string | undefined): Promise<{ by?: "inventory"; reading: string }> {
  const serial = nextSerial();
  if (match === undefined) {
    const now = await ask(ctx, [emptyHandQuestion(serial)], "whether the hand is empty");
    if (said(serial, "hand", now)) return { reading: "the main hand is empty" };
    const s2 = nextSerial();
    const slots = await ask(ctx, slotQuestions(s2, "empty"), "which hotbar slot is empty");
    let free = slotFound(s2, slots, 9);
    let by: "inventory" | undefined;
    if (free === undefined) {
      // No hotbar slot is empty: the last one's stack goes into an empty slot
      // of the player's own inventory, by clicks on it — never by a drop.
      const s4 = nextSerial();
      const room = await ask(ctx, inventoryEmptyQuestions(s4), "which inventory slot is empty");
      const to = [...Array(INVENTORY_SLOTS).keys()].find((n) => said(s4, `inventory.${n}`, room));
      if (to === undefined) return fail("input", "the hand cannot be emptied: no hotbar slot is empty, and no slot of the inventory to move a stack into");
      const last = { kind: "hotbar" as const, n: HOTBAR_SLOTS - 1 };
      await ctx.bot.moveSlotItem(windowSlotOf(last), windowSlotOf({ kind: "inventory", n: to }));
      free = last;
      by = "inventory";
    }
    ctx.bot.setQuickBarSlot(free.n);
    await ctx.channel.waitForGameTicks(1, "the empty hand's selection");
    const s3 = nextSerial();
    const back = await ask(ctx, [emptyHandQuestion(s3)], "whether the hand is empty");
    if (!said(s3, "hand", back)) fail("input", `the server's main hand is not empty after selecting hotbar slot ${free.n}`);
    const reading = by === undefined ? `hotbar slot ${free.n}, empty, selected` : `hotbar slot ${free.n} emptied into the inventory, selected`;
    return by === undefined ? { reading } : { by, reading };
  }
  const now = await ask(ctx, [handQuestion(serial, match)], `whether the hand holds ${match}`);
  if (said(serial, "hand", now)) return { reading: `the main hand holds ${match}` };
  const s2 = nextSerial();
  const slots = await ask(ctx, slotQuestions(s2, match), `where ${match} is`);
  const at = slotFound(s2, slots);
  if (at === undefined) return fail("input", `the hand cannot hold ${match}: the server finds it in no slot`);
  let by: "inventory" | undefined;
  if (at.kind === "hotbar") {
    ctx.bot.setQuickBarSlot(at.n);
  } else {
    const item = ctx.bot.inventory.slots[windowSlotOf(at)];
    if (item === null || item === undefined) {
      return fail("input", `the server holds ${match} in inventory.${at.n}, which the client holds empty`);
    }
    await ctx.bot.equip(item, "hand");
    by = "inventory";
  }
  await ctx.channel.waitForGameTicks(1, `the hand set to ${match}`);
  const s3 = nextSerial();
  const back = await ask(ctx, [handQuestion(s3, match)], `whether the hand holds ${match}`);
  if (!said(s3, "hand", back)) fail("input", `the server's main hand does not hold ${match} after setting it`);
  return by === undefined ? { reading: `the main hand holds ${match}` } : { by, reading: `the main hand holds ${match}` };
}

/** The client's eye and look, as the pick casts from them. */
function eyeAndLook(ctx: PerformContext): { eye: Vec3Like; dir: Vec3Like } {
  const e = ctx.bot.entity;
  return {
    eye: { x: e.position.x, y: e.position.y + e.eyeHeight, z: e.position.z },
    dir: clientLook(e.yaw, e.pitch),
  };
}

/**
 * The client's pick at a block: the first thing met must be `face` of `cell`.
 * The target cell is met by the outline the export states (spec-0150 §2.1:
 * the block's own outline, which the library's collision shapes are not for a
 * block a body walks through, a button or a lever).
 */
async function pickBlock(ctx: PerformContext, input: Input, cell: Vec3Tuple, face: Input["face"], outline?: readonly OutlineBox[]): Promise<string> {
  const world = outlined(ctx, input, outline === undefined ? [] : [{ cell, outline }]);
  const { eye, dir } = eyeAndLook(ctx);
  await ctx.riders(eye, BLOCK_INTERACTION_REACH + 3);
  const bodies = world.bodiesNear(eye, BLOCK_INTERACTION_REACH + 3).map((b) => b.hitbox);
  const body = pickEntity(eye, dir, bodies, INTERACTION_REACH, world.shapes, world.names);
  if (body !== null && body.hit !== null) {
    fail("pick", `from where the body stands the click lands on a ${body.hit.label ?? body.hit.name} (#${body.hit.id}) first`);
  }
  const hit = rayBlocks(eye, dir, BLOCK_INTERACTION_REACH, world.shapes, world.names);
  if (hit === null) return fail("pick", `from where the body stands the click meets nothing within ${BLOCK_INTERACTION_REACH} blocks`);
  if (!sameCell(hit.cell as Vec3Tuple, cell) || hit.face !== face) {
    fail(
      "pick",
      `from where the body stands the click lands on the ${hit.face} face of ${hit.name} at ${JSON.stringify(hit.cell)}, ` +
        `not the ${face} face of ${JSON.stringify(cell)}`,
    );
  }
  return `the pick meets the ${face} face of ${JSON.stringify(cell)} first`;
}

/**
 * **A press on a door, a trapdoor or a fence gate is made on the leaf as the
 * path states it stands**: the pick reads the outline the path states, so a
 * leaf standing the other way would be pressed as if it were not, and the use
 * would shut what the path opens. The world the client holds is asked, and a
 * disagreement fails the step; so does a leaf the path states nothing of.
 */
function leafAsStated(ctx: PerformContext, cell: Vec3Tuple, stated: boolean | undefined): string {
  const live = ctx.world().leafOpen(cell[0], cell[1], cell[2]);
  if (live === stated) return live === undefined ? "" : `the leaf stands ${live ? "open" : "shut"}, as the path states; `;
  const word = (o: boolean | undefined): string => (o === undefined ? "no leaf" : o ? "a leaf standing open" : "a leaf standing shut");
  return fail("target", `the path presses ${word(stated)} at ${JSON.stringify(cell)}, and the world holds ${word(live)} there`);
}

/**
 * **Find the body a step acts on** (§2.1): every tracked body of the exported kind
 * whose feet are within four blocks of the exported feet, asked of the server by
 * UUID whether the exported selector matches it, the match nearest the stance.
 */
async function findBody(ctx: PerformContext, input: Input): Promise<TrackedBody> {
  const t = input.target;
  if (t === undefined || !("body" in t)) return fail("target", "the step names no body");
  const at = { x: t.at[0], y: t.at[1], z: t.at[2] };
  await ctx.riders(at, BODY_SEARCH_RADIUS);
  const kind = t.kind.replace(/^minecraft:/, "");
  const near = ctx
    .world()
    .bodiesNear(at, BODY_SEARCH_RADIUS)
    .filter((b) => b.type === kind && b.uuid !== undefined);
  const narrowed = selectorAsSelf(t.body);
  const selects = narrowed === "" ? [] : [narrowed];
  const stand = input.stand;
  const matched: { b: TrackedBody; d: number }[] = [];
  for (const b of near) {
    const answer = selects.length === 0 ? [true] : await ctx.channel.askBody(b.uuid!, selects);
    if (typeof answer === "string") fail("refused", `the server could not be asked of ${kind} #${b.hitbox.id}: ${answer}`);
    if ((answer as boolean[]).every((x) => x)) {
      const p = b.hitbox.position;
      const d = stand === undefined ? 0 : Math.hypot(p.x - (stand[0] + 0.5), p.y - stand[1], p.z - (stand[2] + 0.5));
      matched.push({ b, d });
    }
  }
  if (matched.length === 0) {
    fail(
      "target",
      `no ${kind} within ${BODY_SEARCH_RADIUS} blocks of ${JSON.stringify(t.at)} is ${t.body}` +
        ` (${near.length} of that kind tracked there)`,
    );
  }
  matched.sort((a, b) => a.d - b.d);
  return matched[0]!.b;
}

/**
 * The world the pick meets, with the outlines the export states put in place
 * of the library's shapes at their cells: the target's (`target.outline`) and
 * those of the blocks the act's ray crosses (`crosses`). The library holds a
 * block's collision boxes, and a block with no collision (a rail, a button) is
 * taken as its whole cell; the export states what the client's pick meets.
 */
function outlined(ctx: PerformContext, input: Input, extra: readonly { cell: Vec3Tuple; outline: readonly OutlineBox[] }[]): PerformWorld {
  const base = ctx.world();
  const rows = [...(input.crosses ?? []), ...extra];
  if (rows.length === 0) return base;
  const at = new Map(rows.map((r) => [r.cell.join(","), r.outline]));
  return {
    ...base,
    shapes: (x: number, y: number, z: number) => {
      const o = at.get(`${x},${y},${z}`);
      return o === undefined
        ? base.shapes(x, y, z)
        : o.map((b) => ({ min: { x: b.lo[0], y: b.lo[1], z: b.lo[2] }, max: { x: b.hi[0], y: b.hi[1], z: b.hi[2] } }));
    },
  };
}

/**
 * What a missed pick at a body was cast from and at: the eye, the look, the
 * exported aim, and the target's box with the distance the ray enters it at
 * (`null` when the ray misses the box at any distance).
 */
export function pickGeometry(eye: Vec3Like, dir: Vec3Like, input: Input, target: TrackedBody): string {
  const r = (v: number): string => v.toFixed(2);
  const v = (p: Vec3Like): string => `[${r(p.x)}, ${r(p.y)}, ${r(p.z)}]`;
  const box = boxOf(target.hitbox);
  const t = rayBox(eye, dir, box);
  return (
    `eye ${v(eye)}, look ${v(dir)}, aim ${input.aim === undefined ? "none" : JSON.stringify(input.aim)}, ` +
    `exported at ${JSON.stringify(input.target !== undefined && "at" in input.target ? input.target.at : null)} body ${JSON.stringify(input.body ?? null)}, ` +
    `${target.type} #${target.hitbox.id} feet ${v(target.hitbox.position)} box ${v(box.min)}–${v(box.max)}, ` +
    `entered at ${t === null ? "no distance" : `${r(t)} blocks`}`
  );
}

/** The client's pick at a body: the first thing met must be that body. */
async function pickBody(ctx: PerformContext, input: Input, target: TrackedBody): Promise<string> {
  const world = outlined(ctx, input, []);
  const { eye, dir } = eyeAndLook(ctx);
  await ctx.riders(eye, INTERACTION_REACH + 3);
  const bodies = world.bodiesNear(eye, INTERACTION_REACH + 3).map((b) => b.hitbox);
  const pick = pickEntity(eye, dir, bodies, INTERACTION_REACH, world.shapes, world.names);
  if (pick === null) {
    return fail("pick", `from where the body stands the click meets nothing within ${INTERACTION_REACH} blocks (${pickGeometry(eye, dir, input, target)})`);
  }
  if (pick.hit === null) {
    return fail("pick", `from where the body stands the click lands on ${pick.block.name} at ${JSON.stringify(pick.block.cell)} first`);
  }
  if (pick.hit.id !== target.hitbox.id) {
    return fail("pick", `from where the body stands the click lands on a ${pick.hit.label ?? pick.hit.name} (#${pick.hit.id}) first`);
  }
  if (pick.tied.length > 0) return fail("pick", `the click meets ${pick.tied.length + 1} bodies at one distance`);
  return `the pick meets ${target.type} #${target.hitbox.id} first`;
}

/** The next `sequence` the performer writes, and a promise of its acknowledgement. */
function sequenced(ctx: PerformContext, state: PerformerState): { sequence: number; acked: Promise<boolean> } {
  state.sequence += 1;
  const sequence = state.sequence;
  const acked = new Promise<boolean>((resolve) => {
    const onAck = (p: { sequenceId: number }) => {
      if (p.sequenceId >= sequence) {
        clearTimeout(timer);
        ctx.bot._client.removeListener("acknowledge_player_digging", onAck);
        resolve(true);
      }
    };
    const timer = setTimeout(() => {
      ctx.bot._client.removeListener("acknowledge_player_digging", onAck);
      resolve(false);
    }, ACK_TIMEOUT_MS);
    ctx.bot._client.on("acknowledge_player_digging", onAck);
  });
  return { sequence, acked };
}

/** Write `use_item`, with the body's own look and the performer's sequence. */
export function writeUseItem(bot: PerformBot, sequence: number): void {
  bot._client.write("use_item", {
    hand: 0,
    sequence,
    rotation: { x: ((Math.PI - bot.entity.yaw) * 180) / Math.PI, y: (-bot.entity.pitch * 180) / Math.PI },
  });
}

/** Write the release of a held use: `block_dig` with status 5. */
export function writeRelease(bot: PerformBot): void {
  bot._client.write("block_dig", { status: 5, location: { x: 0, y: 0, z: 0 }, face: 0, sequence: 0 });
}

/** Write a drop from the hand: `block_dig` with status 4 (one) or 3 (the stack). */
export function writeDrop(bot: PerformBot, all: boolean): void {
  bot._client.write("block_dig", { status: all ? 3 : 4, location: { x: 0, y: 0, z: 0 }, face: 0, sequence: 0 });
}

/** Write a use on a block: `block_place` with the cell, the face, the cursor and the sequence. */
export function writeUseBlock(bot: PerformBot, cell: Vec3Tuple, face: NonNullable<Input["face"]>, aim: Vec3Like, sequence: number): void {
  const c = cursorOf(aim, cell);
  bot._client.write("block_place", {
    hand: 0,
    location: { x: cell[0], y: cell[1], z: cell[2] },
    direction: directionOf(face),
    cursorX: c.x,
    cursorY: c.y,
    cursorZ: c.z,
    insideBlock: false,
    worldBorderHit: false,
    sequence,
  });
}

/**
 * **The window a step's yield is read in** (§3.1): game ticks of the server's
 * clock after the input, read once a tick until the count rises. The same
 * slack the window of a `holds` gets past its `within` (`HOLDS_SLACK_TICKS`).
 */
export const YIELD_WINDOW_TICKS = 20;

/** Write a use on a body: `use_entity`, interact, the main hand, and the sneak the play holds. */
export function writeUseBody(bot: PerformBot, entityId: number, sneaking: boolean): void {
  bot._client.write("use_entity", { target: entityId, mouse: 0, hand: 0, sneaking });
}

/** Write a blow on a body: `use_entity`, attack, the sneak the play holds, then the swing. */
export function writeStrikeBody(bot: PerformBot, entityId: number, sneaking: boolean): void {
  bot._client.write("use_entity", { target: entityId, mouse: 1, sneaking });
  bot._client.write("arm_animation", { hand: 0 });
}

/** The count of the stacks of `item` on the body, asked of the server (U3). */
async function countOf(ctx: PerformContext, match: string, what: string): Promise<number> {
  const serial = nextSerial();
  const lines = await ask(ctx, countReading(serial, match), what);
  const n = parseCount(serial, lines);
  if (n === undefined) return fail("refused", `the server spoke no count for ${what}`);
  return n;
}

/** Ask the server whether its sneaking flag of the body is `held` (U2). */
async function readSneak(ctx: PerformContext, held: boolean): Promise<boolean> {
  const serial = nextSerial();
  const lines = await ask(ctx, [sneakQuestion(serial, held)], "the body's sneak");
  return said(serial, "sneak", lines);
}

/**
 * **Whether input `j` of a step is made where the story holds the body**: a
 * verb's press with a stance and no `go` before it. The export gives every
 * press a walk leads to its `go`, and leaves it out only where no walk does
 * (`compiler.md`, the press made again). A play's act without a `go` is the
 * author's, and keeps its stance.
 */
export function heldInput(step: PerformStep, j: number): boolean {
  const input = step.steps[j];
  if (input === undefined || "play" in step.of || input.stand === undefined) return false;
  if (input.do !== "use-block" && input.do !== "use-body" && input.do !== "strike-body") return false;
  return !step.steps.slice(0, j).some((s) => s.do === "go");
}

/**
 * **Make one input** (§2). Refused cases (§2.2) end `failed` as *refused* before
 * any packet. A step's reading that does not hold ends it `failed` with the
 * finding's class; a reading that holds ends it in the word §2 gives the kind.
 * A stated `yields` is read as the count of its item on the body, before the step
 * and after it, and must rise.
 *
 * `held` states that the path walks nothing into this input ({@link heldInput}):
 * its stance is where the story holds the body, read and never walked to.
 */
export async function perform(ctx: PerformContext, input: Input, state: PerformerState, held = false): Promise<StepResult> {
  const refused = refusalOf(input, state);
  if (refused !== undefined) {
    return { do: input.do, ends: "failed", finding: { class: "refused", says: refused } };
  }
  try {
    if (input.granted) return await granted(ctx, input, state);
    const aboard = input.aboard !== undefined || state.aboard !== undefined;
    if (input.do === "mount") return await mountInput(ctx, input, state);
    if (input.do === "dismount") return await ctx.aboard.dismount(input, state);
    if (input.do === "go" && aboard) return await ctx.aboard.go(input, state);
    const yieldMatch = input.yields === undefined ? undefined : input.yields.item;
    const before = yieldMatch === undefined ? undefined : await countOf(ctx, yieldMatch, `the count of ${yieldMatch}`);
    const result = await made(ctx, input, state, aboard, held);
    if (yieldMatch !== undefined && before !== undefined) {
      // Read in the window after the input (§3.1), not once: a use on a body
      // has no acknowledgement to wait on, and the server answers a command
      // the body sends after it before the use itself has landed (live: the
      // salmon bucketed, its advancement granted, the one read 0).
      let after = await countOf(ctx, yieldMatch, `the count of ${yieldMatch}`);
      for (let t = 0; after <= before && t < YIELD_WINDOW_TICKS; t += 1) {
        await ctx.channel.waitForGameTicks(1, `the yield of ${yieldMatch}`);
        after = await countOf(ctx, yieldMatch, `the count of ${yieldMatch}`);
      }
      if (after <= before) {
        return {
          ...result,
          ends: "failed",
          reading: `${yieldMatch}: ${before} before, ${after} after`,
          finding: { class: "yield", says: `the step did not leave ${input.yields!.count} ${yieldMatch}: ${before} before, ${after} after` },
        };
      }
    }
    return result;
  } catch (e) {
    // A death is the run's, met by the machinery that meets it (§2): never a finding of the input.
    if (e instanceof BotDeathError) throw e;
    if (e instanceof StepFailure) return { do: input.do, ends: "failed", finding: { class: e.cls, says: e.message } };
    return { do: input.do, ends: "failed", finding: { class: "refused", says: e instanceof Error ? e.message : String(e) } };
  }
}

/**
 * **A mount** (§2): as a use on a body, on the vehicle's body — the stance,
 * the body found, the turn to the aim and the pick — with no sneak held and
 * the hand as the steps before it left it (a steering item a `hold` set); the
 * click is the performer's `use_entity`, and the seat is read through the
 * aboard seam.
 */
async function mountInput(ctx: PerformContext, input: Input, state: PerformerState): Promise<StepResult> {
  if (input.stand !== undefined) {
    await reachStance(ctx, input.stand, state);
    await centreOn(ctx, input.stand);
  }
  const body = await findBody(ctx, input);
  await turn(ctx, input.aim!);
  const picked = await pickBody(ctx, input, body);
  writeUseBody(ctx.bot, body.hitbox.id, false);
  const seated = await ctx.aboard.mount(input, state);
  return seated.ends === "failed" ? seated : { ...seated, reading: `${picked}; ${seated.reading ?? ""}` };
}

/** A granted step: its result applied by command, the input not made. */
async function granted(ctx: PerformContext, input: Input, state: PerformerState): Promise<StepResult> {
  const command =
    input.do === "go"
      ? grantedGoCommand(input.stand!, input.aboard !== undefined || state.aboard !== undefined)
      : grantedActCommand(input.yields!);
  await ask(ctx, [command], `\`${command}\``);
  return { do: input.do, ends: "granted", reading: `\`${command}\` was not refused` };
}

/** An input made on foot, or from a seat for a kind that makes no leg of its own. */
async function made(ctx: PerformContext, input: Input, state: PerformerState, aboard: boolean, held: boolean): Promise<StepResult> {
  const word = wordOf(input);
  const bot = ctx.bot;
  // A step made from a seat makes no leg of its own (§2).
  const stance = async (): Promise<string | undefined> =>
    input.stand !== undefined && !aboard ? reachStance(ctx, input.stand, state) : undefined;
  // An act aimed from its stance is made from the stance's centre, where the
  // build's eye stands (`click::Eye::Foot`).
  const aimedStance = async (): Promise<string> => {
    // Held by the story: the scene may lower the floor under the body or wall
    // it in, so the cell the build named is not asked for and no move is made.
    // The pick below judges the act from where the body is.
    if (held && !aboard) {
      await settle(ctx);
      const pos = await serverPos(ctx);
      return `; made with no walk, from where the server holds the body, ${fmtPoint({ x: pos[0]!, y: pos[1]!, z: pos[2]! })}`;
    }
    await stance();
    if (!aboard && input.stand !== undefined) await centreOn(ctx, input.stand);
    return "";
  };
  switch (input.do) {
    case "go": {
      const reading = input.stand !== undefined && !aboard ? await reachStance(ctx, input.stand, state, true) : undefined;
      return { do: "go", ends: word, reading: reading ?? "" };
    }
    case "look": {
      await aimedStance();
      await turn(ctx, input.aim!, aboard);
      return { do: "look", ends: word, reading: await readTurn(ctx, input.aim!) };
    }
    case "hold": {
      const hand = await setHand(ctx, input.match!);
      return { do: "hold", ends: word, reading: hand.reading, ...(hand.by ? { by: hand.by } : {}) };
    }
    case "use-item": {
      const hand = await setHand(ctx, input.match!);
      if (input.facing !== undefined) await turn(ctx, input.facing, aboard);
      const { sequence, acked } = sequenced(ctx, state);
      writeUseItem(bot, sequence);
      if (input.for !== undefined) {
        await ctx.channel.waitForGameTicks(input.for, `the held use of ${input.item}`);
        writeRelease(bot);
      }
      if (!(await acked)) fail("input", `the server acknowledged no sequence ${sequence} for the use of ${input.item}`);
      return {
        do: "use-item",
        ends: word,
        reading: `sequence ${sequence} acknowledged${input.for === undefined ? "" : `, released after ${input.for} game ticks`}`,
        ...(hand.by ? { by: hand.by } : {}),
      };
    }
    case "use-block": {
      const from = await aimedStance();
      const hand = await setHand(ctx, input.match);
      await turn(ctx, input.aim!, aboard);
      const cell = clickedCell(input.target!)!;
      const t = input.target!;
      const block = "cell" in t || "tile" in t ? t : undefined;
      const leaf = leafAsStated(ctx, cell, block?.open);
      const picked = leaf + (await pickBlock(ctx, input, cell, input.face, block?.outline));
      const { sequence, acked } = sequenced(ctx, state);
      writeUseBlock(bot, cell, input.face!, input.aim!, sequence);
      if (!(await acked)) fail("input", `the server acknowledged no sequence ${sequence} for the use on ${JSON.stringify(cell)}`);
      return { do: "use-block", ends: word, reading: `${picked}; sequence ${sequence} acknowledged${from}`, ...(hand.by ? { by: hand.by } : {}) };
    }
    case "use-body":
    case "strike-body": {
      const from = await aimedStance();
      const hand = await setHand(ctx, input.match);
      const body = await findBody(ctx, input);
      await turn(ctx, input.aim!, aboard);
      const picked = await pickBody(ctx, input, body);
      if (input.do === "use-body") writeUseBody(bot, body.hitbox.id, state.sneaking);
      else writeStrikeBody(bot, body.hitbox.id, state.sneaking);
      return { do: input.do, ends: word, reading: `${picked}${from}`, ...(hand.by ? { by: hand.by } : {}) };
    }
    case "sneak": {
      const held = input.held!;
      bot.setControlState("sneak", held);
      state.sneaking = held;
      await ctx.channel.waitForGameTicks(2, `the sneak set to ${held}`);
      if (!(await readSneak(ctx, held))) fail("input", `the server's sneaking flag of the body is not ${held}`);
      return { do: "sneak", ends: word, reading: `the server's sneaking flag of the body is ${held}` };
    }
    case "jump": {
      if (!bot.entity.onGround) fail("input", "the body is not on the ground to jump from");
      bot.setControlState("jump", true);
      await ctx.channel.waitForGameTicks(1, "the jump held");
      bot.setControlState("jump", false);
      return { do: "jump", ends: word, reading: "one jump held for one game tick of the server's clock" };
    }
    case "drop": {
      const hand = await setHand(ctx, input.match!);
      if (input.facing !== undefined) await turn(ctx, input.facing, aboard);
      const item = itemOnly(input.match!);
      const before = await countOf(ctx, input.match!, `the count of ${input.match}`);
      writeDrop(bot, input.all === true);
      await ctx.channel.waitForGameTicks(2, "the drop");
      const after = await countOf(ctx, input.match!, `the count of ${input.match}`);
      // One: the body holds one fewer. All: fewer, and the hand holds none of it.
      let want = after === before - 1;
      if (input.all === true) {
        const serial = nextSerial();
        const still = said(serial, "hand", await ask(ctx, [handQuestion(serial, input.match!)], `whether the hand holds ${input.match}`));
        want = after < before && !still;
      }
      if (!(before > 0 && want)) fail("input", `the drop did not leave the hand as stated: ${item} ${before} before, ${after} after`);
      return { do: "drop", ends: word, reading: `${item}: ${before} before, ${after} after`, ...(hand.by ? { by: hand.by } : {}) };
    }
    case "wait": {
      await ctx.channel.waitForGameTicks(input.for!, "a wait");
      return { do: "wait", ends: word, reading: `${input.for} game ticks passed on the server's clock` };
    }
    case "answer": {
      if (!(await ctx.answered(input.confirm!, input.says!))) {
        fail("input", `no question of ${input.confirm} came to answer ${input.says}`);
      }
      return { do: "answer", ends: word, reading: `asked ${input.confirm}, said ${input.says}` };
    }
    case "mount":
    case "dismount":
      return fail("refused", `\`${input.do}\` is made aboard, through the aboard seam`);
  }
}
