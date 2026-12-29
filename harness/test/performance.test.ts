// spec-0150 §15 round 4: the path under the performer.
//
// Round 3's committed paths — the ones a `delvec` build wrote — walked step by step
// over the scripted client and server of `perform-rig.ts`: every `perform` step
// made by the one performer and passed on its oracles, the markers the scripted
// content answers with arriving after the step's last input. Then one play failed
// each way a run can fail it, every step after the failed one recorded as not
// made, and the run report's records counted from the path's own steps.

import { test } from "node:test";
import assert from "node:assert/strict";
import { runSequence } from "../src/sequencer.ts";
import { readFileSync } from "node:fs";

import { parseCriticalPath, type Oracle, type PerformStep, type Step } from "../src/critical-path.ts";
import type { GateTerm } from "../src/death-loop.ts";
import { freshState, INPUT_KINDS, type Input } from "../src/input.ts";
import { perform } from "../src/executor/perform.ts";
import { performanceSections, runPerform, type PerformHost, type PerformRecord } from "../src/performance.ts";
import { rig, type Server } from "./perform-rig.ts";

const FIXTURES = [
  "critical-path-format-25-built.json",
  "world-path-1-format-25-built.json",
  "critical-path-format-25-play.json",
] as const;

function load(name: string): readonly Step[] {
  return parseCriticalPath(JSON.parse(readFileSync(new URL(`./fixtures/${name}`, import.meta.url), "utf8"))).steps;
}

/** Every item a step of the fixtures holds, in the hotbar, one stack each. */
function itemsOf(steps: readonly Step[]): string[] {
  const out = new Set<string>();
  for (const s of steps) if (s.action === "perform") for (const i of s.steps) if (i.match !== undefined) out.add(i.match);
  return [...out];
}

/** What a run of the scripted content plants: the given that does not hold, the yield that does not come, the marker never sent. */
interface Plant {
  readonly given?: boolean;
  /** The given comes true only once the server's clock has passed this tick. */
  readonly givenFrom?: number;
  readonly noYield?: boolean;
  readonly noOutcome?: boolean;
  readonly walkStops?: string;
}

/**
 * A scripted run of perform steps: one client and server for the whole path,
 * the body a step acts on standing where the step says, the yield of a use
 * handed by the server, and every oracle's marker answered after the step's
 * last input — or, planted, not.
 */
function scriptedRun(steps: readonly Step[], plant: Plant = {}) {
  let target: Input["target"] | undefined;
  const answered = new Map<string, number>();
  const arrivals = new Map<string, number>();
  let index = 0;
  let current: PerformStep | undefined;
  const r = rig({
    blocks: steps.flatMap((s) =>
      s.action === "perform" ? s.steps.flatMap((i) => (i.do === "use-block" && i.target !== undefined ? ["cell" in i.target ? i.target.cell : "tile" in i.target ? i.target.tile : []] : [])) : [],
    ) as never,
    bodies: () => {
      const t = target;
      if (t === undefined || !("body" in t)) return [];
      const [lo, hi] = [t.box.lo, t.box.hi];
      return [
        {
          hitbox: { id: 41, name: t.kind.replace(/^minecraft:/, ""), position: { x: t.at[0], y: t.at[1], z: t.at[2] }, width: hi[0] - lo[0], height: hi[1] - lo[1] },
          uuid: "u-body",
          type: t.kind.replace(/^minecraft:/, ""),
        },
      ];
    },
    ...(plant.walkStops === undefined ? {} : { walkStops: plant.walkStops }),
    onWrite: (name: string, _params: Record<string, unknown>, server: Server) => {
      // The scripted content: a use on a body that yields hands its stack.
      if (name !== "use_entity" || plant.noYield) return;
      const y = current?.steps.find((i) => i.yields !== undefined)?.yields;
      if (y === undefined) return;
      const free = server.inventory.findIndex((x) => x === null);
      server.inventory[free] = { item: y.item, count: y.count };
    },
  });
  itemsOf(steps).forEach((m, k) => (r.server.hotbar[k] = { item: m, count: 64 }));
  r.server.selected = 8;
  const state = freshState();
  const markers = (o: Oracle): string => ("complete" in o ? o.complete : "expired" in o ? o.expired : "fired" in o ? o.fired : "holds");
  let tick = 0;
  const host: PerformHost = {
    make: async (input: Input) => {
      target = input.target;
      return perform(r.ctx, input, state);
    },
    askTerm: async (_t: GateTerm) => !((plant.given || tick < (plant.givenFrom ?? 0)) && current !== undefined && "play" in current.of && current.given.includes(_t)) && (plant.noOutcome ? !current?.passes.some((o) => "holds" in o && o.holds.includes(_t)) : true),
    arrivals: (t) => arrivals.get(t) ?? 0,
    completedAt: (o) => (current?.passes.some((p) => "expired" in p && p.expired === o) ? undefined : answered.get(o)),
    expiredAt: (o) => answered.get(o),
    waitFor: async (pred) => pred(),
    gameTick: async () => (tick += 30),
    atStance: async () => {},
    fight: async () => undefined,
    afterInputs: async () => {
      if (plant.noOutcome || current === undefined) return;
      for (const o of current.passes) {
        answered.set(markers(o), index);
        if ("fired" in o) arrivals.set(o.fired, (arrivals.get(o.fired) ?? 0) + 1);
      }
    },
    owed: new Map(),
    timing: { oracleMs: 1, flightMs: 1, expireMs: () => 1 },
    log: () => {},
  };
  return {
    r,
    async walk(): Promise<PerformRecord[]> {
      const out: PerformRecord[] = [];
      for (const [i, s] of steps.entries()) {
        if (s.action !== "perform") continue;
        current = s;
        index = i;
        out.push(await runPerform(host, s, i));
      }
      return out;
    },
  };
}

test("round 3's built paths, walked over a scripted server: every perform step passes", async () => {
  const lines: string[] = [];
  let performs = 0;
  let inputs = 0;
  const kinds = new Set<string>();
  for (const f of FIXTURES) {
    const steps = load(f);
    const records = await scriptedRun(steps).walk();
    for (const rec of records) {
      assert.equal(rec.verdict, "performed", `${f} steps/${rec.index}: ${JSON.stringify(rec.finding)}`);
      for (const row of rec.steps) {
        assert.notEqual(row.ends, "failed");
        assert.notEqual(row.ends, "not-made");
        kinds.add(row.do);
      }
      performs += 1;
      inputs += rec.steps.length;
    }
    const sections = performanceSections(steps, records);
    assert.equal(sections.verbs.failed + sections.plays.failed, 0);
    lines.push(`${f}: ${sections.line}`);
  }
  process.stdout.write(`perform walk: ${performs} perform step(s), ${inputs} input(s), kinds made ${[...kinds].sort().join(", ")}\n${lines.join("\n")}\n`);
  assert.ok(performs > 0 && inputs > 0);
});

/** The play fixture's own play, failed by a plant. */
async function playFailed(plant: Plant): Promise<PerformRecord> {
  const steps = load("critical-path-format-25-play.json");
  const records = await scriptedRun(steps, plant).walk();
  const play = records.find((r) => "play" in r.of)!;
  return play;
}

test("a play fails by name: given, leg, yield and outcome, each red on its planted cause and the steps after it not made", async () => {
  const clean = await playFailed({});
  assert.equal(clean.verdict, "performed", JSON.stringify(clean.finding));
  assert.equal(clean.outcome.held, true);
  assert.equal(clean.outcome.within, 20);
  assert.ok(clean.outcome.firstTrueTick !== undefined);

  const given = await playFailed({ given: true });
  assert.equal(given.finding?.class, "given");
  assert.equal(given.finding?.judges, "the compiler's output");
  assert.ok(given.steps.every((s) => s.ends === "not-made"), "no input is made in front of a given that does not hold");
  assert.match(given.finding!.says, /does not hold after 12\d\d game tick\(s\) of waiting/);

  // A scene the step before started is still playing: the given is on its way.
  const late = await playFailed({ givenFrom: 600 });
  assert.equal(late.verdict, "performed", JSON.stringify(late.finding));
  const never = await playFailed({ givenFrom: 5000 });
  assert.equal(never.finding?.class, "given", "the wait has an end");

  const leg = await playFailed({ walkStops: "no path past [3,65,5]" });
  assert.equal(leg.finding?.class, "leg");
  assert.equal(leg.finding?.step, 0);
  assert.match(leg.finding!.says, /steps\/0: go .*no path past/);
  assert.deepEqual(leg.steps.map((s) => s.ends), ["failed", "not-made", "not-made", "not-made", "not-made"]);

  const outcome = await playFailed({ noOutcome: true });
  assert.equal(outcome.finding?.class, "outcome");
  assert.equal(outcome.finding?.judges, "a campaign's content");
  // Named at the play's last step, the one the condition was awaited after.
  assert.equal(outcome.finding?.step, outcome.steps.length - 1);
  assert.match(outcome.finding!.says, /every input was made; inputs only steps\/3 use-block received/);
  assert.match(outcome.finding!.says, /`dw\.c_raced` of #party still false/);
  assert.ok(outcome.steps.every((s) => s.ends !== "not-made" && s.ends !== "failed"));
});

test("a use whose yield the server never hands fails as yield, naming the step", async () => {
  const steps = load("critical-path-format-25-built.json");
  const records = await scriptedRun(steps, { noYield: true }).walk();
  const scoop = records.find((r) => "verb" in r.of && r.of.verb === "collect")!;
  assert.equal(scoop.verdict, "failed");
  assert.equal(scoop.finding?.class, "yield");
  assert.equal(scoop.finding?.step, 1);
  assert.match(scoop.finding!.says, /steps\/1: use-body minecraft:water_bucket: the step did not leave 1 minecraft:axolotl_bucket/);
  assert.equal(scoop.finding?.judges, "the compiler's output", "a verb's content is the engine's own (§6.1)");
});

test("a shot's look and held use are made again until its oracle passes, up to its tries", async () => {
  const steps = load("critical-path-format-25-built.json");
  const shot = steps.find((s): s is PerformStep => s.action === "perform" && s.tries > 1)!;
  assert.equal(shot.tries, 20);
  const made: string[] = [];
  let passAfter = 3;
  const host = {
    make: async (input: Input) => {
      made.push(input.do);
      if (input.do === "use-item") passAfter -= 1;
      return { do: input.do, ends: "received" as const };
    },
    askTerm: async () => true,
    arrivals: () => 0,
    completedAt: () => (passAfter <= 0 ? 1 : undefined),
    expiredAt: () => undefined,
    waitFor: async (pred: () => boolean) => pred(),
    gameTick: async () => 0,
    atStance: async () => {},
    fight: async () => undefined,
    afterInputs: async () => {},
    owed: new Map(),
    timing: { oracleMs: 1, flightMs: 1, expireMs: () => 1 },
    log: () => {},
  } satisfies PerformHost;
  const rec = await runPerform(host, shot, 17);
  assert.equal(rec.verdict, "performed");
  assert.equal(rec.makings, 3);
  assert.deepEqual(made, ["go", "hold", "look", "use-item", "look", "use-item", "look", "use-item"]);
  // Never more than its tries: an arrow that never lands fails as outcome.
  passAfter = Infinity;
  made.length = 0;
  const spent = await runPerform(host, shot, 17);
  assert.equal(spent.finding?.class, "outcome");
  assert.equal(made.filter((d) => d === "use-item").length, 20);
});

test("a verb's step waits for its given, and a trigger that fires as the last of it comes is its own", async () => {
  const term: GateTerm = { objective: "dw.f_slipped", holder: "#party", min: 1, max: null, negate: false } as unknown as GateTerm;
  const when: PerformStep = { action: "perform", of: { verb: "when", id: "trigger/bell" }, given: [term], steps: [], passes: [{ fired: "trigger/bell" }], tries: 1 };
  const press: PerformStep = { ...when, of: { verb: "interact", id: "obj/shoulder" }, steps: [{ do: "wait", granted: false, for: 2 }], passes: [{ complete: "obj/shoulder" }] };
  let tick = 0;
  let pressedAt: number | undefined;
  const slipped = (): boolean => tick >= 122;
  const host = {
    make: async (input: Input) => {
      pressedAt ??= tick;
      return { do: input.do, ends: "performed" as const };
    },
    askTerm: async () => slipped(),
    arrivals: () => (slipped() ? 5 : 4),
    completedAt: () => (pressedAt !== undefined && pressedAt >= 122 ? 1 : undefined),
    expiredAt: () => undefined,
    waitFor: async (pred: () => boolean) => pred(),
    gameTick: async () => (tick += 5),
    atStance: async () => {},
    fight: async () => undefined,
    afterInputs: async () => {},
    owed: new Map<string, number>(),
    timing: { oracleMs: 1, flightMs: 1, expireMs: () => 1 },
    log: () => {},
  } satisfies PerformHost;
  assert.equal((await runPerform(host, press, 1)).verdict, "performed", "the press waits for the slip");
  assert.ok(pressedAt !== undefined && pressedAt >= 122);
  tick = 0;
  assert.equal((await runPerform(host, when, 2)).verdict, "performed", "the firing during the wait is the step's own");
});

test("a fired oracle is owed the arrivals the play in front of it brought, and an expired one fails when the objective completes", async () => {
  const play: PerformStep = {
    action: "perform",
    of: { play: "play/ring", premise: "a".repeat(64), for: { trigger: "trigger/bell" } },
    given: [],
    steps: [{ do: "wait", granted: false, for: 2 }],
    passes: [],
    tries: 1,
  };
  const when: PerformStep = { action: "perform", of: { verb: "when", id: "trigger/bell" }, given: [], steps: [], passes: [{ fired: "trigger/bell" }], tries: 1 };
  let bells = 4;
  const owed = new Map<string, number>();
  const host = {
    make: async (input: Input) => {
      bells += 1; // the play rings the bell
      return { do: input.do, ends: "performed" as const };
    },
    askTerm: async () => true,
    arrivals: () => bells,
    completedAt: (o: string) => (o === "obj/lapse" ? 3 : undefined),
    expiredAt: () => undefined,
    waitFor: async (pred: () => boolean) => pred(),
    gameTick: async () => 0,
    atStance: async () => {},
    fight: async () => undefined,
    afterInputs: async () => {},
    owed,
    timing: { oracleMs: 1, flightMs: 1, expireMs: () => 1 },
    log: () => {},
  } satisfies PerformHost;
  assert.equal((await runPerform(host, play, 2)).verdict, "performed");
  assert.equal((await runPerform(host, when, 3)).verdict, "performed", "the ring the play brought is the when step's own");
  assert.equal(owed.size, 0, "and is owed once");
  assert.equal((await runPerform(host, when, 4)).finding?.class, "outcome", "a second when on the bell needs a fresh ring");
  // A trigger that fires once in a world: the ring this run already heard is
  // the one the step waits for. One the run never heard still fails it.
  const once: PerformStep = { ...when, passes: [{ fired: "trigger/bell", once: true }] };
  assert.equal((await runPerform(host, once, 4)).verdict, "performed", "a marker heard earlier in the run");
  bells = 0;
  const silent = await runPerform(host, once, 4);
  assert.equal(silent.finding?.class, "outcome", "no marker heard at all");
  assert.match(silent.finding!.says, /no marker of trigger\/bell arrived/);
  const lapse: PerformStep = { action: "perform", of: { verb: "expire", id: "obj/lapse" }, given: [], steps: [], passes: [{ expired: "obj/lapse", within: 40 }], tries: 1 };
  const red = await runPerform(host, lapse, 5);
  assert.equal(red.finding?.class, "outcome");
  assert.match(red.finding!.says, /obj\/lapse completed — the step was to let it lapse/);
});

test("the report's records are counted from the path's own steps; a step the run never reached counts its inputs not made", async () => {
  const steps = load("critical-path-format-25-play.json");
  const records = await scriptedRun(steps).walk();
  const all = performanceSections(steps, records);
  assert.equal(all.plays.on_path, 1);
  assert.equal(all.plays.performed + all.plays.failed, all.plays.on_path);
  assert.equal(all.plays.rows.length, 1);
  const row = all.plays.rows[0]!;
  // The keys the staging gate reads (spec-0150 §6.2).
  for (const k of ["play", "premise", "verdict", "steps", "outcome"]) assert.ok(k in row, k);
  assert.equal(row["verdict"], "performed");
  assert.ok(!JSON.stringify(all).includes('"granted":1') && !("granted" in all.plays), "no key says granted for a whole play");
  assert.deepEqual(Object.keys(all.inputs.by_kind), [...INPUT_KINDS]);
  assert.equal(
    all.inputs.performed + all.inputs.received + all.inputs.sent + all.inputs.granted + all.inputs.failed + all.inputs.not_made,
    all.inputs.steps,
  );
  assert.match(all.line, /^input binding: 5 input\(s\) of 2 perform step\(s\) — .*; plays: 1 performed of 1 on the path; verbs: 1 performed of 1; 0 game tick\(s\) waited in front of 0 play\(s\) for what the steps before them started$/);
  // A run that stopped before the play: its inputs are not made, and it is untraversed.
  const none = performanceSections(steps, []);
  assert.equal(none.inputs.not_made, 5);
  assert.equal(none.plays.performed + none.plays.failed, 0);
  assert.equal(none.plays.on_path, 1);
});

/** A step whose condition the content counts: true once `met` says so. The clock moves 10 ticks a reading. */
function countedHost(met: (brought: number) => boolean, members: readonly string[] | undefined) {
  let tick = 0;
  let brought = 0;
  const asked: string[] = [];
  const host: PerformHost = {
    make: async (input: Input) => ({ do: input.do, ends: "performed" as const }),
    askTerm: async () => met(brought),
    arrivals: () => 0,
    completedAt: () => undefined,
    expiredAt: () => undefined,
    waitFor: async (pred) => pred(),
    gameTick: async () => (tick += 10),
    atStance: async () => {},
    fight: async () => undefined,
    afterInputs: async () => {},
    ...(members === undefined
      ? {}
      : {
          bringParty: async (play: string) => {
            asked.push(`${play}@${tick}`);
            brought += members.length;
            return members;
          },
        }),
    owed: new Map(),
    timing: { oracleMs: 1, flightMs: 1, expireMs: () => 1 },
    log: () => {},
  };
  return { host, asked };
}

test("a play that needs everybody brings the members once, after the walker's whole time alone, and is named", async () => {
  const term = { objective: "dw.c_aboard", holder: "#party", min: 1, max: 1, negate: false };
  const aboard: PerformStep = {
    action: "perform",
    of: { play: "play/aboard", premise: "a".repeat(64), for: { trigger: "trigger/cast-off" } },
    given: [],
    steps: [{ do: "go", granted: false, stand: [1, 64, 1] }],
    passes: [{ holds: [term], within: 120 }],
    tries: 1,
  };
  const three = ["party_idle", "party_late", "party_away"];
  const every = countedHost((n) => n === 3, three);
  const rec = await runPerform(every.host, aboard, 0);
  assert.equal(rec.verdict, "performed");
  assert.deepEqual(rec.brought, three);
  assert.equal(every.asked.length, 1);
  assert.ok(Number(every.asked[0]!.split("@")[1]) > 120, `the walker had its whole time first: ${every.asked[0]}`);
  assert.deepEqual(performanceSections([aboard], [rec]).plays.rows[0]!["needs_everybody"], three);
  // False for everybody: red, and the members were brought once.
  const never = countedHost(() => false, three);
  const red = await runPerform(never.host, aboard, 0);
  assert.equal(red.finding?.class, "outcome");
  assert.match(red.finding!.says, /with party_idle, party_late, party_away brought to the walker's place/);
  assert.equal(never.asked.length, 1);
  // Met by the walker alone: nobody is brought and nothing is named.
  const alone = countedHost(() => true, three);
  const own = await runPerform(alone.host, aboard, 0);
  assert.equal(own.verdict, "performed");
  assert.deepEqual(alone.asked, []);
  assert.equal(performanceSections([aboard], [own]).plays.rows[0]!["needs_everybody"], undefined);
  // A run walked alone, a party with nobody present, and a verb's step stay red as they are.
  assert.equal((await runPerform(countedHost(() => false, undefined).host, aboard, 0)).verdict, "failed");
  assert.equal((await runPerform(countedHost(() => false, []).host, aboard, 0)).verdict, "failed");
  const verb = countedHost((n) => n === 3, three);
  assert.equal((await runPerform(verb.host, { ...aboard, of: { verb: "reach", id: "obj/deck" } }, 0)).verdict, "failed");
  assert.deepEqual(verb.asked, [], "no walk brings a member");
});

test("a play waits out what is left of what the steps before it started, each wait named, and never past what the path states", async () => {
  const play = (runsOut: PerformStep["runsOut"]): PerformStep => ({
    action: "perform",
    of: { play: "play/door", premise: "a".repeat(64), for: { objective: "obj/three" } },
    given: [],
    steps: [{ do: "wait", granted: false, for: 2 }],
    passes: [],
    tries: 1,
    ...(runsOut === undefined ? {} : { runsOut }),
  });
  let tick = 1000;
  let still = false;
  let clock = 0;
  const madeAt: number[] = [];
  const log: string[] = [];
  const ended = new Map([
    [3, { tick: 400, label: "when obj/first" }],
    [7, { tick: 990, label: "when obj/fish" }],
  ]);
  const host = {
    make: async (input: Input) => {
      madeAt.push(tick);
      return { do: input.do, ends: "performed" as const };
    },
    askTerm: async () => true,
    arrivals: () => 0,
    completedAt: () => undefined,
    expiredAt: () => undefined,
    waitFor: async (_pred: () => boolean, ms: number) => {
      clock += ms;
      if (!still) tick += Math.ceil(ms / 50);
      return false;
    },
    gameTick: async () => tick,
    endedAt: (i: number) => ended.get(i),
    atStance: async () => {},
    fight: async () => undefined,
    afterInputs: async () => {},
    owed: new Map<string, number>(),
    timing: { oracleMs: 1, flightMs: 1, expireMs: () => 1, now: () => clock },
    log: (l: string) => void log.push(l),
  } satisfies PerformHost;
  // Step 3's scene is long over; step 7's has 110 of its 120 ticks left.
  const rec = await runPerform(host, play([{ step: 3, ticks: 500 }, { step: 7, ticks: 120 }]), 8);
  assert.equal(rec.verdict, "performed");
  assert.equal(rec.waited, 110);
  assert.deepEqual(madeAt, [1110], "the first input is made on the tick the path states, no later");
  assert.deepEqual(log.filter((l) => l.includes("waits")), [
    "[perform] play/door: waits 110 game tick(s) for what step 7 (when obj/fish) started; the build has it run out 120 tick(s) after that step",
  ]);
  // Nothing stated, nothing waited.
  const none = await runPerform(host, play(undefined), 8);
  assert.equal(none.waited, undefined);
  // A step whose end was never read, and a clock that stands still, are red by name.
  const unread = await runPerform(host, play([{ step: 5, ticks: 40 }]), 8);
  assert.equal(unread.finding?.class, "given");
  assert.match(unread.finding!.says, /what step 5 started, and the tick it ended at was never read/);
  still = true;
  ended.set(7, { tick, label: "when obj/fish" });
  const frozen = await runPerform(host, play([{ step: 7, ticks: 120 }]), 8);
  assert.equal(frozen.finding?.class, "given");
  assert.match(frozen.finding!.says, /clock stood at tick 1110 for 60 s while waiting for what step 7 \(when obj\/fish\) started/);
  assert.equal(madeAt.length, 2, "neither made an input");
});

test("the run times the end of each step a later play waits for, after its scene, and refuses an executor that cannot", async () => {
  const steps = [
    { action: "select-class", class: "class/a", command: "/trigger dw.class set 1" },
    { action: "perform", of: { verb: "reach", id: "obj/fish" }, given: [], steps: [], passes: [{ complete: "obj/fish" }], tries: 1, cutsceneSeconds: 3 },
    { action: "perform", of: { play: "play/door", premise: "a".repeat(64), for: { objective: "obj/three" } }, given: [], steps: [], passes: [], tries: 1, runsOut: [{ step: 1, ticks: 120 }] },
    { action: "assert-complete", scoreboard: { objective: "dw.campaign", value: 1 } },
  ];
  const calls: string[] = [];
  const executor = (can: boolean) =>
    new Proxy(
      {},
      {
        get: (_t, prop) => {
          if (prop === "then" || prop === "pursue" || (prop === "stepEnded" && !can)) return undefined;
          return async (a: unknown) => void calls.push(prop === "stepEnded" ? `ended ${String(a)}` : String(prop));
        },
      },
    ) as never;
  const path = { version: "0.0.0", formatVersion: 25, campaignId: "c", nonCombatants: { kinds: [], examined: 0, ambiguous: [], unbound: false }, steps } as never;
  await runSequence(path, executor(true));
  assert.deepEqual(calls.filter((c) => c.startsWith("ended")), ["ended 1"]);
  assert.ok(calls.indexOf("awaitCutscene") < calls.indexOf("ended 1"));
  await assert.rejects(runSequence(path, executor(false)), /cannot read when a step ends/);
});
