// A body nobody steers keeps its head out of the water.
//
// A player whose floor the sea comes in over swims up without being asked; the
// client physics a bot runs has no such habit, and a body with every control
// let go sinks and stays down (`docs/reference/body-movement.md` §6: 300 ticks
// of air, then two points of damage every twenty). A step that waits — a `when`
// the story owns, a scene — can hold the bot longer than that. The route proof
// starts the next leg afloat over the cell the body stood in
// (`compiler/nav/route/start.rs`), and this is what puts the bot there.
//
// It holds the jump and nothing else, and only while nothing else drives the
// body: no pathfinder goal, no movement control held, no seat, and no stage that
// has let the body go on purpose (a sink into a lethal volume).

/** Game ticks with the eyes under water before the body swims up: a third of its air. */
export const SURFACE_AFTER_TICKS = 100;

/** A standing body's eye over its feet (`metrics::PLAYER_EYE_HEIGHT`). */
const EYE_HEIGHT = 1.62;

type Control = "forward" | "back" | "left" | "right" | "jump";
const STEERING: readonly Control[] = ["forward", "back", "left", "right", "jump"];

interface Position {
  offset(dx: number, dy: number, dz: number): Position;
}

/** The slice of a mineflayer bot the rule reads and drives. */
export interface BreathingBot {
  on(event: "physicsTick", listener: () => void): unknown;
  readonly entity?: { readonly position: Position } | undefined;
  readonly controlState: Readonly<Record<Control, boolean>>;
  /** `goal` is the pathfinder's own: null or absent when it walks nowhere. */
  readonly pathfinder?: { readonly goal?: unknown } | undefined;
  blockAt(pos: Position): { readonly name?: string } | null;
  setControlState(control: "jump", state: boolean): void;
}

/**
 * Install the rule on `bot`. `letGo` says a stage wants the body left to the
 * game (or it sits in a vehicle); `log` hears each time the body swims up.
 */
export function keepBreath(bot: BreathingBot, letGo: () => boolean, log: (line: string) => void): void {
  let under = 0;
  let rising = false;
  bot.on("physicsTick", () => {
    const body = bot.entity;
    if (!body) return;
    // The jump this rule holds is its own, not somebody steering.
    const steered =
      (bot.pathfinder?.goal ?? null) !== null ||
      STEERING.some((c) => bot.controlState[c] && !(rising && c === "jump"));
    if (steered || letGo()) {
      // A walk sets the jump itself, every tick; a body let go keeps none.
      if (rising) bot.setControlState("jump", false);
      rising = false;
      under = 0;
      return;
    }
    const water = (dy: number): boolean => bot.blockAt(body.position.offset(0, dy, 0))?.name === "water";
    if (rising) {
      // Held at the surface too, where a body bobs clear of the water and back.
      if (water(0) || water(-1)) return;
      bot.setControlState("jump", false);
      rising = false;
    }
    under = water(EYE_HEIGHT) ? under + 1 : 0;
    if (under < SURFACE_AFTER_TICKS) return;
    under = 0;
    rising = true;
    bot.setControlState("jump", true);
    log(`[swim] nobody steers the body and its head has been under water for ${SURFACE_AFTER_TICKS} ticks: it swims up\n`);
  });
}
