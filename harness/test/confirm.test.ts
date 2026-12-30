import assert from "node:assert/strict";
import { test } from "node:test";
import { answerQuestions, askedBy, clickCommands, unasked, type ConfirmRow } from "../src/confirm.ts";

const LID: ConfirmRow = {
  id: "confirm/the-lid",
  act: "obj/lift-the-lid",
  yes: "/trigger dw.cf set 10",
  no: "/trigger dw.cf set 11",
  says: "yes",
  steps: [3],
};
const SHOP: ConfirmRow = {
  id: "confirm/no-going-back",
  act: "shop/counter 0",
  yes: "/trigger dw.cf set 6",
  no: "/trigger dw.cf set 7",
  says: "no",
  steps: [],
};
const ROWS = [LID, SHOP];

const str = (value: string) => ({ type: "string", value });
const compound = (value: Record<string, unknown>) => ({ type: "compound", value });
const answer = (word: string, command: string) =>
  compound({
    text: str("["),
    click_event: compound({ action: str("run_command"), command: str(command) }),
    extra: { type: "list", value: { type: "compound", value: [{ translate: str(word) }] } },
  });
/** A question line as the network carries it. */
const line = (row: ConfirmRow) => ({
  content: compound({
    text: str(""),
    extra: {
      type: "list",
      value: { type: "compound", value: [compound({ text: str("Lift it?") }).value, answer("yes", row.yes).value, answer("no", row.no).value] },
    },
  }),
  isActionBar: false,
});

function fakeBot() {
  const said: string[] = [];
  let hear: (p: unknown) => void = () => undefined;
  return {
    said,
    send: (p: unknown) => hear(p),
    bot: { _client: { on: (_e: string, f: (p: unknown) => void) => (hear = f) }, chat: (l: string) => void said.push(l) },
  };
}

test("a question is answered by its row, and only a question", () => {
  const b = fakeBot();
  const answered = answerQuestions(b.bot, ROWS, () => undefined);
  b.send({ content: compound({ text: str("A line of the story.") }), isActionBar: false });
  assert.deepEqual(b.said, []);
  b.send(line(LID));
  b.send(line(SHOP));
  assert.deepEqual(b.said, [LID.yes, SHOP.no]);
  assert.deepEqual(answered.map((a) => [a.row.act, a.said]), [[LID.act, "yes"], [SHOP.act, "no"]]);
});

test("a line that offers one of the two answers asks nothing", () => {
  const half = { extra: [{ text: "[", click_event: { action: "run_command", command: LID.yes } }] };
  assert.deepEqual(clickCommands(half), [LID.yes]);
  assert.equal(askedBy(ROWS, half), undefined);
  // The two answers of two different questions are no question either.
  const mixed = [half, { click_event: { action: "run_command", command: SHOP.no } }];
  assert.equal(askedBy(ROWS, mixed), undefined);
});

test("a step that makes the act passes only when the question was asked for it", () => {
  assert.equal(unasked(ROWS, [], 2), undefined);
  assert.match(unasked(ROWS, [], 3)!, /obj\/lift-the-lid asks confirm\/the-lid .* 0 of 1/);
  assert.equal(unasked(ROWS, [{ row: LID, said: "yes" }], 3), undefined);
  const twice = { ...LID, steps: [3, 5] };
  assert.match(unasked([twice], [{ row: twice, said: "yes" }], 5)!, /1 of 2/);
});
