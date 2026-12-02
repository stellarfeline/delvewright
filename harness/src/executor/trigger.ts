// MineflayerExecutor: the `/trigger` echo a dialog step reads. A trigger the
// path fires is a `perform` step (spec-0150 §5), made by the performer.

import type { MineflayerExecutor } from "../executor.ts";

/**
 * A `/trigger …` a step sent, and every chat line the server answered it with.
 * The bot is opped, so vanilla's command feedback — the success
 * `Triggered [obj] (set value to n)` and every refusal — arrives on the same chat
 * stream the completion markers do; capturing it is what lets a timed-out step say
 * whether its trigger reached the delve at all.
 */
export interface TriggerEcho {
  readonly command: string;
  /** The scoreboard objective the command names, e.g. `dw.dlg_eurylochus`. */
  readonly objective: string;
  /** Server answers observed since the command was sent, in order. */
  readonly lines: string[];
}

/**
 * What the server said about a step's `/trigger`, as a clause appended to that
 * step's objective-timeout message. Diagnostics only — it decides nothing and
 * relaxes nothing; a step that times out still fails.
 *
 * Why it exists (and round 13's `requires_item` defect before it): a
 * swallowed trigger and an undelivered one produce the identical bare 30s timeout,
 * and telling them apart cost a full round of misattributed red runs each time. The
 * server answers every `/trigger` — `Triggered [obj] (set value to n)` on success, a
 * refusal otherwise — and the bot, opped, receives that answer on the same chat
 * stream the completion markers arrive on. So the harness repeats it back:
 *   - answered ⇒ the delve's own guard consumed the trigger without completing the
 *     objective. The classic cause is a REUSED world: a scoreboard that already
 *     carries the objective makes its `unless score … matches 1` guard a no-op, so
 *     nothing completes and nothing is broadcast (island round 13, and again here);
 *   - unanswered ⇒ the command never reached the delve at all, which is the
 *     harness's own problem, not the campaign's.
 *
 * The unanswered reading assumes the delve leaves `sendCommandFeedback` alone, which
 * every compiled delve does — `setup.mcfunction`'s gamerule block never touches it.
 * A campaign that suppressed feedback would silence the answer and read as
 * unanswered; if that ever becomes possible, this must be told, not left to infer.
 */
export function swallowedTriggerVerdict(echo: TriggerEcho | undefined): string {
  if (!echo) return "";
  if (echo.lines.length === 0) {
    return (
      `; the server never answered \`${echo.command}\` — the trigger did not reach the ` +
      `delve (refused or undelivered), so this is a harness/infrastructure failure, ` +
      `not a content one`
    );
  }
  return (
    `; the server ANSWERED \`${echo.command}\` with ${echo.lines.map((l) => `"${l}"`).join(", ")} ` +
    `— the trigger reached the delve and its own guard consumed it without completing ` +
    `the objective. The usual cause is a re-used world whose scoreboard already ` +
    `carries this objective (its \`unless score … matches 1\` guard then completes ` +
    `nothing): tear the stack down with \`validation/fresh-volumes.sh --project ` +
    `<compose-project>\` and re-run on a proven-clean world`
  );
}

/**
 * The scoreboard objective a `/trigger <objective> …` command names, or `undefined`
 * for anything that is not a trigger command.
 */
export function triggerObjective(command: string): string | undefined {
  return /^\/trigger\s+(\S+)/.exec(command.trim())?.[1];
}

/**
 * Whether a chat line is the server ANSWERING a `/trigger <objective>`. Two shapes,
 * because vanilla's success and failure messages are worded independently:
 *   - success names the objective (its display name defaults to its id):
 *     `Triggered [dw.dlg_eurylochus] (set value to 4)`;
 *   - the refusals do not name it, but all of them say "trigger":
 *     `You can't trigger this objective yet`, `This objective is not a trigger`.
 * Only ever consulted inside the window between the harness sending a trigger and
 * that step finishing, where the only such traffic is the answer to our own command.
 */
export function answersTrigger(message: string, objective: string): boolean {
  return message.includes(objective) || /trigger/i.test(message);
}

/** The executor's methods this file holds; `executor.ts` installs them on its prototype. */
export const methods = {
  /**
   * Send a step's `/trigger …` command and start listening for the server's own
   * answer to it (see {@link TriggerEcho}). Every trigger-driven step goes through
   * here, so a step that times out can always say whether its trigger REACHED the
   * delve — the one fact that separates a content/state failure from a harness one.
   */
  chatTrigger(this: MineflayerExecutor, command: string): void {
    this.armTrigger(command);
    this.requireBot().chat(command);
  },

  /**
   * Start listening for the server's answer to `command` without sending it — for
   * a step whose chat is issued by a helper.
   */
  armTrigger(this: MineflayerExecutor, command: string): void {
    const objective = triggerObjective(command);
    this.trigger = objective === undefined ? undefined : { command, objective, lines: [] };
  },
};
