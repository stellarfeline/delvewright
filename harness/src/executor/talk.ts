// MineflayerExecutor: a talk-to step.

import type { ChooseStep, TalkToStep, Vec3Tuple } from "../critical-path.ts";
import { termText } from "../death-loop.ts";
import { answerThrough, type ShownDialog } from "../dialog.ts";
import { delay } from "./connection.ts";
import { EFFECT_SETTLE_MS } from "./objective.ts";
import { writeUseBody } from "./perform.ts";
import type { MineflayerExecutor } from "../executor.ts";

/** The walk-goal radius of each interaction step — and therefore the set of
 * standing cells the crosshair sweep is entitled to try. One constant per step so
 * the goal the bot walks to and the stances it is judged over can never drift. */
const TALK_RANGE = 3;

/** How long after a click, or a press, the dialog it opens may take to arrive:
 * the opener runs as an advancement reward or a trigger handler, a tick or two
 * after the packet lands, and the show is one more round trip. */
const DIALOG_SHOWN_MS = 5_000;

/** The executor's methods this file holds; `executor.ts` installs them on its prototype. */
export const methods = {
  /**
   * Answer an NPC as a player does: right-click its body, read the dialog the
   * server shows, and press each of `presses` only when the dialog on screen
   * offers it — every hop of `via`, then the step's own command. A press is the
   * button's own `run_command`, sent as the chat command it is. A choice the
   * dialog does not offer fails the step, naming the dialog and what it offered;
   * nothing is pressed after it, and nothing is retried.
   */
  async answerNpc(
    this: MineflayerExecutor,
    pos: Vec3Tuple,
    label: string,
    presses: readonly string[],
  ): Promise<void> {
    const bot = this.requireBot();
    const acquired = await this.requireCrosshair(pos, label, TALK_RANGE);
    const body = acquired ? bot.entities[acquired.target.id] : undefined;
    if (!acquired || !body) {
      throw new Error(
        `${label}: no \`interaction\` body tracked at [${pos.join(", ")}] — there is nothing ` +
          `for a player to right-click, so no dialog can open`,
      );
    }
    const here = bot.entity.position;
    await bot.lookAt(
      here.offset(acquired.aim.x - here.x, acquired.aim.y - here.y, acquired.aim.z - here.z),
      true,
    );
    let seen = this.shownDialogs.length;
    // The performer's `use_entity` writer, with the sneak it holds (spec-0150 §2).
    writeUseBody(bot as never, body.id, this.performerState().sneaking);
    const next = async (): Promise<ShownDialog | undefined> => {
      const until = Date.now() + DIALOG_SHOWN_MS;
      while (this.shownDialogs.length <= seen && Date.now() < until) await delay(50);
      if (this.shownDialogs.length <= seen) return undefined;
      const shown = this.shownDialogs[this.shownDialogs.length - 1];
      seen = this.shownDialogs.length;
      return shown;
    };
    const refused = await answerThrough(presses, next, async (i) => {
      this.chatTrigger(presses[i]!);
    });
    if (refused !== undefined) throw new Error(`${label}: ${refused}`);
    process.stderr.write(
      `[talk] ${label}: ${presses.length} press(es), each offered by the dialog on screen\n`,
    );
  },

  async talkTo(this: MineflayerExecutor, step: TalkToStep): Promise<void> {
    // Walk to the NPC, right-click it, and answer the dialog it opens with the
    // button the step names (`answerNpc`). `chatTrigger` records the server's
    // answer to each press so a step that then times out can name which side
    // swallowed it.
    if (this.aboard === undefined) {
      await this.walkTo(step.pos, TALK_RANGE, `npc ${step.npc}`, step.sneak, {
        objective: step.objective,
        transport: step.transport,
      });
      await this.atStance();
    } else {
      // spec-0135 §5: spoken to from the seat the ride before it stayed in.
      process.stderr.write(`[seat] talk-to ${step.npc}: from ${this.aboard.vehicle}'s seat\n`);
    }
    // The click is a player's: the crosshair ray must meet this NPC's own hitbox
    // first (a second body on its cell is fatal to the player — owner island QA,
    // terminal finding), and the dialog it opens must offer every press.
    await this.answerNpc(step.pos, `talk-to ${step.npc}`, [...(step.via ?? []), step.command]);
    // A dialogue that OPENED proves nothing: the option must actually complete the
    // objective this step stands for. Wait for that objective's own marker.
    await this.requireObjective(step.objective, `talk-to ${step.npc}`);
    await delay(EFFECT_SETTLE_MS);
  },

  /**
   * Format 10: a story world's choice — an option that completes no objective.
   * Walked to, clicked and answered exactly as a talk-to is; it passes when every
   * flag the option sets is held on the server, asked as a mock's terms are.
   */
  async choose(this: MineflayerExecutor, step: ChooseStep): Promise<void> {
    const label = `choose ${step.command} of ${step.npc}`;
    if (this.aboard === undefined) {
      await this.walkTo(step.pos, TALK_RANGE, `npc ${step.npc}`, step.sneak);
      await this.atStance();
    } else {
      process.stderr.write(`[seat] ${label}: from ${this.aboard.vehicle}'s seat\n`);
    }
    await this.answerNpc(step.pos, label, [...(step.via ?? []), step.command]);
    await delay(EFFECT_SETTLE_MS);
    const unheld: string[] = [];
    for (const t of step.sets) {
      const held = await this.askTerm(t);
      if (held !== true) unheld.push(`${termText(t)} ${held === undefined ? "unread" : "does not hold"}`);
    }
    if (unheld.length > 0) {
      throw new Error(`${label}: the option was taken and its flags are not set — ${unheld.join("; ")}`);
    }
    process.stderr.write(`[choose] ${label}: ${step.sets.length} flag(s) set\n`);
  },
};
