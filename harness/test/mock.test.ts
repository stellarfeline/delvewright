import { test } from "node:test";
import assert from "node:assert/strict";

import type { MockStep } from "../src/critical-path.ts";
import { mockCommand, runMock, type MockHost } from "../src/mock.ts";
import { runSequence } from "../src/sequencer.ts";

const step: MockStep = {
  action: "mock",
  act: "shop/stall/offer-0",
  kind: "shop-offer",
  function: "hello-world:shop_pick_0_0",
  before: [{ objective: "dw.f_candle", holder: "#party", min: 1, max: 1, negate: true }],
  after: [{ objective: "dw.f_candle", holder: "#party", min: 1, max: 1, negate: false }],
};

test("a mock runs the act's own function as the bot, at the bot", () => {
  assert.equal(mockCommand(step), "/execute as @s at @s run function hello-world:shop_pick_0_0");
});

/**
 * A scripted server: the game time moves five ticks a pause; the act's gate
 * opens at `opens`, and what the act gives is there `gives` ticks after it ran.
 */
function server(plan: { opens?: number; gives?: number; already?: boolean; reply?: { answered: boolean; lines: string[] }; mute?: boolean } = {}) {
  let tick = 100;
  let serial = 0;
  const makings: { tick: number; ran: boolean }[] = [];
  const done = (): number | undefined => makings.find((m) => m.ran)?.tick;
  const host: MockHost = {
    askTerm: async (t) => {
      const at = done();
      const held = plan.already === true || (at !== undefined && tick >= at + (plan.gives ?? 0));
      return t.negate ? !held : held;
    },
    gameTick: async () => tick,
    pause: async () => void (tick += 5),
    serial: () => ++serial,
    bracketed: async (commands) => {
      if (plan.reply !== undefined) return plan.reply;
      assert.match(commands[1]!, /^\/execute as @s at @s store success storage \S+ ran int 1 run function hello-world:shop_pick_0_0$/);
      const ran = tick >= 100 + (plan.opens ?? 0);
      makings.push({ tick, ran });
      return { answered: true, lines: plan.mute ? [] : [`[dw:mock ${serial} ${ran ? 1 : 0}]`] };
    },
  };
  return { host, makings };
}

test("a mock passes only when the change it promises is observed on both sides", async () => {
  const good = await runMock(server().host, step);
  assert.equal(good.passed, true, good.detail);
  // Already set before: no change is shown, and the act is never made.
  const set = server({ already: true });
  assert.match((await runMock(set.host, step)).detail, /before the act: .*does not hold/);
  assert.equal(set.makings.length, 0);
  // The function ran and nothing changed.
  assert.match((await runMock(server({ gives: Infinity }).host, step)).detail, /after the act: .*does not hold, after 1\d{3} game tick/);
  // An unreadable term establishes nothing.
  const deaf = server();
  assert.match((await runMock({ ...deaf.host, askTerm: async (t) => (t.negate ? true : undefined) }, step)).detail, /unread/);
});

test("an act whose gate a scene still has to open is made once the gate opens, and once only", async () => {
  const s = server({ opens: 140 });
  const r = await runMock(s.host, step);
  assert.equal(r.passed, true, r.detail);
  assert.match(r.detail, /its gate opened after 140 game tick/);
  assert.equal(s.makings.filter((m) => m.ran).length, 1);
  assert.equal(s.makings.at(-1)!.tick, 240);
});

test("what an act gives at the end of its scene is waited for, and the act is not made again", async () => {
  const s = server({ gives: 300 });
  const r = await runMock(s.host, step);
  assert.equal(r.passed, true, r.detail);
  assert.match(r.detail, /what it gives was there after 300 game tick/);
  assert.equal(s.makings.length, 1);
});

test("a gate that never opens fails the mock, naming the function that turned it away", async () => {
  const r = await runMock(server({ opens: Infinity }).host, step);
  assert.equal(r.passed, false);
  assert.match(r.detail, /its own gate stayed shut \(`hello-world:shop_pick_0_0` answered `return fail`\), after 1\d{3} game tick/);
});

test("a mock the server refuses or never answers fails, naming the command", async () => {
  const refused = await runMock(server({ reply: { answered: true, lines: ["Unknown function hello-world:shop_pick_0_0"] } }).host, step);
  assert.equal(refused.passed, false);
  assert.match(refused.detail, /refused/);
  const silent = await runMock(server({ reply: { answered: false, lines: [] } }).host, step);
  assert.equal(silent.passed, false);
  assert.match(silent.detail, /never closed/);
  // The act's own answer unread is no act.
  const mute = await runMock(server({ mute: true }).host, step);
  assert.match(mute.detail, /never said whether/);
});

test("a path with a mock step against an executor that cannot mock fails, never skips", async () => {
  const noop = async (): Promise<void> => {};
  const executor = {
    selectClass: noop,
    talkTo: noop,
    kill: noop,
    collect: noop,
    performStep: noop,
    assertComplete: noop,
  };
  await assert.rejects(
    runSequence(
      {
        version: "0.0.0",
        formatVersion: 5,
        campaignId: "hello-world",
        nonCombatants: { kinds: [], examined: 0, ambiguous: [], unbound: false },
        steps: [
          { action: "select-class", class: "class/a", command: "/trigger dw.class set 1" },
          step,
          { action: "assert-complete", scoreboard: { objective: "dw.campaign", value: 1 } },
        ],
      } as never,
      executor,
    ),
    (e: unknown) => /cannot run a mock/.test(String((e as { cause?: unknown }).cause ?? e)),
  );
});
