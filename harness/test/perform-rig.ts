// spec-0150: the scripted client and server the performer's tests and the
// perform step's tests share.
//
// The server here is a table of what the pinned server answers to the commands the
// performer sends (`input.ts` writes each one): where the body stands, how it
// looks, what each slot holds, its sneak, the counts of a stack. The client is the
// subset of a mineflayer bot the performer drives, recording every packet it is
// asked to write. Nothing here models what the game does with an input: a planted
// failure is a server that answers otherwise.

import type { Vec3Tuple } from "../src/critical-path.ts";
import type { BracketedReply } from "../src/command-reply.ts";
import type { Box, Hitbox, Vec3Like } from "../src/crosshair.ts";
import type { Input } from "../src/input.ts";
import type { PerformContext, TrackedBody } from "../src/executor/perform.ts";

export interface Stack {
  item: string; // as an item predicate's id, `minecraft:stick`
  count: number;
}

/** The scripted server: what it holds, and what it is planted to answer otherwise. */
export class Server {
  pos: [number, number, number] = [0.5, 64, 0.5];
  rot: [number, number] = [0, 0];
  sneaking = false;
  hotbar: (Stack | null)[] = Array(9).fill(null);
  inventory: (Stack | null)[] = Array(27).fill(null);
  selected = 0;
  /** Planted: the server ignores the sneak packet, the slot selection, the turn, the drop; refuses a command; never acks. */
  plant = new Set<"sneak" | "slot" | "turn" | "drop" | "refuse" | "noack" | "stuck">();
  commands: string[] = [];

  hand(): Stack | null {
    return this.hotbar[this.selected] ?? null;
  }
  count(item: string): number {
    return [...this.hotbar, ...this.inventory].reduce((a, s) => a + (s !== null && s.item === item ? s.count : 0), 0);
  }
  /** A `match` predicate: an id, maybe with components we do not model. */
  static matches(s: Stack | null, match: string): boolean {
    if (s === null) return false;
    const id = match.includes("[") ? match.slice(0, match.indexOf("[")) : match;
    return s.item === id;
  }

  /** Answer one command as the pinned server would, as the lines it speaks. */
  answer(c: string): string[] {
    this.commands.push(c);
    if (this.plant.has("refuse") && (c.startsWith("/tp ") || c.startsWith("/give ") || c.startsWith("/execute on vehicle"))) {
      return ["Unknown or incomplete command, see below for error"];
    }
    let m: RegExpExecArray | null;
    if ((m = /^\/tellraw @s \["\[dw:perform (\d+) (Pos|Rotation) ",/.exec(c))) {
      const v = m[2] === "Pos" ? `[${this.pos.map((n) => `${n}d`).join(", ")}]` : `[${this.rot.map((n) => `${n}f`).join(", ")}]`;
      return [`[dw:perform ${m[1]} ${m[2]} ${v}]`];
    }
    const say = (serial: string, what: string) => `[dw:perform ${serial} ${what}]`;
    if ((m = /tellraw @s \{"text":"\[dw:perform (\d+) ([^\]]+)\]"\}$/.exec(c))) {
      const [, serial, what] = m;
      let holds = false;
      let q: RegExpExecArray | null;
      if ((q = /if predicate .*is_sneaking:(true|false)/.exec(c))) holds = this.sneaking === (q[1] === "true");
      else if (/unless items entity @s weapon\.mainhand \*/.test(c)) holds = this.hand() === null;
      else if ((q = /if items entity @s weapon\.mainhand (\S+)/.exec(c))) holds = Server.matches(this.hand(), q[1]!);
      else if ((q = /unless items entity @s hotbar\.(\d+) \*/.exec(c))) holds = this.hotbar[Number(q[1])] === null;
      else if ((q = /unless items entity @s inventory\.(\d+) \*/.exec(c))) holds = this.inventory[Number(q[1])] === null;
      else if ((q = /if items entity @s hotbar\.(\d+) (\S+)/.exec(c))) holds = Server.matches(this.hotbar[Number(q[1])]!, q[2]!);
      else if ((q = /if items entity @s inventory\.(\d+) (\S+)/.exec(c))) holds = Server.matches(this.inventory[Number(q[1])]!, q[2]!);
      else throw new Error(`the scripted server does not know ${c}`);
      return holds ? [say(serial!, what!)] : [];
    }
    if ((m = /^\/execute store result storage dw_harness:perform n(\d+) int 1 run clear @s (\S+) 0$/.exec(c))) {
      this.lastCount = this.count(m[2]!.includes("[") ? m[2]!.slice(0, m[2]!.indexOf("[")) : m[2]!);
      return [];
    }
    if ((m = /^\/tellraw @s \["\[dw:perform (\d+) count ",/.exec(c))) return [`[dw:perform ${m[1]} count ${this.lastCount}]`];
    if (c.startsWith("/tp @s ")) {
      const [x, y, z] = c.slice(7).split(" ").map(Number);
      this.pos = [x!, y!, z!];
      return [`Teleported bot to ${x}, ${y}, ${z}`];
    }
    if (c.startsWith("/give @s ")) {
      const [item, n] = c.slice(9).split(" ");
      const free = this.hotbar.findIndex((s) => s === null);
      this.hotbar[free] = { item: item!.replace(/\[.*$/, ""), count: Number(n ?? 1) };
      return [`Gave ${n} [${item}] to bot`];
    }
    throw new Error(`the scripted server does not know ${c}`);
  }
  lastCount = 0;
}

export interface Packet {
  name: string;
  params: Record<string, unknown>;
}

/** The scripted client: a bot whose packets are recorded and whose turns the server follows. */
export function rig(
  opts: {
    blocks?: Vec3Tuple[];
    /** The leaves a hand opens, by `x,y,z`: whether each stands open. */
    leaves?: Readonly<Record<string, boolean>>;
    bodies?: TrackedBody[] | ((at: Vec3Like, radius: number) => TrackedBody[]);
    walkStops?: string;
    /** What putting the mounted bodies in their places changes in the client's world. */
    onRiders?: () => void;
    uuidMatches?: Set<string>;
    /** The questions that came and how they were answered, `<confirm> <says>`. */
    asked?: readonly string[];
    /** What the scripted server does with a packet the performer writes (a use that yields). */
    onWrite?: (name: string, params: Record<string, unknown>, server: Server) => void;
  } = {},
) {
  const server = new Server();
  const packets: Packet[] = [];
  const ackListeners = new Set<(p: { sequenceId: number }) => void>();
  const waits: number[] = [];
  const heldAt: Vec3Tuple[] = [];
  const walked: { stand: Vec3Tuple; sneaking: boolean }[] = [];
  const entity = { position: { x: 0.5, y: 64, z: 0.5 }, yaw: 0, pitch: 0, onGround: true, eyeHeight: 1.62 };
  const bot = {
    username: "bot",
    entity,
    inventory: {
      get slots() {
        const s: (Stack | null)[] = Array(45).fill(null);
        server.inventory.forEach((x, i) => (s[9 + i] = x));
        server.hotbar.forEach((x, i) => (s[36 + i] = x));
        return s;
      },
    },
    setQuickBarSlot(n: number) {
      packets.push({ name: "held_item_slot", params: { slotId: n } });
      if (!server.plant.has("slot")) server.selected = n;
    },
    async moveSlotItem(source: number, dest: number) {
      packets.push({ name: "window_click", params: { slot: source, to: dest } });
      if (server.plant.has("slot")) return;
      const at = (w: number): [(Stack | null)[], number] => (w >= 36 ? [server.hotbar, w - 36] : [server.inventory, w - 9]);
      const [sa, si] = at(source);
      const [da, di] = at(dest);
      da[di] = sa[si] ?? null;
      sa[si] = null;
    },
    async equip(item: Stack | null | undefined) {
      const i = server.inventory.indexOf(item ?? null);
      packets.push({ name: "window_click", params: { slot: 9 + i } });
      if (server.plant.has("slot")) return;
      const tmp = server.hotbar[server.selected]!;
      server.hotbar[server.selected] = server.inventory[i]!;
      server.inventory[i] = tmp;
    },
    async lookAt(p: Vec3Like, force?: boolean) {
      const dx = p.x - entity.position.x;
      const dy = p.y - (entity.position.y + entity.eyeHeight);
      const dz = p.z - entity.position.z;
      entity.yaw = Math.atan2(-dx, -dz);
      entity.pitch = Math.atan2(dy, Math.sqrt(dx * dx + dz * dz));
      packets.push({ name: "look", params: { force } });
      if (!server.plant.has("turn")) {
        server.rot = [((Math.PI - entity.yaw) * 180) / Math.PI, (-entity.pitch * 180) / Math.PI];
      }
    },
    setControlState(c: "sneak" | "jump", s: boolean) {
      if (c === "sneak") {
        packets.push({ name: "player_input", params: { inputs: { shift: s } } });
        if (!server.plant.has("sneak")) server.sneaking = s;
      } else {
        packets.push({ name: `control_${c}`, params: { state: s } });
      }
    },
    _client: {
      write(name: string, params: Record<string, unknown>) {
        packets.push({ name, params });
        opts.onWrite?.(name, params, server);
        if ((name === "use_item" || name === "block_place") && !server.plant.has("noack")) {
          const seq = params["sequence"] as number;
          queueMicrotask(() => ackListeners.forEach((l) => l({ sequenceId: seq })));
        }
        if (name === "block_dig" && (params["status"] === 3 || params["status"] === 4) && !server.plant.has("drop")) {
          const h = server.hand();
          if (h !== null) {
            if (params["status"] === 3 || h.count === 1) server.hotbar[server.selected] = null;
            else h.count -= 1;
          }
        }
      },
      on(_e: "acknowledge_player_digging", l: (p: { sequenceId: number }) => void) {
        ackListeners.add(l);
      },
      removeListener(_e: "acknowledge_player_digging", l: (p: { sequenceId: number }) => void) {
        ackListeners.delete(l);
      },
    },
  };
  const solid = new Set((opts.blocks ?? []).map((c) => c.join(",")));
  const shapes = (x: number, y: number, z: number): readonly Box[] | null =>
    solid.has(`${x},${y},${z}`) ? [{ min: { x, y, z }, max: { x: x + 1, y: y + 1, z: z + 1 } }] : [];
  const aboardCalls: string[] = [];
  const riderAsks: { at: Vec3Like; radius: number }[] = [];
  const ctx: PerformContext<Stack | null> = {
    bot,
    channel: {
      async bracketed(commands: readonly string[]): Promise<BracketedReply> {
        return { answered: true, lines: commands.flatMap((c) => server.answer(c)) };
      },
      async askBody(uuid: string) {
        return [opts.uuidMatches === undefined || opts.uuidMatches.has(uuid)];
      },
      async waitForGameTicks(ticks: number) {
        waits.push(ticks);
        packets.push({ name: "server_ticks", params: { ticks } });
      },
    },
    async riders(at: Vec3Like, radius: number) {
      riderAsks.push({ at, radius });
      opts.onRiders?.();
    },
    world: () => ({
      shapes,
      names: (x, y, z) => (solid.has(`${x},${y},${z}`) ? "minecraft:stone" : "minecraft:air"),
      leafOpen: (x, y, z) => opts.leaves?.[`${x},${y},${z}`],
      bodiesNear: (at: Vec3Like, radius: number) => (typeof opts.bodies === "function" ? opts.bodies(at, radius) : (opts.bodies ?? [])),
    }),
    walker: {
      async walk(stand: Vec3Tuple, sneaking: boolean) {
        walked.push({ stand, sneaking });
        if (opts.walkStops !== undefined) return opts.walkStops;
        if (!server.plant.has("stuck")) {
          entity.position = { x: stand[0] + 0.5, y: stand[1], z: stand[2] + 0.5 };
          server.pos = [stand[0] + 0.5, stand[1], stand[2] + 0.5];
        }
        return undefined;
      },
      held(stand: Vec3Tuple) {
        heldAt.push(stand);
      },
    },
    async answered(confirm: string, says: "yes" | "no") {
      return (opts.asked ?? []).includes(`${confirm} ${says}`);
    },
    aboard: {
      async mount(i: Input) {
        aboardCalls.push("mount");
        return { do: i.do, ends: "performed" };
      },
      async go(i: Input) {
        aboardCalls.push("go");
        return { do: i.do, ends: "performed" };
      },
      async dismount(i: Input) {
        aboardCalls.push("dismount");
        return { do: i.do, ends: "performed" };
      },
    },
  };
  return { server, packets, ctx, entity, waits, walked, heldAt, aboardCalls, riderAsks };
}

export const written = (packets: readonly Packet[], name: string) => packets.filter((p) => p.name === name);

/** A pig standing at [3, 64, 0], the body a step names. */
export function pig(id = 7, uuid = "u-pig", at: [number, number, number] = [3.5, 64, 0.5]): TrackedBody {
  const hitbox: Hitbox = { id, name: "pig", position: { x: at[0], y: at[1], z: at[2] }, width: 0.9, height: 0.9 };
  return { hitbox, uuid, type: "pig" };
}

export const bodyTarget = { body: "@e[type=minecraft:pig,tag=dw_pig,limit=1,sort=nearest]", kind: "minecraft:pig", at: [3.5, 64, 0.5], box: { lo: [3.05, 64, 0.05], hi: [3.95, 64.9, 0.95] } };

