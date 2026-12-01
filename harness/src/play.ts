// spec-0147 §9: a play the party is granted whole — the pure half: the commands,
// the verdict and the record. No executor performs a play's steps before the bot
// does; the harness applies the result by command, as a fight's is applied today,
// and says so in the run report: granted, never performed.

import type { MockStep, PlayStack, PlayStep } from "./critical-path.ts";
import { termText, type GateTerm } from "./death-loop.ts";
import { mockCommand, mockVerdict } from "./mock.ts";

/** What one play did in a run, for the run log and the run report. */
export interface PlayResult {
  readonly play: string;
  /** The premise's hash, as the exported step states it. */
  readonly premise: string;
  /** What the play is for: the objective or trigger the next `when` step waits on. */
  readonly for: string;
  /** Always `true` in this format: no executor performs a play's steps. */
  readonly granted: true;
  /** Always `false` in this format. */
  readonly performed: false;
  /** The steps of the play, and how many of them the build marks granted. */
  readonly steps: number;
  readonly grantedSteps: number;
  /** Stacks handed by command, `item` x `count`, and the keys of those stacks the command could not carry. */
  readonly handed: readonly string[];
  readonly bare: readonly string[];
  readonly passed: boolean;
  /** What was asserted, or why it failed. */
  readonly detail: string;
}

/** The command that moves the party to where the play goes on from: the cell's centre, feet on its floor. */
export function playMoveCommand(step: PlayStep): string {
  const [x, y, z] = step.transport;
  return `/tp @s ${x + 0.5} ${y} ${z + 0.5}`;
}

/** The command that hands one yielded stack: its item and count, the two things a stack's give line carries here. */
export function playGiveCommand(stack: PlayStack): string {
  return `/give @s ${stack.item} ${stack.count}`;
}

/** Every stack the play's steps yield, in step order. */
export function playYields(step: PlayStep): PlayStack[] {
  return step.steps.flatMap((s) => (s.yields === undefined ? [] : [s.yields]));
}

/**
 * The play's completion as the engine's own function, expressed as the mock
 * step that runs an act's function between its `before` and `after` terms —
 * one implementation of "run the function the game would have run, and assert
 * what it changed" for both (`mock.ts`).
 */
export function playGrantStep(step: PlayStep): MockStep {
  return {
    action: "mock",
    act: step.play,
    kind: "play",
    function: step.grant.function,
    before: step.grant.before,
    after: step.grant.after,
  };
}

/** The command the grant sends: the function, run as the bot at the bot. */
export function playGrantCommand(step: PlayStep): string {
  return mockCommand(playGrantStep(step));
}

/**
 * The verdict on one play, in the order the play is granted: every `given` term
 * held (the build proved it holds here; a server that disagrees fails the
 * step), the move and each hand-over were not refused, then the function's own
 * verdict between the `before` and `after` terms.
 */
export function playVerdict(
  step: PlayStep,
  given: readonly (boolean | undefined)[],
  refusals: readonly string[],
  before: readonly (boolean | undefined)[],
  reply: { readonly answered: boolean; readonly lines: readonly string[] },
  after: readonly (boolean | undefined)[],
): PlayResult {
  const yields = playYields(step);
  const base = {
    play: step.play,
    premise: step.premise,
    for: "objective" in step.for ? step.for.objective : step.for.trigger,
    granted: true as const,
    performed: false as const,
    steps: step.steps.length,
    grantedSteps: step.steps.filter((s) => s.granted).length,
    handed: yields.map((y) => `${y.item} x${y.count}`),
    bare: yields.flatMap((y) => (y.beyond.length === 0 ? [] : [`${y.item}: ${y.beyond.join(", ")}`])),
  };
  const unheld = step.given.flatMap((t: GateTerm, i) =>
    given[i] === true ? [] : [`${termText(t)} ${given[i] === undefined ? "unread" : "does not hold"}`],
  );
  if (unheld.length > 0) {
    return { ...base, passed: false, detail: `given, in front of the play: ${unheld.join("; ")}` };
  }
  if (refusals.length > 0) {
    return { ...base, passed: false, detail: `the server refused ${refusals.join("; ")}` };
  }
  const verdict = mockVerdict(playGrantStep(step), before, reply, after);
  return { ...base, passed: verdict.passed, detail: verdict.detail };
}

/**
 * What a `when` step on a trigger counts its fresh arrivals from, once a grant
 * has already broadcast the trigger's marker (spec-0147 §9): the arrivals the
 * grant caused are not owed again, so the baseline sits that many below the
 * count. Pure, for its unit test.
 */
export function arrivalsBaseline(arrivals: number, grantedBefore: number): number {
  return Math.max(0, arrivals - grantedBefore);
}
