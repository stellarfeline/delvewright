// The fights of a `when` step (format 25): a scripted campaign keeps the
// scores its condition reads, and the loop strikes its bodies. Nothing in the
// loop writes a score, so every pass here is the campaign's own doing.

import { test } from "node:test";
import assert from "node:assert/strict";

import type { PerformStep, StepFight } from "../src/critical-path.ts";
import { CriticalPathParseError, parseCriticalPath } from "../src/critical-path.ts";
import type { GateTerm } from "../src/death-loop.ts";
import { BotDeathError } from "../src/death.ts";
import { FIGHT_QUIET_MS, runFights, type FightHost } from "../src/fights.ts";
import { runPerform, type PerformHost } from "../src/performance.ts";

const term = (objective: string, min?: number, max?: number): GateTerm => ({
  objective,
  holder: "#party",
  min,
  max,
  negate: false,
});

const fight = (id: string, settles: readonly GateTerm[], after: readonly GateTerm[] = []): StepFight => ({
  wave: `wave/${id}`,
  tag: `dw_wave_${id}`,
  census: `t:wave_census_${id}`,
  strike: `t:wave_strike_${id}`,
  settles,
  after,
});

/** A campaign: its bodies by wave, its scores, and what it does on each tick. */
function campaign(tick: (w: World) => void, bodies: Record<string, number>) {
  const w: World = {
    bodies: new Map(Object.entries(bodies)),
    scores: new Map(),
    now: 0,
    done: false,
    struck: [],
    dead: false,
    tags: [],
    back: 0,
  };
  const host: FightHost = {
    met: () => w.done,
    askTerm: async (t) => {
      if (w.dead) throw new BotDeathError(undefined, undefined);
      const v = w.scores.get(t.objective) ?? 0;
      return (v >= (t.min ?? -Infinity) && v <= (t.max ?? Infinity)) !== t.negate;
    },
    standing: async (f) => w.bodies.get(f.wave) ?? 0,
    strike: async (f, n) => {
      assert.ok(w.tags.includes(f.tag), "a body is struck only while the harness may strike its wave");
      w.bodies.set(f.wave, n - 1);
      w.struck.push(`${f.wave}@${[...w.scores].map(([k, v]) => `${k}=${v}`).join(",")}`);
    },
    due: (fs) => {
      w.tags = fs.map((f) => f.tag);
    },
    dead: () => w.dead,
    comeBack: async () => {
      w.dead = false;
      w.back += 1;
    },
    pause: async (ms) => {
      w.now += ms;
      tick(w);
    },
    now: () => w.now,
    log: () => {},
  };
  return { w, host };
}
interface World {
  bodies: Map<string, number>;
  scores: Map<string, number>;
  now: number;
  done: boolean;
  struck: string[];
  dead: boolean;
  tags: string[];
  back: number;
}
const count = (w: World, wave: string, score: string): void => void w.scores.set(score, w.bodies.get(wave) ?? 0);

test("a group that comes after the first is gone is fought too, and an empty moment ends nothing", async () => {
  let sent = 1;
  let empty = 0;
  const { w, host } = campaign(
    (w) => {
      count(w, "wave/rush", "up");
      if (w.scores.get("up") === 0 && sent < 3) {
        // The next group is eighteen seconds away.
        if ((empty += 1) > 72) {
          empty = 0;
          sent += 1;
          w.bodies.set("wave/rush", 2);
          count(w, "wave/rush", "up");
        }
      } else if (w.scores.get("up") === 0) w.done = true;
    },
    { "wave/rush": 2 },
  );
  w.scores.set("up", 2);
  assert.equal(await runFights(host, [fight("rush", [term("up", undefined, 0)])]), undefined);
  assert.equal(w.struck.length, 6, "three groups of two");
  assert.deepEqual(w.tags, [], "no wave is the harness's to strike once the wait is over");
});

test("a body is not struck before the state its fall counts in, and the campaign's own trigger settles the step", async () => {
  // The guest stands from the first; it comes ashore only while it stands, and
  // its fall counts once it is ashore. Struck early it is lost for good.
  const run = async (after: readonly GateTerm[]) => {
    const { w, host } = campaign(
      (w) => {
        count(w, "wave/guest", "up");
        if (w.scores.get("guest") === 2 && w.now > 20_000 && w.scores.get("up")! > 0) w.scores.set("guest", 3);
        if (w.scores.get("guest") === 3 && w.scores.get("up") === 0) w.scores.set("guest", 4);
        if (w.scores.get("guest") === 4) w.done = true;
      },
      { "wave/guest": 1 },
    );
    w.scores.set("up", 1).set("guest", 2);
    const why = await runFights(host, [fight("guest", [term("guest", 4), term("up", undefined, 0)], after)]);
    return { w, why };
  };
  const held = await run([term("guest", 3, 3)]);
  assert.equal(held.why, undefined);
  assert.deepEqual(held.w.struck, ["wave/guest@up=1,guest=3"]);
  // The same fall with nothing before it: the step is lost, and says so.
  const early = await run([]);
  assert.match(early.why ?? "", /nothing changed for \d+s, after blow\(s\) on: wave\/guest x1/);
});

test("a wave whose fall is settled is left standing", async () => {
  const { w, host } = campaign((w) => void (w.done = w.now > 2000), { "wave/pack": 3 });
  w.scores.set("flag", 1).set("up", 3);
  assert.equal(await runFights(host, [fight("pack", [term("flag", 1, 1), term("up", undefined, 0)])]), undefined);
  assert.deepEqual(w.struck, []);
});

test("the bot comes back from a death and the wait goes on", async () => {
  let died = false;
  const { w, host } = campaign(
    (w) => {
      count(w, "wave/rush", "up");
      if (!died && w.struck.length === 1) w.dead = died = true;
      if (w.scores.get("up") === 0) w.done = true;
    },
    { "wave/rush": 3 },
  );
  w.scores.set("up", 3);
  assert.equal(await runFights(host, [fight("rush", [term("up", undefined, 0)])]), undefined);
  assert.equal(w.back, 1);
  assert.equal(w.struck.length, 3);
});

test("a wait nothing moves is given up with what it waits for", async () => {
  const { w, host } = campaign(() => {}, { "wave/guest": 1 });
  w.scores.set("up", 1);
  const why = await runFights(host, [fight("guest", [term("up", undefined, 0)], [term("guest", 3, 3)])]);
  assert.ok(w.now >= FIGHT_QUIET_MS);
  assert.match(why ?? "", /wave\/guest is not struck before `guest` of #party in 3\.\.3/);
  assert.deepEqual(w.struck, []);
});

const step = (extra: Partial<PerformStep>): PerformStep => ({
  action: "perform",
  of: { verb: "when", id: "obj/wait" },
  given: [],
  steps: [],
  passes: [{ complete: "obj/wait" }],
  tries: 1,
  ...extra,
});
const still = (fightSays: string | undefined): PerformHost => ({
  make: async (i) => ({ do: i.do, ends: "performed" }),
  askTerm: async () => true,
  arrivals: () => 0,
  completedAt: () => undefined,
  expiredAt: () => undefined,
  waitFor: async (p) => p(),
  gameTick: async () => 0,
  atStance: async () => {},
  fight: async () => fightSays,
  afterInputs: async () => {},
  owed: new Map(),
  timing: { oracleMs: 1, flightMs: 1, expireMs: () => 1 },
  log: () => {},
});

test("a step nothing can satisfy fails with the build's reason, and a fight given up with its own", async () => {
  const unmet = await runPerform(still(undefined), step({ unmet: "the condition needs `state/x` at 1: only `trigger/t` writes it" }), 3);
  assert.equal(unmet.verdict, "failed");
  assert.match(unmet.finding!.says, /waiting never meets it: the condition needs `state\/x` at 1: only `trigger\/t` writes it/);
  const fought = await runPerform(still("nothing changed for 180s"), step({ fights: [fight("a", [term("up", undefined, 0)])] }), 3);
  assert.match(fought.finding!.says, /did not settle it: nothing changed for 180s/);
});

test("the path's `fights` are read whole, and only a `when` step carries them", () => {
  const wire = {
    wave: "wave/a",
    tag: "dw_wave_a",
    census: "t:wave_census_a",
    strike: "t:wave_strike_a",
    settles: [{ objective: "up", holder: "#party", min: null, max: 0, negate: false }],
    after: [],
  };
  const path = (verb: string, extra: object): unknown => ({
    version: "0.86.0",
    format_version: 25,
    campaign_id: "t",
    harness_tag: "dw_harness",
    non_combatants: { kinds: [], ambiguous: [], examined: 0, unbound: true, reason: "no body" },
    story_bodies: { bodies: [], examined: 0 },
    steps: [
      { action: "select-class", class: "class/a", command: "trigger dw.class set 1", pursuers: [] },
      { action: "perform", of: { verb, id: "obj/wait" }, given: [], steps: [], passes: [{ complete: "obj/wait" }], tries: 1, pursuers: [], ...extra },
      { action: "assert-complete", scoreboard: { objective: "dw.x", value: 1 }, pursuers: [] },
    ],
  });
  const read = parseCriticalPath(path("when", { fights: [wire] })).steps[1];
  assert.equal(read?.action === "perform" && read.fights?.[0]?.strike, "t:wave_strike_a");
  const at = (v: unknown, pointer: RegExp): void =>
    assert.throws(
      () => parseCriticalPath(v),
      (e: unknown) => e instanceof CriticalPathParseError && pointer.test(e.message),
    );
  at(path("reach", { fights: [wire] }), /steps\/1\/fights/);
  at(path("when", { fights: [] }), /steps\/1\/fights/);
  at(path("when", { fights: [{ ...wire, settles: [] }] }), /fights\/0\/settles/);
  at(path("when", { fights: [{ ...wire, hp: 3 }] }), /fights\/0/);
  at(path("when", { fights: [wire], unmet: "x" }), /steps\/1\/unmet/);
});
