import { createRequire } from 'module';
import fs from 'fs';
const require = createRequire(process.env.HARNESS + '/');
const mineflayer = require('mineflayer');
const SRV = process.env.SRV;
const LOG = SRV + '/logs/latest.log', CMDS = SRV + '/cmds.txt';
const sleep = ms => new Promise(r => setTimeout(r, ms));
let seen = fs.readFileSync(LOG, 'utf8').length;
async function cmd(line, wait = 200) {
  fs.appendFileSync(CMDS, line + '\n');
  await sleep(wait);
  const all = fs.readFileSync(LOG, 'utf8'); const fresh = all.slice(seen); seen = all.length;
  return fresh.split('\n').filter(Boolean).map(l => l.replace(/^\[[^\]]*\] \[[^\]]*\]: /, ''));
}
const R = { trials: {} };
const bot = mineflayer.createBot({ host: '127.0.0.1', port: 25791, username: 'probe', version: '1.21.11' });
bot.on('error', e => { console.error('bot error', e); });
await new Promise(r => bot.once('spawn', r));
await sleep(1500);
const vel = [];
let tick = 0; bot.on('physicsTick', () => tick++);
bot._client.on('entity_velocity', p => { if (p.entityId === bot.entity.id) vel.push({ tick, v: p.velocity, y: bot.entity.position.y }); });
const stab = () => bot._client.write('block_dig', { status: 7, location: { x: 0, y: 0, z: 0 }, face: 0, sequence: 0 });
const score = async o => { const l = await cmd(`scoreboard players get probe ${o}`); return l.join(' | '); };
R.setup = [];
for (const c of ['gamerule spawn_mobs false', 'gamerule advance_time false', 'time set 18000', 'scoreboard objectives add clicks dummy', 'scoreboard objectives add backs dummy', 'scoreboard objectives add t dummy',
  'scoreboard players set probe clicks 0', 'scoreboard players set probe backs 0', 'tp probe 0.5 -60 0.5 0 0', 'effect give probe minecraft:resistance infinite 4 true',
  'item replace entity probe weapon.mainhand with minecraft:stick[minecraft:piercing_weapon={deals_knockback:false},minecraft:attack_range={max_reach:0},minecraft:minimum_attack_charge=1.0,minecraft:attribute_modifiers=[{type:"minecraft:attack_speed",id:"cs:slow",amount:-2,operation:"add_value",slot:"mainhand"}],minecraft:enchantments={"cs:click":1}]'])
  R.setup.push([c, await cmd(c)]);
await bot.waitForTicks(40);
// T1 a click in the air
stab(); await bot.waitForTicks(4);
R.trials.T1_one_click = await score('clicks');
await bot.waitForTicks(20);
for (let i = 0; i < 20; i++) { stab(); await bot.waitForTicks(1); }
await bot.waitForTicks(4);
R.trials.T1_twenty_clicks_one_a_tick_after_first = await score('clicks');
await bot.waitForTicks(20);
// T1b direction held with the click
bot._client.write('player_input', { inputs: { forward: false, backward: true, left: false, right: false, jump: false, shift: false, sprint: false } });
await bot.waitForTicks(2); stab(); await bot.waitForTicks(4);
R.trials.T1b_back_held = [await score('clicks'), await score('backs')];
bot._client.write('player_input', { inputs: { forward: false, backward: false, left: false, right: false, jump: false, shift: false, sprint: false } });
await bot.waitForTicks(20); stab(); await bot.waitForTicks(4);
R.trials.T1b_back_released = [await score('clicks'), await score('backs')];
// T1c a plain stick: no component, the same packet
await cmd('item replace entity probe weapon.mainhand with minecraft:stick[minecraft:enchantments={"cs:click":1}]');
await bot.waitForTicks(20); stab(); await bot.waitForTicks(4);
R.trials.T1c_no_piercing_component = await score('clicks');
// T2 impulses
const throwOnce = async () => { const t0 = tick; const n0 = vel.length; await cmd('execute as probe run function cs:throw', 60); return { t0, n0 }; };
const motion = async () => (await cmd('data get entity probe Motion', 120)).join(' | ');
let a = await throwOnce(); await bot.waitForTicks(4);
const m1 = await motion(); await bot.waitForTicks(6);
let b = await throwOnce(); await bot.waitForTicks(4);
const m2 = await motion();
let peak = -1e9; for (let i = 0; i < 60; i++) { await bot.waitForTicks(1); peak = Math.max(peak, bot.entity.position.y); }
const m3 = await motion();
await bot.waitForTicks(100);
const m4 = await motion();
let c = await throwOnce(); let peak2 = -1e9; for (let i = 0; i < 60; i++) { await bot.waitForTicks(1); peak2 = Math.max(peak2, bot.entity.position.y); }
R.trials.T2 = { velocity_packets: vel, server_motion_4t_after_first: m1, after_second: m2, sixty_ticks_later: m3, hundred_more: m4, peak_after_two: peak, peak_after_third_alone: peak2, floor: -60 };
// T6 damage cooldown
await cmd('summon minecraft:zombie 5.5 -60 5.5 {NoAI:1b,Silent:1b,Tags:["dum"],attributes:[{id:"minecraft:max_health",base:100}],Health:100f}');
await bot.waitForTicks(10);
const health = async () => (await cmd('data get entity @e[tag=dum,limit=1] Health', 150)).join(' | ');
const h0 = await health(); await cmd('function cs:two_plain'); const h1 = await health();
await bot.waitForTicks(40); await cmd('function cs:two_multi'); const h2 = await health();
R.trials.T6 = { before: h0, after_two_plain_5: h1, after_two_bypassing_5: h2 };
// T7 launch and juggle
await cmd('summon minecraft:zombie 8.5 -60 8.5 {Silent:1b,Tags:["jug"],attributes:[{id:"minecraft:movement_speed",base:0},{id:"minecraft:max_health",base:100}],Health:100f}');
await bot.waitForTicks(20);
await cmd('data modify storage cs:log y set value []', 60);
await cmd('data merge entity @e[tag=jug,limit=1] {Motion:[0d,0.9d,0d]}', 0); await bot.waitForTicks(12);
await cmd('data merge entity @e[tag=jug,limit=1] {Motion:[0d,0.6d,0d]}', 0); await bot.waitForTicks(40);
R.trials.T7_launch_then_relaunch_at_12t = (await cmd('data get storage cs:log y')).join(' | ');
await cmd('data modify storage cs:log y set value []', 60);
await cmd('attribute @e[tag=jug,limit=1] minecraft:gravity base set 0', 60);
await cmd('data merge entity @e[tag=jug,limit=1] {Motion:[0d,0.5d,0d]}', 0); await bot.waitForTicks(30);
await cmd('attribute @e[tag=jug,limit=1] minecraft:gravity base set 0.08', 0); await bot.waitForTicks(30);
R.trials.T7_gravity_zero_30t_then_restored = (await cmd('data get storage cs:log y')).join(' | ');
fs.writeFileSync(process.env.OUT, JSON.stringify(R, null, 1));
await cmd('stop', 500);
bot.quit(); process.exit(0);
