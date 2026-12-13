import { test } from "node:test";
import assert from "node:assert/strict";
import { DialogRegistry, answerThrough, dialogCommands, refuseUnoffered, type ShownDialog } from "../src/dialog.ts";

// A network NBT string, and a dialog button running `command`, as
// node-minecraft-protocol decodes them (`anonymousNbt`).
const str = (value: string) => ({ type: "string", value });
const button = (label: string, command: string) => ({
  label: str(label),
  action: { type: "compound", value: { type: str("minecraft:run_command"), command: str(command) } },
});
const multiAction = (...buttons: ReturnType<typeof button>[]) => ({
  type: "compound",
  name: "",
  value: {
    type: str("minecraft:multi_action"),
    title: str("Curator"),
    actions: { type: "list", value: { type: "compound", value: buttons } },
  },
});

const registry = {
  id: "minecraft:dialog",
  entries: [
    { key: "minecraft:server_links" },
    { key: "gallery:curator_curator-root", value: multiAction(button("What?", "/trigger dw.dlg_curator set 1"), button("Read.", "/trigger dw.dlg_curator set 2")) },
    { key: "gallery:curator_curator-what", value: multiAction(button("I see.", "/trigger dw.dlg_curator set 4")) },
  ],
};

test("a registry dialog is read by its place in the registry the server sent", () => {
  const r = new DialogRegistry();
  assert.equal(r.size, 0);
  r.observe({ id: "minecraft:damage_type", entries: [{ key: "minecraft:fall" }] });
  assert.equal(r.size, 0, "a registry other than dialogs is not read");
  r.observe(registry);
  assert.equal(r.size, 3);
  assert.deepEqual(r.shown({ dialog: { dialog: 1 } }), {
    id: "gallery:curator_curator-root",
    commands: ["/trigger dw.dlg_curator set 1", "/trigger dw.dlg_curator set 2"],
  });
  assert.deepEqual(r.shown({ dialog: { dialog: 0 } }), { id: "minecraft:server_links", commands: [] });
  assert.equal(r.shown({ dialog: { dialog: 9 } }), undefined, "an index the registry does not hold names nothing");
  assert.deepEqual(r.shown({ dialog: { data: multiAction(button("x", "/trigger t set 3")) } }), {
    id: "inline",
    commands: ["/trigger t set 3"],
  });
});

test("every button kind's run_command is read, and no other action", () => {
  assert.deepEqual(
    dialogCommands({
      type: "minecraft:confirmation",
      yes: { label: "y", action: { type: "minecraft:run_command", command: "/trigger a set 1" } },
      no: { label: "n", action: { type: "minecraft:open_url", url: "https://example.invalid" } },
      exit_action: { label: "x", action: { type: "run_command", command: "/trigger a set 2" } },
    }),
    ["/trigger a set 1", "/trigger a set 2"],
  );
  assert.deepEqual(dialogCommands({ type: "minecraft:notice" }), []);
});

const root: ShownDialog = { id: "gallery:curator_curator-root", commands: ["/trigger dw.dlg_curator set 1", "/trigger dw.dlg_curator set 2"] };
const what: ShownDialog = { id: "gallery:curator_curator-what", commands: ["/trigger dw.dlg_curator set 4"] };

test("a command the dialog offers passes; one it does not names the dialog and its offer", () => {
  assert.equal(refuseUnoffered(root, "/trigger dw.dlg_curator set 2"), undefined);
  assert.equal(refuseUnoffered(root, "trigger dw.dlg_curator set 2"), undefined, "a leading slash is the same command");
  assert.equal(
    refuseUnoffered(root, "/trigger dw.dlg_curator set 3"),
    "dialog gallery:curator_curator-root offered [/trigger dw.dlg_curator set 1, /trigger dw.dlg_curator set 2], not /trigger dw.dlg_curator set 3",
  );
});

/** Drive `answerThrough` over a fixed sequence of dialogs, recording each press. */
async function walk(dialogs: (ShownDialog | undefined)[], presses: string[]) {
  const pressed: string[] = [];
  const refused = await answerThrough(
    presses,
    async (i) => dialogs[i],
    async (i) => {
      pressed.push(presses[i]!);
    },
  );
  return { refused, pressed };
}

test("a multi-hop answer presses each hop the dialog on screen offers", async () => {
  const r = await walk([root, what], ["/trigger dw.dlg_curator set 1", "/trigger dw.dlg_curator set 4"]);
  assert.equal(r.refused, undefined);
  assert.deepEqual(r.pressed, ["/trigger dw.dlg_curator set 1", "/trigger dw.dlg_curator set 4"]);
});

test("a hop the next dialog does not offer fails there, and nothing after it is pressed", async () => {
  const r = await walk([root, root], ["/trigger dw.dlg_curator set 1", "/trigger dw.dlg_curator set 4"]);
  assert.equal(
    r.refused,
    "dialog gallery:curator_curator-root offered [/trigger dw.dlg_curator set 1, /trigger dw.dlg_curator set 2], not /trigger dw.dlg_curator set 4",
  );
  assert.deepEqual(r.pressed, ["/trigger dw.dlg_curator set 1"]);
});

test("a step whose option is not on the dialog the click opened fails before any press", async () => {
  const r = await walk([root], ["/trigger dw.dlg_curator set 4"]);
  assert.match(r.refused ?? "", /^dialog gallery:curator_curator-root offered \[.*\], not \/trigger dw\.dlg_curator set 4$/);
  assert.deepEqual(r.pressed, []);
});

test("no dialog shown is a failure naming what opened nothing", async () => {
  assert.equal((await walk([undefined], ["/trigger t set 1"])).refused, "no dialog was shown after the click, not /trigger t set 1");
  assert.equal(
    (await walk([root, undefined], ["/trigger dw.dlg_curator set 1", "/trigger t set 4"])).refused,
    "no dialog was shown after `/trigger dw.dlg_curator set 1`, not /trigger t set 4",
  );
});
