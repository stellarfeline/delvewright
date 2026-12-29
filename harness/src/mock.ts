// spec-0108 §6.5: an act the bot cannot drive, performed by the engine's own
// function for its bundle.

import type { MockStep } from "./critical-path.ts";
import { termText } from "./death-loop.ts";
import { isRejection } from "./rejection.ts";
import { allHold, askAll, askUntil, awaitTerms, unheld, type TermHost } from "./terms.ts";

/** What one mock step did, for the run log and the run report. */
export interface MockResult {
  readonly act: string;
  readonly kind: string;
  readonly function: string;
  readonly passed: boolean;
  /** Why it failed, or what it asserted. */
  readonly detail: string;
}

/**
 * The command a mock sends: the act's own function, run with the bot as `@s`
 * and at its position — the context `execute as @a[…] run function …` gives the
 * bundle when a player performs the act.
 */
export function mockCommand(step: MockStep): string {
  return `/execute as @s at @s run function ${step.function}`;
}

/** Where a mock parks whether its function ran (harness-owned). */
const RAN_STORAGE = "dw_harness:mock";

/** The bracket of one making of the act: its function, and whether the function ran or turned the act away. */
export function mockCommands(step: MockStep, serial: number): string[] {
  return [
    `/data modify storage ${RAN_STORAGE} ran set value 1`,
    `/execute as @s at @s store success storage ${RAN_STORAGE} ran int 1 run function ${step.function}`,
    `/tellraw @s ${JSON.stringify([`[dw:mock ${serial} `, { nbt: "ran", storage: RAN_STORAGE }, "]"])}`,
  ];
}

/**
 * Whether the act's function ran: `false` when it answered `return fail`, which
 * is how an act whose gate is shut turns a player away with nothing done; a
 * function that returns nothing ran. `undefined` when the server never said.
 */
export function parseRan(serial: number, lines: readonly string[]): boolean | undefined {
  for (const line of lines) {
    const m = /\[dw:mock (\d+) (\d+)\]/.exec(line);
    if (m && Number(m[1]) === serial) return m[2] !== "0";
  }
  return undefined;
}

/** What a mock reads of the server and the run. */
export interface MockHost extends TermHost {
  bracketed(commands: readonly string[]): Promise<{ readonly answered: boolean; readonly lines: readonly string[] }>;
  serial(): number;
}

/** One asking of the act's front: its `before` terms, and the act when they hold. */
interface Attempt {
  readonly before: readonly (boolean | undefined)[];
  /** Why the making itself failed; the mock ends there. */
  readonly refused?: string;
  readonly ran: boolean;
}

/**
 * **Perform one act by mock**: once every `before` term holds, run the act's
 * function; then every `after` term must come to hold.
 *
 * A timeline an earlier step started may still have the act's gate to open, and
 * the act's own bundle may give its flags at the end of a scene, so both sides
 * are waited for by the one wait (`terms.ts`). The gate is the function's own:
 * a shut one answers `return fail` and does nothing, as it does to a player,
 * and the act is made again. An act that ran is made once.
 */
export async function runMock(host: MockHost, step: MockStep): Promise<MockResult> {
  const base = { act: step.act, kind: step.kind, function: step.function };
  const fail = (detail: string): MockResult => ({ ...base, passed: false, detail });
  const command = mockCommand(step);
  const front = await askUntil<Attempt>(
    host,
    async () => {
      const before = await askAll(host, step.before);
      if (!allHold(before)) return { before, ran: false };
      const serial = host.serial();
      const reply = await host.bracketed(mockCommands(step, serial));
      if (!reply.answered) {
        return { before, ran: false, refused: `the server never closed the reply to \`${command}\` — it was not observed` };
      }
      const refusal = reply.lines.find((l) => isRejection(l));
      if (refusal !== undefined) return { before, ran: false, refused: `the server refused \`${command}\`: ${refusal}` };
      const ran = parseRan(serial, reply.lines);
      if (ran === undefined) return { before, ran: false, refused: `the server never said whether \`${command}\` ran` };
      return { before, ran };
    },
    (a) => a.ran || a.refused !== undefined,
  );
  const { before, refused, ran } = front.answer;
  if (refused !== undefined) return fail(refused);
  if (!ran) {
    const pre = unheld(step.before, before);
    return fail(
      `before the act: ${pre.length > 0 ? pre.join("; ") : `its own gate stayed shut (\`${step.function}\` answered \`return fail\`)`}, ` +
        `after ${front.ticks} game tick(s) of waiting`,
    );
  }
  const after = await awaitTerms(host, step.after);
  const post = unheld(step.after, after.answers);
  if (post.length > 0) return fail(`after the act: ${post.join("; ")}, after ${after.ticks} game tick(s) of waiting`);
  return {
    ...base,
    passed: true,
    detail:
      `${step.after.length} term(s) changed: ${step.after.map(termText).join("; ")}` +
      (front.ticks > 0 ? `; its gate opened after ${front.ticks} game tick(s)` : "") +
      (after.ticks > 0 ? `; what it gives was there after ${after.ticks} game tick(s)` : ""),
  };
}
