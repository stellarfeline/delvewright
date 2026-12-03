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
let ebuf = ""; srv.stderr.on("data", (d) => { ebuf += d; let i; while ((i = ebuf.indexOf("\n")) >= 0) { lines.push("[E] " + ebuf.slice(0, i)); ebuf = ebuf.slice(i + 1); } });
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

  // U2 again, on an open platform, with and without player_loaded written.
  const u2 = { writes: [] };
  const w0 = bot._client.write.bind(bot._client);
  bot._client.write = (name, params) => { if (!/^(position|position_look|look|flying|keep_alive|tick_end|client_tick_end)$/.test(name)) u2.writes.push([name, JSON.stringify(params)]); return w0(name, params); };
  const px = Math.floor(bot.entity.position.x), pz = Math.floor(bot.entity.position.z);
  await cmd(`fill ${px-2} 100 ${pz-2} ${px+2} 100 ${pz+2} minecraft:stone`);
  await cmd(`tp probe ${px+0.5} 101 ${pz+0.5}`);
  await sleep(1500);
  const pred = (v) => `execute as probe if predicate {condition:"minecraft:entity_properties",entity:"this",predicate:{flags:{is_sneaking:${v}}}}`;
  const ask = async () => ({ t: await cmd(pred(true), { allowReject: true }), f: await cmd(pred(false), { allowReject: true }) });
  u2.before = await ask();
  bot.setControlState("sneak", true); await sleep(600);
  u2.held_unloaded = await ask();
  bot.setControlState("sneak", false); await sleep(600);
  u2.released_unloaded = await ask();
  bot._client.write("player_loaded", {}); await sleep(300);
  bot.setControlState("sneak", true); await sleep(600);
  u2.held_loaded = await ask();
  u2.held_loaded_pose = await cmd("data get entity probe Pose", { allowReject: true });
  bot.setControlState("sneak", false); await sleep(600);
  u2.released_loaded = await ask();
  out.readings.U2 = u2;
} catch (e) {
  out.error = String(e && e.stack || e);
} finally {
  try { bot?.quit(); } catch {}
  srv.stdin.write("stop\n");
  await new Promise((r) => { const t = setTimeout(() => { srv.kill("SIGKILL"); r(); }, 60000); srv.on("exit", () => { clearTimeout(t); r(); }); });
  console.log(JSON.stringify(sorted(out), null, 2));
}
