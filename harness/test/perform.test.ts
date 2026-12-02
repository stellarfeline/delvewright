// spec-0150 round 1: the performer, on foot, over a scripted client and server.
//
// The server here is a table of what the pinned server answers to the commands the
// performer sends (`input.ts` writes each one): where the body stands, how it
// looks, what each slot holds, its sneak, the counts of a stack. The client is the
// subset of a mineflayer bot the performer drives, recording every packet it is
// asked to write. Nothing here models what the game does with an input: a planted
// failure is a server that answers otherwise.

import { test } from "node:test";
import assert from "node:assert/strict";

import type { Vec3Tuple } from "../src/critical-path.ts";
import type { BracketedReply } from "../src/command-reply.ts";
import type { Box, Hitbox, Vec3Like } from "../src/crosshair.ts";
import {
  INPUT_KINDS,
  InputParseError,
  freshState,
  inputCases,
  parseInput,
  refusalOf,
  selectorAsSelf,
  wordOf,
  type Input,
  type InputKind,
  type PerformerState,
  type StepResult,
} from "../src/input.ts";
import { perform, type PerformContext, type TrackedBody } from "../src/executor/perform.ts";

interface Stack {
  item: string; // as an item predicate's id, `minecraft:stick`
  count: number;
}

/** The scripted server: what it holds, and what it is planted to answer otherwise. */
class Server {
  pos: [number, number, number] = [0.5, 64, 0.5];
  rot: [number, number] = [0, 0];
  sneaking = false;
  hotbar: (Stack | null)[] = Array(9).fill(null);
  inventory: (Stack | null)[] = Array(27).fill(null);
  selected = 0;
  /** Planted: the server ignores the sneak packet, the slot selection, the turn, the drop; refuses a command; never acks. */
  plant = new Set<"sneak" | "slot" | "turn" | "drop" | "refuse" | "noack" | "stuck">();
  commands: string[] = [];

  hand(): Stack | null {
    return this.hotbar[this.selected] ?? null;
  }
  count(item: string): number {
    return [...this.hotbar, ...this.inventory].reduce((a, s) => a + (s !== null && s.item === item ? s.count : 0), 0);
  }
  /** A `match` predicate: an id, maybe with components we do not model. */
  static matches(s: Stack | null, match: string): boolean {
    if (s === null) return false;
    const id = match.includes("[") ? match.slice(0, match.indexOf("[")) : match;
    return s.item === id;
  }

  /** Answer one command as the pinned server would, as the lines it speaks. */
  answer(c: string): string[] {
    this.commands.push(c);
    if (this.plant.has("refuse") && (c.startsWith("/tp ") || c.startsWith("/give ") || c.startsWith("/execute on vehicle"))) {
      return ["Unknown or incomplete command, see below for error"];
    }
    let m: RegExpExecArray | null;
    if ((m = /^\/tellraw @s \["\[dw:perform (\d+) (Pos|Rotation) ",/.exec(c))) {
      const v = m[2] === "Pos" ? `[${this.pos.map((n) => `${n}d`).join(", ")}]` : `[${this.rot.map((n) => `${n}f`).join(", ")}]`;
      return [`[dw:perform ${m[1]} ${m[2]} ${v}]`];
    }
    const say = (serial: string, what: string) => `[dw:perform ${serial} ${what}]`;
    if ((m = /tellraw @s \{"text":"\[dw:perform (\d+) ([^\]]+)\]"\}$/.exec(c))) {
      const [, serial, what] = m;
      let holds = false;
      let q: RegExpExecArray | null;
      if ((q = /if predicate .*is_sneaking:(true|false)/.exec(c))) holds = this.sneaking === (q[1] === "true");
      else if (/unless items entity @s weapon\.mainhand \*/.test(c)) holds = this.hand() === null;
      else if ((q = /if items entity @s weapon\.mainhand (\S+)/.exec(c))) holds = Server.matches(this.hand(), q[1]!);
      else if ((q = /unless items entity @s hotbar\.(\d+) \*/.exec(c))) holds = this.hotbar[Number(q[1])] === null;
      else if ((q = /if items entity @s hotbar\.(\d+) (\S+)/.exec(c))) holds = Server.matches(this.hotbar[Number(q[1])]!, q[2]!);
      else if ((q = /if items entity @s inventory\.(\d+) (\S+)/.exec(c))) holds = Server.matches(this.inventory[Number(q[1])]!, q[2]!);
      else throw new Error(`the scripted server does not know ${c}`);
      return holds ? [say(serial!, what!)] : [];
    }
    if ((m = /^\/execute store result storage dw_harness:perform n(\d+) int 1 run clear @s (\S+) 0$/.exec(c))) {
      this.lastCount = this.count(m[2]!.includes("[") ? m[2]!.slice(0, m[2]!.indexOf("[")) : m[2]!);
      return [];
    }
    if ((m = /^\/tellraw @s \["\[dw:perform (\d+) count ",/.exec(c))) return [`[dw:perform ${m[1]} count ${this.lastCount}]`];
    if (c.startsWith("/tp @s ")) {
      const [x, y, z] = c.slice(7).split(" ").map(Number);
      this.pos = [x!, y!, z!];
      return [`Teleported bot to ${x}, ${y}, ${z}`];
    }
    if (c.startsWith("/give @s ")) {
      const [item, n] = c.slice(9).split(" ");
      const free = this.hotbar.findIndex((s) => s === null);
      this.hotbar[free] = { item: item!.replace(/\[.*$/, ""), count: Number(n ?? 1) };
      return [`Gave ${n} [${item}] to bot`];
    }
    throw new Error(`the scripted server does not know ${c}`);
  }
  lastCount = 0;
}

interface Packet {
  name: string;
  params: Record<string, unknown>;
}

/** The scripted client: a bot whose packets are recorded and whose turns the server follows. */
function rig(opts: { blocks?: Vec3Tuple[]; bodies?: TrackedBody[]; walkStops?: string; uuidMatches?: Set<string> } = {}) {
  const server = new Server();
  const packets: Packet[] = [];
  const ackListeners = new Set<(p: { sequenceId: number }) => void>();
  const waits: number[] = [];
  const walked: { stand: Vec3Tuple; sneaking: boolean }[] = [];
  const entity = { position: { x: 0.5, y: 64, z: 0.5 }, yaw: 0, pitch: 0, onGround: true, eyeHeight: 1.62 };
  const bot = {
    username: "bot",
    entity,
    inventory: {
      get slots() {
        const s: (Stack | null)[] = Array(45).fill(null);
        server.inventory.forEach((x, i) => (s[9 + i] = x));
        server.hotbar.forEach((x, i) => (s[36 + i] = x));
        return s;
      },
    },
    setQuickBarSlot(n: number) {
      packets.push({ name: "held_item_slot", params: { slotId: n } });
      if (!server.plant.has("slot")) server.selected = n;
    },
    async equip(item: Stack | null | undefined) {
      const i = server.inventory.indexOf(item ?? null);
      packets.push({ name: "window_click", params: { slot: 9 + i } });
      if (server.plant.has("slot")) return;
      const tmp = server.hotbar[server.selected]!;
      server.hotbar[server.selected] = server.inventory[i]!;
      server.inventory[i] = tmp;
    },
    async lookAt(p: Vec3Like, force?: boolean) {
      const dx = p.x - entity.position.x;
      const dy = p.y - (entity.position.y + entity.eyeHeight);
      const dz = p.z - entity.position.z;
      entity.yaw = Math.atan2(-dx, -dz);
      entity.pitch = Math.atan2(dy, Math.sqrt(dx * dx + dz * dz));
      packets.push({ name: "look", params: { force } });
      if (!server.plant.has("turn")) {
        server.rot = [((Math.PI - entity.yaw) * 180) / Math.PI, (-entity.pitch * 180) / Math.PI];
      }
    },
    setControlState(c: "sneak" | "jump", s: boolean) {
      if (c === "sneak") {
        packets.push({ name: "player_input", params: { inputs: { shift: s } } });
        if (!server.plant.has("sneak")) server.sneaking = s;
      } else {
        packets.push({ name: `control_${c}`, params: { state: s } });
      }
    },
    _client: {
      write(name: string, params: Record<string, unknown>) {
        packets.push({ name, params });
        if ((name === "use_item" || name === "block_place") && !server.plant.has("noack")) {
          const seq = params["sequence"] as number;
          queueMicrotask(() => ackListeners.forEach((l) => l({ sequenceId: seq })));
        }
        if (name === "block_dig" && (params["status"] === 3 || params["status"] === 4) && !server.plant.has("drop")) {
          const h = server.hand();
          if (h !== null) {
            if (params["status"] === 3 || h.count === 1) server.hotbar[server.selected] = null;
            else h.count -= 1;
          }
        }
      },
      on(_e: "acknowledge_player_digging", l: (p: { sequenceId: number }) => void) {
        ackListeners.add(l);
      },
      removeListener(_e: "acknowledge_player_digging", l: (p: { sequenceId: number }) => void) {
        ackListeners.delete(l);
      },
    },
  };
  const solid = new Set((opts.blocks ?? []).map((c) => c.join(",")));
  const shapes = (x: number, y: number, z: number): readonly Box[] | null =>
    solid.has(`${x},${y},${z}`) ? [{ min: { x, y, z }, max: { x: x + 1, y: y + 1, z: z + 1 } }] : [];
  const aboardCalls: string[] = [];
  const ctx: PerformContext<Stack | null> = {
    bot,
    channel: {
      async bracketed(commands: readonly string[]): Promise<BracketedReply> {
        return { answered: true, lines: commands.flatMap((c) => server.answer(c)) };
      },
      async askBody(uuid: string) {
        return [opts.uuidMatches === undefined || opts.uuidMatches.has(uuid)];
      },
      async waitForGameTicks(ticks: number) {
        waits.push(ticks);
        packets.push({ name: "server_ticks", params: { ticks } });
      },
    },
    world: () => ({
      shapes,
      names: (x, y, z) => (solid.has(`${x},${y},${z}`) ? "minecraft:stone" : "minecraft:air"),
      bodiesNear: () => opts.bodies ?? [],
    }),
    walker: {
      async walk(stand: Vec3Tuple, sneaking: boolean) {
        walked.push({ stand, sneaking });
        if (opts.walkStops !== undefined) return opts.walkStops;
        if (!server.plant.has("stuck")) {
          entity.position = { x: stand[0] + 0.5, y: stand[1], z: stand[2] + 0.5 };
          server.pos = [stand[0] + 0.5, stand[1], stand[2] + 0.5];
        }
        return undefined;
      },
    },
    aboard: {
      async mount(i: Input) {
        aboardCalls.push("mount");
        return { do: i.do, ends: "performed" };
      },
      async go(i: Input) {
        aboardCalls.push("go");
        return { do: i.do, ends: "performed" };
      },
      async dismount(i: Input) {
        aboardCalls.push("dismount");
        return { do: i.do, ends: "performed" };
      },
    },
  };
  return { server, packets, ctx, entity, waits, walked, aboardCalls };
}

const written = (packets: readonly Packet[], name: string) => packets.filter((p) => p.name === name);

/** A pig standing at [3, 64, 0], the body a step names. */
function pig(id = 7, uuid = "u-pig", at: [number, number, number] = [3.5, 64, 0.5]): TrackedBody {
  const hitbox: Hitbox = { id, name: "pig", position: { x: at[0], y: at[1], z: at[2] }, width: 0.9, height: 0.9 };
  return { hitbox, uuid, type: "pig" };
}

const bodyTarget = { body: "@e[type=minecraft:pig,tag=dw_pig,limit=1,sort=nearest]", kind: "minecraft:pig", at: [3.5, 64, 0.5], box: { lo: [3.05, 64, 0.05], hi: [3.95, 64.9, 0.95] } };

const go = (stand: Vec3Tuple) => parseInput({ do: "go", granted: false, stand }, "/s");

async function run(r: ReturnType<typeof rig>, raw: Record<string, unknown>, state: PerformerState = freshState()): Promise<StepResult> {
  return perform(r.ctx, parseInput(raw, "/steps/0"), state);
}

// ---------------------------------------------------------------------------
// The record

test("an input the bot does not know, a key its kind does not take, and a missing key are refused by name", () => {
  assert.throws(() => parseInput({ do: "strike-block", granted: false }, "/p"), (e: unknown) => e instanceof InputParseError && /\/p\/do/.test(e.message));
  assert.throws(() => parseInput({ do: "jump", granted: false, stand: [0, 0, 0] }, "/p"), /`jump` takes no `stand`/);
  assert.throws(() => parseInput({ do: "use-block", granted: false, stand: [0, 64, 0], target: { cell: [1, 64, 0] }, aim: [1, 64.5, 0.5] }, "/p"), /needs `face`/);
  assert.throws(() => parseInput({ do: "look", granted: true, stand: [0, 64, 0], target: { cell: [1, 64, 0] }, aim: [1, 64.5, 0.5] }, "/p"), /never granted/);
  assert.throws(() => parseInput({ do: "hold", granted: false, item: "minecraft:stick" }, "/p"), /needs `match`/);
  assert.equal(selectorAsSelf("@e[type=minecraft:pig,tag=a,limit=1,sort=nearest,nbt={A:[1,2]}]"), "type=minecraft:pig,tag=a,nbt={A:[1,2]}");
});

// ---------------------------------------------------------------------------
// Every kind has one answer (spec-0150 acceptance criterion 2, the performer's half)

test("every case of every kind is made or refused by name, and only a jump and a sneak aboard are refused", () => {
  const cases = inputCases();
  const made: string[] = [];
  const refused: string[] = [];
  for (const c of cases) {
    const input = {
      do: c.do,
      granted: c.granted,
      held: c.do === "sneak" ? true : undefined,
      ...(c.aboard ? { aboard: "vehicle/boat" } : {}),
    } as unknown as Input;
    const why = refusalOf(input, { sneaking: false, aboard: c.aboard ? "vehicle/boat" : undefined });
    (why === undefined ? made : refused).push(`${c.do}${c.aboard ? " aboard" : " on foot"}${c.granted ? " granted" : ""}`);
  }
  const kinds = new Set(cases.map((c) => c.do));
  process.stdout.write(
    `input cases: ${cases.length} — ${made.length} made, ${refused.length} refused (${refused.join("; ")}); ` +
      `kinds answered: ${kinds.size} of ${INPUT_KINDS.length}\n`,
  );
  assert.equal(cases.length, made.length + refused.length);
  assert.equal(kinds.size, INPUT_KINDS.length);
  assert.equal(INPUT_KINDS.length, 13);
  assert.deepEqual(refused.sort(), ["jump aboard", "sneak aboard"]);
  assert.match(refusalOf({ do: "mount", granted: false } as Input, { sneaking: true, aboard: undefined }) ?? "", /mount made while a sneak is held/);
});

test("every kind is answered by the performer: thirteen of thirteen", async () => {
  const answered = new Set<InputKind>();
  const samples: Record<InputKind, Record<string, unknown>> = {
    go: { do: "go", granted: false, stand: [1, 64, 0] },
    look: { do: "look", granted: false, stand: [0, 64, 0], target: { cell: [2, 64, 0] }, aim: [2, 64.5, 0.5] },
    hold: { do: "hold", granted: false, item: "minecraft:stick", match: "minecraft:stick" },
    "use-item": { do: "use-item", granted: false, item: "minecraft:stick", match: "minecraft:stick" },
    "use-block": { do: "use-block", granted: false, stand: [0, 64, 0], target: { cell: [2, 64, 0] }, aim: [2, 64.5, 0.5], face: "west" },
    "use-body": { do: "use-body", granted: false, stand: [0, 64, 0], target: bodyTarget, aim: [3.5, 64.45, 0.5] },
    "strike-body": { do: "strike-body", granted: false, stand: [0, 64, 0], target: bodyTarget, aim: [3.5, 64.45, 0.5] },
    mount: { do: "mount", granted: false, stand: [0, 64, 0], target: bodyTarget, aim: [3.5, 64.45, 0.5], aboard: "vehicle/boat", vehicle_kind: "boat", body: [[3, 64, 0]] },
    dismount: { do: "dismount", granted: false, aboard: "vehicle/boat" },
    sneak: { do: "sneak", granted: false, held: true },
    jump: { do: "jump", granted: false },
    drop: { do: "drop", granted: false, item: "minecraft:stick", match: "minecraft:stick" },
    wait: { do: "wait", granted: false, for: 5 },
  };
  for (const k of INPUT_KINDS) {
    const r = rig({ blocks: k === "use-block" ? [[2, 64, 0]] : [], bodies: [pig()] });
    r.server.hotbar[0] = { item: "minecraft:stick", count: 3 };
    const result = await run(r, samples[k]);
    assert.notEqual(result.ends, "failed", `${k}: ${JSON.stringify(result.finding)}`);
    assert.equal(result.ends, wordOf(parseInput(samples[k], "/x")), k);
    answered.add(k);
  }
  process.stdout.write(`kinds answered by the performer: ${answered.size} of ${INPUT_KINDS.length}\n`);
  assert.equal(answered.size, 13);
});

// ---------------------------------------------------------------------------
// The packet is the step's (criterion 3)

test("use-block writes the cell, the face, the cursor and a rising sequence, after the pick meets the face", async () => {
  const r = rig({ blocks: [[2, 64, 0]] });
  const state = freshState();
  const raw = { do: "use-block", granted: false, stand: [0, 64, 0], target: { cell: [2, 64, 0] }, aim: [2, 64.25, 0.75], face: "west" };
  const a = await run(r, raw, state);
  const b = await run(r, raw, state);
  assert.equal(a.ends, "received");
  assert.equal(b.ends, "received");
  const places = written(r.packets, "block_place");
  assert.equal(places.length, 2);
  assert.deepEqual(places[0]!.params, {
    hand: 0,
    location: { x: 2, y: 64, z: 0 },
    direction: 4,
    cursorX: 0,
    cursorY: 0.25,
    cursorZ: 0.75,
    insideBlock: false,
    worldBorderHit: false,
    sequence: 1,
  });
  assert.equal(places[1]!.params["sequence"], 2, "the sequence rises");
  assert.equal(written(r.packets, "arm_animation").length, 0, "a use on a block writes no swing");
  // the hand: an empty hotbar slot was already selected, and nothing else was written
  assert.equal(written(r.packets, "held_item_slot").length, 0);
});

test("use-body writes the target, the main hand and the sneak the play holds", async () => {
  const r = rig({ bodies: [pig()] });
  const state = freshState();
  const raw = { do: "use-body", granted: false, stand: [0, 64, 0], target: bodyTarget, aim: [3.5, 64.45, 0.5] };
  assert.equal((await run(r, raw, state)).ends, "sent");
  assert.equal((await run(r, { do: "sneak", granted: false, held: true }, state)).ends, "performed");
  assert.equal((await run(r, raw, state)).ends, "sent");
  const uses = written(r.packets, "use_entity");
  assert.deepEqual(uses[0]!.params, { target: 7, mouse: 0, hand: 0, sneaking: false });
  assert.deepEqual(uses[1]!.params, { target: 7, mouse: 0, hand: 0, sneaking: true }, "a use made while a sneak is held writes sneaking: true");
});

test("strike-body writes an attack with the held sneak, and the swing", async () => {
  const r = rig({ bodies: [pig()] });
  r.server.hotbar[1] = { item: "minecraft:iron_sword", count: 1 };
  const result = await run(r, { do: "strike-body", granted: false, stand: [0, 64, 0], target: bodyTarget, aim: [3.5, 64.45, 0.5], item: "minecraft:iron_sword", match: "minecraft:iron_sword" });
  assert.equal(result.ends, "sent");
  assert.deepEqual(written(r.packets, "held_item_slot")[0]!.params, { slotId: 1 });
  assert.deepEqual(written(r.packets, "use_entity")[0]!.params, { target: 7, mouse: 1, sneaking: false });
  assert.deepEqual(written(r.packets, "arm_animation")[0]!.params, { hand: 0 });
});

test("drop writes status 4 for one and 3 for the stack, and the count is read", async () => {
  const r = rig();
  r.server.hotbar[0] = { item: "minecraft:stick", count: 3 };
  assert.equal((await run(r, { do: "drop", granted: false, item: "minecraft:stick", match: "minecraft:stick" })).ends, "performed");
  assert.equal((await run(r, { do: "drop", granted: false, item: "minecraft:stick", match: "minecraft:stick", all: true })).ends, "performed");
  const digs = written(r.packets, "block_dig");
  assert.deepEqual(digs.map((d) => d.params["status"]), [4, 3]);
  assert.equal(r.server.count("minecraft:stick"), 0);
});

test("a held use-item writes use_item with the body's look and its sequence, then releases after `for` ticks of the server's clock", async () => {
  const r = rig();
  r.server.hotbar[2] = { item: "minecraft:bow", count: 1 };
  const result = await run(r, { do: "use-item", granted: false, item: "minecraft:bow", match: "minecraft:bow", for: 21, facing: [5.5, 70, 0.5] });
  assert.equal(result.ends, "received");
  const order = r.packets.filter((p) => ["use_item", "server_ticks", "block_dig"].includes(p.name)).map((p) => p.name);
  // One game tick for the hand set, one for the turn to `facing`, then the use held for `for`.
  assert.deepEqual(order, ["server_ticks", "server_ticks", "use_item", "server_ticks", "block_dig"]);
  const use = written(r.packets, "use_item")[0]!.params;
  assert.equal(use["hand"], 0);
  assert.equal(use["sequence"], 1);
  assert.deepEqual(r.waits, [1, 1, 21]);
  assert.deepEqual(written(r.packets, "block_dig")[0]!.params, { status: 5, location: { x: 0, y: 0, z: 0 }, face: 0, sequence: 0 });
  const rot = use["rotation"] as { x: number; y: number };
  assert.ok(rot.y < 0, "turned up toward `facing` before the use");
});

test("hold sets a hotbar stack by the slot, and a stack elsewhere by the inventory, recorded so", async () => {
  const r = rig();
  r.server.hotbar[4] = { item: "minecraft:stick", count: 1 };
  r.server.inventory[3] = { item: "minecraft:bucket", count: 1 };
  const a = await run(r, { do: "hold", granted: false, item: "minecraft:stick", match: "minecraft:stick" });
  assert.equal(a.ends, "performed");
  assert.equal(a.by, undefined);
  assert.deepEqual(written(r.packets, "held_item_slot").at(-1)!.params, { slotId: 4 });
  const b = await run(r, { do: "hold", granted: false, item: "minecraft:bucket", match: "minecraft:bucket" });
  assert.equal(b.ends, "performed");
  assert.equal(b.by, "inventory");
  assert.equal(written(r.packets, "window_click").length, 1);
});

test("go walks the proven leg crouched while the sneak is held, and look turns forced", async () => {
  const r = rig();
  const state = freshState();
  await run(r, { do: "sneak", granted: false, held: true }, state);
  assert.equal((await perform(r.ctx, go([4, 64, 0]), state)).ends, "performed");
  assert.deepEqual(r.walked, [{ stand: [4, 64, 0], sneaking: true }]);
  const look = await run(r, { do: "look", granted: false, stand: [4, 64, 0], target: { cell: [8, 64, 0] }, aim: [8.5, 65, 0.5] }, state);
  assert.equal(look.ends, "performed");
  assert.deepEqual(written(r.packets, "look").at(-1)!.params, { force: true });
});

test("jump holds one jump for one game tick of the server's clock; wait waits on the server's clock", async () => {
  const r = rig();
  assert.equal((await run(r, { do: "jump", granted: false })).ends, "sent");
  const controls = r.packets.filter((p) => p.name === "control_jump" || p.name === "server_ticks").map((p) => `${p.name}:${JSON.stringify(p.params)}`);
  assert.deepEqual(controls.slice(0, 3), ['control_jump:{"state":true}', 'server_ticks:{"ticks":1}', 'control_jump:{"state":false}']);
  assert.deepEqual(r.waits, [1]);
  assert.equal((await run(r, { do: "wait", granted: false, for: 40 })).ends, "performed");
  assert.deepEqual(r.waits, [1, 40]);
});

test("a granted go teleports, a granted act gives its stack whole, and neither makes an input", async () => {
  const r = rig();
  const g = await run(r, { do: "go", granted: true, stand: [9, 64, 2] });
  assert.equal(g.ends, "granted");
  const a = await run(r, { do: "use-body", granted: true, stand: [0, 64, 0], target: bodyTarget, aim: [3.5, 64.45, 0.5], yields: { item: "minecraft:milk_bucket", count: 1, give: "minecraft:milk_bucket 1" } });
  assert.equal(a.ends, "granted");
  assert.ok(r.server.commands.includes("/tp @s 9.5 64 2.5"));
  assert.ok(r.server.commands.includes("/give @s minecraft:milk_bucket 1"));
  assert.equal(written(r.packets, "use_entity").length, 0);
});

test("the inputs made aboard go through the aboard seam", async () => {
  const r = rig();
  const state = freshState();
  await run(r, { do: "mount", granted: false, stand: [0, 64, 0], target: bodyTarget, aim: [3.5, 64.45, 0.5], aboard: "vehicle/boat", vehicle_kind: "boat", body: [[3, 64, 0]] }, state);
  await run(r, { do: "go", granted: false, stand: [9, 64, 0], aboard: "vehicle/boat", medium: [[3, 64, 0], [9, 64, 0]], rate: 4 }, state);
  await run(r, { do: "dismount", granted: false, aboard: "vehicle/boat" }, state);
  assert.deepEqual(r.aboardCalls, ["mount", "go", "dismount"]);
});

// ---------------------------------------------------------------------------
// Each finding red on its own planted cause, and silent without it

test("target: no tracked body of the kind matches the selector", async () => {
  const raw = { do: "use-body", granted: false, stand: [0, 64, 0], target: bodyTarget, aim: [3.5, 64.45, 0.5] };
  const clean = await run(rig({ bodies: [pig()] }), raw);
  assert.equal(clean.finding, undefined);
  const red = await run(rig({ bodies: [pig()], uuidMatches: new Set() }), raw);
  assert.equal(red.ends, "failed");
  assert.equal(red.finding?.class, "target");
  assert.match(red.finding!.says, /no pig within 4 blocks of \[3\.5,64,0\.5\] is @e\[/);
});

test("pick: a block laid in front of the pressed block is named", async () => {
  const raw = { do: "use-block", granted: false, stand: [0, 64, 0], target: { cell: [3, 64, 0] }, aim: [3, 64.5, 0.5], face: "west" };
  const clean = await run(rig({ blocks: [[3, 64, 0]] }), raw);
  assert.equal(clean.finding, undefined, JSON.stringify(clean));
  const redRig = rig({ blocks: [[3, 64, 0], [2, 65, 0], [2, 64, 0]] });
  const red = await run(redRig, raw);
  assert.equal(red.finding?.class, "pick");
  assert.match(red.finding!.says, /lands on the west face of minecraft:stone at \[2,64,0\]/);
  assert.equal(written(redRig.packets, "block_place").length, 0, "no packet is written for a click that lands elsewhere");
});

test("pick: a block in front of a body takes the click", async () => {
  const raw = { do: "use-body", granted: false, stand: [0, 64, 0], target: bodyTarget, aim: [3.5, 64.45, 0.5] };
  const red = await run(rig({ bodies: [pig()], blocks: [[2, 64, 0], [2, 65, 0]] }), raw);
  assert.equal(red.finding?.class, "pick");
  assert.match(red.finding!.says, /lands on minecraft:stone at \[2,65,0\] first/);
});

test("input: a hand that does not hold, a look not turned, a sneak not set, a drop that dropped nothing", async () => {
  const hold = { do: "hold", granted: false, item: "minecraft:stick", match: "minecraft:stick" };
  const look = { do: "look", granted: false, stand: [0, 64, 0], target: { cell: [5, 64, 0] }, aim: [5.5, 65, 0.5] };
  const sneak = { do: "sneak", granted: false, held: true };
  const drop = { do: "drop", granted: false, item: "minecraft:stick", match: "minecraft:stick" };
  for (const [raw, plant] of [[hold, "slot"], [look, "turn"], [sneak, "sneak"], [drop, "drop"]] as const) {
    const clean = rig();
    clean.server.hotbar[3] = { item: "minecraft:stick", count: 2 };
    clean.server.rot = [0, 0];
    assert.notEqual((await run(clean, raw)).ends, "failed", `${raw.do} clean`);
    const red = rig();
    red.server.hotbar[3] = { item: "minecraft:stick", count: 2 };
    if (plant === "drop") red.server.selected = 3;
    red.server.plant.add(plant);
    const result = await run(red, raw);
    assert.equal(result.ends, "failed", raw.do);
    assert.equal(result.finding?.class, "input", `${raw.do}: ${JSON.stringify(result.finding)}`);
  }
});

test("leg: a walk that stops short, and a stance the server does not hold the body in", async () => {
  const stopped = await perform(rig({ walkStops: "no path past [2,64,0]" }).ctx, go([5, 64, 0]), freshState());
  assert.equal(stopped.finding?.class, "leg");
  assert.match(stopped.finding!.says, /no path past/);
  const r = rig();
  r.server.plant.add("stuck");
  const stuck = await perform(r.ctx, go([5, 64, 0]), freshState());
  assert.equal(stuck.finding?.class, "leg");
  assert.match(stuck.finding!.says, /the server holds it in \[0,64,0\]/);
});

test("refused: a jump aboard, a sneak in the saddle, a mount while sneaking, and a granted step's command the server refuses", async () => {
  const state: PerformerState = { ...freshState(), aboard: "vehicle/boat" };
  const jump = await run(rig(), { do: "jump", granted: false, aboard: "vehicle/boat" }, state);
  assert.equal(jump.finding?.class, "refused");
  const sneak = await run(rig(), { do: "sneak", granted: false, held: true, aboard: "vehicle/boat" }, state);
  assert.equal(sneak.finding?.class, "refused");
  const r = rig();
  const mount = await run(r, { do: "mount", granted: false, stand: [0, 64, 0], target: bodyTarget, aim: [3.5, 64.45, 0.5], aboard: "vehicle/boat", vehicle_kind: "boat", body: [[3, 64, 0]] }, { ...freshState(), sneaking: true });
  assert.equal(mount.finding?.class, "refused");
  assert.deepEqual(r.aboardCalls, [], "no packet and no seam call for a refused input");
  const g = rig();
  g.server.plant.add("refuse");
  const granted = await run(g, { do: "go", granted: true, stand: [9, 64, 2] });
  assert.equal(granted.finding?.class, "refused");
  assert.match(granted.finding!.says, /Unknown or incomplete command/);
  // silent without the cause
  assert.equal((await run(rig(), { do: "jump", granted: false })).finding, undefined);
  assert.equal((await run(rig(), { do: "go", granted: true, stand: [9, 64, 2] })).finding, undefined);
});

test("an unacknowledged use fails as input; a yield that does not come fails as yield", async () => {
  const r = rig();
  r.server.plant.add("noack");
  r.server.hotbar[0] = { item: "minecraft:snowball", count: 4 };
  const noack = await run(r, { do: "use-item", granted: false, item: "minecraft:snowball", match: "minecraft:snowball" });
  assert.equal(noack.finding?.class, "input");
  const y = rig({ bodies: [pig()] });
  y.server.hotbar[0] = { item: "minecraft:bucket", count: 1 };
  const result = await run(y, { do: "use-body", granted: false, stand: [0, 64, 0], target: bodyTarget, aim: [3.5, 64.45, 0.5], item: "minecraft:bucket", match: "minecraft:bucket", yields: { item: "minecraft:milk_bucket", count: 1, give: "minecraft:milk_bucket 1" } });
  assert.equal(result.ends, "failed");
  assert.equal(result.finding?.class, "yield");
});
