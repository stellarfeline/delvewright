// MineflayerExecutor: a wipe step: every bot of the run falls and comes back.

import type { WipeStep } from "../critical-path.ts";
import { performWipe, watchBody, type WatchedBot, type WipeBody } from "../wipe.ts";
import { delay } from "./connection.ts";
import type { MineflayerExecutor } from "../executor.ts";

/** The executor's methods this file holds; `executor.ts` installs them on its prototype. */
export const methods = {
  /**
   * Spec-0153 §2.5: kill the walker and every member present, let each respawn,
   * and pass on the trigger's marker with each bot on the seat ({@link performWipe}).
   *
   * The deaths are the step's own: the latch a death leaves is cleared here, as
   * the respawn recovery clears any other's. A death after the return is no part
   * of it and fails the step like any step's.
   */
  async wipe(this: MineflayerExecutor, step: WipeStep): Promise<void> {
    const bot = this.requireBot();
    if (this.campaignId === undefined) throw new Error("a wipe is read off the campaign's own markers, and no campaign is set");
    // A body that falls is aboard nothing.
    this.leaveSeat();
    const seq = this.deathSeq;
    const walker = watchBody(
      bot.username,
      bot as unknown as WatchedBot,
      this.campaignId,
      step.trigger,
      this.respawnLatch,
    );
    // The recovery runs beside the wait for the marker, so the latch is clear and
    // the kit back on by the time the party's own beat is judged.
    let recovered: Promise<unknown> = Promise.resolve();
    const body: WipeBody = {
      ...walker,
      getUp: () => {
        walker.getUp();
        recovered = this.respawnAndRearm();
        // Awaited below; a rejection meanwhile must not be nobody's.
        recovered.catch(() => {});
      },
    };
    const bodies = [body, ...(this.partyBodies?.(step.trigger) ?? [])];
    process.stderr.write(`[wipe] ${step.trigger}: ${bodies.map((b) => b.name).join(", ")} fall(s)\n`);
    await performWipe(step, bodies, {
      ask: (commands) => this.bracketed(commands),
      sleep: delay,
      now: Date.now,
      log: (line) => process.stderr.write(line),
    });
    await recovered;
    if (this.deathSeq !== seq + 1) {
      throw this.lastDeath ?? new Error(`wipe ${step.trigger}: ${this.deathSeq - seq} deaths of the walker`);
    }
  },
};
