// spec-0150 §3.1, §4, §6: a `perform` step under the bot, and what the run
// report states of every one.
//
// `runPerform` drives one `perform` step through a host: it asks a play's
// `given` terms, makes each input with the one performer (the host's `make`,
// which is `executor/perform.ts`'s `perform`), makes a shot's `look` and
// `use-item` again up to `tries` makings, and awaits every oracle of `passes`.
// It decides nothing about what an input is for: it compares what the host reads
// of the server with what the step states. `performanceSections` turns the
// records into the run report's `inputs`, `verbs` and `plays`, every count
// computed from the path's own steps.

import type { GateTerm } from "./death-loop.ts";
import { BotDeathError } from "./death.ts";
import type { Oracle, PerformOf, PerformStep, Step } from "./critical-path.ts";
import type { MemberPlayReading } from "./party.ts";
import { allHold, awaitTerms } from "./terms.ts";
import { INPUT_KINDS, JUDGES, stepSays, type Ending, type FindingClass, type Input, type StepResult } from "./input.ts";

/** One input of a performed step, as the run report states it. */
export interface StepRow {
  readonly do: Input["do"];
  readonly ends: Ending;
  readonly reading?: string;
  readonly by?: "inventory";
}

/** A finding of a failed perform step (§6.1). */
export interface PerformFinding {
  readonly class: FindingClass;
  readonly judges: string;
  /** The index of the input it names, when it names one. */
  readonly step?: number;
  readonly says: string;
}

/** What one `perform` step came to. */
export interface PerformRecord {
  /** The step's index in the path. */
  readonly index: number;
  readonly of: PerformOf;
  readonly steps: readonly StepRow[];
  readonly verdict: "performed" | "failed";
  readonly outcome: {
    readonly held: boolean;
    readonly firstTrueTick?: number;
    readonly within?: number;
    readonly yields: readonly { readonly item: string; readonly count: number; readonly reading: string }[];
  };
  readonly finding?: PerformFinding;
  /** The members brought to the walker because the play's condition did not come true for it alone. */
  readonly brought?: readonly string[];
  /** How many game ticks a play waited for what steps in front of it had started to run out. */
  readonly waited?: number;
  /** How many times the shot's `look` and `use-item` were made (1 but for a shot). */
  readonly makings: number;
}

/** What `runPerform` reads of the server and the run, and the input it makes. */
export interface PerformHost {
  /** Make one input with the performer. */
  make(input: Input, j: number): Promise<StepResult>;
  askTerm(term: GateTerm): Promise<boolean | undefined>;
  /** How many of a trigger's markers have arrived this run. */
  arrivals(trigger: string): number;
  /** The step index an objective's completion marker arrived during, if it has. */
  completedAt(objective: string): number | undefined;
  /** The step index an objective's expiry marker arrived during, if it has. */
  expiredAt(objective: string): number | undefined;
  /** Poll `pred` until it holds or `ms` pass; whether it held. */
  waitFor(pred: () => boolean, ms: number): Promise<boolean>;
  /** The server's game time, read now. */
  gameTick(): Promise<number>;
  /** The game tick step `index` ended at and its name, where a later play's `runsOut` names it. */
  endedAt?(index: number): { readonly tick: number; readonly label: string } | undefined;
  /** What the step owes at its stance (its census), once. */
  atStance(): Promise<void>;
  /**
   * Fight what the step's condition asks to fall until `met` holds
   * (`fights.ts`): `undefined` then, else why the wait was given up.
   */
  fight(step: PerformStep, met: () => boolean): Promise<string | undefined>;
  /** What the step owes after its last input (a census of riders). */
  afterInputs(): Promise<void>;
  /**
   * Bring every member present to the walker's place (a party run): the names
   * brought. Absent on a run walked alone. Asked once, for a play whose
   * condition the walker alone did not meet, and for nothing else.
   */
  bringParty?(play: string): Promise<readonly string[]>;
  /**
   * The marker count a play in front of this step took of the trigger it is
   * for (§4.2), handed to the step that waits on that trigger and forgotten.
   */
  owed: Map<string, number>;
  readonly timing: {
    /** How long a `complete` or `fired` oracle may take, in ms. */
    readonly oracleMs: number;
    /** How long a loosed shot's oracle is given before the next making, in ms. */
    readonly flightMs: number;
    /** How long an `expired` oracle may take for its `within`, in ms. */
    expireMs(within: number): number;
    /** Milliseconds, monotonic; the wall clock where absent. */
    now?(): number;
  };
  log(line: string): void;
}

/** A perform step as its log and its failures name it. */
/** A play passed over: what it is for had come about before it was made. */
export interface OvertakenPlay {
  readonly play: string;
  readonly step: number;
  /** The objective or the trigger it is for. */
  readonly wanted: string;
  /** The step of this run during which that came about. */
  readonly at: number;
}

/** The run's one line on such plays (pure), zero included. */
export function overtakenLine(plays: readonly OvertakenPlay[]): string {
  return `overtaken plays: ${plays.length} passed over, what each is for having come about before it was made`;
}

/** One finding per play passed over (pure). */
export function overtakenFindings(plays: readonly OvertakenPlay[]): string[] {
  return plays.map(
    (p) => `${p.play} (step ${p.step}) was not performed: ${p.wanted}, which it is for, had come about during step ${p.at}; this run proves none of its inputs`,
  );
}

export function performLabel(step: PerformStep): string {
  return "play" in step.of ? step.of.play : `${step.of.verb} ${step.of.id}`;
}

/** How many game ticks past `within` a `holds` reading may be taken and still fail only then (§3.1). */
export const HOLDS_SLACK_TICKS = 20;

/** The kinds a census is not performed in front of (§3.1). */
const BEFORE_CENSUS: readonly Input["do"][] = ["go", "look", "hold", "sneak"];

/** The index of the input a step's census is performed in front of, or the length when none. */
export function censusPoint(steps: readonly Input[]): number {
  const k = steps.findIndex((s) => !BEFORE_CENSUS.includes(s.do));
  return k < 0 ? steps.length : k;
}

class Failed extends Error {
  readonly finding: PerformFinding;
  constructor(finding: PerformFinding) {
    super(finding.says);
    this.finding = finding;
  }
}

const finding = (cls: FindingClass, says: string, step?: number): PerformFinding => ({
  class: cls,
  judges: JUDGES[cls],
  ...(step === undefined ? {} : { step }),
  says,
});

/**
 * **Run one `perform` step** (§4): await every `given` term, take the marker
 * counts its oracles start from, make each input, and await `passes`. A failed
 * input ends the step there and the inputs after it are recorded as not made;
 * nothing is skipped, retried or replaced by a command, but a shot's `look`
 * and `use-item`, made again up to `tries` makings while its oracle has not
 * passed. A verb's failure is the compiler's output whatever its class (§6.1).
 */
export async function runPerform(host: PerformHost, step: PerformStep, index: number): Promise<PerformRecord> {
  const isPlay = "play" in step.of;
  const rows: StepRow[] = step.steps.map((s) => ({ do: s.do, ends: "not-made" as const }));
  const yields: { item: string; count: number; reading: string }[] = [];
  let makings = 0;
  let waited = 0;
  const base = new Map<string, number>();
  const record = (verdict: "performed" | "failed", outcome: PerformRecord["outcome"], f?: PerformFinding): PerformRecord => ({
    index,
    of: step.of,
    steps: rows,
    verdict,
    outcome,
    ...(f === undefined ? {} : { finding: isPlay ? f : { ...f, judges: f.class === "refused" ? JUDGES.refused : JUDGES.given } }),
    makings,
    ...(waited > 0 ? { waited } : {}),
  });
  const within = step.passes.find((o): o is Extract<Oracle, { within: number }> => "within" in o)?.within;
  const noOutcome = { held: false, ...(within === undefined ? {} : { within }), yields };
  // The counts the oracles start from; a play's, handed to the step it is for.
  const count = (): void => {
    if (isPlay && "trigger" in (step.of as { for: object }).for) {
      const t = (step.of as { for: { trigger: string } }).for.trigger;
      if (!host.owed.has(t)) host.owed.set(t, host.arrivals(t));
    }
    for (const o of step.passes) {
      if ("fired" in o) {
        // A once `when` trigger that fired earlier in this run never fires
        // again: any marker of it this run heard is the one the step waits for.
        base.set(o.fired, o.once ? 0 : (host.owed.get(o.fired) ?? host.arrivals(o.fired)));
        host.owed.delete(o.fired);
      }
    }
  };
  try {
    // A verb's oracles count from the step's own start: a trigger that waits
    // on nothing but its `given` fires as the last of it comes, during the
    // wait. A play is performed in the state its `given` states, and counts
    // from there.
    if (!isPlay) count();
    // 0. a play is made in the state its trial made it in: what the steps in
    // front of it started has run out.
    waited = await runOut(host, step);
    // 1. the `given` terms: the build proved each holds here, once what the
    // steps before it started has run out. A scene may still be playing when
    // its step is done, so they are asked until all hold in one reading.
    const reads = await givenReads(host, step);
    for (const [k, t] of step.given.entries()) {
      const read = reads.answers[k];
      if (read !== true) {
        throw new Failed(
          finding(
            "given",
            `the story is not in the state the build proved in front of this step: given ${k} ` +
              `(\`${t.objective}\` of ${t.holder} in ${t.min ?? "…"}..${t.max ?? "…"}${t.negate ? ", negated" : ""}) ` +
              (read === undefined ? "was never answered" : "does not hold") +
              ` after ${reads.ticks} game tick(s) of waiting`,
          ),
        );
      }
    }
    // 2. a play's counts.
    if (isPlay) count();
    // 3. each input.
    const at = censusPoint(step.steps);
    const makeOne = async (j: number): Promise<void> => {
      const input = step.steps[j]!;
      const r = await host.make(input, j);
      rows[j] = { do: r.do, ends: r.ends, ...(r.reading === undefined ? {} : { reading: r.reading }), ...(r.by === undefined ? {} : { by: r.by }) };
      if (input.yields !== undefined && r.ends !== "failed") {
        yields.push({ item: input.yields.item, count: input.yields.count, reading: r.reading ?? "" });
      }
      if (r.ends === "failed") {
        const f = r.finding ?? { class: "refused" as const, says: "the input failed with no reading" };
        throw new Failed(finding(f.class, `${stepSays(j, input)}: ${f.says}`, j));
      }
    };
    for (let j = 0; j < step.steps.length; j++) {
      if (j === at) await host.atStance();
      await makeOne(j);
    }
    if (at === step.steps.length) await host.atStance();
    makings = step.steps.length > 0 ? 1 : 0;
    try {
      await host.afterInputs();
    } catch (e) {
      if (e instanceof BotDeathError) throw e;
      throw new Failed(finding("input", e instanceof Error ? e.message : String(e)));
    }
    // A shot: the look and the held use made again while the oracle has not passed.
    if (step.tries > 1) {
      const n = step.steps.length;
      while (makings < step.tries && !(await host.waitFor(() => oraclesHeldNow(host, step.passes, base, index), host.timing.flightMs))) {
        host.log(`[perform] ${performLabel(step)}: making ${makings} did not pass; the look and the held use again`);
        await makeOne(n - 2);
        await makeOne(n - 1);
        makings += 1;
      }
    }
    // The waves its condition asks to fall, struck while it waits.
    if (step.fights !== undefined) {
      const why = await host.fight(step, () => oraclesHeldNow(host, step.passes, base, index));
      if (why !== undefined) throw new Failed(finding("outcome", `the bodies ${performLabel(step)} waits for did not settle it: ${why}`));
    }
    // 4. passes.
    let brought: readonly string[] = [];
    let outcome: PerformRecord["outcome"];
    try {
      outcome = await awaitOracles(host, step, base, index, rows, yields);
    } catch (e) {
      // A play's condition may ask for everybody. The walker had its whole
      // time alone; the members come once, and the content counts again.
      if (!(e instanceof Failed) || !("play" in step.of) || host.bringParty === undefined) throw e;
      try {
        brought = await host.bringParty(step.of.play);
      } catch (why) {
        throw new Failed({ ...e.finding, says: `${e.finding.says}; and the party could not be brought to the walker: ${why instanceof Error ? why.message : String(why)}` });
      }
      if (brought.length === 0) throw e;
      try {
        outcome = await awaitOracles(host, step, base, index, rows, yields);
      } catch (again) {
        if (!(again instanceof Failed)) throw again;
        throw new Failed({ ...again.finding, says: `${again.finding.says}, with ${brought.join(", ")} brought to the walker's place` });
      }
    }
    return { ...record("performed", outcome), ...(brought.length === 0 ? {} : { brought }) };
  } catch (e) {
    if (e instanceof Failed) return record("failed", noOutcome, e.finding);
    throw e;
  }
}

/** How long (ms) the server's clock may stand still under a wait before the wait is given up. */
export const CLOCK_STILL_MS = 60_000;

/**
 * Wait out what is left of every timeline the steps in front of a play started
 * (`runsOut`), each wait named by the step that started it; the game ticks
 * waited in all. Each wait ends at the tick the path states, whatever still
 * runs then: what outlasts it is found by the play's own readings.
 */
async function runOut(host: PerformHost, step: PerformStep): Promise<number> {
  let waited = 0;
  for (const r of step.runsOut ?? []) {
    const ended = host.endedAt?.(r.step);
    if (ended === undefined) {
      throw new Failed(finding("given", `the path waits for what step ${r.step} started, and the tick it ended at was never read`));
    }
    const until = ended.tick + r.ticks;
    let tick = await host.gameTick();
    if (tick >= until) continue;
    const left = until - tick;
    host.log(
      `[perform] ${performLabel(step)}: waits ${left} game tick(s) for what step ${r.step} (${ended.label}) started; ` +
        `the build has it run out ${r.ticks} tick(s) after that step`,
    );
    let moved = host.timing.now?.() ?? Date.now();
    while (tick < until) {
      await host.waitFor(() => false, Math.min(1000, (until - tick) * 50));
      const read = await host.gameTick();
      const now = host.timing.now?.() ?? Date.now();
      if (read !== tick) moved = now;
      else if (now - moved > CLOCK_STILL_MS) {
        throw new Failed(
          finding("given", `the server's clock stood at tick ${tick} for ${CLOCK_STILL_MS / 1000} s while waiting for what step ${r.step} (${ended.label}) started`),
        );
      }
      tick = read;
    }
    waited += left;
  }
  return waited;
}

/** The step's `given` terms asked together until every one holds ({@link awaitTerms}); the last reading. */
async function givenReads(host: PerformHost, step: PerformStep): Promise<{ answers: (boolean | undefined)[]; ticks: number }> {
  if (step.given.length === 0) return { answers: [], ticks: 0 };
  const pause = async (ms: number): Promise<void> => void (await host.waitFor(() => false, ms));
  const read = await awaitTerms({ askTerm: (t) => host.askTerm(t), gameTick: () => host.gameTick(), pause }, step.given);
  if (read.ticks > 0 && allHold(read.answers)) {
    host.log(`[perform] ${performLabel(step)}: its \`given\` holds after ${read.ticks} game tick(s) of waiting`);
  }
  return read;
}

/** Whether every marker oracle has passed now (a `holds` oracle is read by {@link awaitOracles}). */
function oraclesHeldNow(host: PerformHost, passes: readonly Oracle[], base: ReadonlyMap<string, number>, index: number): boolean {
  void index;
  return passes.every((o) => {
    if ("complete" in o) return host.completedAt(o.complete) !== undefined;
    if ("fired" in o) return host.arrivals(o.fired) > (base.get(o.fired) ?? 0);
    if ("expired" in o) return host.expiredAt(o.expired) !== undefined;
    return true;
  });
}

/** Await every oracle of the step; a failed one throws its finding. */
async function awaitOracles(
  host: PerformHost,
  step: PerformStep,
  base: ReadonlyMap<string, number>,
  index: number,
  rows: readonly StepRow[],
  yields: PerformRecord["outcome"]["yields"],
): Promise<PerformRecord["outcome"]> {
  const isPlay = "play" in step.of;
  const madeWords = (): string => {
    const loose = rows.map((r, j) => [r, j] as const).filter(([r]) => r.ends === "received" || r.ends === "sent");
    return loose.length === 0 ? "" : `; inputs only ${loose.map(([r, j]) => `steps/${j} ${r.do} ${r.ends}`).join(", ")}`;
  };
  // An outcome is judged after the last input (§4), so its finding names that
  // step: the one the condition was awaited after (spec-0150 §9).
  const outcome = (cls: "outcome", says: string): never => {
    const never = step.unmet === undefined ? "" : ` — and the build found that waiting never meets it: ${step.unmet}`;
    throw new Failed(finding(cls, `every input was made${madeWords()}, and ${says}${never}`, rows.length === 0 ? undefined : rows.length - 1));
  };
  void index;
  let firstTrueTick: number | undefined;
  let within: number | undefined;
  for (const o of step.passes) {
    if ("complete" in o) {
      if (!(await host.waitFor(() => host.completedAt(o.complete) !== undefined, host.timing.oracleMs))) {
        outcome("outcome", `${o.complete} did not complete within ${host.timing.oracleMs}ms`);
      }
    } else if ("fired" in o) {
      const from = base.get(o.fired) ?? 0;
      if (!(await host.waitFor(() => host.arrivals(o.fired) > from, host.timing.oracleMs))) {
        outcome("outcome", `no marker of ${o.fired} arrived within ${host.timing.oracleMs}ms (${from} before the step)`);
      }
    } else if ("expired" in o) {
      within = o.within;
      const ms = host.timing.expireMs(o.within);
      await host.waitFor(() => host.expiredAt(o.expired) !== undefined || host.completedAt(o.expired) !== undefined, ms);
      const done = host.completedAt(o.expired);
      const lapsed = host.expiredAt(o.expired);
      if (done !== undefined && (lapsed === undefined || done <= lapsed)) {
        outcome("outcome", `${o.expired} completed — the step was to let it lapse`);
      }
      if (lapsed === undefined) outcome("outcome", `${o.expired} did not lapse within ${o.within} tick(s) and the grace`);
    } else {
      within = o.within;
      const t0 = await host.gameTick();
      for (;;) {
        const reads = await Promise.all(o.holds.map((t) => host.askTerm(t)));
        const now = await host.gameTick();
        if (reads.every((r) => r === true)) {
          firstTrueTick = now - t0;
          break;
        }
        if (now - t0 > o.within + HOLDS_SLACK_TICKS) {
          const off = o.holds.filter((_, k) => reads[k] !== true).map((t) => `\`${t.objective}\` of ${t.holder}`);
          outcome("outcome", `the condition did not come true: ${off.join(", ")} still false ${now - t0} tick(s) after the last input`);
        }
        await host.waitFor(() => false, 50);
      }
    }
  }
  void isPlay;
  return {
    held: true,
    ...(firstTrueTick === undefined ? {} : { firstTrueTick }),
    ...(within === undefined ? {} : { within }),
    yields,
  };
}

// ---------------------------------------------------------------------------
// The report (§6)

/** The run report's `inputs`, `verbs` and `plays` records, and the binding line. */
export interface PerformanceSections {
  readonly inputs: {
    steps: number;
    by_kind: Record<string, number>;
    performed: number;
    received: number;
    sent: number;
    granted: number;
    failed: number;
    not_made: number;
  };
  readonly verbs: { performed: number; failed: number; on_path: number; by_verb: Record<string, number> };
  readonly plays: {
    on_path: number;
    performed: number;
    failed: number;
    rows: Record<string, unknown>[];
  };
  readonly line: string;
}

/**
 * Every count computed from the path's own steps (§6): the inputs and the
 * verbs and plays on the path, and what the records say of those reached. An
 * input of a step the run never reached is counted not made. On a party run,
 * `members` holds, by the play's step index, what every member present read
 * after it (§7); a play's row carries it, reported and never judged.
 */
export function performanceSections(
  steps: readonly Step[],
  records: readonly PerformRecord[],
  members?: ReadonlyMap<number, readonly MemberPlayReading[]>,
): PerformanceSections {
  const performs = steps.flatMap((s, i) => (s.action === "perform" ? [{ s, i }] : []));
  const byIndex = new Map(records.map((r) => [r.index, r]));
  const byKind: Record<string, number> = Object.fromEntries(INPUT_KINDS.map((k) => [k, 0]));
  const ends = { performed: 0, received: 0, sent: 0, granted: 0, failed: 0, not_made: 0 };
  let inputs = 0;
  const byVerb: Record<string, number> = {};
  let verbsOn = 0;
  let verbsDone = 0;
  let verbsFailed = 0;
  let playsOn = 0;
  for (const { s, i } of performs) {
    const r = byIndex.get(i);
    s.steps.forEach((input, j) => {
      inputs += 1;
      byKind[input.do] = (byKind[input.do] ?? 0) + 1;
      const e = r?.steps[j]?.ends ?? "not-made";
      ends[e === "not-made" ? "not_made" : e] += 1;
    });
    if ("verb" in s.of) {
      verbsOn += 1;
      byVerb[s.of.verb] = (byVerb[s.of.verb] ?? 0) + 1;
      if (r?.verdict === "performed") verbsDone += 1;
      if (r?.verdict === "failed") verbsFailed += 1;
    } else {
      playsOn += 1;
    }
  }
  const playRecords = records.filter((r) => "play" in r.of);
  const rows = playRecords.map((r) => {
    const of = r.of as Extract<PerformOf, { play: string }>;
    return {
      play: of.play,
      premise: of.premise,
      for: of.for,
      verdict: r.verdict,
      ...(r.waited === undefined ? {} : { waited_ticks: r.waited }),
      steps: r.steps.map((s) => ({ do: s.do, ends: s.ends, ...(s.reading === undefined ? {} : { reading: s.reading }), ...(s.by === undefined ? {} : { by: s.by }) })),
      outcome: {
        held: r.outcome.held,
        ...(r.outcome.firstTrueTick === undefined ? {} : { first_true_tick: r.outcome.firstTrueTick }),
        ...(r.outcome.within === undefined ? {} : { within: r.outcome.within }),
        yields: r.outcome.yields,
      },
      ...(r.brought === undefined ? {} : { needs_everybody: r.brought }),
      ...(r.finding === undefined ? {} : { finding: r.finding }),
      ...(members?.has(r.index) ? { members: members.get(r.index) } : {}),
    };
  });
  const playsDone = playRecords.filter((r) => r.verdict === "performed").length;
  const playsFailed = playRecords.length - playsDone;
  const waitedFor = playRecords.filter((r) => (r.waited ?? 0) > 0);
  const line =
    `input binding: ${inputs} input(s) of ${performs.length} perform step(s) — ${ends.performed} performed, ` +
    `${ends.received} received, ${ends.sent} sent, ${ends.granted} granted, ${ends.failed} failed, ` +
    `${ends.not_made} not made; plays: ${playsDone} performed of ${playsOn} on the path; ` +
    `verbs: ${verbsDone} performed of ${verbsOn}; ` +
    `${waitedFor.reduce((n, r) => n + (r.waited ?? 0), 0)} game tick(s) waited in front of ${waitedFor.length} play(s) for what the steps before them started`;
  return {
    inputs: { steps: inputs, by_kind: byKind, ...ends },
    verbs: { performed: verbsDone, failed: verbsFailed, on_path: verbsOn, by_verb: byVerb },
    plays: { on_path: playsOn, performed: playsDone, failed: playsFailed, rows },
    line,
  };
}
