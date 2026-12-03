// One-off reading of spec-0150 U2, U3, U5 on the pinned server, with the pinned bot library.
// Usage: node probe.mjs <tree> <server-jar> <java> <workdir> <port>
import { spawn } from "node:child_process";
import { createRequire } from "node:module";
import fs from "node:fs";
import path from "node:path";
import crypto from "node:crypto";

// The output is written in `delvec fmt` canonical form (keys sorted, two-space
// indent), so the committed reading is canonical as the run prints it.
const sorted = (v) => Array.isArray(v) ? v.map(sorted)
  : v && typeof v === "object" ? Object.fromEntries(Object.keys(v).sort().map((k) => [k, sorted(v[k])]))
  : v;
const [tree, jar, java, work, portS] = process.argv.slice(2);
const port = Number(portS);
const require = createRequire(path.join(tree, "harness", "package.json"));
const mineflayer = require("mineflayer");
const { isRejection } = await import(path.join(tree, "tools/lib/rcon.mjs"));
const pkg = (n) => JSON.parse(fs.readFileSync(path.join(tree, "harness/node_modules", n, "package.json"), "utf8")).version;
const out = { instrument: {
  server_jar_sha256: crypto.createHash("sha256").update(fs.readFileSync(jar)).digest("hex"),
  mineflayer: pkg("mineflayer"), "minecraft-protocol": pkg("minecraft-protocol"), "prismarine-physics": pkg("prismarine-physics"),
}, readings: {} };

if (process.env.EULA !== "TRUE") { console.error("EULA not TRUE in the environment"); process.exit(2); }
fs.mkdirSync(work, { recursive: true });
fs.writeFileSync(path.join(work, "eula.txt"), "eula=true\n");
fs.writeFileSync(path.join(work, "server.properties"), [
  `server-port=${port}`, "online-mode=false", "level-type=minecraft\\:flat", "spawn-protection=0",
  "gamemode=adventure", "difficulty=peaceful", "spawn-monsters=false", "generate-structures=false",
  "view-distance=4", "simulation-distance=4", "max-players=2", "enable-rcon=false", "motd=probe",
].join("\n") + "\n");

const srv = spawn(java, ["-Xmx1G", "-jar", jar, "nogui"], { cwd: work, stdio: ["pipe", "pipe", "pipe"] });
const lines = [];
let buf = "";
srv.stdout.on("data", (d) => { buf += d; let i; while ((i = buf.indexOf("\n")) >= 0) { lines.push(buf.slice(0, i)); buf = buf.slice(i + 1); } });
srv.stderr.on("data", () => {});
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
async function waitLine(re, from, ms = 180000) {
  const t0 = Date.now();
  while (Date.now() - t0 < ms) { for (let i = from; i < lines.length; i++) if (re.test(lines[i])) return i; await sleep(50); }
  throw new Error(`timed out waiting for ${re}`);
}
// A console command and the server's one reply line (the line after it in the log, from the server thread).
async function cmd(c, { allowReject = false } = {}) {
  const from = lines.length;
  srv.stdin.write(c + "\n");
  await sleep(300);
  const reply = lines.slice(from).map((l) => l.replace(/^\[[^\]]*\] \[[^\]]*\]: /, "")).filter((l) => !/^<probe>/.test(l));
  const text = reply.join(" | ");
  if (!allowReject && reply.some((l) => isRejection(l))) throw new Error(`rejected: ${c} -> ${text}`);
  return text;
}
let bot;
try {
  await waitLine(/Done \(/, 0);
  out.instrument.server_version_line = lines.find((l) => /Starting minecraft server version/.test(l));
  bot = mineflayer.createBot({ host: "127.0.0.1", port, username: "probe", version: "1.21.11", auth: "offline" });
  await new Promise((res, rej) => { bot.once("spawn", res); bot.once("error", rej); bot.once("kicked", (r) => rej(new Error("kicked " + r))); });
  await sleep(4000); // past the server's own load timeout (60 ticks)
  await cmd("gamemode adventure probe");
  const ground = async () => { for (let i = 0; i < 100 && !bot.entity.onGround; i++) await sleep(50); return bot.entity.onGround; };
  out.readings.on_ground_at_start = await ground();

  // U2: the sneaking flag, asked by an inline predicate.
  const pred = (v) => `execute as probe if predicate {condition:"minecraft:entity_properties",entity:"this",predicate:{flags:{is_sneaking:${v}}}}`;
  const u2 = {};
  u2.before_true = await cmd(pred(true), { allowReject: true });
  u2.before_false = await cmd(pred(false), { allowReject: true });
  bot.setControlState("sneak", true);
  await sleep(500);
  u2.held_true = await cmd(pred(true), { allowReject: true });
  u2.held_false = await cmd(pred(false), { allowReject: true });
  bot.setControlState("sneak", false);
  await sleep(500);
  u2.released_true = await cmd(pred(true), { allowReject: true });
  u2.released_false = await cmd(pred(false), { allowReject: true });
  out.readings.U2 = u2;

  // U3: the count of an item on a body, with a count of 0.
  const u3 = {};
  u3.give = await cmd("give probe minecraft:stick 5");
  await sleep(300);
  u3.client_count_before = bot.inventory.items().filter((i) => i.name === "stick").reduce((a, i) => a + i.count, 0);
  u3.clear0_first = await cmd("clear probe minecraft:stick 0", { allowReject: true });
  u3.clear0_second = await cmd("clear probe minecraft:stick 0", { allowReject: true });
  await sleep(300);
  u3.client_count_after = bot.inventory.items().filter((i) => i.name === "stick").reduce((a, i) => a + i.count, 0);
  u3.clear0_absent = await cmd("clear probe minecraft:diamond 0", { allowReject: true });
  u3.store_result = await cmd("execute store result score #n probe_n run clear probe minecraft:stick 0", { allowReject: true });
  out.readings.U3 = u3;

  // U5: a jump queued for one physics tick.
  const u5 = { runs: [] };
  u5.objective = await cmd("scoreboard objectives add probe_jumps minecraft.custom:minecraft.jump");
  for (let k = 0; k < 3; k++) {
    await ground(); await sleep(500);
    const y0 = bot.entity.position.y;
    const samples = [];
    let left = 0, back = 0, wasGround = bot.entity.onGround;
    const onMove = () => { const g = bot.entity.onGround; if (wasGround && !g) left++; if (!wasGround && g) back++; wasGround = g; samples.push(+(bot.entity.position.y - y0).toFixed(3)); };
    bot.on("physicsTick", onMove);
    bot.setControlState("jump", true);
    await bot.waitForTicks(1);
    bot.setControlState("jump", false);
    await bot.waitForTicks(30);
    bot.removeListener("physicsTick", onMove);
    const serverY = await cmd("data get entity probe Pos[1]");
    const stat = await cmd("scoreboard players get probe probe_jumps", { allowReject: true });
    u5.runs.push({ client_left_ground: left, client_back_on_ground: back, max_rise: Math.max(...samples), server_y_after: serverY, jump_stat: stat });
  }
  out.readings.U5 = u5;
} catch (e) {
  out.error = String(e && e.stack || e);
} finally {
  try { bot?.quit(); } catch {}
  srv.stdin.write("stop\n");
  await new Promise((r) => { const t = setTimeout(() => { srv.kill("SIGKILL"); r(); }, 60000); srv.on("exit", () => { clearTimeout(t); r(); }); });
  console.log(JSON.stringify(sorted(out), null, 2));
}
