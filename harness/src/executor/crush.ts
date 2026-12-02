// MineflayerExecutor: a crush gate's death, walked (spec-0016 §4 addendum).

import type { Vec3Tuple } from "../critical-path.ts";
import {
  atSeat,
  crushDueAt,
  governingSeats,
  openCrushCase,
  type CrushCase,
} from "../crush-death.ts";
import {
  bodyInVolume,
  gateVerdict,
  sameCell,
  seatAtRespawn,
  termKey,
  type CrushGate,
  type DeathPlan,
} from "../death-loop.ts";
import { cycleMs, insideGate } from "../timed-gate.ts";
import type { TimedGate } from "../waypoints.ts";
import { delay } from "./connection.ts";
import type { MineflayerExecutor } from "../executor.ts";

/** Re-aim cadence while the bot keeps its feet in the closing cells. */
const HOLD_TICK_MS = 50;

/** Squared horizontal distance from the stand cell's centre the hold tolerates. */
const HOLD_SLACK_SQ = 0.2 * 0.2;

/**
 * Margin past one full cycle that the hold waits for the closing tick: the
 * window wait already began at an open edge, so the close lands within the open
 * half; this only absorbs server tick jitter.
 */
const HOLD_MARGIN_MS = 5_000;

/** The gate as the timed-gate machinery reads one. */
function asTimedGate(g: CrushGate): TimedGate {
  return {
    id: g.id,
    min: g.region.lo,
    max: g.region.hi,
    block: "",
    openTicks: g.openTicks,
    closedTicks: g.closedTicks,
    phase: g.phase,
    crush: true,
  };
}

/** The executor's methods this file holds; `executor.ts` installs them on its prototype. */
export const methods = {
  /**
   * Out of a gate's span after a closing edge spared the body: wait for the
   * gate to read open, then drive raw onto `mouth` until the feet are clear.
   */
  async leaveSpan(this: MineflayerExecutor, tg: TimedGate, mouth: Vec3Tuple): Promise<void> {
    const bot = this.requireBot();
    const feet = this.feetCell();
    if (feet === undefined || !insideGate(feet, tg)) return;
    await this.waitForGateWindow([tg]);
    const deadline = Date.now() + cycleMs(tg);
    try {
      while (Date.now() < deadline) {
        const now = this.feetCell();
        if (now !== undefined && !insideGate(now, tg)) break;
        const p = bot.entity.position;
        try {
          await bot.lookAt(p.offset(mouth[0] + 0.5 - p.x, 0, mouth[2] + 0.5 - p.z), true);
        } catch {
          // best effort
        }
        bot.setControlState("forward", true);
        await delay(HOLD_TICK_MS);
      }
    } finally {
      bot.clearControlStates();
    }
    const out = this.feetCell();
    process.stderr.write(
      `[crush] ${tg.id}: ${out !== undefined && !insideGate(out, tg) ? "stepped back out onto" : "could NOT step back out onto"} ` +
        `the mouth [${mouth.join(", ")}]\n`,
    );
  },

  /** Every crush case this run made, and what it observed. */
  crushCasesMade(this: MineflayerExecutor): readonly CrushCase[] {
    return this.crushCases;
  },

  /** Arm the crush cases at the critical path's step boundaries. */
  armCrushOnPath(this: MineflayerExecutor): void {
    this.crushOnPath = true;
  },

  /**
   * The crush gates due at the boundary after exported step `index`: not yet
   * tried, and due by {@link crushDueAt}. Reachability is asked by the case.
   */
  crushGatesDue(this: MineflayerExecutor, index: number): CrushGate[] {
    const plan = this.deathPlan;
    if (!this.crushOnPath || plan === undefined) return [];
    return plan.crushGates.filter((g) => !this.crushTried.has(g.id) && crushDueAt(g, index));
  },

  /**
   * Every crush gate no step boundary walked, after the proven path; `boundary`
   * is the path's last exported step. A gate that cannot be reached here is
   * that gate's failure, never a skip. A gate the build names a boundary for is
   * never walked here: its case is recorded as abandoned at the boundary the
   * run did not walk it at.
   */
  async runCrushDeaths(this: MineflayerExecutor, boundary: number): Promise<void> {
    const plan = this.deathPlan;
    if (plan === undefined) return;
    const stage = this.stageNow;
    this.stageNow = "crush-death";
    try {
      for (const g of plan.crushGates) {
        if (this.crushTried.has(g.id)) continue;
        if (g.caseAt !== undefined) {
          this.crushTried.add(g.id);
          const deathCase = openCrushCase(g, g.caseAt, `after step ${g.caseAt}`);
          deathCase.abandoned =
            `the build names the boundary after step ${g.caseAt} for this death, and the run ` +
            `never walked it there`;
          this.crushCases.push(deathCase);
          continue;
        }
        await this.crushCase(plan, g, boundary, "after the critical path");
      }
      if (this.death !== undefined) await this.recoverFromDeath();
    } finally {
      this.stageNow = stage;
    }
  },

  /**
   * **One crush gate's death.** Walk to a mouth, wait for a fresh window, step
   * into the closing cells and keep the feet there until the closing tick; then
   * read where the death happened and where the respawn put the party, against
   * the seats that govern a death at this boundary ({@link governingSeats}).
   *
   * At the boundary the build names (`caseAt`) the walk goes to the mouth the
   * build names (`caseMouth`); nothing is probed, and a walk that falls short
   * is the case's failure. After the path, for a gate the build names no
   * boundary for, the first mouth the pathfinder reaches is walked to, and a
   * gate none of whose mouths can be reached is recorded as abandoned.
   */
  async crushCase(
    this: MineflayerExecutor,
    plan: DeathPlan,
    gate: CrushGate,
    boundary: number,
    at: string,
  ): Promise<void> {
    const bot = this.requireBot();
    if (this.death !== undefined) await this.recoverFromDeath();
    // A disarmed gate's clock is stopped for good: nothing is left to crush.
    if (gate.gate.terms.length > 0) {
      const answers = new Map<string, boolean | undefined>();
      for (const t of gate.gate.terms) {
        if (!answers.has(termKey(t))) answers.set(termKey(t), await this.askTerm(t));
      }
      const verdict = gateVerdict({ stake: gate.id, gates: [gate.gate] }, (t) =>
        answers.get(termKey(t)),
      );
      if (verdict.kind !== "open") {
        this.crushTried.add(gate.id);
        const deathCase = openCrushCase(gate, boundary, at);
        if (verdict.kind === "shut") deathCase.notLiveAtCase = verdict.why;
        else deathCase.abandoned = `whether the gate's clock still runs could not be read — ${verdict.why}`;
        this.crushCases.push(deathCase);
        return;
      }
    }
    // The mouth itself is the goal, asked the way the walk to it will go: this
    // gate's span walled cell for cell, every other crush gate kept out of as an
    // unbound walk keeps out of it. A nearby goal is not the mouth: on the
    // gallery the inner door's near mouth is a sealed vestibule, and a cell two
    // away from it lies on the other side of its wall.
    const others = plan.crushGates.filter((g) => g.id !== gate.id).map((g) => g.region);
    const named = gate.caseMouth;
    const approach =
      named !== undefined
        ? gate.approaches.find((a) => sameCell(a.mouth, named))
        : gate.approaches.find((a) => this.reachableFromHere(a.mouth, 0, [gate.region], others));
    this.crushTried.add(gate.id);
    const deathCase = openCrushCase(gate, boundary, at);
    this.crushCases.push(deathCase);
    deathCase.expectedSeats = governingSeats(plan.seats, boundary).map(
      (i) => `${plan.seats[i]!.label} [${plan.seats[i]!.cell.join(", ")}]`,
    );
    if (approach === undefined) {
      deathCase.abandoned =
        gate.approaches.length === 0
          ? "the build lists no side a body can step into the gate from"
          : `none of its ${gate.approaches.length} mouth(s) ` +
            `(${gate.approaches.map((a) => `[${a.mouth.join(", ")}]`).join(", ")}) can be ` +
            `reached from [${(this.feetCell() ?? []).join(", ")}]`;
      return;
    }
    deathCase.approach = approach;
    process.stderr.write(
      `[crush] ${gate.id} ${at}: walking to the mouth [${approach.mouth.join(", ")}] to stand ` +
        `in [${approach.stand.join(", ")}] on the closing tick; a death here returns the party ` +
        `to ${deathCase.expectedSeats.join(" or ")}\n`,
    );
    const deathsBefore = this.deathSeq;
    this.crushApproachRegion = gate.region;
    const fault = await (async () => {
      try {
        return await this.walkPastReseated(
          `crush approach to ${gate.id}`,
          approach.mouth,
          "the gate mouth",
          undefined,
          0,
        );
      } finally {
        this.crushApproachRegion = undefined;
      }
    })();
    if (this.deathSeq !== deathsBefore) {
      deathCase.abandoned = `the bot died on the walk to the mouth, at ${
        this.lastDeath?.position ? `[${this.lastDeath.position.join(", ")}]` : "?"
      }`;
      return;
    }
    if (fault !== undefined) {
      deathCase.abandoned = fault.why;
      return;
    }
    const tg = asTimedGate(gate);
    const observed = await this.waitForGateWindow([tg], approach.mouth, approach.stand);
    if (!observed) {
      deathCase.abandoned = "the gate's closed→open edge could not be observed from its mouth";
      return;
    }
    // In, and held. The hold is raw control (the timed-gate machinery's own
    // mechanism): face the stand cell's centre and walk while off it.
    const deadline = Date.now() + cycleMs(tg) + HOLD_MARGIN_MS;
    try {
      while (this.deathSeq === deathsBefore && Date.now() < deadline) {
        const feet = this.feetCell();
        if (feet !== undefined && insideGate(feet, tg)) deathCase.enteredRegion = true;
        const p = bot.entity.position;
        const dx = approach.stand[0] + 0.5 - p.x;
        const dz = approach.stand[2] + 0.5 - p.z;
        if (dx * dx + dz * dz > HOLD_SLACK_SQ) {
          try {
            await bot.lookAt(p.offset(dx, 0, dz), true);
          } catch {
            // best effort — a look failure must not end the hold
          }
          bot.setControlState("forward", true);
        } else {
          bot.setControlState("forward", false);
        }
        await delay(HOLD_TICK_MS);
      }
    } finally {
      bot.clearControlStates();
    }
    deathCase.died = this.deathSeq > deathsBefore;
    if (!deathCase.died) {
      process.stderr.write(
        `[crush] ${gate.id}: ${deathCase.enteredRegion ? "stood in the closing cells and is alive" : "never got into the closing cells"}\n`,
      );
      // A body the closing edge spared is shut inside the fill. It waits for the
      // next window and steps back out onto the mouth, so the path goes on from
      // ground it was proven from and the stage reports the crush that failed.
      await this.leaveSpan(tg, approach.mouth);
      return;
    }
    const pos = (this.death ?? this.lastDeath)?.position;
    deathCase.deathPos = pos ? ([...pos] as unknown as Vec3Tuple) : undefined;
    deathCase.credited = deathCase.deathPos !== undefined && bodyInVolume(deathCase.deathPos, gate.region);
    if (deathCase.deathPos !== undefined && bodyInVolume(deathCase.deathPos, gate.region)) {
      deathCase.enteredRegion = true;
    }
    await this.recoverFromDeath();
    const p = bot.entity?.position;
    deathCase.respawnPos = p ? [p.x, p.y, p.z] : undefined;
    if (deathCase.respawnPos !== undefined) {
      const seat = seatAtRespawn(plan.seats, deathCase.respawnPos);
      deathCase.respawnSeat = seat === undefined ? undefined : plan.seats[seat]!.label;
      const respawn = deathCase.respawnPos;
      deathCase.respawnedAtGoverning = governingSeats(plan.seats, boundary).some((i) =>
        atSeat(respawn, plan.seats[i]!),
      );
    }
    process.stderr.write(
      `[crush] ${gate.id}: died at ${
        deathCase.deathPos ? `[${deathCase.deathPos.map((n) => n.toFixed(2)).join(", ")}]` : "?"
      } (${deathCase.credited ? "in" : "OUTSIDE"} the closing cells); respawned at ${
        deathCase.respawnPos ? `[${deathCase.respawnPos.map((n) => n.toFixed(2)).join(", ")}]` : "?"
      } (${deathCase.respawnSeat ?? "no declared seat"}) — ${
        deathCase.respawnedAtGoverning ? "the governing seat" : "NOT the governing seat"
      }\n`,
    );
  },
};
