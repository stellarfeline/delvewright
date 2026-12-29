// A leg proven dry, over which water stands when it is walked.
//
// The route proof judges a leg in the world every write it is sure of leaves;
// water a step of the path lays in front of the leg, but which the leg's end
// does not depend on, may stand there or not, and may come while the leg is
// walked. The body then swims, as a player's does: to the first proven cell out
// of the water, and on along the leg to the same end. Each such leg is a
// finding of the run, and is bounded: a flooded way with no way out of it, or
// one that takes longer than its bound, fails the walk.

import type { Vec3Tuple } from "./critical-path.ts";
import type { GoalSpec } from "./waypoints.ts";

/** What a leg met by water is given: this, and {@link MS_PER_BLOCK} for each block of the way left. */
export const FLOODED_GRACE_MS = 30_000;

/** A sprinting swimmer makes over two blocks a second; this allows one. */
export const MS_PER_BLOCK = 1000;

/** One leg water stood on, as the run reports it. */
export interface FloodedLegRow {
  readonly label: string;
  readonly step: number;
  /** The proven cell the water was first met at. */
  readonly place: Vec3Tuple;
  /** Proven cells passed over because the water stands over a body's head there. */
  passed: number;
  readonly boundMs: number;
  /** How long the way took from there; absent when its end was never reached. */
  tookMs?: number;
}

export interface FloodedLegIo {
  /** Whether the block in `cell` is water; false where the client holds none. */
  water(cell: Vec3Tuple): boolean;
  /** The block the body's feet are in. */
  feet(): Vec3Tuple | undefined;
  /** Admit liquid to the pathfinder for the rest of the leg. */
  admit(): void;
  now(): number;
  log(line: string): void;
}

const cellOf = (g: GoalSpec): Vec3Tuple => [Math.floor(g.x), Math.floor(g.y), Math.floor(g.z)];
const over = (c: Vec3Tuple): Vec3Tuple => [c[0], c[1] + 1, c[2]];

/** The water met on one leg the build proved dry. */
export class FloodedLeg {
  private readonly io: FloodedLegIo;
  private readonly goals: readonly GoalSpec[];
  /** The cells the build proved dry: water anywhere else is no finding here. */
  private readonly proven: ReadonlySet<string>;
  private readonly label: string;
  private readonly step: number;
  private since = 0;
  row: FloodedLegRow | undefined;

  constructor(
    io: FloodedLegIo,
    goals: readonly GoalSpec[],
    proven: readonly Vec3Tuple[],
    label: string,
    step: number,
  ) {
    this.io = io;
    this.proven = new Set(proven.map((c) => c.join(",")));
    this.goals = goals;
    this.label = label;
    this.step = step;
  }

  /**
   * In front of a hop: the goal to walk to, or `undefined` where the hop is
   * passed over. A goal under water is no place a floating body can take, and
   * only the leg's own end is still owed; a climb or a jump whose foot is under
   * water is swum to instead of driven. Throws past the leg's bound.
   */
  before(spec: GoalSpec): GoalSpec | undefined {
    const cell = cellOf(spec);
    const wet = this.io.water(cell);
    if (this.row === undefined) {
      if (!wet || !this.proven.has(cell.join(","))) return spec;
      this.meet(cell, spec);
    }
    this.within();
    const end = this.goals.at(-1);
    const isEnd = end === undefined || cellOf(end).every((v, i) => v === cell[i]);
    if (wet && this.io.water(over(cell)) && !isEnd) {
      this.row!.passed += 1;
      return undefined;
    }
    const foot = spec.climb?.from ?? spec.jump?.from;
    if (foot === undefined || !this.io.water([foot[0], foot[1], foot[2]])) return spec;
    const { climb: _c, jump: _j, ...plain } = spec;
    return plain;
  }

  /** At the leg's end: the time it took, inside its bound. */
  end(): void {
    if (this.row === undefined) return;
    this.within();
    this.row.tookMs = this.io.now() - this.since;
  }

  private meet(cell: Vec3Tuple, spec: GoalSpec): void {
    let left = 0;
    let at = this.io.feet() ?? cell;
    for (const g of this.goals.slice(Math.max(0, this.goals.indexOf(spec)))) {
      const c = cellOf(g);
      left += Math.hypot(c[0] - at[0], c[1] - at[1], c[2] - at[2]);
      at = c;
    }
    const boundMs = FLOODED_GRACE_MS + Math.ceil(left) * MS_PER_BLOCK;
    this.since = this.io.now();
    this.row = { label: this.label, step: this.step, place: cell, passed: 0, boundMs };
    this.io.admit();
    this.io.log(
      `[swim] ${this.label}: water stands at [${cell.join(", ")}], where the leg was proven dry; the body swims on ` +
        `to the leg's own end, ${left.toFixed(0)} block(s) on, within ${boundMs / 1000} s`,
    );
  }

  private within(): void {
    const row = this.row!;
    if (this.io.now() - this.since <= row.boundMs) return;
    throw new Error(
      `${this.label}: water stands at [${row.place.join(", ")}], where the leg was proven dry, and the body did not ` +
        `come to the leg's end within ${row.boundMs / 1000} s of meeting it`,
    );
  }
}

/** The run's one line on such legs (pure), zeroes included. */
export function floodedLegLine(rows: readonly FloodedLegRow[]): string {
  const ended = rows.filter((r) => r.tookMs !== undefined).length;
  return `flooded legs: ${rows.length} leg(s) proven dry were met by water, ${ended} swum to their end`;
}

/** One finding per leg: its name, its step and the place (pure). */
export function floodedLegFindings(rows: readonly FloodedLegRow[]): string[] {
  return rows.map(
    (r) =>
      `${r.label} (step ${r.step}): water stood at [${r.place.join(", ")}], where the build proved the leg dry; ` +
      (r.tookMs === undefined
        ? `the body did not come to the leg's end`
        : `the body swam on to the leg's end in ${(r.tookMs / 1000).toFixed(1)} s of ${r.boundMs / 1000} s, ` +
          `${r.passed} proven cell(s) under water passed over`),
  );
}
