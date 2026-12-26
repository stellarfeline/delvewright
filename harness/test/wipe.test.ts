import { test } from "node:test";
import assert from "node:assert/strict";
import { EventEmitter } from "node:events";

import {
  CRITICAL_PATH_FORMAT_VERSION,
  CriticalPathParseError,
  parseCriticalPath,
  stepTrigger,
  type CriticalPath,
  type Vec3Tuple,
  type WipeStep,
} from "../src/critical-path.ts";
import { BotDeathError } from "../src/death.ts";
import { runSequence, StepExecutionError, type StepExecutor } from "../src/sequencer.ts";
import { RespawnLatch, judgeSeat, performWipe, watchBody, type WipeBody } from "../src/wipe.ts";

const TRIGGER = "trigger/fell";
const MARKER = `[dw:complete hello-world ${TRIGGER}]`;
const SEAT: Vec3Tuple = [2, 65, 5];
const step: WipeStep = { action: "wipe", trigger: TRIGGER, seat: SEAT };

/** One client of the fake server: what mineflayer tells the harness of a bot. */
class FakeBot extends EventEmitter {
  entity = { position: { x: 9.5, y: 65, z: 9.5 } };
  health = 20;
  game = { gameMode: "adventure" };
  readonly latch = new RespawnLatch();
  readonly name: string;
  deaths = 0;
  constructor(name: string) {
    super();
    this.name = name;
  }
}

/** A server that runs the engine's own rule: the trigger fires on the tick the
 * last fallen member is back. `broken` is one way a build or a server is wrong. */
class FakeServer {
  readonly sent: string[] = [];
  readonly bots: FakeBot[];
  readonly broken: string;
  clock = 0;
  private armed = false;
  constructor(bots: FakeBot[], broken = "") {
    this.bots = bots;
    this.broken = broken;
  }
  private put(b: FakeBot, at: Vec3Tuple): void {
    b.entity.position = { x: at[0] + 0.5, y: at[1], z: at[2] + 0.5 };
    b.emit("forcedMove");
  }
  private fire(): void {
    for (const b of this.bots) b.emit("messagestr", MARKER);
  }
  private back(b: FakeBot): void {
    b.health = 20;
    this.put(b, this.broken === "elsewhere" && b === this.bots[0] ? [9, 65, 9] : SEAT);
    if (this.broken === "early" && b === this.bots[0]) this.fire();
    if (!this.armed || this.bots.some((x) => x.health <= 0)) return;
    this.armed = false;
    if (this.broken === "no call" || this.broken === "early") return;
    this.fire();
    if (this.broken === "twice") this.fire();
    // The bundle carries the party on, on the same tick.
    for (const x of this.bots) this.put(x, [50, 70, 50]);
  }
  async ask(commands: readonly string[]) {
    this.sent.push(...commands);
    if (this.broken === "refused") return { answered: true, lines: ["Unknown or incomplete command, see below for error"] };
    if (this.broken === "silent") return { answered: false, lines: [] };
    for (const c of commands) {
      const b = this.bots.find((x) => c === `/kill ${x.name}`);
      if (!b || (this.broken === "stands" && b === this.bots[0])) continue;
      b.health = 0;
      b.deaths += 1;
      b.emit("death");
      if (this.broken === "fires while down") b.emit("messagestr", MARKER);
      b.latch.when(() => this.back(b));
    }
    this.armed = this.bots.every((b) => b.health <= 0);
    return { answered: true, lines: [] };
  }
  bodies(): WipeBody[] {
    return this.bots.map((b) => watchBody(b.name, b as never, "hello-world", TRIGGER, b.latch));
  }
  run(s: WipeStep = step): Promise<void> {
    return performWipe(s, this.bodies(), {
      ask: (c) => this.ask(c),
      sleep: async (ms) => {
        this.clock += ms;
      },
      now: () => this.clock,
      log: () => {},
    });
  }
}

const party = () => ["delve-bot", "party-idler", "party-away"].map((n) => new FakeBot(n));

test("a wipe step kills every bot of the run together and passes on the marker, on the seat", async () => {
  for (const bots of [[new FakeBot("delve-bot")], party()]) {
    const server = new FakeServer(bots);
    await server.run();
    assert.deepEqual(server.sent, bots.map((b) => `/kill ${b.name}`));
    assert.ok(bots.every((b) => b.deaths === 1 && b.health === 20));
    // The watch leaves nothing behind.
    assert.equal(bots.reduce((n, b) => n + b.listenerCount("messagestr") + b.listenerCount("death"), 0), 0);
  }
});

test("a wipe step reds on every way the fall can be wrong", async () => {
  const ways: [string, RegExp][] = [
    ["refused", /refused the fall/],
    ["silent", /never answered/],
    ["stands", /delve-bot did not fall/],
    ["fires while down", /whole party still down/],
    ["no call", /never heard/],
    ["elsewhere", /delve-bot came back at \[9\.50, 65\.00, 9\.50\]/],
    ["twice", /heard one wipe fire 2 times/],
  ];
  for (const [broken, why] of ways) {
    const server = new FakeServer(party(), broken);
    await assert.rejects(server.run(), why, broken);
  }
  // Fired for the first one up: heard before the others are back.
  await assert.rejects(new FakeServer(party(), "early").run(), /came back|never said where it stood/);
  await assert.rejects(performWipe(step, [], {} as never), /no bot to fall/);
});

test("the seat is the cell's own point, and a neighbour cell is not it", () => {
  assert.equal(judgeSeat("a", SEAT, [2.5, 65, 5.5]), undefined);
  assert.match(judgeSeat("a", SEAT, [3.5, 65, 5.5])!, /1\.00 from the seat/);
  assert.match(judgeSeat("a", SEAT, undefined)!, /never said/);
});

const cast = { kinds: ["villager"], ambiguous: [], examined: 1, unbound: false };
const raw = (steps: unknown[], version: number = CRITICAL_PATH_FORMAT_VERSION) => ({
  version: "0.0.0",
  format_version: version,
  harness_tag: "dw_harness",
  campaign_id: "hello-world",
  non_combatants: cast,
  story_bodies: { bodies: [], examined: 0 },
  steps,
});
const select = { action: "select-class", class: "class/a", command: "/trigger dw.class set 1", pursuers: [] };
const end = { action: "assert-complete", scoreboard: { objective: "dw.campaign", value: 1 }, pursuers: [] };
const wipe = { action: "wipe", trigger: TRIGGER, seat: SEAT, pursuers: [] };

test("the format-24 path carries a wipe step, and a path of another format is refused", () => {
  const path = parseCriticalPath(raw([select, wipe, end]));
  assert.deepEqual(path.steps[1], step);
  assert.throws(() => parseCriticalPath(raw([select, wipe, end], 23)), CriticalPathParseError);
  assert.throws(() => parseCriticalPath(raw([select, wipe, end], 25)), CriticalPathParseError);
  assert.throws(() => parseCriticalPath(raw([select, { ...wipe, seat: undefined }, end])), /seat/);
  assert.throws(() => parseCriticalPath(raw([select, { ...wipe, at: SEAT }, end])), /at/);
});

const sequence = (steps: unknown[], executor: Partial<StepExecutor>) => {
  const noop = async (): Promise<void> => {};
  return runSequence(parseCriticalPath(raw(steps)) as CriticalPath, {
    selectClass: noop,
    talkTo: noop,
    kill: noop,
    collect: noop,
    performStep: noop,
    assertComplete: noop,
    ...executor,
  });
};

test("a wipe step's deaths fail nothing, and a death outside one still fails the run", async () => {
  const server = new FakeServer(party());
  await sequence([select, wipe, end], { wipe: (s) => server.run(s) });
  assert.ok(server.bots.every((b) => b.deaths === 1));
  await assert.rejects(
    sequence([select, wipe, end], {
      wipe: (s) => new FakeServer(party()).run(s),
      assertComplete: async () => {
        throw new BotDeathError([1, 2, 3], undefined);
      },
    }),
    (e: unknown) => e instanceof StepExecutionError && e.index === 2 && e.cause instanceof BotDeathError,
  );
});

test("an executor that cannot take the party down fails the step, never skips it", async () => {
  await assert.rejects(sequence([select, wipe, end], {}), /cannot take the party down/);
});

test("the trigger a step makes fire is read off a wipe, a trigger's perform and a `when` trigger's", () => {
  const perform = (verb: string, id: string) => ({
    action: "perform",
    of: { verb, id },
    given: [],
    steps: [{ do: "wait", granted: false, for: 5 }],
    passes: [],
    tries: 1,
    pursuers: [],
  });
  const steps = [wipe, perform("trigger", "trigger/bell"), perform("when", "trigger/count"), perform("when", "obj/quiet"), perform("reach", "obj/exit")];
  const path = parseCriticalPath(raw([select, ...steps, end]));
  assert.deepEqual(path.steps.map(stepTrigger), [undefined, TRIGGER, "trigger/bell", "trigger/count", undefined, undefined, undefined]);
});
