// MineflayerExecutor: put the walking bot on the harness's channel, once per connection.

import { EnrolmentError, enrolCommands, enrolledLine } from "../enrolment.ts";
import { isRejection } from "../rejection.ts";
import type { MineflayerExecutor } from "../executor.ts";

/** The executor's methods this file holds; `executor.ts` installs them on its prototype. */
export const methods = {
  /**
   * **Return once the bot has heard a line spoken to the harness's tag**
   * (`enrolment.ts`). Called by {@link connect} on the spawn, before the
   * placement wait: the story does not run until the world is placed, so no
   * marker is spoken before the bot can hear it. A command the server never
   * answered is asked again inside {@link placementTimeoutMs}; one it refused,
   * and one it answered without the line reaching this client, fail the run.
   */
  async enrol(this: MineflayerExecutor, spawnedAt: number = Date.now()): Promise<void> {
    const name = this.config.username;
    const tag = this.harnessTag;
    if (tag === undefined) {
      throw new EnrolmentError(name, "?", "no critical path named the tag before the connect");
    }
    const deadline = spawnedAt + this.placementTimeoutMs;
    for (;;) {
      const from = this.chatMark();
      const serial = ++this.enrolments;
      const reply = await this.bracketed(enrolCommands(serial, name, tag));
      if (reply.lines.some((line) => line.trim() === enrolledLine(serial, name))) {
        process.stderr.write(`[enrolment] ${name} hears the harness's channel (${tag})\n`);
        return;
      }
      // The refusal of a bot that is not opped comes back outside a bracket,
      // whose own markers were refused with it.
      const said = reply.answered ? reply.lines : this.chatSince(from).lines;
      const refused = said.find((line) => isRejection(line));
      if (refused !== undefined) {
        throw new EnrolmentError(name, tag, `the server refused it (${JSON.stringify(refused)}) — is the walking bot opped`);
      }
      if (reply.answered) {
        throw new EnrolmentError(name, tag, "the server answered, and the line it spoke to the tag never reached this client");
      }
      if (Date.now() >= deadline) {
        throw new EnrolmentError(name, tag, `the server answered nothing within ${this.placementTimeoutMs}ms of the spawn`);
      }
    }
  },
};
