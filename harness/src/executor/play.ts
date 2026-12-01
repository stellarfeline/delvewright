// MineflayerExecutor: a play step: a play granted whole (spec-0147 §9).

import type { PlayStep } from "../critical-path.ts";
import {
  playGiveCommand,
  playGrantCommand,
  playMoveCommand,
  playVerdict,
  playYields,
} from "../play.ts";
import { delay } from "./connection.ts";
import { EFFECT_SETTLE_MS } from "./objective.ts";
import type { MineflayerExecutor } from "../executor.ts";

/** The executor's methods this file holds; `executor.ts` installs them on its prototype. */
export const methods = {
  /**
   * Grant a play whole. No executor performs a play's steps before the bot does,
   * so this applies the result by command and says so: ask every `given` term
   * (the build proved each holds here, and a server that disagrees fails the
   * step), move to `transport`, hand each step's `yields`, then run the engine's
   * own function for what the play is for between its `before` and `after`
   * terms. The play is recorded as granted — never performed, and never a proof
   * of its premise — whether it passed or not. The bot moves, hands, asks and
   * waits; the game logic is the engine's function.
   */
  async play(this: MineflayerExecutor, step: PlayStep): Promise<void> {
    const waited = "objective" in step.for ? step.for.objective : step.for.trigger;
    process.stderr.write(
      `[play] ${step.play} (premise ${step.premise.slice(0, 12)}…, for ${waited}): ` +
        `${step.steps.length} step(s), ${step.steps.filter((s) => s.granted).length} marked granted — ` +
        "no executor performs a play's steps: granted whole, never performed\n",
    );
    const given: (boolean | undefined)[] = [];
    for (const t of step.given) given.push(await this.askTerm(t));
    const refusals: string[] = [];
    const settled = given.every((g) => g === true);
    let before: (boolean | undefined)[] = [];
    let reply: { answered: boolean; lines: readonly string[] } = { answered: false, lines: [] };
    let after: (boolean | undefined)[] = [];
    let arrived = 0;
    if (settled) {
      const moved = await this.refusalOf(playMoveCommand(step));
      if (moved !== undefined) refusals.push(`the move to ${JSON.stringify(step.transport)}: ${moved}`);
      for (const stack of playYields(step)) {
        const command = playGiveCommand(stack);
        const refused = await this.refusalOf(command);
        if (refused !== undefined) refusals.push(`\`${command}\`: ${refused}`);
      }
      if (refusals.length === 0) {
        for (const t of step.grant.before) before.push(await this.askTerm(t));
        const trigger = "trigger" in step.for ? step.for.trigger : undefined;
        const arrivalsBefore = trigger === undefined ? 0 : (this.markerArrivals.get(trigger) ?? 0);
        reply = await this.bracketed([playGrantCommand(step)]);
        await delay(EFFECT_SETTLE_MS);
        for (const t of step.grant.after) after.push(await this.askTerm(t));
        if (trigger !== undefined) {
          arrived = (this.markerArrivals.get(trigger) ?? 0) - arrivalsBefore;
          // The marker the grant broadcast is the one the `when` step after this
          // waits for: it is not owed a second time.
          this.grantedArrivals.set(trigger, (this.grantedArrivals.get(trigger) ?? 0) + arrived);
        }
      } else {
        before = [];
        after = [];
      }
    }
    const result = playVerdict(step, given, refusals, before, reply, after);
    this.playResults.push(result);
    process.stderr.write(
      `[play] ${step.play}: ${result.passed ? "granted" : "FAILED"} (not performed) — ${result.detail}` +
        `${result.bare.length > 0 ? `; stacks handed bare: ${result.bare.join("; ")}` : ""}\n`,
    );
    if (!result.passed) {
      throw new Error(`play ${step.play} (${step.grant.function}): ${result.detail}`);
    }
  },
};
