import { test } from "node:test";
import assert from "node:assert/strict";
import {
  CRITICAL_PATH_FORMAT_VERSION,
  CriticalPathParseError,
  describeKeepOut,
  insideCompletion,
  landingCarrier,
  parseCriticalPath as parseStrict,
  parseCriticalPathJson as parseStrictJson,
  pursuersOf,
  reachGoal,
  parseCensus,
} from "../src/critical-path.ts";
import type { KeepOut, ReachCompletion } from "../src/critical-path.ts";

/**
 * Every step a fixture here writes is walked beside nobody unless it says so:
 * the fixtures predate format 6, so the empty `pursuers` row the wire requires
 * is filled in where a step omits it. The format-6 refusals are asserted
 * against the strict parser itself (`parseStrict`).
 */
function fillPursuers(raw: unknown): unknown {
  if (raw === null || typeof raw !== "object" || Array.isArray(raw)) return raw;
  const steps = (raw as Record<string, unknown>)["steps"];
  if (!Array.isArray(steps)) return raw;
  return {
    ...(raw as Record<string, unknown>),
    steps: steps.map((s) =>
      s !== null && typeof s === "object" && !Array.isArray(s) && !("pursuers" in s)
        ? { ...(s as Record<string, unknown>), pursuers: [] }
        : s,
    ),
  };
}
const parseCriticalPath = (raw: unknown) => parseStrict(fillPursuers(raw));
const parseCriticalPathJson = (text: string) => {
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch {
    return parseStrictJson(text);
  }
  return parseStrict(fillPursuers(raw));
};

// The canonical spec-0002 example (amended 2026-07-30), as a fresh object per call
// so tests can mutate.
function validRaw(): Record<string, unknown> {
  return {
    version: "0.2.0",
    format_version: CRITICAL_PATH_FORMAT_VERSION,
    campaign_id: "hello-world",
    non_combatants: {
      kinds: ["mannequin", "villager"],
      ambiguous: [],
      examined: 2,
      unbound: false,
    },
    story_bodies: {
      bodies: [
        {
          select: "tag=dw_wave_goat",
          of: "wave/goat",
          reads: ["its `on_kill`"],
          waves: ["wave/goat"],
        },
      ],
      examined: 3,
    },
    steps: [
      {
        action: "select-class",
        class: "class/wanderer",
        command: "/trigger dw.class set 1",
      },
      {
        action: "talk-to",
        objective: "obj/greet",
        npc: "npc/keeper",
        pos: [8, 65, 12],
        command: "/trigger dw.dlg_keeper set 2",
      },
      {
        action: "reach",
        objective: "obj/exit",
        anchor: "anchor/exit",
        pos: [8, 65, 24],
        radius: 2,
        completion: { kind: "cube", lo: [6, 63, 22], hi: [10, 67, 26] },
      },
      {
        action: "assert-complete",
        scoreboard: { objective: "dw.campaign", value: 1 },
      },
    ],
  };
}

test("parses the canonical spec-0002 critical path", () => {
  const path = parseCriticalPath(validRaw());
  assert.equal(path.version, validRaw()["version"]);
  assert.equal(path.campaignId, "hello-world");
  assert.equal(path.steps.length, 4);

  const [select, talk, reach, done] = path.steps;
  assert.deepEqual(select, {
    action: "select-class",
    class: "class/wanderer",
    command: "/trigger dw.class set 1",
  });
  assert.deepEqual(talk, {
    action: "talk-to",
    objective: "obj/greet",
    npc: "npc/keeper",
    pos: [8, 65, 12],
    command: "/trigger dw.dlg_keeper set 2",
  });
  assert.deepEqual(reach, {
    action: "reach",
    objective: "obj/exit",
    anchor: "anchor/exit",
    pos: [8, 65, 24],
    radius: 2,
    completion: { kind: "cube", lo: [6, 63, 22], hi: [10, 67, 26] },
  });
  assert.deepEqual(done, {
    action: "assert-complete",
    objective: "dw.campaign",
    value: 1,
  });
});

test("parseCriticalPathJson round-trips from text", () => {
  const path = parseCriticalPathJson(JSON.stringify(validRaw()));
  assert.equal(path.campaignId, "hello-world");
});

test("parses an optional transport marker on a step (gap 8)", () => {
  const raw = validRaw();
  (raw["steps"] as Record<string, unknown>[])[2] = {
    action: "reach",
    objective: "obj/exit",
    anchor: "anchor/exit",
    pos: [8, 65, 24],
    radius: 2,
    completion: { kind: "cube", lo: [6, 63, 22], hi: [10, 67, 26] },
    transport: [261, 65, 4],
  };
  const path = parseCriticalPath(raw);
  assert.deepEqual((path.steps[2] as { transport?: unknown }).transport, [261, 65, 4]);
});

test("a step without transport carries no transport key (byte-identical shape)", () => {
  const path = parseCriticalPath(validRaw());
  assert.ok(!("transport" in path.steps[2]!));
});

test("rejects a malformed transport marker with a precise pointer", () => {
  const raw = validRaw();
  (raw["steps"] as Record<string, unknown>[])[2] = {
    action: "reach",
    objective: "obj/exit",
    anchor: "anchor/exit",
    pos: [8, 65, 24],
    radius: 2,
    completion: { kind: "cube", lo: [6, 63, 22], hi: [10, 67, 26] },
    transport: [1, 2],
  };
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError &&
      err.pointer === "/steps/2/transport" &&
      /exactly 3 elements/.test(err.message),
  );
});

test("rejects invalid JSON text with a pointer at the root", () => {
  assert.throws(
    () => parseCriticalPathJson("{ not json"),
    (err: unknown) =>
      err instanceof CriticalPathParseError &&
      err.pointer === "" &&
      /is not valid JSON/.test(err.message),
  );
});

test("rejects a non-object root", () => {
  assert.throws(
    () => parseCriticalPath([]),
    (err: unknown) =>
      err instanceof CriticalPathParseError && /must be an object/.test(err.message),
  );
});

test("rejects an empty version", () => {
  const raw = validRaw();
  raw["version"] = "";
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError &&
      err.pointer === "/version" &&
      /non-empty/.test(err.message),
  );
});

test("rejects a missing campaign_id", () => {
  const raw = validRaw();
  delete raw["campaign_id"];
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError && err.pointer === "/campaign_id",
  );
});

test("rejects an empty steps array", () => {
  const raw = validRaw();
  raw["steps"] = [];
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError &&
      err.pointer === "/steps" &&
      /at least one step/.test(err.message),
  );
});

test("rejects an unknown action with the closed enum in the message", () => {
  const raw = validRaw();
  (raw["steps"] as unknown[])[1] = { action: "teleport" };
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError &&
      err.pointer === "/steps/1/action" &&
      /select-class, talk-to, choose, reach, kill, collect, interact, rest, trigger, witness-strike, loop, mock, expire, ride, when, play, assert-complete/.test(err.message),
  );
});

test("accepts a v0.3 path with kill / collect / interact steps", () => {
  const raw = validRaw();
  raw["version"] = "0.3.0";
  (raw["steps"] as unknown[]).splice(2, 0,
    {
      action: "kill",
      objective: "obj/guards",
      wave: "wave/guards",
      pos: [22, 65, 12],
      tag: "dw_wave_guards",
      count: 2,
    },
    {
      action: "collect",
      objective: "obj/hook",
      item: "minecraft:tripwire_hook",
      count: 1,
      pos: [44, 65, 20],
    },
    {
      action: "interact",
      objective: "obj/door",
      anchor: "anchor/door",
      pos: [2, 65, 12],
      command: "/trigger dw.i_door set 1",
      requires_item: "minecraft:tripwire_hook",
    },
  );
  const path = parseCriticalPath(raw);
  assert.equal(path.version, "0.3.0");
  const kill = path.steps[2];
  assert.deepEqual(kill, {
    action: "kill",
    objective: "obj/guards",
    wave: "wave/guards",
    pos: [22, 65, 12],
    tag: "dw_wave_guards",
    count: 2,
  });
  const interact = path.steps[4];
  assert.deepEqual(interact, {
    action: "interact",
    objective: "obj/door",
    anchor: "anchor/door",
    pos: [2, 65, 12],
    command: "/trigger dw.i_door set 1",
    requiresItem: "minecraft:tripwire_hook",
  });
});

test("accepts a null interact requires_item", () => {
  const raw = validRaw();
  raw["version"] = "0.3.0";
  (raw["steps"] as unknown[]).splice(2, 0, {
    action: "interact",
    objective: "obj/lever",
    anchor: "anchor/lever",
    pos: [1, 65, 1],
    command: "/trigger dw.i_lever set 1",
    requires_item: null,
  });
  const path = parseCriticalPath(raw);
  assert.deepEqual((path.steps[2] as { requiresItem: unknown }).requiresItem, null);
});

test("format 16: an interact over an area carries its stand and its area", () => {
  const raw = validRaw();
  raw["version"] = "0.3.0";
  const area = {
    cell: [4, 64, 6],
    aim: [4.5, 65.0, 6.5],
    tiles: [{ min: [2.99, 63.99, 4.99], max: [6.01, 65.01, 8.01] }],
  };
  (raw["steps"] as unknown[]).splice(2, 0, {
    action: "interact",
    objective: "obj/pour",
    anchor: "anchor/pond",
    pos: [5, 64, 6],
    command: "/trigger dw.i_pour set 1",
    requires_item: "minecraft:axolotl_bucket",
    stand: [2, 65, 6],
    area,
  });
  const path = parseCriticalPath(raw);
  const step = path.steps[2] as { stand?: unknown; area?: unknown };
  assert.deepEqual(step.stand, [2, 65, 6]);
  assert.deepEqual(step.area, area);
});

test("format 16: an interact names its stand and its area together or neither", () => {
  for (const drop of ["stand", "area"] as const) {
    const raw = validRaw();
    raw["version"] = "0.3.0";
    const step: Record<string, unknown> = {
      action: "interact",
      objective: "obj/pour",
      anchor: "anchor/pond",
      pos: [5, 64, 6],
      command: "/trigger dw.i_pour set 1",
      requires_item: null,
      stand: [2, 65, 6],
      area: { cell: [4, 64, 6], aim: [4.5, 65, 6.5], tiles: [{ min: [3, 64, 5], max: [6, 65, 8] }] },
    };
    delete step[drop];
    (raw["steps"] as unknown[]).splice(2, 0, step);
    const other = drop === "stand" ? "stand" : "area";
    assert.throws(
      () => parseCriticalPath(raw),
      (err: unknown) => err instanceof CriticalPathParseError && err.pointer === `/steps/2/${other}`,
    );
  }
});

test("rejects a pos that is not a 3-tuple, pointing at /steps/i/pos", () => {
  const raw = validRaw();
  (raw["steps"] as Array<Record<string, unknown>>)[1]!["pos"] = [8, 65];
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError &&
      err.pointer === "/steps/1/pos" &&
      /exactly 3 elements/.test(err.message),
  );
});

test("rejects a non-finite coordinate at the exact element pointer", () => {
  const raw = validRaw();
  (raw["steps"] as Array<Record<string, unknown>>)[1]!["pos"] = [8, 65, "z"];
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError && err.pointer === "/steps/1/pos/2",
  );
});

test("rejects a select-class step missing its command", () => {
  const raw = validRaw();
  delete (raw["steps"] as Array<Record<string, unknown>>)[0]!["command"];
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError &&
      err.pointer === "/steps/0/command" &&
      /must be a string/.test(err.message),
  );
});

test("rejects a non-positive reach radius", () => {
  const raw = validRaw();
  (raw["steps"] as Array<Record<string, unknown>>)[2]!["radius"] = 0;
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError &&
      err.pointer === "/steps/2/radius" &&
      /must be positive/.test(err.message),
  );
});

test("rejects an unrecognized field on a step", () => {
  const raw = validRaw();
  (raw["steps"] as Array<Record<string, unknown>>)[0]!["extra"] = true;
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError &&
      err.pointer === "/steps/0/extra" &&
      /not a recognized field/.test(err.message),
  );
});

test("parses a sneak-marked walking step (gap 7)", () => {
  const raw = validRaw();
  raw["version"] = "0.4.0";
  (raw["steps"] as Record<string, unknown>[])[2] = {
    action: "reach",
    objective: "obj/vault",
    anchor: "anchor/vault",
    pos: [8, 65, 24],
    radius: 2,
    completion: { kind: "cube", lo: [6, 63, 22], hi: [10, 67, 26] },
    sneak: true,
  };
  const path = parseCriticalPath(raw);
  assert.equal((path.steps[2] as { sneak?: boolean }).sneak, true);
});

test("normalizes sneak:false to an absent key (default off)", () => {
  const raw = validRaw();
  raw["version"] = "0.4.0";
  (raw["steps"] as Record<string, unknown>[])[2] = {
    action: "reach",
    objective: "obj/exit",
    anchor: "anchor/exit",
    pos: [8, 65, 24],
    radius: 2,
    completion: { kind: "cube", lo: [6, 63, 22], hi: [10, 67, 26] },
    sneak: false,
  };
  const path = parseCriticalPath(raw);
  assert.ok(!("sneak" in path.steps[2]!));
});

test("rejects a non-boolean sneak with a precise pointer", () => {
  const raw = validRaw();
  raw["version"] = "0.4.0";
  (raw["steps"] as Record<string, unknown>[])[2] = {
    action: "reach",
    objective: "obj/exit",
    anchor: "anchor/exit",
    pos: [8, 65, 24],
    radius: 2,
    completion: { kind: "cube", lo: [6, 63, 22], hi: [10, 67, 26] },
    sneak: "yes",
  };
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError &&
      err.pointer === "/steps/2/sneak" &&
      /must be a boolean/.test(err.message),
  );
});

test("parses a cutscene_seconds marker on a step (gap 7)", () => {
  const raw = validRaw();
  raw["version"] = "0.4.0";
  (raw["steps"] as Record<string, unknown>[])[1] = {
    action: "talk-to",
    objective: "obj/greet",
    npc: "npc/keeper",
    pos: [8, 65, 12],
    command: "/trigger dw.dlg_keeper set 2",
    cutscene_seconds: 6,
  };
  const path = parseCriticalPath(raw);
  assert.equal((path.steps[1] as { cutsceneSeconds?: number }).cutsceneSeconds, 6);
});

test("rejects a non-positive cutscene_seconds with a precise pointer", () => {
  const raw = validRaw();
  raw["version"] = "0.4.0";
  (raw["steps"] as Record<string, unknown>[])[2] = {
    action: "reach",
    objective: "obj/exit",
    anchor: "anchor/exit",
    pos: [8, 65, 24],
    radius: 2,
    completion: { kind: "cube", lo: [6, 63, 22], hi: [10, 67, 26] },
    cutscene_seconds: 0,
  };
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError &&
      err.pointer === "/steps/2/cutscene_seconds" &&
      /must be a positive integer/.test(err.message),
  );
});

test("a plain step carries neither sneak nor cutsceneSeconds (byte-identical shape)", () => {
  const path = parseCriticalPath(validRaw());
  assert.ok(!("sneak" in path.steps[2]!));
  assert.ok(!("cutsceneSeconds" in path.steps[2]!));
});

test("the version is carried as provenance, whatever the number", () => {
  // The engine accepts exactly one dsl_version (ADR-0024) and refuses every
  // other before a critical path exists, so the harness records the number
  // and does not keep a second list of them.
  for (const v of ["0.20.0", "0.23.0", "1.0.0"]) {
    const raw = validRaw();
    raw["version"] = v;
    assert.equal(parseCriticalPath(raw).version, v);
  }
});

test("parses an optional ending_tail_ticks on assert-complete", () => {
  const raw = validRaw();
  (raw["steps"] as Array<Record<string, unknown>>)[3]!["ending_tail_ticks"] = 250;
  const done = parseCriticalPath(raw).steps[3];
  assert.deepEqual(done, {
    action: "assert-complete",
    objective: "dw.campaign",
    value: 1,
    endingTailTicks: 250,
  });
  // ...and its absence stays absent (a synchronous ending exports no field).
  const plain = parseCriticalPath(validRaw()).steps[3] as unknown as Record<string, unknown>;
  assert.ok(!("endingTailTicks" in plain));
});

test("rejects a non-positive or non-integer ending_tail_ticks", () => {
  for (const bad of [0, -20, 12.5, "250"]) {
    const raw = validRaw();
    (raw["steps"] as Array<Record<string, unknown>>)[3]!["ending_tail_ticks"] = bad;
    assert.throws(
      () => parseCriticalPath(raw),
      (err: unknown) =>
        err instanceof CriticalPathParseError &&
        err.pointer === "/steps/3/ending_tail_ticks" &&
        /must be a positive integer/.test(err.message),
    );
  }
});

test("rejects a non-integer assert-complete scoreboard value", () => {
  const raw = validRaw();
  (raw["steps"] as Array<Record<string, unknown>>)[3]!["scoreboard"] = {
    objective: "dw.campaign",
    value: 1.5,
  };
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError &&
      err.pointer === "/steps/3/scoreboard/value" &&
      /must be an integer/.test(err.message),
  );
});

// --- contract format 2: the per-objective completion oracle (AUDIT-P0) ---------

test("parses format_version and every objective-bearing step's objective id", () => {
  const path = parseCriticalPath(validRaw());
  assert.equal(path.formatVersion, CRITICAL_PATH_FORMAT_VERSION);
  assert.equal((path.steps[1] as { objective: string }).objective, "obj/greet");
  assert.equal((path.steps[2] as { objective: string }).objective, "obj/exit");
  // The framing steps prove no objective and carry no id.
  assert.ok(!("objective" in path.steps[0]!));
});

test("rejects a path with no format_version — it predates the oracle and is unverifiable", () => {
  const raw = validRaw();
  delete raw["format_version"];
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError &&
      err.pointer === "/format_version" &&
      /rebuild the delve/.test(err.message),
  );
});

test("rejects an unknown format_version rather than guessing the shape", () => {
  const raw = validRaw();
  raw["format_version"] = 2; // the previous contract: no `completion` on a reach step
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError && err.pointer === "/format_version",
  );
});

test("rejects an objective-bearing step with no objective id", () => {
  for (const i of [1, 2]) {
    const raw = validRaw();
    delete (raw["steps"] as Array<Record<string, unknown>>)[i]!["objective"];
    assert.throws(
      () => parseCriticalPath(raw),
      (err: unknown) =>
        err instanceof CriticalPathParseError &&
        err.pointer === `/steps/${i}/objective`,
    );
  }
});

test("rejects a malformed objective id with a precise pointer", () => {
  for (const bad of ["greet", "quest/greet", "obj/Greet", "obj/", "obj/a--b"]) {
    const raw = validRaw();
    (raw["steps"] as Array<Record<string, unknown>>)[2]!["objective"] = bad;
    assert.throws(
      () => parseCriticalPath(raw),
      (err: unknown) =>
        err instanceof CriticalPathParseError &&
        err.pointer === "/steps/2/objective" &&
        /objective id/.test(err.message),
      bad,
    );
  }
});

// --- rest steps -------------------------------------------------------------

test("a rest step parses with its bonfire index, anchor, pos and command", () => {
  const raw = validRaw();
  (raw["steps"] as unknown[]).splice(1, 0, {
    action: "rest",
    bonfire: 2,
    anchor: "anchor/beach-fire",
    pos: [12, 63, -8],
    command: "/trigger dw.rest set 2",
  });
  const path = parseCriticalPath(raw);
  const step = path.steps[1]!;
  assert.equal(step.action, "rest");
  assert.deepEqual(step, {
    action: "rest",
    bonfire: 2,
    anchor: "anchor/beach-fire",
    pos: [12, 63, -8],
    command: "/trigger dw.rest set 2",
  });
});

test("a rest step carries no objective — it proves none, it performs the loop", () => {
  const raw = validRaw();
  (raw["steps"] as unknown[]).splice(1, 0, {
    action: "rest",
    bonfire: 0,
    anchor: "anchor/fire",
    pos: [1, 2, 3],
    command: "/trigger dw.rest set 2",
    objective: "obj/nope",
  });
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) => err instanceof CriticalPathParseError && /objective/.test(err.message),
  );
});

test("a rest step with a negative bonfire index is rejected", () => {
  const raw = validRaw();
  (raw["steps"] as unknown[]).splice(1, 0, {
    action: "rest",
    bonfire: -1,
    anchor: "anchor/fire",
    pos: [1, 2, 3],
    command: "/trigger dw.rest set 2",
  });
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError && err.pointer === "/steps/1/bonfire",
  );
});

// --- the reach completion volume (the two readers of one authored value) -----
//
// `radius` is authored once and was read by two parties that stopped agreeing:
// from DSL v0.3 the datapack adjudicated a fixed ±1 cube and ignored `radius`,
// while this harness went on aiming `radius - 1` blocks from the anchor. On a
// `radius: 3` reach that is a goal two blocks out against a box one block wide —
// the bot is entitled to stop outside the region and then wait forever on a
// completion that cannot fire. The compiler now emits the volume and the line
// that adjudicates it from one value; these tests hold the harness's half.

test("a reach step without `completion` is refused, not guessed at", () => {
  const raw = validRaw();
  const step = (raw["steps"] as Record<string, unknown>[])[2]!;
  delete step["completion"];
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError && /completion/.test(err.message),
    "an artifact that does not say what the server adjudicates must be refused — " +
      "a fallback here would be the harness keeping its own completion model alive",
  );
});

test("the walk goal is derived from the server's volume, never from the authored radius", () => {
  // The live shape: the gallery authors `radius: 3` and the server adjudicates a
  // cube of half-extent 3. The old rule (`radius - 1` against a ±1 box) put the
  // goal two blocks outside the region.
  const cube: ReachCompletion = { kind: "cube", lo: [20, 62, 6], hi: [26, 68, 12] };
  const goal = reachGoal(cube);
  assert.deepEqual(goal.pos, [23, 65, 9], "aims at the middle of the volume");
  assert.equal(goal.range, 2, "one block tighter than the volume's half-extent");
  // Every point the goal admits is inside the volume the server tests. This is
  // the property that was false before, and it is the whole of the repair.
  for (const dx of [-goal.range, 0, goal.range]) {
    for (const dz of [-goal.range, 0, goal.range]) {
      assert.ok(
        insideCompletion([goal.pos[0] + dx + 0.5, goal.pos[1], goal.pos[2] + dz + 0.5], cube),
        `goal corner (${dx}, ${dz}) must land inside the completion volume`,
      );
    }
  }
});

test("the pre-v0.3 sphere keeps its own goal rule", () => {
  const sphere: ReachCompletion = { kind: "sphere", pos: [8, 65, 24], radius: 2 };
  const goal = reachGoal(sphere);
  assert.deepEqual(goal.pos, [8, 65, 24]);
  assert.equal(goal.range, 1);
  assert.ok(insideCompletion([8.5, 65, 24.5], sphere));
  assert.ok(!insideCompletion([12, 65, 24], sphere));
});

test("a one-block completion volume still admits a goal that lands in it", () => {
  // `radius: 1` is the floor: the ±1 cube that closed the original "too tight to
  // stand on the altar cell" finding. The goal must not collapse to an exact-cell
  // demand the pathfinder cannot honour.
  const cube: ReachCompletion = { kind: "cube", lo: [7, 64, 23], hi: [9, 66, 25] };
  const goal = reachGoal(cube);
  assert.deepEqual(goal.pos, [8, 65, 24]);
  assert.equal(goal.range, 1);
  assert.ok(insideCompletion([8.5, 65, 24.5], cube));
});

test("insideCompletion reads a cube as whole blocks, the way the selector does", () => {
  const cube: ReachCompletion = { kind: "cube", lo: [6, 63, 22], hi: [10, 67, 26] };
  // `x=6,dx=4` covers blocks 6..=10, i.e. continuous 6.0 .. 11.0.
  assert.ok(insideCompletion([10.9, 63, 22], cube), "the far block is inside");
  assert.ok(!insideCompletion([11.1, 63, 22], cube), "one block past it is not");
  assert.ok(!insideCompletion([5.9, 63, 22], cube), "and neither is one block before");
});

test("a completion of an unknown kind is a structural fault, never coerced", () => {
  const raw = validRaw();
  const step = (raw["steps"] as Record<string, unknown>[])[2]!;
  step["completion"] = { kind: "ellipsoid", lo: [0, 0, 0], hi: [1, 1, 1] };
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) => err instanceof CriticalPathParseError && /kind/.test(err.message),
  );
});

// --- contract format 4: the delve's own cast statement -------------------------
//
// The bot picks a swing target by shape, so it has to be told which shapes are
// not fights. That used to be a literal set in the harness holding `mannequin`
// and `villager` — the compiler's knowledge, written where nothing could check
// it. These cases pin that the path must carry it and that no reading of the
// field is guessed.

test("the parsed path carries the delve's non-combatant kinds", () => {
  const path = parseCriticalPath(validRaw());
  assert.deepEqual([...path.nonCombatants.kinds].sort(), ["mannequin", "villager"]);
  assert.equal(path.nonCombatants.examined, 2);
  assert.equal(path.nonCombatants.unbound, false);
  assert.deepEqual(path.nonCombatants.ambiguous, []);
});

test("a path with no non_combatants is refused, never defaulted", () => {
  // The refusal IS the feature: the only fallback available is a list of entity
  // names in this file, which is right only for the campaigns whose author
  // happened to pick those bodies.
  const raw = validRaw();
  delete raw["non_combatants"];
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError && err.pointer === "/non_combatants",
  );
});

test("a namespaced kind is refused — it could never match a body", () => {
  const raw = validRaw();
  (raw["non_combatants"] as Record<string, unknown>)["kinds"] = ["minecraft:mannequin"];
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError &&
      err.pointer === "/non_combatants/kinds/0" &&
      /client entity name/.test(err.message),
  );
});

test("`unbound` must agree with `examined === 0`", () => {
  const raw = validRaw();
  (raw["non_combatants"] as Record<string, unknown>)["unbound"] = true;
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError && err.pointer === "/non_combatants",
  );
});

test("a census that examined nothing must say why", () => {
  const raw = validRaw();
  raw["non_combatants"] = { kinds: [], ambiguous: [], examined: 0, unbound: true };
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError && err.pointer === "/non_combatants/reason",
  );
});

test("an NPC bodied as something the party fights arrives as an ambiguity", () => {
  const raw = validRaw();
  raw["non_combatants"] = {
    kinds: [],
    ambiguous: [{ kind: "zombie", why: "npc/keeper is bodied as a zombie, which wave/guards is" }],
    examined: 1,
    unbound: false,
  };
  const path = parseCriticalPath(raw);
  assert.equal(path.nonCombatants.ambiguous[0]?.kind, "zombie");
  assert.equal(path.nonCombatants.kinds.size, 0);
});

// --- trigger steps -------------------------------------------------------------

function withStep(step: Record<string, unknown>): Record<string, unknown> {
  const raw = validRaw();
  const steps = raw["steps"] as unknown[];
  steps.splice(2, 0, step);
  return raw;
}

test("parses a strike trigger step: the trigger, the act, the anchor and the cell", () => {
  const path = parseCriticalPath(
    withStep({
      action: "trigger",
      trigger: "trigger/psalter-wall",
      on: "strike",
      anchor: "anchor/psalter-face",
      pos: [18, 80, 111],
    }),
  );
  assert.deepEqual(path.steps[2], {
    action: "trigger",
    trigger: "trigger/psalter-wall",
    on: "strike",
    anchor: "anchor/psalter-face",
    pos: [18, 80, 111],
  });
});

test("an approach trigger carries its range and a strike-npc its npc", () => {
  const approach = parseCriticalPath(
    withStep({
      action: "trigger",
      trigger: "trigger/east-yard",
      on: "approach",
      anchor: "anchor/east-yard",
      pos: [1, 64, 1],
      range: 6,
    }),
  ).steps[2];
  assert.equal(approach!.action === "trigger" && approach!.range, 6);
  const npc = parseCriticalPath(
    withStep({
      action: "trigger",
      trigger: "trigger/hit-the-giant",
      on: "strike-npc",
      npc: "npc/giant",
      pos: [1, 64, 1],
    }),
  ).steps[2];
  assert.equal(npc!.action === "trigger" && npc!.npc, "npc/giant");
});

test("a census row placed by teleport must carry its cells, and a riders row none", () => {
  const row = {
    state: "state/muster-mustered",
    objective: "dw.s_muster_mustered",
    select: "tag=dw_wave_muster",
    region: [
      [12, 66, 16],
      [18, 68, 22],
    ],
    count: 1,
  };
  assert.throws(() => parseCensus([row], "/census"), /carries its cells/);
  assert.deepEqual(parseCensus([{ ...row, cells: [[15, 66, 19]] }], "/census")[0]!.cells, [[15, 66, 19]]);
  const { select: _s, ...rest } = row;
  assert.throws(
    () => parseCensus([{ ...rest, riders: "dw_vehicle_gull", cells: [] }], "/census"),
    /carries no cells/,
  );
});

test("a census trigger is a when step that names its trigger and carries its census", () => {
  const census = [
    {
      state: "state/muster-mustered",
      objective: "dw.s_muster_mustered",
      select: "tag=dw_wave_muster",
      region: [
        [12, 66, 16],
        [18, 68, 22],
      ],
      count: 1,
      cells: [[15, 66, 19]],
    },
  ];
  const step = parseCriticalPath(
    withStep({ action: "when", trigger: "trigger/the-muster-forms", items: [], hand: null, sets: [], census }),
  ).steps[2];
  assert.equal(step!.action === "when" && step!.trigger, "trigger/the-muster-forms");
  assert.equal(step!.action === "when" && step!.objective, undefined);
  assert.equal(step!.census?.length, 1);
  assert.throws(
    () =>
      parseCriticalPath(
        withStep({ action: "trigger", trigger: "trigger/the-muster-forms", on: "body-enters", pos: [15, 66, 19] }),
      ),
    (err: unknown) => err instanceof CriticalPathParseError && err.pointer === "/steps/2/on",
  );
});

test("a trigger step walked sneaking carries `sneak`, as every walking step does", () => {
  // The compiler marks a trigger performed in front of a stealth objective.
  const step = parseCriticalPath(
    withStep({
      action: "trigger",
      trigger: "trigger/cross-the-bridge",
      on: "approach",
      anchor: "anchor/node-bridge",
      pos: [82, 87, 47],
      range: 3,
      sneak: true,
    }),
  ).steps[2];
  assert.equal(step!.action === "trigger" && step!.sneak, true);
});

test("a step trigger names its plate's anchor and carries no range", () => {
  const step = parseCriticalPath(
    withStep({
      action: "trigger",
      trigger: "trigger/doormat",
      on: "step",
      anchor: "anchor/plate",
      pos: [5, 65, 7],
    }),
  ).steps[2];
  assert.deepEqual(step, {
    action: "trigger",
    trigger: "trigger/doormat",
    on: "step",
    anchor: "anchor/plate",
    pos: [5, 65, 7],
  });
  assert.throws(
    () =>
      parseCriticalPath(
        withStep({ action: "trigger", trigger: "trigger/t", on: "step", anchor: "anchor/a", pos: [0, 64, 0], range: 1 }),
      ),
    (e: unknown) => e instanceof CriticalPathParseError && e.pointer === "/steps/2/range",
  );
});

test("a strike-assembly trigger names its assembly and watches no anchor (spec-0082)", () => {
  const step = parseCriticalPath(
    withStep({
      action: "trigger",
      trigger: "trigger/limb-struck",
      on: "strike-assembly",
      assembly: "assembly/pit-limb",
      pos: [4, 64, 9],
    }),
  ).steps[2];
  assert.deepEqual(step, {
    action: "trigger",
    trigger: "trigger/limb-struck",
    on: "strike-assembly",
    assembly: "assembly/pit-limb",
    pos: [4, 64, 9],
  });
});

test("a trigger step's fields are present exactly when its kind has them", () => {
  const base = { action: "trigger", trigger: "trigger/t", pos: [0, 64, 0] };
  for (const [bad, pointer] of [
    [{ ...base, on: "strike" }, "/steps/2/anchor"], // a click on nothing
    [{ ...base, on: "strike-npc", anchor: "anchor/a", npc: "npc/n" }, "/steps/2/anchor"],
    [{ ...base, on: "strike-npc" }, "/steps/2/npc"],
    [{ ...base, on: "strike-assembly", anchor: "anchor/a", assembly: "assembly/x" }, "/steps/2/anchor"],
    [{ ...base, on: "strike-assembly" }, "/steps/2/assembly"],
    [{ ...base, on: "strike", anchor: "anchor/a", assembly: "assembly/x" }, "/steps/2/assembly"],
    [{ ...base, on: "approach", anchor: "anchor/a" }, "/steps/2/range"],
    [{ ...base, on: "use", anchor: "anchor/a", range: 3 }, "/steps/2/range"],
    [{ ...base, on: "kick", anchor: "anchor/a" }, "/steps/2/on"],
    [{ ...base, trigger: "obj/t", on: "use", anchor: "anchor/a" }, "/steps/2/trigger"],
    [{ ...base, on: "use", anchor: "anchor/a", objective: "obj/x" }, "/steps/2/objective"],
  ] as const) {
    assert.throws(
      () => parseCriticalPath(withStep(bad as Record<string, unknown>)),
      (e: unknown) => e instanceof CriticalPathParseError && e.pointer === pointer,
      JSON.stringify(bad),
    );
  }
});

// --- spec-0083: a trigger that carries the party --------------------------------

test("a carrying trigger step parses its stand cell and its transport", () => {
  const step = parseCriticalPath(
    withStep({
      action: "trigger",
      trigger: "trigger/tiller",
      on: "use",
      anchor: "anchor/tiller",
      pos: [7, 67, 4],
      stand: [4, 67, 4],
      transport: [13, 67, 4],
    }),
  ).steps[2];
  assert.deepEqual(step, {
    action: "trigger",
    trigger: "trigger/tiller",
    on: "use",
    anchor: "anchor/tiller",
    pos: [7, 67, 4],
    stand: [4, 67, 4],
    transport: [13, 67, 4],
  });
});

test("a carrying trigger names both where to stand and where it lands", () => {
  const base = { action: "trigger", trigger: "trigger/t", on: "use", anchor: "anchor/a", pos: [0, 64, 0] };
  for (const [bad, pointer] of [
    // A stand with no landing is a stance outside a keep-out volume, and only that.
    [{ ...base, stand: [1, 64, 0] }, "/steps/2/stand"],
    [{ ...base, transport: [20, 64, 0] }, "/steps/2/stand"],
  ] as const) {
    assert.throws(
      () => parseCriticalPath(withStep(bad as Record<string, unknown>)),
      (e: unknown) => e instanceof CriticalPathParseError && e.pointer === pointer,
      JSON.stringify(bad),
    );
  }
});

// --- a step performed beside an armed completion volume -------------------------

test("a trigger beside an armed volume parses its keep-out and the stand outside it", () => {
  const step = parseCriticalPath(
    withStep({
      action: "trigger",
      trigger: "trigger/bell",
      on: "use",
      anchor: "anchor/exit",
      block: "minecraft:bell[attachment=floor,facing=north]",
      pos: [5, 65, 8],
      stand: [4, 65, 4],
      keep_out: [{ objective: "obj/walk-out", lo: [3, 63, 6], hi: [7, 67, 10] }],
    }),
  ).steps[2];
  assert.deepEqual(step, {
    action: "trigger",
    trigger: "trigger/bell",
    on: "use",
    anchor: "anchor/exit",
    block: "minecraft:bell[attachment=floor,facing=north]",
    pos: [5, 65, 8],
    stand: [4, 65, 4],
    keepOut: [{ act: "obj/walk-out", kind: "objective", lo: [3, 63, 6], hi: [7, 67, 10] }],
  });
});

test("a keep-out row may name a trigger the path never performs, and reads as one volume", () => {
  const step = parseCriticalPath(
    withStep({
      action: "reach",
      objective: "obj/walk-out",
      anchor: "anchor/exit",
      pos: [5, 65, 8],
      radius: 1,
      completion: { kind: "cube", lo: [4, 64, 7], hi: [6, 66, 9] },
      keep_out: [
        { trigger: "trigger/runs", lo: [1, 60, 1], hi: [1, 62, 3] },
        { trigger: "trigger/runs", lo: [2, 59, 0], hi: [2, 63, 4] },
        { objective: "obj/later", lo: [9, 64, 9], hi: [10, 65, 10] },
      ],
    }),
  ).steps[2] as { keepOut?: readonly KeepOut[] };
  assert.deepEqual(step.keepOut, [
    { act: "trigger/runs", kind: "trigger", lo: [1, 60, 1], hi: [1, 62, 3] },
    { act: "trigger/runs", kind: "trigger", lo: [2, 59, 0], hi: [2, 63, 4] },
    { act: "obj/later", kind: "objective", lo: [9, 64, 9], hi: [10, 65, 10] },
  ]);
  assert.equal(
    describeKeepOut(step.keepOut!),
    "2 volume(s) excluded — the firing volume of trigger/runs [1, 59, 0]..[2, 63, 4] (2 boxes within); " +
      "the completion volume of obj/later [9, 64, 9]..[10, 65, 10]",
  );
});

test("a keep-out row is a named objective over a well-formed box", () => {
  const base = { action: "trigger", trigger: "trigger/t", on: "use", anchor: "anchor/a", pos: [0, 64, 0] };
  for (const [keep, pointer] of [
    [[], "/steps/2/keep_out"],
    [[{ objective: "walk-out", lo: [0, 0, 0], hi: [1, 1, 1] }], "/steps/2/keep_out/0/objective"],
    [[{ objective: "obj/w", lo: [2, 0, 0], hi: [1, 1, 1] }], "/steps/2/keep_out/0"],
    [[{ objective: "obj/w", lo: [0, 0, 0], hi: [1, 1, 1], radius: 2 }], "/steps/2/keep_out/0/radius"],
    [[{ trigger: "runs", lo: [0, 0, 0], hi: [1, 1, 1] }], "/steps/2/keep_out/0/trigger"],
    [[{ lo: [0, 0, 0], hi: [1, 1, 1] }], "/steps/2/keep_out/0"],
    [[{ objective: "obj/w", trigger: "trigger/t", lo: [0, 0, 0], hi: [1, 1, 1] }], "/steps/2/keep_out/0"],
  ] as const) {
    assert.throws(
      () => parseCriticalPath(withStep({ ...base, keep_out: keep } as Record<string, unknown>)),
      (e: unknown) => e instanceof CriticalPathParseError && e.pointer === pointer,
      JSON.stringify(keep),
    );
  }
});

test("a hop the arrival check would accept before the press is refused, naming both cells", () => {
  const base = { action: "trigger", trigger: "trigger/t", on: "use", anchor: "anchor/a", pos: [0, 64, 0] };
  // Seven blocks east: under 2 x TRANSPORT_NEAR on x, level on y.
  assert.throws(
    () => parseCriticalPath(withStep({ ...base, stand: [1, 64, 0], transport: [8, 64, 0] })),
    (e: unknown) =>
      e instanceof CriticalPathParseError &&
      e.pointer === "/steps/2/transport" &&
      /\[1, 64, 0\]/.test(e.message) &&
      /\[8, 64, 0\]/.test(e.message) &&
      /TRANSPORT_NEAR \(8\)/.test(e.message),
  );
  // Eight blocks east is observable, and so is a short hop five blocks down.
  parseCriticalPath(withStep({ ...base, stand: [1, 64, 0], transport: [9, 64, 0] }));
  parseCriticalPath(withStep({ ...base, stand: [1, 64, 0], transport: [2, 59, 0] }));
});

// --- a reach the previous carry's landing completes ----------------------------

const ferry = {
  action: "trigger",
  trigger: "trigger/tiller",
  on: "use",
  anchor: "anchor/tiller",
  pos: [13, 67, 21],
  stand: [10, 67, 21],
  transport: [2, 67, 27],
};
const cabin = {
  action: "reach",
  objective: "obj/cabin",
  anchor: "anchor/cabin",
  pos: [2, 67, 28],
  radius: 1,
  completion: { kind: "cube", lo: [1, 66, 27], hi: [3, 68, 29] },
};

function withSteps(...steps: Record<string, unknown>[]): Record<string, unknown> {
  const raw = validRaw();
  (raw["steps"] as unknown[]).splice(2, 0, ...steps);
  return raw;
}

test("a reach a landing completes parses the mark behind a carrying step", () => {
  const path = parseCriticalPath(withSteps(ferry, { ...cabin, completed_on_landing: true }));
  const step = path.steps[3];
  assert.equal(step?.action, "reach");
  assert.equal(step?.action === "reach" && step.completedOnLanding, true);
  assert.equal(landingCarrier(path.steps, 3), 2);
  // Absent means false, and leaves no key.
  const plain = parseCriticalPath(withSteps(ferry, cabin)).steps[3];
  assert.equal(plain !== undefined && "completedOnLanding" in plain, false);
});

test("a bonfire rest between the carry and the reach is looked past", () => {
  const rest = { action: "rest", bonfire: 0, anchor: "anchor/fire", pos: [2, 67, 29], command: "/trigger dw.rest set 2" };
  const path = parseCriticalPath(withSteps(ferry, rest, { ...cabin, completed_on_landing: true }));
  assert.equal(landingCarrier(path.steps, 4), 2);
});

test("a landing mark with no carry before it, or not `true`, is refused", () => {
  const { transport: _t, stand: _s, ...still } = ferry;
  assert.throws(
    () => parseCriticalPath(withSteps(still, { ...cabin, completed_on_landing: true })),
    (e: unknown) =>
      e instanceof CriticalPathParseError &&
      e.pointer === "/steps/3/completed_on_landing" &&
      /no earlier step/.test(e.message),
  );
  assert.throws(
    () => parseCriticalPath(withSteps(ferry, { ...cabin, completed_on_landing: false })),
    (e: unknown) => e instanceof CriticalPathParseError && e.pointer === "/steps/3/completed_on_landing",
  );
});

// --- witness-strike steps ---------------------------------------------------

test("a struck witness parses with its facing, yaw, amount and window", () => {
  const raw = validRaw();
  (raw["steps"] as unknown[]).splice(1, 0, {
    action: "witness-strike",
    assembly: "assembly/limb",
    expect: "struck",
    pos: [8211, 64, 8212],
    step: 0,
    facing: 1,
    facing_count: 8,
    yaw: -45,
    amount: 6,
    window_ticks: 120,
  });
  const step = parseCriticalPath(raw).steps[1]!;
  assert.deepEqual(step, {
    action: "witness-strike",
    assembly: "assembly/limb",
    expect: "struck",
    pos: [8211, 64, 8212],
    windowTicks: 120,
    step: 0,
    facing: 1,
    facingCount: 8,
    yaw: -45,
    amount: 6,
  });
});

test("a spared witness carries no facing, and an unknown expectation is refused", () => {
  const raw = validRaw();
  (raw["steps"] as unknown[]).splice(1, 0, {
    action: "witness-strike",
    assembly: "assembly/limb",
    expect: "spared",
    pos: [8211, 64, 8222],
    window_ticks: 120,
    facing: 0,
  });
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) => err instanceof CriticalPathParseError && err.pointer === "/steps/1/facing",
  );
  (raw["steps"] as Array<Record<string, unknown>>)[1] = {
    action: "witness-strike",
    assembly: "assembly/limb",
    expect: "missed",
    pos: [8211, 64, 8222],
    window_ticks: 120,
  };
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) => err instanceof CriticalPathParseError && err.pointer === "/steps/1/expect",
  );
});

// spec-0086 §6 — the `loop` step.

function loopRaw(step: Record<string, unknown>): Record<string, unknown> {
  const raw = validRaw();
  (raw["steps"] as unknown[]).splice(2, 0, step);
  return raw;
}

const LOOP_STEP = {
  action: "loop",
  loop: "loop/gallery",
  pos: [2, 67, 16],
  cross: [2, 67, 22],
  offset: [0, 0, -6],
  times: 2,
  transport: [2, 67, 16],
};

test("parses a loop step with exactly its keys", () => {
  const path = parseCriticalPath(loopRaw({ ...LOOP_STEP }));
  const step = path.steps[2]!;
  assert.equal(step.action, "loop");
  if (step.action !== "loop") return;
  assert.equal(step.loop, "loop/gallery");
  assert.deepEqual(step.offset, [0, 0, -6]);
  assert.equal(step.times, 2);
  assert.deepEqual(step.transport, [2, 67, 16]);
});

test("refuses a loop step with an unknown key", () => {
  assert.throws(
    () => parseCriticalPath(loopRaw({ ...LOOP_STEP, radius: 1 })),
    (e: unknown) => e instanceof CriticalPathParseError && /\/steps\/2\/radius/.test(e.message),
  );
});

test("refuses a loop step with a zero offset", () => {
  assert.throws(
    () => parseCriticalPath(loopRaw({ ...LOOP_STEP, offset: [0, 0, 0], transport: [2, 67, 22] })),
    (e: unknown) => e instanceof CriticalPathParseError && /\/steps\/2\/offset/.test(e.message),
  );
});

test("refuses a loop step that crosses fewer than once", () => {
  assert.throws(
    () => parseCriticalPath(loopRaw({ ...LOOP_STEP, times: 0 })),
    (e: unknown) => e instanceof CriticalPathParseError && /\/steps\/2\/times/.test(e.message),
  );
});

test("refuses a loop step whose transport is not cross + offset", () => {
  assert.throws(
    () => parseCriticalPath(loopRaw({ ...LOOP_STEP, transport: [2, 67, 15] })),
    (e: unknown) =>
      e instanceof CriticalPathParseError &&
      /\/steps\/2\/transport/.test(e.message) &&
      /cross \+ offset/.test(e.message),
  );
});

// --- format 5: a collect that takes from a holder entity (spec-0111 §5.4) ---

function withCollect(holder: unknown): Record<string, unknown> {
  const raw = validRaw();
  const steps = raw["steps"] as Record<string, unknown>[];
  steps.splice(2, 0, {
    action: "collect",
    objective: "obj/take-the-sword",
    item: "minecraft:iron_sword",
    count: 1,
    pos: [10, 65, 12],
    ...(holder === undefined ? {} : { holder }),
  });
  return raw;
}

test("a collect from a stand carries its kind, slot, click height and stance", () => {
  const path = parseCriticalPath(
    withCollect({ kind: "armor-stand", slot: "armor.head", click_height: 1.79, stance: [10, 65, 14] }),
  );
  const step = path.steps[2];
  assert.equal(step?.action, "collect");
  if (step?.action !== "collect") return;
  assert.deepEqual(step.holder, {
    kind: "armor-stand",
    slot: "armor.head",
    clickHeight: 1.79,
    stance: [10, 65, 14],
  });
});

test("a collect from a frame carries no click height — a frame is hit", () => {
  const path = parseCriticalPath(withCollect({ kind: "item-frame", slot: "contents" }));
  const step = path.steps[2];
  if (step?.action !== "collect") throw new Error("not a collect");
  assert.deepEqual(step.holder, { kind: "item-frame", slot: "contents" });
  // A container collect carries none at all.
  const plain = parseCriticalPath(withCollect(undefined)).steps[2];
  if (plain?.action !== "collect") throw new Error("not a collect");
  assert.equal(plain.holder, undefined);
});

test("a stand with no click height, an unknown kind or an unknown key is refused", () => {
  for (const [holder, pointer] of [
    [{ kind: "armor-stand", slot: "armor.head" }, "/steps/2/holder/click_height"],
    [{ kind: "painting", slot: "contents" }, "/steps/2/holder/kind"],
    [{ kind: "item-frame", slot: "contents", tag: "dw_holder_x" }, "/steps/2/holder"],
  ] as const) {
    assert.throws(
      () => parseCriticalPath(withCollect(holder)),
      (err: unknown) => err instanceof CriticalPathParseError && err.pointer.startsWith(pointer),
    );
  }
});

// --- format 15: a collect whose item the world supplies (DSL v0.81) ---

test("a gathered collect carries `gathered`; any value but true is refused", () => {
  const raw = withCollect(undefined);
  (raw["steps"] as Record<string, unknown>[])[2]!["gathered"] = true;
  const step = parseCriticalPath(raw).steps[2];
  if (step?.action !== "collect") throw new Error("not a collect");
  assert.equal(step.gathered, true);
  const plain = parseCriticalPath(withCollect(undefined)).steps[2];
  if (plain?.action !== "collect") throw new Error("not a collect");
  assert.equal(plain.gathered, undefined);
  const bad = withCollect(undefined);
  (bad["steps"] as Record<string, unknown>[])[2]!["gathered"] = false;
  assert.throws(
    () => parseCriticalPath(bad),
    (err: unknown) => err instanceof CriticalPathParseError && err.pointer === "/steps/2/gathered",
  );
});

test("a gathered collect carries its act as `use`; a use on a step not gathered is refused", () => {
  const raw = withCollect(undefined);
  const at = (raw["steps"] as Record<string, unknown>[])[2]!;
  at["gathered"] = true;
  at["use"] = { item: "minecraft:water_bucket", on: "minecraft:axolotl" };
  const step = parseCriticalPath(raw).steps[2];
  if (step?.action !== "collect") throw new Error("not a collect");
  assert.deepEqual(step.use, { item: "minecraft:water_bucket", on: "minecraft:axolotl" });
  const loose = withCollect(undefined);
  (loose["steps"] as Record<string, unknown>[])[2]!["use"] = { item: "minecraft:water_bucket", on: "minecraft:axolotl" };
  assert.throws(
    () => parseCriticalPath(loose),
    (err: unknown) => err instanceof CriticalPathParseError && err.pointer === "/steps/2/use",
  );
  const extra = withCollect(undefined);
  const e = (extra["steps"] as Record<string, unknown>[])[2]!;
  e["gathered"] = true;
  e["use"] = { item: "minecraft:water_bucket", on: "minecraft:axolotl", with: "both hands" };
  assert.throws(() => parseCriticalPath(extra), (err: unknown) => err instanceof CriticalPathParseError);
});

// --- spec-0108 §6.5: an act no step kind drives, performed by mock ----------------

const candle = {
  action: "mock",
  act: "shop/stall/offer-0",
  kind: "shop-offer",
  function: "hello-world:shop_pick_0_0",
  before: [{ objective: "dw.f_candle", holder: "#party", min: 1, max: 1, negate: true }],
  after: [{ objective: "dw.f_candle", holder: "#party", min: 1, max: 1, negate: false }],
};

test("a mock step parses its act, its function and the terms it changes", () => {
  const step = parseCriticalPath(withStep(candle)).steps[2];
  assert.deepEqual(step, candle);
});

test("a mock that asserts nothing, or asserts a different set before and after, is refused", () => {
  for (const [bad, pointer] of [
    [{ ...candle, after: [] }, "/steps/2/after"],
    [{ ...candle, before: [] }, "/steps/2/before"],
    [{ ...candle, function: "shop_pick_0_0" }, "/steps/2/function"],
    [{ ...candle, after: [{ objective: "dw.f_candle", holder: "#party", min: null, max: null, negate: false }] }, "/steps/2/after/0"],
    [{ ...candle, pos: [0, 64, 0] }, "/steps/2/pos"],
  ] as const) {
    assert.throws(
      () => parseCriticalPath(withStep(bad as Record<string, unknown>)),
      (e: unknown) => e instanceof CriticalPathParseError && e.pointer === pointer,
      JSON.stringify(bad),
    );
  }
});

// --- contract format 10: a story world's choice — an option that completes no objective ---

const trusted = {
  action: "choose",
  npc: "npc/keeper",
  pos: [5, 65, 4],
  command: "/trigger dw.dlg_keeper set 4",
  sets: [{ objective: "dw.f_trusted", holder: "#party", min: 1, max: 1, negate: false }],
};

test("a choose step parses its speaker, its command and the flags it sets", () => {
  const step = parseCriticalPath(withStep(trusted)).steps[2];
  assert.deepEqual(step, trusted);
});

test("a choose step that sets nothing, or names an objective, is refused", () => {
  for (const [bad, pointer] of [
    [{ ...trusted, sets: [] }, "/steps/2/sets"],
    [{ ...trusted, objective: "obj/talk" }, "/steps/2/objective"],
    [{ ...trusted, command: undefined }, "/steps/2/command"],
  ] as const) {
    assert.throws(
      () => parseCriticalPath(withStep(bad as Record<string, unknown>)),
      (e: unknown) => e instanceof CriticalPathParseError && e.pointer === pointer,
      JSON.stringify(bad),
    );
  }
});

// --- contract format 6: the pursuers each step is walked beside (spec-0132 §5.3) ---

/** `validRaw()` with every step's `pursuers` written out, the reach pursued. */
function pursuedRaw(): Record<string, unknown> {
  const raw = validRaw();
  const steps = raw["steps"] as Record<string, unknown>[];
  for (const s of steps) s["pursuers"] = [];
  steps[2]!["pursuers"] = [
    {
      actor: "actor/the-sleeper",
      kind: "minecraft:warden",
      census: "hello-world:actor_census_the_sleeper",
      entrance_ticks: 133,
    },
  ];
  return raw;
}

test("format 6: a step's pursuers are parsed, and an empty row is the default", () => {
  const path = parseStrict(pursuedRaw());
  assert.deepEqual(pursuersOf(path.steps[2]!), [
    {
      actor: "actor/the-sleeper",
      kind: "minecraft:warden",
      census: "hello-world:actor_census_the_sleeper",
      entranceTicks: 133,
      undated: false,
    },
  ]);
  assert.deepEqual(pursuersOf(path.steps[1]!), []);
  assert.ok(!("pursuers" in path.steps[1]!), "an empty row leaves no key on the parsed step");
});

test("format 6: a format-5 artifact is refused", () => {
  const raw = pursuedRaw();
  raw["format_version"] = 5;
  assert.throws(
    () => parseStrict(raw),
    (err: unknown) => err instanceof CriticalPathParseError && err.pointer === "/format_version",
  );
});

test("format 6: a walked step without `pursuers` is refused at parse", () => {
  const raw = pursuedRaw();
  delete (raw["steps"] as Record<string, unknown>[])[1]!["pursuers"];
  assert.throws(
    () => parseStrict(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError &&
      err.pointer === "/steps/1/pursuers" &&
      /required on every step/.test(err.message),
  );
});

test("format 6: a pursuer row is whole — a malformed actor or an unknown key is refused", () => {
  const bad = pursuedRaw();
  ((bad["steps"] as Record<string, unknown>[])[2]!["pursuers"] as Record<string, unknown>[])[0]![
    "actor"
  ] = "npc/curator";
  assert.throws(
    () => parseStrict(bad),
    (err: unknown) => err instanceof CriticalPathParseError && err.pointer === "/steps/2/pursuers/0/actor",
  );
  const extra = pursuedRaw();
  ((extra["steps"] as Record<string, unknown>[])[2]!["pursuers"] as Record<string, unknown>[])[0]![
    "width"
  ] = 0.9;
  assert.throws(
    () => parseStrict(extra),
    (err: unknown) => err instanceof CriticalPathParseError && err.pointer === "/steps/2/pursuers/0/width",
  );
});

// --- contract format 7: a limited objective let lapse (spec-0133 §8) --------------

const lapse = {
  action: "expire",
  objective: "obj/exit",
  wait_ticks: 1200,
  stand: [4, 65, 4],
  pos: [4, 65, 4],
};

test("format 7: an expire step parses with its objective, its wait and its stand", () => {
  const step = parseCriticalPath(withStep(lapse)).steps[2]!;
  assert.equal(step.action, "expire");
  if (step.action !== "expire") return;
  assert.equal(step.objective, "obj/exit");
  assert.equal(step.waitTicks, 1200);
  assert.deepEqual(step.stand, [4, 65, 4]);
});

test("format 7: an expire step without any one of its three fields is refused", () => {
  for (const key of ["objective", "wait_ticks", "stand"] as const) {
    const bad: Record<string, unknown> = { ...lapse };
    delete bad[key];
    assert.throws(
      () => parseCriticalPath(withStep(bad)),
      (e: unknown) => e instanceof CriticalPathParseError && e.pointer === `/steps/2/${key}`,
      key,
    );
  }
  assert.throws(
    () => parseCriticalPath(withStep({ ...lapse, wait_ticks: 0 })),
    (e: unknown) => e instanceof CriticalPathParseError && e.pointer === "/steps/2/wait_ticks",
  );
});

test("format 7: an expire step's pos is its critical position, which may differ from its stand", () => {
  const step = parseCriticalPath(withStep({ ...lapse, pos: [2, 65, 2] })).steps[2]!;
  if (step.action !== "expire") throw new Error(step.action);
  assert.deepEqual(step.pos, [2, 65, 2]);
  assert.deepEqual(step.stand, [4, 65, 4]);
});

test("format 11: an expire step waited aboard names its vehicle, and one on foot names none", () => {
  const seated = parseCriticalPath(withStep({ ...lapse, aboard: "vehicle/boat-1" })).steps[2]!;
  if (seated.action !== "expire") throw new Error(seated.action);
  assert.equal(seated.aboard, "vehicle/boat-1");
  const afoot = parseCriticalPath(withStep(lapse)).steps[2]!;
  if (afoot.action !== "expire") throw new Error(afoot.action);
  assert.equal("aboard" in afoot, false);
  for (const bad of ["boat-1", "", 3]) {
    assert.throws(
      () => parseCriticalPath(withStep({ ...lapse, aboard: bad })),
      (e: unknown) => e instanceof CriticalPathParseError && e.pointer === "/steps/2/aboard",
      String(bad),
    );
  }
});

test("a kill step carries the compiler's seat date when one is exported, and nothing when not", () => {
  const kill = {
    action: "kill",
    objective: "obj/beach",
    wave: "wave/beach",
    pos: [22, 65, 12],
    tag: "dw_wave_beach",
    count: 4,
    pursuers: [],
  };
  const dated = parseCriticalPath(withStep({ ...kill, seat_ticks: 600 })).steps[2]!;
  assert.equal(dated.action === "kill" && dated.seatTicks, 600);
  const plain = parseCriticalPath(withStep(kill)).steps[2]!;
  assert.equal(plain.action === "kill" && "seatTicks" in plain, false);
  for (const bad of [0, -1, 1.5, "600"]) {
    assert.throws(
      () => parseCriticalPath(withStep({ ...kill, seat_ticks: bad })),
      (e: unknown) => e instanceof CriticalPathParseError && e.pointer === "/steps/2/seat_ticks",
      String(bad),
    );
  }
});

test("format 13: a kill step carries the triggers its fight's bodies may fire while it is unattended", () => {
  const kill = {
    action: "kill",
    objective: "obj/stop-the-captain",
    wave: "wave/the-captain",
    pos: [122, 64, 457],
    tag: "dw_wave_the_captain",
    count: 4,
    pursuers: [],
  };
  const named = parseCriticalPath(
    withStep({ ...kill, unattended: ["trigger/cake-taken-pillager", "trigger/cake-taken-vindicator"] }),
  ).steps[2]!;
  assert.deepEqual(named.action === "kill" && named.unattended, [
    "trigger/cake-taken-pillager",
    "trigger/cake-taken-vindicator",
  ]);
  const plain = parseCriticalPath(withStep(kill)).steps[2]!;
  assert.equal(plain.action === "kill" && "unattended" in plain, false);
  for (const bad of [[], "trigger/x", [""], [3]]) {
    assert.throws(
      () => parseCriticalPath(withStep({ ...kill, unattended: bad })),
      (e: unknown) => e instanceof CriticalPathParseError && e.pointer === "/steps/2/unattended",
      JSON.stringify(bad),
    );
  }
});

test("format 22: the constant moved, and a format-21 artifact is refused", () => {
  assert.equal(CRITICAL_PATH_FORMAT_VERSION, 22);
  const raw = validRaw();
  raw["format_version"] = 21;
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) => err instanceof CriticalPathParseError && err.pointer === "/format_version",
  );
});

// spec-0135 §6: a ride step.
function withRide(ride: Record<string, unknown>): Record<string, unknown> {
  const raw = validRaw();
  const steps = raw["steps"] as Record<string, unknown>[];
  steps.splice(2, 0, ride);
  return raw;
}
function boatRide(): Record<string, unknown> {
  return {
    action: "ride",
    vehicle: "vehicle/gull",
    kind: "boat",
    board: [5, 68, 3],
    pos: [5, 68, 3],
    medium: [[8, 67, 3], [9, 67, 3], [10, 67, 3]],
    body: [[8, 67, 3], [8, 68, 3]],
    rate: 5,
    leave: [13, 68, 3],
    boards: true,
    stays: false,
  };
}

test("a ride step carries a riders census, and a census row is one of select and riders", () => {
  const row = { state: "state/aboard", objective: "dw.s_aboard", riders: "dw_vehicle_gull", region: [[0, 60, 0], [20, 70, 20]], count: 1 };
  const ride = parseCriticalPath(withRide({ ...boatRide(), census: [row] })).steps[2]!;
  assert.equal(ride.census?.[0]?.riders, "dw_vehicle_gull");
  assert.equal(ride.census?.[0]?.select, undefined);
  for (const bad of [
    { ...row, select: "tag=dw_wave_x" },
    { state: row.state, objective: row.objective, region: row.region, count: 1 },
    { ...row, riders: "gull" },
  ]) {
    assert.throws(() => parseCriticalPath(withRide({ ...boatRide(), census: [bad] })), CriticalPathParseError);
  }
});

test("a ride step parses with its fields per kind", () => {
  const boat = parseCriticalPath(withRide(boatRide())).steps[2]!;
  assert.equal(boat.action, "ride");
  if (boat.action !== "ride") return;
  assert.equal(boat.kind, "boat");
  assert.equal(boat.medium.length, 3);
  assert.deepEqual(boat.leave, [13, 68, 3]);
  assert.equal(boat.steeringItem, undefined);
  const pig = parseCriticalPath(
    withRide({ ...boatRide(), vehicle: "vehicle/race-pig", kind: "mount", steering_item: "minecraft:carrot_on_a_stick" }),
  ).steps[2]!;
  assert.equal(pig.action === "ride" && pig.steeringItem, "minecraft:carrot_on_a_stick");
  const cart = parseCriticalPath(withRide({ ...boatRide(), kind: "minecart", rate: 10.4 })).steps[2]!;
  assert.equal(cart.action === "ride" && cart.kind, "minecart");
});

test("a ride on from aboard may be one medium cell; a ride that boards may not", () => {
  const on = parseCriticalPath(withRide({ ...boatRide(), medium: [[8, 67, 3]], boards: false, stays: true })).steps[2]!;
  assert.ok(on.action === "ride" && !on.boards && on.stays);
  assert.throws(() => parseCriticalPath(withRide({ ...boatRide(), medium: [[8, 67, 3]] })), CriticalPathParseError);
  assert.throws(() => parseCriticalPath(withRide({ ...boatRide(), boards: "yes" })), CriticalPathParseError);
});

test("a ride step is refused without board, medium, leave or body, or with a rate at or under zero", () => {
  // A body cannot be boarded from inside itself.
  assert.throws(
    () => parseCriticalPath(withRide({ ...boatRide(), body: [boatRide()["board"]] })),
    CriticalPathParseError,
  );
  for (const key of ["board", "medium", "leave", "body", "boards", "stays"]) {
    const r = boatRide();
    delete r[key];
    assert.throws(() => parseCriticalPath(withRide(r)), CriticalPathParseError, key);
  }
  for (const rate of [0, -1]) {
    assert.throws(() => parseCriticalPath(withRide({ ...boatRide(), rate })), CriticalPathParseError, String(rate));
  }
  assert.throws(() => parseCriticalPath(withRide({ ...boatRide(), kind: "llama" })), CriticalPathParseError);
  assert.throws(() => parseCriticalPath(withRide({ ...boatRide(), medium: [[8, 67, 3]] })), CriticalPathParseError);
});

// Format 14: the bodies whose death the story reads.
test("format 14: `story_bodies` is parsed whole", () => {
  const path = parseCriticalPath(validRaw());
  assert.equal(path.storyBodies.examined, 3);
  assert.deepEqual(path.storyBodies.bodies, [
    { select: "tag=dw_wave_goat", of: "wave/goat", reads: ["its `on_kill`"], waves: ["wave/goat"] },
  ]);
});

test("format 14: a path with no `story_bodies` is refused, never defaulted", () => {
  const raw = validRaw();
  delete raw["story_bodies"];
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) => err instanceof CriticalPathParseError && err.pointer === "/story_bodies",
  );
});

test("format 14: a story body that states no read is refused", () => {
  const raw = validRaw();
  const sb = raw["story_bodies"] as { bodies: Record<string, unknown>[] };
  sb.bodies[0]!["reads"] = [];
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError && err.pointer === "/story_bodies/bodies/0/reads",
  );
});

// Format 18 (spec-0139 §3–§4): a step whose objective runs a race's course
// says how long the race may still run after its act.
test("a reach that runs a course carries how long its race may still run", () => {
  const line = {
    action: "reach",
    objective: "obj/line",
    anchor: "anchor/line",
    pos: [8, 65, 24],
    radius: 2,
    completion: { kind: "cube", lo: [6, 63, 22], hi: [10, 67, 26] },
    race_wait_ticks: 600,
  };
  const step = parseCriticalPath(withStep(line)).steps[2];
  assert.equal(step?.action === "reach" && step.raceWaitTicks, 600);
  const plain = parseCriticalPath(withStep({ ...line, race_wait_ticks: undefined })).steps[2];
  assert.equal(plain?.action === "reach" && "raceWaitTicks" in plain, false);
  for (const bad of [0, -5, 1.5, "600"]) {
    assert.throws(
      () => parseCriticalPath(withStep({ ...line, race_wait_ticks: bad })),
      (e: unknown) => e instanceof CriticalPathParseError && e.pointer === "/steps/2/race_wait_ticks",
      JSON.stringify(bad),
    );
  }
});

// Format 19 (spec-0145 §5.2): a `when` step — the cell, the items, the box.
function whenRaw(step: Record<string, unknown>): Record<string, unknown> {
  const raw = validRaw();
  (raw["steps"] as Record<string, unknown>[])[2] = { sets: [], ...step };
  return raw;
}

test("parses a when step with a place, its items and its hand", () => {
  const path = parseCriticalPath(
    whenRaw({
      action: "when",
      objective: "obj/stand-in-the-pen",
      items: ["minecraft:wheat", "minecraft:stick"],
      hand: "minecraft:wheat",
      pos: [10, 64, 12],
      stand: [11, 64, 12],
      place: { lo: [8, 64, 10], hi: [12, 66, 14] },
    }),
  );
  assert.deepEqual(path.steps[2], {
    action: "when",
    objective: "obj/stand-in-the-pen",
    items: ["minecraft:wheat", "minecraft:stick"],
    hand: "minecraft:wheat",
    pos: [10, 64, 12],
    stand: [11, 64, 12],
    place: { lo: [8, 64, 10], hi: [12, 66, 14] },
    sets: [],
  });
});

test("parses a when step with no place: no leg, nothing to stand on", () => {
  const path = parseCriticalPath(
    whenRaw({ action: "when", objective: "obj/laps", items: [], hand: null }),
  );
  assert.deepEqual(path.steps[2], { action: "when", objective: "obj/laps", items: [], hand: null, sets: [] });
});

test("refuses a when step whose stand is outside its place", () => {
  assert.throws(
    () =>
      parseCriticalPath(
        whenRaw({
          action: "when",
          objective: "obj/x",
          items: [],
          hand: null,
          pos: [10, 64, 12],
          stand: [20, 64, 12],
          place: { lo: [8, 64, 10], hi: [12, 66, 14] },
        }),
      ),
    (err: unknown) => err instanceof CriticalPathParseError && err.pointer === "/steps/2/stand",
  );
});

test("refuses a when step whose hand is no item of it, and one with half a place", () => {
  assert.throws(
    () => parseCriticalPath(whenRaw({ action: "when", objective: "obj/x", items: [], hand: "minecraft:stick" })),
    (err: unknown) => err instanceof CriticalPathParseError && err.pointer === "/steps/2/hand",
  );
  assert.throws(
    () =>
      parseCriticalPath(
        whenRaw({ action: "when", objective: "obj/x", items: [], hand: null, stand: [1, 2, 3] }),
      ),
    (err: unknown) => err instanceof CriticalPathParseError && /present together/.test(err.message),
  );
});

test("a when step names exactly one of objective and trigger (format 20)", () => {
  assert.throws(
    () => parseCriticalPath(whenRaw({ action: "when", items: [], hand: null })),
    (err: unknown) => err instanceof CriticalPathParseError && /exactly one of/.test(err.message),
  );
  assert.throws(
    () =>
      parseCriticalPath(
        whenRaw({ action: "when", objective: "obj/x", trigger: "trigger/x", items: [], hand: null }),
      ),
    (err: unknown) => err instanceof CriticalPathParseError && /exactly one of/.test(err.message),
  );
  assert.throws(
    () => parseCriticalPath(whenRaw({ action: "when", trigger: "obj/x", items: [], hand: null })),
    (err: unknown) => err instanceof CriticalPathParseError && err.pointer === "/steps/2/trigger",
  );
  const path = parseCriticalPath(
    whenRaw({ action: "when", trigger: "trigger/stand-in-the-ring", items: [], hand: null }),
  );
  assert.deepEqual(path.steps[2], {
    action: "when",
    trigger: "trigger/stand-in-the-ring",
    items: [],
    hand: null,
    sets: [],
  });
});

// Format 22 (spec-0148 §7.2): the blocks a `when` step sets.
test("parses a when step's blocks to set, each by its input, and refuses a malformed row", () => {
  const lever = {
    cell: [9, 65, 11],
    block: "minecraft:lever",
    input: "use",
    property: "powered",
    value: "true",
    hold: "stays",
    stand: [9, 64, 13],
  };
  const plate = {
    cell: [10, 64, 12],
    block: "minecraft:stone_pressure_plate",
    input: "touch",
    property: "powered",
    value: "true",
    hold: "while",
  };
  const button = {
    cell: [10, 65, 13],
    block: "minecraft:stone_button",
    input: "use",
    property: "powered",
    value: "true",
    hold: "lapses=20",
  };
  const target = {
    cell: [9, 67, 1],
    block: "minecraft:target",
    input: "shot",
    property: "power",
    value: "15",
    hold: "lapses=8",
    stand: [5, 65, 1],
    aim: [9.0009765625, 67.5, 1.5],
  };
  const placed = {
    action: "when",
    objective: "obj/the-vault",
    items: [],
    hand: null,
    pos: [10, 64, 12],
    stand: [10, 64, 12],
    place: { lo: [10, 64, 12], hi: [10, 64, 12] },
  };
  const path = parseCriticalPath(whenRaw({ ...placed, sets: [lever, plate, button, target] }));
  const step = path.steps[2];
  assert.ok(step?.action === "when");
  assert.deepEqual(step.sets, [lever, plate, button, target]);
  const bad: [Record<string, unknown>, string][] = [
    [{ ...lever, input: "strike" }, "/steps/2/sets/0/input"],
    [{ ...lever, hold: "forever" }, "/steps/2/sets/0/hold"],
    [{ ...lever, stand: undefined }, "/steps/2/sets/0/stand"],
    [{ ...plate, stand: [1, 2, 3] }, "/steps/2/sets/0/stand"],
    [{ ...lever, colour: "red" }, "/steps/2/sets/0"],
    // A shot is loosed through the point the build names; nothing else is.
    [{ ...target, aim: undefined }, "/steps/2/sets/0/aim"],
    [{ ...lever, aim: [1, 2, 3] }, "/steps/2/sets/0/aim"],
  ];
  for (const [row, pointer] of bad) {
    assert.throws(
      () => parseCriticalPath(whenRaw({ ...placed, sets: [row] })),
      (err: unknown) => err instanceof CriticalPathParseError && err.pointer.startsWith(pointer),
      JSON.stringify(row),
    );
  }
  // A value that lapses is made from the step's own stand only where it has one.
  assert.throws(
    () => parseCriticalPath(whenRaw({ action: "when", objective: "obj/x", items: [], hand: null, sets: [button] })),
    (err: unknown) => err instanceof CriticalPathParseError && err.pointer === "/steps/2/sets/0/stand",
  );
  // A format-22 `when` step always states its rows.
  const raw = whenRaw({ action: "when", objective: "obj/x", items: [], hand: null });
  delete (raw["steps"] as Record<string, unknown>[])[2]!["sets"];
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) => err instanceof CriticalPathParseError && err.pointer === "/steps/2/sets",
  );
});
