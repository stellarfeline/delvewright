# Player inputs — what the pinned bot library sends, and what the pinned server does with it

A record for whoever builds or changes the bot's making of an input. It holds two readings and nothing else: what the bot library the harness pins can send and observe, and what the pinned server's handler does with each packet before any content runs. Every line is **read** (with its site) or **unsupported** (stated, and never built on).

## Read sites

- **The bot library**: `harness/package-lock.json` pins `mineflayer` 4.37.1, `mineflayer-pathfinder` 2.4.5, `minecraft-protocol` 1.66.2, `minecraft-data` 3.112.0, `prismarine-physics` 1.11.1 and `prismarine-entity` 2.6.0. Read from the installed packages at those versions: `mineflayer/lib/plugins/{inventory,entities,digging,physics,simple_inventory}.js`, `prismarine-physics/index.js`, and `minecraft-data/data/pc/1.21.11/protocol.json` (`play.toServer`, `play.toClient`).
- **The server**: the pinned server jar (sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`, its inner `server-1.21.11.jar`), named through the pinned server mappings (sha1 `5621e9253f05fd57872bbe7f8ddf5f9a7d525955`), read with `javap -p -c -constants`: `ServerGamePacketListenerImpl` (`handleUseItemOn`, `handleUseItem`, `handlePlayerAction`, `handlePlayerInput`, `handlePlayerCommand`, `handleInteract`, `handleSetCarriedItem`), `ServerPlayerGameMode.handleBlockBreakAction`, `Player.blockActionRestricted`, `GameType.isBlockPlacingRestricted`.

## 1. What the library sends

| Input | Library call | The packet it writes | What the call fixes, hides or leaves out |
|---|---|---|---|
| walking | `bot.pathfinder` (the pathfinder plugin) over the physics plugin | `position`, `position_look`, `look`, `flying`, one a physics tick (`physics.js`: `sendPacketPosition`, `sendPacketLook`, `sendPacketPositionAndLook`, `updatePosition`) | the body's physics is simulated on the client (`prismarine-physics`), and the packets report where it went |
| looking | `bot.lookAt(point, force)` → `bot.look(yaw, pitch, force)` | `look`, with the next physics tick | the turn is rounded to a quantum of 0.15 notchian degrees; unforced, the call returns only once later physics ticks have turned the body, and physics stops while the body rides |
| the held slot | `bot.setQuickBarSlot(n)` | `held_item_slot {slotId}` | nothing |
| holding a stack | `bot.equip(item, "hand")` | `held_item_slot` when the stack is in the hotbar; otherwise `window_click` on the player's own inventory (`moveSlotItem`) | a stack outside the hotbar is moved with clicks on a screen |
| an empty hand | `bot.unequip("hand")` → `equipEmpty` | `held_item_slot` to an empty hotbar slot; with none, `window_click`, and with a full inventory it **drops the held stack** (`tossStack`) | the call may throw a stack away |
| a use in the air | `bot.activateItem()` | `use_item {hand: 0, sequence, rotation}`, the rotation the body's own yaw and pitch | `sequence` is a counter private to the module |
| releasing a held use | `bot.deactivateItem()` | `block_dig {status: 5, location: (0,0,0), face: 0, sequence: 0}` | nothing |
| a use on a block | `bot.activateBlock(block, direction, cursorPos)` | `block_place {hand: 0, location, direction, cursorX/Y/Z, insideBlock: false, worldBorderHit: false, sequence: 0}`, then `arm_animation` | it first looks, unforced, at the block's centre and not at the cursor; `sequence` is always 0; the arm always swings |
| a use on a body | `bot.activateEntity(entity)` | `use_entity {target, mouse: 0, hand: 0, sneaking: false}` | it first looks, unforced, one block above the body's feet; `sneaking` is always `false` |
| | `bot.useOn(entity)`, `bot.mount(entity)` | `use_entity {target, mouse: 0, sneaking}`, `sneaking` the sneak control's state | no `hand` is written, though the protocol's `mouse: 0` carries one |
| a use on a point of a body | `bot.activateEntityAt(entity, position)` | `use_entity {target, mouse: 2, x, y, z, hand: 0, sneaking: false}` | as `activateEntity` |
| a blow on a body | `bot.attack(entity)` | `use_entity {target, mouse: 1, sneaking}`, then `arm_animation` | nothing |
| a blow on a block | `bot.dig(block)` | `block_dig {status: 0, location, face}`, `arm_animation` every 350 ms, and `block_dig {status: 2}` after the time the library computes the break takes | it is a break, not a blow: it always sends the finish; no `sequence` is written |
| dropping from the hand | none | none | `bot.toss` and `bot.tossStack` click the window (`window_click` with slot −999); nothing writes `block_dig` with `status` 3 or 4 |
| sneaking | `bot.setControlState("sneak", bool)` | `player_input {inputs: {shift}}` | the other six flags are written unset |
| a jump on foot | `bot.setControlState("jump", true)` | none of its own: it queues a jump the client's physics makes (`prismarine-physics`: `control.jump` or `jumpQueued`, on the ground), and the movement packets report the body rising | nothing |
| sprinting | `bot.setControlState("sprint", bool)` | `entity_action {actionId: start_sprinting / stop_sprinting}` | nothing |
| steering a vehicle | `bot.moveVehicle(left, forward)` | `player_input {inputs: {forward, backward, left, right}}` | `shift` is written unset, so the call releases a held sneak |
| leaving a vehicle | `bot.dismount()` | `player_input {inputs: {jump: true}}` | it does not write `shift`, which is the input that leaves a seat (§2) |
| a mount's jump | none | none | nothing writes `entity_action` with `start_horse_jump` |

`bot._client.write(name, params)` writes any packet of the pinned protocol with every field stated. The harness already writes four that way: `vehicle_move` and `player_input` for a ride, `client_command` for a respawn, and `player_loaded`.

## 2. What the server's handler does before any content runs

| Packet | The handler, in order | Site |
|---|---|---|
| every packet below but `player_input` and `held_item_slot` | returns at once unless the client has reported itself loaded (`player_loaded`) | `ServerGamePacketListenerImpl.hasClientLoaded`, first in each handler |
| `use_item` | acknowledges the packet's `sequence`; returns when the hand's stack is empty or its item is not enabled; turns the body to the packet's own `rotation`; runs `ServerPlayerGameMode.useItem` | `handleUseItem` |
| `block_place` | acknowledges `sequence`; returns when the item is not enabled, when the cell is beyond the block interaction range plus 1.0, or when the hit point is 1.0000001 or more from the cell's centre on any axis (logged as a rejected packet); then, below the build height, with no teleport awaiting an answer and `mayInteract` holding, runs `ServerPlayerGameMode.useItemOn`, and reports an answer that consumes the action to `minecraft:any_block_use` | `handleUseItemOn` |
| `block_dig`, `status` 0, 1, 2 | runs `ServerPlayerGameMode.handleBlockBreakAction`, then acknowledges `sequence`; for a delve's player a strike reaches no block (*Record: a blow on a block*, `docs/reference/authored-content.md`) | `handlePlayerAction` |
| `block_dig`, `status` 3 and 4 | `ServerPlayer.drop(true)` and `drop(false)`, unless a spectator; no acknowledgement | `handlePlayerAction` |
| `block_dig`, `status` 5 | `releaseUsingItem`; no acknowledgement | `handlePlayerAction` |
| `use_entity` | **sets the body's sneak state to the packet's `sneaking`**; returns unless the target exists, is inside the world border and is within the entity interaction range plus 3.0 (an attack: the attack range plus 3.0); then dispatches the interaction or the attack | `handleInteract` |
| `player_input` | keeps the seven flags as the body's last input and, for a loaded client, sets the body's sneak state to `shift` | `handlePlayerInput` |
| `entity_action`, `start_horse_jump` | where the body controls a vehicle that can jump, and `jumpBoost` is above 0, calls that vehicle's `handleStartJump(jumpBoost)` | `handlePlayerCommand` |
| `held_item_slot` | selects the slot when it is a hotbar slot, else logs an invalid carried item | `handleSetCarriedItem` |

Three things follow.

- **An acknowledgement says a packet was handled, never that it was taken.** `use_item` and `block_place` are acknowledged before any of the handler's own tests; a strike after its handling whatever came of it. Nothing acknowledges a use or a blow on a body, a drop or a release.
- **A use on a body states the sneak, and the server believes it.** A `use_entity` written with `sneaking: false` stands a sneaking body up.
- **Leaving a seat is `shift`.** The sneak state is what the server reads, and a rider whose sneak state is set is on foot one tick later (*Record: what a trial's test body can do*, U4, `docs/reference/authored-content.md`); `bot.dismount()` writes `jump`.

## 3. What a client can read back

| Fact | Where a client reads it |
|---|---|
| a `use_item`, a `block_place` or a strike was handled | `acknowledge_player_digging {sequenceId}`, the highest sequence handled so far |
| which body rides which | `set_passengers {entityId, passengers}`, which the library keeps as `entity.vehicle` and `entity.passengers` |
| a tracked body's identity | `entity.uuid`, set for players and for every other entity as it is spawned (`entities.js`: `addNewPlayer`, `addNewNonPlayer`); a client reads no tag |
| the body's own position, health, food and inventory | the library's own state, from the packets the server sends the player |

Everything else about the body or the world is read by asking the server through the command channel, as the harness already does for a score, a position and a ride.

## 4. Read on the pinned server, with the pinned bot library (spec-0150 U2, U3, U5)

**Read site**: three runs of the pinned server jar (sha256 `f83b8e093865806f931c7e34aae41b177d4c076335263dd124c75d6d65dd1726`, `Starting minecraft server version 1.21.11`) under JDK 21, a fresh flat world in adventure mode, offline, one bot of the pinned library (`mineflayer` 4.37.1, `minecraft-protocol` 1.66.2, `prismarine-physics` 1.11.1) connected, and the server's own console asked each question, every reply judged by the shared rejection rule (`tools/lib/rcon.mjs`). The scripts and their whole output are `harness/test/fixtures/input-readings/run-<n>.mjs` and `run-<n>.json`; each output names the instrument it observed.

- **U2 — the sneaking flag is asked by an inline predicate.** `execute as <bot> if predicate {condition:"minecraft:entity_properties",entity:"this",predicate:{flags:{is_sneaking:<b>}}}` parses on the pinned server and answers the sneak `player_input {shift}` set: on an open floor, `is_sneaking:true` passed and `is_sneaking:false` did not while the sneak was held, the other way round before it and after its release, with and without `player_loaded` written (run 3). The flag is the body's crouching pose and not the input: in the first run the body stood at the world's spawn with blocks in the cells its body fills, and the flag read false with the sneak held. A failing test speaks nothing on the server's log. Holds as spec-0150 states it.
- **U3 — the count of an item on a body, with no change to it.** `clear <bot> minecraft:stick 0` answered `Found 5 matching item(s) on player probe` twice in a row with 5 sticks held, and the client still held 5; for an item the body does not hold it answered `No items were found on player probe` (run 1). Holds as spec-0150 states it; the performer stores the command's result and speaks it, so no reading parses the game's sentence.
- **U5 — a jump queued for one physics tick is one jump.** On a stone floor in open air, `setControlState("jump", true)`, one physics tick, `false`: the client's body left the ground once, rose to 1.252 blocks and stood again eleven ticks after it left, the server sent no position correction, the server's own jump statistic (`minecraft.custom:minecraft.jump`) rose by exactly one each of three times, and the server held the body back on the floor (run 2). In the first run, at the world's spawn with blocks in the cells the body fills, the jump rose 0.2 blocks and still counted one. Holds as spec-0150 states it.

## 5. The forms of an `interact` the path writer produces (spec-0150 U6)

**Read site**: `crates/delvec/src/compiler/plan/path/mod.rs`, where the walked path builds `Step::Interact` (its `block` is the objective's `prop` when the press site is pressed on its own while open, `delvewright_dsl::press_site(..).open_unboxed()`; its `area` the objective's `region`); `crates/delvec/src/compiler/pressable.rs`, where the presses are placed (a `region` is an area of tiles; a `prop` is a seat with a click box unless its block reports its own press); `crates/dsl/src/trigger.rs`, `DW1059` (an interaction point with no `prop` where one is required: an `interact` names a `prop` or a `region`, never neither and never both); `crates/delvec/src/compiler/click.rs`, `press_target`, which aims an `interact` at the area, at the block, or at the click box.

- **Three forms, each a click.** An `interact` names a `prop` or a `region`, so the path writer produces exactly three forms: a block pressed on its own (`block` set), a block pressed through the click box the engine stands over it (`block` unset, no `area`), and an area of tiles (`area` set). No form has nothing to click.
- **The chat form is live at format 22, and dead at format 23.** At format 22 the harness sends the step's `/trigger` line for the second form, after checking that its crosshair reaches the click box (`harness/src/executor/interact.ts`). The spec's line that every form names a block or an area, so the chat form is dead, holds for what the objective names and not for what is clicked: a boxed block is clicked through its box. At format 23 the second form is a `use-body` on the click box (an `interaction` body by its tag), whose use feeds the same per-tick line the `/trigger` did, so no `/trigger` is exported for an `interact` and the chat form is dead with the format. Disagrees with spec-0150 U6 in that one respect; §5's `interact` row is corrected to name the boxed form.

## 6. Where on a block a use takes effect (spec-0150 §2.1)

**Read site**: the pinned server jar's bytecode under its mappings (sha256 and sha1 as in §4), by `tools/maintenance/dump-press-faces.py`: the measure is every block whose use hooks (`BlockBehaviour.useWithoutItem`, `useItemOn`), through methods of the block's own class set, read the click's hit (`BlockHitResult.getDirection`, `HitResult.getLocation`) or hand it to a method outside that set; each class it finds is read and entered with its site in the dumper. The table is `crates/dsl/data/press-faces-1.21.11.tsv`, read by `blockshape::press_faces`, and the click question aims every use on a block at a face it admits (`compiler::click`, `Target::pressed`).

- **The server takes the face and the cursor the packet states.** `block_place` carries both; the server's own checks are the reach and that the cursor lies within a block of the cell's centre. Whether the use then does anything is the block's.
- **A bell rings only on a proper hit.** `BellBlock.isProperHit(state, direction, y)`: false for a face of the Y axis, and for a hit above `0.8124f` of the block's height; by `attachment`, `floor` rings on a face along `facing`'s axis, `single_wall` and `double_wall` on a face across it, `ceiling` on any side. Any other hit is `PASS`: the packet is acknowledged and nothing rings.
- **A chiseled bookshelf and a shelf take a use only on their front.** `SelectableSlotContainer.getHitSlot(hit, facing)` is empty unless the hit's face is the block's `facing`, and an empty slot is `PASS` (`TRY_WITH_EMPTY_HAND` under an item).
- **Found and not entered**: a note block, a pumpkin, a candle cake, a ceiling and a wall hanging sign, redstone ore. Each reads the hit only to choose what a use does under a held item (a head on a note block's top, shears on a pumpkin, a candle cake's candle with an empty hand above half its height, a hanging sign chained under another, a block item placed against the ore); an empty hand's use is taken on every face.
- **Every other block** takes a use on every face at every height: a lever and a button included.

## Unsupported, and stated so

- What the pinned **client** sends for one click beyond the one packet: a use in the air after a use on a block or a body that passes, the off hand after the main hand, `use_entity` with `mouse: 2` before `mouse: 0`, the swing of the arm after a use. The client decides each by running the game's own code on its side; the client jar is not read here.
- Whether the pinned client sends a strike at all for a block the mode restricts. The server's refusal is read; the client's own gate is not.
- What on the server reads the `jump` flag of `player_input` for a body on foot. That the server counts a jump from the movement packets is read in §4 (U5); the code that does it is not read here.
- What `jumpBoost` the pinned client sends for a mount's jump held for a given time.
