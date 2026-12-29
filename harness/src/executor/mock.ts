// MineflayerExecutor: a mock step: an act no step kind drives, run as its engine function.

import type { MockStep } from "../critical-path.ts";
import { mockCommand, runMock } from "../mock.ts";
import { delay } from "./connection.ts";
import { EFFECT_SETTLE_MS } from "./objective.ts";
import type { MineflayerExecutor } from "../executor.ts";

/** The executor's methods this file holds; `executor.ts` installs them on its prototype. */
export const methods = {
  /**
   * spec-0108 §6.5: run the act's own bundle function as the player who would
   * perform it, between its `before` and its `after` terms ({@link runMock}).
   * The step is printed and recorded as `mocked` either way, so a mocked act
   * never reads as a driven one.
   */
  async mock(this: MineflayerExecutor, step: MockStep): Promise<void> {
    process.stderr.write(
      `[mock] ${step.act} (${step.kind}): no step kind drives it — running ${mockCommand(step)}\n`,
    );
    const result = await runMock(
      {
        ...this.termHost(`mock ${step.act}`),
        bracketed: (commands) => this.bracketed(commands),
        serial: () => ++this.gateAsks,
      },
      step,
    );
    this.mockResults.push(result);
    process.stderr.write(
      `[mock] ${step.act}: ${result.passed ? "performed" : "FAILED"} — ${result.detail}\n`,
    );
    if (!result.passed) {
      throw new Error(`mock ${step.act} (${step.function}): ${result.detail}`);
    }
    await delay(EFFECT_SETTLE_MS);
  },
};
