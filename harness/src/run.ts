// Harness entrypoint: `node src/run.ts <critical-path.json>`.
// Loads and validates the compiler's critical-path contract (spec-0002), connects
// a mineflayer bot to the server (connection details from the environment — see
// executor/connection.ts), executes the critical path under a hard wall-clock budget, and
// exits 0 on success / 1 on any failure (parse error, ordering violation, a failed
// step, or timeout). No campaign knowledge lives here (spec-0003): everything
// comes from critical-path.json.

import { floodedLegFindings, floodedLegLine } from "./flooded-leg.ts";
import { loadPulsePlanForCriticalPath, pulseBindingLine } from "./pulse.ts";
import { loadContainerLedgerForCriticalPath } from "./containers.ts";
import { cueBinding, cueBindingLine, loadCueLedgerForCriticalPath } from "./cues.ts";
import {
  journalBinding,
  journalBindingLine,
  journalFailures,
  loadJournalLedgerForCriticalPath,
  loadRecordsLedgerForCriticalPath,
  recordsBinding,
  recordsBindingLine,
  recordsFailures,
  worldOfPath,
  walkedPathFile,
} from "./journal.ts";
import {
  ShotSubjectObserver,
  loadShotSubjectPlanForCriticalPath,
  shotSubjectBindingLine,
  shotSubjectFailures,
} from "./shot-subjects.ts";
import { readFile } from "node:fs/promises";
import nodePath from "node:path";
import { parseCriticalPathJson, stepObjective, stepTrigger } from "./critical-path.ts";
import { overtakenFindings, overtakenLine, performanceSections } from "./performance.ts";
import { completionDue, runSequence, StepExecutionError } from "./sequencer.ts";
import { MEMBERS, crossingLandings, partyFromEnv, scheduleParty } from "./party.ts";
import { PartyRun, readPartyTeleports, type PartyResult } from "./party-live.ts";
import { botConfigFromEnv, MineflayerExecutor } from "./executor.ts";
import { BotDeathError } from "./death.ts";
import { classifyNamedEntityDeaths } from "./teardown.ts";
import {
  branchWaypointsFileFor,
  legBindingFailures,
  legBindingLine,
  loadWaypointsForBranchPath,
  loadWaypointsForCriticalPath,
  type Waypoints,
} from "./waypoints.ts";
import {
  dieRetryBinding,
  dieRetryStageFailures,
  dieRetryFidelityGaps,
  loadCombatPlanForCriticalPath,
  fieldedEncounters,
} from "./combat.ts";
import {
  deathLoopBinding,
  deathLoopStage,
  deathLoopCoverage,
  loadDeathPlanForCriticalPath,
} from "./death-loop.ts";
import { crushBinding, crushLine, crushStage } from "./crush-death.ts";
import {
  RunReport,
  redRunMessage,
  reportPathFromEnv,
  writeRunReport,
  type BranchOutcome,
  type CrashStage,
  type EncounterReport,
  type StageName,
} from "./report.ts";
import { installCrashReporter } from "./crash.ts";
import { runHatchStand } from "./hatch-stand.ts";
import { CLIENT_WAIT_TIMEOUT_MS, SERVER_LOAD_TIMEOUT_TICKS } from "./client-loaded.ts";
import { unreportedWindows } from "./load-window.ts";
import { judgeResourcePack } from "./resource-pack.ts";
import { placementTimeoutFromEnv } from "./placement.ts";
import { budgetFromEnv, describeBudget, runBudget } from "./run-budget.ts";
import {
  assertEntryChoicesOnPath,
  assertEntryDeedsOnPath,
  branchTierFromEnv,
  drivenBranchFromEnv,
  loadBranchPlanForCriticalPath,
  resolveDrivenBranch,
  selectBranches,
  type PlannedBranch,
} from "./branch-plan.ts";

/**
 * Exit code for a run that failed specifically because the bot died (spec-0008),
 * distinct from the generic failure code (1) used for parse/ordering/navigation
 * faults, so the ladder can tell a lethal-content death from a navigation bug.
 */
const EXIT_BOT_DEATH = 3;

/** True if `err` (or the step failure wrapping it) is a bot death. */
function isBotDeath(err: unknown): boolean {
  if (err instanceof BotDeathError) return true;
  return err instanceof StepExecutionError && err.cause instanceof BotDeathError;
}

/**
 * Whether to retry once after a bot death (spec-0008). Opt-in via
 * DELVEWRIGHT_RETRY_ON_DEATH (`1`/`true`); default fail-fast. For future
 * lethal-delve validation — the safe-route ladder leaves it off.
 */
function retryOnDeathFromEnv(env = process.env): boolean {
  const raw = env["DELVEWRIGHT_RETRY_ON_DEATH"];
  return raw === "1" || raw === "true";
}

/**
 * Whether the die-retry ladder stage runs (spec-0023 §1). ON whenever the build
 * carries a combat plan: it is a REQUIRED stage, not an option — "dying is always
 * safe" is the load-bearing property of a souls delve, and the machine has to
 * prove it. `DELVEWRIGHT_DIE_RETRY=0` skips it for local iteration only, and the
 * run report says so, so a skipped stage can never be mistaken for a passed one.
 */
function dieRetryFromEnv(env = process.env): boolean {
  return env["DELVEWRIGHT_DIE_RETRY"] !== "0";
}

/**
 * Whether the death-loop stage runs. ON whenever the build ships a
 * death plan — like die-retry it is a REQUIRED stage, not an option: a PackTest
 * fake player is permanently undamageable (measured 2026-08-03 and 2026-08-09),
 * so this tier is the ONLY place a player death can be witnessed at all, and
 * every consequence a lethal volume, an `on_death` and a recovery stake promise
 * is unproven without it. `DELVEWRIGHT_DEATH_LOOP=0` skips it for local
 * iteration, and the report records that it was skipped — never that it passed.
 */
function deathLoopFromEnv(env = process.env): boolean {
  return env["DELVEWRIGHT_DEATH_LOOP"] !== "0";
}

function withTimeout<T>(promise: Promise<T>, ms: number): Promise<T> {
  let timer: ReturnType<typeof setTimeout>;
  const guard = new Promise<never>((_, reject) => {
    timer = setTimeout(() => {
      reject(new Error(`run exceeded wall-clock budget of ${ms}ms`));
    }, ms);
  });
  return Promise.race([promise, guard]).finally(() => clearTimeout(timer));
}

/**
 * What the run is doing, for the crash reporter. `startup` until the bot connects;
 * from then on the executor is the authority, because it is the only party that
 * knows whether the current step is inside the die-retry stage.
 */
let crashStage: CrashStage = "startup";
/** The live report, once the campaign id is known. */
let liveReport: RunReport | undefined;
/** The live executor, once it exists — asked for the stage it is inside. */
let liveExecutor: MineflayerExecutor | undefined;

// Armed BEFORE anything can reject. A crash after this point ends the process with
// `harness_crash` in the run report, so a harness fault is never read as a stage
// the delve failed. See crash.ts.
installCrashReporter({
  stage: () => (crashStage === "startup" || crashStage === "connect"
    ? crashStage
    : (liveExecutor?.currentStage() ?? crashStage)),
  report: () => (liveReport ??= new RunReport("unknown", "unknown")),
  reportPath: () => reportPathFromEnv(),
});

/** How long the run waits for staging still in flight before building its report. */
const STAGING_SETTLE_MS = 20_000;

async function main(): Promise<number> {
  const pathArg = process.argv[2];
  if (pathArg === undefined || pathArg.length === 0) {
    process.stderr.write("usage: node src/run.ts <path-to-critical-path.json>\n");
    return 1;
  }

  // The hatch stand runs in a session of its own, on a world no beat has
  // touched (`validation/bot-run.sh` starts it): every floor gate shut.
  if (process.env["DELVEWRIGHT_STAGE"] === "hatch-stand") {
    return runHatchStand(pathArg);
  }

  const exported = await readFile(pathArg, "utf8");

  // spec-0025 §3 — the branch tier. A build that declares narrative branches ships
  // `validation/branch-plan.json` (which branches exist, how a player enters each)
  // and one executable path per branch. `DELVEWRIGHT_BRANCHES` says which branches
  // this tier is answerable for; `DELVEWRIGHT_BRANCH` says which one THIS session
  // walks — one per world, because party progress only ever moves forward, so a
  // second branch needs a second world (`validation/branch-runs.sh` is that loop).
  // Neither set → exactly the run this harness has always done.
  const branchPlan = await loadBranchPlanForCriticalPath(pathArg);
  const tier = branchTierFromEnv();
  const selection = branchPlan ? selectBranches(branchPlan, tier) : undefined;
  const drivenId = drivenBranchFromEnv();
  let driven: PlannedBranch | undefined;
  let branchPathFile: string | undefined;
  let text = exported;
  if (drivenId !== undefined) {
    if (branchPlan === undefined || selection === undefined) {
      throw new Error(
        `DELVEWRIGHT_BRANCH=${drivenId} but this build declares no branches ` +
          `(no validation/branch-plan.json beside ${pathArg}) — nothing to drive`,
      );
    }
    driven = resolveDrivenBranch(branchPlan, selection, drivenId);
    branchPathFile = nodePath.join(branchPlan.dir, driven.pathFile!);
    text = await readFile(branchPathFile, "utf8");
    process.stderr.write(
      `branch run: ${driven.id} (flags set ${driven.flagsSet.join(",") || "none"}; ` +
        `unset ${driven.flagsUnset.join(",") || "none"}) via ${branchPathFile}\n`,
    );
  }
  const criticalPath = parseCriticalPathJson(text);

  // The branch's scripted dialogue choices ride INSIDE its path: each `talk-to`
  // step carries the `/trigger` line of the option belonging to this branch (a
  // dialog button is client-rendered and unclickable by a bot, so chatting the
  // line the button runs is the player-legal actuation — spec-0002's amendment).
  // This asserts the path really takes them, so a run cannot report branch
  // coverage while having walked somebody else's storyline.
  const entryCommands = driven ? assertEntryChoicesOnPath(driven, criticalPath.steps) : [];
  if (driven && entryCommands.length > 0) {
    process.stderr.write(`scripted branch choice(s): ${entryCommands.join(" ; ")}\n`);
  }
  // spec-0108 §6.4: a world is its participation too — the path must perform
  // every entry deed, so a run cannot claim a deed world while walking the
  // extreme.
  const entryDeeds = driven
    ? assertEntryDeedsOnPath(
        driven,
        criticalPath.steps.map((s) => {
          const trigger = stepTrigger(s);
          if (trigger !== undefined) return { action: "trigger", trigger };
          return {
            action: s.action,
            ...(stepObjective(s) !== undefined ? { objective: stepObjective(s)! } : {}),
            ...(s.action === "mock" ? { act: s.act } : {}),
          };
        }),
      )
    : [];
  if (driven && entryDeeds.length > 0) {
    process.stderr.write(`entry deed(s) on the path: ${entryDeeds.join(" ; ")}\n`);
  }

  // If the compiler's proven waypoint artifact accompanies the
  // path being walked, the executor navigates each walked leg through it
  // (successive nearby goals) so no single distant A* solve strands the bot on a
  // large open cave. Malformed → hard failure.
  //
  // The artifact's legs are consumed in LOCKSTEP with the walked positions of
  // the path being walked, so each path gets ITS OWN artifact: the exported path
  // its `critical-path-waypoints.json`, a driven branch its
  // `world-waypoints-<k>.json`, whose legs follow that world's
  // own step sequence. The critical-path artifact is never replayed on a branch
  // — its legs are position-ordered for a different sequence, and the wrong legs
  // would strand the bot while looking like a content fault.
  let waypoints: Waypoints | undefined;
  let waypointFinding: string | undefined;
  if (driven !== undefined && branchPathFile !== undefined) {
    waypoints = await loadWaypointsForBranchPath(branchPathFile);
    if (waypoints === undefined) {
      // The LOUD fallback (never silent): an un-waypointed branch walk is
      // terrain-flaky where the waypointed one is deterministic — 3 of 4 island
      // branch runs failed on exactly this — so a run that had to walk without
      // the artifact says so on stderr AND in the run report.
      waypointFinding =
        `branch ${driven.id} is walking WITHOUT a per-branch waypoint artifact ` +
        `(${branchWaypointsFileFor(branchPathFile)} is absent): single-goal navigation ` +
        `fallback, which is terrain-flaky on open ground where waypointed navigation is ` +
        `deterministic. Rebuild the delve with a delvec that exports ` +
        `per-branch waypoints; do not trust a strand on this run as a content verdict`;
      process.stderr.write(`[finding] ${waypointFinding}\n`);
    }
  } else {
    // Absent → single-goal navigation (a campaign
    // with no walked leg emits no artifact at all, so absence here is normal).
    waypoints = await loadWaypointsForCriticalPath(pathArg);
  }

  // The path's rest steps, with their EXPORTED indices. The bot
  // performs them as ordinary steps; the die-retry precondition needs to know they
  // exist even when one was not reached, so it is told up front.
  const restSteps = criticalPath.steps.flatMap((s, i) =>
    s.action === "rest"
      ? [{ bonfire: s.bonfire, anchor: s.anchor, pos: s.pos, step: i }]
      : [],
  );

  const config = botConfigFromEnv();
  process.stderr.write(
    `connecting to ${config.host}:${config.port} as ${config.username} ` +
      `(mc ${config.version}, auth ${config.auth})\n`,
  );

  const executor = new MineflayerExecutor(config);
  liveExecutor = executor;
  // Scope the completion oracle to this campaign: only markers naming it count
  // (AUDIT-P0). Comes from the contract, never inferred.
  executor.useCampaign(criticalPath.campaignId, criticalPath.harnessTag);
  executor.confirms = criticalPath.confirms;
  // spec-0086 §6: the loops this path exercises, so a plain walk that meets one
  // still holding fails naming it.
  executor.useLoops(criticalPath.steps);
  if (restSteps.length > 0) {
    executor.useRestSteps(restSteps);
    process.stderr.write(
      `${restSteps.length} bonfire rest(s) on the proven path — a fire only ARMS on ` +
        `arrival; the checkpoint moves when the party rests\n`,
    );
  }
  if (waypoints) {
    executor.useWaypoints(waypoints);
    process.stderr.write(
      `using compiler-proven waypoints: ${waypoints.legs.length} walked leg(s)\n`,
    );
  }
  // spec-0023: with the compiler's combat plan, `kill` steps become verified
  // ENCOUNTERS — the die-retry stage proves dying is safe, and the fights run under
  // bounded, labelled combat assist so bot fencing skill never caps how hard a
  // delve is allowed to be. Absent → the pre-spec-0023 run, unchanged.
  // The build's death contract — the lethal volumes the bot may walk
  // into, the wording each promises, the `on_death` consequences and the recovery
  // stake's compile-time placement table. Handed over BEFORE the connect, because
  // it also tells the navigator which cells are impassable: the compiler treats a
  // lethal volume as impassable in every route proof, and a bot that disagrees
  // walks its way home through the hazard it just died in.
  const deathPlan = await loadDeathPlanForCriticalPath(pathArg);
  // An UNBOUND plan does not make the run red — it makes it loud. A campaign that
  // declares a lethal volume and no `on_death` has nothing for this stage to
  // assert, and inventing a content rule that says it must is a design decision,
  // not an inference. What rule 1 requires is that the zero is REPORTED, which is
  // what the finding below does.
  const deathLoop = deathPlan !== undefined && !deathPlan.binding.unbound && deathLoopFromEnv();
  // The crush deaths: ON whenever the plan declares a crush gate, whatever the
  // volume half binds — a crush gate kills with or without an `on_death`.
  const crush = deathPlan !== undefined && deathPlan.crushGates.length > 0 && deathLoopFromEnv();
  if (deathPlan) {
    executor.useDeathPlan(deathPlan);
    const b = deathPlan.binding;
    process.stderr.write(
      `death plan: ${b.volumes} lethal volume(s), ${b.onDeathEffects} on_death effect(s), ` +
        `${b.stakes} stake(s), ${b.seats} respawn seat(s), ${b.rows} placement row(s); ` +
        `death-loop stage ${deathLoop ? "ON" : "SKIPPED"}; ${deathPlan.crushGates.length} crush ` +
        `gate(s), crush-death stage ${crush ? "ON" : "SKIPPED"}\n`,
    );
    if (b.unbound) {
      // playtest-methodology rule 1, at the earliest possible moment: a contract
      // that binds to nothing is REPORTED, never quietly walked.
      process.stderr.write(`death plan: UNBOUND — ${b.reason ?? "no reason given"}\n`);
    }
  }
  // spec-0102 §5.3: where each pulse must be heard and where it must not.
  // Absent → the build declares no pulse, said out loud.
  const pulsePlan = await loadPulsePlanForCriticalPath(pathArg);
  if (pulsePlan) {
    executor.usePulsePlan(pulsePlan);
    process.stderr.write(
      `pulse plan: ${pulsePlan.pulses.length} pulse(s), ` +
        `${pulsePlan.pulses.filter((p) => p.listening).length} with a listening station, ` +
        `${pulsePlan.pulses.filter((p) => p.silent).length} with a silent station\n`,
    );
  } else {
    process.stderr.write(`pulse plan: none in this build (no pulse)\n`);
  }
  // spec-0105 §5.3: the arrival line the census ledger names. Absent → a build
  // that predates the census, said out loud.
  const containerLedger = await loadContainerLedgerForCriticalPath(pathArg);
  if (containerLedger) {
    executor.containerLedger = containerLedger;
    process.stderr.write(
      `container ledger: ${containerLedger.cells} container cell(s), ` +
        `${containerLedger.decoration} scenery; notice ` +
        `${containerLedger.notice ? `declared (${containerLedger.notice.style})` : "none"}\n`,
    );
  } else {
    process.stderr.write(`container ledger: none in this build\n`);
  }
  // The engine's quest cues, judged where each arrives. Absent → a build that
  // predates the ledger, said out loud.
  const cueLedger = await loadCueLedgerForCriticalPath(pathArg);
  if (cueLedger) {
    executor.useCueLedger(cueLedger);
    process.stderr.write(
      `cue ledger: ${cueLedger.objectives.length} announced objective(s) owe a completion cue; ` +
        `world spawn ${JSON.stringify(cueLedger.worldSpawn)}, range ${cueLedger.range}\n`,
    );
  } else {
    process.stderr.write(`cue ledger: none in this build\n`);
  }
  // The journal at every quest start, read off the book the bot holds.
  // Absent → a build with no journal.
  const journalLedger = await loadJournalLedgerForCriticalPath(pathArg);
  if (journalLedger) {
    executor.useJournalLedger(journalLedger);
    process.stderr.write(
      `journal ledger: ${journalLedger.quests.length} quest(s), ` +
        `${journalLedger.quests.reduce((a, q) => a + q.told.length, 0)} page(s) owed at their start\n`,
    );
  } else {
    process.stderr.write(`journal ledger: none in this build\n`);
  }
  // spec-0110 §7: every body a cutscene shot frames, watched from the camera.
  // Absent → the build has no cutscene; empty → no shot frames a body.
  const shotPlan = await loadShotSubjectPlanForCriticalPath(pathArg);
  if (shotPlan && shotPlan.cutscenes.length > 0) {
    executor.shotSubjects = new ShotSubjectObserver(shotPlan);
    process.stderr.write(
      `shot-subject plan: ${shotPlan.cutscenes.length} cutscene(s) framing a body\n`,
    );
  } else {
    process.stderr.write(`shot-subject plan: no cutscene shot frames a body in this build\n`);
  }
  const combatPlan = await loadCombatPlanForCriticalPath(pathArg);
  const dieRetry = combatPlan !== undefined && dieRetryFromEnv();
  // The encounters THIS world fields: the plan is the main path's, and a story
  // world whose story takes a fight off its path carries no `kill` step for it.
  // On the main path every plan entry is one of its own kills by construction,
  // so an entry it does not carry is a broken build, never a skip.
  const fielding = combatPlan
    ? fieldedEncounters(combatPlan.encounters, criticalPath.steps)
    : { fielded: [], unfielded: [] };
  const fielded = fielding.fielded;
  if (fielding.unfielded.length > 0 && driven === undefined) {
    throw new Error(
      `combat plan: the main path carries no kill step for ${fielding.unfielded
        .map((e) => `${e.wave} (${e.objective})`)
        .join(", ")} — the plan and the path it was laid out from disagree`,
    );
  }
  const report = new RunReport(criticalPath.campaignId, combatPlan?.difficulty ?? "unknown");
  // From here a crash writes THIS report — with everything the run had already
  // established in it — rather than the placeholder.
  liveReport = report;
  // Which objectives this run proves — the set that decides which actor fights it
  // can reach at all. Taken from the path being WALKED, so a branch run
  // (spec-0025) measures the actors its own storyline unleashes.
  const pathObjectives = new Set(
    criticalPath.steps.flatMap((s) => {
      const o = stepObjective(s);
      return o === undefined ? [] : [o];
    }),
  );
  executor.usePathObjectives(pathObjectives);
  // Who the bot may never swing at, from the path itself. Handed over before
  // anything can fight: the executor refuses to classify a body without it,
  // because the only alternative is a list of entity names in the harness.
  executor.useNonCombatants(criticalPath.nonCombatants.kinds);
  // Whose death the story reads (format 14): no harness act harms one.
  executor.useStoryBodies(criticalPath.storyBodies.bodies);
  process.stderr.write(
    `story bodies: ${criticalPath.storyBodies.bodies.length} row(s) over ` +
      `${criticalPath.storyBodies.examined} wave(s), actor(s) and census(es) examined` +
      `${criticalPath.storyBodies.bodies.length === 0 ? " — none: no harness act is withheld from any body" : ""}\n`,
  );
  // spec-0101 §5.4: the watching bodies the walk judges at its waypoints. The
  // record's count is stated before the run, zero included.
  executor.useWatchers(criticalPath.watchers);
  process.stderr.write(`[watch] ${criticalPath.watchers.length} watcher(s) in the record\n`);
  {
    const nc = criticalPath.nonCombatants;
    process.stderr.write(
      `cast: ${nc.examined} NPC body(ies) examined; never a target: ` +
        `${[...nc.kinds].sort().join(', ') || 'none'}\n`,
    );
    if (nc.unbound) {
      // playtest-methodology rule 1: a census that matched nothing says so,
      // rather than leaving an empty list to read as a pass.
      process.stderr.write(`cast: UNBOUND — ${nc.reason ?? 'no reason given'}\n`);
    }
    for (const a of nc.ambiguous) {
      // The compiler could not exclude this kind without making a fight
      // unwinnable. Nobody may discover that from a corpse.
      process.stderr.write(`cast: AMBIGUOUS \`${a.kind}\` — ${a.why}\n`);
    }
  }
  if (combatPlan) {
    executor.useCombatPlan(combatPlan, dieRetry);
    // playtest-methodology.md rule 1: the muster's binding count, summed from the
    // plan's own objects and printed before the run so a reader never learns it
    // from an empty findings list. Zero declared facts over a campaign with waves
    // is a finding about the build, not a pass.
    const declaredFacts = combatPlan.encounters.reduce((n, e) => n + e.muster.checked, 0);
    process.stderr.write(
      `combat plan: ${combatPlan.encounters.length} mandatory encounter(s) at ` +
        `difficulty '${combatPlan.difficulty}'; die-retry ${dieRetry ? "ON" : "SKIPPED"}; ` +
        `the muster checks ${declaredFacts} declared fact(s) against the live bodies\n`,
    );
    process.stderr.write(
      `combat plan: this path fields ${fielded.length}/${combatPlan.encounters.length} ` +
        `encounter(s): ${fielded.map((e) => e.wave).join(", ") || "none"}` +
        (fielding.unfielded.length > 0
          ? `; its story fields no kill step for ${fielding.unfielded
              .map((e) => e.wave)
              .join(", ")}`
          : "") +
        `\n`,
    );
    if (combatPlan.encounters.length > 0 && declaredFacts === 0) {
      process.stderr.write(
        `combat plan: the muster is UNBOUND — ${combatPlan.encounters.length} encounter(s) and ` +
          `not one declared fact to check against a body\n`,
      );
    }
  }

  // The run's wall-clock budget, derived from the path being walked and the
  // stages this build turns on; an explicit DELVEWRIGHT_RUN_TIMEOUT_MS
  // overrides it, said so.
  const derivedBudget = runBudget({
    steps: criticalPath.steps,
    confirms: criticalPath.confirms,
    legs: waypoints?.legs,
    placementMs: placementTimeoutFromEnv(process.env),
    dieRetryEncounters: dieRetry ? fielded.length : 0,
    lethalVolumes: deathLoop ? deathPlan!.volumes.length : 0,
    crushGates: crush ? deathPlan!.crushGates.length : 0,
  });
  const budget = budgetFromEnv(derivedBudget);
  const budgetMs = budget.ms;
  process.stderr.write(`${describeBudget(derivedBudget, budget)}\n`);

  // spec-0141 §6: the party run — three members beside the walker, laid on the
  // path's step boundaries. A path too short to separate their acts is a party
  // run that binds nothing, and the stage says so rather than passing.
  const partyOn = partyFromEnv();
  const partySchedule = partyOn
    ? scheduleParty(criticalPath.steps, completionDue(criticalPath.steps), deathPlan?.seats ?? [])
    : undefined;
  if (partyOn) {
    process.stderr.write(
      partySchedule === undefined
        ? `party run: UNBOUND — the path has fewer than three step boundaries before its completion\n`
        : `party run: ON — ${deathPlan?.seats.length ?? 0} seat(s) from the death plan\n`,
    );
  }
  let party: PartyRun | undefined;
  let partyResult: PartyResult | undefined;
  let partyError: string | undefined;

  try {
    let failure: unknown;
    // Whether the critical path completed. A failure after it is the death-loop
    // stage's — the budget running out in the middle of a case, a crash inside it — and must be
    // reported there, never as the path that had already passed.
    let pathProven = false;
    try {
      await withTimeout(
        (async () => {
          crashStage = "connect";
          await executor.connect();
          // spec-0084 §11: the pack the server pushed is the pack the build
          // made, downloaded from where it was pushed — the served pack reaching a
          // client, measured on every run that names its manifest.
          if (process.env["DELVEWRIGHT_PACK_VERIFY"] === "1") {
            const manifestPath = process.env["DELVEWRIGHT_MANIFEST"] ?? "/delve/manifest.json";
            const manifest = JSON.parse(await readFile(manifestPath, "utf8")) as Record<string, unknown>;
            const sha1 = manifest["resource_pack_sha1"];
            const verdict = judgeResourcePack(
              typeof sha1 === "string" ? sha1 : undefined,
              executor.resourcePackPushes(),
            );
            report.recordResourcePack(verdict);
            process.stderr.write(
              `[resource-pack] ${verdict.pushes.length} push(es) against the build's ` +
                `${verdict.manifestSha1 ?? "no pack"}` +
                verdict.pushes
                  .map((p) => ` [${p.url} pushed ${p.hash} downloaded ${p.downloadedSha1 ?? "nothing"}]`)
                  .join("") +
                "\n",
            );
            if (verdict.failures.length > 0) {
              throw new Error(`resource pack: ${verdict.failures.join("; ")}`);
            }
          }
          if (partySchedule !== undefined) {
            party = new PartyRun({
              connection: config,
              campaignId: criticalPath.campaignId,
              harnessTag: criticalPath.harnessTag,
              schedule: partySchedule,
              seats: deathPlan?.seats ?? [],
              steps: criticalPath.steps,
              confirms: criticalPath.confirms,
              transports: crossingLandings(criticalPath.steps),
              teleports: await readPartyTeleports(nodePath.join(nodePath.dirname(pathArg), "datapack")),
              ask: (commands) => executor.bracketed(commands),
              walker: executor.requireBot(),
              log: (line) => process.stderr.write(`${line}\n`),
            });
            await party.start();
            executor.partyCap = 1 + MEMBERS.length;
            const run = party;
            executor.boundaryHook = (index) => run.boundary(index);
            executor.partyBodies = (trigger) => run.bodies(trigger);
            executor.bringParty = (play) => run.bring(play);
          }
          // From here the executor is the authority on which stage a crash is in.
          crashStage = "critical-path";
          // Each lethal volume is tried at the earliest step boundary from
          // which it is live and reachable; whatever no boundary admits is
          // tried after the path.
          if (deathLoop) executor.armDeathLoopOnPath();
          if (crush) executor.armCrushOnPath();
          await runSequence(criticalPath, executor, {
            retryOnDeath: retryOnDeathFromEnv(),
          });
          pathProven = true;
          // The watch binding counts the proven path's walks only.
          executor.watchLedger().armed = false;
          // The volumes no step boundary admitted, after the path is proven.
          // A case at a boundary recovers the bot and walks it back to where
          // the path left off, so no later step walks out of a grave.
          if (deathLoop) await executor.runDeathLoop();
          // The crush gates no step boundary walked, from where the path ended.
          if (crush) await executor.runCrushDeaths(criticalPath.steps.length - 1);
        })(),
        budgetMs,
      );
    } catch (err) {
      failure = err;
    }
    // The party is judged over the whole walk, while the walker can still ask.
    if (party !== undefined) {
      try {
        partyResult = await party.finish(pathProven);
      } catch (err) {
        partyError = err instanceof Error ? err.message : String(err);
      }
    }
    // Staging still in flight when the stages ended — a wave being read where its
    // body stood — is finished before anything is judged, so a reading the run
    // took is a reading the report carries.
    // A reading still unfinished is a verdict the run cannot state, so it is a
    // failure of the critical path, not an advisory.
    const settled = await executor.settleStaging(STAGING_SETTLE_MS);
    const stagingLost =
      settled.unfinished > 0
        ? `${settled.unfinished} staging act(s) — a wave read where its body stood, then ` +
          `removed — were still unfinished ${settled.waitedMs}ms after the last stage ended, so ` +
          `whatever they would have read is not in this report`
        : undefined;
    if (stagingLost !== undefined) process.stderr.write(`[staged] ${stagingLost}\n`);
    const pathFailure = pathProven ? undefined : failure;
    const describe = (err: unknown): string => (err instanceof Error ? err.message : String(err));

    // The report is written whether the run passed or failed: a red run's assist
    // windows and death cases are exactly what a reader needs to see.
    const cases = executor.deathCases();
    // Two independent ways the stage can be red: a case that reached a verdict
    // and failed it, and a case (or a whole encounter) the run never proved at
    // all. The second is the one an empty `die_retry` array used to hide.
    // A precondition gap comes FIRST: it explains why the cases below are
    // missing, and reading the coverage failure without it sends a reader
    // hunting a content bug that is not there.
    const dieRetryFailures = dieRetryStageFailures({
      ran: dieRetry,
      fielded,
      engaged: executor.dieRetryEngagements(),
      declined: executor.dieRetryPreconditionWaves(),
      cases,
      preconditionFindings: executor.dieRetryPreconditionFindings(),
      unholdableFindings: executor.dieRetryUnholdableFindings(),
    });
    // playtest-methodology rule 1, for the stage that most needed it. Measured
    // 2026-08-11: NO campaign or fixture in either repo exercises a scripted
    // death, and every one of those runs reported this stage green. A green that
    // examined nothing is vacuous, and the only way a reader learns that today is
    // by noticing an empty `die_retry` array — which is exactly how the island's
    // combat floor gate examined zero enemies for nineteen rounds.
    const retryBinding = dieRetryBinding(
      dieRetry,
      fielded.length,
      executor.dieRetryEngagements(),
      cases,
      executor.dieRetryPreconditionFindings().length,
      executor.dieRetryUnholdableFindings().length,
      executor.dieRetryHeldBodies().length,
    );
    if (retryBinding.unbound) {
      process.stderr.write(
        `die-retry: stage is UNBOUND (0 scripted deaths of ${retryBinding.declared} declared ` +
          `encounter(s)) — ${retryBinding.reason ?? "no reason given"}\n`,
      );
    }
    report.recordCases(cases);
    // One row per encounter this world fields: what the muster read off its live bodies,
    // how far the step got, and who was credited with felling them. A wave the
    // run never reached says so rather than leaving a gap a reader fills in.
    const musters = executor.waveMusters();
    const encounterReports: EncounterReport[] = fielded.map(
      (enc): EncounterReport => ({
        encounter: enc.objective,
        wave: enc.wave,
        tier: enc.tier,
        phaseReached: executor.encounterPhase(enc.wave),
        attribution: executor.waveAttribution(enc.wave),
        muster: musters.get(enc.wave),
        declaredFacts: enc.muster.checked,
      }),
    );
    report.recordEncounters(encounterReports);
    report.recordStagedRemovals(executor.stagedBodies());
    // spec-0029: the name-preference binding, always recorded — including a zero.
    report.recordNamePreference(executor.namePreference());
    report.recordRests(executor.performedRests());
    report.recordAftermath(executor.aftermathResults);
    report.recordMocks(executor.mockResults);
    // spec-0150 §6: the inputs, verbs and plays the path's perform steps made,
    // every count computed from the path's own steps; the line on every run.
    // On a party run each play's row carries what every member present read
    // after it (§7).
    const performance = performanceSections(criticalPath.steps, executor.performRecords, partyResult?.plays);
    report.recordPerformance(performance);
    process.stderr.write(`${performance.line}\n`);
    const provenLegs = executor.waypoints?.legs ?? [];
    process.stderr.write(`${legBindingLine(provenLegs, executor.legCursor)}\n`);
    const legFailures = legBindingFailures(provenLegs, executor.legCursor, pathFailure === undefined);
    for (const f of legFailures) process.stderr.write(`[leg] FAIL ${f}\n`);
    process.stderr.write(`${floodedLegLine(executor.floodedLegs)}\n`);
    process.stderr.write(`${overtakenLine(executor.overtakenPlays)}\n`);
    report.recordSmallSurfaces(executor.censusResults);
    report.recordLoadWindows(executor.loadWindows());
    for (const w of executor.loadWindows()) {
      process.stderr.write(
        `[load-window] ${w.cause} in ${w.stage} at step ${w.step}: ${w.lengthMs ?? "open"}ms, ` +
          `closed by ${w.closedBy ?? "nothing"}, ${w.absorbed.length} absorbed` +
          `${w.absorbed.map((a) => ` [${a.kind} +${a.atMs}ms ${a.detail}]`).join("")}\n`,
      );
    }
    // Reclassify, never suppress (2026-08-06 island triage): a `despawn-actor
    // style: vanish` broadcasts the same "<name> died" line a real combat loss
    // does, and this run has no wired `min_y` to derive an exact depth cutoff
    // from — see teardown.ts for the fallback heuristic.
    report.recordNamedEntityDeaths(classifyNamedEntityDeaths(executor.namedEntityDeaths()));
    // What the muster found. A declared number that never reached a body is a
    // defect in the shipped delve, and it is a finding of the critical-path stage
    // — the only stage that ever stands in front of the wave.
    // A declaration the live bodies CONTRADICT reds the run; one the probe could
    // not establish is a finding. Both reach the artifact, and only the first is
    // a statement about the shipped delve being wrong. The failures are EVERY
    // reading's, not each wave's latest: a later reading that found a seating
    // whole does not un-fail an earlier one that did not.
    const musterFailures = [
      ...executor.musterFailures(),
      ...(stagingLost === undefined ? [] : [stagingLost]),
    ];
    for (const verdict of musters.values()) {
      for (const f of verdict.findings) report.recordMusterFinding(`${verdict.wave}: ${f}`);
    }
    // spec-0101 §5.4: every body that did not face the bot where it should have.
    const watchLedger = executor.watchLedger();
    watchLedger.armed = false;
    const watchFailures = [...watchLedger.failures()];
    process.stderr.write(`${watchLedger.line()}\n`);
    for (const f of watchFailures) process.stderr.write(`[watch] FAIL ${f}\n`);
    report.recordWatch({ ...watchLedger.binding(), line: watchLedger.line() });
    // spec-0102 §5.3: every pulse was heard at its listening station and not
    // at its silent one; a pulse with no station is reported, never passed.
    const pulseVerdicts = executor.pulseVerdicts();
    report.recordPulseStations(executor.pulseStations);
    if (containerLedger) {
      const v = executor.noticeVerdict;
      if (v) report.recordContainerNotice(v);
      process.stderr.write(
        `container notice: ${v ? `${v.ok ? "ok" : "FAILED"} — ${v.detail}` : "NOT JUDGED — no class was selected, so the window never opened"}\n`,
      );
    }
    if (pulsePlan) {
      process.stderr.write(`${pulseBindingLine(pulsePlan, pulseVerdicts)}\n`);
    }
    // spec-0110 §7: every framed body read true, before and through its shot.
    const shotRecords = executor.shotSubjects?.records ?? [];
    const shotSpans = executor.shotSubjects?.spans ?? [];
    report.recordShotSubjects(shotRecords);
    if (shotPlan && shotPlan.cutscenes.length > 0) {
      process.stderr.write(`${shotSubjectBindingLine(shotPlan, shotRecords, shotSpans)}\n`);
    }
    const shotFailures = shotSubjectFailures(shotRecords, shotSpans);
    const pulseFailures = pulseVerdicts.flatMap((v) => [
      ...v.failures,
      ...(pathFailure === undefined ? v.unreached : []),
    ]);
    // Every quest cue the run heard, and every one a marker owed, arrived at
    // the bot's own position.
    const cues = executor.cueJudgement();
    const cueFailures = cues ? [...cues.failures] : [];
    if (cueLedger && cues) {
      const b = cueBinding(cueLedger, cues);
      const line = cueBindingLine(cueLedger, b);
      process.stderr.write(`${line}\n`);
      for (const f of cueFailures) process.stderr.write(`[cue] FAIL ${f}\n`);
      report.recordCues({ ...b, line, verdicts: [...cues.owed, ...cues.unclaimed] });
    }
    // Every page a quest start owed was on the journal the bot held.
    const journalFails = journalFailures(executor.journalVerdicts);
    // spec-0137 §8: the finished pages this world's walk leaves, read once the
    // walk is over.
    const recordsLedger = await loadRecordsLedgerForCriticalPath(pathArg);
    if (recordsLedger && pathFailure === undefined) {
      // The world this session walked: a branch run's own path file, never the
      // critical path it was handed (which names the mainline).
      const world = worldOfPath(walkedPathFile(pathArg, branchPathFile), recordsLedger);
      const verdicts = world === null ? [] : await executor.judgeJournalRecords(recordsLedger, world);
      const b = recordsBinding(verdicts);
      process.stderr.write(`${recordsBindingLine(world, b)}\n`);
      for (const f of recordsFailures(verdicts)) {
        process.stderr.write(`[journal] FAIL ${f}\n`);
        journalFails.push(f);
      }
    }
    if (journalLedger) {
      const b = journalBinding(
        journalLedger,
        executor.journalStarted,
        executor.journalVerdicts,
        executor.journalHeld,
      );
      const line = journalBindingLine(b);
      // A ledger that owes pages and a whole path that saw no quest start is the
      // reading failing, never a pass: a campaign-start quest starts on every run.
      if (b.owing > 0 && b.started === 0 && pathFailure === undefined) {
        journalFails.push(
          `journal: the build owes ${b.owing} quest start(s) a page and the run read no quest start at all`,
        );
      }
      process.stderr.write(`${line}\n`);
      for (const f of journalFails) process.stderr.write(`[journal] FAIL ${f}\n`);
      report.recordJournal({ ...b, line, verdicts: executor.journalVerdicts });
    }
    report.stage({
      stage: "critical-path",
      ran: true,
      passed:
        pathFailure === undefined &&
        legFailures.length === 0 &&
        musterFailures.length === 0 &&
        watchFailures.length === 0 &&
        pulseFailures.length === 0 &&
        cueFailures.length === 0 &&
        journalFails.length === 0 &&
        shotFailures.length === 0,
      findings: [
        ...report.musterFindings(),
        ...floodedLegFindings(executor.floodedLegs),
        ...overtakenFindings(executor.overtakenPlays),
      ],
      failures: [
        ...(pathFailure === undefined ? [] : [describe(pathFailure)]),
        ...legFailures,
        ...musterFailures,
        ...watchFailures,
        ...pulseFailures,
        ...cueFailures,
        ...journalFails,
        ...shotFailures,
      ],
    });
    // spec-0132 §5: the pursuit leg — every step walked beside a loose
    // `outrun` body, judged, with its binding over the exported steps walked.
    {
      const walked =
        pathFailure === undefined
          ? criticalPath.steps.length
          : Math.max(0, Math.min(executor.currentStep + 1, criticalPath.steps.length));
      const line = report.recordPursuit(executor.pursuitRecords, walked);
      process.stderr.write(`${line}\n`);
      for (const { verdict } of executor.pursuitRecords) {
        for (const f of verdict.failures) process.stderr.write(`[pursuit] FAIL ${f}\n`);
      }
    }
    // The death loop. Recorded whether it ran or not, and a stage that
    // did not run carries the reason: a skipped stage must never be readable as a
    // passed one, and this stage is the ONLY runtime proof of the mechanic the
    // whole souls shape rests on.
    const lethalCases = executor.deathLoopCases();
    const deathBinding = deathPlan ? deathLoopBinding(deathPlan, lethalCases) : undefined;
    // The stage runs only AFTER the path is proven, so a run that died on the path
    // never reached it — and a run whose path was proven and that then ended
    // mid-stage DID reach it. Each is reported as what it was; see `deathLoopStage`.
    const deathStage = deathLoopStage({
      enabled: deathLoop,
      disabledReason:
        deathPlan === undefined
          ? "no death plan in this build — the campaign declares no lethal volume, no " +
            "`on_death` and no recovery stake, so there is no death loop to prove"
          : deathPlan.binding.unbound
            ? `this build's death plan is UNBOUND (${deathPlan.binding.reason ?? "no reason given"}) ` +
              `— nothing about dying is proven at runtime by this run`
            : "skipped via DELVEWRIGHT_DEATH_LOOP=0",
      pathProven,
      interruption: pathProven && failure !== undefined ? describe(failure) : undefined,
      skipReason: executor.deathLoopSkipReason(),
      binding: deathBinding,
      cases: lethalCases,
      casesFinished: executor.deathLoopCasesFinished(),
      volumes: deathPlan?.volumes.map((v) => v.id) ?? [],
    });
    if (deathPlan && deathLoop) {
      process.stderr.write(
        `${deathLoopCoverage(deathPlan.volumes.map((v) => v.id), lethalCases).line}\n`,
      );
    }
    if (deathBinding) report.recordDeathLoop(deathBinding, lethalCases);
    report.stage(deathStage);
    // The crush deaths, over the crush gates the build declares.
    const crushCases = executor.crushCasesMade();
    if (deathPlan && deathPlan.crushGates.length > 0) {
      const b = crushBinding(deathPlan, crushCases);
      process.stderr.write(`${crushLine(b)}\n`);
      report.recordCrush(b, crushCases);
    }
    report.stage(
      crushStage({
        enabled: crush,
        disabledReason:
          deathPlan === undefined || deathPlan.crushGates.length === 0
            ? "this build declares no crush gate, so there is no crush death to walk"
            : "skipped via DELVEWRIGHT_DEATH_LOOP=0",
        pathProven,
        interruption: pathProven && failure !== undefined ? describe(failure) : undefined,
        plan: deathPlan,
        cases: crushCases,
      }),
    );
    report.recordDieRetryBinding(retryBinding);
    report.stage({
      stage: "die-retry",
      ran: dieRetry,
      passed: dieRetry && dieRetryFailures.length === 0,
      findings: dieRetry
        ? // A zero binding is a FINDING, not a pass (playtest-methodology rule 1).
          // Where the world fields an encounter, its coverage already reds;
          // this line says the stage examined nothing either way.
          [
            ...(retryBinding.unbound
              ? [
                  `die-retry examined ZERO scripted deaths across ` +
                    `${retryBinding.declared} declared encounter(s): ` +
                    `${retryBinding.reason ?? "no reason given"}`,
                ]
              : []),
            // …and every re-seat reading the return leg's own defence confounded.
            // Named here so a stage that judged no health reading can never be
            // read as one that judged them all and found the wave whole.
            ...dieRetryFidelityGaps(cases),
          ]
        : [
            combatPlan === undefined
              ? "no combat plan in this build — the campaign declares no mandatory combat"
              : "skipped via DELVEWRIGHT_DIE_RETRY=0",
          ],
      failures: dieRetryFailures,
    });

    // spec-0141 §6: the party run's verdict, beside the walk it judged.
    if (partyResult !== undefined) {
      process.stderr.write(`${partyResult.line}\n`);
      report.recordParty({
        line: partyResult.line,
        schedule: {
          late_join_after: partyResult.schedule.lateJoinAfter,
          drop_after: partyResult.schedule.dropAfter,
          rejoin_after: partyResult.schedule.rejoinAfter,
          boundaries: partyResult.schedule.boundaries,
        },
        idler_readings: partyResult.idlerReadings,
        needs_everybody: partyResult.needsEverybody,
        moved_together: partyResult.movedTogether,
        arrival: partyResult.arrival ?? null,
        owed: partyResult.owed,
        tellings: partyResult.tellings,
      });
    }
    report.stage({
      stage: "party",
      ran: partyOn,
      passed:
        partyOn &&
        partySchedule !== undefined &&
        partyError === undefined &&
        (partyResult?.failures.length ?? 1) === 0,
      findings: partyOn
        ? partyResult === undefined
          ? []
          : [partyResult.line]
        : ["walked alone (DELVEWRIGHT_PARTY unset): no member beside the walker"],
      failures: [
        ...(partyOn && partySchedule === undefined
          ? ["the path has fewer than three step boundaries before its completion: no party act can be laid on it"]
          : []),
        ...(partyError === undefined ? [] : [`the party could not be judged: ${partyError}`]),
        ...(partySchedule !== undefined && partyResult === undefined && partyError === undefined
          ? ["the party never joined: the walker did not reach the server"]
          : []),
        ...(partyResult?.failures ?? []),
      ],
    });

    // The bot told the server it had loaded after every join and respawn, or the
    // stretch after it was walked by a body nothing could hurt — and every stage
    // that inferred "this did not kill the party" from the bot surviving there
    // inferred it from nothing (load-window.ts).
    for (const w of unreportedWindows(executor.loadWindows(), Date.now(), CLIENT_WAIT_TIMEOUT_MS)) {
      report.appendFailures(w.stage as StageName, [
        `the bot never sent \`player_loaded\` after its ${w.cause} at step ${w.step}, so the ` +
          `server held it unhurtable for its ${SERVER_LOAD_TIMEOUT_TICKS}-tick fallback ` +
          `(${w.absorbed.length} damage event(s) absorbed) — a harness bot not made by ` +
          `createHarnessBot, or a tracker that never fired; nothing this stage proved in that ` +
          `stretch was proved on a body that could be hurt`,
      ]);
    }

    // spec-0025 §3: every enumerated branch appears here — the one this session
    // walked with its result, and each of the others with the reason it did not.
    // A skipped branch is named, never silent.
    //
    // Recorded after every other stage, because a branch's verdict IS the run's:
    // `branch-runs.sh` files this row as the branch's RAN/passed, and a branch
    // whose walk completed while a stage beside it redded is a failed branch.
    if (branchPlan && selection) {
      const branchGreen = pathFailure === undefined && report.redStages().length === 0;
      const outcomes: BranchOutcome[] = branchPlan.branches.map((b): BranchOutcome => {
        if (driven !== undefined && b.id === driven.id) {
          return {
            branch: b.id,
            ran: true,
            passed: branchGreen,
            pathFile: b.pathFile,
            chronicle: b.chronicle,
            entryCommands,
            endings: b.endings,
            mocked: executor.mockResults.map((m) => `${m.act}: mocked: ${m.kind}`),
          };
        }
        const skipped = selection.skipped.find((s) => s.branch === b.id);
        const reason =
          skipped?.reason ??
          (driven === undefined
            ? `selected by this tier, but no branch was driven (DELVEWRIGHT_BRANCH unset): ` +
              `this session walked the exported critical path`
            : `selected by this tier; a branch run needs a fresh world, so it runs in its ` +
              `own session (validation/branch-runs.sh)`);
        return {
          branch: b.id,
          ran: false,
          passed: false,
          reason,
          chronicle: b.chronicle,
          entryCommands: [],
          endings: b.endings,
        };
      });
      report.recordBranches(selection.tier, driven?.id, outcomes);
      report.stage({
        stage: "branch-run",
        ran: driven !== undefined,
        passed: driven !== undefined && branchGreen,
        findings: [
          ...(waypointFinding === undefined ? [] : [waypointFinding]),
          ...(driven === undefined
            ? [
                "this build declares narrative branches and none was driven " +
                  "(DELVEWRIGHT_BRANCH unset) — the run proves the exported path only",
              ]
            : []),
        ],
        failures: [],
      });
    }
    const reportPath = reportPathFromEnv();
    if (reportPath) {
      await writeRunReport(reportPath, report);
      process.stderr.write(`run report written to ${reportPath}\n`);
    }
    for (const finding of report.findings()) {
      process.stderr.write(`[finding] ${finding}\n`);
    }

    // spec-0100 §4.7: the run's closing `[sculk]` line, printed whether or not
    // the path passed; a darkness effect on the bot or a warden fails the run.
    const sculkFailure = executor.sculkRunVerdict(await executor.readUndeclaredWardens());
    if (failure !== undefined) throw failure;
    if (sculkFailure !== undefined) throw new Error(`sculk: ${sculkFailure}`);
    // EVERY red stage ends the run red — the critical path's muster, a die-retry
    // loop, the death loop, a branch — from the one place the rows are judged
    // (`RunReport.redStages`). A delve can be completable and still ship a wave
    // that is not what it declares, a broken retry loop or a broken death loop.
    const red = report.redStages();
    if (red.length > 0) throw new Error(redRunMessage(red));
    // A gathered item with no act the path states is handed over by command:
    // the run says so, every time, beside the acts it performed.
    const gathered = criticalPath.steps.filter((s) => s.action === "collect" && s.gathered === true);
    const handed = gathered.filter((s) => s.action === "collect" && s.use === undefined).length;
    process.stderr.write(
      `[collect] gathered acts: ${gathered.length - handed} performed; handed, not performed: ` +
        `${handed} of ${gathered.length}\n`,
    );
    process.stderr.write(
      `${driven === undefined ? "critical path" : `branch ${driven.id}`} ` +
        `'${criticalPath.campaignId}' PASSED (${criticalPath.steps.length} steps` +
        `${handed > 0 ? `, handed, not performed: ${handed} of ${gathered.length} gathered act(s)` : ""}` +
        `, ${executor.overtakenPlays.length} play(s) passed over` +
        `${cases.length > 0 ? `, ${cases.length} scripted death(s) survived` : ""}` +
        `${report.findings().length > 0 ? `, ${report.findings().length} advisory finding(s)` : ""})\n`,
    );
    return 0;
  } finally {
    party?.close();
    executor.close();
  }
}

main()
  .then((code) => {
    process.exit(code);
  })
  .catch((err: unknown) => {
    const message = err instanceof Error ? err.message : String(err);
    process.stderr.write(`FAILED: ${message}\n`);
    process.exit(isBotDeath(err) ? EXIT_BOT_DEATH : 1);
  });
