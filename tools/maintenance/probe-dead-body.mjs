// The bot half of `probe-dead-body.py`: one offline player that stays on its
// death screen until it is told to leave it.
//
//   node probe-dead-body.mjs HOST PORT NAME
//
// stdin:  `respawn` | `quit`      stdout: `joined NAME` | `died` | `respawned`
import { createInterface } from 'node:readline'
import mineflayer from 'mineflayer'

const [host, port, username] = process.argv.slice(2)
const bot = mineflayer.createBot({ host, port: Number(port), username, auth: 'offline', respawn: false })
let joined = false
bot.on('spawn', () => {
  // Until the client says it has loaded, the server refuses it every damage
  // source, `/kill` included (harness/src/client-loaded.ts).
  bot._client.write('player_loaded', {})
  console.log(joined ? 'respawned' : `joined ${username}`)
  joined = true
})
bot.on('death', () => console.log('died'))
bot.on('kicked', (why) => console.log(`error kicked ${JSON.stringify(why)}`))
bot.on('error', (e) => console.log(`error ${e.message}`))
createInterface({ input: process.stdin }).on('line', (line) => {
  if (line.trim() === 'quit') {
    bot.quit()
    process.exit(0)
  }
  if (line.trim() === 'respawn') bot.respawn()
})
