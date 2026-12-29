// Parser + lookup for the compiler's critical-path waypoints validation artifact
// (`validation/critical-path-waypoints.json`, emitted by the compiler's `waypoints`
// module).
//
// The artifact is COMPILER-PROVEN navigation data: for each walked critical-path
// leg, the ordered waypoint polyline the compile-time DW0311 A* guard proved
// connects it over the assembled geometry. The harness replays these as successive
// nearby pathfinder goals so each solve is trivial, instead of one distant goal
// that explodes mineflayer's A* budget on a large open winding cave (the
// "No path to the goal!" strand on geometry that is provably connected).
//
// Assertions + navigation only (the harness contract): the harness never COMPUTES a
// route — it only replays a route the compiler already proved. Absence of the
// artifact is not an error; the caller falls back to single-goal navigation.

import { readFile } from "node:fs/promises";
import path from "node:path";
import type { Vec3Tuple } from "./critical-path.ts";
import { LISTENER_RADIUS_SQ, type Vibration } from "./sculk.ts";
import { distSq, distSqToRoute, straightRunStep } from "./route.ts";

/** The sub-path of the waypoints artifact relative to `critical-path.json`'s dir. */
const WAYPOINTS_SUBPATH = ["validation", "critical-path-waypoints.json"] as const;

/** How close (blocks) the bot must get to each intermediate waypoint. Small — the
 * waypoints are standable floor cells and the hops between them are short. */
export const WAYPOINT_RANGE = 1;

/**
 * A compiler-exported `timed-gate` (spec-0016 §4): a world region a datapack clock
 * fills and clears on a fixed cycle, so passage is a timing read. The harness gets
 * it as pure navigation metadata — WHERE the fill lands and HOW LONG each half of
 * the cycle runs — which is exactly what it needs to wait for a window instead of
 * declaring a leg unwalkable the moment the gate shuts on it. `region` corners are
 * inclusive and canonical (`min` ≤ `max` componentwise).
 */
export interface TimedGate {
  readonly id: string;
  readonly min: Vec3Tuple;
  readonly max: Vec3Tuple;
  /** The block the region is filled with while closed (informational). */
  readonly block: string;
  readonly openTicks: number;
  readonly closedTicks: number;
  /** Ticks after world init before the first open window. */
  readonly phase: number;
  /**
   * Whether the closing edge KILLS a player caught inside the region (spec-0016 §4
   * addendum — the portcullis judgement, unsurvivable by gearing). A crush gate must
   * never be entered blind: the harness stages at the edge and enters only on an
   * observed fresh window with full margin. `false` for every pre-crush artifact.
   */
  readonly crush: boolean;
}

/** A horizontal face, as a ladder's `facing` names it. */
export type Face = "north" | "south" | "west" | "east";

/**
 * One climb a compiler-proven route takes (spec-0099): where the body takes hold
 * (`from`) and lets go (`to`) — both kept waypoints of the leg — the lowest and
 * highest cell it holds in, the block, and a ladder's facing (a body climbing it
 * pushes the other way, against the block it hangs on). The harness drives the
 * hop `from → to` itself ({@link climbDirection}): mineflayer-pathfinder 2.4.5
 * plans a ladder (`Movements.climbables` holds `ladder` alone, `vine` commented
 * out) but steers a straight-up hop at an undefined yaw and takes `|dy| < 1` as
 * arrival, so neither a descent nor a vine is something it executes on cue.
 */
export interface Climb {
  readonly from: Vec3Tuple;
  readonly to: Vec3Tuple;
  readonly bottom: Vec3Tuple;
  readonly top: Vec3Tuple;
  readonly block: string;
  readonly facing: Face | undefined;
}

/**
 * One jump a compiler-proven route takes (spec-0113 §6): a declared
 * `world.jumps[]` entry the compiler proved makeable, from the cell the body
 * launches in to the cell it lands in — both kept waypoints of the leg — with
 * whether it is sprinted and the run-up the compiler measured behind it. The
 * harness drives the hop `from → to` itself, as the compiler flew it
 * (`executor/jump.ts`), never with the pathfinder's parkour move.
 */
export interface Jump {
  readonly from: Vec3Tuple;
  readonly to: Vec3Tuple;
  readonly sprint: boolean;
  readonly runUp: number;
}

/**
 * The jump's axis as `[dx, dz]`, one of them zero: the compiler's `jump_axis`,
 * the larger of the two offsets taking it.
 */
export function jumpAxis(jump: Pick<Jump, "from" | "to">): readonly [number, number] {
  const dx = jump.to[0] - jump.from[0];
  const dz = jump.to[2] - jump.from[2];
  return Math.abs(dx) >= Math.abs(dz) ? [Math.sign(dx), 0] : [0, Math.sign(dz)];
}

/** One walked critical-path leg: the ordered waypoint polyline connecting `from` to
 * `to`, both raw visited anchor cells (matching `critical-path.json` step `pos`).
 * `timedGates` are the gates the compiler proved this leg's route walks THROUGH —
 * empty for a leg no gate clock can interrupt. */
export interface WaypointLeg {
  readonly from: Vec3Tuple;
  readonly to: Vec3Tuple;
  readonly waypoints: readonly Vec3Tuple[];
  readonly timedGates: readonly TimedGate[];
  /** The climbs the leg's route takes, in route order — empty for a leg that
   * climbs nothing, and for every artifact that predates spec-0099. */
  readonly climbs: readonly Climb[];
  /** The sculk sensors the leg's proven route sets off and the shriekers that
   * answer each (spec-0100 §4.6) — empty for a leg that sets none off. */
  readonly vibrations: readonly Vibration[];
  /** The declared jumps the leg's route takes, in route order (spec-0113 §6). */
  readonly jumps: readonly Jump[];
  /** The moves of a sneak leg the body makes standing (`stand_ups`, spec-0132
   * §5.2), in route order: each a pair of consecutive waypoints. Empty for a
   * leg not walked sneaking. */
  readonly standUps: readonly StandUp[];
  /** The closed doors, trapdoors and fence gates a hand opens that the leg's
   * proven route walks through (`use_gates`, spec-0123 §3.1): each a feet cell
   * and a waypoint of the leg. Empty for a leg that crosses none. */
  readonly doors: readonly Vec3Tuple[];
  /** The cells the leg's proven route swims (`water`, spec-0134 §10), each a
   * waypoint of the leg. Empty for a dry leg. */
  readonly water: readonly Vec3Tuple[];
}

/** The parsed waypoints artifact. Legs are in critical-path order — the compiler
 * emits exactly one leg per WALKED critical position, and the harness walks those
 * positions in the same order, so legs are consumed in lockstep (see
 * {@link nextLegWaypoints}). Keying by destination alone is ambiguous when an anchor
 * is visited more than once, so order — not coordinate — is authoritative.
 * `timedGates` is the campaign's whole gate table; each leg carries the (resolved)
 * subset its route crosses. */
export interface Waypoints {
  readonly version: string;
  readonly campaignId: string;
  readonly timedGates: readonly TimedGate[];
  readonly legs: readonly WaypointLeg[];
}

/** A single pathfinder goal: get within `range` blocks of `(x, y, z)`. */
export interface GoalSpec {
  readonly x: number;
  readonly y: number;
  readonly z: number;
  readonly range: number;
  /** Set when this hop is a climb the compiler proved: the hop from `climb.from`
   * to this goal (`climb.to`) is driven by the climb, never by the pathfinder. */
  readonly climb?: Climb;
  /** Set when this hop is a jump the compiler proved (spec-0113 §6): the hop
   * from `jump.from` to this goal (`jump.to`) is driven by the executor as the
   * compiler flew it, never by the pathfinder. */
  readonly jump?: Jump;
  /** Set when this hop is a move of a sneak leg the body makes standing
   * (`stand_ups`, spec-0132 §5.2). */
  readonly standsUp?: true;
}

/**
 * Raised when the waypoints artifact is present but structurally invalid. A missing
 * artifact is NOT an error (the caller falls back) — only malformed data throws.
 */
export class WaypointsParseError extends Error {
  override readonly name = "WaypointsParseError";
  readonly pointer: string;
  constructor(pointer: string, detail: string) {
    super(`waypoints${pointer} ${detail}`);
    this.pointer = pointer;
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function fail(pointer: string, detail: string): never {
  throw new WaypointsParseError(pointer, detail);
}

function requireString(obj: Record<string, unknown>, key: string, pointer: string): string {
  const value = obj[key];
  if (typeof value !== "string" || value.length === 0) {
    fail(`${pointer}/${key}`, `must be a non-empty string, got ${describe(value)}`);
  }
  return value;
}

/** An absolute `[x, y, z]` integer block position. */
function requireVec3(value: unknown, pointer: string): Vec3Tuple {
  if (!Array.isArray(value)) {
    fail(pointer, `must be an array, got ${describe(value)}`);
  }
  if (value.length !== 3) {
    fail(pointer, `must have exactly 3 elements, got ${value.length}`);
  }
  const coords = value.map((entry, i) => {
    if (typeof entry !== "number" || !Number.isFinite(entry)) {
      fail(`${pointer}/${i}`, `must be a finite number, got ${describe(entry)}`);
    }
    return entry;
  });
  return [coords[0]!, coords[1]!, coords[2]!];
}

/** Whether two integer block positions are identical. */
function samePos(a: Vec3Tuple, b: Vec3Tuple): boolean {
  return a[0] === b[0] && a[1] === b[1] && a[2] === b[2];
}

/** A non-negative integer field (a tick count). */
function requireTicks(obj: Record<string, unknown>, key: string, pointer: string): number {
  const value = obj[key];
  if (typeof value !== "number" || !Number.isInteger(value) || value < 0) {
    fail(`${pointer}/${key}`, `must be a non-negative integer, got ${describe(value)}`);
  }
  return value;
}

/** Parse the optional top-level `timed_gates` table (spec-0016 §4). Absent → `[]`
 * (a campaign with no gate clock, and every artifact that predates the table). */
function parseTimedGates(raw: Record<string, unknown>): TimedGate[] {
  const value = raw["timed_gates"];
  if (value === undefined) return [];
  if (!Array.isArray(value)) {
    fail("/timed_gates", `must be an array, got ${describe(value)}`);
  }
  return value.map((entry, i) => {
    const pointer = `/timed_gates/${i}`;
    if (!isRecord(entry)) {
      fail(pointer, `must be an object, got ${describe(entry)}`);
    }
    const region = entry["region"];
    if (!isRecord(region)) {
      fail(`${pointer}/region`, `must be an object, got ${describe(region)}`);
    }
    const min = requireVec3(region["min"], `${pointer}/region/min`);
    const max = requireVec3(region["max"], `${pointer}/region/max`);
    for (let axis = 0; axis < 3; axis++) {
      if (min[axis]! > max[axis]!) {
        fail(`${pointer}/region`, `min must not exceed max on axis ${axis}`);
      }
    }
    const openTicks = requireTicks(entry, "open_ticks", pointer);
    const closedTicks = requireTicks(entry, "closed_ticks", pointer);
    if (openTicks === 0 || closedTicks === 0) {
      // A half-cycle of 0 is DW0377 at compile time; if one ever reached the harness
      // the wait below would have no window to wait for, so refuse it here.
      fail(pointer, "open_ticks and closed_ticks must both be positive (a clock, not a static gate)");
    }
    // `crush` is optional for compatibility with pre-crush artifacts (absent →
    // false, a gate whose closing edge merely blocks). Present-but-non-boolean is a
    // structural fault: silently coercing it could blind-enter a lethal gate.
    const crushValue = entry["crush"];
    if (crushValue !== undefined && typeof crushValue !== "boolean") {
      fail(`${pointer}/crush`, `must be a boolean, got ${describe(crushValue)}`);
    }
    return {
      id: requireString(entry, "id", pointer),
      min,
      max,
      block: requireString(entry, "block", pointer),
      openTicks,
      closedTicks,
      phase: requireTicks(entry, "phase", pointer),
      crush: crushValue ?? false,
    };
  });
}

const FACES: readonly Face[] = ["north", "south", "west", "east"];

/** Parse a leg's optional `climbs` (spec-0099). Absent → `[]`. */
function parseClimbs(entry: Record<string, unknown>, pointer: string): Climb[] {
  const value = entry["climbs"];
  if (value === undefined) return [];
  if (!Array.isArray(value)) {
    fail(`${pointer}/climbs`, `must be an array, got ${describe(value)}`);
  }
  return value.map((c, j) => {
    const at = `${pointer}/climbs/${j}`;
    if (!isRecord(c)) {
      fail(at, `must be an object, got ${describe(c)}`);
    }
    const facing = c["facing"];
    if (facing !== undefined && !FACES.includes(facing as Face)) {
      fail(`${at}/facing`, `must be one of ${FACES.join(", ")}, got ${JSON.stringify(facing)}`);
    }
    const bottom = requireVec3(c["bottom"], `${at}/bottom`);
    const top = requireVec3(c["top"], `${at}/top`);
    if (bottom[0] !== top[0] || bottom[2] !== top[2] || bottom[1] > top[1]) {
      fail(at, "bottom and top must be one column, bottom not above top");
    }
    return {
      from: requireVec3(c["from"], `${at}/from`),
      to: requireVec3(c["to"], `${at}/to`),
      bottom,
      top,
      block: requireString(c, "block", at),
      facing: facing as Face | undefined,
    };
  });
}

/**
 * One move of a sneak leg a crouched body cannot make (spec-0132 §5.2): the
 * compiler's answer (`waypoints::stand_ups`), which the bot reads and never
 * re-derives — the sculk model hears exactly these moves.
 */
export interface StandUp {
  readonly from: Vec3Tuple;
  readonly to: Vec3Tuple;
  readonly why: "climb-down" | "step-down" | "jump";
}

const STAND_UP_MOVES = ["climb-down", "step-down", "jump"] as const;

/** Parse a leg's optional `stand_ups` (spec-0132 §5.2). Absent → `[]`. */
function parseStandUps(entry: Record<string, unknown>, pointer: string): StandUp[] {
  const value = entry["stand_ups"];
  if (value === undefined) return [];
  if (!Array.isArray(value)) {
    fail(`${pointer}/stand_ups`, `must be an array, got ${describe(value)}`);
  }
  return value.map((u, i) => {
    const at = `${pointer}/stand_ups/${i}`;
    if (!isRecord(u)) fail(at, `must be an object, got ${describe(u)}`);
    const why = u["why"];
    if (typeof why !== "string" || !(STAND_UP_MOVES as readonly string[]).includes(why)) {
      fail(`${at}/why`, `must be one of ${STAND_UP_MOVES.join(", ")}, got ${describe(why)}`);
    }
    return {
      from: requireVec3(u["from"], `${at}/from`),
      to: requireVec3(u["to"], `${at}/to`),
      why: why as StandUp["why"],
    };
  });
}

/** Parse a leg's optional `jumps` (spec-0113 §6). Absent → `[]`. */
function parseJumps(entry: Record<string, unknown>, pointer: string): Jump[] {
  const value = entry["jumps"];
  if (value === undefined) return [];
  if (!Array.isArray(value)) {
    fail(`${pointer}/jumps`, `must be an array, got ${describe(value)}`);
  }
  return value.map((j, i) => {
    const at = `${pointer}/jumps/${i}`;
    if (!isRecord(j)) {
      fail(at, `must be an object, got ${describe(j)}`);
    }
    const sprint = j["sprint"];
    if (typeof sprint !== "boolean") {
      fail(`${at}/sprint`, `must be a boolean, got ${describe(sprint)}`);
    }
    const runUp = j["run_up"];
    if (typeof runUp !== "number" || !Number.isInteger(runUp) || runUp < 0) {
      fail(`${at}/run_up`, `must be a whole number of cells, got ${describe(runUp)}`);
    }
    return {
      from: requireVec3(j["from"], `${at}/from`),
      to: requireVec3(j["to"], `${at}/to`),
      sprint,
      runUp,
    };
  });
}

/**
 * Parse a leg's optional `vibrations` (spec-0100 §4.6). Absent → `[]`. A sensor
 * not within 8 blocks (`distSqr ≤ 64`) of its leg's route — the polyline through
 * its waypoints, on which every route cell the compiler predicted from lies
 * ({@link distSqToRoute}) — or a shrieker
 * not within 8 of its sensor, is a prediction the game cannot make, refused.
 */
function parseVibrations(
  entry: Record<string, unknown>,
  pointer: string,
  waypoints: readonly Vec3Tuple[],
): Vibration[] {
  const value = entry["vibrations"];
  if (value === undefined) return [];
  if (!Array.isArray(value)) {
    fail(`${pointer}/vibrations`, `must be an array, got ${describe(value)}`);
  }
  return value.map((v, j) => {
    const at = `${pointer}/vibrations/${j}`;
    if (!isRecord(v)) {
      fail(at, `must be an object, got ${describe(v)}`);
    }
    const sensor = requireVec3(v["sensor"], `${at}/sensor`);
    if (distSqToRoute(sensor, waypoints) > LISTENER_RADIUS_SQ) {
      fail(`${at}/sensor`, "is not within 8 blocks of its leg's route");
    }
    const cells = (list: unknown, where: string): Vec3Tuple[] => {
      if (!Array.isArray(list)) {
        fail(where, `must be an array, got ${describe(list)}`);
      }
      return list.map((k, i) => {
        const cell = requireVec3(k, `${where}/${i}`);
        if (distSq(cell, sensor) > LISTENER_RADIUS_SQ) {
          fail(`${where}/${i}`, "is not within 8 blocks of its sensor");
        }
        return cell;
      });
    };
    const shriekers = cells(v["shriekers"], `${at}/shriekers`);
    const held = v["withheld"];
    if (held === undefined) return { sensor, shriekers };
    if (!isRecord(held)) {
      fail(`${at}/withheld`, `must be an object, got ${describe(held)}`);
    }
    return { sensor, shriekers, withheld: cells(held["shriekers"], `${at}/withheld/shriekers`) };
  });
}

/** Validate and normalize a parsed JSON value into a {@link Waypoints}. */
export function parseWaypoints(raw: unknown): Waypoints {
  if (!isRecord(raw)) {
    fail("", `must be an object, got ${describe(raw)}`);
  }
  const version = requireString(raw, "version", "");
  const campaignId = requireString(raw, "campaign_id", "");
  const timedGates = parseTimedGates(raw);
  const gatesById = new Map(timedGates.map((g) => [g.id, g]));

  const legsValue = raw["legs"];
  if (!Array.isArray(legsValue)) {
    fail("/legs", `must be an array, got ${describe(legsValue)}`);
  }
  const legs: WaypointLeg[] = legsValue.map((entry, i) => {
    const pointer = `/legs/${i}`;
    if (!isRecord(entry)) {
      fail(pointer, `must be an object, got ${describe(entry)}`);
    }
    const from = requireVec3(entry["from"], `${pointer}/from`);
    const to = requireVec3(entry["to"], `${pointer}/to`);
    const wpsValue = entry["waypoints"];
    if (!Array.isArray(wpsValue)) {
      fail(`${pointer}/waypoints`, `must be an array, got ${describe(wpsValue)}`);
    }
    if (wpsValue.length === 0) {
      fail(`${pointer}/waypoints`, "must contain at least one waypoint");
    }
    const waypoints = wpsValue.map((w, j) => requireVec3(w, `${pointer}/waypoints/${j}`));
    // Gate ids are resolved against the table at PARSE time, so a leg naming a gate
    // the artifact does not declare is a hard structural fault (the run would
    // otherwise silently lose the wait the compiler said this leg needs).
    const gatesValue = entry["timed_gates"];
    let legGates: readonly TimedGate[] = [];
    if (gatesValue !== undefined) {
      if (!Array.isArray(gatesValue)) {
        fail(`${pointer}/timed_gates`, `must be an array, got ${describe(gatesValue)}`);
      }
      legGates = gatesValue.map((id, j) => {
        if (typeof id !== "string") {
          fail(`${pointer}/timed_gates/${j}`, `must be a string, got ${describe(id)}`);
        }
        const gate = gatesById.get(id);
        if (!gate) {
          fail(
            `${pointer}/timed_gates/${j}`,
            `names ${JSON.stringify(id)}, which is not declared in the top-level timed_gates table`,
          );
        }
        return gate;
      });
    }
    const climbs = parseClimbs(entry, pointer);
    // A climb's two ends are waypoints of its own leg by contract: the hop
    // between them is the climb. One that is not is a structural fault — the run
    // would otherwise walk a climb with the pathfinder and never say so.
    for (const [j, c] of climbs.entries()) {
      for (const end of ["from", "to"] as const) {
        if (!waypoints.some((w) => samePos(w, c[end]))) {
          fail(`${pointer}/climbs/${j}/${end}`, "is not one of the leg's waypoints");
        }
      }
    }
    const vibrations = parseVibrations(entry, pointer, waypoints);
    const jumps = parseJumps(entry, pointer);
    // A jump's two ends are waypoints of its own leg, adjacent: the hop between
    // them is the jump.
    for (const [j, jump] of jumps.entries()) {
      const a = waypoints.findIndex((w) => samePos(w, jump.from));
      const b = waypoints.findIndex((w) => samePos(w, jump.to));
      if (a < 0 || b !== a + 1) {
        fail(`${pointer}/jumps/${j}`, "its from and to are not consecutive waypoints of the leg");
      }
    }
    const standUps = parseStandUps(entry, pointer);
    // A stand-up's two ends are waypoints of its own leg, adjacent: the hop
    // between them is the move made standing.
    for (const [j, u] of standUps.entries()) {
      const a = waypoints.findIndex((w) => samePos(w, u.from));
      const b = waypoints.findIndex((w, k) => k > a && samePos(w, u.to));
      if (a < 0 || b !== a + 1) {
        fail(`${pointer}/stand_ups/${j}`, "its from and to are not consecutive waypoints of the leg");
      }
    }
    // A door the route opens is a kept waypoint by contract (the compiler never
    // thins it away); one that is not is a structural fault — the crossing could
    // not then be asserted.
    const doorsValue = entry["use_gates"];
    let doors: Vec3Tuple[] = [];
    if (doorsValue !== undefined) {
      if (!Array.isArray(doorsValue)) {
        fail(`${pointer}/use_gates`, `must be an array, got ${describe(doorsValue)}`);
      }
      doors = doorsValue.map((d, j) => {
        const cell = requireVec3(d, `${pointer}/use_gates/${j}`);
        if (!waypoints.some((w) => samePos(w, cell))) {
          fail(`${pointer}/use_gates/${j}`, "is not one of the leg's waypoints");
        }
        return cell;
      });
    }
    // spec-0134 §10: the water a leg swims is a kept waypoint by contract.
    const waterValue = entry["water"];
    let water: Vec3Tuple[] = [];
    if (waterValue !== undefined) {
      if (!Array.isArray(waterValue)) {
        fail(`${pointer}/water`, `must be an array, got ${describe(waterValue)}`);
      }
      water = waterValue.map((d, j) => {
        const cell = requireVec3(d, `${pointer}/water/${j}`);
        if (!waypoints.some((w) => samePos(w, cell))) {
          fail(`${pointer}/water/${j}`, "is not one of the leg's waypoints");
        }
        return cell;
      });
    }
    return { from, to, waypoints, timedGates: legGates, climbs, vibrations, jumps, standUps, doors, water };
  });

  return { version, campaignId, timedGates, legs };
}

/** Parse waypoints JSON text: JSON.parse then structural validation. */
export function parseWaypointsJson(text: string): Waypoints {
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch (cause) {
    const detail = cause instanceof Error ? cause.message : String(cause);
    throw new WaypointsParseError("", `is not valid JSON: ${detail}`);
  }
  return parseWaypoints(raw);
}

/**
 * Load the waypoints artifact that sits alongside `criticalPathPath`
 * (`<dir>/validation/critical-path-waypoints.json`). Returns `undefined` when the
 * artifact is absent — the caller then falls back to single-goal navigation. A
 * present-but-malformed artifact throws {@link WaypointsParseError}.
 */
export async function loadWaypointsForCriticalPath(
  criticalPathPath: string,
): Promise<Waypoints | undefined> {
  const wpPath = path.join(path.dirname(criticalPathPath), ...WAYPOINTS_SUBPATH);
  let text: string;
  try {
    text = await readFile(wpPath, "utf8");
  } catch (err) {
    if ((err as NodeJS.ErrnoException).code === "ENOENT") {
      return undefined; // no artifact → fall back to single-goal navigation
    }
    throw err;
  }
  return parseWaypointsJson(text);
}

/**
 * The per-world waypoint artifact that accompanies a story world's executable
 * path (spec-0108 §4.3): `world-path-<k>.json` → `world-waypoints-<k>.json`, same
 * directory. A derivation, not a search — the compiler emits both names from one
 * index, so the two files are one contract. Throws on a path file that is not in
 * the `world-path-<k>.json` shape (that would be a branch-plan contract break,
 * not a missing artifact).
 */
export function branchWaypointsFileFor(branchPathFile: string): string {
  const base = path.basename(branchPathFile);
  if (!base.startsWith("world-path-") || !base.endsWith(".json")) {
    throw new WaypointsParseError(
      "",
      `cannot derive a per-world waypoints file from ${JSON.stringify(branchPathFile)} — ` +
        `expected a world-path-<k>.json (the branch-plan contract)`,
    );
  }
  return path.join(
    path.dirname(branchPathFile),
    `world-waypoints-${base.slice("world-path-".length)}`,
  );
}

/**
 * Load the per-branch waypoint artifact beside a branch's executable path.
 * Returns `undefined` when absent — the CALLER must then fall back
 * LOUDLY (stderr + a run-report finding), never silently: an un-waypointed branch
 * walk is terrain-flaky where the waypointed one is deterministic, and a reader
 * comparing runs needs to know which kind this was. Present-but-malformed throws
 * {@link WaypointsParseError}, same stance as the critical-path artifact.
 */
export async function loadWaypointsForBranchPath(
  branchPathFile: string,
): Promise<Waypoints | undefined> {
  const wpPath = branchWaypointsFileFor(branchPathFile);
  let text: string;
  try {
    text = await readFile(wpPath, "utf8");
  } catch (err) {
    if ((err as NodeJS.ErrnoException).code === "ENOENT") {
      return undefined; // caller reports the loud fallback
    }
    throw err;
  }
  return parseWaypointsJson(text);
}

/** The result of an ordered leg match: the proven waypoint polyline to replay (or
 * `undefined` for single-goal fallback) and the advanced cursor. */
export interface LegMatch {
  /**
   * Whether the leg at `cursor` IS this walk's leg. Distinct from
   * `timedGates.length === 0`, which a matched leg crossing no gate reports too:
   * "the compiler proved this route crosses nothing" and "there is no proven route
   * for this walk at all" are different facts, and only the second leaves the
   * campaign's declared gate table as the walk's authority (`gatesBindingWalk`).
   */
  readonly matched: boolean;
  readonly waypoints: readonly Vec3Tuple[] | undefined;
  /** The timed gates the matched leg's proven route crosses (empty when none, and
   * when no leg matched — an unmatched walk has no proven route to narrow the
   * campaign's declared table with). */
  readonly timedGates: readonly TimedGate[];
  /** The climbs the matched leg's route takes (empty when none, or no match). */
  readonly climbs: readonly Climb[];
  /** The vibrations the matched leg is predicted to make (empty when none, or
   * no match). */
  readonly vibrations: readonly Vibration[];
  /** The declared jumps the matched leg's route takes (empty when none, or no match). */
  readonly jumps: readonly Jump[];
  /** The moves the matched sneak leg makes standing (empty when none, or no match). */
  readonly standUps: readonly StandUp[];
  /** The doors a hand opens the matched leg's route walks through (empty when
   * none, or no match). */
  readonly doors: readonly Vec3Tuple[];
  /** The water the matched leg swims (empty when none, or no match). */
  readonly water: readonly Vec3Tuple[];
  readonly cursor: number;
  /**
   * Whether the walk starts where the matched leg was proven from: within
   * {@link LEG_START_REACH} blocks of the leg's `from`. A leg's waypoints and its
   * `timed_gates` are a proof about the route FROM `from`; a walk that reaches the
   * same destination from somewhere else (a die-retry return from a respawn seat, a
   * walk after a body dragged the bot across the map) crosses whatever lies between
   * ITS start and the leg, and the leg's gate subset says nothing about that. Such a
   * walk still consumes the leg (the lockstep order is unchanged), but its gates come
   * from the declared table. `true` when no start was given or no leg matched.
   */
  readonly startsOnLeg: boolean;
  /** The walk's start distance from the matched leg's `from`, when both are known. */
  readonly startOffset: number | undefined;
}

/**
 * How far from a leg's proven `from` a walk may start and still be the walk that
 * leg proved, in blocks (Euclidean, feet cells). A step walk starts where the
 * previous step left the bot: within that walk's final range of its destination
 * (at most 3 for an NPC, a chest, an interaction, a wave) and then moved by at most
 * a 3-block stance search, so 6. A respawn seat is not on the leg, and is refused.
 */
export const LEG_START_REACH = 6;

/**
 * Lockstep leg matcher (pure). If the leg at `cursor` targets `pos` — by its
 * `to`, the anchor a step with a `pos` names; or, `by: "end"`, by its last
 * waypoint, the stance a `perform` step's `go` names (spec-0150 §3), which
 * carries no `pos` (a play's `go` to a place names the place, the leg's own
 * `to`) — return its
 * waypoints and `cursor + 1` (consume it); otherwise return `undefined` waypoints
 * and the UNCHANGED cursor (the caller falls back to single-goal navigation, and a
 * later walked step can still match this leg).
 *
 * Order — not destination coordinate — is authoritative: the compiler emits exactly
 * one leg per walked critical position in path order, and the harness walks those
 * positions in the same order. A sub-walk (e.g. chasing a wave mob) or a
 * post-transport step whose target is not the next leg's destination simply does
 * not consume, so an anchor visited more than once never grabs the wrong leg's
 * route.
 */
export function nextLegWaypoints(
  legs: readonly WaypointLeg[],
  cursor: number,
  pos: Vec3Tuple,
  start?: Vec3Tuple,
  by: "to" | "end" = "to",
): LegMatch {
  const leg = legs[cursor];
  const last = leg?.waypoints[leg.waypoints.length - 1];
  if (leg && (samePos(leg.to, pos) || (by === "end" && last !== undefined && samePos(last, pos)))) {
    const startOffset = start === undefined ? undefined : distance(start, leg.from);
    return {
      matched: true,
      waypoints: leg.waypoints,
      timedGates: leg.timedGates,
      climbs: leg.climbs,
      vibrations: leg.vibrations,
      jumps: leg.jumps,
      standUps: leg.standUps,
      doors: leg.doors,
      water: leg.water,
      cursor: cursor + 1,
      startsOnLeg: startOffset === undefined || startOffset <= LEG_START_REACH,
      startOffset,
    };
  }
  return {
    matched: false,
    waypoints: undefined,
    timedGates: [],
    climbs: [],
    vibrations: [],
    jumps: [],
    standUps: [],
    doors: [],
    water: [],
    cursor,
    startsOnLeg: true,
    startOffset: undefined,
  };
}

/**
 * The run's one line on its proven legs (pure): how many of them a walk took, in
 * path order, and the first that none did. A leg no walk takes holds the cursor,
 * so every leg after it goes unread and the walks it was proven for are the
 * pathfinder's own.
 */
export function legBindingLine(legs: readonly WaypointLeg[], cursor: number): string {
  const next = legs[cursor];
  return (
    `leg binding: ${Math.min(cursor, legs.length)} of ${legs.length} proven leg(s) taken by a walk, in path order` +
    (next === undefined
      ? ""
      : `; none took leg ${cursor}, [${next.from.join(", ")}] to [${next.to.join(", ")}], nor any after it`)
  );
}

/**
 * What a path walked to its end owes of its proven legs: every one taken. A run
 * that stopped on the way leaves the legs ahead of it, and owes nothing here.
 */
export function legBindingFailures(
  legs: readonly WaypointLeg[],
  cursor: number,
  walkedToTheEnd: boolean,
): readonly string[] {
  if (!walkedToTheEnd || cursor >= legs.length) return [];
  return [
    `${legBindingLine(legs, cursor)}. The path was walked to its end with ${legs.length - cursor} leg(s) ` +
      `unread, so the routes the build proved are not the routes this run walked: the path's stances and ` +
      `its waypoint legs disagree on the order`,
  ];
}

function distance(a: Vec3Tuple, b: Vec3Tuple): number {
  return Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
}

/**
 * Drop proven waypoints the bot's own physical model cannot stand on. A waypoint is
 * a FEET cell the compiler proved standable under its full-solid occupancy model —
 * every non-air block is a 1×1×1 cube, so the compiler can prove a leg by standing
 * the player ON TOP of a fence (a legal +1 step in that model). Vanilla physics
 * makes a fence 1.5 blocks tall, and mineflayer-pathfinder marks any block whose
 * collision shape is taller than 1 (fence/wall/closed fence-gate) NON-physical
 * (`Movements.fences`): it will never solve a subgoal standing atop one, so replaying
 * that waypoint as a hard hop wedges the leg. `supportStandable(cell)` reports
 * whether the block directly below a feet cell is one the bot can actually stand on;
 * a waypoint that fails it is dropped. Endpoints are not special-cased — the leg's
 * TRUE destination is appended by {@link walkGoals} regardless — so the compiler's
 * actual proof (end-to-end connectivity) is preserved; the pathfinder simply bridges
 * the neighbouring proven cells with a real-shape route (through the adjacent gate,
 * opening it as a player must). Pure (predicate injected) so it is unit-testable
 * without a bot.
 */
export function retainStandableWaypoints(
  waypoints: readonly Vec3Tuple[],
  supportStandable: (cell: Vec3Tuple) => boolean,
): readonly Vec3Tuple[] {
  return waypoints.filter((w) => supportStandable(w));
}

/**
 * The longest hop, in blocks along its run, the harness hands the pathfinder.
 *
 * mineflayer-pathfinder searches only blocks the client holds: a goal in a chunk
 * the client has not been sent exhausts the search over what it has and answers
 * "No path to the goal!" a few blocks into the hop. The client holds the chunks
 * within the served view distance, which the campaign declares and whose floor is
 * `delvewright_dsl::viewdistance::FLOOR` (10 chunks, 160 blocks). 64 blocks puts
 * a hop's goal at most 5 chunks from the chunk the hop starts in, inside the
 * served radius at the floor with room to spare, so no hop the plan can emit
 * depends on how far the client sees.
 */
export const MAX_HOP_BLOCKS = 64;

/** What {@link subdivideStraightRuns} did: the cells, and its binding counts. */
export interface Subdivision {
  readonly cells: readonly Vec3Tuple[];
  /** Hops longer than the bound that were straight runs, and so were split. */
  readonly split: number;
  /** Proven cells inserted into them. */
  readonly inserted: number;
  /** Hops longer than the bound that are NOT one straight equal-step run, left whole. */
  readonly unsplittable: readonly (readonly [Vec3Tuple, Vec3Tuple])[];
}

/**
 * Split every hop longer than `maxHop` into hops of at most `maxHop` blocks, using
 * the proven cells of its own run.
 *
 * The compiler thins a proven route to its corners (`waypoints::thin`): between two
 * consecutive exported cells the route is ONE straight run of equal unit steps, so
 * every cell `a + k·step` between them is a cell the compiler proved. A pair is
 * split only when it has exactly that shape — each component of `b − a` is 0 or
 * ±n for the run's length n — and the inserted cells are those proven cells, never
 * a point the compiler did not walk. A long pair of any other shape is left whole
 * and reported. Pure.
 */
export function subdivideStraightRuns(
  cells: readonly Vec3Tuple[],
  maxHop: number = MAX_HOP_BLOCKS,
): Subdivision {
  const out: Vec3Tuple[] = [];
  const unsplittable: (readonly [Vec3Tuple, Vec3Tuple])[] = [];
  let split = 0;
  let inserted = 0;
  cells.forEach((b, i) => {
    const a = i > 0 ? cells[i - 1] : undefined;
    if (a !== undefined) {
      const n = Math.max(Math.abs(b[0] - a[0]), Math.abs(b[1] - a[1]), Math.abs(b[2] - a[2]));
      if (n > maxHop) {
        const step = straightRunStep(a, b);
        if (step) {
          for (let k = maxHop; k < n; k += maxHop) {
            out.push([a[0] + step[0] * k, a[1] + step[1] * k, a[2] + step[2] * k]);
            inserted += 1;
          }
          split += 1;
        } else {
          unsplittable.push([a, b]);
        }
      }
    }
    out.push(b);
  });
  return { cells: out, split, inserted, unsplittable };
}

/**
 * The ordered pathfinder goals for a walk to `pos` at `finalRange`: the given proven
 * waypoint hops (each at {@link WAYPOINT_RANGE}) followed by the final destination
 * goal. When `legWaypoints` is `undefined` (no leg matched), just the single
 * destination goal — the original single-goal behavior (fallback). Pure (no bot) so
 * the leg-by-leg plan is unit-testable.
 */
export function walkGoals(
  legWaypoints: readonly Vec3Tuple[] | undefined,
  pos: Vec3Tuple,
  finalRange: number,
  climbs: readonly Climb[] = [],
  jumps: readonly Jump[] = [],
  standUps: readonly StandUp[] = [],
): readonly GoalSpec[] {
  const out: GoalSpec[] = [];
  if (legWaypoints) {
    for (const [x, y, z] of legWaypoints) {
      const prev = out[out.length - 1];
      // The hop whose start is a climb's `from` and whose end is its `to` IS the
      // climb (spec-0099): it carries the climb, so the executor drives it.
      const climb = climbs.find(
        (c) => samePos(c.to, [x, y, z]) && prev !== undefined && samePos(c.from, [prev.x, prev.y, prev.z]),
      );
      // The hop from a jump's `from` to its `to` IS the jump (spec-0113 §6).
      const jump = jumps.find(
        (j) => samePos(j.to, [x, y, z]) && prev !== undefined && samePos(j.from, [prev.x, prev.y, prev.z]),
      );
      // The hop from a stand-up's `from` to its `to` is made standing (spec-0132 §5.2).
      const standsUp = standUps.some(
        (u) => samePos(u.to, [x, y, z]) && prev !== undefined && samePos(u.from, [prev.x, prev.y, prev.z]),
      );
      const base = { x, y, z, range: WAYPOINT_RANGE, ...(standsUp ? { standsUp: true as const } : {}) };
      out.push(climb ? { ...base, climb } : jump ? { ...base, jump } : base);
    }
  }
  out.push({ x: pos[0], y: pos[1], z: pos[2], range: finalRange });
  return out;
}

/** Which way a climb goes, from where it takes hold to where it lets go. */
export function climbDirection(climb: Climb): "up" | "down" {
  return climb.to[1] > climb.from[1] ? "up" : "down";
}

/**
 * The cell a climbing body pushes toward: for a ladder, the block it hangs on —
 * one step against its `facing` from the column — at the height of `at`. A body
 * pushing into a ladder collides horizontally, and vanilla gives a body on a
 * climbable that collides (or holds jump) its climbing speed. `undefined` for a
 * climbable with no facing (a vine), which the body climbs by holding jump.
 */
export function supportCell(climb: Climb, at: number): Vec3Tuple | undefined {
  const step: Record<Face, readonly [number, number]> = {
    north: [0, 1], // the ladder faces north; the block behind it is south
    south: [0, -1],
    west: [1, 0],
    east: [-1, 0],
  };
  if (climb.facing === undefined) return undefined;
  const [dx, dz] = step[climb.facing];
  return [climb.bottom[0] + dx, at, climb.bottom[2] + dz];
}

function describe(value: unknown): string {
  if (value === null) return "null";
  if (Array.isArray(value)) return "array";
  return typeof value;
}

/**
 * The index of the waypoint nearest `target` (straight-line), ties to the
 * earlier one — where along a proven leg a crossing the compiler measured lies.
 * `0` for an empty list.
 */
export function nearestIndex(cells: readonly Vec3Tuple[], target: Vec3Tuple): number {
  let best = 0;
  let bestD = Number.POSITIVE_INFINITY;
  cells.forEach((c, i) => {
    const d = (c[0] - target[0]) ** 2 + (c[1] - target[1]) ** 2 + (c[2] - target[2]) ** 2;
    if (d < bestD) {
      best = i;
      bestD = d;
    }
  });
  return best;
}

/**
 * Which of a leg's doors (spec-0123 §3.1) the walk's feet stood in: every cell
 * of `doors` paired with whether `visited` holds it. Pure, so the crossing rule
 * is tested without a server; the walk records the feet cells and asserts that
 * every door was crossed — never how the door opened.
 */
export function doorsCrossed(
  doors: readonly Vec3Tuple[],
  visited: readonly Vec3Tuple[],
): { readonly door: Vec3Tuple; readonly crossed: boolean }[] {
  return doors.map((door) => ({ door, crossed: visited.some((v) => samePos(v, door)) }));
}
