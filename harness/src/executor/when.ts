// MineflayerExecutor: a when step: a condition waited on (spec-0145 §5.2).

import type { WhenStep } from "../critical-path.ts";
import { presentItem } from "../held-item.ts";
import { arrivalsBaseline } from "../play.ts";
import type { Item } from "prismarine-item";
import { delay } from "./connection.ts";
import { EFFECT_SETTLE_MS, OBJECTIVE_TIMEOUT_MS } from "./objective.ts";
import { SCORE_POLL_MS } from "./score.ts";
import type { MineflayerExecutor } from "../executor.ts";

/** The items of `step` the bot does not carry, by their unnamespaced name. Pure, for its unit test. */
export function missingItems(step: WhenStep, carried: readonly string[]): string[] {
  const have = new Set(carried);
  return step.items.filter((i) => !have.has(i.replace(/^minecraft:/, "")));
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
};
