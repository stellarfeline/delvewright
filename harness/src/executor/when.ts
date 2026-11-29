// MineflayerExecutor: a when step: a condition waited on (spec-0145 §5.2).

import type { WhenStep } from "../critical-path.ts";
import { presentItem } from "../held-item.ts";
import type { Item } from "prismarine-item";
import { delay } from "./connection.ts";
import { EFFECT_SETTLE_MS } from "./objective.ts";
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
    const label = `when ${step.objective}`;
    if (step.stand !== undefined && this.aboard === undefined) {
      await this.walkTo(step.stand, 0, `${label} — to its stand cell`, step.sneak, {
        objective: step.objective,
        transport: step.transport,
      });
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
    await this.requireObjective(step.objective, label);
    await delay(EFFECT_SETTLE_MS);
  },
};
