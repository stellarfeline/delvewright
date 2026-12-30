// Scoreboard terms waited for: what a timeline still has to give when a step
// begins, or when it is judged.

import { termText, type GateTerm } from "./death-loop.ts";

/**
 * How many game ticks terms are waited for: a minute, the length of a long
 * scene. The build's trial of a play lets the same things run out.
 */
export const GIVEN_WAIT_TICKS = 1200;

/** How long (ms) passes between one asking and the next. */
const ASK_AGAIN_MS = 250;

/** What the wait reads of the server. */
export interface TermHost {
  askTerm(term: GateTerm): Promise<boolean | undefined>;
  /** The server's game time, read now. */
  gameTick(): Promise<number>;
  /** Game ticks the wait lasts beyond {@link GIVEN_WAIT_TICKS}: a question everybody answers first. */
  readonly beyond?: number;
  /** Let `ms` pass. */
  pause(ms: number): Promise<void>;
}

/**
 * Ask until `ask` says it is done, or {@link GIVEN_WAIT_TICKS} of the server's
 * game time (and what the host states beyond them) have passed since the first asking; the last answer, and how long
 * it took. Asked at least once.
 */
export async function askUntil<T>(
  host: Pick<TermHost, "gameTick" | "pause" | "beyond">,
  ask: () => Promise<T>,
  done: (answer: T) => boolean,
): Promise<{ answer: T; ticks: number }> {
  let answer = await ask();
  if (done(answer)) return { answer, ticks: 0 };
  const t0 = await host.gameTick();
  for (;;) {
    await host.pause(ASK_AGAIN_MS);
    answer = await ask();
    const ticks = (await host.gameTick()) - t0;
    if (done(answer) || ticks > GIVEN_WAIT_TICKS + (host.beyond ?? 0)) return { answer, ticks };
  }
}

/** Every term's answer, asked one after another. */
export async function askAll(host: Pick<TermHost, "askTerm">, terms: readonly GateTerm[]): Promise<(boolean | undefined)[]> {
  const out: (boolean | undefined)[] = [];
  for (const t of terms) out.push(await host.askTerm(t));
  return out;
}

/** Whether every term was answered, and holds. */
export const allHold = (answers: readonly (boolean | undefined)[]): boolean => answers.every((r) => r === true);

/** The terms asked together until every one holds in one reading, or the wait runs out ({@link askUntil}). */
export async function awaitTerms(
  host: TermHost,
  terms: readonly GateTerm[],
): Promise<{ answers: (boolean | undefined)[]; ticks: number }> {
  const { answer, ticks } = await askUntil(host, () => askAll(host, terms), allHold);
  return { answers: answer, ticks };
}

/** The terms that do not hold, in words; empty when all do. */
export function unheld(terms: readonly GateTerm[], answers: readonly (boolean | undefined)[]): string[] {
  return terms.flatMap((t, i) =>
    answers[i] === true ? [] : [`${termText(t)} ${answers[i] === undefined ? "unread" : "does not hold"}`],
  );
}
