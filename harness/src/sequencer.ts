// Step sequencer: enforces the critical-path ordering invariants and drives an
// executor through the steps. The sequencer is transport-agnostic — it talks to a
// StepExecutor interface, so it is fully unit-testable with a fake executor and no
// running server.

import type {
  AssertCompleteStep,
  ChooseStep,
  CollectStep,
  CriticalPath,
  KillStep,
  LoopStep,
  MockStep,
  Oracle,
  PerformStep,
  RestStep,
  SelectClassStep,
  Step,
  TalkToStep,
  WipeStep,
  WitnessStrikeStep,
} from "./critical-path.ts";
import { landingCarrier, pursuersOf, censusOf, stepObjective } from "./critical-path.ts";
import { BotDeathError } from "./death.ts";

/**
 * One method per critical-path action. Implementations perform the actual
 * interaction (mineflayer against a live server, or a fake in tests). A rejected
 * promise means the step failed and aborts the run.
 */
export interface StepExecutor {
  selectClass(step: SelectClassStep): Promise<void>;
  talkTo(step: TalkToStep): Promise<void>;
  /** Take a dialogue option that completes no objective (format 10), passing
   * on the flags it sets. Optional so existing fakes keep compiling; a path
   * carrying a `choose` step against an executor without it is a hard failure,
   * never a silent skip. */
  choose?(step: ChooseStep): Promise<void>;
  kill(step: KillStep): Promise<void>;
  collect(step: CollectStep): Promise<void>;
  /** Rest at a bonfire: click the affordance, then run the button's
   * command. Proves no objective — it performs the loop later steps are proven
   * under. Optional so existing fakes keep compiling; a path carrying a `rest`
   * step against an executor without it is a hard failure, never a silent skip. */
  rest?(step: RestStep): Promise<void>;
  /** Witness an assembly's blow: stand where the path says and see whether
   * health is taken (spec-0082). Proves no objective. Optional so existing
   * fakes keep compiling; a path carrying one against an executor without it is
   * a hard failure, never a silent skip. */
  witnessStrike?(step: WitnessStrikeStep): Promise<void>;
  /** Refuse step `index` when it makes an act that asks everybody present first
   * and this player was never asked (`confirm.ts`). */
  assertAsked?(index: number): void;
  /** Exercise a loop (spec-0086 §6): cross its slab until `times` forced moves
   * of exactly its offset are seen. Proves no objective. Optional so existing
   * fakes keep compiling; a path carrying a `loop` step against an executor
   * without it is a hard failure, never a silent skip. */
  exerciseLoop?(step: LoopStep): Promise<void>;
  /** Perform an act no step kind drives by its engine function (spec-0108 §6.5),
   * asserting the state it changes. Proves no objective. Optional so existing
   * fakes keep compiling; a path carrying a `mock` step against an executor
   * without it is a hard failure, never a silent skip. */
  mock?(step: MockStep): Promise<void>;
  /** Take the whole party down and back (spec-0153 §2), passing on the `wipe`
   * trigger's marker. Proves no objective. Optional so existing fakes keep
   * compiling; a path carrying a `wipe` step against an executor without it is a
   * hard failure, never a silent skip. */
  wipe?(step: WipeStep): Promise<void>;
  /**
   * Perform a `perform` step (spec-0150 §4): a play's step or a verb's, made as
   * the inputs a player's client sends, passed on its oracles. `next` is the
   * step after it: what a ride carries the party to.
   */
  performStep(step: PerformStep, next?: Step): Promise<void>;
  assertComplete(step: AssertCompleteStep): Promise<void>;
  /**
   * Optional (gap 8): after a step whose completion teleports the player to
   * another area (its `transport` marker), wait for the position discontinuity to
   * settle before the next step's pathfinding begins. Navigation plumbing only —
   * no game logic. Executors without cross-area transport (and test fakes) may
   * omit it; the sequencer skips the wait when it is absent.
   */
  awaitTransport?(dest: readonly [number, number, number]): Promise<void>;
  /**
   * Optional (spec-0008 gap-7): after a step marked `cutscene_seconds`, the bot may
   * be forced into spectator and flown for ~n seconds. Pause until control returns
   * (gamemode back to adventure AND position stabilised), bounded. Navigation
   * plumbing only — no assertions about the cutscene itself.
   */
  awaitCutscene?(seconds: number): Promise<void>;
  /**
   * Optional (spec-0008 gap-7, retry path): after a {@link BotDeathError}, ready the
   * bot to resume — wait for respawn and clear the death latch. Called by the
   * sequencer only when `retryOnDeath` is enabled.
   */
  recoverFromDeath?(): Promise<void>;
  /**
   * Optional: put the kit back on after a respawn, WITHOUT moving the
   * bot. Paired with {@link recoverFromDeath}.
   *
   * The sequencer used to re-run `select-class` here, on the premise that a respawn
   * drops class state. It does not — the delve seals `gamerule keep_inventory true`
   * and class state lives in scoreboard values and tags — while the class trigger's
   * `class_apply_<class>` ends in `teleport @s <campaign entry point>`. So the
   * "re-arm" silently teleported the bot to the start of the delve after every
   * death, and whatever the retried step then measured, it was not measuring the
   * respawn the player got.
   */
  rearmAfterRespawn?(): Promise<unknown>;
  /**
   * Optional (spec-0132 §5.2): after a death on a pursued step and the respawn,
   * ready the step to be walked again from where the game put the bot — or
   * throw, naming a death loop, when the step has taken more deaths than its
   * proven route has waypoints.
   */
  resumePursuedStep?(index: number, label: string): void;
  /**
   * Optional (AUDIT-P0): the run is about to execute step `index`. Attribution only
   * — the executor uses it to record which step a completion marker arrived during.
   */
  beginStep?(index: number): void;
  /**
   * Optional: anything the path owes BEFORE this step's own action — a run-back
   * fight (spec-0016 §1) the leg to this step passes. Runs inside the step's
   * retry loop, so a death during it is the step's death.
   */
  beforeStep?(step: Step): Promise<void>;
  /**
   * Optional (spec-0134 §1): perform `act` (the step, as every other is
   * performed) with the bodies its gate counts put in their box by command at
   * the act's stance — once the step's walk has arrived, in the same breath as
   * the act — and the count read back. A step gated on a census against an
   * executor without it is a hard error.
   */
  performCensus?(step: Step, act: () => Promise<void>): Promise<void>;
  /**
   * Optional: anything the run owes at the boundary AFTER step `index` has
   * completed and before the next step begins — the death loop's case of
   * every lethal volume that is live and reachable from here. Outside every
   * step's retry loop: a death it scripts is its own, never a step's. Not
   * called once the campaign's completion is due.
   */
  afterStep?(index: number, step: Step): Promise<void>;
  /**
   * Optional: step `index` has ended, and a later play waits for what it
   * started (`PerformStep.runsOut`): read the game tick. A path that names a
   * step so against an executor without it is a hard error.
   */
  stepEnded?(index: number, step: Step): Promise<void>;
  /**
   * Optional: whether what the play at step `index` is for (`wanted`) came
   * about before the play was made, during a step of this run that is none of
   * `mocks`. Then the play is passed over: the executor says so, takes its legs
   * off the path, and records it as a finding.
   */
  overtaken?(index: number, step: PerformStep, wanted: Oracle, mocks: ReadonlySet<number>): boolean;
  /**
   * Optional (spec-0132 §5): walk a step the compiler says is walked beside a
   * loose `outrun` body. `act` performs the step exactly as every other is
   * performed; the executor reads every pursuer while it runs and once after,
   * with staging and restoring off, and records the verdict before a death
   * ends the run. A pursued step against an executor without it is a hard
   * failure, never a silent skip.
   */
  pursue?(index: number, step: Step, act: () => Promise<void>): Promise<void>;
  /**
   * Optional (AUDIT-P0): assert the campaign has NOT completed yet. Called after
   * every step that still has an objective step ahead of it. Campaign completion
   * belongs to the last objective step; arriving earlier means the remaining steps
   * are hollow, so the executor throws and the run fails at the step that revealed
   * it. Executors without a completion channel (test fakes) may omit it.
   */
  assertEndgameNotReached?(stepIndex: number, finalObjectiveIndex: number): void;
}

/** Options controlling how {@link runSequence} handles failures. */
export interface RunOptions {
  /**
   * Opt-in single retry after a bot death (spec-0008): recover the bot, put its
   * kit back on where it stands, and retry the failed step once.
   * Default (fail-fast) surfaces the death diagnostic immediately. Intended for
   * future lethal-delve validation; the safe-route ladder stays fail-fast.
   */
  readonly retryOnDeath?: boolean;
}

/**
 * Wait out a death and re-arm the bot WHERE IT STANDS: the one recovery every
 * retry after a death takes. Re-running `select-class` here would teleport it to
 * the campaign entry point, so the retried step would be walked from the start
 * of the delve rather than from the respawn the player actually got.
 */
async function respawnInPlace(executor: StepExecutor): Promise<void> {
  await executor.recoverFromDeath?.();
  await executor.rearmAfterRespawn?.();
}

/** Raised when the step sequence violates a structural ordering invariant. */
export class StepOrderError extends Error {
  override readonly name = "StepOrderError";
}

/** Raised when a step's executor call fails; wraps the underlying cause. */
export class StepExecutionError extends Error {
  override readonly name = "StepExecutionError";
  /** 0-based index of the failing step in `steps`. */
  readonly index: number;

  constructor(index: number, action: string, cause: unknown) {
    const detail = cause instanceof Error ? cause.message : String(cause);
    super(`step ${index} (${action}) failed: ${detail}`);
    this.index = index;
    this.cause = cause;
  }
}

/**
 * Validate the critical-path ordering invariants (spec-0002: one step per
 * objective in a valid topological order):
 *   - exactly one `select-class`, and it is the first step;
 *   - exactly one `assert-complete`, and it is the last step.
 * `talk-to` / `reach` steps occupy the middle. Throws {@link StepOrderError} on
 * the first violation.
 */
export function validateStepOrder(steps: readonly Step[]): void {
  if (steps.length === 0) {
    throw new StepOrderError("critical path has no steps");
  }

  const selectClassCount = steps.filter((s) => s.action === "select-class").length;
  if (selectClassCount !== 1) {
    throw new StepOrderError(
      `expected exactly one select-class step, found ${selectClassCount}`,
    );
  }

  const assertCompleteCount = steps.filter(
    (s) => s.action === "assert-complete",
  ).length;
  if (assertCompleteCount !== 1) {
    throw new StepOrderError(
      `expected exactly one assert-complete step, found ${assertCompleteCount}`,
    );
  }

  const first = steps[0]!;
  if (first.action !== "select-class") {
    throw new StepOrderError(
      `first step must be select-class, found ${first.action}`,
    );
  }

  const last = steps[steps.length - 1]!;
  if (last.action !== "assert-complete") {
    throw new StepOrderError(
      `last step must be assert-complete, found ${last.action}`,
    );
  }
}

async function dispatch(executor: StepExecutor, step: Step, next?: Step): Promise<void> {
  switch (step.action) {
    case "select-class":
      return executor.selectClass(step);
    case "talk-to":
      return executor.talkTo(step);
    case "choose":
      if (!executor.choose) {
        throw new Error(
          `critical path takes ${step.command} of ${step.npc} but this executor cannot take a ` +
            `choice — the world would walk on without the option that makes it this world`,
        );
      }
      return executor.choose(step);
    case "kill":
      return executor.kill(step);
    case "collect":
      return executor.collect(step);
    case "rest":
      if (!executor.rest) {
        throw new Error(
          `critical path carries a rest step at bonfire ${step.bonfire} but this executor ` +
            `cannot rest — the checkpoint would never move and every later proof would ` +
            `run against the wrong respawn point`,
        );
      }
      return executor.rest(step);
    case "witness-strike":
      if (!executor.witnessStrike) {
        throw new Error(
          `critical path carries a witness of assembly ${step.assembly}'s blow but this ` +
            `executor cannot stand and watch — the blow would go unwitnessed`,
        );
      }
      return executor.witnessStrike(step);
    case "loop":
      if (!executor.exerciseLoop) {
        throw new Error(
          `critical path exercises ${step.loop} but this executor cannot cross a loop — ` +
            `the walk after it would meet a slab the proof read as released`,
        );
      }
      return executor.exerciseLoop(step);
    case "mock":
      if (!executor.mock) {
        throw new Error(
          `critical path performs ${step.act} by mock but this executor cannot run a mock — ` +
            `the world would walk on without the act that makes it this world`,
        );
      }
      return executor.mock(step);
    case "wipe":
      if (!executor.wipe) {
        throw new Error(
          `critical path performs ${step.trigger} by the party's fall but this executor cannot take ` +
            `the party down — the world would walk on without the fall that makes it this world`,
        );
      }
      return executor.wipe(step);
    case "perform":
      return executor.performStep(step, next);
    case "assert-complete":
      return executor.assertComplete(step);
  }
}

/**
 * Whether a step is only waited through: a condition with no input of the
 * bot's, or a play whose every input is a wait.
 */
function waitsOnly(step: Step): boolean {
  if (step.action !== "perform") return false;
  if ("play" in step.of) return step.steps.length > 0 && step.steps.every((s) => s.do === "wait");
  return step.of.verb === "when" && step.steps.length === 0;
}

/**
 * What the play at step `i` is for, as the step that waits for it passes: an
 * objective's completion, or the marker of a trigger that fires once in a
 * world. `undefined` for any other step, for a trigger that may fire again (its
 * step needs a fresh marker), and for a play that hands an item over.
 */
export function playIsFor(steps: readonly Step[], i: number): Oracle | undefined {
  const step = steps[i];
  if (step?.action !== "perform" || !("play" in step.of)) return undefined;
  if (step.steps.some((s) => s.yields !== undefined)) return undefined;
  const target = step.of.for;
  for (const later of steps.slice(i + 1)) {
    if (later.action !== "perform") continue;
    for (const o of later.passes) {
      if ("objective" in target && "complete" in o && o.complete === target.objective) return o;
      if ("trigger" in target && "fired" in o && o.fired === target.trigger) return o.once ? o : undefined;
    }
  }
  return undefined;
}

/**
 * The step from which the campaign's completion is due: the last step that
 * stands for an objective, the carry whose landing completes it, or the last
 * act before a closing run of steps the bot only waits through. Every
 * boundary before it gets {@link StepExecutor.afterStep}; none after it does.
 */
export function completionDue(steps: readonly Step[]): number {
  // The last step that stands for an objective — `assert-complete` is terminal and
  // proves nothing itself, so it is the step before it (validateStepOrder has
  // already guaranteed exactly one assert-complete, last). Campaign completion is
  // due at this step and nowhere earlier.
  // …and a `rest`, a trigger performed or a ride stands for no objective at all,
  // so a fire rested at (or a wall struck) just before the finale must not be
  // mistaken for the beat the campaign marker is due at.
  const finalObjectiveIndex = (() => {
    for (let i = steps.length - 2; i >= 0; i--) {
      const s = steps[i]!;
      // A step stands for an objective when it proves one complete or lets one
      // lapse; a perform step of a trigger, a ride or a play stands for none.
      if (stepObjective(s) !== undefined || s.action === "select-class") {
        return i;
      }
    }
    return steps.length - 2;
  })();
  // …and when that step is a reach that makes no input of its own (the
  // compiler's `completed_on_landing`), the campaign marker is due during the
  // carrying step: the landing is the beat, and the reach after it walks nothing.
  const completionDueIndex = (() => {
    const last = steps[finalObjectiveIndex];
    if (last?.action === "perform" && "verb" in last.of && last.of.verb === "reach" && last.steps.length === 0) {
      return landingCarrier(steps, finalObjectiveIndex) ?? finalObjectiveIndex;
    }
    // …and a closing `when` with no input is met by the game itself, the moment
    // its condition holds: the last act before it may be what makes it hold, so
    // the campaign may complete during that act. A play of waits alone is time
    // passing, in which every condition after it may come about.
    let due = finalObjectiveIndex;
    while (due > 0 && waitsOnly(steps[due]!)) due -= 1;
    return due;
  })();
  return completionDueIndex;
}

/**
 * Validate ordering, then execute each step in order against `executor`. Resolves
 * when the terminal assert-complete step succeeds. Rejects with
 * {@link StepOrderError} for a bad sequence or {@link StepExecutionError} for a
 * failing step (naming the failed step, per the spec-0003 diagnostic requirement).
 */
export async function runSequence(
  path: CriticalPath,
  executor: StepExecutor,
  options: RunOptions = {},
): Promise<void> {
  validateStepOrder(path.steps);
  let deathRetryUsed = false;
  const completionDueIndex = completionDue(path.steps);
  const mocks = new Set(path.steps.flatMap((s, i) => (s.action === "mock" ? [i] : [])));
  const timed = new Set(path.steps.flatMap((s) => (s.action === "perform" ? (s.runsOut ?? []) : [])).map((r) => r.step));
  if (timed.size > 0 && !executor.stepEnded) {
    throw new Error(`a play on the path waits for what step(s) ${[...timed].join(", ")} start, and this executor cannot read when a step ends`);
  }

  for (let i = 0; i < path.steps.length; i++) {
    const step = path.steps[i]!;
    executor.beginStep?.(i);
    // Retry loop: at most one re-attempt, and only after a bot death when opted in.
    for (;;) {
      try {
        await executor.beforeStep?.(step);
        if (censusOf(step).length > 0 && !executor.performCensus) {
          throw new Error(
            `step ${i} (${step.action}) is gated on the census of ${censusOf(step)
              .map((c) => c.state)
              .join(", ")}, and this executor cannot perform a census`,
          );
        }
        if (pursuersOf(step).length > 0 && !executor.pursue) {
          throw new Error(
            `step ${i} (${step.action}) is walked beside ${pursuersOf(step)
              .map((p) => p.actor)
              .join(", ")}, and this executor cannot walk a pursued step`,
          );
        }
        const wanted = playIsFor(path.steps, i);
        const walked =
          wanted !== undefined && step.action === "perform" && executor.overtaken?.(i, step, wanted, mocks) === true
            ? () => Promise.resolve()
            : pursuersOf(step).length > 0
              ? () => executor.pursue!(i, step, () => dispatch(executor, step, path.steps[i + 1]))
              : () => dispatch(executor, step, path.steps[i + 1]);
        // spec-0134 §1: a census is placed at the act's stance, inside the act —
        // never before the walk to it, which a placed body would walk out of.
        if (censusOf(step).length > 0) {
          await executor.performCensus!(step, walked);
        } else {
          await walked();
        }
        executor.assertAsked?.(i);
        // Endgame discipline (AUDIT-P0): the campaign must not already be complete
        // while objective steps remain. Checked before the transport/cutscene waits
        // so an incoherent path fails at the step that revealed it, not later.
        if (i < completionDueIndex) {
          executor.assertEndgameNotReached?.(i, completionDueIndex);
        }
        // gap 8: if completing this step teleports the player across areas, wait for
        // the jump to land before the next step starts pathfinding. Attributed to
        // this step so a failed settle surfaces here, not as a next-step path error.
        const transport = "transport" in step ? step.transport : undefined;
        if (transport && executor.awaitTransport) {
          await executor.awaitTransport(transport);
        }
        // gap 7: if this step triggers a cutscene, wait for control to return before
        // the next step runs (else the next path starts while the bot is in spectator).
        const cutscene = "cutsceneSeconds" in step ? step.cutsceneSeconds : undefined;
        if (cutscene !== undefined && executor.awaitCutscene) {
          await executor.awaitCutscene(cutscene);
        }
        if (timed.has(i)) await executor.stepEnded!(i, step);
        break;
      } catch (cause) {
        // spec-0132 §5.2: a death on a pursued step is a measurement. The bot
        // respawns where the game puts it, as a player does, and walks the step
        // again, until it has died more often than its route has waypoints.
        if (
          cause instanceof BotDeathError &&
          pursuersOf(step).length > 0 &&
          executor.resumePursuedStep &&
          executor.recoverFromDeath
        ) {
          try {
            await respawnInPlace(executor);
            executor.resumePursuedStep(i, step.action);
          } catch (resumeCause) {
            throw new StepExecutionError(i, step.action, resumeCause);
          }
          continue;
        }
        if (
          options.retryOnDeath &&
          !deathRetryUsed &&
          cause instanceof BotDeathError &&
          executor.recoverFromDeath
        ) {
          deathRetryUsed = true;
          try {
            await respawnInPlace(executor);
          } catch (recoverCause) {
            throw new StepExecutionError(i, step.action, recoverCause);
          }
          continue; // retry the same step once
        }
        throw new StepExecutionError(i, step.action, cause);
      }
    }
    if (i < completionDueIndex && executor.afterStep) {
      try {
        await executor.afterStep(i, step);
      } catch (cause) {
        throw new StepExecutionError(i, step.action, cause);
      }
    }
  }
}
