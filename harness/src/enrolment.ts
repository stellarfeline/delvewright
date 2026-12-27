// The harness's own chat channel, and who is on it.
//
// Every line the datapack speaks for the harness — completion and expiry
// markers, wave and actor censuses, the muster — is told to the players who
// wear one tag, which the critical path names (`harness_tag`). A play with no
// harness attached wears it on nobody, so no player is ever told one. Each bot
// of a run is enrolled as it joins: the tag is put on by the opped bot, and the
// server then speaks a line to that tag, which the enrolled client itself must
// hear. So a bot that would hear no marker fails here, by its name, and never
// later as an objective that did not complete.
//
// Pure of mineflayer. The callers are `executor/enrolment.ts` (the walking bot)
// and `party-live.ts` (every other member, whenever it joins).

import type { BracketedReply } from "./command-reply.ts";
import { isRejection } from "./rejection.ts";

/** The line `name` hears once it wears the tag: spoken to the tag, never to the name. */
export function enrolledLine(serial: number, name: string): string {
  return `[dw:enrolled ${serial} ${name}]`;
}

/**
 * The commands that enrol `name`, in order: the tag, put on only where it is
 * not already worn (a member who comes back wears it), and the line spoken to
 * whoever of that name wears it.
 */
export function enrolCommands(serial: number, name: string, tag: string): string[] {
  return [
    `/execute unless entity @a[name=${name},tag=${tag}] run tag @a[name=${name}] add ${tag}`,
    `/tellraw @a[name=${name},tag=${tag}] ${JSON.stringify({ text: enrolledLine(serial, name) })}`,
  ];
}

/** The named failure: a bot of the run is not on the harness's channel. */
export class EnrolmentError extends Error {
  readonly bot: string;
  constructor(bot: string, tag: string, why: string) {
    super(
      `enrolment: ${bot} is not on the harness's channel (player tag ${tag}): ${why}. It would hear ` +
        `no marker the delve speaks, so nothing was walked`,
    );
    this.name = "EnrolmentError";
    this.bot = bot;
  }
}

/** A member's client, as {@link enrolMember} listens to it. */
export interface EnrolledClient {
  on(event: "messagestr", listener: (line: string) => void): unknown;
  removeListener(event: "messagestr", listener: (line: string) => void): unknown;
}

/** Enrol a member by the walking bot's opped hand (`ask`), and hold it to hearing the channel on its own client. */
export async function enrolMember(o: {
  readonly serial: number;
  readonly name: string;
  readonly tag: string;
  readonly client: EnrolledClient;
  readonly ask: (commands: readonly string[]) => Promise<BracketedReply>;
  readonly timeoutMs: number;
}): Promise<void> {
  const line = enrolledLine(o.serial, o.name);
  let heard = false;
  const listen = (said: string): void => {
    heard ||= said.trim() === line;
  };
  o.client.on("messagestr", listen);
  try {
    const reply = await o.ask(enrolCommands(o.serial, o.name, o.tag));
    const refused = reply.lines.find((l) => isRejection(l));
    if (refused !== undefined) throw new EnrolmentError(o.name, o.tag, `the server refused it (${JSON.stringify(refused)})`);
    const deadline = Date.now() + o.timeoutMs;
    while (!heard) {
      if (Date.now() >= deadline) {
        throw new EnrolmentError(o.name, o.tag, `the line spoken to the tag never reached its client within ${o.timeoutMs}ms`);
      }
      await new Promise<void>((r) => setTimeout(r, 20));
    }
  } finally {
    o.client.removeListener("messagestr", listen);
  }
}
