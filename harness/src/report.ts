// The bot ladder's run report.
//
// The critical-path bot's entire output was once an exit code and a stream of
// unstructured stderr lines. That was enough while the only question was "did the
// whole thing pass"; it is not enough now that the run makes CLAIMS about MECHANISM
// — that each wave's live bodies carry the numbers, gear and names the campaign
// declared, that each scripted death led back to a playable encounter, that what
// the party was given is what the delve says it gives.
//
// Two of its sections are the HARNESS acting rather than the delve behaving, and
// they are printed under their own headings so nobody has to work out which is
// which: `staged_removals` (every body the run took out of the delve by command,
// so it could go on reading what the kill drives) and the scripted deaths of
// `die_retry`.
//
// The report is written whenever DELVEWRIGHT_RUN_REPORT names a path; absent, the
// run behaves exactly as before (stderr only). Deterministic key order, so two
// runs of the same delve diff cleanly.

import { pursuitBinding, pursuitLine } from "./pursuit.ts";
import { createHash } from "node:crypto";
import { readFile, writeFile } from "node:fs/promises";
import type {
  DeathCase,
  DieRetryBinding,
  EncounterPhase,
  EncounterTier,
  FightAttribution,
  PerformedRest,
  ReengageObservation,
} from "./combat.ts";
import type { MusterVerdict } from "./muster.ts";
import type { StagedRemoval } from "./executor.ts";
import type { DeathLoopBinding, LethalCase } from "./death-loop.ts";
import type { CrushBinding, CrushCase } from "./crush-death.ts";
import type { ClassifiedDeath } from "./teardown.ts";
import { loadWindowSummary, type LoadWindowRecord } from "./load-window.ts";
import type { NamePreference } from "./executor.ts";
import type { ResourcePackVerdict } from "./resource-pack.ts";

/**
 * One planned encounter, and what the run established about it.
 *
 * `muster` is the measurement: what the live bodies said when they were read
 * against the declaration. `undefined` means the step never got as far as reading
 * them, which is a different fact from reading them and finding nothing wrong, and
 * the two must never share a row shape.
 *
 * `attribution` is who felled the bodies. The run stages the wave away with an
 * attributed blow precisely so that everything paying on a player's kill actually
 * fires; an `uncredited` body is one that fell to something else, and every
 * `on_kill`, countdown and declared drop was skipped for it.
 */
export interface EncounterReport {
  readonly encounter: string;
  readonly wave: string;
  readonly tier: EncounterTier;
  readonly phaseReached: EncounterPhase;
  readonly attribution: FightAttribution;
  readonly muster?: MusterVerdict;
  /** Declared facts the muster would have checked — the row's own binding count,
   * stated even when the muster never ran. */
  readonly declaredFacts: number;
}

/**
 * One enumerated branch, and what this run did about it (spec-0025 §3).
 *
 * `ran: false` is always accompanied by a `reason`: the spec's rule is that a
 * skipped branch is NAMED, never silent — a branch list that quietly omitted the
 * branches nobody walked would read exactly like full coverage.
 */
export interface BranchOutcome {
  readonly branch: string;
  readonly ran: boolean;
  /** Meaningful only when `ran`; a branch that did not run passed nothing. */
  readonly passed: boolean;
  /** Why it did not run. `undefined` only when it did. */
  readonly reason?: string;
  /** The executable path file walked, when one was. */
  readonly pathFile?: string;
  /** The per-branch chronicle the generation-time narrative review reads. */
  readonly chronicle: string;
  /** The chat lines that took the branching choices, when the branch ran. */
  readonly entryCommands: readonly string[];
  /** The endings the compiler proved fire on this branch. */
  readonly endings: readonly string[];
  /** spec-0108 §6.5: `<act>: mocked: <kind>` per act the run performed by mock. */
  readonly mocked?: readonly string[];
}

/** The ladder's labelled stages. */
export const STAGES = [
  "branch-run",
  "critical-path",
  "pursuit",
  "die-retry",
  "death-loop",
  "crush-death",
  "party",
] as const;
export type StageName = (typeof STAGES)[number];

/**
 * Where a run was when the HARNESS itself died — a labelled stage, or one of the
 * two phases that precede every stage.
 */
export type CrashStage = StageName | "startup" | "connect";

/**
 * The harness crashed: an exception or a promise rejection nobody was listening
 * for took the process down, rather than a step failing.
 *
 * This is a distinct OUTCOME, not a red stage, and the difference is the whole
 * point of recording it. A red stage is a verdict on the delve — a step the bot
 * could not complete, a fight that killed it, a retry loop that did not hold. A
 * crash is a verdict on the harness: the run never reached a verdict at all, and
 * nothing in it may be read as one. Before this existed the process simply exited
 * with no report, and `bot-1 exited with code 1` was indistinguishable from a
 * content failure to everyone downstream.
 */
export interface HarnessCrash {
  /** What the run was doing when it died. */
  readonly stage: CrashStage;
  /** The error's message (and name, when it has an informative one). */
  readonly reason: string;
}

/** One stage's outcome. `findings` are advisory; `failures` are why it went red. */
export interface StageResult {
  readonly stage: StageName;
  readonly ran: boolean;
  readonly passed: boolean;
  readonly findings: readonly string[];
  readonly failures: readonly string[];
}

/** The accumulating run report. */
export class RunReport {
  readonly campaignId: string;
  readonly difficulty: string;
  private readonly stages = new Map<StageName, StageResult>();
  private readonly staged: StagedRemoval[] = [];
  private readonly cases: DeathCase[] = [];
  private readonly muster: string[] = [];
  private readonly pulseStations: import("./pulse.ts").StationRecord[] = [];
  private readonly rides: import("./executor/ride.ts").RideRecord[] = [];
  /** The arrival notice's verdict (spec-0105 §5.3), when the build wrote a ledger. */
  private containerNotice: import("./containers.ts").NoticeVerdict | null = null;
  private readonly shotSubjects: import("./shot-subjects.ts").BodyRecord[] = [];
  private readonly encounters: EncounterReport[] = [];
  private readonly rests: PerformedRest[] = [];
  private readonly namedEntityDeaths: ClassifiedDeath[] = [];
  private branches: BranchOutcome[] | undefined;
  /** spec-0108 §6.3: what the bot read of the world the ending left. */
  private aftermath: import("./aftermath.ts").AftermathResult[] | undefined;
  private mocks: import("./mock.ts").MockResult[] = [];
  private plays: import("./play.ts").PlayResult[] = [];
  private censuses: import("./census.ts").CensusResult[] = [];
  private shots: { trigger: string; arrows: number }[] = [];
  private branchTier: string | undefined;
  private drivenBranch: string | undefined;
  /** Every walk into a lethal volume, and what the stage examined. */
  private readonly lethalCases: LethalCase[] = [];
  private deathLoopBinding: DeathLoopBinding | undefined;
  private crushBinding: CrushBinding | undefined;
  private readonly crushCases: CrushCase[] = [];
  /** What the die-retry stage examined — recorded on EVERY run, zero included. */
  private dieRetryBinding: DieRetryBinding | undefined;
  /** Set only when the harness itself died; `null` in the artifact otherwise. */
  private harnessCrash: HarnessCrash | undefined;
  /** spec-0029: the name-preference binding, zero until the run records one. */
  private namePreference: NamePreference = {
    decisions: 0,
    withUsableName: 0,
    candidates: 0,
    namedCandidates: 0,
  };

  private loadWindows: LoadWindowRecord[] = [];
  /** spec-0084 §11: what the server pushed and whether it is the build's pack. */
  private resourcePack: ResourcePackVerdict | undefined;
  /** spec-0101 §5.4: what the walk found about the record's watching bodies. */
  private cueBinding:
    | (import("./cues.ts").CueBinding & {
        line: string;
        verdicts: readonly import("./cues.ts").CueVerdict[];
      })
    | undefined;
  private journalBinding:
    | (import("./journal.ts").JournalBinding & {
        line: string;
        verdicts: readonly import("./journal.ts").JournalVerdict[];
      })
    | undefined;
  /** spec-0132 §5: the pursuit leg's binding and every pursued step's row. */
  private pursuit:
    | {
        binding: import("./pursuit.ts").PursuitBinding;
        line: string;
        steps: readonly {
          record: import("./pursuit.ts").PursuitStepRecord;
          verdict: import("./pursuit.ts").PursuitVerdict;
        }[];
      }
    | undefined;
  private watchBinding:
    | { inRecord: number; withinReach: number; asserted: number; judgements: number; line: string }
    | undefined;

  /** The party run's record (spec-0141 §6); absent on a run walked alone. */
  private party: Record<string, unknown> | undefined;

  constructor(campaignId: string, difficulty: string) {
    this.campaignId = campaignId;
    this.difficulty = difficulty;
  }

  stage(result: StageResult): void {
    this.stages.set(result.stage, result);
  }

  /**
   * Record that the harness died. First writer wins: the reason that took the
   * process down is the one worth reading, and a cascade of follow-on rejections
   * must not overwrite it.
   */
  /**
   * Add failures to a stage row already recorded — for a judgement made over the
   * whole run (a load window) that belongs to the stage it happened in. A stage
   * with no row yet is not invented: the failures go to the critical path, the
   * stage every run has.
   */
  appendFailures(stage: StageName, failures: readonly string[]): void {
    if (failures.length === 0) return;
    const target = this.stages.has(stage) ? stage : "critical-path";
    const row = this.stages.get(target);
    if (!row) throw new Error(`no ${target} row to append ${failures.length} failure(s) to`);
    this.stages.set(target, { ...row, failures: [...row.failures, ...failures] });
  }

  /** Record what the bot read of the world the ending left (spec-0108 §6.3). */
  /**
   * Record every act the run performed by mock (spec-0108 §6.5): the report
   * says `mocked: <kind>` per act, with their count, so a mocked act is never
   * read as one a player's hand drove.
   */
  recordMocks(results: readonly import("./mock.ts").MockResult[]): void {
    this.mocks = [...results];
  }

  /**
   * Record every play the run was granted whole (spec-0147 §9). The report
   * states the count granted and the count performed — which is zero, in this
   * format, whatever the count granted: a granted play is never read as a pass
   * of its premise.
   */
  recordPlays(results: readonly import("./play.ts").PlayResult[]): void {
    this.plays = [...results];
  }

  /** spec-0134 §1/§2: the censuses performed and the shots that landed. */
  recordSmallSurfaces(
    censuses: readonly import("./census.ts").CensusResult[],
    shots: readonly { trigger: string; arrows: number }[],
  ): void {
    this.censuses = [...censuses];
    this.shots = [...shots];
  }

  recordAftermath(results: readonly import("./aftermath.ts").AftermathResult[]): void {
    this.aftermath = [...results];
  }

  recordHarnessCrash(crash: HarnessCrash): void {
    this.harnessCrash ??= crash;
  }

  /** The crash this run recorded, if any. */
  crash(): HarnessCrash | undefined {
    return this.harnessCrash;
  }

  /** Every body the HARNESS took out of the delve, and why. */
  recordStagedRemovals(entries: readonly StagedRemoval[]): void {
    this.staged.push(...entries);
  }

  recordCases(cases: readonly DeathCase[]): void {
    this.cases.push(...cases);
  }

  /** A declared fact the live bodies did not carry. */
  recordMusterFinding(finding: string): void {
    this.muster.push(finding);
  }

  /** Every framed body watched through its cutscene (spec-0110 §7). */
  recordShotSubjects(rows: readonly import("./shot-subjects.ts").BodyRecord[]): void {
    this.shotSubjects.push(...rows);
  }

  /** Every ride step's verdicts (spec-0135 §6). */
  recordRides(rows: readonly import("./executor/ride.ts").RideRecord[]): void {
    this.rides.push(...rows);
  }

  /** What every pulse station heard (spec-0102 §5.3). */
  recordPulseStations(stations: readonly import("./pulse.ts").StationRecord[]): void {
    this.pulseStations.push(...stations);
  }

  /** The arrival notice's verdict, with the sound packet as it arrived. */
  recordContainerNotice(verdict: import("./containers.ts").NoticeVerdict): void {
    this.containerNotice = verdict;
  }

  /** Everything the musters found, for the stage that owns them. */
  musterFindings(): readonly string[] {
    return this.muster;
  }

  recordEncounters(entries: readonly EncounterReport[]): void {
    this.encounters.push(...entries);
  }

  recordRests(entries: readonly PerformedRest[]): void {
    this.rests.push(...entries);
  }

  /**
   * Record every named-entity death this run observed, already classified
   * scripted-teardown vs combat (teardown.ts). The island run's report surfaced
   * five such deaths with no way to tell which two were the compiler's
   * `despawn-actor` vanishes and which three were real losses — this array is
   * the fix: reclassified, never suppressed, so both kinds stay visible.
   */
  recordNamedEntityDeaths(entries: readonly ClassifiedDeath[]): void {
    this.namedEntityDeaths.push(...entries);
  }

  /**
   * Record the branch tier and every enumerated branch's outcome (spec-0025 §3).
   *
   * Called only for a build that HAS a branch plan, so a campaign with no declared
   * fork produces exactly the report it produced before — no empty section that
   * would have to be read as "no branches" rather than "no branch machinery".
   */
  /**
   * Record the death loop: every walk into a lethal volume, and the binding count
   * of what was examined.
   *
   * The binding is recorded even when it is all zeros — especially then. This is
   * the one mechanic a souls-shaped delve is entirely made of, and a stage that
   * examined nothing must be legible as such from the artifact alone rather than
   * inferred from an empty case list.
   */
  /**
   * Record what the crush stage walked: every declared crush gate's death, the
   * denominator beside it, and each case's respawn against the governing seat.
   */
  recordCrush(binding: CrushBinding, cases: readonly CrushCase[]): void {
    this.crushBinding = binding;
    this.crushCases.push(...cases);
  }

  recordDeathLoop(binding: DeathLoopBinding, cases: readonly LethalCase[]): void {
    this.deathLoopBinding = binding;
    this.lethalCases.push(...cases);
  }

  /**
   * Record what the die-retry stage examined (playtest-methodology rule 1).
   *
   * Recorded on every run, including — especially — a run where it is all zeros.
   * The stage's per-encounter arithmetic runs over an already-emptied list when
   * every encounter is excluded for want of a governing checkpoint, so it reports
   * `passed: true` having scripted no death at all; measured 2026-08-11, that is
   * the state of EVERY campaign and fixture in both repos. Without this a reader
   * has to notice an empty `die_retry` array to learn it.
   */
  recordDieRetryBinding(binding: DieRetryBinding): void {
    this.dieRetryBinding = binding;
  }

  /**
   * Record the same-type name-preference binding (spec-0029): how many
   * candidate-preference decisions the run made and how many had a usable name.
   *
   * i18n v2 emits an authored custom name as a translate component, so the
   * heuristic that prefers a body by its name reads a component rather than a
   * string. That weakens a preference, never an identity (`executor/wave.ts` says so),
   * but the spec requires the weakening be MEASURED: a run that made decisions
   * and found zero usable names is a finding, and a run that made none is an
   * unbound gate, which is also a finding.
   */
  recordNamePreference(binding: NamePreference): void {
    this.namePreference = binding;
  }

  /**
   * The watch binding (spec-0101 §5.4). Recorded on every run; written to the
   * artifact only when the record carries a watcher, so a delve that declares
   * none keeps the report it had.
   */
  recordWatch(binding: {
    inRecord: number;
    withinReach: number;
    asserted: number;
    judgements: number;
    line: string;
  }): void {
    this.watchBinding = binding;
  }

  /**
   * Record the pursuit leg (spec-0132 §5): every pursued step's record and
   * verdict, the binding over them with its denominator — the exported steps
   * walked — and the `pursuit` stage row, red on any failure. Recorded on every
   * run, zero included: a run walked beside no pursuer says so with its `<N>`.
   */
  recordPursuit(
    steps: readonly {
      record: import("./pursuit.ts").PursuitStepRecord;
      verdict: import("./pursuit.ts").PursuitVerdict;
    }[],
    walked: number,
  ): string {
    const binding = pursuitBinding(
      steps.map((s) => s.record),
      steps.map((s) => s.verdict.measurement),
      walked,
    );
    const line = pursuitLine(binding);
    this.pursuit = { binding, line, steps: [...steps] };
    const failures = steps.flatMap((s) => [...s.verdict.failures]);
    this.stage({
      stage: "pursuit",
      ran: true,
      passed: failures.length === 0,
      findings: [line],
      failures,
    });
    return line;
  }

  /** Where the engine's quest cues arrived, judged against the build's cue ledger. */
  recordCues(
    binding: import("./cues.ts").CueBinding & {
      line: string;
      verdicts: readonly import("./cues.ts").CueVerdict[];
    },
  ): void {
    this.cueBinding = binding;
  }

  /** What the journal showed at every quest start, judged against the build's ledger. */
  recordJournal(
    binding: import("./journal.ts").JournalBinding & {
      line: string;
      verdicts: readonly import("./journal.ts").JournalVerdict[];
    },
  ): void {
    this.journalBinding = binding;
  }

  /** What the party run established, beside its stage row. */
  recordParty(record: Record<string, unknown>): void {
    this.party = record;
  }

  /** The resource pack the client was sent, judged against the build's manifest. */
  recordResourcePack(verdict: ResourcePackVerdict): void {
    this.resourcePack = verdict;
  }

  /** Every stretch the server held the bot unhurtable, with what each absorbed. */
  recordLoadWindows(windows: readonly LoadWindowRecord[]): void {
    this.loadWindows = [...windows];
  }

  recordBranches(tier: string, driven: string | undefined, outcomes: readonly BranchOutcome[]): void {
    this.branchTier = tier;
    this.drivenBranch = driven;
    this.branches = [...outcomes];
  }

  /**
   * **Every stage that ran and did not pass, in ladder order — each one a red
   * run.** The one place a stage row reaches the exit code: `run.ts` fails the
   * run on any stage this returns, so a row the report writes as failed can never
   * sit beside an exit status of 0. A row with any failure listed is red whatever
   * its `passed` says; a stage that did not run is not red here (its row carries
   * the reason it did not).
   */
  redStages(): StageResult[] {
    return STAGES.map((s) => this.stages.get(s)).filter(
      (r): r is StageResult => r !== undefined && r.ran && (!r.passed || r.failures.length > 0),
    );
  }

  /** Every advisory the run produced, for the one-line stderr summary. */
  findings(): string[] {
    return [
      ...this.muster,
      ...[...this.stages.values()].flatMap((s) => [...s.findings]),
    ];
  }

  toJSON(): Record<string, unknown> {
    // spec-0025 §3: the branch set, what this run was answerable for, and what it
    // did about each branch. Present only when the build declares branches, so a
    // single-path delve's report is byte-identical to the pre-spec-0025 one.
    const branches =
      this.branches === undefined
        ? {}
        : {
            branches: {
              // The tier as the environment named it, so a reader can tell a
              // deliberate one-branch PR run from a release run that lost coverage.
              tier: this.branchTier ?? "all",
              // Which branch THIS session walked (one per world, by construction).
              driven: this.drivenBranch ?? null,
              outcomes: this.branches.map((b) => ({
                branch: b.branch,
                ran: b.ran,
                passed: b.ran && b.passed,
                reason: b.reason ?? null,
                path: b.pathFile ?? null,
                chronicle: b.chronicle,
                entry_commands: [...b.entryCommands],
                endings: [...b.endings],
                ...(b.mocked === undefined ? {} : { mocked: [...b.mocked], mocked_count: b.mocked.length }),
              })),
            },
          };
    // spec-0108 §6.3: present only when the path's ending leaves something to
    // read, so a report of a path without one is byte-identical.
    const aftermath =
      this.aftermath === undefined || this.aftermath.length === 0
        ? {}
        : {
            aftermath: this.aftermath.map((r) => ({
              path: r.path,
              verb: r.verb,
              status: r.status,
              detail: r.detail,
            })),
          };
    // spec-0108 §6.5: present only when the path performed an act by mock.
    const mocked =
      this.mocks.length === 0
        ? {}
        : {
            mocked: {
              count: this.mocks.length,
              acts: this.mocks.map((m) => ({
                act: m.act,
                mocked: m.kind,
                function: m.function,
                passed: m.passed,
                detail: m.detail,
              })),
            },
          };
    // spec-0147 §9: always stated, zero included — a run that granted no play
    // says so, and a run that granted one never says it performed one.
    const plays = {
      plays: {
        granted: this.plays.length,
        performed: 0,
        rows: this.plays.map((p) => ({
          play: p.play,
          premise: p.premise,
          for: p.for,
          granted: p.granted,
          performed: p.performed,
          steps: p.steps,
          granted_steps: p.grantedSteps,
          handed: [...p.handed],
          bare: [...p.bare],
          passed: p.passed,
          detail: p.detail,
        })),
      },
    };
    // spec-0134 §1/§2: present only when the path performed one.
    const counted = this.censuses.length === 0 ? {} : { census: this.censuses };
    const shot = this.shots.length === 0 ? {} : { shots: this.shots };
    const party = this.party === undefined ? {} : { party: this.party };
    return {
      version: 1,
      campaign_id: this.campaignId,
      ...branches,
      ...aftermath,
      ...mocked,
      ...plays,
      ...counted,
      ...shot,
      ...party,
      // The difficulty the run was verified AT: spec-0023 §3 proves orchestration
      // end-to-end at the SHIPPED difficulty, so the number it ran under belongs
      // in the artifact next to the assists that made it survivable.
      difficulty: this.difficulty,
      // The harness's own failure, named as such. `null` on every run that
      // reached a verdict — which is what makes a non-null value legible: the
      // stages below it are whatever the run had established when the process
      // died, and NONE of them is a verdict on the delve.
      harness_crash:
        this.harnessCrash === undefined
          ? null
          : { stage: this.harnessCrash.stage, reason: this.harnessCrash.reason },
      stages: STAGES.filter((s) => this.stages.has(s)).map((s) => {
        const r = this.stages.get(s)!;
        return {
          stage: r.stage,
          ran: r.ran,
          passed: r.passed,
          findings: [...r.findings],
          failures: [...r.failures],
        };
      }),
      // Every stretch after a join or a respawn in which the server would not let
      // the bot be hurt, what closed it, and every damage event it absorbed.
      load_windows: loadWindowSummary(this.loadWindows),
      // spec-0084 §11: every pack the server pushed — its URL, the SHA-1 it was
      // sent with and the SHA-1 of the bytes downloaded from it — beside the
      // build's own `resource_pack_sha1`. `null` when the run did not judge it.
      resource_pack:
        this.resourcePack === undefined
          ? null
          : {
              manifest_sha1: this.resourcePack.manifestSha1 ?? null,
              pushes: this.resourcePack.pushes.map((p) => ({
                url: p.url,
                pushed_sha1: p.hash,
                downloaded_sha1: p.downloadedSha1 ?? null,
                result: p.result ?? null,
                error: p.error ?? null,
              })),
              failures: [...this.resourcePack.failures],
            },
      // The bonfires the bot actually RESTED at. A bonfire only
      // arms an affordance; the respawn point moves when the party rests, so this
      // list is what makes every `at_checkpoint` below mean anything.
      rests: this.rests.map((r) => ({
        bonfire: r.bonfire,
        anchor: r.anchor,
        pos: [...r.pos],
        step: r.step,
      })),
      // Every NAMED entity death this run observed, classified `scripted_teardown`
      // (a `despawn-actor style: vanish` reads as an ordinary death on purpose — see
      // teardown.ts) or `combat` (everything else). Reclassified, never dropped: a
      // reader must be able to tell the two apart at a glance without re-deriving it
      // from raw Y coordinates themselves.
      named_entity_deaths: this.namedEntityDeaths.map((d) => ({
        name: d.name,
        entity_id: d.entityId,
        position: [...d.position],
        kind: d.kind,
      })),
      // Every encounter the compiler put in the plan, what the muster read off its
      // live bodies, and how far the step got. `declared_facts` is the row's own
      // binding count and is stated even when `muster` is null: a wave the run
      // never reached must not read like a wave that was read and found sound.
      encounters: this.encounters.map((e) => ({
        encounter: e.encounter,
        wave: e.wave,
        tier: e.tier,
        phase_reached: e.phaseReached,
        declared_facts: e.declaredFacts,
        attribution:
          e.attribution.kind === "measured"
            ? {
                bodies: e.attribution.bodies,
                standing: e.attribution.standing,
                credited: e.attribution.credited,
                uncredited: e.attribution.uncredited,
              }
            : { unattributed: e.attribution.reason },
        // What the live bodies said. `null` is "never read", never "nothing
        // wrong"; `findings: []` beside a non-zero `checked` is the pass.
        muster: e.muster
          ? {
              checked: e.muster.checked,
              bodies_read: e.muster.read,
              bodies_declared: e.muster.declared,
              matched: e.muster.matched,
              failures: [...e.muster.failures],
              findings: [...e.muster.findings],
            }
          : null,
      })),
      // Every body the HARNESS took out of the delve, and why.
      //
      // Under its own heading because it is the one part of this artifact that is
      // not the delve behaving. The ladder does not fight: at a combat step it
      // reads the wave and then removes it, credited to the bot, so the run can go
      // on to the wiring the kill drives. A reader must never have to work out
      // whether a body fell to the campaign's own machinery or to this.
      staged_removals: this.staged.map((r) => ({
        kind: r.kind,
        why: r.why,
        performed: r.performed,
        detail: r.detail ?? null,
      })),
      // spec-0029 name-preference binding. `unbound` is stated explicitly so a
      // run that never exercised the preference cannot read as one that
      // exercised it successfully — a green gate that binds to nothing is
      // vacuous, not a pass (CLAUDE.md).
      name_preference: {
        decisions: this.namePreference.decisions,
        with_usable_name: this.namePreference.withUsableName,
        candidates: this.namePreference.candidates,
        named_candidates: this.namePreference.namedCandidates,
        unbound: this.namePreference.decisions === 0,
      },
      // The death loop, the one mechanic a PackTest can never witness
      // (a fake player is permanently undamageable, measured twice). Every field
      // is an OBSERVATION: the ledger before and after, the position the player
      // came back at, the position the marker really stood at. `null` means the
      // run never got far enough to look, which is deliberately distinct from a
      // value that was looked at and found wrong.
      //
      // The binding is stated first and always, including all zeros: a stage that
      // entered no volume examined nothing, and rule 1 makes that a finding rather
      // than a pass.
      // The crush deaths walked, over the crush gates the build declares.
      crush_deaths: {
        binding:
          this.crushBinding === undefined
            ? null
            : {
                declared: this.crushBinding.declared,
                entered: this.crushBinding.entered,
                deaths_walked: this.crushBinding.deathsWalked,
                respawns_at_governing: this.crushBinding.respawnsAtGoverning,
                not_live: this.crushBinding.notLive,
              },
        cases: this.crushCases.map((t) => ({
          gate: t.gate,
          at: t.at,
          boundary: t.boundary,
          named_boundary: t.named ?? null,
          mouth: t.approach?.mouth ?? null,
          stand: t.approach?.stand ?? null,
          entered_region: t.enteredRegion,
          died: t.died,
          death_pos: t.deathPos ?? null,
          credited: t.credited,
          respawn_pos: t.respawnPos ?? null,
          respawn_seat: t.respawnSeat ?? null,
          expected_seats: [...t.expectedSeats],
          respawned_at_governing: t.respawnedAtGoverning,
          not_live_at_case: t.notLiveAtCase ?? null,
          abandoned: t.abandoned ?? null,
        })),
      },
      death_loop: {
        binding:
          this.deathLoopBinding === undefined
            ? null
            : {
                declared_volumes: this.deathLoopBinding.declaredVolumes,
                volumes_entered: this.deathLoopBinding.volumesEntered,
                deaths_observed: this.deathLoopBinding.deathsObserved,
                stakes_examined: this.deathLoopBinding.stakesExamined,
                // The denominator every datum count is read against.
                datums_promised: this.deathLoopBinding.datumsPromised,
                // Places examined and DATUMS examined are different numbers: a
                // death that forfeits four datums leaves one place, so a run
                // reporting one of each has asserted a quarter of the promise.
                datums_examined: this.deathLoopBinding.datumsExamined,
                // …of which the campaign's own gate said this death KEEPS these:
                // each is asserted unchanged across the death, not forfeited.
                datums_kept: this.deathLoopBinding.datumsKept,
                // Forfeited datums read across death, walk back and collection —
                // the recovery half's own count; zero is a finding.
                forfeits_examined: this.deathLoopBinding.forfeitsExamined,
                seats_matched: this.deathLoopBinding.seatsMatched,
                walks_back: this.deathLoopBinding.walksBack,
                // spec-0088: volumes live from a story stage, and how many read
                // live when their case opened — a staged volume shut at case
                // was not exercised.
                staged_volumes: this.deathLoopBinding.stagedVolumes,
                staged_live_at_case: this.deathLoopBinding.stagedLiveAtCase,
                unbound: this.deathLoopBinding.deathsObserved === 0,
              },
        cases: this.lethalCases.map((t) => ({
          volume: t.volume,
          entry_cell: [...t.entryCell],
          // One row per datum this death forfeits, because a death that takes four
          // things promises four things and leaves them all at one place.
          wagers: t.wagers.map((w) => ({
            stake: w.stake,
            objective: w.objective,
            // Whether the death forfeits it (its `on_death` gate read open) or
            // keeps it (read shut, with the term that shut it).
            forfeits: w.forfeits,
            kept_because: w.keptBecause ?? null,
            balance_before: w.balanceBefore ?? null,
            balance_after_death: w.balanceAfterDeath ?? null,
            // Computed from the DECLARED forfeit rule and the gate the server
            // answered, never from the emission.
            expected_forfeit: w.expectedForfeit ?? null,
            balance_after_collect: w.balanceAfterCollect ?? null,
          })),
          died: t.died,
          death_pos: t.deathPos ?? null,
          // The volume's OWN promised line, seen by the player it was about.
          wording_seen: t.wordingSeen,
          respawn_pos: t.respawnPos ?? null,
          respawn_seat: t.respawnSeat ?? null,
          // Where the compile-time placement table said the stake would be.
          expected_anchor: t.expectedAnchor ?? null,
          marker_pos: t.markerPos ?? null,
          // How many markers stood there. One death leaves ONE place; a second box
          // at the same cell is a ray-pick tie the client resolves by iteration
          // order, which no "the nearest interaction" reading could ever state.
          markers_found: t.markersFound,
          walked_back: t.walkedBack,
          // Packets SENT in one event-loop turn, not collections adjudicated: a
          // client cannot observe how many the server resolved in one tick, and
          // vanilla's once-per-tick advancement grant usually absorbs the second.
          // The claim is the outcome below, never this count.
          collect_clicks_sent: t.collectClicks,
          marker_retired: t.markerRetired,
          abandoned: t.abandoned ?? null,
          approach_failure: t.approachFailure ?? null,
          walk_back_failure: t.walkBackFailure ?? null,
          not_live_at_case: t.notLiveAtCase ?? null,
          dealt_by_content: t.dealtByContent ?? null,
        })),
      },
      // What the die-retry stage EXAMINED, beside what it found. `unbound: true`
      // means zero scripted deaths were taken, whatever the stage's `passed` says
      // — the two are different questions and only this one answers "was anything
      // about dying looked at".
      // spec-0132 §5: the pursuit leg — what it judged and over what, and per
      // pursued step what was read, beside its verdict.
      ...(this.pursuit === undefined
        ? {}
        : {
            pursuit: {
              line: this.pursuit.line,
              pursued_steps: this.pursuit.binding.pursued,
              walked_steps: this.pursuit.binding.walked,
              pursuers: this.pursuit.binding.pursuers,
              readings: this.pursuit.binding.readings,
              closest_approach: this.pursuit.binding.closestApproach ?? null,
              deaths: this.pursuit.binding.deaths,
              steps: this.pursuit.steps.map(({ record, verdict }) => ({
                step: record.step,
                label: record.label,
                pursuers: record.pursuers.map((p) => p.actor),
                readings: record.readings.length,
                died: record.died?.attacker ?? null,
                staged: record.staged,
                restored: record.restored,
                refusals: [...record.refusals],
                closest_approach: verdict.measurement.closestApproach ?? null,
                displacement: verdict.measurement.displacement,
                lowest_health: verdict.measurement.lowestHealth ?? null,
                failures: [...verdict.failures],
              })),
            },
          }),
      ...(this.watchBinding !== undefined && this.watchBinding.inRecord > 0
        ? {
            watch_binding: {
              in_record: this.watchBinding.inRecord,
              within_reach: this.watchBinding.withinReach,
              asserted: this.watchBinding.asserted,
              judgements: this.watchBinding.judgements,
              line: this.watchBinding.line,
            },
          }
        : {}),
      cue_binding:
        this.cueBinding === undefined
          ? null
          : {
              objectives: this.cueBinding.objectives,
              owed: this.cueBinding.owed,
              arrived: this.cueBinding.arrived,
              beyond_range: this.cueBinding.beyondRange,
              unclaimed: this.cueBinding.unclaimed,
              unclaimed_at_bot: this.cueBinding.unclaimedAtBot,
              line: this.cueBinding.line,
              verdicts: this.cueBinding.verdicts.map((v) => ({
                kind: v.kind,
                token: v.token,
                sound: v.sound,
                heard: v.heard && [...v.heard],
                bot: v.bot && [...v.bot],
                held: v.held,
                held_at: v.heldAt && [...v.heldAt],
                from_spawn: v.fromSpawn,
                ok: v.ok,
                detail: v.detail,
              })),
            },
      journal_binding:
        this.journalBinding === undefined
          ? null
          : {
              quests: this.journalBinding.quests,
              owing: this.journalBinding.owing,
              started: this.journalBinding.started,
              judged: this.journalBinding.judged,
              shown: this.journalBinding.shown,
              missing: this.journalBinding.missing,
              done_before_read: this.journalBinding.doneBeforeRead,
              baked: this.journalBinding.baked,
              gated: this.journalBinding.gated,
              held_at_start: this.journalBinding.heldAtStart,
              still_held: this.journalBinding.stillHeld,
              line: this.journalBinding.line,
              verdicts: this.journalBinding.verdicts.map((v) => ({ ...v })),
            },
      die_retry_binding:
        this.dieRetryBinding === undefined
          ? null
          : {
              declared_encounters: this.dieRetryBinding.declared,
              engaged: this.dieRetryBinding.engaged,
              deaths_scripted: this.dieRetryBinding.deathsScripted,
              cases_completed: this.dieRetryBinding.casesCompleted,
              skipped_unarmed_checkpoint: this.dieRetryBinding.skippedUnarmed,
              skipped_unholdable: this.dieRetryBinding.skippedUnholdable,
              held: this.dieRetryBinding.held,
              unbound: this.dieRetryBinding.unbound,
              reason: this.dieRetryBinding.reason ?? null,
            },
      die_retry: this.cases.map((t) => ({
        encounter: t.encounter,
        wave: t.wave,
        attempt: t.attempt,
        phase: t.phase,
        // What was waiting at the end of the loop: `re-engaged`,
        // `cleared-before-retry` (both passes), `stranded` (a soft lock) or
        // `unproven` (the loop never got into a position to look).
        outcome: t.outcome,
        cause: t.cause ?? null,
        // MEASURED, never planned: the bot's own position read the moment the
        // respawn settled, before anything else could move it.
        // `at_checkpoint` is derived from it and from nothing else.
        respawn_pos: t.respawnPos ?? null,
        at_checkpoint: t.atCheckpoint,
        kit_kept: t.kitKept,
        returned: t.returned,
        // Why the walk back did not arrive — and whether it ended in a death,
        // which says nothing about the route — or null when it arrived.
        return_failure: t.returnFailure
          ? { killed: t.returnFailure.killed, detail: t.returnFailure.detail }
          : null,
        // Observed ONLY when `returned`. A case that never walked back reports
        // `re_engaged: false`, `reengage: null` and `outcome: "unproven"` — it did
        // not look, which is not the same as looking and finding nothing.
        re_engaged: t.reEngaged,
        objective_complete: t.objectiveComplete,
        reseats_on_rest: t.reseats,
        // What the settled probe actually saw. `settle_ms` is the reading key for
        // a `present: 0`: a probe that answered instantly saw an empty room, one
        // that spent its whole budget waited for a room that never filled.
        // The census the moment the re-seat landed — what re-seat fidelity is
        // judged on. `null` for a wave that does not re-seat on rest.
        reseat: observationJson(t.reseat),
        reengage: observationJson(t.reengage),
        objectives_intact: t.objectivesIntact,
        lost_objectives: [...t.lostObjectives],
        // A case the run abandoned half-way is still IN this array — that is the
        // point of recording on death — so every entry says whether its loop
        // actually reached a verdict.
        completed: t.completed,
        aborted_with: t.abortedWith ?? null,
      })),
      // Every declared fact the live bodies did not carry, across every wave the
      // run read. Empty beside a non-zero `declared_facts` is the pass; empty
      // beside zero is a build the muster could not bind to.
      muster_findings: [...this.muster],
      // Every pulse station the walk stood at (spec-0102 §5.3), with the beats
      // it heard; empty for a build that declares no pulse or stations none.
      pulse_stations: this.pulseStations.map((s) => ({ ...s, cell: [...s.cell] })),
      // Every ride (spec-0135 §6): the vehicle, its kind, the medium, the
      // distance reported and the distance the server saw, where the rider
      // arrived and the cell left at; empty for a path that rides nothing.
      rides: this.rides.map((r) => ({
        vehicle: r.vehicle,
        kind: r.kind,
        medium_cells: r.mediumCells,
        reported: r.reported,
        server_seen: r.serverSeen,
        seat: r.seat === null ? null : [...r.seat],
        leave: [...r.leave],
        left: r.left,
        passed: r.passed,
        ...(r.why === undefined ? {} : { why: r.why }),
      })),
      // The arrival notice (spec-0105 §5.3): its verdict and the sound packet
      // as it arrived — name and position — or null when no ledger was read or
      // no class was selected.
      container_notice:
        this.containerNotice === null
          ? null
          : {
              declared: this.containerNotice.declared,
              ok: this.containerNotice.ok,
              detail: this.containerNotice.detail,
              sound: this.containerNotice.sound
                ? { name: this.containerNotice.sound.name, pos: [...this.containerNotice.sound.pos] }
                : null,
            },
      // Every body a cutscene shot framed (spec-0110 §7): whether it was
      // spawned to the bot by the shot's first tick and stayed through the
      // shot, the shot's ticks no reading decided, and whether the body's
      // chunk had been sent by the tick before the shot (`null`: undecided).
      // Empty for a build whose shots frame no body.
      shot_subjects: this.shotSubjects.map((r) => ({
        cutscene: r.cutscene,
        shot: r.shot,
        subject: r.subject,
        entity: r.entity,
        spawned_before: r.spawnedBefore,
        spawned_through: r.spawnedThrough,
        unplaced_ticks: r.unplacedTicks,
        chunk_sent: r.chunkSent,
      })),
    };
  }
}

/** One census observation as the report writes it. */
function observationJson(o: ReengageObservation | undefined): Record<string, unknown> | null {
  if (o === undefined) return null;
  return {
    present: o.present,
    declared: o.declared,
    carried_over: o.carriedOver,
    health_readable: o.healthReadable,
    damaged: o.damaged,
    // The count half's correction, stated beside the count it corrects.
    credited: o.credited,
    nearest_blocks: o.nearest ?? null,
    farthest_blocks: o.farthest ?? null,
    settle_ms: o.settleMs,
  };
}

/** Where to write the report, or `undefined` to write none. */
export function reportPathFromEnv(env = process.env): string | undefined {
  const raw = env["DELVEWRIGHT_RUN_REPORT"];
  return raw !== undefined && raw.length > 0 ? raw : undefined;
}

/**
 * **Which build this run walked**: the sha256 of the build's `manifest.json`
 * (`DELVEWRIGHT_MANIFEST`), the compiler's index over the whole output tree and
 * the same fingerprint the staging gate stamps into its admission token. A
 * verdict carries the identity of what it judged, so a green run cannot be
 * presented for another tree (`tools/creator/staging-gate.py --run-report`).
 * `null` when no manifest is named or it cannot be read — which the staging
 * gate refuses as a run of no identifiable build.
 */
export async function buildIdentity(
  env = process.env,
): Promise<{ manifest: string | null; manifest_sha256: string | null }> {
  const manifest = env["DELVEWRIGHT_MANIFEST"];
  if (manifest === undefined || manifest.length === 0) {
    return { manifest: null, manifest_sha256: null };
  }
  try {
    const bytes = await readFile(manifest);
    return { manifest, manifest_sha256: createHash("sha256").update(bytes).digest("hex") };
  } catch {
    return { manifest, manifest_sha256: null };
  }
}

export async function writeRunReport(
  path: string,
  report: RunReport,
  env = process.env,
): Promise<void> {
  const doc = { ...report.toJSON(), build: await buildIdentity(env) };
  await writeFile(path, `${JSON.stringify(doc, null, 2)}\n`, "utf8");
}

/** The error a run with red stages ends on: every red stage, with its failures. */
export function redRunMessage(red: readonly StageResult[]): string {
  return red
    .map(
      (r) =>
        `${r.stage} stage FAILED (${r.failures.length} finding(s))` +
        (r.failures.length > 0 ? `:\n${r.failures.map((f) => `  ${f}`).join("\n")}` : ""),
    )
    .join("\n");
}
