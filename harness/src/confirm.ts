// A question asked before an act takes hold (spec-0156), answered as a player
// answers it: the server writes a line with two answers a click runs, and the
// bot runs the one the critical path's story says.
//
// The words are the campaign's and are never read. What is read is the command
// each answer runs, so a question nobody is asked is never answered, and one the
// path does not know is a failure and not a guess.

import { nbtPlain } from "./heard.ts";

/** One act that asks first: its answers, and what this path's story says to it. */
export interface ConfirmRow {
  /** The `confirm/<kebab>` it asks. */
  readonly id: string;
  /** The act: an objective, a trigger, an option or an offer. */
  readonly act: string;
  /** The command a click on yes runs. */
  readonly yes: string;
  /** The command a click on no runs. */
  readonly no: string;
  /** What the path's story says: `no` to an act it never carries out. */
  readonly says: "yes" | "no";
  /** The steps of the path that make the act. */
  readonly steps: readonly number[];
  /** How long the question stands before it closes unanswered, in game ticks. */
  readonly ticks: number;
}

/**
 * How many game ticks longer step `index` may take because what it does asks
 * first: the question is everybody's, one of them may be down or waiting to
 * come back, and it stands no longer than its own clock.
 */
export function askedTicks(rows: readonly ConfirmRow[], index: number): number {
  return rows.reduce((n, r) => (r.steps.includes(index) ? n + r.ticks : n), 0);
}

/** A game tick at the server's rate, in milliseconds. */
export const TICK_MS = 50;

/** One leading `/` is the same command. */
function bare(command: string): string {
  return command.replace(/^\//, "");
}

/** Every command a click on this text component runs, in the order it reads. */
export function clickCommands(component: unknown): string[] {
  const out: string[] = [];
  const walk = (c: unknown): void => {
    if (Array.isArray(c)) {
      for (const x of c) walk(x);
      return;
    }
    if (typeof c !== "object" || c === null) return;
    const o = c as Record<string, unknown>;
    const click = o["click_event"] as { action?: unknown; command?: unknown } | undefined;
    if (click !== undefined && /^(minecraft:)?run_command$/.test(String(click.action)) && typeof click.command === "string") {
      out.push(click.command);
    }
    walk(o["extra"]);
    walk(o["with"]);
  };
  walk(component);
  return out;
}

/** The row whose two answers this line offers, or `undefined`. */
export function askedBy(rows: readonly ConfirmRow[], component: unknown): ConfirmRow | undefined {
  const offered = new Set(clickCommands(component).map(bare));
  return rows.find((r) => offered.has(bare(r.yes)) && offered.has(bare(r.no)));
}

/** What one bot was asked and said, in order. */
export interface Answered {
  readonly row: ConfirmRow;
  readonly said: "yes" | "no";
}

/** What a play states it answers, taken in order before the path's own row (spec-0156). */
export interface Stated {
  readonly confirm: string;
  readonly says: "yes" | "no";
}

/** The narrow slice of a mineflayer bot the answering reads and writes. */
export interface AskedBot {
  readonly _client?: { on?: (event: string, listener: (packet: unknown) => void) => unknown };
  chat(line: string): void;
}

/**
 * Have `bot` answer every question it is asked: by the next answer `stated`
 * holds for its confirmation, which is taken off the list, else by its row.
 * Returns the live list of what it answered.
 */
export function answerQuestions(
  bot: AskedBot,
  rows: readonly ConfirmRow[],
  log: (line: string) => void,
  stated: Stated[] = [],
): readonly Answered[] {
  const answered: Answered[] = [];
  if (rows.length === 0) return answered;
  bot._client?.on?.("system_chat", (packet) => {
    const p = packet as { content?: unknown; isActionBar?: unknown } | undefined;
    if (p?.content === undefined || p.isActionBar === true) return;
    const row = askedBy(rows, nbtPlain(p.content));
    if (row === undefined) return;
    const k = stated.findIndex((s) => s.confirm === row.id);
    const said = k < 0 ? row.says : stated.splice(k, 1)[0]!.says;
    log(`asked ${row.id} for ${row.act}: says ${said}`);
    bot.chat(said === "yes" ? row.yes : row.no);
    answered.push({ row, said });
  });
  return answered;
}

/**
 * Why step `index` may not pass, or `undefined`: a step that makes an act which
 * asks first passes only if the bot was asked for it, once for each such step
 * so far.
 */
export function unasked(
  rows: readonly ConfirmRow[],
  answered: readonly Answered[],
  index: number,
): string | undefined {
  for (const row of rows) {
    if (!row.steps.includes(index)) continue;
    const owed = row.steps.filter((s) => s <= index).length;
    const got = answered.filter((a) => a.row === row && a.said === "yes").length;
    if (got < owed) {
      return (
        `${row.act} asks ${row.id} before it takes hold, and it took hold with ${got} of ${owed} ` +
        `question(s) asked of this player — the act was not confirmed`
      );
    }
  }
  return undefined;
}
