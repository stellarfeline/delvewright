// spec-0150 §1 to §3: one input of a player, as the bot makes it — the pure half.
//
// The record of an input the path exports (format 23, §3), its parse, the five
// words a step ends in, the case answers (which inputs the bot makes and which it
// refuses by name, §2.2), and the commands and parses of the readings a step is
// judged by. Nothing here says what an input is for, what a block or an item does,
// or whether a click would land: each of those is exported by the build, and this
// file only compares what the server answers with what the step states.
//
// `executor/perform.ts` is the impure half: it sends the packets and asks the
// questions this file writes.

import type { Vec3Tuple } from "./critical-path.ts";
import { BLOCK_FACES, type BlockFace, type Vec3Like } from "./crosshair.ts";

/**
 * The alphabet (spec-0147 §2.1): the inputs of a player a step is one of, in
 * the order the spec's table lists them. Every kind is an input a client
 * sends; none says what the input is for. The one list; the path's parser
 * reads every input by {@link parseInput}.
 */
export const INPUT_KINDS = [
  "go",
  "look",
  "hold",
  "use-item",
  "use-block",
  "use-body",
  "strike-body",
  "mount",
  "dismount",
  "sneak",
  "jump",
  "drop",
  "wait",
  "answer",
] as const;
export type InputKind = (typeof INPUT_KINDS)[number];

/** The six faces of a cell, in the order the protocol numbers them: the pick's own list. */
export const FACES = BLOCK_FACES;
export type Face = BlockFace;

/** What a step acts on (§3): a cell, an area with the tile that takes the click, or a body where the story stands it. */
/** One box of a block's outline, world points (spec-0150 §2.1: the outline the click meets). */
export interface OutlineBox {
  readonly lo: readonly [number, number, number];
  readonly hi: readonly [number, number, number];
}

type BlockTarget<T> = T & {
  readonly outline?: readonly OutlineBox[];
  /** Whether the door, trapdoor or fence gate there stands open when the press is made; left out for any other block. */
  readonly open?: boolean;
};

export type InputTarget =
  | BlockTarget<{ readonly cell: Vec3Tuple }>
  | BlockTarget<{ readonly area: { readonly lo: Vec3Tuple; readonly hi: Vec3Tuple }; readonly tile: Vec3Tuple }>
  | {
      readonly body: string;
      /** The entity type, namespaced (`minecraft:pig`). */
      readonly kind: string;
      /** The body's feet where the story stands it when the step is made. */
      readonly at: readonly [number, number, number];
      /** The body's box there, inclusive corners. */
      readonly box: { readonly lo: readonly [number, number, number]; readonly hi: readonly [number, number, number] };
    };

/** A stack a step yields (§3): the document's stack, and the stack as `give` takes it. */
export interface InputYield {
  readonly item: string;
  readonly count: number;
  /** `<item>[<components>] <count>`, every component included. */
  readonly give: string;
}

/** One input, every stance, target, point and stack resolved by the build (spec-0150 §3). */
export interface Input {
  readonly do: InputKind;
  /** The result is applied by command, and the input is not made (spec-0147 §2.4). */
  readonly granted: boolean;
  readonly stand?: Vec3Tuple;
  readonly target?: InputTarget;
  /** The leaves the play presses that the walk to this step opens on its way: no way round them reaches it. */
  readonly opens?: readonly Vec3Tuple[];
  /** The item of `hold`, `use-item` and `drop`; on an act, what the main hand holds. */
  readonly item?: string;
  /** The item predicate that picks the one stack the supply answered, components included. */
  readonly match?: string;
  /** `use-item`'s ticks of a held use; `wait`'s ticks. */
  readonly for?: number;
  /** The vehicle the step is made on, or the one a `mount` boards. */
  readonly aboard?: string;
  readonly held?: boolean;
  readonly all?: boolean;
  /** An `answer` (spec-0156): the confirmation, the answer, and the commands a click on it runs. */
  readonly confirm?: string;
  readonly says?: "yes" | "no";
  readonly commands?: readonly string[];
  readonly yields?: InputYield;
  /** The point the click meets, a world point. */
  readonly aim?: Vec3Like;
  /** The face of the target cell `aim` lies on. */
  readonly face?: Face;
  /** Where a `use-item` or a `drop` is made facing: the aim of an earlier step of the same perform. */
  readonly facing?: Vec3Like;
  /** A `go` aboard: the medium cells, the start first, and the blocks a second. */
  readonly medium?: readonly Vec3Tuple[];
  readonly rate?: number;
  /** A `mount`: boat, minecart or mount, and the cells its body stands in. */
  readonly vehicle_kind?: string;
  readonly body?: readonly Vec3Tuple[];
  /** An act: the blocks its ray crosses whose outline is not their cell, each with that outline. */
  readonly crosses?: readonly { readonly cell: Vec3Tuple; readonly outline: readonly OutlineBox[] }[];
  /** A `go` that is a carry's landing: walked to with no leg of its own (§3). */
  readonly landing?: boolean;
}

/** The word a step ends in (§1), and the one a step after a failed one is recorded as. */
export type Ending = "performed" | "received" | "sent" | "granted" | "failed" | "not-made";

/** The finding classes of §6.1. */
export type FindingClass = "given" | "leg" | "target" | "pick" | "input" | "yield" | "outcome" | "refused";

/** Whose a finding class is (§6.1). */
export const JUDGES: Readonly<Record<FindingClass, "the compiler's output" | "a campaign's content" | "the toolchain">> = {
  given: "the compiler's output",
  leg: "the compiler's output",
  target: "the compiler's output",
  pick: "the compiler's output",
  input: "the compiler's output",
  yield: "a campaign's content",
  outcome: "a campaign's content",
  refused: "the toolchain",
};

/** What one step came to: its word, what was read, and when it failed, the finding. */
export interface StepResult {
  readonly do: InputKind;
  readonly ends: Ending;
  /** What was read, in words: the reading the word rests on, or what did not hold. */
  readonly reading?: string;
  /** `inventory` when the hand was set by clicks on the player's own inventory. */
  readonly by?: "inventory";
  readonly finding?: { readonly class: FindingClass; readonly says: string };
}

// ---------------------------------------------------------------------------
// The record, parsed

/** Thrown for an input a path may not hand the bot: the path is refused before it connects (§3). */
export class InputParseError extends Error {
  readonly pointer: string;
  constructor(pointer: string, message: string) {
    super(`${pointer}: ${message}`);
    this.name = "InputParseError";
    this.pointer = pointer;
  }
}

/** The keys each kind takes beyond `do` and `granted`: required, then optional (§3 and spec-0147 §9). */
export const INPUT_KEYS: Readonly<Record<InputKind, { readonly required: readonly string[]; readonly optional: readonly string[] }>> = {
  go: { required: ["stand"], optional: ["opens", "target", "aboard", "medium", "rate", "landing"] },
  look: { required: ["stand", "target", "aim"], optional: ["opens", "aboard"] },
  hold: { required: ["item", "match"], optional: ["aboard"] },
  "use-item": { required: ["item", "match"], optional: ["for", "yields", "facing", "aboard"] },
  "use-block": { required: ["stand", "target", "aim", "face"], optional: ["opens", "item", "match", "yields", "aboard", "crosses"] },
  "use-body": { required: ["stand", "target", "aim"], optional: ["opens", "item", "match", "yields", "aboard", "crosses"] },
  "strike-body": { required: ["stand", "target", "aim"], optional: ["opens", "item", "match", "yields", "aboard", "crosses"] },
  mount: { required: ["stand", "target", "aim", "aboard", "vehicle_kind", "body"], optional: ["opens", "crosses"] },
  dismount: { required: [], optional: ["aboard"] },
  sneak: { required: ["held"], optional: ["aboard"] },
  jump: { required: [], optional: ["aboard"] },
  drop: { required: ["item", "match"], optional: ["all", "facing", "aboard"] },
  wait: { required: ["for"], optional: ["aboard"] },
  answer: { required: ["confirm", "says", "commands"], optional: ["aboard"] },
};

/** The kinds that stand somewhere on foot and are made from the seat, with no stance, aboard (§2). */
const FROM_A_SEAT: readonly InputKind[] = ["look", "use-block", "use-body", "strike-body"];

/** The acts a granted step may be, besides `go`: those with a result to apply (spec-0147 §2.4). */
const GRANTABLE_ACTS: readonly InputKind[] = ["use-item", "use-block", "use-body", "strike-body"];

function obj(v: unknown, pointer: string): Record<string, unknown> {
  if (typeof v !== "object" || v === null || Array.isArray(v)) throw new InputParseError(pointer, "must be an object");
  return v as Record<string, unknown>;
}

function cellOf(v: unknown, pointer: string): Vec3Tuple {
  if (!Array.isArray(v) || v.length !== 3 || !v.every((n) => Number.isInteger(n))) {
    throw new InputParseError(pointer, `must be a cell [x, y, z] of integers, got ${JSON.stringify(v)}`);
  }
  return [v[0], v[1], v[2]] as Vec3Tuple;
}

function pointOf(v: unknown, pointer: string): readonly [number, number, number] {
  if (!Array.isArray(v) || v.length !== 3 || !v.every((n) => typeof n === "number" && Number.isFinite(n))) {
    throw new InputParseError(pointer, `must be a point [x, y, z], got ${JSON.stringify(v)}`);
  }
  return [v[0], v[1], v[2]];
}

function vecOf(v: unknown, pointer: string): Vec3Like {
  const [x, y, z] = pointOf(v, pointer);
  return { x, y, z };
}

function str(v: unknown, pointer: string): string {
  if (typeof v !== "string" || v === "") throw new InputParseError(pointer, `must be a non-empty string, got ${JSON.stringify(v)}`);
  return v;
}

function ticks(v: unknown, pointer: string): number {
  if (typeof v !== "number" || !Number.isInteger(v) || v < 1) throw new InputParseError(pointer, `must be a positive integer, got ${JSON.stringify(v)}`);
  return v;
}

function bool(v: unknown, pointer: string): boolean {
  if (typeof v !== "boolean") throw new InputParseError(pointer, `must be a boolean, got ${JSON.stringify(v)}`);
  return v;
}

/** A block's outline as the export states it: a non-empty list of `{lo, hi}` world boxes. */
function outlineOf(v: unknown, pointer: string): readonly OutlineBox[] {
  if (!Array.isArray(v) || v.length === 0) throw new InputParseError(pointer, "must be a non-empty list of boxes");
  return v.map((b, i) => {
    const o = obj(b, `${pointer}/${i}`);
    return { lo: pointOf(o["lo"], `${pointer}/${i}/lo`), hi: pointOf(o["hi"], `${pointer}/${i}/hi`) };
  });
}

function targetOf(v: unknown, pointer: string): InputTarget {
  const t = obj(v, pointer);
  const outline = t["outline"] === undefined ? undefined : outlineOf(t["outline"], `${pointer}/outline`);
  const keys = Object.keys(t)
    .filter((k) => k !== "outline" && k !== "open")
    .sort()
    .join(",");
  const stated = { ...(outline ? { outline } : {}), ...(t["open"] === undefined ? {} : { open: bool(t["open"], `${pointer}/open`) }) };
  if (keys === "cell") return { cell: cellOf(t["cell"], `${pointer}/cell`), ...stated };
  if (keys === "area,tile") {
    const a = obj(t["area"], `${pointer}/area`);
    return {
      area: { lo: cellOf(a["lo"], `${pointer}/area/lo`), hi: cellOf(a["hi"], `${pointer}/area/hi`) },
      tile: cellOf(t["tile"], `${pointer}/tile`),
      ...stated,
    };
  }
  if (t["open"] !== undefined) throw new InputParseError(`${pointer}/open`, "a body does not stand open or shut");
  if (outline !== undefined) throw new InputParseError(`${pointer}/outline`, "a body states its `box`, not an outline");
  if (keys === "at,body,box,kind") {
    const b = obj(t["box"], `${pointer}/box`);
    return {
      body: str(t["body"], `${pointer}/body`),
      kind: str(t["kind"], `${pointer}/kind`),
      at: pointOf(t["at"], `${pointer}/at`),
      box: { lo: pointOf(b["lo"], `${pointer}/box/lo`), hi: pointOf(b["hi"], `${pointer}/box/hi`) },
    };
  }
  throw new InputParseError(
    pointer,
    "names exactly one of `cell`, `area` with its `tile`, and `body` with its `kind`, `at` and `box`",
  );
}

function yieldOf(v: unknown, pointer: string): InputYield {
  const y = obj(v, pointer);
  const count = y["count"];
  if (typeof count !== "number" || !Number.isInteger(count) || count < 1) {
    throw new InputParseError(`${pointer}/count`, `must be a positive integer, got ${JSON.stringify(count)}`);
  }
  return { item: str(y["item"], `${pointer}/item`), count, give: str(y["give"], `${pointer}/give`) };
}

/**
 * **Parse one exported input** (§3). A kind the harness does not know, a key its
 * kind does not take, a key it needs that is missing, and `granted` on a kind with
 * no result to apply are each refused by name, so a path holding one is refused
 * before the bot connects.
 */
export function parseInput(value: unknown, pointer: string): Input {
  const o = obj(value, pointer);
  const kind = o["do"];
  if (typeof kind !== "string" || !(INPUT_KINDS as readonly string[]).includes(kind)) {
    throw new InputParseError(
      `${pointer}/do`,
      `must be one of ${INPUT_KINDS.join(", ")}, got ${JSON.stringify(kind)} — the bot makes no other input of a player`,
    );
  }
  const k = kind as InputKind;
  const keys = INPUT_KEYS[k];
  for (const key of Object.keys(o)) {
    if (key === "do" || key === "granted" || key === "note") continue;
    if (!keys.required.includes(key) && !keys.optional.includes(key)) {
      throw new InputParseError(`${pointer}/${key}`, `\`${k}\` takes no \`${key}\``);
    }
  }
  for (const key of keys.required) {
    // A step made from a seat makes no leg of its own and has no stance (§2, §3):
    // its pick is taken from the rider's eye.
    if (key === "stand" && o["aboard"] !== undefined && FROM_A_SEAT.includes(k)) continue;
    if (o[key] === undefined) throw new InputParseError(`${pointer}/${key}`, `\`${k}\` needs \`${key}\``);
  }
  const granted = bool(o["granted"], `${pointer}/granted`);
  if (granted && k !== "go" && !GRANTABLE_ACTS.includes(k)) {
    throw new InputParseError(`${pointer}/granted`, `a \`${k}\` has no result to apply, so it is never granted`);
  }
  if (granted && k !== "go" && o["yields"] === undefined) {
    throw new InputParseError(`${pointer}/granted`, `a granted \`${k}\` applies its \`yields\`, and states none`);
  }
  if ((o["item"] === undefined) !== (o["match"] === undefined)) {
    throw new InputParseError(`${pointer}/match`, "an `item` and its `match` come together");
  }
  const aboard = o["aboard"] === undefined ? undefined : str(o["aboard"], `${pointer}/aboard`);
  if (k === "go" && !granted && aboard !== undefined && (o["medium"] === undefined || o["rate"] === undefined)) {
    throw new InputParseError(`${pointer}/medium`, "a `go` made aboard needs its `medium` and its `rate`");
  }
  const out: { -readonly [K in keyof Input]: Input[K] } = { do: k, granted };
  if (o["stand"] !== undefined) out.stand = cellOf(o["stand"], `${pointer}/stand`);
  if (o["target"] !== undefined) out.target = targetOf(o["target"], `${pointer}/target`);
  if (o["opens"] !== undefined) {
    const w = o["opens"];
    if (!Array.isArray(w) || w.length === 0) throw new InputParseError(`${pointer}/opens`, "must be a non-empty list of cells");
    out.opens = w.map((c, i) => cellOf(c, `${pointer}/opens/${i}`));
  }
  if (o["item"] !== undefined) out.item = str(o["item"], `${pointer}/item`);
  if (o["match"] !== undefined) out.match = str(o["match"], `${pointer}/match`);
  if (o["for"] !== undefined) out.for = ticks(o["for"], `${pointer}/for`);
  if (aboard !== undefined) out.aboard = aboard;
  if (o["held"] !== undefined) out.held = bool(o["held"], `${pointer}/held`);
  if (o["all"] !== undefined) out.all = bool(o["all"], `${pointer}/all`);
  if (o["confirm"] !== undefined) out.confirm = str(o["confirm"], `${pointer}/confirm`);
  if (o["says"] !== undefined) {
    const says = o["says"];
    if (says !== "yes" && says !== "no") throw new InputParseError(`${pointer}/says`, `must be yes or no, got ${JSON.stringify(says)}`);
    out.says = says;
  }
  if (o["commands"] !== undefined) {
    const w = o["commands"];
    if (!Array.isArray(w) || w.length === 0) throw new InputParseError(`${pointer}/commands`, "must be a non-empty list of commands");
    out.commands = w.map((c, i) => str(c, `${pointer}/commands/${i}`));
  }
  if (o["yields"] !== undefined) out.yields = yieldOf(o["yields"], `${pointer}/yields`);
  if (o["aim"] !== undefined) out.aim = vecOf(o["aim"], `${pointer}/aim`);
  if (o["face"] !== undefined) {
    const f = o["face"];
    if (typeof f !== "string" || !(FACES as readonly string[]).includes(f)) {
      throw new InputParseError(`${pointer}/face`, `must be one of ${FACES.join(", ")}, got ${JSON.stringify(f)}`);
    }
    out.face = f as Face;
  }
  if (o["facing"] !== undefined) out.facing = vecOf(o["facing"], `${pointer}/facing`);
  if (o["medium"] !== undefined) {
    const m = o["medium"];
    if (!Array.isArray(m) || m.length === 0) throw new InputParseError(`${pointer}/medium`, "must be a non-empty list of cells");
    out.medium = m.map((c, i) => cellOf(c, `${pointer}/medium/${i}`));
  }
  if (o["rate"] !== undefined) {
    const r = o["rate"];
    if (typeof r !== "number" || !(r > 0)) throw new InputParseError(`${pointer}/rate`, `must be a positive number, got ${JSON.stringify(r)}`);
    out.rate = r;
  }
  if (o["vehicle_kind"] !== undefined) out.vehicle_kind = str(o["vehicle_kind"], `${pointer}/vehicle_kind`);
  if (o["body"] !== undefined) {
    const b = o["body"];
    if (!Array.isArray(b) || b.length === 0) throw new InputParseError(`${pointer}/body`, "must be a non-empty list of cells");
    out.body = b.map((c, i) => cellOf(c, `${pointer}/body/${i}`));
  }
  if (o["landing"] !== undefined) {
    if (o["landing"] !== true) throw new InputParseError(`${pointer}/landing`, "is stated only as `true`");
    out.landing = true;
  }
  if (o["crosses"] !== undefined) {
    const c = o["crosses"];
    if (!Array.isArray(c) || c.length === 0) throw new InputParseError(`${pointer}/crosses`, "must be a non-empty list of cells with their outlines");
    out.crosses = c.map((x, i) => {
      const r = obj(x, `${pointer}/crosses/${i}`);
      const boxes = r["outline"];
      return {
        cell: cellOf(r["cell"], `${pointer}/crosses/${i}/cell`),
        outline: Array.isArray(boxes) && boxes.length === 0 ? [] : outlineOf(boxes, `${pointer}/crosses/${i}/outline`),
      };
    });
  }
  if (k === "use-block" && out.target !== undefined && "body" in out.target) {
    throw new InputParseError(`${pointer}/target`, "a `use-block` acts on a cell or an area's tile, not a body");
  }
  if ((k === "use-body" || k === "strike-body" || k === "mount") && out.target !== undefined && !("body" in out.target)) {
    throw new InputParseError(`${pointer}/target`, `a \`${k}\` acts on a body`);
  }
  return out;
}

// ---------------------------------------------------------------------------
// What the bot makes, and what it refuses by name (§2.2)

/** The state the performer holds across the steps of one perform: the sneak, and the seat. */
export interface PerformerState {
  sneaking: boolean;
  /** The vehicle the body rides, when it rides one. */
  aboard: string | undefined;
  /** The last `sequence` the performer wrote; each use writes the next. */
  sequence: number;
}

export function freshState(): PerformerState {
  return { sneaking: false, aboard: undefined, sequence: 0 };
}

/**
 * **Whether the bot makes this input, or refuses it by name** (§2.2), before any
 * packet: a mount's jump, which no call of the library makes and whose boost is
 * unread; a sneak in the saddle and a mount made while a sneak is held, which the
 * pinned server reads as leaving the seat. A refusal is the reason, in words.
 */
export function refusalOf(input: Input, state: Pick<PerformerState, "sneaking" | "aboard">): string | undefined {
  if (input.granted) return undefined;
  const aboard = input.aboard !== undefined || state.aboard !== undefined;
  if (input.do === "jump" && aboard) {
    return (
      "a mount's jump is `entity_action` with `start_horse_jump` and a boost the pinned client's value of is " +
      "unread (spec-0150 U4); the bot makes no such input"
    );
  }
  if (input.do === "sneak" && input.held === true && aboard) {
    return (
      "a sneak held in the saddle unseats the rider in the pinned game a tick later, so it is a dismount the " +
      "step does not state; the bot does not make it"
    );
  }
  if (input.do === "mount" && state.sneaking) {
    return (
      "a mount made while a sneak is held leaves the seat a tick later in the pinned game, so it is a dismount " +
      "the step does not state; the bot does not make it"
    );
  }
  return undefined;
}

/** The word a step ends in when its reading holds (§2's last column). */
export function wordOf(input: Input): Exclude<Ending, "failed" | "not-made"> {
  if (input.granted) return "granted";
  switch (input.do) {
    case "use-item":
    case "use-block":
      return "received";
    case "use-body":
    case "strike-body":
    case "jump":
      return "sent";
    default:
      return "performed";
  }
}

/** The cases a path may hold (spec-0147 `DW1160`): each kind, on foot and aboard, granted where it has a result. */
export interface InputCase {
  readonly do: InputKind;
  readonly aboard: boolean;
  readonly granted: boolean;
}

export function inputCases(): InputCase[] {
  const out: InputCase[] = [];
  for (const k of INPUT_KINDS) {
    for (const aboard of [false, true]) {
      if (k === "mount" && aboard) continue; // a mount while mounted: DW1160
      if (k === "dismount" && !aboard) continue; // a dismount with no mount before it: DW1160
      for (const granted of [false, true]) {
        if (granted && k !== "go" && !GRANTABLE_ACTS.includes(k)) continue;
        out.push({ do: k, aboard, granted });
      }
    }
  }
  return out;
}

// ---------------------------------------------------------------------------
// The geometry a packet states, and the reading of a turn

/** The protocol's number for a face (`block_place.direction`). */
export function directionOf(face: Face): number {
  return FACES.indexOf(face);
}

/** The cursor a `block_place` states: the point the click meets, less the cell, each axis kept inside it. */
export function cursorOf(aim: Vec3Like, cell: Vec3Tuple): { x: number; y: number; z: number } {
  const c = (v: number) => Math.min(1, Math.max(0, v));
  return { x: c(aim.x - cell[0]), y: c(aim.y - cell[1]), z: c(aim.z - cell[2]) };
}

/** The cell an act on a block clicks: the cell, or an area's tile. */
export function clickedCell(target: InputTarget): Vec3Tuple | undefined {
  if ("cell" in target) return target.cell;
  if ("tile" in target) return target.tile;
  return undefined;
}

/** The look a server's `Rotation` (yaw, pitch in degrees) points along, as a unit vector. */
export function lookVector(yawDeg: number, pitchDeg: number): Vec3Like {
  const yaw = (yawDeg * Math.PI) / 180;
  const pitch = (pitchDeg * Math.PI) / 180;
  return { x: -Math.sin(yaw) * Math.cos(pitch), y: -Math.sin(pitch), z: Math.cos(yaw) * Math.cos(pitch) };
}

/** The angle in degrees between two directions. */
export function angleBetween(a: Vec3Like, b: Vec3Like): number {
  const la = Math.hypot(a.x, a.y, a.z);
  const lb = Math.hypot(b.x, b.y, b.z);
  if (la === 0 || lb === 0) return 180;
  const c = (a.x * b.x + a.y * b.y + a.z * b.z) / (la * lb);
  return (Math.acos(Math.min(1, Math.max(-1, c))) * 180) / Math.PI;
}

/** How far the server's look may lie from the aim and the turn still hold (§2: one degree). */
export const LOOK_TOLERANCE_DEG = 1;

/** Whether a body at `eye` looking along the server's (`yaw`, `pitch`) points at `aim` within one degree. */
export function turnHolds(eye: Vec3Like, yawDeg: number, pitchDeg: number, aim: Vec3Like): { holds: boolean; off: number } {
  const want = { x: aim.x - eye.x, y: aim.y - eye.y, z: aim.z - eye.z };
  const off = angleBetween(lookVector(yawDeg, pitchDeg), want);
  return { holds: off <= LOOK_TOLERANCE_DEG, off };
}

// ---------------------------------------------------------------------------
// The readings: commands the bot sends through its op channel, and their parses.
// Each command speaks a line that wears the `[dw:` sigil and a serial, so a line
// is this reading's and no other's.

const sigil = (serial: number, what: string) => `[dw:perform ${serial} ${what}]`;

/** The `tellraw` the server runs when a clause holds, run as and at the bot. */
function whenHolds(serial: number, what: string, clause: string): string {
  return `/execute as @s at @s ${clause} run tellraw @s ${JSON.stringify({ text: sigil(serial, what) })}`;
}

/** Whether the reading's line came back. */
export function said(serial: number, what: string, lines: readonly string[]): boolean {
  const m = sigil(serial, what);
  return lines.some((l) => l.trim() === m);
}

/** Speak an NBT path of the bot (`Pos`, `Rotation`) after the reading's prefix. */
export function nbtReading(serial: number, path: string): string {
  return `/tellraw @s ${JSON.stringify([`[dw:perform ${serial} ${path} `, { nbt: path, entity: "@s" }, "]"])}`;
}

/** The numbers an NBT list reading spoke (`[1.5d, 64.0d, 2.5d]`), or `undefined`. */
export function parseNbtList(serial: number, path: string, lines: readonly string[]): number[] | undefined {
  const prefix = `[dw:perform ${serial} ${path} `;
  for (const line of lines) {
    const at = line.indexOf(prefix);
    if (at < 0) continue;
    const rest = line.slice(at + prefix.length);
    const m = /^\[([^\]]*)\]\]/.exec(rest);
    if (!m) continue;
    const nums = m[1]!.split(",").map((s) => Number.parseFloat(s.trim().replace(/[dfbsL]$/i, "")));
    if (nums.every((n) => Number.isFinite(n))) return nums;
  }
  return undefined;
}

/** The cell the feet stand in, from a `Pos` reading. */
export function cellOfPos(pos: readonly number[]): Vec3Tuple {
  return [Math.floor(pos[0]!), Math.floor(pos[1]!), Math.floor(pos[2]!)] as Vec3Tuple;
}

export function sameCell(a: Vec3Tuple, b: Vec3Tuple): boolean {
  return a[0] === b[0] && a[1] === b[1] && a[2] === b[2];
}

/**
 * **U2: the body's sneaking flag, asked of the server**: an inline
 * `entity_properties` predicate over `flags.is_sneaking`, run as the bot. Read on
 * the pinned server (`docs/reference/player-inputs.md`, *U2*).
 */
export function sneakQuestion(serial: number, held: boolean): string {
  return whenHolds(
    serial,
    "sneak",
    `if predicate {condition:"minecraft:entity_properties",entity:"this",predicate:{flags:{is_sneaking:${held}}}}`,
  );
}

/** Whether the main hand is empty. */
export function emptyHandQuestion(serial: number): string {
  return whenHolds(serial, "hand", "unless items entity @s weapon.mainhand *");
}

/** Whether the main hand's stack is the one `match` picks. */
export function handQuestion(serial: number, match: string): string {
  return whenHolds(serial, "hand", `if items entity @s weapon.mainhand ${match}`);
}

/** The slots a stack is asked of, slot by slot: the hotbar first, then the rest of the player's own inventory. */
export const HOTBAR_SLOTS = 9;
export const INVENTORY_SLOTS = 27;

/** One question a slot: does `match` pick the stack in it (or, with `empty`, is the hotbar slot empty). */
export function slotQuestions(serial: number, match: string | "empty"): string[] {
  const out: string[] = [];
  for (let n = 0; n < HOTBAR_SLOTS; n += 1) {
    out.push(
      match === "empty"
        ? `/execute as @s unless items entity @s hotbar.${n} * run tellraw @s ${JSON.stringify({ text: sigil(serial, `hotbar.${n}`) })}`
        : whenHolds(serial, `hotbar.${n}`, `if items entity @s hotbar.${n} ${match}`),
    );
  }
  if (match === "empty") return out;
  for (let n = 0; n < INVENTORY_SLOTS; n += 1) {
    out.push(whenHolds(serial, `inventory.${n}`, `if items entity @s inventory.${n} ${match}`));
  }
  return out;
}

/** One question a slot of the player's own inventory (not the hotbar): is it empty. */
export function inventoryEmptyQuestions(serial: number): string[] {
  const out: string[] = [];
  for (let n = 0; n < INVENTORY_SLOTS; n += 1) {
    out.push(`/execute as @s unless items entity @s inventory.${n} * run tellraw @s ${JSON.stringify({ text: sigil(serial, `inventory.${n}`) })}`);
  }
  return out;
}

/** Where the server said `match` is: the first slot whose line came back, the hotbar before the rest. */
export function slotFound(
  serial: number,
  lines: readonly string[],
  slots: number = HOTBAR_SLOTS + INVENTORY_SLOTS,
): { readonly kind: "hotbar" | "inventory"; readonly n: number } | undefined {
  for (let n = 0; n < Math.min(slots, HOTBAR_SLOTS); n += 1) {
    if (said(serial, `hotbar.${n}`, lines)) return { kind: "hotbar", n };
  }
  for (let n = 0; n < slots - HOTBAR_SLOTS; n += 1) {
    if (said(serial, `inventory.${n}`, lines)) return { kind: "inventory", n };
  }
  return undefined;
}

/** The window slot of the player's own inventory a server slot is (hotbar.n is 36+n, inventory.n is 9+n). */
export function windowSlotOf(slot: { readonly kind: "hotbar" | "inventory"; readonly n: number }): number {
  return slot.kind === "hotbar" ? 36 + slot.n : 9 + slot.n;
}

/** Where a count reading parks its number (harness-owned storage). */
export const PERFORM_STORAGE = "dw_harness:perform";

/**
 * **U3: the count of the stacks `match` picks on the body, with no change to the
 * body**: `clear` with a count of 0 changes nothing and answers how many it found
 * (`docs/reference/player-inputs.md`, *U3*); its result is stored and spoken, so
 * nothing parses the game's own sentence. None found stores 0.
 */
export function countReading(serial: number, match: string): string[] {
  return [
    `/execute store result storage ${PERFORM_STORAGE} n${serial} int 1 run clear @s ${match} 0`,
    `/tellraw @s ${JSON.stringify([`[dw:perform ${serial} count `, { storage: PERFORM_STORAGE, nbt: `n${serial}` }, "]"])}`,
  ];
}

export function parseCount(serial: number, lines: readonly string[]): number | undefined {
  const prefix = `[dw:perform ${serial} count `;
  for (const line of lines) {
    const at = line.indexOf(prefix);
    if (at < 0) continue;
    const m = /^(-?\d+)\]/.exec(line.slice(at + prefix.length));
    if (m) return Number(m[1]);
  }
  return undefined;
}

/** The item predicate a stack is counted by after a drop or a yield: its item, whatever its components. */
export function itemOnly(match: string): string {
  const i = match.indexOf("[");
  return i < 0 ? match : match.slice(0, i);
}

/** The command a granted `go` applies: the body to the centre of the stance, or its vehicle when aboard. */
export function grantedGoCommand(stand: Vec3Tuple, aboard: boolean): string {
  const [x, y, z] = stand;
  return aboard ? `/execute on vehicle run tp @s ${x + 0.5} ${y} ${z + 0.5}` : `/tp @s ${x + 0.5} ${y} ${z + 0.5}`;
}

/** The command a granted act applies: its `yields` handed whole. */
export function grantedActCommand(y: InputYield): string {
  return `/give @s ${y.give}`;
}

/**
 * The options of an exported selector as `@s[…]` takes them: the selector's own
 * options, less `limit` and `sort`, which choose among many and which `@s` refuses.
 * Commas inside a nested `{…}` or `[…]` are the option's own.
 */
export function selectorAsSelf(selector: string): string {
  const m = /^@[eanprs](?:\[(.*)\])?$/s.exec(selector.trim());
  const inner = m?.[1] ?? "";
  const options: string[] = [];
  let depth = 0;
  let quote: string | undefined;
  let cur = "";
  for (const ch of inner) {
    if (quote !== undefined) {
      cur += ch;
      if (ch === quote) quote = undefined;
      continue;
    }
    if (ch === '"' || ch === "'") quote = ch;
    else if (ch === "{" || ch === "[") depth += 1;
    else if (ch === "}" || ch === "]") depth -= 1;
    if (ch === "," && depth === 0) {
      options.push(cur);
      cur = "";
      continue;
    }
    cur += ch;
  }
  if (cur.trim() !== "") options.push(cur);
  return options
    .map((o) => o.trim())
    .filter((o) => !/^(limit|sort)\s*=/.test(o))
    .join(",");
}

/** A step as the document writes it, for a finding: its index and kind and what it names. */
export function stepSays(j: number, input: Input): string {
  const what =
    input.item ??
    (input.target === undefined
      ? input.stand === undefined
        ? ""
        : JSON.stringify(input.stand)
      : "body" in input.target
        ? input.target.body
        : JSON.stringify("cell" in input.target ? input.target.cell : input.target.tile));
  return `steps/${j}: ${input.do}${what === "" ? "" : ` ${what}`}`;
}
