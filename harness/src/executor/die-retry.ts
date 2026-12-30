// MineflayerExecutor: die-retry: dying to a wave and meeting it again.

import type { KillStep } from "../critical-path.ts";
import { BotDeathError } from "../death.ts";
import {
  CONTROLLED_GAMEMODE,
  deathPhases,
  checkpointPrecondition,
  retryHold,
  retryHoldCommands,
  retryHeldCount,
  retryReleaseCommands,
  RETRY_HELD_COUNT_COMMANDS,
  observationOf,
  openCase,
  describeStanding,
  respawnedAtEncounterSeat,
  retryOutcome,
  scriptedDeathCommand,
  scriptedDeathRefusal,
  type DeathCase,
  type Encounter,
  type ReengageObservation,
  type RunBack,
} from "../combat.ts";
import { delay } from "./connection.ts";
import { isRejection } from "../rejection.ts";
import { CUTSCENE_POLL_MS } from "./cutscene.ts";
import { RESPAWN_PROTECTION_TICKS, serverAge, RESPAWN_TIMEOUT_MS } from "./death.ts";
import { REACH_POLL_MS } from "./walk.ts";
import { CENSUS_TIMEOUT_MS } from "./wave.ts";
import type { MineflayerExecutor } from "../executor.ts";

/**
 * How often the server sends its world age (`update_time`): every 20 ticks. The
 * age the bot holds may be this far behind the server's, so the window is counted
 * from a reading that may be this far stale.
 */
const TIME_PACKET_TICKS = 20;

/** Bound on the respawn-protection wait, however slowly the server ticks. */
export const RESPAWN_PROTECTION_TIMEOUT_MS = 15_000;

/**
 * How long the die-retry re-engage probe waits for the encounter to show itself
 * before concluding nothing is there.
 *
 * The probe used to be ONE instantaneous sample taken the moment the walk back
 * resolved, and that is a sampling bug, not an observation: a client learns about
 * an entity when the server sends it, which takes ticks after arrival —
 * `fightWave` has always slept a second on arrival for exactly this reason. On
 * nobodys-cave-island r14 three demonstrably-alive drowned (feral, follow_range
 * 48, wandered off the anchor after killing the bot) read as "no hostile was
 * there to fight" and reddened both cases of a healthy encounter.
 *
 * Generous on purpose, and it costs nothing on a healthy run: the probe returns
 * the instant the declared wave is standing. The probe asks the SERVER, by tag,
 * so what it settles on is the wave itself — client tracking range does not bound
 * the answer, and nothing standing nearby can enter it.
 */
export const REENGAGE_SETTLE_MS = 6_000;

/**
 * How long the re-seat census may settle ({@link Executor.awaitReseat}). The
 * re-seat lands one server tick after the respawn; this only has to outlast the
 * census round-trips around that tick, and stays far below any walk back, so no
 * harm a re-seated wave takes on its own can land inside it.
 */
const RESEAT_SETTLE_MS = 3_000;

/**
 * How often a held case takes the bodies the story seated since its last
 * turn ({@link methods.beginRetryHold}): one second, twenty ticks — a body
 * seated inside it walks for at most that long before it is held.
 */
export const RETRY_HOLD_PERIOD_MS = 1_000;

/** A hold in force: its re-hold loop and the first refusal that loop met. */
export interface RetryHolding {
  stop: boolean;
  refused: string | undefined;
  loop: Promise<void>;
}

/** The executor's methods this file holds; `executor.ts` installs them on its prototype. */
export const methods = {
  /** Every scripted death of the die-retry stage — including the ones whose loop
   * the run abandoned half-way, which is the whole point of recording on death. */
  deathCases(this: MineflayerExecutor): readonly DeathCase[] {
    return this.cases;
  },

  /** Waves the die-retry stage entered. A wave here with no completed case is an
   * unproven retry loop, not a silent pass. */
  dieRetryEngagements(this: MineflayerExecutor): ReadonlySet<string> {
    return this.dieRetryEngaged;
  },

  /** The run-backs this run fought, in order. */
  runBacks(this: MineflayerExecutor): readonly RunBack[] {
    return this.runBacksFought;
  },

  /**
   * The die-retry ladder stage for one encounter (spec-0023 §1): the load-bearing
   * combat proof. In a souls delve the sacred property is not winning — it is that
   * dying is always SAFE. So the harness deliberately dies to each mandatory
   * encounter and proves the whole loop: death → respawn at the governing
   * checkpoint → the route back is walkable → the encounter re-engages → and no
   * completed objective was lost on the way.
   */
  async dieRetryAt(this: MineflayerExecutor, step: KillStep, enc: Encounter): Promise<void> {
    const bot = this.requireBot();
    // Recorded BEFORE the approach walk: from here on, silence about this
    // encounter is a finding. `dieRetryCoverageFailures` turns an engagement with
    // no completed case into a red stage, so a run that dies on the way in can
    // never report a passed die-retry.
    // PRECONDITION: the loop this stage proves is
    // "death → respawn at the governing checkpoint → walk back". Where that
    // checkpoint exists but was never ARMED (a bonfire the route walked past),
    // every measurement below would describe the harness's own gap rather than
    // the delve: take NO death, and red. Where the campaign fires no checkpoint
    // before this fight, the respawn is the world spawn and the loop is proven
    // from there.
    const precondition = checkpointPrecondition(
      enc,
      this.restSteps,
      this.restedBonfires,
      this.currentStep,
    );
    if (precondition !== undefined) {
      this.preconditionFindings.push(precondition.finding);
      this.preconditionWaves.add(enc.wave);
      process.stderr.write(`[die-retry] ${precondition.finding}\n`);
      return;
    }
    // The run stays in the world it is judged against: where the compiler shows
    // the fight's own bodies may fire a story trigger this world never performs,
    // the case holds still every body a census may count among them
    // (`retryHold`). One it cannot hold is a case it cannot take: red.
    const hold = retryHold(enc.wave, step.unattended, this.requireStoryBodies());
    if (hold?.kind === "unholdable") {
      this.unholdableFindings.push(hold.finding);
      this.preconditionWaves.add(enc.wave);
      process.stderr.write(`[die-retry] ${hold.finding}\n`);
      return;
    }
    this.dieRetryEngaged.add(enc.wave);
    // The approach walks the bot to within 3 blocks of a LIVE encounter. Anything
    // that hits it on the way is staged away by the damage handlers — the stage
    // asks "is dying safe here", not "can this bot survive the walk in", and a bot
    // cut down before it can script its first death answers neither.
    for (let attempt = 1; ; attempt += 1) {
      try {
        await this.walkTo(step.pos, 3, `die-retry approach ${step.wave}`, step.sneak);
        break;
      } catch (err) {
        // A death on the way in is not a verdict on the retry loop, and it is not
        // one this stage may be stopped by: the encounter is live and lethal
        // BECAUSE that is what is being proved safe. Recover and walk it again,
        // twice at most, then let the case record the abort.
        if (!(err instanceof BotDeathError) || attempt >= 3) throw err;
        process.stderr.write(
          `[die-retry] the approach to ${step.wave} ended in a death; recovering and walking ` +
            `it again (attempt ${attempt + 1} of 3)\n`,
        );
        await this.respawnAndRearm();
      }
    }
    const phases = deathPhases();
    // The hold stands from before the first scripted death to the case's end,
    // however it ends: every body a census may count stays where it stood, and
    // one the story seats while the case runs is taken at the next period.
    const holding = hold === undefined ? undefined : await this.beginRetryHold(enc.wave, hold.triggers, hold.selects);
    try {
      for (const [i, phase] of phases.entries()) {
        const attempt = i + 1;
        // A death still latched from the last loop (the bot was killed for real on
        // the way back) would make the next scripted death resolve instantly and
        // credit a case that never happened. Clear it first, honestly.
        if (this.death) {
          process.stderr.write(
            `[die-retry] an unscripted death is still pending — recovering from it and walking ` +
              `back to the fight before taking the next scripted one\n`,
          );
          await this.respawnAndRearm();
          // The respawn put the bot at the checkpoint. A death scripted THERE is not a
          // death at this encounter, and the case would measure the checkpoint.
          await this.walkTo(step.pos, 3, `die-retry re-approach ${step.wave}`, step.sneak);
        }
        // "mid-fight" is a state of the WAVE, not of the bot: bodies below their own
        // `max_health`, which a faithful re-seat must replace. One attributed point
        // of damage to every body puts the wave in exactly that state, with no
        // fencing in it — and, unlike a traded exchange, it does so deterministically
        // and without ever risking the unscripted death that would credit this case
        // to a life the harness never opened.
        if (phase === "mid-fight") {
          await this.chipWave(enc);
          if (this.death) {
            process.stderr.write(
              `[die-retry] the wave killed the bot while it stood there — recovering before ` +
                `taking the scripted death, so the death this case records is the one it asked for\n`,
            );
            await this.respawnAndRearm();
            await this.walkTo(step.pos, 3, `die-retry re-approach ${step.wave}`, step.sneak);
          }
        }
        const before = new Set(this.completedObjectives.keys());
        // BRAND the mobs this life fought. A re-seat must replace every
        // one of them; a mob still wearing the brand in the next life IS the chipped
        // survivor a faithful re-seat forbids. The stamp rides the wave's
        // own tag, so it can only ever land on this wave — the mistake the previous
        // id-based baseline made, which branded whatever the client happened to be
        // tracking.
        this.brandWave(enc);
        process.stderr.write(
          `[die-retry] ${step.wave} death ${attempt}/${phases.length} (${phase})\n`,
        );
        // The record exists from the moment the harness commits to dying. Everything
        // below MUTATES it, so however the run ends the artifact still says a death
        // was taken here and what was (and was not) learned from it.
        const deathCase = openCase(enc, attempt, phase);
        this.cases.push(deathCase);
        try {
          // A cutscene cannot be allowed to eat this death. The encounter's own
          // objective completion may start one, and a cutscene's first act is
          // `gamemode spectator @a` — so a trade that finished the wave hands the
          // next scripted death an invulnerable body, `/damage` does nothing, and
          // the stage used to report that as a missing op.
          await this.awaitControlForScriptedDeath(step, enc);
          await this.awaitRespawnProtection(enc);
          const seq = this.deathSeq;
          // What the bot carries INTO the death — the baseline `keep_inventory` is
          // judged against on the way out.
          this.itemsBeforeDeath = bot.inventory.items().length;
          // Whether the fight was already won when the bot died: then the death
          // is after the encounter's step, and the seat that governs it is the
          // one in force after that step (`respawnedAtEncounterSeat`).
          const clearedBeforeDeath = this.completedObjectives.has(enc.objective);
          const chatFrom = this.chatMark();
          bot.chat(scriptedDeathCommand());
          if (!(await this.awaitDeathAfter(seq, RESPAWN_TIMEOUT_MS))) {
            // No death followed, so the stage proves nothing and the case fails —
            // but it fails saying what it SAW. The bot is opped and receives the
            // server's own answer on the chat stream, and its gamemode decides
            // whether the command could ever have worked.
            deathCase.abortedWith = scriptedDeathRefusal(
              scriptedDeathCommand(),
              RESPAWN_TIMEOUT_MS,
              this.gameModeNow(),
              this.chatSince(chatFrom).lines,
            );
            throw new Error(`die-retry: ${deathCase.abortedWith}`);
          }
          deathCase.cause = this.death?.likelyCause;
          const respawn = await this.respawnAndRearm();
          deathCase.respawnPos = respawn.pos;
          deathCase.kitKept = respawn.kitKept;
          // A member who waits to respawn is seated as the wait ends, and only
          // watches until then: that seat is the respawn this case judges.
          const waited = await respawn.waits;
          if (waited) {
            deathCase.waited = true;
            await this.awaitDeathScene(`die-retry ${step.wave} death ${attempt}`);
            const b = bot.entity.position;
            deathCase.givenBackAt = [Math.floor(b.x), Math.floor(b.y), Math.floor(b.z)];
          }
          const seated = waited ? deathCase.givenBackAt : deathCase.respawnPos;
          deathCase.atCheckpoint = respawnedAtEncounterSeat(
            seated ?? [0, 0, 0],
            enc,
            clearedBeforeDeath,
            this.deathPlan?.seats,
          );
          const governing =
            clearedBeforeDeath && this.deathPlan !== undefined
              ? `the seat(s) in force after step ${enc.step}, which ${enc.objective} completed before the death`
              : `the governing checkpoint ${enc.checkpoint?.join(",") ?? "(none)"}`;
          process.stderr.write(
            `[die-retry] ${step.wave} death ${attempt}: ${waited ? "seated after the respawn wait" : "respawned"} at ` +
              `${seated ? seated.join(",") : "an unknown position"}` +
              `${deathCase.atCheckpoint ? (clearedBeforeDeath ? ` — ${governing}` : "") : ` — NOT ${governing}`}\n`,
          );
          // Fidelity is read HERE, at the event it guards: the re-seat has just
          // landed (`cp_respawn_fire` runs on the first tick after the respawn) and
          // nothing has touched the new cohort yet. Read after the walk back, the
          // same census also carried everything the wave did to itself on the way
          // and everything the world did to it (vesperhold's choir,
          // drowned in a lethal well) — and blamed the re-seat for both.
          if (enc.respawnsOnRest) {
            const at = await this.awaitReseat(enc);
            deathCase.reseat = at;
            process.stderr.write(
              `[die-retry] ${step.wave} death ${attempt}: re-seat read ${at.present}/${at.declared} ` +
                `wave mob(s) after ${at.settleMs}ms` +
                `${at.carriedOver > 0 ? `, ${at.carriedOver} carried over from a previous life` : ""}` +
                `${at.healthReadable > 0 ? `, ${at.damaged}/${at.healthReadable} damaged` : ""}\n`,
            );
          }
          // The scene of the death ends first, and where it puts the party is where
          // the walk back starts.
          if (this.heldByDeath() !== undefined) {
            await this.awaitDeathScene(`die-retry ${step.wave} death ${attempt}`);
            const b = bot.entity.position;
            deathCase.givenBackAt = [Math.floor(b.x), Math.floor(b.y), Math.floor(b.z)];
          }
          // The walk back ends inside the re-seated wave; whether the ROUTE is walkable
          // is the measurement, and anything that hits the bot on it is staged away.
          try {
            await this.walkTo(step.pos, 3, `die-retry return ${step.wave}`, step.sneak);
            deathCase.returned = true;
          } catch (err) {
            const detail = err instanceof Error ? err.message : String(err);
            // A leg that ended in a death has said nothing about the ROUTE: the bot
            // was killed on it. Recorded as what it was, so the verdict never reads a
            // death on the way back as unwalkable geometry.
            deathCase.returnFailure = {
              killed: err instanceof BotDeathError,
              detail,
            };
            process.stderr.write(`[die-retry] return leg failed: ${detail}\n`);
          }
          const after = new Set(this.completedObjectives.keys());
          deathCase.lostObjectives = [...before].filter((o) => !after.has(o));
          deathCase.objectivesIntact = deathCase.lostObjectives.length === 0;
          // Provisional: a case that never got back keeps this reading; one that
          // did reads it again with the census it is judged by (below).
          deathCase.objectiveComplete = this.completedObjectives.has(enc.objective);
          // Two observations, one verdict (see RetryOutcome). A wave mob standing
          // here again means the fight is retriable. Nothing left to fight is only
          // a failure if the encounter's objective is ALSO unfinished — then the
          // party can neither complete it nor re-fight it, which is a soft lock.
          // A wave already beaten before the death is a won fight staying won.
          //
          // Observed ONLY when the bot got back. The probe reads the
          // entities the CLIENT tracks, so a bot standing 150 blocks from the fight
          // is not observing the encounter at all — it is observing wherever it is
          // stuck. Reporting that as `re_engaged` produced the run-five artifact in
          // which one case said "the route back is not walkable" and "the fight
          // re-engaged" at once. A case that never returned leaves `re_engaged`
          // false, `reengage` null and its outcome `unproven`: not looked at is not
          // the same fact as looked at and empty, and neither is a pass.
          if (deathCase.returned) {
            // What the party had felled of this seating when it landed: the bodies
            // it fells from here on met it on the way back, and that IS the fight
            // re-engaging — a re-seating wave's bodies are removed when they hit
            // the bot (see `dieRetryHolds`), and the census credits each one. Only a
            // re-seating wave has a landing reading to count from; a wave that does
            // not re-seat is never removed during the stage, so only what stands
            // answers for it.
            const landed = deathCase.reseat?.credited;
            const obs = await this.awaitReengage(enc, landed);
            deathCase.reengage = obs;
            deathCase.reEngaged = obs.present > 0 || (landed !== undefined && obs.credited > landed);
            // The objective is read AFTER the census, never before it: the two
            // observations make one verdict, so they are taken of one server state.
            // The probe settles for seconds, and a body that comes to the bot inside
            // them may be staged away. When it was the last one, the server completes
            // the `kill` objective on the tick the wave's live count reaches zero,
            // and the marker is on the chat stream ahead of any census that then
            // reads the wave empty (a census counts a body through its death
            // animation, so its empty answer comes ticks after the completion). Read
            // before the probe, the objective was paired with a wave the harness
            // had emptied after that read, and the case called the encounter
            // stranded (the town's castle yard). Incomplete here is incomplete on
            // the server.
            deathCase.objectiveComplete = this.completedObjectives.has(enc.objective);
            deathCase.outcome = retryOutcome(deathCase.reEngaged, deathCase.objectiveComplete);
            process.stderr.write(
              `[die-retry] ${step.wave} death ${attempt}: ${obs.present}/${obs.declared} wave mob(s) ` +
                `after ${obs.settleMs}ms` +
                `${obs.nearest !== undefined ? `, ${obs.nearest.toFixed(1)}–${obs.farthest!.toFixed(1)} blocks from the anchor` : ""}` +
                `${obs.carriedOver > 0 ? `, ${obs.carriedOver} carried over from a previous life` : ""}` +
                `${obs.healthReadable > 0 ? `, ${obs.damaged}/${obs.healthReadable} damaged` : ""}\n`,
            );
          } else {
            process.stderr.write(
              `[die-retry] ${step.wave} death ${attempt}: the bot never got back to the ` +
                `encounter, so re-engagement was NOT observed (outcome stays \`unproven\`)\n`,
            );
          }
          process.stderr.write(
            `[die-retry] ${step.wave} death ${attempt}: ${deathCase.outcome}` +
              `${deathCase.outcome === "cleared-before-retry" ? ` (\`${enc.objective}\` was already complete — the death cost no progress)` : ""}\n`,
          );
          const reading = await respawn.reading;
          deathCase.respawnReading = reading;
          process.stderr.write(
            `[die-retry] ${step.wave} death ${attempt}: respawn readings — client ` +
              `${JSON.stringify(reading.client.pos)} at world age ` +
              `${reading.client.age ?? "unknown"} after ` +
              `${reading.client.respawnPackets} respawn packet(s)` +
              `${reading.client.heldByScene ? ", taken by the scene of the death there" : ""}; server ` +
              ("pos" in reading.server
                ? `${JSON.stringify(reading.server.pos)} between ticks ` +
                  `${reading.server.tickFrom} and ${reading.server.tickTo}`
                : `unread (${reading.server.unread})`) +
              `\n`,
          );
          deathCase.completed = true;
        } catch (err) {
          deathCase.abortedWith ??= err instanceof Error ? err.message : String(err);
          process.stderr.write(
            `[die-retry] ${step.wave} death ${attempt} loop abandoned: ${deathCase.abortedWith}\n`,
          );
          throw err;
        } finally {
          // Clear the brand however the case ended, so the NEXT death brands a
          // clean slate and a stale stamp can never be read as a survivor. In the
          // `finally` because an abandoned case leaves mobs standing too.
          this.unbrandWave(enc);
        }
      }
    } finally {
      if (holding !== undefined) await this.endRetryHold(enc.wave, holding);
    }
  },

  /**
   * Hold until the bot is a body a scripted death can reach — out of the spectator
   * a cutscene put it in.
   *
   * The bound is the campaign's own number, never one invented here: a step whose
   * completion fires a `Cutscene` carries `cutscene_seconds` in
   * `critical-path.json`, and a `kill` step carries it exactly as a walking step
   * does. The sequencer already waits it out AFTER a step; nothing waited it out
   * inside one, which is where the die-retry stage lives — the general mechanism
   * was there and its binding did not reach this caller. The grace on top is the
   * same {@link awaitCutscene} uses.
   *
   * Bounded, and it never fails: a window that outlasts what the build declared is
   * a finding, and the finding is the refusal {@link scriptedDeathRefusal} writes
   * when the death then does not land — which says the gamemode it saw.
   */
  async awaitControlForScriptedDeath(this: MineflayerExecutor, step: KillStep, enc: Encounter): Promise<void> {
    this.requireBot();
    if (this.gameModeNow() === CONTROLLED_GAMEMODE) return;
    const declaredMs = (step.cutsceneSeconds ?? 0) * 1000;
    const budget = declaredMs + this.cutsceneGraceMs;
    const started = Date.now();
    const deadline = started + budget;
    process.stderr.write(
      `[die-retry] ${enc.wave}: the bot is in \`${this.gameModeNow() ?? "?"}\`, not ` +
        `\`${CONTROLLED_GAMEMODE}\` — waiting out the cutscene before scripting a death ` +
        `(${step.cutsceneSeconds ?? 0}s declared + ${this.cutsceneGraceMs}ms grace)\n`,
    );
    while (Date.now() < deadline) {
      if (this.death) throw this.death;
      if (this.gameModeNow() === CONTROLLED_GAMEMODE) {
        process.stderr.write(
          `[die-retry] ${enc.wave}: control returned after ${Date.now() - started}ms\n`,
        );
        return;
      }
      await delay(CUTSCENE_POLL_MS);
    }
    process.stderr.write(
      `[die-retry] ${enc.wave}: still \`${this.gameModeNow() ?? "?"}\` after ${budget}ms — ` +
        `scripting the death anyway, so the refusal below says what was seen rather than ` +
        `this wait swallowing it\n`,
    );
  },

  /**
   * Hold until a respawned body can be hurt again, so a scripted death is not
   * refused inside the client-load window (see {@link RESPAWN_PROTECTION_TICKS}).
   *
   * The window ends when the bot has sent `player_loaded` for this life. Without
   * a tracker to ask (a bot adopted by {@link attachBot}), it is counted in SERVER
   * ticks to the server's own fallback, from the world age the time packets carry:
   * the window is the server's, and a lagging server stretches it in wall-clock time. The
   * respawn's age reading can be up to one time-packet interval stale, so the wait
   * runs until the age has moved the window plus that interval past it. A bot that
   * never heard a time packet waits the window at the nominal 20 ticks a second
   * and says so. Bounded; a window that never closes is left to the refusal the
   * scripted death then reads and reports.
   */
  async awaitRespawnProtection(this: MineflayerExecutor, enc: Encounter): Promise<void> {
    const bot = this.requireBot();
    if (this.lastSpawnAt === undefined) return;
    const needTicks = RESPAWN_PROTECTION_TICKS + TIME_PACKET_TICKS;
    const from = this.lastSpawnAge;
    const deadline = Date.now() + RESPAWN_PROTECTION_TIMEOUT_MS;
    const closed = (): boolean => {
      if (this.clientLoaded?.phase() === "loaded") return true;
      const now = serverAge(bot);
      if (from !== undefined && now !== undefined) return now - from >= needTicks;
      return Date.now() - this.lastSpawnAt! >= needTicks * 50;
    };
    if (closed()) return;
    process.stderr.write(
      `[die-retry] ${enc.wave}: the bot respawned ${Date.now() - this.lastSpawnAt}ms ago and is ` +
        `inside the client-load window (at most ${RESPAWN_PROTECTION_TICKS} ticks) — waiting it out ` +
        `before scripting a death` +
        `${from === undefined ? " (no time packet heard yet, so counted at 20 ticks a second)" : ""}\n`,
    );
    while (Date.now() < deadline) {
      if (this.death) throw this.death;
      if (closed()) return;
      await delay(CUTSCENE_POLL_MS);
    }
    process.stderr.write(
      `[die-retry] ${enc.wave}: the respawn-protection window did not close within ` +
        `${RESPAWN_PROTECTION_TIMEOUT_MS}ms — scripting the death anyway, so the server's answer ` +
        `says what happened\n`,
    );
  },

  /**
   * Why a body of the wave the die-retry stage is proving must be left standing,
   * or `undefined` when it is removed like any other.
   *
   * A wave that re-seats on respawn is removed: the next scripted death brings it
   * back WHOLE, the fidelity verdict is read at that landing, and a body the party
   * fells afterwards is counted as re-engagement by the census's own credit. So
   * nothing the stage measures is lost, and the bot is not killed by the subject of
   * a proof about dying safely — which is what happened on vesperhold's return leg,
   * where a re-seated Guard slew the bot and the case reported the route back as
   * unwalkable.
   *
   * A wave that does NOT re-seat is different: its bodies persist across both
   * lives, and they are the fight the second life must find again. Removing one
   * would change what the next case proves, so it stays — the one place a body
   * may still land hits on the bot outside a scripted death, and the log says so
   * every time.
   *
   * A re-seating wave's LAST standing body is held too (`standing`, the census's
   * count at the moment of the hit; unread counts as last). Removing it would
   * CLEAR the encounter, and a clear is the delve's event, not the harness's: it
   * completes the objective and fires its completion, and that completion can act
   * on the anchor while the re-seat lands. On the gallery the last Muster Hand
   * struck the bot as the scripted death landed and was staged away after the bot
   * was already dead; the clear fired `obj/clear-the-muster`'s completion, whose
   * volley shoots from the muster anchor for two seconds, and the re-seat reading
   * found the re-seated Muster Stray five points down — red only on the runs where
   * the bot happened to have staged the rest of the cohort first. Held, the next
   * re-seat removes the body as it removes every other.
   */
  dieRetryHolds(
    this: MineflayerExecutor,
    enc: Encounter,
    standing: number | undefined,
  ): string | undefined {
    if (enc.respawnsOnRest) {
      if (standing !== undefined && standing > 1) return undefined;
      return (
        `the die-retry stage is proving it live and this is the last body of it standing ` +
        `(${standing ?? "an unread count"}); removing it would clear the encounter and fire ` +
        `its completion between the death and the re-seat reading — left standing, for the ` +
        `next re-seat to remove`
      );
    }
    return (
      `the die-retry stage is proving it live and it does not re-seat, so its bodies ` +
      `persist across both lives and are the fight the next life must find — left standing`
    );
  },

  /**
   * Wait for the encounter to show itself, then describe what came back.
   *
   * Returns the moment the declared wave is standing, so a healthy run pays
   * nothing; otherwise it settles for {@link REENGAGE_SETTLE_MS} before
   * concluding. A single instantaneous sample was the island-r14 false negative:
   * entity tracking lags arrival by ticks, and three living drowned read as an
   * empty room.
   */
  async awaitReengage(
    this: MineflayerExecutor,
    enc: Encounter,
    landedCredited?: number,
  ): Promise<ReengageObservation> {
    const started = Date.now();
    const deadline = started + REENGAGE_SETTLE_MS;
    let census = await this.census(enc);
    for (;;) {
      // Enough is accounted for to answer every question this observation feeds:
      // standing, or felled by the party since the re-seat landed.
      if (
        census &&
        census.summary.present +
          (landedCredited === undefined
            ? 0
            : Math.max(0, census.summary.credited - landedCredited)) >=
          enc.count
      ) {
        break;
      }
      if (Date.now() >= deadline) break;
      await delay(REACH_POLL_MS);
      census = (await this.census(enc)) ?? census;
    }
    if (!census) {
      // No census came back at all. That is a broken probe, not an empty room, and
      // the run must say so rather than report a `stranded` the delve never caused.
      throw new Error(
        `die-retry: the wave census \`${enc.census.census}\` never answered within ` +
          `${CENSUS_TIMEOUT_MS}ms — the bot must be opped to call it`,
      );
    }
    return observationOf(census, enc.count, enc.pos, Date.now() - started);
  },

  /**
   * The census the moment a re-seat has landed.
   *
   * The re-seat runs on the server tick after the respawn, and a census can be
   * answered before that tick. A reading taken too early still shows the branded
   * cohort of the life that just ended (or nothing, if the party had cleared it),
   * so this settles until the census shows what only a completed re-seat can: no
   * branded body standing and the declared count present. Bounded; a re-seat that
   * never gets there is exactly what the fidelity verdict then reports, from the
   * last reading.
   */
  async awaitReseat(this: MineflayerExecutor, enc: Encounter): Promise<ReengageObservation> {
    const started = Date.now();
    const deadline = started + RESEAT_SETTLE_MS;
    let census = await this.census(enc);
    for (;;) {
      if (census && census.summary.branded === 0 && census.summary.present >= enc.count) break;
      if (Date.now() >= deadline) break;
      await delay(REACH_POLL_MS);
      census = (await this.census(enc)) ?? census;
    }
    if (!census) {
      throw new Error(
        `die-retry: the wave census \`${enc.census.census}\` never answered at the re-seat ` +
          `within ${CENSUS_TIMEOUT_MS}ms — the bot must be opped to call it`,
      );
    }
    // A wound at the landing is what the fidelity verdict reds on; the census has
    // each body's health, and the size of the wound is the one fact that can say
    // what dealt it (an arrow still in flight from the last life, the world, a
    // re-seat that did not summon whole). Stated so the next occurrence carries it.
    if (census.summary.damaged > 0) {
      process.stderr.write(
        `[die-retry] ${enc.wave}: the re-seat landed with ${census.summary.damaged} body/bodies ` +
          `below full — ${describeStanding(census.mobs)}\n`,
      );
    }
    return observationOf(census, enc.count, enc.pos, Date.now() - started);
  },

  /** Encounters whose scripted deaths were skipped for want of an ARMED
   * checkpoint — the run's own gap, so these red the stage. */
  dieRetryPreconditionFindings(this: MineflayerExecutor): readonly string[] {
    return this.preconditionFindings;
  },

  /** Encounters whose scripted deaths were skipped because a story trigger the
   * fight's own bodies may fire had no body to hold still ({@link retryHold}).
   * Red: the loop is proven in no world this run walked. */
  dieRetryUnholdableFindings(this: MineflayerExecutor): readonly string[] {
    return this.unholdableFindings;
  },

  /** The waves those findings name: each still reds the coverage, which says
   * the stage declined rather than "never reached this encounter" — the bot
   * stood in the room. */
  dieRetryPreconditionWaves(this: MineflayerExecutor): ReadonlySet<string> {
    return this.preconditionWaves;
  },

  /** Every case run under a hold, with the bodies it stood on. */
  dieRetryHeldBodies(this: MineflayerExecutor): readonly { wave: string; triggers: readonly string[]; held: number }[] {
    return this.retryHolds;
  },

  /**
   * Start holding still every body of `selects` for a die-retry case at
   * `wave` ({@link retryHold}), and keep taking any the story seats while it
   * runs, once a {@link RETRY_HOLD_PERIOD_MS}. The first turn is read back: a
   * refusal, or a hold that stands on no body at all — the fight's own bodies
   * are standing at its first contact, so a census that may count one of them
   * finds it — ends the case before its first death, by name.
   */
  async beginRetryHold(
    this: MineflayerExecutor,
    wave: string,
    triggers: readonly string[],
    selects: readonly string[],
  ): Promise<RetryHolding> {
    const commands = retryHoldCommands(selects);
    const first = await this.bracketed([...commands, ...RETRY_HELD_COUNT_COMMANDS]);
    const refused = first.answered ? first.lines.find((l) => isRejection(l)) : "the closing marker never arrived";
    const held = retryHeldCount(first.lines);
    const row = { wave, triggers, held: held ?? 0 };
    this.retryHolds.push(row);
    const named = triggers.map((t) => `\`${t}\``).join(", ");
    if (refused !== undefined || held === undefined || held === 0) {
      await this.bracketed(retryReleaseCommands());
      const finding =
        `${wave}: the case holds still every body a census may count among this fight's ` +
          `(${selects.join(" | ")}), because they may fire ${named} while the party is away — ` +
          (refused !== undefined
            ? `and the hold was refused: ${refused}`
            : held === undefined
              ? `and the server never said how many it held`
              : `and it held no body: the hold binds nothing, so the case would prove nothing ` +
                `about the world it is judged against`);
      this.unholdableFindings.push(finding);
      throw new Error(finding);
    }
    process.stderr.write(
      `[die-retry] ${wave}: the fight's bodies may fire ${named} while the party is away; ` +
        `the case holds ${held} body(ies) of ${selects.join(" | ")} still until it ends\n`,
    );
    const holding: RetryHolding = { stop: false, refused: undefined, loop: Promise.resolve() };
    holding.loop = (async () => {
      while (!holding.stop) {
        await delay(RETRY_HOLD_PERIOD_MS);
        if (holding.stop) break;
        const reply = await this.bracketed(commands);
        const r = reply.answered ? reply.lines.find((l) => isRejection(l)) : undefined;
        if (r !== undefined && holding.refused === undefined) holding.refused = r;
      }
    })();
    return holding;
  },

  /** Let every held body go, and say how many the hold stood on at its end. A
   * re-hold the server refused while the case ran is the case's failure. */
  async endRetryHold(this: MineflayerExecutor, wave: string, holding: RetryHolding): Promise<void> {
    holding.stop = true;
    await holding.loop;
    const count = retryHeldCount((await this.bracketed(RETRY_HELD_COUNT_COMMANDS)).lines);
    const reply = await this.bracketed(retryReleaseCommands());
    const refused = reply.answered ? reply.lines.find((l) => isRejection(l)) : "the closing marker never arrived";
    const row = this.retryHolds.findLast((h) => h.wave === wave);
    if (row !== undefined && count !== undefined) row.held = Math.max(row.held, count);
    process.stderr.write(
      `[die-retry] ${wave}: the hold let ${count ?? "an unread number of"} body(ies) go\n`,
    );
    const failure = holding.refused ?? refused;
    if (failure !== undefined) {
      // Red whatever the cases found: the run may have left its world.
      const finding = `${wave}: the case's hold was refused by the server — ${failure}`;
      this.unholdableFindings.push(finding);
      throw new Error(finding);
    }
  },
};
