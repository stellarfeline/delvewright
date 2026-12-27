import { test } from "node:test";
import assert from "node:assert/strict";
import { EventEmitter } from "node:events";
import { EnrolmentError, enrolCommands, enrolMember } from "../src/enrolment.ts";

const TAG = "dw_harness";

/** A server whose opped bot enrols `name`: the line reaches the client only while the tag is worn. */
function party(name: string, opts: { tagless?: boolean; refuse?: string } = {}) {
  const client = new EventEmitter();
  const worn = new Set<string>();
  const asked: string[] = [];
  const ask = async (commands: readonly string[]) => {
    asked.push(...commands);
    if (opts.refuse !== undefined) return { answered: true, lines: [opts.refuse] };
    if (!opts.tagless) worn.add(name);
    const said = JSON.parse(commands[1]!.slice(commands[1]!.indexOf("{"))) as { text: string };
    setImmediate(() => {
      if (worn.has(name)) client.emit("messagestr", said.text);
    });
    return { answered: true, lines: [] };
  };
  return { client, ask, asked };
}

const enrol = (name: string, p: ReturnType<typeof party>) =>
  enrolMember({ serial: 3, name, tag: TAG, client: p.client as never, ask: p.ask, timeoutMs: 60 });

test("a member joining late is enrolled by the walking bot and hears the channel on its own client", async () => {
  const p = party("dw-late");
  await enrol("dw-late", p);
  assert.deepEqual(p.asked, enrolCommands(3, "dw-late", TAG));
  assert.match(p.asked[0]!, /^\/execute unless entity @a\[name=dw-late,tag=dw_harness\] run tag /);
  assert.match(p.asked[1]!, /^\/tellraw @a\[name=dw-late,tag=dw_harness\] /, "spoken to the tag, never to the name alone");
  assert.equal(p.client.listenerCount("messagestr"), 0);
});

test("a member who does not wear the tag fails by name at its join", async () => {
  await assert.rejects(enrol("dw-idler", party("dw-idler", { tagless: true })), (e: unknown) => {
    return e instanceof EnrolmentError && e.bot === "dw-idler" && /dw-idler is not on the harness's channel/.test(e.message);
  });
  await assert.rejects(
    enrol("dw-idler", party("dw-idler", { refuse: "Unknown or incomplete command, see below for error" })),
    (e: unknown) => e instanceof EnrolmentError && /the server refused it/.test(e.message),
  );
});
