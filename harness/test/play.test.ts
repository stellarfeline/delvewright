import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

import {
  CRITICAL_PATH_FORMAT_VERSION,
  CriticalPathParseError,
  PLAY_INPUTS,
  parseCriticalPath,
  type PlayStep,
} from "../src/critical-path.ts";
import {
  arrivalsBaseline,
  playGiveCommand,
  playGrantCommand,
  playMoveCommand,
  playVerdict,
  playYields,
} from "../src/play.ts";
import { RunReport } from "../src/report.ts";
import { runSequence, validateStepOrder } from "../src/sequencer.ts";
import { methods as playMethods } from "../src/executor/play.ts";
import { methods as whenMethods } from "../src/executor/when.ts";
import { methods as objectiveMethods } from "../src/executor/objective.ts";
import type { PlayResult } from "../src/play.ts";

// The committed fixture: a format-22 path written from spec-0147 §8 and §9, with
// one play whose steps are one of each of the thirteen inputs.
const FIXTURE = new URL("./fixtures/critical-path-format-22.json", import.meta.url);
const fixture = (): Record<string, unknown> => JSON.parse(readFileSync(FIXTURE, "utf8"));

function playOf(path: ReturnType<typeof parseCriticalPath>): PlayStep {
  const step = path.steps.find((s): s is PlayStep => s.action === "play");
  assert.ok(step, "the fixture holds a play step");
  return step;
}

/** The fixture with the play step edited by `edit`. */
function withPlay(edit: (play: Record<string, unknown>) => void): Record<string, unknown> {
  const raw = fixture();
  edit((raw["steps"] as Record<string, unknown>[])[1]!);
  return raw;
}

function refusedAt(raw: unknown, pointer: string): void {
  assert.throws(
    () => parseCriticalPath(raw),
    (e: unknown) => e instanceof CriticalPathParseError && e.pointer === pointer,
    pointer,
  );
}

test("the format-22 fixture parses: a play step in front of its when step, every field read", () => {
  assert.equal(fixture()["format_version"], CRITICAL_PATH_FORMAT_VERSION);
  const path = parseCriticalPath(fixture());
  const actions = path.steps.map((s) => s.action);
  assert.deepEqual(actions, ["select-class", "play", "when", "assert-complete"]);
  const play = playOf(path);
  assert.equal(play.play, "play/the-blade-strikes");
  assert.equal(play.premise, "a3".repeat(32));
  assert.deepEqual(play.for, { objective: "obj/the-blade-strikes" });
  assert.equal(play.given.length, 1);
  assert.equal(play.within, 40);
  assert.deepEqual(play.transport, [10, 64, 12]);
  assert.deepEqual(play.then, { condition: "condition/three-blows" });
  assert.equal(play.grant.function, "gallery:complete_the_blade_strikes");
  assert.equal(play.grant.before.length, 1);
  assert.equal(play.grant.after.length, 1);
  // The count the report states is printed beside the pass: 1 play step, 15 inputs.
  assert.equal(play.steps.length, 14);
});

test("the fixture's play holds each of the thirteen inputs, and the parser knows exactly those", () => {
  const play = playOf(parseCriticalPath(fixture()));
  const kinds = new Set(play.steps.map((s) => s.do));
  assert.deepEqual([...kinds].sort(), [...PLAY_INPUTS].sort());
  assert.equal(PLAY_INPUTS.length, 13);
  // Each target shape of §9, and a yields the table reads and one it does not.
  const targets = play.steps.flatMap((s) => (s.target === undefined ? [] : [Object.keys(s.target)[0]]));
  assert.ok(["cell", "area", "body"].every((k) => targets.includes(k)));
  assert.deepEqual(play.steps.filter((s) => s.granted).map((s) => s.do), ["go", "use-body"]);
  assert.deepEqual(playYields(play).map((y) => `${y.item} x${y.count}`), [
    "minecraft:water_bucket x1",
    "minecraft:milk_bucket x1",
  ]);
});

test("a path of format 20 is refused: the format moved, and the harness reads only the one it knows", () => {
  const raw = fixture();
  raw["format_version"] = 20;
  refusedAt(raw, "/format_version");
});

test("a play step in a path of format 20 is not read as one: the version gate stands first", () => {
  const raw = fixture();
  raw["format_version"] = 20;
  assert.throws(() => parseCriticalPath(raw), CriticalPathParseError);
});

test("a step whose `do` the harness does not know is refused, naming the pointer", () => {
  const raw = withPlay((play) => {
    (play["steps"] as Record<string, unknown>[])[2]!["do"] = "craft";
  });
  refusedAt(raw, "/steps/1/steps/2/do");
});

test("a step of a kind the harness does not know is refused as an unknown action", () => {
  const raw = fixture();
  (raw["steps"] as Record<string, unknown>[])[1] = { action: "perform", pursuers: [] };
  refusedAt(raw, "/steps/1/action");
});

test("a field the input does not take is refused", () => {
  refusedAt(
    withPlay((play) => {
      (play["steps"] as Record<string, unknown>[])[2]!["held"] = true;
    }),
    "/steps/1/steps/2/held",
  );
  refusedAt(
    withPlay((play) => {
      play["extra"] = 1;
    }),
    "/steps/1/extra",
  );
});

test("a field the input needs is required: an act with no stance is no input", () => {
  refusedAt(
    withPlay((play) => {
      delete (play["steps"] as Record<string, unknown>[])[4]!["stand"];
    }),
    "/steps/1/steps/4/stand",
  );
});

test("a grant with no result is refused: a look is never granted, and an act is granted only with a yields", () => {
  refusedAt(
    withPlay((play) => {
      (play["steps"] as Record<string, unknown>[])[1]!["granted"] = true;
    }),
    "/steps/1/steps/1/granted",
  );
  refusedAt(
    withPlay((play) => {
      delete (play["steps"] as Record<string, unknown>[])[11]!["yields"];
    }),
    "/steps/1/steps/11/granted",
  );
});

test("a premise that is not a SHA-256 digest, a play id that is not one and a window of zero are refused", () => {
  refusedAt(withPlay((p) => void (p["premise"] = "abc")), "/steps/1/premise");
  refusedAt(withPlay((p) => void (p["play"] = "the-blade")), "/steps/1/play");
  refusedAt(withPlay((p) => void (p["within"] = 0)), "/steps/1/within");
});

test("a play names exactly one of an objective and a trigger, and the terms of its grant pair up", () => {
  refusedAt(withPlay((p) => void (p["for"] = { objective: "obj/a", trigger: "trigger/a" })), "/steps/1/for");
  refusedAt(
    withPlay((p) => void ((p["grant"] as Record<string, unknown>)["after"] = [])),
    "/steps/1/grant/after",
  );
  const trig = parseCriticalPath(withPlay((p) => void (p["for"] = { trigger: "trigger/the-bell" })));
  assert.deepEqual(playOf(trig).for, { trigger: "trigger/the-bell" });
});

test("a yields keeps the keys a command cannot carry, named", () => {
  const raw = withPlay((play) => {
    (play["steps"] as Record<string, unknown>[])[6]!["yields"] = {
      item: "minecraft:bucket",
      name: "The Tide Bucket",
      enchantments: { "minecraft:unbreaking": 1 },
    };
  });
  const y = playYields(playOf(parseCriticalPath(raw)))[0]!;
  assert.deepEqual(y.beyond, ["name", "enchantments"]);
  refusedAt(
    withPlay((play) => {
      (play["steps"] as Record<string, unknown>[])[6]!["yields"] = { item: "minecraft:bucket", bogus: 1 };
    }),
    "/steps/1/steps/6/yields/bogus",
  );
});

test("the play's commands: the move to its transport, each hand-over, the engine's own function as the bot", () => {
  const play = playOf(parseCriticalPath(fixture()));
  assert.equal(playMoveCommand(play), "/tp @s 10.5 64 12.5");
  assert.equal(playGiveCommand(playYields(play)[0]!), "/give @s minecraft:water_bucket 1");
  assert.equal(
    playGrantCommand(play),
    "/execute as @s at @s run function gallery:complete_the_blade_strikes",
  );
});

const answered = { answered: true, lines: [] as string[] };

test("a play is granted only when every given term held, and a given that does not hold is red", () => {
  const play = playOf(parseCriticalPath(fixture()));
  const ok = playVerdict(play, [true], [], [true], answered, [true]);
  assert.equal(ok.passed, true);
  assert.equal(ok.granted, true);
  assert.equal(ok.performed, false);
  assert.equal(ok.grantedSteps, 2);
  assert.equal(ok.steps, 14);
  const shut = playVerdict(play, [false], [], [], { answered: false, lines: [] }, []);
  assert.equal(shut.passed, false);
  assert.match(shut.detail, /given, in front of the play: .*dw\.f_met_smith.* does not hold/);
  const unread = playVerdict(play, [undefined], [], [], { answered: false, lines: [] }, []);
  assert.match(unread.detail, /unread/);
});

test("a granted play whose after-term does not hold is red, and so is one whose before-term already did", () => {
  const play = playOf(parseCriticalPath(fixture()));
  const stuck = playVerdict(play, [true], [], [true], answered, [false]);
  assert.equal(stuck.passed, false);
  assert.match(stuck.detail, /after the act: .*dw\.o_blade.* does not hold/);
  const early = playVerdict(play, [true], [], [false], answered, [true]);
  assert.equal(early.passed, false);
  assert.match(early.detail, /before the act/);
  const silent = playVerdict(play, [true], [], [true], { answered: false, lines: [] }, [true]);
  assert.match(silent.detail, /never closed/);
  const refused = playVerdict(play, [true], ["`/give @s x 1`: Unknown item"], [], { answered: false, lines: [] }, []);
  assert.equal(refused.passed, false);
  assert.match(refused.detail, /the server refused/);
});

test("a stack the command cannot carry is named in the result, never dropped silently", () => {
  const raw = withPlay((play) => {
    (play["steps"] as Record<string, unknown>[])[6]!["yields"] = { item: "minecraft:bucket", name: "The Tide Bucket" };
  });
  const play = playOf(parseCriticalPath(raw));
  const result = playVerdict(play, [true], [], [true], answered, [true]);
  assert.deepEqual(result.bare, ["minecraft:bucket: name"]);
});

// ---- the executor method, against a bench with the server's four answers ----

interface Bench {
  asked: string[];
  sent: string[];
  results: PlayResult[];
  markerArrivals: Map<string, number>;
  grantedArrivals: Map<string, number>;
  askTerm(t: { objective: string; negate: boolean }): Promise<boolean | undefined>;
  refusalOf(command: string): Promise<string | undefined>;
  bracketed(commands: readonly string[]): Promise<{ answered: boolean; lines: string[] }>;
  playResults: PlayResult[];
}

/** A bench whose `askTerm` answers from `holds`, by objective and polarity. */
function bench(holds: (objective: string, negate: boolean, nth: number) => boolean | undefined, onGrant?: () => void): Bench {
  const seen = new Map<string, number>();
  const b: Bench = {
    asked: [],
    sent: [],
    results: [],
    markerArrivals: new Map(),
    grantedArrivals: new Map(),
    playResults: [],
    async askTerm(t) {
      const key = `${t.objective}/${t.negate}`;
      const n = seen.get(key) ?? 0;
      seen.set(key, n + 1);
      b.asked.push(key);
      return holds(t.objective, t.negate, n);
    },
    async refusalOf(command) {
      b.sent.push(command);
      return undefined;
    },
    async bracketed(commands) {
      b.sent.push(...commands);
      onGrant?.();
      return { answered: true, lines: [] };
    },
  };
  return b;
}

async function granting(b: Bench, play: PlayStep): Promise<unknown> {
  try {
    await playMethods.play.call(b as never, play);
    return undefined;
  } catch (e) {
    return e;
  }
}

test("the executor grants a play whole: given, move, hand-overs, then the function, then the after term", { timeout: 20_000 }, async () => {
  const play = playOf(parseCriticalPath(fixture()));
  // The objective is incomplete before the function runs and complete after it.
  let ran = false;
  const b = bench((objective, negate) => (objective === "dw.o_blade" ? ran !== negate : true), () => (ran = true));
  assert.equal(await granting(b, play), undefined);
  assert.deepEqual(b.sent, [
    "/tp @s 10.5 64 12.5",
    "/give @s minecraft:water_bucket 1",
    "/give @s minecraft:milk_bucket 1",
    "/execute as @s at @s run function gallery:complete_the_blade_strikes",
  ]);
  assert.equal(b.playResults.length, 1);
  assert.equal(b.playResults[0]!.passed, true);
  assert.equal(b.playResults[0]!.performed, false);
});

test("the executor fails the step when a given term does not hold on the server, and sends nothing", { timeout: 20_000 }, async () => {
  const play = playOf(parseCriticalPath(fixture()));
  const b = bench((objective) => objective !== "dw.f_met_smith");
  const err = await granting(b, play);
  assert.ok(err instanceof Error);
  assert.match(err.message, /given, in front of the play/);
  assert.deepEqual(b.sent, [], "no move, no hand-over and no function ran");
  assert.equal(b.playResults[0]!.passed, false);
});

test("the executor fails the step when the after term does not hold once the function has run", { timeout: 20_000 }, async () => {
  const play = playOf(parseCriticalPath(fixture()));
  // The function runs and the objective never completes.
  const b = bench((objective, negate) => (objective === "dw.o_blade" ? negate : true));
  const err = await granting(b, play);
  assert.ok(err instanceof Error);
  assert.match(err.message, /after the act/);
  assert.equal(b.sent.at(-1), "/execute as @s at @s run function gallery:complete_the_blade_strikes");
});

test("a grant that broadcast a trigger's marker is not owed again by the when step that waits on it", { timeout: 20_000 }, async () => {
  const raw = withPlay((p) => void (p["for"] = { trigger: "trigger/the-bell" }));
  const play = playOf(parseCriticalPath(raw));
  let ran = false;
  const b = bench((objective, negate) => (objective === "dw.o_blade" ? ran !== negate : true), () => {
    ran = true;
    b.markerArrivals.set("trigger/the-bell", (b.markerArrivals.get("trigger/the-bell") ?? 0) + 1);
  });
  b.markerArrivals.set("trigger/the-bell", 2); // performed twice already, by hand
  assert.equal(await granting(b, play), undefined);
  assert.equal(b.markerArrivals.get("trigger/the-bell"), 3);
  assert.equal(b.grantedArrivals.get("trigger/the-bell"), 1);
});

test("the when step on a trigger the grant already fired passes at once on a performance past the first", { timeout: 20_000 }, async () => {
  // The verification spec-0147 §9 owes: `when`'s wait counts fresh arrivals from
  // the count at its own start, so a marker the grant broadcast just before it is
  // not fresh — and without the baseline the second performance would wait the
  // whole objective window for a marker that has already come.
  const trigger = "trigger/the-bell";
  const fake = {
    markerArrivals: new Map([[trigger, 3]]), // two earlier arrivals and the grant's
    grantedArrivals: new Map([[trigger, 1]]),
    triggerPerformances: new Map([[trigger, 1]]), // performed once: this is the second
    completedObjectives: new Map<string, number>(),
    currentStep: 5,
    stepRaceWaitMs: 0,
    requireBot: () => ({ inventory: { items: () => [] } }),
    async waitFor(pred: () => boolean): Promise<boolean> {
      return pred();
    },
  };
  await whenMethods.when.call(fake as never, {
    action: "when",
    trigger,
    items: [],
    hand: null,
    sets: [],
  });
  assert.equal(fake.triggerPerformances.get(trigger), 2);
  assert.equal(fake.grantedArrivals.has(trigger), false, "the grant's arrival is counted once");
  // The same step with no grant before it still owes a fresh arrival and times out.
  const ungranted = { ...fake, markerArrivals: new Map([[trigger, 3]]), grantedArrivals: new Map(), triggerPerformances: new Map([[trigger, 1]]) };
  await assert.rejects(
    () => whenMethods.when.call({ ...ungranted, waitFor: async () => false } as never, { action: "when", trigger, items: [], hand: null, sets: [] }),
    /performance 2 broadcast no fresh marker/,
  );
});

test("the when step on an objective a grant already completed is tolerated: it completed before its own step", async () => {
  const objective = "obj/the-blade-strikes";
  const fake = {
    completedObjectives: new Map([[objective, 3]]),
    currentStep: 4,
    stepRaceWaitMs: 0,
    requireBot: () => ({}),
    async waitFor(): Promise<boolean> {
      throw new Error("a completed objective is not waited for");
    },
  };
  await objectiveMethods.awaitObjectiveMarker.call(fake as never, objective, "when");
});

test("the arrivals baseline sits the grant's arrivals below the count, and never below zero", () => {
  assert.equal(arrivalsBaseline(3, 1), 2);
  assert.equal(arrivalsBaseline(0, 2), 0);
  assert.equal(arrivalsBaseline(4, 0), 4);
});

// ---- the sequencer and the run report ----

test("a path with a play step against an executor that cannot grant one fails, never skips", async () => {
  const path = parseCriticalPath(fixture());
  const noop = async (): Promise<void> => {};
  const executor = {
    selectClass: noop,
    talkTo: noop,
    reach: noop,
    kill: noop,
    collect: noop,
    interact: noop,
    fireTrigger: noop,
    when: noop,
    assertComplete: noop,
  };
  await assert.rejects(runSequence(path, executor as never), /cannot grant a play/);
});

test("a play step stands for no objective: it does not move the beat the campaign completes at", async () => {
  const path = parseCriticalPath(fixture());
  validateStepOrder(path.steps);
  const calls: string[] = [];
  const noop = async (): Promise<void> => {};
  await runSequence(path, {
    selectClass: noop,
    talkTo: noop,
    reach: noop,
    kill: noop,
    collect: noop,
    interact: noop,
    fireTrigger: noop,
    async play(s: PlayStep) {
      calls.push(`play ${s.play}`);
    },
    async when() {
      calls.push("when");
    },
    async assertComplete() {
      calls.push("assert-complete");
    },
  } as never);
  assert.deepEqual(calls, ["play play/the-blade-strikes", "when", "assert-complete"]);
});

test("the run report states plays granted and performed, zero included, and lists each granted play with its premise", () => {
  const none = new RunReport("gallery", "normal").toJSON()["plays"];
  assert.deepEqual(none, { granted: 0, performed: 0, rows: [] });

  const play = playOf(parseCriticalPath(fixture()));
  const result = playVerdict(play, [true], [], [true], answered, [true]);
  const r = new RunReport("gallery", "normal");
  r.recordPlays([result]);
  const plays = r.toJSON()["plays"] as { granted: number; performed: number; rows: Record<string, unknown>[] };
  assert.equal(plays.granted, 1);
  assert.equal(plays.performed, 0);
  assert.equal(plays.rows[0]!["play"], "play/the-blade-strikes");
  assert.equal(plays.rows[0]!["premise"], "a3".repeat(32));
  assert.equal(plays.rows[0]!["granted"], true);
  assert.equal(plays.rows[0]!["performed"], false);
  assert.equal(plays.rows[0]!["passed"], true);
});

// The path the compiler writes (spec-0147 round 6): `crates/delvec/tests/it/play_proof.rs`
// holds this fixture to the build's own `critical-path.json`, byte for byte, so the
// parser here reads a step the compiler wrote, unchanged.
const BUILT = new URL("./fixtures/critical-path-format-22-built.json", import.meta.url);

test("a play step the compiler wrote is read by the parser unchanged", () => {
  const raw = JSON.parse(readFileSync(BUILT, "utf8"));
  assert.equal(raw.format_version, CRITICAL_PATH_FORMAT_VERSION);
  const path = parseCriticalPath(raw);
  const i = path.steps.findIndex((s) => s.action === "play");
  assert.ok(i >= 0, "the built path holds a play step");
  const play = path.steps[i] as PlayStep;
  assert.equal(path.steps[i + 1]?.action, "when", "the play stands in front of the `when` step it is for");
  assert.match(play.premise, /^[0-9a-f]{64}$/);
  assert.deepEqual(play.for, { objective: "obj/exit" });
  assert.deepEqual(
    play.steps.map((s) => s.do),
    ["go", "look", "hold", "use-block", "wait"],
  );
  assert.ok(play.steps.filter((s) => s.do !== "hold" && s.do !== "wait").every((s) => s.stand !== undefined));
});
