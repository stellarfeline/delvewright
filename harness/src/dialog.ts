// The dialog a player is shown, and the choice a step makes from it.
//
// A delve's dialogs are datapack registry entries. The server sends the whole
// `minecraft:dialog` registry in its configuration phase (one `registry_data`
// packet, entries in registry order), and a `dialog show` reaches the client as
// a play-phase `show_dialog` packet holding either an index into that registry
// or the dialog inline. Read together, they say exactly which buttons a player
// standing in front of the body is offered — and so whether the command a step
// sends is one a player could press.

import { nbtPlain } from "./heard.ts";

/** One dialog as the client holds it: its registry key (or `inline`) and its body. */
export interface ShownDialog {
  readonly id: string;
  /** Every `run_command` a button of this dialog runs, in the dialog's order. */
  readonly commands: readonly string[];
}

/** The dialog registry one connection was sent, in registry order. */
export class DialogRegistry {
  private entries: readonly { key: string; value: unknown }[] = [];

  /** Read one `registry_data` packet; every registry but dialogs is ignored. */
  observe(packet: unknown): void {
    const p = packet as { id?: unknown; entries?: unknown } | undefined;
    if (p?.id !== "minecraft:dialog" || !Array.isArray(p.entries)) return;
    this.entries = p.entries.map((e: unknown) => {
      const x = e as { key?: unknown; value?: unknown };
      return { key: String(x?.key ?? ""), value: x?.value === undefined ? undefined : nbtPlain(x.value) };
    });
  }

  /** How many dialogs the registry holds: 0 before the server sent it. */
  get size(): number {
    return this.entries.length;
  }

  /**
   * The dialog a play-phase `show_dialog` packet shows, or `undefined` for a
   * packet that names an index the registry does not hold. An entry the server
   * sent with no body (a vanilla dialog the client already knows) offers no
   * command this harness can read.
   */
  shown(packet: unknown): ShownDialog | undefined {
    const d = (packet as { dialog?: unknown } | undefined)?.dialog as
      | { dialog?: unknown; data?: unknown }
      | undefined;
    if (d === undefined) return undefined;
    if (typeof d.dialog === "number") {
      const e = this.entries[d.dialog];
      if (e === undefined) return undefined;
      return { id: e.key, commands: dialogCommands(e.value) };
    }
    if (d.data !== undefined) return { id: "inline", commands: dialogCommands(nbtPlain(d.data)) };
    return undefined;
  }
}

/** The command a `run_command` action runs, or `undefined` for any other action. */
function runCommand(action: unknown): string | undefined {
  const a = action as { type?: unknown; command?: unknown } | undefined;
  if (typeof a?.command !== "string") return undefined;
  const t = String(a.type ?? "");
  return t === "minecraft:run_command" || t === "run_command" ? a.command : undefined;
}

/**
 * Every `run_command` a dialog's buttons run, in order: a multi-action
 * dialog's `actions`, a notice's `action`, a confirmation's `yes` and `no`,
 * and any dialog's `exit_action`.
 */
export function dialogCommands(dialog: unknown): string[] {
  const d = dialog as Record<string, unknown> | undefined;
  if (typeof d !== "object" || d === null) return [];
  const buttons: unknown[] = [];
  if (Array.isArray(d["actions"])) buttons.push(...(d["actions"] as unknown[]));
  for (const k of ["action", "yes", "no", "exit_action"]) if (d[k] !== undefined) buttons.push(d[k]);
  const out: string[] = [];
  for (const b of buttons) {
    const c = runCommand((b as { action?: unknown } | undefined)?.action);
    if (c !== undefined) out.push(c);
  }
  return out;
}

/** A command as a button and a chat line both run it: one leading `/` is the same command. */
function sameCommand(a: string, b: string): boolean {
  return a.replace(/^\//, "") === b.replace(/^\//, "");
}

/**
 * Whether `dialog` offers `command`: `undefined` when it does, else the
 * failure the step reports — `dialog <id> offered [<commands>], not <command>`.
 */
export function refuseUnoffered(dialog: ShownDialog, command: string): string | undefined {
  if (dialog.commands.some((c) => sameCommand(c, command))) return undefined;
  return `dialog ${dialog.id} offered [${dialog.commands.join(", ")}], not ${command}`;
}

/**
 * Walk a talk's presses through the dialogs it is shown: `next(i)` is the
 * dialog on screen before press `i` (the one the click opened, then each one
 * the press before it opened), and each press must be offered by it. Returns
 * the first refusal, naming the dialog and what it offered, or `undefined`
 * when every press was offered. `press(i)` is made only after its dialog
 * offered it, and no press after a refused one is made.
 */
export async function answerThrough(
  presses: readonly string[],
  next: (i: number) => Promise<ShownDialog | undefined>,
  press: (i: number) => Promise<void>,
): Promise<string | undefined> {
  for (let i = 0; i < presses.length; i += 1) {
    const command = presses[i]!;
    const shown = await next(i);
    if (shown === undefined) {
      return i === 0
        ? `no dialog was shown after the click, not ${command}`
        : `no dialog was shown after \`${presses[i - 1]}\`, not ${command}`;
    }
    const refused = refuseUnoffered(shown, command);
    if (refused !== undefined) return refused;
    await press(i);
  }
  return undefined;
}
