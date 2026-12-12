// What the pinned 1.21.11 server does with the things a festival-day level
// rests on — measured on a THROWAWAY pinned server, never the shared stack (the
// pattern of `warden-maze-probe.mjs`). Each question is answered by running it:
//
//   T1  a target block shot with a bow from 27 blocks: does `minecraft:target_hit`
//       fire for the shooter, for a snowball, for an arrow nobody shot, and can a
//       mineflayer bot land the hit;
//   T2  a firework rocket's burst damage by star count, and one fired from a
//       crossbow the bot loads;
//   T3  a goat beside a player holding wheat;
//   T4  a saddled pig under a rider holding a carrot on a stick, and `/ride`;
//   T5  a boat: mounting, what moves it with a passenger, where a dismount puts
//       the body, `execute on vehicle`;
//   T6  a minecart on rails: the same questions, plus a powered rail;
//   T7  a box selector's count over bodies, and a body on the box's edge;
//   T8  `effect give` and `damage` aimed at a mob;
//   T9  `minecraft:using_item` for a spyglass;
//   T10 a minecart at rest: on a powered launcher with nobody in it, under a
//       rider who boards, and pushed once on plain rail;
//   T11 a saddled pig whose speed is taken to nothing: does it wait, does
//       `minecraft:started_riding` fire for the rider, does the rider's client
//       still move it;
//   T12 the cart pushed at boarding under a delve's conditions: the summon a
//       build emits, a north-south line of twelve with a stop, a bot that
//       stands, walks into it, or has just left another vehicle;
//   T13 a saddled camel and three players who each click it: how many it
//       seats by a click.
//   T14 the yaw a summoned mount holds: saddled pigs summoned as a build seats a
//       vehicle (`Rotation:[<yaw>f,0f]`, the wait modifier), one per facing, beside
//       the same summon with `NoAI:1b` and one with no modifier; `Rotation` read
//       live every second with no player within 300 blocks, then with one beside
//       them, then from the saved entity region file.
//   T15 a mount summoned with `NoAI:1b` beside the wait modifier: is it boarded
//       by a click, does `started_riding` fire, does its reward's `NoAI:0b` give
//       it back to the rider, does it hold its yaw while it waits; a pig and a
//       tame horse.
//   T16 a boat driven by reported moves into a body in the water ahead: a
//       drowned held still. Where the server holds the boat, what it answers a
//       refused move with, and — the body gone — whether moves reported on from
//       where the client thinks it is are taken, against moves resumed from
//       where the server holds it.
//   T17 a mounted spear zombie as a build summons a wave's mounted stack: a
//       zombie horse carrying a helmeted iron-spear zombie, in a walled pen open
//       to the sky, in the same pen roofed, and under the sky in iron horse
//       armour; beside them a phantom held still, bare and helmeted; at daytime
//       1000. Is each body alive, on fire, still under its rider, and is the
//       armour piece worn down, read every 2 s for 60 s.
//   T18 the belfry's shot, rebuilt on the pad: a target block 17 up, 17 east and
//       15 south of the bot's feet over a top slab, loosed at as the harness
//       aimed until critical-path format 23 (`harness/src/shot.ts` as it stood
//       at d30a06757, the last revision that held it, kept byte for byte as
//       `validation/festival-probe-t18-shot.ts`: the
//       low arc through the centre, the arc the compiler's `metrics::arrow`
//       replays within 1e-9 and now exports); for every arrow, on its first tick (a tick function),
//       the shooter's position and rotation and the arrow's position and
//       motion, then where it lies and whether the target was hit.
//       `T18_TICK_RATE=<n>` runs the server at n ticks a second (`tick rate`),
//       the way a server that falls behind runs; `T18_DRAW=ticks` holds the
//       bow until the game time (read over rcon) has advanced that solver's
//       `SHOT_DRAW_TICKS`, instead of 1.2 s of wall time.
//   T19 a boat moored as a build moors one, nobody in it: in a basin one deep
//       held on the floor by a rim a block high, summoned at the build's rest
//       height one column in from the rim. Where it stands after 10 s alone;
//       after a chicken with its AI is loosed in the water column beside it;
//       and after the bot stands in that column and then walks at it. The
//       boat's `Pos` and its passengers read every half second. Then a
//       minecart summoned on the floor of a level rail cell: its `Pos`.
//
// One mineflayer bot is the player wherever a player is the question. Everything
// else is read back over rcon through the repo's one rejection rule
// (`tools/lib/rcon.mjs`). The datapack the advancement trials need is written
// into the container by this script and removed with it.
//
//   docker run -d --name dw-<round>-festival --cpus=2 --memory=2g -e EULA=TRUE \
//     -e TYPE=VANILLA -e VERSION=1.21.11 -e DIFFICULTY=easy \
//     -e LEVEL_TYPE=minecraft:flat -e SPAWN_MONSTERS=false -e SPAWN_ANIMALS=false \
//     -e ONLINE_MODE=FALSE -e ENABLE_RCON=TRUE -e RCON_PASSWORD=<pw> \
//     ghcr.io/stellarfeline/delvewright-base@sha256:<versions.toml [images.base].digest>
//   node validation/festival-probe.mjs dw-<round>-festival [only=T1,T5]
//
// The bot joins the container's own address (no host port is published), so the
// script runs on the Docker host; `PROBE_ADDR=127.0.0.1:<port>` joins a port the
// container publishes instead. mineflayer is the harness's pinned copy,
// resolved from `harness/` (run `npm ci` there first).
//
// Output: one TSV line per reading — trial, elapsed ms, and the fields the trial
// reads. The written record is `docs/reference/vehicles-animals-and-targets.md`.
import { createRequire } from 'node:module'
import { execFile } from 'node:child_process'
import { promisify } from 'node:util'
import { rconChannel } from '../tools/lib/rcon.mjs'

const require = createRequire(new URL('../harness/package.json', import.meta.url))
const mineflayer = require('mineflayer')
const { Vec3 } = require('vec3')
const execFileP = promisify(execFile)

const container = process.argv[2]
if (!container) {
  console.error('usage: node validation/festival-probe.mjs <container> [only=T1,T2,...]')
  process.exit(2)
}
const onlyArg = process.argv.slice(3).find((a) => a.startsWith('only='))
const only = onlyArg ? new Set(onlyArg.slice(5).split(',')) : null
const wants = (t) => !only || only.has(t)

const rcon = rconChannel(container)
const sleep = (ms) => new Promise((r) => setTimeout(r, ms))
const now = () => Date.now()

// ---- arena ------------------------------------------------------------------
// A stone pad at y=100 in a superflat world (its surface is at y=-60, so
// everything over the pad is open air and open sky). The bot's home is H.
const FLOOR_Y = 100
const H = { x: 200, y: 101, z: 200 }
const PAD = 60
const BOT = 'dw-fest-probe'
const OBJ = 'probe'

function valueOf(reply) {
  const m = reply.match(/entity data: (.*)$/s)
  return m ? m[1].trim() : null
}
async function entityGet(sel, path) {
  return valueOf(await rcon.probe(`data get entity ${sel} ${path}`))
}
function parsePos(s) {
  if (!s) return null
  const m = s.match(/\[([-\d.]+)d, ([-\d.]+)d, ([-\d.]+)d\]/)
  return m ? [Number(m[1]), Number(m[2]), Number(m[3])] : null
}
function parseNum(s) {
  if (!s) return null
  const m = s.match(/([-\d.]+)[fdbsL]?$/)
  return m ? Number(m[1]) : null
}
const dist2 = (a, b) => Math.hypot(a[0] - b[0], a[2] - b[2])
const f1 = (n) => (n == null ? '-' : Number(n).toFixed(1))
const f2 = (n) => (n == null ? '-' : Number(n).toFixed(2))

async function score(holder) {
  const r = await rcon.probe(`scoreboard players get ${holder} ${OBJ}`)
  const m = r.match(/ has (-?\d+) \[/)
  return m ? Number(m[1]) : 0
}
async function resetScore(holder) {
  await rcon.probe(`scoreboard players reset ${holder} ${OBJ}`)
}
/** A count over a selector, stored into a score and read back (`execute if entity` alone answers rcon nothing). */
async function countOf(selector) {
  await rcon.probe(`execute store result score #count ${OBJ} if entity ${selector}`)
  return score('#count')
}

let trialName = ''
let t0 = 0
function row(...fields) {
  console.log([trialName, `${now() - t0}ms`, ...fields].join('\t'))
}
function begin(name, note) {
  trialName = name
  t0 = now()
  console.log(`#TRIAL\t${name}\t${note}`)
}

// ---- the datapack the advancement trials read ---------------------------------
// Written into the container's world. `minecraft:target_hit` and
// `minecraft:using_item` are advancement criteria, so the only way to see them
// is an advancement whose reward counts, then re-arms itself.
const PACK = '/data/world/datapacks/dw_probe'
async function writeInContainer(path, content) {
  // The content travels as an argument: `execFile` has no stdin to feed `cat`.
  await execFileP('docker', ['exec', container, 'sh', '-c', 'mkdir -p "$(dirname "$1")" && printf %s "$2" > "$1"', 'sh', path, content])
}
async function installPack() {
  await writeInContainer(`${PACK}/pack.mcmeta`, JSON.stringify({ pack: { pack_format: 94, description: 'festival probe' } }))
  const adv = (trigger, conditions, fn) =>
    JSON.stringify({ criteria: { c: { trigger, conditions } }, rewards: { function: `dw_probe:${fn}` } })
  await writeInContainer(`${PACK}/data/dw_probe/advancement/target_any.json`, adv('minecraft:target_hit', {}, 'target_any'))
  await writeInContainer(`${PACK}/data/dw_probe/advancement/target_strong.json`, adv('minecraft:target_hit', { signal_strength: { min: 8 } }, 'target_strong'))
  await writeInContainer(`${PACK}/data/dw_probe/advancement/spyglass.json`, adv('minecraft:using_item', { item: { items: 'minecraft:spyglass' } }, 'spyglass'))
  await writeInContainer(`${PACK}/data/dw_probe/advancement/riding.json`, adv('minecraft:started_riding', {}, 'riding'))
  await writeInContainer(
    `${PACK}/data/dw_probe/function/riding.mcfunction`,
    `scoreboard players add #riding ${OBJ} 1\n` +
      `execute on vehicle run attribute @s[tag=dw_still] minecraft:movement_speed modifier remove dw_probe:still\n` +
      `execute on vehicle run data merge entity @s[tag=dw_push] {Motion:[0.3d,0.0d,0.0d]}\n` +
      `execute on vehicle run data merge entity @s[tag=dw_push_s] {Motion:[0.0d,0.0d,0.3d]}\n` +
      `execute on vehicle run data merge entity @s[tag=dw_noai] {NoAI:0b}\n` +
      `advancement revoke @s only dw_probe:riding\n`,
  )
  for (const n of ['target_any', 'target_strong', 'spyglass']) {
    await writeInContainer(`${PACK}/data/dw_probe/function/${n}.mcfunction`, `scoreboard players add #${n} ${OBJ} 1\nadvancement revoke @s only dw_probe:${n}\n`)
  }
  const r = await rcon.probe('reload')
  row('reload', r)
  const list = await rcon.probe('datapack list')
  if (!list.includes('dw_probe')) {
    const en = await rcon.probe('datapack enable "file/dw_probe"')
    row('datapack enable', en)
  }
  const after = await rcon.probe('datapack list')
  if (!after.includes('dw_probe')) throw new Error(`datapack not enabled: ${after}`)
  row('datapack list', after)
}

async function setup() {
  await rcon.run('gamerule spawn_mobs false')
  await rcon.run('gamerule random_tick_speed 0')
  await rcon.run('gamerule advance_time false')
  await rcon.run('time set noon')
  await rcon.run(`forceload add ${H.x - PAD - 8} ${H.z - PAD - 8} ${H.x + PAD + 8} ${H.z + PAD + 8}`)
  // 121 × 121 of stone, in strips a `fill` admits (32768 cells).
  for (let x = H.x - PAD; x <= H.x + PAD; x += 20) {
    await rcon.run(`fill ${x} ${FLOOR_Y} ${H.z - PAD} ${Math.min(x + 19, H.x + PAD)} ${FLOOR_Y} ${H.z + PAD} minecraft:stone`)
  }
  await rcon.probe(`scoreboard objectives add ${OBJ} dummy`)
  await installPack()
}

// ---- the bot ----------------------------------------------------------------
async function containerIp() {
  const { stdout } = await execFileP('docker', ['inspect', '-f', '{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}', container])
  const ip = stdout.trim()
  if (!ip) throw new Error('container has no IP address')
  return ip
}
async function joinBot(username = BOT) {
  // PROBE_ADDR=host:port joins a published port instead, for a Docker host
  // whose containers' own addresses the script cannot reach (Docker Desktop).
  const [host, port] = process.env.PROBE_ADDR ? process.env.PROBE_ADDR.split(':') : [await containerIp(), '25565']
  const bot = mineflayer.createBot({ host, port: Number(port), version: '1.21.11', username, auth: 'offline' })
  await new Promise((resolve, reject) => {
    bot.once('spawn', resolve)
    bot.once('kicked', (r) => reject(new Error(`kicked: ${JSON.stringify(r)}`)))
    bot.once('error', reject)
  })
  bot.on('error', (e) => console.error(`bot error: ${e?.message ?? e}`))
  bot.on('death', () => console.log(`#BOT\tdied`))
  bot.on('mount', () => console.log(`#BOT\tmount event`))
  bot.on('dismount', () => console.log(`#BOT\tdismount event`))
  return bot
}
async function home(bot, at = H) {
  await rcon.run(`tp ${BOT} ${at.x} ${at.y} ${at.z}`)
  bot.clearControlStates()
  await sleep(800)
}
async function heal() {
  await rcon.probe(`effect give ${BOT} minecraft:instant_health 1 10 true`)
  await rcon.probe(`effect give ${BOT} minecraft:saturation 1 10 true`)
}
async function hold(bot, itemName) {
  await rcon.run(`clear ${BOT}`)
  await sleep(300)
  if (!itemName) return
  await rcon.run(`give ${BOT} minecraft:${itemName}`)
  await sleep(600)
  const item = bot.inventory.items().find((i) => i.name === itemName)
  if (!item) throw new Error(`bot was given ${itemName} and holds none`)
  await bot.equip(item, 'hand')
  await sleep(300)
}
function entityNamed(bot, name) {
  return Object.values(bot.entities).find((e) => e.name === name)
}
async function botPos() {
  return parsePos(await entityGet(BOT, 'Pos'))
}
/** The client-side vehicle the bot believes it is in, and the server's word. */
async function rideState(bot) {
  const server = await entityGet(BOT, 'RootVehicle.Entity.id')
  return `clientVehicle=${bot.vehicle?.name ?? 'none'} serverRootVehicle=${server ?? 'none'}`
}
async function clearBodies() {
  for (const t of ['arrow', 'snowball', 'firework_rocket', 'item', 'experience_orb', 'goat', 'pig', 'horse', 'oak_boat', 'minecart', 'chicken']) {
    await rcon.probe(`kill @e[type=minecraft:${t}]`)
  }
  await sleep(600)
}

// ---- T1: the target block ----------------------------------------------------
async function t1(bot) {
  await home(bot)
  await clearBodies()
  const T = { x: H.x + 27, y: H.y + 1, z: H.z }
  begin('T1-target-bow', `a target block ${T.x - H.x} blocks east, its centre one block over the bot's feet; the bot draws a bow for 1.2 s and releases, aimed at the centre plus an elevation`)
  await rcon.run(`setblock ${T.x} ${T.y} ${T.z} minecraft:target`)
  // A backstop so a missed arrow is seen to miss rather than fly off.
  await rcon.run(`fill ${T.x + 2} ${FLOOR_Y + 1} ${T.z - 4} ${T.x + 2} ${FLOOR_Y + 8} ${T.z + 4} minecraft:stone`)
  await rcon.run(`gamemode survival ${BOT}`)
  await heal()
  await hold(bot, 'bow')
  await rcon.run(`give ${BOT} minecraft:arrow 64`)
  await sleep(500)
  await resetScore('#target_any')
  await resetScore('#target_strong')
  const centre = new Vec3(T.x + 0.5, T.y + 0.5, T.z + 0.5)
  for (const elev of [0, 1, 1.5, 2, 2.5, 3, 4]) {
    for (let k = 0; k < 2; k++) {
      await rcon.probe('kill @e[type=minecraft:arrow]')
      const before = await score('#target_any')
      const beforeStrong = await score('#target_strong')
      await bot.lookAt(centre.offset(0, elev, 0), true)
      await sleep(300)
      bot.activateItem()
      await sleep(1200)
      bot.deactivateItem()
      await sleep(1500)
      const arrows = await countOf('@e[type=minecraft:arrow]')
      const inTarget = await countOf(`@e[type=minecraft:arrow,x=${T.x - 1},y=${T.y - 1},z=${T.z - 1},dx=2,dy=2,dz=2]`)
      const after = await score('#target_any')
      const afterStrong = await score('#target_strong')
      row(`elev=${elev}`, `shot=${k}`, `arrowsInWorld=${arrows}`, `arrowsAtTarget=${inTarget}`, `target_hit=${after - before}`, `target_hit(strength>=8)=${afterStrong - beforeStrong}`, `pitchDeg=${(bot.entity.pitch * 180 / Math.PI).toFixed(1)}`)
    }
  }

  begin('T1-target-snowball', 'the same target; the bot throws a snowball at it from 6 blocks')
  await home(bot, { x: T.x - 6, y: H.y, z: H.z })
  await hold(bot, 'snowball')
  for (let k = 0; k < 3; k++) {
    await rcon.probe('kill @e[type=minecraft:snowball]')
    const before = await score('#target_any')
    await bot.lookAt(centre.offset(0, 0.3, 0), true)
    await sleep(300)
    bot.activateItem()
    await sleep(100)
    bot.deactivateItem()
    await sleep(1200)
    const after = await score('#target_any')
    row(`throw=${k}`, `target_hit=${after - before}`)
  }

  begin('T1-target-sourceless', 'an arrow summoned 6 blocks west of the target with Motion toward it; no player shot it')
  await home(bot)
  for (let k = 0; k < 3; k++) {
    await rcon.probe('kill @e[type=minecraft:arrow]')
    const before = await score('#target_any')
    await rcon.run(`summon minecraft:arrow ${T.x - 6} ${T.y + 0.5} ${T.z + 0.5} {Motion:[2.0d,0.1d,0.0d]}`)
    await sleep(1200)
    const inTarget = await countOf(`@e[type=minecraft:arrow,x=${T.x - 1},y=${T.y - 1},z=${T.z - 1},dx=2,dy=2,dz=2]`)
    const after = await score('#target_any')
    row(`summon=${k}`, `arrowsAtTarget=${inTarget}`, `target_hit=${after - before}`)
  }
  await rcon.probe(`setblock ${T.x} ${T.y} ${T.z} minecraft:air`)
  await rcon.probe(`fill ${T.x + 2} ${FLOOR_Y + 1} ${T.z - 4} ${T.x + 2} ${FLOOR_Y + 8} ${T.z + 4} minecraft:air`)
}

// ---- T2: rockets --------------------------------------------------------------
const rocketItem = (stars) => {
  const explosions = Array.from({ length: stars }, () => '{shape:"small_ball",colors:[I;16711680]}').join(',')
  return `{id:"minecraft:firework_rocket",count:1,components:{"minecraft:fireworks":{flight_duration:1,explosions:[${explosions}]}}}`
}
async function summonDummy(at, tag) {
  await rcon.probe(`kill @e[tag=${tag}]`)
  await rcon.run(`summon minecraft:pig ${at.x} ${at.y} ${at.z} {NoAI:1b,Silent:1b,PersistenceRequired:1b,Tags:["${tag}"],attributes:[{id:"minecraft:max_health",base:200d}],Health:200f}`)
  await sleep(400)
  return parseNum(await entityGet(`@e[tag=${tag},limit=1]`, 'Health'))
}
async function t2(bot) {
  await home(bot)
  await clearBodies()
  begin('T2-rocket-stars', 'a rocket summoned inside a NoAI pig (200 health) with LifeTime 1, by star count 0..7; the pig\'s health read 1.5 s later')
  const D = { x: H.x + 20.5, y: H.y, z: H.z + 0.5 }
  for (const stars of [0, 1, 2, 3, 4, 5, 6, 7]) {
    const before = await summonDummy(D, 'dw_rk')
    await rcon.run(`summon minecraft:firework_rocket ${D.x} ${D.y + 0.4} ${D.z} {LifeTime:1,ShotAtAngle:1b,FireworksItem:${rocketItem(stars)}}`)
    await sleep(1500)
    const after = parseNum(await entityGet('@e[tag=dw_rk,limit=1]', 'Health'))
    row(`stars=${stars}`, `healthBefore=${before}`, `healthAfter=${after}`, `damage=${before != null && after != null ? f1(before - after) : 'dead?'}`)
  }

  begin('T2-rocket-crossbow', 'the bot loads a crossbow with a 3-star rocket from its off hand (1.5 s charge, released), then fires at the pig 6 blocks east; the bot stands 6 blocks off')
  await rcon.run(`gamemode survival ${BOT}`)
  await heal()
  await hold(bot, 'crossbow')
  await rcon.run(`item replace entity ${BOT} weapon.offhand with minecraft:firework_rocket[fireworks={flight_duration:1,explosions:[{shape:"small_ball",colors:[I;16711680]},{shape:"small_ball",colors:[I;16711680]},{shape:"small_ball",colors:[I;16711680]}]}] 8`)
  await sleep(500)
  const near = { x: H.x + 6.5, y: H.y, z: H.z + 0.5 }
  const before = await summonDummy(near, 'dw_rk')
  await bot.lookAt(new Vec3(near.x, near.y + 0.6, near.z), true)
  await sleep(300)
  bot.activateItem()
  await sleep(1500)
  bot.deactivateItem()
  await sleep(500)
  const loaded = await rcon.probe(`execute if items entity ${BOT} weapon.mainhand minecraft:crossbow[charged_projectiles~{id:"minecraft:firework_rocket"}]`)
  row('loaded', loaded)
  const botBefore = bot.health
  await bot.lookAt(new Vec3(near.x, near.y + 0.6, near.z), true)
  await sleep(200)
  bot.activateItem()
  await sleep(150)
  bot.deactivateItem()
  await sleep(2000)
  const after = parseNum(await entityGet('@e[tag=dw_rk,limit=1]', 'Health'))
  const rockets = await countOf('@e[type=minecraft:firework_rocket]')
  row(`pigHealthBefore=${before}`, `pigHealthAfter=${after}`, `damage=${before != null && after != null ? f1(before - after) : '-'}`, `botHealthBefore=${botBefore}`, `botHealthAfter=${bot.health}`, `rocketsStillFlying=${rockets}`)
  await rcon.probe('kill @e[tag=dw_rk]')
}

// ---- T3: a goat and wheat ------------------------------------------------------
async function t3(bot) {
  await home(bot)
  await clearBodies()
  await rcon.run(`gamemode survival ${BOT}`)
  const trials = [['T3-goat-wheat', 'wheat'], ['T3-goat-control', 'stone'], ['T3-goat-wheat-2', 'wheat'], ['T3-goat-control-2', 'stone'], ['T3-goat-wheat-3', 'wheat'], ['T3-goat-control-3', 'stone']]
  for (const [name, item] of trials) {
    await clearBodies()
    await home(bot)
    await hold(bot, item)
    begin(name, `the bot holds ${item}; a goat summoned 9 blocks south; distance read every 0.5 s for 12 s; then the bot is moved 8 blocks west and the goat read for 10 s more`)
    const G = { x: H.x + 0.5, y: H.y, z: H.z + 9.5 }
    await rcon.run(`summon minecraft:goat ${G.x} ${G.y} ${G.z} {PersistenceRequired:1b,Tags:["dw_goat"]}`)
    await bot.lookAt(new Vec3(G.x, G.y + 1, G.z), true)
    const read = async (ms, label) => {
      const tStart = now()
      let nearest = Infinity
      let last = null
      while (now() - tStart < ms) {
        const p = parsePos(await entityGet('@e[tag=dw_goat,limit=1]', 'Pos'))
        const b = await botPos()
        last = p && b ? dist2(p, b) : null
        if (last != null) nearest = Math.min(nearest, last)
        row(label, `goatPos=${p?.map(f1)}`, `toBot=${f1(last)}`)
        await sleep(500)
      }
      return { nearest, last }
    }
    const a = await read(12_000, 'phase1')
    await rcon.run(`tp ${BOT} ${H.x - 8} ${H.y} ${H.z}`)
    await bot.lookAt(new Vec3(G.x, G.y + 1, G.z), true)
    const b = await read(10_000, 'phase2-botMoved8West')
    row('summary', `phase1Nearest=${f1(a.nearest)}`, `phase1Final=${f1(a.last)}`, `phase2Nearest=${f1(b.nearest)}`, `phase2Final=${f1(b.last)}`, `followed=${b.last != null && b.last <= 3.5}`)
  }
}

// ---- T4: a pig under a rider ---------------------------------------------------
async function tryDismount(bot) {
  // mineflayer's `dismount` sends `jump` on the 1.21 input packet; the game's
  // dismount key is sneak. Both are tried, each read on the server.
  bot.dismount()
  await sleep(800)
  const afterJump = await rideState(bot)
  if (!bot.vehicle) return `jumpInput: dismounted (${afterJump})`
  bot._client.write('player_input', { inputs: { shift: true } })
  await sleep(400)
  bot._client.write('player_input', { inputs: { shift: false } })
  await sleep(600)
  const afterShift = await rideState(bot)
  return `jumpInput: still mounted (${afterJump}); shiftInput: ${bot.vehicle ? 'still mounted' : 'dismounted'} (${afterShift})`
}
async function mountByClick(bot, name) {
  const e = entityNamed(bot, name)
  if (!e) throw new Error(`the bot's client sees no ${name}`)
  await bot.lookAt(e.position.offset(0, 0.5, 0), true)
  await sleep(200)
  bot.mount(e)
  await sleep(1000)
  return rideState(bot)
}
let riseHook = null
async function t4(bot) {
  await home(bot)
  await clearBodies()
  await rcon.run(`gamemode survival ${BOT}`)
  begin('T4-pig-carrot', 'a saddled pig 2 blocks east; the bot right-clicks it, holds a carrot on a stick, looks east; the pig\'s position read every 0.5 s for 6 s')
  const P = { x: H.x + 2.5, y: H.y, z: H.z + 0.5 }
  await rcon.run(`summon minecraft:pig ${P.x} ${P.y} ${P.z} {PersistenceRequired:1b,Tags:["dw_pig"],equipment:{saddle:{id:"minecraft:saddle",count:1}}}`)
  await sleep(600)
  await hold(bot, 'carrot_on_a_stick')
  row('mount', await mountByClick(bot, 'pig'))
  const start = parsePos(await entityGet('@e[tag=dw_pig,limit=1]', 'Pos'))
  row(`botPosOnServer=${(await botPos())?.map(f2)}`, `pigPos=${start?.map(f2)}`)
  await bot.lookAt(new Vec3(H.x + 60, H.y + 1.5, H.z + 0.5), true)
  const tStart = now()
  while (now() - tStart < 6000) {
    const p = parsePos(await entityGet('@e[tag=dw_pig,limit=1]', 'Pos'))
    row(`pigPos=${p?.map(f1)}`, `moved=${start && p ? f1(dist2(start, p)) : '-'}`, `dx=${start && p ? f1(p[0] - start[0]) : '-'}`)
    await sleep(500)
  }
  begin('T4-pig-no-carrot', 'the same ride, the hand emptied; 4 s')
  await rcon.run(`clear ${BOT}`)
  await sleep(500)
  const s2 = parsePos(await entityGet('@e[tag=dw_pig,limit=1]', 'Pos'))
  const t2s = now()
  while (now() - t2s < 4000) {
    const p = parsePos(await entityGet('@e[tag=dw_pig,limit=1]', 'Pos'))
    row(`pigPos=${p?.map(f1)}`, `moved=${s2 && p ? f1(dist2(s2, p)) : '-'}`)
    await sleep(500)
  }
  begin('T4-pig-client-move', 'the bot reports the pig\'s position 0.2 blocks east per tick for 2 s, the way a client steers; the server\'s reading of the pig')
  await hold(bot, 'carrot_on_a_stick')
  await clientDrive(bot, 'dw_pig', 'flat', 1, 0, 2000)
  // Obstacles are built ahead of where the pig now stands; the pig is never
  // teleported between trials, because the harness's client cannot parse this
  // version's entity teleport and would report from a stale position.
  const obstacle = async (name, note, build, ms) => {
    begin(name, note)
    const p0 = parsePos(await entityGet('@e[tag=dw_pig,limit=1]', 'Pos'))
    const sx = Math.floor(p0[0]) + 3
    const sz = Math.floor(p0[2])
    for (const line of build(sx, sz).split('\n')) await rcon.run(line)
    const x0 = bot.vehicle?.position?.x
    const reads = []
    const watcher = (async () => {
      const t = now()
      while (now() - t < ms + 600) {
        const p = parsePos(await entityGet('@e[tag=dw_pig,limit=1]', 'Pos'))
        if (p) reads.push(`${f2(p[0])}/${f2(p[1])}`)
        await sleep(200)
      }
    })()
    const p1 = await clientDrive(bot, 'dw_pig', `obstacleAtX=${sx} clientStartX=${f2(x0)}`, 1, 0, ms, 0.2, riseHook ? riseHook(sx) : null)
    riseHook = null
    await watcher
    row(`serverXYDuring=${reads.join(' ')}`)
    row(`pastObstacle=${p1 ? (p1[0] > sx + 1 ? 'yes' : 'no') : '-'}`, `serverX=${f2(p1?.[0])}`, `serverY=${f2(p1?.[1])}`, `clientX=${f2(bot.vehicle?.position?.x)}`)
    await rcon.probe(`fill ${sx} ${FLOOR_Y + 1} ${sz - 2} ${sx + 1} ${FLOOR_Y + 2} ${sz + 2} minecraft:air`)
  }
  await obstacle('T4-pig-client-full-step', 'a one-block step 3 blocks ahead; reports at the pig\'s own height for 2 s', (x, z) => `fill ${x} ${FLOOR_Y + 1} ${z - 2} ${x} ${FLOOR_Y + 1} ${z + 2} minecraft:stone`, 2000)
  await obstacle('T4-pig-client-wall', 'a two-block wall 3 blocks ahead; the same reports for 2 s', (x, z) => `fill ${x} ${FLOOR_Y + 1} ${z - 2} ${x} ${FLOOR_Y + 2} ${z + 2} minecraft:stone`, 2000)
  await obstacle('T4-pig-client-slab-step', 'a bottom slab 3 blocks ahead, then a full block; the same reports for 2 s', (x, z) => `fill ${x} ${FLOOR_Y + 1} ${z - 2} ${x} ${FLOOR_Y + 1} ${z + 2} minecraft:stone_slab\nfill ${x + 1} ${FLOOR_Y + 1} ${z - 2} ${x + 1} ${FLOOR_Y + 1} ${z + 2} minecraft:stone`, 2000)
  riseHook = (sx) => (x, y) => (x >= sx + 1.5 ? y + 1.0 : x >= sx + 0.5 ? y + 0.5 : y)
  await obstacle('T4-pig-client-slab-rise', 'a bottom slab 3 blocks ahead, then a full block; reports that rise 0.5 at the slab and 1.0 at the block', (x, z) => `fill ${x} ${FLOOR_Y + 1} ${z - 2} ${x} ${FLOOR_Y + 1} ${z + 2} minecraft:stone_slab\nfill ${x + 1} ${FLOOR_Y + 1} ${z - 2} ${x + 1} ${FLOOR_Y + 1} ${z + 2} minecraft:stone`, 2000)
  for (const [name, note, build] of [
    ['T4-pig-full-step', 'a one-block step across the pig\'s way east, 5 blocks ahead; 6 s of driving', (x, z) => `fill ${x} ${FLOOR_Y + 1} ${z - 2} ${x} ${FLOOR_Y + 1} ${z + 2} minecraft:stone`],
    ['T4-pig-slab-step', 'a bottom slab then a full block, as two half steps; 6 s of driving', (x, z) => `fill ${x} ${FLOOR_Y + 1} ${z - 2} ${x} ${FLOOR_Y + 1} ${z + 2} minecraft:stone_slab\nfill ${x + 1} ${FLOOR_Y + 1} ${z - 2} ${x + 1} ${FLOOR_Y + 1} ${z + 2} minecraft:stone`],
  ]) {
    begin(name, note)
    const p0 = parsePos(await entityGet('@e[tag=dw_pig,limit=1]', 'Pos'))
    const sx = Math.floor(p0[0]) + 5
    const sz = Math.floor(p0[2])
    for (const line of build(sx, sz).split('\n')) await rcon.run(line)
    await hold(bot, 'carrot_on_a_stick')
    await bot.lookAt(new Vec3(H.x + 80, H.y + 1.5, p0[2]), true)
    const ts = now()
    while (now() - ts < 6000) {
      const p = parsePos(await entityGet('@e[tag=dw_pig,limit=1]', 'Pos'))
      row(`pigPos=${p?.map(f2)}`, `stepAtX=${sx}`, `pastStep=${p ? (p[0] > sx + 1 ? 'yes' : 'no') : '-'}`)
      await sleep(500)
    }
    await rcon.probe(`fill ${sx} ${FLOOR_Y + 1} ${sz - 2} ${sx + 1} ${FLOOR_Y + 1} ${sz + 2} minecraft:air`)
  }
  begin('T4-pig-dismount', 'the bot dismounts: mineflayer\'s dismount (jump), then a sneak input')
  row(await tryDismount(bot))
  row(`botPosAfter=${(await botPos())?.map(f2)}`)
  begin('T4-pig-ride-command', '`ride <bot> mount <pig>` then `ride <bot> dismount`, each read on the server and the client')
  const m = await rcon.probe(`ride ${BOT} mount @e[tag=dw_pig,limit=1]`)
  await sleep(800)
  row(`mountReply=${m}`, await rideState(bot))
  const dm = await rcon.probe(`ride ${BOT} dismount`)
  await sleep(800)
  row(`dismountReply=${dm}`, await rideState(bot))
}

// ---- T5: a boat -----------------------------------------------------------------
async function readVehicle(bot, tag) {
  const v = parsePos(await entityGet(`@e[tag=${tag},limit=1]`, 'Pos'))
  const b = await botPos()
  return { v, b }
}
async function driveFor(bot, ms, tag, label) {
  const t = now()
  const { v: v0 } = await readVehicle(bot, tag)
  while (now() - t < ms) {
    bot.moveVehicle(0, 1)
    await sleep(50)
    if ((now() - t) % 500 < 60) {
      const { v, b } = await readVehicle(bot, tag)
      row(label, `vehiclePos=${v?.map(f2)}`, `botPos=${b?.map(f2)}`, `moved=${v0 && v ? f2(dist2(v0, v)) : '-'}`)
    }
  }
  const { v } = await readVehicle(bot, tag)
  row(label, 'summary', `moved=${v0 && v ? f2(dist2(v0, v)) : '-'}`)
}

/** The way a vanilla client moves a ridden body: it reports the vehicle's position. */
async function clientDrive(bot, tag, label, dx, dz, ms, perTick = 0.2, yAt = null) {
  const { v: s0, b: b0 } = await readVehicle(bot, tag)
  let x = bot.vehicle?.position?.x ?? s0[0]
  let z = bot.vehicle?.position?.z ?? s0[2]
  const y = bot.vehicle?.position?.y ?? s0[1]
  const yaw = bot.vehicle?.yaw ?? 0
  const t = now()
  let ticks = 0
  while (now() - t < ms) {
    x += dx * perTick
    z += dz * perTick
    ticks += 1
    bot._client.write('vehicle_move', { x, y: yAt ? yAt(x, y) : y, z, yaw, pitch: 0, onGround: true })
    await sleep(50)
  }
  await sleep(700)
  const { v: s1, b: b1 } = await readVehicle(bot, tag)
  row(label, `reported=${ticks} moves of ${perTick} (${f2(ticks * perTick)} blocks, y held at ${f2(y)})`, `vehiclePos=${s1?.map(f2)}`, `botPos=${b1?.map(f2)}`, `serverMoved=${s0 && s1 ? f2(dist2(s0, s1)) : '-'}`, `serverY=${f2(s1?.[1])}`, `clientVehiclePos=${bot.vehicle?.position?.toArray().map(f2)}`)
  return s1
}

async function t5(bot) {
  await home(bot)
  await clearBodies()
  await rcon.run(`gamemode survival ${BOT}`)
  begin('T5-boat', 'a basin 41 × 31 of water flush with the pad, one deep over stone; an oak boat 2 blocks south of the bot on the rim')
  const B = { x1: H.x - 20, z1: H.z + 25, x2: H.x + 20, z2: H.z + 55 }
  await rcon.run(`fill ${B.x1} ${FLOOR_Y} ${B.z1} ${B.x2} ${FLOOR_Y} ${B.z2} minecraft:water`)
  await rcon.run(`fill ${B.x1 - 1} ${FLOOR_Y - 1} ${B.z1 - 1} ${B.x2 + 1} ${FLOOR_Y - 1} ${B.z2 + 1} minecraft:stone`)
  await home(bot, { x: H.x + 0.5, y: H.y, z: B.z1 - 0.5 })
  await rcon.run(`summon minecraft:oak_boat ${H.x + 0.5} ${FLOOR_Y + 1} ${B.z1 + 1.5} {Tags:["dw_boat"]}`)
  await sleep(1000)
  const settled = parsePos(await entityGet('@e[tag=dw_boat,limit=1]', 'Pos'))
  row(`boatSettledPos=${settled?.map(f2)}`, 'the boat floats where the water puts it')
  await hold(bot, null)
  row('mount', await mountByClick(bot, 'oak_boat'))
  const { v, b } = await readVehicle(bot, 'dw_boat')
  row(`boatPos=${v?.map(f2)}`, `botPosOnServer=${b?.map(f2)}`, `botPosOnClient=${bot.entity.position.toArray().map(f2)}`)
  await rcon.probe(`execute store result score #onv ${OBJ} as ${BOT} on vehicle if entity @s[type=minecraft:oak_boat]`)
  row(`executeOnVehicleBoat=${await score('#onv')}`, `(1 = the rider's vehicle is an oak boat)`)
  const inBox = await countOf(`@a[name=${BOT},x=${B.x1},y=${FLOOR_Y - 1},z=${B.z1},dx=${B.x2 - B.x1},dy=4,dz=${B.z2 - B.z1}]`)
  row(`riderCountedInBasinBox=${inBox}`)
  await bot.lookAt(new Vec3(H.x + 0.5, FLOOR_Y + 1, B.z2), true)
  await driveFor(bot, 4000, 'dw_boat', 'forwardInput')
  // The way a vanilla client drives a boat: it computes the boat's physics and
  // reports the boat's position. Here the position is reported along a straight
  // line south at a stated speed, and the server's own reading of the boat says
  // whether it took the report.
  for (const [perTick, ms] of [[0.1, 1000], [0.25, 1000], [0.5, 1000], [1.0, 500]]) {
    const { v: s0 } = await readVehicle(bot, 'dw_boat')
    const t = now()
    let z = bot.vehicle?.position?.z ?? s0[2]
    const x = s0[0]
    let ticks = 0
    row(`speed ${(perTick * 20).toFixed(0)}b/s`, `clientBoatZ=${f2(bot.vehicle?.position?.z)}`, `serverBoatZ=${f2(s0?.[2])}`)
    while (now() - t < ms) {
      z += perTick
      ticks += 1
      bot._client.write('vehicle_move', { x, y: s0[1], z, yaw: 0, pitch: 0, onGround: true })
      await sleep(50)
    }
    await sleep(600)
    const { v: s1, b: b1 } = await readVehicle(bot, 'dw_boat')
    row(`clientVehicleMove(${perTick}/tick=${(perTick * 20).toFixed(0)}b/s)`, `reported=${ticks} moves, ${f2(ticks * perTick)} blocks`, `boatPos=${s1?.map(f2)}`, `botPos=${b1?.map(f2)}`, `serverMoved=${s0 && s1 ? f2(dist2(s0, s1)) : '-'}`, `clientBoatZ=${f2(bot.vehicle?.position?.z)}`)
  }
  await rcon.run(`execute as @e[tag=dw_boat,limit=1] run data merge entity @s {Motion:[0.0d,0.0d,0.6d]}`)
  await sleep(1500)
  const { v: v2, b: b2 } = await readVehicle(bot, 'dw_boat')
  row('motionMerge', `boatPos=${v2?.map(f2)}`, `botPos=${b2?.map(f2)}`, `moved=${v && v2 ? f2(dist2(v, v2)) : '-'}`)
  await rcon.run(`tp @e[tag=dw_boat,limit=1] ${H.x + 0.5} ${FLOOR_Y + 1} ${B.z1 + 12.5}`)
  await sleep(1000)
  const { v: v3, b: b3 } = await readVehicle(bot, 'dw_boat')
  row('tpVehicle', `boatPos=${v3?.map(f2)}`, `botPosOnServer=${b3?.map(f2)}`, `botPosOnClient=${bot.entity.position.toArray().map(f2)}`, await rideState(bot))
  // A chained teleport, the way a walk driver moves a puppet: ten steps of one block.
  for (let i = 1; i <= 10; i++) {
    await rcon.run(`tp @e[tag=dw_boat,limit=1] ${H.x + 0.5 + i} ${FLOOR_Y + 1} ${B.z1 + 12.5}`)
    await sleep(100)
  }
  await sleep(800)
  const { v: v4, b: b4 } = await readVehicle(bot, 'dw_boat')
  row('tpChain', `boatPos=${v4?.map(f2)}`, `botPosOnServer=${b4?.map(f2)}`, await rideState(bot))
  begin('T5-boat-dismount', 'the bot dismounts in open water: mineflayer\'s dismount (jump), then a sneak input; where the body is read')
  row(await tryDismount(bot))
  await sleep(1000)
  const after = await botPos()
  row(`botPosAfter=${after?.map(f2)}`, `boatPos=${parsePos(await entityGet('@e[tag=dw_boat,limit=1]', 'Pos'))?.map(f2)}`, `inWater=${after ? (after[1] < FLOOR_Y + 1 ? 'yes' : 'no') : '-'}`)
  begin('T5-boat-ride-command', '`ride` mounts and dismounts the bot into the boat')
  const m = await rcon.probe(`ride ${BOT} mount @e[tag=dw_boat,limit=1]`)
  await sleep(800)
  row(`mountReply=${m}`, await rideState(bot), `botPos=${(await botPos())?.map(f2)}`)
  const dm = await rcon.probe(`ride ${BOT} dismount`)
  await sleep(800)
  row(`dismountReply=${dm}`, await rideState(bot), `botPos=${(await botPos())?.map(f2)}`)
  await rcon.probe('kill @e[tag=dw_boat]')
  await rcon.probe(`fill ${B.x1} ${FLOOR_Y} ${B.z1} ${B.x2} ${FLOOR_Y} ${B.z2} minecraft:stone`)
}

// ---- T6: a minecart --------------------------------------------------------------
async function t6(bot) {
  await home(bot)
  await clearBodies()
  await rcon.run(`gamemode survival ${BOT}`)
  begin('T6-minecart', 'a straight rail 60 long on the pad, three powered rails on redstone blocks 6..8 in; a minecart at its west end, the bot 2 blocks south')
  const R = { x1: H.x - 55, x2: H.x + 5, z: H.z - 20 }
  await rcon.run(`fill ${R.x1} ${FLOOR_Y + 1} ${R.z} ${R.x2} ${FLOOR_Y + 1} ${R.z} minecraft:rail`)
  await rcon.run(`fill ${R.x1 + 6} ${FLOOR_Y} ${R.z} ${R.x1 + 8} ${FLOOR_Y} ${R.z} minecraft:redstone_block`)
  await rcon.run(`fill ${R.x1 + 6} ${FLOOR_Y + 1} ${R.z} ${R.x1 + 8} ${FLOOR_Y + 1} ${R.z} minecraft:powered_rail`)
  await rcon.run(`summon minecraft:minecart ${R.x1 + 2.5} ${FLOOR_Y + 1.1} ${R.z + 0.5} {Tags:["dw_cart"]}`)
  await home(bot, { x: R.x1 + 2.5, y: H.y, z: R.z + 2.5 })
  await hold(bot, null)
  row('mount', await mountByClick(bot, 'minecart'))
  const { v, b } = await readVehicle(bot, 'dw_cart')
  row(`cartPos=${v?.map(f2)}`, `botPosOnServer=${b?.map(f2)}`)
  await rcon.probe(`execute store result score #onv ${OBJ} as ${BOT} on vehicle if entity @s[type=minecraft:minecart]`)
  row(`executeOnVehicleMinecart=${await score('#onv')}`)
  await bot.lookAt(new Vec3(R.x2, FLOOR_Y + 1.5, R.z + 0.5), true)
  await driveFor(bot, 3000, 'dw_cart', 'forwardInput')
  await clientDrive(bot, 'dw_cart', 'clientVehicleMoveAlongRail', 1, 0, 2000)
  await rcon.run(`tp @e[tag=dw_cart,limit=1] ${R.x1 + 2.5} ${FLOOR_Y + 1.1} ${R.z + 0.5}`)
  await sleep(800)
  await rcon.run(`execute as @e[tag=dw_cart,limit=1] run data merge entity @s {Motion:[0.3d,0.0d,0.0d]}`)
  const t = now()
  const { v: v0 } = await readVehicle(bot, 'dw_cart')
  let last = v0
  while (now() - t < 12000) {
    const { v: vv, b: bb } = await readVehicle(bot, 'dw_cart')
    row('motionMerge', `cartPos=${vv?.map(f2)}`, `botPos=${bb?.map(f2)}`, `moved=${v0 && vv ? f2(dist2(v0, vv)) : '-'}`, `speedBlocksPerSec=${last && vv ? f2(dist2(last, vv) * 2) : '-'}`)
    last = vv
    await sleep(500)
  }
  await rcon.run(`tp @e[tag=dw_cart,limit=1] ${R.x1 + 2.5} ${FLOOR_Y + 1.1} ${R.z + 0.5}`)
  await sleep(1000)
  const { v: v3, b: b3 } = await readVehicle(bot, 'dw_cart')
  row('tpVehicle', `cartPos=${v3?.map(f2)}`, `botPosOnServer=${b3?.map(f2)}`, await rideState(bot))
  begin('T6-minecart-dismount', 'the bot dismounts: mineflayer\'s dismount (jump), then a sneak input')
  row(await tryDismount(bot))
  row(`botPosAfter=${(await botPos())?.map(f2)}`)
  begin('T6-minecart-ride-command', '`ride` mounts and dismounts the bot into the cart')
  const m = await rcon.probe(`ride ${BOT} mount @e[tag=dw_cart,limit=1]`)
  await sleep(800)
  row(`mountReply=${m}`, await rideState(bot))
  const dm = await rcon.probe(`ride ${BOT} dismount`)
  await sleep(800)
  row(`dismountReply=${dm}`, await rideState(bot))
  await rcon.probe('kill @e[tag=dw_cart]')
  await rcon.probe(`fill ${R.x1} ${FLOOR_Y + 1} ${R.z} ${R.x2} ${FLOOR_Y + 1} ${R.z} minecraft:air`)
  await rcon.probe(`fill ${R.x1 + 6} ${FLOOR_Y} ${R.z} ${R.x1 + 8} ${FLOOR_Y} ${R.z} minecraft:stone`)
}

// ---- T7: a box selector over bodies ---------------------------------------------
async function t7(bot) {
  await home(bot)
  await clearBodies()
  begin('T7-census', 'a pen box x 230..236, z 200..204, y 100..103 (dx=6,dy=3,dz=4); goats NoAI, summoned at stated centres; the selector\'s count read')
  const box = 'x=230,y=100,z=200,dx=6,dy=3,dz=4'
  const put = async (tag, x, z) => {
    await rcon.run(`summon minecraft:goat ${x} ${FLOOR_Y + 1} ${z} {NoAI:1b,Silent:1b,PersistenceRequired:1b,Tags:["dw_pen","${tag}"]}`)
    await sleep(200)
  }
  await put('a', 231.5, 201.5)
  await put('b', 233.5, 202.5)
  await put('c', 235.5, 203.5)
  row('threeInside', `count=${await countOf(`@e[tag=dw_pen,${box}]`)}`)
  await put('edge1', 237.3, 202.5)
  row('fourthCentre237.3(hitbox 236.85..237.75)', `count=${await countOf(`@e[tag=dw_pen,${box}]`)}`, `edgeOnly=${await countOf(`@e[tag=edge1,${box}]`)}`)
  await rcon.probe('kill @e[tag=edge1]')
  await put('edge2', 237.6, 202.5)
  row('fourthCentre237.6(hitbox 237.15..238.05)', `count=${await countOf(`@e[tag=dw_pen,${box}]`)}`, `edgeOnly=${await countOf(`@e[tag=edge2,${box}]`)}`)
  await rcon.probe('kill @e[tag=edge2]')
  await put('edge3', 229.7, 202.5)
  row('fourthCentre229.7(hitbox 229.25..230.15)', `count=${await countOf(`@e[tag=dw_pen,${box}]`)}`, `edgeOnly=${await countOf(`@e[tag=edge3,${box}]`)}`)
  await rcon.probe('kill @e[tag=edge3]')
  await put('edge4', 229.4, 202.5)
  row('fourthCentre229.4(hitbox 228.95..229.85)', `count=${await countOf(`@e[tag=dw_pen,${box}]`)}`, `edgeOnly=${await countOf(`@e[tag=edge4,${box}]`)}`)
  await rcon.probe('kill @e[tag=edge4]')
  await rcon.run(`execute store result score #pen ${OBJ} if entity @e[tag=dw_pen,${box}]`)
  row(`storeResultScore=${await score('#pen')}`)
  // The harness's runtime method under the ruling: teleport the animals in, then count.
  await rcon.run('tp @e[tag=a] 250.5 101 250.5')
  row('oneTeleportedOut', `count=${await countOf(`@e[tag=dw_pen,${box}]`)}`)
  await rcon.run('tp @e[tag=a] 232.5 101 203.5')
  row('teleportedBackIn', `count=${await countOf(`@e[tag=dw_pen,${box}]`)}`)
  await rcon.probe('kill @e[tag=dw_pen]')
}

// ---- T8: effect and damage aimed at a mob --------------------------------------------
async function t8(bot) {
  await home(bot)
  await clearBodies()
  begin('T8-mob-effect-damage', 'a NoAI pig (200 health) 5 east; `effect give` glowing, `damage` plain, `damage … by <bot>`; health, effects and position read')
  const D = { x: H.x + 5.5, y: H.y, z: H.z + 0.5 }
  const before = await summonDummy(D, 'dw_fx')
  row(`effectGive=${await rcon.probe('effect give @e[tag=dw_fx] minecraft:glowing 10 0 true')}`)
  await sleep(300)
  row(`active_effects=${await entityGet('@e[tag=dw_fx,limit=1]', 'active_effects')}`)
  const p0 = parsePos(await entityGet('@e[tag=dw_fx,limit=1]', 'Pos'))
  row(`damagePlain=${await rcon.probe('damage @e[tag=dw_fx,limit=1] 3 minecraft:generic')}`)
  await sleep(300)
  const h1 = parseNum(await entityGet('@e[tag=dw_fx,limit=1]', 'Health'))
  const p1 = parsePos(await entityGet('@e[tag=dw_fx,limit=1]', 'Pos'))
  row(`healthBefore=${before}`, `healthAfterPlain=${h1}`, `movedAfterPlain=${p0 && p1 ? f2(dist2(p0, p1)) : '-'}`)
  row(`damageBy=${await rcon.probe(`damage @e[tag=dw_fx,limit=1] 3 minecraft:player_attack by ${BOT}`)}`)
  await sleep(600)
  const h2 = parseNum(await entityGet('@e[tag=dw_fx,limit=1]', 'Health'))
  const p2 = parsePos(await entityGet('@e[tag=dw_fx,limit=1]', 'Pos'))
  row(`healthAfterBy=${h2}`, `movedAfterBy=${p1 && p2 ? f2(dist2(p1, p2)) : '-'}`, '(NoAI: a body that does not move)')
  await rcon.probe('kill @e[tag=dw_fx]')
  // The same two blows on a body with its AI, which the knockback can move.
  await rcon.run(`summon minecraft:pig ${D.x} ${D.y} ${D.z} {Silent:1b,PersistenceRequired:1b,Tags:["dw_fx2"],attributes:[{id:"minecraft:max_health",base:200d},{id:"minecraft:movement_speed",base:0d}],Health:200f}`)
  await sleep(500)
  const q0 = parsePos(await entityGet('@e[tag=dw_fx2,limit=1]', 'Pos'))
  await rcon.probe('damage @e[tag=dw_fx2,limit=1] 3 minecraft:generic')
  await sleep(800)
  const q1 = parsePos(await entityGet('@e[tag=dw_fx2,limit=1]', 'Pos'))
  await rcon.probe(`damage @e[tag=dw_fx2,limit=1] 3 minecraft:player_attack by ${BOT}`)
  await sleep(800)
  const q2 = parsePos(await entityGet('@e[tag=dw_fx2,limit=1]', 'Pos'))
  row('aiBody', `movedAfterPlain=${q0 && q1 ? f2(dist2(q0, q1)) : '-'}`, `movedAfterBy=${q1 && q2 ? f2(dist2(q1, q2)) : '-'}`, `awayFromBot=${q1 && q2 ? f2(dist2(q2, [H.x, 0, H.z]) - dist2(q1, [H.x, 0, H.z])) : '-'}`)
  await rcon.probe('kill @e[tag=dw_fx2]')
}

// ---- T9: the spyglass ------------------------------------------------------------------
async function t9(bot) {
  await home(bot)
  await rcon.run(`gamemode survival ${BOT}`)
  begin('T9-spyglass', 'the bot raises a spyglass for 1.5 s; the `using_item` advancement\'s count read (it re-arms itself each tick)')
  await hold(bot, 'spyglass')
  await resetScore('#spyglass')
  await bot.lookAt(new Vec3(H.x + 30, H.y + 1, H.z), true)
  bot.activateItem()
  await sleep(1500)
  bot.deactivateItem()
  await sleep(600)
  row(`using_item_ticks=${await score('#spyglass')}`)
  await rcon.run(`clear ${BOT}`)
}

// ---- T10: a minecart at rest ------------------------------------------------------
async function watch(tag, label, ms, every = 500) {
  const t = now()
  const p0 = parsePos(await entityGet(`@e[tag=${tag},limit=1]`, 'Pos'))
  let last = p0
  let lastT = now()
  while (now() - t < ms) {
    await sleep(every)
    const p = parsePos(await entityGet(`@e[tag=${tag},limit=1]`, 'Pos'))
    const dt = (now() - lastT) / 1000
    row(label, `pos=${p?.map(f2)}`, `moved=${p0 && p ? f2(dist2(p0, p)) : '-'}`, `speedBlocksPerSec=${last && p ? f2(dist2(last, p) / dt) : '-'}`)
    last = p
    lastT = now()
  }
  return { p0, p1: last }
}
async function t10(bot) {
  await home(bot)
  await clearBodies()
  await rcon.run(`gamemode survival ${BOT}`)
  await resetScore('#riding')
  const R = { x1: H.x - 55, x2: H.x + 5, z: H.z - 24 }
  const y = FLOOR_Y + 1
  const lay = async () => {
    await rcon.run(`fill ${R.x1} ${y} ${R.z} ${R.x2} ${y} ${R.z} minecraft:rail`)
    await rcon.run(`setblock ${R.x1 - 1} ${y} ${R.z} minecraft:stone`)
  }
  const launcher = async () => {
    await rcon.run(`setblock ${R.x1} ${FLOOR_Y} ${R.z} minecraft:redstone_block`)
    await rcon.run(`setblock ${R.x1} ${y} ${R.z} minecraft:powered_rail[shape=east_west]`)
  }
  await lay()
  await launcher()
  row('launcherState', await rcon.probe(`execute if block ${R.x1} ${y} ${R.z} minecraft:powered_rail[powered=true]`))

  begin('T10-launcher-empty', 'a powered rail on a redstone block, a stone block behind it, 60 plain rails on; a minecart summoned on the launcher with nobody in it; its position every 0.5 s for 12 s')
  await rcon.run(`summon minecraft:minecart ${R.x1 + 0.5} ${y + 0.1} ${R.z + 0.5} {Tags:["dw_cart"]}`)
  await watch('dw_cart', 'empty', 12000)
  await rcon.probe('kill @e[tag=dw_cart]')

  begin('T10-launcher-ridden', 'the same launcher; the bot is seated in a cart on plain rail 3 cells on by `ride`, and cart and rider are teleported onto the launcher; 14 s')
  await rcon.run(`summon minecraft:minecart ${R.x1 + 3.5} ${y + 0.1} ${R.z + 0.5} {Tags:["dw_cart"]}`)
  await home(bot, { x: R.x1 + 3.5, y: H.y, z: R.z + 2.5 })
  await sleep(500)
  row('rideMount', await rcon.probe(`ride ${BOT} mount @e[tag=dw_cart,limit=1]`), await rideState(bot))
  await sleep(1500)
  row('restOnPlainRail', `cartPos=${parsePos(await entityGet('@e[tag=dw_cart,limit=1]', 'Pos'))?.map(f2)}`)
  await rcon.run(`tp @e[tag=dw_cart,limit=1] ${R.x1 + 0.5} ${y + 0.1} ${R.z + 0.5}`)
  await watch('dw_cart', 'ridden', 14000)
  row('end', await rideState(bot), `botPos=${(await botPos())?.map(f2)}`)
  await rcon.probe(`ride ${BOT} dismount`)
  await rcon.probe('kill @e[tag=dw_cart]')

  begin('T10-rest-on-plain-rail', 'the launcher replaced by plain rail; a cart on plain rail with nobody in it for 4 s, then the bot boards by a click and sits 4 s')
  await rcon.run(`setblock ${R.x1} ${y} ${R.z} minecraft:rail[shape=east_west]`)
  await rcon.run(`setblock ${R.x1} ${FLOOR_Y} ${R.z} minecraft:stone`)
  await rcon.run(`summon minecraft:minecart ${R.x1 + 3.5} ${y + 0.1} ${R.z + 0.5} {Tags:["dw_cart"]}`)
  await home(bot, { x: R.x1 + 3.5, y: H.y, z: R.z + 2.5 })
  await watch('dw_cart', 'empty', 4000, 1000)
  const before = await score('#riding')
  row('mount', await mountByClick(bot, 'minecart'), `startedRidingCount=${(await score('#riding')) - before}`)
  await watch('dw_cart', 'seated', 4000, 1000)

  begin('T10-push-on-plain-rail', 'the seated cart given a motion of 0.3 east a tick once, on 57 cells of plain rail with no powered rail; 30 s')
  await rcon.run(`execute as @e[tag=dw_cart,limit=1] run data merge entity @s {Motion:[0.3d,0.0d,0.0d]}`)
  await watch('dw_cart', 'pushed', 30000, 1000)
  await rcon.probe(`ride ${BOT} dismount`)
  await rcon.probe('kill @e[tag=dw_cart]')

  begin('T10-push-on-boarding', 'a cart at rest on plain rail tagged for the `started_riding` reward, which writes a motion of 0.3 east a tick to the rider\'s vehicle; the bot boards by a click; 12 s')
  await rcon.run(`summon minecraft:minecart ${R.x1 + 3.5} ${y + 0.1} ${R.z + 0.5} {Tags:["dw_cart","dw_push"]}`)
  await home(bot, { x: R.x1 + 3.5, y: H.y, z: R.z + 2.5 })
  const b2 = await score('#riding')
  row('mount', await mountByClick(bot, 'minecart'), `startedRidingCount=${(await score('#riding')) - b2}`)
  await watch('dw_cart', 'boarded', 12000, 1000)
  row('end', await rideState(bot))
  await rcon.probe(`ride ${BOT} dismount`)
  await sleep(500)
  begin('T10-left-cart', 'the rider gone, the cart where it was left; 4 s')
  await watch('dw_cart', 'left', 4000, 1000)
  await rcon.probe('kill @e[tag=dw_cart]')
  await rcon.probe(`fill ${R.x1 - 1} ${y} ${R.z} ${R.x2} ${y} ${R.z} minecraft:air`)
}

// ---- T12: the push at boarding, as a delve seats and boards a cart ---------------
async function t12(bot) {
  await home(bot)
  await clearBodies()
  await rcon.run(`gamemode survival ${BOT}`)
  const R = { x: H.x + 20, z0: H.z - 30, n: 12 }
  const y = FLOOR_Y + 1
  for (let i = 0; i < R.n; i++) await rcon.run(`setblock ${R.x} ${y} ${R.z0 + i} minecraft:rail[shape=north_south,waterlogged=false]`)
  await rcon.run(`setblock ${R.x} ${y} ${R.z0 + R.n} minecraft:stone`)
  const seat = `${R.x + 0.5} ${y}.0 ${R.z0 + 0.5}`
  const cart = () => rcon.run(`summon minecraft:minecart ${seat} {Invulnerable:1b,Rotation:[0f,0f],Tags:["dw_cart","dw_push_s"]}`)
  const motion = async () => `motion=${await entityGet('@e[tag=dw_cart,limit=1]', 'Motion')}`
  const run = async (label) => {
    row(label, await rideState(bot), await motion(), `startedRiding=${await score('#riding')}`)
    await watch('dw_cart', label, 8000, 1000)
    bot.clearControlStates()
    await rcon.probe(`ride ${BOT} dismount`)
    await rcon.probe('kill @e[tag=dw_cart]')
    await sleep(600)
  }
  const click = (b) => {
    const e = entityNamed(b, 'minecart')
    if (!e) throw new Error("the bot's client sees no minecart")
    b.mount(e)
  }

  begin('T12-still', 'the build\'s summon on the line\'s first cell; the bot stands one cell west and clicks')
  await cart()
  await home(bot, { x: R.x - 0.5, y: H.y, z: R.z0 + 0.5 })
  await resetScore('#riding')
  await bot.lookAt(entityNamed(bot, 'minecart').position.offset(0, 0.5, 0), true)
  click(bot)
  await sleep(150)
  await run('still')

  begin('T12-walking', 'the same; the bot starts three cells west, holds forward toward the cart, clicks when within two blocks, and keeps forward held')
  await cart()
  await home(bot, { x: R.x - 2.5, y: H.y, z: R.z0 + 0.5 })
  await resetScore('#riding')
  await bot.lookAt(entityNamed(bot, 'minecart').position.offset(0, 0.5, 0), true)
  bot.setControlState('forward', true)
  for (let i = 0; i < 40 && bot.entity.position.x < R.x - 1.2; i++) await sleep(50)
  click(bot)
  await sleep(150)
  await run('walking')

  begin('T12-bumped', 'the same; the bot walks into the cart for a second before it clicks, forward held throughout')
  await cart()
  await home(bot, { x: R.x - 2.5, y: H.y, z: R.z0 + 0.5 })
  await resetScore('#riding')
  await bot.lookAt(entityNamed(bot, 'minecart').position.offset(0, 0.5, 0), true)
  bot.setControlState('forward', true)
  await sleep(1500)
  row('beforeClick', `cartPos=${parsePos(await entityGet('@e[tag=dw_cart,limit=1]', 'Pos'))?.map(f2)}`, await motion())
  click(bot)
  await sleep(150)
  await run('bumped')

  begin('T12-after-a-ride', 'the bot rides a boat on the pad, leaves by the sneak input, is teleported to where it stands, walks to the cart and clicks')
  await rcon.run(`summon minecraft:oak_boat ${R.x - 6.5} ${y} ${R.z0 + 0.5} {Tags:["dw_boat"]}`)
  await home(bot, { x: R.x - 4.5, y: H.y, z: R.z0 + 0.5 })
  await heal()
  await sleep(800)
  bot.mount(entityNamed(bot, 'oak_boat'))
  await sleep(1200)
  bot._client.write('player_input', { inputs: { shift: true } })
  await sleep(400)
  bot._client.write('player_input', { inputs: { shift: false } })
  await sleep(600)
  await rcon.probe(`execute as ${BOT} at @s run tp @s ~ ~ ~`)
  await sleep(500)
  row('leftBoat', await rideState(bot), `botPos=${(await botPos())?.map(f2)}`)
  await rcon.probe('kill @e[tag=dw_boat]')
  await cart()
  await home(bot, { x: R.x - 0.5, y: H.y, z: R.z0 + 0.5 })
  await resetScore('#riding')
  await bot.lookAt(entityNamed(bot, 'minecart').position.offset(0, 0.5, 0), true)
  click(bot)
  await sleep(150)
  await run('after-a-ride')
  await rcon.probe(`fill ${R.x} ${y} ${R.z0} ${R.x} ${y} ${R.z0 + R.n} minecraft:air`)
}

// ---- T13: a camel's seats by a click ---------------------------------------------
async function t13(bot) {
  await home(bot)
  await clearBodies()
  await rcon.probe('kill @e[type=minecraft:camel]')
  const names = [BOT, 'dw-fest-two', 'dw-fest-three']
  const bots = [bot, await joinBot(names[1]), await joinBot(names[2])]
  const C = { x: H.x + 10.5, z: H.z + 20.5 }
  // A player's saved `RootVehicle` is written only for a vehicle with exactly
  // one player aboard, so the riders are counted from each player's side.
  const riders = async () => {
    await rcon.probe(`scoreboard players set #riders ${OBJ} 0`)
    await rcon.probe(`execute as @a on vehicle if entity @s[tag=dw_camel] run scoreboard players add #riders ${OBJ} 1`)
    return score('#riders')
  }
  begin('T13-camel-seats', 'a tamed, saddled camel standing; three players stand beside it and click it one after another; the server\'s passenger list after each click')
  await rcon.run(`summon minecraft:camel ${C.x} ${FLOOR_Y + 1} ${C.z} {Tame:1b,PersistenceRequired:1b,NoAI:1b,Tags:["dw_camel"],equipment:{saddle:{id:"minecraft:saddle",count:1}}}`)
  for (let i = 0; i < 3; i++) {
    await rcon.run(`gamemode survival ${names[i]}`)
    await rcon.run(`tp ${names[i]} ${C.x - 2} ${H.y} ${C.z + (i - 1) * 1.2}`)
  }
  await sleep(1500)
  for (let i = 0; i < 3; i++) {
    const b = bots[i]
    const e = Object.values(b.entities).find((x) => x.name === 'camel')
    if (!e) {
      row(`click${i + 1}`, `${names[i]} sees no camel`)
      continue
    }
    await b.lookAt(e.position.offset(0, 1.2, 0), true)
    await sleep(200)
    b.mount(e)
    await sleep(1200)
    row(`click${i + 1}`, `player=${names[i]}`, `playersOnCamel=${await riders()}`)
  }
  row('byCommand', await rcon.probe(`ride ${names[2]} mount @e[tag=dw_camel,limit=1]`), `playersOnCamel=${await riders()}`)
  for (const n of names) await rcon.probe(`ride ${n} dismount`)
  await rcon.probe('kill @e[tag=dw_camel]')
  bots[1].quit()
  bots[2].quit()
  await sleep(500)
}

// ---- T11: a mount that waits ------------------------------------------------------
async function speedOf(tag) {
  const r = await rcon.probe(`attribute @e[tag=${tag},limit=1] minecraft:movement_speed get`)
  const m = r.match(/is (-?[\d.]+)/)
  return m ? Number(m[1]) : r
}
async function t11(bot) {
  await home(bot)
  await clearBodies()
  await rcon.run(`gamemode survival ${BOT}`)
  const P = { x: H.x + 6, z: H.z + 10 }
  const pig = (dx, tags) =>
    `summon minecraft:pig ${P.x + dx + 0.5} ${FLOOR_Y + 1} ${P.z + 0.5} {PersistenceRequired:1b,Silent:1b,equipment:{saddle:{id:"minecraft:saddle",count:1}},Tags:[${tags.map((t) => `"${t}"`).join(',')}]}`

  begin('T11-pig-waits', 'two saddled pigs 8 blocks apart with their AI: one as summoned, one with `movement_speed` multiplied to nothing by a modifier; each position every 2 s for 40 s')
  await rcon.run(pig(0, ['dw_free']))
  await rcon.run(pig(8, ['dw_pig', 'dw_still']))
  row('modifier', await rcon.probe(`attribute @e[tag=dw_pig,limit=1] minecraft:movement_speed modifier add dw_probe:still -1 add_multiplied_total`))
  row(`speedFree=${await speedOf('dw_free')}`, `speedStill=${await speedOf('dw_pig')}`)
  const f0 = parsePos(await entityGet('@e[tag=dw_free,limit=1]', 'Pos'))
  const s0 = parsePos(await entityGet('@e[tag=dw_pig,limit=1]', 'Pos'))
  let farFree = 0
  let farStill = 0
  for (let i = 0; i < 20; i++) {
    await sleep(2000)
    const f = parsePos(await entityGet('@e[tag=dw_free,limit=1]', 'Pos'))
    const s = parsePos(await entityGet('@e[tag=dw_pig,limit=1]', 'Pos'))
    farFree = Math.max(farFree, dist2(f0, f))
    farStill = Math.max(farStill, dist2(s0, s))
    row(`free=${f?.map(f2)}`, `still=${s?.map(f2)}`)
  }
  row('summary', `freeFarthest=${f2(farFree)}`, `stillFarthest=${f2(farStill)}`)
  await rcon.probe('kill @e[tag=dw_free]')

  begin('T11-pig-boarded', 'the bot boards the waiting pig by a click, a carrot on a stick in hand; the `started_riding` reward removes the modifier from the rider\'s vehicle')
  await home(bot, { x: P.x + 8.5, y: H.y, z: P.z + 2.5 })
  await hold(bot, 'carrot_on_a_stick')
  const b = await score('#riding')
  row('before', `speed=${await speedOf('dw_pig')}`)
  row('mount', await mountByClick(bot, 'pig'), `startedRidingCount=${(await score('#riding')) - b}`, `speed=${await speedOf('dw_pig')}`)
  await clientDrive(bot, 'dw_pig', 'clientMoveAfterBoarding', 1, 0, 2000)
  await rcon.probe(`ride ${BOT} dismount`)
  await sleep(500)

  begin('T11-pig-still-ridden', 'the modifier put back and the pig left untagged for the reward, so it stays at speed nothing under the rider; the rider\'s client reports the same move')
  await rcon.run('tag @e[tag=dw_pig] remove dw_still')
  row('modifier', await rcon.probe(`attribute @e[tag=dw_pig,limit=1] minecraft:movement_speed modifier add dw_probe:still -1 add_multiplied_total`))
  const b3 = await score('#riding')
  row('mount', await mountByClick(bot, 'pig'), `startedRidingCount=${(await score('#riding')) - b3}`, `speed=${await speedOf('dw_pig')}`)
  await clientDrive(bot, 'dw_pig', 'clientMoveAtSpeedNothing', 1, 0, 2000)
  await rcon.probe(`ride ${BOT} dismount`)
  await sleep(500)
  await rcon.probe('kill @e[tag=dw_pig]')

  begin('T11-boat-boarded', 'a boat on the pad; the bot boards by a click: does `started_riding` fire')
  await rcon.run(`summon minecraft:oak_boat ${P.x + 0.5} ${FLOOR_Y + 1} ${P.z + 0.5} {Tags:["dw_boat"]}`)
  await home(bot, { x: P.x + 0.5, y: H.y, z: P.z + 2.5 })
  await hold(bot, null)
  const b4 = await score('#riding')
  row('mount', await mountByClick(bot, 'oak_boat'), `startedRidingCount=${(await score('#riding')) - b4}`)
  await rcon.probe(`ride ${BOT} dismount`)
  await rcon.probe('kill @e[tag=dw_boat]')
}

// ---- T14: the yaw a summoned mount holds -------------------------------------------
function parseRot(s) {
  if (!s) return null
  const m = s.match(/\[([-\d.E]+)f, ([-\d.E]+)f\]/)
  return m ? [Number(m[1]), Number(m[2])] : null
}
async function t14(bot) {
  await home(bot)
  await clearBodies()
  const P = { x: H.x - 20, z: H.z - 20 }
  // The summon `emit::vehicle::vehicle_summon` writes for a saddled pig, at a
  // cell centre, then its wait line.
  const pigs = [
    { tag: 'dw_y0', yaw: 0, dx: 0, wait: true, noai: false },
    { tag: 'dw_y90', yaw: 90, dx: 4, wait: true, noai: false },
    { tag: 'dw_y180', yaw: 180, dx: 8, wait: true, noai: false },
    { tag: 'dw_y270', yaw: 270, dx: 12, wait: true, noai: false },
    { tag: 'dw_y0_noai', yaw: 0, dx: 16, wait: true, noai: true },
    { tag: 'dw_y0_free', yaw: 0, dx: 20, wait: false, noai: false },
  ]
  begin('T14-summoned', 'six saddled pigs as a build seats a vehicle: yaw 0/90/180/270 with the wait modifier, yaw 0 with NoAI, yaw 0 with no modifier; the bot 400 blocks off in the void')
  await rcon.run(`gamemode creative ${BOT}`)
  await rcon.run(`tp ${BOT} ${H.x + 400} -59 ${H.z}`)
  await sleep(1500)
  for (const p of pigs) {
    await rcon.run(
      `summon minecraft:pig ${P.x + p.dx + 0.5} ${FLOOR_Y + 1} ${P.z + 0.5} {Invulnerable:1b,PersistenceRequired:1b,Silent:1b,` +
        `${p.noai ? 'NoAI:1b,' : ''}Rotation:[${p.yaw}f,0f],Tags:["dw_vehicle","${p.tag}"],` +
        `equipment:{saddle:{id:"minecraft:saddle",count:1}},drop_chances:{saddle:0.0f}}`,
    )
    if (p.wait) {
      await rcon.run(`attribute @e[tag=${p.tag},limit=1] minecraft:movement_speed modifier add dw_probe:vehicle_wait -1 add_multiplied_total`)
    }
  }
  const readAll = async (label) => {
    const out = []
    for (const p of pigs) {
      const r = parseRot(await entityGet(`@e[tag=${p.tag},limit=1]`, 'Rotation'))
      const pos = parsePos(await entityGet(`@e[tag=${p.tag},limit=1]`, 'Pos'))
      out.push(`${p.tag}=${r ? r.map(f2).join('/') : '-'}@${pos ? f2(dist2(pos, [P.x + p.dx + 0.5, 0, P.z + 0.5])) : '-'}`)
    }
    row(label, ...out)
  }
  await readAll('t=0')
  for (let i = 1; i <= 30; i++) {
    await sleep(1000)
    await readAll(`far t=${i}s`)
  }
  begin('T14-player-beside', 'the bot stands 3 blocks south of the row, survival, for 15 s')
  await rcon.run(`gamemode survival ${BOT}`)
  await home(bot, { x: P.x + 10.5, y: FLOOR_Y + 1, z: P.z + 3.5 })
  for (let i = 1; i <= 15; i++) {
    await sleep(1000)
    await readAll(`near t=${i}s`)
  }
  begin('T14-saved', 'save-all flush; the entity region file read back with tools/lib/anvil.py on the host')
  await rcon.run(`tp ${BOT} ${H.x + 400} -59 ${H.z}`)
  await rcon.run(`gamemode creative ${BOT}`)
  await sleep(2000)
  await readAll('live before save')
  row('save', await rcon.probe('save-all flush'))
  await sleep(3000)
  // An existing directory: the save's `entities/` is copied into it.
  const dir = process.env.T14_SAVE_DIR
  if (dir) {
    await execFileP('docker', ['cp', `${container}:/data/world/entities`, dir])
    const { stdout } = await execFileP('python3', ['-I', '-c',
      'import sys, json, pathlib; sys.path.insert(0, sys.argv[1]); import anvil\n' +
      'for e in anvil.entities(pathlib.Path(sys.argv[2])):\n' +
      '    t=[x for x in e.get("Tags",[]) if x.startswith("dw_y")]\n' +
      '    if t: print(t[0], json.dumps(e.get("Rotation")))\n',
      new URL('../tools/lib', import.meta.url).pathname, dir])
    for (const l of stdout.trim().split('\n')) row('saved', l)
  } else {
    row('saved', 'T14_SAVE_DIR unset: the region file is not read')
  }
  await rcon.probe('kill @e[tag=dw_vehicle]')
}

// ---- T15: a mount that waits without its AI ------------------------------------------
async function t15(bot) {
  await home(bot)
  await clearBodies()
  await rcon.run(`gamemode survival ${BOT}`)
  const P = { x: H.x + 20, z: H.z + 20 }
  const mounts = [
    { kind: 'pig', name: 'pig', hand: 'carrot_on_a_stick', extra: '' },
    { kind: 'horse', name: 'horse', hand: null, extra: 'Tame:1b,' },
  ]
  for (const m of mounts) {
    const tag = `dw_t15_${m.kind}`
    begin(`T15-${m.kind}`, `a saddled ${m.kind} summoned as a build seats a mount, with NoAI:1b and the wait modifier, yaw 90; the bot boards it by a click; the started_riding reward writes NoAI:0b and removes the modifier`)
    await rcon.run(
      `summon minecraft:${m.kind} ${P.x + 0.5} ${FLOOR_Y + 1} ${P.z + 0.5} {Invulnerable:1b,PersistenceRequired:1b,Silent:1b,${m.extra}NoAI:1b,` +
        `Rotation:[90f,0f],Tags:["dw_vehicle","${tag}","dw_noai","dw_still"],` +
        `equipment:{saddle:{id:"minecraft:saddle",count:1}},drop_chances:{saddle:0.0f}}`,
    )
    await rcon.run(`attribute @e[tag=${tag},limit=1] minecraft:movement_speed modifier add dw_probe:still -1 add_multiplied_total`)
    for (let i = 1; i <= 5; i++) {
      await sleep(1000)
      row(`wait t=${i}s`, `rot=${await entityGet(`@e[tag=${tag},limit=1]`, 'Rotation')}`, `pos=${parsePos(await entityGet(`@e[tag=${tag},limit=1]`, 'Pos'))?.map(f2)}`)
    }
    await home(bot, { x: P.x + 0.5, y: H.y, z: P.z + 2.5 })
    await hold(bot, m.hand)
    const b = await score('#riding')
    row('mount', await mountByClick(bot, m.name), `startedRidingCount=${(await score('#riding')) - b}`,
      `noAI=${await entityGet(`@e[tag=${tag},limit=1]`, 'NoAI')}`, `speed=${await speedOf(tag)}`)
    await clientDrive(bot, tag, 'clientMoveAfterBoarding', 1, 0, 2000)
    await rcon.probe(`ride ${BOT} dismount`)
    await sleep(500)
    await rcon.probe(`kill @e[tag=${tag}]`)
  }
}

// ---- T16: a boat against a body in the water ---------------------------------------
async function t16(bot) {
  await home(bot)
  await clearBodies()
  await rcon.probe('kill @e[type=minecraft:drowned]')
  await rcon.run(`gamemode survival ${BOT}`)
  begin('T16-boat-blocked', 'the T5 basin; an oak boat on its north rim; a drowned, NoAI and invulnerable, standing in the water 6 blocks south on the boat\'s line')
  const B = { x1: H.x - 20, z1: H.z + 25, x2: H.x + 20, z2: H.z + 55 }
  await rcon.run(`fill ${B.x1} ${FLOOR_Y} ${B.z1} ${B.x2} ${FLOOR_Y} ${B.z2} minecraft:water`)
  await rcon.run(`fill ${B.x1 - 1} ${FLOOR_Y - 1} ${B.z1 - 1} ${B.x2 + 1} ${FLOOR_Y - 1} ${B.z2 + 1} minecraft:stone`)
  await home(bot, { x: H.x + 0.5, y: H.y, z: B.z1 - 0.5 })
  await rcon.run(`summon minecraft:oak_boat ${H.x + 0.5} ${FLOOR_Y + 1} ${B.z1 + 1.5} {Tags:["dw_boat"]}`)
  await sleep(1000)
  await hold(bot, null)
  row('mount', await mountByClick(bot, 'oak_boat'))
  const { v: s0 } = await readVehicle(bot, 'dw_boat')
  await rcon.run(`summon minecraft:drowned ${H.x + 0.5} ${FLOOR_Y} ${(s0?.[2] ?? B.z1 + 1.5) + 6} {NoAI:1b,Invulnerable:1b,PersistenceRequired:1b,Silent:1b,Tags:["dw_t16_body"]}`)
  await sleep(800)
  row(`boatPos=${s0?.map(f2)}`, `bodyPos=${parsePos(await entityGet('@e[tag=dw_t16_body,limit=1]', 'Pos'))?.map(f2)}`)
  // Every answer the server sends about the vehicle: a refused move is answered
  // by the vehicle's own position.
  const answers = []
  const onAnswer = (p) => answers.push([p.x, p.y, p.z])
  bot._client.on('vehicle_move', onAnswer)
  const x = s0[0]
  const y = s0[1]
  let z = s0[2]
  const drive = async (label, ms) => {
    const n0 = answers.length
    const { v: a } = await readVehicle(bot, 'dw_boat')
    const t = now()
    let moves = 0
    while (now() - t < ms) {
      z += 0.25
      moves += 1
      bot._client.write('vehicle_move', { x, y, z, yaw: 0, pitch: 0, onGround: true })
      await sleep(50)
    }
    await sleep(700)
    const { v: b } = await readVehicle(bot, 'dw_boat')
    const last = answers[answers.length - 1]
    row(label, `reported=${moves} moves of 0.25 to z=${f2(z)}`, `boatPos=${b?.map(f2)}`,
      `serverMoved=${a && b ? f2(dist2(a, b)) : '-'}`, `offset=${b ? f2(z - b[2]) : '-'}`,
      `answers=${answers.length - n0}`, `lastAnswer=${last ? last.map(f2) : '-'}`)
    return b
  }
  await drive('intoTheBody (3 s at 5 b/s)', 3000)
  await rcon.run('kill @e[tag=dw_t16_body]')
  await sleep(500)
  row('bodyRemoved', `bodies=${await countOf('@e[tag=dw_t16_body]')}`)
  // Open loop: report on from where the client thinks it is.
  await drive('bodyGone, reported on from the client\'s own position (1 s)', 1000)
  // Closed loop: report on from where the server holds the boat.
  const { v: held } = await readVehicle(bot, 'dw_boat')
  z = held[2]
  await drive('bodyGone, resumed from the server\'s position (1 s)', 1000)
  bot._client.removeListener('vehicle_move', onAnswer)
  await rcon.probe(`ride ${BOT} dismount`)
  await sleep(500)
  await rcon.probe('kill @e[tag=dw_boat]')
  await rcon.probe(`fill ${B.x1} ${FLOOR_Y} ${B.z1} ${B.x2} ${FLOOR_Y} ${B.z2} minecraft:stone`)
}

// ---- T19: a moored boat nobody rides, and the bodies beside it --------------------
/** How many bodies `execute as <sel> on <rel>` reaches, counted one by one. */
async function countOn(sel, rel) {
  await rcon.probe(`scoreboard players set #on ${OBJ} 0`)
  await rcon.probe(`execute as ${sel} on ${rel} run scoreboard players add #on ${OBJ} 1`)
  return score('#on')
}
async function t19(bot) {
  await home(bot)
  await clearBodies()
  await rcon.run(`gamemode survival ${BOT}`)
  // The gallery's basin in small: water one deep on the floor, a rim a block
  // high round it, the boat one water column in from the west rim.
  const B = { x1: H.x + 30, z1: H.z + 30, x2: H.x + 33, z2: H.z + 36 }
  const Y = FLOOR_Y + 1
  await rcon.run(`fill ${B.x1 - 1} ${Y} ${B.z1 - 1} ${B.x2 + 1} ${Y} ${B.z2 + 1} minecraft:stone`)
  await rcon.run(`fill ${B.x1} ${Y} ${B.z1} ${B.x2} ${Y} ${B.z2} minecraft:water`)
  // `nav::vehicle::boat_rest_y`: the water level summed in float, less 0.365625.
  const restY = Math.fround(Math.fround(Y) + Math.fround(8 / 9)) - 0.365625
  const mark = [B.x1 + 1.5, restY, B.z1 + 1.5]
  const summon = async () => {
    await rcon.probe('kill @e[tag=dw_t19_boat]')
    await rcon.run(`summon minecraft:oak_boat ${mark[0]} ${mark[1]} ${mark[2]} {Invulnerable:1b,Rotation:[0f,0f],Tags:["dw_t19_boat"]}`)
    await sleep(500)
  }
  const read = async (label) => {
    const p = parsePos(await entityGet('@e[tag=dw_t19_boat,limit=1]', 'Pos'))
    const passengers = await countOn('@e[tag=dw_t19_boat]', 'passengers')
    const off = p ? Math.hypot(p[0] - mark[0], p[1] - mark[1], p[2] - mark[2]) : null
    row(label, `boatPos=${p?.map((n) => n.toFixed(5))}`, `offMark=${off == null ? '-' : off.toFixed(5)}`, `passengers=${passengers}`)
    return off
  }
  const watchFor = async (label, ms) => {
    let most = 0
    for (let t = 0; t < ms; t += 500) {
      await sleep(500)
      most = Math.max(most, (await read(`${label} +${t + 500}ms`)) ?? 0)
    }
    row(`${label} done`, `mostOffMark=${most.toFixed(5)}`)
  }
  begin('T19-boat-alone', `basin x ${B.x1}..${B.x2} z ${B.z1}..${B.z2} at y ${Y}, rim a block high; boat at [${mark.join(', ')}], nobody near`)
  await summon()
  await watchFor('alone', 10000)

  begin('T19-boat-and-a-chicken', 'a chicken with its AI summoned in the water column west of the boat, beside its hull')
  await summon()
  await rcon.run(`summon minecraft:chicken ${B.x1 + 0.5} ${Y} ${mark[2]} {Tags:["dw_t19_hen"],PersistenceRequired:1b}`)
  await watchFor('chicken', 20000)
  row('chicken', `chickenPos=${parsePos(await entityGet('@e[tag=dw_t19_hen,limit=1]', 'Pos'))?.map(f2)}`,
    `chickenRides=${await countOn('@e[tag=dw_t19_hen]', 'vehicle')}`)
  await rcon.probe('kill @e[tag=dw_t19_hen]')
  await sleep(500)
  await read('chicken killed')

  begin('T19-boat-and-the-bot', 'the bot set in the water column west of the boat, still for 3 s, then walking east at the hull for 1.5 s')
  await summon()
  await rcon.run(`tp ${BOT} ${B.x1 + 0.5} ${Y} ${mark[2]} -90 0`)
  await sleep(500)
  await watchFor('bot still beside', 3000)
  bot.setControlState('forward', true)
  await sleep(1500)
  bot.clearControlStates()
  row('bot', `botPos=${(await botPos())?.map(f2)}`)
  await watchFor('bot walked at it', 3000)
  await home(bot)
  await rcon.probe('kill @e[tag=dw_t19_boat]')
  await rcon.probe(`fill ${B.x1 - 1} ${Y} ${B.z1 - 1} ${B.x2 + 1} ${Y} ${B.z2 + 1} minecraft:air`)

  begin('T19-cart-at-rest', 'a minecart summoned as a build seats one: on the floor of a cell of level plain rail, a stone at each end of the line')
  const R = { x: H.x - 30, z1: H.z + 30, z2: H.z + 36 }
  await rcon.run(`fill ${R.x} ${Y} ${R.z1} ${R.x} ${Y} ${R.z2} minecraft:rail[shape=north_south]`)
  await rcon.run(`fill ${R.x} ${Y} ${R.z1 - 1} ${R.x} ${Y} ${R.z1 - 1} minecraft:stone`)
  await rcon.run(`fill ${R.x} ${Y} ${R.z2 + 1} ${R.x} ${Y} ${R.z2 + 1} minecraft:stone`)
  await rcon.run(`summon minecraft:minecart ${R.x + 0.5} ${Y} ${R.z1 + 3.5} {Invulnerable:1b,Rotation:[0f,0f],Tags:["dw_t19_cart"]}`)
  for (const ms of [0, 1000, 10000]) {
    await sleep(ms === 0 ? 50 : ms - (ms === 10000 ? 1000 : 0))
    const p = parsePos(await entityGet('@e[tag=dw_t19_cart,limit=1]', 'Pos'))
    row(`cart +${ms}ms`, `summoned=[${R.x + 0.5}, ${Y}, ${R.z1 + 3.5}]`, `cartPos=${p?.map((n) => n.toFixed(5))}`)
  }
  await rcon.probe('kill @e[tag=dw_t19_cart]')
  await rcon.probe(`fill ${R.x} ${Y} ${R.z1 - 1} ${R.x} ${Y} ${R.z2 + 1} minecraft:air`)
}

// ---- T18: the belfry's shot -------------------------------------------------------
const T18_ARROWS = Number(process.env.T18_ARROWS ?? 100)
// The wall-clock draw the harness held before it counted the draw in game ticks.
const T18_WALL_DRAW_MS = 1200
function t18Numbers(s) {
  return (s ?? '').match(/-?\d+(?:\.\d+)?(?:E-?\d+)?/gi)?.map(Number) ?? []
}
// The solver T18 measures: `harness/src/shot.ts` as it stood at the last
// revision that held it (d30a06757), before format 23 moved the aim into the
// compiler's export, kept beside this probe byte for byte as
// `festival-probe-t18-shot.ts`, so the instrument is a file of this tree and
// survives whatever becomes of the branch that revision is on.
async function t18Solver() {
  return import(new URL('./festival-probe-t18-shot.ts', import.meta.url).href)
}
async function t18(bot) {
  const shot = await t18Solver()
  await clearBodies()
  const feet = { x: H.x + 0.5, y: H.y, z: H.z + 0.5 }
  const T = { x: H.x + 17, y: H.y + 17, z: H.z + 15 }
  await rcon.run(`setblock ${T.x} ${T.y} ${T.z} minecraft:target`)
  await rcon.run(`setblock ${T.x} ${T.y - 1} ${T.z} minecraft:stone_slab[type=top]`)
  await writeInContainer(`${PACK}/data/dw_probe/function/arrow_tick.mcfunction`, 'execute as @e[type=minecraft:arrow,tag=!dw_seen] run function dw_probe:arrow_first\n')
  await writeInContainer(
    `${PACK}/data/dw_probe/function/arrow_first.mcfunction`,
    'tag @s add dw_seen\n' +
      'data modify storage dw_probe:t18 first set value {}\n' +
      'data modify storage dw_probe:t18 first.pos set from entity @s Pos\n' +
      'data modify storage dw_probe:t18 first.motion set from entity @s Motion\n' +
      `data modify storage dw_probe:t18 first.rot set from entity @p[name=${BOT}] Rotation\n` +
      `data modify storage dw_probe:t18 first.feet set from entity @p[name=${BOT}] Pos\n` +
      `execute store result storage dw_probe:t18 first.sneak byte 1 if entity @p[name=${BOT},predicate=dw_probe:sneaking]\n`,
  )
  await writeInContainer(`${PACK}/data/dw_probe/predicate/sneaking.json`, JSON.stringify({ condition: 'minecraft:entity_properties', entity: 'this', predicate: { flags: { is_sneaking: true } } }))
  await writeInContainer(`${PACK}/data/minecraft/tags/function/tick.json`, JSON.stringify({ values: ['dw_probe:arrow_tick'] }))
  row('reload', await rcon.probe('reload'))
  await rcon.run(`tp ${BOT} ${feet.x} ${feet.y} ${feet.z}`)
  bot.clearControlStates()
  await rcon.run(`gamemode survival ${BOT}`)
  await heal()
  await hold(bot, 'bow')
  await rcon.run(`give ${BOT} minecraft:arrow 64`)
  await rcon.run(`give ${BOT} minecraft:arrow 64`)
  await sleep(1500)
  const rate = Number(process.env.T18_TICK_RATE ?? 20)
  const drawByTicks = process.env.T18_DRAW === 'ticks'
  await rcon.run(`tick rate ${rate}`)
  const gameTime = async () => Number((await rcon.run('time query gametime')).match(/(\d+)/)?.[1])
  begin('T18-belfry-shot', `tick rate ${rate}; the bow held ${drawByTicks ? `for ${shot.SHOT_DRAW_TICKS} game ticks by the game time` : `${T18_WALL_DRAW_MS} ms of wall time`}; a target ${T.x - H.x} east, ${T.y - H.y} up, ${T.z - H.z} south of the bot's feet at ${feet.x} ${feet.y} ${feet.z}, over a top slab; ${T18_ARROWS} arrows on the harness's arc through the centre`)
  await resetScore('#target_any')
  let hits = 0
  for (let k = 0; k < T18_ARROWS; k++) {
    if (k % 30 === 29) await heal()
    await rcon.probe('data remove storage dw_probe:t18 first')
    const before = await score('#target_any')
    const p = bot.entity.position
    const eye = [p.x, p.y + bot.entity.height * 0.9, p.z]
    const aim = shot.shotAim(eye, [T.x, T.y, T.z])
    if (!aim) throw new Error('no arc')
    await bot.lookAt(p.offset(aim[0] - p.x, aim[1] - p.y, aim[2] - p.z), true)
    bot.activateItem()
    const drawStart = Date.now()
    let drawTicks = '-'
    if (drawByTicks) {
      await sleep(150)
      const t0 = await gameTime()
      let t = t0
      while (t < t0 + shot.SHOT_DRAW_TICKS) {
        await sleep(50)
        t = await gameTime()
      }
      drawTicks = `>=${t - t0}`
    } else {
      await sleep(T18_WALL_DRAW_MS)
    }
    bot.deactivateItem()
    const drawMs = Date.now() - drawStart
    await sleep(2500)
    const first = valueOf((await rcon.probe('data get storage dw_probe:t18 first')).replace(/^.*has the following contents: /s, 'entity data: '))
    const lay = await entityGet('@e[type=minecraft:arrow,tag=dw_seen,limit=1]', 'Pos')
    const block = await entityGet('@e[type=minecraft:arrow,tag=dw_seen,limit=1]', 'inBlockState.Name')
    const hit = (await score('#target_any')) - before
    hits += hit > 0 ? 1 : 0
    const m = (re) => t18Numbers(first?.match(re)?.[1])
    row(
      `arrow=${k + 1}`,
      `hit=${hit}`,
      `drawMs=${drawMs}`,
      `drawTicks=${drawTicks}`,
      `botPos=${[p.x, p.y, p.z].join(',')}`,
      `botLook=${bot.entity.yaw},${bot.entity.pitch}`,
      `aim=${aim.join(',')}`,
      `feet=${m(/feet: \[([^\]]*)\]/).join(',')}`,
      `rot=${m(/rot: \[([^\]]*)\]/).join(',')}`,
      `pos=${m(/pos: \[([^\]]*)\]/).join(',')}`,
      `motion=${m(/motion: \[([^\]]*)\]/).join(',')}`,
      `sneak=${m(/sneak: (\d)/).join(',')}`,
      `lay=${parsePos(lay)?.join(',') ?? '-'}`,
      `block=${block ?? '-'}`,
    )
    await rcon.probe('kill @e[type=minecraft:arrow]')
  }
  row(`hits=${hits}`, `arrows=${T18_ARROWS}`)
  await rcon.run('tick rate 20')
  await execFileP('docker', ['exec', container, 'rm', '-f', `${PACK}/data/minecraft/tags/function/tick.json`])
  await rcon.probe('reload')
  await rcon.probe(`setblock ${T.x} ${T.y} ${T.z} minecraft:air`)
  await rcon.probe(`setblock ${T.x} ${T.y - 1} ${T.z} minecraft:air`)
}

// ---- T17: a mount under the sun ---------------------------------------------------
// The summon a build emits for a wave stack declared with a mount
// (`emit::mount::ride_on`): the mount, with the rider in `Passengers`, both
// persistent; the rider helmeted (so the rider's own burn is answered). The
// mount bare under the sky and under a roof, and — the slot the pinned jar's
// `Mob.burnUndead` reads for a zombie horse being `sunProtectionSlot()`,
// `BODY` — the mount in iron horse armour (`mount.equipment.body`) under the
// same sky. Beside them, the head slot's one doubted member: a phantom, held
// still (`NoAI:1b`, so it cannot leave the pen), bare and helmeted.
const T17_RIDER =
  'Passengers:[{id:"minecraft:zombie",Tags:["dw_t17_RIDER"],PersistenceRequired:1b,' +
  'equipment:{mainhand:{id:"minecraft:iron_spear",count:1},head:{id:"minecraft:iron_helmet",count:1}},drop_chances:{mainhand:0.0f,head:0.0f}}]'
const T17_PENS = [
  { name: 'sky', x: H.x + 20, roof: false, kind: 'horse', body: null },
  { name: 'roof', x: H.x - 20, roof: true, kind: 'horse', body: null },
  { name: 'armoured', x: H.x + 40, roof: false, kind: 'horse', body: 'minecraft:iron_horse_armor' },
  { name: 'phantom', x: H.x - 40, roof: false, kind: 'phantom' },
]

function t17Summon(p, dz, z) {
  const at = `${p.x + 0.5} ${FLOOR_Y + 1} ${z + dz + 0.5}`
  if (p.kind === 'phantom') {
    // dz < 0: bare; dz > 0: helmeted.
    const head = dz > 0 ? ',equipment:{head:{id:"minecraft:iron_helmet",count:1}},drop_chances:{head:0.0f}' : ''
    return `summon minecraft:phantom ${at} {Tags:["dw_t17_${p.name}_m","dw_t17_${p.name}_${dz > 0 ? 'helmeted' : 'bare'}"],PersistenceRequired:1b,NoAI:1b${head}}`
  }
  const body = p.body ? `,equipment:{body:{id:"${p.body}",count:1}},drop_chances:{body:0.0f}` : ''
  return (
    `summon minecraft:zombie_horse ${at} {Tags:["dw_mount","dw_t17_${p.name}_m"],PersistenceRequired:1b${body},` +
    T17_RIDER.replace('dw_t17_RIDER', `dw_t17_${p.name}_r`) +
    '}'
  )
}

async function t17(bot) {
  await home(bot)
  await clearBodies()
  await rcon.run(`gamemode creative ${BOT}`)
  await rcon.run('time set 1000')
  const z = H.z
  for (const p of T17_PENS) {
    // A 9 x 9 floor walled four high, open above; the roofed pen is capped over the walls.
    await rcon.run(`fill ${p.x - 5} ${FLOOR_Y + 1} ${z - 5} ${p.x + 5} ${FLOOR_Y + 4} ${z + 5} minecraft:stone`)
    await rcon.run(`fill ${p.x - 4} ${FLOOR_Y + 1} ${z - 4} ${p.x + 4} ${FLOOR_Y + 4} ${z + 4} minecraft:air`)
    if (p.roof) await rcon.run(`fill ${p.x - 5} ${FLOOR_Y + 5} ${z - 5} ${p.x + 5} ${FLOOR_Y + 5} ${z + 5} minecraft:stone`)
    for (const dz of [-1, 1]) {
      const cmd = t17Summon(p, dz, z)
      row(`summon[${p.name}]=${cmd}`)
      await rcon.run(cmd)
    }
  }
  begin('T17-mount-in-the-sun', 'zombie horses each carrying a helmeted iron-spear zombie: two in a walled pen open to the sky, two in the same pen roofed, two in iron horse armour under the sky; two phantoms (NoAI) under the sky, one bare and one helmeted; daytime 1000, clear; bodies alive, riders aboard, health, fire and the armour piece every 2 s for 60 s')
  row(`daytime=${await rcon.probe('time query daytime')}`)
  for (let s = 0; s <= 60; s += 2) {
    const fields = [`t=${s}s`]
    for (const p of T17_PENS) {
      if (p.kind === 'phantom') {
        for (const v of ['bare', 'helmeted']) {
          const sel = `@e[tag=dw_t17_${p.name}_${v},limit=1]`
          const n = await countOf(`@e[tag=dw_t17_${p.name}_${v}]`)
          const hp = parseNum(await entityGet(sel, 'Health'))
          const fire = parseNum(await entityGet(sel, 'Fire'))
          const head = n > 0 ? valueOf(await rcon.probe(`data get entity ${sel} equipment.head`)) : '-'
          fields.push(`phantom-${v}: alive=${n} health=${f1(hp)} fire=${fire ?? '-'} head=${head || '-'}`)
        }
        continue
      }
      const mounts = await countOf(`@e[tag=dw_t17_${p.name}_m]`)
      const riders = await countOf(`@e[tag=dw_t17_${p.name}_r]`)
      await rcon.probe(`scoreboard players set #aboard ${OBJ} 0`)
      await rcon.probe(`execute as @e[tag=dw_t17_${p.name}_r] on vehicle if entity @s[tag=dw_mount] run scoreboard players add #aboard ${OBJ} 1`)
      const aboard = await score('#aboard')
      const sel = `@e[tag=dw_t17_${p.name}_m,limit=1]`
      const hp = parseNum(await entityGet(sel, 'Health'))
      const fire = parseNum(await entityGet(sel, 'Fire'))
      const riderHp = parseNum(await entityGet(`@e[tag=dw_t17_${p.name}_r,limit=1]`, 'Health'))
      const armour = p.body && mounts > 0 ? valueOf(await rcon.probe(`data get entity ${sel} equipment.body`)) : '-'
      fields.push(`${p.name}: mounts=${mounts} riders=${riders} aboard=${aboard} mountHealth=${f1(hp)} mountFire=${fire ?? '-'} riderHealth=${f1(riderHp)} body=${armour || '-'}`)
    }
    row(...fields)
    if (s < 60) await sleep(2000)
  }
  for (const p of T17_PENS) {
    await rcon.probe(`kill @e[tag=dw_t17_${p.name}_r]`)
    await rcon.probe(`kill @e[tag=dw_t17_${p.name}_m]`)
    await rcon.probe(`fill ${p.x - 5} ${FLOOR_Y + 1} ${H.z - 5} ${p.x + 5} ${FLOOR_Y + 5} ${H.z + 5} minecraft:air`)
  }
  await rcon.run('time set noon')
  await rcon.run(`gamemode survival ${BOT}`)
}

async function teardown(bot) {
  try {
    await clearBodies()
  } catch (e) {
    console.error(`teardown: ${e.message}`)
  }
  try {
    for (let x = H.x - PAD; x <= H.x + PAD; x += 20) {
      await rcon.probe(`fill ${x} ${FLOOR_Y - 1} ${H.z - PAD} ${Math.min(x + 19, H.x + PAD)} ${FLOOR_Y + 8} ${H.z + PAD} minecraft:air`)
    }
    await rcon.probe('forceload remove all')
    await execFileP('docker', ['exec', container, 'rm', '-rf', PACK])
  } catch (e) {
    console.error(`teardown: ${e.message}`)
  }
  try { bot?.quit('probe done') } catch { /* gone */ }
}

let bot
try {
  console.log(`== festival probe: ${await rcon.probe('version')} ==`)
  await setup()
  bot = await joinBot()
  console.log(`#BOT\tjoined as ${bot.username} uuid=${bot.player?.uuid ?? bot.entity?.uuid}`)
  await rcon.run(`gamemode survival ${BOT}`)
  if (wants('T1')) await t1(bot)
  if (wants('T2')) await t2(bot)
  if (wants('T3')) await t3(bot)
  if (wants('T4')) await t4(bot)
  if (wants('T5')) await t5(bot)
  if (wants('T6')) await t6(bot)
  if (wants('T7')) await t7(bot)
  if (wants('T8')) await t8(bot)
  if (wants('T9')) await t9(bot)
  if (wants('T10')) await t10(bot)
  if (wants('T11')) await t11(bot)
  if (wants('T12')) await t12(bot)
  if (wants('T13')) await t13(bot)
  if (wants('T14')) await t14(bot)
  if (wants('T15')) await t15(bot)
  if (wants('T16')) await t16(bot)
  if (wants('T17')) await t17(bot)
  if (wants('T18')) await t18(bot)
  if (wants('T19')) await t19(bot)
  console.log('== probe complete ==')
} catch (e) {
  console.error(`probe failed: ${e.stack ?? e}`)
  process.exitCode = 1
} finally {
  await teardown(bot)
  setTimeout(() => process.exit(), 1500)
}
