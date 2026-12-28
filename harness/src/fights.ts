// The fights of a `when` step (format 25): the waves its condition asks to
// fall, struck while the step waits.
//
// The loop decides one thing: whether a body of a wave may be struck now. A row
// is due while no term of `settles` holds and every term of `after` does, each
// asked of the server; a due wave with a body standing takes one blow, the
// `kill` step's own. An empty moment ends nothing — the next group is waited for
// — and nothing here writes what the condition reads: the campaign's own
// triggers do. What a green step says is that the path goes on once the bodies
// fall, never that the fight can be won.

import type { StepFight } from "./critical-path.ts";
import type { GateTerm } from "./death-loop.ts";
import { BotDeathError } from "./death.ts";

/** What {@link runFights} reads of the server and does through the bot. */
export interface FightHost {
  /** Whether the step's own oracles have passed. */
  met(): boolean;
  /** The server's answer to a term; `undefined` when it gave none. */
  askTerm(term: GateTerm): Promise<boolean | undefined>;
  /** How many of the wave stand, by its tag; `undefined` when the census did not answer. */
  standing(fight: StepFight): Promise<number | undefined>;
  /** The `kill` step's blow: one body of the wave, credited to the bot. */
  strike(fight: StepFight, standing: number): Promise<void>;
  /** The waves whose bodies the step may strike now. */
  due(fights: readonly StepFight[]): void;
  /** Whether the bot lies dead. */
  dead(): boolean;
  /** Respawn, take the kit up again and walk back to where the step waits. */
  comeBack(): Promise<void>;
  /** Let `ms` pass on the server's clock and the wall. */
  pause(ms: number): Promise<void>;
  /** Milliseconds, monotonic. */
  now(): number;
  log(line: string): void;
}

/** How long (ms) the loop rests between two readings. */
export const FIGHT_POLL_MS = 250;

/**
 * How long (ms) nothing may change — no blow struck, no term turned, no body
 * come or gone — before the step is given up as one that waiting no longer
 * moves. Longer than any pause between two groups a campaign can call a fight.
 */
export const FIGHT_QUIET_MS = 180_000;

/** How long (ms) the whole wait may take, for a wave that never stops coming. */
export const FIGHT_LIMIT_MS = 1_800_000;

/** A term as a failure names it. */
export function termSays(t: GateTerm): string {
  return `\`${t.objective}\` of ${t.holder} ${t.negate ? "not " : ""}in ${t.min ?? "…"}..${t.max ?? "…"}`;
}

const key = (t: GateTerm): string => JSON.stringify([t.objective, t.holder, t.min, t.max, t.negate]);

/**
 * **Fight until the step's oracles pass** — `undefined` then, or why the wait
 * was given up: every wave still asked for, what stands of it, and the term
 * the blow is held behind.
 */
export async function runFights(host: FightHost, fights: readonly StepFight[]): Promise<string | undefined> {
  const terms = new Map<string, GateTerm>();
  for (const f of fights) for (const t of [...f.settles, ...f.after]) terms.set(key(t), t);
  const blows = new Map<string, number>();
  const start = host.now();
  let moved = start;
  let last = "";
  let deaths = 0;
  let open: string[] = [];
  try {
    for (;;) {
      if (host.met()) return undefined;
      const over =
        host.now() - start > FIGHT_LIMIT_MS
          ? `the step waited ${Math.round((host.now() - start) / 1000)}s`
          : host.now() - moved > FIGHT_QUIET_MS
            ? `nothing changed for ${Math.round((host.now() - moved) / 1000)}s`
            : undefined;
      if (over !== undefined) {
        const struck = [...blows].map(([w, n]) => `${w} x${n}`).join(", ") || "none";
        return `${over}, after blow(s) on: ${struck}; ${deaths} death(s) of the bot; ${open.join("; ") || "no fight of the step is open, and its marker has not come"}`;
      }
      try {
        if (host.dead()) {
          deaths += 1;
          host.log("[fights] the bot died while the step waited; it comes back and the wait goes on");
          await host.comeBack();
          moved = host.now();
          continue;
        }
        const read = new Map<string, boolean | undefined>();
        await Promise.all([...terms].map(async ([k, t]) => void read.set(k, await host.askTerm(t))));
        const holds = (t: GateTerm): boolean | undefined => read.get(key(t));
        // An unanswered term holds nothing open: no blow is struck on a guess.
        const wanted = fights.filter((f) => f.settles.every((t) => holds(t) === false));
        const due = wanted.filter((f) => f.after.every((t) => holds(t) === true));
        host.due(due);
        const counts = new Map<string, number | undefined>();
        let struckNow = false;
        for (const f of due) {
          if (host.met()) return undefined;
          if (counts.has(f.wave)) continue;
          const n = await host.standing(f);
          counts.set(f.wave, n);
          if (n === undefined || n === 0) continue;
          await host.strike(f, n);
          blows.set(f.wave, (blows.get(f.wave) ?? 0) + 1);
          struckNow = true;
        }
        open = wanted.map((f) => {
          const held = f.after.filter((t) => holds(t) !== true);
          return held.length > 0
            ? `${f.wave} is not struck before ${held.map(termSays).join(" and ")}`
            : `${f.wave} is asked to fall and ${counts.get(f.wave) ?? "an unread number"} of it stand(s)`;
        });
        const seen = JSON.stringify([[...read], [...counts]]);
        if (struckNow || seen !== last) moved = host.now();
        last = seen;
        await host.pause(FIGHT_POLL_MS);
      } catch (e) {
        if (!(e instanceof BotDeathError)) throw e;
        // The next round finds the bot dead and brings it back.
        await host.pause(FIGHT_POLL_MS);
      }
    }
  } finally {
    host.due([]);
    host.log(`[fights] ended after ${Math.round((host.now() - start) / 1000)}s, blow(s) on: ${[...blows].map(([w, n]) => `${w} x${n}`).join(", ") || "none"}; ${deaths} death(s) of the bot`);
  }
}
