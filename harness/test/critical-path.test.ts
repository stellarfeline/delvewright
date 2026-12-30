import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import {
  CRITICAL_PATH_FORMAT_VERSION,
  CriticalPathParseError,
  describeKeepOut,
  parseCriticalPath as parseStrict,
  parseCriticalPathJson as parseStrictJson,
  pursuersOf,
  parseCensus,
  stepObjective,
} from "../src/critical-path.ts";
import type { KeepOut } from "../src/critical-path.ts";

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
    harness_tag: "dw_harness",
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
        action: "perform",
        of: { verb: "reach", id: "obj/exit" },
        given: [],
        steps: [{ do: "go", granted: false, stand: [8, 65, 24] }],
        passes: [{ complete: "obj/exit" }],
        tries: 1,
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
    action: "perform",
    of: { verb: "reach", id: "obj/exit" },
    given: [],
    steps: [{ do: "go", granted: false, stand: [8, 65, 24] }],
    passes: [{ complete: "obj/exit" }],
    tries: 1,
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
  (raw["steps"] as Record<string, unknown>[])[2] = { ...(raw["steps"] as Record<string, unknown>[])[2], transport: [261, 65, 4] };
  const path = parseCriticalPath(raw);
  assert.deepEqual((path.steps[2] as { transport?: unknown }).transport, [261, 65, 4]);
});

test("a step without transport carries no transport key (byte-identical shape)", () => {
  const path = parseCriticalPath(validRaw());
  assert.ok(!("transport" in path.steps[2]!));
});

test("rejects a malformed transport marker with a precise pointer", () => {
  const raw = validRaw();
  (raw["steps"] as Record<string, unknown>[])[2] = { ...(raw["steps"] as Record<string, unknown>[])[2], transport: [1, 2] };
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
      /select-class, talk-to, choose, kill, collect, rest, witness-strike, loop, mock, wipe, perform, assert-complete/.test(err.message),
  );
});

test("accepts a v0.3 path with kill / collect steps", () => {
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
  (raw["steps"] as Record<string, unknown>[])[1] = {
    ...(raw["steps"] as Record<string, unknown>[])[1],
    sneak: true,
  };
  const path = parseCriticalPath(raw);
  assert.equal((path.steps[1] as { sneak?: boolean }).sneak, true);
});

test("normalizes sneak:false to an absent key (default off)", () => {
  const raw = validRaw();
  raw["version"] = "0.4.0";
  (raw["steps"] as Record<string, unknown>[])[1] = {
    ...(raw["steps"] as Record<string, unknown>[])[1],
    sneak: false,
  };
  const path = parseCriticalPath(raw);
  assert.ok(!("sneak" in path.steps[1]!));
});

test("rejects a non-boolean sneak with a precise pointer", () => {
  const raw = validRaw();
  raw["version"] = "0.4.0";
  (raw["steps"] as Record<string, unknown>[])[1] = {
    ...(raw["steps"] as Record<string, unknown>[])[1],
    sneak: "yes",
  };
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError &&
      err.pointer === "/steps/1/sneak" &&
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
  (raw["steps"] as Record<string, unknown>[])[2] = { ...(raw["steps"] as Record<string, unknown>[])[2], cutscene_seconds: 0 };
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
  assert.equal(stepObjective(path.steps[2]!), "obj/exit");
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
  raw["format_version"] = 22; // the previous contract: a `play` step granted whole
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) =>
      err instanceof CriticalPathParseError && err.pointer === "/format_version",
  );
});

test("rejects an objective-bearing step with no objective id", () => {
  for (const i of [1]) {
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
    (raw["steps"] as Array<Record<string, unknown>>)[1]!["objective"] = bad;
    assert.throws(
      () => parseCriticalPath(raw),
      (err: unknown) =>
        err instanceof CriticalPathParseError &&
        err.pointer === "/steps/1/objective" &&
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

test("a rest pressed on its block carries the press the compiler aimed, and the bot chooses no face", () => {
  const press = {
    do: "use-block",
    granted: false,
    stand: [12, 63, -7],
    target: { cell: [12, 63, -8] },
    aim: [12.5, 63.4, -7.25],
    face: "south",
  };
  const rest = {
    action: "rest",
    bonfire: 0,
    anchor: "anchor/bell",
    pos: [12, 63, -8],
    command: "/trigger dw.rest set 2",
    block: "minecraft:bell[attachment=floor,facing=south]",
  };
  const raw = validRaw();
  (raw["steps"] as unknown[]).splice(1, 0, { ...rest, press });
  const step = parseCriticalPath(raw).steps[1]!;
  assert.equal(step.action, "rest");
  assert.equal(step.action === "rest" ? step.press?.face : undefined, "south");
  // A block with no press, and a press with no block, are each refused.
  for (const bad of [rest, { ...rest, block: undefined, press }]) {
    const r = validRaw();
    (r["steps"] as unknown[]).splice(1, 0, bad);
    assert.throws(
      () => parseCriticalPath(r),
      (err: unknown) => err instanceof CriticalPathParseError && /both its `block` and its `press`/.test(err.message),
    );
  }
  // A press that is no use on a block is refused.
  const r = validRaw();
  (r["steps"] as unknown[]).splice(1, 0, { ...rest, press: { do: "wait", granted: false, for: 1 } });
  assert.throws(
    () => parseCriticalPath(r),
    (err: unknown) => err instanceof CriticalPathParseError && err.pointer === "/steps/1/press",
  );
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

/** A verb's perform step as the wire writes it: a walk to `stand` and its verb's oracle. */
function performRaw(verb: string, id: string, stand: readonly number[]): Record<string, unknown> {
  const passes = verb === "trigger" ? [{ fired: id }] : [{ complete: id }];
  return { action: "perform", of: { verb, id }, given: [], steps: [{ do: "go", granted: false, stand }], passes, tries: 1 };
}

function withStep(step: Record<string, unknown>): Record<string, unknown> {
  const raw = validRaw();
  const steps = raw["steps"] as unknown[];
  steps.splice(2, 0, step);
  return raw;
}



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






// --- spec-0083: a trigger that carries the party --------------------------------



// --- a step performed beside an armed completion volume -------------------------


test("a keep-out row may name a trigger the path never performs, and reads as one volume", () => {
  const step = parseCriticalPath(
    withStep({
      ...performRaw("reach", "obj/walk-out", [5, 65, 8]),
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
  const base = performRaw("trigger", "trigger/t", [0, 64, 0]);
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
  const base = performRaw("trigger", "trigger/t", [1, 64, 0]);
  // Seven blocks east: under 2 x TRANSPORT_NEAR on x, level on y.
  assert.throws(
    () => parseCriticalPath(withStep({ ...base, transport: [8, 64, 0] })),
    (e: unknown) =>
      e instanceof CriticalPathParseError &&
      e.pointer === "/steps/2/transport" &&
      /\[1, 64, 0\]/.test(e.message) &&
      /\[8, 64, 0\]/.test(e.message) &&
      /TRANSPORT_NEAR \(8\)/.test(e.message),
  );
  // Eight blocks east is observable, and so is a short hop five blocks down.
  parseCriticalPath(withStep({ ...base, transport: [9, 64, 0] }));
  parseCriticalPath(withStep({ ...base, transport: [2, 59, 0] }));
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
  // `before` may also name what its gate waits for and the act leaves alone.
  const gated = {
    ...candle,
    before: [...candle.before, { objective: "dw.f_scene", holder: "#party", min: 1, max: 1, negate: false }],
  };
  assert.deepEqual(parseCriticalPath(withStep(gated)).steps[2], gated);
});

test("a mock that asserts nothing, or a score it never read before, is refused", () => {
  for (const [bad, pointer] of [
    [{ ...candle, after: [] }, "/steps/2/after"],
    [{ ...candle, before: [] }, "/steps/2/before"],
    [{ ...candle, before: [{ ...candle.before[0], objective: "dw.f_other" }] }, "/steps/2/before"],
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

test("format 26: the constant moved, and a format-25 artifact is refused", () => {
  assert.equal(CRITICAL_PATH_FORMAT_VERSION, 26);
  const raw = validRaw();
  raw["format_version"] = 25;
  assert.throws(
    () => parseCriticalPath(raw),
    (err: unknown) => err instanceof CriticalPathParseError && err.pointer === "/format_version",
  );
});

test("a ride's perform step carries a riders census, and a census row is one of select and riders", () => {
  const row = { state: "state/aboard", objective: "dw.s_aboard", riders: "dw_vehicle_gull", region: [[0, 60, 0], [20, 70, 20]], count: 1 };
  const ride = { ...performRaw("ride", "vehicle/gull", [5, 68, 3]), passes: [] };
  const step = parseCriticalPath(withStep({ ...ride, census: [row] })).steps[2]!;
  assert.equal(step.census?.[0]?.riders, "dw_vehicle_gull");
  assert.equal(step.census?.[0]?.select, undefined);
  for (const bad of [
    { ...row, select: "tag=dw_wave_x" },
    { state: row.state, objective: row.objective, region: row.region, count: 1 },
    { ...row, riders: "gull" },
  ]) {
    assert.throws(() => parseCriticalPath(withStep({ ...ride, census: [bad] })), CriticalPathParseError);
  }
});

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
  const line = { ...performRaw("reach", "obj/line", [8, 65, 24]), race_wait_ticks: 600 };
  const step = parseCriticalPath(withStep(line)).steps[2];
  assert.equal(step?.action === "perform" && step.raceWaitTicks, 600);
  const plain = parseCriticalPath(withStep({ ...line, race_wait_ticks: undefined })).steps[2];
  assert.equal(plain?.action === "perform" && "raceWaitTicks" in plain, false);
  for (const bad of [0, -5, 1.5, "600"]) {
    assert.throws(
      () => parseCriticalPath(withStep({ ...line, race_wait_ticks: bad })),
      (e: unknown) => e instanceof CriticalPathParseError && e.pointer === "/steps/2/race_wait_ticks",
      JSON.stringify(bad),
    );
  }
});

// --- format 23 (spec-0150 §3): the perform step ----------------------------------

const FIXTURES = [
  "critical-path-format-26-built.json",
  "world-path-1-format-26-built.json",
  "critical-path-format-26-play.json",
];

function fixture(name: string): Record<string, unknown> {
  return JSON.parse(readFileSync(new URL(`./fixtures/${name}`, import.meta.url), "utf8")) as Record<string, unknown>;
}

test("every committed format-26 path a delvec build wrote is parsed whole", () => {
  let performs = 0;
  for (const f of FIXTURES) {
    const path = parseStrict(fixture(f));
    performs += path.steps.filter((s) => s.action === "perform").length;
    assert.equal(path.formatVersion, 26, f);
  }
  process.stdout.write(`format-26 paths parsed: ${FIXTURES.length}, ${performs} perform step(s)\n`);
  assert.ok(performs > 0);
});

test("a play's perform step parses its premise, what it is for, its given and its holds", () => {
  const path = parseStrict(fixture("critical-path-format-26-play.json"));
  const play = path.steps[2]!;
  if (play.action !== "perform" || !("play" in play.of)) throw new Error("not a play's perform step");
  assert.equal(play.of.play, "play/run-the-laps");
  assert.deepEqual(play.of.for, { objective: "obj/exit" });
  assert.equal(play.given.length, 1);
  assert.deepEqual(play.passes, [{ holds: [{ holder: "#party", min: 1, max: 1, negate: false, objective: "dw.c_raced" }], within: 20 }]);
  assert.deepEqual(play.steps.map((s) => s.do), ["go", "look", "hold", "use-block", "wait"]);
});

test("no second way: a format-22 path, a `play` step, a `grant` key and an unknown input are refused", () => {
  const refusals: string[] = [];
  const refuse = (what: string, raw: Record<string, unknown>, pointer: RegExp) => {
    assert.throws(
      () => parseStrict(raw),
      (e: unknown) => e instanceof CriticalPathParseError && pointer.test(e.pointer),
      what,
    );
    refusals.push(what);
  };
  const old = fixture("critical-path-format-26-play.json");
  old["format_version"] = 22;
  refuse("a format-22 path", old, /^\/format_version$/);
  const play = fixture("critical-path-format-26-play.json");
  (play["steps"] as Record<string, unknown>[])[2] = { ...(play["steps"] as Record<string, unknown>[])[2], action: "play" };
  refuse("a `play` step", play, /^\/steps\/2\/action$/);
  const grant = fixture("critical-path-format-26-play.json");
  (grant["steps"] as Record<string, unknown>[])[2]!["grant"] = { function: "x:y", before: [], after: [] };
  refuse("a `grant` key", grant, /^\/steps\/2\/grant$/);
  const blow = fixture("critical-path-format-26-play.json");
  ((blow["steps"] as Record<string, unknown>[])[2]!["steps"] as Record<string, unknown>[])[3]!["do"] = "strike-block";
  refuse("an input the bot does not know", blow, /^\/steps\/2\/steps\/3\/do$/);
  process.stdout.write(`refused: ${refusals.length} — ${refusals.join("; ")}\n`);
  assert.equal(refusals.length, 4);
});

test("the path names the harness's tag, and `once` is a `when` step's alone", () => {
  const file = "critical-path-format-26-play.json";
  assert.equal(parseStrict(fixture(file)).harnessTag, "dw_harness");
  const refused = (raw: Record<string, unknown>, pointer: string) =>
    assert.throws(
      () => parseStrict(raw),
      (e: unknown) => e instanceof CriticalPathParseError && e.pointer === pointer,
      pointer,
    );
  const untagged = fixture(file);
  delete untagged["harness_tag"];
  refused(untagged, "/harness_tag");
  refused({ ...fixture(file), harness_tag: "@a" }, "/harness_tag");

  const waiting = (verb: string, once: unknown) => {
    const raw = fixture(file);
    const step = { action: "perform", of: { verb, id: "trigger/bell" }, given: [], steps: [], passes: [{ fired: "trigger/bell", once }], tries: 1, pursuers: [] };
    (raw["steps"] as unknown[])[2] = step;
    return raw;
  };
  const step = parseCriticalPath(waiting("when", true)).steps[2]!;
  assert.deepEqual(step.action === "perform" && step.passes, [{ fired: "trigger/bell", once: true }]);
  refused(waiting("trigger", true), "/steps/2/passes/0/once");
  refused(waiting("when", false), "/steps/2/passes/0/once");
});

test("a play's `runs_out` names steps in front of it, and is a play's alone", () => {
  const file = "critical-path-format-26-play.json";
  const withRows = (runs_out: unknown) => {
    const raw = fixture(file);
    (raw["steps"] as Record<string, unknown>[])[2]!["runs_out"] = runs_out;
    return raw;
  };
  const play = parseStrict(withRows([{ step: 1, ticks: 96 }])).steps[2]!;
  assert.deepEqual(play.action === "perform" && play.runsOut, [{ step: 1, ticks: 96 }]);
  const refused = (raw: Record<string, unknown>, pointer: string) =>
    assert.throws(
      () => parseStrict(raw),
      (e: unknown) => e instanceof CriticalPathParseError && e.pointer === pointer,
      pointer,
    );
  refused(withRows([]), "/steps/2/runs_out");
  refused(withRows([{ step: 2, ticks: 96 }]), "/steps/2/runs_out/0/step");
  refused(withRows([{ step: 1, ticks: 0 }]), "/steps/2/runs_out/0/ticks");
  const verb = fixture(file);
  const at = (verb["steps"] as Record<string, unknown>[]).findIndex((s) => "verb" in ((s["of"] ?? {}) as object));
  (verb["steps"] as Record<string, unknown>[])[at]!["runs_out"] = [{ step: 1, ticks: 96 }];
  refused(verb, `/steps/${at}/runs_out`);
});

test("a verb's step carries the `given` a timeline still has to give it", () => {
  const given = [{ objective: "dw.f_slipped", holder: "#party", min: 1, max: 1, negate: false }];
  const path = parseCriticalPath(withStep({ ...performRaw("reach", "obj/exit", [8, 65, 24]), given }));
  const step = path.steps[2];
  assert.ok(step?.action === "perform");
  assert.deepEqual(step.given, given);
});

test("a perform step's keys are refused by name: a `given` that is no term, a `sets` row, an oracle the bot does not read, a missing input key", () => {
  const verb = performRaw("reach", "obj/exit", [8, 65, 24]);
  for (const [step, pointer] of [
    [{ ...verb, given: "dw.f" }, "/steps/2/given"],
    [{ ...verb, sets: [] }, "/steps/2/sets"],
    [{ ...verb, passes: [{ reached: "obj/exit" }] }, "/steps/2/passes/0"],
    [{ ...verb, steps: [{ do: "go", granted: false }] }, "/steps/2/steps/0/stand"],
    [{ ...verb, of: { verb: "kill", id: "obj/exit" } }, "/steps/2/of/verb"],
    [{ ...verb, tries: 0 }, "/steps/2/tries"],
  ] as const) {
    assert.throws(
      () => parseCriticalPath(withStep(step as Record<string, unknown>)),
      (e: unknown) => e instanceof CriticalPathParseError && e.pointer === pointer,
      pointer,
    );
  }
});

test("only a shot is made twice: `tries` over 1 needs a `look` and a held `use-item` last", () => {
  const built = parseStrict(fixture("critical-path-format-26-built.json"));
  const shot = built.steps.find((s) => s.action === "perform" && s.tries > 1);
  assert.ok(shot !== undefined, "the fixture carries a shot");
  const verb = { ...performRaw("when", "obj/hit", [8, 65, 24]), tries: 20 };
  assert.throws(
    () => parseCriticalPath(withStep(verb)),
    (e: unknown) => e instanceof CriticalPathParseError && e.pointer === "/steps/2/tries",
  );
});
