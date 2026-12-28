// MineflayerExecutor: the fights of a `when` step (`../fights.ts`), made with
// what a `kill` step uses — the wave's own census and blow, the bodies the step
// may strike told apart by tag, and the way back from a death.

import type { PerformStep, StepFight, Vec3Tuple } from "../critical-path.ts";
import { stepObjective } from "../critical-path.ts";
import { runFights } from "../fights.ts";
import type { MineflayerExecutor } from "../executor.ts";
import { SceneSettledError } from "./walk.ts";
import { SCORE_POLL_MS } from "./score.ts";

/** The executor's methods this file holds; `executor.ts` installs them on its prototype. */
export const methods = {
  /**
   * Strike what `step`'s condition asks to fall until `met` holds; why the wait
   * was given up, otherwise. The bot stays where the step waits, and returns
   * there after a death: a campaign may send its next group only to a party
   * that is near.
   */
  async fightWhile(
    this: MineflayerExecutor,
    step: PerformStep,
    label: string,
    met: () => boolean,
  ): Promise<string | undefined> {
    const at = this.requireBot().entity.position;
    const post: Vec3Tuple = [Math.floor(at.x), Math.floor(at.y + 0.01), Math.floor(at.z)];
    const objective = stepObjective(step);
    const blows = new Map<string, number>();
    try {
      return await runFights(
        {
          met,
          askTerm: (t) => this.askTerm(t),
          standing: async (f) => {
            // A wave the combat plan also reads is read before its first body falls.
            const enc = this.encounterFor(f.wave);
            const count = await this.census({ wave: f.wave, census: { census: f.census } });
            if (enc !== undefined && (count?.summary.present ?? 0) > 0) await this.musterUnlessRead(enc);
            return count?.summary.present;
          },
          strike: async (f: StepFight, standing) => {
            await this.strikeBody(label, f.strike, standing);
            blows.set(f.wave, (blows.get(f.wave) ?? 0) + 1);
          },
          due: (fights) => {
            this.fightTags = fights.map((f) => f.tag);
          },
          dead: () => this.death !== undefined,
          comeBack: async () => {
            await this.respawnAndRearm();
            try {
              await this.walkTo(
                post,
                2,
                `${label} — back to where the step waits`,
                false,
                objective === undefined ? undefined : { objective, transport: step.transport },
                undefined,
                null,
              );
            } catch (e) {
              if (!(e instanceof SceneSettledError)) throw e;
            }
          },
          pause: async (ms) => {
            await this.waitFor(met, ms, SCORE_POLL_MS);
          },
          now: () => performance.now(),
          log: (line) => process.stderr.write(`${line}\n`),
        },
        step.fights ?? [],
      );
    } finally {
      for (const [wave, n] of blows) {
        this.stagedRemovals.push({
          kind: wave,
          why: `${label}: ${n} attributed blow(s) while the step waited, so the run can read what the falls drive`,
          performed: true,
        });
      }
    }
  },
};
