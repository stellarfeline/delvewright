// The party run's live side (`party.ts` holds the pure half): three more
// mineflayer clients on the server the critical-path bot walks, each doing only
// what a friend does — join, take the class, stand, leave, come back — and the
// server asked about each of them through the walking bot's bracketed command
// channel at every step boundary.
//
// Assertions and navigation only (CLAUDE.md): the members never walk, and
// nothing here knows a campaign; the schedule comes from the critical path and
// the seats from the build's death plan.

import type { Bot } from "mineflayer";
import { createHarnessBot } from "./client-loaded.ts";
import type { BracketedReply } from "./command-reply.ts";
import type { Seat } from "./death-loop.ts";
import { readdir, readFile } from "node:fs/promises";
import nodePath from "node:path";
import type { Step, Vec3Tuple } from "./critical-path.ts";
import { parseCompletionMarker } from "./markers.ts";
import { answerQuestions, unasked, type Answered, type ConfirmRow } from "./confirm.ts";
import { enrolMember } from "./enrolment.ts";
import { isRejection } from "./rejection.ts";
import { DEATH_SCREEN_HOLD_MS } from "./executor/death.ts";
import { RETURN_TIMEOUT_MS, RespawnLatch, pressRespawn, watchBody, type WatchedBot, type WipeBody } from "./wipe.ts";
import {
  AWAY,
  IDLER,
  LATE,
  MEMBERS,
  distance,
  inPlay,
  judgeArrival,
  judgeCarried,
  carriedTo,
  judgeIdler,
  movedTogether,
  partySeats,
  type PartyTeleport,
  judgeOwed,
  judgeTellings,
  memberPlayCommands,
  parseMemberPlay,
  parseReadings,
  playTerms,
  playYieldItems,
  readingCommands,
  owedPlace,
  partyLandings,
  type Crossing,
  type Heard,
  type MemberPlayReading,
  type MemberReading,
  type OwedVerdict,
  type PartySchedule,
  type Presence,
  type TellingVerdict,
} from "./party.ts";

const sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));

/** How long a member is given after its spawn before it acts. */
const SPAWN_SETTLE_MS = 3_000;
/** How long a class apply is given to teleport, kit and seat the member. */
const CLASS_SETTLE_MS = 3_000;
/** How long a reading waits for a member to come back into play, or level its grants. */
const SETTLE_POLL_MS = 15_000;
const POLL_STEP_MS = 500;
/** How far a member brought to the walker may be read from it, in blocks. */
const BROUGHT_REACH = 1.5;
/** How long a joining member may take to hear the line spoken to the harness's tag. */
const ENROL_TIMEOUT_MS = 15_000;

export interface PartyConnection {
  readonly host: string;
  readonly port: number;
  readonly version: string;
  readonly auth: "offline" | "microsoft";
}

export interface PartyRunOptions {
  readonly connection: PartyConnection;
  readonly campaignId: string;
  /** The player tag the delve speaks the harness's lines to. */
  readonly harnessTag: string;
  readonly schedule: PartySchedule;
  readonly seats: readonly Seat[];
  /** The critical path's steps: a play's step is read on every member present after it (spec-0150 §7). */
  readonly steps: readonly Step[];
  /** The acts that ask everybody present first: every member answers by them (spec-0156). */
  readonly confirms?: readonly ConfirmRow[];
  /** Each critical-path step's landing (`transport`), by step index: where a crossing that step makes carries the party. */
  readonly transports: readonly (Vec3Tuple | undefined)[];
  /** The pack's own teleports of the party ({@link movedTogether}). */
  readonly teleports: readonly PartyTeleport[];
  /** The walking bot's bracketed command channel (it is opped; the members are not). */
  readonly ask: (commands: readonly string[]) => Promise<BracketedReply>;
  /** The walking bot, whose hearing every member's is judged against. */
  readonly walker: Bot;
  readonly log: (line: string) => void;
}

/** What one party run established. */
export interface PartyResult {
  readonly schedule: PartySchedule;
  readonly idlerReadings: number;
  readonly arrival: { bound: boolean; ok: boolean; detail: string } | undefined;
  readonly owed: readonly OwedVerdict[];
  readonly tellings: Readonly<Record<string, TellingVerdict>>;
  /** Per play step index, what every member present read after it (spec-0150 §7): reported, never judged. */
  readonly plays: ReadonlyMap<number, readonly MemberPlayReading[]>;
  /** The plays whose condition the walker alone did not meet, and the members brought to it for each. */
  readonly needsEverybody: readonly { readonly play: string; readonly brought: readonly string[] }[];
  /** The moves of the whole party that no landing on the path states: after which step, and by which of the pack's teleports. */
  readonly movedTogether: readonly { readonly after: number; readonly teleport: string }[];
  readonly failures: readonly string[];
  readonly line: string;
}

interface Member {
  readonly name: string;
  bot: Bot | undefined;
  readonly heard: Heard[];
  readonly presence: { from: number; to?: number }[];
  /** Holds its respawn while a `wipe` step has the party down. */
  readonly latch: RespawnLatch;
  /** What this member was asked and said since it last joined. */
  answered: readonly Answered[];
}

/** Every teleport of the party in the pack at `datapack`; none where no pack is there to read. */
export async function readPartyTeleports(datapack: string): Promise<PartyTeleport[]> {
  const data = nodePath.join(datapack, "data");
  const names = await readdir(data, { recursive: true }).catch((e: NodeJS.ErrnoException) => {
    if (e.code === "ENOENT") return [] as string[];
    throw e;
  });
  const out: PartyTeleport[] = [];
  for (const file of names.filter((n) => /(^|\/)teleport_[0-9a-f]+\.mcfunction$/.test(n)).sort()) {
    const seats = partySeats(await readFile(nodePath.join(data, file), "utf8"));
    if (seats.length > 0) out.push({ name: nodePath.basename(file, ".mcfunction"), seats });
  }
  return out;
}

export class PartyRun {
  private readonly o: PartyRunOptions;
  private readonly members = new Map<string, Member>();
  private readonly walkerHeard: Heard[] = [];
  private readonly failures: string[] = [];
  private readonly owed: OwedVerdict[] = [];
  private arrival: PartyResult["arrival"];
  private serial = 0;
  private enrolments = 0;
  private stand: Vec3Tuple | undefined;
  private standDeaths = 0;
  /** The checkpoint in force at the last boundary the idler was read at. */
  private standCp: number | undefined;
  private idlerReadings = 0;
  private awayLeftAt: Vec3Tuple | undefined;
  /** The party's crossing count when the away member left. */
  private awayLeftCrossed = 0;
  /** The party's crossing count last read, and the last crossing it made. */
  private partyCrossed = 0;
  private crossing: Crossing | undefined;
  private crossingsRead = 0;
  /** Where the server put the walker down since the last boundary, in order. */
  private walkerMoves: Vec3Tuple[] = [];
  /** Moves of the whole party that no landing on the path states. */
  private readonly together: { after: number; teleport: string }[] = [];
  private lateJoined = false;
  private awayCameBack = false;
  private rawLogged = false;
  private readonly gathered: { play: string; brought: readonly string[] }[] = [];
  private readonly playReadings = new Map<number, MemberPlayReading[]>();

  constructor(options: PartyRunOptions) {
    this.o = options;
    for (const name of MEMBERS) this.members.set(name, { name, bot: undefined, heard: [], presence: [], latch: new RespawnLatch(), answered: [] });
    options.walker.on("messagestr", (line: string) => this.hear(this.walkerHeard, line));
    options.walker.on("forcedMove", () => {
      const p = options.walker.entity?.position;
      if (p) this.walkerMoves.push([p.x, p.y, p.z]);
    });
  }

  private hear(into: Heard[], line: string): void {
    const m = parseCompletionMarker(line);
    if (m && m.campaignId === this.o.campaignId) into.push({ token: m.token, at: Date.now() });
  }

  private member(name: string): Member {
    const m = this.members.get(name);
    if (!m) throw new Error(`no party member ${name}`);
    return m;
  }

  /** Join `name`, wait for its spawn, and take the walker's class. */
  private async join(name: string): Promise<void> {
    const m = this.member(name);
    const { bot } = createHarnessBot({
      host: this.o.connection.host,
      port: this.o.connection.port,
      username: name,
      version: this.o.connection.version,
      auth: this.o.connection.auth,
      // A member's death is the server's to seat; a friend clicks Respawn, one
      // beat after the screen shows it, as the walker does.
      respawn: false,
    });
    bot.on("death", () => {
      setTimeout(() => m.latch.when(() => pressRespawn(bot as never)), DEATH_SCREEN_HOLD_MS).unref();
    });
    bot.on("messagestr", (line: string) => this.hear(m.heard, line));
    m.answered = answerQuestions(bot as never, this.o.confirms ?? [], (line) => this.o.log(`[party] ${name} ${line}`));
    // A member's socket error after its join is logged, never left to an
    // emitter with no listener (which ends the process).
    bot.on("error", (e: Error) => this.o.log(`[party] ${name}: ${e.message}`));
    bot.on("kicked", (r: unknown) => this.o.log(`[party] ${name} was kicked: ${JSON.stringify(r)}`));
    await new Promise<void>((resolve, reject) => {
      bot.once("spawn", () => resolve());
      bot.once("error", reject);
      bot.once("kicked", (r: unknown) => reject(new Error(`${name} was kicked: ${JSON.stringify(r)}`)));
    });
    m.bot = bot;
    await this.enrol(name, bot);
    // Owed every telling from here on: the server speaks them to the enrolled.
    m.presence.push({ from: Date.now() });
    bot.on("end", () => {
      const open = m.presence[m.presence.length - 1];
      if (open && open.to === undefined) open.to = Date.now();
    });
    await sleep(SPAWN_SETTLE_MS);
    if (this.o.schedule.classCommand !== undefined) {
      bot.chat(this.o.schedule.classCommand);
      await sleep(CLASS_SETTLE_MS);
    }
    this.o.log(`[party] ${name} joined${this.o.schedule.classCommand ? " and took the class" : ""}`);
  }

  /**
   * Put a member on the harness's channel, by the walking bot's opped hand, and
   * hold it to hearing the channel on its own client. Every join, the late one
   * and the return included.
   */
  private async enrol(name: string, bot: Bot): Promise<void> {
    await enrolMember({
      serial: ++this.enrolments,
      name,
      tag: this.o.harnessTag,
      client: bot,
      ask: this.o.ask,
      timeoutMs: ENROL_TIMEOUT_MS,
    });
  }

  private async leave(name: string): Promise<void> {
    const m = this.member(name);
    const bot = m.bot;
    if (!bot) return;
    const ended = new Promise<void>((r) => bot.once("end", () => r()));
    bot.quit();
    await Promise.race([ended, sleep(5_000)]);
    const open = m.presence[m.presence.length - 1];
    if (open && open.to === undefined) open.to = Date.now();
    m.bot = undefined;
    this.o.log(`[party] ${name} left`);
  }

  /** Every member present, for a `wipe` step to take down beside the walker. */
  bodies(trigger: string): readonly WipeBody[] {
    return [...this.members.values()].flatMap((m) =>
      m.bot === undefined
        ? []
        : [watchBody(m.name, m.bot as unknown as WatchedBot, this.o.campaignId, trigger, m.latch)],
    );
  }

  /**
   * **Bring every member present to the walker's place** — a party standing
   * together, for a play whose condition asks for everybody. Each is put on the
   * walker's own standing point, which a body stands in, and read back there on
   * the server, in play. A member who has left is not brought, and one waiting
   * to respawn is brought once back in play: the end of a wait puts it on the
   * checkpoint, wherever it was before. Throws when one is not held there; the
   * names brought otherwise.
   */
  async bring(play: string): Promise<readonly string[]> {
    const readings = await this.read();
    const present = MEMBERS.filter((n) => this.member(n).bot !== undefined && readings.get(n)!.online);
    if (present.length === 0) return [];
    this.o.log(`[party] ${play} did not come true for the walker alone: bringing ${present.join(", ")} to its place`);
    for (const n of present) await this.readUntil(n, inPlay);
    const put = await this.o.ask(present.map((n) => `/execute at @s run tp ${n} ~ ~ ~`));
    if (!put.answered) throw new Error("the command that brings the members was never answered");
    const refused = put.lines.find((l) => isRejection(l));
    if (refused !== undefined) throw new Error(`the server refused to bring a member: ${refused}`);
    const w = this.o.walker.entity.position;
    const here: Vec3Tuple = [w.x, w.y, w.z];
    for (const n of present) {
      const r = await this.readUntil(n, (m) => inPlay(m) && m.pos !== undefined && distance(m.pos, here) <= BROUGHT_REACH);
      if (!inPlay(r) || r.pos === undefined || distance(r.pos, here) > BROUGHT_REACH) {
        throw new Error(`${n} is read at ${r.pos?.map((v) => v.toFixed(2)).join(" ") ?? "nowhere"} (game mode ${r.mode ?? "unread"}), not in play beside the walker`);
      }
      // From here on the idler stands where it was brought.
      if (n === IDLER) {
        this.stand = r.pos;
        this.standDeaths = r.deaths ?? 0;
      }
    }
    this.gathered.push({ play, brought: present });
    return present;
  }

  /** Ask the server about every member. */
  async read(): Promise<Map<string, MemberReading>> {
    this.serial += 1;
    const serial = this.serial;
    const reply = await this.o.ask(readingCommands(serial, MEMBERS));
    if (!reply.answered) throw new Error(`party reading ${serial} was never answered`);
    const readings = parseReadings(serial, reply.lines, MEMBERS);
    // A member with a connection the server states no body for is the reading
    // failing, not the member being away: its raw lines are logged once.
    const unread = MEMBERS.filter((n) => this.member(n).bot !== undefined && !readings.get(n)!.online);
    if (unread.length > 0 && !this.rawLogged) {
      this.rawLogged = true;
      this.o.log(`[party] reading ${serial} states no body for ${unread.join(", ")}: ${JSON.stringify(reply.lines)}`);
    }
    return readings;
  }

  /** Where the whole party was put together since the last boundary, the idler with it ({@link movedTogether}). */
  private async movedWithParty(idler: MemberReading): Promise<PartyTeleport | undefined> {
    if (this.walkerMoves.length === 0) return undefined;
    const now = await this.read();
    const others = MEMBERS.filter((n) => n !== IDLER && this.member(n).bot !== undefined).map((n) => now.get(n)!);
    return movedTogether(idler, others, this.walkerMoves, this.o.teleports);
  }

  /**
   * Read until `done` holds of `name`'s reading, or the poll runs out; the last
   * reading. A member who watches (a respawn wait, a cutscene) is not in play
   * yet, and the poll begins when it is, within the longest wait there is.
   */
  private async readUntil(name: string, done: (r: MemberReading) => boolean): Promise<MemberReading> {
    const longest = Date.now() + RETURN_TIMEOUT_MS;
    let deadline = Date.now() + SETTLE_POLL_MS;
    for (;;) {
      const r = (await this.read()).get(name)!;
      if (done(r)) return r;
      if (r.online && r.observing) deadline = Math.min(longest, Date.now() + SETTLE_POLL_MS);
      if (Date.now() >= deadline) return r;
      await sleep(POLL_STEP_MS);
    }
  }

  /** Before the first step: the idler and the member who will leave are there from the start. */
  async start(): Promise<void> {
    const s = this.o.schedule;
    this.o.log(
      `[party] schedule over ${s.boundaries} step boundary(ies): ${IDLER} and ${AWAY} from the start; ` +
        `${AWAY} leaves after step ${s.dropAfter} and returns after step ${s.rejoinAfter}; ` +
        `${LATE} joins after step ${s.lateJoinAfter}; ${this.o.teleports.length} teleport(s) of the party in the pack; class ${s.classCommand ?? "none (the campaign has no class)"}`,
    );
    await this.join(IDLER);
    await this.join(AWAY);
  }

  /**
   * **A play read on every member present** (spec-0150 §7), after the
   * walking bot performed it: each term of its `holds` on the member's own
   * holder, and the count of each item it yields. Recorded, never judged.
   */
  private async readPlay(index: number): Promise<void> {
    const step = this.o.steps[index];
    if (step === undefined || step.action !== "perform" || !("play" in step.of)) return;
    const present = MEMBERS.filter((n) => this.member(n).bot !== undefined);
    const terms = playTerms(step);
    const items = playYieldItems(step);
    this.serial += 1;
    const serial = this.serial;
    // A reading that does not come back is recorded unread, never a failure.
    let lines: readonly string[] = [];
    try {
      const reply = await this.o.ask(memberPlayCommands(serial, present, terms, items, this.o.walker.username));
      if (reply.answered) lines = reply.lines;
    } catch (e) {
      this.o.log(`[party] ${step.of.play} after step ${index}: the members' reading was not answered (${e instanceof Error ? e.message : String(e)})`);
    }
    const rows = parseMemberPlay(serial, lines, present, terms, items);
    this.playReadings.set(index, rows);
    const said = (r: MemberPlayReading) =>
      [
        ...r.holds.map((h) => `${h.term} ${h.reads === null ? "unread" : h.reads}`),
        ...r.yields.map((y) => `${y.item} ×${y.count ?? "unread"}`),
      ].join(", ") || "no term and no yield";
    this.o.log(
      `[party] ${step.of.play} after step ${index}, read on ${rows.length} member(s) present: ` +
        rows.map((r) => `${r.name}: ${said(r)}`).join("; "),
    );
  }

  /** Every step boundary: a play read on the members, the idler judged, and whatever the schedule puts here. */
  async boundary(index: number): Promise<void> {
    const at = `after step ${index}`;
    await this.readPlay(index);
    // The idler is there from the start, so it is asked every question the path's steps ask.
    const notAsked = unasked(this.o.confirms ?? [], this.member(IDLER).answered, index);
    if (notAsked !== undefined) this.fail(`${at}: ${IDLER}: ${notAsked}`);
    const idler = await this.readUntil(IDLER, inPlay);
    if (this.stand === undefined && !inPlay(idler)) {
      this.fail(`${at}: the idler could not be read in play (game mode ${idler.mode ?? "unread"}, ${idler.online ? "a body" : "no body"})`);
    } else if (this.stand === undefined) {
      // The idler's place is where it stands once every member has taken the
      // class at the entry: taking one is a move the table names.
      this.stand = idler.pos;
      this.standDeaths = idler.deaths ?? 0;
      this.o.log(`[party] ${IDLER} stands at ${idler.pos?.map((v) => v.toFixed(2)).join(" ") ?? "nowhere"}`);
    } else if ((idler.partyCrossed ?? 0) > this.partyCrossed) {
      // The party crossed on this step: the idler is carried with it, onto a
      // seat around the step's landing, and stands there from now on.
      this.partyCrossed = idler.partyCrossed ?? 0;
      const landing = this.o.transports[index];
      if (landing === undefined) {
        this.fail(`${at}: the party crossed and the step names no landing`);
      } else {
        this.crossing = { after: index, landing, cp: idler.crossCp };
        this.crossingsRead += 1;
        this.idlerReadings += 1;
        const f = judgeCarried(idler, this.crossing, `${at}: the idler`);
        if (f !== undefined) this.fail(f);
        else this.o.log(`[party] ok ${IDLER} carried by the crossing after step ${index}`);
      }
      this.stand = idler.pos;
      this.standDeaths = idler.deaths ?? 0;
    } else if (this.o.steps[index]?.action === "wipe") {
      // The idler fell with the party, and the step held it to the seat: from
      // here on it stands where the fall left it.
      this.stand = idler.pos;
      this.standDeaths = idler.deaths ?? 0;
      this.o.log(`[party] ${IDLER} fell with the party and stands at ${idler.pos?.map((v) => v.toFixed(2)).join(" ") ?? "nowhere"}`);
    } else {
      this.idlerReadings += 1;
      const f = judgeIdler(this.stand, this.standDeaths, idler, this.o.seats, at, this.crossing, false, this.standCp);
      const carried =
        f !== undefined && (idler.deaths ?? 0) === this.standDeaths
          ? carriedTo(idler, partyLandings(this.o.steps, this.o.transports, index))
          : undefined;
      const together =
        f !== undefined && carried === undefined && (idler.deaths ?? 0) === this.standDeaths
          ? await this.movedWithParty(idler)
          : undefined;
      if (carried !== undefined) {
        // A teleport of the whole party moved it with the rest: that is where
        // it stands from now on.
        this.stand = idler.pos;
        this.o.log(`[party] ok ${IDLER} carried by the party's teleport of step ${carried.step}, read ${at}: it stands at ${idler.pos?.map((v) => v.toFixed(2)).join(" ")}`);
      } else if (together !== undefined) {
        this.stand = idler.pos;
        this.together.push({ after: index, teleport: together.name });
        this.o.log(`[party] ok the whole party was moved together, read ${at}: ${IDLER} stands at ${idler.pos?.map((v) => v.toFixed(2)).join(" ")}; ${together.name} put the walker there too`);
      } else if (f !== undefined) {
        this.failures.push(f);
        this.o.log(`[party] FAIL ${f}`);
      } else if (inPlay(idler) && (idler.deaths ?? 0) > this.standDeaths) {
        // It died and came back where it should: that is where it stands now,
        // whatever checkpoint the party arms later.
        this.stand = idler.pos;
        this.standDeaths = idler.deaths ?? 0;
      }
    }
    this.standCp = idler.cp;
    this.walkerMoves = [];
    const s = this.o.schedule;
    if (index === s.dropAfter) {
      const leaving = (await this.read()).get(AWAY);
      this.awayLeftAt = leaving?.pos;
      this.awayLeftCrossed = leaving?.partyCrossed ?? 0;
      await this.leave(AWAY);
    }
    if (index === s.rejoinAfter) {
      await this.join(AWAY);
      this.awayCameBack = true;
      const back = await this.readUntil(AWAY, (r) => inPlay(r) && r.granted === r.partyGranted);
      this.judgeOwed(back, `${AWAY} back ${at}`);
      if ((back.partyCrossed ?? 0) > this.awayLeftCrossed) {
        // The party crossed while it was away: it is owed the crossing, and
        // is put where the party is.
        const place = owedPlace(this.o.seats, back.cp, this.crossing);
        if (place === undefined) {
          this.fail(`${AWAY} came back after a crossing and the build names no place for it`);
        } else if (!back.pos || distance(back.pos, place.point) > 1.5) {
          this.fail(
            `${AWAY} came back after the party crossed and stands ${back.pos ? distance(back.pos, place.point).toFixed(2) : "nowhere"} ` +
              `from where the party is (${place.label}) — a member who was away is owed the crossing`,
          );
        } else {
          this.o.log(`[party] ok ${AWAY} came back after a crossing onto ${place.label}`);
        }
      } else if (this.awayLeftAt && back.pos) {
        const d = distance(back.pos, this.awayLeftAt);
        if (d > 1.5) {
          this.fail(`${AWAY} came back ${d.toFixed(2)} blocks from where it left — a returning member is moved`);
        }
      }
      if (!inPlay(back)) this.fail(`${AWAY} came back out of play (game mode ${back.mode ?? "unread"})`);
    }
    if (index === s.lateJoinAfter) {
      await this.join(LATE);
      this.lateJoined = true;
      const late = await this.readUntil(LATE, (r) => inPlay(r) && r.granted === r.partyGranted);
      this.arrival = judgeArrival(late, this.o.seats, this.crossing);
      this.o.log(`[party] ${this.arrival.ok ? "ok" : "FAIL"} ${this.arrival.detail}`);
      if (!this.arrival.ok) this.failures.push(this.arrival.detail);
      this.judgeOwed(late, `${LATE} on joining ${at}`);
    }
  }

  private fail(f: string): void {
    this.failures.push(f);
    this.o.log(`[party] FAIL ${f}`);
  }

  private judgeOwed(r: MemberReading, who: string): void {
    const v = judgeOwed(r, who);
    this.owed.push(v);
    this.o.log(`[party] ${v.ok ? "ok" : "FAIL"} ${v.detail}`);
    if (!v.ok) this.failures.push(v.detail);
  }

  /** After the path: every member levelled, the idler where it stood, every telling judged. */
  async finish(pathProven: boolean): Promise<PartyResult> {
    const s = this.o.schedule;
    if (pathProven) {
      if (!this.lateJoined) this.fail(`${LATE} never joined: the boundary after step ${s.lateJoinAfter} was not reached`);
      if (!this.awayCameBack) this.fail(`${AWAY} never came back: the boundary after step ${s.rejoinAfter} was not reached`);
      if (this.stand !== undefined) {
        const idler = await this.readUntil(IDLER, inPlay);
        this.idlerReadings += 1;
        const f = judgeIdler(this.stand, this.standDeaths, idler, this.o.seats, "after the path", this.crossing, true, this.standCp);
        if (f !== undefined) {
          const together = (idler.deaths ?? 0) === this.standDeaths ? await this.movedWithParty(idler) : undefined;
          if (together === undefined) this.fail(f);
          else this.together.push({ after: s.boundaries, teleport: together.name });
        }
      }
      // Settled before the final grant reading: the last beat's grant reaches a
      // member on the tick after it is issued.
      await sleep(1_000);
      const readings = await this.read();
      for (const name of MEMBERS) {
        const r = readings.get(name)!;
        if (r.online) this.judgeOwed(r, `${name} at the end`);
      }
    }
    // Let the last broadcast land on every client before judging who heard it.
    await sleep(1_000);
    const tellings: Record<string, TellingVerdict> = {};
    for (const name of MEMBERS) {
      const m = this.member(name);
      const v = judgeTellings(this.walkerHeard, m.heard, m.presence as readonly Presence[]);
      tellings[name] = v;
      for (const t of v.missing) this.fail(`${name} was present and never told \`${t}\``);
      for (const t of v.replayed) this.fail(`${name} was told \`${t}\`, which the walker was not told then — a replayed beat`);
    }
    // A play the walker performed and no member was read after is the party's
    // reading of it binding nothing (spec-0150 §7, criterion 13).
    const playsDue = this.o.steps.flatMap((st, i) =>
      st.action === "perform" && "play" in st.of && i < s.boundaries ? [{ i, play: st.of.play }] : [],
    );
    if (pathProven) {
      for (const { i, play } of playsDue) {
        if ((this.playReadings.get(i)?.length ?? 0) === 0) this.fail(`${play} (step ${i}) was read on no member present`);
      }
    }
    const memberPlayRows = [...this.playReadings.values()].reduce((n, r) => n + r.length, 0);
    const boundOwed = this.owed.filter((v) => v.bound).length;
    const told = Object.values(tellings).reduce((n, v) => n + v.owed, 0);
    // A party run that judged nothing is not a pass (playtest-methodology
    // rule 1): the idler read at no boundary, or a walker that heard beats no
    // member was owed, is the run failing to bind.
    if (pathProven && this.idlerReadings === 0) this.fail("the idler was read at no step boundary");
    if (pathProven && this.walkerHeard.length > 0 && told === 0) {
      this.fail(`the walker heard ${this.walkerHeard.length} beat(s) and no member was owed one`);
    }
    const line =
      `party binding (spec-0141): ${MEMBERS.length} member(s) beside the walker; ` +
      `${this.idlerReadings} idler reading(s) over ${s.boundaries} boundary(ies); ` +
      `${this.crossingsRead} crossing(s) the idler was carried by; ` +
      `${this.together.length} move(s) of the whole party the path states no landing for; ` +
      `late arrival ${this.arrival === undefined ? "never read" : this.arrival.bound ? "judged" : "unbound"}; ` +
      `${boundOwed} of ${this.owed.length} grant reading(s) bound; ` +
      `${told} telling(s) owed to members, ${this.walkerHeard.length} heard by the walker; ` +
      `${this.playReadings.size} play(s) of ${playsDue.length} on the path read on ${memberPlayRows} member reading(s), reported; ` +
      `needs everybody: ${this.gathered.length} of ${playsDue.length}` +
      `${this.gathered.length === 0 ? "" : ` (${this.gathered.map((g) => g.play).join(", ")})`}; ` +
      `${this.failures.length} failure(s)`;
    return {
      schedule: s,
      idlerReadings: this.idlerReadings,
      arrival: this.arrival,
      owed: [...this.owed],
      tellings,
      plays: new Map(this.playReadings),
      needsEverybody: [...this.gathered],
      movedTogether: [...this.together],
      failures: [...this.failures],
      line,
    };
  }

  /** Disconnect every member still on the server. */
  close(): void {
    for (const m of this.members.values()) {
      try {
        m.bot?.quit();
      } catch {
        // already gone
      }
      m.bot = undefined;
    }
  }
}
