// The party run's pure half (spec-0141 §6): its schedule over the path's step
// boundaries, the reading's wire format, and each verdict — driven green and
// driven red.

import { test } from "node:test";
import assert from "node:assert/strict";
import type { Seat } from "../src/death-loop.ts";
import { EventEmitter } from "node:events";
import type { PerformStep, Step } from "../src/critical-path.ts";
import {
  IDLER,
  MEMBERS,
  movedTogether,
  partySeats,
  crossingLandings,
  judgeArrival,
  judgeCarried,
  judgeIdler,
  judgeOwed,
  judgeTellings,
  parseReadings,
  partyFromEnv,
  readingCommands,
  owedPlace,
  scheduleParty,
  memberCountSerial,
  memberPlayCommands,
  parseMemberPlay,
  playTerms,
  playYieldItems,
  type Crossing,
  type MemberReading,
} from "../src/party.ts";
import { PartyRun } from "../src/party-live.ts";
import { performanceSections } from "../src/performance.ts";
import type { GateTerm } from "../src/death-loop.ts";

const seats: Seat[] = [
  { cp: -1, label: "entry", cell: [0, 64, 0], inForceAfter: -1 },
  { cp: 0, label: "the bell fire", cell: [40, 70, 8], inForceAfter: 5 },
];

function steps(n: number): Step[] {
  const out: Step[] = [{ action: "select-class", class: "c", command: "/trigger dw.class set 1" } as Step];
  for (let i = 1; i < n; i++) out.push({ action: "reach" } as unknown as Step);
  return out;
}

function reading(over: Partial<MemberReading>): MemberReading {
  return {
    name: IDLER,
    online: true,
    pos: [0.5, 64, 0.5],
    mode: 2,
    observing: false,
    granted: 2,
    partyGranted: 2,
    deaths: 0,
    cp: 0,
    crossed: undefined,
    partyCrossed: undefined,
    crossCp: undefined,
    ...over,
  };
}

test("the switch is the environment's, off by default", () => {
  assert.equal(partyFromEnv({}), false);
  assert.equal(partyFromEnv({ DELVEWRIGHT_PARTY: "1" }), true);
  assert.equal(partyFromEnv({ DELVEWRIGHT_PARTY: "0" }), false);
});

test("the late member joins once a seat is armed and no earlier than halfway; the away member brackets beats", () => {
  const s = scheduleParty(steps(20), 18, seats)!;
  assert.equal(s.boundaries, 18);
  assert.equal(s.lateJoinAfter, 9, "halfway, past the first armed seat at 5");
  assert.equal(s.dropAfter, 4);
  assert.equal(s.rejoinAfter, 13);
  assert.equal(s.classCommand, "/trigger dw.class set 1");
  // A seat armed late pulls the join after it.
  const late = scheduleParty(steps(20), 18, [{ ...seats[1]!, inForceAfter: 15 }])!;
  assert.equal(late.lateJoinAfter, 15);
  // A path too short to separate the acts binds nothing.
  assert.equal(scheduleParty(steps(3), 2, seats), undefined);
  // No class step: the members take none.
  const plain = scheduleParty(steps(10).slice(1), 8, [])!;
  assert.equal(plain.classCommand, undefined);
  assert.ok(plain.dropAfter < plain.rejoinAfter && plain.rejoinAfter <= 7);
});

test("a reading round-trips through the server's rendering, an offline member included", () => {
  const cmds = readingCommands(7, MEMBERS);
  assert.equal(cmds.length, MEMBERS.length * 2);
  assert.ok(cmds[0]!.startsWith("/tellraw @s "));
  assert.ok(cmds[0]!.includes('"entity":"@a[name=party_idle,limit=1]"'));
  assert.ok(cmds[1]!.includes("tag=dw_cutscene"));
  const lines = [
    "[dw:party 7 party_idle|[0.5d, 64.0d, 0.5d]|2|3|3|0|1|2|2|0]",
    "[dw:party-obs 7 party_idle]",
    "[dw:party 7 party_late||||3||1||2|0]",
    "[dw:party 7 party_away|[1.0d,64.0d,2.0d]|3|1|3|1|1|1|2|0]",
    "[dw:party 6 party_away|[9.0d, 64.0d, 9.0d]|2|3|3|0|1|||]",
  ];
  const r = parseReadings(7, lines, MEMBERS);
  assert.deepEqual(r.get("party_idle"), {
    name: "party_idle",
    online: true,
    pos: [0.5, 64, 0.5],
    mode: 2,
    observing: true,
    granted: 3,
    partyGranted: 3,
    deaths: 0,
    cp: 1,
    crossed: 2,
    partyCrossed: 2,
    crossCp: 0,
  });
  const late = r.get("party_late")!;
  assert.equal(late.online, false);
  assert.equal(late.granted, undefined);
  assert.equal(late.crossed, undefined);
  assert.equal(late.partyCrossed, 2);
  assert.equal(r.get("party_away")!.pos![0], 1, "the stale serial's line is not this reading");
  assert.throws(() => parseReadings(8, lines, MEMBERS), /stated nothing for party_idle/);
});

test("the idler holds where it stood, and is red when moved, stranded or seated wrong", () => {
  const stand: [number, number, number] = [0.5, 64, 0.5];
  assert.equal(judgeIdler(stand, 0, reading({}), seats, "after step 3"), undefined);
  assert.match(
    judgeIdler(stand, 0, reading({ pos: [6.5, 64, 0.5] }), seats, "after step 3")!,
    /moved .* with no death of its own/,
  );
  assert.match(judgeIdler(stand, 0, reading({ mode: 3 }), seats, "after step 3")!, /stranded out of play/);
  assert.match(judgeIdler(stand, 0, reading({ observing: true }), seats, "x")!, /observation tag/);
  assert.match(judgeIdler(stand, 0, reading({ online: false, pos: undefined }), seats, "x")!, /not on the server/);
  // A death into a declared respawn wait is the table's state, not a strand —
  // until the path is over.
  const waiting = reading({ deaths: 1, mode: 3, observing: true });
  assert.equal(judgeIdler(stand, 0, waiting, seats, "after step 3"), undefined);
  assert.match(judgeIdler(stand, 0, waiting, seats, "after the path", undefined, true)!, /stranded out of play/);
  assert.match(judgeIdler(stand, 0, reading({ mode: 3, observing: true }), seats, "x")!, /stranded out of play/);
  // A death puts it on the seat in force, which is where the table says it stands.
  assert.equal(judgeIdler(stand, 0, reading({ deaths: 1, pos: [40.5, 70, 8.5] }), seats, "x"), undefined);
  assert.match(judgeIdler(stand, 0, reading({ deaths: 1, pos: [0.5, 64, 0.5] }), seats, "x")!, /where the party is \(the bell fire\)/);
  // It came back on the entry, and the bell fire was armed before the reading.
  const back = reading({ deaths: 1, pos: [0.5, 64, 0.5] });
  assert.equal(judgeIdler(stand, 0, back, seats, "x", undefined, false, -1), undefined);
  assert.match(judgeIdler(stand, 0, reading({ deaths: 1, pos: [20.5, 64, 0.5] }), seats, "x", undefined, false, -1)!, /died and stands/);
});

test("a member's grants are level with the party's, and a build with none is unbound", () => {
  assert.deepEqual(judgeOwed(reading({}), "m").ok, true);
  const behind = judgeOwed(reading({ granted: 1 }), "m");
  assert.equal(behind.ok, false);
  assert.match(behind.detail, /never reached this member/);
  assert.equal(judgeOwed(reading({ granted: undefined }), "m").ok, false);
  const none = judgeOwed(reading({ granted: undefined, partyGranted: undefined }), "m");
  assert.equal(none.bound, false);
});

test("a late member arrives on the seat in force, or the entry before any", () => {
  assert.equal(judgeArrival(reading({ pos: [40.5, 70, 8.5] }), seats).ok, true);
  const wrong = judgeArrival(reading({ pos: [0.5, 64, 0.5] }), seats);
  assert.equal(wrong.ok, false);
  assert.match(wrong.detail, /the bell fire/);
  assert.equal(judgeArrival(reading({ cp: -1, pos: [0.5, 64, 0.5] }), seats).ok, true);
  assert.equal(judgeArrival(reading({ cp: undefined, pos: [0.5, 64, 0.5] }), seats).ok, true);
  assert.equal(judgeArrival(reading({ cp: 4 }), seats).bound, false);
});

test("a member present is told every beat the walker is told, and never one it was away for", () => {
  const walker = [
    { token: "obj/a", at: 10_000 },
    { token: "obj/b", at: 20_000 },
    { token: "obj/c", at: 40_000 },
  ];
  // Present throughout, heard all three.
  const all = judgeTellings(walker, walker.map((h) => ({ ...h, at: h.at + 5 })), [{ from: 0 }]);
  assert.deepEqual([all.owed, all.heard, all.missing.length, all.replayed.length], [3, 3, 0, 0]);
  // Present throughout, missed one.
  const missed = judgeTellings(walker, [walker[0]!, walker[2]!], [{ from: 0 }]);
  assert.deepEqual(missed.missing, ["obj/b"]);
  // Away from 15s to 30s: owed a and c only; `b` replayed on return is red.
  const away = [{ from: 0, to: 15_000 }, { from: 30_000 }];
  const ok = judgeTellings(walker, [walker[0]!, walker[2]!], away);
  assert.deepEqual([ok.owed, ok.heard, ok.missing.length, ok.replayed.length], [2, 2, 0, 0]);
  const replay = judgeTellings(walker, [walker[0]!, { token: "obj/b", at: 30_100 }, walker[2]!], away);
  assert.deepEqual(replay.replayed, ["obj/b"]);
  // A beat at the moment of a join is neither owed nor a replay.
  const edge = judgeTellings([{ token: "obj/d", at: 30_500 }], [], away);
  assert.deepEqual([edge.owed, edge.edge, edge.missing.length], [0, 1, 0]);
});

test("a crossing carries the idler onto a seat by its landing, and a member owed it is put where the party is", () => {
  const crossing: Crossing = { after: 6, landing: [300, 65, 4], cp: 0 };
  // Carried: on a seat within the ring, level with the party's count.
  assert.equal(
    judgeCarried(reading({ pos: [301.5, 65, 5.5], crossed: 1, partyCrossed: 1 }), crossing, "idler"),
    undefined,
  );
  // Left behind in the old area: red.
  assert.match(
    judgeCarried(reading({ pos: [0.5, 64, 0.5], crossed: undefined, partyCrossed: 1 }), crossing, "idler")!,
    /was not carried by the crossing after step 6/,
  );
  // By the landing but not counted: red.
  assert.match(
    judgeCarried(reading({ pos: [300.5, 65, 4.5], crossed: 0, partyCrossed: 1 }), crossing, "idler")!,
    /holds 0 crossing/,
  );
  // Owed, with the checkpoint kept at the crossing still in force: the landing.
  assert.deepEqual(owedPlace(seats, 0, crossing)!.point, [300.5, 65, 4.5]);
  // A checkpoint armed since: its seat.
  assert.deepEqual(owedPlace(seats, 0, { ...crossing, cp: undefined })!.point, [40.5, 70, 8.5]);
  // No checkpoint ever, before or since: the landing.
  assert.deepEqual(owedPlace(seats, undefined, { ...crossing, cp: undefined })!.point, [300.5, 65, 4.5]);
  // No crossing: the seat in force, as before.
  assert.deepEqual(owedPlace(seats, 0, undefined)!.point, [40.5, 70, 8.5]);
  // The crossing's checkpoint is the engine's own record (`#xcp`), read off the
  // server: a crossing made under no checkpoint (-1), with checkpoint 0 set by
  // the step after it — standing by the time any reading is taken after the
  // crossing — owes a returning member the checkpoint's seat.
  const [xcp] = parseReadings(9, ["[dw:party 9 party_idle|[300.5d,65.0d,4.5d]|2|3|3|0|0|1|1|-1]"], [IDLER]).values();
  assert.equal(xcp!.cp, 0);
  assert.equal(xcp!.crossCp, -1);
  assert.deepEqual(owedPlace(seats, xcp!.cp, { ...crossing, cp: xcp!.crossCp })!.point, [40.5, 70, 8.5]);
  // The idler dead past a crossing respawns where the party is.
  const stand: [number, number, number] = [301.5, 65, 5.5];
  assert.equal(judgeIdler(stand, 0, reading({ deaths: 1, pos: [300.5, 65, 4.5] }), seats, "x", crossing), undefined);
  assert.match(
    judgeIdler(stand, 0, reading({ deaths: 1, pos: [40.5, 70, 8.5] }), seats, "x", crossing)!,
    /where the party is \(the crossing's landing after step 6\)/,
  );
  // A late member after a crossing arrives on its landing.
  assert.equal(judgeArrival(reading({ pos: [300.5, 65, 4.5] }), seats, crossing).ok, true);
  assert.equal(judgeArrival(reading({ pos: [40.5, 70, 8.5] }), seats, crossing).ok, false);
});

// spec-0150 §3: a play's step carries no `transport` and no grant. A crossing
// the play brings about is the completion of what it is for, which the engine
// runs at the boundary after the play: it lands on the landing of the step
// that passes on the same objective or trigger.
test("a crossing lands on the step's own transport, and a play's on the landing of what it is for", () => {
  const path = [
    { action: "perform", of: { verb: "reach", id: "obj/a" }, passes: [{ complete: "obj/a" }], transport: [1, 64, 1] },
    { action: "perform", of: { play: "play/spark", premise: "0", for: { objective: "obj/land-the-spark" } }, passes: [] },
    { action: "perform", of: { verb: "when", id: "obj/land-the-spark" }, passes: [{ complete: "obj/land-the-spark" }], transport: [15, 67, 2] },
    { action: "perform", of: { play: "play/bell", premise: "0", for: { trigger: "trigger/bell" } }, passes: [] },
    { action: "perform", of: { verb: "when", id: "trigger/bell" }, passes: [{ fired: "trigger/bell" }], transport: [30, 70, 4] },
    { action: "perform", of: { play: "play/still", premise: "0", for: { objective: "obj/still" } }, passes: [] },
    { action: "perform", of: { verb: "when", id: "obj/still" }, passes: [{ complete: "obj/still" }] },
    { action: "perform", of: { verb: "reach", id: "obj/b" }, passes: [{ complete: "obj/b" }] },
  ] as unknown as Step[];
  assert.deepEqual(crossingLandings(path), [
    [1, 64, 1],
    [15, 67, 2],
    [15, 67, 2],
    [30, 70, 4],
    [30, 70, 4],
    undefined,
    undefined,
    undefined,
  ]);
});

// ---------------------------------------------------------------------------
// spec-0150 §7: a play read on every member present, reported and never judged.

const playerTerm: GateTerm = { objective: "dw.c_blade", holder: "@s", min: 1, max: undefined, negate: false };
const partyTerm: GateTerm = { objective: "dw.c_raced", holder: "#party", min: 1, max: 1, negate: false };

/**
 * A scripted server for the members' reading: `holds(name, k)` is what term
 * `k` reads on that member, `count(name, item)` its stack count, and a name
 * in `away` has no body, so nothing run as it answers.
 */
function answer(
  commands: readonly string[],
  holds: (name: string, k: number) => boolean,
  count: (name: string, item: string) => number,
  away: readonly string[] = [],
): string[] {
  const out: string[] = [];
  const stored = new Map<string, number>();
  for (const c of commands) {
    const as = /^\/execute as @a\[name=([A-Za-z0-9_]+),limit=1\] (.*)$/.exec(c);
    if (as) {
      const [, name, rest] = as as unknown as [string, string, string];
      if (away.includes(name)) continue;
      const store = /^run execute store result storage \S+ (n\d+) int 1 run clear @s (\S+) 0$/.exec(rest);
      if (store) {
        stored.set(store[1]!, count(name, store[2]!));
        continue;
      }
      const term = /^(if|unless) score .* run tellraw \S+ (.*)$/.exec(rest);
      assert.ok(term, `an unexpected command run as a member: ${c}`);
      const text = (JSON.parse(term[2]!) as { text: string }).text;
      const m = /^\[dw:party-play \d+ \S+ (\d+) ([01])\]$/.exec(text)!;
      const k = Number(m[1]);
      const asked = m[2] === "1";
      if (holds(name, k) === asked) out.push(text);
      continue;
    }
    const speak = /^\/tellraw @s (.*)$/.exec(c);
    assert.ok(speak, `an unexpected command: ${c}`);
    const parts = JSON.parse(speak[1]!) as (string | { nbt: string })[];
    const key = (parts[1] as { nbt: string }).nbt;
    out.push(`${parts[0] as string}${stored.has(key) ? String(stored.get(key)) : ""}${parts[2] as string}`);
  }
  return out;
}

const playStep = {
  action: "perform",
  of: { play: "play/blade", premise: "0".repeat(64), for: { objective: "obj/blade" } },
  given: [],
  steps: [
    { do: "go", granted: false, stand: [1, 64, 1] },
    { do: "use-block", granted: false, yields: { item: "minecraft:emerald", count: 1, give: "minecraft:emerald 1" } },
    { do: "use-block", granted: false, yields: { item: "minecraft:emerald", count: 1, give: "minecraft:emerald 1" } },
  ],
  passes: [{ holds: [playerTerm, partyTerm], within: 20 }],
  tries: 1,
} as unknown as PerformStep;

test("a play's terms and yields are asked of each member as that member, and parsed back, an unanswered member unread", () => {
  assert.deepEqual(playTerms(playStep), [playerTerm, partyTerm]);
  assert.deepEqual(playYieldItems(playStep), ["minecraft:emerald"], "one item, counted once");
  const names = [IDLER, "party_away"];
  const cmds = memberPlayCommands(7, names, playTerms(playStep), playYieldItems(playStep), "walker");
  // Per member: each term and its negation, then the count stored and spoken.
  assert.equal(cmds.length, names.length * (2 * 2 + 2));
  assert.ok(cmds.includes(`/execute as @a[name=${IDLER},limit=1] if score @s dw.c_blade matches 1.. run tellraw @a[name=walker,limit=1] {"text":"[dw:party-play 7 ${IDLER} 0 1]"}`));
  assert.ok(cmds.includes(`/execute as @a[name=${IDLER},limit=1] unless score @s dw.c_blade matches 1.. run tellraw @a[name=walker,limit=1] {"text":"[dw:party-play 7 ${IDLER} 0 0]"}`));
  assert.ok(cmds.some((c) => c.startsWith(`/execute as @a[name=${IDLER},limit=1] run execute store result storage`) && c.endsWith("clear @s minecraft:emerald 0")));
  const lines = answer(
    cmds,
    (name, k) => (k === 1 ? true : name === "nobody"),
    () => 0,
    ["party_away"],
  );
  const rows = parseMemberPlay(7, lines, names, playTerms(playStep), playYieldItems(playStep));
  assert.deepEqual(rows[0], {
    name: IDLER,
    holds: [
      { term: "`dw.c_blade` for @s in 1..", reads: false },
      { term: "`dw.c_raced` for #party in 1", reads: true },
    ],
    yields: [{ item: "minecraft:emerald", count: 0 }],
  });
  assert.deepEqual(rows[1], {
    name: "party_away",
    holds: [
      { term: "`dw.c_blade` for @s in 1..", reads: null },
      { term: "`dw.c_raced` for #party in 1", reads: null },
    ],
    yields: [{ item: "minecraft:emerald", count: null }],
  });
  // A reading of another serial is never taken for this one.
  const other = parseMemberPlay(8, lines, names, playTerms(playStep), playYieldItems(playStep));
  assert.deepEqual(other[0]!.holds.map((h) => h.reads), [null, null]);
});

test("a member's count is parked clear of the performer's own serials", () => {
  const seen = new Set<number>();
  for (let s = 1; s < 50; s++) for (let m = 0; m < MEMBERS.length; m++) for (let j = 0; j < 3; j++) seen.add(memberCountSerial(s, m, j));
  assert.equal(seen.size, 49 * MEMBERS.length * 3, "no two readings share a key");
  assert.ok([...seen].every((n) => n > 100_000), "none in the performer's range");
});

/** A walker that hears nothing, and an `ask` that answers as `answer` does, every member read in play at the entry. */
function scripted(holds: (name: string, k: number) => boolean) {
  const walker = Object.assign(new EventEmitter(), { username: "walker" });
  const asked: string[][] = [];
  const ask = async (commands: readonly string[]) => {
    asked.push([...commands]);
    if (commands[0]?.startsWith("/tellraw @s [{\"text\":\"[dw:party ")) {
      const serial = /\[dw:party (\d+) /.exec(commands[0])![1];
      const lines = MEMBERS.map((n) => `[dw:party ${serial} ${n}|[0.5d,64.0d,0.5d]|2|0|0|0|-1|||]`);
      return { lines, answered: true };
    }
    if (commands[0]?.startsWith("/execute at @s run tp ")) return { lines: [], answered: true };
    return { lines: answer(commands, holds, () => 1), answered: true };
  };
  return { walker, ask, asked };
}

function partyRun(path: readonly Step[], present: readonly string[], holds: (name: string, k: number) => boolean) {
  const { walker, ask, asked } = scripted(holds);
  const log: string[] = [];
  const run = new PartyRun({
    connection: { host: "localhost", port: 0, version: "1.21.11", auth: "offline" },
    campaignId: "gallery",
    harnessTag: "dw_harness",
    schedule: { lateJoinAfter: 90, dropAfter: 90, rejoinAfter: 91, classCommand: undefined, boundaries: path.length },
    seats: [],
    steps: path,
    transports: crossingLandings(path),
    teleports: [{ name: "teleport_quay", seats: [[128.5, 64, 463.5], [127.5, 64, 463.5], [128.5, 64, 462.5]] }],
    ask,
    walker: walker as unknown as import("mineflayer").Bot,
    log: (l) => log.push(l),
  });
  // The members' connections, as `join` leaves them: the reading asks of those present.
  const members = (run as unknown as { members: Map<string, { bot: unknown }> }).members;
  for (const n of present) members.get(n)!.bot = {};
  return { run, asked, log };
}

const twoSteps = [
  { action: "perform", of: { verb: "reach", id: "obj/a" }, given: [], steps: [], passes: [{ complete: "obj/a" }], tries: 1 },
  playStep,
  { action: "perform", of: { verb: "when", id: "obj/blade" }, given: [], steps: [], passes: [{ complete: "obj/blade" }], tries: 1 },
] as unknown as Step[];

test("the party run reads a play on every member present after it, and no reading fails the run", async () => {
  // Every term false on every member, and no count: reported, not judged.
  const { run, log } = partyRun(twoSteps, [IDLER, "party_away"], () => false);
  for (let i = 0; i < twoSteps.length; i++) await run.boundary(i);
  const result = await run.finish(false);
  const rows = result.plays.get(1)!;
  assert.equal(result.plays.size, 1, "the one play, and no verb");
  assert.deepEqual(rows.map((r) => r.name), [IDLER, "party_away"], "the members present, and not the one who has not joined");
  assert.deepEqual(rows[0]!.holds.map((h) => h.reads), [false, false]);
  assert.deepEqual(rows[0]!.yields, [{ item: "minecraft:emerald", count: 1 }]);
  assert.ok(!result.failures.some((f) => f.includes("play/blade")), `no member's reading fails: ${result.failures.join("; ")}`);
  assert.match(result.line, /1 play\(s\) of 1 on the path read on 2 member reading\(s\), reported/);
  assert.ok(log.some((l) => l.includes("play/blade after step 1, read on 2 member(s) present")));
  // The report's row carries them.
  const sections = performanceSections(
    twoSteps,
    [{ index: 1, of: playStep.of, steps: [], verdict: "performed", outcome: { held: true, yields: [] }, makings: 1 }],
    result.plays,
  );
  assert.deepEqual(sections.plays.rows[0]!["members"], rows);
  assert.equal(performanceSections(twoSteps, [{ index: 1, of: playStep.of, steps: [], verdict: "performed", outcome: { held: true, yields: [] }, makings: 1 }]).plays.rows[0]!["members"], undefined, "a run walked alone carries no members");
});

test("an idler that died stands where it came back to, whatever checkpoint is armed later", async () => {
  const path = twoSteps.map((st) => ({ ...st, of: { verb: "reach", id: "obj/a" } })) as unknown as Step[];
  const { run } = partyRun(path, [], () => true);
  (run as unknown as { o: { seats: Seat[] } }).o.seats = seats;
  // Stands on the entry; is killed and comes back on the entry; the bell fire,
  // forty blocks off, is armed after that.
  const said = [
    reading({ cp: -1, deaths: 0, pos: [3.5, 64, 0.5] }),
    reading({ cp: -1, deaths: 1, pos: [0.5, 64, 0.5] }),
    reading({ cp: 0, deaths: 1, pos: [0.5, 64, 0.5] }),
  ];
  (run as unknown as { readUntil: () => Promise<MemberReading> }).readUntil = async () => said.shift()!;
  for (let i = 0; i < path.length; i++) await run.boundary(i);
  assert.deepEqual((run as unknown as { failures: string[] }).failures, []);
});

test("an idler a teleport of the party carried stands on the landing the path states, and one moved elsewhere fails", async () => {
  // The bot sits down (0); a scene ties the party to the table on a `when` step (1), which can run
  // before the walk comes to it; then a step that moves nobody (2).
  const verb = (v: string, id: string, transport?: [number, number, number]) =>
    ({ action: "perform", of: { verb: v, id }, given: [], steps: [], passes: [{ complete: id }], tries: 1, ...(transport ? { transport } : {}) }) as unknown as Step;
  const path = [verb("reach", "obj/start"), verb("reach", "obj/sit"), verb("when", "obj/wake", [118, 84, 240]), verb("reach", "obj/on")];
  const home: [number, number, number] = [122.5, 64, 468.5];
  const tied: [number, number, number] = [117.5, 83.5, 240.5];
  const walk = async (said: MemberReading[], steps: Step[] = path): Promise<{ failures: string[]; log: string[] }> => {
    const { run, log } = partyRun(steps, [], () => true);
    (run as unknown as { readUntil: () => Promise<MemberReading> }).readUntil = async () => said.shift()!;
    for (let i = 0; i < steps.length; i++) await run.boundary(i);
    return { failures: (run as unknown as { failures: string[] }).failures, log };
  };
  const at = (pos: [number, number, number]) => reading({ pos });
  // Read already moved at the boundary before the step that states it, and at the step itself.
  const early = await walk([at(home), at(tied), at(tied), at(tied)]);
  assert.deepEqual(early.failures, []);
  assert.ok(early.log.some((l) => /carried by the party's teleport of step 2, read after step 1/.test(l)), early.log.join("\n"));
  assert.deepEqual((await walk([at(home), at(home), at(tied), at(tied)])).failures, []);
  // Moved off that landing, moved when no landing is owed yet, and moved again after it: each fails.
  assert.equal((await walk([at(home), at([150.5, 84, 240.5]), at(tied), at(tied)])).failures.length, 1);
  assert.match((await walk([at(home), at(home), at(home), at(tied)])).failures[0]!, /after step 3: the idler was moved/);
  assert.match((await walk([at(home), at(tied), at(tied), at(home)])).failures[0]!, /after step 3: the idler was moved/);
  // A step the bot acts for stands between: its landing is not owed before it.
  const acted = [path[0]!, path[1]!, path[3]!, path[2]!];
  assert.match((await walk([at(home), at(tied), at(tied), at(tied)], acted)).failures[0]!, /after step 1: the idler was moved/);
});

test("a move of the whole party the path states no landing for passes only when everybody made it", async () => {
  const boat: [number, number, number] = [118.5, 63, 489.5];
  const quay: [number, number, number] = [127.5, 64, 463.5];
  const walk = async (walkerTo: [number, number, number] | undefined, away: [number, number, number], present: string[] = [IDLER, "party_away"]) => {
    const { run, log } = partyRun(twoSteps, present, () => true);
    const o = run as unknown as {
      o: { walker: EventEmitter & { entity?: unknown } };
      read: () => Promise<Map<string, MemberReading>>;
      readUntil: () => Promise<MemberReading>;
    };
    const said = [reading({ pos: boat }), ...Array.from({ length: 9 }, () => reading({ pos: quay }))];
    o.readUntil = async () => said.shift()!;
    o.read = async () => new Map(MEMBERS.map((n) => [n, reading({ pos: n === IDLER ? quay : away })]));
    await run.boundary(0);
    if (walkerTo !== undefined) {
      o.o.walker.entity = { position: { x: walkerTo[0], y: walkerTo[1], z: walkerTo[2] } };
      o.o.walker.emit("forcedMove");
    }
    await run.boundary(1);
    await run.boundary(2);
    return { result: await run.finish(false), log, failures: (run as unknown as { failures: string[] }).failures };
  };
  const all = await walk([128.5, 64, 463.5], [128.5, 64, 462.5]);
  assert.deepEqual(all.failures, []);
  assert.match(all.result.line, /; 1 move\(s\) of the whole party the path states no landing for; /);
  assert.deepEqual(all.result.movedTogether, [{ after: 1, teleport: "teleport_quay" }]);
  // A place the pack puts nobody: everybody moved there together is still red.
  const nowhere = movedTogether(reading({ pos: boat }), [], [boat], [{ name: "teleport_quay", seats: [quay] }]);
  assert.equal(nowhere, undefined);
  // The walker was not moved; the walker was put somewhere else; another member was left behind.
  for (const [w, a] of [[undefined, quay], [boat, quay], [quay, boat]] as const) {
    const r = await walk(w as [number, number, number] | undefined, a as [number, number, number]);
    assert.match(r.failures[0]!, /after step 1: the idler was moved/);
    assert.match(r.result.line, /; 0 move\(s\) of the whole party/);
  }
});

test("a play read on no member present is the party's reading binding nothing", async () => {
  const { run } = partyRun(twoSteps, [], () => true);
  for (let i = 0; i < twoSteps.length; i++) await run.boundary(i);
  const result = await run.finish(true);
  assert.ok(result.failures.includes("play/blade (step 1) was read on no member present"), result.failures.join("; "));
  // With a member present the same path binds.
  const bound = partyRun(twoSteps, [IDLER], () => true);
  for (let i = 0; i < twoSteps.length; i++) await bound.run.boundary(i);
  const ok = await bound.run.finish(true);
  assert.ok(!ok.failures.some((f) => f.includes("read on no member")), ok.failures.join("; "));
});

test("the members present are brought to the walker by name and read back there; one who left is not", async () => {
  const { run, asked } = partyRun(twoSteps, [IDLER, "party_away"], () => true);
  const o = (run as unknown as { o: { walker: { entity?: unknown }; ask: unknown } }).o;
  o.walker.entity = { position: { x: 0.5, y: 64, z: 0.5 } };
  assert.deepEqual(await run.bring("play/blade"), [IDLER, "party_away"]);
  assert.ok(
    asked.some((c) => c.length === 2 && c[0] === `/execute at @s run tp ${IDLER} ~ ~ ~` && c[1] === "/execute at @s run tp party_away ~ ~ ~"),
    JSON.stringify(asked),
  );
  assert.deepEqual((run as unknown as { stand: unknown }).stand, [0.5, 64, 0.5], "the idler stands where it was brought");
  const result = await run.finish(false);
  assert.deepEqual(result.needsEverybody, [{ play: "play/blade", brought: [IDLER, "party_away"] }]);
  assert.match(result.line, /needs everybody: 1 of 1 \(play\/blade\);/);
  // Nobody brought is said as well.
  assert.match((await partyRun(twoSteps, [IDLER], () => true).run.finish(false)).line, /needs everybody: 0 of 1;/);
  // A member the server does not hold beside the walker is an error, never a pass.
  const off = partyRun(twoSteps, [IDLER], () => true).run;
  (off as unknown as { o: { walker: { entity?: unknown } } }).o.walker.entity = { position: { x: 90.5, y: 64, z: 0.5 } };
  (off as unknown as { readUntil: () => Promise<MemberReading> }).readUntil = async () => reading({ pos: [0.5, 64, 0.5] });
  await assert.rejects(() => off.bring("play/blade"), /not in play beside the walker/);
});

test("a member waiting to respawn is brought once back in play", { timeout: 20_000 }, async () => {
  const { run } = partyRun(twoSteps, [IDLER], () => true);
  const o = run as unknown as { o: { walker: { entity?: unknown }; ask: (c: readonly string[]) => Promise<unknown> }; read: () => Promise<Map<string, MemberReading>> };
  o.o.walker.entity = { position: { x: 0.5, y: 64, z: 0.5 } };
  // The wait ends on the checkpoint, whatever was done to the body before; only a put-down after it holds.
  let asked = 0;
  let pos: [number, number, number] = [0.5, 64, 0.5];
  const waits = () => asked <= 3;
  o.read = async () => {
    asked += 1;
    if (asked === 4) pos = [9.5, 64, 9.5];
    return new Map(MEMBERS.map((n) => [n, waits() ? reading({ pos, mode: 3, observing: true }) : reading({ pos })]));
  };
  o.o.ask = async () => {
    pos = [0.5, 64, 0.5];
    return { answered: true, lines: [] };
  };
  assert.deepEqual(await run.bring("play/blade"), [IDLER]);
});

test("the pack's teleports of the party are read by the seats they put bodies on", () => {
  const source = [
    "scoreboard players reset @a dw.tpp",
    "tp @a[tag=!dw_cutscene,scores={dw.tpp=1}] 128.5 64.0 463.5",
    "tp @a[tag=!dw_cutscene,scores={dw.tpp=2..}] -127.5 64.0 463.5 90 0",
    "tp @s 1 2 3",
    "# tp @a[tag=!dw_cutscene,scores={dw.tpp=1}] 9 9 9",
  ].join("\n");
  assert.deepEqual(partySeats(source), [[128.5, 64, 463.5], [-127.5, 64, 463.5]]);
});
