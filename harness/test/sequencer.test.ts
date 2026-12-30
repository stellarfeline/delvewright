import { test } from "node:test";
import assert from "node:assert/strict";
import type {
  AssertCompleteStep,
  CollectStep,
  CriticalPath,
  KillStep,
  LoopStep,
  Oracle,
  PerformStep,
  PerformVerb,
  RestStep,
  WitnessStrikeStep,
  SelectClassStep,
  Step,
  TalkToStep,
} from "../src/critical-path.ts";
import type { Input } from "../src/input.ts";
import {
  completionDue,
  playIsFor,
  runSequence,
  StepExecutionError,
  StepOrderError,
  type StepExecutor,
  validateStepOrder,
} from "../src/sequencer.ts";
import { BotDeathError } from "../src/death.ts";

// A fake executor that records the actions it was asked to perform, and can be
// primed to fail on a specific action. No server involved.
class RecordingExecutor implements StepExecutor {
  readonly calls: string[] = [];
  readonly failOn: string | undefined;

  constructor(failOn?: string) {
    this.failOn = failOn;
  }

  protected async record(action: string): Promise<void> {
    this.calls.push(action);
    if (this.failOn === action) {
      throw new Error(`boom on ${action}`);
    }
  }

  selectClass(_step: SelectClassStep): Promise<void> {
    return this.record("select-class");
  }
  talkTo(_step: TalkToStep): Promise<void> {
    return this.record("talk-to");
  }
  kill(_step: KillStep): Promise<void> {
    return this.record("kill");
  }
  collect(_step: CollectStep): Promise<void> {
    return this.record("collect");
  }
  /** A perform step is recorded by its verb (or `play`), so a path reads as the verbs it makes. */
  performStep(step: PerformStep): Promise<void> {
    return this.record("verb" in step.of ? step.of.verb : "play");
  }
  assertComplete(_step: AssertCompleteStep): Promise<void> {
    return this.record("assert-complete");
  }
}

const selectClass: SelectClassStep = {
  action: "select-class",
  class: "class/wanderer",
  command: "/trigger dw.class set 1",
};
const talkTo: TalkToStep = {
  action: "talk-to",
  objective: "obj/greet",
  npc: "npc/keeper",
  pos: [8, 65, 12],
  command: "/trigger dw.dlg_keeper set 2",
};
/** A verb's perform step: a walk to `stand` and the oracle its verb passes on. */
function performOf(verb: PerformVerb, id: string, stand: readonly [number, number, number] | undefined, extra: Partial<PerformStep> = {}): PerformStep {
  const passes =
    verb === "trigger" ? [{ fired: id }] : verb === "ride" ? [] : verb === "expire" ? [{ expired: id, within: 100 }] : [{ complete: id }];
  return {
    action: "perform",
    of: { verb, id },
    given: [],
    steps: stand === undefined ? [] : [{ do: "go", granted: false, stand }],
    passes,
    tries: 1,
    ...extra,
  };
}
const reach: PerformStep = performOf("reach", "obj/exit", [8, 65, 24]);
const kill: KillStep = {
  action: "kill",
  objective: "obj/guards",
  wave: "wave/guards",
  pos: [22, 65, 12],
  tag: "dw_wave_guards",
  count: 2,
};
const collect: CollectStep = {
  action: "collect",
  objective: "obj/hook",
  item: "minecraft:tripwire_hook",
  count: 1,
  pos: [44, 65, 20],
};
const interact: PerformStep = performOf("interact", "obj/door", [2, 65, 12]);
const assertComplete: AssertCompleteStep = {
  action: "assert-complete",
  objective: "dw.campaign",
  value: 1,
};

function path(steps: Step[]): CriticalPath {
  return {
    version: "0.2.0",
    formatVersion: 2,
    campaignId: "hello-world",
    harnessTag: "dw_harness",
    // Step ORDER is what this file is about; the cast statement rides along
    // because a path carries one, and a campaign with no NPCs states exactly
    // this — an empty list with its binding count at zero and the reason said.
    nonCombatants: {
      kinds: new Set<string>(),
      ambiguous: [],
      examined: 0,
      unbound: true,
      reason: "this fixture stages no NPC",
    },
    storyBodies: { bodies: [], examined: 0 },
    steps,
    confirms: [],
    watchers: [],
  };
}

test("validateStepOrder accepts the canonical order", () => {
  assert.doesNotThrow(() =>
    validateStepOrder([selectClass, talkTo, reach, assertComplete]),
  );
});

test("validateStepOrder accepts the minimal select-then-assert path", () => {
  assert.doesNotThrow(() => validateStepOrder([selectClass, assertComplete]));
});

test("validateStepOrder rejects an empty sequence", () => {
  assert.throws(
    () => validateStepOrder([]),
    (err: unknown) => err instanceof StepOrderError && /no steps/.test(err.message),
  );
});

test("validateStepOrder requires select-class first", () => {
  assert.throws(
    () => validateStepOrder([reach, selectClass, assertComplete]),
    (err: unknown) =>
      err instanceof StepOrderError && /first step must be select-class/.test(err.message),
  );
});

test("validateStepOrder requires assert-complete last", () => {
  assert.throws(
    () => validateStepOrder([selectClass, reach, assertComplete, talkTo]),
    (err: unknown) =>
      err instanceof StepOrderError &&
      /last step must be assert-complete, found talk-to/.test(err.message),
  );
});

test("validateStepOrder rejects two select-class steps", () => {
  assert.throws(
    () => validateStepOrder([selectClass, selectClass, assertComplete]),
    (err: unknown) =>
      err instanceof StepOrderError &&
      /expected exactly one select-class step, found 2/.test(err.message),
  );
});

test("validateStepOrder rejects a missing assert-complete", () => {
  assert.throws(
    () => validateStepOrder([selectClass, reach]),
    (err: unknown) =>
      err instanceof StepOrderError &&
      /expected exactly one assert-complete step, found 0/.test(err.message),
  );
});

test("runSequence dispatches each step in order", async () => {
  const executor = new RecordingExecutor();
  await runSequence(path([selectClass, talkTo, reach, assertComplete]), executor);
  assert.deepEqual(executor.calls, [
    "select-class",
    "talk-to",
    "reach",
    "assert-complete",
  ]);
});

test("runSequence dispatches the v0.3 kill/collect/interact steps", async () => {
  const executor = new RecordingExecutor();
  await runSequence(
    path([selectClass, talkTo, kill, collect, interact, reach, assertComplete]),
    executor,
  );
  assert.deepEqual(executor.calls, [
    "select-class",
    "talk-to",
    "kill",
    "collect",
    "interact",
    "reach",
    "assert-complete",
  ]);
});

test("runSequence wraps a failing step in StepExecutionError naming the step", async () => {
  const executor = new RecordingExecutor("reach");
  await assert.rejects(
    () => runSequence(path([selectClass, talkTo, reach, assertComplete]), executor),
    (err: unknown) =>
      err instanceof StepExecutionError &&
      err.index === 2 &&
      /step 2 \(perform\) failed: boom on reach/.test(err.message),
  );
  // It aborts on failure — assert-complete is never attempted.
  assert.deepEqual(executor.calls, ["select-class", "talk-to", "reach"]);
});

test("runSequence surfaces an ordering error before executing anything", async () => {
  const executor = new RecordingExecutor();
  await assert.rejects(
    () => runSequence(path([talkTo, selectClass, assertComplete]), executor),
    (err: unknown) => err instanceof StepOrderError,
  );
  assert.deepEqual(executor.calls, []);
});

test("runSequence awaits transport after a transport-marked step (gap 8)", async () => {
  // A reach step carrying a transport marker; the sequencer must call
  // awaitTransport with its destination after dispatching the step.
  const reachWithTransport: PerformStep = { ...reach, transport: [261, 65, 4] };
  const transports: Array<readonly [number, number, number]> = [];
  const executor = new (class extends RecordingExecutor {
    awaitTransport(dest: readonly [number, number, number]): Promise<void> {
      transports.push(dest);
      return Promise.resolve();
    }
  })();
  await runSequence(
    path([selectClass, reachWithTransport, assertComplete]),
    executor,
  );
  assert.deepEqual(transports, [[261, 65, 4]]);
});

test("runSequence does not await transport for a plain step", async () => {
  let awaited = 0;
  const executor = new (class extends RecordingExecutor {
    awaitTransport(): Promise<void> {
      awaited += 1;
      return Promise.resolve();
    }
  })();
  await runSequence(path([selectClass, reach, assertComplete]), executor);
  assert.equal(awaited, 0);
});

test("runSequence awaits a cutscene after a cutscene-marked step (gap 7)", async () => {
  const reachWithCutscene: PerformStep = performOf("reach", "obj/altar", [8, 65, 24], { cutsceneSeconds: 6 });
  const durations: number[] = [];
  const executor = new (class extends RecordingExecutor {
    awaitCutscene(seconds: number): Promise<void> {
      durations.push(seconds);
      return Promise.resolve();
    }
  })();
  await runSequence(path([selectClass, reachWithCutscene, assertComplete]), executor);
  assert.deepEqual(durations, [6]);
});

test("runSequence does not await a cutscene for a plain step", async () => {
  let awaited = 0;
  const executor = new (class extends RecordingExecutor {
    awaitCutscene(): Promise<void> {
      awaited += 1;
      return Promise.resolve();
    }
  })();
  await runSequence(path([selectClass, reach, assertComplete]), executor);
  assert.equal(awaited, 0);
});

// A fake executor that dies (BotDeathError) on the first N attempts of `reach`, then
// succeeds. `recoverFromDeath` and the base `selectClass`/`reach` all append to the
// single shared `calls` timeline so the retry sequence is asserted end-to-end.
class DyingExecutor extends RecordingExecutor {
  private deathsLeft: number;

  constructor(deaths = 1) {
    super();
    this.deathsLeft = deaths;
  }

  override performStep(step: PerformStep): Promise<void> {
    if (this.deathsLeft > 0) {
      this.deathsLeft -= 1;
      this.calls.push("reach");
      return Promise.reject(new BotDeathError([1, 2, 3], "delve-bot was slain by Zombie"));
    }
    return super.performStep(step);
  }

  recoverFromDeath(): Promise<void> {
    this.calls.push("recover");
    return Promise.resolve();
  }

  rearmAfterRespawn(): Promise<boolean> {
    this.calls.push("rearm");
    return Promise.resolve(true);
  }
}

test("retryOnDeath recovers, re-arms where the bot stands, and retries the dead step once", async () => {
  const executor = new DyingExecutor(1);
  await runSequence(
    path([selectClass, reach, assertComplete]),
    executor,
    { retryOnDeath: true },
  );
  // reach dies → recover → re-arm → reach passes → assert-complete.
  assert.deepEqual(executor.calls, [
    "select-class",
    "reach", // died here
    "recover",
    "rearm", // kit back on, bot NOT moved
    "reach", // retried and passed
    "assert-complete",
  ]);
});

test("the death retry never re-selects the class — that would teleport the bot away", async () => {
  // `class_apply_<class>` ends in `teleport @s <campaign entry point>`
  // and the `dw.class` trigger was then re-enabled for every player on every tick,
  // so a second `/trigger dw.class` after a death silently warped the bot back to
  // the start of the delve. The compiler seals that shut now, but the rule
  // here does not lean on it: the whole retry path — and every die-retry
  // measurement taken through it — is about where the player RESPAWNS, so nothing
  // on it may move the bot.
  const executor = new DyingExecutor(1);
  await runSequence(path([selectClass, reach, assertComplete]), executor, {
    retryOnDeath: true,
  });
  assert.equal(
    executor.calls.filter((c) => c === "select-class").length,
    1,
    "the class is selected once, at the start of the run, and never again",
  );
});

test("default (fail-fast) surfaces a death as a StepExecutionError without retrying", async () => {
  const executor = new DyingExecutor(1);
  await assert.rejects(
    () => runSequence(path([selectClass, reach, assertComplete]), executor),
    (err: unknown) =>
      err instanceof StepExecutionError &&
      err.index === 1 &&
      err.cause instanceof BotDeathError,
  );
  // No recovery attempted; the run aborted at the death.
  assert.deepEqual(executor.calls, ["select-class", "reach"]);
});

test("retryOnDeath retries at most once — a second death fails the run", async () => {
  const executor = new DyingExecutor(2); // dies on both attempts
  await assert.rejects(
    () => runSequence(path([selectClass, reach, assertComplete]), executor, {
      retryOnDeath: true,
    }),
    (err: unknown) =>
      err instanceof StepExecutionError && err.cause instanceof BotDeathError,
  );
  // Recovery ran exactly once (the single allowed retry), then the second death failed.
  assert.equal(executor.calls.filter((c) => c === "recover").length, 1);
});

// --- endgame discipline (AUDIT-P0) --------------------------------------------

test("runSequence checks the endgame after every step that still has objectives ahead", async () => {
  // The check must not fire on the last objective step (campaign completion is DUE
  // there) nor on assert-complete, but must fire on every earlier step.
  const checked: Array<[number, number]> = [];
  const executor = new (class extends RecordingExecutor {
    assertEndgameNotReached(stepIndex: number, finalObjectiveIndex: number): void {
      checked.push([stepIndex, finalObjectiveIndex]);
    }
  })();
  // steps: 0 select-class, 1 talk-to, 2 kill, 3 reach (last objective), 4 assert
  await runSequence(
    path([selectClass, talkTo, kill, reach, assertComplete]),
    executor,
  );
  assert.deepEqual(checked, [
    [0, 3],
    [1, 3],
    [2, 3],
  ]);
});

test("an endgame violation fails the run at the step that revealed it", async () => {
  const executor = new (class extends RecordingExecutor {
    assertEndgameNotReached(stepIndex: number): void {
      if (stepIndex === 1) {
        throw new Error("campaign completed at step 1, but objective steps remain");
      }
    }
  })();
  await assert.rejects(
    () => runSequence(path([selectClass, talkTo, kill, reach, assertComplete]), executor),
    (err: unknown) =>
      err instanceof StepExecutionError &&
      err.index === 1 &&
      /campaign completed at step 1/.test(err.message),
  );
  // The run stops there: the hollow tail is never executed.
  assert.deepEqual(executor.calls, ["select-class", "talk-to"]);
});

test("runSequence announces each step index to the executor before dispatching it", async () => {
  const begun: number[] = [];
  const executor = new (class extends RecordingExecutor {
    beginStep(index: number): void {
      begun.push(index);
    }
  })();
  await runSequence(path([selectClass, talkTo, reach, assertComplete]), executor);
  assert.deepEqual(begun, [0, 1, 2, 3]);
});

// --- rest steps -------------------------------------------------------------

const rest: RestStep = {
  action: "rest",
  bonfire: 1,
  anchor: "anchor/beach-fire",
  pos: [4, 64, 4],
  command: "/trigger dw.rest set 2",
};

test("a rest step is dispatched to the executor like any other", async () => {
  const executor = new (class extends RecordingExecutor {
    rest(_step: RestStep): Promise<void> {
      this.calls.push("rest");
      return Promise.resolve();
    }
  })();
  await runSequence(path([selectClass, rest, kill, assertComplete]), executor);
  assert.deepEqual(executor.calls, ["select-class", "rest", "kill", "assert-complete"]);
});

test("a path with rest steps against an executor that cannot rest fails loudly", async () => {
  // Never a silent skip: an unperformed rest leaves the checkpoint at world spawn
  // and every later proof runs against the wrong respawn point.
  const executor = new RecordingExecutor();
  await assert.rejects(
    () => runSequence(path([selectClass, rest, kill, assertComplete]), executor),
    (err: unknown) => err instanceof StepExecutionError && /cannot rest/.test(err.message),
  );
});

test("a rest step is never mistaken for the beat the campaign marker is due at", async () => {
  // A fire rested at just before the finale would otherwise become the
  // `finalObjectiveIndex`, and the real last objective's marker would trip the
  // endgame check on the step that legitimately completes the campaign.
  const checked: Array<[number, number]> = [];
  const executor = new (class extends RecordingExecutor {
    rest(_step: RestStep): Promise<void> {
      this.calls.push("rest");
      return Promise.resolve();
    }
    assertEndgameNotReached(stepIndex: number, finalObjectiveIndex: number): void {
      checked.push([stepIndex, finalObjectiveIndex]);
    }
  })();
  // steps: 0 select-class, 1 talk-to, 2 kill (last OBJECTIVE), 3 rest, 4 assert
  await runSequence(path([selectClass, talkTo, kill, rest, assertComplete]), executor);
  assert.deepEqual(
    checked,
    [
      [0, 2],
      [1, 2],
    ],
    "the last objective is the kill at index 2, not the rest at index 3",
  );
});

// --- witness-strike steps --------------------------------------------------------

const witness: WitnessStrikeStep = {
  action: "witness-strike",
  assembly: "assembly/limb",
  expect: "spared",
  pos: [4, 64, 9],
  windowTicks: 100,
};

test("a witness step is dispatched, and is never the beat the marker is due at", async () => {
  const checked: Array<[number, number]> = [];
  const executor = new (class extends RecordingExecutor {
    witnessStrike(_step: WitnessStrikeStep): Promise<void> {
      this.calls.push("witness-strike");
      return Promise.resolve();
    }
    assertEndgameNotReached(stepIndex: number, finalObjectiveIndex: number): void {
      checked.push([stepIndex, finalObjectiveIndex]);
    }
  })();
  await runSequence(path([selectClass, talkTo, kill, witness, assertComplete]), executor);
  assert.deepEqual(executor.calls, ["select-class", "talk-to", "kill", "witness-strike", "assert-complete"]);
  assert.deepEqual(checked, [
    [0, 2],
    [1, 2],
  ]);
});

test("a path with a witness against an executor that cannot watch fails loudly", async () => {
  const executor = new RecordingExecutor();
  await assert.rejects(
    () => runSequence(path([selectClass, witness, kill, assertComplete]), executor),
    (err: unknown) => err instanceof StepExecutionError && /unwitnessed/.test(err.message),
  );
});

// --- trigger steps -------------------------------------------------------------

const strikeTheWall: PerformStep = performOf("trigger", "trigger/psalter-wall", [17, 80, 111]);

test("runSequence dispatches a perform step of a trigger to the executor's performStep", async () => {
  const executor = new RecordingExecutor();
  await runSequence(path([selectClass, talkTo, strikeTheWall, reach, assertComplete]), executor);
  assert.deepEqual(executor.calls, ["select-class", "talk-to", "trigger", "reach", "assert-complete"]);
});

test("a trigger step just before the finale is not the beat the campaign marker is due at", async () => {
  // A struck wall proves no objective, exactly like a rested fire: the endgame
  // check must key on the last OBJECTIVE step, so the campaign completing at
  // `reach` below is not reported as completing early.
  const seen: Array<[number, number]> = [];
  const executor = new (class extends RecordingExecutor {
    assertEndgameNotReached(i: number, finalIndex: number): void {
      seen.push([i, finalIndex]);
    }
  })();
  await runSequence(path([selectClass, reach, strikeTheWall, assertComplete]), executor);
  assert.deepEqual(seen, [[0, 1]]);
});

test("a final reach a landing completes moves the campaign marker's due step to the carry", async () => {
  // The ferry lands the party inside the cabin's volume: the campaign completes
  // during the carrying trigger step, and the reach after it walks nothing. The
  // endgame check must not call that early.
  const ferry: PerformStep = performOf("trigger", "trigger/psalter-wall", [10, 67, 21], { transport: [2, 67, 27] });
  // A reach the carry's landing completes makes no input of its own (the compiler's `completed_on_landing`).
  const landed: PerformStep = performOf("reach", "obj/exit", undefined);
  const seen: Array<[number, number]> = [];
  const executor = new (class extends RecordingExecutor {
    assertEndgameNotReached(i: number, dueIndex: number): void {
      seen.push([i, dueIndex]);
    }
  })();
  await runSequence(path([selectClass, talkTo, ferry, landed, assertComplete]), executor);
  assert.deepEqual(seen, [[0, 2], [1, 2]], "due at the carry, step 2 — never asked after it");
  // Without the mark the reach is the due step, and the carry is checked.
  seen.length = 0;
  await runSequence(path([selectClass, talkTo, ferry, reach, assertComplete]), executor);
  assert.deepEqual(seen, [[0, 3], [1, 3], [2, 3]]);
});

test("closing conditions the bot only waits for move the campaign marker's due step to the last act before them", async () => {
  // The last act makes the last condition hold, so the server completes the
  // campaign during that act, before the harness opens the `when` step.
  const night: PerformStep = performOf("when", "obj/night", undefined);
  const dawn: PerformStep = performOf("when", "obj/dawn", undefined);
  const seen: Array<[number, number]> = [];
  const executor = new (class extends RecordingExecutor {
    assertEndgameNotReached(i: number, dueIndex: number): void {
      seen.push([i, dueIndex]);
    }
  })();
  await runSequence(path([selectClass, talkTo, kill, night, dawn, assertComplete]), executor);
  assert.deepEqual(seen, [[0, 2], [1, 2]], "due at the kill, and nowhere before it");
  assert.equal(executor.calls.length, 6, "the waits are still performed");
  // A condition with an act of its own is no wait: the act before it is checked.
  seen.length = 0;
  await runSequence(path([selectClass, talkTo, kill, performOf("when", "obj/night", [1, 64, 1]), assertComplete]), executor);
  assert.deepEqual(seen, [[0, 3], [1, 3], [2, 3]]);
});

const playOf = (steps: readonly Input[], target: { objective: string } | { trigger: string }): PerformStep => ({
  ...performOf("when", "play/p", undefined),
  of: { play: "play/p", premise: "0".repeat(64), for: target },
  steps,
  passes: [],
});
const wait = { do: "wait", granted: false, ticks: 3600 } as unknown as Input;
const go: Input = { do: "go", granted: false, stand: [1, 64, 1] };
const press: Input = { do: "use-block", granted: false, stand: [1, 64, 1], target: { block: [2, 64, 1], outline: [] }, aim: [2, 64.5, 1.5], face: "west" } as unknown as Input;

test("a closing play of waits alone is time passing; one press in it, and the steps after it are hollow", () => {
  const night = performOf("when", "obj/night", undefined);
  const dawn = performOf("when", "obj/dawn", undefined);
  const due = (play: PerformStep): number => completionDue([selectClass, talkTo, kill, play, night, dawn, assertComplete]);
  assert.equal(due(playOf([wait], { objective: "obj/night" })), 2, "due from the last act, the kill");
  for (const steps of [[press], [press, wait], [go, wait], []]) {
    assert.equal(due(playOf(steps, { objective: "obj/night" })), 3, `due at the play of ${steps.map((s) => s.do).join(", ")}`);
  }
  // Before an act it is no closing run.
  assert.equal(completionDue([selectClass, talkTo, playOf([wait], { objective: "obj/night" }), night, reach, assertComplete]), 4);
});

test("a campaign that completes before a pressing play in the closing run fails the run", async () => {
  const run = (play: PerformStep): Promise<void> => {
    let at = -1;
    const executor = new (class extends RecordingExecutor {
      beginStep(i: number): void {
        at = i;
      }
      assertEndgameNotReached(i: number): void {
        if (at === 2) throw new Error(`campaign completed at step ${i}`);
      }
    })();
    return runSequence(path([selectClass, talkTo, kill, play, performOf("when", "obj/night", undefined), assertComplete]), executor);
  };
  await run(playOf([wait], { objective: "obj/night" }));
  await assert.rejects(run(playOf([press], { objective: "obj/night" })), /campaign completed at step 2/);
});

test("what a play is for is read off the step that waits for it, and a trigger only when it fires once", () => {
  const forTrigger = playOf([go, wait], { trigger: "trigger/t" });
  const fired = (once?: true): PerformStep => ({
    ...performOf("when", "trigger/t", undefined),
    passes: [once ? { fired: "trigger/t", once } : { fired: "trigger/t" }],
  });
  assert.deepEqual(playIsFor([selectClass, forTrigger, fired(true)], 1), { fired: "trigger/t", once: true });
  assert.equal(playIsFor([selectClass, forTrigger, fired()], 1), undefined);
  const forObjective = playOf([wait], { objective: "obj/night" });
  assert.deepEqual(playIsFor([forObjective, talkTo, performOf("when", "obj/night", undefined)], 0), { complete: "obj/night" });
  const hands = { ...press, yields: { item: "minecraft:cod", count: 1 } } as unknown as Input;
  assert.equal(playIsFor([playOf([hands], { objective: "obj/night" }), performOf("when", "obj/night", undefined)], 0), undefined);
  assert.equal(playIsFor([performOf("when", "obj/night", undefined), performOf("when", "obj/night", undefined)], 0), undefined);
});

test("a play is passed over when the executor heard what it is for, and its waiting step still runs", async () => {
  const play = playOf([go, wait], { objective: "obj/night" });
  const mock = { action: "mock", act: "shop/s/offer-0", kind: "trade", function: "f", before: [], after: [] } as unknown as Step;
  for (const heard of [true, false]) {
    const asked: Array<[number, readonly number[]]> = [];
    const executor = new (class extends RecordingExecutor {
      mock(): Promise<void> {
        return this.record("mock");
      }
      overtaken(i: number, _s: PerformStep, _o: Oracle, mocks: ReadonlySet<number>): boolean {
        asked.push([i, [...mocks]]);
        return heard;
      }
    })();
    await runSequence(path([selectClass, mock, play, performOf("when", "obj/night", undefined), assertComplete]), executor);
    assert.deepEqual(asked, [[2, [1]]]);
    assert.deepEqual(executor.calls, ["select-class", "mock", ...(heard ? [] : ["play"]), "when", "assert-complete"]);
  }
});

test("runSequence runs the executor's beforeStep ahead of each step's own action", async () => {
  const executor = new (class extends RecordingExecutor {
    beforeStep(step: Step): Promise<void> {
      this.calls.push(`before:${step.action}`);
      return Promise.resolve();
    }
  })();
  await runSequence(path([selectClass, reach, assertComplete]), executor);
  assert.deepEqual(executor.calls, [
    "before:select-class",
    "select-class",
    "before:perform",
    "reach",
    "before:assert-complete",
    "assert-complete",
  ]);
});

test("runSequence runs the executor's afterStep at every boundary before completion is due", async () => {
  const executor = new (class extends RecordingExecutor {
    afterStep(index: number, step: Step): Promise<void> {
      this.calls.push(`after:${index}:${step.action}`);
      return Promise.resolve();
    }
  })();
  await runSequence(path([selectClass, talkTo, reach, assertComplete]), executor);
  // The reach is the last objective, where completion is due: no boundary
  // follows it, and none follows `assert-complete`.
  assert.deepEqual(executor.calls, [
    "select-class",
    "after:0:select-class",
    "talk-to",
    "after:1:talk-to",
    "reach",
    "assert-complete",
  ]);
});

test("a failure at a step boundary is attributed to the step it follows", async () => {
  const executor = new (class extends RecordingExecutor {
    afterStep(index: number): Promise<void> {
      return index === 1 ? Promise.reject(new Error("the death loop fell over")) : Promise.resolve();
    }
  })();
  await assert.rejects(
    runSequence(path([selectClass, talkTo, reach, assertComplete]), executor),
    (err: unknown) => err instanceof StepExecutionError && err.index === 1,
  );
});

// --- loop steps (spec-0086 §6) ---------------------------------------------------

const crossTheGallery: LoopStep = {
  action: "loop",
  loop: "loop/gallery",
  pos: [2, 67, 16],
  cross: [2, 67, 22],
  offset: [0, 0, -6],
  times: 2,
  transport: [2, 67, 16],
};

test("a loop step is dispatched to the executor and is never the last objective", async () => {
  const checked: Array<[number, number]> = [];
  const executor = new (class extends RecordingExecutor {
    exerciseLoop(_step: LoopStep): Promise<void> {
      this.calls.push("loop");
      return Promise.resolve();
    }
    assertEndgameNotReached(stepIndex: number, finalObjectiveIndex: number): void {
      checked.push([stepIndex, finalObjectiveIndex]);
    }
  })();
  await runSequence(path([selectClass, talkTo, crossTheGallery, assertComplete]), executor);
  assert.deepEqual(executor.calls, ["select-class", "talk-to", "loop", "assert-complete"]);
  assert.deepEqual(checked, [[0, 1]], "the last objective is the talk-to, not the loop");
});

test("a path with a loop step against an executor that cannot cross one fails loudly", async () => {
  const executor = new RecordingExecutor();
  await assert.rejects(
    () => runSequence(path([selectClass, crossTheGallery, kill, assertComplete]), executor),
    (err: unknown) => err instanceof StepExecutionError && /cannot cross a loop/.test(err.message),
  );
});

// --- spec-0132 §5: a pursued step is walked through the executor's pursuit ---

test("a pursued step is performed inside `pursue`; one against an executor without it is refused", async () => {
  const pursuedReach: PerformStep = {
    ...reach,
    pursuers: [
      {
        actor: "actor/the-sleeper",
        kind: "minecraft:warden",
        census: "hello-world:actor_census_the_sleeper",
        entranceTicks: 133,
        undated: false,
      },
    ],
  };
  const steps: Step[] = [selectClass, talkTo, pursuedReach, assertComplete];
  const p: CriticalPath = {
    version: "0.2.0",
    formatVersion: 6,
    campaignId: "hello-world",
    harnessTag: "dw_harness",
    nonCombatants: { kinds: new Set(), ambiguous: [], examined: 0, unbound: false },
    steps,
    watchers: [],
  } as unknown as CriticalPath;
  class Pursuing extends RecordingExecutor {
    readonly pursued: number[] = [];
    async pursue(index: number, _step: Step, act: () => Promise<void>): Promise<void> {
      this.pursued.push(index);
      await act();
    }
  }
  const ex = new Pursuing();
  await runSequence(p, ex);
  assert.deepEqual(ex.pursued, [2]);
  assert.deepEqual(ex.calls, ["select-class", "talk-to", "reach", "assert-complete"]);
  await assert.rejects(runSequence(p, new RecordingExecutor()), (err: unknown) =>
    err instanceof StepExecutionError && /cannot walk a pursued step/.test(String((err as Error).message)),
  );
});

// --- spec-0132 §5.2: a death on a pursued step is a measurement ---

function pursuedPath(): CriticalPath {
  const pursuedReach: PerformStep = {
    ...reach,
    pursuers: [
      {
        actor: "actor/the-sleeper",
        kind: "minecraft:warden",
        census: "hello-world:actor_census_the_sleeper",
        entranceTicks: 133,
        undated: false,
      },
    ],
  };
  return {
    version: "0.2.0",
    formatVersion: 6,
    campaignId: "hello-world",
    harnessTag: "dw_harness",
    nonCombatants: { kinds: new Set(), ambiguous: [], examined: 0, unbound: false },
    steps: [selectClass, pursuedReach, assertComplete],
    watchers: [],
  } as unknown as CriticalPath;
}

class PursuedDying extends DyingExecutor {
  readonly resumed: number[] = [];
  loopAfter = Infinity;
  async pursue(_index: number, _step: Step, act: () => Promise<void>): Promise<void> {
    await act();
  }
  resumePursuedStep(index: number, label: string): void {
    this.calls.push("resume");
    this.resumed.push(index);
    if (this.resumed.length > this.loopAfter) throw new Error(`step ${index} (${label}): death loop`);
  }
}

test("a death on a pursued step respawns in place and walks the step again, with no retry option", async () => {
  const ex = new PursuedDying(3);
  await runSequence(pursuedPath(), ex);
  assert.deepEqual(ex.calls, [
    "select-class",
    "reach",
    "recover",
    "rearm",
    "resume",
    "reach",
    "recover",
    "rearm",
    "resume",
    "reach",
    "recover",
    "rearm",
    "resume",
    "reach",
    "assert-complete",
  ]);
  assert.deepEqual(ex.resumed, [1, 1, 1]);
});

test("a death loop on a pursued step fails the step by name", async () => {
  const ex = new PursuedDying(5);
  ex.loopAfter = 1;
  await assert.rejects(
    runSequence(pursuedPath(), ex),
    (err: unknown) => err instanceof StepExecutionError && err.index === 1 && /death loop/.test(String(err.message)),
  );
});

// spec-0150 §5: the dispatch holds eleven kinds; a verb that collapsed has no arm of its own.
test("the sequencer's dispatch holds twelve step kinds, and `perform` is one", async () => {
  const { readFileSync } = await import("node:fs");
  const src = readFileSync(new URL("../src/sequencer.ts", import.meta.url), "utf8");
  const body = src.slice(src.indexOf("async function dispatch("), src.indexOf("export function completionDue"));
  const arms = [...body.matchAll(/^    case "([a-z-]+)":/gm)].map((m) => m[1]);
  process.stdout.write(`dispatch arms: ${arms.length} — ${arms.join(", ")}\n`);
  assert.equal(arms.length, 12);
  for (const gone of ["reach", "interact", "trigger", "expire", "when", "ride", "play"]) {
    assert.ok(!arms.includes(gone), `no arm for ${gone}`);
  }
  assert.ok(arms.includes("perform"));
});

test("a play's perform step is dispatched like a verb's", async () => {
  const play: PerformStep = {
    action: "perform",
    of: { play: "play/laps", premise: "0".repeat(64), for: { objective: "obj/laps" } },
    given: [],
    steps: [{ do: "wait", granted: false, for: 5 }],
    passes: [],
    tries: 1,
  };
  const executor = new RecordingExecutor();
  await runSequence(path([selectClass, play, reach, assertComplete]), executor);
  assert.deepEqual(executor.calls, ["select-class", "play", "reach", "assert-complete"]);
});

