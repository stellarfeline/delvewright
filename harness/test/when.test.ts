import { test } from "node:test";
import assert from "node:assert/strict";
import { entryOrder, missingItems } from "../src/executor/when.ts";
import type { WhenStep } from "../src/critical-path.ts";

test("a when step names the items the bot does not carry, by their unnamespaced name", () => {
  const step: WhenStep = {
    action: "when",
    objective: "obj/feed",
    items: ["minecraft:wheat", "minecraft:stick"],
    hand: "minecraft:wheat",
    sets: [],
  };
  assert.deepEqual(missingItems(step, ["wheat"]), ["minecraft:stick"]);
  assert.deepEqual(missingItems(step, ["stick", "wheat"]), []);
});

test("a when step's blocks are set in order: each with its own stand first, a lapsing one from the step's stand", () => {
  const row = (input: "use" | "touch" | "shot", hold: string, stand?: [number, number, number]) => ({
    cell: [1, 2, 3] as const,
    block: "minecraft:lever",
    input,
    property: "powered",
    value: "true",
    hold,
    ...(stand ? { stand } : {}),
  });
  const lever = row("use", "stays", [0, 2, 3]);
  const target = row("shot", "lapses=8", [9, 2, 3]);
  const plate = row("touch", "while");
  const button = row("use", "lapses=20");
  const step: WhenStep = {
    action: "when",
    objective: "obj/vault",
    items: [],
    hand: null,
    sets: [lever, plate, button, target],
  };
  const order = entryOrder(step);
  assert.deepEqual(order.before, [lever, target]);
  assert.deepEqual(order.atStand, [button]);
});
