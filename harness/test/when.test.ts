import { test } from "node:test";
import assert from "node:assert/strict";
import { missingItems } from "../src/executor/when.ts";
import type { WhenStep } from "../src/critical-path.ts";

test("a when step names the items the bot does not carry, by their unnamespaced name", () => {
  const step: WhenStep = {
    action: "when",
    objective: "obj/feed",
    items: ["minecraft:wheat", "minecraft:stick"],
    hand: "minecraft:wheat",
  };
  assert.deepEqual(missingItems(step, ["wheat"]), ["minecraft:stick"]);
  assert.deepEqual(missingItems(step, ["stick", "wheat"]), []);
});
