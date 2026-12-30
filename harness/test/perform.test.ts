// spec-0150 round 1: the performer, on foot, over a scripted client and server.
//
// The server here is a table of what the pinned server answers to the commands the
// performer sends (`input.ts` writes each one): where the body stands, how it
// looks, what each slot holds, its sneak, the counts of a stack. The client is the
// subset of a mineflayer bot the performer drives, recording every packet it is
// asked to write. Nothing here models what the game does with an input: a planted
// failure is a server that answers otherwise.

import { leafStandsOpen } from "../src/movement.ts";
import { test } from "node:test";
import assert from "node:assert/strict";

import type { PerformStep, Vec3Tuple } from "../src/critical-path.ts";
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
import { CENTRE_TOLERANCE, heldInput, perform, standsIn, YIELD_WINDOW_TICKS } from "../src/executor/perform.ts";
import { bodyTarget, pig, rig, written } from "./perform-rig.ts";
import type { TrackedBody } from "../src/executor/perform.ts";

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
  // A use made from a seat has no stance (spec-0150 §2): the gallery's act from a skiff's seat.
  const seated = parseInput({ aboard: "vehicle/yard-skiff", aim: [521.056, 65.923, 150.0], do: "use-block", face: "north", granted: false, target: { cell: [521, 65, 150] } }, "/p");
  assert.equal(seated.stand, undefined);
  assert.throws(() => parseInput({ do: "use-block", granted: false, aim: [1, 64.5, 0.5], face: "west", target: { cell: [1, 64, 0] } }, "/p"), /needs `stand`/, "on foot it needs its stance");
  assert.throws(() => parseInput({ do: "mount", granted: false, aboard: "vehicle/b", target: bodyTarget, aim: [3.5, 64.45, 0.5], vehicle_kind: "boat", body: [[3, 64, 0]] }, "/p"), /needs `stand`/, "a mount is made on foot");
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
  assert.equal(INPUT_KINDS.length, 14);
  assert.deepEqual(refused.sort(), ["jump aboard", "sneak aboard"]);
  assert.match(refusalOf({ do: "mount", granted: false } as Input, { sneaking: true, aboard: undefined }) ?? "", /mount made while a sneak is held/);
});

test("every kind is answered by the performer: fourteen of fourteen", async () => {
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
    answer: { do: "answer", granted: false, confirm: "confirm/the-lid", says: "no", commands: ["/trigger dw.cf set 11"] },
  };
  for (const k of INPUT_KINDS) {
    const r = rig({ blocks: k === "use-block" ? [[2, 64, 0]] : [], bodies: [pig()], asked: ["confirm/the-lid no"] });
    r.server.hotbar[0] = { item: "minecraft:stick", count: 3 };
    const result = await run(r, samples[k]);
    assert.notEqual(result.ends, "failed", `${k}: ${JSON.stringify(result.finding)}`);
    assert.equal(result.ends, wordOf(parseInput(samples[k], "/x")), k);
    answered.add(k);
  }
  process.stdout.write(`kinds answered by the performer: ${answered.size} of ${INPUT_KINDS.length}\n`);
  assert.equal(answered.size, 14);
});

test("an answer to a question that never came is a failed input", async () => {
  const says = { do: "answer", granted: false, confirm: "confirm/the-lid", says: "yes", commands: ["/trigger dw.cf set 10"] };
  const result = await run(rig({ asked: ["confirm/the-lid no"] }), says);
  assert.equal(result.ends, "failed");
  assert.match(result.finding!.says, /no question of confirm\/the-lid came/);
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

test("an empty hand with every hotbar slot full: the last slot's stack moves into the inventory, never dropped", async () => {
  const r = rig({ bodies: [pig()] });
  for (let n = 0; n < 9; n += 1) r.server.hotbar[n] = { item: "minecraft:stick", count: 1 };
  r.server.selected = 0;
  const raw = { do: "use-body", granted: false, stand: [0, 64, 0], target: bodyTarget, aim: [3.5, 64.45, 0.5] };
  const used = await run(r, raw);
  assert.equal(used.ends, "sent", JSON.stringify(used.finding));
  assert.equal(used.by, "inventory");
  assert.deepEqual(written(r.packets, "window_click")[0]!.params, { slot: 44, to: 9 });
  assert.equal(r.server.count("minecraft:stick"), 9, "nothing was dropped");
  assert.equal(written(r.packets, "block_dig").length, 0);
  // With the inventory full too, the step fails by name.
  const full = rig({ bodies: [pig()] });
  for (let n = 0; n < 9; n += 1) full.server.hotbar[n] = { item: "minecraft:stick", count: 1 };
  for (let n = 0; n < 27; n += 1) full.server.inventory[n] = { item: "minecraft:dirt", count: 1 };
  full.server.selected = 0;
  const red = await run(full, raw);
  assert.equal(red.finding?.class, "input");
  assert.match(red.finding!.says, /no slot of the inventory to move a stack into/);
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

test("an act made from where the body already stands tells the walker, whose leg into it is walked", async () => {
  const r = rig();
  const at: Vec3Tuple = [4, 64, 0];
  assert.equal((await perform(r.ctx, go(at), freshState())).ends, "performed");
  assert.deepEqual(r.heldAt, []);
  await run(r, { do: "look", granted: false, stand: at, target: { cell: [8, 64, 0] }, aim: [8.5, 65, 0.5] });
  assert.equal(r.walked.length, 1, "the look walks nowhere");
  assert.deepEqual(r.heldAt, [at]);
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

test("the inputs made aboard go through the aboard seam; a mount is the performer's click on the vehicle's body first", async () => {
  const r = rig({ bodies: [pig()] });
  const state = freshState();
  await run(r, { do: "mount", granted: false, stand: [0, 64, 0], target: bodyTarget, aim: [3.5, 64.45, 0.5], aboard: "vehicle/boat", vehicle_kind: "boat", body: [[3, 64, 0]] }, state);
  await run(r, { do: "go", granted: false, stand: [9, 64, 0], aboard: "vehicle/boat", medium: [[3, 64, 0], [9, 64, 0]], rate: 4 }, state);
  await run(r, { do: "dismount", granted: false, aboard: "vehicle/boat" }, state);
  assert.deepEqual(r.aboardCalls, ["mount", "go", "dismount"]);
  assert.deepEqual(written(r.packets, "use_entity").map((p) => p.params), [{ target: 7, mouse: 0, hand: 0, sneaking: false }], "the mount's click: use_entity on the body found");
  assert.deepEqual(written(r.packets, "look").at(-1)!.params, { force: true }, "turned to the aim");
});

test("a mount whose vehicle's body is not there fails as target, and the seam is never asked", async () => {
  const r = rig({ bodies: [pig()], uuidMatches: new Set() });
  const m = await run(r, { do: "mount", granted: false, stand: [0, 64, 0], target: bodyTarget, aim: [3.5, 64.45, 0.5], aboard: "vehicle/boat", vehicle_kind: "boat", body: [[3, 64, 0]] });
  assert.equal(m.finding?.class, "target");
  assert.deepEqual(r.aboardCalls, []);
  assert.equal(written(r.packets, "use_entity").length, 0);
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

test("pick: the target cell is met by the outline the export states, not the library's full cell", async () => {
  // A floor button at [2,64,0]: the library holds no collision for it, so its
  // shape is the whole cell; the export states its outline, and the click is
  // aimed at its top (spec-0150 §2.1).
  const outline = [{ lo: [2.3125, 64, 0.375], hi: [2.6875, 64.125, 0.625] }];
  const raw = { do: "use-block", granted: false, stand: [0, 64, 0], target: { cell: [2, 64, 0], outline }, aim: [2.5, 64.125, 0.5], face: "up" };
  const met = await run(rig({ blocks: [[2, 64, 0]] }), raw);
  assert.equal(met.finding, undefined, JSON.stringify(met));
  const { outline: _o, ...bare } = raw.target;
  const red = await run(rig({ blocks: [[2, 64, 0]] }), { ...raw, target: bare });
  assert.equal(red.finding?.class, "pick");
  assert.match(red.finding!.says, /lands on the west face of minecraft:stone at \[2,64,0\], not the up face/);
  assert.throws(() => parseInput({ ...raw, target: { ...bodyTarget, outline } }, "/p"), /not an outline/);
});

test("a press on a door, a trapdoor or a fence gate is red when the leaf does not stand as the path states", async () => {
  const at = (open?: boolean) => ({ do: "use-block", granted: false, stand: [0, 64, 0], target: { cell: [2, 64, 0], ...(open === undefined ? {} : { open }) }, aim: [2, 64.5, 0.5], face: "west" });
  const live = (open?: boolean) => rig({ blocks: [[2, 64, 0]], leaves: open === undefined ? {} : { "2,64,0": open } });
  for (const stated of [undefined, false, true]) {
    for (const stands of [undefined, false, true]) {
      const r = live(stands);
      const out = await run(r, at(stated));
      const made = written(r.packets, "block_place").length;
      if (stated === stands) {
        assert.equal(out.finding, undefined, JSON.stringify(out));
        assert.equal(made, 1);
      } else {
        assert.equal(out.finding?.class, "target", `${stated} against ${stands}: ${JSON.stringify(out)}`);
        assert.equal(made, 0, "the press is not made");
      }
    }
  }
  assert.throws(() => parseInput({ ...at(true), target: { ...bodyTarget, open: true } }, "/p"), /does not stand open or shut/);
  assert.throws(() => parseInput({ ...at(true), opens: [] }, "/p"), /non-empty list of cells/);
  assert.deepEqual(parseInput({ ...at(true), opens: [[2, 64, 0]] }, "/p").opens, [[2, 64, 0]]);
});

test("the leaves a hand opens are read from the block the client holds, and an iron one is none", () => {
  const block = (name: string, open?: boolean) => ({ name, getProperties: () => (open === undefined ? {} : { open }) });
  for (const name of ["oak_door", "oak_trapdoor", "oak_fence_gate", "copper_door"]) {
    assert.equal(leafStandsOpen(block(name, true)), true, name);
    assert.equal(leafStandsOpen(block(name, false)), false, name);
  }
  for (const name of ["iron_door", "iron_trapdoor", "barrel", "stone"]) assert.equal(leafStandsOpen(block(name, true)), undefined, name);
});

test("an act from a seat turns and picks from where the server holds the rider", async () => {
  // The library moves a rider's body with its vehicle, not to the seat the
  // server holds it in (the live gallery walk: the skiff's lever, aimed from
  // the rider's eye, met nothing from the client's). The server holds the
  // rider at [0.5,64,0.5]; the client's body stands at [0.5,64,3.5].
  const raw = { do: "use-block", granted: false, aboard: "vehicle/boat", target: { cell: [2, 64, 0] }, aim: [2, 64.5, 0.5], face: "west" };
  const r = rig({ blocks: [[2, 64, 0]] });
  const at = { x: 0.5, y: 64, z: 3.5, set(x: number, y: number, z: number) { at.x = x; at.y = y; at.z = z; } };
  (r.entity as { position: unknown }).position = at;
  const state = { ...freshState(), aboard: "vehicle/boat" };
  const met = await run(r, raw, state);
  assert.equal(met.finding, undefined, JSON.stringify(met));
  assert.deepEqual([at.x, at.y, at.z], [0.5, 64, 0.5], "the rider's body is put where the server holds it");
});

test("pick: a block the export says the ray crosses is met by its stated outline", async () => {
  // A rail in the cell in front of the body: the library holds no collision
  // for it and the pick took its whole cell (the live gallery walk: the hall
  // cart's mount met the rail under it). The export states its outline.
  const raw = { do: "use-body", granted: false, stand: [0, 64, 0], target: bodyTarget, aim: [3.05, 64.3, 0.5] };
  const red = await run(rig({ bodies: [pig()], blocks: [[2, 64, 0]] }), raw);
  assert.equal(red.finding?.class, "pick", JSON.stringify(red));
  const crosses = [{ cell: [2, 64, 0], outline: [{ lo: [2, 64, 0], hi: [3, 64.125, 1] }] }];
  const met = await run(rig({ bodies: [pig()], blocks: [[2, 64, 0]] }), { ...raw, crosses });
  assert.equal(met.finding, undefined, JSON.stringify(met));
});

test("a look from a seat is written by the performer: the library sends none while mounted", async () => {
  // The live gallery walk: the play's look at the frog from the skiff was
  // 122.72° off on the server, because the library's physics loop, which
  // sends a look, stops at a mount. The scripted server takes a look only
  // from a written `look` packet here (`turn` planted: the library's look
  // never reaches it).
  const raw = { do: "look", granted: false, aboard: "vehicle/boat", target: { cell: [5, 64, 0] }, aim: [5.5, 65, 0.5] };
  const r = rig({
    onWrite: (name, params, server) => {
      if (name === "look") server.rot = [params["yaw"] as number, params["pitch"] as number];
    },
  });
  r.server.plant.add("turn");
  const state = { ...freshState(), aboard: "vehicle/boat" };
  const met = await run(r, raw, state);
  assert.equal(met.finding, undefined, JSON.stringify(met));
  assert.equal(written(r.packets, "look").filter((p) => p.params["yaw"] !== undefined).length, 1, "one look written");
  // On foot no look packet is written by the performer: the library sends it.
  const foot = rig({ blocks: [] });
  await run(foot, { do: "look", granted: false, stand: [0, 64, 0], target: { cell: [5, 64, 0] }, aim: [5.5, 65, 0.5] });
  assert.equal(written(foot.packets, "look").filter((p) => p.params["yaw"] !== undefined).length, 0);
});

test("a carry's landing is stated by the export, never inferred from the input before it", () => {
  // The live gallery walk: the play's `go` after its dismount walks the leg
  // its proof judged, and was taken as a landing because a dismount came
  // before it; its leg was never consumed, and the next walk matched none.
  assert.equal(parseInput({ do: "go", granted: false, stand: [514, 65, 136], landing: true }, "/p").landing, true);
  assert.equal(parseInput({ do: "go", granted: false, stand: [517, 66, 142] }, "/p").landing, undefined);
  assert.throws(() => parseInput({ do: "go", granted: false, stand: [0, 64, 0], landing: false }, "/p"), /only as `true`/);
  assert.throws(() => parseInput({ do: "wait", granted: false, for: 1, landing: true }, "/p"), /takes no `landing`/);
});

test("a pick reads the mounted bodies where the server holds them, not where the client last heard of them", async () => {
  // A sitter summoned between the eye and the pig, then carried away: the client
  // still holds it at the mark until the riders are put in their places.
  const ghost: TrackedBody = { hitbox: { id: 9, name: "mannequin", position: { x: 1.5, y: 64, z: 0.5 }, width: 0.6, height: 1.8 }, uuid: "u-sit", type: "mannequin" };
  const at = { away: false };
  const raw = { do: "use-body", granted: false, stand: [0, 64, 0], target: bodyTarget, aim: [3.05, 64.45, 0.5] };
  const seen = rig({ bodies: () => (at.away ? [pig()] : [pig(), ghost]), onRiders: () => (at.away = true) });
  const made = await run(seen, raw);
  assert.equal(made.ends, "sent", JSON.stringify(made));
  assert.deepEqual(seen.riderAsks.map((a) => a.radius), [4, 6], "asked before the target is looked for, and before the pick");
  // One that truly sits there still takes the click.
  const red = await run(rig({ bodies: [pig(), ghost] }), raw);
  assert.equal(red.finding?.class, "pick");
  assert.match(red.finding!.says, /mannequin/);
  // A pick at a block asks too.
  const block = rig({ blocks: [[2, 65, 0]] });
  await run(block, { do: "use-block", granted: false, stand: [0, 64, 0], target: { cell: [2, 65, 0] }, aim: [2, 65.5, 0.5], face: "west" });
  assert.equal(block.riderAsks.length, 1);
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

test("a press the path walks nothing into is made from where the story holds the body, and the pick judges it there", async () => {
  // The scene lowered the floor under the body by half a block and walled it in.
  const raw = { do: "use-body", granted: false, stand: [0, 64, 0], target: bodyTarget, aim: [3.05, 64.45, 0.5] };
  const sunk = (blocks: Vec3Tuple[] = [], z = 0.5) => {
    const r = rig({ bodies: [pig()], blocks, walkStops: "no path" });
    r.entity.position = { x: 0.5, y: 63.5, z };
    r.server.pos = [0.5, 63.5, z];
    return r;
  };
  const held = (r: ReturnType<typeof rig>) => perform(r.ctx, parseInput(raw, "/steps/0"), freshState(), true);
  const r = sunk();
  const made = await held(r);
  assert.equal(made.ends, "sent", JSON.stringify(made));
  assert.match(made.reading!, /made with no walk, from where the server holds the body, \[0\.5, 63\.5, 0\.5\]/);
  assert.equal(r.walked.length, 0);
  assert.equal(written(r.packets, "use_entity").length, 1);
  // Nothing is forgiven: a block between, and a body too far away, still fail the press.
  for (const bad of [sunk([[1, 64, 0], [1, 65, 0]]), sunk([], -3.5)]) {
    const red = await held(bad);
    assert.equal(red.finding?.class, "pick", JSON.stringify(red));
    assert.equal(written(bad.packets, "use_entity").length, 0);
  }
  // The same press with a walk into it owes its stance.
  assert.equal((await run(sunk(), raw)).finding?.class, "leg");

  const step = (of: PerformStep["of"], steps: Input[]): PerformStep => ({ action: "perform", of, given: [], steps, passes: [], tries: 1 });
  const press = parseInput(raw, "/steps/0");
  const verb = { verb: "trigger", id: "trigger/cord" } as PerformStep["of"];
  const play = { play: "play/ring", premise: "a".repeat(64), for: { trigger: "trigger/bell" } } as PerformStep["of"];
  assert.equal(heldInput(step(verb, [press]), 0), true);
  assert.equal(heldInput(step(verb, [go([0, 64, 0]), press]), 1), false, "a walk leads to it");
  assert.equal(heldInput(step(verb, [go([0, 64, 0])]), 0), false, "a `go` is the walk");
  assert.equal(heldInput(step(play, [press]), 0), false, "a play's stance is its author's");
});

test("a stance on a low block is the cell above it, as the build counts it", async () => {
  const box = (cell: Vec3Tuple, lo: Vec3Tuple, hi: Vec3Tuple) => (x: number, y: number, z: number) =>
    x === cell[0] && y === cell[1] && z === cell[2]
      ? [{ min: { x: x + lo[0], y: y + lo[1], z: z + lo[2] }, max: { x: x + hi[0], y: y + hi[1], z: z + hi[2] } }]
      : [];
  // The town's lying chain: 6.5 to 9.5 sixteenths, the body read at 55.594.
  const chain = box([122, 55, 487], [0, 6.5 / 16, 6.5 / 16], [1, 9.5 / 16, 9.5 / 16]);
  assert.equal(standsIn([122.5, 55.59375, 487.41], [122, 56, 487], chain), true);
  assert.equal(standsIn([122.5, 55.59375, 487.02], [122, 56, 487], chain), false, "the body is off the chain");
  assert.equal(standsIn([122.5, 55.2, 487.41], [122, 56, 487], chain), false, "the feet are not on its top");
  assert.equal(standsIn([122.5, 55, 487.41], [122, 56, 487], () => []), false, "nothing bears it: one lower");
  assert.equal(standsIn([122.5, 54.59375, 487.41], [122, 56, 487], chain), false, "two lower");
  assert.equal(standsIn([122.5, 55.59375, 487.41], [123, 56, 487], chain), false, "another column");
  const slab = box([0, 63, 0], [0, 0, 0], [1, 0.5, 1]);
  assert.equal(standsIn([1.2, 63.5, 0.5], [1, 64, 0], slab), true, "borne by the neighbour it overhangs");
  assert.equal(standsIn([0.5, 64, 0.5], [0, 64, 0], () => []), true, "in the cell itself");

  // Through the walk: the server's reading is what is judged.
  const r = rig();
  const world = r.ctx.world();
  r.ctx.world = () => ({ ...world, shapes: box([5, 63, 0], [0, 0, 0], [1, 0.875, 1]) });
  r.ctx.walker.walk = async () => {
    r.server.pos = [5.5, 63.875, 0.5];
    return undefined;
  };
  const made = await perform(r.ctx, go([5, 64, 0]), freshState());
  assert.equal(made.ends, "performed", JSON.stringify(made));
  assert.match(made.reading!, /on the block at \[5,63,0\], at y 63\.875, which is standing in \[5,64,0\]/);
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

test("a look is turned from its stance's centre: a body off it is brought there, and a server that does not hold it there fails as leg", async () => {
  // Live run 5 of the closing round: the walk left the body off the centre of
  // the works' shot stance, and twenty arrows loosed along the proven arc
  // missed the bullseye the build proved from the centre.
  const look = { do: "look", granted: false, stand: [0, 64, 0], target: { cell: [2, 64, 0] }, aim: [2, 64.5, 0.5] };
  const r = rig();
  const pos = r.entity.position as { x: number; y: number; z: number; set?(x: number, y: number, z: number): void };
  pos.x = 0.31;
  pos.z = 0.74;
  r.server.pos = [0.31, 64, 0.74];
  pos.set = (x, y, z) => {
    pos.x = x;
    pos.y = y;
    pos.z = z;
    r.server.pos = [x, y, z];
  };
  const centred = await run(r, look);
  assert.equal(centred.finding, undefined, JSON.stringify(centred));
  assert.deepEqual(r.server.pos, [0.5, 64, 0.5]);
  // The server keeps the body where it was: the step fails as leg, naming where.
  const stuck = rig();
  const at = stuck.entity.position as { x: number; y: number; z: number; set?(x: number, y: number, z: number): void };
  at.x = 0.31;
  stuck.server.pos = [0.31, 64, 0.5];
  at.set = (x, y, z) => {
    at.x = x;
    at.y = y;
    at.z = z;
  };
  const red = await run(stuck, look);
  assert.equal(red.finding?.class, "leg");
  assert.match(red.finding!.says, /could not be brought to the centre of \[0,64,0\]: the server holds it at \[0\.31, 64, 0\.5\]/);
  // Within the tolerance nothing is moved.
  const near = rig();
  (near.entity.position as { x: number }).x = 0.5 + CENTRE_TOLERANCE / 2;
  near.server.pos = [0.5 + CENTRE_TOLERANCE / 2, 64, 0.5];
  assert.equal((await run(near, look)).finding, undefined);
});

test("every act aimed from a stance is made from its centre: the town's boat, mounted from a body the walk left 0.19 behind it", async () => {
  // The festival town's ride, as the live bot met it: the boat at its mark,
  // the walk's body at z 471.31 in the stance [113, 64, 471]. The build proved
  // the click from the centre, where the ray at the aim enters the boat at 2.93
  // blocks; from where the walk left the body it enters at 3.02, past the
  // client's 3.0, and the pick met nothing.
  const boat = (): TrackedBody => ({
    hitbox: { id: 50, name: "oak_boat", position: { x: 113.5, y: 62.523, z: 473.5 }, width: 1.375, height: 0.5625 },
    uuid: "u-boat",
    type: "oak_boat",
  });
  const target = { body: "@e[tag=dw_vehicle_boat_1]", kind: "minecraft:oak_boat", at: [113.5, 62.523, 473.5], box: { lo: [112.8125, 62.523, 472.8125], hi: [114.1875, 63.0855, 474.1875] } };
  const aim = [112.935, 63.086, 472.859];
  const offCentre = () => {
    const r = rig({ bodies: [boat()] });
    const pos = r.entity.position as { x: number; y: number; z: number; set?(x: number, y: number, z: number): void };
    pos.x = 113.5;
    pos.y = 64;
    pos.z = 471.31;
    r.server.pos = [113.5, 64, 471.31];
    pos.set = (x, y, z) => {
      pos.x = x;
      pos.y = y;
      pos.z = z;
      r.server.pos = [x, y, z];
    };
    return r;
  };
  const acts: Record<string, Record<string, unknown>> = {
    mount: { do: "mount", granted: false, stand: [113, 64, 471], target, aim, aboard: "vehicle/boat-1", vehicle_kind: "boat", body: [[113, 62, 473], [113, 63, 473]] },
    "use-body": { do: "use-body", granted: false, stand: [113, 64, 471], target, aim },
    "strike-body": { do: "strike-body", granted: false, stand: [113, 64, 471], target, aim },
  };
  for (const [kind, raw] of Object.entries(acts)) {
    const r = offCentre();
    const made = await run(r, raw);
    assert.equal(made.finding, undefined, `${kind}: ${JSON.stringify(made)}`);
    assert.deepEqual(r.server.pos, [113.5, 64, 471.5], `${kind}: made from the stance's centre`);
    assert.equal(written(r.packets, "use_entity").length, 1, `${kind}: the click was written`);
  }
  // A use on a block is brought to the centre as well.
  const r = offCentre();
  r.server.hotbar[0] = null;
  const used = await run(r, { do: "use-block", granted: false, stand: [113, 64, 471], target: { cell: [113, 63, 473] }, aim: [113.5, 64, 473.5], face: "up" });
  assert.deepEqual(r.server.pos, [113.5, 64, 471.5], `use-block: made from the stance's centre (${JSON.stringify(used)})`);
});

test("a yield that lands after the first read is read in the window, and one that never lands fails after it", async () => {
  // Live run 2 of the closing round: the salmon was bucketed (its advancement
  // granted) after the one read that followed the use had answered 0. The
  // scripted server here lands the bucket only once a game tick has passed
  // after the use.
  let usedAt = -1;
  const late = rig({ bodies: [pig()], onWrite: (name) => { if (name === "use_entity") usedAt = late.packets.length; } });
  late.server.hotbar[0] = { item: "minecraft:bucket", count: 1 };
  const answer = late.server.answer.bind(late.server);
  late.server.answer = (c: string) => {
    if (usedAt >= 0 && late.packets.slice(usedAt).some((p) => p.name === "server_ticks")) {
      late.server.hotbar[0] = { item: "minecraft:milk_bucket", count: 1 };
    }
    return answer(c);
  };
  const use = { do: "use-body", granted: false, stand: [0, 64, 0], target: bodyTarget, aim: [3.5, 64.45, 0.5], item: "minecraft:bucket", match: "minecraft:bucket", yields: { item: "minecraft:milk_bucket", count: 1, give: "minecraft:milk_bucket 1" } };
  const landed = await run(late, use);
  assert.equal(landed.finding, undefined, JSON.stringify(landed));
  assert.equal(landed.ends, "sent");
  // Never landing: read once a tick for the whole window, then failed.
  let at = -1;
  const never = rig({ bodies: [pig()], onWrite: (name) => { if (name === "use_entity") at = never.packets.length; } });
  never.server.hotbar[0] = { item: "minecraft:bucket", count: 1 };
  const none = await run(never, use);
  assert.equal(none.finding?.class, "yield");
  const waited = never.packets.slice(at).filter((p) => p.name === "server_ticks").length;
  assert.equal(waited, YIELD_WINDOW_TICKS);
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
