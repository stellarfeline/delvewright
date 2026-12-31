// MineflayerExecutor: a `perform` step (spec-0150 §3, §4) — a play's step, or a
// verb's, made as the inputs a player's client sends.
//
// The step is driven by `runPerform` (`../performance.ts`) over a host this file
// builds from the executor: each input is made by the one performer
// (`executor/perform.ts`), with this executor's walker, its op channel, the
// world its client holds, and the three inputs made aboard (`executor/aboard.ts`)
// on a seat held between performs. Nothing here says what an input is for.

import { TICK_MS, askedTicks } from "../confirm.ts";
import type { Oracle, PerformStep, Step, Vec3Tuple } from "../critical-path.ts";
import { censusOf, stepLabelOf, stepObjective } from "../critical-path.ts";
import { BotDeathError } from "../death.ts";
import { freshState, type Input, type PerformerState } from "../input.ts";
import { performLabel, runPerform, type PerformHost, type PerformRecord } from "../performance.ts";
import { isRejection } from "../rejection.ts";
import type { MineflayerExecutor } from "../executor.ts";
import { aboardSeam, holdLooksForced, vehicleTag, DRIVE_HELD_BUDGET_MS, type AboardBot, type AboardContext, type RideReading, type Seat } from "./aboard.ts";
import { CENSUS_SETTLE_MS } from "./census.ts";
import { delay } from "./connection.ts";
import { EFFECT_SETTLE_MS, expireWindowMs, objectiveWait } from "./objective.ts";
import { heldInput, perform, type AboardSeam, type PerformContext, type TrackedBody } from "./perform.ts";
import { LEDGER_POLL_MS, SCORE_POLL_MS, SCORE_TRACK_TIMEOUT_MS } from "./score.ts";
import { SceneSettledError } from "./walk.ts";
import { nextLegWaypoints } from "../waypoints.ts";

/** How long (ms) a question a play answers may take to come: the tick that asks, and the line's way to the client. */
const ANSWER_WINDOW_MS = 5_000;

/** Where {@link MineflayerExecutor.readRide} parks its answer (harness-owned). */
const RIDE_READ_STORAGE = "dw_harness:ride_read";

/** How long (ms) the server may take to position the bot after it leaves a seat. */
export const RESYNC_GRACE_MS = 3000;

/**
 * How long (ms) a loosed shot's oracle is given before the `look` and the
 * held `use-item` are made again: an arrow's flight across the distances a
 * stance is proven from, and the marker's way back. A harness wait, not a
 * game constant.
 */
export const SHOT_FLIGHT_MS = 2500;

/** The vehicle the bot sits in between performs (spec-0135 §5), as the steps that stay read it. */
export interface Aboard {
  readonly vehicle: string;
}

/** The walk the next input makes, as the step around it sets it. */
export interface WalkPlan {
  label: string;
  /** The walk names no leg: a carry's landing, after a dismount (§3). */
  legless: boolean;
  /** A boat's rider steps off into its water: liquid admitted for this walk. */
  swims: boolean;
  /** The cells of the vehicle's body the walk to its boarding cell goes round. */
  body: readonly Vec3Tuple[];
  /** The cell this step last walked to, or was last known to hold. */
  walked?: Vec3Tuple;
  completion: { objective: string; transport?: Vec3Tuple | undefined } | undefined;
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
    bot.chat(`/execute store success storage ${RIDE_READ_STORAGE} on int 1 on vehicle if entity @s[tag=${tag}]`);
    bot.chat(
      `/tellraw @s ${JSON.stringify([
        { text: marker },
        { nbt: "on", storage: RIDE_READ_STORAGE },
        { text: " " },
        { nbt: "Pos", entity: "@s" },
        { text: "]" },
      ])}`,
    );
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
   * packet, and a dismount by the sneak input sends none (the vanilla record
   * §4): until one comes the bot cannot walk. A teleport to its own position is
   * that packet and moves nothing. Returns whether it came.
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

  /** Clear the seat the bot sat in between performs, and its forced looks. */
  leaveSeat(this: MineflayerExecutor): void {
    this.aboard = undefined;
    this.releaseSeatLooks?.();
    this.releaseSeatLooks = undefined;
  },

  /** The seat and the sneak the performer holds across the run, made at the first perform. */
  performerState(this: MineflayerExecutor): PerformerState {
    this.performer ??= freshState();
    return this.performer;
  },

  /**
   * The three inputs made aboard, on the seat this run holds between performs.
   * `leadsTo` is what the ride carries the party to: its completion during the
   * ride ends the ride there (spec-0139 §4).
   */
  aboardSeamFor(this: MineflayerExecutor, leadsTo: string | undefined): AboardSeam {
    const bot = this.requireBot();
    const step = this.currentStep;
    const ctx: AboardContext = {
      bot: bot as unknown as AboardBot,
      readSeat: (vehicle) => this.readRide(vehicleTag(vehicle)),
      resync: () => this.resyncBody(),
      clock: {
        deadline: (ms) => this.serverDeadline(ms),
        over: (d) => this.deadlineOver(d as ReturnType<MineflayerExecutor["serverDeadline"]>),
        spent: (d) => this.deadlineSpent(d as ReturnType<MineflayerExecutor["serverDeadline"]>),
        // The performer channel's clock: game ticks of the server.
        waitTicks: async (ticks) => {
          await this.waitForGameTicks(ticks, "a dismount's held sneak");
        },
      },
      heldBudgetMs: this.driveHeldBudgetMs ?? DRIVE_HELD_BUDGET_MS,
      ended: () => leadsTo !== undefined && this.completedObjectives.get(leadsTo) === step,
    };
    // The seat is held between performs: each step's seam starts from it and reports every change.
    return aboardSeam(ctx, this.seat, (seat) => {
      this.seat = seat;
    });
  },

  /** The performer's context: this executor's bot, channel, world, walker and seat. */
  performContext(this: MineflayerExecutor, plan: WalkPlan, leadsTo: string | undefined): PerformContext {
    const bot = this.requireBot();
    // Questions answered before this perform are no answer of its steps.
    let heard = this.answered.length;
    // The performer states a point as `{x, y, z}`; mineflayer's `lookAt` takes
    // its own vector (it calls `point.minus`): the one look is made through it.
    const performBot = Object.create(bot) as typeof bot;
    performBot.lookAt = (point: { x: number; y: number; z: number }, force?: boolean) => {
      const p = bot.entity.position;
      return bot.lookAt(p.offset(point.x - p.x, point.y - p.y, point.z - p.z), force);
    };
    // The client's physics loop the turn is written in, heard on the bot itself.
    performBot.once = ((event: "physicsTick", listener: () => void) => bot.once(event, listener)) as typeof bot.once;
    return {
      bot: performBot as unknown as PerformContext["bot"],
      channel: {
        bracketed: (commands) => this.bracketed(commands),
        askBody: (uuid, selects) => this.askBody(uuid, selects),
        waitForGameTicks: (ticks, purpose) => this.waitForGameTicks(ticks, purpose),
      },
      riders: (at, radius) => this.placeRidersNear(at, radius),
      world: () => {
        const { shapes, names, leafOpen } = this.blockShapes();
        return {
          shapes,
          names,
          leafOpen,
          bodiesNear: (at, radius): TrackedBody[] =>
            this.hitboxesNear([at.x - 0.5, at.y, at.z - 0.5], radius).map((hitbox) => {
              const e = bot.entities[hitbox.id] as { uuid?: string } | undefined;
              return { hitbox, uuid: e?.uuid, type: hitbox.name };
            }),
        };
      },
      walker: {
        walk: async (stand, sneaking) => {
          this.walkLegBy = "end";
          plan.walked = stand;
          this.landingSwims = plan.swims;
          this.rideBody = plan.body;
          try {
            await this.walkTo(stand, 0, plan.label, sneaking, plan.completion, undefined, plan.legless ? null : undefined);
          } catch (e) {
            if (e instanceof BotDeathError) throw e;
            if (e instanceof SceneSettledError) return { settled: e.message };
            return e instanceof Error ? e.message : String(e);
          } finally {
            this.walkLegBy = "to";
            this.landingSwims = false;
            this.rideBody = [];
          }
          // The step's own oracle passed during the walk (a reach completes as
          // the body enters its volume): the walk is settled where it stopped.
          // Judged by the step's marker, never by the client's feet, which run
          // a tick ahead of the server's.
          const settled = plan.completion === undefined ? undefined : this.stepSettled(plan.completion);
          if (settled !== undefined) return { settled };
          return undefined;
        },
        // The step walked to one name of a place and acts from another (a
        // bench's own cell, and the cell above it): the build exports the leg
        // between the two, and nothing of it is left to walk.
        held: (stand) => {
          const walked = plan.walked;
          if (walked === undefined || walked.every((v, i) => v === stand[i])) return;
          plan.walked = stand;
          this.passLeg(stand, plan.label);
        },
      },
      aboard: this.aboardSeamFor(leadsTo),
      answered: async (confirm, says) => {
        const next = (): number => this.answered.findIndex((a, i) => i >= heard && a.row.id === confirm && a.said === says);
        if (!(await this.waitFor(() => next() >= 0, ANSWER_WINDOW_MS, SCORE_POLL_MS))) return false;
        heard = next() + 1;
        return true;
      },
    };
  },

  /**
   * **Perform a `perform` step** (spec-0150 §4): ask its `given`, make each
   * input with the one performer, await its oracles. A failed step fails the
   * run, naming its finding; every step's record is kept for the run report.
   * `next` is the step after it: what a ride carries the party to.
   */
  async performStep(this: MineflayerExecutor, step: PerformStep, next?: Step): Promise<void> {
    const label = performLabel(step);
    // A question is answered as it comes, so what this step states is laid
    // out before its first input is made.
    this.toSay.length = 0;
    this.toSay.push(...step.steps.flatMap((s) => (s.do === "answer" ? [{ confirm: s.confirm!, says: s.says! }] : [])));
    const state = this.performerState();
    const objective = stepObjective(step);
    const completion = objective === undefined ? undefined : { objective, transport: step.transport };
    const leadsTo = next === undefined ? undefined : stepObjective(next);
    const plan: WalkPlan = { label, legless: false, swims: false, body: [], completion };
    const ctx = this.performContext(plan, leadsTo);
    const kinds = step.steps.map((s) => s.do).join(", ");
    process.stderr.write(`[perform] ${label}: ${step.steps.length} input(s) (${kinds || "none"}), tries ${step.tries}\n`);
    const host: PerformHost = {
      make: async (input: Input, j: number) => {
        const prev = step.steps[j - 1];
        const after = step.steps[j + 1];
        plan.label = `${label} — steps/${j} ${input.do}`;
        // A carry's landing is walked to with no leg of its own (§3), as the
        // export states it; a boat's rider steps off into its water. A play's
        // `go` after its dismount walks the leg its proof judged.
        plan.legless = input.landing === true;
        plan.swims = prev?.do === "dismount" && this.seatKindLeft === "boat";
        plan.body = input.do === "go" && after?.do === "mount" ? (after.body ?? []) : [];
        if (input.do === "dismount") this.seatKindLeft = this.seat?.kind;
        const r = await perform(ctx, input, state, heldInput(step, j));
        this.syncSeat(state);
        process.stderr.write(
          `[perform] ${label}: steps/${j} ${input.do} — ${r.ends}` +
            (r.finding !== undefined ? ` (${r.finding.class}: ${r.finding.says})` : r.reading ? ` (${r.reading})` : "") +
            "\n",
        );
        return r;
      },
      askTerm: (t) => this.askTerm(t),
      arrivals: (t) => this.markerArrivals.get(t) ?? 0,
      completedAt: (o) => this.completedObjectives.get(o),
      expiredAt: (o) => this.expiredObjectives.get(o),
      waitFor: (pred, ms) => this.waitFor(pred, ms, SCORE_POLL_MS),
      gameTick: async () => (await this.readGameTime(`${label}: a reading of the outcome`)).tick,
      endedAt: (i) => this.endedSteps.get(i),
      atStance: () => this.atStance(),
      fight: (s, met) => this.fightWhile(s, label, met),
      afterInputs: () => this.ridersCensus(step),
      ...(this.bringParty === undefined ? {} : { bringParty: this.bringParty }),
      owed: this.owedArrivals,
      timing: {
        oracleMs: objectiveWait(this.stepRaceWaitMs + askedTicks(this.confirms, this.currentStep) * TICK_MS),
        flightMs: SHOT_FLIGHT_MS,
        expireMs: (within) => expireWindowMs(within),
      },
      log: (line) => process.stderr.write(`${line}\n`),
    };
    // The hand the step found is given back after it (spec-0150 §2, as amended
    // in round 4): a step's empty hand is its own input, and a selected empty
    // slot left behind takes the next stack the body picks up into the main
    // hand, a state no step after it states.
    const heldBefore = (this.requireBot() as unknown as { quickBarSlot?: number }).quickBarSlot;
    let record: PerformRecord;
    try {
      record = await runPerform(host, step, this.currentStep);
    } finally {
      const bot = this.requireBot() as unknown as { quickBarSlot?: number; setQuickBarSlot(n: number): void };
      if (heldBefore !== undefined && bot.quickBarSlot !== heldBefore) {
        bot.setQuickBarSlot(heldBefore);
        process.stderr.write(`[perform] ${label}: the hand given back to hotbar slot ${heldBefore}\n`);
      }
    }
    this.performRecords.push(record);
    process.stderr.write(
      `[perform] ${label}: ${record.verdict}` +
        (record.finding ? ` — ${record.finding.class}${record.finding.step === undefined ? "" : ` at steps/${record.finding.step}`}: ${record.finding.says}` : "") +
        "\n",
    );
    if (record.verdict === "failed") {
      throw new Error(`${label}: ${record.finding?.class ?? "failed"} — ${record.finding?.says ?? "no finding"}`);
    }
    await delay(EFFECT_SETTLE_MS);
  },

  /**
   * Sequencer hook: whether what a play is for came about before it — its
   * objective completed, or its once-only trigger's marker heard, earlier in
   * this run, during a step the bot performed: never before the first step, and
   * never during a mock, which states an act instead of making it. The play is
   * then not performed; the proven legs its `go` inputs
   * would walk are taken off the path, so the walks after it keep their own.
   */
  overtaken(this: MineflayerExecutor, index: number, step: PerformStep, wanted: Oracle, mocks: ReadonlySet<number>): boolean {
    const what = "complete" in wanted ? wanted.complete : "fired" in wanted && wanted.once === true ? wanted.fired : undefined;
    // The step the first marker of it was heard during, a trigger's as an objective's.
    const at = what === undefined ? undefined : this.completedObjectives.get(what);
    if (what === undefined || at === undefined || at < 0 || at >= index || mocks.has(at)) return false;
    let legs = 0;
    for (const input of step.steps) {
      if (input.do !== "go" || input.stand === undefined || !this.waypoints) continue;
      const match = nextLegWaypoints(this.waypoints.legs, this.legCursor, input.stand, undefined, "end");
      if (match.matched) legs += 1;
      this.legCursor = match.cursor;
    }
    this.overtakenPlays.push({ play: performLabel(step), step: index, wanted: what, at });
    process.stderr.write(
      `[perform] ${performLabel(step)}: passed over — ${what}, which it is for, came about during step ${at}; ` +
        `${legs} proven leg(s) of it not walked\n`,
    );
    return true;
  },

  /** Sequencer hook: step `index` has ended; the game tick it ended at. */
  async stepEnded(this: MineflayerExecutor, index: number, step: Step): Promise<void> {
    const { tick } = await this.readGameTime(`step ${index}: the tick it ended at`);
    this.endedSteps.set(index, { tick, label: stepLabelOf(step) });
  },

  /** Hold the seat the performer's state names: forced looks while aboard, released off it. */
  syncSeat(this: MineflayerExecutor, state: PerformerState): void {
    if (state.aboard !== undefined && this.aboard?.vehicle !== state.aboard) {
      this.leaveSeat();
      this.aboard = { vehicle: state.aboard };
      this.releaseSeatLooks = holdLooksForced(this.requireBot() as never);
    } else if (state.aboard === undefined && this.aboard !== undefined) {
      this.leaveSeat();
    }
  },

  /**
   * spec-0135 §5: a census of the riders of the vehicle ridden, read after the
   * step's last input with the bot aboard — the one body it counts. A count
   * that disagrees fails the step by name.
   */
  async ridersCensus(this: MineflayerExecutor, step: PerformStep): Promise<void> {
    for (const row of censusOf(step)) {
      if (row.riders === undefined) continue;
      const tag = this.aboard === undefined ? undefined : vehicleTag(this.aboard.vehicle);
      if (row.riders !== tag) {
        throw new Error(`census ${row.state}: it counts the riders of ${row.riders}, and the bot sits in ${this.aboard?.vehicle ?? "nothing"}`);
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
      if (!passed) throw new Error(`census ${row.state}: ${detail}`);
    }
  },
};
