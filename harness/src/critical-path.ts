// Parser and strict runtime validation for `critical-path.json`, the compiler's
// bot-walkthrough contract output (spec-0002, amended 2026-07-30). The harness
// contains zero campaign-specific logic: it only interprets the closed set of
// step actions defined by the spec. Validation is hand-rolled (no external schema
// library) so error messages can point precisely at the offending JSON location.
//
// Amended contract (spec-0002, 2026-07-30): interactive steps carry the exact
// chat command the bot sends (`command`), replacing `option_path` — mineflayer
// cannot click 1.21.11 server-driven dialog buttons, so the bot drives dialog
// outcomes by chatting the same `/trigger` command each button runs.
// `assert-complete` carries a `scoreboard: { objective, value }` object.
//
// Contract format 2 (AUDIT-P0): the file carries `format_version`, and every
// objective-bearing step (`talk-to`/`reach`/`kill`/`collect`/`interact`) names the
// `obj/<id>` it proves. That id is the step's success criterion — the executor
// passes the step only on that objective's own anchored completion marker
// (`markers.ts`). The harness never infers an objective; it only compares the id the
// compiler put here (CLAUDE.md: assertions and navigation, no game logic).

import type { Watcher } from "./watch.ts";
import type { AftermathEntry } from "./aftermath.ts";
import type { ConfirmRow } from "./confirm.ts";
import type { GateTerm } from "./death-loop.ts";
import { InputParseError, parseInput, type Input } from "./input.ts";

/**
 * `version` is the `dsl_version` the compiler built the campaign at. The harness
 * records it and never judges it: the engine accepts exactly one number
 * (ADR-0024) and refuses every other before an artifact exists, and what the
 * bot depends on is the artifact's own `format_version`, checked below.
 */

/**
 * The version of the critical-path **contract** itself, independent of the DSL
 * version above (the DSL describes the delve; this describes what the harness is
 * told about proving it).
 *
 * * `1` — the pre-oracle shape: steps carried no objective id, so a step could only
 *   be checked positionally and completion was a single unanchored chat substring.
 *   A path of this shape is unverifiable, and the harness has no way to tell a real
 *   pass from a hollow one — so it is REJECTED, not accepted with reduced checks
 *   (a run that cannot prove completion must not report success).
 * * `2` — every objective-bearing step names the `obj/<id>` it proves, and
 *   completion is proved by the anchored per-objective marker channel
 *   (`markers.ts`).
 * * `3` — a `reach` step carries `completion`, the volume the datapack actually
 *   adjudicates in. The walk goal is derived from that and no longer from the
 *   authored `radius`, which the datapack had stopped reading at DSL v0.3 without
 *   telling anyone. Required in both directions, which is what makes it a format
 *   change rather than an addition: a format-2 artifact cannot tell a current bot
 *   where the objective completes, and this bot refuses the field's absence rather
 *   than falling back to a completion model of its own — that fallback is the
 *   defect.
 * * `4` — the path carries `non_combatants`, the delve's own statement of which
 *   entity kinds are never a combat target. The bot classifies a body by the name
 *   its client reports, because mineflayer on 1.21.11 cannot read entity tags —
 *   and "a mannequin is an NPC" is not a fact about Minecraft, it is a fact about
 *   what the compiler summons an NPC as. Required in both directions for the same
 *   reason as `3`: the fallback — a literal set of entity names living in the
 *   harness — IS the defect, because it is right only for the campaigns whose
 *   author happened to pick those bodies.
 * * `5` — a step may carry `keep_out`, the completion volumes of the objectives
 *   armed while it is performed and not yet due, which every walk of the step keeps
 *   out of; a `trigger` that carries nobody may name the `stand` outside them; and
 *   a `mock` step performs an act no step kind drives by the engine's own bundle
 *   function (spec-0108 §6.5).
 *
 * * `5` — a `collect` that takes from an item frame or an armour stand
 *   (spec-0111) carries `holder: {kind, slot, click_height, stance}`: the act
 *   that takes the item — a hit on a frame, a click at `click_height` on a
 *   stand — the slot it is in, and a cell the compiler proved in reach and in
 *   sight. Required in both directions for `4`'s reason: a bot that guessed the
 *   act would be the compiler's knowledge written where it cannot be right.
 *
 * * `6` — every step carries `pursuers` (spec-0132 §5.3): the `outrun` bodies
 *   loose while it is walked, each with its kind, the census function that
 *   reads it and its entrance window, empty for a step walked beside none.
 *   Required in both directions: a path that cannot say whether a step is
 *   pursued cannot be walked under the pursuit rule (`pursuit.ts`), and a bot
 *   that guessed would be the compiler's knowledge written where it cannot be
 *   right.
 *
 * * `7` — a step may be `expire` (spec-0133 §8): `{objective, wait_ticks,
 *   stand}` — walk to `stand`, perform nothing, and pass on the objective's
 *   anchored `[dw:expired …]` marker. A format-6 bot would refuse the kind.
 *
 * * `8` — a step gated on a counted datum carries `census` (spec-0134 §1):
 *   `[{state, objective, select, region, count}]` — the bodies the bot puts in
 *   the box by command before the step, and the count it reads back. A
 *   format-7 bot would wait on a count no body of its making raises.
 *
 * * `9` — a step may be `ride` (spec-0135 §6): `{vehicle, kind, board, medium,
 *   rate, leave, steering_item?}` — walk to `board`, mount, be carried along
 *   `medium` at `rate`, leave and stand at `leave`. A format-7 bot would refuse
 *   the kind.
 *
 * * `10` — a step may be `choose`: `{npc, pos, command, sets}` — a story
 *   world's dialogue option that completes no objective. Walk to the NPC as a
 *   `talk-to` does, chat `command`, and pass when every `sets` term holds. A
 *   format-9 bot would refuse the kind.
 *
 * * `11` — a `keep_out` row may name its `trigger`; an `expire` step waited
 *   out aboard, after an act from the seat, carries `aboard`, the vehicle the
 *   party sits in, and its `stand` is that seat (spec-0135 §5). A format-10
 *   bot would refuse the key, or walk from the seat.
 *
 * * `12` — a `census` row with `select` carries `cells`: one standable cell
 *   of the box per body it places, no two rows of a step sharing one
 *   (spec-0134 §1). A format-11 bot would refuse the key.
 *
 * * `13` — a `kill` step may carry `unattended`: the world-writing triggers
 *   the path never performs that the fight's own bodies may fire while it is
 *   taken. The die-retry stage takes no death there. A format-12 bot would
 *   refuse the key.
 *
 * * `14` — the path carries `story_bodies`: the bodies whose death the story
 *   reads (an `on_kill`, a census that counts them, every actor), each as the
 *   selector the bot asks the server about a body with. No act of the harness
 *   kills or harms one outside the path's own `kill` of its wave. Required: a
 *   bot without it would have to guess which bodies are story, and that guess
 *   is the compiler's knowledge written where it cannot be right.
 *
 * * `15` — a `collect` step may carry `gathered: true`: the world supplies the
 *   item, nothing stands at `pos` to open, and the bot is handed the item by
 *   command there. A format-14 bot would refuse the key.
 *
 * * `16` — an `interact` step over an area carries `stand`, the stance the
 *   build proved clicks it, and `area`: the cell of its top face, the point
 *   aimed at and the tiles a click may land on, each the one press. A
 *   format-15 bot would refuse the keys.
 *
 * * `17` — a gathered `collect` step whose item a use on a body yields carries
 *   `use: {item, on}`: the bot holds `item` and right-clicks a body of kind
 *   `on` it acquires by the crosshair ray, instead of being handed the item. A
 *   format-16 bot would refuse the key.
 *
 * * `18` — a step whose objective runs a race's course may carry
 *   `race_wait_ticks` (spec-0139 §3–§4): how long after its act the race may
 *   still run; the completion wait is that much longer. A format-17 bot would
 *   refuse the key.
 *
 * * `19` — a step may be `when` (spec-0145 §5.2): `{objective, items, hand,
 *   pos?, stand?, place?}` — walk to `stand` inside `place` where the step
 *   names one, hold `items` with `hand` in the main hand, and wait for the
 *   objective's marker; the condition tick completes it. A format-18 bot would
 *   refuse the kind.
 *
 * * `20` — a `when` step names exactly one of `objective` and `trigger`
 *   (spec-0145 §5.3): a `when` trigger the path performs as an act is waited
 *   on by its own fired marker; a body entering a counted box is such a
 *   trigger over its datum, and `body-enters` is no trigger kind. A format-19
 *   bot would refuse the key.
 *
 * * `21` — a step may be `play` (spec-0147 §9): a play the party is granted
 *   whole, in front of the `when` step it is for — `{play, premise, for,
 *   given, within, transport, steps, then, grant}`. The harness asks every
 *   `given` term, moves to `transport`, hands each step's `yields`, runs
 *   `grant.function` between `grant.before` and `grant.after`, and records
 *   the play as granted, never performed. A format-20 bot would refuse the
 *   kind.
 *
 * * `22` — a `when` step carries `sets` (spec-0148 §7.2): each block the
 *   party sets for its condition, in order — `{cell, block, input, property,
 *   value, hold, stand?}`. The harness makes each `use` and `shot` from its
 *   `stand`, then goes to the step's own stand and makes a value that
 *   `lapses` from there; a `touch` is the stand itself. A format-21 bot would
 *   refuse the key.
 *
 * * `23` — a play's step and every step kind whose acts are inputs of a
 *   player (`reach`, `interact`, `trigger`, `expire`, `when`, `ride`, and a
 *   `collect` gathered by a use on a body the engine stands) is one `perform`
 *   step (spec-0150 §3, §5): `{of, given, steps, passes, tries}`, its inputs
 *   made by the one performer (`executor/perform.ts`) and passed on its
 *   oracles. The `play` step, its `grant` and `transport`, and the `when`
 *   step's `sets` are gone. A format-22 bot would refuse the kind.
 *
 * * `24` — a step may be `wipe` (spec-0153 §2): `{trigger, seat}` — the whole
 *   party falls and comes back. The harness kills every bot of the run, lets
 *   each respawn, holds each to `seat` and passes on the trigger's own marker.
 *   A `fired` oracle of a `when` step may carry `once`: the trigger fires once
 *   in a world, so its marker, heard at any time in the run, passes the step.
 *   And the path names its `harness_tag`: the delve speaks every line meant for
 *   the harness to the players wearing it, and to nobody else. A format-23 bot
 *   would refuse the kind and hear no marker.
 *
 * * `25` — a `when` step may carry `fights`: each wave its condition asks to
 *   fall, `{wave, tag, census, strike, settles, after}`. The harness strikes
 *   its bodies while the step waits, by the `kill` step's own blow, while no
 *   term of `settles` holds and every term of `after` does (`fights.ts`); it
 *   writes nothing the condition reads. A step waiting never meets carries
 *   `unmet`, why, which the step fails with. And one repeatable trigger may be
 *   more than one `trigger` step, each made in its own step's state. A
 *   format-24 bot would refuse the keys.
 *
 * * `26` — the path may carry `confirms` (spec-0156): one row for each act that
 *   asks everybody present first, `{id, act, yes, no, says, steps, ticks}`. Every bot
 *   of the run answers a question by its row (`confirm.ts`), and a step in
 *   `steps` passes only if the question was asked. A format-25 bot would refuse
 *   the key.
 *
 * Rebuild the delve with a current `delvec` to produce a supported path.
 */
export const CRITICAL_PATH_FORMAT_VERSION = 26;

/**
 * One census a step is gated on (spec-0134 §1): the datum, its scoreboard
 * objective (read on `#party`), the selector terms that pick its bodies, the
 * box, and the bodies the step's gate needs inside it.
 */
export interface CensusRow {
  readonly state: string;
  readonly objective: string;
  /** The selector terms that pick the set's bodies — exactly one of this and
   * `riders` is present. */
  readonly select?: string;
  /** spec-0135 §5: the tag of the vehicle whose riders the datum counts. A
   * rider is placed by boarding, never by a teleport, so the row rides on the
   * `ride` step that boards it, and the count is read at the ride's end. */
  readonly riders?: string;
  readonly region: readonly [Vec3Tuple, Vec3Tuple];
  readonly count: number;
  /** Format 12: with `select`, the cells of the box a body is placed on, in
   * order: for a declared set, one per body placed, no cell one another row
   * of the step or a body moved earlier on the path holds; for a census of a
   * kind, every cell those leave, which its stand-ins are summoned into. */
  readonly cells?: readonly Vec3Tuple[];
  /** Format 12: a census of a kind — the entity the harness summons for the
   * act and removes after, never a body some other object owns. */
  readonly standIn?: string;
}

/** The censuses a step is gated on — empty for a step gated on none. */
export function censusOf(step: Step): readonly CensusRow[] {
  return step.census ?? [];
}

/**
 * One body a step is walked beside (spec-0132 §5.3): an `outrun` actor loose
 * while the step is walked, derived by the compiler.
 */
export interface PursuerRow {
  /** The actor id (`actor/<kebab>`). */
  readonly actor: string;
  /** The free body's entity kind, as the actor writes it (`minecraft:warden`). */
  readonly kind: string;
  /** The census function to call (`<ns>:actor_census_<id>`). */
  readonly census: string;
  /** The kind's entrance window in game ticks; 0 for a body with no entrance. */
  readonly entranceTicks: number;
  /** The unleash that looses it could not be dated on this path. */
  readonly undated: boolean;
}

/**
 * The bodies a step is walked beside. Present on the parsed step only when
 * non-empty (an empty row is the default, as an absent `sneak` is); the wire
 * format requires the key on every step.
 */
export interface Pursued {
  readonly pursuers?: readonly PursuerRow[];
  /** The censuses the step is gated on (format 8); absent when none. */
  readonly census?: readonly CensusRow[];
}

/** The bodies a step is walked beside — empty for a step walked beside none. */
export function pursuersOf(step: Step): readonly PursuerRow[] {
  return step.pursuers ?? [];
}

/** The closed set of critical-path step actions (spec-0002 / spec-0001 enum). */
export const STEP_ACTIONS = [
  "select-class",
  "talk-to",
  "choose",
  "kill",
  "collect",
  "rest",
  "witness-strike",
  "loop",
  "mock",
  "wipe",
  "perform",
  "assert-complete",
] as const;

export type StepAction = (typeof STEP_ACTIONS)[number];

/** Absolute block position `[x, y, z]`, resolved by the compiler after placement. */
export type Vec3Tuple = readonly [number, number, number];

/** Select a class by chatting the compiler-assigned `/trigger dw.class set <n>`. */
export interface SelectClassStep extends Pursued {
  readonly action: "select-class";
  readonly class: string;
  /** The exact chat command the bot sends (`bot.chat(command)`). */
  readonly command: string;
}

/**
 * The absolute destination a step's completion teleports the player to, when the
 * next critical objective lives in a different area (gap 8). The compiler emits it
 * as the step's optional `transport` field; the harness waits for the position
 * discontinuity before starting the next step so a cross-area teleport does not
 * race the next step's pathfinding. Absent (undefined) on steps that stay in area.
 */
export type Transport = Vec3Tuple | undefined;

/**
 * v0.4 (spec-0008 gap-7) presentation/stealth markers a walking step may carry.
 * Both are additive and default off, so a v0.2/v0.3 path is byte-identical:
 *   - `sneak` — walk this leg crouched, sprint disabled (stealth envelope).
 *   - `cutsceneSeconds` — after this step completes, the bot may be forced into
 *     spectator and flown up to n seconds (every cutscene its completion
 *     schedules, at any depth); the harness waits for control to return.
 *   - `enRouteCutsceneSeconds` — while this step is under way, something the
 *     route passes (an `approach` trigger, a trap, a loop crossing, a body set
 *     moving earlier arriving) may take control for up to n seconds; the harness
 *     waits it out where it happens and resumes the walk. Control taken during a
 *     step that declares neither number is refused, naming the step.
 * `false`/absent `sneak` is normalized to the key being absent.
 */
export interface PresentationMarkers {
  readonly sneak?: boolean;
  readonly cutsceneSeconds?: number;
  readonly enRouteCutsceneSeconds?: number;
  /**
   * Format 18 (spec-0139 §3–§4): the step's objective runs a race's course and
   * completes when the race is over — up to this many ticks after the step's
   * own act (the race's grace, or its slowest listed racer's walk). The bot's
   * completion wait for the step is that much longer.
   */
  readonly raceWaitTicks?: number;
  /**
   * The volumes this step's walks keep out of (`keep_out`): every `reach`
   * objective the compiler reads as armed while the step is performed and not
   * the step's own, and every walk-fired trigger whose gate holds then and
   * which the path never performs. A body inside one completes the objective
   * out of turn, or fires the trigger and plays another world, so the bot's
   * pathfinder prices every cell such a box's selector reaches as it prices a
   * lethal one. Absent when the step keeps out of none.
   */
  readonly keepOut?: readonly KeepOut[];
}

/**
 * One box a step keeps out of: the act it belongs to — an armed objective
 * (`objective`) or a trigger the path never performs (`trigger`, whose firing
 * volume may be several boxes under one id) — and the box.
 */
export interface KeepOut {
  readonly act: string;
  readonly kind: "objective" | "trigger";
  readonly lo: Vec3Tuple;
  readonly hi: Vec3Tuple;
}

/**
 * The one line a walk states its keep-out by: per act, in the order the step
 * names them, what kind it is, how many boxes it is kept out of by and their
 * bounding box — so a trigger's many-box firing volume reads as one volume.
 */
export function describeKeepOut(keepOut: readonly KeepOut[]): string {
  const acts = new Map<string, { kind: KeepOut["kind"]; n: number; lo: number[]; hi: number[] }>();
  for (const k of keepOut) {
    const a = acts.get(k.act);
    if (a === undefined) {
      acts.set(k.act, { kind: k.kind, n: 1, lo: [...k.lo], hi: [...k.hi] });
    } else {
      a.n += 1;
      for (let i = 0; i < 3; i++) {
        a.lo[i] = Math.min(a.lo[i]!, k.lo[i]!);
        a.hi[i] = Math.max(a.hi[i]!, k.hi[i]!);
      }
    }
  }
  const parts = [...acts].map(([act, a]) => {
    const what = a.kind === "trigger" ? `the firing volume of ${act}` : `the completion volume of ${act}`;
    const boxes = a.n === 1 ? "" : ` (${a.n} boxes within)`;
    return `${what} [${a.lo.join(", ")}]..[${a.hi.join(", ")}]${boxes}`;
  });
  return `${acts.size} volume(s) excluded — ${parts.join("; ")}`;
}

/** Talk to an NPC at `pos`, then chat the compiler-assigned dialog `/trigger`. */
export interface TalkToStep extends PresentationMarkers, Pursued {
  readonly action: "talk-to";
  /** The `obj/<id>` this step must prove complete (format 2). */
  readonly objective: string;
  readonly npc: string;
  readonly pos: Vec3Tuple;
  /** The exact chat command the bot sends (`bot.chat(command)`). */
  readonly command: string;
  /** The buttons pressed before `command`, in order, from the dialog the click
   * opens to the one that offers it; absent when the click opens that one. */
  readonly via?: readonly string[];
  /** Cross-area teleport destination on completion, if any (gap 8). */
  readonly transport?: Transport;
}

/**
 * Take a dialogue option that completes no objective — the choice a story
 * world's selection makes, or the option a flag a later step reads is owed to.
 * Walk to the NPC as {@link TalkToStep} does and chat `command`; the step passes
 * when every `sets` term holds, read on the server as a mock step's terms are.
 */
export interface ChooseStep extends PresentationMarkers, Pursued {
  readonly action: "choose";
  readonly npc: string;
  readonly pos: Vec3Tuple;
  /** The exact chat command the bot sends. */
  readonly command: string;
  /** As {@link TalkToStep.via}. */
  readonly via?: readonly string[];
  /** The flags the option sets, each a term that must hold once it is taken;
   * never empty. */
  readonly sets: readonly GateTerm[];
}

/** Slay a wave: go to `pos`, attack the wave's mobs until the wave is cleared (v0.3). */
export interface KillStep extends PresentationMarkers, Pursued {
  readonly action: "kill";
  /** The `obj/<id>` this step must prove complete (format 2). */
  readonly objective: string;
  readonly wave: string;
  readonly pos: Vec3Tuple;
  /** Entity tag on the wave's mobs (informational; mineflayer cannot read tags). */
  readonly tag: string;
  /** Total mob count in the wave. */
  readonly count: number;
  /**
   * The latest game tick, after the step opens, at which a beat an earlier
   * completion fires seats the wave (`seat_ticks`, the compiler's
   * `combat::seat_ticks`) — absent when nothing seats it later than at once.
   * A muster that reads nothing at the step's open waits this long for the
   * wave before it walks to the anchor.
   */
  readonly seatTicks?: number;
  /**
   * Format 13: the world-writing triggers this path never performs that the
   * fight's own bodies may fire while it is taken (`unattended`, the
   * compiler's `combat::fight_may_fire`) — absent when there is none. A party
   * away from the fight, as a death takes it, leaves them free to fire one,
   * and the run then leaves the world it is judged against, so the die-retry
   * stage takes no death here.
   */
  readonly unattended?: readonly string[];
  /** Cross-area teleport destination on completion, if any (gap 8). */
  readonly transport?: Transport;
}

/**
 * The holder entity a `collect` takes from (spec-0111 §5.4, format 5): its
 * census `kind`, the `slot` the stack is in, the click height that takes it
 * from a stand (absent on a frame, which is hit), and a cell the compiler
 * proved within reach of it and in sight.
 */
export interface CollectHolder {
  readonly kind: "item-frame" | "glow-item-frame" | "armor-stand";
  readonly slot: string;
  readonly clickHeight?: number;
  readonly stance?: Vec3Tuple;
}

/** The holder kinds a format-5 `collect` may name. */
export const HOLDER_KINDS = ["item-frame", "glow-item-frame", "armor-stand"] as const;

/**
 * Collect `count` of `item` from a chest at `pos` (v0.3) — or, when
 * `droppedBy` is set, off the ground the named wave died on (v0.9), or, when
 * `holder` is set, off the frame or stand standing at `pos` (spec-0111).
 */
export interface CollectStep extends PresentationMarkers, Pursued {
  readonly action: "collect";
  /** The `obj/<id>` this step must prove complete (format 2). */
  readonly objective: string;
  readonly item: string;
  readonly count: number;
  readonly pos: Vec3Tuple;
  /**
   * The wave whose declared drop provides the item (v0.9). Present means there
   * is NO container at `pos`: the compiler places none, because the item only
   * exists once the fight is over. The bot walks the ground instead of opening
   * a block that is not there.
   */
  readonly droppedBy?: string;
  /**
   * The world supplies the item (DSL v0.81): a fish off a line, a creature in
   * a bucket. Nothing stands at `pos` to open. With {@link CollectStep.use} the
   * bot performs the act; without it, it is handed the item by command and the
   * run says the act was handed, not performed.
   */
  readonly gathered?: boolean;
  /**
   * The act a gathered item is got by, where it is a use on a body (format
   * 17): hold `item` and right-click a body of kind `on` near `pos`, acquired
   * the way a player's crosshair acquires it.
   */
  readonly use?: GatheredUse;
  /** The holder entity the item is taken from (spec-0111, format 5). */
  readonly holder?: CollectHolder;
  /** Cross-area teleport destination on completion, if any (gap 8). */
  readonly transport?: Transport;
}

/** A use on a body that yields a gathered item (format 17): the held item and the kind. */
export interface GatheredUse {
  /** The item held in the hand, `minecraft:` id. */
  readonly item: string;
  /** The kind of body it is used on, `minecraft:` id. */
  readonly on: string;
}

/**
 * Rest at bonfire `bonfire` (spec-0016 §1). A path EXPORT step: it
 * proves no objective of its own, it performs the player loop the steps after it
 * are proven under.
 *
 * A bonfire only ARMS an affordance; the respawn point moves when the party
 * actually rests. A ladder that walked past every fire without touching one left
 * the checkpoint at world spawn, so a die-retry case respawned on the beach and
 * blew the walk-back budget — judging the campaign for a proof that never
 * performed the loop (bell round 3).
 */
export interface RestStep extends PresentationMarkers, Pursued {
  readonly action: "rest";
  /** Which bonfire, by the compiler's index — names the fire in every diagnostic. */
  readonly bonfire: number;
  readonly anchor: string;
  readonly pos: Vec3Tuple;
  /** The exact chat line the "rest and save" dialog button runs. */
  readonly command: string;
  /**
   * spec-0117: the bonfire's block when it reports its own press (a bell, a
   * button) — the bot presses the block itself; absent, it right-clicks the
   * click box fitted over the block (a campfire).
   */
  readonly block?: string;
  /**
   * spec-0150 §2.1: with `block`, the press as the compiler aimed it — a
   * `use-block` with its stance, its aim and the face the game takes the use
   * on. The bot walks to the stance and makes it; it chooses no face.
   */
  readonly press?: Input;
}

/**
 * gap 8: how close (blocks, per horizontal axis) counts as "arrived at a
 * transport's destination" — the tolerance the executor's arrival predicate
 * (`atTransportDest`) reads, held here so the parser can refuse a hop that
 * predicate could not observe (spec-0083 §4).
 */
export const TRANSPORT_NEAR = 4;

/** The vertical tolerance of the same arrival predicate. */
export const TRANSPORT_NEAR_Y = 4;

/**
 * Witness an assembly's blow (spec-0082 §5.4, §5.7): stand on `pos` for up to
 * `windowTicks` and see what the strike does to the body there. `struck`: the
 * cell is under the limb in the landing region of facing `facing` (of
 * `facingCount`), the facing a body standing there draws, so a blow must take
 * health within the window. `spared`: no body standing there can be selected
 * by the arming region, so nothing is wound up for it and no health is taken.
 * Proves no objective.
 */
export interface WitnessStrikeStep extends Pursued {
  readonly action: "witness-strike";
  /** The assembly whose blow is witnessed. */
  readonly assembly: string;
  readonly expect: "struck" | "spared";
  /** The cell the bot stands on. */
  readonly pos: Vec3Tuple;
  /** How long to stand, in ticks. */
  readonly windowTicks: number;
  /** `struck` only: the pattern step, the facing drawn, the facing count, the
   * root yaw that draws it, and the blow's amount. */
  readonly step?: number;
  readonly facing?: number;
  readonly facingCount?: number;
  readonly yaw?: number;
  readonly amount?: number;
}

/**
 * Exercise a loop (spec-0086 §6): walk to `pos` on the approach, cross the slab
 * at `cross`, be moved by exactly `offset`, and repeat until `times` moves have
 * been seen. The party goes on from `transport` — `cross + offset`, the landing
 * every crossing puts a body down on. A path EXPORT step, like `trigger`: it
 * proves no objective.
 */
export interface LoopStep extends PresentationMarkers, Pursued {
  readonly action: "loop";
  /** The `loop/<id>` exercised. */
  readonly loop: string;
  /** A standable cell on the approach, inside the loop's span, on the route. */
  readonly pos: Vec3Tuple;
  /** The slab cell the route crosses at. */
  readonly cross: Vec3Tuple;
  /** The loop's whole-block offset; never zero. */
  readonly offset: Vec3Tuple;
  /** How many crossings the step makes; at least one. */
  readonly times: number;
  /** `cross + offset`: where the party stands after the step. */
  readonly transport: Vec3Tuple;
}

/** Assert the campaign-completion scoreboard objective holds `value` (terminal step). */
export interface AssertCompleteStep extends Pursued {
  readonly action: "assert-complete";
  /** The sidebar-displayed objective the bot reads. */
  readonly objective: string;
  readonly value: number;
  /**
   * Scheduled-ending tail: the compiler-computed maximum tick offset
   * between the terminal objective completing and `campaign-complete` firing —
   * a `sequence`-scheduled finale (the-wake: 250t) or a `move-npc`/`move-actor`
   * arrival bundle. The completion window must cover it: the window becomes
   * `max(default settle, tail + margin)`. Absent (undefined) for a synchronous
   * ending, which keeps paths that predate the field byte-identical.
   */
  readonly endingTailTicks?: number;
  /**
   * spec-0108 §6.3: what the world the ending left looks like — each aftermath
   * effect of the scene of the ending this path fires, with what it left to
   * look at. Absent for a path whose ending changes nothing.
   */
  readonly aftermath?: readonly AftermathEntry[];
}

/**
 * spec-0108 §6.5: perform an elective act no step kind drives — a shop purchase,
 * a trap's payload, a shortcut's unlock, a fight's `on_kill`, a disarm — by
 * running exactly the engine's own function for its bundle. Every `before` term
 * must hold first and every `after` term once it has run: the state change is
 * asserted, not assumed. Proves no objective and stands nowhere.
 */
export interface MockStep extends Pursued {
  readonly action: "mock";
  /** The act performed, as the branch plan's `entry_deeds` name it. */
  readonly act: string;
  /** Its kind, as the compiler's story model names it (`shop-offer`, `trap`, …). */
  readonly kind: string;
  /** The namespaced function the vanilla interaction would have called. */
  readonly function: string;
  /** The terms that hold in front of the act — what it changes. */
  readonly before: readonly GateTerm[];
  /** The same terms as the act leaves them; never empty. */
  readonly after: readonly GateTerm[];
}

/**
 * spec-0153 §2: the party falls and comes back. Every bot of the run is killed
 * together and respawned; the `wipe` trigger fires once the last of them is
 * back. Proves no objective; the party walks on from `transport` where the
 * trigger's bundle carries it, else from `seat`.
 */
export interface WipeStep extends PresentationMarkers, Pursued {
  readonly action: "wipe";
  /** The `trigger/<id>` performed. */
  readonly trigger: string;
  /** The cell the party comes back on: the seat of the checkpoint in force. */
  readonly seat: Vec3Tuple;
  readonly transport?: Vec3Tuple;
}

/** The kinds of vehicle a ride step names (spec-0135 §1). */
export const VEHICLE_KINDS = ["boat", "minecart", "mount"] as const;
export type VehicleKind = (typeof VEHICLE_KINDS)[number];

/** The verbs a `perform` step re-states as inputs (spec-0150 §5). */
export const PERFORM_VERBS = ["reach", "interact", "trigger", "expire", "when", "ride", "collect"] as const;
export type PerformVerb = (typeof PERFORM_VERBS)[number];

/** What a `perform` step performs: a play of the document, or a verb the engine knows. */
export type PerformOf =
  | {
      /** The `play/<id>` performed. */
      readonly play: string;
      /** The premise's hash (spec-0147 §7): 64 hex digits. */
      readonly premise: string;
      /** What the play is for: the objective or the trigger the next step waits on. */
      readonly for: { readonly objective: string } | { readonly trigger: string };
    }
  | { readonly verb: PerformVerb; readonly id: string };

/**
 * What a `perform` step passes on (spec-0150 §3.1): a reading the harness
 * already takes, written as data.
 */
export type Oracle =
  | { readonly complete: string }
  | { readonly expired: string; readonly within: number }
  /** `once` (a `when` step alone): the trigger fires once in a world, so a marker this run has already heard passes. */
  | { readonly fired: string; readonly once?: true }
  | { readonly holds: readonly GateTerm[]; readonly within: number };

/**
 * Format 25: one wave a `when` step's condition asks to fall. The names are the
 * compiler's own: the harness re-derives none of them.
 */
export interface StepFight {
  /** `wave/<id>`. */
  readonly wave: string;
  /** The tag its bodies wear. */
  readonly tag: string;
  /** The function that counts them. */
  readonly census: string;
  /** The function that strikes one of them, credited to the bot. */
  readonly strike: string;
  /** The terms the fall is for: a body is struck only while none holds. */
  readonly settles: readonly GateTerm[];
  /** The terms that hold before a body may be struck. */
  readonly after: readonly GateTerm[];
}

/**
 * spec-0150 §3: a play's step, or a verb's, as the inputs a player's client
 * makes. The harness asks every `given` term, makes each input with the one
 * performer, and passes on every oracle of `passes`. `tries` is 1 but where
 * the last input is a shot's held `use-item`: the `look` and the `use-item`
 * before the oracle are made again, up to `tries` makings in all.
 */
export interface PerformStep extends PresentationMarkers, Pursued {
  readonly action: "perform";
  readonly of: PerformOf;
  readonly given: readonly GateTerm[];
  readonly steps: readonly Input[];
  readonly passes: readonly Oracle[];
  readonly tries: number;
  /** Where the step's act carries the party (a carry's landing), if it does (gap 8). */
  readonly transport?: Transport;
  /** Format 25: the waves a `when` step's condition asks to fall. */
  readonly fights?: readonly StepFight[];
  /** Format 25: why waiting never meets a `when` step's condition. */
  readonly unmet?: string;
  /**
   * Format 25: what the steps in front of a play start and may still run there
   * (the play's trial lets all of it run out): each step by its index, and how
   * many game ticks after its end everything it started has run out.
   */
  readonly runsOut?: readonly RunsOut[];
}

/** What step `step` starts has run out `ticks` game ticks after its end. */
export interface RunsOut {
  readonly step: number;
  readonly ticks: number;
}

export type Step =
  | SelectClassStep
  | TalkToStep
  | ChooseStep
  | KillStep
  | CollectStep
  | RestStep
  | WitnessStrikeStep
  | LoopStep
  | MockStep
  | WipeStep
  | PerformStep
  | AssertCompleteStep;

/** The `obj/<id>` a step proves complete or lets lapse, when it names one. */
export function stepObjective(step: Step): string | undefined {
  if (step.action === "perform") {
    for (const o of step.passes) {
      if ("complete" in o) return o.complete;
      if ("expired" in o) return o.expired;
    }
    return undefined;
  }
  return "objective" in step && typeof step.objective === "string" && step.action !== "assert-complete"
    ? step.objective
    : undefined;
}

/**
 * The token a step is keyed by in the build's plans (a run-back's, a pulse
 * station's): the objective it proves, or the trigger a `trigger` verb fires.
 */
export function stepToken(step: Step): string | undefined {
  if (step.action === "perform" && "verb" in step.of && step.of.verb === "trigger") return step.of.id;
  return stepObjective(step);
}

/**
 * The trigger a step makes fire, or `undefined`: a pressed or reached one is a
 * `perform` of the `trigger` verb, one that watches a condition a `perform` of
 * the `when` verb, and the party's fall a `wipe` step.
 */
export function stepTrigger(step: Step): string | undefined {
  if (step.action === "wipe") return step.trigger;
  if (step.action !== "perform" || !("verb" in step.of)) return undefined;
  const fires = step.of.verb === "trigger" || step.of.verb === "when";
  return fires && step.of.id.startsWith("trigger/") ? step.of.id : undefined;
}

/** A step as a run log names it: its action and what it is for. */
export function stepLabelOf(step: Step): string {
  if (step.action === "perform") {
    return "play" in step.of ? `perform ${step.of.play}` : `perform ${step.of.verb} ${step.of.id}`;
  }
  const obj = stepObjective(step);
  return obj === undefined ? step.action : `${step.action} ${obj}`;
}

/**
 * The cell the first walked leg of a step ends at, and how a leg is keyed to
 * it: a step that names a `pos` by the leg's `to`; a `perform` step, which
 * carries no `pos`, by its first stance off a seat, the leg's last waypoint.
 */
export function firstLegKey(step: Step): { readonly pos: Vec3Tuple; readonly by: "to" | "end" } | undefined {
  if (step.action === "perform") {
    let aboard = false;
    for (const input of step.steps) {
      if (input.do === "mount") return input.stand === undefined ? undefined : { pos: input.stand, by: "end" };
      if (input.aboard !== undefined) aboard = true;
      if (input.do === "dismount") return undefined;
      if (input.stand !== undefined && !aboard && !input.granted) return { pos: input.stand, by: "end" };
    }
    return undefined;
  }
  return "pos" in step ? { pos: step.pos, by: "to" } : undefined;
}

/**
 * One entity kind the campaign stages as an NPC *and* as something the party
 * fights, with the compiler's account of why it could not be excluded.
 *
 * The bot may swing at these. That is the compiler's ruling, not the harness's:
 * excluding the kind would make the fight it belongs to unwinnable, and a delve
 * that cannot be finished is a worse outcome than a quest-giver taking a hit.
 * The run prints them, so nobody discovers it from a corpse.
 */
export interface AmbiguousBody {
  readonly kind: string;
  readonly why: string;
}

/**
 * The delve's cast statement: which entity kinds are never a combat target.
 *
 * Stated in the client's vocabulary (`mannequin`, `villager`) because that is the
 * only identity a mineflayer bot can read off a body. Compiler-derived from the
 * emitter's own NPC rule; see `combat::non_combatants`.
 */
export interface NonCombatants {
  /** Kinds no body of which is ever a fight. */
  readonly kinds: ReadonlySet<string>;
  /** Kinds that are an NPC body AND a fightable body — excluded, and named. */
  readonly ambiguous: readonly AmbiguousBody[];
  /** How many NPC bodies the compiler examined — the binding count. */
  readonly examined: number;
  /** `examined === 0`. */
  readonly unbound: boolean;
  /** Present exactly when `unbound` — the compiler's own words for the zero. */
  readonly reason?: string;
}

/**
 * One row of the compiler's statement of which bodies the story reads the
 * death of (format 14, `combat::story_bodies_json`).
 */
export interface StoryBody {
  /** The selector terms that pick the bodies, asked of the server with `@s[…]`. */
  readonly select: string;
  /** What the row stands for: a wave, an actor, an NPC or a kind. */
  readonly of: string;
  /** Every read of the death that makes it story, in the compiler's words. */
  readonly reads: readonly string[];
  /** The waves whose bodies the row can match. */
  readonly waves: readonly string[];
}

/** The `story_bodies` block: the rows and the binding count. */
export interface StoryBodies {
  readonly bodies: readonly StoryBody[];
  /** Waves, actors and censuses the statement was asked of. */
  readonly examined: number;
}

export interface CriticalPath {
  readonly version: string;
  /** Contract version; see {@link CRITICAL_PATH_FORMAT_VERSION}. */
  readonly formatVersion: number;
  readonly campaignId: string;
  /** The player tag the delve speaks the harness's lines to: every bot of a run is enrolled under it (`enrolment.ts`). */
  readonly harnessTag: string;
  /** Who the bot may never swing at. Required — see the format-4 note. */
  readonly nonCombatants: NonCombatants;
  /** Whose death the story reads. Required — see the format-14 note. */
  readonly storyBodies: StoryBodies;
  readonly steps: readonly Step[];
  /** Every act that asks everybody present first (format 26); empty when the delve declares none. */
  readonly confirms: readonly ConfirmRow[];
  /**
   * Every watching body (spec-0101 §5.4). The compiler writes the key only for a
   * campaign that declares a watcher, so its absence is the empty record — the
   * delve declares none — and the binding line states the zero.
   */
  readonly watchers: readonly Watcher[];
}

/**
 * Raised when `critical-path.json` is structurally invalid. The message names a
 * JSON-pointer-style path to the offending location.
 */
export class CriticalPathParseError extends Error {
  override readonly name = "CriticalPathParseError";
  /** JSON-pointer-style location of the fault (e.g. `/steps/1/pos/2`). */
  readonly pointer: string;

  constructor(pointer: string, detail: string) {
    super(`critical-path${pointer} ${detail}`);
    this.pointer = pointer;
  }
}

/** A collect step's `use` (format 17): exactly `item` and `on`, both strings. */
function parseGatheredUse(value: unknown, pointer: string): GatheredUse {
  if (!isRecord(value)) fail(pointer, `must be an object, got ${describe(value)}`);
  rejectUnknownKeys(value, ["item", "on"], pointer);
  return { item: requireString(value, "item", pointer), on: requireString(value, "on", pointer) };
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function fail(pointer: string, detail: string): never {
  throw new CriticalPathParseError(pointer, detail);
}

function requireObject(
  value: unknown,
  pointer: string,
): Record<string, unknown> {
  if (!isRecord(value)) {
    fail(pointer, `must be an object, got ${describe(value)}`);
  }
  return value;
}

function requireString(
  obj: Record<string, unknown>,
  key: string,
  pointer: string,
): string {
  const value = obj[key];
  if (typeof value !== "string") {
    fail(`${pointer}/${key}`, `must be a string, got ${describe(value)}`);
  }
  if (value.length === 0) {
    fail(`${pointer}/${key}`, "must be a non-empty string");
  }
  return value;
}

function requireInteger(
  obj: Record<string, unknown>,
  key: string,
  pointer: string,
): number {
  const value = obj[key];
  if (typeof value !== "number" || !Number.isInteger(value)) {
    fail(`${pointer}/${key}`, `must be an integer, got ${describe(value)}`);
  }
  return value;
}

/** An absolute `[x, y, z]` block position. */
function requirePos(
  obj: Record<string, unknown>,
  pointer: string,
): Vec3Tuple {
  const value = obj["pos"];
  if (!Array.isArray(value)) {
    fail(`${pointer}/pos`, `must be an array, got ${describe(value)}`);
  }
  if (value.length !== 3) {
    fail(`${pointer}/pos`, `must have exactly 3 elements, got ${value.length}`);
  }
  const coords = value.map((entry, i) => {
    const at = `${pointer}/pos/${i}`;
    if (typeof entry !== "number" || !Number.isFinite(entry)) {
      fail(at, `must be a finite number, got ${describe(entry)}`);
    }
    return entry;
  });
  return [coords[0]!, coords[1]!, coords[2]!];
}

/** A named `[x, y, z]` field, same coordinate shape as `pos`. */
/**
 * spec-0148 §7.2: a `when` step's `sets` — every row's keys known, its input
 * one of {@link ENTRY_INPUTS}, its hold `stays`, `while` or `lapses=<ticks>`;
 * a `touch` names no stand, a `use` or a `shot` names one unless its value
 * lapses on a step with a place.
 */
function requireVec3(
  obj: Record<string, unknown>,
  key: string,
  pointer: string,
): Vec3Tuple {
  const value = obj[key];
  if (!Array.isArray(value)) {
    fail(`${pointer}/${key}`, `must be an array, got ${describe(value)}`);
  }
  if (value.length !== 3) {
    fail(`${pointer}/${key}`, `must have exactly 3 elements, got ${value.length}`);
  }
  const coords = value.map((entry, i) => {
    const at = `${pointer}/${key}/${i}`;
    if (typeof entry !== "number" || !Number.isFinite(entry)) {
      fail(at, `must be a finite number, got ${describe(entry)}`);
    }
    return entry;
  });
  return [coords[0]!, coords[1]!, coords[2]!];
}

/**
 * An `interact` step's area (format 16): `stand` and `area` together or
 * neither — a click over an area is made from the stance the build proved, and
 * a stance with no area to click is nothing to act on.
 */
/**
 * The optional `transport: [x, y, z]` marker (gap 8): the absolute destination a
 * step's completion teleports the player to. Returns a spreadable object — `{}`
 * when the field is absent (so a step with no transport is byte-identical to the
 * pre-gap-8 shape, with no `transport` key at all), or `{ transport: [x,y,z] }`
 * when present. Same coordinate shape as `pos`.
 */
function transportFields(
  obj: Record<string, unknown>,
  pointer: string,
): { transport?: Vec3Tuple } {
  const value = obj["transport"];
  if (value === undefined) {
    return {};
  }
  if (!Array.isArray(value)) {
    fail(`${pointer}/transport`, `must be an array, got ${describe(value)}`);
  }
  if (value.length !== 3) {
    fail(`${pointer}/transport`, `must have exactly 3 elements, got ${value.length}`);
  }
  const coords = value.map((entry, i) => {
    const at = `${pointer}/transport/${i}`;
    if (typeof entry !== "number" || !Number.isFinite(entry)) {
      fail(at, `must be a finite number, got ${describe(entry)}`);
    }
    return entry;
  });
  return { transport: [coords[0]!, coords[1]!, coords[2]!] };
}

/**
 * The v0.4 presentation/stealth markers (spec-0008 gap-7): optional `sneak: true`
 * and `cutscene_seconds: <positive int>`. Returns a spreadable object so an absent
 * marker leaves no key at all (`false` sneak is normalized to absent — treated as
 * the default). Same additive philosophy as `transportFields`.
 */
function presentationFields(
  obj: Record<string, unknown>,
  pointer: string,
): PresentationMarkers {
  const out: {
    sneak?: boolean;
    cutsceneSeconds?: number;
    enRouteCutsceneSeconds?: number;
    raceWaitTicks?: number;
    keepOut?: readonly KeepOut[];
  } = {};
  const sneak = obj["sneak"];
  if (sneak !== undefined) {
    if (typeof sneak !== "boolean") {
      fail(`${pointer}/sneak`, `must be a boolean, got ${describe(sneak)}`);
    }
    if (sneak) out.sneak = true; // false ≡ absent (default)
  }
  const cutscene = obj["cutscene_seconds"];
  if (cutscene !== undefined) {
    if (typeof cutscene !== "number" || !Number.isInteger(cutscene) || cutscene <= 0) {
      fail(
        `${pointer}/cutscene_seconds`,
        `must be a positive integer, got ${describe(cutscene)}`,
      );
    }
    out.cutsceneSeconds = cutscene;
  }
  const enRoute = obj["en_route_cutscene_seconds"];
  if (enRoute !== undefined) {
    if (typeof enRoute !== "number" || !Number.isInteger(enRoute) || enRoute <= 0) {
      fail(
        `${pointer}/en_route_cutscene_seconds`,
        `must be a positive integer, got ${describe(enRoute)}`,
      );
    }
    out.enRouteCutsceneSeconds = enRoute;
  }
  const raceWait = obj["race_wait_ticks"];
  if (raceWait !== undefined) {
    if (typeof raceWait !== "number" || !Number.isInteger(raceWait) || raceWait <= 0) {
      fail(`${pointer}/race_wait_ticks`, `must be a positive integer, got ${describe(raceWait)}`);
    }
    out.raceWaitTicks = raceWait;
  }
  const keepOut = obj["keep_out"];
  if (keepOut !== undefined) {
    if (!Array.isArray(keepOut) || keepOut.length === 0) {
      fail(`${pointer}/keep_out`, `must be a non-empty array when present, got ${describe(keepOut)}`);
    }
    out.keepOut = keepOut.map((k, i) => {
      const at = `${pointer}/keep_out/${i}`;
      if (typeof k !== "object" || k === null || Array.isArray(k)) {
        fail(at, `must be an object, got ${describe(k)}`);
      }
      const row = k as Record<string, unknown>;
      rejectUnknownKeys(row, ["objective", "trigger", "lo", "hi"], at);
      if ((row["objective"] === undefined) === (row["trigger"] === undefined)) {
        fail(at, "must name exactly one of `objective` and `trigger`");
      }
      let act: string;
      let kind: KeepOut["kind"];
      if (row["trigger"] !== undefined) {
        act = requireString(row, "trigger", at);
        if (!/^trigger\/[a-z0-9]+(?:-[a-z0-9]+)*$/.test(act)) {
          fail(`${at}/trigger`, `must be a \`trigger/<kebab>\` trigger id, got ${JSON.stringify(act)}`);
        }
        kind = "trigger";
      } else {
        act = requireObjectiveId(row, at);
        kind = "objective";
      }
      const lo = requireVec3(row, "lo", at);
      const hi = requireVec3(row, "hi", at);
      if (lo.some((v, a) => v > hi[a]!)) {
        fail(at, `lo [${lo.join(", ")}] must not exceed hi [${hi.join(", ")}] on any axis`);
      }
      return { act, kind, lo, hi };
    });
  }
  return out;
}

/** One scoreboard term of a mock step, in the death plan's `GateTerm` shape. */
function requireTerm(v: unknown, pointer: string): GateTerm {
  if (typeof v !== "object" || v === null || Array.isArray(v)) {
    fail(pointer, `must be an object, got ${describe(v)}`);
  }
  const t = v as Record<string, unknown>;
  rejectUnknownKeys(t, ["objective", "holder", "min", "max", "negate"], pointer);
  const bound = (key: "min" | "max"): number | undefined => {
    const b = t[key];
    if (b === null || b === undefined) return undefined;
    if (!Number.isInteger(b)) fail(`${pointer}/${key}`, `must be an integer or null, got ${describe(b)}`);
    return b as number;
  };
  const min = bound("min");
  const max = bound("max");
  if (min === undefined && max === undefined) {
    fail(pointer, "a term with both ends open matches every value and asserts nothing");
  }
  const negate = t["negate"];
  if (typeof negate !== "boolean") fail(`${pointer}/negate`, `must be a boolean, got ${describe(negate)}`);
  return {
    objective: requireString(t, "objective", pointer),
    holder: requireString(t, "holder", pointer),
    min,
    max,
    negate,
  };
}

/**
 * The `objective` field an objective-bearing step carries (format 2): the
 * `obj/<kebab>` id whose anchored completion marker proves this step. Validated
 * against the DSL id syntax so a malformed id fails at parse time rather than as an
 * unexplained marker timeout mid-run — the harness only ever compares it, never
 * derives anything from it.
 */
function requireObjectiveId(
  obj: Record<string, unknown>,
  pointer: string,
): string {
  const value = requireString(obj, "objective", pointer);
  if (!/^obj\/[a-z0-9]+(?:-[a-z0-9]+)*$/.test(value)) {
    fail(
      `${pointer}/objective`,
      `must be an \`obj/<kebab>\` objective id, got ${JSON.stringify(value)}`,
    );
  }
  return value;
}

/** The `scoreboard: { objective, value }` object on assert-complete. */
function requireScoreboard(
  obj: Record<string, unknown>,
  pointer: string,
): { objective: string; value: number } {
  const board = requireObject(obj["scoreboard"], `${pointer}/scoreboard`);
  rejectUnknownKeys(board, ["objective", "value"], `${pointer}/scoreboard`);
  return {
    objective: requireString(board, "objective", `${pointer}/scoreboard`),
    value: requireInteger(board, "value", `${pointer}/scoreboard`),
  };
}

/**
 * A format-5 `collect` step's `holder` (spec-0111 §5.4). A stand names the
 * height to click; a frame, which is hit, names none.
 */
function parseHolder(value: unknown, pointer: string): CollectHolder {
  if (!isRecord(value)) {
    fail(pointer, `must be an object, got ${describe(value)}`);
  }
  rejectUnknownKeys(value, ["kind", "slot", "click_height", "stance"], pointer);
  const kind = requireString(value, "kind", pointer);
  if (!(HOLDER_KINDS as readonly string[]).includes(kind)) {
    fail(`${pointer}/kind`, `must be one of ${HOLDER_KINDS.join(", ")}, got ${JSON.stringify(kind)}`);
  }
  const slot = requireString(value, "slot", pointer);
  const click = value["click_height"];
  if (click !== undefined && (typeof click !== "number" || !Number.isFinite(click))) {
    fail(`${pointer}/click_height`, `must be a finite number, got ${describe(click)}`);
  }
  if (kind === "armor-stand" && click === undefined) {
    fail(`${pointer}/click_height`, "is required on an armour stand: which band a click lands in is the compiler's knowledge");
  }
  const stance = value["stance"] === undefined ? undefined : requireVec3(value, "stance", pointer);
  return {
    kind: kind as CollectHolder["kind"],
    slot,
    ...(click === undefined ? {} : { clickHeight: click as number }),
    ...(stance === undefined ? {} : { stance }),
  };
}

function rejectUnknownKeys(
  obj: Record<string, unknown>,
  allowed: readonly string[],
  pointer: string,
): void {
  for (const key of Object.keys(obj)) {
    if (!allowed.includes(key)) {
      fail(`${pointer}/${key}`, "is not a recognized field for this action");
    }
  }
}

/** A step's `pursuers` (format 6): required, each row whole. */
function parsePursuers(value: unknown, pointer: string): PursuerRow[] {
  if (value === undefined) {
    fail(
      pointer,
      "is required on every step (format 6): a step that cannot say which bodies it is " +
        "walked beside cannot be walked under the pursuit rule",
    );
  }
  if (!Array.isArray(value)) {
    fail(pointer, `must be an array, got ${describe(value)}`);
  }
  return value.map((row, i) => {
    const at = `${pointer}/${i}`;
    if (!isRecord(row)) fail(at, `must be an object, got ${describe(row)}`);
    rejectUnknownKeys(row, ["actor", "kind", "census", "entrance_ticks", "undated"], at);
    const actor = requireString(row, "actor", at);
    if (!/^actor\/[a-z0-9]+(?:-[a-z0-9]+)*$/.test(actor)) {
      fail(`${at}/actor`, `must be an \`actor/<kebab>\` id, got ${JSON.stringify(actor)}`);
    }
    const entranceTicks = requireInteger(row, "entrance_ticks", at);
    if (entranceTicks < 0) fail(`${at}/entrance_ticks`, `must not be negative, got ${entranceTicks}`);
    const undated = row["undated"];
    if (undated !== undefined && undated !== true) {
      fail(`${at}/undated`, `must be \`true\` when present, got ${describe(undated)}`);
    }
    return {
      actor,
      kind: requireString(row, "kind", at),
      census: requireString(row, "census", at),
      entranceTicks,
      undated: undated === true,
    };
  });
}

/** A step's `census` (format 8): optional, each row whole. */
export function parseCensus(value: unknown, pointer: string): CensusRow[] {
  if (value === undefined) return [];
  if (!Array.isArray(value)) {
    fail(pointer, `must be an array, got ${describe(value)}`);
  }
  return value.map((row, i) => {
    const at = `${pointer}/${i}`;
    if (!isRecord(row)) fail(at, `must be an object, got ${describe(row)}`);
    rejectUnknownKeys(row, ["state", "objective", "select", "riders", "region", "count", "cells", "stand_in"], at);
    const select = row["select"];
    const riders = row["riders"];
    if ((select === undefined) === (riders === undefined)) {
      fail(at, "carries exactly one of `select` (bodies put in the box) and `riders` (a vehicle boarded)");
    }
    if (riders !== undefined && (typeof riders !== "string" || !/^dw_vehicle_[a-z0-9_]+$/.test(riders))) {
      fail(`${at}/riders`, `must be a vehicle's tag (\`dw_vehicle_<id>\`), got ${describe(riders)}`);
    }
    const region = row["region"];
    if (!Array.isArray(region) || region.length !== 2) {
      fail(`${at}/region`, `must be [lo, hi], got ${describe(region)}`);
    }
    const count = requireInteger(row, "count", at);
    if (count < 0) fail(`${at}/count`, `must not be negative, got ${count}`);
    const rawCells = row["cells"];
    if (select !== undefined && !Array.isArray(rawCells)) {
      fail(`${at}/cells`, `a row placed by teleport carries its cells, got ${describe(rawCells)}`);
    }
    if (select === undefined && rawCells !== undefined) {
      fail(`${at}/cells`, "a riders row is placed by boarding and carries no cells");
    }
    const cells: Vec3Tuple[] | undefined = Array.isArray(rawCells)
      ? rawCells.map((c, k) => requireVec3({ c }, "c", `${at}/cells/${k}`))
      : undefined;
    return {
      state: requireString(row, "state", at),
      objective: requireString(row, "objective", at),
      ...(select === undefined ? {} : { select: requireString(row, "select", at) }),
      ...(riders === undefined ? {} : { riders: riders as string }),
      region: [
        requireVec3({ lo: region[0] }, "lo", `${at}/region`),
        requireVec3({ hi: region[1] }, "hi", `${at}/region`),
      ],
      count,
      ...(cells === undefined ? {} : { cells }),
      ...(row["stand_in"] === undefined ? {} : { standIn: requireString(row, "stand_in", at) }),
    };
  });
}

function parseStep(value: unknown, pointer: string): Step {
  const obj = requireObject(value, pointer);
  const pursuers = parsePursuers(obj["pursuers"], `${pointer}/pursuers`);
  const census = parseCensus(obj["census"], `${pointer}/census`);
  const body: Record<string, unknown> = { ...obj };
  delete body["pursuers"];
  delete body["census"];
  let step = parseStepBody(body, pointer);
  if (pursuers.length > 0) step = { ...step, pursuers };
  if (census.length > 0) step = { ...step, census };
  return step;
}

/** A talk's `via`: absent, or a non-empty array of commands. */
function viaField(obj: Record<string, unknown>, pointer: string): { via?: readonly string[] } {
  const via = obj["via"];
  if (via === undefined) return {};
  if (!(Array.isArray(via) && via.length > 0 && via.every((c) => typeof c === "string" && c.length > 0))) {
    fail(`${pointer}/via`, `must be a non-empty array of commands when present, got ${describe(via)}`);
  }
  return { via: via as string[] };
}

function parseStepBody(value: unknown, pointer: string): Step {
  const obj = requireObject(value, pointer);
  const action = obj["action"];
  if (typeof action !== "string") {
    fail(`${pointer}/action`, `must be a string, got ${describe(action)}`);
  }
  switch (action) {
    case "select-class": {
      rejectUnknownKeys(obj, ["action", "class", "command"], pointer);
      return {
        action: "select-class",
        class: requireString(obj, "class", pointer),
        command: requireString(obj, "command", pointer),
      };
    }
    case "talk-to": {
      rejectUnknownKeys(
        obj,
        ["action", "objective", "npc", "pos", "command", "via", "transport", "sneak", "cutscene_seconds", "en_route_cutscene_seconds", "race_wait_ticks", "keep_out"],
        pointer,
      );
      return {
        action: "talk-to",
        objective: requireObjectiveId(obj, pointer),
        npc: requireString(obj, "npc", pointer),
        pos: requirePos(obj, pointer),
        command: requireString(obj, "command", pointer),
        ...viaField(obj, pointer),
        ...transportFields(obj, pointer),
        ...presentationFields(obj, pointer),
      };
    }
    case "choose": {
      rejectUnknownKeys(
        obj,
        ["action", "npc", "pos", "command", "via", "sets", "transport", "sneak", "cutscene_seconds", "en_route_cutscene_seconds", "keep_out"],
        pointer,
      );
      const raw = obj["sets"];
      if (!Array.isArray(raw)) fail(`${pointer}/sets`, `must be an array, got ${describe(raw)}`);
      if (raw.length === 0) {
        fail(`${pointer}/sets`, "a choice that sets nothing proves nothing — the compiler exports none");
      }
      return {
        action: "choose",
        npc: requireString(obj, "npc", pointer),
        pos: requirePos(obj, pointer),
        command: requireString(obj, "command", pointer),
        ...viaField(obj, pointer),
        sets: raw.map((t, i) => requireTerm(t, `${pointer}/sets/${i}`)),
        ...transportFields(obj, pointer),
        ...presentationFields(obj, pointer),
      };
    }
    case "kill": {
      rejectUnknownKeys(
        obj,
        ["action", "objective", "wave", "pos", "tag", "count", "seat_ticks", "unattended", "transport", "sneak", "cutscene_seconds", "en_route_cutscene_seconds", "race_wait_ticks", "keep_out"],
        pointer,
      );
      const seat = obj["seat_ticks"];
      if (seat !== undefined && (typeof seat !== "number" || !Number.isInteger(seat) || seat <= 0)) {
        fail(`${pointer}/seat_ticks`, `must be a positive integer when present, got ${describe(seat)}`);
      }
      const unattended = obj["unattended"];
      if (
        unattended !== undefined &&
        !(
          Array.isArray(unattended) &&
          unattended.length > 0 &&
          unattended.every((t) => typeof t === "string" && t.length > 0)
        )
      ) {
        fail(
          `${pointer}/unattended`,
          `must be a non-empty list of trigger ids when present, got ${describe(unattended)}`,
        );
      }
      return {
        action: "kill",
        objective: requireObjectiveId(obj, pointer),
        wave: requireString(obj, "wave", pointer),
        pos: requirePos(obj, pointer),
        tag: requireString(obj, "tag", pointer),
        count: requireInteger(obj, "count", pointer),
        ...(seat === undefined ? {} : { seatTicks: seat as number }),
        ...(unattended === undefined ? {} : { unattended: unattended as string[] }),
        ...transportFields(obj, pointer),
        ...presentationFields(obj, pointer),
      };
    }
    case "collect": {
      rejectUnknownKeys(
        obj,
        [
          "action",
          "objective",
          "item",
          "count",
          "pos",
          "dropped_by",
          "gathered",
          "use",
          "holder",
          "transport",
          "sneak",
          "cutscene_seconds",
          "en_route_cutscene_seconds", "race_wait_ticks",
          "keep_out",
        ],
        pointer,
      );
      const droppedBy = obj["dropped_by"];
      if (droppedBy !== undefined && typeof droppedBy !== "string") {
        fail(`${pointer}/dropped_by`, `must be a string, got ${describe(droppedBy)}`);
      }
      const gathered = obj["gathered"];
      if (gathered !== undefined && gathered !== true) {
        fail(`${pointer}/gathered`, `must be true when present, got ${describe(gathered)}`);
      }
      const use = obj["use"] === undefined ? undefined : parseGatheredUse(obj["use"], `${pointer}/use`);
      if (use !== undefined && gathered !== true) {
        fail(`${pointer}/use`, "is the act a gathered item is got by, and the step is not `gathered`");
      }
      const holder = obj["holder"] === undefined ? undefined : parseHolder(obj["holder"], `${pointer}/holder`);
      return {
        action: "collect",
        objective: requireObjectiveId(obj, pointer),
        item: requireString(obj, "item", pointer),
        count: requireInteger(obj, "count", pointer),
        pos: requirePos(obj, pointer),
        ...(droppedBy === undefined ? {} : { droppedBy }),
        ...(gathered === undefined ? {} : { gathered: true }),
        ...(use === undefined ? {} : { use }),
        ...(holder === undefined ? {} : { holder }),
        ...transportFields(obj, pointer),
        ...presentationFields(obj, pointer),
      };
    }
    case "rest": {
      rejectUnknownKeys(
        obj,
        ["action", "bonfire", "anchor", "pos", "command", "block", "press", "sneak", "cutscene_seconds", "en_route_cutscene_seconds", "keep_out"],
        pointer,
      );
      let press: Input | undefined;
      if (obj["press"] !== undefined) {
        try {
          press = parseInput(obj["press"], `${pointer}/press`);
        } catch (e) {
          if (e instanceof InputParseError) fail(e.pointer, e.message.slice(e.pointer.length + 2));
          throw e;
        }
        if (press.do !== "use-block" || press.stand === undefined) {
          fail(`${pointer}/press`, `must be a \`use-block\` made from a stance, got \`${press.do}\``);
        }
      }
      const bonfire = obj["bonfire"];
      if (!Number.isInteger(bonfire) || (bonfire as number) < 0) {
        fail(`${pointer}/bonfire`, `must be a non-negative integer, got ${describe(bonfire)}`);
      }
      const block = obj["block"];
      if (block !== undefined && (typeof block !== "string" || block.length === 0)) {
        fail(`${pointer}/block`, `must be a block id, got ${describe(block)}`);
      }
      if ((block === undefined) !== (press === undefined)) {
        fail(`${pointer}`, "a rest pressed on its block states both its `block` and its `press`, or neither");
      }
      return {
        action: "rest",
        bonfire: bonfire as number,
        anchor: requireString(obj, "anchor", pointer),
        pos: requirePos(obj, pointer),
        command: requireString(obj, "command", pointer),
        ...(typeof block === "string" ? { block } : {}),
        ...(press !== undefined ? { press } : {}),
        ...presentationFields(obj, pointer),
      };
    }
    case "witness-strike": {
      const expect = obj["expect"];
      if (expect !== "struck" && expect !== "spared") {
        fail(`${pointer}/expect`, `must be "struck" or "spared", got ${describe(expect)}`);
      }
      rejectUnknownKeys(
        obj,
        expect === "struck"
          ? ["action", "assembly", "expect", "pos", "window_ticks", "step", "facing", "facing_count", "yaw", "amount"]
          : ["action", "assembly", "expect", "pos", "window_ticks"],
        pointer,
      );
      const window = obj["window_ticks"];
      if (!Number.isInteger(window) || (window as number) <= 0) {
        fail(`${pointer}/window_ticks`, `must be a positive integer, got ${describe(window)}`);
      }
      const int = (key: string): number => {
        const v = obj[key];
        if (!Number.isInteger(v) || (v as number) < 0) {
          fail(`${pointer}/${key}`, `must be a non-negative integer, got ${describe(v)}`);
        }
        return v as number;
      };
      const base = {
        action: "witness-strike" as const,
        assembly: requireString(obj, "assembly", pointer),
        expect: expect as "struck" | "spared",
        pos: requirePos(obj, pointer),
        windowTicks: window as number,
      };
      if (expect === "spared") return base;
      const yaw = obj["yaw"];
      if (typeof yaw !== "number" || !Number.isFinite(yaw)) {
        fail(`${pointer}/yaw`, `must be a number, got ${describe(yaw)}`);
      }
      return {
        ...base,
        step: int("step"),
        facing: int("facing"),
        facingCount: int("facing_count"),
        yaw,
        amount: int("amount"),
      };
    }
    case "loop": {
      rejectUnknownKeys(
        obj,
        ["action", "loop", "pos", "cross", "offset", "times", "transport", "cutscene_seconds", "en_route_cutscene_seconds", "keep_out"],
        pointer,
      );
      const loop = requireString(obj, "loop", pointer);
      if (!/^loop\/[a-z0-9]+(?:-[a-z0-9]+)*$/.test(loop)) {
        fail(`${pointer}/loop`, `must be a \`loop/<kebab>\` id, got ${JSON.stringify(loop)}`);
      }
      const offset = requireVec3(obj, "offset", pointer);
      if (offset.every((c) => c === 0)) {
        fail(`${pointer}/offset`, "must not be zero: a loop moves a body somewhere");
      }
      const times = obj["times"];
      if (!Number.isInteger(times) || (times as number) < 1) {
        fail(`${pointer}/times`, `must be an integer of at least 1, got ${describe(times)}`);
      }
      const cross = requireVec3(obj, "cross", pointer);
      // One reading of `transport` for every carried step (spec-0086 §5.4): the
      // same field a crossing and a link name, required here because an
      // exercise always puts the party down somewhere.
      const { transport } = transportFields(obj, pointer);
      if (transport === undefined) {
        fail(`${pointer}/transport`, "a loop step names where the party stands after it (`transport`)");
      }
      if (transport.some((c, i) => c !== cross[i]! + offset[i]!)) {
        fail(
          `${pointer}/transport`,
          `must be cross + offset (${JSON.stringify(cross.map((c, i) => c + offset[i]!))}), ` +
            `got ${JSON.stringify(transport)}`,
        );
      }
      return {
        action: "loop",
        loop,
        pos: requirePos(obj, pointer),
        cross,
        offset,
        times: times as number,
        transport,
        ...presentationFields(obj, pointer),
      };
    }
    case "mock": {
      rejectUnknownKeys(obj, ["action", "act", "kind", "function", "before", "after"], pointer);
      const fn = requireString(obj, "function", pointer);
      if (!/^[a-z0-9_.-]+:[a-z0-9_./-]+$/.test(fn)) {
        fail(`${pointer}/function`, `must be a namespaced function id, got ${JSON.stringify(fn)}`);
      }
      const terms = (key: "before" | "after"): GateTerm[] => {
        const raw = obj[key];
        if (!Array.isArray(raw)) fail(`${pointer}/${key}`, `must be an array, got ${describe(raw)}`);
        return raw.map((t, i) => requireTerm(t, `${pointer}/${key}/${i}`));
      };
      const before = terms("before");
      const after = terms("after");
      if (after.length === 0) {
        fail(
          `${pointer}/after`,
          "a mock that changes nothing asserts nothing — the compiler exports no mock for such an act",
        );
      }
      // Every score the act moves is read on both sides of it. `before` may name
      // more: what a deed in front of the act gives its gate, which the act waits
      // for and does not change.
      const read = new Set(before.map((t) => `${t.holder} ${t.objective}`));
      const unread = after.map((t) => `${t.holder} ${t.objective}`).filter((t) => !read.has(t));
      if (unread.length > 0) {
        fail(`${pointer}/before`, `must read every score \`after\` asserts, and names none of: ${unread.join(", ")}`);
      }
      return {
        action: "mock",
        act: requireString(obj, "act", pointer),
        kind: requireString(obj, "kind", pointer),
        function: fn,
        before,
        after,
      };
    }
    case "wipe": {
      rejectUnknownKeys(
        obj,
        ["action", "trigger", "seat", "transport", "cutscene_seconds", "keep_out"],
        pointer,
      );
      const trigger = requireString(obj, "trigger", pointer);
      if (!/^trigger\/[a-z0-9]+(?:-[a-z0-9]+)*$/.test(trigger)) {
        fail(`${pointer}/trigger`, `must be a \`trigger/<kebab>\` id, got ${JSON.stringify(trigger)}`);
      }
      return {
        action: "wipe",
        trigger,
        seat: requireVec3(obj, "seat", pointer),
        ...transportFields(obj, pointer),
        ...presentationFields(obj, pointer),
      };
    }
    case "perform": {
      return parsePerformStep(obj, pointer);
    }
    case "assert-complete": {
      rejectUnknownKeys(obj, ["action", "scoreboard", "ending_tail_ticks", "aftermath"], pointer);
      const board = requireScoreboard(obj, pointer);
      const tail = obj["ending_tail_ticks"];
      if (tail !== undefined) {
        if (typeof tail !== "number" || !Number.isInteger(tail) || tail <= 0) {
          fail(
            `${pointer}/ending_tail_ticks`,
            `must be a positive integer, got ${describe(tail)}`,
          );
        }
      }
      const rawAftermath = obj["aftermath"];
      let aftermath: AftermathEntry[] | undefined;
      if (rawAftermath !== undefined) {
        if (!Array.isArray(rawAftermath)) {
          fail(`${pointer}/aftermath`, `must be an array, got ${describe(rawAftermath)}`);
        }
        aftermath = rawAftermath.map((a, i) => parseAftermathEntry(a, `${pointer}/aftermath/${i}`));
      }
      return {
        action: "assert-complete",
        objective: board.objective,
        value: board.value,
        ...(tail !== undefined ? { endingTailTicks: tail as number } : {}),
        ...(aftermath !== undefined ? { aftermath } : {}),
      };
    }
    default:
      fail(
        `${pointer}/action`,
        `must be one of ${STEP_ACTIONS.join(", ")}, got ${JSON.stringify(action)}`,
      );
  }
}

/**
 * Validate and normalize a parsed JSON value into a {@link CriticalPath}. Throws
 * {@link CriticalPathParseError} on any structural fault. Does NOT check step
 * ordering invariants — see `validateStepOrder` in `sequencer.ts`.
 */
/** The keys a `perform` step may carry (spec-0150 §3): no `grant`, no `transport` of a play. */
const PERFORM_KEYS = [
  "action",
  "of",
  "given",
  "steps",
  "passes",
  "tries",
  "transport",
  "keep_out",
  "cutscene_seconds",
  "en_route_cutscene_seconds",
  "race_wait_ticks",
  "fights",
  "unmet",
  "runs_out",
] as const;

/** Format 25: the steps whose timelines a play is performed after, and of no other step. */
function parseRunsOut(obj: Record<string, unknown>, pointer: string, isPlay: boolean): Pick<PerformStep, "runsOut"> {
  const raw = obj["runs_out"];
  if (raw === undefined) return {};
  if (!isPlay) fail(`${pointer}/runs_out`, "is stated of a play alone");
  if (!Array.isArray(raw) || raw.length === 0) fail(`${pointer}/runs_out`, `must be a non-empty array, got ${describe(raw)}`);
  const own = Number(/\/steps\/(\d+)$/.exec(pointer)?.[1] ?? Number.POSITIVE_INFINITY);
  const runsOut = raw.map((r: unknown, k: number): RunsOut => {
    const at = `${pointer}/runs_out/${k}`;
    if (typeof r !== "object" || r === null || Array.isArray(r)) fail(at, `must be an object, got ${describe(r)}`);
    const row = r as Record<string, unknown>;
    rejectUnknownKeys(row, ["step", "ticks"], at);
    const { step, ticks } = row;
    if (typeof step !== "number" || !Number.isInteger(step) || step < 0 || step >= own) {
      fail(`${at}/step`, `must be the index of a step in front of this one, got ${describe(step)}`);
    }
    if (typeof ticks !== "number" || !Number.isInteger(ticks) || ticks < 1) {
      fail(`${at}/ticks`, `must be a positive integer, got ${describe(ticks)}`);
    }
    return { step, ticks };
  });
  return { runsOut };
}

/** Format 25: the fights of a `when` step, and of no other. */
function parseFights(obj: Record<string, unknown>, pointer: string, waits: boolean): Pick<PerformStep, "fights" | "unmet"> {
  const raw = obj["fights"];
  const unmet = obj["unmet"];
  if ((raw !== undefined || unmet !== undefined) && !waits) {
    fail(`${pointer}/${raw !== undefined ? "fights" : "unmet"}`, "is a `when` step's alone — no other step waits on a condition");
  }
  if (unmet !== undefined && (typeof unmet !== "string" || unmet === "")) {
    fail(`${pointer}/unmet`, `must be a non-empty string, got ${describe(unmet)}`);
  }
  if (raw === undefined) return unmet === undefined ? {} : { unmet: unmet as string };
  if (!Array.isArray(raw) || raw.length === 0) {
    fail(`${pointer}/fights`, `must be a non-empty array, got ${describe(raw)}`);
  }
  if (unmet !== undefined) fail(`${pointer}/unmet`, "stands beside `fights` — a step the bot fights at has something to do");
  const fights = raw.map((v, k): StepFight => {
    const p = `${pointer}/fights/${k}`;
    const o = requireObject(v, p);
    rejectUnknownKeys(o, ["wave", "tag", "census", "strike", "settles", "after"], p);
    const settles = requireTerms(o["settles"], `${p}/settles`);
    if (settles.length === 0) fail(`${p}/settles`, "a fight that settles nothing never ends");
    return {
      wave: requireString(o, "wave", p),
      tag: requireString(o, "tag", p),
      census: requireString(o, "census", p),
      strike: requireString(o, "strike", p),
      settles,
      after: requireTerms(o["after"], `${p}/after`),
    };
  });
  return { fights };
}

function requireTerms(v: unknown, pointer: string): GateTerm[] {
  if (!Array.isArray(v)) fail(pointer, `must be an array, got ${describe(v)}`);
  return v.map((t, i) => requireTerm(t, `${pointer}/${i}`));
}

function requireWithin(o: Record<string, unknown>, pointer: string): number {
  const w = o["within"];
  if (typeof w !== "number" || !Number.isInteger(w) || w < 0) {
    fail(`${pointer}/within`, `must be a non-negative integer of game ticks, got ${describe(w)}`);
  }
  return w;
}

function requireId(v: unknown, kind: "obj" | "trigger" | "play" | "vehicle", pointer: string): string {
  if (typeof v !== "string" || !new RegExp(`^${kind}/[a-z0-9]+(?:-[a-z0-9]+)*$`).test(v)) {
    fail(pointer, `must be a \`${kind}/<kebab>\` id, got ${describe(v)}`);
  }
  return v;
}

function parsePerformOf(v: unknown, pointer: string): PerformOf {
  const o = requireObject(v, pointer);
  if ("play" in o) {
    rejectUnknownKeys(o, ["play", "premise", "for"], pointer);
    const premise = requireString(o, "premise", pointer);
    if (!/^[0-9a-f]{64}$/.test(premise)) {
      fail(`${pointer}/premise`, `must be 64 lowercase hex digits (a SHA-256), got ${JSON.stringify(premise)}`);
    }
    const f = requireObject(o["for"], `${pointer}/for`);
    const keys = Object.keys(f);
    if (keys.length !== 1 || (keys[0] !== "objective" && keys[0] !== "trigger")) {
      fail(`${pointer}/for`, "must name exactly one of `objective` and `trigger`");
    }
    const forOf =
      keys[0] === "objective"
        ? { objective: requireId(f["objective"], "obj", `${pointer}/for/objective`) }
        : { trigger: requireId(f["trigger"], "trigger", `${pointer}/for/trigger`) };
    return { play: requireId(o["play"], "play", `${pointer}/play`), premise, for: forOf };
  }
  rejectUnknownKeys(o, ["verb", "id"], pointer);
  const verb = o["verb"];
  if (typeof verb !== "string" || !(PERFORM_VERBS as readonly string[]).includes(verb)) {
    fail(`${pointer}/verb`, `must be one of ${PERFORM_VERBS.join(", ")}, got ${describe(verb)}`);
  }
  return { verb: verb as PerformVerb, id: requireString(o, "id", pointer) };
}

/** `waits`: whether the step waits on a condition (the `when` verb). */
function parseOracle(v: unknown, pointer: string, waits: boolean): Oracle {
  const o = requireObject(v, pointer);
  if ("complete" in o) {
    rejectUnknownKeys(o, ["complete"], pointer);
    return { complete: requireId(o["complete"], "obj", `${pointer}/complete`) };
  }
  if ("expired" in o) {
    rejectUnknownKeys(o, ["expired", "within"], pointer);
    return { expired: requireId(o["expired"], "obj", `${pointer}/expired`), within: requireWithin(o, pointer) };
  }
  if ("fired" in o) {
    rejectUnknownKeys(o, ["fired", "once"], pointer);
    const fired = requireId(o["fired"], "trigger", `${pointer}/fired`);
    if (o["once"] === undefined) return { fired };
    if (o["once"] !== true) fail(`${pointer}/once`, `must be true when present, got ${describe(o["once"])}`);
    if (!waits) {
      fail(`${pointer}/once`, "is a `when` step's alone — a step that makes a trigger fire passes on a fresh marker");
    }
    return { fired, once: true };
  }
  if ("holds" in o) {
    rejectUnknownKeys(o, ["holds", "within"], pointer);
    const holds = requireTerms(o["holds"], `${pointer}/holds`);
    if (holds.length === 0) fail(`${pointer}/holds`, "an oracle that holds nothing asserts nothing");
    return { holds, within: requireWithin(o, pointer) };
  }
  return fail(pointer, "names none of `complete`, `expired`, `fired` and `holds` — the bot passes on no other reading");
}

/**
 * **Parse a `perform` step** (spec-0150 §3): a key the step does not take — a
 * play's `grant` or `transport` among them — an input the bot does not make,
 * and an input missing a key its kind takes are each refused by name, so the
 * path is refused before the bot connects.
 */
function parsePerformStep(obj: Record<string, unknown>, pointer: string): PerformStep {
  rejectUnknownKeys(obj, PERFORM_KEYS, pointer);
  const of = parsePerformOf(obj["of"], `${pointer}/of`);
  const given = requireTerms(obj["given"], `${pointer}/given`);
  const raw = obj["steps"];
  if (!Array.isArray(raw)) fail(`${pointer}/steps`, `must be an array, got ${describe(raw)}`);
  const steps = raw.map((input, j) => {
    try {
      return parseInput(input, `${pointer}/steps/${j}`);
    } catch (e) {
      if (e instanceof InputParseError) fail(e.pointer, e.message.slice(e.pointer.length + 2));
      throw e;
    }
  });
  const rawPasses = obj["passes"];
  if (!Array.isArray(rawPasses)) fail(`${pointer}/passes`, `must be an array, got ${describe(rawPasses)}`);
  const waits = "verb" in of && of.verb === "when";
  const passes = rawPasses.map((o, k) => parseOracle(o, `${pointer}/passes/${k}`, waits));
  const tries = obj["tries"];
  if (typeof tries !== "number" || !Number.isInteger(tries) || tries < 1) {
    fail(`${pointer}/tries`, `must be a positive integer, got ${describe(tries)}`);
  }
  if (tries > 1) {
    const last = steps[steps.length - 1];
    const before = steps[steps.length - 2];
    if (last?.do !== "use-item" || last.for === undefined || before?.do !== "look") {
      fail(
        `${pointer}/tries`,
        `is ${tries}, and the step does not end in a \`look\` and a held \`use-item\` — no other input is made twice`,
      );
    }
    if (passes.length === 0) fail(`${pointer}/tries`, `is ${tries}, and the step passes on no oracle to try against`);
  }
  const carried = transportFields(obj, pointer);
  // Observability (spec-0083 §4): a trigger's carry whose landing the arrival predicate
  // would already accept with the bot still on the stance it acts from cannot
  // be told apart from no carry at all.
  const stand = [...steps].reverse().find((s) => s.stand !== undefined && s.aboard === undefined && !s.granted)?.stand;
  const to = carried.transport;
  if ("verb" in of && of.verb === "trigger" && stand !== undefined && to !== undefined) {
    if (
      Math.abs(to[0] - stand[0]) < 2 * TRANSPORT_NEAR &&
      Math.abs(to[2] - stand[2]) < 2 * TRANSPORT_NEAR &&
      Math.abs(to[1] - stand[1]) <= TRANSPORT_NEAR_Y
    ) {
      fail(
        `${pointer}/transport`,
        `the hop from stand [${stand.join(", ")}] to [${to.join(", ")}] is shorter than ` +
          `2 x TRANSPORT_NEAR (${2 * TRANSPORT_NEAR}) blocks on both horizontal axes and ` +
          `within ${TRANSPORT_NEAR_Y} vertically — the bot's arrival check would accept the ` +
          `landing before the act, so the carry cannot be observed. Move the link's \`to\` ` +
          `further from its volume`,
      );
    }
  }
  return {
    action: "perform",
    of,
    given,
    steps,
    passes,
    tries,
    ...parseFights(obj, pointer, waits),
    ...parseRunsOut(obj, pointer, "play" in of),
    ...carried,
    ...presentationFields(obj, pointer),
  };
}

/**
 * The index of the step whose carry a reach at `index` that makes no input of
 * its own (the compiler's `completed_on_landing`, spec-0150 §5) completes on: the nearest earlier step that is not a `rest` (a bonfire rest is
 * spliced after the beat that lights it, and moves nobody), when that step
 * carries `transport`. `undefined` otherwise.
 */
export function landingCarrier(steps: readonly Step[], index: number): number | undefined {
  for (let j = index - 1; j >= 0; j--) {
    const s = steps[j]!;
    if (s.action === "rest") continue;
    // A fallen party is put down on the seat, whether or not it is then carried.
    if (s.action === "wipe") return j;
    return "transport" in s && s.transport !== undefined ? j : undefined;
  }
  return undefined;
}

export function parseCriticalPath(raw: unknown): CriticalPath {
  const root = requireObject(raw, "");
  rejectUnknownKeys(
    root,
    ["version", "format_version", "campaign_id", "harness_tag", "non_combatants", "story_bodies", "steps", "confirms", "watchers"],
    "",
  );

  // The contract version gates everything below: a path the harness cannot verify
  // is refused outright rather than run with weaker checks.
  const formatVersion = root["format_version"];
  if (formatVersion !== CRITICAL_PATH_FORMAT_VERSION) {
    fail(
      "/format_version",
      `must be ${CRITICAL_PATH_FORMAT_VERSION}, got ${describe(formatVersion)}` +
        `${formatVersion === undefined ? " (absent)" : ` (${JSON.stringify(formatVersion)})`}` +
        " — this critical path predates the per-objective completion oracle and " +
        "cannot be verified; rebuild the delve with a current delvec",
    );
  }

  const version = requireString(root, "version", "");

  const campaignId = requireString(root, "campaign_id", "");
  const harnessTag = requireString(root, "harness_tag", "");
  if (!/^dw_[a-z0-9_]+$/.test(harnessTag)) {
    fail("/harness_tag", `must be a player tag of the engine's own (\`dw_…\`), got ${JSON.stringify(harnessTag)}`);
  }

  const stepsValue = root["steps"];
  if (!Array.isArray(stepsValue)) {
    fail("/steps", `must be an array, got ${describe(stepsValue)}`);
  }
  if (stepsValue.length === 0) {
    fail("/steps", "must contain at least one step");
  }
  const steps = stepsValue.map((entry, i) => parseStep(entry, `/steps/${i}`));

  const nonCombatants = parseNonCombatants(root["non_combatants"], "/non_combatants");
  const storyBodies = parseStoryBodies(root["story_bodies"], "/story_bodies");
  const confirms = parseConfirms(root["confirms"], steps.length, "/confirms");
  const watchers = parseWatchers(root["watchers"], "/watchers");

  return {
    version,
    formatVersion: CRITICAL_PATH_FORMAT_VERSION,
    campaignId,
    harnessTag,
    nonCombatants,
    storyBodies,
    steps,
    confirms,
    watchers,
  };
}

/**
 * The acts that ask first (format 26), or a refusal. Absent is the empty
 * record; present, every row is required whole, its two answers apart, and its
 * steps on this path.
 */
function parseConfirms(value: unknown, steps: number, pointer: string): ConfirmRow[] {
  if (value === undefined) return [];
  if (!Array.isArray(value) || value.length === 0) {
    fail(pointer, `must be a non-empty array when present, got ${describe(value)}`);
  }
  return value.map((entry, i) => {
    const at = `${pointer}/${i}`;
    const obj = requireObject(entry, at);
    rejectUnknownKeys(obj, ["id", "act", "yes", "no", "says", "steps", "ticks"], at);
    const id = requireString(obj, "id", at);
    if (!/^confirm\/[a-z0-9]+(?:-[a-z0-9]+)*$/.test(id)) {
      fail(`${at}/id`, `must be a \`confirm/<kebab>\` id, got ${JSON.stringify(id)}`);
    }
    const yes = requireString(obj, "yes", at);
    const no = requireString(obj, "no", at);
    if (yes === no) fail(`${at}/no`, "must not be the command yes runs");
    const says = obj["says"];
    if (says !== "yes" && says !== "no") fail(`${at}/says`, `must be yes or no, got ${JSON.stringify(says)}`);
    const made = obj["steps"];
    if (!Array.isArray(made)) fail(`${at}/steps`, `must be an array, got ${describe(made)}`);
    for (const s of made) {
      if (!Number.isInteger(s) || s < 0 || s >= steps) fail(`${at}/steps`, `names no step of the path: ${JSON.stringify(s)}`);
    }
    if (made.length > 0 && says !== "yes") fail(`${at}/says`, "must be yes for an act a step of the path makes");
    const ticks = obj["ticks"];
    if (!Number.isInteger(ticks) || (ticks as number) < 1) fail(`${at}/ticks`, `must be a positive integer, got ${describe(ticks)}`);
    return { id, act: requireString(obj, "act", at), yes, no, says, steps: made as number[], ticks: ticks as number };
  });
}

/**
 * The watching bodies (spec-0101 §5.4), or a refusal. Absent is the empty
 * record; present, every row is required whole — a row the bot cannot address
 * would bind its assertion to nothing.
 */
function parseWatchers(value: unknown, pointer: string): Watcher[] {
  if (value === undefined) return [];
  if (!Array.isArray(value)) {
    fail(pointer, `must be an array, got ${describe(value)}`);
  }
  if (value.length === 0) {
    fail(pointer, "is written only when a watcher is declared, and is empty");
  }
  return value.map((entry, i) => {
    const at = `${pointer}/${i}`;
    const obj = requireObject(entry, at);
    rejectUnknownKeys(
      obj,
      [
        "id",
        "class",
        "tag",
        "selector",
        "feet",
        "stands",
        "home_yaw",
        "who",
        "class_tag",
        "within",
        "drawable_cells",
        "test_cell",
        "test_yaw",
      ],
      at,
    );
    const within = requireInteger(obj, "within", at);
    if (within < 1) fail(`${at}/within`, `must be at least 1, got ${within}`);
    const homeYaw = obj["home_yaw"];
    if (typeof homeYaw !== "number" || !Number.isFinite(homeYaw)) {
      fail(`${at}/home_yaw`, `must be a finite number, got ${describe(homeYaw)}`);
    }
    const rawStands = obj["stands"];
    if (!Array.isArray(rawStands) || rawStands.length === 0) {
      fail(`${at}/stands`, `must be a non-empty array, got ${describe(rawStands)}`);
    }
    const stands = rawStands.map((p, j) => requireVec3({ [String(j)]: p }, String(j), `${at}/stands`));
    const classTag = obj["class_tag"];
    if (classTag !== null && (typeof classTag !== "string" || classTag.length === 0)) {
      fail(`${at}/class_tag`, `must be null or a non-empty string, got ${describe(classTag)}`);
    }
    const who = requireString(obj, "who", at);
    if ((who === "nearest") !== (classTag === null)) {
      fail(at, "a `nearest` watch carries no class tag, and a class watch carries one");
    }
    return {
      id: requireString(obj, "id", at),
      class: requireString(obj, "class", at),
      tag: requireString(obj, "tag", at),
      selector: requireString(obj, "selector", at),
      feet: requireVec3(obj, "feet", at),
      stands,
      homeYaw,
      who,
      ...(typeof classTag === "string" ? { classTag } : {}),
      within,
    };
  });
}

/**
 * The cast statement, or a refusal.
 *
 * There is deliberately no default. A path that does not say who is off-limits
 * cannot be walked safely, and the only fallback available — a set of entity
 * names written into this file — is the thing this field exists to delete.
 */
function parseNonCombatants(value: unknown, pointer: string): NonCombatants {
  const obj = requireObject(value, pointer);
  rejectUnknownKeys(obj, ["kinds", "ambiguous", "examined", "unbound", "reason"], pointer);
  const rawKinds = obj["kinds"];
  if (!Array.isArray(rawKinds)) {
    fail(`${pointer}/kinds`, `must be an array, got ${describe(rawKinds)}`);
  }
  const kinds = new Set<string>();
  rawKinds.forEach((k, i) => {
    if (typeof k !== "string" || k.length === 0) {
      fail(`${pointer}/kinds/${i}`, `must be a non-empty string, got ${describe(k)}`);
    }
    if (k.includes(":")) {
      // The compiler states the client's vocabulary, namespace stripped. A
      // namespaced id here would never match a body and the exclusion would
      // silently bind to nothing.
      fail(`${pointer}/kinds/${i}`, `must be a client entity name, not a namespaced id: ${k}`);
    }
    kinds.add(k);
  });
  const rawAmbiguous = obj["ambiguous"];
  if (!Array.isArray(rawAmbiguous)) {
    fail(`${pointer}/ambiguous`, `must be an array, got ${describe(rawAmbiguous)}`);
  }
  const ambiguous = rawAmbiguous.map((a, i) => {
    const entry = requireObject(a, `${pointer}/ambiguous/${i}`);
    return {
      kind: requireString(entry, "kind", `${pointer}/ambiguous/${i}`),
      why: requireString(entry, "why", `${pointer}/ambiguous/${i}`),
    };
  });
  const examined = requireInteger(obj, "examined", pointer);
  if (examined < 0) fail(`${pointer}/examined`, "must be a non-negative integer");
  const unbound = obj["unbound"];
  if (typeof unbound !== "boolean") {
    fail(`${pointer}/unbound`, `must be a boolean, got ${describe(unbound)}`);
  }
  if (unbound !== (examined === 0)) {
    fail(pointer, "`unbound` must be exactly `examined === 0`");
  }
  const reason = obj["reason"];
  if (unbound && (typeof reason !== "string" || reason.length === 0)) {
    fail(`${pointer}/reason`, "a census that examined nothing must state why");
  }
  if (!unbound && reason !== undefined) {
    fail(`${pointer}/reason`, "a bound census carries no reason to explain");
  }
  return {
    kinds,
    ambiguous,
    examined,
    unbound,
    ...(typeof reason === "string" ? { reason } : {}),
  };
}

/** The `story_bodies` block (format 14), or a refusal. Required whole. */
function parseStoryBodies(value: unknown, pointer: string): StoryBodies {
  const obj = requireObject(value, pointer);
  rejectUnknownKeys(obj, ["bodies", "examined"], pointer);
  const rawBodies = obj["bodies"];
  if (!Array.isArray(rawBodies)) {
    fail(`${pointer}/bodies`, `must be an array, got ${describe(rawBodies)}`);
  }
  const strings = (v: unknown, at: string): string[] => {
    if (!Array.isArray(v)) fail(at, `must be an array, got ${describe(v)}`);
    return v.map((x, i) => {
      if (typeof x !== "string" || x.length === 0) {
        fail(`${at}/${i}`, `must be a non-empty string, got ${describe(x)}`);
      }
      return x;
    });
  };
  const bodies = rawBodies.map((b, i) => {
    const at = `${pointer}/bodies/${i}`;
    const row = requireObject(b, at);
    rejectUnknownKeys(row, ["select", "of", "reads", "waves"], at);
    const reads = strings(row["reads"], `${at}/reads`);
    if (reads.length === 0) fail(`${at}/reads`, "a story body states what reads its death");
    return {
      select: requireString(row, "select", at),
      of: requireString(row, "of", at),
      reads,
      waves: strings(row["waves"], `${at}/waves`),
    };
  });
  const examined = requireInteger(obj, "examined", pointer);
  if (examined < 0) fail(`${pointer}/examined`, "must be a non-negative integer");
  return { bodies, examined };
}

/** Parse `critical-path.json` text: JSON.parse then structural validation. */
export function parseCriticalPathJson(text: string): CriticalPath {
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch (cause) {
    const detail = cause instanceof Error ? cause.message : String(cause);
    throw new CriticalPathParseError("", `is not valid JSON: ${detail}`);
  }
  return parseCriticalPath(raw);
}

function describe(value: unknown): string {
  if (value === null) return "null";
  if (Array.isArray(value)) return "array";
  return typeof value;
}

/**
 * One `assert-complete.aftermath[]` row (spec-0108 §6.3): `path` and `verb`
 * strings, and an `observable` that is `"emission-only"` or an object naming
 * its `kind`. The kinds the bot reads are checked for the fields it reads;
 * every other kind is carried as the server-only reading it is.
 */
function parseAftermathEntry(value: unknown, pointer: string): AftermathEntry {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    fail(pointer, `must be an object, got ${describe(value)}`);
  }
  const o = value as Record<string, unknown>;
  const path = o["path"];
  const verb = o["verb"];
  if (typeof path !== "string" || typeof verb !== "string") {
    fail(pointer, "must carry string `path` and `verb`");
  }
  const obs = o["observable"];
  if (obs === "emission-only") return { path, verb, observable: "emission-only" };
  if (typeof obs !== "object" || obs === null || Array.isArray(obs)) {
    fail(`${pointer}/observable`, `must be "emission-only" or an object, got ${describe(obs)}`);
  }
  const ob = obs as Record<string, unknown>;
  const kind = ob["kind"];
  if (typeof kind !== "string") fail(`${pointer}/observable/kind`, "must be a string");
  const vec = (v: unknown, at: string): [number, number, number] => {
    if (!Array.isArray(v) || v.length !== 3 || !v.every((n) => typeof n === "number")) {
      fail(at, `must be an [x, y, z] of numbers, got ${describe(v)}`);
    }
    return [v[0] as number, v[1] as number, v[2] as number];
  };
  switch (kind) {
    case "block":
      if (typeof ob["block"] !== "string") fail(`${pointer}/observable/block`, "must be a string");
      return {
        path,
        verb,
        observable: {
          kind,
          first: vec(ob["first"], `${pointer}/observable/first`),
          last: vec(ob["last"], `${pointer}/observable/last`),
          block: ob["block"] as string,
        },
      };
    case "position": {
      const from = ob["from"] as Record<string, unknown> | undefined;
      // Absent: a teleport of the party, which carries every member.
      if (from === undefined) {
        return { path, verb, observable: { kind, to: vec(ob["to"], `${pointer}/observable/to`) } };
      }
      if (typeof from !== "object" || from === null) {
        fail(`${pointer}/observable/from`, "must be an object with min and max");
      }
      return {
        path,
        verb,
        observable: {
          kind,
          from: {
            min: vec(from["min"], `${pointer}/observable/from/min`),
            max: vec(from["max"], `${pointer}/observable/from/max`),
          },
          to: vec(ob["to"], `${pointer}/observable/to`),
        },
      };
    }
    case "time":
      if (typeof ob["daytime"] !== "number") {
        fail(`${pointer}/observable/daytime`, "must be a number");
      }
      return { path, verb, observable: { kind, daytime: ob["daytime"] as number } };
    case "weather":
      if (typeof ob["weather"] !== "string") {
        fail(`${pointer}/observable/weather`, "must be a string");
      }
      return { path, verb, observable: { kind, weather: ob["weather"] as string } };
    case "health":
      return { path, verb, observable: { kind, amount: Number(ob["amount"] ?? 0) } };
    case "effect":
      if (typeof ob["effect"] !== "string") {
        fail(`${pointer}/observable/effect`, "must be a string");
      }
      return { path, verb, observable: { kind, effect: ob["effect"] as string } };
    case "no-effect":
      return {
        path,
        verb,
        observable: {
          kind,
          effect: typeof ob["effect"] === "string" ? (ob["effect"] as string) : null,
        },
      };
    default:
      return { path, verb, observable: { kind } };
  }
}
