// MineflayerExecutor: a when step: a condition waited on (spec-0145 §5.2).

import type { EntrySet, Vec3Tuple, WhenStep } from "../critical-path.ts";
import { presentItem } from "../held-item.ts";
import { arrivalsBaseline } from "../play.ts";
import type { Item } from "prismarine-item";
import { delay } from "./connection.ts";
import { EFFECT_SETTLE_MS, OBJECTIVE_TIMEOUT_MS } from "./objective.ts";
import { SCORE_POLL_MS } from "./score.ts";
import { SHOT_DRAW_TICKS, SHOT_FLIGHT_MS, SHOT_TRIES, shotAim, shotAimThrough, shotOutOfReach, shotSpent } from "../shot.ts";
import type { MineflayerExecutor } from "../executor.ts";

/** The items of `step` the bot does not carry, by their unnamespaced name. Pure, for its unit test. */
export function missingItems(step: WhenStep, carried: readonly string[]): string[] {
  const have = new Set(carried);
  return step.items.filter((i) => !have.has(i.replace(/^minecraft:/, "")));
}

/**
 * spec-0148 §7.2: the rows of `step` made before the bot goes to its own
 * stand — every `use` and `shot` with a stand of its own, in order — and the
 * one made from the step's stand, a value that lapses on a step with a place.
 * A `touch` is the stand itself. Pure, for its unit test.
 */
export function entryOrder(step: WhenStep): { before: EntrySet[]; atStand: EntrySet[] } {
  const before: EntrySet[] = [];
  const atStand: EntrySet[] = [];
  for (const row of step.sets) {
    if (row.input === "touch") continue;
    if (row.stand !== undefined) before.push(row);
    else atStand.push(row);
  }
  return { before, atStand };
}

/** The value of `property` in a block's state properties, as a string. */
function stateOf(props: Record<string, unknown>, property: string): string | undefined {
  const v = props[property];
  return v === undefined ? undefined : String(v);
}

/** The executor's methods this file holds; `executor.ts` installs them on its prototype. */
export const methods = {
  /**
   * Walk to the step's `stand` where it names a place, put `hand` in the main
   * hand, and wait for the objective's completion marker. The condition tick
   * judges the condition and completes the objective; the bot only stands and
   * holds, and every item it lacks is named before the wait so a timeout says
   * why.
   */
  async when(this: MineflayerExecutor, step: WhenStep): Promise<void> {
    const bot = this.requireBot();
    const waited = step.objective ?? step.trigger ?? "";
    const label = `when ${waited}`;
    // A `when` trigger performed again (`once: false`, a count) owes a fresh
    // marker: count the arrivals before standing, and wait for one more.
    const performed =
      step.trigger !== undefined ? (this.triggerPerformances.get(step.trigger) ?? 0) : 0;
    // A play granted in front of this step has already broadcast the marker once;
    // that arrival is this step's own, so the fresh ones are counted above it.
    const arrivalsBefore =
      step.trigger !== undefined
        ? arrivalsBaseline(this.markerArrivals.get(step.trigger) ?? 0, this.grantedArrivals.get(step.trigger) ?? 0)
        : 0;
    if (step.trigger !== undefined) this.grantedArrivals.delete(step.trigger);
    if (step.trigger !== undefined) this.triggerPerformances.set(step.trigger, performed + 1);
    const order = entryOrder(step);
    for (const row of order.before) {
      await this.walkTo(row.stand!, 0, `${label} — to set ${row.block} at [${row.cell.join(", ")}]`, step.sneak);
      await this.atStance();
      await this.setEntry(row, label);
    }
    if (step.stand !== undefined && this.aboard === undefined) {
      await this.walkTo(
        step.stand,
        0,
        `${label} — to its stand cell`,
        step.sneak,
        step.objective !== undefined ? { objective: step.objective, transport: step.transport } : undefined,
      );
      await this.atStance();
    }
    for (const row of order.atStand) {
      await this.setEntry(row, label);
    }
    const missing = missingItems(
      step,
      bot.inventory.items().map((i) => i.name),
    );
    if (missing.length > 0) {
      process.stderr.write(`[when] ${label}: the bot carries none of ${missing.join(", ")}\n`);
    }
    if (step.hand !== null) {
      await presentItem<Item>(bot, { requiresItem: step.hand }, label);
    }
    if (step.objective !== undefined) {
      await this.requireObjective(step.objective, label);
    } else if (performed > 0) {
      const arrived = await this.waitFor(
        () => (this.markerArrivals.get(waited) ?? 0) > arrivalsBefore,
        OBJECTIVE_TIMEOUT_MS,
        SCORE_POLL_MS,
      );
      if (!arrived) {
        throw new Error(
          `${label}: performance ${performed + 1} broadcast no fresh marker within ` +
            `${OBJECTIVE_TIMEOUT_MS}ms (${arrivalsBefore} seen before it)`,
        );
      }
    } else {
      await this.awaitObjectiveMarker(waited, label);
    }
    await delay(EFFECT_SETTLE_MS);
  },

  /**
   * spec-0148 §7.2: set one block the step's condition reads, from where the
   * bot stands — a use right-clicks the block, a shot looses a full-drawn
   * arrow on the arc through its centre until the block reads the value —
   * and read the block's state back. A value that stays must read as set; a
   * value that lapses may already have lapsed for a shot, which is retried.
   */
  async setEntry(this: MineflayerExecutor, row: EntrySet, label: string): Promise<void> {
    const bot = this.requireBot();
    const here = (): Vec3Tuple => {
      const p = bot.entity.position;
      return [p.x, p.y, p.z];
    };
    const reads = (): string | undefined => {
      const p = bot.entity.position;
      const b = bot.blockAt(p.offset(row.cell[0] - p.x, row.cell[1] - p.y, row.cell[2] - p.z));
      return b ? stateOf(b.getProperties() as Record<string, unknown>, row.property) : undefined;
    };
    const what = `${label} — ${row.input} ${row.block}[${row.property}=${row.value}] at [${row.cell.join(", ")}]`;
    if (row.input === "use") {
      await this.pressBlock(row.cell, row.block, what);
    } else {
      const bow = bot.inventory.items().find((i) => i.name === "bow");
      if (!bow) throw new Error(`${what}: the bot holds no bow`);
      await bot.equip(bow, "hand");
      let loosed = 0;
      for (let k = 0; ; k++) {
        if (k >= SHOT_TRIES) throw new Error(shotSpent(what, loosed));
        const [x, y, z] = here();
        const eye: Vec3Tuple = [x, y + bot.entity.height * 0.9, z];
        const aim = row.aim !== undefined ? shotAimThrough(eye, row.aim) : shotAim(eye, row.cell);
        if (aim === undefined) throw new Error(shotOutOfReach(what));
        await bot.lookAt(bot.entity.position.offset(aim[0] - x, aim[1] - y, aim[2] - z), true);
        bot.activateItem();
        const drawn = await this.readGameTime(`${what}: the draw`);
        await this.waitForGameTicks(SHOT_DRAW_TICKS, `${what}: a full draw`, drawn.tick);
        bot.deactivateItem();
        loosed += 1;
        if (await this.waitFor(() => reads() === row.value, SHOT_FLIGHT_MS, SCORE_POLL_MS)) break;
      }
      return;
    }
    if (row.hold === "stays" && !(await this.waitFor(() => reads() === row.value, OBJECTIVE_TIMEOUT_MS, SCORE_POLL_MS))) {
      throw new Error(`${what}: the block reads ${JSON.stringify(reads())} after the act`);
    }
  },
};
